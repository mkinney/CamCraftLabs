+++
title = "שורת הפקודה"
description = "עיבוד פרויקטים וסקריפטים ללא חלון, או שליחת קריאות MCP לחלון פעיל."
weight = 1
aliases = ["guide/cli/"]
+++

> **עבודה בתהליך.** זוהי תצוגה מקדימה של תרגום, לא התיעוד הרשמי. לתיעוד האמיתי, עברו אל <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> דף זה הוא תרגום מכונה. דובר שפת אם עדיין לא בדק אותו. אם הוא שונה מהדף באנגלית, הדף באנגלית הוא הנכון. המונחים המקצועיים של בית המלאכה בשפה זו ודאיים פחות מאלה שבשפות האחרות.

`camcraft-cli` רץ בדרך כלל במצב headless: אותן פקודות ואותו שער פוסט-פרוססור כמו בחלון, ללא ממשק משתמש. עם `--ui`, הוא שולט במקום זאת בחלון קיים. בנה אותו כפי שמוצג בדף [התקנה](@/guide/getting-started/install.md) (בניית debug היא `target/debug/camcraft-cli`; בניית release היא `target/release/camcraft-cli`). דוגמאות הפלט במצב headless שלהלן הורצו מול גרסת הבנייה 0.18.0 מהמאגר הזה, מתוך תיקיית השורש של המאגר, והפלט קוצר במקומות שבהם הדבר צוין. שורות יומן (חותמות זמן) קוצרו להודעה שלהן.

<a id="open-a-file-in-the-window"></a>

## פתיחת קובץ בחלון

השתמשו בקובץ ההפעלה של שולחן העבודה `camcraft-ui` כדי לפתוח קובץ אחד משורת הפקודה. פעולה זו מפעילה חלון חדש; היא נפרדת מהחיבור `--ui` לחלון קיים, שמתואר להלן.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

החלון מקבל `.stl`, `.obj`, `.step`, `.stp`, תכנונים מקוריים של Solidcraft מסוג `.sc` ו-`.solidcraft`, ופרויקטים (`.cc`, או קובץ `.camproj` ישן יותר). מודל עובר דרך פקודת הייבוא הרגילה; פרויקט עובר דרך פקודת הפתיחה הרגילה. ערך של אפשרות אינו מטופל כנתיב קובץ.

יותר מקובץ אחד, סיומת לא מוכרת או נתיב שאינו קובץ נדחים בהודעה שנוקבת בשמם (`open refused: ...`). החלון עדיין נפתח עם פרויקט ריק. הדבר אינו מעביר קבצים לחלון שכבר פועל. ב-macOS, העברת הנתיב לקובץ הבינארי פועלת; אירועי קובץ של `open -a` אינם נתמכים בדרך זו של ארגומנט הפעלה.

`camcraft-ui --read-only job.cc` פותח את הפרויקט לקריאה בלבד. השתמשו בו עבור דוגמה שסופקה עם התוכנה, עבודה ששוחררה או עותק ייחוס בתיקייה משותפת. אפשר לבצע שינויים. Save אינו כותב על הקובץ שנפתח: הוא פותח את Save As. בחרו נתיב אחר כדי לכתוב עותק משלכם ולהמשיך לערוך אותו. בחירה בקובץ שנפתח בתוך Save As נדחית. בשורת הכותרת מופיע **(read-only)** עד שתשמרו לקובץ אחר. קובץ מודל מיובא כרגיל, משום שייבוא יוצר פרויקט חדש. סוכן מקבל את אותה תוצאה עם כלי ה-MCP `open_project` ו-`read_only: true`.

## שליטה בחלון פעיל

הפעילו תחילה את CamCraft. ערוץ `--ui` שולח את אותם [כלי MCP](@/guide/automate/mcp.md) לחלון הזה. כל קריאה רצה על המסמך של החלון עצמו ועל היסטוריית הביטולים שלו: השינויים מופיעים שם, ו-**Ctrl+Z** מבטל אותם. הוא אף פעם לא עובר כחלופה למסמך נפרד ללא חלון.

