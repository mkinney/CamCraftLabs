> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# 用一个外部智能体驱动 SolidCraft 和 CamCraft

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

一个外部 MCP 客户端（如 Claude Code）可以在一次对话中连接两个桌面应用。SolidCraft 制作零件。CamCraft 导入保存的几何并编制切削程序。这不是 CamCraft 内置的 AI Chat 充当 SolidCraft 客户端。

本指南使用本地文件和两个可见的桌面窗口。它止于软件校验。它不运行机床，也不确立机床安全。命令示例对照源代码和帮助进行了检查，但没有作为完整的双应用会话演练。请使用所安装版本的工具模式。

## 连接两个窗口

先安装两个桌面应用及其匹配的 CLI。把 CLI 加入`PATH`，或使用下面的完整可执行文件路径。为本示例创建一个专用的本地文件夹。该文件夹必须在 SolidCraft 启动之前存在。将下面所有的`/home/USER/cad-cam-demo`替换为它的绝对路径。不要让智能体访问整个主文件夹。

在不同的终端中启动应用：

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

这是两个不同的回环端口，不是 HTTP URL。请保持在本地；不要转发到其他计算机，也不要公开暴露。SolidCraft 从其应用为该端口写入的文件中读取控制令牌。不要把令牌复制到聊天或客户端配置中。关于沙盒包和令牌文件发现，参见其公开的[MCP 文档](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md)。

对于 Claude Code，将这些条目合并到项目的`.mcp.json`中。保留所有已有条目。必要时将可执行文件名替换为完整路径。在 Windows 上，JSON 路径中的反斜杠须转义为`\\`。

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

重启客户端并批准两个服务器条目。每个面向客户端的服务器通过 stdio 使用 MCP。每个 CLI 桥接到各自的应用窗口。对于其他 MCP 客户端，请使用它的 stdio 服务器配置格式，命令和参数数组相同；`.mcp.json`专属于 Claude Code。不要把这些端口注册为 Streamable HTTP 端点。

用客户端的工具列表确认两个连接。向 SolidCraft 请求`version {}`和`inspect_design {}`。向 CamCraft 请求`get_job {}`。在进行更改之前，确认回复描述的是目标窗口。客户端可能给工具名加上服务器名前缀。本指南中，**SolidCraft** 和 **CamCraft** 标识服务器；代码中的名称是每个服务器发布的工具，不含客户端特定的前缀。

没有`--connect`时，CamCraft 会创建单独的无头文档。其窗口不会显示这些编辑。其无头服务器记录模型链接，但不运行窗口的文件监视器。

## 示例：带一个通孔的板

使用空的示例文档，而不是现有任务。开始之前保存所有现有工作。告诉智能体：

> 使用 SolidCraft 制作一块以毫米为单位的板，40 乘 30 乘 10，在 X20 Y15 处有一个 6 mm 通孔。本地保存。导入 CamCraft，并在已定尺寸的坯料上准备一个钻孔工序。生成并校验，但不要后处理。更改机床或后处理前先询问。遇到每个错误或意外尺寸都停止。未经我明确许可，不要把截图或 CAD 数据发送给云提供商。

### 1. 在 SolidCraft 中制作并保存零件

检查 SolidCraft 的文档单位是毫米。用其`describe_command`工具配合`{"id":"solid.box"}`和`{"id":"solid.hole"}`检查已安装的命令契约。公开的[建模参考](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md)记录了这些命令形态。按顺序把每一行发送给 **SolidCraft**：

| 工具 | 参数 |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

盒体从其低角开始，而不是从其中心开始。没有`depth`的孔贯穿全部。检查是否为一个最终实体、包围范围从 [0,0,0] 到 [40,30,10]，以及孔是否贯穿顶面。保存前检查特征错误。保存`.sc`时保持原生模型缓存开启。不要把工具的成功消息当作形状的证明。

CamCraft 读取`.sc`和`.solidcraft`容器，但只读取其缓存的最终几何。它不重放 SolidCraft 的参数、草图或特征历史。当前读取器要求：

- 一个最终的 B-rep 实体，而不是多个实体、网格体或装配体实例；
- 设计根层级的实体，而不是组件中的实体。CamCraft 会拒绝链接设计的实体、放置的副本或移动过的组件，并指明其名称。它尚不应用组件的放置（#6707）。
- 文档单位为`mm`、`cm`、`m`、`in`或`ft`（模型在每种单位中都具有其真实尺寸）；
- 有效的缓存，其文档和有效载荷的 SHA-256 摘要相符；
- 受支持的容器/缓存布局和`SCBREP05`实体编码。

