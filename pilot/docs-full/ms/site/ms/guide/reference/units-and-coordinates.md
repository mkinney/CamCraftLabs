+++
title = "Unit dan koordinat"
description = "Unit bagi setiap nombor, dan rangka yang daripadanya setiap koordinat diukur."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Kebanyakan kesilapan unit dan koordinat berpunca daripada andaian bahawa dua nombor berkongsi unit atau sifar yang sama sedangkan tidak. Halaman ini menyenaraikan, bagi setiap jenis nombor dalam CamCraft, unit ukurannya dan dari mana ia diukur.

## Unit dokumen dan unit atur cara

Di dalam CamCraft, setiap panjang sentiasa dalam milimeter. **Unit dokumen** (milimeter atau inci, dipilih dengan tetapan **Program units** pada halaman Post) hanyalah sebuah kanta: ia mengubah cara panjang dan kadar suapan dipaparkan dan ditaip, serta cara mesej memetiknya. Nilai yang ditaip dalam inci ditukar kepada milimeter semasa dimasukkan, dan geometri serta parameter yang disimpan tidak berubah apabila anda menukar kanta itu kembali.

**Unit atur cara** ialah unit yang ditulis oleh pascapemproses, dan ia ialah unit dokumen: setiap pascapemproses diberitahu pilihan itu, bukan sekali-kali pilihan fail data kinematik dan had mesin.

- Kebanyakan pascapemproses menulis atur cara dalam milimeter atau inci. Tetapkan dokumen kepada inci dan jana atur cara dalam inci.
- Pascapemproses Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM dan Sodick LN2W hanya menulis milimeter, dan menolak dokumen inci dengan mesej yang menyebut namanya.
- Pilihan unit akhir pada halaman **Post** ("Program's unit", "Inch (G20)", "mm (G21)") hanya menetapkan kata unit yang ditulis sebelum penamat atur cara oleh pascapemproses yang menyokongnya, supaya pengawal tidak ditinggalkan dalam unit yang satu lagi. Tetapan lalai mengekalkan unit atur cara itu sendiri.

Semak kata unit dan beberapa koordinat atur cara pertama anda sebelum anda menjalankannya.

<a id="imported-models"></a>

## Model yang diimport

- **STEP** mengisytiharkan unit panjangnya dalam fail. CamCraft membacanya sebelum sebarang geometri dibina: milimeter, meter dan awalan SI yang lain, serta unit berasaskan penukaran seperti inci, diskalakan kepada milimeter semasa diimport. Ringkasan import pada baris status menamakan unit itu, contohnya `length unit: in (stated by the file)`. Fail yang konteksnya tidak sepadan, atau yang unitnya tidak dapat ditukar oleh CamCraft, ditolak dengan mesej yang menyebut namanya dan unitnya tidak diteka.
- **Fail STEP yang tidak menyatakan unit panjang** tidak sekali-kali dibaca dalam unit yang diteka. Aplikasi desktop meminta unit yang digunakan untuk melukis model itu: **Millimeters (mm)** atau **Inches (in)**. Kemudian ia mengimport fail dalam unit itu, dan ringkasan menyatakan `stated at import`. **Cancel** tidak mengimport apa-apa. Soalan itu muncul semula pada import fail itu yang seterusnya. Skrip atau klien MCP menyatakan unit dengan `units` (`"mm"` atau `"in"`); tanpanya import ditolak. Pemegang mata alat atau lekapan daripada fail sedemikian ditolak: eksport semula fail itu dengan unitnya.
- **STL** dan **OBJ** tidak membawa unit. Pembacanya tidak menggunakan sebarang skala, jadi nombornya diambil seperti sedia ada, iaitu sebagai milimeter. Oleh itu, model yang dieksport dalam inci tiba 25.4 kali terlalu kecil.
- **Profil DXF dan SVG** ialah lukisan 2D yang terletak pada muka atas bahan kerja sesuatu persediaan (`import_dxf` dan `import_svg` melalui MCP, `cam.importDxf` dan `cam.importSvg` dalam skrip). Fail DXF menyatakan unitnya dalam `$INSUNITS`. Fail SVG menyatakan saiznya dalam `width` dan `height` pada elemen `<svg>`: mm, cm, in, pt, pc atau px (96 px bagi setiap inci), dengan `viewBox` untuk unit lukisan. Lukisan yang langsung tidak menyatakan unit atau saiz sedemikian ditolak, dengan mesej yang menamakannya, sehingga anda memberikan unit bagi satu unit lukisan (mm atau in); unit itu tidak sekali-kali diteka. Paksi Y dalam SVG menghala ke bawah, jadi CamCraft membalikkannya: lukisan kelihatan sama seperti dalam Inkscape atau Illustrator. Lengkok bulat kekal sebagai lengkok; lengkung Bezier dan elips lain menjadi garis pendek dalam had 0.005 mm. Import menggunakan transformasi kumpulan dan menggunakan label atau ID kumpulan peringkat teratas sebagai lapisan lakaran. Akhiran unit bagi saiz seperti `10MM` dibaca tanpa mengira huruf besar atau kecil. Untuk SVG tanpa saiz fizikal, berikan `units: "mm"` atau `units: "in"` dalam pilihan import. Untuk SVG yang mempunyai saiz, tinggalkan `units`. Import melangkau teks, imej, laluan klip, topeng dan penanda, serta mengira bilangannya dalam balasan. Tukarkan teks kepada laluan dalam editor sebelum anda mengeksport. Isian dan lejang tidak dibaca: bentuk yang mempunyai lejang diimport sebagai garis tengahnya, bukan sebagai garis bentuk lejang itu. Untuk pemotongan garis bentuk tersebut, tukarkan lejang kepada laluan dalam editor. Helaian gaya hanya boleh mengandungi peraturan cat dan teks. Fail yang mempunyai peraturan yang menyembunyikan, mengalihkan atau mengubah saiz sesuatu bentuk, mempunyai elemen animasi, atau mempunyai rujukan kepada entiti DOCTYPE ditolak dengan mesej yang menamakannya: import tidak sekali-kali menghasilkan pemotongan bagi bentuk yang dipaparkan oleh editor pada saiz berbeza atau yang tidak dipaparkannya.
- **Periksa saiz selepas setiap import.** Halaman Stock melaporkan saiz dan jangkauan model. Bandingkan satu dimensi yang anda ketahui, contohnya plat 2 in yang sepatutnya terbaca 50.8 mm (atau 2.0000 in jika dokumen dalam inci). Keputusan yang tersasar 25.4 kali ganda bermakna unit fail itu bukan seperti yang dianggap.
- **Had faset STEP** ialah bilangan segi tiga paling banyak yang boleh dihasilkan oleh satu import STEP semasa teselasi (medan pada halaman model; argumen `facetBudget` bagi `cam.import` dalam skrip). Ia ialah had kualiti, bukan unit, tetapi had yang ditetapkan terlalu rendah menghasilkan model yang kasar. Nilai di luar julat yang dibenarkan ditolak dengan mesej yang menamakannya, dan had itu direkodkan bersama model hanya apabila ia berbeza daripada nilai lalai.

