+++
title = "Pemeriksaan pada pekerjaan multi-sumbu"
description = "Jangkauan dan jarak gerak, toleransi kemiringan, tabrakan pahat dan pemegang pahat, ayunan saat indeks, serta apa yang ditolak atau hanya diberi peringatan."
weight = 5
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Apa pun yang ditandai tidak aman oleh suatu pemeriksaan akan memblokir proses post. Pemeriksaan di bawah ini berjalan untuk pekerjaan multi-sumbu. Masing-masing menyatakan apa yang dicakupnya dan apa yang tidak.

## Pemeriksaan mesin: jangkauan dan jarak gerak per sumbu

Sebelum program di-post, pemeriksaan mesin menilai gerakan tersimpan (cache) dari setiap operasi terhadap file mesin yang terpasang, satu kalimat per masalah. Untuk gerakan miring dan gerakan putar, pemeriksaan ini menyatakan:

- gerakan memiringkan pahat tetapi mesin tidak menyatakan sumbu putar yang dapat memiringkan;
- gerakan memerintahkan huruf sumbu putar yang sumbunya tidak dinyatakan oleh mesin;
- sudut yang diperintahkan berada di luar jarak gerak sumbu putar tersebut (rentangnya dicetak);
- satu sumbu putar tunggal yang mengelilingi X tidak dapat mencapai pose tersebut, dinilai melalui sumbu pahat;
- putaran C spindel pada mesin tanpa sumbu C, atau di luar jarak geraknya.

Mesin yang tidak menyatakan jarak gerak untuk suatu sumbu tidak diperiksa untuk sumbu itu ("the unstated-limit law", yaitu aturan batas yang tidak dinyatakan). Cocokkan angka di file mesin Anda dengan manual mesin. Jika jumlah masalah melebihi batas laporan, sisanya hanya dihitung.

Penolakan karena jarak gerak pada mesin AC menyebutkan gerakan asli dari program, sehingga Anda dapat menemukannya di lintasan pahat.

## Toleransi kemiringan

Aturan jangkauan menganggap pahat tegak bila kemiringannya dari +Z berada dalam 1e-9 radian (`UPRIGHT_TILT_RAD`), sehingga gerakan yang miring hanya karena derau floating-point (sekitar 1e-10 derajat, seperti yang dapat dihasilkan oleh setting benda kerja yang diputar) dinilai tegak dan tidak memunculkan tabrakan pemegang pahat yang palsu. Kemiringan nyata yang lebih besar dari itu diproses melalui jalur perhitungan pahat miring.

## Tabrakan shank, pemegang pahat, dan fixture

Di sepanjang gerakan miring, pemverifikasi memeriksa shank dan pemegang pahat terhadap benda kerja yang belum terpotong dan komponen, serta memeriksa pita fixture terhadap pahat, pada pose setiap gerakan. Benturan dilaporkan sebagai benturan shank (satu kali per gerakan). Shank avoid pada operasi 5-axis menggeser pose menjauhi benturan seperti itu di dalam kerucut Max tilt sebelum benturan tersebut dilaporkan.

Operasi Rotary Flow pada sumbu A yang berputar tidak lagi mendapat penolakan palsu "spindle housing strikes a fixture" (rumah spindel membentur fixture) saat pose radial melintasi ekuator garis sumbu A.

## Pemutaran ulang pada sumbu putar yang memutar benda kerja

Pada mesin dengan sumbu putar yang memutar benda kerja (misalnya meja A), pemutaran ulang simulasi menggambar kinematika yang sebenarnya. Komponen, benda kerja, dan pencekam benda kerja berputar mengelilingi garis sumbu putar yang dinyatakan. Pahat tetap tegak. Versi sebelumnya menggambar pahat yang berayun mengelilingi ujungnya sendiri. Ini hanya perubahan tampilan: tidak ada pemeriksaan yang membacanya. Benda kerja hasil penelusuran, yang ditampilkan pemutaran ulang sebagai pengganti kotak benda kerja polos, juga ikut berputar bersama benda kerja, sehingga kotak, komponen, dan benda kerja terpotong hasil penelusuran berada dalam satu kerangka, bukan benda kerja yang tetap di tempatnya sementara komponen berputar.

## Pemutaran ulang pada mesin dengan kepala miring (tilt-head)

Pada mesin dengan kepala miring yang salah satu sumbu putarnya membawa sumbu putar lainnya, post processor menulis, dan pemeriksaan jarak gerak menilai, sudut sendi (sumbu mesin) yang dihitung oleh rantai kemiringan. Pemutaran ulang simulasi membaca hasil perhitungan yang sama: pita sumbu putar dan waktu tiap segmen gerak memakai sudut sendi, dan pembacaan pada kontrol pemutaran menyatakan sudut tersebut, bukan huruf A dan B dari aliran program. Mesin tanpa rantai kemiringan tidak berubah. Ini hanya untuk tampilan dan perkiraan waktu; word yang ditulis oleh post tidak berubah.

<a id="index-swing"></a>

## Ayunan saat indeks

Sebelum sumbu putar yang memutar benda kerja (meja A atau B) melakukan indeks, post processor menarik pahat ke Z aman mesin. Gerbang pemeriksaan post kemudian memeriksa bahwa ujung pahat pada ketinggian itu berada di luar radius yang disapu di sekeliling garis sumbu putar oleh benda kerja, komponen, dan pencekam benda kerja yang ikut berputar bersama sumbu putar, dengan margin 5 mm. Jarak aman yang terlalu kecil membuat post ditolak dengan pesan yang menyebutkan namanya.

