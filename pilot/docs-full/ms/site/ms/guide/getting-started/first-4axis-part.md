+++
title = "Bahagian 4 paksi pertama anda"
description = "Lakukan pemotongan empat permukaan rata dan satu lurah melintang pada bar bulat dengan Tormach 770MX dan microARC 4, satu muka terindeks pada satu masa (3+1)."
weight = 6
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Panduan ini menghasilkan satu bahagian kecil dari mula hingga siap pada **Tormach 770MX** dengan meja putar **microARC 4**: sebatang bar bulat dengan satu permukaan rata pada setiap satu daripada empat muka dan satu lurah melintang pada salah satu daripadanya. Kerja ini *terindeks*, juga dipanggil 3+1: paksi A memutarkan bar ke suatu sudut lalu berhenti, kemudian pemotongan 3 paksi biasa dijalankan. Paksi A tidak sekali-kali berputar semasa pemotongan.

Anda memerlukan fail mesin `tormach-770mx-microarc4.mch` dan pascapemproses `tormach.cps`. Kedua-duanya disertakan bersama CamCraft, sebagai mesin `Tormach 770MX + microARC 4` dan pascapemproses `Tormach PathPilot`.

Fail iringan dalam repositori:

- `examples/first-4axis-part.camproj`: projek yang telah siap.
- `examples/models/first-4axis-part.obj`: model bahagian yang telah siap.
- `examples/first-4axis-part.nc`: atur cara yang dihasilkan oleh pascapemproses daripada projek itu. Setiap petikan G-code pada halaman ini disalin daripada fail ini.

