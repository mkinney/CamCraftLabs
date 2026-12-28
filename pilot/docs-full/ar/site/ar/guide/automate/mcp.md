+++
title = "وكلاء الذكاء الاصطناعي (MCP)"
description = "دع وكيل ذكاء اصطناعي يقود CamCraft: الإعداد وأوضاع التشغيل والأدوات والتراجع والأمان."
weight = 2
aliases = ["guide/mcp/"]
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

يتضمن CamCraft خادم [Model Context Protocol](https://modelcontextprotocol.io) (MCP). ويستطيع وكيل ذكاء اصطناعي متصل به بناء مهمة بالطريقة نفسها التي تتبعها أنت في النافذة: استيراد نموذج، وتحديد الخامة، وإضافة الأدوات والعمليات، وتوليد مسارات الأدوات، والتحقق منها، وإخراج برنامج NC عبر المعالج اللاحق، والتراجع عما فعله. كل تغيير يجريه الوكيل ينفّذ الأمر القابل للتراجع نفسه الذي تستخدمه النافذة، ولذلك تعمل الفحوص وسجل التراجع بالطريقة ذاتها تمامًا.

## بدء تشغيل الخادم

الخادم جزء من أداة سطر الأوامر:

```
camcraft-cli mcp
```

يتخاطب بـ JSON-RPC 2.0 عبر الإدخال والإخراج القياسيين، برسالة واحدة في كل سطر (نقل MCP عبر stdio)، ولذلك لا يُطبع أي شيء آخر على stdout إطلاقًا. عادةً لا تشغّله يدويًا: يبدؤه عميل MCP بوصفه عملية فرعية ويتخاطب معه.

### أوضاع التشغيل

| الوضع | البدء | ما يقوده الوكيل |
|---|---|---|
| **بلا واجهة** | `camcraft-cli mcp` | مستند واحد يحتفظ به الخادم في الذاكرة. دون نافذة. |
| **متصل بالتطبيق المفتوح** | شغّل التطبيق بالأمر `camcraft-ui --mcp-port <port>` (أو اضبط `CAMCRAFT_MCP_PORT`)، ثم يشغّل العميل `camcraft-cli mcp --connect 127.0.0.1:<port>` | المستند في النافذة المفتوحة، مباشرةً: تشاهد الوكيل وهو يعمل، وتُضاف خطواته إلى سجل التراجع في النافذة. |

الوضع المتصل متوقف ما لم تطلبه. يستمع التطبيق على عنوان الاسترجاع (127.0.0.1) فقط، ويخدم عميلًا واحدًا في كل مرة، ويفصل افتراضيًا العميل الذي لا يرسل أي سطر كامل لمدة 300 ثانية. وتتنازل جلسة `--mcp-port` النشطة أيضًا عن مكانها بعد 30 دقيقة (أو بعد `--mcp-idle-timeout` عندما تكون أطول) إذا كان عميل آخر ينتظر الاتصال. العميل المنتظر في الطابور الذي أرسل رسالة قبل إغلاق نظيف يظل يُعد منتظرًا، لأن TCP لا يستطيع التمييز بين الإغلاق النظيف وإغلاق طرف الكتابة فقط (half-close) الذي ينتظر إجابة. المنفذ `0` يختار منفذًا حرًا.

اضبط `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` للحصول على مهلة خمول أطول. ويوفر `CAMCRAFT_MCP_IDLE_TIMEOUT` القيمة نفسها؛ وتكون الأولوية للخيار. استخدم عدد ثوانٍ صحيحًا غير سالب يتسع له عدد صحيح دون إشارة من 64-bit. القيمة `0` تعطّل انتهاء المهلة بسبب الخمول، بما في ذلك بعد المصادقة على وصلة UI، وتعطّل تنازل الجلسة بعد 30 دقيقة. متغير البيئة الفارغ يعني استخدام القيمة الافتراضية. والقيمة غير الصالحة توقف بدء التشغيل بخطأ يذكرها بالاسم. ولا تزال وصلة UI تتطلب رسالة hello صالحة خلال خمس ثوانٍ. تبقى حدود الأسطر، واقتصار الملكية على عميل واحد، والإيقاف دون تغيير. اضبط هذا الخيار في التطبيق، لا في جسر stdio. ولا يعيد الجسر الاتصال تلقائيًا عندما يغلق التطبيق اتصالًا.

<a id="setting-up-an-mcp-client"></a>

### إعداد عميل MCP

استخدم خادم **stdio محلي** في عميلك. يشغّل العميل `camcraft-cli`؛ لا تُدخل عنوان TCP الخاص بالتطبيق على أنه عنوان URL من نوع HTTP أو SSE. ويظل الوضع المتصل يستخدم CLI بوصفه جسر stdio.

دُققت هذه التعليمات مقابل الشفرة المصدرية لـ CamCraft بعد الإصدار v0.26.0 ومقابل وثائق العملاء المرتبطة. قد تتغير قوائم العملاء.

#### العثور على الملف التنفيذي المثبَّت

استخدم المسار الكامل، لا أمرًا مجردًا يعتمد على PATH الخاص بالعميل. احتفظ بالتثبيت كاملًا، بما في ذلك ملفات assets الخاصة به.

| نظام التشغيل والتثبيت | مسار CLI | مسار التطبيق للوضع المتصل |
|---|---|---|
| macOS، مع نقل التطبيق إلى `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| مثبّت Windows، المجلد الافتراضي لكل مستخدم | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| ملف zip المحمول لـ Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| حزمة DEB أو RPM لـ Linux | `/usr/lib/camcraft/camcraft-cli` (ويغلّفه أيضًا `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (ويغلّفه أيضًا `/usr/bin/camcraft`) |
| حزمة tarball لـ Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

في macOS، يؤدي اختلاف موقع التطبيق إلى تغيّر بادئة المسار. يثبّت مثبّت Windows افتراضيًا لكل مستخدم على حدة. أما وضع **all users** فيه فيقترح `%ProgramFiles%\camcraft` بدلًا من ذلك. ويمكن تغيير أي من المجلدين. استخدم المجلد الفعلي من هدف الاختصار. وسّع `%LOCALAPPDATA%` أو `%ProgramFiles%` إلى المسار الكامل قبل وضعه في مُدخل العميل؛ فهذه الاختصارات في الجدول ليست متغيرات يمكن نقلها إلى العملاء. يمكن استخراج الأرشيف المحمول في أي مكان. مع AppImage أو Flatpak أو Snap، استخدم آلية التشغيل الخاصة بتلك الحزمة؛ ولا تفترض أن ملفها التنفيذي الداخلي له مسار حزمة tarball.

تحتاج مجلدات Windows وLinux إلى `assets/posts` و`assets/machines` بجانب الملف التنفيذي. وتحتفظ بهما حزمة macOS ضمن `Contents/Resources/assets`. الروابط الرمزية إلى الملف التنفيذي المثبَّت مدعومة منذ الإصدار v0.25.0. أما **نسخة** من الملف الثنائي وحده فليست تثبيتًا: فهي لا تستطيع العثور على ملفات assets تلك. لا تنقله خارج مجلده.

تستخدم الأمثلة أدناه مسار macOS. استبدله بمسار تثبيتك قبل الاستخدام. في JSON، اسبق الشرطات المائلة العكسية في Windows بمحرف الهروب، مثل `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. وفي TOML، لا تحتاج السلسلة الحرفية مثل `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` إلى مضاعفة الشرطات المائلة العكسية. لا تضع علامات اقتباس الصدفة (shell) داخل قيمة أمر في JSON أو TOML.

#### اختر بلا واجهة أو متصلًا

| العميل | تكوين وضع بلا واجهة | تكوين الوضع المتصل |
|---|---|---|
| Claude Code | `claude mcp add` مع الوسيط الأخير `mcp`، كما هو موضح أدناه | الأمر نفسه مع `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` بصيغة JSON، `args: ["mcp"]` | المُدخل نفسه مع `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` بصيغة TOML، `args = ["mcp"]` | الجدول نفسه مع `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` بصيغة stdio JSON، `args: ["mcp"]` | المُدخل نفسه مع `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

للوضع **المتصل**، شغّل التطبيق المثبَّت أولًا. في Terminal على macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

في Linux، ضع المسار الكامل للتطبيق المثبّت بين علامتي اقتباس بالطريقة نفسها. في Windows PowerShell، استخدم عامل الاستدعاء ومسارك الفعلي، على سبيل المثال:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

أبقِ هذا التطبيق مفتوحًا. استخدم المنفذ نفسه في إعدادات العميل. افصل العملاء الآخرين المتصلين: فالتطبيق يخدم عميلًا واحدًا في كل مرة. في حالة المنفذ `0`، اقرأ المنفذ المختار من سجل التطبيق وضعه مكان `7777` فيما يلي. لا يحتاج الوضع بدون واجهة إلى التطبيق، ولا يشارك المستند المفتوح في النافذة ولا سجل التراجع الخاص به. تحتفظ كل عملية بدون واجهة بمستندها الخاص في الذاكرة. احفظ المشروع صراحةً إذا احتجت إلى الاحتفاظ بالتعديلات اللاحقة بعد إنهاء العملية.

#### Claude Code

شغّل **واحدًا** من هذين الأمرين في سطر الأوامر. الخيارات التي قبل `--` تخص Claude Code؛ والأمر ووسائطه التي بعده تخص CamCraft. يخزّن نطاق المستخدم هذا المُدخل في `~/.claude.json`، لجميع المشاريع.

بدون واجهة:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

متصل بالتطبيق:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

في Windows، استخدم الأمر نفسه مع مسار الملف التنفيذي الخاص بـ Windows بين علامتي اقتباس. لا تضع `&` قبل ذلك المسار: فالذي يشغّله هو Claude Code وليس PowerShell. للتبديل بين الوضعين، أزِل المُدخل القديم باستخدام `claude mcp remove --scope user camcraft`، ثم أضف الصيغة الأخرى. ابدأ جلسة Claude Code جديدة. استخدم `claude mcp get camcraft` أو `/mcp` لفحص حالة الاتصال وأذونات الأدوات. راجع [مرجع MCP في Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

افتح **Settings > Developer > Edit Config**. ادمج المُدخل `camcraft` في الكائن `mcpServers` الموجود؛ وأبقِ خوادمك الأخرى.

| نظام التشغيل | ملف الإعدادات |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

بدون واجهة:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

متصل بالتطبيق، بعد تشغيل مستمع التطبيق:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

احفظ، ثم أغلق Claude Desktop تمامًا، ثم أعد فتحه. تحقّق من وجود أدوات CamCraft في **Connectors**. لا يحتاج CamCraft نفسه إلى Node.js ولا إلى غلاف `npx`. راجع [دليل إعداد الخادم المحلي](https://modelcontextprotocol.io/docs/develop/connect-local-servers) الرسمي.

#### Codex

ادمج جدولًا **واحدًا** في `~/.codex/config.toml` (أو في ملف الإعدادات الموجود تحت `CODEX_HOME` المخصّص لديك). لا تعرّف الجدول نفسه مرتين. يمكن أيضًا أن يحتوي `.codex/config.toml` الخاص بمشروع موثوق على هذا المُدخل.

بدون واجهة:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

متصل بالتطبيق:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

ابدأ جلسة Codex جديدة. يعرض `codex mcp list` الخوادم المسجّلة؛ استخدم `/mcp` في عميل الطرفية لفحص الأدوات المتاحة. راجع [مرجع MCP في Codex](https://developers.openai.com/codex/mcp).

#### Cursor

استخدم `.cursor/mcp.json` في المشروع، أو `~/.cursor/mcp.json` لجميع المشاريع على هذا الحاسوب. ادمج الخادم في الكائن الموجود. هذه إعدادات محلية للمحرر وسطر الأوامر (CLI)، وليست إعدادًا لوكيل Cloud Agent مستضاف.

بدون واجهة:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

متصل بالتطبيق:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

احفظ الملف. افحص الخادم في إعدادات MCP في Cursor، ثم فعّله وأعد توصيله إذا لزم الأمر. أبقِ الموافقة على استخدام الأدوات مفعّلة أثناء الفحص الأول. راجع [مرجع MCP في Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### تشخيص مشكلات الاتصال

| العَرَض | الفحص والإجراء |
|---|---|
| تعذّر العثور على الملف التنفيذي، أو ظهر `ENOENT`، أو فشل بدء العملية | تحقّق من المسار الكامل من بيئة العميل. أبقِ المسافات داخل سلسلة أمر واحدة. استخدم `camcraft-cli.exe` في Windows. يمكن أن يختلف PATH في الطرفية عن PATH في عميل سطح المكتب. |
| `no posts folder found` أو `no machines folder found` | استعد الحزمة الكاملة. استخدم ملفها التنفيذي المثبّت أو رابطًا رمزيًا، لا ملفًا ثنائيًا منسوخًا. نجاح عرض قائمة الأدوات وحده لا يثبت وجود ملفات المعالج اللاحق. |
| يُبلغ `camcraft-cli: mcp --connect ...` عن رفض الاتصال | شغّل التطبيق أولًا مع `--mcp-port 7777`. طابِق المنفذ. لا تضبط الاتصال على HTTP/SSE. |
| العميل المتصل بالتطبيق ينتظر أو ينقطع اتصاله | افصل العميل الآخر. أعد الاتصال بعد انتهاء مهلة الخمول البالغة خمس دقائق. افحص سجل التطبيق وسجل MCP لدى العميل. |
| لا تظهر أي أدوات بعد تعديل الإعدادات | تحقّق من صياغة JSON/TOML، وأعد تشغيل العميل أو أعد توصيله، وافحص حالة الخادم فيه وأذوناته. |
| أداة ترفض مسار ملف | اقرأ السبب المذكور في رسالة الرفض. استخدم مسارًا مطلقًا على الحاسوب الذي يشغّل الخادم. تحقّق من صلاحية الوصول ومن قيود الأداة. في التطبيق المفتوح، يرفض `open_project` و`new_document` استبدال المستند المفتوح؛ استخدم File > Open أو File > New في التطبيق. لا تُضعف أي رفض لجعل اختبار ينجح. |

## ما يمكن للوكيل فعله

التسلسل المعتاد هو `import_model` ثم `set_stock` ثم `add_tool` ثم `add_operation` ثم `generate` ثم `verify` ثم `post`. يذكر ردّ الخادم على الرسالة الأولى للعميل ذلك، ويُرجع `get_job` المستند كاملًا في أي وقت. قائمة الأدوات الحالية المعتمدة هي ما يُرجعه استدعاء `tools/list` من العميل أيًّا كان؛ والمجموعات أدناه هي الأدوات في `main` الحالي.

| المجال | الأدوات |
|---|---|
| المستند والسجل | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| المساعدة | `list_tips` |
| النماذج ومجموعات النماذج والأشكال الهندسية المشتركة | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| مقاطع DXF وSVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| نص النقش | `insert_text` |
| العمليات السريعة (أشكال بحسب كل بُعد من أبعادها) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| نص بخط محيط الحروف (أشكال مغلقة) | `insert_outline_text` |
| مرات تثبيت الشغلة ونقاط صفر الشغلة | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| تجهيزات التثبيت وتثبيت الشغلة | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| الأدوات وحوامل الأدوات | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| المادة وبيانات القطع | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| ورقة الإعداد | `export_setup_sheet_pdf` |
| مهمة المحاكاة | `export_sim_job` |
| جسم الأداة وأرقام الأدوات | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| مكوّنات الأداة وكل تجميع لها | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| العمليات | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| مجلدات الأنماط | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| نمط الثقوب من الأرقام (بلا نموذج) | `add_hole_pattern` |
| ترتيب القطع على اللوح (تخطيط بلا حالة محفوظة) | `nest_sheet` |
| إدخال ثقب محدد واحد في قائمة ثقوب أو إخراجه منها | `add_picked_hole`, `remove_picked_hole` |
| ضبط المستوى المائل (3+2) لعملية مستوية من وجه مسطح محدد واحد | `set_tilt_from_face` |
| تحديد الأشكال الهندسية | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| التوليد والتحقق والمعالجة اللاحقة | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| فحص Agie الاسمي | `create_agie_inspection`, `export_agie_inspection` |
| استيراد قياسات المجسّ | `import_probe_results` |

لا تعمل أدوات علامات تبويب المستندات إلا في نافذة تطبيق مفتوحة متصل بها. يُرجع `list_documents` معرّفات ثابتة ويحدد علامة التبويب النشطة. يرفض `activate_document` و`close_document` العمل أثناء تشغيل المعالج اللاحق أو أثناء إيقافه. تتعامل أدوات MCP الأخرى مع علامة التبويب النشطة؛ ولا يُبلَّغ الوكيل بالتبديل بين علامات التبويب في الواجهة الرسومية. ينتظر العمل المركون حتى تصبح علامة تبويبه نشطة من جديد.

الشكل الهندسي المشترك قائمة تحديدات مسمّاة ستتمكن العمليات من مشاركتها؛ ولا يمكن للعمليات الارتباط بها بعد. يأخذ `create_shared_geometry` المعامل `picks` (معرّفات `list_features` على نماذج القطعة أو مقاطع DXF؛ وتُحذف التكرارات المتطابقة) وتسمية اختيارية، ويمنح الشكل الهندسي مفتاحًا ثابتًا `GeometryN`. تأخذ أداتا إعادة التسمية والحذف المفتاح أو التسمية. تحافظ إعادة التسمية على المفتاح والتحديدات؛ ولا يمسّ الحذف أي نموذج، ويعيد التراجع تحديداته. كل تغيير خطوة تراجع واحدة، ويُرفض التحديد غير الصالح أو التسمية الفارغة أو المستخدمة من قبل أو الاسم غير المعروف برسالة تسمّي المرفوض، دون أي تغيير. `list_shared_geometries` للقراءة فقط. تُحفظ الأشكال الهندسية المشتركة في ملف المشروع؛ والمشروع الذي يحتوي على أحدها لا يمكن فتحه بإصدار بناء أقدم.

يُرجع `list_tips` نصائح المساعدة على شكل بيانات. وهو للقراءة فقط ولا يغيّر المستند ولا سجل التراجع. النصائح الأربع نفسها موجودة في **Help > Tips** في النافذة، ويمكن لصفحة البدء أن تعرض نصيحة واحدة أسفل الإجراءات المعتادة. تُخفى نصيحة صفحة البدء أثناء تشغيل توليد أو استيراد أو عمل للذكاء الاصطناعي أو حساب مسبق للخامة. يُحفظ خيار **Don't show again** في التفضيلات الخاصة بكل مستخدم، وتبقى **Help > Tips** متاحة ويمكنها استعادة نصيحة صفحة البدء. يفتح **Show me** صفحة الدليل الخاصة بالنصيحة.

ينشئ `finish_setup_guide` تثبيت شغلة جديدًا باستدعاء واحد. يمنح المعامل الاختياري `builtin` أو `path` تثبيت الشغلة ماكينة خاصة به، ويمنحه المعامل الاختياري `post` (اسم معالج لاحق مدمج من `list_posts`) معالجًا لاحقًا خاصًا به؛ وعند إغفال `post` يتبع المعالج اللاحق للمستند. الاستدعاء الذي يضبط معالجًا لاحقًا يطلب الإذن أولًا، كأي تغيير للمعالج اللاحق.

يُرجع `list_operation_types` معاملات كل نوع من العمليات وأنواعها وقيمها الافتراضية؛ ويُرجع `list_tool_catalog` و`list_holder_library` الأدوات وحوامل الأدوات المدمجة التي يمكن للوكيل إضافتها. يأخذ `list_tool_catalog` مرشّحًا: `kind` (على سبيل المثال `"drill"`)، ونطاق `min_diameter` / `max_diameter` بوحدة mm، و`query` (نص في الاسم)، و`compact: true` للحصول على صفوف قصيرة. الكتالوج الكامل أطول من الحد الأقصى للرد في لوحة محادثة الذكاء الاصطناعي.

يردّ `import_model` بالحقل `source`، أي `path` و`sha256` للملف الذي يرتبط به النموذج، عند الاستيراد الأول وعند التحديث. ويقبل ملفات SolidCraft من نوع `.sc` و`.solidcraft`. يعطي التحديث أيضًا `changes`، ويجعل عمليات النموذج متقادمة، ولا يولّد ولا يشغّل المعالجة اللاحقة. ينتمي `set_model_link` إلى مجموعة الأدوات الأساسية التي ترسلها لوحة AI Chat إلى نموذج محلي.

يدير `turn_part` كل قطعة في تثبيت الشغلة كما تفعل صفوف التدوير في صفحة Setups. المعامل `deg` ثلاث زوايا حول X وY وZ: تدور القطع **إلى** تلك الزوايا انطلاقًا من وضعها كما نُمذجت، أو **بمقدار** تلك الزوايا من موضعها الحالي عند استخدام `by: true`. يُبقي `pivot` نقطة القطعة الواقعة على أصل WCS في مكانها (`wcs_origin`، وهو الافتراضي) أو يُبقي مركز حدود القطع في مكانه (`part_centre`). يسمّي `setup` تثبيت الشغلة؛ وبدونه يُستخدم تثبيت الشغلة النشط. الاستدعاء خطوة تراجع واحدة. ويُرفض برسالة تسمّي السبب في حالة تثبيت شغلة غير معروف، أو `deg` لا يتكوّن من ثلاثة أرقام، أو نقطة ارتكاز للدوران غير هذين الخيارين، أو تثبيت شغلة بلا قطعة، أو تدوير لا يغيّر شيئًا.

يأخذ `add_operation` و`edit_operation` المعامل `rest.source` بأيٍّ من الكلمتين اللتين يسردهما `list_operation_types`، وهما `entered_tool` أو `previous_operations`. أما المفتاح الذي لا تتضمنه مجموعة rest، مثل `rest.previous_tool`، فلا يزال يُرفض مع ذكر اسمه في الرسالة.

في عملية `Drill`، يمثل `top_z` المستوى R لدورات التثقيب (حيث تتوقف الحركة الانتقالية السريعة وتبدأ الحركة بمعدل التغذية، وليس فوهة الثقب). تضبط عملية `Drill` الجديدة القيمة الافتراضية لـ `top_z` على 2 mm فوق أعلى النموذج (أو 2 mm فوق أعلى الخامة في حالة `add_hole_pattern`). ضبط `top_z` على أعلى الثقب لا يمنع التوليد والمعالجة اللاحقة، وتظهر معه الملاحظة `R plane on hole top:`.

في عملية `Contour`، يأخذ `add_operation` و`edit_operation` المعامل الاختياري `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`، والقيم الافتراضية `0.25` و`1` و`0`) والمعامل `finish_feed` (قيمة موجبة بوحدة mm/min). تمرير `"finish": {}` يفعّل تسلسل التشطيب بقيمه الافتراضية، و`"finish": null` يزيله، و`"finish_feed": null` يمسح تجاوز معدل التغذية بحيث ترث أشواط التشطيب والأشواط الصفرية القيمة `feed`، وإغفال أي من المفتاحين يُبقي قيمته الحالية.

يأخذ `add_accessory` المعامل `preset` لفك لين، وهو أحد المقاسات القياسية التسعة (راجع [تثبيت الشغلة](@/guide/set-up/workholding.md)). يأخذ `add_accessory` و`set_accessory` المعاملات `bolt_centres` و`screw` و`material` لفك لين؛ وتمسح القيمة `null` مراكز البراغي أو البرغي. يُرفض مع ذكر الاسم في الرسالة كلٌّ من: الإعداد المسبق غير المعروف، واستخدام `preset` مع نوع آخر من الملحقات، والمادة غير المعروفة.

### مرجع الأدوات وموجّه النموذج المحلي

يطبع `camcraft-cli mcp reference` جدول Markdown يضم كل أداة، مع وسائطها ووصفها الكامل. وهو يقرأ الجدول نفسه الذي يقرؤه `tools/list`، لذا لا يصبح قديمًا أبدًا. ويطبع `camcraft-cli mcp prompt` موجِّهًا مختصرًا لنموذج محلي (مثلًا عبر Ollama أو LM Studio أو `llama-server`): قواعد العمل، ثم سطر واحد لكل أداة. يرسل الإعداد المسبق Local Prompt-JSON في لوحة AI Chat القواعد نفسها.

### المحاذاة ونقاط الأصل

تأخذ `align_part_cylinder` قيمة `pick` لجدار أسطواني من `list_features`. اختر `target: "x"` أو `"y"` أو `"z"` (الافتراضي Z). تعكس `flip` الاختيارية اتجاه المحور، وتدير `angle_deg` القطعة بعد محاذاتها حوله. يغيّر هذا محاذاة القطعة، لا WCS.

تحافظ `place_setup_origin` على دوران WCS. اضبط `source` على `model_box` أو `stock_box`، مع `point: "corner"` أو `"centre"`. استخدم `source: "vertex"` مع `pick` لرأس (vertex) لوضعها على ميزة. تقبل الأداتان كلتاهما `setup` مسمّى؛ وعند حذفه يُستخدم الإعداد النشط. كل تغيير هو خطوة تراجع واحدة.

### خيارات المعالج اللاحق

تقرأ `get_post_options {}` خيارات المستند. مرّر `setup` لقراءة الخيارات الفعلية لإعداد مسمّى وحالة `follows_document` الخاصة به. تستخدم `set_post_options` الهدف الصريح نفسه: من دون `setup` يتغير المستند، حتى عندما يكون إعداد آخر نشطًا. تحتفظ الحقول المحذوفة بقيمها الحالية.

على سبيل المثال، تمنح `set_post_options {"setup":"Finish","per_op":true}` الإعداد Finish خياراته الخاصة. وتعيده `set_post_options {"setup":"Finish","follow":true}` إلى اتباع المستند. لا تجمع `follow: true` مع حقول الخيارات. تشمل الخيارات `skip_stops` و`per_op` و`threading` (`g32` أو `g76`) و`end_units` (`leave` أو `inch` أو `mm`) و`smoothing` و`between_setups` و`explain`. اقرأ `tools/list` لمعرفة القيم المقبولة.

تُبلغ `detect_holes` في حقلها `skipped` عن الثقوب التي لا تنشئ لها عمليات: اقرأه قبل أن تفترض أن كل ثقب أصبح عملية. عملية توسيع الثقوب (Bore) المرفوضة لا تُستبدل بصمت بعملية ثقب (Drill). مع `model`، يكون لكل ثقب `floor`: `through` أو `confirmed` أو `unresolved` (مخرج في الهواء، لا قاع).

### محاكاة NC خارجية

تتوفر `simulate_gcode` عبر MCP في وضع بلا واجهة (headless) من خلال stdio المحلي. قدّم ملفًا عاديًا محليًا موثوقًا بترميز UTF-8 ضمن دليل عمل الخادم. فحص المسار عُرف متّبع مع المُدخلات الموثوقة، إذ يمكن أن يتغير مدخل الدليل بين الفحص والفتح. الملفات محدودة بحجم 16 MiB وبميزانية للمحلّل قدرها 100,000 حركة. تُحتسب الدورات الجاهزة بحسب توسيعها المقدَّر قبل تشغيلها. مرّر `path` وقيمة `initial_position_mm` الفعلية على شكل `[X, Y, Z]` في إطار الشغلة الخاص بأول حركة. استخدم `tool_map` لربط رقم أداة في البرنامج بأداة في المستند، مثلًا `{"7":"EM-0400-2FL"}`. تستخدم أرقام T الأخرى أرقام أدوات المستند. مرّر `setup` لتحديد إعداد مسمّى أو احذفه لاستخدام الإعداد النشط. القيمة الافتراضية لـ `dialect` هي `rs274`. راجع `tools/list` لمعرفة لهجات G-code بمعيار ISO المدعومة للتفريز. صيغة PICOMAX Klartext خارج نطاق هذه الأداة.

تتضمن الاستجابة أعداد المقاطع والحركات، والخامة المأخوذة كعيّنات، والانحراف عندما يكون للإعداد هدف. تحمل النتائج أرقام أسطر المصدر عند توفرها. تصف المشكلات والملاحظات على مستوى البرنامج كله الفحوص التي ليس لها سطر مصدر أو التي تعذّر إجراؤها. يُحكم على تجهيزات التثبيت وفق شبكاتها المغلقة، كما في `verify`، لذا يمكن للأداة أن تمر عبر الفجوة في الملزمة. تجهيزة التثبيت التي ليست لها شبكة مغلقة يُحكم عليها وفق صندوقها المحيط. لا يمس التقرير المستند ولا عملياته المولَّدة.

### نصوص المعالج اللاحق البرمجية

تسرد `list_posts {}` المعالجات اللاحقة المدمجة وملفات `.cps` الخاصة بالمستخدم. يعطي كل صف أنواع الماكينات المدعومة ووحدات البرنامج وامتداد الملف والخيارات المعلنة. تحدد `select_post {"post":"Haas"}` المعالج اللاحق للمستند في خطوة تراجع واحدة. مرّر مسار ملف `.cps` لنص برمجي مخصص، أو `null` للمعالج الافتراضي.

تشغّل `preview_post` نصًا برمجيًا وتعيد نص البرنامج دون كتابة ملف. مرّر `source` أو `path`، ومعه `sample` (`Facing` أو `Contour` أو `Pocket` أو `Drilling`). احذف `sample` لاستخدام عمليات المستند والماكينات المركَّبة لها. مرّر `machine` مع العيّنة فقط. عند وقوع خطأ في النص البرمجي تعاد `ok: false` وسطر الخطأ، والعدّ يبدأ من واحد. تعطي `findings` التحذيرات بصيغة نتائج `verify`.

عندما ترفض بوابة البرنامج أو تحذيرٌ `post` أو `preview_post`، تحتفظ الإجابة بنصها وتضيف محتوى منظّمًا: `reason` (النص نفسه) و`findings`، بصيغة نتائج `verify`. وأمر `post` الذي كتب الملف يسرد تحذيراته الخاصة في `findings`.

تحفظ `save_post_script {"file":"my-post","source":"..."}` ضمن `CAMCRAFT_POSTS`، أو ضمن `camcraft/posts` في مجلد بيانات المستخدم. أعطِ اسم ملف بسيطًا. استخدم `"overwrite": true` لاستبدال ملف موجود. يطلب التطبيق قيد التشغيل التأكيد قبل حفظ معالج لاحق أو تحديده. شغّل الخادم بلا واجهة (`camcraft-cli mcp`) مع `--allow-post-save` لتمكين الحفظ.

تشغّل `get_readback {}` المعالج اللاحق المركَّب في المستند دون كتابة ملف. ويمكنها فحص برنامج واحد من المعالج اللاحق المدمج Heidenhain Klartext في إطار مدعوم. يعطي التقرير الاستشاري `verdict` و`blocks_post` و`findings` وعدد النتائج المحذوفة (`more`). تعطي كل نتيجة قاعدة ودرجة خطورة وسطر البرنامج أو `null` ورسالة. في حالة المُخرَج غير المدعوم يكون الحكم `not-checked` ويذكر التقرير السبب. إذا رفض المعالج اللاحق البرنامج، تعيد الأداة ذلك الرفض. تتضمن استجابة `post` تقرير `readback` للبرنامج الذي كتبته، بما في ذلك عند استخدام معالج لاحق بديل.

<a id="agie-nominal-inspection"></a>

### فحص Agie الاسمي

ركّب قالب Classic 2S على الإعداد النشط. ضع ملف DXF على السطح العلوي لصندوق مرجعي 10 mm، واضبط أصل محور Z للشغلة عند سطحه العلوي. استخدم `list_features` لتحديد السلسلة المغلقة. مرّر إلى `create_agie_inspection` معرّفها واسم الرسم الهندسي واسم العملية وأداة السلك 0.25 mm ومركز الثقب 3 mm. إحداثيات البدء هي إحداثيات XY العامة بالمليمترات. ليس للعملية شرط تشغيل، ويمكن حفظها وإعادة فتحها.

استدعِ `export_agie_inspection` مع اسم العملية المحفوظة ودليل جديد. يوفّر الجزء الأخير من اسم الدليل الاسم الأساسي لملف DOS بأحرف كبيرة. المكافئ في CLI هو `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. يوجد نموذج الإنشاء في تطبيق سطح المكتب تحت **Setup → Post → Agie nominal inspection**. حدد العملية المحفوظة لاستخدام **Export Agie inspection setup**.

استورد هندسة ISO وأبقِ ملف SBR الخاص بها بجانب SBL أثناء استيراد النص البرمجي. أنشئ قطعة جديدة وتأكد من أن عدد خطوات العمل صفر. طول هذه القطعة في نظام Agie نفسه وعرضها يساويان صفرًا لأن أبعاد XY الفعلية للخامة غير معروفة. يستخدم الكنتور مرجع صفر الشغلة في المشروع. يبقى موضع Z الفعلي للخامة، وكذلك مشوار المحاور الذي لم تُذكر له حدود للماكينة، دون تحقق. تختار مهمة العمل (work) في Agie القيمة الافتراضية لوحدة التحكم لمسار الدخول أو الخروج المتعامد (lead). ويبقى تثبيت الشغلة ومسارا الدخول والخروج الفعليان وإعدادات القطع بالتفريغ الكهربائي السارية دون تحقق.

على Classic 2S غير المتصل، يُبلغ الفحص الرسمي لمهمة العمل (work) في Agie عن تقنية غير معرَّفة (`Technologie: te definiëren`). ويُبلغ فحص القطعة كاملةً أيضًا عن أن أبعادها صغيرة جدًا (`Dimensions X, Y, Z: Waarde te laag`)، لأن قطعة التفتيش تسجّل صفرًا لطولها وعرضها غير المعروفين.

### مهمة المحاكاة

تكتب `export_sim_job` مهمة المحاكاة لإعداد واحد في `directory` جديد أو فارغ؛ ويلزم `setup` عندما يحتوي المشروع على أكثر من إعداد. وهو التصدير نفسه الذي يجريه [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job)، حيث تجد قائمة الملفات وحالات الرفض. ولا يغيّر أي مستند.

### مكتبات الأدوات وجداول أدوات الماكينة

تقبل `import_tool_library` و`export_tool_library` ملفات `.camtools` الأصلية، وكذلك جداول أدوات Tormach PathPilot بصيغة `.csv` ومكتبات Hurco WinMax بصيغة `.TCM`. مرّر `format` الاختياري (`"auto"` أو `"camtools"` أو `"pathpilot"` أو `"hurco"`) و`units` (`"mm"` أو `"inch"`، والافتراضي لجداول وحدات التحكم هو وحدات المستند). يرفض تصدير Hurco `.TCM` الأداة التي لا يذكر حامل الأداة الخاص بها طول القياس (gauge length) (مقطع مرسوم، أو جسم مستورد، أو تكديس مكوّنات): صدّر هذه الأداة إلى `.camtools`. راجع [الأدوات ومكتبات الأدوات](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) لمعرفة تقابل الحقول وحالات الرفض.

### مكوّنات الأداة وكل تجميع لها

يمكن بناء أداة ذات لقم قابلة للتبديل من مكوّنات: حامل أو مهايئ، وجسم قاطع بمقاعد للقم، ولقمة قطع. تسرد `list_tool_components` المكوّنات المدمجة ومكتبة مكوّناتك ومكوّنات المستند. ومع `compatible_with` تُبقي فقط المكوّنات التي تحقق التوافق مع مكوّن معيّن، مثلًا أجسام القواطع التي تقبل لقمة معينة. تكدّس `set_tool_assembly` مكوّنات المستند على أداة، ويُستمد قطر الأداة ونصف قطر الزاوية وجسم الحامل من هذا التكديس. وتعيد `get_tool_assembly` قراءة التكديس. تحرّر `upsert_tool_component` مكوّنًا مشتركًا، فتتغير كل أداة مبنية منه في خطوة التراجع نفسها. تمنح `set_tool_component_mesh` المكوّن جسمه من ملف STEP أو STL أو OBJ، ويوضع وفق إطار تركيبه، مثلما يوضع عمود الدوران أو جسم المخرطة. تحرّر `edit_user_holder` حاملًا بحسب شكله (الاستدقاق والمربط والتجويف وطول القياس (gauge length) والمقدمة وأكبر قطر)، كما يفعل نموذج الحامل، في خطوة تراجع واحدة. تنقل `sync_tool_component` نسخة المكتبة من مكوّن إلى المستند. تغيّر `save_library_component` و`delete_library_component` ملف مكتبة مكوّناتك. وهي تعديلات على الملف ولا يمكن التراجع عنها. المكوّنات المدمجة للقراءة فقط.

### التوليد في الخلفية والإلغاء

في وضع **Headless** ‏(`camcraft-cli mcp`)، تعمل `generate` على خيط عامل في الخلفية (عملية واحدة في كل مرة بترتيب البرنامج عند استدعاء `generate {}` دون تسمية، مع تخطي العمليات المحدَّثة بالفعل أو التي أُزيلت قبل أن يحين دورها). أما الوضع المتصل (`--connect`) فيبقى متزامنًا.

العملية المرفوضة لا توقف `generate` دون تسمية: تظل كل عملية لاحقة تُولَّد، وكل توليد خطوة حقيقية يمكن التراجع عنها، كما في التطبيق. ثم يجيب الاستدعاء بخطأ يذكر اسم كل عملية مرفوضة، في سطر لكل منها بترتيب البرنامج، وسطر أخير `generated: A, B` بالعمليات التي ولّدها فعلًا. أما `generate` مع التسمية فتعيد توليد العمليات التي تسمّيها، مهما كانت حالتها. وتعمل `cam.generate()` في النص البرمجي بالطريقة نفسها. لإعادة بناء كل العمليات، محدَّثة كانت أم لا، راجع [Regenerate all](@/guide/automate/mcp-regenerate-all.md).

أثناء تشغيل عامل `generate` في وضع بلا واجهة:

- تُجاب الاستدعاءات الأخرى فورًا على خيط الجلسة، لذا يمكن أن تصل ردود JSON-RPC بترتيب يخالف ترتيب الطلبات (وتُطابَق بواسطة `id`).
- تقرأ `get_job` المستند الحي فورًا وتُبلغ عن الحالة الراهنة للعملية (`"never"` أو `"stale"`) إلى أن ينتهي العامل ويُثبِّت المسار (`"ok"`).
- تجيب `save_project` فورًا وتكتب المستند بحالته الراهنة دون مسارات الأدوات التي لم تُثبَّت بعد (ولا تزال قواعد `overwrite` المعتادة للملفات المخصصة للقراءة فقط والملفات القديمة سارية).
- يُرفض أمر `generate` ثانٍ ما دام هناك خيط عامل نشط، ويشمل ذلك الفترة التي لا يزال فيها خيط عامل أُلغي في طور التوقف (`generate: another generate is running (<name>) - wait for its worker to finish`).
- يُرفض `open_project` و`new_document` أثناء عمل الخيط العامل (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- يُسمح بتعديل العملية المستهدفة أو التراجع فيها أثناء عمل خيطها العامل، لكن عند انتهاء الخيط العامل يتحقق CamCraft من أن العملية والمسار المخزّن مؤقتًا لا يزالان مطابقين لما جُهّز للتوليد؛ فإذا تغيّرا تُهمل النتيجة ويرد `generate` بخطأ (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- حذف العملية المستهدفة أثناء عمل خيطها العامل (عبر `delete_operation`، أو عبر `undo` يتراجع عن إضافتها، أو بتغيير اسمها) يوقف التوليد. يرد أولًا الاستدعاء الذي أزالها. ثم يرد `generate` فورًا بخطأ (`generate: <name> - stopped: the operation was deleted or renamed while it generated`)، مع سطر `not generated: A, B` للعمليات المنتظرة في الطابور التي يتركها. يُلغى الخيط العامل كما هو موضح أدناه، ويُخلي خانته عندما يصل إلى نقطة الإلغاء التالية.
- إرسال إشعار JSON-RPC `notifications/cancelled` مع `{ "requestId": <id> }` يلغي أمر `generate` المطابق في الوضع دون واجهة: تُمسح العمليات المتبقية في الطابور، ولا يُرسل أي رد على الإشعار ولا على معرّف الطلب الملغى، وتُهمل أي نتيجة قيد التنفيذ دون المساس بالمستند أو بسجل التراجع. تتحقق المولّدات التي تدعم ذلك من طلب الإلغاء بصورة تعاونية لتتوقف مبكرًا وتُخلي خانة الخيط العامل: سلّم مستويات الجيب ثلاثي الأبعاد (3D Pocket) وحلقات خط المنسوب عند كل مستوى Z، وعائلة المسح النقطي (Parallel وScallop وBlend وSwarf) عند سطرها التالي، والتشكيل الانتقالي Morph عند مستواه التالي، وأشواط Pencil وCorner عند الحافة أو المقطع التالي، وفحص ساق الأداة وحامل الأداة في أداة التحقق عند كل ارتفاع قطع، وعند حدود البداية وما بعد تشغيل rest في مهمة التوليد. لا يُرجع المولّد الملغى أي مسارات أدوات. أما الأشواط الأخرى فتُكمل خطوتها الحالية قبل إخلاء الخانة، لذلك قد يُرفض أمر `generate` ثانٍ لبعض الوقت. عند نهاية ملف الإدخال القياسي (EOF)، ينتظر الخادم أن ينتهي الخيط العامل النشط غير الملغى ويكتب رده قبل أن يخرج.

### تعشيش القطع على اللوح

يوزّع `nest_sheet` القطع ثنائية الأبعاد (2D) على ألواح مستطيلة، ويرد بالمخطط في صورة اقتراح لا يحفظ أي حالة: مواضع القطع في كل لوح، والأعداد ونسبة الاستغلال، والقطع التي لم توضع مع السبب الذي يذكره الحلّال. يذكر كل موضع `tx` و`ty` و`angle_deg` و`mirrored`. طبّقها بهذا الترتيب: اعكس إشارة الإحداثي X (من `x` إلى `-x`) عندما يكون `mirrored` مضبوطًا، ثم أدر عكس اتجاه عقارب الساعة حول أصل إحداثيات القطعة بمقدار `angle_deg`، ثم انقل بمقدار `tx` و`ty`. في القطعة المعكوسة عند 90 أو 270 درجة، يؤدي أي ترتيب مختلف إلى موضع مختلف.

## مثال على جلسة

كل استدعاء هو `tools/call`؛ والردود أدناه مختصرة.

1. `import_model { "path": "bracket.step" }` - يُضاف النموذج إلى المستند.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - الخامة للإعداد النشط. يحتفظ الصندوق أو الأسطوانة بموضع خامة الإعداد التي على شكل صندوق أو أسطوانة (مثلًا بعد `fit_stock`)؛ مرّر `origin` ([x, y, z]، mm) لتحديد موضعها. الإعداد الذي ليست له خامة بعد، أو الذي خامته من نموذج، يبدأ عند الأصل. الخامة المأخوذة من نموذج تستقر على نموذجها وترفض `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - تنضم الأداة إلى المستند.
4. `list_operation_types {}`، ثم `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - عملية مهيأة بالقيم الافتراضية لنوعها. لم تُولَّد بعد.
5. `generate {}` - مسارات الأدوات لكل عملية غير محدّثة.
6. `verify {}` - نتائج الفحص لكل عملية وبوابة المعالجة اللاحقة على مستوى البرنامج؛ ولا تكون قيمة `"ok"` صحيحة (true) إلا عندما يكون من الممكن كتابة البرنامج بالمعالج اللاحق.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - أسماء الملفات المكتوبة، أو أسباب الرفض.
8. `undo {}` - يتراجع عن آخر تغيير إذا لم تكن النتيجة ما أردته.

## لوحة AI Chat

تحتوي النافذة على لوحة قابلة للإرساء للتحدث إلى نموذج ذكاء اصطناعي دون مغادرة التطبيق. افتحها من **View > Panels > AI Chat**؛ وتُفتح بجانب Properties. وهي تستدعي أدوات MCP نفسها التي يستدعيها وكيل خارجي، لذا فكل تعديل هو أمر يمكن التراجع عنه ويخضع للفحوص نفسها.

ما توفره اللوحة:

- **Provider** و**Model**. المزوّدون هم Anthropic (Cloud) وOpenAI (ChatGPT models) وGemini (Cloud) وOffline local (Ollama) وLocal Prompt-JSON وLocal Q&A (Read-Only). يعرض **Choose model** نماذج المزوّد. وتبيّن الأسطر التي تحته مكان تشغيل المزوّد وما يستطيع النموذج فعله.
- يرفض **Offline only** أي إعداد مسبق سحابي قبل إرسال أي شيء.
- يرسل **Attach selection** التحديد الحالي مع الموجّه. ويكون معطّلًا حتى تضع علامة عليه. أما **Attach screenshot** فغير متاح: إذ تذكر اللوحة أن التقاط صورة لمنفذ العرض غير متوفر.
- مربع **Prompt** مع **Send** و**Cancel**. تظهر كل أداة يستدعيها النموذج في صورة بطاقة تبيّن حالتها.
- النموذج الذي لديه أدوات يشغّل معظمها مباشرة، لكنه يطلب الإذن أولًا لأي أداة تنفّذ المعالجة اللاحقة، أو تحذف شيئًا (كل أداة `delete_`)، أو تستبدل المستند، أو تقرأ ملفًا أو تكتبه (أي استدعاء فيه `path` أو `output`)، أو تغيّر الماكينة أو المعالج اللاحق أو المحور المتأرجح (trunnion) أو مهمة اللوح أو وضع القطعة في عمود الدوران أو تصنيف تثبيت الشغلة. أمثلة: **post** و**open_project** و**save_project** و**import_model** و**import_tool_library** و**export_tool_library** و**load_machine**. النموذج المحلي الذي ليست لديه أدوات، و**Local Prompt-JSON**، يطلبان الإذن قبل كل أداة تغيّر المستند. أما **Local Q&A (Read-Only)** فلا يشغّل أي أداة ويعرض شريط تنبيه. يعرض طلب الإذن **Confirmation required** والأداة ومعاملاتها، مع **Allow** و**Deny**. ويُبلغ Deny النموذج بأن المستخدم رفض.
- يلغي **Undo Turn** كل تغييرات دور واحد من المحادثة بنقرة واحدة. ويتعطّل، ويرفض التنفيذ، بمجرد أن تُجري تعديلًا لاحقًا بيدك.

تتصل اللوحة الأصلية في تطبيق سطح المكتب بالمزوّدين السحابيين وبـ Ollama المحلي. تؤخذ المفاتيح من متغيرات البيئة أولًا، أو من سلسلة مفاتيح نظام التشغيل عبر **Set API key...** في اللوحة. تستخدم كل الإعدادات المسبقة المحلية في اللوحة Ollama، وليس في اللوحة حقل لعنوان نقطة النهاية. راجع [استخدام الذكاء الاصطناعي مع CamCraft](@/guide/automate/ai.md) لمعرفة إعداد المزوّد، والعملاء الخارجيين، والحدود الحالية، وأربع مهام CAM محلولة.

## التراجع والإعادة

كل أداة تُحدث تغييرًا تمثّل خطوة تراجع واحدة، ويتنقل `undo` / `redo` في السجل نفسه الذي يتنقل فيه Ctrl+Z / Ctrl+Y. في الوضع المتصل يكون ذلك سجل النافذة المفتوحة، لذا يمكنك التراجع يدويًا عن خطوة نفّذها الوكيل، ويمكن للوكيل التراجع عن خطوتك.

## حالات الرفض

الأداة التي لا تستطيع تنفيذ المطلوب منها ترد بخطأ يذكر اسم الأداة والسبب، مثل `edit_operation: ...`، ويبقى المستند دون تغيير. الوسيط الذي لا تعرفه الأداة يُرفض ولا يُتجاهل، لذا لا يُفهم الخطأ الإملائي أبدًا على أنه "done" (تم). تنطبق الأسباب نفسها التي تعرضها النافذة: راجع [قراءة رسالة الرفض](@/guide/reference/refusals.md). يُلتقط أي خلل داخلي غير متوقع ويُبلَّغ عنه في صورة رفض؛ ولا ينهي الجلسة.

يُرفض `save_project` فوق آخر ملف فُتح أو حُفظ عندما يكون ذلك الملف قد تغيّر على القرص بعد أن فتحته الجلسة أو حفظته. مثال ذلك أن تكون قد كتبته نافذة CamCraft ثانية، أو أمر `git pull`، أو زميل في مجلد مشترك. تذكر رسالة الخطأ اسم الملف. احفظ في مسار مختلف، أو استدعِ الأداة مرة أخرى مع `overwrite: true` لاستبدال الملف. في النافذة، يعرض Save مطالبة في الحالة نفسها.

تنجح بعض التعديلات مع حقل `warning` في المستوى الأعلى بدلًا من الرفض. في عملية **2D Pocket**، تتضمن `add_operation` و`edit_operation` و`set_tool` و`set_operation_area` الحقل `"warning"` عندما لا يكون للأداة أي موضع داخل المنطقة الدقيقة التي سيجري فيها `generate` القطع (بعد طرح نصف قطر الأداة و`stock_to_leave`)، محذّرةً من أن `generate` سيرفضها لأنها أضيق من الأداة. وعلى العكس من ذلك، فإن `edit_operation` لعملية **Slot** الذي يغيّر `width` أو `stock_to_leave` أو `floor_radius` بحيث تصبح الأداة أعرض من `width - 2 * stock_to_leave` يُرفض تمامًا ويترك المستند دون تغيير.

## السلامة

يخضع الوكيل للقواعد نفسها التي تخضع لها. يُبلغ `verify` عما سيمنع المعالجة اللاحقة، ويرفض `post` مع ذكر الأسباب عندما تكون عملية ما غير محدّثة، أو تعثر فحوص العملية نفسها على شيء غير آمن، أو تكتشف المحاكاة قطعًا جائرًا (gouge)، أو يُتجاوز أحد حدود الماكينة. لا توجد أي طريقة يتخطى بها الوكيل هذه الفحوص. ويظل البرنامج الناتج عن المعالجة اللاحقة بحاجة إلى إثبات صحته بالطريقة المعتادة: راجعه في عارض G-code، وأثبت صحته على الماكينة (تشغيل في الهواء، وتنفيذ سطرًا بسطر، مع خفض تجاوز معدل التغذية) قبل قطع المادة. راجع [المعالجة اللاحقة](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## الفحص الأول

افحص أولًا حالة خادم CamCraft وقائمة الأدوات في برنامج العميل. لا يتطلب سرد الأدوات (`tools/list`) أي طلب إلى نموذج ولا أي استدعاء مدفوع لمزوّد. إذا استخدمت موجّهًا للوكيل، فقد يحاسبك مزوّده على تلك المحادثة:

> استخدم خادم CamCraft فقط. اسرد أدواته، ثم استدعِ `list_operation_types` مع `{}`. أبلغ عن أنواع العمليات المتاحة. لا تستورد أي شيء ولا تعدّله ولا تولّده ولا تحفظه ولا تُجرِ له معالجة لاحقة.

يعني النجاح الحصول على قائمة أدوات غير فارغة ونتيجة تتضمن أنواع العمليات ومعاملاتها وقيمها الافتراضية، لا مجرد قول النموذج إنه اتصل. في الوضع المتصل، استدعِ أيضًا `get_job` وقارن الإعداد الذي يُرجعه بالنافذة المفتوحة. هذا للقراءة فقط. في الوضع دون واجهة، من الطبيعي أن تكون المهمة المستقلة فارغة. ولا يثبت أي من الفحصين أن برنامج التشغيل الآلي آمن. إذا فشل الفحص، فاقرأ [تشخيص الاتصال](#connection-diagnostics) قبل طلب أي تعديل.

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ar&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ar&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
