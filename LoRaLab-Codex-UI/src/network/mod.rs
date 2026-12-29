mod join;
pub mod profile;
mod transport;
mod uplink;
pub mod view;

use crate::storage::{self, Contact};
use lrwn::AES128Key;
use profile::{Mode, NetworkConfig};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    io::{self, Read},
    net::{SocketAddr, UdpSocket},
    os::{
        fd::AsRawFd,
        unix::fs::{MetadataExt, OpenOptionsExt},
    },
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

type Secrets = BTreeMap<String, AES128Key>;

fn read_key(dir: &Path, key_ref: &str) -> io::Result<AES128Key> {
    let denied =
        || io::Error::other("Berkas kunci jaringan hilang, tidak privat, atau tidak valid");
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(dir.join(key_ref))
        .map_err(|_| denied())?;
    let meta = file.metadata().map_err(|_| denied())?;
    if !meta.is_file() || meta.mode() & 0o077 != 0 || meta.uid() != unsafe { libc::geteuid() } {
        return Err(denied());
    }
    let mut text = String::new();
    file.take(67)
        .read_to_string(&mut text)
        .map_err(|_| denied())?;
    let text = text.trim_end_matches(['\r', '\n']);
    if text.len() != 32 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(denied());
    }
    text.parse().map_err(|_| denied())
}

pub struct Network {
    cfg: Arc<NetworkConfig>,
    connection: Connection,
    secrets: Secrets,
    transport: transport::Transport,
    // This lock is held for the active process lifetime, including UDP dispatch.
    _lock: File,
}

impl Network {
    pub fn open(dir: &Path, cfg: Arc<NetworkConfig>, keys_dir: Option<&Path>) -> io::Result<Self> {
        let keys_dir =
            keys_dir.ok_or_else(|| io::Error::other("Mode aktif memerlukan keys-dir"))?;
        let mut secrets = BTreeMap::new();
        for device in cfg.devices.values().filter(|d| !d.archived) {
            secrets.insert(device.key_ref.clone(), read_key(keys_dir, &device.key_ref)?);
        }
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .truncate(false)
            .open(dir.join("network.lock"))?;
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(io::Error::other(
                "Direktori data sudah digunakan server jaringan aktif",
            ));
        }
        let mut connection =
            Connection::open(dir.join("loralab.sqlite3")).map_err(storage::db_error)?;
        connection
            .busy_timeout(Duration::from_millis(150))
            .map_err(storage::db_error)?;
        connection
            .execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")
            .map_err(storage::db_error)?;
        let tx = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage::db_error)?;
        provision(&tx, &cfg)?;
        tx.execute(
            "UPDATE downlink_attempts SET status='interrupted',reason='process_restart'
                    WHERE status IN ('scheduled','sent')",
            [],
        )
        .map_err(storage::db_error)?;
        uplink::recover(&tx).map_err(storage::db_error)?;
        tx.commit().map_err(storage::db_error)?;
        Ok(Self {
            cfg,
            connection,
            secrets,
            transport: transport::Transport::new()?,
            _lock: lock,
        })
    }

    pub fn source(&self, eui: &str, peer: SocketAddr) -> Option<&'static str> {
        (self.cfg.mode == Mode::LocalTest && self.cfg.allows(eui, peer)).then_some("simulator")
    }

    pub fn expire(&mut self, now: Instant) -> rusqlite::Result<()> {
        self.transport.expire(&self.connection, now)
    }

    pub fn ack(
        &mut self,
        udp: &UdpSocket,
        peer: SocketAddr,
        data: &[u8],
        now: Instant,
        time: u64,
    ) -> rusqlite::Result<()> {
        if let Some(send) =
            self.transport
                .ack(&mut self.connection, &self.cfg, peer, data, now, time)?
        {
            self.transport
                .dispatch(&self.connection, &self.cfg, udp, send)?;
        }
        Ok(())
    }

    pub fn receive(
        &mut self,
        server_session: &str,
        contact: &Contact,
        input: Input<'_>,
    ) -> rusqlite::Result<Vec<transport::Scheduled>> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        storage::store(&tx, server_session, contact)?;
        let mut planned = Vec::new();
        if self.cfg.allows(&contact.eui, input.peer) && gateway_available(&tx, &contact.eui)? {
            if input.pull {
                self.transport
                    .pull(&contact.eui, input.peer, input.received);
            }
            for (row, rx) in contact.rows.iter().zip(input.received_packets) {
                let mtype = row.frame.mtype;
                if !matches!(
                    mtype,
                    Some("JoinRequest" | "ConfirmedDataUp" | "UnconfirmedDataUp")
                ) {
                    continue;
                }
                let reception = reception_id(&tx, server_session, row.radio["id"].as_u64())?;
                let is_join = mtype == Some("JoinRequest");
                let rejection = if row.radio["crc"] != 1 {
                    Some("invalid_radio_crc")
                } else if row.frame.parse_status != "ok" {
                    Some("malformed")
                } else {
                    None
                };
                if let Some(reason) = rejection {
                    if is_join {
                        join::reject(&tx, reception, &row.frame, reason)?;
                    } else {
                        uplink::record(&tx, reception, None, reason)?;
                    }
                    continue;
                }
                let next = if is_join {
                    join::receive(
                        &tx,
                        &self.cfg,
                        &self.secrets,
                        reception,
                        contact.time,
                        &rx.payload,
                    )?
                    .map(|accept| transport::Downlink {
                        session: accept.session_id,
                        reception,
                        kind: "join_accept",
                        frame: None,
                        bytes: accept.payload,
                    })
                } else if transport::matches_profile(&self.cfg, &row.radio) {
                    uplink::receive(
                        &tx,
                        &self.cfg,
                        &self.secrets,
                        reception,
                        contact.time,
                        &rx.payload,
                    )?
                } else {
                    uplink::record(&tx, reception, None, "invalid_radio_metadata")?
                };
                if let Some(dl) = next {
                    let context = transport::Context {
                        eui: &contact.eui,
                        row: &row.radio,
                        tmst: rx.tmst,
                        received: input.received,
                        received_ms: contact.time,
                    };
                    if let Some(send) = self.transport.plan(
                        &tx,
                        &self.cfg,
                        dl,
                        context,
                        Instant::now(),
                        planned.len(),
                    )? {
                        planned.push(send);
                    }
                }
            }
        }
        tx.commit()?;
        Ok(planned)
    }

    pub fn dispatch(
        &mut self,
        udp: &UdpSocket,
        planned: Vec<transport::Scheduled>,
    ) -> rusqlite::Result<()> {
        for send in planned {
            self.transport
                .dispatch(&self.connection, &self.cfg, udp, send)?;
        }
        Ok(())
    }
}

