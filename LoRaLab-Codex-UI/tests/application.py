"""Tes penerimaan aplikasi lokal. Argumen pertama adalah binary terbaru."""
import base64
import csv
import io
import contextlib
import json
import os
import re
import signal
import socket
import sqlite3
import subprocess
import sys
import tempfile
import time
import unittest
import urllib.request
from pathlib import Path

BIN = str(Path(sys.argv.pop(1)).resolve())
ENV = dict(os.environ, UDP_HOST="127.0.0.1")

@contextlib.contextmanager
def running_server(directory, *args, env=ENV, stderr=None):
    data_args = ["--data-dir", str(directory)] if directory is not None else []
    proc = subprocess.Popen([BIN, "server", *data_args, "--udp-port", "0", "--http-port", "0", *args],
                            stdout=subprocess.PIPE, stderr=stderr, text=True, env=env)
    try:
        line = proc.stdout.readline()
        ports = re.search(r"UDP 127\.0\.0\.1:(\d+) HTTP 127\.0\.0\.1:(\d+)", line)
        assert ports, line
        yield proc, *ports.groups()
    finally:
        if proc.poll() is None:
            proc.send_signal(signal.SIGTERM)
        try:
            proc.wait(timeout=10)
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()
            proc.stdout.close()
        assert proc.returncode == 0, proc.returncode

@contextlib.contextmanager
def server(directory, *args, env=ENV):
    with running_server(directory, *args, env=env) as (_, udp, http):
        yield udp, http

def get(http, path):
    with urllib.request.urlopen(f"http://127.0.0.1:{http}{path}",timeout=10) as res:
        return json.load(res)

def make_legacy_db(path):
    schema = Path(__file__).resolve().parent.parent / "src/schema.sql"
    with contextlib.closing(sqlite3.connect(path)) as c, c:
        c.executescript(schema.read_text())
        c.executescript("""
            INSERT INTO schema_migrations VALUES(1,1);
            INSERT INTO gateways(gateway_id,eui) VALUES(1,'00000000000000ab');
            INSERT INTO sessions(id,started_at,version) VALUES('v02',1,'0.2.0');
            INSERT INTO receptions(id,session_id,seq,gateway_id,received_at_ms,source,crc,size_bytes)
            VALUES(42,'v02',1,1,1,'external',1,4);
        """)

