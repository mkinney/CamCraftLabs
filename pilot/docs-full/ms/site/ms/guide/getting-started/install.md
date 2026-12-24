+++
title = "Pemasangan"
description = "Muat turun satu fail untuk komputer anda dan pasangkannya, langkah demi langkah."
weight = 1
aliases = ["guide/install/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

CamCraft ialah perisian pra-1.0 untuk pengujian. Sebelum anda melakukan pemotongan logam, semak setiap atur cara dalam fungsi simulasi yang ada pada mesin anda itu sendiri dan buat larian kering dengan pengumpar dimatikan dan Z dinaikkan.

Anda tidak memerlukan akaun GitHub untuk memuat turun. Buka [keluaran terkini](https://github.com/NeoTech/Camcraft/releases/latest), tatal ke bawah ke senarai **Assets** dan klik satu fail. Abaikan dua fail bernama **Source code**: fail itu untuk pengaturcara.

## Fail manakah yang perlu saya muat turun?

| Komputer anda | Muat turun fail ini | Kemudian |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, contohnya `camcraft-0.30.0-win-x64-setup.exe` | Klik dua kali fail itu dan ikut pemasang. |
| Mac dengan Apple Silicon (M1 atau lebih baharu) | `camcraft-<version>-macos-arm64.dmg`, contohnya `camcraft-0.30.0-macos-arm64.dmg` | Buka fail itu dan seret CamCraft ke Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, contohnya `camcraft-0.30.0-linux-x86_64.AppImage`, atau `.deb` pada Ubuntu atau Debian | Lihat langkah-langkah Linux di bawah. |

`<version>` mewakili nombor keluaran, seperti `0.30.0`. Fail anda mempunyai nombor itu dalam namanya.

Mac Intel: belum ada muat turun siap sedia; tanya di [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Muat turun `camcraft-<version>-win-x64-setup.exe`.
2. Klik dua kali fail itu. Ia dipasang untuk pengguna anda sahaja dan tidak meminta kata laluan pentadbir.
3. Windows mungkin memaparkan kotak biru **Windows protected your PC** (SmartScreen), kerana pemasang itu baharu dan belum banyak dimuat turun. Klik **More info**, kemudian **Run anyway**. Jalankannya hanya jika anda memuat turunnya daripada halaman keluaran CamCraft.
4. Mulakan **CamCraft** daripada menu Start.

Jika aplikasi tertutup semasa dimulakan, paparan membeku, atau anda perlu melaporkan masalah, lihat [Penyelesaian masalah Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Muat turun `camcraft-<version>-macos-arm64.dmg`. Fail ini untuk Mac Apple Silicon (M1 atau lebih baharu).
2. Buka fail itu dan seret `CamCraft.app` ke Applications.
3. Buka CamCraft daripada Applications. Jika macOS menyatakan ia tidak dapat menyemak aplikasi itu atau menyekatnya, cuba buka aplikasi itu sekali terlebih dahulu. Jika anda mempercayai muat turun itu, pergi ke **System Settings → Privacy & Security**, tatal ke bawah dan pilih **Open Anyway**. Lihat [arahan Apple untuk pelancaran pertama](https://support.apple.com/en-us/102445).

Keluaran yang dibina dengan kelayakan Developer ID ditandatangani dan dinotarikan. Binaan lain menggunakan tandatangan ad hoc, sebab itulah macOS 15 atau lebih baharu mungkin meminta langkah di atas.

## Linux

AppImage (mana-mana distribusi; tiada apa-apa dipasang):

1. Muat turun fail `.AppImage`.
2. Dalam pengurus fail anda, klik kanan fail itu, pilih **Properties**, kemudian **Permissions**, dan benarkan fail itu dilaksanakan sebagai program (perkataannya berbeza mengikut desktop). Dalam terminal, `chmod +x` pada fail itu melakukan perkara yang sama.
3. Klik dua kali fail itu, atau jalankannya daripada terminal.

Ubuntu atau Debian: muat turun `.deb`, buka dengan pemasang perisian anda (atau pasang dengan alat pakej anda), kemudian mulakan **CamCraft** daripada menu aplikasi, atau jalankan `camcraft`.

## Format lain

- **Zip mudah alih Windows:** nyahzip di mana-mana dan jalankan `camcraft-ui.exe`.
- **DEB atau RPM Linux:** pasang pakej itu dan mulakan **CamCraft** daripada menu aplikasi, atau jalankan `camcraft`.
- **TAR.GZ Linux:** ekstraknya dan jalankan `./camcraft-ui` daripada folder yang diekstrak.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, kemudian jalankan `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, kemudian `flatpak run io.github.NeoTech.Camcraft`. Masa jalan Freedesktop dimuat turun secara berasingan pada kali pertama.
- **Arch Linux:** pasang `pkg.tar.zst` daripada keluaran, atau bina resipi dalam folder `aur/` di repositori dengan `makepkg -si`.
- **ZIP macOS:** ekstraknya dan bukannya menggunakan DMG. Aplikasi dijalankan daripada `CamCraft.app/Contents/MacOS/camcraft-ui`, manakala alat baris perintah (`camcraft-cli`) dan pascapemproses (`post`) berada dalam folder `MacOS` yang sama. Fail itu ialah `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` menyenaraikan jumlah semak bagi setiap fail, jika anda mahu mengesahkan muat turun.

## Kandungan arkib

Arkib mudah alih mengandungi aplikasi desktop (`camcraft-ui`), alat baris perintah (`camcraft-cli`), pascapemproses kendiri (`post`), dan aset yang diperlukan oleh aplikasi: pascapemproses, definisi mesin, ikon, fon dan tema. `TESTING.md` dalam setiap arkib menyenaraikan semakan untuk ujian secara manual.

## Bina daripada kod sumber

Anda memerlukan Rust 1.95 atau lebih baharu.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Baris perintah diterangkan, dengan contoh yang boleh dijalankan, dalam [Baris perintah](@/guide/automate/cli.md).

Seterusnya: bahagian pertama anda, dalam [Larian pertama](@/guide/getting-started/first-run.md).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
