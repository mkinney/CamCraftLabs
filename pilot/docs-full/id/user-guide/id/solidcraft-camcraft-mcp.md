> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Mengendalikan SolidCraft dan CamCraft dengan satu agen eksternal

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Satu klien MCP eksternal, seperti Claude Code, dapat terhubung ke kedua aplikasi desktop dalam satu percakapan. SolidCraft membuat komponennya. CamCraft mengimpor geometri yang disimpan dan memprogram pemotongannya. Ini bukan AI Chat bawaan CamCraft yang bertindak sebagai klien SolidCraft.

Panduan ini menggunakan file lokal dan dua jendela desktop yang terlihat. Panduan ini berhenti pada verifikasi perangkat lunak. Panduan ini tidak menjalankan mesin dan tidak memastikan keselamatan mesin. Contoh perintahnya sudah diperiksa terhadap kode sumber dan teks bantuan, tetapi belum dijalankan sebagai satu sesi lengkap dengan dua aplikasi. Gunakan skema alat dari versi yang Anda pasang.

## Menghubungkan kedua jendela

Pasang dahulu kedua aplikasi desktop dan CLI pasangannya. Tambahkan CLI tersebut ke `PATH`, atau gunakan path lengkap file eksekusinya di bawah. Buat folder lokal khusus untuk contoh ini. Folder tersebut harus sudah ada sebelum SolidCraft dijalankan. Ganti `/home/USER/cad-cam-demo` dengan path absolut folder itu di semua tempat di bawah. Jangan beri agen akses ke seluruh folder home Anda.

Jalankan aplikasi-aplikasi itu di terminal terpisah:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Ini adalah dua port loopback yang berbeda, bukan URL HTTP. Biarkan tetap lokal; jangan teruskan ke komputer lain atau membukanya untuk umum. SolidCraft membaca token kontrol dari file yang ditulis aplikasinya untuk port tersebut. Jangan salin token itu ke obrolan atau konfigurasi klien. Lihat [dokumentasi MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) publiknya mengenai paket dalam sandbox dan cara menemukan file token.

