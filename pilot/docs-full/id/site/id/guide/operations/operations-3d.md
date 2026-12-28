+++
title = "Operasi frais 3D"
description = "Satu bagian untuk setiap jenis frais 3D: kegunaannya, pengaturan utama dan nilai bawaannya, apa yang dipilihnya, dan penolakan yang paling mungkin Anda temui."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini adalah referensi untuk jenis-jenis dalam grup **Milling 3D** pada ribbon [operasi](@/guide/operations/_index.md): 3D Pocket, 3D Finish, dan Deburr. Untuk tab-tabnya sendiri dan apa yang dipilih oleh sebuah klik, lihat halaman tersebut; untuk arti penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dinyatakan dalam mm (inci dalam dokumen inci), kecepatan pemakanan dalam mm/min (in/min). Nilai bawaan di bawah ini adalah nilai awal operasi yang baru dibuat: kecepatan pemakanan 1200, kecepatan pemakanan plunge 300, climb milling aktif, clearance 25 di atas permukaan atas benda kerja, atas pada bagian atas model, bawah pada bagian bawah model, kedalaman potong 5, dan step over 3. Operasi yang diubah jenisnya mempertahankan angka yang sudah dimilikinya. 3D Pocket baru yang dibuat dengan pahat menetapkan ukuran heliks masuknya sebesar 0.4 x radius pahat, dibulatkan ke 0.01 mm dan dibatasi hingga radius pahat. Tanpa pahat, radius heliks awal adalah 1.

Ketiga jenis ini bekerja berdasarkan model itu sendiri: area kerjanya adalah bayangan model dilihat dari atas, sedangkan level, permukaan, dan tepinya berasal dari faset model. Deburr dapat mempersempit kumpulan tepinya dengan rantai yang dipilih, seperti dijelaskan di bawah. 3D Pocket dan 3D Finish menerima pengaturan Boundary pada tab Geometry (containment, offset, batas tambahan) untuk mengerjakan area yang lebih kecil; **3D Pocket** juga mendukung muka dan tepi terlindung **Do not touch** (menjaga mata sayat, shank, dan pemegang pahat tetap bebas darinya pada setiap pemotongan, gerakan masuk, pengangkatan shell, lintasan material sisa, dan gerakan cepat penghubung, sejarak **Clearance** yang dikonfigurasi ditambah **Stock to leave**, dan disorot di viewport selama dipilih). Deburr tidak memiliki area yang perlu dibatasi.

**Perubahan file yang tidak kompatibel:** perlindungan Do not touch menggunakan format proyek versi 73. Build yang hanya membaca versi 72 atau lebih lama menolak file yang lebih baru tersebut, bukan membuang perlindungannya. Proyek lama dimuat dengan perlindungan kosong. Simpan salinan lama jika Anda memerlukan build lama.

Dalam setting benda kerja frais yang diselaraskan dengan komponen, **3D Pocket**, **3D Adaptive**, dan **3D Finish** membaca model, ketinggian, dan kontrol area dalam kerangka setting benda kerja tersebut. Muka sumber yang dipilih dan kontrol Boundary didukung di sana. Hal ini tidak mengaktifkan kemiringan bidang operasi atau jenis lain yang belum diverifikasi; semuanya tetap mendapat penolakan yang menyebut namanya. Lihat [Setups](@/guide/set-up/setups.md).

Setiap jenis memeriksa pahatnya: 3D Pocket memotong dengan end mill datar, ball-nose, atau bull-nose, 3D Finish dengan ball-nose (atau, hanya pada pola Waterline, end mill datar atau bull-nose), Deburr dengan chamfer mill. Pahat yang salah ditolak dengan menyebut namanya ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), dan dokumen tanpa pahat yang sesuai akan diberi tahu agar menambahkannya ke pustaka pahat.

