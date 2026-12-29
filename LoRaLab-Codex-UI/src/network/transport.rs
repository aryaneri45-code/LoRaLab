use super::profile::NetworkConfig;
use base64::{engine::general_purpose::STANDARD, Engine};
use lrwn::region::{DataRateModulation, LoraDataRate, MacVersion, Revision};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    io::{self, Read},
    net::{SocketAddr, UdpSocket},
    time::{Duration, Instant},
};

const ROUTE_TTL: Duration = Duration::from_secs(45);
const ACK_TIMEOUT: Duration = Duration::from_secs(2);
const SEND_GUARD: Duration = Duration::from_millis(100);
const MAX_PENDING: usize = 128;

#[derive(Clone, Copy)]
struct Radio {
    tmst: u32,
    frequency: u32,
    rate: u8,
}

impl Radio {
    fn from_reception(cfg: &NetworkConfig, row: &Value, tmst: Option<u32>) -> Option<Self> {
        let tmst = tmst?;
        let freq = row["freq"].as_f64()? * 1e6;
        if !(0.0..=f64::from(u32::MAX)).contains(&freq) {
            return None;
        }
        let frequency = freq.round() as u32;
        if !cfg.profile.channels_hz.contains(&frequency) {
            return None;
        }
        let (sf, bw) = row["rate"].as_str()?.strip_prefix("SF")?.split_once("BW")?;
        let modulation = DataRateModulation::Lora(LoraDataRate {
            spreading_factor: sf.parse().ok()?,
            bandwidth: bw.parse::<u32>().ok()?.checked_mul(1000)?,
            coding_rate: "4/5".into(),
        });
        let rate = cfg.region.get_data_rate_index(true, &modulation).ok()?;
        if !(2..=5).contains(&rate) {
            return None;
        }
        let max = cfg
            .region
            .get_max_payload_size(MacVersion::LORAWAN_1_0_4, Revision::RP002_1_0_4, rate)
            .ok()?;
        if row["size"].as_u64()? as usize > max.m + 5 {
            return None;
        }
        Some(Self {
            tmst,
            frequency,
            rate,
        })
    }
}

pub struct Downlink {
    pub session: i64,
    pub reception: i64,
    pub kind: &'static str,
    pub frame: Option<i64>,
    pub bytes: Vec<u8>,
}

pub struct Context<'a> {
    pub eui: &'a str,
    pub row: &'a Value,
    pub tmst: Option<u32>,
    pub received: Instant,
    pub received_ms: u64,
}

struct Packet {
    eui: String,
    radio: Radio,
    received: Instant,
    received_ms: u64,
    downlink: Downlink,
}

#[derive(Debug)]
struct Window {
    number: u8,
    frequency: u32,
    datr: String,
    tmst: u32,
    at: Instant,
    at_ms: u64,
}

impl Packet {
    fn window(&self, cfg: &NetworkConfig, number: u8) -> Option<Window> {
        let second = number == 2;
        let defaults = cfg.region.get_defaults();
        let delay = match (self.downlink.kind, second) {
            ("join_accept", false) => defaults.join_accept_delay1,
            ("join_accept", true) => defaults.join_accept_delay2,
            (_, _) => Duration::from_secs(u64::from(cfg.profile.rx_delay_s) + u64::from(second)),
        };
        let (frequency, dr) = if second {
            (cfg.profile.rx2_hz, cfg.profile.rx2_dr)
        } else {
            (
                cfg.region
                    .get_rx1_frequency_for_uplink_frequency(self.radio.frequency)
                    .ok()?,
                cfg.region
                    .get_rx1_data_rate_index(self.radio.rate, usize::from(cfg.profile.rx1_offset))
                    .ok()?,
            )
        };
        let DataRateModulation::Lora(rate) = cfg.region.get_data_rate(dr).ok()? else {
            return None;
        };
        Some(Window {
            number,
            frequency,
            datr: format!("SF{}BW{}", rate.spreading_factor, rate.bandwidth / 1000),
            tmst: self.radio.tmst.wrapping_add(delay.as_micros() as u32),
            at: self.received + delay,
            at_ms: self.received_ms.saturating_add(delay.as_millis() as u64),
        })
    }
}

