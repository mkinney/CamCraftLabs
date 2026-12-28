+++
title = "Persediaan"
description = "Bahan kerja, ofset titik sifar bahan kerja, mesin, pascapemproses dan lekapan, bagi setiap persediaan."
weight = 1
aliases = ["guide/setups/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Satu persediaan menyimpan bahan kerja, ofset titik sifar bahan kerja, mesin, pascapemproses, lekapan dan mata alat untuk satu pengapitan. **Create first setup** (Setup > Setups) menjadikan bahan kerja dan ofset titik sifar bahan kerja dokumen sebagai persediaan yang eksplisit. **New setup** menambah satu lagi. Persediaan kosong tanpa mesin yang diwarisi menggunakan mesin **Set as default** daripada Machines Library. Operasi yang gagal dan yang dinyahaktifkan (suppressed) turut dikira. **Issues** menerangkan lalai yang dilangkau atau ditolak semasa persediaan itu berada dalam projek yang dibuka dan tidak mempunyai mesin.

## Persediaan dalam pelayar projek

Setiap persediaan muncul dalam pelayar projek. Klik baris persediaan itu sendiri {{ <icon name="tree-setup" /> }} untuk halaman **Settings** persediaan itu: sama ada ia persediaan aktif, dari mana bahan kerjanya datang, bagaimana bahagian itu dijajarkan, dan label WCS yang ditulis oleh pascapemproses. Di bawahnya ialah baris-baris persediaan itu:

- {{ <icon name="tree-wcs" /> }} **WCS:** ofset titik sifar bahan kerja bagi persediaan.
- {{ <icon name="tree-stock" /> }} **Stock:** bahan kerja bagi persediaan.
- {{ <icon name="tree-op-group" /> }} **Operations:** operasi bagi persediaan.
- {{ <icon name="tree-machine" /> }} **Machine:** mesin bagi persediaan. Ia boleh mengikut mesin dokumen atau membawa mesinnya sendiri. **Load machine (.mch)** memuatkan fail mesin. Dalam pelayar, fail mesin atau pascapemproses yang anda muatkan kekal sepanjang sesi dan ditandakan **(this session)** dalam senarai. Memuatkan fail yang nama mesinnya sudah digunakan, dengan teks yang berbeza, akan ditolak dan yang asal kekal tersedia. Satu fail mesin atau pascapemproses yang melebihi 32 MiB ditolak sebelum pelayar membacanya. Pada mesin yang memusingkan benda kerja pada paksi atau meja putar, halaman ini juga menyatakan titik asal WCS persediaan dari pangsi putar, yang diperlukan oleh pascapemproses: lihat [Ayunan pengindeksan](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** pascapemproses yang digunakan oleh persediaan untuk menulis: pascapemproses terbina dalam, atau **Load post (.cps)** untuk skrip anda sendiri.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** ragum, pengapit dan peralatan lain untuk memegang benda kerja, yang diimport atau diletakkan daripada pustaka lekapan. Lihat [Kaedah memegang benda kerja dan lekapan](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** mata alat yang digunakan oleh operasi persediaan ini, mengikut urutan pertukaran.

![Gambaran keseluruhan persediaan CamCraft yang menunjukkan pepohon pelayar projek, bahagian, garis bentuk bahan kerja, ofset titik sifar bahan kerja, dan laluan mata alat pemotong 2D yang dijana](../../../images/guide/setup-overview.png)

## Kumpulan dalam pelayar projek

Dalam pelayar projek, model boleh disusun dalam **kumpulan model** yang kekal. Satu kumpulan mempunyai kunci yang stabil (`ModelGroup1`, `ModelGroup2`, ...) yang tidak pernah berubah dan label paparan yang boleh anda namakan semula. Satu model tergolong dalam paling banyak satu kumpulan, dan kumpulan tidak menyimpan sebarang geometri: ia tidak pernah menjadi sumber bagi operasi, dan ia tidak mengubah bahan kerja, simulasi atau output pascapemproses.

Klik kanan pada model dan, di bawah **Group**, pilih **Add to group…** (ia menawarkan **New model group…** dan kumpulan sedia ada), **Move to group…** atau **Remove from group**. Klik kanan pada baris kumpulan untuk **Rename**, **Add models…**, **Hide group** atau **Show group**, dan **Delete group (keep models)**. Baris kumpulan membuka halaman Model Group; ia memilih kumpulan dan bukan ahlinya. Togol kembang pada baris itu menunjukkan atau menyembunyikan ahli. **Hide group** menyembunyikan ahli dalam pandangan sebagai tambahan kepada ikon mata setiap model itu sendiri, jadi model yang telah anda sembunyikan kekal tersembunyi apabila kumpulan ditunjukkan semula. Memadamkan kumpulan akan mengekalkan modelnya, dan membuat asal pemadaman model akan meletakkannya semula di tempatnya dalam kumpulannya.

Kumpulan disimpan dalam fail projek, dan fail tanpa kumpulan tidak berubah. Alat MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` dan `remove_model_from_group` melakukan perkara yang sama seperti pelayar projek, setiap satu sebagai satu langkah buat asal. Transformasi, salinan, tatasusunan dan kumpulan bersarang bagi kumpulan bukan sebahagian daripada keluaran ini.

<a id="place-a-dxf-profile"></a>

## Letakkan profil DXF

Lukisan DXF ialah profil pada bahan kerja bagi satu persediaan, bukan model pepejal. Cipta bahan kerja dahulu. Pada halaman **Stock**, buka **DXF profiles** dan pilih **Add DXF profile…**. Dalam aplikasi desktop, anda juga boleh menjatuhkan satu fail `.dxf` ke atas tetingkap untuk mengimportnya ke bahan kerja persediaan aktif. Penjatuhan tanpa bahan kerja ditolak: "make a stock first (Setup > Stock)" (cipta bahan kerja dahulu). Penjatuhan dalam pelayar ditolak; gunakan aplikasi desktop untuk aliran kerja ini.

Arahan automasi `import_dxf` (MCP) dan `cam.importDxf(path, { setup, units, join_tol, name })` (skrip) meletakkannya pada permukaan atas bahan kerja di titik asal bahan kerja. Bagi bahan kerja berbentuk kotak dan silinder, titik asal itu ialah pusat XY. Bahan kerja yang dialihkan atau diubah saiznya membawa profilnya bersama.

Setiap baris profil mempunyai **Profile X**, **Profile Y** dan **Profile angle (deg)**. Pilih **Place profile** untuk menggunakan peletakan, **Hide profile** atau **Show profile** untuk menukar keterlihatan, atau **Delete profile** untuk membuangnya. Contohnya, X 10 mm, Y 5 mm dan sudut 90 meletakkan lukisan itu 10 mm melintang dan 5 mm sepanjang muka bahan kerja, dipusingkan suku pusingan. Setara automasinya ialah `move_dxf_profile`. Profil kekal pada muka tersebut; ia tidak mempunyai pergerakan Z yang berasingan. Import, peletakan dan pemadaman boleh dibuat asal; penyembunyian ialah keadaan paparan.

Lukisan tanpa unit menunggu di **DXF units**, dengan menunjukkan lebar dan tingginya mengikut kedua-dua bacaan. Pilih **Millimeters** atau **Inches** berdasarkan unit yang dimaksudkan bagi lukisan itu. **Cancel** tidak meletakkan apa-apa; CamCraft tidak pernah meneka unit. Automasi menolak import sehingga unit dinyatakan. Baca ringkasan import untuk item DXF yang dilangkau.

Dua kecacatan lukisan tidak lagi menyebabkan seluruh garis bentuk hilang. Bucu polyline yang berulang (segmen panjang sifar) dilangkau dan dikira dalam ringkasan import sebagai "zero-length polyline segment" (segmen polyline panjang sifar), sedangkan dahulu ia menyebabkan lukisan itu ditolak. Garisan atau lengkok yang hujung-hujungnya berada dalam toleransi cantuman ditolak secara bersendirian, dengan mesej yang menyebut namanya, dan jirannya bercantum hanya di tempat hujung mereka sendiri berada dalam toleransi itu, jadi bahagian lain garis bentuk tertutup mengekalkan gelungnya dan jurang yang lebih lebar kekal terbuka.

**Edit rantaian sesuatu profil.** Setiap baris profil DXF atau SVG pada halaman Stock mempunyai dua tindakan, iaitu perintah boleh buat asal yang sama seperti alat MCP. Tandakan rantaian, taip lapisan sasaran dan pilih **Move chains to layer**: nama lapisan baharu akan mewujudkan lapisan itu. **Split into parts** menukar profil itu kepada satu profil bagi setiap bahagian. Penolakan ("DXF profile chains not moved: ..." atau "DXF profile not split: ...") dipaparkan pada halaman dan tidak mengubah apa-apa: contohnya nama lapisan yang kosong, tiada rantaian ditandakan, atau profil yang hanya satu bahagian.

Import DXF mengembangkan blok. Setiap INSERT meletakkan garisan, lengkok, bulatan, splin dan elips bagi bloknya. Penempatan itu boleh mengalih, memutar, menskala dan mencerminkan blok, serta boleh mengulanginya dalam baris dan lajur. Blok bersarang dibaca sehingga 8 aras. Skala yang tidak sama, serta splin dan elips pada setiap saiz yang diletakkan, menjadi lengkok tangen dalam lingkungan 1 µm. Blok yang mengandungi dirinya sendiri, blok yang tiada dan salinan yang terlalu banyak ditolak dengan mesej yang menyebut namanya. Fail rosak yang menyembunyikan rekod MPOLYGON atau rekod permukaan 3D dalam keratan tanpa geometri akan ditolak, bukan dibaca tanpa rekod itu.

**Operasi yang disokong:** 2D Contour, 2D Chamfer, Trace dan Engrave boleh menjana daripada seluruh profil atau daripada rantaian atau lapisan yang dipilih. Serong memerlukan rantaian tertutup. 2D Pocket, 2D Adaptive dan 2D Offset memerlukan rantaian tertutup atau lapisan yang dipilih, dan menolak seluruh profil sebagai sumbernya. Slot dan Trochoidal slot memerlukan satu rantaian yang dipilih; Wire Contour memerlukan satu rantaian tertutup yang dipilih. Setiap jenis mengekalkan pemeriksaan mata alat, bahan kerja dan geometrinya sendiri. Jenis lain menolak penjanaan daripada profil dengan mesej yang menyebut namanya. Lihat [profil DXF](@/guide/operations/operations-2d.md#dxf-profiles) untuk had pengisaran yang selebihnya. Operasi 3D memerlukan model pepejal. Ketinggian atas model dan bawah model tidak mempunyai nilai bagi profil; gunakan rujukan bahan kerja atau rujukan tetap.

**Perubahan fail yang tidak serasi dengan versi lama:** profil memerlukan format projek versi 71 atau lebih baharu. Binaan yang hanya membaca versi 70 atau lebih lama akan menolak fail yang lebih baharu, bukannya membuka persediaan tanpa profilnya. Simpan salinan yang lebih lama jika anda perlu kembali kepada binaan yang lebih lama.

## Teks bertaip sebagai bentuk garis luar

Teks garis luar menghasilkan bentuk huruf tertutup dalam fon **TrueType**. Ia berbeza daripada lejang satu garisan yang digunakan untuk mengukir teks. Gelung dalam sesuatu huruf, seperti lubang pada O, kekal sebagai lubang. Bentuk-bentuk itu disimpan dalam projek sebagai profil pada bahagian atas bahan kerja persediaan; fon tidak diperlukan untuk membuka semula profil itu.

Belum ada dialog fon garis luar atau pemilih fon pada versi desktop. Cipta bahan kerja dahulu, kemudian gunakan [ejen MCP](@/guide/automate/mcp.md) yang disambungkan kepada aplikasi untuk memanggil `insert_outline_text`. Contohnya, argumen alat di bawah meletakkan hujung kiri garis dasar 10 mm melintang dan 5 mm di sepanjang bahagian atas bahan kerja dari titik asalnya. Gantikan laluan fon dengan fail pada komputer yang menjalankan CamCraft:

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

`height` ialah ketinggian huruf besar fon dalam mm, daripada 0.5 hingga 1000. `angle` memutar garis dasar mengikut lawan arah jam dalam darjah apabila dilihat dari atas. `letter_spacing` menambah jarak dalam mm antara huruf. Gunakan fail `.ttf` atau fail `.otf` dengan garis luar TrueType. Garis luar CFF, koleksi fon, aksara yang tiada, garis luar yang bersilang atau bersentuhan, dan teks kosong ditolak dengan mesej yang menyebut namanya. Persediaan itu mesti mempunyai bahan kerja.

Hasilnya muncul bersama **DXF profiles** yang lain pada halaman Stock. Gunakan **Profile X**, **Profile Y**, **Profile angle (deg)** dan **Place profile** untuk mengalihkannya seperti yang diterangkan di atas. Penyisipan ialah satu langkah buat asal. Menyimpan projek mengekalkan bentuk tertutup itu. Operasi profil yang disokong dan hadnya di atas turut terpakai pada teks garis luar, termasuk peraturan pertindihan kawasan yang disampel untuk 2D Chamfer. Contohnya, 2D Contour boleh mengikut garis luar huruf, atau 2D Chamfer boleh menyerongkan tepi tertutupnya; kedua-dua operasi itu tidak menganggap garis luar sebagai bahagian pepejal dan tidak memberikan kebenaran untuk membuat pemotongan pada bahagian yang dikekalkan. 2D Pocket, Adaptive atau Offset mengosongkan kawasan rantaian tertutup huruf yang dipilih. Gelung dalam sesuatu huruf (contohnya pada "O") ialah pulau hanya apabila ia turut dipilih.

## Teks bertaip untuk ukiran

Taip teks pada halaman operasi Engrave: lihat [Engrave: Teks bertaip](../../operations/operations-2d/#typed-text). Pada halaman **Stock**, dalam kumpulan profil, **Add text…** membuka borang yang sama. **Insert text** menghasilkan profil yang boleh dibuat asal; pilihnya sebagai **Source** bagi operasi Engrave. Butang itu dinyahdayakan selagi persediaan tidak mempunyai bahan kerja, dan teks yang ditolak kekal dalam borang untuk anda betulkan. Membuka atau memulakan projek lain akan mengosongkan draf teks.

## Model terpaut

Import model daripada fail pada versi desktop merekodkan pautan kepada fail sumber itu. Apabila fail itu berubah, CamCraft mengimportnya semula melalui perintah import biasa. Ini mengekalkan identiti model dan menjadikan laluan alat yang bergantung padanya lapuk. Jana semula dan sahkan kerja itu selepas sumber berubah. Secara lalai, tiada apa-apa dijana atau dipascaproses secara automatik. Import itu ialah satu langkah buat asal. Buat asal mengekalkan model lama sehingga fail itu berubah sekali lagi. Fail yang hilang atau tidak boleh dibaca mengekalkan model dan melaporkan masalah itu pada baris status.

Untuk membuat laluan alat mengikut perubahan tanpa klik, hidupkan **Regenerate toolpaths when a linked model changes** pada halaman **Tools and import** dalam **Settings**. Ia dimatikan secara lalai. Apabila ia dihidupkan, CamCraft menunggu sehingga fail itu tidak berubah selama kira-kira satu saat, mengimportnya semula, dan kemudian menjana semula operasi yang dijadikan Stale oleh perubahan itu, seperti yang dilakukan oleh **Regenerate all stale**. Operasi yang sudah Stale sebelum perubahan itu dibiarkan untuk anda uruskan. Operasi yang tidak boleh dijana semula mengekalkan laluan alat lamanya, kekal Stale dan dinamakan pada baris status. Tiada apa-apa dipascaproses atau disimpan. Penjanaan semula itu ialah langkah buat asal tersendiri selepas import. Jika fail itu berubah semasa penjanaan semula sedang berjalan, CamCraft membiarkannya selesai, kemudian mengimport fail itu dan menjana semula sekali lagi.

Model daripada fail `.sc` SolidCraft mengekalkan pilihannya merentas import semula sedemikian jika boleh. Pilihan muka atau tampalan mengikut muka yang mempunyai nama SolidCraft yang sama, dan pilihan rantaian tepi mengikut rantaian yang terletak antara muka-muka bernama sama pada setiap sisi. Sesuatu pilihan hanya mengikut apabila nama-nama itu tidak meninggalkan sebarang keraguan. Pilihan yang tidak dapat mengikut kekal seperti asal, laporan import semula menamakannya (tepi dinamakan, contohnya, sebagai `edge 'F2:bottom | F2:side:a'`), operasi itu dipaparkan sebagai memerlukan semakan, dan penjanaan masih menolak pilihan yang hilang itu dengan mesej yang menyebut namanya.

**Save As** ke dalam folder lain mengekalkan setiap pautan relatif pada fail yang sama. Sebelum penyimpanan, CamCraft menulis semula setiap pautan relatif secara relatif kepada folder baharu (`parts/x.stl` yang disimpan dari `old/` ke dalam `new/` menjadi `../old/parts/x.stl`), sebagai satu langkah buat asal yang memasuki sejarah hanya apabila penyimpanan berjaya. Penyimpanan yang gagal memulihkan pautan asal. Pautan mutlak dan penyimpanan ke dalam folder yang sama tidak berubah, begitu juga penyimpanan pertama projek yang belum pernah disimpan. Pautan yang tidak boleh ditulis secara relatif (fail pada pemacu lain, atau folder yang tidak boleh dibaca) menjadi laluan mutlak. Tetingkap, skrip `cam.save` dan MCP `save_project` semuanya melakukan perkara ini, dan baris status menyatakan bilangan pautan yang telah ditulis semula.

Untuk menghentikan kemas kini, klik kanan model dalam pelayar dan pilih **Unlink from** diikuti nama failnya. Buat asal memulihkan pautan itu. MCP `set_model_link` boleh memautkan kepada laluan lain atau mengosongkan pautan. Fail sumber yang dialihkan memerlukan pautan baharu; belum ada kawalan Link to file dalam tetingkap. Lihat [membuka fail daripada baris perintah](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Ofset titik sifar bahan kerja

Setiap persediaan memiliki satu sistem koordinat bahan kerja {{ <icon name="tree-wcs" /> }}. G54 hingga G59 hanyalah label yang ditulis oleh pascapemproses untuknya. Ketinggian yang diukur daripada ofset titik sifar bahan kerja membaca ofset persediaan itu.

Pada halaman WCS, **Pick markers in viewport** menerima penanda kotak, bucu bahagian dan pusat tepi bulat. Penanda kotak diberi keutamaan apabila titik bertindih. Klik pada bucu bahagian meletakkan titik asal di situ; tepi bulat memberikan pusatnya.

Pada persediaan pengisaran, halaman WCS menyahdayakan **Tilt about X (roll)**, **Tilt about Y (pitch)** serta butang **Turn X+**, **Turn X-**, **Turn Y+** dan **Turn Y-**, kerana pemotongan pengisaran dibuat di sepanjang Z mesin dan penjanaan menolak ofset titik sifar bahan kerja yang dicondongkan daripada Z. Satu petunjuk merujuk kepada **Part alignment** pada halaman Setup, yang memutar bahagian sebagai ganti. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** dan **Level** kekal aktif. Nilai yang ditaip digunakan apabila anda meninggalkan medannya, sebagai satu langkah buat asal. Pada mesin larik, medan condong dan kesemua enam butang putar kekal aktif. Jika ofset titik sifar bahan kerja pengisaran yang sedia ada sudah condong, halaman memberi amaran bahawa penjanaan akan menolaknya: klik **Level**, kemudian putarkan bahagian dengan Part alignment.

Kawalan penjajaran persediaan boleh menjajarkan bahagian daripada muka, paksi, tiga titik atau dinding silinder. Untuk silinder, pilih **Pick wall**, pilih dinding melengkungnya, pilih paksi sasaran serta sudut atau terbalikan pilihan, kemudian pilih **Apply cylinder**. **Place origin** boleh menggunakan kotak bahan kerja, kotak model atau bucu yang dipilih sambil mengekalkan putaran WCS. Perubahan ini boleh dibuat asal. MCP menyediakan arahan silinder dan titik asal yang sama.

Apabila satu paksi ofset titik sifar bahan kerja diterbalikkan, halaman WCS memaparkan penolakan pascapemproses bagi terbalikan itu jika pascapemproses menolaknya. Halaman itu menyatakan bahawa atur cara dicerminkan hanya apabila pascapemproses membenarkan terbalikan itu. Jika tiada paksi diterbalikkan, halaman itu tidak memaparkan sebarang nota terbalikan.

Face, Contour, Pocket dan 2D Adaptive boleh menjana ciri yang dipilih dalam persediaan pengisaran yang dijajarkan. **3D Pocket**, **3D Adaptive** dan **3D Finish** juga berfungsi di situ, termasuk kawalan kawasan dan sempadan yang dipilih dalam rangka persediaan. Kawalan kawasan tambahan pada jenis 2D, condong yang digabungkan dengan pilihan dan jenis operasi yang belum disahkan masih menerima penolakan yang menyebut namanya. Kekalkan setiap pilihan bersama persediaan yang dimaksudkan; menukar penjajaran menjadikan laluan yang terjejas lapuk.

<a id="carrying-stock-to-the-next-setup"></a>

## Membawa bahan kerja ke persediaan seterusnya

**New setup** dengan **Carry stock and WCS over** ditandakan memulakan persediaan baharu daripada salinan bahan kerja dan penempatan ofset titik sifar bahan kerja milik persediaan aktif; letakkan semula salinan itu untuk menggambarkan cara bahagian diapit semula.

Salinan itu dibuat satu kali sahaja. Jika bahan kerja persediaan pertama kemudian dibesarkan dan persediaan baharu masih menggunakan salinannya sendiri yang belum disunting, pascapemproses ditahan: mesej menamakan kedua-dua persediaan dan sejauh mana bahan kerja yang lebih besar itu melepasi salinan. Tetapkan semula bahan kerja persediaan baharu, atau biarkan ia mengambil apa yang ditinggalkan oleh persediaan sebelumnya. Salinan kepada salinan dibandingkan dengan bahan kerja pertama yang menjadi puncanya. Bahan kerja yang anda tetapkan sendiri tidak dibandingkan.

Pada halaman Settings bagi mana-mana persediaan selepas yang pertama, sumber bahan kerja boleh sebaliknya ialah apa yang ditinggalkan oleh persediaan sebelumnya. Pengesahan, pemesinan baki dan pemeriksaan lekapan bagi persediaan itu kemudian melihat bahan yang ditinggalkan oleh persediaan terdahulu, bukan bahan kerja mentah. CamCraft menolak pilihan itu dengan menyebut namanya apabila ia tidak dapat mengesahkan pembawaan tersebut, contohnya antara persediaan pada mesin yang berlainan.

Persediaan dari sisi boleh membawa bahan kerja terdahulu melalui sebarang pusingan pada X, Y atau Z, bukan hanya pusingan suku (90 darjah): condong trunnion 30 darjah dan pusingan serong turut membawanya. Yang masih ditolak, dengan menyebut namanya, ialah pembawaan antara persediaan pada mesin yang berlainan, pusingan yang mencerminkan bahagian, pembawaan pada mesin yang bukan mesin kisar, dan pusingan condong pada bahan kerja yang dipegang oleh enjin medan. Bagi pembawaan dari sisi, simulasi lajur mengekalkan hul yang konservatif: ia boleh mengekalkan bahan tambahan, tetapi tidak sekali-kali membuang bahan hanya kerana persediaan dipusingkan. Baca nota pembawaan dalam laporan pengesahan.

Apabila sejarah pemotongan terlalu besar untuk dibaca dengan tepat (bilangan lajur didarab dengan bilangan pemotongan melebihi sepuluh juta), seperti selepas larikan kasar ke atas seluruh model, persediaan dari sisi dibawa sebagai hul lajur dan tidak ditolak. Hul itu tidak pernah lebih kecil daripada jasad dan paling banyak satu sel lebih besar pada muka yang dipusingkan, dan pemotongan selepas pusingan itu dimasukkan ke dalam lajur. Persediaan seterusnya tidak lagi dinilai terhadap blok mentah, jadi pemeriksaan pemegang alat dan batangnya tidak menandakan bahan yang belum dipotong sebagai bahagian. Sebarang penolakan lain terhadap bacaan tepat, seperti geometri tidak terhingga, masih menolak dengan menyebut namanya.

Bahan kerja kotak yang menyimpan sejarah pemotongannya juga mengekalkan dinding dan rongga yang telah dimesin melalui pusingan dari sisi, sama ada pusingan suku atau tidak, bukan hanya ketinggian lajur. Pembawaan itu mengekalkan geometri sapuan mata alat dan membaca selang bahan yang berasingan di sepanjang lajur baharu, dan pemotongan kemudian, keratan bahan kerja serta pusingan seterusnya mengekalkannya. Pemeriksaan lekapan menggunakan selang tersebut, jadi lekapan boleh menyentuh dinding yang telah siap atau berada di dalam rongga tanpa perlanggaran palsu. Pemotongan kemudian yang menembusi bahagian masih dikesan.

Keputusan penilaian mengekalkan pemotongan terlebih ke dalam bahagian yang dipotong sebelum pusingan, walaupun hul itu menyembunyikannya dalam pandangan baharu. Ia mengambil kira serongan, penyahgerigisan dan tanda yang diisytiharkan oleh persediaan yang ditinggalkan sebelum mengekalkan pemotongan terlebih, termasuk apabila persediaan seterusnya bermula daripada blok baharu. Pemotongan yang lebih dalam daripada kemasan yang diisytiharkan kekal sebagai pemotongan terlebih; persediaan kemudian tidak boleh memadamkannya.

## Bahan kerja mentah sahaja

Bahan kerja yang dibuat daripada model boleh berupa tuangan atau bahan kasar (blank) yang sudah berada lebih rendah daripada bahagian semasa ia masuk. Tandakan **The source model is raw stock only (not judged as the part)** pada halaman Stock apabila model sumber ialah bahan kasar itu dan bahagian siap mempunyai modelnya sendiri. Pemeriksaan pemotongan terlebih oleh pascapemproses kemudian tidak menilai model sumber sebagai bahagian. Operasi yang memesin model sumber menilainya semula. CamCraft menyatakan dengan menyebut nama apabila sesuatu tanda tidak lagi sepadan dengan modelnya.

Dengan tanda itu dihidupkan, bahan kerja yang sudah berada lebih rendah daripada bahagian pada ketinggian masuknya masih menahan pascapemproses, sebagai pemotongan terlebih. Untuk menerima bahan kerja itu bagi sesi ini, akui kekurangan yang diwarisi: pascapemproses kemudian membandingkan bahan kerja yang diterimanya dengan bahan kerja yang ditinggalkan oleh atur cara, pada grid simulasi yang sama, dan melaporkan sebagai nota bilangan sel yang kekal pada ketinggian masuknya, kedalaman paling teruk dan lokasinya. Kekurangan yang baharu atau lebih dalam masih menahan pascapemproses. Pengakuan itu boleh dibuat melalui MCP: `set_raw_stock_only` dengan `report_inherited_deficits`. Ia kekal untuk sesi ini sahaja; membuka projek mengosongkannya dan mengekalkan tanda itu.

Pengakuan itu mempunyai skop yang sempit. Ia melaporkan kekurangan yang tidak berubah hanya untuk satu persediaan tegak pada enjin bahan kerja lajur. Ia tidak mengosongkannya dalam kes berikut:

- penelusuran bahan kerja merangkumi lebih daripada satu persediaan;
- operasi yang dirancang menggunakan pemotong potongan bawah;
- atur cara mempunyai obor pemotong: obor itu membuang bahan yang tidak pernah dilihat oleh bahan kerja lajur;
- kuar sentuh dijalankan dalam persediaan lain.

Atur cara dawai tidak sekali-kali membaca nota itu. Simulasi bahan kerja menolak pemotongan dawai dalam setiap kes dan menamakan hukum dawai, kerana hukum dawai yang mengesahkannya.

Atur cara yang hanya mengandungi kuar sentuh atau obor pemotong tidak membuat sebarang pemotongan, jadi operasinya tidak menilai sebarang bahan kerja. Penelusuran bahan kerja menilai atur cara itu, dan pascapemproses menolaknya dengan menyebut namanya apabila penelusuran itu tidak dapat membawa bahan kerjanya merentas persediaan.

Di luar skop itu, pemeriksaan penuh pemotongan terlebih ke dalam bahagian tetap berkuat kuasa.

## Persediaan berpandu: Persediaan baharu

Pada halaman **Setups** (**Setup > Setups**), klik **Guided setup…** untuk membuka tetingkap **Persediaan berpandu: Persediaan baharu**. Ia menelusuri empat langkah (atau dua apabila **Set stock and WCS now** dimatikan) lalu mencipta dan mengaktifkan persediaan baharu dalam satu langkah buat asal:

1. **Machine**: pilih **Machine** dan **Post processor** untuk persediaan ini tanpa mengubah mesin dokumen atau mana-mana persediaan lain. Senarai **Post processor** mengandungi pascapemproses yang menyokong mesin yang dipilih dan bermula dengan pascapemproses fail mesin itu sendiri (apabila ia pascapemproses terbina dalam yang menyokong mesin itu dan berbeza daripada pascapemproses dokumen). Kosongkan **Set stock and WCS now** (dihidupkan secara lalai) untuk melangkau halaman Stock dan Work origin: persediaan kemudian menggunakan nilai lalai, dan blok atau titik asal yang ditaip sebelum ini tidak diterapkan.
2. **Stock**: tandakan **Replace stock with a block** (persediaan pertama) atau **Define a block** (persediaan kemudian) untuk meletakkan blok yang sejajar dengan paksi mengikut **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** dan **Bottom Z**.
3. **Work origin**: tandakan **Place the origin at XYZ** untuk menetapkan **Origin X**, **Origin Y** dan **Origin Z** sambil mengekalkan orientasi sedia ada (gunakan penyunting biasa untuk pilihan dalam port pandang atau perubahan orientasi).
4. **Review**: menyemak ringkasan persediaan sebelum **Finish**. Semasa mencipta persediaan pertama apabila terdapat operasi yang belum diperuntukkan, tandakan **I understand these changes affect unassigned operations** untuk meneruskan.

Tetingkap panduan mengekalkan ketinggian badan dan kawasan status yang tetap supaya **Back**, **Next**, **Finish** dan **Cancel** kekal dalam satu baris. Sebarang sebab anda tidak dapat meneruskan dipaparkan sebagai petunjuk biasa, bukan sebagai ralat, dan **Next** serta **Finish** ialah butang utama. Panduan bagi alat MCP membiarkan pascapemproses tidak ditetapkan.

<a id="machines"></a>

## Mesin

Butang ruang kerja pada kumpulan Setup memasang mesin terbina dalam untuk Pengisaran, Melarik, Kisar-larik, Pemotongan plasma, EDM dawai, EDM pembenam atau Pemotongan laser, dan reben hanya memaparkan operasi yang boleh dijalankan oleh mesin itu. Kisar-larik ialah mesin larik dengan alat bermotor, bukan melarik pada mesin kisar: lihat [Kisar-larik](@/guide/check-and-post/machines.md#mill-turn). CamCraft turut membekalkan fail mesin untuk beberapa mesin kisar Tormach. Tetingkap **Machines**, yang dibuka daripada nod Machine bagi sesuatu persediaan dalam Browser, memilih dan menyunting mesin. Halaman **Library** di dalamnya menyemak imbas, mengesahkan dan menyunting fail mesin `.mch`. Lihat [Jenis mesin](@/guide/check-and-post/machines.md) untuk perkara yang dibenarkan oleh setiap jenis.

Tetingkap **Machines** mempunyai dua halaman: **This setup** dan **Library**. Tetingkap ini dibuka pada **This setup**. Halaman Library mempunyai kotak carian dan butang sumber **All**, **Shipped**, **My machines**, **In project** dan **Favourites**. Jadual di bawahnya mempunyai satu kumpulan bagi setiap jenis mesin: mesin kisar, mesin larik, mesin gabungan larik dan kisar, plasma, jet air, laser, EDM dawai dan EDM sinker. **My machines** menyenaraikan fail mesin yang anda tambah. Fail mesin yang anda tambah (baharu, salin, import) mendapat bintang, dan anda boleh membuang bintang itu. **Favourites** menyenaraikan mesin yang berbintang; halaman ini dibuka pada senarai itu apabila ada mesin yang berbintang, jika tidak pada **All**. Mesin yang digunakan oleh persediaan kekal dalam senarai di bawah setiap butang. Carian atau butang sumber membuka setiap kumpulan yang mempunyai padanan. Kad butiran menunjukkan sifat mesin yang dipilih. **New...** di pengaki menyenaraikan jenis mesin dan memulakan fail mesin baharu daripada jenis itu. Pengaki kekal kelihatan semasa anda menatal jadual atau kad.

Klik sekali memilih mesin untuk diperiksa, dan tidak mengubah persediaan. Senarai **Use for** di bahagian atas halaman menamakan persediaan aktif, dan butang di pengaki tertera **Use for <setup>** dengan nama itu. Klik butang tersebut, atau klik dua kali pada baris jadual yang sah dan belum dipasang, untuk memberikan mesin yang dipilih kepada persediaan aktif dalam satu langkah buat asal (Ctrl+Z atau Cmd+Z memulihkan mesin sebelumnya). Tetingkap ini boleh menunjukkan persediaan yang bukan persediaan aktif. Dalam keadaan itu, halaman Library memaparkan `<setup> is not the active setup`, dan butang serta klik dua kali tetap menulis mesin bagi persediaan aktif. Jika mesin yang dipilih sudah dipasang, butang dinyahaktifkan dan `Cannot assign:` menyatakan sebabnya. Mesin yang gagal pengesahan menunjukkan `Cannot assign - fails validation`; sebab penolakannya ialah baris dalam Issues.

Senarai mesin, senarai pemegang alat dalam tetingkap pustaka mata alat, senarai bahan bagi baris pemotongan, serta senarai sumber mata alat dan pemegang alat dalam panduan mata alat mempunyai medan teks di bahagian atas senarai yang terbuka. Menaip akan menapis entri (tidak peka huruf besar atau kecil, mana-mana bahagian nama); kekunci anak panah menggerakkan pilihan, Enter memilih, dan Escape menutup senarai serta mengekalkan nilai lama.

Fail mesin menyatakan fakta seperti jarak gerakan paksi, julat kelajuan pengumpar dan sokongan penorehan tegar. CamCraft menyemak atur cara berdasarkan fakta yang dinyatakan oleh mesin yang dipasang sebelum menjalankan pascapemprosesan. Fail mesin bukan jaminan bahawa mesin sebenar selamat dijalankan: semak nombornya berdasarkan manual mesin anda.

## Persediaan pada mesin yang berlainan

Persediaan boleh berada pada mesin atau pascapemproses yang berlainan. Setiap kumpulan sedemikian dijana pada mesinnya sendiri, dan Post menulis satu fail NC bagi setiap mesin dan pascapemproses, dan setiap fail disemak berdasarkan mesinnya sendiri.

<a id="setup-sheets"></a>

## Helaian persediaan

Halaman Setups menyenaraikan mata alat bagi setiap persediaan mengikut urutan pertukaran, berserta panjang pemotongan, panjang pergerakan pantas dan anggaran masa. **Export setup sheets…** menulis satu halaman teks bagi setiap persediaan. Pascapemprosesan tidak menulis halaman tersebut.

Setiap operasi yang dijana turut menunjukkan anggaran masanya sendiri: pada barisnya dalam Browser ("est 2:06"), pada jalur status halaman Properties operasi itu, dan pada barisnya di bawah mata alatnya dalam senarai Tool, dengan masa pemotongan dan masa pergerakan pantas diasingkan (masa pemotongan termasuk masa inap dalam kitaran). Operasi yang lapuk, gagal, disekat atau tidak pernah dijana tidak menunjukkan masa ("stale" atau "-"), dan tidak sekali-kali menunjukkan 0. Setiap baris mata alat dalam senarai Tool ialah jumlah masa operasinya ditambah 20 s bagi setiap pemuatan mata alat itu, yang ditunjukkan sebagai baris "tool change" (pertukaran mata alat) tersendiri. Semasa sesuatu operasi lapuk, laluan lamanya masih dikira dalam baris mata alat, jadi baris operasi tidak berjumlah sama dengan baris mata alat sehingga anda menjana operasi itu semula. Melalui MCP, `get_job` memberikan `est_s`, `est_cut_s` dan `est_rapid_s` dalam saat bagi setiap operasi semasa.

Di bawah baris operasi yang **Entry positions (pre-drilled)** dihidupkan, helaian itu memberitahu operator supaya menggerudi lubang kemasukan terlebih dahulu. Jika laluan alat semasa turun melalui lubang yang digerudi, helaian itu menyenaraikan setiap kemasukan: kedudukannya, Z terendah bagi terjunan di situ, diameter gerudi, serta nama dan mata alat bagi operasi gerudi tersebut. Jika laluan itu tidak turun melalui mana-mana lubang yang digerudi (contohnya gerudi terlalu kecil), helaian itu menyatakan demikian dan menyatakan bahawa kemasukan operasi itu kekal terpakai. Jika laluan alat bukan yang semasa, helaian itu menyatakan bahawa kedudukan kemasukan tidak diketahui: janakan operasi itu. Kedudukan tersebut ialah tempat penurunan lurus pada kadar suapan bagi operasi itu bertemu dengan penurunan sebegitu bagi operasi gerudi yang lebih awal dalam persediaan yang sama, dalam lingkungan 0.001 mm. Operasi tanpa suis itu tidak mencetak apa-apa.

Untuk mengetahui unit dan sifar yang digunakan oleh setiap nombor, lihat [Unit dan koordinat](@/guide/reference/units-and-coordinates.md).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
