+++
title = "Komandrinda"
description = "Apstrādājiet projektus un skriptus bez loga vai sūtiet MCP izsaukumus uz atvērtu logu."
weight = 1
aliases = ["guide/cli/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

`camcraft-cli` parasti darbojas bez loga: tās pašas komandas un tā pati pārbaude pirms postprocesora izvades kā logā, bet bez lietotāja saskarnes. Ar `--ui` tas tā vietā vada jau atvērtu logu. Uzbūvējiet to, kā parādīts sadaļā [Instalēšana](@/guide/getting-started/install.md) (atkļūdošanas būvējums ir `target/debug/camcraft-cli`; laidiena būvējums ir `target/release/camcraft-cli`). Tālāk dotie izvades piemēri režīmam bez loga tika iegūti ar 0.18.0 būvējumu no šī repozitorija, no repozitorija saknes mapes, un norādītajās vietās izvade ir saīsināta. Žurnāla rindas (ar laikspiedoliem) ir saīsinātas līdz to ziņojumam.

<a id="open-a-file-in-the-window"></a>

## Faila atvēršana logā

Lai no komandrindas atvērtu vienu failu, izmantojiet darbvirsmas izpildfailu `camcraft-ui`. Tas atver jaunu logu; tas nav saistīts ar tālāk aprakstīto `--ui` savienojumu ar jau atvērtu logu.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Logs pieņem `.stl`, `.obj`, `.step`, `.stp`, Solidcraft oriģinālformāta `.sc` un `.solidcraft` konstrukcijas, kā arī projektus (`.cc` vai vecāku `.camproj` failu). Modelis tiek apstrādāts ar parasto importēšanas komandu; projekts — ar parasto atvēršanas komandu. Opcijas vērtība netiek uzskatīta par faila ceļu.

Ja norādīts vairāk nekā viens fails, nezināms paplašinājums vai ceļš, kas nav fails, tas tiek noraidīts ar ziņojumu (`open refused: ...`), kurā tas ir nosaukts. Logs tik un tā tiek atvērts ar tukšu projektu. Šādi faili netiek pārsūtīti uz jau atvērtu logu. Operētājsistēmā macOS ceļa nodošana bināram failam darbojas; šis palaišanas argumenta ceļš neatbalsta `open -a` failu notikumus.

`camcraft-ui --read-only job.cc` atver projektu tikai lasīšanai. Izmantojiet to piegādātam piemēram, ražošanai nodotam darbam vai atsauces kopijai koplietotā mapē. Izmaiņas veikt varat. Save neraksta pāri atvērtajam failam: tā atver Save As. Izvēlieties citu ceļu, lai ierakstītu savu kopiju un turpinātu to rediģēt. Atvērtā faila izvēle logā Save As tiek noraidīta. Virsrakstjoslā ir redzams **(read-only)**, līdz saglabājat citā failā. Modeļa fails tiek importēts kā parasti, jo importēšana izveido jaunu projektu. Aģents iegūst tādu pašu rezultātu ar MCP rīku `open_project` un `read_only: true`.

## Atvērta loga vadība

Vispirms palaidiet CamCraft. `--ui` režīms nosūta uz šo logu tos pašus [MCP rīkus](@/guide/automate/mcp.md). Katrs izsaukums darbojas ar paša loga dokumentu un atsaukšanas vēsturi: izmaiņas parādās tur, un **Ctrl+Z** tās atsauc. Tas nekad nepārslēdzas uz atsevišķu dokumentu bez loga.

Izmantojiet šādas komandu formas (tā nav ierakstīta izvade):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` parāda procesu ID, versijas un atvērto projektu ceļus no atklāšanas failiem. Pēc loga avārijas var palikt novecojis fails. Ja ir vairāki logi, izvēlieties vienu ar `--window` un tā procesa ID vai atvērtā projekta ceļu. `call` pieņem MCP rīka nosaukumu un neobligātu JSON objektu. Tas izdrukā rīka atbildi. `mcp` savieno aģenta stdio MCP sesiju ar logu; tas neatver citu dokumentu. `script` un `process` nepieņem `--ui`.

- Nav neviena atvērta loga (vai ir tikai novecojuši vai neapstiprināti savienojuma faili): izejas kods 3, nekas netiek izpildīts.
- Vairāki logi bez izvēles vai nederīgi argumenti: izejas kods 2.
- Noraidīts rīka izsaukums: izejas kods 1.
- Logs ir aizņemts ar citu komandu: izejas kods 4. Savienojums vienlaikus apkalpo tikai vienu klientu. Kamēr savienojumu aizņem aktīva komanda (piemēram, ilga `generate`) vai atvērta `--ui mcp` sesija, otrs `call` vai `mcp` savienojums līdz 5 sekundēm gaida sasveicināšanos (handshake), izdrukā `is busy with another call (nothing ran)` ar loga procesa ID un projektu (vai `an unsaved document`) un beidz darbu ar kodu 4. Nogaidiet, līdz aktīvais izsaukums beidzas, un mēģiniet vēlreiz, nevis restartējiet logu vai dzēsiet savienojuma failus.
- Sekmīgs izsaukums: izejas kods 0.

Atklāšana izmanto pašreizējā lietotāja lokālo savienojumu mapi. Nekopīgojiet tās failus: tajos ir savienojuma pilnvara (token). `CAMCRAFT_UI_LINK_DIR` aizstāj šo mapi ar citu. Logam, kas palaists ar `CAMCRAFT_UI_LINK=off`, savienojuma nav.

## Palīdzība un versija

Izmantojiet `camcraft-cli help`, lai redzētu komandu sarakstu, vai pievienojiet komandai `--help`, lai izlasītu tās karodziņus, to neizpildot. `camcraft-cli --ui --help` apraksta atvērta loga režīmu. Tālāk redzamajā vecākajā bez loga režīma izvadē ir 0.18.0 lietošanas ekrāns, nevis pilns pašreizējais komandu saraksts.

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

## Projekta ģenerēšana un apstrāde ar postprocesoru

`process` ielādē projektu (`.cc` vai vecāku `.camproj`), ģenerē tā instrumenta trajektorijas, veic tās pašas pārbaudes, ko Post, un ar `-o` ieraksta NC programmu. Kopā ar `-o` parametrs `--post-option <key=value>` aizstāj vienu postprocesora skripta opciju; vairākām opcijām atkārtojiet to.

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

Bez `-o` tas tikai ģenerē un pārbauda, neko neierakstot (arī šajā gadījumā izejas kods ir 0).

Izvēlieties postprocesoru ar `--cps`: iebūvētu nosaukumu (reģistrjutīgu, kā norādīts tālāk redzamajā kļūdas ziņojumā) vai `.cps` faila ceļu.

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

## Simulācijas uzdevuma eksportēšana

Simulācijas uzdevums (sim job) ir viss, kas simulācijai nepieciešams vienam uzstādījumam: detaļa, sagatave, sagataves nostiprināšanas elementi, instrumenti un katras operācijas plānotā instrumenta trajektorija. Tā ir `camcraft.sim-bundle.v1` mape.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` norāda uzstādījumu, un tas ir nepieciešams, ja projektā to ir vairāk nekā viens. Mapei jābūt jaunai vai tukšai. Instrumenta trajektorijām jābūt ģenerētām un aktuālām: `sim-job` tās neģenerē. Izejas kods: 0 – ierakstīts, 1 – noraidīts, 2 – nepareiza lietošana.

| Fails | Saturs |
|---|---|
| `setup.json` | manifests, darba koordinātu sistēmas nulles punkta sākumpunkts un, ja sagatave ir paralēlskaldnis vai cilindrs, analītiski aprakstīta sagatave |
| `tools.json` | operāciju instrumenti: veids, griezējdaļa, kāts un instrumentu turētājs, kā arī urbja smailes leņķis (`tip_angle_deg`) |
| `part.stl` | detaļa, pagriezta tā, kā tā novietota uzstādījumā |
| `stock.stl` | sagatave, ja tā nav pa asīm orientēts paralēlskaldnis vai vertikāls cilindrs |
| `workholding/NN.stl` | uzstādījuma palīgierīces un darbgalda galds |
| `plan/NN.cl` | katras operācijas griezējinstrumenta centra trajektorija, programmas secībā |

Visi garumi ir milimetros uzstādījuma koordinātu sistēmā, arī plāna Z augstumi. Programmas koordināta ir uzstādījuma koordināta mīnus darba koordinātu sistēmas nulles punkta sākumpunkts.

`sim-job` neko neieraksta un nosauc iemeslu, ja uzdevums nevar atspoguļot patieso stāvokli: novecojusi vai trūkstoša instrumenta trajektorija, nav sagataves vai detaļas, sagatave, kas palikusi no agrāka uzstādījuma, instruments, kas nav ne gala frēze, ne lodveida frēze, ne gala frēze ar noapaļotiem stūriem, ne smails urbis (centrēšanas urbis (spot drill), urbis ar plakanu galu, vītņurbis un pārējie urbumu apstrādes instrumenti tiek noraidīti), virpošanas, loksnes, stieples, sagāzta vai rotācijas operācija, postprocesēts masīvs vai pagriezts vai apvērsts darba koordinātu sistēmas nulles punkts. Uzdevums apraksta ģeometriju un trajektorijas. Tas nav pierādījums, ka programmā nav sadursmju.

<a id="run-a-script"></a>

## Skripta palaišana

`script` izpilda JavaScript uzdevumu (`.js` vai `.camscript` failu), izmantojot `cam` komandas (to tipi aprakstīti `assets/scripts/cam.d.ts`; palaižams paraugs ir `assets/scripts/example-batch.js`). Visas stāvokļa izmaiņas notiek ar tām pašām atsaucamajām komandām kā logā. `cam.log` raksta žurnālā, un skripta pēdējās komandas atbilde tiek izdrukāta JSON formātā uz stdout.

Modeļa un instrumentu bibliotēkas importēšana (`scratch/import.js`):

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

(`cam.log` izdrukā katru argumentu savā rindā.) `importTools` pieņem režīmu `"add"`, `"update"` vai `"replace"`, neobligātu `holders`, neobligātu `format` (`"auto"`, `"camtools"`, `"pathpilot"` vai `"hurco"`) un neobligātu `units` (`"mm"` vai `"inch"`). Arī `exportTools` pieņem neobligātus `format` un `units` (vai atpazīst PathPilot `.csv` un Hurco `.TCM` pēc faila ceļa paplašinājuma). Hurco `.TCM` eksports noraida instrumentu, kura turētājs nenorāda instrumenta garumu no vārpstas bāzes līnijas (šādu instrumentu eksportējiet uz `.camtools`). Pirms bibliotēkas aizstāšanas izlasiet [Instrumenti un instrumentu bibliotēkas](@/guide/set-up/tools.md). Šajā lapā izskaidroti atbalstītie formāti, instrumentu numuri un importēšanas noraidījumi. Ja pašreizējā bibliotēka jāsaglabā, pirms aizstāšanas eksportējiet tās kopiju.

Projekta ģenerēšana un apstrāde ar postprocesoru (`scratch/job.js`):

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

`cam.save()` bez ceļa saglabā, pārrakstot failu, ko atvēra `cam.load`. Tā atsakās to darīt un nosauc failu, ja šis fails diskā ir mainījies pēc ielādes vai pēdējās saglabāšanas. Piemēram, to ir ierakstījis otrs CamCraft logs, `git pull` vai kolēģis koplietotā mapē. Saglabājiet citā ceļā vai aizstājiet failu ar `cam.save(null, { overwrite: true })`.

## Izejas kodi

| Kods | Nozīme | Novērots |
|---|---|---|
| 0 | izdevās: izpilde pabeigta un, izpildot `process`, pārbaude ir sekmīga | visas iepriekšējās izpildes |
| 1 | noraidīts vai neizdevies: noraidīta apstrāde ar postprocesoru, trūkstošs fails, nezināms postprocesora nosaukums, skripta kļūda | tālāk |
| 2 | nepareiza lietošana: komanda nav norādīta vai nav zināma, trūkst argumenta, skripta failu nevar nolasīt vai `--ui` ar vairākiem logiem bez `--window` | tālāk |
| 3 | tikai `--ui`: neviens atvērts logs neatbildēja (vai savienojuma faili ir novecojuši vai neapstiprināti); nekas netika izpildīts | atvērta loga režīms |
| 4 | tikai `--ui`: logs ir aizņemts ar citu izsaukumu; nekas netika izpildīts | atvērta loga režīms |

Atteikumi tiek izdrukāti stderr, un noraidīta postprocesēšana neieraksta failu. Ja postprocesēšanu noraida programmas pārbaude vai brīdinājums, stdout saņem arī vienu JSON rindu: `reason` (stderr teksts) un `findings`. Katram konstatējumam ir `op`, `move`, `kind`, `message` un `blocks_post`, kādus tos sniedz rīks `verify`; programmas pārbaudes problēmai ir arī `gate_kind`. Postprocesora skripta tekstam `kind` ir `null`. Atteikums, kam ir tikai teksts, piemēram, tālāk minētie, neizdrukā JSON.

Ar `-o` komandas `process` JSON atbildē ir `post_findings`: ierakstītās postprocesora izvades brīdinājumi, kuri neko nebloķē. Uzdevuma skriptā `cam.post` tos atgriež kā `findings`, un arī noraidīta `cam.post` kļūdai ir `findings`.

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

Iepriekš redzamā rinda par `script` argumentu rāda pašreizējo tekstu.

Čaulas skriptā pārbaudiet kodu, nevis tekstu: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Aģenta prasmes instalēšana

`camcraft-cli --skill <folder|claude|copilot> install` ieraksta MI aģenta prasmi (skill), kas māca šo komandrindu: režīmus, izejas kodus, piemērus un pilnu palīdzības tekstu. `folder` ieraksta `SKILL.md` mapē, ko norāda `--dir`; `claude` ieraksta `.claude/skills/camcraft-cli/SKILL.md` pašreizējā mapē vai ar `--user` mājas mapē; `copilot` ieraksta `.github/instructions/camcraft-cli.instructions.md` failu. `--force` aizstāj jau esošu prasmes failu.

Instalēšana noraida simbolisko saiti, ja tā ir pati jūsu norādītā mape vai atrodas jebkur zem tās, tostarp nederīgu (dangling) saiti un Windows savienojumpunktu (junction), pat ar `--force`. Diagnostikas ziņojumā ir norādīts saites ceļš. Simboliskā saite virs norādītās mapes ir atļauta, piemēram, `/tmp` sistēmā macOS. `--force` joprojām aizstāj parastu failu.

## Ar postprocesoru izveidotas programmas pārbaude ar camcraft-sim

`camcraft-sim` ir patstāvīga programma. `camcraft-sim check` nolasa postprocesora izveidotu G koda failu un bez loga to izvērtē attiecībā pret sagatavi, instrumentiem, darbgalda apraksta failu un palīgierīcēm. Tās izejas kods ir 0, ja visas pārbaudes ir veiktas un sekmīgas (tam nepieciešams `--start`), 1, ja ievaddati ir nederīgi, 2, ja kāda pārbaude ir nesekmīga (katrā atradumā norādīta tā NC rinda), un 3, ja kāda pārbaude nav izvērtēta.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` un katrs `--fixture` pieņem paralēlskaldni `x0,y0,z0,x1,y1,z1` ar koordinātām mm, programmas pirmā darba koordinātu sistēmas nulles punkta koordinātu sistēmā. `--tools` piesaista katram instrumenta numuram tā diametru mm ar neobligātiem vārdiem: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` un `holder=<diameter>x<length>`, piemēram, `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Vārpstas pārbaude par nesekmīgu atzīst katru padeves, loka vai cikla kustību, kas griež sagatavi, kamēr vārpsta ir apturēta (kopš sākuma nav bijis ne `M3`, ne `M4`, ir bijis `M5` vai instrumenta maiņa); ar `--dialect haas` vītņošanas cikls `G84`, kura apgriezieni ir lielāki par nulli, pats iedarbina vārpstu, tāpēc tā kustību laikā vārpsta griežas, un pēc cikla vārpsta atkal ir apturēta (`G84` bez `S` vārda vai ar `S0`, kā arī `G74` joprojām tiek uzskatīti par griešanu ar apturētu vārpstu); `probe` apzīmē skārientaustu, kas nenoņem sagataves materiālu, un atbrīvo šo instrumentu no šīs pārbaudes. Kustība ar apturētu vārpstu, kas notiek ne tālāk kā aptuveni divu sagataves šūnu attālumā no materiāla bez griezuma, ko sagataves režģis spēj parādīt, tiek norādīta kā neizvērtēta. `--wcs G54=x,y,z` norāda darba koordinātu sistēmas nulles punkta pozīciju darbgalda koordinātās, pa vienai katram nulles punktam no G54 līdz G59. Pārbaude, kurai nepieciešama tāda nulles punkta pozīcija darbgalda koordinātās, ko nenorāda neviens `--wcs`, tiek norādīta kā neizvērtēta. Šī pozīcija ir vieta, kur atrodas vārpstas gals, kad tas ir nulles punkta nullē: pārbaude pieskaita katra instrumenta pilno garumu (skaidrievas, kāts un turētājs). Instruments bez `flute=` vai bez `holder=` tiek norādīts kā neizvērtēts uz darbgalda modeļa, kā arī attiecībā uz Z ass gājiena galu, ja tā gals nav aiz augšējā gājiena gala. Darbgalda apraksta failā bez URDF modeļa katra rinda, kurā G28, G30 vai G53 norāda Z, tiek norādīta kā neizvērtēta: fails nenorāda Z ass suporta gājiena galu. `--cell <mm>` iestata sagataves režģa šūnu; bez tā šūnu nosaka pēc mazākā instrumenta. `--passive-m 10,11` (vai `M10,M11`) nosauc darbgalda M kodus, kas nepārvieto nevienu asi, piemēram, spīļu vai durvju kodus: katrs no tiem tiek paturēts un neko nepārvieto. Kods, ko nolasītājs jau pazīst (M0 līdz M9, M30, M88, M89), kā arī M98 vai M99 tiek noraidīts.

**Taisnas iegremdēšanas.** Pārbaude `entry` nolasa katru taisnu padevi lejup sagatavē. Tā ir nesekmīga, norādot NC rindu, ja instrumentam centrā nav griezējšķautnes vai ja urbums ir dziļāks par skaidrievu. Norādiet instrumentu ar `center-cut` vai `no-center-cut` un ar `flute=` opcijā `--tools`, piemēram, `T1=10:flute=20:no-center-cut`; instrumentam `ball` vārds nav vajadzīgs. Tāda instrumenta iegremdēšana, kuram tie nav norādīti, tiek norādīta kā neizvērtēta. Tāpat tiek norādīta iegremdēšana pie plānas apakšas, malas vai sānu sienas, ko sagataves režģis nevar atšķirt no gaisa, ja instruments to nevarētu veikt; mazāks `--cell` nolasa precīzāk. Arī iegremdēšana pie indeksēta A vai pēc griezuma pie tāda netiek izvērtēta.

Padeve lejup, kas nav taisna, tiek nolasīta tikai vienā gadījumā: tā ir stāvāka par 30 grādiem no horizontāles, un tās instruments norāda `no-center-cut` vai nenorāda nevienu no abiem vārdiem. Šādam instrumentam tā nav slīpā ieiešana, un tā nav arī taisna iegremdēšana. Ja tā ieiet materiālā vai pienāk tam pārāk tuvu, lai sagataves režģis to izšķirtu, tā tiek norādīta kā neizvērtēta, norādot NC rindu. Dažu grādu slīpā ieiešana un G2 vai G3 spirāle netiek nolasītas, un pārbaudes PASS rinda to pasaka.

Pārbaudei jāzina pozīcija, no kuras sākas padeve pa Z: X, Y un Z. Tā nezina nevienu no trim pirms pirmās kustības bez `--start`, kā arī pēc G28, G30 vai G53 kustības darba koordinātu sistēmas nulles punktā bez `--wcs`. Ass atkal ir zināma pēc G0 vai G1 rindas režīmā G90, kas to norāda, un pozīcija ir zināma, kad ir zināmas visas trīs. Padeve pa Z pirms tam tiek norādīta kā neizvērtēta, norādot NC rindu; norādiet `--wcs` un `--start` vai pirms iegremdēšanas norādiet X, Y un Z ātrgaitas kustībās. Arī skārientausts (`probe`), kas ar padevi ieiet tieši materiālā, tiek norādīts kā neizvērtēts, un tam nav vajadzīgs `center-cut` vai `flute=` vārds.

### Pārbaude pret simulācijas uzdevumu

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Ar `--job` sagatave, instrumenti, palīgierīces un darba koordinātu sistēmas nulles punkts tiek ņemti no viena uzstādījuma simulācijas uzdevuma, tāpēc `--stock`, `--tools` un `--fixture` tiek noraidīti. `--job` pieņem arī pašu `.cc` vai `.camproj` projektu, kopā ar `--setup`, ja projektā ir vairāki uzstādījumi: `camcraft-cli`, kas atrodas tajā pašā mapē, kur `camcraft-sim`, ieraksta uzdevumu pagaidu mapē, kura pēc tam tiek izdzēsta.

Pārbaude noraida programmu, kas lieto citu darba koordinātu sistēmas nulles punktu nekā uzdevums, vai `G10`, `G52` vai `G92`. Tā nevērtē to, ko uzdevums nenorāda precīzi, un to arī paziņo: sagatavi, kas dota kā režģis, instrumentu bez pilnīga turētāja un uzdevumu bez palīgierīcēm vai ar nepilnīgu palīgierīču sarakstu (darbgalda galds bez palīgierīces modeļa ir šāds saraksts). Palīgierīce, kuras režģis nav noslēgts, tiek vērtēta kā tās aptverošais paralēlskaldnis.

Urbis griež ar savu smailes konusu katrā tā fiksētā cikla urbšanas solī ar urbja izvilkšanu. Ātrajā pārvietošanā, kas iet taisni uz augšu, urbis tiek rēķināts ar šo konusu, tāpēc izvilkšana no urbuma ir brīva. Visās pārējās ātrajās pārvietošanās tiek rēķināts pilns urbja diametrs līdz pat tā galam, tāpēc var tikt ziņots par materiālu, kuram smaile netrāpītu, piemēram, ātrajā pārvietošanā atpakaļ lejup izurbtā urbumā. Gadījums, kad apturēta darbvārpsta tikai pieskaras izurbtam urbumam, netiek vērtēts. Instruments, kuram failā `tools.json` nav norādīts veids, tiek vērtēts kā gala, sfēriskā vai rādiusa frēze, un piezīmē tas tiek nosaukts.

Pārbaude `entry` darbojas arī ar uzdevumu. Uzdevuma urbis griež ar centru. Cita veida instrumentam uzdevums to nenorāda, tāpēc tā taisnā iegremdēšana materiālā tiek norādīta kā neizvērtēta.

Sekmīga pārbaude **nenozīmē**, ka programma atbilst uzdevumā plānotajām instrumenta trajektorijām vai ka tā nesabojā detaļu: ne viens, ne otrs netiek salīdzināts.

Vecākā CLFile sagataves simulācija bez grafiskās saskarnes tagad ir `camcraft-sim cl`. `camcraft-sim cl --help` un `camcraft-sim check --help` izdrukā katras komandas opcijas.

**Dialekti.** `--dialect` ir viens no šiem: `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` vai `carvera`, vai arī `--post` to pārņem no postprocesora. Ir pievienoti šādi nolasītāja noteikumi:

- `P` pie `G84` ir aiztures laiks vītņotā urbuma apakšā FANUC dialektā (tā cikla P mērvienības milisekundēs), Tormach dialektā un LinuxCNC dialektā (sekundēs). Aiztures laiks saglabājas visā urbumu sērijā, tāpat kā citu ciklu aiztures laiks, un vītņurbja kustība nemainās. Visi pārējie dialekti joprojām noraida `P` pie `G84`, norādot rindu. Nosaukums `linuxcnc` agrāk atbilda vienkāršajam `rs274` nolasītājam. Tātad LinuxCNC dialekts nolasa vītņurbja ciklu, ko raksta `linuxcnc.cps`, un Tormach dialekts nolasa atpakaļ `tormach.cps` vītņurbja izvadi.
- `G97` tiek nolasīts LinuxCNC, Tormach un FANUC dialektā, kur `S` paliek apgriezienos minūtē, bet pārējos tiek noraidīts, nosaucot šo kodu. `G92.1` tiek nolasīts RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG un Carvera dialektā un noraidīts FANUC un Haas dialektā. Nolasītājs pārbauda `G92.1` attiecībā pret citiem 0. grupas vārdiem, kā arī ierakstu ar diviem darbvārpstas režīma vārdiem. `G96`, `G92`, `G92.2` un `G92.3` tiek noraidīti, nosaucot attiecīgo kodu. Carvera dialektā ass vārdi atiestatīšanas ierakstā neizraisa kustību, un atiestatīšanas ieraksts ar tieši norādītu kustības kodu tiek noraidīts. Tāpēc sākuma daļa, ko raksta LinuxCNC postprocesors, tiek nolasīta pilnībā.

**A ass ar pagriešanu noteiktā leņķī.** `--indexed-a +X` (vai `-X` pretējam virzienam) norāda, ka darbgaldam ir A ass ap X, kas iet caur darba koordinātu sistēmas nulles punkta Y0 Z0, tāpat kā CamCraft 4. ass operācijās. A vārds, kas ierakstā ir viens pats (G0, G1 vai bez kustības koda), pagriež detaļu un nepārvieto nevienu instrumenta punktu; G91 pieskaita leņķi esošajam. Jauns pagrieziena leņķis sāk jaunu posmu. `--stock` norāda sagatavi pie A0. Griezumi, kas izpildīti A leņķī, kurš nav 0, tiek vērtēti attiecībā pret sagatavi un turētāja noteikumu detaļas koordinātu sistēmā (atradumā ir rakstīts, piemēram, "part frame, A90" (detaļas koordinātu sistēma)), kā arī attiecībā pret X, Y un Z ass gājienu pēc to vārdiem programmā. Palīgierīces un darbgalda modelis attiecībā uz tiem netiek vērtēti, un pagriezts posms, kurā lietotais nulles punkts pa Y vai Z atšķiras no tā nulles punkta, attiecībā pret kuru ir norādīta sagatave, sagataves pārbaudē tiek nosaukts kā nevērtēts. Ar rindas norādi tiek noraidīts ieraksts, kurā A vārds ir kopā ar X, Y vai Z, loka vārdu, instrumenta maiņu vai plaknes, mērvienību vai griezējinstrumenta kompensācijas vārdu, loks vai fiksētais cikls leņķī, kas nav 0, kā arī jebkurš B vai C vārds.

**URDF darbgalda modelis.** `--machine <file.mch>` nolasa darbgalda apraksta failu. Ja šajā failā ir norādīts `kinematics.default.urdf`, darbgalda modelis tiek veidots no URDF faila, kas tiek nolasīts no `.mch` faila mapes, bet tā režģi – no URDF faila mapes. Ielādētājs pieņem kastes, cilindra, sfēras un STL vai OBJ režģa posmus, pārrēķina metrus uz mm un radiānus uz grādiem un novieto modeli pēc ass burta. Ja URDF fails vai režģis trūkst, nav nolasāms vai nav derīgs, notiek atteikums ar izejas kodu 1, un nekad netiek izmantots ģenerētais modelis kā rezerves variants; `.mch` bez `urdf` saglabā ģenerēto modeli. Darbgalda paša sastāvdaļu sadursmju pārbaude notiek ar URDF ķermeņiem un vērtē katru kustību kā pārvilkšanu, un atradumā tiek nosaukts pirmais saskares punkts. Darbgalda apraksta faila `travel` joprojām ir programmas robeža. Kustība aiz URDF savienojuma atdures neiztur pārbaudi, un tas tiek ziņots ar rindas norādi kā mehāniskās robežas pārsniegšana, un nekas netiek automātiski ierobežots līdz robežai. Ja URDF robeža nesakrīt ar darbgalda apraksta failu, tiek parādīta piezīme.

## Aģentu serveris

`camcraft-cli mcp` palaiž Model Context Protocol serveri, kas AI aģentam darbojas caur stdio; `--connect <host:port>` izveido tiltu uz darbojošos logu, kas palaists ar `--mcp-port`. Iepriekšējie piemēri to neaptver.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
