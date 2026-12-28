+++
title = "Operasi multi-sumbu"
description = "Satu bagian untuk setiap jenis multi-sumbu: kegunaannya, pengaturan utama dan nilai bawaannya, apa yang dipilihnya, pemeriksaan jangkauan dan tabrakan, serta penolakan yang paling mungkin Anda temui."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini adalah referensi untuk jenis-jenis dalam grup **Multi-axis** pada ribbon [operasi](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough, dan Multi-Axis Deburr. Untuk tab itu sendiri dan apa yang dipilih oleh sebuah klik, lihat halaman tersebut; untuk arti penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dalam mm (inci dalam dokumen inci), kecepatan pemakanan dalam mm/min (in/min), sudut dalam derajat. Nilai bawaan di bawah ini adalah nilai awal operasi yang baru dibuat: kecepatan pemakanan 1200, kecepatan pemakanan plunge 300, climb milling aktif, clearance 25 di atas bagian atas benda kerja, top pada bagian atas model, bottom pada bagian bawah model, kedalaman potong 5, step over 3, dan toleransi 0.05. Operasi yang diubah jenisnya mempertahankan angka yang sudah dimilikinya; pengubahan jenis dari operasi berindeks (3+2) menghapus kemiringannya.

Biru menunjukkan gerakan operasi; garis putus-putus jingga menunjukkan pendekatan dan penarikan; abu-abu menunjukkan benda kerja. Skema ini bukan jalur NC hasil pembuatan dan tidak memiliki skala.

## Hal yang sama pada setiap jenis multi-sumbu

**Pahat.** Jenis finishing dan roughing di bawah ini menggunakan pahat ball nose. Rotary Parallel, Rotary Flow, dan Rotary Guided juga menerima end mill datar atau end mill bull nose, tetapi program dengan salah satu pahat ini belum dapat di-post (lihat [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow), dan [Rotary Guided](#rotary-guided)). Multi-Axis Deburr menggunakan pisau frais chamfer sebagai gantinya. Pahat yang salah ditolak dengan menyebut namanya.

**Pose: lead, kemiringan samping, dan kemiringan maksimum.** Setiap jenis memiliki tiga sudut yang sama pada tab Passes. Nilai bawaannya 0 / 0 / 90, kecuali Multi-Axis Deburr, yang kemiringan maksimumnya dimulai pada 30 derajat:

| Pengaturan | Fungsinya |
|---|---|
| Sudut lead pahat | bertanda, searah asutan: lead positif memiringkan pahat ke depan searah asutan, menjauh dari normal permukaan (dari arah radial untuk jenis rotary). Lead negatif memiringkannya ke belakang, tertinggal di belakang pemotongan: inilah yang disebut lag oleh para machinist |
| Sudut kemiringan samping | melintang terhadap asutan: nilai positif memiringkan ujung spindel ke kanan arah asutan, dilihat dari spindel; nilai negatif memiringkannya ke kiri |
| Kemiringan maksimum | kerucut sejauh mana spindel boleh membuka dari normal; bila permukaan menuntut lebih, kemiringan dilipat ke tepi kerucut |

File proyek dan MCP mempertahankan nama tersimpan `lag_deg` untuk kemiringan samping, sehingga proyek dan skrip lama tetap menyimpan nilainya. Multi-Axis Deburr berbeda: lead dan **Tool lag angle** miliknya sama-sama miring searah gerakan, dan gerak menyusurnya miring sebesar lead dikurangi lag ([Multi-Axis Deburr](#multi-axis-deburr)).

Pusat bola tidak bergerak saat pahat miring: pose menentukan ke arah mana spindel menunjuk, bukan di mana pemotongan terjadi. Jenis dengan pahat bola memverifikasi pemotongannya terhadap model sebagai bola yang disapukan, dalam toleransi jenis tersebut. Multi-Axis Deburr sebagai gantinya memeriksa kerucut, tangkai, dan pemegang pahatnya.

**Catatan dari rencana dasar.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf, dan Multi-Axis Rough lebih dahulu merencanakan titik potong, lalu mengatur pose pahat pada titik-titik tersebut. Lintasan yang sudah diberi pose mempertahankan catatan dari rencana itu, di urutan pertama dan dengan urutan yang sama, sehingga catatan seperti sampel yang ditolak atau sisi curam yang tidak terpotong tampil di baris status dan pada operasi, serta tidak hilang saat pahat diberi pose.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, dan Multi-Axis Rough; nonaktif secara bawaan). Di tempat shank pahat yang sudah diberi pose akan menyentuh komponen, spindel dimiringkan ke sudut bebas terdekat di dalam kerucut kemiringan maksimum; posisi tidak pernah bergeser. Jika tidak ada sudut di dalam kerucut yang bebas, pembuatan lintasan berhenti: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (shank pahat menyentuh komponen dan tidak ada pose di dalam kerucut yang membebaskannya: perlebar kerucut, pendekkan pahat, atau nonaktifkan penghindaran shank). Saat sakelar ini nonaktif, shank yang menyentuh tetap terdeteksi oleh verifikasi di gerbang post.

**Ayunan pose dilakukan di ruang bebas.** Perubahan pose lebih dari 30 derajat antargerakan di bawah bidang clearance ditolak ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (perputaran pose sebesar itu dilakukan di ruang bebas, tidak pernah saat memotong)); sebagai gantinya, gerakan penghubung melakukan penarikan, ayunan, lalu plunge.

**Mesin harus dapat mencapai pose tersebut.** Gerakan dengan pahat miring memerlukan mesin dengan sumbu putar pemiring (tilting rotary). Pemeriksaan mesin menolak setiap gerakan yang tidak dapat dilakukan oleh mesin yang terpasang, dengan pesan yang menyebut gerakannya: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Mesin yang satu-satunya sumbu putarnya berputar pada X (meja sumbu ke-4) dinilai melalui satu sumbu itu: "<machine>'s only rotary, A about X, cannot reach that pose". Mesin bawaan **Tilt-head 5-axis** dapat mencapai pose-pose tersebut; VMC biasa tidak dapat, jadi lakukan post pekerjaan multi-sumbu dengan mesin yang menyatakan sumbu-sumbu putarnya.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Contoh kasus**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Tampak lintasan waterline dengan sumbu pahat miring.](../../../operation-paths.svg#Contour5D)

**Untuk:** finishing dinding curam dengan cincin waterline, dengan pahat dimiringkan menjauhi dinding. Pilih operasi ini daripada waterline pada 3D Finish jika pemegang pahat atau shank akan bergesekan dengan dinding yang dalam pada pose vertikal.

**Pilihan:** tidak ada; operasi ini mengelilingi seluruh model dengan cincin.

Operasi ini hanya menyusuri bagian luar model. Di tempat pita Z-nya bertemu dinding dalam yang terbuka dari atas (jendela tembus, lubang, atau pocket), dinding itu akan tertinggal tidak terpotong, sehingga operasi menolak level tersebut dengan pesan yang menyebutnya beserta Z dan X Y bukaannya: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Pindahkan pita (Top Z dan Bottom Z) keluar dari bukaan, atau kerjakan dinding dalam itu dengan operasi kontur (2D Contour) atau pocket (2D Pocket). Bukaan yang tidak dapat dimasuki pahat dari atas (pocket yang hanya terbuka dari bawah) tidak ditolak.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Top Z / Bottom Z | Top adalah bidang cincin pertama, Bottom bidang level terakhir |
| Heights | Lompatan di bawah clearance (Retract Z) | nonaktif |
| Lintasan | Lead / kemiringan samping / kemiringan maks | 0 / 0 / 90 |
| Lintasan | Hindari tabrakan shank | nonaktif |
| Lintasan | Cusp height | 0.05: level turun sebesar 2 x sqrt(radius pahat x tinggi cusp) |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge / Climb milling | 1200 / 300 / aktif |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Tampak lintasan permukaan sejajar dengan sumbu pahat miring.](../../../operation-paths.svg#Parallel5D)

**Untuk:** finishing raster pada area terbuka yang landai hingga sedang dengan pahat miring. Pilih operasi ini daripada parallel pada 3D Finish jika sudut lead menjaga ujung bola agar tidak memotong dengan titik pusat matinya pada area yang relatif datar.

**Pilihan:** tidak ada; operasi ini mencakup seluruh model.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Lintasan | Step over | Otomatis: dari Cusp height dan pahat menurut hukum scallop, dikalikan kosinus kemiringan |
| Lintasan | Lead / kemiringan samping / kemiringan maks | 0 / 0 / 90 |
| Lintasan | Hindari tabrakan shank | nonaktif |
| Lintasan | Cusp height | 0.05 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge / Climb milling | 1200 / 300 / aktif |

Step over yang dinyatakan adalah jarak pada area datar; pada lereng, jaraknya mengikuti kosinus medan.

5-Axis Parallel menerima titik awal dan titik keluar. Pemotongan dimulai di sudut raster yang terdekat dengan titik awal. Lintasan terakhir berakhir di sudut yang terdekat dengan titik keluar. Titik pilihan yang tidak dekat dengan sudut mana pun ditolak dengan pesan yang menyebutnya.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Contoh kasus**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Tampak lintasan permukaan lengkung yang mengikuti arah permukaan.](../../../operation-paths.svg#Flow5D)

**Untuk:** garis-garis seperti pada 5-Axis Parallel, tetapi mengikuti arah dengan kelengkungan terkecil dari permukaan itu sendiri, bukan raster lurus. Pilih operasi ini pada area berbaur dan menyapu tempat garis lurus akan melintangi alirannya; area datar dipotong dengan lintasan lurus. Pengaturan dan nilai bawaannya sama dengan 5-Axis Parallel; arahnya dibaca dari model, bukan diatur.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Tampak pahat miring yang mengikuti rantai spasial terpilih.](../../../operation-paths.svg#MultiAxisContour)

**Untuk:** menjalankan ujung bola sepanjang tepi model yang dipilih di mana pun letaknya, dengan pahat miring: chamfer atau trace sepanjang tepi 3D. Pilih operasi ini daripada 2D Trace jika tepinya tidak berada pada satu bidang.

**Pilihan:** satu atau beberapa rantai tepi pada tab Geometry. Operasi baru tidak memotong apa pun sebelum rantai dipilih: "multi-axis contour needs at least one picked edge chain of two distinct points" (kontur multi-sumbu memerlukan sedikitnya satu rantai tepi terpilih dengan dua titik berbeda).

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Top Z / Bottom Z | jendela pemesinan; rantai di luarnya ditolak, tidak pernah dipangkas |
| Lintasan | Lead / kemiringan samping / kemiringan maks | 0 / 0 / 90 |
| Lintasan | Hindari tabrakan shank | nonaktif |
| Lintasan | Toleransi | 0.05 (hanya batas untuk verifikasi; tidak membentuk lintasan apa pun) |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge / Climb milling | 1200 / 300 / aktif |

**Penolakan umum:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (kontur multi-sumbu memerlukan pahat ball-nose); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (rantai terpilih berada di luar jendela: perlebar Top/Bottom pada Z komponen (Part Z) atau pilih ulang); "multi-axis contour found no model to ride" (kontur multi-sumbu tidak menemukan model untuk disusuri).

## Swarf

<!-- catalog:examples:start -->
**Contoh kasus**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Tampak lintasan sepanjang sisi ruled dengan pahat miring.](../../../operation-paths.svg#Swarf)

**Untuk:** finishing sisi ruled (permukaan yang lurus ke satu arah, seperti dinding berdraft) dengan lintasan sepanjang garis pembentuknya. Pilih operasi ini pada dinding ruled; area yang melengkung ganda adalah pekerjaan 5-Axis Parallel.

**Pilihan:** tidak ada; garis pembentuk dibaca dari model.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Top Z / Bottom Z | Top adalah bidang garis pertama, Bottom bidang garis terakhir |
| Lintasan | Step over | Otomatis: menurut hukum scallop, melintang terhadap garis pembentuk |
| Lintasan | Lead / kemiringan samping / kemiringan maks | 0 / 0 / 90 |
| Lintasan | Cusp height | 0.05 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge / Climb milling | 1200 / 300 / aktif |

![Contoh swarf lima sumbu CamCraft yang tidak aman dengan lintasan tabrakan berwarna merah sepanjang bilah silindris](../../../images/guide/op-multiaxis-swarf.png)

**Contoh tidak aman — jangan di-post atau dikerjakan di mesin.** Dalam `examples/guide-multiaxis.camproj`, `Swarf1` memiliki **1197 peringatan shank-hit** (shank atau pemegang pahat memotong masuk ke bahan), **19 peringatan sweep-hit** (rakitan pahat memotong masuk ke bahan selama perubahan pose), **9 peringatan rapid-in-stock** (gerakan cepat masuk ke bahan yang tersisa), dan **6 peringatan rapid-in-part** (pahat mengenai komponen saat gerakan cepat). Lintasan merah menunjukkan kondisi tidak aman ini; ini bukan resep swarf yang sudah diverifikasi. Post menolak proyek ini dan menyebutkan tabrakan-tabrakan tersebut. Penolakan itu benar. Sebelum menggunakan setting benda kerja ini, buang bagian benda kerja yang menghalangi dengan pengkasaran dan pilih rakitan pahat dengan panjang jangkauan yang cukup agar tidak mengenai komponen. Perbaiki lead atau kemiringan samping, atau bagi dan arahkan ulang lintasan di tempat rakitan itu tidak dapat bebas dari sisi tersebut. Atur ketinggian clearance dan retract agar gerakan cepat dan perubahan pose terjadi bebas dari sisa benda kerja, komponen, dan fixture. Buat ulang lintasan pahat dan verifikasi operasi yang sudah diperbaiki tanpa peringatan shank-hit, rapid-in-stock, sweep-hit, atau gouge sebelum melakukan post atau pemesinan. Program dengan pose yang dilaporkan sebagai "not judged" (tidak dinilai) oleh simulasi benda kerja bukan berarti lulus uji keamanan; lihat [Pemeriksaan](@/guide/multi-axis/checks.md).

**Penolakan umum:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (swarf tidak menemukan garis pembentuk untuk diikuti; permukaan ini melengkung hampir sama ke segala arah; bidang yang melengkung ganda adalah pekerjaan Parallel atau Scallop lima sumbu); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (garis pembentuk model ini berjalan sepanjang Z, yaitu dinding vertikal: sisi-sisinya merupakan bagian cincin waterline, yang merupakan pekerjaan Contour lima sumbu); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (garis pembentuk berbelok di sepanjang area ini; tidak ada satu arah lintasan lurus pun yang mengikutinya; bagi muka ruled atau lakukan finishing dengan Parallel lima sumbu); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (jala terlalu kasar sehingga garis pembentuk tidak terlihat di mana pun: perhalus jala atau lakukan finishing dengan Parallel lima sumbu).

Setiap gerakan naik keluar di bawah pahat yang rebah dibuktikan dengan jarak sweep pahat yang eksak. Gerakan cepat penarikan yang tidak dapat langsung naik lurus ke atas lebih dahulu menjauh sepanjang normal kontak.

## Advanced Swarf

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Tampak lintasan kasar dan halus yang berurutan sepanjang sisi ruled.](../../../operation-paths.svg#AdvancedSwarf)

**Untuk:** Swarf yang dijalankan dari kasar ke halus. Setiap lintasan pengkasaran melonggarkan Cusp height empat kali lipat dan menggandakan jarak antarlintasan; lintasan terakhir memotong hingga Cusp height yang dinyatakan. Pilih operasi ini daripada Swarf jika satu lintasan akan membuang terlalu banyak sekaligus.

Pengaturannya sama dengan Swarf, ditambah **Pass count** pada tab Passes: 2 pada operasi baru, 1 sampai 4 (panel membatasinya ke rentang itu). Penolakannya sama dengan Swarf.

## Rotary Contour

<!-- catalog:examples:start -->
**Contoh kasus**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Tampak lintasan cincin mengelilingi sumbu rotasi hasil fitting.](../../../operation-paths.svg#RotaryContour)

**Untuk:** finishing benda kerja bubutan dengan lintasan cincin mengelilingi sumbunya, dengan pose pahat diukur dari arah radial. Sumbunya mengikuti **Rotation axis** pada operasi, jika tidak ada mengikuti mesin yang terpasang, jika tidak ada juga mengikuti hasil fitting terhadap model. Pilih operasi ini untuk komponen yang berdiri pada sumbunya; batang yang rebah mendatar adalah pekerjaan Rotary Parallel. Ikon toolbar Rotary Contour dan Rotary Parallel menunjukkan perbedaan ini: sumbu komponen Z yang tegak dan sumbu komponen X yang mendatar.

**Pilihan:** tidak ada.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Top Z / Bottom Z | dipetakan ke posisi-posisi sepanjang sumbu hasil fitting: Top di tempat proses dimulai, Bottom di tempat proses berakhir |
| Heights | Clearance radius | nonaktif; selama aktif, radius ini menentukan gerakan cepat dan gerakan penghubung, sedangkan Clearance Z menyimpan catatan. Jaga Clearance Z tetap di atas benda kerja: nilai di bawahnya dapat mengubah program. Top Z dan Bottom Z tetap berlaku: keduanya adalah posisi di sepanjang sumbu |
| Lintasan | Lead / kemiringan samping / kemiringan maks | 0 / 0 / 90, menyimpang dari arah radial |
| Lintasan | Cusp height | 0.05: posisi cincin turun selangkah demi selangkah dengan jarak menurut hukum scallop (alur sisa) |
| Lead in / Lead out | Lead in/out / Lead arc radius | None: plunge masuk secara radial dan angkat keluar secara radial (Tangential mengisi radius awal 2 mm) |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge / Climb milling | 1200 / 300 / aktif |

**Lead in / Lead out.** Jika **Lead in/out** disetel ke **Tangential**, setiap lintasan (setiap cincin pada Rotary Contour) yang dimasuki dengan plunge radial akan berjalan masuk ke komponen menyusuri setengah lingkaran dengan **Lead arc radius**, tangen terhadap lintasan di titik awalnya. Setiap lintasan yang ditinggalkan dengan angkat radial akan berjalan keluar menyusuri setengah lingkaran cerminannya. Lingkaran itu terletak pada bidang yang dibentuk lintasan dan arah radial, sehingga plunge berhenti sejauh dua kali radius dari komponen. Pahat mempertahankan satu orientasi selama lead, sehingga sumbu putar tidak berputar. Setiap lead diperiksa terhadap komponen dengan pemeriksaan jarak aman bola yang sama seperti pada lintasan, dan lead harus tetap berada di bawah radius retract. Dengan **Stock to leave** pada Rotary Parallel, pemeriksaan membaca bola, shank, dan pemegang pahat yang diperbesar sebesar nilai tersebut, sehingga lead juga menjaga allowance. Dengan item **Do not touch** pada Rotary Parallel, setiap lead juga harus menjaga jarak aman item tersebut. Dengan pahat yang tidak dapat memotong di pusatnya, lead yang akan melakukan plunge ke dalam benda kerja tidak ditulis. Lead yang gagal dalam pemeriksaan ditiadakan: lintasan itu tetap memakai plunge atau angkatnya, dan sebuah catatan menyebutkan lintasan serta alasannya. Catatan juga menghitung lead yang ditulis. Gerakan penghubung yang tidak radial tidak mendapat lead, misalnya gerakan penghubung aksial pada komponen berdiri tanpa ketinggian radial. Radius yang bukan angka di atas 0 ditolak dengan pesan yang menyebutkannya. Pada Rotary Parallel, lead Tangential juga ditolak, dengan pesan yang menyebutkannya, jika dipakai dengan end mill datar atau pahat bull nose ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), dan jika dipakai bersama **Stepdown**, yaitu kedalaman potong ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): matikan lead untuk level roughing atau biarkan kedalaman potong kosong. **None** adalah program tanpa lead, tidak berubah.

**Resolved rotation axis.** Pada tab **Passes**, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, dan Rotary Guided menampilkan **Resolved rotation axis** (sumbu putar hasil penentuan) beserta sumbernya (**Stated by operation**, **Stated by machine**, atau **Fitted from model**), **Axis point (setup frame)**, dan **Axis direction**. Baris-baris ini membaca draf saat ini dan memakai resolver yang sama dengan pembuatan lintasan. Baris-baris ini menampilkan **Unavailable** jika resolver tidak dapat memberikan garis sumbu.

**Penolakan yang umum:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (normal model tidak memiliki sumbu rotasi bersama - benda kerja hasil bubut adalah pekerjaan sumbu putar; lakukan finishing bentuk bebas dengan jenis-jenis lima sumbu); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (setiap sumbu sama cocoknya dengan model ini - kelengkungannya sama ke segala arah; permukaan berbentuk kubah adalah pekerjaan kontur atau paralel lima sumbu); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (sumbu benda kerja terletak rata di atas meja - batang yang direbahkan di-finishing dengan lintasan di sepanjangnya: Rotary Parallel).

**Komponen yang bukan bentuk putar.** Pada garis sumbu putar yang dinyatakan (sumbu milik operasi atau milik mesin), Rotary Contour melakukan finishing komponen lonjong, bercuping, atau bersisi rata dengan cincin. Pada setiap posisi aksial, bola berjalan satu kali mengelilingi komponen, diturunkan ke permukaannya searah radial, dan pemeriksaan sapuan bola membuktikan setiap gerakan. Cincin berhenti di tempat yang tidak dapat diselesaikan oleh bola secara radial: muka pada ekuator bola, bagian permukaan yang lebih tipis daripada bola, atau tempat shank atau pemegang pahat (sesuai data yang dinyatakan untuk pahat) berjarak 0.5 mm atau kurang dari komponen. Sebuah catatan menyebutkan setiap jenis penghentian beserta posisi aksialnya dan sisa bahan benda kerja di sana. Verifikasi tidak melaporkan lintasan yang hilang, jadi selesaikan sisa bahan itu dengan operasi lain. Pada komponen seperti ini, lead, kemiringan samping, pita radial, muka yang dipilih, dan item Do not touch ditolak dengan pesan yang menyebutkannya. Setiap cincin tertutup memutar A satu putaran penuh ke arah yang sama, sehingga putaran A terus bertambah, cincin demi cincin, dan operasi berikutnya memutarnya kembali. Hal ini menambah waktu siklus: pada laju A 360 derajat per menit, setiap cincin memerlukan sedikitnya satu menit. Catatan program menyebutkan jumlah putarannya.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Silinder ketinggian pada jenis operasi rotary

Ketinggian yang berupa radius terhadap sumbu putar ditampilkan pada tampilan 3D sebagai silinder tembus pandang yang mengelilingi sumbu tersebut. Silinder ini memiliki warna sesuai ketinggiannya (Clearance, Retract, Top, Bottom), lingkaran di setiap ujung, garis-garis di sepanjangnya, isian tipis, dan label nama. Silinder dimulai sedikit sebelum benda kerja dan berakhir sedikit sesudahnya. Tanpa benda kerja, silinder membentang sepanjang model.

- Pada Rotary Contour, Rotary Parallel, dan Rotary Offset, silinder berada di tempat yang dilalui **ujung pahat**. Ketinggian tanpa radius adalah nilai Z, dan ditampilkan sebagai bidang datar. Selama **Clearance radius** aktif, gerakan cepat memakai radius tersebut, bukan Clearance Z yang ada di atasnya pada halaman.
- Pada Rotary Parallel dengan **Stock to leave**, gerakan cepat dan gerakan penghubung berada lebih jauh ke luar daripada silinder, sebesar allowance tersebut. Misalnya, dengan allowance 0.5 mm, silinder Clearance pada 16.2 mm memiliki gerakan cepat pada 16.7 mm.
- Pada Rotary Flow dan Rotary Guided, silinder berada di tempat yang dilalui **pusat bola**. Label nama dan legenda ketinggian menuliskan "(ball center)".
- Gerakan penghubung melompat pada radius yang lebih kecil di antara keduanya pada Rotary Contour dan Rotary Parallel. Jika Anda menyetel Retract di atas Clearance pada operasi tersebut, silindernya ditampilkan pada radius Clearance.
- Silinder mengikuti nilai selama Anda mengeditnya. Legenda ketinggian memberikan nilai tersebut dengan huruf "R".
- Klik menembus silinder dan mengenai komponen. Silinder tidak mengubah lintasan pahat apa pun.
- Jika tampilan tidak memperlihatkan silinder, sumbu atau radiusnya tidak dapat dibaca. Misalnya, "Stock OD" memerlukan benda kerja.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Contoh kasus**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Tampilan lintasan di sepanjang batang pada posisi putar yang berurutan.](../../../operation-paths.svg#RotaryParallel)

**Untuk:** finishing batang hasil bubut dengan lintasan di sepanjang sumbu hasil pencocokannya, berjarak mengelilingi putaran. Pilih operasi ini untuk batang yang direbahkan di atas meja.

Pengaturannya sama seperti Rotary Contour (termasuk catatan **Clearance radius** pada tab Heights), ditambah **Stepover** (Auto: mengikuti hukum scallop, mengelilingi putaran; nilai yang dinyatakan adalah jarak antarlintasan mengelilingi putaran). Ketinggiannya dibaca sebagai radius terhadap sumbu batang. Tampilan 3D memperlihatkan radius yang disetel sebagai silinder tembus pandang (lihat [Silinder ketinggian](#height-cylinders-of-the-rotary-kinds)).

**Pahat.** Pahat ball nose, end mill datar, atau pahat bull nose. Dua yang terakhir mengikuti lintasan bola, dengan setiap titik digeser ke luar sampai pahat yang sebenarnya bertumpu pada komponen.

> Program dengan end mill datar atau pahat bull nose **belum dapat di-post**. Pemeriksaan menemukan gouge (pahat memotong terlalu dalam) oleh pahat yang sebenarnya, tetapi tidak mengukur sisa benda kerja yang ditinggalkan pahat, sehingga post ditolak. Gunakan pahat ball nose untuk komponen yang ingin Anda potong.

Dengan kedua pahat ini, operasi menolak hal-hal berikut dengan pesan yang menyebutkannya:

- komponen yang tidak bulat;
- allowance;
- item **Do not touch**;
- sudut lead atau sudut lag;
- muka yang dipilih;
- ketinggian atas atau bawah yang radial;
- benda kerja yang berlanjut melewati salah satu ujung model;
- pahat yang tidak memotong di pusatnya, pada keadaan yang memerlukan gerakan masuk ramp (potong miring bertahap).

**Stock to leave** pada tab Passes (mm, default 0) menyisakan allowance radial pada komponen, seperti pada Rotary Flow (lihat [Allowance](#stock-to-leave-on-the-rotary-ball-kinds) di sana).

<a id="stepdown-on-rotary-parallel"></a>

### Kedalaman potong pada Rotary Parallel

**Stepdown (radial)** pada tab Passes (mm, kosong secara default) melakukan roughing pada batang dalam beberapa level dengan lintasan yang sama dengan lintasan finishing-nya, seperti pada Rotary Flow (lihat [Kedalaman potong pada Rotary Flow](#stepdown-on-rotary-flow) untuk level, bagian kosong yang dilewati, silinder gerakan penghubung, dan **Max passes**). Perbedaannya:

- Lintasan direncanakan satu kali, pada **Stock to leave** milik operasi. Setiap level menahan lintasan tersebut di luar silindernya sendiri yang mengelilingi sumbu putar, sehingga setiap level adalah raster finishing yang diangkat di tempat komponen berada di dalam silinder.
- Penentuan bagian kosong yang dilewati membaca benda kerja sebagai silinder yang melingkupi benda kerja pada setting benda kerja, bukan posisi demi posisi. Karena itu, di atas batang bertingkat, bagian kosong yang ditempuh dengan gerak makan lebih banyak daripada pada Rotary Flow, tidak pernah lebih sedikit. Dengan lead atau lag, gerakan yang sudah dipotong oleh level di atasnya ditempuh lagi dengan gerak makan.
- Setiap level masuk searah radius ke setiap rentang yang dipotongnya. Karena itu, kedalaman potong memerlukan pahat bola yang dapat memotong di pusatnya: pahat yang harus masuk dengan ramp ditolak dengan pesan yang menyebutkannya.
- Susunan level membaca batas atasnya dari benda kerja pada setting benda kerja dan batas bawahnya dari komponen. **Top** atau **Bottom** radial yang dinyatakan pada tab Heights ditolak dengan pesan yang menyebutkannya; pita Z (Top dan Bottom pada Part Z) tetap membatasi lintasan di sepanjang batang. Muka yang dipilih menjaga potongan setiap level tetap di atas pilihan tersebut.
- Item **Do not touch** hanya dihindari oleh mode satu lintasan. Kedalaman potong bertahap dengan item apa pun ditolak dengan pesan yang menyebut namanya: hapus item tersebut, atau biarkan kedalaman potong kosong. Komponen yang bukan bentuk putar (lintasan wrap) juga tidak dapat memakai kedalaman potong.
- Setiap level diperiksa terhadap komponen dengan bola yang direncanakan. Di samping dinding yang menghadap melintang terhadap radius (sisi alur pasak), level yang harus mundur sampai masuk ke dinding akan ditolak dengan pesan yang menyebut namanya, dan tidak pernah dipotong.
- Jika dikosongkan, program yang dihasilkan sama seperti sebelumnya, dan file proyek tidak menuliskan kunci tersebut. Melalui MCP, atur `stepdown` dan `max_passes` di `params` pada `add_operation` atau `edit_operation`. Kedalaman potong yang tidak di atas 0, Max passes di bawah 1, atau Max passes tanpa kedalaman potong akan ditolak saat Anda menerapkannya atau membuka file.

**Penolakan umum:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (benda kerja berdiri pada sumbunya - lintasan di sepanjang batang tegak adalah cincinnya: gunakan kontur putar); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (ketinggian dibaca sebagai radius terhadap sumbu batang dan tidak melewati radius benda kerja - naikkan nilainya); "Rotary Parallel: a stepdown needs the setup's stock ..." (kedalaman potong memerlukan benda kerja dari setting benda kerja); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (kedalaman potong membaca batas atas dari radius benda kerja dan batas bawah dari komponen); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (kedalaman potong masuk ke setiap rentang sepanjang radius dan memerlukan pahat ujung bola yang dapat memotong di pusat); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (diperlukan N level, tetapi jumlah lintasan maksimum hanya M - naikkan jumlah lintasan maksimum atau kedalaman potong); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (kedalaman potong tidak diperiksa terhadap item tersebut - hapus item pada operasi ini, atau kosongkan kedalaman potong); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (kedalaman potong memotong level radial pada komponen yang berputar terhadap sumbunya, dan komponen ini bukan bentuk putar); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (nilai ini membatasi jumlah level kedalaman potong - atur kedalaman potong, atau kosongkan nilai tersebut); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (dengan end mill rata: lead lintasan belum terbukti untuk pahat rata atau bull nose - atur lead lintasan ke none) (hal yang sama dengan "a bull-nose tool", yaitu pahat bull nose); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (busur lead tangensial diperiksa terhadap komponen, bukan terhadap benda kerja yang disisakan level kedalaman potong - matikan lead tangensial, atau kosongkan kedalaman potong).

**Do not touch** pada **Geometry > Boundary** melindungi muka model atau rantai tepi, seperti pada 3D Finish (lihat [Rotary Guided](#rotary-guided) untuk cara lintasan berhenti padanya).

## Rotary Offset

<!-- catalog:examples:start -->
**Contoh kasus**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Tampilan lintasan roughing yang melilit benda kerja hasil bubut.](../../../operation-paths.svg#RotaryOffset)

**Untuk:** roughing batang hasil bubut dengan cara melilit: setiap level mengupas satu pemakanan masuk radial dari permukaan luar, dengan lintasan yang disebar mengelilingi batang. Pilih operasi ini untuk roughing sebelum Rotary Contour atau Rotary Parallel.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Top Z / Bottom Z | posisi di sepanjang sumbu hasil fitting; level bertingkat hanya melakukan roughing di antara posisi tersebut |
| Heights | Clearance radius | nonaktif; saat aktif, baris Clearance Z disembunyikan: Rotary Offset tidak membaca Clearance Z, dan nilainya kembali saat radius dinonaktifkan. Top Z tetap ada: nilai ini adalah posisi di sepanjang sumbu |
| Heights | Kedalaman potong (radial) | 5 |
| Lintasan | Step over | 3, dalam panjang busur bentangan mengelilingi batang |
| Lintasan | Allowance | 0 |
| Lintasan | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Lintasan | Lead / kemiringan samping / kemiringan maks | 0 / 0 / 90 |
| Lintasan | Toleransi | 0.05 (anggaran verifikasi) |
| Lead in / Lead out | Gerakan masuk | Plunge, turun sepanjang arah radial (juga Ramp, Helix, Arc) |
| Lead in / Lead out | Akhir level | Angkat lurus (juga Arc) |

**Gerakan masuk dan akhir level.** Jika **Entry** diatur ke **Plunge**, setiap level diawali dengan gerakan turun sepanjang arah radial ke dalam benda kerja. **Ramp** dan **Helix** turun ke setiap level di sepanjang potongan atau mengelilingi lubang. Sudut ramp dan sudut heliks adalah sudut sebenarnya pada ujung pahat, pada radius setiap level, bukan pada bidang bentangan, sehingga tidak ada bagian gerakan masuk yang lebih curam daripada sudut yang Anda atur (pusat bola, yang berada lebih luar, lebih landai). Heliks yang diatur dengan pitch mempertahankan penurunan tersebut per putaran. Ramp tanpa sudut sendiri bergerak zig-zag pada sudut ramp antarlevel. Jika **Entry** diatur ke **Plunge**, tidak ada yang dipetakan: gerakan penghubung level Keep down yang turun miring di sepanjang cincin mempertahankan sudut ramp antarlevelnya sebagaimana diukur pada bidang bentangan. Jika **Level end** diatur ke **Arc**, setiap level diakhiri dengan busur seperempat lingkaran yang naik di sepanjang potongan terakhirnya, sebagai ganti angkat lurus. Radiusnya adalah radius busur, atau diameter pahat jika radius busur tidak diatur.

Setiap gerakan masuk dan setiap lead out harus muat di area yang sudah dibersihkan oleh level tersebut, berada di bawah radius clearance, dan bebas dari komponen dalam program dengan pose pahat. Jika ada yang tidak muat, level tersebut tetap memakai plunge atau angkat lurus. Baris status menyebut level berdasarkan radiusnya dan memberikan alasannya, misalnya "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead" (ruang untuk busur lead terhalang - diganti angkat lurus). Jika gerakan masuk atau lead out terlalu dekat dengan komponen dalam program dengan pose pahat (bola, atau pahat di atasnya sepanjang posenya, yang miring mengikuti lead atau kemiringan samping apa pun: mata potong, shank, dan pemegang pahatnya pada diameter masing-masing, atau leher pahat yang digambar dan bodi pemegang pahat yang dimodelkan jika ada), semua level memakai plunge dan angkat lurus, dan baris status menjelaskan alasannya. Program tersebut diperiksa dengan cara yang sama; jika juga gagal, operasi ditolak dengan menyertakan kedua alasan. **Level end: Arc** hanya tersedia pada Rotary Offset. Melalui MCP, pilihan ini adalah parameter operasi `links.approach.level_exit_arc` (`true` untuk busur). File proyek menuliskan kunci ini hanya jika busur diaktifkan.

Jika **Strategy** diatur ke **Zigzag**, setiap level menyelesaikan dindingnya dengan satu cincin penutup. Cincin ini menghilangkan sisa tonjolan di antara ujung-ujung baris pada bidang rata dan dinding lain yang tegak lurus terhadap baris. Cincin yang melilit satu putaran penuh tidak menyertakan tepi ganda pada garis sambung (seam), sehingga garis sambung yang sama tidak dipotong dua kali. Garis batas yang tidak melintasi garis sambung menutup secara normal. Periksa lintasan yang dihasilkan; hal ini tidak mengubah penolakan garis sambung pada Adaptive di bawah.

Wrap membuka komponen di sepanjang satu garis sambung (seam). Jika tidak ada sudut garis sambung yang lolos tanpa mengenai fitur komponen, misalnya pada drum bertingkat dari file STEP dengan pocket yang dililitkan ke permukaan luarnya, wrap memotong garis sambungnya lurus melintasi pita polos pada permukaan luar atau tutup ujung, di tengah pita polos yang paling lebar, jauh dari semua fitur. Komponen ditolak hanya jika ada fitur yang melingkar penuh, sehingga setiap sudut mengenainya.

**Penolakan umum:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (wrap putar memerlukan solid tertutup, tetapi mesh terbuka: ada lubang pada permukaan); "at every angle the seam could take (a feature all the way round), ..." (pada setiap sudut yang mungkin untuk garis sambung, ada fitur yang melingkar penuh); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (fitur yang bukan hasil bubut, seperti bidang rata, alur pasak, atau lubang melintang, melintasi garis sambung); "the wrapped work has no radial extent to rough" (benda kerja yang dililit tidak memiliki rentang radial untuk roughing); "the height window leaves no station of the work to rough" (rentang ketinggian tidak menyisakan posisi benda kerja untuk roughing).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Tampilan lintasan flow yang bertransisi di antara dua tepi heliks yang dipilih pada rotor hasil bubut.](../../../operation-paths.svg#RotaryFlow)

**Untuk:** finishing pita heliks pada komponen hasil bubut, seperti sisi samping (flank) rotor ulir atau alur spiral, pada sumbu putar kontinu 4-axis. Lintasan bertransisi dari satu tepi pemandu yang dipilih ke tepi berikutnya, sehingga setiap lintasan mengikuti heliks. Pilih operasi ini jika cincin (Rotary Contour) atau lintasan lurus (Rotary Parallel) melintasi pita pada sudut yang buruk.

**Pilihan:** satu atau beberapa rantai tepi pada tab Geometry: tepi-tepi pita. Tidak ada Top Z atau Bottom Z: rantai yang dipilih membatasi pita. Rantai yang dipilih dibaca sebagai satu himpunan berurutan:

- Dua rantai menghasilkan pemesinan satu pita di antara keduanya.
- Tiga rantai atau lebih menghasilkan pemesinan satu pita untuk setiap pasangan yang bersebelahan. Rantai batas yang dipakai bersama dipotong satu kali, bukan dua kali.
- Satu rantai heliks tunggal menghasilkan pemesinan satu putaran penuh: tepi keduanya adalah lilitan berikutnya dari rantai yang sama.
- Rantai yang arahnya berlawanan dengan pasangannya ditelusuri mundur, dan catatan menyatakannya. Anda tidak perlu membalik pilihan.

Rotary Flow menolak kumpulan pemandu jika ada dua rantai pemandu mana pun yang bertemu atau berpotongan, tidak hanya yang bersebelahan. Pesan penolakan menyebut kedua pemandu dan titik potongnya.

**Rotation axis.** Sumbu ditetapkan secara eksplisit, tidak hanya diperoleh dari fitting: sumbu milik operasi itu sendiri, atau jika tidak ada, sumbu putar mesin melalui titik nol benda kerja. Jika keduanya tidak ada, sumbu di-fit ke model seperti pada Rotary Contour.

Sumbu yang dinyatakan tidak memerlukan bentuk benda putar. Silinder potongan miter (satu ujung tegak lurus, ujung lainnya dipotong miring), rotor ulir, komponen oval atau bercuping, dan komponen D-flat memakai garis yang dinyatakan, baik itu sumbu milik operasi sendiri maupun garis sumbu putar mesin. Penilai membaca garis yang dinyatakan itu sendiri dan tidak pernah hasil pencocokan ulang. Jika pencocokan komponen yang tepercaya berada pada garis yang sama, garis yang dinyatakan diterima. Jika pencocokan yang tepercaya berada pada garis yang berbeda, operasi ditolak dengan pesan yang menyebut sumbu hasil pencocokan milik komponen itu sendiri dan meminta Anda menyelaraskan komponen, dan garis yang dinyatakan tidak pernah diganti secara diam-diam. Komponen tanpa bentuk putar yang tepercaya (bentuk bebas) memakai garis pertama yang dinyatakan. Pada komponen berupa benda putar dengan beberapa fitur ujung, seperti bidang ujung yang bersudut, pemeriksaan menoleransi sebagian kecil muka yang tidak sesuai. Ball dapat menjangkau lembah pada komponen bercuping, dan pemeriksaan swept-ball tetap membuktikan setiap gerakan yang dihasilkan terhadap setiap facet. Jenis operasi sumbu putar lainnya tetap menolak komponen yang bukan berbentuk benda putar.

**Keep the cut off the tool's tip.** Di ujungnya, ball nose berputar dengan kecepatan potong yang hampir nol, sehingga ujung itu menggesek, bukan memotong. Baris ini pada tab Passes menggeser pemotongan dari garis tengah pahat, dengan salah satu dari dua metode yang fungsinya sama. Pilih satu di daftar tarik-turunnya; hanya baris milik metode tersebut yang tampil di bawahnya, dengan satu baris keterangan tentang apa yang dilakukannya pada mesin:

- **Off** (bawaan): pahat berdiri di atas sumbu dan memotong pada garis tengahnya.
- **Tilt the tool**: baris **Tool lead angle**, **Side tilt angle**, dan **Max tilt**. Pahat miring dari arah radial sebesar sudut-sudut tersebut; **Max tilt** adalah kerucut batas bukaan kemiringan, dan tidak membatasi hal lain. Pada mesin dengan dua sumbu putar, keduanya bergerak untuk mempertahankan kemiringan. Pada mesin dengan satu sumbu putar (meja 4 sumbu), lead memutar pahat terhadap sumbu putar itu, dengan memiringkannya ke arah putaran setiap lintasan terhadap sumbu; lintasan yang berjalan sepanjang sumbu, atau yang berputar ke dua arah (pemandu berbentuk kurva S), ditolak saat generate dengan pesan yang menyebut namanya, demikian pula side tilt, yang memiringkan pahat ke arah sumbu putar. Pada mesin mill-turn yang satu-satunya sumbu putarnya adalah C milik spindel, nilai C yang dibubuhkan menahan live tool pada posisi radialnya, sehingga kemiringan apa pun ditolak saat generate dengan pesan yang menyebutnya. Pahat mengambil posisi miring lintasan itu di ruang kosong, di atas komponen, lalu melakukan plunge dalam posisi miring tersebut.
- **Shift the tool**: baris **Lateral shift**. Pahat tetap tegak, pada arah radial, dan ball berada sejauh nilai itu di samping sumbu, sehingga sisinya yang memotong, bukan ujungnya: nilai positif berarti ke depan (-Y mesin, pada sumbu A terhadap +X), nilai negatif berarti ke belakang. Nilai ketinggian tetap berupa bagian radialnya. Geseran memerlukan sumbu yang dinyatakan (milik operasi sendiri, atau sumbu putar mesin); dengan sumbu hasil pencocokan, geseran ditolak, karena sumbu hasil pencocokan tidak memiliki sisi depan atau belakang. Geseran yang terlalu besar sehingga ball tidak dapat menjangkau komponen ditolak dengan pesan yang menyebutnya.

Mengganti metode di daftar tarik-turun tidak mengubah nilai apa pun: metode lama tetap ada di program sampai Anda mengisi nilai metode yang baru, dan setelah itu metode lama disisihkan. **Off** mengatur kedua metode menjadi 0; selama halaman tetap pada operasi tersebut, memilih kembali suatu metode akan mengembalikan nilainya. Proyek yang menyatakan kemiringan dan geseran sekaligus (disimpan sebelum keduanya saling meniadakan, atau diatur melalui MCP) menampilkan pilihan itu sebagai perlu diperbaiki, dengan baris kedua metode terbuka, dan generate menolaknya: "Rotary Flow: lead/side tilt and shift both set; pick one". Atur salah satunya menjadi 0, atau pilih metode yang akan dipertahankan.

**Pahat.** Pahat ball nose, end mill datar, atau pahat bull nose. Dua yang terakhir mengikuti lintasan flow milik pahat bola: setiap titik digeser ke luar sepanjang sumbu pahat sampai pemotong yang sebenarnya bertumpu pada komponen. Pada muka datar, pahat berdiri tegak lurus terhadap bidang datar itu, seperti pose pahat bola, dan melintasinya dalam satu gerakan.

> Program dengan end mill datar atau pahat bull nose **belum dapat di-post**. Pemeriksaan menemukan gouge (pahat memotong terlalu dalam) oleh pahat yang sebenarnya, tetapi tidak mengukur sisa benda kerja yang ditinggalkan pahat, sehingga post ditolak. Gunakan pahat ball nose untuk komponen yang ingin Anda potong.

Dengan kedua pahat ini, operasi menolak hal-hal berikut dengan pesan yang menyebutkannya:

- allowance;
- sebuah kedalaman potong (stepdown);
- sebuah pass lead: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (gerakan lead pada lintasan direncanakan dan dibuktikan untuk pahat bola, dan belum dibuktikan untuk pahat datar atau bull nose; atur pass lead ke none);
- sudut lead atau sudut lag;
- geseran lateral;
- gaya sambungan lintasan **Spiral** dan **Spiral lap** (gunakan **Lift**).

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance radius | 25 di atas puncak benda kerja, dibaca sebagai radius pusat ball terhadap sumbu; ditampilkan sebagai [silinder](#height-cylinders-of-the-rotary-kinds) |
| Heights | Radius retract | nonaktif: gerakan link pada radius clearance |
| Lintasan | Sumbu rotasi | mengikuti mesin |
| Lintasan | Jauhkan pemotongan dari ujung pahat | Off: ball berdiri di atas sumbu |
| Lintasan | Allowance | 0: ball berjalan mengikuti komponen |
| Lintasan | Kedalaman potong (radial) | Satu lintasan: seluruh kedalaman dalam satu level (lihat [Kedalaman potong pada Rotary Flow](#stepdown-on-rotary-flow)) |
| Lintasan | Jumlah lintasan maksimum | Tanpa batas; ditampilkan setelah kedalaman potong diisi |
| Lintasan | Step over | Otomatis: menurut hukum scallop; nilai yang dinyatakan adalah jarak pada radius terluar pita |
| Lintasan | Gaya link | Lift |
| Lintasan | Lead / side tilt / max tilt (Tilt) | 0 / 0 / 90 |
| Lintasan | Geseran lateral (Shift) | 0 |
| Lintasan | Cusp height | 0.05: batas tinggi scallop antarlintasan |
| Lead in / Lead out | Lead tangensial | nonaktif: plunge radial menuju setiap lintasan dan angkat radial dari lintasan itu; aktif, radius dalam mm (2 saat diaktifkan) |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge / Climb milling | 1200 / 300 / aktif |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Allowance pada jenis operasi ball sumbu putar

**Stock to leave** pada tab Passes (mm, bawaan 0) menyisakan bahan pada komponen untuk lintasan berikutnya. Fungsinya sama pada Rotary Flow, Rotary Guided, dan Rotary Parallel. Pusat ball berada sejauh itu lebih jauh dari komponen, sepanjang normal permukaan: operasi merencanakan ball beradius `r + stock to leave` pada komponen. Batas henti ujung curam, batas henti ujung tipis, dan pengaman swept-ball dihitung untuk ball yang lebih besar itu, sehingga setiap gerakan mempertahankan allowance. Program NC tetap menyatakan ujung ball yang sebenarnya.

- Gunakan untuk pengkasaran atau semi-finishing dengan ball besar, lalu lakukan finishing dengan jenis operasi yang sama dan ball yang lebih kecil pada nilai 0.
- Verify menilai program terhadap komponen yang diperbesar sebesar allowance. Allowance tidak dilaporkan sebagai bahan sisa. Ball yang masuk ke dalam allowance dianggap gouge (pahat memotong bagian yang tidak boleh dipotong). Cusp antarlintasan diukur untuk ball yang sebenarnya pada permukaan yang diperbesar, sehingga scallop-nya adalah scallop yang ditinggalkan ball yang sebenarnya.
- Batas step over mengikuti ball yang sebenarnya. Step over yang terlalu besar untuk ball yang sebenarnya pada nilai 0 juga ditolak ketika ada allowance.
- Nilai 0 menghasilkan program yang sama seperti sebelumnya, dan file proyek tidak menuliskan kuncinya.
- Nilai negatif ditolak saat Anda menerapkannya atau membuka file. Nilai yang begitu besar sehingga ball yang diperbesar tidak memiliki ukuran berhingga ditolak saat Anda melakukan generate.
- Notes mencantumkan allowance tersebut.
- Radius clearance dan radius retract adalah radius pusat ball, sehingga tidak berubah. Pada Rotary Parallel, keduanya adalah radius ujung pahat: gerakan cepat dan link kemudian berada lebih jauh ke luar sebesar allowance.
- Pada Rotary Parallel, pita radial yang dinyatakan membatasi pemotongan: lintasan tetap berada di antara Top R dan Bottom R yang dinyatakan, dengan memperhitungkan allowance. Jika suatu lintasan tidak dapat tetap berada di dalam pita, operasi ditolak dan gerakannya disebutkan. Pada Rotary Guided, pita dinyatakan dalam radius pusat ball, sehingga allowance tidak mengubahnya.
- Operasi berikutnya dinilai terhadap benda kerja yang dideklarasikan, bukan benda kerja yang ditinggalkan oleh lintasan ber-allowance. Ini aman, tetapi operasi berikutnya dapat melaporkan link atau pemegang pahat berada di dalam benda kerja yang sebenarnya sudah terbuang.

<a id="stepdown-on-rotary-flow"></a>

### Kedalaman potong pada Rotary Flow

**Stepdown (radial)** pada tab Passes (mm, bawaan kosong) melakukan pengkasaran pita secara bertingkat dalam level-level, dengan pola aliran yang sama dengan yang dipakai untuk finishing. Setiap level adalah pola finishing, yang ditahan di luar sebuah silinder terhadap sumbu rotasi:

- Silinder level pertama berada satu kedalaman potong di dalam radius luar benda kerja pada setting benda kerja tersebut. Setiap level sesudahnya berada satu kedalaman potong lebih ke dalam lagi. Level terakhir adalah pola finishing itu sendiri, pada **Stock to leave** milik operasi itu sendiri (atau pada komponen jika nilainya 0).
- Di tempat komponen berada di dalam silinder suatu level, level itu berjalan mengikuti silinder. Di tempat komponen menonjol ke luar silinder, level itu berjalan mengikuti komponen. Jadi, di setiap posisi, tidak ada level yang memotong lebih dari satu kedalaman potong di bawah level di atasnya, diukur secara radial. Hal ini berlaku di alur yang terlalu sempit bagi level-level atas maupun pada diameter terbuka.
- Setiap level diperiksa terhadap komponen yang diperbesar sebesar allowance, dengan aturan yang sama seperti Stock to leave. Verify membuang benda kerja gerakan demi gerakan, sehingga shank dan pemegang pahat pada setiap level diperiksa terhadap benda kerja yang ditinggalkan level-level sebelumnya.
- **Bagian tanpa bahan dilewati.** Gerakan yang seluruh pahatnya tetap berada di luar benda kerja tidak dijalankan dengan gerak makan. Gerakan yang sudah dipotong oleh level di atasnya juga tidak dijalankan lagi dengan gerak makan. Dengan gaya link **Lift**, lintasan dipotong dalam rentang-rentang yang benar-benar memotong. Di antara dua rentang, pahat ditarik ke silinder link, melakukan indeks, lalu plunge, seperti di antara dua lintasan. Level yang tidak memotong apa pun dibuang.
  - Benda kerja dibaca di sekeliling sumbu, posisi demi posisi: batang bertingkat, atau batang yang padanya pengkasaran sebelumnya meninggalkan alur atau sisi datar, dibaca sebagaimana adanya, bukan sebagai silinder yang melingkupinya. Setiap facet pada mesh benda kerja dihitung pada sudut terluarnya, karena mesh batang bulat adalah poligon tali busur dan batang yang sebenarnya berada pada sudut-sudut tersebut. Jadi, sisi datar pada blank berbentuk kotak atau segi enam dihitung pada sudut-sudutnya di seluruh lebarnya sendiri.
  - Pengujian ini membaca seluruh pahat di sepanjang gerakan: bola, mata potong, shank, dan pemegang pahat (sebagaimana dinyatakan dalam pustaka pahat; tidak ada apa pun di atas pemegang pahat). Dengan lead atau kemiringan samping, pahat miring menjauhi arah radial, dan gerakan di atas tonjolan rendah masih dapat membuat mata potong atau shank masuk ke tonjolan tinggi di sebelahnya. Gerakan seperti itu dipotong.
  - Tanpa lead dan tanpa kemiringan samping, suatu gerakan sama dengan milik level di atasnya bila kedua pusat bolanya berada di luar silinder level tersebut. Dengan lead atau kemiringan samping, pose bergantung pada arah gerak, sehingga suatu gerakan dihitung sebagai milik level di atasnya hanya bila sebuah level di atasnya melakukan gerakan yang persis sama: ujung pahat yang sama dan pose pahat yang sama.
  - Jala benda kerja harus tertutup. Jika tidak, kedalaman potong membaca silinder yang melingkupinya, dan Notes menyatakannya.
  - Apa yang sudah dibuang oleh operasi frais sebelumnya pada setting benda kerja yang sama juga merupakan ruang kosong: pengkasaran terindeks (3+2), pengkasaran putar atau pengkasaran 3 sumbu, dengan end mill solid, bull nose, atau ball nose. Notes menyatakan berapa operasi yang dibaca. Hanya yang pasti dipotong oleh pahat tersebut yang dihitung, beberapa perseratus milimeter di sebelah dalam lintasannya. Jika ragu, gerakan tersebut dipotong.
  - Pahat dibaca berdasarkan angka-angkanya (diameter, radius sudut, panjang bagian pemotong), bukan berdasarkan bentuk pemotong yang digambar.
  - Siklus lubang, pembubutan, pemotong indexable, operasi yang di-suppress, anggota folder pola, dan lintasan dengan kompensasi di kontrol tidak dibaca. Operasi yang belum di-generate juga tidak dibaca. Kedalaman potong di dalam folder pola tidak membaca operasi sebelumnya.
  - Tidak ada yang dibaca bila program membiarkan kontrol menghaluskan atau memadukan lintasan: **Smoothing** aktif pada opsi post dari setting benda kerja aktif atau dari setting benda kerja milik kedalaman potong itu sendiri (apa pun jenis operasi sebelumnya); Fanuc dengan kontrol kontur AI; LinuxCNC dengan kontrol lintasan G64 P (default-nya); Tormach PathPilot, Mach3, Mach4, dan TinyG, yang header-nya selalu menulis G64; file skrip post, atau post yang tidak disebutkan di sini, atau salinan post bawaan yang sudah diedit. Gunakan LinuxCNC dengan kontrol lintasan G61, atau post yang tidak menulis kata pemaduan, agar kedalaman potong membaca potongan sebelumnya.
  - Post atau opsi post yang baru dipilih saat Anda melakukan post (`cam.post` pada skrip, atau `--cps` dan `--post-option` pada baris perintah) diperiksa pada saat itu. Jika post atau opsi tersebut memadukan lintasan dan kedalaman potong telah membaca potongan sebelumnya, post ditolak dan pesannya menyebut kedalaman potong tersebut. Pilih post dan opsi itu untuk setting benda kerja, lalu generate kedalaman potong lagi: operasi itu kemudian memotong ruang kosong tersebut.
  - Potongan apa pun sebelum probe yang menetapkan titik nol benda kerja tidak dibaca: probe tersebut memindahkan kerangka koordinat. Probe yang di-suppress tidak di-post dan tidak memindahkan apa pun.
  - Kompensasi panjang pahat dan keausan, serta penghalusan yang diterapkan kontrol menurut pengaturannya sendiri, dianggap sebagaimana diatur oleh operator, sama seperti untuk setiap operasi lainnya. Pada kontrol yang menghaluskan secara default (misalnya Haas dengan G187 aktif secara default, atau Fanuc yang kontrol kontur AI-nya diatur oleh sebuah parameter), matikan fitur tersebut, atau jangan gunakan kedalaman potong setelah operasi sebelumnya.
  - Ruang kosong yang lebih dalam daripada yang dapat dijangkau mata potong bola tidak dilompati.
  - Bila operasi sebelumnya berubah, berpindah posisi dalam program, atau di-suppress, atau bila post, opsinya, atau **Smoothing** berubah, kedalaman potong menjadi usang: generate lagi.
  - Jika operasi sebelumnya tidak menyisakan apa pun untuk dipotong, kedalaman potong direncanakan seolah-olah operasi tersebut tidak memotong apa pun, dan Notes menyatakannya.
- Silinder penghubung dan silinder jarak aman dinaikkan, bila perlu, agar bola bebas dari benda kerja. Notes menyatakan bila silinder tersebut dinaikkan.
- **Max passes** membatasi jumlah level. Benda kerja yang memerlukan lebih banyak level ditolak, tidak pernah dipotong dalam level yang lebih sedikit. Nilai ini hanya dapat diatur bersama kedalaman potong: mengembalikan kedalaman potong ke satu lintasan akan menghapusnya.
- Notes memberikan kedalaman potong, level beserta silindernya, gerakan yang dilompati pada setiap level, dan level yang dihilangkan, jika ada.
- Bila dikosongkan, programnya sama seperti sebelumnya, dan file proyek tidak menulis key tersebut. Melalui MCP, atur `stepdown` dan `max_passes` di `params` pada `add_operation` atau `edit_operation`.
- **Dengan gaya penghubung spiral**, setiap level adalah seluruh spiral, yang ditahan di luar silinder level tersebut, dan pahat tidak diangkat di dalam satu level. Level terakhir adalah spiral finishing itu sendiri. Di antara dua level, pahat keluar ke silinder jarak aman, melakukan indeks, lalu melakukan plunge pada kecepatan pemakanan plunge.
  - Ruang kosong hanya dilompati sebelum potongan pertama suatu level dan sesudah potongan terakhirnya. Di antara keduanya, pahat tetap berada di bawah pada kecepatan pemakanan potong, juga di tempat yang daerahnya sudah diselesaikan oleh level di atasnya. Notes menyatakan berapa gerakan pada setiap level, dan berapa milimeter, yang bergerak dengan kecepatan pemakanan tanpa ada benda kerja yang tersisa.
  - **Lift** melompati ruang kosong tersebut, tetapi menarik pahat dan melakukan plunge pada setiap celah. Pada batang bulat di dalam bahan awal bulat, hanya sedikit atau tidak ada yang dapat dilompati, dan spiral merupakan program yang lebih pendek. Pada bentuk oval atau bidang rata di dalam bahan awal bulat, level-level yang dalam hanya memotong sebagian dari setiap putaran, dan spiral bergerak dengan kecepatan pemakanan mengelilingi sisanya.
  - Setiap level memutar sumbu putar ke arah yang sama, sehingga sudut sumbu terus bertambah dari level ke level.
  - Di tempat spiral menukik secara radial menuruni dinding, seperti ke dalam alur cincin, setiap level menukik lebih dalam daripada level di atasnya pada tempat yang sama, dan bola yang lebih dalam menyapu sudut yang lebih lebar. Di sana sisi bola dapat mengenai benda kerja lebih dari satu kedalaman potong, berupa irisan tipis di sepanjang dinding, dan inti bola sedikit lebih banyak. Pada alur 3 mm yang dipotong dengan bola 2.5 mm pada kedalaman potong 1 mm, kami mengukur hingga 1.06 mm pada inti dan 2.56 mm pada sisi dengan **Spiral**, serta 1.13 mm dan 2.68 mm dengan **Spiral lap**. Setiap level yang menukik memberikan peringatan: operasi menampilkan **Review**, halaman operasi dan daftar Issues menyebut level tersebut, dan post tidak ditahan. Peringatan ini hanya membaca lintasan pahat, bukan benda kerja di samping tukikan, sehingga bersifat hati-hati: peringatan dapat menyebut level yang sisinya tetap dalam satu kedalaman potong. Gunakan **Lift** bila beban tersebut penting: lintasannya tidak menukik.
- Kedalaman potong memerlukan benda kerja dari setting benda kerja. Kedalaman potong yang tidak di atas 0, Max passes di bawah 1, atau Max passes tanpa kedalaman potong akan ditolak saat Anda menerapkannya atau membuka file.

**Batasan kedalaman potong.**

- Level-level hanya memotong pita. Benda kerja di samping pita yang tidak melingkari seluruh komponen tetap setinggi penuh. Shank atau pemegang pahat pada level yang dalam dapat mengenai dinding tersebut. Verify kemudian melaporkan tumbukan shank atau pemegang pahat dan memblokir post. Gunakan pita yang mencakup benda kerja, mata potong (flute) yang lebih panjang, atau lakukan pengkasaran pada sisanya terlebih dahulu.
- Kedalaman potong membatasi kedalaman radial setiap level. Pada dinding yang miring melintang terhadap lintasan, bola juga memotong ke samping, seperti pada setiap lintasan finishing. Beban pemotongan tidak diperiksa.
- Lead atau kemiringan samping yang tidak dapat dibuktikan oleh lintasan finishing ditolak pada setiap level, dan pesannya menyebut namanya.

**Link style.** **Lift**, yaitu default, menarik setiap lintasan ke silinder penghubung lalu melakukan step over. **Spiral** menjaga pahat tetap dalam pemotongan. Pada pita penuh, yang kedua tepinya berupa loop tertutup yang bertemu dalam jarak step over, pita tersebut menjadi satu spiral kontinu: spiral masuk pada tepi pertama, berputar ke satu arah saja, maju satu step over setiap putaran, dan keluar pada tepi kedua. Tidak ada sambungan, tidak ada gerakan penghubung, dan tidak ada putaran balik lewat jalan yang panjang, sehingga tidak ada irisan tipis yang tertinggal tanpa dipotong pada sambungan. Pada pasangan tepi terbuka, **Spiral** melakukan ramp melintasi permukaan pita sebesar satu step over setiap lap; bila pada permukaan tidak dapat dibuktikan bahwa penyeberangan itu aman, lompatan **Lift** digunakan di tempat itu. **Spiral lap** mempertahankan pola lap-dan-ramp tersebut, juga pada pita penuh. Bila pita berputar pada sumbu C yang jarak geraknya terbatas, kedua gaya spiral ditolak, dan pesannya menyebut namanya: keduanya tidak memiliki penarikan penghubung tempat sumbu C dapat diputar balik. Gunakan **Lift** pada kasus itu, atau mesin yang sumbu C-nya berputar tanpa batas.

**Tangential lead.** Tab Lead in / Lead out memiliki lead yang sama dengan Rotary Guided. Dengan lead aktif, pahat tidak lagi melakukan plunge lurus ke bawah ke awal setiap lintasan, atau terangkat lurus dari ujungnya, di tempat bekas tersebut akan tertinggal pada pita jadi. Pahat masuk mengikuti setengah lingkaran dengan radius yang ditentukan, yang bertemu lintasan dengan bergerak searah dengannya, dan keluar mengikuti setengah lingkaran cerminannya. Lingkaran itu terletak pada bidang yang dibentuk oleh lintasan dan garis radial dari sumbu, dan pahat mempertahankan posenya selama melaluinya: sumbu putar tidak berputar selama lead. Dengan sudut lead atau sudut kemiringan ke belakang (lag), atau geseran lateral, lead juga mempertahankan pose tersebut. Lead digunakan di mana pun pahat terangkat: saat masuk ke lintasan pertama, di antara lintasan dengan link **Lift**, di antara pita, dan saat keluar dari lintasan terakhir. Link **Spiral** yang tetap berada dalam pemotongan tidak memakai lead: spiral mendapat satu lead in untuk masuk ke spiral dan satu lead out untuk keluar darinya. Di tempat link **Spiral** beralih ke lompatan **Lift**, lompatan itu memakai lead. Setiap lead diperiksa sebelum ditulis, seperti lead pada Rotary Guided: lead harus tetap berada di bawah radius penarikan (atau radius jarak aman), dan tidak boleh ada bagian pahat - bola, mata potong, shank, dan pemegang pahat, masing-masing pada diameternya sendiri dan dengan ujung datarnya sendiri - yang menyentuh komponen di mana pun sepanjang plunge atau pengangkatan, setengah lingkaran, atau putaran pahat yang dimiringkan di ruang bebas. Lead diperiksa terhadap model, bukan benda kerja. Lead yang tidak lolos pemeriksaan tidak disertakan: lintasan itu tetap memakai plunge atau pengangkatannya, dan catatan menyebut lintasan tersebut (lintasan 3 dari pita 1) beserta alasannya. Catatan terakhir menghitung jumlah lead yang ditulis. Radius yang tidak lebih dari 0 ditolak, dengan namanya disebut dalam pesan. Lead belum dapat digabungkan dengan **Stepdown** atau **Stock to leave** di atas 0: masing-masing ditolak dengan namanya disebut dalam pesan ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), karena lead pada suatu level kedalaman potong belum diperiksa terhadap benda kerja yang ditinggalkan level di atasnya, dan lead dengan allowance belum terbukti dari awal sampai akhir melalui operasi. Matikan lead untuk lintasan tersebut.

**Penolakan yang umum:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band"; "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface"; "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it"; "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (pahat datar atau bull nose pada komponen yang diputar terhadap Y, ketika putaran pahat akan membuat `B` berputar melewati 180 derajat); "Rotary Flow: a stepdown needs the setup's stock ..."; "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty".

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Contoh kasus**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Tampilan lintasan yang membentang sepanjang batang bubut, masing-masing melengkung seperti tepi pemandu terpilih yang mengarahkannya.](../../../operation-paths.svg#RotaryGuided)

**Untuk:** finishing komponen yang terpuntir atau beralur pada sumbu putar 4 sumbu kontinu, seperti bahan awal mata bor ulir, batang terpuntir, atau ulir yang kisarnya berubah, dengan lintasan yang membentang sepanjang komponen. Setiap lintasan mengikuti puntiran pemandu yang dipilih, sehingga pahat memotong searah galur, bukan melintanginya. Pilih operasi ini bila lintasan lurus Rotary Parallel memotong puntiran pada sudut yang buruk, atau bila arah puntiran berbalik di sepanjang komponen.

**Pilihan:** satu atau beberapa rantai tepi pada tab Geometry: yaitu pemandu. Pemandu adalah tepi yang membentang sepanjang komponen, satu arah sepanjang sumbu, searah dengan jalannya lintasan: tepi galur, lipatan, atau garis sambungan sepanjang batang. Jangan pilih loop ujung atau bibir yang mengelilingi komponen. Rotary Flow menerima tepi semacam itu sebagai sisi pitanya, tetapi pemandu tidak boleh berupa tepi tersebut: tepi itu berbalik arah sepanjang sumbu, dan Rotary Guided menolaknya dengan menyebut namanya dalam pesan. Baris pertama grup Selection pada tab Geometry menyatakan hal ini, dan tooltip-nya memberikan aturan lengkapnya.

Rantai yang berbagi satu ujung bergabung menjadi satu pemandu, dan tab Geometry menamainya **Guide 1**, **Guide 2**, dan seterusnya: Ctrl+click (Cmd+click di macOS) menambahkan potongan berikutnya dari garis sambungan. Muka atau titik ditolak. Garis sambungan tangen pada model STEP (tempat fillet bertemu dinding) hanya dapat dipilih bila model memiliki tabel muka B-rep. Jika garis sambungan tidak menyala, impor model sekali lagi.

**Pemandu mengarahkan; pemandu tidak membatasi.** Berbeda dengan Rotary Flow, pemandu tidak menandai tepi area. Lintasan mencakup seluruh komponen, mengelilinginya penuh dan dari ujung ke ujung sepanjang sumbu. Di antara dua pemandu, puntiran setiap lintasan berubah secara berangsur dari satu pemandu ke pemandu berikutnya. Untuk memesin hanya sebagian panjangnya, tentukan **Axial window**.

- Setiap lintasan berjalan satu arah sepanjang sumbu dan memotong secara climb milling (atau konvensional) dengan cara yang sama. Di antara lintasan, pahat terangkat ke radius penarikan (atau radius jarak aman) dan kembali ke sisi awal.
- Di tempat arah puntiran berbalik, lintasan mengikutinya dan sumbu A berbalik arah di sana; catatan menyebutkan di stasiun mana.
- Pemandu yang berbalik arah sepanjang sumbu (misalnya loop ujung) ditolak, dengan namanya disebut dalam pesan: lintasan tidak dapat mengikutinya dari ujung ke ujung. Pemandu yang lebih pendek daripada satu diameter bola sepanjang sumbu (bibir ujung yang tegak lurus tidak membentang sama sekali sepanjang sumbu) juga ditolak. Kedua pesan penolakan menyebutkan apa yang harus dipilih sebagai gantinya.

**Rotation axis.** Sama seperti pada Rotary Flow: sumbu yang ditentukan pada operasi itu sendiri, jika tidak ada maka sumbu putar mesin melalui titik nol benda kerja, jika tidak ada maka sumbu yang dicocokkan pada model. **Lateral shift** memerlukan sumbu yang ditentukan.

**Keep the cut off the tool's tip.** Baris yang sama seperti pada [Rotary Flow](#rotary-flow), dengan **Tilt the tool** ditahan dalam keadaan nonaktif: jenis ini belum memiliki kemiringan pahat, dan kemiringan lead atau kemiringan samping yang dinyatakan oleh proyek ditolak saat generate (pilihan tersebut lalu terbaca Tilt, dengan baris-barisnya terbuka agar dapat diatur ke 0). **Shift the tool** membuka **Lateral shift**.

**Do not touch.** Pada tab Geometry, di bawah **Boundary**, pilih **Pick protected**, pilih muka atau rantai tepi yang harus dijauhi pahat (muka yang sudah di-finishing, muka datum, ujung yang dicekam), pilih **Done**, atur **Clearance**, lalu tekan **Apply**. Lintasan yang akan membawa bola, mata potong, atau shank lebih dekat ke item yang dilindungi daripada jarak aman akan berhenti sebelumnya, terangkat ke radius penarikan, dan mulai lagi setelahnya. Catatan menyebut setiap item yang dilindungi dan berapa banyak ruas yang berhenti karenanya. Link di atas item itu juga diperiksa: jika radius penarikan begitu rendah sehingga pengangkatan, gerakan menyeberang, atau plunge menjadi lebih dekat daripada jarak aman, operasi ditolak dengan "raise the retract"; naikkan **Retract** (dan **Clearance**) atau turunkan jarak aman. Setiap gerakan kemudian diperiksa terhadap item yang dilindungi dengan seluruh pahat, termasuk pemegang pahat; gerakan yang masih terlalu dekat ditolak dengan namanya disebut dalam pesan dan tidak dapat di-post. Sumbu rotasi dan pemandu tetap membaca seluruh model. Dengan **Stock to leave**, pahat tetap berjarak sejauh jarak aman ditambah allowance dari item yang dilindungi, sama seperti pada jenis lainnya. Rotary Parallel bekerja dengan cara yang sama.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance radius | 25 di atas puncak benda kerja, dibaca sebagai radius pusat ball terhadap sumbu; ditampilkan sebagai [silinder](#height-cylinders-of-the-rotary-kinds) |
| Heights | Radius retract | nonaktif: gerakan link pada radius clearance |
| Lintasan | Sumbu rotasi | mengikuti mesin |
| Lintasan | Jauhkan pemotongan dari ujung pahat | Off; Shift the tool membuka **Lateral shift** (0). Tilt the tool tidak dapat dipilih: jenis ini belum memiliki kemiringan pahat |
| Lintasan | Allowance | 0: bola bertumpu pada komponen (sama seperti pada [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Lintasan | Kedalaman potong (radial) | Satu lintasan: seluruh kedalaman dalam satu level (lihat [Kedalaman potong pada Rotary Guided](#stepdown-on-rotary-guided)) |
| Lintasan | Jumlah lintasan maksimum | Tanpa batas; ditampilkan setelah kedalaman potong diisi |
| Lintasan | Step over | Auto: menurut hukum scallop; nilai yang ditentukan adalah jarak terbesar antara pusat bola pada lintasan yang bersebelahan, di setiap stasiun (jarak antarlintasan tidak seragam) |
| Lintasan | Cusp height | 0.05: batas tinggi scallop antarlintasan |
| Lintasan | Axial window | off: seluruh komponen sepanjang sumbu; dari dan sampai dalam mm sepanjang sumbu dari titik nol benda kerja |
| Lead in / Lead out | Lead tangensial | nonaktif: plunge radial menuju setiap lintasan dan angkat radial dari lintasan itu; aktif, radius dalam mm (2 saat diaktifkan) |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge / Climb milling | 1200 / 300 / aktif |

**Pahat.** Pahat ball-nose, end mill datar, atau pahat bull nose. End mill datar dan bull nose mengikuti lintasan bola, dengan setiap titik digeser keluar sepanjang garis radialnya sampai pisau yang sebenarnya (muka datarnya, bibirnya, atau sudutnya) bertumpu pada komponen. Setiap gerakan antara dua titik semacam itu diperiksa dengan pisau yang sebenarnya dan dipotong menjadi ruas yang lebih pendek di tempat yang memang harus demikian. Di tempat lintasan menyeberangi bidang rata dengan sumbu putar ditahan, ruas-ruas pada satu garis digabungkan kembali, sehingga lintasan tetap berupa satu gerakan panjang. Pahat bull nose yang panjang galurnya lebih pendek daripada radius sudutnya ditolak, dengan namanya disebut dalam pesan: pemeriksaan tidak dapat membaca sudut pahat semacam itu pada lintasan yang disertai putaran sumbu putar.

> Program dengan end mill datar atau pahat bull nose **belum dapat di-post**. Pemeriksaan menemukan gouge (pahat memotong terlalu dalam) oleh pahat yang sebenarnya, tetapi tidak mengukur sisa benda kerja yang ditinggalkan pahat, sehingga post ditolak. Gunakan pahat ball nose untuk komponen yang ingin Anda potong.

Dengan end mill datar atau pahat bull nose, operasi menolak hal berikut dengan pesan yang menyebut namanya:

- geseran lateral;
- allowance;
- kedalaman potong atau max passes;
- lead tangensial;
- item **Do not touch**;
- benda kerja yang masih berlanjut melewati salah satu ujung model, kecuali jendela aksial berhenti paling sedikit sejauh diameter pahat ditambah toleransi sebelum ujung tersebut;
- sudut lead atau sudut kemiringan samping (ditolak untuk semua pahat pada jenis ini).

Pahat berdiri pada garis radial dari sumbu. Kemiringan lead dan kemiringan samping belum tersedia pada jenis ini; proyek yang menyatakannya ditolak dengan pesan yang menyebut namanya, dan tab Passes kemudian menampilkan kedua sudut tersebut agar Anda dapat mengaturnya ke 0.

**Tangential lead.** Dengan lead aktif, pahat tidak lagi melakukan plunge lurus ke bawah ke awal setiap lintasan, atau terangkat lurus dari ujungnya, yang akan meninggalkan bekas pada permukaan akhir. Pahat masuk sepanjang setengah lingkaran dengan radius yang ditentukan, yang bertemu lintasan sambil bergerak searah dengannya, dan keluar sepanjang setengah lingkaran cerminannya. Lingkaran tersebut terletak pada bidang yang dibentuk oleh lintasan dan garis radial dari sumbu, sehingga naik menjauhi komponen seperti halnya plunge, dan pahat mempertahankan posenya sepanjang lingkaran itu: sumbu putar tidak berputar selama lead. Lead digunakan di setiap tempat pahat terangkat: saat masuk ke lintasan pertama, di antara lintasan, di tempat celah kosong membagi lintasan, dan saat keluar dari lintasan terakhir. Setiap lead diperiksa sebelum ditulis: lead harus tetap di bawah radius penarikan (atau radius aman), dan tidak boleh ada bagian pahat - bola, mata potong, tangkai pahat, dan pemegang pahat, masing-masing pada diameternya sendiri dan dengan ujung datarnya sendiri, diperbesar ke semua sisi sebesar allowance jika ada (ujung datarnya juga) - yang menyentuh komponen di mana pun sepanjang plunge atau pengangkatan, setengah lingkaran, atau putaran pahat yang dimiringkan di udara. Lead diperiksa terhadap model, bukan benda kerja: lead ke dalam celah yang masih berisi benda kerja akan memotong menembusnya dengan kecepatan pemakanan, sama seperti yang akan dilakukan plunge. Lead yang tidak lolos tidak ditulis: lintasan itu tetap memakai plunge atau pengangkatannya, dan Notes menyebutkan lintasan tersebut beserta alasannya. Catatan terakhir menghitung jumlah lead yang ditulis. Radius yang tidak di atas 0 ditolak dengan pesan yang menyebut namanya.

<a id="stepdown-on-rotary-guided"></a>

### Kedalaman potong pada Rotary Guided

**Stepdown (radial)** pada tab Passes (mm, secara default kosong) melakukan roughing komponen dalam beberapa level dengan lintasan terpandu yang sama dengan yang melakukan finishing. Level-level tersebut mengikuti aturan [Kedalaman potong pada Rotary Flow](#stepdown-on-rotary-flow):

- Level pertama memuat lintasan di luar silinder yang berada satu kedalaman potong di dalam radius luar benda kerja pada setting benda kerja; setiap level sesudahnya memuat lintasan satu kedalaman potong lebih ke dalam lagi. Level terakhir adalah lintasan finishing itu sendiri, pada **Stock to leave** milik operasi itu sendiri (atau pada komponen bila nilainya 0). Jadi tidak ada level yang memotong lebih dari satu kedalaman potong di bawah level di atasnya, diukur secara radial.
- **Ruang kosong dilewati.** Bagian lintasan yang berada di luar benda kerja, atau yang sudah dipotong oleh level di atasnya, tidak dijalankan dengan kecepatan pemakanan. Setiap lintasan dipotong pada rentang-rentang yang memotong benda kerja. Di antara dua rentang, pahat ditarik sepanjang garis radial ke silinder penghubung, melakukan indeks, lalu plunge sepanjang garis radial berikutnya, seperti di antara dua lintasan. Level yang tidak memotong apa pun dibuang, dan Notes menyatakannya. Versi ini membaca benda kerja sebagai silinder yang melingkupi benda kerja pada setting benda kerja, bukan benda kerja yang telah dibuang oleh operasi sebelumnya.
- Setiap level diperiksa terhadap komponen yang diperbesar sebesar allowance, dan seluruh program diperiksa sekali lagi dengan bola yang sebenarnya terhadap komponen. Verify membuang benda kerja gerakan demi gerakan, sehingga tangkai pahat dan pemegang pahat pada setiap level diperiksa terhadap benda kerja yang ditinggalkan oleh level-level sebelumnya.
- **Do not touch** berlaku pada setiap level seperti pada lintasan finishing: setiap level berhenti sebelum mencapai item yang dilindungi dan berlanjut setelahnya, dan setiap gerakan penghubung serta setiap sambungan antarlevel diperiksa terhadap item-item tersebut. Level yang karena item yang dilindungi tidak menyisakan apa pun untuk dipotong akan dibuang, dan Notes menyatakannya.
- Silinder penghubung dan silinder jarak aman dinaikkan, bila perlu, agar bola bebas dari benda kerja. Notes menyatakan bila silinder tersebut dinaikkan.
- **Max passes** membatasi jumlah level. Benda kerja yang memerlukan lebih banyak level ditolak, tidak pernah dipotong dalam level yang lebih sedikit. Nilai ini hanya dapat diatur bersama kedalaman potong: mengembalikan kedalaman potong ke satu lintasan akan menghapusnya.
- Notes mencantumkan kedalaman potong, level-level beserta silindernya, dan level yang dibuang jika ada.
- Bila dikosongkan, programnya sama seperti sebelumnya, dan file proyek tidak menulis key tersebut. Melalui MCP, atur `stepdown` dan `max_passes` di `params` pada `add_operation` atau `edit_operation`.
- Kedalaman potong memerlukan benda kerja pada setting benda kerja dan pahat bola yang dapat memotong di pusat (centre-cutting): setiap rentang dimasuki dengan plunge sepanjang radius, ke dalam benda kerja yang ditinggalkan oleh level di atasnya. **Lateral shift** dapat dipakai bersama kedalaman potong; kemiringan lead dan kemiringan samping tetap ditolak pada jenis ini, dengan atau tanpa kedalaman potong.
- Kedalaman potong dengan **Tangential lead** aktif ditolak dengan pesan yang menyebut namanya. Lead diperiksa terhadap komponen, bukan terhadap benda kerja yang ditinggalkan oleh level-level di atasnya, dan busurnya melewati awal rentang: di luar ujung komponen, di sana terdapat benda kerja yang belum dipotong oleh level mana pun. Matikan lead untuk level-level roughing; lintasan finishing tanpa kedalaman potong dapat tetap memakainya. Kedalaman potong yang tidak di atas 0, Max passes di bawah 1, atau Max passes tanpa kedalaman potong ditolak saat Anda menerapkannya atau membuka file.

**Penolakan yang umum:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". Pada mesin dengan jarak gerak sumbu putar yang terbatas, lintasan yang berputar melewati jarak gerak tersebut ditolak, dan post diblokir dengan pesan yang menyebut namanya.

## Multi-Axis Rough

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Tampak level-level roughing dengan sumbu pahat yang miring di dekat dinding.](../../../operation-paths.svg#MultiAxisRough)

**Untuk:** roughing level demi level dari 3D Pocket, gerakan demi gerakan, dengan spindel diposisikan miring di tempat dinding atau sudut memerlukannya dan tegak di tempat permukaan dasar tidak memerlukan kemiringan. Pilih operasi ini daripada 3D Pocket bila tangkai pahat atau pemegang pahat akan mengenai dinding yang dalam pada pose tegak.

**Pilihan:** tidak ada; operasi ini melakukan roughing di sekeliling seluruh model. Seperti [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) untuk seluruh model, operasi ini membersihkan sampai ke garis kontur benda kerja, termasuk benda kerja yang jauh dari siluet, dan diteruskan melintasi mulut takik yang terbuka tanpa meninggalkan punggungan selebar radius pahat. Komponen lain tetap dilindungi oleh pemeriksaan yang sama.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Kedalaman potong | 5 |
| Lintasan | Step over / Allowance | 3 / 0 |
| Lintasan | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Lintasan | Lead / kemiringan samping / kemiringan maks | 0 / 0 / 90 |
| Lintasan | Hindari tabrakan shank | nonaktif |
| Lintasan | Toleransi | 0.05 (anggaran verifikasi) |
| Lead in / Lead out | Gerakan masuk | Plunge |

Penolakannya sama dengan penolakan 3D Pocket, ditambah pemeriksaan pose di atas.

<a id="multi-axis-deburr"></a>

## Multi-Axis Deburr

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Penampang pahat chamfer yang dimiringkan ke pematahan tepi, dengan satu sisi kerucutnya pada bidang chamfer.](../../../operation-paths.svg#MultiAxisDeburr)

**Untuk:** pematahan tepi [Deburr](@/guide/operations/operations-3d.md#deburr) dengan sumbu pahat dimiringkan ke setiap pematahan. Satu sisi kerucut terletak pada bidang chamfer, sehingga tepi yang tidak dapat dijangkau oleh kerucut tegak mendapat pematahan yang sama.

**Pilihan:** tidak ada; seperti Deburr, operasi ini menemukan tepi yang tersingkap pada model, dengan filter tepi dan ukuran pematahan yang sama. Benda kerja harus berupa model sumber itu sendiri. Setting benda kerja dapat memuat komponen lain. Setiap gerakan diperiksa terhadap komponen tersebut pada kemiringannya sendiri, dan juga selama kemiringan berubah. Pahat tidak berbelok menghindari komponen lain: lintasan yang masuk ke komponen lain tetap dibuat, tetapi verify menandainya dan post menolaknya. Pemeriksaan yang sama dijalankan lagi saat post, sehingga komponen yang Anda tambahkan atau pindahkan belakangan juga ditemukan.

Loop tepi tertutup yang berbelok ke arah sisi pahat, seperti mulut sebuah jendela atau bibir sebuah pocket, dipotong mengelilingi seluruhnya sekaligus tanpa terputus. Di setiap sudut, pahat berbelok di tempat garis ujung pahat dari kedua tepi bertemu (mitre), bukan di verteks, sehingga sudut dan kedua ujung setiap tepi lurus mendapat pematahan tepi.

**Pahat:** pisau frais untuk membuat serong (chamfer mill). Jenis pahat lain ditolak ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...").

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Lebar pematahan tepi | 0.5 |
| Geometri | Sudut tepi minimum | 40 |
| Geometri | Tepi yang tidak terjangkau | Lewati dengan catatan (atau Tolak) |
| Lintasan | Mode sumbu | Kemiringan 5 sumbu (atau sumbu putar 4 sumbu, A mengelilingi X) |
| Lintasan | Lead / lag / kemiringan maks. | 0 / 0 / 30 |
| Lintasan | Penjagaan tangkai pahat dan pemegang pahat | Selalu aktif |

Batas kemiringan, lead, dan lag masing-masing dibatasi dari 0 hingga 85 derajat, dan 0 diperbolehkan. Nilai di luar rentang ditolak dengan menyebutkan nama kolom, rentang, dan nilainya, misalnya "max_tilt_deg must be from 0 to 85 degrees (got 86)". Lean, yaitu selisih antara lead dan lag, yang melebihi batas kemiringan ditolak dengan menyebutkan ketiga nilai tersebut. MCP `list_operation_types` menyatakan rentang ketiga kolom itu.

**Jangkauan.** Di sini kemiringan maks. diukur dari posisi alami tepi, dan lead dikurangi lag harus tetap berada di dalamnya. Tepi yang tidak memiliki posisi bebas halangan di dalam kemiringan maks. berada di luar jangkauan: **Skip with note** melewatinya dan mematahkan tepi lainnya, **Refuse** menghentikan operasi. Kerucut, tangkai pahat, dan pemegang pahat diperiksa terhadap komponen pada setiap posisi. Bila ada tepi yang terekspos tetapi tidak ada posisi yang dapat menjangkau satu pun, operasi ditolak dengan "no pose reaches the picked edges" (atau tepi terekspos di dalam jendela yang diprogram). Pesan tersebut memberikan kemiringan maks., jumlah segmen di luarnya, dan jumlah yang terhalang oleh tangkai pahat, pemegang pahat, atau kerucut, masing-masing dengan tempat pertamanya. Naikkan **Max tilt**, gunakan Axis5, gunakan pahat yang menjangkau lebih jauh dari pemegang pahatnya, atau patahkan tepi tersebut pada setting benda kerja yang lain.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
