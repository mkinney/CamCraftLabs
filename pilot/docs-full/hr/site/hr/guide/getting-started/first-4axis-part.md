+++
title = "Vaš prvi 4-osni dio"
description = "Izrežite četiri zaravni i poprečni utor na okrugloj šipki pomoću Tormach 770MX i microARC 4, jednu po jednu indeksiranu plohu (3+1)."
weight = 6
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ovaj vodič od početka do kraja izrađuje jedan mali dio na stroju **Tormach 770MX** s okretnim stolom **microARC 4**: okruglu šipku sa zaravni na svakoj od četiri strane i poprečnim utorom na jednoj od njih. Obrada je *indeksirana*, naziva se i 3+1: os A zakrene šipku u zadani kutni položaj i stane, a zatim se izvodi običan 3-osni rez. Os A nikada se ne okreće tijekom reza.

Trebate datoteku stroja `tormach-770mx-microarc4.mch` i postprocesor `tormach.cps`. Oboje se isporučuje uz CamCraft, kao stroj `Tormach 770MX + microARC 4` i postprocesor `Tormach PathPilot`.

Popratne datoteke u repozitoriju:

- `examples/first-4axis-part.camproj`: dovršeni projekt.
- `examples/models/first-4axis-part.obj`: model gotovog dijela.
- `examples/first-4axis-part.nc`: program koji projekt generira postprocesorom. Svaki isječak G-koda na ovoj stranici kopiran je iz te datoteke.

