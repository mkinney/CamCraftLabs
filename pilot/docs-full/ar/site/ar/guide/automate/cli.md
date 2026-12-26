+++
title = "سطر الأوامر"
description = "عالج المشاريع والنصوص البرمجية بدون نافذة، أو أرسل استدعاءات MCP إلى نافذة قيد التشغيل."
weight = 1
aliases = ["guide/cli/"]
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

يعمل `camcraft-cli` عادةً بدون واجهة: الأوامر نفسها وبوابة المعالجة اللاحقة نفسها كما في النافذة، لكن بلا واجهة مستخدم. أما مع `--ui` فيتحكم بدلًا من ذلك في نافذة موجودة. ابنِه كما هو موضح في [التثبيت](@/guide/getting-started/install.md) (بناء التنقيح هو `target/debug/camcraft-cli`؛ وبناء الإصدار هو `target/release/camcraft-cli`). شُغّلت أمثلة المخرجات بدون واجهة أدناه على البناء 0.18.0 من هذا المستودع، من جذر المستودع، واختُصرت المخرجات حيث أُشير إلى ذلك. اختُصرت أسطر السجل (الطوابع الزمنية) إلى رسائلها.

<a id="open-a-file-in-the-window"></a>

## افتح ملفًا في النافذة

استخدم الملف التنفيذي لسطح المكتب `camcraft-ui` لفتح ملف واحد من سطر الأوامر. يؤدي ذلك إلى بدء نافذة جديدة؛ وهو منفصل عن اتصال `--ui` بنافذة موجودة الموصوف أدناه.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

تقبل النافذة `.stl` و`.obj` و`.step` و`.stp`، وتصاميم Solidcraft الأصلية `.sc` و`.solidcraft`، والمشاريع (`.cc`، أو ملف `.camproj` الأقدم). يمر النموذج عبر أمر الاستيراد المعتاد؛ ويمر المشروع عبر أمر الفتح المعتاد. لا تُعامل قيمة أي خيار على أنها مسار ملف.

إذا مُرِّر أكثر من ملف واحد، أو امتداد غير معروف، أو مسار ليس ملفًا، فإنه يُرفض برسالة تذكر اسمه (`open refused: ...`). ومع ذلك تبدأ النافذة بمشروع فارغ. لا يؤدي هذا إلى تمرير الملفات إلى نافذة قيد التشغيل بالفعل. على macOS، ينجح تمرير المسار إلى الملف الثنائي؛ أما أحداث الملفات من `open -a` فلا يدعمها مسار وسيطة بدء التشغيل هذا.

يفتح `camcraft-ui --read-only job.cc` المشروع للقراءة فقط. استخدمه لمثال مرفق مع البرنامج، أو لمهمة صادرة للإنتاج، أو لنسخة مرجعية على مجلد مشترك. يمكنك إجراء تغييرات. لا يكتب Save فوق الملف المفتوح: بل يفتح Save As. اختر مسارًا مختلفًا لكتابة نسختك الخاصة ومتابعة تحريرها. يُرفض اختيار الملف المفتوح في Save As. يعرض شريط العنوان **(read-only)** إلى أن تحفظ في ملف مختلف. يُستورد ملف النموذج كالمعتاد، لأن الاستيراد ينشئ مشروعًا جديدًا. يحصل الوكيل على النتيجة نفسها باستخدام أداة MCP المسماة `open_project` مع `read_only: true`.

## تحكّم في نافذة قيد التشغيل

شغّل CamCraft أولًا. يرسل مسار `--ui` [أدوات MCP](@/guide/automate/mcp.md) نفسها إلى تلك النافذة. يعمل كل استدعاء على مستند النافذة نفسها وسجل التراجع الخاص بها: تظهر التغييرات هناك، ويتراجع **Ctrl+Z** عنها. ولا يلجأ أبدًا إلى مستند منفصل بلا واجهة رسومية.

استخدم صيغ الأوامر هذه (ليست مخرجات ملتقطة):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

يسرد `windows` معرّفات العمليات والإصدارات ومسارات المشاريع المفتوحة من ملفات الاكتشاف. يمكن أن تترك النافذة المنهارة ملفًا قديمًا. عند وجود عدة نوافذ، اختر واحدة باستخدام `--window` مع معرّف عمليتها أو مسار مشروعها المفتوح. يأخذ `call` اسم أداة MCP وكائن JSON اختياريًا. ويطبع جواب الأداة. يصل `mcp` جلسة MCP الخاصة بالوكيل عبر stdio بالنافذة؛ ولا يبدأ مستندًا آخر. لا يقبل `script` و`process` الخيار `--ui`.

