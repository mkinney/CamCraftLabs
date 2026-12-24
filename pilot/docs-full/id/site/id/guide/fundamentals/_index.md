+++
title = "Dasar-dasar CAM"
description = "Tantangan inti pemesinan di balik program yang baik, dan apa yang dilakukan CamCraft untuk masing-masing."
sort_by = "weight"
weight = 8
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Lintasan pahat hanya sebaik keputusan pemesinan di baliknya. Halaman-halaman ini menjelaskan tantangan yang dihadapi setiap pekerjaan CAM, dalam istilah pemesinan umum, lalu menyatakan dengan jelas apa yang dilakukan CamCraft untuk masing-masing: pengaturan mana yang menanganinya, apa yang diperiksa oleh gerbang pemeriksaan program, dan apa yang menjadi tanggung jawab Anda di mesin.

Prinsip-prinsipnya adalah pengetahuan pemesinan umum: rumus standar dan kebiasaan yang diwariskan di bengkel. Ini bukan tabel kecepatan pemakanan dan putaran spindel. CamCraft tidak mengetahui mesin Anda, lot bahan Anda, atau fixture Anda, jadi bila sebuah halaman mengatakan "periksa", pemeriksaan itu adalah tanggung jawab Anda. Bila CamCraft tidak memiliki fitur untuk suatu hal, halaman tersebut mengatakannya.

1. [Kecepatan pemakanan dan putaran spindel](@/guide/fundamentals/feeds-and-speeds.md)
2. [Pemilihan pahat dan jangkauan](@/guide/fundamentals/tool-selection.md)
3. [Strategi lintasan pahat](@/guide/fundamentals/toolpath-strategy.md)
4. [Kekakuan, chatter, dan defleksi](@/guide/fundamentals/rigidity.md)
5. [Pembuangan geram dan cairan pendingin](@/guide/fundamentals/chips-and-coolant.md)
6. [Kehalusan permukaan dan toleransi](@/guide/fundamentals/surface-finish.md)
7. [Uji coba program](@/guide/fundamentals/proving-out.md)
8. [Kekhasan post dan mesin](@/guide/fundamentals/post-and-machine.md)

## Halaman panduan terkait

Topik-topik ini memiliki halaman tersendiri. Halaman dasar-dasar merangkumnya dan menautkan ke sana alih-alih mengulanginya:

- [Urutan operasi](@/guide/check-and-post/order-of-operations.md)
- [Pencekam benda kerja dan fixture](@/guide/set-up/workholding.md)
- [Jenis mesin](@/guide/check-and-post/machines.md)
- [Operasi multi-sumbu](@/guide/multi-axis/operations-multiaxis.md)
- [Satuan dan koordinat](@/guide/reference/units-and-coordinates.md)
- [Alur kerja umum](@/guide/getting-started/workflows.md)
- [Pemecahan masalah](@/guide/reference/troubleshooting.md)
- [Glosarium](@/guide/reference/glossary.md)
- [Operasi](@/guide/operations/_index.md), [Setting benda kerja](@/guide/set-up/setups.md), [Posting](@/guide/check-and-post/posting.md), dan [Membaca penolakan](@/guide/reference/refusals.md)

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
