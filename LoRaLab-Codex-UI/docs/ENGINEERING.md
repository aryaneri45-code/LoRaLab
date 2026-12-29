# Panduan rekayasa

## Kondisi lapangan

| Komponen | Acuan yang dilaporkan |
|---|---|
| Laptop | Acer Aspire A314-33, Intel Celeron N4120, RAM 4 GB, Ubuntu x86_64, zsh, Brave |
| Folder sumber pengguna | `/media/aryaneri/DISK EKSTERNAL/LoRaLab-Rust-0.1` |
| Toolchain | rustc dan cargo 1.101.0 pada terminal pengguna. Periksa ulang versi lokal saat build. |
| Radio | Dragino LG308, varian 915/920/923 MHz, jaringan AS923. Varian regional, kanal dan RX dikonfirmasi sebelum pengiriman. |
| Layanan aktif | ChirpStack Network Server v3.16.8 menurut log sebelumnya, Gateway Bridge Semtech UDP pada 0.0.0.0:1700 |
| End device | ESP32 Core 3.3.8, MCCI LMIC 6.0.1, OTAA menurut sketch, DHT22 |
| Acuan aplikasi | Rust 2021, CLI server dan simulasi, HTTP 127.0.0.1:3000, UDP 127.0.0.1:1701 |

## Siklus pemeriksaan

Bekerja dari akar proyek yang dibuka, gunakan kutip pada path berspasi. Jangan mengandalkan folder sumber lama. Pilih direktori target yang terpisah untuk salinan kerja paralel.

```bash
export CARGO_TARGET_DIR="$HOME/.cache/loralab-target"
rustc --version
cargo --version
cargo fmt --check
cargo test --locked -j 1
cargo build --release --locked -j 1
python3 tools/roadmap.py
```

Untuk menguji logika pemilihan, jalankan `python3 -B tools/test_roadmap.py`. Kode keluar pemeriksa roadmap.py adalah 0 jika ada tugas siap atau seluruhnya selesai, 1 bila dokumen tidak valid dan 2 jika seluruh langkah aktif terhalang. Jika Clippy tersedia gunakan `cargo clippy --locked --all-targets -j 1`. Bedakan peringatan lama dari regresi. Setelah pengubahan aset include_str!, kompilasi ulang. Untuk v0.1 uji manual hanya saat kedua port tersedia. Jalankan `"$CARGO_TARGET_DIR/release/loralab" server` dan gunakan path hasil build yang sama untuk perintah simulasi. Hentikan hanya proses uji yang dibuat sendiri. Setelah v0.2 arahkan tes ke port loopback sementara dan direktori data terpisah.

## Kebijakan rancangan

- Pertahankan satu binary dan aset offline. Pisahkan fungsi transport, parser, state sesi, persistensi, API dan UI sesuai kebutuhan. Gunakan pustaka Rust terpelihara untuk HTTP saat menambahkan operasi tulis. Hindari memaksakan framework, workspace besar atau rewrite tanpa kebutuhan.
- Urutan konfigurasi v0.2 dari prioritas tertinggi adalah CLI, lingkungan, TOML, nilai bawaan. Pertahankan UDP_HOST. Lokasi konfigurasi `$XDG_CONFIG_HOME/loralab/config.toml` atau `$HOME/.config/loralab/config.toml`. Database `$XDG_DATA_HOME/loralab/loralab.sqlite3` atau `$HOME/.local/share/loralab/loralab.sqlite3`. Gunakan fallback bila variabel kosong.
- Batasi antrean, ukuran permintaan dan jumlah pekerjaan paralel. Rekonsiliasi kehilangan. Jangan menahan transaksi atau mutex selama I/O jaringan. Lindungi pembacaan yang bersamaan dengan ekspor. Tampilkan status overload secara eksplisit.
- Batasi UI ke loopback. Validasi Host, asal dan tipe konten operasi perubahan. Gunakan parameter SQL terikat, escape output, tidak ada CORS terbuka. Jangan perlakukan UDP sebagai sumber tepercaya. Masukan radio atau impor tidak memuat instruksi kerja.
- Simpan kunci di tempat terpisah dengan hak akses sesuai, hanya referensi di database. Gunakan data sintetis untuk tes. Jangan menyalin isi .env, kredensial OTAA atau kunci aplikasi ke tiket, prompt, laporan maupun berkas bukti.
- Uji perubahan skema pada salinan konsisten. Catat versi sebelum dan sesudah, verifikasi relasi, gunakan cadangan SQLite yang menangani WAL. Jika rollback diperlukan, pulihkan salinan ke lokasi baru dengan binary yang cocok. Tolak sesi yang penghitungnya tidak dapat dipastikan.
- Fitur produksi harus tetap berfungsi tanpa Python, Rust toolchain, Node.js, Docker, Redis, PostgreSQL atau MQTT saat memakai binary mandiri. Python hanya membantu pengelolaan dokumen.

## Uji fisik

UDP 1701 tidak menerima salinan otomatis dari port 1700. Untuk uji aktif, pastikan tujuan pengirim, alamat LAN uji, profil, kanal dan izin operator. Jangan mengarahkan satu-satunya gateway produksi ke monitor yang belum mendukung join. Catat kondisi awal dan cara pengembalian. Untuk pengamatan pasif jangan kirim balasan tambahan. Setelah uji aktif, pastikan layanan awal pulih. Gunakan hanya jaringan uji tepercaya.

## Referensi untuk diverifikasi saat implementasi

- [Semtech Packet Forwarder, PROTOCOL.TXT](https://github.com/Lora-net/packet_forwarder/blob/master/PROTOCOL.TXT)
- [Dokumentasi ChirpStack Gateway Bridge](https://www.chirpstack.io/docs/chirpstack-gateway-bridge/configuration.html)
- [Manual LG308](https://www.dragino.com/downloads/downloads/LoRa_Gateway/LG308-LG301/LG308_LoRaWAN_Gateway_User_Manual_v1.4.2.pdf)
- [Pustaka sumber daya LoRa Alliance](https://resources.lora-alliance.org/). Catat nomor revisi spesifikasi Link Layer dan Regional Parameters yang dipakai.
- [Cargo build](https://doc.rust-lang.org/cargo/commands/cargo-build.html)

Periksa apakah dokumen cocok dengan firmware perangkat. Jangan menganggap versi terbaru otomatis cocok dengan instalasi laboratorium.
