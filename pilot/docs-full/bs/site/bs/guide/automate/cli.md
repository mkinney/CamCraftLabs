+++
title = "Komandna linija"
description = "Obrađujte projekte i skripte bez prozora ili šaljite MCP pozive pokrenutom prozoru."
weight = 1
aliases = ["guide/cli/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

`camcraft-cli` se obično pokreće bez prozora: iste naredbe i iste provjere prije ispisa iz postprocesora kao u prozoru, bez korisničkog interfejsa. S `--ui` umjesto toga upravlja postojećim prozorom. Izgradite ga kako je prikazano u [Instalacija](@/guide/getting-started/install.md) (debug verzija je `target/debug/camcraft-cli`; release verzija je `target/release/camcraft-cli`). Primjeri izlaza bez prozora u nastavku pokrenuti su s verzijom 0.18.0 izgrađenom iz ovog repozitorija, iz korijena repozitorija, a izlaz je skraćen gdje je to naznačeno. Redovi dnevnika (s vremenskim oznakama) skraćeni su na svoju poruku.

<a id="open-a-file-in-the-window"></a>

## Otvaranje datoteke u prozoru

Desktop izvršnu datoteku `camcraft-ui` koristite za otvaranje jedne datoteke iz komandne linije. Time se pokreće novi prozor; to je odvojeno od veze `--ui` s postojećim prozorom, opisane u nastavku.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Prozor prihvata `.stl`, `.obj`, `.step`, `.stp`, izvorne Solidcraft konstrukcije `.sc` i `.solidcraft` te projekte (`.cc` ili stariju datoteku `.camproj`). Model prolazi kroz uobičajenu naredbu za uvoz; projekat prolazi kroz uobičajenu naredbu za otvaranje. Vrijednost neke opcije ne tretira se kao putanja datoteke.

Više od jedne datoteke, nepoznata ekstenzija ili putanja koja nije datoteka odbijaju se, a poruka (`open refused: ...`) ih navodi po nazivu. Prozor se i tada pokreće s praznim projektom. Ovo ne prosljeđuje datoteke već pokrenutom prozoru. Na macOS-u prosljeđivanje putanje binarnoj datoteci radi; ovaj put preko argumenta pri pokretanju ne podržava događaje otvaranja datoteka naredbom `open -a`.

`camcraft-ui --read-only job.cc` otvara projekat samo za čitanje. Koristite to za isporučeni primjer, pušteni posao ili referentnu kopiju u dijeljenoj fascikli. Možete praviti izmjene. Save ne prepisuje otvorenu datoteku: otvara Save As. Odaberite drugu putanju da zapišete vlastitu kopiju i nastavite je uređivati. Odabir otvorene datoteke u Save As se odbija. Naslovna traka prikazuje **(read-only)** dok ne spremite u drugu datoteku. Datoteka modela uvozi se kao i obično, jer uvoz pravi novi projekat. Agent dobija isti rezultat pomoću MCP alata `open_project` i `read_only: true`.

## Upravljanje pokrenutim prozorom

Prvo pokrenite CamCraft. Način rada `--ui` šalje iste [MCP alate](@/guide/automate/mcp.md) tom prozoru. Svaki poziv izvršava se na vlastitom dokumentu prozora i njegovoj historiji poništavanja: promjene se pojavljuju tamo, a **Ctrl+Z** ih poništava. Nikada se ne prebacuje na zaseban dokument bez prozora.

Koristite ove oblike naredbi (ovo nije snimljeni izlaz):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` ispisuje ID-ove procesa, verzije i putanje otvorenih projekata iz datoteka za otkrivanje. Prozor koji se srušio može ostaviti zastarjelu datoteku. Ako ima više prozora, odaberite jedan pomoću `--window` i njegovog ID-a procesa ili putanje otvorenog projekta. `call` prima ime MCP alata i neobavezni JSON objekt. Ispisuje odgovor alata. `mcp` povezuje agentovu stdio MCP sesiju s prozorom; ne pokreće drugi dokument. `script` i `process` ne prihvataju `--ui`.

- Nema pokrenutog prozora (ili postoje samo zastarjele ili nepotvrđene datoteke veze): izlazni kod 3, ništa se ne izvršava.
- Više prozora bez odabira ili neispravni argumenti: izlazni kod 2.
- Odbijen poziv alata: izlazni kod 1.
- Prozor zauzet drugom naredbom: izlazni kod 4. Veza opslužuje samo jednog klijenta istovremeno. Dok aktivna naredba (npr. dugotrajni `generate`) ili otvorena sesija `--ui mcp` drži vezu, druga `call` ili `mcp` veza čeka do 5 sekundi na uspostavu veze (handshake), ispisuje `is busy with another call (nothing ran)` s ID-om procesa prozora i projektom (ili `an unsaved document`) i završava s kodom 4. Sačekajte da aktivni poziv završi i pokušajte ponovo, umjesto da ponovo pokrećete prozor ili brišete datoteke veze.
- Uspješan poziv: izlazni kod 0.

Otkrivanje koristi lokalni folder veze trenutnog korisnika. Nemojte dijeliti njegove datoteke: one sadrže token za povezivanje. `CAMCRAFT_UI_LINK_DIR` zamjenjuje taj folder drugim. Prozor pokrenut s `CAMCRAFT_UI_LINK=off` nema vezu.

## Pomoć i verzija

Koristite `camcraft-cli help` za popis naredbi ili dodajte `--help` naredbi da pročitate njene zastavice bez pokretanja. `camcraft-cli --ui --help` opisuje način rada s otvorenim prozorom. Stariji snimak izlaza bez prozora u nastavku prikazuje ekran s uputama za upotrebu verzije 0.18.0, a ne potpun trenutni popis naredbi.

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

## Generisanje projekta i obrada postprocesorom

`process` učitava projekat (`.cc` ili stariji `.camproj`), generiše njegove putanje alata, izvršava iste provjere kao Post i, uz `-o`, zapisuje NC program. Uz `-o`, `--post-option <key=value>` zamjenjuje jednu opciju skripte postprocesora; za više opcija ponovite ga.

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

Bez `-o` samo generiše i provjerava, bez zapisivanja ičega (i ovdje je izlazni kod 0).

Postprocesor odaberite pomoću `--cps`: ugrađeno ime (razlikuju se velika i mala slova, kako je navedeno u grešci niže) ili putanja datoteke `.cps`.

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

## Izvoz posla za simulaciju

Posao za simulaciju je ono što je simulaciji potrebno za jednu postavku: dio, pripremak, stezanje obratka, alati i planirana putanja alata svake operacije. To je direktorij `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` imenuje postavku i potreban je kada projekat ima više od jedne. Direktorij mora biti nov ili prazan. Putanje alata moraju biti generisane i ažurne: `sim-job` ih ne generiše. Izlazni kod: 0 zapisano, 1 odbijeno, 2 pogrešna upotreba.

| Datoteka | Sadržaj |
|---|---|
| `setup.json` | manifest, koordinatni početak nulte tačke radnog predmeta i, za kvadar ili valjak, analitički pripremak |
| `tools.json` | alati operacija: vrsta, rezni dio, drška i držač alata te ugao vrha burgije (`tip_angle_deg`) |
| `part.stl` | dio, okrenut onako kako ga drži postavka |
| `stock.stl` | pripremak, kada nije kvadar poravnat s osama ni uspravan valjak |
| `workholding/NN.stl` | stezne naprave postavke i radni stol mašine |
| `plan/NN.cl` | putanja središta reznog alata za svaku operaciju, redoslijedom programa |

Sve dužine su u milimetrima u koordinatnom sistemu postavke, uključujući Z visine plana. Koordinata programa je koordinata postavke umanjena za koordinatni početak nulte tačke radnog predmeta.

`sim-job` ne zapisuje ništa i navodi razlog kada posao ne može iskazati tačno stanje: zastarjela putanja alata ili putanja koja nedostaje, nema pripremka ili dijela, pripremak preostao iz ranije postavke, alat koji nije prstasto, kugličasto ili torusno glodalo niti šiljata burgija (zabušivač, burgija s ravnim dnom, ureznik i ostali alati za rupe se odbijaju), operacija tokarenja, obrade lima, rezanja žicom, nagnuta operacija ili operacija s obrtnom osom, niz u izlazu postprocesora ili zarotirana ili preokrenuta nulta tačka radnog predmeta. Posao navodi geometriju i putanje. On nije dokaz da je program bez sudara.

<a id="run-a-script"></a>

## Pokretanje skripte

`script` pokreće JavaScript posao (datoteku `.js` ili `.camscript`) putem naredbi `cam` (tipovi su definisani u `assets/scripts/cam.d.ts`; primjer koji se može pokrenuti je `assets/scripts/example-batch.js`). Svaka promjena stanja ide kroz iste naredbe koje se mogu poništiti kao i u prozoru. `cam.log` piše u dnevnik, a odgovor posljednje naredbe skripte ispisuje se kao JSON na stdout.

Uvezite model i biblioteku alata (`scratch/import.js`):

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

(`cam.log` ispisuje svaki argument u zasebnom redu.) `importTools` prima način `"add"`, `"update"` ili `"replace"`, neobavezni `holders`, neobavezni `format` (`"auto"`, `"camtools"`, `"pathpilot"` ili `"hurco"`) i neobavezni `units` (`"mm"` ili `"inch"`). `exportTools` također prima neobavezne `format` i `units` (ili prepoznaje PathPilot `.csv` i Hurco `.TCM` prema ekstenziji u putanji datoteke). Hurco `.TCM` izvoz odbija alat čiji držač alata ne navodi dužinu od mjerne linije vretena (takav alat izvezite u `.camtools`). Prije zamjene biblioteke pročitajte [Alati i biblioteke alata](@/guide/set-up/tools.md). Ta stranica objašnjava podržane formate, brojeve alata i odbijanja pri uvozu. Ako trebate zadržati trenutnu biblioteku, prije zamjene izvezite njenu kopiju.

Generišite projekat i obradite ga postprocesorom (`scratch/job.js`):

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

`cam.save()` bez putanje sprema preko datoteke koju je otvorio `cam.load`. Odbija spremanje i navodi datoteku kada je ta datoteka na disku promijenjena nakon učitavanja ili posljednjeg spremanja. Na primjer, zapisao ju je drugi CamCraft prozor, `git pull` ili kolega u dijeljenom folderu. Spremite na drugu putanju ili zamijenite datoteku pomoću `cam.save(null, { overwrite: true })`.

## Izlazni kodovi

| Kod | Značenje | Uočeno |
|---|---|---|
| 0 | uspjelo: izvršavanje je završeno i, za `process`, provjera je prošla | sva gornja pokretanja |
| 1 | odbijeno ili neuspjelo: odbijena obrada postprocesorom, datoteka koja nedostaje, nepoznato ime postprocesora, greška skripte | niže |
| 2 | pogrešna upotreba: nema naredbe ili je nepoznata, nedostaje argument, datoteka skripte se ne može pročitati ili `--ui` s više prozora bez `--window` | niže |
| 3 | samo `--ui`: nijedan pokrenuti prozor nije odgovorio (ili su datoteke veze zastarjele ili nepotvrđene); ništa nije izvršeno | način rada s otvorenim prozorom |
| 4 | samo `--ui`: prozor je zauzet drugim pozivom; ništa nije izvršeno | način rada s otvorenim prozorom |

Odbijanja se ispisuju na stderr, a odbijeni postprocesor ne zapisuje nijednu datoteku. Kada provjera NC programa ili upozorenje odbije postprocesor, na stdout se ispisuje i jedan JSON red: `reason` (tekst sa stderr) i `findings`. Svaki nalaz ima `op`, `move`, `kind`, `message` i `blocks_post`, onako kako ih daje alat `verify`; problem provjere NC programa ima i `gate_kind`. `kind` je `null` za tekst iz skripte postprocesora. Odbijanje koje ima samo tekst, kao ona u nastavku, ne ispisuje JSON.

Uz `-o`, JSON odgovor za `process` ima `post_findings`: upozorenja postprocesora za datoteku koja je zapisana, a koja ne blokiraju ništa. U skripti posla `cam.post` vraća ih kao `findings`, a greška odbijenog `cam.post` također ima `findings`.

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

Gornji red o argumentima za `script` prikazuje trenutni tekst.

U shell skripti provjeravajte izlazni kod, a ne tekst: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instaliranje vještine za agenta

`camcraft-cli --skill <folder|claude|copilot> install` zapisuje vještinu za AI agenta koja podučava ovu komandnu liniju: načine rada, izlazne kodove, primjere i potpun tekst pomoći. `folder` zapisuje `SKILL.md` u folder koji imenuje `--dir`; `claude` zapisuje `.claude/skills/camcraft-cli/SKILL.md` u trenutni folder, ili u matični folder uz `--user`; `copilot` zapisuje datoteku `.github/instructions/camcraft-cli.instructions.md`. `--force` zamjenjuje datoteku vještine koja već postoji.

Instalacija odbija simboličku vezu na folderu koji navedete ili bilo gdje ispod njega, uključujući viseću vezu i Windows junction, čak i uz `--force`. Dijagnostička poruka navodi putanju veze. Simbolička veza iznad navedenog foldera je dozvoljena, kao što je `/tmp` na macOS-u. `--force` i dalje zamjenjuje običnu datoteku.

## Provjera programa iz postprocesora pomoću camcraft-sim

`camcraft-sim` je samostalan program. `camcraft-sim check` ponovo čita G-kod datoteku iz postprocesora i ocjenjuje je prema pripremku, alatima, datoteci s opisom mašine i steznim napravama, bez prozora. Izlazni kod je 0 kada je svaka provjera izvršena i prošla (za to je potreban `--start`), 1 za neispravan ulaz, 2 kada neka provjera nije prošla (svaki nalaz navodi svoj NC red) i 3 kada neka provjera nije ocijenjena.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` i svaki `--fixture` primaju kvadar `x0,y0,z0,x1,y1,z1` u mm, u koordinatnom sistemu prve nulte tačke radnog predmeta u NC programu. `--tools` dodjeljuje svakom broju alata njegov prečnik u mm, uz neobavezne riječi: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` i `holder=<diameter>x<length>`, na primjer `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Provjera vretena ocjenjuje kao neuspješan svaki pomak posmakom, lučni pomak ili pomak ciklusa koji reže pripremak dok vreteno stoji (nema `M3` ni `M4` od početka, nakon `M5` ili nakon izmjene alata); uz `--dialect haas`, ciklus urezivanja navoja `G84` s brzinom većom od nule sam pokreće vreteno, pa se pri njegovim pomacima vreteno okreće, a nakon ciklusa vreteno je ponovo zaustavljeno (`G84` bez riječi `S` ili s `S0`, kao i `G74`, i dalje se računaju kao rezovi sa zaustavljenim vretenom); `probe` označava dodirnu sondu, koja ne uklanja materijal obratka, i izuzima taj alat. Pomak sa zaustavljenim vretenom koji prolazi na udaljenosti od najviše približno dvije ćelije pripremka od materijala obratka, bez reza koji mreža pripremka može prikazati, navodi se kao neocijenjen. `--wcs G54=x,y,z` zadaje mašinski položaj nulte tačke radnog predmeta, po jedan za svaku nultu tačku radnog predmeta od G54 do G59. Provjera kojoj je potreban mašinski položaj nulte tačke radnog predmeta koji nijedan `--wcs` ne zadaje navodi se kao neocijenjena. Taj položaj je mjesto nosa vretena kada je ono u nuli te nulte tačke: provjera dodaje cijelu dužinu svakog alata (rezni dio, dršku i držač alata). Alat bez `flute=` ili `holder=` navodi se kao neocijenjen na modelu mašine, a također i u odnosu na kraj hoda ose Z tamo gdje njegov vrh nije prošao gornji kraj hoda. Kod datoteke mašine bez URDF modela svaki red u kojem G28, G30 ili G53 navodi Z navodi se kao neocijenjen: datoteka ne daje kraj hoda Z klizača. `--cell <mm>` postavlja ćeliju mreže pripremka; bez njega se ćelija određuje prema najmanjem alatu. `--passive-m 10,11` (ili `M10,M11`) navodi M-kodove mašine koji ne pomiču nijednu osu, kao što su oni za stegu ili vrata: svaki od njih se zadržava i ne pomiče ništa. Kod koji čitač već poznaje (M0 do M9, M30, M88, M89), kao i M98 ili M99, odbijaju se.

**Pravolinijska uranjanja.** Provjera `entry` čita svaki pravolinijski posmak naniže u pripremak. Ona ne prolazi, uz navođenje NC reda, kada alat nema reznu ivicu u sredini ili kada je rupa dublja od reznog dijela. Alat opišite s `center-cut` ili `no-center-cut` i s `flute=` u `--tools`, na primjer `T1=10:flute=20:no-center-cut`; alatu `ball` nije potrebna nikakva riječ. Uranjanje alatom koji ih ne navodi navodi se kao neocijenjeno. Isto vrijedi za uranjanje kod tankog dna, ruba ili stijenke koje mreža pripremka ne može razlikovati od zraka, kada alat to uranjanje ne bi mogao izvesti; manji `--cell` čita preciznije. Uranjanje pri indeksiranoj osi A, ili nakon reza pri njoj, također se ne ocjenjuje.

Posmak naniže koji nije pravolinijski čita se samo u jednom slučaju: strmiji je od 30 stepeni u odnosu na horizontalu, a njegov alat navodi `no-center-cut` ili nijednu od te dvije riječi. Za takav alat to nije ulaz pod uglom, a nije ni pravolinijsko uranjanje. Tamo gdje ulazi u materijal obratka, ili mu prilazi preblizu za mrežu pripremka, navodi se kao neocijenjen, uz NC red. Ulaz pod uglom od nekoliko stepeni i G2 ili G3 spirala ne čitaju se, i PASS red provjere to navodi.

Provjera mora znati položaj s kojeg počinje posmak duž Z: X, Y i Z. Nijedno od ta tri ne zna prije prvog pomaka bez `--start`, kao ni nakon pomaka G28, G30 ili G53 u nultoj tački radnog predmeta bez `--wcs`. Osa je ponovo poznata nakon G0 ili G1 reda u G90 koji je navodi, a položaj je poznat kada su poznate sve tri. Posmak duž Z prije toga navodi se kao neocijenjen, uz NC red; zadajte `--wcs` i `--start` ili navedite X, Y i Z u brzim hodovima prije uranjanja. Dodirna sonda (`probe`) koja se posmakom kreće pravo u materijal obratka također se navodi kao neocijenjena, i nije joj potrebna riječ `center-cut` ni `flute=`.

### Provjera prema poslu za simulaciju

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Uz `--job` pripremak, alati, stezne naprave i nulta tačka radnog predmeta preuzimaju se iz simulacijskog posla (sim job) jedne postavke, pa se `--stock`, `--tools` i `--fixture` odbijaju. `--job` prihvata i sam `.cc` ili `.camproj` projekat, uz `--setup` kada projekat ima više postavki: `camcraft-cli` iz istog foldera u kojem je `camcraft-sim` upisuje posao u privremeni folder, koji se zatim uklanja.

Provjera odbija program koji koristi drugu nultu tačku radnog predmeta od one u poslu, ili `G10`, `G52` ili `G92`. Ne ocjenjuje ono što posao ne navodi tačno i to prijavljuje: pripremak zadan kao mreža, alat bez potpunog držača alata te posao bez steznih naprava ili s nepotpunim popisom steznih naprava (takav popis je i radni stol mašine bez modela stezne naprave). Stezna naprava čija mreža nije zatvorena ocjenjuje se kao njen granični kvadar.

Rez burgije računa se s konusom njenog vrha, kroz svaki korak bušenja s izvlačenjem (peck) u njenom fiksnom ciklusu. Brzi hod koji ide pravo gore uzima burgiju s tim konusom, pa je izvlačenje iz rupe slobodno. Svaki drugi brzi hod uzima puni promjer burgije sve do njenog vrha, pa može prijaviti materijal koji bi vrh promašio, na primjer pri brzom hodu natrag dolje u izbušenu rupu. Zaustavljeno vreteno koje samo dodiruje izbušenu rupu ne ocjenjuje se. Alat za koji u `tools.json` nije navedena vrsta ocjenjuje se kao prstasto, kuglasto ili torusno glodalo, a napomena ga navodi po imenu.

Provjera `entry` izvršava se i za posao. Burgija iz posla reže u sredini. Posao to ne navodi za alat druge vrste, pa se njegovo pravolinijsko uranjanje u materijal obratka navodi kao neocijenjeno.

Uspješna provjera **ne** znači da program odgovara planiranim putanjama alata iz posla, niti da ne zarezuje dio: nijedno od toga se ne upoređuje.

Starija simulacija pripremka iz CLFile datoteke bez prozora (headless) sada je `camcraft-sim cl`. `camcraft-sim cl --help` i `camcraft-sim check --help` ispisuju opcije svake od njih.

**Dijalekti.** `--dialect` je jedan od sljedećih: `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` ili `carvera`, ili ga `--post` preuzima iz postprocesora. Dodana su ova pravila čitača:

- `P` na `G84` je vrijeme čekanja na dnu rupe s urezanim navojem u FANUC dijalektu (u milisekundama jedinice P njegovog ciklusa), Tormach dijalektu i LinuxCNC dijalektu (u sekundama). To vrijeme čekanja ostaje na snazi kroz niz rupa, kao vrijeme čekanja u drugim ciklusima, a kretnja urezivanja se ne mijenja. Svaki drugi dijalekt i dalje odbija `P` na `G84`, uz navođenje linije. Naziv `linuxcnc` ranije je bio preslikan na obični čitač `rs274`. Tako LinuxCNC dijalekt čita ciklus urezivanja koji ispisuje `linuxcnc.cps`, a Tormach dijalekt učitava natrag izlaz urezivanja iz `tormach.cps`.
- `G97` se čita u dijalektima LinuxCNC, Tormach i FANUC, gdje `S` ostaje u rpm, a u ostalima se odbija uz navođenje njegovog naziva. `G92.1` se čita u dijalektima RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG i Carvera, a odbija se u dijalektima FANUC i Haas. Čitač provjerava `G92.1` u odnosu na ostale riječi grupe 0, kao i rečenicu s dvije riječi načina rada vretena. `G96`, `G92`, `G92.2` i `G92.3` odbijaju se uz navođenje naziva. Na Carvera dijalektu riječi osa u rečenici za poništavanje (reset) ne izazivaju kretanje, a rečenica za poništavanje s izričitim kodom kretanja se odbija. Zato se uvodni dio programa koji ispisuje LinuxCNC postprocesor učitava natrag u cijelosti.

**A osa sa zakretanjem na zadani ugao.** `--indexed-a +X` (ili `-X` za obrnuti smjer) navodi da mašina ima A osu oko X kroz Y0 Z0 nulte tačke radnog predmeta, kao u operacijama 4. ose u CamCraftu. Riječ A koja je sama u rečenici (G0, G1 ili bez koda kretanja) zakreće dio i ne pomjera nijednu tačku alata; uz G91 ona se dodaje na ugao zakreta. Novi ugao zakreta započinje novi odjeljak. `--stock` zadaje pripremak pri A0. Rezne kretnje pri uglu A različitom od 0 ocjenjuju se prema pripremku i pravilu držača alata u koordinatnom sistemu dijela (nalaz navodi, na primjer, "part frame, A90"), te prema hodu po X, Y i Z na vrijednostima njihovih riječi u programu. Stezne naprave i model mašine ne ocjenjuju se za te kretnje, a indeksirani odjeljak čija se nulta tačka radnog predmeta po Y ili Z razlikuje od one za pripremak navodi se kao neocijenjen u provjeri pripremka. Uz navođenje linije odbija se: rečenica koja uz riječ A ima X, Y ili Z, riječ luka, izmjenu alata ili riječ za ravan, jedinice ili kompenzaciju radijusa alata; luk ili fiksni ciklus pri uglu zakreta različitom od 0; kao i svaka riječ B ili C.

**URDF model mašine.** `--machine <file.mch>` čita datoteku mašine. Kada ta datoteka navodi `kinematics.default.urdf`, model mašine gradi se iz URDF datoteke, koja se čita iz foldera datoteke `.mch`, a njene mreže iz foldera URDF datoteke. Učitavač prihvata članke (links) u obliku kvadra, valjka, kugle te STL ili OBJ mreže, pretvara metre u mm i radijane u stepene i postavlja model prema slovima osa. URDF datoteka ili mreža koja nedostaje, ne može se pročitati ili je neispravna dovodi do odbijanja s izlaznim kodom 1 i nikada se ne prelazi na generisani model; `.mch` bez `urdf` zadržava generisani model. Provjera sudara dijelova mašine radi na URDF tijelima i ocjenjuje svaku kretnju po cijelom prostoru koji tijela pri njoj prebrišu, a nalaz navodi prvu tačku dodira. `travel` iz datoteke mašine ostaje programska granica. Kretnja preko graničnika URDF zgloba prijavljuje se kao greška, uz navođenje linije, kao mehanička granica, i nijedna vrijednost se ne svodi na graničnu. URDF granica koja se ne slaže s datotekom mašine daje napomenu.

## Server za agente

`camcraft-cli mcp` pokreće Model Context Protocol server na stdio za AI agenta; `--connect <host:port>` premošćuje vezu do aktivnog prozora koji je pokrenut sa `--mcp-port`. Gornji primjeri ga ne obuhvataju.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
