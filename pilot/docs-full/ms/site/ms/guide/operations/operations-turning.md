+++
title = "Operasi melarik"
description = "Satu bahagian bagi setiap jenis melarik: kegunaannya, tetapan utama dan nilai lalainya, mata alat yang digunakannya, dan penolakan yang paling mungkin anda temui."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini ialah rujukan bagi jenis dalam kumpulan **Turning** pada reben [operasi](@/guide/operations/_index.md): Melarik penampang (Facing), Larikan kasar profil (Profile Rough), Kemasan profil (Profile Finish), Larikan kasar alur (Groove Rough), Kemasan alur (Groove Finish), Memenggal (Part), Membenang (Threading), Serong (Chamfer), Tirus (Taper), Berbilang laluan (Multi-Pass), Bentuk (Form) dan Menggerek (Bore). Reben memaparkannya pada dokumen mesin larik atau mesin gabungan larik dan kisar (alat bermotor). Untuk tab itu sendiri, lihat halaman tersebut; untuk maksud penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

> **Dua maksud "mill-turn".**
>
> - **Mesin gabungan larik dan kisar (alat bermotor)**: mesin larik, atau pusat melarik berbilang tugas, yang juga mengisar dengan mata alat berpacu dalam turetnya, biasanya dengan paksi C dan kadangkala paksi Y. Inilah jenis mesin yang dipanggil **Mill-turn** oleh CamCraft: `millturn.mch` terbina dalam (Berbilang tugas 5 paksi) dan tab **Mill-turning** pada reben.
> - **Melarik pada mesin kisar**: mesin kisar yang digunakan sebagai mesin larik. Bahagian berputar dalam pengumpar mesin kisar, mata alat larik berdiri di atas meja, dan setiap mata alat mempunyai ofset titik sifar bahan kerja tersendiri. Mod persediaan tersedia melalui MCP, susulan kajian dalam #2580. Ia membenarkan kerja larik dan Gerudi di pusat, tetapi menolak pengisaran dan penggerudian lubang melintang. Aliran kerja UI dan pascapemprosesan yang lengkap belum tersedia lagi.
>
> Dalam panduan ini, "mill-turn" sentiasa bermaksud jenis dengan mata alat bermotor.

Panjang adalah dalam mm (inci dalam dokumen inci), kadar suapan dalam mm/min (in/min). Nilai lalai di bawah ialah nilai permulaan operasi yang baru dicipta: kadar suapan 1200, kadar suapan terjun 300, ketinggian kelegaan 25 di atas bahagian atas bahan kerja, Z atas bahagian pada bahagian atas model, ketinggian rendah (Z bawah bahagian atau Z satah memenggal) pada bahagian bawah model, dan toleransi 0.05. Melarik penampang ialah pengecualian: ia bermula pada bahagian atas bahan kerja dan melarik muka ke bawah hingga bahagian atas model. Operasi yang ditukar jenisnya mengekalkan nombor yang sedia ada padanya.

Biru menunjukkan gerakan operasi; jingga bergaris putus menunjukkan penghampiran dan tarik balik; kelabu menunjukkan benda kerja. Skematik ini bukan laluan NC yang dijana dan tidak mempunyai skala.

## Perkara yang dikongsi oleh setiap jenis melarik

**Titik permulaan dan titik keluar.** Jenis melarik bekerja daripada model yang diputarkan mengelilingi paksinya: hadnya ialah siluet profil yang dilarik itu sendiri, dibaca antara dua ketinggian, dan tetapan Boundary tidak digunakan. Setiap jenis kecuali Membenang menerima **Start point** dan **Exit point** pada tab Geometry, masing-masing satu titik dalam satah (Z, X) mesin larik (MCP: `picks`, dengan setiap pilihan menyatakan `z` miliknya, dan jejari dibaca dari paksi melarik). Laluan pertama bermula di titik permulaan dan laluan terakhir beredar di titik keluar. Jika tiada titik dinyatakan, laluan alat adalah sama seperti sebelumnya. Membenang mengekalkan peraturan permulaannya sendiri. Titik yang tidak boleh digunakan akan ditolak dengan mesej yang menamakan operasi dan titik itu:

