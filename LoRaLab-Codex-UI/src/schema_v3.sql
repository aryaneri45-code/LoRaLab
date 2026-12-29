CREATE TABLE device_profiles(
    id TEXT PRIMARY KEY,
    mode TEXT NOT NULL CHECK(mode IN ('local-test','radio')),
    definition TEXT NOT NULL
);
CREATE TABLE devices(
    dev_eui TEXT PRIMARY KEY,
    join_eui TEXT NOT NULL,
    dev_addr TEXT NOT NULL UNIQUE,
    profile_id TEXT NOT NULL REFERENCES device_profiles(id),
    key_ref TEXT NOT NULL UNIQUE,
    archived INTEGER NOT NULL CHECK(archived IN (0,1)),
    last_dev_nonce INTEGER CHECK(last_dev_nonce BETWEEN 0 AND 65535)
);
CREATE TABLE network_sessions(
    id INTEGER PRIMARY KEY CHECK(id BETWEEN 1 AND 16777215),
    dev_eui TEXT NOT NULL REFERENCES devices(dev_eui),
    dev_nonce INTEGER NOT NULL,
    state TEXT NOT NULL CHECK(state IN ('pending','active','retired')),
    created_at INTEGER NOT NULL,
    activated_at INTEGER,
    stop_reason TEXT,
    fcnt_up INTEGER CHECK(fcnt_up BETWEEN 0 AND 4294967295),
    next_fcnt_down INTEGER NOT NULL DEFAULT 0 CHECK(next_fcnt_down BETWEEN 0 AND 4294967296),
    UNIQUE(dev_eui, dev_nonce)
);
CREATE UNIQUE INDEX network_live_session ON network_sessions(dev_eui,state) WHERE state IN ('pending','active');
CREATE TABLE join_requests(
    reception_id INTEGER PRIMARY KEY REFERENCES receptions(id),
    dev_eui TEXT,
    join_eui TEXT,
    dev_nonce INTEGER,
    status TEXT NOT NULL,
    network_session_id INTEGER UNIQUE REFERENCES network_sessions(id)
);
CREATE TABLE downlink_attempts(
    id INTEGER PRIMARY KEY,
    network_session_id INTEGER NOT NULL REFERENCES network_sessions(id),
    reception_id INTEGER NOT NULL REFERENCES receptions(id),
    gateway_eui TEXT NOT NULL REFERENCES gateways(eui),
    kind TEXT NOT NULL CHECK(kind IN ('join_accept','uplink_ack')),
    logical_frame_id INTEGER REFERENCES logical_frames(id),
    window INTEGER CHECK(window IN (1,2)),
    token INTEGER,
    target_tmst INTEGER,
    target_at INTEGER,
    freq_hz INTEGER,
    datr TEXT,
    status TEXT NOT NULL,
    reason TEXT,
    sent_at INTEGER,
    ack_at INTEGER
);
CREATE INDEX session_downlinks ON downlink_attempts(network_session_id,kind);
CREATE INDEX frame_downlinks ON downlink_attempts(logical_frame_id);
CREATE TABLE logical_frames(
    id INTEGER PRIMARY KEY,
    network_session_id INTEGER NOT NULL REFERENCES network_sessions(id),
    fcnt_up INTEGER NOT NULL CHECK(fcnt_up BETWEEN 0 AND 4294967295),
    first_reception_id INTEGER NOT NULL REFERENCES receptions(id),
    first_at INTEGER NOT NULL,
    digest BLOB NOT NULL CHECK(length(digest)=32),
    confirmed INTEGER NOT NULL CHECK(confirmed IN (0,1)),
    fport INTEGER,
    application_eligible INTEGER NOT NULL CHECK(application_eligible IN (0,1)),
    UNIQUE(network_session_id,fcnt_up)
);
CREATE TABLE uplink_decisions(
    reception_id INTEGER PRIMARY KEY REFERENCES receptions(id),
    logical_frame_id INTEGER REFERENCES logical_frames(id),
    status TEXT NOT NULL
);
CREATE INDEX observations_by_frame ON uplink_decisions(logical_frame_id);
PRAGMA user_version=3;
