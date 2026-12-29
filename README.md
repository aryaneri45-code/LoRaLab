# LoRaLab

LoRaLab adalah alat pemantauan gateway LoRaWAN berbasis Rust untuk pengujian lokal di Ubuntu. Aplikasi menerima metadata paket radio melalui Semtech UDP, menyimpannya di SQLite, dan menampilkannya di dashboard web.

[Cara menjalankan](#cara-menjalankan) · [Progres pengembangan](LoRaLab-Codex-UI/docs/PROGRESS.md) · [Dokumentasi proyek](LoRaLab-Codex-UI/README.md)

## Fitur v0.2

- Pantau paket radio dan status gateway secara langsung. Gateway yang terdeteksi dapat didaftarkan, diberi nama, dan diarsipkan.
- Cari riwayat berdasarkan waktu, Gateway EUI, spreading factor (SF), status CRC, dan sumber. Gunakan filter yang sama untuk tabel, grafik, dan ekspor CSV.
- Tinjau RSSI, SNR, distribusi SF, serta kesehatan server dan antrean penyimpanan.
- Jalankan simulator untuk mencoba alur penerimaan, dashboard, dan penyimpanan dengan data sintetis.

## Cara menjalankan

Siapkan Rust, Cargo, dan compiler C di Ubuntu. Compiler C dipakai saat membangun SQLite yang disertakan.

### 1. Bangun dan jalankan server

```bash
git clone https://github.com/aryaneri45-code/LoRaLab.git
cd LoRaLab/LoRaLab-Codex-UI
export CARGO_TARGET_DIR="$HOME/.cache/loralab-target"
cargo build --release --locked -j 1
"$CARGO_TARGET_DIR/release/loralab" server
```

Jika repositori sudah tersedia, mulai dari folder `LoRaLab-Codex-UI`. Secara bawaan, server membuka dashboard di `http://127.0.0.1:3000` dan menerima Semtech UDP pada `127.0.0.1:1701`.

### 2. Kirim data simulasi

Biarkan server berjalan. Di terminal kedua, jalankan perintah berikut.

```bash
"$HOME/.cache/loralab-target/release/loralab" simulasi
```

Buka [dashboard lokal](http://127.0.0.1:3000) dan lihat dua penerimaan baru di **Paket langsung**. Tekan `Ctrl+C` di terminal server untuk menutup proses setelah antrean SQLite terkuras. Nama gateway dan riwayat tersedia kembali saat server dijalankan ulang.

Jika port bawaan sedang dipakai, jalankan server dengan `--udp-port 0 --http-port 0`. Gunakan port yang dicetak saat startup untuk membuka dashboard dan menjalankan simulator dengan opsi `--udp-port` serta `--http-port`. Pengaturan TOML, direktori data, dan prosedur cadangan dijelaskan di [panduan operasional](LoRaLab-Codex-UI/README.md).

## Status pengujian

Seluruh tujuh tugas CORE v0.2 lulus. Uji sintetis menyimpan 10.000 penerimaan dan membacanya kembali setelah restart. Pengamatan perangkat fisik Dragino LG308 masih menunggu trafik yang diotorisasi dan catatan pembanding dari gateway. [Bukti uji beban](LoRaLab-Codex-UI/docs/evidence/V02-07.md) · [Status uji LG308](LoRaLab-Codex-UI/docs/evidence/V02-08.md)

Untuk menjalankan tes Rust dan memeriksa roadmap, gunakan perintah berikut dari `LoRaLab-Codex-UI`.

```bash
export CARGO_TARGET_DIR="$HOME/.cache/loralab-target"
cargo test --locked -j 1
python3 tools/roadmap.py
```

## Peta repositori

| Lokasi | Isi |
|---|---|
| [LoRaLab-Codex-UI/src/](LoRaLab-Codex-UI/src/) | Server Rust, parser Semtech UDP, API HTTP, dan skema SQLite |
| [LoRaLab-Codex-UI/ui/](LoRaLab-Codex-UI/ui/) | HTML, CSS, dan JavaScript dashboard |
| [LoRaLab-Codex-UI/docs/](LoRaLab-Codex-UI/docs/) | Kontrak data, spesifikasi per rilis, progres, dan bukti pengujian |
| [LoRaLab-Codex-UI/tests/](LoRaLab-Codex-UI/tests/) | Uji integrasi, dashboard, dan beban |
| [arsip/](arsip/) | Salinan sumber awal dan paket ZIP |
| [referensi/](referensi/) | Paket dokumen awal dan referensi desain |

Kontrak endpoint dan arti metrik ada di [kontrak API dan data](LoRaLab-Codex-UI/docs/DATA.md). Untuk bekerja dengan Codex, ikuti [panduan proyek](LoRaLab-Codex-UI/MULAI.md).

## Pratinjau desain

Cuplikan galeri sistem desain dengan data simulasi. [Galeri HTML mandiri](referensi/desain/LoRaLab-Design-System.html)

![Pratinjau rancangan monitor radio LoRaLab dengan grafik RSSI dan distribusi SF](referensi/desain/LoRaLab-Monitor.png)
