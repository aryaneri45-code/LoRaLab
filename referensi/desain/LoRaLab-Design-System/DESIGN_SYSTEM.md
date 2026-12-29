# LoRaLab UI · Sistem desain

**Edisi 01 · 28 Desember 2026 · LoRaLab Rust v0.1–v1.0**

[Galeri interaktif](design-system/preview.html) · [Resep komponen](design-system/KOMPONEN.md) · [Peta rilis](design-system/PETA.md) · [Uji penerimaan](design-system/QA.md)

## 1. Tujuan

Seorang peneliti di lapangan harus bisa membedakan gateway yang diam dari server yang terputus, melihat satuan tanpa menebak dan menelusuri angka agregat hingga ke sampel. Utamakan keterbacaan, asal data dan tindakan pemulihan. Satu tampilan menjawab satu pertanyaan utama.

Gunakan Monitor radio untuk memeriksa penerimaan, Eksperimen untuk mengendalikan sesi dan Laporan untuk meninjau bukti. Semua angka dalam galeri adalah simulasi. Galeri berfungsi tanpa internet dan tidak menyimpan perubahan formulir. Sumber Rust v0.1 tetap menggunakan dashboard asli sampai tugas UI versi aktif dikerjakan.

## 2. Sumber acuan

| Berkas | Fungsi |
|---|---|
| [tokens.css](design-system/tokens.css) | Nilai utama untuk tema, warna, jenis huruf, jarak dan radius |
| [tokens.json](design-system/tokens.json) | Salinan untuk alat desain. Buat ulang dengan verify.py --sync |
| [components.css](design-system/components.css) | Kelas UI bersama. Muat setelah tokens.css dan letakkan kelas ll pada body |
| [Ikon](design-system/icons/sprite.svg) | Simbol ll-* beserta [logo lokal](design-system/icons/loralab.svg) |
| [preview.html](design-system/preview.html) | Contoh interaksi dengan data fiktif. Buka langsung di browser |
| [showcase.js](design-system/showcase.js) dan [showcase.css](design-system/showcase.css) | Navigasi dan visualisasi khusus galeri. Pisahkan dari jalur data aplikasi |

PRD dan kontrak data mengatur makna, kewenangan dan ruang lingkup fitur. Dokumen ini mengatur tampilan dan interaksi. Gunakan ID di PETA.md saat menghubungkan perubahan ke tugas yang benar. Jangan mengubah progres hanya karena visual tersedia.

## 3. Identitas dan warna

Logo berupa antena dengan dua lengkung radio pada bidang mint. Gunakan ukuran 36–40 px di sidebar dan minimal 24 px pada kontrol kecil. Sisakan 8 px ruang kosong. Tulis nama produk **LoRaLab**. Pisahkan nomor edisi desain dari nomor versi server yang diperoleh dari build.

| Peran dan token | Terang | Gelap | Pemakaian |
|---|---|---|---|
| --ll-bg | #F3F6F6 | #0D1B1E | Halaman |
| --ll-surface | #FFFFFF | #15282C | Panel, tabel, dialog |
| --ll-ink | #152E33 | #F0F7F7 | Judul dan angka |
| --ll-muted | #566B71 | #AFC3C7 | Satuan dan penjelasan |
| --ll-accent | #006B59 | #71E5BE | Aksi utama dan tautan |
| --ll-focus | #245BD0 | #91BCFF | Cincin fokus 3 px |
| --ll-good | #07674D | #84EDBD | Sukses yang telah dikonfirmasi |
| --ll-info | #2356A6 | #A8CAFF | Informasi |
| --ll-warn | #874600 | #FFCF7A | Simulasi, keterlambatan, perlu perhatian |
| --ll-bad | #AF243A | #FFACB8 | Kesalahan dan penolakan |

Pasangkan warna status dengan token latar berakhiran -bg, ikon dan teks. Gunakan --ll-on-accent pada tombol utama. --ll-border untuk pemisah dekoratif, --ll-control-line untuk batas kontrol. Warna seri SF7–SF12 menandai kategori data. Tulis SF sebagai teks walaupun ada penanda warna.

Tema awal terang. Tema gelap memakai atribut data-theme="dark" di elemen html. Pada aplikasi produksi, pilihan eksplisit pengguna didahulukan dan dapat disimpan lokal. Jangan menyimpan ID perangkat, payload, atau rahasia dalam preferensi.

## 4. Tipografi dan angka

Gunakan Manrope untuk teks serta JetBrains Mono untuk ID, EUI, hex, nilai tabel, jam dan angka ringkasan. Font Latin lokal dan lisensi ada di folder fonts. Pertahankan lisensi saat mendistribusikan font.

| Tingkat | Ukuran | Bobot | Contoh |
|---|---|---|---|
| H1 | 30 px, 25 px pada ponsel | 800 | Monitor radio |
| Nilai utama | 28 px, 22 px pada ponsel | 650 | −77,5 dBm |
| H2 | 17 px | 800 | Kualitas sinyal |
| Isi | 14 px | 550 | Penjelasan dan instruksi |
| Kontrol dan tabel | 13 px | 500–730 | Nilai per paket dan tombol |
| Keterangan | 12 px | 550–680 | Satuan, zona waktu, sampel |

