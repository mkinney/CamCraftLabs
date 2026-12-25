+++
title = "Berbilang paksi"
description = "Kerja berbilang paksi berindeks dan serentak: apa yang dilakukan oleh CamCraft bagi setiap jenis, cara menyediakannya, dan apa yang diperiksa."
sort_by = "weight"
weight = 5
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Pemesinan berbilang paksi menambah paksi putar kepada tiga paksi linear. Bahagian ini merangkumi empat jenis kerja berbilang paksi, apa yang dilakukan oleh CamCraft bagi setiap satu, apa yang anda sediakan, dan apa yang diperiksanya sebelum atur cara dipascaproses. Ia menerangkan perisian CamCraft pada `main` dan menyatakan dengan jelas di mana sesuatu ciri belum wujud.

| Jenis | Paksi putar | Nama yang digunakan CamCraft | Halaman |
|---|---|---|---|
| 4 paksi berindeks (3+1) | Satu paksi putar berpusing ke sudut tetap, kemudian pemotongan 3 paksi | Satah condong (3+2) dengan sudut A sahaja | [Kerja berindeks](@/guide/multi-axis/indexed.md) |
| 5 paksi berindeks (3+2) | Dua paksi putar menahan orientasi tetap, kemudian pemotongan 3 paksi | Satah condong (3+2) dengan A dan B | [Kerja berindeks](@/guide/multi-axis/indexed.md) |
| 4 paksi berterusan | Satu paksi putar berpusing semasa pemotongan | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 paksi berterusan](@/guide/multi-axis/continuous-4-axis.md) |
| 5 paksi serentak | Semua paksi bergerak bersama | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 paksi serentak](@/guide/multi-axis/simultaneous-5-axis.md) |

Baca dahulu [Mesin, kinematik dan TCP](@/guide/multi-axis/machines-and-tcp.md): fail mesin yang anda pasang menentukan apa yang dibenarkan, dan pascapemproses yang anda pilih menentukan sama ada gerakan condong dapat dipascaproses atau tidak dapat sama sekali. Senarai [pemeriksaan](@/guide/multi-axis/checks.md) menyatakan apa yang ditolak dan apa yang hanya diberi amaran.

## Mesin yang dibekalkan dengan paksi putar

Daripada fail mesin dalam `assets/machines/`, enam menyatakan paksi putar. Setiap mesin lain yang dibekalkan ialah mesin 3 paksi (atau mesin larik).

| Fail mesin | Paksi putar | Catatan |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + meja putar) | A mengelilingi X, jarak gerakan dari -360000 hingga 360000 darjah, tiada `nose_to_axis` | Meja A. Dipadankan dengan `doosan-dnm.cps`. Katalog tidak memberikan angka nose-to-axis (hujung pengumpar ke paksi), maka setiap operasi menolak sehingga persediaan menyatakan angkanya sendiri (`SetSetupNoseToAxis`). Mesin 3 paksi biasa ialah `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A mengelilingi X, tiada had gerakan A dinyatakan, `nose_to_axis` 10.6 inci | Meja A. Dipadankan dengan `tormach.cps`, yang mengindeks A dan menghasilkan dalam output pascapemprosesan gerakan A yang berpusing di dalam sesuatu operasi (`G93`). Fail itu menyatakan kadar A sebanyak 360 darjah seminit. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A mengelilingi X (`table_rh`), tiada had gerakan A dinyatakan, `nose_to_axis` 457.6 mm | Meja A. Dipadankan dengan `haas.cps`, yang mengindeks A dan menghasilkan dalam output pascapemprosesan gerakan A yang berpusing di dalam sesuatu operasi (`G93`). Fail itu menyatakan kadar A sebanyak 4500 darjah seminit. Mesin 3 paksi biasa ialah `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 paksi kepala condong) | A mengelilingi X dan B mengelilingi Y, setiap satu -120 hingga 120 darjah, membawa kepala mesin | Condong jenis kepala-kepala (head-head). Mesin 5 paksi dalam set ini. |
| `ac-trunnion-mach4.mch` (5 paksi trunnion AC (Mach4, contoh)) | A mengelilingi X, -120 hingga 30 darjah, membawa C mengelilingi Z, -720 hingga 720 darjah | Trunnion jenis meja-meja untuk `mach4.cps`, tanpa kawalan hujung mata alat. Ini hanya contoh: setiap nombor direka-reka, maka gantikan jarak gerakan, pangsi A dan ofset C dengan nilai yang diukur pada mesin anda. |
| `millturn.mch` (5 paksi pelbagai tugas) | C mengelilingi Z, -360 hingga 360 darjah | Gabungan larik dan kisar (alat bermotor); paksi C tidak mencondongkan apa-apa. |

Untuk menambah paksi putar pada fail mesin anda sendiri, ikuti [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): nyatakan bahagian putar dengan arah `axis`nya, `travel`nya dalam darjah, dan (bagi meja yang memusingkan bahan kerja) `nose_to_axis`nya.

## Halaman berkaitan

- Satu kerja berindeks yang lengkap pada Tormach 770MX dan microARC 4, daripada model hingga atur cara yang dipascaproses, terdapat dalam [Bahagian 4 paksi pertama anda](@/guide/getting-started/first-4axis-part.md).
- Satu kerja berterusan pada mesin yang sama, daripada model hingga atur cara yang dipascaproses dan satu pemotongan udara, terdapat dalam [Atur cara 4 paksi berterusan pertama anda](@/guide/getting-started/first-continuous-4axis-part.md).
- Rujukan bagi setiap operasi untuk operasi berbilang paksi terdapat dalam [Operasi berbilang paksi](@/guide/multi-axis/operations-multiaxis.md).
- Maksud setiap jenis mesin bagi persediaan dan operasi diterangkan dalam [Jenis mesin](@/guide/check-and-post/machines.md).
- Jika pascapemprosesan ditolak, lihat [Membaca penolakan](@/guide/reference/refusals.md).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
