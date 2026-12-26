+++
title = "إعادة توليد الكل من وكيل"
description = "أعد بناء كل مسارات الأدوات في البرنامج عبر MCP، في خطوة تراجع واحدة."
weight = 4
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

يستطيع الوكيل المتصل بـ[خادم MCP](@/guide/automate/mcp.md) إعادة بناء البرنامج كله، مثل **Regenerate all** في التطبيق:

```
generate { "all": true }
```

- تُعاد توليد كل عملية في البرنامج بترتيب البرنامج، سواء كانت محدَّثة أم لا.
- الاستدعاء كله خطوة تراجع واحدة: يعيد `undo` واحد كل النتائج السابقة.
- العملية المرفوضة لا توقف الاستدعاء. يذكر الخطأ اسم كل عملية مرفوضة، سطرًا لكل منها، ثم `generated: A, B` مع العمليات التي تم توليدها.
- لا يمكن تمرير `all` مع `name`. و`all: false` هو نفسه `generate` العادي، الذي يتخطى العمليات المحدَّثة بالفعل.

في وضع **بلا واجهة** (`camcraft-cli mcp`) يُنفَّذ الاستدعاء في العامل الخلفي، عملية واحدة في كل مرة، ولا يكتب شيئًا حتى تنتهي العملية الأخيرة:

- إرسال `notifications/cancelled` لهذا الاستدعاء يترك المستند كما كان.
- أي تعديل أو تراجع أثناء تنفيذه يلغي الاستدعاء كله (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- يُرفض استدعاء `generate` ثانٍ أثناء تنفيذه.

في الوضع المتصل (`--connect`) يُنفَّذ الاستدعاء بشكل متزامن.

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
