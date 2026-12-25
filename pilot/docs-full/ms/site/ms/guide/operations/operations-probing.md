+++
title = "Pengukuran dengan kuar"
description = "Operasi Probe: apa yang dicarinya, tetapan dan nilai lalainya, apa yang ditulisnya ke dalam atur cara, dan perlindungan di sekitar stilus."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini ialah rujukan untuk **Probe**, dalam kumpulan **Drilling** pada reben [operasi](@/guide/operations/_index.md). Untuk tab itu sendiri dan apa yang dipilih oleh sesuatu klik, lihat halaman tersebut; untuk maksud penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dinyatakan dalam mm (inci dalam dokumen inci), kadar suapan dalam mm/min (in/min).

Biru menunjukkan gerakan operasi; jingga bergaris putus menunjukkan penghampiran dan tarik balik; kelabu menunjukkan benda kerja. Skematik ini bukan laluan NC yang dijana dan tidak mempunyai skala.

## Probe

<!-- catalog:examples:start -->
**Kes contoh**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Pandangan kuar yang menghampiri permukaan, mengukur dan berundur.](../../../operation-paths.svg#Probe)

**Kegunaan:** mengukur bahagian pada mesin dengan kuar sentuh pengumpar, dan sama ada menetapkan ofset titik sifar bahan kerja daripada apa yang ditemuinya atau menyemak bahagian itu terhadap model. Ia tidak membuat sebarang pemotongan dan tidak membuang sebarang bahan kerja.

**Mata alat.** Kuar sentuh; apa-apa yang lain akan ditolak: "a probe operation mounts a touch probe, not a ...". Diameter bebola stilus ialah diameter mata alat.

**Pilihan.** Satu ciri pada tab Geometry menjadi asas operasi; pilihan itu menulis mod, arah dan sentuhan yang dijangka, dan satu buat asal membatalkannya:

- muka rata: sentuhan **Face** berlawanan dengan normal luarnya;
- tepi lurus: sentuhan **Edge** pada muka sisi di bawahnya;
- bucu: satu **Outside corner**, satu sentuhan X dan satu sentuhan Y;
- dinding atau bibir bulat yang menegak: **Bore centre** atau **Boss centre**.

Apa yang tidak dapat disentuh oleh kuar dengan betul akan ditolak: "the picked face is not planar - a face touch needs a flat face" (muka yang dipilih tidak rata); "the picked face looks down - the stylus only descends in Z; probe it from a side" (muka yang dipilih menghadap ke bawah; kuar dari sisi); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (muka yang dipilih terpesong daripada paksi; kuar menyentuh di sepanjang paksi); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (dinding yang dipilih tidak menegak; pusat lubang gerek atau bonggol dicari pada dinding bulat yang menegak).

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Cari | Muka (Tepi, Bucu luar, Pusat lubang gerek, Pusat bonggol, Bonggol segi empat tepat / web, Poket segi empat tepat / lurah) |
| Geometri | Sentuh ke arah | -Z (bucu: arah sentuhan X dan Y, +Y untuk Y) |
| Geometri | Jejari (lubang gerek / bonggol) | 10 |
| Geometri | Panjang dalam X / Lebar dalam Y (segi empat tepat) | 0 / 0 (0 melangkau paksi itu) |
| Geometri | Sentuhan dijangka X / Y / Z | 0, 0, 0 (pilihan menetapkannya) |
| Ketinggian | Kelegaan (satah selamat) | 25 di atas permukaan atas bahan kerja |
| Laluan | Kelegaan hampiran | 5 |
| Laluan | Jarak kuar | 1 |
| Laluan | Undur | 1 |
| Laluan | Kedalaman di bawah tepi / Jarak ke dalam dari bucu | 3 / 5 |
| Kadar suapan | Kadar suapan carian / Kadar suapan pengukuran | 300 / 30 |
| Mesin | Hasil | Tetapkan G54 (Lapor dan berhenti, Tetapkan G54 hingga G59) |
| Mesin | Toleransi | 0.5 |

Setiap sentuhan terdiri daripada carian pantas, undur dan kuar semula untuk pengukuran secara perlahan; pusat ialah purata sentuhan pada dinding yang bertentangan. **Bonggol segi empat tepat** (atau web) disentuh dari luar ke dalam, dua sentuhan merentas X dan dua merentas Y; **poket segi empat tepat** (atau lurah) dimasuki di pusatnya dan disentuh ke arah luar. Saiz 0 melangkau paksinya, maka web atau lurah dikuar pada satu paksi sahaja. Segi empat tepat juga memberikan ralat saiz pada setiap paksi yang dikuar: jarak antara dua titik cetusan tolak jarak nominal (bebola stilus saling membatalkan). Nilai positif bermaksud ciri yang lebih besar. Ralat saiz hanya dilaporkan; **Tolerance** digunakan pada pusat. **Probe distance** ialah had carian melepasi sentuhan yang dijangka, bukan destinasi: kuar berhenti di tempat ia menyentuh, dan mengeluarkan penggera jika tiada cetusan sehingga had itu.

**Apa yang ditulisnya.** Pascapemproses menulis setiap sentuhan sebagai gerakan kuar (skip), undur sebagai gerakan tokokan dari mana-mana tempat stilus tercetus, dan gerakan antara sentuhan sebagai gerakan terlindung yang berhenti apabila berlaku sentuhan yang tidak dijangka. Kemudian hasilnya: dengan **Set G54..G59**, kedudukan yang ditemui ditulis ke dalam ofset titik sifar bahan kerja tersebut; dengan **Report and stop**, tiada apa yang ditetapkan. Dalam kedua-dua keadaan, kedudukan ditemui yang lebih jauh daripada **Tolerance** daripada model akan menghentikan atur cara dengan mesej, dan sentuhan yang tidak menemui apa-apa mengeluarkan penggera.

**Nilai yang dilaporkan oleh atur cara Tormach (PathPilot).** Semua nilai adalah dalam unit atur cara (inci dalam atur cara G20, mm dalam atur cara G21). Setiap nilai mempunyai baris `DEBUG` dalam paparan status yang menamakan unit itu; atur cara tidak berhenti untuknya.

| Parameter | Cari | Nilai |
|---|---|---|
| `#190`, `#191` | setiap mod | sisihan setiap paksi yang ditemui, mengikut urutan X, Y, Z: kedudukan ditemui tolak kedudukan dijangka. Lubang gerek atau bonggol memberikan ralat pusat dalam X (`#190`) dan dalam Y (`#191`) |
| `#192` | Pusat lubang gerek, Pusat bonggol, segi empat tepat yang dikuar dalam X dan Y | ralat diameter (atau saiz) X: diameter yang diukur merentas sentuhan X tolak dua kali **Radius**, atau bagi segi empat tepat, panjang yang diukur tolak **Length in X** |
| `#193` | Pusat lubang gerek, Pusat bonggol, segi empat tepat yang dikuar dalam X dan Y | ralat diameter (atau saiz) Y, sama seperti di atas merentas sentuhan Y |

Ralat diameter positif bermaksud lubang gerek atau bonggol yang lebih besar daripada saiz nominalnya. Diameter ialah jarak antara dua titik cetusan yang bertentangan campur diameter bebola stilus (lubang gerek) atau tolak diameter itu (bonggol). Diameter bebola ialah diameter mata alat kuar. Ralat diameter hanya dilaporkan: tiada toleransi dikenakan padanya, dan ia tidak pernah mengubah ofset titik sifar bahan kerja. Ralat saiz segi empat tepat ialah nilai yang sama merentas dua sentuhan bertentangannya, dan baris `DEBUG` baginya juga memaparkan `DIA ERROR`. Segi empat tepat yang dikuar pada satu paksi sahaja (web atau lurah) mempunyai satu paksi ditemui: sisihannya ialah `#190` dan ralat saiznya ialah `#191`.

Pascapemproses Fanuc, Haas, Sinumerik, Mazak, Doosan DNM dan Tormach menulis operasi kuar. Pascapemproses Heidenhain dan Carvera menolak operasi kuar. Skrip pascapemproses yang tidak dapat menulis gerakan kuar ditolak dengan mesej yang menyebut perkara itu ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). Pascapemproses Tormach melaporkan ralat saiz lubang gerek, bonggol dan segi empat tepat. Pascapemproses lain hanya menetapkan atau menyemak pusat.

