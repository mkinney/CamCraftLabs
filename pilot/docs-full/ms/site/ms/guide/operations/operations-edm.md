+++
title = "EDM dawai dan EDM sinker"
description = "Operasi Wire Contour, Sinker Burn dan Sinker Side Burn: mesin EDM dan keadaan yang diperlukannya, tetapan dan nilai lalainya, serta penolakan yang paling mungkin anda temui."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini ialah rujukan untuk jenis EDM pada reben [operasi](@/guide/operations/_index.md): **Wire Contour**, satu-satunya jenis dalam kumpulan **Wire EDM**, serta **Sinker Burn** dan **Sinker Side Burn** (berkapsyen **Side Burn**), dua jenis dalam kumpulan **Sinker EDM**. Untuk tab itu sendiri dan apa yang dipilih oleh sesuatu klik, lihat halaman tersebut; untuk maksud sesuatu penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang adalah dalam mm (inci dalam dokumen inci); kadar suapan adalah dalam mm/min. Jenis dawai didahulukan; jenis sinker menyusul mulai [EDM sinker](#sinker-edm).

Biru menunjukkan gerakan operasi; jingga bergaris putus menunjukkan penghampiran dan tarik balik; kelabu menunjukkan benda kerja. Skematik ini bukan laluan NC yang dijana dan tidak mempunyai skala.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## EDM dawai: mesin, dawai dan pascapemproses

**Mesin EDM dawai.** Wire Contour memerlukan persediaan yang fail data kinematik dan had mesinnya mengisytiharkan jenis `wire_edm`. Pustaka ini menyertakan **Sodick ALC400G**; jarak gerakan paksi dan had tirusnya dinyatakan. Ia juga membekalkan set permulaan contoh: tiga keadaan, ketinggian pemandu dan pemasukan dawai automatik (lihat **Keadaan** di bawah). Contoh tersebut membolehkan Wire Contour yang pertama dijana dan diproses oleh pascapemproses. Nilai itu bukan angka daripada Sodick: gantikannya sebelum anda membuat pemotongan. Untuk mesin lain, sediakan fail dengan datanya sendiri (kuncinya terdapat dalam [Jenis mesin](@/guide/check-and-post/machines.md)). Kumpulan reben **Wire EDM** dipaparkan hanya apabila mesin sedemikian dipasang. Pada mana-mana mesin lain, operasi itu ditolak ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), dan EDM dawai pula tidak menerima jenis lain ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Tiada mata alat pustaka.** Dawai bukan mata alat daripada pustaka data mata alat: diameternya dan sela bunga api datang daripada **keadaan** EDM mesin, satu-satunya sumber bagi kedua-duanya. Operasi yang menamakan mata alat akan ditolak ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Keadaan.** Fail data kinematik dan had mesin menyenaraikan keadaannya di bawah `edm.conditions`, setiap satu dengan `id` dan, untuk pemotongan dawai, `gap` (setiap sisi) dan `wire_diameter`, yang diambil daripada manual mesin anda. CamCraft membaca dua nombor itu sahaja; kuasa dan pembilasan kekal pada pengawal, yang memilihnya mengikut id keadaan.

Fail **Sodick ALC400G** membekalkan tiga keadaan contoh untuk dawai 0.25 mm: `C110` (larikan kasar, sela 0.04 mm), `C120` (larikan susulan (skim), sela 0.02 mm) dan `C130` (kemasan akhir, sela 0.01 mm). Setiap satu mempunyai nota "EXAMPLE - not a Sodick figure". Fail itu juga menyatakan ketinggian pemandu contoh (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) dan `edm.awt: true`, maka pascapemproses Sodick menulis T91 / T90. Untuk menggantikan contoh tersebut:

1. Salin `sodick-alc400g.mch` dan beri salinan itu nama model anda sendiri.
2. Dalam `edm.conditions`, tulis satu baris untuk setiap keadaan dalam jadual pengawal anda: nombor C-nya sebagai `id`, sela bunga apinya bagi setiap sisi sebagai `gap`, dan dawainya sebagai `wire_diameter`.
3. Padamkan baris contoh yang tiada dalam jadual anda.
4. Tetapkan `edm.lower_guide_z` dan `edm.upper_guide_z` kepada ketinggian pemandu anda. Tetapkan `edm.awt` kepada `false` jika mesin anda tiada pemasuk dawai automatik.
5. Pasang salinan itu pada persediaan. Operasi yang menamakan id contoh yang telah dibuang akan ditolak, dan mesej penolakan menamakan id itu.

**Pascapemprosesan dan pemeriksaan.** Pascapemproses terbina dalam **Generic ISO Wire EDM** dan **Sodick Wire EDM (Mark 21)** digunakan untuk mesin dawai. Pascapemproses `.cps` pengguna boleh mengisytiharkan `wireEdm = true`; manifesnya dan sokongan mesinnya diperiksa sebelum pascapemprosesan. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md). Kod dan set tetapan (condition) EDM mesin mesti diambil daripada manual pengawal yang sebenar. Aplikasi ini memeriksa alur potongan (kerf) dawai, profil, titik pemasukan dawai, pelan pelepasan dan had mesin yang dinyatakan. Simulate tidak membuang bahan kerja bagi kerja dawai: pemeriksaan dawai yang menilainya.

Pascapemproses Sodick hanya menyokong potongan menegak 2 paksi. Ia menolak tirus, profil 4 paksi, gerakan kata sudut yang tidak disokong dan ofset daftar H G41/G42 di sisi pengawal, dengan menyebut nama operasi. CamCraft mengesahkan laluan pusat dawai yang dijananya, bukan ofset yang dipilih secara berasingan pada pengawal. Ofset larikan kemasan pada laluan yang sama tidak disokong. Apabila mesin dawai menyatakan **Tank** (tenggelam atau tidak tenggelam) dan **Flushing** (tinggi atau rendah) dalam editor mesin, pascapemproses Sodick menulis T94 / T89 dan T84 / T85 selepas setiap pemasukan dawai, sebelum perkataan set tetapan; jika tidak dinyatakan, ia tidak diprogramkan dan ditetapkan pada pengawal. Perkataan untuk pengisian tangki, penyaliran, pam pembilasan dan pemacu dawai tidak sekali-kali ditulis. Output Sodick masih belum disahkan pada pengawal sebenar.

