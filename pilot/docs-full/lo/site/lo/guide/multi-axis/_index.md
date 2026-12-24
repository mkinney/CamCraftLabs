+++
title = "ຫຼາຍແກນ"
description = "ວຽກຫຼາຍແກນແບບ indexed (ໝຸນໄປມຸມທີ່ກຳນົດ) ແລະ ແບບພ້ອມກັນ: CamCraft ເຮັດຫຍັງສຳລັບແຕ່ລະປະເພດ, ວິທີຕັ້ງຄ່າ, ແລະ ມີຫຍັງຖືກກວດສອບ."
sort_by = "weight"
weight = 5
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

ການກັດກຶງຫຼາຍແກນ ເພີ່ມແກນໝູນເຂົ້າໃສ່ສາມແກນເສັ້ນຊື່. ພາກນີ້ກວມເອົາວຽກຫຼາຍແກນສີ່ປະເພດ, ສິ່ງທີ່ CamCraft ເຮັດສຳລັບແຕ່ລະປະເພດ, ສິ່ງທີ່ທ່ານຕັ້ງຄ່າ, ແລະ ສິ່ງທີ່ມັນກວດກ່ອນທີ່ໂປຣແກຣມຈະ post. ມັນອະທິບາຍໂປຣແກຣມໃນ `main` ແລະ ບອກຢ່າງຊັດເຈນວ່າຄຸນສົມບັດໃດຍັງບໍ່ມີ.

| ປະເພດ | ແກນໝູນ | CamCraft ເອີ້ນມັນວ່າຫຍັງ | ໜ້າ |
|---|---|---|---|
| 4 ແກນແບບ indexed (3+1) | ແກນໝູນໜຶ່ງແກນໝຸນໄປມຸມຄົງທີ່, ແລ້ວທຳການຕັດແບບ 3 ແກນ | ລະນາບອຽງ (3+2) ທີ່ມີແຕ່ມຸມ A | [ວຽກແບບ indexed](@/guide/multi-axis/indexed.md) |
| 5 ແກນແບບ indexed (3+2) | ແກນໝູນສອງແກນຄ້າງທິດທາງຄົງທີ່ໄວ້, ແລ້ວທຳການຕັດແບບ 3 ແກນ | ລະນາບອຽງ (3+2) ທີ່ມີ A ແລະ B | [ວຽກແບບ indexed](@/guide/multi-axis/indexed.md) |
| 4 ແກນແບບຕໍ່ເນື່ອງ | ແກນໝູນໜຶ່ງແກນໝູນໃນຂະນະຕັດ | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 ແກນແບບຕໍ່ເນື່ອງ](@/guide/multi-axis/continuous-4-axis.md) |
| 5 ແກນແບບພ້ອມກັນ | ທຸກແກນເຄື່ອນທີ່ພ້ອມກັນ | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 ແກນແບບພ້ອມກັນ](@/guide/multi-axis/simultaneous-5-axis.md) |

ອ່ານ [ເຄື່ອງຈັກ, kinematics ແລະ TCP](@/guide/multi-axis/machines-and-tcp.md) ກ່ອນ: ແຟ້ມຂໍ້ມູນເຄື່ອງຈັກທີ່ທ່ານໂຫຼດໃຊ້ ຈະຕັດສິນວ່າຫຍັງໄດ້ຮັບອະນຸຍາດ, ແລະ ຕົວແປງ post ທີ່ທ່ານເລືອກ ຈະຕັດສິນວ່າການເຄື່ອນທີ່ແບບອຽງຈະ post ໄດ້ ຫຼື ບໍ່. ລາຍການ [ການກວດສອບ](@/guide/multi-axis/checks.md) ບອກວ່າຫຍັງຖືກປະຕິເສດ ແລະ ຫຍັງພຽງແຕ່ເຕືອນ.

## ເຄື່ອງຈັກທີ່ຈັດສົ່ງມາພ້ອມແກນໝູນ

ໃນບັນດາແຟ້ມຂໍ້ມູນເຄື່ອງຈັກໃນ `assets/machines/`, ມີຫົກແຟ້ມທີ່ລະບຸແກນໝູນ. ເຄື່ອງຈັກອື່ນທັງໝົດທີ່ຈັດສົ່ງມາແມ່ນ 3 ແກນ (ຫຼື ເຄື່ອງກຶງ).