当前的缓存布局为`solidcraft-model-cache/8`和`solidcraft-model-cache/10`，生产者为`solidcraft-truck-adapter/4`。即使扩展名是`.sc`，较新的 SolidCraft 保存文件也可能不兼容。请阅读拒绝信息；不要绕过它，也不要重命名扩展名。

如果原生导入被拒绝，请使用 **SolidCraft** `export` 配合`{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`。然后在下面的 CamCraft 导入和链接中使用该 STEP 路径。当设计有其他实体时，只导出目标零件；用 SolidCraft 的`bodies`导出过滤器和实际的实体名称。STEP 是几何交接，不是参数化或跨应用的历史传递。带组件的设计（链接设计、放置的副本或移动过的组件）的 STEP 副本是装配体 STEP 文件。装配体移动、旋转或重复某个零件时，CamCraft 会拒绝它并指明其名称，因为它尚不应用装配体放置（#6707）。

### 2. 在 CamCraft 中导入并检查链接

将这些调用发送给 **CamCraft**。出现提示时，允许对该确切文件的读取：

| 工具 | 参数 |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

从文件导入已经链接了模型。在`get_job`中检查`models[].source`：它记录`path`和`sha256`。在窗口中确认尺寸和方向。模型已使用的名称会更新该模型，因此不要把`Plate`复用于无关的零件。

要显式链接已有模型，请用 **CamCraft** `set_model_link` 配合`{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`。这会记录当前文件摘要；它**不**导入文件。在设置链接之前，用`import_model`同步不同的几何。要停止监视，请用同一工具配合`{"model":"Plate","path":null}`。`set_model_link`在由`tools.rs::all()`汇集的注册表中。`LinkWatch`是内部窗口服务，不是要调用的 MCP 工具。

### 3. 在 CamCraft 中制作钻孔工序

此示例从已按板的外框定尺寸的坯料开始。它不对毛坯进行面铣，也不铣削其外侧。先检查并手动批准示例机床的选择。它是软件模板，不是对实际机床的确认定义。

| 工具 | 参数 |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

确认`DR-0600`是已安装目录中的 6 mm 钻头。在生成之前，检查其可达范围、刀柄、进给、主轴转速、孔坐标、深度、穿透、毛坯和工件坐标系。此处的工件坐标系是板的顶角。`detect_holes`填充已有的钻孔、镗孔或螺纹工序；其参数是工序`name`，而不是模型。检查它是否恰好找到目标孔。不要在孔列表为空或出乎意料时继续。

对于带凹槽的零件，**CamCraft** `detect_pockets`配合`{"model":"Plate"}`会列出识别出的凹槽和槽，而不创建工序。检查之后，用返回的特征`index`作为`create`、兼容的文档`tool`和工序`name`调用它。例如，`{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}`只有在添加该刀具并确认特征 0 之后才有效。带通孔的板不需要凹槽工序。识别使用几何，并不承诺每个 CAD 特征都对应一个 CAM 工序。

### 4. 在 CamCraft 中生成、校验并保存

| 工具 | 参数 |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

阅读每条生成说明和校验结果。`verify`报告`ok`、`held_by`、工序结果和程序级的`gate`。成功的 MCP 交换并不等于通过校验。遇到拒绝、过期路径、阻断警告或失败的关卡时停止。纠正原因后再次校验；不要为了通过而移除安全检查。出现提示时批准项目写入。将保存的`.cc`项目与 CAD 文件分开保存。

## 更改 CAD 文件而不悄悄更改程序

在 SolidCraft 中将有意的几何更改保存到同一个`.sc`路径。对于 STEP 后备方式，请再次将 STEP 导出到同一个已链接的 STEP 路径；仅保存`.sc`不会更改该 STEP 文件。

CamCraft 的项目在桌面窗口中打开时，`LinkWatch`约每秒检查一次已链接的文件。在大小或修改时间变化之后，它检查摘要。新的 SHA-256 会通过`UpdateModel`在同一模型名称下排队重新导入。受影响的工序变为 **Stale**；由该模型生成的毛坯也会更新。不会自动重新生成或后处理。缺失或不可读的源会保留旧模型并报告问题。继续之前，等待导入完成，并用`get_job`检查模型和工序状态。

