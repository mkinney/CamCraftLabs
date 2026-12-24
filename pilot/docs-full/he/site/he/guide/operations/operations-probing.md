+++
title = "מדידה בגשוש"
description = "הפעולה Probe: מה היא מוצאת, ההגדרות וברירות המחדל שלה, מה היא כותבת בתוכנית, וההגנות סביב הסטיילוס."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

דף זה הוא דף העזר של **Probe**, בקבוצה **Drilling** של סרגל [הפעולות](@/guide/operations/_index.md). על הלשוניות עצמן ועל מה שלחיצה בוחרת, ראו את הדף ההוא; על משמעותו של סירוב באופן כללי, ראו [קריאת הודעת סירוב](@/guide/reference/refusals.md).

האורכים ב-mm (אינץ' במסמך באינצ'ים), הקידמות ב-mm/min (in/min).

כחול מציג את תנועת הפעולה; כתום מקווקו מציג את הגישה ואת הנסיגה; אפור מציג את העובד. התרשימים האלה אינם מסלולי כלי של NC שנוצרו, ואין להם קנה מידה.

## Probe

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![מבט של גשוש שמתקרב אל משטח, מודד ונסוג.](../../../operation-paths.svg#Probe)

**מיועד ל:** מדידת החלק על המכונה בגשוש מגע המותקן בכוש, ואז קביעת אפס חלק לפי מה שהוא מוצא, או בדיקת החלק מול המודל. הפעולה אינה מבצעת שום חיתוך ואינה מסירה חומר גלם.

**הכלי.** גשוש מגע; כל דבר אחר נדחה: "a probe operation mounts a touch probe, not a ..." (בפעולת מדידה מותקן גשוש מגע, ולא כלי אחר). קוטר הכדור של הסטיילוס הוא קוטר הכלי.

**בחירות.** פיצ'ר אחד בלשונית Geometry מאתחל את הפעולה; הבחירה כותבת את המצב, את הכיוונים ואת המגע הצפוי, וביטול (undo) אחד מחזיר זאת לאחור:

- פאה שטוחה: נגיעת **Face** בכיוון הנגדי לנורמל שלה הפונה החוצה;
- קצה ישר: נגיעת **Edge** בפאה הצדדית שמתחתיו;
- פינה: **Outside corner**, נגיעה אחת ב-X ונגיעה אחת ב-Y;
- דופן או שפה אנכית עגולה: **Bore centre** או **Boss centre**.

מה שהגשוש אינו יכול לגעת בו באופן אמין נדחה בסירוב: "the picked face is not planar - a face touch needs a flat face"; "the picked face looks down - the stylus only descends in Z; probe it from a side"; "the picked face stands ... off X, Y and Z - a probe touches along an axis"; "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall".

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גאומטריה | מה למצוא | פאה (קצה, פינה חיצונית, מרכז קדח, מרכז זיז, זיז מלבני / צלע (web), כיס מלבני / חריץ) |
| גאומטריה | כיוון הנגיעה | ‎-Z (פינה: כיווני הנגיעה ב-X וב-Y, +Y עבור Y) |
| גאומטריה | רדיוס (קדח / זיז) | 10 |
| גאומטריה | אורך ב-X / רוחב ב-Y (מלבן) | 0 / 0 (0 מדלג על אותו ציר) |
| גאומטריה | מגע צפוי X / Y / Z | 0, 0, 0 (הבחירה קובעת אותו) |
| גבהים | מרווח בטיחות (מישור בטוח) | 25 מעל פני חומר הגלם |
| מעברים | מרווח התקרבות | 5 |
| מעברים | מרחק גישוש | 1 |
| מעברים | נסיגה | 1 |
| מעברים | עומק מתחת לקצה / הזחה מהפינה | 3 / 5 |
| קידמות | קידמת חיפוש / קידמת מדידה | 300 / 30 |
| מכונה | תוצאה | קביעת G54 (דיווח ועצירה, קביעת G54 עד G59) |
| מכונה | סיבולת | 0.5 |

כל נגיעה היא חיפוש מהיר, נסיגה וגישוש מדידה חוזר ואיטי; מרכז הוא הממוצע של הנגיעות בדפנות נגדיות. ב**זיז מלבני** (או בצלע (web)) נוגעים מבחוץ פנימה, שתי נגיעות לאורך X ושתיים לאורך Y; אל **כיס מלבני** (או חריץ) נכנסים במרכזו ונוגעים כלפי חוץ. מידה 0 מדלגת על הציר שלה, ולכן צלע (web) או חריץ נבדקים בגישוש בציר אחד בלבד. מלבן נותן גם את שגיאת המידה בכל ציר שנבדק: המרחק בין שתי נקודות ההפעלה של הגשוש פחות המרחק הנומינלי (השפעת כדור הסטיילוס מתקזזת). ערך חיובי פירושו פיצ'ר גדול יותר. שגיאת המידה מדווחת בלבד; **Tolerance** חלה על המרכז. **Probe distance** הוא מגבלת חיפוש מעבר למגע הצפוי, ולא יעד: הגשוש נעצר במקום שבו הוא נוגע, ומופעלת אזעקה אם שום דבר לא מפעיל אותו עד אז.

**מה נכתב.** הפוסט-פרוססור כותב כל נגיעה כתנועת גישוש (skip), את הנסיגה כתנועה אינקרמנטלית מכל נקודה שבה הסטיילוס הופעל, ואת התנועות שבין הנגיעות כתנועות מוגנות שנעצרות במגע בלתי צפוי. לאחר מכן התוצאה: עם **Set G54..G59** המיקום שנמצא נכתב אל אותה נקודת אפס; עם **Report and stop** לא נקבע דבר. בשני המקרים, מיקום שנמצא ורחוק מהמודל ביותר מ-**Tolerance** עוצר את התוכנית עם הודעה, ונגיעה שאינה מוצאת דבר מפעילה אזעקה.

**הערכים שתוכנית Tormach (PathPilot) מדווחת.** כל הערכים הם ביחידה של התוכנית (אינץ' בתוכנית G20, ‏mm בתוכנית G21). לכל ערך יש שורת `DEBUG` בתצוגת המצב שמציינת את היחידה; התוכנית אינה נעצרת בגללה.

| פרמטר | מה למצוא | ערך |
|---|---|---|
| `#190`, `#191` | כל המצבים | הסטייה של כל ציר שנמצא, בסדר X, Y, Z: המיקום שנמצא פחות המיקום הצפוי. קדח או זיז נותנים את שגיאת המרכז ב-X (`#190`) וב-Y (`#191`) |
| `#192` | מרכז קדח, מרכז זיז, מלבן שנבדק בגישוש ב-X וב-Y | שגיאת הקוטר (או המידה) ב-X: הקוטר שנמדד לאורך הנגיעות ב-X פחות פעמיים ה-**Radius**, או במלבן האורך שנמדד פחות **Length in X** |
| `#193` | מרכז קדח, מרכז זיז, מלבן שנבדק בגישוש ב-X וב-Y | שגיאת הקוטר (או המידה) ב-Y, אותו הדבר לאורך הנגיעות ב-Y |

שגיאת קוטר חיובית פירושה קדח או זיז הגדולים מהמידה הנומינלית שלהם. הקוטר הוא המרחק בין שתי נקודות ההפעלה הנגדיות בתוספת קוטר כדור הסטיילוס (קדח) או בהפחתתו (זיז). קוטר הכדור הוא הקוטר של כלי הגישוש. שגיאת הקוטר מדווחת בלבד: שום סיבולת אינה חלה עליה, והיא לעולם אינה משנה נקודת אפס. שגיאת המידה של מלבן היא אותו ערך לאורך שתי הנגיעות הנגדיות שלו, וגם בשורת ה-`DEBUG` שלה כתוב `DIA ERROR`. למלבן שנבדק בגישוש בציר אחד בלבד (צלע (web) או חריץ) יש ציר אחד שנמצא: הסטייה שלו היא `#190` ושגיאת המידה שלו היא `#191`.

הפוסט-פרוססורים של Fanuc, Haas, Sinumerik, Mazak, Doosan DNM ו-Tormach כותבים גישוש. הפוסט-פרוססורים של Heidenhain ו-Carvera מסרבים לגישוש. סקריפט פוסט שאינו יכול לכתוב תנועת גישוש נדחה, וההודעה נוקבת בשמו ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). הפוסט-פרוססור של Tormach מדווח את שגיאות המידה של קדח, של זיז ושל מלבן. הפוסט-פרוססורים האחרים קובעים או בודקים את המרכז בלבד.

**ההגנות.**

- כל תנועה של הסטיילוס נבדקת מול המודל: כדור שמתקרב לחלק למרחק קטן מהרדיוס שלו, בכל מקום לפני המגע הצפוי או אחריו, הוא סטיילוס שנדחף דרך חומר; הוא מסומן כחדירה לא רצויה לחלק (gouge), והפוסט-פרוססור נחסם. גם גוף גשוש ממודל נבדק, מעל הסטיילוס.
- מרחק גישוש מעל 2 mm מסומן ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**סירובים נפוצים:** "the back-off must not exceed the approach clearance"; "probe feeds must be positive and the measuring feed no faster than the seek"; "an edge is probed along X or Y, not Z"; "a corner takes one X touch and one Y touch"; "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off"; "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)"; "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off"; "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach"; "the probe tolerance must be positive"; "the work offset to set must be one of G54..G59".

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
