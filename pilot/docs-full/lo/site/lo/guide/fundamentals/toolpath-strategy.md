+++
title = "ຍຸດທະສາດເສັ້ນທາງເຄື່ອງມື"
description = "ການຕັດຫຍາບແບບປັບຕົວ (adaptive) ແລະ ແບບທຳມະດາ, ການກັດຕາມທິດທາງປ້ອນ (climb) ແລະ ການກັດແບບທຳມະດາ, ຍຸດທະສາດການສຳເລັດຮູບ ແລະ ການຕັດວັດສະດຸທີ່ເຫຼືອ (rest machining)."
weight = 3
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

## ຫຼັກການ

**ການຕັດຫຍາບແບບທຳມະດາ** ເອົາວັດສະດຸອອກຈາກຮ່ອງປິດ (pocket) ເປັນວົງຂະໜານ ຫຼື ເສັ້ນທາງຂະໜານໄປກັບ (raster). ຢູ່ມຸມ ແລະ ເມື່ອວົງປິດ, ເຄື່ອງມືຈະສຳຜັດວັດສະດຸຫຼາຍຂຶ້ນຢ່າງກະທັນຫັນ, ດັ່ງນັ້ນພາລະຈຶ່ງພຸ່ງສູງ. ຕ້ອງກຳນົດອັດຕາປ້ອນ ແລະ ຄວາມເລິກຕາມຈຸດທີ່ໜັກທີ່ສຸດ.

**ການຕັດຫຍາບແບບປັບຕົວ (adaptive, ການສຳຜັດຄົງທີ່)** ຈັດຮູບເສັ້ນທາງເພື່ອໃຫ້ການສຳຜັດວັດສະດຸຂອງເຄື່ອງມືຢູ່ໃກ້ຂີດຈຳກັດທີ່ກຳນົດໄວ້ທຸກບ່ອນ, ໂດຍໃຊ້ເສັ້ນໂຄ້ງແທນການລ້ຽວແຫຼມ. ເນື່ອງຈາກພາລະຄົງທີ່, ມັນຊ່ວຍໃຫ້ເຮັດການຕັດຕາມແນວແກນໄດ້ເລິກກວ່າ ແລະ ໃຊ້ອັດຕາປ້ອນສູງກວ່າ, ແລະ ກະຈາຍການສຶກຫຼໍໄປຕະຫຼອດຄວາມຍາວສ່ວນຕັດ.

**ການກັດຕາມທິດທາງປ້ອນ (climb) ທຽບກັບການກັດແບບທຳມະດາ.** ໃນການກັດແບບ climb, ເຄື່ອງມືໝູນໄປທາງດຽວກັບການປ້ອນຢູ່ຈຸດສຳຜັດ: ຂີ້ເຫຼັກເລີ່ມໜາ ແລະ ຈົບບາງ. ໂດຍທົ່ວໄປມັນໃຫ້ຜິວສຳເລັດຮູບດີກວ່າ ແລະ ຖູໜ້ອຍກວ່າ, ແລະ ດຶງເຄື່ອງມືເຂົ້າໄປໃນການຕັດ, ດັ່ງນັ້ນມັນຕ້ອງການເຄື່ອງຈັກທີ່ບໍ່ມີ backlash. ການກັດແບບທຳມະດາເລີ່ມບາງ ແລະ ຈົບໜາ, ແລະ ຍູ້ເຄື່ອງມືອອກ. ການຕັດຫຍາບຊັ້ນຜິວແຂງ (scale) ບາງຄັ້ງກໍເໝາະກັບແບບນີ້ຫຼາຍກວ່າ. ໂດຍປົກກະຕິຄ່າເລີ່ມຕົ້ນແມ່ນ climb.

**ການເລືອກຍຸດທະສາດການສຳເລັດຮູບຕາມພື້ນຜິວ.** ຝາຊັນເໝາະກັບການຜ່ານທີ່ຕາມລະດັບ Z ຄົງທີ່ (waterline). ບໍລິເວນທີ່ຄ້ອຍໜ້ອຍ ແລະ ຮາບ ເໝາະກັບການຜ່ານທີ່ຕາມພື້ນຜິວແບບ raster, ເພາະໃນການຜ່ານແບບ waterline ໄລຍະຫ່າງຈະກວ້າງຂຶ້ນເມື່ອພື້ນຜິວຮາບລົງ. ພື້ນເໝາະກັບການຜ່ານຮາບຄັ້ງດຽວ. ຊິ້ນສ່ວນ 3D ສ່ວນຫຼາຍຕ້ອງໃຊ້ທັງສອງ: ແບ່ງຕາມຄວາມຊັນ, ເພື່ອໃຫ້ແຕ່ລະຍຸດທະສາດເຮັດການຕັດພື້ນຜິວທີ່ມັນເຮັດໄດ້ດີ.

