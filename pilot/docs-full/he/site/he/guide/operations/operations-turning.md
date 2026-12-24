+++
title = "פעולות חריטה"
description = "פרק אחד לכל סוג חריטה: למה הוא מיועד, ההגדרות העיקריות וברירות המחדל שלו, הכלי שהוא דורש, והסירובים שסביר ביותר שתיתקלו בהם."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

דף זה הוא דף העיון לסוגים שבקבוצה **Turning** של רצועת [הפעולות](@/guide/operations/_index.md): חריטת מצח, עיבוד גס של פרופיל, גימור פרופיל, עיבוד גס של חריץ, גימור חריץ, ניתוק, הברגה, מדר, קונוס, רב-מעברים, עיבוד צורה, וכן חריטה פנימית (Bore). הרצועה מציגה אותם במסמך של מחרטה או של חריטה-כרסום (כלים מונעים). על הלשוניות עצמן ראו בדף ההוא; על משמעותו של סירוב באופן כללי ראו [קריאת הודעת סירוב](@/guide/reference/refusals.md).

> **שתי משמעויות של "חריטה-כרסום".**
>
> - **חריטה-כרסום (כלים מונעים)**: מחרטה, או מרכז חריטה רב-משימתי, שגם מכרסם בעזרת כלים מונעים בצריח שלו, בדרך כלל עם ציר C ולעיתים עם ציר Y. זהו סוג המכונה ש-CamCraft קוראת לו **Mill-turn**: הקובץ המובנה `millturn.mch` (Multitasking 5-axis) והלשונית **Mill-turning** ברצועת הכלים.
> - **חריטה על כרסומת**: כרסומת שמשמשת כמחרטה. החלק מסתובב בכוש של הכרסומת, כלי המחרטה ניצבים על השולחן, ולכל כלי יש נקודת אפס משלו. מצב ה-setup הזה (העמדה) זמין דרך MCP, בעקבות המחקר ב-#2580. הוא מתיר חריטה ופעולת קידוח במרכז, אך מסרב לכרסום ולקידוח חורים רוחביים. תהליך העבודה המלא בממשק המשתמש ובפוסט-פרוססור אינו זמין עדיין.
>
> במדריך זה, "חריטה-כרסום" פירושו תמיד הסוג עם הכלים המונעים.

האורכים ב-mm (באינצ'ים במסמך אינצ'י), והקידמות ב-mm/min (in/min). ברירות המחדל שלהלן הן הערכים שאיתם מתחילה פעולה שזה עתה נוצרה: קידמה 1200, קידמת כניסה 300, מרווח בטיחות 25 מעל ראש חומר הגלם, Top of Part Z בראש המודל, הגובה הנמוך (Bottom of Part Z או Parting Plane Z) בתחתית המודל, וסיבולת 0.05. חריטת מצח היא היוצאת מן הכלל: היא מתחילה בראש חומר הגלם וחורטת מצח כלפי מטה עד ראש המודל. פעולה שסוגה שונה שומרת על המספרים שכבר היו לה.

כחול מציג את תנועת הפעולה; כתום מקווקו מציג את הגישה ואת הנסיגה; אפור מציג את העובד. התרשימים האלה אינם מסלולי כלי של NC שנוצרו, ואין להם קנה מידה.

## המשותף לכל סוגי החריטה

**נקודות התחלה ויציאה.** סוג חריטה עובד לפי המודל המסובב סביב צירו: הגבול שלו הוא הצללית של הפרופיל החרוט עצמו, הנקראת בין שני הגבהים, והגדרות Boundary אינן חלות. כל סוג מלבד הברגה מקבל **Start point** ו-**Exit point** בלשונית Geometry, וכל אחת מהן היא נקודה במישור (Z, X) של המחרטה (MCP: `picks`, כאשר כל בחירה מציינת את ה-`z` שלה, והרדיוס נקרא ביחס לציר החריטה). המעבר הראשון מתחיל בנקודת ההתחלה והמעבר האחרון עוזב בנקודת היציאה. כשלא צוינה נקודה, מסלול הכלי זהה לקודם. הברגה שומרת על כלל ההתחלה שלה. נקודה שאי אפשר להשתמש בה נדחית, וההודעה נוקבת בשם הפעולה ובנקודה:

- חריטת מצח, עיבוד גס של פרופיל, גימור פרופיל, מדר, קונוס ורב-מעברים (הסוגים שעובדים עם פלטה בעלת קצה): הנקודה חייבת להיות באוויר, מחוץ לחומר; התנועה המהירה אליה וממנה אסור לה לחצות את המוט; ותנועת הקידמה שבין הנקודה לבין החיתוך חייבת להרחיק את קצה הפלטה מהחלק. נקודה בלתי אפשרית נדחית, וההודעה נוקבת בשמה.
- עיבוד גס של חריץ וגימור חריץ: כלל הלהב בודק את רוחב הלהב, ולא עיגול אחד. כל אלה נדחים: נקודה בתוך רדיוס המוט או לפני הקצה החופשי של המוט במרחק של חצי מרוחב הלהב, תנועה מהירה שחוצה את המוט, תנועת קידמה שהרצועה שלה נוגעת בחלק בתוספת תוספת העיבוד (כך שצד של הלהב היה עובר דרך דופן של חריץ), תנועת קידמה שכיוונה אינו לאורך הלהב, ונקודה על מסלול כלי של להב שיש בו קשת.
- ניתוק חלק שומר על מרכז רוחב החיתוך, על שני צדי הלהב ועל החתיכה שנבחרה; הבדיקה הסופית של רוחב החיתוך רצה על כל מסלול הכלי. חריטת צורה שומרת על פרופיל הכתר ועל החיתוך הרדיאלי בכל שקע, ושינוי ב-Z נע בחלל הריק, ללא מגע בחומר, ברדיוס הנבחר. בורינג מקבל רדיוס בהתקרבות או בנסיגה הרדיאלית שבין החוד הממורכז לדופן, וברדיוס של החוד הממורכז, ערך Z לאורך הנתיב הצירי. בורינג בודק את החוד, הראש והקנה מול החלק, חומר הגלם המקורי והחיתוכים שהושלמו, ודוחה נתיב אלכסוני שאינו יכול להוכיח. הבדיקה של הלהב המתחלף המלא כוללת מתקני דפינה נייחים ולחיים מסתובבות, והפוסט-פרוססור חוזר עליה מול המיקום הנוכחי של מתקן הדפינה. בחירת נקודה יכולה להידחות ליד מדרגה מקומית, משום שתחום המרווח של הסוגים החיצוניים הוא שמרני.

**הכלי.** כל סוג בודק את סוג הכלי שלו: חריטת מצח, עיבוד גס של פרופיל, גימור פרופיל, פאזה, קונוס ורב-מעברים משתמשים בלהב חריטה מתחלף; עיבוד גס של חריץ, גימור חריץ וניתוק חלק בלהב חריצה; הברגה בלהב הברגה מתחלף; צורה בכלי חיתוך צורני (form gauge); חריטה פנימית במוט בורינג. כלי שגוי נדחה וההודעה מציינת את שמו ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). רדיוס החוד של הלהב המתחלף, רוחב הלהב, הרוחב וזווית הצורה של להב התבריג, ורוחב הרצועה ורדיוס הכתר של כלי החיתוך הצורני מוגדרים בכלי, ולא בפעולה.

**ציר הסיבוב של הכוש.** תוכנית המחרטה מגדירה כל קוטר סביב ציר Z של העולם דרך נקודת האפס. חלק שהציר שלו נוטה ביחס לציר Z של העולם, או נמצא במרחק מהראשית, ביותר ממה שהפוסט-פרוססור יכול לכתוב, נדחה לפני היצירה ושוב בפוסט-פרוססור: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it".

