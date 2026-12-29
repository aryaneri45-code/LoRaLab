use super::*;
fn get(state: &Mutex<State>, peer: SocketAddr, endpoint: &Endpoint, path: &str) -> Value {
    web::legacy(path, peer, state, endpoint).unwrap()
}

#[test]
fn interleaved_sources_have_independent_receipts_and_shared_api() {
    let state = Mutex::new(State::default());
    let endpoint = Endpoint {
        udp: "127.0.0.1:32510".parse().unwrap(),
        http: "127.0.0.1:32511".parse().unwrap(),
        session_id: "test".into(),
    };
    let peers: [SocketAddr; 2] = [
        "127.0.0.1:20001".parse().unwrap(),
        "127.0.0.1:20002".parse().unwrap(),
    ];
    let api = || get(&state, peers[0], &endpoint, "/api");
    let receipt = |p: SocketAddr| get(&state, p, &endpoint, &format!("/api/simulasi/{}", p.port()));
    assert_eq!(
        api(),
        json!({"host":"127.0.0.1","udp_port":32510,"http_port":32511,"session_id":"test","total":0,"pull":0,"push":0,"rows":[],"last":null,"eui":null})
    );
    let start = peers.map(receipt);
    for (msg, ack) in simulation_packets() {
        for peer in peers {
            assert_eq!(state.lock().unwrap().receive(peer, &msg, 123), Some(ack));
        }
    }
    for (peer, before) in peers.into_iter().zip(start) {
        let mut after = receipt(peer);
        verify_simulation(&before, &after).unwrap();
        after["session_id"] = json!("restart");
        assert!(verify_simulation(&before, &after).is_err());
        after["session_id"] = before["session_id"].clone();
        after["pull"] = json!(2);
        assert!(verify_simulation(&before, &after).is_err());
    }
    let result = api();
    for (k, v) in [("push", 4), ("pull", 2), ("total", 4)] {
        assert_eq!(result[k], v);
    }
    for (i, row) in result["rows"].as_array().unwrap().iter().enumerate() {
        let (rate, rssi) = if i % 2 == 0 {
            ("SF9BW125", -87.)
        } else {
            ("SF7BW125", -71.)
        };
        assert_eq!(
            *row,
            json!({"id":4-i,"eui":"0000000000000001","freq":922.8,"rate":rate,"rssi":rssi,"snr":9.5,"crc":1,"time":123,"size":4})
        );
    }
}
#[test]
fn cli_config_accepts_spaced_directory_and_rejects_bad_ports() {
    let parse = |args: &[&str]| Config::load(args.iter().map(std::ffi::OsString::from));
    let c = parse(&[
        "--data-dir",
        "uji lokal",
        "--udp-port",
        "0",
        "--http-port",
        "32000",
    ])
    .unwrap();
    assert_eq!(c.data_dir, std::path::Path::new("uji lokal"));
    assert_eq!(c.udp.port(), 0);
    assert_eq!(c.http.port(), 32000);
    assert_eq!(parse(&[]).unwrap().udp.port(), 1701);
    assert_eq!(parse(&[]).unwrap().http.port(), 3000);
    for args in [
        &["--udp-port", "65536"][..],
        &["--http-port"],
        &["--http-port", "0", "--http-port", "1"],
    ] {
        assert!(parse(args).is_err());
    }
}
