> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour على نموذج كامل

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

عملية **2D Contour** دون تحديد أوجه أو حواف تقطع حول القطعة بأكملها. عندما تتسع القطعة نحو الخارج أسفل Top Z (كتف، أو درجة، أو شطف)، يتبع الكنتور كل محيط أدنى وأعرض نزولًا إلى Bottom Z.

## المحيط الجديد ينزل على مراحل من Top Z

لا يعرف الكنتور محيط الخامة. فهو يفترض أن المادة خارج القطعة ترتفع حتى Top Z، أو حتى أعلى الخامة عندما تعلو الخامة فوق Top Z. المحيط الذي يمتد وصوله إلى خارج كل شوط قُطع قبله يُقطع من Top Z نزولًا، بعمق قطع واحد في كل مرة. ولا يكون الشوط الأول للمحيط الجديد مدفونًا أبدًا عند المستوى الذي يظهر فيه ذلك المحيط.

## الشريط الرفيع في شطف قليل الاتساع

المحيط الذي يقل وصوله إلى خارج الأشواط المقطوعة قبله عن 0.05 mm لا يُنزَل إليه على مراحل من Top Z. بل يُقطع عند مستواه فقط. ويقطع ذلك الشوط أيضًا الشريط الرفيع خارج الأشواط السابقة، بكامل الارتفاع من Top Z نزولًا إلى الشوط، في قطع واحد.

يحدث هذا في شطف قليل الاتساع أو ميل سحب طفيف: إذ يتسع كل نطاق عمق عندئذ بأقل من 0.05 mm. حالة مقيسة: شطف دائري يتسع 0.02 mm لكل mm من العمق، مع عمق قطع 2 mm، يترك أشرطة بعرض 0.04 mm. ويقطع النطاق الأخير شريطه بارتفاع 20 mm، من Top Z نزولًا إلى Bottom Z.

يكون التعشيق القطري في مثل هذا القطع أقل من 0.05 mm، كما في شوط تشطيب خفيف، لكنه يمتد على كامل طول الشفرة الداخل في القطع. إذا كانت أداتك أو مادتك لا تتحمل ذلك، فاستخدم عمق قطع أصغر، أو اقطع الشطف بعملية خاصة به.

## الملاحظات التي يعطيها الكنتور

- "the outline changes between Z a and Z b but has no floor level there" (يتغير المحيط بين Z a وZ b لكن لا يوجد هناك مستوى قاع): الجدار الواقع بين نطاقَي عمق ليس فيه مستوى يمكن للأداة أن تقف عنده بعيدًا عن القطعة. لا يُقطع ذلك الجدار. استخدم عمق قطع أصغر.
- "the ring at (x, y) has no floor level between Z a and Z b" (الحلقة عند (x, y) ليس لها مستوى قاع بين Z a وZ b): الأمر نفسه لمحيط واحد من نطاق يقطع محيطات أخرى.
- "stock stays near (x, y) between the sweeps of two outlines" (تبقى خامة قرب (x, y) بين كنس محيطين): لا يزيل الكنتور الخامة الواقعة بين الأشواط حول محيطين.
- "levels below skipped" (تُخطيت المستويات السفلى): ينتهي محيط على مادة صلبة من القطعة، ولا يقطع أي نطاق لاحق المستويات التي تحته. وحيث يتعذر أخذ مقطع للقطعة، يتوقف الكنتور هناك بدلًا من ذلك ويسمّي ذلك في رسالته. أما التجويف الذي يضيق إلى الأسفل فلا يعطي مثل هذه الملاحظة: يُقطع التجويف الأضيق في النطاق التالي.

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28ar%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ar&commit=485ba2026fa8702e87091060be95f53cab10e857) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28ar%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ar&commit=485ba2026fa8702e87091060be95f53cab10e857).
