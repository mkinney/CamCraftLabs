+++
title = "API postprocesora"
description = "Manifest datoteke .cps, hook funkcije, zapisi, pomoćne funkcije i postupak otklanjanja pogrešaka."
weight = 8
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

CamCraft postprocesor obična je JavaScript datoteka s nastavkom `.cps`. Jezgra je izvrši jednom, a zatim poziva njezine hook funkcije za svaki ulazni zapis. Nema uvoza modula, poziva datotečnog sustava ni veza s upravljačkom jedinicom. Upotrijebite ovu referencu za pregled postprocesora učitanog putem **Load post (.cps)**.

Ova stranica opisuje vlastiti format CamCrafta. Njezini su izvori `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` i `crates/post/src/post/`. Trenutačno ponašanje određuje programski kod.

## Manifest

Vrijednosti manifesta postavite na najvišoj razini, prije hook funkcija. Logičke zastavice mogućnosti moraju biti `true`. Postavite zastavicu tek nakon što postprocesor implementira i testira to ponašanje. Deklaracija ne implementira podršku za upravljačku jedinicu.

| Svojstvo | Vrijednost i namjena |
|---|---|
| `description` | Čitljiv naziv postprocesora, koristi se i u porukama o odbijanju. |
| `vendor` | Tekst o autoru ili dobavljaču. Novi postprocesori projekta koriste `"Camcraft"`. |
| `legal` | Pravni tekst ili tekst o podrijetlu. |
| `certificationLevel` | Opisni metapodaci o kompatibilnosti; ne potvrđuju sigurnost stroja. |
| `minimumRevision` | Opisni metapodaci o reviziji; ne odabiru semantiku jezgre. |
| `extension` | Nastavak izlazne datoteke, primjerice `"nc"`, za nazive datoteka koje generira aplikacija. Samostalni CLI koristi izričito zadanu izlaznu putanju. |
| `setCodePage` | Dodjela metapodataka o kompatibilnosti koju koriste postojeći postprocesori; ne konfigurira izlazni koder. |
| `capabilities` | Numerička maska: 1 za glodanje, 2 za tokarenje. Aplikacija na temelju nje procjenjuje kojim vretenom upravlja postprocesor. |
| `serves` | Niz znakova ili polje s vrstom stroja: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Ugrađeni postprocesori imaju i identitet u registru. |
| `programUnits` | Podržane programske jedinice, obično `"mm inch"` ili `"mm"`. Zahtjev za inče traži `inch`. |
| `endUnits` | Riječi za jedinice, primjerice `"G20 G21"` ili `"G700 G710"`; `"note"` umjesto toga podržava napomenu. Obavezno za opciju EndUnits. |
| `coolantModes` | Čita `Coolant` i zapisuje odabrani strojni kod za rashladno sredstvo. Bez toga se zahtjevi koji nisu flood (obilno hlađenje) odbijaju. |
| `afterModes` | Implementira `AfterOperation`, uključujući zatražena zaustavljanja ili pomake u referentnu točku te zaustavljanja pri promjeni stezanja. |
| `liveTooling` | Implementira radijalnu obradu pogonjenim alatima s C kutovima vretena. |
| `partInSpindle` | Na glodalici zapisuje odsječak programa za izradak u vretenu: `G43 H` pripremka, nultočku obratka stanice na stolu i `M3` ili `M4`, bez izmjene alata, a X kao polumjer. |
| `axisInversion` | Implementira zrcaljeni X/Y tok podataka iz jezgre, uključujući promjene lukova i kompenzacije. Potrebno i za WCS zrcaljenja. |
| `probeAxisInversion` | Implementira provjereno mjerenje sondom na zrcaljenim osima stroja. |
| `threadHands` | Čita `SpindleDirection` i zapisuje smjer vrtnje vretena potreban za smjer navoja. |
| `workOffsetIndex` | Prima `WorkOffset` kao broj koji počinje od 1. Bez toga nultočke obratka 1–6 stižu kao `G54`–`G59`. |
| `workOffsetMax` | Najveći podržani broj nultočke obratka; zadano 6. Valjana deklaracija je cijeli broj od 1 do 1000. |
| `failOnWarning` | `true` znači da se cijeli program odbija ako jezgra ili skripta prijavi upozorenje. |
| `continuousThreading` | Implementira uranjanja s lomom strugotine kao jedan sinkronizirani lanac. Priručnik upravljačke jedinice mora potvrđivati podršku za sinkronizaciju preko uzastopnih blokova. |
| `taperThreading` | Čita `TaperThread` i `Taper` navoja, odnosno njegov konus (promjenu promjera po duljini uzduž navoja), te zapisuje navoj na konusu riječima upravljačke jedinice za konus (prolazi `G32 X Z F` ili riječ `R` u `G76`, u Fanuc postprocesoru za tokarilicu). Bez toga se navoj na konusu odbija i nikada se ne postprocesira kao ravni. |
| `rotariesBeforeTraverse` | `true` znači da skripta na sigurnoj visini Z, prije prvog X/Y pomaka, zakreće rotacijske osi u položaj svakog odsječka. Provjera prvog pomaka tada očitava obradak u položaju same operacije. Bez toga provjera očitava svaki položaj koji prethodni program može ostaviti. Vlastita korisnička skripta koja to deklarira dobiva napomenu na putanji alata. |
| `uprightReturn` | `true` znači da se skripta na početku svakog odsječka koji slijedi nakon nagnutog odsječka, prije njegova prvog X/Y pomaka, povlači na sigurnu visinu i vraća rotacijske osi na nulu. Bez toga jezgra odbija, i navodi ga po imenu, odsječak koji počinje bez zadanog kuta nakon odsječka koji je ostavio neku rotacijsku os izvan nultočke. |
| `uprightReturnModel` | Naziv modela stroja za koji vrijedi `uprightReturn`, za skriptu koja zapisuje rotacijsku os samo na jednom modelu stroja, primjerice `"FluidNC 4-axis"`. Na svakom drugom stroju jezgra skriptu čita kao skriptu koja ne deklarira `uprightReturn`. Bez toga deklaracija vrijedi na svakom stroju. |
| `traverseAtAxisTop` | `true` znači da skripta u svakom odsječku povlači os alata na vrh njezina hoda, zaustavlja se kako bi operater provjerio visinu vrha alata i putanju u X/Y, izvodi prvi X/Y pomak na toj gornjoj visini, a zatim se u vertikali početne točke spušta na programirani početak. Pri postprocesiranju provjera prvog pomaka tada uspoređuje sigurnosnu visinu s gornjom stranom pripremka i samo s napravama u toj vertikali. Bez toga provjera uspoređuje sigurnosnu visinu sa svakom napravom stezanja. Ova se deklaracija prihvaća samo od isporučenog postprocesora: vlastita korisnička skripta čita se bez nje. Postavlja je Heidenhain Klartext postprocesor. |
| `manualToolChange` | Popis načina ručne izmjene alata za koje skripta zapisuje zaustavljanje, tako da operater može provjeriti svaku izmjenu alata, primjerice `["manual-retract-top"]`. To su načini iz strojnog `tooling.tool_change`: `manual` i `manual-retract-top`. Ako stroj navodi ručni način koji skripta nema na popisu, jezgra odbija prije izvođenja ijedne hook funkcije i pritom po imenu navodi postprocesor i stroj. Skripta koja ima neki način na popisu također može odbiti svaki stroj na kojem njezin slijed zaustavljanja nije provjeren jer povrat alata i zaustavljanje ovise o parametrima stroja. |
| `trunnionInverseKinematics` | `true` znači da skripta postprocesira simultani 5-osni odsječak na stroju tipa AC stol-stol bez RTCP (`controller.rtcp: false`). Jezgra svaki blok preračunava u strojne koordinate `X Y Z A C` (B je 0) i svakom bloku s posmakom daje posmak s inverznim vremenom kao `InverseTimeFeed` (min^-1, za G93; null u brzom hodu i u prvom bloku pozicioniranja). `FeedRate` ostaje u mm/min. Jezgra odbija, i navodi po imenu, luk, ugrađeni ciklus, kompenzaciju polumjera alata, zapis mjerenja sondom, narezivanja navoja, plamenika ili mlaza, nepotpunu geometriju nagibnog okretnog stola i izračunati položaj izvan navedenog linearnog hoda. Bez toga skripta dobiva tok podataka nepromijenjen. |
| `trunnionDatum` | `true` znači da skripta čita montažu nagibnog okretnog stola za stezanje (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, svaki `X Y Z` u mm) i zapisuje svaki blok odjeljka od te radne nultočke. PARAM koji nije naveden zadržava zadanu vrijednost: `A.pivot` iz datoteke s opisom stroja, nulti odmak izratka, radnu nultočku u središtu okretne ploče C. Bez toga jezgra odbija odjeljak koji navodi jednu od te tri vrijednosti i imenuje ga u poruci. Iznimka je simultani odjeljak koji ispisuje prolaz `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (zadano) ili `"crlf"`: završetak svakog programskog retka. Jezgra ga čita nakon `onClose`, pa ga `onOpen` može postaviti iz deklarirane opcije. Druge se vrijednosti odbijaju i imenuju u poruci. |
| `linearizeArcs` | `true` zapisuje svaki zapis luka kao ravne tetive kroz `onLinear`, za upravljačku jedinicu bez G2/G3. Visina luka nad tetivom je `chordTolerance` (mm, 0.01 kada nije navedena). Jezgra čita oboje nakon `onOpen`; `chordTolerance` koji nije pozitivan broj odbija se i imenuje u poruci. |
| `explains` | `"paren"` ili `"semi"`. Postprocesor mora dodati `explain(...)` svojim blokovima. |
| `commentMax` | Najveća duljina komentara s objašnjenjem, uključujući graničnike; zadano 60. Kada je Explain uključen, mora biti cijeli broj od 8 do 255. |
| `explainWords` | Neobavezna značenja dijalekta: tekst, `""` za izostavljanje značenja ili `{said: "...", takes: "S"}` za uključivanje riječi s vrijednošću. |
| `explainTool` | `"station-offset"` za riječi alata na tokarilici kao što je T0101; inače upotrijebite zajedničko tumačenje alata. |
| `declaredOptions` | Tipizirane opcije koje prikazuje glavna aplikacija i koje se prihvaćaju putem CLI-ja, MCP-a i skripti. Vidi u nastavku. |
| `wireEdm` | Implementira odjeljke žične erozije, uključujući njihov EDM režim obrade. |
| `floatingTapping` | Implementira urezivanje navoja s plivajućim držačem kada je izričito zatraženo. Ne pretvara kruto urezivanje navoja u plivajuće urezivanje navoja. |
| `tapChipBreak` | Zapisuje korak urezivanja navoja s lomljenjem strugotine (ciklus urezivanja navoja s `Q` većim od nule) u ciklusu koji održava vreteno i posmak sinkroniziranima ili ga odbija i imenuje u poruci. Bez toga se urezivanje navoja s lomljenjem strugotine odbija. Postavlja ga samo Fanuc postprocesor: `Q` na `G84` nakon `M29 S`, uz uključenu njegovu opciju **Rigid tap M29 before G84**. |
| `fineBoring` | Implementira ciklus finog rastokarivanja s njegovim izmjerenim bočnim pomakom. |
| `millSpindleReverse` | Implementira M04 za alat za glodanje s lijevim smjerom rezanja. |
| `leftHandTapping` | Čita `TapHand left` i zapisuje ciklus urezivanja lijevog navoja (G74 uz M04 na Haas postprocesoru). Bez toga se lijevi ureznik odbija. |
| `wcsRotation` | Implementira zakretanje WCS-a na strani upravljačke jedinice. Stroj također mora navesti da podržava zakretanje koordinata. |
| `toolChangeMacros` | Neobavezni NC nizovi `{before: "...", after: "..."}` oko prve izmjene alata i oko svakog različitog broja alata. Ponovljeni brojevi alata i dalje pozivaju hook. |

Definirajte `workOffsetName(n)` kako bi se u korisničkom sučelju prikazao naziv koji upravljačka jedinica daje indeksiranoj nultočki obratka `n`. To je pomoćna funkcija za prikaz, a ne hook gibanja. Stezanje s izratkom u vretenu ispisuje svaki odjeljak na nultočki obratka stanice na stolu za njegov alat, a ne na mjestu nultočke obratka tog stezanja. Odbijanje zakrenute nultočke obratka imenuje tu riječ stanice. NC simulacija čini isto za aktivno stezanje s izratkom u vretenu: program koji navodi riječ stanice odbija se i imenuje u poruci (riječ, alat na stolu i stezanje, a ni ishodište koje zada pozivatelj to ne poništava), a riječ koju ne navodi nijedna stanica u upotrebi odbija se kao nepodudaranje koje imenuje riječi stanica. Postprocesor takav odjeljak polaže na XZ meridijan i zrcali stanicu `+X`, što simulacijski koordinatni okvir ne može invertirati. Ispisani G-kod se ne mijenja. Zakrenuta nultočka obratka u stezanju s izratkom u vretenu odbija se uz navođenje razloga: odjeljak stanice na stolu je položaj izratka gledan iz alata na stolu i ne nosi zakretanje WCS-a. NC simulacija odbija i zakrenuti WCS jer preslikava samo nezakrenuti WCS (ishodište i predznak osi, bez zakretanja).

Nedeklarirani `serves` ne dopušta plazma ni EDM obradu. Na drugim strojevima aplikacija također provjerava koristi li postprocesor dijalekt za glodanje ili tokarenje.

Svaki unos `declaredOptions` ima `type` i odgovarajući `default`. Tipovi su `boolean`, `integer`, `number`, `string` i `enum`. Neobavezna polja su `title`, `description`, `group`, `min` i `max`. Za enum je potreban neprazan `choices`: nizovi znakova ili objekti `{id, title}`. Na primjer: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprocesor čita razriješenu vrijednost kao `postOptions.pauses`. Nazivi opcija glavne aplikacije, uključujući `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` i `BetweenSetups`, rezervirani su.

## Redoslijed hookova i argumenti

Inicijalizacija učitava skriptu, provjerava opcije i podržane transformacije koordinata, a zatim objavljuje `machine`, `program`, `programTools` i `postOptions`. Jednom poziva `onOpen()`. Zapisi se zatim izvode redoslijedom u toku podataka. Tablica opisuje događaje, a ne zahtjev da se pozove svaki redak. `onClose()` izvodi se jednom nakon posljednjeg zapisa.

| Događaj | Hookovi i argumenti |
|---|---|
| Početak programa | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Parametar `SpindleSpeed` zatim poziva `onSpindleSpeed()` bez argumenata. |
| `TOOL` | `onToolChange(number, name)`, unutar svih makronaredbi za izmjenu alata. |
| Granice odjeljka | `onSection()` i `onSectionEnd()`. Oznaka nije argument. |
| Gibanje | Najprije `onCommand(name)`: `Rapid`, `Linear` ili `Circular`; zatim `onRapid()`, `onLinear()` ili `onCircular()`. Poniranje koristi `onPlunge()` ako je definiran, inače `onLinear()`. |
| Ciklus | `onCommand("Drilling")`, zatim `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` za pozitivno vrijeme čekanja i `onCycleEnd()`. |
| Upozorenje | `onComment(text)`. I dalje se broji kao upozorenje, čak i ako hook ne ispiše ništa. |
| Kompenzacija | `onRadiusCompensation(side)`, gdje je strana `left`, `right` ili `off`. |
| Granice ciklusa narezivanja navoja | `onThreadCycle()` i `onThreadCycleEnd()`. Izričiti prolazi gibanja i dalje slijede; postprocesor s ugrađenim ciklusom mora te prolaze sam filtrirati. |
| Rukovanje izratkom | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Zahtjev za mjerenje | `onProbe()`. To je odvojeno od gibanja pri mjerenju sondom. |
| Gibanje i rezultat mjerenja sondom | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plazma zaglavlje i plamenik | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Oznaka točke | `onMark()`: jedna oznaka u točki u kojoj je završio posljednji zapis gibanja, pod zaglavljem `PLASMA` koje navodi `MARK<ms>`. `properties.MarkDwell` je vrijeme u sekundama. `properties.MarkHead` je `torch` ili `marker`; za `marker`, `machine.markingHead` daje `dx`, `dy` (mm), `on` i `off` ili je `null` kada datoteka s opisom stroja ne navodi glavu za označavanje. Jezgra odbija `MARK` kada skripta nema `onMark`, kada nijedno zaglavlje ne navodi vrijeme čekanja ili kada je plamenik upaljen. |
| Zaključavanje plazma THC-a | `onThcOff()` pokreće zaključavanje regulacije visine prije njegova prvog gibanja. `onThcOn()` završava zaključavanje nakon njegova posljednjeg gibanja. Nijedan od ta dva hooka ne prima argumente. |
| Vrijeme čekanja plazma plamenika | `onTorchDwell(seconds)`: upaljeni plamenik miruje `seconds` (od 0.001 do 60) u točki u kojoj je završio posljednji zapis gibanja - to je vrijeme čekanja na oštrom kutu prema pravilu za kutove. Jezgra odbija `DWELL` kada skripta nema `onTorchDwell` ili kada nijedan plamenik nije upaljen. |
| Plazma imenovani signal | `onSignalOn()` pokreće signal prije njegova prvog gibanja. `onSignalOff()` ga završava nakon njegova posljednjeg gibanja. Nijedan od ta dva hooka ne prima argumente; naziv je u `properties.Signal`. |
| Mlaz za rezanje vodenim mlazom | `onJetOn()` i `onJetOff()`: mlaz se otvara prije sljedećeg zapisa gibanja i zatvara nakon prethodnoga, pod zaglavljem `WATERJET` odjeljka. |
| Kraj programa | `onClose()` |

Samo doslovni `false` iz `onCommand` filtrira to gibanje ili ciklus. Jezgra broji filtrirane zapise i prikazuje ih u tragu izvođenja. Filtrirano gibanje ne pomiče položaj u jezgri: sljedeći zapis počinje u posljednjoj točki koju je program zapisao. Filtrirani ciklus ipak počinje sljedeći lanac kod rupe (X, Y, R). Program s filtriranim zapisom nije potpun. Aplikacija ga odbija i ne zapisuje datoteku; poruka o odbijanju navodi njihov broj i svaki `message()` postprocesora. Naredba `post` također ga odbija, osim ako navedete `--allow-swallowed`. Hookovi životnog ciklusa, uključujući događaje sonde i plamenika, zaobilaze `onCommand`. Većina hookova može izostati, ali jezgra odbija obradu ako nedostaju hookovi za kompenzaciju, zaštićeno mjerenje sondom ili upravljanje plamenikom kada se pojave ti zapisi. Zaključavanja THC-a i imenovani signali zahtijevaju oba hooka svog para i upaljeni plamenik. Ostalo nepodržano ponašanje mora pozvati `message()` s jasnim uzrokom.

## Ulazni zapisi

Tok `.cnc` počinje s `; HSMW-CNC v1`. Bez tog zaglavlja parser prihvaća stariji format `.cl`. Geometrija koristi cjelobrojne mikrometre; posmaci koriste mm/min pomnožene s 1000; riječi rotacijskih osi koriste tisućinke stupnja. Hookovi primaju milimetre, mm/min, stupnjeve i sekunde. Parser normalizira starije oznake ciklusa u programski redoslijed prije dodjele indeksa zapisa za trag izvođenja.

| Zapis | Sadržaj |
|---|---|
| `PARAM name value` | Imenovana vrijednost; nizovi znakova mogu sadržavati razmake. Realne vrijednosti u zapisivaču koriste šest decimalnih mjesta. |
| `WARN text` | Upozorenje provjere, broji se i prosljeđuje u `onComment`. |
| `TOOL number name` | Broj alata u biblioteci (brojanje počinje od 1) i njegov naziv. |
| `SECTION label` / `ENDSECTION` | Granice operacije. |
| `Rapid X i Y i Z i` | Apsolutna krajnja točka brzog hoda. |
| `Feed X i Y i Z i F i` | Apsolutna krajnja točka posmičnog gibanja i posmak. |
| `Plunge X i Y i Z i F i` | Apsolutna krajnja točka poniranja i posmak. |
| `Arc CW` ili `Arc CCW`, a zatim XYZ/F i dvije riječi središta | `I J` odabire XY, `I K` odabire XZ, `J K` odabire YZ. Središta su apsolutna, unatoč nazivu svojstva `IJKIncrement`. |
| Sufiks gibanja `A i B i C i` | Programirani kutovi alata (kutovi koje naređuje program). Oni određuju položaj vrha; ne podrazumijevaju kompenzaciju zakretne točke. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Ugrađeni ciklus. R je visina povrata, ENTRY visina ulaza, Q korak bušenja, P vrijeme čekanja u milisekundama, AT sidrište lanca. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Uključite ili isključite kompenzaciju na sljedećem gibanju. Bez WEAR putanja alata koja slijedi je kontura izratka; uz WEAR to je putanja središta glodala. |
| `THREAD …` / `THREAD END` | Opis izvornog ciklusa narezivanja navoja oko izričitih prolaza. Obavezne riječi navedene su u nastavku. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Rukovanje izratkom; stanice prijenosa broje se od 1. |
| `PROBE i` | Zahtjev za mjernu toleranciju. |
| `GUARD x y z F feed` | Zaštićeno pozicioniranje sonde koje se zaustavlja pri dodiru. |
| `TOUCH x y z EXPECT x y z F feed M index` | Cilj sonde, očekivana točka okidanja, posmak i indeks mjerenja. Upotrijebite `-` ako nema mjerenja. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Inkrementalno odmicanje od točke okidanja sonde, očekivana krajnja točka i posmak. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Rezultat mjerenja sondom: postavite nultočku obratka n (0–5) ili samo potvrdite. Ponovite skupine AXIS za mjerene osi. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Širina reza, visine, kašnjenje, kompenzacija i način posmaka za odjeljak. Visine i kašnjenje koji nisu navedeni prepuštaju se automatici upravljačke jedinice. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, neobavezno `PARENTid SMALLfactor` | Započnite konturu; SMALL je faktor posmaka pomnožen s 1000. |
| `TORCH OFF Cid` | Završite istu konturu. Brzi hod nije dopušten dok je plamenik upaljen. |
| `MARK` | Jedna oznaka (utisnuta točka, kao od točkala) na kraju prethodnog zapisa gibanja. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Zaključavanje visine plazma plamenika i imenovani signali. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Zaglavlje odjeljka za rezanje vodenim mlazom, ispred njegova `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Otvara ili zatvara mlaz za jednu konturu. |
| `START X i Y i Z i` / `END` | Naslijeđene oznake položaja, obrađuju se bez hook funkcije. |

