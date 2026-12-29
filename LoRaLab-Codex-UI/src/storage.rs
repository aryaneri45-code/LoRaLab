use crate::lorawan::FrameMetadata;
use rusqlite::{params, Connection, Transaction};
use serde_json::{json, Value};
use std::{
    io,
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        mpsc::{sync_channel, SyncSender},
        Arc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

pub fn db_error(e: rusqlite::Error) -> io::Error {
    io::Error::other(e)
}
pub struct Contact {
    pub eui: String,
    pub time: u64,
    pub source: &'static str,
    pub rows: Vec<Reception>,
}
pub struct Reception {
    pub radio: Value,
    pub frame: FrameMetadata,
}
#[derive(Default)]
pub struct Counters {
    pub accepted: AtomicU64,
    pub saved: AtomicU64,
    pub dropped: AtomicU64,
    pub failed: AtomicU64,
    pub ack: AtomicU64,
    pub rejected: AtomicU64,
    pub rxpk_rejected: AtomicU64,
    pub lost_contacts: AtomicU64,
}
impl Counters {
    pub fn record_active<T>(
        &self,
        contact: &Contact,
        result: rusqlite::Result<T>,
    ) -> io::Result<T> {
        let count = contact.rows.len() as u64;
        self.accepted.fetch_add(count, Relaxed);
        match result {
            Ok(value) => {
                self.saved.fetch_add(count, Relaxed);
                Ok(value)
            }
            Err(error) => {
                self.failed.fetch_add(count, Relaxed);
                self.lost_contacts.fetch_add(1, Relaxed);
                Err(db_error(error))
            }
        }
    }

    pub fn view(&self) -> Value {
        let saved = self.saved.load(Relaxed);
        let dropped = self.dropped.load(Relaxed);
        let failed = self.failed.load(Relaxed);
        let accepted = self.accepted.load(Relaxed);
        json!({"accepted":accepted,"saved":saved,"lost":dropped+failed,"queue_dropped":dropped,"failed":failed,
        "pending":accepted.saturating_sub(saved+failed+dropped),"ack":self.ack.load(Relaxed),"rejected":self.rejected.load(Relaxed),
        "rxpk_rejected":self.rxpk_rejected.load(Relaxed),"lost_contacts":self.lost_contacts.load(Relaxed)})
    }
}
pub struct Writer {
    tx: SyncSender<Contact>,
    join: JoinHandle<io::Result<()>>,
    pub counters: Arc<Counters>,
}
impl Writer {
    pub fn open(dir: &Path, session: String, capacity: usize) -> io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let mut con = Connection::open(dir.join("loralab.sqlite3")).map_err(db_error)?;
        con.busy_timeout(Duration::from_secs(3)).map_err(db_error)?;
        con.execute_batch("PRAGMA foreign_keys=ON")
            .map_err(db_error)?;
        let tx = con
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(db_error)?;
        let version: i64 = tx
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(db_error)?;
        match version {
            0 => {
                let tables: i64 = tx
                    .query_row(
                        "SELECT count(*) FROM sqlite_master WHERE name NOT LIKE 'sqlite_%'",
                        [],
                        |r| r.get(0),
                    )
                    .map_err(db_error)?;
                if tables != 0 {
                    return Err(io::Error::other("Skema lama tidak dikenal"));
                }
                tx.execute_batch(include_str!("schema.sql"))
                    .map_err(db_error)?;
                tx.execute(
                    "INSERT INTO schema_migrations VALUES(1,?)",
                    [crate::now_ms()],
                )
                .map_err(db_error)?;
            }
            1..=4 => {
                tx.query_row(
                    "SELECT version FROM schema_migrations WHERE version=?",
                    [version],
                    |_| Ok(()),
                )
                .map_err(db_error)?;
            }
            _ => {
                return Err(io::Error::other(format!(
                    "Versi skema {version} belum didukung"
                )))
            }
        }
        if version < 2 {
            tx.execute_batch(include_str!("schema_v2.sql"))
                .map_err(db_error)?;
            tx.execute(
                "INSERT INTO schema_migrations VALUES(2,?)",
                [crate::now_ms()],
            )
            .map_err(db_error)?;
        }
        if version < 3 {
            tx.execute_batch(include_str!("schema_v3.sql"))
                .map_err(db_error)?;
            tx.execute(
                "INSERT INTO schema_migrations VALUES(3,?)",
                [crate::now_ms()],
            )
            .map_err(db_error)?;
        }
        if version < 4 {
            tx.execute_batch(include_str!("schema_v4.sql"))
                .map_err(db_error)?;
            tx.execute(
                "INSERT INTO schema_migrations VALUES(4,?)",
                [crate::now_ms()],
            )
            .map_err(db_error)?;
        }
        tx.execute(
            "INSERT INTO sessions(id,started_at,version) VALUES(?,?,?)",
            params![session, crate::now_ms(), env!("CARGO_PKG_VERSION")],
        )
        .map_err(db_error)?;
        tx.commit().map_err(db_error)?;
        con.execute_batch("PRAGMA journal_mode=WAL;")
            .map_err(db_error)?;
        let (sender, rx) = sync_channel::<Contact>(capacity);
        let counters = Arc::new(Counters::default());
        let stats = counters.clone();
        let join = thread::spawn(move || {
            while let Ok(first) = rx.recv() {
                let batch: Vec<_> = std::iter::once(first)
                    .chain(rx.try_iter().take(63))
                    .collect();
                let n = batch.iter().map(|c| c.rows.len() as u64).sum();
                let result = (|| {
                    let tx = con.transaction()?;
                    for contact in &batch {
                        store(&tx, &session, contact)?;
                    }
                    tx.commit()
                })();
                match result {
                    Ok(()) => {
                        stats.saved.fetch_add(n, Relaxed);
                    }
                    Err(e) => {
                        stats.failed.fetch_add(n, Relaxed);
                        stats.lost_contacts.fetch_add(batch.len() as u64, Relaxed);
                        eprintln!("Penyimpanan SQLite gagal: {e}");
                    }
                }
            }
            con.execute(
                "UPDATE sessions SET ended_at=?,stop_reason='shutdown' WHERE id=?",
                params![crate::now_ms(), session],
            )
            .map_err(db_error)?;
            Ok(())
        });
        Ok(Self {
            tx: sender,
            join,
            counters,
        })
    }
    pub fn submit(&self, c: Contact) {
        let n = c.rows.len() as u64;
        self.counters.accepted.fetch_add(n, Relaxed);
        if self.tx.try_send(c).is_err() {
            self.counters.dropped.fetch_add(n, Relaxed);
            self.counters.lost_contacts.fetch_add(1, Relaxed);
        }
    }
    pub fn finish(self) -> io::Result<()> {
        drop(self.tx);
        self.join
            .join()
            .map_err(|_| io::Error::other("Penulis SQLite berhenti"))?
    }
}
pub fn store(tx: &Transaction<'_>, session: &str, c: &Contact) -> rusqlite::Result<()> {
    let radio = (!c.rows.is_empty()).then_some(c.time);
    tx.execute("INSERT INTO gateways(eui,last_seen_at,last_radio_at) VALUES(?,?,?) ON CONFLICT(eui) DO UPDATE SET last_seen_at=excluded.last_seen_at,last_radio_at=coalesce(excluded.last_radio_at,gateways.last_radio_at)",params![c.eui,c.time,radio])?;
    let gateway: i64 = tx.query_row(
        "SELECT gateway_id FROM gateways WHERE eui=?",
        [&c.eui],
        |r| r.get(0),
    )?;
    let mut stmt=tx.prepare_cached("INSERT INTO receptions(session_id,seq,gateway_id,received_at_ms,source,freq_hz,datr,sf,bw_khz,rssi_dbm,snr_db,crc,size_bytes) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)")?;
    let mut frames = tx.prepare_cached(
        "INSERT INTO frame_metadata(reception_id,parser_version,parse_status,mic_status,reason,mtype,major,join_eui,dev_eui,dev_nonce,dev_addr,fctrl,fcnt16,fopts_len,fport) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
    )?;
    for Reception { radio: row, frame } in &c.rows {
        let rate = row["rate"].as_str();
        let parsed = rate
            .and_then(|r| r.strip_prefix("SF"))
            .and_then(|r| r.split_once("BW"))
            .and_then(|(sf, bw)| Some((sf.parse::<u8>().ok()?, bw.parse::<u16>().ok()?)));
        stmt.execute(params![
            session,
            row["id"].as_u64(),
            gateway,
            c.time,
            c.source,
            row["freq"].as_f64().map(|f| (f * 1e6).round() as i64),
            rate,
            parsed.map(|r| r.0),
            parsed.map(|r| r.1),
            row["rssi"].as_f64(),
            row["snr"].as_f64(),
            row["crc"].as_i64(),
            row["size"].as_u64()
        ])?;
        frames.execute(params![
            tx.last_insert_rowid(),
            frame.parser_version,
            frame.parse_status,
            frame.mic_status,
            frame.reason,
            frame.mtype,
            frame.major,
            frame.join_eui,
            frame.dev_eui,
            frame.dev_nonce,
            frame.dev_addr,
            frame.fctrl,
            frame.fcnt16,
            frame.fopts_len,
            frame.fport,
        ])?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_database_rolls_back_contact() {
        let mut con = Connection::open_in_memory().unwrap();
        con.execute_batch(include_str!("schema.sql")).unwrap();
        con.execute_batch(include_str!("schema_v2.sql")).unwrap();
        con.execute_batch("INSERT INTO sessions(id,started_at,version) VALUES('s',1,'test'); PRAGMA max_page_count=1;").unwrap();
        let rows = (1..5000)
            .map(|i| Reception {
                radio: json!({"id":i,"size":4,"rate":"SF7BW125"}),
                frame: crate::lorawan::inspect(Some(&[1, 2, 3, 4])),
            })
            .collect();
        let contact = Contact {
            time: 1,
            eui: "0000000000000001".into(),
            source: "external",
            rows,
        };
        let tx = con.transaction().unwrap();
        let err = store(&tx, "s", &contact).unwrap_err();
        assert_eq!(err.sqlite_error_code(), Some(rusqlite::ErrorCode::DiskFull));
        drop(tx);
        assert_eq!(
            con.query_row("SELECT COUNT(*) FROM receptions", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            con.query_row("SELECT COUNT(*) FROM frame_metadata", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}
