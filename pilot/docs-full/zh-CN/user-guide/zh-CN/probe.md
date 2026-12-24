> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# 探头工序：各后处理器将结果保存在哪里

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

Probe（探测）工序用接触式探头触碰零件并进行测量。在**镗孔**和 **Boss**（凸台）模式下，它测量特征在 X 和 Y 上的中心，以及 X 和 Y 直径误差：实测宽度减去公称直径，单位为程序的单位（mm 或 inch）。正误差表示特征大于公称尺寸，负误差表示特征小于公称尺寸。

程序将每个值保存在数控系统的一个参数中。下表列出每个后处理器使用的参数。对于内孔或凸台，前两个参数是中心偏差（先 X，后 Y），接下来的两个是直径误差。

| 后处理 | 中心偏差 X、Y | 直径误差 X、Y | 读取数值的位置 |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | 每个值输出一行`DEBUG`，不停机 |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | 每个值输出一行`DEBUG`，不停机 |
| Fanuc | `#190`, `#191` | `#192`, `#193` | 仅测量时：由`#3006`停止信息指明这些参数 |
| Haas | `#190`, `#191` | `#192`, `#193` | 仅测量时：由`#3006`停止信息指明这些参数 |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | 仅测量时：由`#3006`停止信息指明这些参数 |
| Mach4 | `#190`, `#191` | `#192`, `#193` | 仅测量时：由`#3006`停止信息指明这些参数 |
| Mazak | `#190`, `#191` | `#192`, `#193` | 仅测量时：由`M00`之前的停止注释指明这些参数 |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | 仅测量时：由`M0`之前的`MSG`指明这些参数 |

- 在 Haas 后处理器上，第一个参数由后处理器选项`probeResultVar`指定（未设置时为 190）。直径误差参数紧接在偏差参数之后：当`probeResultVar`为 500 时，它们是`#502`和`#503`。如果某个值会落在公共变量（`#100`-`#199`、`#500`-`#999`）范围之外，或落在触发变量上，后处理时会拒绝该值。
- Fanuc 类数控系统（Fanuc、Haas、Doosan DNM、Mach4、Mazak）和 Siemens 840D 只有在停止时才显示消息。当工序设置工件坐标系时，程序不会为显示这些值而停止：请在数控系统的变量页面上读取参数。
- 直径误差仅作报告。它不做公差检验，也不更改工件坐标系或刀具偏置。
- 仅在一个轴上测量的槽或矩形只有一个偏差和一个直径误差：对于 Y 向槽，它们是`#190`和`#191`。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
