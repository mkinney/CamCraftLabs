+++
title = "Pemotongan plasma"
description = "Operasi Plasma Profile: lebar kerf, arah potong, lead in/lead out, lubang kecil, meja plasma dan post processor yang diperlukannya, serta penolakan yang paling mungkin Anda temui."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini adalah referensi untuk **Plasma Profile** dan **Center Punch** dalam grup **Plasma** pada ribbon [operasi](@/guide/operations/_index.md). Untuk tab-tab itu sendiri dan apa yang dipilih oleh sebuah klik, lihat halaman tersebut; untuk arti penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dinyatakan dalam mm (inci pada dokumen inci), kecepatan pemakanan dalam mm/min (in/min).

Biru menunjukkan gerakan operasi; garis putus-putus jingga menunjukkan pendekatan dan penarikan; abu-abu menunjukkan benda kerja. Skema ini bukan jalur NC hasil pembuatan dan tidak memiliki skala.

## Mesin, alat potong, dan post

**Meja plasma.** Plasma Profile memerlukan setting benda kerja yang mesinnya berupa meja plasma, seperti **Tormach 1300PL** bawaan; mesin frais, mesin bubut, atau mesin mill-turn (live tooling) ditolak ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first", artinya: operasi ini adalah pekerjaan potong plasma, jadi pasang meja plasma terlebih dahulu). Sebaliknya, meja plasma tidak menerima jenis operasi lain ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)", artinya: meja plasma hanya memotong operasi plasma).

**Obor.** Alat potongnya adalah obor plasma, dan diameternya adalah lebar kerf. Alat lain ditolak ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width", artinya: profil plasma memakai obor plasma yang diameternya adalah lebar kerf); obor tidak menyatakan rpm ("a plasma torch turns no spindle - its rpm must be 0 ...", artinya: obor plasma tidak memutar spindel, sehingga rpm-nya harus nol).

**Post processor plasma.** Post **Tormach PathPilot Plasma** melayani meja plasma, dan hanya meja plasma. Pemeriksaan mesin menilai gerak X/Y dan kecepatan pemakanan terhadap meja, serta menolak kata perintah spindel, gerakan yang dimiringkan atau diputar, atau jumlah alat potong yang melebihi kapasitas meja. Z adalah pengangkat obor: sistem kontrol mengatur tinggi pelubangan dan tinggi potong, sehingga kedalaman potong dan gerak Z tidak diperiksa, dan simulasi benda kerja 3D tidak dijalankan untuk obor. Sebagai gantinya, potongan tembus diperiksa oleh aturan plasma pada gerbang post (di bawah).

## Plasma Profile

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Tampak atas gerak obor dari titik pelubangan sepanjang lead dan profil luar pelat.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile memakai sebuah titik awal dan sebuah titik keluar. Pelubangan berada pada lead in yang tiba di titik awal. Lead out dan pemadaman obor berada di titik keluar. Pilihan yang tidak dapat memenuhi aturan plasma ditolak dengan menyebut namanya.

<a id="stored-torch-recipes"></a>

### Resep obor tersimpan

Obor plasma dapat menyimpan resep data potong menurut bahan dan ketebalan pelat yang tepat. Setiap resep menyatakan kecepatan pemakanan potong dan lebar kerf-nya. Resep juga dapat memuat tinggi potong, tinggi pelubangan dan tinggi transfer, tunda pelubangan, persentase puddle-jump dan waktu tunda, ampere, tegangan busur, kapasitas pelubangan, serta penanda mulai dari tepi. Nilai opsional yang kosong berarti memakai tabel milik kontroler itu sendiri; tidak ada nilai tabel potong yang disediakan atau disimpulkan.

Resep dimasukkan melalui proyek, pustaka pahat, atau definisi alat potong MCP. Editor alat potong mempertahankan resep tersebut tetapi belum memiliki editor resep. **Resep tersimpan belum menetapkan parameter operasi, lintasan pahat, atau keluaran post.** Tetap tetapkan operasi atau tabel kontroler secara eksplisit.

