+++
title = "Pemilihan pahat dan jangkauan"
description = "Memilih pahat terpendek yang dapat menjangkau, dan cara CamCraft memeriksa jangkauan dan pemegang pahat."
weight = 2
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Prinsip-prinsipnya

**Pahat terpendek yang dapat menjangkau.** Kekakuan pahat menurun sebanding dengan pangkat tiga panjangnya yang tidak tertumpu. Gunakan pahat terpendek dan tonjolan pahat terkecil (panjang dari muka pemegang pahat sampai ujung pahat) yang dapat menjangkau fitur terdalam dengan jarak bebas untuk pemegang pahat. Lihat [Kekakuan](@/guide/fundamentals/rigidity.md).

**Diameter terhadap komponen.** Pahat tidak dapat memotong sudut dalam yang lebih tajam daripada radiusnya sendiri, sehingga radius sudut dalam terkecil membatasi ukuran pahat terbesar untuk finishing sudut tersebut. Roughing dapat menggunakan pahat yang lebih besar; pahat yang lebih kecil kemudian membersihkan yang tersisa (pemesinan sisa material, lihat [Strategi lintasan pahat](@/guide/fundamentals/toolpath-strategy.md)). Pada pocket yang sempit, pahat juga harus muat di lebar tersempit dengan ruang untuk bergerak.

**Mata potong dan bahan.** Mata potong yang lebih sedikit menyisakan lebih banyak ruang untuk geram, sehingga cocok untuk bahan yang lunak dan lengket serta alur yang dalam. Mata potong yang lebih banyak memungkinkan kecepatan pemakanan lebih tinggi pada pemakanan tiap mata potong yang sama dan memberikan hasil permukaan yang lebih halus pada bahan yang lebih keras. Karbida dapat berjalan lebih cepat dan lebih kaku daripada HSS, tetapi lebih mudah gompal akibat beban kejut.

**Jarak bebas pemegang pahat.** Pemegang pahat lebih lebar daripada alat potongnya. Saat menjangkau ke bawah di sepanjang dinding atau ke dalam pocket, pemegang pahat atau shank dapat menabrak komponen atau klem sebelum ujung pahat sampai.

## Yang dilakukan CamCraft

Data pahat menyimpan diameter, panjang bagian pemotong, diameter dan panjang shank, diameter dan panjang pemegang pahat, jumlah mata potong, bahan mata potong, serta apakah pahat dapat memotong sampai ke pusat. Pemegang pahat juga dapat berupa bodi yang dimodelkan, mesh, atau profil yang digambar, dan pemeriksaan kemudian membaca bodi tersebut, bukan silinder polos.

- **Jangkauan diperiksa saat pembuatan lintasan untuk pengeboran.** Mata bor tidak boleh masuk ke dalam bahan lebih dalam daripada panjang galurnya yang dapat dipakai, dan pemegang pahatnya harus tetap bebas dari benda kerja di sepanjang setiap gerakan. Kedua pemeriksaan itu menolak dengan pesan yang menyebut nama penyebabnya, sebelum lintasan dapat mencapai post-processor.
- **Catatan jangkauan frais** menunjukkan pocket, Adaptive, Offset, atau kontur 2D yang memotong lebih dalam daripada panjang bagian pemotong pahat. Catatan itu sendiri tidak menahan post; pemeriksaan tabrakan shank dan pemegang pahat yang menentukannya.
- **Tabrakan diperiksa pada program yang disimulasikan.** Simulasi menandai gerakan ketika shank atau pemegang pahat menerobos bahan, ketika suatu gerakan membawa pahat menembus fixture, dan ketika gerakan cepat menembus benda kerja. Gerakan yang ditandai diberi tanda di viewport, dan program yang bertanda tidak dapat di-post. Suatu gerakan dibaca pada ketinggian setiap titiknya, termasuk busur dan heliks: penarikan heliks atau pisau frais ulir yang naik dari dasar lubang akan disebutkan di tempat shank atau pemegang pahatnya melewati dinding di bawah bagian atas dinding tersebut, sedangkan busur yang turun melewati dinding hanya setelah bebas darinya tidak disebutkan.
- **Limit pahat pada mesin** (panjang dan diameter pahat yang diterima magasin) diperiksa terhadap mesin yang dipasang jika mesin tersebut menyatakannya.

Yang tidak dimiliki CamCraft adalah laporan terpisah tentang "the smallest inside radius in this part against your tool" (radius dalam terkecil pada komponen ini dibandingkan dengan pahat Anda). Pahat yang terlalu besar untuk suatu sudut hanya akan meninggalkan bahan di sana; **Deviate** menampilkan bahan yang tersisa, dan pemesinan sisa material dengan pahat yang lebih kecil dapat mengambilnya.

Lihat [Operasi](@/guide/operations/_index.md) dan [glosarium](@/guide/reference/glossary.md) untuk istilah tentang pemegang pahat dan panjang tonjolan pahat.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
