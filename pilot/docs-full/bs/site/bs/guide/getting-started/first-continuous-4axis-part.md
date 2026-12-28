+++
title = "Vaš prvi program za kontinualnu obradu u 4 ose"
description = "Pripremite program Rotary Parallel za Tormach 770MX i microARC 4, obradite ga postprocesorom i izvršite u prazno, pri čemu se A osa okreće tokom kretanja posmakom."
weight = 7
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ovaj vodič vodi kroz jedan mali posao od početka do kraja na mašini **Tormach 770MX** s obrtnim stolom **microARC 4**: prolaz Rotary Parallel duž okrugle šipke. Obrada je *kontinuirana* 4-osna: osa A okreće se unutar operacije, a pri nekim kretanjima s posmakom okreće se istovremeno s X, Y i Z. Za *indeksiranu* obradu, kod koje se A zaustavlja prije svakog reza, pogledajte [Vaš prvi 4-osni dio](@/guide/getting-started/first-4axis-part.md).

**Pokrenite ovaj program u prazno prije nego što njime napravite rez na šipki.** Vodič prolazi kroz izvršavanje u simulatoru PathPilot i prazan hod bez šipke u steznoj glavi, a tek onda rez. Ta dva pokretanja dokazuju ono što kontinuirani program mora prvo dokazati: da upravljačka jedinica čita riječi A, posmake `G93` i povratak na `G94` onako kako ih je postprocesor zapisao.

