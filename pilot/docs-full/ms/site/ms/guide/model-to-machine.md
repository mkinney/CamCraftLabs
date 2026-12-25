+++
title = "Daripada Model ke Mesin"
description = "Bagaimana sesuatu bahagian bergerak daripada model 3D ke mesin yang bergerak: CAD, CAM, pascapemproses, pengawal dan mesin, serta di mana letaknya fail mesin (.mch) dan pascapemproses (.cps)."
weight = 0
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini menjawab soalan yang mula-mula ditanyakan oleh pengguna baharu. Apakah itu pascapemproses? Bagaimanakah ia berbeza daripada fail mesin? Pascapemproses manakah yang sesuai dengan pengawal saya? Fail manakah yang saya bawa daripada program CAD saya? Di manakah kedudukan percetakan 3D? Setiap seksyen mempunyai pautan ke halaman yang mengandungi butirannya.

<a id="the-five-steps"></a>

## Lima langkah

Sesuatu bahagian melalui lima langkah. Setiap langkah menyerahkan satu perkara kepada langkah seterusnya.

| Langkah | Fungsinya | Contoh | Yang diserahkan |
|---|---|---|---|
| 1. **CAD** | Melukis bentuk. Ia tidak tahu apa-apa tentang mata alat atau mesin. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Menetapkan bahan kerja, kaedah memegang benda kerja, mata alat dan operasi. Menjana laluan mata alat pemotong, kemudian menyemaknya untuk pemotongan yang termasuk ke dalam bahagian (gouge) dan perlanggaran. | CamCraft | Data CL (di dalam projek), disimpan sebagai `.cc` |
| 3. **Post** | Menukar laluan mata alat pemotong yang neutral kepada dialek G-code bagi satu pengawal: perkataan, format nombor, pengepala, pertukaran mata alat, bahan pendingin. | Pascapemproses `.cps` yang disertakan bersama CamCraft | G-code (`.nc` dan sambungan fail lain) |
| 4. **Control** | Membaca G-code baris demi baris dan memacu motor. Setiap jenama menggunakan dialeknya sendiri dan menolak apa yang tidak dikenalinya. | PathPilot, Mach3 dan Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Atur cara yang sedang berjalan, dengan ofset daripada operator |
| 5. **Machine** | Paksi, pengumpar atau dawai, penukar mata alat, meja putar. Saiz dan hadnya menentukan apa yang boleh dilakukan. | Tormach, Sienci AltMill, Haas | Serpihan (atau percikan api) |

CamCraft meliputi langkah 2 dan 3. Program CAD meliputi langkah 1. Langkah 4 dan 5 pula urusan bengkel: pengawal datang bersama mesin.

Pascapemproses hanyalah penterjemah dan tidak lebih daripada itu. Jika laluan alat salah, pascapemproses akan menulis kod yang salah dengan setia. Sebab itulah CamCraft memeriksa atur cara sebelum menjalankan pascapemprosesan. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md) dan [Kelainan pascapemproses dan mesin](@/guide/fundamentals/post-and-machine.md).

## Pengaturcaraan perbualan: jalan pintas di mesin

**Pengaturcaraan perbualan** melangkau langkah 1 hingga 3. Pada pengawal, operator mengisi borang untuk kerja yang ringkas (ratakan muka blok, kisar poket segi empat tepat, gerudi bulatan lubang bolt, potong bebenang) dan pengawal menulis sendiri kod-G. Tiada model CAD, tiada CAM dan tiada pascapemproses.

- **Sesuai untuk:** kerja sekali sahaja yang cepat dan bentuk ringkas. Ia pantas dilakukan di mesin, dan komputer tidak diperlukan.
- **Sebaliknya, gunakan CAD dan CAM untuk:** bentuk 3D sebenar, banyak operasi, bahagian yang dihasilkan berulang kali, dan apa sahaja yang anda mahu simulasikan serta periksa sama ada mata alat akan termakan ke dalam bahagian sebelum anda membuat pemotongan.

Contoh pengawal perbualan ialah PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS dan bahagian perbualan pada pengawal dawai Sodick. Banyak bengkel menggunakan kedua-duanya: pengaturcaraan perbualan untuk kerja cepat, CAM untuk yang lain. CamCraft tidak menggantikan pengawal perbualan.

