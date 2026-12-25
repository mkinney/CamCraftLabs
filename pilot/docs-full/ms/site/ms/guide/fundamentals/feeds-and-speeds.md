+++
title = "Kadar suapan dan kelajuan"
description = "Kelajuan pemotongan, beban serpihan, penglibatan dan penipisan serpihan, serta tempat CamCraft menyimpannya dan mengenakan had padanya."
weight = 1
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Kadar suapan dan kelajuan ialah dua nombor yang menentukan sama ada sesuatu pemotongan itu pantas, bersih dan tidak merosakkan mata alat: seberapa laju mata alat berputar, dan seberapa laju ia bergerak.

## Prinsip

**Surface speed** ialah seberapa laju mata pemotong bergerak melalui bahan pada diameter luar mata alat. Ia bergantung pada bahan benda kerja dan bahan mata alat, bukan pada saiz mata alat. **Beban serpihan** (kadar suapan bagi setiap gigi, `fz`) ialah jumlah bahan yang dibuang oleh setiap seruling bagi setiap pusingan. Jika terlalu sedikit, mata alat menggesel dan bukan memotong, lalu menghauskan mata pemotong; jika terlalu banyak, mata pemotong terlebih beban.

Dua formula yang menukarkannya kepada tetapan mesin:

- kelajuan pengumpar: `n = Vc x 1000 / (pi x D)`, dengan `Vc` dalam m/min, `D` dalam mm dan `n` dalam rpm (dalam unit inci, `n = Vc x 12 / (pi x D)` dengan `Vc` dalam kaki seminit dan `D` dalam inci);
- kadar suapan: `vf = fz x z x n`, dengan `z` sebagai bilangan seruling.

**Penglibatan.** Penglibatan jejarian (`ae`, jarak langkah sisi) ialah bahagian diameter yang berada dalam pemotongan secara menyisi; penglibatan paksi (`ap`, kedalaman pemotongan) ialah sedalam mana. Kedalaman paksi yang besar dengan penglibatan jejarian yang ringan ialah cara biasa untuk menggunakan seluruh panjang seruling.

**Penipisan serpihan.** Apabila penglibatan jejarian kurang daripada separuh diameter, setiap seruling keluar daripada pemotongan sebelum ia mengambil serpihan dengan ketebalan penuh. Serpihan sebenar lebih nipis daripada `fz`. Bagi pemotongan bahu bersudut tepat, nisbahnya ialah `2 x sqrt(r - r^2)`, dengan `r = ae / D`. Untuk mengekalkan ketebalan serpihan yang dikehendaki pada jarak langkah sisi yang ringan, naikkan kadar suapan yang diprogramkan dengan songsangan nisbah itu. Pampasan ini ada hadnya: pada jarak langkah sisi yang sangat ringan, faktornya melonjak tanpa kawalan, jadi ia ditahan.

**Kadar suapan terjun dan tanjakan.** Gerakan terjun membebankan mata alat secara paksi, iaitu arah pengisar hujung paling lemah dan serpihan tidak dapat keluar, jadi kadar suapan terjun jauh lebih rendah daripada kadar suapan pemotongan. Kemasukan secara tanjakan atau heliks mengagihkan penurunan pada laluan yang lebih panjang.

**Membaca pemotongan.** Bunyi yang tetap dan sekata adalah betul. Bunyi nyaring atau gelatuk bermaksud kelajuan atau penglibatan salah. Serpihan sepatutnya keluar sebagai gulungan yang bersih dan seragam warnanya. Serpihan biru atau gelap pada keluli, atau serpihan yang cair dan terkimpal pada aluminium, bermaksud haba terlalu tinggi bagi kadar suapan itu. Ini ialah petunjuk untuk pemotongan pertama, bukan nombor.

**Mesin yang kurang tegar** memerlukan penglibatan yang lebih kecil dan kadar suapan yang lebih rendah sebelum ia memerlukan kelajuan yang lebih rendah. Penglibatan jejarian yang lebih ringan biasanya merupakan perubahan pertama.

## Apa yang dilakukan oleh CamCraft

Pada tab **Feeds** sesuatu operasi:

