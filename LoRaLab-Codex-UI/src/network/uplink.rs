use super::{profile::NetworkConfig, transport::Downlink, Secrets};
use lrwn::{
    keys, AES128Key, DevAddr, FCtrl, FRMPayload, FType, MACCommandSet, MACPayload, MACVersion,
    Major, Payload, PhyPayload, EUI64, FHDR, MHDR,
};
use rusqlite::{params, Connection, Transaction};
use sha2::{Digest, Sha256};

const MAX_GAP: u32 = 16_384;
const OBSERVATION_WINDOW_MS: u64 = 1_000;
const RETRANSMISSION_LIMIT_MS: u64 = 30_000;

struct Session {
    id: i64,
    dev_nonce: u16,
    pending: bool,
    last: Option<u32>,
}

fn continue_counter(last: Option<u32>, low: u16) -> Option<u32> {
    let low = u32::from(low);
    let Some(last) = last else {
        return (low <= MAX_GAP).then_some(low);
    };
    let mut candidate = (last & 0xffff_0000) | low;
    if candidate < last {
        candidate = candidate.checked_add(0x10000)?;
    }
    (candidate - last <= MAX_GAP).then_some(candidate)
}

pub fn record(
    c: &Connection,
    reception: i64,
    frame: Option<i64>,
    status: &str,
) -> rusqlite::Result<Option<Downlink>> {
    c.execute(
        "INSERT INTO uplink_decisions VALUES(?,?,?)",
        params![reception, frame, status],
    )?;
    Ok(None)
}

pub fn recover(c: &Connection) -> rusqlite::Result<()> {
    // An active counter and its last logical frame are committed in the same transaction.
    // A mismatch cannot be repaired by guessing the epoch of the next uplink.
    c.execute(
        "UPDATE network_sessions SET state='retired',stop_reason='counter_state_inconsistent'
         WHERE (state='active' AND (fcnt_up IS NULL OR fcnt_up IS NOT
              (SELECT max(f.fcnt_up) FROM logical_frames f WHERE f.network_session_id=network_sessions.id)))
            OR (state='pending' AND fcnt_up IS NOT NULL)",
        [],
    )?;
    Ok(())
}

