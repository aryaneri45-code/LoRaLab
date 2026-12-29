# LoRaLab Rust

Buka [MULAI.md](MULAI.md) untuk bekerja bersama Codex. [PRD induk](prd.md) memisahkan target pengembangan dari kemampuan saat ini.

## Menjalankan sumber acuan v0.1

Salinan ini menyertakan kode sumber tanpa binary prabangun. Jalankan dari folder proyek di Ubuntu dengan Rust dan Cargo terpasang. Unduhan pertama mungkin memerlukan internet.

```bash
export CARGO_TARGET_DIR="$HOME/.cache/loralab-target"
cargo test --locked -j 1
cargo build --release --locked -j 1
"$CARGO_TARGET_DIR/release/loralab" server
```

Buka [dashboard lokal](http://127.0.0.1:3000) dan jalankan di terminal kedua.

```bash
"$HOME/.cache/loralab-target/release/loralab" simulasi
```

Tekan Ctrl+C untuk menghentikan proses. Versi awal menyimpan data hanya di RAM.