- **Spindle speed** dipaparkan dan boleh disunting sebagai rpm, atau sebagai kelajuan pemotongan melalui diameter mata alat: m/min dalam dokumen milimeter, kaki permukaan seminit (SFM) dalam dokumen inci. Kelajuan itu disimpan pada mata alat.
- **Feed** dan **Plunge feed** ialah nombor yang berasingan pada operasi.
- **Climb milling** ialah kotak semak (lihat [Strategi laluan alat](@/guide/fundamentals/toolpath-strategy.md)).
- Kumpulan **Cutting data** menyimpan bahan benda kerja bagi dokumen, bahan mata pemotong pada mata alat (HSS atau karbida) dan bilangan seruling. Apabila ketiga-tiganya dinyatakan, **Suggested** menunjukkan rpm dan kadar suapan permulaan daripada formula di atas. Tiada apa-apa berubah sehingga anda mengklik **Apply suggestion**, dan penggunaan cadangan itu ialah satu langkah yang boleh dibuat asal.
- `camcraft-tools speeds` menolak diameter mata alat yang sifar, negatif, tidak terhingga atau melebihi 1000 mm, dan diameter yang begitu kecil sehingga kelajuan pengumpar atau kadar suapan melimpah. Dalam hal itu, ia tidak mencetak sebarang angka. Penolakan itu menamakan bahan mata alat dan diameternya. Perintah ini menerima diameter melebihi 0 dan sehingga 1000 mm. **Suggest feeds and speeds** dalam pustaka mata alat juga menolak diameter yang tidak melebihi sifar.
- Nombor dalam cadangan itu datang daripada jadual terbina dalam yang kecil bagi kumpulan benda kerja, termasuk logam, plastik dan bahan router berasaskan kayu, dengan nilai permulaan yang konservatif. Nilai itu ialah titik permulaan, bukan had. Cadangan itu mematuhi had pengumpar mesin bagi persediaan tersebut. Jika tiada mesin dipasang, ia mematuhi had fail mesin lalai, iaitu fail yang digunakan oleh pascapemproses untuk menyemak persediaan, jadi rpm yang dicadangkan boleh dijana kodnya (post). Nota kemudian menyatakannya ("no machine is mounted on this setup: the post checks it against the default machine file" (tiada mesin dipasang pada persediaan ini: pascapemproses menyemaknya dengan fail mesin lalai)). Jadual itu tidak meliputi setiap jenis mata alat: apabila ia tidak dapat memberi cadangan, ia menyatakannya dengan menyebut nama jenis itu.
- Pampasan penipisan serpihan digunakan hanya apabila operasi menyatakan beban penglibatan optimum. Pengosongan suai menyatakannya.
- Mata alat mesin larik boleh menyatakan kelajuan pemotongan malar dan kadar suapan bagi setiap pusingan; pascapemproses kemudian menulis kelajuan pemotongan malar dengan had rpm maksimum.

**Had yang dikuatkuasakan oleh CamCraft.** Cadangan itu dihadkan kepada julat pengumpar dan siling kadar suapan yang dinyatakan oleh mesin yang dipasang, dan setiap pengehadan dinamakan dalam cadangan. Secara berasingan, pintu semakan atur cara menolak untuk menjana kod (post) bagi operasi yang mata alatnya berjalan di atas atau di bawah rpm yang dinyatakan oleh mesin, dan operasi yang anggaran kuasa pengumparnya melebihi kuasa yang dinyatakan oleh mesin (hanya apabila mesin, bahan, seruling dan penglibatan semuanya dinyatakan; CamCraft tidak membuat sebarang dakwaan daripada nombor yang tidak dinyatakan).

Persediaan yang memutarkan benda kerja juga boleh menyatakan **had rpm pemegang benda kerja** (kadaran cuk atau collet). Di bawah kelajuan pemotongan malar, siling rpm menjadi yang paling rendah antara had mesin, had mata alat dan had pemegang benda kerja. Di bawah rpm malar, operasi yang melebihi had itu ditolak dengan menyebut namanya, dan rpmnya tidak diturunkan kepada had itu, kerana pemotongan itu telah dirancang pada kelajuan tersebut. Ini termasuk kerja larik pada mesin kisar dengan bahagian dipegang dalam pengumpar, yang memerlukan kadaran collet. Pengisaran biasa tidak memutarkan benda kerja. Lihat [Persediaan](@/guide/set-up/setups.md) dan [Pemegang benda kerja](@/guide/set-up/workholding.md).

CamCraft tidak mengukur bunyi atau warna serpihan dan tidak memodelkan ketegaran mesin. Pemotongan pertama ialah tempat anda mengetahui sama ada nombor itu sesuai.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
