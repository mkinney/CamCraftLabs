+++
title = "AI 智能体（MCP）"
description = "让 AI 智能体操控 CamCraft：设置、运行模式、工具、撤销和安全。"
weight = 2
aliases = ["guide/mcp/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

CamCraft 内置一个 [Model Context Protocol](https://modelcontextprotocol.io)（MCP）服务器。连接到它的 AI 智能体可以像在窗口中操作一样构建任务：导入模型、设定毛坯、添加刀具和工序、生成刀具路径、进行校验、后处理输出 NC 程序，以及撤销所做的操作。智能体所做的每项更改都执行与窗口相同的可撤销命令，因此各项检查和撤销历史的行为完全一致。

## 启动服务器

该服务器是命令行工具的一部分：

```
camcraft-cli mcp
```

它通过标准输入和标准输出使用 JSON-RPC 2.0 通信，每行一条消息（MCP stdio 传输方式），因此 stdout 上绝不会打印其他任何内容。通常无需手动运行它：MCP 客户端会将其作为子进程启动并与之通信。

### 运行模式

| 模式 | 启动方式 | 智能体操控的对象 |
|---|---|---|
| **无界面** | `camcraft-cli mcp` | 由服务器保存在内存中的一个文档。没有窗口。 |
| **连接到已打开的应用** | 用 `camcraft-ui --mcp-port <port>` 启动应用（或设置 `CAMCRAFT_MCP_PORT`），然后由客户端运行 `camcraft-cli mcp --connect 127.0.0.1:<port>` | 打开窗口中的文档，实时操作：可以看着智能体工作，其操作步骤会记入窗口的撤销历史。 |

除非主动启用，否则连接模式处于关闭状态。应用仅在环回地址（127.0.0.1）上监听，一次只为一个客户端提供服务，默认情况下，客户端 300 秒内未发送任何完整行即会被断开连接。如果有另一个客户端在等待连接，活动的 `--mcp-port` 会话还会在 30 分钟后（或在 `--mcp-idle-timeout` 更长时，经过该时间后）让出。排队的客户端如果在正常关闭之前发送过消息，仍算作在等待，因为 TCP 无法区分正常关闭与等待应答的写端半关闭。端口 `0` 表示自动选择一个空闲端口。

要延长空闲时间窗口，请设置 `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800`。`CAMCRAFT_MCP_IDLE_TIMEOUT` 提供同一个值；两者同时存在时以命令行选项为准。请使用 64 位无符号整数可容纳的非负整秒数。`0` 禁用空闲超时（包括在 UI 连接上完成身份验证之后），并禁用 30 分钟的会话让出。环境变量为空白时使用默认值。值无效时会中止启动，并给出指明具体错误的信息。UI 连接仍要求在五秒内发出有效的 hello 消息。行限制、单客户端占用和关闭行为保持不变。请在应用上设置此选项，而不是在 stdio 桥接程序上设置。应用关闭连接后，桥接程序不会自动重新连接。

<a id="setting-up-an-mcp-client"></a>

### 设置 MCP 客户端

请在客户端中使用**本地 stdio** 服务器。客户端会启动 `camcraft-cli`；不要将应用的 TCP 地址作为 HTTP 或 SSE URL 输入。连接模式仍使用 CLI 作为 stdio 桥接程序。

这些说明已对照 v0.26.0 之后的 CamCraft 源代码以及所链接的客户端文档进行核对。客户端菜单可能会发生变化。

#### 查找已安装的可执行文件

请使用完整路径，不要使用依赖客户端 PATH 的单纯命令名。请保留完整的安装内容，包括其资源文件。

| 操作系统和安装方式 | CLI 路径 | 连接模式所用的应用路径 |
|---|---|---|
| macOS，应用已移至 `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows 安装程序，默认的每用户文件夹 | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows 便携版 zip | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB 或 RPM | `/usr/lib/camcraft/camcraft-cli`（另有包装脚本 `/usr/bin/camcraft-cli`） | `/usr/lib/camcraft/camcraft-ui`（另有包装脚本 `/usr/bin/camcraft`） |
| Linux tarball 压缩包 | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

在 macOS 上，应用位置不同时，路径前缀也随之改变。Windows 安装程序默认按用户安装。其 **all users** 模式则建议使用 `%ProgramFiles%\camcraft`。这两个文件夹都可以更改。请使用快捷方式目标中的实际文件夹。将 `%LOCALAPPDATA%` 或 `%ProgramFiles%` 填入客户端条目之前，请先展开为完整路径；表格中的这些缩写并不是可移植的客户端变量。便携版压缩包可以解压到任意位置。对于 AppImage、Flatpak 或 Snap，请使用该软件包自身的启动机制；不要认为其内部可执行文件的路径与 tarball 的相同。

Windows 和 Linux 的文件夹中，可执行文件旁必须有 `assets/posts` 和 `assets/machines`。macOS 应用包将它们保存在 `Contents/Resources/assets` 下。自 v0.25.0 起，支持指向已安装可执行文件的符号链接。仅复制二进制文件得到的**副本**不是一个安装：它找不到这些资源文件。不要将它移出其所在文件夹。

下面的示例使用 macOS 路径。使用前请替换为实际的安装路径。在 JSON 中，Windows 反斜杠需要转义，例如 `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`。在 TOML 中，像 `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` 这样的字面量字符串无需将反斜杠写两遍。不要在 JSON 或 TOML 的命令值内加 shell 引号。

#### 选择无界面模式或连接模式

| 客户端 | 无界面模式配置 | 连接模式配置 |
|---|---|---|
| Claude Code | `claude mcp add`，最后一个参数为 `mcp`，见下文 | 同一命令，使用 `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON，`args: ["mcp"]` | 同一条目，使用 `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML，`args = ["mcp"]` | 同一 TOML 表，使用 `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON，`args: ["mcp"]` | 同一条目，使用 `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

使用**连接**模式时，请先启动已安装的应用。在 macOS 终端中：

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

在 Linux 上，按同样的方式给已安装应用的完整路径加引号。在 Windows PowerShell 中，使用调用运算符和实际路径，例如：

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

保持此应用打开。在客户端配置中使用相同的端口。断开其他已附加的客户端：应用一次只服务一个客户端。如果端口为 `0`，请从应用日志中读取所选端口，并替换下文中的 `7777`。无界面模式不需要应用，也不共享已打开窗口中的文档或撤销历史。每个无界面进程在内存中拥有自己的文档。如果需要在进程退出后保留后续的编辑，请明确保存项目。

#### Claude Code

在 shell 中运行以下命令中的**一条**。`--` 之前的选项属于 Claude Code；其后的命令和参数属于 CamCraft。用户作用域将该配置项存储在 `~/.claude.json` 中，对所有项目生效。

无界面模式：

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

附加模式：

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

在 Windows 上，使用相同的命令，并使用加引号的 Windows 可执行文件路径。不要在该路径前加 `&`：启动它的是 Claude Code，而不是 PowerShell。要切换模式，请用 `claude mcp remove --scope user camcraft` 删除旧配置项，然后添加另一种形式。启动一个新的 Claude Code 会话。使用 `claude mcp get camcraft` 或 `/mcp` 查看连接状态和工具权限。请参阅 [Claude Code MCP 参考文档](https://code.claude.com/docs/en/mcp)。

#### Claude Desktop

打开 **Settings > Developer > Edit Config**。将 `camcraft` 配置项合并到现有的 `mcpServers` 对象中；保留其他服务器。

| 操作系统 | 配置文件 |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

无界面模式：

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

附加模式，在启动应用监听器之后：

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

保存，完全退出 Claude Desktop，然后重新打开。在 **Connectors** 中查看 CamCraft 的工具。CamCraft 本身不需要 Node.js 或 `npx` 包装器。请参阅官方的[本地服务器设置指南](https://modelcontextprotocol.io/docs/develop/connect-local-servers)。

#### Codex

将**一个**表合并到 `~/.codex/config.toml`（或自定义 `CODEX_HOME` 下的配置文件）中。不要将同一个表声明两次。受信任项目的 `.codex/config.toml` 也可以保存此配置项。

无界面模式：

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

附加模式：

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

启动一个新的 Codex 会话。`codex mcp list` 显示已注册的服务器；在终端客户端中使用 `/mcp` 查看可用工具。请参阅 [Codex MCP 参考文档](https://developers.openai.com/codex/mcp)。

#### Cursor

在项目中使用 `.cursor/mcp.json`，或使用 `~/.cursor/mcp.json` 使其对本计算机上的所有项目生效。将服务器合并到现有对象中。这些是本地编辑器/CLI 设置，而不是托管的 Cloud Agent 配置。

无界面模式：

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

附加模式：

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

保存文件。在 Cursor 的 MCP 设置中查看该服务器，启用它，并在需要时重新连接。首次检查期间保持工具审批处于启用状态。请参阅 [Cursor MCP 参考文档](https://cursor.com/docs/context/mcp)。

<a id="connection-diagnostics"></a>

#### 连接诊断

| 现象 | 检查与处理 |
|---|---|
| 找不到可执行文件、出现 `ENOENT`，或进程无法启动 | 在客户端所在的环境中检查完整路径。带空格的内容应保持在同一个命令字符串内。在 Windows 上使用 `camcraft-cli.exe`。终端的 PATH 可能与桌面客户端的 PATH 不同。 |
| `no posts folder found` 或 `no machines folder found` | 恢复完整的软件包。使用其中已安装的可执行文件或指向它的符号链接，而不是复制出来的二进制文件。仅能成功列出工具，并不能证明后处理器资源文件存在。 |
| `camcraft-cli: mcp --connect ...` 报告连接被拒绝 | 先用 `--mcp-port 7777` 启动应用。端口要一致。不要配置 HTTP/SSE。 |
| 附加的客户端一直等待或断开连接 | 断开另一个客户端。在五分钟空闲超时后重新连接。检查应用日志和客户端的 MCP 日志。 |
| 编辑配置后没有任何工具 | 检查 JSON/TOML 语法，重启或重新连接客户端，并查看其服务器状态和权限。 |
| 工具拒绝某个文件路径 | 阅读消息中指明的原因。使用运行服务器的计算机上的绝对路径。检查访问权限和该工具的限制。实时模式下，`open_project` 和 `new_document` 拒绝替换已打开的文档；请在应用中使用 File > Open 或 File > New。不要为了让测试通过而放宽拒绝条件。 |

## 代理可以执行的操作

通常的流程是 `import_model`、`set_stock`、`add_tool`、`add_operation`、`generate`、`verify`、`post`。服务器对客户端第一条消息的回复也是这样说明的，并且 `get_job` 可随时返回整个文档。当前的权威工具列表以客户端的 `tools/list` 调用返回的内容为准；下面各组是当前 `main` 中的工具。

| 领域 | 工具 |
|---|---|
| 文档与历史记录 | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| 帮助 | `list_tips` |
| 模型、模型组和共享几何 | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF 和 SVG 轮廓 | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| 雕刻文字 | `insert_text` |
| 快速工序（按尺寸生成形状） | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| 轮廓字体文字（封闭形状） | `insert_outline_text` |
| 装夹与零点偏移 | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| 夹具与装夹 | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| 刀具与刀柄 | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| 材料与切削数据 | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| 工艺卡 | `export_setup_sheet_pdf` |
| 仿真任务 | `export_sim_job` |
| 刀具的刀体与编号 | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| 刀具组件与装配体 | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| 工序 | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| 阵列文件夹 | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| 按数值生成的孔阵列（无需模型） | `add_hole_pattern` |
| 板材排样（无状态布局） | `nest_sheet` |
| 将一个拾取的孔加入或移出孔列表 | `add_picked_hole`, `remove_picked_hole` |
| 根据拾取的一个平的面设置平面工序的倾斜平面（3+2） | `set_tilt_from_face` |
| 拾取几何 | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| 生成、校验、后处理 | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie 名义值检测 | `create_agie_inspection`, `export_agie_inspection` |
| 测头测量结果导入 | `import_probe_results` |

文档标签页工具仅在附加的实时窗口中有效。`list_documents` 返回固定不变的 ID，并标识活动标签页。在后处理正在运行或正在停止的过程中，`activate_document` 和 `close_document` 会拒绝执行。其他 MCP 工具作用于活动标签页；在图形界面中切换标签页不会通知代理。搁置的工作会一直等待，直到其标签页再次成为活动标签页。

共享几何是一个命名的拾取列表，工序将来可以共用它；目前工序还不能关联到它。`create_shared_geometry` 接受 `picks`（零件模型或 DXF 轮廓上的 `list_features` ID；完全重复的项会被丢弃）和一个可选标签，并为该几何分配一个固定不变的 `GeometryN` 键。重命名和删除工具接受键或标签。重命名保留键和拾取项；删除不会改动任何模型，撤销可恢复其拾取项。每次更改是一个撤销步骤；无效的拾取项、空白或已被占用的标签、未知的名称都会被拒绝，消息中会指明出错项的名称，且不做任何更改。`list_shared_geometries` 是只读的。共享几何保存在项目文件中；包含共享几何的项目无法用旧版本打开。

`list_tips` 以数据形式返回帮助提示。它是只读的，既不更改文档，也不更改撤销历史。同样的四条提示位于窗口的 **Help > Tips** 中，起始页还可以在常规操作下方显示一条提示。在生成、导入、AI 工作或毛坯预计算运行期间，起始页提示会隐藏。**Don't show again** 保存在每个用户各自的偏好设置中，**Help > Tips** 始终可用，并可恢复起始页提示。**Show me** 打开某条提示对应的指南页面。

`finish_setup_guide` 通过一次调用新建一个装夹。其可选的 `builtin` 或 `path` 为该装夹指定单独的机床，可选的 `post`（来自 `list_posts` 的内置后处理器名称）为它指定单独的后处理器；省略 `post` 时沿用文档的后处理器。设置后处理器的调用会先征求确认，与任何更改后处理器的操作一样。

`list_operation_types` 返回每种工序的参数、参数类型和默认值；`list_tool_catalog` 和 `list_holder_library` 返回代理可以添加的内置刀具和刀柄。`list_tool_catalog` 接受筛选条件：`kind`（例如 `"drill"`）、以 mm 为单位的 `min_diameter` / `max_diameter` 范围、`query`（名称中的文字），以及用于返回简短行的 `compact: true`。完整目录太长，超出了 AI 聊天面板的回复上限。

无论是首次导入还是更新，`import_model` 的回复都包含 `source`，即模型所链接文件的 `path` 和 `sha256`。它接受 SolidCraft 的 `.sc` 和 `.solidcraft` 文件。更新时还会给出 `changes`，使该模型的工序过期，并且不会执行生成或后处理。`set_model_link` 属于 AI Chat 面板发送给本地模型的核心工具集。

`turn_part` 按照 Setups 页面中旋转行的方式旋转某个装夹中的零件。`deg` 是绕 X、Y 和 Z 的三个角度：零件从建模时的姿态旋转**到**这些角度，或者在使用 `by: true` 时从当前姿态再旋转**这么多**角度。`pivot` 保持零件上位于工件坐标系原点的点不动（`wcs_origin`，默认值），或者保持零件包围盒的中心位置不动（`part_centre`）。`setup` 指定装夹的名称；未指定时使用活动装夹。一次调用是一个撤销步骤。以下情况调用会被拒绝，并在消息中指明出错项的名称：装夹未知、`deg` 不是三个数、使用了其他枢轴选项、装夹中没有零件，以及旋转不产生任何变化。

`add_operation` 和 `edit_operation` 接受 `rest.source`，其值可以是 `list_operation_types` 列出的两个词中的任意一个：`entered_tool` 或 `previous_operations`。残料参数组中不存在的键（例如 `rest.previous_tool`）仍会被拒绝，并在消息中指明该键的名称。

对于 `Drill` 工序，`top_z` 是钻孔固定循环的 R 平面（即快速移动结束、进给移动开始的位置，而不是孔口）。新建的 `Drill` 中，`top_z` 默认为模型顶面上方 2 mm（对于 `add_hole_pattern`，则为毛坯顶面上方 2 mm）。将 `top_z` 设在孔的顶部时，仍可生成并进行后处理，但会附带一条 `R plane on hole top:` 提示。

对于 `Contour` 工序，`add_operation` 和 `edit_operation` 接受可选的 `finish`（`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`，默认值为 `0.25`、`1`、`0`）和 `finish_feed`（正数，单位 mm/min）。传入 `"finish": {}` 会以默认值启用该精加工序列，`"finish": null` 会将其移除，`"finish_feed": null` 会清除进给覆盖值，使精加工走刀和光刀走刀沿用 `feed`；省略任一键则保留其当前值。

对于软钳口，`add_accessory` 接受 `preset`，即九种标准现货尺寸之一（请参阅[装夹](@/guide/set-up/workholding.md)）。对于软钳口，`add_accessory` 和 `set_accessory` 接受 `bolt_centres`、`screw` 和 `material`；`null` 会清除螺栓中心或螺钉。未知的预设、用于其他附件类型的 `preset` 以及未知的材料都会被拒绝，并在消息中指明出错项的名称。

### 工具参考与本地模型提示词

`camcraft-cli mcp reference` 输出一个列出所有工具的 Markdown 表格，包含各工具的参数和完整说明。它读取的表与 `tools/list` 相同，因此永远不会过时。`camcraft-cli mcp prompt` 输出供本地模型使用的精简提示词（例如通过 Ollama、LM Studio 或 `llama-server` 运行的模型）：先是工作规则，然后每个工具占一行。AI Chat 面板的 Local Prompt-JSON 预设发送同样的规则。

### 对齐与原点

`align_part_cylinder` 接受来自 `list_features` 的一个圆柱壁面 `pick`。选择 `target: "x"`、`"y"` 或 `"z"`（默认为 Z）。可选的 `flip` 使轴线反向；`angle_deg` 使对齐后的零件绕该轴线旋转。此操作改变的是零件的对齐方式，而不是工件坐标系。

`place_setup_origin` 保持工件坐标系的旋转不变。将 `source` 设为 `model_box` 或 `stock_box`，并配合 `point: "corner"` 或 `"centre"`。使用 `source: "vertex"` 和一个顶点 `pick`，可将原点放在特征上。这两个工具都接受指定名称的 `setup`；省略时使用当前活动的装夹。每次更改是一个撤销步骤。

### 后处理选项

`get_post_options {}` 读取文档选项。给出 `setup` 可读取指定名称装夹的解析后选项和 `follows_document` 状态。`set_post_options` 使用同样的显式目标：不带 `setup` 时更改文档，即使当前活动的是另一个装夹。省略的字段保持其当前值。

例如，`set_post_options {"setup":"Finish","per_op":true}` 为 Finish 设置其自己的选项。`set_post_options {"setup":"Finish","follow":true}` 使其恢复为跟随文档。不要将 `follow: true` 与选项字段组合使用。选项包括 `skip_stops`、`per_op`、`threading`（`g32` 或 `g76`）、`end_units`（`leave`、`inch`、`mm`）、`smoothing`、`between_setups` 和 `explain`。可接受的值请查看 `tools/list`。

`detect_holes` 在其 `skipped` 字段中报告它未创建的孔：在认定每个孔都已生成工序之前，请先读取该字段。被拒绝的镗孔不会被悄悄替换为钻孔。使用 `model` 时，每个孔都有一个 `floor`：`through`、`confirmed` 或 `unresolved`（孔的出口悬空，并不是孔底面）。

### 外部 NC 仿真

`simulate_gcode` 可通过本地 stdio 上的无界面 MCP 使用。请提供服务器工作目录下的一个受信任的本地 UTF-8 常规文件。路径检查只是针对受信任输入的一种约定。目录项可能在检查与打开之间发生变化。文件大小上限为 16 MiB，解析器预算上限为 100,000 次移动。固定循环在运行前按其预估展开量计数。传入 `path` 以及实际的 `initial_position_mm`，后者以 `[X, Y, Z]` 形式给出，位于首个运动的工作坐标框架中。使用 `tool_map` 将程序刀号绑定到文档中的刀具，例如 `{"7":"EM-0400-2FL"}`。其他 T 号使用文档中的刀具号。提供 `setup` 可选择指定名称的装夹，省略则使用当前活动的装夹。`dialect` 默认为 `rs274`。支持的铣削 ISO G 代码方言见 `tools/list`。PICOMAX Klartext 不在本工具的范围内。

响应包含程序分段数和移动数、采样毛坯，以及在装夹有目标时的偏差。检查结果在可用时带有源程序行号。针对整个程序的问题和备注说明那些没有源程序行或无法执行的检查。夹具按其封闭网格判定，与 `verify` 中相同，因此刀具可以穿过虎钳的间隙。没有封闭网格的夹具按其包围盒判定。该报告不会改动文档及其已生成的工序。

### 后处理脚本

`list_posts {}` 列出内置后处理器和用户的 `.cps` 文件。每一行给出支持的机床类型、程序单位、文件扩展名和声明的选项。`select_post {"post":"Haas"}` 以一个撤销步骤选定文档的后处理器。对自定义脚本给出 `.cps` 路径，使用默认值则给出 `null`。

`preview_post` 运行脚本并返回程序文本，不写入文件。给出 `source` 或 `path`，以及一个 `sample`（`Facing`、`Contour`、`Pocket`、`Drilling`）。省略 `sample` 时使用文档中的工序及其安装的机床。`machine` 仅用于示例。脚本出错时返回 `ok: false` 和出错行号，行号从一开始计数。`findings` 按 `verify` 的检查发现的结构给出警告。

当程序检查关卡或某条警告拒绝 `post` 或 `preview_post` 时，应答保留其文本，并添加结构化内容：`reason`（同一文本）和 `findings`，结构与 `verify` 的检查发现相同。已写出的 `post` 在 `findings` 中列出其自身的警告。

`save_post_script {"file":"my-post","source":"..."}` 保存到 `CAMCRAFT_POSTS` 下，或保存到用户数据文件夹中的 `camcraft/posts` 下。请给出不带路径的文件名。使用 `"overwrite": true` 可替换现有文件。实时运行的应用程序在保存或选定后处理器之前会先询问。启动无界面服务器（`camcraft-cli mcp`）时加上 `--allow-post-save` 可启用保存功能。

`get_readback {}` 运行文档安装的后处理器，不写入文件。它可以检查内置 Heidenhain Klartext 后处理器在受支持坐标框架下输出的一个程序。该建议性报告给出 `verdict`、`blocks_post`、`findings` 以及省略的检查结果数量（`more`）。每条检查结果给出规则、严重程度、程序行号或 `null`，以及消息。对于不受支持的输出，结论为 `not-checked`，报告给出原因。如果后处理器拒绝该程序，本工具返回该拒绝信息。`post` 响应中包含针对其写出程序的 `readback` 报告，使用了后处理器覆盖时也是如此。

<a id="agie-nominal-inspection"></a>

### Agie 名义值检测

在当前活动的装夹上安装 Classic 2S 模板。将一个 DXF 放在 10 mm 参考方块的顶面上，并将工件 Z 原点设在其顶面。使用 `list_features` 识别封闭链。将其 ID、工程图名称、工序名称、0.25 mm 电极丝刀具以及 3 mm 孔的中心传给 `create_agie_inspection`。起点坐标是以毫米为单位的世界坐标 XY。该工序没有加工条件，可以保存并重新打开。

使用已保存的工序名称和一个新目录调用 `export_agie_inspection`。目录名的最后一部分用作大写的 DOS 文件主名。等效的 CLI 命令为 `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`。桌面版的创建表单位于 **Setup → Post → Agie nominal inspection** 下。选择已保存的工序即可使用 **Export Agie inspection setup**。

导入 ISO 几何图形，并在脚本导入期间将其 SBR 与 SBL 保存在一起。创建一个新工件，并确认加工步数为零。原生工件的长度和宽度为零，因为实际毛坯的 XY 尺寸未知。轮廓使用项目的工件基准。实际毛坯 Z 以及未给出机床限制时的行程仍未经验证。该任务选用控制器的垂直引导默认值。装夹固定、实际进刀和退刀路径以及实际生效的电蚀设置仍未经验证。

在离线的 Classic 2S 上，对该任务的正式检查报告工艺参数未定义（`Technologie: te definiëren`）。对整个工件进行检查时还会报告其尺寸过小（`Dimensions X, Y, Z: Waarde te laag`），因为检测工件将其未知的长度和宽度记录为零。

### 仿真任务

`export_sim_job` 将一个装夹的仿真任务写入一个新的或空的 `directory`；当项目有多个装夹时必须给出 `setup`。它与 [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job) 是同一种导出，该处列出了文件和拒绝情形。它不会更改任何文档。

### 刀具库与机床刀具表

`import_tool_library` 和 `export_tool_library` 接受原生 `.camtools` 文件，以及 Tormach PathPilot `.csv` 刀具表和 Hurco WinMax `.TCM` 库。可传入可选的 `format`（`"auto"`、`"camtools"`、`"pathpilot"` 或 `"hurco"`）和 `units`（`"mm"` 或 `"inch"`，对于控制器刀具表默认使用文档单位）。Hurco `.TCM` 导出会拒绝刀柄未声明量规长度的刀具（绘制的轮廓、导入的实体、组件叠层）：请将此类刀具导出为 `.camtools`。字段映射和拒绝情形见[刀具与刀具库](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax)。

### 刀具组件与装配体

可转位刀具可以由多个组件构成：刀柄或转接器、带刀片座的刀体，以及刀片。`list_tool_components` 列出内置组件、您的组件库中的组件和文档中的组件。使用 `compatible_with` 时，它只保留能与给定组件配合的组件，例如可安装某刀片的刀体。`set_tool_assembly` 将文档组件叠装到一把刀具上，刀具的直径、圆角半径和刀柄实体随叠装结果确定。`get_tool_assembly` 读回该叠装。`upsert_tool_component` 编辑一个共享组件，所有由它构成的刀具在同一撤销步骤中一起改变。`set_tool_component_mesh` 通过 STEP、STL 或 OBJ 文件为组件赋予实体，按其安装坐标系放置，作为主轴或车床实体。`edit_user_holder` 按刀柄的形状（锥度、夹紧、内孔、量规长度、刀柄前端和最大直径）编辑刀柄，与刀柄表单一样，在一个撤销步骤中完成。`sync_tool_component` 将组件的库中副本带入文档。`save_library_component` 和 `delete_library_component` 更改您的组件库文件。它们属于文件编辑，无法撤销。内置组件为只读。

### 后台生成与取消

在 **Headless** 模式（`camcraft-cli mcp`）下，`generate` 在后台工作线程上运行（对于未指定名称的 `generate {}`，按程序顺序每次处理一个工序，跳过已是最新的工序或在轮到之前已被移除的工序）。附加模式（`--connect`）仍为同步执行。

被拒绝的工序不会使未指定名称的 `generate` 停止：其后的每个工序仍会生成，并且与应用程序中一样，每次生成都是一个真实的、可撤销的步骤。随后该调用返回一个错误，按程序顺序每行列出一个被拒绝的工序，最后一行为 `generated: A, B`，列出它确实生成了的工序。指定名称的 `generate` 会重新生成所指定的工序，无论其处于何种状态。脚本中的 `cam.generate()` 行为相同。要重建所有工序（无论是否最新），请参阅[全部重新生成](@/guide/automate/mcp-regenerate-all.md)。

当无界面 `generate` 工作线程运行时：

- 其他调用在会话线程上立即应答，因此 JSON-RPC 回复的到达顺序可能与请求顺序不一致（通过 `id` 匹配）。
- `get_job` 立即读取实时文档，并报告工序的当前状态（`"never"` 或 `"stale"`），直到工作线程完成并写入刀具路径（`"ok"`）。
- `save_project` 立即应答，并按文档当前状态写入，不包含尚未写入文档的刀具轨迹（常规的只读规则和过期文件 `overwrite` 规则仍然适用）。
- 当某个工作线程处于活动状态时，第二个 `generate` 会被拒绝，已取消但仍在停止过程中的工作线程也算在内（`generate: another generate is running (<name>) - wait for its worker to finish`）。
- 工作线程运行期间，`open_project` 和 `new_document` 会被拒绝（`open_project: refused while generate runs (<name>) - wait for its worker to finish`）。
- 允许在目标工序的工作线程运行时编辑或撤销该工序，但工作线程结束时，CamCraft 会检查该工序和缓存的刀具路径是否仍与提交时一致；如果已发生变化，结果会被丢弃，并且 `generate` 返回错误（`generate: <name> - discarded: the operation changed while it generated - generate it again`）。
- 在目标工序的工作线程运行时删除该工序（`delete_operation`、撤销其添加操作的 `undo`，或重命名），会停止本次生成。移除该工序的调用先返回应答。随后 `generate` 立即返回错误（`generate: <name> - stopped: the operation was deleted or renamed while it generated`），并用一行 `not generated: A, B` 列出它未处理的排队工序。工作线程按下文所述方式取消，并在到达下一个取消点时释放其占用的槽位。
- 发送带 `{ "requestId": <id> }` 的 JSON-RPC 通知 `notifications/cancelled`，会取消匹配的无界面 `generate`：清除其余排队工序，对该通知和被取消的请求 id 都不发送响应，任何进行中的结果都会被丢弃，不会改动文档或撤销历史。支持取消的生成器会以协作方式检查取消请求，以便提前停止并释放工作线程槽位：3D 挖槽的分层序列和等高环切在每个 Z 层检查，光栅系列（平行、残脊、混合和侧刃铣）在下一条线处检查，Morph 放样在下一层检查，Pencil 和 Corner 走刀在下一条边或下一段检查，验证器的柄部和刀柄检查在每个切削高度检查，生成任务则在开始处和残料处理之后的边界处检查。被取消的生成器不返回任何刀具路径。其他走刀会先完成当前步骤，然后才释放槽位，因此第二个 `generate` 在一段时间内仍可能被拒绝。当标准输入到达 EOF 时，服务器会等待未被取消的活动工作线程完成并写出应答，然后才退出。

### 板材排样

`nest_sheet` 将 2D 零件排布到矩形板材上，并以无状态方案的形式返回布局：每张板材上的放置位置、数量和利用率，以及未能放置的零件和求解器给出的原因。每个放置项给出 `tx`、`ty`、`angle_deg` 和 `mirrored`。请按以下顺序应用：如果设置了 `mirrored`，先沿 X 镜像（`x` 变为 `-x`），然后绕零件坐标原点逆时针旋转 `angle_deg`，最后平移 `tx` 和 `ty`。对于旋转 90 度或 270 度的镜像零件，采用不同的顺序会得到不同的位置。

## 会话示例

每次调用都是一个 `tools/call`；下面的应答经过缩略。

1. `import_model { "path": "bracket.step" }` - 将模型添加到文档中。
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - 当前装夹的毛坯。长方体或圆柱体毛坯会保留该装夹中原有长方体或圆柱体毛坯的位置（例如在 `fit_stock` 之后）；如需指定位置，请给出 `origin`（[x, y, z]，mm）。尚无毛坯的装夹，或毛坯来自模型的装夹，从原点开始。来自模型的毛坯位于其模型上，并拒绝 `origin`。
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - 将刀具加入文档。
4. 先 `list_operation_types {}`，再 `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - 创建一个以该类型默认值初始化的工序。此时尚未生成。
5. `generate {}` - 为所有不是最新状态的工序生成刀具路径。
6. `verify {}` - 各工序的检查发现以及程序级的后处理关卡；只有在确实会写出后处理结果时，`"ok"` 才为 true。
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - 返回写出的文件名，或拒绝原因。
8. `undo {}` - 如果结果不是想要的，撤销上一次更改。

## AI 助手面板

窗口中有一个停靠面板，无需离开应用即可与 AI 模型对话。通过 **视图 > 面板 > AI 助手** 打开它；它在“属性”面板旁边打开。它调用与外部代理相同的 MCP 工具，因此每次编辑都是可撤销的命令，并经过同样的检查。

该面板提供以下功能：

- **Provider** 和 **模型**。提供方包括 Anthropic (Cloud)、OpenAI (ChatGPT models)、Gemini (Cloud)、Offline local (Ollama)、Local Prompt-JSON 和 Local Q&A (Read-Only)。**Choose model** 列出该提供方的模型。其下方的几行文字说明提供方在何处运行以及模型能做什么。
- **仅离线** 会在发送任何内容之前拒绝所有云端预设。
- **附加选择** 将当前选择随提示一起发送。勾选之前它处于关闭状态。**Attach screenshot** 已禁用：面板提示无法截取视口截图。
- 一个 **Prompt** 输入框，带有 **发送** 和 **取消**。模型调用的每个工具都显示为一张带状态的卡片。
- 支持工具的模型会直接运行大多数工具，但对于执行后处理、删除内容（每个 `delete_` 工具）、替换文档、读取或写入文件（任何带 `path` 或 `output` 的调用），或更改机床、后处理器、摇篮轴、板材任务、零件在主轴模式或装夹额定值的工具，会先征求确认。例如：**post**、**open_project**、**save_project**、**import_model**、**import_tool_library**、**export_tool_library** 和 **load_machine**。不支持工具的本地模型以及 **Local Prompt-JSON** 会在每个更改文档的工具运行前征求确认。**Local Q&A (Read-Only)** 不运行任何工具，并显示一条横幅。确认提示会显示 **需要确认**、工具及其参数，并带有 **Allow** 和 **Deny**。选择 Deny 会告知模型用户已拒绝。
- **撤销旋转** 一键还原一轮对话所做的全部更改。如果之后又手动做过编辑，它会被禁用并拒绝执行。

原生桌面版面板可连接云端提供方和本地 Ollama。密钥优先从环境变量读取，其次通过面板中的 **Set API key...** 从操作系统钥匙串读取。面板中的所有本地预设都使用 Ollama，并且面板没有端点输入框。有关提供方设置、外部客户端、当前限制以及四个完整的 CAM 任务示例，请参阅[在 CamCraft 中使用 AI](@/guide/automate/ai.md)。

## 撤销与重做

每个会修改内容的工具都是一个撤销步骤，`undo` / `redo` 与 Ctrl+Z / Ctrl+Y 遍历同一历史记录。在连接模式下，这就是已打开窗口的历史记录，因此可以手动撤销代理的步骤，代理也可以撤销手动执行的步骤。

## 拒绝

当工具无法完成所要求的操作时，会返回一个指明该工具名称和原因的错误，例如 `edit_operation: ...`，并且文档保持不变。工具不认识的参数会被拒绝而不是忽略，因此拼写错误绝不会被当作 "done"（完成）。窗口给出的拒绝原因在这里同样适用：请参阅[解读拒绝信息](@/guide/reference/refusals.md)。意外的内部故障会被捕获并作为拒绝报告，不会结束会话。

如果上次打开或保存的文件在本会话打开或保存它之后在磁盘上发生了变化，则覆盖该文件的 `save_project` 会被拒绝。例如，第二个 CamCraft 窗口、一次 `git pull` 或共享文件夹中的同事写入了该文件。错误信息会指出该文件的名称。请保存到其他路径，或使用 `overwrite: true` 再次调用该工具以替换该文件。在窗口中，遇到同样情况时“保存”会弹出提示。

有些编辑会成功执行，并附带一个顶层 `warning` 字段，而不是被拒绝。对于 **2D Pocket**，当刀具在 `generate` 将要切削的精确区域内（扣除刀具半径和 `stock_to_leave` 之后）没有任何可处位置时，`add_operation`、`edit_operation`、`set_tool` 和 `set_operation_area` 会包含 `"warning"`，警告 `generate` 将以该区域比刀具窄为由拒绝它。相比之下，对 **槽** 执行的 `edit_operation` 如果更改 `width`、`stock_to_leave` 或 `floor_radius` 后使刀具宽于 `width - 2 * stock_to_leave`，则会被直接拒绝，文档保持不变。

## 安全

代理须遵守与用户相同的规则。`verify` 报告哪些问题会阻止后处理；当某个工序已过期、工序自身的检查发现不安全情况、仿真发现过切，或超出机床限制时，`post` 会拒绝并给出原因。代理无法跳过这些检查。后处理生成的程序仍须按常规方式验证：在 G 代码查看器中仔细检查，并在切削材料之前在机床上试运行验证（空切、单程序段、调低进给倍率）。请参阅[后处理](@/guide/check-and-post/posting.md)。

<a id="first-check"></a>

## 首次检查

先检查客户端中 CamCraft 服务器的状态和工具列表。列出工具（`tools/list`）不需要模型请求，也不需要调用付费提供方。如果使用代理提示，其提供方可能会对该对话计费：

> 仅使用 CamCraft 服务器。列出它的工具，然后以 `{}` 调用 `list_operation_types`。报告可用的工序类型。不要导入、编辑、生成、保存或后置处理任何内容。

成功的标志是得到非空的工具列表，以及包含工序类型、参数和默认值的结果，而不只是模型声称已连接。在连接模式下，还应调用 `get_job`，并将其装夹与已打开的窗口进行比较。此调用是只读的。在无界面模式下，出现一个空的独立任务是正常的。这两项检查都不能证明加工程序是安全的。如果检查失败，请在要求进行任何编辑之前阅读[连接诊断](#connection-diagnostics)。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
