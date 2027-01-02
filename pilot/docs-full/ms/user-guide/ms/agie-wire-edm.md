> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Pascaproses kerja Agie Classic Cut 2S

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

CamCraft menulis kontur nominal, manifes sumber dan skrip kepingan secara langsung. Kerja dibuka tanpa sebarang langkah hakisan (sifar langkah). Ia meminta keluli acuan kerja sejuk (bahan 0001), dawai Berco Cut 0.25 mm dan kemasan sasaran Ra 0.30 µm. Semak teknologi kerja yang berkuat kuasa pada pengawal yang dipasang sebelum menetapkan sebarang langkah pemotongan. Pengawal mengira ofset dan pangkasan. Pratonton pusat dawai CamCraft menggunakan sela kemasan akhir perwakilan 0.005 mm.

## Pascaproses daripada ruang kerja Wire EDM

1. Lekapkan **AGIECUT Classic 2S (template)** sebagai mesin persediaan. Dalam editor mesin, buka **EDM** dan tambah satu set tetapan dengan ID **AGIE_QN2**, peranan **rough** (larikan kasar), diameter dawai **0.25 mm** dan sela pratonton **0.005 mm**. Gunakan perubahan ini pada mesin yang dilekapkan. Pilih **Agie Wire EDM (AgieVision)** dalam pemilih pascapemproses.
2. Takrifkan stok segi empat tepat yang sejajar dengan paksi, tidak melebihi 350 × 250 mm dalam pandangan pelan. Pilih ketebalan stok 15, 20, 40 atau 80 mm. Stok dan asalan kerja bersama-sama mesti muat dalam julat tersebut. Sahkan titik datum kerja yang dipasang dan jarak gerakan paksi yang tersedia pada Agie Control. CamCraft menolak profil yang mempunyai had jarak gerakan X atau Y yang dinyatakan kerana pratontonnya tidak dapat menyemak keseluruhan laluan residen terhadap had itu. Letakkan asalan kerja pertama, yang tidak diputar, pada bahagian atas stok. Kedudukan XY asalan itu menentukan koordinat kerja.
3. Gunakan satu benda kerja yang dimodelkan dan cipta satu **Wire Contour**. Untuk dua hingga sembilan penebuk pada stok yang sama, ikut **Kumpulkan penebuk yang ditahan** di bawah. Untuk bukaan dai, ikut **Pilih bukaan dai** di bawah. Untuk dua bukaan dalam satu plat, ikut **Kumpulkan dua bukaan dai dalam satu plat** di bawah. Untuk penebuk, pilih model penebuk yang lengkap. Gunakan penebuk dengan sisi lurus, dinding menegak dan hujung rata pada satah stok. Muka bersudut disokong. Tinggalkan sekurang-kurangnya 0.4 mm stok di sekeliling poligon nominal. Bucu tirus akut mungkin memerlukan lebih banyak stok: pascapemproses juga menyemak persilangan dua garisan muka yang diofset dan dawai yang disapu pada bucu itu. CamCraft menyemak setiap bucu dengan ofset larikan kasar yang diukur untuk ketebalan stok yang dipilih. Jidar stok termasuk jejari dawai 0.125 mm. Sesetengah kontur masuk semula disokong. Bucu dalam yang sempit gagal jika ofset larikan kasar untuk ketebalan stok yang dipilih meninggalkan lebih daripada 0.002 mm pada verteks nominal. Segmen pendek dan muka yang berjarak rapat gagal jika laluan kasar bersebelahan boleh bertemu. Penebuk mesti mempunyai muka luar yang lurus yang membolehkan majuan masuk kekal sepenuhnya di bahagian buangan. Jasad tambahan, subprofil yang dipilih, lubang dan tingkat ditolak. Pilih dawai 0.25 mm dan set tetapan **AGIE_QN2**. Tetapkan satah kerja pada bahagian atas dan bawah stok, dan nyatakan cara penebuk ditahan. Tetapan penahanan itu mengesahkan sokongan untuk penebuk apabila ia dilepaskan. Kekalkan dawai menegak. Tirus, empat paksi, pembakaran habis (burnout), larikan kemasan eksplisit, tab dan model lekapan tidak disokong.
4. Letakkan pusat lubang membenang dawai 2 mm yang telah digerudi terlebih dahulu di bahagian buangan. Keseluruhan lubang mesti berada di dalam stok. Benarkan pendekatan serenjang ke bahagian dalam muka yang lurus dengan majuan masuk sekurang-kurangnya 3 mm dan muka lurus sekurang-kurangnya 3 mm pada setiap sisi kemasukan. Jana operasi.
5. Buka **Post**, pilih **One program** dan kekalkan tetapan am pascapemproses pada nilai lalai. Di bawah **Wire EDM technology**, tetapkan **Separation cut length (mm)** kepada **1.0**. Untuk kontur tertutup, nilai sifar menyebabkan pemisahan tidak dinyatakan dan menyekat pascapemprosesan. Untuk pemotongan putus terbuka, lihat **Pascaproses potongan putus terbuka yang lurus**. Panjang ini digunakan pada segmen pemisahan yang dijana oleh Agie Control. Semak kedudukan, pangkasan dan urutan pelepasannya dalam pratonton kerja pada pengawal. Masukkan folder induk dan **Job folder name** yang baharu seperti `PUNCH40`. Gunakan sehingga lapan huruf besar atau digit, bermula dengan huruf. Pascapemproses menerbitkan keseluruhan direktori selepas pengesahan. Untuk mengekalkan kerja yang terdahulu, berikan nama yang berbeza kepada kerja baharu.

