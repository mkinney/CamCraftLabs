+++
title = "4-axis kontinu: operasi sumbu putar"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, dan Rotary Guided: pekerjaan finishing dan roughing pada sumbu putar."
weight = 3
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Pada pengerjaan 4-axis kontinu, sumbu putar berputar sementara pahat memotong. Di CamCraft, ini mencakup lima operasi **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, dan Rotary Guided. Tiga yang pertama mengerjakan bentuk putar, seperti poros atau bahan awal cam. Rotary Flow mengerjakan pita di antara rantai pemandu yang dipilih; Rotary Guided menjalankan lintasan sepanjang komponen, yang diarahkan oleh rantai pemandu yang dipilih. Pengaturan, nilai bawaan, dan penolakannya ada di referensi [Operasi multi-sumbu](@/guide/multi-axis/operations-multiaxis.md); halaman ini membahas hal yang tidak dibahas di referensi tersebut: bagaimana sumbu dicocokkan dengan mesin, kecepatan pemakanan, post processor, dan contoh langkah kerja.

## Cara sumbu ditemukan

Pada tab Passes, **Rotation axis** menyatakan arah sumbu operasi. Tanpa sumbu operasi, CamCraft memakai garis sumbu putar mesin yang terpasang yang melalui titik nol kerja. Jika keduanya tidak dinyatakan, CamCraft menentukan sumbu dengan mencocokkannya dari mesh. Model harus sesuai dengan sumbu yang ditetapkan. Ketidaksesuaian ditolak dengan pesan yang menyebutkan namanya.

Letakkan titik nol kerja pada garis tengah sumbu putar. Pada meja A yang berputar mengelilingi X, sumbunya searah X. Huruf sumbu yang ditulis oleh post berasal dari mesin yang terpasang: A pada Doosan DNM, microARC 4, atau HRT210, dan C pada `millturn.mch`. Pemeriksaan mesin saat post tetap menilai jangkauan dan jarak gerak.

## Kecepatan pemakanan pada gerakan sumbu putar

`tormach.cps` memakai kecepatan pemakanan inverse-time (`G93`) untuk gerakan simultan A mengelilingi X. Waktunya adalah yang lebih lama dari dua hal: waktu bagi pahat untuk menempuh lintasan hasil post pada kecepatan pemakanan operasi, dan waktu bagi A untuk berputar pada laju yang dinyatakan di file mesin. Gerakan yang hanya memutar A tetap dalam `G94` dengan F dalam derajat per menit. `G94` kembali sebelum setiap gerakan yang bukan pemakanan `G93` dan pada akhir bagian program. File mesin harus menyatakan laju A (`max_normal_speed`); jika tidak, post processor menolak. [Program 4-axis kontinu pertama Anda](@/guide/getting-started/first-continuous-4axis-part.md) membaca program semacam itu baris demi baris.

`haas.cps` memakai aturan waktu yang sama untuk A mengelilingi X, dengan tiga perbedaan yang berasal dari manual Haas. Gerakan yang hanya memutar A juga merupakan gerakan `G93`: dalam `G94`, kontrol mengubah F menjadi laju A melalui Setting 34 (diameter komponen), yang tidak dapat dilihat oleh post processor. Gerakan cepat yang memutar A berupa `G93 G1` pada kecepatan pemakanan linear tercepat yang dinyatakan mesin, bukan `G0`: dalam gerakan cepat, sumbu-sumbu Haas tiba pada waktu yang berbeda. Word F paling besar 45000, yaitu F `G93` terbesar yang diizinkan manual Haas NGC. Dengan opsi **Use rotary brake codes**, M11 ditulis sebelum gerakan `G93` pertama dan M10 setelah `G94`.

Post lain yang disertakan menulis word F biasa tanpa konversi inverse-time atau derajat per menit untuk gerakan yang memutar sumbu putar. Jika file mesin menyatakan laju suatu sumbu putar, pemeriksaan mesin menilai gerakan terhadap laju tersebut, dan `fanuc-lathe.cps` menolak gerakan cepat sumbu C bila mesin tidak menyatakan laju C. Untuk post tersebut, sistem kontrol yang mewajibkan kecepatan pemakanan inverse-time untuk gerakan simultan tidak dapat menggunakan program hasil post sebagaimana adanya.

