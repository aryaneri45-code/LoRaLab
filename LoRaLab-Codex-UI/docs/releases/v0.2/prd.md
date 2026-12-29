# v0.2 · Riwayat gateway, SQLite dan dashboard

[Sebelumnya](../v0.1/prd.md) · [Indeks](../../../prd.md) · [Progres](../../PROGRESS.md) · [Berikutnya](../v0.3/prd.md)

**Spesifikasi rencana · lihat progres untuk status implementasi**

## Hasil yang dicari

Peneliti dapat menemukan gateway yang terakhir aktif, memeriksa penerimaan kemarin dan mengunduh semua hasil filter meskipun server telah dimulai ulang.

**Syarat masuk.** Ambil kontrak v0.1. Database baru harus dapat dibuat tanpa gateway fisik.

**Di luar versi ini.** Penguraian MAC, pengiriman downlink, registrasi end device, dekripsi dan perhitungan PDR.

## Alur pengguna

1. Buka Ringkasan dan kirim simulasi di mode lokal.
2. Klaim EUI yang terdeteksi melalui Gateway, beri nama, lalu tunggu heartbeat atau amati waktu terakhir terlihat.
3. Pilih rentang, SF dan gateway pada Riwayat. Cocokkan grafik dengan tabel lalu ekspor CSV.
4. Mulai ulang proses. Nama dan riwayat tetap ada, penghitung sesi mulai nol.

## Perilaku dan kontrak teknis

### Penyimpanan dan urutan kerja

Pisahkan penerimaan UDP dari penulisan SQLite. Setiap sesi proses memperoleh ID baru. Nomor tabel langsung boleh mulai dari satu, sedangkan ID penerimaan persisten harus unik lintas sesi. Catat jumlah diakui transport, diterima aplikasi, berhasil disimpan, masih antre dan hilang secara terpisah. Jika antrean penuh, laporkan kehilangan dan jangan menyatakan riwayat lengkap. Jangan menahan kunci monitor saat ekspor.

| Tabel | Isi minimum |
|---|---|
| gateways | gateway_id, eui unik sebagai teks, nama, model opsional, registered_at, archived_at, last_seen_at dan last_radio_at |
| sessions | id, started_at, ended_at, version, stop_reason |
| receptions | id, session_id, seq, gateway_id, received_at_ms, source, freq_hz, datr, sf, bw_khz, rssi_dbm, snr_db, crc, size_bytes |
| schema_migrations | versi unik dan waktu penerapan |

Gunakan transaksi, foreign key dan indeks waktu+id, gateway+waktu, SF+waktu. Simpan metadata tanpa kunci dan payload mentah. Semua waktu simpan dalam UTC. Sumber simulator bawaan ditandai melalui konteks uji lokal terisolasi, bukan hanya EUI. Jangan menganggap EUI autentik.

### Kontrak HTTP dan tampilan

- GET / dan GET /api kompatibel. Tambahkan penanda sesi dan port efektif. Dukung port khusus di server, simulator dan tampilan.
- Di bawah /api/v1 sediakan GET dan POST /gateways, PATCH /gateways/{eui}, GET /receptions, /receptions.csv, /analytics, /system dan /settings. Klaim EUI yang masih terdeteksi mengubah baris yang sama.
- GET /receptions mengembalikan items, total, page, limit dan snapshot_id. Filter from, to, eui, sf, crc, source menggunakan aturan di [DATA.md](../../DATA.md). Sepakati batas snapshot agar penambahan baris tidak menduplikasi hasil halaman berikut. Urutan waktu dan id menurun, 50 baris awal, batas 200.
- Menu Ringkasan, Gateway, Paket langsung, Riwayat, Analitik, Monitor sistem dan Pengaturan. Mode konfigurasi awal hanya baca, tunjukkan berkas dan kebutuhan restart. Di layar sempit tabel dapat digulir tanpa menutupi filter.

## Pekerjaan dan penerimaan

### V02-01 · Amankan kontrak lama

Tambahkan tes integrasi tanpa port tetap. Pertahankan antrean 100 baris, urutan terbaru dahulu dan tipe respons lama. Kaitkan validasi perubahan simulator ke sesi sendiri saat ada pengirim lain. Pisahkan parameter alamat, port dan direktori data dari logika transport. Pertahankan UDP_HOST.

- **Harus terbukti.** Dua kali simulasi terisolasi menghasilkan selisih 4 push, 2 pull dan 4 radio. Uji semua contoh V01, termasuk token, batas 100 dan API.
- **Kasus batas atau kegagalan.** Port sibuk menghasilkan pesan dengan alamat yang bermasalah. Tidak mematikan proses lain atau beralih diam-diam ke 1700.

