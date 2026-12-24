+++
title = "פקודות וביטול פעולות"
description = "כל שינוי במסמך הוא פקודה שאפשר לבטל."
weight = 2
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

## הכול הוא פקודה

שינוי במסמך לעולם אינו כתיבה ישירה לשדה מתוך ה-UI. הוא **פקודה**: ערך שיודע איך להחיל את עצמו על עולם ה-ECS ואיך להפוך את עצמו במדויק.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

ההיסטוריה (`History` ב-`crates/app/src/commands/mod.rs`) היא מחסנית ליניארית של ביטול/ביצוע מחדש של פקודות שבוצעו, והיא מקור האמת היחיד לגבי מה שביטול (Ctrl+Z, ו-Cmd+Z ב-macOS) וביצוע מחדש (Ctrl+Y, ו-Cmd+Y ב-macOS) יכולים לעשות. ביצוע פקודה חדשה מנקה את מחסנית הביצוע מחדש. ההיסטוריה עוקבת גם אחר העומק בשמירה האחרונה, כך שביטול בחזרה עד לנקודה שנשמרה מחזיר את המסמך למצב נקי.

דוגמאות: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. מצב תצוגה זמני (ריחוף, מצלמה, תצוגות מקדימות של גרירה, המיקום הנוכחי בהרצת הסימולציה) הוא במצב מיידי (immediate-mode) ואי אפשר לבטל אותו.

## אימות בעת הבנייה

פקודה בודקת את הקלט שלה בזמן שהיא נבנית, לא בזמן שהיא רצה. חומר גלם לא תקין, שם setup ריק או שינוי שאינו משנה דבר נדחים עם `CommandError` שמציין את הבעיה, כך שקלט שגוי לעולם לא נכנס להיסטוריה, ו-`apply` / `invert` הן פעולות כתיבה פשוטות שלא יכולות להיכשל באמצע.

## פקודות מגיעות עם כלי MCP

`camcraft-cli mcp` מריץ שרת Model Context Protocol שמאפשר לסוכן AI להפעיל את CamCraft; הכלים שלו (ב-`crates/app/src/mcp/`) קוראים לאותן פקודות הניתנות לביטול שבהן משתמש ה-GUI. אופן ההרצה והשימוש בו מתואר [במדריך סוכני AI‏ (MCP)](@/guide/automate/mcp.md). pull request שמוסיף פקודה הפונה למשתמש מוסיף גם את כלי ה-MCP שלה, או פותח עבורו issue להמשך.

## מחיקה משחררת הכול

מחיקת ישות משחררת כל משאב שמוצמד אליה, למשל את מסלול הכלי השמור במטמון ואת רשתות החומר שנותר של פעולה שנמחקה. דליפה נחשבת באג קריטי.

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
