# v0.3 · Inspeksi frame LoRaWAN

[Sebelumnya](../v0.2/prd.md) · [Indeks](../../../prd.md) · [Progres](../../PROGRESS.md) · [Berikutnya](../v0.4/prd.md)

**Spesifikasi rencana · lihat progres untuk status implementasi**

## Hasil yang dicari

Dari satu penerimaan, peneliti dapat mengetahui jenis frame dan alasan data belum dapat diproses, tanpa menyimpulkan keaslian dari CRC.

**Syarat masuk.** Tersedia ID penerimaan, jalur byte rxpk sebelum dibuang dan migrasi SQLite v0.2.

**Di luar versi ini.** Belum melakukan verifikasi MIC, rekonstruksi sesi, dekripsi atau join.

## Alur pengguna

1. Buka Paket langsung dan pilih satu baris.
2. Bandingkan informasi radio dengan panel LoRaWAN.
3. Pilih status parser tertentu di Riwayat dan cocokkan CSV.

## Perilaku dan kontrak teknis

Parser harus berupa fungsi murni dengan masukan byte terbatas. Pisahkan validitas transport, CRC radio, struktur MAC dan MIC. Gunakan profil LoRaWAN 1.0.x sesuai spesifikasi yang dipilih. Serahkan interpretasi data sesi kepada v0.4.

| Jenis | Kolom yang boleh disimpulkan |
|---|---|
| JoinRequest | identitas sesuai versi dan nilai nonce sesuai format, tanpa menulis rahasia ke log |
| UnconfirmedDataUp dan ConfirmedDataUp | MType, Major, DevAddr, FCtrl, FCnt16, panjang FOpts dan FPort opsional |
| Jenis lain | jenis jika terbaca dan alasan tidak didukung |
| Riwayat pra-parser | unavailable, tanpa mengarang byte |

Tambahkan frame_metadata dengan reception_id unik, parser_version, parse_status, mtype, dev_addr, fcnt16, fport, mic_status serta alasan kesalahan. Data numerik tak terbaca tetap null. Rincian GET /api/v1/receptions/{id} mempertahankan metadata radio walau parser gagal.

## Pekerjaan dan penerimaan

### V03-01 · Pilih spesifikasi dan fixture

Catat revisi dokumen acuan, asal byte sintetis, representasi EUI dan DevAddr serta hasil yang diperoleh secara independen.

- **Harus terbukti.** Sediakan contoh join, uplink terkonfirmasi dan tanpa konfirmasi, serta pesan tanpa FPort.
- **Kasus batas atau kegagalan.** Gunakan juga FOpts terpotong, tipe belum didukung, data kosong dan simulator empat byte.

### V03-02 · Parser aman terhadap panjang

Uraikan hanya bidang yang tersedia. Pisahkan ok, malformed, unsupported dan unavailable. Hindari panic dan akses di luar batas.

- **Harus terbukti.** Cocokkan nilai seluruh bidang dengan fixture, termasuk urutan byte dan FCnt16 maksimum.
- **Kasus batas atau kegagalan.** Uji semua prefix terpotong dari fixture. Tidak ada crash atau klaim penghitung penuh dari 16 bit.

### V03-03 · Integrasi dan migrasi

Proses data di memori, simpan metadata dan versi parser, lalu lepaskan byte. ACK UDP tidak menunggu interpretasi MAC.

- **Harus terbukti.** Pada kumpulan campuran, jumlah penerimaan tetap sama dengan v0.2. Data lama ditandai unavailable. Migrasi kedua tidak mengubah jumlah.
- **Kasus batas atau kegagalan.** Parser gagal tidak menghapus penerimaan atau mengubah MIC menjadi sah. Periksa database dan log bebas byte mentah.

### V03-04 · Detail dan pencarian

Tambahkan panel radio dan MAC, filter mtype dan parse_status, serta pilihan kolom CSV tambahan.

- **Harus terbukti.** Untuk filter JoinRequest, jumlah rincian, API dan CSV identik. Tampilkan MIC belum diperiksa.
- **Kasus batas atau kegagalan.** Untuk riwayat lama tampilkan penjelasan mengapa penguraian ulang tidak tersedia. ID tidak dikenal memberi 404.

### V03-05 · Regresi lintas versi

Jalankan ulang monitor v0.1, riwayat terfilter dan beban campuran v0.2.

- **Harus terbukti.** Simulator tetap menambah dua baris radio bahkan saat muatan tidak dapat diurai sebagai LoRaWAN.
- **Kasus batas atau kegagalan.** Uji koneksi ulang ketika ada frame rusak. Dashboard tidak berhenti memperbarui baris berikutnya.

## Penutupan versi

Lampirkan matriks byte acuan terhadap hasil parser, daftar dukungan versi, tes batas dan hasil migrasi. Berikan kontrak byte sementara untuk validasi v0.4.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
