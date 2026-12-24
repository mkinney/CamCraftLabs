+++
title = "ດ່ານທົດສອບ"
description = "ດ່ານທົດສອບສາມລະດັບ, ດຳເນີນໃນເຄື່ອງຂອງຕົນເອງດ້ວຍ cargo xtask gate."
weight = 3
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

ການທົດສອບດຳເນີນໃນເຄື່ອງຂອງຕົນເອງ, ເທິງ OS ໃດກໍໄດ້, ຜ່ານຄຳສັ່ງດຽວຈາກ crate `xtask/` ຂອງ workspace: `cargo xtask gate <tier>`. ມີສາມລະດັບ, ດັ່ງນັ້ນການປ່ຽນແປງຈຶ່ງບໍ່ຖືກໜ່ວງໄວ້ຫຼາຍຊົ່ວໂມງຍ້ອນການທົດສອບທີ່ບໍ່ກ່ຽວຂ້ອງ. ມີຊ່ອງທາງແບບເບົາແຍກຕ່າງຫາກສຳລັບການທົບທວນ.

| ລະດັບ | ເວລາໃດ | ດຳເນີນຫຍັງ | ເປົ້າໝາຍ |
|---|---|---|---|
| `quick` | ທຸກການປ່ຽນແປງ | ສະເພາະໄບນາຣີທົດສອບ ແລະ ຟັງຊັນທົດສອບທີ່ diff ແຕະຕ້ອງ, ໃນໂໝດ debug | 5 ນາທີ ຫຼື ໜ້ອຍກວ່າ |
| `batch` | ກ່ອນ commit ຊຸດໜຶ່ງ | ທຸກຊຸດທົດສອບ debug (ຍົກເວັ້ນຊຸດທີ່ຊ້າ), ພ້ອມທັງຊຸດທົດສອບ UI ແລະ clippy | 20 ນາທີ ຫຼື ໜ້ອຍກວ່າ |
| `release` | ຕອນຕັດລຸ້ນເພື່ອອອກເຜີຍແຜ່ | ທຸກຢ່າງ, ລວມທັງຊ່ອງທາງໜັກທີ່ຖືກ ignore ເຊິ່ງດຳເນີນໃນໂໝດ release | ດົນເທົ່າທີ່ຈຳເປັນ |

`cargo xtask gate light` ດຳເນີນຄູ່ແຝດແບບເບົາຂອງການທົດສອບໜັກ (fixture ນ້ອຍກວ່າ ຫຼື ຊຸດທີ່ຫຼຸດລົງ) ໃນໂໝດ release, ໃນເວລາທົບທວນ ແລະ ເວລາ merge.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

log ຖືກບັນທຶກໄວ້ທີ່ `gate-logs/<tier>-<timestamp>/`. ສະຄຣິບ `scripts/gate.ps1` (PowerShell) ແລະ `scripts/gate.sh` (bash) ເປັນຕົວຫໍ່ແບບບາງທີ່ສົ່ງຕໍ່ໄປຫາ `cargo xtask gate`. ຕົວຄຳສັ່ງ `cargo xtask gate` ເອງແມ່ນຄືກັນເທິງ Windows, macOS ແລະ Linux.

## ທົດສອບສິ່ງທີ່ປ່ຽນແປງ, ບໍ່ແມ່ນທຸກຢ່າງ

ການແກ້ໄຂໄດ້ຮັບການພິສູດດ້ວຍການທົດສອບທີ່ຢືນຢັນມັນ, ໂດຍດຳເນີນເທື່ອລະອັນ. ຊຸດທົດສອບທັງຊຸດຈະດຳເນີນກໍຕໍ່ເມື່ອການປ່ຽນແປງແຕະຕ້ອງສິ່ງທີ່ຊຸດນັ້ນຄອບຄຸມ; ສ່ວນຫົວຂອງແຕ່ລະຊຸດລະບຸໂມດູນທີ່ມັນຄອບຄຸມ (ແຜນຜັງດ່ານຂອງມັນ), ແລະ `quick` ເລືອກຊຸດທົດສອບຈາກແຜນຜັງເຫຼົ່ານັ້ນ.

## ການທົດສອບຢູ່ໃສ

- `crates/app/tests/`: ການທົດສອບ app ແລະ ຄຳສັ່ງ, ໂດຍມີ fixture ທີ່ໃຊ້ຮ່ວມກັນຢູ່ໃນ `tests/common/`.
- `crates/ui/tests/`: ການທົດສອບ UI ທີ່ເປີດແອັບຕົວຈິງ; ໃຫ້ດຳເນີນໂດຍໃຊ້ໄດເຣັກທໍຣີເຮັດວຽກ `crates/ui`.
- crate ອື່ນແຕ່ລະອັນມີການທົດສອບຂອງຕົນເອງ. ຜົນລັບອ້າງອີງ (golden) ຂອງເສັ້ນທາງເດີນຂອງເຄື່ອງມື ແລະ G-code ຢູ່ພາຍໃຕ້ `tests/golden/`.
- ການທົດສອບທີ່ໃຊ້ເວລາຫຼາຍກວ່າປະມານໜຶ່ງນາທີໃນໂໝດ debug ຖືກໝາຍດ້ວຍ `#[ignore]` ພ້ອມລະບຸຊື່ຊ່ອງທາງໜັກຂອງມັນ, ແລະ ດຳເນີນໃນລະດັບ release.
- ການທຽບພາບ snapshot ລະດັບ pixel ຂອງ UI ດຳເນີນສະເພາະໃນລະດັບ release. pull request ບໍ່ປ່ຽນ PNG ຂອງ snapshot ເດັດຂາດ; ການທົດສອບໂຄງສ້າງຢືນຢັນສິ່ງທີ່ແຕ່ລະ snapshot ປົກປ້ອງໄວ້, ເປັນຂໍ້ຄວາມທີ່ເປັນຈິງເທິງທຸກ OS.

## GitHub Actions

ເວລານາທີຂອງ Actions ມີງົບຈຳກັດ, ແລະ pull request ບໍ່ເລີ່ມການດຳເນີນໃດໆດ້ວຍຕົວເອງ. ທຸກການ push ໄປຫາ `main` ຈະດຳເນີນລະດັບ batch ເທິງ runner ທີ່ໂຮສເອງ (`post-merge.yml`). `release.yml` build ແລະ ເຜີຍແຜ່ລຸ້ນ (ແລະ ເວັບໄຊນີ້) ຈາກແທັກ `vX.Y.0`. ການດຳເນີນທຳມະດາທີ່ເລີ່ມດ້ວຍມືເທິງ branch ຈະ build ເພື່ອເປັນການກວດ ແລະ ບໍ່ເຜີຍແຜ່ຫຍັງ; ການດຳເນີນທີ່ເລີ່ມດ້ວຍມືເທິງແທັກ `vX.Y.0` ຈະເຜີຍແຜ່, ຄືກັບຂັ້ນຕອນ tag ຂອງ `cut.yml`. ການດຳເນີນ `site_only` ຈາກ branch `site/*` ນຳເວັບໄຊຂຶ້ນໃຊ້ງານໂດຍບໍ່ອອກລຸ້ນ. workflow ຕັດລຸ້ນ (`cut.yml`) ແລະ ຕົວດຳເນີນການທົດສອບ pull request (`pr-test.yml`) ຖືກເລີ່ມດ້ວຍມື ແລະ ໃຊ້ runner ທີ່ໂຮສເອງ.

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
