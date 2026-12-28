+++
title = "ແຜນຜັງ crate"
description = "crate ຕ່າງໆໃນ workspace ແລະ ການເພິ່ງພາກັນລະຫວ່າງພວກມັນ."
weight = 1
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

CamCraft ເປັນ Cargo workspace. ແຕ່ລະ crate ຮັບຜິດຊອບເລື່ອງດຽວ.

| Crate | ແພັກເກດ | ໜ້າທີ່ |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | ຕາໜ່າງສາມຫຼ່ຽມ, ການຊອຍເປັນຊັ້ນ, ພື້ນທີ່ 2D, ການສ້ອມແປງຕາໜ່າງ |
| `crates/cl` | `camcraft-cl` | ກະແສການເຄື່ອນທີ່ຂອງຕຳແໜ່ງເຄື່ອງມືຕັດ (CL) |
| `crates/tools` | `camcraft-tools` | ຄັງຂໍ້ມູນເຄື່ອງມື ແລະ ກົດຂອງເຄື່ອງມື |
| `crates/motion` | `camcraft-motion` | ຕົວສ້າງເສັ້ນທາງເດີນຂອງເຄື່ອງມື: 2D, 3D, ການເຈາະ, ຫຼາຍແກນ, ການກຶງ |
| `crates/sim` | `camcraft-sim` | ການຈຳລອງວັດສະດຸດິບ ແລະ ຕົວກວດຢືນຢັນ |
| `crates/simview` | `camcraft-simview` | ໄບນາຣີ `camcraft-sim` ທີ່ເຮັດວຽກແບບເອກະເທດ: `cl` ເຮັດການຕັດຕາມ CLFile ໃນກ່ອງວັດສະດຸດິບ; `check` ຕັດສິນໄຟລ໌ G-code 3 ແກນ ທີ່ຜ່ານ post ແລ້ວ ໂດຍທຽບກັບແຟ້ມຂໍ້ມູນເຄື່ອງຈັກ, post ແລະ ວັດສະດຸດິບ. ຄຸນສົມບັດ `window` ເພີ່ມ `camcraft-sim-window`, ຊຶ່ງສະແດງການກວດນັ້ນຄຽງຂ້າງໂປຣແກຣມ |
| `crates/post` | `camcraft-post` | ເຄື່ອງຈັກປະມວນຜົນ post-processor `.cps` ແລະ ໄບນາຣີເອກະເທດ `post` |
| `crates/kernel` | `camcraft-kernel` | ຮອຍຕໍ່ຂອງ B-rep kernel: trait `Kernel` ແບບບາງ (ຮູບຊົງພື້ນຖານ, ການດຳເນີນການ boolean, offset, blend, ການວັດແທກ) ແລະ ແທ່ນທົດສອບທີ່ປຽບທຽບເຄື່ອງຈັກປະມວນຜົນທີ່ເປັນຕົວເລືອກ |
| `crates/gcode` | `camcraft-gcode` | ຕົວແຍກວິເຄາະ G-code ການກັດ 3 ແກນ (RS-274/NGC, ISO 6983) ໃຫ້ເປັນເສັ້ນທາງເດີນຂອງເຄື່ອງມືແບບ CL |
| `crates/nclint` | `camcraft-nclint` | ກວດ G-code ທີ່ຜ່ານ post ແລ້ວ ຕາມກົດພາສາຖິ່ນຂອງຕົວຄວບຄຸມ (ຂໍ້ມູນ JSON ທີ່ອ້າງອີງຄູ່ມືຕົວຄວບຄຸມ); ຄຳສັ່ງ lint ແບບມີ type ແລະ ໄບນາຣີ CLI `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | type ຂອງແຕ່ລະຂັ້ນຕອນໃນຕົວວາງແຜນເສັ້ນທາງ 2D ໜຶ່ງຕົວ (ພື້ນທີ່, ເສັ້ນໂຄ້ງນຳທາງ, ການຄວບຄຸມພາລະ, ລຳດັບ, ການເຄື່ອນທີ່ເຊື່ອມລະຫວ່າງຮອບຕັດ, ການເຂົ້າ ແລະ ການອອກຈາກວັດສະດຸ) ແລະ ກົດຂອງພວກມັນ |
| `crates/gpu` | `camcraft-gpu` | ຮອຍຕໍ່ການຄຳນວນດ້ວຍ GPU ແບບບໍ່ມີໜ້າຈໍ: ນະໂຍບາຍອຸປະກອນ, ການກວດຄວາມສາມາດ, ການສະຫຼັບໄປໃຊ້ CPU ແທນ |
| `crates/i18n` | `camcraft-i18n` | ພາສາຂອງສ່ວນຕິດຕໍ່ຜູ້ໃຊ້: ແຄັດຕາລັອກ, ຕົວແຍກວິເຄາະຂອງມັນ ແລະ ຮອຍຕໍ່ການຄົ້ນຫາ `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | ລະບົບການອອກແບບຂອງ shell: token ແລະ ໄຟລ໌ຂອງຮູບແບບສີສັນ, ການກວດຄວາມຄົມຊັດ, ໄບນາຣີ `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | ແບບຈຳລອງເອກະສານເທິງ Flecs ECS world, ຄຳສັ່ງທີ່ຍົກເລີກ/ເຮັດຄືນໄດ້, ການດຳເນີນງານ, ການສົ່ງອອກຜ່ານ post, ໄບນາຣີ `camcraft-cli` ແລະ ເຊີບເວີ MCP ຂອງມັນ |
| `crates/ui` | `camcraft-ui` | ສ່ວນຕິດຕໍ່ຜູ້ໃຊ້ເທິງເດັສທັອບດ້ວຍ egui |
| `xtask` | `xtask` | ເຄື່ອງມືຂອງໂຄງການ: ດ່ານທົດສອບ, ຂັ້ນຕອນການຈັດແພັກເກດ ແລະ ການອອກລຸ້ນ |

`assets/` ເກັບ post-processor (`assets/posts/*.cps`), ນິຍາມເຄື່ອງຈັກ (`assets/machines/*.mch`), ໄອຄອນ UI, ຟອນ ແລະ ຮູບແບບສີສັນ. `testdata/` ເກັບໂມເດວທົດສອບ.

## ການແບ່ງຊັ້ນ

ການແບ່ງຊັ້ນແມ່ນເຄັ່ງຄັດ: **ui → app → flecs**. ແຜງ UI, widget ແລະ ກ່ອງໂຕ້ຕອບ ບໍ່ແຕະຕ້ອງ ECS world ໂດຍກົງເດັດຂາດ; ພວກມັນຈັດຄຳສັ່ງເຂົ້າຄິວ, ແລະ ມີພຽງຄຳສັ່ງ ແລະ system ຂອງຊັ້ນ app ເທົ່ານັ້ນທີ່ເອີ້ນໃຊ້ Flecs ໂດຍກົງ. ສ່ວນປະກອບ ECS ຖືກປະກາດໄວ້ບ່ອນດຽວ, ຄື `crates/app/src/schema.rs`, ແລະ ຖືກລົງທະບຽນສຳລັບທຸກໄບນາຣີຕອນເລີ່ມເຮັດວຽກ.

## ຮູບແບບຂອງໂຄດ

- ໄຟລ໌ຊອດໂຄດມີຄວາມຍາວບໍ່ເກີນປະມານ 400 ແຖວ; ໄຟລ໌ທີ່ໃຫຍ່ຂຶ້ນເລື້ອຍໆຈະຖືກແຍກຕາມຂອບເຂດເນື້ອວຽກຂອງມັນ. ສະຄຣິບ post-processor ໄດ້ຮັບການຍົກເວັ້ນ: ໄຟລ໌ `.cps` ເປັນສະຄຣິບດຽວທີ່ເຄື່ອງຈັກປະມວນຜົນ post ດຳເນີນທັງໝົດ.
- ທຸກໂມດູນເລີ່ມຕົ້ນດ້ວຍຄຳອະທິບາຍທີ່ມາໜຶ່ງແຖວ: ມັນຈັດເຮັດຫຍັງ ແລະ ມັນຖືກຂຽນຂຶ້ນຈາກແຫຼ່ງສາທາລະນະໃດ.
- ໂຄດຫຼັກບໍ່ມີການສົມມຸດທີ່ຂຶ້ນກັບແພລດຟອມໃດໜຶ່ງ: ຊອດໂຄດອັນດຽວກັນ build ໄດ້ເທິງ Windows, Linux ແລະ macOS.

## ບໍ່ໃຫ້ໂປຣແກຣມລົ້ມ, ບໍ່ໃຫ້ມີດຕັດກິນເຂົ້າຊິ້ນສ່ວນເກີນ

ກົດຂໍ້ທຳອິດຂອງໂຄງການ: ຜົນລັບຕ້ອງຖືກຕ້ອງ, ບໍ່ດັ່ງນັ້ນມັນຈະຖືກປະຕິເສດພ້ອມຂໍ້ຄວາມວິນິດໄສ. ບໍ່ໃຊ້ `unwrap()`, `expect()` ແລະ `panic!()` ນອກການທົດສອບ; ຂໍ້ຜິດພາດຕ້ອງຖືກຈັດການ ຫຼື ສົ່ງຕໍ່ຂຶ້ນໄປ. ຂໍ້ມູນປ້ອນເຂົ້າທີ່ຜິດປົກກະຕິ (ສາມຫຼ່ຽມທີ່ມີເນື້ອທີ່ເປັນສູນ, ໄຟລ໌ STEP ທີ່ເສຍຫາຍ, ຄ່າຜິດດ່ຽງທີ່ບໍ່ສົມເຫດສົມຜົນ) ຈະໄດ້ຂໍ້ຜິດພາດທີ່ຊັດເຈນ, ບໍ່ແມ່ນໂປຣແກຣມລົ້ມ ຫຼື ຄ້າງ. ທຸກສິ່ງທີ່ການກວດການປະທະກັນ ຫຼື ການຈຳລອງໝາຍວ່າບໍ່ປອດໄພ ຈະປິດກັ້ນ post.

## ການພັດທະນາແບບຫ້ອງສະອາດ

CamCraft ຈັດເຮັດພຶດຕິກຳທີ່ຜູ້ໃຊ້ເຫັນໄດ້ (ປະເພດການດຳເນີນງານ, ພາຣາມິເຕີ, ຂັ້ນຕອນການເຮັດວຽກ) ຂຶ້ນໃໝ່ ຈາກເອກະສານສາທາລະນະ, ມາດຕະຖານ G-code (RS-274, ISO 6983) ແລະ ປຶ້ມຄູ່ມືການຕັດແຕ່ງ. ບໍ່ມີການອ່ານ ຫຼື ສຳເນົາໂຄດ, ຂໍ້ຄວາມ, ໄອຄອນ, ຄັງຂໍ້ມູນເຄື່ອງມື ຫຼື post-processor ຂອງຜູ້ຂາຍ, ແລະ ອັລກໍຣິທຶມເສັ້ນທາງເດີນຂອງເຄື່ອງມືອັນໃໝ່ຖືກຂຽນຂຶ້ນຈາກເອກະສານວິຊາການທີ່ເຜີຍແຜ່ແລ້ວ. ລະບຽບການສະບັບເຕັມຢູ່ໃນ `AGENTS.md`.

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=lo&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=lo&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
