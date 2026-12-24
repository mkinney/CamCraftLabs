+++
title = "ການຕິດຕັ້ງ"
description = "ດາວໂຫຼດໄຟລ໌ດຽວສຳລັບຄອມພິວເຕີຂອງທ່ານ ແລະ ຕິດຕັ້ງມັນເທື່ອລະຂັ້ນຕອນ."
weight = 1
aliases = ["guide/install/"]
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

CamCraft ເປັນຊອບແວກ່ອນລຸ້ນ 1.0 ສຳລັບການທົດສອບ. ກ່ອນການຕັດໂລຫະ, ໃຫ້ກວດທຸກໂປຣແກຣມໃນການຈຳລອງຂອງເຄື່ອງຈັກຂອງທ່ານເອງ ແລະ ທົດລອງເດີນເຄື່ອງ (dry-run) ໂດຍປິດແກນໝູນ (spindle) ແລະ ຍົກ Z ຂຶ້ນສູງ.

ທ່ານບໍ່ຈຳເປັນຕ້ອງມີບັນຊີ GitHub ເພື່ອດາວໂຫຼດ. ເປີດ [ລຸ້ນຫຼ້າສຸດ](https://github.com/NeoTech/Camcraft/releases/latest), ເລື່ອນລົງຫາລາຍການ **Assets** ແລະ ຄລິກໄຟລ໌ໜຶ່ງ. ບໍ່ຕ້ອງສົນໃຈສອງໄຟລ໌ທີ່ຊື່ **Source code**: ມັນແມ່ນສຳລັບນັກຂຽນໂປຣແກຣມ.

## ຂ້ອຍຄວນດາວໂຫຼດໄຟລ໌ໃດ?

| ຄອມພິວເຕີຂອງທ່ານ | ດາວໂຫຼດໄຟລ໌ນີ້ | ຈາກນັ້ນ |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, ຕົວຢ່າງ `camcraft-0.30.0-win-x64-setup.exe` | ຄລິກສອງຄັ້ງໃສ່ມັນ ແລະ ເຮັດຕາມຕົວຕິດຕັ້ງ. |
| Mac ທີ່ມີ Apple Silicon (M1 ຫຼື ໃໝ່ກວ່າ) | `camcraft-<version>-macos-arm64.dmg`, ຕົວຢ່າງ `camcraft-0.30.0-macos-arm64.dmg` | ເປີດມັນ ແລະ ລາກ CamCraft ໄປໃສ່ Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, ຕົວຢ່າງ `camcraft-0.30.0-linux-x86_64.AppImage`, ຫຼື `.deb` ໃນ Ubuntu ຫຼື Debian | ເບິ່ງຂັ້ນຕອນສຳລັບ Linux ຂ້າງລຸ່ມ. |

`<version>` ໝາຍເຖິງໝາຍເລກລຸ້ນ, ເຊັ່ນ `0.30.0`. ໄຟລ໌ຂອງທ່ານມີໝາຍເລກຢູ່ໃນຊື່ຂອງມັນ.

Mac ທີ່ໃຊ້ Intel: ຍັງບໍ່ມີໄຟລ໌ດາວໂຫຼດສຳເລັດຮູບເທື່ອ; ໃຫ້ຖາມໃນ [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. ດາວໂຫຼດ `camcraft-<version>-win-x64-setup.exe`.
2. ຄລິກສອງຄັ້ງໃສ່ມັນ. ມັນຕິດຕັ້ງໃຫ້ສະເພາະຜູ້ໃຊ້ຂອງທ່ານ ແລະ ບໍ່ຖາມຫາລະຫັດຜ່ານຂອງຜູ້ບໍລິຫານລະບົບ.
3. Windows ອາດສະແດງກ່ອງສີຟ້າ **Windows protected your PC** (SmartScreen), ເພາະຕົວຕິດຕັ້ງຍັງໃໝ່ ແລະ ຍັງບໍ່ມີຄົນດາວໂຫຼດຫຼາຍ. ຄລິກ **More info**, ຈາກນັ້ນ **Run anyway**. ໃຫ້ເປີດໃຊ້ມັນສະເພາະເມື່ອທ່ານດາວໂຫຼດມາຈາກໜ້າລຸ້ນ (releases) ຂອງ CamCraft ເທົ່ານັ້ນ.
4. ເປີດ **CamCraft** ຈາກເມນູ Start.

ຖ້າແອັບປິດເອງຕອນເປີດ, ໜ້າຈໍຄ້າງ, ຫຼື ທ່ານຕ້ອງການລາຍງານບັນຫາ, ເບິ່ງ [ການແກ້ໄຂບັນຫາໃນ Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. ດາວໂຫຼດ `camcraft-<version>-macos-arm64.dmg`. ມັນສຳລັບ Mac ທີ່ໃຊ້ Apple Silicon (M1 ຫຼື ໃໝ່ກວ່າ).
2. ເປີດມັນ ແລະ ລາກ `CamCraft.app` ໄປໃສ່ Applications.
3. ເປີດ CamCraft ຈາກ Applications. ຖ້າ macOS ບອກວ່າກວດສອບແອັບບໍ່ໄດ້ ຫຼື ບລັອກມັນ, ໃຫ້ລອງເປີດແອັບໜຶ່ງຄັ້ງກ່ອນ. ຖ້າທ່ານເຊື່ອຖືໄຟລ໌ທີ່ດາວໂຫຼດ, ໃຫ້ໄປທີ່ **System Settings → Privacy & Security**, ເລື່ອນລົງ ແລະ ເລືອກ **Open Anyway**. ເບິ່ງ [ຄຳແນະນຳຂອງ Apple ສຳລັບການເປີດຄັ້ງທຳອິດ](https://support.apple.com/en-us/102445).

ລຸ້ນທີ່ສ້າງດ້ວຍຂໍ້ມູນຮັບຮອງ Developer ID ຈະຖືກເຊັນ ແລະ ຮັບຮອງ (notarized). ການສ້າງອື່ນໆໃຊ້ການເຊັນແບບ ad hoc, ເຊິ່ງເປັນເຫດຜົນທີ່ macOS 15 ຫຼື ໃໝ່ກວ່າ ອາດຈະຮ້ອງຂໍຂັ້ນຕອນຂ້າງເທິງ.

## Linux

AppImage (ດິສໂທຣໃດກໍໄດ້; ບໍ່ມີການຕິດຕັ້ງຫຍັງ):

1. ດາວໂຫຼດໄຟລ໌ `.AppImage`.
2. ໃນຕົວຈັດການໄຟລ໌ຂອງທ່ານ, ຄລິກຂວາໃສ່ມັນ, ເລືອກ **Properties**, ຈາກນັ້ນ **Permissions**, ແລະ ອະນຸຍາດໃຫ້ແລ່ນໄຟລ໌ເປັນໂປຣແກຣມ (ຄຳທີ່ໃຊ້ແຕກຕ່າງກັນຕາມ desktop). ໃນ terminal, `chmod +x` ກັບໄຟລ໌ນັ້ນກໍໃຫ້ຜົນອັນດຽວກັນ.
3. ຄລິກສອງຄັ້ງໃສ່ໄຟລ໌, ຫຼື ແລ່ນມັນຈາກ terminal.

Ubuntu ຫຼື Debian: ດາວໂຫຼດ `.deb`, ເປີດມັນດ້ວຍຕົວຕິດຕັ້ງຊອບແວຂອງທ່ານ (ຫຼື ຕິດຕັ້ງດ້ວຍເຄື່ອງມືຈັດການແພັກເກດຂອງທ່ານ), ຈາກນັ້ນເປີດ **CamCraft** ຈາກເມນູແອັບພລິເຄຊັນ, ຫຼື ແລ່ນ `camcraft`.

## ຮູບແບບອື່ນໆ

- **zip ແບບພົກພາສຳລັບ Windows:** ແຕກໄຟລ໌ໄວ້ບ່ອນໃດກໍໄດ້ ແລະ ແລ່ນ `camcraft-ui.exe`.
- **Linux DEB ຫຼື RPM:** ຕິດຕັ້ງແພັກເກດ ແລະ ເປີດ **CamCraft** ຈາກເມນູແອັບພລິເຄຊັນ, ຫຼື ແລ່ນ `camcraft`.
- **Linux TAR.GZ:** ແຕກໄຟລ໌ ແລະ ແລ່ນ `./camcraft-ui` ຈາກໂຟນເດີທີ່ແຕກອອກມາ.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, ຈາກນັ້ນແລ່ນ `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, ຈາກນັ້ນ `flatpak run io.github.NeoTech.Camcraft`. Freedesktop runtime ຈະຖືກດາວໂຫຼດແຍກຕ່າງຫາກໃນຄັ້ງທຳອິດ.
- **Arch Linux:** ຕິດຕັ້ງ `pkg.tar.zst` ຈາກລຸ້ນທີ່ເຜີຍແຜ່, ຫຼື ສ້າງ recipe ໃນໂຟນເດີ `aur/` ຂອງ repository ດ້ວຍ `makepkg -si`.
- **macOS ZIP:** ແຕກໄຟລ໌ນີ້ແທນການໃຊ້ DMG. ແອັບແລ່ນຈາກ `CamCraft.app/Contents/MacOS/camcraft-ui`, ແລະ ເຄື່ອງມືແບບແຖວຄຳສັ່ງ (`camcraft-cli`) ກັບ post processor (`post`) ຢູ່ໃນໂຟນເດີ `MacOS` ດຽວກັນ. ໄຟລ໌ນັ້ນແມ່ນ `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` ລະບຸ checksum ຂອງແຕ່ລະໄຟລ໌, ຖ້າທ່ານຕ້ອງການກວດສອບໄຟລ໌ທີ່ດາວໂຫຼດ.

## ມີຫຍັງຢູ່ໃນໄຟລ໌ບີບອັດ

ໄຟລ໌ບີບອັດແບບພົກພາມີແອັບ desktop (`camcraft-ui`), ເຄື່ອງມືແບບແຖວຄຳສັ່ງ (`camcraft-cli`), post processor ແບບແຍກດ່ຽວ (`post`), ແລະ ຊັບພະຍາກອນທີ່ແອັບຕ້ອງການ: post processors, ຂໍ້ກຳນົດເຄື່ອງຈັກ, ໄອຄອນ, ຟອນ ແລະ ທີມ. `TESTING.md` ໃນແຕ່ລະໄຟລ໌ບີບອັດລະບຸລາຍການກວດທີ່ຕ້ອງທົດສອບດ້ວຍມື.

## ສ້າງຈາກ source code

ທ່ານຕ້ອງມີ Rust 1.95 ຫຼື ໃໝ່ກວ່າ.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

ແຖວຄຳສັ່ງຖືກອະທິບາຍ, ພ້ອມຕົວຢ່າງທີ່ແລ່ນໄດ້, ໃນ [ແຖວຄຳສັ່ງ](@/guide/automate/cli.md).

ຕໍ່ໄປ: ຊິ້ນສ່ວນທຳອິດຂອງທ່ານ, ໃນ [ການໃຊ້ງານຄັ້ງທຳອິດ](@/guide/getting-started/first-run.md).

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