- لا توجد نافذة قيد التشغيل (أو توجد فقط ملفات ربط قديمة أو لم يُتحقق من صحتها): الخروج 3، ولم يُنفَّذ شيء.
- عدة نوافذ دون اختيار، أو وسائط غير صالحة: الخروج 2.
- استدعاء أداة مرفوض: الخروج 1.
- نافذة مشغولة بأمر آخر: الخروج 4. يخدم الرابط عميلًا واحدًا في كل مرة. ما دام أمر نشط (مثل `generate` طويل) أو جلسة `--ui mcp` مفتوحة يشغل الرابط، ينتظر اتصال `call` أو `mcp` الثاني مدة تصل إلى 5 ثوانٍ لإتمام المصافحة، ثم يطبع `is busy with another call (nothing ran)` مع معرّف عملية النافذة ومشروعها (أو `an unsaved document`)، ويخرج بالرمز 4. انتظر حتى ينتهي الاستدعاء النشط ثم أعد المحاولة، بدلًا من إعادة تشغيل النافذة أو حذف ملفات الربط.
- استدعاء ناجح: الخروج 0.

يستخدم الاكتشاف مجلد الروابط المحلي للمستخدم الحالي. لا تشارك ملفاته: فهي تحتوي على رمز الاتصال. يحل `CAMCRAFT_UI_LINK_DIR` محل ذلك المجلد. النافذة التي بدأت مع `CAMCRAFT_UI_LINK=off` ليس لها رابط.

## المساعدة والإصدار

استخدم `camcraft-cli help` لعرض قائمة الأوامر، أو أضف `--help` إلى أمر لقراءة خياراته دون تشغيله. يصف `camcraft-cli --ui --help` مسار النافذة الحية. يعرض الالتقاط الأقدم أدناه، المأخوذ بلا واجهة رسومية، شاشة الاستخدام للإصدار 0.18.0، وليس قائمة الأوامر الحالية الكاملة.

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
stdout; refusals print on stderr. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## توليد مشروع وإخراجه بالمعالج اللاحق

يحمّل `process` مشروعًا (`.cc`، أو ملف `.camproj` أقدم)، ويولّد مسارات الأدوات الخاصة به، ويجري الفحوص نفسها التي يجريها Post، ومع `-o` يكتب برنامج NC. مع `-o`، يتجاوز `--post-option <key=value>` خيارًا واحدًا من خيارات سكربت المعالج اللاحق؛ كرّره لمزيد من الخيارات.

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

دون `-o` يقتصر على التوليد والتحقق، ولا يكتب شيئًا (الخروج 0 هنا أيضًا).

اختر المعالج اللاحق باستخدام `--cps`: اسم مدمج (يراعي حالة الأحرف، كما هو مدرج في الخطأ أدناه) أو مسار ملف `.cps`.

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

## تصدير مهمة محاكاة