#[derive(Clone, Copy)]
struct Route {
    peer: SocketAddr,
    updated: Instant,
}

pub struct Scheduled {
    attempt_id: i64,
    packet: Packet,
    window: Window,
    token: u16,
    peer: SocketAddr,
}

impl Scheduled {
    fn datagram(&self, cfg: &NetworkConfig) -> Vec<u8> {
        let [high, low] = self.token.to_be_bytes();
        let mut bytes = vec![2, high, low, 3];
        let txpk = json!({"txpk": {
            "imme": false, "tmst": self.window.tmst, "freq": f64::from(self.window.frequency) / 1e6,
            "rfch": cfg.rf_chain(&self.packet.eui).expect("rute terdaftar"), "powe": cfg.profile.tx_power_dbm, "modu": "LORA", "datr": self.window.datr,
            "codr": "4/5", "ipol": true, "size": self.packet.downlink.bytes.len(),
            "data": STANDARD.encode(&self.packet.downlink.bytes)
        }});
        bytes.extend_from_slice(txpk.to_string().as_bytes());
        bytes
    }
}

pub struct Transport {
    routes: BTreeMap<String, Route>,
    pending: BTreeMap<u16, (Scheduled, Instant)>,
    next_token: u16,
}

impl Transport {
    pub fn new() -> io::Result<Self> {
        let mut seed = [0; 2];
        std::fs::File::open("/dev/urandom")?.read_exact(&mut seed)?;
        Ok(Self {
            routes: BTreeMap::new(),
            pending: BTreeMap::new(),
            next_token: u16::from_ne_bytes(seed),
        })
    }

    pub fn pull(&mut self, eui: &str, peer: SocketAddr, now: Instant) {
        self.routes.insert(eui.into(), Route { peer, updated: now });
    }

    pub fn plan(
        &mut self,
        c: &Connection,
        cfg: &NetworkConfig,
        dl: Downlink,
        context: Context<'_>,
        now: Instant,
        queued: usize,
    ) -> rusqlite::Result<Option<Scheduled>> {
        let Some(radio) = Radio::from_reception(cfg, context.row, context.tmst) else {
            fail(c, &dl, context.eui, "invalid_radio_metadata")?;
            return Ok(None);
        };
        if self.pending.len() + queued >= MAX_PENDING {
            fail(c, &dl, context.eui, "downlink_queue_full")?;
            return Ok(None);
        }
        self.schedule(
            c,
            cfg,
            Packet {
                eui: context.eui.into(),
                radio,
                received: context.received,
                received_ms: context.received_ms,
                downlink: dl,
            },
            1,
            now,
        )
    }

