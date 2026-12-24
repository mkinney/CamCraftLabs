+++
title = "Mesin, kinematika, dan TCP"
description = "Mesin meja-meja, kepala-kepala, dan tilt-head, limit sumbu mana yang berlaku, dan apa yang dilakukan setiap post terhadap gerakan miring."
weight = 1
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Apa yang diberitahukan file mesin kepada CamCraft

Pohon `parts` pada file mesin menyatakan setiap sumbu sesuai urutan geraknya. Komponen putar membawa arah `axis` (garis yang menjadi pusat putarannya), `travel` dalam derajat, dan komponen di bawahnya. Ada tiga hal yang mengikuti dari sini:

- **Apakah mesin memiringkan pahat?** CamCraft menjawabnya secara geometris. Mesin dapat memiringkan jika ada sumbu putar yang menyatakan arah yang bukan kolom Z. Meja C (sumbu searah Z) tidak memiringkan apa pun. Sumbu putar tanpa arah yang dinyatakan dianggap tidak memiringkan apa pun: kemampuan harus dinyatakan, tidak pernah diasumsikan.
- **Apakah sumbu putar memutar benda kerja atau pahat?** Sumbu putar dengan kepala di bawahnya dalam pohon memutar pahat; yang tanpa kepala memutar benda kerja. [Pemeriksaan ayunan indeks](@/guide/multi-axis/checks.md) hanya berlaku untuk sumbu putar yang memutar benda kerja.
- **Limit mana yang berlaku?** Jarak gerak setiap sumbu putar dinilai per gerakan, dan sumbu linear dinilai terhadap langkah geraknya masing-masing.

## Mesin meja, kepala, dan tilt-head

- **Meja-meja atau hanya meja (trunnion atau meja sumbu ke-4).** Sumbu putar memutar benda kerja. `doosan-dnm.mch`, `tormach-770mx-microarc4.mch`, dan `haas-vf2-hrt210.mch` yang disertakan masing-masing memiliki satu meja A yang berputar mengelilingi X. Contoh trunnion `ac-trunnion-mach4.mch` memiliki A yang berputar mengelilingi X yang membawa piringan C; angka-angkanya rekaan. Komponen berada di atas sumbu putar, sehingga titik nol benda kerja harus terletak pada garis sumbu putar tersebut (lihat [Pekerjaan berindeks](@/guide/multi-axis/indexed.md)).
- **Kepala-kepala atau tilt-head.** Sumbu putar membawa spindel, sehingga komponen tetap diam. `tilthead.mch` termasuk jenis ini: A mengelilingi X, lalu B mengelilingi Y, lalu kepala, masing-masing dibatasi pada -120..120 derajat.
- **Mill-turn (pahat berputar bertenaga).** `millturn.mch` memiliki sumbu C yang berputar mengelilingi Z. Ini adalah sumbu putar spindel untuk pekerjaan pahat bertenaga dan pekerjaan putar, bukan kemiringan.

Mengapa ini penting:

- **Jangkauan.** Pemeriksaan mesin menilai sudut putar hasil perhitungan terhadap jarak geraknya dan gerakan linear terhadap langkah geraknya.
- **Limit mana yang berlaku.** Mesin yang satu-satunya sumbu putarnya mengelilingi X dinilai melalui sumbu pahat: pose yang dinyatakan seperti A0 B180 dibaca sebagai A180 pada mesin itu. Untuk rantai A-mengelilingi-X dan B-mengelilingi-Y yang didukung, CamCraft menyelesaikan sudut sendi (sumbu mesin) sesuai urutan yang dinyatakan file mesin. Post, pemeriksaan jarak gerak, dan pemutaran ulang memakai solusi yang sama itu.
- **Singularitas dan pergantian cabang.** Solver A/B yang didukung mempertahankan keadaan sendi (sumbu mesin) sebelumnya dan menolak gerakan pemotongan yang memerlukan pembalikan cabang. Ini bukan model dinamika sumbu putar dari setiap kontrol. Buktikan program dalam simulasi kontrol dan periksa limit mesin yang sebenarnya.