- Larik muka (Facing), Larikan kasar profil (Profile Rough), Kemasan profil (Profile Finish), Serong (Chamfer), Tirus (Taper) dan Berbilang laluan (Multi-Pass) (jenis yang menggunakan mata sisipan bermuncung): titik itu mesti berada di ruang kosong yang bebas daripada bahan, pergerakan pantas ke dan dari titik itu tidak boleh melintasi bar, dan hantaran antara titik itu dengan pemotongan mesti memastikan muncung mata alat tidak mengenai bahagian. Titik yang mustahil ditolak dengan mesej yang menamakannya.
- Larikan Kasar Alur dan Kemasan Alur: peraturan mata pisau menguji lebar mata pisau, bukan satu bulatan. Titik di dalam jejari bar atau sebelum hujung bebas bar sebanyak separuh lebar mata pisau, pergerakan pantas yang melintasi bar, pergerakan pada kadar suapan yang jalurnya menyentuh bahagian termasuk basi pemesinan (yang menyebabkan satu sisi mata pisau menembusi dinding alur), pergerakan pada kadar suapan yang tidak datang mengikut arah panjang mata pisau, dan titik pada laluan mata pisau yang mempunyai lengkok, semuanya ditolak.
- Memenggal mengekalkan pusat alur potongan, kedua-dua rusuk mata pisau dan kepingan yang dipilih; pemeriksaan akhir alur potongan dijalankan pada seluruh laluan. Melarik Bentuk mengekalkan profil mahkota dan potongan jejarian pada setiap lembah, dan perubahan dalam Z bergerak di ruang kosong pada jejari yang dipilih. Menggerek menerima jejari pada pergerakan jejarian mendekati atau berundur antara muncung yang berpusat dan dinding, dan, pada jejari muncung berpusat, nilai Z di sepanjang laluan paksi. Menggerek memeriksa muncung, kepala dan batang terhadap bahagian, bahan kerja mentah dan potongan yang telah siap, serta menolak laluan pepenjuru yang tidak dapat dibuktikannya. Pemeriksaan sisipan penuh merangkumi lekapan tetap dan rahang yang berputar, dan pascapemprosesan mengulanginya terhadap kedudukan lekapan semasa. Titik yang dipilih boleh ditolak di sebelah tangga setempat kerana sampul kelegaan bagi jenis luaran adalah konservatif.

**Mata alat.** Setiap jenis memeriksa jenis mata alatnya: Larik Muka, Larikan Kasar Profil, Kemasan Profil, Serong, Tirus dan Berbilang Larikan menggunakan sisipan melarik; Larikan Kasar Alur, Kemasan Alur dan Memenggal menggunakan mata pisau pengaluran; Membenang menggunakan sisipan membenang; Bentuk menggunakan mata alat bentuk; Menggerek menggunakan bar gerek. Mata alat yang salah ditolak dengan mesej yang menyebut namanya ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Jejari muncung sisipan, lebar mata pisau, lebar dan sudut bentuk sisipan ulir, serta lebar jalur dan jejari mahkota mata alat bentuk ditetapkan pada mata alat, bukan pada operasi.

**Paksi pengumpar.** Mesin larik memprogramkan setiap diameter di sekeliling Z dunia melalui ofset titik sifar bahan kerja. Bahagian yang paksinya condong daripada Z dunia, atau terletak jauh daripada titik asal, melebihi apa yang boleh ditulis oleh pascapemproses akan ditolak, sebelum penjanaan dan sekali lagi pada pascapemproses: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (paksi putaran bahagian bukan pengumpar mesin larik; selaraskan paksi bahagian dengan Z dunia dan alihkan ofset titik sifar bahan kerja ke atasnya).

