+++
title = "Kemasan permukaan dan toleransi"
description = "Jarak sisi antara laluan dan ketinggian rabung, basi kemasan, tetapan toleransi dan mengekalkan saiz merentas persediaan."
weight = 6
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Prinsip

**Ketinggian rabung.** Mata alat hujung bebola atau berhidung bulat yang beralih melintasi permukaan melengkung meninggalkan rabung antara laluan. Bagi bebola berjejari `R` dan jarak sisi antara laluan `s`, ketinggian rabung ialah `h = R - sqrt(R^2 - (s/2)^2)`, iaitu kira-kira `s^2 / (8R)`. Untuk mencapai ketinggian sasaran, jarak sisi antara laluan ialah kira-kira `sqrt(8 R h)`. Mengurangkan jarak sisi itu kepada separuh mengecilkan rabung kepada satu perempat, dengan masa pemotongan dua kali ganda. Pada permukaan dasar yang rata dengan pengisar hujung rata, jarak sisi antara laluan tidak meninggalkan rabung, tetapi laluan masih mesti bertindih.

**Basi kemasan.** Tinggalkan lapisan kecil yang sekata untuk larikan kemasan akhir dan buat pemotongannya dengan beban yang ringan dan malar. Jika terlalu sedikit, mata alat kemasan akan bergesel pada hasil larikan kasar yang tidak sekata; jika terlalu banyak, ia akan terpesong.

**Toleransi pada model berbanding laluan mata alat.** Model mempunyai toleransi dimensi (apa yang dibenarkan oleh lukisan). Laluan mata alat mempunyai toleransinya sendiri: ralat terbesar akibat penghampiran bentuk lengkung menggunakan pergerakan pendek. Pastikan toleransi laluan mata alat jauh di dalam toleransi bahagian, contohnya sebahagian kecil daripadanya. Nilai yang lebih ketat menghasilkan atur cara yang lebih besar dan pergerakan yang lebih perlahan pada mesin.

**Mengekalkan toleransi merentas persediaan.** Setiap pengapitan semula menambah ralat kedudukan. Ciri yang mesti mengekalkan hubungan yang ketat antara satu sama lain sebaik-baiknya dibuat pemotongannya dalam persediaan yang sama, atau diletakkan kedudukannya daripada datum yang dikongsi seperti lubang yang dijara atau muka yang telah dimesin.

## Apa yang dilakukan oleh CamCraft

- **Cusp height** ialah tetapan pada operasi pengisaran. Dalam jenis kemasan 3D, ia ialah had ralat yang dibenarkan untuk kemasan: garisan dan aras dijarakkan berdasarkannya, jadi rabung yang tinggal adalah kira-kira setinggi nilai itu (lebih sedikit apabila nilai ketinggian rabung itu kasar). Apabila jarak sisi antara laluan ialah **Auto**, CamCraft mengiranya daripada ketinggian rabung dan mata alat mengikut hukum rabung; jarak sisi yang dinyatakan akan mengatasinya.
- **Chord tolerance** tersedia pada corak kemasan akhir 3D yang menawarkan garisan dan arka yang dipadankan. Ia mengehadkan ralat perentas apabila pergerakan tersebut mengikut model. **Auto** menggunakan satu perempat daripada ketinggian rabung. Tetapan ini mengawal penghampiran lengkung, berasingan daripada ketinggian rabung antara laluan.
- **Pemeriksaan rabung** pada kemasan akhir 3D melaporkan rabung yang terkeluar daripada toleransi. Ia ditunjukkan dan dinamakan pada operasi, tetapi ia hanyalah nota kualiti dan tidak sekali-kali menyekat pascapemprosesan (ia bukan pemotongan yang termasuk ke dalam bahagian dan bukan juga perlanggaran).
- **Stock to leave** ialah basi kemasan.
- **Setups** membawa bahan kerja dan ofset titik sifar bahan kerja antara persediaan (**Carry stock and WCS over**), dan persediaan yang kemudian boleh melihat bahan yang ditinggalkan oleh persediaan terdahulu. Lihat [Persediaan](@/guide/set-up/setups.md).

CamCraft tidak membaca toleransi daripada model, dan tidak memeriksa saiz yang diprogramkan berbanding lukisan. Atur cara ialah laluan alat menuju geometri model; sama ada bahagian itu memenuhi lukisan ditentukan dengan mengukurnya. Ketepatan persediaan merentas pengapitan semula bergantung pada kaedah anda memegang benda kerja dan penetapan sifar secara sentuhan, bukan sesuatu yang dapat disahkan oleh CamCraft.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
