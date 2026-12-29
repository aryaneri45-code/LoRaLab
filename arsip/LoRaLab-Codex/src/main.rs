mod protocol;
use protocol::Monitor;
use serde_json::{json, Value};
use std::{
    env,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
const HTTP: &str = "127.0.0.1:3000";
const UDP: &str = "127.0.0.1:1701";
const TIMEOUT: Duration = Duration::from_secs(3);
fn serve(mut stream: TcpStream, state: &Mutex<Monitor>, host: &str) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    let mut buf = [0; 8192];
    let mut n = 0;
    while n < buf.len() {
        let k = stream.read(&mut buf[n..])?;
        if k == 0 {
            return Ok(());
        }
        n += k;
        if buf[..n].windows(4).any(|x| x == b"\r\n\r\n") {
            break;
        }
    }
    let data;
    let (status, mime, body) = if buf.starts_with(b"GET / HTTP/") {
        ("200 OK", "text/html", include_str!("../index.html"))
    } else if buf.starts_with(b"GET /api HTTP/") {
        data = state.lock().unwrap().snapshot(host);
        ("200 OK", "application/json", data.as_str())
    } else {
        ("404 Not Found", "text/plain", "404")
    };
    write!(stream,"HTTP/1.1 {status}\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",body.len())
}
fn snapshot() -> io::Result<Value> {
    let mut s = TcpStream::connect(HTTP)?;
    s.set_read_timeout(Some(TIMEOUT))?;
    s.write_all(b"GET /api HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    let mut text = String::new();
    s.take(256000).read_to_string(&mut text)?;
    Ok(serde_json::from_str(
        text.split_once("\r\n\r\n").unwrap_or_default().1,
    )?)
}
fn simulate() -> io::Result<()> {
    let before = snapshot()?;
    if before["host"] != "127.0.0.1" {
        return Err(io::Error::other("Gunakan server mode lokal"));
    }
    let udp = UdpSocket::bind("127.0.0.1:0")?;
    udp.connect(UDP)?;
    udp.set_read_timeout(Some(TIMEOUT))?;
    let mut packets = vec![];
    for (rate, rssi) in [("SF7BW125", -71), ("SF9BW125", -87)] {
        packets.push(json!({"freq":922.8,"datr":rate,"rssi":rssi,"lsnr":9.5,"size":4,"stat":1,"data":"AQIDBA=="}));
    }
    for (token, kind, ack, body) in [
        (1, 2, 4, String::new()),
        (2, 0, 1, json!({"stat":{"rxnb":2}}).to_string()),
        (3, 0, 1, json!({"rxpk":packets}).to_string()),
    ] {
        let mut msg = vec![2, token, 67, kind, 0, 0, 0, 0, 0, 0, 0, 1];
        msg.extend_from_slice(body.as_bytes());
        udp.send(&msg)?;
        let mut buf = [0; 64];
        let n = udp.recv(&mut buf)?;
        if buf[..n] != [2, token, 67, ack] {
            return Err(io::Error::other("ACK tidak sesuai"));
        }
    }
    let after = snapshot()?;
    for (k, inc) in [("pull", 1), ("push", 2), ("total", 2)] {
        if after[k].as_u64() != before[k].as_u64().and_then(|v| v.checked_add(inc)) {
            return Err(io::Error::other("Jumlah paket tidak sesuai"));
        }
    }
    if after["rows"][0]["rate"] != "SF9BW125" || after["rows"][1]["rate"] != "SF7BW125" {
        return Err(io::Error::other("Data rate tidak sesuai"));
    }
    println!("Lulus • PULL_ACK, PUSH_ACK, status gateway, 2 uplink simulasi SF7 dan SF9");
    Ok(())
}
fn main() -> io::Result<()> {
    match env::args().nth(1).as_deref() {
        Some("simulasi") => return simulate(),
        Some("server") | None => (),
        _ => {
            println!("loralab [server|simulasi]");
            return Ok(());
        }
    }
    let host = env::var("UDP_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let ip = host
        .parse::<Ipv4Addr>()
        .map_err(|_| io::Error::other("UDP_HOST harus IPv4"))?;
    let udp = UdpSocket::bind((ip, 1701))?;
    let http = TcpListener::bind(HTTP)?;
    let state = Arc::new(Mutex::new(Monitor::default()));
    let web = state.clone();
    println!("LoRaLab Rust 0.1 • Semtech UDP v2 {host}:1701 • http://{HTTP}");
    thread::spawn(move || {
        for stream in http.incoming().flatten() {
            if let Err(e) = serve(stream, &web, &host) {
                eprintln!("HTTP {e}")
            }
        }
    });
    let mut buf = [0; 65536];
    loop {
        let (n, peer) = udp.recv_from(&mut buf)?;
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let ack = state.lock().unwrap().receive(&buf[..n], time);
        if let Some(b) = ack {
            if let Err(e) = udp.send_to(&b, peer) {
                eprintln!("UDP {e}")
            }
        }
    }
}
