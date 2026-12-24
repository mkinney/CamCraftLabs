+++
title = "4 paksi berterusan: operasi putar"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow dan Rotary Guided: kerja kemasan akhir dan larikan kasar pada paksi putar."
weight = 3
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Dalam kerja 4 paksi berterusan, paksi putar berputar semasa mata alat membuat pemotongan. Dalam CamCraft, ini termasuk lima operasi **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow dan Rotary Guided. Tiga yang pertama memesin bentuk kisaran, seperti aci atau blank sesondol. Rotary Flow memesin jalur di antara rantaian panduan yang dipilih; Rotary Guided menjalankan laluan sepanjang bahagian, dipandu oleh rantaian panduan yang dipilih. Tetapan, nilai lalai dan penolakannya terdapat dalam rujukan [Operasi berbilang paksi](@/guide/multi-axis/operations-multiaxis.md); halaman ini merangkumi perkara yang tidak diliputi oleh rujukan itu: bagaimana paksi berkait dengan mesin, kadar suapan, pascapemproses dan satu contoh langkah kerja.

## Bagaimana paksi ditentukan

Pada tab Passes, **Rotation axis** menyatakan arah paksi operasi. Tanpa paksi operasi, CamCraft menggunakan garisan paksi putar mesin yang dipasang, melalui ofset titik sifar bahan kerja. Jika kedua-duanya tidak dinyatakan, ia memadankan paksi daripada jejaring. Model mesti selaras dengan paksi yang telah ditentukan. Ketidakpadanan ditolak dengan mesej yang menamakannya.

Letakkan ofset titik sifar bahan kerja pada garis tengah paksi putar. Pada meja A yang berputar pada X, paksi itu menghala sepanjang X. Huruf yang ditulis oleh pascapemproses diambil daripada mesin yang dipasang: A pada Doosan DNM, microARC 4 atau HRT210, dan C pada `millturn.mch`. Semakan mesin semasa pascapemprosesan tetap menilai jangkauan dan jarak gerakan.

## Kadar suapan pada pergerakan putar

`tormach.cps` menggunakan kadar suapan masa songsang (`G93`) untuk pergerakan serentak A pada X. Masanya ialah yang lebih lama antara dua: masa untuk mata alat bergerak sepanjang trajektori yang dipascaproses pada kadar suapan operasi, dan masa untuk A berputar pada kadar yang dinyatakan oleh fail mesin. Pergerakan yang memutarkan A sahaja kekal dalam `G94` dengan F dalam darjah per minit. `G94` kembali sebelum setiap pergerakan yang bukan suapan `G93` dan di hujung seksyen. Fail mesin mesti menyatakan kadar A (`max_normal_speed`), jika tidak pascapemproses akan menolak. [Atur cara 4 paksi berterusan pertama anda](@/guide/getting-started/first-continuous-4axis-part.md) membaca atur cara sedemikian baris demi baris.

`haas.cps` menggunakan hukum masa yang sama untuk A pada X, dengan tiga perbezaan yang berpunca daripada manual Haas. Pergerakan yang memutarkan A sahaja juga merupakan pergerakan `G93`: dalam `G94`, pengawal menukar F kepada kadar A melalui Setting 34 (diameter bahagian), yang tidak dapat dilihat oleh pascapemproses. Pergerakan pantas yang memutarkan A ialah `G93 G1` pada kadar suapan linear terpantas yang dinyatakan bagi mesin, bukan `G0`: dalam pergerakan pantas, paksi Haas tiba pada masa yang berlainan. Perkataan F adalah paling banyak 45000, iaitu F `G93` terbesar yang dibenarkan oleh manual Haas NGC. Dengan pilihan **Use rotary brake codes**, M11 datang sebelum pergerakan `G93` yang pertama dan M10 selepas `G94`.

Pascapemproses lain yang disertakan menulis perkataan F biasa tanpa penukaran kepada masa songsang atau darjah seminit untuk pergerakan yang berputar. Jika fail mesin menyatakan kadar bagi sesuatu paksi putar, pemeriksaan mesin menilai pergerakan itu berdasarkan kadar tersebut, dan `fanuc-lathe.cps` menolak pergerakan pantas paksi C apabila mesin tidak menyatakan kadar C. Bagi pascapemproses tersebut, pengawal yang memerlukan kadar suapan masa songsang untuk pergerakan serentak tidak boleh menggunakan atur cara yang dihasilkan itu seadanya.

## Pascapemproses untuk pergerakan putar berterusan

