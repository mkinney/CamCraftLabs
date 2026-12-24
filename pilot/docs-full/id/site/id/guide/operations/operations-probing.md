+++
title = "Probing"
description = "Operasi Probe: apa yang ditemukannya, pengaturan dan nilai bawaannya, apa yang ditulisnya ke dalam program, dan pengaman di sekitar stylus."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini adalah referensi untuk **Probe**, dalam grup **Drilling** pada ribbon [operasi](@/guide/operations/_index.md). Untuk tab-tabnya sendiri dan apa yang dipilih oleh sebuah klik, lihat halaman tersebut; untuk arti penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dinyatakan dalam mm (inci pada dokumen inci), kecepatan pemakanan dalam mm/min (in/min).

Biru menunjukkan gerakan operasi; garis putus-putus jingga menunjukkan pendekatan dan penarikan; abu-abu menunjukkan benda kerja. Skema ini bukan jalur NC hasil pembuatan dan tidak memiliki skala.

## Probe

<!-- catalog:examples:start -->
**Contoh kasus**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Tampak probe yang mendekati permukaan, mengukur, lalu mundur.](../../../operation-paths.svg#Probe)

**Untuk:** mengukur komponen di mesin dengan touch probe pada spindel, lalu menetapkan titik nol kerja dari hasil temuannya atau memeriksa komponen terhadap model. Operasi ini tidak melakukan pemotongan apa pun dan tidak membuang material benda kerja.

**Alatnya.** Sebuah touch probe; selain itu ditolak: "a probe operation mounts a touch probe, not a ..." (operasi probe memasang touch probe, bukan ...). Diameter bola stylus adalah diameter alat.

**Pemilihan.** Satu fitur pada tab Geometry menjadi dasar awal operasi; pemilihan itu menuliskan mode, arah, dan kontak yang diharapkan, dan satu kali urungkan (undo) membatalkannya:

- muka rata: sentuhan **Face** berlawanan dengan arah normal keluarnya;
- tepi lurus: sentuhan **Edge** pada muka samping di bawahnya;
- sudut: **Outside corner**, satu sentuhan X dan satu sentuhan Y;
- dinding atau bibir vertikal yang bulat: **Bore centre** atau **Boss centre**.

Apa yang tidak dapat disentuh probe dengan benar akan ditolak: "the picked face is not planar - a face touch needs a flat face" (muka yang dipilih tidak rata - sentuhan muka memerlukan muka rata); "the picked face looks down - the stylus only descends in Z; probe it from a side" (muka yang dipilih menghadap ke bawah - stylus hanya turun pada Z; probe dari samping); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (muka yang dipilih miring terhadap X, Y, dan Z - probe menyentuh searah sumbu); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (dinding yang dipilih tidak vertikal (kerucut, fillet, atau dinding miring) - pusat lubang atau boss dicari pada dinding bulat yang vertikal).

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Yang dicari | Face: muka (Edge: tepi, Outside corner: sudut luar, Bore centre: pusat lubang, Boss centre: pusat boss, Rectangular boss / web: boss persegi panjang / web, Rectangular pocket / slot: pocket persegi panjang / alur) |
| Geometri | Arah sentuhan | -Z (sudut: arah sentuhan X dan Y, +Y untuk Y) |
| Geometri | Radius (lubang / boss) | 10 |
| Geometri | Panjang pada X / Lebar pada Y (persegi panjang) | 0 / 0 (0 melewati sumbu tersebut) |
| Geometri | Kontak yang diharapkan X / Y / Z | 0, 0, 0 (diisi oleh pemilihan) |
| Heights | Ketinggian aman (bidang aman) | 25 di atas permukaan atas benda kerja |
| Lintasan | Jarak aman pendekatan | 5 |
| Lintasan | Jarak probe | 1 |
| Lintasan | Jarak mundur | 1 |
| Lintasan | Kedalaman di bawah tepi / Jarak masuk dari sudut | 3 / 5 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan pencarian / Kecepatan pemakanan pengukuran | 300 / 30 |
| Mesin | Hasil | Set G54 (Report and stop, Set G54 sampai G59) |
| Mesin | Toleransi | 0.5 |

Setiap sentuhan terdiri atas pencarian cepat, gerakan mundur, dan probe ulang yang lambat untuk mengukur; pusat adalah rata-rata dari sentuhan pada dinding yang berseberangan. **Boss persegi panjang** (atau web) disentuh ke arah dalam dari luar, dua sentuhan melintasi X dan dua melintasi Y; **pocket persegi panjang** (atau alur) dimasuki di pusatnya dan disentuh ke arah luar. Ukuran 0 melewati sumbunya, sehingga web atau alur hanya di-probe pada satu sumbu. Persegi panjang juga memberikan kesalahan ukuran pada setiap sumbu yang di-probe: jarak antara kedua titik picu dikurangi jarak nominal (bola stylus saling meniadakan). Nilai positif berarti fitur lebih besar. Kesalahan ukuran hanya dilaporkan; **Tolerance** berlaku untuk pusat. **Probe distance** adalah batas pencarian melewati kontak yang diharapkan, bukan tujuan: probe berhenti di tempat ia menyentuh, dan memunculkan alarm jika sampai batas itu tidak ada yang memicunya.

**Apa yang ditulisnya.** Post menulis setiap sentuhan sebagai gerakan probing (skip), gerakan mundur sebagai gerakan inkremental dari posisi mana pun stylus terpicu, dan gerakan di antara sentuhan sebagai gerakan terlindung yang berhenti jika terjadi kontak tak terduga. Kemudian hasilnya: dengan **Set G54..G59**, posisi yang ditemukan ditulis ke titik nol (work offset) tersebut; dengan **Report and stop** tidak ada yang diatur. Pada kedua cara, posisi yang ditemukan lebih jauh dari **Tolerance** terhadap model akan menghentikan program dengan sebuah pesan, dan sentuhan yang tidak menemukan apa pun memunculkan alarm.

**Nilai yang dilaporkan program Tormach (PathPilot).** Semua nilai dalam satuan program (inci pada program G20, mm pada program G21). Setiap nilai memiliki baris `DEBUG` di tampilan status yang menyebutkan satuannya; program tidak berhenti karenanya.

| Parameter | Yang dicari | Nilai |
|---|---|---|
| `#190`, `#191` | semua mode | penyimpangan setiap sumbu yang ditemukan, dalam urutan X, Y, Z: posisi yang ditemukan dikurangi posisi yang diharapkan. Lubang atau boss memberikan kesalahan pusat pada X (`#190`) dan pada Y (`#191`) |
| `#192` | Bore centre (pusat lubang), Boss centre (pusat boss), persegi panjang yang di-probe pada X dan Y | kesalahan diameter (atau ukuran) X: diameter terukur melintasi sentuhan X dikurangi dua kali **Radius**, atau untuk persegi panjang, panjang terukur dikurangi **Length in X** |
| `#193` | Bore centre (pusat lubang), Boss centre (pusat boss), persegi panjang yang di-probe pada X dan Y | kesalahan diameter (atau ukuran) Y, sama seperti di atas melintasi sentuhan Y |

Kesalahan diameter positif berarti lubang atau boss lebih besar daripada ukuran nominalnya. Diameter adalah jarak antara kedua titik picu yang berseberangan ditambah diameter bola stylus (lubang) atau dikurangi diameter itu (boss). Diameter bola adalah diameter pahat probe. Kesalahan diameter hanya dilaporkan: tidak ada toleransi yang berlaku untuknya, dan ia tidak pernah mengubah titik nol (work offset). Kesalahan ukuran persegi panjang adalah nilai yang sama melintasi dua sentuhannya yang berseberangan, dan baris `DEBUG`-nya juga berbunyi `DIA ERROR`. Persegi panjang yang di-probe hanya pada satu sumbu (web atau alur) memiliki satu sumbu yang ditemukan: penyimpangannya adalah `#190` dan kesalahan ukurannya adalah `#191`.

Post Fanuc, Haas, Sinumerik, Mazak, Doosan DNM, dan Tormach menulis probing. Post Heidenhain dan Carvera menolak probing. Skrip post yang tidak dapat menulis gerakan probing ditolak dengan pesan yang menyebutkan hal yang kurang ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). Post Tormach melaporkan kesalahan ukuran lubang, boss, dan persegi panjang. Post lainnya hanya mengatur atau memeriksa pusat.

