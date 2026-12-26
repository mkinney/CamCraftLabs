+++
title = "التثبيت"
description = "نزّل الملف الواحد المخصص لحاسوبك وثبّته، خطوة بخطوة."
weight = 1
aliases = ["guide/install/"]
+++

> **العمل جارٍ.** هذه معاينة للترجمة، وليست التوثيق الرسمي. للاطلاع على التوثيق الفعلي، انتقل إلى <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> هذه الصفحة ترجمة آلية. لم يراجعها بعد أي متحدث أصلي باللغة. إذا اختلفت عن الصفحة الإنجليزية، فالصفحة الإنجليزية هي الصحيحة.

CamCraft برنامج للاختبار لم يبلغ الإصدار 1.0 بعد. قبل قطع المعدن، تحقّق من كل برنامج في المحاكاة الخاصة بماكينتك، وأجرِ له تشغيلًا جافًا وعمود الدوران متوقف والمحور Z مرفوع.

لا تحتاج إلى حساب GitHub للتنزيل. افتح [أحدث إصدار](https://github.com/NeoTech/Camcraft/releases/latest)، ومرّر إلى الأسفل حتى قائمة **Assets** وانقر ملفًا واحدًا. تجاهل الملفين المسمّيين **Source code**: فهما للمبرمجين.

## أي ملف أنزّل؟

| حاسوبك | نزّل هذا الملف | ثم |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`، مثل `camcraft-0.30.0-win-x64-setup.exe` | انقره نقرًا مزدوجًا واتبع برنامج التثبيت. |
| Mac بمعالج Apple Silicon (M1 أو أحدث) | `camcraft-<version>-macos-arm64.dmg`، مثل `camcraft-0.30.0-macos-arm64.dmg` | افتحه واسحب CamCraft إلى Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`، مثل `camcraft-0.30.0-linux-x86_64.AppImage`، أو `.deb` على Ubuntu أو Debian | راجع خطوات Linux أدناه. |

يرمز `<version>` إلى رقم الإصدار، مثل `0.30.0`. ويحمل ملفك هذا الرقم في اسمه.

أجهزة Mac بمعالج Intel: لا يتوفر لها تنزيل جاهز بعد؛ اسأل على [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. نزّل `camcraft-<version>-win-x64-setup.exe`.
2. انقره نقرًا مزدوجًا. يُثبَّت البرنامج لمستخدمك وحده ولا يطلب كلمة مرور المسؤول.
3. قد يعرض Windows مربعًا أزرق بعنوان **Windows protected your PC** (SmartScreen)، لأن برنامج التثبيت جديد ولم يُنزَّل على نطاق واسع. انقر **More info**، ثم **Run anyway**. لا تشغّله إلا إذا كنت قد نزّلته من صفحة إصدارات CamCraft.
4. شغّل **CamCraft** من قائمة ابدأ (Start).

إذا أُغلق التطبيق عند بدء التشغيل، أو تجمّدت الشاشة، أو احتجت إلى الإبلاغ عن مشكلة، فراجع [استكشاف أخطاء Windows وإصلاحها](@/guide/reference/windows-troubleshooting.md).

## macOS

1. نزّل `camcraft-<version>-macos-arm64.dmg`. وهو مخصص لأجهزة Mac بمعالج Apple Silicon (M1 أو أحدث).
2. افتحه واسحب `CamCraft.app` إلى Applications.
3. افتح CamCraft من Applications. إذا حظر macOS التطبيق أو قال إنه لا يستطيع التحقق منه، فحاول فتح التطبيق مرة واحدة أولًا. إذا كنت تثق بالملف الذي نزّلته، فانتقل إلى **System Settings → Privacy & Security**، ومرّر إلى الأسفل واختر **Open Anyway**. راجع [تعليمات Apple للتشغيل الأول](https://support.apple.com/en-us/102445).

الإصدارات المبنية ببيانات اعتماد Developer ID موقّعة وموثّقة لدى Apple (notarized). أما الإصدارات الأخرى فتستخدم توقيعًا مؤقتًا (ad hoc)، ولهذا قد يطلب macOS 15 أو أحدث الخطوة المذكورة أعلاه.

## Linux

AppImage (لأي توزيعة؛ لا يُثبَّت شيء):

1. نزّل ملف `.AppImage`.
2. في مدير الملفات، انقر الملف بالزر الأيمن، واختر **Properties**، ثم **Permissions**، واسمح بتنفيذ الملف كبرنامج (تختلف الصياغة حسب بيئة سطح المكتب). وفي الطرفية، يؤدي تنفيذ `chmod +x` على الملف الغرض نفسه.
3. انقر الملف نقرًا مزدوجًا، أو شغّله من الطرفية.

Ubuntu أو Debian: نزّل `.deb`، وافتحه ببرنامج تثبيت البرامج (أو ثبّته بأداة إدارة الحزم)، ثم شغّل **CamCraft** من قائمة التطبيقات، أو نفّذ `camcraft`.

## صيغ أخرى

- **ملف zip المحمول لنظام Windows:** فك ضغطه في أي مكان وشغّل `camcraft-ui.exe`.
- **حزمة DEB أو RPM لنظام Linux:** ثبّت الحزمة وشغّل **CamCraft** من قائمة التطبيقات، أو نفّذ `camcraft`.
- **ملف TAR.GZ لنظام Linux:** استخرج محتوياته ونفّذ `./camcraft-ui` من المجلد المستخرج.
- **Snap:** نفّذ `sudo snap install --dangerous ./camcraft-*.snap`، ثم نفّذ `camcraft`.
- **Flatpak:** نفّذ `flatpak install --user ./camcraft-*.flatpak`، ثم `flatpak run io.github.NeoTech.Camcraft`. تُنزَّل بيئة تشغيل Freedesktop بشكل منفصل في المرة الأولى.
- **Arch Linux:** ثبّت `pkg.tar.zst` من الإصدار، أو ابنِ وصفة الحزمة الموجودة في المجلد `aur/` بالمستودع باستخدام `makepkg -si`.
- **ملف ZIP لنظام macOS:** استخرج محتوياته بدلًا من استخدام DMG. يعمل التطبيق من `CamCraft.app/Contents/MacOS/camcraft-ui`، وتوجد أداة سطر الأوامر (`camcraft-cli`) والمعالج اللاحق (`post`) في المجلد `MacOS` نفسه. واسم الملف `camcraft-<version>-macos-arm64.zip`.
- يسرد `SHA256SUMS.txt` المجموع الاختباري (checksum) لكل ملف، إذا أردت التحقق من ملف نزّلته.

## محتويات الملفات المضغوطة

تحتوي الملفات المضغوطة المحمولة على تطبيق سطح المكتب (`camcraft-ui`)، وأداة سطر الأوامر (`camcraft-cli`)، والمعالج اللاحق المستقل (`post`)، والموارد التي يحتاج إليها التطبيق: المعالجات اللاحقة، وتعريفات الماكينات، والأيقونات، والخطوط، والسمات. ويسرد `TESTING.md` في كل ملف مضغوط فحوص الاختبار اليدوي.

## البناء من الشيفرة المصدرية

تحتاج إلى Rust 1.95 أو أحدث.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

سطر الأوامر موصوف، مع أمثلة قابلة للتشغيل، في [سطر الأوامر](@/guide/automate/cli.md).

التالي: قطعتك الأولى، في [التشغيل الأول](@/guide/getting-started/first-run.md).

---

**اقترح تغييرًا:** [صحّح الترجمة](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ar%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) أو [صحّح النص الإنجليزي](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ar%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ar&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
