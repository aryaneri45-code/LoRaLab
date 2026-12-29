CREATE TABLE frame_metadata(
    reception_id INTEGER PRIMARY KEY REFERENCES receptions(id) ON DELETE CASCADE,
    parser_version TEXT,
    parse_status TEXT NOT NULL CHECK(parse_status IN ('ok','malformed','unsupported','unavailable')),
    mic_status TEXT NOT NULL CHECK(mic_status IN ('not_checked','unavailable')),
    reason TEXT,
    mtype TEXT,
    major INTEGER,
    join_eui TEXT,
    dev_eui TEXT,
    dev_nonce INTEGER,
    dev_addr TEXT,
    fctrl INTEGER,
    fcnt16 INTEGER,
    fopts_len INTEGER,
    fport INTEGER
);
INSERT INTO frame_metadata(reception_id,parse_status,mic_status,reason)
SELECT id,'unavailable','unavailable','payload_unavailable' FROM receptions;
PRAGMA user_version=2;
