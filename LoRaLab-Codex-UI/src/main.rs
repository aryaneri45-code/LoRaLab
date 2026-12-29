mod application;
mod config;
mod gateways;
mod health;
mod history;
mod lorawan;
mod network;
mod protocol;
mod receipts;
mod storage;
mod web;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
use config::Config;
use receipts::State;
use serde_json::{json, Value};
use std::{
    env,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream, UdpSocket},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
const TIMEOUT: Duration = Duration::from_secs(3);
struct Endpoint {
    udp: SocketAddr,
    http: SocketAddr,
    session_id: String,
}
fn snapshot(config: &Config, path: &str) -> io::Result<Value> {
    let mut s = TcpStream::connect_timeout(&config.http.into(), TIMEOUT)?;
    s.set_read_timeout(Some(TIMEOUT))?;
    write!(
        s,
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )?;
    let mut text = String::new();
    s.take(256000).read_to_string(&mut text)?;
    Ok(serde_json::from_str(
        text.split_once("\r\n\r\n").unwrap_or_default().1,
    )?)
}
fn simulate(config: &Config) -> io::Result<()> {
    if !config.udp.ip().is_loopback() {
        return Err(io::Error::other("Simulasi memerlukan UDP_HOST loopback"));
    }
    let server = snapshot(config, "/api")?;
    if server["host"] != config.udp.ip().to_string() || server["udp_port"] != config.udp.port() {
        return Err(io::Error::other("Gunakan server mode lokal"));
    }
    let udp = UdpSocket::bind("127.0.0.1:0")?;
    udp.connect(config.udp)?;
    let path = format!("/api/simulasi/{}", udp.local_addr()?.port());
    let before = snapshot(
        config,
        &format!("/api/simulasi/start/{}", udp.local_addr()?.port()),
    )?;
    udp.set_read_timeout(Some(TIMEOUT))?;
    for (msg, expected) in simulation_packets() {
        udp.send(&msg)?;
        let mut buf = [0; 64];
        let n = udp.recv(&mut buf)?;
        if buf[..n] != expected {
            return Err(io::Error::other("ACK tidak sesuai"));
        }
    }
    let after = snapshot(config, &path)?;
    verify_simulation(&before, &after)?;
    println!("Lulus • PULL_ACK, PUSH_ACK, status gateway, 2 uplink simulasi SF7 dan SF9");
    Ok(())
}
fn simulation_packets() -> [(Vec<u8>, [u8; 4]); 3] {
    let mut packets = vec![];
    for (rate, rssi) in [("SF7BW125", -71), ("SF9BW125", -87)] {
        packets.push(json!({"freq":922.8,"datr":rate,"rssi":rssi,"lsnr":9.5,"size":4,"stat":1,"data":"AQIDBA=="}));
    }
    [
        (1, 2, 4, String::new()),
        (2, 0, 1, json!({"stat":{"rxnb":2}}).to_string()),
        (3, 0, 1, json!({"rxpk":packets}).to_string()),
    ]
    .map(|(token, kind, ack, body)| {
        let mut msg = vec![2, token, 67, kind, 0, 0, 0, 0, 0, 0, 0, 1];
        msg.extend_from_slice(body.as_bytes());
        (msg, [2, token, 67, ack])
    })
}
fn verify_simulation(before: &Value, after: &Value) -> io::Result<()> {
    if before["session_id"].as_str().is_none() || before["session_id"] != after["session_id"] {
        return Err(io::Error::other("Sesi server berubah"));
    }
    for (k, inc) in [("pull", 1), ("push", 2), ("total", 2)] {
        if after[k]
            .as_u64()
            .zip(before[k].as_u64())
            .and_then(|(a, b)| a.checked_sub(b))
            != Some(inc)
        {
            return Err(io::Error::other("Jumlah paket tidak sesuai"));
        }
    }
    if after["rates"] != json!(["SF9BW125", "SF7BW125"]) {
        return Err(io::Error::other("Data rate tidak sesuai"));
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let mode = args.next();
    let config = Config::load(args)?;
    match mode.as_deref().and_then(|s| s.to_str()) {
        Some("simulasi") => return simulate(&config),
        Some("server") | None => (),
        _ => {
            return Err(io::Error::other(
                "loralab [server|simulasi] [--udp-port N] [--http-port N] [--data-dir DIR]",
            ))
        }
    }
    let network_config = network::profile::NetworkConfig::load(
        config.mode,
        config.udp,
        config.network_config.as_deref(),
    )?
    .map(Arc::new);
    let udp = UdpSocket::bind(config.udp)
        .map_err(|e| io::Error::new(e.kind(), format!("UDP {}: {e}", config.udp)))?;
    let http = TcpListener::bind(config.http)
        .map_err(|e| io::Error::new(e.kind(), format!("HTTP {}: {e}", config.http)))?;
    let endpoint = Endpoint {
        udp: udp.local_addr()?,
        http: http.local_addr()?,
        session_id: format!(
            "{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ),
    };
    let state = Arc::new(Mutex::new(State::default()));

    let writer = storage::Writer::open(
        &config.data_dir,
        endpoint.session_id.clone(),
        config.queue_capacity,
    )?;
    let mut network = match network_config.as_ref() {
        Some(cfg) => {
            match network::Network::open(&config.data_dir, cfg.clone(), config.keys_dir.as_deref())
            {
                Ok(network) => Some(network),
                Err(e) => {
                    writer.finish()?;
                    return Err(e);
                }
            }
        }
        None => None,
    };
    let stop = Arc::new(AtomicBool::new(false));
    for sig in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        signal_hook::flag::register(sig, stop.clone())?;
    }
    udp.set_read_timeout(Some(Duration::from_millis(100)))?;
    println!("LoRaLab • UDP {} HTTP {}", endpoint.udp, endpoint.http);
    let http = Arc::new(
        tiny_http::Server::from_listener(http, None)
            .map_err(|e| io::Error::other(e.to_string()))?,
    );
    let web = Arc::new(web::Web {
        network: network_config,
        cfg: config,
        health: health::Health::new(),
        endpoint,
        state: state.clone(),
        counters: writer.counters.clone(),
    });
    for _ in 0..4 {
        let http = http.clone();
        let web = web.clone();
        thread::spawn(move || {
            for req in http.incoming_requests() {
                if let Err(e) = web.serve(req) {
                    eprintln!("HTTP: {e}")
                }
            }
        });
    }
    let mut buf = [0; 65536];
    let outcome = (|| -> io::Result<()> {
        while !stop.load(Relaxed) {
            if let Some(network) = &mut network {
                network.expire(Instant::now()).map_err(storage::db_error)?;
            }
            let (n, peer) = match udp.recv_from(&mut buf) {
                Ok(v) => v,
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) =>
                {
                    continue
                }
                Err(e) => return Err(e),
            };
            let received_at = Instant::now();
            let time = now_ms();
            if let Some(network) = &mut network {
                if buf[..n].get(3) == Some(&5) {
                    network
                        .ack(&udp, peer, &buf[..n], received_at, time)
                        .map_err(storage::db_error)?;
                    continue;
                }
            }
            let result = {
                let mut state = state.lock().unwrap();
                let ack = state.receive(peer, &buf[..n], time);
                if state.monitor.rejected_rxpk > 0 {
                    writer
                        .counters
                        .rxpk_rejected
                        .fetch_add(state.monitor.rejected_rxpk, Relaxed);
                }
                ack.map(|ack| {
                    let source = if state
                        .simulations
                        .iter()
                        .any(|(p, t)| *p == peer && t.elapsed() < Duration::from_secs(15))
                    {
                        "simulator"
                    } else {
                        "external"
                    };
                    let eui = format!(
                        "{:016x}",
                        u64::from_be_bytes(buf[4..12].try_into().unwrap())
                    );
                    (
                        ack,
                        eui,
                        source,
                        std::mem::take(&mut state.monitor.received),
                    )
                })
            };
            if let Some((ack, eui, source, mut received)) = result {
                if udp.send_to(&ack, peer).is_ok() {
                    writer.counters.ack.fetch_add(1, Relaxed);
                }
                let rows: Vec<_> = received
                    .iter_mut()
                    .map(|rxpk| storage::Reception {
                        radio: std::mem::take(&mut rxpk.radio),
                        frame: lorawan::inspect(Some(&rxpk.payload)),
                    })
                    .collect();
                if !rows.is_empty() {
                    state
                        .lock()
                        .unwrap()
                        .monitor
                        .record_frames(rows.iter().rev().map(|r| &r.frame));
                }
                let mut contact = storage::Contact {
                    eui,
                    time,
                    source,
                    rows,
                };
                if let Some(network) = &mut network {
                    if let Some(source) = network.source(&contact.eui, peer) {
                        contact.source = source;
                    }
                    let input = network::Input {
                        peer,
                        pull: ack[3] == 4,
                        received: received_at,
                        received_packets: &received,
                    };
                    let planned = writer.counters.record_active(
                        &contact,
                        network.receive(&web.endpoint.session_id, &contact, input),
                    )?;
                    network.dispatch(&udp, planned).map_err(storage::db_error)?;
                } else {
                    writer.submit(contact);
                }
            } else {
                writer.counters.rejected.fetch_add(1, Relaxed);
            }
        }
        Ok(())
    })();
    outcome.and(writer.finish())
}

#[cfg(test)]
mod contract_tests;

#[cfg(test)]
#[path = "../tests/support/otaa.rs"]
mod otaa_fixture;