### Pilih bukaan dai

Gunakan plat tertahan setebal 20 mm dengan satu bukaan tembus, penutup satah dan dinding menegak. Ketebalan plat yang lain ditolak: pengawal telah menyemak kitaran dai pada 20 mm sahaja. Dalam tab **Geometry** pada Wire Contour, pilih **Edges** dan klik dua kali satu tepi pada bibir atas bukaan untuk mengambil keseluruhan bibir, atau Ctrl+klik atau Shift+klik tepi-tepinya yang bersambung satu demi satu. Tetapkan sisi dawai kepada **Die** dan tetapkan **Freed piece captured** apabila persediaan menahan cebisan buangan yang dilepaskan. CamCraft membandingkan bibir yang dipilih dengan bukaan setinggi penuh pada plat. Poket buta, tepi luar atau bibir yang tidak lengkap ditolak.

Bucu bulat suatu pepejal (model STEP) ditulis sebagai lengkok. CamCraft membaca semula setiap lengkok daripada jaring model, seperti yang dilakukan Wire Contour, dan objek ISO mempunyai baris program `G03` yang sama seperti bagi lukisan kejuruteraan bukaan itu. Maka syarat dalam **Bukaan dai daripada rantaian DXF garis dan lengkok** terpakai. Jika lengkok tidak dapat ditulis, CamCraft menggunakan faset sebagai dinding lurus, dan penolakan juga menyatakan mengapa lengkok tidak ditulis.

Bukaan daripada dinding lurus mestilah cembung. Pengawal mengofset dai ke arah dalam bukaan, jadi setiap bucu bukaan ialah bucu dalam plat. Setiap bucu gagal jika ofset larikan kasar bagi baris 20 mm (0.245 mm) meninggalkan lebih daripada 0.002 mm pada verteks nominal. Bucu bersudut tepat gagal. Faset suatu jaring, seperti pada hujung berfaset dalam contoh, lulus jika cukup panjang untuk menjaga bucu-bucu larikan kasarnya terpisah. Tinggalkan sekurang-kurangnya 0.4 mm plat dan stok antara setiap dinding dengan tepi stok.

Letakkan keseluruhan lubang membenang dawai 2 mm di dalam bukaan. CamCraft memasuki dinding lurus terdekat yang mempunyai majuan masuk sekurang-kurangnya 3 mm dari lubang dan dinding lurus sekurang-kurangnya 3 mm pada setiap sisi kemasukan serenjang. Titik kemasukan kekal sekurang-kurangnya 0.4 mm daripada setiap dinding yang lain. Objek ISO menyenaraikan bukaan nominal mengikut lawan arah jam bermula dari kemasukan, dan skrip persediaan menyatakan sisi dai (`c_die`).

### Kumpulkan dua bukaan dai dalam satu plat

Gunakan satu plat tertahan dengan tepat dua bukaan tembus, satu persediaan, stok 20 mm dan set tetapan dawai **AGIE_QN2** yang sama untuk kedua-dua operasi. Plat mestilah satu-satunya model, tanpa lukisan yang diletakkan. Cipta satu **Wire Contour** untuk setiap bukaan. Pilih bibir atas setiap bukaan, masukkan lubang membenang dawainya sendiri di dalam bukaan itu dan sahkan penahanan cebisan buangannya. Setiap bukaan mesti memenuhi peraturan **Pilih bukaan dai** di atas. Tinggalkan jalur plat yang kosong di sepanjang X atau Y antara dua kawasan pemotongan. Kawasan pemotongan bagi setiap objek kerja (work) merangkumi bukaan, lubang membenang dawainya, majuan masuk 3 mm, bucu larikan kasar yang paling jauh dan jejari dawai 0.125 mm. Jana kedua-dua operasi dan pascaproses ke folder kerja baharu dengan nama sehingga tujuh aksara. CamCraft menolak penebuk dan dai dalam satu kumpulan, bukaan yang sama dipilih dua kali, plat dengan bilangan bukaan yang lain dan AGIE_BERCO_RA035.

