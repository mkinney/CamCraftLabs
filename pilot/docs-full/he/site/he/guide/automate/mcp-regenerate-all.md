+++
title = "יצירה מחדש של הכול באמצעות סוכן"
description = "בנייה מחדש של כל מסלול כלי בתוכנית דרך MCP, כשלב ביטול אחד."
weight = 4
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

סוכן המחובר אל [שרת ה-MCP](@/guide/automate/mcp.md) יכול לבנות מחדש את התוכנית כולה, כמו **Regenerate all** באפליקציה:

```
generate { "all": true }
```

- כל פעולה בתוכנית נוצרת מחדש לפי סדר התוכנית, בין אם היא עדכנית ובין אם לא.
- הקריאה כולה היא שלב ביטול אחד: `undo` אחד מחזיר את כל התוצאות הקודמות.
- פעולה שנדחתה אינה עוצרת את הקריאה. הודעת השגיאה מציינת בשמה כל פעולה שנדחתה, כל אחת בשורה נפרדת, ואחריהן `generated: A, B` עם הפעולות שנוצרו.
- לא ניתן לתת את `all` יחד עם `name`. `all: false` זהה ל-`generate` רגיל, שמדלג על הפעולות שכבר עדכניות.

במצב **Headless** (`camcraft-cli mcp`) הקריאה רצה בתהליך הרקע, פעולה אחת בכל פעם, ואינה כותבת דבר עד שהאחרונה מסתיימת:

- `notifications/cancelled` עבור הקריאה משאיר את המסמך כפי שהיה.
- עריכה או ביטול בזמן שהקריאה רצה מבטלים את הקריאה כולה (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- `generate` שני נדחה בזמן שהקריאה רצה.

במצב המחובר (`--connect`) הקריאה רצה באופן סינכרוני.

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
