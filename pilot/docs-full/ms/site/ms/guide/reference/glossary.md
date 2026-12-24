+++
title = "Glosari"
description = "Maksud istilah CamCraft, dalam perkataan yang digunakan oleh aplikasi, berserta halaman panduan yang merangkumi setiap satu."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Setiap entri menyatakan cara CamCraft menggunakan istilah itu dan memautkan ke halaman panduan yang menghuraikannya secara mendalam. Istilah disenaraikan mengikut abjad.

**Adaptive.** Sejenis operasi kisar Milling 2D yang melakukan larikan kasar pada suatu kawasan dalam laluan adaptif, dan juga salah satu strategi 3D Pocket. Lihat [Operasi](@/guide/operations/_index.md).

**Keupayaan.** Topeng (mask) yang diisytiharkan oleh pascapemproses `.cps` dalam manifesnya: 1 untuk pengisaran dan 2 untuk kerja larik. Pascapemproses yang tidak mengisytiharkan topeng dianggap tidak menyokong kerja larik, jadi CamCraft tidak pernah meneka apa yang difahami oleh sesuatu dialek. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md#post-processors).

**Bahan kerja bawaan (carried stock).** Bahan yang ditinggalkan oleh sesuatu persediaan. Persediaan kemudian boleh mengambilnya sebagai sumber bahan kerjanya dan bukannya bahan kerja mentah, supaya penentusahan dan pemesinan baki melihat bahan yang telah dibuang. Persediaan baharu juga boleh membawa bahan kerja dan ofset kerja daripada persediaan aktif. Lihat [Persediaan](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Perlanggaran.** Gerakan yang melanggar lekapan. Pascapemproses memeriksa keseluruhan atur cara untuk mengesan perlanggaran dan enggan menulisnya apabila sesuatu gerakan melanggar lekapan. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Data CL.** Data lokasi pemotong (cutter location): senarai neutral kedudukan mata alat yang dihasilkan oleh CAM sebelum mana-mana pascapemproses menukarnya kepada G-code. Lihat [Daripada model ke mesin](@/guide/model-to-machine.md#the-five-steps).

**Dialek.** Varian G-code milik pengawal itu sendiri, yang ditulis oleh skrip pascapemproses. Halaman Post menawarkan dialek mengikut nama. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md#post-processors).

**Larian kering.** Menjalankan atur cara tanpa pemotongan (gerakan suapan di udara), untuk mencari penggera dan gerakan yang salah dengan selamat. Lihat [Daripada model ke mesin](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Penukar berasingan daripada fail CAD asli kepada reka bentuk SolidCraft (`.sc`). Ia bukan sebahagian daripada CamCraft. Lihat [Daripada model ke mesin](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Mengira laluan mata alat bagi sesuatu operasi dan memeriksanya. Penjanaan yang tidak dapat menghasilkan laluan yang selamat akan berhenti dengan mesej yang menamakan tetapan atau geometri yang bermasalah, dan tidak pernah meninggalkan laluan separa. Lihat [Operasi](@/guide/operations/_index.md#generating).

**Pemotongan termasuk (gouge).** Bahan yang dibuang daripada bahagian apabila atur cara memotong ke dalam model. Pascapemproses menolak atur cara yang mempunyai pemotongan termasuk, dan Deviate menunjukkan lokasinya. Lihat [Membaca penolakan](@/guide/reference/refusals.md#common-post-refusals).

**Pemegang.** Pemegang mata alat yang mengapit pemotong. Profil pemegang dilukis dalam editor mata alat atau diambil daripada pustaka pemegang, dan pemegang yang terkena bahagian ditandakan sebagai amaran pada operasi. Panduan memberikan butirannya dalam [Mata alat dan pustaka mata alat](@/guide/set-up/tools.md#holders-and-profiles).

**Badan pemegang.** Badan pemegang mata alat, iaitu bahagian di atas muncungnya yang dilukis oleh tab Body dalam editor mata alat. Ia diperiksa terhadap bahagian, sama seperti pemegang yang selebihnya. Lihat [Mata alat dan pustaka mata alat](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Mata alat bermotor.** Mata alat yang dipacu dalam turet mesin pelarik atau mesin mill-turn. Apabila sesuatu laluan menyatakan sudut C pengumpar, ia ialah kerja mata alat bermotor: kata S memacu mata alat bermotor, dan bahan kerja hanya berpusing pada C. Lihat [Persediaan](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` menyediakan CamCraft sebagai pelayan MCP, supaya ejen AI boleh memacunya tanpa antara muka grafik (headless) melalui arahan boleh buat asal yang sama seperti yang digunakan oleh tetingkap. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** Dalam CamCraft, mesin pelarik (pusat larik berbilang tugas) yang juga mengisar dengan mata alat bermotor, biasanya pada paksi C, jadi ia mengisar dan melarik dalam satu persediaan. Mill-turning pada kumpulan Setup memaparkan kedua-dua kumpulan operasi pengisaran dan kerja larik. Mesin terbina dalam ialah `millturn.mch` (Multitasking 5-axis). Perkataan yang sama kadangkala digunakan untuk kerja larik pada mesin kisar, iaitu persediaan yang berbeza: lihat entri itu. Lihat [Persediaan](@/guide/set-up/setups.md#machines).

**Model.** Jejaring 3D, fail STEP atau reka bentuk SolidCraft (STL, OBJ, STEP, `.sc` atau `.solidcraft`) yang diimport dan memerihalkan bahagian. Importnya dengan **Model** pada kumpulan File. Lihat [Larian pertama](@/guide/getting-started/first-run.md#a-first-toolpath).

**Fail asli.** Fail milik sesuatu program CAD (`.f3d`, `.sldprt`), dengan sejarah ciri yang boleh disunting. CamCraft tidak membukanya: eksport STEP, atau tukarkannya dengan Dutchman. Lihat [Daripada model ke mesin](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operasi.** Satu langkah pemesinan: satu mata alat, satu kawasan untuk dipotong, dan cara pemotongannya, yang ditetapkan pada tab Geometry, Heights, Passes, Lead in / Lead out, Feeds (kadar suapan) dan (pada beberapa jenis) Machine. Lihat [Operasi](@/guide/operations/_index.md).

**Bahagian.** Kepingan fizikal yang sedang dimesin. Model-model memerihalkannya, pemotongan dibuat ke dalam bahan kerja untuk menghasilkannya, dan Deviate membandingkan bahan kerja yang telah dimesin dengannya. Lihat [Larian pertama](@/guide/getting-started/first-run.md#a-first-toolpath).

**Pascapemproses.** Pemproses pasca (post processor): skrip `.cps` yang menukar operasi kepada atur cara NC bagi satu pengawal. Sesuatu persediaan memilih pascapemprosesnya pada halaman Post, atau memuatkan pascapemprosesnya sendiri dengan **Load post (.cps)**. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md#post-processors).

**Ketepatan dikurangkan.** Model STEP yang diimport dengan jejaring yang lebih kasar daripada yang dijanjikan oleh pengimport. Halaman model menandakannya, dan pintu semakan atur cara (program gate) enggan melakukan pascapemprosesan berdasarkan keputusan yang tidak dapat dijaminnya sehingga model diimport semula dengan belanjawan langkah yang lebih tinggi. Lihat [Larian pertama](@/guide/getting-started/first-run.md#a-first-toolpath).

**Penolakan.** CamCraft enggan melakukan tindakan yang tidak dapat dijadikannya selamat. Pascapemprosesan, perubahan atau penjanaan yang ditolak tidak menulis apa-apa dan menyatakan sebabnya; ia bukan ranap. Lihat [Membaca penolakan](@/guide/reference/refusals.md).

**Bahan baki.** Bahan yang masih belum dipotong selepas operasi terdahulu, yang menjadi asas kerja bagi operasi kemudian dan pemesinan baki. **Frame rest** membawa paparan ke tempat belum dipotong yang paling teruk. Lihat [Operasi](@/guide/operations/_index.md#checking).

**Persediaan.** Satu cara bahagian dipegang pada satu mesin: bahan kerjanya, ofset kerja, mesin, pascapemproses, lekapan, mata alat dan operasi. Lihat [Persediaan](@/guide/set-up/setups.md).

**Helaian persediaan.** Halaman teks bagi satu persediaan yang menyenaraikan mata alatnya mengikut urutan pertukaran, berserta panjang pemotongan dan pergerakan pantas serta anggaran masa. **Export setup sheets…** menulisnya; pascapemprosesan tidak. Lihat [Persediaan](@/guide/set-up/setups.md#setup-sheets).

**Single block.** Mod pengawal yang menjalankan satu baris, kemudian menunggu. Ini cara yang selamat untuk melangkah melalui atur cara baharu. Lihat [Pengujian atur cara](@/guide/fundamentals/proving-out.md).

**Lapuk.** Operasi yang laluan mata alatnya tidak lagi sepadan dengan inputnya: model, bahan kerja, mata alat, ofset kerja atau tetapannya sendiri telah berubah selepas ia dijana. Operasi yang lapuk menyekat pascapemprosesan sehingga ia dijana semula. Lihat [Operasi](@/guide/operations/_index.md#generating).

**Stepdown.** Kedalaman pemotongan bagi setiap laluan di sepanjang paksi mata alat, iaitu tetapan pada tab Passes. Lihat [Operasi](@/guide/operations/_index.md#the-settings-tabs).

**Stepover.** Jarak sisi antara laluan bersebelahan, iaitu tetapan pada tab Passes. Auto menggunakan hukum rabung (scallop law) apabila jenis operasi itu menawarkannya. Lihat [Operasi](@/guide/operations/_index.md#the-settings-tabs).

**Juntaian.** Panjang dari hujung mata alat ke muka hujung hadapan pemegang alat: bahagian pemotong berlurah (flute) ditambah batang, ditunjukkan pada profil pemegang bagi mata alat itu. Lihat [Mata alat dan pustaka mata alat](@/guide/set-up/tools.md#holders-and-profiles).

**Bahan kerja (stock).** Blok mentah yang daripadanya bahagian dipotong: kotak, silinder atau salinan model, yang ditetapkan dengan **Stock** pada kumpulan Setup. Verify dan simulasi melakukan pemotongan ke dalamnya. Lihat [Persediaan](@/guide/set-up/setups.md).

**Stock to leave.** Bahan yang ditinggalkan pada bahagian untuk dibuang oleh operasi kemudian, ditetapkan sebagai **Stock to leave** pada tab Passes. Lihat [Operasi](@/guide/operations/_index.md#the-settings-tabs).

**Nombor mata alat.** Nombor `T` yang dipanggil oleh atur cara (juga dipanggil nombor poket). Ia mesti sepadan dengan mata alat yang dimuatkan di tempat itu pada mesin, dan dengan baris mata alat itu dalam jadual mata alat pengawal. Lihat [Mata alat dan pustaka mata alat](@/guide/set-up/tools.md).

**Ofset mata alat.** Panjang (`H`) dan jejari (`D`) mata alat yang diukur, disimpan dalam pengawal di bawah nombor mata alatnya. Lihat [Daripada model ke mesin](@/guide/model-to-machine.md#at-the-machine).

**Pengumpar mata alat.** Pengumpar yang memutarkan pemotong, berbeza daripada pengumpar bahan kerja yang memegang cuk. S daripada pascapemproses pengisaran memacunya. Lihat [Persediaan](@/guide/set-up/setups.md#machines).

**Laluan mata alat pemotong.** Pergerakan pemotong yang dijana oleh sesuatu operasi dan disimpan dalam cache pada operasi itu. **Paths** menunjukkan secara serentak semua laluan mata alat yang disimpan dalam cache. Lihat [Operasi](@/guide/operations/_index.md#generating).

**Melarik pada mesin kisar.** Mesin kisar yang digunakan sebagai mesin larik: bahagian berputar dalam pengumpar mesin kisar, mata alat larik diletakkan di atas meja, dan setiap mata alat mempunyai ofset titik sifar bahan kerjanya sendiri. Sesetengah bengkel turut memanggilnya "mill-turn", tetapi ia bukan jenis Mill-turn dalam CamCraft (alat bermotor pada mesin larik). CamCraft mempunyai mod bahagian dalam pengumpar untuk kaedah ini pada persediaan mesin kisar, yang ditetapkan melalui MCP sahaja. Hidung collet dan mata alat bersebelahan di atas meja belum diperiksa untuk perlanggaran: periksa sendiri kelegaan tersebut.

**Verify.** Pemeriksaan ke atas seluruh atur cara sebelum ia ditulis: bahan kerja simulasi tidak mempunyai pemotongan yang termasuk ke dalam bahagian, tiada pergerakan melanggar lekapan, dan tiada pergerakan melebihi had yang dinyatakan oleh mesin yang dipasang. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Sistem koordinat bahan kerja yang digunakan untuk menulis atur cara. Setiap persediaan memiliki satu, dan pascapemproses melabelkannya G54 hingga G59. Lihat [Persediaan](@/guide/set-up/setups.md#work-offset).

**Ofset titik sifar bahan kerja.** Kedudukan WCS pada bahan kerja, ditetapkan dengan **Origin** dalam kumpulan Setup. Ketinggian yang diukur dari ofset titik sifar bahan kerja membaca ofset persediaan tersebut. Lihat [Persediaan](@/guide/set-up/setups.md#work-offset).

**Pengumpar bahan kerja.** Pengumpar yang memegang cuk pada mesin larik atau mill-turn. Seksyen kerja larik dibuka padanya, dan kelajuan rpm malar (G97) yang melebihi kadaran cuk bagi persediaan itu akan ditolak, bukan dihadkan. Lihat [Persediaan](@/guide/set-up/setups.md#machines).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
