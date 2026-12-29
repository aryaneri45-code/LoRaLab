# Mulai memakai LoRaLab di Codex

**Titik awal adalah v0.2.** Kode referensi v0.1 sudah pernah dijalankan di laptop pengguna. Seluruh fitur setelahnya masih merupakan target.

## Pilih satu cara

1. **Proyek siap dibuka.** Ekstrak LoRaLab-Codex.zip ke lokasi baru. Buka folder LoRaLab-Codex yang berisi AGENTS.md, Cargo.toml dan src dalam satu jendela proyek Codex. Arsip ini menyertakan salinan sumber Rust v0.1 yang tersimpan. Tidak ada binary lama.
2. **Sudah mengubah kode lokal.** Gunakan LoRaLab-Docs.zip. Ekstrak ke lokasi sementara, lalu salin isi folder LoRaLab-Docs ke akar proyek yang sedang dikembangkan. Gabungkan AGENTS.md jika sudah ada dan pertahankan progres lama. Jangan mengganti src atau Cargo.toml. Buka ulang proyek pada akar yang sama.

Mulai sesi Codex baru di folder tersebut dan ketik **Lanjutkan**. Codex membaca panduan proyek saat memulai tugas. AGENTS.md tidak menjalankan proses latar belakang. Setelah sesi ditutup, gunakan kata yang sama untuk melanjutkan. Saat ada tindakan fisik atau rilis yang memerlukan izin, Codex akan menyebutkan kebutuhan spesifiknya.

## Memeriksa titik mulai

Dari terminal di akar proyek, jalankan perintah opsional berikut. Python 3.8+ cukup, tanpa pip.

```bash
python3 tools/roadmap.py
```

Untuk proyek baru, hasil pertama harus menunjukkan **v0.2 · V02-01**. Perintah hanya memeriksa daftar dan dokumen. Perintah tidak menjalankan aplikasi atau menguji gateway.

| Kebutuhan | Pesan singkat untuk Codex |
|---|---|
| Mengerjakan urutan yang tersisa | Lanjutkan |
| Membaca progres tanpa mengedit | Tampilkan status dan hambatan |
| Membatasi satu rilis | Kerjakan sampai v0.2 saja |
| Meninjau bukti | Periksa kembali bukti uji yang terakhir |

Bila Codex tampak tidak mengikuti panduan, pastikan direktori aktif berisi AGENTS.md dan Cargo.toml, periksa keberadaan AGENTS.override.md dan buka sesi baru. [Panduan resmi Codex](https://developers.openai.com/codex/guides/agents-md/).

## Informasi yang perlu dijaga

Jangan ekstrak ulang paket ke atas progres yang sudah diperbarui. Simpan dokumen progres dan bukti bersama kode. Daftar tugas tidak memuat kata sandi, AppKey atau kunci riset. Uji perangkat fisik tetap membutuhkan akses nyata.

[PRD induk](prd.md) · [Progres](docs/PROGRESS.md) · [Pekerjaan terkini](docs/HANDOFF.md)