**Kelajuan pemotongan dan kadar suapan setiap pusingan.** Sisipan melarik, mata pisau pengaluran, mata alat bentuk atau bar gerek boleh menyatakan data melarik pada halaman mata alat: **Surface speed** (m/min, ft/min dalam dokumen inci), **Feed per rev** (mm/rev) dan **Max rpm** sendiri. Jika ia dinyatakan, setiap jenis melarik kecuali Membenang menghantar kelajuan pemotongan malar (G96) melalui pascapemproses; jika tidak, rpm mata alat yang dihantar (G97). Membenang sentiasa berjalan pada rpm malar: larikan segerak memerlukannya. Cadangan pada tab Feeds membaca diameter ayunan bahan kerja; apabila digunakan, ia menetapkan kadar suapan mm/min yang dihantar oleh pascapemproses sebagai kadar suapan setiap pusingan daripada jadual.

**Had siling rpm.** Persediaan boleh menyatakan rpm maksimum terkadar bagi cuk atau collet (baris pemegangan benda kerja pada halaman Setups). Kelajuan pemotongan malar dihadkan kepada nilai terendah antara had mesin, had mata alat dan had tersebut. Bahagian atur cara dengan rpm malar yang melebihinya ditolak pada pascapemproses, tidak sekali-kali dihadkan secara senyap: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Pemegang mata alat.** Jasad mata alat yang dipegang pada mesin larik diperiksa pada setiap pergerakan terhadap bahan kerja mengikut keadaannya pada saat itu; hanya tapak pemotongan yang boleh menyentuh bahan.

