#[path = "support/otaa.rs"]
mod fixture;

use base64::{engine::general_purpose::STANDARD, Engine};
use fixture::{key, payload, request, DEV_EUI, JOIN_EUI};
use lrwn::{JoinType, Payload, PhyPayload};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream, UdpSocket},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

struct WorkDir(PathBuf);
impl WorkDir {
    fn create() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "loralab-v04-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("keys")).unwrap();
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(dir.join("keys/synthetic-device"))
            .unwrap();
        writeln!(file, "{}", key()).unwrap();
        fs::write(dir.join("server.toml"), "").unwrap();
        Self(dir)
    }
}
impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
struct Server {
    child: Child,
    udp: SocketAddr,
    http: SocketAddr,
}
impl Server {
    fn command(dir: &Path, mode: &str) -> Command {
        let mut command = Command::new(
            std::env::var_os("LORALAB_TEST_BIN")
                .unwrap_or_else(|| env!("CARGO_BIN_EXE_loralab").into()),
        );
        command
            .args([
                "server",
                "--mode",
                mode,
                "--udp-host",
                "127.0.0.1",
                "--udp-port",
                "0",
                "--http-host",
                "127.0.0.1",
                "--http-port",
                "0",
            ])
            .arg("--data-dir")
            .arg(dir)
            .arg("--config")
            .arg(dir.join("server.toml"))
            .arg("--network-config")
            .arg(dir.join("network.toml"))
            .arg("--keys-dir")
            .arg(dir.join("keys"))
            .stdout(Stdio::piped());
        command
    }
    fn start(dir: &Path, mode: &str) -> Self {
        let child = Self::command(dir, mode).spawn().unwrap();
        let mut server = Self {
            child,
            udp: "127.0.0.1:0".parse().unwrap(),
            http: "127.0.0.1:0".parse().unwrap(),
        };
        let mut banner = String::new();
        BufReader::new(server.child.stdout.take().unwrap())
            .read_line(&mut banner)
            .unwrap();
        let (_, line) = banner
            .trim()
            .split_once("UDP ")
            .expect("server jaringan belum siap");
        let (udp, http) = line.split_once(" HTTP ").unwrap();
        server.udp = udp.parse().unwrap();
        server.http = http.parse().unwrap();
        server
    }
    fn get(&self, path: &str) -> (u16, Value) {
        let mut tcp = TcpStream::connect_timeout(&self.http, Duration::from_secs(2)).unwrap();
        tcp.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        write!(
            tcp,
            "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut response = String::new();
        tcp.read_to_string(&mut response).unwrap();
        let (headers, body) = response.split_once("\r\n\r\n").unwrap();
        (
            headers.split_whitespace().nth(1).unwrap().parse().unwrap(),
            serde_json::from_str(body).unwrap(),
        )
    }
    fn wait(&self, expected: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            let (status, json) = self.get("/api/v1/network");
            assert_eq!(status, 200, "{json}");
            if expected(&json) {
                return json;
            }
            assert!(
                Instant::now() < deadline,
                "keadaan jaringan belum tercapai: {json}"
            );
            sleep(Duration::from_millis(25));
        }
    }
    fn stop(&mut self) {
        assert_eq!(
            unsafe { libc::kill(self.child.id() as i32, libc::SIGTERM) },
            0
        );
        assert!(self.child.wait().unwrap().success());
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

struct Gateway {
    sock: UdpSocket,
    id: u8,
    token: u16,
}
impl Gateway {
    fn bind(id: u8) -> Self {
        let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        sock.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        Self { sock, id, token: 0 }
    }
    fn port(&self) -> u16 {
        self.sock.local_addr().unwrap().port()
    }
    fn send(&self, server: &Server, kind: u8, token: u16, body: &[u8]) {
        let [a, b] = token.to_be_bytes();
        let mut msg = vec![2, a, b, kind, 0, 0, 0, 0, 0, 0, 0, self.id];
        msg.extend_from_slice(body);
        self.sock.send_to(&msg, server.udp).unwrap();
    }
    fn receive(&self) -> Vec<u8> {
        let mut data = [0; 2048];
        let (n, _) = self.sock.recv_from(&mut data).unwrap();
        data[..n].to_vec()
    }
    fn contact(&mut self, server: &Server, kind: u8, data: &[u8]) {
        self.token = self.token.wrapping_add(1);
        self.send(server, kind, self.token, data);
        let [a, b] = self.token.to_be_bytes();
        assert_eq!(self.receive(), [2, a, b, if kind == 2 { 4 } else { 1 }]);
    }
    fn pull(&mut self, server: &Server) {
        self.contact(server, 2, &[]);
    }
    fn push(&mut self, server: &Server, raw: &[u8], tmst: u32) {
        let row = json!({"rxpk":[{"size":raw.len(),"data":STANDARD.encode(raw),"stat":1,
            "freq":923.4,"datr":"SF7BW125","tmst":tmst}]});
        self.contact(server, 0, row.to_string().as_bytes());
    }
    fn downlink(&self) -> (u16, Value) {
        let packet = self.receive();
        assert_eq!((packet[0], packet[3]), (2, 3));
        (
            u16::from_be_bytes([packet[1], packet[2]]),
            serde_json::from_slice::<Value>(&packet[4..]).unwrap()["txpk"].clone(),
        )
    }
    fn tx_ack(&self, server: &Server, token: u16, code: &str) {
        self.send(
            server,
            5,
            token,
            json!({"txpk_ack":{"error":code}}).to_string().as_bytes(),
        );
    }
    fn quiet(&self) {
        let mut bytes = [0; 2048];
        self.sock
            .set_read_timeout(Some(Duration::from_millis(175)))
            .unwrap();
        assert!(self.sock.recv_from(&mut bytes).is_err_and(|e| matches!(
            e.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
        )));
        self.sock
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
    }
}

fn browser(root: &Path, server: &Server, expected: &str) {
    if let Some(brave) = std::env::var_os("LORALAB_BRAVE") {
        assert!(Command::new("node")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/load-browser.mjs"
            ))
            .arg(brave)
            .arg(root.join(format!("brave-{expected}")))
            .arg(format!("http://{}/", server.http))
            .arg(expected)
            .status()
            .unwrap()
            .success());
    }
}

