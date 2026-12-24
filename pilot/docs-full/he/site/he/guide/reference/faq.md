+++
title = "שאלות נפוצות"
description = "תשובות מהירות והיכן למצוא עזרה."
weight = 7
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

## CamCraft לא עולה ב-Windows, או שהמחשב שלי קופא. מה כדאי לנסות?

התחילו ב[פתרון תקלות ב-Windows](@/guide/reference/windows-troubleshooting.md). הדף מסביר את אפשרויות המנוע הגרפי (graphics backend), בדיקות למחשב שקופא ומה לכלול בדיווח על תקלה. אם CamCraft מציג הודעת סירוב, חפשו אותה ב[פתרון תקלות](@/guide/reference/troubleshooting.md).

## התוכנית שהפקתי בפוסט נראית שגויה במציג G-code מקוון

תחילה השוו את התוכנית לתצוגת מסלול הכלי ב-CamCraft. אם תצוגת מסלול הכלי נראית תקינה, בדקו את הגדרות המציג לפני שתדווחו על באג בפוסט:

- **מצב מחרטה או קוטר**: כבו את מצב המחרטה/הקוטר עבור תוכניות כרסום (לדוגמה, **Diameter Mode (Lathe)** ב-NC Viewer מחלק את ערכי X בחצי ומעוות קשתות).
- **יחידות**: התאימו את היחידות במציג (`mm` או `inch`) לפלט הפוסט שלכם.
- **מצב מרכז קשת**: התאימו את `G90.1` (מוחלט) או את `G91.1` (אינקרמנטלי) למה שהפוסט מפיק.

אם התוכנית עדיין נראית שגויה אחרי בדיקת ההגדרות האלה, צרפו לדיווח הבאג את שם הפוסט, את קובץ הפרויקט ואת ה-G-code שהופק בפוסט.

<a id="support-camcraft"></a>

## תמיכה ב-CamCraft

תמכו ב-CamCraft דרך [GitHub Sponsors](https://github.com/sponsors/NeoTech) או באמצעות [תרומה ב-Ko-fi](https://ko-fi.com/camcraft).

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
