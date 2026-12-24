+++
title = "Urutan operasi"
description = "Cara menyusun urutan operasi sesuatu kerja, dan cara CamCraft membantu anda memeriksa urutan itu."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Urutan sesuatu atur cara ialah keputusan pemesinan, dan ia salah satu kemahiran utama dalam CAM. Operasi yang sama dalam urutan yang berbeza boleh membuat pemotongan dengan lebih cepat, memegang dengan lebih baik, meninggalkan kemasan yang lebih elok atau mematahkan mata alat. CamCraft memascaproses operasi mengikut urutan yang ditunjukkan oleh pelayar, jadi urutan yang anda pilih ialah urutan yang dijalankan oleh mesin.

## Prinsip, dan sebabnya

- **Pemesinan muka dahulu.** Pemesinan muka menghasilkan satu datum yang rata dan Z yang diketahui. Setiap kedalaman selepas itu diukur dari permukaan yang anda potong, bukan dari potongan gergaji yang kasar.
- **Larikan kasar sebelum kemasan.** Larikan kasar membuang sebahagian besar bahan dan meninggalkan basi pemesinan yang sekata. Larikan kemasan akhir kemudian membuat potongan dengan beban yang ringan dan malar, yang mengekalkan pesongan dan haus mata alat stabil serta permukaan yang konsisten.
- **Pemotongan berat semasa bahagian masih tegar.** Buang bahan pukal semasa bahan kerja masih berupa blok pepejal. Dinding nipis, rusuk tinggi dan bos kecil dibuat paling akhir, kerana sebaik sahaja ia berdiri sendiri, ia melentur, menggeletar dan boleh bergerak semasa pemotongan.
- **Mata alat besar dahulu, kemudian mata alat kecil untuk bahan yang ditinggalkannya.** Pemotong besar membuang bahan dengan cepat tetapi tidak dapat memasuki bucu yang sempit. Pemotong yang lebih kecil kemudian membersihkan hanya bahan yang tinggal, jadi ia meluangkan sedikit masa untuk memotong dan kurang haus.
- **Lubang secara berperingkat.** Buat tanda (spot) atau gerudi pusat dahulu supaya gerudi bermula dengan sepusat, kemudian gerudi, kemudian rim (ream), menggerek, tap atau kisar bebenang (thread mill). Sama ada hendak menggerudi sebelum atau selepas poket di tempat yang sama bergantung pada pembuangan serpihan dan pada penembusan: menggerudi dahulu memberikan lubang permulaan kepada pemotong poket, manakala menggerudi kemudian bermakna gerudi bertemu permukaan dasar yang rata dan bukannya yang terputus-putus.
- **Serong dan penyahburan paling akhir.** Buang ketajaman tepi hanya selepas muka yang membentuknya sudah siap dikemas, jika tidak laluan seterusnya meninggalkan bur baharu atau membuang serong itu.
- **Pertukaran mata alat berbanding pengumpulan mengikut ciri.** Melakukan semua operasi bagi satu mata alat sekali gus menjimatkan pertukaran mata alat. Melakukan semua operasi bagi satu ciri sekali gus boleh menjimatkan penentududukan semula dan memastikan larikan kasar dan kemasan akhir sesuatu ciri berdekatan dari segi masa. Tiada satu pun yang sentiasa lebih baik: utamakan pertukaran yang lebih sedikit melainkan bahagian itu bergerak atau menyejuk antara laluan yang mesti sepadan.
- **Kumpulkan mengikut persediaan.** Lakukan dalam persediaan pertama apa sahaja yang diperlukan oleh persediaan kedua untuk memegang dan menentududukkan bahagian: muka datum yang bersih, tepi yang bersegi tepat, lubang gerek penentu kedudukan. Lihat [Persediaan](@/guide/set-up/setups.md).
- **Melarik.** Larik muka hujung, buat larikan kasar pada bahagian luar, buat kemasan akhir pada bahagian luar, potong alur, potong bebenang, kemudian potong pisah. Lakukan kerja dalaman (menggerudi dan menggerek) sebelum bahagian itu dilemahkan oleh alur yang dalam atau juntaian yang panjang.
- **Berbilang paksi.** Kumpulkan laluan yang berkongsi sudut condong atau sudut indeks, dan susun indeks supaya paksi putar bergerak sesedikit mungkin.

