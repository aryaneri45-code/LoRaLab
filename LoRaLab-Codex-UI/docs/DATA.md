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

## Inspeksi LoRaWAN v0.3

- Inspektor menggunakan struktur TS001-1.0.4 Major 0 untuk `JoinRequest`, `UnconfirmedDataUp` dan `ConfirmedDataUp`. `parse_status` bernilai `ok`, `malformed`, `unsupported` atau `unavailable`. `ok` menunjukkan struktur terbaca. CRC radio tetap mengikuti `rxpk.stat`. `mic_status` bernilai `not_checked` untuk frame baru atau `unavailable` untuk penerimaan pra-parser.
- `GET /api/v1/receptions/{id}` mengembalikan bidang radio riwayat dan objek `frame`. ID adalah ID SQLite dari `GET /api/v1/receptions`. ID yang tidak dikenal mengembalikan `404 NOT_FOUND`. Pada `GET /api`, `rows[].id` adalah nomor urut sesi dan objek `frame` muncul setelah penguraian. Paket langsung memakai metadata dari snapshot sesi.
- Objek `frame` memuat `parser_version`, `parse_status`, `mic_status`, `reason`, `mtype`, `major`, `join_eui`, `dev_eui`, `dev_nonce`, `dev_addr`, `fctrl`, `fcnt16`, `fopts_len`, dan `fport`. Nilai tidak terbaca atau tidak berlaku adalah `null`. EUI dan DevAddr ditulis sebagai teks hex huruf kecil berlebar tetap. `fcnt16` hanya 16 bit terbawah dari penghitung frame. `fopts_len` adalah panjang yang dinyatakan FCtrl, termasuk ketika opsi terpotong.
- Filter `mtype` dan `parse_status` berlaku pada riwayat, analitik dan CSV bersama `snapshot_id`. `mtype` menerima nama di atas serta `JoinAccept`, `UnconfirmedDataDown`, `ConfirmedDataDown`, `Reserved` dan `Proprietary`. Tambahkan `include_frame=1` khusus ke rute CSV untuk menyertakan kolom objek `frame` dengan `schema_version=2`. CSV bawaan tetap memakai skema ekspor 1.
- Migrasi SQLite dari `user_version=1` ke `2` mengisi satu baris `frame_metadata` per penerimaan lama dengan `parse_status=unavailable`, `reason=payload_unavailable` dan `parser_version=null`. Riwayat lama hanya punya metadata radio sehingga frame tidak dapat diurai ulang.

### Kontrak byte sementara

Transport Semtech UDP mendekode Base64 `rxpk.data` sekali. Setelah ukuran cocok dalam rentang 1–255 byte, transport menyerahkan PHYPayload dalam urutan byte radio dari MHDR hingga oktet terakhir. Upaya pengiriman UDP ACK mendahului inspeksi MAC. `lorawan::inspect` meminjam slice secara sinkron. Mode monitor melepas payload sebelum kontak masuk antrean SQLite. Mode aktif v0.4 memakai slice byte asli selama transaksi penerimaan dan keputusan jaringan. Metadata SQLite dan HTTP tidak memuat payload, FOpts, FRMPayload atau oktet MIC.

## Jaringan Class A v0.4

- `GET /api` dan `GET /api/v1/settings` melaporkan `mode` efektif. `GET /api/v1/network` mengembalikan profil tersimpan, perangkat, sesi, permintaan join, upaya downlink dan keputusan uplink dalam satu snapshot. Opsional `device=<DevEUI>` membatasi hasil. EUI atau filter rusak menghasilkan 400 dan perangkat yang tidak dikenal menghasilkan 404. Daftar memuat hingga 128 perangkat dan 50 entri terbaru pada tiap jenis aktivitas.
- `device_profiles` dan `devices` menyimpan identitas, parameter dan referensi AppKey. Sesi merujuk konfigurasi perangkat yang tetap serta JoinNonce dan DevNonce untuk derivasi NwkSKey dengan lrwn. Nomor sesi dipakai sebagai JoinNonce yang persisten dan monoton dalam satu basis data. `network_sessions` menyimpan FCntUp terakhir dan FCntDown berikut yang tersedia. Kunci disimpan di berkas privat terpisah.
- `join_requests` menautkan penerimaan ke keputusan dan, bila diterima, satu sesi pending. `downlink_attempts` merekam RX1/RX2, gateway, `target_tmst` u32 dalam mikrodetik serta `target_at` dalam UTC milidetik yang diperkirakan dari waktu kedatangan. `queued` berarti gateway mengakui antrean. Bukti sesi adalah autentikasi uplink yang memenuhi syarat setelah target RX. Timeout, kegagalan kirim dan penolakan gateway memiliki status terpisah.
- `logical_frames` unik pada (`network_session_id`, `fcnt_up`). `uplink_decisions` menautkan observasi sah dan pengulangan yang diizinkan ke frame yang sama. Frame dengan muatan aplikasi pada FPort 1–223 membawa penanda kelayakan. Tidak ada PHYPayload, FRMPayload atau materi kunci di respons jaringan. Metadata parser v0.3 tetap menggunakan `mic_status=not_checked` pada lapisan inspeksi.
- Migrasi v3 menambah tabel jaringan dalam transaksi peningkatan skema, termasuk saat memulai dari skema 1 atau 2. Cadangan dari masa sebelum perubahan hanya dapat mengembalikan keadaan penghitung pada waktu cadangan. Gunakan mode monitor untuk memeriksa cadangan yang lebih lama.

## Event aplikasi dan sensor v0.5

