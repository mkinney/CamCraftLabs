+++
title = "API postprocesora"
description = ".cps manifest, hook funkcije, zapisi, pomoćne funkcije i postupak otklanjanja grešaka."
weight = 8
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

CamCraft postprocesor je obična JavaScript datoteka s ekstenzijom `.cps`. Jezgro je izvrši jednom, a zatim poziva njene hook funkcije za svaki ulazni zapis. Nema uvoza modula, poziva datotečnog sistema ni veza s upravljačkom jedinicom. Koristite ovu referencu za pregled postprocesora učitanog putem **Load post (.cps)**.

Ova stranica opisuje vlastiti format CamCrafta. Njeni izvori su `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` i `crates/post/src/post/`. Trenutno ponašanje određeno je kodom.

## Manifest

Vrijednosti manifesta podesite na najvišem nivou, prije hook funkcija. Logičke oznake mogućnosti moraju biti `true`. Oznaku postavite tek nakon što postprocesor implementira i testira to ponašanje. Deklaracija ne implementira podršku upravljačke jedinice.

| Svojstvo | Vrijednost i namjena |
|---|---|
| `description` | Čitljiv naziv postprocesora, koristi se i u odbijanjima. |
| `vendor` | Tekst o autoru ili dobavljaču. Novi projektni postprocesori koriste `"Camcraft"`. |
| `legal` | Pravni tekst ili tekst o porijeklu. |
| `certificationLevel` | Opisni metapodaci o kompatibilnosti; ne potvrđuju sigurnost mašine. |
| `minimumRevision` | Opisni metapodaci o reviziji; ne biraju semantiku jezgra. |
| `extension` | Sufiks izlazne datoteke, npr. `"nc"`, za nazive datoteka koje generiše aplikacija. Samostalni CLI koristi svoju izričito zadanu izlaznu putanju. |
| `setCodePage` | Dodjela metapodataka o kompatibilnosti koju koriste postojeći postprocesori; ne konfiguriše izlazni enkoder. |
| `capabilities` | Numerička maska: 1 za glodanje, 2 za struganje. Aplikacija na osnovu nje procjenjuje kojim vretenom upravlja postprocesor. |
| `serves` | Tekst ili niz s vrstom mašine: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Ugrađeni također imaju identitet u registru. |
| `programUnits` | Podržane jedinice programa, obično `"mm inch"` ili `"mm"`. Zahtjev za inče zahtijeva `inch`. |
| `endUnits` | Riječi za jedinice, npr. `"G20 G21"` ili `"G700 G710"`; `"note"` umjesto toga podržava napomenu. Obavezno za opciju EndUnits. |
| `coolantModes` | Čita `Coolant` i ispisuje odabrani mašinski kod za rashladno sredstvo. Bez toga se odbijaju svi zahtjevi osim hlađenja mlazom (flood). |
| `afterModes` | Implementira `AfterOperation`, uključujući zatražena zaustavljanja ili kretanja u referentnu tačku i zaustavljanja pri promjeni postavke. |
| `liveTooling` | Implementira radijalnu obradu pogonjenim alatom s C uglovima vretena. |
| `partInSpindle` | Na glodalici ispisuje sekciju s dijelom u vretenu: `G43 H` sirovca, nultu tačku radnog predmeta za stanicu na stolu i `M3` ili `M4`, bez izmjene alata, a X kao poluprečnik. |
| `axisInversion` | Implementira zrcaljeni X/Y tok jezgra, uključujući promjene lukova i kompenzacije. Potrebno i za okretanja koordinatnog sistema obratka (WCS). |
| `probeAxisInversion` | Implementira provjereno mjerenje sondom na zrcaljenim osama mašine. |
| `threadHands` | Čita `SpindleDirection` i ispisuje smjer vretena potreban za smjer navoja. |
| `workOffsetIndex` | Prima `WorkOffset` kao broj koji počinje od 1. Bez toga, nulte tačke 1–6 stižu kao `G54`–`G59`. |
| `workOffsetMax` | Najveći podržani broj nulte tačke; standardno 6. Važeća deklaracija je cijeli broj od 1 do 1000. |
| `failOnWarning` | `true` odbija cijeli program ako jezgro ili skripta prijave upozorenje. |
| `continuousThreading` | Implementira uranjanja za lom strugotine kao jedan sinhronizirani lanac. Priručnik upravljačke jedinice mora podržavati sinhronizaciju kroz uzastopne blokove. |
| `taperThreading` | Čita `TaperThread` i `Taper` navoja (promjenu prečnika po dužini duž navoja) i ispisuje konusni navoj riječima upravljačke jedinice za konus (prolazi `G32 X Z F` ili riječ `R` u `G76`, na postprocesoru za strug Fanuc). Bez toga se konusni navoj odbija i nikada se ne ispisuje kao ravni. |
| `rotariesBeforeTraverse` | `true` znači da skripta zakreće obrtne ose u položaj svake sekcije na sigurnoj visini Z prije prvog X/Y prelaza. Provjera prvog prelaza tada očitava obradak u položaju same operacije. Bez toga, provjera očitava svaki položaj koji prethodni program može ostaviti. Korisnikova vlastita skripta koja to deklariše dobija napomenu na putanji. |
| `uprightReturn` | `true` znači da se skripta na početku svake sekcije koja slijedi nakon nagnute sekcije povlači na sigurnu visinu i zakreće obrtne ose na nulu, prije njenog prvog X/Y prelaza. Bez toga, jezgro odbija sekciju koja počinje bez navedenog ugla nakon sekcije koja je ostavila neku obrtnu osu izvan nule, i u poruci imenuje tu sekciju. |
| `uprightReturnModel` | Naziv modela mašine za koji važi `uprightReturn`, za skriptu koja ispisuje obrtnu osu samo na jednom modelu mašine, na primjer `"FluidNC 4-axis"`. Na svakoj drugoj mašini jezgro tretira skriptu kao skriptu koja ne deklariše `uprightReturn`. Bez toga, deklaracija važi na svakoj mašini. |
| `traverseAtAxisTop` | `true` znači da skripta u svakoj sekciji povlači osu alata na vrh njenog hoda, zaustavlja se da operater provjeri visinu vrha alata i X/Y putanju, izvodi prvi X/Y prelaz na tom vrhu, a zatim se po vertikali početne tačke spušta do programiranog starta. Pri postprocesiranju, provjera prvog prelaza tada provjerava sigurnosnu visinu prema vrhu sirovca i samo prema steznim napravama u toj vertikali. Bez toga, provjera provjerava sigurnosnu visinu prema svakoj steznoj napravi postavke. Ova deklaracija prihvata se samo od isporučenog postprocesora: korisnikova vlastita skripta čita se bez nje. Heidenhain Klartext postprocesor je postavlja. |
| `manualToolChange` | Lista načina ručne izmjene alata za koje skripta ispisuje zaustavljanje, tako da operater može provjeriti svaku izmjenu alata, na primjer `["manual-retract-top"]`. Načini su oni iz mašinske postavke `tooling.tool_change`: `manual` i `manual-retract-top`. Ako mašina navodi ručni način koji skripta nema na listi, jezgro to odbija prije izvršavanja bilo koje hook funkcije, a u poruci imenuje taj način, postprocesor i mašinu. Skripta koja ima neki način na listi može također odbiti svaku mašinu na kojoj njen slijed zaustavljanja nije provjeren, jer povlačenje i zaustavljanje zavise od parametara mašine. |
| `trunnionInverseKinematics` | `true` znači da skripta u postprocesoru ispisuje simultanu 5-osnu sekciju na AC mašini tipa sto-sto bez RTCP (`controller.rtcp: false`). Jezgro preračunava svaki blok u mašinske `X Y Z A C` (B je 0) i svakom bloku s posmakom daje posmak u inverznom vremenu kao `InverseTimeFeed` (min^-1, za G93; null kod brzog hoda i kod prvog bloka pozicioniranja). `FeedRate` ostaje u mm/min. Jezgro odbija, i u poruci imenuje: luk, fiksni ciklus, kompenzaciju radijusa alata, zapis za mjerenje sondom, narezivanje navoja, gorionik ili mlaz, nepotpunu geometriju nagibnog obrtnog stola oslonjenog na obje strane i izračunati položaj izvan navedenog linearnog hoda. Bez toga, skripta dobija tok nepromijenjen. |
| `trunnionDatum` | `true` znači da skripta čita nosač nagibnog obrtnog stola iz postavke (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, svaki `X Y Z` u mm) i zapisuje svaki blok sekcije od te radne nulte tačke. PARAM koji nedostaje zadržava zadanu vrijednost: `A.pivot` iz datoteke s opisom mašine, pomak dijela jednak nuli, referentnu tačku u centru C ploče. Bez toga, engine odbija sekciju koja navodi jedno od to troje i u poruci navodi njeno ime. Izuzetak je simultana sekcija koju postprocesira prolaz `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (zadano) ili `"crlf"`: kraj svakog reda programa. Engine ga čita nakon `onClose`, pa ga `onOpen` može postaviti iz deklarisane opcije. Ostale vrijednosti se odbijaju i poruka ih navodi po imenu. |
| `linearizeArcs` | `true` zapisuje svaki zapis luka kao ravne tetive preko `onLinear`, za upravljačku jedinicu bez G2/G3. Visina luka iznad tetive (sagita) je `chordTolerance` (mm, 0.01 kada nije navedeno). Engine čita oboje nakon `onOpen`; `chordTolerance` koji nije pozitivan broj odbija se i poruka ga navodi po imenu. |
| `explains` | `"paren"` ili `"semi"`. Postprocesor mora dodati `explain(...)` svojim blokovima. |
| `commentMax` | Najveća dužina komentara s objašnjenjem, uključujući graničnike; zadano 60. Mora biti cijeli broj od 8 do 255 kada je Explain uključen. |
| `explainWords` | Opcionalna značenja dijalekta: tekst, `""` za izostavljanje značenja ili `{said: "...", takes: "S"}` za uključivanje riječi vrijednosti. |
| `explainTool` | `"station-offset"` za riječi alata na strugu kao što je T0101; u suprotnom koristite zajedničko tumačenje alata. |
| `declaredOptions` | Tipizirane opcije koje prikazuje host i koje se prihvataju preko CLI, MCP i skripti. Vidite ispod. |
| `wireEdm` | Implementira sekcije rezanja žicom, uključujući njihov EDM skup parametara generatora. |
| `floatingTapping` | Implementira izričito zatraženo urezivanje navoja s plivajućim držačem. Ne pretvara kruto urezivanje navoja u plivajuće urezivanje. |
| `tapChipBreak` | Zapisuje korak s izvlačenjem (peck) pri urezivanju navoja s lomljenjem strugotine (ciklus urezivanja s `Q` većim od nule) u ciklusu koji održava vreteno i posmak sinhroniziranim, ili ga odbija i navodi po imenu. Bez toga se urezivanje navoja s lomljenjem strugotine odbija. Samo ga Fanuc postprocesor postavlja: `Q` na `G84` nakon `M29 S`, uz uključenu njegovu opciju **Rigid tap M29 before G84**. |
| `fineBoring` | Implementira ciklus finog provrtavanja s njegovim izmjerenim bočnim pomakom. |
| `millSpindleReverse` | Implementira M04 za alat za glodanje s lijevim smjerom rezanja. |
| `leftHandTapping` | Čita `TapHand left` i zapisuje ciklus urezivanja lijevog navoja (G74 pod M04 na Haas postprocesoru). Bez toga se lijevi ureznik odbija. |
| `wcsRotation` | Implementira rotaciju koordinatnog sistema obratka na strani upravljačke jedinice. Mašina također mora navesti da podržava rotaciju koordinata. |
| `toolChangeMacros` | Opcionalni NC nizovi `{before: "...", after: "..."}` oko prve izmjene alata i svakog različitog broja alata. Ponovljeni brojevi alata i dalje pozivaju hook. |

Definišite `workOffsetName(n)` da biste u korisničkom interfejsu prikazali naziv koji upravljačka jedinica koristi za indeksirani pomak `n`. To je pomoćna funkcija za prikaz, a ne hook za kretanje. Postavka s dijelom u vretenu postprocesira svaku sekciju na nultoj tački radnog predmeta stanice stola njenog alata, a ne na mjestu za nultu tačku radnog predmeta iz postavke. Poruka o odbijanju zakrenute nulte tačke radnog predmeta navodi tu riječ stanice. NC simulacija radi isto za aktivnu postavku s dijelom u vretenu: program koji navodi riječ stanice odbija se i poruka to navodi po imenu (riječ, alat na stolu i postavku, a koordinatni početak koji zada pozivatelj to ne poništava), a riječ koju ne navodi nijedna stanica u upotrebi odbija se kao neslaganje, uz navođenje riječi stanica. Postprocesor polaže takvu sekciju na XZ meridijan i zrcali stanicu `+X`, što koordinatni okvir simulacije ne može invertirati. Postprocesirani G-kod se ne mijenja. Zakrenuta nulta tačka radnog predmeta na postavci s dijelom u vretenu odbija se uz navođenje razloga: sekcija stanice stola je položaj dijela gledan iz alata na stolu i ne nosi rotaciju koordinatnog sistema obratka. NC simulacija također odbija zakrenuti koordinatni sistem obratka, jer preslikava samo koordinatni sistem obratka poravnat s osama (koordinatni početak i predznak ose, bez rotacije).

Nedeklarisani `serves` ne dopušta plazma ni EDM poslove. Na ostalim mašinama aplikacija također provjerava da li postprocesor koristi dijalekt za glodanje ili struganje.

Svaka stavka u `declaredOptions` ima `type` i odgovarajući `default`. Tipovi su `boolean`, `integer`, `number`, `string` i `enum`. Opcionalna polja su `title`, `description`, `group`, `min` i `max`. Za enum je potreban neprazan `choices`: nizovi znakova ili objekti `{id, title}`. Na primjer: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprocesor čita razriješenu vrijednost kao `postOptions.pauses`. Imena opcija hosta, uključujući `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` i `BetweenSetups`, rezervisana su.

## Redoslijed hookova i argumenti

Inicijalizacija učitava skriptu, provjerava opcije i podržane transformacije koordinata, a zatim objavljuje `machine`, `program`, `programTools` i `postOptions`. Jednom poziva `onOpen()`. Zapisi se zatim izvršavaju redoslijedom iz toka. Tabela opisuje događaje, a ne zahtjev da se pozove svaki red. `onClose()` se izvršava jednom nakon posljednjeg zapisa.

| Događaj | Hookovi i argumenti |
|---|---|
| Početak programa | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Parametar `SpindleSpeed` zatim poziva `onSpindleSpeed()` bez argumenata. |
| `TOOL` | `onToolChange(number, name)`, unutar svih makroa za izmjenu alata. |
| Granice sekcija | `onSection()` i `onSectionEnd()`. Oznaka sekcije nije argument. |
| Kretanje | Prvo `onCommand(name)`: `Rapid`, `Linear` ili `Circular`; zatim `onRapid()`, `onLinear()` ili `onCircular()`. Aksijalno spuštanje koristi `onPlunge()` ako je definisan, u suprotnom `onLinear()`. |
| Ciklus | `onCommand("Drilling")`, zatim `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` za pozitivno vrijeme čekanja i `onCycleEnd()`. |
| Upozorenje | `onComment(text)`. Ostaje ubrojano upozorenje čak i ako hook ništa ne ispiše. |
| Kompenzacija | `onRadiusCompensation(side)`, gdje je strana `left`, `right` ili `off`. |
| Granice ciklusa narezivanja navoja | `onThreadCycle()` i `onThreadCycleEnd()`. Izričiti prolazi kretanja i dalje slijede; postprocesor koji koristi izvorni ciklus mora sam filtrirati te prolaze. |
| Rukovanje dijelom | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Zahtjev za mjerenje | `onProbe()`. Ovo je odvojeno od kretanja sondiranja. |
| Kretanje sondiranja i rezultat | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Zaglavlje plazme i gorionik | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Oznaka | `onMark()`: jedna oznaka u tački u kojoj je završio posljednji zapis kretanja, pod zaglavljem `PLASMA` koje navodi `MARK<ms>`. `properties.MarkDwell` je vrijeme u sekundama. `properties.MarkHead` je `torch` ili `marker`; za `marker`, `machine.markingHead` daje `dx`, `dy` (mm), `on` i `off`, ili je `null` kada datoteka s opisom mašine ne navodi glavu za označavanje. Engine odbija `MARK` kada skripta nema `onMark`, kada nijedno zaglavlje ne navodi vrijeme čekanja ili kada je gorionik upaljen. |
| THC blokada plazme | `onThcOff()` pokreće blokadu kontrole visine prije njenog prvog kretanja. `onThcOn()` završava blokadu nakon njenog posljednjeg kretanja. Nijedan od ta dva hooka ne prima argumente. |
| Vrijeme čekanja gorionika plazme | `onTorchDwell(seconds)`: upaljeni gorionik miruje `seconds` (0.001 do 60) u tački u kojoj je završio posljednji zapis kretanja - to je zastoj prema pravilu za uglove na oštrom uglu. Engine odbija `DWELL` kada skripta nema `onTorchDwell` ili kada nijedan gorionik nije upaljen. |
| Imenovani signal plazme | `onSignalOn()` pokreće signal prije njegovog prvog kretanja. `onSignalOff()` ga završava nakon njegovog posljednjeg kretanja. Nijedan od ta dva hooka ne prima argumente; ime je u `properties.Signal`. |
| Vodeni mlaz | `onJetOn()` i `onJetOff()`: mlaz se otvara prije sljedećeg zapisa kretanja i zatvara nakon prethodnog, pod zaglavljem `WATERJET` te sekcije. |
| Kraj programa | `onClose()` |

Samo doslovni `false` iz `onCommand` filtrira to kretanje ili ciklus. Engine broji filtrirane zapise i prikazuje ih u tragu izvršavanja. Filtrirano kretanje ne pomjera položaj u engineu: sljedeći zapis počinje u posljednjoj tački koju je program zapisao. Filtrirani ciklus i dalje počinje sljedeći lanac kod rupe (X, Y, R). Program s filtriranim zapisom je nepotpun. Aplikacija ga odbija i ne zapisuje datoteku; poruka o odbijanju daje broj i svaki `message()` postprocesora. Softverski alat `post` ga također odbija, osim ako navedete `--allow-swallowed`. Hookovi životnog ciklusa, uključujući događaje sondiranja i gorionika, zaobilaze `onCommand`. Većina hookova može izostati, ali engine odbija nedostajuće hookove za kompenzaciju, zaštićeno sondiranje ili upravljanje gorionikom kada se ti zapisi pojave. THC blokade i imenovani signali zahtijevaju oba hooka iz svog para i upaljen gorionik. Ostalo nepodržano ponašanje mora pozvati `message()` s jasnim uzrokom.

## Ulazni zapisi

Tok `.cnc` počinje s `; HSMW-CNC v1`. Bez tog zaglavlja parser prihvata stari format `.cl`. Geometrija koristi cjelobrojne mikrometre; posmaci koriste mm/min pomnoženo s 1000; riječi obrtnih osa koriste milistepene. Hookovi primaju milimetre, mm/min, stepene i sekunde. Parser normalizira stare oznake ciklusa u redoslijed programa prije dodjele indeksa zapisa za trag izvršavanja.

| Zapis | Sadržaj |
|---|---|
| `PARAM name value` | Imenovana vrijednost; nizovi znakova mogu sadržavati razmake. Realne vrijednosti u zapisivaču koriste šest decimalnih mjesta. |
| `WARN text` | Upozorenje provjere, ubrojano i proslijeđeno u `onComment`. |
| `TOOL number name` | Broj alata iz biblioteke (počinje od 1) i njegovo ime. |
| `SECTION label` / `ENDSECTION` | Granice operacije. |
| `Rapid X i Y i Z i` | Apsolutna krajnja tačka brzog hoda. |
| `Feed X i Y i Z i F i` | Apsolutna krajnja tačka kretanja s posmakom i posmak. |
| `Plunge X i Y i Z i F i` | Apsolutna krajnja tačka aksijalnog spuštanja i posmak. |
| `Arc CW` ili `Arc CCW`, iza čega slijede XYZ/F i dvije riječi centra | `I J` bira XY, `I K` bira XZ, `J K` bira YZ. Centri su apsolutni, uprkos imenu svojstva `IJKIncrement`. |
| Sufiks kretanja `A i B i C i` | Programom naređeni uglovi alata. Oni određuju položaj vrha; ne podrazumijevaju kompenzaciju pivota. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Fiksni ciklus. R je visina odmicanja, ENTRY visina ulaza, Q korak s izvlačenjem (peck), P vrijeme čekanja u milisekundama, AT sidrište lanca. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Uključuje ili isključuje kompenzaciju na sljedećem kretanju. Bez WEAR putanja koja slijedi je kontura dijela; s WEAR to je putanja centra glodala. |
| `THREAD …` / `THREAD END` | Opis izvornog ciklusa za narezivanje navoja oko izričitih prolaza. Obavezne riječi navedene su ispod. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Rukovanje dijelom; stanice za prijenos numerišu se od 1. |
| `PROBE i` | Zahtjev za toleranciju mjerenja. |
| `GUARD x y z F feed` | Zaštićeno pozicioniranje sonde sa zaustavljanjem pri dodiru. |
| `TOUCH x y z EXPECT x y z F feed M index` | Cilj sonde, očekivana tačka okidanja, posmak i indeks mjerenja. Koristite `-` ako nema mjerenja. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Inkrementalno odmicanje od okidanja sonde, očekivana krajnja tačka i posmak. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Rezultat sondiranja: postaviti pomak n (0–5) ili samo potvrditi. Ponovite AXIS grupe za izmjerene ose. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Širina reza sekcije, visine, kašnjenje, kompenzacija i način posmaka. Nenavedene visine i kašnjenje prepuštaju se automatici upravljačke jedinice. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, opcionalno `PARENTid SMALLfactor` | Počinje konturu; SMALL je faktor posmaka pomnožen s 1000. |
| `TORCH OFF Cid` | Završava istu konturu. Brzi hod nije dozvoljen dok je gorionik upaljen. |
| `MARK` | Jedna oznaka (tačka od centrirnog punktiranja) na kraju prethodnog zapisa kretanja. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Blokada visine plazma gorionika i imenovani signali. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Zaglavlje sekcije za rezanje vodenim mlazom, ispred njenog `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Otvara ili zatvara mlaz za jednu konturu. |
| `START X i Y i Z i` / `END` | Naslijeđeni markeri položaja, obrađuju se bez hook funkcije. |