Untuk Claude Code, gabungkan entri berikut ke dalam `.mcp.json` milik proyek. Pertahankan entri yang sudah ada. Ganti nama file eksekusi dengan path lengkap jika perlu. Di Windows, lakukan escape pada backslash dalam path JSON menjadi `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Mulai ulang klien dan setujui kedua entri server. Setiap server yang berhadapan dengan klien berkomunikasi dengan MCP melalui stdio. Setiap CLI menjembatani ke jendela aplikasinya sendiri. Untuk klien MCP lain, gunakan format konfigurasi server stdio milik klien itu dengan perintah dan array argumen yang sama; `.mcp.json` khusus untuk Claude Code. Jangan daftarkan port-port ini sebagai endpoint Streamable HTTP.

Gunakan daftar alat pada klien untuk memastikan kedua koneksi. Minta `version {}` dan `inspect_design {}` dari SolidCraft. Minta `get_job {}` dari CamCraft. Pastikan bahwa balasannya menjelaskan jendela yang dimaksud sebelum melakukan perubahan. Klien dapat menambahkan nama server di depan nama alat. Dalam panduan ini, **SolidCraft** dan **CamCraft** menunjukkan servernya; nama dalam kode adalah alat yang disediakan masing-masing server, sebelum diberi awalan khusus klien.

Tanpa `--connect`, CamCraft membuat dokumen headless terpisah. Jendelanya tidak akan menampilkan perubahan tersebut. Server headless itu mencatat tautan model, tetapi tidak menjalankan pemantau file milik jendela.

## Contoh: pelat dengan satu lubang tembus

Gunakan dokumen contoh yang kosong, bukan pekerjaan yang sudah ada. Simpan semua pekerjaan yang ada sebelum Anda mulai. Katakan kepada agen:

> Gunakan SolidCraft untuk membuat satu pelat bersatuan milimeter, 40 kali 30 kali 10, dengan satu lubang tembus 6 mm di X20 Y15. Simpan secara lokal. Impor ke CamCraft dan siapkan satu operasi mengebor pada bahan awal yang sudah dipotong sesuai ukuran. Lakukan generate dan verifikasi, tetapi jangan lakukan post. Tanyakan dahulu sebelum mengubah mesin atau post. Berhenti pada setiap kesalahan atau Dimensi yang tidak diharapkan. Jangan kirim tangkapan layar atau data CAD ke penyedia cloud tanpa izin eksplisit dari saya.

### 1. Membuat dan menyimpan komponen di SolidCraft

Periksa bahwa satuan dokumen SolidCraft adalah milimeter. Gunakan alat `describe_command` miliknya dengan `{"id":"solid.box"}` dan `{"id":"solid.hole"}` untuk memeriksa kontrak perintah yang terpasang. [Referensi pemodelan](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) publik mendokumentasikan bentuk perintah ini. Kirim setiap baris ke **SolidCraft**, secara berurutan:

| Alat | Argumen |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Box dimulai dari sudut terendahnya, bukan dari pusatnya. Lubang tanpa `depth` menembus seluruhnya. Periksa bahwa ada satu bodi akhir, batasnya dari [0,0,0] sampai [40,30,10], dan lubangnya menembus muka atas. Periksa kesalahan fitur sebelum menyimpan. Biarkan cache model native tetap aktif saat menyimpan `.sc`. Jangan anggap pesan berhasil dari suatu alat sebagai bukti bahwa bentuknya benar.

CamCraft membaca kontainer `.sc` dan `.solidcraft`, tetapi hanya geometri akhirnya yang tersimpan dalam cache. CamCraft tidak memutar ulang parameter, sketsa, atau riwayat fitur SolidCraft. Pembaca yang ada saat ini mensyaratkan:

- satu bodi B-rep akhir, bukan beberapa bodi, bodi mesh, atau instans perakitan;
- bodi milik root desain, bukan bodi di dalam komponen. CamCraft menolak bodi dari desain tertaut, salinan yang ditempatkan, atau komponen yang dipindahkan, dengan menyebutkan namanya. CamCraft belum menerapkan penempatan komponen (#6707).
- satuan dokumen `mm`, `cm`, `m`, `in`, atau `ft` (ukuran model benar pada masing-masing satuan);
- cache valid yang digest SHA-256 dokumen dan payload-nya cocok;
- tata letak kontainer/cache yang didukung dan pengodean bodi `SCBREP05`.

Tata letak cache saat ini adalah `solidcraft-model-cache/8` dan `solidcraft-model-cache/10`, dengan producer `solidcraft-truck-adapter/4`. Hasil simpan SolidCraft yang lebih baru bisa tidak kompatibel meskipun ekstensinya `.sc`. Baca pesan penolakannya; jangan mengakalinya atau mengganti ekstensinya.

Jika impor native ditolak, gunakan `export` pada **SolidCraft** dengan `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Kemudian gunakan path STEP tersebut untuk impor dan tautan CamCraft di bawah. Ekspor hanya komponen yang dimaksud jika desain memiliki bodi lain; gunakan filter ekspor `bodies` milik SolidCraft dengan nama bodi yang sebenarnya. STEP adalah serah terima geometri, bukan transfer riwayat parametrik atau antaraplikasi. Salinan STEP dari desain yang memiliki komponen (desain tertaut, salinan yang ditempatkan, atau komponen yang dipindahkan) adalah file STEP perakitan. CamCraft menolaknya dengan menyebutkan namanya jika perakitan itu memindahkan, memutar, atau mengulang suatu komponen, karena CamCraft belum menerapkan penempatan perakitan (#6707).

### 2. Mengimpor dan memeriksa tautan di CamCraft

Kirim panggilan berikut ke **CamCraft**. Saat diminta di jendela, izinkan pembacaan hanya untuk file yang persis itu:

| Alat | Argumen |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Impor dari file sudah langsung menautkan model. Pada `get_job`, periksa `models[].source`: di situ tercatat `path` dan `sha256`. Pastikan Dimensi dan orientasinya di jendela. Nama yang sudah dipakai oleh suatu model akan memperbarui model tersebut, jadi jangan gunakan lagi `Plate` untuk komponen yang tidak terkait.

Untuk menautkan model yang sudah ada secara eksplisit, gunakan `set_model_link` pada **CamCraft** dengan `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Ini mencatat digest file saat ini; file tersebut **tidak** diimpor. Gunakan `import_model` untuk menyinkronkan geometri yang berbeda sebelum mengatur tautan. Untuk berhenti memantau, gunakan `{"model":"Plate","path":null}` dengan alat yang sama. `set_model_link` ada dalam registri yang disusun oleh `tools.rs::all()`. `LinkWatch` adalah layanan internal jendela, bukan alat MCP untuk dipanggil.

### 3. Membuat operasi mengebor di CamCraft

Contoh ini dimulai dengan bahan awal yang ukurannya sudah sama dengan kotak luar pelat. Contoh ini tidak meratakan muka benda kerja dan tidak mengefrais sisi luarnya. Periksa dahulu pilihan mesin contoh dan setujui secara manual. Mesin itu adalah templat perangkat lunak, bukan definisi mesin fisik Anda yang sudah dikonfirmasi.

| Alat | Argumen |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Pastikan bahwa `DR-0600` adalah mata bor 6 mm dalam katalog yang terpasang. Sebelum generate, periksa panjang jangkauan pahat, pemegang pahat, kecepatan pemakanan, putaran spindel, koordinat lubang, kedalaman, lebih tembus, benda kerja, dan WCS. WCS di sini adalah sudut atas pelat. `detect_holes` mengisi operasi Drill, Bore, atau Thread (ulir) yang sudah ada; argumennya adalah `name` operasi, bukan model. Periksa bahwa yang ditemukan tepat lubang yang dimaksud. Jangan lanjutkan jika daftar lubang kosong atau tidak sesuai harapan.

Sebagai gantinya, untuk komponen yang memiliki pocket, `detect_pockets` pada **CamCraft** dengan `{"model":"Plate"}` menampilkan daftar pocket dan alur yang dikenali tanpa membuat operasi. Setelah memeriksanya, panggil dengan `index` fitur yang dikembalikan sebagai `create`, `tool` dokumen yang kompatibel, dan `name` operasi. Misalnya, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` hanya valid setelah pahat tersebut ditambahkan dan fitur 0 sudah dipastikan. Pelat berlubang tembus ini tidak memerlukan operasi pocket. Pengenalan ini menggunakan geometri, bukan jaminan bahwa setiap fitur CAD berpadanan dengan operasi CAM.

### 4. Generate, verifikasi, dan simpan di CamCraft

| Alat | Argumen |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Baca setiap catatan generate dan temuan verifikasi. `verify` melaporkan `ok`, `held_by`, temuan operasi, dan `gate` tingkat program. Pertukaran MCP yang berhasil bukan berarti verifikasinya lulus. Berhenti jika ada penolakan, lintasan pahat yang kedaluwarsa, peringatan yang memblokir, atau gate yang gagal. Perbaiki penyebabnya dan verifikasi lagi; jangan hapus pemeriksaan keselamatan agar lulus. Setujui penulisan file proyek saat diminta. Simpan proyek `.cc` terpisah dari file CAD.

## Mengubah file CAD tanpa mengubah program secara diam-diam

Simpan perubahan geometri yang disengaja di SolidCraft ke path `.sc` yang sama. Untuk cara cadangan dengan STEP, ekspor STEP lagi ke path STEP tertaut yang sama; menyimpan `.sc` saja tidak mengubah file STEP tersebut.

Selama proyek CamCraft terbuka di jendela desktop, `LinkWatch` memeriksa file tertaut kira-kira sekali setiap detik. Digest diperiksa setelah ada perubahan ukuran atau waktu modifikasi. SHA-256 baru akan memasukkan impor ulang dengan nama model yang sama ke antrean melalui `UpdateModel`. Operasi yang terpengaruh menjadi **Stale**; benda kerja yang dibuat dari model itu juga diperbarui. Tidak ada yang dibuat ulang atau di-post dengan sendirinya. Sumber yang hilang atau tidak dapat dibaca membiarkan model lama tetap di tempatnya dan masalahnya dilaporkan. Tunggu sampai impor selesai dan periksa keadaan model dan operasi dengan `get_job` sebelum melanjutkan.

Periksa kembali pilihan fitur dan jalankan `detect_holes` lagi setelah mengedit lubang. Untuk pengeditan pocket, periksa `detect_pockets` lagi serta tinjau geometri dan kedalaman operasinya. Setelah itu, lakukan pembuatan dan verifikasi lagi secara eksplisit. CamCraft headless tidak memiliki pemantau otomatis: ulangi sendiri `import_model` dengan nama model yang sama. Jalur absolut menghindari ambiguitas; tautan yang relatif terhadap jendela diselesaikan berdasarkan folder proyek yang tersimpan.

## Pemilihan muka mengikuti nama SolidCraft

Desain `.sc` SolidCraft (format cache model 10) menyimpan nama SolidCraft setiap muka di samping facet model. File format 10 yang nama-namanya tidak cocok dengan facet diimpor seperti sebelumnya, dan satu pesan catatan diberikan.

Saat model diimpor ulang, pilihan muka atau patch pada suatu operasi mengikuti mukanya berdasarkan nama SolidCraft. Pilihan hanya mengikuti jika nama-nama itu tidak menyisakan keraguan: tepat satu muka baru dari jenis yang sama memiliki nama-nama yang sama. Tindakan mengikuti ini termasuk dalam langkah urungkan dari pembaruan tersebut.

Operasi dengan pilihan yang telah mengikuti mendapat baris tinjauan. Baris tinjauan itu menahan post sampai Anda menandai operasi tersebut sudah ditinjau. Setiap pilihan yang tidak dapat mengikuti disebutkan dalam pesan impor ulang dan dalam kunci `picks` pada hasil `import_model`. Pilih kembali muka-muka tersebut. File proyek menyimpan catatan muka sumber dari model di bawah kunci opsional `source_faces`.

## Batasan urungkan, persetujuan, dan privasi

- **Dua tumpukan urungkan:** `undo {}` CamCraft hanya mengubah riwayat CamCraft. `undo {}` SolidCraft hanya mengubah riwayat SolidCraft. Percakapan bukanlah transaksi terdistribusi. **Undo Turn** pada AI Chat CamCraft tidak mengurungkan perubahan SolidCraft yang dibuat oleh klien eksternal. Periksa kedua aplikasi sebelum mengurungkan; seseorang bisa saja telah melakukan pengeditan di antara panggilan agen.
- **File terpisah satu sama lain:** mengurungkan impor tidak mengurungkan penyimpanan SolidCraft. Pemantau jendela tidak langsung menerapkan kembali digest file yang sama itu setelah tindakan urungkan; perubahan file berikutnya dapat memicu impor lagi. Simpan geometri CAD yang dipulihkan secara eksplisit jika itu adalah keadaan bersama yang dimaksudkan.
- **Konfirmasi manual:** biarkan mekanisme persetujuan pada klien eksternal tetap aktif. Wajibkan konfirmasi eksplisit untuk `post`, `load_machine`, dan `edit_machine`, dengan argumen persisnya terlihat. Gerbang jendela langsung CamCraft tidak pernah menyetujui otomatis panggilan-panggilan tersebut. Perubahan file dan limit juga dapat memunculkan permintaan konfirmasi. Ketika panggilan yang digerbangi berjalan terhadap jendela langsung, CamCraft membuka dialog `"Approve <tool>?"` di jendela CamCraft dan menolak panggilan itu sampai Anda menyetujuinya di sana, setelah itu klien harus mengirim panggilan yang sama lagi dengan argumen yang sama (jika ada dialog CamCraft lain yang terbuka, tutup dahulu lalu coba lagi). Server headless tidak menyediakan antarmuka persetujuan jendela ini; jangan menganggap server tersebut menyediakannya. Panduan ini tidak melakukan panggilan `post`. Sebelum post apa pun di kemudian hari, seseorang harus mengonfirmasi mesin, kontrol, post, pencekam benda kerja, pahat, nilai offset kerja dan offset pahat (termasuk kompensasi panjang pahat), serta jalur keluaran. Verifikasi perangkat lunak tidak dapat menyertifikasi mesin.
- **Privasi cloud:** koneksi MCP lokal tidak membuat agen eksternal menjadi lokal. Argumen dan balasan alat dapat mengirim parameter CAD, nama, dimensi, jalur file, dan tangkapan layar ke penyedia modelnya. Dapatkan izin eksplisit untuk data tersebut sebelum menggunakan model cloud. Jika tidak, gunakan agen dan model yang benar-benar lokal/offline. Periksa pengaturan jaringan, pencatatan log, dan retensi milik klien itu sendiri. Simpan file serah terima CAD di disk lokal; jangan tempelkan byte mentahnya ke dalam percakapan.
- **Tidak ada gerbang privasi yang diwariskan:** `ai_offline_only` di dalam aplikasi CamCraft, sakelar pemilihan/tangkapan layar, dan batas balasan penyedia tidak mengendalikan klien eksternal. Jangan menganggap klien tersebut membuang blok gambar atau menerapkan kebijakan cloud per server yang diusulkan. Nonaktifkan alat yang mengembalikan gambar di klien eksternal kecuali sudah disetujui. Tinjau juga panggilan hanya-baca: membaca desain dapat mengungkapkan isinya bahkan ketika tidak ada file yang berubah.

## Sumber dan bacaan lebih lanjut

Kontrak CamCraft diperiksa pada `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registri dan skema alat](../../crates/app/src/mcp/tools.rs), [alat tautan model](../../crates/app/src/mcp/model_link_tools.rs) miliknya, dan [referensi alat yang dihasilkan](../agents/mcp-tools.md).
- [Jembatan CLI](../../crates/app/src/mcp/bridge.rs), [opsi awal](start-options.md), dan [gerbang persetujuan langsung](../../crates/app/src/mcp/live.rs).
- [Pembaca native SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [pembatasan cache](../../crates/kernel/src/solidcraft/cache.rs), dan [pemantau tautan jendela](../../crates/ui/src/model_link_watch.rs).

Dokumentasi MCP publik dan referensi pemodelan SolidCraft ditautkan di atas pada `69ac4646de58dc64befd804157e95120a1622803`. Bacalah untuk mengetahui perubahan pada versi yang terpasang. Ini adalah referensi antarmuka, bukan bukti bahwa panduan ini telah dijalankan pada kedua aplikasi.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
