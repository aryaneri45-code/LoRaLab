use super::{query_pairs, Pagination};
use crate::web::{header, ApiError, Result};
use rusqlite::{params, Connection, OptionalExtension, Row, TransactionBehavior};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{self, Cursor, Read};
use tiny_http::{Response, ResponseBox};

pub fn ingest(
    c: &Connection,
    frame: i64,
    fixture: impl FnOnce() -> Option<Vec<u8>>,
) -> rusqlite::Result<()> {
    let result: Option<(i64, Option<i64>)> = c.query_row(
        "INSERT INTO app_events(logical_frame_id,binding_id,profile_version,decode_status,reason,revision,processed_at)
         SELECT f.id,b.id,b.profile_version,
            CASE WHEN f.fport IS NULL OR f.fport=0 THEN 'skipped' ELSE 'deferred' END,
            CASE WHEN f.fport IS NULL THEN 'no_fport' WHEN f.fport=0 THEN 'mac_command'
                 WHEN f.fport=1 THEN 'application_profile_required' ELSE 'unsupported_application_port' END,
            1,f.first_at
         FROM logical_frames f JOIN network_sessions s ON s.id=f.network_session_id
         JOIN device_bindings b ON b.device_id=s.dev_eui AND b.valid_from<=f.first_at
              AND (b.valid_to IS NULL OR b.valid_to>f.first_at)
         WHERE f.id=? ON CONFLICT(logical_frame_id,revision) DO NOTHING RETURNING id,profile_version",
        [frame],
        |row| Ok((row.get(0)?,row.get(1)?)),
    ).optional()?;
    if let Some((id, Some(1))) = result {
        if let Some(bytes) = fixture() {
            super::decoder::decode(c, id, &bytes)?;
            c.execute("INSERT INTO retained_fixtures(logical_frame_id,payload)
                SELECT e.logical_frame_id,? FROM app_events e JOIN device_bindings b ON b.id=e.binding_id
                WHERE e.id=? AND b.retain_fixture",params![bytes,id])?;
        } else {
            c.execute("UPDATE app_events SET reason='fixture_unavailable' WHERE id=? AND reason='application_profile_required'",[id])?;
        }
    }
    Ok(())
}

const FROM: &str = "FROM app_events e JOIN device_bindings b ON b.id=e.binding_id
                   JOIN logical_frames f ON f.id=e.logical_frame_id
                   JOIN network_sessions s ON s.id=f.network_session_id LEFT JOIN sensor_readings r ON r.result_id=e.id
                   JOIN receptions first ON first.id=f.first_reception_id";
const SELECT: &str = "SELECT f.id,s.id,s.dev_eui,b.application_id,e.profile_version,
                     f.fport,f.fcnt_up,f.first_at,e.decode_status,e.reason,e.sensor_bytes,
                     r.temperature_centi_c/100.0,r.humidity_centi_pct/100.0,
                     e.revision,e.processed_at,first.source,first.id,
                     strftime('%Y-%m-%dT%H:%M:%fZ',f.first_at/1000.0,'unixepoch')";
fn event(r: &Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "event_id":r.get::<_,i64>(0)?,"logical_frame_id":r.get::<_,i64>(0)?,
        "session_id":r.get::<_,i64>(1)?,"device_id":r.get::<_,String>(2)?,
        "application_id":r.get::<_,i64>(3)?,"profile_version":r.get::<_,Option<i64>>(4)?,
        "fport":r.get::<_,Option<i64>>(5)?,"fcnt":r.get::<_,i64>(6)?,
        "received_at":r.get::<_,i64>(7)?,"decode_status":r.get::<_,String>(8)?,
        "reason":r.get::<_,Option<String>>(9)?,"sensor_bytes":r.get::<_,Option<i64>>(10)?,
        "temperature_c":r.get::<_,Option<f64>>(11)?,"humidity_pct":r.get::<_,Option<f64>>(12)?,
        "revision":r.get::<_,i64>(13)?,"processed_at":r.get::<_,i64>(14)?,"source":r.get::<_,String>(15)?,
        "first_reception_id":r.get::<_,i64>(16)?,"received_at_utc":r.get::<_,Option<String>>(17)?
    }))
}

