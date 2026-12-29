# LoRaLab Rust

Buka [MULAI.md](MULAI.md) untuk bekerja bersama Codex. [PRD induk](prd.md) memisahkan target pengembangan dari kemampuan saat ini.

## Menjalankan LoRaLab

Salinan ini menyertakan kode sumber tanpa binary prabangun. Jalankan dari folder proyek di Ubuntu dengan Rust dan Cargo terpasang. Unduhan pertama mungkin memerlukan internet.

```bash
export CARGO_TARGET_DIR="$HOME/.cache/loralab-target"
cargo test --locked -j 1
cargo build --release --locked -j 1
"$CARGO_TARGET_DIR/release/loralab" server
```

Buka [dashboard lokal](http://127.0.0.1:3000) dan jalankan di terminal kedua.

```bash
"$HOME/.cache/loralab-target/release/loralab" simulasi
```

Tekan Ctrl+C untuk menguras antrean SQLite dan menghentikan proses. Nama gateway dan riwayat tetap tersedia setelah restart. Penghitung paket langsung dimulai lagi untuk sesi baru.

## Pengujian kontrak v0.2 (V02-01)

Server dan simulator menerima `--http-port` serta `--udp-port`. Berikan pasangan port loopback yang sama kepada keduanya. Opsi port 0 pada server meminta port bebas dari OS. Gunakan kedua port yang dicetak saat startup untuk menjalankan simulator. `UDP_HOST` tetap mengatur alamat dengar UDP. Simulator memerlukan alamat loopback.

`--data-dir` menerima path, termasuk path berspasi. `GET /api` melaporkan `session_id`, `http_port` dan `udp_port`. Simulator mencocokkan token ACK dan perubahan penghitung untuk alamat serta port sumber UDP sendiri dalam sesi yang sama. Monitor menyimpan ringkasan 128 pengirim loopback terakhir untuk verifikasi ini.

`cargo test --locked -j 1 --test legacy` memerlukan akses soket TCP dan UDP di loopback dan memilih port uji secara dinamis. Uji logika pembaruan dashboard tersedia melalui `node --test tests/dashboard.cjs`.

## Konfigurasi dan unit pengguna

Urutan prioritasnya CLI, variabel lingkungan, TOML, lalu nilai bawaan. `--config` atau `LORALAB_CONFIG` memilih berkas TOML. Lokasi bawaan adalah `${XDG_CONFIG_HOME:-$HOME/.config}/loralab/config.toml`. Direktori data bawaan adalah `${XDG_DATA_HOME:-$HOME/.local/share}/loralab`.

| Kunci TOML | Variabel lingkungan | Nilai bawaan |
|---|---|---|
| `udp_host` | `UDP_HOST` | `127.0.0.1` |
| `udp_port` | `LORALAB_UDP_PORT` | `1701` |
| `http_host` | `LORALAB_HTTP_HOST` | `127.0.0.1` |
| `http_port` | `LORALAB_HTTP_PORT` | `3000` |
| `offline_seconds` | `LORALAB_OFFLINE_SECONDS` | `90` |
| `queue_capacity` | `LORALAB_QUEUE_CAPACITY` | `1024` datagram |
| `data_dir` | `LORALAB_DATA_DIR` | Direktori data bawaan |

Untuk opsi CLI, ganti garis bawah nama kunci dengan tanda hubung dan tambahkan `--` di depan. Kutip path yang mengandung spasi. HTTP menerima alamat IPv4 loopback. Halaman Pengaturan menampilkan nilai efektif dan lokasi berkas. Perubahan konfigurasi berlaku setelah restart.

[Contoh unit pengguna](examples/loralab.service) memakai binary di `$HOME/.local/bin/loralab`. Kedua perintah berikut hanya menyiapkan binary internal dan memeriksa unit.

```bash
install -Dm755 "$CARGO_TARGET_DIR/release/loralab" "$HOME/.local/bin/loralab"
systemd-analyze --user verify examples/loralab.service
```

## Cadangan dan pemulihan SQLite

Gunakan mekanisme backup SQLite agar perubahan yang sudah dikomit di WAL ikut tersalin. Contoh ini membuat cadangan pada direktori baru. Ganti jalur sumber dengan lokasi yang tampil di Pengaturan jika memakai direktori data khusus.

```bash
python3 - "${XDG_DATA_HOME:-$HOME/.local/share}/loralab/loralab.sqlite3" "$HOME/loralab-pemulihan" <<'PY'
from pathlib import Path
import sqlite3
import sys

source = Path(sys.argv[1]).resolve(strict=True)
destination = Path(sys.argv[2])
destination.mkdir()
with sqlite3.connect(source.as_uri() + "?mode=ro", uri=True) as db:
    with sqlite3.connect(destination / "loralab.sqlite3") as backup:
        db.backup(backup)
        if backup.execute("PRAGMA integrity_check").fetchall() != [("ok",)]:
            raise SystemExit("Cadangan gagal pemeriksaan integritas")
        if backup.execute("PRAGMA foreign_key_check").fetchone() is not None:
            raise SystemExit("Cadangan memiliki relasi yang tidak valid")
PY

"$CARGO_TARGET_DIR/release/loralab" server --udp-host 127.0.0.1 \
  --udp-port 0 --http-port 0 --data-dir "$HOME/loralab-pemulihan"
```

Buka alamat HTTP yang dicetak server pemulihan. Periksa nama gateway dan beberapa baris riwayat terhadap cadangan yang diharapkan. Gunakan binary yang mendukung versi skema cadangan. Kontrak HTTP dan arti metrik tersedia di [docs/DATA.md](docs/DATA.md).
