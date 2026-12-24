+++
title = "Kerja berindeks: 3+1 dan 3+2"
description = "Pusingkan paksi putar ke sudut tetap, kemudian lakukan pemotongan dengan operasi 3 paksi biasa."
weight = 2
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Kerja berindeks mengekalkan paksi putar pegun semasa mata alat memotong. Mata alat atau bahagian dipegang pada satu orientasi sepanjang keseluruhan operasi, jadi pemotongan itu sendiri ialah kerja 3 paksi biasa. Gunakannya untuk beberapa muka pada satu bahagian dalam satu persediaan, untuk mencapai muka yang bersudut, dan untuk menggunakan mata alat yang lebih pendek pada ciri yang dalam.

CamCraft mempunyai satu tetapan untuk kedua-dua jenis: kumpulan **Tilted plane (3+2)** pada operasi satah. Ia bukan mod mesin yang berasingan.

## Menyediakannya

1. Muatkan fail mesin yang mempunyai paksi putar yang anda perlukan (lihat [senarai yang disertakan](@/guide/multi-axis/_index.md)).
2. Tambahkan operasi satah. Operasi berikut menerima condong: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer dan Circular. Penggerudian, operasi 3D dan berbilang paksi, operasi melarik, Trochoidal Slot, Probe dan Plasma tidak menyokong condong.
3. Dalam sifatnya, tandakan **Tilted plane (3+2)**. Tetapkan **Tool axis A** dan **Tool axis B** (darjah) serta **Plane origin** X, Y dan Z (titik tempat satah pemotongan ditambat, dalam mm koordinat dunia). A dihadkan kepada -90..90 dan B kepada -180..180 semasa perintah dicipta; nilai lain ditolak. C diserahkan kepada mesin.
4. Setiap gerakan operasi mengekalkan pose yang satu itu. Pilihan, ofset dan sempadan operasi dibaca dalam satah condong, dengan X dan Y milik satah itu sendiri.

Setiap operasi membawa condongnya sendiri, jadi satu persediaan boleh memuatkan beberapa kedudukan indeks: tetapkan condong yang berbeza pada setiap operasi. Menukar condong ialah suntingan parameter biasa yang boleh dibuat asal.

**3+1** ialah condong dengan A ditetapkan dan B pada sifar, pada mesin dengan satu meja A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** menetapkan kedua-dua A dan B pada mesin dengan dua paksi putar (`tilthead.mch`).

## Ofset titik sifar bahan kerja pada setiap indeks