孔编辑之后，重新检查特征选择并再次运行`detect_holes`。凹槽编辑之后，再次检查`detect_pockets`，并审阅其工序几何和深度。然后显式地再次生成并校验。无头 CamCraft 没有自动监视器：请自己用同一模型名称重复`import_model`。绝对路径可避免歧义；窗口中的相对链接相对于已保存项目的文件夹解析。

## 面选择跟随 SolidCraft 名称

SolidCraft 的`.sc`设计（模型缓存格式 10）把每个面的 SolidCraft 名称保存在模型的小平面旁。名称与小平面不相符的格式 10 文件，照常导入，并附一条提示。

重新导入模型时，工序的面选择或曲面片选择会按 SolidCraft 名称跟随其面。仅当名称不留疑问时，选择才会跟随：恰有一个同类型的新面具有相同的名称。跟随是更新的撤销步骤的一部分。

带有已跟随选择的工序会得到一条审阅行。该审阅行会拦住后处理，直到将该工序标记为已审阅。无法跟随的每个选择，都会在重新导入的消息中以及`import_model`结果的`picks`键中列出。请重新选择这些面。项目文件在可选键`source_faces`下保存模型的源面记录。

## 撤销、批准和隐私边界

- **两个撤销栈：** CamCraft 的`undo {}`只更改 CamCraft 的历史。SolidCraft 的`undo {}`只更改 SolidCraft 的历史。一次对话不是分布式事务。CamCraft 的 AI Chat **撤销旋转**（即撤销该对话轮次）不会撤销外部客户端对 SolidCraft 的更改。撤销之前检查两个应用；在智能体的调用之间，可能有人做过编辑。
- **文件是分开的：** 撤销导入不会撤销 SolidCraft 的保存。撤销之后，窗口监视器不会立即重新应用同一个文件摘要；另一次文件更改可以触发另一次导入。如果希望共享状态是恢复后的 CAD 几何，请显式保存。
- **手动确认：** 保持外部客户端的批准控件开启。对`post`、`load_machine`和`edit_machine`要求明确确认，并使确切参数可见。CamCraft 的实时窗口关卡绝不会自动批准这些调用。文件和限制的更改也可能弹出提示。当受关卡控制的调用针对实时窗口运行时，CamCraft 会在 CamCraft 窗口中打开`"Approve <tool>?"`对话框，并拒绝该调用，直到在该窗口中批准为止；批准之后，客户端必须用相同的参数再次发送同一调用（如果另有 CamCraft 对话框处于打开状态，请先将其关闭再重试）。无头服务器不提供此窗口批准界面；不要假定它提供。本演练没有`post`调用。在以后任何后处理之前，必须由人确认机床、数控系统、后处理器、装夹、刀具、偏置和输出路径。软件校验不能认证机床。
- **云隐私：** 本地 MCP 连接并不使外部智能体变成本地的。工具参数和回复可能把 CAD 参数、名称、尺寸、文件路径和截图发送给其模型提供商。使用云模型之前，须就这些数据取得明确许可。否则请使用真正本地/离线的智能体和模型。检查该客户端自己的网络、日志和保留设置。将 CAD 交接文件保存在本地磁盘；不要把其原始字节粘贴到对话中。
- **没有继承的隐私关卡：** CamCraft 应用内的`ai_offline_only`、选择/截图开关和提供商回复限制，并不控制外部客户端。不要假定它会剥离图像块，或执行所提议的每服务器云策略。除非获批准，请在外部客户端中禁用返回图像的工具。只读调用也要审阅：即使没有文件更改，读取设计也可能泄露它。

## 来源与延伸阅读

CamCraft 契约检查于`034e91b8b78fa64989d18e1d5d17344531c4762c`：

- [工具注册表和模式](../../crates/app/src/mcp/tools.rs)、其[模型链接工具](../../crates/app/src/mcp/model_link_tools.rs)以及[生成的工具参考](../agents/mcp-tools.md)。
- [CLI 桥接](../../crates/app/src/mcp/bridge.rs)、[启动选项](start-options.md)和[实时批准关卡](../../crates/app/src/mcp/live.rs)。
- [原生 SolidCraft 读取器](../../crates/kernel/src/solidcraft/mod.rs)、[缓存限制](../../crates/kernel/src/solidcraft/cache.rs)和[窗口链接监视器](../../crates/ui/src/model_link_watch.rs)。

SolidCraft 的公开 MCP 文档和建模参考链接在上文的`69ac4646de58dc64befd804157e95120a1622803`。请阅读它们以了解已安装版本的变化。这些是接口参考，而不是本演练已在两个应用上运行过的证据。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
