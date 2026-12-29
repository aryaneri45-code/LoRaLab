"""Uji beban loopback. Jalankan python3 -B tests/load.py /path/loralab [browser] [--mixed]."""

import argparse
import base64
import csv
import io
import json
import math
import os
import re
import socket
import sqlite3
import subprocess
import tempfile
import threading
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
from pathlib import Path

from application import get, running_server


API = "/api/v1"
EUI = bytes.fromhex("0000000000007002")
ROW_COUNT = 10_000
BATCH_SIZE = 50
DATAGRAMS_PER_SECOND = 20
ROW = dict(freq=922.8, datr="SF7BW125", lsnr=9.5, stat=1, size=1, data="AQ==")
ENV = {k: v for k, v in os.environ.items() if not k.startswith("LORALAB_") and k != "UDP_HOST"}


def signal_strength(seq):
    return -60 - seq % 40


def mixed_frames():
    fixtures = Path(__file__).with_name("fixtures") / "lorawan.json"
    frames = []
    for case in json.loads(fixtures.read_text()):
        raw = bytes.fromhex(case["hex"])
        if raw:
            frames.append((base64.b64encode(raw).decode(), len(raw), case["expected"]["parse_status"]))
    return frames


def radio_row(seq, frames):
    row = dict(ROW, rssi=signal_strength(seq))
    if frames:
        data, size, _ = frames[(seq - 1) % len(frames)]
        row.update(data=data, size=size, stat=-1 if seq % 5 == 0 else 1,
                   datr="SF12BW125" if seq % 3 == 0 else "SF7BW125")
    return row


def push(sock, token, first_seq, count, frames=()):
    header = b"\x02" + token.to_bytes(2, "big") + b"\x00"
    rows = [radio_row(seq, frames) for seq in range(first_seq, first_seq + count)]
    payload = json.dumps({"rxpk": rows}, separators=(",", ":")).encode()
    start = time.perf_counter()
    sock.send(header + EUI + payload)
    assert sock.recv(4) == header[:3] + b"\x01", f"ACK token {token} tidak cocok"
    return (time.perf_counter() - start) * 1000


def system(http):
    return get(http, API + "/system")


def wait_counts(http, accepted, drained=False):
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        stats = system(http)
        if stats["accepted"] == accepted and (not drained or stats["pending"] == 0):
            if drained:
                assert accepted == stats["saved"] + stats["lost"], stats
            return stats
        time.sleep(.02)
    raise AssertionError(f"Hitungan penerimaan belum sesuai: {stats}")


def export(http):
    view = get(http, API + "/receptions")
    url = f"http://127.0.0.1:{http}{API}/receptions.csv?snapshot_id={view['snapshot_id']}"
    start = time.perf_counter()
    with urllib.request.urlopen(url, timeout=10) as response:
        assert response.headers.get_content_type() == "text/csv"
        with io.TextIOWrapper(response, encoding="utf-8", newline="") as stream:
            rows = list(csv.DictReader(stream))
    ids = [int(row["id"]) for row in rows]
    assert len(ids) == view["total"] == len(set(ids))
    assert ids[:len(view["items"])] == [row["id"] for row in view["items"]]
    return len(ids), (time.perf_counter() - start) * 1000


def export_during_load(http, done):
    measurements = []
    while not done.is_set():
        measurements.append(export(http))
        done.wait(.15)
    return measurements


def open_ui(browser, profile, http):
    script = Path(__file__).with_name("load-browser.mjs")
    result = subprocess.run(
        ["node", str(script), browser, str(profile), f"http://127.0.0.1:{http}/"],
        capture_output=True, text=True, timeout=20,
    )
    assert result.returncode == 0, result.stderr
    return int(result.stdout), time.perf_counter()


def latency(values):
    values = sorted(values)
    return {f"p{p}": round(values[math.ceil(p / 100 * len(values)) - 1], 3)
            for p in (50, 95, 99, 100)}