Vrste ciklusa su `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` i `FINEBORE`. Parser prihvaća i spojene ili odvojene riječi s ključem, kao što su `X1000`, `X 1000`, `X:1000` ili `X=1000`. Zapisi navoja zahtijevaju `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; neobavezne su zastavice `ALT 1`, `REP 1`, `DIP 1` i `AIR 1` (dostavno gibanje ciklusa brzim hodom odvija se u slobodnom prostoru, izvan materijala). LEAD je decimalna vrijednost u milimetrima; ANGLE je u stupnjevima. Ostale geometrijske riječi su u mikrometrima. HAND je `right` ili `left`.

## Svojstva dostupna hook funkcijama

`properties` (također `W`) sadrži akumulirane parametre i vrijednosti trenutačnog zapisa. Prije upotrebe provjerite neobavezne vrijednosti. Rotacijske riječi koje nedostaju ne postoje, umjesto da budu jednake nuli. Za izlaz u odnosu na nultočku obratka oduzmite `OriginX/Y/Z` od apsolutnih položaja. Nemojte oduzimati ishodište od inkremenata. Mehanizam primjenjuje deklarirane transformacije WCS-a i osi stroja prije hook funkcija.

| Svojstva | Značenje |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Točka prije zapisa i njegova krajnja točka, u mm. XYZ ciklusa označava središte u XY i donji Z. |
| `A`, `B`, `C` | Neobavezni zadani kutovi u stupnjevima. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objekt apsolutnog središta `{I,J}`, `{I,K}` ili `{J,K}`; ravnina `XY`, `XZ`, `YZ`; smjer `CW` ili `CCW`. |
| `FeedRate` | Posmak u mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identitet i geometrija alata. Polumjer zaobljenja ugla alata uključen je samo kada je pozitivan. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; neobavezni zahtjevi `reverse` za vreteno; neobavezni rad `radial` pogonjenim alatom. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indeks nultočke obratka ili naslijeđena G-riječ te ishodište stezanja u mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Granice pripremka i polumjer koji pripremak opisuje pri tokarenju, u mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Zrcaljena slova X/Y; zakret WCS-a oko osi Z (yaw) u stupnjevima; način rotacije `bake` ili `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Zahtjev za rashladno sredstvo, radnja na kraju odjeljka i naziv sljedećeg stezanja pri promjeni stezanja. Ako rashladno sredstvo nije navedeno, to znači flood; ako radnja nije navedena, to znači nastavak. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Visine odjeljka u mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitet i komentari; orijentacija tokarskog alata 1–9 definira i kontrolnu točku vrha alata za primjenjive odjeljke tokarenja. |
| `command` | Naziv događaja gibanja ili životnog ciklusa. |
| `Advance`; `From`, `To`; `Tolerance` | Pomak pri umetanju materijala u mm, prijenosne stanice, tolerancija mjerenja u mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Strana, polumjer u mm i `control` ili `wear`. |
| `CycleType`, `TappingMode` | Namjena ciklusa; FLOATINGTAP postaje `TAP` s `floating`, dok TAP koristi `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Visine povrata i ulaza ciklusa, korak bušenja (peck) u mm, vrijeme čekanja u sekundama, posmak; posmak naslijeđenog ciklusa može biti null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Posmak razvijenog lanca i najniži Z; bočni pomak pri finom izbušivanju. Te vrijednosti mogu biti null kada nisu dostupne. |
| `LinearMovementIncludeOpts` | `{L:[1]}` za poniranja. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Krajnja točka i dimenzije ciklusa narezivanja navoja. Kutovi su u stupnjevima, duljine u mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Logičke vrijednosti ciklusa narezivanja navoja. Prethodni PARAM također može navesti ChipBreakDips. |
| `SetWorkOffset` | Odredište rezultata mjerenja sondom: **broji se od 0**, 0–5 za G54–G59; -1 ne postavlja nijedno. To se razlikuje od WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Nazivna točka okidanja pri dodiru sondom u mm, posmak mjerenja sondom u mm/min i indeks mjerenja (-1 ako ga nema). Zaštitni pomak sonde također koristi Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Inkrementalno odmicanje pri povratu sonde u mm. Njegova točka EXPECT ažurira položaj u mehanizmu. |
| `Axes` | Polje rezultata mjerenja sondom s elementima `{Axis, Expected, Measures}`: slovo osi, očekivana koordinata u mm i indeksi mjerenja. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Širina reza u mm; `control`/`computer`; neobavezne visine u mm i kašnjenje u sekundama; `auto`/`stated`; obrnuti smjer. Briše se na ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id konture plamenika, `outer`/`inner`/`open`, neobavezna nadređena kontura i faktor posmaka. |
| `EdmCondition`, `WireSide` | Id režima obrade žicom i komentar `die`/`punch`. Pomaci žice opisuju putanju alata po središtu žice. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Režim obrade potopne elektroerozije, pickup u mm, vrsta i polumjer orbitiranja. Trenutačni postprocesor za potopnu elektroeroziju odbija orbitiranje. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Konus u stupnjevima, odmaci gornje vodilice u mm ili opis uparivanja za 4 osi. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Konus zadan riječju za kut: `angle`, `mitre`/`cone`, programirana ravnina Z, kut s predznakom. Oni zamjenjuju U/V gdje je primjenjivo. |

## Globalne varijable i pomoćne funkcije preludija

`currentPosition` je položaj `{X,Y,Z}` prije trenutačnog zapisa gibanja. `program` sadrži `{number, numbered, comment}`; `programNumber` je isti broj. Zadani broj je 1; zadani komentar je prazan. `programTools` je polje elemenata `{number, name, diameter, kind}` za zaglavlja. `postOptions` sadrži izbore aplikacije domaćina i razriješene deklarirane opcije. Za jedinicu programa koristite `postOptions.Units` (zadano `mm`). Za izlaz u inčima podijelite duljine i posmake s 25.4 i zapišite način jedinica prije gibanja. `machine.units` opisuje vlastite jedinice datoteke s opisom stroja.

`machine` daje naziv/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` i `safeRetractZ`. Vrsta stroja i podaci o EDM-u uključeni su kada je primjenjivo. Nepoznata visina povrata je null. Nikada nemojte pretpostaviti da je Z0 stroja siguran. Izlaz za RTCP zahtijeva geometrijsku podršku stroja.

