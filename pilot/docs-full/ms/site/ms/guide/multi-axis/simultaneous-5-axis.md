+++
title = "5 paksi serentak"
description = "Swarf, aliran, kontur dan larikan kasar dengan paksi mata alat bergerak: majuan, condong sisi dan had condong."
weight = 4
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Dalam kerja 5 paksi serentak, **paksi mata alat bergerak secara relatif terhadap bahagian** manakala paksi linear mengikutinya. Mesin boleh memusingkan kepala, benda kerja, atau kedua-duanya. CamCraft mempunyai lapan operasi untuknya: Kontur 5 Paksi, Selari 5 Paksi, Aliran 5 Paksi, Swarf, Swarf Lanjutan, Larikan Kasar Berbilang Paksi, Kontur Berbilang Paksi dan Nyahgerigis Berbilang Paksi, semuanya dalam kumpulan **Multi-axis**. Tetapan, nilai lalai, majuan, condong sisi, condong maksimum, pengelakan batang dan penolakan bagi setiap operasi terdapat dalam rujukan [Operasi berbilang paksi](@/guide/multi-axis/operations-multiaxis.md). Halaman ini merangkumi perkara yang tidak dibincangkan dalam rujukan itu: apa yang mesti disediakan oleh mesin dan pascapemproses, pemeriksaan, dan satu resipi.

## Apa yang diperlukan

- Mesin yang boleh condong dalam dua arah: `tilthead.mch` ialah satu-satunya fail yang disertakan dengan dua paksi putar pencondong. Trunnion contoh `ac-trunnion-mach4.mch` condong dengan A dan memusingkan bahagian dengan C, tetapi pascapemprosesnya `mach4.cps` menolak gerakan serentak. Fail Doosan dan microARC 4 mempunyai satu meja A sahaja, yang hanya boleh mencapai orientasi dalam satah yang merentang serenjang dengan A; pemeriksaan mesin menolak orientasi yang tidak boleh dicapainya.
- Pascapemproses yang menulis TCP: `fanuc.cps` atau `doosan-dnm.cps`. Semua pascapemproses lain yang disertakan tidak mempunyai mod 5 paksi serentak ini. Pascapemproses Tormach dan Haas menyokong kerja A mengelilingi X secara berterusan, iaitu mod yang berbeza. Pascapemproses Mach4 hanya menyokong kerja AC berindeks. Pascapemproses Haas juga menulis segmen serentak pada trunnion A B tanpa TCP: ia menyelesaikan sendiri kedudukan sendi dan menulisnya dalam masa songsang G93 (lihat [Pascapemprosesan](@/guide/check-and-post/posting.md)).

## Checks

Lihat [Pemeriksaan](@/guide/multi-axis/checks.md). Secara ringkas: pemeriksaan mesin menilai gerakan berorientasi terhadap jarak gerakan paksi putar, peraturan jangkauan mata alat condong menilai batang dan pemegang alat terhadap bahagian dan lekapan, dan simulasi bahan kerja tidak menilai atur cara berorientasi.

## Resipi: kemasan akhir dinding bergaris dengan Swarf

1. Pasang `tilthead.mch` bersama `fanuc.cps` atau `doosan-dnm.cps`.
2. Import bahagian yang mempunyai dinding bergaris (dinding sisi berbilah atau tirus).
3. Tambahkan **Swarf** dengan mata alat ball-nose. Biarkan majuan dan condong sisi pada sifar, tetapkan Max tilt kepada 90, dan biarkan **Stepover** kosong supaya Cusp height menetapkannya.
4. Jalankannya. Jika model melengkung dalam dua arah, mesej penolakan akan menyatakannya; gunakan **5-Axis Parallel** sebagai ganti.
5. Jalankan pascapemproses, kemudian baca pemeriksaan mesin dan sebarang amaran sebelum memotong.

## Tidak dilaksanakan

- Pengelakan singulariti umum untuk sebarang konfigurasi mesin. Penyelesai sendi A/B yang disokong mengekalkan keadaan sebelumnya dan menolak pertukaran cabang semasa memotong, tetapi tidak memodelkan dinamik paksi putar bagi setiap pengawal.
- Simulasi perlanggaran badan mesin yang lengkap. Jasad pengumpar yang dinyatakan turut serta dalam pemeriksaan lekapan; itu tidak membuktikan kelegaan bagi setiap kepala mesin, meja, kabel atau komponen lain.
- Penilaian atur cara berorientasi dalam simulasi bahan kerja.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
