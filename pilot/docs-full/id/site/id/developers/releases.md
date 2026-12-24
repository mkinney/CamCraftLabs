+++
title = "Rilis"
description = "Versi, issue, pull request, dan pembuatan rilis."
weight = 4
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Versi

Versi mengikuti semantic versioning, yang diturunkan dari commit dalam rentang rilis (Conventional Commits: `feat:`, `fix:`, `docs:`, dan seterusnya). Rentang itu berjalan dari tag sebelumnya sampai titik pemisahan, ditambah perbaikan yang disalin ke dalam rilis tersebut:

| Commit dalam rentang rilis | Rilis |
|---|---|
| perubahan yang merusak kompatibilitas (`feat!:`, `fix!:`, atau footer `BREAKING CHANGE:`) | mayor (minor selama nomor mayor masih 0) |
| ada `feat` apa pun | minor |
| hanya `fix`, `perf`, atau `refactor` | tidak ada rilis tersendiri; disertakan dalam rilis minor berikutnya |
| hanya `docs`, `test`, `ci`, `build`, atau `chore` | tidak ada rilis |

Hanya rilis minor dan mayor yang dibuat, sebagai tag `vX.Y.0`.

## Dari issue ke main

Pekerjaan dilacak sebagai issue GitHub, dipilih menurut prioritas dari `P1` sampai `P9`, angka lebih kecil didahulukan (`P1` keluaran yang tidak aman atau salah, crash, atau kehilangan data; `P2` `main` yang rusak atau regresi tanpa solusi sementara; `P3` perilaku salah yang ada solusi sementaranya; `P4` sampai `P9` pekerjaan terencana, peningkatan, pemolesan, dan ide untuk nanti), serta diberi bobot menurut besarnya usaha (`effort:low` sampai `effort:max`).

1. **Klaim** issue dengan sebuah komentar sebelum menulis kode.
2. **Buat branch** dari `main` terbaru (`issue/<N>-<short-name>`).
3. **Perbaiki** issue itu disertai pengujian yang mengunci perubahannya, dan catat setiap keputusan yang diambil di `docs/decisions/<N>-<slug>.md`.
4. **Loloskan gerbang** dengan `cargo xtask gate quick`.
5. **Buka draft pull request** yang menyatakan apa yang berubah, bagaimana pengujiannya, apa yang tidak diuji, sebuah baris `Changelog:`, dan diakhiri `Fixes #N` (atau `Refs #N` untuk pekerjaan sebagian).
6. PR ditandai siap setelah gerbangnya lolos, lalu **ditinjau** oleh peninjau yang tidak menulisnya. `main` dilindungi: setiap perubahan masuk ke sana melalui pull request, hanya dengan merge commit.

PR `fix`, `perf`, `refactor`, atau `feat` di-merge setelah peninjauannya bersih, termasuk yang merusak kompatibilitas. Beberapa perubahan juga menunggu maintainer, misalnya yang melonggarkan aturan bagi para agen, begitu pula beberapa pull request dari luar.

## Pembuatan rilis

Pembuatan rilis berjalan dengan urutan: pemisahan, gerbang, tag, merge balik. `main` terus menerima merge selama proses itu berjalan.

1. **Daftar rilis.** Maintainer memutuskan issue dan pull request terbuka mana yang disertakan dalam rilis. Setiap pull request dalam daftar yang ditunggu oleh rilis, termasuk yang merusak kompatibilitas, di-merge ke `main` terlebih dahulu.
2. **Titik pemisahan.** Branch `release/vX.Y.0` dimulai pada satu commit dari `main`. Branch ini menerima commit rilis dan salinan perbaikan untuk rilis. Commit rilisnya: `cargo xtask decisions --version X.Y.0` mengumpulkan file keputusan ke dalam `RECOMMENDED.md`; catatan rilis, baris `CHANGELOG.md`, manifes kontributor, dan golden snapshot ditulis; kemudian `cargo xtask release --version X.Y.0 --no-tag --skip-gate` melakukan commit kenaikan versi. Perbaikan yang diperlukan rilis di-merge ke `main` terlebih dahulu dan disalin dengan `git cherry-pick -x`.
3. **Gerbang rilis.** Workflow `cut.yml`, tahap `gate`, menjalankan tingkat gerbang release pada branch rilis di runner yang di-host sendiri.
4. **PR rilis** `chore(release): X.Y.0`, dari branch rilis ke `main`. PR ini ditinjau sebelum tag dibuat dan ditahan sampai tag tersebut ada.
5. **Tag.** `cut.yml`, tahap `tag`, memberi tag `vX.Y.0` pada ujung branch rilis yang sudah lolos gate dan tag `split/vX.Y.0` pada titik pemisahan, lalu memulai `release.yml`. Workflow tersebut membangun paket rilis, menerbitkan rilis GitHub beserta asetnya, serta membangun dan menerbitkan situs ini dari pohon sumber bertag yang sama.
6. **Gabungkan kembali.** Setelah tag dibuat, pull request rilis digabungkan ke `main` dengan merge commit.

Setiap rilis menimpa situs ini, sehingga situs selalu mendokumentasikan rilis terbaru; versi yang lebih lama tetap ada di [halaman rilis](https://github.com/NeoTech/Camcraft/releases).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
