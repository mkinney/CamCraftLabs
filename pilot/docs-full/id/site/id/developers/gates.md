+++
title = "Gerbang uji"
description = "Tiga tingkat gerbang, dijalankan secara lokal dengan cargo xtask gate."
weight = 3
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Pengujian dijalankan secara lokal, di OS apa pun, melalui satu perintah dari crate `xtask/` milik workspace: `cargo xtask gate <tier>`. Ada tiga tingkat, sehingga sebuah perubahan tidak pernah tertahan berjam-jam oleh pengujian yang tidak terkait. Sebuah jalur ringan tersendiri melayani peninjauan.

| Tingkat | Kapan | Apa yang dijalankan | Target |
|---|---|---|---|
| `quick` | setiap perubahan | hanya biner uji dan fungsi uji yang disentuh diff, dalam mode debug | 5 menit atau kurang |
| `batch` | sebelum sekumpulan commit | setiap rangkaian uji debug kecuali yang lambat, rangkaian uji UI, dan clippy | 20 menit atau kurang |
| `release` | saat pembuatan rilis | semuanya, termasuk jalur berat bertanda ignore yang dijalankan dalam mode release | selama yang diperlukan |

`cargo xtask gate light` menjalankan kembaran ringan dari pengujian berat (fixture yang lebih kecil atau set yang dikurangi) dalam mode release, pada saat peninjauan dan penggabungan.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Log disimpan di `gate-logs/<tier>-<timestamp>/`. Skrip `scripts/gate.ps1` (PowerShell) dan `scripts/gate.sh` (bash) adalah pembungkus tipis yang meneruskan ke `cargo xtask gate`. Perintah `cargo xtask gate` itu sendiri sama di Windows, macOS, dan Linux.

## Uji perubahannya, bukan semuanya

Sebuah perbaikan dibuktikan oleh pengujian yang menguncinya, dijalankan satu per satu. Satu rangkaian uji utuh dijalankan hanya bila perubahan menyentuh apa yang dicakup rangkaian itu; header setiap rangkaian menyebutkan modul yang dicakupnya (peta gerbangnya), dan `quick` memilih rangkaian uji dari peta tersebut.

## Letak pengujian

- `crates/app/tests/`: pengujian aplikasi dan perintah, dengan fixture bersama di `tests/common/`.
- `crates/ui/tests/`: pengujian UI yang menjalankan aplikasi sebenarnya; jalankan dengan direktori kerja `crates/ui`.
- Setiap crate lainnya membawa pengujiannya sendiri. Keluaran acuan (golden) untuk lintasan pahat dan G-code berada di `tests/golden/`.
- Pengujian yang memakan waktu lebih dari sekitar satu menit dalam mode debug ditandai `#[ignore]` dengan menyebutkan jalur beratnya, dan dijalankan pada tingkat release.
- Snapshot piksel UI hanya dijalankan pada tingkat release. Pull request tidak pernah mengubah PNG snapshot; pengujian struktural memastikan apa yang dijaga setiap snapshot, dalam bentuk teks yang berlaku di setiap OS.

## GitHub Actions

Menit Actions dijatah, dan pull request tidak memulai run apa pun dengan sendirinya. Setiap push ke `main` menjalankan tingkat batch pada runner yang di-host sendiri (`post-merge.yml`). `release.yml` melakukan build dan menerbitkan rilis (serta situs ini) dari tag `vX.Y.0`. Run biasa yang dimulai secara manual pada sebuah branch melakukan build sebagai pemeriksaan dan tidak menerbitkan apa pun; run yang dimulai secara manual pada tag `vX.Y.0` akan menerbitkan, seperti yang dilakukan tahap tag pada `cut.yml`. Run `site_only` dari branch `site/*` men-deploy situs tanpa rilis. Workflow pembuatan rilis (`cut.yml`) dan penjalan uji pull request (`pr-test.yml`) dimulai secara manual dan memakai runner yang di-host sendiri.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
