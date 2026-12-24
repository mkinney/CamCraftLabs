+++
title = "Bahagian router pertama anda"
description = "Buat atur cara bagi bahagian daripada bahan kepingan pada Sienci AltMill 4x4 (grblHAL) dan sediakan output untuk router bengkel RichAuto DSP A11."
weight = 5
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Panduan ini menerangkan langkah demi langkah suatu kerja router CNC bagi bahan kepingan, daripada persediaan bahan kerja hingga fail `.nc` yang telah diperiksa, menggunakan profil mesin **Sienci AltMill 4x4** CamCraft dan pascapemproses **grblHAL** terbina dalam (`assets/posts/grblhal.cps`), berserta nota bengkel untuk router **RichAuto DSP A11** pegang tangan.

Projek iringan dalam repositori: `examples/first-router-part.camproj` (plat pendakap `140 × 100 × 12 mm` yang dipusatkan pada bahan kerja kepingan `200 × 160 × 12 mm`). Anda boleh membukanya dalam aplikasi dengan **Open**, atau menjalankannya tanpa antara muka melalui [panduan CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Panduan langkah demi langkah: daripada lukisan 2D kepada atur cara router

Bahagian-bahagian di bawah menerangkan bahagian daripada projek iringan secara terperinci. Langkah yang sama terpakai untuk mana-mana bahagian kepingan yang dipotong daripada lukisan 2D:

1. **Sediakan kepingan dan mesin.** Muatkan mesin router anda (contohnya **Tormach 24R** atau **Sienci AltMill 4x4**), tetapkan bahan kerja **Box** yang sepadan dengan ketebalan dan dimensi kepingan anda pada halaman **Stock**, dan import profil DXF 2D anda ke bahagian atas bahan kerja.
2. **Potong garis bentuk dengan jambatan penahan.** Tambahkan operasi **2D Contour** pada rantaian profil luar, pilih pengisar hujung rata (contohnya `EM-0400-2FL`), dan pada tab **Passes** tetapkan **Tab count**, **Tab width** dan **Tab height** supaya bahagian kekal dipegang pada kepingan semasa laluan paling bawah. Jambatan penahan diaktifkan apabila `Tab count` lebih besar daripada `0`; tiada suis berasingan. Klik **Generate** dan periksa laluan mata alat pemotong dalam port pandang.
3. **Pascaproses dan jalankan di udara.** Klik **Post** untuk menulis fail G-code bagi pengawal router anda. Sentiasa lakukan larian kering di udara di atas papan alas korban sebelum memotong bahan.

## Mesin, bahan kerja kepingan dan G54 di sudut

1. **Pilih profil router dan pascapemproses.** Buka pemilih mesin dan pilih **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, pengumpar `1200–24000 RPM`). Tetapkan pascapemproses kepada **grblHAL** (`grblhal.cps`). Lihat [Mesin](@/guide/check-and-post/machines.md) untuk cara CamCraft memodelkan router di bawah jenis mesin `mill`.
2. **Takrifkan bahan kerja kepingan (`Setup > Stock`).** Gunakan bahan kerja `Box` bersaiz `200 × 160 × 12 mm` di sekeliling model `140 × 100 × 12 mm`. Ini meninggalkan sempadan penahan `30 mm` pada keempat-empat sisi untuk pengapit perimeter, skru loyang, atau pita dua muka di atas papan alas korban MDF anda.
3. **Modelkan pengapit jika ia berada berhampiran pemotongan.** CamCraft belum mempunyai penjana khusus untuk papan alas korban, meja vakum atau pengapit bagi router — modelkan pengapit fizikal sebagai lekapan (lihat [Pemegangan benda kerja](@/guide/set-up/workholding.md)) atau kekalkan ketinggian tarik balik dengan selamat di atas kepala pengikat.
4. **Tetapkan ofset titik sifar bahan kerja di sudut (`G54`).** Dalam **Setup > Origin**, letakkan `G54` pada **sudut atas depan kiri** bahan kerja kepingan (`X = -100`, `Y = -80`, `Z = 12` dalam koordinat dokumen). Dalam G-code yang dipascaproses (`G54`), setiap koordinat X/Y kekal positif di dalam `0..200 mm × 0..160 mm`. Kedalaman pemotongan adalah negatif berbanding bahagian atas kepingan: kontur mencapai `-12 mm`, dan gerudi mencapai `-14.803 mm` untuk menembusi (`1 mm` melepasi diameter penuh ditambah `1.803 mm` untuk hujung kon gerudi `118°` di bawah bahan kerja `12 mm`). Ini sepadan dengan plat sentuh Z atau puck sifar di sudut yang diletakkan di atas kepingan. Lihat [Unit dan koordinat](@/guide/reference/units-and-coordinates.md) untuk maklumat lanjut tentang orientasi WCS.

