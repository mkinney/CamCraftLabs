+++
title = "Komponen 4 sumbu pertama Anda"
description = "Potong empat bidang rata dan satu alur melintang pada batang bulat dengan Tormach 770MX dan microARC 4, satu muka terindeks setiap kali (3+1)."
weight = 6
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Panduan ini membuat satu komponen kecil dari awal sampai selesai pada **Tormach 770MX** dengan meja putar **microARC 4**: sebuah batang bulat dengan satu bidang rata pada masing-masing dari empat muka dan satu alur melintang pada salah satunya. Pekerjaan ini *terindeks*, disebut juga 3+1: sumbu A memutar batang ke suatu sudut lalu berhenti, kemudian pemotongan 3 sumbu biasa dijalankan. Sumbu A tidak pernah berputar selama pemotongan.

Anda memerlukan file mesin `tormach-770mx-microarc4.mch` dan post `tormach.cps`. Keduanya disertakan bersama CamCraft, sebagai mesin `Tormach 770MX + microARC 4` dan post `Tormach PathPilot`.

File pendamping di repositori:

- `examples/first-4axis-part.camproj`: proyek yang sudah selesai.
- `examples/models/first-4axis-part.obj`: model komponen jadi.
- `examples/first-4axis-part.nc`: program yang dihasilkan oleh posting proyek. Setiap kutipan G-code di halaman ini disalin dari file ini.

