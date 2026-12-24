+++
title = "שערי בדיקה"
description = "שלוש רמות שער, שמורצות מקומית עם cargo xtask gate."
weight = 3
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

הבדיקות רצות מקומית, בכל מערכת הפעלה, באמצעות פקודה אחת מה-crate‏ `xtask/` של ה-workspace:‏ `cargo xtask gate <tier>`. יש שלוש רמות, כך ששינוי לעולם אינו מתעכב בגלל שעות של בדיקות שאינן קשורות אליו. ערוץ קל נפרד משרת את הסקירה.

| רמה | מתי | מה רץ | יעד |
|---|---|---|---|
| `quick` | בכל שינוי | רק קובצי הבדיקה הבינאריים ופונקציות הבדיקה שה-diff נוגע בהם, במצב debug | 5 דקות או פחות |
| `batch` | לפני אצווה של commits | כל חבילות הבדיקה במצב debug מלבד האיטיות, חבילות ה-UI ו-clippy | 20 דקות או פחות |
| `release` | בעת הוצאת גרסה | הכול, כולל הערוצים הכבדים שמסומנים להתעלמות, במצב release | כמה זמן שנדרש |

`cargo xtask gate light` מריץ במצב release את התאומות הקלות של הבדיקות הכבדות (נתוני בדיקה קטנים יותר או ערכות מצומצמות), בזמן הסקירה והמיזוג.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

היומנים נשמרים ב-`gate-logs/<tier>-<timestamp>/`. הסקריפטים `scripts/gate.ps1` (PowerShell) ו-`scripts/gate.sh` (bash) הם מעטפות דקות שמעבירות את הקריאה אל `cargo xtask gate`. הפקודה `cargo xtask gate` עצמה זהה ב-Windows,‏ macOS ו-Linux.

## בודקים את השינוי, לא את הכול

תיקון מוכח באמצעות הבדיקות שמקבעות אותו, כשמריצים אותן אחת אחת. חבילת בדיקות שלמה רצה רק כאשר השינוי נוגע במה שהחבילה מכסה; הכותרת של כל חבילה מציינת את המודולים שהיא מכסה (מפת השער שלה), ו-`quick` בוחר חבילות לפי המפות האלה.

## היכן נמצאות הבדיקות

- `crates/app/tests/`: בדיקות של app ושל פקודות, עם נתוני בדיקה משותפים ב-`tests/common/`.
- `crates/ui/tests/`: בדיקות UI שמפעילות את היישום האמיתי; יש להריץ אותן כשספריית העבודה היא `crates/ui`.
- כל crate אחר מכיל את הבדיקות שלו. פלטי הייחוס (golden) של מסלול כלי ושל G-code נמצאים ב-`tests/golden/`.
- בדיקות שנמשכות יותר מכדקה במצב debug מסומנות ב-`#[ignore]` עם ציון הערוץ הכבד שלהן, ורצות ברמת release.
- תמונות ה-snapshot ברמת הפיקסלים של ה-UI רצות רק ברמת release. pull request לעולם אינו משנה PNG של snapshot; בדיקות מבניות מוודאות את מה שכל snapshot שומר עליו, כטקסט שתקף בכל מערכת הפעלה.

## GitHub Actions

דקות ה-Actions מוקצבות, ו-pull request אינו מתחיל שום הרצה מעצמו. כל push אל `main` מריץ את רמת batch על runner באירוח עצמי (`post-merge.yml`). `release.yml` בונה ומפרסם גרסה (ואת האתר הזה) מתוך תג `vX.Y.0`. הרצה רגילה שהופעלה ידנית על ענף בונה לצורך בדיקה ואינה מפרסמת דבר; הרצה שהופעלה ידנית על תג `vX.Y.0` מפרסמת, כפי ששלב התג של `cut.yml` עושה. הרצת `site_only` מענף `site/*` פורסת את האתר בלי גרסה. את תהליך הוצאת הגרסה (`cut.yml`) ואת מריץ הבדיקות של pull request‏ (`pr-test.yml`) מפעילים ידנית, והם משתמשים ב-runners באירוח עצמי.

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
