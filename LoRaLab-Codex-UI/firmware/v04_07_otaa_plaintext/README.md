# Sketch uji OTAA V04-07

Sketch ini menjalankan LoRaWAN **1.0.4 Class A OTAA** dengan RadioLib, pada ESP32 DOIT DevKit V1 dan radio SX1276. Payload aplikasi berupa nomor paket 32-bit big-endian pada FPort 10. Tiga payload uji adalah `00 00 00 01`, `00 00 00 02`, dan `00 00 00 03`. LoRaWAN tetap mengenkripsi muatan selama transmisi radio dan memvalidasi MIC. Paket uji tidak bergantung pada DHT22.

## Persiapan

1. Buka [v04_07_otaa_plaintext.ino](v04_07_otaa_plaintext.ino) di Arduino IDE. Pilih **DOIT ESP32 DEVKIT V1** dengan core ESP32 3.3.8 dan pasang **RadioLib 8.0.0** melalui Library Manager. [Rilis RadioLib 8.0.0](https://github.com/jgromes/RadioLib/releases/tag/8.0.0)
2. Cocokkan pin dengan sketch referensi Aurora V3. SPI SCK/MISO/MOSI memakai GPIO 18/19/23. NSS, RESET, DIO0, dan DIO1 memakai GPIO 13, 16, 27, dan 17. Sketch memakai SPI 1 MHz, menyetel GPIO 15 ke `LOW`, dan menunggu 100 ms sebelum inisialisasi radio.
3. Di pengelola berkas, duplikat [credentials.example.h](credentials.example.h) di sebelah berkas `.ino` utama. Beri nama salinan itu persis `credentials.h` dengan ekstensi `.h`. Jika Arduino IDE menambahkan `.ino` sehingga nama menjadi `credentials.h.ino`, ubah nama melalui pengelola berkas lalu buka ulang sketch. Arduino menggabungkan semua berkas `.ino` dalam folder sketch, yang dapat memicu galat `redefinition`.

   Isi DevEUI baru khusus uji, JoinEUI, dan AppKey uji 16 byte pada `credentials.h`. Gunakan angka EUI dalam urutan yang sama dengan tampilan LoRaLab. Simpan AppKey hanya di berkas lokal itu dan di berkas `key_ref` LoRaLab yang berizin 0600. Sketch berhenti sebelum inisialisasi radio apabila DevEUI atau AppKey masih kosong. [Konfigurasi OTAA LoRaWAN 1.0.4](https://github.com/jgromes/RadioLib/wiki/LoRaWAN:-versions-and-revisions)
4. Cocokkan profil lapangan sebelum upload. Sketch memilih AS923-1 dengan kanal 923,2 dan 923,4 MHz, DR2, serta daya pancar awal perangkat 10 dBm. Verifikasi kanal, RX2, RF chain, daya, dan isolasi jalur gateway. Jika filter FPort digunakan, pastikan jalur uji meneruskan FPort 10. Daftarkan perangkat uji dengan kredensial yang sama di LoRaLab dan siapkan prosedur pengembalian ke ChirpStack. [Operasi radio LoRaLab](../../docs/releases/v0.4/OPERASI.md)

Jalankan dari akar LoRaLab-Codex-UI untuk mengompilasi secara lokal.

```bash
arduino-cli compile --fqbn esp32:esp32:esp32doit-devkit-v1 --jobs 1 firmware/v04_07_otaa_plaintext
```

## Saat uji fisik

1. Jalankan LoRaLab dalam mode `radio` di jalur uji dan tunggu kontak gateway `PULL_DATA`. Upload sketch pada ESP32 uji dengan opsi penghapusan flash dinonaktifkan. Jika memakai board yang sama dengan firmware ASCON, pastikan sketch ASCON tersedia untuk diunggah kembali.
2. Buka Serial Monitor pada 115200 baud. Baris `Aurora V3 | SPI 1 MHz | GPIO15 LOW` menandai build ini. `EV_JOINING` menunjukkan inisialisasi radio telah lulus dan perangkat memulai OTAA. `EV_JOINED` berarti stack LoRaWAN telah menerima JoinAccept. Catat hasil downlink gateway secara terpisah di LoRaLab.
3. Setelah join, sketch mengirim tiga uplink unconfirmed dengan jeda minimal 120 detik antarpaket. Duty cycle RadioLib dapat menambah waktu tunggu. Cocokkan ketiga baris `TX_COMPLETE` dan `FCntUp` dengan tiga uplink tervalidasi dalam sesi yang sama di LoRaLab. `RX=0` pada Serial Monitor berarti uplink tersebut tidak menerima downlink.
4. Pulihkan tujuan gateway dan kembalikan perangkat ke firmware awal bila board yang sama dipakai. Verifikasi uplink kembali diterima ChirpStack.

NVS `loralab-v0407` menyimpan nonce khusus identitas uji. Setiap restart memulai sesi OTAA baru dengan memakai rekaman nonce terakhir. Jika daya terputus sebelum nonce sempat tersimpan, sketch berhenti saat restart dengan status join tertunda. Pertahankan rekaman nonce untuk identitas uji tersebut.
