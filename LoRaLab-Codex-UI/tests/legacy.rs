use serde_json::Value;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream, UdpSocket},
    process::{Child, Command, Stdio},
    time::Duration,
};

fn cli(mode: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_loralab"));
    cmd.arg(mode).env("UDP_HOST", "127.0.0.1");
    cmd.env(
        "XDG_DATA_HOME",
        std::env::temp_dir().join(format!("loralab-legacy-{}", std::process::id())),
    );
    cmd
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn api(http: SocketAddr) -> Value {
    let mut stream = TcpStream::connect_timeout(&http, Duration::from_secs(3)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    stream
        .write_all(b"GET /api HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    assert!(reply.starts_with("HTTP/1.1 200"));
    let (headers, body) = reply.split_once("\r\n\r\n").unwrap();
    assert!(headers
        .to_ascii_lowercase()
        .contains(&format!("content-length: {}", body.len())));
    serde_json::from_str(body).unwrap()
}

#[test]
fn two_simulators_share_one_server() {
    let mut server = Server(
        cli("server")
            .args(["--http-port", "0", "--udp-port", "0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut banner = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut banner)
        .unwrap();
    let (_, addresses) = banner
        .trim()
        .split_once("UDP ")
        .expect("server gagal membuka port uji");
    let (udp, http) = addresses.split_once(" HTTP ").unwrap();
    let http: SocketAddr = http.parse().unwrap();
    let udp: SocketAddr = udp.parse().unwrap();
    let empty = api(http);
    assert_eq!(empty["rows"], serde_json::json!([]));
    assert!(empty["last"].is_null() && empty["eui"].is_null());
    let mut sims = Vec::new();
    for _ in 0..2 {
        sims.push(
            cli("simulasi")
                .args([
                    "--http-port",
                    &http.port().to_string(),
                    "--udp-port",
                    &udp.port().to_string(),
                ])
                .spawn()
                .unwrap(),
        );
    }
    for mut child in sims {
        assert!(child.wait().unwrap().success());
    }
    let snapshot = api(http);
    assert_eq!(snapshot["session_id"], empty["session_id"]);
    for (key, expected) in [("push", 4), ("pull", 2), ("total", 4)] {
        assert_eq!(snapshot[key], expected);
    }
    for (i, row) in snapshot["rows"].as_array().unwrap().iter().enumerate() {
        let (rate, rssi) = if i % 2 == 0 {
            ("SF9BW125", -87.)
        } else {
            ("SF7BW125", -71.)
        };
        assert_eq!(row["id"], 4 - i);
        assert_eq!(row["eui"], "0000000000000001");
        assert_eq!(row["rate"], rate);
        assert_eq!(row["rssi"], rssi);
        assert_eq!(row["snr"], 9.5);
        assert_eq!(row["freq"], 922.8);
    }
}

#[test]
fn occupied_ports_identify_the_address() {
    let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
    let http = TcpListener::bind("127.0.0.1:0").unwrap();
    for (udp_port, http_port, addr) in [
        (
            udp.local_addr().unwrap().port(),
            0,
            udp.local_addr().unwrap(),
        ),
        (
            0,
            http.local_addr().unwrap().port(),
            http.local_addr().unwrap(),
        ),
    ] {
        let output = cli("server")
            .args([
                "--udp-port",
                &udp_port.to_string(),
                "--http-port",
                &http_port.to_string(),
            ])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(&addr.to_string()));
    }
}

#[test]
fn simulation_refuses_lan_before_contacting_the_server() {
    let result = cli("simulasi")
        .env("UDP_HOST", "192.0.2.1")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("loopback"));
}
