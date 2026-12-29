"""Pemeriksa dokumen LoRaLab. Tidak mengubah status atau menjalankan server."""
from pathlib import Path
from collections import Counter
from dataclasses import dataclass
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
VERSIONS = ["v0." + str(i) for i in range(1, 10)] + ["v1.0"]
STATES = ("REF", "TODO", "DOING", "FAIL", "WAIT", "PASS")


@dataclass
class Task:
    key: str
    kind: str
    needs: tuple
    state: str
    title: str
    note: str

    @property
    def stage(self):
        return int(self.key[1:3])


def require(check, message):
    if not check:
        raise ValueError(message)


def read_tasks(root):
    docs = root / "docs"
    expected = []
    for i, version in enumerate(VERSIONS, 1):
        spec = (docs / "releases" / version / "prd.md").read_text(encoding="utf8")
        headings = re.findall(r"^### (V\d\d-\d\d) · (.+)$", spec, re.M)
        require(headings, "PRD tanpa ID " + version)
        require(all(k.startswith("V%02d-" % i) for k, _ in headings), version)
        expected.extend(headings)
    tasks = {}
    template = (docs / "evidence/TEMPLATE.md").read_text(encoding="utf8")
    progress = (docs / "PROGRESS.md").read_text(encoding="utf8")
    for line in progress.splitlines():
        if not line.startswith("| V"):
            continue
        parts = [part.strip() for part in line.strip("|").split("|")]
        require(len(parts) == 6, "Periksa jumlah kolom pada " + line)
        k, kind, dep, state, title, note = parts
        require(re.fullmatch(r"V\d\d-\d\d", k) and k not in tasks, "ID tidak valid atau ganda " + k)
        needs = () if dep == "-" else tuple(s.strip() for s in dep.split(","))
        task = Task(k, kind, needs, state, title, note)
        require(kind in ("REF","CORE","LAB") and state in STATES, "Jenis atau status salah " + k)
        require((kind == "REF") == (task.stage == 1) == (state == "REF"), "REF hanya v0.1 " + k)
        require(all(d in tasks for d in needs), "Prasyarat hilang atau salah urutan " + k)
        if state in ("PASS", "DOING"):
            require(all(tasks[d].state == "PASS" for d in needs), "Prasyarat belum lulus " + k)
        if state in ("WAIT","FAIL"):
            require(note and note != "-", "Isi alasan " + k)
        if state in ("PASS", "WAIT", "FAIL"):
            evidence = (docs / "evidence" / (k + ".md")).read_text(encoding="utf8")
            require(k in evidence and template.strip() not in evidence, "Bukti belum diisi " + k)
            for name in ("Konteks","Langkah","Hasil","Keputusan"):
                match = re.search(r"^## " + name + r"\s*$(.+?)(?=^## |\Z)", evidence, re.M | re.S)
                require(match and match.group(1).strip(), "Bagian bukti kosong " + k + " " + name)
                require(match.group(1).strip() not in template, "Isi bukti aktual " + k + " " + name)
                if name == "Keputusan":
                    require(state == match.group(1).strip().split()[0], "Status bukti tidak cocok " + k)
        tasks[k] = task
    require([(k,t.title) for k,t in tasks.items()] == expected, "ID, urutan atau judul PROGRESS berbeda dari PRD")
    require(sum(t.state == "DOING" for t in tasks.values()) <= 1, "Lebih dari satu DOING")
    labs = {t.key for t in tasks.values() if t.kind == "LAB" and t.stage <= 9}
    require(labs.issubset(tasks["V09-06"].needs), "Ada LAB yang terlewat pada keputusan v0.9")
    return tasks


def choose(tasks):
    # LAB WAIT dapat ditangguhkan sampai keputusan kandidat. Semua CORE tetap wajib.
    for stage in range(2, 11):
        pending = [t for t in tasks.values() if t.stage == stage and t.state != "PASS"
                   and not (t.kind == "LAB" and t.state == "WAIT" and stage < 9)]
        if not pending:
            continue
        for state in ("DOING","FAIL","TODO"):
            for t in pending:
                if t.state == state and all(tasks[k].state == "PASS" for k in t.needs):
                    return stage, t
        return stage, None
    require(all(t.state in ("PASS", "REF") for t in tasks.values()), "Masih ada syarat terbuka")
    return None, None


def main():
    tasks = read_tasks(ROOT)
    stage, selected = choose(tasks)
    counts = Counter(t.state for t in tasks.values())
    print("LoRaLab  •  " + "  ".join(f"{s} {counts[s]}" for s in STATES))
    for t in tasks.values():
        if t.state == "WAIT":
            print("Periksa kembali", t.key, "→", t.note)
    if stage is None:
        print("SIAP LOKAL menurut daftar. Verifikasi bukti. Tidak ada publikasi otomatis.")
        return 0
    version = VERSIONS[stage-1]
    print("Baca docs/releases/" + version + "/prd.md")
    if selected:
        print(version, "·", selected.key, "·", selected.state, "·", selected.title)
        return 0
    print(version, "· TERBLOKIR. Periksa WAIT dan dependensi, jangan melompati versi.")
    return 2


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError) as problem:
        print("Dokumen perlu diperiksa:", problem, file=sys.stderr)
        sys.exit(1)
