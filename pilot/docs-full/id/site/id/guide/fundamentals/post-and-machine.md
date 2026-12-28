+++
title = "Kekhasan post dan mesin"
description = "Blok awal, satuan, output titik pusat pahat, dan pemeriksaan program pertama pada mesin baru."
weight = 8
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Prinsip-prinsipnya

**Post adalah sebuah dialek.** Lintasan pahat yang sama ditulis secara berbeda untuk kontrol yang berbeda: cara pergantian pahat dipanggil, cara canned cycle (siklus tetap) ditulis, dan kata-kata mana yang diterima suatu kontrol dalam satu baris.

**Blok awal yang aman.** Program seharusnya tidak bergantung pada apa yang ditinggalkan oleh program sebelumnya. Blok pertama menyatakan mode secara eksplisit: pemosisian absolut (G90), kompensasi radius pahat nonaktif (G40), kompensasi panjang pahat dibatalkan (G49), canned cycle (siklus tetap) dibatalkan (G80), titik nol benda kerja (G54 dan kode sejenisnya), dan bidang. Setelah itu, pergantian pahat dan kompensasi panjang.

**Inci atau milimeter.** Kontrol yang ditinggalkan dalam mode inci oleh program terakhir akan membaca angka milimeter sebagai inci, kesalahan sebesar 25 kali. Satuan dinyatakan dengan G20 (inci) atau G21 (milimeter), dalam blok tersendiri sebelum gerakan apa pun, sesuai RS-274.

**Titik pusat pahat (TCP) atau tidak.** Pada mesin dengan sumbu yang dapat dimiringkan, kontrol dapat menahan ujung pahat di titik yang diprogram selagi sumbu-sumbu miring (TCP, juga disebut RTCP atau TCPM, dengan kata seperti G43.4), atau program dapat ditulis berdasarkan posisi sumbu. Mesin tiga sumbu tidak memiliki keduanya.

**Program pertama pada mesin baru.** Pertama-tama, jalankan program di udara tanpa memotong bahan. Periksa satuan, nilai titik nol benda kerja dan nilai panjang pahat terhadap nilai yang tersimpan di mesin, arah putaran spindel, dan cara mesin menangani pergantian pahat. Setelah itu, lanjutkan ke [pembuktian program](@/guide/fundamentals/proving-out.md).

## Yang dilakukan CamCraft

- **Post bawaan** berupa skrip. Contohnya Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera, dan Fanuc Lathe. Anda juga dapat memuat post buatan sendiri. Setting benda kerja memilih post dan mesinnya; lihat [Setting benda kerja](@/guide/set-up/setups.md) dan [Jenis mesin](@/guide/check-and-post/machines.md).
- **Blok awal.** Pada setiap operasi, post keluarga Fanuc menulis mode absolut, titik nol benda kerja, kompensasi radius pahat nonaktif, kompensasi panjang dibatalkan, dan siklus tetap dibatalkan, lalu penggantian pahat dan kompensasi panjang. Post Fanuc dan Haas sama-sama menyatakan bidang XY.
- **Satuan.** Pengaturan **Program units** pada dokumen memilih milimeter atau inci untuk tampilan dan program hasil posting. File mesin tidak memilihnya. Post Fanuc dan Haas menulis G21 (milimeter) atau G20 (inci) dalam blok tersendiri sebelum gerakan apa pun. Post Carvera menolak dokumen inci karena firmware-nya hanya menerima milimeter. Periksa blok pertama terhadap satuan yang diharapkan oleh kontrol Anda.
- **Keluaran miring.** Post Fanuc mengaktifkan mode titik pusat pahat (tool-centre-point) miliknya (G43.4) ketika lintasan memiringkan pahat. Aliran data perantara dispesifikasikan sedemikian rupa sehingga post yang mempertahankan mesin tetap prismatik menolak rekaman miring, bukan menafsirkannya ulang ([spesifikasi aliran data](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Lihat [Jenis mesin](@/guide/check-and-post/machines.md) dan [Operasi multi-sumbu](@/guide/multi-axis/operations-multiaxis.md).
- **File mesin** menyatakan fakta (jarak gerak sumbu, rentang spindel, pengganti pahat, rigid tapping, kode cairan pendingin), dan program diperiksa terhadap fakta yang dinyatakan. File mesin bukan jaminan bahwa mesin yang sebenarnya aman: periksa angka-angkanya terhadap manual. Cara mendokumentasikan mesin baru dibahas dalam [panduan memperkenalkan mesin baru](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Keluaran post selalu merupakan draf pertama. Baca program pertama baris demi baris terhadap manual kontrol Anda sebelum menjalankannya. Lihat [Posting](@/guide/check-and-post/posting.md).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