Resep yang salah ditolak dengan menyebut nama alat potongnya. Ketebalan, lebar kerf, dan kecepatan pemakanan harus positif. Entri ganda untuk bahan dan ketebalan yang sama ditolak. Pelat yang lebih tebal daripada kapasitas pelubangan yang dinyatakan harus dimulai dari tepi. Bahan saja tidak pernah memilih resep ketebalan, dan ketebalan terdekat tidak digunakan.

### Pengaturan operasi

**Untuk:** memotong komponen dari pelat datar: satu potongan tembus per kontur, dengan offset lebar kerf ke sisi buangan, lead busur, lubang dipotong sebelum garis kontur yang melepaskan komponen, serta potongan yang lebih lambat dengan pelubangan di pusat untuk lubang kecil.

**Pilihan:** kontur tertutup dan lintasan terbuka yang akan dipotong, pada tab Geometry. Tanpa pilihan, siluet tembus model yang dipotong. Kontur tertutup dipotong dengan lebar kerf di sisi buangan; lintasan terbuka dipotong pada garis tengahnya, tanpa sisi lebar kerf dan tanpa lead.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Lebar kerf | Obor: diameter obor |
| Geometri | Kompensasi | In computer (lintasan digeser); atau In control (G41/G42) |
| Geometri | Arah | Luar CW, lubang CCW; atau Reversed: luar CCW, lubang CW |
| Heights | Ketinggian aman (obor mati) | 25 di atas permukaan atas benda kerja |
| Heights | Bagian atas pelat / Bagian bawah pelat | bagian atas model / bagian bawah model |
| Heights | Tinggi pelubangan / Tinggi potong | Kontroler (kosong) |
| Lintasan | Batas lubang kecil | 32 |
| Lintasan | Kecepatan pemakanan lubang kecil | 65 % |
| Lintasan | Pembakaran lanjut (Overburn) | 0 |
| Lintasan | Tahan dengan tab | nonaktif |
| Lead in / Lead out | Panjang lead in / Panjang lead out | 5 / 3 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan potong / Tunda pelubangan | AutoFS (kosong: tabel bahan milik kontroler) |

**Lebar kerf.** Lintasan adalah pusat obor: setiap gerakan dengan obor menyala berjarak setengah lebar kerf dari komponen di sisi buangan. **In control** menuliskan garis kontur komponen dengan G41/G42 pada keluaran post dan membiarkan sistem kontrol melakukan offset; mode ini memerlukan lead lurus yang panjangnya minimal sebesar radius lebar kerf.

**Arah.** Secara bawaan, kontur luar dijalankan searah jarum jam dan lubang berlawanan arah jarum jam, sehingga tepi tegak lurus hasil busur jatuh pada komponen dan tepi miringnya pada bagian buangan. **Reversed** menukar keduanya, dan lintasan menyatakannya.

**Lead.** Busur di sisi buangan. Lead yang tidak mendapat ruang di samping komponen akan diperpendek, dan lintasan menyebutkannya ("lead-in shortened to ... mm - the stated ... mm found no room beside the part", artinya: lead in diperpendek karena panjang yang dinyatakan tidak mendapat ruang di samping komponen). Ruang diperiksa sepanjang seluruh lead, tali busur demi tali busur, sehingga komponen tetangga yang tipis di antara dua titik lead tidak pernah dilintasi: lead diperpendek, atau ditolak dengan menyebut namanya jika tidak ada panjang yang muat. Pemeriksaan yang sama berlaku untuk lead waterjet dan laser, lead in lubang kecil, dan garis pelubangan.

**Lubang kecil.** Lubang yang diameternya di bawah **Small hole below**, atau di bawah 1.5x ketebalan pelat, memakai lead in dari dekat pusatnya, tidak memakai lead out (sebagai gantinya, **Overburn** berjalan melewati titik awal), dan dipotong pada **Small hole feed** dari kecepatan pemakanan potong.