## TCP, RTCP, dan tanpa TCP

TCP (juga disebut RTCP atau TCPM) adalah mode kontrol yang titik terprogramnya adalah ujung pahat, dan kontrol menggerakkan sumbu linear agar ujung tersebut tetap pada jalur saat sumbu putar berputar. Tanpa mode ini, program harus memuat gerakan linear kompensasinya. `tormach.cps` dan `haas.cps` menghitung gerakan itu untuk meja A yang berputar pada X. `mach4.cps` mendukung pekerjaan trunnion AC berindeks; post ini menolak gerakan putar simultan.

Post membaca `machine.rtcp` dari file mesin (true bila ada sumbu putar yang menyatakan arah di luar Z) dan melakukan hal berikut:

| Post | Gerakan miring |
|---|---|
| `fanuc.cps` | Jika `machine.rtcp` bernilai true, mengaktifkan `G43.4 H<tool>` sekali per pahat dan menulis word sumbu putar secara modal. Menolak (peringatan yang dihitung, post diblokir) kemiringan pada mesin tanpa sumbu putar yang dapat memiringkan, huruf yang tidak memiliki sumbu putar menurut mesin, kemiringan di dalam grup siklus tetap (canned cycle), dan satu-satunya sumbu putar yang dinyatakan searah -X. |
| `doosan-dnm.cps` | Jalur `G43.4` yang sama bila `machine.rtcp` bernilai true. Bila false, jalur tanpa TCP hanya mengindeks meja A: jalur ini memerlukan kode klem dan lepas klem sumbu putar yang dideklarasikan oleh mesin atau opsi post, dan menolak word B atau C. |
| `tormach.cps` | Tanpa TCP. Meja A yang berputar pada X diindeks di antara operasi; A yang berputar di dalam operasi ditulis dalam `G93` dengan gerakan X Y Z yang dihitung oleh post. Lihat [Pekerjaan berindeks](@/guide/multi-axis/indexed.md) dan [4-sumbu kontinu](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Tanpa TCP. Meja A yang berputar pada X diindeks di antara operasi; A yang berputar di dalam operasi ditulis dalam `G93` dengan gerakan X Y Z yang dihitung oleh post; kemiringan lainnya ditolak. Lihat [Pekerjaan berindeks](@/guide/multi-axis/indexed.md) dan [4-sumbu kontinu](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Tanpa TCP. Mengindeks trunnion meja-meja AC dengan data pivot hasil pengukuran. Menolak gerakan putar simultan. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Menolak setiap gerakan miring: post ini tidak memiliki output RTCP. |
| `carvera.cps` | Menolak setiap gerakan miring: post ini 3-sumbu. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Post bubut; `fanuc-lathe.cps` menangani bagian program yang memakai pahat bertenaga dengan sumbu C, dan menolak word A/B. |

Kemiringan yang ditolak adalah peringatan yang dihitung dan memblokir post, sehingga tidak dapat lolos ke dalam file secara diam-diam.

### Bila kontrol Anda tidak memiliki TCP

Gunakan post yang mendukung konfigurasi mesin yang sebenarnya. Tanpa TCP, `tormach.cps` dan `haas.cps` mendukung pekerjaan A-pada-X kontinu, sedangkan `mach4.cps` hanya mendukung pekerjaan AC berindeks. Jangan memperluas mode tersebut ke susunan sumbu putar lain.

Pada jalur tanpa TCP di `doosan-dnm.cps`, indeks pertama ditulis secara eksplisit meskipun nilainya A0, termasuk setelah pergantian pahat. Post memerlukan kode klem dan lepas klem sumbu putar yang dideklarasikan. Periksa persyaratan post yang dipilih sebelum menggunakan outputnya.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
