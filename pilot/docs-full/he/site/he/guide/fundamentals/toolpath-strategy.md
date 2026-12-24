+++
title = "אסטרטגיית מסלול כלי"
description = "עיבוד גס אדפטיבי וקונבנציונלי, כרסום מתלווה וכרסום נגדי, אסטרטגיות עיבוד גמר ועיבוד שארית החומר."
weight = 3
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

## העקרונות

**עיבוד גס קונבנציונלי** מפנה כיס בטבעות היסט או במעברים מקבילים הלוך ושוב. בפינות וכאשר טבעת נסגרת, הכלי נכנס פתאום ליותר חומר, ולכן העומס קופץ. את הקידמה והעומק חייבים לקבוע לפי הנקודה הגרועה ביותר.

**עיבוד גס אדפטיבי (בהשתלבות קבועה)** מעצב את מסלול הכלי כך שההשתלבות של הכלי נשארת בכל מקום קרובה לגבול שנקבע, עם קשתות במקום פניות חדות. מכיוון שהעומס יציב, הוא מאפשר חיתוך צירי עמוק יותר וקידמה גבוהה יותר, ומפזר את הבלאי לאורך כל אורך התעלה.

**כרסום מתלווה לעומת כרסום נגדי.** בכרסום מתלווה הכלי מסתובב בכיוון הקידמה בנקודת המגע: השבב מתחיל עבה ומסתיים דק. בדרך כלל הוא נותן גימור טוב יותר ופחות שפשוף, ומושך את הכלי לתוך החיתוך, ולכן הוא מחייב מכונה ללא חופשיות (backlash). כרסום נגדי מתחיל דק ומסתיים עבה, ודוחף את הכלי החוצה. בעיבוד גס של קליפה קשה על פני השטח הוא לפעמים עדיף. כרסום מתלווה הוא ברירת המחדל הרגילה.

**בחירת אסטרטגיית עיבוד גמר לפי המשטח.** לדפנות תלולות מתאימים מעברים שעוקבים אחר מפלסי Z קבועים (waterline). לאזורים מתונים ושטוחים מתאימים מעברים מקבילים הלוך ושוב שעוקבים אחר המשטח, כי במעבר waterline המרווח בין המעברים גדל ככל שהמשטח נעשה שטוח יותר. לתחתיות מתאים מעבר שטוח יחיד. רוב חלקי 3D צריכים את שתי האסטרטגיות: חלקו את העיבוד לפי שיפוע, כך שכל אסטרטגיה תחתוך את המשטחים שהיא מתאימה להם.

**עיבוד שארית החומר.** אחרי כלי גדול נשאר חומר בפינות ובאזורים צרים. פעולה מאוחרת יותר בכלי קטן יותר יכולה להיות מוגבלת לאזורים האלה בלבד, במקום לחתוך מחדש את הכול.

## מה CamCraft עושה

- **Adaptive** הוא סוג פעולה (2D). בהגדרה **Method** שלו בוחרים **Spiral** או **Trochoidal**, עם **Optimal load** ו-**Stock to leave** בלשונית Passes. השיטה Trochoidal מציעה גם את **Max engagement**, **Loop width** ו-**Return** (**Auto**, **Microlift** או **Retract**). **Forward step** שייך לפעולה הנפרדת Trochoidal Slot. לפעולת הכיס 3D יש גם אסטרטגיה אדפטיבית לכל מפלס.
- **Climb milling** היא תיבת סימון בלשונית Feeds של סוגי הכרסום.
- **3D Finish** מציע את Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph ו-Flow. **Steep and shallow** מחלק את המשטח לפי שיפוע, עם הגדרה לכל צד.
- **Rest roughing** היא תיבת סימון בפעולת הכיס 3D: סדרת מדרגות מסיימת (closing ladder) מבצעת חיתוך של מה שהמפלסים משאירים. בין דפינות, אפשר להעביר את חומר הגלם מהדפינה הקודמת, כך שבדיקות מאוחרות יותר רואות את מה שהדפינה המוקדמת השאירה.
- עיבוד גמר מסוג Pencil עובר לאורך הפינות הקעורות שכדור ייחוס גדול יותר משאיר ללא עיבוד.

הרשימה המלאה של הסוגים וההגדרות שלהם נמצאת בדף [פעולות](@/guide/operations/_index.md); קביעת הסדר של הפעולות עצמן מוסברת בדף [סדר הפעולות](@/guide/check-and-post/order-of-operations.md).

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
