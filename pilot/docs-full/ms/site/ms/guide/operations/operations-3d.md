+++
title = "Operasi pengisaran 3D"
description = "Satu bahagian bagi setiap jenis pengisaran 3D: kegunaannya, tetapan utama dan nilai lalainya, apa yang dipilihnya, dan penolakan yang paling mungkin anda temui."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini ialah rujukan untuk jenis-jenis dalam kumpulan **Milling 3D** pada reben [operasi](@/guide/operations/_index.md): 3D Pocket, 3D Finish dan Deburr. Untuk tab itu sendiri dan apa yang dipilih oleh satu klik, lihat halaman tersebut; untuk maksud sesuatu penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dinyatakan dalam mm (inci dalam dokumen inci), kadar suapan dalam mm/min (in/min). Nilai lalai di bawah ialah nilai permulaan bagi operasi yang baru dicipta: kadar suapan 1200, kadar suapan terjun 300, pengisaran potong bawah dihidupkan, ketinggian kelegaan 25 di atas bahagian atas bahan kerja, atas pada bahagian atas model, bawah pada bahagian bawah model, kedalaman pemotongan (stepdown) 5 dan jarak sisi antara larikan 3. Operasi yang ditukar jenisnya mengekalkan nombor yang sudah ada padanya. 3D Pocket baharu yang dicipta dengan mata alat menetapkan saiz heliks kemasukannya kepada 0.4 x jejari mata alat, dibundarkan kepada 0.01 mm dan dihadkan kepada jejari mata alat. Tanpa mata alat, jejari heliks awal ialah 1.

Ketiga-tiga jenis ini bekerja daripada model itu sendiri: kawasan kerjanya ialah bayang model dilihat dari atas, dan aras, permukaan serta tepi diambil daripada faset model. Deburr boleh mengecilkan set tepinya dengan rantaian yang dipilih, seperti yang diterangkan di bawah. 3D Pocket dan 3D Finish menerima tetapan Boundary pada tab Geometry (pembendungan, ofset, sempadan tambahan) untuk mengerjakan kawasan yang lebih kecil; **3D Pocket** juga menyokong muka dan tepi terlindung **Do not touch** (memastikan bahagian pemotong mata alat (flutes), batang dan pemegang alat kekal jauh daripadanya dalam setiap pemotongan, kemasukan, angkatan cangkerang, larikan baki dan gerakan penghubung pantas pada jarak **Clearance** yang dikonfigurasikan ditambah **Stock to leave**, diserlahkan dalam port pandang semasa dipilih). Deburr tidak mempunyai kawasan untuk disempadani.

**Perubahan fail yang tidak serasi:** Perlindungan Do not touch menggunakan format projek versi 73. Binaan yang hanya membaca versi 72 atau lebih awal menolak fail yang lebih baharu itu dan bukannya menggugurkan perlindungan. Projek lama dimuatkan dengan perlindungan kosong. Simpan salinan lama apabila anda memerlukan binaan lama.

Dalam persediaan pengisaran yang dijajarkan dengan bahagian, **3D Pocket**, **3D Adaptive** dan **3D Finish** membaca model, ketinggian dan kawalan kawasan dalam rangka koordinat persediaan itu. Muka sumber yang dipilih dan kawalan Boundary disokong di situ. Ini tidak membolehkan kecondongan satah operasi atau jenis lain yang belum disahkan; jenis tersebut masih menerima penolakan yang menyebut namanya. Lihat [Persediaan](@/guide/set-up/setups.md).

Setiap jenis memeriksa mata alatnya: 3D Pocket membuat pemotongan dengan pengisar hujung rata, muncung bebola atau muncung bulat (bull-nose), 3D Finish dengan muncung bebola (atau, dalam corak Waterline sahaja, pengisar hujung rata atau muncung bulat), Deburr dengan pemotong kisar serong. Mata alat yang salah ditolak dengan mesej yang menyebut namanya ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), dan dokumen tanpa mata alat yang sesuai diberitahu supaya menambah satu ke dalam pustaka data mata alat.

