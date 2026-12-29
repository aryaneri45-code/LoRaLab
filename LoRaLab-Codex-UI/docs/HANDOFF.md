# Catatan sesi terakhir

2026-12-30 WIB · V04-07 WAIT · Inisialisasi SX1276 diselaraskan dengan sketch referensi Aurora V3.

Log operator berhenti di `radio.begin()` dengan status `-2`, sebelum OTAA. Sketch uji memakai SPI eksplisit 1 MHz serta GPIO 15 `LOW` dan jeda 100 ms sebelum inisialisasi radio. Uji ulang dari Serial Monitor dengan build yang menampilkan penanda Aurora V3, lalu lanjutkan lewat jalur gateway berizin. [Sketch dan cara uji](../firmware/v04_07_otaa_plaintext/README.md) · [Bukti V04-07](evidence/V04-07.md)

## Riwayat

2026-12-30 WIB · V04-07 WAIT · Log operator menunjukkan sketch MAC 1.0.4 boot dengan placeholder dan berhenti dengan status 258. Kredensial uji disiapkan di `~/.local/share/loralab-v04-07`. Kompilasi ulang `test-loralab` dengan kredensial uji lulus.

2026-12-30 WIB · V04-07 WAIT · Sketch RadioLib terpisah tersedia. Build DOIT ESP32 DEVKIT V1 dengan dan tanpa kredensial sintetis lulus. Sketch memakai pin ASCON dan mengirim tiga nomor paket di FPort 10.

2026-12-30 WIB · V04-07 WAIT · Operator mengonfirmasi `kode_node_ascon.ino` berjalan di ESP32. Praprosesor LMIC menunjukkan MAC 1.0.3. Binary LoRaLab menolak profil 1.0.3 saat startup mode `radio`. ChirpStack aktif di UDP 1700 dan Serial Monitor membuka `/dev/ttyUSB0`. Direktori privat `~/.local/share/loralab-v04-07` tersedia.

2026-12-30 WIB · V04-07 WAIT · Pemeriksaan awal perangkat menemukan build Arduino MAC 1.0.3. Dua tes loopback lulus. Firmware yang sedang berjalan belum dikonfirmasi pada tahap itu.

2026-12-30T00:05+07:00 · V02-08 PASS · Kontak dan uplink LG308 terbukti dari PCAP fisik dan catatan ChirpStack.

Rekaman pasif berisi 46 kontak PULL_DATA dan lima penerimaan radio CRC OK. Catatan uplink ESP32 dari operator cocok dengan EUI, waktu radio, frekuensi dan SF pada PCAP. Statistik gateway juga cocok dengan jurnal Gateway Bridge serta Network Server. UDP 1700 tetap dipakai ChirpStack. [Bukti V02-08](evidence/V02-08.md)

V04-07 masih WAIT untuk uji OTAA langsung melalui LoRaLab. Prasyaratnya jendela uji yang diotorisasi, profil radio dan firmware terverifikasi, serta prosedur pemulihan. Pekerjaan lokal terakhir tetap v0.5 CORE 5/5 PASS. Roadmap menunjuk V06-01 bila pengembangan dilanjutkan. [Bukti v0.5](evidence/V05-05.md)

2026-12-30T00:04+07:00 · V02-08 DOING · Cocokkan kontak dan satu uplink LG308 dari rekaman pasif dengan catatan ChirpStack.


2026-12-29T23:21+07:00 · v0.5 CORE 5/5 PASS. Binary release 0.5.0 diuji pada loopback dan SQLite sementara.

Binding historis mengikat event tervalidasi ke aplikasi asal. Decoder DHT22 fixture dipilih secara eksplisit di mode uji lokal. Sensor menampilkan versi decoder, sesi dan observasi, dengan CSV dari filter dan snapshot yang sama. Retensi byte fixture memerlukan persetujuan lewat binding. Revisi tersimpan sebagai hasil baru dan CSV snapshot lama tetap identik.

Format, Clippy, 25 tes Rust, 11 tes aplikasi, Brave, build release dan regresi 10.000 penerimaan lulus. Migrasi skema 3 ke 4 diuji pada salinan dengan kegagalan, pemulihan dan restart. Binary ada di `$HOME/.cache/loralab-target/release/loralab`.

V02-08 dan V04-07 masih WAIT. Belum ada salinan trafik LG308 dengan catatan pembanding atau jendela uji berizin untuk LG308 dan ESP32. UDP 1700 masih terikat. Sesi ini selesai pada v0.5 sesuai lingkup pengguna. Roadmap menunjuk V06-01 sebagai tugas lokal berikutnya.

