# Keputusan produk dan asumsi

| ID | Status | Keputusan | Dampak |
|---|---|---|---|
| D01 | Disepakati | Backend Rust dan satu proyek yang berkembang | Pertahankan CLI v0.1 dan dashboard lokal. |
| D02 | Disepakati | Pertahankan penelitian yang sedang aktif di ChirpStack | Port 1700 tidak dipakai LoRaLab secara bawaan. |
| D03 | Usulan | Satu tabel progres, urutan otomatis dan tes perangkat tertunda sampai evaluasi v0.9 | Mencegah pengakuan hasil perangkat tanpa uji. |
| D04 | Usulan | SQLite di disk internal, UI lokal, systemd opsional | Tidak bergantung pada mount disk eksternal untuk data produksi. |
| D05 | Usulan | Profil awal Class A OTAA, LoRaWAN 1.0.x yang akan dikonfirmasi | Jangan mengklaim varian AS923 atau versi MAC dari label perangkat. |
| D06 | Usulan | Fitur riset legacy dipisah dari jalur operasional | Tidak mengaktifkan pengiriman AES dengan nonce tetap. |
| D07 | Usulan | Ambang offline 90 detik diuji dengan heartbeat gateway, 50 baris per halaman, beban awal 10.000 entri | Dapat diubah berdasarkan hasil uji nyata. |

Untuk keputusan baru catat tanggal, ID tugas, kondisi pemicu, alternatif, keputusan, bukti, pemilik dan dampak migrasi. Pertahankan baris lama saat keputusan digantikan.