Buka projek itu dalam aplikasi dengan **Open**, atau pascaproseskannya daripada [baris perintah](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Kerja 4 paksi berterusan, iaitu A berputar semasa pemotongan, ialah kerja yang berbeza dan tidak diterangkan langkah demi langkah di sini. `tormach.cps` boleh memascaproseskannya. Empat ujian gerakan yang ditulis dengan tangan dalam simulator PathPilot mengesahkan kelakuan pengawal. Atur cara berterusan yang telah dipascaproses masih memerlukan larian simulator dan semakan pada perkakasan. Lihat [Atur cara 4 paksi berterusan pertama anda](@/guide/getting-started/first-continuous-4axis-part.md), [4 paksi berterusan](@/guide/multi-axis/continuous-4-axis.md) dan [Perkara yang ditolak oleh pascapemproses](#what-the-post-refuses) di bawah.

Panduan langkah demi langkah ini meletakkan cuk di sebelah kiri meja. Untuk meja putar di sebelah kanan, lihat [Meja putar di sebelah kanan meja](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Bahagian dan cara ia dipegang

Bahan kerja ialah bar bulat aluminium 6061 bersaiz 3/4 in, dengan panjang minimum 2.5 in. Pegang bar itu dalam cuk microARC 4 dengan 1.5 in terkeluar dari rahang. Setiap pemotongan adalah cetek, jadi larian pertama mempunyai risiko yang kecil.

| Operasi | Indeks | Alat | Pemotongan |
|---|---|---|---|
| Flat A-90 | `G0 A-90` | T1, pengisar hujung rata 1/4 in | Permukaan rata 0.020 in di bawah permukaan luar bar |
| Flat A0 | `G0 A0` | T1 | Permukaan rata 0.015 in di bawah permukaan luar pada muka atas |
| Flat A90 | `G0 A90` | T1 | Permukaan rata 0.018 in di bawah permukaan luar, bertentangan dengan A-90 |
| Flat A180 | `G0 A180` | T1 | Permukaan rata 0.021 in di bawah permukaan luar, bertentangan dengan A0 |
| Cross slot A0 | `G0 A0` | T2, pengisar hujung rata 1/8 in | Lurah selebar 1/8 in merentasi permukaan rata atas, 1/2 in dari hujung bebas, 0.030 in di bawah permukaan luar bar |

Lurah melintang menandakan muka yang menghadap ke atas pada A0.

Setiap permukaan rata mempunyai hujung bulat kerana mata alat 1/4 in menghasilkannya dalam satu laluan di sepanjang bar. Pada garis tengah permukaan rata, setiap hujung memanjang 0.125 in melepasi julat pergerakan pusat mata alat. Model `first-4axis-part.obj` merangkumi hujung bulat ini.

CamCraft tidak membuat satu persediaan untuk setiap sudut. Satu persediaan memuatkan kesemua lima operasi, dan setiap operasi membawa indeksnya sendiri. Lihat [Kerja terindeks](@/guide/multi-axis/indexed.md) untuk peraturan yang mendasari halaman ini.

## Mesin, pascapemproses dan unit

1. **Pasang mesin.** Dalam panel pelayar aplikasi CamCraft, klik baris **Machine**. Dalam senarai **Library**, pilih `Tormach 770MX + microARC 4`. Mesin dipasang serta-merta. Fail mesin menyatakan paksi putar bernama A mengelilingi X tanpa had jarak gerakan (PathPilot menganggap A sebagai berterusan, tanpa had lembut). Fail itu juga menyatakan `nose_to_axis` 10.6 (inci, dari hidung pengumpar ke garis tengah A apabila Z berada di kedudukan paling atas). [Semakan ayunan indeks](@/guide/multi-axis/checks.md) menggunakan nombor itu.
2. **Pilih pascapemproses.** Dalam panel pelayar aplikasi CamCraft, klik baris **Post** dan pilih `Tormach PathPilot` dalam senarai.
3. **Tetapkan unit.** Pada halaman yang sama, dalam baris **Program units**, pilih **Inches**. Unit dokumen juga ialah unit atur cara yang dipascaproses, jadi atur cara ini bermula dengan `G20`.

## Model, bahan kerja dan ofset titik sifar bahan kerja

1. **Import model.** Pilih **File** > **Import model…** dan pilih `examples/models/first-4axis-part.obj`. Fail OBJ tidak mempunyai unit dan CamCraft membaca nombornya sebagai milimeter. Halaman Stock menunjukkan saiz model: 1.5 x 0.75 x 0.75 in. Paksi bar ialah paksi X. Hujung bebas berada pada X 0 dan paksi itu melalui Y 0, Z 0.
2. **Padankan bahan kerja.** Buka menu kumpulan **Setup** (klik namanya di bawah butang) dan pilih {{ <icon name="tree-stock" /> }} **Stock**. Pilih **Box** dan **Around the model**, dan tetapkan **Add sides**, **Add top** dan **Add bottom** kepada 0. Setiap nilai digunakan apabila anda meninggalkan medannya. Bahan kerja kini ialah kotak yang memuatkan bar bulat itu: **Length (X)** 1.5, **Width (Y)** 0.75 dan **Height (Z)** 0.75, dengan (di bawah **Position and rotation**) **X center** -0.75, **Y center** 0 dan **Z bottom** -0.375. Bahan kerja Cylinder sentiasa berdiri di sepanjang Z, jadi ia tidak boleh menjadi bar di sepanjang X. Kotak itu menyentuh bar pada empat muka yang dikenakan pemotongan oleh kerja ini.
3. **Semak ofset titik sifar bahan kerja.** Klik {{ <icon name="tree-wcs" /> }} **Origin**. Kekalkan **X origin**, **Y origin** dan **Z origin** pada 0. Ofset titik sifar bahan kerja G54 kemudiannya berada di hujung bebas bar, pada garis tengah A.

Ofset titik sifar bahan kerja mesti berada pada garis tengah A. `tormach.cps` menulis setiap pemotongan terindeks dalam kerangka bahagian yang telah diputarkan, dan itu betul hanya apabila G54 Y0 dan Z0 berada pada garisan yang menjadi paksi putaran bahagian itu. Pada mesin:

- Tetapkan G54 X0 pada muka hujung bebas bar.
- Tetapkan G54 Y0 pada garis tengah: sukat kedua-dua sisi bar dengan penunjuk dail dan ambil titik tengahnya.
- Tetapkan G54 Z0 pada garis tengah: sentuh bahagian atas bar dan tolak jejari, 0.375 in. Z0 ialah pusat bar, bukan bahagian atasnya.
- Tandakan satu garisan di bahagian atas bar pada A0. Pemotongan lurah melintang mesti memotong garisan itu.

## Alat

Klik {{ <icon name="tools" /> }} **Tools**, kemudian **New...** dan **New tool…**. Editor bermula dengan pengisar hujung. Buat dua mata alat:

| Medan | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Kadar suapan (in/min) | 15 | 8 |

T1 ialah pengisar hujung rata 1/4 in. Hujung ratanya menghasilkan setiap permukaan rata yang cetek dalam satu laluan. T2 ialah pengisar hujung rata 1/8 in. Diameternya sepadan dengan lebar lurah melintang. Kekalkan nama yang disimpan `EM 1/4` dan `EM 1/8` dalam jadual di atas.

Pilih **Add tool** untuk setiap satu. Mata alat dipascaproses sebagai T1 dan T2, mengikut urutan senarai. Jika jadual mata alat mesin anda menggunakan nombor lain, tetapkan **Tool number** pada setiap mata alat (0 mengambil nombor seterusnya yang belum digunakan). Lihat [Mata alat dan pustaka mata alat](@/guide/set-up/tools.md).

## Lima operasi

Setiap operasi ialah {{ <icon name="op-slot" /> }} **Slot** daripada kumpulan **2D** pada reben: satu laluan lurus antara dua titik yang ditaip. Untuk setiap baris dalam jadual di bawah:

1. Tambah **Slot**. Tetapkan **Tool** miliknya, dan kekalkan **Source** pada Stock.
2. Klik **Rename**, taip nama itu dan pilih **Apply name**.
3. Pada tab **Geometry**, taip kedua-dua hujung dalam ruangan **Manual** (**A X**, **A Y**, **B X**, **B Y**) dan **Slot width**.
4. Pada tab **Heights**, tetapkan tiga ketinggian dan **Stepdown**. Untuk setiap ketinggian, tetapkan **From** kepada **Top of stock** dan taip **Offset**.
5. Pada tab **Heights**, tandakan **Tilted plane (3+2)** untuk muka terindeks dan taip **Tool axis A** dan **Tool axis B**. Kekalkan **Plane origin X**, **Plane origin Y** dan **Plane origin Z** pada 0: titik asalan satah kemudiannya berada pada garis tengah A. Permukaan rata pada A0 dan lurah melintang tidak memerlukan kecondongan.
6. Pada tab **Feeds**, taip **Feed** dan **Plunge feed**.
7. Klik {{ <icon name="act-generate" /> }} **Generate**.

Indeks bagi setiap operasi:

| Operasi | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Flat A-90 | EM 1/4 | hidup | -90 | 0 |
| Flat A0 | EM 1/4 | mati | | |
| Flat A90 | EM 1/4 | hidup | 90 | 0 |
| Flat A180 | EM 1/4 | hidup | 0 | 180 |
| Cross slot A0 | EM 1/8 | mati | | |

Pemotongan bagi setiap operasi (inci):

| Operasi | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Flat A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Flat A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Flat A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Flat A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Cross slot A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Kekalkan tetapan lain pada nilai lalainya. Operasi baharu mempunyai **Coolant** pada Flood, jadi atur cara menulis `M8`.

Tiga fakta menerangkan nombor-nombor ini:

- **Bahagian atas bahan kerja adalah sama pada setiap muka.** Operasi condong mengukur ketinggiannya sepanjang paksi mata alat dari titik asal satah. Titik asal satah berada pada garis tengah A dan kotak bahan kerja berpusat padanya, jadi bahagian atas bahan kerja berada 0.375 in dari garis tengah pada kesemua empat muka. Setiap rataan menggunakan ofset bawah yang berbeza.
- **Hujung alur ditaip dalam satah condong.** Bagi A-90, A90 dan A 0 B 180, X satah itu ialah X mesin, di sepanjang bar. Gunakan julat X untuk muka tersebut dengan Y ditetapkan kepada sifar pada kedua-dua hujung.
- **Muka yang bertentangan dengan bahagian atas ialah A 0, B 180.** Halaman itu menerima **Tool axis A** dari -90 hingga 90 sahaja; sudut di luar `-90..90` ditolak dengan mesej yang menamakannya dan merujuk kepada A 0, B 180. Taip A 0 dan B 180 untuk muka itu. Semakan mesin dan pascapemproses membaca kedudukan ini sebagai A180.

Operasi condong menerima geometri yang ditaip atau keseluruhan model. Ia menolak muka atau tepi yang dipilih: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (satah condong belum boleh mengindeks pilihan yang dipetik; pilih keseluruhan model). Itulah sebabnya bahagian ini menggunakan alur yang ditaip.

<a id="check-it"></a>

## Semak hasilnya

Klik {{ <icon name="act-show-paths" /> }} **Paths** dan lihat setiap laluan mata alat: satu laluan di sepanjang setiap satu daripada empat muka, dan satu laluan merentasi bahagian atas.

Apabila anda menjalankan pascapemproses, CamCraft melakukan semakan berikut pada atur cara berindeks:

- **Semakan mesin.** Setiap sudut A mesti berada dalam jarak gerakan paksi yang dinyatakan oleh fail mesin.
- **Ayunan indeks.** Sebelum setiap pengindeksan, atur cara mengangkat Z ke kedudukan tertinggi jarak gerakannya. Semakan ini memastikan hujung mata alat melepasi jejari yang disapu oleh bahan kerja dan bahagian apabila A berputar, dengan jidar 5 mm. Ia menggunakan `nose_to_axis` daripada fail mesin. Ia tidak mengetahui cuk anda atau rahangnya. Ia juga perlu mengetahui kedudukan G54 dari garis tengah A. Klik baris **Machine** pada persediaan itu dan tandakan **This setup states its WCS origin from the rotary pivot**. X, Y dan Z bermula pada 0: G54 Y0 Z0 berada pada garis tengah A dalam kerja ini, jadi kekalkan nilai tersebut. Tanpanya, pascapemproses menolak atur cara (`rotary pivot not stated`).
- **Batang dan pemegang alat.** Batang dan pemegang alat bagi mata alat disemak terhadap bahan kerja dan bahagian di sepanjang gerakan condong.

Paparan bahan kerja boleh menunjukkan pembuangan bahan oleh mata alat yang condong. Keputusan bahan kerja tidak menilai atur cara condong. Gambar daripada {{ <icon name="act-simulate" /> }} **Simulate** bukan semakan pemotongan yang termasuk ke dalam bahagian. **Deviate** dan hasil pascapemproses melaporkan bahawa bahan kerja tidak dinilai. Hasil pascapemproses menyatakan:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Ini ialah kenyataan bahawa bahan kerja tidak dinilai. Ia bukan tanda lulus. Atur cara masih dijana oleh pascapemproses. Bukti untuk bahagian ini ialah simulator PathPilot dan pemotongan udara, di bawah. Lihat [Semakan](@/guide/multi-axis/checks.md).

## Jalankan pascapemproses untuk atur cara

Klik {{ <icon name="act-post" /> }} **Post** dan simpan `first-4axis-part.nc`. Baris status melaporkan lima operasi itu dan mengulangi amaran "did not judge" (tidak dinilai). Untuk mendapatkan komen pada setiap blok, tandakan **Explain G-code (add a comment to each block)** pada halaman Post terlebih dahulu.

Atur cara bermula dalam inci, bertukar kepada T1 dan melakukan pengindeksan pertama:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Bacalah mengikut urutan ini:

- **Pengindeksan.** `G53 G0 Z0` mengangkat Z ke kedudukan tertinggi jarak gerakannya. Kemudian `G0 A-90` memutarkan meja, bersendirian pada barisnya. Tiada perkataan A pada gerakan pemotongan.
- **Dua nota** sebelum pengindeksan pertama memberitahu operator di mana G54 mesti berada, dan bahawa atur cara tidak menulis sebarang kod pengapit paksi putar. microARC 4 tidak mempunyai pengapit paksi putar.
- **Pemotongan.** Selepas pengindeksan, Z ialah jarak dari garis tengah. Pada A-90, pusat mata alat bergerak dari X-0.9 ke X-0.4 pada Z0.355. Kulit bar pada Z0.375 ialah bahagian atas bahan kerja.
- Pengumpar kekal hidup. Empat rataan itu menggunakan T1 pada 6000 rpm. Di antara rataan tersebut, atur cara tidak menulis `M5`, tidak menulis `S6000 M3` yang baharu dan tidak menulis `M9`. Hanya pengindeksan mengangkat Z ke kedudukan tertinggi jarak gerakannya.

Setiap pengindeksan membawa mukanya kepada mata alat. Bandingkan titik hujung X dan ketinggian Z dalam dua baris `G1` bagi setiap rataan. Y kekal sifar kerana setiap laluan bergerak di sepanjang tengah mukanya. Kedudukan A 0, B 180 dijana oleh pascapemproses sebagai A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Alur melintang bertukar kepada T2. Pertukaran mata alat bermula dengan `G30`, dan `G30` tanpa perkataan paksi menggerakkan setiap paksi ke kedudukan G30 yang disimpan, termasuk A. Oleh itu, operasi tersebut menyatakan indeksnya sekali lagi selepas pertukaran mata alat:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Alur itu turun dalam langkah 0.010 in hingga Z0.345, dan atur cara berakhir dengan Z pada kedudukan tertinggi jarak gerakannya. Ia tidak menulis `G30` dan tiada gerakan A pada penghujungnya. Operasi terakhir berada pada A0, jadi meja kekal pada A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Buktikannya dalam simulator PathPilot

Simulasi bahan kerja CamCraft tidak menilai atur cara ini, jadi jalankannya dalam simulator PathPilot sebelum di mesin. PathPilot HUB daripada Tormach mempunyai simulator 770MX.

1. Mulakan simulator 770MX. Dalam tetapan PathPilot, pilih microARC 4 sebagai paksi ke-4. Dokumen microARC 4 daripada Tormach memberikan langkah-langkahnya.
2. Masukkan T1 dan T2 dalam jadual mata alat, dengan panjang bagi setiap satu.
3. Tetapkan G54 supaya atur cara mempunyai ruang: Z0 ialah pusat bar, dan pemotongan berada pada kira-kira Z0.36.
4. Muatkan `first-4axis-part.nc` dan jalankannya.

Semak perkara berikut:

- Atur cara dimuatkan tanpa ralat dan berjalan hingga `M30`.
- Terdapat lima baris indeks, mengikut urutan ini: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` ialah baris sebelum setiap pengindeksan, dan Z berada pada kedudukan tertinggi jarak gerakannya apabila A berputar.
- A berputar hanya pada barisnya sendiri. Kedudukan A tidak berubah semasa gerakan `G1`.
- Pada setiap sudut A, rataan itu mengikut julat X dan ketinggian Z bagi muka tersebut.

## Di mesin

Simulator tidak menunjukkan cuk anda, panjang mata alat anda atau arah putaran meja anda. Lakukan langkah-langkah ini mengikut urutan:

1. **Semak arah A.** Dalam MDI, dengan mata alat jauh daripada sebarang halangan, jalankan `G0 A90` dari A0. Sisi bar yang menghadap anda (depan) mesti naik ke atas. Jika bahagian belakang yang naik, berhenti: arah putaran adalah terbalik bagi pascapemproses ini. Jangan jalankan atur cara.
2. **Semak nat collet terhadap cuk.** Rataan A90 menjangkau paling jauh ke arah cuk. Pusat mata alatnya mencapai X-1 pada Z0.357. Semak kelegaan nat pada kedudukan itu dengan 1.5 in bar terkeluar daripada rahang.
3. **Semak ayunan di bahagian atas Z.** Gerakkan Z secara jog hingga ke kedudukan tertinggi jarak gerakannya (`G53 G0 Z0`) dan pastikan hujung mata alat dan nat tidak akan menyentuh bar, cuk dan rahang sepanjang satu pusingan penuh A. Semakan ayunan indeks hanya mengetahui bahan kerja dan bahagian.
4. **Ketahui kedudukan G30 anda.** Setiap pertukaran mata alat pergi ke kedudukan G30 yang disimpan, dan A boleh berputar di situ. Kekalkan Z bagi G30 yang disimpan pada kedudukan tertinggi jarak gerakannya, dan pastikan mata alat tidak akan menyentuh bahagian pada A yang disimpan.
5. **Lakukan pemotongan udara dahulu.** Alihkan Z bagi G54 ke atas sebanyak 1 in dan jalankan atur cara dengan override kadar suapan dan override pergerakan pantas yang kedua-duanya rendah, dalam mod blok tunggal. Perhatikan setiap baris `G0 A`.
6. **Pemotongan.** Kemudian kembalikan Z bagi G54 ke tempat asalnya dan lakukan pemotongan pada bahagian itu. Sentiasa letakkan tangan pada butang tahan hantaran (feed hold). Pada X-0.68 in, ukur 0.712 in merentasi rataan A-90 dan A90. Pada X-0.35 in, ukur 0.714 in merentasi rataan A0 dan A180.

<a id="what-the-post-refuses"></a>

## Apa yang ditolak oleh pascapemproses

`tormach.cps` mengindeks A di antara operasi. Ia juga menjana operasi yang memutarkan A semasa memotong (4 paksi berterusan, contohnya Rotary Parallel): bacaan A terus bertambah melepasi 360, dan gerakan yang memutarkan A berjalan dalam `G93`. Ia menolak kes berikut dengan mesej yang menamakan kes itu, dan tidak menulis sebarang fail:

| Kes | Mesej penolakan mengandungi |
|---|---|
| A berubah dalam satu operasi, tetapi fail mesin tidak menyatakan sebarang kadar A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A terus berputar dalam satu arah melepasi jarak gerakan A (bacaan A terus bertambah, PathPilot tidak mengembalikannya kepada sifar selepas satu pusingan penuh) | `A counts on through 360` |
| Kecondongan yang tidak boleh dihasilkan oleh paksi A mengelilingi X (senget B atau C) | `the A axis about X cannot reach it` |
| Sudut A di luar jarak gerakan paksi dalam fail mesin | `is beyond the A axis travel` |
| Lengkok dalam operasi berindeks | `arc on an indexed A` ... `the indexed frame posts lines only` |

Output 4 paksi berterusan untuk microARC 4 disokong. Empat ujian gerakan yang ditulis dengan tangan dalam simulator PathPilot mengesahkan kelakuan pengawal. Atur cara berterusan yang dijana oleh pascapemproses masih memerlukan larian simulator dan semakan perkakasan. Lakukan pemotongan udara bagi atur cara berterusan secara perlahan sebelum anda memotong dengannya.

Had lain bagi kerja berindeks pada masa ini:

- Gerudi tidak menerima kecondongan, jadi lubang pada muka sisi bukan kitaran menggerudi. Lihat [Kerja berindeks](@/guide/multi-axis/indexed.md).
- Simulasi bahan kerja tidak menilai atur cara condong (di atas).

## Imej untuk ditambah

Tangkapan UI tanpa paparan (headless) tersedia. Imej panduan berikut masih perlu ditangkap dan disemak:

- Bar, kotak bahan kerja dan ofset titik sifar bahan kerja pada garis tengah A.
- Tab Heights dengan **Tilted plane (3+2)** ditandakan untuk Flat A90.
- Lima laluan mata alat dengan **Paths** dihidupkan.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
