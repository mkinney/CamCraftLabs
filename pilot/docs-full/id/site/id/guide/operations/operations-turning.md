+++
title = "Operasi pembubutan"
description = "Satu bagian untuk tiap jenis pembubutan: kegunaannya, pengaturan utama dan nilai bawaannya, pahat yang dipakainya, dan penolakan yang paling mungkin Anda temui."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini adalah referensi untuk jenis-jenis dalam grup **Turning** pada ribbon [operasi](@/guide/operations/_index.md): Facing, Profile Rough, Profile Finish, Groove Rough, Groove Finish, Part, Threading, Chamfer, Taper, Multi-Pass, Form, dan Bore. Ribbon menampilkannya pada dokumen mesin bubut atau mill-turn (live tooling). Untuk tab-tabnya sendiri, lihat halaman tersebut; untuk arti penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

> **Dua arti "mill-turn".**
>
> - **Mill-turn (pahat berputar bertenaga)**: mesin bubut, atau pusat pembubutan multitugas, yang juga mengefrais dengan pahat berpenggerak di turret-nya, biasanya dengan sumbu C dan kadang-kadang sumbu Y. Inilah jenis mesin yang disebut CamCraft sebagai **Mill-turn**: `millturn.mch` bawaan (Multitasking 5-axis) dan tab **Mill-turning** pada ribbon.
> - **Pembubutan pada mesin frais**: mesin frais yang digunakan sebagai mesin bubut. Komponen berputar di spindel mesin frais, pahat bubut berdiri di atas meja, dan setiap pahat memiliki titik nol (work offset) sendiri. Mode setting benda kerja ini tersedia melalui MCP, mengikuti penelitian dalam #2580. Mode ini mengizinkan pembubutan dan operasi mengebor Drill di pusat (on-centre), tetapi menolak pengefraisan dan mengebor lubang melintang. Alur kerja UI dan posting yang lengkap belum tersedia.
>
> Dalam panduan ini, "mill-turn" selalu berarti jenis dengan pahat berputar bertenaga.

Panjang dalam mm (inci dalam dokumen inci), kecepatan pemakanan dalam mm/min (in/min). Nilai bawaan di bawah ini adalah nilai awal operasi yang baru dibuat: kecepatan pemakanan 1200, kecepatan pemakanan plunge 300, ketinggian aman (clearance) 25 di atas puncak benda kerja, Top of Part Z pada puncak model, ketinggian bawah (Bottom of Part Z atau bidang Parting Plane Z) pada dasar model, dan toleransi 0.05. Facing adalah pengecualian: operasi ini mulai di puncak benda kerja dan meratakan muka ke bawah sampai puncak model. Operasi yang diubah jenisnya tetap memakai angka yang sudah dimilikinya.

Biru menunjukkan gerakan operasi; garis putus-putus jingga menunjukkan pendekatan dan penarikan; abu-abu menunjukkan benda kerja. Skema ini bukan jalur NC hasil pembuatan dan tidak memiliki skala.

## Yang berlaku untuk semua jenis pembubutan

**Titik awal dan titik keluar.** Jenis pembubutan bekerja dari model yang diputar terhadap sumbunya: batasnya adalah siluet profil bubut itu sendiri, yang dibaca di antara kedua ketinggian, dan pengaturan Boundary tidak berlaku. Setiap jenis kecuali Threading (penguliran) menerima **Start point** dan **Exit point** pada tab Geometry, masing-masing berupa titik pada bidang (Z, X) mesin bubut (MCP: `picks`, dengan setiap pilihan menyatakan `z`-nya, dan radius dibaca terhadap sumbu pembubutan). Lintasan pertama mulai di titik awal dan lintasan terakhir pergi di titik keluar. Jika tidak ada titik yang dinyatakan, jalurnya sama seperti sebelumnya. Threading tetap memakai aturannya sendiri untuk titik mulai. Titik yang tidak dapat digunakan ditolak dengan pesan yang menyebutkan operasi dan titik tersebut:

- Facing, Profile Rough, Profile Finish, Chamfer, Taper, dan Multi-Pass (jenis dengan insert bernose): titik harus berada di ruang kosong di luar bahan, gerakan cepat menuju dan dari titik itu tidak boleh melintasi batang, dan gerakan pemakanan antara titik dan pemotongan harus menjaga nose tidak menyentuh komponen. Titik yang tidak mungkin ditolak dengan pesan yang menyebutkan titik tersebut.
- Groove Rough dan Groove Finish: aturan pisau menguji lebar pisau, bukan satu lingkaran. Semua hal berikut ditolak: titik di dalam radius batang atau sebelum ujung bebas batang sejauh setengah lebar pisau, gerakan cepat yang melintasi batang, asutan yang jalur sapuannya menyentuh komponen ditambah allowance (sehingga salah satu sisi pisau akan menembus dinding alur), asutan yang tidak datang searah panjang pisau, dan titik pada lintasan pisau yang memiliki busur.
- Part mempertahankan pusat lebar kerf, kedua sisi samping pisau, dan potongan yang dipilih; pemeriksaan akhir lebar kerf dijalankan pada seluruh lintasan. Form Turning mempertahankan profil mahkota dan potong radial di setiap lembah, dan perubahan Z bergerak di ruang bebas di luar bahan pada radius yang dipilih. Boring menerima radius pada gerakan mendekat atau menjauh secara radial antara nose yang terpusat dan dinding, dan, pada radius nose terpusat, menerima Z di sepanjang rute aksial. Boring memeriksa nose, kepala, dan shank terhadap komponen, benda kerja mentah, dan pemotongan yang sudah selesai, serta menolak rute diagonal yang tidak dapat dibuktikannya. Pemeriksaan sisipan penuh mencakup fixture tetap dan rahang yang berputar, dan saat posting pemeriksaan itu diulang terhadap penempatan fixture saat ini. Titik yang dipilih dapat ditolak di samping tingkatan lokal karena selubung jarak aman untuk jenis-jenis pembubutan luar bersifat konservatif.

**Pahat.** Setiap jenis operasi memeriksa jenis pahatnya: Facing, Profile Rough, Profile Finish, Chamfer, Taper, dan Multi-Pass memakai sisipan pembubutan; Groove Rough, Groove Finish, dan Part memakai pisau pembubutan alur; Threading memakai sisipan penguliran; Form memakai form gauge; Bore memakai pahat bubut dalam. Pahat yang salah ditolak dengan pesan yang menyebut namanya ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Nose radius sisipan, lebar pisau, lebar dan sudut bentuk sisipan ulir, serta lebar jalur dan radius mahkota form gauge diatur pada pahat, bukan pada operasi.

**Sumbu spindel.** Mesin bubut memprogram setiap diameter terhadap sumbu Z global (world Z) melalui titik nol benda kerja. Komponen yang sumbunya miring dari world Z, atau bergeser dari titik nol, melebihi yang dapat ditulis oleh post akan ditolak, sebelum pembuatan lintasan dan sekali lagi pada post: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it".

**Kecepatan potong dan kecepatan pemakanan per putaran.** Sisipan pembubutan, pisau pembubutan alur, form gauge, atau pahat bubut dalam dapat mencantumkan data pembubutan pada halaman pahat: **Surface speed** (m/min, ft/min dalam dokumen inci), **Feed per rev** (mm/rev), dan **Max rpm** miliknya sendiri. Jika data itu dicantumkan, setiap jenis pembubutan kecuali Threading memposting kecepatan potong konstan (G96); tanpa data itu, rpm pahat yang diposting (G97). Threading selalu berjalan pada rpm konstan: lintasan tersinkron memerlukannya. Saran pada tab Feeds membaca diameter ayun benda kerja; jika diterapkan, saran itu mengatur kecepatan pemakanan dalam mm/min yang diposting sebagai kecepatan pemakanan per putaran dari tabel.