Ini ialah amalan, bukan hukum. Bahagian yang nipis dan panjang mungkin lebih baik dikemas di tengah-tengah atur cara supaya ia kekal tegar, dan bahan yang lembut mungkin tidak memerlukan kemasan berasingan langsung. Pilih mengikut bahagian yang ada di hadapan anda.

## Cara CamCraft menyokong urutan

### Menyusun semula

Seret operasi dalam pelayar untuk memindahkannya, atau panggil alat MCP `reorder_operation` untuk memindahkan satu operasi ke sebelum atau selepas operasi lain dalam persediaan yang sama. Kedua-duanya menjalankan perintah boleh buat asal yang sama, jadi satu buat asal membatalkan pemindahan itu. Memindahkan operasi ke persediaan lain ditolak: operasi itu milik satu persediaan, jadi ciptalah ia di sana.

Urutan itu disimpan bersama projek dan merupakan satu-satunya urutan atur cara. Pascapemprosesan membacanya, begitu juga simulasi dan baki bahan, jadi apa yang anda lihat dalam pelayar ialah apa yang dipascaproses dan disimulasikan. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md).

### Operasi yang kemudian melihat operasi yang terdahulu

Untuk jenis operasi itu sendiri, lihat [Operasi](@/guide/operations/_index.md).

CamCraft melakukan pemotongan pada bahan kerja secara berturutan mengikut urutan atur cara, jadi sesuatu operasi melihat bahan yang ditinggalkan oleh operasi terdahulu:

- **3D Pocket** mempunyai pilihan **Rest roughing**: turutan laluan penutup (closing ladder) yang membuat pemotongan pada bahan yang masih ditinggalkan oleh laluan aras, pada separuh langkah.
- Pemeriksaan jangkauan dan pemegang alat bagi **Drill** membaca permukaan yang ditinggalkan oleh operasi terdahulu dalam persediaan itu. Menggerudi selepas poket dinilai terhadap permukaan dasar poket, bukan bahagian atas asal bahan kerja.
- Persediaan baharu boleh mengambil bahan kerjanya daripada apa yang ditinggalkan oleh persediaan sebelumnya, jadi pengesahan, pemesinan baki bahan dan pemeriksaan lekapan bagi persediaan itu melihat bahagian yang telah dimesin. Lihat [Membawa bahan kerja ke persediaan seterusnya](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Oleh sebab itu, memindahkan sesuatu operasi boleh mengubah apa yang dilakukan oleh operasi lain. Selepas menyusun semula, jana semula operasi yang berada selepasnya dan periksa hasilnya.

### Penolakan yang bergantung pada urutan

CamCraft lebih rela menolak daripada membuat pemotongan dengan atur cara yang buruk (lihat [Membaca penolakan](@/guide/reference/refusals.md)). Sesetengah penolakan berpunca daripada urutan, kerana ia menilai mata alat terhadap bahan yang masih ada pada ketika itu:

- Gerudi yang lurahnya tidak sampai ke dasar lubang ditolak dengan mesej seperti "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (jangkauan lurah mata alat tidak mencukupi; melepasi jarak itu, batang disuap ke dalam baki bahan yang belum dipotong, iaitu perlanggaran). Oleh sebab semakan ini membaca bahan kerja yang ditinggalkan oleh operasi terdahulu, mengalihkan gerudi ke selepas poket yang telah merendahkan permukaan boleh menghilangkan penolakan itu, dan mengalihkannya ke sebelum poket boleh menyebabkan penolakan itu muncul semula.
- Batang atau pemegang alat yang berada di ruang kosong, kerana operasi terdahulu dalam persediaan itu telah membuang bahan di situ, tidak disabitkan melanggar. CamCraft membaca semula setiap sabitan batang atau pemegang alat berbanding bahan yang masih ditinggalkan oleh operasi terdahulu, sama seperti yang dilakukannya bagi pergerakan pantas dan terjunan. Sabitan kekal bagi pergerakan pantas, pergerakan condong dan pergerakan pertama sesuatu kitaran, dan di mana-mana sahaja bahan terdahulu tidak dapat dibaca. Pemegang alat yang berada di atas bahan yang masih tinggal tetap ditolak.
- Tap dinilai pada teras bebenangnya. Tap yang picnya terlalu kasar sehingga tidak meninggalkan teras akan ditolak dengan mesej yang menamakannya ("tap leaves no thread core" (tap tidak meninggalkan teras bebenang)).

Urutan juga dinilai. Tap atau pemotong kisar bebenang dibaca berbanding bahan kerja yang ditinggalkan oleh bahagian program yang mendahuluinya: lubang yang tidak dibuka cukup dalam oleh mana-mana operasi terdahulu dalam persediaan itu ditolak dengan mesej yang menamakan lubang tersebut ("the hole at (x, y) is not drilled yet" (lubang di kedudukan itu belum digerudi)). Susun mengikut urutan tanda pusat, gerudi, kemudian kisar bebenang atau tap, dan gunakan simulasi untuk mengesahkannya.

Lubang tembus boleh tembus keluar ke ruang terbuka di bawah bahagian. Apabila gerudi telah menembusi sebuah cuping (lug) masuk ke dalam celah, seperti celah antara dua cuping pada kelevis atau ruang kosong di bawah juntaian, tap atau pemotong kisar bebenang boleh turun ke dalam celah itu. Semakan ini membaca bahan yang benar-benar ditinggalkan oleh operasi terdahulu di atas lubang itu, bukan hanya permukaan atas. Bahan kerja yang tidak dibuka oleh mana-mana gerudi tetap ditolak.

### Simulasi sebagai semakan

Jalankan **Simulate** langkah demi langkah mengikut urutan program sebelum pascapemprosesan, dan gunakan **Deviate** untuk melihat tempat bahan masih tertinggal atau tempat program telah memotong masuk ke dalam bahagian. Urutan yang salah selalunya kelihatan di situ dahulu: mata alat yang memotong ruang kosong, larikan kemasan akhir yang bertemu bahu tebal, gerudi yang memasuki baki bahan yang belum dipotong.

## Contoh kerja

Sebuah plat kecil, 80 x 50 x 20 mm, dengan satu poket, empat lubang tembus dan tepi luar yang diserongkan. Draf pertama, mengikut urutan operasi itu dibuat:

| # | Operasi | Alat |
|---|---|---|
| 1 | Serong tepi luar | Pemotong kisar serong 90 darjah |
| 2 | Poket (kemasan, kedalaman penuh) | Pengisar hujung 6 mm |
| 3 | Gerudi empat lubang | Gerudi 8 mm |
| 4 | Mengisar muka atas | Mata alat mengisar muka 50 mm |
| 5 | Poket (larikan kasar) | Pengisar hujung 12 mm |

Selepas disusun semula dengan pelayar (atau `reorder_operation`):

| # | Operasi | Alat |
|---|---|---|
| 1 | Mengisar muka atas | Mata alat mengisar muka 50 mm |
| 2 | Poket (larikan kasar) | Pengisar hujung 12 mm |
| 3 | Poket (kemasan) | Pengisar hujung 6 mm |
| 4 | Gerudi empat lubang | Gerudi 8 mm |
| 5 | Serong tepi luar | Pemotong kisar serong 90 darjah |

Sebab urutan kedua lebih baik:

- Operasi mengisar muka dialihkan ke permulaan, jadi setiap kedalaman selepasnya diukur dari bahagian atas yang telah melalui pemotongan.
- Poket dibahagikan kepada larikan kasar kemudian kemasan. Pemotong besar membuang sebahagian besar bahan dan pemotong kecil hanya membersihkan serta membuat kemasan, dan bukannya pemotong kecil melakukan segala-galanya.
- Lubang dibuat selepas poket, jadi gerudi tidak diganggu oleh dinding poket daripada larikan kasar dan jangkauannya diperiksa berbanding permukaan yang wujud pada ketika itu.
- Serongan dibuat paling akhir, selepas muka atas dan tepi poket yang diserongkannya siap dikemaskan, supaya tiada larikan kemudian meninggalkan gerigis padanya.
- Mata alat besar dijalankan dahulu, dan kemasan yang halus dijalankan paling akhir.

Untuk beralih daripada senarai pertama kepada senarai kedua, alihkan "Mengisar muka atas" dan poket larikan kasar ke bahagian atas senarai, kemudian poket kemasan dan gerudi, serta "Serong tepi luar" ke hujung. Kemudian jalankan simulasi dan periksa hasilnya sebelum pascapemprosesan.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
