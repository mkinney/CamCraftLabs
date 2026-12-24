+++
title = "Satuan dan koordinat"
description = "Satuan yang dipakai setiap angka, dan kerangka acuan tempat setiap koordinat diukur."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Sebagian besar kesalahan satuan dan koordinat berasal dari anggapan bahwa dua angka memakai satuan atau titik nol yang sama, padahal tidak. Halaman ini mencantumkan, untuk setiap jenis angka di CamCraft, dalam satuan apa angka itu diukur dan dari mana.

## Satuan dokumen dan satuan program

Di dalam CamCraft, setiap panjang selalu dalam milimeter. **Satuan dokumen** (milimeter atau inci, dipilih dengan pengaturan **Units** pada halaman Setup > Stock) hanyalah sebuah lensa: satuan ini mengubah cara panjang dan kecepatan pemakanan ditampilkan dan diketik, serta cara pesan menyebutkannya. Nilai yang diketik dalam inci dikonversi ke milimeter saat dimasukkan, dan geometri serta parameter yang tersimpan tidak berubah ketika Anda mengembalikan lensa tersebut.

**Satuan program** adalah satuan yang ditulis oleh post, dan sama dengan satuan dokumen: setiap post diberi tahu pilihan tersebut, tidak pernah satuan dari file mesin.

- Sebagian besar post menulis program dalam milimeter atau inci. Atur dokumen ke inci dan buat program dalam inci.
- Post Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM, dan Sodick LN2W hanya menulis dalam milimeter, dan menolak dokumen inci dengan pesan yang menyebut namanya.
- Pilihan satuan akhir pada halaman **Post** ("Program's unit", "Inch (G20)", "mm (G21)") hanya menentukan kata satuan mana yang ditulis sebelum akhir program oleh post yang mendukungnya, sehingga sistem kontrol tidak tertinggal dalam satuan yang lain. Pilihan bawaan membiarkan satuan program itu sendiri tetap berlaku.

Periksa kata satuan dan beberapa koordinat pada program pertama Anda sebelum menjalankannya.

<a id="imported-models"></a>

## Model yang diimpor

- **STEP** menyatakan satuan panjangnya di dalam file. CamCraft membacanya sebelum geometri apa pun dibangun: milimeter, meter, dan awalan SI lainnya, serta satuan berbasis konversi seperti inci, diskalakan ke milimeter saat impor. Ringkasan impor pada baris status menyebutkan satuannya, misalnya `length unit: in (stated by the file)`. File yang konteksnya saling bertentangan, atau yang satuannya tidak dapat dikonversi oleh CamCraft, ditolak dengan pesan yang menyebut namanya, bukan ditebak.
- **File STEP yang tidak menyatakan satuan panjang** tidak pernah dibaca dengan satuan tebakan. Aplikasi desktop menanyakan satuan yang dipakai saat model digambar: **Millimeters (mm)** atau **Inches (in)**. Setelah itu aplikasi mengimpor file dalam satuan tersebut, dan ringkasannya menyatakan `stated at import`. **Cancel** tidak mengimpor apa pun. Pertanyaan itu muncul lagi pada impor berikutnya untuk file tersebut. Skrip atau klien MCP menyatakan satuan dengan `units` (`"mm"` atau `"in"`); tanpa itu impor ditolak. Pemegang pahat atau fixture dari file seperti itu ditolak: ekspor ulang file beserta satuannya.
- **STL** dan **OBJ** tidak membawa satuan. Pembaca file tidak menerapkan skala, sehingga angkanya diambil apa adanya, yaitu sebagai milimeter. Karena itu, model yang diekspor dalam inci masuk 25.4 kali terlalu kecil.
- **Profil DXF dan SVG** adalah gambar kerja 2D yang terletak pada muka atas benda kerja dari suatu setting benda kerja (`import_dxf` dan `import_svg` melalui MCP, `cam.importDxf` dan `cam.importSvg` dalam skrip). DXF menyatakan satuannya dalam `$INSUNITS`. SVG menyatakan ukurannya dalam `width` dan `height` pada elemen `<svg>`: mm, cm, in, pt, pc, atau px (96 px per inci), dengan `viewBox` untuk satuan gambar. Gambar kerja yang tidak menyatakan satu pun dari keduanya ditolak dengan pesan yang menyebut namanya sampai Anda memberikan satuan dari satu satuan gambar (mm atau in); satuan itu tidak pernah ditebak. Sumbu Y pada SVG mengarah ke bawah, sehingga CamCraft membaliknya: gambar kerja tampak seperti di Inkscape atau Illustrator. Busur lingkaran tetap menjadi busur; kurva Bezier dan elips lainnya menjadi garis-garis pendek dengan penyimpangan tidak lebih dari 0.005 mm. Impor menerapkan transformasi grup dan memakai label atau ID grup tingkat teratas sebagai layer sketsa. Akhiran satuan pada ukuran seperti `10MM` dibaca tanpa membedakan huruf besar dan kecil. Untuk SVG tanpa ukuran fisik, berikan `units: "mm"` atau `units: "in"` dalam opsi impor. Untuk SVG yang berukuran, jangan sertakan `units`. Impor melewati teks, gambar raster, clip path, mask, dan marker, serta menghitungnya dalam balasan. Ubah teks menjadi path di editor sebelum Anda mengekspor. Fill dan stroke tidak dibaca: bentuk dengan stroke diimpor sebagai garis tengahnya, bukan sebagai garis kontur stroke tersebut. Untuk memotong garis kontur itu, ubah stroke menjadi path di editor. Style sheet hanya boleh berisi aturan pewarnaan dan teks. File dengan aturan yang menyembunyikan, memindahkan, atau mengubah ukuran suatu bentuk, dengan elemen animasi, atau dengan referensi ke entitas DOCTYPE ditolak dengan pesan yang menyebut namanya: impor tidak pernah memotong bentuk yang oleh editor ditampilkan dengan ukuran berbeda atau tidak ditampilkan.
- **Periksa ukuran setelah setiap impor.** Halaman Stock (benda kerja) melaporkan ukuran dan bentang model. Bandingkan satu dimensi yang Anda ketahui, misalnya pelat 2 in yang seharusnya terbaca 50.8 mm (atau 2.0000 in bila dokumen memakai inci). Hasil yang meleset 25.4 kali berarti satuan file tidak seperti yang diasumsikan.
- **Anggaran facet STEP** adalah jumlah segitiga terbanyak yang boleh dihasilkan satu impor STEP saat tesselasi (bidang isian pada halaman model; argumen `facetBudget` pada `cam.import` dalam skrip). Ini adalah batas kualitas, bukan satuan, tetapi anggaran yang disetel terlalu rendah menghasilkan model yang kasar. Nilai di luar rentang yang diizinkan ditolak dengan pesan yang menyebut namanya, dan anggaran dicatat bersama model hanya bila berbeda dari nilai bawaan.