Pascapemproses dengan output TCP menulis paksi putar yang berubah semasa memotong: `fanuc.cps` dan `doosan-dnm.cps`. `tormach.cps` menulis paksi A mengelilingi X yang berubah di dalam sesuatu operasi tanpa TCP: ia sendiri menukar setiap titik ke dalam rangka meja, terus mengira A melepasi 360 (PathPilot tidak menggulung semula A), dan menulis pergerakan yang memutar A dalam masa songsang (`G93`), terikat kepada kadar suapan dan kepada kadar A yang dinyatakan oleh mesin. `haas.cps` juga mengepos pergerakan berterusan A mengelilingi X tanpa TCP, dengan peraturan kadar suapan di atas. Pascapemproses yang tidak menyokong mod itu menolaknya. Lihat [Mesin, kinematik dan TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Operasi putar menjalankan pemeriksaan medan jejarian: jalur pemotong berbanding lapisan permukaan yang dipadankan, bahan kerja dan bahagian, untuk mengesan pemotongan yang termasuk ke dalam bahagian. Jika jejaring diimport lebih kasar daripada yang dijanjikan, lebihannya ditolak daripada had sisihan yang dibenarkan dalam pemeriksaan itu, dan jika melebihi had tersebut, operasi tidak diterima. Bahan kerja ialah pepejal bahan kerja bagi persediaan itu.

## Muka hujung dan cuk

Rotary Parallel membuat kemasan pada seluruh model, termasuk dua muka hujungnya, sehingga ke paksi. Bar pada paksi putar dipegang pada satu hujung. Jika model berakhir di tempat bar itu bersambung masuk ke dalam cuk, laluan pada muka hujung tersebut ialah pemotongan menembusi bar. Oleh itu Rotary Parallel membaca bahan kerja. Jika bahan kerja berterusan melepasi satu hujung model sebanyak lebih daripada satu diameter mata alat, pusat bebola tidak melepasi hujung itu: muka hujung ditinggalkan, dan satu nota pada operasi menamakan hujung tersebut. Jika bahan kerja berakhir bersama model, atau berterusan sebanyak satu diameter mata alat atau kurang, muka hujung dipotong sehingga ke paksi. Buat bahan kerja sepanjang bar sebenar, supaya CamCraft melihat bahan yang ada di situ, dan buktikan atur cara dengan pemotongan di udara. Tiada tetapan yang mengubah peraturan ini.

Rotary Offset mengambil dua pusingan paksi putar bagi setiap aras yang membuat pemotongan. Fail microARC 4 yang disertakan tidak menyatakan had jarak gerakan paksi A dan membenarkan kiraan A yang berterusan. Penolakan jarak gerakan -360..360 yang dahulu tidak lagi terpakai. Fail mesin tersuai boleh menyatakan jarak gerakan A; pascapemproses menolak kiraan yang melepasi had itu. Ini tidak mengesahkan tetapan pengawal, kabel atau lekapan mesin sebenar.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Paksi putar di sebelah kanan meja

Panduan langkah demi langkah ([pengindeksan](@/guide/getting-started/first-4axis-part.md) dan [berterusan](@/guide/getting-started/first-continuous-4axis-part.md)) meletakkan cuk di hujung -X: X0 berada pada muka hujung bebas bar dan bar memanjang ke arah -X. microARC 4 juga boleh diletakkan di sebelah kanan meja. Maka cuk berada di hujung +X dan bar memanjang ke arah +X dari X0. Perkara yang berubah:

1. **Fail mesin.** Tanda vektor `axis` paksi putar ialah arah positif A (`assets/machines/AGENTS.md`). Di sebelah kanan, unit itu diterbalikkan hujung ke hujung, jadi A positif memutar bahagian dalam arah yang bertentangan mengelilingi +X mesin. Pasang **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Ia ialah fail sebelah kiri `tormach-770mx-microarc4.mch` dengan `"axis": [-1.0, 0.0, 0.0]` pada komponen `arc4`. Pascapemproses Tormach menterbalikkan tanda perkataan A untuk fail ini: condong 90 darjah ditulis sebagai `G0 A-90` (dikunci oleh `a_reversed_a_vector_posts_the_angle_negated` dalam `crates/app/tests/tormach_fourth_axis.rs`). Jangan buat keputusan berdasarkan sebelah meja sahaja: buat keputusan berdasarkan pemeriksaan MDI di bawah.
2. **Orientasi bahagian.** Letakkan muka hujung bebas bar pada G54 X0 dan hujung sebelah cuk di +X. Y0 dan Z0 kekal pada garis tengah A seperti sebelumnya. Letakkan model dan bahan kerja supaya bar memanjang ke arah +X dari X0, sebagaimana kedudukannya pada mesin. Rotary Parallel meninggalkan muka hujung sebelah cuk pada model, yang kini merupakan hujung +X, apabila bahan kerja berterusan melepasinya sebanyak lebih daripada satu diameter mata alat; nota pada operasi menamakan hujung tersebut. Buat bahan kerja sepanjang bar sebenar.
3. **Periksa arah A pada mesin.** Dalam MDI, dengan mata alat jauh daripada sebarang halangan, jalankan `G0 A90` dari A0. Jika sisi yang menghadap bahagian depan mesin (-Y) naik ke atas, gunakan `tormach-770mx-microarc4.mch`. Jika bahagian belakang (+Y) yang naik, gunakan fail sebelah kanan. Lakukan pascaproses semula selepas sebarang perubahan. Jangan jalankan atur cara sebelum pemeriksaan ini lulus.

**Apa yang dihasilkan oleh pascapemproses.** Bahagian daripada [panduan pengindeksan](@/guide/getting-started/first-4axis-part.md), yang diterbalikkan hujung ke hujung ke sebelah kanan dengan fail sebelah kanan, mengepos atur cara sebelah kiri dengan tanda setiap perkataan X, Y, I dan J ditukar. Perkataan Z tidak berubah. Perkataan A sebelah kiri ialah `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Di sebelah kanan ia sama, tetapi muka di bawah bar mengepos `G0 A-180`. Itu ialah kedudukan yang sama seperti A180, tetapi dari A90 paksi putar berpusing 270 darjah ke arah yang bertentangan, bukan 90 darjah. Z berada pada `G53 G0 Z0` sebelum setiap pengindeksan. Ujian `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) mengunci perkara ini.

