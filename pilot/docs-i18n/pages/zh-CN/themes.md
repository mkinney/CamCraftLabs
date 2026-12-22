> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# 制作主题

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

`assets/themes/theme.json.example`列出主题文件可以设置的每个设置项。每个设置项都有其默认值（深色主题）。

1. 将`theme.json.example`复制为以`.json`结尾的新名称，放在同一文件夹中。应用只列出`.json`文件，因此从不列出该示例。
2. 更改`descriptor.name`。将`base`设为`dark`或`light`。
3. 更改需要的值。删除不想更改的设置：文件省略的设置保留`base`的值。有一个例外：视图立方体、标记、坐标轴和悬停颜色（`cube_edge`到`viewport_hover`）跟随`viewport`。如果`viewport`使 3D 视图在深色基础上变浅，或在浅色基础上变深，则文件省略的这些颜色中的每一个都取另一个内置主题的值。
4. 在主题切换器中选择该主题。

当颜色不是`#rrggbb`或`#rrggbbaa`、设置名称未知，或文字相对其底色不可读时，加载器会拒绝该文件并指明其名称。超出范围的几何值会被限制到该范围。

## 颜色（`colors`）

| 设置项 | 改变什么 |
|---|---|
| `ink` | 窗口和面板底色 |
| `ink_alt` | 功能区、浏览器和标题底色 |
| `well` | 输入框和空凹槽 |
| `text` | 正文文字 |
| `text_dim` | 次要文字 |
| `text_faint` | 禁用和提示文字 |
| `border` | 区域之间的线 |
| `accent` | 选择和悬停强调色 |
| `accent_hover` | 指针悬停其上时的强调色 |
| `field_bg` | 输入框底色 |
| `field_hover` | 指针下的输入框底色 |
| `field_active` | 编辑时的输入框底色 |
| `selection_bg` | 文本选择和打开列表的高亮 |
| `selection_stroke` | 选择的轮廓 |
| `viewport` | 3D 视图底色 |
| `ribbon_ink` | 普通功能区图标的墨色 |
| `handle_shade` | 移动或旋转手柄、其读数以及原点三轴标记下方的阴影 |
| `handle_text` | 3D 视图中移动或旋转手柄的读数文字 |
| `pick_rim` | 3D 视图中拾取点的边缘圈 |
| `cube_edge` | 视图立方体面和导航按钮的轮廓 |
| `cube_label` | 视图立方体面的标签 |
| `cube_glyph_on` | 已开启的导航按钮的图标 |
| `cube_glyph_off` | 已关闭的导航按钮的图标 |
| `viewport_hint` | 3D 视图角落的操作提示 |
| `marker_stem` | 回放期间刀具标记的杆 |
| `marker_ring` | 回放期间刀具标记的圆环 |
| `marker_dot` | 回放期间刀具标记的中心点 |
| `axis_x` | Axes 按钮和手柄的 X 轴 |
| `axis_y` | Axes 按钮和手柄的 Y 轴 |
| `axis_z` | Axes 按钮和手柄的 Z 轴 |
| `viewport_hover` | 视图立方体上的悬停点，以及加工后零件上被悬停的小平面 |
| `overlay_panel` | 3D 视图上生成进度面板的底色 |
| `overlay_edge` | 生成进度面板的轮廓 |
| `overlay_text` | 生成进度面板的文字，以及文件拖放提示的边框和文字 |
| `overlay_track` | 生成进度条的轨道 |
| `drop_veil` | 文件拖到窗口上时，3D 视图上的遮罩 |
| `empty_hint` | 空 3D 视图的文字 |
| `pick_halo` | 被拾取的边下方和几何列表行悬停下方的深色光晕 |
| `plate_hole` | 夹具底板的孔十字线以及行名和列名 |
| `plate_dowel` | 夹具底板的定位销菱形 |
| `gcode_line` | 3D 视图中所选 G-code 行的移动 |
| `tool_ground` | 刀具、刀柄和轮廓预览的底色 |
| `tool_axis` | 刀具预览的中心线 |
| `tool_grid` | 刀具轮廓预览的层线 |
| `tool_flute` | 刀具预览的切削带 |
| `tool_shank` | 刀具预览和库缩略图的柄部 |
| `tool_body` | 刀具或刀柄预览中刀柄的本体 |
| `tool_edge` | 刀具或刀柄预览的轮廓 |
| `tool_holder` | 刀具轮廓预览和刀具预览中的刀柄轮廓；其填充为该颜色，部分透明 |
| `tool_note` | 刀具和刀柄预览中的注释和标签 |
| `tool_dim` | 刀柄视图和侧视图的尺寸线 |
| `thumb_flute` | 刀具库缩略图的切削部分 |
| `tool_model_flute` | 3D 刀具预览的切削部分（容屑槽），按光照着色 |
| `tool_model_shank` | 3D 刀具预览的柄部，按光照着色 |
| `tool_model_holder` | 3D 刀具预览的刀柄，按光照着色 |
| `bad_ink` | 被拒绝的值或无法工作的刀具：文字和轮廓 |
| `warn_ink` | 刀具装配的警告 |
| `mount_axis` | 刀具刀体页的主轴轴线和车床沿轴向箭头 |
| `mount_radial` | 刀具刀体页的车床径向箭头 |
| `mount_tip` | 刀具刀体页的刀尖点 |
| `mount_origin` | 刀具刀体页的模型原点圆环 |
| `mount_hint` | 刀具刀体页的拾取提示文字 |
| `close_hover` | 浮动窗口关闭按钮的悬停填充 |
| `close_ink` | 悬停的关闭按钮上的叉 |

