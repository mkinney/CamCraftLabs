+++
title = "Vaš prvi dio na ruteru"
description = "Programirajte dio od pločastog materijala na mašini Sienci AltMill 4x4 (grblHAL) i pripremite izlaz za RichAuto DSP A11 rutere u radionicama."
weight = 5
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ovaj vodič prolazi kroz posao na CNC ruteru s pločastim materijalom, od postavljanja pripremka do provjerene `.nc` datoteke, koristeći CamCraftov profil mašine **Sienci AltMill 4x4** i ugrađeni **grblHAL** postprocesor (`assets/posts/grblhal.cps`), uz napomene iz radionice za ručne **RichAuto DSP A11** rutere.

Prateći projekat u repozitoriju: `examples/first-router-part.camproj` (ploča nosača `140 × 100 × 12 mm` centrirana na pripremku u obliku ploče `200 × 160 × 12 mm`). Možete ga otvoriti u aplikaciji pomoću **Open** ili ga pokrenuti bez grafičkog sučelja prema [CLI vodiču](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Vodič korak po korak: od 2D crteža do programa za ruter

Odjeljci u nastavku detaljno prolaze kroz dio iz pratećeg projekta. Isti koraci vrijede i za svaki dio od ploče koji se reže prema 2D crtežu:

1. **Postavite ploču i mašinu.** Učitajte svoj ruter (na primjer **Tormach 24R** ili **Sienci AltMill 4x4**), na stranici **Stock** zadajte **Box** pripremak koji odgovara debljini i dimenzijama vaše ploče, pa uvezite svoj 2D DXF profil na gornju površinu pripremka.
2. **Izrežite vanjsku konturu s mostićima za držanje.** Dodajte **2D Contour** operaciju na lanac vanjskog profila, odaberite ravno vretenasto glodalo (na primjer `EM-0400-2FL`) i na kartici **Passes** zadajte **Tab count**, **Tab width** i **Tab height** tako da dio pri najnižem prolazu ostane pričvršćen za ploču. Mostići su uključeni kada je `Tab count` veće od `0`; nema zasebnog prekidača. Kliknite **Generate** i pregledajte putanju alata u prikazu (viewport).
3. **Pokrenite postprocesor i prazan hod.** Kliknite **Post** da zapišete G-kod datoteku za upravljačku jedinicu svog rutera. Prije rezanja materijala uvijek izvedite suhi prazan hod iznad zamjenjive podložne ploče.

## Mašina, pripremak u obliku ploče i G54 u uglu

1. **Odaberite profil rutera i postprocesor.** Otvorite izbornik mašina i odaberite **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, vreteno `1200–24000 RPM`). Postprocesor postavite na **grblHAL** (`grblhal.cps`). Pogledajte [Mašine](@/guide/check-and-post/machines.md) kako biste vidjeli kako CamCraft modelira rutere pod vrstom mašine `mill`.
2. **Definišite pripremak u obliku ploče (`Setup > Stock`).** Koristite `Box` pripremak dimenzija `200 × 160 × 12 mm` oko modela `140 × 100 × 12 mm`. Time na sve četiri strane ostaje rub za pritezanje od `30 mm` za stege po obodu, mesingane vijke ili dvostranu ljepljivu traku na vašoj MDF zamjenjivoj podložnoj ploči.
3. **Modelirajte stege ako se nalaze blizu reza.** CamCraft još nema poseban generator zamjenjive podložne ploče, vakuumskog stola ili stega za rutere – fizičke stege modelirajte kao stezne naprave (pogledajte [Stezanje obratka](@/guide/set-up/workholding.md)) ili visinu odmicanja alata držite sigurno iznad glava vijaka.
4. **Postavite nultu tačku radnog predmeta u uglu (`G54`).** U **Setup > Origin** postavite `G54` u **prednji lijevi gornji ugao** pripremka u obliku ploče (`X = -100`, `Y = -80`, `Z = 12` u koordinatama dokumenta). U G-kodu iz postprocesora (`G54`) svaka X/Y koordinata ostaje pozitivna unutar `0..200 mm × 0..160 mm`. Dubine rezanja su negativne u odnosu na gornju površinu ploče: konturna obrada doseže `-12 mm`, a burgija doseže `-14.803 mm` radi probijanja (`1 mm` iza punog promjera plus `1.803 mm` za vrh burgije od `118°`, ispod pripremka od `12 mm`). To odgovara ugaonoj Z dodirnoj pločici ili pločici za nultu tačku (zero puck) položenoj na ploču. Za više o orijentaciji koordinatnog sistema obratka pogledajte [Jedinice i koordinate](@/guide/reference/units-and-coordinates.md).

