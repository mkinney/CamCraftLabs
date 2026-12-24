+++
title = "ຄຳຖາມທີ່ພົບເລື້ອຍ"
description = "ຄຳຕອບດ່ວນ ແລະ ບ່ອນຂໍຄວາມຊ່ວຍເຫຼືອ."
weight = 7
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

## CamCraft ເປີດບໍ່ຂຶ້ນໃນ Windows, ຫຼື ຄອມພິວເຕີຂອງຂ້ອຍຄ້າງ. ຂ້ອຍຄວນລອງເຮັດຫຍັງ?

ໃຫ້ເລີ່ມຈາກ [ການແກ້ໄຂບັນຫາໃນ Windows](@/guide/reference/windows-troubleshooting.md). ໜ້ານັ້ນອະທິບາຍທາງເລືອກຂອງລະບົບກຣາຟິກເບື້ອງຫຼັງ, ການກວດສອບຄອມພິວເຕີທີ່ຄ້າງ, ແລະ ສິ່ງທີ່ຄວນໃສ່ໃນລາຍງານບັນຫາ. ຖ້າ CamCraft ສະແດງຂໍ້ຄວາມປະຕິເສດ, ໃຫ້ຊອກຫາຂໍ້ຄວາມນັ້ນໃນ [ການແກ້ໄຂບັນຫາ](@/guide/reference/troubleshooting.md).

## ໂປຣແກຣມທີ່ຂ້ອຍ post ອອກມາ ເບິ່ງຜິດປົກກະຕິໃນໂປຣແກຣມເບິ່ງ G-code ອອນລາຍ

ກ່ອນອື່ນ ໃຫ້ປຽບທຽບໂປຣແກຣມກັບມຸມເບິ່ງເສັ້ນທາງເດີນຂອງເຄື່ອງມືໃນ CamCraft. ຖ້າມຸມເບິ່ງເສັ້ນທາງເດີນຂອງເຄື່ອງມືຖືກຕ້ອງ, ໃຫ້ກວດການຕັ້ງຄ່າຂອງໂປຣແກຣມເບິ່ງຂອງທ່ານ ກ່ອນທີ່ຈະລາຍງານຂໍ້ຜິດພາດຂອງ post:

- **ໂໝດເຄື່ອງກຶງ ຫຼື ໂໝດເສັ້ນຜ່ານສູນກາງ**: ໃຫ້ປິດໂໝດເຄື່ອງກຶງ/ເສັ້ນຜ່ານສູນກາງ ສຳລັບໂປຣແກຣມກັດ (ຕົວຢ່າງ, **Diameter Mode (Lathe)** ໃນ NC Viewer ຈະຫານຄ່າ X ເປັນເຄິ່ງໜຶ່ງ ແລະ ເຮັດໃຫ້ເສັ້ນໂຄ້ງບິດເບືອນ).
- **ຫົວໜ່ວຍ**: ໃຫ້ຫົວໜ່ວຍຂອງໂປຣແກຣມເບິ່ງ (`mm` ຫຼື `inch`) ກົງກັບຜົນອອກຂອງ post ຂອງທ່ານ.
- **ໂໝດຈຸດໃຈກາງເສັ້ນໂຄ້ງ**: ໃຫ້ຕັ້ງ `G90.1` (ແບບສຳບູນ) ຫຼື `G91.1` (ແບບເພີ່ມຄ່າ) ໃຫ້ກົງກັບສິ່ງທີ່ post ສົ່ງອອກມາ.

ຖ້າກວດການຕັ້ງຄ່າເຫຼົ່ານັ້ນແລ້ວ ໂປຣແກຣມຍັງເບິ່ງຜິດປົກກະຕິ, ໃຫ້ໃສ່ຊື່ post, ໄຟລ໌ໂຄງການ, ແລະ G-code ທີ່ post ອອກມາ ໃນລາຍງານຂໍ້ຜິດພາດຂອງທ່ານ.

<a id="support-camcraft"></a>

## ສະໜັບສະໜູນ CamCraft

ສະໜັບສະໜູນ CamCraft ຜ່ານ [GitHub Sponsors](https://github.com/sponsors/NeoTech) ຫຼື [ບໍລິຈາກຜ່ານ Ko-fi](https://ko-fi.com/camcraft).

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
