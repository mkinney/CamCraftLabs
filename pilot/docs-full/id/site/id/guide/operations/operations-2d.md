+++
title = "Operasi frais 2D"
description = "Satu bagian untuk setiap jenis frais 2D dan lubang: kegunaannya, pengaturan utama dan nilai bawaannya, apa yang dipilihnya, dan penolakan yang paling mungkin Anda temui."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini adalah referensi untuk jenis-jenis dalam grup **Milling 2D** dan **Drilling** pada ribbon [operasi](@/guide/operations/_index.md) (lihat [Probing](@/guide/operations/operations-probing.md) untuk Probe). Untuk tab-tabnya sendiri dan apa yang dipilih oleh klik, lihat halaman tersebut; untuk arti penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dalam mm (inci pada dokumen inci), kecepatan pemakanan dalam mm/min (in/min). Nilai bawaan di bawah ini adalah nilai awal operasi yang baru dibuat: kecepatan pemakanan 1200, kecepatan pemakanan plunge 300, climb milling aktif, clearance 25 di atas bagian atas benda kerja, batas atas di bagian atas model, batas bawah di bagian bawah model, kedalaman potong 5, step over 3 dan, jika jenisnya memilikinya, bidang retract 10 di atas bagian atas benda kerja. Operasi yang jenisnya diubah tetap menyimpan angka yang sudah dimilikinya. Pocket, 2D Adaptive dan 2D Offset menetapkan ukuran heliks gerakan masuknya sebesar 0.4 x radius pahat jika dibuat dengan sebuah pahat.

Setiap jenis operasi memeriksa pahatnya. Operasi Face (muka), Contour (kontur), Pocket (kantong), Adaptive, Offset, Slot (alur), Trochoidal slot, Circular, dan Bore (lubang) memotong dengan end mill datar atau bull-nose; Slot dengan **Floor radius** (alur berdasar bulat) memotong dengan ball end mill; Trace dan Engrave menerima pisau frais apa pun atau pahat tirus; V-Carve hanya menerima pisau frais chamfer (V-bit); Slot Undercut hanya menerima pahat T-slot, keyseat, dovetail, atau lollipop. Pahat yang salah ditolak dengan pesan yang menyebut namanya ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), dan dokumen yang tidak memiliki pahat yang sesuai diberi tahu untuk menambahkannya ke pustaka pahat.

Gunakan Ctrl+klik untuk menyusun pilihan fitur dari beberapa tepi. CamCraft menerima tepi pertama meskipun tepi itu saja tidak dapat menentukan suatu daerah; **Generate** memeriksa pilihan yang sudah lengkap. Baris Boundary yang sedang aktif untuk memilih menerima muka dan tepi, apa pun mode pilih pada toolbar. Garis batas terbukanya dapat memuat rantai-rantai terpisah yang mempertahankan area di antaranya. Rantai yang berpotongan, bersentuhan, atau ambigu ditolak; Contour (kontur) tetap mengikuti satu rantai garis batas terbuka. Garis batas Include dan Exclude harus tetap tertutup. Garis batas Include atau Exclude juga dapat berupa rantai tertutup atau satu layer utuh dari sketsa DXF yang ditempatkan. Rantai terbuka di sana ditolak dengan pesan yang menyebut namanya ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Garis batas membatasi lintasan atau ditolak. Pada operasi pembersihan area seperti 2D Pocket, Include yang seluruhnya berada di dalam area yang sudah dimesin "adds no area, so it limits nothing" (tidak menambah area, sehingga tidak membatasi apa pun) dan ditolak dengan pesan yang menyebut namanya saat Anda melakukan generate: agar pemotongan tetap berada di dalam loop tersebut, atur loop itu sebagai **Boundary**. Garis batas yang terlihat dari sisi tepinya sepanjang sumbu pahat operasi tidak membatasi area apa pun di sana, dan ditolak saat Anda mengaturnya. Lintasan pahat yang disimpan sebelum aturan ini ada terbaca **Stale** satu kali dan di-generate lagi.

Pada **Geometry > Boundary > Tool**, **Inside boundary offset** menggeser tepi atau loop muka yang dipilih sebelum penahanan pahat di dalam daerah diterapkan: nilai positif memperbesar area ke arah luar dan nilai negatif mengecilkannya. **Outside boundary offset** hanya menggeser batas di sisi benda kerja pada garis batas terbuka; tepi yang dipilih tetap di tempatnya. Misalnya, Outside boundary offset -2 mm menarik lintasan yang tidak memotong bahan 2 mm ke arah dalam tanpa menggeser tepi di sisi komponen. Area tertutup tidak memiliki sisi luar, sehingga pengaturan itu tidak berpengaruh di sana. Garis batas yang berpotongan atau ambigu tetap ditolak; perbaiki pilihannya, jangan menambahkan offset.

Biru menunjukkan gerakan operasi; garis putus-putus jingga menunjukkan pendekatan dan penarikan; abu-abu menunjukkan benda kerja. Skema ini bukan jalur NC hasil pembuatan dan tidak memiliki skala.

<a id="dxf-profiles"></a>

## Profil DXF

