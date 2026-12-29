# v0.5 · Aplikasi, perangkat dan DHT22

[Sebelumnya](../v0.4/prd.md) · [Indeks](../../../prd.md) · [Progres](../../PROGRESS.md) · [Berikutnya](../v0.6/prd.md)

**Spesifikasi rencana · lihat progres untuk status implementasi**

## Hasil yang dicari

Peneliti bisa menelusuri satu nilai suhu atau kelembapan hingga event aplikasi, sesi dan penerimaan asalnya.

**Syarat masuk.** Tersedia kontrak event tervalidasi v0.4. Gunakan fixture plaintext di pengujian lokal sebelum v0.6.

**Di luar versi ini.** Memaksa pembacaan ciphertext sebagai sensor, pengukuran kinerja dan integrasi broker eksternal.

## Alur pengguna

1. Buat aplikasi LoRaWan dan pasangkan ESP32 uji dengan profil decoder DHT22.
2. Pilih satu pembacaan di grafik Sensor dan buka rincian event.
3. Periksa jumlah byte sensor, satuan, versi decoder, waktu dan asal data.

## Perilaku dan kontrak teknis

Gunakan tabel applications, device_bindings dengan periode berlaku, decoder_profiles berversi, app_events dan sensor_readings. Event harus memiliki event_id, logical_frame_id unik per pemrosesan aktif, session_id, device_id, application_id, profile_version, fport, fcnt, received_at dan decode_status. Peta historis tidak berubah ketika binding diedit. Referensi metadata tersedia melalui GET /api/v1/applications, /devices, /events dan /readings dengan paginasi.

**Acuan DHT22 dari tiga template.** FPort 1 digunakan untuk aplikasi. Setelah lapisan enkripsi aplikasi selesai, empat byte berisi suhu int16 bertanda dan RH uint16, big-endian, masing-masing dibagi 100. Contoh 0b86206c → 29,50 °C dan 83,00 persen RH. Contoh ff830000 → −1,25 °C dan 0,00 persen RH. Konfirmasi format firmware yang terpasang sebelum memakainya. Jangan simpan plaintext mentah secara bawaan.

## Pekerjaan dan penerimaan

### V05-01 · Binding historis

Buat, ganti dan arsipkan aplikasi. Satu perangkat memakai satu pemetaan efektif per waktu. Pemetaan historis tetap dapat dibaca.

- **Harus terbukti.** Setelah perangkat berpindah dari A ke B, event sebelum perpindahan masih muncul di A dan event baru di B.
- **Kasus batas atau kegagalan.** Tolak periode tumpang tindih. Perangkat tanpa pemetaan tidak masuk aplikasi lain secara otomatis.

### V05-02 · Pemisahan event

Hanya frame sah yang diteruskan. Bedakan FPort kosong, 0, 1 dan port aplikasi lain. Tunda payload yang masih memerlukan dekripsi.

- **Harus terbukti.** Ulangi event yang sama setelah restart. Hanya ada satu hasil aktif, dengan tautan ke seluruh observasi radio.
- **Kasus batas atau kegagalan.** FPort 0, data belum tervalidasi atau profil enkripsi belum tersedia tidak menghasilkan pembacaan palsu.

### V05-03 · Decoder versi pertama

Gunakan kontrak empat byte untuk profil DHT22 yang dipilih eksplisit. Berikan alasan kesalahan dan simpan satuan.

- **Harus terbukti.** Uji nilai positif, suhu negatif, 0 dan 100 persen RH, termasuk kedua contoh di atas.
- **Kasus batas atau kegagalan.** Panjang selain empat dan RH di atas 100 menghasilkan status gagal. Jangan melakukan clamp atau substitusi nol.

### V05-04 · Tampilan dan histori

Sediakan menu Aplikasi, Perangkat dan Sensor. Grafik, tabel dan ekspor memakai filter waktu dan ID yang sama. Riwayat harus menampilkan versi decoder.

- **Harus terbukti.** Telusuri satu sampel ke event, FCnt, sesi dan gateway. Uji halaman kedua dan ekspor dua aplikasi.
- **Kasus batas atau kegagalan.** Tidak ada hasil lintas aplikasi akibat filter yang tertinggal. Data tidak valid tampak sebagai celah grafik.

### V05-05 · Revisi dan pemulihan

Simpan hasil pemrosesan ulang sebagai revisi hanya jika input sah masih tersedia dari sumber yang diizinkan.

- **Harus terbukti.** Pergantian decoder tidak mengubah hasil historis secara diam-diam. Ekspor menyertakan versi pemrosesan.
- **Kasus batas atau kegagalan.** Ketika byte asal sudah dibuang, tampilkan alasan mengapa pemrosesan ulang tidak dapat dilakukan.

## Penutupan versi

Serahkan kontrak event, fixture byte yang dapat diuji ulang, contoh respons API dan bukti pemisahan dua aplikasi.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