**Batas atas rpm.** Suatu setting benda kerja dapat mencantumkan rpm maksimum nominal cekam atau koletnya (baris pencekam benda kerja pada halaman Setups). Kecepatan potong konstan dibatasi pada nilai terendah di antara batas mesin, batas pahat, dan batas tersebut. Bagian program dengan rpm konstan yang melebihinya ditolak pada post, tidak pernah dipangkas diam-diam: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Pemegang pahat.** Bodi pahat yang dipegang pada mesin bubut diperiksa pada setiap gerakan terhadap benda kerja sebagaimana bentuknya pada saat itu; hanya jejak pemotongan yang boleh menyentuh bahan.

**Tidak pada spindel benda kerja.** Post mesin bubut memutar benda kerja untuk jenis-jenis pembubutan dan untuk operasi Drill (mengebor) pada sumbu spindel. Jenis frais yang dikirim ke post mesin bubut ditolak ("a <kind> operation would be posted on the work spindle
- ..."), kecuali jika lintasannya mencantumkan sudut C: itu adalah pekerjaan live tool, dengan pahat yang berputar dan benda kerja ditahan pada C.

## Facing

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Tampak samping lintasan radial yang melakukan facing pada ujung batang yang berputar.](../../../operation-paths.svg#Facing)

**Kegunaan:** facing ujung batang tegak lurus terhadap sumbu, dengan masuk bertahap dari bagian atas komponen ke bidang facing. Pilih operasi ini untuk membersihkan ujung sebelum membuat profil; jenis profil membubut di sepanjang batang, bukan melintang pada ujungnya.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bidang facing | 25 di atas bagian atas benda kerja / bagian atas benda kerja / bagian atas model |
| Heights | Kedalaman potong (infeed aksial per anak tangga) | 0.5 |
| Lintasan | Toleransi | 0.05 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

Kedalaman potong harus tetap di bawah dua kali nose radius sisipan, atau punggung sisa di antara anak tangga akan tertinggal.

**Penolakan umum:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (kedalaman potong melampaui jangkauan nose; kecilkan kedalaman potong); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (facing adalah busur, bukan garis; nose radius tersebut hanya titik matematis, dan titik tidak dapat melakukan facing pada muka); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (tidak ada muka untuk di-facing; bidang facing berada pada atau di atas bagian atas komponen dan benda kerjanya); "the facing ladder would run ... stations - the stepdown is far too fine ..." (tangga facing akan memiliki terlalu banyak stasiun; kedalaman potong jauh terlalu kecil).

## Profile Rough

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Tampak samping lintasan roughing berurutan di luar profil bubutan.](../../../operation-paths.svg#ProfileRough)

**Kegunaan:** roughing profil luar turun mengikuti tangga yang terdiri atas anak tangga radial, dengan menyisakan lapisan tipis untuk lintasan finishing. Pilih operasi ini sebelum Profile Finish; pilih Multi-Pass untuk roughing dan finishing dalam satu operasi.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Heights | Kedalaman potong (lapisan radial per anak tangga) | 0.5 |
| Heights | Allowance | 0.25 |
| Lintasan | Toleransi | 0.05 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

Pahat melakukan plunge masuk di satu ujung jendela dan meluncur keluar di ujung lainnya.

Profile Rough menerima komponen putar dengan kerucut dan bahu tegak lurus. Pembuatan lintasan yang dahulu menolak model seperti itu karena garis-garis normalnya tidak memiliki sumbu rotasi bersama kini mencocokkan ulang titik bersama garis normal facet dalam toleransi jarak yang biasa, dan hanya memakai hasil pencocokan ulang itu jika setiap kontak asli tetap berada dalam toleransi tersebut. Pemeriksaan kontak tumpu pahat pada permukaan dan pemeriksaan penolakan tetap memakai batasnya, dan komponen dengan tonjolan besar di luar sumbu masih ditolak dengan pesan yang menyebut namanya.

**Penolakan umum:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (kedalaman potong melampaui jangkauan nose; kecilkan kedalaman potong); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (nilai allowance itu berarti bahan yang harus dibuang; profil itu sendiri adalah tugas lintasan finishing); "nothing to turn - the height window holds no length of the bar" (tidak ada yang bisa dibubut; jendela ketinggian tidak memuat panjang batang sama sekali); "the roughing ladder holds no rung" (tangga roughing tidak memiliki anak tangga); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (tangga roughing akan memiliki terlalu banyak anak tangga radial; kedalaman potong jauh terlalu kecil).

## Profile Finish

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Tampak samping satu lintasan finishing di sepanjang profil bubutan.](../../../operation-paths.svg#ProfileFinish)

**Kegunaan:** satu kali lintasan nose sisipan menyusuri profil akhir. Pilih operasi ini setelah Profile Rough (atau setelah benda kerja yang bentuknya sudah mendekati).

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Lintasan | Toleransi | 0.05 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

Tidak ada kedalaman potong: polanya adalah satu lintasan.

**Penolakan umum:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (pembuatan profil adalah busur, bukan garis; titik tidak dapat menyusuri profil); "nothing to turn - the height window holds no length of the bar" (tidak ada yang bisa dibubut; jendela ketinggian tidak memuat panjang batang sama sekali); "the turned profile has nothing to ride" (profil bubutan tidak memiliki apa pun untuk disusuri).

## Groove Rough

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Tampak samping plunge pisau berurutan melintasi sebuah alur.](../../../operation-paths.svg#GrooveRough)

**Kegunaan:** membenamkan alur dengan pisau pembubutan alur, plunge demi plunge, dengan menyisakan lapisan tipis pada dinding dan dasar. Pilih operasi ini daripada Profile Rough jika profilnya undercut (alur yang tidak dapat dijangkau sisipan ber-nose); selesaikan dengan Groove Finish.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Heights | Kedalaman potong | 0.5 |
| Heights | Allowance | 0.25 |
| Lintasan | Toleransi | 0.05 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan plunge | 300 |

Lebar pisau adalah lebar kerf: alur dipotong menurut titik-titik pusat yang melintasi jendela.

**Penolakan umum:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (jendela lebih sempit daripada pisau: alur tidak muat di tempat yang diminta); "a blade of width ... cuts no band ..." (pisau dengan lebar itu tidak memotong jalur apa pun); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (nilai allowance itu berarti bahan benda kerja yang harus dibuang; dasar tetaplah dasar, dan allowance negatif tidak ada); "grooving needs a positive stepdown" (pembubutan alur memerlukan kedalaman potong positif); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (sapuan titik pusat akan memerlukan terlalu banyak lintasan; pisau jauh terlalu sempit untuk jendela).

## Groove Finish

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Tampak samping plunge pisau sampai ke dasar alur jadi.](../../../operation-paths.svg#GrooveFinish)

**Kegunaan:** satu plunge per titik pusat sampai ke dasar alur, tanpa menyisakan allowance. Pilih operasi ini setelah Groove Rough.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Lintasan | Toleransi | 0.05 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan plunge | 300 |

**Penolakan umum:** penolakan terkait jendela dan pisau pada Groove Rough, serta "nothing to groove - the height window holds no length of the bar" (tidak ada alur yang bisa dibuat; jendela ketinggian tidak memuat panjang batang sama sekali).

## Part

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Tampak samping satu lintasan parting radial menuju sumbu spindel.](../../../operation-paths.svg#Part)

**Kegunaan:** memotong komponen jadi dari batang dengan pisau pembubutan alur, pada bidang parting. Tangga lintasan turun melalui seluruh tinggi batang dan anak tangga terakhir menempatkan ujung pahat pada sumbu. Pilih operasi ini paling akhir.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bidang parting | 25 di atas bagian atas benda kerja / bagian bawah model |
| Heights | Kedalaman potong (infeed radial per anak tangga) | 0.5 |
| Lintasan | Toleransi | 0.05 |
| Lintasan | The part is | Cut-off piece |
| Lintasan | Back stock | 0 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan plunge | 300 |
| Bar feeder | Load bar before the cut / Bar advance | off / Feeder stop |
| Bar feeder | Unload part after the cut / Transfer to sub-spindle | nonaktif / nonaktif |
| Bar feeder | Probe budget | Off |

**The part is** memilih bagian mana yang menjadi komponen jadi. **Cut-off piece** mempertahankan bagian yang dipotong lepas dari ujung bebas. **Chuck piece** mempertahankan bagian yang berada di cekam dan memotong sisa pendek dari ujung bebas. Seluruh lebar kerf tetap berada di sisi buangan dari bidang pemisahan.

**Back stock** menggeser seluruh lebar kerf menjauhi bidang pemisahan. Komponen menyisakan bahan sebanyak ini pada muka ujungnya untuk lintasan facing berikutnya. Nilai nol menempatkan sisi samping bilah pada bidang tersebut.

Tab Bar feeder tidak membentuk lintasan pahat apa pun: tab ini menentukan sinyal apa yang diberikan program hasil post di sekitar pemotongan, yaitu sebelum dan sesudah benda dipotong. **Transfer to sub-spindle** ditolak di gerbang program pada mesin yang tidak menyatakan adanya spindel kedua. **Probe budget** menghasilkan pengukuran komponen jadi dalam program, dan menahan post jika bahan berdiri di atas model melebihi nilai tersebut.

**Penolakan umum:** "nothing to part - the parting plane stands off the end of the bar" (tidak ada yang dapat dipisahkan - bidang pemisahan berada di luar ujung batang); "nothing to part - the parting plane stands in the air past the bar's top" (tidak ada yang dapat dipisahkan - bidang pemisahan berada di udara melewati bagian atas batang); "parting needs a positive stepdown" (pemisahan memerlukan kedalaman potong yang positif).

## Penguliran

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Tampak lintasan penguliran heliks tersinkron pada batang yang berputar.](../../../operation-paths.svg#Threading)

**Untuk:** penguliran mata potong tunggal pada ulir yang dimodelkan (penampang V yang diputar) dengan insert ulir, dalam lintasan dengan kedalaman yang terus bertambah. Setiap lintasan bergerak menuju cekam.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Lintasan | Toleransi | 0.05 |
| Lintasan | Pitch | 2 |
| Lintasan | Kedalaman | 1.08 |
| Lintasan | Pemakanan masuk | 0.4 |
| Lintasan | Arah ulir | Ulir kanan |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

Sudut bentuk V berasal dari pahat (sudut bentuknya), bukan dari operasi. Ulir kanan di-post dengan M03; ulir kiri dengan M04, dengan insert dipasang untuk putaran terbalik. Penguliran menghasilkan putaran rpm konstan (G97) dalam program.

**Repeat each depth**, yang secara default nonaktif di Passes, mengulang setiap lintasan roughing pada kedalaman, sisi ulir (flank), dan fase heliks yang sama. Opsi ini tidak mengulang lintasan finishing atau lintasan ulang (spring pass) di dasar ulir. Keluaran G32/G33 memuat lintasan ulangan tersebut; siklus G76 Fanuc dan Tormach PathPilot menolak opsi ini karena siklusnya memotong setiap kedalaman roughing satu kali.

Dengan opsi post **G76** Fanuc, sisa bahan untuk finishing dan jumlah lintasan spring menggambarkan lintasan yang telah diverifikasi. Ulir metrik default kini menulis `R0.4`, bukan `R0`, untuk menghindari satu lintasan kedalaman penuh tambahan. G32 tetap menjadi keluaran default. G76 menolak pemakanan masuk berselang-seling, ulir satu lintasan, atau sudut flank yang digandakan di luar 0, 29, 30, 55, 60, atau 80 derajat. Opsi ini juga menolak jadwal dengan nilai word yang dibulatkan yang tidak dapat cocok dengan jumlah lintasan terverifikasi. Ini adalah pemeriksaan perangkat lunak; perilaku flank G76 Fanuc masih memerlukan uji jalan pada kontrol. Baca programnya dan pastikan siklus pada kontrol sebelum melakukan pemesinan.

Kernel ulir menolak pitch, kedalaman, atau pemakanan masuk yang bukan nilai berhingga dan positif (jadi nilai nol, negatif, atau tak berhingga ditolak), serta kecepatan pemakanan atau kecepatan pemakanan plunge yang bukan nilai berhingga, dengan menyebutkan nama nilainya. Kernel tidak menulis gerakan untuk nilai-nilai tersebut.

**Penolakan umum:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (tidak ada yang dapat diulir - tidak ada lembah di bawah permukaan batang di dalam jendela: penguliran memotong ulir yang DIMODELKAN); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (insert tidak sesuai dengan pitch - bentuk V lebih lebar daripada alur yang diminta untuk dipotong); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (ulir sedalam itu pada batang dengan radius puncak tersebut melewati sumbu); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (ulir yang kedalamannya berada dalam toleransinya sendiri tidak memiliki lembah yang dapat dibedakan dari puncaknya - perdalam ulir atau perketat toleransi); "the bar's axis stands ... degrees off the spindle ..." (sumbu batang menyimpang sekian derajat dari spindel); "the thread would run more than ... turns ..." (ulir akan lebih dari sekian putaran); "threading needs a positive pitch" (penguliran memerlukan pitch positif) (atau kedalaman, atau pemakanan masuk).

## Chamfer

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Tampak samping lintasan pembubutan melintasi chamfer yang dimodelkan.](../../../operation-paths.svg#Chamfering)

**Untuk:** menyusuri chamfer yang sudah ada pada model, pada sudut yang ditentukan, dengan insert pembubutan. Pilih operasi ini daripada Profile Finish agar satu kerucut yang dimodelkan dipotong tersendiri, di dalam jendela yang sempit.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Lintasan | Toleransi | 0.05 |
| Lintasan | Sudut dari silinder | 45° |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

**Penolakan umum:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (model bukan chamfer dengan sudut tersebut di jendela ini - permukaan luarnya menyimpang dari kerucut yang ditentukan pada posisi tersebut; modelkan muka itu atau persempit jendela ke muka tersebut); "a chamfer of ... degrees is a face - facing is its own kind" (chamfer dengan sudut tersebut adalah sebuah muka - facing adalah jenis operasi tersendiri); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (chamfer dengan sudut tersebut adalah silinder - jenis operasi ini hanya mengenal kerucut).

## Tirus

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Tampak samping lintasan pembubutan sepanjang tirus yang dimodelkan.](../../../operation-paths.svg#TaperTurning)

**Untuk:** menyusuri tirus yang dimodelkan di antara dua diameter yang ditentukan dengan insert pembubutan.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Lintasan | Toleransi | 0.05 |
| Lintasan | Diameter bawah / Diameter atas | 20 / 16 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

Diameter tersebut adalah janji yang harus dipenuhi model dalam batas toleransi.

**Penolakan umum:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (model bukan kerucut yang ditentukan - permukaan luarnya menyimpang dari garis tirus pada posisi tersebut; lakukan roughing batang sampai mendekati kerucut itu atau modelkan profil kerucut pada model); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (diameter tersebut bukan ukuran - ujung tirus berada pada sumbu atau ...); "a taper that stands on the axis at both ends is a line, not a part ..." (tirus yang kedua ujungnya berada pada sumbu adalah sebuah garis, bukan komponen).

## Multi-Lintasan

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Tampak samping lintasan roughing dan finishing sepanjang profil bubut.](../../../operation-paths.svg#MultiPassTurning)

**Untuk:** roughing dan finishing profil luar dalam satu operasi: tahapan bertingkat Profile Rough, lalu lintasan finishing yang membagi sisa bahan yang ditinggalkan di antara lintasan-lintasan itu. Pilih operasi ini daripada pasangan Profile Rough dan Profile Finish jika satu pahat mengerjakan keduanya.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Lintasan | Toleransi | 0.05 |
| Lintasan | Kedalaman potong | 0.5 |
| Lintasan | Allowance | 0.25 |
| Lintasan | Lintasan finishing | 3 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

**Penolakan umum:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (pembubutan multi-lintasan tanpa lintasan finishing meninggalkan sisa bahan yang belum terpotong - finishing yang menentukan profil); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (lintasan finishing sebanyak itu adalah urutan pemolesan, bukan program pembubutan - jenis operasi ini membatasi jumlah tahapannya); penolakan kedalaman potong dan allowance dari Profile Rough.

## Bentuk

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Tampak samping pahat bentuk yang bergerak plunge ke dalam alur lengkung.](../../../operation-paths.svg#FormTurning)

**Untuk:** membenamkan bentuk yang dimodelkan (alur putar dengan dasar lengkung) menggunakan pahat bentuk (form gauge) yang mahkota hasil penggerindaannya cocok dengan bentuk tersebut. Pilih operasi ini daripada Groove Rough jika dasarnya berupa busur yang dimiliki pahat bentuk itu.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Lintasan | Toleransi | 0.05 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

Tidak ada kedalaman yang perlu diatur: model yang menentukannya, dan mahkotanya berasal dari pahat.

**Penolakan umum:** "nothing to form - no surface stands ... down from the bar in this window ..." (tidak ada yang dapat dibentuk - tidak ada permukaan yang terletak sedalam itu dari permukaan batang di jendela ini); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (mahkota dengan radius tersebut sama sekali bukan busur - dasar yang rata adalah pekerjaan bilah lebar); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (bidang selebar itu digerinda melampaui jangkauan mahkotanya sendiri; gerinda lebih sempit atau buat mahkota lebih dangkal); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (jendela berisi permukaan bentuk lebih banyak daripada yang akan diprogram kernel ini dalam satu operasi; bagi jendela tersebut); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (mahkota yang cocok dengan lembah pada posisi tersebut berada pada sumbu atau melewatinya - itu adalah lubang, dan lubang adalah pekerjaan boring).

## Boring

<!-- catalog:examples:start -->
**Contoh kasus**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Tampak samping pahat bubut dalam yang menyusuri dinding lubang yang sudah ada.](../../../operation-paths.svg#BoringTurning)

**Untuk:** pembubutan dinding dalam lubang yang sudah dimiliki komponen, dengan pahat bubut dalam yang menyusuri dinding dengan ujungnya. Pilih operasi ini untuk diameter dalam yang ada pada model; jika model padat pada sumbu, operasi ini menolak, karena boring tidak mengebor.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Clearance Z / Z bagian atas komponen / Z bagian bawah komponen | 25 di atas bagian atas benda kerja / bagian atas model / bagian bawah model |
| Lintasan | Toleransi | 0.05 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan / Kecepatan pemakanan plunge | 1200 / 300 |

Ukuran yang dicapai lubang hasil boring berasal dari radius ujung pahat bubut dalam, yang diatur pada pahat.

**Penolakan umum:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (tidak ada yang dapat di-boring - tidak ada ruang kosong lubang yang terbuka di jendela: pada posisi tersebut sumbu berupa logam padat, dan mengebor bukan tugas operasi ini); "the window's bottom stands within the nose's reach of the hole's floor ..." (bagian bawah jendela berada dalam jangkauan ujung pahat terhadap dasar lubang); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (bagian atas jendela berada dalam jangkauan ujung pahat terhadap langit-langit; turunkan top Z hingga paling tinggi nilai tersebut); "nothing to bore - the window holds no wall off the axis" (tidak ada yang dapat di-boring - jendela tidak berisi dinding di luar sumbu).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