Vrste ciklusa su `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` i `FINEBORE`. Parser prihvata i spojene ili razdvojene riječi s ključem, kao što su `X1000`, `X 1000`, `X:1000` ili `X=1000`. Zapisi za navoj zahtijevaju `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; neobavezne oznake su `ALT 1`, `REP 1`, `DIP 1` i `AIR 1` (dostavno gibanje ciklusa brzim hodom odvija se u slobodnom prostoru, izvan materijala). LEAD je decimalna vrijednost u milimetrima; ANGLE je u stepenima. Ostale geometrijske riječi su u mikrometrima. HAND je `right` ili `left`.

## Svojstva dostupna hook funkcijama

`properties` (također `W`) sadrži akumulirane parametre i vrijednosti trenutnog zapisa. Provjerite neobavezne vrijednosti prije upotrebe. Riječi obrtnih osa koje nedostaju ne postoje, a nisu jednake nuli. Za izlaz s nultom tačkom radnog predmeta oduzmite `OriginX/Y/Z` od apsolutnih položaja. Ne oduzimajte koordinatni početak od inkremenata. Mehanizam primjenjuje deklarisane transformacije koordinatnog sistema obratka i osa mašine prije hook funkcija.

| Svojstva | Značenje |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Tačka prije zapisa i njegova krajnja tačka, u mm. XYZ ciklusa su centar u XY i dno po Z. |
| `A`, `B`, `C` | Neobavezni zadani uglovi u stepenima. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objekat apsolutnog centra `{I,J}`, `{I,K}` ili `{J,K}`; ravan `XY`, `XZ`, `YZ`; smjer `CW` ili `CCW`. |
| `FeedRate` | Posmak u mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identitet i geometrija alata. Radijus zaobljenja vrha uključen je samo kada je pozitivan. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | Obrtaji u minuti (RPM); neobavezni zahtjevi `reverse` za vreteno; neobavezni rad `radial` pogonjenog alata. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indeks pomaka ili naslijeđena G-riječ, te koordinatni početak postavke u mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Granice pripremka i radijus zahvata rotacije pri struganju u mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Slova osa X/Y s obrnutim smjerom; zakretanje koordinatnog sistema obratka oko Z u stepenima; način rotacije `bake` ili `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Zahtjev za rashladno sredstvo, radnja na kraju sekcije i naziv sljedeće postavke pri promjeni postavke. Nenavedeno rashladno sredstvo znači flood; nenavedena radnja znači nastavak. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Visine sekcije u mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitet i komentari; orijentacija na strugu 1–9 također definiše kontrolnu tačku vrha alata za primjenjive sekcije struganja. |
| `command` | Naziv događaja kretanja ili životnog ciklusa. |
| `Advance`; `From`, `To`; `Tolerance` | Pomak pri punjenju u mm, stanice prijenosa, tolerancija mjerenja u mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Strana, radijus u mm i `control` ili `wear`. |
| `CycleType`, `TappingMode` | Namjena ciklusa; FLOATINGTAP postaje `TAP` s `floating`, dok TAP koristi `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Visine odmicanja i ulaza u ciklusu, dubina koraka bušenja u mm, vrijeme čekanja u sekundama, posmak; naslijeđeni posmak ciklusa može biti null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Posmak i najniži Z proširenog lanca; bočni pomak pri finom proširivanju. Mogu biti null kada nisu dostupni. |
| `LinearMovementIncludeOpts` | `{L:[1]}` za aksijalna spuštanja u materijal. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Krajnja tačka i dimenzije ciklusa za navoj. Uglovi su u stepenima, dužine u mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Logičke vrijednosti ciklusa za navoj. Prethodni PARAM također može imenovati ChipBreakDips. |
| `SetWorkOffset` | Odredište rezultata mjerenja sondom: **numeracija od 0**, 0–5 za G54–G59; -1 ne postavlja nijedno. Ovo se razlikuje od WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Nazivna tačka okidanja pri dodiru sonde u mm, posmak mjerenja sondom u mm/min i indeks mjerenja (-1 ako ga nema). Zaštitni hod sonde također koristi Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Inkrementalno odmicanje pri povlačenju sonde u mm. Njegova tačka EXPECT ažurira položaj u mehanizmu. |
| `Axes` | Niz rezultata sonde `{Axis, Expected, Measures}`: slovo ose, očekivana koordinata u mm i indeksi mjerenja. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Širina reza u mm; `control`/`computer`; neobavezne visine u mm i kašnjenje u sekundama; `auto`/`stated`; obrnuti smjer. Briše se na ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id konture gorionika, `outer`/`inner`/`open`, neobavezna nadređena kontura i faktor posmaka. |
| `EdmCondition`, `WireSide` | Id skupa parametara generatora za žicu i komentar `die`/`punch`. Kretanja žice opisuju putanju središta žice. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Skup parametara generatora za potopnu EDM, pickup u mm, vrsta i radijus orbitiranja. Trenutni postprocesor za potopnu EDM odbija orbitiranje. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Stepeni konusa, pomaci gornje vodilice u mm ili opis uparivanja za 4 ose. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Konus zadan riječju ugla: `angle`, `mitre`/`cone`, programirana ravan Z, ugao s predznakom. Oni zamjenjuju U/V gdje je primjenjivo. |

## Globalne varijable i pomoćne funkcije iz uvodnog koda

`currentPosition` je položaj `{X,Y,Z}` prije trenutnog zapisa kretanja. `program` sadrži `{number, numbered, comment}`; `programNumber` je isti broj. Zadani broj je 1; zadani komentar je prazan. `programTools` je niz `{number, name, diameter, kind}` za zaglavlja. `postOptions` sadrži izbore glavne aplikacije i razriješene deklarisane opcije. Za jedinicu programa koristite `postOptions.Units` (zadano `mm`). Za izlaz u inčima podijelite dužine i posmake s 25.4 i upišite način jedinica prije kretanja. `machine.units` opisuje vlastite jedinice datoteke s opisom mašine.

`machine` daje naziv/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` i `safeRetractZ`. Vrsta mašine i podaci o EDM-u uključeni su kada je primjenjivo. Nepoznata visina odmicanja je null. Nikada ne pretpostavljajte da je Z0 mašine siguran. RTCP izlaz zahtijeva geometrijsku podršku mašine.

