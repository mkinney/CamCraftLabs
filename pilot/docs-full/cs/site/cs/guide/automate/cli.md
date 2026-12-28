+++
title = "Příkazový řádek"
description = "Zpracovávejte projekty a skripty bez okna, nebo posílejte volání MCP do spuštěného okna."
weight = 1
aliases = ["guide/cli/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

`camcraft-cli` běžně pracuje bez okna: stejné příkazy a stejná kontrola před výstupem z postprocesoru jako v okně, bez uživatelského rozhraní. S `--ui` místo toho ovládá existující okno. Sestavte ho podle stránky [Instalace](@/guide/getting-started/install.md) (ladicí sestavení je `target/debug/camcraft-cli`; vydávací sestavení je `target/release/camcraft-cli`). Příklady výstupu z režimu bez okna níže byly spuštěny se sestavením 0.18.0 z tohoto repozitáře, z kořene repozitáře, a výstup je na uvedených místech zkrácen. Řádky protokolu (časové značky) jsou zkráceny na samotnou zprávu.

<a id="open-a-file-in-the-window"></a>

## Otevření souboru v okně

K otevření jednoho souboru z příkazového řádku použijte spustitelný soubor desktopové aplikace `camcraft-ui`. Tím se spustí nové okno; jde o něco jiného než níže popsané připojení `--ui` k existujícímu oknu.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Okno přijímá `.stl`, `.obj`, `.step`, `.stp`, nativní návrhy Solidcraft `.sc` a `.solidcraft` a projekty (`.cc` nebo starší soubor `.camproj`). Model prochází běžným příkazem importu; projekt prochází běžným příkazem otevření. Hodnota volby se nepovažuje za cestu k souboru.

Více než jeden soubor, neznámá přípona nebo cesta, která není souborem, se odmítne a zpráva (`open refused: ...`) danou položku jmenuje. Okno se i tak spustí s prázdným projektem. Soubory se tím nepředávají do již spuštěného okna. V systému macOS funguje předání cesty binárnímu souboru; události souborů z `open -a` tento způsob spuštění s argumentem cesty nepodporuje.

`camcraft-ui --read-only job.cc` otevře projekt pouze pro čtení. Použijte to pro dodaný příklad, uvolněnou úlohu nebo referenční kopii ve sdílené složce. Změny provádět můžete. Save nepřepíše otevřený soubor: otevře Save As. Zvolte jinou cestu, zapište vlastní kopii a pokračujte v její úpravě. Volba otevřeného souboru v Save As se odmítne. Záhlaví okna zobrazuje **(read-only)**, dokud neuložíte do jiného souboru. Soubor modelu se importuje jako obvykle, protože import vytváří nový projekt. Agent dosáhne stejného výsledku nástrojem MCP `open_project` a `read_only: true`.

## Ovládání spuštěného okna

Nejprve spusťte CamCraft. Režim `--ui` posílá tomuto oknu stejné [nástroje MCP](@/guide/automate/mcp.md). Každé volání běží nad vlastním dokumentem a historií vrácení akcí daného okna: změny se projeví v něm a **Ctrl+Z** je vrátí zpět. Nikdy se nepřepne na samostatný dokument bez okna.

Použijte tyto tvary příkazů (nejde o zachycený výstup):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` vypíše ID procesů, verze a cesty otevřených projektů ze souborů pro vyhledávání oken. Po havárii okna může zůstat zastaralý soubor. Je-li oken několik, vyberte jedno pomocí `--window` a jeho ID procesu nebo cesty otevřeného projektu. `call` přijímá název nástroje MCP a volitelný objekt JSON. Vypíše odpověď nástroje. `mcp` přemostí stdio relaci MCP agenta do okna; neotevírá další dokument. `script` a `process` nepřijímají `--ui`.

- Žádné spuštěné okno (nebo jen zastaralé či neověřené soubory propojení): návratový kód 3, nic se nespustí.
- Několik oken bez výběru nebo neplatné argumenty: návratový kód 2.
- Odmítnuté volání nástroje: návratový kód 1.
- Okno zaneprázdněné jiným příkazem: návratový kód 4. Propojení obsluhuje v jednu chvíli jen jednoho klienta. Dokud propojení drží aktivní příkaz (například dlouhý `generate`) nebo otevřená relace `--ui mcp`, druhé připojení `call` nebo `mcp` čeká na navázání spojení až 5 sekund, vypíše `is busy with another call (nothing ran)` s ID procesu a projektem okna (nebo `an unsaved document`) a skončí s návratovým kódem 4. Místo restartování okna nebo mazání souborů propojení počkejte na dokončení aktivního volání a zkuste to znovu.
- Úspěšné volání: návratový kód 0.

Vyhledávání oken používá místní složku propojení aktuálního uživatele. Její soubory nesdílejte: obsahují přístupový token připojení. `CAMCRAFT_UI_LINK_DIR` nastaví místo ní jinou složku. Okno spuštěné s `CAMCRAFT_UI_LINK=off` propojení nemá.

## Nápověda a verze

Seznam příkazů zobrazíte pomocí `camcraft-cli help`; přidáte-li k příkazu `--help`, přečtete si jeho přepínače, aniž by se spustil. `camcraft-cli --ui --help` popisuje režim živého okna. Starší výstup bez okna zachycený níže ukazuje obrazovku s použitím ve verzi 0.18.0, nikoli úplný aktuální seznam příkazů.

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

## Vygenerování a postprocesování projektu

`process` načte projekt (`.cc` nebo starší `.camproj`), vygeneruje jeho dráhy nástroje, provede stejné kontroly jako Post a s `-o` zapíše NC program. S `-o` přepíše `--post-option <key=value>` jednu volbu skriptu postprocesoru; pro více voleb jej zopakujte.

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

Bez `-o` pouze vygeneruje a ověří a nic nezapíše (i zde je návratový kód 0).

Postprocesor vyberte pomocí `--cps`: vestavěný název (rozlišují se velká a malá písmena, seznam je v chybovém hlášení níže) nebo cesta k souboru `.cps`.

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

## Export simulační úlohy

Simulační úloha obsahuje to, co simulace potřebuje pro jedno upnutí: součást, polotovar, upínání obrobku, nástroje a naplánovanou dráhu nástroje každé operace. Je to adresář `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` určuje upnutí a je nutný, pokud jich má projekt více než jedno. Adresář musí být nový nebo prázdný. Dráhy nástroje musí být vygenerované a aktuální: `sim-job` je negeneruje. Návratový kód: 0 zapsáno, 1 odmítnuto, 2 chybné použití.

| Soubor | Obsah |
|---|---|
| `setup.json` | manifest, počátek daný posunutím počátku a u kvádru nebo válce analyticky popsaný polotovar |
| `tools.json` | nástroje operací: druh, řezná část, stopka a držák a vrcholový úhel vrtáku (`tip_angle_deg`) |
| `part.stl` | součást natočená tak, jak je držena v upnutí |
| `stock.stl` | polotovar, pokud to není kvádr rovnoběžný s osami ani svislý válec |
| `workholding/NN.stl` | upínací přípravky daného upnutí a stůl stroje |
| `plan/NN.cl` | dráha středu nástroje každé operace v pořadí programu |

Všechny délky jsou v milimetrech v souřadném systému upnutí, včetně výšek Z v plánu. Souřadnice v programu je souřadnice upnutí minus počátek daný posunutím počátku.

`sim-job` nezapíše nic a uvede důvod, když úloha nemůže popsat skutečnost: zastaralá nebo chybějící dráha nástroje, chybějící polotovar nebo součást, polotovar zbylý po dřívějším upnutí, jiný nástroj než stopková, kulová nebo toroidní fréza či hrotový vrták (NC navrtávák, vrták s plochým dnem, závitník a ostatní nástroje na díry se odmítají), soustružnická, plechová, drátová nebo nakloněná operace či operace s rotační osou, vzor vypsaný postprocesorem nebo otočené či překlopené posunutí počátku. Úloha popisuje geometrii a dráhy. Není důkazem, že v programu nejsou kolize.

<a id="run-a-script"></a>

## Spuštění skriptu

`script` spustí úlohu v jazyce JavaScript (soubor `.js` nebo `.camscript`) prostřednictvím příkazů `cam` (jejich typy jsou popsány v `assets/scripts/cam.d.ts`; spustitelný vzorový skript je `assets/scripts/example-batch.js`). Každá změna stavu prochází stejnými příkazy s možností vrácení zpět jako v okně. `cam.log` zapisuje do protokolu a odpověď posledního příkazu skriptu se vypíše jako JSON na stdout.

Import modelu a knihovny nástrojů (`scratch/import.js`):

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

(`cam.log` vypíše každý argument na samostatný řádek.) `importTools` přijímá režim `"add"`, `"update"` nebo `"replace"`, volitelně `holders`, volitelně `format` (`"auto"`, `"camtools"`, `"pathpilot"` nebo `"hurco"`) a volitelně `units` (`"mm"` nebo `"inch"`). `exportTools` také přijímá volitelně `format` a `units` (nebo rozpozná PathPilot `.csv` a Hurco `.TCM` podle přípony v cestě). Export Hurco `.TCM` odmítne nástroj, jehož držák neuvádí referenční délku (takový nástroj exportujte do `.camtools`). Před nahrazením knihovny si přečtěte [Nástroje a knihovny nástrojů](@/guide/set-up/tools.md). Tato stránka vysvětluje podporované formáty, čísla nástrojů a odmítnutí importu. Pokud si potřebujete ponechat aktuální knihovnu, před nahrazením exportujte její kopii.

Vygenerování a postprocesování projektu (`scratch/job.js`):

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

`cam.save()` bez cesty uloží přes soubor, který otevřel `cam.load`. Pokud se tento soubor na disku od načtení nebo posledního uložení změnil, uložení odmítne a soubor uvede. Zapsat do něj mohlo například druhé okno CamCraft, `git pull` nebo kolega ve sdílené složce. Uložte do jiné cesty nebo soubor nahraďte pomocí `cam.save(null, { overwrite: true })`.

## Návratové kódy

| Kód | Význam | Pozorováno |
|---|---|---|
| 0 | obstálo: běh skončil a u `process` prošlo ověření | všechny běhy výše |
| 1 | odmítnuto nebo selhalo: odmítnuté postprocesování, chybějící soubor, neznámý název postprocesoru, chyba skriptu | níže |
| 2 | chybné použití: žádný nebo neznámý příkaz, chybějící argument, nečitelný soubor skriptu nebo `--ui` s několika okny a bez `--window` | níže |
| 3 | pouze `--ui`: žádné spuštěné okno neodpovědělo (nebo jsou soubory propojení zastaralé či neověřené); nic se nespustilo | režim živého okna |
| 4 | pouze `--ui`: okno je zaneprázdněné jiným voláním; nic se nespustilo | režim živého okna |

Odmítnutí se vypisují na stderr a odmítnutý postprocesing nezapíše žádný soubor. Když postprocesing odmítne brána programu nebo varování, na stdout se navíc vypíše jeden řádek JSON: `reason` (text ze stderr) a `findings`. Každé zjištění obsahuje `op`, `move`, `kind`, `message` a `blocks_post`, tak jak je uvádí nástroj `verify`; problém brány má navíc `gate_kind`. `kind` je `null` u textu postprocesorového skriptu. Odmítnutí, které má pouze text, jako ta níže, žádný JSON nevypíše.

S volbou `-o` obsahuje odpověď JSON z `process` položku `post_findings`: varování zapsaného postprocesingu, která nic neblokují. V dávkovém skriptu je `cam.post` vrací jako `findings` a chyba odmítnutého `cam.post` má také `findings`.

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

Řádek o argumentu `script` výše ukazuje aktuální text.

V shellovém skriptu testujte návratový kód, ne text: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instalace dovednosti pro agenta

`camcraft-cli --skill <folder|claude|copilot> install` zapíše dovednost pro agenta AI, která učí tento příkazový řádek: režimy, návratové kódy, příklady a úplný text nápovědy. `folder` zapíše `SKILL.md` do složky, kterou určuje `--dir`; `claude` zapíše `.claude/skills/camcraft-cli/SKILL.md` do aktuální složky, nebo s `--user` do domovské složky; `copilot` zapíše soubor `.github/instructions/camcraft-cli.instructions.md`. `--force` nahradí soubor dovednosti, který tam už je.

Instalace odmítne symbolický odkaz v místě složky, kterou zadáte, nebo kdekoli pod ní, včetně neplatného odkazu a spojovacího bodu (junction) systému Windows, a to i s `--force`. Diagnostické hlášení uvede cestu k odkazu. Symbolický odkaz nad zadanou složkou je povolen, například `/tmp` v macOS. `--force` stále nahradí běžný soubor.

## Kontrola postprocesovaného programu pomocí camcraft-sim

`camcraft-sim` je samostatný program. `camcraft-sim check` znovu načte postprocesovaný soubor G-kódu a bez okna jej posoudí vůči polotovaru, nástrojům, souboru stroje a upínacím přípravkům. Jeho návratový kód je 0, když každá kontrola proběhla a prošla (to vyžaduje `--start`), 1 při chybném vstupu, 2, když některá kontrola neprošla (každé zjištění uvádí svůj řádek NC), a 3, když některá kontrola nebyla posouzena.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` a každý `--fixture` přijímají kvádr `x0,y0,z0,x1,y1,z1` v mm v souřadném systému prvního posunutí počátku v programu. `--tools` přiřazuje každému číslu nástroje jeho průměr v mm, s volitelnými slovy: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` a `holder=<diameter>x<length>`, například `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Kontrola vřetena označí jako chybný každý pohyb posuvovou rychlostí, po oblouku nebo v cyklu, který provádí řez do polotovaru, zatímco vřeteno stojí (od začátku programu, od posledního `M5` nebo od poslední výměny nástroje nebylo `M3` ani `M4`); s `--dialect haas` si cyklus závitování `G84` s otáčkami nad nulou spustí vřeteno sám, takže jeho pohyby vřetenem otáčejí, a po cyklu je vřeteno opět zastavené (`G84` bez slova `S` nebo se `S0` a také `G74` se stále počítají jako řezy se zastaveným vřetenem); `probe` označuje dotykovou sondu, která neodebírá žádný polotovar, a takový nástroj z kontroly vyjímá. Pohyb se zastaveným vřetenem, který vede ve vzdálenosti nejvýše přibližně dvou buněk polotovaru od materiálu, aniž by provedl řez, který by mřížka polotovaru dokázala zobrazit, je uveden jako neposouzený. `--wcs G54=x,y,z` udává strojní polohu posunutí počátku, jeden pro každé posunutí od G54 do G59. Kontrola, která potřebuje strojní polohu posunutí počátku, kterou neudává žádný `--wcs`, je uvedena jako neposouzená. Tato poloha je místo, kde je čelo vřetena, když je v počátku tohoto posunutí: kontrola přičítá celou délku každého nástroje (břity, stopka a držák). Nástroj bez `flute=` nebo bez `holder=` je uveden jako neposouzený na modelu stroje a také v kontrole koncové polohy osy Z, pokud jeho špička neleží za horní koncovou polohou. U souboru stroje bez modelu URDF je každý řádek, kde G28, G30 nebo G53 uvádí Z, uveden jako neposouzený: soubor neudává koncovou polohu saní osy Z. `--cell <mm>` nastavuje velikost buňky mřížky polotovaru; bez něj se buňka určí podle nejmenšího nástroje. `--passive-m 10,11` (nebo `M10,M11`) určuje strojní M kódy, které nepohybují žádnou osou, například upínku nebo dveře: každý z nich se ponechá a ničím nepohne. Kód, který čtečka už zná (M0 až M9, M30, M88, M89), a také M98 a M99 jsou odmítnuty.

**Přímá zanoření.** Kontrola `entry` čte každé přímé zanoření posuvovou rychlostí dolů do polotovaru. Označí je jako chybné, s číslem řádku NC, když nástroj nemá ve středu břit nebo když je díra hlubší než délka břitu. Nástroj popište pomocí `center-cut` nebo `no-center-cut` a pomocí `flute=` v `--tools`, například `T1=10:flute=20:no-center-cut`; nástroj `ball` žádné slovo nepotřebuje. Zanoření nástrojem, který tyto údaje neuvádí, je uvedeno jako neposouzené. Stejně tak zanoření u tenkého dna, okraje nebo stěny, které mřížka polotovaru nedokáže odlišit od prázdného prostoru, pokud by je nástroj nedokázal provést; menší `--cell` čte přesněji. Neposuzuje se ani zanoření při indexovaném A nebo po řezu při něm.

Pohyb posuvovou rychlostí dolů, který není přímý, se čte jen v jednom případě: je strmější než 30 stupňů od vodorovné roviny a jeho nástroj uvádí `no-center-cut` nebo ani jedno z obou slov. Pro takový nástroj to není rampa a není to ani přímé zanoření. Kde vede do materiálu nebo příliš blízko něj na to, aby to mřížka polotovaru rozlišila, je uveden jako neposouzený, s číslem řádku NC. Rampa o několika stupních a šroubovice G2 nebo G3 se nečtou a řádek PASS této kontroly to uvádí.

Kontrola musí znát polohu, ze které vychází posuv podél osy Z: X, Y a Z. Před prvním pohybem bez `--start` a po pohybu G28, G30 nebo G53 v posunutí počátku bez `--wcs` nezná žádnou z těchto tří hodnot. Osa je opět známá po řádku G0 nebo G1 v G90, který ji uvádí, a poloha je známá, když jsou známé všechny tři. Posuv podél osy Z před tím je uveden jako neposouzený, s číslem řádku NC; zadejte `--wcs` a `--start`, nebo před zanořením uveďte X, Y a Z v rychloposuvech. Dotyková sonda (`probe`), která najíždí posuvovou rychlostí přímo do materiálu, je také uvedena jako neposouzená a nepotřebuje slovo `center-cut` ani `flute=`.

### Kontrola proti simulační úloze

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

S `--job` pocházejí polotovar, nástroje, upínací přípravky a posunutí počátku ze simulační úlohy jednoho upnutí, takže `--stock`, `--tools` a `--fixture` jsou odmítnuty. `--job` přijímá také přímo projekt `.cc` nebo `.camproj`, s `--setup`, když má projekt několik upnutí: `camcraft-cli` ve stejné složce jako `camcraft-sim` zapíše úlohu do dočasné složky, která se potom odstraní.

Kontrola odmítne program, který používá jiné posunutí počátku než úloha nebo používá `G10`, `G52` či `G92`. Neposuzuje to, co úloha neuvádí přesně, a oznámí to: polotovar zadaný jako síť, nástroj bez úplného držáku a úloha bez upínacích přípravků nebo se seznamem přípravků, který není úplný (stůl stroje bez modelu přípravku je takový seznam). Přípravek, jehož síť není uzavřená, se posuzuje jako jeho obalový kvádr.

Řez vrtákem se počítá s kuželem jeho špičky, a to při každém přerušovaném kroku jeho pevného cyklu. Rychloposuv, který vede přímo nahoru, čte vrták s tímto kuželem, takže vyjetí z díry je v pořádku. Každý jiný rychloposuv čte plný průměr vrtáku až k jeho špičce, takže může hlásit materiál, který by špička minula, například rychloposuv zpět dolů do vyvrtané díry. Zastavené vřeteno, které se vyvrtané díry pouze dotýká, se neposuzuje. Nástroj bez uvedeného druhu v `tools.json` se posuzuje jako stopková, kulová nebo toroidní fréza a poznámka ho jmenuje.

Kontrola `entry` se provádí i u úlohy. Vrták z úlohy provádí řez i svým středem. U nástroje jiného druhu to úloha neuvádí, takže jeho přímé zanoření do materiálu je uvedeno jako neposouzené.

Výsledek pass **neříká**, že program odpovídá plánovaným drahám nástroje dané úlohy ani že ušetří součást: ani jedno se neporovnává.

Starší simulace polotovaru ze souboru CLFile bez okna je nyní `camcraft-sim cl`. `camcraft-sim cl --help` a `camcraft-sim check --help` vypíšou volby každého z nich.

**Dialekty.** `--dialect` je jeden z `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` nebo `carvera`, případně jej `--post` převezme z postprocesoru. Byla přidána tato pravidla čtečky:

- Slovo `P` u `G84` znamená prodlevu na dně díry se závitem v dialektu FANUC (v milisekundách jednotky P jeho cyklu), v dialektu Tormach a v dialektu LinuxCNC (v sekundách). Prodleva zůstává v platnosti pro celou sérii děr stejně jako prodleva ostatních cyklů a pohyb závitníku se nemění. Každý jiný dialekt slovo `P` u `G84` stále odmítá s uvedením řádku. Název `linuxcnc` dříve odkazoval na obyčejnou čtečku `rs274`. Dialekt LinuxCNC tedy čte závitovací cyklus, který zapisuje `linuxcnc.cps`, a dialekt Tormach čte zpět závitovací výstup z `tormach.cps`.
- `G97` se čte v dialektech LinuxCNC, Tormach a FANUC, kde `S` zůstává v rpm, a v ostatních se odmítá s uvedením jeho názvu. `G92.1` se čte v dialektech RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG a Carvera a v dialektech FANUC a Haas se odmítá. Čtečka kontroluje `G92.1` vůči ostatním slovům skupiny 0 a kontroluje blok se dvěma slovy režimu vřetene. `G96`, `G92`, `G92.2` a `G92.3` se odmítají s uvedením názvu. Na stroji Carvera slova os v resetovacím bloku nezpůsobí žádný pohyb a resetovací blok s explicitním kódem pohybu se odmítá. Úvodní část, kterou zapisuje postprocesor LinuxCNC, se proto načte zpět celá.

**Indexovaná osa A.** `--indexed-a +X` (nebo `-X` pro obrácený smysl) udává, že stroj má osu A kolem X procházející bodem Y0 Z0 posunutí počátku, stejně jako to předpokládají operace CamCraft pro 4. osu. Slovo A samotné v bloku (G0, G1 nebo bez kódu pohybu) otočí součást a nepohne žádným bodem nástroje; G91 hodnotu k natočení přičítá. Nové natočení zahajuje nový úsek. `--stock` udává polotovar při A0. Pohyby, které řežou při natočení A jiném než 0, se posuzují vůči polotovaru a pravidlu pro držák nástroje v souřadném systému součásti (nález uvádí například "part frame, A90" (souřadný systém součásti)) a vůči pojezdu os X, Y a Z podle jejich programových slov. Upínací přípravky a model stroje se vůči těmto pohybům neposuzují a indexovaný úsek, jehož posunutí počátku se v Y nebo Z liší od posunutí počátku polotovaru, se v kontrole polotovaru uvádí jako neposouzený. Blok, který má slovo A vedle X, Y nebo Z, slovo oblouku, výměnu nástroje, slovo roviny, jednotek nebo korekce poloměru nástroje, oblouk nebo pevný cyklus při natočení jiném než 0 nebo jakékoli slovo B či C, se odmítá s uvedením řádku.

**Model stroje URDF.** `--machine <file.mch>` načte soubor stroje. Když tento soubor uvádí `kinematics.default.urdf`, model stroje se sestaví ze souboru URDF, který se čte ze složky souboru `.mch`, a jeho sítě ze složky souboru URDF. Zavaděč přijímá články ve tvaru kvádru, válce, koule a sítě STL nebo OBJ, převádí metry na mm a radiány na stupně a nastavuje polohu modelu podle písmen os. Chybějící, nečitelný nebo neplatný soubor URDF či síť způsobí odmítnutí s výstupním kódem 1 a nikdy se místo nich nepoužije vygenerovaný model; soubor `.mch` bez `urdf` ponechá vygenerovaný model. Kontrola kolizí mezi částmi stroje pracuje s tělesy URDF, posuzuje každý pohyb jako tažení a nález uvádí první bod dotyku. Hodnota `travel` v souboru stroje zůstává mezí pro program. Pohyb za doraz spoje v URDF selže s uvedením řádku jako překročení mechanické meze a nic se na mez neomezí. Mez v URDF, která nesouhlasí se souborem stroje, vyvolá poznámku.

## Server pro agenty

`camcraft-cli mcp` spustí server Model Context Protocol přes stdio pro agenta AI; `--connect <host:port>` vytvoří most k běžícímu oknu spuštěnému s `--mcp-port`. Výše uvedené příklady se ho netýkají.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
