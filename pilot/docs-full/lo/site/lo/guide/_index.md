+++
title = "ຄູ່ມືຜູ້ໃຊ້"
description = "ຕິດຕັ້ງ CamCraft, ຕັ້ງຄ່າວຽກ, ເພີ່ມການດຳເນີນງານ ແລະ ແປງເປັນ G-code (post)."
sort_by = "weight"
weight = 1
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

ເລີ່ມຕົ້ນທີ່ນີ້: [ຕິດຕັ້ງ](@/guide/getting-started/install.md) → [ການໃຊ້ງານຄັ້ງທຳອິດ](@/guide/getting-started/first-run.md) → [ການຕັ້ງຄ່າ](@/guide/set-up/setups.md) → [ການດຳເນີນງານ](@/guide/operations/_index.md) → [ກວດສອບ](@/guide/check-and-post/_index.md) → [ແປງເປັນ G-code (post)](@/guide/check-and-post/posting.md).

ຫາກທ່ານຫາກໍເລີ່ມຮຽນ CNC, ຫຼື ບໍ່ແນ່ໃຈວ່າຕ້ອງໃຊ້ໄຟລ໌ໃດ ຫຼື post ໃດ? ໃຫ້ອ່ານ [ຈາກໂມເດວສູ່ເຄື່ອງຈັກ](@/guide/model-to-machine.md) ກ່ອນ. ໜ້ານັ້ນສະແດງຫ້າຂັ້ນຕອນຈາກ CAD ໄປຫາເຄື່ອງຈັກ ແລະ ອະທິບາຍວ່າແຟ້ມຂໍ້ມູນເຄື່ອງຈັກ ແລະ post ແຕກຕ່າງກັນແນວໃດ.

ພາກຕ່າງໆຂ້າງລຸ່ມນີ້ຕິດຕາມວຽກໜຶ່ງ ຕັ້ງແຕ່ໂມເດວທຳອິດຈົນຮອດໂປຣແກຣມ NC. ໃຊ້ເມນູນຳທາງຂອງຄູ່ມືເພື່ອຊອກຫາຂັ້ນຕອນຂອງວຽກ ຫຼື ໜ້າອ້າງອີງ.

ພາກ [ພື້ນຖານ CAM](@/guide/fundamentals/_index.md) ອະທິບາຍຫຼັກການການກັດກຶງທີ່ຢູ່ເບື້ອງຫຼັງຂັ້ນຕອນເຫຼົ່ານີ້: ອັດຕາປ້ອນ ແລະ ຄວາມໄວ, ເຄື່ອງມື, ກົນລະຍຸດ, ຄວາມແຂງແກ່ນ, ຂີ້ເຫຼັກ, ຄຸນນະພາບຜິວ (surface finish), ການທົດລອງພິສູດໂປຣແກຣມ ແລະ post.

ສຳລັບວິທີເຮັດວຽກແຕ່ລະຢ່າງ (ການຕັດໜ້າຊິ້ນວຽກໃຫ້ຮາບພຽງ, ການເຮັດຊິ້ນວຽກໃຫ້ໄດ້ສາກດ້ວຍການຕັ້ງຄ່າສອງເທື່ອ, ຮ່ອງ pocket, ຮູ, ເຄື່ອງກຶງ, ການ post ຄືນໃໝ່) ໃຫ້ເບິ່ງ [ຂັ້ນຕອນການເຮັດວຽກທົ່ວໄປ](@/guide/getting-started/workflows.md).

[ເຄື່ອງມື ແລະ ຄັງຂໍ້ມູນເຄື່ອງມື](@/guide/set-up/tools.md) ກວມເອົາການສ້າງເຄື່ອງມື, ຕົວຈັບມີດຕັດ, ຕົວເຄື່ອງມືແບບໂມດູນ (modular bodies), ໝາຍເລກໃນຕົວຄວບຄຸມ, ແລະ ການນຳເຂົ້າ ແລະ ສົ່ງອອກຄັງຂໍ້ມູນ.

[ການໃຊ້ AI ກັບ CamCraft](@/guide/automate/ai.md) ອະທິບາຍການຕັ້ງຄ່າຜູ້ໃຫ້ບໍລິການ, agent ພາຍນອກ, ຕົວຢ່າງວຽກ CAM ທີ່ເຮັດໃຫ້ເບິ່ງ, ການຍົກເລີກການແກ້ໄຂຂອງແຕ່ລະຮອບ AI ແລະ ການຢືນຢັນການ post.

[ອະພິທານສັບ](@/guide/reference/glossary.md) ໃຫ້ນິຍາມຄຳສັບທີ່ CamCraft ໃຊ້, ເຊັ່ນ: ການຕັ້ງຄ່າ, ຈຸດສູນຂອງຊິ້ນວຽກ (work offset), stale (ລ້າສະໄໝ), ມີດຕັດກິນເຂົ້າຊິ້ນສ່ວນເກີນ (gouge) ແລະ ການປະຕິເສດ (refusal), ພ້ອມທັງມີລິ້ງຈາກແຕ່ລະຄຳໄປຫາໜ້າຂອງມັນ.

ພາກ [ຫຼາຍແກນ](@/guide/multi-axis/_index.md) ກວມເອົາ 3+1 ແລະ 3+2 ແບບ indexed, 4 ແກນແບບຕໍ່ເນື່ອງ, 5 ແກນແບບພ້ອມກັນ, TCP ແລະ ການກວດສອບຂອງແຕ່ລະແບບ.

ຕິດຂັດຍ້ອນຂໍ້ຄວາມໃດໜຶ່ງບໍ? ເບິ່ງ [ການແກ້ໄຂບັນຫາ](@/guide/reference/troubleshooting.md).

ຕ້ອງການສະໜັບສະໜູນໂຄງການບໍ? ເບິ່ງ[ພາກສະໜັບສະໜູນ CamCraft](@/guide/reference/faq.md#support-camcraft) ໃນ FAQ.

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2F_index.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2F_index.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
