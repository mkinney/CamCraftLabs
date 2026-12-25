+++
title = "גרסאות"
description = "מספרי גרסה, issues,‏ pull requests והוצאת הגרסה."
weight = 4
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

## מספרי גרסה

מספרי הגרסה פועלים לפי semantic versioning, ונגזרים מה-commits של טווח ההוצאה (Conventional Commits:‏ `feat:`,‏ `fix:`,‏ `docs:` וכן הלאה). הטווח נמשך מהתג הקודם עד נקודת הפיצול, בתוספת התיקונים שהועתקו להוצאה:

| ה-commits של טווח ההוצאה | גרסה |
|---|---|
| שינוי שובר תאימות (`feat!:`,‏ `fix!:` או כותרת תחתונה `BREAKING CHANGE:`) | ראשית (משנית כל עוד המספר הראשי הוא 0) |
| `feat` כלשהו | משנית |
| רק `fix`,‏ `perf` או `refactor` | אין גרסה נפרדת; נכלל בגרסה המשנית הבאה |
| רק `docs`,‏ `test`,‏ `ci`,‏ `build` או `chore` | אין גרסה |

מוציאים רק גרסאות משניות וראשיות, כתגי `vX.Y.0`.

## מ-issue אל main

העבודה מנוהלת כ-issues ב-GitHub, שנבחרים לפי עדיפות מ-`P1` עד `P9`, הנמוך קודם (`P1` פלט לא בטוח או שגוי, קריסה או אובדן נתונים; `P2` ‏`main` שבור או רגרסיה ללא מעקף; `P3` התנהגות שגויה עם מעקף; `P4` עד `P9` עבודה מתוכננת, שיפורים, ליטוש ורעיונות לעתיד), ומשוקללים לפי מאמץ (`effort:low` עד `effort:max`).

1. **תופסים** את ה-issue באמצעות תגובה לפני שכותבים קוד.
2. **פותחים ענף** מה-`main` העדכני ביותר (`issue/<N>-<short-name>`).
3. **מתקנים** אותו עם בדיקה שמקבעת את השינוי, ומתעדים כל החלטה שהתקבלה ב-`docs/decisions/<N>-<slug>.md`.
4. **מעבירים בשער** באמצעות `cargo xtask gate quick`.
5. **פותחים pull request כטיוטה** שמציין מה השתנה, כיצד נבדק, מה לא הופעל בבדיקה, שורת `Changelog:`, ומסתיים ב-`Fixes #N` (או ב-`Refs #N` לעבודה חלקית).
6. ה-PR מסומן כמוכן לאחר שהשערים שלו עוברים, ואז **נסקר** על ידי סוקר שלא כתב אותו. `main` מוגן: כל שינוי מגיע אליו דרך pull request, עם merge commits בלבד.

PR מסוג `fix`,‏ `perf`,‏ `refactor` או `feat` ממוזג ברגע שהסקירה שלו נקייה, גם אם הוא שובר תאימות. חלק מהשינויים ממתינים גם למתחזק, למשל שינוי שמקל כלל של הסוכנים, וכך גם חלק מה-pull requests מבחוץ.

## הוצאת הגרסה

הוצאת גרסה עוברת פיצול, שער, תיוג ומיזוג חזרה. `main` ממשיך לקלוט מיזוגים בזמן שהיא מתבצעת.

1. **רשימת ההוצאה.** המתחזק מחליט אילו issues ו-pull requests פתוחים נכללים בהוצאה. כל pull request ברשימה שההוצאה ממתינה לו, כולל כאלה ששוברים תאימות, ממוזג תחילה אל `main`.
2. **נקודת הפיצול.** הענף `release/vX.Y.0` מתחיל ב-commit אחד של `main`. הוא מקבל את ה-commits של הגרסה ואת העותקים של תיקוני ההוצאה. ה-commits של הגרסה: `cargo xtask decisions --version X.Y.0` אוסף את קובצי ההחלטות אל `RECOMMENDED.md`; נכתבים הערות הגרסה, שורות `CHANGELOG.md`, מניפסט התורמים וקובצי הייחוס (golden) של ה-snapshot; לאחר מכן `cargo xtask release --version X.Y.0 --no-tag --skip-gate` מבצע commit להעלאת מספר הגרסה. תיקון שההוצאה זקוקה לו ממוזג תחילה אל `main` ומועתק באמצעות `git cherry-pick -x`.
3. **שער הגרסה.** ה-workflow‏ `cut.yml`, בשלב `gate`, מריץ את רמת השער release על ענף הגרסה ב-runner באירוח עצמי.
4. **PR המהדורה** `chore(release): X.Y.0`, מענף המהדורה אל `main`. הוא נבדק לפני יצירת התגית ומושהה עד שהתגית קיימת.
5. **תיוג.** `cut.yml`, בשלב `tag`, מתייג את קצה ענף המהדורה שעבר את שער הבדיקות בתגית `vX.Y.0` ואת נקודת הפיצול בתגית `split/vX.Y.0`, ומפעיל את `release.yml`. תהליך העבודה הזה בונה את חבילות המהדורה, מפרסם את מהדורת GitHub עם הקבצים המצורפים אליה, ובונה ומפרסם את האתר הזה מאותו עץ מתויג.
6. **מיזוג חזרה.** אחרי יצירת התגית, ה-pull request של המהדורה ממוזג אל `main` באמצעות merge commit.

כל מהדורה דורסת את האתר, ולכן הוא תמיד מתעד את המהדורה האחרונה; גרסאות ישנות יותר נשארות ב[דף המהדורות](https://github.com/NeoTech/Camcraft/releases).

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
