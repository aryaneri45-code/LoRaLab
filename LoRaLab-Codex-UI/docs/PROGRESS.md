# Daftar progres LoRaLab

Tabel ini menentukan pekerjaan berikutnya. Jangan mengubah status hanya berdasarkan versi paket. Jalankan `python3 tools/roadmap.py` dari akar. Edisi awal menempatkan v0.1 sebagai REF, kemudian V02-01 sebagai tugas pertama.

- Jenis REF untuk acuan, CORE untuk syarat lokal, LAB untuk bukti yang membutuhkan perangkat, operator atau rekaman eksternal.
- Status REF, TODO, DOING, PASS, FAIL atau WAIT. Kolom syarat berisi ID wajib PASS di dalam versi atau lintas versi. Tanda - berarti tanpa syarat tambahan selain urutan versi.
- Ubah hanya kolom status dan catatan untuk pekerjaan normal. Catatan WAIT dan FAIL wajib spesifik. Bukti disimpan di docs/evidence/ID.md dengan ID persis, misalnya V02-01.md. Tambahkan bukti aktual untuk setiap PASS, FAIL dan WAIT. Di bagian Keputusan gunakan status terkini sebagai kata pertama tanpa tanda baca, misalnya PASS setelah pengujian ulang. Pindahkan keputusan lama ke riwayat.
- Pemeriksa hanya memvalidasi struktur dan urutan. Periksa kebenaran bukti terhadap hasil nyata. Hindari karakter pipa di dalam sel.

## [v0.1 · Monitor Semtech UDP dan simulator](releases/v0.1/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V01-01 | REF | - | REF | Penerimaan UDP | - |
| V01-02 | REF | - | REF | Validasi radio | - |
| V01-03 | REF | - | REF | Simulasi lokal | - |
| V01-04 | REF | - | REF | Status antarmuka | - |

## [v0.2 · Riwayat gateway, SQLite dan dashboard](releases/v0.2/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V02-01 | CORE | - | PASS | Amankan kontrak lama | [Bukti integrasi UDP/HTTP dan Brave](evidence/V02-01.md) |
| V02-02 | CORE | V02-01 | PASS | Migrasi dan persistensi | [Bukti](evidence/V02-02.md) |
| V02-03 | CORE | V02-02 | PASS | Registrasi dan status | [Bukti](evidence/V02-03.md) |
| V02-04 | CORE | V02-02 | PASS | Riwayat dan ekspor | [Bukti](evidence/V02-04.md) |
| V02-05 | CORE | V02-03,V02-04 | PASS | Dashboard dan analitik | [Bukti](evidence/V02-05.md) |
| V02-06 | CORE | V02-02 | PASS | Kesehatan dan konfigurasi | [Bukti](evidence/V02-06.md) |
| V02-07 | CORE | V02-05,V02-06 | PASS | Uji beban dan pemulihan | [Bukti](evidence/V02-07.md) |
| V02-08 | LAB | V02-07 | PASS | Observasi LG308 | [Rekaman pasif dan pembanding ChirpStack](evidence/V02-08.md) |

## [v0.3 · Inspeksi frame LoRaWAN](releases/v0.3/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V03-01 | CORE | - | PASS | Pilih spesifikasi dan fixture | [Bukti](evidence/V03-01.md) |
| V03-02 | CORE | V03-01 | PASS | Parser aman terhadap panjang | [Bukti](evidence/V03-02.md) |
| V03-03 | CORE | V03-02 | PASS | Integrasi dan migrasi | [Bukti](evidence/V03-03.md) |
| V03-04 | CORE | V03-03 | PASS | Detail dan pencarian | [Bukti](evidence/V03-04.md) |
| V03-05 | CORE | V03-04 | PASS | Regresi lintas versi | [Bukti](evidence/V03-05.md) |

## [v0.4 · Network Server Class A dan aktivasi OTAA](releases/v0.4/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V04-01 | CORE | - | PASS | Profil dan mode | [Bukti](evidence/V04-01.md) |
| V04-02 | CORE | V04-01 | PASS | Registrasi dan join | [Bukti](evidence/V04-02.md) |
| V04-03 | CORE | V04-02 | PASS | Jendela RX dan transport | [Bukti](evidence/V04-03.md) |
| V04-04 | CORE | V04-02 | PASS | Validasi sesi tahan restart | [Bukti](evidence/V04-04.md) |
| V04-05 | CORE | V04-03,V04-04 | PASS | Deduplikasi dan konfirmasi | [Bukti](evidence/V04-05.md) |
| V04-06 | CORE | V04-05 | PASS | Konsol operasi | [Bukti](evidence/V04-06.md) |
| V04-07 | LAB | V04-06 | WAIT | Join nyata Dragino | [Menunggu uji ulang SX1276 dengan urutan Aurora V3 serta jalur radio yang diotorisasi](evidence/V04-07.md) |

