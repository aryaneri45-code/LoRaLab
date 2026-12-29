use crate::{
    gateways,
    web::{header, ApiError, Result},
};
use rusqlite::{params_from_iter, types::Value as Sql, Connection, Row};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    io::{self, Cursor, Read},
};
use tiny_http::{Response, ResponseBox};

struct Filter {
    clause: String,
    values: Vec<Sql>,
    snapshot: i64,
    page: i64,
    limit: i64,
}
fn integer(s: &str, min: i64, max: i64) -> Result<i64> {
    s.parse()
        .ok()
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(|| ApiError::bad("Nilai numerik di luar rentang"))
}
fn timestamp(s: &str) -> Result<i64> {
    if let Ok(n) = s.parse::<i64>() {
        return Ok(n);
    }
    time::OffsetDateTime::parse(s, &time::format_description::well_known::Rfc3339)
        .ok()
        .and_then(|v| (v.unix_timestamp_nanos() / 1_000_000).try_into().ok())
        .ok_or_else(|| ApiError::bad("Waktu harus ISO 8601 atau milidetik Unix"))
}
impl Filter {
    fn parse(c: &Connection, query: &str) -> Result<Self> {
        let max = c.query_row("SELECT coalesce(max(id),0) FROM receptions", [], |r| {
            r.get(0)
        })?;
        let mut f = Self {
            clause: " FROM receptions r JOIN gateways g USING(gateway_id) WHERE r.id<=?".into(),
            values: vec![Sql::Integer(max)],
            snapshot: max,
            page: 1,
            limit: 50,
        };
        let mut seen = HashSet::new();
        let mut from = None;
        let mut to = None;
        for (k, v) in form_urlencoded::parse(query.as_bytes()) {
            if !seen.insert(k.clone()) {
                return Err(ApiError::bad("Filter berulang"));
            }
            let (sql, value) = match k.as_ref() {
                "page" => {
                    f.page = integer(&v, 1, i64::MAX / 200)?;
                    continue;
                }
                "limit" => {
                    f.limit = integer(&v, 1, 200)?;
                    continue;
                }
                "snapshot_id" => {
                    f.snapshot = integer(&v, 0, max)?;
                    f.values[0] = Sql::Integer(f.snapshot);
                    continue;
                }
                "eui" => (" AND g.eui=?", Sql::Text(gateways::eui(&v)?)),
                "sf" => (" AND r.sf=?", integer(&v, 5, 12)?.into()),
                "crc" => (" AND r.crc=?", integer(&v, -1, 1)?.into()),
                "source" if matches!(v.as_ref(), "external" | "replay" | "simulator") => {
                    (" AND r.source=?", Sql::Text(v.into_owned()))
                }
                "from" => {
                    let n = timestamp(&v)?;
                    from = Some(n);
                    (" AND r.received_at_ms>=?", n.into())
                }
                "to" => {
                    let n = timestamp(&v)?;
                    to = Some(n);
                    (" AND r.received_at_ms<?", n.into())
                }
                _ => return Err(ApiError::bad("Filter tidak valid")),
            };
            f.clause.push_str(sql);
            f.values.push(value);
        }
        if from.zip(to).is_some_and(|(a, b)| a > b) {
            return Err(ApiError(
                400,
                "INVALID_RANGE",
                "Waktu akhir harus setelah waktu mulai",
            ));
        }
        Ok(f)
    }
    fn count(&self, c: &Connection) -> rusqlite::Result<i64> {
        c.query_row(
            &format!("SELECT count(*){}", self.clause),
            params_from_iter(&self.values),
            |r| r.get(0),
        )
    }
    fn rows(
        &self,
        c: &Connection,
        limit: i64,
        offset: i64,
        cursor: Option<(i64, i64)>,
    ) -> rusqlite::Result<Vec<Value>> {
        let mut values = self.values.clone();
        let mut clause = self.clause.clone();
        if let Some((t, id)) = cursor {
            clause.push_str(" AND (r.received_at_ms,r.id)<(?,?)");
            values.extend([t.into(), id.into()])
        }
        values.extend([limit.into(), offset.into()]);
        let sql=format!("SELECT r.id,r.session_id,r.seq,g.eui,g.name,r.received_at_ms,strftime('%Y-%m-%dT%H:%M:%fZ',r.received_at_ms/1000.0,'unixepoch'),r.source,r.freq_hz,r.datr,r.sf,r.bw_khz,r.rssi_dbm,r.snr_db,r.crc,r.size_bytes{clause} ORDER BY r.received_at_ms DESC,r.id DESC LIMIT ? OFFSET ?");
        let mut stmt = c.prepare(&sql)?;
        let rows = stmt
            .query_map(params_from_iter(values), reception)?
            .collect();
        rows
    }
}
const COLUMNS: [&str; 16] = [
    "id",
    "session_id",
    "seq",
    "eui",
    "gateway_name",
    "received_at_ms",
    "received_at_utc",
    "source",
    "freq_hz",
    "datr",
    "sf",
    "bw_khz",
    "rssi_dbm",
    "snr_db",
    "crc",
    "size_bytes",
];
fn reception(r: &Row) -> rusqlite::Result<Value> {
    use rusqlite::types::ValueRef;
    let mut v = serde_json::Map::new();
    for (i, k) in COLUMNS.iter().enumerate() {
        let value = match r.get_ref(i)? {
            ValueRef::Integer(n) => json!(n),
            ValueRef::Real(n) => json!(n),
            ValueRef::Text(s) => json!(String::from_utf8_lossy(s)),
            _ => Value::Null,
        };
        v.insert(k.to_string(), value);
    }
    Ok(Value::Object(v))
}
pub fn page(c: &Connection, q: &str) -> Result<Value> {
    let f = Filter::parse(c, q)?;
    let total = f.count(c)?;
    Ok(
        json!({"total":total,"snapshot_id":f.snapshot,"page":f.page,"limit":f.limit,"items":f.rows(c,f.limit,(f.page-1)*f.limit,None)?}),
    )
}
pub fn analytics(c: &Connection, q: &str) -> Result<Value> {
    let f = Filter::parse(c, q)?;
    let args = || params_from_iter(&f.values);
    let (n,lo,hi,avg_rssi,avg_snr):(i64,i64,i64,Option<f64>,Option<f64>)=c.query_row(&format!("SELECT count(*),coalesce(min(received_at_ms),0),coalesce(max(received_at_ms),0),avg(rssi_dbm),avg(snr_db){}",f.clause),args(),|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
    let span = (hi - lo) / 60 + 1;
    let mut stmt = c.prepare(&format!(
        "SELECT sf,count(*){} GROUP BY sf ORDER BY sf",
        f.clause
    ))?;
    let sf = stmt
        .query_map(args(), |r| {
            Ok(json!({"sf":r.get::<_,Option<i64>>(0)?,"n":r.get::<_,i64>(1)?}))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut stmt=c.prepare(&format!("SELECT (received_at_ms-{lo})/{span} AS bucket,avg(rssi_dbm),avg(snr_db),count(rssi_dbm),count(snr_db){} GROUP BY bucket ORDER BY bucket",f.clause))?;
    let series=stmt.query_map(args(),|r|Ok(json!({"bucket":r.get::<_,i64>(0)?,"rssi":r.get::<_,Option<f64>>(1)?,"snr":r.get::<_,Option<f64>>(2)?,"n_rssi":r.get::<_,i64>(3)?,"n_snr":r.get::<_,i64>(4)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(
        json!({"total":n,"snapshot_id":f.snapshot,"avg_rssi":avg_rssi,"avg_snr":avg_snr,"sf":sf,"series":series,"start_ms":lo,"bucket_ms":span}),
    )
}
fn csv_cell(v: &Value) -> String {
    match v {
        Value::String(s) => {
            let prefix = if s.trim_start().starts_with(['=', '+', '-', '@'])
                || s.starts_with(['\t', '\r', '\n'])
            {
                "'"
            } else {
                ""
            };
            format!("\"{prefix}{}\"", s.replace('"', "\"\""))
        }
        Value::Null => String::new(),
        _ => v.to_string(),
    }
}
struct Csv {
    c: Connection,
    f: Filter,
    chunk: Cursor<Vec<u8>>,
    cursor: Option<(i64, i64)>,
    done: bool,
}
impl Read for Csv {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let n = self.chunk.read(out)?;
        if n > 0 || self.done || out.is_empty() {
            return Ok(n);
        }
        let rows = self
            .f
            .rows(&self.c, 128, 0, self.cursor)
            .map_err(crate::storage::db_error)?;
        self.done = rows.len() < 128;
        let mut block = String::new();
        for r in rows {
            self.cursor = Some((
                r["received_at_ms"].as_i64().unwrap(),
                r["id"].as_i64().unwrap(),
            ));
            block.push_str(
                &COLUMNS
                    .iter()
                    .map(|k| csv_cell(&r[k]))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            block.push_str(",1\r\n");
        }
        self.chunk = Cursor::new(block.into_bytes());
        self.chunk.read(out)
    }
}
pub fn csv(c: Connection, q: &str) -> Result<ResponseBox> {
    let f = Filter::parse(&c, q)?;
    let headers = vec![
        header("Content-Type", "text/csv; charset=utf-8"),
        header(
            "Content-Disposition",
            "attachment; filename=loralab-receptions.csv",
        ),
        header("Cache-Control", "no-store"),
    ];
    let chunk = Cursor::new(format!("{},schema_version\r\n", COLUMNS.join(",")).into_bytes());
    Ok(Response::new(
        200.into(),
        headers,
        Csv {
            c,
            f,
            chunk,
            cursor: None,
            done: false,
        },
        None,
        None,
    )
    .boxed())
}
