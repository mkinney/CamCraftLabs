+++
title = "Pemotongan jet air"
description = "Operasi Waterjet Profile: alur potongan (kerf), arah pemotongan, gerakan masuk dan keluar, jambatan penahan, mesin jet air dan pascapemproses yang diperlukannya, serta penolakan yang paling mungkin anda temui."
weight = 7
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini ialah rujukan untuk **Profil Jet Air**, satu-satunya jenis dalam kumpulan **Waterjet** pada reben [operasi](@/guide/operations/_index.md). Untuk tab itu sendiri dan apa yang dipilih oleh satu klik, lihat halaman tersebut; untuk maksud penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dalam mm (inci dalam dokumen inci), kadar suapan dalam mm/min (in/min), masa dalam saat.

Biru menunjukkan gerakan operasi; jingga bergaris putus menunjukkan penghampiran dan tarik balik; kelabu menunjukkan bahan kerja. Skematik ini bukan laluan NC yang dijana dan tidak mempunyai skala.

## Mesin, mata alat dan pascapemproses

**Mesin jet air.** Waterjet Profile memerlukan persediaan yang mesinnya ialah mesin jet air (lihat [Mesin](@/guide/check-and-post/machines.md)).

**Muncung.** Mata alat ialah **Waterjet nozzle**, dan diameternya ialah lebar alur potongan (kerf). Jenis mata alat yang lain ditolak ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width").

**Pascapemproses jet air.** Pascapemproses generik jet air pelelas ISO (`waterjet-iso.cps`) hanya untuk mesin jet air. Ia membuka dan menutup jet bagi setiap kontur, dan ia boleh menghantar lengkok sebagai garis lurus untuk pengawal tanpa G2/G3. Apabila pascapemproses tanpa cangkuk jet bertemu seksyen jet air, amaran pascapemproses menamakannya ("... does not define onJetOn / onJetOff - use a waterjet post").

## Profil Jet Air

{{ <icon name="op-waterjet-profile" /> }} ![Pandangan atas pergerakan jet dari titik penembusan dalam sisa, di sepanjang gerakan masuk berbentuk lengkok dan mengelilingi profil luar kepingan.](../../../operation-paths.svg#WaterjetProfile)

**Untuk:** memotong bahagian keluar daripada kepingan rata: satu potongan telus bagi setiap kontur, dengan alur potongan (kerf) diofset ke sebelah buangan, gerakan masuk yang bermula dalam sisa, dan lubang dipotong sebelum garis bentuk yang membebaskan bahagian itu.

**Pilihan:** kontur tertutup dan larian terbuka yang hendak dipotong, pada tab Geometry. Tanpa pilihan, ia memotong siluet telus model.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Lebar kerf | Muncung: diameter muncung |
| Geometri | Pampasan | In computer (laluan alat diofset); atau In control (G41/G42) |
| Geometri | Arah | Luar CW, lubang CCW; atau Reversed: luar CCW, lubang CW |
| Geometri | Sisi larian terbuka | Pada garis tengah |
| Geometri | Hantar lengkok sebagai garisan | mati (toleransi garisan 0.01 apabila dihidupkan) |
| Ketinggian | Kelegaan (jet dimatikan) / Atas kepingan / Bawah kepingan | daripada persediaan |
| Laluan | Tahan dengan tab | mati |
| Lead in / Lead out | Bentuk gerakan masuk/keluar | Lengkok |
| Lead in / Lead out | Panjang gerakan masuk / Panjang gerakan keluar | 3 / 2 |
| Kadar suapan | Kadar suapan potongan | 100 |
| Kadar suapan | Masa penembusan / Lengah pelelas | 1 / 0 |

**Lebar potongan (kerf).** Laluan itu ialah pusat jet: setiap gerakan pemotongan berada pada jarak separuh lebar potongan (kerf) dari bahagian, di sebelah sisa. Satu potongan telus dibuat pada permukaan atas kepingan logam; tiada langkah kedalaman.

**Jambatan penahan.** **Hold with tabs** meninggalkan celah tidak dipotong selebar **Tab width** yang menahan bahagian di dalam kepingan logam. **Automatic tabs** meletakkan sebilangan jambatan penahan, atau satu jambatan pada setiap jarak selang, secara sekata di sekeliling setiap kontur luar, jauh daripada bucu tajam. Dengan jarak selang, tiada potongan antara dua jambatan yang lebih panjang daripada jarak selang itu: jika sesuatu jambatan mesti dialihkan dari bucu, CamCraft menambah satu jambatan lagi. Kedudukan jambatan menahan kontur yang paling hampir dengan X, Y kedudukan itu. Tindihan tetapan kontur memberikan jambatan automatik tersendiri kepada kontur yang paling hampir dengan titiknya, atau tiada langsung. **Suppress an automatic tab** (tab Passes) menggugurkan jambatan automatik yang paling hampir dengan titik yang anda berikan, dalam lingkungan lebar jambatan ditambah jejari alur potongan, supaya jambatan itu tidak dibuat; jambatan lain kekal di tempatnya. Titik yang tidak merujuk kepada mana-mana jambatan automatik, atau dua titik yang merujuk kepada jambatan yang sama, ditolak dengan menyebut namanya. MCP `edit_operation` menetapkan senarai itu dengan `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (tab Passes) mengalihkan jambatan automatik pertama setiap kontur sejauh nilai ini di sepanjang potongannya dari tengah tepi yang paling panjang; jambatan lain mengikutinya, bilangannya kekal, dan ofset itu berpusing mengelilingi kontur. 0 (nilai lalai) meletakkan jambatan di tempat asalnya seperti biasa. MCP `edit_operation` menetapkannya dengan `{"tabs": {"start_offset": 10}}`.

**Gelung bucu dan pemotongan lebih.** Seperti pada [Plasma Profile](@/guide/operations/operations-plasma.md), bucu luar yang membelokkan potongan sebanyak sudut yang dinyatakan atau lebih boleh mendapat gelung segi tiga atau lengkok di dalam sekerap, dan **pemotongan lebih** memotong setiap kontur tertutup melepasi titik mulanya. Kedua-duanya ditetapkan melalui MCP (`corner_loops` dan `overcut`), ditolak dengan pampasan **In control**, dan dinilai terhadap bahagian itu serta bahagian jirannya dengan mengambil kira alur potongan. Gelung yang tidak mempunyai ruang akan dipendekkan, atau ditolak dengan menyebut namanya.

**Gerakan masuk dan keluar.** Penembusan dibuat di dalam sisa. Gerakan masuk atau keluar yang tidak mempunyai ruang di sebelah bahagian akan dipendekkan, dan lubang yang sempit ditembusi di pusatnya.

**Kadar suapan.** Nyatakan data pemotongan bagi bahan dan ketebalan kepingan logam daripada resipi muncung. Kadar suapan dan masa penembusan lalai hanyalah permulaan yang selamat.

**Penolakan biasa:** "waterjet profile: no contour to cut" (tiada kontur untuk dipotong); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (bahagian bawah kepingan berada di atas bahagian atasnya); "the kerf width must be a positive number (it is ...)" (lebar potongan (kerf) mestilah nombor positif); "the cut feed must be a positive number (it is ...)" (kadar suapan pemotongan mestilah nombor positif).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