Buka proyek di aplikasi dengan **Open**, atau lakukan posting dari [baris perintah](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Pekerjaan 4 sumbu kontinu, yaitu saat A berputar selama pemotongan, adalah pekerjaan yang berbeda dan tidak dibahas langkah demi langkah di sini. `tormach.cps` dapat melakukan posting untuknya. Empat uji gerak yang ditulis tangan di simulator PathPilot mengonfirmasi perilaku sistem kontrol. Program kontinu hasil posting masih memerlukan uji jalan di simulator dan pemeriksaan pada mesin yang sebenarnya. Lihat [Program 4 sumbu kontinu pertama Anda](@/guide/getting-started/first-continuous-4axis-part.md), [4 sumbu kontinu](@/guide/multi-axis/continuous-4-axis.md) dan [Apa yang ditolak post](#what-the-post-refuses) di bawah.

Panduan langkah demi langkah ini menempatkan cekam di sisi kiri meja. Untuk sumbu putar di sisi kanan, lihat [Sumbu putar di sisi kanan meja](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Komponen dan cara pencekamannya

Benda kerja berupa batang bulat aluminium 6061 berukuran 3/4 in, dengan panjang minimum 2.5 in. Cekam pada cekam microARC 4 dengan 1.5 in berada di luar rahang. Setiap pemotongan dangkal, sehingga uji jalan pertama berisiko kecil.

| Operasi | Indeks | Alat | Pemotongan |
|---|---|---|---|
| Flat A-90 | `G0 A-90` | T1, end mill rata 1/4 in | Bidang rata 0.020 in di bawah kulit luar batang |
| Flat A0 | `G0 A0` | T1 | Bidang rata 0.015 in di bawah kulit luar pada muka atas |
| Flat A90 | `G0 A90` | T1 | Bidang rata 0.018 in di bawah kulit luar, berseberangan dengan A-90 |
| Flat A180 | `G0 A180` | T1 | Bidang rata 0.021 in di bawah kulit luar, berseberangan dengan A0 |
| Cross slot A0 | `G0 A0` | T2, end mill rata 1/8 in | Alur selebar 1/8 in melintasi bidang rata atas, 1/2 in dari ujung bebas, 0.030 in di bawah kulit luar batang |

Alur melintang menandai muka yang menghadap ke atas pada A0.

Setiap bidang rata memiliki ujung bulat karena pahat 1/4 in membuatnya dalam satu lintasan di sepanjang batang. Pada garis tengah bidang rata, setiap ujung menjorok 0.125 in melewati rentang pusat pahat. Model `first-4axis-part.obj` menyertakan ujung-ujung bulat ini.

CamCraft tidak membuat satu setting benda kerja untuk setiap sudut. Satu setting benda kerja memuat kelima operasi, dan setiap operasi membawa indeksnya sendiri. Lihat [Pekerjaan terindeks](@/guide/multi-axis/indexed.md) untuk aturan yang mendasari halaman ini.

## Mesin, post dan satuan

1. **Pasang mesin.** Di browser, klik baris **Machine**. Dalam daftar **Library**, pilih `Tormach 770MX + microARC 4`. Mesin langsung terpasang. File mesin menyatakan sumbu putar bernama A yang berputar pada X tanpa batas jarak gerak (PathPilot memperlakukan A sebagai sumbu kontinu, tanpa soft limit). File itu juga menyatakan `nose_to_axis` 10.6 (inci, dari ujung spindel ke garis sumbu A saat Z di posisi teratas). [Pemeriksaan ayunan indeks](@/guide/multi-axis/checks.md) menggunakan angka tersebut.
2. **Pilih post.** Di browser, klik baris **Post** dan pilih `Tormach PathPilot` dalam daftar.
3. **Tetapkan satuan.** Pada halaman yang sama, pada baris **Program units**, pilih **Inches**. Satuan dokumen juga menjadi satuan program hasil posting, sehingga program ini diawali dengan `G20`.

## Model, benda kerja dan titik nol benda kerja

1. **Impor model.** Pilih **File** > **Import model…** dan pilih `examples/models/first-4axis-part.obj`. File OBJ tidak memiliki satuan dan CamCraft membaca angkanya sebagai milimeter. Halaman Stock menampilkan ukuran model: 1.5 x 0.75 x 0.75 in. Sumbu batang adalah sumbu X. Ujung bebas berada di X 0 dan sumbunya melalui Y 0, Z 0.
2. **Sesuaikan benda kerja.** Buka menu grup **Setup** (klik namanya di bawah tombol-tombol) dan pilih {{ <icon name="tree-stock" /> }} **Stock**. Pilih **Box** dan **Around the model**, lalu atur **Add sides**, **Add top**, dan **Add bottom** ke 0. Setiap nilai diterapkan ketika Anda meninggalkan kolomnya. Benda kerja sekarang berupa kotak yang memuat batang bulat tersebut: **Length (X)** 1.5, **Width (Y)** 0.75 dan **Height (Z)** 0.75, dengan (di bawah **Position and rotation**) **X center** -0.75, **Y center** 0 dan **Z bottom** -0.375. Benda kerja Cylinder selalu berdiri di sepanjang Z, sehingga tidak dapat menjadi batang di sepanjang X. Kotak menyentuh batang pada keempat muka yang dipotong dalam pekerjaan ini.
3. **Periksa titik nol benda kerja.** Klik {{ <icon name="tree-wcs" /> }} **Origin**. Biarkan **X origin**, **Y origin** dan **Z origin** bernilai 0. Titik nol benda kerja G54 kemudian berada di ujung bebas batang, pada garis sumbu A.

Titik nol benda kerja harus berada pada garis sumbu A. `tormach.cps` menulis setiap pemotongan terindeks dalam kerangka koordinat komponen yang sudah diputar, dan itu hanya benar jika G54 Y0 dan Z0 berada pada garis yang menjadi pusat putaran komponen. Pada mesin:

- Tetapkan G54 X0 pada muka ujung bebas batang.
- Tetapkan G54 Y0 pada garis tengah: ukur kedua sisi batang dengan indikator dan ambil titik tengahnya.
- Tetapkan G54 Z0 pada garis tengah: sentuh bagian atas batang dan kurangi dengan radiusnya, 0.375 in. Z0 adalah pusat batang, bukan bagian atasnya.
- Tandai sebuah garis di bagian atas batang pada A0. Alur melintang harus memotong garis tersebut.

## Alat

Klik {{ <icon name="tools" /> }} **Tools**, lalu **New...** dan **New tool…**. Editor dimulai dengan sebuah end mill. Buat dua pahat:

| Isian | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Kecepatan pemakanan (in/min) | 15 | 8 |

T1 adalah end mill rata 1/4 in. Ujungnya yang rata membuat setiap bidang rata yang dangkal dalam satu lintasan. T2 adalah end mill rata 1/8 in. Diameternya sama dengan lebar alur melintang. Pertahankan nama tersimpan `EM 1/4` dan `EM 1/8` pada tabel di atas.

Pilih **Add tool** untuk masing-masing. Pahat diposting sebagai T1 dan T2, sesuai urutan daftar. Jika tabel pahat mesin Anda menggunakan nomor lain, atur **Tool number** pada setiap pahat (0 mengambil nomor berikutnya yang belum dipakai). Lihat [Pahat dan pustaka pahat](@/guide/set-up/tools.md).

## Lima operasi

Setiap operasi adalah {{ <icon name="op-slot" /> }} **Slot** dari grup **2D** pada ribbon: satu lintasan lurus di antara dua titik yang diketik. Untuk setiap baris pada tabel-tabel di bawah:

1. Tambahkan sebuah **Slot**. Atur **Tool** miliknya, dan biarkan **Source** pada Stock.
2. Klik **Rename**, ketik namanya dan pilih **Apply name**.
3. Pada tab **Geometry**, ketik kedua titik ujung di bagian **Manual** (**A X**, **A Y**, **B X**, **B Y**) serta **Slot width**.
4. Pada tab **Heights**, atur ketiga ketinggian dan **Stepdown**. Untuk setiap ketinggian, atur **From** ke **Top of stock** dan ketik **Offset**.
5. Pada tab **Heights**, centang **Tilted plane (3+2)** untuk muka terindeks dan ketik **Tool axis A** serta **Tool axis B**. Biarkan **Plane origin X**, **Plane origin Y** dan **Plane origin Z** bernilai 0: titik nol bidang kemudian berada pada garis sumbu A. Bidang rata pada A0 dan alur melintang tidak memerlukan kemiringan.
6. Pada tab **Feeds**, ketik **Feed** dan **Plunge feed**.
7. Klik {{ <icon name="act-generate" /> }} **Generate**.

Indeks setiap operasi:

| Operasi | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Flat A-90 | EM 1/4 | aktif | -90 | 0 |
| Flat A0 | EM 1/4 | nonaktif | | |
| Flat A90 | EM 1/4 | aktif | 90 | 0 |
| Flat A180 | EM 1/4 | aktif | 0 | 180 |
| Cross slot A0 | EM 1/8 | nonaktif | | |

Pemotongan pada setiap operasi (inci):

| Operasi | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Flat A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Flat A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Flat A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Flat A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Cross slot A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Biarkan pengaturan lainnya pada nilai bawaan. Operasi baru memiliki **Coolant** pada Flood, sehingga program menulis `M8`.

Tiga fakta menjelaskan angka-angka ini:

- **Permukaan atas benda kerja sama pada setiap muka.** Operasi miring mengukur ketinggiannya sepanjang sumbu pahat dari titik nol bidang. Titik nol bidang berada pada garis sumbu A dan kotak benda kerja berpusat padanya, sehingga permukaan atas benda kerja berjarak 0.375 in dari garis sumbu pada keempat muka. Setiap permukaan rata menggunakan offset bawah yang berbeda.
- **Ujung-ujung alur diketik pada bidang miring.** Untuk A-90, A90, dan A 0 B 180, sumbu X bidang adalah sumbu X mesin, sepanjang batang. Gunakan rentang X untuk muka tersebut dengan Y diatur ke nol pada kedua ujung.
- **Muka yang berlawanan dengan muka atas adalah A 0, B 180.** Halaman ini hanya menerima **Tool axis A** dari -90 sampai 90; sudut di luar `-90..90` ditolak dengan pesan yang menyebut namanya dan mengarahkan ke A 0, B 180. Ketik A 0 dan B 180 untuk muka tersebut. Pemeriksaan mesin dan post membaca posisi ini sebagai A180.

Operasi miring menerima geometri yang diketik atau model utuh. Operasi ini menolak muka atau tepi yang dipilih: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (bidang miring belum dapat mengindeks pilihan yang diklik; pilih model utuh). Itulah sebabnya komponen ini menggunakan alur yang diketik.

<a id="check-it"></a>

## Memeriksanya

Klik {{ <icon name="act-show-paths" /> }} **Paths** dan lihat setiap lintasan pahat: satu lintasan sepanjang masing-masing dari keempat muka, dan satu lintasan melintang di bagian atas.

Saat Anda melakukan post, CamCraft menjalankan pemeriksaan berikut pada program berindeks:

- **Pemeriksaan mesin.** Setiap sudut A harus berada dalam jarak gerak sumbu yang dinyatakan file mesin.
- **Ayunan indeks.** Sebelum setiap indeks, program menaikkan Z ke puncak jarak gerak sumbu. Pemeriksaan ini memastikan bahwa ujung pahat berada di luar radius yang disapu benda kerja dan komponen saat A berputar, dengan margin 5 mm. Pemeriksaan ini menggunakan `nose_to_axis` dari file mesin. Pemeriksaan ini tidak mengetahui cekam Anda atau rahangnya. Pemeriksaan ini juga perlu mengetahui posisi G54 terhadap garis sumbu A. Klik baris **Machine** pada setting benda kerja dan centang **This setup states its WCS origin from the rotary pivot**. X, Y, dan Z dimulai dari 0: G54 Y0 Z0 berada pada garis sumbu A dalam pekerjaan ini, jadi pertahankan nilai tersebut. Tanpa itu, post ditolak (`rotary pivot not stated`).
- **Bagian silindris pahat dan pemegang pahat.** Bagian silindris dan pemegang pahat diperiksa terhadap benda kerja dan komponen sepanjang gerakan miring.

Tampilan benda kerja dapat memperlihatkan pembuangan bahan oleh pahat yang dimiringkan. Vonis benda kerja tidak menilai program miring. Gambar dari {{ <icon name="act-simulate" /> }} **Simulate** bukan pemeriksaan apakah pahat memotong komponen di tempat yang tidak seharusnya. **Deviate** dan hasil post melaporkan bahwa benda kerja tidak dinilai. Hasil post menyatakan:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Ini adalah pernyataan bahwa benda kerja tidak dinilai. Ini bukan tanda lulus. Program tetap di-post. Pembuktian untuk komponen ini adalah simulator PathPilot dan uji jalan tanpa memotong bahan, di bawah. Lihat [Pemeriksaan](@/guide/multi-axis/checks.md).

## Melakukan post program

Klik {{ <icon name="act-post" /> }} **Post** dan simpan `first-4axis-part.nc`. Baris status melaporkan kelima operasi dan mengulangi peringatan "did not judge" (tidak menilai). Untuk mendapatkan komentar pada setiap blok, centang dahulu **Explain G-code (add a comment to each block)** di halaman Post.

Program dimulai dalam inci, berganti ke T1, dan melakukan indeks pertama:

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

Bacalah dengan urutan ini:

- **Indeks.** `G53 G0 Z0` menaikkan Z ke puncak jarak gerak sumbu. Kemudian `G0 A-90` memutar meja, sendirian pada barisnya. Tidak ada word A pada gerakan pemotongan.
- **Dua catatan** sebelum indeks pertama memberi tahu operator di mana G54 harus berada, dan bahwa program tidak menulis kode klem. microARC 4 tidak memiliki klem.
- **Pemotongan.** Setelah indeks, Z adalah jarak dari garis sumbu. Pada A-90, pusat pahat bergerak dari X-0.9 ke X-0.4 pada Z0.355. Kulit batang pada Z0.375 adalah permukaan atas benda kerja.
- Spindel tetap menyala. Keempat permukaan rata menggunakan T1 pada 6000 rpm. Di antaranya, program tidak menulis `M5`, tidak menulis `S6000 M3` baru, dan tidak menulis `M9`. Hanya indeks yang menaikkan Z ke puncak jarak gerak sumbu.

Setiap indeks membawa mukanya ke pahat. Bandingkan titik-titik ujung X dan ketinggian Z pada dua baris `G1` dari setiap permukaan rata. Y tetap nol karena setiap lintasan berjalan sepanjang bagian tengah mukanya. Posisi A 0, B 180 di-post sebagai A180.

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

Alur melintang berganti ke T2. Pergantian pahat dimulai dengan `G30`, dan `G30` tanpa word sumbu menggerakkan setiap sumbu ke posisi G30 yang tersimpan, termasuk A. Karena itu, operasi menyatakan indeksnya lagi setelah pergantian pahat:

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

Alur turun dalam langkah 0.010 in sampai Z0.345, dan program berakhir dengan Z di puncak jarak gerak sumbu. Program tidak menulis `G30` dan tidak menulis gerakan A di akhir. Operasi terakhir berada di A0, sehingga meja tetap di A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Buktikan di simulator PathPilot

Simulasi benda kerja CamCraft tidak menilai program ini, jadi jalankan program di simulator PathPilot sebelum di mesin. PathPilot HUB dari Tormach memiliki simulator 770MX.

1. Jalankan simulator 770MX. Di pengaturan PathPilot, pilih microARC 4 sebagai sumbu ke-4. Dokumen microARC 4 dari Tormach memberikan langkah-langkahnya.
2. Masukkan T1 dan T2 di tabel pahat, masing-masing dengan panjangnya.
3. Atur G54 agar program memiliki ruang: Z0 adalah pusat batang, dan pemotongan berada di sekitar Z0.36.
4. Muat `first-4axis-part.nc` dan jalankan.

Periksa hal-hal berikut:

- Program dimuat tanpa kesalahan dan berjalan sampai `M30`.
- Ada lima baris indeks, dengan urutan ini: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` adalah baris sebelum setiap indeks, dan Z berada di puncak jarak gerak sumbu saat A berputar.
- A hanya berputar pada barisnya sendiri. Posisi A tidak berubah selama gerakan `G1`.
- Pada setiap sudut A, permukaan rata mengikuti rentang X dan ketinggian Z untuk muka tersebut.

## Di mesin

Simulator tidak menampilkan cekam Anda, panjang pahat Anda, atau arah putaran meja Anda. Lakukan langkah-langkah ini secara berurutan:

1. **Periksa arah A.** Di MDI, dengan pahat berada jauh dan aman, jalankan `G0 A90` dari A0. Sisi batang yang tadinya menghadap Anda (depan) harus naik ke atas. Jika sisi belakang yang naik, berhenti: arahnya terbalik untuk post ini. Jangan jalankan program.
2. **Periksa mur kolet terhadap cekam.** Permukaan rata A90 menjangkau paling jauh ke arah cekam. Pusat pahatnya mencapai X-1 pada Z0.357. Periksa jarak bebas mur pada posisi itu dengan 1.5 in batang menonjol keluar dari rahang.
3. **Periksa ayunan di puncak Z.** Gerakkan Z secara jog ke puncak (`G53 G0 Z0`) dan pastikan bahwa ujung pahat dan mur tidak mengenai batang, cekam, dan rahang selama satu putaran penuh A. Pemeriksaan ayunan indeks hanya mengetahui benda kerja dan komponen.
4. **Ketahui posisi G30 Anda.** Setiap pergantian pahat menuju posisi G30 yang tersimpan, dan A dapat berputar di sana. Pertahankan Z G30 yang tersimpan di puncak jarak gerak sumbu, dan pastikan bahwa pahat tidak mengenai komponen pada posisi A yang tersimpan.
5. **Jalankan tanpa memotong bahan terlebih dahulu.** Naikkan G54 Z sebesar 1 in dan jalankan program dengan override asutan dan override gerakan cepat yang rendah, dalam mode single block. Perhatikan setiap baris `G0 A`.
6. **Potong.** Kemudian kembalikan G54 Z dan potong komponen. Siagakan satu tangan pada tombol penahan asutan (feed hold). Pada X-0.68 in, ukur 0.712 in melintasi permukaan rata A-90 dan A90. Pada X-0.35 in, ukur 0.714 in melintasi permukaan rata A0 dan A180.

<a id="what-the-post-refuses"></a>

## Yang ditolak oleh post

`tormach.cps` mengindeks A di antara operasi. Post ini juga melakukan post untuk operasi yang memutar A sambil memotong (4 sumbu kontinu, misalnya Rotary Parallel): A terus menghitung melewati 360, dan gerakan yang memutar A berjalan dalam `G93`. Post ini menolak kasus-kasus berikut dengan pesan yang menyebut kasusnya dan tidak menulis file:

| Kasus | Pesan penolakan berisi |
|---|---|
| A berubah di dalam satu operasi, tetapi file mesin tidak menyatakan laju A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A terus berputar ke satu arah melewati jarak gerak A (hitungan A terus bertambah, PathPilot tidak mengembalikannya ke awal) | `A counts on through 360` |
| Kemiringan yang tidak dapat dibuat oleh sumbu A yang berputar pada X (condong B atau C) | `the A axis about X cannot reach it` |
| Sudut A di luar jarak gerak sumbu pada file mesin | `is beyond the A axis travel` |
| Busur dalam operasi berindeks | `arc on an indexed A` ... `the indexed frame posts lines only` |

Keluaran 4 sumbu kontinu untuk microARC 4 didukung. Empat uji gerak yang ditulis tangan di simulator PathPilot mengonfirmasi perilaku kontrol. Program kontinu hasil post masih memerlukan uji jalan di simulator dan pemeriksaan pada mesin yang sebenarnya. Jalankan program kontinu secara perlahan tanpa memotong bahan sebelum Anda memotong dengan program itu.

Batasan lain pada pengerjaan berindeks saat ini:

- Operasi mengebor (Drill) tidak menerima kemiringan, sehingga lubang pada muka samping bukan siklus mengebor. Lihat [Pengerjaan berindeks](@/guide/multi-axis/indexed.md).
- Simulasi benda kerja tidak menilai program miring (di atas).

## Gambar yang perlu ditambahkan

Pengambilan gambar UI secara headless tersedia. Gambar panduan berikut masih perlu diambil dan diperiksa:

- Batang, kotak benda kerja, dan titik nol benda kerja pada garis sumbu A.
- Tab Heights dengan **Tilted plane (3+2)** dicentang untuk Flat A90.
- Kelima lintasan pahat dengan **Paths** aktif.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