**Jembatan penahan (tab).** **Hold with tabs** menyisakan celah tak terpotong selebar **Tab width** yang menahan komponen pada pelat, sehingga komponen tidak dapat terungkit ke arah obor. **Automatic tabs** menempatkan sejumlah tab, atau satu tab setiap jarak tertentu, secara merata di sekeliling setiap kontur luar, jauh dari sudut tajam. Jika memakai jarak antar-tab, tidak ada potongan di antara dua tab yang lebih panjang daripada jarak tersebut: jika sebuah tab harus digeser menjauhi sudut, CamCraft menambahkan satu tab lagi. Posisi tab berlaku pada kontur yang terdekat dengan X, Y-nya. Override kontur memberi kontur yang terdekat dengan titiknya tab otomatis tersendiri, atau tanpa tab. Kontur yang diberi tab dipotong per ruas: obor padam pada setiap tab dan dinyalakan lagi sesudahnya, dengan lead lurus. Tab pada lubang kecil, atau pada kontur yang memiliki titik awal atau titik keluar, ditolak dengan menyebut namanya. Setiap ruas memakai panjang lead dari konturnya, termasuk override lead; gaya lead yang akan melintasi tab diletakkan tegak lurus terhadap potongan. Jika mulai dari tepi, setiap ruas dimulai sendiri dari luar tepi pelat, dan ruas yang tidak dapat dicapai oleh lintasan lurus mana pun dari tepi pelat ditolak dengan menyebut namanya.

**Menonaktifkan satu jembatan penahan otomatis.** Baris jembatan penahan pada tab Passes menampilkan **Suppress an automatic tab** selama ada kontur yang memiliki jembatan penahan otomatis. Berikan sebuah titik: jembatan penahan otomatis yang tengah celahnya paling dekat dengan titik itu, dalam jarak sebesar lebar jembatan penahan ditambah radius lebar kerf, tidak dibuat, dan jembatan penahan lainnya tetap di tempatnya. **Remove suppressed tab** menghapus titik itu lagi. Titik yang tidak menunjuk jembatan penahan otomatis mana pun, dua titik yang menunjuk jembatan penahan yang sama, titik yang nilainya tidak berhingga, dan penonaktifan pada operasi tanpa jembatan penahan otomatis ditolak dengan pesan yang menyebut namanya. MCP `edit_operation` menetapkan daftar ini dengan `{"tabs": {"suppress": [[x, y]]}}` dan mengosongkannya dengan daftar kosong.

**Memindahkan jembatan penahan otomatis.** **Automatic tabs start offset** (tab Passes, ditampilkan selama ada kontur yang memiliki jembatan penahan otomatis) menggeser jembatan penahan otomatis pertama pada setiap kontur sejauh ini di sepanjang jalur potongnya, berlawanan arah jarum jam, dari tengah tepi terpanjang kontur. Jembatan penahan lainnya mengikuti dengan pitch yang sama, dan jumlahnya tidak berubah. Offset ini berlanjut melingkari kontur, dan setiap jembatan penahan tetap digeser menjauhi sudut tajam atau jembatan penahan manual seperti sebelumnya. 0 (bawaan) menempatkan jembatan penahan di tempat yang sama seperti semula. Nilai yang bukan angka, nilai negatif, nilai di atas 100000 mm, dan offset tanpa jembatan penahan otomatis ditolak dengan pesan yang menyebut namanya. MCP `edit_operation` menetapkannya dengan `{"tabs": {"start_offset": 10}}`.

**Loop sudut dan overcut.** Setiap sudut luar yang membelokkan potongan sebesar sudut yang ditentukan atau lebih dapat diberi loop di bagian sisa, berbentuk segitiga atau busur: pemotongan berjalan lurus melewati sudut, berbelok di bagian sisa, lalu kembali ke tepi berikutnya, sehingga obor tidak melambat dan mengalami waktu tunda pada komponen di sudut tersebut. **Overcut** meneruskan pemotongan setiap kontur tertutup melewati titik awalnya; lead out berangkat dari ujung overcut. Keduanya diatur melalui MCP (`corner_loops` dengan `min_angle`, `size` dan `shape`, serta `overcut` dalam mm); tab Passes tidak menampilkannya. Setiap loop diuji terhadap komponen dan komponen di sekitarnya yang diperbesar sebesar radius lebar kerf. Loop yang tidak mendapat ruang diperpendek (empat kali percobaan seluruhnya, ukuran yang ditentukan lebih dahulu), dan catatan lintasan menyatakannya; jika tidak ada percobaan yang muat, operasi ditolak dengan pesan yang menyebut namanya. Catatan lintasan memberikan jangkauan terbesar dari loop yang dibuat: periksa nilai itu terhadap tepi pelat dan klem. Keduanya ditolak pada kompensasi **In control**. Kontur dengan jembatan penahan tidak diberi loop maupun overcut, dan lubang kecil tidak diberi loop (lubang kecil tetap memakai **Overburn**). Titik keluar plasma harus berada pada atau setelah overcut.

