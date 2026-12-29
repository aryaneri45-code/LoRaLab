## Sistem desain LoRaLab

- Untuk setiap tugas yang mengubah tampilan, baca DESIGN_SYSTEM.md, design-system/PETA.md dan PRD aktif sebelum mengedit. Gunakan komponen di design-system/KOMPONEN.md. Makna data, izin dan batas fitur tetap mengikuti PRD.
- Gunakan design-system/tokens.css dan components.css untuk warna, tipografi, kontrol serta status. Muat font dan ikon secara lokal. Bila token berubah, jalankan `python3 design-system/verify.py --sync` lalu periksa diff.
- Gunakan design-system/preview.html sebagai acuan visual. Jangan menyalin data simulasi, navigasi pustaka UI, atau logika showcase.js ke dashboard operasional. Pertahankan respons API dan EUI sebagai teks. Jangan membuat kontrol palsu untuk fitur yang belum diterapkan.
- Periksa status kosong, memuat, berhasil, terputus dan gagal. Bedakan status browser, radio, autentikasi dan penyimpanan. Ikuti design-system/QA.md, uji tema terang serta gelap, keyboard dan tampilan 1366 × 768 serta 390 × 844. Jalankan `python3 design-system/verify.py`.
- Simpan hasil UI dan keterbatasannya di bukti ID aktif. Lulus galeri tidak berarti fungsi produksi sudah selesai. Jangan mengubah urutan roadmap hanya untuk menerapkan gaya. Bila tugas tidak menyentuh UI, lanjutkan pekerjaan versi aktif tanpa merombak tampilan.
