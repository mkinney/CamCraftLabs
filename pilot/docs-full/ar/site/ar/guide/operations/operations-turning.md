+++
title = "عمليات الخراطة"
description = "قسم لكل نوع خراطة: الغرض منه، وإعداداته الرئيسية وقيمها الافتراضية، والأداة التي يستخدمها، وحالات الرفض التي يُرجَّح أن تصادفها."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

هذه الصفحة مرجع للأنواع الموجودة في مجموعة **Turning** من شريط [العمليات](@/guide/operations/_index.md): Facing، وProfile Rough، وProfile Finish، وGroove Rough، وGroove Finish، وPart، وThreading، وChamfer، وTaper، وMulti-Pass، وForm، وBore. يعرضها الشريط في مستند مخرطة أو مستند خراطة وتفريز (أدوات دوّارة). بشأن علامات التبويب نفسها، راجع تلك الصفحة؛ وبشأن معنى الرفض عمومًا، راجع [قراءة رسالة الرفض](@/guide/reference/refusals.md).

> **لمصطلح "mill-turn" معنيان.**
>
> - **الخراطة والتفريز (أدوات دوّارة)**: مخرطة، أو مركز خراطة متعدد المهام، تقوم أيضًا بالتفريز بأدوات مُدارة في برج الأدوات، وعادةً ما يكون لها محور C وأحيانًا محور Y. هذا هو نوع الماكينة الذي يسميه CamCraft باسم **Mill-turn**: الملف المدمج `millturn.mch` (متعدد المهام ذو 5 محاور) ونوع الماكينة **Mill-turning**.
> - **الخراطة على ماكينة تفريز**: ماكينة تفريز تُستخدم مخرطةً. تدور القطعة في عمود دوران ماكينة التفريز، وتُثبَّت أدوات الخراطة على طاولة الماكينة، ولكل أداة نقطة صفر الشغلة الخاصة بها. وضع الإعداد هذا متاح عبر MCP، بناءً على البحث في #2580. وهو يسمح بالخراطة وبعملية ثقب (Drill) على المركز، لكنه يرفض التفريز وثقب الثقوب المستعرضة. سير العمل الكامل في واجهة المستخدم والمعالجة اللاحقة غير متاح بعد.
>
> في هذا الدليل، يعني مصطلح "mill-turn" دائمًا النوع ذا الأدوات المدارة.

الأطوال بوحدة mm (بالبوصة في مستند بالبوصة)، ومعدلات التغذية بوحدة mm/min (in/min). القيم الافتراضية أدناه هي ما تبدأ به العملية المنشأة حديثًا: معدل التغذية 1200، ومعدل التغذية للغطس 300، وارتفاع الخلوص 25 فوق أعلى الخامة، وTop of Part Z (أعلى القطعة) عند أعلى النموذج، والارتفاع المنخفض (Bottom of Part Z أي أسفل القطعة، أو Parting Plane Z أي مستوى الفصل) عند أسفل النموذج، والتفاوت 0.05. عملية Facing هي الاستثناء: فهي تبدأ عند أعلى الخامة وتسوي الوجه نزولًا حتى أعلى النموذج. العملية التي غُيّر نوعها تحتفظ بالأرقام التي كانت لديها من قبل.

يبيّن اللون الأزرق حركة العملية؛ ويبيّن البرتقالي المتقطع الاقتراب والانسحاب؛ ويبيّن الرمادي قطعة الشغل. هذه المخططات التوضيحية ليست مسارات NC مولَّدة وليس لها مقياس رسم.

## ما تشترك فيه جميع أنواع الخراطة

