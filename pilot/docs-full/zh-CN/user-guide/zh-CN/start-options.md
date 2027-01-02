> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# 启动 CamCraft：选项和环境变量

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

运行`camcraft-ui --help`可打印所有启动选项和环境变量。不会打开窗口。`camcraft-ui --version`打印版本。

选项可以写成`--option value`或`--option=value`。选项优先于其环境变量。程序不认识的选项会给出指明它的错误。这种情况下程序不会启动。

## 选项

| 选项 | 值 | 环境变量 | 默认值 | 作用 |
|---|---|---|---|---|
| `--help`, `-h` | 无 | 无 | 关 | 打印帮助文本并退出。 |
| `--version` | 无 | 无 | 关 | 打印版本并退出。 |
| `--headless` | 无 | 无 | 关 | 无窗口运行：对 3D 视图做一次简短的自检。给出文件时，运行会打开该文件并绘制它，以取代示例；无法打开的文件会使运行失败。 |
| `--ui` | `<name>` | 无 | `egui` | 选择界面。只有`egui`。 |
| `--gpu-backend` | `dx12`、`metal`、`vulkan`或`gl` | `CAMCRAFT_GPU_BACKEND` | 自动 | 先尝试此图形系统。 |
| `--gpu` | 适配器名称的一部分 | `CAMCRAFT_GPU` | 自动 | 使用名称包含此文本的显卡。 |
| `--mcp-port` | 端口号 | `CAMCRAFT_MCP_PORT` | 关 | 在此本地端口上为 AI 智能体打开 MCP 服务器。 |
| `--mcp-idle-timeout` | 整数秒 (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | 实时 MCP 客户端和已通过身份验证的 UI 连接客户端的空闲时间窗口。`0` 禁用空闲超时和会话让出限制。当另一个客户端连接时，无令牌的 `--mcp-port` 会话在 30 分钟后（或在此窗口更长时，经过该时间后）让出。排队的客户端如果在正常关闭之前发送过消息，仍算作在等待。UI 连接的 hello 仍有五秒的期限。 |
| `--no-activate` | 无 | 无 | 关 | 显示窗口，但不使其成为前台窗口。拥有焦点的窗口保持焦点。 |
| `--minimized` | 无 | 无 | 关 | 以最小化窗口启动。它不获得焦点，也不覆盖任何其他窗口。这也会设置`--no-activate`。 |
| `--read-only` | 无 | 无 | 关 | 以只读方式打开项目文件。保存不会覆盖该文件：它会打开另存为，保存为你自己的副本。标题栏显示只读。允许更改。模型文件照常导入。 |

## 没有选项的环境变量

| 变量 | 默认值 | 作用 |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | 日志输出的详细程度。`RUST_LOG`是后备值。 |
| `CAMCRAFT_CONFIG_DIR` | 用户设置文件夹 | 最近文件列表的文件夹。 |
| `CAMCRAFT_MACHINES` | 用户数据文件夹 | 用户机床文件的文件夹。 |
| `CAMCRAFT_FIXTURES` | 用户数据文件夹 | 用户夹具库的文件夹。 |
| `CAMCRAFT_THEMES` | 程序旁的`assets/themes` | 存放主题文件的文件夹。 |

选项表在`crates/ui/src/cli_options.rs`中。帮助文本和选项检查都读取该表。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=zh-CN&commit=485ba2026fa8702e87091060be95f53cab10e857) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=zh-CN&commit=485ba2026fa8702e87091060be95f53cab10e857)。
