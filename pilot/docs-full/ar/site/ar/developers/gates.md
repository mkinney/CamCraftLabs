+++
title = "بوابات الاختبار"
description = "ثلاثة مستويات للبوابة، تُشغَّل محليًا باستخدام cargo xtask gate."
weight = 3
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

تُشغَّل الاختبارات محليًا، على أي نظام تشغيل، عبر أمر واحد من حزمة crate ‏`xtask/` في مساحة العمل: `cargo xtask gate <tier>`. هناك ثلاثة مستويات، فلا يتعطل أي تغيير أبدًا بسبب ساعات من اختبارات لا صلة له بها. ويخدم المراجعةَ مسارٌ خفيف منفصل.

| المستوى | متى | ما الذي يشغّله | الهدف |
|---|---|---|---|
| `quick` | كل تغيير | فقط ملفات الاختبار التنفيذية ودوال الاختبار التي يمسّها الفرق (diff)، في وضع debug | 5 دقائق أو أقل |
| `batch` | قبل دفعة من الإيداعات (commits) | كل مجموعات اختبار debug عدا البطيئة منها، ومجموعات اختبار الواجهة، وclippy | 20 دقيقة أو أقل |
| `release` | عند اقتطاع إصدار | كل شيء، بما في ذلك المسارات الثقيلة المتجاهَلة، التي تُشغَّل في وضع release | المدة التي يستغرقها |

يشغّل `cargo xtask gate light` النظائر الخفيفة للاختبارات الثقيلة (تجهيزات اختبار أصغر أو مجموعات مختصرة) في وضع release، عند المراجعة والدمج.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

تُحفظ السجلات في `gate-logs/<tier>-<timestamp>/`. النصان البرمجيان `scripts/gate.ps1` (PowerShell) و`scripts/gate.sh` (bash) غلافان رفيعان يمرران الطلب إلى `cargo xtask gate`. أما الأمر `cargo xtask gate` نفسه فهو واحد على Windows وmacOS وLinux.

## اختبر التغيير، لا كل شيء

يُثبَت الإصلاح بالاختبارات التي تضبطه، تُشغَّل واحدًا تلو الآخر. ولا تُشغَّل مجموعة اختبارات كاملة إلا عندما يمس التغيير ما تغطيه تلك المجموعة؛ وتذكر ترويسة كل مجموعة الوحدات التي تغطيها (خريطة البوابة الخاصة بها)، ويختار `quick` المجموعات بناءً على تلك الخرائط.

## أين توجد الاختبارات

- `crates/app/tests/`: اختبارات التطبيق والأوامر، مع تجهيزات اختبار مشتركة في `tests/common/`.
- `crates/ui/tests/`: اختبارات الواجهة التي تشغّل التطبيق الحقيقي؛ شغّلها ومجلد العمل هو `crates/ui`.
- تحمل كل حزمة crate أخرى اختباراتها الخاصة. وتوجد المخرجات المرجعية لمسارات الأدوات وG-code ضمن `tests/golden/`.
- الاختبارات التي تستغرق أكثر من دقيقة تقريبًا في وضع debug تُعلَّم بـ `#[ignore]` مع ذكر مسارها الثقيل، وتُشغَّل في مستوى release.
- لا تُشغَّل لقطات بكسلات الواجهة إلا في مستوى release. ولا يغيّر طلب السحب أبدًا ملف PNG للقطة؛ بل تتحقق الاختبارات البنيوية مما تحرسه كل لقطة، على شكل نص يصح على كل نظام تشغيل.

## GitHub Actions

دقائق Actions محددة بميزانية، ولا يبدأ طلب السحب أي تشغيل من تلقاء نفسه. كل دفع إلى `main` يشغّل مستوى batch على مشغّل مستضاف ذاتيًا (`post-merge.yml`). ويبني `release.yml` إصدارًا (وهذا الموقع) وينشره من وسم `vX.Y.0`. التشغيل العادي الذي يُبدأ يدويًا على فرع يبني على سبيل التحقق ولا ينشر شيئًا؛ أما التشغيل الذي يُبدأ يدويًا على وسم `vX.Y.0` فينشر، كما تفعل مرحلة الوسم في `cut.yml`. وتشغيل `site_only` من فرع `site/*` ينشر الموقع دون إصدار. ويُبدأ سير عمل الاقتطاع (`cut.yml`) ومشغّل اختبارات طلبات السحب (`pr-test.yml`) يدويًا، ويستخدمان مشغّلات مستضافة ذاتيًا.

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