השתמשו בצורות הפקודה הבאות (זה לא פלט שנלכד):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` מציג מתוך קובצי הגילוי את מזהי התהליכים, את הגרסאות ואת נתיבי הפרויקטים הפתוחים. חלון שקרס יכול להשאיר קובץ לא עדכני. כשיש כמה חלונות, בחרו אחד באמצעות `--window` ומזהה התהליך שלו או נתיב הפרויקט הפתוח. `call` מקבל שם של כלי MCP ואובייקט JSON אופציונלי. הוא מדפיס את התשובה של הכלי. `mcp` מגשר בין הפעלת MCP מעל stdio של סוכן לבין החלון; הוא לא פותח מסמך נוסף. `script` ו-`process` לא מקבלים `--ui`.

- אין חלון פועל (או שיש רק קובצי קישור לא עדכניים או לא מאומתים): קוד יציאה 3, ושום דבר לא מורץ.
- כמה חלונות בלי בחירה, או ארגומנטים לא תקינים: קוד יציאה 2.
- קריאה לכלי שנדחתה: קוד יציאה 1.
- חלון עסוק בפקודה אחרת: קוד יציאה 4. הקישור משרת לקוח אחד בכל פעם. כל עוד פקודה פעילה (למשל `generate` ארוכה) או הפעלת `--ui mcp` פתוחה מחזיקות בקישור, חיבור שני של `call` או `mcp` ממתין עד 5 שניות ללחיצת היד, מדפיס `is busy with another call (nothing ran)` עם מזהה התהליך והפרויקט של החלון (או `an unsaved document`), ויוצא עם קוד 4. המתינו שהקריאה הפעילה תסתיים ונסו שוב, במקום להפעיל מחדש את החלון או למחוק קובצי קישור.
- קריאה שהצליחה: קוד יציאה 0.

הגילוי משתמש בתיקיית הקישורים המקומית של המשתמש הנוכחי. אל תשתפו את הקבצים שבה: הם מכילים את אסימון החיבור. `CAMCRAFT_UI_LINK_DIR` מחליף את התיקייה הזו. לחלון שהופעל עם `CAMCRAFT_UI_LINK=off` אין קישור.

## עזרה וגרסה

השתמשו ב-`camcraft-cli help` לקבלת רשימת הפקודות, או הוסיפו `--help` לפקודה כדי לקרוא את הדגלים שלה בלי להריץ אותה. `camcraft-cli --ui --help` מתאר את ערוץ החלון הפעיל. הלכידה הישנה יותר ללא חלון שלהלן מציגה את מסך השימוש של 0.18.0, לא את רשימת הפקודות הנוכחית המלאה.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## יצירה והרצת פוסט-פרוססור לפרויקט

`process` טוען פרויקט (`.cc`, או `.camproj` ישן יותר), יוצר את מסלולי הכלי שלו, מריץ את אותן בדיקות כמו Post, ועם `-o` כותב את תוכנית ה-NC. עם `-o`, `--post-option <key=value>` דורס אפשרות אחת של סקריפט הפוסט-פרוססור; חזרו עליו לאפשרויות נוספות.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

בלי `-o` הוא רק יוצר ומאמת, ולא כותב דבר (גם כאן קוד יציאה 0).

בחרו את הפוסט-פרוססור באמצעות `--cps`: שם מובנה (תלוי רישיות, כפי שמופיע בשגיאה שלהלן) או נתיב של קובץ `.cps`.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## ייצוא עבודת סימולציה

עבודת סימולציה היא מה שסימולציה צריכה עבור העמדה אחת: החלק, חומר הגלם, אמצעי הדפינה, הכלים ומסלול הכלי המתוכנן של כל פעולה. זוהי תיקיית `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` נוקב בשם ההעמדה, ונדרש כשיש בפרויקט יותר מאחת. התיקייה חייבת להיות חדשה או ריקה. מסלולי הכלי חייבים להיות כבר מחושבים ועדכניים: `sim-job` לא יוצר אותם. קוד יציאה: 0 נכתב, 1 נדחה, 2 שימוש שגוי.

| קובץ | תוכן |
|---|---|
| `setup.json` | המניפסט, הראשית של נקודת האפס של החלק, ועבור תיבה או גליל גם חומר הגלם האנליטי |
| `tools.json` | הכלים של הפעולות: סוג, החלק החותך, קנה ומחזיק כלי, וזווית החוד הכלולה של מקדח (`tip_angle_deg`) |
| `part.stl` | החלק, מסובב כפי שההעמדה מחזיקה אותו |
| `stock.stl` | חומר הגלם, כשאינו תיבה המיושרת לצירים או גליל עומד |
| `workholding/NN.stl` | מתקני הדפינה של ההעמדה ושולחן המכונה |
| `plan/NN.cl` | מסלול מרכז הכלי החותך בכל פעולה, לפי סדר התוכנית |

כל האורכים הם במילימטרים במערכת הצירים של ההעמדה, כולל גובהי ה-Z של התכנון. קואורדינטה בתוכנית היא קואורדינטה בהעמדה פחות הראשית של נקודת האפס של החלק.

`sim-job` לא כותב דבר ומציין את הסיבה כשהעבודה לא יכולה לתאר את האמת: מסלול כלי לא עדכני או חסר, אין חומר גלם או חלק, חומר גלם שנותר מהעמדה קודמת, כלי שאינו כרסם קצה, כרסם כדורי או כרסם עם רדיוס פינה, או מקדח מחודד (מקדח מרכוז NC, מקדח עם תחתית שטוחה, מברז ושאר כלי החורים נדחים), פעולת מחרטה, פעולת פח, פעולת חוט, פעולה מוטה או פעולה עם ציר סיבוב, מערך שעבר פוסט, או נקודת אפס של החלק שסובבה או נהפכה. עבודה מתארת גאומטריה ומסלולי כלי. היא אינה הוכחה לכך שהתוכנית נקייה מהתנגשויות.

<a id="run-a-script"></a>

## הרצת סקריפט

`script` מריץ עבודת JavaScript (קובץ `.js` או `.camscript`) באמצעות הפקודות של `cam` (הטיפוסים שלהן מוגדרים ב-`assets/scripts/cam.d.ts`; דוגמה שניתן להריץ היא `assets/scripts/example-batch.js`). כל שינוי במצב עובר דרך אותן פקודות הניתנות לביטול כמו בחלון. `cam.log` כותב ליומן, והתשובה של הפקודה האחרונה בסקריפט מודפסת כ-JSON ב-stdout.

ייבוא מודל וספריית כלים (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` מדפיס כל ארגומנט בשורה נפרדת.) `importTools` מקבל את המצב `"add"`, `"update"` או `"replace"`, ‏`holders` אופציונלי, `format` אופציונלי (`"auto"`, `"camtools"`, `"pathpilot"` או `"hurco"`), ו-`units` אופציונלי (`"mm"` או `"inch"`). גם `exportTools` מקבל `format` ו-`units` אופציונליים (או מזהה PathPilot `.csv` ו-Hurco `.TCM` לפי סיומת הנתיב). ייצוא Hurco `.TCM` דוחה כלי שמחזיק הכלי שלו אינו מציין אורך מקו הייחוס של הכוש (gauge length) (ייצאו כלי כזה אל `.camtools`). קראו את [כלים וספריות כלים](@/guide/set-up/tools.md) לפני החלפת ספרייה. בדף הזה מוסברים הפורמטים הנתמכים, מספרי הכלים ודחיות הייבוא. כשאתם צריכים לשמור את הספרייה הנוכחית, ייצאו עותק לפני ההחלפה.