Šipka se nastavlja iza modela u čeljusti stezne glave. Zato Rotary Parallel ne obrađuje čeonu površinu modela na strani stezne glave: prolaz niz tu površinu bio bi rez kroz šipku. Pogledajte [Čeona površina na strani stezne glave](#the-chuck-side-end-face).

Kontinuirani izlaz za `tormach.cps` napisan je na osnovu četiri probna kretanja u simulatoru PathPilot. Nijedan kompletan program još nije pokrenut ni u simulatoru ni na mašini.

Potrebni su vam datoteka mašine `tormach-770mx-microarc4.mch` i postprocesor `tormach.cps`. Oboje se isporučuje uz CamCraft, kao mašina `Tormach 770MX + microARC 4` i postprocesor `Tormach PathPilot`.

Prateće datoteke u repozitoriju:

- `examples/first-continuous-4axis-part.camproj`: gotov projekat.
- `examples/models/first-continuous-4axis-part.obj`: model.
- `examples/first-continuous-4axis-part.nc`: program koji postprocesor generiše iz projekta. Svaki isječak G-koda na ovoj stranici kopiran je iz ove datoteke.

Otvorite projekat u aplikaciji pomoću **Open** ili ga obradite postprocesorom iz [komandne linije](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

U ovom vodiču stezna glava je na lijevoj strani stola. Za obrtnu osu na desnoj strani pogledajte [Obrtna osa na desnoj strani stola](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Posao i kako se šipka drži

Pripremak je okrugla šipka od 3/4 in u steznoj glavi microARC 4, pri čemu 2 in viri iz čeljusti. Model je običan cilindar promjera 0.680 in i dužine 1.25 in, na slobodnom kraju šipke. Jedna operacija, prolaz Rotary Parallel prstastim glodalom 1/8 in s loptastim vrhom, izvodi završnu obradu modela.

![Bočni i čeoni pogled na šipku u steznoj glavi: G54 X0 na čeonoj površini slobodnog kraja, Y0 i Z0 na središnjoj liniji ose A, a model kao isprekidana kontura.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Osa šipke je osa X, jer se microARC 4 okreće oko X. Nulta tačka radnog predmeta G54 nalazi se na slobodnom kraju šipke, na središnjoj liniji ose A.

## Mašina, postprocesor i jedinica

1. **Postavite mašinu.** U pregledniku kliknite red **Machine**. Na listi **Library** izaberite `Tormach 770MX + microARC 4`.
2. **Odaberite postprocesor.** U pregledniku kliknite na red **Post** i u listi odaberite `Tormach PathPilot`.
3. **Postavite jedinicu.** Na istoj stranici, u redu **Program units**, izaberite **Inches**. Ovaj NC program počinje s `G20`.

Datoteka mašine navodi četiri podatka o osi A. Prije nego što se pouzdate u program, uporedite svaki od njih sa svojom mašinom:

| U datoteci mašine | Vrijednost | Šta je koristi |
|---|---|---|
| A je obrtna osa oko X | `axis` 1, 0, 0 | Osa koju operacija odredi iz modela mora biti na ovoj liniji. Slovo koje postprocesor ispisuje je A. |
| Hod ose A | Nije naveden | Isporučena datoteka dopušta kontinuirano brojanje ugla A. Ne daje nikakvu granicu položaja ose A za provjeru mašine ni za postprocesor. |
| `nose_to_axis` | 10.6 (inči) | [Provjera zakretanja pri indeksiranju](@/guide/multi-axis/checks.md). To je kataloška udaljenost od vrha vretena do središnje linije ose A na vrhu hoda Z. |
| A `max_normal_speed` | 360 (stepeni u minuti) | Postprocesor ograničava svako okretanje ose A na ovu brzinu. Datoteka mašine bez brzine za osu A se odbija. |

Brzina ose A od 360 stepeni u minuti je brzina kojom je simulator PathPilot radio u probnim kretanjima. To nije podatak proizvođača Tormach. Hod ose A nije naveden ni u isporučenoj datoteci ni u ovom primjeru projekta. Time se ne provjeravaju postavke programa PathPilot, niti kablovi i stezne naprave mašine. Ako vaša mašina ima druge vrijednosti, uredite kopiju datoteke mašine: pogledajte [Tipovi mašina](@/guide/check-and-post/machines.md).

## Model, pripremak i nulta tačka radnog predmeta

1. **Uvezite model.** Odaberite **File** > **Import model…** i izaberite `examples/models/first-continuous-4axis-part.obj`. OBJ datoteka nema jedinicu i CamCraft njene brojeve čita kao milimetre. Osa modela je osa X. Njegov slobodni kraj je na X 0, a osa prolazi kroz Y 0, Z 0.
2. **Postavite pripremak.** Otvorite meni grupe **Setup** (kliknite njen naziv ispod dugmadi) i odaberite {{ <icon name="tree-stock" /> }} **Stock**. Izaberite **Box** i **Fixed size**. Upišite **Length (X)** 2, **Width (Y)** 0.75 i **Height (Z)** 0.75, zatim, pod **Position and rotation**, **X center** -1, **Y center** 0 i **Z bottom** -0.375. Svaka vrijednost primjenjuje se kada napustite njeno polje. Kvadar predstavlja 2 in šipke koja viri iz čeljusti. Pripremak tipa Cylinder uvijek stoji duž ose Z, pa ne može biti šipka duž X.
3. **Provjerite nultu tačku radnog predmeta.** Kliknite {{ <icon name="tree-wcs" /> }} **Origin**. Ostavite **X origin**, **Y origin** i **Z origin** na 0.

Ne zadajete CamCraftu gdje se nalazi obrtna osa. Obrtna operacija iz modela određuje osu rotacije, a ta osa mora biti na liniji ose A mašine. Postprocesor zatim okreće svaku tačku oko nulte tačke radnog predmeta. Zato G54 Y0 i Z0 moraju biti na liniji oko koje se sto okreće. Na mašini:

- Postavite G54 X0 na čeonu površinu slobodnog kraja šipke.
- Pronađite središnju liniju ose A po Y: mjernim satom ili sondom dodirnite dvije strane okrugle šipke u steznoj glavi i uzmite sredinu. Tu postavite G54 Y0.
- Pronađite središnju liniju ose A po Z: dodirnite vrh šipke i oduzmite njen polumjer, 0.375 in. Tu postavite G54 Z0. Z0 je središte šipke, a ne njen vrh.
- Provjerite: okrenite A za 180 stepeni i ponovo izmjerite šipku. Ako se dva očitanja razlikuju, šipka se u steznoj glavi ne okreće bez bacanja, a polovina razlike je greška vaše središnje linije.
- Postavite A na 0 tamo gdje želite. Ovaj posao nema nijedan element koji zahtijeva određeni ugao, ali prvo kretanje ose A u programu je apsolutno.

## Alat

Koristite prstasto glodalo 1/8 in s loptastim vrhom. Njegov zaobljeni vrh prati radijalne kontaktne tačke prolaza. Rotary Parallel planira i s ravnim prstastim glodalom ili torusnim alatom, ali takav program još ne može proći kroz postprocesor: materijal koji ostaje iza njega se ne mjeri. Za dio na kojem želite napraviti rez koristite alat s loptastim vrhom.

Kliknite {{ <icon name="tools" /> }} **Tools**, zatim **New...** i **New tool…**. Postavite **Type** na **Ball nose** i upišite ove vrijednosti:

| Polje | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Posmak (in/min) | 8 |

Izaberite **Add tool**. Brzina i posmaci u ovom projektu su brojevi iz primjera. Oni nisu preporuka za vašu mašinu, alat ili materijal.

Spiralni utor je duži od polumjera šipke, 0.375 in, jer alat ide niz čeonu površinu slobodnog kraja do središnje linije ose A. Pogledajte [Provjerite](#check-it).

## Operacija

Dodajte {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** iz grupe **Multi-axis** na vrpci. Postavite njeno polje **Tool** na `BN 1/8`, prstasto glodalo s loptastim vrhom, a njeno polje **Source** na model, `first-continuous-4axis-part`. Kliknite **Rename**, upišite `Journal` i izaberite **Apply name**. Zatim postavite ove vrijednosti:

| Kartica | Postavka | Vrijednost |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (isključite **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | uključeno |

Kliknite {{ <icon name="act-generate" /> }} **Generate**.

Ove tačke objašnjavaju brojeve:

- **Siguran razmak je polumjer.** Rotary Parallel tumači **Clearance Z** kao udaljenost od ose šipke. 0.875 in je 1/2 in izvan vanjske površine šipke. Alat se izvlači na ovaj polumjer prije nego što se A okrene između dva prolaza.
- **Top i bottom zadržavaju cijelu šipku.** **Bottom Z** je najniža tačka u kojoj alat dodiruje šipku onako kako ona leži. Na -0.375 prolazi idu potpuno oko šipke. Vrijednost Bottom Z iznad ose ograničava rez na gornji luk šipke.
- **Tolerancija i razmak između prolaza su grubi.** Zahvaljujući tome program je kratak (2871 linija) za prvo pokretanje. Oni ne daju dobru površinu.

Ove tačke razlikuju ostale kontinuirane operacije:

- **Rotary Contour** izvodi rezove u obliku prstenova oko šipke koja stoji na svojoj osi. Odbija šipku koja leži duž X i upućuje na Rotary Parallel.
- **Rotary Offset** izvodi grubu obradu u prstenovima oko šipke. Svaki nivo s rezom zahtijeva dva okretaja ose A. Isporučena datoteka mašine sada dopušta kontinuirano brojanje ugla A, pa ranije odbijanje zbog hoda -360..360 više ne važi. Ovaj vodič koristi Rotary Parallel za svoj prolaz završne obrade. Ovdje nije potvrđeno nijedno izvršavanje operacije Rotary Offset na mašini.
- Nijedna operacija ne omotava crtež (tekst ili niz kanala) oko cilindra. Pogledajte [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Provjerite

Kliknite {{ <icon name="act-show-paths" /> }} **Paths** i pogledajte putanju alata. Slika ispod prikazuje svako kretanje programa koji je ispisao postprocesor, s X duž šipke i uglom A prema vrhu stranice.

![Svako kretanje programa, razvijeno u ravan: prolazi s posmakom koji idu duž šipke pod jednim uglom A, okreću A preko čeone površine slobodnog kraja i vraćaju se pod drugim uglom, s brzim hodom na kraju kod stezne glave.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Kretanja s posmakom prave prolaze duž šipke. Prolaz ide duž šipke pod jednim uglom A. Na slobodnom kraju prelazi preko kraja modela, okreće A preko čeone površine i vraća se pod drugim uglom. Na kraju kod stezne glave alat staje na X-1.25, izvlači se na polumjer sigurnog razmaka, tu brzim hodom okreće A u malim koracima i vraća se unutra.

**Čeona površina slobodnog kraja.** Na slobodnom kraju prolazi idu 1/16 in (polumjer alata) dalje od kraja modela, i tu alat ide niz čeonu površinu do središnje linije ose A: program ima kretanja s posmakom na X0.0625 sa Z ispod 0. Tu se alat kreće u prazno, jer pripremak završava na X0.

<a id="the-chuck-side-end-face"></a>

### Čeona površina na strani stezne glave

Na kraju kod stezne glave pripremak se nastavlja 3/4 in iza modela, u čeljusti. Prolaz niz tu čeonu površinu bio bi žlijeb širok 1/8 in od vanjske površine šipke do njenog središta, i dio bi se odvojio od šipke. Rotary Parallel očitava pripremak i ostavlja tu čeonu površinu neobrađenu. Program nema nijedno kretanje posmakom dalje od X-1.25, a na X-1.25 alat ostaje na radijusu modela. Operacija to navodi u napomeni, u milimetrima:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Pravilo je sljedeće. Tamo gdje se pripremak nastavlja iza kraja modela za više od jednog prečnika alata, središte kugle ne prelazi taj kraj modela. Polovina kugle ga prelazi, i tamo rez nije dublji od površine modela. Tamo gdje pripremak završava zajedno s modelom, ili se nastavlja za jedan prečnik alata ili manje, čeona površina se obrađuje rezom do središnje linije, kao na slobodnom kraju.

Operacija ima i drugu napomenu. Ona kaže da prolazi idu skroz oko šipke, pa mašina mora okrenuti dio za puni okret ose A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft zna samo za pripremak koji postavite. Napravite pripremak onoliko dugim koliko šipka viri iz čeljusti. Ako pripremak završava tamo gdje završava model, CamCraft tamo vidi prazan prostor i program prerezuje šipku.

Kada pokrenete postprocesor, CamCraft izvršava i ove provjere:

- **Provjera mašine.** Ako datoteka s opisom mašine navodi hod ose A, svaki ugao A mora biti unutar tog hoda. Isporučena datoteka i ovaj primjer ne navode hod ose A, pa ova provjera ne daje nikakvo ograničenje položaja A.
- **Radijalna provjera.** Pri generisanju operacije glodalo se provjerava u odnosu na model radi neželjenog zasijecanja alata u dio.

Prikaz pripremka može pokazati uklanjanje materijala dok se dio okreće. Ocjena pripremka ne ocjenjuje program s obrtnom osom. Slika iz {{ <icon name="act-simulate" /> }} **Simulate** nije provjera neželjenog zasijecanja alata. **Deviate** i rezultat postprocesora javljaju da pripremak nije ocijenjen. Rezultat postprocesora počinje ovako:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Ovo je izjava da pripremak nije ocijenjen. To nije prolazna ocjena. Postprocesor i dalje zapisuje program. Pogledajte [Provjere](@/guide/multi-axis/checks.md).

## Obrada programa postprocesorom

Kliknite {{ <icon name="act-post" /> }} **Post** i sačuvajte `first-continuous-4axis-part.nc`. Program počinje kao i indeksirani program: Z ide na vrh hoda, a A ide na svoj prvi ugao u zasebnom redu.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Nakon prvog kretanja ose A, Z je udaljenost od središnje linije ose A. Prvi prolaz je na Z0.3399, na radijusu modela. Kretanje koje ne okreće A je uobičajeno `G94` kretanje: njegova F riječ je u inčima po minuti.

### Kretanje koje okreće A zajedno s X, Y i Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprocesor upisuje `G93` na prvom kretanju posmakom koje okreće A zajedno s X, Y ili Z. `G93` je posmak po inverznom vremenu: F riječ nije brzina. To je 1 podijeljeno s vremenom kretanja u minutama, i svaki `G93` red ima svoju F riječ.

- `F7.347` je 1/7.347 minute, oko 8.2 sekunde, za kretanje od 1.089 in. To je posmak operacije od 8 in/min.
- Kratko kretanje ima veliku F riječ. `F812.641` je kretanje od 0.07 sekunde. Velika F riječ u `G93` ne znači veliku brzinu.

Postprocesor koristi `G93` zbog onoga što je PathPilot simulator uradio u drugom načinu rada. U `G94`, `G1 X4 A180 F20` je trajalo 12 sekundi: upravljačka jedinica primijenila je F samo na udaljenost po X, Y, Z, a A se kretala uporedo za isto vrijeme (očitanje 2 na Hubu). Kretanje s malom udaljenošću po X, Y, Z i velikim okretom ose A tada bi okretalo A onoliko brzo koliko kratka udaljenost dozvoljava. Uz `G93` postprocesor navodi vrijeme svakog kretanja. Simulator je prihvatio `G93` i izvršio `G93 G1 X4 A180 F5` za 12 sekundi, što je 1/5 minute (očitanje 3 na Hubu).

### Ograničenje brzine ose A i kretanje koje okreće samo A

Postprocesor svakom kretanju daje duže od dva vremena: vrijeme potrebno da alat prođe svoju putanju posmakom operacije i vrijeme potrebno da se A okrene brzinom ose A iz datoteke s opisom mašine. Granica dužine putanje uključuje zakrivljenu trajektoriju u odnosu na dio između zaokruženih XYZ i A riječi. Zaokruživanje čini kretanje sporijim, a ne bržim.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Ova kretanja su na slobodnoj čeonoj površini, gdje je putanja kratka, a okret ose A velik. Vrijeme određuje brzina ose A: od A186.086 do A183.75 je 2.336 stepeni, a 2.336 x 154.109 daje 360 stepeni po minuti.
- `G94` stoji u zasebnom redu prije kretanja koje nije `G93` posmak.
- `G1 A182.334 F360` okreće samo A. Ostaje u `G94`, a njegova F riječ je u stepenima po minuti: u simulatoru je `G1 A180 F360` trajalo 30 sekundi (očitanje 4 na Hubu).
- `G93` stoji na sljedećem kretanju koje okreće A zajedno s X, Y ili Z.

### A nastavlja brojati

Isti isječak prolazi kroz 180 stepeni: A182.334, A180, A178.582. Postprocesor ne upisuje A-177.666 za ugao prije 180. U simulatoru je, polazeći od A350, kretanje `G1 A10 F360` okrenulo A unazad za 340 stepeni i zaustavilo se na 10 (očitanje 1 na Hubu): PathPilot čita A kao običan broj stepeni. Ne počinje ispočetka na 360 i ne ide kraćim putem. Zato je svaka A riječ ugao najbliži prethodnom, a brojanje se nastavlja preko 180 i preko 360.

![A riječ svakog reda programa: ostaje između -85.741 i 265.687 stepeni; mjerilo dijagrama nije granica mašine, a redovi u G93 označeni su ispod.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

U ovom programu A ostaje između -85.741 i 265.687 stepeni. Program koji se okrene preko granice u prilagođenoj datoteci s opisom mašine se odbija. Isporučena datoteka nema takvu granicu za A. Postprocesor ne upisuje odmotavanje ose unutar operacije.

### Kraj operacije

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` se vraća prije posljednjeg brzog hoda, tako da nijedna operacija ne završava u `G93`. Program završava sa Z na vrhu hoda i A na svom posljednjem uglu, 265.686. Sljedeća operacija dužeg programa podiže Z i navodi svoj prvi A između -180 i 180.

<a id="what-the-post-refuses"></a>

## Šta postprocesor odbija

`tormach.cps` odbija sljedeće slučajeve, imenujući ih u poruci, i ne zapisuje datoteku:

| Slučaj | Poruka o odbijanju sadrži |
|---|---|
| A se mijenja unutar jedne operacije, ali datoteka mašine ne navodi brzinu A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A se okreće preko hoda ose A navedenog u prilagođenoj datoteci s opisom mašine | `A counts on through 360 (PathPilot does not roll A over)` |
| Luk, fiksni ciklus ili kretanje sonde, ako bi pri tome okretali A | `the post writes a turning A on straight G0 / G1 moves only` |
| Kretanje koje okreće A iz početne tačke koju postprocesor ne poznaje | `its path and time cannot be judged` |
| Kretanje koje okreće A i ne može se podijeliti dovoljno sitno da ostane na svojoj putanji | `still bows` |
| Zakretanje koje A osa oko X ne može ostvariti (nagib po B ili C) | `the A axis about X cannot reach it` |

Pretposljednji red tabele odnosi se na putanju između dvije tačke. Mašina pomiče X, Y i Z pravolinijski dok se A okreće, pa alat ne ide pravo preko dijela. Postprocesor dijeli svako takvo kretanje na kraća kretanja sve dok greška ne bude manja od 0.0002 in. Zato program ima mnogo kratkih `G93` redova.

Odbijanje nije greška u vašem projektu. Ono kaže da postprocesor ne može zapisati siguran program za taj slučaj. Pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

## Provjerite u PathPilot simulatoru

Prije mašine pokrenite program u PathPilot simulatoru. Tormachov PathPilot HUB ima 770MX simulator.

1. Pokrenite 770MX simulator. U postavkama PathPilota uključite 4. osu. Četiri probna kretanja izvršena su s PathPilotom v2.14.4 i tipom 4. ose `4" 4th Axis`. Tormachovi dokumenti za microARC 4 daju korake za mašinu.
2. Unesite T1 u tabelu alata, s dužinom.
3. Postavite G54 tako da program ima prostora: Z0 je središnja linija ose A, a alat ide od Z0.875 dolje do malo ispod Z0.
4. Učitajte `first-continuous-4axis-part.nc` i pokrenite ga.

Provjerite sljedeće tačke. Da prijavite rezultat, otvorite novu prijavu (issue) s verzijama CamCrafta i PathPilota, korištenim programom i onim što ste uočili:

- Program se učitava bez greške na `G93` ili `G94` redu i izvršava se do `M30`.
- U redu 2686 položaj A je 180. U redovima prije njega A je 183.75 i 182.334. U sljedećim redovima spušta se na 178.582 i 176.25. Ne prolazi kroz 0.
- Položaj A ostaje između -85.741 i 265.687.
- Red 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, traje oko 8 sekundi.
- Nakon programa upravljačka jedinica je u `G94`.

## Na mašini: rečenica po rečenica, zatim rez u zraku

Simulator ne prikazuje vašu steznu glavu, dužinu vašeg alata ni smjer u kojem se vaš stol okreće. Postavite nultu tačku radnog predmeta sa šipkom u steznoj glavi, kao gore. Zatim izvadite šipku i izvršite ove korake redoslijedom kojim su navedeni.

1. **Provjerite smjer ose A.** Stavite šipku ili pokazivač u steznu glavu samo za ovaj korak. U MDI, s alatom dobro odmaknutim, izvršite `G0 A90` polazeći od A0. Strana koja je bila okrenuta prema vama (prednja) mora doći gore. Ako gore dođe zadnja strana, stanite: smjer je obrnut za ovaj postprocesor. Ne pokrećite program.
2. **Ispraznite steznu glavu.** Program ide do X-1.25, a čeljusti su na X-2. Uvjerite se da matica stezne čahure na tom X ne zahvata tijelo stezne glave ni čeljusti kada je alat na radijusu šipke.
3. **Upoznajte svoju G30 poziciju.** Izmjena alata ide na memorisanu G30 poziciju, a A se tamo može okretati. Memorisani G30 Z držite na vrhu hoda ose.
4. **Početak pokrenite rečenicu po rečenicu.** Postavite korekcije (override) posmaka i brzog hoda na nisku vrijednost. Idite korak po korak kroz linije do prve `G93` linije (linija 255). Pazite da `G53 G0 Z0` podigne Z prije `G0 A44.604` i da svaki brzi hod između dva prolaza bude na Z0.875.
5. **Cijeli program izvedite na prazno.** Stezna glava neka ostane prazna, a korekcije (override) niske, s rukom na tipki za zaustavljanje posmaka (feed hold). Pratite da pozicija A blizu linije 2686 prođe kroz 180 bez skoka.
6. **Režite tek nakon uspješnog praznog hoda.** Ako neki od gornjih koraka nije protekao kako je opisano, stanite: ne stavljajte šipku u steznu glavu za ovaj program.

Ako je svaki korak protekao kako je opisano, vaša mašina čita kontinuirani A, `G93` i `G94` onako kako ih postprocesor zapisuje. Molimo zabilježite verziju PathPilota i rezultat u novoj prijavi (issue), zajedno s verzijom CamCrafta i korištenim programom.

## Prije nego što režete šipku

Program ostavlja čeonu površinu na strani stezne glave, pa ne prerezuje šipku. Nijedan potpun kontinuirani program još nije rezan na mašini. Sljedeće tačke ostaju na vama:

- Pripremak u projektu mora biti šipka koja je u steznoj glavi: promjera 3/4 in, 2 in izvan čeljusti, sa slobodnim krajem na G54 X0. Kod duže ili deblje šipke promijenite pripremak i ponovo generišite.
- Prolaz u jednom rezu skida 0.035 in s radijusa šipke. Prolaz koji počinje na X-1.25 počinje aksijalnim spuštanjem alata u površinski sloj šipke.
- Broj obrtaja i posmaci su brojevi iz primjera. Oni nisu preporuka.
- Prvi rez izvedite s niskim korekcijama (override) i s rukom na tipki za zaustavljanje posmaka (feed hold).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