## Mata alat, pustaka data mata alat, mesin dan pemegang mata alat

- Fail **pustaka data mata alat** (`format: camcraft-tools`) mempunyai `units` peringkat teratas yang pilihan. Pembaca hanya menerima `mm` (atau tiada `units`) dan menolak apa-apa yang lain ("lengths are mm" (panjang adalah dalam mm)). Setiap nombor dalam fail adalah dalam milimeter, tanpa mengira unit dokumen.
- **Fail mesin** (`.mch`) menyatakan unit panjangnya sendiri dalam `kinematics.default.units.length`: `mm`, atau `inch` / `inches`. Apabila fail menyatakan inci, pembaca mendarabkan setiap jarak dan jarak seminit dengan 25.4 semasa memuatkan, jadi jarak gerakan paksi, tarik balik selamat dan nombor yang serupa dinyatakan dalam unit fail dan digunakan dalam milimeter. Helaian sifat mesin memaparkan nombor seperti yang dinyatakan dalam fail. `units.angle` adalah dalam darjah. Unit panjang selain mm atau inci menyebabkan fail ditolak.
- **Pemegang mata alat dan lekapan** ialah jejaring, jadi ia mengikut peraturan model: nombor dalam jejaring adalah dalam milimeter melainkan fail STEP menyatakan sebaliknya. Fail STEP yang tidak menyatakan unit ditolak di situ. Panjang yang diberikan kepada arahan alat perisian (tool) dan MCP adalah dalam milimeter, bukan unit dokumen.

## Kerangka dan koordinat