| Pomoćna funkcija | Ponašanje |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Dodaje u redak na čekanju. writeWord zanemaruje null, undefined i prazne nizove znakova. |
| `writeln(s)` | Dodaje i ispisuje neprazni redak na čekanju. |
| `writeBlock(...parts)` | Ispisuje redak na čekanju, spaja neprazne dijelove razmacima i emitira blok. |
| `writeAddress(letter, value, dp)` | Dodaje slovo i formatirani broj; zanemaruje vrijednosti null/undefined. Ne dodaje razmak. |
| `writeComment(s)` | Emitira zagrade; ugniježđene zagrade i upravljačke znakove zamjenjuje razmacima. |
| `writeBlankLine()`; `linesWritten()` | Emitira prazan redak; ispisuje redak na čekanju i vraća broj izlaznih redaka. |
| `getProperty(k)`; `setProperty(k,v)` | Čita ili mijenja trenutačni objekt svojstava. |
| `message(s)` | Dodaje upozorenje. Ne emitira NC tekst i blokira zapisivanje u aplikaciji. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Fiksni broj decimala s uklonjenim završnim nulama; zadano 3 decimale. Neispravni brojevi postaju `"0"`; najprije ih provjerite. Ove funkcije ne pretvaraju jedinice. |
| `formatFeed(v)` | Zaokružuje pozitivan konačan posmak na cijeli broj; neispravne ili nepozitivne vrijednosti postaju `"0"`. |
| `setLanguageVersion(v)` | Prihvaća se i zanemaruje. |
| `explain(...words)` | Komentar s objašnjenjem ili prazan tekst kada je Explain isključen. Prihvaća i jedno polje. Postprocesor ga mora dodati. |
| `rotaryRate(letter)` | Granica posmaka rotacijske osi stroja, a ako je nema, granica brzog hoda, u stupnjevima/min; 0 kada nije navedena. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Ograničava posmak na temelju linearne duljine u mm i parova `[degrees, degrees/min]`. Način je `composite` ili `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Vraća `{feed,capped}` ili `{refuse:text}` za geometriju obrađenu postprocesorom. prev sadrži prethodne kutove; step i origin (ishodište) opisuju zaokruživanje izlaza. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Očitava zaokruženi posmak u mm/min; stvara konzervativno zaokruženu ograničenu F riječ ili prazan tekst ispod najmanje upotrebljive vrijednosti. |

Mehanizam upravlja izlaznim međuspremnikom `OUT`, retkom na čekanju `LINE` i poljem upozorenja `MESSAGES`. Koristite pomoćne funkcije umjesto izravnog mijenjanja tih međuspremnika. Zadani `onComment` prepisuje tekst u izlaz. Zadane hook funkcije za izradak zapisuju komentare; zadani `onProbe` zapisuje toleranciju kao komentar. Ove zadane funkcije ne implementiraju dodavač, prijenos između stanica ni protokol mjerenja.

Nemojte ovisiti o vremenu ni o slučajnosti. Jednak ulaz mora dati jednak izlaz. Hook funkcije imaju ograničene proračune za petlje, rekurziju, stog i izlaz. Prekoračenje ograničenja je pogreška, a ne dopuštenje za objavu nepotpunog programa.

## Odbijanja: uzrok i ispravak

Aplikacija provjerava dokument prije pokretanja postprocesora. Također odbija svako upozorenje mehanizma. Pri odbijanju ostavlja postojeću izlaznu datoteku nepromijenjenom. Samostalni alat drukčije postupa s upozorenjima, što je opisano u nastavku. Poruke mogu sadržavati naziv operacije, stezanja, stroja ili postprocesora ispred teksta iz ove tablice. Pročitajte te nazive kako biste pronašli postavku na koju se poruka odnosi.

| Tekst poruke ili prepoznatljive riječi | Uzrok i ispravak |
|---|---|
| `no operations to post` / `every operation is suppressed` | Stvorite operaciju ili uključite neku u program. |
| `fix the tool before posting` | Alat nedostaje ili nije prikladan. Prije generiranja odaberite ispravan alat. |
| `no toolpath yet - generate it first` | Generirajte navedenu operaciju. |
| `inputs moved since generation - regenerate before posting` | Promijenio se ulazni podatak. Ponovno generirajte i provjerite operaciju. |
| `post blocked -`, a zatim problemi iz verifikacije | Otklonite navedeni problem: neželjeno zarezivanje alata u dio, sudar, granice, stezni pribor, pregled ili stezanje. Pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md). |
| Nepodudaranje vrste stroja i postprocesora; `serves` | Odaberite postprocesor za stvarnu vrstu stroja. Prilagođeni postprocesor mora navesti vrste strojeva koje implementira. |
| Jedinica programa / `programUnits` | Odaberite podržanu jedinicu programa ili ispitani postprocesor za tu jedinicu. |
| `EndUnits` / `endUnits` | Uklonite zatraženu promjenu jedinica na kraju (end-unit) ili upotrijebite postprocesor koji je implementira. |
| `Explain G-code is on` | Isključite Explain ili implementirajte podržani oblik komentara. Ispravite neispravan commentMax ili tablicu objašnjenja. |
| `does not declare coolantModes` | Upotrijebite Flood ili postprocesor koji čita zatraženo rashladno sredstvo. Potrebno je ispraviti i kôd rashladnog sredstva ako nedostaje u opisu stroja. |
| `does not declare afterModes` | Upotrijebite Continue, odaberite prikladan način Between setups ili upotrijebite postprocesor koji zapisuje potrebno zaustavljanje ili odlazak u referentnu točku. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` ili `millSpindleReverse` | Postprocesor ne može izraziti zatraženo ponašanje vretena ili navoja. Odaberite ispitani postprocesor koji ga podržava; nemojte samo dodati zastavicu. |
| `floatingTapping is not declared` / pomak ili mogućnost finog izbušivanja | Upotrijebite postprocesor koji implementira taj ciklus. Za fino izbušivanje provjerite generirani bočni pomak. Fanuc postprocesor zapisuje `G76` s `Q` samo kada datoteka s opisom stroja navodi `spindle.orientation: true` i `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` ili `-Y`, kako ga postavlja parametar upravljačke jedinice br. 5101) i kada pomak operacije leži u tom smjeru. |
| `does not declare tapChipBreak` | Upotrijebite Fanuc postprocesor s uključenom opcijom **Rigid tap M29 before G84** ili odaberite običan ciklus urezivanja navoja. Nemojte samo dodati zastavicu: upravljačka jedinica mora održavati vreteno i posmak sinkroniziranima dok ureznik izlazi iz provrta. |
| `work offset … is not a work offset number` | Postavite cjelobrojni broj nultočke obratka od 1 do 1000, uz ograničenje postprocesora. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Odaberite nultočku obratka koju podržavaju upravljačka jedinica i postprocesor ili upotrijebite postprocesor koji je podržava. |
| `axisInversion` / `probeAxisInversion` / odbijanje zbog invertirane osi | Upotrijebite postprocesor ispitan za stvarnu konfiguraciju osi. Ispravite nepodržanu definiciju osi stroja. |
| `WcsRotation Control` / `wcsRotation` | Upotrijebite Bake into XY ili podržanu upravljačku jedinicu i postprocesor. Rotacija Control ne može se kombinirati s invertiranim osima. |
| `on a rotated work offset is not supported` | Za navedeno ponašanje pri mjerenju sondom, EDM-u, narezivanju navoja, radu pogonjenim alatom, rotacijskoj osi ili luku izvan ravnine XY upotrijebite nezakrenuto stezanje. |
| `does not define onRadiusCompensation` | Upotrijebite računalnu kompenzaciju (computer) ili implementirajte hook funkcije za kompenzaciju u upravljačkoj jedinici i sigurne ulazne i izlazne pomake. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` ili `onProbeResult` | Upotrijebite postprocesor s potrebnim protokolom zaštićenog mjerenja sondom. Običan posmak nije sigurna zamjena. |
| `wireEdm` / `does not serve a sinker EDM` | Odaberite ispravan EDM postprocesor i unesite podatke o režimima obrade i kodovima za svoj stroj. |
| Upozorenje o plameniku, zaglavlju ili konturi | Ispravite tok: jedno zaglavlje, podudarni id-ovi ON/OFF, nema brzog hoda dok plamenik gori i nema upaljenog plamenika na kraju odjeljka ili programa. Implementirajte obje hook funkcije za plamenik. |
| `post blocked - … warning(s)` | Pregledajte svako upozorenje, uključujući WARN iz toka i pozive message iz skripte. Ispravite uzrok i ponovno pokrenite postprocesor. |
| `post engine:` / pogreška skripte / pogreška parsiranja | Ispravite navedeni redak izvornog koda, ulazni zapis, opciju ili podatke o stroju. |
| `post output line limit exceeded` / ograničenje petlje ili rekurzije | Uklonite nekontrolirano širenje ili rekurziju. Nemojte koristiti nepotpun izlaz. |

Postprocesori mogu odbiti program i zbog granica specifičnih za upravljačku jedinicu: broj okretaja, sigurni povrat alata, sigurnosna visina (clearance), posmak ugrađenog ciklusa, podrška za urezivanje navoja ili režim EDM obrade. Na temelju navedenog podatka ispravite stroj ili operaciju. Zadržite odbijanje dok ponašanje upravljačke jedinice ostaje nepotvrđeno.

## Samostalno pokretanje postprocesora

Iz preuzetog izvornog koda izgradite samo samostalni softverski alat:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Instalirane verzije mogu izravno pozvati `post` (`post.exe` u sustavu Windows). Dodajte `--machine path/to/machine.mch` kako biste zadali podatke o stroju. Za deklarirane opcije dodajte `--option key=value`, što se može ponoviti više puta; alat provjerava ključ, tip i raspon. `--units` prihvaća samo `mm` ili `inch`. `--program <n>` postavlja broj programa u O-riječi (od 1 do 99999), a `--comment <text>` komentar programa u retku O-riječi. Na primjer, `--option airTest=true` daje Haas program za probni rad u zraku. Tri pozicijske putanje datoteka uvijek su skripta, ulazni tok i izlazni program.

Pročitajte `example.nc`, popis upozorenja i `trace.txt`. Blok u zapisu praćenja navodi ulazni zapis i retke koje je on proizveo. Za filtrirani zapis piše `(no output)`; blokovi zaglavlja i kraja nemaju indeks zapisa. JavaScript dijagnostika označava `user.cps` s položajima u izvornom kodu koji se broje od 1.

**Ovaj softverski alat ne provodi verifikacijsku provjeru dokumenta.** Zapisuje izlaz i vraća uspjeh čak i kad jezgra prijavi upozorenja. Postoji jedna iznimka: kad je `onCommand` filtrirao neki zapis, alat ne zapisuje program i vraća neuspjeh. `--allow-swallowed` zapisuje nepotpuni program; progutani pomak i dalje ostaje na posljednjoj zapisanoj točki, a progutani ciklus i dalje počinje na provrtu. Upozorenja idu na stderr ili u `--log` ako je zadan, i pri tom neuspjehu, a zapisuje se i zapis praćenja. Dnevnik se zapisuje samo kad postoje upozorenja, pa stari dnevnik može biti zastario; za svako pokretanje upotrijebite nove putanje. Pogreške pri parsiranju, u skripti, opcijama i datotekama vraćaju neuspjeh. Alat zapisuje program, dnevnik i zapis praćenja u privremenu datoteku pokraj ciljne, a zatim je preimenuje preko ciljne. Ako zapisivanje ne uspije, pogreška navodi datoteku, a program koji je već bio na toj putanji ostaje kakav je bio: pod njegovim imenom ne ostaje napola zapisan program. Ne šaljite ovaj izlaz za otklanjanje pogrešaka na stroj kao verificirani program.

## Mali cjeloviti primjer

Ovaj postprocesor proizvodi tekstualni zapis praćenja, a ne izvršivi G-kod. Namjerno odbija druge vrste kretanja kako bi nepodržani zapis ostao vidljiv. Spremite ga kao `example.cps`:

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

Spremite ovo kao `example.cnc` i pokrenite gornju naredbu:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Izlaz čine točno ova četiri retka, od kojih svaki završava znakom novog retka:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