Pada mesin dengan meja putar, ofset titik sifar bahan kerja diletakkan dalam kerangka persediaan, dan pascapemproses berindeks memusingkan meja mengelilingi garis tengah paksi putar. `tormach.cps` dan `haas.cps` menulis laluan condongnya dalam kerangka berindeks, jadi Y0 dan Z0 bagi ofset titik sifar bahan kerja mesti terletak pada garis tengah A; masing-masing menyatakannya dalam nota pada indeks pertama. Semakan ayunan indeks membuat andaian yang sama: titik asal WCS berada pada garisan paksi putar. Persediaan yang titik asal WCSnya berada di tempat lain (sisi pertama dengan sifar kerjanya pada bahagian atas bahan kerja) menyatakan jarak titik asal itu dari pangsi, dan semakan mengukur dari situ ([Ayunan indeks](@/guide/multi-axis/checks.md#index-swing)).

Cara sesuatu indeks dipascaproses bergantung pada pascapemproses:

- `tormach.cps` menulis A secara bersendirian, sebagai `G0 A..` selepas tarik balik ke Z selamat mesin, pada permulaan seksyen. Pada muka berindeks, ia tidak menulis perkataan A pada gerakan pemotongan. Ia menolak condong B atau C, A yang melebihi jarak gerakan paksi yang dinyatakan, lengkok di bawah condong (laluan condong terdiri daripada perentas), gerakan yang memusingkan A selain gerakan lurus `G0` / `G1`, dan condong pada mesin tanpa A mengelilingi X. A yang berpusing di dalam sesuatu operasi ditulis dalam `G93` (lihat [4 paksi berterusan](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` menulis A dengan cara yang sama, sebagai `G53 G0 Z` ke Z selamat mesin dan kemudian `G0 A..` secara bersendirian, pada permulaan seksyen, dengan `M11` sebelumnya dan `M10` selepasnya apabila pilihan **Use rotary brake codes** dihidupkan. Ia memusingkan A kembali ke 0 pada akhir atur cara. Ia menolak condong B atau C, A yang melebihi jarak gerakan paksi yang dinyatakan, lengkok, kitaran tetap atau gerakan kuar sama ada pada A berindeks atau yang memusingkan A, A yang berpusing di dalam operasi pada mesin yang tidak menyatakan kadar A, dan condong pada mesin tanpa A mengelilingi X. A yang berpusing di dalam sesuatu operasi ditulis dalam `G93` (lihat [4 paksi berterusan](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` dan `doosan-dnm.cps` dengan `machine.rtcp` bernilai true mengaktifkan `G43.4` dan menulis sudut-sudut tersebut (lihat [Mesin, kinematik dan TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` menyokong kerja AC meja-meja berindeks dengan data pangsi yang diukur. Ia menolak gerakan putar serentak. Gunakan contoh meja putar boleh condong yang disangga di kedua-dua sisi (trunnion) hanya selepas menggantikan dimensi rekaannya dengan nilai yang diukur.
- Pascapemproses lain menolak condong.

## DXF dalam persediaan 3+2

Apabila persediaan kedua membawa bahan kerja daripada model dan memusingkannya dengan penjajaran bahagian (contohnya A -90), muka atas lama bahan kerja berdiri pada sisinya. `import_dxf` ke dalam persediaan itu membaringkan profil pada satah atas persediaan itu sendiri: ketinggiannya ialah Z tertinggi bahan kerja yang telah dipusingkan dalam kerangka persediaan, iaitu bahagian atas bahan kerja yang ditunjukkan oleh `get_job`. Satah itu mesti rata dalam kerangka persediaan, jadi pusingan hanya mengelilingi Z. Titik asal XY dan pusingan mengelilingi Z ialah milik bahan kerja sebelum penjajaran, jadi penjajaran tidak menggerakkan profil. Bahan kerja model yang condong tanpa penjajaran yang menjelaskan condong itu, dan bahan kerja tanpa bahagian atas yang terhingga, ditolak dengan mesej yang menyebut namanya. `import_svg`, `insert_text` dan `insert_outline_text` menyatakan sebab yang sama apabila bahan kerja tidak mempunyai bahagian atas yang rata. Bahan kerja yang tegak dan setiap persediaan 3 paksi biasa mengekalkan kedudukannya.

## Perkara yang disemak

- Semakan mesin semasa pascaproses: condong pada mesin yang tidak menyatakan paksi putar pencondong, sudut di luar jarak gerakan sesuatu paksi putar, dan pose yang tidak dapat dicapai oleh satu-satunya paksi putar mesin, masing-masing disebut dalam mesej dan menghalang pascaproses.
- Pampasan mata alat di pihak pengawal tidak berfungsi pada 2D Contour yang condong: pilih **In computer**.
- Batang mata alat dan pemegang alat terhadap bahagian dan lekapan di sepanjang gerakan condong.
- Ayunan indeks: lihat [Semakan](@/guide/multi-axis/checks.md).

![Contoh pengilangan muka berindeks CamCraft yang tidak selamat dengan amaran pemotongan yang termasuk ke dalam bahagian (gouge) pada benda kerja segi empat tepat](../../../images/guide/op-indexed-3plus2.png)

**Contoh tidak selamat. Jangan lakukan pascaproses atau pemesinan.** Tangkapan skrin menunjukkan laluan yang lebih awal bagi `Indexed Face1` dalam `examples/guide-multiaxis.camproj`. Ia menunjukkan **30 amaran pemotongan yang termasuk ke dalam bahagian** di tempat mata alat menceroboh permukaan kemasan yang dilindungi dan **1 amaran lintasan pertama terlalu rendah**. Selepas pertukaran mata alat, lintasan pertama boleh melalui mana-mana bahagian bahan kerja. Dalam tangkapan skrin itu, bucu tertinggi berada 11.114 mm dari titik asal satah di sepanjang paksi mata alat yang condong, dan ketinggian kelegaan hanya 10 mm di sepanjang paksi tersebut.

Operasi yang disimpan kini menetapkan ketinggian kelegaan kepada 34 mm dan Top Z kepada 30 mm, dengan kedalaman pemotongan (stepdown) 1.5 mm. Dalam rujukan ketinggian operasi tersebut, bucu tertinggi bahan kerja berada pada 31.114 mm. Pemotongan pertama membuang paling banyak 1.114 mm bahan kerja, dan ketinggian kelegaan berada di atas bucu itu. Laluan yang dijana semula masih mempunyai **51 amaran pemotongan yang termasuk ke dalam bahagian** di tempat ia melintasi permukaan kemasan yang dilindungi. Pascapemproses menolak projek selagi amaran ini masih ada.

Untuk persediaan pemesinan, tetapkan ketinggian kelegaan di atas bahan kerja dan semua lekapan. Jajarkan satah condong dan titik asalnya dengan muka yang dimaksudkan, kemudian betulkan kedalaman pemotongan dan sempadan pemotongan supaya mata alat tidak menyentuh model siap yang dilindungi. Jana semula laluan mata alat pemotong dan pastikan tiada amaran pemotongan yang termasuk ke dalam bahagian atau amaran perlanggaran sebelum pascaproses atau pemesinan. Atur cara berpose yang dilaporkan oleh simulasi bahan kerja sebagai "not judged" (tidak dinilai) belum lulus semakan keselamatan. Lihat [Semakan](@/guide/multi-axis/checks.md).

## Resipi: blok tiga sisi, 3+1

Pada mesin dengan meja A (contohnya fail Tormach microARC 4).

1. Apit blok pada meja putar dan letakkan ofset titik sifar bahan kerja pada garis tengahnya.
2. Op 1: 2D Pocket atau Face pada bahagian atas, tanpa condong (A0).
3. Op 2: salin operasi itu, tandakan **Tilted plane (3+2)**, A = 90, B = 0, dan tetapkan asalan satah (Plane origin) kepada titik pada muka tersebut.
4. Op 3: sama, dengan A = -90.
5. Jalankan setiap operasi, kemudian Post.

Pada meja dengan satu paksi A, kawalan satah condong ini mencapai sudut A dari -90 hingga 90 darjah. Untuk mencapai muka bertentangan, gunakan persediaan kedua dengan penjajaran bahagian **Flip over X**. Gunakan operasi satah tanpa satah condong dalam persediaan yang dijajarkan itu; gabungan penjajaran persediaan dengan satah condong ditolak.

## Resipi: lubang bersudut, 3+2

Operasi Drill (gerudi) CamCraft tidak membawa kecondongan, jadi lubang yang tidak menegak dipotong sebagai bulatan: pada mesin dengan kepala condong, tambah operasi **Circular** (poket bulat pada pusat dan jejari yang dinyatakan), tandakan **Tilted plane (3+2)**, tetapkan A dan B supaya paksi mata alat selari di sepanjang lubang, tetapkan titik asal satah (Plane origin) pada titik kemasukan lubang, dan tetapkan kedalaman. Kitaran menggerudi pada sudut tidak dilaksanakan.

## Tidak dilaksanakan

- Kitaran menggerudi condong.
- Penilaian atur cara condong dalam simulasi bahan kerja: atur cara berpose dilaporkan secara jelas sebagai "not judged" (tidak dinilai), bukannya dinilai seolah-olah mata alat berdiri menegak. Pemeriksaan jangkauan dan batang di atas masih dijalankan.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
