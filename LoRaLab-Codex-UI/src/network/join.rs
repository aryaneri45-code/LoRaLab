use super::{profile::NetworkConfig, Secrets};
use crate::lorawan::FrameMetadata;
use lrwn::{DLSettings, FType, JoinAcceptPayload, JoinType, Major, Payload, PhyPayload, MHDR};
use rusqlite::{params, OptionalExtension, Transaction};

pub struct Accept {
    pub session_id: i64,
    pub payload: Vec<u8>,
}

pub fn reject(
    tx: &Transaction<'_>,
    reception: i64,
    frame: &FrameMetadata,
    reason: &str,
) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO join_requests(reception_id,dev_eui,join_eui,dev_nonce,status) VALUES(?,?,?,?,?)",
        params![reception, frame.dev_eui, frame.join_eui, frame.dev_nonce, reason],
    )?;
    Ok(())
}

pub fn receive(
    tx: &Transaction<'_>,
    cfg: &NetworkConfig,
    secrets: &Secrets,
    reception_id: i64,
    now: u64,
    raw: &[u8],
) -> rusqlite::Result<Option<Accept>> {
    let Ok(phy) = PhyPayload::from_slice(raw) else {
        return Ok(None);
    };
    let Payload::JoinRequest(request) = phy.payload else {
        return Ok(None);
    };
    let dev_eui = request.dev_eui.to_string();
    let join_eui = request.join_eui.to_string();
    let nonce = request.dev_nonce;
    let mut record = tx.prepare_cached(
        "INSERT INTO join_requests(reception_id,dev_eui,join_eui,dev_nonce,status,network_session_id)
         VALUES(?,?,?,?,?,?)",
    )?;
    let mut reject = |code: &str| {
        record.execute(params![
            reception_id,
            dev_eui,
            join_eui,
            nonce,
            code,
            None::<i64>
        ])?;
        Ok(None)
    };
    let Some(device) = cfg.devices.get(&dev_eui).filter(|d| d.join_eui == join_eui) else {
        return reject("unknown_device");
    };
    if cfg.active_device(&dev_eui).is_none() {
        return reject("archived_device");
    }
    let key = secrets
        .get(&device.key_ref)
        .ok_or(rusqlite::Error::InvalidQuery)?;
    if !phy.validate_join_request_mic(key).unwrap_or(false) {
        return reject("invalid_mic");
    }
    let last: Option<u16> = tx
        .query_row(
            "SELECT last_dev_nonce FROM devices WHERE dev_eui=? AND archived=0",
            [&dev_eui],
            |r| r.get(0),
        )
        .optional()?
        .ok_or(rusqlite::Error::InvalidQuery)?;
    if last.is_some_and(|value| nonce <= value) {
        return reject("stale_dev_nonce");
    }
    let session_id: i64 = tx.query_row(
        "SELECT coalesce(max(id),0)+1 FROM network_sessions",
        [],
        |r| r.get(0),
    )?;
    if session_id > 0x00ff_ffff {
        return reject("join_nonce_exhausted");
    }
    let mut accept = PhyPayload {
        mhdr: MHDR {
            f_type: FType::JoinAccept,
            major: Major::LoRaWANR1,
        },
        payload: Payload::JoinAccept(JoinAcceptPayload {
            join_nonce: session_id as u32,
            home_netid: cfg
                .profile
                .net_id
                .parse()
                .map_err(|_| rusqlite::Error::InvalidQuery)?,
            devaddr: device
                .dev_addr
                .parse()
                .map_err(|_| rusqlite::Error::InvalidQuery)?,
            dl_settings: DLSettings {
                opt_neg: false,
                rx2_dr: cfg.profile.rx2_dr,
                rx1_dr_offset: cfg.profile.rx1_offset,
            },
            rx_delay: cfg.profile.rx_delay_s,
            cflist: None,
        }),
        mic: None,
    };
    let payload = (|| {
        accept.set_join_accept_mic(JoinType::Join, &request.join_eui, nonce, key)?;
        accept.encrypt_join_accept_payload(key)?;
        accept.to_vec()
    })()
    .map_err(|_| rusqlite::Error::InvalidQuery)?;

    tx.execute(
        "UPDATE devices SET last_dev_nonce=? WHERE dev_eui=?",
        params![nonce, dev_eui],
    )?;
    tx.execute(
        "UPDATE network_sessions SET state='retired' WHERE dev_eui=? AND state='pending'",
        [&dev_eui],
    )?;
    tx.execute(
        "INSERT INTO network_sessions(id,dev_eui,dev_nonce,state,created_at) VALUES(?,?,?,'pending',?)",
        params![session_id, dev_eui, nonce, now],
    )?;
    record.execute(params![
        reception_id,
        dev_eui,
        join_eui,
        nonce,
        "scheduled",
        session_id
    ])?;
    Ok(Some(Accept {
        session_id,
        payload,
    }))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::network::{profile::Mode, provision};
    use crate::otaa_fixture::{key, request, DEV_EUI, JOIN_EUI};
    use lrwn::AES128Key;
    use rusqlite::Connection;

    pub(crate) fn memory_db(c: &Connection) {
        c.execute_batch(concat!(
            "PRAGMA foreign_keys=ON;",
            include_str!("../schema.sql"),
            include_str!("../schema_v2.sql"),
            include_str!("../schema_v3.sql"),
            include_str!("../schema_v4.sql"),
            "INSERT INTO gateways(gateway_id,eui) VALUES(1,'00000000000000a1');
             INSERT INTO sessions(id,started_at,version) VALUES('s',1,'fixture');"
        ))
        .unwrap();
    }

    pub(crate) fn observation(c: &Connection, id: i64) {
        c.execute(
            "INSERT INTO receptions(id,session_id,seq,gateway_id,received_at_ms,source,size_bytes)
             VALUES(?1,'s',?1,1,1,'simulator',23)",
            [id],
        )
        .unwrap();
    }

    #[test]
    fn standard_join_accept_and_fail_closed_registration() {
        let cfg = NetworkConfig::parse(
            Mode::LocalTest,
            "127.0.0.1:0".parse().unwrap(),
            include_str!("../../tests/fixtures/network.toml"),
        )
        .unwrap();
        let mut c = Connection::open_in_memory().unwrap();
        memory_db(&c);
        let secrets = Secrets::from([("synthetic-device".into(), key())]);
        let tx = c.transaction().unwrap();
        provision(&tx, &cfg).unwrap();
        for id in 1..=6 {
            observation(&tx, id);
        }
        for (id, eui, nonce, root) in [
            (1, "0102030405060799", 4, key()),
            (2, "0102030405060709", 4, key()),
            (3, DEV_EUI, 4, AES128Key::null()),
        ] {
            assert!(
                receive(&tx, &cfg, &secrets, id, 1, &request(eui, nonce, root))
                    .unwrap()
                    .is_none()
            );
        }
        let raw = request(DEV_EUI, 4, key());
        let result = receive(&tx, &cfg, &secrets, 4, 1, &raw).unwrap().unwrap();
        let mut accept = PhyPayload::from_slice(&result.payload).unwrap();
        accept.decrypt_join_accept_payload(&key()).unwrap();
        assert!(accept
            .validate_join_accept_mic(JoinType::Join, &JOIN_EUI.parse().unwrap(), 4, &key())
            .unwrap());
        let Payload::JoinAccept(body) = accept.payload else {
            panic!("JoinAccept fixture");
        };
        assert_eq!(body.join_nonce, result.session_id as u32);
        assert_eq!(body.devaddr.to_string(), "00000101");
        assert_eq!(body.dl_settings.rx2_dr, 2);
        tx.commit().unwrap();
        let tx = c.transaction().unwrap();
        assert!(receive(&tx, &cfg, &secrets, 5, 2, &raw).unwrap().is_none());
        assert!(
            receive(&tx, &cfg, &secrets, 6, 2, &request(DEV_EUI, 3, key()))
                .unwrap()
                .is_none()
        );
        let statuses = tx
            .prepare("SELECT status FROM join_requests ORDER BY reception_id")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(
            statuses,
            [
                "unknown_device",
                "archived_device",
                "invalid_mic",
                "scheduled",
                "stale_dev_nonce",
                "stale_dev_nonce"
            ]
        );
        assert_eq!(
            tx.query_row("SELECT count(*) FROM network_sessions", [], |r| r
                .get::<_, u32>(0))
                .unwrap(),
            1
        );
    }
}
