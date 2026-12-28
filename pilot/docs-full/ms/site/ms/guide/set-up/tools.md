+++
title = "Mata alat dan pustaka mata alat"
description = "Cipta mata alat, tetapkan pemegang alat dan nombor mata alat, dan saling tukar pustaka mata alat CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

<a id="create-and-edit-a-tool"></a>

## Cipta dan edit mata alat

Buka {{ <icon name="tools" /> }} **Tools** di sebelah kiri reben. Pilih **New...**, kemudian **New tool…**, berikan mata alat itu nama yang unik, dan pilih jenisnya. Masukkan nilai pemotong, alur pemotong (flute), batang, pemegang mata alat, kelajuan dan kadar suapannya. Pilih **Add tool** untuk menyimpannya.

**Tools** membuka tetingkap **Tool library** yang berasingan, bukan anak tetingkap dok. Anda boleh membiarkannya terbuka di sebelah port pandangan sementara Properties menunjukkan subjek lain. Tab dok Tool library yang lama sudah tiada. **View > Tool library…** juga membuka tetingkap ini. Pada **Cutting tools**, pilih **Document** untuk mata alat bagi kerja itu atau **Catalog** untuk mata alat terbina dalam. Penapis jenis dan nama mata alat digunakan pada kedua-dua sumber. **My library** menunjukkan komponen mata alat anda sendiri (lihat [Komponen dan tindanan mata alat](#tool-components-and-stacks)).

Tetingkap ini mempunyai satu pengepala dan satu pengaki pada setiap halaman. Pengepala mengandungi jalan kembali, nama halaman, serta tab **Cutting tools** (mata alat) dan **Holders** (pemegang mata alat). Pengaki menunjukkan petunjuk dan butang halaman: **Close** pada senarai, atau **Duplicate**, **More**, **Revert** dan **Apply** pada mata alat yang terbuka. Mata alat baharu mempunyai **Cancel** dan **Add tool** di situ.

**Duplicate** dinyahaktifkan semasa editor menyimpan draf yang belum anda gunakan: medan mata alat, pilihan pemegang mata alat atau garis bentuk pemegang Custom, jasad yang diimport atau diletakkan semula, atau tindanan komponen yang berbeza daripada yang disimpan. Teks tuding menamakan setiap draf yang mempunyai perubahan belum digunakan. **Apply** menggunakan kesemuanya. Klik pada butang yang dinyahaktifkan tidak melakukan apa-apa dan draf dikekalkan. Selepas anda menggunakan draf itu, Duplicate berfungsi semula. **Export…** dan **Save to My tools** di bawah **More** menunggu atas sebab yang sama: kedua-duanya menulis mata alat yang disimpan, bukan nilai yang anda taip.

Senarai mata alat mempunyai satu baris pengepala dengan satu kotak carian, **Search tools**. Carian itu membaca nama, jenis, diameter, pemegang alat, nombor mata alat, nombor bahagian dan vendor. Pengepala menunjukkan "N of M tools" (N daripada M mata alat). Rel di sebelah kiri menunjukkan setiap kategori mata alat. Senarai ini mempunyai lajur **Recipes** dan lajur **in document**.

Klik kepala lajur untuk mengisih senarai: klik pertama mengisih dari A ke Z, klik seterusnya dari Z ke A, dan klik ketiga kembali kepada urutan asal senarai. Kepala lajur dari **T** hingga **Recipes** boleh mengisih; lajur lukisan dan lajur tanda tidak boleh. Pengisihan hanya mengubah paparan: ia tidak mengubah mana-mana mata alat dan tidak menambah apa-apa pada Undo.

Dalam senarai Document, lajur **Holder** menyatakan pemegang alat yang dimiliki oleh sesuatu mata alat:

| Pemegang alat | Mata alat itu mempunyai | Tolok |
|---|---|---|
| Nama, contohnya "BT40 ER32 x 115" | pemegang alat daripada pustaka | panjang tolok ditambah juntaian |
| **Drawn** | profil pemegang alat yang dilukis | **Unknown** |
| **Body** dan nama fail | jasad yang diimport | **Unknown**, atau sengkang bagi jasad mata alat larik |
| **Assembly** | tindanan komponen | sengkang: buka mata alat itu untuk melihat tindanannya |
| **No holder** | tiada pemegang alat | sengkang |

Profil yang dilukis dan jasad yang diimport tidak menyatakan panjang tolok, dan CamCraft tidak meneka panjang itu daripada garis bentuk. Tudingkan penuding pada sel Holder untuk melihat apa yang digunakan oleh semakan perlanggaran. Bagi mata alat pengisaran dengan **No holder**, semakan itu menggunakan silinder pemegang alat daripada dimensi mata alat, dan teks tersebut memberikan saiznya.

Untuk mengubah mata alat dokumen dalam tetingkap ini, pilihnya dalam senarai Document dan pilih **Edit...**. Mata alat itu mengambil seluruh tetingkap, dengan lukisannya di sebelah medan; **‹ List** kembali ke senarai. Medan-medan berada dalam bahagian **Tool**, **Geometry**, **Holder**, **Cutting data** dan **Details** (kumpulan bahan dan maklumat katalog). Ubah medan itu dan pilih **Apply**: nombor, pemegang mata alat dan nama ialah satu langkah buat asal. Jika salah satu daripadanya ditolak, tiada apa-apa disimpan dan setiap nilai yang ditaip kekal. Apabila anda meninggalkan mata alat melalui **‹ List**, halaman lain atau **Close**, perubahan anda turut digunakan. **Revert** membuangnya. Tetingkap itu menyimpan drafnya sendiri; menaip di situ tidak menulis ganti draf Properties yang berasingan. Memilih mata alat dalam tetingkap itu tidak menukar sasaran Properties.

Mata alat yang terbuka menunjukkan nama, nombor mata alat, alur pemotong (flute), sudut heliks, bahan mata alat dan pemotongan tengah. Ia juga menunjukkan juntaian dan panjang tolok yang diperoleh daripadanya. Semakan julat pengapitan memberitahu anda apabila batang berada di luar julat pengapitan pemegang mata alat. Juntaian mengikut panjang mata alat di luar pemegang mata alat (alur pemotong dan batang bersama-sama) sehingga anda menaip ukuran anda sendiri. Ia tidak boleh lebih panjang daripada panjang itu: halaman menyatakannya apabila mata alat yang lebih pendek memendekkannya. Paparan lalai ialah lukisan sisi mata alat mengikut skala.

Apabila anda menambah mata alat pada mesin yang mempunyai poket yang dikhaskan, tetingkap ini menunjukkan nombor mata alat seterusnya yang sama seperti yang diberikan oleh **Add tool**. Mesin yang semua poket kuarnya sedang digunakan akan mendapat penolakan yang menyatakan apa yang perlu dilakukan. Jika kelajuan mata alat berada di luar julat pengumpar mesin yang dipasang, tetingkap ini dan alat MCP `add_tool` memberikan amaran serta-merta. Semakan mesin menamakan cara membetulkannya: edit kelajuan mata alat, atau gunakan data pemotongan.

Anda masih boleh memilih mata alat dokumen dalam pelayar untuk menyunting tetapannya dalam Properties. **Edit tool shape** membuka tetingkap bentuk yang sedia ada; jika Properties menunjukkan mata alat lain, ia terlebih dahulu beralih ke mata alat ini untuk penyuntingan bentuk. Suntingan dan import dimasukkan ke dalam sejarah buat asal. Perubahan geometri boleh menyebabkan operasi yang menggunakan mata alat itu menjadi lapuk. Jana semula operasi tersebut sebelum pascapemprosesan.

Sumber **Catalog** dalam tetingkap Tool library menawarkan mata alat terbina dalam. Pilih **Add** di sebelah entri yang tersedia untuk menyalinnya ke dalam dokumen. Salinan itu kemudian boleh disunting. Bahagian **Details** pada editor menyimpan kumpulan bahan, nombor bahagian, vendor, salutan dan nota; sudut heliks berada dalam bahagian **Geometry**. Maklumat ini dibawa bersama mata alat dalam projek dan dalam pustaka. Import memadankan mata alat mengikut nama, bukan mengikut nombor bahagian.

Sesebuah tap menyimpan arah tangannya. Editor tap mempunyai kotak semak **Left-hand tap**. Petunjuk pada baris itu menyatakan bahawa pascapemproses yang tidak mengisytiharkan `leftHandTapping` akan menolak tap ini semasa pascapemprosesan. Mata alat yang lebih lama adalah tangan kanan. Pascapemproses Haas menulis tap tegar tangan kiri sebagai G74 di bawah M04. Setiap pascapemproses terbina dalam yang lain tidak menulis kitaran pengulir dalam tangan kiri, jadi CamCraft menolak tap tangan kiri padanya semasa pascapemprosesan, sebelum sebarang fail NC ditulis. Mesej itu menamakan operasi tersebut: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Output tangan kanan tidak berubah. Arah tangan dibawa bersama mata alat dalam projek, pustaka mata alat dan buat asal.

Mata alat pemotong juga menyimpan arah putaran pemotongannya. Setiap jenis mata alat yang memutarkan pengumpar mempunyai baris **Left-hand cutter (M4)**. Mata alat pemotong tangan kiri menghasilkan `M4` semasa pascapemprosesan. Pascapemproses yang tidak boleh membalikkan putaran pengumpar akan menolak mata alat pemotong tangan kiri dengan menyebut namanya, semasa penciptaan dan semasa pascapemprosesan. Perubahan arah putaran pemotongan menyebabkan operasi yang menggunakan mata alat itu menjadi lapuk. Projek yang mempunyai mata alat pemotong tangan kiri memerlukan fail projek versi 83 atau lebih baharu.

Pilih **Edit tool shape** untuk membuka `Tool shape: <name>`. Pustaka pemegang mata alat dipaparkan dahulu, diikuti tab **Body** dan **Profile**. Import jasad dan profil yang dilukis disunting di situ; Properties mengekalkan tetapan mata alat. **Close** menutup tetingkap bentuk dan mengekalkan mata alat.

Pratonton sisi melukis jalur pemegang mata alat yang digunakan oleh semakan perlanggaran. Bagi pemegang mata alat lalai mesin yang belum anda ubah, pratonton itu merangkumi had minimum silinder parameter yang konservatif yang digunakan oleh semakan. Paparan jasad 3D muncul semasa butang Pick diaktifkan untuk memilih hujung atau paksi.

Pratonton 3D pada tetingkap Tool library melukis seruling heliks pada setiap mata alat yang mempunyai bahagian pemotong: pengisar hujung, pengisar hujung bebola dan bull nose, mata alat mengisar tirus (serong), pemotong alur kunci, alur-T, ekor merpati dan lolipop, mata alat mengisar bentuk, pemotong kisar benang, gerudi pintal dan tap. Bilangan seruling dan sudut heliks diambil daripada mata alat. Mata alat larik, kuar, elektrod serta mata alat jenis pancaran (beam) dan dawai mengekalkan model putaran biasa. Seruling itu hanyalah gambar: semakan perlanggaran, pemotongan terlebih ke dalam bahagian dan pengesahan, simulasi serta laluan mata alat mengekalkan sampul putaran penuh mata alat. Tema mewarnakan pemegang mata alat, batang dan seruling dengan kekunci `tool_model_holder`, `tool_model_shank` dan `tool_model_flute`.

**Waterjet nozzle** ialah sejenis mata alat untuk mesin jet air (lihat [Jenis mesin](@/guide/check-and-post/machines.md)).

**Pemotong alur-T, alur kunci dan ekor merpati** membuat potongan bawah, dengan operasi [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut). Diameter ialah diameter kepala, panjang seruling ialah tinggi kepala, manakala diameter dan panjang batang ialah diameter dan panjang leher. Pemotong ekor merpati juga mempunyai **Flank angle**, iaitu sudut antara muka bawahnya dengan rusuknya, dan **Corner radius**, iaitu jejari selekoh hujungnya. Kepala paling lebar pada khatulistiwa selekoh itu, satu jejari selekoh di atas hujung; jejari selekoh 0 ialah selekoh tajam. Geometri potongan bawah, semakan pemotongan terlebih ke dalam bahagian dan simulasi bahan kerja membaca jejari selekoh, dan editor mata alat menunjukkannya.

**Lollipop cutter** mempunyai kepala bebola pada leher yang lebih kecil. Diameter ialah diameter bebola. Panjang seruling menyatakan tempat leher bermula daripada bebola, bukan tinggi bebola: bebola itu berterusan sehingga satu diameter di atas hujung. Bebola 10 mm dengan leher 4 mm menerima panjang seruling daripada 5 mm hingga kira-kira 9.583 mm; panjang seruling 10 mm ditolak. Diameter dan panjang batang ialah diameter dan panjang leher, dan pemotong yang dinyatakan mesti mengandungi keseluruhan bebola. Semakan pemotongan terlebih ke dalam bahagian dan simulasi bahan kerja menilai keseluruhan bebola.

**Centre cutting** menyatakan sama ada mata alat pemotong boleh terjun ke dalam bahan. Tetapkannya berdasarkan spesifikasi mata alat yang sebenar. Mata alat melarik juga mempunyai tetapan orientasi atau tetapan selekoh mata alat yang disentuhkan (touch off). Tetapan ini menerangkan titik yang disentuhkan pada mesin; lihat [Melarik](@/guide/operations/operations-turning.md).

### Mata alat larik dalam katalog

Lima mata alat larik dalam katalog terbina dalam (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` dan `TD-1732-60`) menyatakan karbida sebagai bahan mata alatnya, jadi cadangan data pemotongan tersedia untuknya. `TN-1600-0R8` bermula pada 2500 rpm, iaitu dalam had pengumpar Tormach 15L Slant-PRO, jadi operasi Facing pertama pada mesin itu berjaya melalui pascapemprosesan.

## Data pemotongan untuk kayu dan plastik

Pada tab **Feeds** sesuatu operasi, buka **Cutting data** dan pilih **Workpiece material**. Pilihannya termasuk **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** dan **HDPE**. Senarai itu juga mempunyai logam **Copper (C11000)**, dengan baris data pemotongannya sendiri. Nyatakan juga **Tool material** dan **Flutes** mata alat. Cadangan itu menunjukkan kelajuan pemotongan, beban serpihan, rpm pengumpar dan kadar suapan. **Apply suggestion** menulis nilai pengumpar dan kadar suapan sebagai satu perubahan yang boleh dibuat asal; mula-mula gunakan atau batalkan sebarang suntingan lain pada halaman operasi.

Contohnya, untuk poket papan lapis dengan pengisar hujung karbida, pilih Plywood, Carbide dan bilangan seruling sebenar mata alat pemotong. Baca rpm dan kadar suapan yang dicadangkan serta sebarang nota had mesin sebelum menggunakannya. Jadual bahan router menggunakan diameter mata alat pemotong untuk memilih beban serpihan. Had pengumpar mengubah rpm yang dicadangkan dan mengira semula kadar suapan pada rpm itu untuk mengekalkan beban serpihan; bacaan paparan menyatakan apabila ia berbuat demikian. Ini ialah cadangan permulaan: semak cadangan itu terhadap spesifikasi mata alat pemotong dan mesin.

Bahan, bahan mata alat atau bilangan seruling yang tiada akan menghasilkan **No suggestion** berserta sebabnya. Berikan input yang dinamakan itu; CamCraft tidak menekanya. Kumpulan **Cutting data** pada editor mata alat juga mempunyai **Add material row** untuk menyimpan rpm dan kadar suapan anda sendiri bagi setiap bahan. **Apply** menyimpan baris tersebut. Bahan yang berulang, atau rpm atau kadar suapan yang bukan positif, ditolak dengan menyebut nama mata alat. Baris dan pilihan bahan dibawa bersama projek.

## Resipi

Dalam tetingkap Tool library, bahagian **Cutting data** bagi mata alat yang terbuka menyimpan satu resipi bagi setiap bahan kerja. Resipi ialah kelajuan pengumpar dan kadar suapan mata alat untuk bahan tersebut. Bahagian itu menerangkan perkara ini di bahagian atas. Baris bagi bahan kerja semasa mempunyai bintang. Setiap baris juga menunjukkan kelajuan pemotongan permukaan dan beban serpihan yang diperoleh daripada kelajuan dan kadar suapannya.

- **Add material…** menambah baris untuk bahan yang belum mempunyai baris pada mata alat itu.
- **Suggest feeds and speeds** mengisi baris daripada jadual data pemotongan.
- **Copy recipes from tool…** menyalin baris daripada mata alat lain.

Pilih **Apply** untuk mengekalkan baris tersebut. Semak setiap nilai yang dicadangkan terhadap spesifikasi mata alat pemotong dan mesin.

<a id="holders-and-profiles"></a>

## Pemegang mata alat dan profil

Mata alat pengisaran tanpa jasad tersuai menggunakan silinder pemegang mata alat yang dinyatakan oleh diameter dan panjangnya. Tab **Profile** pada editor menawarkan **Draw holder** dan **Draw cutter**. Profil pemegang mata alat tersuai ialah jadual kedudukan paksi, jejari dan jejari lengkok pilihan. Pilih **Apply profile** untuk menyimpannya. **Draw cutter** menyunting garis bentuk mata alat pemotong, leher dan batang; pilih **Apply cutter** untuk menyimpan garis bentuk itu.

**Holder library** di bawah profil pemegang mata alat menawarkan pemegang mata alat BT30, BT40, CAT40, Tormach TTS dan batang lurus yang terbina dalam. Pilih **Library holder**, tetapkan panjang tolok dan unjuran, dan pilih **Apply holder**. Panjang tolok diukur dari garisan tolok pengumpar ke muncung pemegang mata alat. Unjuran diukur dari hujung mata alat ke muncung pemegang mata alat. Pemilih itu menyemak bahawa batang mata alat muat dalam pengapit yang dipilih. Mata alat menyimpan pemegang mata alat yang digunakan mengikut nama pustakanya, dan Properties menunjukkan diameter dan panjang pemegang mata alat bagi entri itu. Jadual profil menunjukkan garis bentuknya. Jika anda menyunting satu titik dan memilih **Apply profile**, pemegang mata alat itu menjadi profil tersuai.

Pemegang mata alat pustaka ialah satu rujukan: nama entri, panjang tolok dan unjurannya dibawa bersama mata alat. Oleh itu, entri pustaka yang dibetulkan akan sampai kepada mata alat yang menamakannya. Entri yang tidak diketahui atau pemasangan yang tidak sah ditolak dengan menyebut namanya; CamCraft tidak menggantikannya dengan pemegang mata alat lain. Menggunakan garis bentuk yang tidak diubah akan mengekalkan rujukan itu. Menyunting satu titik menjadikannya tersuai.

**Perubahan fail yang tidak serasi ke belakang:** rujukan pemegang mata alat memerlukan format projek versi 70 atau lebih baharu, dan `.camtools` versi 4 atau lebih baharu. Binaan lama yang hanya menyokong projek versi 69 atau pustaka mata alat versi 3 menolak fail yang lebih baharu ini. Salinan lukisan yang lebih lama dimuatkan sebagai profil tersuai dengan garis bentuk yang sama. Silinder pemegang mata alat yang lebih lama mengekalkan dimensinya sendiri; kedua-duanya tidak ditukar secara senyap kepada rujukan pustaka.

Pustaka pemegang mata alat kini mempunyai lebih banyak tirus dan pemegang mata alat:

- Pemegang mata alat HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 dan ISO30 untuk router, setiap satu dengan cuk sesimpai ER dan pemegang mata alat kunci sisi Weldon. Setiap tirus HSK juga merupakan dudukan pengumpar yang boleh dinamakan oleh fail mesin.
- Pemegang mata alat BT50 dan CAT50 dengan muncung ER dan Weldon.
- Pemegang alat SK50 (ER16 hingga ER50, Weldon), dan cuk collet ER50 pada tirus BT40, CAT40, SK40, BT50, CAT50 dan SK50.
- Cuk pemasangan susut DIN 69882-8 pada setiap tirus kecuali TTS, HSK-A125 dan HSK-E25. Pemilih mengumpulkannya sebagai satu entri "<taper> Shrink", contohnya "HSK-A100 Shrink".
- Cuk pengembangan hidraulik pada HSK-A63, untuk lubang gerek 6 hingga 32 mm. Pemilih menunjukkan satu baris, "HSK-A63 Hydraulic". Jasadnya dilukis sebagai satu silinder lurus yang lebih lebar daripada cuk sebenar, jadi semakan itu tersilap ke arah yang selamat.
- Collet ER terbina dalam daripada ER11 hingga ER40. Cuk ER terbina dalam, collet dan mata alat pejal terbina dalam membentuk satu susunan mata alat.

Tab **Holders** pada tetingkap pustaka mata alat membuka halaman **Holders**. Kotak cariannya, **Search taper, clamp, size or name**, membaca tirus, pengapit, saiz dan nama. Pemegang alat pustaka berada dalam satu seksyen boleh lipat bagi setiap tirus; pemegang alat anda sendiri berada dalam senarai tersendiri. Klik satu pemegang alat, atau tekan Enter atau Space pada baris yang difokuskan, untuk melihat butirannya dan mata alat yang menggunakannya. Pemegang alat terbina dalam tidak boleh disunting. Pilih **Copy as user holder** untuk membuat pemegang alat yang boleh anda sunting. Pemegang alat pengguna dibuka dalam borang: tirus, pengapit, julat pengapitan, panjang tolok dan diameter. Satu lukisan menunjukkan muncung pengumpar dan julat batang. **Apply** mengemas kini setiap mata alat yang menggunakan pemegang alat itu dalam satu langkah buat asal. CamCraft menolak suntingan yang merosakkan pemasangan suatu mata alat, dan menamakan mata alat itu.

Dalam borang itu, **Body diameter** ialah bahagian keluli yang paling lebar pada jasad di bawah bebibir. Hanya pemegang alat pemasangan susut boleh menyuntingnya: jasad ER atau Weldon selebar muncungnya, jadi sunting **Nose diameter** di situ. **Largest diameter** adalah baca sahaja dan menunjukkan nilai lukisan: bebibir atau jasad, mana-mana yang lebih lebar. Pemegang alat pemasangan susut yang jasadnya diliputi oleh bebibir tidak boleh dibaca semula dengan jasad yang lebih kecil daripada kelulinya: borang itu dan alat MCP `edit_user_holder` menolaknya dengan menyebut namanya, atau pemegang alat itu dibuka dalam editor komponen.

**Export…** menulis pemegang alat pengguna dalam dokumen ke fail pemegang alat (`.camcomponents`). **Import…** membaca fail sedemikian dan menambah pemegang alatnya sebagai pemegang alat pengguna dalam dokumen, dalam satu langkah buat asal. Alat MCP `export_holders` dan `import_holders` melakukan perkara yang sama.

Borang pemegang alat pengguna juga boleh menyunting garis bentuk titik demi titik. **Edit outline…** membuka grid **Outline points**: satu baris bagi setiap titik, dengan **Height** dan **Radius** dalam mm, serta ikon tong sampah untuk mengalih keluarnya. **Add point** menambah satu baris, dan **Cancel outline** membatalkan suntingan itu. Setiap sel menerima panjang dari 0 hingga 1000 mm; nilai yang bukan panjang, atau di luar julat itu, ditolak dengan menyebut nama sel (contohnya "Point 3 radius must be from 0 to 1000 mm") dan tidak mengubah apa-apa. Dua titik pada paksi, dan mana-mana titik yang jika dialih keluar akan meninggalkan kurang daripada tiga, tidak mempunyai ikon tong sampah. **Apply outline** juga menerima nilai yang masih anda taip; ia merupakan satu langkah buat asal dan mengemas kini setiap mata alat yang menggunakan pemegang alat itu. **Import model (STEP)…** mengambil garis bentuk daripada fail `.step` atau `.stp`. Bagi pemegang alat yang mengapit (collet ER, lubang gerek Weldon atau lubang gerek pemasangan susut), garis bentuk mesti meliputi pemegang alat dari muka muncung hingga ke garis tolok, dan sepanjang rentang itu jejarinya mesti lebih besar daripada jejari batang terbesar yang diapit oleh pemegang alat itu. Garis bentuk atau jasad STEP yang terletak di dalam lubang gerek yang diapitnya ditolak dengan menyebut namanya, berserta ketinggian dan jejari, dan tiada apa-apa digunakan. Kedua-dua butang dinyahdayakan semasa medan mempunyai perubahan yang belum digunakan.

Semak dimensi berbanding pemasangan sebenar. Entri pustaka tidak mengukur pemegang alat yang dipasang pada mesin anda.

<a id="imported-and-modular-tool-bodies"></a>

## Jasad mata alat yang diimport dan modular

Tambah mata alat sebelum mengimport jasad. Pada **Body**, pilih **Import body…** dan pilih model pemegang alat atau pemasangan STEP, STL atau OBJ. Bagi mata alat pengumpar, tetapkan **Tool axis (model direction, tip to spindle)** dan **Tip offset (model origin above the tip)**. **Pick tip** dan **Pick axis** boleh menetapkan kedua-duanya daripada pratonton. Pilih **Apply body** untuk menyimpan peletakan itu. Putaran pandangan, zum dan pemilihan titik mengubah pratonton sehingga digunakan.

Pemegang alat kerja larik menggunakan arah jejarian dan arah pengumpar serta satu titik hujung dalam kerangka kerja larik. Bar gerek boleh memilih kerangka jasadnya. Semak pratonton dan sebarang tetapan zon sisipan sebelum menggunakan jasad itu.

Jasad yang diimport boleh mengandungi berbilang kepingan modular. Seksyen **Assembly** menyenaraikan setiap kepingan dan sistem koordinat bernamanya. Pilih **Attach piece…** untuk menambah penyesuai atau unit pengapit STEP, STL atau OBJ. Medan **Target CSYS** dan **Piece CSYS** yang kosong meminta kekangan pasangan (mate) automatik antara satu pasangan ISO 13399 `MCS` dan `CSW` yang unik. Untuk menyelesaikan kekangan pasangan yang kabur, pilih **Target piece** dan masukkan kedua-dua nama sistem koordinat itu. Senarai kepingan menggunakan indeks bermula dari sifar. **Remove** mengalih keluar satu kepingan sebagai perubahan yang boleh dibuat asal; ia tidak boleh mengalih keluar kepingan terakhir.

STL dan OBJ tidak membawa sistem koordinat STEP bernama. Jika pemasangan automatik tidak mempunyai kerangka yang sesuai, gunakan model STEP bernama yang sesuai atau pilihan peletakan eksplisit yang disediakan melalui [MCP](@/guide/automate/mcp.md). CamCraft menolak kekangan pasangan yang tiada atau kabur dan bukannya meneka. Jasad gabungan itu disimpan bersama projek dan pustaka mata alat.

**Clear body** mengalih keluar jasad yang telah digunakan. Mata alat pengisaran kemudian kembali kepada silinder pemegang alatnya. Mata alat melarik tanpa jasad tidak mempunyai pemegang alat yang dinilai. Baca amaran operasi itu dan [penolakan](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Komponen dan susunan mata alat

Mata alat boleh dibina daripada komponen: contohnya pemegang alat, collet dan jasad pemotong, atau pemegang alat larik dan sisipan. Senarai komponen yang membina sesuatu mata alat ialah susunan komponennya. Dokumen menyimpan jadual komponen kongsi. Suntingan pada satu komponen mengemas kini setiap mata alat yang menggunakannya dalam satu langkah buat asal, dan operasi mata alat tersebut menjadi Stale. CamCraft menolak pemadaman komponen yang digunakan oleh sesuatu mata alat, serta susunan yang bahagiannya tidak sepadan, dengan menyebut namanya.

CamCraft membaca kod sisipan ISO 1832 dan kod pemegang alat ISO 5608. Ia menyemak bahawa sisipan muat pada dudukan pemegang alat dan bahawa batang muat pada gandingan. Setiap ketidakpadanan mempunyai sebab yang dinamakan.

Dalam tetingkap pustaka mata alat:

- Tab **Tool** menunjukkan **Component stack** bagi mata alat itu. **Apply stack** menggunakannya sebagai satu langkah buat asal. **Detach to standalone tool** mengekalkan mata alat itu tanpa pautannya kepada komponen.
- Susunan itu menunjukkan panjang tolok, diameter pemotongan dan jejari selekoh bagi keseluruhan susunan. **Swap** meletakkan bahagian yang muat di tempat satu bahagian, dalam satu langkah buat asal.
- Sumber **My library** menunjukkan pustaka komponen anda dan jadual komponen dokumen. **Show compatible parts** hanya menunjukkan bahagian yang muat dengan bahagian yang dipilih.
- Editor komponen menyunting nama, kod sisipan dan panjang tolok pemegang alat. **Apply** padanya mengemas kini setiap mata alat yang dibina daripada bahagian itu, dalam satu langkah buat asal.

Pengisar muka dan pengisar hujung boleh indeks dengan berbilang dudukan mengambil keseluruhan rekod mata alatnya daripada komponen dokumen: bilangan flut, panjang bahagian pemotong, pemotongan tengah, bahan mata alat dan baris data pemotongan. Satu suntingan pada sisipan kongsi mengemas kini setiap mata alat sedemikian.

Bar gerek dalam sarung VDI dengan lubang gerek bulat atau Weldon juga membina mata alat melarik. Susunan itu terletak pada stesen aksial, orientasinya diterbitkan daripada arah tangan (kiri atau kanan) dudukan dan sisipan, dan bar itu bersandar pada penahan lubang gerek yang dinyatakan oleh sarung, atau pada juntaian yang dinyatakan baginya. Juntaian ialah nilai **Stick-out** pada baris bar itu: jarak dari muka muncung lubang gerek ke titik pemotongan. Ia juga berfungsi dalam lubang gerek tembus tanpa penahan; penahan yang dinyatakan pula hanya mengehadkan sedalam mana bar boleh masuk. Juntaian yang dinyatakan mengatasi penahan lubang gerek, dan penyesuai dalam lubang gerek juga boleh menyatakannya. Nilai susunan menunjukkan juntaian dan nisbahnya kepada diameter bar. Jalur kelegaan dibaca pada jasad keseluruhan susunan, sarung dan bar bersama-sama, dengan bar pada juntaian yang dinyatakan baginya. Juntaian yang bernilai 0 atau kurang, yang tidak meninggalkan batang di dalam lubang gerek, atau yang menolak batang melepasi penahan lubang gerek ditolak dengan menyebut namanya. Lubang gerek yang tidak searah dengan paksi sarung, blok VDI, dan susunan yang satu komponennya mempunyai jasad alat larik manakala komponen lain tidak mempunyainya ditolak dengan menyebut namanya; lihat [Membaca penolakan](@/guide/reference/refusals.md).

CamCraft juga memberi amaran, tanpa menyekat apa-apa, apabila bar atau penyesuai dalam lubang gerek bulat atau Weldon terjulur lebih daripada 4 x diameter batangnya (D), atau apabila kurang daripada 3 x D batangnya dicengkam dalam lubang gerek itu. Ini ialah had yang disyorkan yang dinyatakan oleh CamCraft untuk bar gerek keluli. Susunan itu memaparkan amaran tersebut (contohnya "overhang 4.6 x D exceeds 4 x D"), dan balasan MCP `get_tool_assembly` memberikan senarai `warnings` pada tempat duduk itu. Batang yang diameternya tidak diketahui tidak mendapat amaran. Semak had sebenar daripada pembuat bar untuk bar anda.

Mata alat melarik boleh dibina daripada pemegang alat mesin larik atau bar gerek dan satu sisipan. **Component stack** menawarkan pemegang alat mesin larik dan sisipan yang sesuai dengannya. Ia memaparkan jejari muncung, orientasi dan bulatan terterap. Susunan itu memberikan hujung pusat muncung, orientasi (1 hingga 8), jejari muncung dan satu jasad kelegaan untuk keseluruhan susunan. Suntingan pada sisipan mengemas kini setiap mata alat yang menggunakannya.

Projek menyimpan jadual komponennya dan susunan komponen bagi setiap mata alat (fail projek versi 84). Komponen anda sendiri berada dalam pustaka komponen pengguna, `components.camcomponents`, di sebelah pemegang alat dan mata alat permulaan terbina dalam. **Save to My library** menambahkan komponen kepadanya. Perubahan dalam pustaka hanya masuk ke dalam projek apabila anda memilih **Sync from library**, yang merupakan satu langkah buat asal. Membuka projek tidak sekali-kali menerapkan perubahan pustaka dengan sendirinya.

Pustaka komponen juga menyimpan maklumat pemotong pengisaran bagi sesuatu komponen dan data larian sesuatu sisipan, sebagai entri pilihan. **Sync from library** menyalin nilai yang dinyatakan oleh entri pustaka ke dalam dokumen, melalui suntingan komponen yang sama dan dalam satu langkah buat asal bersama mata alat yang bergantung padanya. Entri pustaka lama yang tidak mempunyai sesuatu medan mengekalkan nilai dokumen. Pustaka masih menolak jasad mesin larik dan rekod jejaring.

**My library** memaparkan "My library is empty" dan menamakan laluan tempat simpanan pertama akan mencipta fail, sehingga fail itu wujud. **Change location…** pada baris itu membuka pemilih folder dan memindahkan **My library** ke folder yang anda pilih; **Default location** mengembalikannya. Pilihan itu dikekalkan selepas dimulakan semula. CamCraft menyemak folder baharu terlebih dahulu: laluan relatif, folder yang tidak wujud atau fail pustaka di situ yang tidak dapat dibaca akan ditolak dengan "My library location not changed: ..." dan lokasi lama kekal. Folder baharu tanpa fail pustaka mendapat salinan entri anda sendiri; fail lama tidak disentuh.

**Body from file…** dalam editor komponen menetapkan jasad sesuatu komponen daripada fail STEP, STL atau OBJ, sebagai satu langkah buat asal yang di dalamnya setiap mata alat yang dibina daripada komponen itu diterbitkan semula. Pilih penilai jasad, Spindle atau Lathe. Fail STEP membawa rangka ISO 13399 sendiri; bagi fail STL atau OBJ, kumpulan **Mesh body** menerima nama, titik asal, paksi Z dan paksi X untuk setiap rangka (**Add frame**, **Remove frame**). Kumpulan itu memaparkan nama fail dan rangka yang disimpan sebagai teks baca sahaja. Penolakan dipaparkan pada baris ralat editor dengan awalan "mesh body not set:". Suntingan jasad secara manual menggugurkan rekod fail itu. Dalam binaan pelayar web, butang itu dinyahdayakan, sama seperti **Attach piece…**.

Ejen menggunakan perintah yang sama melalui `list_tool_components` dan alat lain dalam [MCP](@/guide/automate/mcp.md).

## Resipi obor plasma

Obor plasma boleh membawa resipi data pemotongan untuk sesuatu bahan dan ketebalan plat yang tepat. Resipi menyimpan kadar suapan pemotongan, lebar potongan (kerf) serta data penembusan dan ketinggian pilihan. Projek, pustaka mata alat dan takrifan mata alat MCP mengekalkan baris ini. Halaman mata alat mengekalkannya tetapi belum memaparkannya sebagai baris bahan biasa atau menawarkan editor resipi.

Resipi yang disimpan belum mengubah operasi atau program yang dipascaproses. Lihat [Resipi obor yang disimpan](@/guide/operations/operations-plasma.md#stored-torch-recipes) untuk medan, pengesahan dan had semasa.

## Import dan eksport

**Export library…** menulis semua mata alat dokumen ke fail `.camtools`, jadual mata alat `.csv` Tormach PathPilot, atau pustaka `.TCM` Hurco WinMax (dipilih melalui penapis simpan atau sambungan fail). Jika nama fail yang dipilih tidak mempunyai sambungan, CamCraft menambahkan `.camtools`. Format asli ialah JSON dengan `format: "camcraft-tools"`, satu `version`, `units: "mm"` dan tatasusunan `tools` yang mengandungi rekod `{name, definition}`. Penulis fail memilih versi yang diperlukan oleh data mata alat yang disimpan; pustaka yang mempunyai rujukan pemegang alat memerlukan sekurang-kurangnya versi 4. Pustaka yang mempunyai pemotong tangan kiri memerlukan versi 7. Versi 8 membawa komponen mata alat dan susunan mata alat. Import menambahkan komponen mata alat dalam langkah buat asal yang sama dan menggunakan semula komponen yang kandungannya sama. Ia menolak komponen berlainan yang mempunyai id yang sama. Panjang dalam `.camtools` kekal dalam milimeter walaupun paparan menggunakan inci. Nombor mata alat pengawal adalah milik dokumen dan tidak disimpan dalam takrifan `.camtools`.

**Import library…** menerima fail `.camtools` atau `.json` dalam format asli ini, jadual mata alat `.csv` mesin kisar Tormach PathPilot, dan pustaka mata alat `.TCM` Hurco WinMax. Ia juga menerima tatasusunan JSON tanpa pembalut yang mengandungi rekod `{name, definition}`, seperti mata alat yang disenaraikan oleh MCP `get_job`. Sambungan `.json` sahaja tidak menjadikan pustaka vendor serasi. Format pustaka Fusion dan HSMWorks tidak disokong.

Pilih mod import sebelum membuka fail:

| Mod | Kesan |
| --- | --- |
| **Add (rename duplicates)** | Kekalkan mata alat sedia ada. Langkau mata alat yang serupa sepenuhnya. Namakan semula mata alat berlainan yang namanya sudah digunakan kepada `Name (2)`, kemudian akhiran kosong yang seterusnya. |
| **Update same-named** | Kemas kini mata alat yang namanya sepadan di tempatnya. Kekalkan nombor pengawal dan rujukan operasinya. Tambah nama baharu. |
| **Replace library** | Kemas kini nama yang sepadan dan tambah nama baharu. Buang mata alat dokumen yang tiada dalam fail, melainkan ada operasi yang menggunakannya. |

**Import tool holders** (dalam **Settings > Tools and import**; menu **Import…** mempunyai pautan kepadanya) mengawal sama ada jasad yang diimport disertakan bersama mata alat. Ia ditandai secara lalai dan diingati sebagai keutamaan pengguna. Dalam mod Add, mengosongkan tandanya menambahkan rekod mata alat tanpa jasad. Dalam mod Update atau Replace, mengosongkan tandanya mengekalkan pemegang alat dokumen yang sedia ada; fail tanpa jasad juga mengekalkan pemegang alat itu. Pemegang alat yang dikekalkan mesti sesuai dengan mata alat yang masuk. Perubahan jasad yang diimport boleh menjadikan operasi lapuk.

Bahagian yang sama dalam aplikasi desktop mempunyai baris **cadmpeg program**: laluan penuh penukar cadmpeg untuk fail CAD asli. Biarkan ia kosong untuk mencari dalam PATH. Laluan mestilah mutlak; laluan yang ditolak dinamakan pada baris status dan tidak mengubah apa-apa. Belum ada format asli yang ditukar melaluinya.

Seluruh fail dan import yang dirancang disemak sebelum sebarang perubahan. Satu import ialah satu langkah buat asal. Hasilnya menyatakan mata alat yang ditambah, dinamakan semula, dilangkau, dikemas kini, diganti atau dibuang, dan pemegang alat yang diterima. Lihat [CLI](@/guide/automate/cli.md) dan [MCP](@/guide/automate/mcp.md) untuk pertukaran tanpa antara muka grafik.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Jadual mata alat mesin (Tormach PathPilot dan Hurco WinMax)

CamCraft mengimport dan mengeksport jadual mata alat pengawal supaya nombor mata alat dan diameter dalam kerja anda sepadan dengan mesin atau simulator anda tanpa menaip semula setiap baris.

### Tormach PathPilot (.csv)

**Bawa mata alat daripada PathPilot ke dalam CamCraft:**

1. Pada pengawal PathPilot (atau PathPilot Hub), buka tab **Offsets** dan pilih **Export**.
2. Taipkan nama fail dan simpan fail `.csv`. Pada mesin, salin fail itu ke pemacu USB daripada tab **File**.
3. Dalam CamCraft, padankan unit dokumen (**mm** atau **Inches**) dengan unit mesin PathPilot anda (atau hantar `"units"` dalam panggilan MCP/skrip).
4. Buka **Tool library**, pilih mod import (gunakan **Replace library** jika menggantikan set mata alat sedia ada yang berkongsi nombor `T`), dan pilih **Import library…** untuk memilih fail `.csv`.

CamCraft membaca nombor mata alat (1–1000), diameter, perihalan dan token pilihan (jejari selekoh `R:`, panjang bahagian pemotong `loc:`, bilangan seruling `<n>FL`, bahan, dan nombor `[part]` Tormach) bagi setiap baris yang berisi. Ia mengekalkan `Description` PathPilot sebagai nama mata alat dan melangkau slot mata alat yang kosong. Nilai `Z offset` PathPilot ialah nilai pemegang tempat mesin dan tidak dianggap sebagai juntaian mata alat; nilai `Max RPM` yang negatif (seperti `-2.0` pada kuar) ialah penanda, bukan kelajuan pengumpar. Lengkapkan medan yang tiada, seperti seruling, panjang bahagian pemotong, kelajuan/kadar suapan dan geometri pemegang alat, dalam CamCraft sebelum menjana laluan alat.

**Hantar mata alat CamCraft ke PathPilot Hub atau mesin:**

1. Berikan setiap mata alat nombor pengawal yang anda mahu pascaproseskan (`1`–`1000`). Semasa pascapemprosesan, CamCraft menulis nombor mata alat pengawal itu sebagai `T<n>` (dan ofset panjang `H<n>`).
2. Dalam **Tool library**, pilih **Export library…** dan simpan dengan sambungan `.csv` (menggunakan unit dokumen yang sepadan dengan mesin PathPilot atau profil Hub anda). CamCraft menulis baris pengepala `Mill Tool Table` yang diperlukan dan lajur `Tool number,Description,Z offset,Diameter,...` dengan ofset yang disifarkan.
3. Dalam PathPilot atau PathPilot Hub, buka tab **Offsets**, pilih **Import**, dan pilih fail `.csv` yang dieksport supaya simulator atau mesin mempunyai nombor mata alat dan diameter yang sama dengan program `.nc` yang anda pascaproses. Lakukan sentuhan rujukan (touch off) atau masukkan ofset Z mata alat pada pengawal sebelum memotong.

### Hurco WinMax (.TCM)

**Import library…** juga membaca pustaka mata alat XML `.TCM` Hurco WinMax, dengan mengekalkan nombor mata alat, nama, diameter, bilangan mata pemotong (flute), panjang bahagian pemotong/mata alat, sudut, jejari hujung, pic bebenang, nama pengilang dan `AbsoluteGaugeLength` (sebagai panjang tolok pemegang mata alat). Kod `ToolType` Hurco dipetakan secara ketat kepada jenis mata alat CamCraft; mana-mana jenis mata alat WinMax yang tiada jenis sepadan dalam CamCraft (seperti pemotong alur kunci, ekor merpati, pembulat sudut atau spotface belakang) ditolak dengan namanya disebut, bukan diteka.

**Export library…** dengan sambungan `.TCM` menulis XML UTF-8 dengan BOM dan penamat baris CRLF yang hanya mengandungi medan geometri mata alat yang dimiliki CamCraft. Keadaan pengawal (`UsedTime`, `Flags`, `GeometryFlags` dan indeks ofset kuar) ditinggalkan supaya pengimportan ke dalam WinMax tidak menetapkan semula hayat mata alat atau data kuar. Penerimaan fail `.TCM` separa yang dieksport pada pengawal WinMax 9.01 masih memerlukan pengesahan pada mesin.

Nilai yang dinyatakan oleh fail sebagai `AbsoluteGaugeLength` bergantung pada pemegang mata alat bagi mata alat tersebut:

| Pemegang alat | `AbsoluteGaugeLength` |
| --- | --- |
| Tiada jasad pemegang mata alat | Panjang pemegang mata alat bagi mata alat tersebut, seperti yang dimasukkan pada mata alat |
| Pemegang mata alat daripada pustaka (dipilih, atau lalai mesin) | Panjang tolok daripada pustaka |
| Jasad pemegang mata alat pelarik (bar gerek) | Panjang pemegang mata alat bagi mata alat tersebut, seperti yang dimasukkan pada mata alat |
| Profil pemegang mata alat yang dilukis, jasad pemegang mata alat yang diimport, susunan komponen | Tiada fail: eksport menolak mata alat itu |

Pemegang mata alat yang dilukis atau diimport, atau tindanan komponen, tidak menyatakan panjang tolok, dan apa yang dilakukan oleh alat kawalan WinMax dengan mata alat yang tiada elemen itu tidak diketahui. Eksport menolak mata alat sedemikian dengan menyebut namanya dan tidak menulis fail. Eksport ke `.camtools`, yang mengekalkan pemegang mata alat secara utuh.

Eksport juga menolak mata alat yang diameter pemegang mata alatnya tidak dapat dibawa oleh fail: pengimportan memberikan mata alat yang mempunyai panjang tolok sebuah pemegang mata alat berdiameter dua kali diameter batang, sekurang-kurangnya 20 mm. Pemegang mata alat yang lebih lebar, seperti pemegang mata alat daripada pustaka, ditolak dengan namanya disebut; gunakan `.camtools` untuk mengekalkannya.

## Penomboran mata alat

**Tool number** menetapkan nombor pengawal mesin. Sifar bermaksud kedudukan mata alat dalam senarai mata alat dokumen, bermula dari satu. Nombor yang dinyatakan secara jelas mestilah antara 1 dan 99999. Mesin boleh menyatakan had pengawal yang lebih kecil (`tooling.max_tool_number`, lihat [Mesin](@/guide/check-and-post/machines.md)); setiap pascapemproses menolak nombor mata alat yang melebihinya. Nombor mata alat membekalkan perkataan `T` yang dipos dan nombor ofset panjang apabila pascapemproses itu menggunakannya. Mata alat yang diimport daripada jadual PathPilot `.csv` atau Hurco `.TCM` mengekalkan nombor pengawal fail tersebut (`T<n>`), dan pengimportan ialah satu langkah yang boleh dibuat asal.

Dua mata alat yang berbeza tidak boleh menggunakan nombor jelas yang sama. Pemeriksaan pascapemproses yang kemudian juga mengesan pertembungan antara nombor jelas dengan nombor automatik mengikut kedudukan dalam senarai. Pemeriksaan ini terpakai pada mata alat yang digunakan pada setiap mesin, termasuk mata alat yang digunakan oleh persediaan berlainan pada mesin itu. Sebelum mengepos, berikan nombor berbeza yang sepadan dengan jadual mata alat mesin sebenar.

## Penolakan yang lazim

| Mesej atau keadaan | Tindakan |
| --- | --- |
| `the document has no tools to export` | Tambahkan mata alat sebelum mengeksport. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versi tidak disokong atau unit tidak disokong | Gunakan fail `.camtools`, PathPilot `.csv` atau Hurco `.TCM` yang sah. Pastikan baris 1 PathPilot kekal utuh. |
| Mata alat muncul dua kali, tiada nama, atau mempunyai saiz yang tidak sah | Betulkan rekod yang dinamakan. Saiz mestilah terhingga dan sah untuk jenis mata alat tersebut. |
| Jenis mata alat Hurco tiada jenis mata alat CamCraft | Buang atau tukar jenis mata alat Hurco tidak disokong yang dinamakan (contohnya alur kunci, ekor merpati atau spotface belakang). |
| `tool number T<n> is already '<other>'s` | Gunakan mod **Replace library** atau nomborkan semula dahulu mata alat dokumen yang bercanggah. |
| `nothing to import` | Setiap mata alat yang diimport sudah sepadan dengan dokumen. Tiada perubahan diperlukan. |
| `replace would remove tool` | Kekalkan mata alat itu dalam pustaka atau tetapkan mata alat lain kepada operasi yang dinamakan. |
| Jasad yang dikekalkan atau diimport tidak muat | Betulkan dimensi atau peletakan mata alat dan jasad. Pengimportan tidak menggunakan apa-apa perubahan. |
| Kekangan pasangan tiada atau taksa | Sediakan kerangka yang diperlukan dan pilih sistem koordinat sasaran dan kepingan yang dinamakan. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Gunakan pascapemproses Haas, yang menulis tap tangan kiri sebagai G74. Pada setiap pascapemproses lain, gunakan tap tangan kanan atau buat bebenang dengan cara lain. |
| `would both post as T` | Berikan nombor pengawal yang berbeza kepada dua mata alat yang dinamakan. |

Pemeriksaan ini tidak menggantikan pengukuran, jadual mata alat mesin yang betul atau [ujian pembuktian atur cara](@/guide/fundamentals/proving-out.md).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
