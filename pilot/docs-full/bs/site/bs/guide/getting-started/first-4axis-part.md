+++
title = "Vaš prvi 4-osni dio"
description = "Rezom izradite četiri ravne plohe i poprečni kanal na okrugloj šipki pomoću mašine Tormach 770MX i stola microARC 4, jednu po jednu indeksiranu stranu (3+1)."
weight = 6
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ovaj vodič od početka do kraja izrađuje jedan mali dio na mašini **Tormach 770MX** s obrtnim stolom **microARC 4**: okruglu šipku s ravnom plohom na svakoj od četiri strane i poprečnim kanalom na jednoj od njih. Obrada je *indeksirana*, što se naziva i 3+1: osa A zakrene šipku na određeni ugao i stane, a zatim se izvodi obični 3-osni rez. Osa A se nikada ne okreće tokom reza.

Potrebni su vam datoteka mašine `tormach-770mx-microarc4.mch` i postprocesor `tormach.cps`. Oboje se isporučuje uz CamCraft, kao mašina `Tormach 770MX + microARC 4` i postprocesor `Tormach PathPilot`.

Prateće datoteke u repozitoriju:

- `examples/first-4axis-part.camproj`: gotov projekat.
- `examples/models/first-4axis-part.obj`: model gotovog dijela.
- `examples/first-4axis-part.nc`: program koji nastaje obradom projekta postprocesorom. Svaki isječak G-koda na ovoj stranici kopiran je iz ove datoteke.

