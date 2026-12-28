+++
title = "Atur cara 4 paksi berterusan pertama anda"
description = "Sediakan, jalankan pascapemproses dan lakukan pemotongan udara bagi atur cara Rotary Parallel pada Tormach 770MX dan microARC 4, dengan paksi A berputar semasa gerakan hantaran."
weight = 7
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Panduan ini membawa satu kerja kecil dari mula hingga siap pada **Tormach 770MX** dengan meja putar **microARC 4**: satu larikan Rotary Parallel di sepanjang bar bulat. Kerja ini ialah kerja 4 paksi *berterusan*: paksi A berputar semasa operasi, dan pada sesetengah gerakan hantaran ia berputar serentak dengan X, Y dan Z. Untuk kerja *berindeks*, iaitu A berhenti sebelum setiap pemotongan, lihat [Bahagian 4 paksi pertama anda](@/guide/getting-started/first-4axis-part.md).

**Jalankan atur cara ini di udara tanpa memotong sebelum anda memotong bar dengannya.** Panduan ini melalui satu larian dalam simulator PathPilot dan satu larian di udara (gerakan hantaran tanpa memotong) tanpa bar dalam cuk, dan hanya selepas itu satu pemotongan. Dua larian tersebut membuktikan perkara yang mesti dibuktikan terlebih dahulu oleh atur cara berterusan: bahawa pengawal membaca perkataan A, hantaran `G93` dan kembali ke `G94` seperti yang ditulis oleh pascapemproses.

