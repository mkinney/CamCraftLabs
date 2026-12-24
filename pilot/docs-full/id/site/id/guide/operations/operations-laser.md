+++
title = "Pemotongan laser"
description = "Operasi Laser Profile: lebar kerf, arah potong, lead, tab, daya, mesin potong laser yang dibutuhkan, dan penolakan yang paling mungkin Anda temui."
weight = 8
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini adalah referensi untuk **Laser Profile**, satu-satunya jenis dalam grup **Laser** pada ribbon [operasi](@/guide/operations/_index.md). Untuk tab itu sendiri dan apa yang dipilih oleh sebuah klik, lihat halaman tersebut; untuk arti penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dalam mm (inci pada dokumen inci), kecepatan pemakanan dalam mm/min (in/min), waktu dalam detik, daya dalam persen dari daya maksimum sumber laser.

Warna biru menunjukkan gerakan operasi; warna abu-abu menunjukkan benda kerja. Skema ini bukan lintasan NC yang dihasilkan dan tidak memiliki skala.

## Mesin, alat potong, dan post

**Mesin potong laser.** Laser Profile memerlukan setting benda kerja yang mesinnya adalah mesin potong laser (jenis mesin `laser`, lihat [Mesin](@/guide/check-and-post/machines.md)).

**Kepala laser.** Alat potongnya adalah **Laser head**, dan diameternya adalah lebar kerf. Katalog awal memiliki `LZ-KERF-020` (lebar kerf 0.2 mm). Jenis alat potong lain ditolak ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Post Grbl 1.1 Laser.** Templat mesin bawaan `Grbl laser cutter (template)` (mode mesin **Laser cutting**) menyebut post `Grbl 1.1 Laser`, dan itulah satu-satunya post yang diperoleh mesin potong laser. Untuk setiap potongan, post menulis gerakan cepat ke titik pelubangan, pelubangan pada daya konstan (`M3` dengan waktu tunda `G4` selama waktu pelubangan, tanpa waktu tunda jika waktu pelubangan 0), lalu pemotongan pada daya dinamis (`M4`), dan `M5` sebelum gerakan cepat berikutnya. Word S adalah daya: daya penuh adalah S1000 kecuali Anda mengubah opsi post `maxPower`. Header program meminta Anda mengatur `$32=1` (mode laser) dan `$30` ke nilai tersebut pada kontrol sebelum program dijalankan.

Post menolak, dengan pesan yang menyebutkan hal yang ditolak, bagian yang tidak memiliki daya laser (lintasan frais, plasma, atau waterjet), mesin yang bukan mesin potong laser, putaran spindel, cairan pendingin, kompensasi **In control** (G41/G42), pemotongan yang mengubah Z, siklus tetap, dan pemotongan di luar jarak gerak sumbu yang dinyatakan. Post lain pada mesin potong laser ditolak dengan pesan yang menyebut namanya. Simulasi benda kerja tidak menilai pengikisan oleh laser.

## Laser Profile

