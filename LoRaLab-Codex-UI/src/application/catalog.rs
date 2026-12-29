use super::{query_pairs, Pagination, APPLICATIONS};
use crate::{
    gateways,
    web::{ApiError, Result},
};
use rusqlite::{params, Connection, OptionalExtension, Row, TransactionBehavior};
use serde::Deserialize;
use serde_json::{json, Value};

fn application(r: &Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "application_id":r.get::<_,i64>(0)?,"name":r.get::<_,String>(1)?,
        "created_at":r.get::<_,i64>(2)?,"archived_at":r.get::<_,Option<i64>>(3)?
    }))
}

fn binding(r: &Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "binding_id":r.get::<_,i64>(0)?,"device_id":r.get::<_,String>(1)?,
        "application_id":r.get::<_,i64>(2)?,"profile_version":r.get::<_,Option<i64>>(3)?,
        "valid_from":r.get::<_,i64>(4)?,"valid_to":r.get::<_,Option<i64>>(5)?,
        "retain_fixture":r.get::<_,bool>(6)?
    }))
}

const BINDING: &str = "SELECT id,device_id,application_id,profile_version,valid_from,valid_to,retain_fixture FROM device_bindings";

type CatalogRow = fn(&Row<'_>) -> rusqlite::Result<Value>;

pub fn list(c: &mut Connection, path: &str, query: &str) -> Result<Value> {
    let p = pagination(query)?;
    let tx = c.transaction()?;
    let (table, sql, row): (&str, &str, CatalogRow) = if path == APPLICATIONS {
        (
            "applications",
            "SELECT id,name,created_at,archived_at FROM applications ORDER BY id",
            application,
        )
    } else {
        ("devices", "SELECT d.dev_eui,d.archived,b.application_id,b.profile_version,b.retain_fixture
                     FROM devices d LEFT JOIN device_bindings b ON b.device_id=d.dev_eui AND b.valid_to IS NULL
                     ORDER BY d.dev_eui", |r| Ok(json!({
            "device_id":r.get::<_,String>(0)?,"archived":r.get::<_,bool>(1)?,
            "application_id":r.get::<_,Option<i64>>(2)?,"profile_version":r.get::<_,Option<i64>>(3)?,
            "retain_fixture":r.get::<_,Option<bool>>(4)?
        })))
    };
    let total = tx.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))?;
    let mut stmt = tx.prepare(&format!("{sql} LIMIT ? OFFSET ?"))?;
    let items = stmt
        .query_map(params![p.limit, p.offset()], row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(p.response(items, total))
}

fn pagination(query: &str) -> Result<Pagination> {
    let mut p = Pagination::default();
    for pair in query_pairs(query) {
        let (key, value) = pair?;
        if !p.parse(&key, &value)? {
            return Err(ApiError::bad("Filter tidak valid"));
        }
    }
    Ok(p)
}

