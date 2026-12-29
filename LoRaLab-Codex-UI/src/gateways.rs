use crate::web::{ApiError, Result};
use rusqlite::{params, Connection, Row, TransactionBehavior};
use serde_json::{json, Value};

pub fn eui(s: &str) -> Result<String> {
    if s.len() != 16 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ApiError::bad("EUI harus 16 digit hex"));
    }
    Ok(s.to_ascii_lowercase())
}
const SELECT:&str="SELECT gateway_id,eui,name,model,registered_at,archived_at,last_seen_at,last_radio_at FROM gateways";
fn row(r: &Row, now: u64, threshold: u64) -> rusqlite::Result<Value> {
    let seen = r.get::<_, Option<u64>>(6)?;
    let registered = r.get::<_, Option<u64>>(4)?;
    let archived = r.get::<_, Option<u64>>(5)?;
    let status = match seen {
        None => "unseen",
        Some(t) if now.saturating_sub(t) < threshold * 1000 => "online",
        Some(_) => "offline",
    };
    Ok(
        json!({"gateway_id":r.get::<_,i64>(0)?,"eui":r.get::<_,String>(1)?,"name":r.get::<_,Option<String>>(2)?,"model":r.get::<_,Option<String>>(3)?,
        "registered_at":registered,"archived_at":archived,"last_seen_at":seen,"last_radio_at":r.get::<_,Option<u64>>(7)?,"status":status,
        "registration":if archived.is_some(){"archived"}else if registered.is_some(){"registered"}else{"detected"}}),
    )
}
pub fn list(c: &Connection, now: u64, threshold: u64) -> Result<Value> {
    let mut stmt = c.prepare(&format!("{SELECT} ORDER BY last_seen_at DESC,eui"))?;
    let items = stmt
        .query_map([], |r| row(r, now, threshold))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(json!({"items":items}))
}
fn field<'a>(obj: &'a Value, key: &str) -> Result<Option<&'a str>> {
    match obj.get(key) {
        None => Ok(None),
        Some(v) => v
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.chars().count() <= 120)
            .map(Some)
            .ok_or_else(|| ApiError::bad("Nama atau model tidak valid")),
    }
}
pub fn change(
    c: &mut Connection,
    id: Option<&str>,
    body: &Value,
    now: u64,
    threshold: u64,
) -> Result<Value> {
    let obj = body
        .as_object()
        .ok_or_else(|| ApiError::bad("Objek JSON diperlukan"))?;
    let allowed = if id.is_some() {
        ["archived", "name", "model"]
    } else {
        ["eui", "name", "model"]
    };
    if obj.is_empty() || obj.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err(ApiError::bad("Bidang gateway tidak valid"));
    }
    let key = eui(id.or_else(|| body["eui"].as_str()).unwrap_or(""))?;
    let name = field(body, "name")?;
    let model = field(body, "model")?;
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if id.is_some() {
        let archived = body
            .get("archived")
            .map(|v| {
                v.as_bool()
                    .ok_or_else(|| ApiError::bad("archived harus boolean"))
            })
            .transpose()?;
        let n=tx.execute("UPDATE gateways SET name=coalesce(?1,name),model=coalesce(?2,model),archived_at=CASE ?3 WHEN 1 THEN coalesce(archived_at,?4) WHEN 0 THEN NULL ELSE archived_at END WHERE eui=?5",params![name,model,archived,now,key])?;
        if n == 0 {
            return Err(ApiError::missing());
        }
    } else {
        let name = name.ok_or_else(|| ApiError::bad("Nama wajib diisi"))?;
        let n=tx.execute("INSERT INTO gateways(eui,name,model,registered_at) VALUES(?,?,?,?) ON CONFLICT(eui) DO UPDATE SET name=excluded.name,model=excluded.model,registered_at=excluded.registered_at,archived_at=NULL WHERE gateways.registered_at IS NULL",params![key,name,model,now])?;
        if n == 0 {
            return Err(ApiError(409, "ALREADY_REGISTERED", "EUI sudah terdaftar"));
        }
    }
    let item = tx.query_row(&format!("{SELECT} WHERE eui=?"), [key], |r| {
        row(r, now, threshold)
    })?;
    tx.commit()?;
    Ok(item)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threshold_is_per_gateway() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch(include_str!("schema.sql")).unwrap();
        c.execute_batch("INSERT INTO gateways(eui,last_seen_at,last_radio_at) VALUES('0000000000000001',10,10),('0000000000000002',11,NULL)").unwrap();
        let items = list(&c, 90010, 90).unwrap();
        assert_eq!(items["items"][0]["status"], "online");
        assert_eq!(items["items"][1]["status"], "offline");
    }
}
