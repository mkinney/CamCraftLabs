+++
title = "Multi-sumbu"
description = "Pekerjaan multi-sumbu terindeks dan simultan: apa yang dilakukan CamCraft untuk tiap jenis, cara menyiapkannya, dan apa yang diperiksa."
sort_by = "weight"
weight = 5
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Pemesinan multi-sumbu menambahkan sumbu putar pada tiga sumbu linear. Bagian ini membahas empat jenis pekerjaan multi-sumbu, apa yang dilakukan CamCraft untuk masing-masing, apa yang Anda siapkan, dan apa yang diperiksanya sebelum program di-post. Bagian ini menjelaskan program pada `main` dan menyatakan dengan jelas di mana suatu fitur belum ada.

| Jenis | Sumbu putar | Sebutannya di CamCraft | Halaman |
|---|---|---|---|
| 4 sumbu terindeks (3+1) | Satu sumbu putar berputar ke sudut tetap, lalu pemotongan 3 sumbu | Bidang miring (3+2) hanya dengan sudut A | [Pekerjaan terindeks](@/guide/multi-axis/indexed.md) |
| 5 sumbu terindeks (3+2) | Dua sumbu putar menahan orientasi tetap, lalu pemotongan 3 sumbu | Bidang miring (3+2) dengan A dan B | [Pekerjaan terindeks](@/guide/multi-axis/indexed.md) |
| 4 sumbu kontinu | Satu sumbu putar berputar sambil memotong | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 sumbu kontinu](@/guide/multi-axis/continuous-4-axis.md) |
| 5 sumbu simultan | Semua sumbu bergerak bersamaan | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 sumbu simultan](@/guide/multi-axis/simultaneous-5-axis.md) |

Baca dahulu [Mesin, kinematika, dan TCP](@/guide/multi-axis/machines-and-tcp.md): file mesin yang Anda pasang menentukan apa yang diizinkan, dan post yang Anda pilih menentukan apakah gerakan miring bisa di-post sama sekali. Daftar [pemeriksaan](@/guide/multi-axis/checks.md) menyatakan apa yang ditolak dan apa yang hanya diberi peringatan.

## Mesin yang disertakan dengan sumbu putar

Dari file mesin di `assets/machines/`, enam menyatakan sumbu putar. Setiap mesin lain yang disertakan adalah mesin 3 sumbu (atau mesin bubut).

| File mesin | Sumbu putar | Catatan |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + meja putar) | A berputar mengelilingi X, jarak gerak dari -360000 hingga 360000 derajat, tanpa `nose_to_axis` | Meja A. Berpasangan dengan `doosan-dnm.cps`. Katalog tidak memberikan angka jarak hidung spindel ke sumbu, sehingga setiap operasi menolak sampai setting benda kerja menyatakan nilainya sendiri (`SetSetupNoseToAxis`). Mesin 3 sumbu biasa adalah `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A berputar mengelilingi X, batas jarak gerak A tidak dinyatakan, `nose_to_axis` 10.6 inches | Meja A. Berpasangan dengan `tormach.cps`, yang mengindeks A dan mem-post A yang berputar di dalam operasi (`G93`). File ini menyatakan laju A sebesar 360 derajat per menit. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A berputar mengelilingi X (`table_rh`), batas jarak gerak A tidak dinyatakan, `nose_to_axis` 457.6 mm | Meja A. Berpasangan dengan `haas.cps`, yang mengindeks A dan mem-post A yang berputar di dalam operasi (`G93`). File ini menyatakan laju A sebesar 4500 derajat per menit. Mesin 3 sumbu biasa adalah `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 sumbu dengan head miring) | A berputar mengelilingi X dan B berputar mengelilingi Y, masing-masing -120 hingga 120 derajat, membawa head | Kemiringan head-head. Mesin 5 sumbu dalam kumpulan ini. |
| `ac-trunnion-mach4.mch` (5 sumbu trunnion AC (Mach4, contoh)) | A berputar mengelilingi X, -120 hingga 30 derajat, membawa C yang berputar mengelilingi Z, -720 hingga 720 derajat | Trunnion meja-meja untuk `mach4.cps`, tanpa kontrol ujung pahat. Sebuah contoh: setiap angka adalah rekaan, jadi gantilah jarak gerak, pivot A, dan pergeseran C dengan nilai hasil pengukuran pada mesin Anda. |
| `millturn.mch` (Multitugas 5 sumbu) | C berputar mengelilingi Z, -360 hingga 360 derajat | Mill-turn (pahat berputar bertenaga); sumbu C tidak memiringkan apa pun. |

Untuk menambahkan sumbu putar ke file mesin Anda sendiri, ikuti [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): nyatakan komponen putar beserta arah `axis`-nya, `travel`-nya dalam derajat, dan (untuk meja yang memutar benda kerja) `nose_to_axis`-nya.

## Halaman terkait

- Pekerjaan terindeks lengkap pada Tormach 770MX dan microARC 4, dari model hingga program hasil post, ada di [Komponen 4 sumbu pertama Anda](@/guide/getting-started/first-4axis-part.md).
- Pekerjaan kontinu pada mesin yang sama, dari model hingga program hasil post dan potong udara, ada di [Program 4 sumbu kontinu pertama Anda](@/guide/getting-started/first-continuous-4axis-part.md).
- Referensi per operasi untuk operasi multi-sumbu ada di [Operasi multi-sumbu](@/guide/multi-axis/operations-multiaxis.md).
- Arti setiap jenis mesin bagi setting benda kerja dan operasi ada di [Jenis mesin](@/guide/check-and-post/machines.md).
- Jika sebuah post ditolak, lihat [Membaca penolakan](@/guide/reference/refusals.md).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
