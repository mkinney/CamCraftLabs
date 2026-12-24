+++
title = "Kehalusan permukaan dan toleransi"
description = "Step over dan tinggi scallop, sisa bahan untuk finishing, pengaturan toleransi, dan menjaga ukuran antar-setting benda kerja."
weight = 6
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Prinsip-prinsipnya

**Tinggi scallop.** Pahat ujung bola atau berujung bulat yang bergeser menyamping pada permukaan lengkung meninggalkan punggungan di antara lintasan. Untuk pahat bola dengan radius `R` dan step over `s`, tinggi punggungan adalah `h = R - sqrt(R^2 - (s/2)^2)`, kira-kira `s^2 / (8R)`. Untuk mencapai tinggi sasaran, step over-nya kira-kira `sqrt(8 R h)`. Mengurangi step over menjadi setengahnya memangkas tinggi punggungan menjadi seperempat, dengan waktu pemotongan dua kali lipat. Pada permukaan dasar yang datar dengan end mill rata, step over tidak meninggalkan punggungan, tetapi lintasan tetap harus saling tumpang tindih.

**Sisa bahan untuk finishing.** Sisakan lapisan yang tipis dan merata untuk lintasan finishing, lalu potong dengan beban yang ringan dan konstan. Jika terlalu sedikit, pahat finishing akan menggesek pada hasil roughing yang tidak rata; jika terlalu banyak, pahat akan melentur.

**Toleransi pada model dibandingkan pada lintasan pahat.** Model memiliki toleransi dimensi (yang diizinkan oleh gambar kerja). Lintasan pahat memiliki toleransinya sendiri: galat terbesar akibat pendekatan kurva dengan gerakan-gerakan pendek. Jaga toleransi lintasan pahat jauh di dalam toleransi komponen, misalnya sebagian kecil darinya. Nilai yang lebih ketat menghasilkan program yang lebih besar dan gerakan yang lebih lambat pada mesin.

**Menjaga toleransi antar-setting benda kerja.** Setiap pencekaman ulang menambah kesalahan posisi. Fitur yang harus menjaga hubungan yang ketat sebaiknya dipotong dalam setting benda kerja yang sama, atau diposisikan dari acuan pengukuran bersama seperti lubang hasil boring atau muka yang sudah dimesin.

## Yang dilakukan CamCraft

- **Cusp height** adalah pengaturan pada operasi frais. Pada jenis-jenis finishing 3D, nilai ini adalah batas yang harus dipenuhi finishing: jarak garis dan level ditentukan berdasarkan nilai ini, sehingga tinggi sisa bahan di antara lintasan pahat kira-kira sebesar cusp height (sedikit lebih besar pada cusp height yang kasar). Jika step over diatur **Auto**, CamCraft menghitungnya dari cusp height dan pahat menurut hukum scallop; step over yang Anda tentukan akan menggantikannya.
- **Chord tolerance** tersedia pada pola finishing 3D yang menawarkan garis dan busur hasil pencocokan (fitting). Pengaturan ini membatasi galat tali busur ketika gerakan tersebut mengikuti model. **Auto** menggunakan seperempat dari cusp height. Pengaturan ini mengendalikan pendekatan kurva, terpisah dari tinggi punggungan di antara lintasan.
- **Pemeriksaan scallop** pada finishing 3D melaporkan punggungan yang menonjol di luar toleransi. Punggungan itu ditampilkan dan disebutkan pada operasi, tetapi hanya berupa catatan mutu dan tidak pernah memblokir proses post (ini bukan pemotongan berlebih ke dalam komponen dan bukan pula tabrakan).
- **Stock to leave** adalah sisa bahan untuk finishing.
- **Setups** meneruskan benda kerja dan titik nol kerja antar-setting (**Carry stock and WCS over**), dan setting benda kerja berikutnya dapat melihat bahan yang ditinggalkan oleh setting sebelumnya. Lihat [Setting benda kerja](@/guide/set-up/setups.md).

CamCraft tidak membaca toleransi dari model, dan tidak memeriksa ukuran yang diprogram terhadap gambar kerja. Program adalah lintasan menuju geometri model; apakah komponen memenuhi gambar kerja ditentukan dengan mengukurnya. Ketelitian setting benda kerja pada pencekaman ulang bergantung pada pencekaman benda kerja dan touch-off Anda, bukan sesuatu yang dapat diverifikasi oleh CamCraft.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