## Jenis mesin CNC

Lima langkah itu sama untuk setiap jenis mesin. Yang berbeza ialah cara mesin membuang bahan, dan dengan itu operasi, fail mesin dan pascapemproses yang anda perlukan. [Jenis mesin](@/guide/check-and-post/machines.md) menyenaraikan apa yang dibenarkan oleh setiap jenis.

| Jenis | Membuang bahan dengan | Contoh mesin | Dalam CamCraft |
|---|---|---|---|
| Mesin kisar (3 paksi) | pemotong yang berputar, bahagian tetap tidak bergerak | Tormach 770MX dan 1100MX, Haas VF-2, Makera Carvera, mesin kisar LinuxCNC | Ya |
| Mesin kisar dengan paksi ke-4 atau ke-5 | pemotong serta meja putar atau kepala condong | Tormach dengan microARC 4 | Ya: 3+1, 4 paksi dan 5 paksi (lihat [Berbilang paksi](@/guide/multi-axis/_index.md)) |
| Router | pengumpar laju di atas meja rata yang besar | Sienci AltMill, Tormach 24R | Ya |
| Mesin larik | mata alat yang tetap, bahagian berputar | Tormach 8L, 15L, 15LX | Ya: kerja larik (lihat [Melarik](@/guide/operations/operations-turning.md)) |
| Plasma | arka elektrik menembusi kepingan logam | Tormach 1300PL | Ya (lihat [Plasma](@/guide/operations/operations-plasma.md)) |
| Jet air | jet air dan bahan pelelas bertekanan tinggi | Fail mesin jet air yang anda tulis | Operasi Waterjet Profile dan pascapemproses `waterjet-iso.cps`. Tiada fail mesin jet air disertakan. Lihat [Jet air](@/guide/operations/operations-waterjet.md). |
| EDM dawai | percikan api daripada dawai halus, bahagian di dalam air | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Ya: Wire Contour. Pascapemproses dawai disenaraikan di bawah [Pascapemprosesan](@/guide/check-and-post/posting.md#post-processors). Lihat [EDM](@/guide/operations/operations-edm.md). |
| EDM benam | percikan api daripada elektrod berbentuk | Mana-mana mesin EDM benam dengan perkataan gaya ISO | Templat generik `sinker-edm.mch` dan pascapemproses `sinker-iso.cps`. Anda mengisi kod EDMnya. |

## Pencetakan 3D ialah laluan yang berbeza

Untuk **mencetak** bahagian dan bukannya membuat pemotongan, rantaian prosesnya ialah **CAD, kemudian STL (atau 3MF), kemudian penghiris, kemudian pencetak**. Penghiris memotong model kepada lapisan dan menulis kod-G pencetak. Ini **di luar skop CamCraft**. CamCraft menghasilkan laluan alat untuk pemotongan, bukan lapisan untuk pencetakan.

- **Penghiris sumber terbuka:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Penghiris komersial:** Simplify3D. Untuk pencetak resin: Lychee Slicer dan Chitubox.

Kebanyakan pengeluar pencetak akan mengesyorkan salah satu daripada ini. Gunakan yang mempunyai profil untuk pencetak anda.

<a id="design-files-native-and-neutral"></a>

## Fail reka bentuk: asli dan neutral

Setiap program CAD menyimpan fail **asli**nya sendiri. Fail itu menyimpan sejarah ciri yang penuh (lakaran, semperit dan filet yang masih boleh anda edit). Fail **neutral** seperti STEP hanya menyimpan bentuk akhir, jadi mana-mana program boleh membacanya.

| Fail | Daripada | Jenis | Boleh dibuka dalam CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Asli | Ya, secara terus |
| `.step`, `.stp` | Mana-mana program CAD (eksport) | Neutral, bentuk sahaja | Ya, secara terus |
| `.f3d` | Fusion | Asli | Tidak. CamCraft menolaknya dan menyebut nama fail itu dalam mesej. Eksport STEP, atau tukarkannya dengan Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Asli | Tidak. Eksport STEP, atau tukarkannya dengan Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Asli | Tidak. Eksport STEP, atau tukarkannya dengan Dutchman. |
| `.stl`, `.obj` | Pencetakan 3D, imbasan | Segi tiga sahaja | Ya, tetapi tiada lengkung atau muka yang sebenar. Lihat [Larian pertama](@/guide/getting-started/first-run.md). |
| `.dxf` | Lukisan 2D | Profil 2D | Ya, sebagai profil pada bahan kerja. Lihat [Letakkan profil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logo, papan tanda | Seni vektor 2D | Ya, sebagai profil pada bahan kerja, melalui arahan `import_svg` MCP dan skrip. Tetingkap desktop belum mempunyai item menu SVG. |

Terdapat dua cara daripada program CAD orang lain:

- **Eksport STEP.** Cara ini mengekalkan bentuk sahaja, dan ia berfungsi di mana-mana.
- **Tukar dengan Dutchman.** Cara ini mengekalkan sejarah yang boleh diedit dalam SolidCraft.

**Dutchman** ialah penukar berasingan daripada fail CAD asli kepada reka bentuk SolidCraft. Ia membaca fail asli daripada beberapa program CAD dan menulis reka bentuk SolidCraft (`.sc`). Ia mengekalkan ciri yang boleh diedit jika ciri itu dapat dipadankan, dan mengekalkan bentuk akhir jika tidak dapat. Kemudian SolidCraft mengedit reka bentuk itu dan CamCraft memesinnya. Dutchman masih di peringkat awal pembangunan: periksa hasilnya untuk mengetahui apa yang berjaya dipindahkan. Ia bukan sebahagian daripada CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Siapa meliputi langkah yang mana

| Suite | CAD | CAM | Pascaproses | Pengawal | Mesin | Catatan |
|---|---|---|---|---|---|---|
| SolidCraft dan CamCraft | Ya | Ya | Ya | | | Dua aplikasi. CamCraft membuka `.sc` dan STEP secara terus serta menyertakan pascapemprosesnya sendiri. |
| Fusion | Ya | Ya | Ya | | | Satu aplikasi untuk reka bentuk, CAM dan pascapemproses. |
| SolidWorks dan alat tambah CAM | Ya | Ya | Ya | | | CAD daripada SolidWorks. CAM dan pascapemproses daripada alat tambah. |
| Tormach dan PathPilot | | | | Ya | Ya | Pengeluar mesin membekalkan pengawal. PathPilot berasaskan LinuxCNC. |
| Mach3 atau Mach4 | | | | Ya | | Program kawalan PC untuk banyak mesin hobi dan mesin ubah suai. Ia memerlukan papan kawalan gerakan. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Fail mesin dan pascapemproses: soalan yang dijawab oleh setiap satu

Kedua-dua fail menerangkan sisi mesin, tetapi untuk pembaca yang berbeza. **Fail mesin** adalah untuk CamCraft. **Pascapemproses** adalah untuk pengawal.

**Fail mesin (`.mch`): "Apakah yang boleh dilakukan oleh mesin ini secara fizikal?"**

- Jarak gerakan dan had paksi (X, Y, Z, paksi putar A dan B, dawai U dan V).
- Kinematik: kedudukan paksi putar dan arah putarannya.
- Julat kelajuan pengumpar dan kuasa, serta had kadar suapan.
- Saiz penukar mata alat.
- Untuk EDM dawai: kod EDM dan data dawainya.
- Pascapemproses yang ditawarkan oleh CamCraft untuk mesin itu, apabila fail menyatakannya.

CamCraft menggunakannya untuk merancang dan memeriksa. Ia menolak laluan alat yang tidak dapat dicapai oleh mesin. **Show work envelope** melukis jarak gerakan mesin sebagai garis bentuk dalam paparan. Contohnya ialah `assets/machines/tormach-770mx-microarc4.mch`. Lihat [Jenis mesin](@/guide/check-and-post/machines.md).

**Pascapemproses (`.cps`): "Bagaimanakah pengawal ini mahu kodnya ditulis?"**

- Perkataan G, M dan T, serta yang mana diterima oleh pengawal.
- Format nombor (titik perpuluhan, digit, inci atau mm).
- Pengepala atur cara, pertukaran mata alat, cecair penyejuk dan penamat atur cara.
- Arka (I/J atau R), kitaran tetap dan ofset kerja.
- Butiran dialek, seperti Heidenhain Klartext berbanding DIN/ISO.

Contohnya ialah `assets/posts/tormach.cps`. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md#post-processors).

Satu pascapemproses boleh digunakan untuk banyak mesin. Contohnya, beberapa fail mesin berkongsi pascapemproses Tormach PathPilot. Sesebuah mesin memerlukan pascapemproses yang menggunakan bahasa pengawalnya. Fail mesin sahaja tidak bermakna pascapemproses yang sepadan wujud.

## Mata alat: perkara ketiga yang diperlukan oleh pascapemproses

Selain bahagian dan mesin, CAM memerlukan **pemotong** anda: diameter, galur pemotong (flute), jejari selekoh, panjang dan pemegang mata alat. Pengawal mempunyai **jadual mata alat** sendiri: nombor poket, serta panjang dan diameter yang diukurnya. **Nombor** mata alat mengaitkan kedua-duanya. Pascapemproses menulis `T5 M6`, dan pengawal mencari mata alat 5.

| Dalam CamCraft | Import dan eksport |
|---|---|
| **Katalog** terbina dalam yang mengandungi mata alat biasa untuk dipilih | `.camtools`: pustaka CamCraft sendiri, berserta pemegang mata alat |
| **Pustaka** anda: simpan mata alat dan gunakannya semula merentas projek | `.csv`: jadual mata alat Tormach PathPilot |
| **Pemegang mata alat**: pilih daripada pustaka pemegang mata alat, atau lukis profil pemegang mata alat | `.TCM`: pustaka mata alat Hurco WinMax |
| **Nombor mata alat** yang anda tetapkan supaya sepadan dengan poket mesin anda | |

Mengimport jadual mata alat daripada pengawal turut membawa nombor mata alatnya, jadi atur cara yang dihasilkan oleh pascapemproses memanggil mata alat yang betul. Lihat [Mata alat dan pustaka mata alat](@/guide/set-up/tools.md) untuk langkah-langkah, mod import dan hadnya.

## Apa yang masuk dan keluar daripada CamCraft

| | Import | Eksport |
|---|---|---|
| **Model bahagian** | STEP, `.sc`, STL, OBJ | Kekal dalam projek |
| **Profil** | DXF, SVG | Kekal dalam projek |
| **Tools** | `.camtools`, `.csv` PathPilot, `.TCM` Hurco, model jasad mata alat | `.camtools`, `.csv` PathPilot, `.TCM` Hurco |
| **Machine** | Fail mesin `.mch` | Diedit dan disimpan dalam projek |
| **Fixtures** | Model ragum dan lekapan. Lihat [Pemegangan benda kerja](@/guide/set-up/workholding.md). | |
| **Program** | | Kod-G melalui pascapemproses yang dipilih, serta helaian persediaan kerja |
| **Projek** | `.cc` (fail lama: `.camproj`) | `.cc` (semua yang di atas dalam satu fail; fail `.camproj` masih boleh dibuka) |

## Pasangan mesin dan pascapemproses

Fail mesin dan pascapemproses ini disertakan bersama CamCraft. Fail mesin ialah titik permulaan: periksa jarak gerakan, mata alat dan kelegaannya berbanding mesin anda. [Pascapemprosesan](@/guide/check-and-post/posting.md#post-processors) mempunyai senarai penuh.

| Mesin | Pengawal | Fail mesin | Pascaproses | Status |
|---|---|---|---|---|
| Tormach 770MX dengan microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Disertakan |
| Plasma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Disertakan |
| Sienci AltMill 2x4, 4x4 dan 4x8 | grblHAL | `sienci-altmill-4x4.mch` dan dua saiz yang lain | `grblhal.cps` | Disertakan |
| Mesin kisar Haas | Haas | `haas-vf2.mch` dan lain-lain | `haas.cps` | Disertakan |
| Mesin kisar dengan pengawal Heidenhain | Heidenhain TNC (DIN/ISO) | Tiada yang khusus | `heidenhain.cps` | Disertakan |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Disertakan |
| Mesin kisar LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Disertakan |
| Mesin kisar Mach3 | Mach3 | Templat era Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Disertakan. Pilih pascapemproses secara manual dan periksa pengawal yang dipasang. |
| Mesin kisar Mach4 | Mach4 | Tiada yang khusus | `mach4.cps` | Disertakan |
| EDM dawai Sodick ALC400G | **Belum disahkan.** Pascapemproses ditulis untuk Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Disertakan. Pilih pascapemproses secara manual. Pengawal ALC400G belum disahkan sepadan dengan pascapemproses Mark 21. |
| EDM dawai Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Disertakan. Milimeter sahaja. Gantikan nilai teknologi contoh (tetapan penjana, ketinggian pemandu) dengan nilai pengawal anda sebelum anda membuat pemotongan. |
| EDM dawai Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Dalam bentuk draf, belum disahkan pada pengawal. Masukkan jarak gerakan dan gantikan tetapan penjana contoh. Baca `docs/user-guide/brother-hs70a-first-test.md` sebelum pemotongan pertama. |

## Pascapemproses mana yang patut saya pilih?

1. **Kenal pasti pengawal anda.** Lihat skrin permulaan pengawal atau plat nama untuk jenama dan model: contohnya Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL atau Sodick LN2W. Jenama mesin sahaja tidak mencukupi: satu model mesin router boleh dibekalkan dengan pengawal yang berbeza.
2. **Gunakan padanan yang tepat.** Jika CamCraft mempunyai pascapemproses untuk pengawal itu, gunakannya. Gunakan fail mesin yang sepadan jika ada.
3. **Jika tidak, pilih dialek yang paling hampir.** Kebanyakan mesin kisar gaya Fanuc membaca pascapemproses Fanuc. LinuxCNC dan PathPilot berkait rapat. Siemens dan Heidenhain mempunyai pascapemproses sendiri.
4. **Buat pemotongan udara dahulu.** Kali pertama anda mencuba sesuatu pascapemproses, lakukan pemotongan di udara (pengumpar dimatikan, Z dinaikkan). Catat setiap baris yang ditolak atau diberi amaran oleh pengawal.
5. **Masih tiada yang sesuai?** Tanya di [CamCraft Discord](https://discord.gg/bBWjkAgX5) atau buka isu. Berikan model pengawal dan mesejnya. Terangkan apa yang dikehendaki oleh pengawal. Jangan hantar atur cara yang dibuat oleh perisian CAM lain.

<a id="at-the-machine"></a>

## Di mesin

Atur cara sudah ditulis. Tiga perkara berlaku di pengawal sebelum anda melakukan pemotongan logam.

1. **Muatkan atur cara.** Gunakan pemacu USB, perkongsian rangkaian atau DNC. Sesetengah mesin menerima kad SD. PathPilot, Mach4 dan LinuxCNC membuka fail secara terus. Pengawal industri boleh memerlukan nombor atur cara atau nama fail yang ditetapkan.
2. **Tetapkan ofset kerja dan panjang mata alat.**
   - **Ofset kerja** (`G54` dan yang lain) menyatakan kedudukan sifar bahagian. Cari kedudukan itu dengan pencari tepi (edge finder) atau kuar.
   - **Panjang mata alat** diukur dengan cara sentuhan (touch off), atau diukur dengan penetap mata alat (tool setter), dan disimpan dalam jadual mata alat pengawal di bawah setiap nombor mata alat.
   - Helaian persediaan CamCraft menyatakan sifar yang mana dan mata alat yang mana dijangka oleh atur cara. Lihat [Helaian persediaan](@/guide/set-up/setups.md#setup-sheets).
3. **Sahkannya.** Jalankan **pemotongan udara** di atas bahagian (larian kering). Kemudian jalankan dalam **single block** dengan **feed override** diturunkan untuk beberapa gerakan pertama, dan sediakan tangan berhampiran butang tahan hantaran (feed hold). Periksa terjunan pertama dan setiap pertukaran mata alat sebelum anda membiarkan atur cara berjalan. Lihat [Pengesahan atur cara](@/guide/fundamentals/proving-out.md).

## Cara anda boleh membantu CamCraft menyokong mesin anda

Kebanyakan mesin dan pascapemproses baharu datang daripada pemilik yang memberitahu kami apa yang dilakukan oleh pengawal mereka. Pemeriksaan pada mesin sebenar ialah bukti terbaik yang boleh kami peroleh.

**Sila kongsi:**

- **Mesin dan pengawal anda:** jenama, model, model pengawal dan versi perisian, daripada skrin permulaan atau plat nama.
- **Manual pengeluar:** manual pengaturcaraan atau operasi serta senarai kod G, M dan T daripada pengeluar mesin atau pengawal, dalam bentuk PDF atau pautan.
- **Apa yang diterima oleh pengawal anda**, dengan perkataan anda sendiri. Contohnya: "it alarms on G21" (ia mengeluarkan penggera pada kod itu), "it wants Z0 before threading" (ia mahu Z sifar sebelum membenang), "arcs need R, not I/J" (lengkok memerlukan R, bukan I/J).
- **Mesej penggera yang tepat**, dan baris yang menyebabkan setiap satu.
- **Hasil pemotongan udara dan larian kering** bagi atur cara CamCraft yang kami hantar kepada anda.
- **Nombor mesin anda:** jarak gerakan paksi, julat pengumpar, saiz penukar mata alat, susun atur paksi putar, ketinggian pemandu.

**Sila jangan kongsi:**

- Atur cara yang dibuat oleh perisian CAM lain.
- Fail pascapemproses daripada produk CAM lain.
- Tangkapan skrin atau dokumen perisian CAM lain.
- Apa-apa di bawah NDA, atau fail yang anda tidak dibenarkan untuk menyerahkannya kepada orang lain.

CamCraft dibina secara bilik bersih (clean-room). Ia boleh belajar daripada dokumen pengeluar mesin dan daripada cara mesin anda berkelakuan. Ia tidak sekali-kali belajar daripada kod atau output produk CAM lain.

Hantarkannya ke [CamCraft Discord](https://discord.gg/bBWjkAgX5), atau buka isu di [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Perkataan yang akan anda dengar

Istilah ini juga terdapat dalam [glosari](@/guide/reference/glossary.md).

| Istilah | Maksud |
|---|---|
| **STEP** (`.step`, `.stp`) | Format model 3D neutral yang dibaca oleh kebanyakan atur cara CAD dan CAM. |
| **Fail asli** (`.f3d`, `.sldprt`) | Fail milik atur cara CAD itu sendiri, dengan sejarah ciri yang boleh disunting. |
| **Dutchman** | Penukar daripada fail CAD asli kepada reka bentuk SolidCraft. |
| **`.sc`** | Fail reka bentuk SolidCraft. CamCraft membukanya secara terus. |
| **Data CL** | Cutter location (lokasi pemotong): senarai neutral kedudukan mata alat yang dibuat oleh CAM sebelum sebarang pascapemprosesan. |
| **G-code** | Atur cara teks yang dijalankan oleh pengawal, satu gerakan atau arahan bagi setiap baris. |
| **Dialek** | Ragam kod G bagi satu pengawal. Dua pengawal boleh berbeza pendapat tentang perkataan yang sama. |
| **Work offset** (`G54` dan yang lain) | Kedudukan sifar bahagian di atas meja mesin, ditetapkan oleh operator di mesin. |
| **Ofset mata alat** (`H`, `D`) | Panjang dan jejari mata alat yang diukur, disimpan dalam pengawal di bawah nombor mata alatnya. |
| **Nombor poket atau mata alat** | Nombor `T` yang dipanggil oleh atur cara. Ia mesti sepadan dengan mata alat yang dimuatkan di tempat itu pada mesin. |
| **Single block** | Pengawal menjalankan satu baris, kemudian menunggu. Ini cara yang selamat untuk melangkah melalui atur cara baharu. |
| **Larian kering atau pemotongan udara** | Menjalankan atur cara tanpa melakukan pemotongan, untuk mencari penggera dan gerakan yang salah dengan selamat. |

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
