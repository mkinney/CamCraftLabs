+++
title = "ການອອກລຸ້ນ"
description = "ເວີຊັນ, issue, pull request ແລະ ການຕັດລຸ້ນເພື່ອອອກເຜີຍແຜ່."
weight = 4
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

## ເວີຊັນ

ເວີຊັນປະຕິບັດຕາມ semantic versioning, ໂດຍໄດ້ມາຈາກ commit ຂອງຊ່ວງການຕັດລຸ້ນ (Conventional Commits: `feat:`, `fix:`, `docs:` ແລະ ອື່ນໆ). ຊ່ວງນີ້ນັບແຕ່ແທັກກ່ອນໜ້າຈົນຮອດຈຸດແຍກ, ບວກກັບການແກ້ໄຂທີ່ສຳເນົາເຂົ້າໃນລຸ້ນທີ່ຕັດ:

| commit ຂອງຊ່ວງການຕັດລຸ້ນ | ການອອກລຸ້ນ |
|---|---|
| ການປ່ຽນແປງທີ່ທຳລາຍຄວາມເຂົ້າກັນໄດ້ (`feat!:`, `fix!:` ຫຼື footer `BREAKING CHANGE:`) | major (ເປັນ minor ໃນຂະນະທີ່ major ເປັນ 0) |
| ມີ `feat` ໃດໜຶ່ງ | minor |
| ມີແຕ່ `fix`, `perf` ຫຼື `refactor` | ບໍ່ມີການອອກລຸ້ນຂອງຕົນເອງ; ອອກໄປພ້ອມກັບລຸ້ນ minor ຖັດໄປ |
| ມີແຕ່ `docs`, `test`, `ci`, `build` ຫຼື `chore` | ບໍ່ອອກລຸ້ນ |

ມີແຕ່ລຸ້ນ minor ແລະ major ເທົ່ານັ້ນທີ່ຖືກຕັດອອກເຜີຍແຜ່, ເປັນແທັກ `vX.Y.0`.

## ຈາກ issue ຮອດ main

ວຽກຖືກຕິດຕາມເປັນ GitHub issue, ເລືອກຕາມລຳດັບຄວາມສຳຄັນຈາກ `P1` ຮອດ `P9`, ເລກຕ່ຳກວ່າກ່ອນ (`P1` ຜົນລັບບໍ່ປອດໄພ ຫຼື ຜິດ, ໂປຣແກຣມລົ້ມ ຫຼື ຂໍ້ມູນສູນຫາຍ; `P2` `main` ເສຍ ຫຼື ການຖົດຖອຍທີ່ບໍ່ມີວິທີແກ້ຂັດ; `P3` ພຶດຕິກຳຜິດທີ່ມີວິທີແກ້ຂັດ; `P4` ຮອດ `P9` ວຽກທີ່ວາງແຜນໄວ້, ການປັບປຸງໃຫ້ດີຂຶ້ນ, ການເກັບລາຍລະອຽດ ແລະ ແນວຄິດໃນພາຍຫຼັງ), ແລະ ໃຫ້ນ້ຳໜັກຕາມປະລິມານແຮງງານ (`effort:low` ຮອດ `effort:max`).

1. **ຈອງ** issue ດ້ວຍຄວາມຄິດເຫັນກ່ອນຂຽນໂຄດ.
2. **ແຕກ branch** ຈາກ `main` ຫຼ້າສຸດ (`issue/<N>-<short-name>`).
3. **ແກ້ໄຂ** ມັນພ້ອມກັບການທົດສອບທີ່ຢືນຢັນການປ່ຽນແປງ, ແລະ ບັນທຶກທຸກການຕັດສິນໃຈທີ່ໄດ້ເຮັດໄວ້ໃນ `docs/decisions/<N>-<slug>.md`.
4. **ຜ່ານດ່ານ** ດ້ວຍ `cargo xtask gate quick`.
5. **ເປີດ pull request ສະບັບຮ່າງ** ທີ່ບອກວ່າປ່ຽນແປງຫຍັງ, ທົດສອບແນວໃດ, ຫຍັງທີ່ບໍ່ໄດ້ລອງໃຊ້, ມີແຖວ `Changelog:`, ແລະ ລົງທ້າຍດ້ວຍ `Fixes #N` (ຫຼື `Refs #N` ສຳລັບວຽກບາງສ່ວນ).
6. PR ຖືກໝາຍວ່າພ້ອມແລ້ວເມື່ອຜ່ານດ່ານຂອງມັນ, ຈາກນັ້ນຖືກ **ທົບທວນ** ໂດຍຜູ້ທົບທວນທີ່ບໍ່ໄດ້ຂຽນມັນ. `main` ໄດ້ຮັບການປົກປ້ອງ: ທຸກການປ່ຽນແປງເຂົ້າຮອດມັນຜ່ານ pull request, ດ້ວຍ merge commit ເທົ່ານັ້ນ.