**نقطتا البداية والخروج.** يعمل نوع الخراطة انطلاقًا من النموذج مُدارًا حول محوره: حدّه هو الخط المحيطي الخاص بالمقطع المخروط، مقروءًا بين الارتفاعين، ولا تنطبق إعدادات الحدود. كل نوع باستثناء Threading يأخذ **Start point** و**Exit point** في علامة التبويب Geometry، وكل منهما نقطة في مستوى المخرطة (Z, X) (MCP: `picks`، حيث يذكر كل اختيار قيمة `z` الخاصة به، ويُقرأ نصف القطر حول محور الخراطة). يبدأ الشوط الأول عند نقطة البداية ويغادر الشوط الأخير عند نقطة الخروج. إذا لم تُحدَّد أي نقطة يبقى المسار كما كان من قبل. وتحتفظ Threading بقاعدة البداية الخاصة بها. النقطة التي لا يمكن استخدامها تُرفض برسالة تذكرها بالاسم، مع ذكر العملية والنقطة:

- Facing، وProfile Rough، وProfile Finish، وChamfer، وTaper، وMulti-Pass (أنواع اللقم ذات الأنف): يجب أن تقع النقطة في الفراغ خارج المادة، ويجب ألا تعبر الحركة الانتقالية السريعة منها وإليها القضيب، ويجب أن تُبقي حركة التغذية بين النقطة والقطع أنف الأداة بعيدًا عن القطعة. النقطة المستحيلة تُرفض برسالة تذكرها بالاسم.
- Groove Rough وGroove Finish: تختبر قاعدة النصل عرض النصل، لا دائرة واحدة. تُرفض كل الحالات الآتية: نقطة داخل نصف قطر القضيب أو قبل الطرف الحر للقضيب بنصف عرض النصل، وحركة انتقالية سريعة تعبر القضيب، وحركة بمعدل التغذية يلامس نطاقها القطعة مضافًا إليها المادة المتروكة (بحيث يمر أحد جانبي النصل عبر جدار المجرى)، وحركة بمعدل التغذية لا تأتي على امتداد طول النصل، ونقطة على مسار نصل يحتوي على قوس.
- تحافظ عملية Part على مركز شق القطع، وعلى جانبي النصل كليهما، وعلى الجزء المحدد؛ ويجري الفحص النهائي لشق القطع على المسار كله. تحافظ عملية Form Turning على مقطع التاج وعلى القطع الشعاعي (باتجاه نصف القطر) عند كل قاع، ويكون التنقل عند تغيير Z في الفراغ خارج المادة عند نصف القطر المحدد. تأخذ عملية Bore نصف قطر على الاقتراب أو الانسحاب الشعاعي بين الأنف المتمركز والجدار، وتأخذ، عند نصف قطر الأنف المتمركز، قيمة Z على امتداد المسار المحوري. تفحص عملية Bore الأنف والرأس والساق مقابل القطعة والخامة الأصلية والقطوع المكتملة، وترفض المسار المائل الذي لا تستطيع إثبات سلامته. يشمل فحص لقمة القطع الكاملة تجهيزات التثبيت الثابتة والفكوك الدوّارة، وتكرره المعالجة اللاحقة مقابل الموضع الحالي لتجهيزة التثبيت. قد يُرفض اختيار بجوار درجة موضعية لأن غلاف الخلوص للأنواع الخارجية متحفظ.

**الأداة.** يتحقق كل نوع من نوع أداته: Facing وProfile Rough وProfile Finish وChamfer وTaper وMulti-Pass تستخدم لقمة خراطة؛ وGroove Rough وGroove Finish وPart تستخدم شفرة مجارٍ (أداة قطع المجرى)؛ وThreading تستخدم لقمة سن لولبي؛ وForm تستخدم أداة تشكيل (form gauge)؛ وBore تستخدم قضيب توسيع الثقوب. تُرفض الأداة الخاطئة برسالة تذكر اسمها ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). يُضبط نصف قطر أنف اللقمة، وعرض الشفرة، وعرض لقمة السن اللولبي وزاوية شكلها، وعرض شريط أداة التشكيل ونصف قطر تاجها على الأداة، لا على العملية.

**محور عمود الدوران.** تبرمج المخرطة كل قطر حول المحور Z العام عبر صفر الشغلة. تُرفض القطعة التي يميل محورها عن المحور Z العام، أو يبتعد عن نقطة الأصل، بأكثر مما يستطيع المعالج اللاحق كتابته، وذلك قبل التوليد ثم مرة أخرى عند المعالج اللاحق: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (محور دوران القطعة ليس عمود دوران المخرطة: فهو يميل عن المحور Z العام؛ حاذِ محور القطعة مع المحور Z العام وانقل صفر الشغلة إليه).