## Pemilihan mata alat (pengisar hujung rata dan gerudi)

Buka **Setup > Tools** dan tambahkan dua pemotong daripada katalog:

- **Pengisar hujung rata (`EM-0600-4FL`):** diameter `6 mm`, jejari selekoh `0 mm`, panjang seruling `15 mm`, diameter batang `8 mm`, `9500 RPM`, kadar suapan `1800 mm/min`. Hujung rata memotong permukaan dasar poket dan profil luar dengan mata alat yang sama. Sentiasa bandingkan panjang seruling yang boleh digunakan dengan ketebalan kepingan sebelum memotong profil: di sini seruling `15 mm` melepasi kepingan `12 mm` dengan jarak lebih, manakala kepingan `18 mm` akan menolak batang `8 mm` yang lebih lebar ke dinding bahan kerja yang belum dipotong dan mencetuskan penolakan jangkauan.
- **Gerudi (`DR-0600`):** gerudi pintal `6 mm` (panjang seruling `18 mm`, `7500 RPM`, kadar suapan `620 mm/min`) untuk empat lubang pemasangan sudut `Ø6.2 mm`. Gerudi pintal membuat lubang tembus sebelum pemotongan pengisaran melonggarkan bahagian.

Pada kayu kering, MDF atau papan lapis, tetapkan **Coolant = Off** dalam setiap operasi supaya pascapemproses tidak menghidupkan bahan pendingin limpah (`M8`). Lihat [Mata alat](@/guide/set-up/tools.md) dan [Persediaan](@/guide/set-up/setups.md).

## Urutan pemotongan dan operasi

