+++
title = "Beralih daripada sistem CAM lain"
description = "Apa yang boleh anda bawa masuk ke dalam CamCraft daripada sistem CAM semasa anda, cara membawanya, dan apa yang perlu anda buat semula."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

CamCraft membaca formatnya sendiri dan format neutral. Ia tidak membaca fail pustaka data mata alat, fail projek atau pascapemproses daripada mana-mana sistem CAM lain, dan tiada apa-apa di sini memintanya berbuat demikian. Anda membawa masuk bahagian dan senarai mata alat dalam format biasa, dan anda mencipta semula yang selebihnya. Halaman ini menerangkan proses tersebut, bermula dengan mata alat.

## Menaik taraf kepada 0.26.0

CamCraft 0.26.0 menyimpan format projek **78**. Ia membuka projek lama yang disokong dan menukarnya semasa dimuatkan. Binaan lama, termasuk 0.25.0, menolak projek yang disimpan oleh 0.26.0. Simpan salinan lama jika orang lain masih memerlukan binaan yang lebih lama. Perubahan format ini merangkumi maksud lebar perentas Deburr, urutan penciptaan persediaan dan tempahan mata alat yang disimpan.

Jana semula setiap operasi **part-off** sebelum menjalankan pascapemproses pada projek lama. Tebal potongan kini terletak sepenuhnya di sebelah bar bagi satah memenggal; laluan lama yang disimpan dalam cache tidak boleh diproses oleh pascapemproses sehingga ia dijana semula.

Keluaran kemudian mengubah format projek sekali lagi. Nota keluaran menyenaraikan setiap perubahan, dan CamCraft yang lebih lama menolak projek yang lebih baharu.

