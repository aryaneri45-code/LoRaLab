use rusqlite::{params, Connection};

pub(super) fn decode(c: &Connection, result_id: i64, bytes: &[u8]) -> rusqlite::Result<()> {
    let reading = match *bytes {
        [t_hi, t_lo, h_hi, h_lo] => {
            let humidity = u16::from_be_bytes([h_hi, h_lo]);
            if humidity > 10_000 {
                Err("humidity_out_of_range")
            } else {
                Ok((i16::from_be_bytes([t_hi, t_lo]), humidity))
            }
        }
        _ => Err("invalid_sensor_length"),
    };
    let (status, reason) = match reading {
        Ok((temperature, humidity)) => {
            c.execute(
                "INSERT INTO sensor_readings VALUES(?,?,?)",
                params![result_id, temperature, humidity],
            )?;
            ("decoded", None)
        }
        Err(reason) => ("invalid", Some(reason)),
    };
    c.execute(
        "UPDATE app_events SET decode_status=?,reason=?,sensor_bytes=? WHERE id=?",
        params![status, reason, bytes.len(), result_id],
    )?;
    Ok(())
}