[Bukti penutupan](evidence/V05-05.md) · [Kontrak aplikasi dan sensor](DATA.md#event-aplikasi-dan-sensor-v05)


V05-05 PASS · [Bukti](evidence/V05-05.md)

V05-05 DOING · Simpan revisi eksplisit dari fixture yang diizinkan, uji sumber hilang, snapshot lama, pemulihan migrasi dan binary rilis.

V05-04 PASS · [Bukti](evidence/V05-04.md)

V05-04 DOING · Bangun menu Aplikasi, Perangkat dan Sensor. Uji detail, snapshot filter, halaman kedua, ekspor, dan Brave.

V05-03 PASS · [Bukti](evidence/V05-03.md)

V05-03 DOING · Dekode fixture DHT22 hanya pada binding eksplisit dan mode uji lokal. Uji nilai batas, panjang dan rentang kelembapan.

V05-02 PASS · [Bukti](evidence/V05-02.md)

V05-02 DOING · Klasifikasikan FPort pada uplink sah dan tautkan seluruh observasi ke satu event setelah restart.

V05-01 PASS · [Bukti](evidence/V05-01.md)

V05-01 DOING · Tambahkan aplikasi dan binding perangkat dengan periode berlaku. Uji perpindahan dan pertahankan riwayat dengan migrasi skema 4.

2026-12-29T14:01+07:00 · v0.4 CORE 6/6 PASS · V04-07 WAIT. Binary release 0.4.0 sudah diuji.

Uji AS923-1 sintetis membuktikan JoinAccept melalui RX2, deduplikasi dua gateway, tiga uplink sah, FCnt setelah restart dan kembali ke mode monitor. Konsol Brave, kegagalan migrasi skema 2, kegagalan penulisan join, 22 tes Rust, 9 tes aplikasi dan 10.000 penerimaan monitor lulus sesuai kriteria. Binary ada di `$HOME/.cache/loralab-target/release/loralab`. Proses dan port loopback pengujian telah ditutup.

Pengguna menunda uji hardware untuk memprioritaskan perancangan aplikasi. Lanjutkan pekerjaan lokal sesuai roadmap dan tinjau kembali uji fisik saat pengguna siap.

V04-07 menunggu izin dan jendela uji Dragino LG308 serta ESP32, profil radio terverifikasi dan prosedur pemulihan. V02-08 tetap menunggu sumber trafik LG308 yang diotorisasi beserta catatan pembanding. Pemilihan pekerjaan lokal berikutnya V05-01. Sesi ini berakhir pada v0.4.

[Bukti penutupan](evidence/V04-06.md) · [Bukti uji fisik tertunda](evidence/V04-07.md) · [Operasi v0.4](releases/v0.4/OPERASI.md)



2026-12-29T14:01+07:00 · V04-07 DOING · Periksa akses LG308 dan ESP32, profil lapangan serta izin pengujian.

2026-12-29T14:01+07:00 · V04-06 PASS · Konsol Brave, JoinAccept RX2, tiga uplink, migrasi, restart dan pengembalian ke monitor lulus.

2026-12-29T13:52+07:00 · V04-06 DOING · Konsol, uji binary release, restart dan kembali ke monitor.

2026-12-29T13:52+07:00 · V04-05 PASS · [Bukti](evidence/V04-05.md)

2026-12-29T13:49+07:00 · V04-05 DOING · Satu frame logis, korelasi observasi duplikat, dan konfirmasi Class A.

2026-12-29T13:49+07:00 · V04-04 PASS · [Bukti](evidence/V04-04.md)

2026-12-29T13:47+07:00 · V04-04 DOING · Validasi sesi, FCnt persisten, dan bukti uplink sah setelah restart.

2026-12-29T13:47+07:00 · V04-03 PASS · [Bukti](evidence/V04-03.md)

2026-12-29T13:45+07:00 · V04-03 DOING · Jendela RX berbasis tmst, rute PULL_DATA, PULL_RESP dan TX_ACK.

2026-12-29T13:45+07:00 · V04-02 PASS · [Bukti](evidence/V04-02.md)

2026-12-29T13:41+07:00 · V04-02 DOING · Registrasi persisten dan pemrosesan JoinRequest dengan lrwn.

2026-12-29T13:41+07:00 · V04-01 PASS · [Bukti](evidence/V04-01.md)

2026-12-29T13:38+07:00 · V04-01 DOING · Validasi profil Class A dan isolasi gateway sintetis.

2026-12-29T13:33+07:00 · V03-05 PASS · v0.3 CORE 5/5 PASS. Binary release 0.3.0 sudah diuji.

Inspeksi TS001-1.0.4 memisahkan CRC radio, hasil parser dan MIC. SQLite skema 2 mempertahankan semua penerimaan lama sebagai unavailable. Rincian Paket langsung dan Riwayat, filter, serta opsi kolom LoRaWAN pada CSV lulus di Brave.

Format, Clippy, 12 tes Rust, build release terkunci, 9 tes aplikasi, tes polling, pemeriksa desain dan 7 tes roadmap lulus. Beban campuran menyimpan 10.000 penerimaan tanpa kehilangan dan membacanya kembali setelah restart. Antrean penuh serta pengurasan SIGTERM lulus pada skenario terpisah. Proses uji telah berhenti. Binary ada di `$HOME/.cache/loralab-target/release/loralab`.

V02-08 masih WAIT sampai tersedia salinan trafik LG308 yang diotorisasi beserta catatan pembanding, atau akses tujuan sekunder resmi. Roadmap berikutnya V04-01. Ruang lingkup sesi ini berhenti di v0.3.

[Bukti penutupan v0.3](evidence/V03-05.md) · [Kontrak byte sementara](DATA.md#kontrak-byte-sementara) · [Bukti V02-08](evidence/V02-08.md)



2026-12-29T13:30+07:00 · V03-05 DOING · Jalankan regresi monitor, riwayat, migrasi dan beban campuran pada binary v0.3.0.

2026-12-29T13:30+07:00 · V03-04 PASS · Rincian, filter, ekspor dan koneksi ulang lulus di Brave.

[Bukti V03-04](evidence/V03-04.md)

2026-12-29T13:25+07:00 · V03-04 DOING · Hubungkan rincian Radio dan LoRaWAN serta filter dan ekspor dari snapshot yang sama.

2026-12-29T13:25+07:00 · V03-03 PASS · Skema 2 lulus uji upgrade, restart, rollback serta penerimaan campuran.

[Bukti V03-03](evidence/V03-03.md)

2026-12-29T13:23+07:00 · V03-03 DOING · Buktikan migrasi skema dan penerimaan campuran setelah ACK UDP.

2026-12-29T13:23+07:00 · V03-02 PASS · Tiga tes parser lulus, termasuk pemeriksaan setiap prefix dari delapan fixture.

[Bukti V03-02](evidence/V03-02.md)

2026-12-29T13:22+07:00 · V03-02 DOING · Uji fixture dan setiap prefix sebelum mengintegrasikan parser.

2026-12-29T13:21+07:00 · V03-01 PASS · Acuan TS001-1.0.4 dan delapan contoh sintetis siap.

[Bukti V03-01](evidence/V03-01.md)

2026-12-29T13:20+07:00 · V03-01 DOING · Pilih revisi Link Layer dan susun fixture sintetis dengan nilai pembanding.

2026-12-29T12:59+07:00 · v0.2 CORE 7/7 PASS · V02-08 WAIT.

V02-06 menutup konfigurasi, kesehatan proses dan contoh unit pengguna. V02-07 membuktikan 10.000 penerimaan tersimpan dan tersedia setelah restart. Antrean penuh dan pengurasan saat SIGTERM teruji terpisah. Laporan uji menyertakan perintah reproduksi dan identitas binary release.

Pemeriksaan penutupan lulus. Format, Clippy, 9 tes Rust, build release terkunci, 6 tes aplikasi terhadap binary release, Brave, tes dashboard, pemeriksa desain dan 7 tes roadmap. Proses uji sudah dihentikan. Binary release ada di `$HOME/.cache/loralab-target/release/loralab`. Petunjuk cadangan dan contoh unit ada di [README](../README.md), kontrak HTTP di [DATA](DATA.md) dan skema di [src/schema.sql](../src/schema.sql).

V02-08 menunggu salinan trafik LG308 yang diotorisasi beserta catatan pembanding, atau akses tujuan sekunder resmi. Pemeriksa roadmap menunjuk V03-01 setelah LAB menjadi WAIT. Ruang lingkup sesi ini berhenti di v0.2.

[Bukti V02-06](evidence/V02-06.md) · [Bukti V02-07](evidence/V02-07.md) · [Bukti V02-08](evidence/V02-08.md)

2026-12-29T12:58+07:00 · V02-07 PASS · Tinjau prasyarat observasi LG308 untuk V02-08.

[Bukti V02-07](evidence/V02-07.md)

2026-12-29T12:54+07:00 · V02-06 PASS · V02-07 DOING · Uji 10.000 penerimaan sintetis memakai binary release, ekspor paralel, Brave, antrean penuh dan pemulihan SQLite.

[Bukti V02-06](evidence/V02-06.md)

2026-12-29T12:49+07:00 · V02-06 DOING · Verifikasi prioritas konfigurasi, metrik proses dan contoh unit pengguna pada binary internal.

2026-12-29T12:41+07:00 · V02-05 PASS · V02-06 DOING · Konfigurasi, metrik sistem dan contoh unit pengguna.

[Bukti V02-05](evidence/V02-05.md)

2026-12-29T12:38+07:00 · V02-04 PASS · V02-05 DOING · Verifikasi dashboard, grafik, filter dan koneksi ulang di Brave.

[Bukti V02-04](evidence/V02-04.md)


2026-12-29T12:37+07:00 · V02-03 PASS · V02-04 DOING · Uji populasi filter yang sama untuk tabel, grafik dan CSV.

[Bukti V02-03](evidence/V02-03.md)


2026-12-29T12:34+07:00 · V02-02 PASS · V02-03 DOING · Uji klaim, pengarsipan dan status dua gateway.

[Bukti V02-02](evidence/V02-02.md)


**V02-02 DOING**

Uji persistensi, migrasi dan penghentian dengan direktori data sementara.

**29 Desember 2026, 12.28 WIB · V02-01 PASS**

Dua tes integrasi yang sebelumnya terhalang lulus pada port loopback sementara. Perbaikan di index.html mempertahankan snapshot terakhir saat /api memberi HTTP 503. Regresi dicakup tests/dashboard.cjs. Seluruh tujuh tes Rust, tes dashboard dan build release lulus. Brave telah menguji putus dan sambung ulang pada binary terbaru. Semua proses uji sesi ini sudah dihentikan. [Bukti V02-01](evidence/V02-01.md)

Tugas berikutnya V02-02, migrasi dan persistensi SQLite, berstatus TODO. Observasi LG308 menunggu pekerjaan lokal hingga V02-07.


**29 Desember 2026 WIB · V02-01 WAIT**

Perubahan ada di src/config.rs, src/main.rs, src/protocol.rs, src/receipts.rs, index.html, README.md serta tes kontrak di src/contract_tests.rs dan tests/. Hasil, identitas build dan perintah reproduksi ada di [bukti V02-01](evidence/V02-01.md). Build release dan lima tes Rust lulus. Dua tes integrasi serta browser memerlukan lingkungan yang mengizinkan soket. Semua proses uji sesi ini sudah selesai.

Titik lanjut adalah verifikasi loopback V02-01 pada host uji. Gunakan port sementara. Setelah kriteria terpenuhi, catat hasil dan jalankan ulang pemeriksa sebelum memulai SQLite V02-02. Dalam v0.2 semua ID lain bergantung langsung atau bertahap pada V02-01. Observasi fisik V02-08 masih memerlukan V02-07 dan akses ke trafik LG308 yang diotorisasi.


**Keadaan awal paket · 28 Desember 2026**

- Sumber acuan berasal dari LoRaLab-Rust-0.1.zip. Simulasi di laptop dikonfirmasi pengguna. Indikator putus setelah Ctrl+C adalah perilaku yang diharapkan.
- Belum ada implementasi v0.2 yang dinyatakan selesai. Saat memakai salinan lain, periksa perubahan lokal dahulu.
- Mulai dari [V02-01](releases/v0.2/prd.md). Rekam tes kontrak GET /api dan simulator dengan port terisolasi. Perhatikan bahwa simulator lama memakai port konstan dan membandingkan hitungan global.
- Belum ada bukti kontak fisik langsung antara LoRaLab dan LG308. Tidak diperlukan akses radio untuk langkah pertama.
- Saat berganti tugas, ganti catatan ini dengan waktu, revisi, ID terakhir, pekerjaan tersisa, berkas yang disentuh, hasil tes, proses yang masih berjalan, hambatan dan perintah aman berikut. Detail historis tetap di evidence.
