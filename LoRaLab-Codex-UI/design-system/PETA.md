# Peta penerapan desain per versi

ID merujuk proyek LoRaLab Rust. Terapkan pola sesuai lingkup PRD dan status pekerjaan aktual.

| Versi | Layar | Perilaku wajib | ID terkait |
|---|---|---|---|
| v0.1 | Monitor radio | Tampilkan hitungan sesi, kontak terakhir dan 100 baris terbaru. Pisahkan terputusnya dashboard dari status gateway. | V01-03 V01-04 |
| v0.2 | Gateway dan riwayat | Ringkasan memakai filter dan waktu yang sama untuk grafik, tabel dan CSV. Bedakan asal simulasi, arsip dan trafik eksternal. EUI tetap 16 karakter. | V02-03 V02-04 V02-05 V02-06 |
| v0.3 | Inspeksi frame | Bagi detail menjadi Radio dan LoRaWAN. Tampilkan status parser, CRC dan MIC secara terpisah. Gunakan tanda pisah untuk nilai yang tidak tersedia. | V03-04 |
| v0.4 | Jaringan dan OTAA | Tampilkan urutan join, tahap terakhir, waktu, status transmisi dan alasan kegagalan. Mode radio aktif memerlukan penanda permanen. Jangan tampilkan kunci. | V04-03 V04-06 |
| v0.5 | Perangkat dan sensor | Gunakan grafik suhu dan RH dengan unit terpisah. Panel detail menghubungkan satu pembacaan ke versi decoder dan event asal. | V05-04 |
| v0.6 | Profil enkripsi | Tampilkan versi algoritma, status autentikasi dan bagian payload. Tandai profil khusus lab. Jangan memberi label terautentikasi hanya dari CRC atau MIC jaringan. | V06-01 V06-05 |
| v0.7 | Eksperimen | Kunci konfigurasi saat berjalan. Bedakan SF target dan aktual, alasan penolakan, jumlah paket serta jumlah iterasi. Dialog konfirmasi hanya untuk penghentian. | V07-01 V07-02 V07-03 V07-06 |
| v0.8 | Laporan | Gunakan snapshot yang sama untuk semua format. Tampilkan N dan satuan per metrik. Sediakan tabel angka dan grafik cetak dengan simbol berbeda. | V08-04 V08-05 |
| v0.9 | Ketahanan | Tunjukkan durasi aktual, sumber beban, tren sumber daya dan temuan pemblokir. Pisahkan hasil yang belum diuji dari hasil gagal. | V09-04 V09-06 |
| v1.0 | Operasi mandiri | Berikan versi terpasang, status layanan, lokasi penyimpanan dan langkah pemulihan yang dapat diverifikasi. Jangan mengklaim siap sebelum bukti lengkap. | V10-02 V10-04 V10-05 |
