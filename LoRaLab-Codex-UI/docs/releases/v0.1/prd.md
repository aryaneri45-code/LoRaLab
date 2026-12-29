# v0.1 · Monitor Semtech UDP dan simulator

[Indeks](../../../prd.md) · [Progres](../../PROGRESS.md) · [Berikutnya](../v0.2/prd.md)

**Acuan regresi · simulasi pengguna telah dikonfirmasi**

## Hasil yang dicari

Operator dapat melihat dua paket simulasi melalui Brave dan membedakan koneksi web dari kontak gateway.

**Syarat masuk.** Sumber v0.1, Cargo.toml paket loralab 0.1.0, Rust, Cargo dan dua port lokal kosong.

**Di luar versi ini.** SQLite, perangkat terdaftar, validasi LoRaWAN, join dan enkripsi. ID di halaman ini adalah referensi, bukan instruksi membangun ulang.

## Alur pengguna

1. Jalankan binary hasil kompilasi dengan argumen server atau tanpa argumen.
2. Buka http://127.0.0.1:3000, lalu jalankan simulasi dari terminal kedua.
3. Amati dua baris dan hentikan server dengan Ctrl+C. Periksa bahwa data terakhir masih terlihat.

## Perilaku dan kontrak teknis

| Bagian | Kontrak yang harus dipertahankan |
|---|---|
| src/main.rs | HTTP lokal 3000, UDP_HOST bawaan 127.0.0.1, port UDP 1701, CLI server dan simulasi |
| src/protocol.rs | Validasi datagram v2, antrean 100 baris, token ACK, penghitung |
| index.html | Disertakan saat build, GET /api setiap detik dan indikator koneksi |
| Cargo.toml | Rust edition 2021, rust-version 1.75 dinyatakan, base64 dan serde_json |

Keterbatasan yang perlu diuji saat refaktor mencakup konstanta port pada simulator, penanganan satu koneksi HTTP per giliran, dan render tabel yang hanya membandingkan total. Restart server dengan total sama dapat menyisakan baris lama. Perubahan dilakukan pada v0.2.

## Pekerjaan dan penerimaan

### V01-01 · Penerimaan UDP

Pertahankan pencocokan versi, jenis dan token dua byte.

- **Harus terbukti.** PUSH_DATA sah dibalas PUSH_ACK dan PULL_DATA 12 byte dibalas PULL_ACK.
- **Kasus batas atau kegagalan.** Header pendek atau JSON rusak tidak menambah penghitung maupun menjatuhkan server.

### V01-02 · Validasi radio

Terima hanya size 1–255 yang sama dengan panjang hasil dekode Base64.

- **Harus terbukti.** 105 penerimaan valid menghasilkan total 105 dengan 100 baris ID 105 hingga 6.
- **Kasus batas atau kegagalan.** Jika satu anggota rxpk salah ukuran, anggota lain tetap diproses.

### V01-03 · Simulasi lokal

Gunakan EUI 0000000000000001, statistik tersendiri dan dua entri dalam satu PUSH_DATA.

- **Harus terbukti.** Dari kosong hasil push=2, pull=1, total=2. SF9BW125 tampil sebelum SF7BW125 pada 922,8 MHz dengan RSSI −87 dan −71 dBm serta SNR 9,5 dB.
- **Kasus batas atau kegagalan.** Simulasi bawaan menolak host LAN. Empat byte contoh tidak dianggap frame LoRaWAN valid.

### V01-04 · Status antarmuka

Pertahankan nilai terakhir ketika HTTP gagal.

- **Harus terbukti.** Dashboard menunjukkan koneksi terputus setelah Ctrl+C dan kembali terhubung saat server tersedia.
- **Kasus batas atau kegagalan.** Tidak ada trafik UDP tidak berarti server HTTP mati. Restart mengosongkan seluruh hitungan RAM.

## Penutupan versi

Pertahankan salinan kode ini sebagai pembanding. Uji ulang kontrak melalui V02-01. Tidak ada klaim perangkat fisik dari bukti simulasi.

Baca [aturan rekayasa](../../ENGINEERING.md) dan [kontrak data](../../DATA.md). Gunakan [format bukti](../../evidence/TEMPLATE.md) untuk hasil aktual. Ketergantungan dan jenis uji tercatat di [tabel kerja](../../PROGRESS.md).

## Penerapan antarmuka

Ikuti [sistem desain bersama](../../../DESIGN_SYSTEM.md), [pola dan ID per versi](../../../design-system/PETA.md) serta [pemeriksaan UI](../../../design-system/QA.md) untuk bagian yang menyentuh tampilan. Simpan bukti pada ID yang berlaku.