## Post untuk gerakan putar kontinu

Post dengan keluaran TCP menulis sumbu putar yang berubah saat memotong: `fanuc.cps` dan `doosan-dnm.cps`. `tormach.cps` menulis A terhadap X yang berubah di dalam suatu operasi tanpa TCP: post ini sendiri mengubah setiap titik ke dalam kerangka meja, membiarkan hitungan A terus bertambah melewati 360 (PathPilot tidak menggulung balik A), dan menulis gerakan yang memutar A dalam inverse time (`G93`), dengan dibatasi pada kecepatan pemakanan dan pada laju A yang dinyatakan mesin. `haas.cps` juga melakukan post gerakan A terhadap X kontinu tanpa TCP, dengan aturan kecepatan pemakanan di atas. Post yang tidak mendukung mode tersebut menolaknya. Lihat [Mesin, kinematika, dan TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Operasi putar menjalankan pemeriksaan medan radial: pita pemotong diperiksa terhadap permukaan hasil fitting, benda kerja, dan komponen, untuk mendeteksi pahat yang memotong di tempat yang tidak seharusnya. Jika mesh diimpor lebih kasar daripada yang dijanjikan, kelebihannya dikurangkan dari batas penyimpangan yang diizinkan dalam pemeriksaan, dan jika melampaui itu operasi ditolak. Benda kerja yang dimaksud adalah solid benda kerja milik setting benda kerja.

## Muka ujung dan cekam

Rotary Parallel melakukan finishing pada seluruh model, termasuk kedua muka ujungnya, sampai ke sumbu. Batang pada sumbu putar dipegang di satu ujung. Jika model berakhir di tempat batang masih berlanjut masuk ke cekam, lintasan pada muka ujung tersebut merupakan potongan yang menembus batang. Karena itu Rotary Parallel membaca benda kerja. Jika benda kerja berlanjut melewati suatu ujung model lebih dari satu diameter pahat, pusat bola tidak bergerak melewati ujung itu: muka ujung tersebut dibiarkan, dan catatan pada operasi menyebutkan nama ujungnya. Jika benda kerja berakhir bersama model, atau berlanjut sejauh satu diameter pahat atau kurang, muka ujung dipotong sampai ke sumbu. Buat benda kerja sepanjang batang yang sebenarnya, agar CamCraft melihat bahan yang memang ada, dan buktikan program dengan uji potong di udara. Tidak ada pengaturan yang mengubah aturan ini.

Rotary Offset memerlukan dua putaran sumbu putar untuk setiap level potong. File microARC 4 yang disertakan tidak menyatakan limit travel A dan mengizinkan hitungan A yang kontinu. Penolakan travel -360..360 yang dahulu tidak berlaku lagi. File mesin kustom dapat menyatakan travel A; post menolak hitungan yang melewati limit tersebut. Hal ini tidak memverifikasi pengaturan sistem kontrol, kabel, atau fixture pada mesin yang sebenarnya.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Sumbu putar di sisi kanan meja

Panduan langkah demi langkah ([dengan indeks](@/guide/getting-started/first-4axis-part.md) dan [kontinu](@/guide/getting-started/first-continuous-4axis-part.md)) menempatkan cekam di ujung -X: X0 berada di muka ujung bebas batang dan batang membentang ke -X. microARC 4 juga dapat dipasang di sisi kanan meja. Dalam hal itu cekam berada di ujung +X dan batang membentang ke +X dari X0. Yang berubah:

1. **File mesin.** Tanda vektor `axis` sumbu putar adalah arah positif putaran A (`assets/machines/AGENTS.md`). Di sisi kanan, unit dibalik ujung ke ujung, sehingga A positif memutar komponen ke arah sebaliknya terhadap +X mesin. Pasang **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Ini adalah file sisi kiri `tormach-770mx-microarc4.mch` dengan `"axis": [-1.0, 0.0, 0.0]` pada komponen `arc4`. Post Tormach membalik tanda word A untuk file ini: kemiringan 90 derajat di-post sebagai `G0 A-90` (dikunci oleh `a_reversed_a_vector_posts_the_angle_negated` di `crates/app/tests/tormach_fourth_axis.rs`). Jangan memutuskan hanya berdasarkan sisi meja: putuskan dengan pemeriksaan MDI di bawah.
2. **Orientasi komponen.** Tempatkan muka ujung bebas batang pada G54 X0 dan ujung sisi cekam di +X. Y0 dan Z0 tetap pada garis sumbu A seperti sebelumnya. Tempatkan model dan benda kerja sehingga batang membentang ke +X dari X0, sebagaimana posisinya di mesin. Rotary Parallel membiarkan muka ujung model di sisi cekam, yang sekarang merupakan ujung +X, bila benda kerja berlanjut melewatinya lebih dari satu diameter pahat; catatan pada operasi menyebutkan nama ujungnya. Buat benda kerja sepanjang batang yang sebenarnya.
3. **Periksa arah putaran A di mesin.** Dalam MDI, dengan pahat berada cukup jauh dan aman, jalankan `G0 A90` dari A0. Jika sisi yang menghadap bagian depan mesin (-Y) berpindah ke atas, gunakan `tormach-770mx-microarc4.mch`. Jika bagian belakang (+Y) yang naik ke atas, gunakan file sisi kanan. Lakukan post lagi setelah ada perubahan. Jangan jalankan program sebelum pemeriksaan ini lulus.

**Hasil yang diberikan post.** Komponen dari [panduan langkah demi langkah dengan indeks](@/guide/getting-started/first-4axis-part.md), yang dibalik ujung ke ujung ke sisi kanan dengan file sisi kanan, menghasilkan program sisi kiri dengan tanda setiap word X, Y, I, dan J yang berubah. Word Z tidak berubah. Word A sisi kiri adalah `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Di sisi kanan word tersebut sama, tetapi muka di bawah batang di-post sebagai `G0 A-180`. Posisi itu sama dengan A180, tetapi dari A90 sumbu putar berputar 270 derajat ke arah sebaliknya, bukan 90 derajat. Z berada di `G53 G0 Z0` sebelum setiap indeks. Pengujian `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) mengunci hal ini.

