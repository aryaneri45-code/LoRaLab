# Pemeriksaan UI per ID

Catat hasil di berkas bukti tugas terkait. Untuk pengecualian, jelaskan mengapa skenario tidak relevan bagi ID tersebut.

## Sebelum integrasi

- Jalankan `python3 design-system/verify.py` dari akar proyek. Jika mengubah token, perbarui CSS, dokumentasi dan galeri lalu jalankan pemeriksa dengan --sync untuk membuat ulang JSON. Jalankan ulang tanpa opsi.
- Buka preview.html secara lokal. Pastikan tidak memerlukan internet. Periksa kedua tema, menu sempit, angka negatif, label panjang dan filter kosong.
- Tinjau [peta versi](PETA.md). Semua ID terkait harus tersedia di tabel progres aktif.

## Setelah integrasi ke server

| Kondisi uji | Hasil yang diharapkan |
|---|---|
| 1366 × 768 dan 390 × 844 | Tindakan utama terbaca. Hanya panel tabel yang dapat bergulir horizontal. |
| Lebar 320 px dan zoom 200 persen | Formulir turun baris. Dialog dapat ditutup. Label tidak menutupi nilai. |
| Terang dan gelap | Ikon atau teks membedakan status. Fokus terlihat. Nilai dan filter tidak hilang. |
| Tab, Shift+Tab, Enter, Escape | Urutan logis, aksi dapat dicapai, menu dan dialog dapat ditutup, fokus kembali. |
| Koneksi awal, kosong, terputus | Pesan sesuai lapisan. Nilai terakhir dilabeli dengan waktu. Nilai kosong tidak menjadi nol. |
| Restart dengan jumlah yang sama | Tabel berubah sesuai ID sesi. Baris lama tidak tercampur dengan sesi baru. |
| SF7, SF12, SF hilang, CRC gagal | Grafik, N, rincian dan CSV cocok dengan populasi filter yang sama. |
| EUI nol awal dan huruf besar | EUI dipertahankan sebagai teks. Kesalahan memberi petunjuk perbaikan. |
| Nama berupa teks panjang atau markup | Tidak mengeksekusi markup. Tidak memotong ID yang disalin. |
| Eksperimen dijeda atau dihentikan | Perintah sesuai status dan konfirmasi jelas. Simulasi tidak mengubah perangkat. |
| Laporan dan pencetakan | Angka bisa diverifikasi melalui tabel. Bentuk dan label tetap membedakan seri dalam monokrom. |

## Bukti

Catat ID, browser, viewport, tema, data uji, langkah, hasil harapan, hasil aktual, galat konsol dan lokasi bukti yang sudah dibersihkan. Simpan pemeriksaan galeri terpisah dari bukti fitur produksi. Pemeriksa statis hanya membandingkan pasangan warna terpilih, struktur token, font dan pemetaan. Pengujian aksesibilitas menyeluruh tetap memerlukan interaksi pengguna dan teknologi bantu.