def database_state(path):
    with closing(sqlite3.connect(path)) as con:
        assert con.execute("PRAGMA integrity_check").fetchall() == [("ok",)]
        assert con.execute("PRAGMA foreign_key_check").fetchall() == []
        sessions = con.execute("SELECT stop_reason, ended_at FROM sessions").fetchall()
        assert all(reason == "shutdown" and end is not None for reason, end in sessions)
        rows = con.execute(
            "SELECT seq,eui,source,freq_hz,datr,sf,bw_khz,rssi_dbm,snr_db,crc,size_bytes "
            "FROM receptions JOIN gateways USING(gateway_id) ORDER BY seq"
        ).fetchall()
    return len(sessions), rows


def normal_load(root, config, browser, frames=()):
    datagrams = ROW_COUNT // BATCH_SIZE
    ack_ms = []
    done = threading.Event()
    args = ("--config", str(config), "--queue-capacity", "1024")
    path = root/"loralab.sqlite3"
    with running_server(root, *args, env=ENV) as (proc, udp, http):
        original_session = get(http, "/api")["session_id"]
        with ThreadPoolExecutor(max_workers=2) as workers, socket.socket(type=socket.SOCK_DGRAM) as sock:
            sock.settimeout(3)
            sock.connect(("127.0.0.1", int(udp)))
            start = time.perf_counter()
            exports = workers.submit(export_during_load, http, done)
            try:
                for i in range(datagrams):
                    time.sleep(max(0, start + i / DATAGRAMS_PER_SECOND - time.perf_counter()))
                    ack_ms.append(push(sock, i, i * BATCH_SIZE + 1, BATCH_SIZE, frames))
                    if i == 19:
                        ui = workers.submit(open_ui, browser, root/"brave", http)
                elapsed = time.perf_counter() - start
            finally:
                done.set()
            displayed, ui_at = ui.result()
            measurements = exports.result()
            assert ui_at < start + elapsed and displayed < ROW_COUNT, "UI selesai setelah pengiriman"
            assert any(0 < n < ROW_COUNT for n, _ in measurements)
        stats = wait_counts(http, ROW_COUNT, drained=True)
        assert stats["ack"] == datagrams and stats["saved"] == ROW_COUNT, stats
        assert all(stats[k] == 0 for k in ("lost", "failed", "queue_dropped", "rejected", "rxpk_rejected")), stats
        full_csv, full_csv_ms = export(http)
        assert full_csv == ROW_COUNT
        status = Path(f"/proc/{proc.pid}/status").read_text()
        peak = int(re.search(r"^VmHWM:\s+(\d+) kB$", status, re.MULTILINE)[1])
    expected = []
    for seq in range(1, ROW_COUNT + 1):
        row = radio_row(seq, frames)
        sf = int(row["datr"].split("BW")[0][2:])
        expected.append((seq, EUI.hex(), "external", 922800000, row["datr"],
                         sf, 125, row["rssi"], 9.5, row["stat"], row["size"]))
    parse_counts = {}
    if frames:
        with closing(sqlite3.connect(path)) as c:
            parsed = c.execute(
                "SELECT parse_status,mic_status FROM receptions JOIN frame_metadata ON reception_id=id ORDER BY seq"
            ).fetchall()
        assert parsed == [(frames[i % len(frames)][2], "not_checked") for i in range(ROW_COUNT)]
        for status, _ in parsed:
            parse_counts[status] = parse_counts.get(status, 0) + 1
    assert database_state(path) == (1, expected)
    with running_server(root, *args, env=ENV) as (_, _, http):
        current = get(http, "/api")
        assert current["session_id"] != original_session and current["total"] == 0
        assert system(http)["accepted"] == 0
        assert get(http, API + "/receptions")["total"] == ROW_COUNT
        assert get(http, API + "/analytics")["total"] == ROW_COUNT
        assert export(http)[0] == ROW_COUNT
        for status, count in parse_counts.items():
            query = "?parse_status=" + status
            assert get(http, API + "/receptions" + query)["total"] == count
            assert get(http, API + "/analytics" + query)["total"] == count
    assert database_state(path) == (2, expected)
    return dict(
        parse_counts=parse_counts,
        target_receptions_per_second=DATAGRAMS_PER_SECOND * BATCH_SIZE,
        duration_s=round(elapsed, 3), receptions_per_second=round(ROW_COUNT / elapsed, 1),
        stats={k: stats[k] for k in ("ack", "accepted", "saved", "pending", "lost",
                                     "queue_dropped", "failed", "rejected", "rxpk_rejected")},
        ack_rtt_ms=latency(ack_ms), peak_rss_mib=round(peak / 1024, 2),
        concurrent_csv_count=len(measurements), concurrent_csv_ms=latency([ms for _, ms in measurements]),
        concurrent_csv_max_rows=max(n for n, _ in measurements), full_csv_ms=round(full_csv_ms, 3),
        browser_displayed=displayed, browser_seen_at_s=round(ui_at - start, 3),
        restart_rows=ROW_COUNT, integrity_check="ok",
    )


