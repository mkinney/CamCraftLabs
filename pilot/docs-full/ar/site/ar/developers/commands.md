+++
title = "الأوامر والتراجع"
description = "كل تغيير في المستند هو أمر يمكن التراجع عنه."
weight = 2
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

## كل شيء أمر

لا يكون أي تغيير في المستند أبدًا كتابةً مباشرة في حقل من واجهة المستخدم. بل هو **أمر**: قيمة تعرف كيف تطبّق نفسها على عالم ECS وكيف تعكس نفسها بدقة تامة.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

السجل (`History` في `crates/app/src/commands/mod.rs`) هو مكدس خطي للتراجع/الإعادة يضم الأوامر المنفّذة، وهو المصدر الوحيد للحقيقة بشأن ما يمكن أن يفعله التراجع (Ctrl+Z، وCmd+Z على macOS) والإعادة (Ctrl+Y، وCmd+Y على macOS). تنفيذ أمر جديد يمسح مكدس الإعادة. ويتتبع السجل أيضًا العمق عند آخر حفظ، ولذلك فإن التراجع حتى نقطة الحفظ يجعل المستند غير معدّل من جديد.

أمثلة: `CreateOperation`، `DeleteOperation`، `ChangeTool`، `EditOperationParams`، `SetStock`، `SelectEntity`، `ActivateSetup`، `LoadMachine`، `SetUnits`. حالة العرض المؤقتة (تمرير المؤشر، والكاميرا، ومعاينات السحب، وموضع تشغيل المحاكاة) تعمل بنمط الرسم الفوري ولا يمكن التراجع عنها.

## التحقق من الصحة عند الإنشاء

يتحقق الأمر من مدخلاته عند إنشائه، لا عند تنفيذه. تُرفض الخامة المشوهة أو اسم الإعداد الفارغ أو التغيير الذي لا يغيّر شيئًا بخطأ `CommandError` يذكر المشكلة، فلا تدخل المدخلات السيئة السجل أبدًا، ويكون `apply` / `invert` مجرد عمليات كتابة بسيطة لا يمكن أن تفشل في منتصف الطريق.

## الأوامر تأتي مع أداة MCP

يشغّل `camcraft-cli mcp` خادم Model Context Protocol يتيح لوكيل ذكاء اصطناعي قيادة CamCraft؛ وتستدعي أدواته (في `crates/app/src/mcp/`) الأوامر القابلة للتراجع نفسها التي تستخدمها الواجهة الرسومية. تجد طريقة تشغيله واستخدامه في [دليل وكلاء الذكاء الاصطناعي (MCP)](@/guide/automate/mcp.md). طلب السحب الذي يضيف أمرًا موجَّهًا للمستخدم يضيف أيضًا أداة MCP الخاصة به، أو يفتح مسألة متابعة لها.

## الحذف يحرر كل شيء

حذف كيان يحرر كل مورد مرتبط به، مثل مسارات الأدوات المخزنة مؤقتًا وشبكات المادة المتبقية لعملية محذوفة. ويُعامَل أي تسرب على أنه خلل حرج.

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
