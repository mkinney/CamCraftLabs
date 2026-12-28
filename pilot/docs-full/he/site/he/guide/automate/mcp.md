+++
title = "סוכני AI (MCP)"
description = "הפעלת CamCraft על ידי סוכן AI: הגדרה, מצבי הרצה, כלים, ביטול ובטיחות."
weight = 2
aliases = ["guide/mcp/"]
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

CamCraft כולל שרת [Model Context Protocol](https://modelcontextprotocol.io) (MCP). סוכן AI המחובר אליו יכול לבנות עבודה באותה דרך שבה הייתם עושים זאת בחלון: לייבא מודל, להגדיר את חומר הגלם, להוסיף כלים ופעולות, ליצור מסלולי כלי, לאמת אותם, להפיק את תוכנית ה-NC באמצעות הפוסט-פרוססור, ולבטל את מה שעשה. כל שינוי שסוכן מבצע מריץ את אותה פקודה הניתנת לביטול שהחלון משתמש בה, ולכן הבדיקות והיסטוריית הביטולים מתנהגות באופן זהה.

## הפעלת השרת

השרת הוא חלק מכלי שורת הפקודה:

```
camcraft-cli mcp
```

הוא מתקשר ב-JSON-RPC 2.0 דרך הקלט והפלט הסטנדרטיים, הודעה אחת בכל שורה (תעבורת stdio של MCP), כך ששום דבר אחר לא מודפס אף פעם ל-stdout. בדרך כלל לא מריצים אותו ידנית: לקוח MCP מפעיל אותו כתהליך בן ומתקשר איתו.

### מצבי הרצה

| מצב | הפעלה | במה הסוכן שולט |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | מסמך אחד שהשרת מחזיק בזיכרון. ללא חלון. |
| **מחובר לאפליקציה הפתוחה** | מפעילים את האפליקציה עם `camcraft-ui --mcp-port <port>` (או מגדירים את `CAMCRAFT_MCP_PORT`), ואז הלקוח מריץ את `camcraft-cli mcp --connect 127.0.0.1:<port>` | המסמך בחלון הפתוח, בזמן אמת: רואים את הסוכן עובד, והצעדים שלו נרשמים בהיסטוריית הביטולים של החלון. |

המצב המחובר כבוי אלא אם מבקשים אותו. האפליקציה מאזינה רק בכתובת ה-loopback‏ (127.0.0.1), משרתת לקוח אחד בכל פעם, ומנתקת כברירת מחדל לקוח שאינו שולח שורה שלמה במשך 300 שניות. גם הפעלת `--mcp-port` פעילה מפנה את מקומה אחרי 30 דקות (או אחרי `--mcp-idle-timeout` כאשר הוא ארוך יותר) אם לקוח אחר ממתין להתחבר. לקוח בתור ששלח הודעה לפני סגירה תקינה עדיין נחשב כממתין, מפני ש-TCP אינו יכול להבחין בין סגירה תקינה לבין סגירה חלקית של צד הכתיבה (write-side half-close) שממתינה לתשובה. הפורט `0` בוחר פורט פנוי.

הגדירו `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` לקבלת פרק זמן ארוך יותר ללא פעילות. `CAMCRAFT_MCP_IDLE_TIMEOUT` מספק את אותו ערך; האפשרות בשורת הפקודה גוברת. השתמשו במספר שלם לא שלילי של שניות שנכנס במספר שלם ללא סימן של 64 סיביות. `0` מבטל את פקיעת הזמן עקב חוסר פעילות, גם אחרי אימות בחיבור ה-UI, ומבטל את פינוי ההפעלה אחרי 30 דקות. משתנה סביבה ריק גורם לשימוש בברירת המחדל. ערך לא תקין עוצר את ההפעלה עם שגיאה שנוקבת בשמה. חיבור ה-UI עדיין דורש הודעת hello תקינה בתוך חמש שניות. מגבלות השורה, הבעלות של לקוח יחיד וסגירת השרת נשארות ללא שינוי. הגדירו אפשרות זו באפליקציה, לא בגשר ה-stdio. הגשר אינו מתחבר מחדש אוטומטית כאשר האפליקציה סוגרת חיבור.

<a id="setting-up-an-mcp-client"></a>

### הגדרת לקוח MCP

השתמשו בלקוח בשרת **stdio מקומי**. הלקוח מפעיל את `camcraft-cli`; אל תזינו את כתובת ה-TCP של האפליקציה ככתובת URL של HTTP או SSE. גם המצב המחובר משתמש ב-CLI כגשר stdio.

הוראות אלה נבדקו מול קוד המקור של CamCraft שאחרי v0.26.0 ומול תיעוד הלקוחות המקושר. התפריטים בלקוחות עשויים להשתנות.

#### איתור קובץ ההפעלה המותקן

יש להשתמש בנתיב המלא, ולא בשם פקודה בלבד שתלוי במשתנה PATH של הלקוח. יש לשמור את ההתקנה בשלמותה, כולל קובצי המשאבים שלה (assets).

| מערכת הפעלה והתקנה | נתיב ה-CLI | נתיב היישום למצב מחובר |
|---|---|---|
| macOS, היישום הועבר אל `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| תוכנית ההתקנה ל-Windows, תיקיית ברירת המחדל בהתקנה למשתמש הנוכחי בלבד | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| קובץ zip נייד ל-Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB או RPM | `/usr/lib/camcraft/camcraft-cli` (עטוף גם על ידי `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (עטוף גם על ידי `/usr/bin/camcraft`) |
| Linux tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

ב-macOS, מיקום אחר של היישום משנה את תחילת הנתיב. תוכנית ההתקנה ל-Windows מתקינה כברירת מחדל למשתמש הנוכחי בלבד. במצב **all users** שלה היא מציעה במקום זאת את `%ProgramFiles%\camcraft`. אפשר לשנות כל אחת משתי התיקיות. יש להשתמש בתיקייה שבפועל, לפי היעד של קיצור הדרך. יש להרחיב את `%LOCALAPPDATA%` או את `%ProgramFiles%` לנתיב המלא לפני שמכניסים אותו לרשומה בהגדרות הלקוח; הקיצורים האלה שבטבלה אינם משתנים שכל לקוח מכיר. ארכיון נייד אפשר לחלץ לכל מקום. ב-AppImage, ב-Flatpak או ב-Snap יש להשתמש בדרך ההפעלה של אותה חבילה; אין להניח שלקובץ ההפעלה הפנימי שלה יש הנתיב של ה-tarball.

בתיקיות של Windows ושל Linux נדרשות `assets/posts` ו-`assets/machines` לצד קובץ ההפעלה. החבילה של macOS שומרת אותן תחת `Contents/Resources/assets`. קישורים סימבוליים לקובץ ההפעלה המותקן נתמכים מאז v0.25.0. **העתק** של הקובץ הבינארי לבדו אינו התקנה: הוא לא יכול למצוא את קובצי המשאבים האלה. אין להעביר אותו אל מחוץ לתיקייה שלו.

הדוגמאות שלהלן משתמשות בנתיב של macOS. לפני השימוש יש להחליף אותו בנתיב ההתקנה שלכם. ב-JSON יש להוסיף תו בריחה ללוכסנים ההפוכים של Windows, לדוגמה `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. ב-TOML, מחרוזת מילולית כגון `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` אינה צריכה לוכסנים הפוכים כפולים. אין להוסיף מירכאות של מעטפת הפקודות בתוך ערך command ב-JSON או ב-TOML.

#### בחירה בין מצב ללא ממשק למצב מחובר

| לקוח | תצורה ללא ממשק | תצורה במצב מחובר |
|---|---|---|
| Claude Code | `claude mcp add` עם הארגומנט האחרון `mcp`, כפי שמוצג להלן | אותה פקודה עם `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON של `mcpServers.camcraft`, `args: ["mcp"]` | אותה רשומה עם `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML של `[mcp_servers.camcraft]`, `args = ["mcp"]` | אותה טבלה עם `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON מסוג stdio של `mcpServers.camcraft`, `args: ["mcp"]` | אותה רשומה עם `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

למצב **מחובר**, יש להפעיל תחילה את היישום המותקן. ב-Terminal של macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

ב-Linux, יש להקיף במירכאות את הנתיב המלא של היישום המותקן באותה דרך. ב-Windows PowerShell יש להשתמש באופרטור הקריאה ובנתיב שבפועל אצלכם, לדוגמה:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

יש להשאיר את היישום הזה פתוח. יש להשתמש באותה יציאת רשת בתצורת הלקוח. יש לנתק לקוחות מחוברים אחרים: היישום משרת לקוח אחד בכל פעם. עבור יציאה `0`, יש לקרוא את היציאה שנבחרה מתוך יומן היישום ולהחליף בה את `7777` שלהלן. המצב ללא ממשק אינו זקוק ליישום, ואינו משתף את המסמך או את היסטוריית הביטולים של החלון הפתוח. כל תהליך ללא ממשק מחזיק את המסמך שלו בזיכרון. אם רוצים ששינויים מאוחרים יותר יישארו גם אחרי שהתהליך מסתיים, יש לשמור את הפרויקט במפורש לפני סיומו.

#### Claude Code

יש להריץ **אחת** מהפקודות האלה במעטפת הפקודות. האפשרויות שלפני `--` שייכות ל-Claude Code; הפקודה והארגומנטים שאחריו שייכים ל-CamCraft. היקף user שומר את הרשומה ב-`~/.claude.json`, לכל הפרויקטים.

ללא ממשק:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

מחובר:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

ב-Windows, יש להשתמש באותה פקודה עם נתיב Windows לקובץ ההפעלה, מוקף במירכאות. אין להוסיף `&` לפני הנתיב הזה: Claude Code, ולא PowerShell, מפעיל אותו. כדי להחליף מצב, יש להסיר את הרשומה הישנה באמצעות `claude mcp remove --scope user camcraft`, ואז להוסיף את הצורה האחרת. יש להתחיל הפעלה חדשה של Claude Code. יש להשתמש ב-`claude mcp get camcraft` או ב-`/mcp` כדי לבדוק את מצב החיבור ואת הרשאות הכלים. ראו את [מדריך העזר של MCP ב-Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

יש לפתוח את **Settings > Developer > Edit Config**. יש למזג את הרשומה `camcraft` לתוך האובייקט הקיים `mcpServers`; יש להשאיר את השרתים האחרים שלכם.

| מערכת הפעלה | קובץ תצורה |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

ללא ממשק:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

מחובר, לאחר שהיישום הופעל והוא מאזין:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

יש לשמור, לצאת לגמרי מ-Claude Desktop, ואז לפתוח אותו מחדש. יש לבדוק ב-**Connectors** שהכלים של CamCraft מופיעים. CamCraft עצמו אינו זקוק לעטיפה של Node.js או של `npx`. ראו את [מדריך ההגדרה של שרת מקומי](https://modelcontextprotocol.io/docs/develop/connect-local-servers) הרשמי.

#### Codex

יש למזג טבלה **אחת** לתוך `~/.codex/config.toml` (או לתוך קובץ התצורה תחת `CODEX_HOME` מותאם אישית שלכם). אין להצהיר על אותה טבלה פעמיים. גם הקובץ `.codex/config.toml` של פרויקט מהימן יכול להכיל את הרשומה הזו.

ללא ממשק:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

מחובר:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

יש להתחיל הפעלה חדשה של Codex. `codex mcp list` מציג את השרתים הרשומים; יש להשתמש ב-`/mcp` בלקוח המסוף כדי לבדוק את הכלים הזמינים. ראו את [מדריך העזר של MCP ב-Codex](https://developers.openai.com/codex/mcp).

#### Cursor

יש להשתמש ב-`.cursor/mcp.json` בתוך הפרויקט, או ב-`~/.cursor/mcp.json` עבור כל הפרויקטים במחשב הזה. יש למזג את השרת לתוך האובייקט הקיים. אלה הגדרות מקומיות של העורך ושל ה-CLI, ולא הגדרה של Cloud Agent המתארח בענן.

ללא ממשק:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

מחובר:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

יש לשמור את הקובץ. יש לבדוק את השרת בהגדרות ה-MCP של Cursor, להפעיל אותו ולחבר אותו מחדש במידת הצורך. בזמן הבדיקה הראשונה יש להשאיר את אישור הכלים מופעל. ראו את [מדריך העזר של MCP ב-Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### אבחון בעיות חיבור

| תסמין | בדיקה ופעולה |
|---|---|
| קובץ ההפעלה לא נמצא, `ENOENT`, או שהתהליך לא מצליח לעלות | יש לבדוק את הנתיב המלא מתוך הסביבה של הלקוח. יש להשאיר רווחים בתוך מחרוזת פקודה אחת. ב-Windows יש להשתמש ב-`camcraft-cli.exe`. משתנה PATH של מסוף יכול להיות שונה מה-PATH של לקוח שולחני. |
| `no posts folder found` או `no machines folder found` | יש לשחזר את החבילה המלאה. יש להשתמש בקובץ ההפעלה המותקן שלה או בקישור סימבולי, ולא בקובץ בינארי שהועתק. רשימת כלים תקינה לבדה אינה מוכיחה שקובצי המשאבים של הפוסט-פרוססור קיימים. |
| `camcraft-cli: mcp --connect ...` מדווח שהחיבור נדחה | יש להפעיל תחילה את היישום עם `--mcp-port 7777`. יציאת הרשת חייבת להתאים. אין להגדיר HTTP/SSE. |
| לקוח מחובר ממתין או מתנתק | יש לנתק את הלקוח האחר. יש להתחבר מחדש לאחר פסק הזמן של חמש דקות ללא פעילות. יש לבדוק את יומן היישום ואת יומן ה-MCP של הלקוח. |
| אין כלים לאחר עריכת התצורה | יש לבדוק את תחביר ה-JSON/TOML, להפעיל מחדש את הלקוח או לחבר אותו מחדש, ולבדוק את מצב השרת וההרשאות שלו. |
| כלי מסרב לקבל נתיב קובץ | יש לקרוא את הסיבה שההודעה מציינת. יש להשתמש בנתיב מוחלט במחשב שמריץ את השרת. יש לבדוק את הרשאות הגישה ואת ההגבלות של הכלי. בחיבור חי, `open_project` ו-`new_document` מסרבים להחליף את המסמך הפתוח; יש להשתמש ב-File > Open או ב-File > New ביישום. אין להחליש סירוב כדי שבדיקה תעבור. |

## מה סוכן יכול לעשות

הסדר הרגיל הוא `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. התשובה של השרת להודעה הראשונה של הלקוח אומרת זאת, ו-`get_job` מחזיר את המסמך כולו בכל עת. רשימת הכלים העדכנית והמחייבת היא מה שמחזירה הקריאה `tools/list` של הלקוח; הקבוצות שלהלן הן הכלים שב-`main` הנוכחי.

| תחום | כלים |
|---|---|
| מסמך והיסטוריה | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| עזרה | `list_tips` |
| מודלים, קבוצות מודלים וגאומטריות משותפות | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| פרופילים מ-DXF ומ-SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| טקסט לחריטה | `insert_text` |
| פעולות מהירות (צורות לפי מידות) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| טקסט בגופן קו מתאר (צורות סגורות) | `insert_outline_text` |
| העמדות ונקודות אפס | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| מתקני דפינה ואמצעי דפינה | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| כלים ומחזיקי כלי | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| חומרים ופרמטרי חיתוך | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| דף כיוון למכונה | `export_setup_sheet_pdf` |
| עבודת סימולציה | `export_sim_job` |
| גופי כלי ומספרי כלי | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| רכיבים ומכלולים של כלי | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| פעולות | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| תיקיות מערך | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| מערכי קדחים ממספרים (ללא מודל) | `add_hole_pattern` |
| קינון על לוח (פריסה ללא שמירת מצב) | `nest_sheet` |
| הוספה או הוצאה של קדח נבחר אחד מרשימת קדחים | `add_picked_hole`, `remove_picked_hole` |
| המישור הנטוי (3+2) של פעולה מישורית, מתוך פאה שטוחה אחת שנבחרה | `set_tilt_from_face` |
| בחירת גאומטריה | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| יצירה, אימות ועיבוד בפוסט-פרוססור | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| בדיקה נומינלית של Agie | `create_agie_inspection`, `export_agie_inspection` |
| ייבוא מדידות גשוש | `import_probe_results` |

הכלים של כרטיסיות המסמכים פועלים רק בחלון חי מחובר. `list_documents` מחזיר מזהים קבועים ומזהה את הכרטיסייה הפעילה. `activate_document` ו-`close_document` מסרבים לפעול בזמן שפוסט-פרוססור רץ או נעצר. כלי MCP אחרים פועלים על הכרטיסייה הפעילה; החלפות כרטיסייה בממשק הגרפי אינן מדווחות לסוכן. עבודה שהושהתה ממתינה עד שהכרטיסייה שלה חוזרת להיות פעילה.

גאומטריה משותפת היא רשימת בחירות בעלת שם, שפעולות יוכלו לשתף; פעולות עדיין לא יכולות להתקשר אליה. `create_shared_geometry` מקבל `picks` (מזהי `list_features` על מודלים של חלקים או על פרופילי DXF; כפילויות מדויקות מושמטות) ותווית לא חובה, ונותן לגאומטריה מפתח `GeometryN` קבוע. הכלים לשינוי שם ולמחיקה מקבלים את המפתח או את התווית. שינוי שם שומר על המפתח ועל הבחירות; מחיקה אינה נוגעת באף מודל, וביטול מחזיר את הבחירות שלה. כל שינוי הוא צעד ביטול אחד, ובחירה שגויה, תווית ריקה או תפוסה, או שם לא מוכר, נדחים בהודעה שמציינת את הפריט בשמו, ללא שום שינוי. `list_shared_geometries` הוא לקריאה בלבד. הגאומטריות המשותפות נשמרות בקובץ הפרויקט; פרויקט שמכיל גאומטריה כזו אי אפשר לפתוח בגרסה ישנה יותר.

`list_tips` מחזיר את טיפי העזרה כנתונים. הוא לקריאה בלבד, ואינו משנה את המסמך או את היסטוריית הביטולים. אותם ארבעה טיפים נמצאים ב-**Help > Tips** בחלון, ודף הפתיחה יכול להציג טיפ אחד מתחת לפעולות הרגילות. הטיפ בדף הפתיחה מוסתר בזמן שרצים יצירה, ייבוא, עבודת AI או חישוב מוקדם של חומר הגלם. **Don't show again** נשמר בהעדפות האישיות של המשתמש, ו-**Help > Tips** נשאר זמין ויכול להחזיר את הטיפ לדף הפתיחה. **Show me** פותח את דף המדריך של טיפ.

`finish_setup_guide` יוצר העמדה חדשה בקריאה אחת. הפרמטר הלא חובה `builtin` או `path` נותן להעמדה מכונה משלה, והפרמטר הלא חובה `post` (שם של פוסט-פרוססור מובנה מתוך `list_posts`) נותן לה פוסט-פרוססור משלה; כאשר `post` מושמט, ההעמדה משתמשת בפוסט-פרוססור של המסמך. קריאה שקובעת פוסט-פרוססור מבקשת אישור תחילה, כמו כל שינוי של הפוסט-פרוססור.

`list_operation_types` מחזיר את הפרמטרים של כל סוג פעולה, את טיפוסיהם ואת ברירות המחדל שלהם; `list_tool_catalog` ו-`list_holder_library` מחזירים את הכלים ואת מחזיקי הכלי המובנים שסוכן יכול להוסיף. `list_tool_catalog` מקבל מסנן: `kind` (לדוגמה `"drill"`), טווח `min_diameter` / `max_diameter` ב-mm, `query` (טקסט בתוך השם) ו-`compact: true` לשורות קצרות. הקטלוג המלא ארוך מדי למגבלת אורך התשובה של חלונית הצ'אט של ה-AI.

`import_model` עונה עם `source`, שהוא ה-`path` וה-`sha256` של הקובץ שהמודל מקושר אליו, הן בייבוא ראשון והן בעדכון. הוא מקבל קובצי SolidCraft מסוג `.sc` ו-`.solidcraft`. עדכון מחזיר גם `changes`, הופך את הפעולות של המודל ללא עדכניות, ואינו יוצר מסלולי כלי ואינו מריץ פוסט-פרוססור. `set_model_link` שייך לערכת כלי הליבה שחלונית AI Chat שולחת למודל מקומי.

`turn_part` מסובב את החלקים של העמדה כמו שורות הסיבוב בדף Setups. `deg` הוא שלוש זוויות סביב X, Y ו-Z: החלקים מסתובבים **אל** הזוויות האלה ביחס למצבם כפי שמודלו, או, עם `by: true`, **ב**-זוויות האלה ביחס למקום שבו הם נמצאים כעת. `pivot` משאיר את נקודת החלק שעל ראשית ה-WCS במקומה (`wcs_origin`, ברירת המחדל), או משאיר את מרכז התיבה התוחמת של החלקים במקומו (`part_centre`). `setup` נוקב בשם ההעמדה; בלעדיו נעשה שימוש בהעמדה הפעילה. קריאה היא צעד ביטול אחד. הקריאה נדחית, וההודעה מציינת בשמו את הגורם, במקרים של העמדה לא מוכרת, `deg` שאינו שלושה מספרים, pivot אחר, העמדה ללא חלק, וסיבוב שאינו משנה דבר.

`add_operation` ו-`edit_operation` מקבלים את `rest.source` עם כל אחת משתי המילים ש-`list_operation_types` מפרט, `entered_tool` או `previous_operations`. מפתח שאינו קיים בקבוצת rest, כגון `rest.previous_tool`, עדיין נדחה, וההודעה מציינת את שמו.

בפעולת `Drill`, `top_z` הוא מישור R של מחזורי הקידוח (המקום שבו התנועה המהירה נעצרת ותנועת הקידמה מתחילה, ולא פתח הקדח). בפעולת `Drill` חדשה, ברירת המחדל של `top_z` היא 2 mm מעל החלק העליון של המודל (או 2 mm מעל החלק העליון של חומר הגלם עבור `add_hole_pattern`). קביעת `top_z` על החלק העליון של קדח עדיין מייצרת מסלול כלי ומפיקה פלט פוסט, עם ההערה `R plane on hole top:`.

בפעולת `Contour`, `add_operation` ו-`edit_operation` מקבלים את הפרמטרים האופציונליים `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, ברירות מחדל `0.25`, `1`, `0`) ו-`finish_feed` (ערך חיובי ב-mm/min). העברת `"finish": {}` מפעילה את רצף עיבוד הגמר עם ברירות המחדל שלו, `"finish": null` מסירה אותו, `"finish_feed": null` מבטלת את עקיפת הקידמה כך שמעברי עיבוד הגמר ומעברי הגמר החוזרים באותו עומק יורשים את `feed`, והשמטה של אחד משני המפתחות שומרת על ערכו הנוכחי.

`add_accessory` מקבל `preset` עבור לסת רכה, אחת מתשע המידות הסטנדרטיות (ראו [אמצעי דפינה](@/guide/set-up/workholding.md)). `add_accessory` ו-`set_accessory` מקבלים `bolt_centres`, `screw` ו-`material` עבור לסת רכה; `null` מוחק את מרכזי הברגים או את הבורג. preset לא מוכר, `preset` בסוג אביזר אחר וחומר לא מוכר נדחים, וההודעה מציינת את שמם.

### מדריך עזר לכלים והנחיה (prompt) למודל מקומי

`camcraft-cli mcp reference` מדפיס טבלת Markdown של כל הכלים, עם הארגומנטים שלהם והתיאור המלא שלהם. הוא קורא את אותה טבלה כמו `tools/list`, כך שהוא לעולם אינו מיושן. `camcraft-cli mcp prompt` מדפיס הנחיה (prompt) תמציתית למודל מקומי (למשל דרך Ollama, LM Studio או `llama-server`): כללי העבודה, ואז שורה אחת לכל כלי. ה-preset בשם Local Prompt-JSON בחלונית AI Chat שולח את אותם כללים.

### יישור ונקודות אפס

`align_part_cylinder` מקבל `pick` של דופן גלילית מתוך `list_features`. בחרו `target: "x"`, `"y"` או `"z"` (ברירת המחדל Z). הפרמטר האופציונלי `flip` הופך את כיוון הציר; `angle_deg` מסובב את החלק המיושר סביבו. פעולה זו משנה את יישור החלק, ולא את ה-WCS.

`place_setup_origin` שומר על הסיבוב של ה-WCS. הגדירו את `source` ל-`model_box` או ל-`stock_box`, עם `point: "corner"` או `"centre"`. השתמשו ב-`source: "vertex"` עם `pick` של קודקוד כדי למקם אותה על פיצ'ר. שני הכלים מקבלים `setup` לפי שם; אם משמיטים אותו, נעשה שימוש בהעמדה הפעילה. כל שינוי הוא צעד ביטול אחד.

### אפשרויות פוסט

`get_post_options {}` קורא את אפשרויות המסמך. העבירו `setup` כדי לקרוא את האפשרויות בפועל של העמדה לפי שמה ואת המצב `follows_document`. `set_post_options` משתמש באותו יעד מפורש: ללא `setup` הוא משנה את המסמך, גם כאשר העמדה אחרת פעילה. שדות שהושמטו שומרים על ערכיהם הנוכחיים.

לדוגמה, `set_post_options {"setup":"Finish","per_op":true}` נותן להעמדה Finish אפשרויות משלה. `set_post_options {"setup":"Finish","follow":true}` מחזיר אותה למצב שבו היא עוקבת אחר המסמך. אין לשלב את `follow: true` עם שדות אפשרויות. האפשרויות כוללות את `skip_stops`, `per_op`, `threading` (`g32` או `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` ו-`explain`. קראו את `tools/list` כדי לראות את הערכים המותרים.

`detect_holes` מדווח בשדה `skipped` על קדחים שהוא אינו יוצר: קראו אותו לפני שאתם מניחים שכל קדח הפך לפעולה. פעולת קדח (Bore) שנדחתה אינה מוחלפת בשקט בפעולת קידוח (Drill). עם `model`, לכל קדח יש `floor`: `through`, `confirmed` או `unresolved` (יציאה לאוויר, לא תחתית).

### סימולציית NC חיצונית

`simulate_gcode` זמין דרך MCP ללא ממשק גרפי (headless) על stdio מקומי. ספקו קובץ רגיל, מקומי ומהימן, בקידוד UTF-8, הנמצא תחת תיקיית העבודה של השרת. בדיקת הנתיב היא מוסכמה עבור קלטים מהימנים. רשומה בתיקייה יכולה להשתנות בין הבדיקה לבין פתיחת הקובץ. הקבצים מוגבלים לגודל של 16 MiB ולתקציב מנתח של 100,000 תנועות. מחזורים קבועים (canned cycles) נספרים לפי הפריסה המשוערת שלהם לפני שהם רצים. העבירו את `path` ואת `initial_position_mm` בפועל בתור `[X, Y, Z]` במערכת העבודה של התנועה הראשונה. השתמשו ב-`tool_map` כדי לקשור מספר כלי בתוכנית לכלי במסמך, למשל `{"7":"EM-0400-2FL"}`. מספרי T אחרים משתמשים במספרי הכלים של המסמך. ספקו `setup` כדי לבחור העמדה לפי שמה, או השמיטו אותו כדי להשתמש בהעמדה הפעילה. ברירת המחדל של `dialect` היא `rs274`. ראו ב-`tools/list` את ניבי קוד G ISO לכרסום הנתמכים. PICOMAX Klartext אינו בתחום של כלי זה.

התגובה כוללת את כמות המקטעים וכמות התנועות, את חומר הגלם הדגום ואת הסטייה כאשר להעמדה יש יעד. לממצאים מצורפים מספרי שורות המקור כאשר הם זמינים. בעיות והערות ברמת התוכנית כולה מתארות בדיקות שאין להן שורת מקור או שלא ניתן היה לבצע. מתקני דפינה נבדקים לפי הרשתות הסגורות שלהם, כמו ב-`verify`, ולכן כלי יכול לעבור דרך המרווח במלחציים. מתקן דפינה ללא רשת סגורה נבדק לפי התיבה התוחמת שלו. הדוח אינו משנה את המסמך ואת הפעולות שנוצרו בו.

### סקריפטים של פוסט

`list_posts {}` מפרט את הפוסטים המובנים ואת קובצי `.cps` של המשתמש. כל שורה מציגה את סוגי המכונות הנתמכים, יחידות התוכנית, סיומת הקובץ והאפשרויות המוצהרות. `select_post {"post":"Haas"}` בוחר את הפוסט של המסמך בצעד ביטול אחד. העבירו נתיב `.cps` עבור סקריפט מותאם אישית, או `null` עבור ברירת המחדל.

`preview_post` מריץ סקריפט ומחזיר את טקסט התוכנית בלי לכתוב קובץ. העבירו `source` או `path`, וגם `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). השמיטו את `sample` כדי להשתמש בפעולות של המסמך ובמכונות המורכבות עליהן. העבירו `machine` עבור sample בלבד. שגיאת סקריפט מחזירה `ok: false` ואת שורת השגיאה, בספירה שמתחילה מאחת. `findings` נותן את האזהרות במבנה של הממצאים של `verify`.

