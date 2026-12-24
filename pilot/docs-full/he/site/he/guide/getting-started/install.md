+++
title = "התקנה"
description = "הורידו את הקובץ היחיד המתאים למחשב שלכם והתקינו אותו, שלב אחר שלב."
weight = 1
aliases = ["guide/install/"]
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

CamCraft היא תוכנה בגרסה שלפני 1.0, המיועדת לבדיקות. לפני חיתוך מתכת, בדקו כל תוכנית בסימולציה המובנית במכונה עצמה, ובצעו לה הרצה יבשה כשהכוש כבוי וציר Z מורם.

אין צורך בחשבון GitHub כדי להוריד. פתחו את [הגרסה האחרונה](https://github.com/NeoTech/Camcraft/releases/latest), גללו למטה אל הרשימה **Assets** ולחצו על קובץ אחד. התעלמו משני הקבצים בשם **Source code**: הם מיועדים למתכנתים.

## איזה קובץ להוריד?

| המחשב שלכם | הורידו את הקובץ הזה | לאחר מכן |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, לדוגמה `camcraft-0.30.0-win-x64-setup.exe` | לחצו עליו פעמיים ופעלו לפי הוראות תוכנית ההתקנה. |
| Mac עם Apple Silicon (M1 ומעלה) | `camcraft-<version>-macos-arm64.dmg`, לדוגמה `camcraft-0.30.0-macos-arm64.dmg` | פתחו אותו וגררו את CamCraft אל Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, לדוגמה `camcraft-0.30.0-linux-x86_64.AppImage`, או קובץ `.deb` ב-Ubuntu או ב-Debian | ראו את השלבים עבור Linux בהמשך. |

`<version>` מציין את מספר הגרסה, כגון `0.30.0`. המספר מופיע בשם הקובץ שלכם.

מחשבי Mac עם Intel: עדיין אין הורדה מוכנה לשימוש; שאלו ב-[Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. הורידו את `camcraft-<version>-win-x64-setup.exe`.
2. לחצו עליו פעמיים. ההתקנה היא למשתמש שלכם בלבד, ואינה מבקשת סיסמת מנהל מערכת.
3. ייתכן ש-Windows יציג תיבה כחולה **Windows protected your PC** (SmartScreen), מפני שתוכנית ההתקנה חדשה ולא הורדה על ידי רבים. לחצו על **More info**, ולאחר מכן על **Run anyway**. הפעילו אותה רק אם הורדתם אותה מעמוד הגרסאות של CamCraft.
4. הפעילו את **CamCraft** מתפריט Start.

אם היישום נסגר בעת ההפעלה, אם התצוגה קופאת, או אם אתם צריכים לדווח על בעיה, ראו [פתרון בעיות ב-Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. הורידו את `camcraft-<version>-macos-arm64.dmg`. הוא מיועד למחשבי Mac עם Apple Silicon (M1 ומעלה).
2. פתחו אותו וגררו את `CamCraft.app` אל Applications.
3. פתחו את CamCraft מתוך Applications. אם macOS מודיע שאינו יכול לבדוק את היישום או חוסם אותו, נסו תחילה לפתוח את היישום פעם אחת. אם אתם סומכים על ההורדה, עברו אל **System Settings → Privacy & Security**, גללו למטה ובחרו **Open Anyway**. ראו [הוראות Apple להפעלה ראשונה](https://support.apple.com/en-us/102445).

גרסאות שנבנו עם אישורי Developer ID חתומות ועברו אישור נוטריוני של Apple‏ (notarized). בגרסאות אחרות נעשה שימוש בחתימה אד-הוק, ולכן ייתכן ש-macOS 15 ומעלה ידרוש את השלב שלעיל.

## Linux

AppImage (כל הפצה; שום דבר אינו מותקן):

1. הורידו את קובץ `.AppImage`.
2. במנהל הקבצים, לחצו על הקובץ לחיצה ימנית, בחרו **Properties**, ולאחר מכן **Permissions**, ואפשרו להריץ את הקובץ כתוכנית (הניסוח משתנה בין סביבות שולחן העבודה). במסוף, הפקודה `chmod +x` על הקובץ עושה את אותו הדבר.
3. לחצו פעמיים על הקובץ, או הריצו אותו מהמסוף.

Ubuntu או Debian: הורידו את קובץ `.deb`, פתחו אותו באמצעות מתקין התוכנות (או התקינו אותו בעזרת כלי ניהול החבילות), ואז הפעילו את **CamCraft** מתפריט היישומים, או הריצו `camcraft`.

## פורמטים אחרים

- **ZIP נייד ל-Windows:** חלצו אותו לכל מקום שתרצו והריצו את `camcraft-ui.exe`.
- **DEB או RPM ל-Linux:** התקינו את החבילה והפעילו את **CamCraft** מתפריט היישומים, או הריצו `camcraft`.
- **TAR.GZ ל-Linux:** חלצו אותו והריצו `./camcraft-ui` מתוך התיקייה שחולצה.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, ולאחר מכן הריצו `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, ולאחר מכן `flatpak run io.github.NeoTech.Camcraft`. סביבת הריצה של Freedesktop מורדת בנפרד בפעם הראשונה.
- **Arch Linux:** התקינו את `pkg.tar.zst` מתוך הגרסה שפורסמה, או בנו את המתכון שבתיקייה `aur/` של המאגר באמצעות `makepkg -si`.
- **ZIP ל-macOS:** חלצו אותו במקום להשתמש ב-DMG. היישום פועל מתוך `CamCraft.app/Contents/MacOS/camcraft-ui`, וכלי שורת הפקודה (`camcraft-cli`) והפוסט-פרוססור (`post`) נמצאים באותה תיקיית `MacOS`. שם הקובץ הוא `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` מפרט סכום ביקורת (checksum) לכל קובץ, אם תרצו לאמת הורדה.

## מה נמצא בקובצי הארכיון

קובצי הארכיון הניידים מכילים את יישום שולחן העבודה (`camcraft-ui`), את כלי שורת הפקודה (`camcraft-cli`), את הפוסט-פרוססור העצמאי (`post`) ואת המשאבים שהיישום צריך: פוסט-פרוססורים, הגדרות מכונה, סמלים, גופנים וערכות נושא. `TESTING.md` בכל ארכיון מפרט בדיקות ידניות.

## בנייה מקוד המקור

נדרשת Rust 1.95 או גרסה חדשה יותר.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

שורת הפקודה מתוארת, עם דוגמאות שניתן להריץ, ב-[שורת פקודה](@/guide/automate/cli.md).

בהמשך: החלק הראשון שלכם, ב-[הפעלה ראשונה](@/guide/getting-started/first-run.md).

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=he&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