**سرعة القطع السطحية ومعدل التغذية لكل دورة.** يمكن للقمة الخراطة أو شفرة المجاري أو أداة التشكيل أو قضيب توسيع الثقوب أن تحدد بيانات الخراطة في صفحة الأداة: **Surface speed** (m/min، أو ft/min في مستند بالبوصة)، و**Feed per rev** (mm/rev)، وقيمة **Max rpm** الخاصة بها. عند تحديدها، يُخرج كل نوع خراطة، ما عدا Threading، سرعة قطع سطحية ثابتة (G96)؛ وبدونها يُخرَج عدد دورات الأداة في الدقيقة (G97). تعمل Threading دائمًا بعدد دورات ثابت: فالشوط المتزامن يحتاج إليه. يقرأ الاقتراح في تبويب Feeds قطر دوران الخامة؛ وعند تطبيقه يضبط معدلات التغذية بوحدة mm/min التي تُخرَج على أنها معدل التغذية لكل دورة المذكور في الجدول.

**سقف عدد الدورات.** يمكن لتثبيت الشغلة أن يحدد أقصى عدد دورات مقنن لظرفه أو لجلبته (صف وسيلة تثبيت الشغلة في صفحة Setups). تُقيَّد سرعة القطع السطحية الثابتة بأدنى الحدود الثلاثة: حد الماكينة وحد الأداة وذلك الحد. أما المقطع ذو عدد الدورات الثابت الذي يتجاوزه فيُرفض عند المعالج اللاحق، ولا يُخفَّض أبدًا بصمت: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (العملية تدير الشغلة بعدد دورات يتجاوز الحد الأقصى لوسيلة التثبيت في تثبيت الشغلة: خفّض عدد دورات الأداة أو حدد التصنيف الحقيقي للظرف).

**حامل الأداة.** يُفحص جسم الأداة المحمولة على المخرطة في كل حركة مقابل الخامة بحالتها في تلك اللحظة؛ ولا يجوز أن يلمس المادة إلا أثر القطع.

