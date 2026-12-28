+++
title = "Linia de comandă"
description = "Procesați proiecte și scripturi fără fereastră sau trimiteți apeluri MCP către o fereastră în execuție."
weight = 1
aliases = ["guide/cli/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

`camcraft-cli` rulează în mod normal headless: aceleași comenzi și aceeași barieră de post-procesare ca în fereastră, fără interfață grafică. Cu `--ui`, controlează în schimb o fereastră existentă. Compilați-l așa cum se arată în [Instalare](@/guide/getting-started/install.md) (o versiune de depanare este `target/debug/camcraft-cli`; o versiune finală este `target/release/camcraft-cli`). Exemplele de ieșire headless de mai jos au fost rulate cu versiunea compilată 0.18.0 din acest depozit, din rădăcina depozitului, iar ieșirea este scurtată acolo unde se menționează. Liniile de jurnal (marcajele de timp) sunt reduse la mesajul lor.

<a id="open-a-file-in-the-window"></a>

## Deschiderea unui fișier în fereastră

Folosiți executabilul pentru desktop `camcraft-ui` pentru a deschide un fișier din linia de comandă. Acesta pornește o fereastră nouă; este un lucru separat de conexiunea `--ui` la o fereastră existentă, descrisă mai jos.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Fereastra acceptă `.stl`, `.obj`, `.step`, `.stp`, modelele native Solidcraft `.sc` și `.solidcraft`, precum și proiecte (`.cc` sau un fișier mai vechi `.camproj`). Un model trece prin comanda normală de import; un proiect trece prin comanda normală de deschidere. Valoarea unei opțiuni nu este tratată drept cale de fișier.

Mai multe fișiere, o extensie necunoscută sau o cale care nu indică un fișier sunt refuzate, iar un mesaj le numește (`open refused: ...`). Fereastra pornește totuși cu un proiect gol. Acest mecanism nu trimite fișiere către o fereastră care rulează deja. Pe macOS, transmiterea căii către fișierul binar funcționează; evenimentele de fișier `open -a` nu sunt acceptate de această cale prin argumente la pornire.

`camcraft-ui --read-only job.cc` deschide proiectul doar pentru citire. Folosiți această comandă pentru un exemplu livrat, o lucrare lansată în fabricație sau o copie de referință dintr-un folder partajat. Puteți face modificări. Save nu scrie peste fișierul deschis: deschide Save As. Alegeți o altă cale pentru a scrie propria copie și a continua să o editați. Alegerea fișierului deschis în Save As este refuzată. Bara de titlu afișează **(read-only)** până când salvați într-un alt fișier. Un fișier de model este importat ca de obicei, deoarece un import creează un proiect nou. Un agent obține același rezultat cu instrumentul MCP `open_project` și `read_only: true`.

## Controlul unei ferestre în execuție

Porniți mai întâi CamCraft. Modul `--ui` trimite aceleași [instrumente MCP](@/guide/automate/mcp.md) către acea fereastră. Fiecare apel rulează pe documentul și istoricul de anulare proprii ale ferestrei: modificările apar acolo, iar **Ctrl+Z** le anulează. Nu trece niciodată, ca alternativă, la un document headless separat.

Folosiți aceste forme ale comenzii (nu sunt ieșiri capturate):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` listează ID-urile proceselor, versiunile și căile proiectelor deschise din fișierele de descoperire. O fereastră care s-a închis neașteptat din cauza unei erori poate lăsa în urmă un fișier învechit. Când există mai multe ferestre, alegeți una cu `--window` și ID-ul procesului sau calea proiectului deschis. `call` primește numele unui instrument MCP și, opțional, un obiect JSON. Afișează răspunsul instrumentului. `mcp` face puntea dintre sesiunea MCP stdio a unui agent și fereastră; nu pornește un alt document. `script` și `process` nu acceptă `--ui`.

- Nicio fereastră în execuție (sau doar fișiere de legătură învechite ori neconfirmate): ieșire 3, fără să se fi executat nimic.
- Mai multe ferestre fără o selecție sau argumente nevalide: ieșire 2.
- Un apel de instrument refuzat: ieșire 1.
- O fereastră ocupată cu altă comandă: ieșire 4. Legătura servește câte un singur client. Cât timp o comandă activă (de exemplu un `generate` de durată) sau o sesiune `--ui mcp` deschisă ocupă legătura, o a doua conexiune `call` sau `mcp` așteaptă până la 5 secunde pentru handshake, afișează `is busy with another call (nothing ran)` împreună cu ID-ul procesului și proiectul ferestrei (sau `an unsaved document`) și se încheie cu ieșire 4. Așteptați să se termine apelul activ și reîncercați, în loc să reporniți fereastra sau să ștergeți fișierele de legătură.
- Un apel reușit: ieșire 0.

Descoperirea folosește folderul local de legături al utilizatorului curent. Nu partajați fișierele din el: conțin tokenul de conectare. `CAMCRAFT_UI_LINK_DIR` înlocuiește acel folder. O fereastră pornită cu `CAMCRAFT_UI_LINK=off` nu are legătură.

## Ajutor și versiune

Folosiți `camcraft-cli help` pentru lista de comenzi sau adăugați `--help` la o comandă pentru a-i citi opțiunile fără a o executa. `camcraft-cli --ui --help` descrie modul cu fereastră activă. Captura headless mai veche de mai jos arată ecranul de utilizare din 0.18.0, nu lista completă a comenzilor actuale.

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

## Generarea și post-procesarea unui proiect

`process` încarcă un proiect (`.cc` sau un `.camproj` mai vechi), îi generează traseele sculei, execută aceleași verificări ca Post și, cu `-o`, scrie programul NC. Cu `-o`, `--post-option <key=value>` suprascrie o opțiune a scriptului de post-procesor; repetați-o pentru mai multe opțiuni.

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

Fără `-o` doar generează și verifică, fără să scrie nimic (și aici ieșire 0).

Alegeți post-procesorul cu `--cps`: un nume integrat (se face distincție între majuscule și minuscule, așa cum apare în eroarea de mai jos) sau calea unui fișier `.cps`.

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

## Exportul unei lucrări de simulare

O lucrare de simulare conține ce îi trebuie unei simulări pentru o amplasare: piesa, semifabricatul, elementele de prindere a piesei, sculele și traseul planificat al sculei pentru fiecare operație. Este un director `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` indică amplasarea și este necesar când proiectul are mai multe. Directorul trebuie să fie nou sau gol. Traseele sculei trebuie să fie generate și actuale: `sim-job` nu generează. Ieșire: 0 scris, 1 refuzat, 2 eroare de utilizare.

| Fișier | Conținut |
|---|---|
| `setup.json` | manifestul, originea work offset-ului și, pentru un paralelipiped sau un cilindru, semifabricatul analitic |
| `tools.json` | sculele operațiilor: tipul, partea așchietoare, coada și portscula, precum și unghiul inclus la vârf al unui burghiu (`tip_angle_deg`) |
| `part.stl` | piesa, orientată așa cum este fixată în amplasare |
| `stock.stl` | semifabricatul, când nu este un paralelipiped aliniat cu axele sau un cilindru vertical |
| `workholding/NN.stl` | dispozitivele de prindere ale amplasării respective și masa mașinii |
| `plan/NN.cl` | traseul centrului frezei pentru fiecare operație, în ordinea din program |

Toate lungimile sunt în milimetri, în sistemul de coordonate al amplasării, inclusiv înălțimile Z din plan. O coordonată de program este o coordonată din amplasare minus originea work offset-ului.

`sim-job` nu scrie nimic și indică motivul atunci când lucrarea nu poate reda fidel realitatea: un traseu al sculei învechit sau lipsă, lipsa semifabricatului sau a piesei, semifabricat rămas dintr-o amplasare anterioară, o sculă alta decât o freză-deget, o freză sferică sau o freză toroidală ori un burghiu cu vârf ascuțit (un burghiu de punctat, un burghiu cu fund plat, un tarod și celelalte scule pentru găuri sunt refuzate), o operație de strunjire, pe tablă, cu fir, înclinată sau cu axă rotativă, o multiplicare post-procesată ori un work offset rotit sau răsturnat. O lucrare descrie geometria și traseele. Nu este o dovadă că programul este lipsit de coliziuni.

<a id="run-a-script"></a>

## Rularea unui script

`script` rulează o lucrare JavaScript (un fișier `.js` sau `.camscript`) prin verbele `cam` (cu tipurile definite în `assets/scripts/cam.d.ts`; un exemplu care poate fi rulat este `assets/scripts/example-batch.js`). Orice modificare a modelului de lucru trece prin aceleași comenzi anulabile ca în fereastră. `cam.log` scrie în jurnal, iar răspunsul ultimului verb din script este afișat ca JSON pe stdout.

Importul unui model și al unei biblioteci de scule (`scratch/import.js`):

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

(`cam.log` afișează fiecare argument pe un rând separat.) `importTools` primește modul `"add"`, `"update"` sau `"replace"`, opțional `holders`, opțional `format` (`"auto"`, `"camtools"`, `"pathpilot"` sau `"hurco"`) și opțional `units` (`"mm"` sau `"inch"`). `exportTools` primește, de asemenea, opțional `format` și `units` (sau detectează PathPilot `.csv` și Hurco `.TCM` după extensia din cale). Un export Hurco `.TCM` refuză o sculă a cărei portsculă nu declară lungimea de referință (gauge length) (exportați o astfel de sculă în `.camtools`). Citiți [Scule și biblioteci de scule](@/guide/set-up/tools.md) înainte de a înlocui o bibliotecă. Pagina respectivă explică formatele acceptate, numărul sculei și refuzurile la import. Exportați o copie înainte de înlocuire dacă trebuie să păstrați biblioteca actuală.

Generarea și post-procesarea unui proiect (`scratch/job.js`):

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

`cam.save()` fără o cale salvează peste fișierul pe care l-a deschis `cam.load`. Refuză, și numește fișierul, când acel fișier de pe disc s-a modificat după încărcare sau după ultima salvare. De exemplu, l-a scris o a doua fereastră CamCraft, un `git pull` sau un coleg într-un folder partajat. Salvați într-o altă cale sau înlocuiți fișierul cu `cam.save(null, { overwrite: true })`.

## Coduri de ieșire

| Cod | Semnificație | Observat în |
|---|---|---|
| 0 | reușit: rularea s-a încheiat și, pentru `process`, verificarea a trecut | toate rulările de mai sus |
| 1 | refuzat sau eșuat: o post-procesare refuzată, un fișier lipsă, un nume de post-procesor necunoscut, o eroare de script | mai jos |
| 2 | eroare de utilizare: nicio comandă sau o comandă necunoscută, un argument lipsă, un fișier script care nu poate fi citit sau `--ui` cu mai multe ferestre și fără `--window` | mai jos |
| 3 | numai `--ui`: nicio fereastră în execuție nu a răspuns (sau fișierele de legătură sunt învechite ori neconfirmate); nu s-a executat nimic | modul cu fereastră activă |
| 4 | numai `--ui`: fereastra este ocupată cu alt apel; nu s-a executat nimic | modul cu fereastră activă |

Refuzurile sunt afișate pe stderr, iar o post-procesare refuzată nu scrie niciun fișier. Când poarta de verificare a programului sau un avertisment refuză post-procesarea, pe stdout se scrie și o linie JSON: `reason` (textul de pe stderr) și `findings`. Fiecare constatare are `op`, `move`, `kind`, `message` și `blocks_post`, așa cum le dă instrumentul `verify`; o problemă a porții de verificare are și `gate_kind`. `kind` este `null` pentru un text al scriptului post-procesorului. Un refuz care are numai un text, cum sunt cele de mai jos, nu afișează JSON.

Cu `-o`, răspunsul JSON al `process` are `post_findings`: avertismentele post-procesării care a fost scrisă, care nu blochează nimic. Într-un script de lucrare, `cam.post` le returnează ca `findings`, iar eroarea unui `cam.post` refuzat are și ea `findings`.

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

Linia de mai sus despre argumentul comenzii `script` arată textul actual.

Într-un script shell, testați codul, nu textul: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instalarea skill-ului pentru agent

`camcraft-cli --skill <folder|claude|copilot> install` scrie un skill pentru un agent AI care îl învață această linie de comandă: modurile, codurile de ieșire, exemple și textul complet de ajutor. `folder` scrie `SKILL.md` în folderul indicat de `--dir`; `claude` scrie `.claude/skills/camcraft-cli/SKILL.md` în folderul curent sau, cu `--user`, în folderul personal; `copilot` scrie un fișier `.github/instructions/camcraft-cli.instructions.md`. `--force` înlocuiește un fișier de skill care există deja.

Instalarea refuză o legătură simbolică dacă folderul pe care îl indicați este el însuși o astfel de legătură sau dacă aceasta se află oriunde sub el, inclusiv o legătură ruptă și o joncțiune Windows, chiar și cu `--force`. Mesajul de diagnostic indică calea legăturii. O legătură simbolică deasupra folderului indicat este permisă, de exemplu `/tmp` pe macOS. `--force` înlocuiește în continuare un fișier obișnuit.

## Verificarea cu camcraft-sim a unui program post-procesat

`camcraft-sim` este un program de sine stătător. `camcraft-sim check` citește înapoi un fișier G-code post-procesat și îl evaluează în raport cu semifabricatul, sculele, fișierul mașinii și dispozitivele de prindere, fără o fereastră. Codul său de ieșire este 0 când fiecare verificare a fost executată și a trecut (pentru aceasta este necesar `--start`), 1 pentru date de intrare greșite, 2 când o verificare a eșuat (fiecare constatare indică linia sa NC) și 3 când o verificare nu a fost evaluată.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` și fiecare `--fixture` primesc un paralelipiped `x0,y0,z0,x1,y1,z1` în mm, în sistemul de coordonate al primului work offset din program. `--tools` asociază fiecărui număr al sculei diametrul său în mm, cu cuvinte opționale: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` și `holder=<diameter>x<length>`, de exemplu `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Verificarea arborelui principal respinge fiecare mișcare de avans, de arc sau de ciclu care așchiază semifabricatul în timp ce arborele principal este oprit (niciun `M3` sau `M4` de la start, un `M5` sau o schimbare de sculă); cu `--dialect haas`, un ciclu de tarodare `G84` cu o turație peste zero pornește el însuși arborele principal, deci mișcările lui rotesc arborele principal, iar după ciclu arborele principal este din nou oprit (un `G84` fără cuvânt `S` sau cu `S0`, precum și un `G74`, contează în continuare ca așchieri cu arborele principal oprit); `probe` marchează un palpator, care nu îndepărtează semifabricat, și exceptează acea sculă. O mișcare cu arborele principal oprit care trece la o distanță de cel mult aproximativ două celule ale grilei semifabricatului față de material, fără o așchiere pe care grila semifabricatului să o poată arăta, este indicată ca neevaluată. `--wcs G54=x,y,z` dă poziția în coordonatele mașinii a unui work offset, câte una pentru fiecare offset de la G54 la G59. O verificare care are nevoie de poziția în coordonatele mașinii a unui offset pe care niciun `--wcs` nu o dă este indicată ca neevaluată. Poziția este locul nasului arborelui principal atunci când acesta este la zeroul offsetului: verificarea adaugă întreaga lungime a fiecărei scule (canal elicoidal, coadă și portsculă). O sculă fără `flute=` sau fără `holder=` este indicată ca neevaluată pe modelul mașinii, precum și la limita de cursă pe Z atunci când vârful ei nu trece de limita superioară. Pe un fișier de mașină fără model URDF, fiecare linie în care G28, G30 sau G53 declară un Z este indicată ca neevaluată: fișierul nu dă limita de cursă a saniei Z. `--cell <mm>` stabilește celula grilei semifabricatului; fără el, celula se determină după cea mai mică sculă. `--passive-m 10,11` (sau `M10,M11`) indică codurile M ale mașinii care nu mișcă nicio axă, cum ar fi o bridă sau o ușă: fiecare este păstrat și nu mișcă nimic. Un cod pe care modulul de citire a programului îl cunoaște deja (M0 până la M9, M30, M88, M89), precum și M98 sau M99, sunt refuzate.

**Pătrunderi drepte.** Verificarea `entry` citește fiecare avans drept în jos în semifabricat. Ea respinge mișcarea, indicând linia NC, când scula nu are tăiș în centru sau când gaura este mai adâncă decât canalul elicoidal. Declarați scula cu `center-cut` sau `no-center-cut` și cu `flute=` în `--tools`, de exemplu `T1=10:flute=20:no-center-cut`; o sculă `ball` nu are nevoie de niciun cuvânt. O pătrundere a unei scule care nu le declară este indicată ca neevaluată. La fel și o pătrundere într-un fund subțire, într-o margine sau într-un perete pe care grila semifabricatului nu le poate deosebi de aer, atunci când scula nu ar putea-o executa; o valoare `--cell` mai mică citește mai fin. Nici o pătrundere la un A indexat sau după o așchiere la un astfel de A nu este evaluată.

Un avans în jos care nu este drept este citit într-un singur caz: este mai abrupt de 30 de grade față de orizontală, iar scula sa declară `no-center-cut` sau niciunul dintre cele două cuvinte. Pentru o astfel de sculă, aceasta nu este o rampă și nu este o pătrundere dreaptă. Unde intră în material sau prea aproape de el pentru grila semifabricatului, mișcarea este indicată ca neevaluată, cu linia NC. O rampă de câteva grade și o elice G2 sau G3 nu sunt citite, iar linia PASS a verificării spune acest lucru.

Verificarea trebuie să cunoască poziția de la care pornește un avans de-a lungul axei Z: X, Y și Z. Nu cunoaște niciuna dintre cele trei înaintea primei mișcări fără `--start` și după o mișcare G28, G30 sau G53 într-un work offset fără `--wcs`. O axă este din nou cunoscută după o linie G0 sau G1 în G90 care o declară, iar poziția este cunoscută când toate trei sunt cunoscute. Un avans de-a lungul axei Z înainte de aceasta este indicat ca neevaluat, cu linia NC; dați `--wcs` și `--start` sau declarați X, Y și Z în deplasări rapide înaintea pătrunderii. Un palpator (`probe`) care avansează drept în material este, de asemenea, indicat ca neevaluat și nu are nevoie de niciun cuvânt `center-cut` sau `flute=`.

### Verificarea față de o lucrare de simulare

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Cu `--job`, semifabricatul, sculele, dispozitivele de prindere și work offset vin din lucrarea de simulare a unei amplasări, așa că `--stock`, `--tools` și `--fixture` sunt refuzate. `--job` primește și proiectul `.cc` sau `.camproj` însuși, cu `--setup` când proiectul are mai multe amplasări: `camcraft-cli` din același dosar ca `camcraft-sim` scrie lucrarea într-un dosar temporar, care este șters.

Verificarea refuză un program care folosește alt work offset decât cel al lucrării sau `G10`, `G52` ori `G92`. Ea nu evaluează ceea ce lucrarea nu declară exact și spune acest lucru: un semifabricat dat ca un caroiaj, o sculă fără o portsculă completă și o lucrare fără dispozitive de prindere sau cu o listă de dispozitive de prindere incompletă (masa mașinii fără model de dispozitiv de prindere este o astfel de listă). Un dispozitiv de prindere al cărui caroiaj nu este închis este evaluat ca paralelipipedul său încadrator.

Așchierea cu un burghiu se face cu conul său de vârf, la fiecare pas de găurire în trepte al ciclului său fix. O deplasare rapidă care urcă drept citește burghiul cu acel con, deci retragerea dintr-o gaură este liberă. Orice altă deplasare rapidă citește diametrul complet al burghiului până la vârf, deci poate raporta material pe care vârful l-ar ocoli, de exemplu o deplasare rapidă înapoi în jos într-o gaură deja găurită. Un arbore principal oprit care doar atinge o gaură găurită nu este evaluat. O sculă fără tip declarat în `tools.json` este evaluată ca o freză-deget, o freză sferică sau o freză toroidală, iar o notă o numește.

Verificarea `entry` rulează și pe o lucrare. Un burghiu din lucrare execută așchiere în centru. Lucrarea nu declară acest lucru pentru o sculă de alt tip, așa că pătrunderea ei dreaptă în material este indicată ca neevaluată.

O verificare trecută **nu** spune că programul corespunde traseelor planificate ale lucrării sau că nu deteriorează piesa: niciuna dintre acestea nu este comparată.

Simularea headless mai veche a semifabricatului pentru un CLFile este acum `camcraft-sim cl`. `camcraft-sim cl --help` și `camcraft-sim check --help` afișează opțiunile fiecăreia.

**Dialecte.** `--dialect` este unul dintre `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` sau `carvera`, ori `--post` îl preia dintr-un post-procesor. Au fost adăugate aceste reguli pentru cititor:

- Un `P` pe `G84` este temporizarea la fundul găurii tarodate în dialectul FANUC (în milisecundele unității P a ciclului său), în dialectul Tormach și în dialectul LinuxCNC (în secunde). Temporizarea rămâne activă pe toată seria de găuri, ca temporizarea celorlalte cicluri, iar o mișcare de tarodare nu se modifică. Orice alt dialect refuză în continuare `P` pe `G84`, cu indicarea liniei. Numele `linuxcnc` corespundea înainte cititorului simplu `rs274`. Astfel, dialectul LinuxCNC citește ciclul de tarodare pe care îl scrie `linuxcnc.cps`, iar dialectul Tormach citește înapoi ieșirea de tarodare a lui `tormach.cps`.
- `G97` este citit în dialectele LinuxCNC, Tormach și FANUC, unde `S` rămâne în rpm, și este refuzat în celelalte, cu menționarea numelui său. `G92.1` este citit în dialectele RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG și Carvera și este refuzat în dialectele FANUC și Haas. Cititorul verifică `G92.1` față de celelalte cuvinte din grupa 0, precum și o frază cu două cuvinte de mod al arborelui principal. `G96`, `G92`, `G92.2` și `G92.3` sunt refuzate, cu menționarea numelui lor. Pe Carvera, cuvintele de axă dintr-o frază de resetare nu produc nicio mișcare, iar o frază de resetare cu un cod de mișcare explicit este refuzată. Prin urmare, preambulul pe care îl scrie post-procesorul LinuxCNC este citit înapoi în întregime.

**O axă A cu divizare.** `--indexed-a +X` (sau `-X` pentru sensul inversat) declară că mașina are o axă A în jurul lui X, care trece prin Y0 Z0 ale work offset-ului, așa cum au operațiile pe a 4-a axă din CamCraft. Un cuvânt A singur într-o frază (G0, G1 sau fără cod de mișcare) rotește piesa și nu mișcă niciun punct al sculei; G91 adaugă la unghiul de divizare. O nouă divizare începe o nouă secțiune. `--stock` definește semifabricatul la A0. Mișcările de așchiere la o divizare A diferită de 0 sunt evaluate față de semifabricat și de regula portsculei în sistemul de coordonate al piesei (o constatare indică, de exemplu, "part frame, A90" (sistemul piesei)), precum și față de cursa X, Y și Z la cuvintele lor din program. Dispozitivele de prindere și modelul mașinii nu sunt evaluate pentru aceste mișcări, iar o secțiune cu divizare al cărei work offset diferă în Y sau Z de cel al semifabricatului este indicată ca neevaluată în verificarea semifabricatului. O frază care are un cuvânt A alături de X, Y sau Z, de un cuvânt de arc, de schimbare a sculei, de plan, de unități sau de compensare a razei sculei, un arc sau un ciclu fix la o divizare diferită de 0, ori orice cuvânt B sau C, este refuzată, cu indicarea liniei.

**Un model de mașină URDF.** `--machine <file.mch>` citește fișierul mașinii. Când acel fișier declară `kinematics.default.urdf`, modelul mașinii este construit din fișierul URDF, care este citit din folderul fișierului `.mch`, iar caroiajele sale din folderul fișierului URDF. Încărcătorul acceptă elemente rigide (link) de tip cutie, cilindru, sferă și caroiaj STL sau OBJ, convertește metrii în mm și radianii în grade și poziționează modelul după litera axei. Un fișier URDF sau un caroiaj lipsă, care nu poate fi citit sau nevalid duce la refuz cu codul de ieșire 1 și nu se revine niciodată la modelul generat; un `.mch` fără `urdf` păstrează modelul generat. Verificarea coliziunilor componentelor mașinii rulează pe corpurile URDF și evaluează fiecare mișcare ca pe o baleiere, iar o constatare indică primul punct de contact. `travel` din fișierul mașinii rămâne limita programului. O mișcare dincolo de opritorul unei articulații URDF eșuează ca limită mecanică, cu indicarea liniei, și nicio valoare nu este plafonată. O limită URDF care nu concordă cu fișierul mașinii generează o notă.

## Server pentru agenți

`camcraft-cli mcp` pornește un server Model Context Protocol pe stdio pentru un agent AI; `--connect <host:port>` face puntea către o fereastră în execuție, pornită cu `--mcp-port`. Acesta nu este acoperit de exemplele de mai sus.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
