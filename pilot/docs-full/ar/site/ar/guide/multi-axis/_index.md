+++
title = "تعدد المحاور"
description = "التشغيل متعدد المحاور المفهرس والمتزامن: ما يفعله CamCraft لكل نوع، وكيفية إعداده، وما يجري فحصه."
sort_by = "weight"
weight = 5
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

يضيف التشغيل متعدد المحاور محاور دوّارة إلى المحاور الخطية الثلاثة. يغطي هذا القسم الأنواع الأربعة للتشغيل متعدد المحاور، وما يفعله CamCraft لكل منها، وما تعدّه أنت، وما يفحصه قبل إخراج البرنامج. وهو يصف البرنامج على `main` ويذكر بوضوح المواضع التي لا توجد فيها ميزة بعد.

| النوع | المحاور الدوّارة | ما يسميه CamCraft | الصفحة |
|---|---|---|---|
| 4 محاور مفهرسة (3+1) | يدور محور دوّار واحد إلى زاوية ثابتة، ثم يجري القطع بـ 3 محاور | مستوى مائل (3+2) بزاوية A فقط | [التشغيل المفهرس](@/guide/multi-axis/indexed.md) |
| 5 محاور مفهرسة (3+2) | يثبت محوران دوّاران على اتجاه ثابت، ثم يجري القطع بـ 3 محاور | مستوى مائل (3+2) بالمحورين A وB | [التشغيل المفهرس](@/guide/multi-axis/indexed.md) |
| 4 محاور مستمرة | يدور محور دوّار واحد أثناء القطع | Rotary Contour، Rotary Parallel، Rotary Offset، Rotary Flow، Rotary Guided | [4 محاور مستمرة](@/guide/multi-axis/continuous-4-axis.md) |
| 5 محاور متزامنة | تتحرك جميع المحاور معًا | 5-Axis Contour، 5-Axis Parallel، Swarf، Advanced Swarf، 5-Axis Flow، Multi-Axis Rough، Multi-Axis Contour، Multi-Axis Deburr | [5 محاور متزامنة](@/guide/multi-axis/simultaneous-5-axis.md) |

اقرأ أولًا [الماكينات والكينماتيكا وTCP](@/guide/multi-axis/machines-and-tcp.md): فملف الماكينة الذي تحمّله يحدد ما هو مسموح، والمعالج اللاحق الذي تختاره يحدد هل تُخرَج الحركات المائلة أصلًا. وتبيّن قائمة [الفحوص](@/guide/multi-axis/checks.md) ما يُرفض وما يقتصر على التحذير.

## الماكينات المرفقة التي تحتوي على محور دوّار

من بين ملفات الماكينات في `assets/machines/`، تصرّح ستة ملفات بمحور دوّار. وكل ماكينة أخرى مرفقة هي ذات 3 محاور (أو مخرطة).

| ملف الماكينة | المحاور الدوّارة | ملاحظات |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + طاولة دوّارة) | A حول X، المشوار من -360000 إلى 360000 درجة، دون `nose_to_axis` | طاولة A. تقترن بـ `doosan-dnm.cps`. لا يعطي الكتالوج قيمة المسافة من أنف عمود الدوران إلى المحور، ولذلك ترفض كل عملية إلى أن يصرّح الإعداد بقيمته الخاصة (`SetSetupNoseToAxis`). والماكينة العادية ذات 3 محاور هي `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A حول X، دون حد مصرّح به لمشوار A، `nose_to_axis` 10.6 inches | طاولة A. تقترن بـ `tormach.cps`، الذي يفهرس A ويُخرج A يدور داخل العملية (`G93`). ويصرّح الملف بمعدل لـ A قدره 360 درجة في الدقيقة. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A حول X (`table_rh`)، دون حد مصرّح به لمشوار A، `nose_to_axis` 457.6 mm | طاولة A. تقترن بـ `haas.cps`، الذي يفهرس A ويُخرج A يدور داخل العملية (`G93`). ويصرّح الملف بمعدل لـ A قدره 4500 درجة في الدقيقة. والماكينة العادية ذات 3 محاور هي `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (رأس مائل بـ 5 محاور) | A حول X وB حول Y، كل منهما من -120 إلى 120 درجة، ويحملان الرأس | إمالة من نوع رأس-رأس. وهي الماكينة ذات 5 محاور في المجموعة. |
| `ac-trunnion-mach4.mch` (مرتكز دوّار AC بـ 5 محاور (Mach4، مثال)) | A حول X، من -120 إلى 30 درجة، ويحمل C حول Z، من -720 إلى 720 درجة | مرتكز دوّار من نوع طاولة-طاولة لـ `mach4.cps`، دون تحكم بطرف الأداة. وهو مثال: كل رقم فيه مختلق، فاستبدل بالمشاوير ومحور ارتكاز A وإزاحة C القيم المقيسة على ماكينتك. |
| `millturn.mch` (متعددة المهام بـ 5 محاور) | C حول Z، من -360 إلى 360 درجة | خراطة وتفريز (أدوات دوّارة)؛ المحور C لا يُميل شيئًا. |

لإضافة محور دوّار إلى ملف ماكينتك، اتبع [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): صرّح بجزء الماكينة الدوّار مع اتجاه `axis` الخاص به، و`travel` الخاص به بالدرجات، و(في حالة طاولة تدير الشغلة) `nose_to_axis` الخاص به.

## صفحات ذات صلة

- توجد مهمة مفهرسة كاملة على Tormach 770MX وmicroARC 4، من النموذج حتى البرنامج المُخرَج، في [أول قطعة لك بـ 4 محاور](@/guide/getting-started/first-4axis-part.md).
- توجد مهمة مستمرة على الماكينة نفسها، من النموذج حتى البرنامج المُخرَج وقطع في الهواء، في [أول برنامج مستمر لك بـ 4 محاور](@/guide/getting-started/first-continuous-4axis-part.md).
- يوجد مرجع كل عملية من العمليات متعددة المحاور في [العمليات متعددة المحاور](@/guide/multi-axis/operations-multiaxis.md).
- ما يعنيه كل نوع من الماكينات للإعدادات والعمليات موضّح في [أنواع الماكينات](@/guide/check-and-post/machines.md).
- إذا رُفض الإخراج بالمعالج اللاحق، فراجع [قراءة رسالة الرفض](@/guide/reference/refusals.md).

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
