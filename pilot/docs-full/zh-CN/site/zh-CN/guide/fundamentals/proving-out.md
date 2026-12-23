+++
title = "程序试切验证"
description = "仿真、校验及其拒绝消息的含义、空运行、单程序段和首件检查。"
weight = 7
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 原则

一个程序就是一项声明：其刀具路径是安全的，并且切除了正确的材料。请分阶段验证，每个阶段的代价都比撞机小：

1. **仿真**毛坯的切削过程，并将结果与模型进行比较。
2. 在机床上**空运行**，主轴关闭，刀具远高于零件上方（例如抬高 Z 偏置），观察整个刀具路径是否有任何异常。
3. 以**单程序段**方式执行最初的切削：一次一行，调低进给倍率和快速移动倍率，一只手放在停止按钮上，并观察剩余移动量。
4. **首件。**切削一个零件并进行测量，之后才能批量加工。

软件检查的是提供给它的模型、毛坯、刀具和机床信息。它无法发现忘记输入的夹具或错误的刀具长度。

## CamCraft 的做法

- **仿真**对照毛坯运行程序。**偏差**用颜色标出残留材料的位置或程序切入零件的位置，**边框余料**和**边框过切**分别定位到两者各自最严重的部位。**刀路**一并显示缓存的刀具路径。
- **Verify**（校验）在**后处理**时运行。只有当每道工序都已生成且为最新、没有任何工序带有阻止性警告，并且整个程序通过检查时，它才写出程序：没有对零件的过切，没有任何移动撞击夹具，没有快速移动穿过毛坯，也没有任何移动超出已挂载机床所声明的限制。参见[后处理](@/guide/check-and-post/posting.md)。
- **拒绝消息的含义。**消息会指明工序和问题。过切拒绝表示仿真中的刀具切除了模型材料；警告拒绝会指明被标记的移动，这些移动在视口中标出。常见消息表见[解读拒绝消息](@/guide/reference/refusals.md)和[故障排除](@/guide/reference/troubleshooting.md)。
- **为什么拒绝而不只是警告。** 对话框上的警告往往被随手点掉，程序照样经后处理输出。当输出结果可能使刀具切入零件或夹具时，CamCraft 不写入任何内容，已有文件保持原样。建议性提示显示在工序上，不会阻止后处理。例如残脊质量、测头搜索距离、刃的可达范围、进刀方式选择和啮合。切削前请阅读这些提示；提示不能代替碰撞检查。
- **"Not judged"（未判定）不等于 "fine"（没问题）。** 隐藏材料扫描耗尽其预算时，会报告为未判定，并阻止后处理。它绝不会被算作剩余材料为零。如果程序的毛坯仿真无法完成，会报告原因。只有当现行的工序检查覆盖了该程序且其他必需检查均通过时，才能继续后处理；否则后处理被拒绝。在 Envelope 模式下，对竖直姿态的立铣刀或牛鼻刀直线切削，会对照模型实体检查过切；使用这些刀具的任何圆弧或倾斜切削，一律按不通过处理，判为过切。对于使用这类刀具的 3D Finish Waterline 精加工，Envelope 随后会测量剩余毛坯：层与层之间的台阶痕迹显示为残脊提示，而比刀具更窄的角落中的毛坯会被指明（MCP 类型 `rest_unformed`），并阻止后处理。对于任何其他立铣刀或牛鼻刀切削，Envelope 不测量剩余毛坯。竖直几何检查完成后，它会报告 `flat or bull-nose rest unmeasured from move <n>`（MCP 类型 `rest_unjudged`）并阻止后处理，而不是把剩余毛坯当作零。无法判定的圆弧或倾斜切削则改为报告过切，不附带此残料警告。（3D Finish 仅在其 Waterline 模式中接受立铣刀或牛鼻刀；其他铣削的 Envelope 工序仍然要求使用球头刀具。）
- **球头刀够不到的毛坯。** 在竖直姿态的球头走刀中，有些毛坯藏在零件自身材料之下（封闭的横向内孔、底切），球头刀以任何自上而下的姿态都无法在不切到其上方零件的情况下触及它；这类毛坯会连同其深度和位置一起被指明（MCP 类型 `beyond_reach`），且不阻止后处理：必须由另一次装夹或底切刀具来切除。在倾斜走刀中，这部分毛坯仍算作该走刀的剩余毛坯，并阻止后处理；对于带颈部的球头刀，可达范围到颈部为止，因此即使某处顶部下方可容颈部通过，其下的毛坯同样会阻止后处理。
- **工艺卡**按换刀顺序列出每个装夹的刀具和预计时间，供操作员使用。

检查全部亮绿灯并不等于有保证。任何新程序都要执行上述空运行、单程序段和首件检验步骤。

## CamCraft 中的毛坯仿真

以下各点说明本版本中毛坯仿真的行为：

- 当前装夹的 Stock（毛坯）行在 Browser 中被隐藏时，仿真播放控件下方的文字行显示："The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it."（毛坯已隐藏，因此不显示材料去除过程。在 Browser 中显示 Stock 行即可查看。）
- 当程序包含多个装夹时，仿真显示未切削的毛坯。这仅用于显示。回放卡片显示 "Uncut stock shown (display only)"（显示的是未切削毛坯，仅供显示），视图上方的文字行会指明各工序实际使用的毛坯，例如 "the operations of Setup2 use what Setup1 leaves behind"（后一装夹的工序使用前一装夹留下的毛坯）。此类装夹的设置页面也会说明这一点。
- field 引擎将宽刀具的长走刀和深下刀分段切削。宽刀具的短移动同样会切削。以前，有些移动 column 引擎能够切削，field 引擎却会拒绝。
- 如果毛坯某一边的长度只比整数个单元长出几个浮点步长，则不会因此多出额外的列、片层或判定单元。
- 位于采样点阵上的切削底面，会通过行进四面体法（marching tetrahedra）生成有效的封闭实体网格，即使其采样点读出正、负两种符号的极小值时也是如此。
- 封闭网格检查会拒绝被四个或更多三角面片共用的边，而不仅是面片数为奇数的边。这样的网格会回退到行进四面体法（marching tetrahedra）。
- 毛坯导出将加工后的毛坯网格写为封闭实体，即使其角点间距小于 STL 文件的浮点精度时也是如此。写入前，它会对在文件中将会合并的角点进行焊接并检查。
- 横穿精加工完成零件的立式铣削快速移动会被阻止。旧的精加工缓存必须重新生成。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
