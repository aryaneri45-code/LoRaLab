CREATE TABLE applications(
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    archived_at INTEGER
);
CREATE TABLE decoder_profiles(
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);
INSERT INTO decoder_profiles VALUES(1,'DHT22 fixture');
CREATE TABLE device_bindings(
    id INTEGER PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES devices(dev_eui),
    application_id INTEGER NOT NULL REFERENCES applications(id),
    profile_version INTEGER REFERENCES decoder_profiles(version),
    retain_fixture INTEGER NOT NULL DEFAULT 0 CHECK(retain_fixture IN (0,1)),
    valid_from INTEGER NOT NULL,
    valid_to INTEGER CHECK(valid_to>valid_from)
);
CREATE UNIQUE INDEX current_device_binding ON device_bindings(device_id) WHERE valid_to IS NULL;
CREATE INDEX binding_by_device_time ON device_bindings(device_id,valid_from);
CREATE TRIGGER binding_no_overlap BEFORE INSERT ON device_bindings
WHEN EXISTS(SELECT 1 FROM device_bindings b WHERE b.device_id=new.device_id
    AND (b.valid_to IS NULL OR new.valid_from < b.valid_to)
    AND (new.valid_to IS NULL OR b.valid_from < new.valid_to))
BEGIN
    SELECT RAISE(ABORT,'binding overlap');
END;
CREATE TRIGGER binding_close_only BEFORE UPDATE ON device_bindings
WHEN old.valid_to IS NOT NULL OR new.valid_to IS NULL
    OR new.id IS NOT old.id OR new.device_id IS NOT old.device_id
    OR new.application_id IS NOT old.application_id OR new.profile_version IS NOT old.profile_version
    OR new.valid_from IS NOT old.valid_from OR new.retain_fixture IS NOT old.retain_fixture
    OR EXISTS(SELECT 1 FROM device_bindings b WHERE b.device_id=new.device_id AND b.id!=new.id
        AND (b.valid_to IS NULL OR new.valid_from < b.valid_to) AND b.valid_from < new.valid_to)
BEGIN
    SELECT RAISE(ABORT,'invalid binding change');
END;
CREATE TABLE app_events(
    id INTEGER PRIMARY KEY,
    logical_frame_id INTEGER NOT NULL REFERENCES logical_frames(id),
    binding_id INTEGER NOT NULL REFERENCES device_bindings(id),
    profile_version INTEGER REFERENCES decoder_profiles(version),
    decode_status TEXT NOT NULL CHECK(decode_status IN ('skipped','deferred','invalid','decoded')),
    reason TEXT,
    sensor_bytes INTEGER CHECK(sensor_bytes BETWEEN 0 AND 255),
    revision INTEGER NOT NULL CHECK(revision>=1),
    processed_at INTEGER NOT NULL,
    UNIQUE(logical_frame_id,revision)
);
CREATE INDEX app_event_by_binding ON app_events(binding_id,id);
CREATE INDEX app_binding_by_application ON device_bindings(application_id,id);
CREATE TABLE sensor_readings(
    result_id INTEGER PRIMARY KEY REFERENCES app_events(id),
    temperature_centi_c INTEGER NOT NULL CHECK(temperature_centi_c BETWEEN -32768 AND 32767),
    humidity_centi_pct INTEGER NOT NULL CHECK(humidity_centi_pct BETWEEN 0 AND 10000)
);
CREATE TABLE retained_fixtures(
    logical_frame_id INTEGER PRIMARY KEY REFERENCES logical_frames(id),
    payload BLOB NOT NULL CHECK(length(payload) BETWEEN 1 AND 255)
);
PRAGMA user_version=4;