fn detail_params(c: &Connection, query: &str) -> Result<(Pagination, i64)> {
    let max = c.query_row("SELECT coalesce(max(id),0) FROM app_events", [], |r| {
        r.get(0)
    })?;
    let mut snapshot = max;
    let mut p = Pagination::default();
    for pair in query_pairs(query) {
        let (key, value) = pair?;
        match key.as_ref() {
            "snapshot_id" => snapshot = crate::history::integer(&value, 0, max)?,
            _ if p.parse(&key, &value)? => (),
            _ => return Err(ApiError::bad("Filter tidak valid")),
        }
    }
    Ok((p, snapshot))
}

pub fn detail(c: &mut Connection, id: i64, query: &str, local_test: bool) -> Result<Value> {
    let tx = c.transaction()?;
    let (p, snapshot) = detail_params(&tx, query)?;
    let mut result = tx
        .query_row(
            &format!("{SELECT} {FROM} WHERE f.id=? AND e.id<=? ORDER BY e.revision DESC LIMIT 1"),
            params![id, snapshot],
            event,
        )
        .optional()?
        .ok_or_else(ApiError::missing)?;
    let total = tx.query_row(
        "SELECT count(*) FROM uplink_decisions WHERE logical_frame_id=?",
        [id],
        |r| r.get(0),
    )?;
    let mut stmt = tx.prepare(
        "SELECT r.id,g.eui,r.source,r.received_at_ms,u.status FROM uplink_decisions u
        JOIN receptions r ON r.id=u.reception_id JOIN gateways g ON g.gateway_id=r.gateway_id
        WHERE u.logical_frame_id=? ORDER BY r.id LIMIT ? OFFSET ?",
    )?;
    let rows=stmt.query_map(params![id,p.limit,p.offset()],|r| Ok(json!({
        "reception_id":r.get::<_,i64>(0)?,"gateway_eui":r.get::<_,String>(1)?,
        "source":r.get::<_,String>(2)?,"received_at":r.get::<_,i64>(3)?,"status":r.get::<_,String>(4)?
    })))?.collect::<rusqlite::Result<Vec<_>>>()?;
    result["observations"] = p.response(rows, total);
    result["snapshot_id"] = json!(snapshot);
    let retained: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM retained_fixtures WHERE logical_frame_id=?)",
        [id],
        |r| r.get(0),
    )?;
    result["reprocess_status"] = json!(match (retained, local_test) {
        (true, true) => "available",
        (true, false) => "local_test_required",
        (false, _) => "fixture_unavailable",
    });
    Ok(result)
}

