+++
title = "Kecepatan pemakanan dan putaran"
description = "Kecepatan potong, beban geram, kontak pahat, dan penipisan geram, serta tempat CamCraft menyimpan dan membatasinya."
weight = 1
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Kecepatan pemakanan dan putaran adalah dua angka yang menentukan apakah suatu pemotongan cepat, bersih, dan aman bagi pahat: seberapa cepat pahat berputar, dan seberapa cepat pahat bergerak.

## Prinsip-prinsipnya

**Surface speed** adalah seberapa cepat mata potong bergerak melalui bahan pada diameter luar pahat. Nilainya bergantung pada bahan benda kerja dan bahan pahat, bukan pada ukuran pahat. **Beban geram** (asutan per gigi, `fz`) adalah banyaknya bahan yang diambil setiap mata potong per putaran. Jika terlalu kecil, mata potong menggesek alih-alih memotong dan menjadi aus; jika terlalu besar, mata potong kelebihan beban.

Dua rumus yang mengubahnya menjadi pengaturan mesin:

- putaran spindel: `n = Vc x 1000 / (pi x D)`, dengan `Vc` dalam m/min, `D` dalam mm, dan `n` dalam rpm (dalam satuan inci, `n = Vc x 12 / (pi x D)` dengan `Vc` dalam kaki per menit dan `D` dalam inci);
- kecepatan pemakanan: `vf = fz x z x n`, dengan `z` sebagai jumlah mata potong.

**Kontak pahat.** Kontak radial (`ae`, yaitu step over) adalah seberapa besar bagian diameter yang memotong ke arah samping; kontak aksial (`ap`, yaitu kedalaman potong) adalah seberapa dalam. Kedalaman aksial yang besar dengan kontak radial yang ringan adalah cara yang lazim untuk memanfaatkan seluruh panjang galur.

**Penipisan geram.** Jika kontak radial kurang dari setengah diameter, setiap mata potong keluar dari pemotongan sebelum sempat mengambil geram setebal penuh. Geram yang sebenarnya lebih tipis daripada `fz`. Untuk pemotongan dengan bahu tegak lurus, rasionya adalah `2 x sqrt(r - r^2)`, dengan `r = ae / D`. Untuk mempertahankan tebal geram yang diinginkan pada step over ringan, naikkan kecepatan pemakanan yang diprogram dengan kebalikan rasio tersebut. Kompensasi ini memiliki batas: pada step over yang sangat ringan faktornya melonjak tak terkendali, sehingga faktor itu ditahan.

**Kecepatan pemakanan plunge dan ramp.** Plunge membebani pahat secara aksial, arah tempat pisau frais jari paling lemah dan geram tidak dapat keluar, sehingga kecepatan pemakanan plunge jauh lebih rendah daripada kecepatan pemakanan potong. Gerakan masuk ramp atau heliks menyebarkan gerak turun sepanjang lintasan yang lebih panjang.

**Membaca pemotongan.** Suara yang stabil dan rata berarti benar. Suara melengking atau chatter berarti kecepatan atau kontak pahat salah. Geram seharusnya keluar sebagai gulungan yang bersih dengan warna seragam. Geram biru atau gelap pada baja, atau geram yang meleleh dan menempel pada aluminium, berarti panasnya terlalu tinggi untuk kecepatan pemakanan tersebut. Ini adalah petunjuk untuk pemotongan pertama, bukan angka.

**Mesin yang kurang kaku** memerlukan kontak pahat yang lebih kecil dan kecepatan pemakanan yang lebih rendah sebelum memerlukan putaran yang lebih rendah. Meringankan kontak radial biasanya merupakan perubahan pertama.

## Yang dilakukan CamCraft

Pada tab **Feeds** suatu operasi:

