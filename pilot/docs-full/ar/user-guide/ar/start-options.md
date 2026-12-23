> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# بدء تشغيل CamCraft: الخيارات ومتغيرات البيئة

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

شغّل `camcraft-ui --help` لطباعة كل خيارات بدء التشغيل وكل متغيرات البيئة. لا تُفتح أي نافذة. ويطبع `camcraft-ui --version` رقم الإصدار.

يمكن كتابة الخيار بالصيغة `--option value` أو بالصيغة `--option=value`. للخيار الأولوية على متغير البيئة المقابل له. والخيار الذي لا يعرفه البرنامج يعطي خطأً يذكر اسمه. ولا يبدأ البرنامج في هذه الحالة.

## الخيارات

| الخيار | القيمة | متغير البيئة | الافتراضي | ما يفعله |
|---|---|---|---|---|
| `--help`, `-h` | لا يوجد | لا يوجد | متوقف | يطبع نص المساعدة ثم ينهي البرنامج. |
| `--version` | لا يوجد | لا يوجد | متوقف | يطبع رقم الإصدار ثم ينهي البرنامج. |
| `--headless` | لا يوجد | لا يوجد | متوقف | التشغيل بلا نافذة: فحص ذاتي قصير لعرض 3D. عند تحديد ملف، يفتح التشغيلُ ذلك الملف ويرسمه بدلًا من العيّنة؛ والملف الذي لا يُفتح يُفشل التشغيل. |
| `--ui` | `<name>` | لا يوجد | `egui` | اختيار الواجهة. لا يوجد سوى `egui`. |
| `--gpu-backend` | `dx12` أو `metal` أو `vulkan` أو `gl` | `CAMCRAFT_GPU_BACKEND` | تلقائي | تجربة نظام الرسوميات هذا أولًا. |
| `--gpu` | جزء من اسم المهايئ | `CAMCRAFT_GPU` | تلقائي | استخدام بطاقة الرسوميات التي يحتوي اسمها على هذا النص. |
| `--mcp-port` | رقم المنفذ | `CAMCRAFT_MCP_PORT` | متوقف | فتح خادم MCP لوكلاء الذكاء الاصطناعي على هذا المنفذ المحلي. |
| `--mcp-idle-timeout` | ثوانٍ صحيحة (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | مهلة الخمول لعملاء MCP الأحياء ولعملاء رابط الواجهة المصادَق عليهم. تعطّل القيمة `0` انتهاء الصلاحية بسبب الخمول. وتظل لرسالة الترحيب (hello) في رابط الواجهة مهلتها البالغة خمس ثوانٍ. |
| `--no-activate` | لا يوجد | لا يوجد | متوقف | إظهار النافذة دون جعلها نافذة المقدمة. وتحتفظ النافذة التي لديها التركيز به. |
| `--minimized` | لا يوجد | لا يوجد | متوقف | بدء التشغيل والنافذة مصغّرة. لا تأخذ التركيز ولا تغطي أي نافذة أخرى. ويفعّل هذا أيضًا `--no-activate`. |
| `--read-only` | لا يوجد | لا يوجد | متوقف | فتح ملف المشروع للقراءة فقط. لا يكتب الحفظ فوق الملف: بل يفتح Save As الذي يكتب نسختك الخاصة. ويظهر في شريط العنوان أنه للقراءة فقط. التغييرات مسموح بها. ويُستورد ملف النموذج كالمعتاد. |

## متغيرات البيئة التي ليس لها خيار

| المتغير | الافتراضي | ما يفعله |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | مقدار ما يدوّنه السجل. و`RUST_LOG` هو البديل الاحتياطي. |
| `CAMCRAFT_CONFIG_DIR` | مجلد إعدادات المستخدم | مجلد قائمة الملفات الأخيرة. |
| `CAMCRAFT_MACHINES` | مجلد بيانات المستخدم | مجلد ملفات الماكينات الخاصة بالمستخدم. |
| `CAMCRAFT_FIXTURES` | مجلد بيانات المستخدم | مجلد مكتبة تجهيزات التثبيت الخاصة بالمستخدم. |
| `CAMCRAFT_THEMES` | `assets/themes` بجوار البرنامج | المجلد الذي يحتوي على ملفات السمات. |

يوجد جدول الخيارات في `crates/ui/src/cli_options.rs`. ويقرأ كلٌّ من نص المساعدة وفحص الخيارات ذلك الجدول.

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28ar%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28ar%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