Biru menunjukkan gerakan operasi; garis putus-putus jingga menunjukkan pendekatan dan penarikan; abu-abu menunjukkan benda kerja. Skema ini bukan jalur NC hasil pembuatan dan tidak memiliki skala.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Contoh kasus**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Tampilan lintasan roughing pada level-level berurutan di sekeliling model 3D.](../../../operation-paths.svg#Pocket3D)

**Kegunaan:** roughing komponen 3D level demi level, dari Top Z turun ke Bottom Z. Pada setiap level, pahat membersihkan area di sekeliling bahan yang menjulang di atas level tersebut, sehingga level-level mengikuti bentuk model, bukan satu dasar datar. Pilih operasi ini daripada 2D Pocket jika komponen berbentuk 3D, dan sisakan allowance pada benda kerja untuk diambil oleh 3D Finish.

**Yang dipilih:** tidak perlu memilih apa pun; operasi ini melakukan roughing di sekeliling seluruh model. Operasi yang mendahuluinya dalam program ikut diperhitungkan: operasi ini hanya memotong di tempat yang bahannya masih tersisa dari operasi-operasi tersebut.

Lintasan roughing seluruh model membersihkan sampai ke garis kontur benda kerja, termasuk benda kerja yang jauh di luar siluet model. Pada takik dengan sisi terbuka, lintasan berjalan melewati tepi terbuka sehingga tidak meninggalkan punggungan selebar radius pahat. Komponen lain tetap terlindungi; lintasan yang memotong salah satunya menghasilkan peringatan dan tidak dapat di-post. Area yang dipilih dan area yang dikendalikan Boundary tetap mengikuti batas yang ditetapkan. **3D Adaptive** menggunakan lintasan roughing yang sama ini dengan strategi adaptive-nya.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Kedalaman potong | 5 |
| Heights | Lompatan di bawah clearance (Retract Z) | nonaktif: setiap gerakan penghubung naik ke Clearance Z |
| Lintasan | Step over | 3 |
| Lintasan | Allowance | 0 |
| Lintasan | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Lintasan | Lintasan dimulai di | Auto (Inside, Outside: dibaca oleh Waterline, Offset rings, dan level fallback Adaptive) |
| Lintasan | Optimal load (% dari D) | sekitar 14.6 (digunakan oleh Adaptive dan Offset rings) |
| Lintasan | Method (hanya Adaptive) | Spiral (Trochoidal) |
| Lintasan | Offset shells | nonaktif |
| Lintasan | Rest roughing | nonaktif |
| Lintasan | Feed optimization (optimasi kecepatan pemakanan) | nonaktif |
| Lead in / Lead out | Gerakan masuk | Helix, radius sesuai ukuran pahat (1 tanpa pahat); Plunge, Ramp, dan Arc juga tersedia |
| Lead in / Lead out | Between passes / Between levels | Keep down / Clearance plane (bidang clearance) |

Adaptive merencanakan setiap level dengan beban tetap; level yang ditolak perencananya dipotong dengan Offset rings, dan lintasan menyatakannya. Level semacam itu memulai cincinnya sesuai pengaturan **Pass starts at** (Inside atau Outside); dengan Auto, level tersebut mempertahankan urutan Offset rings, dan catatan lintasan menyebutkan sisinya. Pada Adaptive, **Method** memilih Spiral atau Trochoidal. Trochoidal membersihkan setiap level dengan putaran-putaran melingkar yang tetap berada di dalam area level tersebut. Putaran-putaran itu masuk melalui heliks boring masing-masing dan terhubung melalui bidang retract, sehingga pengaturan Entry dan pengaturan gerakan penghubung tidak dibaca pada level trochoidal. Level yang tidak dapat dipotong oleh putaran tersebut dipotong dengan rencana Spiral, dan lintasan menyebutkan Z-nya. Offset shells dan Rest roughing tetap menggunakan Offset rings. **Offset shells** membuat cincin mengikuti permukaan model di antara level, sehingga dinding curam dipotong seperti waterline, bukan berbentuk anak tangga. **Rest roughing** menambahkan rangkaian lintasan penutup pada setengah langkah untuk bahan yang masih ditinggalkan oleh level-level tersebut. **Feed optimization** memperlambat gigitan yang lebih berat hingga di bawah kecepatan pemakanan terprogram (tidak pernah di atasnya).

**Step over terlebar.** Step over yang lebih lebar daripada yang dapat dibersihkan ujung pahat menyisakan punggungan di antara baris-baris Zigzag dan Auto, atau sebuah tiang bahan yang tidak terpotong di tengah cincin-cincin Waterline. Karena itu, batasnya bergantung pada ujung pahat, dan cincin menerima setengah dari step over baris:

| Alat | Zigzag dan Auto | Waterline |
|---|---|---|
| End mill tegak lurus (square) | diameter | setengah diameter |
| Bull-nose | bagian datar (diameter dikurangi dua radius sudut) atau 0.6 dari diameter, yang lebih besar | setengahnya |
| Ball nose | 0.6 dari diameter | 0.3 dari diameter |
| Pisau frais indexable dengan sudut masuk (lead angle) di bawah 90 derajat | bagian datar di ujung: 48.4 mm untuk pisau frais muka 45 derajat, meskipun diameter yang dinyatakan adalah 60 mm | setengah bagian datar di ujung: 24.2 mm |

Ball nose, atau bull nose dengan radius sudut yang besar, pada batasnya menyisakan punggungan paling tinggi sepersepuluh diameternya.

Step over yang lebih lebar ditolak dengan pesan yang menyebutkannya ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (step over tersebut menyisakan jalur yang tidak dapat dijangkau pahat; disertai nilai paling besar untuk strategi tersebut)). Rotary Offset dan Multi-Axis Rough memiliki batas yang sama.

Ketika **3D Adaptive** beralih ke cadangan Offset rings, operasi ini memunculkan peringatan **Adaptive fell back to Offset rings** yang menghitung satu untuk setiap level (dan area) yang beralih. Status pada halaman operasi mencantumkan setiap catatan peralihan di bawah peringatan tersebut: catatan itu menyebutkan setiap area dan mengapa perencana adaptive tidak dapat memotongnya. Misalnya, offset shell tetap memakai Offset rings karena gerakan kembali terangkat pada rencana adaptive dibuktikan pada sebuah bidang. Peringatan peralihan ini bersifat saran: **posting tidak ditahan**, karena ring-ring tersebut tetap menjalani verifikasi. Peringatan tabrakan atau gouge tetap memblokir posting. Untuk mengubah rencana, periksa area yang disebutkan dan sesuaikan strategi atau parameternya, lalu buat ulang.

