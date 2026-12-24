+++
title = "ສ້າງໃໝ່ທັງໝົດຈາກ agent"
description = "ສ້າງເສັ້ນທາງເດີນຂອງເຄື່ອງມືທຸກອັນຂອງໂປຣແກຣມຄືນໃໝ່ຜ່ານ MCP, ເປັນຂັ້ນຕອນຍົກເລີກ (undo) ດຽວ."
weight = 4
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

agent ທີ່ເຊື່ອມຕໍ່ກັບ [ເຊີບເວີ MCP](@/guide/automate/mcp.md) ສາມາດສ້າງໂປຣແກຣມທັງໝົດຄືນໃໝ່ໄດ້, ຄືກັບ **Regenerate all** ໃນແອັບ:

```
generate { "all": true }
```

- ການດຳເນີນງານທຸກອັນຂອງໂປຣແກຣມຈະຖືກສ້າງຄືນໃໝ່ຕາມລຳດັບຂອງໂປຣແກຣມ, ບໍ່ວ່າຈະເປັນປັດຈຸບັນແລ້ວ ຫຼື ບໍ່.
- ການເອີ້ນທັງໝົດເປັນຂັ້ນຕອນຍົກເລີກດຽວ: `undo` ຄັ້ງດຽວຈະຄືນຜົນກ່ອນໜ້ານີ້ທັງໝົດ.
- ການດຳເນີນງານທີ່ຖືກປະຕິເສດບໍ່ໄດ້ຢຸດການເອີ້ນ. ຂໍ້ຄວາມຜິດພາດຈະລະບຸຊື່ການດຳເນີນງານທີ່ຖືກປະຕິເສດແຕ່ລະອັນ, ອັນລະໜຶ່ງແຖວ, ຈາກນັ້ນ `generated: A, B` ພ້ອມກັບການດຳເນີນງານທີ່ສ້າງແລ້ວ.
- ບໍ່ສາມາດໃຫ້ `all` ພ້ອມກັບ `name` ໄດ້. `all: false` ຄືກັນກັບ `generate` ທຳມະດາ, ເຊິ່ງຂ້າມການດຳເນີນງານທີ່ເປັນປັດຈຸບັນແລ້ວ.

ໃນໂໝດ **Headless** (`camcraft-cli mcp`) ການເອີ້ນຈະເຮັດວຽກຢູ່ຕົວປະມວນຜົນເບື້ອງຫຼັງ, ເທື່ອລະໜຶ່ງການດຳເນີນງານ, ແລະ ບໍ່ຂຽນຫຍັງເລີຍຈົນກວ່າອັນສຸດທ້າຍຈະສຳເລັດ:

- `notifications/cancelled` ສຳລັບການເອີ້ນນັ້ນ ຈະປະເອກະສານໄວ້ຄືເດີມ.
- ການແກ້ໄຂ ຫຼື ການຍົກເລີກ (undo) ໃນຂະນະທີ່ມັນກຳລັງເຮັດວຽກ ຈະຖິ້ມການເອີ້ນທັງໝົດ (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- `generate` ຄັ້ງທີສອງຈະຖືກປະຕິເສດໃນຂະນະທີ່ມັນກຳລັງເຮັດວຽກ.

ໃນໂໝດເຊື່ອມຕໍ່ (`--connect`) ການເອີ້ນຈະເຮັດວຽກແບບ synchronous.

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