مهمة المحاكاة هي ما تحتاج إليه المحاكاة لإعداد واحد: القطعة، والخامة، ووسائل تثبيت الشغلة، والأدوات، ومسار الأداة المخطط لكل عملية. وهي دليل من نوع `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

يحدد `--setup` اسم الإعداد، وهو مطلوب عندما يحتوي المشروع على أكثر من إعداد واحد. يجب أن يكون الدليل جديدًا أو فارغًا. يجب أن تكون مسارات الأدوات مولَّدة ومحدَّثة: `sim-job` لا يولّدها. الخروج: 0 تمت الكتابة، 1 رُفض، 2 خطأ استخدام.

| الملف | المحتوى |
|---|---|
| `setup.json` | ملف البيان، وأصل صفر الشغلة، والخامة التحليلية في حالة الصندوق أو الأسطوانة |
| `tools.json` | أدوات العمليات: أداة القطع وساق الأداة وحامل الأداة |
| `part.stl` | القطعة، بالوضعية التي يثبّتها بها الإعداد |
| `stock.stl` | الخامة، عندما لا تكون صندوقًا موازيًا للمحاور أو أسطوانة قائمة |
| `workholding/NN.stl` | تجهيزات التثبيت الخاصة بالإعداد وطاولة الماكينة |
| `plan/NN.cl` | مسار مركز أداة القطع لكل عملية، بترتيب البرنامج |

جميع الأطوال بالمليمتر في إطار الإعداد، بما فيها ارتفاعات Z في الخطة. إحداثي البرنامج هو إحداثي الإعداد مطروحًا منه أصل صفر الشغلة.

لا يكتب `sim-job` شيئًا، ويذكر السبب، عندما لا تستطيع المهمة التعبير عن الحقيقة: مسار أداة قديم أو مفقود، أو عدم وجود خامة أو قطعة، أو خامة متبقية من إعداد سابق، أو أداة غير أداة التفريز المسطحة أو الكروية أو ذات نصف قطر الزاوية (bull)، أو عملية خراطة أو ورقة معدنية أو سلك أو عملية مائلة أو بمحور دوّار، أو نمط مُخرَج من المعالج اللاحق، أو صفر شغلة مُدار أو مقلوب. تصف المهمة الهندسة والمسارات. وهي ليست دليلًا على أن البرنامج خالٍ من أي تصادم.

<a id="run-a-script"></a>

## تشغيل سكربت

يشغّل `script` مهمة JavaScript (ملف `.js` أو `.camscript`) عبر أفعال `cam` (أنواعها معرّفة في `assets/scripts/cam.d.ts`؛ وهناك مثال قابل للتشغيل في `assets/scripts/example-batch.js`). يمر كل تغيير في بيانات المشروع عبر الأوامر نفسها القابلة للتراجع التي تستخدمها النافذة. يكتب `cam.log` في السجل، ويُطبع جواب آخر فعل في السكربت بصيغة JSON على stdout.

استيراد نموذج ومكتبة أدوات (`scratch/import.js`):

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

(يطبع `cam.log` كل وسيط في سطر مستقل.) يأخذ `importTools` الوضع `"add"` أو `"update"` أو `"replace"`، و`holders` اختياريًا، و`format` اختياريًا (`"auto"` أو `"camtools"` أو `"pathpilot"` أو `"hurco"`)، و`units` اختياريًا (`"mm"` أو `"inch"`). يأخذ `exportTools` أيضًا `format` و`units` اختياريًا (أو يتعرف على ملفات PathPilot `.csv` وHurco `.TCM` من امتداد المسار). تحتوي نتيجته على `warnings`: كل أداة لا يتضمن ملف Hurco `.TCM` طول القياس (gauge length) الخاص بها. اقرأ [الأدوات ومكتبات الأدوات](@/guide/set-up/tools.md) قبل استبدال مكتبة. تشرح تلك الصفحة الصيغ المدعومة وأرقام الأدوات وحالات رفض الاستيراد. صدّر نسخة قبل الاستبدال عندما تحتاج إلى الاحتفاظ بالمكتبة الحالية.

توليد مشروع وإخراجه بالمعالج اللاحق (`scratch/job.js`):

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

يحفظ `cam.save()` دون مسار فوق الملف الذي فتحه `cam.load`. ويرفض، مع ذكر اسم الملف، عندما يكون ذلك الملف على القرص قد تغيّر بعد التحميل أو آخر حفظ. على سبيل المثال، كتبت فيه نافذة CamCraft ثانية أو `git pull` أو زميل في مجلد مشترك. احفظ في مسار مختلف، أو استبدل الملف باستخدام `cam.save(null, { overwrite: true })`.

## رموز الخروج

| الرمز | المعنى | حيث لوحظ |
|---|---|---|
| 0 | نجاح: انتهى التشغيل، وفي حالة `process` اجتاز التحقق | جميع عمليات التشغيل أعلاه |
| 1 | رفض أو فشل: معالجة لاحقة مرفوضة، أو ملف مفقود، أو اسم معالج لاحق غير معروف، أو خطأ في السكربت | أدناه |
| 2 | خطأ استخدام: عدم إعطاء أمر أو إعطاء أمر غير معروف، أو وسيط مفقود، أو ملف سكربت تتعذر قراءته، أو `--ui` مع عدة نوافذ دون `--window` | أدناه |
| 3 | مع `--ui` فقط: لم تُجب أي نافذة قيد التشغيل (أو أن ملفات الربط قديمة أو لم يُتحقق من صحتها)؛ لم يُنفَّذ شيء | مسار النافذة الحية |
| 4 | مع `--ui` فقط: النافذة مشغولة باستدعاء آخر؛ لم يُنفَّذ شيء | مسار النافذة الحية |

تُطبع حالات الرفض على stderr، والمعالجة اللاحقة المرفوضة لا تكتب أي ملف.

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

يعرض سطر وسيط `script` أعلاه النص الحالي.

في سكربت shell، اختبر رمز الخروج لا النص: `camcraft-cli process job.cc -o out.nc || exit 1`.

## تثبيت مهارة الوكيل

يكتب `camcraft-cli --skill <folder|claude|copilot> install` مهارة لوكيل ذكاء اصطناعي تعلّمه سطر الأوامر هذا: المسارات، ورموز الخروج، والأمثلة، ونص المساعدة الكامل. يكتب `folder` الملف `SKILL.md` في المجلد الذي يحدده `--dir`؛ ويكتب `claude` الملف `.claude/skills/camcraft-cli/SKILL.md` في المجلد الحالي، أو في المجلد الرئيسي مع `--user`؛ ويكتب `copilot` ملف `.github/instructions/camcraft-cli.instructions.md`. يستبدل `--force` ملف مهارة موجودًا مسبقًا.

يرفض التثبيت أي رابط رمزي عند المجلد الذي تسمّيه أو في أي موضع تحته، بما في ذلك الرابط المعلّق ونقطة الوصل (junction) في Windows، حتى مع `--force`. تذكر رسالة التشخيص مسار الرابط. يُسمح بالرابط الرمزي الواقع فوق المجلد المسمّى، مثل `/tmp` على macOS. ولا يزال `--force` يستبدل الملف العادي.

## فحص برنامج مُخرَج من المعالج اللاحق باستخدام camcraft-sim

`camcraft-sim` برنامج مستقل. يقرأ `camcraft-sim check` ملف G-code مُخرَجًا من المعالج اللاحق ويحكم عليه استنادًا إلى الخامة والأدوات وملف الماكينة وتجهيزات التثبيت، دون نافذة. يكون رمز خروجه 0 عندما يُنفَّذ كل فحص ويُجتاز (يتطلب هذا `--start`)، و1 عند وجود مدخلات غير صالحة، و2 عند إخفاق أحد الفحوص (تذكر كل ملاحظة سطر NC الخاص بها)، و3 عندما لا يُحكم على أحد الفحوص.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

يأخذ `--stock` وكل `--fixture` صندوقًا `x0,y0,z0,x1,y1,z1` بوحدة mm، في إطار أول صفر شغلة في البرنامج. يربط `--tools` كل رقم أداة بقطرها بوحدة mm، مع كلمات اختيارية: `ball` و`probe` و`flute=<length>` و`shank=<diameter>x<length>` و`holder=<diameter>x<length>`، مثل `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. يُسجّل فحص عمود الدوران إخفاقًا لكل حركة بمعدل التغذية أو حركة قوسية أو حركة دورة تقطع الخامة بينما عمود الدوران متوقف (لا يوجد `M3` أو `M4` منذ البداية، أو بعد `M5` أو تغيير أداة)؛ يحدد `probe` مجس لمس لا يزيل أي خامة، ويعفي تلك الأداة. الحركة التي تجري وعمود الدوران متوقف، وتمر ضمن نحو خليتين من خلايا الخامة من المادة دون قطع تستطيع شبكة الخامة إظهاره، تُذكر على أنها لم يُحكم عليها. يعطي `--wcs G54=x,y,z` موضع صفر الشغلة في إحداثيات الماكينة، خيار واحد لكل إزاحة من G54 إلى G59. الفحص الذي يحتاج إلى موضع الماكينة لإزاحة لا يعطيها أي `--wcs` يُذكر على أنه لم يُحكم عليه. يضبط `--cell <mm>` خلية شبكة الخامة؛ ودونه تُحدَّد الخلية من أصغر أداة. يسمّي `--passive-m 10,11` (أو `M10,M11`) أكواد M للماكينة التي لا تحرّك أي محور، مثل كود المربط أو الباب: يُحتفظ بكل منها ولا يحرّك شيئًا. يُرفض هنا أي كود يعرفه القارئ مسبقًا (M0 إلى M9 وM30 وM88 وM89)، وكذلك M98 أو M99.