Halaman ini belum mempunyai bacaan simulator untuk atur cara sebelah kanan, dan tiada bacaan untuk tetapan PathPilot yang turut menterbalikkan A. Jika anda menetapkan tetapan sedemikian pada pengawal, A diterbalikkan dua kali (sekali dalam pascapemproses, sekali dalam pengawal), jadi gunakan salah satu sahaja daripada kedua-duanya, dan buktikannya dengan pemeriksaan MDI di atas dan pemotongan di udara.

## Resipi: kemasan aci pada meja A

1. Pasang mesin Doosan DNM atau microARC 4, dan pascapemprosesnya.
2. Import aci dengan paksinya di sepanjang X, dan letakkan ofset titik sifar bahan kerja pada garis tengah paksi putar.
3. Tambah **Rotary Offset** untuk larikan kasar: tetapkan **Stepdown** jejarian serta stesen atas dan bawah.
4. Tambah **Rotary Parallel** dengan mata alat bebola, Cusp height 0.05, condong majuan dan condong sisi pada sifar.
5. Jalankan kedua-duanya dan baca penolakan, jika ada. Lakukan pascaproses dengan pascapemproses Doosan.

Untuk membuat larikan kasar dengan laluan yang sama yang membuat kemasan pada bahagian, tetapkan **Stepdown (radial)** pada tab Passes bagi Rotary Parallel sebagai ganti Rotary Offset, dengan **Stock to leave** untuk kemasan. Ia kemudian memotong laluannya dalam beberapa aras, dari jejari luar bahan kerja turun sehingga ke basi pemesinan yang ditinggalkan, dan melangkau pergerakan yang hanya akan memotong udara. Buat larikan kemasan akhir dengan Rotary Parallel kedua tanpa kedalaman pemotongan (stepdown). Lihat [Kedalaman pemotongan pada Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Pilih **Rotary Flow** dalam kumpulan **Multi-axis** pada aplikasi desktop, atau cipta operasi `rotary_flow` melalui MCP. Gunakan mata alat muncung separuh sfera dan pilih rantaian panduan pada model. Dua rantaian mengapit satu jalur; tiga atau lebih memesin jalur yang berturutan. Satu rantaian heliks boleh mentakrifkan satu pusingan penuh. Operasi ini memeriksa bebola yang disapu terhadap bahagian. Kawalan paksi, tetapan dan penolakannya terdapat dalam [rujukan Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Untuk membuat larikan kasar pada bahagian yang tidak bulat (bujur, bahagian bercuping, bilah) daripada bahan kerja bar, tetapkan **Stepdown (radial)** pada tab Passes. Operasi kemudian memotong corak yang sama dalam beberapa aras, setiap satu dikekalkan satu kedalaman pemotongan (stepdown) di sebelah dalam aras di atasnya, dari jejari luar bahan kerja turun sehingga ke basi pemesinan yang ditinggalkan, dan melangkau pergerakan yang hanya akan memotong udara. Jalur yang tidak meliputi keseluruhan bahan kerja meninggalkan dinding di sebelahnya, yang boleh dilanggar oleh batang mata alat pada aras yang dalam: pengesahan (verify) kemudian menyekat pascapemprosesan. Kemudian buat larikan kemasan akhir dengan Rotary Flow kedua tanpa kedalaman pemotongan. Lihat [Kedalaman pemotongan pada Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Pilih **Rotary Guided** dalam kumpulan **Multi-axis** pada aplikasi desktop, di sebelah Rotary Flow, atau cipta operasi `rotary_guided` melalui MCP. Gunakan mata alat muncung separuh sfera dan pilih satu atau lebih rantaian panduan pada model, seperti tepi lurah pada bar berpintal. Setiap laluan bergerak sepanjang bahagian dalam satu arah, melengkung seperti panduan: panduan mengemudi laluan dan tidak mengehadkan kawasan. Laluan meliputi bahagian di sekeliling sepenuhnya; **Axial window** pada tab Passes mengehadkannya di sepanjang paksi.

Resipi lengkap untuk bar yang arah pintalannya bertukar:

1. Pasang bar pada paksi A seperti untuk Rotary Parallel, dengan bahan kerja bulat yang meliputinya.
2. Tambah **Rotary Guided** dengan mata alat bebola (contohnya bebola 6 mm).
3. Pada tab Geometry, pilih rantaian tepi bagi satu lurah: tepi yang memanjang di sepanjang bar mengikut arah laluan, bukan gelung hujung (Rotary Flow mengambil gelung tersebut). Ctrl+click menambah setiap cebisan tepi lurah itu, dan cip memaparkan **Guide 1**. Pilih rantaian kedua untuk **Guide 2** di tempat rantaian pertama tidak sampai di sepanjang paksi; panduan yang bertindih di sepanjang paksi mesti berpintal dengan cara yang sama, jika tidak, operasi menolaknya dan menyebut namanya.
4. Tetapkan **Cusp height** (atau **Stepover** yang dinyatakan) dan, untuk memesin sebahagian daripada panjang, **Axial window**.
5. Janakan. Nota menyatakan tempat arah pulasan bertukar antara tangan kiri dan tangan kanan; paksi A berbalik arah di situ. Lakukan pascaproses dengan pascapemproses Tormach PathPilot: inilah pascapemproses yang ditetapkan oleh atur cara rujukan (golden program) bagi jenis operasi ini dan oleh kes katalog.

Untuk membuat larikan kasar pada bar dengan laluan yang sama sebelum larikan kemasan akhir, tetapkan **Stepdown (radial)** pada tab Passes bagi Rotary Guided yang pertama, dengan **Stock to leave** untuk larikan kemasan akhir. Ia memotong laluan mengikut aras, setiap aras dikekalkan sejauh satu kedalaman pemotongan (stepdown) di sebelah dalam aras di atasnya, bermula dari jejari luar bahan kerja ke bawah, dan melangkau gerakan di ruang kosong yang tidak memotong. Ia memerlukan bahan kerja persediaan tersebut dan mata alat hujung bebola yang boleh memotong di tengah. Kemudian lakukan larikan kemasan akhir dengan Rotary Guided kedua tanpa kedalaman pemotongan. Lihat [Kedalaman pemotongan pada Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Gelung hujung atau pandu lain yang berpatah balik di sepanjang paksi, dua pandu yang tidak sepadan pada satu kedudukan, mata alat rata dan condong depan atau condong sisi yang dinyatakan akan ditolak dengan mesej yang menyebut namanya. Tetapan dan senarai penuh terdapat dalam [rujukan Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Tidak dilaksanakan

- Membalut lukisan 2D (teks ukiran atau corak) mengelilingi silinder. Engrave dan Trace melakukan pemotongan pada satah rata; tiada operasi yang membuka gulungan lukisan ke atas paksi putar.
- Kadar suapan masa songsang untuk sebarang konfigurasi putar. Mod berterusan Tormach dan Haas meliputi meja A mengelilingi X.
- Tetapan untuk had paksi (axial) bagi Rotary Parallel. Bahan kerja sahaja yang menentukan muka hujung mana yang ditinggalkan.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
