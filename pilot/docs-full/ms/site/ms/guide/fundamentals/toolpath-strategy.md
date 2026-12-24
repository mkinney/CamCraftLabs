+++
title = "Strategi laluan mata alat"
description = "Larikan kasar suai dan konvensional, pengisaran potong bawah dan mengisar ke atas, strategi kemasan akhir dan pemesinan baki."
weight = 3
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Prinsip

**Larikan kasar konvensional** mengosongkan poket dalam gelang ofset atau raster. Di selekoh dan apabila sesuatu gelang tertutup, mata alat tiba-tiba bersentuhan dengan lebih banyak bahan, lalu beban melonjak. Kadar suapan dan kedalaman mesti ditetapkan mengikut titik yang paling teruk.

**Larikan kasar suai (sentuhan malar)** membentuk laluan alat supaya sentuhan mata alat kekal hampir dengan had yang ditetapkan di semua tempat, menggunakan arka dan bukannya belokan tajam. Oleh sebab bebannya stabil, ia membolehkan pemotongan paksi yang lebih dalam dan kadar suapan yang lebih tinggi, serta menyebarkan haus di sepanjang keseluruhan panjang bahagian pemotong pada mata alat.

**Pengisaran potong bawah berbanding mengisar ke atas.** Dalam pengisaran potong bawah, mata alat berputar searah dengan hantaran pada titik sentuhan: serpihan bermula tebal dan berakhir nipis. Ia biasanya memberikan kemasan yang lebih baik dan kurang geseran, serta menarik mata alat ke dalam potongan, jadi ia memerlukan mesin tanpa tindak balas (backlash). Pengisaran secara mengisar ke atas bermula nipis dan berakhir tebal, dan menolak mata alat menjauh. Larikan kasar pada kerak permukaan yang keras kadangkala lebih sesuai dengan cara ini. Mengisar bawah ialah pilihan lalai yang biasa.

**Memilih strategi kemasan akhir mengikut permukaan.** Dinding curam sesuai dengan laluan yang mengikut aras Z tetap (waterline). Kawasan landai dan rata sesuai dengan laluan yang mengikut permukaan secara raster, kerana pada laluan waterline jarak antara laluan bertambah apabila permukaan menjadi lebih rata. Permukaan dasar sesuai dengan satu larikan rata. Kebanyakan bahagian 3D memerlukan kedua-duanya: belah mengikut kecerunan, supaya setiap strategi membuat pemotongan pada permukaan yang sesuai dengannya.

**Pemesinan baki.** Selepas mata alat yang besar, bahan tertinggal di selekoh dan kawasan sempit. Operasi kemudian dengan mata alat yang lebih kecil boleh dihadkan kepada kawasan tersebut sahaja dan bukannya memotong semula semuanya.

## Apa yang dilakukan oleh CamCraft

- **Adaptive** ialah satu jenis operasi (2D). **Method** miliknya memilih **Spiral** atau **Trochoidal**, dengan **Optimal load** dan **Stock to leave** pada tab Passes. Kaedah Trochoidal juga menawarkan **Max engagement**, **Loop width** dan **Return** (**Auto**, **Microlift** atau **Retract**). **Forward step** tergolong dalam operasi Trochoidal Slot yang berasingan. Poket 3D juga mempunyai strategi suai pada setiap aras.
- **Climb milling** ialah kotak semak pada tab Feeds (kadar suapan) bagi jenis-jenis pengisaran.
- **3D Finish** menawarkan Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph dan Flow. **Steep and shallow** membelah permukaan mengikut kecerunan, dengan satu tetapan bagi setiap bahagian belahan.
- **Rest roughing** ialah kotak semak pada poket 3D: pemotongan tangga penutup membuang bahan yang ditinggalkan oleh aras-aras. Merentas persediaan, bahan kerja boleh dibawa daripada persediaan sebelumnya supaya semakan kemudian melihat apa yang ditinggalkan oleh persediaan terdahulu.
- Kemasan Pencil menyusuri bucu cekung yang ditinggalkan tidak terpotong oleh bebola rujukan yang lebih besar.

Senarai penuh jenis dan tetapannya terdapat pada halaman [Operasi](@/guide/operations/_index.md); cara menyusun urutannya diterangkan dalam [Urutan operasi](@/guide/check-and-post/order-of-operations.md).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
