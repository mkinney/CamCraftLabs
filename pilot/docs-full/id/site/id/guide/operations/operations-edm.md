+++
title = "Wire EDM dan sinker EDM"
description = "Operasi Wire Contour, Sinker Burn, dan Sinker Side Burn: mesin EDM dan kondisi yang diperlukan, pengaturan dan nilai default-nya, serta penolakan yang paling mungkin Anda temui."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini adalah referensi untuk jenis EDM pada ribbon [operasi](@/guide/operations/_index.md): **Wire Contour**, satu-satunya jenis dalam grup **Wire EDM**, serta **Sinker Burn** dan **Sinker Side Burn** (berlabel **Side Burn**), dua jenis dalam grup **Sinker EDM**. Untuk tabnya sendiri dan apa yang dipilih oleh sebuah klik, lihat halaman tersebut; untuk arti penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dinyatakan dalam mm (inci pada dokumen inci); kecepatan pemakanan dalam mm/min. Jenis kawat dibahas lebih dahulu; jenis sinker menyusul mulai dari [Sinker EDM](#sinker-edm).

Biru menunjukkan gerakan operasi; garis putus-putus jingga menunjukkan pendekatan dan penarikan; abu-abu menunjukkan benda kerja. Skema ini bukan jalur NC hasil pembuatan dan tidak memiliki skala.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Wire EDM: mesin, kawat, dan post

**Mesin wire EDM.** Wire Contour memerlukan setting benda kerja yang file mesinnya menyatakan jenis `wire_edm`. Pustaka menyertakan **Sodick ALC400G**; jarak gerak sumbu dan batas tirusnya sudah dinyatakan. Pustaka itu juga menyertakan contoh set awal: tiga kondisi, ketinggian pemandu, dan pemasangan kawat otomatis (lihat **Kondisi** di bawah). Contoh tersebut memungkinkan Wire Contour pertama dibuat dan di-post. Angka-angka itu bukan angka dari Sodick: ganti sebelum Anda memotong. Untuk mesin lain, sediakan file dengan datanya sendiri (kuncinya ada di [Jenis mesin](@/guide/check-and-post/machines.md)). Grup ribbon **Wire EDM** hanya tampil jika mesin seperti itu dipasang. Pada mesin lain, operasi ini ditolak ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), dan sebaliknya wire EDM tidak menerima jenis lain ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Tanpa pahat dari pustaka.** Kawat bukan pahat dari pustaka pahat: diameternya dan celah percikan berasal dari **kondisi** EDM mesin, satu-satunya sumber untuk keduanya. Operasi yang menyebut sebuah pahat ditolak ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Kondisi.** File mesin mencantumkan kondisinya di bawah `edm.conditions`, masing-masing dengan `id` dan, untuk pemotongan kawat, `gap` (per sisi) serta `wire_diameter`, yang diambil dari manual mesin Anda. CamCraft hanya membaca kedua angka tersebut; daya dan flushing tetap diatur oleh kontrol, yang memilihnya berdasarkan id kondisi.

File **Sodick ALC400G** menyertakan tiga contoh kondisi untuk kawat 0.25 mm: `C110` (pengkasaran, celah 0.04 mm), `C120` (skim, celah 0.02 mm), dan `C130` (finishing, celah 0.01 mm). Masing-masing memiliki catatan "EXAMPLE - not a Sodick figure" (contoh - bukan angka Sodick). File itu juga menyatakan contoh ketinggian pemandu (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) dan `edm.awt: true`, sehingga post Sodick menulis T91 / T90. Untuk mengganti contoh tersebut:

1. Salin `sodick-alc400g.mch` dan beri salinan itu nama model Anda sendiri.
2. Di `edm.conditions`, tulis satu baris untuk setiap kondisi pada tabel kontrol Anda: nomor C-nya sebagai `id`, celah percikan per sisinya sebagai `gap`, dan kawatnya sebagai `wire_diameter`.
3. Hapus baris contoh yang tidak ada dalam tabel Anda.
4. Atur `edm.lower_guide_z` dan `edm.upper_guide_z` sesuai ketinggian pemandu Anda. Atur `edm.awt` ke `false` jika mesin Anda tidak memiliki pemasang kawat otomatis.
5. Pasang salinan itu pada setting benda kerja. Operasi yang menyebut id contoh yang sudah dihapus ditolak dengan pesan yang menyebut id itu.

**Posting dan pemeriksaan.** Post bawaan **Generic ISO Wire EDM** dan **Sodick Wire EDM (Mark 21)** melayani mesin kawat. Post `.cps` buatan pengguna dapat mendeklarasikan `wireEdm = true`; manifesnya dan dukungan mesinnya diperiksa sebelum posting. Lihat [Posting](@/guide/check-and-post/posting.md). Kode dan kondisi EDM mesin harus berasal dari manual kontrol yang sebenarnya. Program memeriksa lebar kerf kawat, profil, titik pemasukan kawat, rencana pelepasan, dan limit mesin yang dinyatakan. Simulate tidak membuang bahan benda kerja untuk pekerjaan kawat: pemeriksaan kawatlah yang menilainya.

Post Sodick hanya mendukung pemotongan 2 sumbu vertikal. Post ini menolak tirus, profil 4 sumbu, gerakan angle-word yang tidak didukung, dan offset register H G41/G42 di sisi kontrol, dengan menyebut nama operasinya. CamCraft memverifikasi lintasan pusat kawat yang dibuatnya, bukan offset yang dipilih terpisah pada kontrol. Offset skim pada lintasan yang sama tidak didukung. Bila mesin kawat menyatakan **Tank** (terendam atau tidak terendam) dan **Flushing** (tinggi atau rendah) di editor mesin, post Sodick menulis T94 / T89 dan T84 / T85 setelah setiap pemasukan kawat, sebelum word kondisi; jika tidak dinyatakan, kode tersebut tidak diprogram dan diatur pada kontrol. Word untuk pengisian tangki, pengurasan, pompa flushing, dan penggerak kawat tidak pernah ditulis. Output Sodick masih belum diverifikasi pada kontrol yang sebenarnya.