## Izbor alata (ravno vretenasto glodalo i burgija)

Otvorite **Setup > Tools** i dodajte dva rezna alata iz kataloga:

- **Ravno vretenasto glodalo (`EM-0600-4FL`):** promjer `6 mm`, poluprečnik ugla glodala `0 mm`, dužina reznog dijela `15 mm`, promjer drške `8 mm`, `9500 RPM`, posmak `1800 mm/min`. Ravno čelo alata reže dno džepa i vanjski profil istim alatom. Prije obrade profila uvijek uporedite korisnu dužinu zuba s debljinom ploče: ovdje zubi od `15 mm` s rezervom prelaze ploču od `12 mm`, dok bi ploča od `18 mm` gurnula širu dršku od `8 mm` uz neobrađenu stijenku pripremka i izazvala odbijanje zbog dosega alata.
- **Burgija (`DR-0600`):** spiralna burgija `6 mm` (dužina reznog dijela `18 mm`, `7500 RPM`, posmak `620 mm/min`) za četiri montažne rupe `Ø6.2 mm` u uglovima. Spiralna burgija izrađuje prolazne rupe prije nego što rezovi glodanja oslobode dio.

Na suhom drvu, MDF-u ili šperploči u svakoj operaciji postavite **Coolant = Off** kako postprocesor ne bi uključio obilno hlađenje rashladnim sredstvom (`M8`). Pogledajte [Alati](@/guide/set-up/tools.md) i [Postavke stezanja](@/guide/set-up/setups.md).

## Redoslijed rezanja i operacije

Operacije poredajte iznutra prema van, tako da okolna ploča drži dio čvrsto sve do posljednjeg reza (pogledajte [Redoslijed operacija](@/guide/check-and-post/order-of-operations.md) i [2D operacije](@/guide/operations/operations-2d.md)):

1. **`Drill1` (kartica Drill > Drill).** Kliknite **Detect holes** na `router-part` da popunite četiri prolazne rupe dok je ploča još potpuno cijela. **Cycle** ostavite na `Auto` (`grblhal.cps` ispisuje `G73` duboko bušenje s lomljenjem strugotine kada je zadan korak bušenja od `4 mm`), **Clearance** na `Top of stock + 15 mm`, **Retract** na `Top of stock + 5 mm` i **Coolant = Off**. Otkrivene prolazne rupe uključuju probijanje od `1 mm` iza punog promjera (plus vrh burgije od `1.803 mm` za `118°`) ispod pripremka od `12 mm`: dno bušenja iz postprocesora je `-14.803 mm` u `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` za prvu rupu). Provjerite ovu dubinu prije pokretanja burgije.
2. **`2D Pocket1` (kartica 2D > Pocket).** Odaberite površinu dna središnjeg udubljenja `50 × 30 × 4 mm` koristeći `EM-0600-4FL` za obradu džepa. Koristite strategiju `Waterline`, ulaz u materijal **Entry = Helix** (poluprečnik spirale `1.2 mm`), razmak između prolaza `3 mm`, dubinu rezanja `2 mm`, posmak za aksijalno spuštanje `400 mm/min` i **Coolant = Off**.
3. **`2D Contour1` (kartica 2D > Contour – posljednja, s mostićima za držanje).** Odaberite lance vanjskih donjih ivica dijela `router-part` koristeći isto ravno vretenasto glodalo `EM-0600-4FL`, tako da `Drill` -> `Pocket` -> `Contour` zahtijeva samo jednu ručnu izmjenu alata (`T1 M6` -> `T2 M6`):
   - Zadržite **Side = Outside** i kompenzaciju glodala **In computer** (`G40`).
   - Postavite **Top** na `Top of stock (0 mm)`, **Bottom** na `Bottom of stock (0 mm)` i **Stepdown** na `4 mm` (tri prolaza po dubini: `-4`, `-8`, `-12 mm`).
   - Na kartici **Passes** zadajte mostiće za držanje: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Na završnom prolazu pune dubine glodalo prelazi preko četiri mostića od `8 mm` na obodu, tako da gotovi nosač ostaje pričvršćen za ploču umjesto da se otrgne i zahvati ga alat.

