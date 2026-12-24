+++
title = "Keluaran"
description = "Versi, isu, pull request dan penyediaan keluaran."
weight = 4
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Versi

Versi mengikut pemversian semantik, yang diperoleh daripada commit dalam julat penyediaan keluaran (Conventional Commits: `feat:`, `fix:`, `docs:` dan sebagainya). Julat itu bermula dari tag sebelumnya hingga titik pisah, serta pembaikan yang disalin ke dalam penyediaan keluaran:

| Commit dalam julat penyediaan keluaran | Keluaran |
|---|---|
| perubahan yang memecahkan keserasian (`feat!:`, `fix!:` atau pengaki `BREAKING CHANGE:`) | major (minor selagi nombor major ialah 0) |
| mana-mana `feat` | minor |
| hanya `fix`, `perf` atau `refactor` | tiada keluaran tersendiri; disertakan dalam keluaran minor seterusnya |
| hanya `docs`, `test`, `ci`, `build` atau `chore` | tiada keluaran |

Hanya keluaran minor dan major dibuat, sebagai tag `vX.Y.0`.

## Daripada isu ke main

Kerja dijejaki sebagai isu GitHub, dipilih mengikut keutamaan dari `P1` hingga `P9`, yang lebih rendah didahulukan (`P1` output yang tidak selamat atau salah, ranap atau kehilangan data; `P2` `main` yang rosak atau regresi tanpa jalan penyelesaian sementara; `P3` tingkah laku yang salah dengan jalan penyelesaian sementara; `P4` hingga `P9` kerja yang dirancang, penambahbaikan, kekemasan dan idea untuk kemudian), dan diberi pemberat mengikut usaha (`effort:low` hingga `effort:max`).

1. **Tuntut** isu itu dengan komen sebelum menulis kod.
2. **Buat cabang** daripada `main` yang terkini (`issue/<N>-<short-name>`).
3. **Baiki** isu itu dengan ujian yang mengesahkan perubahan tersebut, dan rekodkan sebarang keputusan yang diambil dalam `docs/decisions/<N>-<slug>.md`.
4. **Lalukan get** padanya dengan `cargo xtask gate quick`.
5. **Buka pull request draf** yang menyatakan perkara yang berubah, cara ia diuji, perkara yang tidak diuji, satu baris `Changelog:`, dan diakhiri dengan `Fixes #N` (atau `Refs #N` untuk kerja separa).
6. PR ditandakan sedia sebaik sahaja get-getnya lulus, kemudian **disemak** oleh penyemak yang tidak menulisnya. `main` dilindungi: setiap perubahan sampai kepadanya melalui pull request, dengan commit gabungan sahaja.

PR `fix`, `perf`, `refactor` atau `feat` digabungkan sebaik sahaja semakannya bersih, termasuk PR yang memecahkan keserasian. Sesetengah perubahan juga menunggu penyelenggara, seperti perubahan yang melonggarkan peraturan untuk ejen, dan sesetengah pull request daripada pihak luar.

## Penyediaan keluaran

Penyediaan keluaran berjalan mengikut urutan: pisah, get, tag, gabung semula. `main` terus menerima gabungan sementara proses itu berjalan.

1. **Senarai penyediaan keluaran.** Penyelenggara memutuskan isu terbuka dan pull request yang disertakan dalam penyediaan keluaran. Setiap pull request tersenarai yang ditunggu oleh penyediaan keluaran, termasuk yang memecahkan keserasian, digabungkan ke dalam `main` terlebih dahulu.
2. **Titik pisah.** Cabang `release/vX.Y.0` bermula pada satu commit daripada `main`. Cabang itu menerima commit keluaran dan salinan pembaikan untuk penyediaan keluaran. Commit keluaran: `cargo xtask decisions --version X.Y.0` mengumpulkan fail keputusan ke dalam `RECOMMENDED.md`; nota keluaran, baris `CHANGELOG.md`, manifes penyumbang dan petikan rujukan (golden) ditulis; kemudian `cargo xtask release --version X.Y.0 --no-tag --skip-gate` membuat commit bagi kenaikan versi. Pembaikan yang diperlukan oleh penyediaan keluaran digabungkan ke dalam `main` terlebih dahulu dan disalin dengan `git cherry-pick -x`.
3. **Get keluaran.** Aliran kerja `cut.yml`, peringkat `gate`, menjalankan peringkat get release pada cabang keluaran di runner yang dihoskan sendiri.
4. **PR keluaran** `chore(release): X.Y.0`, daripada cawangan keluaran ke dalam `main`. Ia disemak sebelum tag dibuat dan ditahan sehingga tag itu wujud.
5. **Tag.** `cut.yml`, peringkat `tag`, meletakkan tag `vX.Y.0` pada hujung cawangan keluaran yang telah lulus semakan get dan tag `split/vX.Y.0` pada titik pisah, lalu memulakan `release.yml`. Aliran kerja itu membina pakej keluaran, menerbitkan keluaran GitHub bersama asetnya, serta membina dan menerbitkan laman ini daripada pepohon bertag yang sama.
6. **Gabung semula.** Selepas tag dibuat, pull request keluaran digabungkan ke dalam `main` dengan merge commit.

Setiap keluaran menulis ganti laman ini, jadi laman ini sentiasa mendokumenkan keluaran terkini; versi lama kekal di [halaman keluaran](https://github.com/NeoTech/Camcraft/releases).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