Biru menunjukkan gerakan operasi; jingga bergaris putus menunjukkan penghampiran dan tarik balik; kelabu menunjukkan benda kerja. Skematik ini bukan laluan NC yang dijana dan tidak mempunyai skala.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Kes contoh**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Paparan larikan kasar pada aras berturutan di sekeliling model 3D.](../../../operation-paths.svg#Pocket3D)

**Untuk:** larikan kasar bahagian 3D aras demi aras, dari Top Z turun ke Bottom Z. Pada setiap aras, mata alat membersihkan sekeliling bahan yang berdiri di atas aras itu, jadi aras-aras mengikut bentuk model dan bukannya satu dasar rata. Pilihnya berbanding 2D Pocket apabila bahagian itu berbentuk 3D, dan tinggalkan bahan untuk dibuang oleh 3D Finish.

**Pilihan:** tiada yang diperlukan; ia membuat larikan kasar di sekeliling seluruh model. Operasi sebelumnya dalam atur cara diambil kira: ia hanya membuat pemotongan di tempat bahan daripada operasi tersebut masih ada.

Laluan larikan kasar seluruh model membersihkan sehingga ke garis bentuk bahan kerja, termasuk bahan kerja yang jauh di luar siluet model. Pada takuk yang terbuka di sisi, ia bergerak melepasi tepi terbuka supaya tidak meninggalkan rabung selebar jejari mata alat. Bahagian lain kekal dilindungi; laluan yang membuat pemotongan pada salah satunya menghasilkan amaran dan tidak boleh dipascaproses. Kawasan yang dipilih dan yang dikawal oleh Boundary mengekalkan had yang dinyatakan. **3D Adaptive** menggunakan laluan larikan kasar yang sama ini dengan strategi suainya.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Kedalaman pemotongan (stepdown) | 5 |
| Ketinggian | Lompatan di bawah ketinggian kelegaan (Z tarik balik) | mati: setiap gerakan penghubung naik ke Clearance Z |
| Laluan | Jarak sisi antara larikan | 3 |
| Laluan | Basi pemesinan | 0 |
| Laluan | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Laluan | Laluan bermula di | Auto (Inside, Outside: dibaca oleh Waterline, Offset rings, dan aras sandaran Adaptive) |
| Laluan | Optimal load (% daripada D) | kira-kira 14.6 (digunakan oleh Adaptive dan Offset rings) |
| Laluan | Kaedah (Adaptive sahaja) | Spiral (Trochoidal) |
| Laluan | Cangkerang ofset | mati |
| Laluan | Larikan kasar baki | mati |
| Laluan | Pengoptimuman kadar suapan | mati |
| Lead in / Lead out | Kemasukan | Helix, jejari mengikut saiz mata alat (1 tanpa mata alat); Plunge, Ramp dan Arc juga tersedia |
| Lead in / Lead out | Antara larikan / Antara aras | Kekal di bawah / Satah kelegaan |

Adaptive merancang setiap aras pada beban malar; aras yang ditolak oleh perancangnya dibuat pemotongan dengan Offset rings, dan laluan menyatakannya. Aras sebegitu memulakan gelangnya di tempat yang ditetapkan oleh **Pass starts at** (Inside atau Outside); dengan Auto ia mengekalkan urutan Offset rings, dan nota laluan menamakan sisi tersebut. Di bawah Adaptive, **Method** memilih Spiral atau Trochoidal. Trochoidal membersihkan setiap aras dengan gelung yang kekal di dalam kawasan aras itu. Gelung masuk melalui heliks menggerek masing-masing dan dihubungkan melalui satah tarik balik, jadi tetapan Entry dan gerakan penghubung tidak dibaca pada aras trokoid. Aras yang tidak dapat dipotong oleh gelung akan dibuat pemotongan mengikut pelan Spiral, dan laluan menamakan Z aras itu. Offset shells dan Rest roughing mengekalkan Offset rings. **Offset shells** membolehkan gelang mengikut permukaan model di antara aras, jadi dinding curam dipotong seperti kontur pada aras Z tetap (waterline) dan bukannya seperti tangga. **Rest roughing** menambah siri aras penutup pada separuh langkah untuk bahan yang ditinggalkan oleh aras-aras tersebut. **Feed optimization** memperlahankan pemotongan yang lebih berat kepada bawah kadar suapan yang diprogramkan (tidak sekali-kali melebihinya).

**Jarak sisi antara laluan (stepover) yang paling lebar.** Stepover yang lebih lebar daripada yang dibersihkan oleh hujung mata alat meninggalkan rabung di antara baris Zigzag dan Auto, atau tiang bahan yang tidak dipotong di tengah gelang Waterline. Oleh itu, had bergantung pada hujung mata alat, dan gelang mengambil separuh daripada stepover baris:

| Alat | Zigzag dan Auto | Waterline |
|---|---|---|
| Pengisar hujung bersegi | diameter | separuh diameter |
| Bull-nose (bucu berjejari) | bahagian rata (diameter tolak dua jejari selekoh) atau 0.6 daripada diameter, yang mana lebih besar | separuh daripada itu |
| Hujung bebola | 0.6 daripada diameter | 0.3 daripada diameter |
| Mata alat mengisar boleh indeks dengan sudut mendulu di bawah 90 darjah | bahagian rata di hujung: 48.4 mm bagi mata alat mengisar muka 45 darjah, walaupun diameter yang dinyatakan ialah 60 mm | separuh bahagian rata di hujung: 24.2 mm |

Ball nose, atau bull-nose dengan jejari selekoh yang besar, pada hadnya meninggalkan rabung sebanyak paling banyak satu persepuluh daripada diameternya.

Jarak sisi antara laluan yang lebih lebar ditolak, dan mesej menyatakannya ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (jarak sisi itu meninggalkan jalur yang tidak dapat dicapai oleh mata alat)). Rotary Offset dan Multi-Axis Rough mempunyai had yang sama.

