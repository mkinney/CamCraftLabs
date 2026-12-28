+++
title = "Kommandolinje"
description = "Behandle prosjekter og skript uten et vindu, eller send MCP-kall til et kjørende vindu."
weight = 1
aliases = ["guide/cli/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

`camcraft-cli` kjører normalt hodeløst: de samme kommandoene og den samme postsperren som i vinduet, uten brukergrensesnitt. Med `--ui` styrer det i stedet et eksisterende vindu. Bygg det som vist i [Installasjon](@/guide/getting-started/install.md) (et feilsøkingsbygg er `target/debug/camcraft-cli`; et utgivelsesbygg er `target/release/camcraft-cli`). Eksemplene nedenfor på hodeløse utdata ble kjørt mot 0.18.0-bygget fra dette repositoriet, fra rotmappen i repositoriet, og utdataene er forkortet der det er angitt. Logglinjer (tidsstempler) er forkortet til selve meldingen.

<a id="open-a-file-in-the-window"></a>

## Åpne en fil i vinduet

Bruk den kjørbare skrivebordsfilen `camcraft-ui` til å åpne én fil fra kommandolinjen. Dette starter et nytt vindu; det er atskilt fra `--ui`-tilkoblingen til et eksisterende vindu som er beskrevet nedenfor.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Vinduet godtar `.stl`, `.obj`, `.step`, `.stp`, de native Solidcraft-konstruksjonene `.sc` og `.solidcraft` samt prosjekter (`.cc` eller en eldre `.camproj`-fil). En modell går gjennom den vanlige importkommandoen; et prosjekt går gjennom den vanlige åpnekommandoen. Verdien til et alternativ behandles ikke som en filsti.

Mer enn én fil, en ukjent filendelse eller en sti som ikke er en fil, blir avvist, og en melding (`open refused: ...`) navngir det som avvises. Vinduet starter likevel med et tomt prosjekt. Dette videresender ikke filer til et vindu som allerede kjører. På macOS virker det å gi stien til binærfilen; filhendelser fra `open -a` støttes ikke av denne måten å angi stien på ved oppstart.

`camcraft-ui --read-only job.cc` åpner prosjektet skrivebeskyttet. Bruk det til et medfølgende eksempel, en frigitt jobb eller en referansekopi i en delt mappe. Du kan gjøre endringer. Save skriver ikke over den åpnede filen: den åpner Save As. Velg en annen sti for å skrive din egen kopi og fortsette å redigere den. Å velge den åpnede filen i Save As blir avvist. Tittellinjen viser **(read-only)** til du lagrer til en annen fil. En modellfil importeres som vanlig, fordi en import lager et nytt prosjekt. En agent får det samme resultatet med MCP-verktøyet `open_project` og `read_only: true`.

## Styr et kjørende vindu

Start CamCraft først. `--ui`-modusen sender de samme [MCP-verktøyene](@/guide/automate/mcp.md) til det vinduet. Hvert kall kjøres på vinduets eget dokument og egen angrehistorikk: endringene vises der, og **Ctrl+Z** angrer dem. Den faller aldri tilbake på et eget dokument uten grensesnitt.

Bruk disse kommandoformene (ikke registrerte utdata):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` viser prosess-ID-er, versjoner og stier til åpne prosjekter fra oppdagelsesfilene. Et vindu som har krasjet, kan etterlate en utdatert fil. Når det er flere vinduer, velger du ett med `--window` og vinduets prosess-ID eller stien til det åpne prosjektet. `call` tar et MCP-verktøynavn og et valgfritt JSON-objekt. Den skriver ut svaret fra verktøyet. `mcp` kobler en agents stdio-MCP-økt til vinduet; den starter ikke et nytt dokument. `script` og `process` tar ikke `--ui`.

- Ingen kjørende vinduer (eller bare utdaterte eller ubekreftede koblingsfiler): avslutningskode 3, og ingenting er kjørt.
- Flere vinduer uten et valg, eller ugyldige argumenter: avslutningskode 2.
- Et avvist verktøykall: avslutningskode 1.
- Et vindu som er opptatt med en annen kommando: avslutningskode 4. Koblingen betjener én klient om gangen. Mens en aktiv kommando (for eksempel en lang `generate`) eller en åpen `--ui mcp`-økt holder koblingen, venter en ny `call`- eller `mcp`-tilkobling i opptil 5 sekunder på håndtrykket, skriver ut `is busy with another call (nothing ran)` med vinduets prosess-ID og prosjekt (eller `an unsaved document`) og avslutter med kode 4. Vent til det aktive kallet er ferdig, og prøv på nytt, i stedet for å starte vinduet på nytt eller slette koblingsfiler.
- Et vellykket kall: avslutningskode 0.

Oppdagelsen bruker den lokale koblingsmappen til den gjeldende brukeren. Ikke del filene i den: de inneholder tilkoblingstokenet. `CAMCRAFT_UI_LINK_DIR` overstyrer den mappen. Et vindu som er startet med `CAMCRAFT_UI_LINK=off`, har ingen kobling.

## Hjelp og versjon

Bruk `camcraft-cli help` for å få kommandolisten, eller legg til `--help` etter en kommando for å lese flaggene uten å kjøre den. `camcraft-cli --ui --help` beskriver modusen for et kjørende vindu. Det eldre opptaket uten grensesnitt nedenfor viser bruksskjermen i 0.18.0, ikke hele den gjeldende kommandolisten.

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

## Generer og postprosesser et prosjekt

`process` laster et prosjekt (`.cc` eller en eldre `.camproj`), genererer verktøybanene, kjører de samme kontrollene som Post og skriver NC-programmet når `-o` brukes. Sammen med `-o` overstyrer `--post-option <key=value>` ett alternativ i postprosessorskriptet; gjenta det for flere alternativer.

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

Uten `-o` bare genererer og verifiserer den, uten å skrive noe (avslutningskode 0 også her).

Velg postprosessoren med `--cps`: et innebygd navn (skiller mellom store og små bokstaver, slik det står i feilmeldingen nedenfor) eller stien til en `.cps`-fil.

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

## Eksporter en simuleringsjobb

En simuleringsjobb er det en simulering trenger for én oppspenning: delen, emnet, emneoppspenningen, verktøyene og den planlagte verktøybanen for hver operasjon. Den er en `camcraft.sim-bundle.v1`-katalog.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` angir oppspenningen og er nødvendig når prosjektet har mer enn én. Katalogen må være ny eller tom. Verktøybanene må være generert og oppdaterte: `sim-job` genererer ikke. Avslutningskode: 0 skrevet, 1 avvist, 2 feil bruk.

| Fil | Innhold |
|---|---|
| `setup.json` | manifestet, origo for nullpunktsforflytningen og, for en boks eller sylinder, det analytiske emnet |
| `tools.json` | verktøyene til operasjonene: type, skjæredel, skaft og holder, og spissvinkelen til et bor (`tip_angle_deg`) |
| `part.stl` | delen, rotert slik oppspenningen holder den |
| `stock.stl` | emnet, når det ikke er en boks som står rett på aksene, eller en stående sylinder |
| `workholding/NN.stl` | fiksturene i oppspenningen og maskinbordet |
| `plan/NN.cl` | banen til fresens senter for hver operasjon, i programrekkefølge |

Alle lengder er i millimeter i oppspenningens koordinatsystem, også Z-høydene i planen. En programkoordinat er en oppspenningskoordinat minus origo for nullpunktsforflytningen.

`sim-job` skriver ingenting og oppgir årsaken når jobben ikke kan gi et sant bilde: en utdatert eller manglende verktøybane, manglende emne eller del, restemne etter en tidligere oppspenning, et annet verktøy enn en endefres, kulefres eller torusfres eller et spisst bor (et NC-senterbor, et bor med flat bunn, en gjengetapp og de andre hullverktøyene avvises), en operasjon for dreiebenk, plate, tråd, skråstilling eller roteringsakse, et postprosessert mønster, eller en rotert eller vendt nullpunktsforflytning. En jobb angir geometri og baner. Den er ikke noe bevis på at programmet er fritt for kollisjoner.

<a id="run-a-script"></a>

## Kjør et skript

`script` kjører en JavaScript-jobb (en `.js`- eller `.camscript`-fil) gjennom `cam`-verbene (typedefinert i `assets/scripts/cam.d.ts`; en kjørbar form er `assets/scripts/example-batch.js`). Alle endringer i modellverdenen går gjennom de samme kommandoene som i vinduet, og de kan angres. `cam.log` skriver til loggen, og svaret fra skriptets siste verb skrives ut som JSON på stdout.

Importer en modell og et verktøybibliotek (`scratch/import.js`):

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

(`cam.log` skriver ut hvert argument på sin egen linje.) `importTools` tar modusen `"add"`, `"update"` eller `"replace"`, valgfritt `holders`, valgfritt `format` (`"auto"`, `"camtools"`, `"pathpilot"` eller `"hurco"`) og valgfritt `units` (`"mm"` eller `"inch"`). `exportTools` tar også valgfritt `format` og `units` (eller gjenkjenner PathPilot `.csv` og Hurco `.TCM` ut fra filendelsen i stien). En Hurco `.TCM`-eksport avviser et verktøy med en holder som ikke angir noen målelengde (eksporter et slikt verktøy til `.camtools`). Les [Verktøy og verktøybiblioteker](@/guide/set-up/tools.md) før du erstatter et bibliotek. Den siden forklarer hvilke formater som støttes, verktøynumre og når import avvises. Eksporter en kopi før en erstatning når du må beholde det gjeldende biblioteket.

Generer og postprosesser et prosjekt (`scratch/job.js`):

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

`cam.save()` uten sti lagrer over filen som `cam.load` åpnet. Den nekter, og navngir filen, når filen på disken er endret etter lastingen eller den siste lagringen. For eksempel kan et annet CamCraft-vindu, en `git pull` eller en kollega i en delt mappe ha skrevet den. Lagre til en annen sti, eller erstatt filen med `cam.save(null, { overwrite: true })`.

## Avslutningskoder

| Kode | Betydning | Observert |
|---|---|---|
| 0 | godkjent: kjøringen ble fullført, og for `process` besto verifiseringen | alle kjøringene ovenfor |
| 1 | avvist eller mislykket: en avvist postprosessering, en manglende fil, et ukjent postprosessornavn, en skriptfeil | nedenfor |
| 2 | feil bruk: ingen eller ukjent kommando, et manglende argument, en uleselig skriptfil, eller `--ui` med flere vinduer og uten `--window` | nedenfor |
| 3 | bare `--ui`: ingen kjørende vinduer svarte (eller koblingsfilene er utdaterte eller ubekreftede); ingenting ble kjørt | modus for kjørende vindu |
| 4 | bare `--ui`: vinduet er opptatt med et annet kall; ingenting ble kjørt | modus for kjørende vindu |

Avvisninger skrives ut på stderr, og en avvist postprosessering skriver ingen fil. Når programsperren eller en advarsel avviser postprosesseringen, får stdout også én JSON-linje: `reason` (teksten på stderr) og `findings`. Hvert funn har `op`, `move`, `kind`, `message` og `blocks_post`, slik verktøyet `verify` gir dem; et problem fra programsperren har også `gate_kind`. `kind` er `null` for en tekst fra postskriptet. En avvisning med bare en tekst, som dem nedenfor, skriver ikke ut noen JSON.

Med `-o` har JSON-svaret fra `process` `post_findings`: advarslene fra postprosesseringen som ble skrevet, og som ikke blokkerer noe. I et jobbskript returnerer `cam.post` dem som `findings`, og feilen fra en avvist `cam.post` har også `findings`.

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

Argumentlinjen for `script` ovenfor viser den gjeldende teksten.

I et shellskript skal du teste koden, ikke teksten: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Installer agentferdigheten

`camcraft-cli --skill <folder|claude|copilot> install` skriver en ferdighet for en KI-agent som lærer bort denne kommandolinjen: modusene, avslutningskodene, eksempler og hele hjelpeteksten. `folder` skriver `SKILL.md` til mappen som `--dir` angir; `claude` skriver `.claude/skills/camcraft-cli/SKILL.md` i den gjeldende mappen, eller i hjemmemappen med `--user`; `copilot` skriver en `.github/instructions/camcraft-cli.instructions.md`-fil. `--force` erstatter en ferdighetsfil som allerede finnes der.

Installasjonen avviser en symbolsk lenke ved mappen du oppgir, eller hvor som helst under den, inkludert en brutt lenke og en Windows-junction, selv med `--force`. Diagnosemeldingen oppgir stien til lenken. En symbolsk lenke over den oppgitte mappen er tillatt, for eksempel `/tmp` på macOS. `--force` erstatter fortsatt en vanlig fil.

## Kontroller et postprosessert program med camcraft-sim

`camcraft-sim` er et frittstående program. `camcraft-sim check` leser inn igjen en postprosessert G-kodefil og vurderer den mot emnet, verktøyene, maskinfilen og fiksturene, uten noe vindu. Avslutningskoden er 0 når hver kontroll ble kjørt og bestått (dette krever `--start`), 1 ved ugyldige inndata, 2 når en kontroll ikke ble bestått (hvert funn oppgir NC-linjen sin) og 3 når en kontroll ikke ble vurdert.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` og hver `--fixture` tar en boks `x0,y0,z0,x1,y1,z1` i mm, i koordinatsystemet til programmets første nullpunktsforflytning. `--tools` knytter hvert verktøynummer til verktøyets diameter i mm, med valgfrie ord: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` og `holder=<diameter>x<length>`, for eksempel `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Spindelkontrollen underkjenner hver matings-, bue- eller syklusbevegelse som skjærer i emnet mens spindelen står stille (ingen `M3` eller `M4` siden starten, en `M5` eller et verktøyskift); med `--dialect haas` starter en `G84`-gjengesyklus med et turtall over null selv spindelen, så bevegelsene i den dreier spindelen, og spindelen stoppes igjen etter syklusen (en `G84` uten `S`-ord eller med `S0`, og en `G74`, regnes fortsatt som snitt med stillestående spindel); `probe` merker en touch-probe, som ikke fjerner noe av emnet, og unntar det verktøyet. En bevegelse med stillestående spindel som går innenfor omtrent to emneceller fra materiale, uten et snitt som emnerutenettet kan vise, oppgis som ikke vurdert. `--wcs G54=x,y,z` angir maskinposisjonen til en nullpunktsforflytning, én for hver forskyvning fra G54 til G59. En kontroll som trenger maskinposisjonen til en forskyvning som ingen `--wcs` angir, oppgis som ikke vurdert. Posisjonen er der spindelnesen står når den er i nullpunktet for forskyvningen: kontrollen legger til hele lengden av hvert verktøy (skjærlengde, skaft og holder). Et verktøy uten `flute=` eller uten `holder=` oppgis som ikke vurdert på maskinmodellen, og mot Z-endestoppet der spissen ikke er forbi det øvre endestoppet. På en maskinfil uten URDF-modell oppgis hver linje der G28, G30 eller G53 angir en Z, som ikke vurdert: filen angir ikke endestoppet for Z-sleiden. `--cell <mm>` setter cellen i emnerutenettet; uten den bestemmes cellen ut fra det minste verktøyet. `--passive-m 10,11` (eller `M10,M11`) angir maskinens M-koder som ikke beveger noen akse, for eksempel en klemme eller en dør: hver av dem beholdes og beveger ingenting. En kode som leseren allerede kjenner (M0 til M9, M30, M88, M89), og M98 eller M99 avvises.

**Rette innstikk.** Kontrollen `entry` leser hver rett mating ned i emnet. Den underkjenner, med NC-linje, når verktøyet ikke har noen skjærekant i senter, eller når hullet er dypere enn skjærlengden. Angi verktøyet med `center-cut` eller `no-center-cut` og med `flute=` i `--tools`, for eksempel `T1=10:flute=20:no-center-cut`; et `ball`-verktøy trenger ikke noe ord. Et innstikk med et verktøy som ikke angir disse, oppgis som ikke vurdert. Det samme gjelder et innstikk ved en tynn bunn, en kant eller en vegg som emnerutenettet ikke kan skille fra luft, når verktøyet ikke kunne ha utført det; en mindre `--cell` leser nøyaktigere. Et innstikk ved en indeksert A, eller etter et snitt ved en slik, vurderes heller ikke.

En mating nedover som ikke er rett, leses bare i ett tilfelle: den er brattere enn 30 grader fra vannrett, og verktøyet angir `no-center-cut` eller ingen av de to ordene. Det er ingen rampe for et slikt verktøy, og det er ikke noe rett innstikk. Der den går inn i materiale, eller for nær det for emnerutenettet, oppgis den som ikke vurdert, med NC-linje. En rampe på noen få grader og en G2- eller G3-skruelinje leses ikke, og PASS-linjen fra kontrollen sier fra om det.

Kontrollen må kjenne posisjonen som en mating langs Z starter fra: X, Y og Z. Den kjenner ingen av de tre før den første bevegelsen uten `--start`, og etter en G28-, G30- eller G53-bevegelse i en nullpunktsforflytning uten `--wcs`. En akse er kjent igjen etter en G0- eller G1-linje i G90 som angir den, og posisjonen er kjent når alle tre er det. En mating langs Z før det oppgis som ikke vurdert, med NC-linje; oppgi `--wcs` og `--start`, eller angi X, Y og Z i hurtiggang før innstikket. En touch-probe (`probe`) som mates rett inn i materiale, oppgis også som ikke vurdert, og trenger ikke noe `center-cut`- eller `flute=`-ord.

### Kontroller mot en simuleringsjobb

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Med `--job` kommer emnet, verktøyene, fiksturene og nullpunktsforflytningen fra simuleringsjobben for én oppspenning, så `--stock`, `--tools` og `--fixture` avvises. `--job` tar også selve `.cc`- eller `.camproj`-prosjektet, med `--setup` når prosjektet har flere oppspenninger: `camcraft-cli` i samme mappe som `camcraft-sim` skriver jobben til en midlertidig mappe, som blir fjernet.

Kontrollen avviser et program som bruker en annen nullpunktsforflytning enn jobbens, eller `G10`, `G52` eller `G92`. Den vurderer ikke det jobben ikke angir nøyaktig, og sier fra om det: et emne gitt som et gitternett, et verktøy uten en fullstendig holder, og en jobb uten fiksturer eller med en fiksturliste som ikke er fullstendig (et maskinbord uten fiksturmodell er en slik liste). En fikstur med et gitternett som ikke er lukket, vurderes som omgrensningsboksen sin.

Et bor skjærer med spisskonusen sin, gjennom hvert trinn i den faste syklusen. En hurtiggang som går rett opp, leser boret med den konusen, så det er klaring når boret trekkes ut av et hull. Alle andre hurtigganger leser hele diameteren på boret helt ned til spissen, så den kan melde materiale som spissen ville ha gått klar av, for eksempel en hurtiggang tilbake ned i et boret hull. En stillestående spindel som bare berører et boret hull, vurderes ikke. Et verktøy uten angitt type i `tools.json` vurderes som en endefres, kulefres eller torusfres, og en merknad navngir det.

Kontrollen `entry` kjøres også på en jobb. Et bor i jobben skjærer i senter. Jobben angir ikke dette for et verktøy av en annen type, så et rett innstikk med det inn i materiale oppgis som ikke vurdert.

Bestått betyr **ikke** at programmet stemmer med de planlagte verktøybanene i jobben, eller at det skåner delen: ingen av delene sammenlignes.

Den eldre emnesimuleringen uten grensesnitt av en CLFile er nå `camcraft-sim cl`. `camcraft-sim cl --help` og `camcraft-sim check --help` skriver ut alternativene for hver av dem.

**Dialekter.** `--dialect` er én av `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` eller `carvera`, eller `--post` henter den fra en postprosessor. Disse leserreglene er lagt til:

- En `P` på `G84` er forsinkelsen i bunnen av det gjengede hullet i FANUC-dialekten (i millisekunder, enheten for P i dialektens sykluser), i Tormach-dialekten og i LinuxCNC-dialekten (i sekunder). Forsinkelsen blir stående gjennom hele hullserien, slik forsinkelsen i de andre syklusene gjør, og selve gjengebevegelsen endres ikke. Alle andre dialekter avviser fortsatt `P` på `G84` og oppgir linjen. Navnet `linuxcnc` viste tidligere til den vanlige `rs274`-leseren. Derfor leser LinuxCNC-dialekten gjengesyklusen som `linuxcnc.cps` skriver, og Tormach-dialekten leser gjengeutdataene fra `tormach.cps` tilbake.
- `G97` leses i dialektene LinuxCNC, Tormach og FANUC, der `S` fortsatt er i rpm, og avvises i de andre med en melding som oppgir koden. `G92.1` leses i dialektene RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG og Carvera og avvises i FANUC- og Haas-dialekten. Leseren kontrollerer `G92.1` mot de andre ordene i gruppe 0, og en blokk med to ord for spindelmodus. `G96`, `G92`, `G92.2` og `G92.3` avvises med en melding som oppgir koden. På Carvera gir akseord i en tilbakestillingsblokk ingen bevegelse, og en tilbakestillingsblokk med en eksplisitt bevegelseskode avvises. Innledningen som LinuxCNC-postprosessoren skriver, leses derfor tilbake i sin helhet.

**En indeksert A-akse.** `--indexed-a +X` (eller `-X` for motsatt retning) angir at maskinen har en A-akse rundt X gjennom Y0 Z0 i nullpunktsforflytningen, slik operasjonene for 4. akse i CamCraft gjør. Et A-ord alene i en blokk (G0, G1 eller ingen bevegelseskode) dreier delen og flytter ikke noe verktøypunkt; med G91 legges A-verdien til den gjeldende indeksen. En ny indeks starter en ny seksjon. `--stock` angir emnet ved A0. Bevegelsene som skjærer ved en annen A-indeks enn 0, vurderes mot emnet og holderregelen i delens koordinatsystem (et funn sier for eksempel "part frame, A90"), og mot vandringen i X, Y og Z ved programordene deres. Fiksturene og maskinmodellen vurderes ikke for disse bevegelsene, og en indeksert seksjon med en nullpunktsforflytning som avviker fra emnets i Y eller Z, oppgis som ikke vurdert i emnekontrollen. En blokk som har et A-ord sammen med X, Y eller Z, et bueord, et verktøyskifte eller et ord for plan, enheter eller verktøyradiuskorrigering, en bue eller en fast syklus ved en annen indeks enn 0, eller et hvilket som helst B- eller C-ord, avvises, og linjen oppgis.

**En URDF-maskinmodell.** `--machine <file.mch>` leser maskinfilen. Når filen angir `kinematics.default.urdf`, bygges maskinmodellen fra URDF-filen, som leses fra mappen til `.mch`-filen, og gitternettene fra mappen til URDF-filen. Innlasteren godtar lenker med boks, sylinder, kule og gitternett i STL eller OBJ, regner om meter til mm og radianer til grader og stiller modellen i posisjon etter aksebokstav. En URDF-fil eller et gitternett som mangler, ikke kan leses eller er ugyldig, gir avvisning med utgangskode 1, og det faller aldri tilbake til den genererte modellen; en `.mch` uten `urdf` beholder den genererte modellen. Kollisjonskontrollen for maskindelene kjøres på URDF-kroppene og vurderer hver bevegelse som et sveip, og et funn oppgir det første kontaktpunktet. `travel` i maskinfilen er fortsatt programgrensen. En bevegelse forbi endestoppet til et URDF-ledd gir feil på den aktuelle linjen som en mekanisk grense, og ingen verdi begrenses automatisk til grensen. En URDF-grense som ikke stemmer med maskinfilen, gir en merknad.

## Agentserver

`camcraft-cli mcp` starter en Model Context Protocol-server på stdio for en AI-agent; `--connect <host:port>` danner en bro til et kjørende vindu som er startet med `--mcp-port`. Den dekkes ikke av eksemplene ovenfor.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
