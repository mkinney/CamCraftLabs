+++
title = "Strategi lintasan pahat"
description = "Roughing adaptif dan konvensional, frais turun (climb) dan frais konvensional, strategi finishing, serta pemesinan sisa material."
weight = 3
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Prinsip-prinsipnya

**Roughing konvensional** mengosongkan pocket dengan cincin-cincin sejajar (offset) atau lintasan sejajar bolak-balik (raster). Di sudut dan saat sebuah cincin menutup, pahat tiba-tiba bersentuhan dengan lebih banyak bahan, sehingga beban melonjak. Kecepatan pemakanan dan kedalaman harus diatur untuk titik terburuk.

**Roughing adaptif (bidang kontak konstan)** membentuk lintasan sehingga besar bidang kontak pahat tetap mendekati batas yang ditetapkan di semua tempat, dengan busur sebagai pengganti belokan tajam. Karena bebannya stabil, cara ini memungkinkan pemotongan aksial yang lebih dalam dan kecepatan pemakanan yang lebih tinggi, serta menyebarkan keausan di sepanjang seluruh galur.

**Frais turun (climb) dibandingkan frais konvensional.** Pada climb milling, pahat berputar searah dengan asutan di titik kontak: geram mulai tebal dan berakhir tipis. Cara ini biasanya memberikan hasil permukaan yang lebih baik dan gesekan yang lebih sedikit, serta menarik pahat ke dalam potongan, sehingga memerlukan mesin tanpa backlash. Frais konvensional mulai tipis dan berakhir tebal, serta mendorong pahat menjauh. Roughing pada kerak permukaan yang keras kadang lebih cocok dengan cara ini. Climb adalah pilihan bawaan yang lazim.

**Memilih strategi finishing menurut permukaan.** Dinding curam cocok dengan lintasan yang mengikuti level Z konstan (waterline). Area landai dan datar cocok dengan lintasan yang mengikuti permukaan secara raster, karena pada lintasan waterline jarak antarlintasan membesar saat permukaan semakin datar. Permukaan dasar cocok dengan satu lintasan datar. Sebagian besar komponen 3D memerlukan keduanya: bagi menurut kemiringan, sehingga setiap strategi memotong permukaan yang paling sesuai dengannya.

**Pemesinan sisa material.** Setelah pahat besar, bahan tertinggal di sudut dan area sempit. Operasi berikutnya dengan pahat yang lebih kecil dapat dibatasi hanya pada area tersebut, alih-alih memotong ulang semuanya.

## Yang dilakukan CamCraft

- **Adaptive** adalah sebuah jenis operasi (2D). **Method** miliknya memilih **Spiral** atau **Trochoidal**, dengan **Optimal load** dan **Stock to leave** pada tab Passes. Metode Trochoidal juga menyediakan **Max engagement**, **Loop width** dan **Return** (**Auto**, **Microlift** atau **Retract**). **Forward step** termasuk dalam operasi Trochoidal Slot yang terpisah. Pocket 3D juga memiliki strategi adaptif per level.
- **Climb milling** adalah sebuah kotak centang pada tab Feeds pada jenis-jenis operasi frais.
- **3D Finish** menyediakan Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph dan Flow. **Steep and shallow** membagi permukaan menurut kemiringan, dengan satu pengaturan untuk tiap sisi.
- **Rest roughing** adalah sebuah kotak centang pada pocket 3D: serangkaian level penutup bertingkat memotong apa yang masih disisakan berdiri oleh level-level. Antar-setting benda kerja, benda kerja dapat diteruskan dari setting benda kerja sebelumnya sehingga pemeriksaan berikutnya melihat apa yang disisakan oleh setting sebelumnya.
- Finishing Pencil menyusuri sudut-sudut cekung yang masih disisakan oleh pahat ujung bola referensi yang lebih besar.

Daftar lengkap jenis operasi beserta pengaturannya ada di halaman [Operasi](@/guide/operations/_index.md); cara mengurutkannya dibahas dalam [Urutan operasi](@/guide/check-and-post/order-of-operations.md).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