- Pemeriksaan ini memerlukan `nose_to_axis` milik sumbu putar (jarak dari hidung spindel ke garis tengah pada Z aman) di file mesin. Nilai yang tidak dinyatakan atau tidak valid menyebabkan penolakan, karena gerbang pemeriksaan tidak dapat menunjukkan bahwa putaran tersebut bebas.
- Sapuan diukur dari titik pivot setting benda kerja: sebuah titik pada garis sumbu putar (untuk dua sumbu putar yang memutar benda kerja, titik tempat kedua garisnya bertemu). Setting benda kerja menyatakan letak titik nol WCS-nya terhadap pivot tersebut: titik nol WCS dikurangi pivot, dalam mm sepanjang sumbu dokumen. `[0, 0, 0]` menyatakan bahwa titik nol berada tepat pada pivot.
  - **Di halaman setting benda kerja.** Klik baris **Machine** pada setting benda kerja. Di bawah baris garis tengah sumbu putar, **WCS origin from the rotary pivot** menampilkan `not stated` sampai setting benda kerja menyatakan nilainya. Centang **This setup states its WCS origin from the rotary pivot**: nilainya dimulai pada X 0, Y 0, Z 0 (titik nol pada pivot), dan halaman memberitahukan hal itu. Ketik X, Y, atau Z lain di kolom isian, dalam satuan dokumen. Setiap perubahan adalah satu langkah undo, dan menghapus centang akan menghapus nilainya. Kolom isian menolak teks yang bukan bilangan berhingga, serta nilai yang melewati 100000 mm, dan menyebutkan alasannya; nilainya tetap seperti semula.
  - **Melalui MCP.** `set_setup_wcs_from_pivot` menerima `[x, y, z]`, dan `null` menghapus nilainya. Koordinat yang tidak berhingga atau melewati 100000 mm, dan pemanggilan yang tidak mengubah apa pun, ditolak. `get_rotary_stack` membaca kembali nilai tersebut sebagai `stated_wcs_from_pivot`.

  Pemeriksaan benda kerja yang tersapu putaran terhadap muka pemasangan dan fixture tetap (di bawah) memakai pivot yang sama. Post processor menolak setting benda kerja yang tidak menyatakan apa pun (`rotary pivot not stated`): pembacaan terhadap titik nol WCS dapat terlalu tinggi atau terlalu rendah bila titik nol kerja berada di bagian atas benda kerja atau pada sebuah pelat.
- Pemeriksaan ini menilai garis sumbu putar yang mendatar (A mengelilingi X, B mengelilingi Y). Garis yang vertikal (C) mempertahankan setiap ketinggian. Garis yang miring ditolak dengan pesan yang menyebutkan namanya.
- Pemeriksaan ini tidak berlaku untuk sumbu putar yang membawa kepala mesin (kepala miring, tilt-head).

Gerbang pemeriksaan juga memeriksa benda kerja yang tersapu putaran terhadap muka pemasangan sumbu putar dan fixture tetap. `axis_to_table` pada mesin menyatakan jarak dari garis tengah sumbu putar ke muka pemasangannya. Tabrakan membuat post ditolak. Tinggi muka pemasangan yang tidak dinyatakan, atau bagian baja tetap yang tidak dapat dinilai oleh pemeriksaan radius, menghasilkan "not judged" (tidak dinilai) yang menyebutkan namanya. Periksa sendiri jarak bebas tersebut; "not judged" bukan pernyataan lulus keselamatan.

## Ditolak atau hanya diperingatkan

| Kondisi | Hasil |
|---|---|
| Kemiringan pada mesin tanpa sumbu putar yang dapat memiringkan | Ditolak oleh pemeriksaan mesin dan post processor |
| Sudut sumbu putar di luar jarak gerak mesin | Ditolak |
| Kemiringan di luar mode indeks atau simultan yang didukung oleh post processor yang dipilih | Ditolak oleh post processor; peringatan yang ikut dihitung memblokir post |
| Jarak aman ayunan saat indeks terlalu kecil, atau `nose_to_axis` tidak dinyatakan | Ditolak dengan pesan yang menyebutkan namanya |
| Shank atau pemegang pahat masuk ke dalam komponen atau benda kerja | Peringatan yang memblokir post |
| Simulasi benda kerja dari program dengan pose miring | "Not judged" (tidak dinilai), dengan menyebutkan namanya: mesin komputasi kolom tidak dapat menilai pahat yang miring, sehingga tidak ada klaim lulus |
| Benda kerja yang tersapu putaran terhadap muka pemasangan yang dinyatakan atau fixture tetap yang dapat dinilai oleh gerbang pemeriksaan | Tabrakan membuat post ditolak; geometri yang tidak diketahui menghasilkan "not judged" (tidak dinilai) |
| Bodi spindel yang dinyatakan terhadap geometri fixture | Tabrakan yang terdeteksi memblokir post |
| Spindel atau seluruh bodi mesin terhadap komponen dan benda kerja | Tidak diperiksa oleh pemeriksaan spindel terhadap fixture |

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
