+++
title = "Pemotongan laser"
description = "Operasi Laser Profile: lebar potongan (kerf), arah potongan, gerakan masuk dan keluar, tab, kuasa, pemotong laser yang diperlukannya, dan penolakan yang paling mungkin anda temui."
weight = 8
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini ialah rujukan untuk **Profil Laser**, satu-satunya jenis dalam kumpulan **Laser** pada reben [operasi](@/guide/operations/_index.md). Untuk tab itu sendiri dan apa yang dipilih oleh satu klik, lihat halaman tersebut; untuk maksud penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dalam mm (inci dalam dokumen inci), kadar suapan dalam mm/min (in/min), masa dalam saat, kuasa dalam peratus daripada maksimum sumber laser.

Warna biru menunjukkan pergerakan operasi; warna kelabu menunjukkan bahan kerja. Rajah skematik ini bukan laluan alat NC yang dijana dan tidak mempunyai skala.

## Mesin, mata alat dan pascapemproses

**Pemotong laser.** Laser Profile memerlukan persediaan yang mesinnya ialah pemotong laser (jenis mesin `laser`, lihat [Mesin](@/guide/check-and-post/machines.md)).

**Kepala laser.** Mata alat ialah **Laser head**, dan diameternya ialah lebar potongan (kerf). Katalog permulaan mempunyai `LZ-KERF-020` (kerf 0.2 mm). Jenis mata alat lain ditolak ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Pascapemproses Grbl 1.1 Laser.** Templat mesin yang disertakan `Grbl laser cutter (template)` (mod mesin **Laser cutting**) menamakan pascapemproses `Grbl 1.1 Laser`, dan itulah satu-satunya pascapemproses yang diberikan kepada pemotong laser. Bagi setiap potongan, ia menulis pergerakan pantas ke titik penembusan, satu penembusan pada kuasa malar (`M3` dengan masa inap `G4` selama masa penembusan, tiada apabila masa penembusan ialah 0), kemudian potongan pada kuasa dinamik (`M4`), dan `M5` sebelum pergerakan pantas yang seterusnya. Perkataan S ialah kuasa: kuasa penuh ialah S1000 melainkan anda menukar pilihan pascapemproses `maxPower`. Pengepala atur cara memberitahu anda supaya menetapkan `$32=1` (mod laser) dan `$30` kepada nilai tersebut pada pengawal sebelum larian.

Pascapemproses menolak, dengan mesej yang menyebutnya, seksyen yang tidak mempunyai kuasa laser (laluan alat pengisaran, plasma atau jet air), mesin yang bukan pemotong laser, kelajuan spindal, bahan pendingin, pampasan **In control** (G41/G42), potongan yang mengubah Z, kitaran tetap (canned cycle) dan potongan di luar jarak gerakan paksi yang dinyatakan. Pascapemproses lain pada pemotong laser ditolak dengan mesej yang menyebut namanya. Simulasi stok tidak menilai pembuangan bahan oleh laser.

## Profil Laser

