+++
title = "Baris perintah"
description = "Proses projek dan skrip tanpa tetingkap, atau hantar panggilan MCP ke tetingkap yang sedang berjalan."
weight = 1
aliases = ["guide/cli/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

`camcraft-cli` biasanya berjalan tanpa antara muka: perintah yang sama dan get pascaproses yang sama seperti tetingkap, tanpa UI. Dengan `--ui`, ia sebaliknya mengawal tetingkap yang sedia ada. Bina ia seperti yang ditunjukkan dalam [Pemasangan](@/guide/getting-started/install.md) (binaan nyahpepijat ialah `target/debug/camcraft-cli`; binaan keluaran ialah `target/release/camcraft-cli`). Contoh output tanpa antara muka di bawah dijalankan terhadap binaan 0.18.0 daripada repositori ini, dari akar repositori, dan outputnya dipangkas di tempat yang dinyatakan. Baris log (cap masa) dipendekkan kepada mesejnya.

<a id="open-a-file-in-the-window"></a>

## Buka fail dalam tetingkap

Gunakan fail boleh laku desktop `camcraft-ui` untuk membuka satu fail dari baris perintah. Ini memulakan tetingkap baharu; ia berasingan daripada sambungan `--ui` ke tetingkap sedia ada yang diterangkan di bawah.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Tetingkap menerima `.stl`, `.obj`, `.step`, `.stp`, reka bentuk Solidcraft asli `.sc` dan `.solidcraft`, serta projek (`.cc`, atau fail `.camproj` yang lebih lama). Model melalui perintah import biasa; projek melalui perintah buka biasa. Nilai sesuatu pilihan tidak dianggap sebagai laluan fail.

Lebih daripada satu fail, sambungan fail yang tidak dikenali atau laluan yang bukan fail akan ditolak dengan mesej yang menyebut namanya (`open refused: ...`). Tetingkap tetap bermula dengan projek kosong. Ini tidak memajukan fail ke tetingkap yang sudah berjalan. Pada macOS, memberikan laluan kepada binari berfungsi; peristiwa fail `open -a` tidak disokong oleh laluan argumen permulaan ini.

`camcraft-ui --read-only job.cc` membuka projek dalam mod baca sahaja. Gunakannya untuk contoh yang disertakan, kerja yang telah dikeluarkan atau salinan rujukan pada folder kongsi. Anda boleh membuat perubahan. Save tidak menulis ganti fail yang dibuka: ia membuka Save As. Pilih laluan yang berbeza untuk menulis salinan anda sendiri dan terus menyuntingnya. Memilih fail yang dibuka dalam Save As akan ditolak. Bar tajuk memaparkan **(read-only)** sehingga anda menyimpan ke fail yang berbeza. Fail model diimport seperti biasa, kerana import menghasilkan projek baharu. Ejen mendapat hasil yang sama dengan alat MCP `open_project` dan `read_only: true`.

## Kawal tetingkap yang sedang berjalan

Mulakan CamCraft terlebih dahulu. Mod `--ui` menghantar [alat MCP](@/guide/automate/mcp.md) yang sama ke tetingkap itu. Setiap panggilan dijalankan pada dokumen dan sejarah buat asal milik tetingkap itu sendiri: perubahan muncul di sana, dan **Ctrl+Z** membuat asalnya. Ia tidak sekali-kali beralih kepada dokumen tanpa tetingkap yang berasingan.

Gunakan bentuk perintah berikut (bukan output yang dirakam):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` menyenaraikan ID proses, versi dan laluan projek yang terbuka daripada fail penemuan. Tetingkap yang ranap boleh meninggalkan fail lapuk. Jika terdapat beberapa tetingkap, pilih satu dengan `--window` serta ID prosesnya atau laluan projek yang terbuka. `call` menerima nama alat MCP dan objek JSON pilihan. Ia mencetak jawapan alat tersebut. `mcp` menghubungkan sesi MCP stdio milik ejen kepada tetingkap; ia tidak memulakan dokumen lain. `script` dan `process` tidak menerima `--ui`.

- Tiada tetingkap yang sedang berjalan (atau hanya fail pautan yang lapuk atau tidak terbukti): kod keluar 3, tanpa apa-apa dijalankan.
- Beberapa tetingkap tanpa pilihan, atau argumen tidak sah: kod keluar 2.
- Panggilan alat yang ditolak: kod keluar 1.
- Tetingkap sibuk dengan perintah lain: kod keluar 4. Pautan itu melayani satu klien pada satu masa. Semasa perintah aktif (seperti `generate` yang lama) atau sesi `--ui mcp` yang terbuka memegang pautan, sambungan `call` atau `mcp` yang kedua menunggu sehingga 5 saat untuk jabat tangan, mencetak `is busy with another call (nothing ran)` bersama ID proses dan projek tetingkap itu (atau `an unsaved document`), lalu keluar dengan kod 4. Tunggu panggilan aktif itu selesai dan cuba semula, dan bukannya memulakan semula tetingkap atau memadam fail pautan.
- Panggilan yang berjaya: kod keluar 0.

Penemuan menggunakan folder pautan setempat milik pengguna semasa. Jangan kongsi fail di dalamnya: fail tersebut mengandungi token sambungan. `CAMCRAFT_UI_LINK_DIR` mengatasi folder tersebut. Tetingkap yang dimulakan dengan `CAMCRAFT_UI_LINK=off` tidak mempunyai pautan.

## Bantuan dan versi

Gunakan `camcraft-cli help` untuk senarai perintah, atau tambahkan `--help` pada sesuatu perintah untuk membaca benderanya tanpa menjalankannya. `camcraft-cli --ui --help` menerangkan mod tetingkap langsung. Rakaman tanpa tetingkap yang lebih lama di bawah menunjukkan skrin penggunaan 0.18.0, bukan senarai perintah semasa yang lengkap.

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

## Jana dan pascaproses projek

`process` memuatkan projek (`.cc`, atau `.camproj` yang lebih lama), menjana laluan alatnya, menjalankan semakan yang sama seperti Post, dan, dengan `-o`, menulis atur cara NC. Dengan `-o`, `--post-option <key=value>` mengatasi satu pilihan skrip pascapemproses; ulangnya untuk lebih banyak pilihan.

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

Tanpa `-o` ia hanya menjana dan mengesahkan, tanpa menulis apa-apa (kod keluar 0 di sini juga).

Pilih pascapemproses dengan `--cps`: nama terbina dalam (peka huruf besar dan kecil, seperti yang disenaraikan dalam ralat di bawah) atau laluan fail `.cps`.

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

## Eksport kerja simulasi

Kerja simulasi ialah apa yang diperlukan oleh simulasi untuk satu persediaan: bahagian, stok, pemegang benda kerja, mata alat dan laluan alat yang dirancang bagi setiap operasi. Ia ialah direktori `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` menamakan persediaan, dan diperlukan apabila projek mempunyai lebih daripada satu. Direktori mestilah baharu atau kosong. Laluan alat mestilah sudah dijana dan terkini: `sim-job` tidak menjana. Kod keluar: 0 ditulis, 1 ditolak, 2 ralat penggunaan.

| Fail | Kandungan |
|---|---|
| `setup.json` | manifes, titik asal ofset kerja dan, bagi kotak atau silinder, stok analitik |
| `tools.json` | mata alat bagi operasi: jenis, pemotong, batang dan pemegang alat, serta sudut mata terangkum bagi gerudi (`tip_angle_deg`) |
| `part.stl` | bahagian, diputar mengikut cara persediaan memegangnya |
| `stock.stl` | stok, apabila ia bukan kotak yang selari dengan paksi atau silinder tegak |
| `workholding/NN.stl` | lekapan persediaan dan meja mesin |
| `plan/NN.cl` | laluan pusat pemotong bagi setiap operasi, mengikut tertib atur cara |

Semua panjang adalah dalam milimeter dalam rangka persediaan, termasuk ketinggian Z bagi rancangan. Koordinat atur cara ialah koordinat persediaan ditolak titik asal ofset kerja.

`sim-job` tidak menulis apa-apa dan menyatakan sebabnya apabila kerja tidak dapat menyatakan keadaan sebenar: laluan alat yang lapuk atau tiada, tiada stok atau bahagian, stok yang ditinggalkan oleh persediaan terdahulu, mata alat selain mata alat mengisar hujung, bebola atau bull atau gerudi bermata runcing (gerudi bintik, gerudi dasar rata, tap dan mata alat lubang yang lain ditolak), operasi larik, kepingan, dawai, condong atau putar, corak yang dipascaproses, atau ofset kerja yang diputar atau diterbalikkan. Kerja menyatakan geometri dan laluan. Ia bukan bukti bahawa atur cara bebas daripada perlanggaran.

<a id="run-a-script"></a>

## Jalankan skrip

`script` menjalankan kerja JavaScript (fail `.js` atau `.camscript`) melalui kata kerja `cam` (jenis datanya ditakrifkan dalam `assets/scripts/cam.d.ts`; contoh yang boleh dijalankan ialah `assets/scripts/example-batch.js`). Setiap perubahan pada dunia melalui perintah boleh buat asal yang sama seperti tetingkap. `cam.log` menulis ke log, dan jawapan kata kerja terakhir skrip dicetak sebagai JSON pada stdout.

Import model dan pustaka mata alat (`scratch/import.js`):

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

(`cam.log` mencetak setiap argumen pada barisnya sendiri.) `importTools` menerima mod `"add"`, `"update"` atau `"replace"`, `holders` pilihan, `format` pilihan (`"auto"`, `"camtools"`, `"pathpilot"` atau `"hurco"`), dan `units` pilihan (`"mm"` atau `"inch"`). `exportTools` turut menerima `format` dan `units` pilihan (atau mengesan PathPilot `.csv` dan Hurco `.TCM` daripada sambungan laluan). Eksport Hurco `.TCM` menolak mata alat yang pemegang mata alatnya tidak menyatakan panjang tolok (eksport mata alat sedemikian ke `.camtools`). Baca [Mata alat dan pustaka mata alat](@/guide/set-up/tools.md) sebelum menggantikan pustaka. Halaman itu menerangkan format yang disokong, nombor mata alat dan penolakan import. Eksport satu salinan sebelum penggantian apabila anda perlu menyimpan pustaka semasa.

Jana dan pascaproses projek (`scratch/job.js`):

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

`cam.save()` tanpa laluan menyimpan di atas fail yang dibuka oleh `cam.load`. Ia menolak, dan menyebut nama fail itu, apabila fail tersebut pada cakera telah berubah selepas dimuatkan atau selepas simpanan terakhir. Contohnya, tetingkap CamCraft kedua, `git pull` atau rakan sekerja dalam folder kongsi telah menulisnya. Simpan ke laluan yang berbeza, atau gantikan fail itu dengan `cam.save(null, { overwrite: true })`.

## Kod keluar

| Kod | Maksud | Diperhatikan |
|---|---|---|
| 0 | berjaya: larian selesai dan, bagi `process`, pengesahan lulus | semua larian di atas |
| 1 | ditolak atau gagal: pascaproses yang ditolak, fail yang tiada, nama pascapemproses yang tidak diketahui, ralat skrip | di bawah |
| 2 | ralat penggunaan: tiada perintah atau perintah tidak diketahui, argumen tiada, fail skrip yang tidak boleh dibaca, atau `--ui` dengan beberapa tetingkap dan tanpa `--window` | di bawah |
| 3 | `--ui` sahaja: tiada tetingkap yang sedang berjalan menjawab (atau fail pautan lapuk atau tidak terbukti); tiada apa-apa dijalankan | mod tetingkap langsung |
| 4 | `--ui` sahaja: tetingkap sibuk dengan panggilan lain; tiada apa-apa dijalankan | mod tetingkap langsung |

Penolakan dicetak pada stderr, dan pascapemprosesan yang ditolak tidak menulis sebarang fail. Apabila pintu semakan atur cara (program gate) atau amaran menolak pascapemprosesan, stdout turut mendapat satu baris JSON: `reason` (teks pada stderr) dan `findings`. Setiap penemuan mempunyai `op`, `move`, `kind`, `message` dan `blocks_post`, seperti yang diberikan oleh alat `verify`; masalah pintu semakan juga mempunyai `gate_kind`. `kind` ialah `null` bagi teks daripada skrip pascapemproses. Penolakan yang hanya mengandungi teks, seperti yang di bawah, tidak mencetak JSON.

Dengan `-o`, jawapan JSON bagi `process` mempunyai `post_findings`: amaran bagi pascapemprosesan yang telah ditulis, yang tidak menyekat apa-apa. Dalam skrip kerja, `cam.post` mengembalikannya sebagai `findings`, dan ralat bagi `cam.post` yang ditolak turut mempunyai `findings`.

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

Baris argumen `script` di atas menunjukkan teks semasa.

Dalam skrip shell, uji kod, bukan teks: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Pasang kemahiran ejen

`camcraft-cli --skill <folder|claude|copilot> install` menulis kemahiran ejen AI yang mengajar baris perintah ini: mod-modnya, kod keluar, contoh dan teks bantuan penuh. `folder` menulis `SKILL.md` ke dalam folder yang dinamakan oleh `--dir`; `claude` menulis `.claude/skills/camcraft-cli/SKILL.md` dalam folder semasa, atau dalam folder utama pengguna dengan `--user`; `copilot` menulis fail `.github/instructions/camcraft-cli.instructions.md`. `--force` menggantikan fail kemahiran yang sudah ada di situ.

Pemasangan menolak pautan simbolik pada folder yang anda namakan atau di mana-mana di bawahnya, termasuk pautan tergantung dan simpang Windows, walaupun dengan `--force`. Diagnostik memberikan laluan pautan tersebut. Pautan simbolik di atas folder yang dinamakan dibenarkan, seperti `/tmp` pada macOS. `--force` masih menggantikan fail biasa.

## Semak atur cara yang dipascaproses dengan camcraft-sim

`camcraft-sim` ialah atur cara yang berdiri sendiri. `camcraft-sim check` membaca semula fail G-code yang dipascaproses dan menilainya berdasarkan stok, mata alat, fail mesin dan lekapan, tanpa tetingkap. Kod keluarnya ialah 0 apabila setiap semakan dijalankan dan lulus (ini memerlukan `--start`), 1 bagi input yang buruk, 2 apabila sesuatu semakan gagal (setiap penemuan menamakan baris NC-nya) dan 3 apabila sesuatu semakan tidak dinilai.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` dan setiap `--fixture` menerima kotak `x0,y0,z0,x1,y1,z1` dalam mm, dalam rangka ofset kerja pertama atur cara. `--tools` memetakan setiap nombor mata alat kepada diameternya dalam mm, dengan perkataan pilihan: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` dan `holder=<diameter>x<length>`, contohnya `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Semakan pengumpar menggagalkan setiap gerakan hantaran, lengkok atau kitaran yang memotong bahan kerja semasa pengumpar berhenti (tiada `M3` atau `M4` sejak permulaan, `M5` atau pertukaran mata alat); dengan `--dialect haas`, kitaran mengetap benang `G84` dengan kelajuan melebihi sifar memulakan pengumpar dengan sendirinya, jadi gerakannya memutarkan pengumpar, dan pengumpar dihentikan semula selepas kitaran itu (`G84` tanpa perkataan `S` atau dengan `S0`, dan `G74`, masih dikira sebagai pemotongan dengan pengumpar berhenti); `probe` menandakan prob sentuh, yang tidak membuang bahan kerja, dan mengecualikan mata alat tersebut. Gerakan dengan pengumpar berhenti yang bergerak dalam jarak kira-kira dua sel bahan kerja daripada bahan, tanpa pemotongan yang dapat ditunjukkan oleh grid bahan kerja, dinamakan sebagai tidak dinilai. `--wcs G54=x,y,z` memberikan kedudukan mesin bagi ofset kerja, satu untuk setiap ofset dari G54 hingga G59. Semakan yang memerlukan kedudukan mesin bagi ofset yang tidak diberikan oleh mana-mana `--wcs` dinamakan sebagai tidak dinilai. Kedudukan itu ialah tempat muncung pengumpar apabila ia berada pada sifar ofset tersebut: semakan menambah panjang penuh setiap mata alat (alur pemotong, batang dan pemegang mata alat). Mata alat tanpa `flute=` atau tanpa `holder=` dinamakan sebagai tidak dinilai pada model mesin, dan pada had hujung perjalanan Z apabila hujungnya tidak melepasi had atas. Pada fail mesin tanpa model URDF, setiap baris yang padanya G28, G30 atau G53 menyatakan Z dinamakan sebagai tidak dinilai: fail itu tidak memberikan had hujung perjalanan luncur Z. `--cell <mm>` menetapkan sel grid bahan kerja; tanpanya, saiz sel diambil daripada mata alat terkecil. `--passive-m 10,11` (atau `M10,M11`) menamakan kod M mesin yang tidak menggerakkan sebarang paksi, seperti pengapit atau pintu: setiap satunya dikekalkan dan tidak menggerakkan apa-apa. Kod yang sudah diketahui oleh pembaca (M0 hingga M9, M30, M88, M89) dan M98 atau M99 ditolak.

**Terjunan lurus.** Semakan `entry` membaca setiap suapan lurus ke bawah ke dalam bahan kerja. Ia gagal, mengikut baris NC, apabila mata alat tiada mata pemotong di tengahnya atau apabila lubang lebih dalam daripada alur pemotong. Nyatakan mata alat dengan `center-cut` atau `no-center-cut` dan dengan `flute=` dalam `--tools`, contohnya `T1=10:flute=20:no-center-cut`; mata alat `ball` tidak memerlukan perkataan. Terjunan oleh mata alat yang tidak menyatakannya dinamakan sebagai tidak dinilai. Begitu juga terjunan pada lantai nipis, bibir atau dinding yang tidak dapat dibezakan daripada udara oleh grid bahan kerja, apabila mata alat tidak dapat membuat terjunan itu; `--cell` yang lebih kecil membaca dengan lebih rapat. Terjunan pada A berindeks, atau selepas pemotongan pada A berindeks, juga tidak dinilai.

Suapan ke bawah yang tidak lurus dibaca dalam satu kes sahaja: ia lebih curam daripada 30 darjah dari aras mendatar, dan mata alatnya menyatakan `no-center-cut` atau tidak menyatakan mana-mana daripada dua perkataan itu. Gerakan itu bukan tanjakan bagi mata alat sedemikian, dan bukan terjunan lurus. Apabila ia masuk ke dalam bahan, atau terlalu hampir dengannya untuk grid bahan kerja, ia dinamakan sebagai tidak dinilai, mengikut baris NC. Tanjakan beberapa darjah dan heliks G2 atau G3 tidak dibaca, dan baris PASS semakan itu menyatakannya.

Semakan itu mesti mengetahui kedudukan permulaan sesuatu suapan di sepanjang Z: X, Y dan Z. Ia tidak mengetahui satu pun daripada tiga itu sebelum gerakan pertama tanpa `--start`, dan selepas gerakan G28, G30 atau G53 dalam ofset kerja tanpa `--wcs`. Sesuatu paksi diketahui semula selepas baris G0 atau G1 dalam G90 yang menyatakannya, dan kedudukan diketahui apabila ketiga-tiganya diketahui. Suapan di sepanjang Z sebelum itu dinamakan sebagai tidak dinilai, mengikut baris NC; berikan `--wcs` dan `--start`, atau nyatakan X, Y dan Z dalam gerakan pantas sebelum terjunan. Prob sentuh (`probe`) yang bergerak dengan suapan terus ke dalam bahan turut dinamakan sebagai tidak dinilai, dan tidak memerlukan perkataan `center-cut` atau `flute=`.

### Semak terhadap kerja simulasi

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Dengan `--job`, bahan kerja, mata alat, lekapan dan ofset titik sifar bahan kerja diambil daripada kerja simulasi (sim job) bagi satu persediaan, jadi `--stock`, `--tools` dan `--fixture` ditolak. `--job` juga menerima projek `.cc` atau `.camproj` itu sendiri, dengan `--setup` apabila projek mempunyai beberapa persediaan: `camcraft-cli` dalam folder yang sama dengan `camcraft-sim` menulis kerja simulasi itu ke folder sementara, yang kemudiannya dibuang.

Semakan menolak program yang menggunakan ofset titik sifar bahan kerja selain daripada ofset kerja itu, atau `G10`, `G52` atau `G92`. Semakan tidak menilai perkara yang tidak dinyatakan dengan tepat oleh kerja itu, dan memaklumkannya: bahan kerja yang diberikan sebagai jejaring, mata alat tanpa pemegang alat yang lengkap, dan kerja tanpa lekapan atau dengan senarai lekapan yang tidak lengkap (meja mesin tanpa model lekapan ialah senarai sedemikian). Lekapan yang jejaringnya tidak tertutup dinilai sebagai kotak sempadannya.

Pemotongan oleh gerudi dikira dengan kon hujungnya, melalui setiap peringkat penggerudian (peck) dalam kitaran tetapnya. Pergerakan pantas yang naik terus ke atas membaca gerudi dengan kon tersebut, jadi pengunduran keluar dari lubang dikira bebas. Setiap pergerakan pantas yang lain membaca diameter penuh gerudi hingga ke hujungnya, jadi ia boleh melaporkan bahan yang sebenarnya tidak akan disentuh oleh hujung gerudi, contohnya pergerakan pantas turun semula ke dalam lubang yang telah digerudi. Pengumpar terhenti yang hanya menyentuh lubang yang telah digerudi tidak dinilai. Mata alat yang jenisnya tidak dinyatakan dalam `tools.json` dinilai sebagai mata alat mengisar hujung rata, hujung bebola atau hujung berjejari (bull), dan satu nota menamakannya.

Semakan `entry` turut dijalankan pada kerja. Gerudi dalam kerja itu membuat pemotongan di tengahnya. Kerja itu tidak menyatakan perkara ini bagi mata alat jenis lain, jadi terjunan lurusnya ke dalam bahan dinamakan sebagai tidak dinilai.

Keputusan lulus **tidak** bermaksud bahawa program sepadan dengan laluan mata alat yang dirancang bagi kerja itu, atau bahawa program tidak merosakkan bahagian: kedua-duanya tidak dibandingkan.

Simulasi bahan kerja tanpa tetingkap yang lebih lama bagi fail CLFile kini ialah `camcraft-sim cl`. `camcraft-sim cl --help` dan `camcraft-sim check --help` memaparkan pilihan bagi setiap satu.

**Dialek.** `--dialect` ialah salah satu daripada `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` atau `carvera`, atau `--post` mengambilnya daripada pascapemproses. Peraturan pembaca berikut telah ditambah:

- `P` pada `G84` ialah masa inap di dasar lubang yang ditap dalam dialek FANUC (dalam milisaat mengikut unit P kitarannya), dialek Tormach dan dialek LinuxCNC (dalam saat). Masa inap itu kekal berkuat kuasa sepanjang siri lubang, seperti masa inap kitaran lain, dan pergerakan tap tidak berubah. Setiap dialek lain masih menolak `P` pada `G84` dengan menyatakan barisnya. Nama `linuxcnc` dahulunya dipetakan kepada pembaca `rs274` biasa. Jadi dialek LinuxCNC membaca kitaran tap yang ditulis oleh `linuxcnc.cps`, dan dialek Tormach membaca semula output tap daripada `tormach.cps`.
- `G97` dibaca dalam dialek LinuxCNC, Tormach dan FANUC, dengan `S` kekal dalam rpm, dan ditolak dalam dialek lain dengan mesej yang menamakan kod itu. `G92.1` dibaca dalam dialek RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG dan Carvera, dan ditolak dalam dialek FANUC dan Haas. Pembaca menyemak `G92.1` terhadap perkataan kumpulan 0 yang lain dan blok yang mempunyai dua perkataan mod pengumpar. `G96`, `G92`, `G92.2` dan `G92.3` ditolak dengan mesej yang menamakan kod itu. Pada Carvera, perkataan paksi pada blok set semula tidak menyebabkan pergerakan, dan blok set semula dengan kod gerakan yang nyata ditolak. Oleh itu, bahagian mukadimah yang ditulis oleh pascapemproses LinuxCNC dibaca semula sepenuhnya.

**Paksi A yang diindeks.** `--indexed-a +X` (atau `-X` untuk arah putaran terbalik) menyatakan bahawa mesin mempunyai paksi A yang berputar mengelilingi X melalui Y0 Z0 ofset titik sifar bahan kerja, seperti operasi paksi ke-4 CamCraft. Perkataan A yang bersendirian pada satu blok (G0, G1 atau tiada kod gerakan) memutarkan bahagian dan tidak menggerakkan sebarang titik mata alat; G91 menambah kepada indeks. Indeks baharu memulakan seksyen baharu. `--stock` menyatakan bahan kerja pada A0. Pergerakan pemotongan pada indeks A selain 0 dinilai terhadap bahan kerja dan peraturan pemegang alat dalam rangka bahagian (penemuan menyatakan, contohnya, "part frame, A90"), dan terhadap jarak gerakan X, Y dan Z mengikut perkataan programnya. Lekapan dan model mesin tidak dinilai untuk pergerakan itu, dan seksyen diindeks yang ofset titik sifar bahan kerjanya berbeza daripada ofset bahan kerja pada Y atau Z dinamakan sebagai tidak dinilai dalam semakan bahan kerja. Blok yang mempunyai perkataan A di samping X, Y atau Z, perkataan lengkok, pertukaran mata alat, perkataan satah, unit atau pampasan pemotong, lengkok atau kitaran tetap pada indeks selain 0, atau sebarang perkataan B atau C, ditolak dengan menyatakan barisnya.

**Model mesin URDF.** `--machine <file.mch>` membaca fail mesin. Apabila fail itu menyatakan `kinematics.default.urdf`, model mesin dibina daripada fail URDF, yang dibaca daripada folder fail `.mch`, dan jejaringnya daripada folder fail URDF. Pemuat menerima pautan kotak, silinder, sfera serta jejaring STL atau OBJ, menukar meter kepada mm dan radian kepada darjah, dan mengatur kedudukan model mengikut huruf paksi. Fail URDF atau jejaring yang hilang, tidak boleh dibaca atau tidak sah menyebabkan penolakan dengan exit 1 dan tidak sekali-kali berundur kepada model yang dijana; `.mch` tanpa `urdf` mengekalkan model yang dijana. Semakan perlanggaran bahagian mesin dijalankan pada jasad URDF dan menilai setiap pergerakan sebagai sapuan, dan penemuan menamakan titik sentuhan pertama. `travel` dalam fail mesin kekal sebagai had program. Pergerakan yang melepasi penghenti sendi URDF gagal dengan menyatakan barisnya sebagai had mekanikal, dan tiada nilai yang dikepit kepada had. Had URDF yang tidak sepadan dengan fail mesin menghasilkan satu nota.

## Pelayan ejen

`camcraft-cli mcp` memulakan pelayan Model Context Protocol pada stdio untuk ejen AI; `--connect <host:port>` menjadi jambatan ke tetingkap yang sedang berjalan yang dimulakan dengan `--mcp-port`. Ia tidak diliputi oleh contoh di atas.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