<a id="wire-contour"></a>

## Wire Contour

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Tampak atas gerak kawat dari lubang awal mengelilingi profil die.](../../../operation-paths.svg#WireContour)

**Untuk:** memotong satu profil tembus benda kerja dengan kawat vertikal atau tirus. **die** mempertahankan bukaannya (kawat berjalan di dalam profil dan slug jatuh keluar); **punch** mempertahankan komponennya (kawat berjalan di luarnya). Pemotongan dimulai di lubang awal, bergerak lurus menuju lintasan, mengelilingi profil satu kali berlawanan arah jarum jam, lalu keluar kembali melalui jalan masuknya.

**Pilihan:** satu profil tertutup yang akan dipotong, pada tab Geometry. Tanpa pilihan, operasi memotong siluet tembus model, yang dalam hal ini harus berupa satu garis kontur tunggal. Cut-off terbuka menggunakan satu rangkaian terbuka yang mencapai tepi benda kerja di kedua ujungnya dan sisi **Left** atau **Right**. **Run-out clearance** menyatakan seberapa jauh titik pemasukan kawat dan run-out berada di luar benda kerja.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Sisi | Die - kawat berjalan di dalam profil; atau Punch - kawat berjalan di luar profil |
| Geometri | Lubang awal ditentukan | nonaktif |
| Geometri | Lubang awal X / Lubang awal Y | 0 / 0 saat pertama kali dicentang |
| Geometri | Sudut dalam tajam pada radius kawat | nonaktif secara default |
| Geometri | Sudut tirus | 0 derajat (vertikal) |
| Geometri | 4 sumbu (profil atas dan bawah) | nonaktif |
| Heights | Bagian atas benda kerja | bagian atas model |
| Heights | Bagian bawah benda kerja | bagian bawah model |
| Lintasan | Kondisi | (belum ada yang dipilih) |

Tidak ada tab Lead in / Lead out dan tidak ada tab Feeds (asutan): lead in berupa garis lurus dari lubang awal, dan generator pada kontrol menetapkan laju pemotongan berdasarkan kondisi.

**Lebar kerf.** Lintasan adalah pusat kawat: jaraknya dari profil sebesar radius kawat + celah percikan, pada sisi yang Anda nyatakan. Sisi tidak pernah ditebak dari geometri. Catatan pada lintasan yang dibuat memuat sisi, offset beserta dua komponennya, lebar kerf (dua kali offset), dan lubang awal.

**Kompensasi.** Wire Contour memiliki mode kompensasi: komputer, kontrol, atau keausan. Dengan kompensasi komputer, post menulis lintasan pusat kawat. Dengan kompensasi kontrol, post yang mendukungnya (post Sodick LN2W) menulis kontur komponen dan membiarkan kontrol menerapkan offset kawat dengan G41 / G42. Aturan kawat tetap menilai lintasan pusat kawat pada setiap mode. Post yang tidak dapat menulis offset kontrol akan menolaknya dengan menyebut namanya.

**Jangkauan pemandu.** Komponen yang titik nolnya berada di bagian bawah komponen dapat di-post bila pemandu bawah berada di Z0. Pemeriksaan jangkauan pemandu tidak menganggap galat pembulatan float sebagai celah, dan pesannya tidak pernah mencetak "-0.000".

**Lubang awal.** Ketik X dan Y-nya; lubang ini tidak dipilih di viewport. Untuk die, lubang ini berada pada slug, di dalam profil; untuk punch, berupa lubang atau tepi benda kerja di luar profil. Dalam kedua kasus, jaraknya dari profil harus lebih besar daripada offset lebar kerf.

**Ketinggian.** Satu lintasan potong menembus benda kerja. Profil dibaca pada bagian atas, dan lintasan diprogram pada bidang bawah; bagian bawah harus berada di bawah bagian atas.

**Kondisi.** Daftar Condition menawarkan kondisi yang dinyatakan oleh mesin yang terpasang. Kondisi yang tidak lagi dinyatakan oleh mesin tetap ditampilkan sebagai "... (not stated by the machine)" (tidak dinyatakan oleh mesin) sampai Anda memilih yang lain.

**Pass dan pelepasan.** **Add skim** menambahkan satu lintasan setelah pemotongan pengkasaran. Pilih kondisi, flag arah terbalik, dan urutan daftar untuk setiap skim. Gunakan tombol pindah dan hapus untuk mengubah urutan tersebut. Skim tidak dapat digabungkan dengan tirus, 4 sumbu, jembatan penahan, atau burnout. **Freed piece captured** menyatakan bahwa penangkap, magnet, atau penahan pada mesin menangkap potongan yang terlepas. Sebagai alternatif, **Hold with tabs** memerlukan jumlah, lebar, posisi pada profil, dan **Tab cut-off condition** yang dinyatakan secara eksplisit. **Burn out the pocket (no core)** membuang bagian dalam dengan cincin-cincin offset; **Wall clearance** harus minimal sebesar offset lebar kerf. Rencana pelepasan yang tidak lengkap ditolak.

**Closing overlap** (profil tertutup) meneruskan pemotongan melewati titik sambungannya sepanjang jarak yang dinyatakan sebelum lead out, sehingga tidak ada bekas yang tertinggal di titik awal. Skim memakai overlap yang sama. Overlap ini ditolak bila memakai jembatan penahan, pada rangkaian terbuka, dan bila panjangnya negatif. Untuk rangkaian terbuka, sisi **Centre** memotong celah di sepanjang garis rangkaian: lebar kerf membakar kedua sisi dan tidak ada sisi yang dipertahankan. Skim juga bekerja pada rangkaian terbuka. Setiap skim masuk kembali dari luar bahan di ujung awal rangkaian. Skim terbalik pada rangkaian terbuka ditolak dengan menyebut namanya.

**Tirus.** **Taper angle** positif memperlebar profil ke arah bawah dari bidang atas; nilai negatif mempersempitnya. Mesin harus menyatakan tirus maksimum. Pengaturan tirus yang bukan nol ditolak saat Apply jika `edm.max_taper_deg` tidak ada, sudutnya melebihi nilai tersebut, atau mesin U/V tidak memiliki bidang pemandu. Mesin U/V menggunakan geometri pemandunya. Sebaliknya, kontrol angle-word memerlukan arah sudut positif dan aturan sudut pojok yang eksplisit dalam `edm.taper_angle`, ditambah kode tirus. CamCraft memodelkan aturan pojok `mitre` dan `cone`. Lead in cone yang bertemu pojok ditolak; pindahkan lubang awal. Kontrol angle-word tidak dapat memotong profil atas dan bawah yang berbeda.

**Profil 4 sumbu.** Pilih satu profil atas pada bidang atas dan satu profil bawah pada bidang bawah. Pilih pemasangan titik menurut panjang busur atau **By sync points**, dan atur **Twist tolerance**. Pasangan sinkron dapat diketik atau dikumpulkan dengan **Pick sync points in the viewport**: klik satu verteks profil atas, lalu satu verteks profil bawah. **Apply** menyimpan pasangan tersebut. Susunan kipas dapat menahan satu titik ujung tetap diam sementara ujung lainnya menyusuri suatu rentang. Urutan pasangan yang bersilangan, garis pembentuk yang identik, dan satu putaran penuh yang ambigu pada satu titik ujung ditolak. Rangkaian terbuka yang terpisah tidak disambung menjadi satu profil; pilih satu muka atau satu rantai tepi tertutup.

Di tempat kedua profil saling memuntir, kawat yang lurus tidak dapat berimpit dengan permukaan di antara keduanya: kawat berjarak dari permukaan itu hingga sebesar toleransi puntiran. **Stand off** menentukan di mana. **Only where the surface twists** (default) memotong setiap bentangan lurus tepat pada ukurannya dan memberi jarak pada kawat hanya di bagian puntiran. **The same all round** memberi jarak pada setiap bentangan sejauh yang diperlukan oleh bentangan terburuk. Puntiran yang memerlukan lebih dari toleransi ditolak di tempatnya berada.

**Verify tolerance.** Pemeriksaan sebelum posting membaca faset model. Faset pada model loft dapat menonjol melewati permukaan sebenarnya hingga sebesar toleransi tali busur yang digunakan saat model difaset, sehingga pemotongan 4 sumbu yang benar dapat terbaca sebagai gouge (pemotongan berlebih ke dalam komponen) sebesar beberapa mikron. Nyatakan toleransi tersebut sebagai **Verify tolerance** pemotongan: pemeriksaan lalu membiarkan lebar kerf masuk ke dalam faset sebesar nilai itu dan tidak lebih, dan laporan menyebutkan bacaan terdalam yang diloloskannya. 0 (default) memeriksa faset apa adanya. Gouge selalu ditolak dengan disertai bacaan terdalam pada ketinggian mana pun, sehingga Anda dapat melihat apakah toleransi model menjelaskannya. Nilainya harus di bawah offset lebar kerf dan paling besar 0.25 mm.

Pemotongan dengan **Taper angle** dinilai berdasarkan jaminan tali busur dari pengimpor itu sendiri, 0.005 mm. Model yang diimpor dengan ketelitian yang dikurangi tidak pernah memperlebar toleransi tersebut: model yang kasar membuat pemeriksaan lebih ketat, bukan lebih longgar. Model yang akurasinya tidak diketahui CamCraft (proyek yang disimpan sebelum CamCraft mencatat ketelitian mesh) ditolak dengan pesan yang menyebut nama model tersebut; impor ulang model itu agar pemeriksaan memiliki akurasi yang diketahui.

**Sudut dalam.** Pada **Geometry**, **Sharp inside corners at the wire radius** nonaktif secara default: sudut, alur, atau leher yang tidak dapat dicapai oleh lebar kerf ditolak. Aktifkan hanya bila radius sudut dari kawat itu sendiri dapat diterima. Lintasan mempertahankan jarak radius kawat + celah percikan pada sudut dalam yang tajam, dan catatannya menyatakan sisa tak terpotong yang terburuk beserta lokasinya. Misalnya, kawat 0.25 mm dengan celah percikan 0.02 mm meninggalkan radius sudut 0.145 mm. Kelonggaran izin ini menerima sudut tajam 60 derajat atau lebih; izin ini tidak menerima sembarang alur sempit atau sudut lancip. Penolakan yang berbunyi "even with sharp inside corners stated" (bahkan dengan sudut dalam tajam dinyatakan) berarti material sisa melebihi radius kawat + celah tersebut. Perlebar sudut menjadi minimal 60 derajat, bulatkan sudut itu pada model, atau pilih kondisi dengan kawat yang lebih tipis.

Catatan juga menyebutkan takikan sempit: takikan dangkal atau alur yang lebih sempit daripada dua kali radius kawat + celah tetap tidak terpotong, dan catatan menyatakan hal itu beserta nilai batas lebar tersebut. Dengan lintasan skim, catatan menyebutkan sisa yang ditinggalkan lintasan terakhir, karena tidak ada lintasan yang lebih dekat ke profil daripada lintasan terakhir; catatan itu diakhiri dengan "(after the last pass, skim N)" (setelah lintasan terakhir, skim N) dan menggantikan catatan lintasan pengkasaran.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Pasang **AGIECUT Classic 2S (template)** dan konfigurasikan untuk mesin yang terpasang. Pada pengaturan **EDM** mesin, tambahkan kondisi pengkasaran `AGIE_QN2` untuk baja cetakan pengerjaan dingin (bahan 0001) dan kawat Berco Cut 0.25 mm. Atur celah pratinjau ke 0.005 mm. Gunakan benda kerja persegi panjang dalam rentang XY 350 × 250 mm, dengan titik nol kerja pertama yang tidak diputar di permukaan atas benda kerja. Celah pratinjau menentukan posisi kawat di CamCraft. Sistem kontrol menggunakan teknologinya sendiri untuk menerapkan offset pada kontur nominal.

Buat **Wire Contour** vertikal dan pilih **Agie Wire EDM (AgieVision)** di **Post**. Pilih **One program** dan direktori pekerjaan baru. Atur **Separation cut length (mm)** ke 1.0 untuk pemotongan tertutup dan 0 untuk pemotongan putus terbuka. Saat dibuka, pekerjaan berisi nol langkah erosi. Simpan berkas ISO, SBR, dan SBL-nya bersama-sama. Tinjau kualitas efektif dan tetapkan teknologi TECCUT yang sesuai di sistem kontrol. Periksa titik nol aktual, jarak gerak sumbu, dan offset di FORMALCHECK dan GRAFICHECK sebelum memotong. Pada pemotongan tertutup, periksa pemisahan dan penopang untuk setiap bagian yang terlepas.

### Ketebalan benda kerja dan offset QN2

Untuk punch yang dimodelkan, QN2 menerima ketebalan benda kerja terukur di bawah ini. Die, pemotongan putus lurus, grup dua punch, dan punch busur DXF masing-masing memerlukan benda kerja 20 mm. Dimensi dalam tabel dinyatakan dalam milimeter.

| Tebal benda kerja | Pengkasaran | Trim 1 | Trim 2 | Trim 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft menggunakan offset pengkasaran terukur untuk ketebalan yang dipilih guna memeriksa sudut. Margin muka lurus mencakup radius kawat dan dibulatkan ke atas menjadi 0.4 mm pada ketebalan-ketebalan ini. Sudut luar yang tajam dapat memerlukan ruang lebih. Post processor menolak ketebalan di luar tabel.

### Punch yang dimodelkan dengan sudut dalam

Gunakan satu solid tertutup dan vertikal dengan ujung rata pada bidang benda kerja. Pilih punch secara lengkap dan atur **Side** ke **Punch**. Konfirmasikan **Freed piece captured**. Tempatkan seluruh lubang 2 mm untuk memasukkan kawat pada bagian buangan di dalam benda kerja. Lintasan masuk (lead) yang tegak lurus memerlukan sedikitnya 3 mm dari lubang dan sedikitnya 3 mm muka lurus di setiap sisi titik masuk.

Takikan ke arah dalam dapat diterima jika offset pengkasaran mencapai setiap sudut nominal dalam batas 0.002 mm. CamCraft juga memeriksa bahwa setiap segmen dapat memuat sambungan sudutnya dan bahwa sapuan kawat tidak mengenai muka yang tidak bersebelahan. CamCraft menolak takikan yang terlalu sempit atau punch yang tidak memiliki lintasan masuk (lead) tanpa hambatan yang datang dari sebuah muka luar.

### Bukaan tembus cembung

Pada **Geometry**, pilih seluruh tepi atas dari satu bukaan tembus cembung pada pelat vertikal 20 mm dan atur **Side** ke **Die**. Konfirmasikan **Freed piece captured** bila setting benda kerja menahan slug (potongan buangan). CamCraft memeriksa tepi yang dipilih terhadap bukaan setinggi penuh dan menolak dasar yang tidak tembus, tepi yang tidak lengkap, atau tepi luar pelat.

Tempatkan seluruh lubang 2 mm untuk memasukkan kawat di dalam bukaan. Lintasan masuk (lead) harus mencapai dinding lurus dari dalam bukaan dan tidak mengenai dinding lainnya. CamCraft memeriksa pelat yang dipertahankan dan jangkauan sudut dengan offset pengkasaran 0.245 mm. Sudut tegak lurus tidak lolos pemeriksaan jangkauan. Pekerjaan menyatakan sisi die, sehingga sistem kontrol menerapkan offset ke arah dalam bukaan.

### Pemotongan putus terbuka lurus

Pada **Geometry**, pilih satu tepi lurus yang sejajar X atau Y dari solid setinggi penuh yang dipertahankan, yang mencapai muka-muka berseberangan pada benda kerja 20 mm. Pilih **Left** atau **Right** untuk menempatkan lebar kerf di sisi buangan dan hapus centang **Start hole stated**. Atur **Run-out clearance** paling besar 3.6 mm.

Di **Passes**, konfirmasikan **Both pieces clamped through all passes** dan **Stock centered in installed XY travel**. Post processor memperpanjang pemotongan sejauh 4 mm melewati setiap ujung ke ruang kosong di luar bahan dan menempatkan titik masuk dan titik keluar sebagai dua titik yang berbeda, masing-masing bergeser 3 mm ke arah sisi buangan. Post processor memeriksa sudut benda kerja dan jarak gerak sumbu dengan offset pengkasaran dan radius kawat. Setting benda kerja mencatat sisi yang dipilih dan dua titik ujung di ruang kosong, dengan pemisahan nol.

### Dua punch dalam satu pekerjaan

Gunakan dua operasi **Wire Contour** pada benda kerja 20 mm dan setting benda kerja yang sama. Pilih punch lengkap yang berbeda untuk setiap operasi. Gunakan kawat dan kondisi QN2 yang sama. Nyatakan lubang untuk memasukkan kawat dan konfirmasikan penangkapan bagian yang terlepas untuk setiap punch. Area pemotongan harus memiliki celah bebas sepanjang X atau Y. Setiap area mencakup punch, lubang dan lintasan masuknya (lead), sudut pengkasaran terjauh, dan radius kawat. CamCraft menolak seluruh pekerjaan jika area-area tersebut tidak dapat dipisahkan baik sepanjang sumbu X maupun sepanjang sumbu Y.

Gunakan nama pekerjaan berisi paling banyak tujuh huruf kapital atau angka, yang diawali dengan huruf. Pekerjaan memiliki dua objek ISO, satu SBR, dan satu SBL. Tetapkan teknologi dan periksa urutan pelepasan untuk setiap work di sistem kontrol.

### Punch lingkaran atau bentuk lintasan balap (racetrack) dari DXF

Impor DXF, tempatkan di permukaan atas benda kerja, dan pilih satu rantai tertutup di **Geometry** untuk **Punch** vertikal yang ditangkap. Gunakan benda kerja 20 mm dan QN2. Lingkaran memerlukan radius 6 sampai 15 mm dan lintasan masuk (lead) radial horizontal atau vertikal. Bentuk lintasan balap (racetrack) memerlukan dua busur berbentuk setengah lingkaran yang tangen dan sama besar serta dua sisi lurus yang sejajar X atau Y, dengan panjang setiap sisi lurus sedikitnya 6 mm. Tempatkan lubang sedikitnya 3 mm dari profil dan masuki bentuk lintasan balap melalui sisi lurus dengan sedikitnya 3 mm dinding lurus di setiap sisi titik masuk.

Post processor mensyaratkan pusat, radius, dan titik ujung berada pada kisi ISO lima desimal. Post processor memeriksa bahwa pemotongan pengkasaran tidak mengenai bagian lain dari gambar kerja dan tetap berada di dalam benda kerja. Pratinjau menggunakan poligon di sekeliling busur. Objek ISO AgieVision menulis busur `G03` nominal berlawanan arah jarum jam dengan pusat inkremental `I` dan `J`.

### Meminta CCB035 untuk satu punch

Untuk satu punch poligon tertutup pada baja 20 mm dengan kawat Berco Cut 0.25 mm, tambahkan kondisi pengkasaran `AGIE_BERCO_RA035` dengan celah pratinjau 0.005 mm yang sama dan pilih di **Passes**. Pekerjaan meminta **CCB035** dengan Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm, dan opsi kecepatan diaktifkan. Saat dibuka, pekerjaan berisi nol langkah erosi. Ketebalan lain, bukaan die, pemotongan putus terbuka, grup punch, dan punch busur DXF ditolak dengan kondisi ini.

Sebelum menetapkan teknologi, periksa bahwa TECCUT menampilkan `TYPE:VS` dan memilih `estbca25nsn060b035020` sebagai pilihan awal. Periksa kelima offset secara berurutan: 0.234, 0.189, 0.154, 0.139, dan 0.129 mm. CamCraft menggunakan offset pertama untuk pemeriksaan jarak bebas pengkasarannya. Berhentilah jika teknologi atau offset berbeda. Ra 0.35 µm adalah kehalusan permukaan yang diminta.

### Meminta Cobra Cut D 0.25 mm untuk satu punch 40 mm

Untuk satu punch poligon tertutup pada baja 40 mm dengan kawat potong Cobra Cut D 0.25 mm, tambahkan kondisi pengkasaran `AGIE_COBRA_RA030` (kualitas **CCD030**, Ra 0.30 µm, 4 lintasan) atau `AGIE_COBRA_RA070` (kualitas **CCD070**, Ra 0.70 µm, 3 lintasan) dengan celah pratinjau 0.005 mm yang sama. Piece dan work keduanya menetapkan kawat Cobra. Periksa offset secara berurutan: 0.250, 0.170, 0.145, dan 0.135 mm untuk CCD030; 0.245, 0.165, dan 0.140 mm untuk CCD070. Ketebalan lain, bukaan die, pemotongan putus terbuka, grup punch, dan punch busur DXF ditolak dengan kondisi-kondisi ini.

### Inspeksi nominal Classic Cut 2S

Gunakan **Setup → Post → Agie nominal inspection** untuk membuat setting benda kerja inspeksi dari satu bukaan DXF tertutup. Gunakan benda kerja referensi 10 mm dengan titik nol Z kerja di permukaan atasnya dan alat potong kawat 0.25 mm. Tentukan pusat lubang 3 mm untuk memasukkan kawat yang seluruhnya muat di dalam bukaan. Pilih operasi yang tersimpan dan gunakan **Export Agie inspection setup**.

Ekspor AgieVision membawa geometri nominal dan nol langkah kerja. Gunakan untuk memeriksa geometri di sistem kontrol. Lihat [prosedur ekspor inspeksi](@/guide/automate/mcp.md#agie-nominal-inspection) untuk perintah CLI dan MCP serta pesan pemeriksaan dari sistem kontrol.

## Penolakan Wire Contour (kontur kawat)

Saat **Apply** atau saat pembuatan, mengenai kondisi:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (Wire Contour, yaitu kontur kawat, memerlukan mesin wire EDM yang terpasang pada setting benda kerjanya - kondisi EDM mesin menyatakan diameter kawat dan celah antara elektroda dan benda kerja);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (Wire Contour, yaitu kontur kawat, tidak menyebutkan kondisi EDM - pilih salah satu kondisi mesin) - pilih satu pada tab Passes; "it states none - add edm.conditions to the machine file" (mesin tidak menyatakan satu pun - tambahkan edm.conditions ke file mesin) berarti file mesin tidak mencantumkan satu pun;
- "machine ... states no EDM condition \"...\" (it states ...)" (mesin tidak menyatakan kondisi EDM tersebut) - id tersebut tidak ada di file mesin;
- "machine ...: EDM condition \"...\" states no gap" (kondisi EDM tidak menyatakan celah) (atau "no wire_diameter") - tambahkan angka yang kurang ke kondisi tersebut.

Saat **Generate**, mengenai geometri dan lubang awal (masing-masing diawali dengan "wire contour:" (kontur kawat)):

- "no profile to cut" (tidak ada profil untuk dipotong);
- Profil terbuka dengan sisi Die atau Punch: gunakan Left atau Right untuk pemotongan terbuka yang didukung. Beberapa profil tertutup memerlukan operasi dan titik awal yang terpisah.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profil memotong dirinya sendiri - lintasan kawat tidak dapat memotong lebar kerf-nya sendiri);
- Profil tanpa luas, atau leher sempit, alur, atau sudut dalam yang lebih sempit daripada yang dimungkinkan lebar kerf: perbaiki profil atau gunakan kondisi kawat yang lebih tipis.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (tidak ada lubang awal yang dinyatakan - profil tertutup dipotong dari titik pemasukan kawat; kawat tidak dapat dimasukkan menembus bahan padat) - centang **Start hole stated** dan isikan X serta Y;
- Lubang awal pada lintasan atau di dalam jarak offset lebar kerf lintasan: pindahkan lubang lebih jauh dari profil. Pada die, kawat dimasukkan di bagian dalam slug; pada punch, kawat dimasukkan di luar komponen yang dipertahankan.
- "the workpiece's bottom (...) does not stand below its top (...)" (bagian bawah benda kerja tidak berada di bawah bagian atasnya).

Pesan yang menyebut suatu tempat dapat diklik untuk membingkai tempat tersebut di tampilan. Untuk pesan lainnya, lihat [Pemecahan masalah](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Sinker EDM

Sinker EDM (die-sink) membakar rongga dengan mengasutkan elektroda berbentuk ke bawah searah Z ke dalam benda kerja; muka elektroda disalin ke komponen, lebih besar sebesar celah percikan. CamCraft menyediakan dua jenis sinker: **Sinker Burn**, yaitu gerak tusuk hingga kedalaman tertentu (dengan orbit opsional di dasar), dan **Sinker Side Burn**, yaitu gerak tusuk yang sama diikuti satu gerakan ke samping yang mendorong satu dinding ke luar.

**Mesin sinker EDM.** Kedua jenis memerlukan setting benda kerja yang file mesinnya mendeklarasikan jenis `sinker_edm`, dan file tersebut harus menyatakan sumbu Z ("Z axis: required for a sinker EDM machine"). Tidak ada file mesin sinker yang disertakan. Grup ribbon **Sinker EDM** hanya muncul bila mesin seperti itu dipasang. Pada mesin lain, operasi ditolak ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), dan sinker EDM tidak menerima pekerjaan frais, pembubutan, plasma, atau kawat.

**Elektroda adalah pahat di pustaka.** Tidak seperti kawat, elektroda adalah pahat berjenis **Sinker electrode** di pustaka pahat. Mukanya dapat berupa balok persegi panjang bersudut tajam atau garis kontur tertutup yang diekstrusi sepanjang Z. Perintah MCP `electrode_from_faces` menurunkan elektroda dari muka-muka rongga, termasuk pocket bersudut bulat, bentuk L, dan persegi panjang yang diputar. Gunakan `list_features` untuk mengidentifikasi dasar yang rata mendatar dan setiap dinding vertikal datar. Berikan pilihan tersebut, `undersize` atau id `condition` mesin (tidak keduanya), `stub` pemegang pahat, dan kompensasi panjang `pickup`. Radius `orbit` opsional juga memperkecil garis kontur elektroda. Pemeriksaan pembakaran menerapkan celah percikan dari kondisi pada muka yang diturunkan. Di halaman pahat:

| Bidang isian pahat | Arti |
|---|---|
| Ukuran X elektroda | ukuran muka pembakar searah X |
| Ukuran Y elektroda | ukuran muka pembakar searah Y |
| Panjang flute | panjang elektroda di bawah pemegang pahat: kedalaman maksimum yang dapat dibakarnya tanpa membenamkan pemegang pahatnya |
| Panjang shank | kompensasi panjang pickup, dari muka atas elektroda ke atas hingga pickup yang menjadi titik ukur kontrol |

Untuk elektroda dari bodi, X dan Y adalah bentang garis konturnya. Proyek dan pustaka pahat menyimpan garis kontur itu; mengubah ukuran tanpa garis kontur yang sesuai akan ditolak. Pratinjau pahat tetap berbentuk persegi panjang, sehingga tidak menampilkan penampang bodi yang sebenarnya.

Elektroda tidak memutar spindel, sehingga rpm-nya 0 dan tidak memiliki radius sudut. Pahat ditolak bila dinyatakan sebaliknya:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (elektroda sinker tidak memutar spindel - rpm-nya harus nol);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (elektroda sinker menyatakan ukuran Y pada lebarnya; diameternya adalah ukuran X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (muka elektroda sinker bersudut tajam - radius sudut tidak dimodelkan).

Operasi sinker hanya memasang elektroda sinker, dan tidak ada jenis operasi lain yang memasangnya: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (tidak ada elektroda sinker di antara pahat - operasi Sinker Burn memotong dengan elektroda sinker; tambahkan ke pustaka pahat), atau "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (operasi Sinker Burn memotong dengan elektroda sinker).

**Kondisi.** File mesin mencantumkan kondisinya di bawah `edm.conditions`, seperti pada wire EDM. Kondisi sinker menyatakan `gap` (celah percikan per sisi, lebih besar dari 0 dan paling besar 0.5 mm) dan boleh menyatakan `undersize` (undersize elektroda per sisi yang dikehendakinya, paling besar 1 mm, tidak lebih kecil dari celah); kondisi ini tidak pernah menyatakan `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Pembakaran hanya membaca celah: ujung elektroda berhenti sejauh itu di atas dasar pembakaran.

**Orbit.** Sinker Burn dapat melakukan orbit di dasar. File mesin menyatakan pola mana yang ditawarkan kontrolnya, di bawah `edm.orbits` (masing-masing berupa `kind` - `circular`, `vector`, atau `planetary` - beserta `word` milik kontrol untuknya), dan radius orbit terbesar yang diizinkannya, `edm.max_orbit_radius`. Keduanya tidak diasumsikan: mesin yang tidak mencantumkan orbit tidak menerima orbit, dan mesin yang tidak menyatakan batas maksimum juga tidak menerima orbit.

**Posting.** Post "Sinker EDM (ISO)" melayani sinker EDM, dan hanya post ini yang melayaninya: post lain mana pun berhenti dengan "... does not serve ..., a sinker EDM machine". Post ini menulis sendiri kata-kata gerakan dan mengambil setiap kode EDM dari `edm.codes` pada file mesin - kata satuan (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, secara opsional `{f}`), dan `end`. Kode yang tidak dinyatakan oleh mesin menghentikan post, dengan menyebut nama kode tersebut. Post ini menulis Sinker Burn lurus dan asutan lateral yang sejajar sumbu untuk Sinker Side Burn. Asutan lateral harus mempertahankan Z yang konstan dan laju asutan positif. Mesin harus menyediakan `edm.codes.side` dengan `{x}`, `{y}`, `{z}`, dan `{f}`. Gerakan lateral di bawah resolusi program ditolak. Kondisi yang tidak tercantum dalam `edm.conditions` milik mesin, serta orbit, ditolak dengan menyebut namanya. Belum diuji pada kontrol EDM yang nyata.

**Verifikasi.** Penilaian program memotong benda kerja dengan muka elektroda, yang diperbesar sebesar celah percikan, pada setiap gerakan. Elektroda dari bodi memakai garis kontur sebenarnya; elektroda persegi panjang memakai kotaknya. Tampilan benda kerja belum menggambar elektroda sinker dan menyatakannya: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn".

## Sinker Burn

<!-- catalog:examples:start -->
**Contoh kasus**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Tampak samping elektroda yang menusuk masuk ke rongga lalu ditarik kembali.](../../../operation-paths.svg#SinkerBurn)

**Untuk:** membakar rongga berbentuk seperti muka elektroda, lurus ke bawah searah Z. Elektroda bergerak cepat (rapid) ke bidang pendekatan di atas titik pembakaran, turun dengan asutan hingga kedalaman pembakaran (ujungnya berjarak satu celah percikan di atas dasar pembakaran), secara opsional melakukan orbit di sana untuk melebarkan rongga ke samping, lalu naik kembali dengan gerak cepat. Pilih operasi ini untuk rongga tidak tembus, rib, atau detail yang tidak dapat dijangkau pahat frais; satu operasi adalah satu gerak tusuk di satu titik.

**Pilihan:** titik pembakaran diketik sebagai X dan Y; titik ini adalah pusat muka elektroda. Orbit juga memiliki baris opsional **Orbit start stated** dan **Orbit exit stated** dengan koordinat X dan Y yang diketik. Sinker Side Burn memiliki baris **Side move start stated** dan **Side move exit stated**. Semua ini adalah titik yang diketik, bukan pilihan di viewport. Gerak tusuk lurus tanpa orbit tidak menerima titik awal atau titik keluar.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Bakar di X / Bakar di Y | 0 / 0 |
| Geometri | Kondisi EDM | (kosong) - ketik id kondisi milik mesin |
| Heights | Bidang pendekatan | bidang ketinggian aman pada draf |
| Heights | Puncak benda kerja | bagian atas model |
| Heights | Acuan dasar rongga | bagian bawah model |
| Lintasan | Kedalaman dari | Puncak benda kerja (kedalaman ke bawah); atau Dasar rongga (jarak sisa ke atas); atau Ujung elektroda (ke bawah dari bidang pendekatan) |
| Lintasan | Kedalaman | 5 mm |
| Lintasan | Orbit | None (gerak tusuk biasa); atau Circular, Vector, Planetary |
| Lintasan | Radius orbit | 0.1 mm saat pola pertama kali dipilih |
| Lintasan | Vektor (hanya Vector) | 4, dari 1 hingga 72 |
| Lintasan | Putaran (hanya Planetary) | 1, dari 1 hingga 20 |
| Feeds (kecepatan pemakanan) | Asutan servo | 50 mm/min |

Tidak ada tab Lead in / Lead out: elektroda masuk lurus ke bawah.

**Kedalaman.** Kedalaman dibaca dari acuan yang Anda pilih: ke bawah dari puncak benda kerja, ke atas dari acuan dasar rongga (jarak yang disisakan di atasnya; 0 membakar tepat sampai acuan itu), atau ke bawah dari bidang pendekatan. Apa pun yang Anda pilih, dasar pembakaran tidak boleh melewati acuan dasar rongga atau titik terendah model, dan harus berada di bawah puncak benda kerja.

**Orbit.** Orbit circular berjalan satu kali mengelilingi lingkaran beradius orbit di dasar pembakaran; orbit vector bergerak keluar dan kembali sepanjang sejumlah arah yang ditentukan dan berjarak sama; orbit planetary bergerak spiral ke luar selama jumlah putaran yang ditentukan, lalu menjalani lingkaran. Masing-masing kembali ke pusat sebelum penarikan. Pola harus salah satu yang dicantumkan mesin, dan radiusnya harus dalam batas maksimum mesin.

Catatan pada lintasan yang dihasilkan memberikan kedalaman dan acuannya, Z dasar pembakaran dan Z ujung elektroda, celah percikan dan acuan dasar rongga, serta pola orbit, radius, dan jumlah gerakannya.

**Penentuan ukuran rough dan finish.** **Electrode pass** memilih Single electrode, Rough (diperkecil), atau Finish (sesuai ukuran). Rough dan Finish juga menyatakan **Finished cavity X/Y**. Undersize dari kondisi menentukan ukuran elektroda. Pemeriksaan ukuran memperhitungkan dua kali jumlah celah percikan dan radius orbit XY. Pengerjaan rough harus tetap berada di dalam rongga jadi; pengerjaan finish harus mencapai ukurannya. Jarak ujung elektroda di atas dasar adalah undersize dikurangi radius orbit. Orbit vector untuk finish memerlukan jumlah arah yang habis dibagi empat agar mencapai keempat dinding. Orbit yang membakar berlebihan atau membuat hasil finish kurang dari ukuran akan ditolak.

**Lapisan dan keausan.** **Layer step** dapat membagi plunge menjadi beberapa lapisan. **Measured wear** dan **Measured over** menyatakan panjang yang hilang terhadap kedalaman yang dibakar. Kedua nilai wajib diisi bersama. Keausan terukur diutamakan di atas laju keausan dari kondisi; tanpa keduanya, pembakaran tidak dikompensasi. Catatan lintasan menyatakan laju, langkah lapisan, posisi ujung terdalam yang diperintahkan, dan sisa panjang elektroda. Kompensasi tetap mematuhi pemeriksaan dasar rongga dan panjang elektroda.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Contoh kasus**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Tampak samping elektroda yang turun lurus, bergerak ke arah satu dinding, lalu kembali.](../../../operation-paths.svg#SinkerSideBurn)

**Untuk:** menggeser satu dinding rongga yang sudah dibakar ke arah luar sejauh jarak kecil, setelah plunge. Elektroda melakukan plunge seperti pada Sinker Burn, lalu melakukan asutan ke samping di sepanjang satu sumbu sejauh nilai yang Anda nyatakan, kembali ke pusat, dan naik dengan gerakan cepat. Pilih operasi ini untuk finishing satu sisi rongga atau mengerjakannya sampai ukuran jadi dengan elektroda yang dibuat undersize; untuk pembesaran yang merata di semua sisi, gunakan orbit pada Sinker Burn.

Tab Geometry, Heights, dan Feeds, serta **Depth from** dan **Depth** pada Passes, sama dengan milik Sinker Burn, dengan nilai default yang sama. Sebagai pengganti orbit, Passes berisi:

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Lintasan | Dinding yang dibakar | Dinding +X; atau dinding -X, dinding +Y, dinding -Y |
| Lintasan | Dinding bergeser sejauh | 0.1 mm |
| Lintasan | Undersize elektroda | 0.2 mm (per sisi) |

**Batas gerak yang diizinkan.** Elektroda lebih kecil daripada rongga jadi sebesar undersize-nya di setiap sisi; celah percikan sudah memakai sebagian dari nilai itu. Jadi dinding boleh bergeser paling jauh sebesar undersize dikurangi celah dari kondisi. Gerakan yang lebih besar akan membakar masuk ke komponen dan ditolak dengan pesan yang menyebutkan gerakan itu; gerakan tersebut tidak pernah dipendekkan secara otomatis untuk Anda. Angka awal yang disediakan adalah rancangan untuk diedit, bukan nilai untuk mesin Anda.

Catatan pada lintasan yang dihasilkan memuat gerakan dan dindingnya, Z pembakaran dan Z ujung elektroda, undersize, celah percikan, serta sisa batas gerak yang diizinkan.

Side Burn juga menyediakan **Layer step**, **Measured wear**, dan **Measured over**. Hanya keausan aksial terukur yang berlaku; laju keausan dari kondisi saja tidak mengompensasi side burn. Gerak lateral dan gerak kembali berjalan pada posisi ujung terkompensasi yang terakhir. Keausan samping tidak memperpanjang gerak lateral.

## Penolakan Sinker

Pada **Apply** atau saat pembuatan, untuk angka-angka side burn (masing-masing diawali "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (jumlah lateral itu tidak menggeser dinding mana pun - nyatakan jumlah yang positif dan berhingga);
- "an electrode undersize of ... per side is not a finite, non-negative number";
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (gerak lateral itu membakar masuk ke komponen - melebihi undersize elektroda per sisi);
- setelah sebuah kondisi disebutkan, berlaku juga penolakan kondisi dan batas gerak yang tercantum pada bagian Generate di bawah.

Pada **Generate**, tentang mesin dan kondisi (pesan untuk side burn menyebut "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (Sinker Burn dikerjakan pada sinker EDM; mesin pada setting benda kerja ini berjenis lain);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" - ketikkan salah satunya pada tab Geometry;
- "machine ... states no EDM section, so no condition \"...\"" - tambahkan bagian `edm` berisi `conditions` ke file mesin;
- "machine ... states no EDM condition \"...\"" - id tersebut tidak ada di file mesin;
- "machine ...: EDM condition \"...\" states no gap" - tambahkan celah ke kondisi tersebut.

Tentang orbit (hanya Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (mesin tidak mencantumkan orbit itu - bakar tanpa orbit, atau pilih pola yang disediakan mesin);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it";
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ...";
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius".

Tentang kedalaman dan elektroda (masing-masing diawali "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth";
- "the servo feed ... must be positive" (kecepatan pemakanan servo harus positif);
- "the cavity floor datum (...) stands above the work top (...)";
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." - bakar lebih dangkal, atau turunkan datum jika rongga memang lebih dalam;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ...";
- "the burn floor Z ... does not enter the work (its top is Z ...)";
- "the approach plane Z ... must stand above the work top Z ..." - naikkan bidang pendekatan pada tab Heights;
- Celah percikan sebesar kedalaman pembakaran: bakar lebih dalam atau pilih celah yang lebih kecil agar elektroda masuk ke benda kerja.
- Pembakaran yang lebih dalam daripada panjang elektroda: gunakan elektroda yang lebih panjang atau bakar lebih dangkal agar tool holder tetap berada di atas benda kerja.

Tentang batas gerak yang diizinkan pada side burn (masing-masing diawali "sinker side burn:"):

- Celah yang lebih besar daripada undersize elektroda: pilih kondisi yang celahnya sesuai dengan undersize tersebut.
- Gerakan yang lebih besar daripada undersize dikurangi celah: geser dinding lebih sedikit atau gunakan elektroda dengan undersize lebih besar.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (Sinker Side Burn bergerak di sepanjang satu sumbu - tidak menerima orbit; lakukan orbit dengan Sinker Burn).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