**Gerakan penghubung di samping sisa benda kerja.** Jika operasi sebelumnya meninggalkan sisa benda kerja pada dinding (misalnya allowance, atau pahat yang terlalu lebar untuk sebuah sudut), gerakan penghubung yang turun di samping dinding itu tidak menembusnya dengan gerakan cepat. Gerakan itu turun dengan gerakan cepat sampai tepat di atas sisa benda kerja, lalu melanjutkan dengan kecepatan pemakanan plunge, pada garis yang sama. Pada pahat ball atau bull-nose, sudut pahat juga diperhitungkan: gerakan cepat yang sudut membulatnya akan menyapu sisa benda kerja di samping dinding dijalankan dengan kecepatan pemakanan dengan cara yang sama. Catatan lintasan menyatakan hal ini, dan Verify menolak, dengan menyebutkannya, gerakan cepat menembus sisa benda kerja seperti itu yang masih ada dalam program.

**Penolakan yang umum:** "nothing to cut: the model fills the pocket at every level" (tidak ada yang dipotong: model mengisi pocket di setiap level); "nothing left to cut - the operations ahead in the program already machined this area" (tidak ada lagi yang dipotong: operasi sebelumnya dalam program sudah memesin area ini); "helix radius must be positive and at most the tool radius" (radius heliks harus positif dan paling besar sama dengan radius pahat); "optimal load must be in (0, 50] % of the tool diameter" (beban optimal harus berada dalam rentang persentase diameter pahat yang diizinkan); "retract plane sits inside the material" (bidang penarikan berada di dalam bahan).

Jika ruang masih tersisa tetapi pisau tidak muat, pesan penolakan menyebutkan diameter pahat dan allowance. Gunakan pahat yang lebih kecil atau kurangi allowance hanya jika pekerjaan mengizinkannya. Ini berbeda dengan model yang mengisi setiap level, yang tidak memiliki target untuk dibersihkan.

Sebelum membuat 3D Pocket tegak, CamCraft memeriksa apakah shank atau pemegang pahat yang lebih lebar akan mencapai bahan pada **Bottom of Part Z**. Persentuhan juga ditolak. Pesannya menyebutkan pahat dan bagian shank atau pemegang pahatnya: naikkan Bottom of Part Z atau gunakan pahat dengan jangkauan lebih panjang. Pemeriksaan kedalaman yang konservatif ini tidak memperhitungkan ruang ke samping atau bahan yang sudah dibuang sebelumnya, sehingga pekerjaan yang dalam dapat ditolak bahkan ketika tampaknya ada jarak aman di samping.

3D Pocket menerima titik awal dan titik keluar. Setiap level turun pada ring pertamanya di titik yang terdekat dengan titik awal. Baris Zigzag mulai dari ujungnya yang lebih dekat. Operasi berakhir pada ring terakhirnya di titik yang terdekat dengan titik keluar. Pilihan titik yang tidak mungkin ditolak dengan pesan yang menyebutkannya. Adaptive dan Rest roughing menolak pilihan titik tersebut dengan pesan yang menyebutkannya.

Level berbentuk bulat pada Adaptive memakai spiral pendek. Noise pembulatan offset pada garis kontur tidak lagi menghasilkan rencana yang tiga kali terlalu panjang.

Operasi rest (3D Pocket, Multi-Axis Rough, rest 2D Pocket, atau 2D Adaptive) menyimulasikan operasi-operasi sebelumnya dalam tugas latar belakangnya. GUI dan panggilan MCP tetap responsif selama operasi tersebut disiapkan.