כאשר שער התוכנית או אזהרה דוחים את `post` או את `preview_post`, התשובה שומרת את הטקסט שלה ומוסיפה תוכן מובנה: `reason` (אותו טקסט) ו-`findings`, במבנה של הממצאים של `verify`. `post` שנכתב מפרט את האזהרות שלו ב-`findings`.

`save_post_script {"file":"my-post","source":"..."}` שומר תחת `CAMCRAFT_POSTS`, או תחת `camcraft/posts` בתיקיית נתוני המשתמש. ציינו שם קובץ פשוט. השתמשו ב-`"overwrite": true` כדי להחליף קובץ קיים. היישום הפעיל מבקש אישור לפני שמירה או בחירה של פוסט. הפעילו את השרת ללא ממשק גרפי (`camcraft-cli mcp`) עם `--allow-post-save` כדי לאפשר שמירה.

`get_readback {}` מריץ את הפוסט המורכב במסמך בלי לכתוב קובץ. הוא יכול לבדוק תוכנית אחת מהפוסט המובנה Heidenhain Klartext במערכת צירים נתמכת. הדוח המייעץ מציג את `verdict`, `blocks_post`, `findings` ואת מספר הממצאים שהושמטו (`more`). כל ממצא מציג כלל, חומרה, שורת תוכנית או `null`, והודעה. עבור פלט שאינו נתמך, ה-verdict הוא `not-checked` והדוח מציין את הסיבה. אם הפוסט דוחה את התוכנית, הכלי מחזיר את הדחייה הזו. התגובה של `post` כוללת דוח `readback` עבור התוכנית שהוא כתב, גם כאשר נעשה שימוש בעקיפת פוסט.

