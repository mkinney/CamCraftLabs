+++
title = "Soalan lazim"
description = "Jawapan ringkas dan tempat mendapatkan bantuan."
weight = 7
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## CamCraft tidak mahu dimulakan pada Windows, atau PC saya tergantung. Apakah yang patut saya cuba?

Mulakan dengan [Penyelesaian masalah Windows](@/guide/reference/windows-troubleshooting.md). Ia menerangkan pilihan bahagian belakang grafik (graphics backend), pemeriksaan bagi PC yang tergantung, dan perkara yang perlu disertakan dalam laporan masalah. Jika CamCraft memaparkan mesej penolakan, carinya dalam [Penyelesaian masalah](@/guide/reference/troubleshooting.md).

## Atur cara saya yang telah dipascaproses kelihatan salah dalam pemapar G-code dalam talian

Bandingkan atur cara itu dengan paparan laluan mata alat dalam CamCraft terlebih dahulu. Jika paparan laluan mata alat kelihatan betul, periksa tetapan pemapar anda sebelum melaporkan pepijat pascapemproses:

- **Mod pelarik atau diameter**: matikan mod pelarik/diameter untuk atur cara pengisaran (contohnya, **Diameter Mode (Lathe)** dalam NC Viewer membahagi dua nilai X dan memesongkan lengkok).
- **Unit**: padankan unit pemapar (`mm` atau `inch`) dengan output pascapemproses anda.
- **Mod pusat lengkok**: padankan `G90.1` (mutlak) atau `G91.1` (tokokan) dengan apa yang dikeluarkan oleh pascapemproses.

Jika atur cara masih kelihatan salah selepas memeriksa tetapan tersebut, sertakan nama pascapemproses, fail projek dan G-code yang telah dipascaproses dalam laporan pepijat anda.

<a id="support-camcraft"></a>

## Sokong CamCraft

Sokong CamCraft melalui [GitHub Sponsors](https://github.com/sponsors/NeoTech) atau buat [derma di Ko-fi](https://ko-fi.com/camcraft).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
