+++
title = "Kommandolinje"
description = "Behandl projekter og scripts uden et vindue, eller send MCP-kald til et kørende vindue."
weight = 1
aliases = ["guide/cli/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

`camcraft-cli` kører normalt headless: de samme kommandoer og den samme postprocessorspærre som vinduet, uden brugerflade. Med `--ui` styrer den i stedet et eksisterende vindue. Byg den som vist i [Installation](@/guide/getting-started/install.md) (et debug-build er `target/debug/camcraft-cli`; et release-build er `target/release/camcraft-cli`). Eksemplerne på headless output nedenfor blev kørt med 0.18.0-buildet fra dette repository, fra repositoryets rod, og outputtet er forkortet, hvor det er angivet. Loglinjer (tidsstempler) er afkortet til deres meddelelse.

<a id="open-a-file-in-the-window"></a>

## Åbn en fil i vinduet

Brug skrivebordsprogrammet `camcraft-ui` til at åbne én fil fra kommandolinjen. Dette starter et nyt vindue; det er adskilt fra `--ui`-forbindelsen til et eksisterende vindue, som er beskrevet nedenfor.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Vinduet accepterer `.stl`, `.obj`, `.step`, `.stp`, native Solidcraft-designs i `.sc` og `.solidcraft` samt projekter (`.cc` eller en ældre `.camproj`-fil). En model går gennem den normale importkommando; et projekt går gennem den normale åbningskommando. Værdien af en option behandles ikke som en filsti.

Mere end én fil, en ukendt filtype eller en sti, der ikke er en fil, afvises i en meddelelse, der nævner den ved navn (`open refused: ...`). Vinduet starter stadig med et tomt projekt. Dette videresender ikke filer til et vindue, der allerede kører. På macOS virker det at give stien til den binære fil; filhændelser fra `open -a` understøttes ikke af denne metode med argumenter ved opstart.

`camcraft-ui --read-only job.cc` åbner projektet skrivebeskyttet. Brug det til et medfølgende eksempel, et frigivet job eller en referencekopi i en delt mappe. Du kan foretage ændringer. Save skriver ikke hen over den åbnede fil: det åbner Save As. Vælg en anden sti for at skrive din egen kopi og fortsætte med at redigere den. Hvis du vælger den åbnede fil i Save As, afvises det. Titellinjen viser **(read-only)**, indtil du gemmer til en anden fil. En modelfil importeres som sædvanlig, fordi en import opretter et nyt projekt. En agent får samme resultat med MCP-værktøjet `open_project` og `read_only: true`.

## Styr et kørende vindue

Start først CamCraft. Sporet `--ui` sender de samme [MCP-værktøjer](@/guide/automate/mcp.md) til det vindue. Hvert kald kører på vinduets eget dokument og fortrydelseshistorik: ændringerne vises dér, og **Ctrl+Z** fortryder dem. Det falder aldrig tilbage til et separat dokument uden brugerflade.

Brug disse kommandoformer (ikke optaget output):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` viser proces-id'er, versioner og stier til åbne projekter ud fra opdagelsesfiler. Et vindue, der er gået ned, kan efterlade en forældet fil. Hvis der er flere vinduer, skal du vælge et med `--window` og dets proces-id eller stien til det åbne projekt. `call` tager navnet på et MCP-værktøj og et valgfrit JSON-objekt. Den udskriver værktøjets svar. `mcp` forbinder en agents stdio-MCP-session med vinduet; den starter ikke et nyt dokument. `script` og `process` accepterer ikke `--ui`.

- Intet kørende vindue (eller kun forældede eller ubekræftede linkfiler): afslutningskode 3, og intet er kørt.
- Flere vinduer uden et valg, eller ugyldige argumenter: afslutningskode 2.
- Et afvist værktøjskald: afslutningskode 1.
- Et vindue, der er optaget af en anden kommando: afslutningskode 4. Linket betjener én klient ad gangen. Mens en aktiv kommando (f.eks. en lang `generate`) eller en åben `--ui mcp`-session optager linket, venter en anden `call`- eller `mcp`-forbindelse i op til 5 sekunder på håndtrykket, udskriver `is busy with another call (nothing ran)` med vinduets proces-id og projekt (eller `an unsaved document`) og afslutter med kode 4. Vent på, at det aktive kald bliver færdigt, og prøv igen i stedet for at genstarte vinduet eller slette linkfiler.
- Et vellykket kald: afslutningskode 0.

Opdagelsen bruger den aktuelle brugers lokale linkmappe. Del ikke filerne i den: de indeholder forbindelsestokenet. `CAMCRAFT_UI_LINK_DIR` tilsidesætter den mappe. Et vindue, der er startet med `CAMCRAFT_UI_LINK=off`, har intet link.

## Hjælp og version

Brug `camcraft-cli help` for at få kommandolisten, eller tilføj `--help` til en kommando for at læse dens flag uden at køre den. `camcraft-cli --ui --help` beskriver sporet til det kørende vindue. Den ældre optagelse uden brugerflade nedenfor viser brugsoversigten fra 0.18.0, ikke den komplette aktuelle kommandoliste.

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

## Generér og post et projekt

`process` indlæser et projekt (`.cc` eller en ældre `.camproj`), genererer dets værktøjsbaner, kører de samme kontroller som Post og skriver med `-o` NC-programmet. Med `-o` tilsidesætter `--post-option <key=value>` én indstilling i postscriptet; gentag den for flere indstillinger.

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

Uden `-o` genererer og verificerer den kun og skriver intet (også her afslutningskode 0).

Vælg postprocessoren med `--cps`: et indbygget navn (der skelnes mellem store og små bogstaver, som vist i fejlen nedenfor) eller stien til en `.cps`-fil.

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

## Eksportér et simuleringsjob

Et simuleringsjob er det, en simulering har brug for til én opspænding: maskindelen, råemnet, emneopspændingen, værktøjerne og den planlagte værktøjsbane for hver operation. Det er en `camcraft.sim-bundle.v1`-mappe.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` angiver opspændingen og er påkrævet, når projektet har mere end én. Mappen skal være ny eller tom. Værktøjsbanerne skal være genererede og ajourførte: `sim-job` genererer ikke. Afslutningskode: 0 skrevet, 1 afvist, 2 forkert brug.

| Fil | Indhold |
|---|---|
| `setup.json` | manifestet, nulpunktforskydningens nulpunkt og, for en kasse eller cylinder, det analytiske råemne |
| `tools.json` | operationernes værktøjer: type, fræser, skaft og værktøjsholder samt et bors inkluderede spidsvinkel (`tip_angle_deg`) |
| `part.stl` | maskindelen, drejet sådan som opspændingen holder den |
| `stock.stl` | råemnet, når det ikke er en kasse, der flugter med akserne, eller en opretstående cylinder |
| `workholding/NN.stl` | opspændingens emneholdere og maskinbordet |
| `plan/NN.cl` | fræserens centerbane for hver operation, i programrækkefølge |

Alle længder er i millimeter i opspændingens koordinatsystem, også planens Z-højder. En programkoordinat er en opspændingskoordinat minus nulpunktforskydningens nulpunkt.

`sim-job` skriver intet og angiver årsagen, når jobbet ikke kan gengive de faktiske forhold: en forældet eller manglende værktøjsbane, intet råemne eller ingen maskindel, råemne efterladt af en tidligere opspænding, et andet værktøj end en skaftfræser, kuglefræser eller torusfræser eller et spidst bor (et NC-forbor, et bor med flad bund, en snittap og de andre hulværktøjer afvises), en operation til drejebænk, plade, tråd, vippet bearbejdning eller drejeakse, et postprocesseret mønster eller en roteret eller vendt nulpunktforskydning. Et job angiver geometri og baner. Det er intet bevis for, at programmet er fri for kollisioner.

<a id="run-a-script"></a>

## Kør et script

`script` kører et JavaScript-job (en `.js`- eller `.camscript`-fil) gennem `cam`-verberne (typerne står i `assets/scripts/cam.d.ts`; et eksempel, der kan køres, er `assets/scripts/example-batch.js`). Enhver ændring af indholdet går gennem de samme fortrydelige kommandoer som i vinduet. `cam.log` skriver til loggen, og svaret fra scriptets sidste verbum udskrives som JSON på stdout.

Importér en model og et værktøjsbibliotek (`scratch/import.js`):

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

(`cam.log` udskriver hvert argument på sin egen linje.) `importTools` tager tilstanden `"add"`, `"update"` eller `"replace"`, valgfrit `holders`, valgfrit `format` (`"auto"`, `"camtools"`, `"pathpilot"` eller `"hurco"`) og valgfrit `units` (`"mm"` eller `"inch"`). `exportTools` tager også valgfrit `format` og `units` (eller registrerer PathPilot `.csv` og Hurco `.TCM` ud fra stiens filtype). En Hurco `.TCM`-eksport afviser et værktøj, hvis værktøjsholder ikke angiver nogen målelængde (eksportér et sådant værktøj til `.camtools`). Læs [Værktøjer og værktøjsbiblioteker](@/guide/set-up/tools.md), før du erstatter et bibliotek. Den side forklarer de understøttede formater, værktøjsnumre og afvisninger ved import. Eksportér en kopi før en erstatning, når du har brug for at beholde det nuværende bibliotek.

Generér og post et projekt (`scratch/job.js`):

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

`cam.save()` uden en sti gemmer oven i den fil, som `cam.load` åbnede. Den afviser og nævner filen, når filen på disken er ændret efter indlæsningen eller den seneste lagring. Det kan f.eks. være et andet CamCraft-vindue, en `git pull` eller en kollega i en delt mappe, der har skrevet den. Gem til en anden sti, eller erstat filen med `cam.save(null, { overwrite: true })`.

## Afslutningskoder

| Kode | Betydning | Observeret |
|---|---|---|
| 0 | bestået: kørslen blev fuldført, og for `process` blev verificeringen bestået | alle kørsler ovenfor |
| 1 | afvist eller mislykket: en afvist postning, en manglende fil, et ukendt postprocessornavn, en scriptfejl | nedenfor |
| 2 | forkert brug: ingen eller ukendt kommando, et manglende argument, en scriptfil, der ikke kan læses, eller `--ui` med flere vinduer og ingen `--window` | nedenfor |
| 3 | kun `--ui`: intet kørende vindue svarede (eller linkfilerne er forældede eller ubekræftede); intet blev kørt | sporet til det kørende vindue |
| 4 | kun `--ui`: vinduet er optaget af et andet kald; intet blev kørt | sporet til det kørende vindue |

Afvisninger udskrives på stderr, og en afvist postprocessering skriver ingen fil. Når programporten eller en advarsel afviser postprocesseringen, får stdout også én JSON-linje: `reason` (teksten på stderr) og `findings`. Hvert fund har `op`, `move`, `kind`, `message` og `blocks_post`, sådan som værktøjet `verify` giver dem; et problem fra porten har også `gate_kind`. `kind` er `null` for en tekst fra postscriptet. En afvisning med kun en tekst, som dem nedenfor, udskriver ingen JSON.

Med `-o` har JSON-svaret fra `process` feltet `post_findings`: advarslerne fra den postprocessering, der blev skrevet, og de blokerer intet. I et jobscript returnerer `cam.post` dem som `findings`, og fejlen fra en afvist `cam.post` har også `findings`.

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

Argumentlinjen for `script` ovenfor viser den aktuelle tekst.

I et shellscript skal du teste koden, ikke teksten: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Installér agentfærdigheden

`camcraft-cli --skill <folder|claude|copilot> install` skriver en færdighed til en AI-agent, som lærer den denne kommandolinje: sporene, afslutningskoderne, eksempler og den fulde hjælpetekst. `folder` skriver `SKILL.md` i den mappe, som `--dir` angiver; `claude` skriver `.claude/skills/camcraft-cli/SKILL.md` i den aktuelle mappe eller i hjemmemappen med `--user`; `copilot` skriver en `.github/instructions/camcraft-cli.instructions.md`-fil. `--force` erstatter en færdighedsfil, der allerede findes.

Installationen afviser et symbolsk link ved den mappe, du angiver, eller hvor som helst under den, herunder et dødt link og en Windows-junction, selv med `--force`. Fejlmeddelelsen angiver linkets sti. Et symbolsk link over den angivne mappe er tilladt, f.eks. `/tmp` på macOS. `--force` erstatter stadig en almindelig fil.

## Kontrollér et postet program med camcraft-sim

`camcraft-sim` er et selvstændigt program. `camcraft-sim check` læser en postet G-kodefil tilbage og vurderer den i forhold til råemnet, værktøjerne, maskinfilen og emneholderne, uden et vindue. Afslutningskoden er 0, når hver kontrol er kørt og bestået (det kræver `--start`), 1 ved ugyldigt input, 2 når en kontrol ikke blev bestået (hvert fund angiver sin NC-linje), og 3 når en kontrol ikke blev vurderet.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` og hver `--fixture` tager en kasse `x0,y0,z0,x1,y1,z1` i mm, i koordinatsystemet for programmets første nulpunktforskydning. `--tools` knytter hvert værktøjsnummer til dets diameter i mm, med valgfrie ord: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` og `holder=<diameter>x<length>`, f.eks. `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Spindelkontrollen underkender hver tilspændingsbevægelse, buebevægelse eller cyklusbevægelse, der tager snit i råmaterialet, mens spindlen står stille (ingen `M3` eller `M4` siden starten, en `M5` eller et værktøjsskift); med `--dialect haas` starter en `G84`-gevindskæringscyklus med et omdrejningstal over nul selv spindlen, så dens bevægelser drejer spindlen, og spindlen er stoppet igen efter cyklussen (en `G84` uden `S`-ord eller med `S0` og en `G74` tæller stadig som snit med stoppet spindel); `probe` markerer en målesonde, som ikke fjerner noget materiale, og undtager det værktøj. En bevægelse med stoppet spindel, der kører inden for cirka to råmaterialeceller fra materiale uden et snit, som råmaterialegitteret kan vise, angives som ikke vurderet. `--wcs G54=x,y,z` angiver maskinpositionen for en nulpunktforskydning, én for hver forskydning fra G54 til G59. En kontrol, der kræver maskinpositionen for en forskydning, som ingen `--wcs` angiver, angives som ikke vurderet. Positionen er spindelnæsens sted, når den står ved forskydningens nulpunkt: kontrollen lægger hele længden af hvert værktøj til (spor, skaft og værktøjsholder). Et værktøj uden `flute=` eller uden `holder=` angives som ikke vurderet på maskinmodellen og på Z-aksens endestop, hvor dets spids ikke er forbi det øvre endestop. På en maskinfil uden URDF-model angives hver linje, hvor G28, G30 eller G53 angiver et Z, som ikke vurderet: filen angiver ikke endestoppet for Z-slæden. `--cell <mm>` indstiller cellen i råmaterialegitteret; uden den bestemmes cellen ud fra det mindste værktøj. `--passive-m 10,11` (eller `M10,M11`) angiver de af maskinens M-koder, der ikke bevæger nogen akse, f.eks. til et spændejern eller en dør: hver af dem bevares og bevæger intet. En kode, som læseren allerede kender (M0 til M9, M30, M88, M89), samt M98 eller M99 afvises.

**Lige indstikninger.** Kontrollen `entry` læser hver lige tilspænding ned i råmaterialet. Den underkender, med NC-linje, når værktøjet ikke har noget skær i centrum, eller når hullet er dybere end sporet. Angiv værktøjet med `center-cut` eller `no-center-cut` og med `flute=` i `--tools`, for eksempel `T1=10:flute=20:no-center-cut`; et `ball`-værktøj behøver intet ord. En indstikning med et værktøj, der ikke angiver dem, angives som ikke vurderet. Det samme gælder en indstikning ved en tynd bund, en kant eller en væg, som råmaterialegitteret ikke kan skelne fra luft, når værktøjet ikke kunne udføre den; en mindre `--cell` læser tættere. En indstikning ved en indekseret A, eller efter et snit ved en sådan, vurderes heller ikke.

En tilspænding nedad, som ikke er lige, læses kun i ét tilfælde: den er stejlere end 30 grader fra vandret, og værktøjet angiver `no-center-cut` eller ingen af ordene. Det er ingen rampe for et sådant værktøj, og det er ingen lige indstikning. Hvor den går ind i materiale, eller for tæt på det for råmaterialegitteret, angives den som ikke vurderet, med NC-linje. En rampe på få grader og en G2- eller G3-skruelinje læses ikke, og kontrollens PASS-linje siger det.

Kontrollen skal kende den position, som en tilspænding langs Z starter fra: X, Y og Z. Den kender ingen af de tre før den første bevægelse uden `--start` og efter en G28-, G30- eller G53-bevægelse i en nulpunktforskydning uden `--wcs`. En akse er igen kendt efter en G0- eller G1-linje i G90, der angiver den, og positionen er kendt, når alle tre er det. En tilspænding langs Z før det angives som ikke vurderet, med NC-linje; angiv `--wcs` og `--start`, eller angiv X, Y og Z i ilgang før indstikningen. En målesonde (`probe`), der kører lige ind i materiale med tilspænding, angives også som ikke vurderet og behøver intet `center-cut`- eller `flute=`-ord.

### Kontrol mod et sim-job

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Med `--job` kommer råmaterialet, værktøjerne, emneholderne og nulpunktforskydningen fra sim-jobbet for én opspænding, så `--stock`, `--tools` og `--fixture` afvises. `--job` tager også selve `.cc`- eller `.camproj`-projektet, med `--setup` når projektet har flere opspændinger: `camcraft-cli` i samme mappe som `camcraft-sim` skriver jobbet til en midlertidig mappe, som fjernes.

Kontrollen afviser et program, der bruger en anden nulpunktforskydning end jobbets, eller `G10`, `G52` eller `G92`. Den vurderer ikke det, som jobbet ikke angiver præcist, og siger det: et råemne givet som et gitter, et værktøj uden en komplet værktøjsholder og et job uden emneholdere eller med en emneholderliste, der ikke er komplet (et maskinbord uden emneholdermodel er en sådan liste). En emneholder, hvis gitter ikke er lukket, vurderes som sin omsluttende kasse.

Et bor tager snit med sin spidskegle gennem hvert dybdeboringstrin i sin faste cyklus. En ilgang, der går lige op, læser boret med den kegle, så det er frit at trække sig ud af et hul. Enhver anden ilgang læser borets fulde diameter helt ned til spidsen, så den kan rapportere materiale, som spidsen ville gå fri af, for eksempel en ilgang ned igen i et boret hul. En stoppet spindel, der kun berører et boret hul, vurderes ikke. Et værktøj uden angivet type i `tools.json` vurderes som en skaftfræser, kuglefræser eller torusfræser, og en note nævner det.

Kontrollen `entry` kører også på et job. Et bor i jobbet tager snit i sit centrum. Jobbet angiver ikke dette for et værktøj af en anden type, så dets lige indstikning i materiale angives som ikke vurderet.

En bestået kontrol siger **ikke**, at programmet svarer til jobbets planlagte værktøjsbaner, eller at det skåner maskindelen: ingen af delene sammenlignes.

Den ældre råemnesimulering uden brugerflade af en CLFile er nu `camcraft-sim cl`. `camcraft-sim cl --help` og `camcraft-sim check --help` udskriver indstillingerne for hver af dem.

**Dialekter.** `--dialect` er en af `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` eller `carvera`, eller `--post` henter den fra en postprocessor. Disse læseregler er tilføjet:

- Et `P` på `G84` er dvæletiden i bunden af gevindhullet i FANUC-dialekten (i millisekunder efter enheden for dens cyklus-P), Tormach-dialekten og LinuxCNC-dialekten (i sekunder). Dvæletiden bliver ved med at gælde gennem serien af huller ligesom dvæletiden i de andre cykler, og gevindskæringsbevægelsen ændres ikke. Alle andre dialekter afviser stadig `P` på `G84` med angivelse af linjen. Navnet `linuxcnc` pegede tidligere på den almindelige `rs274`-læser. Derfor læser LinuxCNC-dialekten den gevindskæringscyklus, som `linuxcnc.cps` skriver, og Tormach-dialekten læser gevindskæringsoutputtet fra `tormach.cps` tilbage.
- `G97` læses i LinuxCNC-, Tormach- og FANUC-dialekterne, hvor `S` forbliver i o/min, og afvises med angivelse af navnet i de øvrige. `G92.1` læses i RS-274/NGC-, LinuxCNC-, Tormach-, grblHAL-, TinyG- og Carvera-dialekterne og afvises i FANUC- og Haas-dialekterne. Læseren kontrollerer `G92.1` mod de andre ord i gruppe 0 og en blok med to ord for spindeltilstand. `G96`, `G92`, `G92.2` og `G92.3` afvises med angivelse af navnet. På Carvera giver akseord i en nulstillingsblok ingen bevægelse, og en nulstillingsblok med en eksplicit bevægelseskode afvises. Den indledning, som LinuxCNC-postprocessoren skriver, kan derfor læses tilbage i sin helhed.

**En indekseret A-akse.** `--indexed-a +X` (eller `-X` for den omvendte retning) angiver, at maskinen har en A-akse omkring X gennem nulpunktforskydningens Y0 Z0, sådan som CamCrafts operationer for 4. akse har det. Et A-ord alene i en blok (G0, G1 eller ingen bevægelseskode) drejer emnet og flytter intet værktøjspunkt; G91 lægger til indekset. Et nyt indeks starter et nyt afsnit. `--stock` angiver materialet ved A0. De bevægelser, der tager snit ved et andet A-indeks end 0, bedømmes på materialet og holderreglen i emnets koordinatsystem (et fund siger for eksempel "part frame, A90") og på X-, Y- og Z-vandringen ved deres programord. Emneholderne og maskinmodellen bedømmes ikke for disse bevægelser, og et indekseret afsnit, hvis nulpunktforskydning afviger fra materialets i Y eller Z, angives som ikke bedømt i materialekontrollen. En blok, der har et A-ord sammen med X, Y eller Z, et bueord, et værktøjsskift, et ord for plan, enheder eller fræserkorrektur, en bue eller en fast cyklus ved et andet indeks end 0, eller et hvilket som helst B- eller C-ord, afvises med angivelse af linjen.

**En URDF-maskinmodel.** `--machine <file.mch>` læser maskinfilen. Når den fil angiver `kinematics.default.urdf`, bygges maskinmodellen ud fra URDF-filen, som læses fra mappen med `.mch`-filen, og dens gitre fra mappen med URDF-filen. Indlæseren accepterer links med boks, cylinder, kugle og STL- eller OBJ-gitter, omregner metre til mm og radianer til grader og positionerer modellen efter aksebogstav. En manglende, ulæselig eller ugyldig URDF-fil eller et sådant gitter giver afvisning med exitkode 1, og der faldes aldrig tilbage til den genererede model; en `.mch` uden `urdf` beholder den genererede model. Kontrollen for kollision med maskinens dele kører på URDF-legemerne og bedømmer hver bevægelse som hele det område, den overstryger, og et fund angiver det første kontaktpunkt. Maskinfilens `travel` er fortsat programmets grænse. En bevægelse forbi et ledstop i URDF fejler med angivelse af linjen som en mekanisk grænse, og ingen værdi begrænses automatisk til grænsen. En URDF-grænse, der ikke stemmer overens med maskinfilen, giver en bemærkning.

## Agentserver

`camcraft-cli mcp` starter en Model Context Protocol-server på stdio til en AI-agent; `--connect <host:port>` danner bro til et kørende vindue, der er startet med `--mcp-port`. Den er ikke dækket af eksemplerne ovenfor.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