محاكاة الخامة الأقدم لملف CLFile بلا واجهة رسومية أصبحت الآن `camcraft-sim cl`. يطبع `camcraft-sim cl --help` و`camcraft-sim check --help` خيارات كل منهما.

**اللهجات.** يأخذ `--dialect` إحدى القيم `rs274` أو `linuxcnc` أو `fanuc` أو `haas` أو `tormach` أو `grblhal` أو `tinyg` أو `carvera`، أو يستمدها `--post` من معالج لاحق. أُضيفت قواعد القارئ هذه:

- الكلمة `P` مع `G84` هي زمن التوقف عند قاع ثقب التسنين في لهجة FANUC (بأجزاء الألف من الثانية حسب وحدة P الخاصة بدوراتها)، ولهجة Tormach ولهجة LinuxCNC (بالثواني). يبقى زمن التوقف ساريًا على سلسلة الثقوب كلها، مثل زمن التوقف في الدورات الأخرى، ولا تتغير حركة التسنين. وكل لهجة أخرى ما زالت ترفض `P` مع `G84` مع ذكر السطر. كان الاسم `linuxcnc` يشير سابقًا إلى قارئ `rs274` العادي. لذلك تقرأ لهجة LinuxCNC دورة التسنين التي يكتبها `linuxcnc.cps`، وتعيد لهجة Tormach قراءة خرج التسنين الصادر عن `tormach.cps`.
- تُقرأ `G97` في لهجات LinuxCNC وTormach وFANUC، حيث تبقى `S` بوحدة rpm، وتُرفض في اللهجات الأخرى برسالة تذكرها بالاسم. وتُقرأ `G92.1` في لهجات RS-274/NGC وLinuxCNC وTormach وgrblHAL وTinyG وCarvera، وتُرفض في لهجتي FANUC وHaas. يدقق القارئ `G92.1` مقابل كلمات المجموعة 0 الأخرى، ويدقق أيضًا الكتلة التي تحتوي على كلمتين لوضع عمود الدوران. تُرفض `G96` و`G92` و`G92.2` و`G92.3` برسالة تذكرها بالاسم. في Carvera، لا تسبب كلمات المحاور في كتلة إعادة الضبط أي حركة، وتُرفض كتلة إعادة الضبط التي تحتوي على رمز حركة صريح. ولذلك تُعاد قراءة المقدمة التي يكتبها المعالج اللاحق لـ LinuxCNC كاملةً.

