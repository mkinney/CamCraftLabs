+++
title = "5 צירים סימולטני"
description = "Swarf, זרימה, מתאר ועיבוד גס עם ציר כלי נע: הקדמה, הטיה צדית ומגבלת ההטיה."
weight = 4
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

בעיבוד 5-צירים סימולטני **ציר הכלי נע ביחס לחלק** בזמן שהצירים הלינאריים עוקבים אחריו. המכונה יכולה לסובב את הראש, את העובד או את שניהם. ב-CamCraft יש לשם כך שמונה פעולות: מתאר 5-צירים, מקביל 5-צירים, זרימה 5-צירים, Swarf, Swarf מתקדם, עיבוד גס רב-צירי, מתאר רב-צירי והסרת גרדים רב-צירית, כולן בקבוצה **Multi-axis**. ההגדרות, ברירות המחדל, ההקדמה, ההטיה הצדית, ההטיה המרבית, הימנעות הקנה והדחיות של כל פעולה נמצאות בדף העזר [פעולות רב-ציריות](@/guide/multi-axis/operations-multiaxis.md). דף זה עוסק במה שדף העזר אינו כולל: מה המכונה והפוסט-פרוססור חייבים לספק, הבדיקות ומתכון.

## מה נדרש

- מכונה שמטה בשני כיוונים: `tilthead.mch` הוא הקובץ היחיד המצורף לתוכנה שיש בו שני צירי סיבוב שמבצעים הטיה. שולחן ה-trunnion לדוגמה `ac-trunnion-mach4.mch` מטה עם A ומסובב את החלק עם C, אבל הפוסט-פרוססור שלו `mach4.cps` דוחה תנועה סימולטנית. בקובצי Doosan ו-microARC 4 יש שולחן A יחיד, שיכול להגיע לתנוחה רק במישור הניצב ל-A; בדיקת המכונה דוחה תנוחה שהשולחן אינו יכול להגיע אליה.
- פוסט-פרוססור שכותב TCP, כלומר `fanuc.cps` או `doosan-dnm.cps`. בכל פוסט-פרוססור מצורף אחר אין מצב 5-צירים סימולטני זה. הפוסט-פרוססורים של Tormach ושל Haas תומכים בעבודה רציפה של A סביב X, שהיא מצב אחר. הפוסט-פרוססור של Mach4 תומך בעבודת AC באינדוקס בלבד. הפוסט-פרוססור של Haas כותב גם קטע סימולטני על trunnion מסוג A B ללא TCP: הוא פותר בעצמו את מיקומי המפרקים וכותב אותם ב-G93 בזמן הפוך (ראו [הפקת קוד בפוסט-פרוססור](@/guide/check-and-post/posting.md)).

## Checks

ראו [בדיקות](@/guide/multi-axis/checks.md). בקצרה: בדיקת המכונה בוחנת את התנועות בתנוחות הכלי מול טווח התנועה של צירי הסיבוב, כללי ההישג לכלי נטוי בוחנים את הקנה ואת מחזיק הכלי מול החלק ומתקני הדפינה, וסימולציית חומר הגלם אינה בוחנת תוכניות עם תנוחות כלי.

## מתכון: עיבוד גמר של דופן ישרים (ruled) עם Swarf

1. טענו את `tilthead.mch` עם `fanuc.cps` או `doosan-dnm.cps`.
2. ייבאו חלק עם דופן ישרים (ruled) (דופן צד של להב או דופן צד קונית).
3. הוסיפו **Swarf** עם כרסום כדורי ככלי. השאירו את זווית ההקדמה (lead) ואת ההטיה הצדית על אפס, הגדירו את Max tilt לערך 90, והשאירו את **Stepover** ריק כדי ש-Cusp height יקבע אותו.
4. הריצו את הפעולה. אם למודל יש עקמומיות כפולה, הודעת הדחייה מציינת זאת; השתמשו ב-**5-Axis Parallel** במקום זאת.
5. הפיקו קוד בפוסט-פרוססור, ואז קראו את בדיקת המכונה ואת כל האזהרות לפני החיתוך.

## לא מומש

- הימנעות כללית מסינגולריות עבור תצורות מכונה שרירותיות. פותר המפרקים הנתמך עבור A/B שומר על המצב הקודם שלו ודוחה היפוכי ענף בזמן חיתוך, אבל אינו ממדל את הדינמיקה של צירי הסיבוב של כל בקר.
- סימולציית התנגשות מלאה של גופי המכונה. גוף כוש שהוגדר משתתף בבדיקות מתקן הדפינה; הדבר אינו מוכיח שיש מרווח לכל ראש מכונה, שולחן, כבל או רכיב אחר.
- בחינה של תוכנית עם תנוחות כלי בסימולציית חומר הגלם.

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