| Metode dan rute | Perilaku |
|---|---|
| `GET /api/v1/applications`, `GET /api/v1/devices` | Daftar aplikasi dan perangkat jaringan dengan status arsip serta binding terbuka. |
| `POST /api/v1/applications`, `PATCH /api/v1/applications/{id}` | Buat atau ubah `name`. Arsipkan dengan `{"archived":true}`. Arsip mengakhiri binding terbuka dan mempertahankan riwayat. |
| `GET /api/v1/devices/{DevEUI}/bindings` | Daftar periode binding, dari yang terbaru, termasuk yang telah berakhir. |
| `POST /api/v1/devices/{DevEUI}/bindings`, `PATCH /api/v1/devices/{DevEUI}/bindings` | POST membuat binding awal dan mengembalikan `409 BINDING_OVERLAP` jika masih ada binding aktif. PATCH menutup periode lama dan membuka yang baru secara atomik. Kirim `application_id:null` di PATCH untuk mengakhiri binding. Bidang opsional `profile_version:1` mengaktifkan fixture DHT22 di mode uji lokal. |
| `GET /api/v1/events`, `GET /api/v1/readings` | Daftar event dengan hasil aktif dalam snapshot. Daftar pembacaan hanya memuat hasil decoder sah. |
| `GET /api/v1/events/{id}`, `GET /api/v1/events/{id}/revisions` | Detail hasil hingga `snapshot_id` dan daftar revisi. Detail berisi `observations` yang bisa dipaginasi serta status ketersediaan sumber pemrosesan ulang. |
| `GET /api/v1/events.csv` | Ekspor semua halaman untuk filter dan snapshot event yang sama, dengan kolom versi decoder, revisi, status dan satuan. |
| `POST /api/v1/events/{id}/reprocess` | Di mode uji lokal, kirim `expected_revision` yang tampil pada detail. Fixture yang masih tersimpan menghasilkan revisi baru dengan decoder asal. Konflik revisi atau sumber hilang mengembalikan 409. |

- Daftar memakai `items`, `total`, `page` dan `limit`. Ukuran bawaan 50 dan maksimum 200. Rute event, pembacaan dan CSV berbagi filter `application_id`, `device_id` (DevEUI), `from`, `to` dan `snapshot_id`. Waktu mulai inklusif dan akhir eksklusif. Kolom `received_at` memakai UTC milidetik, dengan padanan ISO 8601 di `received_at_utc`.
- Satu `event_id` sama dengan ID frame logisnya. Binding berlaku pada interval `[valid_from, valid_to)` dan dipilih pada penerimaan pertama. Frame sah tanpa binding melewati lapisan aplikasi. Setiap event mempertahankan `application_id`, `session_id`, `device_id`, `fcnt`, `fport` dan `first_reception_id`. Detail menautkan setiap penerimaan yang berkorelasi melalui ID penerimaan dan EUI gateway.
- FPort kosong dan 0 berstatus `skipped`. Port aplikasi yang belum didukung atau FPort 1 tanpa profil yang tersedia berstatus `deferred`. Decoder versi 1 menerima empat byte big-endian, menyimpan suhu bertanda dalam seperseratus °C dan kelembapan dalam seperseratus persen RH. Panjang salah atau RH di atas 100 persen berstatus `invalid`. Nilai keluar sebagai `temperature_c` dan `humidity_pct`, keduanya null jika pembacaan gagal. Opsi fixture memakai uplink lokal yang lolos validasi jaringan. Format untuk firmware lapangan memerlukan profil yang telah diverifikasi.
- `revision` dimulai dari 1. `snapshot_id` adalah batas ID hasil pemrosesan untuk menstabilkan filter, halaman dan CSV meski event bertambah atau diproses ulang. Grafik Sensor memakai event pada halaman aktif dan memberi celah pada nilai kosong. Ekspor mencakup seluruh halaman dalam snapshot filter tersebut.
- Retensi plaintext fixture bawaan mati. `retain_fixture:true` pada binding profil 1 mengizinkan penyimpanan byte fixture lokal yang tervalidasi untuk percobaan revisi. API dan CSV hanya menyajikan metadata dan nilai terurai. Mode monitor dan radio tidak bisa memproses ulang fixture. Jika byte telah dilepas, rute revisi memberi `409 FIXTURE_UNAVAILABLE`.
- Skema 4 menambah tabel aplikasi, binding, profil decoder, event, pembacaan dan retensi fixture dalam satu migrasi. Frame sebelum migrasi masih tersedia di histori jaringan. Event aplikasi dibuat saat ada binding efektif, sehingga migrasi tidak mengisi event historis secara retroaktif.

Contoh event sintetis untuk fixture `0b86206c`:

```json
{
  "event_id": 1,
  "logical_frame_id": 1,
  "session_id": 1,
  "device_id": "0102030405060708",
  "application_id": 1,
  "profile_version": 1,
  "revision": 1,
  "fport": 1,
  "fcnt": 0,
  "received_at": 1798531200000,
  "decode_status": "decoded",
  "reason": null,
  "sensor_bytes": 4,
  "temperature_c": 29.5,
  "humidity_pct": 83.0,
  "source": "simulator"
}
```

## Contoh audit metrik

Satu PUSH_DATA berisi dua rxpk sah sehingga push bertambah satu dan total dua. Jika kedua observasi terhubung ke satu frame logis, hanya ada satu event aplikasi. Bila benchmark mengulang dekripsi 100 kali, jumlah sampel paket tetap satu. Sebelum denominator pengirim terverifikasi tersedia, PDR harus kosong.
