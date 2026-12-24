+++
title = "5 ແກນແບບພ້ອມກັນ"
description = "ການຕັດດ້ວຍຂ້າງຂອງມີດ (swarf), ການຕັດຕາມການໄຫຼ (flow), ການກັດຕາມແນວຂອບຊິ້ນງານ ແລະ ການຕັດຫຍາບ ໂດຍທີ່ແກນເຄື່ອງມືເຄື່ອນທີ່: ມຸມນຳ, ການອຽງຂ້າງ ແລະ ຂີດຈຳກັດການອຽງ."
weight = 4
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

ໃນວຽກ 5-axis ພ້ອມກັນ **ແກນເຄື່ອງມືເຄື່ອນທີ່ທຽບກັບຊິ້ນສ່ວນ** ຂະນະທີ່ແກນເສັ້ນຊື່ເຄື່ອນຕາມ. ເຄື່ອງຈັກສາມາດໝູນຫົວ, ໝູນຊິ້ນວຽກ, ຫຼື ທັງສອງຢ່າງ. CamCraft ມີການດຳເນີນງານແປດຢ່າງສຳລັບວຽກນີ້: 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf, Advanced Swarf, Multi-Axis Rough, Multi-Axis Contour ແລະ Multi-Axis Deburr, ທັງໝົດຢູ່ໃນກຸ່ມ **Multi-axis**. ການຕັ້ງຄ່າ, ຄ່າເລີ່ມຕົ້ນ, ມຸມນຳ, ການອຽງຂ້າງ, ມຸມອຽງສູງສຸດ, ການຫຼີກລ່ຽງກ້ານມີດ ແລະ ການປະຕິເສດ ຂອງແຕ່ລະການດຳເນີນງານ ຢູ່ໃນເອກະສານອ້າງອີງ [ການດຳເນີນງານຫຼາຍແກນ](@/guide/multi-axis/operations-multiaxis.md). ໜ້ານີ້ກວມເອົາສິ່ງທີ່ເອກະສານອ້າງອີງນັ້ນບໍ່ໄດ້ກ່າວເຖິງ: ສິ່ງທີ່ເຄື່ອງຈັກ ແລະ post ຕ້ອງມີໃຫ້, ການກວດສອບ, ແລະ ສູດຂັ້ນຕອນໜຶ່ງ.

## ສິ່ງທີ່ຕ້ອງມີ

- ເຄື່ອງຈັກທີ່ອຽງໄດ້ສອງທິດທາງ: `tilthead.mch` ເປັນໄຟລ໌ດຽວທີ່ຈັດສົ່ງມາພ້ອມ ທີ່ມີແກນໝູນອຽງໄດ້ສອງແກນ. ໂຕະໝູນອຽງສອງຂ້າງ (trunnion) ຕົວຢ່າງ `ac-trunnion-mach4.mch` ອຽງດ້ວຍ A ແລະ ໝູນຊິ້ນສ່ວນດ້ວຍ C, ແຕ່ post ຂອງມັນ `mach4.cps` ປະຕິເສດການເຄື່ອນທີ່ພ້ອມກັນ. ໄຟລ໌ Doosan ແລະ microARC 4 ມີໂຕະ A ດຽວ, ຊຶ່ງສາມາດເຂົ້າເຖິງທ່າໄດ້ສະເພາະໃນລະນາບທີ່ຂວາງກັບ A; ການກວດສອບເຄື່ອງຈັກຈະປະຕິເສດທ່າທີ່ມັນເຂົ້າເຖິງບໍ່ໄດ້.
- post ທີ່ຂຽນ TCP: `fanuc.cps` ຫຼື `doosan-dnm.cps`. post ອື່ນໆທັງໝົດທີ່ຈັດສົ່ງມາພ້ອມ ບໍ່ມີໂໝດ 5-axis ພ້ອມກັນນີ້. post ຂອງ Tormach ແລະ Haas ຮອງຮັບວຽກ A ອ້ອມ X ແບບຕໍ່ເນື່ອງ, ຊຶ່ງເປັນອີກໂໝດໜຶ່ງ. post ຂອງ Mach4 ຮອງຮັບສະເພາະວຽກ AC ແບບ indexed ເທົ່ານັ້ນ. post ຂອງ Haas ຍັງຂຽນຊ່ວງການເຄື່ອນທີ່ພ້ອມກັນເທິງ trunnion A B ໂດຍບໍ່ໃຊ້ TCP ໄດ້ນຳ: ມັນຄິດໄລ່ຕຳແໜ່ງຂໍ້ຕໍ່ເອງ ແລະ ຂຽນໃນໂໝດເວລາປີ້ນກັບ G93 (ເບິ່ງ [Posting](@/guide/check-and-post/posting.md)).

