+++
title = "Setting benda kerja"
description = "Benda kerja, titik nol kerja, mesin, post, dan fixture, untuk setiap setting benda kerja."
weight = 1
aliases = ["guide/setups/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Satu setting benda kerja memuat benda kerja, titik nol kerja, mesin, post, fixture, dan pahat untuk satu kali pencekaman. **Create first setup** (Setup > Setups) menjadikan benda kerja dan titik nol kerja milik dokumen sebagai setting benda kerja yang eksplisit. **New setup** menambahkan satu lagi. Setting benda kerja kosong tanpa mesin warisan memakai mesin **Set as default** dari Machines Library. Operasi yang gagal dan yang di-suppress ikut dihitung. **Issues** menjelaskan mesin default yang dilewati atau ditolak selama setting benda kerja tersebut berada di proyek yang terbuka dan belum memiliki mesin.

## Setting benda kerja di browser

Setiap setting benda kerja muncul di browser. Klik baris milik setting benda kerja itu sendiri {{ <icon name="tree-setup" /> }} untuk membuka halaman **Settings**-nya: apakah ia setting benda kerja yang aktif, dari mana benda kerjanya berasal, bagaimana komponen disejajarkan, dan label WCS yang ditulis post. Di bawahnya terdapat baris-baris setting benda kerja tersebut:

- {{ <icon name="tree-wcs" /> }} **WCS:** titik nol kerja dari setting benda kerja.
- {{ <icon name="tree-stock" /> }} **Stock:** benda kerja dari setting benda kerja.
- {{ <icon name="tree-op-group" /> }} **Operations:** operasi-operasi dari setting benda kerja.
- {{ <icon name="tree-machine" /> }} **Machine:** mesin dari setting benda kerja. Ia dapat mengikuti mesin dokumen atau membawa mesinnya sendiri. **Load machine (.mch)** memuat file mesin. Di browser, file mesin atau file post yang Anda muat hanya bertahan selama sesi tersebut dan ditandai **(this session)** dalam daftar. Memuat file yang nama mesinnya sudah dipakai, dengan teks yang berbeda, akan ditolak dan file aslinya tetap tersedia. Satu file mesin atau file post yang lebih besar dari 32 MiB ditolak sebelum browser membacanya. Pada mesin yang memutar benda kerja pada sumbu putar, halaman ini juga menyatakan titik nol WCS setting benda kerja diukur dari pivot sumbu putar, yang diperlukan oleh post: lihat [Index swing](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** post processor yang dipakai setting benda kerja untuk menulis: post bawaan, atau **Load post (.cps)** untuk skrip Anda sendiri.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** ragum, klem, dan pencekam benda kerja lainnya, yang diimpor atau ditempatkan dari pustaka fixture. Lihat [Pencekam benda kerja dan fixture](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** pahat yang digunakan oleh operasi-operasi setting benda kerja ini, menurut urutan penggantian.

![Ikhtisar setting benda kerja di CamCraft yang menampilkan pohon browser, komponen, garis kontur benda kerja, titik nol kerja, dan lintasan pahat 2D yang dihasilkan](../../../images/guide/setup-overview.png)

## Grup di browser

Model dapat diatur dalam **grup model** yang tersimpan permanen di browser. Sebuah grup memiliki kunci tetap (`ModelGroup1`, `ModelGroup2`, ...) yang tidak pernah berubah dan label tampilan yang dapat Anda ganti namanya. Sebuah model menjadi anggota paling banyak satu grup, dan grup tidak menyimpan geometri: grup tidak pernah menjadi sumber suatu operasi, dan tidak mengubah benda kerja, simulasi, atau output post.

Klik kanan sebuah model dan, di bawah **Group**, pilih **Add to group…** (menu ini menawarkan **New model group…** dan grup yang sudah ada), **Move to group…**, atau **Remove from group**. Klik kanan baris grup untuk **Rename**, **Add models…**, **Hide group** atau **Show group**, dan **Delete group (keep models)**. Baris grup membuka halaman Model Group; baris itu memilih grupnya, bukan anggotanya. Tombol buka-tutup pada baris menampilkan atau menyembunyikan anggota. **Hide group** menyembunyikan anggota di tampilan sebagai tambahan atas ikon mata milik masing-masing model, sehingga model yang sebelumnya Anda sembunyikan tetap tersembunyi saat grup ditampilkan lagi. Menghapus grup tetap mempertahankan model-modelnya, dan membatalkan penghapusan sebuah model mengembalikannya ke tempatnya dalam grupnya.

Grup disimpan dalam file proyek, dan file tanpa grup tidak berubah. Alat MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, dan `remove_model_from_group` melakukan hal yang sama seperti browser, masing-masing sebagai satu langkah undo. Transformasi grup, salinan, array, dan grup bersarang tidak termasuk dalam rilis ini.

<a id="place-a-dxf-profile"></a>

## Menempatkan profil DXF

Gambar kerja DXF adalah profil pada benda kerja dari satu setting benda kerja, bukan model solid. Buat benda kerja terlebih dahulu. Di halaman **Stock**, buka **DXF profiles** dan pilih **Add DXF profile…**. Di aplikasi desktop, Anda juga dapat menyeret dan melepas satu file `.dxf` ke jendela untuk mengimpornya ke benda kerja milik setting benda kerja yang aktif. Seret-dan-lepas tanpa benda kerja ditolak: "make a stock first (Setup > Stock)" (buat benda kerja terlebih dahulu). Seret-dan-lepas di browser ditolak; gunakan aplikasi desktop untuk alur kerja ini.

Perintah otomatisasi `import_dxf` (MCP) dan `cam.importDxf(path, { setup, units, join_tol, name })` (skrip) menempatkannya di permukaan atas benda kerja pada titik asal benda kerja itu sendiri (stock origin). Untuk benda kerja berbentuk kotak dan silinder, titik asal tersebut adalah pusat XY. Benda kerja yang dipindahkan atau diubah ukurannya membawa serta profilnya.

Setiap baris profil memiliki **Profile X**, **Profile Y**, dan **Profile angle (deg)**. Pilih **Place profile** untuk menerapkan penempatan, **Hide profile** atau **Show profile** untuk mengubah visibilitas, atau **Delete profile** untuk menghapusnya. Misalnya, X 10 mm, Y 5 mm, dan sudut 90 menempatkan gambar kerja 10 mm ke arah melintang dan 5 mm ke arah memanjang pada muka benda kerja, diputar seperempat putaran. Padanannya dalam otomatisasi adalah `move_dxf_profile`. Profil tetap berada pada muka tersebut; profil tidak memiliki gerakan Z tersendiri. Impor, penempatan, dan penghapusan dapat di-undo; penyembunyian hanyalah status tampilan.

Gambar kerja tanpa satuan menunggu di **DXF units**, yang menampilkan lebar dan tingginya menurut kedua pembacaan satuan. Pilih **Millimeters** atau **Inches** sesuai satuan yang dimaksud pada gambar kerja. **Cancel** tidak menempatkan apa pun; CamCraft tidak pernah menebak satuan. Otomatisasi menolak impor sampai satuan dinyatakan. Baca ringkasan impor untuk mengetahui item DXF yang dilewati.

Dua kesalahan gambar kerja tidak lagi menyebabkan seluruh garis kontur hilang. Vertex polyline yang berulang (segmen dengan panjang nol) dilewati dan dihitung dalam ringkasan impor sebagai "zero-length polyline segment" (segmen polyline dengan panjang nol), padahal dulu hal ini menyebabkan gambar kerja ditolak. Garis atau busur yang ujung-ujungnya berada dalam toleransi penyambungan ditolak tersendiri dengan pesan yang menyebut namanya, dan segmen tetangganya hanya tersambung jika ujung-ujung segmen tetangga itu sendiri berada dalam toleransi, sehingga sisa garis kontur tertutup tetap mempertahankan loop-nya dan celah yang lebih lebar tetap terbuka.

**Edit rantai pada profil.** Setiap baris profil DXF atau SVG di halaman Stock memiliki dua aksi, yaitu perintah yang sama dengan alat MCP dan dapat di-undo. Centang rantai, ketik layer tujuan, lalu pilih **Move chains to layer**: nama layer baru akan membuat layer tersebut. **Split into parts** mengubah profil menjadi satu profil untuk setiap komponen. Penolakan ("DXF profile chains not moved: ..." atau "DXF profile not split: ...") ditampilkan di halaman dan tidak mengubah apa pun: misalnya nama layer kosong, tidak ada rantai yang dicentang, atau profil yang hanya terdiri dari satu komponen.

Impor DXF menguraikan blok. Setiap INSERT menempatkan garis, busur, lingkaran, spline, dan elips dari bloknya. Penempatan tersebut dapat memindahkan, memutar, menskalakan, dan mencerminkan blok, serta dapat mengulangnya dalam baris dan kolom. Blok bersarang dibaca sampai 8 tingkat. Skala yang tidak sama, serta spline dan elips pada setiap ukuran penempatannya, menjadi busur tangen dengan ketelitian dalam 1 µm. Blok yang berisi dirinya sendiri, blok yang hilang, dan salinan yang terlalu banyak ditolak dengan pesan yang menyebut namanya. Berkas rusak yang menyembunyikan record MPOLYGON atau permukaan 3D di bagian tanpa geometri akan ditolak, bukan dibaca tanpa record tersebut.

**Operasi yang didukung:** 2D Contour, 2D Chamfer, Trace, dan Engrave dapat membuat lintasan dari satu profil utuh atau dari rantai atau layer yang dipilih. Chamfer memerlukan rantai tertutup. 2D Pocket, 2D Adaptive, dan 2D Offset memerlukan rantai tertutup atau layer yang dipilih dan menolak satu profil utuh sebagai sumbernya. Slot dan Trochoidal slot memerlukan satu rantai yang dipilih; Wire Contour memerlukan satu rantai tertutup yang dipilih. Setiap jenis operasi tetap menjalankan pemeriksaan pahat, benda kerja, dan geometrinya sendiri. Jenis lain menolak pembuatan lintasan dari profil dengan pesan yang menyebut namanya. Lihat [profil DXF](@/guide/operations/operations-2d.md#dxf-profiles) untuk batasan frais lainnya. Operasi 3D memerlukan model solid. Ketinggian model-top dan model-bottom tidak memiliki nilai untuk profil; gunakan referensi benda kerja atau referensi tetap.

**Perubahan berkas yang tidak kompatibel:** profil memerlukan format proyek versi 71 atau yang lebih baru. Build yang hanya dapat membaca versi 70 atau yang lebih lama akan menolak berkas yang lebih baru, bukan membuka setting benda kerja tanpa profilnya. Simpan salinan lama jika Anda perlu kembali ke build yang lebih lama.

## Teks ketikan sebagai bentuk garis kontur

Teks garis kontur membuat bentuk huruf tertutup dengan font **TrueType**. Teks ini berbeda dari goresan garis tunggal yang digunakan untuk teks gravir. Loop bagian dalam huruf, seperti lubang pada huruf O, tetap menjadi lubang. Bentuk-bentuk tersebut disimpan dalam proyek sebagai profil di permukaan atas benda kerja pada setting benda kerja; font tidak diperlukan untuk membuka kembali profil itu.

Belum ada dialog font garis kontur atau pemilih font di aplikasi desktop. Buat benda kerja terlebih dahulu, lalu gunakan [agen MCP](@/guide/automate/mcp.md) yang terhubung ke aplikasi untuk memanggil `insert_outline_text`. Misalnya, argumen alat di bawah ini menempatkan ujung kiri garis dasar teks 10 mm ke arah melintang dan 5 mm ke arah memanjang pada permukaan atas benda kerja, diukur dari titik asal benda kerja itu (stock origin). Ganti path font dengan berkas di komputer yang menjalankan CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` adalah tinggi huruf kapital font dalam mm, dari 0.5 sampai 1000. `angle` memutar garis dasar berlawanan arah jarum jam dalam derajat jika dilihat dari atas. `letter_spacing` menambahkan celah dalam mm di antara huruf. Gunakan berkas `.ttf` atau berkas `.otf` dengan garis kontur TrueType. Garis kontur CFF, koleksi font, karakter yang tidak ada, garis kontur yang berpotongan atau bersentuhan, dan teks kosong ditolak dengan pesan yang menyebut namanya. Setting benda kerja harus memiliki benda kerja.

Hasilnya muncul bersama **DXF profiles** lainnya di halaman Stock. Gunakan **Profile X**, **Profile Y**, **Profile angle (deg)**, dan **Place profile** untuk memindahkannya seperti dijelaskan di atas. Penyisipan merupakan satu langkah undo. Menyimpan proyek akan mempertahankan bentuk-bentuk tertutup tersebut. Operasi profil yang didukung beserta batasannya di atas juga berlaku untuk teks garis kontur, termasuk aturan tumpang-tindih daerah tersampel untuk 2D Chamfer. Misalnya, 2D Contour dapat mengikuti garis kontur huruf, atau 2D Chamfer dapat memberi chamfer pada tepi tertutupnya; kedua operasi itu tidak memperlakukan garis kontur sebagai komponen solid dan tidak memberi izin untuk memotong komponen yang harus dipertahankan. 2D Pocket, Adaptive, atau Offset membersihkan rantai tertutup huruf yang dipilih. Loop bagian dalam huruf (misalnya pada "O") menjadi island hanya jika loop tersebut juga dipilih.

## Teks ketikan untuk gravir

Ketik teks di halaman operasi Engrave: lihat [Engrave: Teks ketikan](../../operations/operations-2d/#typed-text). Di halaman **Stock**, pada grup profil, **Add text…** membuka formulir yang sama. **Insert text** membuat profil yang dapat di-undo; pilih profil tersebut sebagai **Source** pada operasi Engrave. Kontrol ini nonaktif selama setting benda kerja belum memiliki benda kerja, dan teks yang ditolak tetap berada di formulir agar Anda dapat memperbaikinya. Membuka atau memulai proyek lain akan menghapus draf teks.

## Model tertaut

Impor model dari berkas di aplikasi desktop mencatat tautan ke berkas sumber tersebut. Ketika berkas itu berubah, CamCraft mengimpornya lagi melalui perintah impor biasa. Cara ini mempertahankan identitas model dan membuat lintasan pahat yang bergantung padanya menjadi usang (stale). Buat ulang dan verifikasi pekerjaan setelah sumber berubah. Secara default, tidak ada yang dibuat atau di-post secara otomatis. Impor tersebut merupakan satu langkah undo. Undo mempertahankan model lama sampai berkas berubah lagi. Berkas yang hilang atau tidak dapat dibaca tidak menghapus model, dan masalahnya dilaporkan di baris status.

Agar lintasan pahat mengikuti perubahan tanpa perlu mengeklik, aktifkan **Regenerate toolpaths when a linked model changes** di halaman **Tools and import** pada **Settings**. Opsi ini nonaktif secara default. Jika aktif, CamCraft menunggu sampai berkas tidak berubah selama sekitar satu detik, mengimpornya lagi, lalu membuat ulang operasi yang menjadi Stale akibat perubahan tersebut, seperti yang dilakukan **Regenerate all stale**. Operasi yang sudah Stale sebelum perubahan dibiarkan untuk Anda tangani. Operasi yang tidak dapat dibuat ulang mempertahankan lintasan pahat lamanya, tetap Stale, dan disebutkan namanya di baris status. Tidak ada yang di-post atau disimpan. Pembuatan ulang tersebut merupakan langkah undo tersendiri setelah impor. Jika berkas berubah saat pembuatan ulang sedang berjalan, CamCraft membiarkannya selesai, lalu mengimpor berkas dan membuat ulang lagi.

Model dari berkas SolidCraft `.sc` sedapat mungkin mempertahankan pilihannya saat diimpor ulang seperti itu. Pilihan muka atau patch mengikuti muka dengan nama SolidCraft yang sama, dan pilihan rantai tepi mengikuti rantai yang membentang di antara muka-muka bernama sama di setiap sisi. Sebuah pilihan hanya mengikuti jika nama-namanya tidak menimbulkan keraguan. Pilihan yang tidak dapat mengikuti tetap seperti semula, laporan impor ulang menyebutkan namanya (misalnya sebuah tepi sebagai `edge 'F2:bottom | F2:side:a'`), operasi ditandai perlu ditinjau, dan pembuatan lintasan tetap menolak pilihan yang hilang itu dengan pesan yang menyebut namanya.

**Save As** ke folder lain mempertahankan setiap tautan relatif tetap menuju berkas yang sama. Sebelum menyimpan, CamCraft menulis ulang setiap tautan relatif terhadap folder baru (`parts/x.stl` yang disimpan dari `old/` ke `new/` menjadi `../old/parts/x.stl`), sebagai satu langkah undo yang masuk ke riwayat hanya jika penyimpanan berhasil. Penyimpanan yang gagal mengembalikan tautan seperti semula. Tautan absolut tidak berubah, dan penyimpanan ke folder yang sama tidak mengubah tautan apa pun, begitu pula penyimpanan pertama proyek yang belum pernah disimpan. Tautan yang tidak dapat ditulis secara relatif (berkas di drive lain, atau folder yang tidak dapat dibaca) menjadi path absolut. Jendela aplikasi, skrip `cam.save`, dan MCP `save_project` semuanya melakukan hal ini, dan baris status menyebutkan berapa banyak tautan yang ditulis ulang.

Untuk menghentikan pembaruan, klik kanan model di browser dan pilih **Unlink from** yang diikuti nama berkasnya. Undo memulihkan tautan tersebut. MCP `set_model_link` dapat menautkan ke path lain atau menghapus tautan. Berkas sumber yang dipindahkan memerlukan tautan baru; belum ada kontrol Link to file di jendela aplikasi. Lihat [membuka berkas dari baris perintah](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Titik nol kerja (work offset)

Setiap setting benda kerja memiliki satu sistem koordinat kerja {{ <icon name="tree-wcs" /> }}. G54 sampai G59 hanyalah label yang ditulis post untuk sistem tersebut. Ketinggian yang diukur dari titik nol kerja membaca titik nol milik setting benda kerja itu.

Di halaman WCS, **Pick markers in viewport** menerima penanda kotak, sudut komponen, dan pusat tepi bulat. Penanda kotak diprioritaskan jika titik-titik saling bertumpuk. Klik pada sudut komponen menempatkan titik nol di sana; tepi bulat memberikan titik pusatnya.

Pada setting benda kerja frais, halaman WCS menonaktifkan **Tilt about X (roll)**, **Tilt about Y (pitch)**, serta tombol **Turn X+**, **Turn X-**, **Turn Y+**, dan **Turn Y-**, karena pengefraisan memotong di sepanjang sumbu Z mesin dan pembuatan lintasan menolak titik nol kerja yang dimiringkan dari Z. Sebuah petunjuk mengarahkan ke **Part alignment** di halaman Setup, yang sebagai gantinya memutar komponen. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-**, dan **Level** tetap aktif. **Set origin** di bagian bawah halaman, di samping **Close**, menerapkan titik nol yang diketik. Pada mesin bubut, kolom kemiringan dan keenam tombol putar tetap aktif. Jika titik nol kerja frais yang sudah ada telah dimiringkan, halaman memperingatkan bahwa pembuatan lintasan akan menolaknya: klik **Level**, lalu putar komponen dengan Part alignment.

Kontrol penyelarasan pada setting benda kerja dapat menyelaraskan komponen dari muka, sumbu, tiga titik, atau dinding silinder. Untuk silinder, pilih **Pick wall**, pilih dinding lengkungnya, pilih sumbu target serta sudut atau pembalikan opsional, lalu pilih **Apply cylinder**. **Place origin** dapat menggunakan kotak benda kerja, kotak model, atau titik sudut yang dipilih sambil mempertahankan rotasi WCS. Perubahan ini dapat dibatalkan (undo). MCP menyediakan perintah silinder dan titik nol yang sama.

Saat sebuah sumbu pada titik nol kerja dibalik, halaman WCS menampilkan penolakan post untuk pembalikan tersebut jika post menolaknya. Hanya jika post mengizinkan pembalikan tersebut, halaman itu menampilkan pernyataan bahwa program dicerminkan. Jika tidak ada sumbu yang dibalik, halaman itu tidak menampilkan catatan pembalikan.

Operasi muka (Face), kontur (Contour), pocket (Pocket), dan 2D Adaptive dapat menghasilkan lintasan untuk fitur yang dipilih pada setting benda kerja frais yang telah diselaraskan. **3D Pocket**, **3D Adaptive**, dan **3D Finish** juga berfungsi di sana, termasuk kontrol area dan garis batas yang dipilih dalam kerangka setting benda kerja. Kontrol area tambahan pada jenis 2D, kemiringan yang digabungkan dengan pilihan, dan jenis operasi yang belum diverifikasi tetap mendapat penolakan yang menyebutkan namanya. Pertahankan setiap pilihan pada setting benda kerja yang dimaksudkan; mengubah penyelarasan membuat lintasan yang terdampak menjadi usang.

<a id="carrying-stock-to-the-next-setup"></a>

## Membawa benda kerja ke setting benda kerja berikutnya

**New setup** dengan **Carry stock and WCS over** dicentang memulai setting benda kerja baru dari salinan benda kerja dan penempatan titik nol kerja milik setting benda kerja yang aktif; tempatkan ulang salinan tersebut untuk menggambarkan cara komponen dicekam ulang.

Salinan dibuat satu kali. Jika benda kerja pada setting benda kerja pertama kemudian diperbesar dan setting benda kerja baru masih menggunakan salinannya sendiri yang belum diedit, post ditahan: pesannya menyebutkan kedua setting benda kerja dan seberapa jauh benda kerja yang lebih besar itu melampaui salinan. Atur kembali benda kerja pada setting benda kerja baru, atau biarkan ia mengambil apa yang ditinggalkan oleh setting benda kerja sebelumnya. Salinan dari salinan dibandingkan dengan benda kerja pertama yang menjadi asalnya. Benda kerja yang Anda atur sendiri tidak dibandingkan.

Pada halaman Settings dari setting benda kerja mana pun setelah yang pertama, sumber benda kerja dapat diganti menjadi apa yang ditinggalkan oleh setting benda kerja sebelumnya. Verifikasi, pemesinan sisa material, dan pemeriksaan fixture pada setting benda kerja tersebut kemudian melihat bahan yang ditinggalkan oleh setting benda kerja terdahulu, bukan benda kerja mentah. CamCraft menolak pilihan tersebut dengan menyebutkan namanya jika tidak dapat memverifikasi pembawaan itu, misalnya antara setting benda kerja pada mesin yang berbeda.

Setting benda kerja menyamping dapat membawa benda kerja sebelumnya melalui putaran apa pun terhadap X, Y, atau Z, tidak hanya seperempat putaran (90 derajat): kemiringan trunnion 30 derajat dan putaran serong juga dapat dibawa. Yang tetap ditolak, dengan menyebutkan namanya, adalah pembawaan antara setting benda kerja pada mesin yang berbeda, putaran yang mencerminkan komponen, pembawaan pada mesin yang bukan mesin frais, dan putaran miring pada benda kerja yang ditangani oleh field engine. Untuk pembawaan menyamping, simulasi kolom mempertahankan selubung konservatif: selubung ini dapat menyisakan bahan berlebih, tetapi tidak pernah membuang bahan hanya karena setting benda kerja diputar. Baca catatan pembawaan dalam laporan verifikasi.

Jika riwayat pemotongan terlalu besar untuk dibaca secara eksak (jumlah kolom dikali jumlah pemotongan melebihi sepuluh juta), seperti setelah pengkasaran seluruh model, setting benda kerja menyamping dibawa sebagai selubung kolom dan tidak ditolak. Selubung itu tidak pernah lebih kecil daripada bodi dan paling banyak lebih besar satu sel pada muka yang diputar, dan pemotongan setelah putaran dimasukkan ke dalam kolom. Setting benda kerja berikutnya tidak lagi dinilai terhadap blok mentah, sehingga pemeriksaan pemegang pahat dan shank-nya tidak menandai sisa material yang belum terpotong sebagai komponen. Penyebab lain apa pun yang membuat pembacaan eksak ditolak, seperti geometri yang tidak berhingga, tetap menghasilkan penolakan yang menyebutkan namanya.

Benda kerja kotak yang menyimpan riwayat pemotongannya juga mempertahankan dinding dan rongga hasil pemesinan melalui putaran menyamping, baik seperempat putaran maupun bukan, tidak hanya tinggi kolom. Pembawaan tersebut mempertahankan geometri sapuan pahat dan membaca interval bahan yang terpisah di sepanjang kolom baru, dan pemotongan berikutnya, pemangkasan benda kerja, serta putaran lanjutan tetap mempertahankannya. Pemeriksaan fixture menggunakan interval tersebut, sehingga fixture dapat menyentuh dinding yang sudah jadi atau berada di dalam rongga tanpa tabrakan palsu. Pemotongan berikutnya yang menembus komponen tetap terdeteksi.

Hasil penilaian tetap mempertahankan pemotongan berlebih (gouge) yang terjadi sebelum putaran, sekalipun selubung tersebut menyembunyikannya pada tampak yang baru. Penilaian memperhitungkan chamfer, deburring, dan penandaan yang dideklarasikan oleh setting benda kerja yang ditinggalkan sebelum mempertahankan gouge, termasuk saat setting benda kerja berikutnya dimulai dari blok baru. Pemotongan yang lebih dalam daripada finishing yang dideklarasikan tetap merupakan gouge; setting benda kerja berikutnya tidak dapat menghapusnya.

## Hanya benda kerja mentah

Benda kerja yang dibuat dari model dapat berupa coran atau bahan awal yang sejak masuk sudah berada di bawah komponen. Centang **The source model is raw stock only (not judged as the part)** pada halaman Stock jika model sumber adalah bahan awal tersebut dan komponen jadinya merupakan model tersendiri. Pemeriksaan gouge oleh post kemudian tidak menilai model sumber sebagai komponen. Operasi yang memesin model sumber akan menilainya kembali. CamCraft menyebutkan namanya jika sebuah tanda tidak lagi cocok dengan modelnya.

Dengan tanda tersebut aktif, benda kerja yang sudah berada di bawah komponen pada ketinggian masuknya tetap menahan post, sebagai gouge. Untuk menerima benda kerja tersebut selama sesi ini, akui kekurangan bahan yang diwarisi: post kemudian membandingkan benda kerja yang diterimanya dengan benda kerja yang ditinggalkan program, pada kisi simulasi yang sama, dan melaporkan sebagai catatan jumlah sel yang tetap pada ketinggian masuknya, kedalaman terburuk, dan lokasinya. Kekurangan yang baru atau lebih dalam tetap menahan post. Pengakuan ini tersedia melalui MCP: `set_raw_stock_only` dengan `report_inherited_deficits`. Pengakuan hanya berlaku selama sesi ini; membuka proyek akan menghapusnya dan mempertahankan tanda tersebut.

Pengakuan ini memiliki cakupan yang sempit. Pengakuan melaporkan kekurangan yang tidak berubah hanya untuk satu setting benda kerja tegak pada engine benda kerja berbasis kolom. Pengakuan tidak membebaskan kekurangan tersebut dalam kasus berikut:

- penelusuran benda kerja mencakup lebih dari satu setting benda kerja;
- sebuah operasi yang direncanakan menggunakan pahat undercut;
- program memiliki obor: obor membuang bahan yang tidak pernah terlihat oleh benda kerja kolom;
- sebuah touch probe berjalan pada setting benda kerja lain.

Program kawat tidak pernah membaca catatan tersebut. Simulasi benda kerja menolak pemotongan kawat dalam semua kasus dan menyebutkan nama hukum kawat, karena hukum kawat yang memverifikasinya.

Program yang hanya berisi touch probe atau obor tidak memotong apa pun, sehingga operasinya tidak menilai benda kerja. Penelusuran benda kerja menilai program tersebut, dan post menolaknya dengan menyebutkan namanya jika penelusuran tidak dapat membawa benda kerjanya melintasi setting benda kerja.

Di luar cakupan tersebut, pemeriksaan gouge penuh tetap berlaku.

## Setting benda kerja terpandu: New setup

Pada halaman **Setups** (**Setup > Setups**), klik **Guided setup…** untuk membuka jendela **Setting benda kerja terpandu: New setup**. Jendela ini memandu melalui empat langkah (atau dua jika **Set stock and WCS now** dimatikan), lalu membuat dan mengaktifkan setting benda kerja baru dalam satu langkah undo:

1. **Machine**: pilih **Machine** dan **Post processor** untuk setting benda kerja ini tanpa mengubah mesin dokumen atau setting benda kerja lainnya. Daftar **Post processor** berisi post yang melayani mesin yang dipilih dan diawali dengan post milik file mesin itu sendiri (jika itu adalah post bawaan yang melayani mesin tersebut dan berbeda dari post dokumen). Hapus centang **Set stock and WCS now** (aktif secara default) untuk melewati halaman Stock (benda kerja) dan Work origin: setting benda kerja kemudian menggunakan nilai default, dan blok atau titik nol yang diketik sebelumnya tidak diterapkan.
2. **Stock**: centang **Replace stock with a block** (setting benda kerja pertama) atau **Define a block** (setting benda kerja berikutnya) untuk menempatkan blok yang sejajar sumbu berdasarkan **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y**, dan **Bottom Z**.
3. **Work origin**: centang **Place the origin at XYZ** untuk mengatur **Origin X**, **Origin Y**, dan **Origin Z** (koordinat titik nol) sambil mempertahankan orientasi yang ada (gunakan editor biasa untuk pemilihan di viewport atau perubahan orientasi).
4. **Review**: memeriksa ringkasan setting benda kerja sebelum **Finish**. Saat membuat setting benda kerja pertama sementara ada operasi yang belum ditetapkan, centang **I understand these changes affect unassigned operations** untuk melanjutkan.

Jendela panduan mempertahankan tinggi isi dan area status yang tetap sehingga **Back**, **Next**, **Finish**, dan **Cancel** tetap berada dalam satu baris. Setiap alasan Anda tidak dapat melanjutkan muncul sebagai petunjuk biasa, bukan sebagai kesalahan, dan **Next** serta **Finish** adalah tombol utama. Panduan pada alat MCP membiarkan post tidak diatur.

<a id="machines"></a>

## Mesin

Tombol ruang kerja pada grup Setup memasang mesin bawaan untuk pengefraisan, pembubutan, mill-turning, pemotongan plasma, Wire EDM, Sinker EDM, atau pemotongan laser, dan ribbon hanya menampilkan operasi yang dapat dijalankan mesin tersebut. Mill-turning adalah mesin bubut dengan pahat putar bertenaga, bukan pembubutan pada mesin frais: lihat [Mill-turn](@/guide/check-and-post/machines.md#mill-turn). CamCraft juga menyertakan file mesin untuk beberapa mesin frais Tormach. Jendela **Machines**, yang dibuka dari simpul Machine pada sebuah setting benda kerja di Browser, digunakan untuk memilih dan mengedit mesin. Halaman **Library** di dalamnya menelusuri, memvalidasi, dan mengedit file mesin `.mch`. Lihat [Jenis mesin](@/guide/check-and-post/machines.md) untuk mengetahui apa yang diizinkan oleh setiap jenis.

Jendela **Machines** memiliki dua halaman: **This setup** dan **Library**. Jendela ini terbuka pada **This setup**. Halaman Library memiliki kotak pencarian dan tombol sumber **All**, **Shipped**, **My machines**, **In project** dan **Favourites**. Tabel di bawahnya memiliki satu grup untuk setiap jenis mesin: Mill, Lathe, Mill-turn, Plasma, Waterjet, Laser, Wire EDM dan Sinker EDM. **My machines** menampilkan daftar file mesin yang Anda tambahkan. File mesin yang Anda tambahkan (baru, salinan, impor) mendapat bintang, dan Anda dapat melepas bintang itu. **Favourites** menampilkan daftar mesin berbintang; halaman terbuka pada daftar itu jika ada mesin yang berbintang, jika tidak pada **All**. Mesin yang dipakai setting benda kerja tetap ada dalam daftar pada setiap tombol. Pencarian atau tombol sumber membuka setiap grup yang memiliki hasil yang cocok. Kartu detail menampilkan properti mesin yang dipilih. **New...** di footer menampilkan daftar jenis mesin dan memulai file mesin baru dari jenis tersebut. Footer tetap terlihat saat Anda menggulir tabel atau kartu.

Klik tunggal memilih mesin untuk diperiksa, dan tidak mengubah setting benda kerja. Daftar **Use for** di bagian atas halaman menyebutkan setting benda kerja yang aktif, dan tombol di footer bertuliskan **Use for <setup>** dengan nama tersebut. Klik tombol itu, atau klik ganda baris yang valid dan belum terpasang di tabel, untuk menetapkan mesin yang dipilih ke setting benda kerja aktif dalam satu langkah undo (Ctrl+Z atau Cmd+Z memulihkan mesin sebelumnya). Jendela ini dapat menampilkan setting benda kerja yang bukan yang aktif. Dalam hal itu halaman Library menampilkan `<setup> is not the active setup`, dan tombol serta klik ganda tetap menulis mesin pada setting benda kerja yang aktif. Jika mesin yang dipilih sudah terpasang, tombol nonaktif dan `Cannot assign:` menyatakannya. Mesin yang gagal validasi menampilkan `Cannot assign - fails validation`; alasan penolakannya berupa baris di Issues.

Daftar mesin, daftar pemegang pahat di jendela pustaka pahat, daftar bahan pada baris pemotongan, serta daftar pahat sumber dan pemegang pahat sumber pada panduan pahat memiliki kolom teks di bagian atas daftar yang terbuka. Mengetik akan menyaring entri (tidak membedakan huruf besar dan kecil, bagian mana pun dari nama); tombol panah memindahkan pilihan, Enter memilih, dan Escape menutup daftar serta mempertahankan nilai lama.

File mesin menyatakan fakta seperti jarak gerak sumbu, rentang putaran spindel, dan dukungan rigid tapping. CamCraft memeriksa program terhadap fakta yang dinyatakan oleh mesin yang terpasang sebelum melakukan post. File mesin bukan jaminan bahwa mesin yang sebenarnya aman dijalankan: periksa angka-angkanya terhadap manual mesin Anda.

## Setting benda kerja pada mesin yang berbeda

Setting benda kerja dapat berada pada mesin atau post yang berbeda. Setiap kelompok seperti itu dibuat (generate) pada mesinnya sendiri, dan Post menulis satu file NC untuk setiap mesin dan post, yang masing-masing diperiksa terhadap mesinnya sendiri.

<a id="setup-sheets"></a>

## Lembar setting benda kerja

Halaman Setups menampilkan daftar pahat setiap setting benda kerja menurut urutan penggantian, dengan panjang gerak potong dan gerakan cepat serta perkiraan waktu. **Export setup sheets…** menulis satu halaman teks untuk setiap setting benda kerja. Proses post tidak menulisnya.

Setiap operasi yang sudah dibuat (generate) juga menampilkan perkiraan waktunya sendiri: pada barisnya di Browser ("est 2:06"), pada bilah status halaman Properties-nya, dan pada barisnya di bawah pahatnya di Tool list, dengan waktu potong dan waktu gerakan cepat ditampilkan terpisah (waktu potong mencakup waktu tunda dari siklus). Operasi yang usang, gagal, terblokir, atau belum pernah dibuat tidak menampilkan waktu ("stale" atau "-"), tidak pernah 0. Setiap baris pahat di Tool list adalah jumlah dari operasi-operasinya ditambah 20 s untuk setiap pemuatan pahat, yang ditampilkan sebagai baris "tool change" tersendiri. Selama suatu operasi usang, lintasan lamanya masih dihitung dalam baris pahat, sehingga jumlah baris-baris operasi tidak sama dengan baris pahat sampai Anda membuat ulang lintasan pahat operasi itu. Melalui MCP, `get_job` memberikan untuk setiap operasi yang mutakhir `est_s`, `est_cut_s` dan `est_rapid_s` dalam detik.

Di bawah baris operasi yang mengaktifkan **Entry positions (pre-drilled)**, lembar tersebut memberi tahu operator untuk mengebor lubang masuk terlebih dahulu. Jika lintasan pahat mutakhir turun ke dalam lubang yang sudah dibor, lembar itu mencantumkan setiap gerakan masuk: posisinya, Z terendah dari gerak makan lurus ke bawah di sana, diameter mata bor, serta nama dan pahat dari operasi Drill. Jika lintasan tidak turun ke lubang bor mana pun (misalnya mata bor terlalu kecil diameternya), lembar itu menyatakannya dan bahwa gerakan masuk operasi tersebut tetap berlaku. Jika lintasan pahat tidak mutakhir, lembar itu menyatakan bahwa posisi masuk tidak diketahui: buat (generate) operasi tersebut. Posisi-posisi itu adalah tempat penurunan lurus dengan kecepatan pemakanan dari operasi ini bertemu dengan penurunan serupa dari operasi Drill yang lebih awal dalam setting benda kerja yang sama, dalam jarak 0.001 mm. Operasi tanpa sakelar tersebut tidak mencetak apa pun.

Untuk mengetahui satuan dan titik nol yang digunakan setiap angka, lihat [Satuan dan koordinat](@/guide/reference/units-and-coordinates.md).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