Bagi fail **STEP** tanpa unit panjang, aplikasi desktop bertanya sama ada model dilukis dalam **millimetres** atau **inches**. Pilih unit yang dimaksudkan; Cancel tidak mengimport apa-apa. CamCraft tidak lagi menganggap unitnya milimeter. Import melalui MCP dan skrip mesti menyatakan `units` (`"mm"` atau `"in"`). Lihat [Unit dan koordinat](@/guide/reference/units-and-coordinates.md#imported-models) untuk peraturan unit sedia ada serta had bagi pemegang alat dan lekapan.

## Alat

Caranya ialah: eksport senarai mata alat daripada sistem CAM semasa anda dalam bentuk neutral (kebanyakan sistem boleh menulis senarai mata alat dalam CSV atau hamparan), petakan lajurnya kepada medan mata alat CamCraft, tulis fail pustaka data mata alat CamCraft, dan import fail itu.

Jadual mata alat Tormach PathPilot (`.csv`) atau jadual Hurco WinMax (`.TCM`) tidak memerlukan fail sedemikian: CamCraft mengimportnya secara terus. Lihat [Jadual mata alat mesin](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Fail pustaka data mata alat

Pustaka data mata alat ialah fail JSON dalam format `camcraft-tools` milik CamCraft sendiri, versi 1. Aplikasi mencadangkan sambungan `.camtools`; nama `.json` juga boleh digunakan. Rupanya seperti ini:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` mestilah tepat seperti yang ditunjukkan. `version` ialah 1 untuk bentuk ringkas ini; CamCraft membaca versi 1 hingga 11 (mata alat dengan `max_chip_load` yang dinyatakan menjadikan fail itu versi 11). `units` adalah pilihan, dan jika ada mestilah `"mm"`: setiap panjang dalam fail adalah dalam milimeter, tanpa mengira unit yang dipaparkan oleh aplikasi. Tukarkan helaian data mata alat yang berunit inci sebelum menulis fail.
- Setiap mata alat memerlukan `name` yang tidak kosong dan unik. Nama berulang, definisi yang tiada atau definisi yang gagal dalam semakan kewarasan CamCraft menyebabkan seluruh fail ditolak, dengan nama yang berkenaan dinyatakan; tiada apa-apa yang diimport separuh jalan.
- Senarai objek `{name, definition}` semata-mata, tanpa sampul luar, juga diterima.

`definition` bagi sesuatu mata alat mengandungi medan berikut. Setiap medan diwajibkan kecuali ditandakan sebagai pilihan; gunakan `0` apabila sesuatu medan tidak terpakai bagi jenis mata alat itu:

| Medan | Maksud |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, jenis kerja larik `turning`, `groove`, `thread` dan `form`, dan banyak lagi; bagi jenis yang tidak disenaraikan di sini, salin perkataan itu daripada eksport mata alat jenis tersebut (lihat di bawah). |
| `diameter` | Diameter pemotongan, mm. Mesti melebihi 0 dan tidak lebih daripada 500. |
| `corner_r` | Jejari selekoh, mm. `0` untuk pengisar hujung rata; tidak lebih daripada separuh diameter. |
| `tip_angle` | Sudut mata terangkum dalam darjah, dibaca oleh gerudi (contohnya `118`). Pilihan, nilai lalai `0`. |
| `pitch` | Pic bebenang dalam mm setiap pusingan, dibaca oleh tap. Pilihan, nilai lalai `0`. |
| `flute_len` | Panjang bahagian pemotong yang beralur (flute), mm. |
| `shank_d`, `shank_len` | Diameter dan panjang batang, mm. |
| `holder_d`, `holder_len` | Diameter dan panjang silinder pemegang alat, mm: jasad pemegang alat ringkas yang digunakan oleh pemeriksaan perlanggaran. |
| `material_group` | Label teks bagi bahan yang menjadi sasaran kelajuan dan suapan yang dicadangkan. |
| `rpm`, `feed` | Kelajuan pengumpar (rpm) dan kadar suapan (mm/min) yang dicadangkan. |

Medan pilihan termasuk `flutes` (bilangan mata pemotong, yang dibaca oleh cadangan hantaran setiap gigi) dan `number` (nombor mata alat pada pengawal; tanpanya, mata alat dipascaproses sebagai kedudukannya dalam senarai).

Cara terpantas untuk melihat setiap medan bagi jenis yang anda perlukan ialah menambah satu mata alat sedemikian dalam aplikasi, menjalankan **Export library...** pada halaman **Tool library** dan membuka fail itu; eksport tersebut ialah JSON berformat kemas yang boleh anda baca dan sunting secara manual.

### Contoh lengkap: CSV kepada `camcraft-tools`

Katakan eksport senarai mata alat anda kelihatan seperti ini (panjang dalam mm; nama lajur ialah apa sahaja yang ditulis oleh sistem anda, anda hanya perlu memetakannya sekali):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Fail CamCraft yang sepadan mengandungi tiga mata alat yang sama:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Perhatikan apa yang terpaksa diputuskan oleh penukaran itu. Lajur `stick_out` menjadi `shank_len`; saiz pemegang alat tiada dalam CSV, jadi skrip memasukkan satu silinder pemegang alat lalai (40 mm kali 50 mm di sini) yang anda gantikan dengan pemegang alat sebenar anda selepas itu; `tip_angle` ialah sudut mata gerudi, yang tidak dibawa oleh CSV, jadi skrip menyatakan 118 darjah. Semak setiap satu daripada ini dengan helaian data mata alat anda.

Satu skrip pendek melakukan penukaran itu. Ini ialah Python 3, tanpa pakej tambahan:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Jalankannya sebagai `python convert.py tools.csv shop.camtools`. Jika helaian data mata alat anda dalam inci, darabkan panjang dengan 25.4 dan kadar suapan (inci setiap minit) dengan 25.4 dalam skrip. Semak output skrip dengan mengimportnya: CamCraft menolak fail yang tidak difahaminya dan menamakan mata alat serta medan yang bermasalah.

### Mengimport pustaka

Pada halaman **Tool library**, pilih **Import library...** dan pilih fail itu. Di sebelah butang tersebut, pilihan mod menentukan apa yang perlu dilakukan terhadap nama yang sudah ada dalam dokumen:

- **Add (rename duplicates)**: tidak sekali-kali menulis ganti. Mata alat yang sama dengan yang sudah anda ada akan dilangkau; mata alat bernama sama yang berbeza dimasukkan dengan nama baharu seperti `Name (2)`.
- **Update same-named**: mata alat bernama sama mengambil definisi daripada fail di tempat asalnya, dengan mengekalkan nombor mata alatnya, supaya operasi yang menggunakannya kekal terikat dan ditunjukkan sebagai lapuk sehingga anda menjananya semula. Nama yang tiada dalam dokumen akan ditambah.
- **Replace library**: fail itu menjadi keseluruhan set mata alat dokumen. Mata alat yang tiada dalam fail akan dibuang; jika sesuatu operasi menggunakan salah satu daripadanya, seluruh import ditolak dan tiada apa-apa berubah.

Import melaporkan apa yang telah dilakukannya (ditambah, dinamakan semula, dilangkau, dikemas kini, dan bagi Replace, dibuang), dan setiap import ialah satu langkah buat asal. Import yang sama tersedia daripada skrip sebagai `cam.importTools(path, "add" | "update" | "replace")`, dan `cam.exportTools(path)` menulis mata alat dokumen kembali sebagai fail pustaka, yang juga merupakan sandaran yang mudah. Jalankan skrip dengan `camcraft-cli script`; kata kerja disenaraikan dalam `assets/scripts/cam.d.ts`.

### Pemegang alat

Sesuatu mata alat bermula dengan silinder pemegang alat biasa daripada `holder_d` dan `holder_len`. Mata alat juga boleh membawa profil pemegang alat yang dilukis atau model pemegang alat yang diletakkan, yang ditetapkan pada seksyen Body dalam editor mata alat (**Import body...**). Fail pustaka membawa jasad sedemikian di bawah kunci `body` dan mengimportnya secara lalai (`holders` bernilai true dalam `cam.importTools`; hantar `false` untuk mengecualikannya, dan ringkasan kemudian mengira pemegang alat yang dikecualikan). Model pemegang alat yang diimport daripada fail STEP pembekal mengikut pemeriksaan unit dan peletakan yang sama seperti yang diterangkan dalam [panduan lekapan pembekal](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Semak sebelum membuat pemotongan

Selepas mengimport, bandingkan beberapa mata alat dengan helaian data mata alat anda: diameter, panjang bahagian pemotong, juntaian dan nombor mata alat. Nombor mata alat paling penting. Mata alat tanpa `number` dipascaproses sebagai kedudukannya dalam senarai, dan CamCraft enggan menjalankan pascapemproses pada atur cara yang di dalamnya dua mata alat akan dipascaproses dengan nombor yang sama.

## Model

Bawa masuk bahagian dengan **File > Model**. STEP ialah format yang diutamakan; jejaring STL dan OBJ juga diterima. Model disimpan dalam milimeter. Fail STEP yang menyatakan unit inci dibaca dalam inci dan ditunjukkan dalam milimeter, jadi semak satu dimensi yang diketahui dengan lukisan anda: jika ia tersasar sebanyak 25.4 kali, betulkan fail itu sebelum meneruskan.

Model STEP ditukar menjadi jejaring segi tiga. Had bagi jejaring itu ialah bajet faset STEP, iaitu 30 juta segi tiga secara lalai. Model yang terlalu besar untuk bajet itu diimport dalam bentuk yang dikurangkan, dan CamCraft menyatakan sejauh mana permukaannya dihampiri: semakan terhadapnya lebih ketat, dan operasi pada model yang terlalu kasar untuk disemak ditolak pada peringkat pascapemprosesan. Importnya semula dengan bajet yang lebih besar untuk mengatasinya: tetapkan **STEP facet budget (next import)** pada halaman model sebelum mengimport, atau berikannya daripada skrip, `cam.import(path, name, facetBudget)`. Dengan mana-mana cara, ia menerima 1 000 hingga 60 000 000.

## Mesin dan pascapemproses

Pilih mesin terbina dalam dan pascapemproses yang paling hampir dengan mesin anda dalam **Setup**; lihat [Persediaan](@/guide/set-up/setups.md) dan [Pascapemprosesan](@/guide/check-and-post/posting.md). CamCraft disertakan dengan fail mesin (`.mch`) untuk mesin kisar generik, mesin larik dan mesin gabungan larik dan kisar (mesin larik dengan alat bermotor), serta untuk beberapa mesin Tormach dan mesin lain, dan pascapemproses (skrip `.cps`) untuk Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera dan Fanuc Lathe. Bagi mesin yang tiada failnya, panduan penyumbang [Penyediaan mesin baharu](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) menyatakan perkara yang direkodkan oleh fail mesin dan dari mana fakta-faktanya diperoleh.

Pascapemproses sistem semasa anda tidak dibawa bersama, dan outputnya tidak patut disalin. Cipta semula mesin itu dalam fail `.mch` berdasarkan manual mesin anda sendiri, dan gunakan atau tulis pascapemproses CamCraft. Tiada apa-apa diimport daripada fail mesin atau pascapemproses sistem lain.

Atur cara pertama yang dipascaproses oleh CamCraft untuk sesuatu mesin dibuktikan seperti mana-mana pascapemproses baharu: baca G-code, buat larian kering dengan pengumpar dimatikan dan Z dinaikkan, dan jalankannya satu blok demi satu blok sebelum ia membuat sebarang pemotongan. Lulus semakan CamCraft bukanlah perakuan bahawa mesin anda selamat.

## Konsep

Sistem semasa anda mempunyai nama sendiri untuk perkara ini; nama dalam CamCraft ialah:

| Idea | Dalam CamCraft |
|---|---|
| Cara pelekapan dan orientasi bahagian | **Persediaan**, dengan mesin dan pascapemprosesnya sendiri jika anda mahu |
| Sistem koordinat bahan kerja | **Ofset titik sifar bahan kerja** bagi persediaan, ditetapkan daripada **Setup > Origin** |
| Bahan mentah | **Stock**, yang boleh diteruskan daripada persediaan terdahulu |
| Satu langkah pemotongan | **operation**, dalam senarai persediaan |
| Mata alat pemotong | **tool** dalam pustaka data mata alat, dengan nombor pengawal |
| Penulis fail NC | **Pascapemproses** (`.cps`), dijalankan dengan fakta `.mch` mesin |

CamCraft enggan melakukan pascapemprosesan apabila ia tidak dapat menunjukkan bahawa sesuatu atur cara selamat terhadap model, bahan kerja, lekapan dan fakta mesin yang diketahuinya. Hal itu mungkin terasa lebih ketat daripada yang biasa anda alami; lihat [Apabila CamCraft menolak](@/guide/reference/refusals.md).

## Perkara yang tidak dipindahkan

Laluan mata alat pemotong dan atur cara NC yang sedia ada tidak diimport. Operasi dijana semula dalam CamCraft daripada bahagian tersebut, dan atur cara dipascaproses semula. Kadar suapan, kelajuan dan setiap parameter operasi dimasukkan semula; letakkan helaian persediaan kerja lama anda di sebelah skrin semasa anda melakukannya. Mesin dan pascapemproses dicipta semula seperti yang diterangkan di atas.

## Senarai semak kerja pertama

1. Pasang dan semak aplikasi ([Pemasangan](@/guide/getting-started/install.md), [Larian pertama](@/guide/getting-started/first-run.md)).
2. Import senarai mata alat anda dan bandingkannya dengan helaian data mata alat anda.
3. Import bahagian dan semak satu dimensi, termasuk unitnya.
4. Tetapkan mesin, pascapemproses, bahan kerja dan ofset titik sifar bahan kerja ([Persediaan](@/guide/set-up/setups.md)).
5. Tambah operasi dan jananya; baca diagnostik.
6. Lakukan pascapemprosesan ([Pascapemprosesan](@/guide/check-and-post/posting.md)). Penolakan ialah satu hasil, bukan kerosakan: bacalah ia ([Penolakan](@/guide/reference/refusals.md)).
7. Baca G-code. Buat larian kering dengan pengumpar dimatikan dan Z dinaikkan, kemudian jalankan satu blok demi satu blok pada pengawal sebelum memotong bahan.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
