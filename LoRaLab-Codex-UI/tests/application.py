"""Tes penerimaan aplikasi lokal. Argumen pertama adalah binary terbaru."""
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
def running_server(directory, *args, env=ENV):
    data_args = ["--data-dir", str(directory)] if directory is not None else []
    proc = subprocess.Popen([BIN, "server", *data_args, "--udp-port", "0", "--http-port", "0", *args],
                            stdout=subprocess.PIPE, text=True, env=env)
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

class Application(unittest.TestCase):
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
                self.assertEqual(con.execute("SELECT count(*) FROM schema_migrations").fetchone(),(1,))
                self.assertEqual(con.execute("pragma integrity_check").fetchone(),("ok",))

if __name__ == "__main__":
    unittest.main()