def overload(root, config):
    sent, batch = 100, 5
    path = root/"loralab.sqlite3"
    with running_server(root, "--config", str(config), "--queue-capacity", "1", env=ENV) as (proc, udp, http):
        with closing(sqlite3.connect(path, isolation_level=None)) as lock, socket.socket(type=socket.SOCK_DGRAM) as sock:
            sock.settimeout(2)
            sock.connect(("127.0.0.1", int(udp)))
            lock.execute("BEGIN IMMEDIATE")
            try:
                for i in range(sent):
                    push(sock, i, i * batch + 1, batch)
                full = wait_counts(http, sent * batch)
                assert full["ack"] == sent and full["accepted"] == sent * batch, full
                assert full["pending"] > 0 and full["queue_dropped"] > 0 and full["saved"] == 0, full
                assert full["lost_contacts"] * batch == full["queue_dropped"], full
            finally:
                lock.rollback()
            settled = wait_counts(http, sent * batch, drained=True)
            assert settled["failed"] == 0 and settled["saved"] == full["pending"], settled
            assert settled["queue_dropped"] == full["queue_dropped"], settled
            lock.execute("BEGIN IMMEDIATE")
            try:
                push(sock, sent, sent * batch + 1, batch)
                closing_stats = wait_counts(http, (sent + 1) * batch)
                assert closing_stats["pending"] == batch and closing_stats["lost"] == settled["lost"], closing_stats
                proc.terminate()
            finally:
                lock.rollback()
    sessions, rows = database_state(path)
    assert sessions == 1 and len(rows) == settled["saved"] + batch
    assert [row[0] for row in rows[-batch:]] == list(range(sent * batch + 1, (sent + 1) * batch + 1))
    return dict(
        ack=settled["ack"], accepted=settled["accepted"], saved=settled["saved"], pending=settled["pending"],
        queue_dropped=settled["queue_dropped"], lost_contacts=settled["lost_contacts"], failed=settled["failed"],
        pending_on_sigterm=closing_stats["pending"], saved_after_sigterm=len(rows), integrity_check="ok",
    )


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Jalankan Python dengan pemeriksaan assert aktif")
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("browser", nargs="?", default="brave-browser")
    cli.add_argument("--mixed", action="store_true", help="Putar fixture LoRaWAN dan variasikan radio")
    args = cli.parse_args()
    frames = mixed_frames() if args.mixed else ()
    with tempfile.TemporaryDirectory(prefix="loralab-load-") as scratch:
        root = Path(scratch)
        config = root/"config.toml"
        config.touch()
        results = dict(normal=normal_load(root/"normal", config, args.browser, frames), overload=overload(root/"penuh", config))
    print(json.dumps(results, indent=2))