## [v0.5 · Aplikasi, perangkat dan DHT22](releases/v0.5/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V05-01 | CORE | - | PASS | Binding historis | [Bukti](evidence/V05-01.md) |
| V05-02 | CORE | V05-01 | PASS | Pemisahan event | [Bukti](evidence/V05-02.md) |
| V05-03 | CORE | V05-02 | PASS | Decoder versi pertama | [Bukti](evidence/V05-03.md) |
| V05-04 | CORE | V05-03 | PASS | Tampilan dan histori | [Bukti](evidence/V05-04.md) |
| V05-05 | CORE | V05-04 | PASS | Revisi dan pemulihan | [Bukti](evidence/V05-05.md) |

## [v0.6 · Profil AES, SPECK dan ASCON](releases/v0.6/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V06-01 | CORE | - | TODO | Antarmuka profil | - |
| V06-02 | CORE | V06-01 | TODO | AES-128-GCM | - |
| V06-03 | CORE | V06-01 | TODO | SPECK-128/128 | - |
| V06-04 | CORE | V06-01 | TODO | ASCON-128 | - |
| V06-05 | CORE | V06-02,V06-03,V06-04 | TODO | Pengujian lintas modul | - |
| V06-06 | LAB | V06-05 | TODO | Validasi dengan perangkat | - |

## [v0.7 · Eksperimen dan pengukuran yang dapat diulang](releases/v0.7/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V07-01 | CORE | - | TODO | Rancangan dan snapshot | - |
| V07-02 | CORE | V07-01 | TODO | Transisi dan jeda | - |
| V07-03 | CORE | V07-02 | TODO | Kelayakan kandidat | - |
| V07-04 | CORE | V07-03 | TODO | Timer server | - |
| V07-05 | CORE | V07-03 | TODO | Impor ESP32 | - |
| V07-06 | CORE | V07-04,V07-05 | TODO | Penutupan dan reproduksi | - |

## [v0.8 · Analitik dan laporan penelitian](releases/v0.8/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V08-01 | CORE | - | TODO | Populasi dan filter | - |
| V08-02 | CORE | V08-01 | TODO | Statistik | - |
| V08-03 | CORE | V08-01 | TODO | PDR dan packet loss | - |
| V08-04 | CORE | V08-02,V08-03 | TODO | Grafik dan aksesibilitas | - |
| V08-05 | CORE | V08-04 | TODO | Ekspor dan audit | - |

## [v0.9 · Kandidat rilis dan pengujian ketahanan](releases/v0.9/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V09-01 | CORE | - | TODO | Kandidat dan regresi | - |
| V09-02 | CORE | V09-01 | TODO | Gangguan terkendali | - |
| V09-03 | CORE | V09-01 | TODO | Migrasi dan rollback | - |
| V09-04 | CORE | V09-02,V09-03 | TODO | Ketahanan 24 jam | - |
| V09-05 | LAB | V09-01 | TODO | Matriks lapangan | - |
| V09-06 | CORE | V09-02,V09-03,V09-04,V09-05,V02-08,V04-07,V06-06 | TODO | Keputusan kandidat | - |

## [v1.0 · Rilis stabil untuk laboratorium](releases/v1.0/prd.md)

| ID | Jenis | Syarat | Status | Pekerjaan | Catatan |
|---|---|---|---|---|---|
| V10-01 | CORE | - | TODO | Paket dan manifest | - |
| V10-02 | CORE | V10-01 | TODO | Instalasi mandiri | - |
| V10-03 | CORE | V10-01 | TODO | Kontrak dan panduan | - |
| V10-04 | CORE | V10-02,V10-03 | TODO | Operasi dan pencopotan | - |
| V10-05 | LAB | V10-04 | TODO | Penerimaan operator kedua | - |
| V10-06 | CORE | V10-04,V10-05 | TODO | Penilaian final | - |