Susun operasi dari dalam ke luar supaya kepingan di sekeliling terus memegang bahagian dengan tegar sehingga pemotongan yang paling akhir (lihat [Urutan operasi](@/guide/check-and-post/order-of-operations.md) dan [Operasi 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (tab Drill > Drill).** Klik **Detect holes** pada `router-part` untuk memasukkan empat lubang tembus ke dalam operasi semasa kepingan masih utuh sepenuhnya. Biarkan **Cycle** pada `Auto` (`grblhal.cps` mengeluarkan kitaran menggerudi berperingkat `G73` dengan pemecahan serpihan apabila peck `4 mm` ditetapkan), **Clearance** pada `Top of stock + 15 mm`, **Retract** pada `Top of stock + 5 mm`, dan **Coolant = Off**. Lubang tembus yang dikesan termasuk penembusan `1 mm` melepasi diameter penuh (ditambah hujung kon gerudi `118°` sebanyak `1.803 mm`) di bawah bahan kerja `12 mm`: dasar gerudi yang dipascaproses ialah `-14.803 mm` dalam `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` untuk lubang pertama). Periksa kedalaman ini sebelum menjalankan gerudi.
2. **`2D Pocket1` (tab 2D > Pocket).** Pilih muka dasar ceruk tengah `50 × 30 × 4 mm` menggunakan `EM-0600-4FL`. Gunakan strategi `Waterline`, **Entry = Helix** (jejari heliks `1.2 mm`), jarak sisi antara laluan `3 mm`, kedalaman pemotongan (stepdown) bagi setiap laluan `2 mm`, kadar suapan terjun `400 mm/min`, dan **Coolant = Off**.
3. **`2D Contour1` (tab 2D > Contour — terakhir, dengan jambatan penahan).** Pilih rantaian tepi bawah luar `router-part` menggunakan pengisar hujung rata `EM-0600-4FL` yang sama supaya `Drill` -> `Pocket` -> `Contour` hanya melakukan satu penukaran mata alat secara manual (`T1 M6` -> `T2 M6`):
   - Kekalkan **Side = Outside** dan pampasan pemotong **In computer** (`G40`).
   - Tetapkan **Top** kepada `Top of stock (0 mm)`, **Bottom** kepada `Bottom of stock (0 mm)`, dan **Stepdown** kepada `4 mm` (tiga laluan kedalaman: `-4`, `-8`, `-12 mm`).
   - Pada tab **Passes**, tetapkan jambatan penahan: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Pada laluan kedalaman penuh yang terakhir, pemotong melangkaui empat jambatan `8 mm` pada perimeter supaya pendakap yang siap kekal terikat pada kepingan dan tidak tercabut lalu terkena mata alat.

## Simulasikan, periksa kelegaan dan pascaproses ke `.nc`

Klik **Simulate**, seret garis masa melalui `Drill1` -> `2D Pocket1` -> `2D Contour1`, dan periksa **Deviate**:

- Sahkan terdapat `0` pemotongan yang termasuk ke dalam bahagian, dan pastikan empat jambatan penahan perimeter kekal bersambung dengan sisa kepingan di luar.
- Filet kecil `3 mm` pada sudut dalam kekal tidak dipotong di dalam sudut poket tajam `90°` (bahan berlebihan yang ditinggalkan oleh pengisar hujung `6 mm` yang berkeratan rentas bulat, bukan pemotongan yang termasuk ke dalam bahagian).
- Periksa kelegaan bagi kedua-dua kontur (`-12 mm` Z dalam `G54`) dan penembusan gerudi (`-14.803 mm` Z: `1 mm` melepasi diameter penuh ditambah hujung kon gerudi sepanjang `1.803 mm` di bawah bahan kerja `12 mm`). Sahkan bahawa papan alas korban membenarkan penembusan ini dan semua skru serta pengikat lain kekal mempunyai kelegaan daripada laluan gerudi dan kontur sepanjang kedalaman pemotongan penuhnya.

Klik **Post** (dengan **grblHAL** dipilih) untuk menulis `first-router-part.nc`. Atur cara yang sah bermula dengan pengepala metrik `grblhal.cps`, mengangkat melalui `G53 G0 Z0` sebelum setiap `T<n> M6`, menjalankan `G54`, menggerudi berperingkat `G73` untuk `Drill1`, kemasukan heliks untuk `2D Pocket1`, laluan perimeter berjambatan penahan untuk `2D Contour1`, dan tamat dengan kemas menggunakan `G53 G0 Z0` / `M30` (dan tidak mengeluarkan baris `G43`, `G49`, atau `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Penolakan router yang biasa

Beberapa sekatan keselamatan melindungi kerja router sebelum fail `.nc` ditulis (lihat [Pascapemprosesan dan pengesahan](@/guide/check-and-post/posting.md) dan [Rujukan penolakan](@/guide/reference/refusals.md)):

- **Pampasan pemotong `G41` / `G42`:** `grblhal.cps` menolak pampasan Control atau Wear dan menamakannya dalam mesej (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Kekalkan **In computer** dipilih.
- **Mengetap tegar (`G84`):** `grblhal.cps` menolak kitaran mengetap `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Ketinggian kelegaan atau tarik balik tiada / `AfterOperation::Home`:** `grblhal.cps` menolak operasi yang tidak menyatakan satah kelegaan atau satah tarik balik, dan menolak tindakan `Home` selepas sesuatu operasi.
- **Had kelajuan pengumpar:** nilai RPM melebihi `24000` (atau nilai negatif/bukan finit, iaitu tidak terhingga atau bukan nombor) ditolak berdasarkan julat pengumpar `Sienci AltMill 4x4`.
- **Penyiasatan (probing) pada grblHAL:** operasi penyiasatan ditolak oleh `grblhal.cps`.
- **Jangkauan batang dan perlanggaran meja / lekapan:** potongan yang dalam, yang melebihi `flute_len` boleh guna apabila mata alat mempunyai batang yang lebih besar, atau laluan mata alat pemotong yang berlanggar dengan lekapan atau had Z, akan gagal pengesahan dan menghalang pascaan.

## Router bengkel dengan RichAuto DSP A11

CamCraft disertakan dengan pascapemproses khusus `richauto.cps` untuk **RichAuto DSP A11**. Ia menulis fail `.mmg` metrik. Profil mesin Laguna dan Grizzly belum disertakan lagi; konfigurasikan dan semak fail mesin untuk router anda. Atur cara grblHAL di atas bukan atur cara RichAuto.

Secara lalai, pascapemproses RichAuto menggunakan satu mata alat bagi setiap atur cara. Penukaran manual dalam satu atur cara memerlukan pilihan pascapemproses `ReadT`, pendant yang ditetapkan kepada Read T, dan fail mesin yang menyatakan penukaran mata alat secara manual. Ikuti amalan penyediaan pengawal berikut daripada manual operator OEM RichAuto DSP A11 yang tersedia kepada umum:

- **Pemformatan pemacu USB (`FAT16` / `FAT32`) dan nama fail `8.3`:** Formatkan pemacu kilat USB sebagai **`FAT32`** (atau `FAT16`; pemacu `2–8 GB` lazimnya paling boleh dipercayai — elakkan exFAT atau NTFS) dan namakan setiap fail menggunakan nama fail ASCII huruf besar **`8.3`** yang ketat tanpa ruang (contohnya, `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Salin atur cara yang lebih besar daripada beberapa ratus kilobait dari `U-Disk` ke dalam memori dalaman DSP (`512 MB`) sebelum menekan mula supaya pemutusan sambungan USB tidak boleh menghentikan gerakan di tengah potongan.
- **Sahkan `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Tetapkan **`AbsCntr = Off`** supaya pusat lengkok tokokan (`I`/`J`, sepadan dengan `G91.1`) digunakan, dan bukannya mentafsir `I`/`J` sebagai koordinat pusat mutlak, yang merosakkan lengkok kecil menjadi bulatan yang menyapu luas.
  - Semak `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` dan `Ign G40` berbanding pendawaian router anda sebelum memotong bahan kerja.
- **Tentukur puck sentuh Z anda (`C.A.D Thickness`):** Ukur tinggi puck sentuh aluminium atau loyang dalam milimeter menggunakan angkup dan simpan angka yang tepat itu dalam **`MENU -> Machine Setup -> C.A.D Thickness`**. Gerakkan (jog) X dan Y ke sudut hadapan kiri kepingan anda (`G54` `(0, 0)`) dan tekan **`XY→0`** untuk menetapkan titik asal kerja X/Y. **`ORIGIN/OK`** kembali ke titik asal kerja sedia ada; ia tidak menetapkan titik asal. Lihat [manual OEM RichAuto A11, bahagian 2.3 dan 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Letakkan puck secara rata pada permukaan kepingan di bawah mata alat (pasang klip bumi jika perlu), dan tekan **`ON/OFF + MENU`** untuk menyifarkan Z secara automatik (atau gunakan sentuhan dengan tolok kertas dan sifarkan Z secara manual).
- **Gunakan satu fail `.mmg` bagi setiap mata alat dengan tetapan pascapemproses lalai.** Nyahaktifkan (suppress) operasi mata alat yang satu lagi dalam CamCraft, pilih pascapemproses RichAuto DSP A11 dan pascaproses satu fail **satu mata alat** bagi setiap pemotong: `DRILL1.MMG` untuk `DR-0600`, kemudian `MILL1.MMG` untuk `EM-0600-4FL`. Semak atur cara dan tetapan pendant bagi titik asal kerja dan ketinggian kelegaan yang dikehendaki sebelum membuat **potongan udara** di atas benda kerja. Syarat untuk penukaran manual dalam satu atur cara dinyatakan di atas.

## Senarai semak tangkapan skrin

Tangkapan UI tanpa paparan (headless) tersedia. Imej panduan berikut masih perlu ditangkap dan disemak:

- Kotak bahan kerja (`200 × 160 × 12 mm`), model pendakap, dan titik asal `G54` di hadapan kiri
- Tanjakan heliks `2D Pocket1` dan laluan waterline sepusat di dalam ceruk tengah
- Laluan alat perimeter `2D Contour1` yang menunjukkan empat tab penahan `8 mm` pada laluan pemotongan terakhir
- Pandangan penyingkiran bahan `Simulate` + `Deviate` bagi pendakap bertab yang telah siap

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