Apabila **3D Adaptive** beralih kepada Offset rings sebagai sandaran, ia memaparkan amaran **Adaptive fell back to Offset rings** yang mengira satu bagi setiap aras (dan kawasan) yang beralih kepada sandaran. Status pada halaman operasi menyenaraikan setiap nota sandaran di bawah amaran itu: nota tersebut menamakan setiap kawasan dan sebab perancang suai tidak dapat membuat potongan di situ. Contohnya, cangkerang ofset (offset shell) mengekalkan Offset rings kerana gerakan kembali terangkat dalam pelan suai dibuktikan pada satah. Amaran sandaran ini bersifat nasihat sahaja: **pascapemprosesan tidak ditahan**, kerana gelang tersebut masih menjalani pengesahan. Amaran perlanggaran atau amaran pemotongan yang termasuk ke dalam bahagian masih menyekat pascapemprosesan. Untuk mengubah pelan, periksa kawasan yang dinamakan dan laraskan strategi atau parameternya, kemudian jana semula.

**Gerakan penghubung di sebelah baki bahan kerja.** Jika operasi terdahulu meninggalkan bahan kerja pada dinding (contohnya basi pemesinan, atau mata alat yang terlalu lebar untuk sesuatu bucu), gerakan penghubung yang turun di sebelah dinding itu tidak bergerak pantas menembusinya. Ia bergerak pantas ke bawah hingga sedikit di atas baki bahan kerja, tanpa menyentuhnya, dan meneruskan pada kadar suapan terjun, pada garisan yang sama. Bagi mata alat hujung bebola atau bull-nose, bucu mata alat turut diambil kira: pergerakan pantas yang bucu bulatnya akan menyapu melalui baki bahan kerja di sebelah dinding disuap dengan cara yang sama. Nota laluan alat menyatakan hal ini, dan jika dalam atur cara masih ada pergerakan pantas yang melalui bahan kerja sebegitu, Verify menolak pergerakan pantas itu, serta menamakannya.

**Penolakan yang lazim:** "nothing to cut: the model fills the pocket at every level" (tiada apa untuk dipotong: model memenuhi poket pada setiap aras); "nothing left to cut - the operations ahead in the program already machined this area" (tiada lagi yang tinggal untuk dipotong: operasi terdahulu dalam atur cara sudah memesin kawasan ini); "helix radius must be positive and at most the tool radius" (jejari heliks mesti positif dan tidak melebihi jejari mata alat); "optimal load must be in (0, 50] % of the tool diameter" (beban optimum mesti berada dalam julat peratusan diameter mata alat yang dinyatakan); "retract plane sits inside the material" (satah tarik balik berada di dalam bahan).

Apabila masih ada ruang tetapi mata alat tidak muat, mesej penolakan menyatakan diameter mata alat dan basi pemesinan. Gunakan mata alat yang lebih kecil atau kurangkan basi hanya jika kerja itu membenarkannya. Keadaan ini berbeza daripada model yang memenuhi setiap aras, yang tidak mempunyai sasaran untuk dikosongkan.

Sebelum menjana 3D Pocket tegak, CamCraft menyemak sama ada batang atau pemegang alat yang lebih lebar akan sampai ke bahan pada **Bottom of Part Z**. Sentuhan juga ditolak. Mesej menamakan mata alat serta jalur batang atau pemegang alatnya: naikkan Bottom of Part Z atau gunakan mata alat dengan jangkauan lebih panjang. Semakan kedalaman yang konservatif ini tidak mengambil kira ruang sisi atau bahan yang telah dibuang lebih awal, jadi kerja yang dalam boleh ditolak walaupun kelihatan ada kelegaan sisi.

3D Pocket menerima titik permulaan dan titik keluar. Setiap aras turun pada gelang pertamanya di titik yang paling hampir dengan titik permulaan. Baris Zigzag bermula dari hujungnya yang lebih dekat. Operasi berakhir pada gelang terakhirnya di titik yang paling hampir dengan titik keluar. Pilihan titik yang mustahil ditolak, dan mesej menamakannya. Adaptive dan larikan kasar Rest roughing menolak pilihan titik tersebut, dan mesej menamakannya.

Aras bulat di bawah Adaptive menggunakan pilin yang pendek. Hingar pembundaran ofset dalam garis bentuk tidak lagi menghasilkan pelan yang tiga kali terlalu panjang.

Operasi baki bahan (3D Pocket, Multi-Axis Rough, rest 2D Pocket atau 2D Adaptive) menyimulasikan operasi terdahulu dalam tugas latar belakangnya. GUI dan panggilan MCP kekal responsif semasa operasi itu disediakan.

