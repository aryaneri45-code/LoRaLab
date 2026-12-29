use crate::{application, gateways, storage::Counters, Config, Endpoint, State};
use rusqlite::{Connection, OpenFlags};
use serde_json::{json, Value};
use std::{
    io::{self, Read},
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};
use tiny_http::{Header, Method, Request, Response, ResponseBox};
pub struct Web {
    pub network: Option<Arc<crate::network::profile::NetworkConfig>>,
    pub cfg: Config,
    pub health: crate::health::Health,
    pub endpoint: Endpoint,
    pub state: Arc<Mutex<State>>,
    pub counters: Arc<Counters>,
}
#[derive(Debug)]
pub struct ApiError(pub u16, pub &'static str, pub &'static str);
pub type Result<T> = std::result::Result<T, ApiError>;
impl ApiError {
    pub fn bad(s: &'static str) -> Self {
        Self(400, "INVALID_INPUT", s)
    }
    pub fn missing() -> Self {
        Self(404, "NOT_FOUND", "Tidak ditemukan")
    }
}
impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self {
        eprintln!("SQLite: {e}");
        Self(503, "STORAGE_UNAVAILABLE", "Penyimpanan belum siap")
    }
}
pub fn header(key: &str, value: &str) -> Header {
    Header::from_bytes(key, value).unwrap()
}
fn data(body: Vec<u8>, mime: &str, status: u16) -> ResponseBox {
    Response::from_data(body)
        .with_status_code(status)
        .with_header(header("Content-Type", mime))
        .with_header(header("Cache-Control", "no-store"))
        .boxed()
}
fn json_response(v: Value, status: u16) -> ResponseBox {
    data(
        v.to_string().into_bytes(),
        "application/json; charset=utf-8",
        status,
    )
}
pub fn legacy(
    path: &str,
    mut peer: SocketAddr,
    state: &Mutex<State>,
    ep: &Endpoint,
) -> Option<Value> {
    if path == "/api" {
        let mut v = state
            .lock()
            .unwrap()
            .monitor
            .snapshot(&ep.udp.ip().to_string());
        v["session_id"] = json!(ep.session_id);
        v["http_port"] = json!(ep.http.port());
        v["udp_port"] = json!(ep.udp.port());
        return Some(v);
    }
    let start = path.starts_with("/api/simulasi/start/");
    let port = path
        .strip_prefix("/api/simulasi/start/")
        .or_else(|| path.strip_prefix("/api/simulasi/"))?
        .parse()
        .ok()?;
    peer.set_port(port);
    let mut state = state.lock().unwrap();
    state
        .simulations
        .retain(|(p, t)| *p != peer && t.elapsed() < Duration::from_secs(15));
    if start && ep.udp.ip().is_loopback() {
        state
            .simulations
            .push_front((peer, std::time::Instant::now()));
        state.simulations.truncate(128);
    }
    let mut view = state.receipt(peer);
    view["session_id"] = json!(ep.session_id);
    Some(view)
}
impl Web {
    pub fn connection(&self, write: bool) -> Result<Connection> {
        let flags = if write {
            OpenFlags::SQLITE_OPEN_READ_WRITE
        } else {
            OpenFlags::SQLITE_OPEN_READ_ONLY
        };
        let c = Connection::open_with_flags(self.cfg.data_dir.join("loralab.sqlite3"), flags)?;
        c.busy_timeout(Duration::from_secs(3))?;
        c.execute_batch("PRAGMA foreign_keys=ON")?;
        Ok(c)
    }
    fn read_body(&self, req: &mut Request) -> Result<Value> {
        let h = |name: &'static str| {
            req.headers()
                .iter()
                .find(|h| h.field.equiv(name))
                .map(|h| h.value.as_str())
        };
        let hosts = [
            self.endpoint.http.to_string(),
            format!("localhost:{}", self.endpoint.http.port()),
        ];
        let host = h("Host")
            .filter(|s| hosts.iter().any(|v| v == s))
            .ok_or(ApiError::bad("Host tidak sesuai"))?;
        if h("Origin").is_some_and(|o| o != format!("http://{host}")) {
            return Err(ApiError::bad("Asal tidak sesuai"));
        }
        if h("Content-Type").and_then(|v| v.split(';').next()) != Some("application/json") {
            return Err(ApiError(415, "MEDIA_TYPE", "Gunakan application/json"));
        }
        let mut bytes = Vec::new();
        req.as_reader()
            .take(8193)
            .read_to_end(&mut bytes)
            .map_err(|_| ApiError::bad("Badan permintaan tidak lengkap"))?;
        if bytes.len() > 8192 {
            return Err(ApiError(413, "TOO_LARGE", "Permintaan terlalu besar"));
        }
        serde_json::from_slice(&bytes).map_err(|_| ApiError::bad("JSON tidak valid"))
    }
    fn route(&self, req: &mut Request) -> Result<ResponseBox> {
        let url = req.url().to_owned();
        let path = url.split('?').next().unwrap();
        let now = crate::now_ms();
        let query = url.split_once('?').map_or("", |(_, q)| q);
        if req.method() == &Method::Get {
            macro_rules! asset {
                ($p:literal,$m:literal) => {
                    Some((&include_bytes!($p)[..], $m))
                };
            }
            let asset = match path {
                "/tokens.css" => asset!("../design-system/tokens.css", "text/css"),
                "/components.css" => asset!("../design-system/components.css", "text/css"),
                "/fonts/manrope.woff2" => {
                    asset!("../design-system/fonts/manrope.woff2", "font/woff2")
                }
                "/fonts/jetbrains-mono.woff2" => {
                    asset!("../design-system/fonts/jetbrains-mono.woff2", "font/woff2")
                }
                "/icons/loralab.svg" => {
                    asset!("../design-system/icons/loralab.svg", "image/svg+xml")
                }
                "/icons/sprite.svg" => asset!("../design-system/icons/sprite.svg", "image/svg+xml"),
                "/app.css" => asset!("../ui/app.css", "text/css"),
                "/applications.js" => asset!("../ui/applications.js", "text/javascript"),
                "/app.js" => asset!("../ui/app.js", "text/javascript"),
                _ => None,
            };
            if let Some((bytes, mime)) = asset {
                return Ok(data(bytes.to_vec(), mime, 200));
            }
        }
        match (req.method(), path) {
            (&Method::Get, "/api/v1/system") => Ok(json_response(
                self.health.view(&self.cfg.data_dir, self.counters.view()),
                200,
            )),
            (&Method::Get, "/api/v1/settings") => Ok(json_response(
                json!({"udp":self.endpoint.udp.to_string(),"http":self.endpoint.http.to_string(),"database":self.cfg.data_dir.join("loralab.sqlite3"),"config_file":self.cfg.config_file,"queue_capacity":self.cfg.queue_capacity,"offline_seconds":self.cfg.offline_seconds,"mode":self.cfg.mode.name(),"profile":self.network.as_ref().map(|n| &n.profile.id)}),
                200,
            )),
            (&Method::Get, "/api/v1/network") => Ok(json_response(
                crate::network::view::snapshot(
                    &self.connection(false)?,
                    self.cfg.mode.name(),
                    query,
                )?,
                200,
            )),
            (&Method::Get, "/api/v1/receptions") => Ok(json_response(
                crate::history::page(&self.connection(false)?, query)?,
                200,
            )),
            (&Method::Get, p) if p.starts_with("/api/v1/receptions/") => Ok(json_response(
                crate::history::detail(
                    &self.connection(false)?,
                    &p["/api/v1/receptions/".len()..],
                )?,
                200,
            )),
            (&Method::Get, "/api/v1/analytics") => Ok(json_response(
                crate::history::analytics(&self.connection(false)?, query)?,
                200,
            )),
            (&Method::Get, "/api/v1/receptions.csv") => {
                crate::history::csv(self.connection(false)?, query)
            }
            (&Method::Get, "/gateways.js") => Ok(data(
                include_bytes!("../ui/gateways.js").to_vec(),
                "text/javascript",
                200,
            )),
            (&Method::Get, "/") => Ok(data(
                include_bytes!("../ui/index.html").to_vec(),
                "text/html; charset=utf-8",
                200,
            )),
            (&Method::Get, p @ ("/api/v1/applications" | "/api/v1/devices")) => Ok(json_response(
                application::list(&mut self.connection(false)?, p, query)?,
                200,
            )),
            (&Method::Post, "/api/v1/applications") => {
                let body = self.read_body(req)?;
                Ok(json_response(
                    application::change_application(&mut self.connection(true)?, None, body)?,
                    201,
                ))
            }
            (&Method::Patch, p) if p.starts_with("/api/v1/applications/") => {
                let id = application::positive(&p["/api/v1/applications/".len()..])?;
                let body = self.read_body(req)?;
                Ok(json_response(
                    application::change_application(&mut self.connection(true)?, Some(id), body)?,
                    200,
                ))
            }
            (method, p) if p.starts_with("/api/v1/devices/") && p.ends_with("/bindings") => {
                let device = p
                    .strip_prefix("/api/v1/devices/")
                    .unwrap()
                    .strip_suffix("/bindings")
                    .ok_or_else(ApiError::missing)?;
                match method {
                    Method::Get => Ok(json_response(
                        application::bindings(&mut self.connection(false)?, device, query)?,
                        200,
                    )),
                    Method::Post | Method::Patch => {
                        let replace = method == &Method::Patch;
                        let body = self.read_body(req)?;
                        Ok(json_response(
                            application::change_binding(
                                &mut self.connection(true)?,
                                device,
                                replace,
                                body,
                                self.cfg.mode == crate::network::profile::Mode::LocalTest,
                            )?,
                            if replace { 200 } else { 201 },
                        ))
                    }
                    _ => Err(ApiError::missing()),
                }
            }
            (&Method::Get, "/api/v1/events") => Ok(json_response(
                application::page(&mut self.connection(false)?, query, false)?,
                200,
            )),
            (&Method::Get, "/api/v1/readings") => Ok(json_response(
                application::page(&mut self.connection(false)?, query, true)?,
                200,
            )),
            (&Method::Get, "/api/v1/events.csv") => {
                application::csv(self.connection(false)?, query)
            }
            (method, p) if p.starts_with("/api/v1/events/") => {
                let tail = &p["/api/v1/events/".len()..];
                let local_test = self.cfg.mode == crate::network::profile::Mode::LocalTest;
                match (method, tail.split_once('/')) {
                    (Method::Get, None) => Ok(json_response(
                        application::detail(
                            &mut self.connection(false)?,
                            application::positive(tail)?,
                            query,
                            local_test,
                        )?,
                        200,
                    )),
                    (Method::Get, Some((id, "revisions"))) => Ok(json_response(
                        application::revisions(
                            &mut self.connection(false)?,
                            application::positive(id)?,
                            query,
                        )?,
                        200,
                    )),
                    (Method::Post, Some((id, "reprocess"))) => {
                        let body = self.read_body(req)?;
                        Ok(json_response(
                            application::reprocess(
                                &mut self.connection(true)?,
                                application::positive(id)?,
                                body,
                                local_test,
                            )?,
                            201,
                        ))
                    }
                    _ => Err(ApiError::missing()),
                }
            }
            (&Method::Get, "/api/v1/gateways") => Ok(json_response(
                gateways::list(&self.connection(false)?, now, self.cfg.offline_seconds)?,
                200,
            )),
            (&Method::Post, "/api/v1/gateways") => {
                let body = self.read_body(req)?;
                Ok(json_response(
                    gateways::change(
                        &mut self.connection(true)?,
                        None,
                        &body,
                        now,
                        self.cfg.offline_seconds,
                    )?,
                    201,
                ))
            }
            (&Method::Patch, p) if p.starts_with("/api/v1/gateways/") => {
                let body = self.read_body(req)?;
                Ok(json_response(
                    gateways::change(
                        &mut self.connection(true)?,
                        p.strip_prefix("/api/v1/gateways/"),
                        &body,
                        now,
                        self.cfg.offline_seconds,
                    )?,
                    200,
                ))
            }
            (&Method::Get, p) => legacy(
                p,
                *req.remote_addr().ok_or_else(ApiError::missing)?,
                &self.state,
                &self.endpoint,
            )
            .map(|mut v| {
                if p == "/api" {
                    v["mode"] = json!(self.cfg.mode.name());
                }
                json_response(v, 200)
            })
            .ok_or_else(ApiError::missing),
            _ => Err(ApiError::missing()),
        }
    }
    pub fn serve(&self, mut req: Request) -> io::Result<()> {
        let resp = self
            .route(&mut req)
            .unwrap_or_else(|e| json_response(json!({"code":e.1,"message":e.2}), e.0));
        req.respond(resp)
    }
}