יצירה והרצת פוסט-פרוססור לפרויקט (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` בלי נתיב שומר על גבי הקובץ ש-`cam.load` פתח. הוא מסרב, ומציין את שם הקובץ, כאשר הקובץ הזה בדיסק השתנה אחרי הטעינה או השמירה האחרונה. למשל, חלון CamCraft שני, `git pull` או עמית בתיקייה משותפת כתבו אליו. שמרו לנתיב אחר, או החליפו את הקובץ באמצעות `cam.save(null, { overwrite: true })`.

## קודי יציאה

| קוד | משמעות | נצפה |
|---|---|---|
| 0 | עבר: ההרצה הסתיימה, ועבור `process` גם האימות עבר | כל ההרצות שלמעלה |
| 1 | נדחה או נכשל: פוסט שנדחה, קובץ חסר, שם פוסט-פרוססור לא מוכר, שגיאה בסקריפט | להלן |
| 2 | שימוש שגוי: אין פקודה או שהפקודה לא מוכרת, ארגומנט חסר, קובץ סקריפט שלא ניתן לקרוא, או `--ui` עם כמה חלונות ובלי `--window` | להלן |
| 3 | `--ui` בלבד: אף חלון פועל לא ענה (או שקובצי הקישור לא עדכניים או לא מאומתים); שום דבר לא הורץ | ערוץ החלון הפעיל |
| 4 | `--ui` בלבד: החלון עסוק בקריאה אחרת; שום דבר לא הורץ | ערוץ החלון הפעיל |

הודעות סירוב מודפסות ל-stderr, ופוסט שנדחה אינו כותב קובץ. כאשר שער התוכנית או אזהרה דוחים את הפוסט, stdout מקבל גם שורת JSON אחת: `reason` (הטקסט שב-stderr) ו-`findings`. לכל ממצא יש `op`, `move`, `kind`, `message` ו-`blocks_post`, כפי שהכלי `verify` נותן אותם; לבעיה של השער יש גם `gate_kind`. `kind` הוא `null` עבור טקסט של סקריפט הפוסט. סירוב שיש בו טקסט בלבד, כמו אלה שלהלן, אינו מדפיס JSON.

עם `-o`, תשובת ה-JSON של `process` כוללת את `post_findings`: האזהרות של הפוסט שנכתב, שאינן חוסמות דבר. בסקריפט עבודה, `cam.post` מחזיר אותן כ-`findings`, וגם בשגיאה של `cam.post` שנדחה יש `findings`.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

שורת הארגומנט של `script` למעלה מציגה את הנוסח הנוכחי.

בסקריפט shell, בדקו את הקוד, לא את הטקסט: `camcraft-cli process job.cc -o out.nc || exit 1`.

## התקנת המיומנות (skill) לסוכן

`camcraft-cli --skill <folder|claude|copilot> install` כותב מיומנות (skill) לסוכן AI, שמלמדת את שורת הפקודה הזו: הערוצים, קודי היציאה, דוגמאות וטקסט העזרה המלא. `folder` כותב את `SKILL.md` לתיקייה ש-`--dir` מציין; `claude` כותב את `.claude/skills/camcraft-cli/SKILL.md` בתיקייה הנוכחית, או בתיקיית הבית עם `--user`; `copilot` כותב קובץ `.github/instructions/camcraft-cli.instructions.md`. `--force` מחליף קובץ מיומנות שכבר קיים שם.

ההתקנה מסרבת לקישור סימבולי כשהתיקייה שציינתם היא עצמה קישור כזה או כשהוא נמצא בכל מקום מתחתיה, כולל קישור תלוי (dangling) ו-junction של Windows, גם עם `--force`. הודעת האבחון מציגה את הנתיב של הקישור. קישור סימבולי מעל התיקייה שצוינה מותר, למשל `/tmp` ב-macOS. `--force` עדיין מחליף קובץ רגיל.

## בדיקת תוכנית שעברה פוסט באמצעות camcraft-sim

`camcraft-sim` היא תוכנית עצמאית. `camcraft-sim check` קוראת בחזרה קובץ G-code שעבר פוסט ובודקת אותו מול חומר הגלם, הכלים, קובץ הגדרות המכונה ומתקני הדפינה, בלי חלון. קוד היציאה שלה הוא 0 כשכל בדיקה רצה ועברה (לשם כך נדרש `--start`), 1 לקלט שגוי, 2 כשבדיקה נכשלה (כל ממצא מציין את שורת ה-NC שלו) וכן 3 כשבדיקה לא הוכרעה.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` וכל `--fixture` מקבלים תיבה `x0,y0,z0,x1,y1,z1` ב-mm, במערכת הצירים של נקודת האפס הראשונה של החלק בתוכנית. `--tools` ממפה כל מספר כלי לקוטר שלו ב-mm, עם מילים אופציונליות: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` ו-`holder=<diameter>x<length>`, לדוגמה `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. בדיקת הכוש מכשילה כל תנועת קידמה, קשת או מחזור שחותכת חומר גלם בזמן שהכוש עצור (אין `M3` או `M4` מאז ההתחלה, יש `M5` או החלפת כלי); עם `--dialect haas`, מחזור הברזה `G84` עם מהירות מעל אפס מפעיל את הכוש בעצמו, כך שהתנועות שלו מסובבות את הכוש, והכוש שוב עצור אחרי המחזור (`G84` בלי מילת `S` או עם `S0`, וכן `G74`, עדיין נספרים כחיתוך עם כוש עצור); `probe` מסמן גשוש מגע, שלא מסיר חומר גלם, ופוטר את הכלי הזה מהבדיקה. תנועה עם כוש עצור שעוברת במרחק של עד כשני תאים של רשת חומר הגלם מהחומר, בלי חיתוך שרשת חומר הגלם יכולה להראות, מדווחת כלא הוכרעה. `--wcs G54=x,y,z` נותן את המיקום במכונה של נקודת אפס של החלק, אחד לכל נקודת אפס מ-G54 עד G59. בדיקה שצריכה את המיקום במכונה של נקודת אפס שאף `--wcs` לא נותן, מדווחת כלא הוכרעה. המיקום הוא המקום של חוטם הכוש כאשר הוא נמצא באפס של נקודת האפס: הבדיקה מוסיפה את האורך המלא של כל כלי (תעלה, קנה ומחזיק כלי). כלי בלי `flute=` או בלי `holder=` מדווח כלא הוכרע מול מודל המכונה, וגם מול קצה המהלך של Z כאשר קצה הכלי אינו עובר את קצה המהלך העליון. בקובץ הגדרות מכונה בלי מודל URDF, כל שורה שבה G28, G30 או G53 מציינים Z מדווחת כלא הוכרעה: הקובץ אינו נותן את קצה המהלך של מגלשת Z. `--cell <mm>` קובע את גודל התא של רשת חומר הגלם; בלעדיו התא נגזר מהכלי הקטן ביותר. `--passive-m 10,11` (או `M10,M11`) מציין קודי M של המכונה שלא מזיזים שום ציר, כגון מהדק או דלת: כל אחד מהם נשמר ולא מזיז דבר. קוד שהקורא כבר מכיר (M0 עד M9, M30, M88, M89) וכן M98 או M99 נדחים.

**כניסות ישרות.** הבדיקה `entry` קוראת כל תנועת קידמה ישרה מטה אל תוך חומר הגלם. היא נכשלת, ומציינת את שורת ה-NC, כאשר לכלי אין להב חותך במרכז או כאשר הקדח עמוק מהתעלה. ציינו את הכלי עם `center-cut` או `no-center-cut` ועם `flute=` ב-`--tools`, לדוגמה `T1=10:flute=20:no-center-cut`; כלי `ball` אינו צריך מילה. כניסה ישרה של כלי שאינו מציין אותם מדווחת כלא הוכרעה. כך גם כניסה ישרה ברצפה דקה, בשפה או בדופן שרשת חומר הגלם אינה יכולה להבדיל בינם לבין אוויר, כאשר הכלי לא היה יכול לבצע אותה; `--cell` קטן יותר קורא מדויק יותר. גם כניסה ישרה ב-A באינדוקס, או אחרי חיתוך ב-A כזה, אינה מוכרעת.

תנועת קידמה מטה שאינה ישרה נקראת במקרה אחד בלבד: היא תלולה מ־30 מעלות מהאופק, והכלי שלה מציין `no-center-cut` או אף אחת משתי המילים. עבור כלי כזה זו אינה כניסה משופעת, וגם אינה כניסה ישרה. כאשר היא נכנסת לחומר, או מתקרבת אליו יותר ממה שרשת חומר הגלם יכולה להבחין, היא מדווחת כלא הוכרעה, עם שורת ה-NC. כניסה משופעת של מעלות אחדות והליקס G2 או G3 אינם נקראים, ושורת ה-PASS של הבדיקה אומרת זאת.

הבדיקה חייבת לדעת את המיקום שממנו מתחילה תנועת קידמה לאורך Z: X, Y ו-Z. היא אינה יודעת אף אחד מהשלושה לפני התנועה הראשונה בלי `--start`, ואחרי תנועת G28, G30 או G53 בנקודת אפס של החלק שאין לה `--wcs`. ציר ידוע שוב אחרי שורת G0 או G1 ב-G90 שמציינת אותו, והמיקום ידוע כאשר כל השלושה ידועים. תנועת קידמה לאורך Z לפני כן מדווחת כלא הוכרעה, עם שורת ה-NC; העבירו `--wcs` ו-`--start`, או ציינו X, Y ו-Z בתנועות מהירות לפני הכניסה הישרה. גשוש מגע (`probe`) שנע בקידמה ישר אל תוך החומר מדווח גם הוא כלא הוכרע, ואינו צריך מילת `center-cut` או `flute=`.

### בדיקה מול עבודת סימולציה

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

עם `--job`, חומר הגלם, הכלים, מתקני הדפינה ונקודת האפס נלקחים מעבודת הסימולציה של העמדה אחת, ולכן `--stock`, `--tools` ו-`--fixture` נדחים. `--job` מקבל גם את פרויקט `.cc` או `.camproj` עצמו, עם `--setup` כאשר בפרויקט יש כמה העמדות: `camcraft-cli` שנמצא באותה תיקייה כמו `camcraft-sim` כותב את העבודה לתיקייה זמנית, והיא נמחקת.

הבדיקה דוחה תוכנית שמשתמשת בנקודת אפס שונה מזו של העבודה, או ב-`G10`, ב-`G52` או ב-`G92`. היא אינה שופטת את מה שהעבודה אינה מציינת במדויק, ואומרת זאת: חומר גלם שניתן כרשת, כלי ללא מחזיק כלי שלם, ועבודה ללא מתקני דפינה או עם רשימת מתקני דפינה שאינה שלמה (שולחן מכונה ללא מודל של מתקן דפינה הוא רשימה כזו). מתקן דפינה שהרשת שלו אינה סגורה נשפט לפי התיבה החוסמת שלו.

מקדח חותך עם חרוט החוד שלו, בכל צעד קידוח מדורג של המחזור המובנה שלו. תנועה מהירה שעולה ישר למעלה מתייחסת למקדח עם החרוט הזה, ולכן יציאה לאחור מחור עוברת ללא ממצא. כל תנועה מהירה אחרת מתייחסת לקוטר המלא של המקדח עד לקצהו, ולכן היא עלולה לדווח על חומר שהחוד לא היה פוגע בו, למשל בתנועה מהירה חזרה למטה לתוך חור קדוח. כוש עצור שרק נוגע בחור קדוח אינו נשפט. כלי שלא צוין לו סוג ב-`tools.json` נשפט ככרסם אצבע שטוח, כדורי או עם רדיוס פינה, והערה מציינת את שמו.

הבדיקה `entry` רצה גם על עבודה. מקדח של העבודה חותך במרכזו. העבודה אינה מציינת זאת עבור כלי מסוג אחר, ולכן כניסה ישרה שלו אל תוך החומר מדווחת כלא הוכרעה.

בדיקה שעברה **אינה** אומרת שהתוכנית תואמת את מסלולי הכלי המתוכננים של העבודה, או שהיא אינה פוגעת בחלק: אף אחד מהשניים אינו מושווה.

סימולציית חומר הגלם הישנה יותר של CLFile, ללא חלון, היא כעת `camcraft-sim cl`. `camcraft-sim cl --help` ו-`camcraft-sim check --help` מדפיסים את האפשרויות של כל אחת מהפקודות.

**דיאלקטים.** `--dialect` הוא אחד מאלה: `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` או `carvera`, או ש-`--post` לוקח אותו מפוסט. נוספו כללי הקריאה הבאים:

- `P` ב-`G84` הוא השהיית הזמן בתחתית החור המוברז בדיאלקט FANUC (במילישניות של יחידת P במחזורים שלו), בדיאלקט Tormach ובדיאלקט LinuxCNC (בשניות). ההשהיה נשמרת לאורך סדרת החורים, כמו ההשהיה של המחזורים האחרים, ותנועת המברז אינה משתנה. כל דיאלקט אחר עדיין דוחה `P` ב-`G84` עם ציון השורה. השם `linuxcnc` הופנה בעבר לקורא `rs274` הרגיל. כך דיאלקט LinuxCNC קורא את מחזור המברז ש-`linuxcnc.cps` כותב, ודיאלקט Tormach קורא בחזרה את פלט המברז של `tormach.cps`.
- `G97` נקרא בדיאלקטים LinuxCNC, Tormach ו-FANUC, שבהם `S` נשאר ב-rpm, ובאחרים הוא נדחה בהודעה שנוקבת בשמו. `G92.1` נקרא בדיאלקטים RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG ו-Carvera, ונדחה בדיאלקטים FANUC ו-Haas. הקורא בודק את `G92.1` מול שאר המילים של קבוצה 0, ובודק גם בלוק שיש בו שתי מילים של מצב כוש. `G96`, `G92`, `G92.2` ו-`G92.3` נדחים בהודעה שנוקבת בשמם. ב-Carvera, מילות ציר בבלוק איפוס אינן גורמות לתנועה, ובלוק איפוס עם קוד תנועה מפורש נדחה. לכן קטע הפתיחה שהפוסט של LinuxCNC כותב נקרא בחזרה בשלמותו.

**ציר A עם אינדקס.** `--indexed-a +X` (או `-X` לכיוון ההפוך) מציין שלמכונה יש ציר A סביב X העובר דרך Y0 Z0 של נקודת האפס, כפי שעושות פעולות ציר 4 של CamCraft. מילת A לבדה בבלוק (G0, G1 או ללא קוד תנועה) מסובבת את החלק ואינה מזיזה את נקודת הכלי; G91 מוסיף לאינדקס. אינדקס חדש מתחיל מקטע חדש. `--stock` מציין את חומר הגלם במצב A0. תנועות החיתוך באינדקס A שאינו 0 נשפטות לפי חומר הגלם וכלל מחזיק הכלי במערכת הצירים של החלק (ממצא אומר, למשל, "part frame, A90"), ולפי טווח התנועה של X, Y ו-Z בערכים של מילות התוכנית שלהן. מתקני הדפינה ומודל המכונה אינם נשפטים בתנועות אלה, ומקטע עם אינדקס שנקודת האפס שלו שונה ב-Y או ב-Z מזו של חומר הגלם מצוין בשמו כמקטע שלא נשפט בבדיקת חומר הגלם. בלוק שיש בו מילת A לצד X, Y או Z, מילת קשת, החלפת כלי, מילה של מישור, של יחידות או של קיזוז כלי, קשת או מחזור מובנה באינדקס שאינו 0, או מילת B או C כלשהי, נדחה עם ציון השורה.

**מודל מכונה בפורמט URDF.** `--machine <file.mch>` קורא את קובץ הגדרות המכונה. כאשר בקובץ זה מצוין `kinematics.default.urdf`, מודל המכונה נבנה מקובץ ה-URDF, שנקרא מהתיקייה של קובץ `.mch`, והרשתות שלו נקראות מהתיקייה של קובץ ה-URDF. הטוען מקבל חוליות (links) מסוג תיבה, גליל, כדור ורשת STL או OBJ, ממיר מטרים ל-mm ורדיאנים למעלות, ומציב את המודל לפי אות הציר. קובץ URDF או רשת שחסרים, אינם קריאים או אינם תקינים גורמים לדחייה עם קוד יציאה 1, ולעולם אין מעבר חלופי למודל שנוצר אוטומטית; קובץ `.mch` ללא `urdf` ממשיך להשתמש במודל שנוצר אוטומטית. בדיקת ההתנגשות בין חלקי המכונה רצה על גופי ה-URDF ושופטת כל תנועה לפי הנפח שהגופים עוברים בו לאורך התנועה כולה (sweep), וממצא מציין את נקודת המגע הראשונה. `travel` של קובץ הגדרות המכונה נשאר הגבול לתוכנית. תנועה שעוברת את מעצור מפרק ה-URDF נכשלת עם ציון השורה כגבול מכני, ושום ערך אינו נקטם אל הגבול. גבול URDF שאינו תואם את קובץ הגדרות המכונה גורם להערה.

## שרת לסוכנים

`camcraft-cli mcp` מפעיל שרת Model Context Protocol על stdio עבור סוכן AI; `--connect <host:port>` מגשר אל חלון פועל שהופעל עם `--mcp-port`. הדוגמאות שלמעלה אינן מכסות אותו.

---

**הציעו שינוי:** [תקנו את התרגום](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28he%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=he&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) או [תקנו את הטקסט באנגלית](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28he%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=he&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