Halaman ini belum memiliki hasil pembacaan simulator untuk program sisi kanan, dan tidak ada untuk pengaturan PathPilot yang juga membalik A. Jika Anda mengatur pengaturan semacam itu pada sistem kontrol, A dibalik dua kali (sekali di post, sekali di sistem kontrol), jadi gunakan salah satu saja, dan buktikan dengan pemeriksaan MDI di atas serta uji potong di udara.

## Resep: finishing poros pada meja A

1. Pasang mesin Doosan DNM atau microARC 4, beserta post-nya.
2. Impor poros dengan sumbunya sepanjang X, dan tempatkan titik nol benda kerja pada garis sumbu putar.
3. Tambahkan **Rotary Offset** untuk pengkasaran: atur **Stepdown** radial serta stasiun atas dan bawah.
4. Tambahkan **Rotary Parallel** dengan pahat bola, Cusp height 0.05, kemiringan lead dan kemiringan samping bernilai nol.
5. Jalankan keduanya dan baca penolakannya, jika ada. Lakukan post dengan post Doosan.

Untuk melakukan pengkasaran dengan lintasan yang sama dengan lintasan finishing komponen, atur **Stepdown (radial)** pada tab Passes di Rotary Parallel sebagai pengganti Rotary Offset, dengan **Stock to leave** untuk finishing. Operasi ini kemudian memotong lintasannya dalam beberapa level, dari radius luar benda kerja turun sampai allowance yang disisakan, dan melewati gerakan yang potongannya hanya mengenai udara. Selesaikan dengan Rotary Parallel kedua tanpa kedalaman potong bertahap. Lihat [Kedalaman potong pada Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Pilih **Rotary Flow** di grup **Multi-axis** pada aplikasi desktop, atau buat operasi `rotary_flow` melalui MCP. Gunakan pahat ball-nose dan pilih rantai pemandu pada model. Dua rantai membatasi satu pita; tiga rantai atau lebih mengerjakan pita-pita yang berurutan. Satu rantai heliks dapat menentukan satu putaran penuh. Operasi ini memeriksa sapuan bola terhadap komponen. Kontrol sumbu, pengaturan, dan penolakannya ada di [referensi Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Untuk melakukan pengkasaran komponen yang tidak bulat (oval, komponen bercuping, bilah) dari benda kerja batang, atur **Stepdown (radial)** pada tab Passes. Operasi ini kemudian memotong pola yang sama dalam beberapa level, masing-masing berada satu kedalaman potong di sebelah dalam level di atasnya, dari radius luar benda kerja turun sampai allowance yang disisakan, dan melewati gerakan yang potongannya hanya mengenai udara. Pita yang tidak mencakup seluruh benda kerja menyisakan dinding di sampingnya, yang dapat tertabrak oleh shank pahat pada level yang dalam: verifikasi kemudian memblokir post. Setelah itu, selesaikan dengan Rotary Flow kedua tanpa kedalaman potong bertahap. Lihat [Kedalaman potong pada Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Pilih **Rotary Guided** di grup **Multi-axis** pada aplikasi desktop, di sebelah Rotary Flow, atau buat operasi `rotary_guided` melalui MCP. Gunakan pahat ball-nose dan pilih satu atau beberapa rantai pemandu pada model, misalnya tepi galur pada batang berpuntir. Setiap lintasan berjalan sepanjang komponen dalam satu arah, melengkung mengikuti pemandu: pemandu mengarahkan lintasan dan tidak membatasi area. Lintasan mencakup komponen di sekeliling penuh; **Axial window** pada tab Passes membatasinya di sepanjang sumbu.

Contoh resep untuk batang yang arah puntirannya berbalik:

1. Pasang batang pada sumbu A seperti untuk Rotary Parallel, dengan benda kerja bulat yang menutupinya.
2. Tambahkan **Rotary Guided** dengan pahat bola (misalnya bola 6 mm).
3. Pada tab Geometry, pilih rantai tepi dari satu galur: tepi yang membentang di sepanjang batang searah dengan lintasan, bukan loop ujung (itu ditangani Rotary Flow). Ctrl+klik menambahkan setiap potongan tepi galur, dan label chip menampilkan **Guide 1**. Pilih rantai kedua untuk **Guide 2** di bagian yang tidak dijangkau rantai pertama di sepanjang sumbu; pemandu yang tumpang tindih di sepanjang sumbu harus berpuntir sama, jika tidak, operasi menolaknya dengan menyebutkan namanya.
4. Atur **Cusp height** (atau **Stepover** yang ditentukan) dan, untuk mengerjakan sebagian panjang komponen, **Axial window**.
5. Buat lintasan pahat (Generate). Catatannya menyebutkan di mana arah puntiran berganti; sumbu A berbalik arah di sana. Lakukan post dengan post-processor Tormach PathPilot: itulah post-processor yang dikunci oleh program acuan (golden program) jenis operasi ini dan kasus katalognya.

Untuk melakukan pengkasaran batang dengan lintasan yang sama sebelum finishing, atur **Stepdown (radial)** pada tab Passes di Rotary Guided pertama, dengan **Stock to leave** untuk finishing. Operasi ini memotong lintasan secara bertingkat, tiap tingkat ditahan satu kedalaman potong di sebelah dalam tingkat di atasnya, mulai dari radius luar benda kerja ke arah radius yang lebih kecil, dan melewati bagian kosong yang tidak ada bahannya. Operasi ini memerlukan benda kerja dari setting benda kerja dan pahat ujung bola yang dapat memotong di pusatnya (centre-cutting). Lalu selesaikan dengan Rotary Guided kedua tanpa kedalaman potong. Lihat [Kedalaman potong pada Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Loop ujung atau pemandu lain yang berbalik arah di sepanjang sumbu, dua pemandu yang tidak sesuai pada satu posisi, pahat rata, serta kemiringan lead atau kemiringan samping yang ditentukan akan ditolak, dengan pesan yang menyebut namanya. Pengaturan dan daftar lengkapnya ada di [referensi Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Belum diimplementasikan

- Membungkus gambar kerja 2D (teks gravir atau pola) mengelilingi silinder. Engrave dan Trace membuat potongan pada bidang datar; tidak ada operasi yang membentangkan gambar kerja ke sumbu putar.
- Kecepatan pemakanan inverse-time untuk konfigurasi sumbu putar sembarang. Mode kontinu Tormach dan Haas mencakup meja A yang berputar pada sumbu X.
- Pengaturan untuk batas aksial Rotary Parallel. Hanya benda kerja yang menentukan muka ujung mana yang disisakan.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
