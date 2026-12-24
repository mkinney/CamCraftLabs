+++
title = "Peta crate"
description = "Crate dalam ruang kerja dan cara crate tersebut bergantung antara satu sama lain."
weight = 1
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

CamCraft ialah ruang kerja Cargo. Setiap crate memegang satu urusan.

| Crate | Pakej | Peranan |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Jejaring, penghirisan, kawasan 2D, pembaikan jejaring |
| `crates/cl` | `camcraft-cl` | Aliran gerakan lokasi pemotong (CL) |
| `crates/tools` | `camcraft-tools` | Pustaka data mata alat dan hukum mata alat |
| `crates/motion` | `camcraft-motion` | Penjana laluan mata alat pemotong: 2D, 3D, penggerudian, berbilang paksi, kerja larik |
| `crates/sim` | `camcraft-sim` | Simulasi bahan kerja dan pengesah |
| `crates/simview` | `camcraft-simview` | Binari `camcraft-sim` yang berdiri sendiri: `cl` melakukan pemotongan CLFile dalam kotak bahan kerja; `check` menilai fail G-code 3 paksi yang telah dipascaproses berdasarkan fail data kinematik dan had mesin, pascapemproses dan bahan kerja. Ciri `window` menambah `camcraft-sim-window`, yang memaparkan semakan itu di sebelah atur cara |
| `crates/post` | `camcraft-post` | Enjin pascapemproses `.cps` dan binari `post` yang berdiri sendiri |
| `crates/kernel` | `camcraft-kernel` | Titik sambungan kernel B-rep: trait `Kernel` yang nipis (primitif, operasi boolean, ofset, adunan, ukuran) dan bangku ujian yang membandingkan enjin calon |
| `crates/gcode` | `camcraft-gcode` | Penghurai G-code pengisaran 3 paksi (RS-274/NGC, ISO 6983) kepada laluan mata alat pemotong CL |
| `crates/nclint` | `camcraft-nclint` | Menyemak G-code yang telah dipascaproses berdasarkan peraturan dialek pengawal (data JSON yang memetik manual pengawal); perintah lint bertaip dan binari CLI `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Jenis peringkat bagi satu perancang laluan 2D (kawasan, lengkung pandu, kawalan beban, urutan, gerakan penghubung, kemasukan dan keluar) serta hukumnya |
| `crates/gpu` | `camcraft-gpu` | Titik sambungan pengiraan GPU tanpa paparan: dasar peranti, kuar keupayaan, sandaran CPU |
| `crates/i18n` | `camcraft-i18n` | Bahasa antara muka: katalog, penghurainya dan titik sambungan carian `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Sistem reka bentuk shell: token dan fail tema, semakan kontras, binari `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Model dokumen pada dunia ECS Flecs, perintah dengan buat asal/buat semula, operasi, pascapemprosesan, binari `camcraft-cli` dan pelayan MCPnya |
| `crates/ui` | `camcraft-ui` | Antara muka desktop egui |
| `xtask` | `xtask` | Alat pembangunan projek: get ujian, langkah pembungkusan dan keluaran |

`assets/` menyimpan pascapemproses (`assets/posts/*.cps`), takrif mesin (`assets/machines/*.mch`), ikon UI, fon dan tema. `testdata/` menyimpan model ujian.

## Pelapisan

Pelapisannya ketat: **ui → app → flecs**. Panel, widget dan dialog UI tidak sekali-kali menyentuh dunia ECS secara langsung; semuanya memasukkan perintah ke dalam baris gilir, dan hanya perintah serta sistem pada lapisan app membuat panggilan Flecs mentah. Komponen ECS diisytiharkan di satu tempat, `crates/app/src/schema.rs`, dan didaftarkan untuk setiap binari semasa permulaan.

## Bentuk kod

- Fail sumber kekal di bawah kira-kira 400 baris; fail yang semakin besar dibelah mengikut sempadan domainnya. Skrip pascapemproses dikecualikan: fail `.cps` ialah satu skrip yang dijalankan secara keseluruhan oleh enjin pascapemproses.
- Setiap modul bermula dengan komen asal usul satu baris: perkara yang dilaksanakannya dan sumber awam yang menjadi asas penulisannya.
- Tiada andaian khusus platform dalam kod teras: sumber yang sama dibina pada Windows, Linux dan macOS.

## Jangan sekali-kali ranap, jangan sekali-kali memotong termasuk ke dalam bahagian

Peraturan pertama projek ini: output adalah betul, atau ia ditolak dengan mesej diagnostik. `unwrap()`, `expect()` dan `panic!()` tidak digunakan di luar ujian; ralat ditangani atau disebarkan. Input yang merosot (segi tiga berluas sifar, fail STEP yang rosak, toleransi yang tidak masuk akal) menghasilkan ralat yang jelas, bukan ranap atau tergantung. Apa-apa yang ditandakan tidak selamat oleh semakan perlanggaran atau simulasi akan menghalang pascapemprosesan.

## Bilik bersih

CamCraft melaksanakan semula tingkah laku yang dapat dilihat oleh pengguna (jenis operasi, parameter, aliran kerja) daripada dokumentasi awam, piawaian G-code (RS-274, ISO 6983) dan buku panduan pemesinan. Tiada kod, teks, ikon, pustaka data mata alat atau pascapemproses vendor dibaca atau disalin, dan algoritma laluan mata alat pemotong yang baharu ditulis berdasarkan kepustakaan teknikal yang diterbitkan. Protokol penuh terdapat dalam `AGENTS.md`.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