Apabila larikan bermula semula di dalam sesuatu aras selepas lompatan melepasi Retract Z atau Clearance Z (contohnya, di sebelah jauh sebuah pulau), CamCraft menyemak sama ada gerakan pemotongan lurus terdahulu pada atau di bawah kedalaman itu sudah melalui titik mula semula, untuk membuktikan bahawa seluruh cakera mata alat bebas daripada bahan (lengkok tidak membuktikan kelegaan cakera penuh). Jika cakera penuh tidak terbukti bebas dan **Entry** bukan **Plunge**, CamCraft mencuba cara turun berikut mengikut urutan tanpa melintasi gerakan terdahulu atau terjun ke dalam bahan pejal: **Entry** milik operasi itu sendiri (**Helix**, **Ramp** atau **Arc**) dari satah potongan di atas; tanjakan zig-zag di sepanjang larikan (nota `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); atau terjun lurus (nota `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Apabila **Entry** ialah **Plunge** dengan mata alat yang memotong di tengah, atau apabila cakera penuh terbukti bebas, mula semula itu terjun tanpa nota.

Jika **Centre cutting** pada mata alat dimatikan, larikan yang bermula semula di dalam sesuatu aras juga menyemak sama ada gerakan pemotongan terdahulu pada atau di bawah kedalaman itu sudah membersihkan teras mata alat (dalam lingkungan separuh jejari mata alat, atau satu perempat diameter mata alat, dari paksi mula semula). Apabila teras masih berada dalam bahan yang belum dipotong, CamCraft mencuba **Helix** atau tanjakan zig-zag di sepanjang potongan pertama dan menolak operasi itu, serta menamakannya, jika kedua-duanya tidak muat (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Apabila potongan terdahulu sudah membersihkan teras, CamCraft masih mencuba **Helix** atau **Ramp** yang bersih dahulu; jika kedua-duanya tidak muat, ia tidak menolak operasi itu dan terjun di atas teras yang sudah dibersihkan dengan nota `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Muka yang dipilih mengehadkan pengosongan.** 3D Pocket dengan pemilihan muka mengosongkan hanya tapak muka yang dipilih, yang dicari dengan cara 3D Finish mencarinya dan dipangkas kepada kawasan pemesinan. Pemilihan yang tidak dapat mengehadkan pengosongan ditolak dengan mesej yang menamakannya, dan tidak dibaca sebagai keseluruhan model: tiada muka, dinding yang dilihat dari tepinya di sepanjang paksi mata alat, pilihan pada beberapa model, atau tapak di luar kawasan pemesinan. 3D Pocket tanpa pilihan, atau pada keseluruhan entiti, mengosongkan seluruh model. Poket yang terbuka ke tepi bahagian dipotong melepasi tepi terbukanya, seperti dalam 2D Pocket; takuk yang lebih sempit daripada mata alat ditolak, dan mesej menamakannya.

**Mata alat yang tidak memotong di tengah (mata alat mengisar muka).** CamCraft memasuki setiap aras mengikut urutan ini: dari ruang kosong, jauh daripada bahagian, kemudian suapan masuk secara sisi; jika tidak, tanjakan; tidak sekali-kali terjun ke dalam logam. 3D Pocket bagi keseluruhan model memasuki setiap aras dengan terjun di ruang kosong di luar bahan kerja bagi setiap mata alat sebegitu, pada pelan Adaptive, dan pada Offset rings serta Waterline yang dimulakan **Outside**. **Stock to leave** melebarkan jalur ruang kosong itu, jadi sesuatu aras masih dimasuki dari ruang kosong apabila basi pemesinan ditinggalkan. Di dalam sesuatu aras, larikan yang bermula semula selepas diangkat mula-mula turun di hujung terdekat, dalam jarak satu diameter mata alat, bagi potongan lurus terdahulu, iaitu tempat cakera sudah bersih, dan menyuap masuk dari situ; jika tiada hujung sebegitu yang terbukti, peraturan kemasukan di atas kekal terpakai. Gerakan penghubung sambungan atau mula semula tidak sekali-kali melintasi suapan yang sudah dibuat pada kedalaman aras itu. Mata alat juga boleh terjun di tempat atur cara terdahulu (atau peringkat baki bahan operasi itu sendiri, dalam larikan kasarnya) sudah membersihkan segala-galanya di bawah cakeranya, jadi mata alat mengisar muka yang membuat kemasan akhir selepas larikan kasar terjun terus di tempat larikan kasar sudah membuang bahan kerja, dan bukannya menanjak turun dari atas.

Pada aras Offset rings dan Waterline yang dimulakan **Outside**, gelang yang dicapai oleh ruang kosong di sebelah bahan kerja dimasuki dari sisi: mata alat turun di ruang kosong di sebelah bahan kerja dan masuk secara lurus dari tepi bahan kerja yang terdekat, sebagai ganti tanjakan atau heliks. Gerakan masuk ini hanya digunakan apabila ia terbukti bebas terhadap seluruh garis bentuk bahan kerja dan tidak melintasi potongan aras itu sendiri; jika tidak, gelang itu mengekalkan kemasukan di atas. Gelang pada aras ini dipascaproses sebagai lengkok yang dipadankan, bukan sebagai banyak garisan pendek.

Apabila **Entry positions (pre-drilled)** dihidupkan, setiap aras bagi tangga aras biasa terjun lurus ke bawah melalui lubang gerudi yang terbukti daripada operasi Drill terdahulu dalam persediaan yang sama; lihat [Kemasukan pragerudi](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Larikan kasar poket 3D CamCraft dengan aras Waterline yang membuang bahan kerja di atas permukaan kubah melengkung](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Kes contoh**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Pandangan larikan kemasan akhir selari yang mengikut permukaan melengkung.](../../../operation-paths.svg#Finish3D)

**Kegunaan:** kemasan akhir permukaan 3D dengan pengisar hujung bebola, mengikut toleransi yang dinyatakan. Satu jenis operasi merangkumi setiap corak kemasan akhir; pilih corak mengikut bentuk kawasan. Gunakannya selepas 3D Pocket membuat larikan kasar pada bahagian itu.

**Pilihan:** tidak diperlukan; laluan alat meliputi keseluruhan model. Dengan tetapan Boundary, laluan alat bagi keseluruhan model dipangkas kepada kawasan itu, dan ia keluar serta masuk semula melalui satah kelegaan.

**Do not touch** pada **Geometry > Boundary > Boundaries** turut melindungi muka model atau rantaian tepi dalam 3D Finish. Pilih **Pick protected**, pilih item berkenaan, pilih **Done**, tetapkan **Clearance**, kemudian **Apply**. CamCraft mengehadkan kawasan kemasan supaya keseluruhan pemasangan mata alat (bahagian seruling pemotong, batang dan pemegang alat) tidak menyentuhnya dari kedalaman potongan hingga ke satah kelegaan. Nilai Clearance ditambah pada **Stock to leave** yang positif. Semakan akhir merangkumi potongan, kemasukan, angkatan dan gerakan penghubung pantas; laluan alat yang tidak selamat ditolak dan tidak boleh dipascaproses. Item yang dilindungi kekal diserlahkan semasa operasi itu dipilih.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Top Z / Bottom Z | bahagian atas model / bahagian bawah model: satah gelang pertama dan satah aras terakhir |
| Ketinggian | Lompatan di bawah ketinggian kelegaan (Z tarik balik) | mati |
| Laluan | Corak | Parallel |
| Laluan | Ketinggian rabung | 0.05 |
| Laluan | Toleransi perentas | Auto: suku daripada Cusp height |
| Laluan | Jarak sisi antara larikan | Auto: daripada Cusp height dan mata alat mengikut hukum scallop |
| Laluan | Langkah minimum | Auto |
| Laluan | Tanjakan antara garisan / Kemasukan gelang bertanjakan | mati / mati |
| Laluan | Sudut tanjakan (semasa menanjak) | 45° |
| Laluan | Jarak sisi curam (Steep and shallow sahaja) | Auto |
| Laluan | Bebola rujukan (Pencil sahaja) | Tiada: setiap bucu cekung |
| Kadar suapan | Larikan sempadan dahulu (Parallel sahaja) | mati |
| Kadar suapan | Hantaran sempadan (dengan larikan sempadan) | Auto: hantaran operasi itu |

**Boundary pass first** membuat satu larikan potongan di sepanjang tepi raster Parallel sebelum garisannya, pada **Boundary feed** (hantaran sempadan). Setiap garisan kemudian bermula dalam bahan yang sudah dipotong oleh larikan itu, maka ia hanya mengambil jarak sisinya sahaja. Larikan itu mengikut segi empat tepat di sekeliling garisan raster. Ia mempunyai had berikut:

- Ia berjalan dengan corak Parallel sahaja. Setiap corak lain ditolak semasa kotak itu ditandakan.
- Ia memerlukan mata alat bebola. Pengisar hujung rata atau bull-nose ditolak semasa kotak itu ditandakan.
- Segi empat tepat itu mestilah tepi kawasan yang dibuat potongan oleh garisan tersebut. Kawasan bulat atau berbentuk L, atau arah yang diputar menjauhi sisi kawasan, ditolak: larikan itu akan meninggalkan sebahagian daripada tepi tanpa dipotong. Mesej itu menyebut titik yang tidak dicapai oleh larikan.
- Titik mula dan titik keluar ditolak semasa kotak itu ditandakan.
- Tetapan sempadan, muka yang dipilih dan item **Do not touch** memangkas larikan itu seperti setiap gerakan lain. Larikan itu tidak mengikut tepi yang dihasilkan oleh tetapan, muka atau item tersebut. Jika tetapan, muka atau item itu memangkas masuk ke dalam raster, operasi ditolak semasa kotak itu ditandakan: longgarkannya, atau nyahtanda kotak tersebut.

Nyahtanda kotak itu untuk menjana operasi tanpa larikan tersebut.

**Chord tolerance** (toleransi perentas) mengehadkan ralat apabila garisan dan lengkok yang disuaikan mengikut model. Ia berasingan daripada **Cusp height**, yang mengawal jarak antara larikan. Baris itu disembunyikan untuk Pencil, Corner dan Geodesic, yang tidak menggunakan tetapan ini.

Bagi corak yang menambah gelang dinding selepas larikan pada permukaan landai, **Passes > Steep flanks** secara lalai ialah **Waterlines**. Pilih **Leave uncut** (`waterlines: false`) untuk melangkau gelang pada sisi yang lebih curam daripada 45°. Operasi itu memberi amaran bahawa sisi curam kekal tidak dipotong. Semak baki bahan kerja sebelum operasi seterusnya. Penjanaan menolak operasi itu jika tiada potongan pada permukaan landai. Waterline, Blend dan Morph memerlukan gelang tersebut.

**Fill openings** adalah **Off** secara lalai: laluan alat mengikut model, termasuk lubang dan segalanya. Berikan satu lebar, dan lubang serta poket tertutup yang tidak boleh dimasuki oleh cakera selebar itu ditutup dengan penutup pada bibirnya, supaya larikan melintas di atasnya dan dindingnya kekal tidak dipotong. Penutup itu mengikut permukaan di sekeliling merentasi bukaan, supaya larikan kekal licin di atasnya. Jika bibir terlalu tinggi, terlalu lebar atau mempunyai terlalu sedikit titik untuk penyuaian itu, bukaan kekal dengan penutup rata, dan nota laluan alat menyatakan berapa bukaan yang demikian. Semakan gouge (pemotongan yang termasuk ke dalam bahagian) masih menggunakan model sebenar. Geodesic, Pencil dan Corner tidak boleh mengisi bukaan dan ditolak dengan namanya disebut dalam mesej; nyahtanda **Fill openings** atau pilih corak lain.

Dengan **Ramp ring entries** dihidupkan, tanjakan gelang yang tidak dapat dibuat menyebabkan operasi ditolak; ia tidak digantikan dengan terjunan lurus, kerana tiada apa-apa yang membuktikan bahawa terjunan itu bebas daripada baki bahan kerja. Mesej penolakan menyebut ketinggian tanjakan yang ditolak ("ramp entry at z ... refused"). Gunakan cara hampiran bebas halangan yang terbukti atau strategi kemasan lain.

**Gap link** (`gap_link`) memilih cara 3D Finish merentasi celah antara larian permukaan. **Jump**, iaitu lalai, mengekalkan lompatan tarik balik. **Straight** mencuba gerakan penghubung pada kadar suapan di ketinggian hujung larian dan menyemak sapuan bebola terhadap model. Jika garisan itu akan membuat potongan pada model, CamCraft mengekalkan penghubung Jump. Oleh itu, Straight tidak menjamin hantaran berterusan merentasi setiap celah. Pilihan ini terpakai pada larian raster; gelang geodesik mengekalkan lompatannya. Projek lama mengekalkan Jump.

Dengan **Hop below clearance (Retract Z)** dihidupkan, gerakan penghubung antara dua gelang pada aras yang sama bergerak pada ketinggian tarik balik. CamCraft menyemak penghubung itu terhadap model dengan sapuan bebola. Jika penghubung itu akan menyentuh model, ia sebaliknya bergerak pada ketinggian kelegaan. Hanya ketinggian penghubung itu yang berubah. Penghubung yang tidak menyentuh model mengekalkan ketinggian tarik balik. Penurunan ke gelang seterusnya disemak dari ketinggian yang digunakan oleh penghubung itu.

Dengan ball-nose, tiada kedalaman pemotongan (stepdown): aras turun sebanyak 2 x sqrt(jejari mata alat x Cusp height), maka cusp di bawah bebola adalah lebih kurang sama dengan Cusp height (tinggi sedikit daripada nilai itu pada Cusp height yang kasar).

**Pengisar hujung rata atau bull-nose (Waterline sahaja).** Pilih corak Waterline dan nyatakan **Stepdown**. Setiap aras dari Top hingga Bottom dibuat potongan sebagai gelung penuh mengelilingi bahagian itu dengan gerakan lurus, yang dirancang dengan bentuk mata alat itu sendiri, maka permukaan landai antara aras mengekalkan kesan tangga. Mata alat bergerak pantas tidak lebih rendah daripada 1 mm di atas puncak model dan bahan kerja, dan turun serta naik dari situ pada kadar suapan. Aras dirancang pada jejaring yang diimport dan disemak terhadapnya, sama seperti aras bagi mata alat bebola: jejaring STEP lalai boleh berada sehingga 0.005 mm di dalam permukaan sebenar, maka laluan alat yang tidak menyentuh jejaring boleh masuk ke dalam CAD sehingga sejauh itu. Verify menyemak potongan ini untuk gouge dengan mata alat sebenar dan mengukur bahan kerja yang ditinggalkannya. Kesan tangga antara aras dipaparkan sebagai nota scallop dan tidak menahan pascapemprosesan, maka Waterline yang bersih boleh dipascaproses. Bahan kerja di bucu yang lebih sempit daripada mata alat disebut dalam mesej ("... mm left near move <n> where the flat or bull-nose cannot form the model") dan menahan pascapemprosesan: gunakan mata alat yang jejarinya muat dengan bucu itu. Setiap corak lain menolak mata alat ini dengan namanya disebut dalam mesej. Pengisian bukaan, kemasukan bertanjakan, penghubung celah lurus, toleransi perentas yang dinyatakan, tetapan kawasan, muka yang dipilih, item 'Do not touch' dan pilihan titik mula atau keluar juga ditolak untuk mata alat ini dengan namanya disebut dalam mesej.

![Larikan kemasan akhir selari 3D CamCraft mengalir dengan licin di atas kubah sfera dengan mata alat ball-nose](../../../images/guide/op-3d-finish-parallel.png)

Corak-corak tersebut, mengikut urutan senarai Pattern:

- **Waterline:** gelang aras pada dinding sahaja.
- **Parallel**, **Parallel - multi**, **Scallop:** garisan di atas permukaan landai dahulu (sepanjang satu paksi, kedua-dua paksi, atau pepenjuru), kemudian gelang mengerjakan dinding. **Ramp** ialah Parallel dengan kemasukan condong sentiasa dihidupkan.
- **Radial**, **Spiral**, **Morphed spiral:** perentas melalui pusat, satu lengkung yang melingkar ke dalam, atau lengkung itu dengan jarak mengikut kecerunan di bawahnya.
- **Contour**, **Project:** gelung sepusat daripada garis bentuk model, atau garis bentuk itu yang diangkat ke atas permukaan.
- **Steep and shallow:** gelang tidak memasuki permukaan landai, dan dinding menggunakan jaraknya sendiri (Jarak sisi curam).
- **Blend:** garisan meliputi permukaan landai dan gelang meliputi setiap larian pada permukaan yang melebihi 30 darjah, maka jalur sehingga 45 darjah mendapat potongan daripada kedua-duanya dan kesan tangga di sempadan dicukur.
- **Flat:** permukaan dasar rata sahaja.
- **Pencil**, **Corner:** sepanjang setiap bucu cekung, membersihkan apa yang ditinggalkan di situ oleh bebola rujukan yang lebih besar (Pencil) atau oleh bebola operasi itu sendiri (Corner).
- **Geodesic:** gelang yang mara keluar dari tepi terbuka model di sepanjang permukaan. Pepejal tertutup tidak mempunyai tepi terbuka dan ditolak.
- **Morph:** gelang waterline serta satu panduan di pertengahan antara setiap pasangan aras.
- **Flow:** garisan mengikut arah ira permukaan itu sendiri; pada permukaan tanpa ira, ia menjadi raster lurus.

**Penolakan yang lazim:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (operasi kemasan memerlukan mata alat ball-nose); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (mata alat itu ialah pengisar hujung rata, sedangkan corak Parallel membuat potongan dengan ball-nose: pilih corak Waterline dan nyatakan kedalaman pemotongan, atau gunakan ball-nose); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (tetapkan kedalaman pemotongan); "3D finish tolerance ... mm reaches the scallop ceiling" (toleransi kemasan mencapai siling scallop); "no surface reaches within one ball radius of the requested depths" (tiada permukaan berada dalam lingkungan satu jejari bebola daripada kedalaman yang diminta); "... needs ... levels (cap ...): refine the spacing or the tolerance" (bilangan aras melebihi had: perhalusi jarak atau toleransi); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (bilangan garisan raster melebihi had: besarkan jarak sisi atau toleransi); "geodesic needs an open boundary to march from - this model is a closed shell" (geodesik memerlukan sempadan terbuka sebagai titik mula); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (tiada permukaan dasar rata ditemui dalam kedalaman yang diprogramkan); "pencil reference diameter ... does not exceed the op's ball" (diameter rujukan pencil tidak melebihi bebola operasi itu).

3D Finish menerima titik permulaan dan titik keluar. Kedua-duanya memilih penjuru raster Parallel tempat pemotongan bermula dan tempat larikan terakhirnya berakhir. Pilihan yang tidak dapat dipatuhi oleh raster akan ditolak, dan mesej penolakan menamakan pilihan itu. Larikan kemasan akhir yang berakhir pada dinding boleh membuat tarik balik: semakan tidak lagi membaca tarik balik itu sebagai pergerakan pantas di dalam bahagian.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Paparan laluan mata alat pemotong yang mengikut tepi terdedah sebuah model 3D.](../../../operation-paths.svg#Deburr)

**Untuk:** membuat serongan kecil (edge break) pada tepi terdedah model dengan pemotong kisar serong (chamfer mill): bibir model terbuka, atau lipatan cembung tempat dua muka bertemu. Kon terletak pada serongan kecil itu. Pilih operasi ini berbanding 2D Chamfer untuk serongan ringan pada tepi model itu sendiri pada sebarang ketinggian; pilih 2D Chamfer untuk serong dengan lebar dan sudut yang dinyatakan pada tepi yang dipilih.

**Pilihan:** rantaian tepi memilih hanya tepi terdedah pada rantaian tersebut. Dengan seluruh model, atau pilihan yang tidak mengandungi rantaian tepi, Deburr mencari tepi secara automatik. Pilihan muka menamakan model; pilihan itu tidak mengehadkan pergerakan mata alat kepada muka tersebut. Tetapan sempadan ditolak: tiada kawasan untuk disempadankan. Tetapan saiz dan bilangan larikan berada pada Geometry; tiada tab Passes atau Lead in / Lead out yang berasingan.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Mod pematahan | Constant width (atau Constant depth) |
| Geometri | Lebar serongan tepi (edge break) | 0.5; dipaparkan dalam mod Constant width |
| Geometri | Kedalaman pematahan | 0.25; dipaparkan dalam mod Constant depth |
| Geometri | Profil pematahan | Chamfer, iaitu serong (Round ditolak dengan pemotong kisar serong (chamfer mill) semasa) |
| Geometri | Bilangan larikan | 1 (1 hingga 100) |
| Geometri | Sudut tepi minimum | 40 darjah untuk operasi baharu |
| Geometri | Langkau lubang bulat | mati; diameter lubang minimum dan maksimum adalah pilihan |
| Geometri | Tepi tidak terjangkau | Langkau dengan nota (atau Tolak) |
| Ketinggian | Window Top Z / Window Bottom Z | bahagian atas model / bahagian bawah model |
| Kadar suapan | Kadar suapan / Kadar suapan terjun | 1200 / 300 |

Pada **Geometry**, **Constant width** mengekalkan **lebar perentas** serong merentasi tepi itu. **Constant depth** mengekalkan kedalaman serenjang dari tepi asal ke muka serong. Kedua-duanya bukan ofset Z langsung bagi hujung mata alat: CamCraft mencari titik sentuhan kon dengan kedua-dua muka yang bersebelahan. Bibir terbuka menggunakan muka kedua maya yang ortogon. Muka yang tidak mempunyai sentuhan kon yang sah akan ditolak, bukannya diberi pemotongan anggaran.

Contohnya, perentas 0.5 mm pada tepi 90 darjah mempunyai kedalaman serongan tepi (edge break) serenjang 0.25 mm. Tetapkan **Number of passes** kepada 2 untuk mencapai serongan itu dalam dua langkah yang sama saiz, dari cetek ke saiz penuh. Setiap larikan membuat tarik balik ke ketinggian kelegaan sebelum masuk semula. **Constant width** melangkau baji yang lebih tajam daripada 30 darjah; **Constant depth** melangkau baji yang lebih rata daripada 150 darjah. Nota laluan alat melaporkan tepi yang dilangkau ini.

Satah **Window Top Z / Window Bottom Z** mengehadkan hujung mata alat, bukan tepi itu sendiri. Tepi yang terkeluar dari tetingkap dipendekkan di sepanjang garisnya sendiri supaya hanya bahagian di dalam tetingkap yang tinggal. Setiap larikan mesti muat: "a pass leaves the tip window" bermaksud lebarkan tetingkap atau gunakan lebih sedikit larikan. **Round** kekal tidak tersedia dengan pemotong kisar serong (chamfer mill) berkon tajam: "a Round break profile needs a ball-tipped cutter"; pilih **Chamfer**.

**Perubahan fail yang tidak serasi:** format projek versi 76 menyimpan cara baharu untuk menyatakan saiz serongan tepi (edge break). Memuatkan Deburr versi 75 atau lebih awal mendarabkan lebar lamanya dengan sqrt(2), menukarkan jarak undur lama kepada lebar perentas pada tepi 90 darjah, dan memilih satu larikan Chamfer (serong) Constant width. Contohnya, lebar lama 0.5 mm menjadi kira-kira 0.7071 mm. Binaan yang lebih lama tidak dapat membaca format projek yang lebih baharu; simpan salinan lama jika perlu dan jana semula Deburr untuk menyemak sentuhan muka sebenarnya sebelum menjalankan pascapemproses.

Pada Geometry, **Exclude the picked edges** menambahkan rantaian tepi yang dipilih ke senarai pengecualian. Tepi yang dikecualikan kekal tajam, termasuk apabila tepi itu juga dipilih untuk dipotong. Rantaian dikecualikan yang hilang akan ditolak, dan mesej penolakan menamakan rantaian itu.

Sudut tepi minimum membuang lipatan cembung yang cetek daripada set tepi automatik. Penapis lubang membiarkan bibir lubang bulat yang dikenali dalam julat diameter yang dinyatakan. Kedua-dua penapis ini tidak membuang tepi yang dipilih secara jelas. Setiap kumpulan yang dilangkau menghasilkan satu nota laluan mata alat pemotong. Fail lama yang tiada sudut minimum mengekalkan sifar darjah, jadi set tepi automatiknya tidak berubah. Pilihan rantaian tepi yang disimpan kini membuat pemotongan pada tepi tersebut sahaja dan mesti dijana semula sekali.

**Unreachable edges** menentukan cara menangani tepi yang lebih curam daripada yang dapat dicapai oleh kon. **Skip with note** membiarkan tepi itu dan melaporkan bilangan yang dilangkau. **Refuse** menghentikan penjanaan, menyatakan bilangannya dan tidak meninggalkan sebarang laluan mata alat pemotong. Tepi di luar tetingkap ketinggian tidak dikira. Baca nota sebelum menjalankan pascapemproses.

**Penolakan lazim:** "Deburr rides its cone over the edge - it needs a chamfer mill"; "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute"; "deburr found no exposed edge inside the programmed window"; "deburr clearance plane below the window top - the plunge would start inside the cut".

Deburr menerima titik permulaan dan titik keluar. Rantaian yang paling dekat dengan titik permulaan dipotong dahulu, bermula dari hujungnya yang terdekat. Pemotongan rantaian yang paling dekat dengan titik keluar dibuat terakhir. Pilihan yang mustahil akan ditolak, dan mesej penolakan menamakan pilihan itu. Ini termasuk titik permulaan dan titik keluar pada satu rantaian sedangkan masih ada rantaian lain.

## Pada model berketepatan dikurangkan

Model STEP yang diimport dengan lebih kasar daripada yang dijanjikan oleh pengimport ditandakan sebagai berketepatan dikurangkan. 3D Pocket dan 3D Finish masih disemak terhadapnya, dengan toleransi yang diketatkan mengikut sejauh mana model itu lebih kasar: lebih ketat, tidak sekali-kali lebih longgar. Apabila lebihan kekasaran itu menghabiskan keseluruhan sesuatu toleransi (bagi 3D Finish, Cusp height miliknya sendiri), pascapemproses menolak operasi tersebut: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Semakan Deburr belum lagi membaca lebihan itu, maka Deburr ditolak pada mana-mana model berketepatan dikurangkan: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