PR ປະເພດ `fix`, `perf`, `refactor` ຫຼື `feat` ຈະ merge ເມື່ອການທົບທວນຂອງມັນບໍ່ມີບັນຫາ, ລວມທັງ PR ທີ່ທຳລາຍຄວາມເຂົ້າກັນໄດ້. ການປ່ຽນແປງບາງຢ່າງຍັງຕ້ອງລໍຖ້າຜູ້ດູແລໂຄງການ, ເຊັ່ນ ການປ່ຽນແປງທີ່ຜ່ອນຄາຍກົດຂອງຕົວແທນ AI, ແລະ pull request ບາງອັນຈາກພາຍນອກ.

## ການຕັດລຸ້ນເພື່ອອອກເຜີຍແຜ່

ການຕັດລຸ້ນດຳເນີນຕາມຂັ້ນຕອນ: ແຍກ, ດ່ານ, ຕິດແທັກ, merge ກັບຄືນ. `main` ຍັງຮັບ merge ຕໍ່ໄປໃນຂະນະທີ່ມັນດຳເນີນຢູ່.

1. **ລາຍການຂອງລຸ້ນ.** ຜູ້ດູແລໂຄງການຕັດສິນວ່າ issue ແລະ pull request ທີ່ເປີດຢູ່ອັນໃດຈະລວມໃນລຸ້ນທີ່ຕັດ. pull request ທຸກອັນໃນລາຍການທີ່ລຸ້ນທີ່ຕັດລໍຖ້າຢູ່, ລວມທັງອັນທີ່ທຳລາຍຄວາມເຂົ້າກັນໄດ້, ຕ້ອງ merge ເຂົ້າ `main` ກ່ອນ.
2. **ຈຸດແຍກ.** branch `release/vX.Y.0` ເລີ່ມຕົ້ນທີ່ commit ໜຶ່ງຂອງ `main`. ມັນຮັບ commit ຂອງການອອກລຸ້ນ ແລະ ສຳເນົາຂອງການແກ້ໄຂສຳລັບລຸ້ນທີ່ຕັດ. commit ຂອງການອອກລຸ້ນ: `cargo xtask decisions --version X.Y.0` ຮວບຮວມໄຟລ໌ການຕັດສິນໃຈເຂົ້າໃນ `RECOMMENDED.md`; ບັນທຶກການອອກລຸ້ນ, ແຖວໃນ `CHANGELOG.md`, ລາຍຊື່ຜູ້ປະກອບສ່ວນ ແລະ ໄຟລ໌ອ້າງອີງ (golden) ຂອງ snapshot ຖືກຂຽນຂຶ້ນ; ຈາກນັ້ນ `cargo xtask release --version X.Y.0 --no-tag --skip-gate` commit ການເພີ່ມເລກເວີຊັນ. ການແກ້ໄຂທີ່ລຸ້ນທີ່ຕັດຕ້ອງການ ຕ້ອງ merge ເຂົ້າ `main` ກ່ອນ ແລະ ຖືກສຳເນົາດ້ວຍ `git cherry-pick -x`.
3. **ດ່ານອອກລຸ້ນ.** workflow `cut.yml`, ຂັ້ນຕອນ `gate`, ດຳເນີນດ່ານລະດັບ release ເທິງ branch ຂອງການອອກລຸ້ນ ເທິງ runner ທີ່ໂຮສເອງ.
4. **PR ສຳລັບອອກລຸ້ນ** `chore(release): X.Y.0`, ຈາກ release branch ເຂົ້າສູ່ `main`. PR ນີ້ຈະຖືກກວດທານກ່ອນຕິດແທັກ ແລະ ຖືກພັກໄວ້ຈົນກວ່າຈະມີແທັກ.
5. **ຕິດແທັກ.** `cut.yml`, ຂັ້ນ `tag`, ຕິດແທັກ `vX.Y.0` ໃສ່ commit ລ່າສຸດຂອງ release branch ທີ່ຜ່ານດ່ານກວດແລ້ວ ແລະ ຕິດແທັກ `split/vX.Y.0` ໃສ່ຈຸດແຍກ, ແລ້ວເລີ່ມ `release.yml`. workflow ນັ້ນສ້າງແພັກເກດຂອງລຸ້ນ, ເຜີຍແຜ່ GitHub release ພ້ອມໄຟລ໌ແນບ, ແລະ ສ້າງ ແລະ ເຜີຍແຜ່ເວັບໄຊນີ້ຈາກ tree ດຽວກັນທີ່ຕິດແທັກໄວ້.
6. **ລວມກັບຄືນ.** ຫຼັງຈາກຕິດແທັກແລ້ວ, release pull request ຈະຖືກລວມເຂົ້າ `main` ດ້ວຍ merge commit.

ການອອກລຸ້ນແຕ່ລະເທື່ອຈະຂຽນທັບເວັບໄຊ, ດັ່ງນັ້ນເວັບໄຊຈຶ່ງເປັນເອກະສານຂອງລຸ້ນຫຼ້າສຸດສະເໝີ; ລຸ້ນເກົ່າຍັງຢູ່ໃນ[ໜ້າ releases](https://github.com/NeoTech/Camcraft/releases).

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