**ليس على عمود دوران الشغلة.** يدير المعالج اللاحق للمخرطة الشغلةَ لأنواع الخراطة ولعملية ثقب (Drill) على محور عمود الدوران. أما نوع التفريز المُرسَل إلى معالج لاحق للمخرطة فيُرفض ("a <kind> operation would be posted on the work spindle
- ...")، ما لم يحدد مساره زاوية C: فهذا عمل بالأدوات الدوّارة، إذ تدور الأداة وتُمسك الشغلة على المحور C.

## Facing

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![مسقط جانبي لأشواط قطرية تنفذ الخراطة الوجهية لطرف قضيب دوّار.](../../../operation-paths.svg#Facing)

**الغرض:** الخراطة الوجهية لطرف القضيب عموديًا على المحور، مع التقدم من أعلى القطعة إلى مستوى الخراطة الوجهية. اختره لتنظيف الطرف قبل خراطة المقطع؛ فنوع المقطع يخرط على طول القضيب، لا عبر طرفه.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Facing Plane Z | 25 فوق أعلى الخامة / أعلى الخامة / أعلى النموذج |
| Heights | عمق القطع (التغذية المحورية لكل درجة) | 0.5 |
| الأشواط | التفاوت | 0.05 |
| Feeds | معدل التغذية / معدل تغذية الغطس | 1200 / 300 |

يجب أن يبقى عمق القطع أقل من ضعف نصف قطر أنف اللقمة، وإلا بقيت الحافة البارزة بين الدرجات.

**حالات الرفض الشائعة:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (عمق القطع يتجاوز مدى وصول الأنف؛ قلّل عمق القطع)؛ "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (الخراطة الوجهية تتم بقوس لا بخط؛ ونصف قطر الأنف هذا نقطة رياضية، والنقطة لا تستطيع تسوية الوجه)؛ "nothing to face - the facing plane stands at or above the top of both the part and its stock" (لا يوجد وجه لتسويته: مستوى الخراطة الوجهية يقع عند أعلى القطعة وخامتها معًا أو فوقه)؛ "the facing ladder would run ... stations - the stepdown is far too fine ..." (سلّم الخراطة الوجهية سيمر بعدد كبير من المحطات: عمق القطع أدق بكثير مما ينبغي).

## Profile Rough

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![مسقط جانبي لأشواط التخشين المتتالية خارج مقطع مشكَّل بالخراطة.](../../../operation-paths.svg#ProfileRough)

**الغرض:** التخشين للمقطع الخارجي نزولًا على سلّم من الدرجات القطرية، مع ترك طبقة رقيقة لشوط التشطيب. اختره قبل Profile Finish؛ واختر Multi-Pass لتنفيذ التخشين والتشطيب في عملية واحدة.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| Heights | عمق القطع (قشرة على نصف القطر لكل درجة) | 0.5 |
| Heights | المادة المتروكة | 0.25 |
| الأشواط | التفاوت | 0.05 |
| Feeds | معدل التغذية / معدل تغذية الغطس | 1200 / 300 |

تغوص الأداة في أحد طرفي النافذة وتنزلق خارجةً من الطرف الآخر.

تقبل عملية Profile Rough قطعةً دورانية ذات مخروط وأكتاف عمودية. كان التوليد يرفض مثل هذا النموذج لأن متجهاته العمودية لا تشترك في محور دوران؛ وهو الآن يعيد مواءمة النقطة المشتركة للمتجهات العمودية على الأوجه المضلعة ضمن تفاوت المسافة المعتاد، ولا يستخدم المواءمة الجديدة إلا عندما تبقى كل نقطة تلامس أصلية ضمن ذلك التفاوت. تحتفظ فحوص الارتكاز والرفض بحدودها، وتظل القطعة ذات الكتلة الكبيرة البارزة خارج المحور مرفوضة برسالة تذكر اسمها.

**حالات الرفض الشائعة:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (عمق القطع يتجاوز مدى وصول الأنف: الكرة ذات نصف القطر هذا لا تزيل إلا قشرة بسماكة محددة؛ قلّل عمق القطع)؛ "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (قيمة المادة المتروكة هذه تعني خامة يجب إزالتها: شوط التشطيب هو المسؤول عن المقطع نفسه)؛ "nothing to turn - the height window holds no length of the bar" (لا يوجد ما يُخرط: نافذة الارتفاع لا تحتوي على أي طول من القضيب)؛ "the roughing ladder holds no rung" (سلّم التخشين لا يحتوي على أي درجة)؛ "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (سلّم التخشين سيمر بعدد كبير من الدرجات القطرية: عمق القطع غير مناسب إلى حد بعيد).

## Profile Finish

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![مسقط جانبي لشوط تشطيب واحد على طول مقطع مشكَّل بالخراطة.](../../../operation-paths.svg#ProfileFinish)

**الغرض:** مرور واحد لأنف اللقمة على طول المقطع النهائي. اختره بعد Profile Rough (أو بعد خامة قريبة أصلًا من الشكل المطلوب).

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| الأشواط | التفاوت | 0.05 |
| Feeds | معدل التغذية / معدل تغذية الغطس | 1200 / 300 |

لا يوجد عمق قطع: فالمرور الواحد هو النمط كله.

**حالات الرفض الشائعة:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (خراطة المقطع تتم بقوس لا بخط؛ ونصف قطر الأنف هذا نقطة رياضية، والنقطة لا تستطيع السير على مقطع)؛ "nothing to turn - the height window holds no length of the bar" (لا يوجد ما يُخرط: نافذة الارتفاع لا تحتوي على أي طول من القضيب)؛ "the turned profile has nothing to ride" (لا يوجد في المقطع المخروط ما يُسار عليه).

## Groove Rough

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![مسقط جانبي لغطسات متتالية للشفرة عبر مجرى.](../../../operation-paths.svg#GrooveRough)

**الغرض:** تعميق مجرى بشفرة مجارٍ، غطسةً بعد غطسة، مع ترك طبقة رقيقة على الجدران والقاع. اختره بدلًا من Profile Rough حيث يكون في المقطع تجويف معاكس (مجرى لا تستطيع لقمة ذات أنف الوصول إليه)؛ وأنهِ العمل بعملية Groove Finish.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| Heights | عمق القطع | 0.5 |
| Heights | المادة المتروكة | 0.25 |
| الأشواط | التفاوت | 0.05 |
| Feeds | معدل التغذية للغطس | 300 |

عرض الشفرة هو عرض الشق: يُقطع المجرى بمراكز موزعة عبر النافذة.

**حالات الرفض الشائعة:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (النافذة أضيق من الشفرة: لا يمكن للمجرى أن يتسع في الموضع المطلوب، أي لا يتحقق التوافق)؛ "a blade of width ... cuts no band ..." (شفرة بهذا العرض لا تقطع أي شريط)؛ "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (قيمة المادة المتروكة هذه تعني خامة يجب إزالتها: القاع هو القاع، ولا وجود لمادة متروكة سالبة)؛ "grooving needs a positive stepdown" (قطع المجرى يحتاج إلى عمق قطع موجب)؛ "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (كنس المراكز سيتطلب أشواطًا أكثر من الحد: الشفرة أضيق بكثير من أن تناسب النافذة).

## Groove Finish

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![مسقط جانبي لغطسات الشفرة حتى قاع المجرى النهائي.](../../../operation-paths.svg#GrooveFinish)

**الغرض:** غطسة واحدة لكل مركز حتى قاع المجرى، دون ترك أي مادة. اختره بعد Groove Rough.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| الأشواط | التفاوت | 0.05 |
| Feeds | معدل التغذية للغطس | 300 |

**حالات الرفض الشائعة:** حالات رفض النافذة والشفرة الخاصة بعملية Groove Rough، و"nothing to groove - the height window holds no length of the bar" (لا يوجد ما يُقطع فيه مجرى: نافذة الارتفاع لا تحتوي على أي طول من القضيب).

## Part

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![مسقط جانبي لمسار فصل قطري واحد باتجاه محور عمود الدوران.](../../../operation-paths.svg#Part)

**الغرض:** قطع القطعة المنتهية من القضيب بشفرة مجارٍ، عند مستوى الفصل. ينزل السلّم عبر كامل ارتفاع القضيب، وتضع الدرجة الأخيرة طرف الشفرة على المحور. اختره في النهاية.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Parting Plane Z | 25 فوق أعلى الخامة / أسفل النموذج |
| Heights | عمق القطع (التغذية على نصف القطر لكل درجة) | 0.5 |
| الأشواط | التفاوت | 0.05 |
| الأشواط | القطعة هي | الجزء المفصول |
| الأشواط | الخامة الخلفية | 0 |
| Feeds | معدل التغذية للغطس | 300 |
| مغذي القضيب | تحميل القضيب قبل القطع / تقديم القضيب | معطّل / مصدّ المغذي |
| مغذي القضيب | تفريغ القطعة بعد القطع / النقل إلى عمود الدوران الثانوي | معطَّل / معطَّل |
| مغذي القضيب | ميزانية المجس | معطّل |

يحدد **The part is** أيَّ الجزأين هو القطعة المنتهية. يُبقي **Cut-off piece** الجزءَ المقطوع من الطرف الحر. ويُبقي **Chuck piece** الجزءَ الموجود في الظرف ويقطع عقبًا من الطرف الحر. يبقى الشق بكامله على جانب الخردة من مستوى الفصل.

يُبعد **Back stock** الشق بكامله عن مستوى الفصل. تحتفظ القطعة بهذا المقدار من المادة على وجه طرفها من أجل شوط خراطة وجهية لاحق. القيمة صفر تضع جانب الشفرة على المستوى.

لا يشكّل تبويب مغذي القضيب أيًّا من مسارات الأدوات: فهو يحدد الإشارات التي يرسلها البرنامج المُخرَج حول القطع. يُرفض **Transfer to sub-spindle** عند بوابة البرنامج في ماكينة لا تحدد عمود دوران ثانيًا. أما **Probe budget** فتُخرج قياسًا للقطعة المنتهية، وتوقف الإخراج عندما ترتفع المادة فوق النموذج بأكثر من هذه الميزانية.

**حالات الرفض الشائعة:** "nothing to part - the parting plane stands off the end of the bar" (لا توجد قطعة لفصلها: مستوى الفصل يقع خارج طرف القضيب)؛ "nothing to part - the parting plane stands in the air past the bar's top" (لا توجد قطعة لفصلها: مستوى الفصل يقع في الهواء بعد أعلى القضيب)؛ "parting needs a positive stepdown" (الفصل يحتاج إلى عمق قطع موجب).

## Threading

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![مسقط لأشواط حلزونية متزامنة لقطع سن اللولب على قضيب دوّار.](../../../operation-paths.svg#Threading)

**الغرض:** قطع سن لولبي منمذج (مقطع دوراني على شكل V) بنقطة قطع واحدة باستخدام لقمة سن لولبي، في أشواط متزايدة العمق. يتجه كل شوط نحو الظرف.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| الأشواط | التفاوت | 0.05 |
| الأشواط | الخطوة | 2 |
| الأشواط | العمق | 1.08 |
| الأشواط | تغذية العمق | 0.4 |
| الأشواط | اتجاه السن | يميني |
| Feeds | معدل التغذية / معدل تغذية الغطس | 1200 / 300 |

تأتي زاوية شكل V من الأداة (زاوية شكلها)، لا من العملية. يُخرَج السن اليميني مع M03؛ واليساري مع M04، مع تركيب اللقمة للدوران العكسي. يُخرج قطع سن اللولب عدد دورات ثابتًا (G97).

يكرّر **Repeat each depth**، وهو متوقف افتراضيًا في Passes، كل شوط تخشين بالعمق والجانب وطور الحلزون نفسها. وهو لا يكرّر أشواط التشطيب ولا أشواط الإعادة (spring) عند قاع السن. يحمل خرج G32/G33 هذه الأشواط المكرّرة؛ أما دورتا G76 في Fanuc وTormach PathPilot فترفضان هذا الخيار لأن دوراتهما تقطع كل عمق تخشين مرة واحدة.

مع خيار المعالج اللاحق **G76** الخاص بـ Fanuc، يصف سماح التشطيب وعدد أشواط الإعادة (spring) الأشواطَ التي جرى التحقق منها. يكتب سن اللولب المتري الافتراضي الآن `R0.4` بدلًا من `R0`، لتجنّب شوط إضافي بالعمق الكامل. ويبقى G32 هو الخرج الافتراضي. ترفض G76 التغلغل المتناوب، أو سن اللولب بشوط واحد، أو ضعف زاوية الجانب إذا كان غير 0 أو 29 أو 30 أو 55 أو 60 أو 80 درجة. كما ترفض جدول الكلمات المقرّبة الذي لا يمكنه مطابقة عدد الأشواط المتحقق منه. هذه فحوصات برمجية؛ ولا يزال سلوك G76 بالتغلغل على الجانب في Fanuc يحتاج إلى تجربة تشغيل على وحدة التحكم. اقرأ البرنامج وتأكد من دورة وحدة التحكم قبل التشغيل.

ترفض نواة سن اللولب أي خطوة أو عمق أو تغلغل لا يكون محدودًا وموجبًا، وأي معدل تغذية أو معدل تغذية غطس لا يكون محدودًا، وتذكر العنصر المرفوض باسمه. ولا تكتب حركات لها.

**رسائل الرفض الشائعة:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (لا يوجد ما يُقطع سن لولبي فيه: لا يقع في النافذة أي قاع تحت سطح القضيب؛ فقطع اللولب يقطع سن اللولب المُنمذج)؛ "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (لقمة القطع أعرض من أن تلائم هذه الخطوة: شكل V أعرض من المجرى المطلوب قطعه)؛ "a thread ... deep on a bar of ... crest radius runs past the axis ..." (سن اللولب بهذا العمق على قضيب بنصف قطر القمة هذا يتجاوز المحور)؛ "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (عمق سن اللولب يقع ضمن تفاوته، فلا يمكن تمييز قاعه من قمته: زِد عمق سن اللولب أو ضيّق التفاوت)؛ "the bar's axis stands ... degrees off the spindle ..." (محور القضيب مائل عن عمود الدوران)؛ "the thread would run more than ... turns ..." (سيمتد سن اللولب أكثر من عدد اللفات المسموح)؛ "threading needs a positive pitch" (قطع اللولب يحتاج إلى خطوة موجبة) (أو عمق، أو تغلغل).

## Chamfer

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![مسقط جانبي لشوط خراطة على شطف مُنمذج.](../../../operation-paths.svg#Chamfering)

**الغرض:** تتبّع شطف موجود أصلًا في النموذج، بزاوية محددة، باستخدام لقمة قطع للخراطة. اخترها بدلًا من عملية تشطيب المقطع (Profile Finish) لقطع مخروط مُنمذج واحد بمفرده، داخل نافذة ضيقة.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| الأشواط | التفاوت | 0.05 |
| الأشواط | الزاوية من الأسطوانة | 45° |
| Feeds | معدل التغذية / معدل تغذية الغطس | 1200 / 300 |

**رسائل الرفض الشائعة:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (النموذج ليس شطفًا بهذه الزاوية في هذه النافذة: سطحه يبتعد عن المخروط المحدد عند هذا الموضع؛ نمذِج الوجه أو ضيّق النافذة عليه)؛ "a chamfer of ... degrees is a face - facing is its own kind" (الشطف بهذه الزاوية هو وجه، وتسوية الوجه نوع قائم بذاته)؛ "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (الشطف بهذه الزاوية هو أسطوانة، وهذا النوع لا يتعامل إلا مع المخروط).

## Taper

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![مسقط جانبي لشوط خراطة على امتداد استدقاق مُنمذج.](../../../operation-paths.svg#TaperTurning)

**الغرض:** تتبّع استدقاق مُنمذج بين قطرين محددين باستخدام لقمة قطع للخراطة.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| الأشواط | التفاوت | 0.05 |
| الأشواط | القطر السفلي / القطر العلوي | 20 / 16 |
| Feeds | معدل التغذية / معدل تغذية الغطس | 1200 / 300 |

القطران وعدٌ يجب أن يفي به النموذج ضمن التفاوت.

**رسائل الرفض الشائعة:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (النموذج ليس المخروط المحدد: سطحه يبتعد عن خط الاستدقاق عند هذا الموضع؛ خشّن القضيب قربه أو أضِف مقطع المخروط إلى النموذج نفسه)؛ "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (هذا القطر ليس مقاسًا: طرفا الاستدقاق يقعان على المحور أو)؛ "a taper that stands on the axis at both ends is a line, not a part ..." (الاستدقاق الذي يقع طرفاه على المحور خط وليس قطعة).

## Multi-Pass

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![مسقط جانبي لأشواط التخشين والتشطيب على امتداد مقطع مشغَّل بالخراطة.](../../../operation-paths.svg#MultiPassTurning)

**الغرض:** تخشين المقطع الخارجي وتشطيبه في عملية واحدة: سلّم تخشين المقطع (Profile Rough)، ثم أشواط التشطيب التي تتقاسم المادة المتروكة. اخترها بدلًا من الزوج المكوّن من تخشين المقطع (Profile Rough) وتشطيب المقطع (Profile Finish) عندما تنفّذ أداة واحدة كليهما.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| الأشواط | التفاوت | 0.05 |
| الأشواط | عمق القطع | 0.5 |
| الأشواط | المادة المتروكة | 0.25 |
| الأشواط | أشواط التشطيب | 3 |
| Feeds | معدل التغذية / معدل تغذية الغطس | 1200 / 300 |

**رسائل الرفض الشائعة:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (الخراطة متعددة الأشواط دون شوط تشطيب تترك الخامة قائمة: فالتشطيب هو المسؤول عن المقطع)؛ "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (هذا العدد من أشواط التشطيب تسلسل تلميع وليس برنامج خراطة، ولهذا النوع حد أقصى لعدد السلالم)؛ ورسائل الرفض الخاصة بعمق القطع والمادة المتروكة في تخشين المقطع (Profile Rough).

## Form

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![مسقط جانبي لأداة تشكيل تغطس في مجرى منحنٍ.](../../../operation-paths.svg#FormTurning)

**الغرض:** تغطيس شكل مُنمذج (مجرى دوراني ذو قاع منحنٍ) باستخدام أداة تشكيل (form gauge) يطابقه تاجها المجلوخ. اخترها بدلًا من تخشين المجرى (Groove Rough) عندما يكون القاع قوسًا تحمله أداة التشكيل.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| الأشواط | التفاوت | 0.05 |
| Feeds | معدل التغذية / معدل تغذية الغطس | 1200 / 300 |

لا يوجد عمق لضبطه: فالنموذج يحدده، والتاج يأتي من الأداة.

**رسائل الرفض الشائعة:** "nothing to form - no surface stands ... down from the bar in this window ..." (لا يوجد ما يُشكَّل: لا يوجد سطح تحت القضيب في هذه النافذة)؛ "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (التاج بنصف القطر هذا ليس قوسًا أصلًا: القاع المستوي يحتاج إلى نصل عريض)؛ "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (الشريط بهذا العرض مجلوخ إلى ما يتجاوز مدى وصول تاجه: اجلخه أضيق أو اجعل التاج أقل عمقًا)؛ "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (تحوي النافذة عددًا من الأسطح المشكَّلة أكثر مما تبرمجه هذه النواة في عملية واحدة؛ نفّذ تقسيم النافذة)؛ "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (التاج الملائم للقاع عند هذا الموضع يقع على المحور أو يمتد عبره: هذا ثقب، والثقوب من عمل توسيع الثقوب).

## Bore

<!-- catalog:examples:start -->
**حالات أمثلة**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![مسقط جانبي لقضيب توسيع الثقوب وهو يتتبع جدار ثقب موجود.](../../../operation-paths.svg#BoringTurning)

**الغرض:** خراطة الجدار الداخلي لثقب موجود أصلًا في القطعة، بقضيب توسيع ثقوب يتتبع الجدار بأنفه. اخترها لقطر داخلي موجود في النموذج؛ وحيث يكون النموذج صلبًا على المحور فإنها ترفض، لأن توسيع الثقوب لا يقوم بعمل المثقاب.

| علامة التبويب | الإعداد | الافتراضي |
|---|---|---|
| Heights | Clearance Z / Top of Part Z / Bottom of Part Z | 25 فوق أعلى الخامة / أعلى النموذج / أسفل النموذج |
| الأشواط | التفاوت | 0.05 |
| Feeds | معدل التغذية / معدل تغذية الغطس | 1200 / 300 |

المقاس الذي يحققه التجويف يأتي من نصف قطر أنف القضيب، المضبوط على الأداة.

**رسائل الرفض الشائعة:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (لا يوجد ما يُنفَّذ فيه توسيع الثقوب: لا يوجد فراغ ثقب مفتوح في النافذة؛ فعند هذا الموضع يكون المحور معدنًا صلبًا، والثقب بالمثقاب ليس من مهام هذه العملية)؛ "the window's bottom stands within the nose's reach of the hole's floor ..." (أسفل النافذة يقع ضمن مدى وصول الأنف إلى قاع الثقب)؛ "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (أعلى النافذة يقع ضمن مدى وصول الأنف إلى سقف؛ اخفض top Z إلى قيمة لا تزيد على المذكورة)؛ "nothing to bore - the window holds no wall off the axis" (لا يوجد ما يُنفَّذ فيه توسيع الثقوب: لا تحوي النافذة أي جدار بعيد عن المحور).

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ar&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ar&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
