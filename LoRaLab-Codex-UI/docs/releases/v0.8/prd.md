# v0.8 · Analitik dan laporan penelitian

[Sebelumnya](../v0.7/prd.md) · [Indeks](../../../prd.md) · [Progres](../../PROGRESS.md) · [Berikutnya](../v0.9/prd.md)

**Spesifikasi rencana · lihat progres untuk status implementasi**

## Hasil yang dicari

Peneliti dapat menghitung ulang setiap nilai dalam tabel atau grafik dari baris sampel dan aturan pengelompokan yang diekspor.

**Syarat masuk.** Tersedia run v0.7, unit pengamatan, alasan penolakan dan identitas lingkungan.

**Di luar versi ini.** Peringkat universal algoritma, penyimpulan keamanan dari waktu, uji inferensial tanpa rancangan statistik, PDF serta DOCX otomatis.

## Alur pengguna

1. Pilih run dan kelompok pembanding yang setara.
2. Periksa ukuran sampel, data hilang dan catatan metode sebelum membuka grafik.
3. Ekspor CSV, XLSX dan PNG dari snapshot yang sama lalu telusuri satu nilai sampai ke ID sumber.

## Perilaku dan kontrak teknis

### Perhitungan yang dikunci

Satu pengamatan waktu = satu hasil per paket, bukan satu iterasi internal. Agregasi per metrik menggunakan nilai sah berhingga, N, minimum, maksimum, rerata aritmetika, median dan simpangan baku sampel dengan pembagi n−1. N=0 menghasilkan nilai kosong, N=1 menghasilkan simpangan baku kosong. Jangan membulatkan sebelum agregasi. Sajikan µs, byte, dBm, dB dan persen sesuai metrik.

Perbandingan dikelompokkan berdasarkan algoritma serta versi, perangkat, perangkat lunak, build, CPU, lingkungan server, lokasi pengukuran, profil timer, ukuran data sensor, SF aktual, jarak dan kondisi. Variasikan hanya faktor yang dipilih. Tampilkan peringatan ketika metadata tidak setara.

### Kontrak laporan

Simpan report_id, versi aturan, snapshot_id, rentang UTC, kelompok, filter, waktu pembuatan dan jumlah valid tiap metrik. Sediakan GET /api/v1/reports/{id} dan unduhan berformat jelas. Workbook berisi Metadata, Sampel, Penolakan, Ringkasan dan Kualitas Radio. Angka disimpan sebagai angka. Log dan identitas sensitif tidak disisipkan.

## Pekerjaan dan penerimaan

### V08-01 · Populasi dan filter

Pisahkan simulasi, data fisik dan impor historis. Tampilkan jumlah kandidat, ditolak, sah dan hilang per metrik.

- **Harus terbukti.** Filter satu kombinasi dari campuran SF dan kondisi. Tabel rinci menghasilkan N yang sama dengan grafik dan ekspor.
- **Kasus batas atau kegagalan.** Jangan menggabungkan Node.js dan Rust atau timer yang cakupannya berbeda tanpa penjelasan eksplisit per seri.

### V08-02 · Statistik

Uji perhitungan langsung terhadap data acuan independen, termasuk median genap dan kosong.

- **Harus terbukti.** Untuk 1, 2, 3 µs hasil rerata 2, median 2 dan simpangan baku 1. Untuk 1, 3, 5, 9 median 4.
- **Kasus batas atau kegagalan.** Null tidak dihitung sebagai nol. Nilai tidak berhingga ditolak. Periksa N=0 dan N=1.

### V08-03 · PDR dan packet loss

Gunakan daftar pengiriman yang benar-benar terjadi dan ID transmisi yang bisa dicocokkan pada periode sama. Nyatakan unit frame unik atau percobaan, pertahankan unit penyebut. Loss = 100 − PDR.

- **Harus terbukti.** Sepuluh kiriman unik, delapan ID diterima dan dua salinan tambahan menghasilkan 80 persen PDR dan 20 persen loss.
- **Kasus batas atau kegagalan.** Tanpa penyebut, ID ambigu atau penyebut nol, hasil tidak tersedia. Penolakan SF untuk benchmark tidak otomatis berarti hilang di radio.

### V08-04 · Grafik dan aksesibilitas

Sediakan grafik waktu enkripsi, waktu dekripsi, heap bebas, heap minimum dan sisa stack, serta RSSI, SNR dan overhead. Labeli kondisi, N, satuan dan makna galat.

- **Harus terbukti.** Setiap titik memiliki tabel padanan dan dapat ditelusuri ke sampel. Grafik PNG dapat dibaca saat dicetak tanpa warna.
- **Kasus batas atau kegagalan.** Jangan menggambar garis melintasi data kosong atau menyatukan skala waktu dan memori. Uji label panjang.

### V08-05 · Ekspor dan audit

Ekspor CSV UTF-8, XLSX dan PNG dari snapshot beku. Sertakan versi skema dan alasan eksklusi. Hindari pemuatan seluruh dataset ke RAM.

- **Harus terbukti.** Buka workbook di LibreOffice atau pembaca lain yang dicatat. Hitung ulang statistik dan validasi tipe angka, batas halaman dan jumlah baris.
- **Kasus batas atau kegagalan.** Ekspor yang gagal tidak dilabeli selesai. Cegah teks tak tepercaya dievaluasi sebagai formula. Kasus tanpa data menghasilkan tabel kosong berheader.

## Penutupan versi

Serahkan dataset kecil beserta hasil manual, workbook dan grafik contoh berlabel simulasi. Sertakan langkah mereproduksi laporan dari snapshot.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