**Perlindungan.**

- Setiap gerakan stilus dinilai terhadap model: bebola yang menghampiri bahagian lebih dekat daripada jejarinya di mana-mana sebelum atau selepas sentuhan yang dijangka ialah stilus yang dipacu menembusi bahan, ditandakan sebagai pemotongan yang termasuk ke dalam bahagian, dan pascapemprosesan ditahan. Badan kuar yang dimodelkan turut dinilai di atas stilus.
- Jarak kuar melebihi 2 mm ditandakan ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**Penolakan lazim:** "the back-off must not exceed the approach clearance" (undur tidak boleh melebihi kelegaan hampiran); "probe feeds must be positive and the measuring feed no faster than the seek" (kadar suapan kuar mesti positif dan kadar suapan pengukuran tidak boleh lebih laju daripada carian); "an edge is probed along X or Y, not Z" (tepi dikuar di sepanjang paksi X atau Y, bukan Z); "a corner takes one X touch and one Y touch" (bucu memerlukan satu sentuhan X dan satu sentuhan Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (lubang gerek tidak cukup ruang untuk bebola stilus dan undurnya); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (bonggol atau poket segi empat tepat memerlukan saiz dalam X atau Y); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (poket tidak cukup lebar untuk bebola stilus dan undurnya); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (satah selamat tidak cukup tinggi untuk melepasi ciri yang dikuar); "the probe tolerance must be positive" (toleransi kuar mesti positif); "the work offset to set must be one of G54..G59" (ofset titik sifar bahan kerja yang hendak ditetapkan mesti salah satu daripada julat yang dinyatakan).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
