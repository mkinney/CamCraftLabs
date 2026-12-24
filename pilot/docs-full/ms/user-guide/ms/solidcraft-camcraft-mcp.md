> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Kendalikan SolidCraft dan CamCraft dengan satu ejen luaran

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Satu klien MCP luaran, seperti Claude Code, boleh bersambung dengan kedua-dua aplikasi desktop dalam satu perbualan. SolidCraft membuat bahagian. CamCraft mengimport geometri yang disimpan dan memprogramkan pemotongannya. Ini bukan AI Chat terbina dalam CamCraft yang bertindak sebagai klien SolidCraft.

Panduan ini menggunakan fail setempat dan dua tetingkap desktop yang kelihatan. Ia berhenti pada pengesahan perisian. Ia tidak menjalankan mesin atau menentukan keselamatan mesin. Contoh perintah telah disemak berbanding kod sumber dan bantuan, bukan diuji sebagai sesi dua aplikasi yang lengkap. Gunakan skema alat bagi versi yang anda pasang.

## Sambungkan kedua-dua tetingkap

Mula-mula, pasang kedua-dua aplikasi desktop dan CLI yang sepadan. Letakkan CLI pada `PATH`, atau gunakan laluan penuh fail boleh laksananya di bawah. Cipta folder setempat khusus untuk contoh ini. Folder itu mesti wujud sebelum SolidCraft dimulakan. Gantikan `/home/USER/cad-cam-demo` dengan laluan mutlaknya di semua tempat di bawah. Jangan beri ejen akses kepada seluruh folder utama anda.

Mulakan aplikasi dalam terminal berasingan:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Ini ialah dua port gelung balik (loopback) yang berbeza, bukan URL HTTP. Kekalkannya secara setempat; jangan majukannya ke komputer lain atau dedahkannya kepada umum. SolidCraft membaca token kawalan daripada fail yang ditulis oleh aplikasinya untuk port tersebut. Jangan salin token itu ke dalam sembang atau konfigurasi klien. Lihat [dokumentasi MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) awamnya untuk pakej kotak pasir (sandbox) dan cara fail token ditemukan.

Untuk Claude Code, gabungkan entri ini ke dalam `.mcp.json` projek. Kekalkan sebarang entri sedia ada. Gantikan nama fail boleh laksana dengan laluan penuh jika perlu. Pada Windows, lepaskan (escape) garis miring belakang dalam laluan JSON sebagai `\\`.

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

Mulakan semula klien dan luluskan kedua-dua entri pelayan. Setiap pelayan yang berhadapan dengan klien berkomunikasi dalam MCP melalui stdio. Setiap CLI menjadi jambatan ke tetingkap aplikasinya sendiri. Untuk klien MCP lain, gunakan format konfigurasi pelayan stdionya dengan perintah dan tatasusunan argumen yang sama; `.mcp.json` adalah khusus untuk Claude Code. Jangan daftarkan port ini sebagai titik akhir Streamable HTTP.

Gunakan senarai alat klien untuk memastikan kedua-dua sambungan. Minta SolidCraft untuk `version {}` dan `inspect_design {}`. Minta CamCraft untuk `get_job {}`. Pastikan balasan menerangkan tetingkap yang dimaksudkan sebelum membuat perubahan. Klien boleh meletakkan nama pelayan sebagai awalan pada nama alat. Dalam panduan ini, **SolidCraft** dan **CamCraft** mengenal pasti pelayan; nama dalam kod ialah alat yang diterbitkan oleh setiap pelayan, sebelum awalan khusus klien.

Tanpa `--connect`, CamCraft mencipta dokumen tanpa antara muka (headless) yang berasingan. Tetingkapnya tidak akan menunjukkan suntingan tersebut. Pelayan tanpa antara mukanya merekodkan pautan model tetapi tidak menjalankan pemantau fail tetingkap.

## Contoh: plat dengan satu lubang tembus

Gunakan dokumen contoh yang kosong, bukan kerja sedia ada. Simpan sebarang kerja sedia ada sebelum anda bermula. Beritahu ejen:

> Gunakan SolidCraft untuk membuat satu plat dalam unit milimeter, 40 kali 30 kali 10, dengan satu lubang tembus 6 mm pada X20 Y15. Simpannya secara setempat. Import ke dalam CamCraft dan sediakan satu operasi gerudi pada bahan kosong yang telah disediakan saiznya. Jana dan sahkan, tetapi jangan jalankan pascapemproses. Tanya sebelum membuat perubahan pada mesin atau pascapemproses. Berhenti pada setiap ralat atau dimensi yang tidak dijangka. Jangan hantar tangkapan skrin atau data CAD kepada penyedia awan tanpa kebenaran jelas daripada saya.

### 1. Buat dan simpan bahagian dalam SolidCraft