pub struct Input<'a> {
    pub peer: SocketAddr,
    pub pull: bool,
    pub received: Instant,
    pub received_packets: &'a [crate::protocol::Rxpk],
}

fn gateway_available(c: &Connection, eui: &str) -> rusqlite::Result<bool> {
    c.query_row(
        "SELECT archived_at IS NULL FROM gateways WHERE eui=?",
        [eui],
        |r| r.get(0),
    )
    .optional()
    .map(|v| v.unwrap_or(false))
}

fn reception_id(c: &Connection, server_session: &str, seq: Option<u64>) -> rusqlite::Result<i64> {
    c.query_row(
        "SELECT id FROM receptions WHERE session_id=? AND seq=?",
        params![server_session, seq],
        |r| r.get(0),
    )
}

fn provision(tx: &Transaction<'_>, cfg: &NetworkConfig) -> io::Result<()> {
    let definition = serde_json::to_string(&cfg.profile)?;
    let old: Option<(String, String, String)> = tx
        .query_row(
            "SELECT id,mode,definition FROM device_profiles LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(storage::db_error)?;
    if let Some((id, mode, prior)) = old {
        if id != cfg.profile.id || mode != cfg.mode.name() || prior != definition {
            return Err(io::Error::other(
                "Profil dan mode terikat pada direktori data jaringan",
            ));
        }
    } else {
        tx.execute(
            "INSERT INTO device_profiles VALUES(?,?,?)",
            params![cfg.profile.id, cfg.mode.name(), definition],
        )
        .map_err(storage::db_error)?;
    }
    tx.execute("UPDATE devices SET archived=1", [])
        .map_err(storage::db_error)?;
    for d in cfg.devices.values() {
        let count = tx.execute(
            "INSERT INTO devices(dev_eui,join_eui,dev_addr,profile_id,key_ref,archived) VALUES(?,?,?,?,?,?)
             ON CONFLICT(dev_eui) DO UPDATE SET archived=excluded.archived
             WHERE devices.join_eui=excluded.join_eui AND devices.dev_addr=excluded.dev_addr AND devices.key_ref=excluded.key_ref",
            params![d.dev_eui,d.join_eui,d.dev_addr,cfg.profile.id,d.key_ref,d.archived],
        ).map_err(|_| io::Error::other("Konflik registrasi perangkat jaringan"))?;
        if count != 1 {
            return Err(io::Error::other(
                "Identitas perangkat yang terdaftar tidak dapat ditimpa",
            ));
        }
    }
    tx.execute(
        "UPDATE network_sessions SET state='retired',stop_reason='archived_device'
         WHERE state!='retired' AND dev_eui IN (SELECT dev_eui FROM devices WHERE archived=1)",
        [],
    )
    .map_err(storage::db_error)?;
    Ok(())
}