    fn schedule(
        &mut self,
        c: &Connection,
        cfg: &NetworkConfig,
        packet: Packet,
        first: u8,
        now: Instant,
    ) -> rusqlite::Result<Option<Scheduled>> {
        let dl = &packet.downlink;
        let Some(route) = self
            .routes
            .get(&packet.eui)
            .copied()
            .filter(|r| now.saturating_duration_since(r.updated) < ROUTE_TTL)
        else {
            fail(c, dl, &packet.eui, "route_missing")?;
            return Ok(None);
        };
        let Some(window) = (first..=2).find_map(|n| {
            packet
                .window(cfg, n)
                .filter(|w| w.at.saturating_duration_since(now) >= SEND_GUARD)
        }) else {
            fail(c, dl, &packet.eui, "deadline_missed")?;
            return Ok(None);
        };
        let token = loop {
            self.next_token = self.next_token.wrapping_add(1);
            if !self.pending.contains_key(&self.next_token) {
                break self.next_token;
            }
        };
        c.execute(
            "INSERT INTO downlink_attempts(network_session_id,reception_id,gateway_eui,kind,
                logical_frame_id,window,token,target_tmst,target_at,freq_hz,datr,status) VALUES(?,?,?,?,?,?,?,?,?,?,?,'scheduled')",
            params![dl.session,dl.reception,packet.eui,dl.kind,dl.frame,
                window.number,token,window.tmst,window.at_ms,window.frequency,window.datr],
        )?;
        Ok(Some(Scheduled {
            attempt_id: c.last_insert_rowid(),
            packet,
            window,
            token,
            peer: route.peer,
        }))
    }

    pub fn dispatch(
        &mut self,
        c: &Connection,
        cfg: &NetworkConfig,
        udp: &UdpSocket,
        send: Scheduled,
    ) -> rusqlite::Result<()> {
        let now = Instant::now();
        if send.window.at.saturating_duration_since(now) < SEND_GUARD {
            return update(c, send.attempt_id, "failed", Some("deadline_missed"), None);
        }
        if !still_current(c, &send.packet.downlink)? {
            return update(
                c,
                send.attempt_id,
                "failed",
                Some("decision_superseded"),
                None,
            );
        }
        if !cfg.allows(&send.packet.eui, send.peer)
            || !super::gateway_available(c, &send.packet.eui)?
        {
            return update(c, send.attempt_id, "failed", Some("route_disabled"), None);
        }
        if udp.send_to(&send.datagram(cfg), send.peer).is_err() {
            return update(c, send.attempt_id, "failed", Some("send_failed"), None);
        }
        c.execute(
            "UPDATE downlink_attempts SET status='sent',sent_at=? WHERE id=?",
            params![crate::now_ms(), send.attempt_id],
        )?;
        self.pending.insert(send.token, (send, now + ACK_TIMEOUT));
        Ok(())
    }

    pub fn ack(
        &mut self,
        c: &mut Connection,
        cfg: &NetworkConfig,
        peer: SocketAddr,
        bytes: &[u8],
        now: Instant,
        time: u64,
    ) -> rusqlite::Result<Option<Scheduled>> {
        let Some((eui, token, code)) = decode_ack(bytes) else {
            return Ok(None);
        };
        let matches = self
            .pending
            .get(&token)
            .is_some_and(|(p, until)| p.peer == peer && p.packet.eui == eui && now <= *until);
        if !matches {
            return Ok(None);
        }
        let (send, _) = self.pending.remove(&token).unwrap();
        let tx = c.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let status = if code == "NONE" {
            "queued"
        } else {
            "gateway_rejected"
        };
        update(&tx, send.attempt_id, status, Some(code), Some(time))?;
        let retryable = matches!(
            code,
            "TOO_LATE" | "TOO_EARLY" | "COLLISION_PACKET" | "COLLISION_BEACON"
        );
        let retry = if retryable
            && send.window.number == 1
            && super::gateway_available(&tx, &eui)?
            && still_current(&tx, &send.packet.downlink)?
        {
            self.schedule(&tx, cfg, send.packet, 2, now)?
        } else {
            None
        };
        tx.commit()?;
        Ok(retry)
    }

    pub fn expire(&mut self, c: &Connection, now: Instant) -> rusqlite::Result<()> {
        let mut result = Ok(());
        self.pending.retain(|_, (send, until)| {
            if now <= *until || result.is_err() {
                return true;
            }
            result = update(
                c,
                send.attempt_id,
                "ack_timeout",
                Some("tx_ack_missing"),
                None,
            );
            false
        });
        result
    }
}

fn still_current(c: &Connection, downlink: &Downlink) -> rusqlite::Result<bool> {
    match downlink.frame {
        None => c.query_row(
            "SELECT state='pending' FROM network_sessions WHERE id=?",
            [downlink.session],
            |r| r.get(0),
        ),
        Some(frame) => c.query_row(
            "SELECT s.state='active' AND s.fcnt_up=f.fcnt_up
             FROM network_sessions s JOIN logical_frames f ON f.network_session_id=s.id
             WHERE s.id=? AND f.id=?",
            params![downlink.session, frame],
            |r| r.get(0),
        ),
    }
}

