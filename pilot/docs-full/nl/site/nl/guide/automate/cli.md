+++
title = "Opdrachtregel"
description = "Verwerk projecten en scripts zonder venster, of stuur MCP-aanroepen naar een actief venster."
weight = 1
aliases = ["guide/cli/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

`camcraft-cli` draait normaal headless: dezelfde opdrachten en dezelfde postcontrole als het venster, zonder gebruikersinterface. Met `--ui` bestuurt het in plaats daarvan een bestaand venster. Bouw het zoals beschreven in [Installeren](@/guide/getting-started/install.md) (een debug-build is `target/debug/camcraft-cli`; een release-build is `target/release/camcraft-cli`). De onderstaande voorbeelden van headless-uitvoer zijn uitgevoerd met de 0.18.0-build uit deze repository, vanuit de hoofdmap van de repository, en de uitvoer is ingekort waar dat is aangegeven. Logregels (tijdstempels) zijn ingekort tot hun melding.

<a id="open-a-file-in-the-window"></a>

## Een bestand in het venster openen

Gebruik het desktopprogramma `camcraft-ui` om vanaf de opdrachtregel één bestand te openen. Dit start een nieuw venster; het staat los van de hieronder beschreven `--ui`-verbinding met een bestaand venster.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Het venster accepteert `.stl`, `.obj`, `.step`, `.stp`, native `.sc`- en `.solidcraft`-ontwerpen van Solidcraft, en projecten (`.cc`, of een ouder `.camproj`-bestand). Een model gaat via de normale importopdracht; een project gaat via de normale openopdracht. De waarde van een optie wordt niet als bestandspad behandeld.

Meer dan één bestand, een onbekende extensie of een pad dat geen bestand is, wordt geweigerd met een melding die het geweigerde bij naam noemt (`open refused: ...`). Het venster start dan toch met een leeg project. Dit stuurt geen bestanden door naar een venster dat al actief is. Op macOS werkt het doorgeven van het pad aan het uitvoerbare bestand; bestandsgebeurtenissen van `open -a` worden door deze route via het opstartargument niet ondersteund.

`camcraft-ui --read-only job.cc` opent het project alleen-lezen. Gebruik dit voor een meegeleverd voorbeeld, een vrijgegeven job of een referentiekopie in een gedeelde map. U kunt wijzigingen aanbrengen. Save schrijft niet over het geopende bestand heen: het opent Save As. Kies een ander pad om uw eigen kopie op te slaan en die verder te bewerken. Het geopende bestand kiezen in Save As wordt geweigerd. De titelbalk vermeldt **(read-only)** totdat u in een ander bestand opslaat. Een modelbestand wordt zoals gewoonlijk geïmporteerd, omdat een import een nieuw project maakt. Een agent krijgt hetzelfde resultaat met de MCP-tool `open_project` en `read_only: true`.

## Een actief venster besturen

Start eerst CamCraft. De `--ui`-route stuurt dezelfde [MCP-tools](@/guide/automate/mcp.md) naar dat venster. Elke aanroep werkt op het eigen document en de eigen geschiedenis voor ongedaan maken van het venster: wijzigingen verschijnen daar, en **Ctrl+Z** maakt ze ongedaan. Er wordt nooit teruggevallen op een apart headless document.

Gebruik deze opdrachtvormen (geen vastgelegde uitvoer):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` toont de proces-ID's, versies en paden van geopende projecten uit de detectiebestanden. Een gecrasht venster kan een verouderd bestand achterlaten. Kies bij meerdere vensters er een met `--window` en de proces-ID of het pad van het geopende project. `call` verwacht de naam van een MCP-tool en een optioneel JSON-object. Het drukt het antwoord van de tool af. `mcp` verbindt de stdio-MCP-sessie van een agent met het venster; het start geen ander document. `script` en `process` accepteren `--ui` niet.

- Geen actief venster (of alleen verouderde of niet-bewezen koppelingsbestanden): afsluitcode 3, er is niets uitgevoerd.
- Meerdere vensters zonder selectie, of ongeldige argumenten: afsluitcode 2.
- Een geweigerde aanroep van een MCP-tool: afsluitcode 1.
- Een venster dat bezig is met een andere opdracht: afsluitcode 4. De koppeling bedient één client tegelijk. Zolang een actieve opdracht (zoals een lange `generate`) of een open `--ui mcp`-sessie de koppeling bezet houdt, wacht een tweede `call`- of `mcp`-verbinding maximaal 5 seconden op de handshake, drukt `is busy with another call (nothing ran)` af met de proces-ID en het project van het venster (of `an unsaved document`) en sluit af met afsluitcode 4. Wacht tot de actieve aanroep klaar is en probeer het opnieuw, in plaats van het venster opnieuw te starten of koppelingsbestanden te verwijderen.
- Een geslaagde aanroep: afsluitcode 0.

De detectie gebruikt de lokale koppelingsmap van de huidige gebruiker. Deel de bestanden daarin niet: ze bevatten het verbindingstoken. `CAMCRAFT_UI_LINK_DIR` vervangt die map door een andere. Een venster dat met `CAMCRAFT_UI_LINK=off` is gestart, heeft geen koppeling.

## Help en versie

Gebruik `camcraft-cli help` voor de lijst met opdrachten, of voeg `--help` toe aan een opdracht om de opties ervan te lezen zonder de opdracht uit te voeren. `camcraft-cli --ui --help` beschrijft de route voor het actieve venster. De oudere headless vastlegging hieronder toont het gebruiksscherm van 0.18.0, niet de volledige huidige lijst met opdrachten.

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

## Een project genereren en posten

`process` laadt een project (`.cc`, of een ouder `.camproj`), genereert de gereedschapsbanen ervan, voert dezelfde controles uit als Post en schrijft, met `-o`, het NC-programma. Met `-o` overschrijft `--post-option <key=value>` één optie van het postscript; herhaal dit voor meer opties.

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

Zonder `-o` wordt alleen gegenereerd en geverifieerd en wordt er niets geschreven (ook hier afsluitcode 0).

Kies de post met `--cps`: een ingebouwde naam (hoofdlettergevoelig, zoals vermeld in de foutmelding hieronder) of het pad van een `.cps`-bestand.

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

## Een simulatiejob exporteren

Een simulatiejob is wat een simulatie nodig heeft voor één opspanning: het stuk, het uitgangsmateriaal, de werkstukopspanning, de gereedschappen en de geplande gereedschapsbaan van elke bewerking. Het is een `camcraft.sim-bundle.v1`-map.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` geeft de naam van de opspanning en is nodig als het project er meer dan één heeft. De map moet nieuw of leeg zijn. De gereedschapsbanen moeten gegenereerd en actueel zijn: `sim-job` genereert niet. Afsluitcode: 0 geschreven, 1 geweigerd, 2 verkeerd gebruik.

| Bestand | Inhoud |
|---|---|
| `setup.json` | het manifest, de oorsprong van de nulpuntverschuiving en, bij een blok of cilinder, het analytische uitgangsmateriaal |
| `tools.json` | de gereedschappen van de bewerkingen: soort, frees, schacht en gereedschapshouder, en de ingesloten punthoek van een boor (`tip_angle_deg`) |
| `part.stl` | het stuk, gedraaid zoals het in de opspanning wordt vastgehouden |
| `stock.stl` | het uitgangsmateriaal, als dat geen asparallel blok of rechtopstaande cilinder is |
| `workholding/NN.stl` | de werkstukhouders van de opspanning en de machinetafel |
| `plan/NN.cl` | de baan van het freesmiddelpunt van elke bewerking, in programmavolgorde |

Alle lengtes zijn in millimeters in het coördinatenstelsel van de opspanning, ook de Z-hoogtes van het plan. Een programmacoördinaat is een opspanningscoördinaat min de oorsprong van de nulpuntverschuiving.

`sim-job` schrijft niets en noemt de reden wanneer de job de werkelijkheid niet kan weergeven: een verouderde of ontbrekende gereedschapsbaan, geen uitgangsmateriaal of stuk, uitgangsmateriaal dat door een eerdere opspanning is achtergelaten, een ander gereedschap dan een vingerfrees, kogelfrees of torusfrees of een boor met punt (een centreerboor, een boor met vlakke bodem, een tap en de andere gatgereedschappen worden geweigerd), een draaibewerking, plaatmateriaalbewerking, draadbewerking, gekantelde bewerking of bewerking met een draaitafel of een andere rotatieas, een gepost patroon, of een gedraaide of omgeklapte nulpuntverschuiving. Een job geeft geometrie en banen weer. Het is geen bewijs dat het programma vrij van botsingen is.

<a id="run-a-script"></a>

## Een script uitvoeren

`script` voert een JavaScript-job (een `.js`- of `.camscript`-bestand) uit via de `cam`-werkwoorden (getypeerd in `assets/scripts/cam.d.ts`; een uitvoerbaar voorbeeld is `assets/scripts/example-batch.js`). Elke wijziging van de wereld verloopt via dezelfde opdrachten als in het venster, die ongedaan kunnen worden gemaakt. `cam.log` schrijft naar het logboek, en het antwoord van het laatste werkwoord van het script wordt als JSON op stdout afgedrukt.

Een model en een gereedschapsbibliotheek importeren (`scratch/import.js`):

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

(`cam.log` drukt elk argument op een eigen regel af.) `importTools` accepteert de modus `"add"`, `"update"` of `"replace"`, optioneel `holders`, optioneel `format` (`"auto"`, `"camtools"`, `"pathpilot"` of `"hurco"`) en optioneel `units` (`"mm"` of `"inch"`). `exportTools` accepteert ook optioneel `format` en `units` (of herkent PathPilot-`.csv` en Hurco-`.TCM` aan de extensie van het pad). Een Hurco-`.TCM`-export weigert een gereedschap waarvan de gereedschapshouder geen meetlengte vermeldt (exporteer zo'n gereedschap naar `.camtools`). Lees [Gereedschappen en gereedschapsbibliotheken](@/guide/set-up/tools.md) voordat u een bibliotheek vervangt. Die pagina legt de ondersteunde formaten, gereedschapsnummers en weigeringen bij het importeren uit. Exporteer vóór een vervanging een kopie als u de huidige bibliotheek wilt behouden.

Een project genereren en posten (`scratch/job.js`):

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

`cam.save()` zonder pad slaat op over het bestand dat `cam.load` heeft geopend. Het weigert, en noemt het bestand, wanneer dat bestand op de schijf is gewijzigd na het laden of na de laatste keer opslaan. Bijvoorbeeld doordat een tweede CamCraft-venster, een `git pull` of een collega in een gedeelde map het heeft geschreven. Sla op onder een ander pad, of vervang het bestand met `cam.save(null, { overwrite: true })`.

## Afsluitcodes

| Code | Betekenis | Waargenomen |
|---|---|---|
| 0 | geslaagd: de uitvoering is voltooid en, bij `process`, is de verificatie geslaagd | alle uitvoeringen hierboven |
| 1 | geweigerd of mislukt: een geweigerde post, een ontbrekend bestand, een onbekende postnaam, een scriptfout | hieronder |
| 2 | verkeerd gebruik: geen of een onbekende opdracht, een ontbrekend argument, een onleesbaar scriptbestand, of `--ui` met meerdere vensters en zonder `--window` | hieronder |
| 3 | alleen `--ui`: geen actief venster heeft geantwoord (of de koppelingsbestanden zijn verouderd of niet bewezen); er is niets uitgevoerd | route voor het actieve venster |
| 4 | alleen `--ui`: het venster is bezig met een andere aanroep; er is niets uitgevoerd | route voor het actieve venster |

Weigeringen worden op stderr afgedrukt, en een geweigerde post schrijft geen bestand. Wanneer de programmacontrole of een waarschuwing de post weigert, krijgt stdout ook één JSON-regel: `reason` (de tekst op stderr) en `findings`. Elke bevinding heeft `op`, `move`, `kind`, `message` en `blocks_post`, zoals de `verify`-tool ze geeft; een probleem van de programmacontrole heeft ook `gate_kind`. `kind` is `null` voor een tekst van het postscript. Een weigering met alleen een tekst, zoals de onderstaande, drukt geen JSON af.

Met `-o` heeft het JSON-antwoord van `process` het veld `post_findings`: de waarschuwingen van de post die is weggeschreven, die niets blokkeren. In een jobscript geeft `cam.post` ze terug als `findings`, en de fout van een geweigerde `cam.post` heeft ook `findings`.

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

De regel over het argument van `script` hierboven toont de huidige tekst.

Test in een shellscript de code, niet de tekst: `camcraft-cli process job.cc -o out.nc || exit 1`.

## De agent-skill installeren

`camcraft-cli --skill <folder|claude|copilot> install` schrijft een skill voor een AI-agent die deze opdrachtregel aanleert: de routes, de afsluitcodes, voorbeelden en de volledige helptekst. `folder` schrijft `SKILL.md` in de map die `--dir` noemt; `claude` schrijft `.claude/skills/camcraft-cli/SKILL.md` in de huidige map, of met `--user` in de thuismap; `copilot` schrijft een `.github/instructions/camcraft-cli.instructions.md`-bestand. `--force` vervangt een skill-bestand dat er al is.

De installatie weigert een symbolische koppeling op de map die u opgeeft of ergens daaronder, ook een koppeling die nergens naar verwijst en een Windows-junction, zelfs met `--force`. De diagnosemelding geeft het pad van de koppeling. Een symbolische koppeling boven de opgegeven map is toegestaan, zoals `/tmp` op macOS. `--force` vervangt nog steeds een gewoon bestand.

## Een gepost programma controleren met camcraft-sim

`camcraft-sim` is een zelfstandig programma. `camcraft-sim check` leest een gepost G-codebestand terug en beoordeelt het aan de hand van het uitgangsmateriaal, de gereedschappen, het machinebestand en de werkstukhouders, zonder venster. De afsluitcode is 0 wanneer elke controle is uitgevoerd en geslaagd (hiervoor is `--start` nodig), 1 bij ongeldige invoer, 2 wanneer een controle niet is geslaagd (elke bevinding noemt de bijbehorende NC-regel) en 3 wanneer een controle niet is beoordeeld.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` en elke `--fixture` verwachten een blok `x0,y0,z0,x1,y1,z1` in mm, in het coördinatenstelsel van de eerste nulpuntverschuiving van het programma. `--tools` koppelt elk gereedschapsnummer aan de diameter ervan in mm, met optionele woorden: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` en `holder=<diameter>x<length>`, bijvoorbeeld `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. De spilcontrole keurt elke voedingsbeweging, boogbeweging of cyclusbeweging af die uitgangsmateriaal verspaant terwijl de spil stilstaat (geen `M3` of `M4` sinds de start, een `M5` of een gereedschapswissel); met `--dialect haas` start een `G84`-tapcyclus met een toerental boven nul zelf de spil, zodat de bewegingen ervan de spil laten draaien, en na de cyclus staat de spil weer stil (een `G84` zonder `S`-woord of `S0`, en een `G74`, tellen nog steeds als gangen met stilstaande spil); `probe` markeert een meetsonde, die geen uitgangsmateriaal verwijdert, en stelt dat gereedschap vrij. Een beweging met stilstaande spil die binnen ongeveer twee cellen van het raster van het uitgangsmateriaal langs materiaal loopt, zonder een materiaalafname die het raster van het uitgangsmateriaal kan weergeven, wordt gemeld als niet beoordeeld. `--wcs G54=x,y,z` geeft de machinepositie van een nulpuntverschuiving, één voor elke nulpuntverschuiving van G54 tot en met G59. Een controle die de machinepositie nodig heeft van een nulpuntverschuiving die door geen enkele `--wcs` wordt opgegeven, wordt gemeld als niet beoordeeld. De positie is de plaats van de spilneus wanneer die op het nulpunt van de verschuiving staat: de controle telt de hele lengte van elk gereedschap (spaangroef, schacht en gereedschapshouder) daarbij op. Een gereedschap zonder `flute=` of zonder `holder=` wordt gemeld als niet beoordeeld op het machinemodel, en bij de Z-eindaanslag wanneer de punt ervan niet voorbij de bovenste eindaanslag komt. Bij een machinebestand zonder URDF-model wordt elke regel waarin G28, G30 of G53 een Z vermeldt, gemeld als niet beoordeeld: het bestand geeft de eindaanslag van de Z-slede niet. `--cell <mm>` stelt de cel van het raster van het uitgangsmateriaal in; zonder deze optie wordt de cel afgeleid van het kleinste gereedschap. `--passive-m 10,11` (of `M10,M11`) noemt M-codes van de machine die geen as bewegen, zoals een klem of een deur: elke code wordt behouden en beweegt niets. Een code die de lezer al kent (M0 tot en met M9, M30, M88, M89) en M98 of M99 worden geweigerd.

**Rechte insteekbewegingen.** De `entry`-controle leest elke rechte voedingsbeweging omlaag in het uitgangsmateriaal. Ze keurt per NC-regel af wanneer het gereedschap in het midden geen snijkant heeft of wanneer het gat dieper is dan de spaangroef. Geef het gereedschap op met `center-cut` of `no-center-cut` en met `flute=` in `--tools`, bijvoorbeeld `T1=10:flute=20:no-center-cut`; een `ball`-gereedschap heeft geen woord nodig. Insteken met een gereedschap dat deze niet vermeldt, wordt gemeld als niet beoordeeld. Dat geldt ook voor insteken bij een dunne bodem, een rand of een wand die het raster van het uitgangsmateriaal niet van lucht kan onderscheiden, wanneer het gereedschap dat insteken niet zou kunnen uitvoeren; een kleinere `--cell` leest nauwkeuriger. Insteken bij een geïndexeerde A, of na een gang bij een geïndexeerde A, wordt ook niet beoordeeld.

Een voedingsbeweging omlaag die niet recht is, wordt alleen in één geval gelezen: ze is steiler dan 30 graden ten opzichte van het horizontale vlak, en het gereedschap ervan vermeldt `no-center-cut` of geen van beide woorden. Dat is voor zo'n gereedschap geen hellende intrede, en het is geen rechte insteekbeweging. Waar ze in materiaal gaat, of er te dicht bij komt voor het raster van het uitgangsmateriaal, wordt ze per NC-regel gemeld als niet beoordeeld. Een helling van enkele graden en een G2- of G3-schroeflijn worden niet gelezen, en de PASS-regel van de controle vermeldt dat.

De controle moet de positie kennen waarvandaan een voedingsbeweging langs Z begint: X, Y en Z. Ze kent geen van de drie vóór de eerste beweging zonder `--start`, en na een G28-, G30- of G53-beweging in een nulpuntverschuiving zonder `--wcs`. Een as is weer bekend na een G0- of G1-regel in G90 die deze vermeldt, en de positie is bekend wanneer alle drie bekend zijn. Een voedingsbeweging langs Z daarvóór wordt per NC-regel gemeld als niet beoordeeld; geef `--wcs` en `--start` op, of vermeld X, Y en Z in ijlgang vóór het insteken. Een meetsonde (`probe`) die met voeding recht in materiaal beweegt, wordt ook gemeld als niet beoordeeld, en heeft geen `center-cut`- of `flute=`-woord nodig.

### Controleren aan de hand van een simulatiejob

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Met `--job` komen het uitgangsmateriaal, de gereedschappen, de werkstukhouders en de nulpuntverschuiving uit de simulatiejob van één opspanning, dus `--stock`, `--tools` en `--fixture` worden geweigerd. `--job` accepteert ook het `.cc`- of `.camproj`-project zelf, met `--setup` wanneer het project meerdere opspanningen heeft: de `camcraft-cli` in dezelfde map als `camcraft-sim` schrijft de job naar een tijdelijke map, die wordt verwijderd.

De controle weigert een programma dat een andere nulpuntverschuiving gebruikt dan die van de job, of `G10`, `G52` of `G92`. Ze beoordeelt niet wat de job niet exact vermeldt, en zegt dat ook: een uitgangsmateriaal dat als raster is opgegeven, een gereedschap zonder volledige gereedschapshouder, en een job zonder werkstukhouders of met een lijst van werkstukhouders die niet volledig is (een opspantafel zonder werkstukhoudermodel is zo'n lijst). Een werkstukhouder waarvan het raster niet gesloten is, wordt beoordeeld als zijn omhullende blok.

Een boor verspaant met zijn puntkegel, bij elke boorstap van zijn boorcyclus. Een ijlgang die recht omhoog gaat, leest de boor met die kegel, zodat het terugtrekken uit een gat vrij is. Elke andere ijlgang leest de volle diameter van de boor tot aan de punt, zodat ze materiaal kan melden dat de punt zou missen, bijvoorbeeld een ijlgang terug omlaag in een geboord gat. Een stilstaande spil die een geboord gat alleen aanraakt, wordt niet beoordeeld. Een gereedschap zonder opgegeven soort in `tools.json` wordt beoordeeld als een vingerfrees, kogelfrees of torusfrees, en een opmerking noemt het.

De `entry`-controle loopt ook op een job. Een boor van de job snijdt in zijn midden. De job vermeldt dit niet voor een gereedschap van een andere soort, dus het recht insteken daarvan in materiaal wordt gemeld als niet beoordeeld.

Een positief resultaat betekent **niet** dat het programma overeenkomt met de geplande gereedschapsbanen van de job, of dat het het stuk spaart: geen van beide wordt vergeleken.

De oudere headless materiaalsimulatie van een CLFile is nu `camcraft-sim cl`. `camcraft-sim cl --help` en `camcraft-sim check --help` drukken de opties van elk af.

**Dialecten.** `--dialect` is een van `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` of `carvera`, of `--post` neemt het over uit een post. Deze regels voor de lezer zijn toegevoegd:

- Een `P` bij `G84` is de wachttijd op de bodem van het getapte gat in het FANUC-dialect (in de milliseconden van de cycluseenheid voor P), het Tormach-dialect en het LinuxCNC-dialect (in seconden). De wachttijd blijft modaal gelden voor de hele reeks gaten, net als de wachttijd van de andere cycli, en de tapbeweging verandert niet. Elk ander dialect weigert `P` bij `G84` nog steeds en noemt daarbij de regel. De naam `linuxcnc` verwees vroeger naar de gewone lezer `rs274`. Het LinuxCNC-dialect leest dus de tapcyclus die `linuxcnc.cps` schrijft, en het Tormach-dialect leest de tapuitvoer van `tormach.cps` terug.
- `G97` wordt gelezen in de dialecten LinuxCNC, Tormach en FANUC, waar `S` in rpm blijft, en in de andere geweigerd met een melding die de code noemt. `G92.1` wordt gelezen in de dialecten RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG en Carvera en geweigerd in de dialecten FANUC en Haas. De lezer controleert `G92.1` tegen de andere woorden van groep 0 en een NC-regel met twee woorden voor de spilmodus. `G96`, `G92`, `G92.2` en `G92.3` worden geweigerd met een melding die de code noemt. Op Carvera veroorzaken aswoorden op een reset-NC-regel geen beweging, en een reset-NC-regel met een expliciete bewegingscode wordt geweigerd. De programmakop die de LinuxCNC-postprocessor schrijft, wordt daarom in zijn geheel teruggelezen.

**Een A-as als indextafel.** `--indexed-a +X` (of `-X` voor de omgekeerde draairichting) geeft aan dat de machine een A-as om X heeft die door Y0 Z0 van de nulpuntverschuiving loopt, zoals bij de bewerkingen met de 4e as van CamCraft. Een A-woord alleen op een NC-regel (G0, G1 of geen bewegingscode) draait het stuk en verplaatst geen gereedschapspunt; G91 telt op bij de stand van de indextafel. Een nieuwe stand van de indextafel begint een nieuwe sectie. `--stock` geeft het materiaal bij A0 op. De snijbewegingen bij een andere A-stand van de indextafel dan 0 worden beoordeeld op het materiaal en de regel voor de gereedschapshouder in het assenstelsel van het stuk (een bevinding vermeldt bijvoorbeeld "part frame, A90"), en op de slag in X, Y en Z bij hun programmawoorden. De werkstukhouders en het machinemodel worden er niet op beoordeeld, en een sectie van de indextafel waarvan de nulpuntverschuiving in Y of Z afwijkt van die van het materiaal, wordt in de materiaalcontrole als niet beoordeeld vermeld. Een NC-regel met een A-woord naast X, Y of Z, een boogwoord, een gereedschapswissel, een woord voor vlak, eenheden of freesradiuscorrectie, een boog of een vaste cyclus bij een andere stand van de indextafel dan 0, of een B- of C-woord, wordt geweigerd met vermelding van de regel.

**Een URDF-machinemodel.** `--machine <file.mch>` leest het machinebestand. Als dat bestand `kinematics.default.urdf` opgeeft, wordt het machinemodel opgebouwd uit het URDF-bestand, dat uit de map van het `.mch`-bestand wordt gelezen, en de bijbehorende rasters uit de map van het URDF-bestand. De lader accepteert links met een box, cilinder, bol of STL- of OBJ-raster, rekent meters om naar mm en radialen naar graden, en positioneert het model op basis van de asletter. Een ontbrekend, onleesbaar of ongeldig URDF-bestand of raster leidt tot weigering met afsluitcode 1 en er wordt nooit teruggevallen op het gegenereerde model; een `.mch` zonder `urdf` behoudt het gegenereerde model. De botsingscontrole van de machineonderdelen werkt op de URDF-body's en beoordeelt elke beweging als een sweep, en een bevinding noemt het eerste contactpunt. De `travel` van het machinebestand blijft de limiet voor het programma. Een beweging voorbij een eindaanslag van een URDF-joint (lineair of roterend) wordt als mechanische limiet afgekeurd met vermelding van de regel, en er wordt niets tot de limiet ingekort. Een URDF-limiet die niet overeenkomt met het machinebestand geeft een opmerking.

## Agentserver

`camcraft-cli mcp` start een Model Context Protocol-server op stdio voor een AI-agent; `--connect <host:port>` maakt de verbinding met een actief venster dat met `--mcp-port` is gestart. Dit valt niet onder de voorbeelden hierboven.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