### V02-02 · Migrasi dan persistensi

Tambahkan SQLite, antrean terbatas serta penghentian yang menguras antrean. Pisahkan sesi lama dan aktif.

- **Harus terbukti.** Jalankan simulasi dua kali, hentikan, buka lagi dan temukan empat baris lama dengan penghitung sesi nol. Migrasi ulang tidak menggandakan tabel.
- **Kasus batas atau kegagalan.** Database tidak dapat ditulis, penuh atau lebih baru dari aplikasi harus dilaporkan. Jangan mengganti file yang gagal dibuka dengan database kosong.

### V02-03 · Registrasi dan status

Normalisasi EUI menjadi 16 digit hex huruf kecil. Bedakan terdeteksi, terdaftar dan diarsipkan. Hitung belum terlihat, online bila umur kontak kurang dari 90 detik, offline mulai 90 detik. Ambang dapat diubah.

- **Harus terbukti.** Dengan jam tiruan dan dua EUI, hanya satu offline. PULL_DATA mengembalikan online tanpa mengubah last_radio_at. Arsip mempertahankan riwayat.
- **Kasus batas atau kegagalan.** Tolak EUI cacat dengan 400 dan duplikasi terdaftar dengan 409. Nama berisi markup harus ditampilkan sebagai teks.

### V02-04 · Riwayat dan ekspor

Satu fungsi filter untuk tabel, grafik dan ekspor. Alirkan CSV UTF-8 ke klien dengan kolom bersatuan. Perlakukan teks pengguna sebagai data.

- **Harus terbukti.** Gunakan 125 baris yang cocok, buka halaman kedua dan pastikan ekspor memuat 125 baris unik. Sisipkan satu paket saat paginasi dan periksa snapshot.
- **Kasus batas atau kegagalan.** Filter salah menghasilkan 400. Filter kosong yang valid memberi header saja. Uji nama dengan koma, petik dan awalan formula.

### V02-05 · Dashboard dan analitik

Perbarui data langsung dengan session_id dan nomor terbaru. Sediakan grafik RSSI, SNR serta distribusi SF dengan jumlah sampel. Pisahkan status HTTP, penyimpanan dan gateway.

- **Harus terbukti.** Buka di Brave atau peramban uji setara, uji 1366×768 dan lebar 390 piksel. Setelah restart dan total sama, tabel memuat data sesi baru.
- **Kasus batas atau kegagalan.** Saat koneksi hilang, pertahankan hasil terakhir dengan penanda kedaluwarsa. Nilai kosong tidak diubah menjadi nol dan tidak ditarik sebagai garis data.

### V02-06 · Kesehatan dan konfigurasi

Tampilkan uptime, CPU proses, RAM RSS MiB, ukuran DB, antrean, gagal simpan dan penolakan parser. Jelaskan skala CPU dan interval. Sediakan contoh systemd pengguna tanpa mengaktifkannya.

- **Harus terbukti.** Verifikasi prioritas CLI, lingkungan, TOML, nilai awal. Periksa path spasi, port nonbawaan dan contoh unit memakai binary internal.
- **Kasus batas atau kegagalan.** Bila metrik tidak tersedia, tampilkan alasan. Tolak alamat HTTP non-loopback dan konfigurasi ambigu.

### V02-07 · Uji beban dan pemulihan

Jalankan 10.000 entri sintetis pada laju tercatat sambil ekspor dan membuka UI. Uji mode antrean penuh secara terpisah.

- **Harus terbukti.** Rekonsiliasi entri diterima, tersimpan dan sisa antrean setelah drain. Catat ACK, RSS puncak, latensi dan hasil baca ulang setelah restart.
- **Kasus batas atau kegagalan.** Setiap kehilangan harus terlihat dan dijelaskan. Uji normal gagal jika ada kehilangan yang tidak terjelaskan atau data korup.

### V02-08 · Observasi LG308

Jika tersedia, gunakan tujuan sekunder resmi terisolasi tanpa mengambil port 1700. Pisahkan ingest aktif dan observasi pasif. Catat EUI dari gateway.

- **Harus terbukti.** Cocokkan minimal satu kontak dan satu penerimaan dengan tampilan pengirim, termasuk waktu, frekuensi, SF dan EUI.
- **Kasus batas atau kegagalan.** Jika salinan trafik atau akses tidak tersedia gunakan WAIT. Jangan memberi ACK pada jalur tangkapan pasif atau mengubah rute utama.

## Penutupan versi

Serahkan skema awal, petunjuk pemulihan SQLite, kontrak HTTP, bukti browser, laporan beban dan contoh unit pengguna. Catat status LAB terpisah.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
