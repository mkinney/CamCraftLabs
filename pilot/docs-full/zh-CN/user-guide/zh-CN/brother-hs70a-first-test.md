> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# 测试 Brother HS-70A 后处理

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

后处理`brother-hs-wire.cps`（"Brother HS Wire EDM"）和机床文件`brother-hs70a.mch`（"Brother HS-70A"）是根据 Brother 手册编写的，不是根据运行中的数控系统（#7518）。尚无人在 HS-70A 上运行过它们的输出。本页告诉第一位测试者如何逐步安全地检查程序，以及要报告什么。

各项事实的来源和页码见`docs/decisions/7518-brother-hs-wire-post.md`。

## 后处理写出什么

以默认选项后处理的 20 x 20 mm 方形凸模，就是这个程序（黄金文件`crates/app/tests/golden/nc/brother-hs-wire/punch.nc`）：

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

0.165 mm 的偏移对应示例条件（0.25 mm 电极丝，0.04 mm 间隙）。

- `G92 X Y` 表示“电极丝现在位于此点”。循环启动之前，须把电极丝放到该点（点动、找边或孔中心定位，电极丝垂直），如 HS-70A 操作手册对加工起点所述。
- 程序在（`M00`）处停止，以便穿丝并装载条件，并再次停止，以便剪断电极丝并取出落料。
- 没有`F`字：切削速率由条件设定。
- 没有`G41`/`G42`：电极丝偏移（电极丝半径加火花间隙）已包含在刀路中。将数控系统的偏移设为零，或者不调用偏移寄存器。
- 圆弧为`G2`/`G3`，`I J`从圆弧起点量起。

## 第一次测试之前

1. 在 "Brother HS-70A" 上打开机床编辑器。输入机床的 X、Y、U 和 V 行程。手册没有给出这些值，因此文件中没有。
2. 替换示例条件`1`和`2`：设置将在数控系统上装载的条件的电极丝直径和火花间隙。刀路偏移等于电极丝直径的一半加间隙。若使用示例数值，零件尺寸将不正确。
3. 为约 10 mm 厚的平整废料板后处理输出一个 20 x 20 mm 方形凸模的程序（线切割轮廓，“侧”设为“凸模”，起点在方形外 10 mm）。

## 第 1 步 - 在数控系统屏幕上检查程序（不运动）

1. 将文件装入数控系统（方法见下面的问题）。数据保护钥匙开关必须在 OFF 位置，才能装载或编辑程序。
2. 在 PROGRAM 屏幕上阅读程序。观察数控系统读取时是否有报警。记下每个报警的编号和文本。
3. 打开机床锁定（[M.LCK]），并以 MEM 模式运行程序。坐标轴不动。在图形或位置屏幕上检查：
   - 刀路是 20 x 20 的方形，不是 20 x 20 µm，也不是大 1000 倍（小数点问题）；
   - 起点在程序注释所说的位置；
   - 程序在每个`M00`处停止；
   - 运行结束于`M02`，没有报警。
4. 关闭机床锁定。

## 第 2 步 - 电极丝未穿入时的空运行

1. 抬高 Z，使上喷嘴远离该板。
2. 不要穿入电极丝。保持加工电源（[ELEC]）和水处于关闭状态。
3. 将导向器置于起点。
4. 以较慢的进给在 MEM 模式下运行程序（空运行模式或最低工作台速度）。每到一个`M00`，再按一次 [START]。
5. 观察导向器沿方形运动。如果喷嘴靠近夹紧装置，用 [HOLD] 停止。

## 第 3 步 - 在废料中切削方形

1. 从自己的条件表中选用温和的条件（低功率）。
2. 在起点穿丝，电极丝垂直。
3. 运行程序。在第一个`M00`处装载条件，然后按 [START]。
4. 切削之后，在第二个`M00`处剪断电极丝并取出落料。
5. 测量方形。报告测得的尺寸以及所用的电极丝、间隙和偏移。

## 数控系统拒绝某个字时可尝试的后处理选项

| 选项 | 默认值 | 出现以下情况时尝试 |
|---|---|---|
| 数字格式 | 小数点（`X12.5`） | 方形小了 1000 倍，或数控系统拒绝小数点：选择整数 um（`X12500`） |
| 起点 | `G92 X Y` | 数控系统拒绝`G92`：选择零点偏移，并在数控系统上设置工件零点 |
| 写出 G21 / G20 | 开 | 数控系统拒绝`G21` |
| 写出 O 行 | 开 | 数控系统拒绝文件中的`O`行 |
| 条件调用 | `M00` 停止并加注释 | 已确认`G210 U<n>`可调用已存储的条件 |
| 行结束符 | LF | 传输需要 CR LF |

## 未决问题

请在问题或 PR 中逐一回答，如有报警，请附上报警文本。

1. HS-70A 读取小数点（`X12.5`），还是整数 µm（`X12500`）？
2. 它接受`G21`和`G20`吗？
3. 它接受`G92 X Y`吗？如果不接受，哪个代码设置起点？
4. 它接受文件中的`%`和`O`行吗？
5. 哪个代码调用已存储的条件（`G210 U<n>`）？还是只在屏幕上设置条件？
6. 使用 AWT：哪个 M 代码穿丝（M522？），哪个 M 代码剪断电极丝？
7. 哪个代码开启锥度，哪个字给出角度？（在得知之前，后处理拒绝锥度。）
8. 车间是否使用`G41` / `G42 H<n>`（数控系统的电极丝偏移）？
9. 数控系统接受`M01`吗？（后处理对每次停止写出`M00`。）
10. 程序如何传到数控系统（以太网、RS-232C、软盘、USB）？行结束符、波特率和奇偶校验是什么？
11. X、Y、U、V 和 Z 的行程是多少，最大锥度角是多少？
12. 角部的倒角/圆角功能默认是否开启？

测试完成后，请用 "Machine support report" 问题表单报告。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
