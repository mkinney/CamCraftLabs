+++
title = "Naredbeni redak"
description = "Obrađujte projekte i skripte bez prozora ili šaljite MCP pozive pokrenutom prozoru."
weight = 1
aliases = ["guide/cli/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

`camcraft-cli` se obično izvodi bez grafičkog sučelja (headless): iste naredbe i ista provjera prije postprocesiranja kao u prozoru, bez korisničkog sučelja. S opcijom `--ui` umjesto toga upravlja postojećim prozorom. Izgradite ga kako je prikazano u odjeljku [Instalacija](@/guide/getting-started/install.md) (debug verzija je `target/debug/camcraft-cli`; release verzija je `target/release/camcraft-cli`). Primjeri izlaza bez grafičkog sučelja u nastavku pokrenuti su s verzijom 0.18.0 izgrađenom iz ovog repozitorija, iz korijena repozitorija, a izlaz je skraćen ondje gdje je to naznačeno. Redci dnevnika (s vremenskim oznakama) skraćeni su na samu poruku.

<a id="open-a-file-in-the-window"></a>

## Otvaranje datoteke u prozoru

Pomoću izvršne datoteke za stolno računalo `camcraft-ui` otvorite jednu datoteku iz naredbenog retka. Time se pokreće novi prozor; to je odvojeno od veze `--ui` s postojećim prozorom opisane u nastavku.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Prozor prihvaća `.stl`, `.obj`, `.step`, `.stp`, izvorne Solidcraft konstrukcije `.sc` i `.solidcraft` te projekte (`.cc` ili stariju datoteku `.camproj`). Model prolazi kroz uobičajenu naredbu za uvoz; projekt prolazi kroz uobičajenu naredbu za otvaranje. Vrijednost neke opcije ne tretira se kao putanja datoteke.

Više od jedne datoteke, nepoznata ekstenzija ili putanja koja nije datoteka odbijaju se uz poruku koja ih navodi po imenu (`open refused: ...`). Prozor se svejedno pokreće s praznim projektom. Time se datoteke ne prosljeđuju već pokrenutom prozoru. Na sustavu macOS prosljeđivanje putanje binarnoj datoteci radi; događaji otvaranja datoteka putem `open -a` nisu podržani ovim načinom preko argumenta pri pokretanju.

`camcraft-ui --read-only job.cc` otvara projekt samo za čitanje. Upotrijebite to za isporučeni primjer, izdani posao ili referentnu kopiju u dijeljenoj mapi. Možete unositi izmjene. Save ne prepisuje otvorenu datoteku: otvara Save As. Odaberite drugu putanju da biste zapisali vlastitu kopiju i nastavili je uređivati. Odabir otvorene datoteke u Save As bit će odbijen. Na naslovnoj traci piše **(read-only)** dok ne spremite u drugu datoteku. Datoteka modela uvozi se kao i obično, jer uvoz stvara novi projekt. Agent dobiva isti rezultat pomoću MCP alata `open_project` i `read_only: true`.

## Upravljanje pokrenutim prozorom

Najprije pokrenite CamCraft. Način rada `--ui` šalje iste [MCP alate](@/guide/automate/mcp.md) tom prozoru. Svaki poziv izvršava se nad vlastitim dokumentom i poviješću poništavanja tog prozora: promjene se prikazuju ondje, a **Ctrl+Z** ih poništava. Nikada ne prelazi na zaseban dokument bez prozora.

Upotrijebite ove oblike naredbi (ovo nije snimljeni ispis):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` ispisuje ID-ove procesa, verzije i putanje otvorenih projekata iz datoteka za otkrivanje. Prozor koji se srušio može ostaviti zastarjelu datoteku. Ako ima više prozora, odaberite jedan s pomoću `--window` i njegova ID-a procesa ili putanje otvorenog projekta. `call` prima naziv MCP alata i neobavezni JSON objekt. Ispisuje odgovor alata. `mcp` premošćuje agentovu stdio MCP sesiju prema prozoru; ne pokreće drugi dokument. `script` i `process` ne primaju `--ui`.

- Nema pokrenutog prozora (ili postoje samo zastarjele ili nepotvrđene datoteke veze): izlazni kod 3, ništa se ne pokreće.
- Više prozora bez odabira ili neispravni argumenti: izlazni kod 2.
- Odbijen poziv alata: izlazni kod 1.
- Prozor je zauzet drugom naredbom: izlazni kod 4. Veza istodobno poslužuje samo jednog klijenta. Dok aktivna naredba (npr. dugotrajni `generate`) ili otvorena sesija `--ui mcp` drži vezu, druga veza `call` ili `mcp` čeka do 5 sekundi na rukovanje (handshake), ispisuje `is busy with another call (nothing ran)` s ID-om procesa i projektom tog prozora (ili `an unsaved document`) i završava s kodom 4. Pričekajte da aktivni poziv završi i pokušajte ponovno umjesto da ponovno pokrećete prozor ili brišete datoteke veze.
- Uspješan poziv: izlazni kod 0.

Otkrivanje koristi lokalnu mapu veza trenutačnog korisnika. Nemojte dijeliti njezine datoteke: sadrže token za povezivanje. `CAMCRAFT_UI_LINK_DIR` zamjenjuje tu mapu drugom. Prozor pokrenut uz `CAMCRAFT_UI_LINK=off` nema vezu.

## Pomoć i verzija

Upotrijebite `camcraft-cli help` za popis naredbi ili dodajte `--help` naredbi kako biste pročitali njezine zastavice bez pokretanja naredbe. `camcraft-cli --ui --help` opisuje način rada s otvorenim prozorom. Stariji ispis iz rada bez prozora u nastavku prikazuje zaslon s uputama za upotrebu verzije 0.18.0, a ne cijeli trenutačni popis naredbi.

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

## Generiranje i postprocesiranje projekta

`process` učitava projekt (`.cc` ili stariji `.camproj`), generira njegove putanje alata, izvodi iste provjere kao Post i, uz `-o`, zapisuje NC program. Uz `-o`, `--post-option <key=value>` nadjačava jednu opciju skripte postprocesora; ponovite ga za više opcija.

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

Bez `-o` samo generira i provjerava te ništa ne zapisuje (i tada je izlazni kod 0).

Postprocesor odaberite s pomoću `--cps`: ugrađeni naziv (razlikuju se velika i mala slova, kako je navedeno u pogrešci u nastavku) ili putanja datoteke `.cps`.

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

## Izvoz simulacijskog zadatka

Simulacijski zadatak sadrži ono što je simulaciji potrebno za jedno stezanje: dio, pripremak, stezni pribor, alate i planiranu putanju alata svake operacije. To je direktorij `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` imenuje stezanje i potreban je kada projekt ima više od jednoga. Direktorij mora biti nov ili prazan. Putanje alata moraju biti generirane i ažurne: `sim-job` ih ne generira. Izlazni kod: 0 zapisano, 1 odbijeno, 2 pogrešna upotreba.

| Datoteka | Sadržaj |
|---|---|
| `setup.json` | manifest, ishodište nultočke obratka i, za kvadar ili valjak, analitički opisan pripremak |
| `tools.json` | alati operacija: vrsta, rezni dio, drška i držač alata te puni vršni kut svrdla (`tip_angle_deg`) |
| `part.stl` | dio, okrenut onako kako ga drži stezanje |
| `stock.stl` | pripremak, kada nije kvadar poravnat s osima ni uspravni valjak |
| `workholding/NN.stl` | naprave tog stezanja i radni stol stroja |
| `plan/NN.cl` | putanja alata po središtu reznog alata za svaku operaciju, redoslijedom iz programa |

Sve su duljine u milimetrima u koordinatnom sustavu stezanja, uključujući Z visine plana. Koordinata u programu jest koordinata stezanja umanjena za ishodište nultočke obratka.

`sim-job` ne zapisuje ništa i navodi razlog kada zadatak ne može vjerno prikazati stvarno stanje: zastarjela ili nepostojeća putanja alata, nema pripremka ili dijela, pripremak preostao od prethodnog stezanja, alat koji nije prstasto, kuglasto ili torusno glodalo ni šiljasto svrdlo (zabušivač, svrdlo s ravnim dnom, ureznik i ostali alati za provrte odbijaju se), operacija tokarenja, obrade lima, obrade žicom, obrade s nagnutom osi ili s rotacijskom osi, postprocesirani niz ili zakrenuta ili preokrenuta nultočka obratka. Zadatak navodi geometriju i putanje alata. On nije dokaz da u programu nema sudara.

<a id="run-a-script"></a>

## Pokretanje skripte

`script` izvršava JavaScript zadatak (datoteku `.js` ili `.camscript`) putem glagola `cam` (tipovi su definirani u `assets/scripts/cam.d.ts`; primjer koji se može pokrenuti jest `assets/scripts/example-batch.js`). Svaka promjena stanja prolazi kroz iste naredbe s mogućnošću poništavanja kao i u prozoru. `cam.log` zapisuje u dnevnik, a odgovor posljednjeg glagola skripte ispisuje se kao JSON na stdout.

Uvoz modela i biblioteke alata (`scratch/import.js`):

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

(`cam.log` ispisuje svaki argument u zasebnom retku.) `importTools` prima način `"add"`, `"update"` ili `"replace"`, neobavezni `holders`, neobavezni `format` (`"auto"`, `"camtools"`, `"pathpilot"` ili `"hurco"`) i neobavezni `units` (`"mm"` ili `"inch"`). `exportTools` također prima neobavezne `format` i `units` (ili prepoznaje PathPilot `.csv` i Hurco `.TCM` po nastavku u putanji). Izvoz u Hurco `.TCM` odbija alat za čiji držač alata nije navedena duljina od mjerne linije vretena (gauge length) (takav alat izvezite u `.camtools`). Prije zamjene biblioteke pročitajte [Alati i biblioteke alata](@/guide/set-up/tools.md). Na toj su stranici objašnjeni podržani formati, brojevi alata i razlozi odbijanja uvoza. Kada trebate zadržati trenutačnu biblioteku, izvezite njezinu kopiju prije zamjene.

Generiranje i postprocesiranje projekta (`scratch/job.js`):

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

`cam.save()` bez putanje sprema preko datoteke koju je otvorio `cam.load`. Odbija spremanje i navodi datoteku ako se ta datoteka na disku promijenila nakon učitavanja ili posljednjeg spremanja. Na primjer, zapisao ju je drugi CamCraft prozor, `git pull` ili kolega u dijeljenoj mapi. Spremite na drugu putanju ili zamijenite datoteku s pomoću `cam.save(null, { overwrite: true })`.

## Izlazni kodovi

| Kod | Značenje | Opaženo |
|---|---|---|
| 0 | uspjelo: izvođenje je završilo i, za `process`, verifikacija je prošla | sva izvođenja iznad |
| 1 | odbijeno ili neuspjelo: odbijeno postprocesiranje, datoteka koja nedostaje, nepoznat naziv postprocesora, pogreška u skripti | u nastavku |
| 2 | pogrešna upotreba: nema naredbe ili je nepoznata, argument nedostaje, datoteka skripte nije čitljiva ili `--ui` uz više prozora i bez `--window` | u nastavku |
| 3 | samo `--ui`: nijedan pokrenuti prozor nije odgovorio (ili su datoteke veze zastarjele ili nepotvrđene); ništa se nije pokrenulo | način rada s otvorenim prozorom |
| 4 | samo `--ui`: prozor je zauzet drugim pozivom; ništa se nije pokrenulo | način rada s otvorenim prozorom |

Odbijanja se ispisuju na stderr, a odbijeno postprocesiranje ne zapisuje datoteku. Kada provjera cijelog NC programa (program gate) ili upozorenje odbije postprocesiranje, stdout dobiva i jedan JSON redak: `reason` (tekst sa stderr) i `findings`. Svaki nalaz ima `op`, `move`, `kind`, `message` i `blocks_post`, kako ih daje alat `verify`; problem iz provjere programa ima i `gate_kind`. `kind` je `null` za tekst iz skripte postprocesora. Odbijanje koje ima samo tekst, poput onih u nastavku, ne ispisuje JSON.

Uz `-o` JSON odgovor naredbe `process` sadrži `post_findings`: upozorenja zapisanog postprocesiranja, koja ništa ne blokiraju. U skripti posla `cam.post` ih vraća kao `findings`, a i pogreška odbijenog poziva `cam.post` ima `findings`.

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

Redak o argumentu naredbe `script` iznad prikazuje trenutačni tekst.

U shell skripti provjeravajte izlazni kod, a ne tekst: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instalacija vještine za agenta

`camcraft-cli --skill <folder|claude|copilot> install` zapisuje vještinu za AI agenta koja ga poučava ovom naredbenom retku: načine rada, izlazne kodove, primjere i cijeli tekst pomoći. `folder` zapisuje `SKILL.md` u mapu koju imenuje `--dir`; `claude` zapisuje `.claude/skills/camcraft-cli/SKILL.md` u trenutačnu mapu ili, uz `--user`, u osobnu (home) mapu; `copilot` zapisuje datoteku `.github/instructions/camcraft-cli.instructions.md`. `--force` zamjenjuje datoteku vještine koja već postoji.

Instalacija odbija simboličku poveznicu na mjestu mape koju navedete ili bilo gdje ispod nje, uključujući prekinutu poveznicu i Windows spoj (junction), čak i uz `--force`. Dijagnostička poruka navodi putanju poveznice. Simbolička poveznica iznad navedene mape dopuštena je, na primjer `/tmp` na macOS-u. `--force` i dalje zamjenjuje običnu datoteku.

## Provjera postprocesiranog programa s pomoću camcraft-sim

`camcraft-sim` je samostalni program. `camcraft-sim check` ponovno učitava G-code datoteku koju je izradio postprocesor i ocjenjuje je na temelju pripremka, alata, datoteke s opisom stroja i naprava, bez prozora. Izlazni kod je 0 kada je svaka provjera izvedena i prošla (za to je potreban `--start`), 1 za neispravan ulaz, 2 kada neka provjera nije prošla (svaki nalaz navodi svoj NC redak) i 3 kada neka provjera nije ocijenjena.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` i svaki `--fixture` primaju kvadar `x0,y0,z0,x1,y1,z1` u mm, u koordinatnom sustavu prve nultočke obratka u NC programu. `--tools` svakom broju alata pridružuje njegov promjer u mm, uz neobavezne riječi: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` i `holder=<diameter>x<length>`, na primjer `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Provjera vretena prijavljuje kao neuspjeh svaki pomak posmakom, kružni luk ili pomak ciklusa koji reže pripremak dok vreteno stoji (ako od početka, od `M5` ili od izmjene alata nije bilo `M3` ni `M4`); uz `--dialect haas`, ciklus urezivanja navoja `G84` s brzinom vrtnje većom od nule sam pokreće vreteno, pa se pri njegovim pomacima vreteno vrti, a nakon ciklusa vreteno se ponovno zaustavlja (`G84` bez riječi `S` ili sa `S0`, kao i `G74`, i dalje se računaju kao rezanje dok vreteno stoji); `probe` označava mjernu sondu, koja ne uklanja materijal pripremka, i izuzima taj alat. Pomak dok vreteno stoji koji prolazi unutar približno dvije ćelije pripremka od materijala, bez reza koji mreža pripremka može prikazati, navodi se kao neocijenjen. `--wcs G54=x,y,z` zadaje položaj nultočke obratka u koordinatama stroja, po jedan za svaku nultočku obratka od G54 do G59. Provjera kojoj treba položaj u koordinatama stroja za nultočku obratka koju ne zadaje nijedan `--wcs` navodi se kao neocijenjena. Taj je položaj mjesto čela vretena kada je ono u nuli te nultočke obratka: provjera dodaje cijelu duljinu svakog alata (rezni dio, dršku i držač alata). Alat bez `flute=` ili bez `holder=` navodi se kao neocijenjen na modelu stroja, a za kraj hoda osi Z onda kada njegov vrh ne prelazi gornji kraj hoda. Na datoteci stroja bez URDF modela svaki redak u kojem G28, G30 ili G53 navodi Z navodi se kao neocijenjen: datoteka ne daje kraj hoda klizača Z. `--cell <mm>` postavlja veličinu ćelije mreže pripremka; bez njega veličina ćelije određuje se prema najmanjem alatu. `--passive-m 10,11` (ili `M10,M11`) imenuje M kodove stroja koji ne pomiču nijednu os, npr. za stezaljku ili vrata: svaki se zadržava i ništa ne pomiče. Kod koji čitač već poznaje (M0 do M9, M30, M88, M89) te M98 ili M99 odbijaju se.

**Ravna poniranja.** Provjera `entry` čita svaki ravni pomak posmakom prema dolje u pripremak. Javlja neuspjeh, uz redak NC programa, kada alat nema oštricu u središtu ili kada je rupa dublja od rezne duljine. Alat navedite s `center-cut` ili `no-center-cut` i s `flute=` u `--tools`, na primjer `T1=10:flute=20:no-center-cut`; za alat `ball` nije potrebna nijedna riječ. Poniranje alatom za koji to nije navedeno navodi se kao neocijenjeno. Isto vrijedi za poniranje na tankom dnu, rubu ili stijenci koje mreža pripremka ne može razlikovati od zraka, kada ga alat ne bi mogao izvesti; manji `--cell` očitava preciznije. Ne ocjenjuje se ni poniranje pri indeksiranom kutu A, ni nakon reza pri takvom kutu.

Pomak posmakom prema dolje koji nije ravan čita se samo u jednom slučaju: strmiji je od 30 stupnjeva u odnosu na vodoravnu ravninu, a za njegov alat navedeno je `no-center-cut` ili nijedna od dviju riječi. Za takav alat to nije rampa, a nije ni ravno poniranje. Kada ulazi u materijal ili mu se približava previše da bi ga mreža pripremka razlikovala, navodi se kao neocijenjen, uz redak NC programa. Rampa od nekoliko stupnjeva i spirala G2 ili G3 ne čitaju se, a redak PASS te provjere to navodi.

Provjera mora znati položaj od kojeg počinje pomak posmakom uzduž Z: X, Y i Z. Ne zna nijedan od ta tri prije prvog pomaka bez `--start` te nakon pomaka G28, G30 ili G53 u nultočki obratka bez `--wcs`. Os je ponovno poznata nakon retka G0 ili G1 u G90 koji je navodi, a položaj je poznat kada su poznate sve tri. Pomak posmakom uzduž Z prije toga navodi se kao neocijenjen, uz redak NC programa; zadajte `--wcs` i `--start` ili prije poniranja navedite X, Y i Z u brzim hodovima. Mjerna sonda (`probe`) koja posmakom ide ravno u materijal također se navodi kao neocijenjena i ne treba riječ `center-cut` ni `flute=`.

### Provjera prema simulacijskom zadatku

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Uz `--job` pripremak, alati, naprave i nultočka obratka dolaze iz posla simulacije jednog stezanja, pa se `--stock`, `--tools` i `--fixture` odbijaju. `--job` prihvaća i sam projekt `.cc` ili `.camproj`, uz `--setup` kada projekt ima više stezanja: `camcraft-cli` u istoj mapi kao i `camcraft-sim` zapisuje posao u privremenu mapu, koja se zatim uklanja.

Provjera odbija program koji koristi nultočku obratka različitu od one u poslu ili koristi `G10`, `G52` ili `G92`. Ne ocjenjuje ono što posao ne navodi točno i to javlja: pripremak zadan kao mreža, alat bez potpunog držača alata te posao bez naprava ili s popisom naprava koji nije potpun (radni stol stroja bez modela naprave takav je popis). Naprava čija mreža nije zatvorena ocjenjuje se kao njezin omeđujući kvadar.

Svrdlo reže s konusom svog vrha, kroz svaki korak s izvlačenjem u svom ugrađenom ciklusu. Za brzi hod ravno prema gore svrdlo se uzima s tim konusom, pa je izvlačenje iz provrta slobodno. Za svaki drugi brzi hod uzima se puni promjer svrdla sve do njegova vrha, pa se može prijaviti materijal koji bi vrh promašio, na primjer pri brzom hodu natrag dolje u izbušeni provrt. Zaustavljeno glavno vreteno koje samo dodiruje izbušeni provrt ne ocjenjuje se. Alat bez navedene vrste u `tools.json` ocjenjuje se kao ravno vretenasto, kuglasto ili toroidno glodalo, a napomena ga navodi po imenu.

Provjera `entry` izvodi se i na poslu (job). Svrdlo u tom poslu reže u svojem središtu. Za alat druge vrste posao to ne navodi, pa se njegovo ravno poniranje u materijal navodi kao neocijenjeno.

Uspješan prolazak provjere **ne** znači da program odgovara planiranim putanjama alata iz posla ni da ne oštećuje izradak: ni jedno ni drugo se ne uspoređuje.

Starija simulacija pripremka za datoteku CLFile bez prozora sada je `camcraft-sim cl`. `camcraft-sim cl --help` i `camcraft-sim check --help` ispisuju opcije svake od njih.

**Dijalekti.** `--dialect` je jedan od `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` ili `carvera`, ili ga `--post` preuzima iz postprocesora. Dodana su ova pravila čitača:

- `P` na `G84` je vrijeme čekanja na dnu provrta s urezanim navojem u dijalektu FANUC (u milisekundama jedinice P njegova ciklusa), dijalektu Tormach i dijalektu LinuxCNC (u sekundama). Vrijeme čekanja ostaje na snazi kroz cijeli niz provrta, kao i vrijeme čekanja ostalih ciklusa, a pomak urezivanja navoja se ne mijenja. Svaki drugi dijalekt i dalje odbija `P` na `G84` uz navođenje retka. Naziv `linuxcnc` prije je upućivao na obični čitač `rs274`. Tako dijalekt LinuxCNC čita ciklus urezivanja navoja koji zapisuje `linuxcnc.cps`, a dijalekt Tormach ponovno čita izlaz za urezivanje navoja iz `tormach.cps`.
- `G97` se čita u dijalektima LinuxCNC, Tormach i FANUC, gdje `S` ostaje u rpm, a u ostalima se odbija uz navođenje naziva. `G92.1` se čita u dijalektima RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG i Carvera, a odbija se u dijalektima FANUC i Haas. Čitač provjerava `G92.1` u odnosu na ostale riječi grupe 0 te blok s dvjema riječima za način rada glavnog vretena. `G96`, `G92`, `G92.2` i `G92.3` odbijaju se uz navođenje naziva. Na Carveri riječi osi u bloku za poništavanje ne uzrokuju pomak, a blok za poništavanje s izričito navedenim kodom gibanja odbija se. Zato se uvodni dio programa koji zapisuje postprocesor za LinuxCNC ponovno čita u cijelosti.

**Indeksirana os A.** `--indexed-a +X` (ili `-X` za obrnuti smjer) navodi da stroj ima os A oko osi X koja prolazi kroz Y0 Z0 nultočke obratka, kao kod operacija s 4. osi u CamCraftu. Sama riječ A u bloku (G0, G1 ili bez koda gibanja) zakreće izradak i ne pomiče vrh alata; G91 dodaje vrijednost na trenutačni kut zakretanja. Novi kut zakretanja započinje novi odjeljak. `--stock` navodi pripremak pri A0. Pomaci rezanja pri kutu zakretanja osi A različitom od 0 ocjenjuju se prema pripremku i pravilu za držač alata u koordinatnom sustavu izratka (nalaz navodi, na primjer, "part frame, A90" (sustav izratka)) te prema hodu osi X, Y i Z na njihovim vrijednostima zapisanima u programu. Naprave i model stroja ne ocjenjuju se za te pomake, a indeksirani odjeljak čija se nultočka obratka po Y ili Z razlikuje od one za pripremak u provjeri pripremka navodi se kao neocijenjen. Uz navođenje retka odbija se: blok koji uz riječ A ima X, Y ili Z, riječ luka, izmjenu alata ili riječ za ravninu, jedinice ili kompenzaciju polumjera alata; luk ili ugrađeni ciklus pri kutu zakretanja različitom od 0; te bilo koja riječ B ili C.

**URDF model stroja.** `--machine <file.mch>` čita datoteku s opisom stroja. Kada ta datoteka navodi `kinematics.default.urdf`, model stroja gradi se iz URDF datoteke, koja se čita iz mape datoteke `.mch`, a njezine mreže iz mape URDF datoteke. Učitavač prihvaća članke (links) u obliku kvadra, valjka, kugle te mreže STL ili OBJ, pretvara metre u mm i radijane u stupnjeve te postavlja model u položaj prema slovu osi. Ako URDF datoteka ili mreža nedostaje, ne može se pročitati ili nije ispravna, slijedi odbijanje s izlaznim kodom 1 i nikada se ne prelazi na generirani model; `.mch` bez `urdf` zadržava generirani model. Provjera sudara dijelova stroja provodi se na URDF tijelima i ocjenjuje svaki pomak kao neprekinuto gibanje tijela duž cijele putanje pomaka (sweep), a nalaz navodi prvu točku dodira. `travel` iz datoteke s opisom stroja i dalje je granica za program. Pomak preko graničnika URDF spoja prijavljuje se kao pogreška uz navođenje retka, kao mehanička granica, i ništa se ne svodi na graničnu vrijednost. URDF granica koja se ne slaže s datotekom s opisom stroja daje napomenu.

## Poslužitelj za agente

`camcraft-cli mcp` pokreće poslužitelj Model Context Protocol na stdio za AI agenta; `--connect <host:port>` se povezuje s pokrenutim prozorom koji je otvoren s `--mcp-port`. Gornji primjeri ga ne obuhvaćaju.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
