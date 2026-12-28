+++
title = "Baris perintah"
description = "Proses proyek dan skrip tanpa jendela, atau kirim pemanggilan MCP ke jendela yang sedang berjalan."
weight = 1
aliases = ["guide/cli/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

`camcraft-cli` biasanya berjalan secara headless: perintah yang sama dan gerbang post yang sama seperti jendela, tanpa UI. Dengan `--ui`, program ini justru mengendalikan jendela yang sudah ada. Bangun (build) program ini seperti yang ditunjukkan di [Instalasi](@/guide/getting-started/install.md) (build debug adalah `target/debug/camcraft-cli`; build rilis adalah `target/release/camcraft-cli`). Contoh keluaran headless di bawah dijalankan dengan build 0.18.0 dari repositori ini, dari root repositori, dan keluarannya dipangkas di tempat yang diberi keterangan. Baris log (stempel waktu) dipersingkat menjadi pesannya saja.

<a id="open-a-file-in-the-window"></a>

## Membuka file di jendela

Gunakan file eksekusi desktop `camcraft-ui` untuk membuka satu file dari baris perintah. Ini memulai jendela baru; cara ini terpisah dari koneksi `--ui` ke jendela yang sudah ada, yang dijelaskan di bawah.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Jendela menerima `.stl`, `.obj`, `.step`, `.stp`, desain Solidcraft asli `.sc` dan `.solidcraft`, serta proyek (`.cc`, atau file `.camproj` yang lebih lama). Model diproses melalui perintah impor biasa; proyek diproses melalui perintah buka biasa. Nilai sebuah opsi tidak diperlakukan sebagai jalur file.

Lebih dari satu file, ekstensi yang tidak dikenal, atau jalur yang bukan file akan ditolak, dan sebuah pesan (`open refused: ...`) menyebutkan namanya. Jendela tetap terbuka dengan proyek kosong. Cara ini tidak meneruskan file ke jendela yang sudah berjalan. Di macOS, meneruskan jalur file ke biner berfungsi; event file `open -a` tidak didukung oleh jalur argumen saat mulai ini.

`camcraft-ui --read-only job.cc` membuka proyek dalam mode hanya-baca. Gunakan ini untuk contoh bawaan, pekerjaan yang sudah dirilis, atau salinan referensi di folder bersama. Anda dapat melakukan perubahan. Save tidak menimpa file yang dibuka: perintah itu membuka Save As. Pilih jalur yang berbeda untuk menulis salinan Anda sendiri dan melanjutkan mengeditnya. Memilih file yang sedang dibuka di Save As akan ditolak. Bilah judul menampilkan **(read-only)** sampai Anda menyimpan ke file lain. File model diimpor seperti biasa, karena impor membuat proyek baru. Agen mendapatkan hasil yang sama dengan alat MCP `open_project` dan `read_only: true`.

## Mengendalikan jendela yang sedang berjalan

Jalankan CamCraft terlebih dahulu. Jalur `--ui` mengirim [alat MCP](@/guide/automate/mcp.md) yang sama ke jendela tersebut. Setiap panggilan berjalan pada dokumen dan riwayat undo milik jendela itu sendiri: perubahan muncul di sana, dan **Ctrl+Z** membatalkannya. Jalur ini tidak pernah beralih ke dokumen headless terpisah sebagai cadangan.

Gunakan bentuk perintah berikut (bukan output yang direkam):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` menampilkan daftar ID proses, versi, dan path proyek yang terbuka dari file penemuan. Jendela yang crash dapat meninggalkan file usang. Jika ada beberapa jendela, pilih salah satu dengan `--window` beserta ID prosesnya atau path proyek yang terbuka. `call` menerima nama alat MCP dan sebuah objek JSON opsional. Perintah ini mencetak jawaban alat tersebut. `mcp` menjembatani sesi MCP stdio milik agen ke jendela; perintah ini tidak membuka dokumen lain. `script` dan `process` tidak menerima `--ui`.

- Tidak ada jendela yang berjalan (atau hanya ada file tautan yang usang atau belum terbukti): kode keluar 3, tanpa ada yang dijalankan.
- Beberapa jendela tanpa pemilihan, atau argumen tidak valid: kode keluar 2.
- Panggilan alat yang ditolak: kode keluar 1.
- Jendela sedang sibuk dengan perintah lain: kode keluar 4. Tautan hanya melayani satu klien pada satu waktu. Selama perintah aktif (seperti `generate` yang lama) atau sesi `--ui mcp` yang terbuka menggunakan tautan, koneksi `call` atau `mcp` kedua menunggu handshake hingga 5 detik, mencetak `is busy with another call (nothing ran)` beserta ID proses dan proyek jendela tersebut (atau `an unsaved document`), lalu keluar dengan kode 4. Tunggu hingga panggilan aktif selesai lalu coba lagi, jangan memulai ulang jendela atau menghapus file tautan.
- Panggilan yang berhasil: kode keluar 0.

Penemuan menggunakan folder tautan lokal milik pengguna saat ini. Jangan bagikan file di dalamnya: file tersebut berisi token koneksi. `CAMCRAFT_UI_LINK_DIR` menggantikan folder tersebut. Jendela yang dijalankan dengan `CAMCRAFT_UI_LINK=off` tidak memiliki tautan.

## Bantuan dan versi

Gunakan `camcraft-cli help` untuk daftar perintah, atau tambahkan `--help` pada suatu perintah untuk membaca flag-nya tanpa menjalankannya. `camcraft-cli --ui --help` menjelaskan jalur jendela aktif. Rekaman headless yang lebih lama di bawah ini menampilkan layar penggunaan versi 0.18.0, bukan daftar perintah lengkap saat ini.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Membuat dan mem-post proyek

`process` memuat proyek (`.cc`, atau `.camproj` yang lebih lama), membuat lintasan pahatnya, menjalankan pemeriksaan yang sama dengan Post, dan, dengan `-o`, menulis program NC. Dengan `-o`, `--post-option <key=value>` menggantikan satu opsi pada skrip post; ulangi untuk opsi lainnya.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Tanpa `-o`, perintah ini hanya membuat dan memverifikasi, tanpa menulis apa pun (di sini kode keluarnya juga 0).

Pilih post dengan `--cps`: nama bawaan (peka huruf besar-kecil, seperti yang tercantum dalam pesan kesalahan di bawah) atau path sebuah file `.cps`.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Mengekspor pekerjaan simulasi

Pekerjaan simulasi adalah hal yang diperlukan sebuah simulasi untuk satu setting benda kerja: komponen, benda kerja, pencekam benda kerja, pahat, dan lintasan pahat yang direncanakan untuk setiap operasi. Bentuknya berupa direktori `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` menyebutkan nama setting benda kerja, dan diperlukan jika proyek memiliki lebih dari satu. Direktori harus baru atau kosong. Lintasan pahat harus sudah dibuat dan mutakhir: `sim-job` tidak membuatnya. Kode keluar: 0 berhasil ditulis, 1 ditolak, 2 kesalahan penggunaan.

| File | Isi |
|---|---|
| `setup.json` | manifes, titik nol kerja (work offset) dan, untuk kotak atau silinder, benda kerja analitik |
| `tools.json` | pahat dari operasi: jenis, bagian pemotong, tangkai (shank) dan pemegang pahat, serta sudut ujung total mata bor (`tip_angle_deg`) |
| `part.stl` | komponen, diputar sesuai posisinya saat dicekam pada setting benda kerja |
| `stock.stl` | benda kerja, jika bukan kotak yang sejajar sumbu atau silinder tegak |
| `workholding/NN.stl` | fixture pada setting benda kerja dan meja mesin |
| `plan/NN.cl` | lintasan pusat pahat untuk setiap operasi, dalam urutan program |

Semua panjang dinyatakan dalam milimeter pada kerangka setting benda kerja, termasuk ketinggian Z pada rencana. Koordinat program adalah koordinat setting benda kerja dikurangi titik nol kerja (work offset).

`sim-job` tidak menulis apa pun dan menyebutkan alasannya jika pekerjaan tidak dapat menyatakan keadaan yang sebenarnya: lintasan pahat usang atau tidak ada, tidak ada benda kerja atau komponen, benda kerja yang tersisa dari setting benda kerja sebelumnya, pahat selain frais ujung rata (end mill), ball mill atau bull mill, atau mata bor berujung runcing (mata bor pendek untuk titik awal lubang (spot drill), mata bor berdasar rata, tap, dan alat potong lubang lainnya ditolak), operasi bubut, lembaran, kawat, miring, atau sumbu putar, pola yang di-post, atau titik nol kerja yang diputar atau dibalik. Pekerjaan menyatakan geometri dan lintasan. Ini bukan bukti bahwa program bebas dari tabrakan.

<a id="run-a-script"></a>

## Menjalankan skrip

`script` menjalankan pekerjaan JavaScript (file `.js` atau `.camscript`) melalui verba `cam` (tipenya didefinisikan dalam `assets/scripts/cam.d.ts`; contoh yang dapat dijalankan adalah `assets/scripts/example-batch.js`). Setiap perubahan pada dunia melewati perintah yang sama dan dapat di-undo seperti pada jendela. `cam.log` menulis ke log, dan jawaban verba terakhir dari skrip dicetak sebagai JSON pada stdout.

Mengimpor model dan pustaka pahat (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` mencetak setiap argumen pada barisnya sendiri.) `importTools` menerima mode `"add"`, `"update"` atau `"replace"`, `holders` opsional, `format` opsional (`"auto"`, `"camtools"`, `"pathpilot"` atau `"hurco"`), dan `units` opsional (`"mm"` atau `"inch"`). `exportTools` juga menerima `format` dan `units` opsional (atau mendeteksi `.csv` PathPilot dan `.TCM` Hurco dari ekstensi path). Ekspor `.TCM` Hurco menolak pahat yang pemegangnya tidak menyatakan panjang ukur (gauge length) (ekspor pahat seperti itu ke `.camtools`). Baca [Pahat dan pustaka pahat](@/guide/set-up/tools.md) sebelum mengganti pustaka. Halaman tersebut menjelaskan format yang didukung, nomor pahat, dan penolakan impor. Ekspor salinan sebelum penggantian jika Anda perlu menyimpan pustaka saat ini.

