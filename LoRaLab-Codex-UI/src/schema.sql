CREATE TABLE schema_migrations(version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL);
CREATE TABLE sessions(id TEXT PRIMARY KEY, started_at INTEGER NOT NULL, ended_at INTEGER, version TEXT NOT NULL, stop_reason TEXT);
CREATE TABLE gateways(gateway_id INTEGER PRIMARY KEY, eui TEXT UNIQUE NOT NULL, name TEXT, model TEXT, registered_at INTEGER, archived_at INTEGER, last_seen_at INTEGER, last_radio_at INTEGER);
CREATE TABLE receptions(id INTEGER PRIMARY KEY, session_id TEXT NOT NULL REFERENCES sessions(id), seq INTEGER NOT NULL, gateway_id INTEGER NOT NULL REFERENCES gateways(gateway_id), received_at_ms INTEGER NOT NULL, source TEXT NOT NULL, freq_hz INTEGER, datr TEXT, sf INTEGER, bw_khz INTEGER, rssi_dbm REAL, snr_db REAL, crc INTEGER, size_bytes INTEGER NOT NULL, UNIQUE(session_id,seq));
CREATE INDEX receptions_time ON receptions(received_at_ms,id);
CREATE INDEX receptions_gateway ON receptions(gateway_id,received_at_ms);
CREATE INDEX receptions_sf ON receptions(sf,received_at_ms);
PRAGMA user_version=1;