Jalankan contoh asal dua bukaan daripada akar projek.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Folder `DUODI20` mengandungi dua fail ISO, satu SBR dan satu SBL. Dawai bagi objek kerja (work) kiri `CUT1` dimasukkan di X−35.5 Y0. Dawai bagi objek kerja kanan `CUT2` dimasukkan di X24.5 Y0. Kedua-dua objek kerja menyatakan sisi dai (`c_die`) dan merujuk kepada satu kualiti CCB030. Tetapkan baris TECCUT kepada setiap objek kerja.

Dalam semakan pengawal luar talian, setiap objek kerja (work) menunjukkan **Matrijs** dan `CCB030[4]` selepas TECCUT, dengan ofset 0.245, 0.155, 0.140 dan 0.134 mm di dalam bukaannya. Semakan formal tidak melaporkan sebarang ralat. Plot menunjukkan pemotongan larikan utama bagi kedua-dua bukaan dahulu, kemudian dua pemisahan 1 mm, kemudian tiga pangkasan `CUT1` dan tiga pangkasan `CUT2`. Tiada gerakan pemotongan yang merentasi plat antara bukaan. Sokong kedua-dua cebisan buangan sebelum pengawal melepaskan setiap keratan pemisahan. Semak setiap ofset ke dalam dan pelepasan kedua-dua cebisan buangan dalam pratonton pengawal sebelum menjalankan kerja.

<a id="qn2-offsets-by-stock-thickness"></a>

### Ofset QN2 mengikut ketebalan stok

Agie Control mengira ofset pusat dawai ini pada muka luar yang lurus bagi sebuah penebuk segi empat tepat sintetik. Semua dimensi adalah dalam milimeter. Kerja AgieVision menghantar geometri nominal. Teknologi residen menggunakan setiap ofset. Semakan pascapemprosesan menamakan ofset bagi ketebalan yang dipilih. Semak ofset tersebut dalam pengawal sebelum GRAFICHECK dan FORMALCHECK.

| Ketebalan stok | Larikan kasar | Pangkasan 1 | Pangkasan 2 | Pangkasan 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Semakan kelegaan membundarkan ofset larikan kasar campur jejari dawai ke atas kepada persepuluh milimeter yang berikutnya. Untuk empat ketebalan ini, hasilnya ialah 0.4 mm pada muka yang lurus. Pada bucu yang tajam, pascapemproses menyemak miter bagi ketebalan itu secara berasingan. Ketebalan lain ditolak. Ketebalan tersebut memerlukan pengukuran pengawal tersendiri.

### Minta Ra 0.35 µm untuk satu penebuk 20 mm

Untuk satu penebuk poligon tertutup daripada keluli acuan kerja sejuk 20 mm, anda boleh meminta kualiti **CCB035** dan bukannya CCB030. Tambahkan keadaan mesin yang dipasang dengan ID **AGIE_BERCO_RA035**, peranan **rough** (larikan kasar), diameter dawai **0.25 mm** dan sela pratonton **0.005 mm**. Pilih **AGIE_BERCO_RA035** dalam medan keadaan Wire Contour. Fail projek menyimpan pilihan itu. Kerja itu meminta **Ra 0.35**, **Te 1.50** dan **Tkm 1.00**, dengan pilihan kelajuan (**Snelheid** pada pengawal) ditetapkan dan dua pilihan yang lain dinyahdayakan. Kerja itu tidak mengaktifkan sebarang teknologi: selepas diimport, objek kerja (work) menunjukkan **CCB035[0]**. Semua fail lain bagi kerja itu sama seperti untuk CCB030.

Pada pengawal luar talian, pengepala TECCUT untuk permintaan ini menunjukkan **TYPE:VS**, dan TECCUT memilih awal teknologi Ra 0.35 **`estbca25nsn060b035020`**. Kenal pasti teknologi itu melalui nama ini. Nombor dalam lajur TECCUT yang pertama ialah jarak padanan yang berubah mengikut permintaan; ia bukan nombor baris. Apabila teknologi ini diperuntukkan, objek kerja mempunyai **5 laluan** (pemotongan utama dan empat laluan pangkas) pada ofset berikut: **0.234, 0.189, 0.154, 0.139 dan 0.129 mm**. Laluan pangkas terakhir bergerak mengikut arah pemotongan utama dan berakhir pada muka kontur. Jika pengepala, teknologi yang dipilih awal, bilangan laluan atau ofset berbeza, berhenti dan jangan potong. Ra ialah nilai yang diminta; hanya pemotongan fizikal dapat mengukur permukaan.