pub fn receive(
    tx: &Transaction<'_>,
    cfg: &NetworkConfig,
    secrets: &Secrets,
    reception: i64,
    now: u64,
    raw: &[u8],
) -> rusqlite::Result<Option<Downlink>> {
    let Ok(mut phy) = PhyPayload::from_slice(raw) else {
        return record(tx, reception, None, "malformed");
    };
    let confirmed = match phy.mhdr.f_type {
        FType::ConfirmedDataUp => true,
        FType::UnconfirmedDataUp => false,
        _ => return record(tx, reception, None, "malformed"),
    };
    let Payload::MACPayload(mac) = &phy.payload else {
        return record(tx, reception, None, "malformed");
    };
    let dev_addr = mac.fhdr.devaddr;
    let address = dev_addr.to_string();
    let low = mac.fhdr.f_cnt as u16;
    let port = mac.f_port;
    let application_eligible =
        port.is_some_and(|p| (1..=223).contains(&p)) && mac.frm_payload.is_some();
    if (port == Some(0) && mac.fhdr.f_ctrl.f_opts_len > 0) || mac.fhdr.f_ctrl.f_pending {
        return record(tx, reception, None, "unsupported_mac");
    }
    let mut statement = tx.prepare_cached(
        "SELECT s.id,s.dev_nonce,s.state,s.fcnt_up,d.dev_eui
         FROM network_sessions s JOIN devices d ON d.dev_eui=s.dev_eui
         WHERE d.dev_addr=? AND NOT d.archived AND
         (s.state='active' OR (s.state='pending' AND EXISTS (
             SELECT 1 FROM downlink_attempts a WHERE a.network_session_id=s.id
             AND a.kind='join_accept' AND a.sent_at IS NOT NULL AND a.target_at<=?
             AND a.status IN ('sent','queued','ack_timeout','interrupted'))))
         ORDER BY s.id DESC",
    )?;
    let candidates = statement.query_map(params![address, now], |r| {
        Ok((
            Session {
                id: r.get(0)?,
                dev_nonce: r.get(1)?,
                pending: r.get::<_, String>(2)? == "pending",
                last: r.get(3)?,
            },
            r.get::<_, String>(4)?,
        ))
    })?;
    let mut had_session = false;
    let mut had_counter = false;
    let mut authenticated = None;
    for candidate in candidates {
        let (session, eui) = candidate?;
        let device = cfg
            .active_device(&eui)
            .ok_or(rusqlite::Error::InvalidQuery)?;
        let root = secrets
            .get(&device.key_ref)
            .ok_or(rusqlite::Error::InvalidQuery)?;
        had_session = true;
        let Some(counter) = continue_counter(session.last, low) else {
            continue;
        };
        had_counter = true;
        let join_eui: EUI64 = device
            .join_eui
            .parse()
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        let net_id = cfg
            .profile
            .net_id
            .parse()
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        let key = keys::get_f_nwk_s_int_key(
            false,
            root,
            &net_id,
            &join_eui,
            session.id as u32,
            session.dev_nonce,
        )
        .map_err(|_| rusqlite::Error::InvalidQuery)?;
        let Payload::MACPayload(mac) = &mut phy.payload else {
            unreachable!()
        };
        mac.fhdr.f_cnt = counter;
        if phy
            .validate_uplink_data_mic(MACVersion::LoRaWAN1_0, 0, 0, 0, &key, &key)
            .unwrap_or(false)
        {
            if authenticated.is_some() {
                return record(tx, reception, None, "session_ambiguous");
            }
            authenticated = Some((session, eui, counter, key));
        }
    }
    let Some((session, eui, counter, key)) = authenticated else {
        let code = if had_counter {
            "invalid_mic"
        } else if had_session {
            "counter_outside_window"
        } else {
            "no_session"
        };
        return record(tx, reception, None, code);
    };
    let digest = Sha256::digest(raw);
    if session.last == Some(counter) {
        let (frame, first, previous): (i64,u64,Vec<u8>) = tx.query_row(
            "SELECT id,first_at,digest FROM logical_frames WHERE network_session_id=? AND fcnt_up=?",
            params![session.id,counter], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
        )?;
        if &digest[..] != previous.as_slice() {
            return record(tx, reception, None, "counter_already_seen");
        }
        let elapsed = now.saturating_sub(first);
        if elapsed <= OBSERVATION_WINDOW_MS {
            return record(tx, reception, Some(frame), "duplicate_observation");
        }
        let retry_min = (u64::from(cfg.profile.rx_delay_s) + 2) * 1_000;
        if confirmed && (retry_min..=RETRANSMISSION_LIMIT_MS.max(retry_min)).contains(&elapsed) {
            let earlier_ack: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM downlink_attempts WHERE logical_frame_id=?
                 AND status IN ('scheduled','sent','queued','ack_timeout','interrupted'))",
                [frame],
                |r| r.get(0),
            )?;
            record(tx, reception, Some(frame), "confirmed_retransmission")?;
            if !earlier_ack {
                return confirmation(tx, session.id, frame, reception, dev_addr, &key);
            }
            return Ok(None);
        }
        return record(tx, reception, None, "counter_already_seen");
    }
    if session.pending {
        tx.execute(
            "UPDATE network_sessions SET state='retired',stop_reason='superseded'
             WHERE dev_eui=? AND state='active'",
            [&eui],
        )?;
        tx.execute(
            "UPDATE network_sessions SET state='active',activated_at=? WHERE id=?",
            params![now, session.id],
        )?;
    }
    tx.execute(
        "UPDATE network_sessions SET fcnt_up=? WHERE id=?",
        params![counter, session.id],
    )?;
    tx.execute(
        "INSERT INTO logical_frames(network_session_id,fcnt_up,first_reception_id,first_at,digest,confirmed,fport,application_eligible)
         VALUES(?,?,?,?,?,?,?,?)",
        params![session.id,counter,reception,now,&digest[..],confirmed,port,application_eligible],
    )?;
    let frame = tx.last_insert_rowid();
    record(tx, reception, Some(frame), "accepted")?;
    crate::application::ingest(tx, frame, || {
        if cfg.mode != super::profile::Mode::LocalTest || port != Some(1) || !application_eligible {
            return None;
        }
        let device = cfg.active_device(&eui)?;
        let app_key = keys::get_app_s_key(
            false,
            secrets.get(&device.key_ref)?,
            &cfg.profile.net_id.parse().ok()?,
            &device.join_eui.parse().ok()?,
            session.id as u32,
            session.dev_nonce,
        )
        .ok()?;
        let Payload::MACPayload(mac) = &mut phy.payload else {
            return None;
        };
        mac.fhdr.f_cnt = counter;
        phy.decrypt_frm_payload(&app_key).ok()?;
        match phy.payload {
            Payload::MACPayload(MACPayload {
                frm_payload: Some(FRMPayload::Raw(bytes)),
                ..
            }) => Some(bytes),
            _ => None,
        }
    })?;
    if confirmed {
        confirmation(tx, session.id, frame, reception, dev_addr, &key)
    } else {
        Ok(None)
    }
}

