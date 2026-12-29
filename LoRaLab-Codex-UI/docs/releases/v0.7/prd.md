# v0.7 · Eksperimen dan pengukuran yang dapat diulang

[Sebelumnya](../v0.6/prd.md) · [Indeks](../../../prd.md) · [Progres](../../PROGRESS.md) · [Berikutnya](../v0.8/prd.md)

**Spesifikasi rencana · lihat progres untuk status implementasi**

## Hasil yang dicari

Operator menekan Mulai sekali dan memperoleh sampel per paket lengkap dengan alasan setiap penolakan.

**Syarat masuk.** Gunakan event dan profil v0.6, kebijakan korelasi telemetri serta build release untuk pengukuran formal.

**Di luar versi ini.** Otomatis mengubah firmware atau jarak fisik dari dashboard, menggabungkan runtime berbeda, atau membandingkan hasil dengan cakupan timer yang tidak diketahui.

## Alur pengguna

1. Buat eksperimen dan periksa perkiraan jumlah kondisi serta durasinya.
2. Konfirmasi perangkat, jarak dan LOS/NLOS. Mulai, jeda, lanjut atau hentikan dari satu panel.
3. Tinjau jumlah kandidat, lolos, ditolak, tertunda dan batch benchmark yang lengkap.

## Perilaku dan kontrak teknis

### Desain penelitian

Satu kondisi memakai satu perangkat, algoritma, SF target, jarak dan lingkungan. Pilihan awal SF7–SF12, BW 125 kHz, target 14 dBm, interval 120 detik setelah TXCOMPLETE, 10/20/30/40/50 m, LOS/NLOS, target usulan 30 paket sah. Untuk tiga algoritma, 6 SF, 5 jarak dan 2 kondisi ada 180 kombinasi dan 5.400 paket sah bila memakai target 30. Anggaran kasar 5.400 slot × 120 detik = 180 jam serial, belum memperhitungkan waktu transaksi, perpindahan atau pengulangan. Jangan menjalankan matriks penuh tanpa pilihan operator.

### Data dan keadaan

- experiments menyimpan konfigurasi berversi. runs menyimpan snapshot, host, build, waktu, status dan alasan berakhir. candidates unik per run dan frame logis. measurements memisahkan timer enkripsi, timer dekripsi dan memori.
- Draf → berjalan ↔ dijeda → selesai atau dihentikan. Sesi berjalan saat crash menjadi terinterupsi dan memerlukan pemulihan eksplisit. Jangan menghitung paket selama jeda.
- POST /api/v1/runs/{id}/{aksi} dengan aksi start, pause, resume atau stop harus tahan pengulangan. GET /api/v1/runs/{id} memberikan penghitung dan alasan. Terima sampel berdasarkan waktu penerimaan asli, bukan waktu antrean selesai.
- Pengukuran dekripsi awal memakai 100 warm-up terpisah dan 100 iterasi terukur per paket. Simpan total_ns mentah dan iters_ok. Rerata µs = total_ns / iters_ok / 1000 untuk batch lengkap. Laporkan cakupan setup, pemrosesan tag, penyalinan dan alokasi. Tanpa biaya jaringan, JSON, SQLite, grafik atau log.

## Pekerjaan dan penerimaan

### V07-01 · Rancangan dan snapshot

Validasi masukan, beri nama run dan rincikan ukuran rencana. Simpan target dan aktual dalam kolom terpisah.

- **Harus terbukti.** Satu kombinasi dapat dijalankan tanpa seluruh matriks. Rencana lengkap menghasilkan 180 kondisi. Konfigurasi sesi aktif tidak berubah ketika template diedit.
- **Kasus batas atau kegagalan.** Tolak iterasi nol, jarak negatif, perangkat tanpa profil dan target tak sah. Tidak ada perubahan radio otomatis.

### V07-02 · Transisi dan jeda

Simpan status dan waktu per transisi. Satu perangkat tidak boleh memiliki dua run aktif yang ambigu.

- **Harus terbukti.** Klik mulai dua kali menghasilkan satu run. Jeda dan lanjut mempertahankan sampel. Restart menghasilkan terinterupsi, tanpa penggandaan.
- **Kasus batas atau kegagalan.** Paket yang diterima saat jeda tetap di riwayat jaringan dan tidak dihitung sebagai sampel. Tolak start pada sesi selesai.

### V07-03 · Kelayakan kandidat

Cocokkan device, profil, SF aktual, sesi, asal, autentikasi dan keunikan. Beri kode penolakan utama dan detail sekunder.

- **Harus terbukti.** Masukkan SF null, SF berbeda, frame duplikat dan satu sah. Sampel yang dihitung satu. Sediakan SF_MISSING, SF_MISMATCH, DUPLICATE serta AUTH_FAILED.
- **Kasus batas atau kegagalan.** Jika gateway memberi SF yang bertentangan, tandai SF_CONFLICT. Jangan menggunakan SF target sebagai pengganti SF aktual atau membuang jejak kandidat.

### V07-04 · Timer server

Gunakan jam monoton beresolusi memadai dan pekerja terpisah dengan antrean terbatas. Pakai hasil operasi agar tidak dihapus optimisasi. Simpan metode dan runtime.

- **Harus terbukti.** Jam tiruan 2.500.000 ns untuk 100 iterasi menghasilkan 25 µs. Pemanasan tidak masuk total. Seratus iterasi tetap satu sampel paket.
- **Kasus batas atau kegagalan.** Satu kegagalan membuat batch tidak lengkap. Antrean penuh ditandai, tidak memblokir ACK UDP dan tidak memalsukan nilai nol.

### V07-05 · Impor ESP32

Petakan boot, perangkat, ID sampel dan sesi dengan bukti yang tidak ambigu. Simpan nilai before dan after serta satuan asli menurut [FIRMWARE.md](../../FIRMWARE.md).

- **Harus terbukti.** Contoh yang memiliki ID sah terkait satu frame. Impor ulang tidak menggandakan sampel. Tampilkan tingkat kelengkapan data.
- **Kasus batas atau kegagalan.** Jika log hanya memiliki waktu atau ATTEMPT yang ambigu, simpan belum terhubung. Jangan mengarang penggunaan memori dari proses server.

### V07-06 · Penutupan dan reproduksi

Hitung target berdasarkan frame unik yang memenuhi metrik wajib yang dipilih di awal. Tetapkan batas dan alasan stop. Pisahkan seri Rust, Node.js, VPS dan laptop.

- **Harus terbukti.** Target dua yang sah selesai tepat sekali. Catat ringkasan warm-up, iterasi, identitas build dan N sah per metrik. Ekspor ulang konsisten.
- **Kasus batas atau kegagalan.** Hasil tanpa metadata lingkungan tidak masuk perbandingan gabungan. Uji penutupan saat masih ada pekerjaan antrean.

## Penutupan versi

Serahkan contoh run sintetis yang bisa diulang, rekonsiliasi kandidat, log timer tiruan dan laporan benchmark aktual bila tersedia. Jangan menyajikan waktu sintetis sebagai hasil penelitian.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
