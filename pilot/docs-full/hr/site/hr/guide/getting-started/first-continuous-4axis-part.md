+++
title = "Vaš prvi program za kontinuiranu 4-osnu obradu"
description = "Postavite, generirajte postprocesorom i probno pokrenite u zraku program Rotary Parallel na stroju Tormach 770MX s microARC 4, pri čemu se os A okreće tijekom gibanja posmakom."
weight = 7
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ovaj vodič provodi jedan mali posao od početka do kraja na stroju **Tormach 770MX** s okretnim stolom **microARC 4**: prolaz operacije Rotary Parallel uzduž okrugle šipke. Obrada je *kontinuirana* 4-osna: os A okreće se unutar operacije, a pri nekim gibanjima posmakom okreće se istodobno s X, Y i Z. Za *indeksiranu* obradu, pri kojoj se A zaustavlja prije svakog reza, pogledajte [Vaš prvi 4-osni dio](@/guide/getting-started/first-4axis-part.md).

**Izvedite ovaj program u zraku prije nego što njime režete šipku.** Vodič prolazi kroz izvođenje u simulatoru PathPilot i probni hod kroz zrak bez šipke u steznoj glavi, a tek zatim kroz rezanje. Ta dva izvođenja dokazuju ono što kontinuirani program mora najprije dokazati: da upravljačka jedinica čita riječi A, posmake `G93` i povratak na `G94` onako kako ih je postprocesor zapisao.