## Checks (ການກວດສອບ)

ເບິ່ງ [ການກວດສອບ](@/guide/multi-axis/checks.md). ໂດຍຫຍໍ້: ການກວດສອບເຄື່ອງຈັກຕັດສິນການເຄື່ອນທີ່ແບບມີທ່າທຽບກັບໄລຍະເຄື່ອນທີ່ຂອງແກນໝູນ, ກົດການເຂົ້າເຖິງຂອງເຄື່ອງມືອຽງຕັດສິນກ້ານມີດ ແລະ ຕົວຈັບມີດຕັດ ທຽບກັບຊິ້ນສ່ວນ ແລະ ຕົວຈັບຊິ້ນວຽກ, ແລະ ການຈຳລອງວັດສະດຸດິບບໍ່ຕັດສິນໂປຣແກຣມທີ່ມີທ່າ.

## ສູດຂັ້ນຕອນ: ການສຳເລັດຮູບຝາແບບ ruled ດ້ວຍ Swarf

1. ຕິດຕັ້ງ `tilthead.mch` ກັບ `fanuc.cps` ຫຼື `doosan-dnm.cps`.
2. ນຳເຂົ້າຊິ້ນສ່ວນທີ່ມີຝາແບບ ruled (ຝາຂ້າງແບບໃບພັດ ຫຼື ແບບຮຽວ).
3. ເພີ່ມ **Swarf** ດ້ວຍເຄື່ອງມືຕັດປາຍດັງບານ (ball-nose). ໃຫ້ມຸມນຳ ແລະ ການອຽງຂ້າງເປັນສູນ, ຕັ້ງ Max tilt ເປັນ 90, ແລະ ປະ **Stepover** ໃຫ້ຫວ່າງ ເພື່ອໃຫ້ Cusp height ເປັນຕົວກຳນົດຄ່າ.
4. ສັ່ງໃຫ້ມັນເຮັດວຽກ. ຖ້າໂມເດວໂຄ້ງສອງທິດທາງ, ຂໍ້ຄວາມປະຕິເສດຈະບອກຊື່ຂອງມັນ; ໃຫ້ໃຊ້ **5-Axis Parallel** ແທນ.
5. ສ້າງ G-code (post), ຈາກນັ້ນອ່ານຜົນການກວດສອບເຄື່ອງຈັກ ແລະ ຄຳເຕືອນຕ່າງໆກ່ອນຕັດ.

## ຍັງບໍ່ໄດ້ຮອງຮັບ

- ການຫຼີກລ່ຽງຈຸດ singularity ແບບທົ່ວໄປ ສຳລັບການຈັດຮູບແບບເຄື່ອງຈັກໃດກໍໄດ້. ຕົວຄິດໄລ່ຂໍ້ຕໍ່ A/B ທີ່ຮອງຮັບ ຮັກສາສະຖານະກ່ອນໜ້າຂອງມັນໄວ້ ແລະ ປະຕິເສດການພິກສະລັບກິ່ງຄຳຕອບຂະນະຕັດ, ແຕ່ບໍ່ໄດ້ຈຳລອງພະລະສາດຂອງແກນໝູນຂອງຕົວຄວບຄຸມທຸກຕົວ.
- ການຈຳລອງການປະທະກັນຂອງໂຕເຄື່ອງຈັກແບບຄົບຖ້ວນ. ຮູບຊົງ spindle ທີ່ລະບຸໄວ້ມີສ່ວນຮ່ວມໃນການກວດສອບຕົວຈັບຊິ້ນວຽກ; ສິ່ງນັ້ນບໍ່ໄດ້ພິສູດວ່າມີຊ່ອງຫວ່າງພຽງພໍສຳລັບຫົວເຄື່ອງ, ໂຕະ, ສາຍເຄເບິນ ຫຼື ສ່ວນປະກອບອື່ນໆທຸກອັນ.
- ການຕັດສິນໂປຣແກຣມທີ່ມີທ່າ ໃນການຈຳລອງວັດສະດຸດິບ.

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
