+++
title = "5 محاور متزامنة"
description = "Swarf والتدفق والكنتور والتخشين مع تحرك محور الأداة: التقدم والإمالة الجانبية وحد الإمالة."
weight = 4
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

في التشغيل المتزامن على 5 محاور **يتحرك محور الأداة بالنسبة إلى القطعة** بينما تتبعه المحاور الخطية. يمكن للماكينة أن تدير الرأس أو الشغلة أو كليهما. يوفر CamCraft ثماني عمليات لذلك: 5-Axis Contour، و5-Axis Parallel، و5-Axis Flow، وSwarf، وAdvanced Swarf، وMulti-Axis Rough، وMulti-Axis Contour، وMulti-Axis Deburr، وكلها في مجموعة **Multi-axis**. توجد إعدادات كل عملية وقيمها الافتراضية والتقدم والإمالة الجانبية والحد الأقصى للإمالة وتفادي ساق الأداة وحالات الرفض في مرجع [العمليات متعددة المحاور](@/guide/multi-axis/operations-multiaxis.md). تغطي هذه الصفحة ما لا يتناوله ذلك المرجع: ما يجب أن توفره الماكينة والمعالج اللاحق، والفحوص، ووصفة عملية.

## المتطلبات

- ماكينة تميل في اتجاهين: `tilthead.mch` هو الملف المرفق الوحيد الذي فيه محورا دوران يقومان بالإمالة. أما مثال منصة المرتكزات `ac-trunnion-mach4.mch` فيميل بالمحور A ويدير القطعة بالمحور C، لكن معالجه اللاحق `mach4.cps` يرفض الحركة المتزامنة. وملفا Doosan وmicroARC 4 لهما طاولة A واحدة، لا يمكنها الوصول إلى وضعية إلا في المستوى المتعامد مع A؛ ويرفض فحص الماكينة الوضعية التي لا يمكنها الوصول إليها.
- معالج لاحق يكتب TCP: `fanuc.cps` أو `doosan-dnm.cps`. تفتقر كل المعالجات اللاحقة المرفقة الأخرى إلى وضع 5 محاور المتزامن هذا. يدعم معالجا Tormach وHaas اللاحقان التشغيل المستمر بالمحور A حول X، وهو وضع مختلف. ويدعم معالج Mach4 اللاحق التشغيل المفهرس AC فقط. كما يكتب معالج Haas اللاحق قسمًا متزامنًا على منصة مرتكزات A B من دون TCP: فهو يحسب مواضع المفاصل بنفسه ويكتبها بالزمن العكسي G93 (انظر [المعالجة اللاحقة](@/guide/check-and-post/posting.md)).

## Checks (الفحوص)

انظر [الفحوص](@/guide/multi-axis/checks.md). باختصار: يقيّم فحص الماكينة الحركات ذات الوضعيات مقابل مشوار محاور الدوران، وتقيّم قواعد وصول الأداة المائلة ساق الأداة وحامل الأداة مقابل القطعة وتجهيزات التثبيت، ولا تقيّم محاكاة الخامة البرامج ذات الوضعيات.

## وصفة: التشطيب لجدار مسطَّر باستخدام Swarf

1. حمّل `tilthead.mch` مع `fanuc.cps` أو `doosan-dnm.cps`.
2. استورد قطعة فيها جدار مسطَّر (جدار جانبي على هيئة ريشة أو مستدق).
3. أضف **Swarf** بأداة ذات رأس كروي. اترك التقدم والإمالة الجانبية عند صفر، واضبط Max tilt على 90، واترك **Stepover** فارغًا لكي يحدده Cusp height.
4. شغّلها. إذا كان النموذج مزدوج الانحناء فستذكره رسالة الرفض بالاسم؛ استخدم **5-Axis Parallel** بدلًا من ذلك.
5. نفّذ المعالجة اللاحقة، ثم اقرأ فحص الماكينة وأي تحذيرات قبل القطع.

## غير منفَّذ

- تفادٍ عام للحالات الشاذة (singularity) في تكوينات الماكينات الاعتباطية. تحتفظ خوارزمية حل المفاصل A/B المدعومة بحالتها السابقة وترفض انقلاب فرع الحل أثناء القطع، لكنها لا تنمذج ديناميكا الدوران لكل وحدة تحكم.
- محاكاة كاملة لتصادم جسم الماكينة. يشارك جسم عمود الدوران المحدد في فحوص تجهيزات التثبيت؛ وهذا لا يثبت وجود خلوص لكل رأس ماكينة أو طاولة أو كابل أو أي مكوّن آخر.
- تقييم برنامج ذي وضعيات في محاكاة الخامة.

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ar&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ar&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
