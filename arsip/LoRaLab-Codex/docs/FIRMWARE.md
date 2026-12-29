# Profil firmware penelitian

Acuan ini berasal dari tiga template milik pengguna yang ditinjau pada penyusunan dokumen. Berkas .ino dan kunci tidak disertakan. Template memiliki placeholder kredensial. Firmware pada ESP32 dan versi pustaka kriptografi harus diperiksa kembali ketika tersedia. Jangan meminta pengguna mengirim kunci. Fixture yang disamarkan dan hasil sensor pembanding cukup untuk menyusun kontrak.

## Perbedaan yang memengaruhi hasil

| Template | Payload aplikasi yang disiapkan | Cakupan waktu ESP32 | Batas penggunaan |
|---|---|---|---|
| AES_GCM_LOS_NLOS.ino | 4 byte ciphertext dan 16 byte tag, total 20. Nonce lama tidak ikut dikirim. | Satu operasi encrypt dan computeTag memakai micros(), setKey dan setIV di luar timer. | Template memperingatkan nonce statis. Untuk rekaman atau fixture uji terisolasi. Jangan aktifkan pengiriman lama dengan nonce berulang. |
| SPECK_LOS_NLOS.ino | 4 byte sensor ditambah 12 nol sebelum enkripsi. Satu blok ciphertext 16 byte. | Satu encryptBlock dengan micros(), setKey di luar timer. | Tidak ada tag aplikasi. Hanya laboratorium. |
| ASCON_LOS_NLOS.ino | 16 byte nonce, 4 ciphertext dan 16 tag, total 36. | 100 pemanasan dan 100 iterasi dengan esp_timer_get_time(). Setiap encryptOne mencakup pembuatan cipher, setKey, setIV, enkripsi dan tag. Persiapan nonce di luar timer. | Verifikasi varian Ascon128. Hasil terminal lama 20 byte ciphertext bersama tag tidak sama dengan 36 byte payload radio. |

Perbandingan langsung waktu di ketiga template memiliki cakupan timer dan jumlah iterasi berbeda. Pisahkan sebagai metode historis. Untuk penelitian sebanding gunakan protokol timer yang seragam pada firmware yang diotorisasi, laporkan setup, warm-up, ukuran, operasi tag dan satuan. Jangan menamai waktu Rust di laptop sebagai enkripsi di ESP32.

## Kontrak operasional yang perlu dicocokkan

- DHT22 dikemas dalam 4 byte big-endian. Dua byte pertama suhu int16 ×100, dua berikutnya RH uint16 ×100. FPort 1 digunakan oleh ketiga template. Panjang dan FPort saja tidak menentukan algoritma.
- LMIC memulai join OTAA. Jangan memakai SF join sebagai SF sampel eksperimen. Gunakan metadata uplink aktual. Template menjadwalkan jeda 120 detik setelah TXCOMPLETE. Jeda ini tidak sama dengan periode absolut pengiriman.
- Nilai heap_free, heap_min_ever dan stack_min_remaining dicetak lewat serial sebelum dan sesudah pengukuran. Pada template, satuannya byte. Simpan label dan sumber. Minimum sejak boot atau selama umur task bukan konsumsi eksklusif satu algoritma. Ketiadaan telemetri bukan angka nol.
- ATTEMPT menunjukkan upaya, bukan bukti paket telah terkirim. Bila tidak ada ID penghubung yang dapat diverifikasi, impor log sebagai data belum dipasangkan dan jangan menghitung PDR dari jumlah ATTEMPT.
- Pisahkan sensor_bytes, padded_plaintext_bytes dan wire_bytes. Overhead aplikasi terhadap sensor = wire_bytes − sensor_bytes. Untuk contoh template berturut-turut 16, 12 dan 32 byte. Jangan menghitung padding dua kali. Ukuran ini tidak termasuk header LoRaWAN dan MIC.
- Jika format baru mengirim nonce unik AES 12 byte, empat ciphertext dan tag 16 byte, total aplikasi menjadi 32 byte. Ini usulan terpisah yang membutuhkan firmware kompatibel. Pastikan batas muatan dan pengaturan regional untuk SF yang dipakai. Jangan memaksa transmisi yang ditolak LMIC.
- Data profil harus merekam ID pustaka, revisi firmware, metode nonce dan versi kemasan tanpa menyimpan nilai kunci. Profil ASCON-128 harus dikonfirmasi dengan hasil pembanding yang sesuai, tanpa menebak varian dari nama.