CamCraft menolak AGIE_BERCO_RA035 untuk ketebalan bahan kerja yang lain, bukaan acuan, potongan putus terbuka, kumpulan penebuk dan bulatan atau bentuk trek lumba DXF. Tiada fail ditulis. Gunakan AGIE_QN2 untuk kerja tersebut.

Jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` ke dalam direktori `FINE20` yang baharu.

### Minta Cobra Cut D 0.25 mm untuk satu penebuk 40 mm (pemotongan dawai)

Untuk satu penebuk poligon tertutup daripada keluli acuan kerja sejuk 40 mm, anda boleh menggunakan dawai Cobra Cut D 0.25 mm untuk pemotongan. Tambahkan keadaan mesin yang dipasang dengan peranan **rough** (larikan kasar), diameter dawai **0.25 mm** dan sela pratonton **0.005 mm**, dan pilihnya dalam medan keadaan Wire Contour. Setiap keadaan meminta nama kualitinya sendiri:

| Keadaan | Kualiti | Permintaan | Laluan | Ofset dalam mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tiga pilihan dinyahdayakan | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tiga pilihan dinyahdayakan | 3 | 0.245, 0.165, 0.140 |

Kepingan dan objek kerja kedua-duanya menetapkan dawai **Cobra Cut D 0.25** untuk pemotongan. Kerja itu mengekalkan pemisahan 1 mm. CamCraft menggunakan ofset pertama bagi kualiti itu untuk semakan kelegaan larikan kasarnya. Ofset tersebut diperoleh daripada dua kerja sintetik luar talian. Ofset itu ialah nilai gerakan; hanya bahagian fizikal dapat mengukur permukaan. Sebelum anda memperuntukkan TECCUT, semak bahawa pengawal menunjukkan Cobra Cut D 0.25, kualiti yang diminta dan bilangan laluan. Jika salah satu berbeza, berhenti dan jangan potong.

CamCraft menolak AGIE_COBRA_RA030 dan AGIE_COBRA_RA070 untuk ketebalan bahan kerja yang lain, bukaan acuan, potongan putus terbuka, kumpulan penebuk dan bulatan atau bentuk trek lumba DXF. Tiada fail ditulis.

## Cuba penebuk sintetik

Dari akar projek, jalankan skrip yang dibekalkan dengan binaan CLI desktop CamCraft setempat.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skrip itu mengimport penebuk segi empat tepat asal 40 × 20 × 20 mm, meletakkannya dalam bahan kerja 80 × 60 × 20 mm dan menetapkan titik pemasukan dawai pada X−30 Y0. Panggilan pascapemprosesnya memilih pemotongan pemisahan dengan `options: {separationLengthMm: 1.0}`. Bahagian atas bahan kerja ialah Z0 dalam kerja itu. Direktori `PUNCH40` mengandungi kontur nominal dalam `PUNCH40.ISO`, rujukan importnya dalam `PUNCH40.SBR`, serta kepingan, titik permulaan dan kualiti yang diminta dalam `PUNCH40.SBL`. Destinasi yang sudah wujud akan ditolak. Edit nama output dalam skrip untuk menghasilkan kerja lain.

Untuk kemasukan serong, jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` dengan destinasi `POLY20` yang baharu. Penebuk pentagon ini mempunyai muka kemasukan yang condong 3:4. Lubang pemasukan dawainya pada X−20.5 Y6 menghampiri X−12.5 Y0 secara serenjang dengan bahagian tengah muka tersebut.

Jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` untuk muka kemasukan 7:10. Kerja `SLOPE20` mengekalkan lubang yang digerudi pada X−20.5 Y6. Kemasukan serenjangnya jatuh di antara koordinat ISO lima tempat perpuluhan. CamCraft boleh mengalihkan kemasukan itu sehingga 0.00001 mm ke arah sisa sambil mengekalkan majuan masuk, ruang pemisahan dan kelegaan larikan kasar. Kedua-dua kerja dibuka dengan sifar langkah hakisan, sama seperti kerja segi empat tepat itu.

Jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` untuk takuk masuk ke dalam selebar 20 mm dan sedalam 1 mm. Kerja `NOTCH20` masuk pada X−20 Y0 dari lubang pada X−30 Y0. Hujung takuk nominal berada pada X0 Y9. Kerja itu dibuka dengan sifar langkah hakisan, sama seperti kerja yang lain.

Jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` untuk bukaan acuan. Skrip itu memilih keseluruhan bibir atas plat 60 × 60 × 20 mm dalam bahan kerja 70 × 70 × 20 mm. Bukaan 38 sisi itu mempunyai dinding lurus pada X±12.5 dan hujung separuh bulatan berfaset. Kerja `DIE20` memasuki dinding pada X−12.5 Y0 dari lubang pada X−5.5 Y0. Ia dibuka dengan sifar langkah hakisan. Skrip persediaannya ialah persediaan penebuk dengan sisi acuan.

## Kumpulkan penebuk yang ditahan

Gunakan satu persediaan dengan bahan kerja 20 mm dan dua hingga sembilan penebuk lengkap yang dimodelkan. Cipta satu **Wire Contour** untuk setiap penebuk. Pilih model penebuk, sisi dawai **Punch** dan mata alat dawai serta keadaan **AGIE_QN2** yang sama untuk kesemuanya. Berikan setiap operasi lubang pemasukan dawainya sendiri, dan sahkan tangkapan secara berasingan untuk setiap penebuk. Setiap model mestilah penebuk bagi satu operasi. Model lain, lukisan yang diletakkan, bukaan acuan, potongan putus terbuka atau operasi kesepuluh akan ditolak.

Kekalkan jalur kosong di sepanjang X atau Y antara kawasan pemotongan lengkap bagi setiap pasangan penebuk, termasuk bagi dua penebuk yang tidak bersebelahan dalam atur cara. Kawasan setiap penebuk merangkumi pepejal itu, lubang pemasukan dawai, majuan masuk 3 mm, bucu larikan kasar paling jauh bagi baris 20 mm dan jejari dawai 0.125 mm. CamCraft menolak kerja itu apabila dua kawasan tidak terpisah, dan mesejnya menyebut nama kedua-dua objek kerja itu. Semakan ini boleh menolak sesetengah susun atur bersarang atau menyerong yang selamat.

Pilih nama kerja baharu yang terdiri daripada sehingga tujuh huruf dan digit. Pascapemproses menambah satu digit pada nama itu untuk setiap objek ISO, contohnya `PAIR201.ISO` dan `PAIR202.ISO`. SBR yang tunggal itu menyenaraikan semua objek ISO, dan SBL yang tunggal itu mempunyai satu kumpulan dengan objek kerja `CUT1`, `CUT2` dan seterusnya mengikut urutan atur cara. Semua objek kerja menggunakan titik asal bahan kerja dan satu kualiti yang diminta. Setiap objek kerja dibuka dengan sifar langkah hakisan. Peruntukkan TECCUT kepada setiap objek kerja. Dalam pratonton pengawal, semak jujukan profil dan pemisahan serta lubang pemasukan dawai bagi setiap objek kerja. Pengawal boleh menyelesaikan laluan profil semua penebuk sebelum memulakan pemotongan pemisahannya.

Jalankan contoh asal dari akar repositori:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Penebuk segi empat tepat di sebelah kiri bermula pada X-30 Y0. Penebuk lima sisi di sebelah kanan bermula pada X1 Y0. Salin keempat-empat fail dalam direktori `PAIR20` bersama-sama.

Contoh tiga penebuk menulis kerja `TRIO20` yang mempunyai lima fail. Contoh grid meletakkan sembilan penebuk segi empat tepat pada pic 32 mm di atas bahan kerja 120 × 100 × 20 mm dan menulis sebelas fail dalam direktori `NINE20`. Setiap penebuk bermula 13 mm di sebelah kiri pusatnya.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Pascaproses potongan putus terbuka yang lurus

Gunakan keluli acuan kerja sejuk 20 mm, Berco Cut 0.25 mm untuk pemotongan dan AGIE_QN2. Modelkan pepejal yang dikekalkan sebagai satu prisma setinggi penuh. Pilih tepi dinding lurus yang selari dengan X atau Y dan sampai ke muka bertentangan bahan kerja segi empat tepat itu. Dalam **Geometry**, pilih **Left** atau **Right** supaya alur potongan (kerf) berada di sebelah sisa apabila rantaian yang dipilih dilalui. Nyahtanda **Start hole stated**. Pascapemproses AgieVision memanjangkan setiap hujung potongan nominal sebanyak 4 mm ke ruang kosong di luar bahan. Ia menggunakan pendekatan serenjang yang berasingan pada setiap hujung.

Apit kedua-dua kepingan yang terhasil secara berasingan. Pastikan pengapit tidak menghalang keseluruhan laluan dawai, ekor 4 mm dan kedua-dua pendekatan 3 mm. Larikan kasar memutuskan cebisan potongan itu sebelum tiga laluan pangkas seterusnya. Jika hanya penadah digunakan, cebisan potongan itu masih boleh bergerak. Pusatkan bahan kerja pada titik tengah lejang X dan Y yang dipasang. Dalam **Passes**, sahkan **Both pieces clamped through all passes** dan **Stock centered in installed XY travel**. Pascapemproses menyemak ekor di ruang kosong, titik pendekatan, titik asal kerja dan sampul dawai berbanding jarak gerakan paksi 350 × 250 mm yang dipusatkan. Ia menggunakan ofset larikan kasar bagi baris 20 mm (0.245 mm) ditambah jejari dawai 0.125 mm. Gunakan kelegaan larian keluar 3.6 mm atau kurang.

Pilih **Agie Wire EDM (AgieVision)**, tetapkan **Separation cut length (mm)** kepada sifar dan pilih direktori output yang baharu. Pengawal menyelang-selikan arah gerakan merentasi bahagian pada laluan yang berturutan. Selepas TECCUT, empat laluan bagi baris 20 mm diofsetkan sebanyak 0.245, 0.155, 0.140 dan 0.134 mm ke arah sisa. Periksa semakan formal dan empat laluan pemotongan yang diplot sebelum memesin.

Jalankan mana-mana satu contoh asal dari akar repositori:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Contoh-contoh itu memilih sisi bertentangan pada bahan kerja sintetik 80 × 60 × 20 mm. Setiap satu menulis satu kerja AgieVision, yang dinamakan `LOWER20` atau `UPPER20`. Setiap kerja dibuka dengan sifar langkah hakisan dan tanpa pemotongan pemisahan. Kerja kiri mempunyai sisi `c_left` dan kerja kanan mempunyai `c_right`. Titik kemasukan `stp1` dan titik keluar `stp2` berada 4 mm di luar muka bahan kerja yang bertentangan dan 3 mm ke sebelah sisa daripada garisan. Peruntukkan baris TECCUT yang sepadan pada pengawal sebelum semakan formal.

## Penebuk daripada bulatan atau bentuk trek lumba DXF

Cipta bahan kerja berbentuk kotak setebal 20 mm, import satu profil DXF dan letakkannya pada permukaan atas bahan kerja. Cipta penebuk **Wire Contour** menegak yang tertahan. Dalam **Geometry**, pilih rantaian tertutup bagi garis bentuk penebuk. Rantaian itu mestilah satu `CIRCLE` DXF, atau bentuk litar lumba yang terdiri daripada dua garis lurus dan dua entiti `ARC` separuh bulatan tangen dengan jejari yang sama. Sisi lurus mestilah sekurang-kurangnya 6 mm panjang. Geometri lain pada lukisan mesti berada jauh daripada pemotongan.

Penjana dan hukum dawai menggunakan poligon yang melingkungi setiap lengkok sebenar dalam lingkungan 0.000025 mm. Objek ISO AgieVision mempunyai lengkok nominal: blok `G03` dengan pusat lengkok yang tepat sebagai nilai tokokan `I` dan `J`. Pengawal mengenakan ofset dawainya sendiri. Skrip persediaan adalah sama seperti skrip bagi penebuk yang dimodelkan.

Kerja AgieVision mempunyai had berikut:

- Bentuk litar lumba mempunyai sisi lurus yang selari dengan X atau Y. Letakkan lubang membenang dawai sekurang-kurangnya 3 mm di luar satu sisi lurus, dengan sekurang-kurangnya 3 mm sisi itu pada setiap belah kemasukan serenjang.
- Bulatan itu mempunyai jejari dari 6 hingga 15 mm. Letakkan lubang membenang dawai pada jejari mendatar atau menegak, sekurang-kurangnya 3 mm di luar bulatan. Objek ISO bermula pada titik bulatan tersebut dan mempunyai dua separuh bulatan. Pengawal menggunakan pemisahan 1 mm di sepanjang bulatan.
- Pusat, jejari dan hujung lengkok mesti berada pada grid ISO lima tempat perpuluhan.
- Bahan kerja mesti mempunyai sekurang-kurangnya 0.4 mm di luar setiap ekstremum lengkok, dan keseluruhan lubang mesti berada di dalam bahan kerja. Bahagian lain lukisan mesti kekal di luar kawasan yang sama.

Bukaan dai dengan lengkok, ketinggian bahan kerja lain dan kumpulan akan ditolak. Jalankan contoh asal dari akar repositori, setiap satu dengan destinasi baharu:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Kerja `RACE20` mempunyai bentuk litar lumba R10, yang dialihkan dan dipusingkan sebanyak 90 darjah, dengan pusat hujung bulatnya pada X−6 Y1 dan X10 Y1. Kerja `CIRCLE20` mempunyai bulatan R10 dengan lubang pada X−17 Y0. Kerja `NORTH15` mempunyai bulatan R15 dengan lubang pada X0 Y22.

## Penebuk daripada gelung DXF cembung yang terdiri daripada garis dan lengkok tangen

Rantaian DXF tertutup yang terdiri daripada entiti `LINE` dan `ARC`, dan bukan bulatan atau bentuk litar lumba, juga boleh menjadi penebuk. Pilih rantaian itu seperti untuk bentuk litar lumba. Syarat berikut terpakai:

- Setiap sambungan mestilah tangen, dan gelung mestilah cembung: setiap lengkok membelok lawan arah jam mengelilingi penebuk, paling banyak 180 darjah. Lengkok boleh mempunyai jejari berlainan dari 0.5 hingga 20 mm.
- Gelung itu mempunyai sekurang-kurangnya satu sisi lurus dan paling banyak 128 segmen.
- Sekurang-kurangnya satu sisi lurus adalah selari dengan X atau Y. Letakkan lubang membenang dawai sekurang-kurangnya 3 mm di luar sisi itu, dengan sekurang-kurangnya 3 mm sisi itu pada setiap belah kemasukan serenjang. Sisi yang lain boleh serong.
- Semua sambungan dan pusat lengkok mesti berada pada grid ISO lima tempat perpuluhan. Pascapemproses memeriksa jejari kuasa dua yang tepat pada kedua-dua hujung setiap lengkok dan arah tangen pada setiap sambungan dalam unit grid.
- Bahan kerja mesti mempunyai sekurang-kurangnya 0.4 mm di luar setiap ekstremum gelung, dan keseluruhan lubang mesti berada di dalam bahan kerja. Bahagian lain lukisan mesti kekal di luar kawasan yang sama.

Penjana dan hukum dawai menggunakan poligon dengan sehingga 2,048 bucu yang melingkungi setiap lengkok sebenar dalam lingkungan 0.000025 mm. Objek ISO AgieVision mengekalkan setiap titik hujung nominal dan pusat lengkok. Pengawal mengenakan ofset dawainya sendiri pada setiap lengkok dan setiap garis lurus.

Jalankan contoh asal dari akar repositori, setiap satu dengan destinasi baharu:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Kerja `ROUND20` mempunyai empat lengkok sudut dengan jejari berselang-seli 6 dan 4 mm, dan lubang pada X0 Y−21. Kerja `THREEARC` mempunyai tiga lengkok R5 yang menyapu kira-kira 143.13, 126.87 dan 90 darjah, satu sisi lurus yang serong, dan lubang pada X12 Y−12.

## Bukaan dai daripada rantaian DXF garis dan lengkok

Rantaian DXF tertutup yang terdiri daripada entiti `LINE` dan `ARC` boleh menjadi satu bukaan dai dalam plat 20 mm. Bukaan itu boleh mempunyai bentuk yang masuk semula ke dalam: bahagian plat boleh menganjur ke dalam bukaan itu. Tetapkan sisi dawai kepada **Die**, pilih rantaian seperti untuk penebuk, letakkan lubang membenang dawai di dalam bukaan dan tetapkan **Freed piece captured**. Syarat berikut terpakai:

- Setiap lengkok bersambung dengan jirannya secara tangen. Hanya dua dinding lurus boleh bertemu pada bucu tajam.
- Bucu tajam di tempat plat menganjur ke dalam bukaan diterima: pengawal membelokkan dawai mengelilinginya. Bucu dalam yang tajam pada plat akan gagal jika ofset larikan kasar (0.245 mm) meninggalkan lebih daripada 0.002 mm pada bucu tersebut. Gunakan filet di situ.
- Lengkok yang membelok lawan arah jam dalam bukaan lawan arah jam (filet dalam pada plat) mesti mempunyai jejari yang lebih besar daripada ofset larikan kasar, 0.245 mm. Pengawal tidak menolak lengkok yang lebih kecil: ia mengetepikan lengkok itu daripada setiap laluan yang ofsetnya lebih besar, dan membuat potongan bucu tajam. CamCraft menolaknya. Semua lengkok mempunyai jejari dari 0.5 hingga 20 mm.
- Dinding yang bukan berjiran kekal berjarak lebih daripada dua ofset larikan kasar ditambah sudut larikan kasar yang paling panjang, kira-kira 1 hingga 1.2 mm.
- Sekurang-kurangnya satu dinding lurus adalah selari dengan X atau Y. Letakkan lubang di sebelah dalam dinding itu, sekurang-kurangnya 3 mm daripadanya, dengan sekurang-kurangnya 3 mm dinding itu pada setiap belah kemasukan serenjang. Keseluruhan lubang 2 mm berada lebih daripada 1 mm dari setiap dinding, dan majuan masuk lurus kekal lebih daripada 0.4 mm dari setiap dinding lain. CamCraft memasuki dinding seperti itu yang paling hampir.
- Semua sambungan dan pusat lengkok mesti berada pada grid ISO lima tempat perpuluhan, dengan jejari kuasa dua yang sama pada kedua-dua hujung setiap lengkok. Pengawal mengalihkan pusat lengkok yang jejarinya berbeza sedikit dan tidak memplot sebarang laluan apabila perbezaannya lebih besar.
- Tinggalkan sekurang-kurangnya 0.4 mm plat antara setiap dinding dan ekstremum lengkok bukaan dengan tepi bahan kerja. Geometri lukisan yang lain tidak boleh menyentuh atau memasuki bukaan.

Objek ISO menyenaraikan bukaan nominal lawan arah jam dari kemasukan dengan blok `G01`, `G02` dan `G03` serta pusat tokokan `I`/`J`. Skrip persediaan ialah persediaan dai (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Kerja `REENT20` mempunyai sudut R2, satu gigi dengan dua hujung tajam pada dinding kanan, satu lidah dengan hujung bulat R4 pada dinding atas, dan lubang pada X0 Y−7. Pada salinan luar talian perisian pengawal, kerja itu diimport dengan sifar langkah, mengambil baris TECCUT untuk 20 mm dan lulus FORMALCHECK. Plot menunjukkan larikan kasar di dalam bukaan, lengkok sepusat bagi setiap filet, belokan bulat pada setiap hujung gigi dan pemisahan 1 mm sebelum kemasukan.

## Buka kerja dalam Agie Control

Simpan semua fail direktori kerja bersama-sama. Kumpulan penebuk mempunyai satu objek ISO untuk setiap objek kerja (work): import setiap satu. Dalam pengurus fail pengawal, buka **Imp/exp** dan import objek ISO ke dalam **ISO Sys**. Kemudian import SBL ke dalam **SBL Sys**, dengan mengekalkan SBR yang sepadan di sebelah SBL. Dalam senarai benda kerja, pilih **New workpiece → Script Files**, pilih SBL yang diimport dan sahkan dengan **OK**.

Pilih kepingan yang baru dicipta. Selepas import berulang, kepingan terdahulu boleh mengekalkan langkah pemesinannya. Padankan geometri ISO dan lubang membenang dawai bagi objek kerja (work) baharu dengan persediaan. Periksa bahawa objek kerja baharu menunjukkan **[0]**. Pada tahap ini **FORMALCHECK** sepatutnya melaporkan teknologi yang tidak ditakrifkan.

1. Buka **Work Details** pada objek kerja (work) baharu. Sahkan keluli **0001**, dawai **Berco Cut 0.25**, ketinggian bahan kerja yang anda pilih (**15**, **20**, **40** atau **80 mm** untuk penebuk, **20 mm** untuk dai) dan kualiti objek kerja yang berkuat kuasa. Nilai **CCB030** yang diminta ialah **Ra 0.30**, **Te 1.50** dan **Tkm 1.00**, dengan tiga pilihan dinyahdayakan. Untuk **CCB035**, Ra yang diminta ialah **0.35** dan pilihan kelajuan ditetapkan. Periksa dua pilihan yang dipaparkan oleh pengawal. Kualiti bernama sama yang sedia tersimpan boleh mengandungi nilai yang berbeza.
2. Jika mana-mana nilai yang kelihatan berbeza, gunakan **Quality → Define** pada objek kerja (work) ini untuk memilih nilai yang diminta. Sahkan tetapan yang berkuat kuasa sebelum meneruskan.
3. Buka **Technology**, pilih **TECCUT** dan pilih **Assign** pada baris yang sepadan. Periksa langkah yang dijana. Ofset larikan kasar dan ofset pemangkasan mesti sepadan dengan baris ketebalan bahan kerja yang dipilih dalam [ofset QN2 mengikut ketebalan bahan kerja](#qn2-offsets-by-stock-thickness), mengikut urutan itu. Semakan pascapemproses menamakan empat ofset yang sama. Untuk **CCB035**, sebaliknya periksa nama teknologi dan lima ofset di bawah **Minta Ra 0.35 µm untuk satu penebuk 20 mm**. Plat dai dan pemotongan putus terbuka sentiasa setebal 20 mm, jadi kedua-duanya menggunakan baris 20 mm. Untuk bahan kerja 20 mm, ofsetnya ialah **0.245, 0.155, 0.140 dan 0.134 mm**.
4. Jalankan **FORMALCHECK**. Periksa ralat dan amaran. Simpan kepingan itu dan jalankan **GRAFICHECK**. Periksa datum XY dan jarak gerakan paksi yang dipasang, pendekatan dari lubang dan pampasan: di luar penebuk, di dalam bukaan dai. Sahkan keratan pemisahan 1 mm, urutan pemotongan kemas dan sokongan untuk pelepasan penebuk atau slug. CamCraft tidak mengarahkan jeda manual sebelum pemotongan keratan pemisahan.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=ms&commit=485ba2026fa8702e87091060be95f53cab10e857) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=ms&commit=485ba2026fa8702e87091060be95f53cab10e857).