#[test]
fn otaa_three_uplinks_restart_and_monitor_on_loopback() {
    let work = WorkDir::create();
    let root = &work.0;
    let mut a = Gateway::bind(0xa1);
    let mut b = Gateway::bind(0xa2);
    let mut outsider = Gateway::bind(0xa1);
    let config = include_str!("fixtures/network.toml")
        .replace("port = 31001", &format!("port = {}", a.port()))
        .replace("port = 31002", &format!("port = {}", b.port()));
    fs::write(root.join("network.toml"), config).unwrap();
    let mut server = Server::start(root, "local-test");
    browser(root, &server, "network-empty");
    assert_eq!(server.get("/api/v1/network?device=bad").0, 400);
    assert_eq!(server.get("/api/v1/network?device=0010000000000000").0, 404);
    assert_eq!(
        server.get(&format!("/api/v1/network?device={DEV_EUI}")).1["devices"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let start = Instant::now();
    let join = request(DEV_EUI, 1, key());
    outsider.pull(&server);
    outsider.push(&server, &join, 0);
    outsider.quiet();
    a.pull(&server);
    b.pull(&server);
    a.push(&server, &request("0102030405060709", 1, key()), 0);
    a.quiet();
    a.push(&server, &join, u32::MAX - 100);
    let (first, pkt) = a.downlink();
    assert_eq!(
        pkt["tmst"],
        u32::MAX.wrapping_sub(100).wrapping_add(5_000_000)
    );
    assert_eq!(pkt["freq"], 923.4);
    assert_eq!(pkt["datr"], "SF7BW125");
    outsider.tx_ack(&server, first, "NONE");
    b.tx_ack(&server, first, "NONE");
    a.tx_ack(&server, first, "TOO_LATE");
    let (fallback, pkt) = a.downlink();
    assert_ne!(first, fallback);
    assert_eq!(pkt["freq"], 923.2);
    assert_eq!(pkt["datr"], "SF10BW125");
    let mut accept =
        PhyPayload::from_slice(&STANDARD.decode(pkt["data"].as_str().unwrap()).unwrap()).unwrap();
    accept.decrypt_join_accept_payload(&key()).unwrap();
    assert!(accept
        .validate_join_accept_mic(JoinType::Join, &JOIN_EUI.parse().unwrap(), 1, &key())
        .unwrap());
    let Payload::JoinAccept(accept) = accept.payload else {
        panic!("JoinAccept fixture");
    };
    assert_eq!(accept.join_nonce, 1);
    a.tx_ack(&server, fallback, "NONE");
    let before = server.wait(|data| data["attempts"][0]["status"] == "queued");
    assert_eq!(before["sessions"][0]["state"], "pending");
    assert_eq!(before["attempts"][1]["reason"], "TOO_LATE");
    assert!(!before.to_string().contains("key_ref"));
    assert!(!before.to_string().contains("synthetic-device"));
    let target = before["attempts"][0]["target_at"].as_u64().unwrap();
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    sleep(Duration::from_millis(target.saturating_sub(timestamp) + 30));
    assert!(start.elapsed() < Duration::from_secs(12));
    let first_uplink = payload(1, 1, 0, true);
    a.push(&server, &first_uplink, 7_000_000);
    let (ack, pkt) = a.downlink();
    assert_eq!(pkt["tmst"], 8_000_000);
    let data = STANDARD.decode(pkt["data"].as_str().unwrap()).unwrap();
    let ack_phy = PhyPayload::from_slice(&data).unwrap();
    let Payload::MACPayload(body) = ack_phy.payload else {
        panic!("ACK fixture");
    };
    assert!(body.fhdr.f_ctrl.ack);
    assert_eq!(body.fhdr.f_cnt, 0);
    a.tx_ack(&server, ack, "NONE");
    b.push(&server, &first_uplink, 700_000);
    b.quiet();
    let data = server.wait(|data| data["uplinks"][0]["status"] == "duplicate_observation");
    assert_eq!(
        data["uplinks"][0]["frame_id"],
        data["uplinks"][1]["frame_id"]
    );
    assert_eq!(data["sessions"][0]["state"], "active");
    a.push(&server, &payload(1, 1, 1, false), 9_000_000);
    server.wait(|data| data["sessions"][0]["fcnt_up"] == 1);
    // An abrupt process exit exercises WAL recovery after the observed commit.
    server.child.kill().unwrap();
    server.child.wait().unwrap();

    let mut server = Server::start(root, "local-test");
    a.pull(&server);
    a.push(&server, &payload(1, 1, 2, false), 10_000_000);
    a.push(&server, &join, 10_000_001);
    a.quiet();
    let data = server
        .wait(|d| d["sessions"][0]["fcnt_up"] == 2 && d["joins"][0]["status"] == "stale_dev_nonce");
    let accepted = data["uplinks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["status"] == "accepted")
        .count();
    assert_eq!(accepted, 3);
    assert_eq!(data["sessions"][0]["fcnt_down_next"], 1);
    assert_eq!(data["joins"][2]["status"], "archived_device");
    browser(root, &server, "network-data");
    server.stop();

    let mut monitor = Server::start(root, "monitor");
    a.pull(&monitor);
    a.push(&monitor, &request(DEV_EUI, 2, key()), 0);
    a.quiet();
    assert_eq!(monitor.get("/api").1["mode"], "monitor");
    assert_eq!(
        monitor.get("/api/v1/network").1["sessions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    monitor.stop();
    let db = Connection::open(root.join("loralab.sqlite3")).unwrap();
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
            r.get::<_, usize>(0)
        })
        .unwrap(),
        0
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM logical_frames", [], |r| r
            .get::<_, u64>(0))
            .unwrap(),
        3
    );
    assert_eq!(
        db.query_row(
            "SELECT count(*) FROM downlink_attempts WHERE kind='uplink_ack'",
            [],
            |r| r.get::<_, u64>(0)
        )
        .unwrap(),
        1
    );
}

#[test]
fn schema_2_copy_upgrades_atomically_and_a_failed_write_cannot_schedule() {
    let work = WorkDir::create();
    let root = &work.0;
    let copy = root.join("loralab.sqlite3");
    let original = root.join("schema-2.sqlite3");
    {
        let db = Connection::open(&original).unwrap();
        db.execute_batch(concat!(
            include_str!("../src/schema.sql"),
            "INSERT INTO schema_migrations VALUES(1,1);
             INSERT INTO gateways(gateway_id,eui) VALUES(1,'00000000000000a1');
             INSERT INTO sessions(id,started_at,version) VALUES('old',1,'0.2');
             INSERT INTO receptions(id,session_id,seq,gateway_id,received_at_ms,source,size_bytes)
                  VALUES(42,'old',1,1,1,'external',4);",
            include_str!("../src/schema_v2.sql"),
            "INSERT INTO schema_migrations VALUES(2,2);
             CREATE TRIGGER fail_v3 BEFORE INSERT ON schema_migrations WHEN new.version=3 BEGIN
                 SELECT RAISE(ABORT,'fixture migration');
             END;"
        ))
        .unwrap();
    }
    fs::copy(&original, &copy).unwrap();
    assert!(!Server::command(root, "monitor").status().unwrap().success());
    {
        let db = Connection::open(&copy).unwrap();
        assert_eq!(
            db.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM sqlite_master WHERE name='network_sessions'",
                [],
                |r| r.get::<_, u32>(0)
            )
            .unwrap(),
            0
        );
        db.execute_batch("DROP TRIGGER fail_v3;").unwrap();
    }
    let mut a = Gateway::bind(0xa1);
    let b = Gateway::bind(0xa2);
    let config = include_str!("fixtures/network.toml")
        .replace("port = 31001", &format!("port = {}", a.port()))
        .replace("port = 31002", &format!("port = {}", b.port()));
    fs::write(root.join("network.toml"), config).unwrap();
    let mut server = Server::start(root, "local-test");
    assert_eq!(
        server.get("/api/v1/receptions/42").1["frame"]["parse_status"],
        "unavailable"
    );
    let db = Connection::open(&copy).unwrap();
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
            .unwrap(),
        3
    );
    db.execute_batch(
        "CREATE TRIGGER fail_join BEFORE INSERT ON join_requests BEGIN
                      SELECT RAISE(ABORT,'fixture write'); END;",
    )
    .unwrap();
    a.pull(&server);
    let join = request(DEV_EUI, 7, key());
    a.push(&server, &join, 0);
    assert!(!server.child.wait().unwrap().success());
    a.quiet();
    for table in ["join_requests", "network_sessions", "downlink_attempts"] {
        assert_eq!(
            db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                .get::<_, u32>(0))
                .unwrap(),
            0
        );
    }
    assert_eq!(
        db.query_row(
            "SELECT last_dev_nonce FROM devices WHERE dev_eui=?",
            [DEV_EUI],
            |r| r.get::<_, Option<u16>>(0)
        )
        .unwrap(),
        None
    );
    db.execute_batch("DROP TRIGGER fail_join;").unwrap();
    let mut server = Server::start(root, "local-test");
    a.pull(&server);
    a.push(&server, &join, 0);
    let (_, pkt) = a.downlink();
    assert_eq!(pkt["tmst"], 5_000_000);
    server.stop();
    let source = Connection::open(&original).unwrap();
    assert_eq!(
        source
            .query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
            .unwrap(),
        2
    );
}