Otvorite projekat u aplikaciji pomoću **Open** ili ga obradite postprocesorom iz [komandne linije](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Kontinuirana 4-osna obrada, pri kojoj se A okreće tokom reza, drugačiji je posao i ovdje se ne objašnjava korak po korak. Postprocesor `tormach.cps` je podržava. Četiri ručno napisana testa kretanja u PathPilot simulatoru potvrđuju ponašanje upravljačke jedinice. Kontinuirani program dobijen postprocesorom još treba pokrenuti u simulatoru i provjeriti na stvarnoj mašini. Pogledajte [Vaš prvi kontinuirani 4-osni program](@/guide/getting-started/first-continuous-4axis-part.md), [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md) i [Šta postprocesor odbija](#what-the-post-refuses) u nastavku.

U ovom vodiču stezna glava je na lijevoj strani stola. Za obrtnu osu na desnoj strani pogledajte [Obrtna osa na desnoj strani stola](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Dio i način njegovog stezanja

Pripremak je okrugla šipka od 3/4 in od aluminija 6061, duga najmanje 2.5 in. Stegnite je u steznu glavu microARC 4 tako da 1.5 in viri iz čeljusti. Svaki rez je plitak, pa prvo pokretanje nosi mali rizik.

| Operacija | Indeksiranje | Alat | Rez |
|---|---|---|---|
| Ploha A-90 | `G0 A-90` | T1, ravno vretenasto glodalo od 1/4 in | Ravna ploha 0.020 in ispod vanjske površine šipke |
| Ploha A0 | `G0 A0` | T1 | Ravna ploha 0.015 in ispod vanjske površine na gornjoj strani |
| Ploha A90 | `G0 A90` | T1 | Ravna ploha 0.018 in ispod vanjske površine, nasuprot A-90 |
| Ploha A180 | `G0 A180` | T1 | Ravna ploha 0.021 in ispod vanjske površine, nasuprot A0 |
| Poprečni kanal A0 | `G0 A0` | T2, ravno vretenasto glodalo od 1/8 in | Kanal širine 1/8 in preko gornje ravne plohe, 1/2 in od slobodnog kraja, 0.030 in ispod vanjske površine šipke |

Poprečni kanal označava stranu koja je bila gore pri A0.

Svaka ravna ploha ima zaobljene krajeve jer je alat od 1/4 in izrađuje u jednom prolazu duž šipke. Na središnjoj liniji plohe svaki kraj seže 0.125 in izvan raspona koji prelazi središte alata. Model `first-4axis-part.obj` sadrži ove zaobljene krajeve.

CamCraft ne pravi po jedno stezanje za svaki ugao. Jedno stezanje sadrži svih pet operacija, a svaka operacija ima vlastito indeksiranje. Pravila na kojima se zasniva ova stranica pogledajte u [Indeksirana obrada](@/guide/multi-axis/indexed.md).

## Mašina, postprocesor i jedinica

1. **Postavite mašinu.** U pregledniku kliknite na red **Machine**. U listi **Library** odaberite `Tormach 770MX + microARC 4`. Mašina se odmah postavlja. Datoteka mašine navodi obrtnu osu pod imenom A oko X bez ograničenja hoda (PathPilot tretira A kao kontinuiranu osu, bez softverskog ograničenja). Također navodi `nose_to_axis` 10.6 (inči, od nosa vretena do središnje linije ose A na vrhu hoda Z). [Provjera zamaha pri indeksiranju](@/guide/multi-axis/checks.md) koristi taj broj.
2. **Odaberite postprocesor.** U pregledniku kliknite na red **Post** i u listi odaberite `Tormach PathPilot`.
3. **Postavite jedinicu.** Na istoj stranici, u redu **Program units**, odaberite **Inches**. Jedinica dokumenta ujedno je i jedinica NC programa dobijenog postprocesorom, pa ovaj NC program počinje s `G20`.

## Model, pripremak i nulta tačka radnog predmeta

1. **Uvezite model.** Odaberite **File** > **Import model…** i izaberite `examples/models/first-4axis-part.obj`. OBJ datoteka nema jedinicu, a CamCraft njene brojeve čita kao milimetre. Stranica Stock prikazuje veličinu modela: 1.5 x 0.75 x 0.75 in. Osa šipke je osa X. Slobodni kraj je na X 0, a osa prolazi kroz Y 0, Z 0.
2. **Prilagodite pripremak.** Otvorite meni grupe **Setup** (kliknite njen naziv ispod dugmadi) i odaberite {{ <icon name="tree-stock" /> }} **Stock**. Odaberite **Box** i **Around the model**, te postavite **Add sides**, **Add top** i **Add bottom** na 0. Svaka vrijednost primjenjuje se kada napustite njeno polje. Pripremak je sada kvadar u koji staje okrugla šipka: **Length (X)** 1.5, **Width (Y)** 0.75 i **Height (Z)** 0.75, uz (pod **Position and rotation**) **X center** -0.75, **Y center** 0 i **Z bottom** -0.375. Pripremak Cylinder uvijek stoji duž Z, pa ne može predstavljati šipku duž X. Kvadar dodiruje šipku na četiri strane koje se u ovom poslu obrađuju rezom.
3. **Provjerite nultu tačku radnog predmeta.** Kliknite {{ <icon name="tree-wcs" /> }} **Origin**. Ostavite **X origin**, **Y origin** i **Z origin** na 0. Nulta tačka radnog predmeta G54 tada je na slobodnom kraju šipke, na središnjoj liniji ose A.

Nulta tačka radnog predmeta mora biti na središnjoj liniji ose A. Postprocesor `tormach.cps` zapisuje svaki indeksirani rez u koordinatnom sistemu zakrenutog dijela, a to je ispravno samo kada su G54 Y0 i Z0 na liniji oko koje se dio okreće. Na mašini:

- Postavite G54 X0 na čeonu površinu slobodnog kraja šipke.
- Postavite G54 Y0 na središnju liniju: komparatorom izmjerite dvije bočne strane šipke i uzmite sredinu.
- Postavite G54 Z0 na središnju liniju: dodirnite vrh šipke i oduzmite polumjer, 0.375 in. Z0 je središte šipke, a ne njen vrh.
- Označite liniju na vrhu šipke pri A0. Rez poprečnog kanala mora presjeći tu liniju.

## Alati

Kliknite {{ <icon name="tools" /> }} **Tools**, zatim **New...** i **New tool…**. Uređivač se otvara s vretenastim glodalom. Napravite dva alata:

| Polje | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Posmak (in/min) | 15 | 8 |

T1 je ravno vretenasto glodalo od 1/4 in. Njegov ravni čeoni kraj izrađuje svaku plitku ravnu plohu u jednom prolazu. T2 je ravno vretenasto glodalo od 1/8 in. Njegov prečnik odgovara širini poprečnog kanala. Zadržite sačuvana imena `EM 1/4` i `EM 1/8` iz gornje tabele.

Za svaki alat odaberite **Add tool**. Postprocesor ispisuje alate kao T1 i T2, prema redoslijedu u listi. Ako tabela alata vaše mašine koristi druge brojeve, na svakom alatu postavite **Tool number** (0 uzima sljedeći neiskorišteni broj). Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md).

## Pet operacija

Svaka operacija je {{ <icon name="op-slot" /> }} **Slot** iz grupe **2D** na vrpci: jedan pravolinijski prolaz između dvije unesene tačke. Za svaki red u tabelama ispod:

1. Dodajte **Slot**. Postavite opciju **Tool**, a opciju **Source** ostavite na Stock.
2. Kliknite **Rename**, unesite ime i odaberite **Apply name**.
3. Na kartici **Geometry** unesite dva kraja u odjeljku **Manual** (**A X**, **A Y**, **B X**, **B Y**) i vrijednost **Slot width**.
4. Na kartici **Heights** postavite tri visine i **Stepdown**. Za svaku visinu postavite **From** na **Top of stock** i unesite vrijednost **Offset**.
5. Na kartici **Heights** označite **Tilted plane (3+2)** za indeksiranu stranu i unesite **Tool axis A** i **Tool axis B**. Ostavite **Plane origin X**, **Plane origin Y** i **Plane origin Z** na 0: koordinatni početak ravni tada je na središnjoj liniji ose A. Za plohu pri A0 i poprečni kanal nije potrebno zakretanje.
6. Na kartici **Feeds** unesite **Feed** i **Plunge feed**.
7. Kliknite {{ <icon name="act-generate" /> }} **Generate**.

Indeksiranje za svaku operaciju:

| Operacija | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Ploha A-90 | EM 1/4 | uključeno | -90 | 0 |
| Ploha A0 | EM 1/4 | isključeno | | |
| Ploha A90 | EM 1/4 | uključeno | 90 | 0 |
| Ploha A180 | EM 1/4 | uključeno | 0 | 180 |
| Poprečni kanal A0 | EM 1/8 | isključeno | | |

Rez svake operacije (inči):

| Operacija | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Ploha A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Ploha A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Ploha A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Ploha A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Poprečni kanal A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Ostale postavke ostavite na zadanim vrijednostima. Kod nove operacije opcija **Coolant** postavljena je na Flood, pa program ispisuje `M8`.

Tri činjenice objašnjavaju ove brojeve:

- **Vrh pripremka je isti na svakom licu.** Zakrenuta operacija mjeri svoje visine duž ose alata od koordinatnog početka ravni. Koordinatni početak ravni je na središnjoj liniji A ose, a kvadar pripremka je centriran na njoj, pa je vrh pripremka 0.375 in od središnje linije na sva četiri lica. Svaka zaravnjena ploha koristi drugačiji donji odmak.
- **Krajevi kanala unose se u zakrenutoj ravni.** Za A-90, A90 i A 0 B 180, X ravni je X mašine, duž šipke. Koristite raspon po X za to lice, s Y postavljenim na nulu na oba kraja.
- **Lice nasuprot vrhu je A 0, B 180.** Stranica prihvata **Tool axis A** samo od -90 do 90; ugao izvan `-90..90` se odbija, a poruka ga imenuje i upućuje na A 0, B 180. Za to lice unesite A 0 i B 180. Provjera mašine i postprocesor čitaju ovaj položaj kao A180.

Zakrenuta operacija prihvata ručno unesenu geometriju ili cijeli model. Odbija odabrano lice ili ivicu: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (zakrenuta ravan još ne može indeksirati odabranu selekciju - umjesto toga odaberite cijeli model). Zato ovaj dio koristi ručno unesene kanale.

<a id="check-it"></a>

## Provjerite

Kliknite na {{ <icon name="act-show-paths" /> }} **Paths** i pogledajte svaku putanju alata: po jedan prolaz duž svakog od četiri lica i jedan prolaz preko vrha.

Kada pokrenete postprocesor, CamCraft na indeksiranom programu izvršava ove provjere:

- **Provjera mašine.** Svaki ugao A mora biti unutar hoda koji navodi datoteka mašine.
- **Zamah pri indeksiranju.** Prije svakog indeksiranja program podiže Z na vrh hoda. Provjera osigurava da vrh alata, s rezervom od 5 mm, bude izvan radijusa koji pripremak i dio opisuju kada se A okreće. Koristi vrijednost `nose_to_axis` iz datoteke mašine. Ne poznaje vašu steznu glavu niti njene čeljusti. Također mora znati gdje se G54 nalazi u odnosu na središnju liniju A ose. Kliknite na red **Machine** postavke i označite **This setup states its WCS origin from the rotary pivot**. X, Y i Z počinju od 0: G54 Y0 Z0 je u ovom poslu na središnjoj liniji A ose, pa te vrijednosti ostavite. Bez toga postprocesor odbija program (`rotary pivot not stated`).
- **Drška i držač alata.** Drška i držač alata provjeravaju se u odnosu na pripremak i dio duž zakrenutih kretanja.

Prikaz pripremka može pokazati uklanjanje materijala zakrenutim alatom. Ocjena pripremka ne prosuđuje zakrenuti program. Slika iz {{ <icon name="act-simulate" /> }} **Simulate** nije provjera neželjenog zasijecanja alata u dio. **Deviate** i rezultat postprocesora javljaju da pripremak nije ocijenjen. Rezultat postprocesora glasi:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Ovo je izjava da pripremak nije ocijenjen. To ne znači da je provjera prošla. Postprocesor svejedno generiše program. Dokaz za ovaj dio su PathPilot simulator i rez u prazno, opisani u nastavku. Pogledajte [Provjere](@/guide/multi-axis/checks.md).

## Obrada programa postprocesorom

Kliknite na {{ <icon name="act-post" /> }} **Post** i sačuvajte `first-4axis-part.nc`. Statusni red prikazuje pet operacija i ponavlja upozorenje "did not judge". Da biste dobili komentar uz svaki blok, prvo na stranici postprocesora označite **Explain G-code (add a comment to each block)**.

Program počinje u inčima, mijenja alat na T1 i izvodi prvo indeksiranje:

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

- **Indeksiranje.** `G53 G0 Z0` podiže Z na vrh hoda. Zatim `G0 A-90` okreće obrtni sto, sam u svom redu. Nijedno kretanje rezanja ne sadrži riječ A.
- **Dvije napomene** prije prvog indeksiranja govore operateru gdje mora biti G54 i da program ne zapisuje kod za blokadu A ose. microARC 4 nema blokadu ose.
- **Rez.** Nakon indeksiranja, Z je udaljenost od središnje linije. Na A-90 centar alata kreće se od X-0.9 do X-0.4 na Z0.355. Površina šipke na Z0.375 je vrh pripremka.
- Vreteno ostaje uključeno. Četiri zaravnjene plohe koriste T1 na 6000 rpm. Između njih program ne zapisuje `M5`, ni novi `S6000 M3`, ni `M9`. Samo indeksiranje podiže Z na vrh hoda.

Svako indeksiranje dovodi svoje lice prema alatu. Uporedite krajnje tačke po X i visinu Z u dva reda `G1` svake zaravnjene plohe. Y ostaje nula jer svaki prolaz ide sredinom svog lica. Položaj A 0, B 180 postprocesor ispisuje kao A180.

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

Za poprečni kanal alat se mijenja na T2. Izmjena alata počinje s `G30`, a `G30` bez riječi osa pomjera svaku osu u pohranjeni položaj G30, uključujući A. Zato operacija nakon izmjene alata ponovo navodi svoje indeksiranje:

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

Kanal se spušta u koracima od 0.010 in do Z0.345, a program završava sa Z na vrhu hoda. Na kraju ne zapisuje `G30` niti kretanje A. Posljednja operacija je na A0, pa obrtni sto ostaje na A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Provjerite u PathPilot simulatoru

CamCraft simulacija pripremka ne ocjenjuje ovaj program, pa ga prije mašine pokrenite u PathPilot simulatoru. Tormachov PathPilot HUB ima 770MX simulator.

1. Pokrenite 770MX simulator. U postavkama PathPilota odaberite microARC 4 kao 4. osu. Koraci su navedeni u Tormachovim dokumentima za microARC 4.
2. Unesite T1 i T2 u tabelu alata, s dužinom za svaki.
3. Postavite G54 tako da program ima prostora: Z0 je centar šipke, a rezovi su na približno Z0.36.
4. Učitajte `first-4axis-part.nc` i pokrenite ga.

Provjerite sljedeće:

- Program se učitava bez greške i izvršava do `M30`.
- Postoji pet redova indeksiranja, ovim redoslijedom: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` je red prije svakog indeksiranja, a Z je na vrhu hoda kada se A okreće.
- A se okreće samo u svom vlastitom redu. Položaj A se ne mijenja tokom kretanja `G1`.
- Na svakom uglu A zaravnjena ploha prati raspon po X i visinu Z za to lice.

## Na mašini

Simulator ne prikazuje vašu steznu glavu, dužine vaših alata niti smjer u kojem se vaš obrtni sto okreće. Uradite ove korake ovim redoslijedom:

1. **Provjerite smjer A ose.** U MDI, s alatom dobro odmaknutim, iz A0 izvršite `G0 A90`. Strana šipke koja je bila okrenuta prema vama (prednja) mora doći gore. Ako gore dođe zadnja strana, stanite: smjer je obrnut za ovaj postprocesor. Ne pokrećite program.
2. **Provjerite maticu stezne čahure u odnosu na steznu glavu.** Zaravnjena ploha A90 seže najdalje prema steznoj glavi. Centar alata za nju doseže X-1 na Z0.357. Provjerite razmak matice u tom položaju sa šipkom koja viri 1.5 in iz čeljusti.
3. **Provjerite zamah na vrhu hoda Z.** Ručno pomjerite Z na vrh (`G53 G0 Z0`) i uvjerite se da vrh alata i matica ne dodiruju šipku, steznu glavu i čeljusti tokom jednog punog okretaja A. Provjera zamaha pri indeksiranju poznaje samo pripremak i dio.
4. **Upoznajte svoj položaj G30.** Svaka izmjena alata ide u pohranjeni položaj G30, a A se tamo može okrenuti. Držite pohranjeni G30 Z na vrhu hoda i uvjerite se da alat ne dodiruje dio pri pohranjenom A.
5. **Prvo uradite probni hod u prazno.** Pomjerite G54 Z prema gore za 1 in i pokrenite program sa smanjenim korekcijama (override) i posmaka i brzog hoda, u režimu blok po blok. Pratite svaki red `G0 A`.
6. **Rez.** Zatim vratite G54 Z i izrežite dio. Držite ruku na tipki za zaustavljanje posmaka (feed hold). Na X-0.68 in izmjerite 0.712 in preko zaravnjenih ploha A-90 i A90. Na X-0.35 in izmjerite 0.714 in preko zaravnjenih ploha A0 i A180.

<a id="what-the-post-refuses"></a>

## Šta postprocesor odbija

`tormach.cps` indeksira A između operacija. Ovaj postprocesor ispisuje kod i za operaciju koja okreće A tokom reza (kontinualna obrada u 4 ose, na primjer Rotary Parallel): A nastavlja brojati preko 360, a kretanja koja okreću A izvršavaju se u `G93`. Sljedeće slučajeve odbija, u poruci ih imenuje i ne zapisuje datoteku:

| Slučaj | Poruka o odbijanju sadrži |
|---|---|
| A se mijenja unutar jedne operacije, ali datoteka mašine ne navodi brzinu A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A se stalno okreće u jednom smjeru preko hoda A ose (A nastavlja brojati, PathPilot ga ne vraća na početak) | `A counts on through 360` |
| Zakretanje koje A osa oko X ne može ostvariti (nagib po B ili C) | `the A axis about X cannot reach it` |
| Ugao A izvan hoda iz datoteke mašine | `is beyond the A axis travel` |
| Luk u indeksiranoj operaciji | `arc on an indexed A` ... `the indexed frame posts lines only` |

Kontinualni izlaz u 4 ose za microARC 4 je podržan. Četiri ručno napisana testa kretanja u PathPilot simulatoru potvrđuju ponašanje upravljačke jedinice. Kontinualni program koji generiše postprocesor i dalje treba probno pokretanje u simulatoru i provjeru na hardveru. Prije rezanja s kontinualnim programom polako ga izvršite u prazno.

Ostala današnja ograničenja indeksirane obrade:

- Bušenje ne prihvata zakretanje, pa rupa na bočnom licu nije ciklus bušenja. Pogledajte [Indeksirana obrada](@/guide/multi-axis/indexed.md).
- Simulacija pripremka ne ocjenjuje zakrenuti program (vidi iznad).

## Slike koje treba dodati

Dostupno je snimanje korisničkog interfejsa bez prikaza na ekranu (headless). Ove slike za vodič još treba snimiti i provjeriti:

- Šipka, kvadar pripremka i nulta tačka radnog predmeta na središnjoj liniji A ose.
- Kartica Heights s označenim **Tilted plane (3+2)** za Flat A90.
- Pet putanja alata s uključenim **Paths**.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
