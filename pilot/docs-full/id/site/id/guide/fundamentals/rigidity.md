+++
title = "Kekakuan, chatter, dan defleksi"
description = "Mengapa pahat panjang, dinding tipis, dan setting benda kerja yang longgar menghasilkan potongan yang buruk, dan apa yang perlu diubah."
weight = 4
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Prinsip-prinsipnya

**Panjang pahat terhadap diameter.** Pahat melentur seperti kantilever: defleksi bertambah sebanding dengan pangkat tiga panjang tonjolannya dan berkurang sebanding dengan pangkat empat diameternya. Jika tonjolannya melebihi kira-kira empat kali diameternya, pahat memerlukan potongan yang lebih ringan, dan di atas sekitar enam kali diperlukan potongan yang jauh lebih ringan. Pahat yang terdefleksi memotong dinding menjadi tirus, sehingga komponen lebih lebar di bagian bawah daripada di bagian atas.

**Dinding dan dasar tipis.** Dinding tipis melentur menjauhi pahat, membal kembali, lalu terpotong lagi, sehingga menimbulkan chatter, ukuran yang tidak akurat, dan permukaan yang kasar. Dasar yang tipis mengalami hal yang sama di bawah beban aksial.

**Sisakan benda kerja demi kekakuan, dan lakukan finishing paling akhir.** Lakukan pengkasaran selagi komponen masih berupa blok yang tebal dan kaku. Tinggalkan sisa bahan untuk finishing, dan potong fitur-fitur tipis hingga ukurannya dalam lintasan akhir yang ringan, idealnya dalam beberapa lintasan dangkal agar dinding ditopang oleh bahan yang belum terpotong di bawah pahat.

**Pergerakan komponen.** Pemotongan melepaskan tegangan dalam bahan, dan penjepitan dapat mendistorsi komponen tipis. Melakukan roughing pada kedua sisi sebelum finishing pada salah satunya, serta mengendurkan lalu menjepit kembali dengan ringan sebelum lintasan finishing, adalah cara umum untuk membiarkan komponen menyesuaikan diri.

**Saat terjadi chatter.** Chatter adalah getaran yang membangkitkan dirinya sendiri: pitch yang teratur dan permukaan yang bergelombang. Ubah satu hal pada satu waktu: kurangi besar bidang kontak pahat dalam arah radial, perpendek panjang pahat yang menonjol dari pemegang, periksa pencekaman benda kerja, lalu naikkan atau turunkan sedikit putaran spindel (kecepatan yang menghindari resonansi dicari dengan mencoba-coba). Menurunkan kecepatan pemakanan dengan putaran yang sama biasanya memperburuk keadaan karena geram menjadi terlalu tipis.

## Yang dilakukan CamCraft

- **Stock to leave** pada tab Passes adalah sisa bahan untuk finishing: roughing berhenti sebelum mencapai model sejauh nilai tersebut, dan operasi berikutnya menyelesaikannya. Urutkan finishing paling akhir; lihat [Urutan operasi](@/guide/check-and-post/order-of-operations.md).
- **Jembatan penahan kontur** (jumlah, lebar, dan tinggi jembatan) menjaga komponen berprofil tetap menempel pada benda kerja saat garis konturnya dipotong.
- **Step over, kedalaman potong, dan besar bidang kontak** diatur per operasi, sehingga lintasan finishing ringan pada dinding tipis merupakan operasi terpisah dengan pengaturannya sendiri.
- **Pemegang pahat dan panjang tonjolan pahat** disimpan pada data pahat, dan tabrakan dengannya diperiksa ([Pemilihan pahat](@/guide/fundamentals/tool-selection.md)).
- **Workholding** dan fixture merupakan bagian dari setting benda kerja, dan tabrakan dengan fixture diperiksa; lihat [Pencekaman benda kerja](@/guide/set-up/workholding.md).

CamCraft tidak memodelkan defleksi pahat, lenturan komponen, atau chatter. CamCraft tidak dapat memperingatkan Anda bahwa dinding terlalu tipis atau pahat terlalu panjang untuk suatu pemotongan. Penilaian itu, serta pemeriksaan pada pemotongan pertama, adalah tanggung jawab Anda.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
