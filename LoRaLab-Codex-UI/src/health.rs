use serde_json::{json, Value};
use std::{fs, path::Path, sync::Mutex, time::Instant};
struct Sample {
    at: Instant,
    cpu: Option<f64>,
    percent: Option<f64>,
    interval: f64,
}
pub struct Health {
    started: Instant,
    sample: Mutex<Sample>,
}
fn cpu_seconds() -> Option<f64> {
    let proc = fs::read_to_string("/proc/self/stat").ok()?;
    let mut values = proc.rsplit_once(") ")?.1.split_whitespace().skip(11);
    let user = values.next()?.parse::<u64>().ok()?;
    let system = values.next()?.parse::<u64>().ok()?;
    // sysconf membaca konstanta runtime tanpa pointer eksternal.
    let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    (hz > 0).then(|| (user + system) as f64 / hz as f64)
}
impl Health {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            started: now,
            sample: Mutex::new(Sample {
                at: now,
                cpu: cpu_seconds(),
                percent: None,
                interval: 0.,
            }),
        }
    }
    pub fn view(&self, dir: &Path, mut metrics: Value) -> Value {
        let mut sample = self.sample.lock().unwrap();
        let now = Instant::now();
        let elapsed = now.duration_since(sample.at).as_secs_f64();
        if elapsed >= 1. {
            let cpu = cpu_seconds();
            sample.percent = cpu.zip(sample.cpu).map(|(a, b)| 100. * (a - b) / elapsed);
            sample.interval = elapsed;
            sample.cpu = cpu;
            sample.at = now;
        }
        metrics["cpu_percent"] = json!(sample.percent);
        metrics["cpu_interval_s"] = json!(sample.interval);
        let cpu_note = if sample.cpu.is_none() {
            Some("Waktu CPU proses tidak tersedia di /proc")
        } else if sample.percent.is_none() {
            Some("CPU menunggu dua sampel dengan interval minimal 1 detik")
        } else {
            None
        };
        drop(sample);
        let rss = fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| {
                s.lines().find_map(|line| {
                    line.strip_prefix("VmRSS:")?
                        .split_whitespace()
                        .next()?
                        .parse::<f64>()
                        .ok()
                })
            })
            .map(|kb| kb / 1024.);
        let db = fs::metadata(dir.join("loralab.sqlite3"))
            .ok()
            .map(|m| m.len());
        let wal = match fs::metadata(dir.join("loralab.sqlite3-wal")) {
            Ok(m) => Some(m.len()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(0),
            _ => None,
        };
        let size = db.zip(wal).map(|(d, w)| d + w);
        let mut notes = vec!["CPU 100% setara satu inti"];
        if let Some(note) = cpu_note {
            notes.push(note)
        }
        if rss.is_none() {
            notes.push("VmRSS tidak tersedia di /proc")
        }
        if size.is_none() {
            notes.push("Ukuran berkas SQLite tidak tersedia")
        }
        metrics["metric_note"] = json!(notes.join(". "));
        metrics["rss_mib"] = json!(rss);
        metrics["db_bytes"] = json!(size);
        metrics["uptime_s"] = json!(self.started.elapsed().as_secs());
        metrics
    }
}
