use crate::web::{ApiError, Result};
use rusqlite::Connection;
use serde_json::{json, Value};

fn items(c: &Connection, sql: &str, device: Option<&str>) -> Result<Vec<Value>> {
    let mut query = c.prepare(sql)?;
    let filters: &[Option<&str>] = if query.parameter_count() == 0 {
        &[]
    } else {
        std::slice::from_ref(&device)
    };
    let rows = query.query_map(rusqlite::params_from_iter(filters.iter()), |r| {
        r.get::<_, String>(0)
    })?;
    rows.map(|row| {
        serde_json::from_str(&row?)
            .map_err(|_| ApiError(503, "STORAGE_UNAVAILABLE", "Data jaringan belum siap"))
    })
    .collect()
}

pub fn snapshot(c: &Connection, mode: &str, query: &str) -> Result<Value> {
    let mut device = None;
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        if key != "device" || device.is_some() {
            return Err(ApiError::bad("Filter jaringan tidak valid"));
        }
        device = Some(crate::gateways::eui(&value)?);
    }
    let choice = device.as_deref();
    let tx = c.unchecked_transaction()?;
    let profiles = items(&tx,"
        SELECT json_object('id',id,'mode',mode,'mac',json_extract(definition,'$.mac'),
            'regional_revision',json_extract(definition,'$.regional_revision'),
            'variant',json_extract(definition,'$.variant'),
            'channels_hz',json_extract(definition,'$.channels_hz'),'rx_delay_s',json_extract(definition,'$.rx_delay_s'))
        FROM device_profiles LIMIT 1", choice)?;
    let devices = items(
        &tx,
        "
        SELECT json_object('dev_eui',dev_eui,'join_eui',join_eui,'dev_addr',dev_addr,
            'profile_id',profile_id,'archived',archived)
        FROM devices WHERE ?1 IS NULL OR dev_eui=?1 ORDER BY archived,dev_eui LIMIT 128",
        choice,
    )?;
    if device.is_some() && devices.is_empty() {
        return Err(ApiError::missing());
    }
    let sessions = items(
        &tx,
        "
        SELECT json_object('id',s.id,'dev_eui',s.dev_eui,'dev_addr',d.dev_addr,'state',s.state,
            'created_at',s.created_at,'activated_at',s.activated_at,'fcnt_up',s.fcnt_up,
            'fcnt_down_next',s.next_fcnt_down,'reason',s.stop_reason)
        FROM network_sessions s JOIN devices d USING(dev_eui)
        WHERE ?1 IS NULL OR s.dev_eui=?1 ORDER BY s.id DESC LIMIT 50",
        choice,
    )?;
    let joins = items(&tx,"
        SELECT json_object('reception_id',j.reception_id,'dev_eui',j.dev_eui,'dev_nonce',j.dev_nonce,
            'at',r.received_at_ms,'status',j.status,'session_id',j.network_session_id,'source',r.source)
        FROM join_requests j JOIN receptions r ON r.id=j.reception_id
        WHERE ?1 IS NULL OR j.dev_eui=?1 ORDER BY j.reception_id DESC LIMIT 50", choice)?;
    let attempts = items(&tx,"
        SELECT json_object('id',a.id,'session_id',a.network_session_id,'reception_id',a.reception_id,
            'frame_id',a.logical_frame_id,'gateway_eui',a.gateway_eui,'kind',a.kind,'window',a.window,
            'tmst',a.target_tmst,'target_at',a.target_at,'freq_hz',a.freq_hz,'datr',a.datr,'status',a.status,
            'reason',a.reason,'sent_at',a.sent_at,'ack_at',a.ack_at,'source',r.source)
        FROM downlink_attempts a JOIN network_sessions s ON s.id=a.network_session_id
        JOIN receptions r ON r.id=a.reception_id
        WHERE ?1 IS NULL OR s.dev_eui=?1 ORDER BY a.id DESC LIMIT 50", choice)?;
    let uplinks = items(&tx,"
        SELECT json_object('reception_id',u.reception_id,'frame_id',f.id,'session_id',f.network_session_id,
            'fcnt_up',f.fcnt_up,'fport',f.fport,'status',u.status,'at',r.received_at_ms,'source',r.source,'gateway_eui',g.eui,
            'dev_addr',m.dev_addr)
        FROM uplink_decisions u JOIN receptions r ON r.id=u.reception_id
        JOIN gateways g ON g.gateway_id=r.gateway_id JOIN frame_metadata m ON m.reception_id=r.id
        LEFT JOIN logical_frames f ON f.id=u.logical_frame_id
        LEFT JOIN network_sessions s ON s.id=f.network_session_id
        WHERE ?1 IS NULL OR s.dev_eui=?1 OR EXISTS
            (SELECT 1 FROM devices d WHERE d.dev_eui=?1 AND d.dev_addr=m.dev_addr)
        ORDER BY u.reception_id DESC LIMIT 50", choice)?;
    tx.commit()?;
    Ok(
        json!({"mode":mode,"profile":profiles.first(),"devices":devices,"sessions":sessions,
        "joins":joins,"attempts":attempts,"uplinks":uplinks}),
    )
}