Membuat dan mem-post proyek (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` tanpa path menyimpan menimpa file yang dibuka oleh `cam.load`. Perintah ini menolak, dan menyebutkan nama file tersebut, jika file itu di disk telah berubah setelah dimuat atau setelah penyimpanan terakhir. Misalnya, jendela CamCraft kedua, `git pull`, atau rekan kerja di folder bersama telah menulis file itu. Simpan ke path lain, atau timpa file tersebut dengan `cam.save(null, { overwrite: true })`.

## Kode keluar

| Kode | Arti | Teramati |
|---|---|---|
| 0 | berhasil: proses selesai dan, untuk `process`, verifikasi lolos | semua proses di atas |
| 1 | ditolak atau gagal: post ditolak, file tidak ada, nama post tidak dikenal, kesalahan skrip | di bawah |
| 2 | penggunaan: tanpa perintah atau perintah tidak dikenal, argumen kurang, file skrip tidak dapat dibaca, atau `--ui` dengan beberapa jendela tanpa `--window` | di bawah |
| 3 | Hanya `--ui`: tidak ada jendela berjalan yang menjawab (atau file tautan usang atau belum terbukti); tidak ada yang dijalankan | jalur jendela aktif |
| 4 | Hanya `--ui`: jendela sedang sibuk dengan panggilan lain; tidak ada yang dijalankan | jalur jendela aktif |

Penolakan dicetak pada stderr, dan post yang ditolak tidak menulis file. Ketika gerbang program atau sebuah peringatan menolak post, stdout juga mendapat satu baris JSON: `reason` (teks yang ada di stderr) dan `findings`. Setiap temuan memiliki `op`, `move`, `kind`, `message` dan `blocks_post`, seperti yang diberikan alat `verify`; masalah gerbang juga memiliki `gate_kind`. `kind` bernilai `null` untuk teks dari skrip post. Penolakan yang hanya berisi teks, seperti yang di bawah ini, tidak mencetak JSON.

Dengan `-o`, jawaban JSON dari `process` memiliki `post_findings`: peringatan dari post yang sudah ditulis, yang tidak memblokir apa pun. Dalam skrip job, `cam.post` mengembalikannya sebagai `findings`, dan galat dari `cam.post` yang ditolak juga memiliki `findings`.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

Baris argumen `script` di atas menampilkan teks saat ini.

Dalam skrip shell, uji kodenya, bukan teksnya: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Memasang skill agen

`camcraft-cli --skill <folder|claude|copilot> install` menulis skill agen AI yang mengajarkan baris perintah ini: jalur, kode keluar, contoh, dan teks bantuan lengkap. `folder` menulis `SKILL.md` ke dalam folder yang disebutkan oleh `--dir`; `claude` menulis `.claude/skills/camcraft-cli/SKILL.md` di folder saat ini, atau di folder home dengan `--user`; `copilot` menulis file `.github/instructions/camcraft-cli.instructions.md`. `--force` mengganti file skill yang sudah ada.

Pemasangan menolak tautan simbolik pada folder yang Anda sebutkan atau di mana pun di bawahnya, termasuk tautan yang menggantung dan junction Windows, bahkan dengan `--force`. Pesan diagnostik memberikan path tautan tersebut. Tautan simbolik di atas folder yang disebutkan diperbolehkan, seperti `/tmp` pada macOS. `--force` tetap mengganti file biasa.

## Memeriksa program yang sudah di-post dengan camcraft-sim

`camcraft-sim` adalah program mandiri. `camcraft-sim check` membaca kembali file G-code yang sudah di-post dan menilainya terhadap benda kerja, pahat, file mesin, dan fixture, tanpa jendela. Kode keluarnya adalah 0 jika setiap pemeriksaan dijalankan dan lolos (ini memerlukan `--start`), 1 untuk input yang salah, 2 jika ada pemeriksaan yang gagal (setiap temuan menyebutkan baris NC-nya), dan 3 jika ada pemeriksaan yang tidak dinilai.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` dan setiap `--fixture` menerima sebuah kotak `x0,y0,z0,x1,y1,z1` dalam mm, pada kerangka koordinat titik nol kerja pertama dari program. `--tools` memetakan setiap nomor pahat ke diameternya dalam mm, dengan kata opsional: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` dan `holder=<diameter>x<length>`, misalnya `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Pemeriksaan spindel menggagalkan setiap gerakan asutan, busur, atau siklus yang memotong benda kerja saat spindel berhenti (tidak ada `M3` atau `M4` sejak awal, ada `M5` atau penggantian pahat); dengan `--dialect haas`, siklus tapping `G84` dengan putaran spindel di atas nol menjalankan spindel dengan sendirinya, sehingga gerakannya memutar spindel, dan spindel berhenti lagi setelah siklus tersebut (`G84` tanpa kata `S` atau dengan `S0`, serta `G74`, tetap dihitung sebagai pemotongan dengan spindel berhenti); `probe` menandai touch probe, yang tidak membuang benda kerja, dan mengecualikan pahat tersebut. Gerakan dengan spindel berhenti yang berjalan dalam jarak sekitar dua sel benda kerja dari bahan, tetapi tidak menghasilkan pemotongan yang dapat ditampilkan oleh grid benda kerja, disebutkan sebagai tidak dinilai. `--wcs G54=x,y,z` memberikan posisi mesin dari suatu titik nol kerja, satu untuk setiap titik nol kerja dari G54 sampai G59. Pemeriksaan yang memerlukan posisi mesin dari titik nol kerja yang tidak diberikan oleh `--wcs` mana pun disebutkan sebagai tidak dinilai. Posisi tersebut adalah tempat hidung spindel ketika berada di titik nol dari titik nol kerja itu: pemeriksaan menambahkan panjang keseluruhan setiap pahat (galur, shank, dan pemegang pahat). Pahat tanpa `flute=` atau tanpa `holder=` disebutkan sebagai tidak dinilai pada model mesin, dan pada batas langkah Z jika ujungnya tidak melewati batas langkah atas. Pada file mesin tanpa model URDF, setiap baris tempat G28, G30, atau G53 menyatakan Z disebutkan sebagai tidak dinilai: file tersebut tidak memberikan batas langkah eretan Z. `--cell <mm>` menetapkan ukuran sel grid benda kerja; tanpa opsi ini, ukuran sel ditentukan dari pahat terkecil. `--passive-m 10,11` (atau `M10,M11`) menyebutkan kode M mesin yang tidak menggerakkan sumbu apa pun, seperti klem atau pintu: setiap kode tersebut dipertahankan dan tidak menggerakkan apa pun. Kode yang sudah dikenal oleh pembaca (M0 sampai M9, M30, M88, M89) serta M98 atau M99 ditolak.

**Plunge lurus.** Pemeriksaan `entry` membaca setiap gerakan asutan lurus ke bawah ke dalam benda kerja. Pemeriksaan ini gagal, dengan menyebut baris NC, jika pahat tidak memiliki mata potong di pusatnya atau jika lubang lebih dalam daripada panjang galur. Nyatakan pahat dengan `center-cut` atau `no-center-cut` dan dengan `flute=` dalam `--tools`, misalnya `T1=10:flute=20:no-center-cut`; pahat `ball` tidak memerlukan kata apa pun. Plunge oleh pahat yang tidak menyatakannya disebutkan sebagai tidak dinilai. Begitu pula plunge pada lantai tipis, bibir, atau dinding yang tidak dapat dibedakan dari udara oleh grid benda kerja, ketika pahat tidak dapat melakukannya; `--cell` yang lebih kecil membaca lebih teliti. Plunge pada posisi A yang diindeks, atau setelah pemotongan pada posisi seperti itu, juga tidak dinilai.

Gerakan asutan ke bawah yang tidak lurus hanya dibaca dalam satu kasus: kemiringannya lebih curam dari 30 derajat terhadap bidang datar, dan pahatnya menyatakan `no-center-cut` atau tidak menyatakan satu pun dari kedua kata itu. Gerakan tersebut bukan ramp bagi pahat seperti itu, dan bukan pula plunge lurus. Jika gerakan itu masuk ke dalam bahan, atau terlalu dekat dengannya untuk grid benda kerja, gerakan itu disebutkan sebagai tidak dinilai, dengan menyebut baris NC. Ramp beberapa derajat dan heliks G2 atau G3 tidak dibaca, dan baris PASS dari pemeriksaan menyatakan hal itu.

Pemeriksaan harus mengetahui posisi awal gerakan asutan sepanjang Z: X, Y, dan Z. Pemeriksaan tidak mengetahui satu pun dari ketiganya sebelum gerakan pertama tanpa `--start`, dan setelah gerakan G28, G30, atau G53 pada titik nol kerja tanpa `--wcs`. Suatu sumbu diketahui lagi setelah baris G0 atau G1 dalam G90 yang menyatakannya, dan posisi diketahui jika ketiga sumbu sudah diketahui. Gerakan asutan sepanjang Z sebelum itu disebutkan sebagai tidak dinilai, dengan menyebut baris NC; berikan `--wcs` dan `--start`, atau nyatakan X, Y, dan Z dalam gerakan cepat sebelum plunge. Touch probe (`probe`) yang bergerak dengan asutan lurus ke dalam bahan juga disebutkan sebagai tidak dinilai, dan tidak memerlukan kata `center-cut` atau `flute=`.

### Memeriksa terhadap pekerjaan simulasi

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Dengan `--job`, benda kerja, pahat, fixture, dan titik nol diambil dari job simulasi satu setting benda kerja, sehingga `--stock`, `--tools`, dan `--fixture` ditolak. `--job` juga menerima proyek `.cc` atau `.camproj` itu sendiri, dengan `--setup` bila proyek memiliki beberapa setting benda kerja: `camcraft-cli` di folder yang sama dengan `camcraft-sim` menulis job ke folder sementara, yang kemudian dihapus.

Pemeriksaan menolak program yang memakai titik nol lain daripada milik job, atau `G10`, `G52`, atau `G92`. Pemeriksaan tidak menilai apa yang tidak dinyatakan secara persis oleh job, dan memberitahukannya: benda kerja yang diberikan sebagai mesh, pahat tanpa pemegang pahat yang lengkap, dan job tanpa fixture atau dengan daftar fixture yang tidak lengkap (meja mesin tanpa model fixture termasuk daftar semacam itu). Fixture yang mesh-nya tidak tertutup dinilai sebagai kotak pembatasnya.

Mata bor dipotongkan bersama kerucut ujungnya, pada setiap peck drilling dari siklus tetapnya. Gerakan cepat yang naik lurus membaca mata bor dengan kerucut tersebut, sehingga gerakan mundur keluar dari lubang dinyatakan bebas. Setiap gerakan cepat lainnya membaca diameter penuh mata bor sampai ke ujungnya, sehingga dapat melaporkan bahan yang sebenarnya tidak akan terkena ujungnya, misalnya gerakan cepat kembali turun ke dalam lubang yang sudah dibor. Spindel berhenti yang hanya menyentuh lubang yang sudah dibor tidak dinilai. Pahat tanpa jenis yang dinyatakan dalam `tools.json` dinilai sebagai pahat frais end, ball, atau bull, dan sebuah catatan menyebutkan pahat tersebut.

Pemeriksaan `entry` juga berjalan pada job. Bor dalam job memotong di pusatnya. Job tidak menyatakan hal ini untuk pahat jenis lain, sehingga plunge lurus pahat tersebut ke dalam bahan disebutkan sebagai tidak dinilai.

Hasil lulus **tidak** berarti bahwa program sesuai dengan lintasan pahat yang direncanakan dalam job, atau bahwa program tidak merusak komponen: keduanya tidak dibandingkan.

Simulasi benda kerja headless yang lebih lama untuk CLFile sekarang adalah `camcraft-sim cl`. `camcraft-sim cl --help` dan `camcraft-sim check --help` mencetak opsi masing-masing.

**Dialek.** `--dialect` adalah salah satu dari `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg`, atau `carvera`, atau `--post` mengambilnya dari sebuah post. Aturan pembaca berikut telah ditambahkan:

- `P` pada `G84` adalah waktu tunda di dasar lubang yang di-tap dalam dialek FANUC (dalam milidetik satuan P siklusnya), dialek Tormach, dan dialek LinuxCNC (dalam detik). Waktu tunda tersebut tetap berlaku sepanjang rangkaian lubang, seperti waktu tunda pada siklus lainnya, dan gerakan tap tidak berubah. Semua dialek lain tetap menolak `P` pada `G84` dengan menyebut barisnya. Nama `linuxcnc` dahulu dipetakan ke pembaca `rs274` biasa. Jadi dialek LinuxCNC membaca siklus tap yang ditulis `linuxcnc.cps`, dan dialek Tormach membaca kembali keluaran tap dari `tormach.cps`.
- `G97` dibaca dalam dialek LinuxCNC, Tormach, dan FANUC, dengan `S` tetap dalam rpm, dan ditolak dengan menyebut namanya dalam dialek lain. `G92.1` dibaca dalam dialek RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG, dan Carvera, serta ditolak dalam dialek FANUC dan Haas. Pembaca memeriksa `G92.1` terhadap word grup 0 lainnya dan terhadap blok dengan dua word mode spindel. `G96`, `G92`, `G92.2`, dan `G92.3` ditolak dengan menyebut namanya. Pada Carvera, word sumbu pada blok reset tidak menimbulkan gerakan, dan blok reset dengan kode gerak eksplisit ditolak. Karena itu, pembukaan program yang ditulis post LinuxCNC terbaca kembali secara utuh.

**Sumbu A berindeks.** `--indexed-a +X` (atau `-X` untuk arah terbalik) menyatakan bahwa mesin memiliki sumbu A yang berputar pada X melalui Y0 Z0 dari titik nol, seperti pada operasi sumbu ke-4 di CamCraft. Word A yang berdiri sendiri dalam satu blok (G0, G1, atau tanpa kode gerak) memutar komponen dan tidak menggerakkan titik pahat sama sekali; G91 menambahkan ke indeks. Indeks baru memulai bagian baru. `--stock` menyatakan benda kerja pada A0. Gerakan yang memotong pada indeks A selain 0 dinilai terhadap benda kerja dan aturan pemegang pahat dalam kerangka komponen (temuan menyebutkan, misalnya, "part frame, A90"), serta terhadap jarak gerak maksimum sumbu X, Y, dan Z pada nilai word programnya. Fixture dan model mesin tidak dinilai pada gerakan tersebut, dan bagian berindeks yang titik nolnya berbeda dari titik nol benda kerja pada Y atau Z disebut sebagai tidak dinilai dalam pemeriksaan benda kerja. Blok yang memiliki word A di samping X, Y, atau Z, word busur, penggantian pahat, word bidang, satuan, atau kompensasi pahat, busur atau siklus tetap pada indeks selain 0, atau word B atau C apa pun, ditolak dengan menyebut barisnya.

**Model mesin URDF.** `--machine <file.mch>` membaca file mesin. Bila file tersebut menyatakan `kinematics.default.urdf`, model mesin dibangun dari file URDF, yang dibaca dari folder file `.mch`, dan mesh-nya dari folder file URDF. Pemuat menerima link berbentuk kotak, silinder, bola, serta mesh STL atau OBJ, mengonversi meter ke mm dan radian ke derajat, lalu memosisikan model menurut huruf sumbu. File URDF atau mesh yang hilang, tidak terbaca, atau tidak valid menyebabkan penolakan dengan exit 1 dan tidak pernah beralih ke model yang dibuat otomatis; `.mch` tanpa `urdf` tetap memakai model yang dibuat otomatis. Pemeriksaan tabrakan bagian mesin berjalan pada bodi-bodi URDF dan menilai setiap gerakan sebagai sweep, dan temuan menyebutkan titik kontak pertama. `travel` pada file mesin tetap menjadi limit program. Gerakan yang melewati batas henti sendi (joint) URDF dinyatakan gagal, dengan menyebut barisnya, sebagai limit mekanis, dan tidak ada nilai yang dipangkas ke batas. Limit URDF yang tidak sesuai dengan file mesin menghasilkan catatan.

## Server agen

`camcraft-cli mcp` menjalankan server Model Context Protocol melalui stdio untuk agen AI; `--connect <host:port>` menjembatani ke jendela yang sedang berjalan dan dimulai dengan `--mcp-port`. Hal ini tidak dicakup oleh contoh-contoh di atas.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