主题不设置带有含义的颜色：仿真的判定颜色（干净、残料、过切、未判定）、移动类型（进给、快速移动、下刀）、选择、边界角色，以及各页面的警告、错误和缺失文字。每种色觉模式（视图偏好设置）都有自己固定的一组颜色，并且每组都经过测试，使这些颜色对该眼睛仍可区分。含有此类键的主题文件会被拒绝，并报 "unknown token"。

## 几何（`geometry`，单位为点）

要使整个界面变大或变小，不要更改这些尺寸。请使用 **Settings > Appearance > UI scale**（75 % 至 250 %），或 Ctrl+Plus、Ctrl+Minus 和 Ctrl+0。界面缩放比例会同时改变文字、图标和间距，应用会为下次启动保留它。

| 设置项 | 改变什么 | 范围 |
|---|---|---|
| `radius_widget` | 控件和功能区单元格的圆角半径 | 0 至 12 |
| `radius_window` | 窗口的圆角半径 | 0 至 24 |
| `radius_menu` | 菜单和列表的圆角半径 | 0 至 24 |
| `item_spacing_x`, `item_spacing_y` | 项目之间的间隙 | 0 至 32 |
| `button_padding_x`, `button_padding_y` | 按钮内边距 | 0 至 32 |
| `control_height` | 输入框的最小高度 | 12 至 64 |
| `row_height` | 浏览器树行的高度 | 12 至 64 |
| `cell_h` | 功能区单元格的高度 | 24 至 96 |
| `cell_w` | 功能区单元格的最大宽度 | 24 至 96 |
| `glyph_px` | 功能区图标的边长 | 8 至 64 |
| `font_label` | 功能区图标下方的说明文字 | 6 至 32 |
| `font_label_min` | 对于单元格而言过长的功能区说明文字的最小字号。它从不大于`font_label` | 6 至 32 |
| `font_caption` | 功能区组说明文字 | 6 至 32 |
| `font_row` | 浏览器行标签 | 6 至 32 |
| `font_row_suffix` | 浏览器行后缀 | 6 至 32 |
| `ribbon_tab_h` | 功能区选项卡行的高度 | 12 至 48 |
| `ribbon_cell_top_gap` | 从选项卡行到单元格的间隙 | 0 至 24 |
| `ribbon_caption_gap` | 从单元格框到说明文字行的间隙 | 0 至 24 |
| `ribbon_caption_row_h` | 说明文字行的高度 | 12 至 48 |
| `ribbon_bottom_gap` | 说明文字行下方的间隙 | 0 至 24 |
| `tree_glyph_px` | 浏览器树图标的边长 | 8 至 64 |
| `tree_inset_x` | 浏览器树根的左缩进 | 0 至 32 |
| `tree_indent` | 浏览器树每一级的缩进 | 0 至 32 |
| `tree_eye_reserve` | 为浏览器行的可见性眼睛图标保留的宽度 | 12 至 64 |
| `tree_pad_x`, `tree_pad_y` | 浏览器标题和行的内边距 | 0 至 32 |
| `tree_suffix_gap` | 从浏览器行标签到其后缀的间隙 | 0 至 32 |
| `tree_header_boost` | 浏览器标题字体的额外大小 | 0 至 12 |
| `highlight_stroke_px` | 激活的规则线、行高亮和放置目标的线宽 | 0.5 至 8 |
| `window_margin` | 浮动窗口边缘与其内容之间的空间 | 0 至 24 |
| `status_h` | 底部状态条的高度 | 16 至 64 |
| `ribbon_tab_pad_x` | 功能区选项卡名称两侧的空间 | 2 至 32 |
| `ribbon_tab_gap` | 两个功能区选项卡之间的间隙 | 0 至 24 |
| `ribbon_tab_stroke` | 活动功能区选项卡下划线的粗细 | 1 至 8 |

功能区的按钮和组标签使用 SolidCraft 套件功能区的尺寸（#5889）。设置项`cell_h`、`cell_w`、`glyph_px`、`font_label_min`、`ribbon_cell_top_gap`、`ribbon_caption_gap`、`ribbon_caption_row_h`和`ribbon_bottom_gap`仍可从主题文件加载，但功能区不使用它们。

工序选项卡设置`op_tab_h`、`op_tab_pad_x`、`op_tab_gap`、`op_tab_bottom_gap`、`op_tab_icon_px`、`op_tab_icon_gap`、`op_tab_radius`和`font_op_tab`已不再存在（#5962）。含有它们的主题文件仍可加载。CamCraft 忽略它们，并逐个记录提示。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=zh-CN&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=zh-CN&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98)。
