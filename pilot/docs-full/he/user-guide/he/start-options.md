> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# הפעלת CamCraft: אפשרויות ומשתני סביבה

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

יש להריץ את `camcraft-ui --help` כדי להדפיס את כל אפשרויות ההפעלה ואת כל משתני הסביבה. לא נפתח חלון. `camcraft-ui --version` מדפיס את הגרסה.

אפשר לכתוב אפשרות בצורה `--option value` או בצורה `--option=value`. אפשרות גוברת על משתנה הסביבה שלה. אפשרות שהתוכנית אינה מכירה גורמת לשגיאה שמציינת את שמה. במקרה כזה התוכנית אינה מופעלת.

## אפשרויות

| אפשרות | ערך | משתנה סביבה | ברירת מחדל | מה היא עושה |
|---|---|---|---|---|
| `--help`, `-h` | אין | אין | כבוי | הדפסת טקסט העזרה ויציאה. |
| `--version` | אין | אין | כבוי | הדפסת הגרסה ויציאה. |
| `--headless` | אין | אין | כבוי | הרצה ללא חלון: בדיקה עצמית קצרה של תצוגת 3D. כאשר ניתן קובץ, ההרצה פותחת את הקובץ ומציירת אותו במקום הדוגמה; קובץ שאינו נפתח מכשיל את ההרצה. |
| `--ui` | `<name>` | אין | `egui` | בחירת הממשק. קיים רק `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` או `gl` | `CAMCRAFT_GPU_BACKEND` | אוטומטי | לנסות תחילה את המערכת הגרפית הזאת. |
| `--gpu` | חלק משם של מתאם | `CAMCRAFT_GPU` | אוטומטי | שימוש בכרטיס המסך ששמו מכיל את הטקסט הזה. |
| `--mcp-port` | מספר פורט | `CAMCRAFT_MCP_PORT` | כבוי | פתיחת שרת ה-MCP עבור סוכני AI בפורט המקומי הזה. |
| `--mcp-idle-timeout` | שניות שלמות (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | פרק הזמן ללא פעילות עבור לקוחות MCP חיים ולקוחות מאומתים של חיבור ה-UI. ‏`0` מבטל את פקיעת הזמן עקב חוסר פעילות ואת מגבלת פינוי ההפעלה. הפעלת `--mcp-port` ללא אסימון מפנה את מקומה אחרי 30 דקות (או אחרי פרק זמן זה אם הוא ארוך יותר) כאשר לקוח אחר מתחבר. לקוח בתור ששלח הודעה לפני סגירה תקינה עדיין נחשב כממתין. להודעת ה-hello של חיבור ה-UI עדיין יש מגבלת זמן של חמש שניות. |
| `--no-activate` | אין | אין | כבוי | הצגת החלון בלי להפוך אותו לחלון הקדמי. החלון שנמצא במיקוד נשאר במיקוד. |
| `--minimized` | אין | אין | כבוי | הפעלה כשהחלון ממוזער. הוא אינו לוקח את המיקוד ואינו מכסה אף חלון אחר. אפשרות זו מגדירה גם את `--no-activate`. |
| `--read-only` | אין | אין | כבוי | פתיחת קובץ הפרויקט לקריאה בלבד. Save אינו כותב על הקובץ: הוא פותח את Save As, שכותב עותק משלכם. בשורת הכותרת כתוב read-only. שינויים מותרים. קובץ מודל מיובא כרגיל. |

## משתני סביבה ללא אפשרות

| משתנה | ברירת מחדל | מה היא עושה |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | כמה פרטים נרשמים ביומן. `RUST_LOG` הוא משתנה הסביבה החלופי, למקרה שהמשתנה הזה אינו מוגדר. |
| `CAMCRAFT_CONFIG_DIR` | תיקיית הגדרות המשתמש | תיקייה עבור רשימת הקבצים האחרונים. |
| `CAMCRAFT_MACHINES` | תיקיית נתוני המשתמש | תיקייה עבור קובצי המכונות של המשתמש. |
| `CAMCRAFT_FIXTURES` | תיקיית נתוני המשתמש | תיקייה עבור ספריית מתקני הדפינה של המשתמש. |
| `CAMCRAFT_THEMES` | `assets/themes` ליד התוכנית | תיקייה שמכילה את קובצי ערכות הנושא. |

טבלת האפשרויות נמצאת ב-`crates/ui/src/cli_options.rs`. גם טקסט העזרה וגם בדיקת האפשרויות קוראים את הטבלה הזאת.

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28he%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=he&commit=485ba2026fa8702e87091060be95f53cab10e857) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28he%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=he&commit=485ba2026fa8702e87091060be95f53cab10e857).
