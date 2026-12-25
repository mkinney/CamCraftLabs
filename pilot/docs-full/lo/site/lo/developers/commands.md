+++
title = "ຄຳສັ່ງ ແລະ ການຍົກເລີກການກະທຳ"
description = "ການປ່ຽນແປງທຸກຢ່າງໃນເອກະສານແມ່ນຄຳສັ່ງທີ່ຍົກເລີກໄດ້."
weight = 2
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

## ທຸກຢ່າງແມ່ນຄຳສັ່ງ

ການປ່ຽນແປງເອກະສານບໍ່ເຄີຍແມ່ນການຂຽນຄ່າລົງ field ໂດຍກົງຈາກ UI. ມັນແມ່ນ **ຄຳສັ່ງ**: ຄ່າໜຶ່ງທີ່ຮູ້ວິທີນຳຕົວເອງໄປໃຊ້ກັບ ECS world ແລະ ວິທີກັບຄືນຜົນຂອງຕົວເອງຢ່າງແນ່ນອນຖືກຕ້ອງ.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

ປະຫວັດ (`History` ໃນ `crates/app/src/commands/mod.rs`) ແມ່ນ stack ແບບເສັ້ນຊື່ສຳລັບ undo/redo ຂອງຄຳສັ່ງທີ່ໄດ້ດຳເນີນແລ້ວ ແລະ ມັນແມ່ນແຫຼ່ງຄວາມຈິງພຽງແຫຼ່ງດຽວວ່າ undo (Ctrl+Z, Cmd+Z ໃນ macOS) ແລະ redo (Ctrl+Y, Cmd+Y ໃນ macOS) ເຮັດຫຍັງໄດ້. ການດຳເນີນຄຳສັ່ງໃໝ່ຈະລ້າງ redo stack. ປະຫວັດຍັງຕິດຕາມຄວາມເລິກ ณ ການບັນທຶກຄັ້ງສຸດທ້າຍ, ດັ່ງນັ້ນການ undo ກັບໄປຫາຈຸດທີ່ບັນທຶກໄວ້ ຈະເຮັດໃຫ້ເອກະສານກັບເປັນສະຖານະບໍ່ມີການປ່ຽນແປງອີກ.

ຕົວຢ່າງ: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. ສະຖານະການສະແດງຜົນຊົ່ວຄາວ (hover, ກ້ອງ, ການສະແດງຕົວຢ່າງຂະນະລາກ, ຕຳແໜ່ງການຫຼິ້ນຂອງການຈຳລອງ) ເປັນແບບ immediate-mode ແລະ ຍົກເລີກບໍ່ໄດ້.

## ກວດຄວາມຖືກຕ້ອງຕອນສ້າງ

ຄຳສັ່ງກວດສອບຂໍ້ມູນປ້ອນເຂົ້າຂອງມັນຕອນທີ່ຖືກສ້າງ, ບໍ່ແມ່ນຕອນທີ່ຖືກດຳເນີນ. ວັດສະດຸດິບທີ່ຮູບແບບຜິດ, ຊື່ການຕັ້ງຄ່າຊິ້ນງານ (setup) ທີ່ວ່າງເປົ່າ ຫຼື ການປ່ຽນແປງທີ່ບໍ່ມີຜົນຫຍັງ ຈະຖືກປະຕິເສດດ້ວຍ `CommandError` ທີ່ລະບຸບັນຫາ, ດັ່ງນັ້ນຂໍ້ມູນປ້ອນເຂົ້າທີ່ບໍ່ດີຈະບໍ່ເຂົ້າໄປໃນປະຫວັດເລີຍ, ແລະ `apply` / `invert` ເປັນພຽງການຂຽນຄ່າທຳມະດາທີ່ບໍ່ສາມາດລົ້ມເຫຼວເຄິ່ງທາງໄດ້.

## ຄຳສັ່ງມາພ້ອມກັບເຄື່ອງມື MCP

`camcraft-cli mcp` ເປີດໃຊ້ເຊີບເວີ Model Context Protocol ທີ່ໃຫ້ຕົວແທນ AI ຄວບຄຸມການເຮັດວຽກຂອງ CamCraft; ເຄື່ອງມືຂອງມັນ (ໃນ `crates/app/src/mcp/`) ເອີ້ນໃຊ້ຄຳສັ່ງທີ່ຍົກເລີກໄດ້ອັນດຽວກັນກັບທີ່ GUI ໃຊ້. ວິທີເປີດ ແລະ ໃຊ້ງານແມ່ນຢູ່ໃນ [ຄູ່ມືຕົວແທນ AI (MCP)](@/guide/automate/mcp.md). pull request ທີ່ເພີ່ມຄຳສັ່ງສຳລັບຜູ້ໃຊ້ ຕ້ອງເພີ່ມເຄື່ອງມື MCP ຂອງມັນນຳ, ຫຼື ເປີດ issue ຕິດຕາມສຳລັບເຄື່ອງມືນັ້ນ.

## ການລຶບຈະປ່ອຍຄືນທຸກຢ່າງ

ການລຶບ entity ຈະປ່ອຍຄືນຊັບພະຍາກອນທຸກຢ່າງທີ່ຕິດຢູ່ກັບມັນ, ຕົວຢ່າງ ເສັ້ນທາງເດີນຂອງເຄື່ອງມືທີ່ເກັບໄວ້ໃນ cache ແລະ ຕາໜ່າງສາມຫຼ່ຽມຂອງວັດສະດຸທີ່ເຫຼືອ ຂອງການດຳເນີນງານທີ່ຖືກລຶບ. ການຮົ່ວໄຫຼຂອງຊັບພະຍາກອນຖືວ່າເປັນບັກຮ້າຍແຮງ.

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=lo&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
