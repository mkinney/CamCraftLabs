+++
title = "在 CamCraft 中使用 AI"
description = "设置 AI 助手或外部 MCP 智能体、创建 CAM 任务、撤销编辑并确认后处理。"
weight = 3
aliases = ["guide/ai/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

使用 **AI 助手** 可在应用内调用模型，也可将外部 MCP 智能体连接到已打开的窗口。两种方式都使用文档命令和安全检查。AI 的回答只是一项建议。接受程序之前，请检查它的工具卡片、几何图形和刀具路径。

## 设置应用内面板

请使用原生桌面应用。打开 **视图 > 面板 > AI 助手**。选择 **Provider**，从 **Choose model** 中选取模型，或在 **模型** 中输入模型名称，然后在 **Prompt** 中输入内容。选择 **发送** 开始一个回合。**取消** 会停止后续工作；之后请检查已完成的工具卡片。

### 云服务商

API 密钥是一项机密信息，CamCraft 凭它使用您的服务商账户。请像密码一样保密。不要将它写入聊天提示词或项目文件。使用云服务可能产生费用，该费用与聊天订阅分开计算。

选择一个云端 **Provider**，然后选择 **Set API key...**。将密钥粘贴到密码字段中，选择 **Save key**（或选择 **Cancel key entry** 关闭而不保存）。CamCraft 将密钥存储在操作系统钥匙串中。保存、取消或更换服务商后，该字段会清空。CamCraft 从不显示已存储的密钥。如需更换密钥，请再次使用 **Set API key...**。

选择服务商时会显示状态。**Ready (key from keychain)** 或 **Ready (key from environment; overrides the keychain)** 表示 CamCraft 找到了密钥。这并不能证明密钥有效或账户有可用额度。**No key - Set API key...** 表示必须添加密钥。在 CamCraft 找到密钥之前，**Test** 保持禁用。选择 **Test**，向所选模型发送一个小请求以检查访问是否正常。CamCraft 会删除 **模型** 文本前后的空格。**模型** 留空时使用服务商的默认模型，并将其 ID 显示为字段提示。结果中会写明所测试的模型。如果在测试后编辑 **模型**，状态会显示 `Model changed. Click Test to test this model.`（模型已更改。单击 Test 测试此模型。）。打开面板中的 **API key help**，可找到服务商的密钥、计费和消费限额链接。测试失败时会显示原因（例如密钥被拒绝、模型未知、计费问题、速率限制或网络问题）、模型和主机、建议尝试的操作，以及服务商返回的错误文本。密钥从不显示。应用日志会记录相同的文本，因此可将其添加到错误报告中。服务商可能对此请求收费。进行云端测试之前，请在 **Settings > AI** 中取消勾选 **仅离线**。**移除** 仅删除钥匙串条目。它不会在服务商处吊销密钥，也不会删除环境变量。

#### 获取 Anthropic 密钥

1. 登录 [Anthropic 控制台](https://platform.claude.com/settings/keys)，然后打开 **Settings > API keys**。
2. 选择 **Create key**。为密钥命名，例如 **CamCraft on my Mac**。这样以后可以只吊销这一个密钥。如果控制台询问 **Where does your code run?**，请选择 **Somewhere else - Use an API key**。其他选项不会提供密钥。
3. 立即复制密钥。它以 `sk-ant-` 开头，控制台只显示一次。
4. 将它粘贴到 CamCraft 的 **Set API key...** 中并保存。
5. 请对密钥保密。如需吊销，请在同一 API 密钥页面上将其删除。
6. 使用前请检查[计费](https://platform.claude.com/settings/billing)和[消费限额](https://platform.claude.com/settings/spend-limits)。云端请求会消耗额度。

请参见 Anthropic 的 [API 密钥说明](https://platform.claude.com/docs/en/get-api-key)。

#### 获取 OpenAI 密钥

1. 登录 [OpenAI API 密钥页面](https://platform.openai.com/api-keys)。
2. 创建一个私密密钥。为它命名，例如 **CamCraft on my Mac**。
3. 立即复制。页面显示该私密密钥时，请将其保存下来。
4. 将它粘贴到 CamCraft 的 **Set API key...** 中并保存。
5. 请对密钥保密。如需吊销，请在同一 API 密钥页面上将其删除。
6. 使用前请检查 [API 计费](https://platform.openai.com/settings/organization/billing/overview)和[限额](https://platform.openai.com/settings/organization/limits)。ChatGPT 订阅不提供 API 额度。

#### 获取 Gemini 密钥

Gemini 应用订阅不包含 API 密钥。请使用您的 Google 账户在 Google AI Studio 中创建密钥。

1. 登录 [Google AI Studio](https://aistudio.google.com/api-keys)。
2. 为您的 Google Cloud 项目创建 API 密钥。给它起一个能识别本台计算机的名称。
3. 复制密钥并妥善保密。
4. 将它粘贴到 CamCraft 的 **Set API key...** 中并保存。
5. 如需吊销密钥，请在同一 API 密钥页面上将其删除。
6. 阅读 [Gemini API 计费说明](https://ai.google.dev/gemini-api/docs/billing)。使用前请检查项目的计费和配额。

#### 环境变量密钥与模型选择

| 服务商选项 | 凭据 | 默认模型 | 设置 |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | 选择此预设可使用默认模型，也可在 **模型** 中选取或输入其他 Claude 模型 ID。 |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | 使用 Responses API。仅支持 Chat Completions 的模型无法使用。 |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | 选择此预设可使用默认模型，也可选取或输入其他 Google Gemini 模型 ID。 |

要使用云服务商，请在 **Settings > AI** 中取消勾选 **仅离线**。发送一个只读请求：“Read the current job and tell me which setup is active. Change nothing.”（读取当前任务，告诉我哪个装夹处于活动状态。不要做任何更改。）检查返回的装夹是否与 Browser 一致。

应用先读取非空的环境变量，然后读取操作系统钥匙串。环境变量中的密钥会覆盖已存储的密钥，包括您为替换而保存的密钥。要使用已存储的密钥，请从应用的启动环境中删除该变量。更改应用的启动环境后，请重新启动应用。从 Dock 启动的应用通常不会接收 shell 中的变量。

钥匙串服务为 **camcraft-ai**。账户为 **anthropic**、**openai** 和 **gemini**。原生存储使用 macOS Keychain、Windows Credential Manager，或 Linux 上的 freedesktop Secret Service。钥匙串访问失败时，CamCraft 会在报告中写明该故障的名称。密钥不会存储在 CAM 项目或偏好设置文件中。

#### 操作系统钥匙串权限提示

存储密钥后首次 **发送** 时，macOS 可能会提示 CamCraft 想要使用存储在 **camcraft-ai** 中的机密信息。系统可能要求输入 **login** 钥匙串密码。它通常就是您的 Mac 登录密码。请在 macOS 的提示框中输入，切勿在 CamCraft 的密钥字段中输入。选择 **Always Allow** 可允许以后的读取。**Allow** 只允许读取一次，因此下次 **发送** 时 macOS 可能会再次询问。就绪状态检查或 **Test** 也可能引发此提示。

CamCraft 未进行代码签名。更新后，由于应用程序发生了变化，macOS 可能会再次询问。这属于预期现象。

Windows 将密钥存储在 **Credential Manager** 中。Windows 可能要求授予权限或进行账户身份验证，也可能不提示而直接允许访问。Linux 使用 **Secret Service**，例如桌面密钥环。桌面环境可能要求您解锁密钥环或批准访问。如果没有可用的 Secret Service，CamCraft 会报告存储不可用。

### Ollama 与仅离线模式

从[下载页面](https://ollama.com/download)安装 Ollama，然后启动它。按照[快速入门](https://docs.ollama.com/quickstart)安装模型。例如，在 Terminal 中运行 `ollama pull ornith-1.5:35b`。请选择您的计算机内存能够容纳的模型。

Ollama 运行在 http://localhost:11434 上。面板使用其位于 http://localhost:11434/v1 的 OpenAI 兼容端点。CamCraft 不会启动 Ollama。请先启动 Ollama 应用或运行 `ollama serve`。如果菜单栏中有 Ollama 应用，说明服务器已在运行。如果该应用未运行，请用 `ollama serve` 启动服务器。用 `curl http://localhost:11434/api/version` 或 `ollama list` 进行检查。在 Linux 上，`systemctl status ollama` 用于检查已安装的服务。发送提示词之前，状态信息会指明服务器不可用或模型未安装。服务器不可用时，CamCraft 每 5 秒重新检查一次。**Test** 会先显示 **Testing...**，然后显示通过或失败的结果。如果服务器不可用，请启动 Ollama。如果缺少 **模型** 中指定的模型，请安装名称完全一致的模型，然后再次选择 **Test**。

1. 选择 **Offline local (Ollama)**（或 **Local Prompt-JSON**，或 **Local Q&A (Read-Only)**）。
2. 将 **模型** 留空（`Automatic: installed tool-capable model`），或从 **Choose model** 中挑选一个已安装的模型，或在 **模型** 中输入其准确名称。选择 **Get Ollama models** 可浏览 Ollama 模型库，打开 **Ollama setup** 可获取下载和安装链接。
3. 在 **Settings > AI** 中勾选 **仅离线**。AI Chat 中有指向该选项的链接。
4. 发送上文中的只读请求。

当本地预设中的 **模型** 为空时，**发送** 会调用 `GET /api/tags`，并按服务器返回的顺序用 `POST /api/show` 逐一检查已安装的模型。CamCraft 选择第一个支持工具的已安装模型，同时保留所选预设的确认模式。在 **模型** 中明确填写的名称会保持原样，绝不会被自动替换。如果某个模型的能力探测失败，CamCraft 会继续检查其余已安装的模型。模型发现过程的时间上限为每个请求 5 s、总计 20 s。如果检查完所有已安装的模型仍未找到支持工具的模型，CamCraft 会报告原因，并建议运行 `ollama pull ornith-1.5:35b`。如果总时间预算用尽，它会要求在 **模型** 中输入模型名称。如果模型列表请求失败，它会要求启动 Ollama 后重新发送。如果自动选择之后聊天请求失败，错误信息会指明所选的 `automatic model`。

在运行 `ollama serve` 之前设置以下环境变量：

| 变量 | 作用 |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | 更改端口。客户端将需要使用 `http://127.0.0.1:11500/v1`。面板目前还没有端点字段；供 CamCraft 使用时请保留默认地址。 |
| `OLLAMA_HOST=0.0.0.0:11434` | 将服务器暴露给其他计算机。该网络上的任何人都可以使用它。CamCraft 的本地面板只连接回环地址；目前还无法连接远程 GPU 服务器。 |
| `OLLAMA_CONTEXT_LENGTH=32768` | 为工具列表提供更多上下文空间。如果计算机内存足够，请使用此项。上下文过小可能会截断工具列表。 |
| `OLLAMA_KEEP_ALIVE=30m` | 在两条消息之间保持模型处于加载状态。这样可避免每次 Send 时重新加载。 |

使用 **Offline local (Ollama)** 时，CamCraft 在每次 **发送** 时向 Ollama 查询指定名称的模型能做什么。支持工具的模型会更改项目。不支持工具的模型只提出更改建议，由用户逐项确认。无法聊天的模型会被拒绝，并指明其名称。**Local Prompt-JSON** 在每次编辑文档前总是先询问。**Local Q&A (Read-Only)** 不运行任何工具，并显示一条横幅提示。这两项对每个 Ollama 模型都保持各自的模式。

本地工具集包括 `rename_operation`、`edit_tool` 和 `set_work_material`。因此，本地模型可以重命名工序、编辑刀具和设置工件材料。这些工具仍保留其常规的检查、确认和撤销功能。

**仅离线** 位于 **Settings > AI** 中，并保存在应用的首选项中。它会在请求离开应用之前阻止云端预设。HTTP 客户端还将连接限制为回环端点。它不会配置外部代理：请另行设置该代理的模型和网络策略。

### 其他本地运行时：当前限制

提供商库定义了以下端点：

| 运行时 | 端点 | 随附面板中的设置限制 |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | http://127.0.0.1:8888 是该运行时的基础地址。面板中没有可选的预设。 |
| LM Studio | http://localhost:1234/v1 | 面板中没有可选的预设。 |
| llama-server | http://127.0.0.1:8080/v1 | 库中的工具调用预设要求该运行时以 **--jinja** 启动。面板中没有可选的预设。 |

面板没有端点字段。面板中的三个本地选项全部连接到 Ollama。启动 Unsloth Studio、LM Studio 或 llama-server 并不会使面板连接到它。此版本中，面板不支持针对这些运行时的任何设置。如果兼容的外部 MCP 代理支持所用的运行时，请使用该代理。请在外部代理中配置该连接。**--jinja** 标志属于 llama-server，而不属于 CamCraft。

### Native 聊天轮次发送的内容

在 Native 模式下，每一轮都会发送工具列表和一段简短的系统提示词，该提示词由三部分组成：共享的 MCP 规则（即 `camcraft-cli mcp prompt` 打印的文本）、聊天规则，以及一行关于当前打开文档的说明。聊天规则规定：`params` 是一个扁平对象，绝不能用类型名称将其包裹起来；`source` 为 `"stock"` 或文档中的某个模型或轮廓名称；使用 `edit_operation` 代替先删除再添加；删除之前要先询问用户。文档说明行列出单位、模型、轮廓、刀具和工序（工序附带其类型），每个列表最多二十个名称，其后为 "and N more (see get_job)"。由于提示词随每个请求一起发送，其长度上限为 4,000 个字符。有了这些名称，模型需要猜测的名称和参数结构就更少。Prompt-JSON 和 Read-Only 模式没有变化。

在 **Offline local (Ollama)** 上，每一轮的模式取决于模型。在构建工具有效载荷之前，且预设未固定模式时，工作线程每轮向 Ollama 查询一次该模型：支持工具的模型使用 Native，不支持工具的聊天模型使用 Prompt-JSON。探测出错会终止该轮次，无法聊天的模型会被拒绝，并指明其名称。**Local Prompt-JSON** 和 **Local Q&A (Read-Only)** 保持各自的模式，探测绝不会选择只读模式。提供商列表中只有一个 OpenAI 行，即 **OpenAI (ChatGPT models)**。

### 首选项中的外部 MCP 服务器

首选项文件可以在 `externalMcpServers` 中列出外部 MCP 服务器。每个条目包含一个 `id`（其工具的命名空间，工具名称随之变为 `<id>__<tool>`）、一个不经任何 shell 直接启动的 `command`、它的 `args`，以及默认关闭的 `enabled`；CamCraft 只启动带有 `enabled: true` 的条目。CamCraft 有用于这些服务器的 stdio 客户端，但还没有它们的设置页面，聊天面板也尚未使用它们。子进程获得的是经过清理的环境：只传递一个简短列表中的名称（PATH、HOME、USER、LANG、临时文件夹和显示设置，以及它们在 Windows 上的对应项），外加该条目在 `passEnv` 中列出的名称。`passEnv` 只保存变量名称，绝不保存值。看起来带有机密信息的命令行会被拒绝。条目还可以包含 `trustedHash`、`allowCloudData` 和 `allowReadOnlyAuto`；CamCraft 会存储它们，但尚不据此执行任何操作。被 CamCraft 拒绝的条目不会列入 CamCraft 使用的列表，加载首选项时会给出提示。文件会原样保留该条目的文本，直到用户自行编辑该列表。

## 连接外部代理

有关已安装可执行文件的路径，以及适用于 Claude Code、Claude Desktop、Codex CLI 和 Cursor 的完整无界面（headless）或附加（attached）示例，请参阅[设置 MCP 客户端](@/guide/automate/mcp.md#setting-up-an-mcp-client)。该页面还说明了配置文件、引号用法、重启和连接故障。其他客户端（如 Gemini CLI 或 Antigravity CLI）需要支持本地 stdio MCP；请按照它们当前的配置说明使用同一个桥接程序。

如果希望能够观察任务的执行过程，请选择**附加**模式。该设置先启动 `camcraft-ui --mcp-port 7777`，然后客户端使用安装路径启动 `camcraft-cli mcp --connect 127.0.0.1:7777`。代理与应用共享当前打开的文档及其撤销历史。无界面模式持有一个单独的文档，而不是窗口中的那个。编辑之前，请通过[首次检查](#first-check)确认连接。应用仅在回环地址上监听，并且一次只为一个客户端提供服务。附加另一个客户端之前，请先断开第一个客户端。空闲客户端如果五分钟内没有发来完整的请求，会被断开连接。

### 无界面脚本

如需使用不带应用窗口的独立文档，请注册同一服务器且只带参数 **mcp**，或者启动：

```text
camcraft-cli mcp
```

服务器从标准输入读取 JSON-RPC 消息，每行一条。它将协议回复写入标准输出。脚本必须在整个任务期间保持该进程运行，按顺序发送请求，并在发送依赖于前一回复的请求之前检查每条回复。

初始化会话，发送 initialized 通知，然后请求实时架构（schema）：

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

以下示例是单个的 `tools/call` 请求。通常由外部代理代为发出这些请求。无界面脚本可以直接发送它们。无界面模式没有面板确认提示，因此脚本的操作者必须控制文件路径和后处理输出。如果需要保留其文档，请在进程结束前保存项目。

## 四个 CAM 任务实例

本示例使用一个带平面凹槽底面的 STEP 支架。开始之前，请检查其单位、对齐和尺寸。示例毛坯为 100 × 60 × 25 mm，在 XY 方向居中，Z 从 Z=0 到 Z=25。毛坯必须包住实际零件。请根据所用的坯料和夹具调整这些尺寸和工件坐标系。请用一个新文档进行此练习。

下面的每个 JSON 代码块都是一个单独的请求。请将模型路径、目录名称和特征 ID 替换为当前会话中的实际值。这些请求展示的是工具参数；它们并不表示某个特定的支架、刀具或机床是安全的。

## 1. 导入模型并创建装夹和毛坯

面板提示词：“将 bracket.step 导入为 bracket。创建一个名为 Top 的装夹。设置一个 100 × 60 × 25 mm 的长方体毛坯。将工件原点放在其顶面中心。向我显示结果，并在添加工序之前停止。”

导入操作会请求文件访问权限。检查其路径，然后选择 **Allow**；如果路径有误，则选择 **Deny**。

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

在窗口中检查活动装夹、模型摆放位置、毛坯和工件坐标系。声明的装夹会成为活动装夹。毛坯和工件坐标系命令作用于该装夹。如果模型位置不同，就需要不同的毛坯放置位置或对齐方式；仅凭长方体尺寸无法对齐零件。

## 2. 对拾取的面进行挖槽、生成刀具轨迹并阅读警告

在视口中拾取平面型腔底面。发送以下内容前先勾选**附加选择**：“在此面上添加一个名为 Pocket floor 的 2D 型腔工序。使用目录中合适的立铣刀。生成它，对它进行校验，并报告每一条警告。不要进行后置处理。”

读取实际的选择内容，并查看可用的刀具和参数：

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

对适合该型腔的刀具，使用目录中的实际名称。界面上显示的 **2D Pocket** 工序使用类型 **型腔**。在返回的工序列表中确认其当前参数。

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

从 **geometry_picks** 中复制所选面的 **model** 和 **id**。也可以使用 `list_features` 中对应的面所在行。替换下面的 ID；切勿猜测。不要将显示用的 **name** 复制到 ID 字段中。无界面模式没有视口选择功能，因此请使用特征列表，并在生成之前检查目标几何体。

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

阅读每一个 **findings** 条目：**op**、**move**、**kind**、**message** 和 **blocks_post**。程序级的检查结果可能不对应任何工序或移动。工具调用成功完成并不能证明程序是安全的。解决阻止后置处理的问题，并在零件上检查生成的刀具路径。参见[解读拒绝信息](@/guide/reference/refusals.md)。

## 3. 修改参数并撤销该轮次

先读取 `get_job` 和该类型的参数架构。记下当前进给。在面板中另起一个轮次提问：“将 Pocket floor（型腔底面）的进给改为 300 mm/min。不要做任何其他修改。告诉我修改前后的值。”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

检查新值和过期状态。在那个已完成的轮次上选择**撤销旋转**（即撤销该对话轮次），即可一起恢复该轮次所做的更改。仅当该轮次的修改仍是最新的历史记录条目时，此按钮才可用。之后的手动修改会使其禁用；不要指望它覆盖之后的工作。再次读取任务，确认原来的进给。

对于外部代理，`undo` 撤回的是最后一条命令，而不是某个指定的对话轮次。在这个只做了一处修改的示例中，调用一次即可恢复进给：

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

使用**撤销旋转**（即撤销该对话轮次）之后，不要再发送该调用。否则它会撤销更早的一条命令。在修改参数或撤销之后，只要工序已过期，就要重新生成并校验。

## 4. 校验程序，并经面板确认后进行后置处理生成 G 代码

首先为实际使用的数控系统选择正确的机床和后处理器。使用装夹页面和机床页面检查行程、刀具、刀柄、夹具、零点偏移和限制。更改机床同样需要批准。不要仅仅为了消除拒绝而使用某个图方便的后处理器。

面板提示词：“重新生成任务并校验整个程序。解释每一项检查结果。如果通过，建议使用我选定的后处理器写出 bracket.nc。等待我确认。”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

检查整个程序的 **ok** 结果、**gate** 问题和 **findings**。首先解决所有阻止后置处理的问题。下一个示例仅在 Fanuc 与所选机床和数控系统匹配时才使用它；否则，请将其替换为正确的内置后处理器名称或 .cps 路径。

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

面板会显示**需要确认**、工具及其参数。检查目标位置和后处理器。**Allow** 允许本次请求；**Deny** 拒绝本次请求。在实时应用中，后置处理始终需要批准。批准并不能绕过后置处理检查关卡。工序过期、过切、碰撞或超出机床限制时，仍会拒绝输出。

检查返回的文件路径。在 G 代码查看器中检查 NC 程序，并在切削之前按照车间的常规规程在机床上试运行验证。参见[后置处理](@/guide/check-and-post/posting.md)。

## 隐私与故障排除

云端请求会将提示词、工具说明以及对话和工具结果发送给所选的提供商。模型可以通过其工具读取文档细节。只有当数据允许发送给云服务提供商时，才使用该提供商。**附加选择**需要用户主动启用。**Attach screenshot** 处于禁用状态，因为无法捕获视口画面。仅离线模式控制的是应用内的传输，而不是其他程序或它们的网络活动。

| 现象 | 检查内容 |
|---|---|
| 模型无法调用工具 | 对于不支持工具的 Ollama 模型，CamCraft 使用建议更改的方式，由你逐一确认。选择支持工具的模型可直接执行更改。 |
| 上下文窗口较小，丢失了前面的细节 | 采用简短的轮次，每轮只做一项任务。再次索取当前任务，并检查工具回复。不要把不完整的回答当作已完成的修改。 |
| 出现连接被拒绝错误或“could not be reached”（无法连接） | 先启动本地运行时或应用监听器。核对确切的主机和端口。面板的本地预设要求 Ollama 使用端口 11434。MCP 桥接使用应用的另一个端口，在本指南中为 7777。 |
| HTTP 401 或 403，或密钥被拒绝 | 检查指定的环境变量或钥匙串账户、提供商访问权限和模型 ID。过时的环境变量密钥会覆盖钥匙串。更改启动环境后请重新启动。不要将密钥粘贴到对话中。 |
| “offline-only mode blocks cloud provider”（仅离线模式阻止云服务提供商） | 选择本地预设；或者仅在确实打算使用云服务时，取消勾选 Offline only。 |
| 工具调用被拒绝 | 阅读其中指明的原因，并检查当前文档。失败的工具调用不等于修改成功。 |
| 实时代理无法打开项目 | 请自行通过 File > Open 打开。实时会话拒绝通过 `open_project` 替换文档。 |

某些读取类工具（例如 `list_features`）支持用 `compact` 来缩减回复内容，本地模型获得的核心工具集也更小。本指南介绍的是已经发布的控件、命令行标志和工具。

<a id="first-check"></a>

## 首次检查

对于外部客户端，首先检查其 CamCraft 服务器状态和工具列表。列出工具（`tools/list`）不需要模型请求，也不需要付费的提供商调用。如果使用代理提示词，其提供商可能会对该对话收费：

> 仅使用 CamCraft 服务器。列出它的工具，然后以 `{}` 调用 `list_operation_types`。报告可用的工序类型。不要导入、编辑、生成、保存或后置处理任何内容。

成功的标志是工具列表非空，并且得到包含工序类型、参数和默认值的结果，而不只是模型声称已连接。在附加模式下，还要调用 `get_job`，并将其中的装夹与打开的窗口进行比较。此操作是只读的。在无界面模式下，独立任务为空是正常的。这两项检查都不能证明加工程序是安全的。如遇故障，请使用[连接诊断](@/guide/automate/mcp.md#connection-diagnostics)。对于应用内面板，请使用上文提供商设置部分中读取当前任务的只读提示词；外部客户端配置不会配置 AI Chat。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
