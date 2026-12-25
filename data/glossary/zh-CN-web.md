<!-- provenance: result of the web check of the doubtful Chinese (Simplified) words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: Chinese (Simplified)

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/zh-CN.md](questions/zh-CN.md)
(24 cards).

| Terms looked up | 48 |
|---|---|
| have a word from two publishers (`high`) | 1 |
| from one publisher (`medium`) | 14 |
| only a translated page, a near sense or a weak page (`low`) | 22 |
| nothing found | 11 |
| pages and documents cited | 38 |

## What changed in the older rows

No older row changed.

Both readers think that these words are wrong too, but the rows stay as they are:

- true, *跳动*: more than one source of its own: ZH-CMES-2013-V3, ZH-WANG-2015
- tooth, *齿顶*: no other word with two publishers
- peck, *排屑*: no other word with two publishers

Every new word is in `zh-CN-web.tsv`.

## The hints of the second model

42 hints: 6 right, 20 partly right, 3 wrong, 13 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Wrong*: the pages use our word. *Open*: no usable page.
The verdict is that of the second reader; where the first one saw it in another way, the last column says so.

### Wrong: the hint, not our word

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| kinematics | 运动特性 | 运动特性 (low) | Heidenhain uses 运动特性 throughout for machine kinematics (programming manual PDF p. 298, matching 'kinematics description'). It is that maker's translation; CN102566495A, written in Chinese, has 运动学. |
| clearance height | 第二安全高度 | 安全高度 (low), 第二安全高度 (low) | In the TNC7 cycles manual it stands for 'clearance height' (PDF p. 109) and for Q260 Clearance height (PDF p. 144). It is that maker's term; the two patents read have plain 安全高度 for a safe height. |
| angle plate | 角铁 | 角铁 (medium), 直角弯板 (low) | The trade fair page uses 角铁 for the workholding tool on a horizontal mill (用角铁装夹铣垂直面), so our word is in use. 直角弯板 is also confirmed, on a maker's page that is mainly about checking and marking out. |

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| orbit | 环绕 | 平动 (medium), 摇动 (medium), 旋转 (low), 旋转视图 (low) | The pages read say 旋转 / 旋转视图 for the view and 平动 or 摇动 for EDM; none uses 环绕 for either, but none shows that it is wrong. 动态观察 was not met. |
| lead | 引导 | 进退刀 (medium), 导程 (low) | The pages read say 进退刀 and 切入切出 for the move and 导程 in threading; 引导 was not met, and nothing read shows that it is wrong. |
| ramp | 斜坡 | 坡走 (low), 往复切入 (low) | Tungaloy says 坡走 and HEIDENHAIN 往复切入 for a back-and-forth ramp; 斜坡 was not met, and nothing read shows that it is wrong. The suggested words were not met either. |
| scallop | 残脊 | - | The one page read on this says 残余高度 (the height) and 刀纹 (the marks); 残脊 was not met, which does not prove it wrong. |
| flush | 冲洗 | 冲液 (medium) | The EDM pages read say 冲液 and 冲水; 冲洗 was met only for cleaning nozzles and rinsing hydraulic hoses. That supports the hint but does not prove 冲洗 wrong in EDM. |
| start hole | 线切割起始孔 | - | The wire EDM pages read say 穿丝孔 and 起割孔; 线切割起始孔 was not met, but the claim that it is never used is not shown by anything read. |
| island | 岛 | 孤岛 (medium), 凸台 (low) | 孤岛 and 凸台 are confirmed for this meaning; bare 岛 was not met, though a HEIDENHAIN error text (PDF p. 1004) has 岛型 as the opposite of 型腔, so the root is in use. |
| entry | 进入 | 切入 (low), 进刀 (low) | HEIDENHAIN does use 进入 for a tool moving into a hole, so it is not only a menu word; but for the way of entering material the pages read say 切入. |
| vise | 台钳 | 平口钳 (medium), 机床虎钳 (low), 虎钳 (low) | The pages read say 平口钳 and 虎钳 for the machine vise; 台钳 was not met, and nothing read shows that it means only a bench vise. |
| exit | 退出 | 退出 (low) | CN106133628B has 退出角 for the angle at which the cutter leaves the work, and the TNC7 cycles manual has 退出 for retracting from a bore; both are translations. The page written in Chinese (CN102331749B) has 切出. (First reader: wrong.) |
| engagement | 啮合 | 啮合弧度 (low) | The hint's 'only for gears' is not borne out: 啮合角 (CN106133628B) and 刀具啮合弧度 (Sandvik) are used for milling cutters. Both are translations; pages written in Chinese have 接触角 and 切触区域. (First reader: wrong.) |
| spot drill | 中心钻 | - | CN112008101A uses a 中心钻 to make the 定心孔 before the guide hole, which is the job of a spot drill. No page read separates the two tools. |
| uncut stock | 未切削 | 残料 (medium), 剩余材料 (low) | The TNC7 programming manual PDF p. 732 has 材料未切削 for an unmachined surface, so the word describes a state. For the leftover material the pages have 残料 and 剩余材料. |
| linear | 线性 | 直线运动 (low), 线性运动 (low) | The Heidenhain error list has 线性运动 for a linear movement (PDF p. 135 and 136), a translation. For G01 the pages have 直线插补 and 直线运动. (First reader: wrong.) |
| nozzle seat | 喷嘴座 | 喷嘴接触部位 (low) | The pages read say 喷嘴接触部位 (MISUMI) or speak of the 球面 of the 浇口套; 喷嘴座 was not met in either sense, and nothing read shows that it is wrong. The suggested words were not met either. |
| web | 间壁 | 孔间壁 (low), 薄壁 (low) | A machining company's page uses 孔间壁 for the wall between two holes, so the root is in use in machining; bare 间壁 was not met. The suggested 隔筋 and 余肉 are not on that page. |
| control dialect | 控制系统方言 | - | The one page that opened says 专用代码 and 程序代码的格式 and has no 方言, but it shows signs of machine writing; nothing read shows that 控制系统方言 is wrong. |
| colour map | 色差图 | 偏差云图 (medium) | 偏差云图 is confirmed on a scanning company's page. 色差图 was met in exactly this sense, but only on a page that says it is AI-generated, so it is no proof; nothing read shows that it is wrong. (First reader: wrong.) |
| slug | 落料废芯 | - | 废料块 is confirmed for wire EDM and laser, in translated patents; 落料废芯 was not met, and nothing read shows that it is wrong. |
| floating plate | 浮动板 | 中间板 (medium) | The pages read say 中间板, 型腔中间板 or 活动模板; 浮动板 was not met, and nothing read shows that it is wrong. The suggested 定模板 does not fit: the jlcfa page uses 定模板1 for the other plate, from which the 活动模板4 parts. |

