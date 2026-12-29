# v0.4 · Network Server Class A dan aktivasi OTAA

[Sebelumnya](../v0.3/prd.md) · [Indeks](../../../prd.md) · [Progres](../../PROGRESS.md) · [Berikutnya](../v0.5/prd.md)

**Spesifikasi rencana · lihat progres untuk status implementasi**

## Hasil yang dicari

Operator dapat menghubungkan satu ESP32 uji, membedakan tahap join dan menerima satu event untuk satu uplink logis walaupun beberapa gateway mendengarnya.

**Syarat masuk.** Parser dan metadata tersedia. Tentukan versi MAC, revisi regional, varian AS923, kanal, RX1 dan RX2 dari konfigurasi terverifikasi. Gunakan profil sintetis terdokumentasi untuk tes lokal.

**Di luar versi ini.** ABP, roaming, kelas B/C, ADR adaptif, sertifikasi dan migrasi jaringan produksi.

## Alur pengguna

1. Buat profil perangkat uji dengan identitas dan referensi rahasia.
2. Pilih mode uji terisolasi dan amati JoinRequest, penjadwalan, TX_ACK serta uplink tervalidasi pertama.
3. Periksa riwayat sesi serta asal pengamatan dari setiap gateway.

## Perilaku dan kontrak teknis

Pisahkan mode monitor bawaan, uji lokal dengan pengirim tiruan, dan server radio aktif. Mode monitor tidak boleh membuat sesi atau mengirim downlink LoRaWAN. Gunakan pustaka standar yang dipelihara untuk validasi dan pemrosesan LoRaWAN. Jangan mengembangkan algoritma kriptografi sendiri.

| Objek | Ketentuan |
|---|---|
| device_profile | MAC, revisi regional, frekuensi sah, parameter RX, sumber verifikasi |
| device | DevEUI unik, identitas join sesuai versi, profile_id, referensi kunci, status aktif |
| network_session | identitas sesi unik, DevAddr, penghitung persisten, referensi kunci sesi dan waktu aktivasi |
| logical_frame | kaitkan ke sesi dan banyak reception_id, simpan status keputusan |
| downlink_attempt | gateway, jendela, waktu target, status TX_ACK, penyebab gagal |

Modelkan terdeteksi → diterima untuk diproses → dijadwalkan → hasil transmisi gateway → sesi terbukti melalui uplink yang lolos validasi. Tampilkan kegagalan dan tenggat terpisah. Gunakan transaksi tahan restart dan jalur pemulihan yang tidak mengaktifkan sesi usang.

## Pekerjaan dan penerimaan

### V04-01 · Profil dan mode

Validasi seluruh parameter yang diperlukan sebelum mengizinkan mode aktif. Gunakan rute dan pengirim uji lokal yang tidak berhubungan dengan radio nyata.

- **Harus terbukti.** Mode monitor tetap bekerja dengan profil kosong. Pengujian aktif memakai gateway tiruan yang terdaftar.
- **Kasus batas atau kegagalan.** Profil kosong, perangkat diarsipkan, atau gateway di luar daftar izin tidak mengirim downlink.

### V04-02 · Registrasi dan join

Gunakan fixture uji standar dan kredensial sintetis. Persistensikan status permintaan dan persyaratan nonce sesuai versi.

- **Harus terbukti.** Fixture join sah menghasilkan tepat satu keputusan terjadwal dan referensi sesi yang dapat diaudit.
- **Kasus batas atau kegagalan.** Identitas tidak dikenal atau MIC invalid tidak menciptakan sesi. Tidak ada materi kunci dalam pesan kesalahan.

### V04-03 · Jendela RX dan transport

Gunakan waktu konsentrator, pemetaan RX dan batas regional terverifikasi. Kaitkan rute PULL_DATA, PULL_RESP dan TX_ACK. Sediakan jam tiruan.

- **Harus terbukti.** Uji jendela pertama, cadangan menurut profil, rollover timestamp dan kecocokan token tanpa perangkat.
- **Kasus batas atau kegagalan.** Rute hilang, terlambat atau TX_ACK gagal menghasilkan status eksplisit. Tidak boleh mengklaim join hanya berdasarkan status transmisi.

### V04-04 · Validasi sesi tahan restart

Periksa MIC dan kelanjutan penghitung melalui implementasi standar. Pertahankan state uplink dan downlink secara konsisten.

- **Harus terbukti.** Uplink yang diizinkan sebelum dan sesudah restart dipetakan ke sesi yang benar. Jalankan juga skenario sesi baru.
- **Kasus batas atau kegagalan.** Jika penghitung tak dapat dipastikan atau persistensi gagal, hentikan sesi terkait. Uplink invalid tidak mencapai aplikasi.

### V04-05 · Deduplikasi dan konfirmasi

Kaitkan penerimaan ganda ke satu event logis. Bedakan transmisi ulang sah dan pengiriman baru. Tangani kewajiban konfirmasi Class A sesuai profil.

- **Harus terbukti.** Dua gateway sintetis menghasilkan dua observasi, satu event dan satu keputusan downlink yang benar.
- **Kasus batas atau kegagalan.** DevAddr sama pada sesi berbeda tidak membuat data tercampur. Jangan menunda penjadwalan melewati jendela karena menunggu duplikat.

### V04-06 · Konsol operasi

Sediakan rincian perangkat, urutan join, sesi dan kegagalan dengan ID korelasi tanpa rahasia. Sediakan instruksi pengembalian ke monitor.

- **Harus terbukti.** Uji end-to-end lokal dari join sintetis hingga tiga uplink, restart dan pengembalian ke monitor.
- **Kasus batas atau kegagalan.** Simulasi selalu ditandai dan hasilnya tidak menjadi konfirmasi fisik.

### V04-07 · Join nyata Dragino

Gunakan waktu uji yang diotorisasi, konfigurasi terisolasi dan rencana pemulihan. Catat versi firmware, profil serta EUI disamarkan.

- **Harus terbukti.** Catat EV_JOINED ESP32, hasil downlink dan tiga uplink tervalidasi, lalu pastikan operasi sebelumnya pulih.
- **Kasus batas atau kegagalan.** Jika jalur perangkat belum ada, WAIT. Jika join telah dicoba namun gagal, FAIL dengan tahap terakhir yang teramati.

## Penutupan versi

Lampirkan diagram status, matriks profil, bukti restart dan bukti pengembalian layanan. Mode aktif masih eksperimental selama verifikasi lapangan tertunda.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
