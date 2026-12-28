+++
title = "Program 4 sumbu kontinu pertama Anda"
description = "Siapkan, post, dan jalankan tanpa memotong bahan sebuah program Rotary Parallel pada Tormach 770MX dan microARC 4, dengan sumbu A berputar selama gerakan asutan."
weight = 7
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Panduan ini membahas satu pekerjaan kecil dari awal sampai akhir pada **Tormach 770MX** dengan meja putar **microARC 4**: satu lintasan Rotary Parallel di sepanjang batang bulat. Pekerjaannya adalah 4-sumbu *kontinu*: sumbu A berputar di dalam operasi, dan pada sebagian gerakan asutan sumbu ini berputar bersamaan dengan X, Y, dan Z. Untuk pekerjaan *terindeks*, yaitu A berhenti sebelum setiap pemotongan, lihat [Komponen 4-sumbu pertama Anda](@/guide/getting-started/first-4axis-part.md).

**Jalankan program ini tanpa memotong bahan (air cut) sebelum Anda memotong batang dengannya.** Panduan ini menjalankan program di simulator PathPilot, lalu uji jalan tanpa memotong dengan cekam tanpa batang, dan baru setelah itu pemotongan. Kedua uji jalan tersebut membuktikan hal yang harus dibuktikan lebih dahulu oleh program kontinu: bahwa kontrol membaca kata A, asutan `G93`, dan kembalinya ke `G94` sebagaimana ditulis oleh post.