Semak bahawa unit dokumen SolidCraft ialah milimeter. Gunakan alat `describe_command` dengan `{"id":"solid.box"}` dan `{"id":"solid.hole"}` untuk menyemak kontrak perintah yang dipasang. [Rujukan pemodelan](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) awam mendokumenkan bentuk perintah ini. Hantar setiap baris kepada **SolidCraft**, mengikut urutan:

| Alat | Argumen |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Kotak bermula pada bucu rendahnya, bukan pusatnya. Lubang tanpa `depth` menembusi keseluruhan. Semak bahawa terdapat satu jasad akhir, sempadan dari [0,0,0] hingga [40,30,10], dan lubang menembusi muka atas. Periksa ralat ciri sebelum menyimpan. Pastikan cache model asli kekal didayakan semasa menyimpan `.sc`. Jangan anggap mesej kejayaan sesuatu alat sebagai bukti bentuk tersebut.

CamCraft membaca bekas (container) `.sc` dan `.solidcraft`, tetapi hanya geometri akhir yang dicachekan di dalamnya. Ia tidak memainkan semula parameter, lakaran atau sejarah ciri SolidCraft. Pembaca semasa memerlukan:

- satu jasad B-rep akhir, bukan berbilang jasad, jasad jejaring atau tika pemasangan;
- jasad pada akar reka bentuk, bukan jasad dalam komponen. CamCraft menolak jasad reka bentuk terpaut, salinan yang diletakkan atau komponen yang dialihkan, dengan menyebut namanya. Ia belum menggunakan peletakan komponen (#6707).
- unit dokumen `mm`, `cm`, `m`, `in` atau `ft` (model mempunyai saiz sebenarnya dalam setiap satu);
- cache yang sah dengan digest SHA-256 dokumen dan muatan yang sepadan;
- susun atur bekas/cache yang disokong dan pengekodan jasad `SCBREP05`.

Susun atur cache semasa ialah `solidcraft-model-cache/8` dan `solidcraft-model-cache/10`, dengan penghasil `solidcraft-truck-adapter/4`. Simpanan SolidCraft yang lebih baharu boleh menjadi tidak serasi walaupun sambungan failnya ialah `.sc`. Baca mesej penolakan; jangan pintasnya atau menamakan semula sambungan fail.

Jika import asli ditolak, gunakan `export` **SolidCraft** dengan `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Kemudian gunakan laluan STEP itu untuk import dan pautan CamCraft di bawah. Eksport hanya bahagian yang dimaksudkan apabila reka bentuk mempunyai jasad lain; gunakan penapis eksport `bodies` SolidCraft dengan nama jasad yang sebenar. STEP ialah serahan geometri, bukan pemindahan sejarah parametrik atau antara aplikasi. Salinan STEP bagi reka bentuk dengan komponen (reka bentuk terpaut, salinan yang diletakkan atau komponen yang dialihkan) ialah fail STEP pemasangan. CamCraft menolaknya dengan menyebut namanya apabila pemasangan itu mengalihkan, memusingkan atau mengulang sesuatu bahagian, kerana ia belum menggunakan peletakan pemasangan (#6707).

### 2. Import dan periksa pautan dalam CamCraft

Hantar panggilan ini kepada **CamCraft**. Apabila digesa dalam tetingkap, benarkan pembacaan fail yang tepat itu sahaja:

| Alat | Argumen |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Import daripada fail sudah memautkan model. Dalam `get_job`, periksa `models[].source`: ia merekodkan `path` dan `sha256`. Pastikan dimensi dan orientasi dalam tetingkap. Nama yang sudah digunakan oleh sesuatu model akan mengemas kini model itu, jadi jangan gunakan semula `Plate` untuk bahagian yang tidak berkaitan.

Untuk memautkan model sedia ada secara jelas, gunakan `set_model_link` **CamCraft** dengan `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Ini merekodkan digest fail semasa; ia **tidak** mengimport fail tersebut. Gunakan `import_model` untuk menyegerakkan geometri yang berbeza sebelum menetapkan pautan. Untuk berhenti memantau, gunakan `{"model":"Plate","path":null}` dengan alat yang sama. `set_model_link` berada dalam daftar yang dihimpunkan oleh `tools.rs::all()`. `LinkWatch` ialah perkhidmatan tetingkap dalaman, bukan alat MCP untuk dipanggil.

### 3. Buat operasi gerudi dalam CamCraft

Contoh ini bermula dengan bahan kosong yang saiznya sudah mengikut kotak luar plat. Ia tidak meratakan muka bahan kerja atau mengisar bahagian luarnya. Mula-mula, periksa dan luluskan pilihan mesin contoh secara manual. Ia ialah templat perisian, bukan takrifan yang disahkan bagi mesin fizikal anda.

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

Pastikan bahawa `DR-0600` ialah gerudi 6 mm dalam katalog yang dipasang. Semak jangkauan, pemegang mata alat, kadar suapan, kelajuan pengumpar, koordinat lubang, kedalaman, lebihan tembus, bahan kerja dan WCS sebelum penjanaan. WCS di sini ialah bucu atas plat. `detect_holes` mengisi operasi gerudi (Drill), menggerek (Bore) atau bebenang (Thread) yang sedia ada; argumennya ialah `name` operasi, bukan model. Semak bahawa ia menemukan tepat lubang yang dimaksudkan. Jangan teruskan dengan senarai lubang yang kosong atau tidak dijangka.

Sebaliknya, untuk bahagian yang mempunyai poket, `detect_pockets` **CamCraft** dengan `{"model":"Plate"}` menyenaraikan poket dan lurah yang dikenali tanpa mencipta operasi. Selepas pemeriksaan, panggilnya dengan `index` ciri yang dikembalikan sebagai `create`, `tool` (mata alat) dokumen yang serasi, dan `name` operasi. Contohnya, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` hanya sah selepas mata alat itu ditambah dan ciri 0 disahkan. Plat berlubang tembus ini tidak memerlukan operasi poket. Pengecaman menggunakan geometri, bukan jaminan bahawa setiap ciri CAD dipetakan kepada operasi CAM.

### 4. Jana, sahkan dan simpan dalam CamCraft

| Alat | Argumen |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Baca setiap nota penjanaan dan dapatan pengesahan. `verify` melaporkan `ok`, `held_by`, dapatan operasi dan `gate` pada peringkat program. Pertukaran MCP yang berjaya bukanlah pengesahan yang lulus. Berhenti jika terdapat penolakan, laluan lapuk, amaran penyekat atau gate yang gagal. Betulkan puncanya dan sahkan semula; jangan buang semakan keselamatan untuk mendapatkan kelulusan. Luluskan penulisan projek apabila digesa. Simpan projek `.cc` yang disimpan berasingan daripada fail CAD.

## Ubah fail CAD tanpa mengubah program secara senyap

Simpan perubahan geometri yang disengajakan dalam SolidCraft ke laluan `.sc` yang sama. Untuk kaedah sandaran STEP, eksport STEP sekali lagi ke laluan STEP terpaut yang sama; menyimpan `.sc` sahaja tidak mengubah fail STEP itu.

Semasa projek CamCraft dibuka dalam tetingkap desktop, `LinkWatch` menyemak fail terpaut kira-kira sekali sesaat. Ia menyemak digest selepas perubahan saiz atau masa pengubahsuaian. SHA-256 yang baharu memasukkan import semula ke dalam baris gilir di bawah nama model yang sama melalui `UpdateModel`. Operasi yang terjejas menjadi **Stale**; bahan kerja yang dibuat daripada model itu turut dikemas kini. Tiada apa-apa yang dijana semula atau dipascaproses dengan sendirinya. Sumber yang hilang atau tidak boleh dibaca mengekalkan model lama dan melaporkan masalah itu. Tunggu sehingga import selesai dan periksa keadaan model serta operasi dengan `get_job` sebelum meneruskan.

Semak semula pemilihan ciri dan jalankan `detect_holes` sekali lagi selepas lubang disunting. Bagi suntingan poket, periksa `detect_pockets` sekali lagi dan semak geometri serta kedalaman operasinya. Kemudian jana dan sahkan sekali lagi secara eksplisit. CamCraft tanpa tetingkap (headless) tidak mempunyai pemerhati automatik: ulang `import_model` dengan nama model yang sama oleh anda sendiri. Laluan mutlak mengelakkan kekaburan; pautan relatif daripada tetingkap ditentukan berdasarkan folder projek yang disimpan.

## Pemilihan muka mengikut nama SolidCraft

Reka bentuk `.sc` SolidCraft (format cache model 10) menyimpan nama SolidCraft bagi setiap muka di sisi faset model. Fail format 10 yang nama-namanya tidak sepadan dengan faset diimport seperti sebelumnya, dengan satu nota.

Semasa model diimport semula, pemilihan muka atau tampalan (patch) bagi sesuatu operasi mengikut mukanya melalui nama SolidCraft. Pemilihan hanya mengikut apabila nama-nama itu tidak meninggalkan sebarang keraguan: tepat satu muka baharu daripada jenis yang sama mempunyai nama yang sama. Tindakan mengikut itu ialah sebahagian daripada langkah buat asal bagi kemas kini tersebut.

Operasi yang mempunyai pemilihan yang telah mengikut mendapat satu baris semakan. Baris semakan itu menahan pascapemproses sehingga anda menandakan operasi tersebut sebagai telah disemak. Setiap pemilihan yang tidak dapat mengikut disebut namanya dalam mesej import semula dan dalam kunci `picks` pada hasil `import_model`. Pilih muka-muka itu sekali lagi. Fail projek menyimpan rekod muka sumber bagi model di bawah kunci pilihan `source_faces`.

## Buat asal, kelulusan dan sempadan privasi

- **Dua tindanan buat asal:** `undo {}` CamCraft hanya mengubah sejarah CamCraft. `undo {}` SolidCraft hanya mengubah sejarah SolidCraft. Sesuatu perbualan bukan transaksi teragih. **Undo Turn** dalam AI Chat CamCraft tidak membuat asal perubahan SolidCraft yang dibuat oleh klien luaran. Periksa kedua-dua aplikasi sebelum membuat asal; seseorang mungkin telah membuat suntingan di antara panggilan ejen.
- **Fail adalah berasingan:** membuat asal sesuatu import tidak membuat asal simpanan SolidCraft. Pemerhati tetingkap tidak serta-merta menggunakan semula digest fail yang sama itu selepas buat asal; perubahan fail yang lain boleh mencetuskan import lain. Simpan geometri CAD yang dipulihkan secara eksplisit jika itulah keadaan yang hendak dikongsi.
- **Pengesahan manual:** biarkan fungsi meminta kelulusan pada klien luaran sentiasa dihidupkan. Wajibkan pengesahan eksplisit untuk `post`, `load_machine` dan `edit_machine`, dengan argumen yang tepat kelihatan. Get kelulusan tetingkap langsung CamCraft tidak sekali-kali meluluskan panggilan tersebut secara automatik. Perubahan fail dan had juga boleh memaparkan gesaan. Apabila panggilan yang dikawal get dijalankan terhadap tetingkap langsung, CamCraft membuka dialog `"Approve <tool>?"` dalam tetingkap CamCraft dan menolak panggilan itu sehingga anda meluluskannya di situ, selepas itu klien mesti menghantar panggilan yang sama sekali lagi dengan argumen yang sama (jika dialog CamCraft yang lain sedang terbuka, tutup dialog itu dahulu dan cuba semula). Pelayan tanpa tetingkap (headless) tidak membekalkan UI kelulusan tetingkap ini; jangan anggap bahawa pelayan itu membekalkannya. Panduan langkah demi langkah ini tidak membuat sebarang panggilan `post`. Sebelum sebarang pascapemprosesan selepas ini, seseorang mesti mengesahkan mesin, pengawal, pascapemproses, kaedah memegang benda kerja, mata alat, ofset dan laluan output. Penentusahan perisian tidak boleh memperakui sesebuah mesin.
- **Privasi awan:** sambungan MCP setempat tidak menjadikan ejen luaran itu setempat. Argumen dan balasan alat boleh menghantar parameter CAD, nama, dimensi, laluan fail dan tangkapan skrin kepada penyedia modelnya. Dapatkan kebenaran eksplisit untuk data tersebut sebelum menggunakan model awan. Jika tidak, gunakan ejen dan model yang benar-benar setempat/luar talian. Semak tetapan rangkaian, pengelogan dan penyimpanan data klien itu sendiri. Simpan fail serahan CAD pada cakera setempat; jangan tampal bait mentahnya ke dalam perbualan.
- **Tiada get privasi yang diwarisi:** `ai_offline_only` dalam aplikasi CamCraft, suis pemilihan/tangkapan skrin dan had balasan penyedia tidak mengawal klien luaran. Jangan anggap bahawa klien itu membuang blok imej atau menguatkuasakan cadangan dasar awan bagi setiap pelayan. Lumpuhkan alat yang memulangkan imej dalam klien luaran kecuali jika diluluskan. Semak juga panggilan baca sahaja: membaca reka bentuk boleh mendedahkannya walaupun tiada fail yang berubah.

## Sumber dan bacaan lanjut

Kontrak CamCraft disemak pada `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Daftar alat dan skema](../../crates/app/src/mcp/tools.rs), [alat pautan model](../../crates/app/src/mcp/model_link_tools.rs) miliknya, dan [rujukan alat yang dijana](../agents/mcp-tools.md).
- [Jambatan CLI](../../crates/app/src/mcp/bridge.rs), [pilihan permulaan](start-options.md), dan [get kelulusan langsung](../../crates/app/src/mcp/live.rs).
- [Pembaca asli SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [sekatan cache](../../crates/kernel/src/solidcraft/cache.rs), dan [pemerhati pautan tetingkap](../../crates/ui/src/model_link_watch.rs).

Dokumentasi MCP awam dan rujukan pemodelan SolidCraft dipautkan di atas pada `69ac4646de58dc64befd804157e95120a1622803`. Baca kedua-duanya untuk perubahan mengikut versi yang dipasang. Ini ialah rujukan antara muka, bukan bukti bahawa panduan langkah demi langkah ini telah dijalankan pada kedua-dua aplikasi.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
