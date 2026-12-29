# Memasang ke proyek yang sudah berjalan

Paket ini hanya berisi sistem desain. Tidak ada source server, database, PROGRESS.md, AGENTS.md atau berkas konfigurasi yang mengganti proyek aktif.

## Cara paling mudah

Ekstrak folder LoRaLab-Design-System di dalam direktori proyek yang berisi Cargo.toml. Kirim satu kali pesan berikut kepada Codex.

> Integrasikan LoRaLab-Design-System berdasarkan INTEGRASI.md. Pertahankan kode dan progres yang ada. Jadikan pedoman desain bagian dari instruksi proyek. Jangan mengubah dashboard atau status tugas pada tahap ini.

## Tindakan integrasi

1. Periksa apakah DESIGN_SYSTEM.md dan folder design-system sudah ada di akar. Jika belum ada, salin keduanya dari paket ke akar di samping Cargo.toml. Jika sudah ada, bandingkan dan gabungkan tanpa membuang perubahan lokal.
2. Tambahkan isi design-system/ATURAN-CODEX.md ke bagian akhir AGENTS.md di akar. Jika bagian Sistem desain LoRaLab sudah ada, perbarui dengan menggabungkan aturan dan jangan menambah duplikat. Jangan mengganti aturan kerja lainnya.
3. Tambahkan tautan ke DESIGN_SYSTEM.md dan design-system/PETA.md di prd.md induk. Cocokkan ID dengan versi PRD aktif. Pertahankan semua nama tugas, ketergantungan, bukti dan status.
4. Jalankan `python3 design-system/verify.py`. Jika tools/roadmap.py tersedia, bandingkan tugas berikutnya sebelum dan sesudah. Periksa git diff bila tersedia.
5. Buka design-system/preview.html langsung di peramban. Mulai sesi Codex baru di akar untuk membaca instruksi yang diperbarui. Ketik Lanjutkan seperti biasa.

Galeri adalah prototipe lokal. Penggunaan komponen di aplikasi dilakukan pada ID UI yang sesuai. Jangan memuat contoh data sebagai hasil penelitian.