## Pahat, pustaka pahat, mesin, dan pemegang pahat

- File **pustaka pahat** (`format: camcraft-tools`) memiliki `units` opsional di tingkat teratas. Pembaca hanya menerima `mm` (atau tanpa `units`) dan menolak yang lain ("lengths are mm") (panjang dalam mm). Setiap angka dalam file adalah milimeter, apa pun satuan dokumennya.
- **File mesin** (`.mch`) menyatakan satuan panjangnya sendiri dalam `kinematics.default.units.length`: `mm`, atau `inch` / `inches`. Jika tertulis inci, pembaca mengalikan setiap jarak dan jarak-per-menit dengan 25.4 saat memuat, sehingga jarak gerak sumbu, safe retract, dan angka serupa dinyatakan dalam satuan file dan dipakai dalam milimeter. Lembar properti mesin menampilkan angka sebagaimana dinyatakan dalam file. `units.angle` adalah derajat. Satuan panjang selain mm atau inci menyebabkan file ditolak.
- **Pemegang pahat dan fixture** berupa mesh, sehingga mengikuti aturan model: angka dalam mesh adalah milimeter kecuali file STEP menyatakan lain. File STEP yang tidak menyatakan satuan ditolak di sini. Panjang yang diberikan kepada perintah alat dan MCP adalah milimeter, bukan satuan dokumen.

## Kerangka acuan dan koordinat