Gunakan id-ID di layar. Angka desimal memakai koma. Simpan nilai mentah pada API. CSV yang memakai pemisah koma menggunakan titik desimal dan header bersatuan. EUI adalah teks 16 digit, termasuk nol di depan. Tampilkan 0 bila benar-benar nol, tanda pisah panjang untuk nilai kosong, dan alasan di rincian. Aksi salin harus menyalin nilai penuh.

## 5. Tata letak responsif

Gunakan skala 4, 8, 12, 16, 20, 24, 32 dan 40 px. Jarak antarkartu 12–16 px, padding panel 16–20 px. Radius kecil 7, kontrol 11 dan panel 16 px. Simpan bayangan besar untuk dialog.

| Lebar viewport | Aturan |
|---|---|
| ≥ 1211 px | Sidebar 224 px, padding konten 32 px, empat metrik satu baris dan dua panel grafik. Uji utama 1366 × 768. |
| 1051–1210 px | Sidebar 200 px dan padding 22 px. Pertahankan satuan dan label penting. |
| 821–1050 px | Sidebar menjadi menu yang dapat ditutup. Grafik tetap berdampingan. |
| 761–820 px | Dua metrik per baris, grafik ditumpuk. |
| ≤ 760 px | Formulir satu kolom, padding 12–14 px, tindakan dapat turun baris. Tabel menggulir dalam panel. |
| ≤ 365 px | Sembunyikan grafik mini dekoratif. Legenda berada di bawah grafik lingkaran. |

Menu seluler mengembalikan fokus ke pembuka saat ditutup. Escape menutup lapisan teratas. Setelah pindah halaman, fokus menuju judul atau main. Jangan mengubah fokus saat data diperbarui.

## 6. Tata bahasa status

| Lapisan | Kondisi | Respons |
|---|---|---|
| Dashboard HTTP | Memuat, terhubung, terputus | “Dashboard terputus. Data terakhir pukul 16.58 WIB.” Pertahankan data dan sediakan Coba lagi. |
| Gateway | Belum terlihat, online, offline | “Gateway terakhir terdeteksi 2 menit lalu.” Pisahkan kontak UDP dari radio terakhir. |
| Penyimpanan | Tersimpan, mengantre, gagal | “3 penerimaan belum tersimpan.” Jangan menyatakan ekspor lengkap. |
| Radio dan MAC | CRC OK, gagal, tanpa CRC atau tidak diketahui | “CRC OK · MIC belum diperiksa.” Tampilkan status parser dan autentikasi secara terpisah. |
| Asal data | Simulasi, replay, eksternal | Label tetap terlihat, ekspor memuat sumber. Trafik eksternal belum tentu terverifikasi. |
| Eksperimen | Draf, berjalan, dijeda, terinterupsi, dihentikan, selesai | Kunci nilai setelah mulai. Tampilkan sebab penghentian. |
| Sampel | Diterima, ditolak, tertunda | Tampilkan SF target, aktual dan alasan. Simpan kode teknis di detail. |

Gunakan pesan sebaris untuk validasi, banner bertahan untuk potensi kehilangan data, notifikasi singkat untuk aksi yang berhasil dan dialog untuk keputusan berdampak tinggi.

## 7. Visualisasi penelitian

1. Tampilkan metrik bersama unit, waktu dan N. Di galeri, rerata RSSI dan SNR memakai seluruh observasi terfilter, termasuk CRC gagal. Semua contoh memiliki hasil CRC. Kartu menunjukkan jumlah penerimaan dan proporsi CRC per 10 menit, serta hingga 16 observasi terakhir untuk sinyal.
2. RSSI dan SNR memiliki pilihan terpisah. Tentukan domain dari data nyata saat diintegrasikan. Jangan memotong nilai di luar contoh. Beri celah bila observasi hilang. Grafik mini kartu hanya untuk orientasi.
3. Distribusi SF memakai urutan SF7 sampai SF12, jumlah dan persentase. Bila N nol, tampilkan keadaan kosong. Untuk cetak monokrom gunakan batang berlabel dan tabel.
4. Pisahkan enkripsi, dekripsi, heap bebas, heap minimum dan sisa stack. Satu batch 100 iterasi untuk satu paket tetap satu sampel paket. Cantumkan runtime, cakupan timer dan versi algoritma. PDR kosong bila jumlah kiriman belum terbukti.
5. Grafik, tabel dan ekspor memakai satu snapshot. Nilai tooltip harus dapat diakses melalui tabel. Hindari penggabungan sumbu dengan satuan berbeda.

## 8. Kualitas dan efisiensi

- Target kontras minimal 4,5 banding 1 untuk teks normal dan 3 banding 1 untuk indikator penting. Sediakan fokus terlihat, label eksplisit dan navigasi keyboard.
- Untuk laptop 4 GB, gunakan aset lokal dan SVG. Perbarui komponen yang berubah saja. Batasi riwayat langsung pada 100 baris. Pisahkan rendering dari pengukuran server.
- Hormati prefers-reduced-motion. Hindari animasi terus-menerus. Gunakan pengumuman pembaca layar untuk perubahan bermakna saja.
- Tampilkan string jaringan sebagai teks. Jangan menyalin interpolasi innerHTML khusus data tetap galeri ke jalur data tidak tepercaya. Jangan menampilkan kunci.
- Tinjau [QA.md](design-system/QA.md) sebelum memberi PASS untuk ID yang mengubah UI.
