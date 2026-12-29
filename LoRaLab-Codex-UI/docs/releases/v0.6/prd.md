# v0.6 · Profil AES, SPECK dan ASCON

[Sebelumnya](../v0.5/prd.md) · [Indeks](../../../prd.md) · [Progres](../../PROGRESS.md) · [Berikutnya](../v0.7/prd.md)

**Spesifikasi rencana · lihat progres untuk status implementasi**

## Hasil yang dicari

Peneliti dapat mencocokkan muatan aplikasi ESP32 dengan hasil server dan mengetahui dukungan autentikasi setiap profil.

**Syarat masuk.** Gunakan decoder v0.5 dan referensi [profil firmware](../../FIRMWARE.md). Konfirmasi varian, pustaka dan versi firmware yang akan diperbandingkan.

**Di luar versi ini.** Menulis primitif kriptografi baru, mengubah kunci operasional, memaksa profil lama menjadi mode normal, atau menyimpulkan algoritma paling cepat.

## Alur pengguna

1. Pilih profil dan versi secara eksplisit pada perangkat uji.
2. Terima event sah, periksa hasil autentikasi aplikasi, ukuran bagian yang dikirim dan hasil sensor.
3. Bandingkan nilai dengan fixture referensi dan keluarkan data yang tidak memenuhi syarat.

## Perilaku dan kontrak teknis

Kontrak modul meliputi profil berversi, referensi rahasia, format byte, panjang, AAD jika ada, asal nonce, ciphertext, tag, hasil validasi dan alasan kegagalan. Status MIC LoRaWAN, autentikasi aplikasi dan dekode sensor adalah tiga nilai independen. Gunakan pustaka yang cocok dengan varian aktual serta data uji terotorisasi. Di mode operasional tolak profil yang hanya diizinkan untuk laboratorium.

Gunakan GET /api/v1/crypto-profiles untuk metadata publik tanpa kunci. Event mencatat profile_id, profile_version, implementation_version, app_auth, sensor_bytes, plaintext_bytes, padding_bytes, ciphertext_bytes, transmitted_nonce_bytes, transmitted_tag_bytes, other_wire_bytes, wire_bytes. Hindari pencatatan data sensitif dalam pesan gagal. Pemrosesan berada di memori dan hasilnya ditautkan ke event.

## Pekerjaan dan penerimaan

### V06-01 · Antarmuka profil

Pilih tepat satu profil dari pemetaan tepercaya pada waktu penerimaan. Pisahkan fixture, lab terbatas dan operasional. Simpan identitas implementasi.

- **Harus terbukti.** Tiga profil sintetis memiliki hasil yang dapat dipetakan tanpa mencoba kunci atau algoritma secara bergantian.
- **Kasus batas atau kegagalan.** Profil tidak dikenal, FPort tidak cocok atau referensi rahasia hilang menghentikan jalur ke decoder.

### V06-02 · AES-128-GCM

Dukung verifikasi kompatibilitas fixture historis 20 byte dalam lingkungan pengujian tertutup. Perlakukan profil operasional dengan nonce unik sebagai format berversi lain yang memerlukan dukungan firmware.

- **Harus terbukti.** Fixture sah dengan kunci uji mengembalikan empat byte yang diharapkan, format lama tetap tidak tersedia untuk pengiriman baru.
- **Kasus batas atau kegagalan.** Ketidakcocokan tag menghasilkan status autentikasi gagal tanpa hasil sensor. Jangan mengaktifkan nonce statis berulang.

### V06-03 · SPECK-128/128

Periksa kompatibilitas implementasi blok 16 byte dan padding nol pada fixture. Tampilkan tanpa autentikasi aplikasi, hanya lab.

- **Harus terbukti.** Hasil yang cocok memberi empat byte sensor dan 12 byte padding. Status tetap tanpa autentikasi meskipun MIC jaringan sah.
- **Kasus batas atau kegagalan.** Panjang atau padding tidak sesuai menghasilkan kesalahan format. Padding valid tidak membuktikan keaslian.

### V06-04 · ASCON-128

Identifikasi varian pustaka Ascon128 dengan fixture yang diketahui sebelum menyatakan cocok. Bedakan format radio 36 byte dari rekaman terminal 20 byte.

- **Harus terbukti.** Fixture radio sah memberi 16 byte nonce terkirim, 4 ciphertext dan 16 tag serta sensor yang cocok.
- **Kasus batas atau kegagalan.** Tolak tag salah dan format terpotong. Jangan menebak nonce yang tidak tersedia atau mengganti varian algoritma.

### V06-05 · Pengujian lintas modul

Periksa ukuran byte, hasil DHT22 dan pencatatan status. Sediakan fixture referensi independen, tidak hanya round-trip dari implementasi yang sama.

- **Harus terbukti.** Jalankan kumpulan tes untuk semua modul. Bandingkan hasil sensor dan ukuran paket satu per satu. Cari penanda kunci sintetis di API, log dan ekspor.
- **Kasus batas atau kegagalan.** Tidak ada kebocoran kunci, hasil parsial AEAD atau pencampuran versi. Bila pustaka belum cocok, beri status terblokir untuk modul itu.

### V06-06 · Validasi dengan perangkat

Gunakan bukti dari perangkat yang diizinkan dan rekaman historis aman untuk profil legacy. Catat perbedaan template dan firmware yang berjalan.

- **Harus terbukti.** Sertakan asal setiap fixture perangkat, versi pustaka, nilai sensor dan selisih per profil dengan kunci disamarkan.
- **Kasus batas atau kegagalan.** Jika bukti belum ada, WAIT untuk profil terkait. Jangan meminta pengiriman baru dengan konfigurasi legacy tidak aman.

## Penutupan versi

Laporkan kompatibilitas per profil dan jalur yang benar-benar diuji. Bedakan arsip, simulasi dan perangkat. Profil tanpa autentikasi tidak boleh ditampilkan sebagai profil operasional.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