- **Spindle speed** ditampilkan dan dapat diedit sebagai rpm, atau sebagai kecepatan potong berdasarkan diameter pahat: m/min dalam dokumen milimeter, kaki permukaan per menit (SFM) dalam dokumen inci. Nilai putaran disimpan pada pahat.
- **Feed** dan **Plunge feed** adalah angka yang terpisah pada operasi.
- **Climb milling** berupa kotak centang (lihat [Strategi lintasan pahat](@/guide/fundamentals/toolpath-strategy.md)).
- Grup **Cutting data** menyimpan bahan benda kerja dokumen, bahan mata potong pahat (HSS atau karbida), dan jumlah mata potong. Jika ketiganya dinyatakan, **Suggested** menampilkan rpm dan kecepatan pemakanan awal dari rumus di atas. Tidak ada yang berubah sampai Anda mengeklik **Apply suggestion**, dan penerapannya merupakan satu langkah yang dapat diurungkan.
- `camcraft-tools speeds` menolak diameter pahat yang nol, negatif, tidak berhingga, atau di atas 1000 mm, serta diameter yang begitu kecil sehingga putaran spindel atau kecepatan pemakanannya mengalami overflow. Saat itu perintah ini tidak mencetak angka apa pun. Pesan penolakannya menyebutkan bahan pahat dan diameternya. Perintah ini menerima diameter di atas 0 dan hingga 1000 mm. **Suggest feeds and speeds** pada pustaka pahat juga menolak diameter yang tidak di atas nol.
- Angka-angka saran berasal dari tabel bawaan kecil berisi kelompok benda kerja, termasuk logam, plastik, dan bahan router berbasis kayu, dengan nilai awal yang konservatif. Nilai-nilai itu adalah titik awal, bukan batas. Saran tetap berada dalam batas spindel mesin pada setting benda kerja. Jika tidak ada mesin yang dipasang, saran mengikuti batas file mesin bawaan, yaitu file yang digunakan post untuk memeriksa setting benda kerja, sehingga rpm yang disarankan lolos post. Catatannya kemudian menyatakan hal itu ("no machine is mounted on this setup: the post checks it against the default machine file" (tidak ada mesin yang dipasang pada setting benda kerja ini: post memeriksanya terhadap file mesin bawaan)). Tabel ini tidak mencakup semua jenis pahat: jika tidak dapat memberi saran, tabel menyatakannya dengan menyebut nama jenis pahat itu.
- Kompensasi penipisan geram hanya diterapkan jika operasi menyatakan beban kontak pahat optimal. Adaptive clearing menyatakannya.
- Pahat bubut dapat menyatakan kecepatan potong konstan dan asutan per putaran; post kemudian menulis kecepatan potong konstan dengan pembatas rpm maksimum.

**Batas yang diberlakukan CamCraft.** Saran dibatasi pada rentang spindel dan batas atas kecepatan pemakanan yang dinyatakan oleh mesin yang dipasang, dan setiap pembatasan disebutkan dalam saran. Secara terpisah, gerbang program menolak mem-post operasi yang pahatnya berjalan di atas atau di bawah rpm yang dinyatakan mesin, serta operasi yang perkiraan daya spindelnya melebihi daya yang dinyatakan mesin (hanya jika mesin, bahan, mata potong, dan kontak pahat semuanya dinyatakan; CamCraft tidak membuat klaim dari angka yang tidak dinyatakan).

Setting benda kerja yang memutar benda kerja juga dapat menyatakan **batas rpm pencekam benda kerja** (rating cekam atau kolet). Pada kecepatan potong konstan, batas atas rpm menjadi nilai terendah di antara batas mesin, pahat, dan pencekam benda kerja. Pada rpm konstan, operasi yang melebihi batas itu ditolak dengan pesan yang menyebut nama operasinya, bukan dibatasi, karena pemotongan direncanakan pada putaran tersebut. Ini mencakup pembubutan dengan komponen terpasang di spindel pada mesin frais, yang mensyaratkan rating kolet. Pengefraisan biasa tidak memutar benda kerja. Lihat [Setting benda kerja](@/guide/set-up/setups.md) dan [Pencekaman benda kerja](@/guide/set-up/workholding.md).

CamCraft tidak mengukur suara atau warna geram dan tidak memodelkan kekakuan mesin. Dari pemotongan pertamalah Anda mengetahui apakah angka-angkanya sesuai.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