Batang berlanjut melewati model sampai ke dalam rahang cekam. Karena itu, Rotary Parallel tidak mengerjakan muka ujung model di sisi cekam: lintasan yang turun pada muka itu akan menjadi pemotongan yang menembus batang. Lihat [Muka ujung sisi cekam](#the-chuck-side-end-face).

Output kontinu dari `tormach.cps` ditulis berdasarkan empat gerakan uji di simulator PathPilot. Belum ada satu pun program lengkap yang dijalankan di simulator atau di mesin.

Anda memerlukan file mesin `tormach-770mx-microarc4.mch` dan post `tormach.cps`. Keduanya disertakan bersama CamCraft, sebagai mesin `Tormach 770MX + microARC 4` dan post `Tormach PathPilot`.

File pendamping di repositori:

- `examples/first-continuous-4axis-part.camproj`: proyek yang sudah jadi.
- `examples/models/first-continuous-4axis-part.obj`: model.
- `examples/first-continuous-4axis-part.nc`: program yang di-post oleh proyek. Setiap cuplikan G-code di halaman ini disalin dari file ini.

Buka proyek di aplikasi dengan **Open**, atau lakukan posting dari [baris perintah](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Panduan langkah demi langkah ini menempatkan cekam di sisi kiri meja. Untuk sumbu putar di sisi kanan, lihat [Sumbu putar di sisi kanan meja](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Pekerjaan dan cara batang dipegang

Benda kerjanya adalah batang bulat 3/4 in di dalam cekam microARC 4, dengan 2 in menonjol dari rahang. Modelnya adalah silinder polos, berdiameter 0.680 in dan panjang 1.25 in, di ujung bebas batang. Satu operasi, yaitu lintasan Rotary Parallel dengan end mill ball-nose 1/8 in, menyelesaikan model tersebut.

![Tampak samping dan tampak ujung batang di dalam cekam: G54 X0 pada muka ujung bebas, Y0 dan Z0 pada garis sumbu A, dan model sebagai garis kontur putus-putus.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Sumbu batang adalah sumbu X, karena microARC 4 berputar mengelilingi X. Titik nol kerja G54 berada di ujung bebas batang, pada garis sumbu A.

## Mesin, post dan satuan

1. **Pasang mesin.** Di browser, klik baris **Machine**. Di daftar **Library**, pilih `Tormach 770MX + microARC 4`.
2. **Pilih post.** Di browser, klik baris **Post** dan pilih `Tormach PathPilot` dalam daftar.
3. **Atur satuan.** Pada halaman yang sama, di baris **Program units**, pilih **Inches**. Program ini diawali dengan `G20`.

File mesin menyatakan empat hal tentang sumbu A. Bandingkan masing-masing dengan mesin Anda sebelum Anda memercayai sebuah program:

| Di file mesin | Nilai | Yang menggunakannya |
|---|---|---|
| Sumbu putar mengelilingi X | `axis` 1, 0, 0 | Sumbu yang dicocokkan oleh operasi harus berada pada garis ini. Huruf yang di-post adalah A. |
| Jarak gerak A | Tidak dinyatakan | File yang disertakan mengizinkan hitungan A yang kontinu. File ini tidak memberikan batas posisi A untuk pemeriksaan mesin atau post. |
| `nose_to_axis` | 10.6 (inci) | [Pemeriksaan ayunan indeks](@/guide/multi-axis/checks.md). Ini adalah jarak menurut katalog dari hidung spindel ke garis sumbu A saat Z berada di posisi teratas. |
| A `max_normal_speed` | 360 (derajat per menit) | Post membatasi setiap putaran A pada laju ini. File mesin tanpa laju A akan ditolak. |

Laju A sebesar 360 derajat per menit adalah laju yang dijalankan simulator PathPilot pada gerakan uji. Angka ini bukan dari Tormach. Jarak gerak A tidak dinyatakan, baik di file yang disertakan maupun di proyek contoh ini. Hal ini tidak memverifikasi pengaturan PathPilot atau kabel dan fixture pada mesin. Jika mesin Anda memiliki nilai lain, edit salinan file mesin: lihat [Jenis mesin](@/guide/check-and-post/machines.md).

## Model, benda kerja dan titik nol benda kerja

1. **Impor model.** Pilih **File** > **Import model…** dan pilih `examples/models/first-continuous-4axis-part.obj`. File OBJ tidak memiliki satuan dan CamCraft membaca angkanya sebagai milimeter. Sumbu model adalah sumbu X. Ujung bebasnya berada di X 0 dan sumbunya melalui Y 0, Z 0.
2. **Atur benda kerja.** Buka menu grup **Setup** (klik namanya di bawah tombol-tombol) dan pilih {{ <icon name="tree-stock" /> }} **Stock**. Pilih **Box** dan **Fixed size**. Ketik **Length (X)** 2, **Width (Y)** 0.75, dan **Height (Z)** 0.75, lalu, di bawah **Position and rotation**, **X center** -1, **Y center** 0, dan **Z bottom** -0.375. Setiap nilai diterapkan ketika Anda meninggalkan kolomnya. Kotak ini adalah bagian batang sepanjang 2 in yang menonjol dari rahang. Benda kerja Cylinder selalu berdiri sepanjang Z, sehingga tidak dapat berupa batang sepanjang X.
3. **Periksa titik nol kerja.** Klik {{ <icon name="tree-wcs" /> }} **Origin**. Biarkan **X origin**, **Y origin**, dan **Z origin** pada 0.

Anda tidak memberi tahu CamCraft di mana sumbu putar berada. Operasi putar mencocokkan sumbu revolusi dari model, dan sumbu itu harus berada pada garis sumbu A mesin. Post kemudian memutar setiap titik mengelilingi titik nol kerja. Jadi, G54 Y0 dan Z0 harus berada pada garis yang menjadi pusat putaran meja. Di mesin:

- Tetapkan G54 X0 pada muka ujung bebas batang.
- Cari garis sumbu A di Y: ukur kedua sisi batang bulat di dalam cekam dengan dial indicator, lalu ambil titik tengahnya. Tetapkan G54 Y0 di sana.
- Cari garis sumbu A di Z: sentuh puncak batang lalu kurangi dengan radiusnya, 0.375 in. Tetapkan G54 Z0 di sana. Z0 adalah pusat batang, bukan puncaknya.
- Periksa: putar A sebesar 180 derajat dan ukur batang lagi dengan dial indicator. Jika kedua pembacaan berbeda, batang tidak berputar sepusat di dalam cekam, dan setengah dari selisihnya adalah kesalahan garis sumbu Anda.
- Tetapkan A ke 0 di posisi yang Anda inginkan. Pekerjaan ini tidak memiliki fitur yang memerlukan sudut tertentu, tetapi gerakan A pertama pada program bersifat absolut.

## Pahat

Gunakan end mill ball-nose 1/8 in. Ujungnya yang membulat mengikuti titik-titik kontak radial pada lintasan. Rotary Parallel juga dapat membuat rencana dengan end mill datar atau pahat bull nose, tetapi program semacam itu belum dapat di-post: sisa benda kerja yang ditinggalkannya tidak diukur. Untuk komponen yang ingin Anda potong, gunakan pahat ball-nose.

Klik {{ <icon name="tools" /> }} **Tools**, lalu **New...** dan **New tool…**. Atur **Type** ke **Ball nose** dan ketik nilai-nilai berikut:

| Isian | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Kecepatan pemakanan (in/min) | 8 |

Pilih **Add tool**. Kecepatan spindel dan nilai asutan dalam proyek ini adalah angka milik contoh. Angka tersebut bukan rekomendasi untuk mesin, pahat, atau bahan Anda.

Bagian mata potong (flute) lebih panjang daripada radius batang, 0.375 in, karena pahat turun di muka ujung bebas sampai ke garis sumbu A. Lihat [Periksa hasilnya](#check-it).

## Operasi

Tambahkan {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** dari grup **Multi-axis** pada ribbon. Atur **Tool** operasi ini ke `BN 1/8`, yaitu end mill ball-nose, dan **Source** ke model, `first-continuous-4axis-part`. Klik **Rename**, ketik `Journal`, dan pilih **Apply name**. Kemudian atur nilai-nilai berikut:

| Tab | Pengaturan | Nilai |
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
| **Feeds** | **Climb milling** | aktif |

Klik {{ <icon name="act-generate" /> }} **Generate**.

Poin-poin berikut menjelaskan angka-angka tersebut:

- **Jarak aman adalah sebuah radius.** Rotary Parallel membaca **Clearance Z** sebagai jarak dari sumbu batang. 0.875 in berarti 1/2 in di luar kulit batang. Pahat keluar sampai radius ini sebelum A berputar di antara dua lintasan.
- **Atas dan bawah mencakup seluruh batang.** **Bottom Z** adalah titik terendah tempat pahat menyentuh batang dalam posisinya saat diam. Pada -0.375, lintasan berjalan mengelilingi seluruh batang. Bottom Z di atas sumbu membatasi pemotongan pada busur atas batang.
- **Toleransi dan step over dibuat kasar.** Keduanya menjaga program tetap pendek (2871 baris) untuk uji jalan pertama. Keduanya tidak menghasilkan permukaan yang baik.

Poin-poin berikut membedakan operasi kontinu lainnya:

- **Rotary Contour** memotong cincin-cincin mengelilingi batang yang berdiri pada sumbunya. Operasi ini menolak batang yang terletak sepanjang X dan mengarahkan ke Rotary Parallel.
- **Rotary Offset** melakukan pengkasaran dalam bentuk cincin mengelilingi batang. Setiap level yang memotong memerlukan dua putaran A. File mesin yang disertakan kini mengizinkan hitungan A yang kontinu, sehingga penolakan jarak gerak -360..360 yang dahulu tidak berlaku lagi. Panduan ini menggunakan Rotary Parallel untuk lintasan finishing. Tidak ada uji jalan Rotary Offset pada mesin yang dibuktikan di sini.
- Tidak ada operasi yang membungkus gambar kerja (teks atau pola alur) mengelilingi silinder. Lihat [4-sumbu kontinu](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Memeriksanya

Klik {{ <icon name="act-show-paths" /> }} **Paths** dan lihat lintasan pahat. Gambar di bawah menunjukkan setiap gerakan program yang di-post, dengan X di sepanjang batang dan sudut A ke arah atas halaman.

![Setiap gerakan program, dibentangkan: lintasan asutan yang berjalan di sepanjang batang pada satu sudut A, memutar A melintasi muka ujung bebas, dan berjalan kembali pada sudut lain, dengan gerak cepat di ujung sisi cekam.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Gerakan asutan membentuk lintasan di sepanjang batang. Satu lintasan berjalan di sepanjang batang pada satu sudut A. Di ujung bebas, lintasan melewati ujung model, memutar A melintasi muka ujung, dan berjalan kembali pada sudut lain. Di ujung sisi cekam, pahat berhenti di X-1.25, keluar sampai radius jarak aman, memutar A di sana dengan gerak cepat dalam langkah-langkah kecil, lalu masuk kembali.

**Muka ujung bebas.** Di ujung bebas, lintasan berjalan 1/16 in (radius pahat) melewati model, dan di sana pahat turun di muka ujung sampai ke garis sumbu A: program memiliki gerakan asutan di X0.0625 dengan Z di bawah 0. Gerakan ini berada di udara tanpa memotong bahan, karena benda kerja berakhir di X0.

<a id="the-chuck-side-end-face"></a>

### Muka ujung sisi cekam

Di ujung sisi cekam, benda kerja berlanjut 3/4 in melewati model, masuk ke dalam rahang. Satu lintasan yang turun di muka ujung tersebut akan membuat alur selebar 1/8 in dari kulit batang sampai ke pusatnya, dan komponen akan lepas dari batang. Rotary Parallel membaca benda kerja dan tidak memotong muka ujung tersebut. Program tidak memiliki gerakan asutan yang melewati X-1.25, dan di X-1.25 pahat tetap berada pada radius model. Operasi menyatakan hal ini dalam sebuah catatan, dalam milimeter:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Aturannya begini. Jika benda kerja berlanjut melewati suatu ujung model lebih dari satu diameter pahat, pusat bola pahat tidak melewati ujung model tersebut. Setengah dari bola melewatinya, dan di sana ia memotong tidak lebih dalam daripada permukaan model. Jika benda kerja berakhir bersama model, atau berlanjut satu diameter pahat atau kurang, muka ujung dipotong sampai garis pusat seperti di ujung bebas.

Operasi ini memiliki catatan kedua. Catatan itu menyatakan bahwa lintasan mengelilingi batang sepenuhnya, sehingga mesin harus memutar komponen satu putaran penuh pada A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft hanya mengetahui benda kerja yang Anda tetapkan. Buat benda kerja sepanjang bagian batang yang keluar dari rahang. Jika benda kerja berakhir di tempat model berakhir, CamCraft menganggap di sana hanya ada udara dan program akan memotong batang sampai putus.

Saat Anda menjalankan post, CamCraft juga melakukan pemeriksaan berikut:

- **Pemeriksaan mesin.** Jika file mesin menyatakan jarak gerak A, setiap sudut A harus berada dalam jarak gerak tersebut. File yang disertakan dan contoh ini tidak menyatakan jarak gerak A, sehingga pemeriksaan ini tidak memberikan batas posisi A.
- **Pemeriksaan radial.** Alat potong diperiksa terhadap model untuk mencari pemotongan yang terlalu dalam (gouge) saat operasi dibuat.

Tampilan benda kerja dapat memperlihatkan pelepasan bahan saat komponen berputar. Penilaian benda kerja tidak menilai program dengan sumbu putar. Gambar dari {{ <icon name="act-simulate" /> }} **Simulate** bukan pemeriksaan gouge. **Deviate** dan hasil post melaporkan bahwa benda kerja tidak dinilai. Hasil post diawali dengan:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Ini adalah pernyataan bahwa benda kerja tidak dinilai. Ini bukan berarti lulus. Program tetap di-post. Lihat [Pemeriksaan](@/guide/multi-axis/checks.md).

## Melakukan post program

Klik {{ <icon name="act-post" /> }} **Post** dan simpan `first-continuous-4axis-part.nc`. Program dimulai seperti program terindeks: Z bergerak ke ujung atas jarak geraknya, dan A bergerak ke sudut pertamanya pada baris tersendiri.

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

Setelah gerakan A pertama, Z adalah jarak dari garis pusat A. Lintasan pertama berada di Z0.3399, yaitu radius model. Gerakan yang tidak memutar A adalah gerakan `G94` biasa: F word-nya dalam inci per menit.

### Gerakan yang memutar A bersama X, Y, dan Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Post menulis `G93` pada gerakan asutan pertama yang memutar A bersama X, Y, atau Z. `G93` adalah asutan waktu terbalik (inverse time feed): F word bukan kecepatan. Nilainya adalah 1 dibagi waktu gerakan dalam menit, dan setiap baris `G93` memiliki F word sendiri.

- `F7.347` adalah 1/7.347 menit, sekitar 8.2 detik, untuk gerakan sepanjang 1.089 in. Itulah asutan 8 in/min dari operasi tersebut.
- Gerakan pendek memiliki F word yang besar. `F812.641` adalah gerakan selama 0.07 detik. F word yang besar dalam `G93` bukan berarti kecepatan tinggi.

Post menggunakan `G93` karena perilaku simulator PathPilot dengan mode yang lain. Dalam `G94`, `G1 X4 A180 F20` memerlukan 12 detik: kontrol menerapkan F hanya pada jarak X, Y, Z, dan A ikut bergerak dalam waktu yang sama (pembacaan Hub 2). Akibatnya, gerakan dengan jarak X, Y, Z kecil dan putaran A besar akan menjalankan A secepat yang dimungkinkan oleh jarak pendek tersebut. Dengan `G93`, post menyatakan waktu setiap gerakan. Simulator menerima `G93` dan menjalankan `G93 G1 X4 A180 F5` dalam 12 detik, yaitu 1/5 menit (pembacaan Hub 3).

### Batas laju A, dan gerakan yang hanya memutar A

Post memberi setiap gerakan waktu yang terlama di antara dua waktu berikut: waktu bagi pahat untuk menempuh lintasannya pada asutan operasi, dan waktu bagi A untuk berputar pada laju A dari file mesin. Batas panjang lintasan mencakup lintasan lengkung relatif terhadap komponen di antara word XYZ dan A yang dibulatkan. Pembulatan membuat gerakan lebih lambat, bukan lebih cepat.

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

- Gerakan-gerakan ini berada pada muka ujung bebas, tempat lintasannya pendek dan putaran A besar. Laju A menentukan waktunya: dari A186.086 ke A183.75 adalah 2.336 derajat, dan 2.336 x 154.109 adalah 360 derajat per menit.
- `G94` berada pada baris tersendiri sebelum gerakan yang bukan asutan `G93`.
- `G1 A182.334 F360` hanya memutar A. Gerakan ini tetap dalam `G94`, dan F word-nya dalam derajat per menit: di simulator, `G1 A180 F360` memerlukan 30 detik (pembacaan Hub 4).
- `G93` ada pada gerakan berikutnya yang memutar A bersama X, Y, atau Z.

### Hitungan A terus berlanjut

Cuplikan yang sama melewati 180 derajat: A182.334, A180, A178.582. Post tidak menulis A-177.666 untuk sudut sebelum 180. Di simulator, dari A350 gerakan `G1 A10 F360` memutar A mundur sejauh 340 derajat dan berhenti di 10 (pembacaan Hub 1): PathPilot membaca A sebagai angka derajat biasa. Nilainya tidak kembali ke nol pada 360 dan tidak mengambil jalan terpendek. Jadi setiap word A adalah sudut yang terdekat dengan sudut sebelumnya, dan hitungannya terus berlanjut melewati 180 dan melewati 360.

![Word A pada setiap baris program: nilainya tetap di antara -85.741 dan 265.687 derajat; skala grafik bukan batas mesin, dan baris dalam G93 ditandai di bagian bawah.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Dalam program ini A tetap di antara -85.741 dan 265.687 derajat. Program yang berputar melewati batas dalam file mesin khusus akan ditolak. File yang disertakan tidak memiliki batas A seperti itu. Post tidak menulis gerakan putar balik (unwind) di dalam sebuah operasi.

### Akhir operasi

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

`G94` kembali sebelum gerakan cepat terakhir, sehingga tidak ada operasi yang berakhir dalam `G93`. Program berakhir dengan Z di ujung atas jarak geraknya dan A pada sudut terakhirnya, 265.686. Operasi berikutnya dalam program yang lebih panjang mengangkat Z dan menyatakan A pertamanya sendiri di antara -180 dan 180.

<a id="what-the-post-refuses"></a>

## Yang ditolak oleh post

`tormach.cps` menolak kasus-kasus berikut dengan menyebutkan namanya dan tidak menulis file apa pun:

| Kasus | Pesan penolakan berisi |
|---|---|
| A berubah di dalam satu operasi, tetapi file mesin tidak menyatakan laju A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A berputar melewati jarak gerak A yang dinyatakan dalam file mesin khusus | `A counts on through 360 (PathPilot does not roll A over)` |
| Busur, siklus tetap (canned cycle), atau gerakan probe yang akan memutar A | `the post writes a turning A on straight G0 / G1 moves only` |
| Gerakan yang memutar A dari titik awal yang tidak diketahui oleh post | `its path and time cannot be judged` |
| Gerakan yang memutar A dan tidak dapat dipecah cukup halus agar tetap pada lintasannya | `still bows` |
| Kemiringan yang tidak dapat dibuat oleh sumbu A yang berputar pada X (condong B atau C) | `the A axis about X cannot reach it` |

Baris kedua dari bawah adalah tentang lintasan di antara dua titik. Mesin menggerakkan X, Y, dan Z dalam garis lurus sementara A berputar, sehingga pahat tidak bergerak lurus melintasi komponen. Post memecah setiap gerakan seperti itu menjadi gerakan yang lebih pendek sampai galatnya kurang dari 0.0002 in. Itulah sebabnya program memiliki banyak baris `G93` yang pendek.

Penolakan bukan berarti ada kesalahan dalam proyek Anda. Penolakan menyatakan bahwa post tidak dapat menulis program yang aman untuk kasus tersebut. Lihat [Membaca penolakan](@/guide/reference/refusals.md).

## Buktikan di simulator PathPilot

Jalankan program di simulator PathPilot sebelum di mesin. PathPilot HUB milik Tormach memiliki simulator 770MX.

1. Jalankan simulator 770MX. Di pengaturan PathPilot, aktifkan sumbu ke-4. Empat gerakan uji dijalankan dengan PathPilot v2.14.4 dan tipe sumbu ke-4 `4" 4th Axis`. Dokumen microARC 4 dari Tormach memberikan langkah-langkah untuk mesin.
2. Masukkan T1 di tabel pahat, beserta panjangnya.
3. Atur G54 sehingga program memiliki ruang: Z0 adalah garis pusat A, dan pahat bergerak dari Z0.875 turun sampai sedikit di bawah Z0.
4. Muat `first-continuous-4axis-part.nc` dan jalankan.

Periksa poin-poin berikut. Untuk melaporkan hasil, buka issue baru dengan versi CamCraft dan PathPilot, program yang digunakan, dan apa yang Anda amati:

- Program dimuat tanpa kesalahan pada baris `G93` atau `G94`, dan berjalan sampai `M30`.
- Pada baris 2686, posisi A adalah 180. Pada baris-baris sebelumnya, A adalah 183.75 dan 182.334. Pada baris-baris berikutnya, nilainya turun ke 178.582 dan 176.25. A tidak melewati 0.
- Posisi A tetap di antara -85.741 dan 265.687.
- Baris 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, memerlukan sekitar 8 detik.
- Setelah program selesai, kontrol berada dalam `G94`.

## Di mesin: blok tunggal, lalu uji potong udara (air cut)

Simulator tidak memperlihatkan cekam Anda, panjang pahat Anda, atau arah putaran meja Anda. Atur titik nol benda kerja dengan batang terpasang di cekam, seperti di atas. Kemudian keluarkan batang, dan lakukan langkah-langkah berikut secara berurutan.

1. **Periksa arah A.** Pasang batang atau penunjuk di cekam hanya untuk langkah ini. Dalam MDI, dengan pahat berada cukup jauh agar aman, jalankan `G0 A90` dari A0. Sisi yang menghadap Anda (depan) harus bergerak ke atas. Jika sisi belakang yang naik, berhenti: arahnya terbalik untuk post ini. Jangan jalankan program.
2. **Kosongkan cekam.** Program bergerak ke X-1.25, sedangkan rahang berada di X-2. Pastikan mur kolet tidak menyentuh bodi cekam dan rahang pada X tersebut dengan pahat berada pada radius batang.
3. **Ketahui posisi G30 Anda.** Penggantian pahat bergerak ke posisi G30 yang tersimpan, dan A dapat berputar di sana. Pertahankan G30 Z yang tersimpan di ujung atas jarak gerak sumbu.
4. **Jalankan bagian awal dalam mode single block.** Atur override kecepatan pemakanan dan gerakan cepat ke nilai rendah. Jalankan baris demi baris sampai baris `G93` pertama (baris 255). Perhatikan bahwa `G53 G0 Z0` mengangkat Z sebelum `G0 A44.604`, dan bahwa setiap gerakan cepat di antara dua lintasan berada pada Z0.875.
5. **Jalankan seluruh program di udara tanpa memotong.** Biarkan cekam kosong dan override tetap rendah, dengan satu tangan siap pada tombol feed hold (penghenti sementara gerak pemakanan). Perhatikan posisi A melewati 180 di sekitar baris 2686 tanpa lompatan.
6. **Potong hanya setelah uji jalan di udara berhasil baik.** Jika salah satu langkah di atas tidak berjalan seperti yang dijelaskan, berhenti: jangan pasang batang di cekam untuk program ini.

Jika setiap langkah berjalan seperti yang dijelaskan, mesin Anda membaca A kontinu, `G93` dan `G94` sebagaimana post menuliskannya. Harap catat versi PathPilot dan hasilnya dalam issue baru, beserta versi CamCraft dan program yang digunakan.

## Sebelum Anda memotong batang

Program menyisakan muka ujung di sisi cekam, sehingga tidak memotong batang sampai tembus. Belum ada program kontinu lengkap yang dipakai untuk memotong di mesin. Hal-hal berikut tetap menjadi tanggung jawab Anda:

- Benda kerja dalam proyek harus sama dengan batang yang ada di cekam: lebar 3/4 in, menonjol 2 in dari rahang, dengan ujung bebasnya di G54 X0. Jika batang lebih panjang atau lebih tebal, ubah benda kerja dan buat ulang.
- Lintasan ini mengambil 0.035 in dari radius batang dalam satu kali potong. Lintasan yang mulai di X-1.25 diawali dengan plunge ke kulit luar batang.
- Putaran dan kecepatan pemakanan adalah angka dari contoh ini. Angka tersebut bukan rekomendasi.
- Jalankan pemotongan pertama dengan override rendah dan satu tangan siap pada tombol feed hold (penghenti sementara gerak pemakanan).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