1. **Kerangka model.** Koordinat geometri yang diimport (dalam milimeter, selepas unit STEP digunakan).
2. **Kerangka persediaan.** Setiap persediaan boleh memegang bahagian dengan cara berbeza: penjajaran bahagiannya ialah transformasi tegar daripada kerangka model ke dalam persediaan, untuk menentukan muka yang mana berada di atas meja atau tepi yang mana selari dengan X. Bahan kerja, WCS dan lekapan bagi persediaan diletakkan dalam kerangka itu.
3. **WCS (sistem koordinat bahan kerja).** Setiap persediaan memiliki tepat satu: titik asal dan paksi-paksi. Pilihan yang menetapkannya (peranan titik asal, X, Y, Z daripada ciri pada port pandang, atau grid sauh) semuanya memasukkan perintah boleh buat asal yang sama ke dalam baris gilir. Ketinggian "from the work offset" (daripada ofset titik sifar bahan kerja) membaca WCS yang sama ini.
4. **Kata ofset titik sifar bahan kerja.** `G54` hingga `G59` hanyalah label yang ditulis oleh pascapemproses untuk WCS persediaan. Menukarnya tidak menggerakkan apa-apa; ia tidak memilih mana-mana titik asal yang disimpan. Persediaan tanpa label menulis `G54`. Atur cara satu fail yang di dalamnya dua persediaan menulis kata yang sama dengan kedudukan berbeza akan ditolak, kerana pengawal menyimpan satu daftar bagi setiap kata.
5. **Kerangka mesin.** Koordinat milik pengawal sendiri. Atur cara dinyatakan dalam sebutan WCS: pascapemproses menolak titik asal WCS daripada koordinat dunia, dan pengawal menambah semula nilai `G54` yang disimpannya semasa atur cara dijalankan. Sifar mesin ialah apa sahaja yang anda tetapkan dalam pengawal melalui sentuhan penentuan sifar (touch off).

Pascapemproses membawa translasi, serta ofset titik sifar bahan kerja yang diputar mengelilingi Z pada pascapemproses dan operasi yang menyokongnya (digabungkan terus ke dalam XY, atau putaran milik pengawal sendiri). Ofset titik sifar bahan kerja yang condong ditolak dengan mesej yang menamakannya. Putaran mengelilingi Z juga ditolak di tempat yang ia tidak disahkan, contohnya pemeriksaan dengan prob, EDM, kerja larik, kerja putar, kerja berbilang paksi dan kerja condong 3+2; gunakan penjajaran bahagian bagi persediaan di situ.

**Mengapa sifar Z penting.** Setiap Z yang ditulis oleh pascapemproses adalah relatif kepada titik asal WCS. Jika titik asal berada di bahagian atas bahan kerja, kedalaman 5 mm ditulis sebagai `Z-5`; jika ia berada di atas meja, pemotongan yang sama ditulis sebagai Z positif. Lakukan sentuhan penentuan sifar (touch off) pada pengawal di tempat anda meletakkan titik asal WCS, jika tidak atur cara akan teranjak sebanyak perbezaan itu.

## Bahan kerja

Bahan kerja ialah kotak, silinder atau pepejal daripada model yang diletakkan dalam kerangka persediaan, sama seperti WCS. Titik asal WCS ialah sifar yang menjadi asas penulisan atur cara, dan bahan kerja hanyalah bahan; satu tidak menentukan yang lain. Bagi kotak atau silinder yang berdiri bersudut tepat dengan persediaan, memusingkan bahagian mengekalkan basi bahan kerja pada setiap sisi, jadi bahagian atas kekal di atas. Persediaan kedua boleh sebaliknya mengambil bahan yang ditinggalkan oleh persediaan sebelumnya.

## Paksi putar dan mesin larik

- Sudut adalah dalam darjah di mana-mana: fail mesin, jarak gerakan paksi putar dan kata atur cara.
- Vektor `axis` bagi paksi putar memberikan arah paksi itu, dan tanda vektor itu menentukan arah putaran positifnya: `[1, 0, 0]` bermakna A positif memutarkan mata alat mengikut peraturan tangan kanan mengelilingi +X relatif kepada bahagian. Mesin yang berputar ke arah sebaliknya menyatakan `[-1, 0, 0]`, dan pascapemproses Tormach menterbalikkan tanda kata A untuknya.
- Pascapemproses mesin larik (Fanuc Lathe, Tormach lathe) menggunakan X **diameter**: kata X ialah dua kali jejari dari paksi pengumpar, dalam satah G18 (ZX).

## Kesilapan biasa

- Skema atau skrip yang memberitahu ejen unit yang salah untuk ofset pemegang alat akan menyebabkan pemegang itu diletakkan tersasar 25.4 kali ganda: nombor alat perisian (tool) dan MCP adalah dalam milimeter, tanpa mengira apa yang dipaparkan oleh dokumen.
- STL atau OBJ dalam inci yang diimport tanpa pemeriksaan saiz (25.4 kali ganda terlalu kecil).
- Mengukur sifar Z dari tempat yang salah, atau melabelkan persediaan sebagai `G55` sedangkan `G55` pada pengawal tidak pernah ditetapkan melalui sentuhan penentuan sifar (touch off).
- Membaca nombor dalam fail mesin sebagai milimeter apabila fail itu menyatakan `inch`.
- Membaca kata X mesin larik sebagai jejari.
- Membaca nombor dalam mesej penolakan dengan unit yang salah: periksa unit yang dinyatakan oleh mesej itu.

Lihat juga [Persediaan](@/guide/set-up/setups.md) dan [Pascapemprosesan](@/guide/check-and-post/posting.md).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
