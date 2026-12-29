# Operasi jaringan v0.4

Satu profil jaringan mengikat satu direktori data aktif. Gunakan direktori terpisah untuk simulasi dan radio. Mode monitor dapat membaca riwayat dari keduanya. Perubahan profil, identitas join, alamat atau referensi kunci perangkat yang sudah terdaftar memerlukan penyiapan jaringan yang baru dan terencana. Pengarsipan melalui konfigurasi berlaku setelah restart dan mempertahankan riwayat nonce.

## Matriks profil

| Parameter | Dukungan v0.4 |
|---|---|
| MAC dan aktivasi | LoRaWAN 1.0.4, Class A, OTAA |
| Revisi regional | RP002-1.0.4 |
| Varian dan kanal wajib | AS923-1 (923,2 / 923,4 MHz), AS923-2 (921,4 / 921,6 MHz), AS923-3 (916,6 / 916,8 MHz), AS923-4 (917,3 / 917,5 MHz) |
| Modulasi | LoRa BW125, DR2–DR5, batas payload pada dwell time 400 ms |
| JoinAccept | RX1 setelah 5 detik dan RX2 setelah 6 detik. RX1 mengikuti frekuensi uplink dengan offset 0. RX2 memakai kanal pertama pada DR2. |
| RX data | RX1 dipilih 1–15 detik melalui profil. RX2 satu detik sesudah RX1. |
| Downlink | EUI dan endpoint gateway terdaftar, RF chain 0 atau 1, daya keluaran profil 0–14 dBm |
| Identitas jaringan | NetID eksperimental 000000 atau 000001 dengan DevAddr unik yang sesuai |
| Pengulangan | NbTrans bawaan 1. Hingga 1 detik dianggap observasi ganda untuk frame terbaru yang identik. Pengulangan terkonfirmasi antara tenggat RX2 + 1 detik dan 30 detik ditautkan ke frame tersebut. ACK baru dikirim bila belum ada upaya terdahulu yang mungkin sampai ke perangkat. |

Varian, frekuensi, daya terhadap antena, dwell time, LBT, kanal, RX dan RF chain perlu diverifikasi pada perangkat serta ketentuan wilayah sebelum uji fisik. Profil sintetis membuktikan AS923-1 di loopback. [LoRaWAN TS001-1.0.4](https://read.uberflip.com/i/1428395-ts001-1-0-4-lorawan-l2-1-0-4-specification) · [RP002-1.0.4](https://resources.lora-alliance.org/home/rp002-1-0-4-regional-parameters) · [Semtech UDP v2](https://github.com/Lora-net/packet_forwarder/blob/master/PROTOCOL.TXT)

## Konfigurasi dan registrasi

Struktur TOML lengkap tersedia pada [fixture loopback](../../../tests/fixtures/network.toml). `--network-config` menunjuk berkas struktur tersebut. Isi `verification = "synthetic"` di mode `local-test` dan gunakan port sumber UDP yang dipegang pengirim tiruan. Keputusan jaringan berasal dari endpoint yang diizinkan. Data simulasi diberi label sejak penyimpanan.

Untuk mode `radio`, gunakan alamat LAN privat khusus, daftar EUI dan alamat IPv4 gateway tepercaya serta sumber verifikasi lapangan pada `verification`. Semtech UDP menggunakan rute dari PULL_DATA yang berlaku 45 detik. Mode ini mengandalkan isolasi jaringan laboratorium.

Setiap `key_ref` memilih nama berkas di bawah `--keys-dir`. Isi berkas satu AppKey heksadesimal 32 karakter. Atur pemilik ke akun LoRaLab dan izin 0600 atau 0400. Jaga referensi serta isi versi kunci tetap konsisten. Tetapkan `archived = true` untuk mengakhiri sesi perangkat ketika server dimulai kembali. Riwayat dan DevNonce terakhir tetap disimpan.

Jalankan uji dengan pengirim tiruan yang membuka kedua port secara dinamis dan membuat kredensial khusus tes. Perintah berikut juga menjalankan pemeriksaan konsol Brave.

```bash
LORALAB_TEST_BIN="$CARGO_TARGET_DIR/release/loralab" LORALAB_BRAVE=brave-browser \
  cargo test --locked -j 1 --test network
```

## Jejak dan pemulihan

```mermaid
flowchart TD
    A[JoinRequest terdeteksi] --> B{Perangkat, MIC dan DevNonce diterima}
    B -->|Ya| C[Sesi pending dan upaya dijadwalkan]
    B -->|Tidak| X[Alasan tercatat]
    C --> D[PULL_RESP pada RX1 atau RX2]
    D --> E[Hasil TX_ACK gateway atau tenggat]
    E --> F{Uplink lolos MIC dan FCnt}
    F -->|Ya| G[Sesi terbukti dan frame logis tersimpan]
    F -->|Tidak| H[Keputusan penolakan tercatat]
    C --> X
```

RX2 menjadi cadangan bila RX1 melewati tenggat atau gateway secara eksplisit menolak penjadwalan karena waktu atau tabrakan. Setelah TX_ACK hilang, keputusan tetap tidak pasti sampai ada uplink sah. Restart mempertahankan status yang sudah dikomit dan menandai upaya yang terputus. Server menyimpan keputusan dan penghitung dalam satu transaksi sebelum mengirim downlink. Pemulihan menghentikan sesi dengan FCntUp yang tidak cocok dengan catatan frame terakhir. Jika penulisan gagal, proses jaringan berhenti. Periksa integritas dan lanjutkan dari basis data dengan penghitung terbaru.

Siapkan uji fisik hanya pada waktu yang disetujui operator dengan firmware, varian, kanal, RX, tujuan Sekunder, dan pengembalian yang telah diperiksa. Catat EV_JOINED, TX_ACK dan tiga uplink sah secara terpisah. Setelah jendela uji, hentikan LoRaLab aktif, pulihkan tujuan gateway dan periksa kembali layanan awal. Untuk inspeksi lokal, mulai ulang LoRaLab dalam mode monitor pada loopback.