## Simulacija, provjera sigurnih razmaka i postprocesor za `.nc`

Kliknite **Simulate**, prođite kroz `Drill1` -> `2D Pocket1` -> `2D Contour1` i provjerite **Deviate**:

- Provjerite da ima `0` neželjenih zasijecanja alata i potvrdite da četiri mostića za držanje na obodu ostaju spojena s vanjskim ostatkom ploče.
- Mala unutrašnja zaobljenja u uglovima od `3 mm` ostaju neodrezana unutar oštrih uglova džepa od `90°` (višak materijala koji ostavlja okruglo vretenasto glodalo od `6 mm`, a ne neželjeno zasijecanje).
- Provjerite sigurne razmake i za konturnu obradu (`-12 mm` Z u `G54`) i za probijanje burgijom (`-14.803 mm` Z: `1 mm` iza punog promjera plus vrh burgije od `1.803 mm` ispod pripremka od `12 mm`). Potvrdite da zamjenjiva podložna ploča dopušta ovoliki prodor i da su svi vijci i drugi spojni elementi izvan putanja alata za bušenje i konturnu obradu po cijeloj njihovoj dubini rezanja.

Kliknite **Post** (s odabranim **grblHAL**) da zapišete `first-router-part.nc`. Ispravan program počinje metričkim zaglavljem iz `grblhal.cps`, podiže alat pomoću `G53 G0 Z0` prije svakog `T<n> M6`, izvršava `G54`, `G73` duboko bušenje za `Drill1`, spiralni ulaz u materijal za `2D Pocket1`, prolaze po obodu s mostićima za `2D Contour1` i uredno završava s `G53 G0 Z0` / `M30` (i ne ispisuje linije `G43`, `G49` ni `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Uobičajena odbijanja kod rutera

Nekoliko sigurnosnih provjera štiti poslove na ruteru prije nego što se zapiše `.nc` datoteka (pogledajte [Postprocesiranje i provjera](@/guide/check-and-post/posting.md) i [Referenca odbijanja](@/guide/reference/refusals.md)):

- **Kompenzacija glodala `G41` / `G42`:** `grblhal.cps` odbija Control ili Wear kompenzaciju i u poruci je imenuje (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Ostavite odabrano **In computer**.
- **Kruto urezivanje navoja (`G84`):** `grblhal.cps` odbija `G84` cikluse urezivanja navoja (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Nedostaju visine sigurnog razmaka ili odmicanja alata / `AfterOperation::Home`:** `grblhal.cps` odbija operaciju bez zadane ravni sigurnog razmaka ili ravni odmicanja i odbija radnju `Home` nakon operacije.
- **Granice broja obrtaja vretena:** RPM vrijednosti iznad `24000` (ili negativne vrijednosti i vrijednosti koje nisu konačan broj) odbijaju se prema opsegu vretena mašine `Sienci AltMill 4x4`.
- **Mjerenje sondom na grblHAL-u:** `grblhal.cps` odbija operacije mjerenja sondom.
- **Dohvat drške i sudari sa stolom / steznim napravama:** duboki izrezi koji prelaze iskoristivu dužinu `flute_len` uz veću dršku, ili putanje alata koje dovode do sudara sa steznim napravama ili granicama Z ose, ne prolaze provjeru i blokiraju postprocesiranje.

## Radionički ruteri s upravljačkom jedinicom RichAuto DSP A11

CamCraft isporučuje namjenski postprocesor `richauto.cps` za **RichAuto DSP A11**. On zapisuje metričke `.mmg` datoteke. Profili mašina Laguna i Grizzly još se ne isporučuju; konfigurišite i provjerite datoteku s opisom mašine za svoj ruter. Gornji grblHAL program nije RichAuto program.

RichAuto postprocesor zadano koristi jedan alat po programu. Ručna izmjena alata unutar programa zahtijeva opciju postprocesora `ReadT`, ručni upravljač (pendant) postavljen na Read T i datoteku s opisom mašine u kojoj je navedena ručna izmjena alata. Pridržavajte se sljedećih postupaka za pripremu upravljačke jedinice iz javnih OEM priručnika za rukovaoce za RichAuto DSP A11:

- **Formatiranje USB memorije (`FAT16` / `FAT32`) i `8.3` imena datoteka:** Formatirajte USB fleš memoriju kao **`FAT32`** (ili `FAT16`; memorije od `2–8 GB` obično su najpouzdanije — izbjegavajte exFAT i NTFS) i svakoj datoteci dajte ime strogo u formatu **`8.3`**, velikim ASCII slovima i bez razmaka (na primjer, `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Programe veće od nekoliko stotina kilobajta prije pritiska na start kopirajte s `U-Disk` u internu DSP memoriju (`512 MB`), kako prekidi USB veze ne bi mogli zaustaviti kretanje usred reza.
- **Provjerite `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Postavite **`AbsCntr = Off`** kako bi se koristili inkrementalni centri lukova (`I`/`J`, u skladu s `G91.1`), umjesto da se `I`/`J` tumače kao apsolutne koordinate centra, što male lukove iskrivljuje u velike kružnice.
  - Prije rezanja pripremka provjerite `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` i `Ign G40` u odnosu na ožičenje svog rutera.
- **Kalibrišite pločicu za dodirno nuliranje Z ose (`C.A.D Thickness`):** Pomičnim mjerilom izmjerite visinu aluminijske ili mesingane pločice za dodirno nuliranje u milimetrima i sačuvajte tačno tu vrijednost u **`MENU -> Machine Setup -> C.A.D Thickness`**. Ručnim pomjeranjem (jog) dovedite X i Y u prednji lijevi ugao ploče (`G54` `(0, 0)`) i pritisnite **`XY→0`** da postavite radni koordinatni početak X/Y. **`ORIGIN/OK`** vraća na postojeći radni koordinatni početak; ne postavlja koordinatni početak. Pogledajte [RichAuto A11 OEM priručnik, odjeljci 2.3 i 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Položite pločicu ravno na površinu ploče ispod alata (ako je potrebno, priključite stezaljku za uzemljenje) i pritisnite **`ON/OFF + MENU`** za automatsko nuliranje Z ose (ili dodirnite površinu preko listića papira i ručno postavite nultu tačku Z).
- **Uz zadane postavke postprocesora koristite jednu `.mmg` datoteku po alatu.** U CamCraftu potisnite (suppress) operacije drugog alata, odaberite postprocesor RichAuto DSP A11 i postprocesirajte po jednu datoteku **sa samo jednim alatom** za svaki rezni alat: `DRILL1.MMG` za `DR-0600`, zatim `MILL1.MMG` za `EM-0600-4FL`. Prije **probnog reza u zraku** iznad obratka provjerite da program i postavke pendanta odgovaraju predviđenom radnom koordinatnom početku i sigurnom razmaku. Uslovi za ručnu izmjenu alata unutar jednog programa navedeni su gore.

## Kontrolna lista snimaka ekrana

Dostupno je snimanje korisničkog interfejsa bez prikaza na ekranu (headless). Sljedeće slike za vodič još treba snimiti i provjeriti:

- Kvadar pripremka (`200 × 160 × 12 mm`), model nosača i koordinatni početak `G54` sprijeda lijevo
- `2D Pocket1`: spiralna rampa i koncentrični waterline prolazi unutar središnjeg udubljenja
- `2D Contour1`: putanja po obodu koja na posljednjem prolazu prikazuje četiri mostića za držanje od `8 mm`
- `Simulate` + `Deviate`: prikaz uklanjanja materijala na gotovom nosaču s mostićima

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
