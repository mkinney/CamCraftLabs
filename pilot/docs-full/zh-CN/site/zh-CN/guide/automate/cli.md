+++
title = "命令行"
description = "无需窗口即可处理项目和脚本，或向正在运行的窗口发送 MCP 调用。"
weight = 1
aliases = ["guide/cli/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

`camcraft-cli` 通常以无界面方式运行：命令和后置处理检查关卡与窗口版相同，但没有用户界面。使用 `--ui` 时，它转而控制一个现有窗口。请按照[安装](@/guide/getting-started/install.md)中的说明构建它（调试版本为 `target/debug/camcraft-cli`；发布版本为 `target/release/camcraft-cli`）。下面的无界面输出示例是用本仓库的 0.18.0 版本在仓库根目录下运行得到的，输出在注明处有删减。日志行（时间戳）已缩短为仅保留消息内容。

<a id="open-a-file-in-the-window"></a>

## 在窗口中打开文件

使用桌面可执行文件 `camcraft-ui` 从命令行打开一个文件。这会启动一个新窗口；它与下文介绍的到现有窗口的 `--ui` 连接是两回事。

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

窗口接受 `.stl`、`.obj`、`.step`、`.stp`、原生 `.sc` 和 `.solidcraft` Solidcraft 设计文件，以及项目文件（`.cc`，或较旧的 `.camproj` 文件）。模型通过常规导入命令处理；项目通过常规打开命令处理。选项的值不会被当作文件路径。

如果给出多个文件、未知的扩展名或并非文件的路径，则会被拒绝，并在消息（`open refused: ...`）中指出其名称。窗口仍会启动，并打开一个空项目。这不会将文件转发给已在运行的窗口。在 macOS 上，将路径传给二进制文件是可行的；此启动参数方式不支持 `open -a` 文件事件。

`camcraft-ui --read-only job.cc` 以只读方式打开项目。它适用于随附示例、已发布的任务或共享文件夹中的参考副本。可以进行更改。Save 不会覆盖已打开的文件，而是打开 Save As。请选择其他路径写出自己的副本，然后继续编辑该副本。在 Save As 中选择已打开的文件会被拒绝。在保存到其他文件之前，标题栏显示 **(read-only)**。模型文件照常导入，因为导入会创建一个新项目。代理使用 MCP 工具 `open_project` 和 `read_only: true` 可获得相同的结果。

## 控制正在运行的窗口

请先启动 CamCraft。`--ui` 通道将相同的 [MCP 工具](@/guide/automate/mcp.md)发送到该窗口。每次调用都作用于该窗口自身的文档和撤销历史：更改会显示在窗口中，**Ctrl+Z** 可以撤销。它绝不会退回到另一个单独的无界面文档。

使用以下命令形式（并非实际捕获的输出）：

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` 根据发现文件列出进程 ID、版本和已打开项目的路径。崩溃的窗口可能会遗留过期文件。有多个窗口时，用 `--window` 加上进程 ID 或已打开项目的路径选择其中一个。`call` 接受一个 MCP 工具名称和一个可选的 JSON 对象，并打印该工具的应答。`mcp` 将智能体的 stdio MCP 会话桥接到该窗口；它不会启动另一个文档。`script` 和 `process` 不接受 `--ui`。

- 没有正在运行的窗口（或只有过期或未经证实的连接文件）：退出码 3，未执行任何操作。
- 有多个窗口但未指定选择，或参数无效：退出码 2。
- 工具调用被拒绝：退出码 1。
- 窗口正忙于另一条命令：退出码 4。该连接一次只为一个客户端服务。当某条活动命令（例如耗时较长的 `generate`）或某个打开的 `--ui mcp` 会话占用连接时，第二个 `call` 或 `mcp` 连接最多等待 5 秒进行握手，然后打印 `is busy with another call (nothing ran)` 以及该窗口的进程 ID 和项目（或 `an unsaved document`），并以退出码 4 退出。应等待活动调用完成后重试，而不要重启窗口或删除连接文件。
- 调用成功：退出码 0。

窗口发现功能使用当前用户的本地连接文件夹。不要共享其中的文件：它们包含连接令牌。`CAMCRAFT_UI_LINK_DIR` 可改用其他文件夹。以 `CAMCRAFT_UI_LINK=off` 启动的窗口没有连接。

## 帮助和版本

使用 `camcraft-cli help` 获取命令列表，或在某条命令后添加 `--help`，即可在不运行该命令的情况下查看其标志。`camcraft-cli --ui --help` 说明实时窗口通道。下面较早的无界面运行记录显示的是 0.18.0 的用法说明，并非当前完整的命令列表。

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## 生成项目并进行后处理

`process` 加载项目（`.cc`，或较旧的 `.camproj`），生成其刀具路径，执行与 Post 相同的检查，并在使用 `-o` 时写出 NC 程序。使用 `-o` 时，`--post-option <key=value>` 可覆盖后处理脚本的一个选项；如需设置更多选项，可重复使用该参数。

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

不带 `-o` 时，只进行生成和校验，不写出任何内容（此处退出码也是 0）。

用 `--cps` 选择后处理器：可以是内置名称（区分大小写，见下面错误信息中的列表），也可以是某个 `.cps` 文件的路径。

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## 导出仿真任务

仿真任务是对一次装夹进行仿真所需的内容：零件、毛坯、装夹装置、刀具以及每个工序规划好的刀具路径。它是一个 `camcraft.sim-bundle.v1` 目录。

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` 指定装夹的名称，当项目中有多个装夹时必须提供。目录必须是新建的或空的。刀具路径必须已经生成且为最新：`sim-job` 不会生成刀具路径。退出码：0 表示已写出，1 表示被拒绝，2 表示用法错误。

| 文件 | 内容 |
|---|---|
| `setup.json` | 清单文件、工件坐标系原点，以及长方体或圆柱体情况下的解析毛坯 |
| `tools.json` | 各工序的刀具：类型、切削部分、柄部和刀柄，以及钻头的顶角（夹角）（`tip_angle_deg`） |
| `part.stl` | 零件，按装夹中的摆放方位转向 |
| `stock.stl` | 毛坯（当它不是与坐标轴对齐的长方体或直立圆柱体时） |
| `workholding/NN.stl` | 该装夹的夹具和机床工作台 |
| `plan/NN.cl` | 每个工序的刀具中心刀具路径，按程序顺序排列 |

所有长度均为装夹坐标系中的毫米值，包括规划路径中的 Z 高度。程序坐标等于装夹坐标减去工件坐标系的原点。

当任务无法如实表述时，`sim-job` 不写出任何内容，并指明原因：刀具路径过期或缺失、没有毛坯或零件、之前的装夹留下的毛坯、除立铣刀、球头铣刀、圆鼻铣刀或尖头钻头以外的刀具（中心钻、平底钻头、丝锥和其他孔加工刀具会被拒绝）、车削、板材、线切割、倾斜或回转工序、经后处理输出的阵列，或经过旋转或翻转的工件坐标系。任务表述的是几何形状和刀具路径，并不能证明程序不会发生碰撞。

<a id="run-a-script"></a>

## 运行脚本

`script` 通过 `cam` 动词运行一个 JavaScript 任务（`.js` 或 `.camscript` 文件）（类型定义见 `assets/scripts/cam.d.ts`；可运行的样例是 `assets/scripts/example-batch.js`）。对模型数据的每一处更改都经由与窗口相同的可撤销命令。`cam.log` 写入日志，脚本最后一个动词的应答以 JSON 格式打印到 stdout。

导入模型和刀具库（`scratch/import.js`）：

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

（`cam.log` 将每个参数单独打印在一行。）`importTools` 接受模式 `"add"`、`"update"` 或 `"replace"`，可选的 `holders`，可选的 `format`（`"auto"`、`"camtools"`、`"pathpilot"` 或 `"hurco"`），以及可选的 `units`（`"mm"` 或 `"inch"`）。`exportTools` 同样接受可选的 `format` 和 `units`（或根据路径扩展名识别 PathPilot `.csv` 和 Hurco `.TCM`）。Hurco `.TCM` 导出会拒绝刀柄未声明量规长度的刀具（请将此类刀具导出为 `.camtools`）。替换刀具库之前，请阅读[刀具和刀具库](@/guide/set-up/tools.md)。该页面说明了支持的格式、刀号以及导入被拒绝的情形。如需保留当前刀具库，请在替换前导出一份副本。

生成项目并进行后处理（`scratch/job.js`）：

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

不带路径的 `cam.save()` 会覆盖保存到 `cam.load` 打开的文件。如果磁盘上的该文件在加载或上次保存之后发生了更改，它会拒绝保存，并指出该文件的名称。例如，另一个 CamCraft 窗口、一次 `git pull` 或使用共享文件夹的同事写入了该文件。请保存到其他路径，或用 `cam.save(null, { overwrite: true })` 替换该文件。

## 退出码

| 代码 | 含义 | 观察到的情况 |
|---|---|---|
| 0 | 通过：运行已完成，且对于 `process`，校验通过 | 上述所有运行 |
| 1 | 被拒绝或失败：后处理被拒绝、文件缺失、后处理器名称未知、脚本错误 | 见下文 |
| 2 | 用法错误：未给出命令或命令未知、缺少参数、脚本文件无法读取，或在有多个窗口时使用 `--ui` 而未带 `--window` | 见下文 |
| 3 | 仅限 `--ui`：没有正在运行的窗口应答（或连接文件已过期或未经证实）；未执行任何操作 | 实时窗口通道 |
| 4 | 仅限 `--ui`：窗口正忙于另一个调用；未执行任何操作 | 实时窗口通道 |

拒绝信息打印到 stderr，被拒绝的后处理不写出任何文件。当程序检查关卡或某条警告拒绝后处理时，stdout 还会得到一行 JSON：`reason`（即 stderr 上的文本）和 `findings`。每条检查发现都有 `op`、`move`、`kind`、`message` 和 `blocks_post`，与 `verify` 工具给出的一致；关卡问题还带有 `gate_kind`。对于来自后置处理脚本的文本，`kind` 为 `null`。只带文本的拒绝（例如下面列出的那些）不打印 JSON。

使用 `-o` 时，`process` 的 JSON 应答带有 `post_findings`：即已写出的后处理结果的警告，这些警告不阻止任何操作。在任务脚本中，`cam.post` 以 `findings` 返回这些警告，被拒绝的 `cam.post` 的错误同样带有 `findings`。

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

上面 `script` 参数那一行显示的是当前文本。

在 shell 脚本中，应检查退出码，而不是文本：`camcraft-cli process job.cc -o out.nc || exit 1`。

## 安装智能体技能

`camcraft-cli --skill <folder|claude|copilot> install` 写出一个讲解此命令行的 AI 智能体技能：各通道、退出码、示例和完整的帮助文本。`folder` 将 `SKILL.md` 写入 `--dir` 指定的文件夹；`claude` 在当前文件夹中写出 `.claude/skills/camcraft-cli/SKILL.md`，带 `--user` 时则写入主目录；`copilot` 写出一个 `.github/instructions/camcraft-cli.instructions.md` 文件。`--force` 会替换已经存在的技能文件。

如果指定的文件夹本身或其下任意位置存在符号链接（包括悬空链接和 Windows 目录联接），安装会拒绝执行，即使带 `--force` 也是如此。诊断信息会给出该链接的路径。允许指定文件夹的上层存在符号链接，例如 macOS 上的 `/tmp`。`--force` 仍然会替换普通文件。

## 用 camcraft-sim 检查后处理生成的程序

`camcraft-sim` 是一个独立程序。`camcraft-sim check` 读回后处理生成的 G 代码文件，并依据毛坯、刀具、机床文件和夹具对其进行判定，无需窗口。当每项检查都已执行并通过时，退出码为 0（这需要 `--start`）；输入错误时为 1；某项检查不通过时为 2（每条检查结果都指明其 NC 行）；某项检查未作判定时为 3。

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` 和每个 `--fixture` 接受一个以 mm 为单位的长方体 `x0,y0,z0,x1,y1,z1`，位于程序第一个工件坐标系中。`--tools` 将每个刀号对应到其直径（单位 mm），并可附加以下词：`ball`、`probe`、`flute=<length>`、`shank=<diameter>x<length>` 和 `holder=<diameter>x<length>`，例如 `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`。对于主轴停转时（从开始起没有 `M3` 或 `M4`，或遇到 `M5` 或换刀之后）切削毛坯的每个进给、圆弧或循环运动，主轴检查都判为不通过；使用 `--dialect haas` 时，转速大于零的 `G84` 攻丝循环会自行启动主轴，因此其运动期间主轴在旋转，循环结束后主轴再次停转（不带 `S` 指令字或带 `S0` 的 `G84`，以及 `G74`，仍计为主轴停转时的切削）；`probe` 表示接触式探头，它不切除毛坯，该刀具免于此项检查。如果主轴停转时的某个运动在距材料约两个毛坯单元以内运行，但没有产生毛坯网格能够显示的切削，则该运动会被列为未判定。`--wcs G54=x,y,z` 给出某个工件坐标系的机床位置，G54 到 G59 的每个偏置各给一个。如果某项检查需要某个偏置的机床位置，而没有任何 `--wcs` 给出该位置，则该检查会被列为未判定。该位置是主轴端位于该偏置零点时所在的位置：检查会加上每把刀具的完整长度（刃长、柄部和刀柄）。没有 `flute=` 或没有 `holder=` 的刀具在机床模型上会被列为未判定；如果其刀尖未越过 Z 轴上行程终点，则在 Z 轴行程终点检查上也会被列为未判定。在没有 URDF 模型的机床文件上，每个由 G28、G30 或 G53 指定 Z 的程序行都会被列为未判定：该文件未给出 Z 轴滑板的行程终点。`--cell <mm>` 设置毛坯网格的单元；不带它时，单元由最小的刀具确定。`--passive-m 10,11`（或 `M10,M11`）指定不移动任何轴的机床 M 代码，例如用于夹紧装置或防护门的代码：每个此类代码都会保留，且不引起任何运动。读取器已经识别的代码（M0 到 M9、M30、M88、M89）以及 M98 或 M99 会被拒绝。

**直线下刀。**`entry` 检查读取每一个竖直向下切入毛坯的进给。当刀具中心处没有切削刃，或孔深超过刃长时，检查判为不通过，并指出 NC 行号。请在 `--tools` 中用 `center-cut` 或 `no-center-cut` 以及 `flute=` 声明刀具信息，例如 `T1=10:flute=20:no-center-cut`；`ball` 刀具无需任何附加词。未声明这些信息的刀具所做的下刀会被列为未判定。在薄底面、边缘或侧壁处的下刀，如果毛坯网格无法将其与空切区分开，而该刀具又无法完成该下刀，同样列为未判定；较小的 `--cell` 读得更精细。在分度 A 轴位置的下刀，或在此类位置切削之后的下刀，也不作判定。

非竖直向下的下行进给只在一种情况下会被读取：它与水平面的夹角大于 30 度，并且其刀具声明了 `no-center-cut` 或两个词都未声明。对这样的刀具而言，它不是斜坡进刀，也不是直线下刀。当它切入材料，或与材料过近以致毛坯网格无法分辨时，会按 NC 行号列为未判定。几度的斜坡以及 G2 或 G3 螺旋线不会被读取，检查的 PASS 行会说明这一点。

检查必须知道沿 Z 进给的起始位置：X、Y 和 Z。在不带 `--start` 时的第一个运动之前，以及在没有 `--wcs` 的工件坐标系中执行 G28、G30 或 G53 运动之后，三者均为未知。某个轴在 G90 下由指定它的 G0 或 G1 程序行给出后即重新变为已知，三个轴都已知时位置才算已知。在此之前沿 Z 的进给会按 NC 行号列为未判定；请给出 `--wcs` 和 `--start`，或在下刀之前用快速移动指定 X、Y 和 Z。直接向材料中进给的接触式探头（`probe`）同样列为未判定，且无需 `center-cut` 或 `flute=` 词。

### 对照仿真任务进行检查

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

使用 `--job` 时，毛坯、刀具、夹具和工件坐标系均来自某一个装夹的仿真任务，因此 `--stock`、`--tools` 和 `--fixture` 会被拒绝。`--job` 也可直接接受 `.cc` 或 `.camproj` 项目本身，当项目有多个装夹时需配合 `--setup`：与 `camcraft-sim` 位于同一文件夹中的 `camcraft-cli` 将任务写入一个临时文件夹，该文件夹随后会被删除。

如果程序使用了与任务不同的工件坐标系，或使用了 `G10`、`G52` 或 `G92`，检查会拒绝该程序。对任务未精确声明的内容，检查不作判定，并会说明：以网格给出的毛坯、没有完整刀柄的刀具，以及没有夹具或夹具清单不完整的任务（没有夹具模型的机床工作台就属于这样的清单）。网格未闭合的夹具按其包围盒判定。

钻头按带钻尖圆锥的形状进行切削，并经过其固定循环中的每一次啄钻。竖直向上的快速移动按带该圆锥的钻头读取，因此从孔中退出判为无干涉。其他所有快速移动都按钻头的全直径一直读到刀尖，因此可能报告钻尖实际上碰不到的材料，例如快速移回已钻好的孔内。停转的主轴仅接触已钻好的孔时不作判定。在 `tools.json` 中未声明类型的刀具按立铣刀、球头铣刀或圆鼻铣刀判定，并有备注指出该刀具。

`entry` 检查也对任务运行。任务中的钻头在其中心处可以切削。任务对其他类型的刀具不声明这一点，因此其向材料中的直线下刀会被列为未判定。

检查通过**并不**表示程序与任务中规划的刀具路径一致，也不表示程序不会伤及零件：这两项都没有进行比较。

原先对 CLFile 进行的无界面毛坯仿真现在是 `camcraft-sim cl`。`camcraft-sim cl --help` 和 `camcraft-sim check --help` 分别打印两者的选项。

**方言。**`--dialect` 取 `rs274`、`linuxcnc`、`fanuc`、`haas`、`tormach`、`grblhal`、`tinyg` 或 `carvera` 之一，或者由 `--post` 从后处理器中获取。新增了以下读取规则：

- 在 FANUC 方言（单位为其循环 P 字的毫秒单位）、Tormach 方言和 LinuxCNC 方言（单位为秒）中，`G84` 上的 `P` 表示丝锥攻出的螺纹孔孔底的暂停。该暂停值在一系列孔中保持模态有效，与其他循环的暂停相同，丝锥攻丝移动本身不变。其他所有方言仍会拒绝 `G84` 上的 `P`，并指明所在行。`linuxcnc` 这个名称以前对应普通的 `rs274` 读取器。因此，LinuxCNC 方言能读取 `linuxcnc.cps` 写出的丝锥攻丝循环，Tormach 方言能读回 `tormach.cps` 的丝锥攻丝输出。
- LinuxCNC、Tormach 和 FANUC 方言读取 `G97`，其中 `S` 仍以 rpm 为单位；其他方言会拒绝它，并在消息中指出其名称。RS-274/NGC、LinuxCNC、Tormach、grblHAL、TinyG 和 Carvera 方言读取 `G92.1`，FANUC 和 Haas 方言则拒绝它。读取器会对照其他 0 组指令字检查 `G92.1`，并检查含两个主轴模式指令字的程序段。`G96`、`G92`、`G92.2` 和 `G92.3` 会被拒绝，并在消息中指出其名称。在 Carvera 上，复位程序段中的坐标轴指令字不会引起任何移动，带显式运动代码的复位程序段会被拒绝。因此，LinuxCNC 后处理器写出的程序头可以完整读回。

**分度 A 轴。**`--indexed-a +X`（反向时用 `-X`）声明机床具有一个绕 X 的 A 轴，该轴贯穿工件坐标系的 Y0 Z0，与 CamCraft 的第 4 轴工序相同。程序段中单独出现的 A 字（G0、G1 或无运动代码）使零件转动，不移动任何刀具点；G91 下则在当前分度值上累加。新的分度开始一个新的区段。`--stock` 给出 A0 时的毛坯。在非 0 的 A 分度下进行的切削移动，在零件坐标系中按毛坯和刀柄规则判定（检查结果中会写明，例如 "part frame, A90"（零件坐标系）），并按其程序指令字判定 X、Y 和 Z 行程。这些移动不对夹具和机床模型进行判定；如果某个分度区段的工件坐标系在 Y 或 Z 上与毛坯的不同，毛坯检查会将该区段列为未判定。以下情况会被拒绝并指明所在行：程序段中 A 字与 X、Y 或 Z、圆弧指令字、刀具更换指令、平面指令字、单位指令字或刀具半径补偿指令字同时出现；在非 0 分度下出现圆弧或固定循环；出现任何 B 或 C 字。

**URDF 机床模型。**`--machine <file.mch>` 读取机床文件。当该文件声明了 `kinematics.default.urdf` 时，机床模型由 URDF 文件构建；URDF 文件从 `.mch` 文件所在的文件夹读取，其网格从 URDF 文件所在的文件夹读取。加载器接受长方体、圆柱体、球体以及 STL 或 OBJ 网格连杆（link），将米换算为 mm、弧度换算为度，并按轴字母设定模型姿态。URDF 文件或网格缺失、无法读取或无效时，会拒绝执行，退出码为 1，绝不会退回使用自动生成的模型；不含 `urdf` 的 `.mch` 文件仍使用自动生成的模型。机床部件碰撞检查基于 URDF 实体进行，将每个移动作为扫掠来判定，检查结果会指出第一个接触点。机床文件中的 `travel` 仍是程序限制。超过 URDF 关节（joint）限位的移动会按机械限位判为失败并指明所在行，数值不会被钳制到限位内。与机床文件不一致的 URDF 限位会给出一条提示。

## 智能体服务器

`camcraft-cli mcp` 在 stdio 上为 AI 智能体启动一个 Model Context Protocol 服务器；`--connect <host:port>` 则桥接到以 `--mcp-port` 启动的运行中窗口。上面的示例未涵盖它。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