<a id="agie-nominal-inspection"></a>

### בדיקה נומינלית של Agie

הרכיבו את תבנית Classic 2S על ההעמדה הפעילה. הניחו DXF על החלק העליון של תיבת ייחוס בגובה 10 mm וקבעו את ראשית Z של העבודה בחלק העליון שלה. השתמשו ב-`list_features` כדי לזהות את השרשרת הסגורה. העבירו ל-`create_agie_inspection` את ה-ID שלה, את שם השרטוט, את שם הפעולה, כלי חוט בקוטר 0.25 mm ואת מרכז הקדח בקוטר 3 mm. קואורדינטות ההתחלה הן XY במערכת העולם, במילימטרים. לפעולה אין סט הגדרות גנרטור לעיבוד (machining condition), וניתן לשמור אותה ולפתוח אותה מחדש.

קראו ל-`export_agie_inspection` עם שם הפעולה השמורה ותיקייה חדשה. החלק האחרון של שם התיקייה מספק את שם הבסיס של קובצי ה-DOS באותיות גדולות. הפקודה המקבילה ב-CLI היא `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. טופס היצירה ביישום שולחן העבודה נמצא תחת **Setup → Post → Agie nominal inspection**. בחרו את הפעולה השמורה כדי להשתמש ב-**Export Agie inspection setup**.

ייבאו את גאומטריית ה-ISO, ובזמן ייבוא הסקריפט שמרו את ה-SBR שלה לצד ה-SBL. צרו פריט חדש וודאו שיש בו אפס צעדי עבודה. לפריט במערכת Agie עצמה (native piece) יש אורך ורוחב אפס, מכיוון שמידות XY הפיזיות של חומר הגלם אינן ידועות. המתאר משתמש בנקודת הייחוס של העבודה בפרויקט. מידת Z הפיזית של חומר הגלם וטווח התנועה ללא גבולות מכונה מוצהרים נותרים ללא אימות. העבודה בוחרת את ברירת המחדל של הבקר לתנועת lead ניצבת. הדפינה, מסלולי הכלי בפועל בכניסה וביציאה, והגדרות האירוזיה האפקטיביות נותרים ללא אימות.

ב-Classic 2S במצב לא מקוון, הבדיקה הפורמלית של העבודה מדווחת על טכנולוגיה לא מוגדרת (`Technologie: te definiëren`). בדיקת הפריט כולו מדווחת גם שהמידות שלו קטנות מדי (`Dimensions X, Y, Z: Waarde te laag`), מכיוון שפריט הבדיקה רושם אפס עבור האורך והרוחב הלא ידועים שלו.

### עבודת סימולציה

`export_sim_job` כותב את עבודת הסימולציה (sim job) של העמדה אחת אל `directory` חדשה או ריקה; `setup` נדרש כאשר בפרויקט יש יותר מהעמדה אחת. זהו אותו ייצוא כמו [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), שם מפורטים הקבצים והמקרים של דחייה. הוא אינו משנה אף מסמך.

### ספריות כלים וטבלאות כלים של מכונה

`import_tool_library` ו-`export_tool_library` מקבלים קובצי `.camtools` מקוריים, וכן טבלאות כלים `.csv` של Tormach PathPilot וספריות `.TCM` של Hurco WinMax. אפשר להעביר את הפרמטרים האופציונליים `format` (`"auto"`, `"camtools"`, `"pathpilot"` או `"hurco"`) ו-`units` (`"mm"` או `"inch"`, כאשר ברירת המחדל עבור טבלאות בקר היא יחידות המסמך). ייצוא Hurco `.TCM` דוחה כלי שמחזיק הכלי שלו אינו מציין אורך מקו הייחוס של הכוש (gauge length) (פרופיל משורטט, גוף מיובא, מערום רכיבים): ייצאו כלי כזה אל `.camtools`. ראו [כלים וספריות כלים](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) למיפוי השדות ולמקרים של דחייה.

### רכיבים ומכלולים של כלי

אפשר לבנות כלי עם להבים מתחלפים מרכיבים: מחזיק כלי או מתאם, גוף חותך עם מושבים ללהבים, ולהב מתחלף (insert). `list_tool_components` מציג את הרכיבים המובנים, את ספריית הרכיבים שלכם ואת הרכיבים שבמסמך. עם `compatible_with` הוא משאיר רק את הרכיבים שמתאימים לרכיב נתון, למשל את הגופים החותכים שמקבלים להב מתחלף מסוים. `set_tool_assembly` מרכיב רכיבים מהמסמך זה על גבי זה בכלי, והקוטר, רדיוס הפינה וגוף מחזיק הכלי של הכלי נקבעים לפי ההרכב. `get_tool_assembly` קורא בחזרה את ההרכב. `upsert_tool_component` עורך רכיב משותף, וכל כלי שבנוי ממנו משתנה באותו צעד ביטול. `set_tool_component_mesh` נותן לרכיב את הגוף שלו מקובץ STEP, STL או OBJ, והגוף ממוקם לפי מערכת הצירים של ההרכבה שלו, כגוף לכוש או כגוף למחרטה. `edit_user_holder` עורך מחזיק כלי לפי צורתו (קונוס, סוג הידוק, קדח, אורך מקו הייחוס, קצה קדמי והקוטר הגדול ביותר), כמו טופס מחזיק הכלי, בצעד ביטול אחד. `sync_tool_component` מכניס למסמך את העותק של רכיב מהספרייה. `save_library_component` ו-`delete_library_component` משנים את קובץ ספריית הרכיבים שלכם. אלה עריכות של קובץ, ואין להן ביטול. רכיבים מובנים הם לקריאה בלבד.

### יצירה ברקע וביטולה

במצב **Headless** (`camcraft-cli mcp`), `generate` רץ על תהליכון עבודה ברקע (ב-`generate {}` ללא שם, פעולה אחת בכל פעם לפי סדר התוכנית, תוך דילוג על פעולות שכבר מעודכנות או שהוסרו לפני שהגיע תורן). המצב המחובר (`--connect`) נשאר סינכרוני.

פעולה שנדחתה אינה עוצרת `generate` ללא שם: כל פעולה שאחריה עדיין נוצרת, וכל יצירה היא צעד אמיתי שאפשר לבטל, כמו ביישום. הקריאה עונה אז בשגיאה שמציינת את שמה של כל פעולה שנדחתה, שורה אחת לכל פעולה לפי סדר התוכנית, ושורה אחרונה `generated: A, B` עם הפעולות שכן נוצרו. `generate` עם שמות יוצר מחדש את הפעולות ששמותיהן צוינו, בכל מצב שבו הן נמצאות. `cam.generate()` בסקריפט פועל באותה דרך. כדי לבנות מחדש את כל הפעולות, מעודכנות או לא, ראו [יצירה מחדש של הכול](@/guide/automate/mcp-regenerate-all.md).

בזמן שתהליך עובד של `generate` במצב headless רץ:

- קריאות אחרות נענות מיד על תהליכון ההפעלה, ולכן תשובות JSON-RPC יכולות להגיע שלא לפי סדר הבקשות (ההתאמה היא לפי `id`).
- `get_job` קורא מיד את המסמך החי ומדווח על המצב הנוכחי של הפעולה (`"never"` או `"stale"`) עד שהתהליך העובד מסיים ומציב את מסלול הכלי (`"ok"`).
- `save_project` עונה מיד וכותב את המסמך כפי שהוא כרגע, ללא מסלול הכלי שטרם הוצב (הכללים הרגילים של קריאה בלבד ושל קובץ לא עדכני ב-`overwrite` עדיין חלים).
- `generate` שני נדחה בזמן שתהליך עובד פעיל, כולל בזמן שתהליך עובד שבוטל עדיין בתהליך עצירה (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` ו-`new_document` נדחים בזמן שתהליך עובד רץ (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- מותר לערוך את פעולת היעד או לבטל שינויים בה בזמן שהתהליך העובד שלה רץ, אבל כשהתהליך העובד מסיים, CamCraft בודק שהפעולה ומסלול הכלי השמור במטמון עדיין תואמים את מה שהוכן להרצה; אם הם השתנו, התוצאה נזרקת ו-`generate` עונה בשגיאה (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- מחיקת פעולת היעד בזמן שהתהליך העובד שלה רץ (`delete_operation`, `undo` של הוספתה, או שינוי שם) עוצרת את היצירה. הקריאה שהסירה אותה נענית ראשונה. אחר כך `generate` עונה מיד בשגיאה (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), עם שורה `not generated: A, B` עבור הפעולות שבתור שהוא משאיר. התהליך העובד מבוטל כמתואר להלן ומפנה את המשבצת שלו כשהוא מגיע לנקודת הביטול הבאה שלו.
- שליחת הודעת JSON-RPC מסוג `notifications/cancelled` עם `{ "requestId": <id> }` מבטלת `generate` תואם במצב headless: הפעולות שנותרו בתור מוסרות, לא נשלחת תשובה להודעה או למזהה הבקשה שבוטלה, וכל תוצאה שבדרך נזרקת בלי לגעת במסמך או בהיסטוריית הביטול. מחוללים שתומכים בכך בודקים אם התבקש ביטול, בשיתוף פעולה, כדי לעצור מוקדם ולפנות את המשבצת של התהליך העובד: מדרג הגבהים של 3D Pocket וטבעות מסלולי הכלי בגובה Z קבוע (waterline) בכל מפלס Z, משפחת המעברים המקבילים הלוך ושוב (Parallel, Scallop, Blend ו-Swarf) בקו הבא שלה, ה-loft של Morph במפלס הבא שלו, מעברי Pencil ו-Corner בקצה (edge) או ברצף הבא שלהם, בדיקת הקנה ומחזיק הכלי של המאמת בכל גובה חיתוך, ונקודות הגבול של משימת יצירה, בתחילתה ואחרי שלב שארית החומר. מחולל שבוטל אינו מחזיר מסלול כלי. מעברים אחרים מסיימים את השלב הנוכחי שלהם לפני שהם מפנים את המשבצת, ולכן `generate` שני יכול להידחות למשך זמן מה. בסוף הקלט (EOF) בקלט התקני, השרת מחכה שתהליך עובד פעיל שלא בוטל יסיים ויכתוב את תשובתו לפני שהשרת יוצא.

### קינון על גיליונות

`nest_sheet` מסדר חלקים דו-ממדיים (2D) על גיליונות מלבניים ועונה עם הפריסה כהצעה ללא שמירת מצב: המיקומים בכל גיליון, הכמויות ושיעור הניצול, והחלקים שלא מוקמו עם הסיבה שנתן הפותר. כל מיקום מציין את `tx`, `ty`, `angle_deg` ו-`mirrored`. החילו אותם בסדר הזה: שיקוף ב-X (`x` אל `-x`) כאשר `mirrored` מוגדר, אחר כך סיבוב נגד כיוון השעון סביב הראשית של קואורדינטות החלק בזווית `angle_deg`, ואחר כך הזזה ב-`tx` וב-`ty`. עבור חלק משוקף בזווית של 90 או 270 מעלות, סדר אחר נותן מיקום שונה.

## הפעלה לדוגמה

כל קריאה היא `tools/call`; התשובות שלהלן מקוצרות.

1. `import_model { "path": "bracket.step" }` - המודל מתווסף למסמך.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - חומר גלם עבור ההעמדה הפעילה. תיבה או גליל שומרים על המקום של חומר הגלם מסוג תיבה או גליל שבהעמדה (למשל אחרי `fit_stock`); תנו `origin` ([x, y, z], mm) כדי למקם אותו. העמדה שעדיין אין בה חומר גלם, או שיש בה חומר גלם ממודל, מתחילה בראשית. חומר גלם ממודל יושב על המודל שלו ודוחה `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - הכלי מצטרף למסמך.
4. `list_operation_types {}`, ואחר כך `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - פעולה שמאותחלת עם ערכי ברירת המחדל של הסוג. מסלול הכלי שלה עדיין לא נוצר.
5. `generate {}` - מסלולי כלי לכל פעולה שאינה מעודכנת.
6. `verify {}` - ממצאים לכל פעולה ושער הפוסט-פרוססור ברמת התוכנית; `"ok"` הוא true רק כאשר פוסט היה נכתב.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - שמות הקבצים שנכתבו, או סיבות הדחייה.
8. `undo {}` - מבטל את השינוי האחרון אם התוצאה אינה מה שרציתם.

## חלונית AI Chat

בחלון יש חלונית עגינה לשיחה עם מודל AI בלי לצאת מהיישום. פתחו אותה מתוך **View > Panels > AI Chat**; היא נפתחת לצד Properties. היא קוראת לאותם כלי MCP כמו סוכן חיצוני, כך שכל עריכה היא פקודה שאפשר לבטל, עם אותן בדיקות.

מה החלונית מציעה:

- **Provider** ו-**Model**. הספקים הם Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON ו-Local Q&A (Read-Only). **Choose model** מציג את המודלים של הספק. השורות שמתחתיו מציינות היכן הספק רץ ומה המודל יכול לעשות.
- **Offline only** דוחה כל הגדרה מוכנה של ענן לפני שמשהו נשלח.
- **Attach selection** שולח את הבחירה הנוכחית שלכם עם ההנחיה. הוא כבוי עד שתסמנו אותו. **Attach screenshot** מושבת: בחלונית כתוב שלכידת צילום מסך של אזור התצוגה אינה זמינה.
- תיבת **Prompt** עם **Send** ו-**Cancel**. כל כלי שהמודל קורא לו מוצג ככרטיס עם המצב שלו.
- מודל עם כלים מפעיל את רובם ישירות, אבל מבקש קודם אישור לכלי שמבצע פוסט, מוחק משהו (כל כלי `delete_`), מחליף את המסמך, קורא או כותב קובץ (כל קריאה עם `path` או `output`), או משנה את המכונה, את הפוסט-פרוססור, את השולחן הסיבובי המוטה הנתמך משני צדדיו (trunnion), את עבודת הגיליון, את מצב החלק-בכוש או את דירוג אמצעי הדפינה. דוגמאות: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** ו-**load_machine**. מודל מקומי ללא כלים, ו-**Local Prompt-JSON**, מבקשים אישור לפני כל כלי שמשנה את המסמך. **Local Q&A (Read-Only)** אינו מפעיל כלים ומציג באנר. בקשת אישור מציגה **Confirmation required**, את הכלי ואת הארגומנטים שלו, עם **Allow** ו-**Deny**. דחייה מודיעה למודל שהמשתמש סירב.
- **Undo Turn** מבטל את כל השינויים של תור אחד בשיחה בלחיצה אחת. הוא מושבת, ודוחה את הביטול, אחרי שביצעתם ידנית עריכה מאוחרת יותר.

החלונית המקורית של יישום שולחן העבודה מתחברת לספקי הענן ול-Ollama מקומי. המפתחות נלקחים קודם ממשתני סביבה, או ממחזיק המפתחות של מערכת ההפעלה דרך **Set API key...** שבחלונית. כל ההגדרות המוכנות המקומיות בחלונית משתמשות ב-Ollama, ואין בחלונית שדה לכתובת נקודת קצה. ראו [שימוש ב-AI עם CamCraft](@/guide/automate/ai.md) להגדרת ספקים, לקוחות חיצוניים, המגבלות הנוכחיות וארבע משימות CAM עם פתרון מלא.

## ביטול וביצוע מחדש

כל כלי שמשנה משהו הוא צעד ביטול אחד, ו-`undo` / `redo` עוברים על אותה היסטוריה כמו Ctrl+Z / Ctrl+Y. במצב המחובר זו ההיסטוריה של החלון הפתוח, כך שאפשר לבטל ידנית צעד של סוכן, והסוכן יכול לבטל צעד שלכם.

## דחיות

כלי שאינו יכול לעשות את מה שהתבקש עונה בשגיאה שמציינת את שם הכלי ואת הסיבה, למשל `edit_operation: ...`, והמסמך נשאר ללא שינוי. ארגומנט שהכלי אינו מכיר נדחה ואינו מתעלמים ממנו, כך ששגיאת הקלדה לעולם אינה נקראת כ-"done". חלות אותן סיבות שהחלון נותן: ראו [קריאת הודעת דחייה](@/guide/reference/refusals.md). תקלה פנימית בלתי צפויה נתפסת ומדווחת כדחייה; היא אינה מסיימת את ההפעלה.

`save_project` על הקובץ שנפתח או נשמר לאחרונה נדחה כאשר הקובץ שבדיסק השתנה אחרי שההפעלה פתחה או שמרה אותו. למשל, חלון CamCraft שני, `git pull` או עמית בתיקייה משותפת כתבו אותו. השגיאה מציינת את שם הקובץ. שמרו לנתיב אחר, או קראו לכלי שוב עם `overwrite: true` כדי להחליף את הקובץ. בחלון, Save מציג בקשת אישור באותו מקרה.

חלק מהעריכות מצליחות ומחזירות שדה `warning` ברמה העליונה במקום סירוב. בפעולת כיס מסוג **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` ו-`set_operation_area` כוללים `"warning"` כאשר לכלי אין אף מיקום בתוך האזור המדויק שבו `generate` יבצע חיתוך (לאחר הפחתת רדיוס הכלי ו-`stock_to_leave`), ומזהירים ש-`generate` יסרב לאזור זה בהיותו צר מהכלי. לעומת זאת, `edit_operation` של פעולת **Slot** שמשנה את `width`, את `stock_to_leave` או את `floor_radius` כך שהכלי רחב מ-`width - 2 * stock_to_leave` נדחה מיד ומשאיר את המסמך ללא שינוי.

## בטיחות

על סוכן חלים אותם כללים שחלים עליכם. `verify` מדווח מה יחסום את הפוסט, ו-`post` מסרב ומציין את סיבותיו כאשר פעולה אינה מעודכנת, כאשר הבדיקות של הפעולה עצמה מצאו דבר לא בטוח, כאשר הסימולציה מוצאת חדירה לא רצויה של הכלי לחלק, או כאשר יש חריגה ממגבלת מכונה. אין לסוכן שום דרך לדלג על הבדיקות האלה. תוכנית שהופקה בפוסט עדיין צריכה אימות בדרך הרגילה: יש לעבור עליה במציג ה-G-code ולאמת אותה על המכונה (ריצת אוויר, בלוק יחיד, עקיפת קידמה מופחתת) לפני חיתוך חומר. ראו [הפקה בפוסט](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## בדיקה ראשונה

תחילה בדקו בלקוח את מצב שרת CamCraft ואת רשימת הכלים שלו. הצגת רשימת הכלים (`tools/list`) אינה מצריכה בקשה למודל או קריאה בתשלום לספק. אם אתם משתמשים בהנחיה (prompt) לסוכן, הספק שלו יכול לחייב על השיחה הזו:

> השתמש רק בשרת CamCraft. הצג את רשימת הכלים שלו, ואז קרא ל-`list_operation_types` עם `{}`. דווח על סוגי הפעולה הזמינים. אל תייבא, תערוך, תיצור, תשמור או תריץ פוסט-פרוססור על שום דבר.

הצלחה פירושה רשימת כלים שאינה ריקה ותוצאה עם סוגי פעולות, פרמטרים וערכי ברירת מחדל, ולא רק הודעה של המודל שהוא התחבר. במצב מצורף (attached), קראו גם ל-`get_job` והשוו את ההעמדה שהוא מחזיר לחלון הפתוח. זוהי קריאה בלבד. במצב ללא ממשק (headless), עבודה עצמאית ריקה היא דבר תקין. אף אחת משתי הבדיקות אינה מוכיחה שתוכנית עיבוד בטוחה. אם הבדיקה נכשלת, קראו את [אבחון בעיות חיבור](#connection-diagnostics) לפני שאתם מבקשים עריכה כלשהי.

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=he&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=he&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