**ການຕັດວັດສະດຸທີ່ເຫຼືອ (rest machining).** ຫຼັງຈາກໃຊ້ເຄື່ອງມືໃຫຍ່, ວັດສະດຸຍັງຄົງຢູ່ຕາມມຸມ ແລະ ບໍລິເວນແຄບ. ການດຳເນີນງານຕໍ່ມາທີ່ໃຊ້ເຄື່ອງມືນ້ອຍກວ່າ ສາມາດຈຳກັດໃຫ້ເຮັດສະເພາະບໍລິເວນເຫຼົ່ານັ້ນ ແທນການຕັດທຸກຢ່າງຄືນໃໝ່.

## ສິ່ງທີ່ CamCraft ເຮັດ

- **Adaptive** ແມ່ນການດຳເນີນງານຊະນິດໜຶ່ງ (2D). **Method** ຂອງມັນໃຫ້ເລືອກ **Spiral** ຫຼື **Trochoidal**, ໂດຍມີ **Optimal load** ແລະ **Stock to leave** ຢູ່ແຖບ Passes. ວິທີ Trochoidal ຍັງມີ **Max engagement**, **Loop width** ແລະ **Return** (**Auto**, **Microlift** ຫຼື **Retract**) ໃຫ້ເລືອກນຳ. **Forward step** ເປັນຂອງການດຳເນີນງານ Trochoidal Slot ທີ່ແຍກຕ່າງຫາກ. ການດຳເນີນງານ 3D pocket ກໍມີກົນລະຍຸດແບບປັບຕົວສຳລັບແຕ່ລະລະດັບເຊັ່ນກັນ.
- **Climb milling** ແມ່ນຊ່ອງໝາຍຕິກຢູ່ແຖບອັດຕາປ້ອນ (Feeds) ຂອງການດຳເນີນງານປະເພດກັດ (milling).
- **3D Finish** ມີ Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph ແລະ Flow ໃຫ້ເລືອກ. **Steep and shallow** ແບ່ງພື້ນຜິວຕາມຄວາມຊັນ, ໂດຍມີຕົວເລືອກກຳນົດສຳລັບແຕ່ລະຝັ່ງ.
- **Rest roughing** ແມ່ນຊ່ອງໝາຍຕິກຢູ່ການດຳເນີນງານ 3D pocket: ຊຸດຮອບກັດປິດທ້າຍແບບຂັ້ນໄດ (closing ladder) ຈະເຮັດການຕັດວັດສະດຸທີ່ການກັດແຕ່ລະລະດັບເຫຼືອຄ້າງໄວ້. ລະຫວ່າງການຕັ້ງຄ່າຕ່າງໆ, ສາມາດສົ່ງຕໍ່ວັດສະດຸດິບຈາກການຕັ້ງຄ່າກ່ອນໜ້າ ເພື່ອໃຫ້ການກວດສອບພາຍຫຼັງເຫັນສິ່ງທີ່ການຕັ້ງຄ່າກ່ອນນັ້ນເຫຼືອໄວ້.
- ການສຳເລັດຮູບແບບ Pencil ແລ່ນໄປຕາມມຸມເວົ້າທີ່ມີດຫົວມົນອ້າງອີງຂະໜາດໃຫຍ່ກວ່າເຫຼືອຄ້າງໄວ້.

ລາຍການຊະນິດທັງໝົດ ແລະ ການຕັ້ງຂອງແຕ່ລະຊະນິດຢູ່ໃນໜ້າ [ການດຳເນີນງານ](@/guide/operations/_index.md); ການຈັດລຳດັບຂອງພວກມັນອະທິບາຍໄວ້ໃນ [ລຳດັບການດຳເນີນງານ](@/guide/check-and-post/order-of-operations.md).

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
