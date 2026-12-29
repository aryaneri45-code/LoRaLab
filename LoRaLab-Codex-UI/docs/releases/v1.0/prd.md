# v1.0 · Rilis stabil untuk laboratorium

[Sebelumnya](../v0.9/prd.md) · [Indeks](../../../prd.md) · [Progres](../../PROGRESS.md)

**Spesifikasi rencana · lihat progres untuk status implementasi**

## Hasil yang dicari

Operator kedua dapat memasang, menjalankan dan memulihkan LoRaLab di Ubuntu serta menghasilkan laporan tanpa layanan ChirpStack atau Node-RED di jalur operasional.

**Syarat masuk.** Kandidat v0.9 lulus termasuk seluruh LAB, ketahanan dan evaluasi pemblokir. Bukti tetap berlaku hanya untuk artefak yang relevan.

**Di luar versi ini.** Publikasi otomatis, perpindahan jaringan pengguna, dukungan semua perangkat atau region, dan sertifikasi resmi.

## Alur pengguna

1. Pasang di mesin bersih dan jalankan simulasi.
2. Ikuti instruksi provisioning pada jaringan uji, lakukan eksperimen dan verifikasi laporan.
3. Buat cadangan, lakukan pemulihan, lalu uji pencopotan tanpa kehilangan data.

## Perilaku dan kontrak teknis

### Isi distribusi

Siapkan paket Linux x86_64 berisi binary teruji, SHA256SUMS, konfigurasi contoh tanpa rahasia, petunjuk Indonesia, lisensi yang telah dipilih pemilik, pemberitahuan komponen, versi API, perubahan skema dan catatan rilis. Sertakan sumber dan Cargo.lock dalam arsip sumber. Dokumentasikan arsitektur, pustaka sistem, ukuran disk dan kemampuan yang benar-benar diuji. Jangan memilih lisensi distribusi atas nama pemilik.

### Jalur operator

Pisahkan instalasi program, konfigurasi pengguna, database dan keluaran eksperimen. Dokumentasikan mode foreground dan systemd pengguna, status, penghentian, pemulihan, pencadangan konsisten, migrasi, pencopotan dan langkah menjaga data. Rilis lokal siap ditinjau berbeda dari publikasi eksternal.

## Pekerjaan dan penerimaan

### V10-01 · Paket dan manifest

Bangun artefak bersih dari revisi yang ditentukan, catat versi alat, lisensi, ukuran dan checksum. Periksa tidak ada rahasia atau data penelitian.

- **Harus terbukti.** Paket dapat diekstrak di direktori baru dengan spasi dan seluruh checksum cocok. Kode sumber dapat dibangun ulang.
- **Kasus batas atau kegagalan.** Jika lisensi pemilik belum dipilih, sediakan kandidat internal dan catat penghambat distribusi. Jangan menerbitkan paket.

### V10-02 · Instalasi mandiri

Uji di Ubuntu x86_64 tanpa Rust, Node.js, ChirpStack, broker atau database eksternal untuk penggunaan binary.

- **Harus terbukti.** Buka dashboard, jalankan simulator, lihat riwayat setelah restart, periksa instalasi ulang dan catat dependensi aktual.
- **Kasus batas atau kegagalan.** Port sibuk dan database gagal ditulis menghasilkan petunjuk perbaikan yang aman tanpa mengganti konfigurasi sistem.

### V10-03 · Kontrak dan panduan

Sediakan panduan versi API, skema ekspor, migrasi, contoh konfigurasi, prosedur diagnosis, batas dukungan dan catatan perubahan.

- **Harus terbukti.** Tes kontrak lama, pembacaan file lama dan pemulihan lulus. Perubahan tidak kompatibel memiliki langkah transisi.
- **Kasus batas atau kegagalan.** Jangan menjanjikan pembacaan skema yang belum diuji. Pesan versi yang lebih baru harus jelas.

### V10-04 · Operasi dan pencopotan

Verifikasi start, stop, status, restart, backup dan pemulihan di lingkungan uji terpisah. Sediakan unit contoh tanpa mengaktifkannya pada mesin pengguna.

- **Harus terbukti.** Hapus binary dari instalasi uji dan tunjukkan bahwa data dan ekspor masih tersedia. Pulihkan salinan pada lokasi baru.
- **Kasus batas atau kegagalan.** Tidak ada penghapusan data implisit. Sesi lama tidak diaktifkan dari backup yang tertinggal.

### V10-05 · Penerimaan operator kedua

Seorang operator lain menjalankan panduan tanpa bantuan penulis, dari LG308 hingga satu laporan yang dapat dihitung ulang.

- **Harus terbukti.** Cocokkan satu sampel untuk tiap profil yang didukung sesuai status lab atau operasional. Catat kesulitan, perbaikan panduan dan hasil pengulangan.
- **Kasus batas atau kegagalan.** Jika belum ada operator atau jaringan uji, WAIT. Jangan menggunakan simulasi internal sebagai bukti penerimaan operator.

### V10-06 · Penilaian final

Cocokkan checksum rilis dengan bukti dan revisi. Tinjau daftar masalah, batas kemampuan, pemulihan dan catatan versi. Pisahkan persetujuan publikasi dari kesiapan lokal.

- **Harus terbukti.** Semua bukti ada, seluruh syarat terpenuhi, manifest dan laporan kesiapan lokal konsisten. Berhenti tanpa mengunggah.
- **Kasus batas atau kegagalan.** Bila checksum berubah atau ada bukti kedaluwarsa, ulangi pengujian terdampak sebelum menandai stabil.

## Penutupan versi

Status akhir hanya SIAP LOKAL. Publikasi, pemindahan gateway dan aktivasi layanan dilakukan terpisah sesuai otorisasi pengguna. Jangan membuat rilis lanjutan otomatis.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