{{ <icon name="op-laser-profile" /> }} ![Tampak atas sinar yang lebih dahulu memotong lubang dari titik pelubangan di dalamnya, lalu garis kontur pelat dari titik pelubangan di bagian sisa.](../../../operation-paths.svg#LaserProfile)

**Untuk:** memotong komponen dari lembaran datar dengan sinar laser: satu potong tembus per kontur, dengan lebar kerf digeser ke sisi sisa, lead yang dimulai di bagian sisa, dan lubang dipotong sebelum garis kontur luar yang melepaskan komponen. Pemotongan mengikuti aturan yang sama dengan [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Pilihan:** kontur tertutup dan rangkaian terbuka yang akan dipotong, pada tab Geometry. Tanpa pilihan, operasi ini melakukan pemotongan pada siluet tembus model. Satu profil DXF utuh yang sudah ditempatkan juga dapat menjadi sumber: setiap rantai pada sketsa dibaca melalui penempatannya, lebar kerf berada di sisi sisa (di luar garis kontur luar, di dalam lubang), dan lubang dipotong lebih dahulu. Ring yang tidak valid ditolak dengan pesan yang menyebut namanya. Rantai yang dipilih dari profil DXF masih ditolak dengan pesan yang menyebut namanya.

| Tab | Pengaturan | Bawaan |
|---|---|---|
| Geometri | Lebar kerf | Laser head: diameter kepala laser |
| Geometri | Kompensasi | In computer (lintasan digeser); atau In control (G41/G42) |
| Geometri | Arah | Luar CW, lubang CCW; atau Reversed: luar CCW, lubang CW |
| Geometri | Sisi rangkaian terbuka | Pada garis tengah |
| Geometri | Kirim busur sebagai garis | nonaktif (toleransi garis 0.01 jika aktif) |
| Heights | Ketinggian aman (sinar mati) / Permukaan atas lembaran / Permukaan bawah lembaran | dari setting benda kerja |
| Lintasan | Tahan dengan tab | nonaktif |
| Lead in / Lead out | Bentuk lead | Busur |
| Lead in / Lead out | Panjang lead in / Panjang lead out | 2 / 1 |
| Feeds (kecepatan pemakanan) | Kecepatan pemakanan potong | 600 |
| Feeds (kecepatan pemakanan) | Daya | 50 % |
| Feeds (kecepatan pemakanan) | Waktu pelubangan | 0.5 |

**Lebar kerf.** Lintasan adalah pusat sinar: setiap gerakan pemotongan berjarak setengah lebar kerf dari komponen, di sisi sisa. Satu potong tembus dibuat pada permukaan atas lembaran; tidak ada langkah kedalaman.

**Jembatan penahan (tab).** **Hold with tabs** menyisakan celah tak terpotong selebar **Tab width** yang menahan komponen pada lembaran. **Automatic tabs** menempatkan sejumlah tab, atau satu tab setiap jarak tertentu, secara merata di sekeliling setiap kontur luar, jauh dari sudut tajam. Jika memakai jarak antar-tab, tidak ada potongan di antara dua tab yang lebih panjang daripada jarak tersebut: jika sebuah tab harus digeser menjauhi sudut, CamCraft menambahkan satu tab lagi. Posisi tab berlaku pada kontur yang terdekat dengan X, Y-nya. Override kontur memberi kontur yang terdekat dengan titiknya tab otomatis tersendiri, atau tanpa tab. **Suppress an automatic tab** (tab Passes) meniadakan tab otomatis yang terdekat dengan titik yang Anda berikan, dalam jarak sebesar lebar tab ditambah radius lebar kerf; tab lainnya tetap di tempatnya. Titik yang tidak menunjuk tab otomatis mana pun, atau dua titik yang menunjuk tab yang sama, ditolak dengan menyebut namanya. `edit_operation` pada MCP menetapkan daftar tersebut dengan `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (tab Passes) menggeser tab otomatis pertama pada setiap kontur sejauh nilai ini sepanjang potongannya dari tengah sisi terpanjangnya; tab lainnya mengikuti, jumlahnya tetap, dan pergeseran tersebut berlanjut melingkari kontur. 0 (bawaan) menempatkan tab di posisi semula seperti biasanya. `edit_operation` pada MCP menetapkannya dengan `{"tabs": {"start_offset": 10}}`.

**Loop sudut dan potongan lanjut (overcut).** Seperti pada [Plasma Profile](@/guide/operations/operations-plasma.md), sudut luar yang membelokkan potongan sebesar sudut yang ditentukan atau lebih dapat diberi loop segitiga atau busur di bagian buangan, dan **potongan lanjut (overcut)** meneruskan pemotongan setiap kontur tertutup melewati titik awalnya. Keduanya ditetapkan melalui MCP (`corner_loops` dan `overcut`), ditolak jika memakai kompensasi **In control**, dan diperiksa terhadap komponen beserta komponen tetangganya dengan memperhitungkan lebar kerf. Loop yang tidak mendapat ruang akan diperpendek, atau ditolak dengan menyebut namanya.

**Daya.** Daya adalah persentase dari daya maksimum sumber: lebih dari 0 dan paling besar 100. Halaman menyebutkan daya yang berada di luar rentang tersebut, dan perintah menolaknya.

**Kecepatan pemakanan.** Tentukan daya dan kecepatan pemakanan untuk bahan dan ketebalan lembaran berdasarkan data potong sumber laser. Nilai bawaan hanyalah titik awal.

**Penolakan yang umum:** "laser profile: no contour to cut" (tidak ada kontur untuk dipotong); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (daya berada di luar rentang yang diizinkan terhadap daya maksimum sumber); "laser profile: the kerf width must be a positive number (it is ...)" (lebar kerf harus berupa bilangan positif); "laser profile: the sheet's bottom (...) stands above its top (...)" (bagian bawah lembaran berada di atas bagian atasnya).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