Šipka se nastavlja iza modela u čeljusti stezne glave. Rotary Parallel zato ne obrađuje čelnu plohu modela na strani stezne glave: prolaz niz tu plohu bio bi rez kroz šipku. Pogledajte [Čelna ploha na strani stezne glave](#the-chuck-side-end-face).

Kontinuirani izlaz datoteke `tormach.cps` napisan je na temelju četiri probna gibanja u simulatoru PathPilot. Nijedan cjeloviti program još nije izveden ni u simulatoru ni na stroju.

Trebate datoteku stroja `tormach-770mx-microarc4.mch` i postprocesor `tormach.cps`. Oboje se isporučuje uz CamCraft, kao stroj `Tormach 770MX + microARC 4` i postprocesor `Tormach PathPilot`.

Popratne datoteke u repozitoriju:

- `examples/first-continuous-4axis-part.camproj`: dovršeni projekt.
- `examples/models/first-continuous-4axis-part.obj`: model.
- `examples/first-continuous-4axis-part.nc`: program koji projekt generira postprocesorom. Svaki isječak G-koda na ovoj stranici kopiran je iz te datoteke.

Otvorite projekt u aplikaciji pomoću **Open** ili ga postprocesirajte iz [naredbenog retka](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

U ovom je vodiču stezna glava na lijevoj strani radnog stola. Za okretnu os na desnoj strani pogledajte [Okretna os na desnoj strani radnog stola](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Posao i način stezanja šipke

Pripremak je okrugla šipka promjera 3/4 in u steznoj glavi stola microARC 4, s 2 in izvan čeljusti. Model je jednostavan valjak, promjera 0.680 in i duljine 1.25 in, na slobodnom kraju šipke. Jedna operacija, prolaz Rotary Parallel kuglastim vretenastim glodalom od 1/8 in, izvodi završnu obradu modela.

![Bočni i čeoni pogled na šipku u steznoj glavi: G54 X0 na čelnoj plohi slobodnog kraja, Y0 i Z0 na središnjici osi A te model kao isprekidana kontura.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Os šipke je os X jer se microARC 4 okreće oko X. Nultočka obratka G54 nalazi se na slobodnom kraju šipke, na središnjici osi A.

## Stroj, postprocesor i mjerna jedinica

1. **Postavite stroj.** U pregledniku kliknite redak **Machine**. Na popisu **Library** odaberite `Tormach 770MX + microARC 4`.
2. **Odaberite postprocesor.** U pregledniku kliknite redak **Post** i na popisu odaberite `Tormach PathPilot`.
3. **Postavite jedinicu.** Na istoj stranici, u retku **Program units**, odaberite **Inches**. Ovaj NC program počinje s `G20`.

Datoteka s opisom stroja navodi četiri podatka o osi A. Prije nego što se pouzdate u program, usporedite svaki od njih sa svojim strojem:

| U datoteci s opisom stroja | Vrijednost | Što je koristi |
|---|---|---|
| Rotacijska os oko X | `axis` 1, 0, 0 | Os koju operacija određuje prilagodbom modelu mora ležati na ovom pravcu. Slovo koje ispisuje postprocesor je A. |
| Hod osi A | Nije naveden | Isporučena datoteka dopušta kontinuirano brojanje kuta osi A. Ne daje granicu položaja osi A za provjeru stroja ni za postprocesor. |
| `nose_to_axis` | 10.6 (inča) | [Provjera prostora za zakretanje pri indeksiranju](@/guide/multi-axis/checks.md). To je kataloška udaljenost od čela vretena do središnjice osi A na vrhu hoda osi Z. |
| A `max_normal_speed` | 360 (stupnjeva u minuti) | Postprocesor ograničava svaki zakret osi A na tu brzinu. Datoteka s opisom stroja bez brzine osi A odbija se. |

Brzina osi A od 360 stupnjeva u minuti jest brzina kojom je simulator PathPilot radio u probnim gibanjima. To nije podatak tvrtke Tormach. Hod osi A nije naveden ni u isporučenoj datoteci ni u ovom oglednom projektu. Ovo nije verifikacija postavki PathPilota ni kabela i naprava na stroju. Ako vaš stroj ima druge vrijednosti, uredite kopiju datoteke s opisom stroja: pogledajte [Vrste strojeva](@/guide/check-and-post/machines.md).

## Model, pripremak i nultočka obratka

1. **Uvezite model.** Odaberite **File** > **Import model…** i odaberite `examples/models/first-continuous-4axis-part.obj`. OBJ datoteka nema mjernu jedinicu i CamCraft njezine brojeve čita kao milimetre. Os modela je os X. Njegov slobodni kraj je na X 0, a os prolazi kroz Y 0, Z 0.
2. **Postavite pripremak.** Otvorite izbornik grupe **Setup** (kliknite njezin naziv ispod gumba) i odaberite {{ <icon name="tree-stock" /> }} **Stock**. Odaberite **Box** i **Fixed size**. Upišite **Length (X)** 2, **Width (Y)** 0.75 i **Height (Z)** 0.75, zatim, pod **Position and rotation**, **X center** -1, **Y center** 0 i **Z bottom** -0.375. Svaka se vrijednost primjenjuje kada napustite njezino polje. Kvadar predstavlja 2 in šipke koji su izvan čeljusti. Pripremak oblika Cylinder uvijek stoji uzduž Z, pa ne može biti šipka uzduž X.
3. **Provjerite nultočku obratka.** Kliknite {{ <icon name="tree-wcs" /> }} **Origin**. Zadržite **X origin**, **Y origin** i **Z origin** na 0.

CamCraftu ne zadajete gdje se nalazi rotacijska os. Rotacijska operacija određuje os rotacije prilagodbom modelu, a ta os mora ležati na pravcu osi A stroja. Postprocesor zatim zakreće svaku točku oko nultočke obratka. Zato G54 Y0 i Z0 moraju biti na pravcu oko kojeg se stol okreće. Na stroju:

- Postavite G54 X0 na čelnoj plohi slobodnog kraja šipke.
- Pronađite središnjicu osi A po Y: mjernom urom opipajte dvije strane okrugle šipke u steznoj glavi i uzmite sredinu. Ondje postavite G54 Y0.
- Pronađite središnjicu osi A po Z: dotaknite vrh šipke i oduzmite njezin polumjer, 0.375 in. Ondje postavite G54 Z0. Z0 je središte šipke, a ne njezin vrh.
- Provjerite: zakrenite A za 180 stupnjeva i ponovno izmjerite šipku mjernom urom. Ako se dva očitanja razlikuju, šipka se u steznoj glavi ne vrti centrično, a polovica razlike je pogreška vaše središnjice.
- Postavite A na 0 ondje gdje želite. U ovom poslu nema značajke koja zahtijeva određeni kut, ali prvo gibanje osi A u programu je apsolutno.

## Alat

Upotrijebite kuglasto vretenasto glodalo od 1/8 in. Njegov zaobljeni vrh prati radijalne dodirne točke prolaza. Rotary Parallel planira i s ravnim vretenastim glodalom ili torusnim glodalom, ali takav se program još ne može postprocesirati: materijal koji ostavlja ne mjeri se. Za dio koji želite rezati upotrijebite kuglasti alat.

Kliknite {{ <icon name="tools" /> }} **Tools**, zatim **New...** i **New tool…**. Postavite **Type** na **Ball nose** i upišite ove vrijednosti:

| Polje | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Posmak (in/min) | 8 |

Odaberite **Add tool**. Brzina vrtnje i posmaci u ovom projektu brojevi su iz primjera. Oni nisu preporuka za vaš stroj, alat ili materijal.

Spiralni žlijeb dulji je od polumjera šipke, 0.375 in, jer se alat spušta niz čelnu plohu slobodnog kraja do središnjice osi A. Pogledajte [Provjera](#check-it).

## Operacija

Dodajte {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** iz grupe **Multi-axis** na vrpci. Postavite njegovo polje **Tool** na `BN 1/8`, kuglasto vretenasto glodalo, a polje **Source** na model, `first-continuous-4axis-part`. Kliknite **Rename**, upišite `Journal` i odaberite **Apply name**. Zatim postavite ove vrijednosti:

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

Ove točke objašnjavaju brojeve:

- **Sigurnosna visina je polumjer.** Rotary Parallel čita **Clearance Z** kao udaljenost od osi šipke. 0.875 in je 1/2 in izvan vanjske površine šipke. Alat se izmiče na taj polumjer prije nego što se A zakrene između dva prolaza.
- **Gornja i donja visina obuhvaćaju cijelu šipku.** **Bottom Z** je najniža točka u kojoj alat dodiruje šipku onako kako ona leži. Na -0.375 prolazi idu skroz oko šipke. Bottom Z iznad osi ograničava rez na gornji luk šipke.
- **Tolerancija i bočni pomak su grubi.** Zbog njih je program kratak (2871 redaka) za prvo izvođenje. Ne daju dobru površinu.

Ove točke razlikuju ostale kontinuirane operacije:

- **Rotary Contour** reže prstenove oko šipke koja stoji na svojoj osi. Odbija šipku koja leži uzduž X i upućuje na Rotary Parallel.
- **Rotary Offset** izvodi grubu obradu u prstenovima oko šipke. Svaka razina koja reže traži dva okretaja osi A. Isporučena datoteka s opisom stroja sada dopušta kontinuirano brojanje kuta osi A, pa prijašnje odbijanje zbog hoda -360..360 više ne vrijedi. Ovaj vodič za prolaz završne obrade koristi Rotary Parallel. Ovdje nije utvrđeno nijedno izvođenje operacije Rotary Offset na stroju.
- Nijedna operacija ne omata crtež (tekst ili niz utora) oko valjka. Pogledajte [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Provjerite

Kliknite {{ <icon name="act-show-paths" /> }} **Paths** i pogledajte putanju alata. Slika u nastavku prikazuje svako gibanje postprocesiranog programa, s X uzduž šipke i kutom A prema vrhu stranice.

![Svako gibanje programa, razvijeno: prolazi u radnom posmaku koji idu uzduž šipke pod jednim kutom A, zakreću A preko čelne plohe slobodnog kraja i vraćaju se pod drugim kutom, s brzim hodovima na kraju uz steznu glavu.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Gibanja posmakom čine prolaze uzduž šipke. Prolaz ide uzduž šipke pod jednim kutom A. Na slobodnom kraju prelazi kraj modela, zakreće A preko čelne plohe i vraća se pod drugim kutom. Na kraju uz steznu glavu alat se zaustavlja na X-1.25, izmiče se na sigurnosni polumjer, ondje brzim hodom u malim koracima zakreće A i vraća se natrag.

**Čelna ploha slobodnog kraja.** Na slobodnom kraju prolazi idu 1/16 in (polumjer alata) iza modela i ondje se alat spušta niz čelnu plohu do središnjice osi A: program ima gibanja posmakom na X0.0625 sa Z ispod 0. To je gibanje alata kroz zrak jer pripremak završava na X0.

<a id="the-chuck-side-end-face"></a>

### Čelna ploha na strani stezne glave

Na kraju kod stezne glave pripremak se nastavlja 3/4 in iza modela, u čeljusti. Prolaz niz tu čeonu plohu napravio bi utor širok 1/8 in od vanjske površine šipke do njezina središta i izradak bi se odvojio od šipke. Rotary Parallel očitava pripremak i ostavlja tu čeonu plohu neobrađenom. Program nema nijedno gibanje posmakom iza X-1.25, a na X-1.25 alat ostaje na polumjeru modela. Operacija to navodi u napomeni, u milimetrima:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Pravilo je ovo. Ako se pripremak nastavlja iza nekog kraja modela za više od jednog promjera alata, središte kugle ne prelazi taj kraj modela. Polovica kugle prelazi ga i ondje ne reže dublje od površine modela. Ako pripremak završava gdje i model ili se nastavlja za jedan promjer alata ili manje, čeona se ploha obrađuje do središnjice, kao na slobodnom kraju.

Operacija ima i drugu napomenu. Ona kaže da prolazi idu skroz oko šipke, pa stroj mora zakrenuti izradak za puni okretaj osi A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft zna samo za pripremak koji ste zadali. Zadajte pripremak toliko dug koliko šipka viri iz čeljusti. Ako pripremak završava ondje gdje završava model, CamCraft ondje vidi prazan prostor i program prereže šipku.

Kada pokrenete postprocesor, CamCraft provodi i ove provjere:

- **Provjera stroja.** Ako datoteka s opisom stroja navodi hod osi A, svaki kut A mora biti unutar tog hoda. Isporučena datoteka i ovaj primjer ne navode hod osi A, pa ova provjera ne daje nikakvo ograničenje položaja osi A.
- **Radijalna provjera.** Pri generiranju operacije rezni se alat provjerava prema modelu radi neželjenog zarezivanja alata u dio.

Prikaz pripremka može pokazivati skidanje materijala dok se izradak okreće. Ocjena pripremka ne ocjenjuje rotacijski program. Slika iz {{ <icon name="act-simulate" /> }} **Simulate** nije provjera neželjenog zarezivanja. **Deviate** i rezultat postprocesiranja javljaju da pripremak nije ocijenjen. Rezultat postprocesiranja počinje ovako:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

To je izjava da pripremak nije ocijenjen. To ne znači da je provjera prošla. Postprocesor svejedno ispisuje program. Pogledajte [Provjere](@/guide/multi-axis/checks.md).

## Generirajte program postprocesorom

Kliknite {{ <icon name="act-post" /> }} **Post** i spremite `first-continuous-4axis-part.nc`. Program počinje kao i indeksirani program: Z ide na vrh hoda, a A se u zasebnom retku zakreće na svoj prvi kut.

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

Nakon prvog gibanja osi A, Z je udaljenost od središnjice osi A. Prvi je prolaz na Z0.3399, na polumjeru modela. Gibanje koje ne zakreće A obično je `G94` gibanje: njegova F riječ izražena je u inčima po minuti.

### Gibanje koje zakreće A zajedno s X, Y i Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprocesor upisuje `G93` u prvo gibanje posmakom koje zakreće A zajedno s X, Y ili Z. `G93` je posmak s inverznim vremenom: F riječ nije brzina. To je 1 podijeljeno s trajanjem gibanja u minutama, i svaki `G93` redak ima vlastitu F riječ.

- `F7.347` znači 1/7.347 minute, oko 8.2 sekunde, za gibanje od 1.089 in. To je posmak operacije od 8 in/min.
- Kratko gibanje ima veliku F riječ. `F812.641` je gibanje od 0.07 sekunde. Velika F riječ u `G93` nije velika brzina.

Postprocesor koristi `G93` zbog onoga što je PathPilot simulator napravio u drugom načinu rada. U `G94` izvođenje `G1 X4 A180 F20` trajalo je 12 sekundi: upravljačka jedinica primijenila je F samo na X, Y, Z udaljenost, a A se zakretala u istom vremenu (Hub očitanje 2). Gibanje s malom X, Y, Z udaljenošću i velikim zakretom osi A tada bi zakretalo A onoliko brzo koliko to kratka udaljenost dopušta. S `G93` postprocesor navodi trajanje svakog gibanja. Simulator je prihvatio `G93` i izveo `G93 G1 X4 A180 F5` u 12 sekundi, što je 1/5 minute (Hub očitanje 3).

### Ograničenje brzine osi A i gibanje koje zakreće samo os A

Postprocesor svakom gibanju daje dulje od dvaju vremena: vrijeme potrebno da alat prijeđe svoju putanju alata posmakom operacije i vrijeme potrebno da se A zakrene brzinom osi A iz datoteke s opisom stroja. Granica duljine putanje alata uključuje zakrivljenu putanju u odnosu na izradak između zaokruženih XYZ i A riječi. Zaokruživanje čini gibanje sporijim, a ne bržim.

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

- Ova su gibanja na slobodnoj čeonoj plohi, gdje je putanja alata kratka, a zakret osi A velik. Brzina osi A određuje vrijeme: od A186.086 do A183.75 je 2.336 stupnjeva, a 2.336 x 154.109 daje 360 stupnjeva po minuti.
- `G94` stoji u zasebnom retku prije gibanja koje nije `G93` posmak.
- `G1 A182.334 F360` zakreće samo os A. Ostaje u `G94`, a njegova F riječ izražena je u stupnjevima po minuti: u simulatoru je `G1 A180 F360` trajao 30 sekundi (Hub očitanje 4).
- `G93` stoji na sljedećem gibanju koje zakreće A zajedno s X, Y ili Z.

### A broji dalje

Isti isječak prolazi kroz 180 stupnjeva: A182.334, A180, A178.582. Postprocesor ne upisuje A-177.666 za kut prije 180. U simulatoru je od A350 gibanje `G1 A10 F360` zakrenulo A unatrag za 340 stupnjeva i stalo na 10 (Hub očitanje 1): PathPilot čita A kao običan broj stupnjeva. Na 360 ne počinje ponovno od nule i ne ide kraćim putem. Zato je svaka A riječ kut najbliži prethodnome, a brojanje se nastavlja preko 180 i preko 360.

![A riječ svakog retka programa: ostaje između -85.741 i 265.687 stupnjeva; mjerilo dijagrama nije granica stroja, a reci u G93 označeni su ispod.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

U ovom programu A ostaje između -85.741 i 265.687 stupnjeva. Program koji se zakreće preko granice iz prilagođene datoteke s opisom stroja odbija se. Isporučena datoteka nema takvu granicu za A. Postprocesor unutar operacije ne upisuje odmotavanje osi.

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

`G94` se vraća prije posljednjeg brzog hoda, pa nijedna operacija ne završava u `G93`. Program završava sa Z na vrhu hoda i s A na posljednjem kutu, 265.686. Sljedeća operacija duljeg programa podiže Z i navodi vlastiti prvi A između -180 i 180.

<a id="what-the-post-refuses"></a>

## Što postprocesor odbija

`tormach.cps` odbija ove slučajeve, u poruci ih imenuje i ne zapisuje nikakvu datoteku:

| Slučaj | Poruka o odbijanju sadrži |
|---|---|
| A se mijenja unutar jedne operacije, ali datoteka s opisom stroja ne navodi brzinu osi A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A se zakreće preko hoda osi A navedenog u prilagođenoj datoteci s opisom stroja | `A counts on through 360 (PathPilot does not roll A over)` |
| Luk, ugrađeni ciklus obrade ili gibanje mjerne sonde koje bi zakrenulo A | `the post writes a turning A on straight G0 / G1 moves only` |
| Gibanje koje zakreće A iz početne točke koju postprocesor ne poznaje | `its path and time cannot be judged` |
| Gibanje koje zakreće A i ne može se podijeliti dovoljno sitno da ostane na svojoj putanji alata | `still bows` |
| Nagib koji os A oko X ne može izvesti (nagib po B ili C) | `the A axis about X cannot reach it` |

Pretposljednji redak odnosi se na putanju alata između dviju točaka. Stroj giba X, Y i Z po ravnoj crti dok se A zakreće, pa alat ne ide ravno preko izratka. Postprocesor svako takvo gibanje dijeli na kraća gibanja sve dok pogreška ne bude manja od 0.0002 in. Zato program ima mnogo kratkih `G93` redaka.

Odbijanje nije pogreška u vašem projektu. Ono znači da postprocesor za taj slučaj ne može zapisati siguran program. Pogledajte [Kako čitati odbijanje](@/guide/reference/refusals.md).

## Provjerite program u simulatoru PathPilot

Prije stroja pokrenite program u PathPilot simulatoru. Tormachov PathPilot HUB ima 770MX simulator.

1. Pokrenite 770MX simulator. U postavkama PathPilota uključite 4. os. Četiri probna gibanja izvedena su s PathPilotom v2.14.4 i s vrstom 4. osi `4" 4th Axis`. Tormachovi dokumenti za microARC 4 navode korake za stroj.
2. Unesite T1 u tablicu alata, s duljinom.
3. Postavite G54 tako da program ima dovoljno prostora: Z0 je središnjica osi A, a alat ide od Z0.875 dolje do malo ispod Z0.
4. Učitajte `first-continuous-4axis-part.nc` i pokrenite ga.

Provjerite ove točke. Da biste prijavili rezultat, otvorite novu prijavu (issue) s verzijama CamCrafta i PathPilota, korištenim programom i onime što ste opazili:

- Program se učitava bez pogreške na `G93` ili `G94` retku i izvodi se do `M30`.
- U retku 2686 položaj osi A je 180. U recima prije njega A je 183.75 i 182.334. U sljedećim se recima spušta na 178.582 i 176.25. Ne prolazi kroz 0.
- Položaj osi A ostaje između -85.741 i 265.687.
- Redak 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, traje oko 8 sekundi.
- Nakon programa upravljačka jedinica je u `G94`.

## Na stroju: blok po blok, zatim probni hod kroz zrak

Simulator ne prikazuje vašu steznu glavu, duljinu vašeg alata ni smjer u kojem se okreće vaš stol. Postavite nultočku obratka sa šipkom u steznoj glavi, kao gore. Zatim izvadite šipku i ove korake izvedite navedenim redoslijedom.

1. **Provjerite smjer osi A.** Samo za ovaj korak stavite šipku ili kazaljku u steznu glavu. U MDI načinu, s alatom dobro odmaknutim, izvršite `G0 A90` polazeći od A0. Strana koja je bila okrenuta prema vama (prednja) mora doći na vrh. Ako se gore podigne stražnja strana, stanite: smjer je za ovaj postprocesor obrnut. Nemojte pokretati program.
2. **Ispraznite steznu glavu.** Program ide na X-1.25, a čeljusti su na X-2. Provjerite da matica stezne čahure na tom X ne zapinje o tijelo stezne glave ni o čeljusti dok je alat na polumjeru šipke.
3. **Znajte svoj položaj G30.** Izmjena alata ide u pohranjeni položaj G30, a os A tamo se može okretati. Pohranjeni G30 Z držite na vrhu hoda.
4. **Pokrenite početak blok po blok.** Override posmaka i brzog hoda postavite nisko. Prolazite kroz retke korak po korak do prvog retka `G93` (redak 255). Pazite da `G53 G0 Z0` podigne Z prije `G0 A44.604` i da je svaki brzi hod između dva prolaza na Z0.875.
5. **Izvedite cijeli program kao probni hod u zraku.** Stezna glava neka ostane prazna, a override posmaka i brzog hoda nisko postavljen, s rukom na tipki za zaustavljanje posmaka (feed hold). Pratite da položaj osi A kod retka 2686 prijeđe kroz 180 bez skoka.
6. **Režite tek nakon uspješnog probnog hoda u zraku.** Ako neki od gornjih koraka nije prošao kako je opisano, stanite: nemojte za ovaj program stavljati šipku u steznu glavu.

Ako je svaki korak prošao kako je opisano, vaš stroj čita kontinuiranu os A, `G93` i `G94` onako kako ih postprocesor zapisuje. Zabilježite verziju PathPilota i rezultat u novoj prijavi (issue), zajedno s verzijom CamCrafta i korištenim programom.

## Prije nego što režete šipku

Program ostavlja čeonu plohu na strani stezne glave, pa ne prereže šipku. Nijedan cjeloviti kontinuirani program još nije izrezan na stroju. Ovo ostaje vaša odgovornost:

- Pripremak u projektu mora odgovarati šipki koja je u steznoj glavi: promjera 3/4 in, 2 in izvan čeljusti, sa slobodnim krajem na G54 X0. Ako je šipka dulja ili deblja, promijenite pripremak i ponovno generirajte.
- Prolaz u jednom rezu skida 0.035 in s polumjera šipke. Prolaz koji počinje na X-1.25 počinje uranjanjem u površinski sloj šipke.
- Broj okretaja i posmaci su vrijednosti iz primjera. Nisu preporuka.
- Prvi rez izvedite s nisko postavljenim overrideom posmaka i brzog hoda i s rukom na tipki za zaustavljanje posmaka (feed hold).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
