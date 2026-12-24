+++
title = "FAQ"
description = "Jawaban singkat dan tempat mencari bantuan."
weight = 7
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## CamCraft tidak mau berjalan di Windows, atau PC saya macet. Apa yang harus saya coba?

Mulailah dari [Pemecahan masalah Windows](@/guide/reference/windows-troubleshooting.md). Halaman itu menjelaskan opsi backend grafis, pemeriksaan untuk PC yang macet, dan apa yang perlu disertakan dalam laporan masalah. Jika CamCraft menampilkan pesan penolakan, cari pesan tersebut di [Pemecahan masalah](@/guide/reference/troubleshooting.md).

## Program hasil post saya tampak salah di penampil G-code daring

Pertama, bandingkan program dengan tampilan lintasan pahat di CamCraft. Jika tampilan lintasan pahat sudah benar, periksa pengaturan penampil Anda sebelum melaporkan bug post:

- **Mode bubut atau diameter**: matikan mode bubut/diameter untuk program frais (misalnya, **Diameter Mode (Lathe)** di NC Viewer membagi dua nilai X dan mendistorsi busur).
- **Satuan**: samakan satuan penampil (`mm` atau `inch`) dengan keluaran post Anda.
- **Mode pusat busur**: samakan `G90.1` (absolut) atau `G91.1` (inkremental) dengan yang dikeluarkan post.

Jika program masih tampak salah setelah pengaturan tersebut diperiksa, sertakan nama post, berkas proyek, dan G-code hasil post dalam laporan bug Anda.

<a id="support-camcraft"></a>

## Dukung CamCraft

Dukung CamCraft melalui [GitHub Sponsors](https://github.com/sponsors/NeoTech) atau berikan [donasi di Ko-fi](https://ko-fi.com/camcraft).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
