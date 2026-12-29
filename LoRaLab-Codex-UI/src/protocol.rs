use crate::lorawan::FrameMetadata;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::collections::VecDeque;

pub struct Rxpk {
    pub radio: Value,
    pub payload: Vec<u8>,
    pub tmst: Option<u32>,
}

#[derive(Default)]
pub struct Monitor {
    push: u64,
    pull: u64,
    total: u64,
    last: Option<u64>,
    eui: Option<String>,
    rows: VecDeque<Value>,
    pub received: Vec<Rxpk>,
    pub rejected_rxpk: u64,
}
impl Monitor {
    pub fn total(&self) -> u64 {
        self.total
    }
    pub fn latest_rates(&self, count: usize) -> Vec<String> {
        self.rows
            .iter()
            .take(count)
            .filter_map(|r| r["rate"].as_str().map(str::to_owned))
            .collect()
    }

    pub fn snapshot(&self, host: &str) -> Value {
        json!({"host":host,"push":self.push,"pull":self.pull,"total":self.total,"last":self.last,"eui":self.eui,"rows":self.rows})
    }
    pub fn record_frames<'a>(&mut self, newest_first: impl Iterator<Item = &'a FrameMetadata>) {
        for (row, frame) in self.rows.iter_mut().zip(newest_first) {
            row["frame"] = frame.view();
        }
    }

    pub fn receive(&mut self, b: &[u8], time: u64) -> Option<[u8; 4]> {
        self.received.clear();
        self.rejected_rxpk = 0;
        if b.len() < 12 || b[0] != 2 {
            return None;
        }
        let eui = format!("{:016x}", u64::from_be_bytes(b[4..12].try_into().ok()?));
        let ack = match b[3] {
            2 if b.len() == 12 => {
                self.pull += 1;
                4
            }
            0 => {
                let obj: Value = serde_json::from_slice(&b[12..]).ok()?;
                if !obj["rxpk"].is_array() && !obj["stat"].is_object() {
                    return None;
                }
                self.push += 1;
                if let Some(list) = obj["rxpk"].as_array() {
                    for p in list {
                        let Some(data) = p["data"].as_str() else {
                            self.rejected_rxpk += 1;
                            continue;
                        };
                        let size = p["size"].as_u64().unwrap_or(0);
                        let payload = (1..=255)
                            .contains(&size)
                            .then_some(data)
                            .filter(|s| s.len() <= 344)
                            .and_then(|s| STANDARD.decode(s).ok())
                            .filter(|bytes| bytes.len() == size as usize);
                        let Some(payload) = payload else {
                            self.rejected_rxpk += 1;
                            continue;
                        };
                        self.total += 1;
                        let row = json!({"id":self.total,"time":time,"eui":eui,"freq":p["freq"].as_f64(),"rate":p["datr"].as_str().map(|r|r.chars().take(20).collect::<String>()),"rssi":p["rssi"].as_f64(),"snr":p["lsnr"].as_f64(),"crc":p["stat"].as_i64(),"size":size});
                        self.received.push(Rxpk {
                            radio: row.clone(),
                            payload,
                            tmst: p["tmst"].as_u64().and_then(|t| t.try_into().ok()),
                        });
                        self.rows.push_front(row);
                        self.rows.truncate(100);
                    }
                }
                1
            }
            _ => return None,
        };
        self.last = Some(time);
        self.eui = Some(eui);
        Some([2, b[1], b[2], ack])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_bad_headers() {
        let mut s = Monitor::default();
        for b in [
            &[2u8; 11][..],
            &[1; 12],
            &[2; 13],
            &[0; 12],
            &[2, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 1, 123],
        ] {
            assert!(s.receive(b, 0).is_none())
        }
        assert_eq!((s.push, s.pull, s.total, s.last), (0, 0, 0, None));
    }
    #[test]
    fn validate_and_limit() {
        let mut s = Monitor::default();
        let mut b = vec![2, 8, 9, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        b.extend_from_slice(br#"{"rxpk":[{"data":"AQ==","size":1},{"data":"AQ==","size":2},{"data":"!!","size":1}]}"#);
        for i in 0..105 {
            assert_eq!(s.receive(&b, i), Some([2, 8, 9, 1]));
        }
        assert_eq!(s.total, 105);
        assert_eq!(s.rows.len(), 100);
        assert_eq!(s.rows[0]["id"], 105);
        assert_eq!(s.rows[99]["id"], 6);
    }
}