Otvorite projekt u aplikaciji pomoću **Open** ili ga postprocesirajte iz [naredbenog retka](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Kontinuirana 4-osna obrada, pri kojoj se A okreće tijekom reza, drugačiji je posao i ovdje se ne obrađuje. `tormach.cps` ga postprocesira. Četiri ručno napisana ispitivanja gibanja u simulatoru PathPilot potvrđuju ponašanje upravljačke jedinice. Postprocesirani kontinuirani program još treba provjeriti na simulatoru i na stvarnom stroju. Pogledajte [Vaš prvi kontinuirani 4-osni program](@/guide/getting-started/first-continuous-4axis-part.md), [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md) i [Što postprocesor odbija](#what-the-post-refuses) u nastavku.

U ovom je vodiču stezna glava na lijevoj strani radnog stola. Za okretnu os na desnoj strani pogledajte [Okretna os na desnoj strani radnog stola](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Dio i način njegova stezanja

Pripremak je okrugla šipka od aluminija 6061 promjera 3/4 in, duljine najmanje 2.5 in. Stegnite je u steznu glavu microARC 4 tako da 1.5 in viri iz čeljusti. Svaki je rez plitak, pa je rizik pri prvom pokretanju malen.

| Operacija | Zakret | Alat | Rez |
|---|---|---|---|
| Zaravan A-90 | `G0 A-90` | T1, ravno vretenasto glodalo 1/4 in | Zaravan 0.020 in ispod vanjske površine šipke |
| Zaravan A0 | `G0 A0` | T1 | Zaravan 0.015 in ispod vanjske površine na gornjoj strani |
| Zaravan A90 | `G0 A90` | T1 | Zaravan 0.018 in ispod vanjske površine, nasuprot A-90 |
| Zaravan A180 | `G0 A180` | T1 | Zaravan 0.021 in ispod vanjske površine, nasuprot A0 |
| Poprečni utor A0 | `G0 A0` | T2, ravno vretenasto glodalo 1/8 in | Utor širine 1/8 in poprijeko gornje zaravni, 1/2 in od slobodnog kraja, 0.030 in ispod vanjske površine šipke |

Poprečni utor označava stranu koja je bila gore pri A0.

Svaka zaravan ima zaobljene krajeve jer je alat od 1/4 in izrađuje u jednom prolazu uzduž šipke. Na središnjici zaravni svaki kraj seže 0.125 in dalje od raspona koji prijeđe središte alata. Model `first-4axis-part.obj` sadrži te zaobljene krajeve.

CamCraft ne stvara po jedno stezanje za svaki kut. Jedno stezanje sadrži svih pet operacija, a svaka operacija ima vlastiti zakret. Pravila na kojima se temelji ova stranica potražite u [Indeksirana obrada](@/guide/multi-axis/indexed.md).

## Stroj, postprocesor i mjerna jedinica

1. **Postavite stroj.** U pregledniku kliknite redak **Machine**. Na popisu **Library** odaberite `Tormach 770MX + microARC 4`. Stroj se odmah postavlja. Datoteka stroja navodi okretnu os naziva A oko X bez ograničenja hoda (PathPilot smatra os A kontinuiranom, bez softverskog ograničenja). Navodi i `nose_to_axis` 10.6 (u inčima, od nosa vretena do središnjice osi A kad je Z na vrhu). [Provjera prostora za zakretanje](@/guide/multi-axis/checks.md) koristi taj broj.
2. **Odaberite postprocesor.** U pregledniku kliknite redak **Post** i na popisu odaberite `Tormach PathPilot`.
3. **Postavite mjernu jedinicu.** Na istoj stranici, u retku **Program units**, odaberite **Inches**. Jedinica dokumenta ujedno je jedinica postprocesiranog NC programa, pa ovaj program počinje s `G20`.

## Model, pripremak i nultočka obratka

1. **Uvezite model.** Odaberite **File** > **Import model…** i odaberite `examples/models/first-4axis-part.obj`. Datoteka OBJ nema mjernu jedinicu i CamCraft njezine brojeve čita kao milimetre. Stranica Stock prikazuje veličinu modela: 1.5 x 0.75 x 0.75 in. Os šipke je os X. Slobodni kraj je na X 0, a os prolazi kroz Y 0, Z 0.
2. **Prilagodite pripremak.** Otvorite izbornik grupe **Setup** (kliknite njezin naziv ispod gumba) i odaberite {{ <icon name="tree-stock" /> }} **Stock**. Odaberite **Box** i **Around the model** te postavite **Add sides**, **Add top** i **Add bottom** na 0. Svaka se vrijednost primjenjuje kada napustite njezino polje. Pripremak je sada kvadar u koji stane okrugla šipka: **Length (X)** 1.5, **Width (Y)** 0.75 i **Height (Z)** 0.75, uz (pod **Position and rotation**) **X center** -0.75, **Y center** 0 i **Z bottom** -0.375. Pripremak Cylinder uvijek stoji uzduž Z, pa ne može biti šipka uzduž X. Kvadar dodiruje šipku na četiri plohe koje se u ovom poslu režu.
3. **Provjerite nultočku obratka.** Kliknite {{ <icon name="tree-wcs" /> }} **Origin**. Ostavite **X origin**, **Y origin** i **Z origin** na 0. Nultočka obratka G54 tada je na slobodnom kraju šipke, na središnjici osi A.

Nultočka obratka mora biti na središnjici osi A. `tormach.cps` zapisuje svaki indeksirani rez u koordinatnom sustavu zakrenutog dijela, a to je ispravno samo kada su G54 Y0 i Z0 na pravcu oko kojeg se dio okreće. Na stroju:

- Postavite G54 X0 na čelnoj plohi slobodnog kraja šipke.
- Postavite G54 Y0 na središnjici: mjernom urom izmjerite dvije bočne strane šipke i uzmite sredinu.
- Postavite G54 Z0 na središnjici: dotaknite vrh šipke i oduzmite polumjer, 0.375 in. Z0 je središte šipke, a ne njezin vrh.
- Označite crtu na vrhu šipke pri A0. Poprečni utor mora presjeći tu crtu.

## Alati

Kliknite {{ <icon name="tools" /> }} **Tools**, zatim **New...** i **New tool…**. Uređivač se otvara s vretenastim glodalom. Izradite dva alata:

| Polje | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Posmak (in/min) | 15 | 8 |

T1 je ravno vretenasto glodalo 1/4 in. Njegov ravni kraj izrađuje svaku plitku zaravan u jednom prolazu. T2 je ravno vretenasto glodalo 1/8 in. Njegov promjer odgovara širini poprečnog utora. Zadržite spremljene nazive `EM 1/4` i `EM 1/8` iz gornje tablice.

Za svaki alat odaberite **Add tool**. Alati se u postprocesiranom programu označavaju kao T1 i T2, redoslijedom s popisa. Ako tablica alata vašeg stroja koristi druge brojeve, postavite **Tool number** na svakom alatu (0 uzima sljedeći neiskorišteni broj). Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md).

## Pet operacija

Svaka je operacija {{ <icon name="op-slot" /> }} **Slot** iz grupe **2D** na vrpci: jedan ravni prolaz između dviju upisanih točaka. Za svaki redak tablica u nastavku:

1. Dodajte **Slot**. Postavite njegov **Tool**, a **Source** ostavite na Stock.
2. Kliknite **Rename**, upišite naziv i odaberite **Apply name**.
3. Na kartici **Geometry** upišite dva kraja u odjeljku **Manual** (**A X**, **A Y**, **B X**, **B Y**) i **Slot width**.
4. Na kartici **Heights** postavite tri visine i **Stepdown**. Za svaku visinu postavite **From** na **Top of stock** i upišite **Offset**.
5. Na kartici **Heights** za indeksiranu plohu označite **Tilted plane (3+2)** i upišite **Tool axis A** i **Tool axis B**. Ostavite **Plane origin X**, **Plane origin Y** i **Plane origin Z** na 0: ishodište ravnine tada je na središnjici osi A. Zaravan pri A0 i poprečni utor ne trebaju nagib.
6. Na kartici **Feeds** upišite **Feed** i **Plunge feed**.
7. Kliknite {{ <icon name="act-generate" /> }} **Generate**.

Zakret za svaku operaciju:

| Operacija | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Zaravan A-90 | EM 1/4 | uključeno | -90 | 0 |
| Zaravan A0 | EM 1/4 | isključeno | | |
| Zaravan A90 | EM 1/4 | uključeno | 90 | 0 |
| Zaravan A180 | EM 1/4 | uključeno | 0 | 180 |
| Poprečni utor A0 | EM 1/8 | isključeno | | |

Rez za svaku operaciju (u inčima):

| Operacija | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Zaravan A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Zaravan A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Zaravan A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Zaravan A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Poprečni utor A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Ostale postavke ostavite na zadanim vrijednostima. Nova operacija ima **Coolant** na Flood, pa program zapisuje `M8`.

Ove brojeve objašnjavaju tri činjenice:

- **Gornja strana pripremka jednaka je na svakoj plohi.** Nagnuta operacija mjeri svoje visine duž osi alata od ishodišta ravnine. Ishodište ravnine nalazi se na središnjici osi A, a kvadar pripremka centriran je na njoj, pa je gornja strana pripremka 0.375 in od središnjice na sve četiri plohe. Svaka zaravnjena ploha koristi drukčiji donji odmak.
- **Krajevi utora upisuju se u nagnutoj ravnini.** Za A-90, A90 i A 0 B 180 os X ravnine je os X stroja, duž šipke. Upotrijebite raspon po X za tu plohu, s Y postavljenim na nulu na oba kraja.
- **Ploha nasuprot gornjoj je A 0, B 180.** Stranica prihvaća **Tool axis A** samo od -90 do 90; kut izvan raspona `-90..90` odbija se uz poruku koja ga imenuje i upućuje na A 0, B 180. Za tu plohu upišite A 0 i B 180. Provjera stroja i postprocesor čitaju ovaj položaj kao A180.

Nagnuta operacija prihvaća upisanu geometriju ili cijeli model. Odbija odabranu plohu ili brid: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (nagnuta ravnina još ne može zakretati odabrani izbor – umjesto toga odaberite cijeli model). Zato ovaj izradak koristi upisane utore.

<a id="check-it"></a>

## Provjerite

Kliknite {{ <icon name="act-show-paths" /> }} **Paths** i pogledajte svaku putanju alata: po jedan prolaz duž svake od četiri plohe i jedan prolaz preko gornje strane.

Kada pokrenete postprocesor, CamCraft na programu sa zakretanjem provodi ove provjere:

- **Provjera stroja.** Svaki kut osi A mora biti unutar hoda koji navodi datoteka s opisom stroja.
- **Zamah pri zakretanju.** Prije svakog zakretanja program podiže Z na vrh hoda. Provjera utvrđuje da vrh alata ostaje izvan polumjera koji pripremak i izradak opisuju kada se A okreće, uz rezervu od 5 mm. Pritom koristi vrijednost `nose_to_axis` iz datoteke s opisom stroja. Ne poznaje vašu steznu glavu ni njezine čeljusti. Također mora znati gdje se G54 nalazi u odnosu na središnjicu osi A. Kliknite redak **Machine** u stezanju i označite **This setup states its WCS origin from the rotary pivot**. X, Y i Z počinju na 0: G54 Y0 Z0 u ovom je poslu na središnjici osi A, stoga ih zadržite. Bez toga postprocesor odbija program (`rotary pivot not stated`).
- **Drška i držač alata.** Drška alata i držač alata provjeravaju se u odnosu na pripremak i izradak duž nagnutih gibanja.

Prikaz pripremka može pokazati uklanjanje materijala nagnutim alatom. Ocjena pripremka ne ocjenjuje nagnuti program. Slika iz {{ <icon name="act-simulate" /> }} **Simulate** nije provjera neželjenog zarezivanja alata u izradak. **Deviate** i rezultat postprocesora javljaju da pripremak nije ocijenjen. Rezultat postprocesora glasi:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

To je izjava da pripremak nije ocijenjen. To nije pozitivna ocjena. Postprocesor ipak generira program. Dokaz za ovaj izradak su simulator PathPilot i probni prolaz u zraku, opisani u nastavku. Pogledajte [Provjere](@/guide/multi-axis/checks.md).

## Generirajte program postprocesorom

Kliknite {{ <icon name="act-post" /> }} **Post** i spremite `first-4axis-part.nc`. Statusni redak navodi pet operacija i ponavlja upozorenje "did not judge" (nije ocijenjeno). Da biste dobili komentar uz svaki blok, najprije na stranici Post označite **Explain G-code (add a comment to each block)**.

Program počinje u inčima, mijenja na T1 i izvodi prvo zakretanje:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Čitajte ga ovim redoslijedom:

- **Zakretanje.** `G53 G0 Z0` podiže Z na vrh hoda. Zatim `G0 A-90` okreće stol, sam u svojem retku. Nijedno gibanje rezanja ne sadrži riječ A.
- **Dvije napomene** prije prvog zakretanja govore operateru gdje mora biti G54 i da program ne zapisuje kod za stezanje osi. microARC 4 nema stezaljku.
- **Rez.** Nakon zakretanja Z je udaljenost od središnjice. Kod A-90 središte alata giba se od X-0.9 do X-0.4 na Z0.355. Površina šipke na Z0.375 gornja je strana pripremka.
- Vreteno ostaje uključeno. Četiri zaravnjene plohe koriste T1 pri 6000 rpm. Između njih program ne zapisuje `M5`, ni novi `S6000 M3`, ni `M9`. Samo zakretanje podiže Z na vrh hoda.

Svako zakretanje dovodi svoju plohu pred alat. Usporedite krajnje točke po X i visinu Z u dva retka `G1` svake zaravnjene plohe. Y ostaje nula jer svaki prolaz ide sredinom svoje plohe. Položaj A 0, B 180 postprocesor zapisuje kao A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Za poprečni utor mijenja se na T2. Izmjena alata počinje s `G30`, a `G30` bez riječi osi pomiče svaku os u pohranjeni položaj G30, uključujući i os A. Stoga operacija nakon izmjene alata ponovno navodi svoje zakretanje:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Utor se spušta u koracima od 0.010 in do Z0.345, a program završava sa Z na vrhu hoda. Na kraju ne zapisuje `G30` ni gibanje osi A. Posljednja operacija je na A0, pa stol ostaje na A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Provjerite program u simulatoru PathPilot

CamCraftova simulacija pripremka ne ocjenjuje ovaj program, stoga ga prije stroja pokrenite u simulatoru PathPilot. Tormachov PathPilot HUB ima simulator za 770MX.

1. Pokrenite simulator za 770MX. U postavkama PathPilota odaberite microARC 4 kao 4. os. Koraci su navedeni u Tormachovim dokumentima za microARC 4.
2. Upišite T1 i T2 u tablicu alata, s duljinom za svaki.
3. Postavite G54 tako da program ima mjesta: Z0 je središte šipke, a rezovi su na približno Z0.36.
4. Učitajte `first-4axis-part.nc` i pokrenite ga.

Provjerite ove točke:

- Program se učitava bez pogreške i izvodi se do `M30`.
- Postoji pet redaka zakretanja, ovim redoslijedom: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` je redak prije svakog zakretanja, a Z je na vrhu hoda kada se A okreće.
- A se okreće samo u vlastitom retku. Položaj osi A ne mijenja se tijekom gibanja `G1`.
- Pri svakom kutu osi A zaravnjena ploha slijedi raspon po X i visinu Z za tu plohu.

## Na stroju

Simulator ne prikazuje vašu steznu glavu, duljine vaših alata ni smjer u kojem se vaš stol okreće. Izvedite ove korake redoslijedom:

1. **Provjerite smjer osi A.** U MDI načinu, s alatom dovoljno udaljenim, pokrenite `G0 A90` iz A0. Strana šipke koja je bila okrenuta prema vama (prednja) mora doći na vrh. Ako se gore podigne stražnja strana, stanite: smjer je za ovaj postprocesor obrnut. Nemojte pokretati program.
2. **Provjerite maticu stezne čahure u odnosu na steznu glavu.** Zaravnjena ploha A90 seže najdalje prema steznoj glavi. Središte njezina alata dolazi do X-1 na Z0.357. Provjerite zračnost matice u tom položaju kada šipka viri 1.5 in iz čeljusti.
3. **Provjerite zamah na vrhu osi Z.** Ručnim pomicanjem (jog) dovedite Z na vrh (`G53 G0 Z0`) i uvjerite se da vrh alata i matica ne dodiruju šipku, steznu glavu ni čeljusti tijekom jednog punog okreta osi A. Provjera zamaha pri zakretanju poznaje samo pripremak i izradak.
4. **Znajte svoj položaj G30.** Svaka izmjena alata ide u pohranjeni položaj G30, a A se ondje može okrenuti. Držite pohranjeni G30 Z na vrhu hoda i uvjerite se da alat ne dodiruje izradak pri pohranjenom položaju osi A.
5. **Najprije probni prolaz u zraku.** Pomaknite G54 Z prema gore za 1 in i pokrenite program uz nisko postavljen override posmaka i brzog hoda, u načinu blok po blok. Pratite svaki redak `G0 A`.
6. **Rezanje.** Zatim vratite G54 Z i izrežite izradak. Držite ruku na tipki feed hold. Na X-0.68 in izmjerite 0.712 in preko zaravnjenih ploha A-90 i A90. Na X-0.35 in izmjerite 0.714 in preko zaravnjenih ploha A0 i A180.

<a id="what-the-post-refuses"></a>

## Što postprocesor odbija

`tormach.cps` zakreće os A između operacija. Također postprocesira operaciju koja okreće A dok reže (kontinuirana 4-osna obrada, na primjer Rotary Parallel): A nastavlja brojati preko 360, a gibanja koja okreću A izvode se u `G93`. Ove slučajeve odbija uz poruku koja ih imenuje i ne zapisuje datoteku:

| Slučaj | Poruka o odbijanju sadrži |
|---|---|
| A se mijenja unutar jedne operacije, ali datoteka s opisom stroja ne navodi brzinu osi A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A se nastavlja okretati u istom smjeru preko hoda osi A (A nastavlja brojati, PathPilot ga ne vraća na početak) | `A counts on through 360` |
| Nagib koji os A oko X ne može izvesti (nagib po B ili C) | `the A axis about X cannot reach it` |
| Kut osi A izvan hoda iz datoteke s opisom stroja | `is beyond the A axis travel` |
| Luk u operaciji sa zakretanjem | `arc on an indexed A` ... `the indexed frame posts lines only` |

Podržan je kontinuirani 4-osni izlaz za microARC 4. Četiri ručno napisana ispitivanja gibanja u simulatoru PathPilot potvrđuju ponašanje upravljačke jedinice. Kontinuirani program generiran postprocesorom još treba pokrenuti u simulatoru i provjeriti na stvarnoj opremi. Prije rezanja kontinuiranim programom polako ga probno pokrenite u zraku.

Ostale današnje granice obrade sa zakretanjem:

- Operacija bušenja ne prihvaća nagib, pa rupa na bočnoj plohi nije ciklus bušenja. Pogledajte [Obrada sa zakretanjem](@/guide/multi-axis/indexed.md).
- Simulacija pripremka ne ocjenjuje nagnuti program (gore).

## Slike koje treba dodati

Dostupno je snimanje korisničkog sučelja bez zaslona (headless). Ove slike za vodič još treba snimiti i provjeriti:

- Šipka, kvadar pripremka i nultočka obratka na središnjici osi A.
- Kartica Heights s označenom opcijom **Tilted plane (3+2)** za zaravnjenu plohu A90.
- Pet putanja alata s uključenom opcijom **Paths**.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
