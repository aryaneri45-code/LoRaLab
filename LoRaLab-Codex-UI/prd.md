# LoRaLab Rust · PRD induk

**Edisi 2 · 28 Desember 2026 · sepuluh versi dalam satu proyek**

[Mulai](MULAI.md) · [Aturan Codex](AGENTS.md) · [Progres](docs/PROGRESS.md) · [Catatan terkini](docs/HANDOFF.md)

## Tujuan dan cara menilai keberhasilan

Peneliti LoRaWAN perlu mengikuti perjalanan satu sampel dari ESP32 hingga laporan tanpa memindahkan data secara manual antaralat. Operator laboratorium membutuhkan cara membedakan gangguan radio, server dan aplikasi. Pembimbing perlu dapat mengulang perhitungan tanpa memegang kunci rahasia.

| Pertanyaan pengguna | Ukuran keberhasilan | Bukti |
|---|---|---|
| Apakah gateway aktif? | Status gateway, radio terakhir dan koneksi browser terpisah | Uji dua EUI dan restart v0.2 |
| Dari mana nilai sensor berasal? | Setiap hasil yang tampil dapat ditelusuri ke event dan observasi | Jejak satu sampel v0.5 |
| Apakah algoritma diukur secara setara? | Profil, timer, unit, runtime dan sampel yang ditolak dapat diaudit | Matriks v0.6 dan run v0.7 |
| Bisakah laporan diulang? | Angka yang dihitung ulang dari ekspor sesuai dengan dashboard pada presisi sama | Snapshot v0.8 |
| Apakah server mandiri? | Instalasi bersih, radio uji, penyimpanan, pemulihan dan laporan terbukti | Evaluasi v0.9 dan penerimaan v1.0 |

## Peta keputusan rilis

V0.1 adalah acuan simulasi. Target setelahnya belum otomatis tersedia. Buka satu PRD aktif pada satu waktu. Setiap ID memiliki syarat yang bisa diuji dan kasus batas.

| Versi | Hasil utama | Kebutuhan pengguna |
|---|---|---|
| [v0.1](docs/releases/v0.1/prd.md) | Monitor Semtech UDP dan simulator | Operator dapat melihat dua paket simulasi melalui Brave dan membedakan koneksi web dari kontak gateway. |
| [v0.2](docs/releases/v0.2/prd.md) | Riwayat gateway, SQLite dan dashboard | Peneliti dapat menemukan gateway yang terakhir aktif, memeriksa penerimaan kemarin dan mengunduh semua hasil filter meskipun server telah dimulai ulang. |
| [v0.3](docs/releases/v0.3/prd.md) | Inspeksi frame LoRaWAN | Dari satu penerimaan, peneliti dapat mengetahui jenis frame dan alasan data belum dapat diproses, tanpa menyimpulkan keaslian dari CRC. |
| [v0.4](docs/releases/v0.4/prd.md) | Network Server Class A dan aktivasi OTAA | Operator dapat menghubungkan satu ESP32 uji, membedakan tahap join dan menerima satu event untuk satu uplink logis walaupun beberapa gateway mendengarnya. |
| [v0.5](docs/releases/v0.5/prd.md) | Aplikasi, perangkat dan DHT22 | Peneliti bisa menelusuri satu nilai suhu atau kelembapan hingga event aplikasi, sesi dan penerimaan asalnya. |
| [v0.6](docs/releases/v0.6/prd.md) | Profil AES, SPECK dan ASCON | Peneliti dapat mencocokkan muatan aplikasi ESP32 dengan hasil server dan mengetahui dukungan autentikasi setiap profil. |
| [v0.7](docs/releases/v0.7/prd.md) | Eksperimen dan pengukuran yang dapat diulang | Operator menekan Mulai sekali dan memperoleh sampel per paket lengkap dengan alasan setiap penolakan. |
| [v0.8](docs/releases/v0.8/prd.md) | Analitik dan laporan penelitian | Peneliti dapat menghitung ulang setiap nilai dalam tabel atau grafik dari baris sampel dan aturan pengelompokan yang diekspor. |
| [v0.9](docs/releases/v0.9/prd.md) | Kandidat rilis dan pengujian ketahanan | Pengelola mengetahui pada konfigurasi apa server dapat dipercaya, risiko yang masih ada dan apakah kandidat layak diteruskan. |
| [v1.0](docs/releases/v1.0/prd.md) | Rilis stabil untuk laboratorium | Operator kedua dapat memasang, menjalankan dan memulihkan LoRaLab di Ubuntu serta menghasilkan laporan tanpa layanan ChirpStack atau Node-RED di jalur operasional. |

## Cara membaca status

Setiap ID CORE harus lulus untuk menutup pekerjaan lokal versi tersebut. LAB bersifat wajib untuk klaim perangkat. Tugas LAB yang menunggu akses dapat dibawa sambil mengembangkan versi lokal sampai v0.8. Seluruhnya wajib selesai sebelum keputusan kandidat V09-06. Tidak ada kelulusan hanya dari centang daftar atau dari hasil simulasi. Setelah v1.0 siap lokal, publikasi tetap merupakan tindakan pemilik.

## Ruang lingkup dan prioritas

Prioritaskan integritas data, keselamatan sesi, pengukuran yang dapat diulang, lalu kenyamanan operator. Server bawaan hanya lokal. Target awal satu laboratorium, satu jaringan uji, beberapa gateway yang dapat didaftarkan dan satu profil radio terkonfirmasi. Integrasi cloud, autentikasi banyak tenant, marketplace plugin, ABP, Class B/C, dukungan region global dan penilaian keamanan algoritma di luar rencana ini. Tinjau backlog setelah v1.0.

- [Rekayasa dan lingkungan pengguna](docs/ENGINEERING.md) memuat batas peralatan, perintah tes dan prosedur operasi.
- [Kontrak data](docs/DATA.md) menyatukan definisi metrik, unit dan sumber.
- [Acuan firmware](docs/FIRMWARE.md) mencatat perbedaan ketiga template yang relevan untuk hasil penelitian.
- [Keputusan dan asumsi](docs/DECISIONS.md) memisahkan kebutuhan yang telah dipilih dari nilai awal yang dapat disesuaikan.

## Sistem desain bersama

[Pedoman UI](DESIGN_SYSTEM.md) · [Peta penerapan per versi](design-system/PETA.md) · [Pratinjau interaktif](design-system/preview.html)

Terapkan pedoman hanya saat mengimplementasikan fitur terkait. Galeri tidak menambah status kelulusan, tugas atau dependensi pada roadmap.
