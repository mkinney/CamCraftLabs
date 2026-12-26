+++
title = "استراتيجية مسارات الأدوات"
description = "التخشين التكيفي والتقليدي، والتفريز الهابط والتفريز الصاعد، واستراتيجيات التشطيب وتشغيل المتبقيات."
weight = 3
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

## المبادئ

**التخشين التقليدي** يفرّغ الجيب بحلقات إزاحة متتالية أو بخطوط متوازية. عند الزوايا وعند إغلاق الحلقة، تتعشق الأداة فجأة بمادة أكثر، فيقفز الحمل. ويجب ضبط معدل التغذية والعمق على أسوأ نقطة.

**التخشين التكيفي (بتعشيق ثابت)** يشكّل المسار بحيث يبقى تعشيق الأداة قريبًا من حد مضبوط في كل مكان، بأقواس بدلًا من الانعطافات الحادة. ولأن الحمل منتظم، فإنه يسمح بقطع محوري أعمق ومعدل تغذية أعلى، ويوزّع التآكل على كامل طول المجاري.

**التفريز الهابط مقابل التفريز الصاعد.** في التفريز الهابط تدور الأداة في اتجاه معدل التغذية نفسه عند نقطة التلامس: يبدأ الرايش سميكًا وينتهي رقيقًا. وهو يعطي عادةً تشطيبًا أفضل واحتكاكًا أقل، ويسحب الأداة إلى داخل القطع، لذا يحتاج إلى ماكينة خالية من الخلوص العكسي (backlash). أما التفريز الصاعد فيبدأ رقيقًا وينتهي سميكًا، ويدفع الأداة بعيدًا. وقد يكون أفضل أحيانًا عند تخشين قشرة سطح صلبة. والتفريز الهابط هو الخيار الافتراضي المعتاد.

**اختيار استراتيجية التشطيب حسب السطح.** الجدران شديدة الانحدار تناسبها الأشواط التي تتبع مستويات Z ثابتة (waterline). والمناطق قليلة الميل والمستوية تناسبها الأشواط التي تتبع السطح بخطوط متوازية، لأن التباعد في أشواط waterline يزداد كلما صار السطح أكثر استواءً. والقيعان يناسبها شوط مستوٍ واحد. وتحتاج معظم قطع 3D إلى النوعين معًا: قسّم حسب الميل، بحيث تقطع كل استراتيجية الأسطح التي تجيدها.

**تشغيل المتبقيات.** بعد استخدام أداة كبيرة، تبقى مادة في الزوايا والمناطق الضيقة. ويمكن قصر عملية لاحقة بأداة أصغر على تلك المناطق وحدها بدلًا من إعادة قطع كل شيء.

## ما يفعله CamCraft

- **Adaptive** نوع من العمليات (2D). يختار **Method** فيها بين **Spiral** و**Trochoidal**، مع **Optimal load** و**Stock to leave** في تبويب Passes. وتوفّر طريقة Trochoidal أيضًا **Max engagement** و**Loop width** و**Return** (**Auto** أو **Microlift** أو **Retract**). أما **Forward step** فيتبع عملية الشق المنفصلة Trochoidal Slot. ولجيب 3D أيضًا استراتيجية تكيفية لكل مستوى.
- **Climb milling** خانة اختيار في تبويب Feeds (معدلات التغذية) في أنواع التفريز.
- يوفّر **3D Finish** الأنواع Waterline وParallel وParallel - multi وScallop وRadial وSpiral وContour (كنتور) وProject و**Steep and shallow** وFlat وPencil وCorner وRamp وMorphed spiral وGeodesic وBlend وMorph وFlow. ويتولى **Steep and shallow** تقسيم السطح حسب الميل، مع إعداد لكل جانب.
- **Rest roughing** خانة اختيار في جيب 3D: سلّم ختامي من المستويات يقطع ما تتركه المستويات قائمًا. وعبر الإعدادات المتتالية، يمكن نقل الخامة من الإعداد السابق بحيث ترى الفحوص اللاحقة ما تركه الإعداد الأسبق.
- يسير التشطيب من نوع Pencil على الزوايا المقعرة التي تتركها كرة مرجعية أكبر دون قطع.

القائمة الكاملة للأنواع وإعداداتها موجودة في صفحة [العمليات](@/guide/operations/_index.md)؛ أما ترتيبها فيتناوله [ترتيب العمليات](@/guide/check-and-post/order-of-operations.md).

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