**Bukan pada pengumpar benda kerja.** Pascapemproses mesin larik memutarkan benda kerja untuk jenis melarik dan untuk operasi Gerudi pada paksi pengumpar. Jenis pengisaran yang dihantar ke pascapemproses mesin larik ditolak ("a <kind> operation would be posted on the work spindle
- ..."), melainkan jika laluannya menyatakan sudut C: itu ialah kerja mata alat hidup, dengan mata alat berputar dan benda kerja dipegang pada C.

## Larik Muka

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Pandangan sisi larikan jejarian yang melarik muka hujung bar berputar.](../../../operation-paths.svg#Facing)

**Untuk:** melarik muka hujung bar serenjang dengan paksi, masuk secara berperingkat dari atas bahagian ke satah larik muka. Pilih operasi ini untuk membersihkan hujung sebelum kerja profil; jenis profil melarik di sepanjang bar, bukan merentasi hujungnya.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Satah Larik Muka | 25 di atas bahagian atas bahan kerja / atas bahan kerja / atas model |
| Ketinggian | Kedalaman pemotongan (stepdown; suapan masuk paksi bagi setiap anak tangga) | 0.5 |
| Laluan | Toleransi | 0.05 |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

Kedalaman pemotongan (stepdown) mesti kekal di bawah dua kali jejari muncung sisipan, jika tidak rabung antara anak tangga akan tertinggal.

**Penolakan lazim:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (kedalaman pemotongan melepasi jangkauan muncung; kecilkan kedalaman pemotongan); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (melarik penampang ialah lengkok, bukan garisan; jejari muncung itu ialah titik matematik, dan titik tidak boleh melarik penampang); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (tiada apa untuk dilarik penampangnya; satah melarik penampang berada pada atau di atas bahagian atas kedua-dua bahagian dan bahan kerjanya); "the facing ladder would run ... stations - the stepdown is far too fine ..." (kedalaman pemotongan terlalu halus).

## Larikan Kasar Profil

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Pandangan sisi larikan kasar berturutan di luar profil yang dilarik.](../../../operation-paths.svg#ProfileRough)

**Untuk:** larikan kasar pada profil luar secara berperingkat ke arah paksi, mengikut anak tangga jejarian, dengan meninggalkan lapisan nipis untuk larikan kemasan akhir. Pilih operasi ini sebelum Kemasan Profil; pilih Berbilang Larikan untuk larikan kasar dan kemasan dalam satu operasi.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Ketinggian | Kedalaman pemotongan (stepdown; kelompang jejarian bagi setiap anak tangga) | 0.5 |
| Ketinggian | Basi pemesinan | 0.25 |
| Laluan | Toleransi | 0.05 |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

Mata alat terjun masuk pada satu hujung tetingkap dan meluncur keluar pada hujung yang lain.

Larikan Kasar Profil menerima bahagian pusingan yang mempunyai kon dan bahu bersudut tepat. Penjanaan yang dahulunya menolak model sedemikian kerana normalnya tidak berkongsi paksi putaran kini memadankan semula titik sepunya normal faset dalam toleransi jarak yang biasa, dan menggunakan padanan semula itu hanya apabila setiap sentuhan asal kekal dalam toleransi tersebut. Pemeriksaan tumpuan dan pemeriksaan penolakan mengekalkan hadnya, dan bahagian yang mempunyai bonggol besar di luar paksi masih ditolak dengan mesej yang menyebut namanya.

**Penolakan lazim:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (kedalaman pemotongan melepasi jangkauan muncung; kecilkan kedalaman pemotongan); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (basi pemesinan itu ialah bahan yang perlu dibuang; larikan kemasan akhir yang menentukan profil itu sendiri); "nothing to turn - the height window holds no length of the bar" (tiada apa untuk dilarik; tetingkap ketinggian tidak mengandungi sebarang panjang bar); "the roughing ladder holds no rung" (tangga larikan kasar tidak mempunyai anak tangga); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (kedalaman pemotongan jauh terlalu ...).

## Kemasan Profil

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Pandangan sisi satu larikan kemasan akhir di sepanjang profil yang dilarik.](../../../operation-paths.svg#ProfileFinish)

**Untuk:** satu larian muncung sisipan di sepanjang profil siap. Pilih operasi ini selepas Larikan Kasar Profil (atau selepas bahan kerja yang sudah hampir dengan saiz).

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Laluan | Toleransi | 0.05 |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

Tiada kedalaman pemotongan (stepdown): coraknya ialah satu larian.

**Penolakan lazim:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (kerja profil ialah lengkok, bukan garisan; jejari muncung itu ialah titik matematik, dan titik tidak boleh menyusuri profil); "nothing to turn - the height window holds no length of the bar"; "the turned profile has nothing to ride".

## Larikan Kasar Alur

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Pandangan sisi terjunan berturutan mata pisau merentasi alur.](../../../operation-paths.svg#GrooveRough)

**Untuk:** membuat alur dengan mata pisau pengaluran, terjunan demi terjunan, dengan lapisan nipis ditinggalkan pada dinding dan dasar. Pilih operasi ini berbanding Larikan Kasar Profil apabila profil mempunyai potongan bawah (alur yang tidak dapat dicapai oleh sisipan bermuncung); buat larikan kemasan akhir dengan Kemasan Alur.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Ketinggian | Kedalaman pemotongan (stepdown) | 0.5 |
| Ketinggian | Basi pemesinan | 0.25 |
| Laluan | Toleransi | 0.05 |
| Kadar suapan | Kadar suapan terjun | 300 |

Lebar mata pisau ialah lebar alur potongan: pemotongan alur dilakukan mengikut pusat demi pusat merentasi tetingkap.

**Penolakan lazim:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (tetingkap lebih sempit daripada mata pisau: alur tidak muat di tempat yang diminta); "a blade of width ... cuts no band ..." (mata pisau selebar itu tidak menghasilkan jalur potongan); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (basi pemesinan itu ialah bahan yang perlu dibuang; dasar ialah dasar; basi negatif tidak wujud); "grooving needs a positive stepdown" (pengaluran memerlukan kedalaman pemotongan positif); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (mata pisau jauh terlalu sempit untuk tetingkap itu).

## Kemasan Alur

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Pandangan sisi terjunan mata pisau ke dasar alur yang siap.](../../../operation-paths.svg#GrooveFinish)

**Untuk:** satu terjunan bagi setiap pusat ke dasar alur, tanpa meninggalkan basi. Pilih operasi ini selepas Larikan Kasar Alur.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Laluan | Toleransi | 0.05 |
| Kadar suapan | Kadar suapan terjun | 300 |

**Penolakan lazim:** penolakan tetingkap dan mata pisau bagi Larikan Kasar Alur, dan "nothing to groove - the height window holds no length of the bar" (tiada apa untuk dibuat alur; tetingkap ketinggian tidak mengandungi sebarang panjang bar).

## Memenggal

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Pandangan sisi satu laluan memenggal jejarian ke arah paksi pengumpar.](../../../operation-paths.svg#Part)

**Untuk:** memotong bahagian yang siap daripada bar dengan mata pisau pengaluran, pada satah memenggal. Tangga itu turun melalui seluruh ketinggian bar dan anak tangga terakhir meletakkan hujung mata pisau pada paksi. Pilih operasi ini paling akhir.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Satah Memenggal | 25 di atas bahagian atas bahan kerja / bawah model |
| Ketinggian | Kedalaman pemotongan (stepdown; suapan masuk jejarian bagi setiap anak tangga) | 0.5 |
| Laluan | Toleransi | 0.05 |
| Laluan | Bahagian ialah | Kepingan hasil memenggal |
| Laluan | Lebihan bahan belakang | 0 |
| Kadar suapan | Kadar suapan terjun | 300 |
| Penyuap bar | Muatkan bar sebelum pemotongan / Pemajuan bar | mati / Penahan penyuap |
| Penyuap bar | Keluarkan bahagian selepas pemotongan / Pindahkan ke pengumpar sekunder | mati / mati |
| Penyuap bar | Bajet kuar | Mati |

**The part is** memilih kepingan yang mana satu ialah bahagian siap. **Cut-off piece** mengekalkan kepingan yang dipenggal daripada hujung bebas. **Chuck piece** mengekalkan kepingan di dalam cuk dan memotong puntung daripada hujung bebas. Seluruh alur potongan (kerf) kekal di sebelah sisa bagi satah memenggal.

**Back stock** mengalihkan seluruh alur potongan (kerf) menjauhi satah memenggal. Bahagian itu menyimpan bahan sebanyak ini pada muka hujungnya untuk laluan melarik penampang kemudian. Nilai sifar meletakkan rusuk bilah pada satah itu.

Tab Bar feeder tidak membentuk sebarang laluan mata alat: ia menyatakan isyarat yang diberikan oleh atur cara yang dipascaproses di sekitar pemotongan. **Transfer to sub-spindle** ditolak di get atur cara pada mesin yang tidak menyatakan pengumpar kedua. **Probe budget** mengeluarkan pengukuran bahagian siap dalam atur cara, dan menahan pascapemprosesan apabila bahan berdiri di atas model melebihi nilai bajet itu.

**Penolakan lazim:** "nothing to part - the parting plane stands off the end of the bar" (tiada apa untuk dipenggal - satah memenggal berada di luar hujung bar); "nothing to part - the parting plane stands in the air past the bar's top" (tiada apa untuk dipenggal - satah memenggal berada di udara melepasi bahagian atas bar); "parting needs a positive stepdown" (memenggal memerlukan kedalaman pemotongan yang positif).

## Membenang

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Pandangan laluan membenang heliks yang disegerakkan pada bar yang berputar.](../../../operation-paths.svg#Threading)

**Untuk:** membenang mata tunggal bagi bebenang yang dimodelkan (keratan V pusingan) dengan sisipan membenang, dalam laluan dengan kedalaman yang semakin bertambah. Setiap laluan bergerak ke arah cuk.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Laluan | Toleransi | 0.05 |
| Laluan | Pic | 2 |
| Laluan | Kedalaman | 1.08 |
| Laluan | Suapan masuk | 0.4 |
| Laluan | Arah bebenang | Bebenang kanan |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

Sudut V datang daripada mata alat (sudut bentuknya), bukan daripada operasi. Bebenang kanan dipascaproses dengan M03; bebenang kiri dengan M04, dengan sisipan dipasang untuk putaran songsang. Membenang dipascaproses dengan rpm malar (G97).

**Repeat each depth**, yang dimatikan secara lalai pada Passes, mengulang setiap laluan larikan kasar pada kedalaman, rusuk dan fasa heliks yang sama. Ia tidak mengulang laluan kemasan akhir atau laluan ulangan di dasar bebenang. Output G32/G33 membawa laluan yang diulang itu; kitaran G76 Fanuc dan Tormach PathPilot menolak pilihan ini kerana kitarannya memotong setiap kedalaman larikan kasar sekali sahaja.

Dengan pilihan pascapemproses **G76** Fanuc, basi kemasan dan bilangan laluan ulangan menerangkan laluan yang telah disahkan. Bebenang metrik lalai kini menulis `R0.4`, bukannya `R0`, untuk mengelakkan satu laluan tambahan pada kedalaman penuh. G32 kekal sebagai output lalai. G76 menolak suapan masuk berselang-seli, bebenang satu laluan, atau sudut rusuk yang digandakan dua di luar 0, 29, 30, 55, 60 atau 80 darjah. Ia juga menolak jadual nilai perkataan yang dibundarkan yang tidak dapat menyamai bilangan laluan yang disahkan. Ini ialah semakan perisian; kelakuan rusuk G76 Fanuc masih memerlukan larian pada pengawal. Baca atur cara dan sahkan kitaran pengawal sebelum memesin.

Kernel bebenang menolak pic, kedalaman atau suapan masuk yang bukan nilai terhingga yang positif, serta kadar suapan atau kadar suapan terjun yang bukan nilai terhingga, dengan menyebut nama nilai itu. Ia tidak menulis pergerakan untuknya.

**Penolakan lazim:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (tiada apa untuk dibenang - tiada lembah di bawah permukaan bar dalam tetingkap: membenang memotong bebenang yang DIMODELKAN); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (sisipan terlalu lebar untuk pic - V lebih lebar daripada lurah yang perlu dipotong); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (bebenang sedalam itu pada bar melepasi paksi); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (lembah bebenang tidak dapat dibezakan daripada puncaknya dalam toleransinya - dalamkan bebenang atau ketatkan toleransi); "the bar's axis stands ... degrees off the spindle ..." (paksi bar tersasar daripada pengumpar); "the thread would run more than ... turns ..." (bebenang akan melebihi had bilangan pusingan); "threading needs a positive pitch" (membenang memerlukan pic yang positif) (atau kedalaman, atau suapan masuk).

## Serong

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Pandangan sisi laluan melarik merentasi serong yang dimodelkan.](../../../operation-paths.svg#Chamfering)

**Untuk:** mengikut serong yang sudah ada pada model, pada sudut yang dinyatakan, dengan sisipan melarik. Pilihnya berbanding Profile Finish untuk memotong secara berasingan satu kon yang dimodelkan, di dalam tetingkap yang sempit.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Laluan | Toleransi | 0.05 |
| Laluan | Sudut dari silinder | 45° |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

**Penolakan lazim:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (model bukan serong pada sudut itu dalam tetingkap ini - modelkan muka itu atau sempitkan tetingkap kepadanya); "a chamfer of ... degrees is a face - facing is its own kind" (serong pada sudut itu ialah muka - melarik penampang ialah jenis tersendiri); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (serong pada sudut itu ialah silinder - jenis ini hanya untuk kon).

## Tirus

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Pandangan sisi laluan melarik di sepanjang tirus yang dimodelkan.](../../../operation-paths.svg#TaperTurning)

**Untuk:** mengikut tirus yang dimodelkan antara dua diameter yang dinyatakan dengan sisipan melarik.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Laluan | Toleransi | 0.05 |
| Laluan | Diameter Bawah / Diameter Atas | 20 / 16 |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

Diameter itu ialah janji yang mesti dipatuhi oleh model dalam lingkungan toleransi.

**Penolakan lazim:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (model bukan kon yang ditetapkan - lakukan larikan kasar pada bar berhampirannya atau bentukkan profil kon itu dalam model); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (diameter itu bukan saiz - hujung tirus berada pada paksi atau ...); "a taper that stands on the axis at both ends is a line, not a part ..." (tirus yang kedua-dua hujungnya berada pada paksi ialah garisan, bukan bahagian).

## Berbilang Laluan

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Pandangan sisi laluan larikan kasar dan laluan kemasan akhir di sepanjang profil yang dilarik.](../../../operation-paths.svg#MultiPassTurning)

**Untuk:** larikan kasar dan larikan kemasan akhir profil luar dalam satu operasi: tangga Profile Rough, kemudian laluan kemasan akhir yang berkongsi membuang basi yang ditinggalkan. Pilihnya berbanding pasangan Profile Rough dan Profile Finish apabila satu mata alat melakukan kedua-duanya.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Laluan | Toleransi | 0.05 |
| Laluan | Kedalaman pemotongan (stepdown) | 0.5 |
| Laluan | Basi pemesinan | 0.25 |
| Laluan | Laluan kemasan akhir | 3 |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

**Penolakan lazim:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (melarik berbilang laluan tanpa laluan kemasan akhir meninggalkan basi - kemasan yang menentukan profil); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (laluan kemasan akhir sebanyak itu ialah urutan menggilap, bukan atur cara melarik - jenis ini mengehadkan bilangan tangga); penolakan kedalaman pemotongan (stepdown) dan basi pemesinan bagi Profile Rough.

## Bentuk

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Pandangan sisi mata alat bentuk yang terjun ke dalam lurah melengkung.](../../../operation-paths.svg#FormTurning)

**Untuk:** membenamkan bentuk yang dimodelkan (lurah pusingan dengan dasar melengkung) menggunakan mata alat bentuk yang mahkota asahannya sepadan dengannya. Pilihnya berbanding Groove Rough apabila dasar itu ialah lengkok yang dibawa oleh mata alat tersebut.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Laluan | Toleransi | 0.05 |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

Tiada kedalaman untuk ditetapkan: model menyatakannya, dan mahkota datang daripada mata alat.

**Penolakan lazim:** "nothing to form - no surface stands ... down from the bar in this window ..." (tiada apa untuk dibentuk - tiada permukaan di bawah bar dalam tetingkap ini); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (mahkota dengan jejari itu bukan lengkok - dasar rata ialah kerja bilah lebar); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (jalur itu diasah melebihi jangkauan mahkotanya sendiri - asah lebih sempit atau jadikan mahkota lebih cetek); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (tetingkap mengandungi terlalu banyak permukaan bentuk untuk satu operasi; belah tetingkap itu); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (mahkota yang sepadan dengan lembah itu berada pada paksi atau melintasinya - itu ialah lubang, dan lubang ialah kerja menggerek).

## Menggerek

<!-- catalog:examples:start -->
**Kes contoh**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Pandangan sisi bar gerek yang mengikut dinding lubang sedia ada.](../../../operation-paths.svg#BoringTurning)

**Untuk:** melarik dinding dalam lubang yang sudah ada pada bahagian, dengan bar gerek yang mengikut dinding itu pada muncungnya. Pilihnya untuk diameter dalam yang ada pada model; di tempat model itu pejal pada paksi, ia menolak, kerana menggerek tidak menggerudi.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z Kelegaan / Z Atas Bahagian / Z Bawah Bahagian | 25 di atas bahagian atas bahan kerja / atas model / bawah model |
| Laluan | Toleransi | 0.05 |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

Saiz yang dikekalkan oleh lubang gerek datang daripada jejari muncung bar gerek, yang ditetapkan pada mata alat.

**Penolakan lazim:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (tiada apa untuk digerek - tiada ruang lubang terbuka dalam tetingkap: paksi ialah logam pejal, dan menggerudi bukan tugas operasi ini); "the window's bottom stands within the nose's reach of the hole's floor ..." (bahagian bawah tetingkap berada dalam jangkauan muncung ke dasar lubang); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (bahagian atas tetingkap berada dalam jangkauan muncung ke siling - turunkan Z atas); "nothing to bore - the window holds no wall off the axis" (tiada apa untuk digerek - tetingkap tidak mengandungi dinding di luar paksi).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