pub fn matches_profile(cfg: &NetworkConfig, row: &Value) -> bool {
    Radio::from_reception(cfg, row, Some(0)).is_some()
}

fn fail(c: &Connection, downlink: &Downlink, eui: &str, reason: &str) -> rusqlite::Result<()> {
    c.execute(
        "INSERT INTO downlink_attempts(network_session_id,reception_id,gateway_eui,kind,logical_frame_id,status,reason)
         VALUES(?,?,?,?,?,'failed',?)",
        params![downlink.session,downlink.reception,eui,downlink.kind,downlink.frame,reason],
    )?;
    Ok(())
}

fn update(
    c: &Connection,
    id: i64,
    status: &str,
    reason: Option<&str>,
    ack_at: Option<u64>,
) -> rusqlite::Result<()> {
    c.execute(
        "UPDATE downlink_attempts SET status=?,reason=?,ack_at=? WHERE id=?",
        params![status, reason, ack_at, id],
    )?;
    Ok(())
}

fn decode_ack(bytes: &[u8]) -> Option<(String, u16, &'static str)> {
    if bytes.len() < 12 || bytes[0] != 2 || bytes[3] != 5 || bytes.len() > 1024 {
        return None;
    }
    let token = u16::from_be_bytes(bytes[1..3].try_into().ok()?);
    let eui = format!("{:016x}", u64::from_be_bytes(bytes[4..12].try_into().ok()?));
    let code = if bytes.len() == 12 {
        "NONE"
    } else {
        let v: Value = serde_json::from_slice(&bytes[12..]).ok()?;
        match v["txpk_ack"]["error"].as_str()? {
            "NONE" => "NONE",
            "TOO_LATE" => "TOO_LATE",
            "TOO_EARLY" => "TOO_EARLY",
            "COLLISION_PACKET" => "COLLISION_PACKET",
            "COLLISION_BEACON" => "COLLISION_BEACON",
            "TX_FREQ" => "TX_FREQ",
            "TX_POWER" => "TX_POWER",
            "GPS_UNLOCKED" => "GPS_UNLOCKED",
            _ => "unknown_gateway_error",
        }
    };
    Some((eui, token, code))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::{
        join::tests::{memory_db, observation},
        profile::Mode,
        provision,
    };

    use crate::otaa_fixture::DEV_EUI;

    const EUI: &str = "00000000000000a1";

    #[test]
    fn class_a_windows_map_and_wrap_concentrator_clock() {
        let cfg = config();
        let now = Instant::now();
        let packet = Packet {
            eui: EUI.into(),
            radio: Radio {
                tmst: u32::MAX - 999,
                frequency: 923_400_000,
                rate: 5,
            },
            received: now,
            received_ms: 1_000,
            downlink: downlink(),
        };
        let rx1 = packet.window(&cfg, 1).unwrap();
        let rx2 = packet.window(&cfg, 2).unwrap();
        assert_eq!(
            (
                rx1.number,
                rx1.tmst,
                rx1.frequency,
                rx1.datr.as_str(),
                rx1.at_ms
            ),
            (1, 4_999_000, 923_400_000, "SF7BW125", 6_000)
        );
        assert_eq!(
            (
                rx2.number,
                rx2.tmst,
                rx2.frequency,
                rx2.datr.as_str(),
                rx2.at_ms
            ),
            (2, 5_999_000, 923_200_000, "SF10BW125", 7_000)
        );
    }

    fn config() -> NetworkConfig {
        NetworkConfig::parse(
            Mode::LocalTest,
            "127.0.0.1:0".parse().unwrap(),
            include_str!("../../tests/fixtures/network.toml"),
        )
        .unwrap()
    }

    fn downlink() -> Downlink {
        Downlink {
            session: 1,
            reception: 1,
            kind: "join_accept",
            frame: None,
            bytes: vec![32; 17],
        }
    }

    fn ack(token: u16, gateway: u8, code: &str) -> Vec<u8> {
        let [a, b] = token.to_be_bytes();
        let mut bytes = vec![2, a, b, 5, 0, 0, 0, 0, 0, 0, 0, gateway];
        bytes.extend_from_slice(json!({"txpk_ack":{"error":code}}).to_string().as_bytes());
        bytes
    }

    #[test]
    fn route_deadline_ack_and_fallback_are_separate() {
        let cfg = config();
        let mut db = Connection::open_in_memory().unwrap();
        memory_db(&db);
        let tx = db.transaction().unwrap();
        provision(&tx, &cfg).unwrap();
        observation(&tx, 1);
        tx.execute(
            "INSERT INTO network_sessions(id,dev_eui,dev_nonce,state,created_at)
            VALUES(1,?,0,'pending',1)",
            [DEV_EUI],
        )
        .unwrap();
        tx.commit().unwrap();
        let clock = Instant::now();
        let peer = "127.0.0.1:31001".parse().unwrap();
        let unrelated = "127.0.0.1:31337".parse().unwrap();
        let radio = json!({"freq":923.4,"rate":"SF7BW125","size":23});
        let ctx = || Context {
            eui: EUI,
            row: &radio,
            tmst: Some(1000),
            received: clock,
            received_ms: 1,
        };
        let mut transport = Transport::new().unwrap();
        assert!(transport
            .plan(&db, &cfg, downlink(), ctx(), clock, 0)
            .unwrap()
            .is_none());
        transport.pull(EUI, peer, clock);
        assert!(transport
            .plan(
                &db,
                &cfg,
                downlink(),
                ctx(),
                clock + Duration::from_secs(7),
                0
            )
            .unwrap()
            .is_none());
        let first = transport
            .plan(&db, &cfg, downlink(), ctx(), clock, 0)
            .unwrap()
            .unwrap();
        assert_eq!(first.window.number, 1);
        let datagram = first.datagram(&cfg);
        assert_eq!(datagram[0], 2);
        assert_eq!(datagram[3], 3);
        let v: Value = serde_json::from_slice(&datagram[4..]).unwrap();
        assert_eq!(v["txpk"]["tmst"], 5_001_000);
        let token = first.token;
        transport
            .pending
            .insert(token, (first, clock + ACK_TIMEOUT));
        for (p, data) in [
            (unrelated, ack(token, 0xa1, "NONE")),
            (peer, ack(token, 0xa2, "NONE")),
            (peer, ack(token.wrapping_add(1), 0xa1, "NONE")),
        ] {
            assert!(transport
                .ack(&mut db, &cfg, p, &data, clock, 10)
                .unwrap()
                .is_none());
            assert!(transport.pending.contains_key(&token));
        }
        let fallback = transport
            .ack(
                &mut db,
                &cfg,
                peer,
                &ack(token, 0xa1, "TOO_LATE"),
                clock,
                10,
            )
            .unwrap()
            .unwrap();
        assert_eq!(fallback.window.number, 2);
        let token = fallback.token;
        transport
            .pending
            .insert(token, (fallback, clock + ACK_TIMEOUT));
        assert!(transport
            .ack(
                &mut db,
                &cfg,
                peer,
                &ack(token, 0xa1, "TX_POWER"),
                clock,
                11
            )
            .unwrap()
            .is_none());
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM network_sessions WHERE state='active'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
        let reasons = db
            .prepare("SELECT reason FROM downlink_attempts ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(
            reasons,
            ["route_missing", "deadline_missed", "TOO_LATE", "TX_POWER"]
        );
        let scheduled = transport
            .plan(
                &db,
                &cfg,
                downlink(),
                ctx(),
                clock + Duration::from_secs(5),
                0,
            )
            .unwrap()
            .unwrap();
        assert_eq!(scheduled.window.number, 2);
        transport
            .pending
            .insert(scheduled.token, (scheduled, clock + ACK_TIMEOUT));
        transport
            .expire(&db, clock + ACK_TIMEOUT + Duration::from_millis(1))
            .unwrap();
        assert!(transport.pending.is_empty());
        assert_eq!(
            db.query_row(
                "SELECT status FROM downlink_attempts ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "ack_timeout"
        );
    }
}
