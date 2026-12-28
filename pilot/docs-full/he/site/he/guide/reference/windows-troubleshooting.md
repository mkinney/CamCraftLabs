+++
title = "פתרון בעיות ב-Windows"
description = "נסו מנגנון גרפי (backend) אחר, בדקו מחשב שקופא ואספו דוח תקלה מועיל."
weight = 6
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

## היישום אינו עולה או נסגר מיד

נסו מנגנון גרפי (backend) אחר: הדרך שבה CamCraft משתמשת כדי לצייר את החלון שלה. סגרו את CamCraft, לחצו לחיצה ימנית על קיצור הדרך שלה ב-Windows, בחרו **Properties** וערכו את **Target**. השאירו את נתיב קובץ ההפעלה במירכאות והוסיפו את האפשרות אחרי המירכאות הסוגרות. לדוגמה, כשמחליפים את הנתיב בנתיב ההתקנה שלכם:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

לחצו על **Apply** והפעילו את קיצור הדרך הזה. נסו backend אחד בכל פעם:

- `--gpu-backend vulkan` משתמש ב-Vulkan. במתאם AMD משולב, CamCraft כבר מנסה את Vulkan לפני Direct3D 12. אם המסך נעשה שחור בבחירה אוטומטית, התחילו באפשרות הזו.
- `--gpu-backend dx12` משתמש ב-Direct3D 12, הממשק הגרפי המקורי של Windows. כרטיס נפרד, ומחשב נייד היברידי, עדיין מנסים את ה-backend הזה ראשון.
- `--gpu-backend gl` משתמש ב-OpenGL, ממשק גרפי נוסף שיכול לעזור כאשר למנהל התקן יש בעיה עם ה-backends האחרים.

אפשרויות אלה אינן מתקנות מנהל התקן ואינן מבטיחות ש-backend יפעל במחשב שלכם. רשמו אילו מהם עולים בהצלחה. הסירו את האפשרות כדי לחזור לבחירה אוטומטית. להודעת שגיאה מסוימת, ראו [פתרון בעיות](@/guide/reference/troubleshooting.md).

## המחשב כולו קופא או שהמסך מציג “שלג”

שולחן עבודה קפוא או תצוגה משובשת יכולים להעיד על תקיעה של מנהל ההתקן הגרפי או של החומרה, שמופעלת בזמן ש-CamCraft מציירת את תצוגת 3D שלה. זה שונה ממצב שבו רק החלון של CamCraft נסגר. התסמין לבדו אינו יכול לזהות את הרכיב התקול. דיווח אחד נגע למחשב שולחני Ryzen 5 עם גרפיקה מובנית של Radeon; הוא אינו קובע שבכל מחשב דומה יש אותה בעיה.

שמרו את עבודתכם לפני הבדיקה. נסו את הבדיקות האלה לפי הסדר, ושנו דבר אחד בכל פעם:

1. התקינו את מנהל ההתקן הגרפי המתאים העדכני ביותר מ-[AMD](https://www.amd.com/en/support/download/drivers.html), מ-[Intel](https://www.intel.com/content/www/us/en/download-center/home.html) או מ-[NVIDIA](https://www.nvidia.com/en-us/drivers/), בהתאם לחומרה הגרפית ולגרסת Windows שלכם. הפעילו מחדש ונסו שוב.
2. כרטיס מסך מובנה משתמש בחלק מהזיכרון הראשי (RAM) של המחשב. אם ב-BIOS שלכם מופעל פרופיל זיכרון **XMP** או **EXPO**, נסו לכבות אותו כדי לבדוק בהגדרות ה-RAM הסטנדרטיות. רשמו את ההגדרה המקורית כדי שתוכלו לשחזר אותה. אם לוח האם מציע **UMA Frame Buffer Size**, ההגדרה הרגילה שלו, **Auto**, היא נקודת ההתחלה. נסו הקצאה ידנית של 2–4 GB רק אם יצרן הלוח תומך בכך ויש לכם מספיק RAM; האפשרויות הזמינות והגדלים המתאימים תלויים בכמות ה-RAM המותקנת. זהו ניסוי אבחוני, לא תיקון מוכח לקפיאות. הוא שומר RAM עבור הגרפיקה ומשאיר פחות ל-Windows. ראו את [ההנחיות של AMD בנושא UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. בדקו בדף התמיכה של יצרן המחשב או לוח האם אם יש עדכון BIOS. פעלו לפי הוראות היצרן עבור הדגם המדויק שלכם, והקפידו שאספקת החשמל תישאר מחוברת לאורך כל העדכון.
4. בדקו את טמפרטורות המעבד והגרפיקה מול המגבלות של יצרן החומרה. הפסיקו את הבדיקה אם הטמפרטורות עולות מעבר למגבלות אלה. בדקו את הקירור ופנו לתמיכת החומרה אם המחשב נשאר לא יציב.

## בדיקת המחשב עצמו

תחילה שמרו את העבודה וסגרו יישומים אחרים. בדיקות מאמץ עלולות להקפיא או להפעיל מחדש מחשב לא יציב. לכלי התוכנה האלה יש מהדורות חינמיות לשימוש אישי; הם מוזכרים כאפשרויות אבחון, ו-CamCraft אינה ממליצה עליהם:

| כלי | מה הוא בודק |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | בודק את ה-RAM לאחר אתחול מכונן USB. פעלו לפי הוראות הכנת ה-USB שלו; כתיבת תמונת הבדיקה מוחקת את כונן ה-USB שנבחר. |
| [OCCT](https://www.ocbase.com/occt) | בודק את היציבות של המעבד, ה-RAM והגרפיקה, עם ניטור טמפרטורה. הריצו בדיקה אחת בכל פעם. |
| [HWiNFO64](https://www.hwinfo.com/) | מציג את נתוני חיישני החומרה, כולל טמפרטורות המעבד והגרפיקה; הוא עצמו אינו מבצע להם בדיקת מאמץ. |

בדיקה שעברה בהצלחה אינה מוכיחה שכל רכיב או מנהל התקן תקין. רשמו את השגיאות והטמפרטורות, במקום להריץ שוב ושוב בכוח את אותה בדיקה על מחשב שקופא.

## מה לשלוח לנו

ציינו את ה**גרסה** של CamCraft, את גרסת Windows שלכם, איזה backend ניסיתם ואת השלב המדויק שבו זה נכשל. ציינו אם רק CamCraft נסגר או שהמחשב כולו הפסיק להגיב. צרפו את טקסט השגיאה ופרויקט קטן שמשחזר אותה, אם אתם יכולים לשתף אחד.

לחצו על **Windows+R**, הקלידו `dxdiag`, לחצו על **Enter** ואז בחרו **Save All Information**. הדוח מתאר את החומרה הגרפית ואת מנהלי ההתקנים שלכם. הוא כולל את **PC name**. קראו את הדוח לפני השיתוף והסירו מידע אישי שאינכם רוצים לפרסם.

CamCraft שומרת קובץ יומן, `%APPDATA%\camcraft\camcraft.log`, וכותבת את אותם נתוני אבחון גם למסוף שממנו הופעלה. כל הפעלה מוסיפה לקובץ. כדי למצוא אותו, לחצו על **Windows+R**, הקלידו `%APPDATA%\camcraft` ולחצו על **Enter**.

כדי לנסות backend גרפי אחר, פתחו את **Command Prompt** (`cmd.exe`) והריצו את הפקודה הבאה, עם הנתיב של קובץ ההפעלה שלכם:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

שחזרו את הבעיה וסגרו את CamCraft. בדקו אם יש ביומן מידע אישי לפני שאתם משתפים אותו. קפיאה של המחשב כולו עלולה למנוע את כתיבת ההודעות האחרונות.

שלחו את הדוח ואת היומן, אם הוא זמין, ב[דיווח תקלה ב-GitHub](https://github.com/NeoTech/Camcraft/issues) או ב[Discord של CamCraft](https://discord.gg/bBWjkAgX5). דיווחים שם עשויים להיות ציבוריים.

## Windows על ARM ומכונות וירטואליות

גרסת ההפצה ל-Windows היא בנייה x64. Windows 11 על ARM מריץ אותה באמצעות אמולציית x64, שמוסיפה תקורה. מכונות וירטואליות תלויות גם במתאמים הגרפיים ובמנהלי ההתקנים שהן חושפות בפני Windows.

לפי דיווח, מכונה וירטואלית אחת של Parallels על ARM הריצה את CamCraft באמצעות מעבד תמונה תוכנתי (software renderer), שמצייר על המעבד (CPU) והיה איטי יותר. זוהי תוצאה שדווחה מתצורה זו, ולא הבטחת תאימות למכונות וירטואליות אחרות או למחשבי ARM. ציינו בדוח את מוצר המכונה הווירטואלית, את גרסת Windows ואת המתאם הגרפי.

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=he&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=he&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