Ketika sebuah lintasan mulai kembali di dalam suatu level setelah lompatan melewati Retract Z atau Clearance Z (misalnya, di sisi seberang sebuah island), CamCraft memeriksa apakah gerakan potong lurus sebelumnya pada atau di bawah kedalaman itu sudah melewati titik mulai kembali, untuk membuktikan bahwa seluruh piringan pahat bebas (busur tidak membuktikan bahwa seluruh piringan bebas). Jika seluruh piringan tidak terbukti bebas dan **Entry** bukan **Plunge**, CamCraft mencoba cara turun berikut secara berurutan tanpa melintasi gerakan sebelumnya atau melakukan plunge ke bahan pejal: **Entry** milik operasi itu sendiri (**Helix**, **Ramp**, atau **Arc**) dari bidang potong di atasnya; ramp zig-zag sepanjang lintasan (catatan `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); atau plunge lurus (catatan `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Ketika **Entry** adalah **Plunge** dengan pahat centre-cutting, atau ketika seluruh piringan terbukti bebas, mulai kembali dilakukan dengan plunge tanpa catatan.

Jika pada pahat **Centre cutting** dimatikan, mulai kembali lintasan di dalam suatu level juga memeriksa apakah gerakan potong sebelumnya pada atau di bawah kedalaman itu sudah membersihkan inti pahat (dalam setengah radius pahat, atau seperempat diameter pahat, dari sumbu mulai kembali). Ketika inti masih berada di bahan pejal, CamCraft mencoba **Helix** atau ramp zig-zag sepanjang potongan pertama dan menolak operasi, dengan pesan yang menyebutkannya, jika keduanya tidak muat (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Ketika potongan sebelumnya sudah membersihkan inti, CamCraft tetap mencoba **Helix** atau **Ramp** yang bersih terlebih dahulu; jika keduanya tidak muat, CamCraft tidak menolak operasi dan melakukan plunge di atas inti yang sudah bersih dengan catatan `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Muka yang dipilih membatasi pembersihan.** 3D Pocket dengan pilihan muka hanya membersihkan tapak muka yang dipilih, yang ditemukan dengan cara seperti 3D Finish menemukannya dan dipotong mengikuti wilayah pemesinan. Pilihan yang tidak dapat membatasi pembersihan ditolak dengan pesan yang menyebutkannya, bukan dibaca sebagai seluruh model: tidak ada muka, dinding yang terlihat dari tepinya sepanjang sumbu pahat, pilihan pada beberapa model, atau tapak di luar area pemesinan. 3D Pocket tanpa pilihan, atau pada seluruh entitas, membersihkan seluruh model. Pocket yang terbuka ke tepi komponen dipotong melewati tepi terbukanya, seperti pada 2D Pocket; takik yang lebih sempit daripada pahat ditolak dengan pesan yang menyebutkannya.

**Pahat yang bukan centre-cutting (frais muka).** CamCraft memasuki setiap level dengan urutan ini: dari ruang kosong, bebas dari komponen, lalu masuk ke samping dengan kecepatan pemakanan; jika tidak, ramp; tidak pernah plunge ke dalam logam. 3D Pocket seluruh model memasuki setiap level dengan plunge di ruang kosong di luar benda kerja untuk setiap pahat semacam itu, pada rencana Adaptive, serta pada Offset rings dan Waterline yang dimulai dari **Outside**. **Stock to leave** melebarkan pita ruang kosong tersebut, sehingga level tetap dimasuki dari ruang kosong ketika allowance ditinggalkan. Di dalam suatu level, mulai kembali lintasan setelah pengangkatan lebih dahulu turun di ujung terdekat, dalam jarak satu diameter pahat, dari potongan lurus sebelumnya, tempat piringan pahat sudah bersih, lalu masuk dari sana dengan kecepatan pemakanan; jika ujung seperti itu tidak terbukti ada, aturan gerakan masuk di atas tetap berlaku. Gerakan penghubung untuk penyambungan atau mulai kembali tidak pernah melintasi gerakan pemakanan (asutan) yang sudah dibuat pada kedalaman level tersebut. Pahat juga boleh melakukan plunge di tempat operasi-operasi sebelumnya dalam program (atau bagian rest milik operasi itu sendiri, pada lintasan kasarnya) sudah membersihkan semua yang ada di bawah piringannya, sehingga frais muka yang melakukan finishing setelah pengkasaran turun lurus di tempat pengkasaran sudah membersihkan benda kerja, alih-alih melakukan ramp dari atas.

Pada level Offset rings dan Waterline yang dimulai dari **Outside**, ring yang terjangkau oleh ruang kosong di samping benda kerja dimasuki dari samping: pahat turun di ruang kosong di samping benda kerja dan masuk lurus dari tepi benda kerja terdekat, sebagai pengganti ramp atau heliks. Gerakan masuk ini hanya digunakan jika terbukti bebas terhadap seluruh garis kontur benda kerja dan tidak melintasi potongan milik level itu sendiri; jika tidak, ring tetap memakai gerakan masuk di atas. Ring pada level-level ini di-post sebagai busur hasil fitting, bukan sebagai banyak garis pendek.

Jika **Entry positions (pre-drilled)** aktif, setiap level pada tangga level biasa melakukan plunge lurus ke bawah pada lubang yang sudah terbukti dari operasi mengebor (Drill) sebelumnya dalam setting benda kerja yang sama; lihat [Gerakan masuk pre-drilled](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Level waterline roughing pocket 3D CamCraft membersihkan benda kerja di atas permukaan kubah melengkung](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Contoh kasus**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Tampilan lintasan finishing paralel yang mengikuti permukaan lengkung.](../../../operation-paths.svg#Finish3D)

**Untuk:** finishing permukaan 3D dengan pahat ball-nose, sampai toleransi yang ditentukan. Satu jenis operasi memuat semua pola finishing; pilih pola sesuai bentuk medannya. Gunakan setelah 3D Pocket melakukan pengkasaran pada komponen.

**Pilihan:** tidak diperlukan; lintasan mencakup seluruh model. Dengan pengaturan Boundary, lintasan seluruh model dipangkas mengikuti area tersebut, serta keluar dan masuk kembali melalui bidang ketinggian aman.

**Do not touch** pada **Geometry > Boundary > Boundaries** juga melindungi muka model atau rantai tepi pada 3D Finish. Pilih **Pick protected**, pilih item-itemnya, pilih **Done**, atur **Clearance**, lalu tekan **Apply**. CamCraft membatasi area finishing sehingga seluruh rakitan pahat (mata potong, shank, dan pemegang pahat) tetap bebas mulai dari kedalaman potong hingga ke bidang aman (clearance). Nilai Clearance ditambahkan ke **Stock to leave** yang positif. Pemeriksaan akhir mencakup pemotongan, gerakan masuk, gerakan angkat, dan gerakan penghubung cepat; jalur yang tidak aman ditolak dan tidak dapat di-post. Item yang dilindungi tetap disorot selama operasi tersebut dipilih.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Z atas / Z bawah | puncak model / dasar model: bidang cincin pertama dan bidang level terakhir |
| Heights | Lompatan di bawah clearance (Retract Z) | nonaktif |
| Lintasan | Pola | Parallel |
| Lintasan | Cusp height | 0.05 |
| Lintasan | Toleransi tali busur | Otomatis: seperempat tinggi cusp |
| Lintasan | Step over | Otomatis: dari tinggi cusp dan pahat menurut hukum scallop |
| Lintasan | Langkah minimum | Auto |
| Lintasan | Ramp antargaris / Gerakan masuk ramp pada cincin | nonaktif / nonaktif |
| Lintasan | Sudut ramp (saat melakukan ramp) | 45° |
| Lintasan | Step over curam (hanya Steep and shallow) | Auto |
| Lintasan | Bola referensi (hanya Pencil) | Tidak ada: setiap sudut cekung |
| Feeds (kecepatan pemakanan) | Lintasan batas lebih dulu (hanya Parallel) | nonaktif |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan batas (dengan lintasan batas) | Otomatis: kecepatan pemakanan operasi |

**Boundary pass first** memotong satu lintasan di sepanjang tepi raster Parallel sebelum garis-garisnya, pada **Boundary feed**. Setiap garis kemudian mulai pada bahan yang sudah dipotong oleh lintasan itu, sehingga hanya mengambil selebar step over-nya. Lintasan itu mengikuti persegi panjang yang mengelilingi garis-garis raster. Batasannya sebagai berikut:

- Fitur ini hanya berjalan dengan pola Parallel. Setiap pola lain ditolak selama kotak centang aktif.
- Fitur ini memerlukan pahat bola. End mill datar atau bull-nose ditolak selama kotak centang aktif.
- Persegi panjang tersebut harus merupakan tepi area yang dipotong oleh garis-garis itu. Area bulat atau berbentuk L, atau arah yang diputar menyimpang dari sisi-sisi area, ditolak: lintasan akan menyisakan sebagian tepi tidak terpotong. Pesannya menyebutkan titik yang tidak dicapai oleh lintasan.
- Titik mulai dan titik keluar ditolak selama kotak centang aktif.
- Pengaturan Boundary, muka yang dipilih, dan item **Do not touch** memotong (clip) lintasan ini seperti setiap gerakan lainnya. Lintasan ini tidak mengikuti tepi yang dibentuknya. Jika semua itu memotong ke dalam raster, operasi ditolak selama kotak centang aktif: longgarkan pembatasan tersebut, atau nonaktifkan kotak centang.

Nonaktifkan kotak centang untuk membuat lintasan pahat operasi tanpa pass tersebut.

**Chord tolerance** membatasi kesalahan saat garis dan busur hasil pencocokan mengikuti model. Nilai ini terpisah dari **Cusp height**, yang mengatur jarak antarlintasan. Baris ini disembunyikan untuk Pencil, Corner, dan Geodesic, yang tidak menggunakan pengaturan ini.

Untuk pola yang menambahkan cincin dinding setelah lintasan di area landai, **Passes > Steep flanks** secara default bernilai **Waterlines**. Pilih **Leave uncut** (`waterlines: false`) untuk melewati cincin pada sisi yang lebih curam dari 45°. Operasi memperingatkan bahwa sisi-sisi curam tersebut tetap tidak terpotong. Periksa sisa benda kerja sebelum operasi berikutnya. Pembuatan jalur menolak operasi jika tidak ada pemotongan di area landai. Waterline, Blend, dan Morph mewajibkan cincin tersebut.

**Fill openings** secara default **Off**: jalur mengikuti model, termasuk lubang-lubangnya. Beri nilai lebar, maka lubang tertutup dan pocket yang tidak dapat dimasuki cakram selebar itu ditutup dengan penutup pada bibirnya, sehingga lintasan melewati bagian atasnya dan dindingnya tetap tidak terpotong. Penutup itu mengikuti permukaan di sekitarnya melintasi bukaan, sehingga lintasan tetap mulus di atasnya. Jika bibirnya terlalu tinggi, terlalu lebar, atau memiliki terlalu sedikit titik untuk pencocokan tersebut, bukaan itu tetap memakai penutup datar, dan catatan jalur menyebutkan berapa banyak yang demikian. Pemeriksaan gouge tetap menggunakan model asli. Geodesic, Pencil, dan Corner tidak dapat mengisi bukaan dan ditolak dengan menyebut namanya; hapus isian **Fill openings** atau pilih pola lain.

Dengan **Ramp ring entries** aktif, ramp cincin yang tidak dapat dibuat menyebabkan operasi ditolak; ramp itu tidak diganti dengan plunge lurus, karena tidak ada yang membuktikan bahwa plunge tersebut bebas dari sisa benda kerja. Pesan penolakan menyebutkan ketinggian ramp yang ditolak ("ramp entry at z ... refused"). Gunakan pendekatan yang terbukti bebas atau strategi finishing lain.

**Gap link** (`gap_link`) menentukan cara 3D Finish melintasi celah di antara jalur-jalur permukaan. **Jump**, nilai default, mempertahankan lompatan dengan penarikan. **Straight** mencoba gerakan penghubung dengan kecepatan pemakanan pada ketinggian ujung pahat di jalur-jalur tersebut dan memeriksa sapuan bola terhadap model. Jika garis itu akan memotong model, CamCraft mempertahankan gerakan penghubung Jump. Karena itu, Straight tidak menjamin gerakan pemakanan yang kontinu melintasi setiap celah. Pilihan ini berlaku untuk jalur raster; cincin geodesic tetap melakukan lompatan. Proyek lama tetap memakai Jump.

Dengan **Hop below clearance (Retract Z)** aktif, gerakan penghubung antara dua cincin pada level yang sama bergerak pada ketinggian penarikan. CamCraft memeriksa gerakan penghubung itu terhadap model dengan sapuan bola. Jika gerakan penghubung itu akan menyentuh model, gerakan tersebut dilakukan pada ketinggian aman (clearance). Hanya ketinggian gerakan penghubung itu yang berubah. Gerakan penghubung yang bebas dari model tetap pada ketinggian penarikan. Gerakan turun ke cincin berikutnya diperiksa dari ketinggian yang digunakan gerakan penghubung tersebut.

Dengan ball-nose tidak ada kedalaman potong: level-level turun sebesar 2 x sqrt(radius pahat x Cusp height), sehingga cusp di bawah bola kira-kira setinggi Cusp height (sedikit lebih besar pada Cusp height yang kasar).

**End mill datar atau bull-nose (hanya Waterline).** Pilih pola Waterline dan tentukan **Stepdown**. Setiap level dari Top sampai Bottom dipotong sebagai loop utuh mengelilingi komponen dengan gerakan lurus, direncanakan dengan bentuk alat potong itu sendiri, sehingga area landai di antara level menyisakan bekas undakan. Pahat melakukan gerakan cepat tidak lebih rendah dari 1 mm di atas puncak model dan benda kerja, lalu turun dan naik dari sana dengan kecepatan pemakanan. Level-level direncanakan pada mesh yang diimpor dan diperiksa terhadapnya, seperti pada pahat bola: mesh STEP default dapat berada hingga 0.005 mm di sebelah dalam permukaan sebenarnya, sehingga jalur yang bebas dari mesh dapat masuk hingga sejauh itu ke dalam CAD. Verify memeriksa gouge pada pemotongan ini dengan alat potong yang sebenarnya dan mengukur sisa benda kerja yang ditinggalkannya. Bekas undakan di antara level ditampilkan sebagai catatan scallop dan tidak menahan post, sehingga Waterline yang bersih dapat di-post. Sisa benda kerja di sudut yang lebih sempit daripada alat potong disebutkan ("... mm left near move <n> where the flat or bull-nose cannot form the model") dan menahan post: gunakan pahat yang radiusnya pas dengan sudut tersebut. Setiap pola lain menolak pahat ini dengan menyebut namanya. Untuk pahat ini, Fill openings, gerakan masuk ramp, gerakan penghubung lurus, toleransi tali busur yang ditentukan, kontrol area, muka yang dipilih, item 'Do not touch', serta pilihan titik mulai atau keluar juga ditolak dengan menyebut namanya.

![Lintasan finishing paralel 3D CamCraft yang mengalir mulus di atas kubah bulat dengan alat potong ball-nose](../../../images/guide/op-3d-finish-parallel.png)

Pola-polanya, sesuai urutan dalam daftar Pattern:

- **Waterline:** cincin level hanya pada dinding.
- **Parallel**, **Parallel - multi**, **Scallop:** garis-garis di area datar lebih dulu (sepanjang satu sumbu, kedua sumbu, atau diagonal), lalu cincin mengerjakan dinding. **Ramp** adalah Parallel dengan gerakan masuk miring yang selalu aktif.
- **Radial**, **Spiral**, **Morphed spiral:** tali busur melalui pusat, satu kurva yang melingkar ke dalam, atau kurva tersebut dengan jarak yang ditentukan oleh kemiringan di bawahnya.
- **Contour**, **Project:** loop konsentris dari garis kontur model, atau garis kontur yang diangkat ke permukaan.
- **Steep and shallow:** cincin tidak masuk ke area landai, dan dinding memakai jaraknya sendiri (step over curam).
- **Blend:** garis-garis mengerjakan area datar dan cincin mengerjakan setiap jalur pada area dengan kemiringan lebih dari 30 derajat, sehingga pita hingga 45 derajat dipotong oleh keduanya dan undakan di perbatasan terkikis habis.
- **Flat:** hanya permukaan dasar.
- **Pencil**, **Corner:** di sepanjang setiap sudut cekung, membersihkan sisa yang ditinggalkan di sana oleh bola referensi yang lebih besar (Pencil) atau bola milik operasi itu sendiri (Corner).
- **Geodesic:** cincin yang bergerak maju dari tepi terbuka model di sepanjang permukaan. Solid tertutup tidak memiliki tepi terbuka dan ditolak.
- **Morph:** cincin waterline ditambah satu pemandu di tengah-tengah antara setiap pasangan level.
- **Flow:** garis-garis mengikuti arah alur alami permukaan itu sendiri; pada area tanpa arah alur, garis-garis tersebut menjadi raster lurus.

**Penolakan yang umum:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (operasi ini memerlukan pahat ball-nose, sedangkan pahat tersebut berjenis lain); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (pahat tersebut adalah end mill datar, sedangkan pola Parallel memotong dengan ball-nose: pilih pola Waterline dan tentukan kedalaman potongnya, atau gunakan ball-nose); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (dengan end mill datar tersebut, pola Waterline turun sebesar nilai yang ditentukan: atur kedalaman potongnya); "3D finish tolerance ... mm reaches the scallop ceiling" (toleransi finishing mencapai batas atas scallop); "no surface reaches within one ball radius of the requested depths" (tidak ada permukaan yang mencapai jarak satu radius bola dari kedalaman yang diminta); "... needs ... levels (cap ...): refine the spacing or the tolerance" (jumlah level yang diperlukan dibatasi: sesuaikan jarak atau toleransi); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (jumlah garis raster yang diperlukan dibatasi: perbesar step over atau toleransi); "geodesic needs an open boundary to march from - this model is a closed shell" (geodesic memerlukan garis batas terbuka sebagai titik awal, sedangkan model ini berupa cangkang tertutup); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (finishing area datar tidak menemukan permukaan dasar yang kerataannya dalam satu toleransi pada kedalaman yang diprogram); "pencil reference diameter ... does not exceed the op's ball" (diameter referensi pencil tidak lebih besar daripada bola pahat operasi tersebut).

3D Finish menerima titik awal dan titik keluar. Keduanya memilih sudut raster Parallel tempat pemotongan dimulai dan tempat lintasan terakhirnya berakhir. Pilihan yang tidak dapat dipertahankan oleh raster ditolak dengan pesan yang menyebut pilihan itu. Lintasan finishing yang berakhir pada dinding dapat melakukan penarikan: pemeriksaan tidak lagi membaca penarikan itu sebagai gerakan cepat di dalam komponen.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Tampilan lintasan pahat yang mengikuti tepi yang tersingkap pada model 3D.](../../../operation-paths.svg#Deburr)

**Untuk:** menumpulkan tepi yang tersingkap pada model dengan pisau frais chamfer: bibir tepi model terbuka, atau lipatan cembung tempat dua muka bertemu. Kerucut pahat terletak pada penumpulan tersebut. Pilih operasi ini, bukan 2D Chamfer, untuk penumpulan ringan pada tepi model itu sendiri di ketinggian berapa pun; pilih 2D Chamfer untuk chamfer dengan lebar dan sudut yang ditentukan pada tepi yang dipilih.

**Pilihan:** rantai tepi hanya memilih tepi yang tersingkap pada rantai tersebut. Dengan seluruh model, atau pilihan yang tidak berisi rantai tepi, Deburr menemukan tepi secara otomatis. Pilihan muka menunjuk modelnya; pilihan itu tidak membatasi gerak pahat pada muka tersebut. Pengaturan garis batas ditolak: tidak ada area yang perlu dibatasi. Pengaturan ukuran dan jumlah lintasan berada di Geometry; tidak ada tab Passes atau Lead in / Lead out tersendiri.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Mode penumpulan | Constant width (atau Constant depth) |
| Geometri | Lebar pematahan tepi | 0.5; ditampilkan dalam mode Constant width |
| Geometri | Kedalaman penumpulan | 0.25; ditampilkan dalam mode Constant depth |
| Geometri | Profil penumpulan | Chamfer (Round ditolak dengan pisau frais chamfer saat ini) |
| Geometri | Jumlah lintasan | 1 (1 hingga 100) |
| Geometri | Sudut tepi minimum | 40 derajat untuk operasi baru |
| Geometri | Lewati lubang bulat | nonaktif; diameter lubang minimum dan maksimum bersifat opsional |
| Geometri | Tepi yang tidak terjangkau | Lewati dengan catatan (atau Tolak) |
| Heights | Z atas jendela / Z bawah jendela | bagian atas model / bagian bawah model |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

Pada **Geometry**, **Constant width** mempertahankan **lebar tali busur** chamfer melintasi tepi. **Constant depth** mempertahankan kedalaman tegak lurus dari tepi asli ke muka chamfer. Keduanya bukan pergeseran Z langsung pada ujung pahat: CamCraft mencari kontak kerucut dengan kedua muka yang bersebelahan. Bibir tepi terbuka menggunakan muka kedua virtual yang ortogonal. Muka tanpa kontak kerucut yang valid ditolak, bukan diberi pemotongan perkiraan.

Misalnya, tali busur 0.5 mm pada tepi 90 derajat memiliki kedalaman penumpulan tegak lurus 0.25 mm. Atur **Number of passes** ke 2 untuk mencapai penumpulan itu dalam dua langkah yang sama besar, dari dangkal ke ukuran penuh. Setiap lintasan ditarik ke ketinggian aman (clearance) sebelum masuk kembali. **Constant width** melewati baji yang lebih tajam daripada 30 derajat; **Constant depth** melewati baji yang lebih tumpul daripada 150 derajat. Catatan jalur melaporkan tepi yang dilewati ini.

Bidang **Window Top Z / Window Bottom Z** membatasi ujung pahat, bukan tepinya sendiri. Tepi yang menjulur ke luar jendela dipangkas sepanjang garisnya sendiri. Setiap lintasan harus muat: "a pass leaves the tip window" (sebuah lintasan keluar dari jendela ujung pahat) berarti perlebar jendela atau gunakan lintasan yang lebih sedikit. **Round** tetap tidak tersedia dengan pisau frais chamfer berkerucut tajam: "a Round break profile needs a ball-tipped cutter" (profil penumpulan Round memerlukan pahat berujung bola); pilih **Chamfer**.

**Perubahan file yang tidak kompatibel:** format proyek versi 76 menyimpan ukuran penumpulan yang baru. Memuat Deburr versi 75 atau lebih lama akan mengalikan lebar lamanya dengan sqrt(2), yang mengonversi setback lama menjadi lebar tali busur pada tepi 90 derajat, dan memilih satu lintasan Chamfer Constant width. Misalnya, lebar lama 0.5 mm menjadi sekitar 0.7071 mm. Build yang lebih lama tidak dapat membaca format proyek yang lebih baru; simpan salinan lama jika diperlukan dan buat ulang Deburr untuk memeriksa kontak muka yang sebenarnya sebelum melakukan post.

Pada Geometry, **Exclude the picked edges** menambahkan rantai tepi yang dipilih ke daftar pengecualian. Tepi yang dikecualikan tetap tajam, termasuk jika tepi itu juga dipilih untuk dipotong. Rantai pengecualian yang hilang ditolak dengan pesan yang menyebut rantai itu.

Sudut tepi minimum membuang lipatan cembung yang landai dari kumpulan tepi otomatis. Filter lubang membiarkan bibir lubang bulat yang dikenali di dalam rentang diameter yang ditentukan. Kedua filter ini tidak membuang tepi yang dipilih secara eksplisit. Setiap kelompok yang dilewati memberikan catatan lintasan pahat. File lama tanpa sudut minimum tetap bernilai nol derajat, sehingga kumpulan tepi otomatisnya tidak berubah. Operasi dengan pilihan rantai tepi yang tersimpan kini hanya memotong tepi tersebut, dan lintasan pahatnya harus dibuat ulang satu kali.

**Unreachable edges** mengatur tepi yang lebih curam daripada yang dapat dijangkau kerucut. **Skip with note** membiarkan tepi tersebut dan melaporkan jumlah yang dilewati. **Refuse** menghentikan pembuatan, menyebut jumlahnya, dan tidak menyisakan lintasan pahat. Tepi di luar jendela ketinggian tidak dihitung. Baca catatan sebelum melakukan post.

**Penolakan umum:** "Deburr rides its cone over the edge - it needs a chamfer mill" (Deburr menjalankan kerucutnya di atas tepi - diperlukan pisau frais chamfer); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (penumpulan menjangkau sisi kerucut lebih tinggi daripada panjang mata potong pahat); "deburr found no exposed edge inside the programmed window" (deburr tidak menemukan tepi yang tersingkap di dalam jendela yang diprogram); "deburr clearance plane below the window top - the plunge would start inside the cut" (bidang ketinggian aman deburr berada di bawah bagian atas jendela - plunge akan dimulai di dalam area potong).

Deburr menerima titik awal dan titik keluar. Rantai yang terdekat dengan titik awal dipotong pertama, dari ujung terdekatnya. Rantai yang terdekat dengan titik keluar dipotong terakhir. Pilihan yang tidak mungkin dipenuhi ditolak dengan pesan yang menyebut pilihan itu. Ini termasuk titik awal dan titik keluar pada satu rantai sementara masih ada rantai lain.

## Pada model dengan fidelitas berkurang

Model STEP yang diimpor lebih kasar daripada yang dijanjikan pengimpor ditandai sebagai berfidelitas berkurang. 3D Pocket dan 3D Finish tetap diperiksa terhadap model tersebut, dengan toleransi yang diperketat sebesar tingkat kekasaran tambahannya: lebih ketat, tidak pernah lebih longgar. Jika kelebihan itu menghabiskan seluruh satu toleransi (untuk 3D Finish, Cusp height miliknya sendiri), post-processor menolak operasi tersebut: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (model diimpor terlalu kasar untuk diverifikasi; impor ulang dengan anggaran facet STEP yang lebih besar). Pemeriksaan Deburr belum membaca kelebihan itu, sehingga Deburr ditolak pada model berfidelitas berkurang apa pun: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (jenis operasi ini tidak dapat diverifikasi terhadap model tersebut; impor ulang dengan anggaran facet STEP yang lebih besar).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
