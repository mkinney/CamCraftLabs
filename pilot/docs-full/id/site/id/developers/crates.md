+++
title = "Peta crate"
description = "Crate dalam workspace dan cara mereka bergantung satu sama lain."
weight = 1
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

CamCraft adalah workspace Cargo. Setiap crate menangani satu urusan.

| Crate | Paket | Peran |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Mesh, pengirisan, region 2D, perbaikan mesh |
| `crates/cl` | `camcraft-cl` | Aliran gerakan lokasi pahat (CL) |
| `crates/tools` | `camcraft-tools` | Pustaka pahat dan hukum pahat |
| `crates/motion` | `camcraft-motion` | Pembangkit lintasan pahat: 2D, 3D, pengeboran, multi-sumbu, pembubutan |
| `crates/sim` | `camcraft-sim` | Simulasi benda kerja dan verifikator |
| `crates/simview` | `camcraft-simview` | Biner mandiri `camcraft-sim`: `cl` memotong CLFile di dalam kotak benda kerja; `check` menilai file G-code 3 sumbu hasil post terhadap file mesin, sebuah post, dan benda kerja. Fitur `window` menambahkan `camcraft-sim-window`, yang menampilkan pemeriksaan tersebut di samping program |
| `crates/post` | `camcraft-post` | Mesin post-processor `.cps` dan biner mandiri `post` |
| `crates/kernel` | `camcraft-kernel` | Sambungan ke kernel B-rep: trait `Kernel` yang tipis (primitif, operasi boolean, offset, blend, pengukuran) dan bench yang membandingkan engine kernel kandidat |
| `crates/gcode` | `camcraft-gcode` | Parser G-code frais 3 sumbu (RS-274/NGC, ISO 6983) menjadi lintasan pahat CL |
| `crates/nclint` | `camcraft-nclint` | Memeriksa G-code hasil post terhadap aturan dialek kontrol (data JSON yang mengutip manual kontrol); perintah lint bertipe dan biner CLI `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Tipe-tipe tahapan dari satu perencana lintasan 2D (region, kurva pemandu, kontrol beban, urutan, gerakan penghubung, gerakan masuk dan gerakan keluar) beserta hukumnya |
| `crates/gpu` | `camcraft-gpu` | Sambungan komputasi GPU tanpa tampilan: kebijakan perangkat, pengecekan kemampuan, fallback ke CPU |
| `crates/i18n` | `camcraft-i18n` | Bahasa antarmuka: katalog, parser-nya, dan sambungan pencarian `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Sistem desain untuk shell aplikasi: token dan file tema, pemeriksaan kontras, biner `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Model dokumen pada ECS world Flecs, perintah dengan undo/redo, operasi, proses post, biner `camcraft-cli` dan server MCP-nya |
| `crates/ui` | `camcraft-ui` | Antarmuka desktop egui |
| `xtask` | `xtask` | Perkakas proyek: gerbang uji, langkah pengemasan dan perilisan |

`assets/` berisi post processor (`assets/posts/*.cps`), definisi mesin (`assets/machines/*.mch`), ikon UI, font, dan tema. `testdata/` berisi model uji.

## Pelapisan

Pelapisannya ketat: **ui → app → flecs**. Panel, widget, dan dialog UI tidak pernah menyentuh ECS world secara langsung; mereka mengantrekan perintah, dan hanya perintah serta sistem di lapisan app yang melakukan pemanggilan Flecs mentah. Komponen ECS dideklarasikan di satu tempat, `crates/app/src/schema.rs`, dan didaftarkan untuk setiap biner saat startup.

## Bentuk kode

- File sumber dijaga tetap di bawah sekitar 400 baris; file yang terus membesar dipecah mengikuti batas domainnya. Skrip post-processor dikecualikan: file `.cps` adalah satu skrip yang dijalankan utuh oleh mesin post.
- Setiap modul diawali komentar asal-usul satu baris: apa yang diimplementasikannya dan dari sumber publik mana ia ditulis.
- Tidak ada asumsi khusus platform dalam kode inti: sumber yang sama dapat di-build di Windows, Linux, dan macOS.

## Jangan pernah crash, jangan pernah memotong benda kerja di tempat yang tidak semestinya

Aturan pertama proyek ini: keluarannya benar, atau ditolak dengan pesan diagnostik. `unwrap()`, `expect()`, dan `panic!()` tidak dipakai di luar pengujian; kesalahan ditangani atau diteruskan. Masukan yang rusak (segitiga dengan luas nol, file STEP yang rusak, toleransi yang tidak masuk akal) menghasilkan pesan kesalahan yang jelas, bukan crash atau hang. Apa pun yang ditandai tidak aman oleh pemeriksaan tabrakan atau simulasi akan memblokir proses post.

## Clean room

CamCraft mengimplementasikan ulang perilaku yang terlihat oleh pengguna (jenis operasi, parameter, alur kerja) dari dokumentasi publik, standar G-code (RS-274, ISO 6983), dan buku pegangan pemesinan. Tidak ada kode, teks, ikon, pustaka pahat, atau post processor milik vendor yang dibaca atau disalin, dan algoritma lintasan pahat yang baru ditulis berdasarkan literatur teknis yang telah diterbitkan. Protokol lengkapnya ada di `AGENTS.md`.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
