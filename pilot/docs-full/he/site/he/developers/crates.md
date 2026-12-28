+++
title = "מפת ה-crates"
description = "ה-crates של ה-workspace והתלויות ביניהם."
weight = 1
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

CamCraft הוא workspace של Cargo. כל crate אחראי על נושא אחד.

| Crate | חבילה | תפקיד |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | רשתות, חיתוך לפרוסות, אזורי 2D, תיקון רשתות |
| `crates/cl` | `camcraft-cl` | זרם התנועות של מיקום הסכין (CL) |
| `crates/tools` | `camcraft-tools` | ספריית הכלים וחוקי הכלים |
| `crates/motion` | `camcraft-motion` | מחוללי מסלול כלי: 2D,‏ 3D, קידוח, רב-צירי, חריטה |
| `crates/sim` | `camcraft-sim` | סימולציית חומר גלם והמאמת |
| `crates/simview` | `camcraft-simview` | הקובץ הבינארי העצמאי `camcraft-sim`:‏ `cl` מבצע חיתוך של CLFile בתוך תיבת חומר גלם; `check` בודק קובץ G-code של 3 צירים שעבר פוסט מול קובץ הגדרות המכונה, פוסט-פרוססור וחומר הגלם. ה-feature‏ `window` מוסיף את `camcraft-sim-window`, שמציג את הבדיקה הזו לצד התוכנית |
| `crates/post` | `camcraft-post` | מנוע הפוסט-פרוססור `.cps` והקובץ הבינארי העצמאי `post` |
| `crates/kernel` | `camcraft-kernel` | התפר של ליבת B-rep:‏ trait דק `Kernel` (פרימיטיבים, פעולות בוליאניות, היסט, מעברים מעוגלים, מדידה) ומערך המדידה שמשווה בין מנועים מועמדים |
| `crates/gcode` | `camcraft-gcode` | מנתח תחבירי של G-code לכרסום 3 צירים (RS-274/NGC, ISO 6983) אל מסלולי כלי מסוג CL |
| `crates/nclint` | `camcraft-nclint` | בודק G-code שעבר פוסט מול כללי הניב של הבקר (נתוני JSON שמצטטים את מדריכי הבקר); פקודות lint עם טיפוסים וקובץ ה-CLI הבינארי `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | טיפוסי השלבים של מתכנן מסלול כלי 2D אחד (אזור, עקומות מנחות, ויסות עומס, סדר, חיבור, כניסה ויציאה) והחוקים שלהם |
| `crates/gpu` | `camcraft-gpu` | התפר של חישוב GPU ללא תצוגה: מדיניות התקנים, בדיקת יכולות, מעבר חלופי ל-CPU |
| `crates/i18n` | `camcraft-i18n` | שפות הממשק: הקטלוג, המנתח שלו ותפר החיפוש `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | מערכת העיצוב של המעטפת: אסימוני ערכת הנושא וקבציה, בדיקות ניגודיות, הקובץ הבינארי `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | מודל המסמך על עולם Flecs ECS, פקודות עם undo/redo, פעולות, עיבוד בפוסט-פרוססור, הקובץ הבינארי `camcraft-cli` ושרת ה-MCP שלו |
| `crates/ui` | `camcraft-ui` | ממשק שולחן העבודה מבוסס egui |
| `xtask` | `xtask` | כלי הפיתוח של הפרויקט: שערי הבדיקה, שלבי האריזה והשחרור |

`assets/` מכילה את הפוסט-פרוססורים (`assets/posts/*.cps`), הגדרות המכונות (`assets/machines/*.mch`), סמלי ה-UI, גופנים וערכות נושא. `testdata/` מכילה את מודלי הבדיקה.

## חלוקה לשכבות

החלוקה לשכבות קפדנית: **ui → app → flecs**. לוחות, פקדים ותיבות דו-שיח של ה-UI לעולם אינם ניגשים ישירות לעולם ה-ECS; הם מכניסים פקודות לתור, ורק פקודות ומערכות בשכבת app מבצעות קריאות Flecs ישירות. רכיבי ECS מוצהרים במקום אחד, `crates/app/src/schema.rs`, ונרשמים עבור כל קובץ בינארי בעת ההפעלה.

## מבנה הקוד

- קובצי המקור נשארים באורך של פחות מ 400 שורות בערך; קובץ שהולך וגדל מפוצל לאורך התפר של התחום שלו. סקריפטים של פוסט-פרוססור פטורים מכך: קובץ `.cps` הוא סקריפט אחד שמנוע הפוסט מריץ בשלמותו.
- כל מודול מתחיל בהערת מקור בת שורה אחת: מה הוא מממש ומאיזה מקור ציבורי הוא נכתב.
- אין הנחות התלויות בפלטפורמה בקוד הליבה: אותו קוד מקור נבנה ב-Windows,‏ Linux ו-macOS.

## לעולם לא לקרוס, לעולם לא לחדור לחלק

הכלל הראשון של הפרויקט: הפלט נכון, או שהוא נדחה עם הודעת אבחון. לא משתמשים ב-`unwrap()`, ב-`expect()` וב-`panic!()` מחוץ לבדיקות; שגיאות מטופלות או מועברות הלאה. קלט מנוון (משולשים ששטחם אפס, קובצי STEP פגומים, ערכי סיבולת חסרי היגיון) מחזיר שגיאה מסודרת, ולא קריסה או תקיעה. כל דבר שבדיקת התנגשות או סימולציה מסמנות כלא בטוח חוסם את הפוסט.

## חדר נקי

CamCraft מממש מחדש את ההתנהגות הגלויה למשתמש (סוגי פעולה, פרמטרים, תהליך העבודה) מתוך תיעוד ציבורי, תקני G-code‏ (RS-274,‏ ISO 6983) ומדריכי עיבוד שבבי. לא קוראים ולא מעתיקים קוד, טקסט, סמלים, ספריות כלים או פוסט-פרוססורים של ספקים, ואלגוריתמים חדשים למסלול כלי נכתבים מתוך ספרות טכנית שפורסמה. הנוהל המלא נמצא ב-`AGENTS.md`.

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=he&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=he&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
