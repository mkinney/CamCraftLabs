+++
title = "Kerenah pascapemproses dan mesin"
description = "Blok permulaan, unit, output titik tengah mata alat dan penyemakan atur cara pertama pada mesin baharu."
weight = 8
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Prinsip

**Pascapemproses ialah satu dialek.** Laluan alat yang sama ditulis secara berbeza untuk pengawal yang berlainan: cara pertukaran mata alat dipanggil, cara kitaran tetap ditulis, perkataan kod yang diterima oleh pengawal pada satu baris.

**Blok permulaan yang selamat.** Atur cara tidak sepatutnya bergantung pada apa yang ditinggalkan oleh atur cara sebelumnya. Blok pertama menyatakan mod secara jelas: kedudukan mutlak (G90), pampasan pemotong dimatikan (G40), pampasan panjang mata alat dibatalkan (G49), kitaran tetap dibatalkan (G80), ofset titik sifar benda kerja (G54 dan yang berkaitan dengannya) dan satah. Kemudian pertukaran mata alat dan ofset panjang.

**Inci atau milimeter.** Pengawal yang ditinggalkan dalam mod inci oleh atur cara terakhir akan membaca nombor milimeter sebagai inci, iaitu ralat sebanyak 25 kali ganda. Unit dinyatakan oleh G20 (inci) atau G21 (milimeter), dalam bloknya sendiri sebelum sebarang gerakan, mengikut RS-274.

**Titik tengah mata alat (TCP) atau tidak.** Pada mesin dengan paksi condong, pengawal boleh mengekalkan hujung mata alat pada titik yang diprogramkan semasa paksi mencondong (TCP, juga dipanggil RTCP atau TCPM, dengan perkataan kod seperti G43.4), atau atur cara boleh ditulis berdasarkan kedudukan paksi. Mesin tiga paksi tidak mempunyai kedua-duanya.

**Atur cara pertama pada mesin baharu.** Mula-mula jalankan pemotongan di udara, tanpa menyentuh bahan. Semak unit, nilai ofset titik sifar benda kerja dan nilai panjang mata alat berbanding dengan nilai yang disimpan dalam mesin, arah pengumpar, dan cara mesin mengendalikan pertukaran mata alat. Kemudian teruskan ke [pembuktian atur cara](@/guide/fundamentals/proving-out.md).

## Apa yang dilakukan oleh CamCraft

- **Pascapemproses terbina dalam** ialah skrip. Contohnya termasuk Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera dan Fanuc Lathe. Anda juga boleh memuatkan skrip anda sendiri. Persediaan memilih pascapemproses dan mesinnya; lihat [Persediaan](@/guide/set-up/setups.md) dan [Jenis mesin](@/guide/check-and-post/machines.md).
- **Blok permulaan.** Pada setiap operasi, pascapemproses keluarga Fanuc menulis mod mutlak, ofset titik sifar bahan kerja, pampasan pemotong dimatikan, ofset panjang dibatalkan dan kitaran terbina dibatalkan, kemudian pertukaran mata alat dan ofset panjang. Kedua-dua pascapemproses Fanuc dan Haas menyatakan satah XY.
- **Unit.** Tetapan **Program units** pada dokumen memilih milimeter atau inci untuk paparan dan atur cara yang dipascaproses. Fail mesin tidak memilihnya. Pascapemproses Fanuc dan Haas menulis G21 (milimeter) atau G20 (inci) dalam bloknya sendiri sebelum sebarang pergerakan. Pascapemproses Carvera menolak dokumen inci kerana perisian tegarnya hanya menerima milimeter. Semak blok pertama berbanding unit yang dijangka oleh pengawal anda.
- **Output condong.** Pascapemproses Fanuc mengaktifkan mod titik pusat mata alat (G43.4) apabila laluan alat mencondongkan mata alat. Aliran perantaraan ditetapkan supaya pascapemproses yang mengekalkan mesin secara prismatik menolak rekod condong dan tidak mentafsirkannya semula ([spesifikasi aliran](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Lihat [Jenis mesin](@/guide/check-and-post/machines.md) dan [Operasi berbilang paksi](@/guide/multi-axis/operations-multiaxis.md).
- **Fail mesin** menyatakan fakta (jarak gerakan paksi, julat pengumpar, penukar mata alat, penguliran tegar, kod bahan pendingin), dan atur cara disemak berdasarkan fakta yang dinyatakan. Fail mesin bukan jaminan bahawa mesin sebenar selamat: semak nombornya berbanding manual. Cara mendokumentasikan mesin baharu diterangkan dalam [panduan penerimaan mesin baharu](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Output pascapemproses sentiasa merupakan draf pertama. Baca atur cara pertama baris demi baris berbanding manual pengawal anda sebelum menjalankannya. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