<a id="wire-contour"></a>

## Kontur Dawai

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Pandangan atas pergerakan dawai dari lubang permulaan mengelilingi profil die.](../../../operation-paths.svg#WireContour)

**Kegunaan:** memotong satu profil menembusi benda kerja dengan dawai menegak atau tirus. **Die** mengekalkan bukaan (dawai bergerak di dalam profil dan sisa tengah jatuh keluar); **punch** mengekalkan bahagian (dawai bergerak di luarnya). Potongan bermula di lubang permulaan, masuk terus ke laluan, mengelilingi profil sekali mengikut lawan arah jam dan keluar semula mengikut arah ia datang.

**Pilihan:** satu profil tertutup yang hendak dipotong, pada tab Geometry. Tanpa pilihan, ia memotong siluet tembus model, yang pada ketika itu mesti berupa satu garis bentuk tunggal. Operasi memenggal terbuka menggunakan satu larian terbuka yang sampai ke tepi bahan kerja pada kedua-dua hujung dan sisi **Left** atau **Right**. **Run-out clearance** menyatakan sejauh mana titik pemasukan dawai dan hujung keluar berada di luar bahan kerja.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Sisi | Die - dawai bergerak di dalam profil; atau Punch - dawai bergerak di luar profil |
| Geometri | Lubang permulaan dinyatakan | mati |
| Geometri | X lubang permulaan / Y lubang permulaan | 0 / 0 apabila mula-mula ditandakan |
| Geometri | Selekoh dalam yang tajam pada jejari dawai | dimatikan secara lalai |
| Geometri | Sudut tirus | 0 darjah (menegak) |
| Geometri | 4 paksi (profil atas dan bawah) | mati |
| Ketinggian | Bahagian atas benda kerja | bahagian atas model |
| Ketinggian | Bahagian bawah benda kerja | bahagian bawah model |
| Laluan | Keadaan | (tiada yang dipilih) |

Tiada tab Lead in / Lead out dan tiada tab Feeds (hantaran): gerakan masuk ialah garis lurus dari lubang permulaan, dan penjana pada pengawal menetapkan kadar pemotongan daripada set tetapan.

**Alur potongan (kerf).** Laluan ialah pusat dawai: ia berada sejauh jejari dawai + sela bunga api dari profil, pada sisi yang anda nyatakan. Sisi itu tidak sekali-kali diteka daripada geometri. Nota pada laluan yang dijana memberikan sisi, ofset dan dua sebutannya, lebar alur potongan (dua kali ofset) dan lubang permulaan.

**Pampasan.** Wire Contour mempunyai mod pampasan: computer (komputer), control (pengawal) atau wear (haus). Dengan pampasan komputer, pascapemproses menulis laluan pusat dawai. Dengan pampasan pengawal, pascapemproses yang menyokongnya (pascapemproses Sodick LN2W) menulis kontur bahagian dan membiarkan pengawal mengenakan ofset dawai di bawah G41 / G42. Peraturan dawai masih menilai laluan pusat dawai dalam setiap mod. Pascapemproses yang tidak dapat menulis ofset pengawal menolaknya dengan mesej yang menyebut namanya.

**Jangkauan pemandu.** Bahagian yang titik asalnya terletak pada permukaan bawah bahagian itu boleh dipascaproses apabila pemandu bawah berada pada Z0. Pemeriksaan jangkauan pemandu tidak membaca ralat pembundaran titik apung sebagai sela, dan mesejnya tidak sekali-kali mencetak "-0.000".

**Lubang permulaan.** Taip X dan Y lubang itu; ia tidak dipilih dalam port pandangan. Bagi die, ia ialah lubang dalam sisa tengah, di dalam profil; bagi punch, ia ialah lubang atau tepi bahan kerja di luar profil. Dalam kedua-dua keadaan, ia mesti berada lebih jauh daripada ofset alur potongan dari profil.

**Ketinggian.** Satu larikan menembusi benda kerja. Profil dibaca pada bahagian atas, dan laluan diprogramkan pada satah bawah; bahagian bawah mesti berada di bawah bahagian atas.

**Set tetapan.** Senarai Condition menawarkan set tetapan yang dinyatakan oleh mesin yang dipasang. Set tetapan yang tidak lagi dinyatakan oleh mesin kekal dipaparkan sebagai "... (not stated by the machine)" (tidak dinyatakan oleh mesin) sehingga anda memilih yang lain.

**Larikan dan pelepasan.** **Add skim** menambah satu larikan selepas potongan larikan kasar. Pilih set tetapan, bendera songsang dan urutan senarai bagi setiap larikan kemasan. Gunakan butang alih dan buang untuk mengubah urutan itu. Larikan kemasan tidak boleh digabungkan dengan tirus, 4 paksi, tab (jambatan kecil bahan penahan bahagian) atau pembakaran habis. **Freed piece captured** menyatakan bahawa penangkap, magnet atau pemegang pada mesin menangkap kepingan yang terlepas. Sebagai alternatif, **Hold with tabs** memerlukan bilangan, lebar, kedudukan pada profil dan **Tab cut-off condition** (set tetapan untuk memenggal tab) yang dinyatakan dengan jelas. **Burn out the pocket (no core)** membuang bahagian dalam dengan gelang ofset; **Wall clearance** mestilah sekurang-kurangnya sama dengan ofset alur potongan. Pelan pelepasan yang tidak lengkap ditolak.

**Closing overlap** (profil tertutup) meneruskan potongan melepasi titik sambungannya sejauh panjang yang dinyatakan sebelum gerakan keluar, supaya tiada kesan tanda tertinggal di titik permulaan. Larikan kemasan menggunakan tindihan yang sama. Ia ditolak jika digunakan bersama tab, pada larian terbuka, dan pada panjang negatif. Bagi larian terbuka, sisi **Centre** memotong belahan di sepanjang garis larian itu: alur potongan membakar kedua-dua sisi dan tiada sisi yang dikekalkan. Larikan kemasan juga berfungsi pada larian terbuka. Setiap larikan kemasan masuk semula dari ruang kosong di luar bahan pada hujung permulaan larian. Larikan kemasan songsang pada larian terbuka ditolak dengan mesej yang menyebut namanya.

**Tirus.** **Taper angle** yang positif melebarkan profil ke arah bawah dari satah atas; nilai negatif menyempitkannya. Mesin mesti menyatakan tirus maksimum. Penetapan tirus bukan sifar ditolak semasa Apply jika `edm.max_taper_deg` tiada, sudut itu melebihinya, atau mesin U/V tidak mempunyai satah pemandu. Mesin U/V menggunakan geometri pemandunya. Sebaliknya, pengawal yang menggunakan kata sudut memerlukan arah sudut positif dan peraturan selekoh yang dinyatakan dengan jelas dalam `edm.taper_angle`, serta kod tirus. CamCraft memodelkan peraturan selekoh `mitre` dan `cone`. Gerakan masuk kon yang bertemu dengan selekoh ditolak; alihkan lubang permulaan. Pengawal yang menggunakan kata sudut tidak boleh memotong profil atas dan bawah yang berbeza.

**Profil 4 paksi.** Pilih satu profil atas pada satah atas dan satu profil bawah pada satah bawah. Pilih pemadanan titik mengikut panjang lengkok atau **By sync points**, dan tetapkan **Twist tolerance**. Pasangan segerak boleh ditaip atau dikumpulkan dengan **Pick sync points in the viewport**: klik bucu pada profil atas, kemudian bucu pada profil bawah. **Apply** menyimpan pasangan itu. Bentuk kipas boleh menahan satu titik hujung tidak bergerak sementara titik hujung yang satu lagi bergerak merentasi suatu jarak. Urutan pasangan yang bersilang, garis lurus penghubung profil atas dan bawah (ruling) yang sama tepat dan satu pusingan penuh yang kabur pada satu titik hujung ditolak. Larian terbuka yang berasingan tidak dicantumkan menjadi profil; pilih satu muka atau satu rantaian tepi tertutup.

Di tempat kedua-dua profil berpusing bertentangan antara satu sama lain, dawai lurus tidak boleh terletak dalam permukaan di antara profil itu: dawai menjauhinya sehingga sebanyak toleransi piuhan. **Stand off** menentukan di mana. **Only where the surface twists** (lalai) memotong setiap bahagian lurus mengikut saiz dan menjauhkan dawai di tempat piuhan sahaja. **The same all round** menjauhkan setiap bahagian sejauh yang diperlukan oleh bahagian yang paling teruk. Piuhan yang memerlukan lebih daripada toleransi ditolak di tempat ia berada.

**Verify tolerance.** Pemeriksaan sebelum pascapemprosesan membaca faset model. Faset model loft berada di luar permukaan sebenarnya sehingga sebanyak toleransi perentas yang digunakan semasa model itu difasetkan, jadi potongan 4 paksi yang betul boleh dibaca sebagai pemotongan yang termasuk ke dalam bahagian sebanyak beberapa mikron. Nyatakan toleransi itu sebagai **Verify tolerance** bagi potongan tersebut: pemeriksaan kemudian membenarkan alur potongan masuk ke dalam faset sebanyak itu dan tidak lebih, dan laporan menyatakan bacaan paling dalam yang diluluskannya. 0 (lalai) memeriksa faset seperti sedia ada. Pemotongan yang termasuk ke dalam bahagian sentiasa ditolak dengan bacaan paling dalam pada mana-mana ketinggian, supaya anda dapat melihat sama ada toleransi model menjelaskannya. Nilai itu mestilah kurang daripada ofset alur potongan dan tidak melebihi 0.25 mm.

Potongan dengan **Taper angle** dinilai mengikut jaminan perentas pengimport sendiri, iaitu 0.005 mm. Model yang diimport pada ketepatan yang dikurangkan tidak sekali-kali melebarkan toleransi itu: model yang kasar menjadikan pemeriksaan lebih ketat, bukan lebih longgar. Model yang ketepatannya tidak diketahui oleh CamCraft (projek yang disimpan sebelum CamCraft merekodkan ketepatan jejaring) ditolak dengan mesej yang menamakan model itu; import semula model itu supaya pemeriksaan mempunyai ketepatan yang diketahui.

**Selekoh dalam.** Pada **Geometry**, **Sharp inside corners at the wire radius** dimatikan secara lalai: selekoh, lurah atau leher yang tidak dapat dicapai oleh alur potongan ditolak. Hidupkannya hanya apabila jejari selekoh dawai itu sendiri boleh diterima. Laluan mengekalkan jejari dawai + sela bunga api pada selekoh dalam yang tajam, dan notanya menyatakan baki bahan tidak terpotong yang paling teruk serta lokasinya. Contohnya, dawai 0.25 mm dengan sela bunga api 0.02 mm meninggalkan jejari selekoh 0.145 mm. Had yang dibenarkan ini menerima selekoh tajam 60 darjah atau lebih; ini tidak bermaksud bahawa semua lurah sempit atau selekoh bersudut lancip (acute) diterima. Penolakan yang menyatakan "even with sharp inside corners stated" (walaupun selekoh dalam yang tajam dinyatakan) bermaksud baki yang tertinggal melebihi jejari dawai + sela itu. Buka selekoh sekurang-kurangnya kepada 60 darjah, bulatkannya dalam model, atau pilih set tetapan dengan dawai yang lebih halus.

Nota itu juga menyebut takuk yang sempit: takuk atau lurah cetek yang lebih sempit daripada dua kali (jejari dawai + sela bunga api) kekal tidak dipotong, dan nota itu menyatakannya bersama lebar tersebut. Dengan laluan kemasan, nota itu memberikan apa yang ditinggalkan oleh laluan terakhir, kerana tiada laluan yang berada lebih dekat dengan profil daripada laluan terakhir; nota itu berakhir dengan "(after the last pass, skim N)" dan menggantikan nota larikan kasar.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Lekapkan **AGIECUT Classic 2S (template)** dan konfigurasikannya untuk mesin yang dipasang. Dalam tetapan **EDM** mesin, tambahkan set tetapan larikan kasar `AGIE_QN2` untuk keluli acuan kerja sejuk (bahan 0001) dan dawai Berco Cut 0.25 mm. Tetapkan sela pratonton kepada 0.005 mm. Gunakan bahan kerja segi empat tepat yang berada dalam rentang XY 350 × 250 mm, dengan titik asal kerja pertama yang tidak diputar pada bahagian atas bahan kerja. Sela pratonton menentukan kedudukan dawai dalam CamCraft. Pengawal menggunakan teknologinya sendiri untuk mengofset kontur nominal bagi pemotongan.

Janakan **Wire Contour** menegak dan pilih **Agie Wire EDM (AgieVision)** dalam **Post**. Pilih **One program** dan direktori kerja baharu. Tetapkan **Separation cut length (mm)** kepada 1.0 untuk pemotongan tertutup dan 0 untuk pemotongan putus terbuka. Kerja itu dibuka dengan sifar langkah hakisan. Simpan fail ISO, SBR dan SBL bersama-sama. Semak kualiti berkesan dan tetapkan teknologi TECCUT yang sepadan pada pengawal. Periksa datum sebenar, jarak gerakan paksi dan ofset dalam FORMALCHECK dan GRAFICHECK sebelum memotong. Periksa pemisahan dan sokongan bagi setiap kepingan yang terlepas pada pemotongan tertutup.

### Ketebalan bahan kerja dan ofset QN2

Untuk penebuk yang dimodelkan, QN2 menerima ketebalan bahan kerja terukur di bawah. Dai, pemotongan putus lurus, kumpulan dua penebuk dan penebuk lengkok DXF masing-masing memerlukan bahan kerja 20 mm. Dimensi dalam jadual adalah dalam milimeter.

| Ketebalan stok | Larikan kasar | Pangkasan 1 | Pangkasan 2 | Pangkasan 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft menggunakan ofset larikan kasar terukur bagi ketebalan yang dipilih untuk memeriksa bucu. Jidar muka lurus merangkumi jejari dawai dan dibundarkan ke atas kepada 0.4 mm pada ketebalan ini. Bucu luar yang tajam boleh memerlukan lebih banyak ruang. Pascapemproses menolak ketebalan di luar jadual.

### Penebuk dimodelkan dengan bucu dalam

Gunakan satu pepejal tertutup yang menegak dengan hujung rata pada satah bahan kerja. Pilih penebuk yang lengkap dan tetapkan **Side** kepada **Punch**. Sahkan **Freed piece captured**. Letakkan lubang pemasukan dawai 2 mm sepenuhnya dalam bahagian buangan di dalam bahan kerja. Laluan masuk (lead) serenjang memerlukan sekurang-kurangnya 3 mm dari lubang dan sekurang-kurangnya 3 mm muka lurus pada setiap sisi kemasukan.

Takuk ke dalam boleh lulus jika ofset larikan kasar mencapai setiap bucu nominal dalam lingkungan 0.002 mm. CamCraft juga memeriksa bahawa setiap segmen boleh muat dengan sambungan bucunya dan bahawa sapuan dawai tidak menyentuh muka yang tidak bersebelahan. CamCraft menolak takuk yang terlalu ketat atau penebuk tanpa laluan masuk yang tidak terhalang dari muka luar.

### Bukaan tembus cembung

Pada **Geometry**, pilih keseluruhan bibir atas satu bukaan tembus cembung dalam plat menegak 20 mm dan tetapkan **Side** kepada **Die**. Sahkan **Freed piece captured** apabila persediaan menahan cebisan buangan (slug). CamCraft memeriksa bibir yang dipilih terhadap bukaan setinggi penuh dan menolak dasar lubang buta, bibir yang tidak lengkap atau tepi luar plat.

Letakkan keseluruhan lubang pemasukan dawai 2 mm di dalam bukaan. Laluan masuk (lead) mesti sampai ke dinding lurus dari dalam bukaan dan tidak menyentuh dinding yang lain. CamCraft memeriksa plat yang dikekalkan dan jangkauan bucu dengan ofset larikan kasar 0.245 mm. Bucu bersudut tepat gagal dalam pemeriksaan jangkauan. Kerja itu menyatakan sisi dai, jadi pengawal mengofset ke arah dalam bukaan.

### Pemotongan putus terbuka yang lurus

Pada **Geometry**, pilih satu tepi lurus yang selari dengan X atau Y pada pepejal dikekalkan setinggi penuh yang mencapai muka bertentangan bahan kerja 20 mm. Pilih **Left** atau **Right** untuk meletakkan alur potong (kerf) pada sisi buangan dan nyahtanda **Start hole stated**. Tetapkan **Run-out clearance** kepada paling banyak 3.6 mm.

Dalam **Passes**, sahkan **Both pieces clamped through all passes** dan **Stock centered in installed XY travel**. Pascapemproses memanjangkan pemotongan sejauh 4 mm ke dalam ruang kosong pada setiap hujung dan meletakkan titik masuk dan titik keluar yang berasingan 3 mm ke arah sisi buangan. Ia memeriksa bucu bahan kerja dan jarak gerakan paksi dengan ofset larikan kasar dan jejari dawai. Persediaan merekodkan sisi yang dipilih dan dua titik hujung di ruang kosong, dengan pemisahan sifar.

### Dua penebuk dalam satu kerja

Gunakan dua operasi **Wire Contour** pada bahan kerja 20 mm dan persediaan yang sama. Pilih penebuk lengkap yang berbeza bagi setiap operasi. Gunakan dawai dan set tetapan QN2 yang sama. Nyatakan lubang pemasukan dawai dan sahkan bahawa kepingan yang terlepas ditahan bagi setiap penebuk. Kawasan pemotongan mesti mempunyai sela yang jelas sepanjang X atau Y. Setiap kawasan merangkumi penebuk, lubang dan laluan masuknya (lead), bucu larikan kasar yang paling jauh dan jejari dawai. CamCraft menolak keseluruhan kerja jika kawasan-kawasan itu tidak dapat dipisahkan sepanjang mana-mana satu paksi.

Gunakan nama kerja sehingga tujuh huruf besar atau digit, bermula dengan huruf. Kerja itu mempunyai dua objek ISO, satu SBR dan satu SBL. Tetapkan teknologi dan periksa urutan pelepasan bagi setiap kerja (work) pada pengawal.

### Penebuk bulatan atau litar lumba (racetrack) DXF

Import fail DXF, letakkannya pada bahagian atas bahan kerja dan pilih satu rantaian tertutup dalam **Geometry** untuk **Punch** menegak yang ditahan. Gunakan bahan kerja 20 mm dan QN2. Bulatan memerlukan jejari 6 hingga 15 mm dan laluan masuk (lead) jejarian yang mengufuk atau menegak. Bentuk litar lumba (racetrack) memerlukan dua separuh bulatan tangen yang sama dan dua sisi lurus yang selari dengan X atau Y, setiap satu sekurang-kurangnya 6 mm panjang. Letakkan lubang sekurang-kurangnya 3 mm dari profil dan masuki bentuk litar lumba melalui sisi lurus dengan sekurang-kurangnya 3 mm dinding lurus pada setiap sisi kemasukan.

Pascapemproses memerlukan pusat, jejari dan titik hujung berada pada grid ISO lima tempat perpuluhan. Ia memeriksa bahawa pemotongan larikan kasar tidak menyentuh bahagian lain lukisan dan kekal di dalam bahan kerja. Pratonton menggunakan poligon di sekeliling lengkok. Objek ISO AgieVision menulis lengkok `G03` nominal lawan arah jam dengan pusat `I` dan `J` secara tokokan.

### Minta CCB035 untuk satu penebuk

Untuk satu penebuk poligon tertutup pada keluli 20 mm dengan dawai Berco Cut 0.25 mm, tambahkan set tetapan larikan kasar `AGIE_BERCO_RA035` dengan sela pratonton 0.005 mm yang sama dan pilihnya dalam **Passes**. Kerja itu meminta **CCB035** dengan Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm dan pilihan kelajuan didayakan. Ia dibuka dengan sifar langkah hakisan. Ketebalan lain, bukaan dai, pemotongan putus terbuka, kumpulan penebuk dan penebuk lengkok DXF ditolak dengan set tetapan ini.

Sebelum menetapkan teknologi, periksa bahawa TECCUT menunjukkan `TYPE:VS` dan telah memilih `estbca25nsn060b035020` terlebih dahulu. Periksa lima ofset mengikut urutan: 0.234, 0.189, 0.154, 0.139 dan 0.129 mm. CamCraft menggunakan ofset pertama untuk pemeriksaan kelegaan larikan kasarnya. Berhenti jika teknologi atau ofset berbeza. Ra 0.35 µm ialah kemasan permukaan yang diminta.

### Minta Cobra Cut D 0.25 mm untuk satu penebuk 40 mm (pemotongan dawai)

Untuk satu penebuk poligon tertutup pada keluli 40 mm dengan dawai Cobra Cut D 0.25 mm, tambahkan set tetapan larikan kasar `AGIE_COBRA_RA030` (kualiti **CCD030**, Ra 0.30 µm, 4 laluan) atau `AGIE_COBRA_RA070` (kualiti **CCD070**, Ra 0.70 µm, 3 laluan) dengan sela pratonton 0.005 mm yang sama. Kedua-dua kepingan (piece) dan kerja (work) menetapkan dawai Cobra. Periksa ofset mengikut urutan: 0.250, 0.170, 0.145 dan 0.135 mm untuk CCD030; 0.245, 0.165 dan 0.140 mm untuk CCD070. Ketebalan lain, bukaan dai, pemotongan putus terbuka, kumpulan penebuk dan penebuk lengkok DXF ditolak dengan set tetapan ini.

### Pemeriksaan nominal Classic Cut 2S

Gunakan **Setup → Post → Agie nominal inspection** untuk mencipta persediaan pemeriksaan daripada satu bukaan DXF tertutup. Gunakan bahan kerja rujukan 10 mm dengan sifar Z kerja pada bahagian atasnya dan mata alat dawai 0.25 mm. Nyatakan pusat lubang pemasukan dawai 3 mm yang muat sepenuhnya di dalam bukaan. Pilih operasi yang disimpan dan gunakan **Export Agie inspection setup**.

Eksport AgieVision membawa geometri nominal dan sifar langkah kerja. Gunakannya untuk memeriksa geometri pada pengawal. Lihat [prosedur eksport pemeriksaan](@/guide/automate/mcp.md#agie-nominal-inspection) untuk arahan CLI dan MCP serta mesej semakan pengawal.

## Penolakan Wire Contour

Semasa **Apply** atau penciptaan, berkenaan set tetapan:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (Wire Contour memerlukan mesin EDM dawai yang dilekapkan pada persediaannya - set tetapan EDM mesin menyatakan diameter dawai dan sela bunga api);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (Wire Contour tidak menamakan set tetapan EDM) - pilih satu pada tab Passes; "it states none - add edm.conditions to the machine file" bermaksud fail data kinematik dan had mesin tidak menyenaraikan sebarang set tetapan;
- "machine ... states no EDM condition \"...\" (it states ...)" - id itu tiada dalam fail data kinematik dan had mesin;
- "machine ...: EDM condition \"...\" states no gap" (atau "no wire_diameter") - tambahkan nombor yang tiada itu pada set tetapan tersebut.

Semasa **Generate**, berkenaan geometri dan lubang permulaan (setiap satu bermula dengan "wire contour:"):

- "no profile to cut" (tiada profil untuk pemotongan);
- Profil terbuka dengan sisi Die atau Punch: gunakan Left atau Right untuk pemotongan terbuka yang disokong. Berbilang profil tertutup memerlukan operasi dan permulaan yang berasingan.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profil bersilang dengan dirinya sendiri - laluan dawai tidak boleh merentasi alur potongnya sendiri);
- Profil tanpa luas, atau leher, lurah atau bucu dalam yang lebih ketat daripada yang dibenarkan oleh alur potong (kerf): betulkan profil atau gunakan set tetapan dawai yang lebih halus.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (tiada lubang permulaan dinyatakan - pemotongan profil tertutup bermula dari titik penyelitan dawai; dawai tidak boleh diselitkan menerusi bahan pejal) - tandakan **Start hole stated** dan berikan X dan Y;
- Lubang permulaan berada pada laluan atau dalam jarak ofset kerfnya: alihkan lubang itu lebih jauh daripada profil. Untuk die, dawai diselitkan di dalam slug (sisa potongan); untuk punch, dawai diselitkan di luar bahagian yang disimpan.
- "the workpiece's bottom (...) does not stand below its top (...)" (bahagian bawah benda kerja tidak berada di bawah bahagian atasnya).

Mesej yang menyebut sesuatu tempat boleh diklik untuk membingkaikan tempat itu dalam paparan. Untuk mesej lain, lihat [Penyelesaian masalah](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## EDM benam

EDM sinker (die-sink) membakar rongga dengan menyuap elektrod berbentuk ke bawah sepanjang Z ke dalam bahan kerja; muka elektrod disalin ke dalam bahagian, lebih besar sebanyak satu sela bunga api. CamCraft menyediakan dua jenis sinker: **Sinker Burn**, iaitu terjunan hingga kedalaman (dengan orbit pilihan di dasar), dan **Sinker Side Burn**, iaitu terjunan yang sama diikuti satu gerakan sisi yang menolak satu dinding ke luar.

**Mesin EDM sinker.** Kedua-dua jenis memerlukan persediaan yang fail mesinnya mengisytiharkan jenis `sinker_edm`, dan fail itu mesti menyatakan paksi Z ("Z axis: required for a sinker EDM machine"). Tiada fail mesin sinker disertakan. Kumpulan reben **Sinker EDM** hanya dipaparkan apabila mesin sedemikian dipasang. Pada mana-mana mesin lain, operasi itu ditolak ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), dan EDM sinker tidak menerima kerja pengisaran, melarik, plasma atau dawai.

**Elektrod ialah mata alat pustaka.** Berbeza daripada dawai, elektrod ialah mata alat jenis **Sinker electrode** dalam pustaka mata alat. Mukanya boleh berupa blok segi empat tepat bersudut tajam atau garis bentuk tertutup yang diekstrud sepanjang Z. Perintah MCP `electrode_from_faces` menerbitkan elektrod daripada muka rongga, termasuk poket dengan sudut yang dibundarkan, bentuk L dan segi empat tepat yang diputar. Gunakan `list_features` untuk mengenal pasti dasar yang rata mendatar dan setiap dinding menegak yang satah. Berikan pilihan tersebut, `undersize` atau id `condition` mesin (bukan kedua-duanya), `stub` pemegang mata alat dan ofset `pickup`. Jejari `orbit` pilihan juga mengecilkan garis bentuk elektrod. Semakan pembakaran menggunakan sela bunga api set tetapan itu pada muka yang diterbitkan. Pada halaman mata alat:

| Medan mata alat | Maksud |
|---|---|
| Saiz X elektrod | saiz muka pembakaran sepanjang X |
| Saiz Y elektrod | saiz muka pembakaran sepanjang Y |
| Panjang bahagian pemotong | panjang elektrod di bawah pemegang mata alat: kedalaman maksimum yang boleh dibakarnya tanpa membenamkan pemegang mata alatnya |
| Panjang batang | ofset pickup, dari muka atas elektrod ke atas hingga ke pickup yang digunakan oleh pengawal sebagai titik ukurannya |

Bagi elektrod jasad, X dan Y ialah jangkauan luar garis bentuk. Projek dan pustaka mata alat menyimpan garis bentuk itu; mengubah saiz tanpa garis bentuk yang sepadan akan ditolak. Pratonton mata alat kekal berbentuk segi empat tepat, jadi ia tidak menunjukkan keratan sebenar jasad itu.

Elektrod tidak memutarkan pengumpar, jadi rpmnya ialah 0 dan ia tidak mempunyai jejari selekoh. Mata alat itu ditolak apabila datanya menyatakan sebaliknya:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (elektrod sinker tidak memutarkan pengumpar - rpmnya mesti sifar);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (elektrod sinker menyatakan saiz Y dalam lebarnya; diameternya ialah saiz X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (muka elektrod sinker bersudut tajam - jejari selekoh tidak dimodelkan).

Operasi sinker hanya memasang elektrod sinker, dan tiada jenis lain yang memasangnya: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (tiada elektrod sinker dalam mata alat - operasi Sinker Burn melakukan pemotongan dengannya; tambahkannya ke pustaka mata alat), atau "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (operasi Sinker Burn melakukan pemotongan dengan elektrod sinker).

**Set tetapan.** Fail mesin menyenaraikan set tetapannya di bawah `edm.conditions`, seperti bagi EDM dawai. Set tetapan sinker menyatakan `gap` (sela bunga api bagi setiap sisi, melebihi 0 dan paling banyak 0.5 mm) dan boleh menyatakan `undersize` (pengecilan saiz elektrod bagi setiap sisi yang dikehendakinya, paling banyak 1 mm, tidak lebih kecil daripada sela); ia tidak sekali-kali menyatakan `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Pembakaran hanya membaca sela itu: hujung elektrod berhenti sejauh itu di atas dasar pembakaran.

**Orbit.** Sinker Burn boleh membuat orbit di dasar. Fail mesin menyatakan corak yang ditawarkan oleh pengawalnya, di bawah `edm.orbits` (setiap satu `kind` - `circular`, `vector` atau `planetary` - dan `word` pengawal itu sendiri untuknya), serta jejari orbit terbesar yang dibenarkannya, `edm.max_orbit_radius`. Kedua-duanya tidak diandaikan: mesin yang tidak menyenaraikan orbit tidak menerima sebarang orbit, dan mesin yang tidak menyatakan nilai maksimum juga tidak menerimanya.

**Pascapemprosesan.** Pascapemproses "Sinker EDM (ISO)" melayani EDM sinker, dan hanya ia yang berbuat demikian: mana-mana pascapemproses lain berhenti dengan "... does not serve ..., a sinker EDM machine". Ia menulis sendiri perkataan gerakan dan mengambil setiap kod EDM daripada `edm.codes` dalam fail mesin - perkataan unit (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, secara pilihan `{f}`) dan `end`. Kod yang tidak dinyatakan oleh mesin menghentikan pascapemproses, dan nama kod itu disebut. Ia menulis Sinker Burn yang lurus dan hantaran sisi sejajar paksi bagi Sinker Side Burn. Hantaran sisi mesti mengekalkan Z yang malar dan kadar suapan yang positif. Mesin mesti menyediakan `edm.codes.side` dengan `{x}`, `{y}`, `{z}` dan `{f}`. Gerakan sisi yang lebih kecil daripada resolusi atur cara ditolak. Set tetapan yang tidak disenaraikan dalam `edm.conditions` mesin akan ditolak, dan sebarang orbit juga ditolak; mesej menyebut nama perkara yang ditolak itu. Belum diuji pada pengawal EDM sebenar.

**Pengesahan.** Keputusan semakan atur cara melakukan pemotongan pada stok dengan muka elektrod, yang dibesarkan sebanyak sela bunga api, pada setiap gerakan. Elektrod jasad menggunakan garis bentuk sebenarnya; elektrod segi empat tepat menggunakan kotaknya. Paparan stok belum melukis elektrod sinker dan menyatakannya: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (paparan stok belum mempunyai atom elektrod sinker - keputusan semakan atur cara menilai pembakaran).

## Sinker Burn

<!-- catalog:examples:start -->
**Kes contoh**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Pandangan sisi elektrod yang membuat terjunan ke dalam rongga dan ditarik balik.](../../../operation-paths.svg#SinkerBurn)

**Kegunaan:** membakar rongga mengikut bentuk muka elektrod, terus ke bawah sepanjang Z. Elektrod bergerak pantas ke satah hampiran di atas titik pembakaran, membuat hantaran ke bawah hingga kedalaman pembakaran (hujungnya satu sela bunga api di atas dasar pembakaran), secara pilihan membuat orbit di situ untuk membuka rongga ke sisi, lalu bergerak pantas naik semula. Pilih operasi ini untuk rongga buta, rusuk atau butiran yang tidak dapat dicapai oleh mata alat pengisaran; satu operasi ialah satu terjunan pada satu titik.

**Pilihan:** titik pembakaran ditaip sebagai X dan Y; ia ialah pusat muka elektrod. Orbit juga mempunyai baris pilihan **Orbit start stated** dan **Orbit exit stated** dengan koordinat X dan Y yang ditaip. Sinker Side Burn mempunyai baris **Side move start stated** dan **Side move exit stated**. Ini ialah titik yang ditaip, bukan pilihan pada port pandangan. Terjunan lurus tanpa orbit tidak menerima titik mula atau titik keluar.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Bakar pada X / Bakar pada Y | 0 / 0 |
| Geometri | Set tetapan EDM | (kosong) - taip id set tetapan mesin |
| Ketinggian | Satah hampiran | satah kelegaan draf |
| Ketinggian | Bahagian atas bahan kerja | bahagian atas model |
| Ketinggian | Datum dasar rongga | bahagian bawah model |
| Laluan | Kedalaman dari | Bahagian atas bahan kerja (kedalaman ke bawah); atau Dasar rongga (jarak undur ke atas); atau Hujung elektrod (ke bawah dari hampiran) |
| Laluan | Kedalaman | 5 mm |
| Laluan | Orbit | Tiada (terjunan biasa); atau Bulat, Vektor, Planet |
| Laluan | Jejari orbit | 0.1 mm apabila sesuatu corak dipilih buat kali pertama |
| Laluan | Vektor (Vektor sahaja) | 4, daripada 1 hingga 72 |
| Laluan | Pusingan (Planet sahaja) | 1, daripada 1 hingga 20 |
| Kadar suapan | Hantaran servo | 50 mm/min |

Tiada tab Lead in / Lead out: elektrod masuk terus ke bawah.

**Kedalaman.** Kedalaman dibaca daripada datum yang anda pilih: ke bawah dari bahagian atas bahan kerja, ke atas dari datum dasar rongga (jarak undur ditinggalkan di atasnya; 0 membakar tepat hingga ke datum itu), atau ke bawah dari satah hampiran. Mana-mana yang anda pilih, dasar pembakaran tidak boleh melepasi datum dasar rongga atau titik terendah model, dan ia mesti berada di bawah bahagian atas bahan kerja.

**Orbit.** Orbit bulat bergerak satu pusingan mengelilingi bulatan berjejari orbit di dasar pembakaran; orbit vektor bergerak keluar dan kembali sepanjang bilangan arah yang diberikan, yang dijarakkan sama rata; orbit planet berpusar melingkar ke luar sebanyak bilangan pusingan yang diberikan, kemudian melalui bulatan itu. Setiap satu kembali ke pusat sebelum tarik balik. Corak itu mesti salah satu yang disenaraikan oleh mesin dan jejarinya mesti dalam had maksimum mesin.

Nota pada laluan alat yang dijana memberikan kedalaman dan datum, dasar pembakaran dan Z hujung, sela bunga api dan datum dasar rongga, serta corak, jejari dan bilangan gerakan orbit.

**Penentuan saiz larikan kasar dan kemasan.** **Electrode pass** memilih Single electrode, Rough (saiz dikecilkan) atau Finish (ikut saiz). Rough dan Finish juga menyatakan **Finished cavity X/Y**. Pengecilan saiz dalam set tetapan menentukan saiz elektrod. Semakan saiz merangkumi dua kali jumlah sela bunga api dan jejari orbit XY. Larikan kasar mesti kekal di dalam rongga siap; larikan kemasan akhir mesti mencapai saiznya. Jarak hujung elektrod dari dasar ialah pengecilan saiz tolak jejari orbit. Orbit vektor untuk larikan kemasan akhir memerlukan bilangan arah yang boleh dibahagi dengan empat supaya dapat mencapai keempat-empat dinding. Orbit yang membakar berlebihan atau menyebabkan larikan kemasan akhir tidak cukup saiz akan ditolak.

**Lapisan dan haus.** **Layer step** boleh membahagikan terjunan kepada beberapa lapisan. **Measured wear** dan **Measured over** menyatakan panjang yang hilang berbanding kedalaman yang dibakar. Kedua-dua nilai diperlukan bersama. Haus yang diukur diutamakan berbanding kadar haus set tetapan EDM; tanpa kedua-duanya, pembakaran itu tidak dipampas. Nota laluan alat menyatakan kadar, langkah lapisan, hujung terdalam yang diperintahkan dan baki panjang elektrod. Pampasan masih mematuhi semakan dasar dan semakan panjang elektrod.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Kes contoh**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Pandangan sisi elektrod yang terjun, bergerak ke arah satu dinding dan kembali.](../../../operation-paths.svg#SinkerSideBurn)

**Untuk:** menggerakkan satu dinding rongga yang telah dibakar ke arah luar sebanyak sedikit, selepas terjunan. Elektrod terjun seperti dalam Sinker Burn, kemudian bergerak dengan kadar suapan ke sisi di sepanjang satu paksi sebanyak jumlah yang anda nyatakan, kembali ke pusat, dan naik dengan pergerakan pantas. Pilih operasi ini untuk membuat kemasan atau menetapkan saiz satu sisi rongga dengan elektrod yang dibuat kurang saiz; untuk pembesaran yang sekata pada setiap sisi, gunakan orbit pada Sinker Burn sebagai gantinya.

Tab Geometry, Heights dan Feeds, serta **Depth from** dan **Depth** pada Passes, adalah sama seperti milik Sinker Burn, dengan nilai lalai yang sama. Sebagai ganti orbit, Passes mempunyai:

| Tab | Tetapan | Lalai |
|---|---|---|
| Laluan | Dinding yang dibakar | Dinding +X; atau dinding -X, dinding +Y, dinding -Y |
| Laluan | Dinding bergerak sebanyak | 0.1 mm |
| Laluan | Kekurangan saiz elektrod | 0.2 mm (setiap sisi) |

**Had yang dibenarkan.** Elektrod lebih kecil daripada rongga siap sebanyak kekurangan saiznya pada setiap sisi; sela bunga api sudah menggunakan sebahagian daripadanya. Oleh itu, dinding boleh bergerak paling banyak sebanyak kekurangan saiz tolak sela bunga api set tetapan EDM itu. Gerakan yang lebih besar akan membakar masuk ke dalam bahagian dan ditolak dengan mesej yang menyebutnya; ia tidak sekali-kali dipendekkan untuk anda. Nombor permulaan ialah draf untuk anda sunting, bukan nilai untuk mesin anda.

Nota laluan alat yang dijana memberikan gerakan dan dindingnya, Z pembakaran dan Z hujung, kekurangan saiz, sela bunga api dan baki had gerakan yang dibenarkan.

Side Burn juga menawarkan **Layer step**, **Measured wear** dan **Measured over**. Hanya haus paksi yang diukur digunakan; kadar haus set tetapan EDM sahaja tidak memampas pembakaran sisi. Gerakan sisi dan gerakan kembali dijalankan pada kedudukan hujung terakhir yang telah dipampas. Haus sisi tidak memanjangkan gerakan sisi.

## Penolakan Sinker

Pada **Apply** atau semasa penciptaan, nombor pembakaran sisi (setiap mesej bermula dengan "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (jumlah sisi itu tidak menggerakkan sebarang dinding - nyatakan jumlah yang positif dan terhingga);
- "an electrode undersize of ... per side is not a finite, non-negative number" (kekurangan saiz elektrod setiap sisi itu bukan nombor terhingga yang tidak negatif);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (gerakan sisi itu membakar masuk ke dalam bahagian - ia melebihi kekurangan saiz elektrod setiap sisi);
- sebaik sahaja set tetapan EDM dinamakan, juga penolakan mengenai set tetapan dan had gerakan yang disenaraikan di bawah Generate di bawah.

Pada **Generate**, mengenai mesin dan set tetapan EDM (mesej untuk pembakaran sisi menyebut "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (Sinker Burn membakar pada mesin EDM jenis sinker; mesin dalam persediaan ini ialah jenis lain);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn tidak menamakan set tetapan EDM - namakan salah satu set tetapan mesin itu; sela bunga apinya menentukan kedudukan elektrod) - taipkan satu pada tab Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (mesin itu tidak menyatakan seksyen EDM, jadi tiada set tetapan tersebut) - tambahkan seksyen `edm` dengan `conditions` pada fail mesin;
- "machine ... states no EDM condition \"...\"" (mesin itu tidak menyatakan set tetapan EDM tersebut) - id itu tiada dalam fail mesin;
- "machine ...: EDM condition \"...\" states no gap" (set tetapan EDM itu tidak menyatakan sela) - tambahkan sela pada set tetapan tersebut.

Mengenai orbit (Sinker Burn sahaja):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (mesin itu tidak menyenaraikan orbit tersebut - bakar tanpa orbit, atau pilih corak yang ditawarkan oleh mesin);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (mesin itu tidak menyatakan jejari orbit maksimum - orbit tidak dapat disemak terhadapnya);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (jejari orbit itu melebihi jejari orbit maksimum mesin);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (orbit dengan jejari itu tidak menggerakkan apa-apa - nyatakan jejari yang positif).

Mengenai kedalaman dan elektrod (setiap mesej bermula dengan "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (kedalaman itu tidak membakar apa-apa - nyatakan kedalaman yang positif);
- "the servo feed ... must be positive" (kadar suapan servo mesti positif);
- "the cavity floor datum (...) stands above the work top (...)" (datum dasar rongga berada di atas bahagian atas bahan kerja);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (kedalaman itu melepasi datum dasar rongga) - bakar kurang dalam, atau turunkan datum jika rongga itu benar-benar lebih dalam;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (kedalaman itu melepasi dasar model);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (dasar pembakaran tidak memasuki bahan kerja);
- "the approach plane Z ... must stand above the work top Z ..." (satah hampiran mesti berada di atas bahagian atas bahan kerja) - naikkan satah hampiran pada tab Heights;
- Sela bunga api sebesar kedalaman pembakaran: bakar lebih dalam atau pilih sela yang lebih kecil supaya elektrod memasuki bahan kerja.
- Pembakaran yang lebih dalam daripada panjang elektrod: gunakan elektrod yang lebih panjang atau bakar kurang dalam supaya pemegang alat kekal di atas bahan kerja.

Mengenai had gerakan yang dibenarkan bagi pembakaran sisi (setiap mesej bermula dengan "sinker side burn:"):

- Sela yang lebih besar daripada kekurangan saiz elektrod: pilih set tetapan EDM yang selanya muat dalam kekurangan saiz itu.
- Gerakan yang lebih besar daripada kekurangan saiz tolak sela: gerakkan dinding kurang jauh atau gunakan elektrod dengan kekurangan saiz yang lebih besar.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (Sinker Side Burn bergerak di sepanjang satu paksi - ia tidak menerima orbit; gunakan Sinker Burn untuk orbit).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
