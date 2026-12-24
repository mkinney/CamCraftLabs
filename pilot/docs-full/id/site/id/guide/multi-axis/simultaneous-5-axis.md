+++
title = "5 sumbu simultan"
description = "Swarf, flow, kontur, dan roughing dengan sumbu pahat yang bergerak: lead, kemiringan samping, dan batas kemiringan."
weight = 4
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Pada pengerjaan 5 sumbu simultan, **sumbu pahat bergerak relatif terhadap komponen** sementara sumbu linear mengikuti. Mesin dapat memutar kepala, benda kerja, atau keduanya. CamCraft memiliki delapan operasi untuk itu: 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf, Advanced Swarf, Multi-Axis Rough, Multi-Axis Contour, dan Multi-Axis Deburr, semuanya di grup **Multi-axis**. Pengaturan, nilai bawaan, lead, kemiringan samping, kemiringan maks., penghindaran tangkai pahat, dan penolakan tiap operasi terdapat di referensi [Operasi multi-sumbu](@/guide/multi-axis/operations-multiaxis.md). Halaman ini membahas hal yang tidak dicakup referensi tersebut: apa yang harus disediakan mesin dan post, pemeriksaannya, dan sebuah resep.

## Yang dibutuhkan

- Mesin yang dapat miring ke dua arah: `tilthead.mch` adalah satu-satunya file bawaan dengan dua sumbu putar yang dapat miring. Contoh trunnion `ac-trunnion-mach4.mch` miring dengan A dan memutar komponen dengan C, tetapi post-nya, `mach4.cps`, menolak gerakan simultan. File Doosan dan microARC 4 memiliki satu meja A saja, yang hanya dapat mencapai suatu posisi pada bidang yang melintang terhadap A; pemeriksaan mesin menolak posisi yang tidak dapat dicapainya.
- Post yang menulis TCP: `fanuc.cps` atau `doosan-dnm.cps`. Semua post bawaan lainnya tidak memiliki mode 5 sumbu simultan ini. Post Tormach dan Haas mendukung pengerjaan A-mengelilingi-X kontinu, yang merupakan mode berbeda. Post Mach4 hanya mendukung pengerjaan AC terindeks. Post Haas juga menulis bagian simultan pada trunnion A B tanpa TCP: post ini menghitung sendiri posisi sendi (sumbu mesin) dan menuliskannya dalam G93 inverse time (lihat [Posting](@/guide/check-and-post/posting.md)).

## Checks

Lihat [Pemeriksaan](@/guide/multi-axis/checks.md). Singkatnya: pemeriksaan mesin menilai gerakan berorientasi terhadap jarak gerak sumbu putar, aturan jangkauan pahat miring menilai tangkai pahat dan pemegang pahat terhadap komponen dan fixture, dan simulasi benda kerja tidak menilai program berorientasi.

## Resep: finishing dinding ruled dengan Swarf

1. Pasang `tilthead.mch` dengan `fanuc.cps` atau `doosan-dnm.cps`.
2. Impor komponen yang memiliki dinding ruled (dinding samping berbentuk bilah atau tirus).
3. Tambahkan **Swarf** dengan pahat ball nose. Biarkan lead dan kemiringan samping bernilai nol, atur Max tilt ke 90, dan biarkan **Stepover** kosong agar Cusp height yang menentukannya.
4. Jalankan. Jika model melengkung ganda, pesan penolakan menyebutkannya; gunakan **5-Axis Parallel** sebagai gantinya.
5. Jalankan post, lalu baca pemeriksaan mesin dan semua peringatan sebelum memotong.

## Belum diimplementasikan

- Penghindaran singularitas umum untuk konfigurasi mesin sembarang. Solver sendi (sumbu mesin) A/B yang didukung mempertahankan keadaan sebelumnya dan menolak pembalikan cabang saat pemotongan, tetapi tidak memodelkan dinamika sumbu putar setiap kontrol.
- Simulasi tabrakan bodi mesin yang lengkap. Bodi spindel yang dinyatakan ikut dalam pemeriksaan fixture; hal itu tidak membuktikan adanya jarak aman untuk setiap kepala mesin, meja, kabel, atau komponen lainnya.
- Penilaian program berorientasi dalam simulasi benda kerja.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