{{ <icon name="op-laser-profile" /> }} ![Pandangan atas alur laser yang memotong lubang dahulu dari satu penembusan di dalamnya, kemudian garis bentuk plat dari satu penembusan dalam bahan buangan.](../../../operation-paths.svg#LaserProfile)

**Untuk:** memotong bahagian daripada kepingan rata dengan alur laser: satu potongan telus bagi setiap kontur, dengan kerf diofset ke sebelah buangan, gerakan masuk dan keluar yang bermula dalam bahan buangan, dan lubang dipotong sebelum garis bentuk yang membebaskan bahagian itu. Potongan ini mengikut peraturan yang sama seperti [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Pilihan:** kontur tertutup dan larian terbuka yang hendak dipotong, pada tab Geometry. Tanpa pilihan, ia memotong siluet telus model. Profil DXF penuh yang telah diletakkan juga boleh digunakan sebagai sumber: setiap rantaian lakaran dibaca melalui peletakannya, kerf berada di sebelah buangan (di luar garis bentuk, di dalam lubang), dan lubang dipotong dahulu. Gelang yang tidak sah ditolak dengan mesej yang menyebut namanya. Rantaian yang dipilih daripada profil DXF masih ditolak dengan mesej yang menyebut namanya.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Lebar kerf | Laser head: diameter kepala laser |
| Geometri | Pampasan | In computer (laluan alat diofset); atau In control (G41/G42) |
| Geometri | Arah | Luar CW, lubang CCW; atau Reversed: luar CCW, lubang CW |
| Geometri | Sisi larian terbuka | Pada garis tengah |
| Geometri | Hantar lengkok sebagai garisan | mati (toleransi garisan 0.01 apabila dihidupkan) |
| Ketinggian | Kelegaan (alur laser dimatikan) / Bahagian atas kepingan / Bahagian bawah kepingan | daripada persediaan |
| Laluan | Tahan dengan tab | mati |
| Lead in / Lead out | Bentuk gerakan masuk/keluar | Lengkok |
| Lead in / Lead out | Panjang gerakan masuk / Panjang gerakan keluar | 2 / 1 |
| Kadar suapan | Kadar suapan potongan | 600 |
| Kadar suapan | Kuasa | 50 % |
| Kadar suapan | Masa penembusan | 0.5 |

**Kerf.** Laluan alat ialah pusat alur laser: setiap gerakan memotong berada sejauh separuh kerf daripada bahagian, di sebelah buangan. Satu potongan telus dibuat pada bahagian atas kepingan; tiada langkah kedalaman.

**Jambatan penahan.** **Hold with tabs** meninggalkan celah tidak dipotong selebar **Tab width** yang menahan bahagian di dalam kepingan logam. **Automatic tabs** meletakkan sebilangan jambatan penahan, atau satu jambatan pada setiap jarak selang, secara sekata di sekeliling setiap kontur luar, jauh daripada bucu tajam. Dengan jarak selang, tiada potongan antara dua jambatan yang lebih panjang daripada jarak selang itu: jika sesuatu jambatan mesti dialihkan dari bucu, CamCraft menambah satu jambatan lagi. Kedudukan jambatan menahan kontur yang paling hampir dengan X, Y kedudukan itu. Tindihan tetapan kontur memberikan jambatan automatik tersendiri kepada kontur yang paling hampir dengan titiknya, atau tiada langsung. **Suppress an automatic tab** (tab Passes) menggugurkan jambatan automatik yang paling hampir dengan titik yang anda berikan, dalam lingkungan lebar jambatan ditambah jejari alur potongan, supaya jambatan itu tidak dibuat; jambatan lain kekal di tempatnya. Titik yang tidak merujuk kepada mana-mana jambatan automatik, atau dua titik yang merujuk kepada jambatan yang sama, ditolak dengan menyebut namanya. MCP `edit_operation` menetapkan senarai itu dengan `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (tab Passes) mengalihkan jambatan automatik pertama setiap kontur sejauh nilai ini di sepanjang potongannya dari tengah tepi yang paling panjang; jambatan lain mengikutinya, bilangannya kekal, dan ofset itu berpusing mengelilingi kontur. 0 (nilai lalai) meletakkan jambatan di tempat asalnya seperti biasa. MCP `edit_operation` menetapkannya dengan `{"tabs": {"start_offset": 10}}`.

**Gelung bucu dan pemotongan lebih.** Seperti pada [Plasma Profile](@/guide/operations/operations-plasma.md), bucu luar yang membelokkan potongan sebanyak sudut yang dinyatakan atau lebih boleh mendapat gelung segi tiga atau lengkok di dalam sekerap, dan **pemotongan lebih** memotong setiap kontur tertutup melepasi titik mulanya. Kedua-duanya ditetapkan melalui MCP (`corner_loops` dan `overcut`), ditolak dengan pampasan **In control**, dan dinilai terhadap bahagian itu serta bahagian jirannya dengan mengambil kira alur potongan. Gelung yang tidak mempunyai ruang akan dipendekkan, atau ditolak dengan menyebut namanya.

**Kuasa.** Kuasa ialah peratusan daripada kuasa maksimum punca: lebih daripada 0 dan paling banyak 100. Halaman menyebut kuasa yang berada di luar julat itu, dan arahan menolaknya.

**Kadar suapan.** Nyatakan kuasa dan kadar suapan untuk bahan dan ketebalan kepingan logam daripada data pemotongan punca. Nilai lalai hanyalah titik permulaan.

**Penolakan lazim:** "laser profile: no contour to cut" (tiada kontur untuk dipotong); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (kuasa berada di luar julat yang dibenarkan); "laser profile: the kerf width must be a positive number (it is ...)" (lebar alur potongan mesti nombor positif); "laser profile: the sheet's bottom (...) stands above its top (...)" (bahagian bawah kepingan logam berada di atas bahagian atasnya).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
