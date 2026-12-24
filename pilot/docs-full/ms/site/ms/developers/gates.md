+++
title = "Get ujian"
description = "Tiga peringkat get, dijalankan secara setempat dengan cargo xtask gate."
weight = 3
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Ujian dijalankan secara setempat, pada mana-mana OS, melalui satu perintah daripada crate `xtask/` dalam ruang kerja: `cargo xtask gate <tier>`. Terdapat tiga peringkat, jadi sesuatu perubahan tidak sekali-kali tertahan oleh ujian tidak berkaitan yang memakan masa berjam-jam. Satu lorong ringan yang berasingan digunakan untuk semakan.

| Peringkat | Bila | Apa yang dijalankan | Sasaran |
|---|---|---|---|
| `quick` | setiap perubahan | hanya binari ujian dan fungsi ujian yang disentuh oleh diff, dalam mod nyahpepijat | 5 minit atau kurang |
| `batch` | sebelum sekumpulan commit | setiap set ujian nyahpepijat kecuali yang perlahan, set ujian UI, dan clippy | 20 minit atau kurang |
| `release` | semasa penyediaan keluaran | semuanya, termasuk lorong berat yang diabaikan yang dijalankan dalam mod release | selama mana yang diperlukan |

`cargo xtask gate light` menjalankan kembar ringan bagi ujian berat (data ujian yang lebih kecil atau set yang dikurangkan) dalam mod release, pada masa semakan dan penggabungan.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Log disimpan ke `gate-logs/<tier>-<timestamp>/`. Skrip `scripts/gate.ps1` (PowerShell) dan `scripts/gate.sh` (bash) ialah pembalut nipis yang memajukan panggilan kepada `cargo xtask gate`. Perintah `cargo xtask gate` itu sendiri adalah sama pada Windows, macOS dan Linux.

## Uji perubahan, bukan semuanya

Sesuatu pembaikan dibuktikan oleh ujian yang mengesahkannya, dijalankan satu demi satu. Satu set ujian penuh dijalankan hanya apabila perubahan menyentuh perkara yang diliputi oleh set itu; pengepala setiap set menamakan modul yang diliputinya (peta getnya), dan `quick` memilih set daripada peta tersebut.

## Tempat ujian disimpan

- `crates/app/tests/`: ujian app dan perintah, dengan data ujian kongsi dalam `tests/common/`.
- `crates/ui/tests/`: ujian UI yang memulakan app sebenar; jalankannya dengan direktori kerja `crates/ui`.
- Setiap crate yang lain membawa ujiannya sendiri. Output rujukan (golden) bagi laluan mata alat pemotong dan G-code disimpan di bawah `tests/golden/`.
- Ujian yang mengambil masa lebih daripada kira-kira seminit dalam mod nyahpepijat ditandakan `#[ignore]` dengan lorong beratnya dinamakan, dan dijalankan dalam peringkat release.
- Petikan piksel UI dijalankan hanya dalam peringkat release. Pull request tidak sekali-kali mengubah PNG petikan; ujian struktur mengesahkan perkara yang dijaga oleh setiap petikan, dalam bentuk teks yang sah pada setiap OS.

## GitHub Actions

Minit Actions dihadkan mengikut belanjawan, dan pull request tidak memulakan sebarang larian dengan sendirinya. Setiap push ke `main` menjalankan peringkat batch pada runner yang dihoskan sendiri (`post-merge.yml`). `release.yml` membina dan menerbitkan satu keluaran (dan laman ini) daripada tag `vX.Y.0`. Larian biasa yang dimulakan secara manual pada sesuatu cabang membuat binaan sebagai semakan dan tidak menerbitkan apa-apa; larian yang dimulakan secara manual pada tag `vX.Y.0` akan menerbitkan, seperti yang dilakukan oleh peringkat tag `cut.yml`. Larian `site_only` daripada cabang `site/*` menggunakan (deploy) laman tanpa keluaran. Aliran kerja penyediaan keluaran (`cut.yml`) dan pelari ujian pull request (`pr-test.yml`) dimulakan secara manual dan menggunakan runner yang dihoskan sendiri.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