1. **Kerangka model.** Koordinat geometri yang diimpor (dalam milimeter, setelah satuan STEP diterapkan).
2. **Kerangka setting benda kerja.** Setiap setting benda kerja dapat memegang komponen secara berbeda: penyelarasan komponennya adalah transformasi kaku dari kerangka model ke dalam setting benda kerja, yang menentukan muka mana yang berada di meja atau tepi mana yang sejajar sumbu X. Benda kerja, WCS, dan fixture milik setting benda kerja ditempatkan dalam kerangka tersebut.
3. **WCS (sistem koordinat kerja).** Setiap setting benda kerja memiliki tepat satu: sebuah titik nol dan sumbu-sumbu. Semua pemilihan yang menetapkannya (peran titik nol, X, Y, Z dari fitur di viewport, atau grid jangkar) mengantrekan perintah yang sama, yang dapat dibatalkan. Ketinggian "from the work offset" (dari titik nol kerja) membaca WCS yang sama ini.
4. **Kata titik nol kerja.** `G54` sampai `G59` hanyalah label yang ditulis post untuk WCS milik setting benda kerja. Mengubahnya tidak memindahkan apa pun; label itu tidak memilih titik nol yang tersimpan. Setting benda kerja tanpa label menulis `G54`. Program satu file yang di dalamnya dua setting benda kerja menulis kata yang sama dengan penempatan berbeda akan ditolak, karena kontrol hanya menyimpan satu register untuk setiap kata.
5. **Kerangka mesin.** Koordinat milik kontrol sendiri. Program ditulis dalam koordinat WCS: post mengurangkan titik nol WCS dari koordinat dunia, dan kontrol menambahkan kembali nilai `G54` yang tersimpan saat program dijalankan. Titik nol mesin adalah apa pun yang Anda tetapkan di kontrol dengan touch-off.

Post meneruskan translasi, serta titik nol kerja yang diputar terhadap sumbu Z pada post dan operasi yang mendukungnya (dihitung langsung ke dalam XY, atau rotasi milik kontrol sendiri). Titik nol kerja yang dimiringkan ditolak dengan pesan yang menyebutkannya. Rotasi terhadap Z juga ditolak bila belum diverifikasi, misalnya pada probing, EDM, pembubutan, sumbu putar, multi-sumbu, dan pekerjaan miring 3+2; di sana gunakan penyelarasan komponen pada setting benda kerja.

**Mengapa titik nol Z penting.** Setiap Z yang ditulis post bersifat relatif terhadap titik nol WCS. Jika titik nol berada di bagian atas benda kerja, kedalaman 5 mm ditulis sebagai `Z-5`; jika berada di meja, potongan yang sama ditulis sebagai Z positif. Lakukan touch-off pada kontrol di tempat Anda meletakkan titik nol WCS, atau program akan bergeser sebesar selisihnya.

## Benda kerja

Benda kerja adalah kotak, silinder, atau solid dari model yang ditempatkan dalam kerangka setting benda kerja, seperti halnya WCS. Titik nol WCS adalah nol yang menjadi acuan penulisan program, sedangkan benda kerja hanyalah bahannya; yang satu tidak menentukan yang lain. Untuk kotak atau silinder yang posisinya lurus dengan sumbu-sumbu setting benda kerja (tidak serong atau miring), memutar komponen tetap mempertahankan kelebihan bahan benda kerja di setiap sisi, sehingga sisi atas tetap di atas. Setting benda kerja kedua dapat, sebagai gantinya, memakai bahan yang disisakan oleh setting benda kerja sebelumnya.

## Sumbu putar dan mesin bubut

- Sudut selalu dalam derajat di mana pun: file mesin, jarak gerak sumbu putar, dan kata program.
- Vektor `axis` pada sumbu putar menyatakan arahnya, dan tanda vektor menyatakan arah positif putarannya: `[1, 0, 0]` berarti A positif memutar pahat mengikuti kaidah tangan kanan terhadap +X, relatif terhadap komponen. Mesin yang berputar ke arah sebaliknya menyatakan `[-1, 0, 0]`, dan post Tormach membalik tanda kata A untuk mesin tersebut.
- Post mesin bubut (Fanuc Lathe, Tormach lathe) memakai X **diameter**: kata X adalah dua kali radius dari sumbu spindel, pada bidang G18 (ZX).

## Kesalahan umum

- Skema atau skrip yang memberi tahu agen satuan yang salah untuk offset pemegang pahat akan membuat pemegang pahat ditempatkan meleset 25.4 kali: angka pada alat dan MCP adalah milimeter, apa pun yang ditampilkan dokumen.
- STL atau OBJ dalam inci yang diimpor tanpa pemeriksaan ukuran (25.4 kali terlalu kecil).
- Mengukur titik nol Z dari tempat yang salah, atau memberi label `G55` pada setting benda kerja padahal `G55` di kontrol belum pernah di-touch-off.
- Membaca angka dalam file mesin sebagai milimeter padahal file menyatakan `inch`.
- Membaca kata X pada mesin bubut sebagai radius.
- Membaca angka dalam pesan penolakan dengan satuan yang salah: periksa satuan yang dinyatakan pesan tersebut.

Lihat juga [Setting benda kerja](@/guide/set-up/setups.md) dan [Posting](@/guide/check-and-post/posting.md).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
