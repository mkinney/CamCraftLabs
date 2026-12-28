+++
title = "Kommandorad"
description = "Bearbeta projekt och skript utan fönster, eller skicka MCP-anrop till ett öppet fönster."
weight = 1
aliases = ["guide/cli/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

`camcraft-cli` körs normalt utan fönster: samma kommandon och samma postningsspärr som i fönstret, utan användargränssnitt. Med `--ui` styr det i stället ett befintligt fönster. Bygg det enligt [Installation](@/guide/getting-started/install.md) (ett felsökningsbygge är `target/debug/camcraft-cli`; ett releasebygge är `target/release/camcraft-cli`). Utdataexemplen för körning utan fönster nedan kördes med 0.18.0-bygget från detta repository, från repositoryts rot, och utdata har kortats där det anges. Loggrader (tidsstämplar) har kortats till sina meddelanden.

<a id="open-a-file-in-the-window"></a>

## Öppna en fil i fönstret

Använd skrivbordsprogrammet `camcraft-ui` för att öppna en fil från kommandoraden. Detta startar ett nytt fönster; det är skilt från anslutningen med `--ui` till ett befintligt fönster som beskrivs nedan.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Fönstret tar emot `.stl`, `.obj`, `.step`, `.stp`, Solidcraft-konstruktioner i de egna formaten `.sc` och `.solidcraft` samt projekt (`.cc`, eller en äldre `.camproj`-fil). En modell går via det vanliga importkommandot; ett projekt går via det vanliga öppningskommandot. Värdet för ett alternativ behandlas inte som en filsökväg.

Mer än en fil, en okänd filändelse eller en sökväg som inte är en fil avvisas med ett meddelande som anger namnet (`open refused: ...`). Fönstret startar ändå med ett tomt projekt. Detta skickar inte filer vidare till ett fönster som redan körs. På macOS fungerar det att skicka med filens sökväg som argument när du startar binärfilen; filhändelser från `open -a` stöds inte av den här vägen via startargument.

`camcraft-ui --read-only job.cc` öppnar projektet skrivskyddat. Använd det för ett medföljande exempel, ett frisläppt jobb eller en referenskopia i en delad mapp. Du kan göra ändringar. Save skriver inte över den öppnade filen: det öppnar Save As. Välj en annan sökväg för att skriva en egen kopia och fortsätta redigera den. Att välja den öppnade filen i Save As vägras. Namnlisten visar **(read-only)** tills du sparar till en annan fil. En modellfil importeras som vanligt, eftersom en import skapar ett nytt projekt. En agent får samma resultat med MCP-verktyget `open_project` och `read_only: true`.

## Styr ett öppet fönster

Starta CamCraft först. Läget `--ui` skickar samma [MCP-verktyg](@/guide/automate/mcp.md) till det fönstret. Varje anrop körs mot fönstrets eget dokument och dess ångringshistorik: ändringarna syns där, och **Ctrl+Z** ångrar dem. Det går aldrig över till ett separat dokument utan fönster.

Använd dessa kommandoformer (inte inspelad utdata):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` listar process-ID, versioner och sökvägar till öppna projekt från upptäcktsfilerna. Ett fönster som har kraschat kan lämna kvar en inaktuell fil. Om det finns flera fönster väljer du ett med `--window` och dess process-ID eller sökvägen till det öppna projektet. `call` tar ett MCP-verktygsnamn och ett valfritt JSON-objekt. Det skriver ut verktygets svar. `mcp` kopplar en agents MCP-session via stdio till fönstret; det startar inte något nytt dokument. `script` och `process` tar inte `--ui`.

- Inget fönster körs (eller det finns bara inaktuella eller overifierade länkfiler): avslutningskod 3, och ingenting har körts.
- Flera fönster utan att något har valts, eller ogiltiga argument: avslutningskod 2.
- Ett nekat verktygsanrop: avslutningskod 1.
- Ett fönster som är upptaget med ett annat kommando: avslutningskod 4. Länken betjänar en klient i taget. Medan ett aktivt kommando (till exempel en lång `generate`) eller en öppen `--ui mcp`-session håller länken väntar en andra `call`- eller `mcp`-anslutning i upp till 5 sekunder på handskakningen, skriver ut `is busy with another call (nothing ran)` med fönstrets process-ID och projekt (eller `an unsaved document`) och avslutas med kod 4. Vänta tills det aktiva anropet har avslutats och försök igen i stället för att starta om fönstret eller ta bort länkfiler.
- Ett lyckat anrop: avslutningskod 0.

Upptäckten använder den aktuella användarens lokala länkmapp. Dela inte filerna i den: de innehåller anslutningstoken. `CAMCRAFT_UI_LINK_DIR` ersätter den mappen. Ett fönster som har startats med `CAMCRAFT_UI_LINK=off` har ingen länk.

## Hjälp och version

Använd `camcraft-cli help` för kommandolistan, eller lägg till `--help` efter ett kommando för att läsa dess flaggor utan att köra det. `camcraft-cli --ui --help` beskriver läget för aktivt fönster. Den äldre utdatan utan fönster nedan visar användningsskärmen för 0.18.0, inte den fullständiga aktuella kommandolistan.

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

## Generera och postprocessa ett projekt

`process` läser in ett projekt (`.cc`, eller ett äldre `.camproj`), genererar dess verktygsbanor, kör samma kontroller som Post och skriver, med `-o`, NC-programmet. Med `-o` åsidosätter `--post-option <key=value>` ett alternativ i postprocessorskriptet; upprepa det för fler alternativ.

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

Utan `-o` genererar och verifierar det bara och skriver ingenting (avslutningskod 0 även här).

Välj postprocessor med `--cps`: ett inbyggt namn (skiftlägeskänsligt, enligt listan i felmeddelandet nedan) eller sökvägen till en `.cps`-fil.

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

## Exportera ett simuleringsjobb

Ett simuleringsjobb är det som en simulering behöver för en uppställning: detaljen, detaljämnet, fastspänningsdonen, verktygen och den planerade verktygsbanan för varje operation. Det är en `camcraft.sim-bundle.v1`-katalog.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` anger uppställningen och behövs när projektet har fler än en. Katalogen måste vara ny eller tom. Verktygsbanorna måste vara genererade och aktuella: `sim-job` genererar inte. Avslutningskod: 0 skrivet, 1 nekat, 2 användningsfel.

| Fil | Innehåll |
|---|---|
| `setup.json` | manifestet, arbetsoffsetens origo och, för ett rätblock eller en cylinder, det analytiska detaljämnet |
| `tools.json` | operationernas verktyg: typ, skärande del, skaft och verktygshållare samt spetsvinkeln för en borr (`tip_angle_deg`) |
| `part.stl` | detaljen, vänd så som uppställningen håller den |
| `stock.stl` | detaljämnet, när det inte är ett axelparallellt rätblock eller en stående cylinder |
| `workholding/NN.stl` | uppställningens fixturer och maskinbordet |
| `plan/NN.cl` | banan för fräsverktygets centrum för varje operation, i programordning |

Alla längder är i millimeter i uppställningens koordinatsystem, även planens Z-höjder. En programkoordinat är en uppställningskoordinat minus arbetsoffsetens origo.

`sim-job` skriver ingenting och anger orsaken när jobbet inte kan återge sanningen: en inaktuell eller saknad verktygsbana, inget detaljämne eller ingen detalj, material som lämnats kvar av en tidigare uppställning, ett annat verktyg än en pinnfräs, kulfräs eller fräs med hörnradie eller en spetsig borr (en punktborr, en borr med plan botten, en gängtapp och de andra hålverktygen avvisas), en svarv-, plåt-, tråd- eller lutad operation eller en operation med rotationsaxel, ett postprocessat mönster eller en roterad eller vänd arbetsoffset. Ett jobb anger geometri och banor. Det är inget bevis för att programmet är fritt från kollisioner.

<a id="run-a-script"></a>

## Kör ett skript

`script` kör ett JavaScript-jobb (en `.js`- eller `.camscript`-fil) via `cam`-verben (typdeklarerade i `assets/scripts/cam.d.ts`; ett körbart exempel är `assets/scripts/example-batch.js`). Varje ändring av dokumentets tillstånd går genom samma ångringsbara kommandon som i fönstret. `cam.log` skriver till loggen, och svaret från skriptets sista verb skrivs ut som JSON på stdout.

Importera en modell och ett verktygsbibliotek (`scratch/import.js`):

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

(`cam.log` skriver ut varje argument på en egen rad.) `importTools` tar läget `"add"`, `"update"` eller `"replace"`, valfritt `holders`, valfritt `format` (`"auto"`, `"camtools"`, `"pathpilot"` eller `"hurco"`) och valfritt `units` (`"mm"` eller `"inch"`). `exportTools` tar också valfritt `format` och `units` (eller känner igen PathPilot `.csv` och Hurco `.TCM` på sökvägens filändelse). En Hurco `.TCM`-export avvisar ett verktyg vars verktygshållare inte anger någon mätlängd (exportera ett sådant verktyg till `.camtools`). Läs [Verktyg och verktygsbibliotek](@/guide/set-up/tools.md) innan du ersätter ett bibliotek. Den sidan förklarar vilka format som stöds, verktygsnummer och när import nekas. Exportera en kopia före en ersättning när du behöver behålla det aktuella biblioteket.

Generera och postprocessa ett projekt (`scratch/job.js`):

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

`cam.save()` utan sökväg sparar över den fil som `cam.load` öppnade. Det nekar, och anger filens namn, när filen på disken har ändrats efter inläsningen eller den senaste sparningen. Till exempel kan ett andra CamCraft-fönster, en `git pull` eller en kollega i en delad mapp ha skrivit den. Spara till en annan sökväg, eller ersätt filen med `cam.save(null, { overwrite: true })`.

## Avslutningskoder

| Kod | Betydelse | Observerad |
|---|---|---|
| 0 | godkänd: körningen slutfördes och, för `process`, verifieringen godkändes | alla körningar ovan |
| 1 | nekad eller misslyckad: en nekad postprocessning, en saknad fil, ett okänt postprocessornamn, ett skriptfel | nedan |
| 2 | användningsfel: inget eller okänt kommando, ett argument som saknas, en skriptfil som inte kan läsas, eller `--ui` med flera fönster och utan `--window` | nedan |
| 3 | endast `--ui`: inget fönster som körs svarade (eller länkfilerna är inaktuella eller overifierade); ingenting kördes | läget för aktivt fönster |
| 4 | endast `--ui`: fönstret är upptaget med ett annat anrop; ingenting kördes | läget för aktivt fönster |

Avvisningar skrivs ut på stderr, och en avvisad postprocessning skriver ingen fil. När programspärren eller en varning avvisar postprocessningen får stdout dessutom en JSON-rad: `reason` (texten på stderr) och `findings`. Varje fynd har `op`, `move`, `kind`, `message` och `blocks_post`, så som verktyget `verify` ger dem; ett problem från spärren har även `gate_kind`. `kind` är `null` för en text från postskriptet. En avvisning med enbart en text, till exempel de nedan, skriver ingen JSON.

Med `-o` har JSON-svaret från `process` fältet `post_findings`: varningarna från den postprocessning som skrevs, vilka inte blockerar något. I ett jobbskript returnerar `cam.post` dem som `findings`, och felet från en avvisad `cam.post` har också `findings`.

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

Raden om argument till `script` ovan visar den aktuella texten.

I ett skalskript ska du testa koden, inte texten: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Installera agentens skill

`camcraft-cli --skill <folder|claude|copilot> install` skriver en skill för en AI-agent som lär ut den här kommandoraden: körlägena, avslutningskoderna, exempel och den fullständiga hjälptexten. `folder` skriver `SKILL.md` i den mapp som `--dir` anger; `claude` skriver `.claude/skills/camcraft-cli/SKILL.md` i den aktuella mappen, eller i hemmappen med `--user`; `copilot` skriver en `.github/instructions/camcraft-cli.instructions.md`-fil. `--force` ersätter en skill-fil som redan finns där.

Installationen nekar en symbolisk länk vid den mapp som du anger eller någonstans under den, även en bruten länk och en Windows-junction, också med `--force`. Felmeddelandet anger länkens sökväg. En symbolisk länk ovanför den angivna mappen är tillåten, till exempel `/tmp` på macOS. `--force` ersätter fortfarande en vanlig fil.

## Kontrollera ett postprocessat program med camcraft-sim

`camcraft-sim` är ett fristående program. `camcraft-sim check` läser tillbaka en postprocessad G-kodfil och bedömer den mot detaljämnet, verktygen, maskinfilen och fixturerna, utan fönster. Avslutningskoden är 0 när varje kontroll kördes och godkändes (detta kräver `--start`), 1 vid felaktiga indata, 2 när en kontroll underkändes (varje anmärkning anger sin NC-rad) och 3 när en kontroll inte bedömdes.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` och varje `--fixture` tar ett rätblock `x0,y0,z0,x1,y1,z1` i mm, i koordinatsystemet för programmets första arbetsoffset. `--tools` kopplar varje verktygsnummer till dess diameter i mm, med valfria ord: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` och `holder=<diameter>x<length>`, till exempel `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Spindelkontrollen underkänner varje matnings-, båg- eller cykelrörelse som skär i detaljämnet medan spindeln står stilla (ingen `M3` eller `M4` sedan starten, en `M5` eller ett verktygsbyte); med `--dialect haas` startar en `G84`-gängningscykel med ett varvtal över noll själv spindeln, så att dess rörelser vrider spindeln, och spindeln står stilla igen efter cykeln (en `G84` utan `S`-ord eller med `S0`, och en `G74`, räknas fortfarande som skär med stillastående spindel); `probe` markerar en mätsond, som inte avverkar något material, och undantar det verktyget. En rörelse med stillastående spindel som går inom ungefär två materialceller från materialet utan någon avverkning som materialrutnätet kan visa rapporteras som inte bedömd. `--wcs G54=x,y,z` anger maskinpositionen för en arbetsoffset, en för varje offset från G54 till G59. En kontroll som behöver maskinpositionen för en offset som ingen `--wcs` anger rapporteras som inte bedömd. Positionen är platsen för spindelnosen när den står i offsetens nollpunkt: kontrollen lägger till hela längden för varje verktyg (skärlängd, skaft och verktygshållare). Ett verktyg utan `flute=` eller utan `holder=` rapporteras som inte bedömt på maskinmodellen, och mot Z-axelns ändläge där dess spets inte går förbi det övre ändläget. På en maskinfil utan URDF-modell rapporteras varje rad där G28, G30 eller G53 anger ett Z som inte bedömd: filen anger inte Z-slidens ändläge. `--cell <mm>` ställer in cellen i materialrutnätet; utan den bestäms cellen av det minsta verktyget. `--passive-m 10,11` (eller `M10,M11`) anger maskinens M-koder som inte förflyttar någon axel, till exempel för en klämma eller en lucka: var och en behålls och förflyttar ingenting. En kod som programinläsningen redan känner till (M0 till M9, M30, M88, M89) och M98 eller M99 nekas.

**Raka nedmatningar.** Kontrollen `entry` läser varje rak matning nedåt i detaljämnet. Den underkänner, med NC-radens nummer, när verktyget saknar skär i centrum eller när hålet är djupare än skärlängden. Ange verktyget med `center-cut` eller `no-center-cut` och med `flute=` i `--tools`, till exempel `T1=10:flute=20:no-center-cut`; ett `ball`-verktyg behöver inget ord. En nedmatning med ett verktyg som inte anger dem rapporteras som inte bedömd. Detsamma gäller en nedmatning vid en tunn botten, en kant eller en vägg som materialrutnätet inte kan skilja från tom luft, när verktyget inte kunde göra den; en mindre `--cell` läser noggrannare. En nedmatning vid en indexerad A-axel, eller efter ett skär vid en sådan, bedöms inte heller.

En matning nedåt som inte är rak läses i endast ett fall: den är brantare än 30 grader från horisontalplanet, och dess verktyg anger `no-center-cut` eller inget av orden. Det är ingen rampning för ett sådant verktyg, och det är ingen rak nedmatning. Där den går in i material, eller för nära det för materialrutnätet, rapporteras den som inte bedömd, med NC-radens nummer. En rampning på några få grader och en skruvlinje med G2 eller G3 läses inte, och det säger kontrollens PASS-rad.

Kontrollen måste känna till positionen som en matning längs Z startar från: X, Y och Z. Den känner inte till någon av de tre före den första rörelsen utan `--start`, och efter en G28-, G30- eller G53-rörelse i en arbetsoffset utan `--wcs`. En axel är känd igen efter en G0- eller G1-rad i G90 som anger den, och positionen är känd när alla tre är det. En matning längs Z före det rapporteras som inte bedömd, med NC-radens nummer; ange `--wcs` och `--start`, eller ange X, Y och Z i snabbmatningar före nedmatningen. En mätsond (`probe`) som matar rakt in i material rapporteras också som inte bedömd och behöver inget `center-cut`- eller `flute=`-ord.

### Kontrollera mot ett sim-jobb

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Med `--job` kommer detaljämnet, verktygen, fixturerna och arbetsoffseten från sim-jobbet för en uppställning, så `--stock`, `--tools` och `--fixture` avvisas. `--job` tar också själva projektet i `.cc` eller `.camproj`, med `--setup` när projektet har flera uppställningar: `camcraft-cli` i samma mapp som `camcraft-sim` skriver jobbet till en tillfällig mapp, som tas bort.

Kontrollen avvisar ett program som använder en annan arbetsoffset än jobbets, eller `G10`, `G52` eller `G92`. Den bedömer inte det som jobbet inte anger exakt, och säger det: ett detaljämne angivet som ett gallernät, ett verktyg utan komplett verktygshållare, och ett jobb utan fixturer eller med en fixturlista som inte är komplett (ett maskinbord utan fixturmodell är en sådan lista). En fixtur vars gallernät inte är slutet bedöms som sin omslutande låda.

En borr skär med sin spetskona, genom varje stick i sin fasta cykel. En snabbmatning som går rakt upp läser borren med den konan, så att backa ur ett hål är fritt. Alla andra snabbmatningar läser borrens hela diameter ned till spetsen, så de kan rapportera material som spetsen skulle missa, till exempel en snabbmatning ned igen i ett borrat hål. En stillastående spindel som bara vidrör ett borrat hål bedöms inte. Ett verktyg utan angiven typ i `tools.json` bedöms som en pinnfräs, kulfräs eller fräs med hörnradie, och en anmärkning namnger det.

Kontrollen `entry` körs även på ett jobb. En borr i jobbet skär i sitt centrum. Jobbet anger inte detta för ett verktyg av en annan typ, så dess raka nedmatning i material rapporteras som inte bedömd.

Ett godkänt resultat säger **inte** att programmet stämmer med jobbets planerade verktygsbanor, eller att det skonar detaljen: ingetdera jämförs.

Den äldre materialsimuleringen utan fönster av en CLFile är nu `camcraft-sim cl`. `camcraft-sim cl --help` och `camcraft-sim check --help` skriver ut alternativen för respektive kommando.

**Dialekter.** `--dialect` är en av `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` eller `carvera`, eller så tar `--post` den från en postprocessor. Följande regler har lagts till i läsaren:

- Ett `P` på `G84` är fördröjningen i botten av det gängade hålet i FANUC-dialekten (i millisekunder enligt enheten för P i den fasta cykeln), i Tormach-dialekten och i LinuxCNC-dialekten (i sekunder). Fördröjningen ligger kvar över hela hålserien, precis som fördröjningen i de andra cyklerna, och gängtappens rörelse ändras inte. Alla andra dialekter avvisar fortfarande `P` på `G84` och anger raden. Namnet `linuxcnc` pekade tidigare på den vanliga `rs274`-läsaren. LinuxCNC-dialekten läser alltså den cykel för gängtapp som `linuxcnc.cps` skriver, och Tormach-dialekten läser tillbaka utdata för gängtapp från `tormach.cps`.
- `G97` läses i dialekterna LinuxCNC, Tormach och FANUC, där `S` fortfarande anges i rpm, och avvisas i de övriga med ett meddelande som namnger koden. `G92.1` läses i dialekterna RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG och Carvera och avvisas i dialekterna FANUC och Haas. Läsaren kontrollerar `G92.1` mot de andra orden i grupp 0 och kontrollerar även block med två ord för spindelläge. `G96`, `G92`, `G92.2` och `G92.3` avvisas med ett meddelande som namnger koden. På Carvera ger axelord i ett återställningsblock ingen rörelse, och ett återställningsblock med en uttrycklig rörelsekod avvisas. Programhuvudet som LinuxCNC-postprocessorn skriver kan därför läsas tillbaka i sin helhet.

**En indexerad A-axel.** `--indexed-a +X` (eller `-X` för omvänd riktning) anger att maskinen har en A-axel kring X genom nollpunktsförskjutningens Y0 Z0, på samma sätt som CamCrafts operationer för 4:e axeln. Ett A-ord ensamt i ett block (G0, G1 eller ingen rörelsekod) vrider detaljen och flyttar ingen verktygspunkt; G91 adderar till indexeringsvinkeln. En ny indexering startar ett nytt avsnitt. `--stock` anger detaljämnet vid A0. De rörelser som skär vid ett indexerat A-läge annat än 0 bedöms mot detaljämnet och regeln för verktygshållaren i detaljens koordinatsystem (ett fynd anger till exempel "part frame, A90" (detaljens koordinatsystem)), och mot rörelseområdet i X, Y och Z med värdena i deras programord. Fixturerna och maskinmodellen bedöms inte mot dessa rörelser, och ett indexerat avsnitt vars nollpunktsförskjutning skiljer sig från detaljämnets i Y eller Z anges som ej bedömt i kontrollen av detaljämnet. Ett block med ett A-ord tillsammans med X, Y eller Z, ett bågord, ett verktygsbyte, ett ord för plan, enheter eller radiekompensering, en båge eller en fast cykel vid ett indexerat läge annat än 0, eller något B- eller C-ord, avvisas med angivande av raden.

**En URDF-maskinmodell.** `--machine <file.mch>` läser maskinfilen. När filen anger `kinematics.default.urdf` byggs maskinmodellen från URDF-filen, som läses från mappen där `.mch`-filen finns, och dess gallernät från mappen där URDF-filen finns. Inläsaren hanterar länkar med rätblock, cylinder, sfär och gallernät i STL eller OBJ, omvandlar meter till mm och radianer till grader och ställer in modellens pose efter axelbokstav. En URDF-fil eller ett gallernät som saknas, inte kan läsas eller är ogiltigt leder till avvisning med avslutningskod 1, och den genererade modellen används aldrig som reserv; en `.mch` utan `urdf` behåller den genererade modellen. Kollisionskontrollen för maskinens delar körs på URDF-kropparna och bedömer varje rörelse som en svepning, och ett fynd anger den första kontaktpunkten. `travel` i maskinfilen är fortfarande gränsen för programmet. En rörelse förbi ett stopp för en rörlig led i URDF underkänns med angivande av raden som en mekanisk gräns, och inget värde begränsas till gränsen. En URDF-gräns som inte stämmer med maskinfilen ger en anmärkning.

## Agentserver

`camcraft-cli mcp` startar en Model Context Protocol-server på stdio för en AI-agent; `--connect <host:port>` kopplar vidare till ett öppet fönster som startats med `--mcp-port`. Exemplen ovan omfattar inte detta.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
