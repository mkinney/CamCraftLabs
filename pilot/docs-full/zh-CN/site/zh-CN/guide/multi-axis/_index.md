+++
title = "多轴"
description = "分度和联动多轴加工：CamCraft 针对每种方式做什么、如何设置，以及检查哪些内容。"
sort_by = "weight"
weight = 5
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

多轴加工在三个直线轴的基础上增加回转轴。本节介绍四类多轴加工、CamCraft 针对每一类做什么、需要设置什么，以及程序后处理之前会检查什么。本节描述的是 `main` 上的程序，并在某项功能尚不存在时如实说明。

| 类型 | 回转轴 | CamCraft 中的名称 | 页面 |
|---|---|---|---|
| 4 轴分度（3+1） | 一个回转轴转到固定角度，然后进行 3 轴切削 | 仅使用 A 角的倾斜平面（3+2） | [分度加工](@/guide/multi-axis/indexed.md) |
| 5 轴分度（3+2） | 两个回转轴保持固定姿态，然后进行 3 轴切削 | 使用 A 和 B 的倾斜平面（3+2） | [分度加工](@/guide/multi-axis/indexed.md) |
| 4 轴连续 | 一个回转轴在切削的同时转动 | 回转轮廓铣削、回转平行、回转偏置、回转流线、回转引导 | [4 轴连续加工](@/guide/multi-axis/continuous-4-axis.md) |
| 5 轴联动 | 所有轴同时运动 | 5 轴轮廓铣削、5 轴平行、侧刃铣、高级侧刃铣、5 轴流线、多轴粗加工、多轴轮廓铣削、多轴去毛刺 | [5 轴联动加工](@/guide/multi-axis/simultaneous-5-axis.md) |

请先阅读[机床、运动学与 TCP](@/guide/multi-axis/machines-and-tcp.md)：装载哪个机床文件决定了允许哪些操作，选择哪个后处理器决定了倾斜移动能否后处理输出。[检查](@/guide/multi-axis/checks.md)列表说明哪些情况会被拒绝，哪些仅发出警告。

## 随软件提供的带回转轴的机床

在 `assets/machines/` 中的机床文件里，有六个声明了回转轴。其他随软件提供的机床都是 3 轴机床（或车床）。

| 机床文件 | 回转轴 | 备注 |
|---|---|---|
| `doosan-dnm.mch`（Doosan DNM 5700 + 回转工作台） | A 绕 X，行程从 -360000 到 360000 度，无 `nose_to_axis` | A 轴工作台。与 `doosan-dnm.cps` 配套使用。产品目录未给出主轴端面到轴线的距离，因此在装夹自行声明该值（`SetSetupNoseToAxis`）之前，每个工序都会拒绝执行。普通 3 轴机床是 `doosan-dnm-3axis.mch`（Doosan DNM 5700）。 |
| `tormach-770mx-microarc4.mch`（Tormach 770MX + microARC 4） | A 绕 X，未声明 A 轴行程限制，`nose_to_axis` 为 10.6 英寸 | A 轴工作台。与 `tormach.cps` 配套使用，该后处理器对 A 轴进行分度，并可后处理输出在工序内部转动的 A 轴（`G93`）。该文件声明 A 轴速率为每分钟 360 度。 |
| `haas-vf2-hrt210.mch`（Haas VF-2 + HRT210） | A 绕 X（`table_rh`），未声明 A 轴行程限制，`nose_to_axis` 为 457.6 mm | A 轴工作台。与 `haas.cps` 配套使用，该后处理器对 A 轴进行分度，并可后处理输出在工序内部转动的 A 轴（`G93`）。该文件声明 A 轴速率为每分钟 4500 度。普通 3 轴机床是 `haas-vf2.mch`（Haas VF-2）。 |
| `tilthead.mch`（倾斜摆头 5 轴） | A 绕 X、B 绕 Y，各为 -120 到 120 度，承载主轴头 | 双摆头倾斜结构。这组机床中的 5 轴机床。 |
| `ac-trunnion-mach4.mch`（AC 摇篮式 5 轴（Mach4，示例）） | A 绕 X，-120 到 30 度，承载绕 Z 的 C，-720 到 720 度 | 用于 `mach4.cps` 的双工作台摇篮结构，不带刀具尖点控制功能。这是一个示例：所有数值都是虚构的，因此请将各行程、A 轴回转中心和 C 轴偏置替换为您机床的实测值。 |
| `millturn.mch`（复合加工 5 轴） | C 绕 Z，-360 到 360 度 | 车铣（动力刀具）；C 轴不产生任何倾斜。 |

要在自己的机床文件中添加回转轴，请按照 [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) 操作：声明回转部件及其 `axis` 方向、以度为单位的 `travel`，以及（对于带动工件旋转的工作台）其 `nose_to_axis`。

## 相关页面

- 在 Tormach 770MX 和 microARC 4 上从模型到后处理输出程序的完整分度加工任务，请参见[您的第一个 4 轴零件](@/guide/getting-started/first-4axis-part.md)。
- 在同一台机床上从模型到后处理输出程序及空切削的连续加工任务，请参见[您的第一个 4 轴连续加工程序](@/guide/getting-started/first-continuous-4axis-part.md)。
- 各多轴工序的逐项参考说明请参见[多轴工序](@/guide/multi-axis/operations-multiaxis.md)。
- 各机床类型对装夹和工序意味着什么，请参见[机床类型](@/guide/check-and-post/machines.md)。
- 如果后处理被拒绝，请参见[解读拒绝信息](@/guide/reference/refusals.md)。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
