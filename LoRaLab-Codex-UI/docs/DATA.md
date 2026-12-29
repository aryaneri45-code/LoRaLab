# Kamus data dan kontrak lintas versi

## Dari radio ke laporan

| Lapisan | Unit hitung | Hubungan dan larangan |
|---|---|---|
| Transport | Satu datagram sah | PUSH_DATA dapat hanya memuat statistik. PULL_DATA hanya kontak. ACK bukan data sensor. |
| Penerimaan | Satu rxpk berukuran valid | Dua gateway dapat melihat kiriman yang sama. Simpan setiap observasi termasuk CRC gagal. |
| Struktur | Satu hasil parser per penerimaan dan versi parser | Dapat gagal meski CRC baik. Parse sukses tidak menjamin MIC valid. |
| Jaringan | Satu frame logis yang terikat sesi | Banyak observasi dapat berkaitan dengan satu frame. Jangan gunakan FCnt16 saja sebagai identitas. |
| Aplikasi | Event yang dipetakan ke perangkat dan decoder | Frame terverifikasi di jaringan belum tentu autentik di lapisan aplikasi. |
| Eksperimen | Satu kandidat unik per run dan frame, disertai alasan penolakan | Simpan jumlah duplikat atau log penolakan observasi terpisah. Jangan menggandakan kandidat unik. |
| Pengukuran | Satu hasil batch per sampel dan metrik | Iterasi di dalam batch bukan transmisi baru. Simpan jumlah iterasi berhasil dan metode. |
| Laporan | Satu nilai per kelompok, metrik dan snapshot | Cantumkan N valid, N kosong, unit, aturan seleksi dan asal data. |

## Contoh pembanding v0.1

GET /api minimal memiliki bentuk berikut setelah satu simulasi. Nilai waktu hanya ilustrasi.

```json
{
  "host":"127.0.0.1","push":2,"pull":1,"total":2,
  "last":1700000000000,"eui":"0000000000000001",
  "rows":[
    {"id":2,"time":1700000000000,"eui":"0000000000000001","freq":922.8,"rate":"SF9BW125","rssi":-87,"snr":9.5,"crc":1,"size":4},
    {"id":1,"time":1700000000000,"eui":"0000000000000001","freq":922.8,"rate":"SF7BW125","rssi":-71,"snr":9.5,"crc":1,"size":4}
  ]
}
```

Struktur lama memakai MHz dan milidetik Unix. Pertahankan nama bidang, urutan terbaru dan batas 100. Penambahan bidang opsional diperbolehkan. Snapshot kosong memiliki last dan eui null, rows kosong dan penghitung nol.

## Aturan API berversi

- Stempel penerimaan server dalam UTC milidetik. Waktu konsentrator disimpan terpisah. Ubah ke waktu browser saat presentasi. Ekspor UTC ISO 8601. Filter from inklusif, to eksklusif. Tolak rentang terbalik.
- Simpan freq_hz sebagai integer. SF dan bw_khz diturunkan dari datr yang dapat diurai. Nilai aktual tak dikenal tetap null. CRC 1 berarti OK, −1 gagal, 0 tanpa CRC dan lainnya tidak diketahui.
- Gateway EUI 16 digit hex dipisahkan dari DevEUI dan MAC Wi-Fi. Tampilkan identitas tersamarkan di bukti eksternal. Jangan mengubah ID menjadi angka spreadsheet.
- Bedakan source simulator, replay dan external. Terima verified_hardware hanya sebagai status bukti pengujian terpisah. Gateway eksternal tidak otomatis tepercaya. Bedakan runtime, backend_version, host_profile dan experiment_id.
- Parameter bersama untuk riwayat, grafik dan ekspor adalah from, to, eui, sf, crc, source serta snapshot_id. Bila diperlukan tambahkan mtype, parse_status, device_id, run_id dan profile_version. Gunakan unit yang sama di semua halaman.
- Kegagalan API memberi kode stabil dan pesan Indonesia tanpa stack trace atau rahasia. Contoh bentuk JSON adalah `{"code":"INVALID_RANGE","message":"Waktu akhir harus setelah waktu mulai."}`. Gunakan 400 untuk masukan, 404 untuk objek hilang, 409 untuk konflik dan 503 untuk layanan belum siap.
- Saat ekspor CSV, quote dan escape sesuai format, amankan formula pada data teks tak tepercaya. Jangan mengubah angka negatif seperti RSSI menjadi string. Sertakan kolom versi skema atau metadata pendamping.

### Rute HTTP v0.2

| Metode dan rute | Respons |
|---|---|
| `GET /`, `GET /api` | Dashboard dan snapshot sesi aktif, termasuk port efektif dan maksimal 100 penerimaan terbaru |
| `GET /api/v1/gateways` | Daftar gateway dan status berdasarkan kontak terakhir |
| `POST /api/v1/gateways`, `PATCH /api/v1/gateways/{eui}` | Registrasi atau klaim, perubahan nama dan status arsip. Gunakan JSON. |
| `GET /api/v1/receptions` | `items`, `total`, `page`, `limit`, dan `snapshot_id`. Urutan terbaru dahulu. Halaman awal memuat hingga 50 baris, batas maksimum 200. |
| `GET /api/v1/analytics`, `GET /api/v1/receptions.csv` | Grafik agregat atau ekspor CSV UTF-8. Gunakan filter dan `snapshot_id` riwayat untuk populasi yang sama. |
| `GET /api/v1/settings` | Konfigurasi efektif dan lokasi berkas TOML serta SQLite |
| `GET /api/v1/system` | Metrik proses, penyimpanan dan parser untuk sesi berjalan |

`cpu_percent` mengukur waktu CPU pengguna dan sistem terhadap waktu nyata selama `cpu_interval_s`. Satu inti yang sepenuhnya sibuk bernilai 100%. Sampel baru memerlukan setidaknya satu detik. `rss_mib` adalah memori residen proses dan `db_bytes` mencakup SQLite beserta WAL. Metrik yang tidak tersedia bernilai `null` dengan keterangan di `metric_note`.

`ack` menghitung ACK UDP yang berhasil dikirim. `accepted`, `saved`, `pending`, `queue_dropped`, `failed` dan `lost` memakai satuan penerimaan radio. `pending` mencakup entri yang sedang ditulis, `lost` menjumlahkan `queue_dropped` dan `failed`. `lost_contacts` menghitung datagram yang kontaknya gagal disimpan, termasuk kontak tanpa radio. `rejected` menghitung datagram yang ditolak parser, sedangkan `rxpk_rejected` menghitung entri radio yang ditolak dalam datagram yang sah.

## Contoh audit metrik

Satu PUSH_DATA berisi dua rxpk sah sehingga push bertambah satu dan total dua. Jika kedua observasi terhubung ke satu frame logis, hanya ada satu event aplikasi. Bila benchmark mengulang dekripsi 100 kali, jumlah sampel paket tetap satu. Sebelum denominator pengirim terverifikasi tersedia, PDR harus kosong.
