+++
title = "Pemotongan waterjet"
description = "Operasi Waterjet Profile: lebar kerf, arah potong, lead, tab, mesin waterjet dan post yang diperlukan, serta penolakan yang paling mungkin Anda temui."
weight = 7
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini adalah referensi untuk **Waterjet Profile**, satu-satunya jenis dalam grup **Waterjet** pada ribbon [operasi](@/guide/operations/_index.md). Untuk tab itu sendiri dan apa yang dipilih oleh sebuah klik, lihat halaman tersebut; untuk arti penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dalam mm (inci pada dokumen inci), kecepatan pemakanan dalam mm/min (in/min), waktu dalam detik.

Biru menunjukkan gerakan operasi; garis putus-putus jingga menunjukkan pendekatan dan penarikan; abu-abu menunjukkan benda kerja. Skema ini bukan jalur NC hasil pembuatan dan tidak memiliki skala.

## Mesin, alat potong, dan post

**Mesin waterjet.** Waterjet Profile memerlukan setting benda kerja yang mesinnya adalah waterjet (lihat [Mesin](@/guide/check-and-post/machines.md)).

**Nozzle.** Pahatnya adalah **Waterjet nozzle**, dan diameternya adalah lebar kerf. Jenis pahat lain ditolak ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (profil waterjet memasang nozzle waterjet, bukan alat lain - diameternya adalah lebar kerf)).

**Post waterjet.** Post waterjet abrasif ISO generik (`waterjet-iso.cps`) hanya melayani mesin waterjet. Post ini membuka dan menutup jet untuk setiap kontur, dan dapat mengirim busur sebagai garis lurus untuk kontrol tanpa G2/G3. Jika post tanpa hook jet bertemu bagian waterjet, peringatan post menyebutkan namanya ("... does not define onJetOn / onJetOff - use a waterjet post" (post tidak mendefinisikan onJetOn / onJetOff - gunakan post waterjet)).

## Waterjet Profile

{{ <icon name="op-waterjet-profile" /> }} ![Tampak atas gerak jet dari titik pelubangan di bahan buangan, sepanjang lead busur, lalu mengelilingi profil luar lembaran.](../../../operation-paths.svg#WaterjetProfile)

**Untuk:** memotong komponen dari lembaran datar: satu potongan tembus per kontur, dengan lebar kerf digeser ke sisi buangan, lead yang dimulai di bahan buangan, dan lubang yang dipotong sebelum garis kontur luar yang melepaskan komponen.

**Pilihan:** kontur tertutup dan jalur terbuka yang akan dipotong, pada tab Geometry. Tanpa pilihan, operasi ini memotong siluet tembus dari model.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Lebar kerf | Nozzle: diameter nozzle |
| Geometri | Kompensasi | In computer (lintasan digeser); atau In control (G41/G42) |
| Geometri | Arah | Luar CW, lubang CCW; atau Reversed: luar CCW, lubang CW |
| Geometri | Sisi rangkaian terbuka | Pada garis tengah |
| Geometri | Kirim busur sebagai garis | nonaktif (toleransi garis 0.01 jika aktif) |
| Heights | Ketinggian aman (jet mati) / Atas lembaran / Bawah lembaran | dari setting benda kerja |
| Lintasan | Tahan dengan tab | nonaktif |
| Lead in / Lead out | Bentuk lead | Busur |
| Lead in / Lead out | Panjang lead in / Panjang lead out | 3 / 2 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan potong | 100 |
| Feeds (kecepatan pemakanan) | Waktu pelubangan / Tunda abrasif | 1 / 0 |

**Lebar kerf.** Lintasan adalah pusat semburan jet: setiap gerakan pemotongan berjarak setengah lebar kerf dari komponen, di sisi buangan. Satu pemotongan tembus dilakukan di permukaan atas lembaran; tidak ada tahapan kedalaman.

**Jembatan penahan (tab).** **Hold with tabs** menyisakan celah tak terpotong selebar **Tab width** yang menahan komponen pada lembaran. **Automatic tabs** menempatkan sejumlah tab, atau satu tab setiap jarak tertentu, secara merata di sekeliling setiap kontur luar, jauh dari sudut tajam. Jika memakai jarak antar-tab, tidak ada potongan di antara dua tab yang lebih panjang daripada jarak tersebut: jika sebuah tab harus digeser menjauhi sudut, CamCraft menambahkan satu tab lagi. Posisi tab berlaku pada kontur yang terdekat dengan X, Y-nya. Override kontur memberi kontur yang terdekat dengan titiknya tab otomatis tersendiri, atau tanpa tab. **Suppress an automatic tab** (tab Passes) meniadakan tab otomatis yang terdekat dengan titik yang Anda berikan, dalam jarak sebesar lebar tab ditambah radius lebar kerf; tab lainnya tetap di tempatnya. Titik yang tidak menunjuk tab otomatis mana pun, atau dua titik yang menunjuk tab yang sama, ditolak dengan menyebut namanya. `edit_operation` pada MCP menetapkan daftar tersebut dengan `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (tab Passes) menggeser tab otomatis pertama pada setiap kontur sejauh nilai ini sepanjang potongannya dari tengah sisi terpanjangnya; tab lainnya mengikuti, jumlahnya tetap, dan pergeseran tersebut berlanjut melingkari kontur. 0 (bawaan) menempatkan tab di posisi semula seperti biasanya. `edit_operation` pada MCP menetapkannya dengan `{"tabs": {"start_offset": 10}}`.

**Loop sudut dan potongan lanjut (overcut).** Seperti pada [Plasma Profile](@/guide/operations/operations-plasma.md), sudut luar yang membelokkan potongan sebesar sudut yang ditentukan atau lebih dapat diberi loop segitiga atau busur di bagian buangan, dan **potongan lanjut (overcut)** meneruskan pemotongan setiap kontur tertutup melewati titik awalnya. Keduanya ditetapkan melalui MCP (`corner_loops` dan `overcut`), ditolak jika memakai kompensasi **In control**, dan diperiksa terhadap komponen beserta komponen tetangganya dengan memperhitungkan lebar kerf. Loop yang tidak mendapat ruang akan diperpendek, atau ditolak dengan menyebut namanya.

**Lead.** Pelubangan dibuat pada bagian buangan. Lead yang tidak mendapat ruang di samping komponen diperpendek, dan lubang yang sempit dilubangi di pusatnya.

**Kecepatan pemakanan.** Tentukan data pemotongan untuk bahan dan tebal lembaran berdasarkan resep nosel. Kecepatan pemakanan dan waktu pelubangan bawaan hanyalah titik awal yang aman.

**Penolakan yang umum:** "waterjet profile: no contour to cut" (tidak ada kontur untuk dipotong); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (sisi bawah lembaran berada di atas sisi atasnya); "the kerf width must be a positive number (it is ...)" (lebar kerf harus berupa bilangan positif); "the cut feed must be a positive number (it is ...)" (kecepatan pemakanan potong harus berupa bilangan positif).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