| Pomoćna funkcija | Ponašanje |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Dodaje u red na čekanju. writeWord zanemaruje null, undefined i prazne nizove znakova. |
| `writeln(s)` | Dodaje i ispisuje neprazan red na čekanju. |
| `writeBlock(...parts)` | Ispisuje red na čekanju, spaja neprazne dijelove razmacima i izdaje rečenicu. |
| `writeAddress(letter, value, dp)` | Dodaje slovo i formatirani broj; zanemaruje vrijednosti null/undefined. Ne dodaje razmak. |
| `writeComment(s)` | Izdaje zagrade; ugniježđene zagrade i upravljačke znakove zamjenjuje razmacima. |
| `writeBlankLine()`; `linesWritten()` | Izdaje prazan red; ispisuje red na čekanju i vraća broj izlaznih redova. |
| `getProperty(k)`; `setProperty(k,v)` | Čita ili mijenja trenutni objekat properties. |
| `message(s)` | Dodaje upozorenje. Ne izdaje NC tekst i sprečava aplikaciju da zapiše datoteku. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Fiksan broj decimala s uklonjenim nulama na kraju; zadano 3 decimale. Neispravni brojevi postaju `"0"`; prvo ih provjerite. Ove funkcije ne pretvaraju jedinice. |
| `formatFeed(v)` | Zaokružuje pozitivan konačan posmak na cijeli broj; neispravne ili nepozitivne vrijednosti postaju `"0"`. |
| `setLanguageVersion(v)` | Prihvata se i zanemaruje. |
| `explain(...words)` | Komentar s objašnjenjem ili prazan tekst kada je Explain isključen. Prihvata i jedan niz. Postprocesor ga mora sam dodati. |
| `rotaryRate(letter)` | Granica posmaka obrtne ose mašine, a ako je nema, granica brzog hoda, u stepenima/min; 0 kada nije navedena. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Ograničava posmak na osnovu linearne dužine u mm i parova `[degrees, degrees/min]`. Način je `composite` ili `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Vraća `{feed,capped}` ili `{refuse:text}` za postprocesiranu geometriju. prev sadrži prethodne uglove; korak i koordinatni početak opisuju zaokruživanje izlaza. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Očitava nazad zaokruženi posmak u mm/min; daje konzervativno zaokruženu ograničenu F riječ ili prazan tekst ispod najmanje upotrebljive vrijednosti. |

Mehanizam posjeduje izlazni međuspremnik `OUT`, red na čekanju `LINE` i niz upozorenja `MESSAGES`. Koristite pomoćne funkcije umjesto da direktno mijenjate te međuspremnike. Zadana funkcija `onComment` ponavlja tekst. Zadane hook funkcije za rukovanje dijelom pišu komentare; zadana funkcija `onProbe` piše toleranciju kao komentar. Ove zadane funkcije ne implementiraju dodavač, prijenos između stanica niti protokol mjerenja.

Ne oslanjajte se na vrijeme ni na slučajnost. Jednak ulaz mora dati jednak izlaz. Hook funkcije imaju ograničene budžete za petlje, rekurziju, stek i izlaz. Prekoračenje ograničenja je greška, a ne dozvola za objavljivanje djelimičnog programa.

## Odbijanja: uzrok i ispravka

Aplikacija provjerava dokument prije pokretanja postprocesora. Također odbija svako upozorenje mehanizma. Pri odbijanju ostavlja postojeću izlaznu datoteku nepromijenjenom. Samostalni programski alat drugačije postupa s upozorenjima, kako je opisano u nastavku. Poruke mogu sadržavati naziv operacije, postavke, mašine ili postprocesora ispred teksta iz ove tabele. Pročitajte te nazive da biste pronašli podešavanje na koje se poruka odnosi.

| Tekst poruke ili prepoznatljive riječi | Uzrok i ispravka |
|---|---|
| `no operations to post` / `every operation is suppressed` | Napravite operaciju ili uključite neku u program. |
| `fix the tool before posting` | Alat nedostaje ili nije odgovarajući. Odaberite ispravan alat prije generisanja. |
| `no toolpath yet - generate it first` | Generišite operaciju navedenu u poruci. |
| `inputs moved since generation - regenerate before posting` | Ulaz se promijenio. Ponovo generišite i provjerite operaciju. |
| `post blocked -`, a zatim problemi pronađeni provjerom | Otklonite problem naveden u poruci: neželjeno zasijecanje, sudar, ograničenje, stezanje obratka, pregled ili postavka. Pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md). |
| Neslaganje vrste mašine i postprocesora; `serves` | Odaberite postprocesor za stvarnu vrstu mašine. Prilagođeni postprocesor mora navesti vrste koje implementira. |
| Jedinica programa / `programUnits` | Odaberite podržanu jedinicu programa ili testirani postprocesor za tu jedinicu. |
| `EndUnits` / `endUnits` | Uklonite zatraženu promjenu jedinica na kraju ili koristite postprocesor koji je implementira. |
| `Explain G-code is on` | Isključite Explain ili implementirajte podržani oblik komentara. Ispravite neispravan commentMax ili tabelu objašnjenja. |
| `does not declare coolantModes` | Koristite Flood ili postprocesor koji čita zatraženo rashladno sredstvo. Ako nedostaje kôd mašine za rashladno sredstvo, i to treba ispraviti. |
| `does not declare afterModes` | Koristite Continue, odaberite odgovarajući način rada Between setups ili koristite postprocesor koji upisuje potrebno zaustavljanje ili odlazak u referentnu tačku. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` ili `millSpindleReverse` | Postprocesor ne može izraziti zatraženo ponašanje vretena ili navoja. Odaberite testirani postprocesor koji ga podržava; nemojte samo dodati oznaku. |
| `floatingTapping is not declared` / pomak ili mogućnost finog proširivanja | Koristite postprocesor koji implementira taj ciklus. Za fino proširivanje provjerite generisani bočni pomak. Fanuc postprocesor upisuje `G76` s `Q` samo kada datoteka s opisom mašine navodi `spindle.orientation: true` i `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` ili `-Y`, kako ga postavlja parametar br. 5101 upravljačke jedinice) i kada je pomak operacije u tom smjeru. |
| `does not declare tapChipBreak` | Koristite Fanuc postprocesor s uključenom opcijom **Rigid tap M29 before G84** ili odaberite običan ciklus urezivanja navoja ureznikom. Nemojte samo dodati oznaku: upravljačka jedinica mora održavati vreteno i posmak sinhronizovanim dok se ureznik izvlači. |
| `work offset … is not a work offset number` | Postavite cjelobrojni pomak od 1 do 1000, u skladu s ograničenjem postprocesora. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Odaberite pomak koji upravljačka jedinica i postprocesor podržavaju ili koristite postprocesor koji ga podržava. |
| `axisInversion` / `probeAxisInversion` / odbijanje zbog invertovane ose | Koristite postprocesor testiran za stvarnu konfiguraciju osa. Ispravite nepodržanu definiciju ose mašine. |
| `WcsRotation Control` / `wcsRotation` | Koristite Bake into XY ili podržanu upravljačku jedinicu i postprocesor. Rotacija na upravljačkoj jedinici ne može se kombinovati s invertovanim osama. |
| `on a rotated work offset is not supported` | Za funkciju navedenu u poruci (mjerenje sondom, EDM, narezivanje navoja, pogonjeni alat, obrtne ose ili luk izvan XY ravni) koristite nezarotiranu postavku. |
| `does not define onRadiusCompensation` | Koristite računarsku kompenzaciju ili implementirajte hook funkcije za kompenzaciju na upravljačkoj jedinici i sigurne prilaze i odmicanja. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` ili `onProbeResult` | Koristite postprocesor s potrebnim protokolom zaštićenog mjerenja sondom. Običan posmak nije sigurna zamjena. |
| `wireEdm` / `does not serve a sinker EDM` | Odaberite ispravan EDM postprocesor i unesite njegove podatke o skupovima parametara i kodovima mašine. |
| Upozorenje o gorioniku, zaglavlju ili konturi | Ispravite ulazni tok: jedno zaglavlje, usklađeni ON/OFF id-ovi, bez brzog hoda dok je gorionik upaljen i bez upaljenog gorionika na kraju sekcije ili programa. Implementirajte obje hook funkcije gorionika. |
| `post blocked - … warning(s)` | Pregledajte svako upozorenje, uključujući WARN iz ulaznog toka i pozive message iz skripte. Ispravite uzrok i ponovo pokrenite postprocesor. |
| `post engine:` / greška skripte / greška parsiranja | Ispravite red izvornog koda, ulazni zapis, opciju ili podatak o mašini naveden u poruci. |
| `post output line limit exceeded` / ograničenje petlje ili rekurzije | Uklonite nekontrolisano proširivanje ili rekurziju. Nemojte koristiti djelimičan izlaz. |

Postprocesori mogu odbiti i zbog ograničenja specifičnih za upravljačku jedinicu: broj obrtaja vretena, sigurno odmicanje, siguran razmak iznad obratka, posmak u fiksnom ciklusu, podrška za urezivanje navoja ureznikom ili skup parametara generatora za EDM. Na osnovu podatka navedenog u poruci ispravite mašinu ili operaciju. Zadržite odbijanje dok ponašanje upravljačke jedinice ostaje nepotvrđeno.

## Samostalno pokretanje postprocesora

Iz preuzetog izvornog koda izgradite samo samostalni alat:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

U instaliranim verzijama možete direktno pozvati `post` (`post.exe` na Windowsu). Dodajte `--machine path/to/machine.mch` da biste zadali podatke o mašini. Za deklarisane opcije dodajte `--option key=value`, što se može ponavljati; alat provjerava ključ, tip i opseg. `--units` prihvata samo `mm` ili `inch`. `--program <n>` postavlja broj programa u O-riječi (od 1 do 99999), a `--comment <text>` komentar programa u redu O-riječi. Na primjer, `--option airTest=true` daje Haas program za probni hod u zraku. Tri pozicijske putanje su uvijek skripta, ulazni tok i izlazni program.

Pročitajte `example.nc`, listu upozorenja i `trace.txt`. Blok u ispisu praćenja navodi ulazni zapis i redove koje je on proizveo. Za filtrirani zapis piše `(no output)`; blokovi zaglavlja i kraja nemaju indeks zapisa. JavaScript dijagnostika označava `user.cps` s pozicijama u izvornom kodu koje se broje od 1.

**Ovaj alat ne pokreće provjeru dokumenta.** On zapisuje izlaz i vraća uspjeh čak i kada mehanizam za izvršavanje prijavi upozorenja. Postoji jedan izuzetak: kada `onCommand` filtrira zapis, alat ne zapisuje nikakav program i vraća grešku. `--allow-swallowed` zapisuje nepotpun program; progutani pomak i dalje ostaje u posljednjoj zapisanoj tački, a progutani ciklus i dalje počinje kod rupe. Upozorenja idu na stderr, ili u `--log` kada je zadan, i pri toj grešci, a zapisuje se i ispis praćenja. Dnevnik se zapisuje samo kada postoje upozorenja, pa stari dnevnik može biti zastario; za svako pokretanje koristite nove putanje. Greške pri parsiranju, greške skripte, opcija i datoteka vraćaju grešku. Alat zapisuje program, dnevnik i ispis praćenja u privremenu datoteku pored ciljne datoteke, a zatim je preimenuje preko ciljne. Ako zapisivanje ne uspije, greška imenuje datoteku, a program koji je već bio na toj putanji ostaje kakav je bio: pod njegovim imenom ne ostaje napola zapisan program. Ne šaljite ovaj izlaz za otklanjanje grešaka na mašinu kao provjeren program.

## Mali potpuni primjer

Ovaj postprocesor proizvodi tekstualni ispis praćenja, a ne izvršivi G-kod. Namjerno odbija ostale vrste kretanja kako bi nepodržani zapis ostao vidljiv. Sačuvajte ga kao `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Sačuvajte ovo kao `example.cnc` i pokrenite gornju naredbu:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Izlaz su tačno ova četiri reda, a svaki završava znakom za novi red:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