**Aturan lintasan dan titik aksi.** Baris pada tab Passes dan tab Lead in / Lead out menampilkan dan mengedit aturan yang mengubah kecepatan pemakanan di sepanjang pemotongan. Setiap aturan berupa baris sakelar; baris-barisnya hanya ditampilkan selama aturan itu aktif, dan faktor kecepatan pemakanan ditampilkan sebagai persentase dari kecepatan pemakanan potong.

- **Lock THC on small holes** menahan kontrol tinggi obor pada lubang kecil.
- **Corner rule:** sudut di bawah **Corner under angle** dipotong dengan **Corner feed**, mulai dari **Corner before** sebelum sudut sampai **Corner after** setelahnya, dengan **Corner THC lock** opsional. **Corner dwell** (nonaktif secara bawaan) menghentikan obor yang menyala di setiap sudut tersebut selama **Corner dwell time**, 0.001 sampai 60 s. Post plasma Tormach PathPilot menulis `G4 P<seconds>` di sana; post yang tidak dapat menulis waktu tunda menolaknya dengan pesan yang menyebut namanya. Waktu tunda sudut tidak dapat digabungkan dengan loop sudut.
- **Cut end rule:** bagian terakhir sepanjang **Cut end distance** dari suatu pemotongan berjalan dengan **Cut end feed**, dengan penguncian opsional.
- **Lead-in rule** (tab Lead in / Lead out): lead in berjalan dengan **Lead-in feed**, dengan penguncian opsional.
- **Action points:** **Add action point** memberikan sebuah titik (X, Y), sebuah panjang, faktor kecepatan pemakanan, penguncian THC, dan nama sinyal opsional (A-Z, 0-9, `_`). Titik itu bekerja pada bagian pemotongan yang paling dekat dengan posisinya, sepanjang panjang tersebut. Paling banyak 256 titik disimpan; **Remove action point** menghapus satu titik.

Aturan-aturan ini memerlukan offset lebar kerf dari komputer, bukan G41/G42. Apply menerapkannya sebagai satu pengeditan yang dapat dibatalkan.

**Ketinggian dan kecepatan pemakanan.** Satu pemotongan tembus pada bagian atas pelat; tidak ada langkah kedalaman. Ketinggian, kecepatan pemakanan, dan waktu tunda pelubangan yang dikosongkan diserahkan kepada kontroler (AutoFS); nilai yang diisikan harus positif ("a stated feed must be positive - leave it blank for the controller's") (kecepatan pemakanan yang diisikan harus positif - kosongkan agar memakai nilai dari kontroler).

**Hukum plasma.** Saat pembuatan lintasan, setiap gerakan dengan obor menyala yang lebar kerf-nya akan mengenai komponen ditolak, begitu pula setiap tepi yang tidak pernah dapat dicapai oleh lebar kerf. Pada gerbang post, urutan potong dan persilangan potong menyebabkan penolakan; persilangan lebar kerf dan komponen yang terangkat miring (tip-up) memberi peringatan, yang disebutkan pada barisnya:

- (Gerakan pada kontur akan membawa lebar kerf masuk ke dalam komponen:) "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (ditolak);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (kontur: obor tidak pernah mendekati tepi komponen hingga sejarak lebar kerf - alur, takik, atau alur pasak yang lebih sempit daripada lebar kerf dilompati oleh offset, tidak dipotong; lebarkan hingga melebihi lebar kerf atau gunakan lebar kerf yang lebih sempit);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (urutan potong: kontur dipotong setelah kontur yang melingkupinya - lubang setelah garis konturnya (atau island setelah lubangnya) memotong komponen yang sudah terlepas);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (persilangan potong: potongan satu kontur menyilang potongan kontur lain - lebar kerf melintasi komponen yang sudah dipotong);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (persilangan lebar kerf: satu kontur mendekati potongan kontur lain hingga sejarak lebar kerf - kontrol tinggi obor dapat membuat obor turun ke dalam lebar kerf yang terbuka).

Kedua peringatan tersebut tidak menahan post. Verify mencantumkan masing-masing sebagai temuan berjenis `plasma_kerf_crossing` atau `plasma_tip_up`, dengan `blocks_post: false`. Teks yang sama ada dalam peringatan operasi. Bacalah sebelum Anda melakukan post: hasil verifikasi yang bersih tidak berarti tidak ada peringatan plasma.

**Penolakan yang umum:** "plasma profile: no contour to cut" (tidak ada kontur untuk dipotong); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (kontur yang dipilih menyilang dirinya sendiri - lintasan potong tidak boleh menyilang lebar kerf-nya sendiri); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (kontur yang dipilih tidak memiliki luas - tidak ada yang dapat dipotong kelilingnya); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (kompensasi oleh kontrol memerlukan lead in lurus sepanjang minimal radius lebar kerf - kontrol membentuk offset di sepanjang lead in itu); "the clearance plane (...) must stand above the cut plane (...)" (bidang ketinggian aman harus berada di atas bidang potong); "plasma profile: the plate's bottom (...) stands above its top (...)" (bagian bawah pelat berada di atas bagian atasnya).

## Center Punch

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Tampak atas kepala di pusat setiap lingkaran kecil, dengan satu tanda di setiap pusat dan tanpa tanda di lingkaran besar.](../../../operation-paths.svg#CenterPunch)

Center Punch menandai pusat setiap lubang yang terlalu kecil untuk pelubangan yang bersih. Mata bor mengikuti tanda itu kemudian. Operasi ini tidak melakukan pemotongan apa pun.

- **Geometry.** Pilih lingkaran-lingkarannya, atau gunakan model: setiap lingkaran tertutup pada garis kontur model adalah kandidat. **Minimum diameter** dan **Maximum diameter** membentuk sebuah rentang. Lingkaran dengan diameter di dalam rentang itu mendapat satu tanda di pusatnya. Lingkaran lain dan kontur lain tidak mendapat tanda. Jika tidak ada lingkaran di dalam rentang, operasi ditolak dengan pesan yang menyebut namanya.
- **Dwell.** Lamanya waktu tunda untuk setiap tanda, dari 0.001 s sampai 60 s.
- **Mark with.** **Torch** menyalakan obor selama waktu tunda: post menulis `M200`, `M209 P<dwell>`, `G15`, `G16` dan `M205`, tanpa gerakan pemotongan. **Marking head** menggunakan kepala kedua pada mesin. File mesin menyatakan kepala tersebut (lihat [Mesin](../../check-and-post/machines/)). Post mengirim obor ke posisi tanda dikurangi offset kepala, lalu menulis kode aktif kepala, `G4 P<dwell>` dan kode nonaktifnya. Obor tidak menyala.

Tempatkan Center Punch sebelum pemotongan pada setting benda kerja yang sama. Program di-post sesuai urutan pohon. Center Punch yang berada setelah Plasma Profile ditolak pada gerbang post dengan pesan yang menyebut namanya: pemotongan sudah melepaskan komponen, sehingga penandaan sesudahnya tidak aman.

Pemeriksaan mesin menilai ke mana obor bergerak untuk setiap tanda, dengan offset kepala diterapkan. Tanda yang menempatkan obor di luar jarak gerak maksimum sumbu X atau Y ditolak dengan pesan yang menyebut namanya. Kepala penanda yang tidak dinyatakan oleh file mesin juga ditolak dengan pesan yang menyebut namanya.

Setting benda kerja waterjet dan laser belum memiliki operasi ini.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