Profil DXF merupakan bagian dari benda kerja pada suatu setting benda kerja; profil ini bukan model solid. Lihat [Menempatkan profil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Operasi 2D dapat menunjuk profil sebagai sumbernya. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive, dan 2D Offset melakukan generate dari rantai atau layer yang dipilih.** Jenis 2D lainnya, termasuk Face (muka), menolak dengan pesan yang menyebut namanya dan tidak menghasilkan lintasan pahat. 2D Contour, 2D Chamfer, Trace, dan Engrave juga melakukan generate dari profil utuh. Chamfer memerlukan rantai gambar yang tertutup: gambar kerja terbuka tidak menunjukkan sisi bahan. Untuk membuat chamfer pada tepi terbuka komponen, sebagai gantinya pilih tepi itu pada model; tepi terbuka pada model mengambil sisinya dari dinding di bawahnya. Contour, Trace, dan Engrave juga mendukung rantai terbuka dengan pembatasan masing-masing. Profil utuh ditolak sebagai sumber 2D Pocket, Adaptive, dan Offset. Sebagai gantinya, pilih rantai tertutup yang dimaksud atau sebuah layer. Slot (alur) dan Trochoidal slot memerlukan satu garis kontur alur atau garis tengah yang dipilih, bukan profil utuh. Satu operasi memotong satu rantai: buat satu operasi untuk setiap alur pada layer. Garis tengah dapat lurus atau melengkung (garis dan busur tangen, lihat Slot di bawah). Rantai tertutup selalu dibaca sebagai garis kontur alur, tidak pernah sebagai garis tengah. Wire Contour, di luar kelompok frais, mendukung satu rantai tertutup yang dipilih, dengan syarat lolos pemeriksaan kawat dan benda kerjanya. Profil tidak memiliki sisi atas atau bawah model: gunakan acuan ketinggian dari benda kerja atau acuan ketinggian tetap. Operasi 3+2 miring pada profil ditolak.

Untuk [2D Chamfer](#2d-chamfer), rantai gambar tidak memberi izin untuk membuat bevel pada komponen yang dipertahankan. Pemeriksaan tumpang tindih pada seluruh pilihan menggunakan daerah hasil sampling, dengan kelonggaran kurva dan grid yang dijelaskan di bawah. Ini bukan uji perpotongan eksak terhadap kurva aslinya. Rantai yang identik dan rantai bersarang yang berbagi garis batas juga ditolak. Pemeriksaan ini diterapkan sebelum generate pada setiap offset ujung dan sisi bahan, termasuk Auto. Daerah hasil sampling yang terpisah, bersarang sepenuhnya, bersentuhan di tepi, dan bersentuhan di titik tetap memenuhi syarat, dengan tunduk pada pemeriksaan sisi, pahat, dan jarak bebas offset di bawah. Kurva yang secara analitis bersarang dan jaraknya lebih dekat daripada kesalahan sampling-nya dapat memiliki garis batas hasil sampling yang berpotongan dan ditolak. Alias grid yang sangat kecil juga dapat mengubah sentuhan nyata menjadi penolakan karena garis batas berimpit; ini bukan jaminan bahwa setiap sentuhan nyata atau kurva bersarang akan dapat di-generate.

## Sisa bahan di dasar (Floor stock)

Pada **Heights** di **Face**, **Kontur 2D** atau **2D Pocket**, atur **Sisa bahan di dasar (Floor stock)** untuk menyesuaikan level pemotongan terakhir. Nilai positif menyisakan bahan di atas **Bottom Z** atau **Cut Z**. Nilai negatif memotong di bawah ketinggian itu jika pemeriksaan komponen, benda kerja, dan fixture mengizinkannya. Nol mempertahankan level pemotongan yang biasa. **Stock to leave** tetap mengatur sisa bahan radial pada dinding. CamCraft menolak level terakhir yang berada pada atau di atas **Top Z** operasi. Untuk sisa bahan **Face** yang bukan nol, aktifkan **Stage down to Cut Z** serta atur **Top Z** dan **Stepdown**. **Top Z** memberi CamCraft batas yang eksplisit untuk pemotongan terakhir. Untuk **Face** satu bidang tanpa **Top Z**, biarkan **Sisa bahan di dasar (Floor stock)** bernilai nol.

Proyek lama dan resep potong tanpa **Sisa bahan di dasar (Floor stock)** yang tersimpan dimuat dengan nilai nol. Pustaka yang berisi sisa bahan bukan nol menggunakan resep potong versi 2. CamCraft versi lama menolak seluruh pustaka selama ada resep di dalamnya yang memiliki sisa bahan bukan nol. Pustaka yang hanya berisi sisa bahan nol menggunakan versi 1.

## Muka (Face)

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Tampak atas lintasan facing sejajar melintasi bagian atas benda kerja.](../../../operation-paths.svg#Face)

**Kegunaan:** membuang benda kerja di atas komponen, biasanya sebagai operasi pertama. Operasi Face (muka) yang baru memotong secara bertahap dari sisi atas benda kerja turun sampai sisi atas komponen. Titik mulai dan titik keluarnya adalah **Automatic**. Di grup **Geometry** yang terbuka, **Pick start** atau **Pick exit** diikuti sebuah klik pada komponen atau benda kerja akan menuliskan titik tersebut; generator menempelkannya ke salah satu sudut muka. **Type X Y** dimulai dari sudut otomatis. Pilih operasi ini, bukan pocket, jika area yang harus dibersihkan adalah seluruh bagian atas benda kerja, bukan suatu daerah di dalam komponen.

**Pilihan:** tidak ada yang diperlukan. Secara default operasi ini meratakan muka seluruh garis kontur benda kerja; pilihan membatasinya ke area yang lebih kecil.

Saat Anda memilih sebuah muka, keterangan ketinggian di viewport menampilkan baris **Picked face** di bawah **Cut**: ketinggian muka tersebut dan benda kerja di atasnya. Baris ini tidak mengubah ketinggian apa pun. Jika pilihan tidak menghasilkan bidang, baris tersebut menyebutkan alasannya dan apa yang harus dipilih sebagai gantinya. Misalnya, "open body" (bodi terbuka) memiliki lubang pada mesh-nya: perbaiki mesh tersebut, atau pilih muka dari bodi tertutup. Pada tampilan yang sempit, baris ini memakai dua baris, atau hanya menampilkan ketinggian atau penyebabnya.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Cut Z | bagian atas model + 0 (bagian atas benda kerja + 0 jika tidak ada komponen yang dimuat) |
| Heights | Potong bertahap turun ke Cut Z (Top Z, kedalaman potong (Stepdown)) | aktif: Top Z kosong (dari bagian atas benda kerja), kedalaman potong (Stepdown) 0.5 mm |
| Heights | Sisa bahan di dasar (Floor stock) | 0 |
| Lintasan | Step over (jarak Y) | 3 |
| Lintasan | Lubang (Holes) | Lift over (atau Cut across air, lift over islands – potong melintasi ruang kosong, angkat melewati island; Cut straight through – memotong lurus terus) |
| Lintasan | Lintasan dimulai di | Auto, tidak digunakan: baris-baris berjalan dari tepi ke tepi, sehingga tidak ada urutan dari dalam atau dari luar |

Pada **Passes**, aktifkan **Arc turns at row ends** untuk membulatkan belokan antara baris-baris facing. Dengan **Arc radius = half the row spacing**, belokan berbentuk setengah lingkaran jika muat. Untuk mengatur **Arc radius** yang lebih kecil, hapus centang pada kotak centang tersebut. Jika ada ruang, CamCraft menghubungkan dua busur seperempat lingkaran dengan gerakan lurus di luar area facing.

**Do not touch** ada di **Geometry > Boundary > Boundaries**. Pilih **Pick protected**, pilih muka model atau rantai tepi, lalu pilih **Done** dan **Apply**. **Clearance** menambahkan ruang di sekeliling seluruh rakitan pahat (mata sayat, shank, dan pemegang pahat). Baris facing berhenti sebelum mencapai item yang dilindungi jika setiap level tetap memiliki ruang yang aman; bahan di sana dibiarkan tanpa facing. Jika item yang dilindungi menghalangi satu atau lebih level facing yang lebih rendah sehingga muka akan berhenti di atas **Cut Z**, CamCraft menolak operasi dengan pesan yang menyebut namanya (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), alih-alih berhenti sebelum kedalaman itu hanya dengan sebuah catatan. Jika tidak ada level yang memiliki ruang facing yang aman, CamCraft menolak dengan `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Item yang dilindungi tetap disorot selama operasi tersebut dipilih.

**Step over terlebar.** Operasi Face (muka) menolak step over yang lebih lebar daripada yang dapat dibersihkan pahatnya dalam satu baris: sebuah rib akan tersisa di antara dua baris. End mill membersihkan selebar diameternya. Bull nose (end mill berujung datar dengan sudut beradius) membersihkan selebar bagian datarnya, yaitu diameter dikurangi dua radius sudut: bull nose 10 mm dengan radius sudut 1 mm menerima step over paling besar 8 mm. Pisau frais muka indexable membersihkan selebar diameter potong pada ujungnya (DC) dikurangi dua radius ujung, bukan diameter yang lebih lebar di bagian atas potongannya: pisau frais 45 derajat dengan DC 50 dan radius ujung 0.8 mm menerima paling besar 48.4 mm. Face yang baru dimulai dengan 3 mm untuk setiap pahat, jadi atur step over yang lebih kecil untuk end mill 2 mm. Muka yang hanya memerlukan satu baris tidak membaca step over.

**Yang tidak dijangkau bagian datar.** Bull nose atau pisau frais dengan sudut lead menyisakan bahan di atas Cut Z di tempat yang tidak dijangkau bagian datarnya: di sepanjang dinding, di sepanjang tepi muka yang hanya memerlukan satu baris tetapi lebih lebar daripada bagian datar itu, dan di samping lubang yang dilintasi tanpa mengangkat pahat. Operasi kemudian terbaca tidak lengkap, dan catatannya memberikan ukurannya: lebar jalur sisa, tinggi dan lebar punggungan sudut, atau area di samping lubang. End mill datar tidak menyisakan punggungan seperti itu.

**Penolakan yang umum:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (step over menyisakan jalur yang tidak dapat dijangkau pahat); "staged facing needs a positive stepdown" (facing bertahap memerlukan kedalaman potong positif); "Top Z (first cut level) is below Cut Z" (Top Z, tingkat potong pertama, berada di bawah Cut Z); "clearance plane not above the first cut level" (bidang clearance tidak berada di atas tingkat potong pertama); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (tidak dapat meratakan muka sampai Cut Z tanpa mengenai item 'Do not touch' yang dilindungi).

<a id="2d-contour"></a>

## Kontur 2D

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Tampak atas satu profil offset yang diikuti mengelilingi sebuah dinding.](../../../operation-paths.svg#Contour)

**Untuk:** satu dinding, di sisi dalam atau luar, yang diikuti pada serangkaian tingkat: profil, boss, dan lubang. Pilih operasi ini daripada pocket jika hanya dindingnya yang perlu dipotong.

**Pilihan:** muka atau rantai tepi tertutup untuk dinding; rantai terbuka dapat ditambahkan sebagai garis batas terbuka.

**Halaman Kontur.** Kontur 2D memiliki halaman satu kolom, bukan tab. Pita status di bagian atas menampilkan satu kata keadaan: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed**, atau **Blocked**. Di bawahnya, enam grup lipat memuat pengaturan: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out**, dan **Accuracy and output**. Grup yang terlipat menampilkan ringkasan satu baris dari nilai-nilainya, dan grup yang bermasalah menampilkan tanda peringatan. Setiap baris ketinggian (**Clearance**, **Retract**, **Top**, **Bottom**) menampilkan hasilnya di bawahnya sebagai Z pada titik nol (work offset) milik setting benda kerja; jika Z titik nol tidak dapat dinyatakan (WCS yang diputar, dibalik, atau dengan komponen di spindle), baris itu menampilkan Z dunia dan menjelaskan alasannya. **Generate**, **Apply**, dan **Close** ada di bagian bawah halaman; **Rename**, **Clear toolpath**, **Discard edits**, dan **Delete operation** ada di menu tambahan pada halaman tersebut.

**Finish in this operation** (grup Passes) memotong urutan finishing setelah lintasan pengkasaran. Jika nonaktif, operasi tidak memiliki catatan finishing. Jika aktif, nilai awalnya adalah **Finish allowance** (`A`) 0.25 mm (hanya lapisan bahan radial di atas **Stock to leave** `S` yang dibuang oleh lintasan finishing; bahan yang disisakan itu sendiri tidak ikut dibuang), **Finishing passes** (`N`) 1 (1 sampai 64), dan **Spring passes** 0 (0 sampai 4).

- **Pita radial:** pita pengkasaran memotong pada `S + A`, setiap lintasan finishing `i` (`1..=N`) memotong pada `S + A * ((N - i) / N)` sehingga lintasan finishing terakhir jatuh tepat pada `S`, dan setiap spring pass mengulang jalur dinding akhir tersebut pada `S`. **Stock to leave** akhir (`S`) tetap tersisa pada dinding dan dasar. Sebagai contoh, `S = 0` mm, `A = 0.30` mm, `N = 2`, dan `1` spring pass menghasilkan allowance pita `0.30, 0.15, 0, 0` mm: pita pengkasaran menyisakan `0.30` mm, lintasan finishing 1 menyisakan `0.15` mm, lintasan finishing 2 memotong sampai `0` mm (`S`), dan spring pass mengulang jalur dinding `0` mm tersebut. Dengan `S = 0.10` mm serta `A`, `N`, dan spring pass yang sama, setiap pita lebih besar `0.10` mm (`0.40, 0.25, 0.10, 0.10`) dan tersisa allowance `0.10` mm; allowance finishing `A` adalah bahan di antara pita pengkasaran dan `S`, bukan allowance akhir.
- **Finish feed:** **Override finish feed** (grup Tool), saat diaktifkan, menyalin **Feed** (kecepatan pemakanan) yang sekarang ke **Finish feed**, lalu mempertahankannya tanpa terpengaruh perubahan **Feed** sesudahnya; menghapus centangnya membuat lintasan finishing dan spring pass kembali mengikuti **Feed**. Nilai override tetap tersimpan dalam operasi selama urutan finishing nonaktif.
- **Lead, penarikan, dan penolakan:** setiap pita memakai kembali setelan lead milik operasi dan ditarik ke bidang clearance di antara pita radial. Pembatasan kompensasi pahat (G41/G42) yang sudah ada tetap berlaku, dan jika pita berikutnya tidak dapat dipotong dengan bersih, operasi ditolak dengan pesan yang menyebutkan namanya.
- **Kapan memakai operasi terpisah:** gunakan operasi pengkasaran dan finishing yang terpisah jika finishing memerlukan pahat atau strategi gerakan masuk yang berbeda, dan gunakan lintasan finishing **2D Pocket** terpisah untuk pembersihan area pocket, bukan mengulang jalur pembersihan area. Apply mengirim nilai-nilai melalui pengeditan yang sama dan dapat dibatalkan (undo) seperti pada MCP, dan nilai yang salah ditolak dengan pesan yang menyebutkan namanya.

Untuk profil DXF yang sudah ditempatkan, setiap rantai sketsa terbuka memiliki pilihan **Centerline**, **Left**, atau **Right** di bawah **Per-chain overrides**. Left dan Right menempatkan pusat pahat sejauh satu radius pahat ditambah **Stock to leave** dari rantai. Primitif pertama dalam urutan impor yang termasuk dalam rantai menentukan arahnya. Entitas langsung mendahului INSERT yang diuraikan; item milik sebuah blok sendiri mendahului INSERT bersarang. Pencerminan diterapkan sebelum pilihan ini. Arah primitif yang bercampur tidak memiliki satu arah gambar, jadi periksa titik ujung yang dilaporkan dan pratinjaunya. Left dan Right memakai arah tersebut setelah **Reverse**; mengubah setelan climb milling pada operasi akan mengubah arah pemotongan, bukan sisi fisik yang dipilih. Centerline mempertahankan gerakan yang sudah ada tepat di atas rantai. Pilihan Left/Right yang eksplisit didahulukan daripada setelan Side operasi untuk rantai tersebut. Rantai sketsa tertutup tetap memiliki pilihan Auto, Inside, dan Outside.

Memilih ulang geometri atau mengganti sumber akan menghapus pilihan Left/Right yang diwariskan untuk rantai yang tidak lagi dipilih; Undo memulihkan sumber beserta pilihannya sekaligus. Baris Inside/Outside atau Reverse lama yang tidak aktif tidak berpengaruh. Baris Left/Right yang diberikan secara eksplisit harus menyebut rantai terbuka yang dipilih; jika tidak, baris itu ditolak dengan pesan yang menyebutkan namanya, termasuk setelah membuka proyek. Jika profil yang dipilih tidak dapat dibaca, CamCraft mempertahankan pilihannya dan melaporkan kesalahan baca, bukan menghapusnya secara diam-diam.

MCP memakai setelan yang sama dalam `set_operation_geometry`: pilihan `sketch_chain` dapat memuat `"side":"left"` atau `"side":"right"`, dengan `"reverse":true` sebagai opsi. Hilangkan `side`, atau berikan `null`, untuk garis tengah terbuka. Untuk rantai sketsa terbuka, `list_features` mengembalikan `drawn_start` dan `drawn_end` dalam koordinat dunia. Pilih Left/Right dengan memandang dari `drawn_start` ke arah `drawn_end`, lalu terapkan Reverse. Kedua bidang data bernilai null untuk rantai tertutup. Bidang data lama `start` dan `end` tetap memakai urutan kanonisnya untuk klien yang sudah ada dan agar gerakan garis tengah tanpa setelan tetap tidak berubah; keduanya tidak menunjukkan arah saat gambar kerja dibuat. Inside/Outside pada rantai terbuka dan Left/Right pada rantai tertutup ditolak dengan pesan yang menyebutkan nama rantai. Pilihan per rantai ini tidak mengubah kontrol sisi bahan pada **Boundaries** dan tidak berlaku untuk 2D Chamfer.

Rantai sketsa bersisi yang menyentuh dirinya sendiri, menelusuri ulang jalurnya, atau memiliki offset yang terlipat ditolak dengan pesan yang menyebutkan nama rantai. Pada kedalaman potong, gerakan utamanya, plunge, lead, dan perpanjangan lead harus berjarak bebas dari dinding tertutup yang dipilih dan dinding terbuka bersisi sejauh radius pahat ditambah **Stock to leave**. Batas singgungan yang diizinkan adalah nilai yang lebih kecil antara 0.01 mm dan setengah offset tersebut; kontak yang nyata tetap ditolak. Lead yang memotong kaki lain dari dinding tersebut ditolak, bahkan pada pekerjaan yang hanya memakai benda kerja. Jalur rantai tertutup juga diperiksa terhadap dinding terbuka bersisi, termasuk ketinggian atas sumbernya saat dibawa ke dalam pemotongan. Pesan penolakan menyebutkan nama dinding dan rantai yang sedang dipotong, atau menyatakan bahwa itu sebuah grup jika beberapa loop tertutup dipotong dalam satu lintasan. Garis tengah terbuka tanpa setelan sisi bukan dinding dan mempertahankan gerakan yang diminta, tetapi potongan akhirnya juga harus bebas dari dinding bersisi dalam operasi yang sama. Gunakan operasi garis tengah terpisah untuk persilangan yang disengaja. Tanpa rantai terbuka bersisi, perilaku yang ada tidak berubah. Garis tengah tanpa setelan sisi juga mempertahankan pesan penolakannya yang sudah ada. Tab serta pilihan titik awal/keluar pada sumber juga ditolak untuk gerakan tersebut. Pemeriksaan kompensasi control/wear yang sudah ada untuk rantai terbuka tetap berlaku; lead, tingkat kedalaman, gerakan masuk, dan gerakan penghubung tetap berperilaku seperti sebelumnya. Periksa pratinjau dan jalur yang dihasilkan sebelum melakukan post.

Pemeriksaan dinding tambahan ini memakai pendekatan tali busur, bukan jarak kurva yang eksak. Busur CL meminta sagitta tali busur 0.001 mm; sampel rantai DXF meminta 0.0001-0.0005 mm, bergantung pada toleransi operasi. Setiap pengambil sampel membatasi satu busur paling banyak 1024 segmen. Jika galat yang diminta itu tercapai, jarak bebas sebenarnya dapat kurang sekitar 0.0015 mm daripada hasil sampel, dan kekurangan ini masih ditambahkan pada batas singgungan yang diizinkan. Pada busur yang sangat besar, batas pengambil sampel dapat membuat tali busurnya kurang akurat. Pemeriksaan kemudian mensyaratkan jarak bebas yang lebih besar, sehingga batas ini tetap berlaku. Busur gerakan masuk vertikal (XZ atau YZ) dapat ditolak sedikit di atas bahan, dalam jarak dua kali galat tali busurnya sendiri. Jika tali busur dari rantai terbuka bersisi terlalu menyimpang untuk memeriksa gerakannya sendiri, rantai tersebut ditolak dengan pesan yang menyebutkan namanya. Bagi kurva tersebut menjadi busur-busur yang lebih pendek. Rantai tertutup tidak ditolak hanya karena hal ini, tetapi hanya jika potongan bersisi mendekatinya.

Mengubah geometri yang diimpor, lapisan, atau urutan penggambaran pada gambar kerja sumber membuat operasi dengan rantai Left/Right menjadi usang. Ini mencakup rantai yang tidak Anda pilih, serta perubahan yang mempertahankan setiap ID rantai. Buat ulang (generate) operasi tersebut.

Dengan **Do not touch**, pratinjau tetap menampilkan gerakan nominal. Pratinjau membaca item yang dilindungi agar sesuai dengan keputusan pembuatan jalur; Generate memeriksa jalur pemotongan yang tersisa setelah area yang dilindungi memangkasnya. Dalam setting benda kerja dengan titik nol (work offset) yang miring, pratinjau dapat menampilkan gerakan yang ditolak oleh Generate.

| Grup | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Sisi | Auto (Inside, Outside); Auto dapat menghasilkan Inside berdasarkan cincin yang dipilih, dan menyatakannya |
| Heights | Penarikan (antarlintasan) | permukaan atas benda kerja + 10 |
| Heights | Kedalaman potong | 5 |
| Heights | Sisa bahan di dasar (Floor stock) | 0 |
| Lintasan | Allowance | 0 |
| Lintasan | Jumlah / lebar / tinggi jembatan penahan (tab) | 0 / 5 / 1 |
| Lead in / Lead out | Lead in/out | Linear, panjang 8 (None, Arc, Tangential, Perpendicular) |
| Lead in / Lead out | Gerakan masuk | Plunge, radius heliks 1 |
| Akurasi dan keluaran | Toleransi | 0.01 |

Tab tidak boleh lebih tinggi daripada potongan. Saat tab diaktifkan, tinggi tab yang melebihi kedalaman potong (Top Z dikurangi Bottom Z) ditolak dengan menyebut namanya, misalnya "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", sehingga lompatan tab tidak pernah dapat naik melewati bidang clearance.

**Posisi tab.** Secara default, tab disebar merata mengelilingi setiap cincin tertutup. Untuk menempatkan setiap tab di tempat yang dibutuhkan pekerjaan, nyatakan posisinya sebagai titik X/Y model: di MCP, `edit_operation` dengan `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (jumlahnya harus sama dengan jumlah posisi); file proyek menyimpannya di bawah `picks.tabs`, dan file seperti itu disimpan sebagai versi 104 sehingga CamCraft yang lebih lama menolaknya, bukan membagi tab secara merata. Untuk saat ini halaman Contour hanya menampilkan jumlah tab. Setiap posisi menjadi milik cincin tertutup yang terdekat dengannya - pilih pada dinding atau di sampingnya, dalam jarak satu setengah diameter pahat ditambah allowance dari jalur pemotong - dan satu tab dipusatkan di sana. Setiap cincin yang akan diberi tab oleh jumlah tab - setiap cincin yang dipotong di bawah bagian atas tab, pada kontur seluruh model cincin-cincin dari setiap pita kedalaman - memerlukan sedikitnya satu posisi: cincin tanpa posisi dapat membuat komponennya terpotong lepas, sehingga kontur ditolak dan lokasi penolakan menandai cincin tersebut. Hanya cincin yang tidak dapat memuat satu tab pun yang dibiarkan utuh di bawah bagian atas tab, sama seperti pada jumlah tab. Penolakan menyebut tab dengan nomornya dalam daftar. Tab ini mengikuti aturan yang sama dengan tab yang dihitung dari jumlah: selebar lebar tab ditambah diameter pahat dibiarkan tidak terpotong di bawah bagian atas tab, lebih lebar jika sudut atau lead memerlukannya agar lebar tetap terjaga, dan tidak pernah dipindahkan. Posisi yang tidak dapat memenuhi aturan tersebut ditolak dengan menyebut namanya dan tidak ada yang dipotong: posisi yang tidak terletak pada cincin mana pun, dua tab yang tumpang tindih atau menyatu menjadi satu, tab yang lebih panjang daripada cincinnya, cincin yang tidak dipotong di bawah bagian atas tab, tab yang terpotong oleh pemotongan lain. Untuk saat ini, posisi yang dinyatakan ditolak jika digunakan bersama titik awal, pada kontur miring (3+2), sumber sketsa DXF, rangkaian terbuka, dan item **Do not touch**; pemilihan posisi di viewport dan daftar di halaman Contour akan hadir pada tahap berikutnya.

**Side Auto pada cincin yang dipilih** membaca komponen pada level cincin itu sendiri. Pembacaan dilakukan tepat di bawah bagian atas dan tepat di atas bagian bawah rentang tinggi pilihan, lalu diperiksa sisi mana yang berisi bahan. Karena itu, bibir lubang tidak tembus dipotong dari dalam, meskipun dasar lubang mengisi garis kontur komponen jika dilihat dari atas. Jika kedua level tidak sepakat, atau bahan ada di kedua sisi, Auto menolak dengan menyebut namanya: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Dalam hal itu, atur Side sendiri. Jika tidak ada level yang menunjukkan bahan di sisi mana pun (komponen lembaran), garis kontur komponen yang menentukan.

Cincin yang dipilih, yang sisi pilihannya berada di dalam komponen pada setiap level, juga ditolak, alih-alih hanya memotong bidang teratas di udara. Misalnya, Outside pada dinding lubang: pesannya menyebut cincin tersebut, bagian atas komponen, dan cara memperbaikinya: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Contour seluruh model tidak berubah. Jika Contour seluruh model menyisakan benda kerja yang masih berdiri di antara sapuan dua garis kontur, sebuah catatan menyebut tempat dan tingginya ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Lintasan pahatnya sama; bersihkan sisa benda kerja tersebut dengan operasi pocket, atau pastikan bahwa dinding itu dapat tetap berdiri.

Rangkaian terbuka yang dipilih pada komponen dipotong di sisi udaranya, digeser sebesar radius pahat ditambah allowance. Sebaliknya, untuk rangkaian yang dipilih pada benda kerja, **Side** menentukan arah pergeserannya: Inside menuju ke benda kerja dan Outside menjauhinya. Auto menjauhi komponen; Auto memerlukan komponen yang letak sisinya jelas pada setiap level. Sisi yang ambigu ditolak. Periksa jalur yang dihasilkan sebelum posting. CamCraft menolak rangkaian terbuka yang sisi udaranya berubah atau yang offset-nya memotong komponen yang dipertahankan. Rangkaian bersumber komponen yang tidak memiliki bahan komponen di sampingnya tetap berjalan tepat pada garis tengah, dan catatan jalur menyatakannya.

Pada **Passes**, aktifkan **Arc turns at corners** untuk membulatkan sudut yang berbelok ke arah udara. Sudut yang berbelok ke arah komponen tetap tajam, dan catatan jalur mengidentifikasinya. **Arc radius = tool radius** adalah pengaturan otomatis. Hapus centangnya untuk memasukkan **Arc radius**.

Gerakan masuk **Ramp** di sisi dalam turun di sepanjang lead dan cincin dengan sudut masuk. Sudut masuk yang tidak diatur berarti 3 derajat, tidak bergantung pada sudut penghubung. Jika ruang untuk ramp tersebut terlalu sempit, jalur melaporkan penggantinya dan menggunakan kecepatan pemakanan plunge. Baca catatan gerakan masuk yang dihasilkan.

Pada kontur luar, **Ramp** juga turun di sepanjang lead in dan cincin menuju setiap level. **Helix** menggunakan ramp yang sama, bukan orbit heliks; sebuah catatan jalur menjelaskan penggantian ini satu kali. Default **Plunge** tidak berubah. Jika ada tab pada level tersebut, atau lead in dan cincin terlalu pendek untuk sudut ramp, jalur sebagai gantinya menggunakan gerak turun menyerempet pada lead in dan menyebutkan alasannya. Periksa catatan ini dan gerak turun yang dihasilkan. Hal ini tidak menjanjikan adanya ramp di antara setiap cincin pada kedalaman yang sama.

Gerakan masuk **Arc** pada kontur luar turun di samping dinding, pada busur yang berakhir searah dengan potongan pertama. Gerakan cepat berhenti pada **Plunge height** di atas permukaan atas benda kerja (2 mm secara default), sama seperti gerakan masuk lainnya. Pahat kemudian bergerak turun ke awal busur dengan kecepatan pemakanan plunge. Seluruh busur dijalankan pada kecepatan pemakanan potong, termasuk bagian awalnya yang curam. Untuk membuat busur lebih lambat, atur **Entry feeds > Ramp / helix / arc feed**.

Ramp pada lead in yang melengkung atau berbentuk busur tetap berada di ruang udara lead in jika penurunannya muat di sana, dan baru berjalan pada cincin jika lead in kosong atau terlalu pendek. Segmen busur pada ramp ditulis sebagai busur heliks sesuai toleransi operasi, bukan sebagai banyak tali busur lurus yang pendek; sudut ramp berlaku pada keduanya. Ini menggantikan ramp sebelumnya yang berlanjut terus sampai ke dinding.

Dengan kompensasi kontrol atau keausan (**In control (G41/G42)** atau **Wear (G41/G42)** di bawah **Accuracy and output > Cutter compensation > Compensation**), gerakan masuk Ramp dan Helix (**Entry > Type**) atau transisi level (**Linking > Level to level**) ditolak dengan menyebut namanya (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Karena ramp turun di sepanjang lead in dan cincin sebelum G41/G42 aktif, register radius pemotong atau keausan pada kontrol tidak berlaku untuk gerak turun tersebut dan pahat dapat memotong ke dalam dinding jadi. Gunakan gerakan masuk dan transisi **Plunge** atau **Arc**, atau beralihlah ke kompensasi **In computer**; jangan menghapus pemeriksaan kompensasi demi memperoleh jalur.

**Kompensasi kontrol dan keausan pada kontur terbuka.** **In control** dan **Wear** juga berfungsi pada kontur terbuka yang sisi bahannya diketahui: rantai sketsa yang diatur ke Left atau Right, garis batas terbuka dengan containment Inside atau Outside, dan rangkaian tepi terbuka yang dipilih pada komponen dengan bahan di sampingnya. Garis tengah terbuka tidak memiliki dinding sebagai acuan offset dan tetap ditolak dengan menyebut namanya: rantai sketsa yang tidak diatur, garis batas terbuka pada garis tengahnya (containment On), atau rangkaian tanpa bahan komponen di sampingnya. Pilih **In computer** untuk kasus-kasus tersebut. G41/G42 aktif pada saat gerakan masuk dan G40 membatalkannya pada saat gerakan keluar, sehingga lead memerlukan ruang: lead Perpendicular atau Linear dengan panjang minimal sebesar radius pahat, atau, dengan lead Arc atau Tangential, perpanjangan **Before lead-in** dan **After lead-out** (**Lead in / Lead out > Extensions**) masing-masing minimal sebesar radius pahat. Lead Linear memanjang melewati ujung-ujung terbuka di udara, sehingga alur terbuka yang sempit tetap dapat dimasuki dan ditinggalkan pada jalur-jalur sejajar. Tab, pembulatan sambungan sudut, **Overlap past the start**, gerakan penghubung tanpa penarikan, gerakan masuk Ramp dan Helix, serta setting benda kerja miring (3+2) tetap ditolak pada kompensasi kontrol atau keausan, demikian pula trim oleh **Do not touch** dan sudut dalam atau busur yang terlalu sempit untuk pemotong dalam mode kontrol.

<div class="guide-pair">

![Lintasan pahat kontur 2D tanpa lead in yang melakukan plunge langsung ke sudut benda kerja](../../../images/guide/op-2d-lead-before.png) *Sebelum: Lead yang diatur ke None melakukan plunge langsung ke kontur.*

![Lintasan pahat kontur 2D dengan lead in busur enam milimeter yang melengkung secara tangensial ke dinding](../../../images/guide/op-2d-lead-after.png) *Sesudah: Lead in busur masuk secara tangensial dari area benda kerja yang bebas.*

</div>

**Penolakan yang umum:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (lubang lebih sempit daripada pahat - ubah Side ke Outside atau pilih pahat yang lebih kecil); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (celah tidak dapat dipotong karena lebih sempit daripada diameter pahat); "a Contour's open boundary must be an open chain" (garis batas terbuka pada operasi kontur harus berupa rantai terbuka); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>".

Operasi kontur 2D Contour menerima muka dan tepi **Do not touch** (grup Geometry, **Boundaries**). Seluruh bagian pahat tetap bebas dari muka dan tepi tersebut pada pemotongan, lead, gerakan penghubung, dan plunge. Pemotongan yang tidak dapat tetap bebas ditolak dengan pesan yang menyebut namanya.

**Urutan finishing.** Jika **Finish in this operation** aktif (grup Passes), operasi kontur (Contour) memotong urutan finishing pada cincin tertutup yang dipilih, pada rangkaian terbuka yang dipilih, serta pada sumber seluruh model dan benda kerja. Pita pengkasaran memotong pada allowance ditambah **Finish allowance**. Lintasan finishing kemudian mendekat ke dinding selangkah demi selangkah dalam bagian yang sama besar sampai mencapai allowance, dan setiap lintasan ulang (spring pass) memotong pada allowance. Dasar tetap berada pada allowance di setiap pita. Pita pengkasaran memotong dengan **Feed**; pita finishing dan pita spring pass memotong dengan **Finish feed**, atau dengan kecepatan pemakanan Feed jika tidak ada nilai pengganti yang diatur, dan kecepatan pemakanan lead mengikuti kecepatan pemakanan pitanya. Setiap pita direncanakan dari awal dengan lead dan level kedalamannya sendiri, dan pahat naik ke bidang aman (clearance) di antara pita. Satu pita radial dipotong sampai selesai, dengan semua cincin, rangkaian, dan level kedalamannya, sebelum pita berikutnya dimulai. Pita yang tidak dapat dipotong membuat operasi ditolak dengan pesan yang menyebut namanya, beserta pita tersebut dan jaraknya dari dinding, misalnya `rough band 1 of 2 at 6.0000 mm from the wall`.

Satu daftar pilihan dapat memuat cincin tertutup bersama rangkaian terbuka. Setiap pita radial kemudian memotong cincinnya lebih dahulu dan rangkaiannya sesudah itu, dan pahat naik ke bidang aman (clearance) di antara keduanya. Tabs, item **Do not touch**, kompensasi Control atau Wear, kemiringan 3+2, dan sumber sketsa DXF ditolak jika digunakan dengan urutan finishing ini, dengan pesan yang menyebut namanya, dan tidak dipotong sebagai satu lintasan tunggal.

**Titik awal pada rangkaian terbuka.** Titik awal yang Anda pilih pada rangkaian terbuka dari komponen atau dari benda kerja diambil di ujung rangkaian tempat pemotongan dimulai. Titik tersebut adalah titik pada rangkaian, bukan pada lintasan pahat. Pilihan pada ujung yang lain, di sepanjang rangkaian, atau pada titik awal yang bisa dimiliki oleh dua ujung ditolak dengan pesan yang menyebut namanya, dan pesan penolakan itu menyebutkan ujung yang harus dipilih.

**Komponen yang tidak terbaca ditolak.** Operasi kontur (Contour) tidak lagi melaporkan pemotongan, atau "the part is solid below it" (komponen padat di bawahnya), jika penampang kedalaman komponen tidak dapat dibaca. Lintasan seluruh model, komponen, penghindaran, dan lintasan yang dipilih menolak dengan pesan yang menyebutkan bahwa penampang tidak dapat dibaca (misalnya shell yang terbuka atau non-manifold). Garis kontur luar yang menjadi kosong setelah dinormalisasi tidak lagi dibaca sebagai bebas. Perbaiki atau impor ulang model, lalu buat kembali lintasannya.

**Pahat non-centre-cutting.** Pahat yang bukan centre-cutting hanya bergerak turun pada lead in, atau dari level ke level, di tempat seluruh piringan pahat bebas dari benda kerja yang dideklarasikan pada setting benda kerja. CamCraft membuktikan hal ini terhadap selubung konservatif benda kerja, yang diperbesar sebesar galat mesh benda kerja (batang bulat mencakup lingkaran sebenarnya di antara tali busur mesh). Tanpa benda kerja yang dideklarasikan, atau jika piringan tumpang tindih dengan selubung tersebut, gerakan turun itu ditolak dengan pesan yang menyebut namanya, demikian pula benda kerja yang ketelitian mesh-nya tidak diketahui.

**Ketinggian awal pemakanan.** Grup **Feed start** pada tab Lead in / Lead out, yaitu tempat plunge berubah dari gerakan cepat ke kecepatan pemakanan, hanya dibaca oleh operasi kontur 2D Contour dan operasi 2D Pocket. Jenis operasi lain menolak ketinggian yang ditetapkan dengan pesan yang menyebut namanya (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** tetap diterima pada semua jenis. Proyek yang disimpan oleh rilis sebelumnya dengan ketinggian yang ditetapkan pada jenis lain akan terbuka dengan ketinggian yang dibaca sebagai Auto dan dengan catatan pemuatan yang menyebut nama operasinya.

## 2D Pocket

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Tampak atas lintasan yang membersihkan bagian dalam pocket.](../../../operation-paths.svg#Pocket)

**Kegunaan:** membersihkan bagian dalam area tertutup sampai ke dasar, dengan pulau yang dibiarkan berdiri. **Detect pockets / slots** pada halaman Model menemukan pocket dan membuat satu pocket per baris.

**Pilihan:** muka dasar atau rantai tepi tertutup; rantai terbuka ditolak untuk garis batas include atau exclude.

Pada profil DXF, pilih rantai tertutup atau satu layer dari profil tersebut. Rantai yang berada di dalam rantai terpilih lain dari profil yang sama adalah pulau. Rantai dari profil yang berbeda tidak pernah membentuk pulau satu di dalam yang lain. Loop terpilih dari satu profil yang mengelilingi pulau dari profil lain juga membersihkan pulau tersebut. Rantai terbuka dan rantai yang tumpang tindih sebagian ditolak dengan pesan yang menyebut namanya saat Anda memilihnya. Pocket pada rantai DXF tidak menerima kemiringan. Hapus kemiringannya. Atur ketinggian dari benda kerja, karena profil DXF tidak memiliki ketinggian model. 2D Adaptive dan 2D Offset menerima pilihan yang sama.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Lintasan | Strategi | Auto (Zigzag, Waterline, Offset rings); Auto memakai Waterline untuk garis kontur bulat, selain itu Zigzag |
| Lintasan | Step over | 3 |
| Lintasan | Allowance | 0 |
| Lintasan | Optimal load (% dari D) | sekitar 14.6 (digunakan oleh Offset rings) |
| Lintasan | Lintasan dimulai di | Auto (Inside, Outside); digunakan oleh Waterline dan Offset rings |
| Heights | Kedalaman potong | 5 |
| Heights | Sisa bahan di dasar (Floor stock) | 0 |
| Lead in / Lead out | Gerakan masuk | Helix, radius 1 (Plunge, Ramp, Arc) |

**Langkah yang terlalu kecil untuk di-post.** Jarak antarlintasan (step over, atau langkah yang dihasilkan **Optimal load**) harus minimal 0.001 mm, yaitu langkah terkecil yang dapat ditunjukkan oleh koordinat hasil post. Langkah yang lebih kecil akan menghasilkan gerakan yang dibulatkan menjadi word yang sama, sehingga ditolak dengan pesan yang menyebut namanya sebelum geometri apa pun dibuat ("stepover ... mm is below the 0.001 mm posting lattice", atau "optimal-load step ...").

**Ramp tanpa sudut ramp.** Gerakan masuk **Ramp** tanpa sudut ramp yang diatur turun pada 3 derajat di sepanjang pemotongan pertama, tidak pernah lebih curam. Jika ramp tersebut tidak muat, heliks menggantikannya dan catatan lintasan menyebutkannya. Jika heliks juga tidak muat, operasi ditolak dengan pesan yang menyebut namanya ("entry refused: no ramp at the default ramp angle and no helix fits"); coba radius heliks yang lebih kecil atau gerakan masuk lain. Gerakan masuk tidak pernah melakukan plunge ke benda kerja yang padat sebagai pengganti ramp.

![Operasi 2D pocket yang dipilih dengan panel parameter Passes dan lintasan pahat pocket bertingkat di viewport](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Lintasan pahat zigzag 2D pocket dengan step over lebar empat koma lima milimeter yang menghasilkan jarak antarlintasan yang renggang](../../../images/guide/op-2d-stepover-before.png) *Sebelum: step over yang lebih lebar (4.5 mm) membuat jarak antarlintasan lebih jauh.*

![Lintasan pahat zigzag 2D pocket dengan step over halus satu koma delapan milimeter yang mengisi dasar dengan lintasan rapat](../../../images/guide/op-2d-stepover-after.png) *Sesudah: step over yang lebih kecil (1.8 mm) merapatkan lintasan di seluruh dasar.*

</div>

<div class="guide-pair">

![Lintasan pahat waterline 2D pocket dengan gerakan masuk plunge vertikal langsung ke dasar pocket](../../../images/guide/op-2d-entry-before.png) *Sebelum: gerakan masuk Plunge turun lurus di sepanjang Z.*

![Lintasan pahat waterline 2D pocket dengan gerakan masuk spiral heliks yang turun miring secara bertahap ke setiap kedalaman pocket](../../../images/guide/op-2d-entry-after.png) *Sesudah: gerakan masuk Helix turun secara spiral di sepanjang radius yang diprogram.*

</div>

**Pass starts at** (tab Passes) menentukan tempat setiap level cincin dimulai. Opsinya sama dengan yang ada pada 2D Offset:

- **Auto** memotong cincin dari tengah area ke arah luar. Jika area tersebut memiliki pulau dan seluruh keliling tepi luarnya berada di luar benda kerja, Auto mulai dari tepi luar, seperti **Outside**. Dengan demikian, pemotongan tembus tidak melepaskan strip benda kerja di antara pulau dan tepi benda kerja.
- **Outside** mulai dari tepi luar area dan bergerak ke dalam. Dengan containment Outside, tepi luarnya adalah tepi benda kerja.
- **Inside** mulai dari dinding pulau atau dinding komponen dan bergerak ke luar.

Hanya strategi cincin (Waterline, Offset rings) yang memiliki urutan cincin. Untuk lintasan cincin di sekeliling komponen, gerakan penghubung cincin yang tidak dapat tetap berada di kedalaman akan naik ke bidang **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** naik ke ketinggian aman (clearance), sedangkan **Retract plane** atau **Keep down** naik ke bidang retract, dengan nama bidang tersebut disebutkan dalam catatan pengangkatan yang dikelompokkan. Memilih **Helix**, **Ramp**, atau **Plunge** dengan **Inside** atau **Outside** pada Waterline atau Offset rings tetap mempertahankan gerakan masuk tersebut dan memunculkan satu peringatan bersifat saran (`entry_not_recommended`) yang menganjurkan **Arc**. Baris Zigzag dan pemesinan sisa mempertahankan urutannya sendiri dan gerakan penghubungnya yang terdahulu. Jika Anda mengatur Inside atau Outside pada keduanya, catatan lintasan menyatakan bahwa opsi tersebut tidak digunakan.

**Do not touch** juga berlaku untuk 2D Pocket, termasuk pemesinan sisa. Pada **Geometry > Boundary > Boundaries**, pilih **Pick protected** lalu pilih muka model atau rantai tepi. Pilih **Done**, atur **Clearance**, lalu pilih **Apply**. Daerah terlarang (keep-out) tersebut melindungi mata potong, shank, dan pemegang pahat pada pemotongan, gerakan masuk, gerakan penghubung keep-down, gerakan penghubung dengan gerakan cepat, dan pengangkatan clearance terakhir. Clearance menambahkan jarak bebas pada **Stock to leave**. Pemotongan yang tidak memiliki ruang aman ditolak dengan pesan yang menyebut namanya; periksa sisa benda kerja di sekitar item yang dilindungi. Alat MCP `set_operation_do_not_touch` mengatur perlindungan yang sama.

Relief sudut yang direncanakan tetapi tidak dapat dijangkau oleh lintasan mana pun bukanlah pemotongan yang selesai. Catatan operasi mengidentifikasi sudut garis batasnya: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Setiap sudut yang terlewat disebutkan satu kali, bahkan jika terjadi pada beberapa level. Bahan tetap tersisa di sudut tersebut. Periksa lintasan dan ubah pilihan pahat, garis batas, atau relief sesuai kebutuhan; buat ulang dan verifikasi sebelum melakukan post.

**Entry positions (pre-drilled)** (tab Lead in / Lead out): teks yang muncul saat kursor diarahkan ke sakelar ini menyatakan bahwa pahat melakukan plunge lurus ke bawah melalui lubang yang sudah dibor oleh operasi pengeboran sebelumnya dalam setting benda kerja ini, jika lubang tersebut memberi ruang bebas bagi pahat sampai level itu; level lain tetap memakai metode Entry di atasnya.

**Peringatan kesesuaian pahat saat mengedit:** jika pahat suatu 2D Pocket tidak memiliki posisi di dalam daerah persis yang akan dipotong oleh Generate (setelah radius pahat dan **Stock to leave** dikurangkan), CamCraft memberi peringatan saat mengedit, tanpa menunggu penolakan saat generate. Saran yang sama muncul pada tab **Geometry** operasi tersebut di aplikasi dan sebagai field `warning` tingkat teratas pada balasan MCP `add_operation`, `edit_operation`, `set_tool` dan `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Pengeditan tetap berhasil dan tetap dapat dibatalkan (undo). Tidak ada peringatan jika pahat muat (misalnya dengan batas penahan (containment) **Outside** yang memotong dari ruang kosong), jika pemesinan sisa bahan aktif, atau jika daerah generator tidak dapat dibentuk saat mengedit (seperti frame 3+2 yang dimiringkan, WCS yang diputar, atau kontur sketsa), sehingga pocket yang sah tidak pernah diberi peringatan berdasarkan perkiraan kasar.

**Penolakan yang umum:** "pocket is narrower than the tool" (pocket lebih sempit daripada pahat) (untuk pita benda kerja yang bersumber dari stock di sekeliling komponen, pesan penolakan menyebut pita benda kerja, diameter pahat, allowance per dinding dan, pada pita persegi panjang, lebar sisi minimum, serta menyarankan pahat yang lebih kecil, margin benda kerja yang lebih lebar, atau operasi kontur (2D Contour)); "stepover leaves bands the tool cannot reach" (step over menyisakan pita yang tidak dapat dijangkau pahat); pilihan yang "projects to a line from above and bounds no area" (dari atas terproyeksi menjadi garis dan tidak membatasi area apa pun).

Pocket, 2D Adaptive dan 2D Offset juga dapat menggunakan dua tepi komponen yang terbuka sebagai dinding suatu pita. Garis kontur benda kerja menutup ujung-ujungnya. Kedua dinding harus rata pada ketinggian yang sama dan berjalan berdampingan tanpa saling bersilangan. **Extend past** memperpanjang ujung terbuka pita di sepanjang dinding, tanpa memperlebarnya. Dengan perpanjangan nol, pusat pahat berhenti sejauh satu radius di dalam tepi benda kerja; perpanjangan sebesar minimal satu radius akan melewati tepi tersebut hingga bersih. Pilihan campuran terbuka dan tertutup, pita yang ambigu, serta batas penahan pahat (containment) On atau Outside ditolak.

Alur tidak tembus berbentuk U dapat menggunakan muka dasarnya atau ketiga tepi bibirnya. Kedua dinding samping dan ujung yang tertutup menentukan alur tersebut; garis kontur benda kerja menutup mulutnya yang terbuka. **Extend past** membuka mulut itu melewati tepi benda kerja. Dinding yang hilang, tinggi dinding yang tidak sama, atau mulut yang ambigu ditolak.

**Arc turns at corners and links** membulatkan sudut pada keluarga operasi pocket. **Arc radius** yang bersifat opsional memakai radius pahat sebagai nilai default jika tidak ditentukan. Radius yang ditentukan harus minimal 0.01 mm dan tidak lebih besar daripada radius pahat. Catatan lintasan pahat melaporkan bahan sudut yang tersisa akibat pembulatan itu. Metode Trochoidal pada Adaptive menolak opsi ini karena putaran-putarannya sudah menghasilkan gerakan busur.

**Rest machining** pada **Passes** memungkinkan pahat yang lebih kecil memotong sisa dari roughing sebelumnya. Aktifkan, pilih **Rest stock from > Previous operations**, lalu **Apply**. CamCraft membaca benda kerja yang disisakan oleh operasi-operasi sebelumnya dalam setting benda kerja ini pada setiap kedalaman potong; Dimensi pahat sebelumnya yang dimasukkan disembunyikan. **Rest allowance** memperbesar area sisa agar tumpang tindih dengan potongan sebelumnya. Misalnya, lakukan roughing pocket dengan pahat 12 mm, lalu tempatkan Pocket 6 mm setelahnya untuk membersihkan sudut-sudut yang tersisa. Generate program secara berurutan. Jika operasi sebelumnya tidak membersihkan apa pun pada kedalaman tersebut, seluruh pocket dipotong; jika tidak ada bahan yang tersisa, generate melaporkan "no rest material" (tidak ada bahan sisa).

Rest mendukung Waterline, Offset rings dan Zigzag; Auto menggunakan Waterline. Strategi Pocket Adaptive yang lama ditolak. Lintasan pahat sebelumnya yang tidak ada atau kedaluwarsa ditolak dengan pesan yang menyebutnya: "generate the program in order" (generate program secara berurutan) atau "regenerate the program in order" (generate ulang program secara berurutan). Operasi sebelumnya yang di-suppress dan memiliki potongan tercatat juga menyebabkan penolakan; batalkan suppress-nya atau pilih **Entered tool**, yang memercayai Dimensi yang Anda ketik alih-alih membaca potongan sebelumnya. Rest dari operasi sebelumnya ditolak pada Pocket yang dimiringkan; hapus kemiringannya atau gunakan Entered tool. Gerakan masuk pra-bor dan rest tidak dapat digabungkan; matikan salah satunya.

**Lubang yang menembus dasar bukanlah island.** Lubang yang terbuka menembus dasar pocket yang dipilih dipotong melewatinya, tidak dibiarkan berdiri sebagai island: counterbore di atas lubang tembus dikerjakan sebagai pocket dengan pahat yang muat di dalam counterbore, dan alur dengan lubang yang menembus dasarnya tidak menyisakan rib yang melintanginya. **Detect pockets / slots** (dan alat MCP `detect_pockets`) hanya menghitung cincin dalam yang memiliki bahan menonjol di atas dasar sebagai island, dan mencantumkan yang lain sebagai `holes`.

**Pocket terbuka dipotong melewati tepi terbukanya.** 2D Pocket pada dasar yang dipilih melewati setiap tepi terbuka, yaitu tepi yang di luarnya tidak ada bahan komponen yang menonjol: pusat pahat bergerak melewati tepi sejauh setengah radius pahat, sehingga pahat melewatinya sejauh satu setengah radius dan tidak menyisakan lapisan tipis di sepanjang tepi atau bahan di sudut tempat dinding bertemu tepi itu. **Stock to leave** hanya berlaku pada dinding, tidak pada tepi terbuka. Pocket tertutup tidak berubah, demikian pula area yang Anda gambar sendiri dengan **Boundaries**. Takik terbuka yang sedikit lebih lebar daripada pahat akan dipotong; takik yang lebih sempit daripada pahat ditolak dengan pesan yang menyebutnya (begitu pula dasar terbuka yang dipilih dengan sudut dalam tajam kurang dari sekitar 84 derajat). 3D Pocket menerapkan aturan yang sama pada muka yang dipilihnya.

<a id="pre-drilled-entry"></a>

### Gerakan masuk pra-bor

Jika **Entry positions (pre-drilled)** aktif, 2D Pocket, 2D Adaptive, 3D Pocket dan Slot melakukan plunge lurus ke bawah melalui lubang yang dibuat oleh operasi mengebor (Drill) yang mendahuluinya dalam setting benda kerja yang sama. Jenis operasi lain menolak sakelar ini dengan pesan yang menyebut namanya. Lubang hanya digunakan jika sudah terbukti:

- lubang yang dibor minimal sebesar diameter pahat ditambah 0.1 mm pada setiap sisi;
- benda kerja yang disisakan oleh operasi-operasi sebelumnya dalam program terbuka di bawah cakram pahat, hingga ke level yang dimasuki;
- kerucut ujung mata bor hanya diperhitungkan di bagian yang lebih lebar daripada cakram tersebut.

Lubang yang belum terbukti tidak pernah dianggap sebagai ruang kosong. Jika tidak ada lubang yang terbukti (tidak ada Drill sebelumnya, mata bor terlalu sempit, lubang berhenti di atas level, pahat yang tidak center-cutting, pose 3+2), metode Entry yang Anda pilih tetap berlaku, dan catatan pada lintasan pahat menjelaskan alasannya.

- **2D Pocket:** yang digunakan adalah lubang terbukti yang memungkinkan pemotongan bergerak keluar darinya; setiap level melakukan plunge melalui lubang itu.
- **Slot:** penelusuran alur dibagi di titiknya yang terdekat dengan lubang: bagian ekor dipotong maju, kemudian bagian kepala dipotong mundur setelah gerakan masuk baru melalui lubang itu. Alur berdasar bulat (**Floor radius** di atas 0) belum membaca lubang dan menyatakannya dengan menyebut namanya.
- **2D Adaptive:** rencana Spiral berkembang dari lubang, dengan cakram pahat sebagai lubang awalnya, dan setiap level melakukan plunge melaluinya tanpa helix dan tanpa ramp. Ini memerlukan lubang yang terbukti terbuka hingga level potong terakhir, pusat lubang minimal 0.05 mm di dalam area pusat pahat, pahat center-cutting, dan **Pass starts at** Auto. Pemesinan sisa bahan, metode Trochoidal dan item **Do not touch** belum membaca lubang, dan masing-masing menyatakannya dalam catatan.
- **3D Pocket:** pada susunan level biasa (plain ladder), setiap level melakukan plunge melalui lubang yang terbuka hingga bidang level tersebut, yang pusatnya berada di dalam area pusat pahat pada level itu, dan yang darinya satu tali busur di dalam area tersebut mencapai rencana tanpa melintasi lintasan yang direncanakan. **Pass starts at** Inside atau Outside, dan level yang dilayani oleh rencana HSM, tetap memakai gerakan masuknya sendiri.

**Titik masuk yang diketik (2D Pocket).** Lubang yang tidak dibuat oleh Drill mana pun dapat dinyatakan secara manual, melalui MCP `edit_operation` dengan `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` dan `hole_exists`). Titik tersebut hanya diterima dengan pilihan eksplisit `hole_exists: true`, yang menyatakan bahwa lubang itu benar-benar ada, dan hanya pada 2D Pocket dengan gerakan masuk pra-bor aktif. Tanpa pilihan itu, pada jenis operasi lain, atau dengan angka yang tidak dapat digunakan, titik ditolak dengan pesan yang menyebut namanya. Saat generate, titik ditolak disertai angka-angkanya jika diameternya di bawah diameter pahat ditambah 0.1 mm pada setiap sisi, jika pusatnya berada di luar daerah yang dipotong oleh pocket, jika `bottom_z` berada di atas potongan terdalam, jika pocket berada dalam pose 3+2, atau jika kolom plunge-nya memasuki zona terlarang **Do not touch**. Titik yang lolos bergabung dengan lubang dari Drill sebelumnya; lintasan pahat memiliki satu catatan yang menyebut titik itu dan menyatakan bahwa titik tersebut bergantung pada pilihan Anda, karena tidak ada operasi yang membuktikannya. Mengedit titik tersebut membuat lintasan pahat kedaluwarsa.

## 2D Adaptive

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Tampak atas lintasan pocket yang berputar-putar dengan engagement radial kecil.](../../../operation-paths.svg#Adaptive2D)

**Kegunaan:** roughing pocket dengan beban samping yang konstan pada pahat, sehingga pahat dapat bekerja lebih dalam dan lebih cepat daripada yang dimungkinkan oleh step over tetap. Pilih ini daripada Pocket untuk bahan keras atau roughing dalam; ini adalah mekanisme Pocket dengan jarak antarlintasan yang ditentukan oleh beban.

**Pilihan geometri:** sama seperti Pocket. Pada profil DXF, berlaku pilihan dan penolakan 2D Pocket.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Lintasan | Optimal load (% dari D) | sekitar 14.6 |
| Lintasan | Allowance | 0 |
| Heights | Kedalaman potong | 5 |
| Lead in / Lead out | Gerakan masuk | Helix, radius 1 |

Adaptive dan Offset rings mengatur jarak antarlintasannya dengan **Optimal load** x diameter pahat, bukan dengan step over. Panggilan MCP atau skrip yang menyatakan `stepover` untuk 2D Adaptive, atau untuk 2D atau 3D Pocket pada Adaptive atau Offset rings, ditolak dengan pesan yang menyebut namanya: tetapkan `optimal_load` (step over / diameter pahat, paling besar 0.5) dan jangan sertakan `stepover`. Step over yang disimpan oleh panggilan sebelumnya tidak ditolak.

Gerakan masuk heliks dijaga cukup landai sehingga putaran pertama sesudahnya tetap berada di dalam batas beban perencana. Pitch yang lebih curam ditahan pada batas itu, dan lintasan pahat menyatakannya ("adaptive: helix pitch held at ... mm"). Jika batas tersebut menuntut lebih banyak putaran daripada yang dapat di-post oleh sebuah heliks, pocket ditolak dengan pesan yang menyebut namanya; gunakan gerakan masuk ramp atau plunge, atau level yang lebih dalam.

Lintasan pembersihan Trochoidal pada 2D dan 3D Adaptive diperiksa terhadap batas engagement. Jika sebuah lintasan pembersihan mengambil lebih dari batas itu, lintasan tersebut dengan sendirinya turun secara bertahap dalam kedalaman, dan lintasan pahat menampilkan peringatan anjuran yang bernama.

Jika **Entry positions (pre-drilled)** aktif, rencana Spiral dapat dimulai pada lubang hasil mengebor yang sudah terbukti dari operasi Drill sebelumnya di setting benda kerja tersebut; lihat [Gerakan masuk pada lubang yang sudah dibor](#pre-drilled-entry).

**Method** memilih Spiral atau Trochoidal. Trochoidal mengikuti jalur tengah (medial) pocket, termasuk cabang paralel di sekitar island, lalu membersihkan sudut-sudutnya. Dengan **Method = Trochoidal**, kontrol tambahan berikut muncul:

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Lintasan | Engagement maksimum | 90 derajat; langkah maju diperketat untuk mempertahankan batas ini |
| Lintasan | Lebar loop | Seluruh ruang yang ada; secara opsional batasi pita yang disapu oleh pusat-pusat loop |
| Lintasan | Gerak kembali | Auto: microlift 0.3 mm jika jarak aman memungkinkan, jika tidak Retract |
| Lintasan | Tinggi microlift | 0.3 mm bila Microlift dipilih |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan balik | Kecepatan pemakanan potong; secara opsional nyatakan kecepatan pemakanan lain |

Engagement maksimum harus di atas 0 dan paling besar 180 derajat. Lebar loop yang dinyatakan harus positif; saluran yang tersedia membatasi lebar sebenarnya. Microlift yang naik melewati ketinggian aman ditolak. Pilih Retract bila gerak kembali harus naik lebih tinggi. Kontrol-kontrol ini tidak berlaku untuk Spiral.

**Pass starts at** (tab Passes) menentukan tempat setiap level dimulai. Opsinya sama seperti pada 2D Offset:

- **Auto** adalah rencana potong yang selama ini selalu dipakai 2D Adaptive.
- **Outside** dimulai di tepi luar daerah dan bekerja ke arah dalam. Jika daerah itu menjangkau melewati tepi benda kerja dengan ruang untuk gerakan masuk di ruang kosong, rencana adaptive memotong pita tersebut dari ruang kosong ke arah dalam dan berakhir pada dinding komponen. Jika tidak (misalnya containment Outside yang berhenti di tempat pahat menyentuh benda kerja, atau pocket tertutup), Offset rings memotong daerah itu dari tepi luarnya ke arah dalam, dan catatan operasi menyatakannya.
- **Inside** dimulai di tengah pocket tanpa island dan melebar ke luar sampai dindingnya (rencana adaptive). Daerah yang berisi island atau komponen dipotong dengan Offset rings dari dinding island atau dinding komponen ke arah luar, dan catatan menyatakannya.

Metode Trochoidal tidak memiliki urutan ring: metode ini menolak Inside dan Outside.

**Do not touch** (tab Geometry, **Boundaries**): sama seperti 2D Offset, untuk kedua metode. 2D Adaptive merencanakan satu daerah untuk semua level, sehingga daerah terlarangnya mencakup setiap level dari permukaan dasar sampai ketinggian aman. Di samping item terlindung yang lebih rendah daripada bagian atas potongan, operasi ini menyisakan lebih banyak benda kerja daripada 2D Offset, yang menghindar level demi level.

**Penolakan yang umum:** sama seperti Pocket. Dengan **Method = Trochoidal**, **Pass starts at** selain Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Tampak atas lintasan offset konsentris di dalam pocket.](../../../operation-paths.svg#Offset2D)

**Untuk:** roughing pocket dalam ring-ring konsentris dari garis batas ke arah dalam dengan step over tetap. Pilih operasi ini daripada Adaptive bila yang diinginkan adalah pola offset yang merata, bukan beban yang tetap.

**Pemilihan:** sama seperti Pocket. **Pengaturan:** Step over 3, Kedalaman potong 5, Allowance 0, Gerakan masuk Helix radius 1.

Pada profil DXF, 2D Offset menerima pilihan yang sama seperti 2D Pocket.

**Masalah yang diketahui di 0.26.0:** **Inside** dan **Outside** pada 2D Offset dapat menghasilkan potongan linear yang menanjak/menurun miring (ramp) serta pengangkatan pahat, bukan ring-ring level yang dimaksudkan. Periksa lintasan ini sebelum melakukan post; gunakan **Auto** jika hal ini memengaruhi pekerjaan. Catatan rilis ini berlaku sampai build yang berisi perbaikannya dirilis.

**Pass starts at** (tab Passes) menentukan tempat setiap level dimulai:

- **Auto** memotong ring-ring pocket tertutup dari tengah daerah ke arah luar. Inilah urutan potong yang selama ini selalu dipakai 2D Offset. Di sekeliling komponen, **Auto** memilih Inside atau Outside (lihat di bawah).
- **Outside** dimulai di tepi luar daerah dan bekerja ke arah dalam. Setiap ring masuk sejauh satu step over dari ring sebelumnya. Dinding komponen dikerjakan paling akhir. Dengan containment Outside, tepi luarnya adalah tepi benda kerja: setiap level dimulai di luar benda kerja dan berakhir pada dinding komponen. Gunakan opsi ini untuk mencegah alur selebar penuh pahat pada benda kerja.
- **Inside** dimulai pada dinding komponen atau dinding island dan bekerja ke arah luar. Setiap ring mengikuti dinding-dinding tersebut, dan tepi luar dikerjakan paling akhir.
- Di tempat ring-ring offset dari dua lobus bergabung, ring-ring tersebut tidak lagi memotong lintasan selebar penuh pada pertemuan itu.
- Beberapa potongan masih mengambil lebar penuh pahat. Lintasan pahat kemudian menampilkan peringatan **Pass start** yang menyebutkan kasusnya:
  - **Outside** pada pocket tertutup: ring pertama berjalan di sepanjang dinding pocket.
  - **Inside** pada containment Outside: ring pertama berjalan di sepanjang dinding komponen.
  - **Inside** di sekeliling island: ring pertama berjalan di sepanjang dinding island.
  - Tempat yang lebih sempit daripada pahat ditambah satu step over, atau benda kerja yang tidak terjangkau oleh tepi awal.
- Bahan di dalam lubang (lubang pada boss berongga, benda kerja di dalam komponen berbentuk cincin) dimulai dari tepinya sendiri. Dengan **Inside**, tidak ada lubang untuk memulai, sehingga bahan itu dipotong dari tengah ke arah luar, seperti cara **Auto** memotongnya, dan sebuah catatan menyatakannya.
- Jika ring-ring dari sisi awal akan meninggalkan bahan yang tidak terpotong, daerah itu dipotong dalam urutan **Auto** sebagai gantinya, dan peringatan **Pass start** menyatakan seberapa luas daerah yang akan ditinggalkan oleh ring-ring tersebut.

Jika daerah mengelilingi sebuah komponen (containment Outside), Auto, Inside, dan Outside memotong ring yang sama. Ring-ring tersebut adalah offset dari komponen, yang dipangkas sebatas daerah yang dapat dijangkau pusat pahat. Di tempat ring dari dua sisi komponen bergabung, ring pengisi dengan langkah lebih kecil memotong pita di antaranya. Pilihan ini hanya mengubah sisi awal dan urutan ring:

- **Inside** lebih dulu memotong dinding komponen dan bekerja ke arah luar.
- **Outside** memotong ring yang sama dalam urutan terbalik. Tepi luar dikerjakan pertama dan dinding komponen terakhir. Tidak ada ring yang berhenti pada dinding komponen.
- **Auto** memilih Outside bila benda kerja diketahui dan tepi luar daerah berada di ruang kosong di seluruh kelilingnya. Dalam setiap kasus lain, Auto memilih Inside.

Setiap potongan selebar penuh pahat disebutkan pada lintasan. Baca catatan ini sebelum Anda melakukan post.

**Start** dan **Exit** (grup Entry and exit) menentukan tempat setiap level masuk dan keluar. Klik **Type X Y** dan ketik X dan Y model, atau klik **Pick start** atau **Pick exit** lalu klik viewport.

- Ring pertama setiap level dimulai pada titiknya yang terdekat dengan titik awal. Plunge, heliks, atau ramp turun di sana. Gerakan masuk Arc turun di ruang kosong di luar benda kerja, dan busurnya bertemu ring di sana. **Pass starts at** memilih ring mana yang pertama.
- Ring terakhir setiap level terus berjalan sampai titiknya yang terdekat dengan titik keluar, dan pahat terangkat di sana.
- Sebuah titik boleh berjarak sampai 1.5 kali diameter pahat dari ringnya. Titik yang lebih jauh, atau gerakan masuk yang tidak muat di sana, ditolak dengan pesan yang menyebut namanya. Titik tersebut tidak dipindahkan.
- 2D Offset yang dimiringkan (3+2) tidak menerima titik-titik ini.

**Approach distance** (tab **Lead in / Lead out**, grup **Approach**) berlaku bila **Pass starts at** adalah **Inside** atau **Outside**. Ini adalah jarak di luar tepi benda kerja tempat pahat turun ke kedalaman potong, di ruang kosong, sebelum bergerak masuk ke potongan pertama. Nilai default adalah 2 mm, dan nol diperbolehkan. Baris ini disembunyikan untuk Auto. 2D Pocket dan 2D Adaptive memiliki baris yang sama. Satu kali pengeditan adalah satu langkah undo, dan file proyek menyimpan nilainya. Agen mengaturnya sebagai `links.approach.approach_distance` dengan `edit_operation` atau `add_operation`. Nilai negatif ditolak dengan pesan yang menyebut namanya: "the approach distance outside the stock must be zero or a positive length in mm".

**Gerakan penghubung ring di dalam bidang dan pengangkatan bernama:** untuk lintasan ring Waterline dan Offset rings mengelilingi komponen (pada 2D Offset, 2D Pocket, dan fallback ring 2D Adaptive) dengan **Pass starts at** diatur ke **Inside**, **Outside**, atau **Auto**, ring tetap berada di kedalaman dan terhubung di bidang potong. Pada **Inside** dan **Outside**, di tempat tepi benda kerja berada dekat dinding komponen yang melengkung, CamCraft membaca dinding komponen sebagai satu dinding (menggunakan toleransi garis batas 10 um yang mencakup perbedaan akibat perataan busur di kedua sisi) alih-alih memecahnya menjadi ruas-ruas dinding yang sangat kecil; ini menghindari pengangkatan melintasi komponen ke ruas-ruas yang sangat kecil dan pemakanan tegak lurus (plunge) ke bahan di sana. CamCraft membuktikan salah satu dari dua hal: tali busur lurus dengan kecepatan pemakanan yang melewati ruang bebas tanpa bahan atau bahan yang sudah dipotong, atau penelusuran sepanjang tepi area dalam batas **Max stay-down distance** yang tidak memotong selebar penuh pahat. Pahat hanya diangkat jika tidak ada gerakan penghubung di dalam bidang yang dapat dibuktikan, mengikuti **Lead in / Lead out > Linking > Between passes**: pahat diangkat ke ketinggian clearance jika **Between passes** adalah **Clearance plane**, atau ke bidang penarikan jika **Between passes** adalah **Retract plane** atau **Keep down**. Pengangkatan dikelompokkan menurut alasan dan bidang. Setiap kelompok menambahkan satu catatan yang menyebutkan bidang (`the tool lifted to the clearance height` atau `the tool lifted to the retract plane`), jumlah pengangkatan, posisi pengangkatan pertama, dan alasannya (keluar dari area bebas, menabrak fixture Do not touch, melintasi potongan yang direncanakan, memotong benda kerja yang belum terpotong selebar penuh pahat, melebihi jarak maksimum pahat tetap di kedalaman, atau tidak ada area yang tersertifikasi). Pocket tertutup, baris Zigzag, dan spiral Adaptive tetap memakai gerakan penghubung seperti sebelumnya.

**Gerakan masuk Arc di ruang bebas:** pada lintasan ring mengelilingi komponen dengan **Pass starts at** diatur ke **Inside** atau **Outside** (atau **Auto** setelah ditentukan), memilih **Entry > Type = Arc** memberikan gerakan masuk **Arc** yang turun tegak lurus di ruang bebas tanpa bahan, di luar kotak benda kerja sejauh radius pahat ditambah **Approach distance**, bergerak dengan kecepatan pemakanan turun ke kedalaman potong, lalu bergerak di bidang potong menuju ring pertama dengan busur G17 yang tangen. **Arc radius** secara bawaan sama dengan diameter pahat (`Auto`) dan **Arc sweep** secara bawaan 90 derajat (`Auto`, hingga 90 derajat); jika radius nominal tidak muat, CamCraft mencoba hingga empat kali pembagian dua berturut-turut dan menambahkan catatan jika memakai radius yang lebih kecil. Radius nominal dan keempat radius yang lebih kecil ini menghasilkan paling banyak lima percobaan. Jika tidak ada gerakan masuk dari ruang bebas yang muat pada **Outside** dengan **Arc**, pembuatan lintasan menolak dengan pesan yang menyebut masalahnya (`entry refused: no air room for an Outside entry...`) alih-alih beralih ke heliks atau ramp; pada gerakan masuk ulang setelah pengangkatan ke atas bahan, CamCraft lebih dulu mencoba lead dari ruang bebas, lalu turun tegak lurus ke dasar yang sudah dipotong pada kedalaman tersebut, dan menolak dengan pesan yang menyebut masalahnya jika keduanya tidak muat. Ruang bebas adalah ruang di luar seluruh siluet benda kerja dilihat sepanjang sumbu pahat, sehingga flens tipis pada benda kerja model ikut diperhitungkan: 2D Offset, dan 2D Adaptive yang beralih ke ringnya, tidak pernah turun menembus flens tersebut. Jika tidak ada lead dari ruang bebas yang dapat mencapai komponen melewati flens, level tersebut ditolak dengan pesan yang menyebut masalahnya ("no air room for an Outside entry"). Flens di satu sisi yang lebih lebar daripada bodi ditolak untuk **Outside**, dan 2D Offset pada **Auto** di dekat flens seperti itu juga menolak, tanpa beralih ke Inside. Pada **Inside** dengan **Arc**, jika tidak ada gerakan masuk dari ruang bebas yang muat, CamCraft memakai pengganti Helix atau Ramp yang disebutkan namanya (peringatan yang bersifat saran `entry_stand_in`) atau menolak dengan pesan yang menyebut masalahnya jika keduanya tidak muat.

**Peringatan plunge pengganti:** pada 2D Pocket dan urutan level datar lainnya, jika gerakan masuk yang dipilih (heliks, ramp, atau busur) tidak muat pada suatu level, pemakanan tegak lurus (plunge) aksial dengan kecepatan pemakanan plunge menggantikannya. Operasi tersebut kemudian membawa satu peringatan yang bersifat saran (`stand_in_dive` melalui MCP) yang menghitung jumlah level dan menyebutkan gerakan pertama; catatan lintasan pahat menyebutkan di mana setiap plunge turun. Sebelumnya, hanya catatan yang menyatakannya. Post tidak ditahan, karena potongan tetap diverifikasi. Gunakan radius heliks, sudut ramp, atau radius busur yang lebih kecil, atau area yang lebih lebar, agar gerakan masuk yang dipilih muat, dan gunakan pahat yang dapat melakukan potong plunge jika Anda tetap memakai pengganti tersebut.

**Peralihan otomatis ke Arc pada 2D Offset:** mengubah **Pass starts at** dari **Auto** ke **Inside** atau **Outside** saat **Entry > Type** masih pada nilai bawaan **Helix** akan mengalihkan **Entry** ke **Arc** secara otomatis ketika Anda memilih **Apply** atau **Generate** (satu langkah Undo memulihkan **Auto** dan **Helix** sekaligus). Peralihan yang sama berlaku pada MCP `add_operation` dan `edit_operation` jika `"entry"` tidak disertakan. CamCraft mempertahankan gerakan masuk pilihan Anda jika `"entry"` diatur secara eksplisit dalam panggilan MCP yang sama, jika resep potong diterapkan, jika **Plunge** atau **Ramp** sudah dipilih, jika Anda beralih kembali ke **Auto**, atau jika Anda memilih **Helix** lagi setelah berpindah ke **Inside** atau **Outside**.

**Gerakan masuk Helix, Ramp, atau Plunge yang eksplisit:** keempat jenis gerakan masuk (**Plunge**, **Ramp**, **Helix**, dan **Arc**) tetap dapat dipilih pada **Lead in / Lead out > Entry > Type**. Jika **Pass starts at** adalah **Inside** atau **Outside** dan Anda mempertahankan **Helix**, **Ramp**, atau **Plunge**, CamCraft menjalankan gerakan masuk yang dipilih apa adanya (tidak ada fallback otomatis ke ramp buntu), menampilkan rekomendasi Arc tepat di bawah **Type** pada halaman **Lead in / Lead out** milik **2D Offset**, dan memunculkan satu peringatan yang bersifat saran dan tidak memblokir saat pembuatan lintasan (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Post tidak ditahan karena peringatan saran ini setelah potongan diverifikasi.

**Do not touch** (tab Geometry, **Boundaries**): pilih muka atau rantai tepi yang akan dilindungi dari setiap potongan, plunge, ramp, heliks, gerakan penghubung dengan pahat tetap di kedalaman, dan gerakan cepat, untuk seluruh rakitan pahat (mata sayat, shank, dan pemegang pahat). **Clearance** menetapkan jarak bebas 3D tambahan selain **Stock to leave**. Muka dan tepi yang dilindungi tetap disorot di viewport selama operasi tersebut dipilih.

**Perubahan file yang tidak kompatibel mundur:** operasi yang dilindungi memerlukan format proyek versi 73. Build lama yang hanya mendukung versi 72 atau lebih rendah menolak file yang lebih baru. Build tersebut tidak dapat membukanya lalu mengabaikan perlindungannya. Proyek lama dimuat tanpa pilihan yang dilindungi. Simpan salinan lama jika Anda harus kembali ke build lama.

**Penolakan umum:** seperti Pocket; memilih item yang sudah ada dalam pilihan pemesinan operasi atau Include boundary; atau tidak menyisakan ruang potong yang aman di sekitar item yang dilindungi.

## Slot

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Tampak atas lintasan lurus di antara titik-titik ujung alur.](../../../operation-paths.svg#Slot)

**Kegunaan:** alur lurus dengan lebar tertentu di antara dua titik. Alur diketikkan atau diisi awal dari geometri alur yang sesuai yang dipilih; **Detect pockets / slots** dapat membuat alur di sepanjang garis tengah alur yang dikenali.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometri | Lebar alur | 4 |
| Geometri | Perpanjang melewati A / Perpanjang melewati B | 0 / 0 |
| Geometri | Radius dasar | 0 (dasar rata) |
| Lintasan | Step over / Allowance | 3 / 0 |
| Lintasan | Lintasan dimulai di | Auto (tetap) |
| Heights | Kedalaman potong | 5 |
| Lead in / Lead out | Gerakan masuk | Plunge, radius heliks 1 |

Slot memotong satu lintasan menerus pada setiap kedalaman. Lintasan mengikuti garis tengah jika lebar potong sama dengan diameter pahat. Potongan yang lebih lebar menyambungkan baris-baris lintasan dan diakhiri dengan satu putaran di sepanjang dinding.

**Garis tengah melengkung dari profil DXF.** Pilih satu rantai terbuka yang terdiri dari garis dan busur tangen. Ujung-ujung alur diisi awal dari ujung rantai, dan lebar yang diketik tetap berlaku. Slot dan Trochoidal slot mengikuti rantai tersebut, dan area pemesinan adalah kanal yang disapu oleh lebar di sepanjang rantai. Hal berikut ditolak dengan pesan yang menyebut masalahnya: sudut tajam pada rantai ("the picked centerline has a sharp corner"), busur yang lebih sempit daripada setengah lebar alur ("the picked centerline bends at a radius of ..."), dan alur yang lebih sempit daripada pahat. Pada garis tengah melengkung, perpanjangan ujung, dasar bulat, pemilihan titik awal atau keluar, gerakan masuk pada lubang yang sudah dibor, dan belokan busur di ujung baris belum tersedia. Pada tekukan, Trochoidal slot dapat menolak loop yang mengisi seluruh kanal ("the centre line turns too tightly for loops this wide"): atur lebar loop sedikit di bawah lebar kanal.

Pada **Passes**, aktifkan **Arc turns at row ends** untuk membulatkan sudut di tempat baris-baris alur bersambung. **Arc radius = tool radius** adalah pengaturan otomatis. Hapus centangnya untuk memasukkan **Arc radius**. Alur dengan satu baris tidak memiliki belokan untuk dibulatkan. Pada alur yang lebih lebar, baca catatan lintasan untuk mengetahui bahan yang tertinggal akibat pembulatan.

Pada Face, 2D Contour, dan Slot, belokan busur secara bawaan nonaktif. Radius yang ditentukan secara eksplisit harus minimal 0.01 mm dan paling besar sama dengan radius pahat.

Kolom isian A dan B berada di bagian **Manual** tersendiri pada tab Geometry; Lebar alur dan baris perpanjangan berada di luarnya. Selama tab Geometry terbuka pada operasi tersebut, tanpa ada yang dipilih dan Properties terlihat, viewport menandai A dan B dengan tanda silang dan menggambar garis di antara keduanya. Tanda-tanda itu mengikuti setiap pengeditan sebelum Anda memilih Apply. Tanda tersebut hanya untuk tampilan; pengeditan yang diterapkan adalah perubahan parameter yang dapat dibatalkan dengan undo.

**Pemeriksaan lebar dan sisa bahan saat pengeditan:** mengubah **Slot width**, **Stock to leave**, atau **Floor radius** akan memeriksa kesesuaian pahat saat Anda menerapkan pengeditan (di aplikasi pada **Apply** dan melalui MCP `edit_operation`), dan membiarkan dokumen tidak berubah jika pahat tidak muat. Ruang yang tersedia adalah `width - 2 * stock_to_leave`; potongan garis tengah selebar penuh dengan diameter pahat sama dengan ruang tersebut diperbolehkan, dan pahat yang lebih lebar ditolak dengan pesan yang menyebutnya (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, atau `no tool fits - make the stock to leave smaller` jika `width - 2 * stock_to_leave <= 0`). Mengedit kolom lain yang tidak terkait, seperti kecepatan pemakanan atau ketinggian, pada alur sempit yang sudah ada tetap berhasil sehingga operasi lama tetap dapat diedit.

**Penolakan umum:** "slot is narrower than the tool" (alur lebih sempit daripada pahat); "slot width must be positive" (lebar alur harus positif); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (lebar pahat adalah ... dan lebar alur adalah ...: pilih pahat berukuran paling besar ...).

**Floor radius** menghasilkan alur berdasar bulat (alur radius), yang dipotong dengan end mill berujung bola. Nol berarti permukaan dasar rata. Bottom Z adalah titik terendah dasar bulat: ujung bola mencapainya pada garis tengah, dan pusat bola berada satu radius bola di atasnya. Radius dasar yang sama dengan radius bola menghasilkan satu lintasan sepanjang garis tengah pada setiap kedalaman. Radius dasar yang lebih besar menghasilkan baris-baris yang jaraknya tidak lebih dari **Stepover**. Satu baris selalu berada pada garis tengah, dan baris-baris di kedua sisinya saling mencerminkan. Setiap baris dipotong sampai kedalaman tempat bola menyentuh dasar, dan pahat naik ke ketinggian clearance di antara baris. Step over yang lebih kecil meninggalkan tonjolan sisa yang lebih rendah pada dasar. **Stock to leave** tetap ada pada dinding dan pada dasar bulat, diukur tegak lurus terhadap dasar.

Di kedua ujungnya, setiap baris berjalan pada kedalaman penuhnya sampai ke dinding ujung yang bulat. Karena itu penampang bulat berlanjut sampai ke dinding ujung: ujung dasarnya bukan bentuk putar (bola). Gunakan operasi 3D jika komponen memerlukan ujung berbentuk bola.

Yang berikut ditolak, dengan pesan yang menyebutkan namanya: end mill berujung bola pada dasar rata (sudut-sudut dasar tetap tidak terpotong), end mill datar atau bull-nose pada dasar bulat, radius dasar yang lebih kecil daripada radius bola, radius dasar yang lebih kecil daripada setengah lebar alur, dan alur yang terlalu dangkal untuk dasar bulatnya.

Jika **Entry positions (pre-drilled)** aktif, operasi Slot melakukan plunge ke dalam lubang yang dibuktikan terbuka oleh operasi mengebor (Drill) yang mendahuluinya dalam setting benda kerja yang sama; jika tidak, metode Entry yang Anda minta tetap berlaku, dan sebuah catatan menjelaskan alasannya. Lihat [Gerakan masuk yang dibor lebih dulu](#pre-drilled-entry).

**Extend past A** dan **Extend past B** menjalankan lintasan melewati masing-masing ujung, searah panjang alur. Nilainya harus berhingga dan tidak negatif. Perpanjangan tetap menjalani pemeriksaan komponen. Perpanjangan yang masuk ke bahan yang harus dipertahankan menghalangi posting.

## Slot trokoidal

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Tampak atas putaran-putaran yang saling tumpang tindih dan bergerak maju sepanjang alur.](../../../operation-paths.svg#TrochoidalSlot)

**Kegunaan:** alur yang lebih lebar daripada pahat, dibersihkan dengan lintasan-lintasan putaran kecil yang menjaga bidang kontak pahat tetap rendah. Pilih operasi ini daripada Slot pada bahan keras atau jika pemotongan alur selebar penuh akan membebani pahat secara berlebihan.

**Geometry:** diketikkan seperti pada Slot.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | A / B | (-20, 0) / (20, 0) |
| Geometri | Lebar alur | 16 |
| Geometri | Lebar loop | Seluruh ruang (lebar alur dikurangi pahat) |
| Heights | Kedalaman potong | 5 |
| Lintasan | Langkah maju | 1 |
| Lintasan | Engagement maksimum | 90 deg |
| Lintasan | Gerak kembali | Microlift, tinggi 0.3 (atau Retract) |
| Lintasan | Radius penghalusan | 1 |
| Lintasan | Lintasan dimulai di | Auto (tetap) |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan balik | 2 x kecepatan pemakanan potong |

Pada setiap kedalaman, pahat membuka lubang masuk dan melakukan pemotongan putaran-putaran yang saling tumpang tindih sepanjang alur. Gerakan kembali Microlift menelusuri ulang busur yang baru saja dipotong pada Z yang sedikit lebih tinggi. Pemotongan maju dalam urutan ini sehingga setiap putaran dimulai dari bahan yang sudah dibersihkan oleh pemotongan sebelumnya.

**Langkah maju terpanjang.** Di antara dua putaran tersisa tonjolan sisa kecil pada dinding, dan celah dari lubang masuk ke putaran pertama lebih lebar lagi: pada kanal yang lebar, celah itu lebih lebar daripada satu radius pahat. Operasi ini menolak langkah maju yang tonjolan sisanya lebih tinggi daripada 6.7 % diameter pahat (0.67 mm untuk pahat 10 mm) dan menyebutkan langkah terpanjang yang cocok. Langkah sebesar satu radius pahat cocok untuk kanal sempit; kanal lebar memerlukan langkah yang lebih pendek, dan pada kanal yang sangat lebar tidak ada langkah maju yang cocok - pesan penolakan menyebutkan pahat yang lebih besar, atau Pocket atau Adaptive. Batas bawaan bidang kontak sebesar 90 derajat memperpendek langkah yang lebih panjang. Sebuah catatan menyebutkan tonjolan sisa jika kontur finishing layak dilakukan.

**Penolakan yang umum:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanal terlalu sempit bagi pahat untuk berputar di dalamnya - lakukan pemotongan sebagai Slot biasa); "a loop width of ... leaves the channel" (lebar putaran keluar dari kanal); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (langkah maju meninggalkan jalur-jalur yang tidak dapat dijangkau pahat; aturan tonjolan sisa hanya berlaku sampai panjang langkah tertentu untuk pahat dan kanal ini; pada kanal yang sangat lebar tidak ada langkah maju yang berlaku - pahat yang lebih besar, atau Pocket atau Adaptive, dapat melakukan pemotongannya); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (microlift akan membuat gerakan kembali dengan asutan berada di atas bidang clearance; gunakan gerakan kembali Retract untuk melompat lebih tinggi).

<a id="slot-undercut"></a>

## Slot Undercut

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Gambar potongan pisau yang turun di luar dinding, bergerak dengan asutan ke samping di bawah atap, lalu keluar kembali.](../../../operation-paths.svg#SlotUndercut)

**Kegunaan:** bagian alur pada komponen yang lebih lebar di bawah daripada di mulutnya: alur T, keyseat, dovetail, alur undercut bulat. Kepala pisau lebih lebar daripada lehernya, sehingga pisau tidak dapat turun ke dalam alur dari atas. Pisau turun di luar dinding, bergerak dengan asutan ke samping masuk ke alur pada kedalaman kerja, melakukan pemotongan semua lintasan di sana, keluar kembali dengan asutan melalui jalan yang sama, dan baru setelah itu naik.

**Pahat:** pisau T-slot, keyseat, dovetail, atau lollipop. Dalam tool library, diameter adalah diameter kepala, flute length adalah tinggi kepala, serta diameter dan panjang shank adalah milik leher. Sudut ujung dovetail adalah sudut antara muka bawahnya dan sisi sampingnya (60 untuk dovetail 60 derajat). Flute length lollipop adalah posisi tempat leher meninggalkan bola.

**Geometry:** diketikkan. A dan B adalah ujung-ujung garis tengah alur. Bulge 0 berarti alur lurus; nilai lain membuat garis tengah menjadi busur dari A ke B (tangen dari seperempat sudutnya, positif berlawanan arah jarum jam).

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | A / B | (-20, 0) / (20, 0) |
| Geometri | Bulge | 0 (lurus) |
| Geometri | Lebar undercut | 20 |
| Geometri | Jarak run-in gerakan masuk | 15 |
| Geometri | Lebar alur leher | 0 (tidak ada apa pun di atas leher) |
| Heights | Bottom Z | dasar undercut (ujung pisau) |
| Lintasan | Step over | 3 |

Lebar undercut diukur pada titik terlebar pisau: tepi luar pisau T-slot atau keyseat, sudut ujung dovetail, ekuator lollipop. Lintasan pertama berjalan pada garis tengah. Setiap pasang lintasan sesudahnya memperlebar undercut sebesar step over.

**Step over terlebar.** Slot Undercut menolak step over yang menyisakan jalur yang tidak terpotong di antara dua lintasan. Pisau T-slot atau keyseat membersihkan selebar bagian datar di dasarnya: diameter kepalanya dikurangi dua radius sudut, sehingga pisau 10 mm dengan radius sudut 1 mm menerima paling besar 8 mm. Dovetail membersihkan selebar ujung sempit kepalanya: dovetail 20 mm, 60 derajat, dengan kepala setinggi 5 mm menerima paling besar 14.226 mm. Lollipop menerima paling besar sebesar diameter bolanya; bola menyisakan punggungan di dasar, dan sebuah catatan menyebutkannya jika punggungan itu tinggi. Slot yang terlalu sempit untuk menyisakan jalur menerima step over berapa pun.

Run-in gerakan masuk adalah jarak dari A, mundur sepanjang garis alur, sampai ke titik tempat pisau turun dan naik. Letakkan titik itu di luar benda kerja, atau di dalam pocket yang sudah dipotong oleh operasi sebelumnya.

Lakukan pemotongan alur untuk leher terlebih dahulu, dengan operasi Slot, lalu masukkan lebarnya sebagai lebar alur leher. Dovetail atau keyseat yang terbuka di atas tidak memerlukan alur leher.

**Pemeriksaan yang menahan post:** gerakan Z saat ada bahan di dalam atau di atas kepala pisau ("moves the undercut cutter in Z with material in or over its head", artinya menggerakkan pisau undercut dalam arah Z dengan bahan di dalam atau di atas kepalanya); leher atau pemegang pahat berada di dalam bahan di atas kepala ("shank/ holder ... collides with the uncut stock", artinya shank atau pemegang pahat bertabrakan dengan benda kerja yang belum terpotong), yang terjadi jika alur leher tidak ada atau terlalu sempit; kepala atau leher berada di dalam komponen.

**Penolakan yang umum:** "entry slot ... mm is too narrow for the ... mm cutter neck" (alur masuk terlalu sempit untuk leher pisau); "undercut width ... mm is narrower than the ... mm cutter head" (lebar undercut lebih sempit daripada kepala pisau); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (step over menyisakan jalur yang tidak terjangkau pahat); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Slot Undercut melakukan pemotongan dengan pisau T-slot, keyseat, dovetail, atau lollipop).

**Simulasi:** tampilan benda kerja membuang bahan sesuai dengan bentuk kepala dan leher yang sebenarnya, sehingga undercut terlihat di bawah atapnya. Pemeriksaan program yang berjalan sebelum post membaca benda kerja dari atas dan membiarkan benda kerja pada undercut seperti semula; sebagai gantinya, pemeriksaan di atas yang menilai undercut.

## Trace

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Tampak atas jalur garis tengah yang mengikuti rantai yang dipilih.](../../../operation-paths.svg#Trace)

**Kegunaan:** menjalankan pusat pahat tepat sepanjang tepi yang dipilih pada suatu kedalaman: alur, garis gores, pemotongan sepanjang rantai. Tidak ada offset pahat yang diterapkan, sehingga pahat frais apa pun atau pahat tirus dapat digunakan.

**Pilihan:** rantai tepi, terbuka atau tertutup. **Pengaturan:** Top Z, Bottom Z, dan kedalaman pemakanan (Stepdown) 5 pada Heights, asutan pada Feeds. Operasi ini tidak memiliki tab Passes. **Penolakan yang umum:** "empty trace region" (daerah trace kosong) jika tidak ada yang dapat digunakan yang dipilih.

Untuk menandai benda kerja tanpa komponen 3D, tempatkan sketsa pada benda kerja lalu pilih profil, rantai satu per satu, atau sebuah layer. Trace dan Engrave mengikuti rantai terbuka dan tertutup serta mempertahankan busur lingkaran. Pahat naik di antara goresan yang terpisah. Verifikasi memeriksa tanda terhadap benda kerja dan dapat menghalangi posting jika pemotongan tidak aman.

**Do not touch** pada **Geometry > Boundary > Boundaries** melindungi muka model atau rantai tepi. Pilih **Pick protected**, selesaikan pemilihan, lalu tekan **Apply**. Trace membagi jalur pemotongan di sekitar item yang dilindungi dan memeriksa gerakan masuk, gerakan naik, dan gerakan cepat penghubung terhadap seluruh rakitan pahat. **Clearance** menambah jarak bebas; pemotongan yang terhalang sepenuhnya ditolak dengan pesan yang menyebutkan namanya. Pesan penolakan menyebutkan setiap item terlindungi yang bersentuhan dengan pahat, bukan hanya yang pertama, sehingga Anda dapat memperbaiki semuanya sekaligus. Jangan memasukkan item yang sama ke dalam pilihan pemesinan dan pilihan terlindungi.

Trace menerima **Start point** dan **Exit point**, yang diketik dalam X dan Y model (baris yang sama seperti pada kontur 2D) atau diatur melalui MCP `edit_operation`. Loop yang terdekat dengan titik awal ditelusuri lebih dulu, mulai dari tempat titik tersebut bertemu loop; loop yang terdekat dengan titik keluar ditelusuri paling akhir, dan berhenti di tempat titik keluar bertemu loop tersebut. Pilihan titik hanya memindahkan titik mulai loop tertutup dan urutan loop, sehingga hasil pemotongannya sama seperti tanpa pilihan titik. Pilihan titik ditolak dengan pesan yang menyebut namanya jika berada di luar jangkauan (lebih dari 1.5 diameter pahat dari sebuah loop), jika jaraknya sama dari dua tempat, jika satu loop tertutup tidak dapat memuat titik awal dan titik keluar sekaligus, serta pada Trace miring atau Trace yang dipilih dari sketsa.

## Engrave

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Tampak atas lintasan gravir yang mengikuti garis tengah penandaan.](../../../operation-paths.svg#Engrave)

**Untuk:** gerakan mengikuti garis tengah yang sama seperti Trace, dinamai untuk menggravir teks dan tanda dengan V-bit. Pilih Engrave jika pekerjaannya adalah penandaan, dan Trace jika pekerjaannya adalah alur fungsional; lintasannya sama.

**Pilihan dan pengaturan:** sama seperti Trace.

**Do not touch** pada **Geometry > Boundary > Boundaries** juga berlaku untuk Engrave. Pilih muka model atau rantai tepi yang dilindungi dan atur **Clearance** seperti pada Trace. Lintasan menyisakan celah di sekelilingnya dan menjaga mata potong, tangkai, dan pemegang pahat tetap bebas darinya, termasuk pada gerakan masuk, gerakan angkat, dan gerakan cepat penghubung. Pemotongan yang tidak memiliki ruang aman ditolak. Pilih **Apply** untuk menerapkan pilihan.

Engrave menerima **Start point** dan **Exit point** seperti pada Trace, dengan jangkauan yang sama sebesar 1.5 diameter pahat dan penolakan yang sama: loop yang terdekat dengan titik awal dipotong lebih dulu, mulai dari tempat titik tersebut bertemu loop, dan loop yang terdekat dengan titik keluar dipotong paling akhir. Pilihan titik yang digunakan bersama item **Do not touch**, pada Engrave dari goresan sketsa, atau pada Engrave miring (3+2) ditolak dengan pesan yang menyebut namanya, bukan diabaikan. Tanpa pilihan titik, lintasan tidak berubah.

<a id="typed-text"></a>

### Teks yang diketik

Untuk menggravir nomor komponen atau label, ketik teksnya pada halaman Engrave. Pada daftar **Source**, pilih **New text…**. Sebuah formulir terbuka di bawah baris Source: teks, tinggi huruf kapital, jarak antarhuruf, X dan Y benda kerja, serta sudut. **Pick on stock** mengisi X dan Y dari sebuah titik pada bagian atas benda kerja. **Engrave this text** menempatkan teks sebagai profil pada bagian atas benda kerja dan menjadikannya Source untuk operasi ini, dalam satu langkah undo.

Formulir ini menolak masukan yang sama seperti halaman Stock (benda kerja), dan menyebutkan masing-masing: teks kosong, karakter tanpa glif (termasuk huruf kecil), tinggi atau jarak di luar batas, atau tidak ada benda kerja. Teks yang ditolak tetap berada di formulir agar dapat Anda perbaiki.

Dengan teks yang diketik sebagai Source, **Update text** mengubah profil tersebut dalam satu langkah undo. Posisi baru berarti profil dipindahkan; teks, tinggi, atau jarak baru membuat ulang profil dengan nama yang sama. Profil tersebut adalah profil benda kerja biasa: profil itu tercantum di **Stock → Profiles**, dan operasi lain juga dapat menggunakannya. Pembaruan mengubah profil itu untuk setiap operasi yang menggunakannya, dan lintasan pahat operasi-operasi tersebut perlu dibuat ulang. **Close text** menutup formulir; **Edit text** membukanya kembali. Formulir mengetahui nilai-nilai teks yang dibuat dalam sesi ini; setelah proyek dibuka kembali, pilih **New text…** untuk membuat teks baru.

## V-Carve

<!-- catalog:examples:start -->
**Contoh kasus**

Belum ada kasus katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Tampak atas ujung V-bit yang mengikuti garis tengah garis kontur yang dipilih.](../../../operation-paths.svg#VCarve)

**Untuk:** mengukir huruf, logo, dan bentuk tertutup lainnya dengan kerucut V-bit. Ujungnya mengikuti garis tengah setiap garis kontur yang dipilih dan turun sedalam yang sesuai dengan lebar bentuk di tempat itu, sehingga kerucut menyentuh kedua dinding sekaligus. Pilih operasi ini daripada Engrave jika bentuknya memiliki lebar, bukan hanya sebuah goresan.

Garis tengah tersebut adalah **sumbu medial**: pusat-pusat lingkaran yang muat di dalam garis kontur dan menyentuh dindingnya. Radius lokal lingkaran dan sudut apit V-bit menentukan kedalaman ujung di bawah Top Z. Misalnya, V-bit 90 derajat pada goresan lurus selebar 2 mm memerlukan kedalaman sekitar 1 mm (lintasan menyisakan sedikit bahan pada dinding); goresan yang lebih sempit membuat ujung naik mendekati permukaan. **Bottom Z** pada **Heights** membatasi kedalaman tersebut. Jika Bottom Z hanya 0.5 mm di bawah Top Z, goresan ini menyisakan dasar yang tidak dibersihkan, kecuali **Flat clearing** pada **Passes** diaktifkan. Pilih garis kontur tertutup dan sebuah V-bit; penolakan terkait pahat dan tinggi yang belum diisi di bawah ini menyebutkan apa yang harus diperbaiki.

**Pahat:** pisau frais chamfer (V-bit). Sudut ujungnya menentukan kerucut, dan mata potongnya (flute) harus mencakup pemotongan terdalam.

**Pilihan:** garis kontur tertutup. V-bit memotong di bagian dalamnya.

Dengan seluruh model sebagai sumber, V-bit memotong di dalam garis luar yang dimiliki model pada Top Z. Untuk ini, gunakan model yang hanya berisi huruf-hurufnya, dengan setiap lubang pada huruf (seperti pada O) terbuka sampai ke dasar model. Komponen yang huruf-hurufnya terukir di dalamnya, atau yang memiliki muka datar lebih rendah di samping garis luar, ditolak: ukiran akan memotong muka atasnya yang sudah jadi. Sebagai gantinya, pilih tepi-tepi ukiran.

Dengan benda kerja sebagai sumber, V-bit memotong di dalam garis luar benda kerja. Benda kerja yang memuat komponen seperti itu juga ditolak, jika ukiran cukup dalam untuk mencapai komponen. Hal yang sama berlaku untuk komponen dengan muka miring atau muka bulat di atas Bottom. Pesannya menyebutkan komponen tersebut. Untuk mengukir hanya benda kerja di atas komponen, atur Bottom di atas komponen.

Pemilihan pada benda kerja, misalnya muka atasnya, mengikuti aturan yang sama jika area yang dipilih menutupi muka atas komponen seperti itu, juga muka atas komponen terpilih di samping benda kerja. Tepi-tepi ukiran, dan latar di sekeliling huruf timbul, diukir. Atur Bottom ke dasar ukiran, atau ke latar tersebut: Bottom yang lebih dalam ditolak. V-bit juga harus mengikuti dinding ukiran. Jika sebuah dinding lebih landai daripada sisi miring (flank) V-bit, atau jika sebuah muka curam berdiri di dalam ceruk yang dipilih, V-Carve ditolak dan pesannya memberikan kedalaman potong. V-bit dengan sudut lebih lebar dapat mengikuti dinding yang lebih landai. Di tempat dua dinding bertemu pada sudut komponen yang mengarah masuk ke ukiran, keduanya harus lebih curam daripada sisi miring V-bit. Atur Top ke tinggi komponen di samping garis luar yang dipilih: jika komponen di sana lebih tinggi daripada Top, sisi miring V-bit akan memotongnya, dan V-Carve ditolak.

Mesh model, atau mesh komponen di dalam benda kerja, harus menunjukkan sisi mana yang merupakan sisi luar. Bodi dengan facet yang arah winding-nya ke dua arah, atau dengan shell terbuka, ditolak, karena ukiran di dalamnya bisa terlewat. Celah pada mesh yang lebih lebar daripada 0.005 mm membentuk shell terbuka. Model dengan rongga tertutup di atas Bottom juga ditolak. Perbaiki mesh atau ekspor ulang model, atau pilih tepi-tepi ukiran. Hal yang sama berlaku untuk pemilihan pada benda kerja yang menutupi muka atas komponen seperti itu.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Top Z | bagian atas model (kedalaman awal) |
| Heights | Bottom Z | 2 di bawah Top Z (kedalaman maksimum ujung) |
| Heights | Kedalaman potong | 5 |
| Lintasan | Flat clearing | nonaktif |
| Lintasan | Step over dasar | 0.25 (ditampilkan hanya jika flat clearing aktif) |

Di tempat bentuk lebih lebar daripada kerucut pada kedalaman maksimum, ujung berhenti di Bottom Z. Flat clearing kemudian memotong dasar tersebut hingga rata dengan step over dasar; jika tidak aktif, tempat-tempat yang lebar tetap menyisakan bahan yang tidak terjangkau kerucut.

**Step over dasar terlebar.** Flat clearing menolak step over dasar yang dapat menyisakan rib setinggi kedalaman penuh. Batasnya adalah setengah lebar yang dipotong kerucut pada kedalaman maksimum: V-bit 90 derajat sedalam 2 mm menerima paling besar 1.990 mm. Ujung yang tajam menyisakan tonjolan kecil pada setiap step over; sebuah catatan menyebutkannya jika tonjolan itu tinggi.

**Penolakan umum:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve memotong dengan kerucut V-bit, sehingga memerlukan pisau frais chamfer); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (galur pada kerucut kurang panjang untuk kedalaman maksimum V-Carve ini); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (step over dasar menyisakan jalur yang tidak terjangkau pahat); "V-Carve needs Top of Part Z: set the height" (V-Carve memerlukan Z bagian atas komponen: atur tingginya); "this model has a flat floor ... mm under Top beside that outline"; "this model closes a hole of that outline under Top"; "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" atau "that is wound inside-out" (juga rongga tertutup di atas Bottom of Part Z: atur Bottom di atasnya); "the picked recess has a steep finished face that the V-bit cannot follow"; "this part stands over Top of Part Z beside the picked area".

<a id="2d-chamfer"></a>

## 2D Chamfer

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Gambar potongan kerucut pahat chamfer yang menempel di sepanjang muka chamfer.](../../../operation-paths.svg#Chamfer2D)

**Untuk:** menumpulkan tepi atas dengan pisau frais chamfer dalam satu lintasan: kerucut pahat menempel pada muka chamfer. Pilih operasi ini daripada Deburr untuk chamfer dengan lebar yang ditentukan pada tepi 2D.

**Pilihan:** tepi, atau muka yang tepi atasnya akan diberi chamfer. Memerlukan pahat tirus (chamfer) yang kerucutnya sesuai dengan sudut tersebut.

2D Chamfer tegak pada loop tertutup dengan offset ujung nol menerima **Start point** dan **Exit point**, pada halaman operasi dan melalui MCP. Setiap loop tetap dipotong satu putaran penuh sesuai arahnya sendiri, dengan gerakan masuk dan keluar pada titik sambung yang dipilih. Jika kedua pilihan titik berada pada loop yang berbeda, loop awal dipotong lebih dulu dan loop keluar paling akhir. Dua titik sambung terpisah pada satu loop, jalur terbuka atau campuran, masukan sketsa, pahat miring, dan offset ujung ditolak dengan pesan yang menyebut namanya.

Pada setting benda kerja tegak yang memiliki benda kerja, profil DXF yang sudah ditempatkan atau rantai sketsa tertutup yang dipilih dapat menjalankan operasi tanpa model komponen. **Auto** membaca susunan loop di dalam loop pada setiap profil: loop luar adalah tepi boss dan lubang adalah tepi lubang (bore). **Inside** dan **Outside** menggunakan sisi bahan yang ditentukan. Setiap rantai yang dipilih harus tertutup dan tetap memiliki daerah yang tidak kosong pada grid 0.000001 mm. Rantai yang terbuka atau menyusut habis pada grid menyebabkan seluruh pilihan ditolak dengan pesan yang menyebut namanya, bukan hilang tanpa pemberitahuan di samping rantai lain.

Sketsa tidak memberi izin untuk memotong komponen yang dipertahankan. Pemeriksaan kerucut, jangkauan, offset ujung, clearance, dan post yang sudah ada tetap berlaku. Rantai sketsa melingkar menggunakan pencocokan busur XY yang dibatasi toleransi dan dapat menghasilkan G2/G3 saat di-post; sisi lurus tetap linear. Sebelum membuat lintasan apa pun, setiap pasangan yang dipilih diperiksa pada semua offset ujung dan sisi bahan. Rantai yang berimpit, batas hasil sampling yang saling bertentangan, dan rantai di dalam rantai lain yang berbagi tepi ditolak dengan menyebut kedua namanya. Memilih sisi lain tidak membuat pemeriksaan tersebut dapat dihindari; pemeriksaan tetap dilakukan.

Pemeriksaan ini menggunakan garis kontur hasil sampling yang dibulatkan ke grid, bukan hubungan eksak antara kurva aslinya. Batas tersambung yang di suatu tempat benar-benar berada di luar daerah lain, dan di tempat lain masuk ke dalamnya lebih jauh daripada kelonggaran pasangan, akan ditolak, sekalipun pembersihan Boolean menghilangkan area tipis hasil kliping-nya. Pemeriksaan kedalaman perpotongan dan penetrasi ke dalam yang sudah ada juga berlaku. Aritmetika grid terperiksa yang tidak valid atau mengalami overflow ditolak dengan menyebut namanya.

Kelonggaran pasangan menjumlahkan kesalahan tali busur aktual kedua rantai, cadangan untuk aritmetika penempatan, dan 0.000016 mm untuk efek grid. Kesalahan tali busur yang diminta adalah 0.0001 hingga 0.0005 mm, tetapi batas 1,024 (seribu dua puluh empat) langkah dapat membuat kesalahan aktual busur besar menjadi lebih besar. Pada toleransi 0.01, lingkaran R4 yang sama besar memiliki kelonggaran sekitar 0.001012884 mm; lingkaran R200 yang sama besar sekitar 0.001898476 mm. Sebagian persilangan di bawah kelonggaran tetap diterima; tidak semua tumpang tindih ditemukan.

Kondisi bersentuhan dan kondisi sepenuhnya berada di dalam tidak selalu diterima. Secara khusus:

- Lingkaran R4 yang tumpang tindih sebesar 0.0001 mm dapat memiliki sampel yang terpisah dan dapat di-post.
- Bentuk yang digambar di dalam bentuk lain, dengan menyentuhnya atau dengan celah yang sangat kecil, dapat ditolak bila sampling jenis kurva apa pun yang didukung menjadi segmen lurus membuat garis konturnya saling berpotongan sebelum pembulatan ke grid. Pada toleransi 0.01 mm, R4 di `(0,0)` dan R2 di `(1.19994,1.59992)` memiliki celah tergambar 0.0001 mm, tetapi garis kontur hasil sampling keduanya saling berpotongan dan ditolak. Tidak ada janji tentang celah terbesar maupun jaminan bahwa setiap celah yang lebih besar akan berhasil; kurva besar pada batas 1,024 langkah (seribu dua puluh empat) dapat memiliki galat sampling yang lebih besar.
- Sentuhan nyata yang sangat kecil antar tepi lurus dapat dibulatkan menjadi garis batas grid yang berimpit, lalu ditolak.
- Bentuk bersisi lurus **sebagaimana digambar** dapat menyentuh bentuk lain dari dalam atau memiliki celah positif yang lebih kecil daripada grid, lalu setelah dibulatkan sebagian berada di luar. Jika garis kontur tersambung yang sama itu menjangkau ke dalam lebih jauh daripada batas kelonggaran, bentuk tersebut ditolak. Celah kecil yang tergambar dapat hilang; tidak diberikan nilai pasti celah terbesar yang dapat hilang maupun jaminan untuk setiap sentuhan atau bentuk bersarang. Hal ini menyangkut pembulatan ke grid, terpisah dari sampling kurva. Sentuhan yang hanya dari luar, serta bentuk hasil sampling yang tetap berada di dalam setelah pembulatan, tidak menjadi ditolak karena batas pembulatan ini.

Kasus uji pembanding grid untuk dinding lurus, tepi miring yang tetap di dalam, bentuk terpisah, dan bentuk bersarang dapat dibuat lintasannya dan di-post. Kasus uji pembanding busur/dinding miring juga dapat di-post pada toleransi penyambungan bawaan dan 0.00001 mm. Kasus uji pembanding lingkaran yang bersentuhan dari dalam pada sumbu dapat dibuat lintasannya, tetapi temuan yang sudah ada "cross in XY at shared depth" (berpotongan di XY pada kedalaman yang sama) memblokir post-nya. Kemiringan sisi dalam yang tidak tepat pada grid dan sentuhan dalam antar lingkaran pada arah yang tidak terkena sampling ditolak. Ini adalah kasus uji tertentu, bukan janji untuk setiap gambar kerja dengan gambaran umum yang sama. Tinjau penolakan yang disebutkan namanya dan gerakan yang dihasilkan; keberhasilan pembuatan lintasan saja tidak menjamin izin untuk di-post.

Pada offset ujung yang bukan nol, lintasan offset yang tumpang tindih dengan lintasan terpilih di sebelahnya juga ditolak dengan menyebut nama rantainya; pemeriksaan jarak aman yang sudah ada tidak dilonggarkan oleh batas kelonggaran sampling. Uji pita offset yang sudah ada juga memiliki batas grid: tumpang tindih atau celah pita yang lebih kecil daripada grid dapat hilang akibat pembulatan. Untuk dinding di X=0 dan X=2 dengan radius kerucut minimum 1.0000002 mm, tumpang tindih pita ideal sebesar 0.0000004 mm berada di bawah grid tersebut. Pemeriksaan pemilihan yang baru tidak mengubah batas yang sudah ada ini. Biarkan pengaturan **Boundary** pada nilai bawaannya: kerucut chamfer berada pada dinding yang dipilih, sehingga lintasannya tidak dapat di-offset atau dipangkas. Penolakan yang sudah ada ini berlaku sama untuk sumber model maupun sketsa; pilih rantai lain.

Melalui MCP, sebutkan profil sebagai sumber `add_operation`, atau gunakan `list_features` dan `set_operation_geometry` untuk memilih ID rantai atau layernya. Sisi dan arah tetap menjadi parameter operasi. Buat lintasan dan verifikasi sebelum melakukan post. Menyimpan lalu membuka kembali akan mempertahankan rantai terpilih dan lintasannya. Unsur cap (stamp) baru yang khusus untuk Chamfer dari sketsa membuat lintasan yang disimpan oleh build PR sebelumnya menjadi usang, sehingga lintasan lama yang tumpang tindih tidak dapat di-post hanya karena masukannya tidak berubah. Buat ulang lintasan tersebut dengan pemeriksaan pemilihan yang baru. Chamfer dari sketsa juga mencatat sidik (fingerprint) geometri primitif persis dari setiap gambar kerja yang digunakan, satu kali. Mengganti gambar kerja dengan nama yang sama tidak lagi dapat membuat lintasan lama tetap mutakhir hanya karena ID rantainya tidak berubah. Mengedit bagian lain mana pun dari gambar kerja yang sama juga dapat membuat operasi menjadi usang; buat ulang lintasannya. ID rantai yang dipakai untuk pemilihan tetap stabil. Cap (stamp) untuk Chamfer dari model, Deburr, dan operasi lainnya tidak berubah.

Untuk membuat chamfer hanya pada sebagian loop tepi model solid, pilih satu atau beberapa rantai terbuka. Pilihan yang saling tersambung menjadi satu jalur potong. Rantai yang terpisah mendapat jalur potong terpisah. Pahat masuk dan keluar dari setiap jalur potong di sisi yang bebas bahan. Setiap jalur potong memerlukan dinding model pada kedalaman chamfer. Bila **Top of Part Z** berada di atas tepi yang dipilih dan tidak ditemukan dinding pada kedalaman chamfer di bawahnya, jalur potong tersebut sebagai gantinya membaca dinding tepat di bawah tepi yang dipilih, dan kerucut bekerja dari ketinggian tepi itu sendiri. Jalur potong yang tidak memiliki dinding di kedua tempat tersebut ditolak: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (tepi chamfer terbuka yang dipilih tidak memiliki dinding model pada kedalaman chamfer yang diprogram). Biarkan pengaturan **Boundary** yang membentuk area tetap nonaktif untuk rantai terbuka.

**Do not touch** pada tab Geometry melindungi muka model atau rantai tepi dari 2D Chamfer. Pilih **Pick protected**, pilih item-itemnya, lalu tekan **Apply**. **Clearance** menambahkan jarak bebas. Pengaturan Boundary lainnya tetap tidak berlaku. Lintasan kerucut adalah tepi yang dipilih, sehingga lintasan itu tidak digeser atau dipangkas di sekitar item. Setiap potongan, plunge, dan gerakan penghubung diperiksa terhadap seluruh pahat: kerucut, mata potong di atasnya, batang pahat, dan pemegang pahat. Kerucut dibaca sebagai kerucut, bukan sebagai silinder yang melingkupinya. Pada setting benda kerja tegak, gerakan cepat penghubung naik melewati atas item yang dilindungi. Lintasan yang jaraknya ke item masih lebih dekat daripada jarak aman ditolak dengan menyebut nama itemnya (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) dan tidak ada yang di-post. Pilih rantai terbuka untuk membuat chamfer hanya pada tepi yang tetap bebas. Muka dari tepi yang di-chamfer itu sendiri tidak dapat dilindungi: kerucut memotongnya, dan pesan penolakan menyebut namanya.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Lebar chamfer | 0.8 |
| Geometri | Sudut chamfer | 45° |
| Geometri | Sisi | Auto |
| Geometri | Toleransi | 0.01 |

Dasarnya tidak diatur: nilainya mengikuti lebar dan sudut. Operasi ini tidak memiliki tab Passes.

**Penolakan yang umum:** "2D Chamfer rides its face on a cone - it needs a chamfer mill"; "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees"; "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at".

Pada lintasan tertutup dari sumber model, 2D Chamfer menulis busur dengan interpolasi melingkar (G2/G3) di bagian yang pencocokan busurnya tetap berada dalam toleransi.

## Circular

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Tampak atas lintasan konsentris yang mengosongkan pocket bundar.](../../../operation-paths.svg#Circular)

**Kegunaan:** pocket bundar dengan pusat dan radius tertentu, dipotong dalam bentuk cincin, dengan dasar rata atau berkubah (**Vault - dome floor**). Pilih operasi ini daripada Pocket bila lingkaran tersebut berupa dimensi, bukan muka model.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Center X / Center Y | 0 / 0 |
| Geometri | Radius | 25 |
| Geometri | Vault - dasar kubah | nonaktif |
| Lintasan | Step over / Allowance | 3 / 0 |
| Heights | Kedalaman potong | 5 |
| Lead in / Lead out | Gerakan masuk | Plunge, radius heliks 1 |

Circular dengan dasar rata memotong semua cincin pada satu level dalam satu penelusuran pada kedalaman tersebut, dengan satu gerakan masuk untuk setiap level, pada cincin pertama menurut urutan **Pass starts at**. Gerakan penghubung dari satu cincin ke cincin berikutnya adalah asutan radial pada bidang potong, yang dibuktikan aman oleh hukum cincin, sehingga pahat tidak naik lalu masuk lagi pada setiap cincin. Gerakan penghubung yang tidak dapat dibuktikan aman akan mengangkat pahat sebagai gantinya, dan catatan pada lintasan menyebutkan alasannya. Radius cincin dan busur setiap cincin tidak berubah.

Circular dengan dasar rata menerima titik awal dan titik keluar (tab Geometry, atau klik di viewport). Setiap titik dibaca sebagai sinar dari tengah lingkaran; hanya X dan Y-nya yang diperhitungkan. Cincin pertama menurut urutan **Pass starts at** dimulai pada sinar awal, dan setiap cincin berikutnya dimulai pada sinar yang berlawanan. Pada level terakhir, cincin terakhir memotong satu putaran penuh lalu berlanjut, searah pemotongan, sampai sinar keluar. Titik di tengah, di luar lingkaran, atau pada Circular vault, atau pada Circular miring, ditolak dengan menyebut namanya. Bila tidak ada titik yang diatur, lintasan tidak berubah.

Dengan lead out **Perpendicular**, cincin terakhir pada setiap level meninggalkan dinding pada kecepatan pemakanan potong, lurus menuju tengah lingkaran, sebelum pahat diangkat. Cincin yang terlalu kecil untuk gerakan lead tidak memiliki ruang untuk keluar ke samping: di sana pahat bergerak dengan asutan lurus ke atas keluar dari potongannya sendiri, dan lintasan menyatakan hal itu. Bila lead out tidak diatur, lintasan tidak berubah.

Gerakan penghubung yang diangkat turun kembali dengan Ramp atau Helix yang Anda pilih. Bila hal itu tidak memungkinkan, pahat melakukan plunge sebagai gantinya. Jika plunge tersebut memasuki kolom yang belum dibersihkan oleh potongan sebelumnya, lintasan memberi peringatan `EntryStandIn` (dengan menghitung setiap plunge semacam itu), dan catatannya berbunyi "plunged into material at the plunge feed" (menghunjam ke dalam bahan pada kecepatan pemakanan plunge). Peringatan ini bersifat anjuran: post tidak ditahan. Pahat yang tidak dapat memotong di pusat tidak pernah mendapat plunge tersebut; gerakan penghubungnya yang diangkat turun kembali dengan heliks. Pusat yang menyimpang dari grid mikron sebesar sebagian kecil mikron tetap menghubungkan cincin-cincinnya pada bidang seperti pusat lainnya.

Dasar **Vault** tetap memakai urutan cincin demi cincin: setiap cincin memiliki tangga kedalamannya sendiri, dan Circular naik secara vertikal ke bidang **Clearance** yang diatur di **Heights**, melintas di sana, lalu masuk ke cincin berikutnya. Misalnya, dengan Top Z 0 dan Clearance Z 10 mm, perpindahan antar cincin vault melintas pada Z 10 meskipun cincin-cincin tersebut memotong di bawah Z 0. Kondisi "clearance plane below the first cut level" (bidang clearance di bawah level potong pertama) ditolak; naikkan Clearance sebelum membuat lintasan.

**Penolakan yang umum:** "circle radius must be positive" (radius lingkaran harus positif); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (step over harus tetap dalam radius pahat - cincin terakhir dapat menyisakan inti yang tidak terpotong).

## Thread (ulir)

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Tampak gerak heliks pahat mengelilingi ulir dalam.](../../../operation-paths.svg#Thread)

**Kegunaan:** pengefraisan ulir dalam dengan pisau frais ulir heliks. Pilih operasi ini daripada siklus tap untuk ulir besar, bahan keras, atau mesin tanpa spindel yang mendukung rigid tap. Pitch diambil dari pahat.

**Pilihan:** lubang, yang ditemukan dengan **Detect holes**. Pahat: pisau frais ulir (pahat tap yang membawa nilai pitch).

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Bottom Z | dasar masing-masing lubang (penggantian nilai bersifat opsional) |
| Lintasan | Infeed radial per lintasan | 0.1 |
| Feeds (kecepatan pemakanan) | Climb milling | aktif (ulir kanan) |

**Ulir di bawah counterbore** dipotong dari permukaan dasar counterbore ke bawah, di dalam lubang yang lebih sempit di bawahnya. Tiga kasus ditolak dengan pesan yang menyebutkan masalahnya, beserta X Y lubang tersebut: lubang yang tidak menerus tanpa terputus hingga ke permukaan dasar ulir ("thread milling cuts only a bore it can see"); ulir yang menjangkau ke dalam undakan, dengan kedalaman lubang sempit di atas permukaan dasar ulir kurang dari satu pitch; dan undakan yang berada di dalam diameter mayor ulir, sehingga gigi pisau frais ulir akan memotongnya.

**Lubang tembus** diulir sampai sisi keluarnya. Pisau frais bergerak melewati sisi keluar sejauh **Break-through** (tab Heights). Nilai default-nya adalah satu pitch, atau seperempat lead untuk ulir dengan lebih dari 4 start, karena busur lead in naik seperempat lead sebelum ulir dimulai. Jika Anda menyatakan break-through yang lebih pendek daripada kenaikan itu, operasi memiliki catatan yang menyebutkan berapa bagian lubang di sisi keluarnya yang tidak berulir. Pisau frais memerlukan ruang bebas sebesar itu di bawah komponen.

**Penolakan umum:** "thread milling needs at least one hole" (pengefraisan ulir memerlukan sedikitnya satu lubang); "a thread mill needs a positive pitch to time its helix against" (pisau frais ulir memerlukan pitch positif sebagai acuan pewaktuan heliksnya); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (infeed harus berada di antara nol dan kedalaman ulir untuk pitch ini); "the thread at (...) reaches into the step ..." (ulir menjangkau ke dalam undakan); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (undakan di atas ulir berada di dalam diameter mayor ulir).

## Mengebor

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Tampak samping langkah pengeboran aksial dan penarikannya.](../../../operation-paths.svg#Drill)

**Untuk:** mengebor, spot drilling, tapping, dan boring siklus dengan siklus tetap (canned cycle). **Detect holes** mengisi daftar lubang dari model; operasi mengebor (Drill) yang baru masih kosong dan menolak membuat lintasan sampai ada lubang di dalamnya.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Bidang R (kecepatan pemakanan dimulai di sini) (`top_z` di MCP) | puncak model + 2 mm |
| Heights | Bottom Z | permukaan dasar masing-masing lubang; **Override the hole floors** untuk menetapkan satu nilai |
| Lintasan | Siklus | Auto: pahat yang menentukan (tap melakukan tapping, batang boring (boring bar) melakukan boring, mata bor memilih berdasarkan kedalaman di dalam bahan dibandingkan diameternya); atau Spot, Drill, Peck, Tap (rigid), Bore, Back bore, Tap (floating holder), Ream, Fine bore, Deep peck (full retract), Tap (rigid, chip break) |
| Lintasan | Kedalaman peck drilling | Auto (menurut siklus) |
| Lintasan | Waktu tunda di dasar | 0 s |

Pahat: mata bor, tap, atau batang boring (boring bar).

Di MCP (`add_operation`, `edit_operation` dan `list_operation_types`), `top_z` adalah bidang R dari siklus pengeboran: ketinggian tempat gerakan cepat berhenti dan gerakan dengan kecepatan pemakanan dimulai, bukan mulut lubang. Operasi mengebor (Drill) yang baru secara default menetapkan `top_z` pada 2 mm di atas puncak model, sehingga pahat mendekat tanpa menyentuh muka dan tap mendapat jarak awalan (run-in). Jika Anda menetapkan bidang R pada puncak lubang, CamCraft tetap membuat dan mem-post operasi tersebut, serta menambahkan catatan (`R plane on hole top:`) untuk memperingatkan bahwa tidak ada celah pendekatan atau jarak awalan tap.

Auto mengukur kedalaman setiap lubang dari mulutnya, bukan dari bidang R. Ruang kosong antara bidang R dan lubang tidak dihitung. Mata bor memakai siklus Drill (`G81`) hingga kedalaman bahan sebesar satu diameter, Peck pemutus geram (`G73`) hingga empat diameter, dan peck drilling dengan penarikan penuh (`G83`) jika melebihi itu. Pilih **Deep peck (full retract)** untuk mendapatkan `G83` pada lubang mana pun, misalnya pada bahan liat yang membuat geram menumpuk padat.

Pilih **Tap (rigid, chip break)** (`chip_break_tap` di MCP) untuk tap yang harus memutus geramnya di lubang dalam atau pada bahan yang geramnya berserabut. Tap memotong sedalam satu **Peck depth**, mundur keluar dari ulir, lalu melanjutkan pemotongan. Cara ini hanya aman pada kontrol yang menjaga spindel dan kecepatan pemakanan tetap tersinkron selama tap mundur. Karena itu, cara ini tidak pernah dipilih secara otomatis, dan memerlukan kedalaman peck (kedalaman setiap tahap pemotongan tap) yang diisikan: Auto ditolak dengan pesan yang menyebut namanya. Hanya post Fanuc yang menuliskannya, sebagai `Q` pada `G84` setelah `M29 S`, dan hanya jika opsinya **Rigid tap M29 before G84** aktif. Setiap post lainnya menolak operasi tersebut dengan pesan yang menyebut namanya dan tidak menulis file apa pun. Kontrol yang menentukan seberapa jauh setiap gerakan mundur (jarak pendek atau sampai bidang R; parameter Fanuc 5200 bit 5). Lintasan pahat dan simulasi menampilkan setiap gerakan mundur sampai bidang R, yaitu yang lebih panjang dari keduanya.

Pengeboran menolak tinggi lompatan, dasar, peck drilling, atau dasar hasil perhitungan yang nilainya tidak berhingga, dengan pesan yang menyebut namanya, sebelum merencanakan peck drilling. Cross Drill juga memeriksa setiap gerakan cepat yang beralih ke gerakan dengan kecepatan pemakanan terhadap radius benda kerja, dan menolak gerakan cepat yang melintasi spindel atau menempatkan tepi mata bor di dalam radius benda kerja.

Lubang melintang adalah pekerjaan pahat berputar bertenaga (live tooling): memerlukan mesin bubut atau mesin mill-turn yang memiliki turret. Pada mesin frais, plasma, waterjet, laser, wire EDM, atau sinker EDM, **Generate** menolak Cross Drill dengan pesan yang menyebut namanya ("cross holes are live-tooling work - the mounted machine is a ... with no turret"). **Detect holes** pada mesin frais melewati lubang radial dan menyebutkan letaknya serta apa yang harus dilakukan: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (lubang radial dilewati karena mesin frais tidak memiliki turret; lakukan mengebor lubang itu dalam setting benda kerja yang muka kerjanya menghadap lubang tersebut).

Cross drill dapat memakai model dengan ketelitian yang dikurangi jika galat mesh-nya masih menyisakan toleransi verifikasi yang positif. CamCraft memperbesar jarak bebas, gerakan masuk, jangkauan, dan ruang bebas pemegang pahat yang diwajibkan untuk memperhitungkan galat tersebut. CamCraft juga memperketat pemeriksaan komponen dan gerakan cepat radial. Jika galat menghabiskan seluruh toleransi, impor kembali model dengan step budget yang lebih tinggi.

Siklus **Bore** (boring ekspansi: masuk dengan kecepatan pemakanan, lalu keluar dengan gerakan cepat) memerlukan spindel berhenti sebelum penarikan. Heidenhain, TinyG, dan Carvera tidak dapat melakukannya, sehingga menolaknya, dengan atau tanpa waktu tunda: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". Pengeboran biasa tetap tersedia pada post tersebut. Pilih post lain, atau siklus lain.

Deteksi lubang tetap memisahkan lubang koaksial pada pelat yang terpisah. Dua lubang yang segaris melintasi rongga tertutup (rongga yang dindingnya lebih lebar daripada dinding di kedua sisinya, sehingga tidak ada pahat lurus yang dapat mencapainya dari ujung mana pun) adalah dua lubang, masing-masing tidak tembus pada rongga tersebut, dan bukan satu lubang tembus bertingkat yang melintasi ruang kosong.

Pada operasi mengebor (Drill), Bore, dan ulir (Thread), setiap grup Start point dan Exit point memiliki tombol **Pick**: klik pada lubang akan menuliskan titik pusat lubang tersebut. Klik yang tidak mengenai lubang tidak menulis apa pun, dan baris status memberitahukannya. Operasi Drill yang melakukan tapping (**Tap (rigid)**, **Tap (floating holder)**, atau Auto dengan tap) menolak lubang yang belum dibor oleh apa pun. CamCraft membaca benda kerja mentah di dalam lingkaran minor ulir dari atas hingga titik terendah tap, serta benda kerja yang disisakan oleh operasi-operasi sebelumnya dalam setting benda kerja tersebut di tempat benda kerja mentah menghalangi. Lubang yang masih tertutup ditolak dengan pesan yang menyebut namanya, beserta posisinya, ketinggian yang menghalangi, dan diameter minor yang harus dibor: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (tambahkan operasi pengeboran sebelum tap, dengan diameter sedikitnya sebesar diameter minor dan lebih dalam daripada tap). Jika tidak ada yang dipotong sebelumnya, atau ada bagian program di depannya yang tidak dapat dibaca, lubang dianggap belum terbuka. Setting benda kerja tanpa benda kerja tidak pernah dianggap ruang kosong, sehingga di situ hanya operasi-operasi sebelumnya dalam program yang dapat membuka lubang tersebut. Memindahkan operasi Drill ke setelah tap akan menandai tap sebagai kedaluwarsa.

Operasi mengebor (Drill), Bore, dan ulir (Thread) tidak lagi melaporkan gouge (pahat memotong terlalu dalam) pada setiap gerakan ketika lubang tidak tembus memiliki dasar tipis yang berada di atas bukaan yang lebih rendah dan pahat pas dengan lubang tersebut. Dasar yang tipis itu tidak lagi menampakkan bukaan di bawahnya sebagai dinding lubang. Dinding yang berada di dalam lubang, seperti bagian rata pada D-bore, atau lubang pada model yang lebih sempit daripada yang dideklarasikan, tetap menahan post.

**Penolakan umum:** "no holes to drill" (tidak ada lubang untuk mengebor); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (ujung pahat bertemu baja sebelum kedalaman yang diminta; sesuaikan kedalaman dan ukuran dengan model); "tap leaves no thread core" (tap tidak menyisakan inti ulir); tap ke dalam lubang yang belum dibor.

## Boring

<!-- catalog:examples:start -->
**Contoh kasus**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Tampak interpolasi melingkar di dalam lubang.](../../../operation-paths.svg#Bore)

**Untuk:** membersihkan dan melakukan finishing lubang dengan end mill yang lebih kecil daripada lubangnya. Strategi **Rings** memotong lubang lebar dalam cincin-cincin konsentris, level demi level: pada setiap level pahat menukik turun di pusat, sapuan radial membuka setiap pita cincin, dan cincin terakhir melakukan finishing pada dinding. Strategi **Helical** memotong counterbore atau lubang hingga dua kali diameter pahat tanpa plunge (lihat di bawah). Pilih Bore daripada siklus boring pada operasi mengebor (Drill) jika tidak ada batang boring (boring bar) dengan ukuran yang tepat.

**Yang dipilih:** lubang, dicari dengan **Detect holes**.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Heights | Kedalaman pemakanan (pitch heliks untuk Helical) | 5 |
| Heights | Bottom Z | permukaan dasar masing-masing lubang |
| Lintasan | Strategi | Rings (level demi level) |
| Lintasan | Lintasan ulang (spring pass) (hanya Helical) | nonaktif |
| Lintasan | Lintasan dimulai di (hanya Rings) | Auto |
| Lintasan | Allowance | 0 |
| Lintasan | Toleransi | 0.01 |

**Pass starts at** menetapkan urutan cincin pada setiap level. **Auto** memotong dari pusat ke luar dan berakhir di dinding. Lubang tidak memiliki dinding dalam, sehingga **Inside** menghasilkan urutan yang sama. **Outside** memotong cincin dinding terlebih dahulu, lalu bergerak ke dalam menuju pusat. Setiap level tetap dimulai dengan tukikan turun di pusat.

**Penolakan umum:** "boring needs at least one hole" (boring memerlukan sedikitnya satu lubang); "clearance plane below a hole entry" (bidang clearance berada di bawah mulut masuk lubang).

Untuk lubang tidak tembus, jarak antarcincin memakai jangkauan pahat pada permukaan dasar, sehingga bull-nose tidak meninggalkan punggungan di bagian dalam permukaan dasar. Lubang kecil tetap memakai satu cincin jika pita-pita dasarnya bertemu. Rencana yang memerlukan lebih dari 4,096 cincin (empat ribu sembilan puluh enam) ditolak sebelum pembuatan lintasan; tinjau ukuran lubang dan pahat.

Halaman Bore memiliki grup **Entry**: plunge (bawaan), **Ramp**, atau **Helix**. Sudut ramp pendekatan dan sudut heliks membatasi setiap penurunan. Gerakan masuk ramp atau heliks dapat digunakan pada lubang sekecil apa pun hingga yang hanya 0.025 mm lebih lebar daripada pahat. Gerakan masuk Arc ditolak dengan pesan yang menyebut namanya.

Gerakan masuk **Ramp** pada operasi boring Bore bergerak zig-zag di sepanjang sweep radial pertama. Sudut masuk yang tidak diisi berarti 3 derajat. Sudut penghubung yang terpisah tidak membuatnya lebih curam. Jika sweep terlalu pendek, lintasan menyatakan bahwa ramp diganti dengan plunge pada kecepatan pemakanan plunge; penurunan kembali ke suatu cincin juga disebutkan dalam catatan gerakan masuk.

### Strategi Helical

Atur **Strategy** ke **Helical** pada tab Passes. Untuk setiap lubang, pahat bergerak ke atas lubang pada ketinggian clearance lalu turun ke ketinggian plunge di atas bahan. Kemudian pahat memotong satu heliks menerus dengan tepi pisau berada pada dinding jadi, dari ketinggian tersebut sampai ke dasar lubang. Di dasar, pahat menjalankan satu lingkaran datar penuh untuk menghilangkan undakan ramp. Kemudian pahat menjauh dari dinding menuju pusat lalu melakukan penarikan. **Spring pass** menambahkan lingkaran dasar kedua tanpa kedalaman tambahan. Pada lubang tembus, heliks berlanjut melewati dasar sejauh break-through.

Tab Heights menyebut kedalaman potong sebagai **Helix pitch**: penurunan untuk setiap putaran heliks. **Climb milling** pada tab Feeds menentukan arahnya (climb milling berarti berlawanan arah jarum jam, G3). Heliks menggunakan kecepatan pemakanan ramp dari tab Lead in jika Anda mengaturnya, atau jika tidak, kecepatan pemakanan potong. Jika batas **Engagement** pada tab Lead in aktif, kecepatan pemakanan heliks dan kecepatan pemakanan lingkaran dasar pertama diskalakan sesuai batas tersebut, dan catatan lintasan menyatakannya. Spring pass tetap menggunakan kecepatan pemakanan potong. Gerakan penghubung antarlevel pada tab Lead in tidak berlaku, karena heliks tidak memiliki level.

Satu heliks membersihkan dasar hanya jika tepi dalam pisau mencapai pusat. Dengan end mill datar, lubang terbesar adalah dua kali diameter pahat (ditambah dua kali allowance): end mill Ø6 memotong lubang hingga Ø12. **Detect holes** melewati lubang yang lebih lebar dan menyebutkan namanya. Gunakan strategi Rings atau pahat yang lebih besar untuk lubang tersebut.

Pisau yang bukan tipe centre-cutting memiliki inti yang tidak terpotong pada sumbunya (seperempat diameternya, aturan yang sama seperti untuk plunge). Heliks memotong sumbu lubang hanya jika lingkaran dinding tetap berjarak sekurang-kurangnya sejauh itu dari sumbu tersebut, sehingga lubang terkecil untuk pisau semacam itu adalah diameternya ditambah setengah diameternya (ditambah dua kali allowance): Ø9 dengan end mill Ø6. Pahat centre-cutting tidak memiliki batas seperti itu.

**Pass starts at** tidak berlaku untuk strategi Helical, karena satu heliks per lubang tidak memiliki urutan cincin. Biarkan tetap pada **Auto**.

Contoh: counterbore M6, Ø11 x 7 dalam, dengan end mill datar Ø6 dan pitch heliks 1 mm. Pahat memulai heliks 2 mm di atas bahan (ketinggian plunge bawaan) dan membuat sembilan putaran sampai ke dasar. Kemudian pahat memotong satu lingkaran dasar.

**Penolakan Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (lubang terlalu lebar untuk satu heliks: heliks menyisakan inti di dasar); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (heliks turun terlalu curam: atur kedalaman potong, yaitu pitch heliks, ke nilai tersebut atau kurang) (nilainya dibulatkan ke bawah, sehingga Anda dapat mengetikkannya persis seperti yang ditampilkan). Heliks yang lebih curam dari 15 derajat mendekati plunge. Hal ini terjadi pada lubang yang hanya sedikit lebih lebar daripada pahat. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (lubang terlalu kecil untuk heliks dengan pisau yang bukan centre-cutting); "Pass starts at ... is not available with the Helical strategy" (pengaturan ini tidak tersedia pada strategi Helical).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