class Application(unittest.TestCase):
    def test_application_binding_history(self):
        with tempfile.TemporaryDirectory(prefix="binding test ") as root:
            db = Path(root) / "loralab.sqlite3"
            with server(root):
                pass
            with sqlite3.connect(db) as conn:
                conn.executescript("""
                    INSERT INTO device_profiles VALUES('fixture','local-test','{}');
                    INSERT INTO devices(dev_eui,join_eui,dev_addr,profile_id,key_ref,archived)
                    VALUES('0000000000000001','0000000000000002','00000001','fixture','test-ref',0);
                """)
            with server(root) as (_, http):
                def write(method, path, payload, status):
                    req = urllib.request.Request(f"http://127.0.0.1:{http}/api/v1{path}",
                                                 data=json.dumps(payload).encode(), method=method,
                                                 headers={"Content-Type": "application/json"})
                    try:
                        result = urllib.request.urlopen(req, timeout=5)
                    except urllib.error.HTTPError as error:
                        result = error
                    with result:
                        self.assertEqual(result.code, status)
                        return json.load(result)

                a = write("POST", "/applications", {"name": "A"}, 201)["application_id"]
                b = write("POST", "/applications", {"name": "B"}, 201)["application_id"]
                path = "/devices/0000000000000001/bindings"
                first = write("POST", path, {"application_id": a}, 201)
                write("POST", path, {"application_id": b}, 409)
                second = write("PATCH", path, {"application_id": b}, 200)
                duplicate = write("PATCH", path, {"application_id": b}, 200)
                self.assertEqual(duplicate["binding_id"], second["binding_id"])
                rows = get(http, "/api/v1" + path)["items"]
                self.assertEqual([r["application_id"] for r in rows], [b, a])
                self.assertEqual(rows[1]["valid_to"], second["valid_from"])
                self.assertGreater(second["valid_from"], first["valid_from"])
                write("PATCH", f"/applications/{b}", {"archived": True}, 200)
                write("POST", path, {"application_id": b}, 409)
                write("PATCH", f"/applications/{a}", {"name": "A baru"}, 200)
            with server(root) as (_, http):
                rows = get(http, "/api/v1" + path)["items"]
                self.assertEqual([r["application_id"] for r in rows], [b, a])
                self.assertIsNotNone(rows[0]["valid_to"])

    def test_v4_migration_rollback_and_restart(self):
        with tempfile.TemporaryDirectory(prefix="schema v4 test ") as root:
            source = Path(root) / "source-v3.sqlite3"
            target = Path(root) / "loralab.sqlite3"
            config = Path(root) / "fixture.toml"
            config.touch()
            make_legacy_db(source)
            src = Path(__file__).resolve().parent.parent / "src"
            with contextlib.closing(sqlite3.connect(source)) as db, contextlib.closing(sqlite3.connect(target)) as copy:
                db.executescript((src / "schema_v2.sql").read_text() + (src / "schema_v3.sql").read_text())
                db.executescript("""
                    INSERT INTO schema_migrations VALUES(2,2),(3,3);
                    INSERT INTO device_profiles VALUES('fixture','local-test','{}');
                    INSERT INTO devices(dev_eui,join_eui,dev_addr,profile_id,key_ref,archived,last_dev_nonce)
                    VALUES('0000000000000001','0000000000000002','00000001','fixture','test-ref',0,7);
                    INSERT INTO network_sessions(id,dev_eui,dev_nonce,state,created_at,fcnt_up)
                    VALUES(1,'0000000000000001',7,'active',1,4);
                    INSERT INTO logical_frames VALUES(1,1,4,42,1,zeroblob(32),0,1,1);
                    INSERT INTO uplink_decisions VALUES(42,1,'accepted');
                """)
                db.backup(copy)
                copy.executescript("""
                    CREATE TRIGGER fail_v4 BEFORE INSERT ON schema_migrations WHEN new.version=4
                    BEGIN SELECT RAISE(ABORT,'fixture migration v4'); END;
                """)
            failed = subprocess.run([BIN, "server", "--mode", "monitor", "--data-dir", root,
                                     "--config", str(config), "--udp-port", "0", "--http-port", "0"],
                                    capture_output=True, env=ENV, text=True, timeout=10)
            self.assertNotEqual(failed.returncode, 0)
            self.assertIn("fixture migration v4", failed.stderr)
            with contextlib.closing(sqlite3.connect(target)) as copy:
                self.assertEqual(copy.execute("PRAGMA user_version").fetchone(), (3,))
                self.assertEqual(copy.execute("SELECT name FROM sqlite_master WHERE name='app_events'").fetchone(), None)
                self.assertEqual(copy.execute("SELECT fcnt_up FROM network_sessions").fetchone(), (4,))
                copy.execute("DROP TRIGGER fail_v4")
            for _ in range(2):
                with server(root, "--config", str(config), "--mode", "monitor") as (_, http):
                    self.assertEqual(get(http, "/api/v1/events")["total"], 0)
                    self.assertEqual(get(http, "/api/v1/receptions/42")["id"], 42)
                with contextlib.closing(sqlite3.connect(target)) as copy:
                    self.assertEqual(copy.execute("PRAGMA user_version").fetchone(), (4,))
                    self.assertEqual(copy.execute("SELECT fcnt_up FROM network_sessions").fetchone(), (4,))
                    self.assertEqual(copy.execute("PRAGMA foreign_key_check").fetchall(), [])
                    self.assertEqual(copy.execute("PRAGMA integrity_check").fetchone(), ("ok",))
            with contextlib.closing(sqlite3.connect(source)) as db:
                self.assertEqual(db.execute("PRAGMA user_version").fetchone(), (3,))

    def test_configuration(self):
        with tempfile.TemporaryDirectory(prefix="config test ") as root:
            config = Path(root)/"loralab"/"config.toml"
            config.parent.mkdir()
            env = {k: v for k, v in os.environ.items() if not k.startswith("LORALAB_") and k != "UDP_HOST"}
            env.update(XDG_CONFIG_HOME=root, XDG_DATA_HOME=root)
            with server(None, env=env) as (udp, http):
                settings = get(http, "/api/v1/settings")
                self.assertEqual(settings["offline_seconds"], 90)
                self.assertEqual(settings["queue_capacity"], 1024)
                self.assertEqual(settings["database"], str(config.with_name("loralab.sqlite3")))
                self.assertEqual(settings["http"], f"127.0.0.1:{http}")
                self.assertEqual(settings["udp"], f"127.0.0.1:{udp}")
            config.write_text('offline_seconds=31\nqueue_capacity=72\nudp_port=1\nhttp_port=1\n')
            override = dict(env, LORALAB_OFFLINE_SECONDS="32")
            for run_env, args, expected in (
                (env, (), 31),
                (override, (), 32),
                (override, ("--offline-seconds", "33"), 33),
            ):
                with server(root, "--config", str(config), *args, env=run_env) as (udp, http):
                    settings = get(http, "/api/v1/settings")
                    self.assertEqual(settings["offline_seconds"], expected)
                    self.assertEqual(settings["queue_capacity"], 72)
                    self.assertEqual(settings["config_file"], str(config))
                    self.assertEqual(settings["database"], str(Path(root)/"loralab.sqlite3"))
                    self.assertNotIn(1, (int(udp), int(http)))
            for bad, message in (
                ('http_host="0.0.0.0"', "loopback"),
                ('udp_port=1\nudp_port=2', "kunci berulang"),
                ('unknown=5', "tidak dikenal"),
                ('queue_capacity=0', "queue_capacity"),
            ):
                config.write_text(bad)
                p = subprocess.run([BIN, "server", "--udp-port", "0", "--http-port", "0"],
                                   env=env, capture_output=True, text=True, timeout=2)
                self.assertNotEqual(p.returncode, 0)
                self.assertIn(message, p.stderr)

    def test_system_health(self):
        get_system = lambda port: get(port, "/api/v1/system")
        with tempfile.TemporaryDirectory() as root, server(root) as (udp, http):
            with socket.socket(type=socket.SOCK_DGRAM) as sock:
                sock.settimeout(3)
                sock.connect(("127.0.0.1", int(udp)))
                sock.send(b"invalid")
                packet = bytes([2, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 1])
                sock.send(packet + b'{"rxpk":[{"data":"AQ==","size":1},{"data":"AQ==","size":2}]}')
                self.assertEqual(sock.recv(4), bytes([2, 1, 2, 1]))
            for _ in range(100):
                health = get_system(http)
                if health["saved"] == 1 and health["cpu_percent"] is not None:
                    break
                time.sleep(.02)
            self.assertGreaterEqual(health["uptime_s"], 1)
            self.assertGreaterEqual(health["cpu_interval_s"], 1)
            self.assertGreaterEqual(health["cpu_percent"], 0)
            self.assertGreater(health["rss_mib"], 0)
            self.assertGreater(health["db_bytes"], 0)
            self.assertIn("100%", health["metric_note"])
            counts = {key: health[key] for key in (
                "ack", "accepted", "saved", "pending", "lost", "failed", "rejected", "rxpk_rejected"
            )}
            self.assertEqual(counts, dict(ack=1, accepted=1, saved=1, pending=0, lost=0, failed=0,
                                          rejected=1, rxpk_rejected=1))

    def test_history(self):
        with tempfile.TemporaryDirectory() as root, server(root) as (udp,http):
            eui="00000000000000aa"
            name='=alat, "uji"'
            url=f"http://127.0.0.1:{http}"
            req=urllib.request.Request(url+"/api/v1/gateways",json.dumps({"eui":eui,"name":name}).encode(),{"Content-Type":"application/json"})
            urllib.request.urlopen(req).close()
            def send(count):
                payload={"rxpk":[{"datr":"SF7BW125","data":"AQ==","size":1,"stat":1,"rssi":-87,"lsnr":9.5}]*count}
                with socket.socket(type=socket.SOCK_DGRAM) as sock:
                    sock.settimeout(3)
                    sock.sendto(bytes([2,1,2,0])+bytes.fromhex(eui)+json.dumps(payload).encode(),("127.0.0.1",int(udp)))
                    self.assertEqual(sock.recv(4),bytes([2,1,2,1]))
            send(125)
            base="/api/v1/receptions"
            query="?sf=7&crc=1&source=external&eui="+eui
            for _ in range(100):
                page=get(http,base+query)
                if page["total"]==125: break
                time.sleep(.01)
            self.assertEqual(page["total"],125)
            query+="&snapshot_id="+str(page["snapshot_id"])
            send(1)
            ids=[r["id"] for r in page["items"]]
            for n in [2,3]:
                ids.extend(r["id"] for r in get(http,base+query+"&page="+str(n))["items"])
            with urllib.request.urlopen(url+base+".csv"+query) as res:
                csvrows=list(csv.DictReader(io.StringIO(res.read().decode())))
            self.assertEqual(ids,[int(r["id"]) for r in csvrows])
            self.assertEqual(len(set(ids)),125)
            self.assertEqual(csvrows[0]["gateway_name"],"'"+name)
            self.assertEqual(float(csvrows[0]["rssi_dbm"]),-87)
            self.assertEqual(get(http,"/api/v1/analytics"+query)["total"],125)
            with urllib.request.urlopen(url+base+".csv?sf=12") as res:
                self.assertEqual(len(res.read().decode().splitlines()),1)
            for invalid in ("?sf=99","?from=20&to=10","?limit=201","?crc=oops"):
                with self.assertRaises(urllib.error.HTTPError) as bad: get(http,base+invalid)
                self.assertEqual(bad.exception.code,400)

    def test_gateway(self):
        with tempfile.TemporaryDirectory() as root, server(root) as (udp,http):
            url=f"http://127.0.0.1:{http}/api/v1/gateways"
            def write(method,payload,suffix=""):
                req=urllib.request.Request(url+suffix,json.dumps(payload).encode(),{"Content-Type":"application/json"},method=method)
                with urllib.request.urlopen(req) as res: return json.load(res)
            eui="00000000000000AB"
            gateway=write("POST",{"eui":eui,"name":"<b>uji</b>"})
            self.assertEqual(gateway["status"],"unseen")
            with self.assertRaises(urllib.error.HTTPError) as dup: write("POST",{"eui":eui,"name":"dup"})
            self.assertEqual(dup.exception.code,409)
            with self.assertRaises(urllib.error.HTTPError) as bad: write("POST",{"eui":"??","name":"uji"})
            self.assertEqual(bad.exception.code,400)
            with socket.socket(type=socket.SOCK_DGRAM) as sock:
                sock.settimeout(2)
                sock.sendto(bytes([2,1,2,2])+bytes.fromhex(eui),("127.0.0.1",int(udp)))
                self.assertEqual(sock.recv(4),bytes([2,1,2,4]))
            for _ in range(100):
                g=get(http,"/api/v1/gateways")["items"][0]
                if g["status"]=="online": break
                time.sleep(.01)
            self.assertEqual(g["eui"],eui.lower())
            self.assertEqual(g["status"],"online")
            self.assertIsNone(g["last_radio_at"])
            self.assertEqual(write("PATCH",{"archived":True},"/"+eui)["registration"],"archived")
            subprocess.run([BIN,"simulasi","--udp-port",udp,"--http-port",http],check=True,env=ENV)
            for _ in range(100):
                items=get(http,"/api/v1/gateways")["items"]
                if len(items)==2: break
                time.sleep(.01)
            before=next(i for i in items if i["registration"]=="detected")
            after=write("POST",{"eui":before["eui"],"name":"sim"})
            self.assertEqual(before["gateway_id"],after["gateway_id"])

    def test_invalid_database(self):
        with tempfile.TemporaryDirectory() as root:
            db=Path(root)/"loralab.sqlite3"
            with sqlite3.connect(db) as c:
                c.executescript("CREATE TABLE sentinel(v); INSERT INTO sentinel VALUES(42); PRAGMA user_version=99;")
            for directory in (root,db):
                proc=subprocess.run([BIN,"server","--data-dir",str(directory),"--http-port","0","--udp-port","0"],capture_output=True,timeout=4)
                self.assertNotEqual(proc.returncode,0)
                self.assertTrue(proc.stderr)
            with sqlite3.connect(db) as c:
                self.assertEqual(c.execute("SELECT v FROM sentinel").fetchone(),(42,))
                self.assertEqual(c.execute("PRAGMA user_version").fetchone(),(99,))

    def test_frame_migration(self):
        fixtures = Path(__file__).with_name("fixtures")
        cases = [case for case in json.loads((fixtures / "lorawan.json").read_text()) if case["hex"]]
        payloads = [bytes.fromhex(case["hex"]) for case in cases]
        transport_rows = [
            dict(data=base64.b64encode(raw).decode(), size=len(raw), stat=-1 if i == 0 else 1)
            for i, raw in enumerate(payloads)
        ]
        header = bytes.fromhex("0205010000000000000000ab")

        with tempfile.TemporaryDirectory() as root:
            original = Path(root) / "v02.sqlite3"
            upgrade = Path(root) / "upgrade"
            upgrade.mkdir()
            db = upgrade / "loralab.sqlite3"
            make_legacy_db(original)
            with contextlib.closing(sqlite3.connect(original)) as c:
                with contextlib.closing(sqlite3.connect(db)) as backup:
                    c.backup(backup)

            with sqlite3.connect(db) as c:
                c.executescript("""
                    CREATE TRIGGER fail_migration BEFORE INSERT ON schema_migrations
                    WHEN new.version=2 BEGIN SELECT raise(ABORT,'uji pemulihan migrasi'); END;
                """)
            failure = subprocess.run(
                [BIN, "server", "--data-dir", str(upgrade), "--http-port", "0", "--udp-port", "0"],
                capture_output=True, text=True, timeout=4, env=ENV,
            )
            self.assertNotEqual(failure.returncode, 0)
            self.assertIn("uji pemulihan migrasi", failure.stderr)
            with sqlite3.connect(db) as c:
                self.assertEqual(c.execute("PRAGMA user_version").fetchone(), (1,))
                self.assertIsNone(c.execute("SELECT name FROM sqlite_master WHERE name='frame_metadata'").fetchone())
                self.assertEqual(c.execute("SELECT id FROM receptions").fetchall(), [(42,)])
                c.execute("DROP TRIGGER fail_migration")

            with tempfile.TemporaryFile(mode="w+") as log:
                with running_server(upgrade, stderr=log) as (_, udp, http):
                    self.assertEqual(get(http, "/api/v1/receptions")["total"], 1)
                    with socket.socket(type=socket.SOCK_DGRAM) as sock:
                        sock.settimeout(3)
                        sock.connect(("127.0.0.1", int(udp)))
                        sock.send(header + json.dumps({"rxpk": [
                            *transport_rows, dict(data="", size=0), dict(data="!", size=1),
                        ]}).encode())
                        self.assertEqual(sock.recv(4), header[:3] + b"\x01")
                    for _ in range(100):
                        metrics = get(http, "/api/v1/system")
                        if metrics["saved"] == len(cases):
                            break
                        time.sleep(.02)
                    self.assertEqual(metrics["saved"], len(cases))
                    self.assertEqual(metrics["rxpk_rejected"], 2)
                    live = get(http, "/api")
                    self.assertEqual(live["total"], len(cases))
                    for row, case in zip(reversed(live["rows"]), cases):
                        self.assertEqual(row["frame"]["parse_status"], case["expected"]["parse_status"])
                log.seek(0)
                stderr = log.read()
                self.assertEqual(stderr, "")

            with server(upgrade) as (_, http):
                self.assertEqual(get(http, "/api/v1/receptions")["total"], len(cases) + 1)
            with sqlite3.connect(db) as c:
                c.row_factory = sqlite3.Row
                rows = c.execute("SELECT * FROM frame_metadata ORDER BY reception_id").fetchall()
                self.assertEqual(len(rows), len(cases) + 1)
                self.assertEqual(rows[0]["reception_id"], 42)
                self.assertEqual(rows[0]["parse_status"], "unavailable")
                self.assertIsNone(rows[0]["parser_version"])
                self.assertEqual(rows[0]["mic_status"], "unavailable")
                for row, case in zip(rows[1:], cases):
                    self.assertEqual(row["parser_version"], "ts001-1.0.4/1")
                    self.assertEqual(row["mic_status"], "not_checked")
                    for key in row.keys()[4:]:
                        self.assertEqual(row[key], case["expected"].get(key), (case["name"], key))
                self.assertEqual(c.execute("SELECT count(*) FROM schema_migrations").fetchone()[0], 4)
                self.assertEqual(c.execute("PRAGMA user_version").fetchone()[0], 4)
                self.assertEqual(c.execute("PRAGMA integrity_check").fetchone()[0], "ok")
                self.assertEqual(c.execute("PRAGMA foreign_key_check").fetchall(), [])
                self.assertEqual(c.execute("SELECT crc FROM receptions WHERE id=43").fetchone()[0], -1)

            for raw, row in zip(payloads, transport_rows):
                for persisted in (db.read_bytes(), stderr.encode()):
                    self.assertNotIn(raw, persisted)
                    self.assertNotIn(row["data"].encode(), persisted)
            with sqlite3.connect(original) as c:
                self.assertEqual(c.execute("PRAGMA user_version").fetchone(), (1,))
                self.assertEqual(c.execute("SELECT id FROM receptions").fetchall(), [(42,)])

    def test_frame_details_and_filters(self):
        fixtures = Path(__file__).with_name("fixtures")
        cases = {case["name"]: case for case in json.loads((fixtures / "lorawan.json").read_text())}
        with tempfile.TemporaryDirectory() as root:
            make_legacy_db(Path(root) / "loralab.sqlite3")
            with server(root) as (udp, http):
                data = []
                for name, crc in (("join", -1), ("truncated_fopts", 1), ("join", 1)):
                    raw = bytes.fromhex(cases[name]["hex"])
                    data.append(dict(data=base64.b64encode(raw).decode(), size=len(raw), stat=crc, datr="SF7BW125"))
                head = bytes.fromhex("0205010000000000000000ab")
                with socket.socket(type=socket.SOCK_DGRAM) as sock:
                    sock.settimeout(3)
                    sock.connect(("127.0.0.1", int(udp)))
                    sock.send(head + json.dumps({"rxpk": data}).encode())
                    self.assertEqual(sock.recv(4), head[:3] + b"\x01")
                base = "/api/v1/receptions"
                for _ in range(100):
                    if get(http, base)["total"] == 4:
                        break
                    time.sleep(.02)
                query = "?mtype=JoinRequest&parse_status=ok"
                page = get(http, base + query)
                self.assertEqual(page["total"], 2)
                query += f"&snapshot_id={page['snapshot_id']}"
                ids = [r["id"] for r in page["items"]]
                self.assertEqual(ids, [45, 43])
                self.assertEqual(get(http, "/api/v1/analytics" + query)["total"], len(ids))
                for reception_id, crc in zip(ids, (1, -1)):
                    detail = get(http, f"{base}/{reception_id}")
                    self.assertEqual(detail["crc"], crc)
                    self.assertEqual(detail["frame"]["mic_status"], "not_checked")
                    self.assertEqual(detail["frame"]["dev_nonce"], 4660)
                for suffix in ("", "&include_frame=1"):
                    with urllib.request.urlopen(f"http://127.0.0.1:{http}{base}.csv{query}{suffix}") as res:
                        csvrows = list(csv.DictReader(io.StringIO(res.read().decode())))
                    self.assertEqual(ids, [int(r["id"]) for r in csvrows])
                    self.assertEqual(csvrows[0]["schema_version"], "2" if suffix else "1")
                    if suffix:
                        self.assertTrue(all(row["mtype"] == "JoinRequest" and row["mic_status"] == "not_checked" for row in csvrows))
                    else:
                        self.assertNotIn("mtype", csvrows[0])
                old = get(http, base + "/42")
                self.assertEqual(old["frame"]["reason"], "payload_unavailable")
                self.assertIsNone(old["frame"]["fcnt16"])
                self.assertEqual(get(http, base + "?parse_status=unavailable")["total"], 1)
                bad = get(http, base + "/44")
                self.assertEqual(bad["crc"], 1)
                self.assertEqual(bad["frame"]["reason"], "truncated_fopts")
                self.assertIsNone(bad["frame"]["fport"])
                for path, expected in (
                    (base + "/99999", 404), (base + "/oops", 404),
                    (base + "?mtype=invalid", 400), (base + "?parse_status=invalid", 400),
                    (base + "?include_frame=1", 400), (base + ".csv?include_frame=oops", 400),
                ):
                    with self.assertRaises(urllib.error.HTTPError) as error:
                        get(http, path)
                    self.assertEqual(error.exception.code, expected)

    @unittest.skipUnless(os.environ.get("LORALAB_TEST_BROWSER"), "LORALAB_TEST_BROWSER belum disetel")
    def test_frame_browser(self):
        with tempfile.TemporaryDirectory() as root:
            make_legacy_db(Path(root) / "loralab.sqlite3")
            with server(root) as (_, http):
                subprocess.run([
                    "node", str(Path(__file__).with_name("load-browser.mjs")),
                    os.environ["LORALAB_TEST_BROWSER"], str(Path(root) / "brave"),
                    f"http://127.0.0.1:{http}/", "frames",
                ], check=True, timeout=30)

    def test_restart(self):
        with tempfile.TemporaryDirectory(prefix="LoRaLab uji ") as root:
            with server(root) as (udp,http):
                for _ in range(2):
                    subprocess.run([BIN,"simulasi","--udp-port",udp,"--http-port",http],check=True,env=ENV)
                self.assertEqual(get(http,"/api")["total"],4)
            db = Path(root)/"loralab.sqlite3"
            with sqlite3.connect(db) as con:
                self.assertEqual(con.execute("SELECT COUNT(*) FROM receptions").fetchone(),(4,))
                self.assertEqual(con.execute("SELECT DISTINCT source FROM receptions").fetchall(),[("simulator",)])
                self.assertEqual(con.execute(
                    "SELECT parse_status,reason,mic_status,count(*) FROM frame_metadata GROUP BY 1,2,3"
                ).fetchall(), [("malformed", "truncated_frame", "not_checked", 4)])
                self.assertEqual(con.execute("SELECT stop_reason FROM sessions").fetchone(),("shutdown",))
                copy = Path(root)/"salinan"
                copy.mkdir()
                with sqlite3.connect(copy/db.name) as backup:
                    con.backup(backup)
            with server(copy) as (_,http):
                self.assertEqual(get(http,"/api")["total"],0)
            with sqlite3.connect(copy/db.name) as con:
                self.assertEqual(con.execute("SELECT COUNT(*) FROM receptions").fetchone(),(4,))
                self.assertEqual(con.execute("SELECT COUNT(*) FROM sessions").fetchone(),(2,))
                self.assertEqual(con.execute("SELECT count(*) FROM schema_migrations").fetchone(),(4,))
                self.assertEqual(con.execute("pragma integrity_check").fetchone(),("ok",))

if __name__ == "__main__":
    unittest.main()