| ແຟ້ມຂໍ້ມູນເຄື່ອງຈັກ | ແກນໝູນ | ໝາຍເຫດ |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + ໂຕະໝູນ) | A ໝູນຮອບ X, ໄລຍະເຄື່ອນທີ່ຂອງແກນຈາກ -360000 ຫາ 360000 ອົງສາ, ບໍ່ມີ `nose_to_axis` | ແກນ A ແບບໂຕະ. ໃຊ້ຄູ່ກັບ `doosan-dnm.cps`. ແຄັດຕາລັອກບໍ່ໄດ້ໃຫ້ຄ່າ nose-to-axis, ດັ່ງນັ້ນທຸກຂັ້ນຕອນການຕັດຈະປະຕິເສດ ຈົນກວ່າການຕັ້ງຄ່າຈະລະບຸຄ່າຂອງຕົນເອງ (`SetSetupNoseToAxis`). ເຄື່ອງຈັກ 3 ແກນແບບທຳມະດາແມ່ນ `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A ໝູນຮອບ X, ບໍ່ໄດ້ລະບຸຂີດຈຳກັດໄລຍະເຄື່ອນທີ່ຂອງແກນ A, `nose_to_axis` 10.6 ນິ້ວ | ແກນ A ແບບໂຕະ. ໃຊ້ຄູ່ກັບ `tormach.cps`, ເຊິ່ງໝຸນ A ໄປມຸມທີ່ກຳນົດ (index) ແລະ post A ທີ່ໝູນພາຍໃນການດຳເນີນງານ (`G93`). ແຟ້ມລະບຸອັດຕາຂອງ A ເປັນ 360 ອົງສາຕໍ່ນາທີ. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A ໝູນຮອບ X (`table_rh`), ບໍ່ໄດ້ລະບຸຂີດຈຳກັດໄລຍະເຄື່ອນທີ່ຂອງແກນ A, `nose_to_axis` 457.6 mm | ແກນ A ແບບໂຕະ. ໃຊ້ຄູ່ກັບ `haas.cps`, ເຊິ່ງໝຸນ A ໄປມຸມທີ່ກຳນົດ (index) ແລະ post A ທີ່ໝູນພາຍໃນການດຳເນີນງານ (`G93`). ແຟ້ມລະບຸອັດຕາຂອງ A ເປັນ 4500 ອົງສາຕໍ່ນາທີ. ເຄື່ອງຈັກ 3 ແກນແບບທຳມະດາແມ່ນ `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 ແກນ ແບບຫົວອຽງ) | A ໝູນຮອບ X ແລະ B ໝູນຮອບ Y, ແຕ່ລະແກນ -120 ຫາ 120 ອົງສາ, ເປັນແກນທີ່ຮັບຫົວເຄື່ອງ | ການອຽງແບບ head-head (ສອງແກນຢູ່ທີ່ຫົວ). ເປັນເຄື່ອງຈັກ 5 ແກນໃນຊຸດນີ້. |
| `ac-trunnion-mach4.mch` (ໂຕະໝູນອຽງສອງຂ້າງ AC 5 ແກນ (Mach4, ຕົວຢ່າງ)) | A ໝູນຮອບ X, -120 ຫາ 30 ອົງສາ, ຮັບ C ທີ່ໝູນຮອບ Z, -720 ຫາ 720 ອົງສາ | ໂຕະໝູນອຽງສອງຂ້າງແບບ table-table ສຳລັບ `mach4.cps`, ໂດຍບໍ່ມີການຄວບຄຸມປາຍເຄື່ອງມື. ນີ້ເປັນຕົວຢ່າງ: ທຸກຕົວເລກຖືກສົມມຸດຂຶ້ນ, ດັ່ງນັ້ນໃຫ້ແທນຄ່າໄລຍະເຄື່ອນທີ່ຂອງແກນ, ຈຸດໝຸນຂອງ A ແລະ ໄລຍະຫຍັບຂອງ C ດ້ວຍຄ່າທີ່ວັດຈາກເຄື່ອງຈັກຂອງທ່ານ. |
| `millturn.mch` (Multitasking 5 ແກນ) | C ໝູນຮອບ Z, -360 ຫາ 360 ອົງສາ | ເຄື່ອງກັດ-ກຶງ (mill-turn) (ມີເຄື່ອງມືໝຸນດ້ວຍກຳລັງຂັບ); ແກນ C ບໍ່ເຮັດໃຫ້ສິ່ງໃດອຽງ. |

ເພື່ອເພີ່ມແກນໝູນໃສ່ແຟ້ມຂໍ້ມູນເຄື່ອງຈັກຂອງທ່ານເອງ, ໃຫ້ເຮັດຕາມ [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): ລະບຸພາກສ່ວນແກນໝູນພ້ອມທິດທາງ `axis` ຂອງມັນ, ຄ່າ `travel` ເປັນອົງສາ, ແລະ (ສຳລັບໂຕະທີ່ໝູນຊິ້ນວຽກ) ຄ່າ `nose_to_axis` ຂອງມັນ.

## ໜ້າທີ່ກ່ຽວຂ້ອງ

- ວຽກແບບ indexed ຄົບຖ້ວນເທິງ Tormach 770MX ແລະ microARC 4, ຕັ້ງແຕ່ໂມເດວຈົນເຖິງໂປຣແກຣມທີ່ post ອອກແລ້ວ, ຢູ່ໃນ [ຊິ້ນສ່ວນ 4 ແກນທຳອິດຂອງທ່ານ](@/guide/getting-started/first-4axis-part.md).
- ວຽກແບບຕໍ່ເນື່ອງເທິງເຄື່ອງຈັກດຽວກັນ, ຕັ້ງແຕ່ໂມເດວຈົນເຖິງໂປຣແກຣມທີ່ post ອອກແລ້ວ ແລະ ການຕັດອາກາດ, ຢູ່ໃນ [ໂປຣແກຣມ 4 ແກນແບບຕໍ່ເນື່ອງທຳອິດຂອງທ່ານ](@/guide/getting-started/first-continuous-4axis-part.md).
- ເອກະສານອ້າງອີງລາຍການດຳເນີນງານ ສຳລັບການດຳເນີນງານຫຼາຍແກນ ຢູ່ໃນ [ການດຳເນີນງານຫຼາຍແກນ](@/guide/multi-axis/operations-multiaxis.md).
- ຄວາມໝາຍຂອງປະເພດເຄື່ອງຈັກແຕ່ລະປະເພດຕໍ່ການຕັ້ງຄ່າ ແລະ ການດຳເນີນງານ ຢູ່ໃນ [ປະເພດເຄື່ອງຈັກ](@/guide/check-and-post/machines.md).
- ຖ້າການ post ຖືກປະຕິເສດ, ເບິ່ງ [ການອ່ານຂໍ້ຄວາມປະຕິເສດ](@/guide/reference/refusals.md).

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
