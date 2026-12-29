use crate::network::profile::Mode;
use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    fs, io,
    net::{Ipv4Addr, SocketAddrV4},
    path::PathBuf,
};

pub struct Config {
    pub udp: SocketAddrV4,
    pub http: SocketAddrV4,
    pub offline_seconds: u64,
    pub data_dir: PathBuf,
    pub config_file: PathBuf,
    pub queue_capacity: usize,
    pub mode: Mode,
    pub network_config: Option<PathBuf>,
    pub keys_dir: Option<PathBuf>,
}
const KEYS: [(&str, &str); 10] = [
    ("udp_host", "UDP_HOST"),
    ("udp_port", "LORALAB_UDP_PORT"),
    ("http_host", "LORALAB_HTTP_HOST"),
    ("http_port", "LORALAB_HTTP_PORT"),
    ("offline_seconds", "LORALAB_OFFLINE_SECONDS"),
    ("queue_capacity", "LORALAB_QUEUE_CAPACITY"),
    ("data_dir", "LORALAB_DATA_DIR"),
    ("mode", "LORALAB_MODE"),
    ("network_config", "LORALAB_NETWORK_CONFIG"),
    ("keys_dir", "LORALAB_KEYS_DIR"),
];
fn env_value(key: &str) -> Option<OsString> {
    env::var_os(key).filter(|v| !v.is_empty())
}
fn xdg(key: &str, fallback: &str) -> io::Result<PathBuf> {
    env_value(key)
        .map(PathBuf::from)
        .or_else(|| env_value("HOME").map(|h| PathBuf::from(h).join(fallback)))
        .map(|p| p.join("loralab"))
        .ok_or_else(|| io::Error::other(format!("Tentukan {key} atau HOME")))
}
impl Config {
    pub fn load(mut args: impl Iterator<Item = OsString>) -> io::Result<Self> {
        let mut cli = BTreeMap::new();
        while let Some(opt) = args.next() {
            let key = opt
                .to_str()
                .and_then(|s| s.strip_prefix("--"))
                .ok_or_else(|| io::Error::other("Opsi harus diawali --"))?
                .replace('-', "_");
            if key != "config" && !KEYS.iter().any(|(k, _)| *k == key) {
                return Err(io::Error::other("Opsi tidak dikenal"));
            }
            let value = args
                .next()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| io::Error::other("Opsi memerlukan nilai"))?;
            if cli.insert(key, value).is_some() {
                return Err(io::Error::other("Opsi berulang"));
            }
        }
        let explicit = cli
            .remove("config")
            .or_else(|| env_value("LORALAB_CONFIG"))
            .map(PathBuf::from);
        let config_file = match &explicit {
            Some(p) => p.clone(),
            None => xdg("XDG_CONFIG_HOME", ".config")?.join("config.toml"),
        };
        let mut settings = BTreeMap::<String, OsString>::new();
        match fs::read_to_string(&config_file) {
            Ok(s) => {
                let parsed = toml::from_str::<toml::Value>(&s)
                    .map_err(|_| io::Error::other("TOML tidak valid atau kunci berulang"))?;
                let toml::Value::Table(table) = parsed else {
                    return Err(io::Error::other("Konfigurasi TOML harus berupa tabel"));
                };
                for (k, v) in table {
                    if !KEYS.iter().any(|(key, _)| *key == k) {
                        return Err(io::Error::other("Kunci TOML tidak dikenal"));
                    }
                    let val = match v {
                        toml::Value::String(s) if !s.is_empty() => s,
                        toml::Value::Integer(i) => i.to_string(),
                        _ => return Err(io::Error::other("Nilai TOML tidak valid")),
                    };
                    settings.insert(k, val.into());
                }
            }
            Err(e) if explicit.is_none() && e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => {
                return Err(io::Error::new(
                    e.kind(),
                    format!("Konfigurasi {}: {e}", config_file.display()),
                ))
            }
        }
        for (k, var) in KEYS {
            if let Some(v) = env_value(var) {
                settings.insert(k.into(), v);
            }
        }
        settings.extend(cli);
        let get = |key: &str, default: &str| -> io::Result<String> {
            settings
                .get(key)
                .map(|v| {
                    v.to_str()
                        .map(str::to_owned)
                        .ok_or_else(|| io::Error::other("Nilai konfigurasi bukan UTF-8"))
                })
                .unwrap_or_else(|| Ok(default.into()))
        };
        let num = |key: &str, default: &str, min: u64, max: u64| -> io::Result<u64> {
            get(key, default)?
                .parse()
                .ok()
                .filter(|n| (min..=max).contains(n))
                .ok_or_else(|| io::Error::other(format!("{key} harus {min}–{max}")))
        };
        let addr = |key: &str| -> io::Result<Ipv4Addr> {
            get(key, "127.0.0.1")?
                .parse()
                .map_err(|_| io::Error::other(format!("{key} harus IPv4")))
        };
        let http_host = addr("http_host")?;
        if !http_host.is_loopback() {
            return Err(io::Error::other("HTTP memerlukan alamat loopback"));
        }
        let data_dir = match settings.get("data_dir") {
            Some(p) => PathBuf::from(p),
            None => xdg("XDG_DATA_HOME", ".local/share")?,
        };
        Ok(Self {
            udp: SocketAddrV4::new(addr("udp_host")?, num("udp_port", "1701", 0, 65535)? as u16),
            http: SocketAddrV4::new(http_host, num("http_port", "3000", 0, 65535)? as u16),
            offline_seconds: num("offline_seconds", "90", 1, 86400 * 365)?,
            queue_capacity: num("queue_capacity", "1024", 1, 16384)? as usize,
            data_dir,
            config_file,
            mode: Mode::parse(&get("mode", "monitor")?)?,
            network_config: settings.get("network_config").map(PathBuf::from),
            keys_dir: settings.get("keys_dir").map(PathBuf::from),
        })
    }
}
