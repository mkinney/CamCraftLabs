+++
title = "רב-צירי"
description = "עיבוד רב-צירי באינדוקס ועיבוד רב-צירי סימולטני: מה CamCraft עושה בכל סוג, איך מגדירים אותו, ומה נבדק."
sort_by = "weight"
weight = 5
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

עיבוד רב-צירי מוסיף צירי סיבוב לשלושת הצירים הליניאריים. פרק זה מכסה את ארבעת הסוגים של עבודה רב-צירית, מה CamCraft עושה בכל אחד מהם, מה אתם מגדירים, ומה היא בודקת לפני שתוכנית עוברת פוסט. הוא מתאר את התוכנה בענף `main` ואומר בפשטות היכן תכונה מסוימת עדיין אינה קיימת.

| סוג | צירי הסיבוב | איך CamCraft קוראת לזה | דף |
|---|---|---|---|
| 4 צירים באינדוקס (3+1) | ציר סיבוב אחד מסתובב לזווית קבועה, ואז חיתוך עם 3 צירים | מישור מוטה (3+2) עם זווית A בלבד | [עבודה באינדוקס](@/guide/multi-axis/indexed.md) |
| 5 צירים באינדוקס (3+2) | שני צירי סיבוב מחזיקים אוריינטציה קבועה, ואז חיתוך עם 3 צירים | מישור מוטה (3+2) עם A ו-B | [עבודה באינדוקס](@/guide/multi-axis/indexed.md) |
| 4 צירים רציף | ציר סיבוב אחד מסתובב תוך כדי חיתוך | Rotary Contour, ‏Rotary Parallel, ‏Rotary Offset, ‏Rotary Flow, ‏Rotary Guided | [4 צירים רציף](@/guide/multi-axis/continuous-4-axis.md) |
| 5 צירים סימולטני | כל הצירים נעים יחד | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 צירים סימולטני](@/guide/multi-axis/simultaneous-5-axis.md) |

קראו תחילה את [מכונות, קינמטיקה ו-TCP](@/guide/multi-axis/machines-and-tcp.md): קובץ הגדרות המכונה שאתם טוענים קובע מה מותר, והפוסט-פרוססור שאתם בוחרים קובע אם תנועות מוטות עוברות פוסט בכלל. רשימת ה[בדיקות](@/guide/multi-axis/checks.md) מפרטת מה נדחה ומה רק מוביל לאזהרה.

## מכונות שמסופקות עם ציר סיבוב

מבין קובצי הגדרות המכונה ב-`assets/machines/`, שישה מציינים ציר סיבוב. כל מכונה אחרת שמסופקת היא בעלת 3 צירים (או מחרטה).

| קובץ הגדרות המכונה | צירי סיבוב | הערות |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + שולחן מסתובב) | A סביב X, טווח תנועה מ- ‎-360000 עד 360000 מעלות, ללא `nose_to_axis` | שולחן A. משויך ל-`doosan-dnm.cps`. הקטלוג אינו נותן נתון nose-to-axis (מאף הכוש לציר), ולכן כל פעולה מסרבת עד שההעמדה מציינת ערך משלה (`SetSetupNoseToAxis`). מכונת 3 הצירים הרגילה היא `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A סביב X, לא צוינה מגבלת טווח תנועה ל-A, ‏`nose_to_axis` 10.6 אינץ' | שולחן A. משויך ל-`tormach.cps`, שמבצע אינדוקס ל-A ומוציא בפוסט A שמסתובב בתוך פעולה (`G93`). הקובץ מציין קצב A של 360 מעלות לדקה. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A סביב X (`table_rh`), לא צוינה מגבלת טווח תנועה ל-A, ‏`nose_to_axis` 457.6 mm | שולחן A. משויך ל-`haas.cps`, שמבצע אינדוקס ל-A ומוציא בפוסט A שמסתובב בתוך פעולה (`G93`). הקובץ מציין קצב A של 4500 מעלות לדקה. מכונת 3 הצירים הרגילה היא `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (ראש מוטה, 5 צירים) | A סביב X ו-B סביב Y, כל אחד מ- ‎-120 עד 120 מעלות, נושאים את הראש | הטיה מסוג ראש-ראש. מכונת 5 הצירים שבמערך. |
| `ac-trunnion-mach4.mch` (טרוניון AC, ‏5 צירים (Mach4, דוגמה)) | A סביב X, מ- ‎-120 עד 30 מעלות, נושא את C סביב Z, מ- ‎-720 עד 720 מעלות | טרוניון מסוג שולחן-שולחן עבור `mach4.cps`, ללא בקרת קצה כלי. זו דוגמה: כל המספרים בדויים, לכן החליפו את טווחי התנועה, את ציר ההטיה (pivot) של A ואת ההיסט של C בערכים המדודים של המכונה שלכם. |
| `millturn.mch` (רב-משימתית, 5 צירים) | C סביב Z, מ- ‎-360 עד 360 מעלות | כרסום-חריטה משולב (כלים מונעים); ציר C אינו מטה דבר. |

כדי להוסיף ציר סיבוב לקובץ הגדרות המכונה שלכם, פעלו לפי [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): ציינו את החלק המסתובב עם כיוון ה-`axis` שלו, את ה-`travel` שלו במעלות, ו(עבור שולחן שמסובב את העובד) את ה-`nose_to_axis` שלו.

## דפים קשורים

- עבודת אינדוקס שלמה ב-Tormach 770MX וב-microARC 4, מהמודל ועד התוכנית שעברה פוסט, נמצאת ב-[החלק הראשון שלכם עם 4 צירים](@/guide/getting-started/first-4axis-part.md).
- עבודה רציפה באותה מכונה, מהמודל ועד התוכנית שעברה פוסט וחיתוך באוויר, נמצאת ב-[תוכנית 4 הצירים הרציפה הראשונה שלכם](@/guide/getting-started/first-continuous-4axis-part.md).
- חומר העזר לכל אחת מהפעולות הרב-ציריות נמצא ב-[פעולות רב-ציריות](@/guide/multi-axis/operations-multiaxis.md).
- המשמעות של כל סוג מכונה עבור העמדות ופעולות מוסברת ב-[סוגי מכונות](@/guide/check-and-post/machines.md).
- אם פוסט נדחה, ראו [קריאת הודעת סירוב](@/guide/reference/refusals.md).

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