pub fn bindings(c: &mut Connection, device: &str, query: &str) -> Result<Value> {
    let device = gateways::eui(device)?;
    let p = pagination(query)?;
    let tx = c.transaction()?;
    device_archived(&tx, &device)?;
    let total = tx.query_row(
        "SELECT count(*) FROM device_bindings WHERE device_id=?",
        [&device],
        |r| r.get(0),
    )?;
    let mut stmt = tx.prepare(&format!(
        "{BINDING} WHERE device_id=? ORDER BY valid_from DESC LIMIT ? OFFSET ?"
    ))?;
    let items = stmt
        .query_map(params![device, p.limit, p.offset()], binding)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(p.response(items, total))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApplicationChange {
    name: Option<String>,
    archived: Option<bool>,
}

pub fn change_application(c: &mut Connection, id: Option<i64>, body: Value) -> Result<Value> {
    let input: ApplicationChange =
        serde_json::from_value(body).map_err(|_| ApiError::bad("Bidang aplikasi tidak valid"))?;
    let name = input.name.as_deref().map(str::trim);
    if name
        .is_some_and(|s| s.is_empty() || s.chars().count() > 120 || s.chars().any(char::is_control))
    {
        return Err(ApiError::bad("Nama aplikasi tidak valid"));
    }
    if input.archived == Some(false) || (name.is_none() && input.archived.is_none()) {
        return Err(ApiError::bad("Perubahan aplikasi tidak valid"));
    }
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let now = crate::now_ms() as i64;
    let id = if let Some(id) = id {
        let n = tx.execute(
            "UPDATE applications SET name=coalesce(?,name) WHERE id=?",
            params![name, id],
        )?;
        if n == 0 {
            return Err(ApiError::missing());
        }
        if input.archived == Some(true) {
            let mut active = tx.prepare("SELECT device_id,valid_from FROM device_bindings WHERE application_id=? AND valid_to IS NULL")?;
            let active = active
                .query_map([id], |r| Ok((r.get::<_, String>(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let mut end = now;
            for (device, start) in active {
                end = end.max(boundary(&tx, &device, Some(start), now)?);
            }
            tx.execute(
                "UPDATE device_bindings SET valid_to=? WHERE application_id=? AND valid_to IS NULL",
                params![end, id],
            )?;
            tx.execute(
                "UPDATE applications SET archived_at=coalesce(archived_at,?) WHERE id=?",
                params![end, id],
            )?;
        }
        id
    } else {
        if input.archived.is_some() {
            return Err(ApiError::bad("Aplikasi baru harus aktif"));
        }
        tx.execute(
            "INSERT INTO applications(name,created_at) VALUES(?,?)",
            params![
                name.ok_or_else(|| ApiError::bad("Nama aplikasi wajib diisi"))?,
                now
            ],
        )?;
        tx.last_insert_rowid()
    };
    let value = tx.query_row(
        "SELECT id,name,created_at,archived_at FROM applications WHERE id=?",
        [id],
        application,
    )?;
    tx.commit()?;
    Ok(value)
}

fn device_archived(c: &Connection, device: &str) -> Result<bool> {
    c.query_row(
        "SELECT archived FROM devices WHERE dev_eui=?",
        [device],
        |r| r.get(0),
    )
    .optional()?
    .ok_or_else(ApiError::missing)
}

fn boundary(c: &Connection, device: &str, start: Option<i64>, now: i64) -> rusqlite::Result<i64> {
    let last_frame: Option<i64> = c.query_row(
        "SELECT max(f.first_at) FROM network_sessions s JOIN logical_frames f ON f.network_session_id=s.id WHERE s.dev_eui=?",
        [device], |r| r.get(0),
    )?;
    let last_end: Option<i64> = c.query_row(
        "SELECT max(valid_to) FROM device_bindings WHERE device_id=?",
        [device],
        |r| r.get(0),
    )?;
    Ok(now
        .max(start.map_or(0, |v| v + 1))
        .max(last_frame.map_or(0, |v| v + 1))
        .max(last_end.unwrap_or(0)))
}

pub fn change_binding(
    c: &mut Connection,
    device: &str,
    replace: bool,
    body: Value,
    local_test: bool,
) -> Result<Value> {
    let device = gateways::eui(device)?;
    let fields = body
        .as_object()
        .ok_or_else(|| ApiError::bad("Objek JSON diperlukan"))?;
    if fields.keys().any(|key| {
        !matches!(
            key.as_str(),
            "application_id" | "profile_version" | "retain_fixture"
        )
    }) {
        return Err(ApiError::bad("Bidang binding tidak valid"));
    }
    let id = match fields.get("application_id") {
        Some(Value::Null) if replace && fields.len() == 1 => None,
        Some(v) => Some(
            v.as_i64()
                .filter(|n| *n > 0)
                .ok_or_else(|| ApiError::bad("ID aplikasi tidak valid"))?,
        ),
        None => return Err(ApiError::bad("ID aplikasi wajib diisi")),
    };
    let profile = match fields.get("profile_version") {
        None | Some(Value::Null) => None,
        Some(v) if local_test && v.as_i64() == Some(1) => Some(1_i64),
        _ => {
            return Err(ApiError::bad(
                "Profil fixture DHT22 hanya tersedia di mode uji lokal",
            ))
        }
    };
    let retain = match fields.get("retain_fixture") {
        None | Some(Value::Bool(false)) => false,
        Some(Value::Bool(true)) if profile.is_some() => true,
        _ => return Err(ApiError::bad("Retensi memerlukan profil fixture DHT22")),
    };
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if device_archived(&tx, &device)? && id.is_some() {
        return Err(ApiError(409, "DEVICE_ARCHIVED", "Perangkat diarsipkan"));
    }
    if let Some(id) = id {
        let archived: Option<i64> = tx
            .query_row(
                "SELECT archived_at FROM applications WHERE id=?",
                [id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(ApiError::missing)?;
        if archived.is_some() {
            return Err(ApiError(409, "APPLICATION_ARCHIVED", "Aplikasi diarsipkan"));
        }
    }
    let current: Option<(i64, i64, bool)> = tx
        .query_row(
            "SELECT id,valid_from,(application_id IS ?1 AND profile_version IS ?2 AND retain_fixture=?3)
             FROM device_bindings WHERE device_id=?4 AND valid_to IS NULL",
            params![id,profile,retain,device],
            |r| Ok((r.get(0)?, r.get(1)?,r.get(2)?)),
        )
        .optional()?;
    if current.is_some() && !replace {
        return Err(ApiError(
            409,
            "BINDING_OVERLAP",
            "Perangkat sudah memiliki binding aktif",
        ));
    }
    if let Some((active, _, true)) = current {
        return Ok(tx.query_row(&format!("{BINDING} WHERE id=?"), [active], binding)?);
    }
    let at = boundary(
        &tx,
        &device,
        current.map(|(_, start, _)| start),
        crate::now_ms() as i64,
    )?;
    if let Some((prior, _, _)) = current {
        tx.execute(
            "UPDATE device_bindings SET valid_to=? WHERE id=?",
            params![at, prior],
        )?;
    }
    let value = if let Some(id) = id {
        tx.execute("INSERT INTO device_bindings(device_id,application_id,profile_version,retain_fixture,valid_from) VALUES(?,?,?,?,?)",
            params![device,id,profile,retain,at])?;
        tx.query_row(
            &format!("{BINDING} WHERE id=?"),
            [tx.last_insert_rowid()],
            binding,
        )?
    } else {
        json!({"device_id":device,"application_id":null,"valid_from":at})
    };
    tx.commit()?;
    Ok(value)
}