pub fn revisions(c: &mut Connection, id: i64, query: &str) -> Result<Value> {
    let tx = c.transaction()?;
    let (p, snapshot) = detail_params(&tx, query)?;
    let total = tx.query_row(
        "SELECT count(*) FROM app_events WHERE logical_frame_id=? AND id<=?",
        params![id, snapshot],
        |r| r.get(0),
    )?;
    if total == 0 {
        return Err(ApiError::missing());
    }
    let mut stmt = tx.prepare(&format!(
        "{SELECT} {FROM} WHERE f.id=? AND e.id<=?
        ORDER BY e.revision DESC LIMIT ? OFFSET ?"
    ))?;
    let rows = stmt
        .query_map(params![id, snapshot, p.limit, p.offset()], event)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(p.response(rows, total))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReprocessInput {
    expected_revision: i64,
}

pub fn reprocess(c: &mut Connection, id: i64, body: Value, local_test: bool) -> Result<Value> {
    let input: ReprocessInput = serde_json::from_value(body)
        .map_err(|_| ApiError::bad("Revisi yang diharapkan wajib diisi"))?;
    if input.expected_revision < 1 {
        return Err(ApiError::bad("Nomor revisi tidak valid"));
    }
    if !local_test {
        return Err(ApiError(
            409,
            "LOCAL_TEST_REQUIRED",
            "Pemrosesan ulang memerlukan mode uji lokal",
        ));
    }
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (latest, binding, profile, bytes): (i64, i64, Option<i64>,Option<Vec<u8>>) = tx.query_row(
        "SELECT e.revision,e.binding_id,e.profile_version,i.payload FROM app_events e
         LEFT JOIN retained_fixtures i ON i.logical_frame_id=e.logical_frame_id WHERE e.logical_frame_id=?
         ORDER BY e.revision DESC LIMIT 1", [id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).optional()?.ok_or_else(ApiError::missing)?;
    if input.expected_revision != latest {
        return Err(ApiError(
            409,
            "REVISION_CHANGED",
            "Revisi sudah berubah. Muat snapshot terbaru",
        ));
    }
    let (Some(1), Some(bytes)) = (profile, bytes) else {
        return Err(ApiError(
            409,
            "FIXTURE_UNAVAILABLE",
            "Byte asal yang sah tidak tersedia untuk pemrosesan ulang",
        ));
    };
    let revision = latest.checked_add(1).ok_or(ApiError(
        409,
        "REVISION_LIMIT",
        "Batas revisi telah tercapai",
    ))?;
    tx.execute("INSERT INTO app_events(logical_frame_id,binding_id,profile_version,decode_status,revision,processed_at)
        VALUES(?,?,?,'deferred',?,?)",params![id,binding,profile,revision,crate::now_ms()])?;
    let result = tx.last_insert_rowid();
    super::decoder::decode(&tx, result, &bytes)?;
    let value = tx.query_row(&format!("{SELECT} {FROM} WHERE e.id=?"), [result], event)?;
    tx.commit()?;
    Ok(value)
}

const FILTER: &str = "WHERE e.id<=?1 AND (?2 IS NULL OR b.application_id=?2)
    AND (?3 IS NULL OR s.dev_eui=?3) AND (?4 IS NULL OR f.first_at>=?4) AND (?5 IS NULL OR f.first_at<?5)
    AND (NOT ?6 OR r.result_id IS NOT NULL)
    AND NOT EXISTS(SELECT 1 FROM app_events newer WHERE newer.logical_frame_id=e.logical_frame_id
        AND newer.revision>e.revision AND newer.id<=?1)";

struct Selection {
    snapshot: i64,
    application: Option<i64>,
    device: Option<String>,
    from: Option<i64>,
    to: Option<i64>,
    readings: bool,
    pagination: Pagination,
}

impl Selection {
    fn parse(c: &Connection, query: &str, readings: bool, csv: bool) -> Result<Self> {
        let max = c.query_row("SELECT coalesce(max(id),0) FROM app_events", [], |r| {
            r.get(0)
        })?;
        let mut selection = Self {
            snapshot: max,
            application: None,
            device: None,
            from: None,
            to: None,
            readings,
            pagination: Pagination::default(),
        };
        for pair in query_pairs(query) {
            let (key, value) = pair?;
            match key.as_ref() {
                "application_id" => selection.application = Some(super::positive(&value)?),
                "device_id" => selection.device = Some(crate::gateways::eui(&value)?),
                "from" => selection.from = Some(crate::history::timestamp(&value)?),
                "to" => selection.to = Some(crate::history::timestamp(&value)?),
                "snapshot_id" => selection.snapshot = crate::history::integer(&value, 0, max)?,
                _ if !csv && selection.pagination.parse(&key, &value)? => (),
                _ => return Err(ApiError::bad("Filter tidak valid")),
            }
        }
        if selection
            .from
            .zip(selection.to)
            .is_some_and(|(from, to)| from > to)
        {
            return Err(ApiError(
                400,
                "INVALID_RANGE",
                "Waktu akhir harus setelah waktu mulai",
            ));
        }
        Ok(selection)
    }

    fn rows(
        &self,
        c: &Connection,
        limit: i64,
        offset: i64,
        cursor: Option<(i64, i64)>,
    ) -> rusqlite::Result<Vec<Value>> {
        let (time, id) = cursor.map_or((None, None), |(time, id)| (Some(time), Some(id)));
        let mut stmt = c.prepare_cached(&format!(
            "{SELECT} {FROM} {FILTER}
            AND (?7 IS NULL OR (f.first_at,f.id)<(?7,?8))
            ORDER BY f.first_at DESC,f.id DESC LIMIT ?9 OFFSET ?10"
        ))?;
        let rows = stmt
            .query_map(
                params![
                    self.snapshot,
                    self.application,
                    self.device,
                    self.from,
                    self.to,
                    self.readings,
                    time,
                    id,
                    limit,
                    offset
                ],
                event,
            )?
            .collect();
        rows
    }
}

pub fn page(c: &mut Connection, query: &str, readings: bool) -> Result<Value> {
    let tx = c.transaction()?;
    let filter = Selection::parse(&tx, query, readings, false)?;
    let total = tx.query_row(
        &format!("SELECT count(*) {FROM} {FILTER}"),
        params![
            filter.snapshot,
            filter.application,
            filter.device,
            filter.from,
            filter.to,
            filter.readings
        ],
        |r| r.get(0),
    )?;
    let p = &filter.pagination;
    let mut result = p.response(filter.rows(&tx, p.limit, p.offset(), None)?, total);
    result["snapshot_id"] = json!(filter.snapshot);
    Ok(result)
}

const COLUMNS: &[&str] = &[
    "event_id",
    "logical_frame_id",
    "application_id",
    "device_id",
    "session_id",
    "fcnt",
    "fport",
    "received_at_utc",
    "received_at",
    "source",
    "first_reception_id",
    "profile_version",
    "revision",
    "processed_at",
    "decode_status",
    "reason",
    "sensor_bytes",
    "temperature_c",
    "humidity_pct",
];

struct EventCsv {
    connection: Connection,
    selection: Selection,
    buffer: Cursor<Vec<u8>>,
    cursor: Option<(i64, i64)>,
    done: bool,
}

impl Read for EventCsv {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let count = self.buffer.read(out)?;
        if count > 0 || self.done || out.is_empty() {
            return Ok(count);
        }
        let rows = self
            .selection
            .rows(&self.connection, 128, 0, self.cursor)
            .map_err(crate::storage::db_error)?;
        self.done = rows.len() < 128;
        let mut block = String::new();
        for row in rows {
            block.push_str(
                &COLUMNS
                    .iter()
                    .map(|key| crate::history::csv_cell(&row[key]))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            block.push_str(",1\r\n");
            self.cursor = row["received_at"].as_i64().zip(row["event_id"].as_i64());
        }
        self.buffer = Cursor::new(block.into_bytes());
        self.buffer.read(out)
    }
}

pub fn csv(c: Connection, query: &str) -> Result<ResponseBox> {
    let selection = Selection::parse(&c, query, false, true)?;
    let headers = vec![
        header("Content-Type", "text/csv; charset=utf-8"),
        header(
            "Content-Disposition",
            "attachment; filename=loralab-events.csv",
        ),
        header("Cache-Control", "no-store"),
    ];
    let buffer = Cursor::new(format!("{},schema_version\r\n", COLUMNS.join(",")).into_bytes());
    Ok(Response::new(
        200.into(),
        headers,
        EventCsv {
            connection: c,
            selection,
            buffer,
            cursor: None,
            done: false,
        },
        None,
        None,
    )
    .boxed())
}
