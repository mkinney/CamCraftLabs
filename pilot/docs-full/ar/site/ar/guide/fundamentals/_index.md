+++
title = "أساسيات CAM"
description = "تحديات التشغيل الأساسية التي يقوم عليها البرنامج الجيد، وما يفعله CamCraft إزاء كل منها."
sort_by = "weight"
weight = 8
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

لا تزيد جودة مسارات الأدوات على جودة قرارات التشغيل التي تقف خلفها. تشرح هذه الصفحات التحديات التي تواجهها كل مهمة CAM، بمصطلحات التشغيل العامة، ثم تذكر بوضوح ما يفعله CamCraft إزاء كل منها: أي إعداد يتولاه، وما الذي تفحصه بوابة البرنامج، وما الذي يُترك لك عند الماكينة.

المبادئ هي معرفة عامة بالتشغيل: الصيغ القياسية والعادات التي تتناقلها الورشة. وهي ليست جداول معدل التغذية والسرعات. لا يعرف CamCraft ماكينتك ولا دفعة المادة لديك ولا تجهيزة التثبيت لديك، لذا حيثما تقول صفحة "check" (افحص)، فالفحص مسؤوليتك. وحيثما لا توجد في CamCraft ميزة لأمر ما، تذكر الصفحة ذلك.

1. [معدل التغذية والسرعات](@/guide/fundamentals/feeds-and-speeds.md)
2. [اختيار الأداة ومدى الوصول](@/guide/fundamentals/tool-selection.md)
3. [استراتيجية مسارات الأدوات](@/guide/fundamentals/toolpath-strategy.md)
4. [الصلابة والاهتزاز الارتجاجي والانحراف](@/guide/fundamentals/rigidity.md)
5. [إخلاء الرايش وسائل التبريد](@/guide/fundamentals/chips-and-coolant.md)
6. [تشطيب السطح والتفاوت](@/guide/fundamentals/surface-finish.md)
7. [التحقق من البرنامج بالتجربة](@/guide/fundamentals/proving-out.md)
8. [خصوصيات المعالج اللاحق والماكينة](@/guide/fundamentals/post-and-machine.md)

## صفحات الدليل ذات الصلة

لهذه الموضوعات صفحات خاصة بها. وتلخّصها صفحات الأساسيات وتضع روابط إليها بدلًا من تكرارها:

- [ترتيب العمليات](@/guide/check-and-post/order-of-operations.md)
- [تثبيت الشغلة وتجهيزات التثبيت](@/guide/set-up/workholding.md)
- [أنواع الماكينات](@/guide/check-and-post/machines.md)
- [العمليات متعددة المحاور](@/guide/multi-axis/operations-multiaxis.md)
- [الوحدات والإحداثيات](@/guide/reference/units-and-coordinates.md)
- [سير العمل الشائع](@/guide/getting-started/workflows.md)
- [استكشاف الأخطاء وإصلاحها](@/guide/reference/troubleshooting.md)
- [مسرد المصطلحات](@/guide/reference/glossary.md)
- [العمليات](@/guide/operations/_index.md) و[الإعدادات](@/guide/set-up/setups.md) و[المعالجة اللاحقة](@/guide/check-and-post/posting.md) و[قراءة رسالة الرفض](@/guide/reference/refusals.md)

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