### Right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| true | 跳动 | 找正 (low) | The MEICO page keeps 跳动 at or below 0.02 mm, so it is runout, the error itself; the act of making true is 找正 there. |
| lead-in | 导入 | 进刀 (high), 接近 (low) | The HEIDENHAIN setup manual (PDF p. 185) uses 导入 for importing tool data; for the move the pages read say 进刀, 切入 or 接近. (First reader: partly.) |
| lead-out | 导出 | 离开 (low), 退刀 (low) | The HEIDENHAIN setup manual (PDF p. 185) uses 导出 for exported tool data; for the move the pages read say 退刀 (in 进退刀), 切出 or 离开. (First reader: partly.) |
| tooth | 齿顶 | 刀齿 (low), 齿 (low) | The TNC7 cycles manual PDF p. 377 has 齿根到齿顶的距离 as the tooth height, so 齿顶 is the tip of the tooth. The tooth itself is 齿 or 刀齿. |
| peck | 排屑 | - | In CN112008101A 排屑 is an effect that 啄钻 improves; in the TNC7 manual it is 'chip removal', one step of the cycle. The method is 啄钻. |
| overburn | 过烧切割 | 过切 (low) | The patent CN114309975B uses 过烧 for a heat defect at the joint and calls its remedy 防过烧切割工艺, so 过烧切割 points to the defect. 过切 stands among lead settings on a laser page, but its sense is not explained there. |

### Open

gauge length (*量规长度*), plunge (*插入*), clamp (*夹紧*), chord (*弦长*), torch (*焊炬*), torch (*焊割炬*), corner relief (*拐角释放*), cross-drill (*交叉钻孔*), stay down (*下潜*), subplate (*副板*), cross hole (*交叉孔*), tip angle (*尖端角度*), feature control frame (*几何尺寸与公差*).

## Texts of the guides to redo

None: no segment of the translated guides has a word that both readers call wrong and a better one with a source.

## Nothing found

cusp, scallop, skin, start hole, clamp, peck, spot drill, cross-drill, subplate, control dialect, slug.

These terms have no row: no usable page, or only a word that the page uses in another sense. A word can still exist.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- No row rests on a site that refuses automated readers. The robots.txt files were compared after the reading: some pages of
  such sites had been opened by then. Their claims were removed, and the sites are named below.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second
  publisher beside a page written in the language. This holds for the free HEIDENHAIN and RÖHM manuals too, which were read
  beside their English editions.
- Claims of the first reader without a row, because the second one did not find the word there or could not open the page: 3.
- Left out: `cn.yueyiok.com`, *慢走丝是什么*: the page shows signs of machine writing (not conclusive).
- Left out: `m.dwn.qq.com`, *塑料注射成型与模具设计指南*: a third party put the text online (e-book platform; no author or publisher named on the page).
- Left out: `m.inf.qq.com`, *注塑模具设计基础（第2版）*: a third party put the text online (e-book platform; no author or publisher named on the page).
- Left out: `patents.google.com`, *慢走丝线切割加工高精度分度齿盘的加工方法*: put online by a third party, or a site for anybody's posts.
- Left out: `search.napstic.cn`, *圆弧切入切出编程技巧在数控铣床中的应用探讨*: a third party put the text online (abstract database, not the journal's own page).
- Left out: `www.5axisnc.com`, *2026 版 五轴加工的等残余高度刀路：为什么自适应步距能让效率提升 50% 还没有刀纹？*: the page shows signs of machine writing (not conclusive).
- Left out: `www.arockcam.com`, *CNC程序代码大全是否包含不同数控机床的专用代码？如何区分？*: the page shows signs of machine writing (not conclusive).
- Left out: `www.insvision3d.cn`, *便携三维扫描仪落地冲压线，首件检验从等三天到八分钟出图*: the page shows signs of machine writing.
- Left out: `www.jlcfa.com`, *塑料注射成型模具的分类和结构*: put online by a third party, or a site for anybody's posts.
- Left out: `www.jsmsmk.com`, *重切削数控机床中，四爪卡盘的快速找正*: the page shows signs of machine writing (not conclusive).
- Left out: `www.sohu.com`, *零点快换工装如何选型？从定位精度、接口兼容到现场验证的工程指南*: machine writing: the author's statement on the page says 含AI生成内容.
- The tables of hints name patents by their number (CN...). The readers saw them on Google Patents, a third party's copy, so no row rests on them. That is why this language has few words from two publishers.