fn confirmation(
    c: &Connection,
    session: i64,
    frame: i64,
    reception: i64,
    dev_addr: DevAddr,
    key: &AES128Key,
) -> rusqlite::Result<Option<Downlink>> {
    let counter: u64 = c.query_row(
        "SELECT next_fcnt_down FROM network_sessions WHERE id=?",
        [session],
        |r| r.get(0),
    )?;
    let Ok(counter) = u32::try_from(counter) else {
        c.execute("UPDATE network_sessions SET state='retired',stop_reason='down_counter_exhausted' WHERE id=?",[session])?;
        return Ok(None);
    };
    let mut phy = PhyPayload {
        mhdr: MHDR {
            f_type: FType::UnconfirmedDataDown,
            major: Major::LoRaWANR1,
        },
        payload: Payload::MACPayload(MACPayload {
            fhdr: FHDR {
                devaddr: dev_addr,
                f_ctrl: FCtrl {
                    ack: true,
                    ..FCtrl::default()
                },
                f_cnt: counter,
                f_opts: MACCommandSet::new(Vec::new()),
            },
            f_port: None,
            frm_payload: None,
        }),
        mic: None,
    };
    let bytes = (|| {
        phy.set_downlink_data_mic(MACVersion::LoRaWAN1_0, 0, key)?;
        phy.to_vec()
    })()
    .map_err(|_| rusqlite::Error::InvalidQuery)?;
    c.execute(
        "UPDATE network_sessions SET next_fcnt_down=next_fcnt_down+1 WHERE id=?",
        [session],
    )?;
    Ok(Some(Downlink {
        session,
        reception,
        kind: "uplink_ack",
        frame: Some(frame),
        bytes,
    }))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::network::{
        join::tests::{memory_db, observation},
        profile::Mode,
        provision,
    };
    use crate::otaa_fixture::{key, payload, DEV_EUI};

    pub(crate) fn fixture() -> (NetworkConfig, Secrets) {
        let cfg = NetworkConfig::parse(
            Mode::LocalTest,
            "127.0.0.1:0".parse().unwrap(),
            include_str!("../../tests/fixtures/network.toml"),
        )
        .unwrap();
        (cfg, Secrets::from([("synthetic-device".into(), key())]))
    }

    pub(crate) fn pending(c: &Connection, session: i64, nonce: u16, rx: i64) {
        c.execute(
            "INSERT INTO network_sessions(id,dev_eui,dev_nonce,state,created_at)
            VALUES(?,?,?,'pending',1)",
            params![session, DEV_EUI, nonce],
        )
        .unwrap();
        c.execute("INSERT INTO downlink_attempts(network_session_id,reception_id,gateway_eui,kind,status,sent_at,target_at)
            VALUES(?,?,'00000000000000a1','join_accept','queued',1,5)",params![session,rx]).unwrap();
    }

    #[test]
    fn reconstructs_rollover_and_rejects_unknown_epochs() {
        assert_eq!(continue_counter(None, 0), Some(0));
        assert_eq!(continue_counter(None, 65000), None);
        assert_eq!(continue_counter(Some(65535), 0), Some(65536));
        assert_eq!(continue_counter(Some(65535), 65535), Some(65535));
        assert_eq!(continue_counter(Some(65536), 65535), None);
        assert_eq!(continue_counter(Some(u32::MAX), 0), None);
    }

    #[test]
    fn application_events_follow_historical_binding() {
        let mut c = Connection::open_in_memory().unwrap();
        memory_db(&c);
        let (cfg, secrets) = fixture();
        let tx = c.transaction().unwrap();
        provision(&tx, &cfg).unwrap();
        for rx in 1..=4 {
            observation(&tx, rx);
        }
        pending(&tx, 1, 1, 1);
        tx.execute_batch("INSERT INTO applications(id,name,created_at) VALUES(1,'A',1),(2,'B',1);")
            .unwrap();
        receive(&tx, &cfg, &secrets, 2, 6, &payload(1, 1, 0, false)).unwrap();
        tx.execute(
            "INSERT INTO device_bindings(device_id,application_id,valid_from) VALUES(?,1,7)",
            [DEV_EUI],
        )
        .unwrap();
        receive(&tx, &cfg, &secrets, 3, 7, &payload(1, 1, 1, false)).unwrap();
        assert!(tx
            .execute(
                "INSERT INTO device_bindings(device_id,application_id,valid_from) VALUES(?,2,7)",
                [DEV_EUI]
            )
            .is_err());
        tx.execute("UPDATE device_bindings SET valid_to=8 WHERE id=1", [])
            .unwrap();
        assert!(tx.execute("INSERT INTO device_bindings(device_id,application_id,valid_from,valid_to) VALUES(?,2,6,8)",[DEV_EUI]).is_err());
        tx.execute(
            "INSERT INTO device_bindings(device_id,application_id,valid_from) VALUES(?,2,8)",
            [DEV_EUI],
        )
        .unwrap();
        receive(&tx, &cfg, &secrets, 4, 8, &payload(1, 1, 2, false)).unwrap();
        tx.commit().unwrap();
        for (app, counter) in [(1, 1), (2, 2)] {
            let result =
                crate::application::page(&mut c, &format!("application_id={app}"), false).unwrap();
            assert_eq!(result["total"], 1);
            assert_eq!(result["items"][0]["fcnt"], counter);
        }
    }

    #[test]
    fn application_events_distinguish_ports_and_require_valid_uplink() {
        use crate::otaa_fixture::payload_with;
        let mut c = Connection::open_in_memory().unwrap();
        memory_db(&c);
        let (cfg, secrets) = fixture();
        let tx = c.transaction().unwrap();
        provision(&tx, &cfg).unwrap();
        for rx in 1..=6 {
            observation(&tx, rx);
        }
        pending(&tx, 1, 1, 1);
        tx.execute("INSERT INTO applications VALUES(1,'A',1,NULL)", [])
            .unwrap();
        tx.execute(
            "INSERT INTO device_bindings(device_id,application_id,valid_from) VALUES(?,1,1)",
            [DEV_EUI],
        )
        .unwrap();
        for (counter, input) in [
            None,
            Some((0, &[2][..])),
            Some((1, &[1][..])),
            Some((2, &[1][..])),
        ]
        .into_iter()
        .enumerate()
        {
            receive(
                &tx,
                &cfg,
                &secrets,
                counter as i64 + 2,
                counter as u64 + 6,
                &payload_with(1, 1, counter as u32, false, input),
            )
            .unwrap();
        }
        receive(&tx, &cfg, &secrets, 6, 10, &payload(2, 2, 4, false)).unwrap();
        tx.commit().unwrap();
        let data = crate::application::page(&mut c, "", false).unwrap();
        assert_eq!(data["total"], 4);
        let status = data["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["fport"].as_u64(),
                    r["decode_status"].as_str().unwrap(),
                    r["reason"].as_str().unwrap(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            status,
            [
                (Some(2), "deferred", "unsupported_application_port"),
                (Some(1), "deferred", "application_profile_required"),
                (Some(0), "skipped", "mac_command"),
                (None, "skipped", "no_fport")
            ]
        );
    }

    #[test]
    fn dht22_fixture_decodes_after_mic_and_drops_plaintext_by_default() {
        use crate::otaa_fixture::payload_with;
        let mut c = Connection::open_in_memory().unwrap();
        memory_db(&c);
        let (cfg, secrets) = fixture();
        let tx = c.transaction().unwrap();
        provision(&tx, &cfg).unwrap();
        for rx in 1..=7 {
            observation(&tx, rx);
        }
        pending(&tx, 1, 1, 1);
        tx.execute("INSERT INTO applications VALUES(1,'A',1,NULL)", [])
            .unwrap();
        tx.execute(
            "INSERT INTO device_bindings(device_id,application_id,profile_version,valid_from)
            VALUES(?,1,1,1)",
            [DEV_EUI],
        )
        .unwrap();
        for (counter, input) in [
            [0x0b, 0x86, 0x20, 0x6c].as_slice(),
            &[0xff, 0x83, 0, 0],
            &[0, 0, 0x27, 0x10],
            &[0, 0, 0x27, 0x11],
            &[0, 0, 0],
        ]
        .into_iter()
        .enumerate()
        {
            receive(
                &tx,
                &cfg,
                &secrets,
                counter as i64 + 2,
                counter as u64 + 6,
                &payload_with(1, 1, counter as u32, false, Some((1, input))),
            )
            .unwrap();
        }
        receive(
            &tx,
            &cfg,
            &secrets,
            7,
            11,
            &payload_with(2, 2, 5, false, Some((1, &[0, 0, 0, 0]))),
        )
        .unwrap();
        assert_eq!(
            tx.query_row("SELECT count(*) FROM retained_fixtures", [], |r| r
                .get::<_, u64>(0))
                .unwrap(),
            0
        );
        tx.commit().unwrap();
        let data = crate::application::page(&mut c, "", false).unwrap();
        assert_eq!(data["total"], 5);
        let rows = data["items"].as_array().unwrap();
        assert_eq!(rows[0]["reason"], "invalid_sensor_length");
        assert_eq!(rows[0]["sensor_bytes"], 3);
        assert_eq!(rows[1]["reason"], "humidity_out_of_range");
        for (row, t, rh) in [
            (&rows[2], 0.0, 100.0),
            (&rows[3], -1.25, 0.0),
            (&rows[4], 29.5, 83.0),
        ] {
            assert_eq!(row["decode_status"], "decoded");
            assert_eq!(row["temperature_c"], t);
            assert_eq!(row["humidity_pct"], rh);
            assert_eq!(row["sensor_bytes"], 4);
        }
    }

    #[test]
    fn persisted_counter_and_new_session_keep_same_address_separate() {
        let mut c = Connection::open_in_memory().unwrap();
        memory_db(&c);
        let (cfg, secrets) = fixture();
        let tx = c.transaction().unwrap();
        provision(&tx, &cfg).unwrap();
        for rx in 1..=9 {
            observation(&tx, rx);
        }
        pending(&tx, 1, 1, 1);
        receive(&tx, &cfg, &secrets, 2, 4, &payload(1, 1, 0, false)).unwrap();
        receive(&tx, &cfg, &secrets, 3, 6, &payload(1, 1, 0, false)).unwrap();
        tx.commit().unwrap();

        let tx = c.transaction().unwrap();
        recover(&tx).unwrap();
        receive(&tx, &cfg, &secrets, 4, 7, &payload(1, 1, 1, false)).unwrap();
        receive(&tx, &cfg, &secrets, 5, 8, &payload(9, 9, 2, false)).unwrap();
        pending(&tx, 2, 2, 6);
        receive(&tx, &cfg, &secrets, 7, 9, &payload(2, 2, 0, false)).unwrap();
        receive(&tx, &cfg, &secrets, 8, 10, &payload(1, 1, 2, false)).unwrap();
        let counters = tx
            .prepare("SELECT fcnt_up FROM logical_frames ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get::<_, u32>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(counters, [0, 1, 0]);
        let decisions = tx
            .prepare("SELECT status FROM uplink_decisions ORDER BY reception_id")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(
            decisions,
            [
                "no_session",
                "accepted",
                "accepted",
                "invalid_mic",
                "accepted",
                "invalid_mic"
            ]
        );
        tx.execute("UPDATE network_sessions SET fcnt_up=9 WHERE id=2", [])
            .unwrap();
        recover(&tx).unwrap();
        receive(&tx, &cfg, &secrets, 9, 11, &payload(2, 2, 1, false)).unwrap();
        assert_eq!(
            tx.query_row(
                "SELECT status FROM uplink_decisions WHERE reception_id=9",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "no_session"
        );
    }
}

#[cfg(test)]
mod dedup_tests {
    use super::{
        tests::{fixture, pending},
        *,
    };
    use crate::network::{
        join::tests::{memory_db, observation},
        provision,
    };

    #[test]
    fn two_gateways_one_event_one_ack_and_a_distinct_retransmission() {
        use crate::otaa_fixture::{key, payload, JOIN_EUI};
        let (cfg, secrets) = fixture();
        let mut c = Connection::open_in_memory().unwrap();
        memory_db(&c);
        let tx = c.transaction().unwrap();
        provision(&tx, &cfg).unwrap();
        for rx in 1..=5 {
            observation(&tx, rx);
        }
        tx.execute(
            "INSERT INTO gateways(gateway_id,eui) VALUES(2,'00000000000000a2')",
            [],
        )
        .unwrap();
        tx.execute("UPDATE receptions SET gateway_id=2 WHERE id=3", [])
            .unwrap();
        pending(&tx, 1, 1, 1);
        let original = payload(1, 1, 0, true);
        let ack = receive(&tx, &cfg, &secrets, 2, 5_000, &original)
            .unwrap()
            .unwrap();
        let mut phy = PhyPayload::from_slice(&ack.bytes).unwrap();
        let Payload::MACPayload(mac) = &phy.payload else {
            panic!("ACK MACPayload");
        };
        assert!(mac.fhdr.f_ctrl.ack);
        assert_eq!(mac.fhdr.f_cnt, 0);
        let nwk = keys::get_f_nwk_s_int_key(
            false,
            &key(),
            &"000000".parse().unwrap(),
            &JOIN_EUI.parse().unwrap(),
            1,
            1,
        )
        .unwrap();
        assert!(phy
            .validate_downlink_data_mic(MACVersion::LoRaWAN1_0, 0, &nwk)
            .unwrap());
        tx.execute(
            "INSERT INTO downlink_attempts(network_session_id,reception_id,gateway_eui,kind,logical_frame_id,status)
             VALUES(1,2,'00000000000000a1','uplink_ack',?,'queued')",[ack.frame],
        ).unwrap();
        assert!(receive(&tx, &cfg, &secrets, 3, 5_070, &original)
            .unwrap()
            .is_none());
        assert!(receive(&tx, &cfg, &secrets, 4, 8_500, &original)
            .unwrap()
            .is_none());
        assert!(receive(&tx, &cfg, &secrets, 5, 60_000, &original)
            .unwrap()
            .is_none());
        let rows = tx
            .prepare("SELECT status,logical_frame_id FROM uplink_decisions ORDER BY reception_id")
            .unwrap()
            .query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?))
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(
            rows.iter()
                .map(|(s, id)| (s.as_str(), *id))
                .collect::<Vec<_>>(),
            [
                ("accepted", ack.frame),
                ("duplicate_observation", ack.frame),
                ("confirmed_retransmission", ack.frame),
                ("counter_already_seen", None)
            ]
        );
        assert_eq!(
            tx.query_row(
                "SELECT next_fcnt_down FROM network_sessions WHERE id=1",
                [],
                |r| r.get::<_, u32>(0)
            )
            .unwrap(),
            1
        );
    }
}
