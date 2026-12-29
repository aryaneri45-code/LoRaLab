# Mulai memakai LoRaLab di Codex

Buka direktori ini di Codex atau terminal. Ini adalah akar proyek yang berisi `Cargo.toml` dan `AGENTS.md`. Untuk menjalankan server dan simulator, ikuti [petunjuk build](README.md).

1. Buka [galeri desain](design-system/preview.html) langsung di browser. Uji filter dan tema. Galeri berisi data simulasi dan tidak memerlukan server.
2. Untuk pengembangan, mulai sesi Codex di akar proyek dan ketik **Lanjutkan**. Tugas berikutnya dipilih dari [daftar progres](docs/PROGRESS.md).
3. Untuk meminta status tanpa mengedit, ketik **Tampilkan status dan hambatan**. Untuk membatasi ruang lingkup, ketik **Kerjakan sampai v0.2 saja**.

## Peta berkas proyek

| Lokasi | Isi |
|---|---|
| [src/](src/) | Server Rust, protokol UDP, API HTTP, dan skema SQLite |
| [ui/](ui/) | HTML, JavaScript, dan CSS dashboard operasional |
| [design-system/](design-system/) | Token, komponen, font, ikon, dan galeri desain |
| [docs/releases/](docs/releases/) dan [docs/evidence/](docs/evidence/) | PRD per rilis dan bukti pengujian per ID |
| [tests/](tests/) dan [tools/](tools/) | Pengujian aplikasi dan pemeriksa roadmap |
| [examples/](examples/) | Contoh konfigurasi layanan pengguna |

## Pemeriksaan lokal

Jalankan dari akar proyek dengan Python 3.8 atau lebih baru.

```bash
python3 tools/roadmap.py
python3 design-system/verify.py
```

Kedua perintah tidak menghubungi gateway. Instruksi proyek berlaku saat Codex mengerjakan tugas. Setelah sesi ditutup, gunakan kata yang sama untuk melanjutkan. Jika panduan tidak terbaca, pastikan folder yang dibuka benar, periksa apakah ada AGENTS.override.md dan mulai sesi baru.

[Instalasi sumber](README.md) · [PRD induk](prd.md) · [Sistem desain](DESIGN_SYSTEM.md) · [Progres](docs/PROGRESS.md) · [Catatan sesi](docs/HANDOFF.md)
