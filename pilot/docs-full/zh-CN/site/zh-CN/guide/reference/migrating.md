+++
title = "从其他 CAM 系统迁移"
description = "可以从当前的 CAM 系统带入 CamCraft 哪些内容、如何带入，以及哪些需要重做。"
weight = 5
aliases = ["guide/migrating/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

CamCraft 读取自有格式和中性格式。它不读取任何其他 CAM 系统的刀具库文件、项目文件或后处理器，本页的任何步骤也不要求它读取。零件和刀具清单以通用格式带过来，其余内容则重新创建。本页将逐步说明这一过程，先从刀具开始。

## 升级到 0.26.0

CamCraft 0.26.0 以项目格式 **78** 保存。它可以打开受支持的旧项目，并在加载时进行转换。较旧的版本（包括 0.25.0）会拒绝打开由 0.26.0 保存的项目。如果其他人仍需使用旧版本，请保留一份旧副本。此次格式变更包括去毛刺（Deburr）弦宽的含义、装夹的创建顺序以及存储的刀具预留。

对旧项目进行后处理之前，请重新生成每个**切断**工序。切缝现在完全位于切断平面的棒料一侧；先前缓存的刀具路径必须重新生成后才能进行后处理。

之后的版本又更改过项目格式。发行说明列出了每一次更改；旧版 CamCraft 会拒绝打开较新的项目。

对于未指定长度单位的 **STEP** 文件，桌面应用会询问模型是按**毫米**还是**英寸**绘制的。请选择原本使用的单位；选择 Cancel 则不导入任何内容。CamCraft 不再默认单位为毫米。MCP 和脚本导入必须指定 `units`（`"mm"` 或 `"in"`）。现有的单位规则以及刀柄和夹具的限制，请参阅[单位与坐标](@/guide/reference/units-and-coordinates.md#imported-models)。

## 工具

步骤如下：以中性格式从当前的 CAM 系统导出刀具清单（多数系统都能写出 CSV 或电子表格格式的刀具清单），将其各列对应到 CamCraft 的刀具字段，写出一个 CamCraft 刀具库文件，然后导入该文件。

Tormach PathPilot 刀具表（`.csv`）或 Hurco WinMax 刀具表（`.TCM`）不需要这样的文件：CamCraft 可直接导入。请参阅[机床刀具表](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax)。

### 刀具库文件

刀具库是采用 CamCraft 自有 `camcraft-tools` 格式（版本 1）的 JSON 文件。应用建议使用 `.camtools` 扩展名；使用 `.json` 文件名也可以。其内容如下：

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` 必须与所示完全一致。对于这种简单形式，`version` 为 1；CamCraft 可读取版本 1 至 11（刀具如果指定了 `max_chip_load`，文件版本即为 11）。`units` 为可选项，如果填写，则必须是 `"mm"`：无论应用以何种单位显示，文件中的所有长度均以毫米为单位。英制刀具表须先换算，再写入文件。
- 每把刀具都需要一个非空且唯一的 `name`。名称重复、缺少定义，或定义未通过 CamCraft 的合理性检查，都会导致整个文件被拒绝，提示信息会指出出问题的名称；不会只导入一部分。
- 不带外层结构、仅由 `{name, definition}` 对象组成的列表也可接受。

刀具的 `definition` 包含以下字段。除标明为可选的字段外，所有字段都必须填写；对于不适用于该刀具类型的字段，填 `0`：

| 字段 | 含义 |
|---|---|
| `kind` | `end_mill`、`ball_nose`、`bull_nose`、`drill`、`tap`、`bore`，车削类型 `turning`、`groove`、`thread` 和 `form`，以及其他类型；对于此处未列出的类型，请从该类型刀具的导出文件中复制相应的词（见下文）。 |
| `diameter` | 切削直径，mm。必须大于 0，且不超过 500。 |
| `corner_r` | 圆角半径，mm。平底立铣刀填 `0`；不超过直径的一半。 |
| `tip_angle` | 刀尖夹角（顶角），单位为度，供钻头使用（例如 `118`）。可选，默认值为 `0`。 |
| `pitch` | 螺纹螺距，单位为 mm/转，供丝锥使用。可选，默认值为 `0`。 |
| `flute_len` | 切削刃的刃长，mm。 |
| `shank_d`, `shank_len` | 柄部直径和长度，mm。 |
| `holder_d`, `holder_len` | 刀柄圆柱的直径和长度，mm：即碰撞检查所使用的简化刀柄实体。 |
| `material_group` | 文本标签，标明建议的切削参数所适用的材料。 |
| `rpm`, `feed` | 建议的主轴转速（rpm）和进给（mm/min）。 |

可选字段包括 `flutes`（切削刃数量，每齿进给建议值会读取它）和 `number`（数控系统刀号；如果不填，后处理时以刀具在列表中的位置作为刀号）。

要查看所需类型的全部字段，最快的方法是在应用中添加一把该类型的刀具，在 **刀具库** 页面上运行 **Export library...**，然后打开导出的文件；导出结果是经过排版的 JSON，可以阅读和手动编辑。

### 完整示例：从 CSV 到 `camcraft-tools`

假设导出的刀具清单如下（长度单位为 mm；列名以所用系统写出的为准，只需对应一次）：

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

对应的 CamCraft 文件包含同样的三把刀具：

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

请注意转换过程中必须做出的决定。`stick_out` 列变成了 `shank_len`；CSV 中没有刀柄尺寸，因此脚本填入了一个默认的刀柄圆柱（此处为 40 mm × 50 mm），之后需用实际的刀柄替换；`tip_angle` 是钻头的顶角，CSV 中没有这项数据，因此脚本指定为 118 度。请对照刀具表逐一核对这些内容。

用一个简短的脚本即可完成转换。以下是 Python 3 脚本，无需额外的软件包：

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

按 `python convert.py tools.csv shop.camtools` 运行。如果刀具表使用英寸，请在脚本中将长度乘以 25.4，进给（英寸/分钟）也乘以 25.4。导入脚本的输出以进行检查：对于无法识别的文件，CamCraft 会拒绝导入，并指出出错的刀具和字段。

### 导入刀具库

在 **刀具库** 页面上选择 **Import library...** 并选取文件。按钮旁的模式选项决定如何处理文档中已有的名称：

- **Add (rename duplicates)**：从不覆盖。与已有刀具完全相同的刀具会被跳过；名称相同但内容不同的刀具会以新名称导入，例如 `Name (2)`。
- **更新同名项**：同名刀具原位采用文件中的定义，并保留其刀号，因此使用该刀具的工序保持关联，并显示为过时，直到重新生成为止。文档中没有的名称会被添加。
- **替换库**：以文件内容作为文档的全部刀具。文件中没有的刀具会被删除；如果某个工序正在使用其中一把刀具，则整个导入被拒绝，不做任何更改。

导入完成后会报告执行结果（添加、重命名、跳过、更新的数量，替换模式下还有删除的数量），每次导入算作一个撤销步骤。脚本中可通过 `cam.importTools(path, "add" | "update" | "replace")` 执行同样的导入，`cam.exportTools(path)` 则将文档中的刀具写回为刀具库文件，也可用作方便的备份。使用 `camcraft-cli script` 运行脚本；可用的命令动词列在 `assets/scripts/cam.d.ts` 中。

### 刀柄

刀具最初使用由 `holder_d` 和 `holder_len` 定义的简单刀柄圆柱。刀具还可以带有绘制的刀柄轮廓或放置的刀柄模型，在刀具编辑器的实体栏（**Import body...**）中设置。刀具库文件在 `body` 键下保存这类实体，默认会一并导入（在 `cam.importTools` 中 `holders` 为 true）；传入 `false` 则不导入这些实体，此时摘要会统计未导入的刀柄数量。从供应商 STEP 文件导入的刀柄模型，须接受[供应商夹具指南](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md)中所述的相同单位和放置位置检查。

### 切削前先检查

导入后，对照刀具表抽查几把刀具：直径、刃长、伸出长度和刀号。刀号最为重要。没有 `number` 的刀具在后处理时以其在列表中的位置作为刀号；如果程序中有两把刀具会输出相同的刀号，CamCraft 会拒绝对该程序进行后处理。

## 模型

使用 **文件 > 模型** 导入零件。首选格式为 STEP；也接受 STL 和 OBJ 网格。模型以毫米为单位存储。声明单位为英寸的 STEP 文件按英寸读取、以毫米显示，因此请对照工程图核对一个已知尺寸：如果相差 25.4 倍，请先修正文件再继续。

STEP 模型会被转换为三角形网格。该网格的上限为 STEP 面片预算，默认为 30 百万个三角形。超出预算的模型会经缩减后导入，CamCraft 会说明其曲面的逼近精度：针对该模型的检查会更严格；如果模型过于粗糙而无法检查，其工序会在后处理时被拒绝。要解决此问题，请用更大的预算重新导入：在导入前于模型页面上设置 **STEP facet budget (next import)**，或从脚本传入该值，即 `cam.import(path, name, facetBudget)`。两种方式都接受 1 000 到 60 000 000 之间的值。

## 机床与后处理器

在 **设置** 中选择与实际机床最接近的内置机床和后处理器；请参阅[装夹](@/guide/set-up/setups.md)和[后处理](@/guide/check-and-post/posting.md)。CamCraft 随附用于通用铣床、一台车床和一台车铣复合机床（带动力刀具的车床）以及若干 Tormach 和其他机床的机床文件（`.mch`），还附带用于 Fanuc、Haas、Siemens 840D、Heidenhain、Mazak、Tormach PathPilot、Makera Carvera 和 Fanuc Lathe 的后处理器（`.cps` 脚本）。对于没有机床文件的机床，贡献者指南[机床接入](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md)说明了机床文件记录哪些内容以及这些数据的来源。

当前系统的后处理器无法沿用，其输出也不应照搬。请根据机床自身的手册在 `.mch` 文件中重新建立机床，并使用或编写 CamCraft 后处理器。不会从其他系统的机床文件或后处理器文件中导入任何内容。

CamCraft 为某台机床后处理生成的第一个程序，要像任何新后处理器一样进行验证：阅读 G 代码，在主轴停转并抬高 Z 轴的状态下空运行，并在实际切削任何材料之前以单段方式运行。通过 CamCraft 的检查并不证明机床是安全的。

## 概念

当前系统对这些概念有自己的叫法；CamCraft 中的叫法如下：

| 概念 | 在 CamCraft 中 |
|---|---|
| 零件的一种装夹方式和摆放方向 | **装夹**，如有需要，可有自己的机床和后处理器 |
| 工件坐标系 | 装夹的**零点偏移**，通过 **设置 > 原点** 设置 |
| 原材料 | **毛坯**，可沿用之前装夹的结果 |
| 一个切削步骤 | 一**个工序**，位于装夹的列表中 |
| 一把切削刀具 | 刀具库中的一**把刀具**，带有数控系统刀号 |
| NC 文件生成器 | **后处理器**（`.cps`），结合机床的 `.mch` 数据运行 |

如果 CamCraft 无法依据已知的模型、毛坯、夹具和机床数据证明程序是安全的，就会拒绝进行后处理。这可能比惯常的做法更严格；请参阅[CamCraft 拒绝执行的情形](@/guide/reference/refusals.md)。

## 无法迁移的内容

现有的刀具路径和 NC 程序不会导入。工序在 CamCraft 中根据零件重新生成，程序也要重新进行后处理。进给、转速和每一项工序参数都要重新输入；操作时请把原来的工艺卡放在屏幕旁边。机床和后处理器按上文所述重新建立。

## 首个加工任务检查清单

1. 安装并检查应用程序（[安装](@/guide/getting-started/install.md)、[首次运行](@/guide/getting-started/first-run.md)）。
2. 导入刀具清单，并与刀具表进行核对。
3. 导入零件并检查一个尺寸，包括其单位。
4. 设置机床、后处理器、毛坯和工件坐标系（[装夹设置](@/guide/set-up/setups.md)）。
5. 添加工序并生成；阅读诊断信息。
6. 进行后处理（[后处理](@/guide/check-and-post/posting.md)）。拒绝是一种结果，而不是故障：请阅读拒绝内容（[拒绝说明](@/guide/reference/refusals.md)）。
7. 阅读 G 代码。在主轴停转、Z 轴抬高的状态下空运行，然后在数控系统上单段运行，之后再切削材料。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
