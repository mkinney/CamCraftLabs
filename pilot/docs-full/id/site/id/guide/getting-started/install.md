+++
title = "Instalasi"
description = "Unduh satu file untuk komputer Anda dan instal, langkah demi langkah."
weight = 1
aliases = ["guide/install/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

CamCraft adalah perangkat lunak pra-1.0 untuk pengujian. Sebelum memotong logam, periksa setiap program dalam simulasi bawaan mesin Anda dan lakukan dry run dengan spindel mati dan Z dinaikkan.

Anda tidak memerlukan akun GitHub untuk mengunduh. Buka [rilis terbaru](https://github.com/NeoTech/Camcraft/releases/latest), gulir ke bawah ke daftar **Assets**, lalu klik satu file. Abaikan dua file bernama **Source code**: file tersebut untuk programmer.

## File mana yang saya unduh?

| Komputer Anda | Unduh file ini | Lalu |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, misalnya `camcraft-0.30.0-win-x64-setup.exe` | Klik dua kali file tersebut dan ikuti penginstal. |
| Mac dengan Apple Silicon (M1 atau lebih baru) | `camcraft-<version>-macos-arm64.dmg`, misalnya `camcraft-0.30.0-macos-arm64.dmg` | Buka file tersebut dan seret CamCraft ke Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, misalnya `camcraft-0.30.0-linux-x86_64.AppImage`, atau `.deb` di Ubuntu atau Debian | Lihat langkah-langkah Linux di bawah. |

`<version>` mewakili nomor rilis, seperti `0.30.0`. File Anda memiliki nomor tersebut dalam namanya.

Mac Intel: unduhan siap pakai belum tersedia; tanyakan di [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Unduh `camcraft-<version>-win-x64-setup.exe`.
2. Klik dua kali file tersebut. File ini diinstal hanya untuk pengguna Anda dan tidak meminta kata sandi administrator.
3. Windows mungkin menampilkan kotak biru **Windows protected your PC** (SmartScreen), karena penginstalnya baru dan belum banyak diunduh. Klik **More info**, lalu **Run anyway**. Jalankan hanya jika Anda mengunduhnya dari halaman rilis CamCraft.
4. Jalankan **CamCraft** dari menu Start.

Jika aplikasi tertutup saat dimulai, tampilan membeku, atau Anda perlu melaporkan masalah, lihat [Pemecahan masalah Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Unduh `camcraft-<version>-macos-arm64.dmg`. File ini untuk Mac Apple Silicon (M1 atau lebih baru).
2. Buka file tersebut dan seret `CamCraft.app` ke Applications.
3. Buka CamCraft dari Applications. Jika macOS menyatakan tidak dapat memeriksa aplikasi atau memblokirnya, coba buka aplikasi sekali terlebih dahulu. Jika Anda memercayai unduhan tersebut, buka **System Settings → Privacy & Security**, gulir ke bawah, lalu pilih **Open Anyway**. Lihat [petunjuk peluncuran pertama dari Apple](https://support.apple.com/en-us/102445).

Rilis yang dibangun dengan kredensial Developer ID ditandatangani dan dinotarisasi. Build lainnya menggunakan penandatanganan ad hoc, dan karena itu macOS 15 atau lebih baru mungkin meminta langkah di atas.

## Linux

AppImage (distribusi apa pun; tidak ada yang diinstal):

1. Unduh file `.AppImage`.
2. Di pengelola file Anda, klik kanan file tersebut, pilih **Properties**, lalu **Permissions**, dan izinkan file dijalankan sebagai program (susunan katanya berbeda menurut desktop). Di terminal, `chmod +x` pada file tersebut memberikan hasil yang sama.
3. Klik dua kali file tersebut, atau jalankan dari terminal.

Ubuntu atau Debian: unduh `.deb`, buka dengan penginstal perangkat lunak Anda (atau instal dengan alat paket Anda), lalu jalankan **CamCraft** dari menu aplikasi, atau jalankan `camcraft`.

## Format lain

- **Zip portabel Windows:** ekstrak di mana saja dan jalankan `camcraft-ui.exe`.
- **DEB atau RPM Linux:** instal paketnya dan jalankan **CamCraft** dari menu aplikasi, atau jalankan `camcraft`.
- **TAR.GZ Linux:** ekstrak dan jalankan `./camcraft-ui` dari folder hasil ekstraksi.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, lalu jalankan `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, lalu `flatpak run io.github.NeoTech.Camcraft`. Runtime Freedesktop diunduh secara terpisah saat pertama kali.
- **Arch Linux:** instal `pkg.tar.zst` dari rilis, atau bangun resep di folder `aur/` pada repositori dengan `makepkg -si`.
- **ZIP macOS:** ekstrak file ini sebagai ganti penggunaan DMG. Aplikasi dijalankan dari `CamCraft.app/Contents/MacOS/camcraft-ui`, sedangkan alat baris perintah (`camcraft-cli`) dan post processor (`post`) berada di folder `MacOS` yang sama. Filenya adalah `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` mencantumkan checksum untuk setiap file, jika Anda ingin memverifikasi unduhan.

## Isi arsip

Arsip portabel berisi aplikasi desktop (`camcraft-ui`), alat baris perintah (`camcraft-cli`), post processor mandiri (`post`), dan aset yang diperlukan aplikasi: post processor, definisi mesin, ikon, font, dan tema. `TESTING.md` di setiap arsip mencantumkan pemeriksaan uji manual.

## Membangun dari kode sumber

Anda memerlukan Rust 1.95 atau lebih baru.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Baris perintah dijelaskan, disertai contoh yang dapat dijalankan, di [Baris perintah](@/guide/automate/cli.md).

Berikutnya: komponen pertama Anda, di [Menjalankan pertama kali](@/guide/getting-started/first-run.md).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