**محور A مفهرس.** يحدد `--indexed-a +X` (أو `-X` للاتجاه المعكوس) أن الماكينة لها محور A حول X يمر عبر Y0 Z0 الخاصين بصفر الشغلة، كما تفعل عمليات المحور الـ4 في CamCraft. كلمة A وحدها في كتلة (G0 أو G1 أو دون رمز حركة) تدير القطعة ولا تحرك أي نقطة أداة؛ وG91 تضيف إلى قيمة الفهرسة. تبدأ كل فهرسة جديدة قسمًا جديدًا. يحدد `--stock` الخامة عند A0. حركات القطع عند فهرس A غير 0 يُحكم عليها مقابل الخامة وقانون الحامل في إطار القطعة (تقول الملاحظة مثلًا "part frame, A90")، ومقابل مشوار X وY وZ عند كلمات البرنامج الخاصة بها. ولا يُحكم عليها مقابل تجهيزات التثبيت ونموذج الماكينة، والقسم المفهرس الذي يختلف صفر الشغلة فيه عن صفر شغلة الخامة في Y أو Z يُذكر على أنه لم يُحكم عليه في فحص الخامة. تُرفض مع ذكر السطر الكتلةُ التي تجتمع فيها كلمة A مع X أو Y أو Z، أو مع كلمة قوس، أو مع تغيير أداة، أو مع كلمة مستوى أو وحدات أو تعويض القاطع، وكذلك القوس أو الدورة الجاهزة عند فهرس غير 0، وأي كلمة B أو C.

**نموذج ماكينة URDF.** يقرأ `--machine <file.mch>` ملف الماكينة. عندما ينص ذلك الملف على `kinematics.default.urdf`، يُبنى نموذج الماكينة من ملف URDF، الذي يُقرأ من مجلد ملف `.mch`، وتُقرأ شبكاته من مجلد ملف URDF. يقبل المحمّل روابط الصندوق والأسطوانة والكرة وشبكات STL أو OBJ، ويحوّل الأمتار إلى mm والراديان إلى درجات، ويضبط وضعية النموذج حسب حرف المحور. إذا كان ملف URDF أو الشبكة مفقودًا أو غير قابل للقراءة أو غير صالح، يحدث الرفض برمز الخروج 1، ولا يُرجع أبدًا إلى النموذج المولَّد؛ أما ملف `.mch` الذي لا يحتوي على `urdf` فيُبقي النموذج المولَّد. يعمل فحص تصادم أجزاء الماكينة على أجسام URDF ويحكم على كل حركة بوصفها كنسًا، وتذكر الملاحظة أول نقطة تلامس. ويبقى `travel` في ملف الماكينة هو حد البرنامج. الحركة التي تتجاوز نقطة إيقاف مفصل في URDF تفشل مع ذكر السطر بوصفها حدًا ميكانيكيًا، ولا تُقصَر أي قيمة على الحد. وحد URDF الذي يتعارض مع ملف الماكينة يُصدر تنبيهًا.

## خادم الوكيل

يشغّل `camcraft-cli mcp` خادم Model Context Protocol على stdio لوكيل ذكاء اصطناعي؛ ويصل `--connect <host:port>` بنافذة قيد التشغيل بدأت بالخيار `--mcp-port`. ولا تغطيه الأمثلة أعلاه.

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
