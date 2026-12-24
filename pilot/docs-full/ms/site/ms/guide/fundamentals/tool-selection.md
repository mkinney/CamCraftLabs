+++
title = "Pemilihan mata alat dan jangkauan"
description = "Memilih mata alat terpendek yang dapat menjangkau, dan cara CamCraft memeriksa jangkauan dan pemegang alat."
weight = 2
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Prinsip

**Mata alat terpendek yang dapat menjangkau.** Kekakuan mata alat berkurang mengikut kuasa tiga panjangnya yang tidak disokong. Gunakan mata alat yang paling pendek dan juntaian yang paling sedikit (panjang dari muka pemegang alat hingga ke hujung) yang menjangkau ciri paling dalam dengan kelegaan untuk pemegang alat. Lihat [Ketegaran](@/guide/fundamentals/rigidity.md).

**Diameter berbanding bahagian.** Mata alat tidak boleh membuat potongan sudut dalam yang lebih tajam daripada jejarinya sendiri, jadi jejari selekoh dalam yang terkecil mengehadkan saiz mata alat terbesar untuk kemasan akhir selekoh itu. Larikan kasar boleh menggunakan mata alat yang lebih besar; mata alat yang lebih kecil kemudian membersihkan baki yang tinggal (pemesinan baki, lihat [Strategi laluan mata alat](@/guide/fundamentals/toolpath-strategy.md)). Dalam poket yang sempit, mata alat juga mesti muat pada lebar tersempit dengan ruang untuk bergerak.

**Seruling dan bahan.** Bilangan seruling yang lebih sedikit meninggalkan lebih banyak ruang untuk serpihan, yang sesuai untuk bahan lembut dan melekit serta alur yang dalam. Lebih banyak seruling membolehkan kadar suapan yang lebih tinggi pada beban serpihan yang sama dan memberikan kemasan yang lebih halus pada bahan yang lebih keras. Karbida beroperasi lebih laju dan lebih kaku daripada HSS tetapi lebih mudah sumbing apabila terkena hentakan.

**Kelegaan pemegang alat.** Pemegang alat lebih lebar daripada mata alat. Apabila menjangkau ke bawah di sepanjang dinding atau ke dalam poket, pemegang alat atau batang boleh terkena bahagian atau pengapit sebelum hujung mata alat sampai.

## Apa yang dilakukan oleh CamCraft

Data mata alat menyimpan diameter, panjang bahagian pemotong, diameter dan panjang batang, diameter dan panjang pemegang alat, bilangan seruling, bahan mata pemotong dan sama ada ia boleh membuat pemotongan di bahagian tengah. Pemegang alat juga boleh berupa jasad yang dimodelkan, jejaring atau profil yang dilukis, dan pemeriksaan kemudiannya membaca jasad itu dan bukannya silinder biasa.

- **Jangkauan diperiksa semasa penjanaan untuk operasi menggerudi.** Gerudi tidak boleh masuk ke dalam bahan lebih dalam daripada panjang serulingnya yang boleh digunakan, dan pemegang alatnya mesti kekal tidak menyentuh bahan kerja sepanjang setiap pergerakan. Kedua-dua pemeriksaan menolak dengan menyebut nama item yang berkenaan, sebelum laluan alat dapat sampai ke pascapemproses.
- **Nota jangkauan pengisaran** mengenal pasti poket, Adaptive, Offset atau kontur 2D yang membuat pemotongan lebih dalam daripada panjang bahagian pemotong pada mata alat. Nota itu dengan sendirinya tidak menahan pascapemprosesan; pemeriksaan perlanggaran batang dan pemegang alat yang menentukannya.
- **Perlanggaran diperiksa pada atur cara yang disimulasikan.** Simulasi menandakan pergerakan apabila batang atau pemegang alat merempuh bahan, apabila sesuatu pergerakan membawa mata alat menembusi lekapan, dan apabila pergerakan pantas melalui bahan kerja. Pergerakan yang ditandakan itu ditunjukkan dalam port pandangan, dan atur cara yang ditandakan tidak akan dipascaproses. Sesuatu pergerakan dibaca pada ketinggian setiap titiknya, termasuk arka dan heliks: tarik balik secara heliks atau pemotong kisar benang yang naik dari dasar lubang akan dinamakan di tempat batang atau pemegangnya melintasi dinding di bawah bahagian atas dinding itu, dan arka yang turun melepasi dinding hanya selepas ia sudah melintasi dinding tersebut tidak dinamakan.
- **Had mata alat mesin** (panjang dan diameter mata alat yang diterima oleh magazin) diperiksa berbanding mesin yang dipasang apabila mesin itu menyatakannya.

Perkara yang tiada pada CamCraft ialah laporan berasingan tentang "jejari dalam terkecil pada bahagian ini berbanding mata alat anda." Mata alat yang terlalu besar untuk sesuatu selekoh hanya akan meninggalkan bahan di situ; **Deviate** menunjukkan bahan yang tertinggal, dan pemesinan baki dengan mata alat yang lebih kecil boleh membuangnya.

Lihat [Operasi](@/guide/operations/_index.md) dan [glosari](@/guide/reference/glossary.md) untuk istilah pemegang alat dan juntaian.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
