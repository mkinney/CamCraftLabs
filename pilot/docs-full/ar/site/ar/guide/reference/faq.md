+++
title = "الأسئلة الشائعة"
description = "إجابات سريعة وأماكن العثور على المساعدة."
weight = 7
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

## لا يبدأ CamCraft على Windows، أو يتجمّد حاسوبي. ماذا أجرّب؟

ابدأ بـ [استكشاف أخطاء Windows وإصلاحها](@/guide/reference/windows-troubleshooting.md). فهو يشرح خيارات الواجهة الخلفية للرسوميات، وفحوصات الحاسوب المتجمّد، وما يجب تضمينه في تقرير المشكلة. وإذا عرض CamCraft رسالة رفض، فابحث عنها في [استكشاف الأخطاء وإصلاحها](@/guide/reference/troubleshooting.md).

## يبدو برنامجي الناتج من المعالج اللاحق خاطئًا في عارض G-code على الإنترنت

قارن أولًا البرنامج بعرض مسارات الأدوات في CamCraft. إذا بدا عرض مسارات الأدوات صحيحًا، فتحقق من إعدادات برنامج العرض لديك قبل الإبلاغ عن خطأ في المعالج اللاحق:

- **وضع المخرطة أو القطر**: أوقف وضع المخرطة/القطر لبرامج التفريز (على سبيل المثال، **Diameter Mode (Lathe)** في NC Viewer ينصّف قيم X ويشوّه الأقواس).
- **الوحدات**: طابق وحدات برنامج العرض (`mm` أو `inch`) مع مخرجات المعالج اللاحق.
- **وضع مركز القوس**: طابق `G90.1` (مطلق) أو `G91.1` (تزايدي) مع ما يُخرجه المعالج اللاحق.

إذا ظل البرنامج يبدو خاطئًا بعد التحقق من تلك الإعدادات، فأرفق ببلاغ الخطأ اسم المعالج اللاحق وملف المشروع وبرنامج G-code الصادر منه.

<a id="support-camcraft"></a>

## ادعم CamCraft

ادعم CamCraft عبر [GitHub Sponsors](https://github.com/sponsors/NeoTech) أو قدّم [تبرعًا على Ko-fi](https://ko-fi.com/camcraft).

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
