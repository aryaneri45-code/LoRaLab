# Resep komponen LoRaLab

Buka [galeri](preview.html) untuk contoh interaksi. Gunakan HTML standar dan kelas CSS. Tidak perlu npm atau framework.

## Kerangka produksi

Contoh ini mengasumsikan server sudah menyediakan rute aset lokal. Server v0.1 hanya menyediakan halaman awal dan API. Pada tugas UI v0.2 pilih penyajian aset tertanam atau rute statis berkas yang diizinkan secara eksplisit. Jangan menyajikan seluruh folder proyek.

```html
<html lang="id" data-theme="light">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <link rel="stylesheet" href="/ui/tokens.css">
  <link rel="stylesheet" href="/ui/components.css">
  <title>LoRaLab · Monitor radio</title>
</head>
<body class="ll">
  <main class="ll-stack">
    <header class="ll-between">
      <h1>Monitor radio</h1>
      <span class="ll-pill warn">Data simulasi</span>
    </header>
    <article class="ll-card ll-stack">
      <h2>Kontak gateway</h2>
      <p class="ll-muted">Belum ada kontak UDP.</p>
    </article>
  </main>
</body>
</html>
```

Untuk Rust, gunakan include_str! pada berkas teks dan include_bytes! pada WOFF2 jika memilih binary mandiri. Saat CSS disajikan dari /ui/tokens.css, pastikan /ui/fonts/manrope.woff2 dan /ui/fonts/jetbrains-mono.woff2 tersedia dengan tipe font/woff2. Sajikan ikon di /ui/icons/sprite.svg dengan tipe image/svg+xml. Hindari memuat showcase.js atau dataset contoh di produksi.

## Tombol dan pilihan

```html
<div class="ll-row">
  <button type="button" class="ll-btn primary">Mulai eksperimen</button>
  <button type="button" class="ll-btn">Jeda</button>
  <button type="button" class="ll-btn danger">Hentikan</button>
  <button type="button" class="ll-btn ghost">Atur ulang</button>
</div>
<div role="group" aria-label="Metrik sinyal" class="ll-seg">
  <button type="button" aria-pressed="true">RSSI</button>
  <button type="button" aria-pressed="false">SNR</button>
</div>
```

Tampilkan hanya tindakan yang sah untuk tahap sesi. Saat menunggu server, cegah klik ganda dan pertahankan identitas tindakan. Perbarui aria-pressed dan teks satuan saat pilihan berubah. Untuk ikon tanpa teks gunakan aria-label yang menjelaskan tindakan.

```html
<button type="button" class="ll-btn icon" aria-label="Tutup detail">
  <svg class="ll-ico" aria-hidden="true">
    <use href="/ui/icons/sprite.svg#ll-close"></use>
  </svg>
</button>
```

## Kartu, label dan pesan

Gunakan ll-row untuk kelompok searah, ll-between untuk judul dan aksi, ll-stack untuk alur vertikal dan ll-card untuk kelompok informasi. Pilih kelas good, warn, bad, info, violet atau netral pada ll-pill dan ll-alert. Violet hanya kategori tambahan.

```html
<section class="ll-card ll-stack" aria-labelledby="status-gw">
  <div class="ll-between">
    <h2 id="status-gw">Gateway LG308-01</h2>
    <span class="ll-pill good">Online</span>
  </div>
  <div class="ll-alert warn" role="status">
    Tiga penerimaan masih menunggu penyimpanan.
  </div>
</section>
```

## Formulir

```html
<label class="ll-label" for="gateway-eui">Gateway EUI
  <input id="gateway-eui" class="ll-field ll-num" type="text" required
    pattern="[0-9a-fA-F]{16}" aria-describedby="eui-help eui-error">
</label>
<small id="eui-help">Gunakan 16 karakter dari 0–9 atau A–F.</small>
<p class="ll-error" id="eui-error" role="alert" hidden></p>
```

Saat validasi gagal, fokuskan kolom pertama yang salah, pasang aria-invalid="true" dan hilangkan hidden pada pesan. Pertahankan masukan lain. Saat sukses, hapus aria-invalid dan sembunyikan pesan. Tampilkan perubahan hanya setelah operasi tersimpan. Arsip mempertahankan data lama.

## Tabel

```html
<div class="ll-scroll" role="region" aria-label="Daftar penerimaan" tabindex="0">
  <table class="ll-table">
    <caption class="ll-sr">Penerimaan radio simulasi</caption>
    <thead><tr><th scope="col">Waktu (WIB)</th>
      <th scope="col" class="end">RSSI (dBm)</th>
      <th scope="col">CRC</th></tr></thead>
    <tbody><tr><td class="ll-num">16.58.00</td>
      <td class="end">−87</td><td><span class="ll-pill good">OK</span></td>
    </tr></tbody>
  </table>
</div>
```

Labeli tombol detail dengan ID paket. Sediakan tombol yang dapat diakses keyboard untuk tiap baris. Baris tanpa data tetap memiliki kolom dan alasan. Pertahankan urutan ketika pengguna membaca detail. Saat total atau session_id berubah, muat ulang sesuai PRD. Pertahankan filter saat dialog ditutup.

## Dialog

Gunakan dialog native dengan kelas ll-dialog, judul melalui aria-labelledby dan tombol Batal sebagai pilihan aman. Buka dengan showModal(). Escape dan tombol tutup harus berfungsi, lalu pulihkan fokus ke pemicu atau aksi terdekat yang tetap tersedia.

## Aset

- icons/loralab.svg adalah tanda produk. icons/sprite.svg berisi ikon yang mewarisi currentColor. Lihat nama masing-masing pada galeri Warna & tipografi.
- Font Manrope dan JetBrains Mono berlisensi SIL OFL. Pertahankan berkas lisensi di fonts.
- Tata letak galeri ada di showcase.css. Gunakan bagian yang diperlukan di aplikasi dengan token yang sama. Sidebar pustaka UI hanya milik galeri.
