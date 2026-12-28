+++
title = "AI agent (MCP)"
description = "ໃຫ້ AI agent ສັ່ງງານ CamCraft: ການຕັ້ງຄ່າ, ໂໝດການເຮັດວຽກ, ເຄື່ອງມື, ການຍົກເລີກ (undo) ແລະ ຄວາມປອດໄພ."
weight = 2
aliases = ["guide/mcp/"]
+++

> **ກຳລັງດຳເນີນການ.** ນີ້ແມ່ນຕົວຢ່າງການແປ, ບໍ່ແມ່ນເອກະສານທາງການ. ສຳລັບເອກະສານຕົວຈິງ, ໃຫ້ໄປທີ່ <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> ໜ້ານີ້ແປດ້ວຍເຄື່ອງ. ຍັງບໍ່ມີເຈົ້າຂອງພາສາກວດສອບເທື່ອ. ຖ້າມັນແຕກຕ່າງຈາກໜ້າພາສາອັງກິດ, ໃຫ້ຖືໜ້າພາສາອັງກິດເປັນຖືກຕ້ອງ. ຄຳສັບຊ່າງຂອງພາສານີ້ມີຄວາມແນ່ນອນໜ້ອຍກວ່າຂອງພາສາອື່ນໆ.

CamCraft ມີເຊີບເວີ [Model Context Protocol](https://modelcontextprotocol.io) (MCP) ມາພ້ອມ. AI agent ທີ່ເຊື່ອມຕໍ່ກັບມັນສາມາດສ້າງວຽກໄດ້ແບບດຽວກັນກັບທີ່ທ່ານເຮັດໃນໜ້າຕ່າງ: ນຳເຂົ້າໂມເດວ, ກຳນົດວັດສະດຸດິບ, ເພີ່ມເຄື່ອງມືຕັດ ແລະ ການດຳເນີນງານ, ສ້າງເສັ້ນທາງເດີນຂອງເຄື່ອງມື, ກວດສອບມັນ, ສົ່ງອອກໂປຣແກຣມ NC ຜ່ານ post, ແລະ ຍົກເລີກສິ່ງທີ່ມັນໄດ້ເຮັດ. ທຸກການປ່ຽນແປງທີ່ agent ເຮັດ ຈະດຳເນີນຄຳສັ່ງທີ່ຍົກເລີກໄດ້ອັນດຽວກັນກັບທີ່ໜ້າຕ່າງໃຊ້, ດັ່ງນັ້ນການກວດ ແລະ ປະຫວັດການຍົກເລີກຈຶ່ງເຮັດວຽກຄືກັນທຸກປະການ.

## ການເລີ່ມເຊີບເວີ

ເຊີບເວີເປັນສ່ວນໜຶ່ງຂອງເຄື່ອງມືແຖວຄຳສັ່ງ (command-line):

```
camcraft-cli mcp
```

ມັນສື່ສານດ້ວຍ JSON-RPC 2.0 ຜ່ານ standard input ແລະ output, ໜຶ່ງຂໍ້ຄວາມຕໍ່ໜຶ່ງແຖວ (ການຂົນສົ່ງ stdio ຂອງ MCP), ດັ່ງນັ້ນຈຶ່ງບໍ່ມີສິ່ງອື່ນໃດຖືກພິມອອກທາງ stdout ເລີຍ. ໂດຍປົກກະຕິທ່ານບໍ່ຕ້ອງເປີດມັນດ້ວຍຕົນເອງ: client MCP ຈະເລີ່ມມັນເປັນ process ລູກ ແລະ ສື່ສານກັບມັນ.

### ໂໝດການເຮັດວຽກ

| ໂໝດ | ການເລີ່ມ | ສິ່ງທີ່ agent ຄວບຄຸມ |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | ເອກະສານໜຶ່ງອັນທີ່ເຊີບເວີເກັບໄວ້ໃນໜ່ວຍຄວາມຈຳ. ບໍ່ມີໜ້າຕ່າງ. |
| **ເຊື່ອມຕໍ່ກັບແອັບທີ່ເປີດຢູ່** | ເລີ່ມແອັບດ້ວຍ `camcraft-ui --mcp-port <port>` (ຫຼື ກຳນົດ `CAMCRAFT_MCP_PORT`), ຈາກນັ້ນ client ຈະດຳເນີນ `camcraft-cli mcp --connect 127.0.0.1:<port>` | ເອກະສານໃນໜ້າຕ່າງທີ່ເປີດຢູ່, ແບບສົດ: ທ່ານເບິ່ງ agent ເຮັດວຽກ, ແລະ ຂັ້ນຕອນຂອງມັນຈະເຂົ້າໄປໃນປະຫວັດການຍົກເລີກຂອງໜ້າຕ່າງ. |

ໂໝດເຊື່ອມຕໍ່ຈະປິດຢູ່ ເວັ້ນແຕ່ທ່ານຈະຮ້ອງຂໍ. ແອັບຈະຮັບຟັງຢູ່ທີ່ທີ່ຢູ່ loopback (127.0.0.1) ເທົ່ານັ້ນ, ໃຫ້ບໍລິການເທື່ອລະໜຶ່ງ client, ແລະ ໂດຍຄ່າເລີ່ມຕົ້ນ ຈະຕັດການເຊື່ອມຕໍ່ຂອງ client ທີ່ບໍ່ສົ່ງແຖວທີ່ຄົບຖ້ວນເປັນເວລາ 300 ວິນາທີ. session `--mcp-port` ທີ່ກຳລັງໃຊ້ຢູ່ ຍັງຈະສະຫຼະບ່ອນຫຼັງຈາກ 30 ນາທີ (ຫຼື ຫຼັງ `--mcp-idle-timeout` ເມື່ອຄ່ານັ້ນຍາວກວ່າ) ຖ້າມີ client ອື່ນລໍຖ້າເຊື່ອມຕໍ່. client ໃນຄິວທີ່ສົ່ງຂໍ້ຄວາມກ່ອນການປິດແບບສະອາດ (clean close) ຍັງນັບວ່າກຳລັງລໍຖ້າ, ເພາະວ່າ TCP ບໍ່ສາມາດແຍກການປິດແບບສະອາດ ອອກຈາກ write-side half-close ທີ່ລໍຖ້າຄຳຕອບ. Port `0` ຈະເລືອກ port ທີ່ຫວ່າງ.

ກຳນົດ `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` ເພື່ອໃຫ້ຊ່ວງເວລາຫວ່າງຍາວຂຶ້ນ. `CAMCRAFT_MCP_IDLE_TIMEOUT` ໃຫ້ຄ່າດຽວກັນ; ຕົວເລືອກຈະມີຜົນເໜືອກວ່າ. ໃຊ້ຈຳນວນວິນາທີເຕັມທີ່ບໍ່ຕິດລົບ ເຊິ່ງພໍດີກັບຈຳນວນເຕັມ 64-bit ແບບ unsigned. `0` ປິດການໝົດອາຍຸເມື່ອຫວ່າງ, ລວມທັງຫຼັງຈາກການຢືນຢັນຕົວຕົນໃນ UI link, ແລະ ປິດການສະຫຼະບ່ອນຂອງ session ຫຼັງ 30 ນາທີ. ຕົວແປສະພາບແວດລ້ອມທີ່ຫວ່າງເປົ່າຈະໃຊ້ຄ່າເລີ່ມຕົ້ນ. ຄ່າທີ່ບໍ່ຖືກຕ້ອງຈະຢຸດການເລີ່ມຕົ້ນ ດ້ວຍຂໍ້ຄວາມຜິດພາດທີ່ລະບຸຊື່. UI link ຍັງຕ້ອງການ hello ທີ່ຖືກຕ້ອງພາຍໃນຫ້າວິນາທີ. ຂີດຈຳກັດຂອງແຖວ, ການເປັນເຈົ້າຂອງໂດຍ client ດຽວ ແລະ ການປິດລະບົບ ຍັງຄືເດີມ. ໃຫ້ກຳນົດຕົວເລືອກນີ້ທີ່ແອັບ, ບໍ່ແມ່ນທີ່ stdio bridge. bridge ຈະບໍ່ເຊື່ອມຕໍ່ຄືນໃໝ່ອັດຕະໂນມັດ ເມື່ອແອັບປິດການເຊື່ອມຕໍ່.

<a id="setting-up-an-mcp-client"></a>

### ການຕັ້ງຄ່າ client MCP

ໃຫ້ໃຊ້ເຊີບເວີ **stdio ແບບ local** ໃນ client ຂອງທ່ານ. client ຈະເລີ່ມ `camcraft-cli`; ຢ່າໃສ່ທີ່ຢູ່ TCP ຂອງແອັບເປັນ URL ແບບ HTTP ຫຼື SSE. ໂໝດເຊື່ອມຕໍ່ຍັງໃຊ້ CLI ເປັນ stdio bridge ຢູ່.

ຄຳແນະນຳເຫຼົ່ານີ້ໄດ້ກວດທຽບກັບ source ຂອງ CamCraft ຫຼັງ v0.26.0 ແລະ ເອກະສານຂອງ client ທີ່ລິ້ງໄວ້. ເມນູຂອງ client ອາດປ່ຽນແປງໄດ້.

#### ຊອກຫາໄຟລ໌ໂປຣແກຣມທີ່ຕິດຕັ້ງແລ້ວ

ໃຫ້ໃຊ້ເສັ້ນທາງໄຟລ໌ເຕັມ, ບໍ່ແມ່ນຄຳສັ່ງລ້າໆທີ່ຂຶ້ນກັບ PATH ຂອງໄຄລເອນ. ໃຫ້ເກັບຊຸດຕິດຕັ້ງໄວ້ໃຫ້ຄົບຖ້ວນ, ລວມທັງ assets ຂອງມັນ.

| ລະບົບປະຕິບັດການ ແລະ ການຕິດຕັ້ງ | ເສັ້ນທາງໄຟລ໌ຂອງ CLI | ເສັ້ນທາງໄຟລ໌ຂອງແອັບສຳລັບແບບເຊື່ອມຕໍ່ |
|---|---|---|
| macOS, ແອັບຖືກຍ້າຍໄປ `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| ຕົວຕິດຕັ້ງ Windows, ໂຟນເດີເລີ່ມຕົ້ນແຍກຕາມຜູ້ໃຊ້ | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| zip ແບບພົກພາສຳລັບ Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB ຫຼື RPM | `/usr/lib/camcraft/camcraft-cli` (ມີ `/usr/bin/camcraft-cli` ເປັນຕົວຫໍ່ຮຽກໃຊ້ນຳ) | `/usr/lib/camcraft/camcraft-ui` (ມີ `/usr/bin/camcraft` ເປັນຕົວຫໍ່ຮຽກໃຊ້ນຳ) |
| tarball ສຳລັບ Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

ໃນ macOS, ຖ້າແອັບຢູ່ບ່ອນອື່ນ ສ່ວນນຳໜ້າຂອງເສັ້ນທາງໄຟລ໌ກໍຈະປ່ຽນ. ຕົວຕິດຕັ້ງ Windows ຕັ້ງຄ່າເລີ່ມຕົ້ນເປັນການຕິດຕັ້ງແຍກຕາມຜູ້ໃຊ້. ສ່ວນໂໝດ **all users** ຂອງມັນຈະສະເໜີ `%ProgramFiles%\camcraft` ແທນ. ປ່ຽນໂຟນເດີໄດ້ທັງສອງແບບ. ໃຫ້ໃຊ້ໂຟນເດີຕົວຈິງຈາກເປົ້າໝາຍຂອງທາງລັດ. ໃຫ້ຂະຫຍາຍ `%LOCALAPPDATA%` ຫຼື `%ProgramFiles%` ເປັນເສັ້ນທາງໄຟລ໌ເຕັມ ກ່ອນໃສ່ໃນລາຍການຂອງໄຄລເອນ; ຄຳຫຍໍ້ໃນຕາຕະລາງນີ້ບໍ່ແມ່ນຕົວແປຂອງໄຄລເອນທີ່ໃຊ້ໄດ້ທົ່ວໄປ. ໄຟລ໌ບີບອັດແບບພົກພາສາມາດແຕກໄວ້ບ່ອນໃດກໍໄດ້. ສຳລັບ AppImage, Flatpak ຫຼື Snap, ໃຫ້ໃຊ້ວິທີເປີດໂປຣແກຣມຂອງແພັກເກດນັ້ນ; ຢ່າສົມມຸດວ່າໄຟລ໌ປະຕິບັດການພາຍໃນມີເສັ້ນທາງໄຟລ໌ຄືກັບ tarball.

ໂຟນເດີຂອງ Windows ແລະ Linux ຕ້ອງມີ `assets/posts` ແລະ `assets/machines` ຢູ່ຂ້າງໄຟລ໌ປະຕິບັດການ. ຊຸດແອັບ macOS ເກັບພວກມັນໄວ້ພາຍໃຕ້ `Contents/Resources/assets`. ຮອງຮັບລິ້ງສັນຍະລັກ (symbolic link) ໄປຫາໄຟລ໌ປະຕິບັດການທີ່ຕິດຕັ້ງແລ້ວ ຕັ້ງແຕ່ v0.25.0. **ສຳເນົາ** ຂອງໄຟລ໌ໄບນາຣີຢ່າງດຽວບໍ່ແມ່ນການຕິດຕັ້ງ: ມັນຊອກຫາ assets ເຫຼົ່ານັ້ນບໍ່ເຫັນ. ຢ່າຍ້າຍມັນອອກຈາກໂຟນເດີຂອງມັນ.

ຕົວຢ່າງຂ້າງລຸ່ມໃຊ້ເສັ້ນທາງໄຟລ໌ຂອງ macOS. ໃຫ້ປ່ຽນເປັນເສັ້ນທາງທີ່ທ່ານຕິດຕັ້ງໄວ້ກ່ອນໃຊ້. ໃນ JSON, ໃຫ້ escape ເຄື່ອງໝາຍ backslash ຂອງ Windows, ຕົວຢ່າງ `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. ໃນ TOML, ສະຕຣິງແບບຕາມຕົວອັກສອນ (literal string) ເຊັ່ນ `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` ບໍ່ຕ້ອງໃສ່ backslash ຊ້ອນສອງ. ຢ່າໃສ່ເຄື່ອງໝາຍວົງຢືມຂອງ shell ໄວ້ໃນຄ່າ command ຂອງ JSON ຫຼື TOML.

#### ເລືອກແບບບໍ່ມີໜ້າຕ່າງ (headless) ຫຼື ແບບເຊື່ອມຕໍ່ (attached)

| ໄຄລເອນ | ການກຳນົດຄ່າແບບບໍ່ມີໜ້າຕ່າງ | ການກຳນົດຄ່າແບບເຊື່ອມຕໍ່ |
|---|---|---|
| Claude Code | `claude mcp add` ໂດຍມີອາກິວເມັນສຸດທ້າຍ `mcp`, ດັ່ງສະແດງຂ້າງລຸ່ມ | ຄຳສັ່ງດຽວກັນ ພ້ອມ `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | ລາຍການດຽວກັນ ພ້ອມ `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | ຕາຕະລາງດຽວກັນ ພ້ອມ `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | stdio JSON `mcpServers.camcraft`, `args: ["mcp"]` | ລາຍການດຽວກັນ ພ້ອມ `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

ສຳລັບ **ແບບເຊື່ອມຕໍ່**, ໃຫ້ເປີດແອັບທີ່ຕິດຕັ້ງແລ້ວກ່ອນ. ໃນ Terminal ຂອງ macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

ໃນ Linux, ໃຫ້ໃສ່ວົງຢືມອ້ອມເສັ້ນທາງໄຟລ໌ເຕັມຂອງແອັບທີ່ຕິດຕັ້ງ ໃນແບບດຽວກັນ. ໃນ Windows PowerShell, ໃຫ້ໃຊ້ຕົວດຳເນີນການຮຽກ (call operator) ແລະ ເສັ້ນທາງໄຟລ໌ຕົວຈິງຂອງທ່ານ, ຕົວຢ່າງ:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

ໃຫ້ເປີດແອັບນີ້ໄວ້ຕະຫຼອດ. ໃຊ້ພອດດຽວກັນໃນການກຳນົດຄ່າຂອງໄຄລເອນ. ຕັດການເຊື່ອມຕໍ່ຂອງໄຄລເອນອື່ນທີ່ເຊື່ອມຕໍ່ຢູ່: ແອັບໃຫ້ບໍລິການເທື່ອລະໜຶ່ງໄຄລເອນ. ສຳລັບພອດ `0`, ໃຫ້ອ່ານພອດທີ່ຖືກເລືອກຈາກບັນທຶກ (log) ຂອງແອັບ ແລະ ນຳໄປແທນ `7777` ຂ້າງລຸ່ມ. ແບບບໍ່ມີໜ້າຕ່າງບໍ່ຕ້ອງໃຊ້ແອັບ ແລະ ບໍ່ໄດ້ໃຊ້ເອກະສານ ຫຼື ປະຫວັດການຍ້ອນຄືນຮ່ວມກັບໜ້າຕ່າງທີ່ເປີດຢູ່. ແຕ່ລະໂປຣເຊສແບບບໍ່ມີໜ້າຕ່າງມີເອກະສານຂອງມັນເອງໃນໜ່ວຍຄວາມຈຳ. ຖ້າທ່ານຕ້ອງການເກັບການແກ້ໄຂພາຍຫຼັງໄວ້ຫຼັງຈາກໂປຣເຊສປິດ, ໃຫ້ສັ່ງບັນທຶກໂປຣເຈັກຢ່າງຊັດເຈນ.

#### Claude Code

ເອີ້ນໃຊ້ **ໜຶ່ງ** ໃນຄຳສັ່ງເຫຼົ່ານີ້ໃນ shell ຂອງທ່ານ. ຕົວເລືອກກ່ອນ `--` ເປັນຂອງ Claude Code; ຄຳສັ່ງ ແລະ ອາກິວເມັນຫຼັງຈາກນັ້ນເປັນຂອງ CamCraft. ຂອບເຂດຜູ້ໃຊ້ (user scope) ເກັບລາຍການໄວ້ໃນ `~/.claude.json`, ໃຊ້ໄດ້ທຸກໂປຣເຈັກ.

ແບບບໍ່ມີໜ້າຕ່າງ:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

ແບບເຊື່ອມຕໍ່:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

ໃນ Windows, ໃຫ້ໃຊ້ຄຳສັ່ງດຽວກັນ ໂດຍໃສ່ເສັ້ນທາງໄຟລ໌ປະຕິບັດການຂອງ Windows ໄວ້ໃນວົງຢືມ. ຢ່າໃສ່ `&` ນຳໜ້າເສັ້ນທາງນັ້ນ: ຜູ້ເປີດມັນແມ່ນ Claude Code, ບໍ່ແມ່ນ PowerShell. ເພື່ອສະຫຼັບໂໝດ, ໃຫ້ລຶບລາຍການເກົ່າດ້ວຍ `claude mcp remove --scope user camcraft`, ແລ້ວເພີ່ມອີກແບບໜຶ່ງ. ເລີ່ມເຊສຊັນ Claude Code ໃໝ່. ໃຊ້ `claude mcp get camcraft` ຫຼື `/mcp` ເພື່ອກວດເບິ່ງສະຖານະການເຊື່ອມຕໍ່ ແລະ ສິດອະນຸຍາດຂອງເຄື່ອງມື. ເບິ່ງ [ເອກະສານອ້າງອີງ MCP ຂອງ Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

ເປີດ **Settings > Developer > Edit Config**. ລວມລາຍການ `camcraft` ເຂົ້າໃນອອບເຈັກ `mcpServers` ທີ່ມີຢູ່ແລ້ວ; ຮັກສາເຊີບເວີອື່ນຂອງທ່ານໄວ້.

| ລະບົບປະຕິບັດການ | ໄຟລ໌ກຳນົດຄ່າ |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

ແບບບໍ່ມີໜ້າຕ່າງ:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

ແບບເຊື່ອມຕໍ່, ຫຼັງຈາກເປີດຕົວຮັບການເຊື່ອມຕໍ່ (listener) ຂອງແອັບແລ້ວ:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

ບັນທຶກ, ອອກຈາກ Claude Desktop ໃຫ້ໝົດ, ແລ້ວເປີດມັນຄືນ. ກວດເບິ່ງ **Connectors** ເພື່ອຫາເຄື່ອງມືຂອງ CamCraft. ຕົວ CamCraft ເອງບໍ່ຕ້ອງໃຊ້ຕົວຫໍ່ Node.js ຫຼື `npx`. ເບິ່ງ [ຄູ່ມືການຕັ້ງຄ່າເຊີບເວີໃນເຄື່ອງ](https://modelcontextprotocol.io/docs/develop/connect-local-servers) ຢ່າງເປັນທາງການ.

#### Codex

ລວມ **ໜຶ່ງ** ຕາຕະລາງເຂົ້າໃນ `~/.codex/config.toml` (ຫຼື ໄຟລ໌ກຳນົດຄ່າພາຍໃຕ້ `CODEX_HOME` ທີ່ທ່ານກຳນົດເອງ). ຢ່າປະກາດຕາຕະລາງດຽວກັນສອງເທື່ອ. ໄຟລ໌ `.codex/config.toml` ຂອງໂປຣເຈັກທີ່ເຊື່ອຖືໄດ້ກໍສາມາດເກັບລາຍການນີ້ໄດ້ຄືກັນ.

ແບບບໍ່ມີໜ້າຕ່າງ:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

ແບບເຊື່ອມຕໍ່:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

ເລີ່ມເຊສຊັນ Codex ໃໝ່. `codex mcp list` ສະແດງເຊີບເວີທີ່ລົງທະບຽນໄວ້; ໃຊ້ `/mcp` ໃນໄຄລເອນແບບ terminal ເພື່ອກວດເບິ່ງເຄື່ອງມືທີ່ໃຊ້ໄດ້. ເບິ່ງ [ເອກະສານອ້າງອີງ MCP ຂອງ Codex](https://developers.openai.com/codex/mcp).

#### Cursor

ໃຊ້ `.cursor/mcp.json` ໃນໂປຣເຈັກ, ຫຼື `~/.cursor/mcp.json` ສຳລັບທຸກໂປຣເຈັກໃນຄອມພິວເຕີເຄື່ອງນີ້. ລວມເຊີບເວີເຂົ້າໃນອອບເຈັກທີ່ມີຢູ່ແລ້ວ. ເຫຼົ່ານີ້ແມ່ນການຕັ້ງຄ່າຂອງ editor/CLI ໃນເຄື່ອງ, ບໍ່ແມ່ນການຕັ້ງຄ່າຂອງ Cloud Agent ທີ່ໂຮສໄວ້ເທິງຄລາວ.

ແບບບໍ່ມີໜ້າຕ່າງ:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

ແບບເຊື່ອມຕໍ່:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

ບັນທຶກໄຟລ໌. ກວດເບິ່ງເຊີບເວີໃນການຕັ້ງຄ່າ MCP ຂອງ Cursor, ເປີດໃຊ້ມັນ ແລະ ເຊື່ອມຕໍ່ຄືນໃໝ່ຖ້າຈຳເປັນ. ໃຫ້ເປີດການອະນຸມັດເຄື່ອງມືໄວ້ໃນລະຫວ່າງການກວດສອບຄັ້ງທຳອິດ. ເບິ່ງ [ເອກະສານອ້າງອີງ MCP ຂອງ Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### ການວິເຄາະບັນຫາການເຊື່ອມຕໍ່

| ອາການ | ສິ່ງທີ່ຕ້ອງກວດ ແລະ ເຮັດ |
|---|---|
| ບໍ່ພົບໄຟລ໌ປະຕິບັດການ, `ENOENT`, ຫຼື ໂປຣເຊສເລີ່ມເຮັດວຽກບໍ່ໄດ້ | ກວດເສັ້ນທາງໄຟລ໌ເຕັມຈາກສະພາບແວດລ້ອມຂອງໄຄລເອນ. ໃຫ້ຍະຫວ່າງຢູ່ພາຍໃນສະຕຣິງຄຳສັ່ງດຽວ. ໃນ Windows ໃຫ້ໃຊ້ `camcraft-cli.exe`. PATH ຂອງ terminal ອາດຕ່າງຈາກ PATH ຂອງໄຄລເອນແບບ desktop. |
| `no posts folder found` ຫຼື `no machines folder found` | ກູ້ຄືນແພັກເກດໃຫ້ຄົບຖ້ວນ. ໃຊ້ໄຟລ໌ປະຕິບັດການທີ່ຕິດຕັ້ງແລ້ວຂອງມັນ ຫຼື ລິ້ງສັນຍະລັກ, ບໍ່ແມ່ນໄບນາຣີທີ່ສຳເນົາມາ. ການສະແດງລາຍການເຄື່ອງມືໄດ້ສຳເລັດພຽງຢ່າງດຽວ ບໍ່ໄດ້ພິສູດວ່າມີ assets ຂອງ post ຢູ່. |
| `camcraft-cli: mcp --connect ...` ລາຍງານວ່າການເຊື່ອມຕໍ່ຖືກປະຕິເສດ | ເປີດແອັບດ້ວຍ `--mcp-port 7777` ກ່ອນ. ໃຫ້ພອດກົງກັນ. ຢ່າກຳນົດຄ່າເປັນ HTTP/SSE. |
| ໄຄລເອນທີ່ເຊື່ອມຕໍ່ຄ້າງລໍຖ້າ ຫຼື ຫຼຸດການເຊື່ອມຕໍ່ | ຕັດການເຊື່ອມຕໍ່ຂອງໄຄລເອນອີກຕົວ. ເຊື່ອມຕໍ່ຄືນຫຼັງຈາກໝົດເວລາຢູ່ຫວ່າງຫ້ານາທີ. ກວດບັນທຶກຂອງແອັບ ແລະ ບັນທຶກ MCP ຂອງໄຄລເອນ. |
| ບໍ່ມີເຄື່ອງມືຫຼັງຈາກແກ້ໄຂການກຳນົດຄ່າ | ກວດໄວຍາກອນ JSON/TOML, ເປີດຄືນໃໝ່ ຫຼື ເຊື່ອມຕໍ່ໄຄລເອນຄືນໃໝ່, ແລະ ກວດເບິ່ງສະຖານະ ແລະ ສິດອະນຸຍາດຂອງເຊີບເວີໃນໄຄລເອນ. |
| ເຄື່ອງມືປະຕິເສດເສັ້ນທາງໄຟລ໌ | ອ່ານເຫດຜົນທີ່ຂໍ້ຄວາມລະບຸໄວ້. ໃຊ້ເສັ້ນທາງໄຟລ໌ສົມບູນໃນຄອມພິວເຕີທີ່ເອີ້ນໃຊ້ເຊີບເວີ. ກວດສິດເຂົ້າເຖິງ ແລະ ຂໍ້ຈຳກັດຂອງເຄື່ອງມື. ໃນແອັບທີ່ເປີດຢູ່, `open_project` ແລະ `new_document` ປະຕິເສດການແທນທີ່ເອກະສານທີ່ເປີດຢູ່; ໃຫ້ໃຊ້ File > Open ຫຼື File > New ໃນແອັບ. ຢ່າຜ່ອນຄາຍການປະຕິເສດເພື່ອໃຫ້ການທົດສອບຜ່ານ. |

## ສິ່ງທີ່ agent ເຮັດໄດ້

ລຳດັບການເຮັດວຽກປົກກະຕິແມ່ນ `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. ຄຳຕອບຂອງເຊີບເວີຕໍ່ຂໍ້ຄວາມທຳອິດຂອງໄຄລເອນກໍບອກແບບນັ້ນ, ແລະ `get_job` ສົ່ງຄືນເອກະສານທັງໝົດໄດ້ທຸກເວລາ. ລາຍການເຄື່ອງມືປັດຈຸບັນທີ່ຖືເປັນຫຼັກ ແມ່ນສິ່ງທີ່ການຮຽກ `tools/list` ຂອງໄຄລເອນສົ່ງຄືນ; ກຸ່ມຂ້າງລຸ່ມແມ່ນເຄື່ອງມືໃນ `main` ປັດຈຸບັນ.

| ໝວດ | ເຄື່ອງມື |
|---|---|
| ເອກະສານ ແລະ ປະຫວັດ | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| ຊ່ວຍເຫຼືອ | `list_tips` |
| ໂມເດວ, ກຸ່ມໂມເດວ ແລະ ເລຂາຄະນິດທີ່ໃຊ້ຮ່ວມກັນ | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| ໂປຣໄຟລ໌ DXF ແລະ SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| ຂໍ້ຄວາມແກະສະຫຼັກ | `insert_text` |
| ຂັ້ນຕອນການຕັດແບບດ່ວນ (ຮູບຊົງຕາມຂະໜາດ) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| ຂໍ້ຄວາມດ້ວຍຟອນແບບເສັ້ນຂອບ (ຮູບຊົງປິດ) | `insert_outline_text` |
| ການຕັ້ງຄ່າ ແລະ ຈຸດສູນຂອງຊິ້ນວຽກ | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| ຕົວຈັບຊິ້ນວຽກ ແລະ ການຍຶດຊິ້ນວຽກ | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| ເຄື່ອງມື ແລະ ຕົວຈັບມີດຕັດ | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| ວັດສະດຸ ແລະ ຕົວກໍານົດການຕັດ | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| ໃບແນະນຳການຕັ້ງຄ່າງານ | `export_setup_sheet_pdf` |
| ວຽກຈຳລອງ (Sim job) | `export_sim_job` |
| ຕົວເຄື່ອງມື (tool body) ແລະ ໝາຍເລກຂອງເຄື່ອງມື | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| ສ່ວນປະກອບ ແລະ ຊຸດປະກອບຂອງເຄື່ອງມື | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| ການດຳເນີນງານ | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| ໂຟນເດີຮູບແບບຊ້ຳ | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| ຮູບແບບຊ້ຳຂອງຮູຈາກຕົວເລກ (ບໍ່ມີໂມເດວ) | `add_hole_pattern` |
| ການຈັດວາງຊິ້ນສ່ວນໃນແຜ່ນ (ການຈັດຜັງແບບບໍ່ເກັບສະຖານະ) | `nest_sheet` |
| ເພີ່ມເຂົ້າ ຫຼື ເອົາອອກຈາກລາຍການຮູ ເທື່ອລະໜຶ່ງຮູທີ່ເລືອກ | `add_picked_hole`, `remove_picked_hole` |
| ລະນາບອຽງ Tilted plane (3+2) ຂອງການດຳເນີນງານແບບລະນາບ ຈາກໜ້າພຽງຮາບໜຶ່ງໜ້າທີ່ເລືອກ | `set_tilt_from_face` |
| ການເລືອກເລຂາຄະນິດ | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| ສ້າງເສັ້ນທາງຕັດ, ກວດສອບ, post (ແປງເປັນ G-code) | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| ການກວດກາຄ່າກຳນົດ (nominal) ຂອງ Agie | `create_agie_inspection`, `export_agie_inspection` |
| ການນຳເຂົ້າຄ່າວັດແທກຈາກເຊັນເຊີສຳຜັດ | `import_probe_results` |

ເຄື່ອງມືສຳລັບແທັບເອກະສານໃຊ້ໄດ້ສະເພາະໃນໜ້າຕ່າງທີ່ເປີດຢູ່ ແລະ ເຊື່ອມຕໍ່ແລ້ວເທົ່ານັ້ນ. `list_documents` ສົ່ງຄືນ ID ທີ່ຄົງທີ່ ແລະ ລະບຸແທັບທີ່ໃຊ້ງານຢູ່. `activate_document` ແລະ `close_document` ຈະປະຕິເສດໃນຂະນະທີ່ post ກຳລັງເຮັດວຽກ ຫຼື ກຳລັງຢຸດ. ເຄື່ອງມື MCP ອື່ນໆເຮັດວຽກກັບແທັບທີ່ໃຊ້ງານຢູ່; ການສະຫຼັບແທັບໃນ GUI ບໍ່ໄດ້ຖືກແຈ້ງໃຫ້ agent ຮູ້. ວຽກທີ່ພັກໄວ້ຈະລໍຖ້າຈົນກວ່າແທັບຂອງມັນຖືກໃຊ້ງານອີກ.

ເລຂາຄະນິດທີ່ໃຊ້ຮ່ວມກັນ ແມ່ນລາຍການສິ່ງທີ່ເລືອກໄວ້ ທີ່ມີຊື່ ເຊິ່ງການດຳເນີນງານຕ່າງໆຈະສາມາດໃຊ້ຮ່ວມກັນໄດ້; ປັດຈຸບັນການດຳເນີນງານຍັງລິ້ງຫາມັນບໍ່ໄດ້. `create_shared_geometry` ຮັບ `picks` (ID ຈາກ `list_features` ເທິງໂມເດວຊິ້ນສ່ວນ ຫຼື ໂປຣໄຟລ໌ DXF; ລາຍການທີ່ຊ້ຳກັນທຸກປະການຈະຖືກຕັດອອກ) ແລະ ປ້າຍຊື່ທີ່ໃສ່ ຫຼື ບໍ່ໃສ່ກໍໄດ້, ແລະ ໃຫ້ເລຂາຄະນິດນັ້ນມີຄີ `GeometryN` ທີ່ຄົງທີ່. ເຄື່ອງມືປ່ຽນຊື່ ແລະ ເຄື່ອງມືລຶບ ຮັບຄີ ຫຼື ປ້າຍຊື່. ການປ່ຽນຊື່ຮັກສາຄີ ແລະ ສິ່ງທີ່ເລືອກໄວ້; ການລຶບບໍ່ແຕະຕ້ອງໂມເດວໃດ, ແລະ ການຍ້ອນຄືນ (undo) ຈະນຳສິ່ງທີ່ເລືອກໄວ້ກັບຄືນມາ. ແຕ່ລະການປ່ຽນແປງແມ່ນໜຶ່ງຂັ້ນຕອນຍ້ອນຄືນ, ແລະ ສິ່ງທີ່ເລືອກບໍ່ຖືກຕ້ອງ, ປ້າຍຊື່ທີ່ວ່າງເປົ່າ ຫຼື ຖືກໃຊ້ແລ້ວ ຫຼື ຊື່ທີ່ບໍ່ຮູ້ຈັກ ຈະຖືກປະຕິເສດ ໂດຍຂໍ້ຄວາມຈະລະບຸຊື່ສິ່ງນັ້ນ ແລະ ບໍ່ມີຫຍັງປ່ຽນແປງ. `list_shared_geometries` ເປັນການອ່ານເທົ່ານັ້ນ. ເລຂາຄະນິດທີ່ໃຊ້ຮ່ວມກັນຖືກບັນທຶກໄວ້ໃນໄຟລ໌ໂປຣເຈັກ; ໂປຣເຈັກທີ່ມີມັນຢູ່ ຈະເປີດດ້ວຍເວີຊັນເກົ່າກວ່າບໍ່ໄດ້.

`list_tips` ສົ່ງຄືນຄຳແນະນຳໃນ Help ເປັນຂໍ້ມູນ. ມັນເປັນການອ່ານເທົ່ານັ້ນ ແລະ ບໍ່ປ່ຽນທັງເອກະສານ ຫຼື ປະຫວັດການຍ້ອນຄືນ. ຄຳແນະນຳສີ່ຂໍ້ດຽວກັນຢູ່ໃນ **Help > Tips** ໃນໜ້າຕ່າງ, ແລະ ໜ້າເລີ່ມຕົ້ນສາມາດສະແດງຄຳແນະນຳໜຶ່ງຂໍ້ຢູ່ລຸ່ມການກະທຳປົກກະຕິ. ຄຳແນະນຳໃນໜ້າເລີ່ມຕົ້ນຈະຖືກເຊື່ອງໄວ້ໃນຂະນະທີ່ການສ້າງເສັ້ນທາງຕັດ, ການນຳເຂົ້າ, ວຽກ AI ຫຼື ການຄຳນວນວັດສະດຸດິບລ່ວງໜ້າ ກຳລັງເຮັດວຽກ. **Don't show again** ຖືກເກັບໄວ້ໃນການຕັ້ງຄ່າສ່ວນຕົວຂອງແຕ່ລະຜູ້ໃຊ້, ແລະ **Help > Tips** ຍັງໃຊ້ໄດ້ຢູ່ ແລະ ສາມາດນຳຄຳແນະນຳໃນໜ້າເລີ່ມຕົ້ນກັບຄືນມາໄດ້. **Show me** ເປີດໜ້າຄູ່ມືຂອງຄຳແນະນຳນັ້ນ.

`finish_setup_guide` ສ້າງການຕັ້ງຄ່າໃໝ່ໃນການຮຽກຄັ້ງດຽວ. `builtin` ຫຼື `path` ທີ່ເປັນຕົວເລືອກຂອງມັນ ໃຫ້ການຕັ້ງຄ່ານັ້ນມີເຄື່ອງຈັກຂອງຕົນເອງ, ແລະ `post` ທີ່ເປັນຕົວເລືອກຂອງມັນ (ຊື່ post ທີ່ມີມາໃນຕົວ ຈາກ `list_posts`) ໃຫ້ມັນມີຕົວແປງເສັ້ນທາງເຄື່ອງມືເປັນ G-code (post processor) ຂອງຕົນເອງ; ຖ້າບໍ່ໃສ່ `post` ມັນຈະໃຊ້ຕາມ post ຂອງເອກະສານ. ການຮຽກທີ່ກຳນົດ post ຈະຖາມກ່ອນ, ຄືກັບການປ່ຽນ post ທຸກຄັ້ງ.

`list_operation_types` ສົ່ງຄືນພາຣາມິເຕີຂອງການດຳເນີນງານແຕ່ລະຊະນິດ, ປະເພດ ແລະ ຄ່າເລີ່ມຕົ້ນຂອງພວກມັນ; `list_tool_catalog` ແລະ `list_holder_library` ສົ່ງຄືນເຄື່ອງມື ແລະ ຕົວຈັບມີດຕັດທີ່ມີມາໃນຕົວ ເຊິ່ງ agent ສາມາດເພີ່ມໄດ້. `list_tool_catalog` ຮັບຕົວກອງ: `kind` (ຕົວຢ່າງ `"drill"`), ຊ່ວງ `min_diameter` / `max_diameter` ເປັນ mm, `query` (ຂໍ້ຄວາມໃນຊື່) ແລະ `compact: true` ສຳລັບແຖວແບບສັ້ນ. ແຄັດຕາລັອກທັງໝົດຍາວເກີນຂີດຈຳກັດຄຳຕອບຂອງແຜງ AI chat.

`import_model` ຕອບກັບດ້ວຍ `source`, ເຊິ່ງແມ່ນ `path` ແລະ `sha256` ຂອງໄຟລ໌ທີ່ໂມເດວລິ້ງຫາ, ທັງໃນການນຳເຂົ້າຄັ້ງທຳອິດ ແລະ ໃນການອັບເດດ. ມັນຮັບໄຟລ໌ SolidCraft `.sc` ແລະ `.solidcraft`. ການອັບເດດຍັງໃຫ້ `changes` ນຳ, ເຮັດໃຫ້ການດຳເນີນງານຂອງໂມເດວນັ້ນລ້າສະໄໝ, ແລະ ບໍ່ສ້າງເສັ້ນທາງຕັດ ຫຼື post. `set_model_link` ຢູ່ໃນຊຸດເຄື່ອງມືຫຼັກທີ່ແຜງ AI Chat ສົ່ງໃຫ້ໂມເດວໃນເຄື່ອງ.

`turn_part` ໝຸນຊິ້ນສ່ວນຂອງການຕັ້ງຄ່າ ຄືກັບທີ່ແຖວການໝຸນໃນໜ້າ Setups ເຮັດ. `deg` ແມ່ນສາມມຸມອ້ອມ X, Y ແລະ Z: ຊິ້ນສ່ວນຈະໝຸນ **ໄປຫາ** ມຸມເຫຼົ່ານັ້ນ ໂດຍນັບຈາກທ່າຕາມທີ່ສ້າງແບບໄວ້, ຫຼື ເມື່ອໃຊ້ `by: true` ຈະໝຸນ **ເພີ່ມອີກ** ຕາມມຸມເຫຼົ່ານັ້ນ ຈາກທ່າທີ່ມັນຢູ່ໃນປັດຈຸບັນ. `pivot` ຮັກສາຈຸດຂອງຊິ້ນສ່ວນທີ່ຢູ່ຕົງຈຸດກຳເນີດ WCS ໄວ້ທີ່ເດີມ (`wcs_origin`, ເປັນຄ່າເລີ່ມຕົ້ນ) ຫຼື ຮັກສາຈຸດກາງຂອງຂອບເຂດຊິ້ນສ່ວນໄວ້ທີ່ເດີມ (`part_centre`). `setup` ລະບຸຊື່ການຕັ້ງຄ່າ; ຖ້າບໍ່ໃສ່ ຈະໃຊ້ການຕັ້ງຄ່າທີ່ກຳລັງໃຊ້ງານຢູ່. ການເອີ້ນໃຊ້ໜຶ່ງຄັ້ງແມ່ນໜຶ່ງຂັ້ນຕອນ undo. ມັນຈະຖືກປະຕິເສດ ໂດຍລະບຸຊື່ສິ່ງທີ່ຜິດ, ໃນກໍລະນີຕໍ່ໄປນີ້: ການຕັ້ງຄ່າທີ່ບໍ່ຮູ້ຈັກ, `deg` ທີ່ບໍ່ແມ່ນຕົວເລກສາມຕົວ, pivot ແບບອື່ນ, ການຕັ້ງຄ່າທີ່ບໍ່ມີຊິ້ນສ່ວນ ແລະ ການໝຸນທີ່ບໍ່ປ່ຽນຫຍັງເລີຍ.

`add_operation` ແລະ `edit_operation` ຮັບ `rest.source` ທີ່ໃຊ້ຄຳໃດໜຶ່ງໃນສອງຄຳທີ່ `list_operation_types` ສະແດງໄວ້ ຄື `entered_tool` ຫຼື `previous_operations`. ຄີທີ່ກຸ່ມ rest ບໍ່ມີ ເຊັ່ນ `rest.previous_tool` ຍັງຄົງຖືກປະຕິເສດ ໂດຍລະບຸຊື່ຄີນັ້ນ.

ສຳລັບການດຳເນີນງານ `Drill`, `top_z` ແມ່ນລະນາບ R ຂອງວົງຈອນເຈາະ (ບ່ອນທີ່ການເຄື່ອນທີ່ໄວຢຸດ ແລະ ການເຄື່ອນທີ່ດ້ວຍອັດຕາປ້ອນເລີ່ມຕົ້ນ, ບໍ່ແມ່ນປາກຮູ). `Drill` ທີ່ສ້າງໃໝ່ ຈະຕັ້ງຄ່າເລີ່ມຕົ້ນຂອງ `top_z` ໄວ້ທີ່ 2 mm ເໜືອດ້ານເທິງຂອງແບບຈຳລອງ (ຫຼື 2 mm ເໜືອດ້ານເທິງຂອງວັດສະດຸດິບ ສຳລັບ `add_hole_pattern`). ການຕັ້ງ `top_z` ໄວ້ທີ່ດ້ານເທິງຂອງຮູ ຍັງຄົງສ້າງເສັ້ນທາງ ແລະ post ໄດ້, ໂດຍມີໝາຍເຫດ `R plane on hole top:`.

ສຳລັບການດຳເນີນງານ `Contour`, `add_operation` ແລະ `edit_operation` ຮັບ `finish` ທີ່ໃສ່ຫຼືບໍ່ໃສ່ກໍໄດ້ (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, ຄ່າເລີ່ມຕົ້ນ `0.25`, `1`, `0`) ແລະ `finish_feed` (mm/min ຄ່າບວກ). ການສົ່ງ `"finish": {}` ຈະເປີດໃຊ້ລຳດັບການຕັດນີ້ດ້ວຍຄ່າເລີ່ມຕົ້ນ, `"finish": null` ຈະລຶບມັນອອກ, `"finish_feed": null` ຈະລ້າງຄ່າອັດຕາປ້ອນທີ່ກຳນົດແທນ ເພື່ອໃຫ້ການຜ່ານສຳເລັດຮູບ ແລະ ການຜ່ານຊ້ຳ (spring pass) ໃຊ້ຄ່າ `feed` ຕາມ, ແລະ ການບໍ່ໃສ່ຄີໃດຄີໜຶ່ງ ຈະຮັກສາຄ່າປັດຈຸບັນຂອງຄີນັ້ນໄວ້.

`add_accessory` ຮັບ `preset` ສຳລັບຄາງກະໄຕອ່ອນ, ເຊິ່ງເປັນໜຶ່ງໃນເກົ້າຂະໜາດມາດຕະຖານ (ເບິ່ງ [ການຍຶດຊິ້ນວຽກ](@/guide/set-up/workholding.md)). `add_accessory` ແລະ `set_accessory` ຮັບ `bolt_centres`, `screw` ແລະ `material` ສຳລັບຄາງກະໄຕອ່ອນ; `null` ຈະລ້າງຄ່າສູນກາງບູລອງ ຫຼື ສະກູ. preset ທີ່ບໍ່ຮູ້ຈັກ, `preset` ທີ່ໃສ່ກັບອຸປະກອນເສີມປະເພດອື່ນ ແລະ ວັດສະດຸທີ່ບໍ່ຮູ້ຈັກ ຈະຖືກປະຕິເສດ ໂດຍລະບຸຊື່ສິ່ງນັ້ນ.

### ເອກະສານອ້າງອີງເຄື່ອງມື ແລະ ຄຳສັ່ງສຳລັບໂມເດວໃນເຄື່ອງ

`camcraft-cli mcp reference` ພິມຕາຕະລາງ Markdown ຂອງທຸກເຄື່ອງມື ພ້ອມດ້ວຍອາກິວເມັນ ແລະ ຄຳອະທິບາຍເຕັມຂອງມັນ. ມັນອ່ານຕາຕະລາງດຽວກັນກັບ `tools/list`, ດັ່ງນັ້ນຈຶ່ງບໍ່ມີວັນລ້າສະໄໝ. `camcraft-cli mcp prompt` ພິມຄຳສັ່ງແບບກະທັດຮັດສຳລັບໂມເດວໃນເຄື່ອງ (ຕົວຢ່າງ ຜ່ານ Ollama, LM Studio ຫຼື `llama-server`): ກົດການເຮັດວຽກ, ຈາກນັ້ນໜຶ່ງແຖວຕໍ່ໜຶ່ງເຄື່ອງມື. ການຕັ້ງຄ່າລ່ວງໜ້າ Local Prompt-JSON ຂອງແຜງ AI Chat ສົ່ງກົດດຽວກັນນີ້.

### ການຈັດແນວ ແລະ ຈຸດກຳເນີດ

`align_part_cylinder` ຮັບ `pick` ຂອງຜະໜັງຮູບທໍ່ກົມ ຈາກ `list_features`. ເລືອກ `target: "x"`, `"y"` ຫຼື `"z"` (ຄ່າເລີ່ມຕົ້ນ Z). `flip` ທີ່ໃສ່ຫຼືບໍ່ໃສ່ກໍໄດ້ ຈະກັບທິດຂອງແກນ; `angle_deg` ໝຸນຊິ້ນສ່ວນທີ່ຈັດແນວແລ້ວ ອ້ອມແກນນັ້ນ. ຄຳສັ່ງນີ້ປ່ຽນການຈັດແນວຂອງຊິ້ນສ່ວນ, ບໍ່ແມ່ນ WCS.

`place_setup_origin` ຮັກສາການໝຸນຂອງ WCS ໄວ້. ຕັ້ງ `source` ເປັນ `model_box` ຫຼື `stock_box`, ພ້ອມກັບ `point: "corner"` ຫຼື `"centre"`. ໃຊ້ `source: "vertex"` ກັບ `pick` ຂອງຈຸດຍອດ ເພື່ອວາງຈຸດກຳເນີດໄວ້ເທິງຄຸນລັກສະນະ. ເຄື່ອງມືທັງສອງຮັບ `setup` ທີ່ລະບຸຊື່; ຖ້າບໍ່ໃສ່ ຈະໃຊ້ການຕັ້ງຄ່າທີ່ກຳລັງໃຊ້ງານຢູ່. ການປ່ຽນແປງແຕ່ລະຄັ້ງແມ່ນໜຶ່ງຂັ້ນຕອນ undo.

### ຕົວເລືອກຂອງ post processor

`get_post_options {}` ອ່ານຕົວເລືອກຂອງເອກະສານ. ໃສ່ `setup` ເພື່ອອ່ານຕົວເລືອກທີ່ມີຜົນໃຊ້ຈິງຂອງການຕັ້ງຄ່າທີ່ລະບຸຊື່ ແລະ ສະຖານະ `follows_document` ຂອງມັນ. `set_post_options` ໃຊ້ເປົ້າໝາຍທີ່ລະບຸຊັດເຈນແບບດຽວກັນ: ຖ້າບໍ່ໃສ່ `setup` ຈະປ່ຽນເອກະສານ, ເຖິງແມ່ນວ່າການຕັ້ງຄ່າອື່ນກຳລັງໃຊ້ງານຢູ່. ຊ່ອງທີ່ບໍ່ໄດ້ໃສ່ ຈະຮັກສາຄ່າປັດຈຸບັນໄວ້.

ຕົວຢ່າງ, `set_post_options {"setup":"Finish","per_op":true}` ໃຫ້ Finish ມີຕົວເລືອກເປັນຂອງຕົນເອງ. `set_post_options {"setup":"Finish","follow":true}` ເຮັດໃຫ້ມັນກັບໄປໃຊ້ຕາມເອກະສານ. ຢ່າໃຊ້ `follow: true` ຮ່ວມກັບຊ່ອງຕົວເລືອກ. ຕົວເລືອກມີ `skip_stops`, `per_op`, `threading` (`g32` ຫຼື `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` ແລະ `explain`. ອ່ານ `tools/list` ເພື່ອເບິ່ງຄ່າທີ່ຮັບໄດ້.

`detect_holes` ລາຍງານຮູທີ່ມັນບໍ່ໄດ້ສ້າງ ໄວ້ໃນຊ່ອງ `skipped`: ໃຫ້ອ່ານຊ່ອງນີ້ກ່ອນທີ່ຈະຄິດເອົາວ່າ ທຸກຮູໄດ້ກາຍເປັນການດຳເນີນງານແລ້ວ. Bore ທີ່ຖືກປະຕິເສດ ຈະບໍ່ຖືກແທນດ້ວຍ Drill (ການເຈາະ) ຢ່າງງຽບໆ. ເມື່ອໃຊ້ `model`, ແຕ່ລະຮູຈະມີ `floor`: `through`, `confirmed` ຫຼື `unresolved` (ທາງອອກຢູ່ໃນບ່ອນວ່າງ, ບໍ່ແມ່ນພື້ນ).

### ການຈຳລອງ NC ຈາກພາຍນອກ

`simulate_gcode` ໃຊ້ໄດ້ຜ່ານ MCP ແບບ headless ທາງ stdio ໃນເຄື່ອງ. ໃຫ້ໄຟລ໌ທຳມະດາ UTF-8 ໃນເຄື່ອງທີ່ເຊື່ອຖືໄດ້ ເຊິ່ງຢູ່ພາຍໃຕ້ໂຟນເດີເຮັດວຽກຂອງເຊີບເວີ. ການກວດສອບທີ່ຢູ່ໄຟລ໌ ເປັນພຽງຂໍ້ຕົກລົງສຳລັບຂໍ້ມູນນຳເຂົ້າທີ່ເຊື່ອຖືໄດ້. ລາຍການໃນໂຟນເດີສາມາດປ່ຽນໄດ້ ໃນລະຫວ່າງການກວດສອບ ແລະ ການເປີດໄຟລ໌. ໄຟລ໌ຖືກຈຳກັດໄວ້ທີ່ 16 MiB ແລະ ງົບປະມານຂອງຕົວວິເຄາະ 100,000 ການເຄື່ອນທີ່. ວົງຈອນສຳເລັດຮູບ (canned cycle) ຈະນັບຕາມຈຳນວນທີ່ຄາດວ່າຈະຂະຫຍາຍອອກ ກ່ອນທີ່ມັນຈະແລ່ນ. ສົ່ງ `path` ແລະ `initial_position_mm` ຕົວຈິງ ເປັນ `[X, Y, Z]` ໃນລະບົບພິກັດຊິ້ນງານຂອງການເຄື່ອນທີ່ທຳອິດ. ໃຊ້ `tool_map` ເພື່ອຜູກໝາຍເລກເຄື່ອງມືຂອງໂປຣແກຣມ ກັບເຄື່ອງມືໃນເອກະສານ, ຕົວຢ່າງ `{"7":"EM-0400-2FL"}`. ໝາຍເລກ T ອື່ນໆ ໃຊ້ໝາຍເລກເຄື່ອງມືຂອງເອກະສານ. ໃສ່ `setup` ເພື່ອເລືອກການຕັ້ງຄ່າທີ່ລະບຸຊື່ ຫຼື ບໍ່ໃສ່ ເພື່ອໃຊ້ການຕັ້ງຄ່າທີ່ກຳລັງໃຊ້ງານຢູ່. `dialect` ມີຄ່າເລີ່ມຕົ້ນເປັນ `rs274`. ເບິ່ງ `tools/list` ສຳລັບພາສາຍ່ອຍ G-code ISO ງານກັດທີ່ຮອງຮັບ. PICOMAX Klartext ຢູ່ນອກຂອບເຂດຂອງເຄື່ອງມືນີ້.

ຄຳຕອບປະກອບມີຈຳນວນພາກສ່ວນຂອງໂປຣແກຣມ ແລະ ຈຳນວນການເຄື່ອນທີ່, ວັດສະດຸດິບທີ່ສຸ່ມຕົວຢ່າງ, ແລະ ຄ່າບ່ຽງເບນ ເມື່ອການຕັ້ງຄ່າມີເປົ້າໝາຍ. ສິ່ງທີ່ກວດພົບຈະມີໝາຍເລກແຖວຂອງຕົ້ນສະບັບ ເມື່ອມີໃຫ້. ບັນຫາ ແລະ ໝາຍເຫດລະດັບທົ່ວໂປຣແກຣມ ອະທິບາຍການກວດສອບທີ່ບໍ່ມີແຖວຕົ້ນສະບັບ ຫຼື ທີ່ບໍ່ສາມາດເຮັດໄດ້. ຕົວຈັບຊິ້ນວຽກຖືກພິຈາລະນາຕາມຕາໜ່າງສາມຫຼ່ຽມແບບປິດຂອງມັນ, ຄືກັບໃນ `verify`, ດັ່ງນັ້ນເຄື່ອງມືຈຶ່ງສາມາດຜ່ານຊ່ອງຫວ່າງໃນອຸປະກອນໜີບຈັບຊິ້ນງານໄດ້. ຕົວຈັບຊິ້ນວຽກທີ່ບໍ່ມີຕາໜ່າງແບບປິດ ຖືກພິຈາລະນາຕາມກ່ອງຂອບເຂດຂອງມັນ. ລາຍງານນີ້ບໍ່ແຕະຕ້ອງເອກະສານ ແລະ ການດຳເນີນງານທີ່ສ້າງໄວ້ຂອງມັນ.

### ສະຄຣິບຂອງ post processor

`list_posts {}` ສະແດງລາຍການ post processor ທີ່ມີມາໃນຕົວ ແລະ ໄຟລ໌ `.cps` ຂອງຜູ້ໃຊ້. ແຕ່ລະແຖວບອກປະເພດເຄື່ອງທີ່ຮອງຮັບ, ຫົວໜ່ວຍຂອງໂປຣແກຣມ, ນາມສະກຸນໄຟລ໌ ແລະ ຕົວເລືອກທີ່ປະກາດໄວ້. `select_post {"post":"Haas"}` ເລືອກ post processor ຂອງເອກະສານ ໃນໜຶ່ງຂັ້ນຕອນ undo. ໃສ່ທີ່ຢູ່ໄຟລ໌ `.cps` ສຳລັບສະຄຣິບທີ່ກຳນົດເອງ ຫຼື ໃສ່ `null` ສຳລັບຄ່າເລີ່ມຕົ້ນ.

`preview_post` ແລ່ນສະຄຣິບ ແລະ ສົ່ງຂໍ້ຄວາມໂປຣແກຣມຄືນ ໂດຍບໍ່ຂຽນໄຟລ໌. ໃສ່ `source` ຫຼື `path`, ແລະ `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). ບໍ່ໃສ່ `sample` ເພື່ອໃຊ້ການດຳເນີນງານຂອງເອກະສານ ແລະ ເຄື່ອງທີ່ຕິດຕັ້ງໄວ້ໃຫ້ພວກມັນ. ໃສ່ `machine` ສຳລັບຕົວຢ່າງເທົ່ານັ້ນ. ຂໍ້ຜິດພາດຂອງສະຄຣິບຈະສົ່ງ `ok: false` ແລະ ແຖວທີ່ຜິດພາດຄືນ, ໂດຍນັບເລີ່ມຈາກໜຶ່ງ. `findings` ໃຫ້ຄຳເຕືອນໃນຮູບແບບດຽວກັບຂໍ້ພົບເຫັນຂອງ `verify`.

ເມື່ອດ່ານກວດໂປຣແກຣມ ຫຼື ຄຳເຕືອນປະຕິເສດ `post` ຫຼື `preview_post`, ຄຳຕອບຈະຮັກສາຂໍ້ຄວາມຂອງມັນໄວ້ ແລະ ເພີ່ມເນື້ອໃນແບບມີໂຄງສ້າງ: `reason` (ຂໍ້ຄວາມດຽວກັນ) ແລະ `findings`, ໃນຮູບແບບດຽວກັບຂໍ້ພົບເຫັນຂອງ `verify`. `post` ທີ່ຖືກຂຽນອອກແລ້ວ ຈະລາຍຊື່ຄຳເຕືອນຂອງມັນເອງໃນ `findings`.

`save_post_script {"file":"my-post","source":"..."}` ບັນທຶກໄວ້ພາຍໃຕ້ `CAMCRAFT_POSTS`, ຫຼື ພາຍໃຕ້ `camcraft/posts` ໃນໂຟນເດີຂໍ້ມູນຜູ້ໃຊ້. ໃຫ້ໃສ່ຊື່ໄຟລ໌ທຳມະດາ. ໃຊ້ `"overwrite": true` ເພື່ອແທນທີ່ໄຟລ໌ທີ່ມີຢູ່ແລ້ວ. ແອັບທີ່ກຳລັງເປີດຢູ່ຈະຖາມກ່ອນບັນທຶກ ຫຼື ເລືອກ post processor. ເລີ່ມເຊີບເວີແບບ headless (`camcraft-cli mcp`) ດ້ວຍ `--allow-post-save` ເພື່ອເປີດໃຫ້ບັນທຶກໄດ້.

`get_readback {}` ແລ່ນ post processor ທີ່ຕິດຕັ້ງໄວ້ຂອງເອກະສານ ໂດຍບໍ່ຂຽນໄຟລ໌. ມັນສາມາດກວດສອບໂປຣແກຣມໜຶ່ງຈາກ post processor Heidenhain Klartext ທີ່ມີມາໃນຕົວ ໃນລະບົບພິກັດທີ່ຮອງຮັບ. ລາຍງານແນະນຳໃຫ້ `verdict`, `blocks_post`, `findings` ແລະ ຈຳນວນສິ່ງທີ່ກວດພົບແຕ່ບໍ່ໄດ້ສະແດງ (`more`). ສິ່ງທີ່ກວດພົບແຕ່ລະລາຍການບອກກົດ, ລະດັບຄວາມຮຸນແຮງ, ແຖວຂອງໂປຣແກຣມ ຫຼື `null`, ແລະ ຂໍ້ຄວາມ. ສຳລັບຜົນອອກທີ່ບໍ່ຮອງຮັບ, ຄຳຕັດສິນແມ່ນ `not-checked` ແລະ ລາຍງານຈະບອກເຫດຜົນ. ຖ້າ post processor ປະຕິເສດໂປຣແກຣມ, ເຄື່ອງມືຈະສົ່ງການປະຕິເສດນັ້ນຄືນ. ຄຳຕອບຂອງ `post` ມີລາຍງານ `readback` ສຳລັບໂປຣແກຣມທີ່ມັນຂຽນ, ລວມທັງເມື່ອມີການໃຊ້ post processor ອື່ນແທນ.

<a id="agie-nominal-inspection"></a>

### ການກວດກາຄ່າກຳນົດ (nominal) ຂອງ Agie

ຕິດຕັ້ງແມ່ແບບ Classic 2S ໃສ່ການຕັ້ງຄ່າທີ່ກຳລັງໃຊ້ງານຢູ່. ວາງ DXF ໄວ້ດ້ານເທິງຂອງກ່ອງອ້າງອີງ 10 mm ແລະ ຕັ້ງຈຸດກຳເນີດ Z ຂອງຊິ້ນງານໄວ້ທີ່ດ້ານເທິງຂອງມັນ. ໃຊ້ `list_features` ເພື່ອລະບຸຕ່ອງໂສ້ຕໍ່ເນື່ອງແບບປິດ. ສົ່ງ ID ຂອງມັນ, ຊື່ຮູບແຕ້ມ, ຊື່ການດຳເນີນງານ, ເຄື່ອງມືລວດ 0.25 mm ແລະ ຈຸດກາງຂອງຮູ 3 mm ໃຫ້ `create_agie_inspection`. ພິກັດເລີ່ມຕົ້ນແມ່ນ XY ຂອງລະບົບພິກັດໂລກ ເປັນມິນລິແມັດ. ການດຳເນີນງານນີ້ບໍ່ມີຊຸດຄ່າຕັ້ງໄຟຟ້າສຳລັບຕັດ EDM ແລະ ສາມາດບັນທຶກ ແລະ ເປີດຄືນໄດ້.

ເອີ້ນໃຊ້ `export_agie_inspection` ດ້ວຍຊື່ການດຳເນີນງານທີ່ບັນທຶກໄວ້ ແລະ ໂຟນເດີໃໝ່. ສ່ວນທ້າຍຂອງຊື່ໂຟນເດີ ຈະເປັນຊື່ໄຟລ໌ DOS ຕົວພິມໃຫຍ່ (ບໍ່ລວມນາມສະກຸນ). ຄຳສັ່ງ CLI ທີ່ທຽບເທົ່າກັນແມ່ນ `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. ຟອມສ້າງໃນໂປຣແກຣມເດັສທັອບຢູ່ພາຍໃຕ້ **Setup → Post → Agie nominal inspection**. ເລືອກການດຳເນີນງານທີ່ບັນທຶກໄວ້ ເພື່ອໃຊ້ **Export Agie inspection setup**.

ນຳເຂົ້າເລຂາຄະນິດ ISO ແລະ ເກັບ SBR ຂອງມັນໄວ້ຄຽງຂ້າງ SBL ໃນລະຫວ່າງການນຳເຂົ້າສະຄຣິບ. ສ້າງຊິ້ນວຽກໃໝ່ ແລະ ຢືນຢັນວ່າຈຳນວນຂັ້ນຕອນວຽກເປັນສູນ. ຊິ້ນວຽກໃນລະບົບຂອງເຄື່ອງມີຄວາມຍາວ ແລະ ຄວາມກວ້າງເປັນສູນ ເພາະບໍ່ຮູ້ XY ຂອງວັດສະດຸດິບຕົວຈິງ. ເສັ້ນແນວຂອບໃຊ້ຈຸດສູນຊິ້ນງານຂອງໂຄງການ. Z ຂອງວັດສະດຸດິບຕົວຈິງ ແລະ ໄລຍະເຄື່ອນທີ່ຂອງແກນທີ່ບໍ່ໄດ້ລະບຸຂີດຈຳກັດຂອງເຄື່ອງ ຍັງບໍ່ໄດ້ຮັບການຢືນຢັນ. ວຽກນີ້ເລືອກຄ່າເລີ່ມຕົ້ນຂອງຕົວຄວບຄຸມ ສຳລັບການເຄື່ອນທີ່ເຂົ້າ ຫຼື ອອກຈາກການຕັດແບບຕັ້ງສາກ. ການຍຶດຈັບ, ເສັ້ນທາງເຂົ້າ ແລະ ອອກຕົວຈິງ, ແລະ ຄ່າຕັ້ງການກັດເຊາະດ້ວຍໄຟຟ້າທີ່ມີຜົນຈິງ ຍັງບໍ່ໄດ້ຮັບການຢືນຢັນ.

ເທິງ Classic 2S ແບບອອບລາຍ, ການກວດສອບຢ່າງເປັນທາງການຂອງວຽກ ລາຍງານວ່າບໍ່ໄດ້ກຳນົດເທັກໂນໂລຊີ (`Technologie: te definiëren`). ການກວດສອບຊິ້ນວຽກທັງໝົດຍັງລາຍງານອີກວ່າ ຂະໜາດຂອງມັນນ້ອຍເກີນໄປ (`Dimensions X, Y, Z: Waarde te laag`), ເພາະຊິ້ນວຽກກວດສອບບັນທຶກຄ່າສູນ ສຳລັບຄວາມຍາວ ແລະ ຄວາມກວ້າງທີ່ບໍ່ຮູ້.

### ວຽກຈຳລອງ (Sim job)

`export_sim_job` ຂຽນວຽກຈຳລອງ (sim job) ຂອງໜຶ່ງການຕັ້ງຄ່າ ໄປໃສ່ `directory` ທີ່ສ້າງໃໝ່ ຫຼື ຫວ່າງເປົ່າ; ຕ້ອງໃສ່ `setup` ເມື່ອໂຄງການມີຫຼາຍກວ່າໜຶ່ງການຕັ້ງຄ່າ. ມັນເປັນການສົ່ງອອກແບບດຽວກັນກັບ [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), ເຊິ່ງລະບຸລາຍການໄຟລ໌ ແລະ ກໍລະນີທີ່ຖືກປະຕິເສດ. ມັນບໍ່ປ່ຽນເອກະສານໃດໆ.

### ຄັງຂໍ້ມູນເຄື່ອງມື ແລະ ຕາຕະລາງເຄື່ອງມືຂອງເຄື່ອງຈັກ

`import_tool_library` ແລະ `export_tool_library` ຮັບໄຟລ໌ `.camtools` ຂອງລະບົບເອງ ລວມທັງຕາຕະລາງເຄື່ອງມື `.csv` ຂອງ Tormach PathPilot ແລະ ຄັງຂໍ້ມູນເຄື່ອງມື `.TCM` ຂອງ Hurco WinMax. ສົ່ງ `format` (`"auto"`, `"camtools"`, `"pathpilot"` ຫຼື `"hurco"`) ແລະ `units` (`"mm"` ຫຼື `"inch"`, ຄ່າເລີ່ມຕົ້ນແມ່ນຫົວໜ່ວຍຂອງເອກະສານ ສຳລັບຕາຕະລາງຂອງຕົວຄວບຄຸມ) ໄດ້ຕາມຕ້ອງການ. ການສົ່ງອອກ Hurco `.TCM` ຈະປະຕິເສດເຄື່ອງມືທີ່ຕົວຈັບຂອງມັນບໍ່ໄດ້ລະບຸຄວາມຍາວເກຈ (gauge length) (ຮູບຮ່າງໜ້າຕັດທີ່ແຕ້ມ, ຮູບຊົງທີ່ນຳເຂົ້າ, ຊຸດສ່ວນປະກອບຊ້ອນ): ໃຫ້ສົ່ງອອກເຄື່ອງມືແບບນັ້ນເປັນ `.camtools`. ເບິ່ງ [ເຄື່ອງມື ແລະ ຄັງຂໍ້ມູນເຄື່ອງມື](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) ສຳລັບການຈັບຄູ່ຊ່ອງຂໍ້ມູນ ແລະ ກໍລະນີທີ່ຖືກປະຕິເສດ.

### ສ່ວນປະກອບ ແລະ ຊຸດປະກອບຂອງເຄື່ອງມື

ເຄື່ອງມືຕັດແບບປ່ຽນເມັດໄດ້ສາມາດປະກອບຂຶ້ນຈາກສ່ວນປະກອບຕ່າງໆ: ຕົວຈັບເຄື່ອງມືຕັດ ຫຼື ອະແດັບເຕີ, ຕົວເຄື່ອງມືຕັດທີ່ມີບ່ອນນັ່ງເມັດໃສ່ ແລະ ເມັດໃສ່ (insert). `list_tool_components` ສະແດງລາຍການສ່ວນປະກອບທີ່ມີມາໃນໂຕ, ຄັງສ່ວນປະກອບຂອງທ່ານ ແລະ ສ່ວນປະກອບຂອງເອກະສານ. ເມື່ອໃຊ້ `compatible_with` ມັນຈະເກັບໄວ້ສະເພາະສ່ວນປະກອບທີ່ເຂົ້າກັນໄດ້ກັບສ່ວນປະກອບທີ່ກຳນົດ, ຕົວຢ່າງ ຕົວເຄື່ອງມືຕັດທີ່ຮັບເມັດໃສ່ອັນໜຶ່ງໄດ້. `set_tool_assembly` ຊ້ອນສ່ວນປະກອບຂອງເອກະສານໃສ່ເຄື່ອງມືໜຶ່ງ, ແລະ ເສັ້ນຜ່ານສູນກາງ, ລັດສະໝີມຸມຂອງເຄື່ອງມືຕັດ ແລະ ຮູບຊົງຂອງຕົວຈັບ ຂອງເຄື່ອງມືນັ້ນ ຈະໄດ້ມາຈາກຊຸດທີ່ຊ້ອນກັນ. `get_tool_assembly` ອ່ານຊຸດທີ່ຊ້ອນກັນກັບຄືນມາ. `upsert_tool_component` ແກ້ໄຂສ່ວນປະກອບທີ່ໃຊ້ຮ່ວມກັນ, ແລະ ທຸກເຄື່ອງມືທີ່ປະກອບຈາກມັນຈະປ່ຽນໃນຂັ້ນຕອນຍົກເລີກ (undo) ດຽວກັນ. `set_tool_component_mesh` ໃຫ້ຮູບຊົງແກ່ສ່ວນປະກອບຈາກໄຟລ໌ STEP, STL ຫຼື OBJ, ໂດຍວາງຕຳແໜ່ງຕາມກອບຕິດຕັ້ງຂອງມັນ ແບບດຽວກັນກັບຮູບຊົງຂອງແກນໝູນ (spindle) ຫຼື ຮູບຊົງຂອງເຄື່ອງກຶງ. `edit_user_holder` ແກ້ໄຂຕົວຈັບຕາມຮູບຮ່າງຂອງມັນ (ຮູບຮຽວເປັນໂກນ, ຕົວໜີບ, ຂະໜາດຮູໃນ, ຄວາມຍາວວັດຈາກເສັ້ນອ້າງອີງຂອງແກນໝູນ (gauge length), ດັງ ແລະ ເສັ້ນຜ່ານສູນກາງໃຫຍ່ສຸດ), ຄືກັບທີ່ຟອມຕົວຈັບເຮັດ, ໃນຂັ້ນຕອນຍົກເລີກດຽວ. `sync_tool_component` ນຳສຳເນົາຂອງສ່ວນປະກອບໃນຄັງເຂົ້າມາໃນເອກະສານ. `save_library_component` ແລະ `delete_library_component` ປ່ຽນໄຟລ໌ຄັງສ່ວນປະກອບຂອງທ່ານ. ທັງສອງເປັນການແກ້ໄຂໄຟລ໌ ແລະ ຍົກເລີກບໍ່ໄດ້. ສ່ວນປະກອບທີ່ມີມາໃນໂຕແມ່ນອ່ານໄດ້ຢ່າງດຽວ.

### ການສ້າງໃນພື້ນຫຼັງ ແລະ ການຍົກເລີກກາງຄັນ

ໃນໂໝດ **Headless** (`camcraft-cli mcp`), `generate` ເຮັດວຽກຢູ່ເທຣດ worker ໃນພື້ນຫຼັງ (ເທື່ອລະໜຶ່ງການດຳເນີນງານຕາມລຳດັບໃນໂປຣແກຣມ ສຳລັບ `generate {}` ທີ່ບໍ່ລະບຸຊື່, ໂດຍຂ້າມການດຳເນີນງານທີ່ເປັນປັດຈຸບັນຢູ່ແລ້ວ ຫຼື ຖືກລຶບອອກກ່ອນຮອດຄິວຂອງມັນ). ໂໝດທີ່ເຊື່ອມຕໍ່ (`--connect`) ຍັງເຮັດວຽກແບບຊິງໂຄຣນັສ (synchronous).

ການດຳເນີນງານທີ່ຖືກປະຕິເສດບໍ່ໄດ້ຢຸດ `generate` ທີ່ບໍ່ລະບຸຊື່: ທຸກການດຳເນີນງານຕໍ່ຈາກນັ້ນຍັງຖືກສ້າງຢູ່, ແລະ ການສ້າງແຕ່ລະຄັ້ງເປັນຂັ້ນຕອນແທ້ທີ່ຍົກເລີກ (undo) ໄດ້, ຄືກັບໃນແອັບ. ຈາກນັ້ນການເອີ້ນຈະຕອບດ້ວຍຂໍ້ຜິດພາດທີ່ລະບຸຊື່ຂອງແຕ່ລະການດຳເນີນງານທີ່ຖືກປະຕິເສດ, ແຖວລະໜຶ່ງຕາມລຳດັບໃນໂປຣແກຣມ, ແລະ ແຖວສຸດທ້າຍ `generated: A, B` ພ້ອມການດຳເນີນງານທີ່ມັນໄດ້ສ້າງ. `generate` ທີ່ລະບຸຊື່ຈະສ້າງການດຳເນີນງານທີ່ມັນລະບຸຊື່ຄືນໃໝ່, ບໍ່ວ່າສະຖານະຈະເປັນແນວໃດ. `cam.generate()` ໃນສະຄຣິບກໍເຮັດວຽກແບບດຽວກັນ. ເພື່ອສ້າງທຸກການດຳເນີນງານຄືນໃໝ່, ບໍ່ວ່າຈະເປັນປັດຈຸບັນ ຫຼື ບໍ່, ເບິ່ງ [ສ້າງຄືນໃໝ່ທັງໝົດ](@/guide/automate/mcp-regenerate-all.md).

ໃນຂະນະທີ່ worker ຂອງ `generate` ໃນໂໝດ headless ກຳລັງເຮັດວຽກ:

- ການເອີ້ນອື່ນໆຈະຕອບທັນທີຢູ່ເທຣດຂອງເຊດຊັນ, ດັ່ງນັ້ນການຕອບກັບ JSON-RPC ອາດມາຮອດບໍ່ຕາມລຳດັບຂອງຄຳຮ້ອງຂໍ (ຈັບຄູ່ດ້ວຍ `id`).
- `get_job` ອ່ານເອກະສານປັດຈຸບັນທັນທີ ແລະ ລາຍງານສະຖານະປັດຈຸບັນຂອງການດຳເນີນງານ (`"never"` ຫຼື `"stale"`) ຈົນກວ່າ worker ຈະເຮັດສຳເລັດ ແລະ ບັນຈຸເສັ້ນທາງຕັດລົງໃນເອກະສານ (`"ok"`).
- `save_project` ຕອບທັນທີ ແລະ ຂຽນເອກະສານຕາມສະພາບປັດຈຸບັນໂດຍບໍ່ມີເສັ້ນທາງເດີນຂອງເຄື່ອງມືທີ່ຍັງບໍ່ໄດ້ບັນຈຸ (ກົດລະບຽບປົກກະຕິກ່ຽວກັບການອ່ານຢ່າງດຽວ ແລະ `overwrite` ສຳລັບໄຟລ໌ທີ່ໄດ້ປ່ຽນໄປໃນດິດຫຼັງຈາກເປີດ ຫຼື ບັນທຶກ ຍັງໃຊ້ຢູ່).
- `generate` ຄັ້ງທີສອງຈະຖືກປະຕິເສດໃນຂະນະທີ່ worker ກຳລັງເຮັດວຽກ, ລວມທັງໃນຂະນະທີ່ worker ທີ່ຖືກຍົກເລີກແລ້ວຍັງກຳລັງຢຸດຢູ່ (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` ແລະ `new_document` ຈະຖືກປະຕິເສດໃນຂະນະທີ່ worker ກຳລັງເຮັດວຽກ (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- ການແກ້ໄຂ ຫຼື ການຍົກເລີກ (undo) ການດຳເນີນງານເປົ້າໝາຍໃນຂະນະທີ່ worker ຂອງມັນກຳລັງເຮັດວຽກແມ່ນເຮັດໄດ້, ແຕ່ເມື່ອ worker ເຮັດສຳເລັດ CamCraft ຈະກວດວ່າການດຳເນີນງານ ແລະ ເສັ້ນທາງຕັດທີ່ເກັບໄວ້ຍັງກົງກັບສິ່ງທີ່ໄດ້ກຽມໄວ້ ຫຼື ບໍ່; ຖ້າມັນປ່ຽນໄປ, ຜົນຈະຖືກຖິ້ມ ແລະ `generate` ຈະຕອບດ້ວຍຂໍ້ຜິດພາດ (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- ການລຶບການດຳເນີນງານເປົ້າໝາຍໃນຂະນະທີ່ worker ຂອງມັນກຳລັງເຮັດວຽກ (`delete_operation`, `undo` ຂອງການເພີ່ມມັນ, ຫຼື ການປ່ຽນຊື່) ຈະຢຸດການສ້າງ. ການເອີ້ນທີ່ລຶບມັນອອກຈະຕອບກ່ອນ. ຈາກນັ້ນ `generate` ຈະຕອບທັນທີດ້ວຍຂໍ້ຜິດພາດ (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), ພ້ອມແຖວ `not generated: A, B` ສຳລັບການດຳເນີນງານໃນຄິວທີ່ມັນປະໄວ້. worker ຈະຖືກຍົກເລີກຕາມທີ່ອະທິບາຍຂ້າງລຸ່ມ ແລະ ປ່ອຍຊ່ອງຂອງມັນເມື່ອມັນໄປຮອດຈຸດຍົກເລີກຖັດໄປ.
- ການສົ່ງການແຈ້ງເຕືອນ JSON-RPC `notifications/cancelled` ພ້ອມ `{ "requestId": <id> }` ຈະຍົກເລີກ `generate` ໃນໂໝດ headless ທີ່ກົງກັນ: ການດຳເນີນງານທີ່ຍັງຢູ່ໃນຄິວຈະຖືກລ້າງອອກ, ຈະບໍ່ມີການຕອບກັບສຳລັບການແຈ້ງເຕືອນ ຫຼື ສຳລັບ id ຄຳຮ້ອງຂໍທີ່ຖືກຍົກເລີກ, ແລະ ຜົນໃດໆທີ່ກຳລັງປະມວນຜົນຢູ່ຈະຖືກຖິ້ມໂດຍບໍ່ແຕະຕ້ອງເອກະສານ ຫຼື ປະຫວັດການຍົກເລີກ (undo). ຕົວສ້າງທີ່ຮອງຮັບຈະກວດການຍົກເລີກແບບຮ່ວມມື ເພື່ອຢຸດກ່ອນ ແລະ ປ່ອຍຊ່ອງ worker: ຂັ້ນໄດຂອງ 3D Pocket ແລະ ວົງ waterline ຢູ່ແຕ່ລະລະດັບ Z, ກຸ່ມ raster (Parallel, Scallop, Blend ແລະ Swarf) ຢູ່ເສັ້ນຖັດໄປ, Morph loft ຢູ່ລະດັບຖັດໄປ, ການຜ່ານຂອງ Pencil ແລະ Corner ຢູ່ຂອບ ຫຼື ຊ່ວງແລ່ນຖັດໄປ, ການກວດກ້ານມີດ ແລະ ຕົວຈັບຂອງຕົວກວດສອບ (verifier) ຢູ່ແຕ່ລະຄວາມສູງຂອງການຕັດ, ແລະ ຂອບເຂດຕອນເລີ່ມຕົ້ນ ແລະ ຫຼັງ rest ຂອງວຽກການສ້າງ. ຕົວສ້າງທີ່ຖືກຍົກເລີກຈະບໍ່ສົ່ງເສັ້ນທາງເດີນຂອງເຄື່ອງມືກັບມາ. ການຜ່ານອື່ນໆຈະເຮັດຂັ້ນຕອນປັດຈຸບັນໃຫ້ສຳເລັດກ່ອນປ່ອຍຊ່ອງ, ດັ່ງນັ້ນ `generate` ຄັ້ງທີສອງອາດຖືກປະຕິເສດໄປໄລຍະໜຶ່ງ. ເມື່ອ standard input ຮອດ EOF, ເຊີບເວີຈະລໍຖ້າໃຫ້ worker ທີ່ກຳລັງເຮັດວຽກ ແລະ ບໍ່ໄດ້ຖືກຍົກເລີກ ເຮັດສຳເລັດ ແລະ ຂຽນຄຳຕອບຂອງມັນກ່ອນອອກ.

### ການຈັດວາງຊິ້ນສ່ວນໃນແຜ່ນ (nesting)

`nest_sheet` ຈັດວາງຊິ້ນສ່ວນ 2D ລົງໃນແຜ່ນຮູບສີ່ຫຼ່ຽມສາກ ແລະ ຕອບດ້ວຍແບບຈັດວາງເປັນຂໍ້ສະເໜີທີ່ບໍ່ເກັບສະຖານະ (stateless): ການວາງຕຳແໜ່ງຂອງແຕ່ລະແຜ່ນ, ຈຳນວນ ແລະ ອັດຕາການໃຊ້ວັດສະດຸ, ແລະ ຊິ້ນສ່ວນທີ່ບໍ່ໄດ້ວາງ ພ້ອມເຫດຜົນຂອງຕົວແກ້ບັນຫາ (solver). ການວາງແຕ່ລະອັນລະບຸ `tx`, `ty`, `angle_deg` ແລະ `mirrored`. ໃຫ້ນຳໃຊ້ຕາມລຳດັບນີ້: ກັບດ້ານແບບກະຈົກຕາມ X (`x` ເປັນ `-x`) ເມື່ອ `mirrored` ຖືກຕັ້ງ, ຈາກນັ້ນໝຸນທວນເຂັມໂມງຮອບຈຸດກຳເນີດຂອງພິກັດຊິ້ນສ່ວນຕາມ `angle_deg`, ແລ້ວຍ້າຍຕາມ `tx` ແລະ `ty`. ສຳລັບຊິ້ນສ່ວນທີ່ກັບດ້ານແບບກະຈົກຢູ່ 90 ຫຼື 270 ອົງສາ, ລຳດັບທີ່ຕ່າງກັນຈະໃຫ້ຕຳແໜ່ງທີ່ຕ່າງກັນ.

## ຕົວຢ່າງເຊດຊັນ

ການເອີ້ນແຕ່ລະຄັ້ງແມ່ນ `tools/call`; ຄຳຕອບຂ້າງລຸ່ມນີ້ຖືກຫຍໍ້ໃຫ້ສັ້ນລົງ.

1. `import_model { "path": "bracket.step" }` - ໂມເດວຖືກເພີ່ມເຂົ້າໃນເອກະສານ.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - ວັດສະດຸດິບສຳລັບການຕັ້ງຄ່າທີ່ໃຊ້ງານຢູ່. ກ່ອງ ຫຼື ຮູບທໍ່ກົມຈະຮັກສາຕຳແໜ່ງຂອງວັດສະດຸດິບແບບກ່ອງ ຫຼື ທໍ່ກົມຂອງການຕັ້ງຄ່ານັ້ນ (ຕົວຢ່າງ ຫຼັງຈາກ `fit_stock`); ໃຫ້ລະບຸ `origin` ([x, y, z], mm) ເພື່ອວາງຕຳແໜ່ງມັນ. ການຕັ້ງຄ່າທີ່ຍັງບໍ່ມີວັດສະດຸດິບ, ຫຼື ມີວັດສະດຸດິບຈາກໂມເດວ, ຈະເລີ່ມຢູ່ຈຸດກຳເນີດ. ວັດສະດຸດິບຈາກໂມເດວຈະຢູ່ຕຳແໜ່ງດຽວກັນກັບໂມເດວຂອງມັນ ແລະ ປະຕິເສດ `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - ເຄື່ອງມືຖືກເພີ່ມເຂົ້າໃນເອກະສານ.
4. `list_operation_types {}`, ຈາກນັ້ນ `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - ການດຳເນີນງານທີ່ຕັ້ງຄ່າເລີ່ມຕົ້ນດ້ວຍຄ່າປົກກະຕິຂອງປະເພດນັ້ນ. ມັນຍັງບໍ່ໄດ້ຖືກສ້າງ.
5. `generate {}` - ເສັ້ນທາງເດີນຂອງເຄື່ອງມືສຳລັບທຸກການດຳເນີນງານທີ່ບໍ່ເປັນປັດຈຸບັນ.
6. `verify {}` - ຜົນການກວດພົບຂອງແຕ່ລະການດຳເນີນງານ ແລະ ດ່ານກວດກ່ອນ post ໃນລະດັບໂປຣແກຣມ; `"ok"` ເປັນ true ສະເພາະເມື່ອ post ຈະຖືກຂຽນອອກມາ.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - ຊື່ໄຟລ໌ທີ່ຖືກຂຽນ, ຫຼື ເຫດຜົນຂອງການປະຕິເສດ.
8. `undo {}` - ຍົກເລີກການປ່ຽນແປງຄັ້ງສຸດທ້າຍ ຖ້າຜົນບໍ່ແມ່ນສິ່ງທີ່ທ່ານຕ້ອງການ.

## ແຜງ AI Chat

ໜ້າຕ່າງມີແຜງ dock ສຳລັບສົນທະນາກັບໂມເດວ AI ໂດຍບໍ່ຕ້ອງອອກຈາກແອັບ. ເປີດມັນຈາກ **View > Panels > AI Chat**; ມັນເປີດຢູ່ຂ້າງ Properties. ມັນເອີ້ນເຄື່ອງມື MCP ດຽວກັນກັບເອເຈນພາຍນອກ, ດັ່ງນັ້ນທຸກການແກ້ໄຂເປັນຄຳສັ່ງທີ່ຍົກເລີກ (undo) ໄດ້ ແລະ ມີການກວດສອບແບບດຽວກັນ.

ສິ່ງທີ່ແຜງນີ້ມີໃຫ້:

- **Provider** ແລະ **Model**. ຜູ້ໃຫ້ບໍລິການມີ Anthropic (Cloud), OpenAI (ໂມເດວ ChatGPT), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON ແລະ Local Q&A (Read-Only). **Choose model** ສະແດງລາຍການໂມເດວຂອງຜູ້ໃຫ້ບໍລິການ. ແຖວຂ້າງລຸ່ມມັນບອກວ່າຜູ້ໃຫ້ບໍລິການເຮັດວຽກຢູ່ໃສ ແລະ ໂມເດວສາມາດເຮັດຫຍັງໄດ້.
- **Offline only** ປະຕິເສດຄ່າຕັ້ງລ່ວງໜ້າແບບຄລາວໃດໆ ກ່ອນທີ່ຈະສົ່ງສິ່ງໃດອອກໄປ.
- **Attach selection** ສົ່ງສິ່ງທີ່ທ່ານເລືອກຢູ່ປັດຈຸບັນໄປພ້ອມກັບ prompt. ມັນປິດຢູ່ຈົນກວ່າທ່ານຈະໝາຍເລືອກມັນ. **Attach screenshot** ຖືກປິດໃຊ້ງານ: ແຜງບອກວ່າບໍ່ສາມາດຈັບພາບໜ້າຈໍຂອງ viewport ໄດ້.
- ກ່ອງ **Prompt** ທີ່ມີ **Send** ແລະ **Cancel**. ແຕ່ລະເຄື່ອງມືທີ່ໂມເດວເອີ້ນຈະສະແດງເປັນບັດພ້ອມສະຖານະຂອງມັນ.
- ໂມເດວທີ່ມີເຄື່ອງມືຈະແລ່ນເຄື່ອງມືສ່ວນຫຼາຍໂດຍກົງ, ແຕ່ຈະຖາມກ່ອນສຳລັບເຄື່ອງມືທີ່ post, ລຶບບາງສິ່ງ (ແຕ່ລະເຄື່ອງມື `delete_`), ແທນທີ່ເອກະສານ, ອ່ານ ຫຼື ຂຽນໄຟລ໌ (ການເອີ້ນໃດໆທີ່ມີ `path` ຫຼື `output`), ຫຼື ປ່ຽນເຄື່ອງຈັກ, post, ໂຕະໝູນອຽງ (trunnion), ວຽກແຜ່ນ, ໂໝດຊິ້ນສ່ວນຢູ່ໃນແກນໝູນ (spindle) ຫຼື ຄ່າກຳນົດຄວາມສາມາດໃນການຍຶດຊິ້ນວຽກ (workholding rating). ຕົວຢ່າງ: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** ແລະ **load_machine**. ໂມເດວໃນເຄື່ອງທີ່ບໍ່ມີເຄື່ອງມື, ແລະ **Local Prompt-JSON**, ຈະຖາມກ່ອນທຸກເຄື່ອງມືທີ່ປ່ຽນເອກະສານ. **Local Q&A (Read-Only)** ບໍ່ແລ່ນເຄື່ອງມືໃດ ແລະ ສະແດງແຖບປ້າຍແຈ້ງ. ຄຳຖາມຢືນຢັນຈະສະແດງ **Confirmation required**, ເຄື່ອງມື ແລະ ອາກິວເມນຂອງມັນ, ພ້ອມ **Allow** ແລະ **Deny**. Deny ຈະບອກໂມເດວວ່າຜູ້ໃຊ້ໄດ້ປະຕິເສດ.
- **Undo Turn** ຍົກເລີກການປ່ຽນແປງທັງໝົດຂອງຮອບສົນທະນາໜຶ່ງໃນຄລິກດຽວ. ມັນຈະຖືກປິດໃຊ້ງານ ແລະ ປະຕິເສດ ເມື່ອທ່ານໄດ້ແກ້ໄຂດ້ວຍມືໃນພາຍຫຼັງແລ້ວ.

ແຜງເດສທັອບແບບ native ເຊື່ອມຕໍ່ກັບຜູ້ໃຫ້ບໍລິການຄລາວ ແລະ Ollama ໃນເຄື່ອງ. ກະແຈ (key) ມາຈາກຕົວແປສະພາບແວດລ້ອມກ່ອນ, ຫຼື ຈາກ keychain ຂອງ OS ຜ່ານ **Set API key...** ໃນແຜງ. ຄ່າຕັ້ງລ່ວງໜ້າໃນເຄື່ອງທັງໝົດຂອງແຜງໃຊ້ Ollama, ແລະ ແຜງບໍ່ມີຊ່ອງ endpoint. ເບິ່ງ [ໃຊ້ AI ກັບ CamCraft](@/guide/automate/ai.md) ສຳລັບການຕັ້ງຄ່າຜູ້ໃຫ້ບໍລິການ, ໄຄລເອນພາຍນອກ, ຂໍ້ຈຳກັດໃນປັດຈຸບັນ ແລະ ວຽກ CAM ທີ່ເຮັດເປັນຕົວຢ່າງສີ່ວຽກ.

## ຍົກເລີກ (undo) ແລະ ເຮັດຄືນ (redo)

ແຕ່ລະເຄື່ອງມືທີ່ປ່ຽນແປງຂໍ້ມູນແມ່ນໜຶ່ງຂັ້ນຕອນຍົກເລີກ, ແລະ `undo` / `redo` ເດີນຕາມປະຫວັດດຽວກັນກັບ Ctrl+Z / Ctrl+Y. ໃນໂໝດທີ່ເຊື່ອມຕໍ່ ນັ້ນແມ່ນປະຫວັດຂອງໜ້າຕ່າງທີ່ເປີດຢູ່, ດັ່ງນັ້ນທ່ານສາມາດຍົກເລີກຂັ້ນຕອນຂອງເອເຈນດ້ວຍມືໄດ້, ແລະ ເອເຈນກໍສາມາດຍົກເລີກຂັ້ນຕອນຂອງທ່ານໄດ້.

## ການປະຕິເສດ

ເຄື່ອງມືທີ່ເຮັດສິ່ງທີ່ຖືກຂໍບໍ່ໄດ້ ຈະຕອບດ້ວຍຂໍ້ຜິດພາດທີ່ລະບຸຊື່ເຄື່ອງມື ແລະ ເຫດຜົນ, ຕົວຢ່າງ `edit_operation: ...`, ແລະ ເອກະສານບໍ່ປ່ຽນແປງ. ອາກິວເມນທີ່ເຄື່ອງມືບໍ່ຮູ້ຈັກຈະຖືກປະຕິເສດ ແທນທີ່ຈະຖືກເມີນເສີຍ, ດັ່ງນັ້ນການພິມຜິດຈຶ່ງບໍ່ເຄີຍຖືກອ່ານວ່າ "done" (ສຳເລັດແລ້ວ). ໃຊ້ເຫດຜົນດຽວກັນກັບທີ່ໜ້າຕ່າງໃຫ້: ເບິ່ງ [ການອ່ານການປະຕິເສດ](@/guide/reference/refusals.md). ຄວາມຜິດພາດພາຍໃນທີ່ບໍ່ຄາດຄິດຈະຖືກດັກຈັບ ແລະ ລາຍງານເປັນການປະຕິເສດ; ມັນບໍ່ໄດ້ຈົບເຊດຊັນ.

`save_project` ທັບໄຟລ໌ທີ່ເປີດ ຫຼື ບັນທຶກຄັ້ງສຸດທ້າຍ ຈະຖືກປະຕິເສດ ເມື່ອໄຟລ໌ນັ້ນໃນດິດໄດ້ປ່ຽນໄປຫຼັງຈາກເຊດຊັນເປີດ ຫຼື ບັນທຶກມັນ. ຕົວຢ່າງ, ໜ້າຕ່າງ CamCraft ທີສອງ, `git pull` ຫຼື ເພື່ອນຮ່ວມງານໃນໂຟນເດີທີ່ໃຊ້ຮ່ວມກັນ ໄດ້ຂຽນມັນ. ຂໍ້ຜິດພາດຈະລະບຸຊື່ໄຟລ໌. ໃຫ້ບັນທຶກໄປຫາເສັ້ນທາງໄຟລ໌ອື່ນ, ຫຼື ເອີ້ນເຄື່ອງມືອີກຄັ້ງດ້ວຍ `overwrite: true` ເພື່ອແທນທີ່ໄຟລ໌. ໃນໜ້າຕ່າງ, Save ຈະສະແດງຄຳຖາມສຳລັບກໍລະນີດຽວກັນ.

ການແກ້ໄຂບາງຢ່າງສຳເລັດ ໂດຍມີຊ່ອງຂໍ້ມູນ `warning` ຢູ່ລະດັບເທິງສຸດ ແທນທີ່ຈະຖືກປະຕິເສດ. ສຳລັບ **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` ແລະ `set_operation_area` ຈະມີ `"warning"` ເມື່ອເຄື່ອງມືບໍ່ມີຕຳແໜ່ງໃດຢູ່ພາຍໃນບໍລິເວນທີ່ແນ່ນອນ ເຊິ່ງ `generate` ຈະດຳເນີນການຕັດ (ຫຼັງຈາກຫັກລັດສະໝີເຄື່ອງມື ແລະ `stock_to_leave` ອອກແລ້ວ), ໂດຍເຕືອນວ່າ `generate` ຈະປະຕິເສດບໍລິເວນນັ້ນ ເພາະມັນແຄບກວ່າເຄື່ອງມື. ໃນທາງກົງກັນຂ້າມ, `edit_operation` ຂອງ **Slot** ທີ່ປ່ຽນ `width`, `stock_to_leave` ຫຼື `floor_radius` ຈົນເຮັດໃຫ້ເຄື່ອງມືກວ້າງກວ່າ `width - 2 * stock_to_leave` ຈະຖືກປະຕິເສດທັນທີ ແລະ ເອກະສານຈະບໍ່ຖືກປ່ຽນແປງ.

## ຄວາມປອດໄພ

ຕົວແທນ AI (agent) ຕ້ອງປະຕິບັດຕາມກົດດຽວກັນກັບທ່ານ. `verify` ລາຍງານສິ່ງທີ່ຈະຂັດຂວາງການ post, ແລະ `post` ຈະປະຕິເສດພ້ອມບອກເຫດຜົນ ເມື່ອການດຳເນີນງານໃດໜຶ່ງລ້າສະໄໝ, ການກວດສອບຂອງການດຳເນີນງານເອງພົບສິ່ງທີ່ບໍ່ປອດໄພ, ການຈຳລອງພົບການກິນເນື້ອຊິ້ນສ່ວນເກີນ (gouge), ຫຼື ເກີນຂີດຈຳກັດຂອງເຄື່ອງຈັກ. ບໍ່ມີທາງທີ່ຕົວແທນ AI ຈະຂ້າມການກວດສອບເຫຼົ່ານີ້ໄດ້. ໂປຣແກຣມທີ່ post ແລ້ວ ຍັງຕ້ອງໄດ້ພິສູດຕາມວິທີປົກກະຕິ: ກວດເບິ່ງມັນໃນຕົວເບິ່ງ G-code, ແລະ ພິສູດມັນເທິງເຄື່ອງຈັກ (ການຕັດອາກາດໂດຍບໍ່ຖືກວັດສະດຸ, ເດີນເທື່ອລະໜຶ່ງແຖວ (single block), ປັບຫຼຸດອັດຕາປ້ອນດ້ວຍ feed override) ກ່ອນການຕັດວັດສະດຸ. ເບິ່ງ [ການ post](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## ການກວດຄັ້ງທຳອິດ

ກ່ອນອື່ນ ໃຫ້ກວດເບິ່ງສະຖານະເຊີບເວີ CamCraft ແລະ ລາຍການເຄື່ອງມືຂອງໄຄລເອນ (client). ການສະແດງລາຍການເຄື່ອງມື (`tools/list`) ບໍ່ຕ້ອງມີການຮ້ອງຂໍຫາໂມເດລ ຫຼື ການເອີ້ນຜູ້ໃຫ້ບໍລິການທີ່ເສຍຄ່າ. ຖ້າທ່ານໃຊ້ຄຳສັ່ງ (prompt) ໃຫ້ຕົວແທນ AI, ຜູ້ໃຫ້ບໍລິການຂອງມັນສາມາດຄິດຄ່າບໍລິການສຳລັບການສົນທະນານັ້ນ:

> ໃຊ້ສະເພາະເຊີບເວີ CamCraft ເທົ່ານັ້ນ. ສະແດງລາຍການເຄື່ອງມືຂອງມັນ, ແລ້ວເອີ້ນ `list_operation_types` ດ້ວຍ `{}`. ລາຍງານຊະນິດຂອງການດຳເນີນງານທີ່ມີໃຫ້. ຢ່ານຳເຂົ້າ, ແກ້ໄຂ, ສ້າງເສັ້ນທາງ, ບັນທຶກ ຫຼື post ສິ່ງໃດ.

ຄວາມສຳເລັດ ໝາຍເຖິງ ໄດ້ລາຍການເຄື່ອງມືທີ່ບໍ່ຫວ່າງເປົ່າ ແລະ ຜົນລັບທີ່ມີຊະນິດການດຳເນີນງານ, ພາຣາມິເຕີ ແລະ ຄ່າເລີ່ມຕົ້ນ, ບໍ່ແມ່ນພຽງແຕ່ໂມເດລບອກວ່າມັນເຊື່ອມຕໍ່ແລ້ວ. ໃນໂໝດແນບກັບໜ້າຕ່າງ (attached mode), ໃຫ້ເອີ້ນ `get_job` ນຳ ແລະ ປຽບທຽບການຕັ້ງຄ່າຂອງມັນກັບໜ້າຕ່າງທີ່ເປີດຢູ່. ຂັ້ນຕອນນີ້ເປັນການອ່ານຢ່າງດຽວ. ໃນໂໝດ headless, ວຽກເອກະລາດທີ່ຫວ່າງເປົ່າ ຖືເປັນເລື່ອງປົກກະຕິ. ການກວດທັງສອງຢ່າງບໍ່ໄດ້ພິສູດວ່າໂປຣແກຣມການກັດປອດໄພ. ຖ້າມັນລົ້ມເຫຼວ, ໃຫ້ອ່ານ [ການວິນິດໄສການເຊື່ອມຕໍ່](#connection-diagnostics) ກ່ອນຮ້ອງຂໍການແກ້ໄຂໃດໆ.

---

**ສະເໜີການປ່ຽນແປງ:** [ແກ້ໄຂຄຳແປ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28lo%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=lo&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ຫຼື [ແກ້ໄຂຂໍ້ຄວາມພາສາອັງກິດ](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28lo%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=lo&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