Bar itu terus melepasi model masuk ke dalam rahang cuk. Oleh itu, Rotary Parallel membiarkan muka hujung model di sebelah cuk: satu larikan menuruni muka itu akan menjadi pemotongan menembusi bar. Lihat [Muka hujung di sebelah cuk](#the-chuck-side-end-face).

Output berterusan `tormach.cps` ditulis berdasarkan empat gerakan ujian dalam simulator PathPilot. Belum ada atur cara lengkap yang dijalankan dalam simulator atau pada mesin.

Anda memerlukan fail mesin `tormach-770mx-microarc4.mch` dan pascapemproses `tormach.cps`. Kedua-duanya disertakan bersama CamCraft, sebagai mesin `Tormach 770MX + microARC 4` dan pascapemproses `Tormach PathPilot`.

Fail iringan dalam repositori:

- `examples/first-continuous-4axis-part.camproj`: projek yang telah siap.
- `examples/models/first-continuous-4axis-part.obj`: model.
- `examples/first-continuous-4axis-part.nc`: atur cara yang dijana oleh pascapemproses daripada projek ini. Setiap petikan kod G pada halaman ini disalin daripada fail ini.

Buka projek itu dalam aplikasi dengan **Open**, atau pascaproseskannya daripada [baris perintah](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Panduan langkah demi langkah ini meletakkan cuk di sebelah kiri meja. Untuk meja putar di sebelah kanan, lihat [Meja putar di sebelah kanan meja](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Kerja ini dan cara bar dipegang

Bahan kerja ialah bar bulat 3/4 in dalam cuk microARC 4, dengan 2 in terkeluar dari rahang. Model ialah silinder biasa, bergaris pusat 0.680 in dan panjang 1.25 in, di hujung bebas bar. Satu operasi, iaitu larikan Rotary Parallel dengan pengisar hujung ball-nose 1/8 in, memberikan kemasan kepada model.

![Pandangan sisi dan hujung bar dalam cuk: G54 X0 pada muka hujung bebas, Y0 dan Z0 pada garis tengah A, dan model sebagai garis bentuk putus-putus.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Paksi bar ialah paksi X, kerana microARC 4 berputar mengelilingi X. Ofset titik sifar bahan kerja G54 berada di hujung bebas bar, pada garis tengah A.

## Mesin, pascapemproses dan unit

1. **Pasang mesin.** Dalam panel pepohon projek (browser) aplikasi, klik baris **Machine**. Dalam senarai **Library**, pilih `Tormach 770MX + microARC 4`.
2. **Pilih pascapemproses.** Dalam panel pelayar aplikasi CamCraft, klik baris **Post** dan pilih `Tormach PathPilot` dalam senarai.
3. **Tetapkan unit.** Pada halaman yang sama, dalam baris **Program units**, pilih **Inches**. Atur cara ini bermula dengan `G20`.

Fail mesin menyatakan empat perkara tentang paksi A. Bandingkan setiap satu dengan mesin anda sebelum anda mempercayai sesuatu atur cara:

| Dalam fail mesin | Nilai | Apa yang menggunakannya |
|---|---|---|
| Paksi putar A mengelilingi X | `axis` 1, 0, 0 | Paksi yang dipadankan oleh operasi mesti berada pada garisan ini. Huruf yang ditulis oleh pascapemproses ialah A. |
| Jarak gerakan A | Tidak dinyatakan | Fail yang disertakan membenarkan kiraan A berterusan. Ia tidak memberikan had kedudukan A untuk pemeriksaan mesin atau pascapemproses. |
| `nose_to_axis` | 10.6 (inci) | [Pemeriksaan ayunan pengindeksan](@/guide/multi-axis/checks.md). Ini ialah jarak katalog dari hidung pengumpar ke garis tengah A pada kedudukan teratas Z. |
| A `max_normal_speed` | 360 (darjah seminit) | Pascapemproses mengehadkan setiap pusingan A kepada kadar ini. Fail mesin tanpa kadar A akan ditolak. |

Kadar A sebanyak 360 darjah seminit ialah kadar yang dijalankan oleh simulator PathPilot dalam gerakan ujian. Ia bukan angka daripada Tormach. Jarak gerakan A tidak dinyatakan dalam fail yang disertakan dan juga dalam projek contoh ini. Ini tidak mengesahkan tetapan PathPilot atau kabel dan lekapan mesin. Jika mesin anda mempunyai nilai lain, edit satu salinan fail mesin: lihat [Jenis mesin](@/guide/check-and-post/machines.md).

## Model, bahan kerja dan ofset titik sifar bahan kerja

1. **Import model.** Pilih **File** > **Import model…** dan pilih `examples/models/first-continuous-4axis-part.obj`. Fail OBJ tidak mempunyai unit dan CamCraft membaca nombornya sebagai milimeter. Paksi model ialah paksi X. Hujung bebasnya berada pada X 0 dan paksinya melalui Y 0, Z 0.
2. **Tetapkan bahan kerja.** Buka menu kumpulan **Setup** (klik namanya di bawah butang) dan pilih {{ <icon name="tree-stock" /> }} **Stock**. Pilih **Box** dan **Fixed size**. Taip **Length (X)** 2, **Width (Y)** 0.75 dan **Height (Z)** 0.75, kemudian, di bawah **Position and rotation**, **X center** -1, **Y center** 0 dan **Z bottom** -0.375. Setiap nilai digunakan apabila anda meninggalkan medannya. Kotak itu ialah 2 in bar yang terkeluar dari rahang. Bahan kerja Cylinder sentiasa berdiri di sepanjang Z, jadi ia tidak boleh menjadi bar di sepanjang X.
3. **Periksa ofset titik sifar bahan kerja.** Klik {{ <icon name="tree-wcs" /> }} **Origin**. Kekalkan **X origin**, **Y origin** dan **Z origin** pada 0.

Anda tidak memberitahu CamCraft di mana meja putar berada. Operasi putar memadankan paksi kisaran daripada model, dan paksi itu mesti berada pada garisan paksi A mesin. Pascapemproses kemudian memutarkan setiap titik mengelilingi ofset titik sifar bahan kerja. Oleh itu, G54 Y0 dan Z0 mesti berada pada garisan yang menjadi pusat putaran meja. Pada mesin:

- Tetapkan G54 X0 pada muka hujung bebas bar.
- Cari garis tengah A dalam Y: ukur kedua-dua sisi bar bulat dalam cuk dengan penunjuk dail dan ambil titik tengahnya. Tetapkan G54 Y0 di situ.
- Cari garis tengah A dalam Z: sentuh bahagian atas bar dan tolak jejarinya, 0.375 in. Tetapkan G54 Z0 di situ. Z0 ialah pusat bar, bukan bahagian atasnya.
- Periksanya: putarkan A sebanyak 180 darjah dan ukur bar itu sekali lagi dengan penunjuk dail. Jika kedua-dua bacaan berbeza, bar tidak berputar sepusat dalam cuk, dan separuh daripada perbezaan itu ialah ralat garis tengah anda.
- Tetapkan A kepada 0 di tempat yang anda mahu. Kerja ini tidak mempunyai ciri yang memerlukan satu sudut tertentu, tetapi gerakan A pertama dalam atur cara adalah mutlak.

## Mata alat

Gunakan pengisar hujung ball-nose 1/8 in. Hujungnya yang bulat mengikut titik sentuhan jejarian larikan itu. Rotary Parallel juga merancang dengan pengisar hujung rata atau mata alat bull-nose, tetapi atur cara sedemikian belum boleh dijana oleh pascapemproses: bahan kerja yang ditinggalkannya tidak diukur. Untuk bahagian yang anda mahu potong, gunakan mata alat ball-nose.

Klik {{ <icon name="tools" /> }} **Tools**, kemudian **New...** dan **New tool…**. Tetapkan **Type** kepada **Ball nose** dan taip nilai-nilai ini:

| Medan | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Kadar suapan (in/min) | 8 |

Pilih **Add tool**. Kelajuan dan kadar hantaran dalam projek ini ialah nombor contoh. Ia bukan cadangan untuk mesin, mata alat atau bahan anda.

Lurah mata alat lebih panjang daripada jejari bar, 0.375 in, kerana mata alat turun di muka hujung bebas hingga ke garis tengah A. Lihat [Periksa](#check-it).

## Operasi

Tambahkan {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** daripada kumpulan **Multi-axis** pada reben. Tetapkan **Tool** operasi itu kepada `BN 1/8`, iaitu pengisar hujung ball-nose, dan **Source** kepada model, `first-continuous-4axis-part`. Klik **Rename**, taip `Journal` dan pilih **Apply name**. Kemudian tetapkan nilai-nilai ini:

| Tab | Tetapan | Nilai |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (matikan **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | hidup |

Klik {{ <icon name="act-generate" /> }} **Generate**.

Perkara berikut menerangkan nombor-nombor tersebut:

- **Kelegaan ialah satu jejari.** Rotary Parallel membaca **Clearance Z** sebagai jarak dari paksi bar. 0.875 in ialah 1/2 in di luar permukaan luar bar. Mata alat keluar ke jejari ini sebelum A berputar antara dua larikan.
- **Atas dan bawah merangkumi seluruh bar.** **Bottom Z** ialah titik paling rendah di mana mata alat menyentuh bar dalam kedudukan asalnya. Pada -0.375, larikan mengelilingi bar sepenuhnya. Bottom Z di atas paksi mengehadkan pemotongan kepada lengkok atas bar.
- **Toleransi dan jarak sisi antara laluan adalah kasar.** Ia memastikan atur cara pendek (2871 baris) untuk larian pertama. Ia tidak menghasilkan permukaan yang baik.

Perkara berikut membezakan operasi berterusan yang lain:

- **Rotary Contour** membuat pemotongan berbentuk gelang mengelilingi bar yang berdiri pada paksinya. Ia menolak bar yang terletak di sepanjang X dan mengarahkan anda kepada Rotary Parallel.
- **Rotary Offset** melakukan larikan kasar dalam bentuk gelang mengelilingi bar. Setiap aras yang membuat pemotongan memerlukan dua pusingan A. Fail mesin yang disertakan kini membenarkan kiraan A berterusan, jadi penolakan jarak gerakan -360..360 yang dahulu tidak lagi terpakai. Panduan ini menggunakan Rotary Parallel untuk larikan kemasan akhirnya. Tiada larian Rotary Offset pada mesin yang dibuktikan di sini.
- Tiada operasi yang membalut lukisan (teks atau corak alur) mengelilingi silinder. Lihat [4 paksi berterusan](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Semak hasilnya

Klik {{ <icon name="act-show-paths" /> }} **Paths** dan lihat laluan mata alat. Gambar di bawah menunjukkan setiap gerakan atur cara yang dijana oleh pascapemproses, dengan X di sepanjang bar dan sudut A ke arah atas halaman.

![Setiap gerakan atur cara, dibentangkan: larikan hantaran yang bergerak di sepanjang bar pada satu sudut A, memutarkan A merentasi muka hujung bebas, dan bergerak balik pada sudut lain, dengan pergerakan pantas di hujung sebelah cuk.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Gerakan hantaran membuat larikan di sepanjang bar. Satu larikan bergerak di sepanjang bar pada satu sudut A. Di hujung bebas, ia melepasi hujung model, memutarkan A merentasi muka hujung, dan bergerak balik pada sudut lain. Di hujung sebelah cuk, mata alat berhenti pada X-1.25, keluar ke jejari kelegaan, memutarkan A di situ dengan pergerakan pantas dalam langkah-langkah kecil, dan masuk semula.

**Muka hujung bebas.** Di hujung bebas, larikan melepasi model sejauh 1/16 in (jejari mata alat), dan di situ mata alat turun di muka hujung hingga ke garis tengah A: atur cara mempunyai gerakan hantaran pada X0.0625 dengan Z di bawah 0. Ini ialah gerakan di udara tanpa memotong, kerana bahan kerja berakhir pada X0.

<a id="the-chuck-side-end-face"></a>

### Muka hujung di sebelah cuk

Di hujung cuk, bahan kerja memanjang 3/4 in melepasi model, masuk ke dalam rahang. Satu larikan menuruni muka hujung itu akan menghasilkan lurah selebar 1/8 in dari lapisan luar bar hingga ke pusatnya, dan bahagian itu akan tercabut daripada bar. Rotary Parallel membaca bahan kerja dan meninggalkan muka hujung itu tanpa dimesin. Atur cara tidak mempunyai gerakan hantaran melepasi X-1.25, dan pada X-1.25 mata alat kekal pada jejari model. Operasi menyatakannya dalam satu nota, dalam milimeter:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Peraturannya begini. Jika bahan kerja memanjang melepasi satu hujung model lebih daripada satu diameter mata alat, pusat bebola tidak bergerak melepasi hujung model itu. Separuh daripada bebola bergerak melepasinya, dan di situ kedalaman pemotongannya tidak melebihi permukaan model. Jika bahan kerja berakhir bersama model, atau memanjang sebanyak satu diameter mata alat atau kurang, muka hujung menerima pemotongan sampai ke garis tengah seperti di hujung bebas.

Operasi itu mempunyai nota kedua. Nota itu menyatakan bahawa larikan mengelilingi bar sepenuhnya, jadi mesin mesti memutar bahagian melalui satu pusingan penuh A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft hanya mengetahui bahan kerja yang anda tetapkan. Jadikan bahan kerja sepanjang bar yang terkeluar daripada rahang. Jika bahan kerja berakhir di tempat model berakhir, CamCraft menganggap kawasan di situ sebagai udara kosong dan atur cara melakukan pemotongan menembusi bar.

Apabila anda menjalankan pascapemproses, CamCraft juga menjalankan pemeriksaan berikut:

- **Pemeriksaan mesin.** Jika fail mesin menyatakan jarak gerakan paksi A, setiap sudut A mesti berada dalam jarak gerakan itu. Fail yang disertakan dan contoh ini tidak menyatakan jarak gerakan A, jadi pemeriksaan ini tidak memberikan had kedudukan A.
- **Pemeriksaan jejarian.** Pemotong diperiksa terhadap model untuk mengesan pemotongan yang termasuk ke dalam bahagian apabila operasi dijana.

Paparan bahan kerja boleh menunjukkan penyingkiran bahan semasa bahagian berputar. Keputusan bahan kerja tidak menilai atur cara putar. Gambar daripada {{ <icon name="act-simulate" /> }} **Simulate** bukan pemeriksaan pemotongan yang termasuk ke dalam bahagian. **Deviate** dan hasil pascapemproses melaporkan bahawa bahan kerja tidak dinilai. Hasil pascapemproses bermula dengan:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Ini ialah kenyataan bahawa bahan kerja tidak dinilai. Ia bukan keputusan lulus. Atur cara masih dihasilkan oleh pascapemproses. Lihat [Pemeriksaan](@/guide/multi-axis/checks.md).

## Jalankan pascapemproses untuk atur cara

Klik {{ <icon name="act-post" /> }} **Post** dan simpan `first-continuous-4axis-part.nc`. Atur cara bermula seperti atur cara berindeks: Z bergerak ke bahagian atas jarak gerakannya, dan A bergerak ke sudut pertamanya pada barisnya sendiri.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Selepas gerakan A yang pertama, Z ialah jarak dari garis tengah A. Larikan pertama berada pada Z0.3399, iaitu jejari model. Gerakan yang tidak memutar A ialah gerakan `G94` biasa: perkataan F-nya ialah inci per minit.

### Gerakan yang memutar A bersama X, Y dan Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Pascapemproses menulis `G93` pada gerakan hantaran pertama yang memutar A bersama-sama X, Y atau Z. `G93` ialah kadar suapan masa songsang: perkataan F bukan kelajuan. Ia ialah 1 dibahagikan dengan masa gerakan dalam minit, dan setiap baris `G93` mempunyai perkataan F-nya sendiri.

- `F7.347` ialah 1/7.347 minit, kira-kira 8.2 saat, untuk gerakan sejauh 1.089 in. Itulah kadar suapan 8 in/min bagi operasi tersebut.
- Gerakan yang pendek mempunyai perkataan F yang besar. `F812.641` ialah gerakan selama 0.07 saat. Perkataan F yang besar dalam `G93` bukan kelajuan tinggi.

Pascapemproses menggunakan `G93` disebabkan oleh apa yang dilakukan simulator PathPilot dengan mod yang satu lagi. Dalam `G94`, `G1 X4 A180 F20` mengambil masa 12 saat: pengawal mengenakan F pada jarak X, Y, Z sahaja, dan A bergerak sekali dalam masa yang sama (bacaan Hub 2). Oleh itu, gerakan dengan jarak X, Y, Z yang kecil dan putaran A yang besar akan menggerakkan A secepat yang dibenarkan oleh jarak yang pendek itu. Dengan `G93`, pascapemproses menyatakan masa bagi setiap gerakan. Simulator menerima `G93` dan menjalankan `G93 G1 X4 A180 F5` dalam 12 saat, iaitu 1/5 minit (bacaan Hub 3).

### Had kadar A, dan gerakan yang memutar A sahaja

Pascapemproses memberikan setiap gerakan masa yang lebih panjang antara dua masa: masa untuk mata alat bergerak sepanjang laluannya pada kadar suapan operasi, dan masa untuk A berputar pada kadar A dalam fail mesin. Had panjang laluan merangkumi trajektori melengkung relatif kepada bahagian antara perkataan XYZ dan A yang telah dibundarkan. Pembundaran menjadikan gerakan lebih perlahan, bukan lebih laju.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Gerakan ini berada pada muka hujung bebas, di mana laluannya pendek dan putaran A besar. Kadar A menentukan masa: dari A186.086 ke A183.75 ialah 2.336 darjah, dan 2.336 x 154.109 ialah 360 darjah per minit.
- `G94` berada pada barisnya sendiri sebelum gerakan yang bukan hantaran `G93`.
- `G1 A182.334 F360` memutar A sahaja. Ia kekal dalam `G94`, dan perkataan F-nya ialah darjah per minit: dalam simulator, `G1 A180 F360` mengambil masa 30 saat (bacaan Hub 4).
- `G93` berada pada gerakan seterusnya yang memutar A bersama X, Y atau Z.

### Kiraan A diteruskan

Petikan yang sama melalui 180 darjah: A182.334, A180, A178.582. Pascapemproses tidak menulis A-177.666 untuk sudut sebelum 180. Dalam simulator, dari A350, gerakan `G1 A10 F360` memutar A berundur sebanyak 340 darjah dan berhenti pada 10 (bacaan Hub 1): PathPilot membaca A sebagai bilangan darjah biasa. Ia tidak berbalik kepada sifar pada 360 dan ia tidak mengambil jalan yang pendek. Jadi setiap perkataan A ialah sudut yang paling hampir dengan sudut sebelumnya, dan kiraan diteruskan melepasi 180 dan melepasi 360.

![Perkataan A bagi setiap baris atur cara: ia kekal antara -85.741 dan 265.687 darjah; skala carta bukan had mesin, dan baris dalam G93 ditandakan di bawah.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Dalam atur cara ini, A kekal antara -85.741 dan 265.687 darjah. Atur cara yang berputar melepasi had dalam fail mesin tersuai akan ditolak. Fail yang disertakan tidak mempunyai had A sedemikian. Pascapemproses tidak menulis putaran balik (unwind) di dalam sesuatu operasi.

### Penghujung operasi

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` kembali sebelum pergerakan pantas yang terakhir, jadi tiada operasi yang berakhir dalam `G93`. Atur cara berakhir dengan Z di bahagian atas jarak gerakannya dan A pada sudut terakhirnya, 265.686. Operasi seterusnya dalam atur cara yang lebih panjang menaikkan Z dan menyatakan A pertamanya sendiri antara -180 dan 180.

<a id="what-the-post-refuses"></a>

## Apa yang ditolak oleh pascapemproses

`tormach.cps` menolak kes-kes berikut, menyebut dengan jelas kes yang ditolak, dan tidak menulis sebarang fail:

| Kes | Mesej penolakan mengandungi |
|---|---|
| A berubah dalam satu operasi, tetapi fail mesin tidak menyatakan sebarang kadar A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A berputar melepasi jarak gerakan A yang dinyatakan dalam fail mesin tersuai | `A counts on through 360 (PathPilot does not roll A over)` |
| Lengkok, kitaran terbina atau gerakan kuar yang akan memutar A | `the post writes a turning A on straight G0 / G1 moves only` |
| Gerakan yang memutar A dari titik permulaan yang tidak diketahui oleh pascapemproses | `its path and time cannot be judged` |
| Gerakan yang memutar A dan tidak dapat dipecahkan cukup halus untuk kekal pada laluannya | `still bows` |
| Kecondongan yang tidak boleh dihasilkan oleh paksi A mengelilingi X (senget B atau C) | `the A axis about X cannot reach it` |

Baris kedua dari bawah adalah mengenai laluan antara dua titik. Mesin menggerakkan X, Y dan Z dalam garis lurus semasa A berputar, jadi mata alat tidak bergerak lurus merentasi bahagian. Pascapemproses memecahkan setiap gerakan sedemikian kepada gerakan yang lebih pendek sehingga ralatnya kurang daripada 0.0002 in. Inilah sebabnya atur cara mempunyai banyak baris `G93` yang pendek.

Penolakan bukan ralat dalam projek anda. Ia bermaksud pascapemproses tidak dapat menulis atur cara yang selamat untuk kes tersebut. Lihat [Membaca penolakan](@/guide/reference/refusals.md).

## Buktikannya dalam simulator PathPilot

Jalankan atur cara dalam simulator PathPilot sebelum menjalankannya pada mesin. PathPilot HUB daripada Tormach mempunyai simulator 770MX.

1. Mulakan simulator 770MX. Dalam tetapan PathPilot, hidupkan paksi ke-4. Empat gerakan ujian telah dijalankan dengan PathPilot v2.14.4 dan jenis paksi ke-4 `4" 4th Axis`. Dokumen microARC 4 daripada Tormach memberikan langkah-langkah untuk mesin.
2. Masukkan T1 dalam jadual mata alat, berserta panjangnya.
3. Tetapkan G54 supaya atur cara mempunyai ruang: Z0 ialah garis tengah A, dan mata alat bergerak dari Z0.875 ke bawah hingga sedikit di bawah Z0.
4. Muatkan `first-continuous-4axis-part.nc` dan jalankannya.

Periksa perkara berikut. Untuk melaporkan hasil, buka isu baharu dengan versi CamCraft dan PathPilot, atur cara yang digunakan, dan apa yang anda perhatikan:

- Atur cara dimuatkan tanpa ralat pada baris `G93` atau `G94`, dan berjalan hingga `M30`.
- Pada baris 2686, kedudukan A ialah 180. Pada baris sebelumnya, A ialah 183.75 dan 182.334. Pada baris seterusnya, ia menurun kepada 178.582 dan 176.25. Ia tidak melalui 0.
- Kedudukan A kekal antara -85.741 dan 265.687.
- Baris 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, mengambil masa kira-kira 8 saat.
- Selepas atur cara, pengawal berada dalam `G94`.

## Pada mesin: blok tunggal, kemudian pemotongan udara

Simulator tidak menunjukkan cuk anda, panjang mata alat anda atau arah putaran meja anda. Tetapkan ofset titik sifar bahan kerja dengan bar di dalam cuk, seperti di atas. Kemudian keluarkan bar, dan lakukan langkah-langkah ini mengikut urutan.

1. **Periksa arah A.** Letakkan bar atau penunjuk di dalam cuk untuk langkah ini sahaja. Dalam MDI, dengan mata alat berada jauh daripada halangan, jalankan `G0 A90` dari A0. Sisi yang menghadap anda (bahagian depan) mesti bergerak ke atas. Jika bahagian belakang yang naik, berhenti: arahnya terbalik bagi pascapemproses ini. Jangan jalankan atur cara.
2. **Kosongkan cuk.** Atur cara bergerak ke X-1.25, dan rahang berada pada X-2. Pastikan nat collet tidak melanggar badan cuk dan rahang pada X tersebut apabila mata alat berada pada jejari bar.
3. **Ketahui kedudukan G30 anda.** Penukaran mata alat bergerak ke kedudukan G30 yang disimpan, dan A boleh berputar di situ. Kekalkan Z bagi G30 yang disimpan pada bahagian paling atas jarak gerakan paksi.
4. **Jalankan bahagian permulaan dalam blok tunggal.** Tetapkan override kadar suapan dan pergerakan pantas pada nilai rendah. Langkah satu demi satu melalui baris-baris hingga ke baris `G93` yang pertama (baris 255). Perhatikan bahawa `G53 G0 Z0` mengangkat Z sebelum `G0 A44.604`, dan setiap pergerakan pantas antara dua laluan berada pada Z0.875.
5. **Jalankan seluruh atur cara di udara tanpa memotong.** Pastikan cuk kosong dan override rendah, dengan satu tangan pada butang tahan kadar suapan (feed hold). Perhatikan kedudukan A melepasi 180 berhampiran baris 2686 tanpa lompatan.
6. **Lakukan pemotongan hanya selepas larian di udara yang baik.** Jika satu langkah di atas tidak seperti yang diterangkan, berhenti: jangan letakkan bar di dalam cuk untuk atur cara ini.

Jika setiap langkah adalah seperti yang diterangkan, mesin anda membaca A berterusan, `G93` dan `G94` sebagaimana pascapemproses menulisnya. Sila rekodkan versi PathPilot dan hasilnya dalam isu baharu, bersama versi CamCraft dan atur cara yang digunakan.

## Sebelum anda melakukan pemotongan pada bar

Atur cara ini membiarkan muka hujung di sebelah cuk, jadi pemotongannya tidak menembusi bar. Belum ada atur cara berterusan yang lengkap dipotong pada mesin. Perkara berikut kekal menjadi tanggungjawab anda:

- Bahan kerja dalam projek mestilah bar yang berada di dalam cuk: 3/4 in merentang, 2 in terkeluar dari rahang, dengan hujung bebasnya pada G54 X0. Dengan bar yang lebih panjang atau lebih tebal, tukar bahan kerja dan jana semula.
- Laluan ini membuang 0.035 in daripada jejari bar dalam satu pemotongan. Laluan yang bermula pada X-1.25 bermula dengan terjunan ke dalam lapisan permukaan bar.
- Kelajuan dan nilai kadar suapan ialah nombor daripada contoh ini. Nombor tersebut bukan cadangan.
- Jalankan pemotongan pertama dengan override rendah dan satu tangan pada butang tahan kadar suapan (feed hold).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
