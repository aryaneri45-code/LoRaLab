# v0.9 · Kandidat rilis dan pengujian ketahanan

[Sebelumnya](../v0.8/prd.md) · [Indeks](../../../prd.md) · [Progres](../../PROGRESS.md) · [Berikutnya](../v1.0/prd.md)

**Spesifikasi rencana · lihat progres untuk status implementasi**

## Hasil yang dicari

Pengelola mengetahui pada konfigurasi apa server dapat dipercaya, risiko yang masih ada dan apakah kandidat layak diteruskan.

**Syarat masuk.** Bekukan kandidat v0.8 yang diuji. Gunakan salinan data terisolasi dan daftar seluruh WAIT, FAIL serta uji LAB terdahulu.

**Di luar versi ini.** Fitur baru yang tidak diperlukan untuk stabilitas, klaim sertifikasi dan pemindahan jaringan aktif.

## Alur pengguna

1. Pilih artefak dengan checksum dan siapkan lingkungan bersih.
2. Jalankan regresi, gangguan serta uji panjang dengan pencatatan berkala.
3. Bandingkan perangkat secara terpisah, kumpulkan bukti dan terbitkan keputusan internal lanjut atau tunda.

## Perilaku dan kontrak teknis

### Matriks dan pengukuran

Catat build, CPU, RAM, Ubuntu, revisi gateway, MAC, regional, profil sensor, versi pustaka, sumber paket, laju yang ditawarkan dan durasi. Catat uptime, persentil latensi ACK dan HTTP, RSS, CPU, penyimpanan, antrean puncak, paket gagal dan sesi yang dipulihkan. Tetapkan anggaran yang disepakati berdasarkan pengukuran v0.2 sebelum menguji. Jangan menyetel ambang sesudah melihat hasil. Gunakan log berkala yang dapat dilanjutkan tanpa menyimpan rahasia.

Pemisahan tingkat masalah berlaku untuk keputusan rilis. Masalah integritas sesi, kehilangan data tak terjelaskan, statistik keliru, kebocoran rahasia dan crash yang dapat diulang memblokir rilis. Kekurangan tampilan yang tidak memengaruhi interpretasi bisa ditunda dengan pemilik dan dampak terdokumentasi.

## Pekerjaan dan penerimaan

### V09-01 · Kandidat dan regresi

Simpan manifest revisi, versi skema, checksum dan kondisi awal. Jalankan regresi kontrak seluruh versi terdahulu.

- **Harus terbukti.** Satu laporan menautkan setiap ID terdahulu ke bukti atau menjelaskan mengapa pengujian ulang diperlukan.
- **Kasus batas atau kegagalan.** Jika kode berubah selama uji, pisahkan versi dan ulangi bukti terdampak. Jangan menggabungkan hasil dua binary sebagai satu.

### V09-02 · Gangguan terkendali

Uji pemutusan kontak, port sibuk, proses berhenti tiba-tiba, disk terbatas dan pembukaan ulang. Gunakan lingkungan sekali pakai.

- **Harus terbukti.** Pemulihan tidak menggandakan sampel. Status mencerminkan kesalahan. Rekonsiliasi frame yang telah dipersistenkan.
- **Kasus batas atau kegagalan.** Sesi dengan status keamanan tidak pasti tidak dilanjutkan. Data tak tersimpan dan pemulihan harus terlihat.

### V09-03 · Migrasi dan rollback

Cadangkan basis data uji. Migrasikan dari skema tertua yang didukung dan pulihkan ke direktori baru. Dokumentasikan urutan binary dan skema yang kompatibel.

- **Harus terbukti.** Bandingkan jumlah, relasi dan ringkasan sebelum serta sesudah. Uji penggunaan ulang sumber awal yang masih utuh.
- **Kasus batas atau kegagalan.** Cadangan usang tidak boleh menghidupkan kembali sesi radio aktif. Jika perlu lakukan join baru melalui prosedur resmi.

### V09-04 · Ketahanan 24 jam

Gunakan pengirim sintetis multi-EUI dan baca bersamaan. Catat waktu mulai, akhir, laju, ekspor berkala, sampel sumber daya serta restart terencana. Simpan status uji panjang tanpa memulai ulang di setiap sesi.

- **Harus terbukti.** Akumulasi sedikitnya 24 jam server benar-benar berjalan pada kandidat yang sama, tanpa crash tak terencana, pertumbuhan antrean tak terkendali atau selisih data tanpa penjelasan.
- **Kasus batas atau kegagalan.** Uji singkat tidak lulus kriteria ini. Jika belum selesai, simpan WAIT dengan waktu, ID proses atau lokasi hasil dan perintah pemeriksaan aman.

### V09-05 · Matriks lapangan

Tinjau bukti LAB v0.2, v0.4 dan v0.6 lalu uji kandidat dengan LG308 dan ESP32 di jaringan uji yang diizinkan. Bandingkan ChirpStack dan LoRaLab pada sesi terpisah.

- **Harus terbukti.** Tunjukkan join, uplink, hasil downlink dan DHT22 untuk profil fisik yang memenuhi syarat. Rekonsiliasi rekaman legacy secara terpisah.
- **Kasus batas atau kegagalan.** Jangan menjalankan dua pengendali downlink aktif pada perangkat yang sama. Kekurangan perangkat ditandai WAIT dengan alasan.

### V09-06 · Keputusan kandidat

Tinjau lisensi, dependensi, privasi, kemampuan instalasi RAM 4 GB, semua LAB dan laporan gangguan. Klasifikasikan masalah tersisa.

- **Harus terbukti.** Keputusan lanjut berisi checksum kandidat, bukti lengkap, batas dukungan dan nol masalah pemblokir.
- **Kasus batas atau kegagalan.** Jika uji wajib belum ada atau ada kegagalan pemblokir, nyatakan tunda dan kembalikan tugas yang bermasalah ke antrean.

## Penutupan versi

Bukti minimal meliputi laporan regresi, tren 24 jam, hasil pengembalian data, matriks fisik serta keputusan kandidat. Jangan membuat klaim lulus berdasarkan berkas kosong.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