**מהירות חיתוך וקידמה לסיבוב.** להב חריטה מתחלף, להב חריצה, כלי חיתוך צורני (form gauge) או מוט בורינג יכולים להגדיר נתוני חריטה בדף הכלי: **Surface speed** (m/min, ft/min במסמך באינצ'ים), **Feed per rev** (mm/rev) ו-**Max rpm** משלו. כאשר הנתון מוגדר, כל סוג חריטה מלבד הברגה כותב בפוסט מהירות חיתוך קבועה (G96); בלעדיו נכתב בפוסט ה-rpm של הכלי (G97). הברגה פועלת תמיד ב-rpm קבוע: מעבר מסונכרן מחייב זאת. ההצעה של הלשונית Feeds קוראת את קוטר הסיבוב של חומר הגלם; כאשר מחילים אותה, היא קובעת את ערכי הקידמה ב-mm/min שנכתבים בפוסט כקידמה לסיבוב שבטבלה.

**תקרת ה-rpm.** העמדה יכולה להגדיר את ה-rpm המרבי הנקוב של התפסנית או הקולט שלה (שורת אמצעי הדפינה בדף Setups). מהירות חיתוך קבועה מוגבלת לנמוך מבין הגבול של המכונה, של הכלי והגבול הזה. קטע ב-rpm קבוע שחורג ממנו נדחה בפוסט-פרוססור, ולעולם אינו מוגבל בשקט: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**מחזיק הכלי.** הגוף של כלי המוחזק במחרטה נבדק בכל תנועה מול חומר הגלם כפי שהוא באותו רגע; רק טביעת הרגל החותכת רשאית לגעת בחומר.

**לא על כוש העבודה.** פוסט-פרוססור של מחרטה מסובב את חומר העבודה עבור סוגי החריטה ועבור קידוח על ציר הסיבוב של הכוש. סוג כרסום שנשלח לפוסט-פרוססור של מחרטה נדחה ("a <kind> operation would be posted on the work spindle
- ..."), אלא אם מסלול הכלי שלו מציין זווית C: זוהי עבודה בכלי מונע, שבה הכלי מסתובב וחומר העבודה מוחזק על C.

## חריטת מצח

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![מבט מהצד על מעברים רדיאליים המבצעים חריטת מצח בקצה של מוט מסתובב.](../../../operation-paths.svg#Facing)

**מטרה:** חריטת מצח של קצה המוט בניצב לציר, בצעדים מראש החלק אל מישור חריטת המצח. בחרו בה כדי לנקות את הקצה לפני עיבוד פרופיל; סוג פרופיל חורט לאורך המוט, ולא על פני הקצה שלו.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z מישור חריטת המצח | 25 מעל ראש חומר הגלם / ראש חומר הגלם / ראש המודל |
| גבהים | עומק שבב (היגש צירי לכל שלב) | 0.5 |
| מעברים | סיבולת | 0.05 |
| קידמות | קידמה / קידמת כניסה ישרה לחומר | 1200 / 300 |

עומק השבב חייב להישאר קטן מפעמיים רדיוס החוד של הלהב המתחלף, אחרת יישאר רכס בין השלבים.

**סיבות דחייה נפוצות:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"; "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"; "nothing to face - the facing plane stands at or above the top of both the part and its stock"; "the facing ladder would run ... stations - the stepdown is far too fine ...".

## עיבוד גס של פרופיל

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![מבט מהצד על מעברי עיבוד גס עוקבים מחוץ לפרופיל חרוט.](../../../operation-paths.svg#ProfileRough)

**מטרה:** עיבוד גס של הפרופיל החיצוני בירידה בסולם של שלבים רדיאליים, תוך השארת שכבה דקה עבור מעבר גימור. בחרו בה לפני גימור פרופיל; בחרו ברב-מעברים לעיבוד גס ועיבוד גמר בפעולה אחת.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| גבהים | עומק שבב (שכבה רדיאלית לכל שלב) | 0.5 |
| גבהים | תוספת עיבוד | 0.25 |
| מעברים | סיבולת | 0.05 |
| קידמות | קידמה / קידמת כניסה ישרה לחומר | 1200 / 300 |

הכלי חודר פנימה בקצה אחד של החלון ומחליק החוצה בקצה השני.

עיבוד גס של פרופיל מקבל חלק סיבובי עם קונוס וכתפיים ניצבות. יצירה שדחתה מודל כזה משום שלנורמלים שלו לא היה ציר סיבוב משותף, מתאימה כעת מחדש את הנקודה המשותפת של הנורמלים של הפאות הקטנות (facets) בתוך סיבולת המרחק הרגילה, ומשתמשת בהתאמה החדשה רק כאשר כל מגע מקורי נשאר בתוך הסיבולת הזו. בדיקות המגע (bearing) והדחייה שומרות על הגבולות שלהן, וחלק עם בליטה גדולה מחוץ לציר עדיין נדחה וההודעה מציינת את שמו.

**סיבות דחייה נפוצות:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"; "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."; "nothing to turn - the height window holds no length of the bar"; "the roughing ladder holds no rung"; "the roughing ladder would run ... radial rungs - the stepdown is far too ...".

## גימור פרופיל

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![מבט מהצד על מעבר עיבוד גמר אחד לאורך פרופיל חרוט.](../../../operation-paths.svg#ProfileFinish)

**מטרה:** מעבר אחד של חוד הלהב המתחלף לאורך הפרופיל הסופי. בחרו בה אחרי עיבוד גס של פרופיל (או אחרי חומר גלם שכבר קרוב למידה).

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| מעברים | סיבולת | 0.05 |
| קידמות | קידמה / קידמת כניסה ישרה לחומר | 1200 / 300 |

אין עומק שבב: הדפוס כולו הוא מעבר אחד.

**סיבות דחייה נפוצות:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"; "nothing to turn - the height window holds no length of the bar"; "the turned profile has nothing to ride".

## עיבוד גס של חריץ

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![מבט מהצד על כניסות ישרות עוקבות של הלהב לרוחב חריץ.](../../../operation-paths.svg#GrooveRough)

**מטרה:** העמקת חריץ באמצעות להב חריצה, כניסה ישרה אחר כניסה ישרה, תוך השארת שכבה דקה על הדפנות והתחתית. בחרו בה במקום עיבוד גס של פרופיל כאשר בפרופיל יש חריץ שחרור (חריץ שלהב מתחלף בעל חוד אינו יכול להגיע אליו); בצעו גימור באמצעות גימור חריץ.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| גבהים | עומק שבב | 0.5 |
| גבהים | תוספת עיבוד | 0.25 |
| מעברים | סיבולת | 0.05 |
| קידמות | קידמה בכניסה ישרה | 300 |

רוחב הלהב הוא רוחב החיתוך: החיתוך של החריץ נעשה לפי מרכזים לרוחב החלון.

**סיבות דחייה נפוצות:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"; "a blade of width ... cuts no band ..."; "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"; "grooving needs a positive stepdown"; "the center sweep would run more than ... passes - the blade is far too narrow for the window ...".

## גימור חריץ

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![מבט מהצד על כניסות ישרות של הלהב עד תחתית החריץ המוגמרת.](../../../operation-paths.svg#GrooveFinish)

**מטרה:** כניסה ישרה אחת לכל מרכז עד תחתית החריץ, בלי להשאיר תוספת. בחרו בה אחרי עיבוד גס של חריץ.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| מעברים | סיבולת | 0.05 |
| קידמות | קידמה בכניסה ישרה | 300 |

**סיבות דחייה נפוצות:** הדחיות של עיבוד גס של חריץ הנוגעות לחלון וללהב, וכן "nothing to groove - the height window holds no length of the bar".

## ניתוק חלק

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![מבט מהצד על מסלול כלי ניתוק רדיאלי אחד לעבר ציר הסיבוב של הכוש.](../../../operation-paths.svg#Part)

**מטרה:** ניתוק החלק המוגמר מהמוט באמצעות להב חריצה, במישור הניתוק. הסולם יורד דרך מלוא גובה המוט, והשלב האחרון מביא את קצה הלהב אל הציר. בחרו בה אחרונה.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z מישור הניתוק | 25 מעל ראש חומר הגלם / תחתית המודל |
| גבהים | עומק שבב (היגש רדיאלי לכל שלב) | 0.5 |
| מעברים | סיבולת | 0.05 |
| מעברים | החלק הוא | החתיכה המנותקת |
| מעברים | חומר גלם אחורי | 0 |
| קידמות | קידמה בכניסה ישרה | 300 |
| מזין מוטות | טעינת מוט לפני החיתוך / קידום המוט | כבוי / מעצור המזין |
| מזין מוטות | פריקת החלק אחרי החיתוך / העברה לכוש המשני | כבוי / כבוי |
| מזין מוטות | תקציב מדידה בגשוש | כבוי |

**The part is** בוחר איזו פיסה היא החלק המוגמר. **Cut-off piece** שומר את הפיסה שנחתכה מהקצה החופשי. **Chuck piece** שומר את הפיסה שבתפסנית וחותך שארית קצרה מהקצה החופשי. כל רוחב החריץ נשאר בצד הפסולת של מישור הניתוק.

**Back stock** מרחיק את כל רוחב החריץ ממישור הניתוק. החלק שומר כמות כזו של חומר על פאת הקצה שלו, עבור מעבר חריטת מצח מאוחר יותר. אפס מציב את צד הלהב על המישור.

לשונית מזין המוט (Bar feeder) אינה מעצבת אף מסלול כלי: היא קובעת מה התוכנית המופקת מאותתת סביב החיתוך. **Transfer to sub-spindle** נדחה בשער התוכנית במכונה שלא מוגדר בה כוש שני. **Probe budget** מוסיף לקוד המופק מדידה של החלק המוגמר, ומעכב את הפקת הקוד כאשר החומר בולט מעל המודל ביותר מהתקציב הזה.

**סירובים נפוצים:** "nothing to part - the parting plane stands off the end of the bar" (אין חלק לנתק: מישור הניתוק נמצא מחוץ לקצה המוט); "nothing to part - the parting plane stands in the air past the bar's top" (אין חלק לנתק: מישור הניתוק נמצא באוויר, מעבר לראש המוט); "parting needs a positive stepdown" (ניתוק דורש עומק שבב חיובי).

## הברגה

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![מבט על מעברי הברגה סליליים מסונכרנים על מוט מסתובב.](../../../operation-paths.svg#Threading)

**מיועד ל:** הברגה בחוד יחיד של תבריג ממודל (חתך V סיבובי) באמצעות להב מתחלף להברגה, במעברים בעומק הולך וגדל. כל מעבר נע לכיוון התפסנית.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| מעברים | סיבולת | 0.05 |
| מעברים | פסיעה | 2 |
| מעברים | עומק | 1.08 |
| מעברים | היגש | 0.4 |
| מעברים | כיוון התבריג | תבריג ימני |
| קידמות | קידמה / קידמת כניסה ישרה לחומר | 1200 / 300 |

זווית ה-V נקבעת לפי הכלי (זווית הצורה שלו), לא לפי הפעולה. תבריג ימני מופק עם M03; תבריג שמאלי עם M04, כאשר הלהב המתחלף מורכב לסיבוב הפוך. בהברגה הקוד המופק קובע סל"ד קבוע (G97).

**Repeat each depth**, כבוי כברירת מחדל בלשונית Passes, חוזר על כל מעבר עיבוד גס באותו עומק, באותו גב שן ובאותה פאזת סליל. הוא אינו חוזר על מעברי עיבוד הגמר או על מעברי הגמר החוזרים בשורש התבריג. פלט G32/G33 כולל את המעברים החוזרים האלה; מחזורי G76 של Fanuc ושל Tormach PathPilot דוחים את האפשרות, מפני שהמחזורים שלהם חותכים כל עומק של עיבוד גס פעם אחת בלבד.

עם אפשרות הפוסט **G76** של Fanuc, תוספת עיבוד הגמר ומספר מעברי הגמר החוזרים בשורש התבריג (spring passes) מתארים את המעברים שאומתו. התבריג המטרי שבברירת המחדל כותב כעת `R0.4`, במקום `R0`, כדי למנוע מעבר נוסף בעומק מלא. G32 נשאר פלט ברירת המחדל. G76 דוחה היגש מתחלף, תבריג במעבר אחד, או זווית גב שן מוכפלת שאינה 0, 29, 30, 55, 60 או 80 מעלות. הוא דוחה גם תזמון מעברים במילים מעוגלות שאינו יכול להתאים למספר המעברים שאומת. אלה בדיקות תוכנה; התנהגות G76 עם היגש לאורך גב השן ב-Fanuc עדיין דורשת הרצה על בקר. קראו את התוכנית וודאו את המחזור של הבקר לפני העיבוד.

ליבת התבריג דוחה פסיעה, עומק או היגש שאינם סופיים וחיוביים, וכן קידמה או קידמת כניסה (plunge feed) שאינן סופיות, ומציינת בשמו את הערך שנדחה. היא אינה כותבת תנועות עבורם.

**סירובים נפוצים:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (אין מה להבריג: אין בחלון שקע מתחת למשטח המוט; הברגה חותכת תבריג ממודל); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (הלהב המתחלף אינו מתאים לפסיעה: ה-V רחב מהחריץ שאותו התבקש לחתוך); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (עומק התבריג חורג אל מעבר לציר); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (בתוך הסיבולת של התבריג לא ניתן להבדיל בין השקע לפסגה: העמיקו את התבריג או הדקו את הסיבולת); "the bar's axis stands ... degrees off the spindle ..." (ציר המוט נטוי ביחס לכוש); "the thread would run more than ... turns ..." (התבריג יחרוג ממספר הסיבובים המותר); "threading needs a positive pitch" (הברגה דורשת פסיעה חיובית) (או עומק, או היגש).

## מדר

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![מבט צד על מעבר חריטה לרוחב מדר ממודל.](../../../operation-paths.svg#Chamfering)

**מיועד ל:** מעבר לאורך מדר שכבר קיים במודל, בזווית מוגדרת, באמצעות להב מתחלף לחריטה. בחרו בפעולה זו במקום Profile Finish (עיבוד גמר של פרופיל) כדי לבצע חיתוך של קונוס ממודל אחד בלבד, בתוך חלון צר.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| מעברים | סיבולת | 0.05 |
| מעברים | זווית מהגליל | 45° |
| קידמות | קידמה / קידמת כניסה ישרה לחומר | 1200 / 300 |

**סירובים נפוצים:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (המודל אינו מדר בזווית המבוקשת בחלון זה: פני השטח שלו סוטים מהקונוס שהוגדר; מדלו את הפאה או צמצמו את החלון אליה); "a chamfer of ... degrees is a face - facing is its own kind" (מדר בזווית כזו הוא פאה: חריטת מצח היא סוג פעולה נפרד); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (מדר בזווית כזו הוא גליל: סוג פעולה זה מטפל רק בקונוס).

## קונוס

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![מבט צד על מעבר חריטה לאורך קונוס ממודל.](../../../operation-paths.svg#TaperTurning)

**מיועד ל:** מעבר לאורך קונוס ממודל בין שני קטרים מוגדרים, באמצעות להב מתחלף לחריטה.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| מעברים | סיבולת | 0.05 |
| מעברים | קוטר תחתון / קוטר עליון | 20 / 16 |
| קידמות | קידמה / קידמת כניסה ישרה לחומר | 1200 / 300 |

הקטרים הם התחייבות שהמודל חייב לעמוד בה בתוך הסיבולת.

**סירובים נפוצים:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (המודל אינו הקונוס שהוגדר: פני השטח שלו סוטים מקו הקונוס; בצעו עיבוד גס של המוט קרוב אליו, או הוסיפו את הקונוס לפרופיל במודל); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (קוטר זה אינו מידה תקפה: קצות הקונוס נמצאים על הציר או ...); "a taper that stands on the axis at both ends is a line, not a part ..." (קונוס ששני קצותיו על הציר הוא קו, לא חלק).

## ריבוי מעברים

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![מבט צד על מעברי עיבוד גס ומעברי עיבוד גמר לאורך פרופיל חרוט.](../../../operation-paths.svg#MultiPassTurning)

**מיועד ל:** עיבוד גס ועיבוד גמר של הפרופיל החיצוני בפעולה אחת: סולם המעברים של Profile Rough (עיבוד גס), ואחריו מעברי עיבוד גמר שמתחלקים בתוספת שנותרה. בחרו בפעולה זו במקום הצמד Profile Rough ו-Profile Finish כאשר כלי אחד מבצע את שניהם.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| מעברים | סיבולת | 0.05 |
| מעברים | עומק שבב | 0.5 |
| מעברים | תוספת עיבוד | 0.25 |
| מעברים | מעברי עיבוד גמר | 3 |
| קידמות | קידמה / קידמת כניסה ישרה לחומר | 1200 / 300 |

**סירובים נפוצים:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (חריטה מרובת מעברים ללא מעבר עיבוד גמר משאירה את חומר הגלם במקומו: עיבוד הגמר הוא שקובע את הפרופיל); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (כמות כזו של מעברי עיבוד גמר היא רצף ליטוש, לא תוכנית חריטה: סוג פעולה זה מגביל את סולמות המעברים); הסירובים של Profile Rough (עיבוד גס) בנוגע לעומק שבב ולתוספת עיבוד.

## צורה

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![מבט צד על כלי צורה שנכנס ישר לתוך חריץ מעוקל.](../../../operation-paths.svg#FormTurning)

**מיועד ל:** החדרת צורה ממודלת (חריץ סיבובי עם תחתית מעוקלת) באמצעות כלי צורה שהכתר המושחז שלו תואם לה. בחרו בפעולה זו במקום Groove Rough (עיבוד גס של חריץ) כאשר התחתית היא קשת שכלי הצורה נושא.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| מעברים | סיבולת | 0.05 |
| קידמות | קידמה / קידמת כניסה ישרה לחומר | 1200 / 300 |

אין עומק להגדיר: המודל קובע אותו, והכתר נקבע לפי הכלי.

**סירובים נפוצים:** "nothing to form - no surface stands ... down from the bar in this window ..." (אין מה לעצב: אין בחלון זה משטח מתחת למוט); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (כתר ברדיוס זה אינו קשת כלל: תחתית שטוחה מתאימה ללהב רחב); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (הרצועה המושחזת רחבה מטווח ההגעה של הכתר שלה: השחיזו צר יותר או כתר רדוד יותר); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (החלון מכיל יותר משטחי צורה ממה שהליבה מתכנתת בפעולה אחת: חלקו את החלון); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (הכתר שמתאים לשקע נמצא על הציר או חוצה אותו: זהו קדח, וקדחים הם עבודת בורינג).

## הרחבת קדח

<!-- catalog:examples:start -->
**מקרי דוגמה**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![מבט צד על מוט חריטה פנימית שעוקב אחר דופן של קדח קיים.](../../../operation-paths.svg#BoringTurning)

**מיועד ל:** חריטה של הדופן הפנימית של קדח שכבר קיים בחלק, באמצעות מוט חריטה פנימית שעובר על הדופן עם קצהו. בחרו בפעולה זו עבור קוטר פנימי שקיים במודל; כאשר המודל מלא על הציר, הפעולה מסרבת, מפני שבורינג אינו מבצע קידוח.

| לשונית | הגדרה | ברירת מחדל |
|---|---|---|
| גבהים | Z מרווח / Z ראש החלק / Z תחתית החלק | 25 מעל ראש חומר הגלם / ראש המודל / תחתית המודל |
| מעברים | סיבולת | 0.05 |
| קידמות | קידמה / קידמת כניסה ישרה לחומר | 1200 / 300 |

המידה שהקדח שומר נקבעת לפי רדיוס החוד של המוט, שמוגדר בכלי.

**סירובים נפוצים:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (אין מה להרחיב: אין בחלון חלל קדח פתוח; הציר עובר במתכת מלאה, וקידוח אינו מתפקידה של פעולה זו); "the window's bottom stands within the nose's reach of the hole's floor ..." (תחתית החלון נמצאת בטווח ההגעה של קצה הכלי לתחתית הקדח); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (ראש החלון נמצא בטווח ההגעה של קצה הכלי לתקרה: הנמיכו את Z העליון); "nothing to bore - the window holds no wall off the axis" (אין מה להרחיב: אין בחלון דופן מחוץ לציר).

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