**Pengaman.**

- Setiap gerakan stylus diperiksa terhadap model: bola yang mendekati komponen lebih dekat daripada radiusnya, di mana pun sebelum atau sesudah kontak yang diharapkan, berarti stylus didorong menembus bahan, ditandai sebagai pemotongan berlebih (gouge), dan post ditahan. Bodi probe yang dimodelkan juga diperiksa di atas stylus.
- Jarak probe lebih dari 2 mm akan ditandai ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**Penolakan yang umum:** "the back-off must not exceed the approach clearance" (jarak mundur tidak boleh melebihi jarak aman pendekatan); "probe feeds must be positive and the measuring feed no faster than the seek" (kecepatan pemakanan probe harus positif dan kecepatan pemakanan pengukuran tidak boleh lebih cepat daripada pencarian); "an edge is probed along X or Y, not Z" (tepi di-probe searah X atau Y, bukan Z); "a corner takes one X touch and one Y touch" (sudut memerlukan satu sentuhan X dan satu sentuhan Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (lubang dengan radius tersebut tidak punya ruang untuk bola stylus dan gerakan mundurnya); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (boss atau pocket persegi panjang memerlukan ukuran pada X atau Y; nilai nol melewati sumbu); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (pocket selebar itu pada X tidak punya ruang untuk bola stylus dan gerakan mundurnya); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (bidang aman Z tidak berada cukup di atas fitur yang di-probe sejauh bola stylus dan pendekatan); "the probe tolerance must be positive" (toleransi probe harus positif); "the work offset to set must be one of G54..G59" (titik nol yang diatur harus salah satu dari rentang tersebut).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
