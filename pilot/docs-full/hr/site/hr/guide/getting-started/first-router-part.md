+++
title = "Vaš prvi izradak na routeru"
description = "Programirajte dio od pločastog materijala na stroju Sienci AltMill 4x4 (grblHAL) i pripremite izlaz za radioničke routere RichAuto DSP A11."
weight = 5
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ovaj vodič prolazi kroz posao rezanja pločastog materijala na CNC routeru, od postavljanja pripremka do provjerene datoteke `.nc`, uz CamCraftov profil stroja **Sienci AltMill 4x4** i ugrađeni postprocesor **grblHAL** (`assets/posts/grblhal.cps`), te donosi radioničke napomene za routere s ručnim upravljačem **RichAuto DSP A11**.

Prateći projekt u repozitoriju: `examples/first-router-part.camproj` (nosiva ploča `140 × 100 × 12 mm` centrirana na pločastom pripremku `200 × 160 × 12 mm`). Možete ga otvoriti u aplikaciji pomoću **Open** ili ga pokrenuti bez grafičkog sučelja prema [vodiču za CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Korak po korak: od 2D crteža do programa za router

Odjeljci u nastavku detaljno prolaze kroz dio iz pratećeg projekta. Isti koraci vrijede za svaki pločasti dio izrezan prema 2D crtežu:

1. **Postavite ploču i stroj.** Učitajte svoj router (na primjer **Tormach 24R** ili **Sienci AltMill 4x4**), na stranici **Stock** postavite pripremak **Box** koji odgovara debljini i dimenzijama vaše ploče te uvezite svoj 2D DXF profil na gornju plohu pripremka.
2. **Izrežite konturu s mostićima koji drže izradak.** Dodajte operaciju **2D Contour** na lanac vanjskog profila, odaberite ravno vretenasto glodalo (na primjer `EM-0400-2FL`) i na kartici **Passes** postavite **Tab count**, **Tab width** i **Tab height** tako da dio na donjem prolazu ostane pridržan za ploču. Mostići su uključeni kada je `Tab count` veći od `0`; nema zasebnog prekidača. Kliknite **Generate** i pregledajte putanju alata u grafičkom prikazu.
3. **Postprocesirajte i izvedite probni hod u zraku.** Kliknite **Post** da biste zapisali datoteku G-koda za upravljačku jedinicu svog routera. Prije rezanja materijala uvijek izvedite suhi probni hod u zraku iznad zaštitne podložne ploče stola.

## Stroj, pločasti pripremak i G54 u kutu

1. **Odaberite profil routera i postprocesor.** Otvorite izbornik strojeva i odaberite **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, glavno vreteno `1200–24000 RPM`). Postprocesor postavite na **grblHAL** (`grblhal.cps`). U odjeljku [Strojevi](@/guide/check-and-post/machines.md) opisano je kako CamCraft modelira routere u sklopu vrste stroja `mill`.
2. **Definirajte pločasti pripremak (`Setup > Stock`).** Upotrijebite pripremak `Box` dimenzija `200 × 160 × 12 mm` oko modela `140 × 100 × 12 mm`. Tako sa sve četiri strane ostaje rub od `30 mm` za pričvršćivanje: za obodne stezaljke, mjedene vijke ili obostranu ljepljivu traku na vašoj zaštitnoj podložnoj ploči od MDF-a.
3. **Modelirajte stezaljke ako se nalaze blizu reza.** CamCraft još nema namjenski generator zaštitne podložne ploče, vakuumskog stola ni stezaljki za routere — fizičke stezaljke modelirajte kao naprave (pogledajte [Stezni pribor](@/guide/set-up/workholding.md)) ili držite visinu povlačenja sigurno iznad glava elemenata za pričvršćivanje.
4. **Postavite nultočku obratka u kutu (`G54`).** U **Setup > Origin** postavite `G54` u **prednji lijevi gornji kut** pločastog pripremka (`X = -100`, `Y = -80`, `Z = 12` u koordinatama dokumenta). U postprocesiranom G-kodu (`G54`) sve X/Y koordinate ostaju pozitivne unutar `0..200 mm × 0..160 mm`. Dubine rezanja negativne su u odnosu na vrh ploče: konturno glodanje doseže `-12 mm`, a svrdlo doseže `-14.803 mm` radi proboja (`1 mm` preko punog promjera plus `1.803 mm` za vrh svrdla od `118°` ispod pripremka od `12 mm`). To odgovara dodirnoj ploči za Z u kutu ili pločici za nultočku položenoj na pripremak. Više o orijentaciji WCS-a pogledajte u [Jedinice i koordinate](@/guide/reference/units-and-coordinates.md).

## Odabir alata (ravno vretenasto glodalo i svrdlo)

Otvorite **Setup > Tools** i dodajte dva alata iz kataloga:

- **Ravno vretenasto glodalo (`EM-0600-4FL`):** promjer `6 mm`, kutni radijus `0 mm`, duljina rezne oštrice `15 mm`, promjer drške `8 mm`, `9500 RPM`, posmak `1800 mm/min`. Ravno čelo glodala istim alatom reže dno džepa i vanjski profil. Prije obrade profila uvijek usporedite iskoristivu duljinu rezne oštrice s debljinom ploče: ovdje rezne oštrice od `15 mm` s rezervom prelaze ploču od `12 mm`, dok bi kod ploče od `18 mm` šira drška od `8 mm` bila gurnuta u neobrađenu stijenku pripremka i izazvala odbijanje zbog nedovoljne korisne duljine alata.
- **Svrdlo (`DR-0600`):** spiralno svrdlo `6 mm` (duljina rezne oštrice `18 mm`, `7500 RPM`, posmak `620 mm/min`) za četiri montažne rupe `Ø6.2 mm` u kutovima. Spiralno svrdlo izrađuje prolazne rupe prije nego što rezovi glodanja oslobode izradak.

Na suhom drvu, MDF-u ili šperploči u svakoj operaciji postavite **Coolant = Off** kako postprocesor ne bi uključio obilno dovođenje rashladnog sredstva (`M8`). Pogledajte [Alati](@/guide/set-up/tools.md) i [Postavke stezanja](@/guide/set-up/setups.md).

## Redoslijed rezanja i operacije

Redoslijed operacija odredite iznutra prema van kako bi okolna ploča čvrsto držala dio sve do posljednjeg reza (pogledajte [Redoslijed operacija](@/guide/check-and-post/order-of-operations.md) i [2D operacije](@/guide/operations/operations-2d.md)):

1. **`Drill1` (kartica Drill > Drill).** Kliknite **Detect holes** na `router-part` da biste unijeli četiri prolazne rupe dok je ploča još potpuno netaknuta. Ostavite **Cycle** na `Auto` (`grblhal.cps` ispisuje ciklus `G73` za bušenje u koracima s lomom strugotine kada je zadan korak bušenja od `4 mm`), **Clearance** na `Top of stock + 15 mm`, **Retract** na `Top of stock + 5 mm`, a za rashladno sredstvo **Coolant = Off**. Otkrivene prolazne rupe uključuju proboj od `1 mm` preko punog promjera (plus vrh svrdla od `1.803 mm` za kut `118°`) ispod pripremka od `12 mm`: dno bušenja u postprocesiranom programu je `-14.803 mm` u `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` za prvu rupu). Provjerite tu dubinu prije pokretanja svrdla.
2. **`2D Pocket1` (kartica 2D > Pocket).** Pomoću `EM-0600-4FL` odaberite plohu dna središnjeg udubljenja (džepa) dimenzija `50 × 30 × 4 mm`. Upotrijebite strategiju `Waterline`, **Entry = Helix** (polumjer zavojnice `1.2 mm`), bočni pomak `3 mm`, dubinu po koraku `2 mm`, posmak uranjanja `400 mm/min`, a za rashladno sredstvo **Coolant = Off**.
3. **`2D Contour1` (kartica 2D > Contour — posljednje, s mostićima koji drže izradak).** Odaberite lance vanjskih donjih bridova na `router-part` za konturno glodanje istim ravnim vretenastim glodalom `EM-0600-4FL`, tako da slijed `Drill` -> `Pocket` -> `Contour` zahtijeva samo jednu ručnu izmjenu alata (`T1 M6` -> `T2 M6`):
   - Zadržite **Side = Outside** i kompenzaciju polumjera alata **In computer** (`G40`).
   - Postavite **Top** na `Top of stock (0 mm)`, **Bottom** na `Bottom of stock (0 mm)` i **Stepdown** na `4 mm` (tri prolaza po dubini: `-4`, `-8`, `-12 mm`).
   - Na kartici **Passes** postavite mostiće koji drže izradak: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. U posljednjem prolazu na punoj dubini glodalo prelazi preko četiri mostića od `8 mm` na obodu, tako da gotovi nosač ostaje pričvršćen za ploču umjesto da se otrgne i naleti na glodalo.

## Simulirajte, provjerite zračnosti i postprocesirajte u `.nc`

Kliknite **Simulate**, prođite klizačem kroz `Drill1` -> `2D Pocket1` -> `2D Contour1` i provjerite **Deviate**:

- Provjerite da ima `0` neželjenih zarezivanja alata u dio i potvrdite da četiri obodna mostića i dalje spajaju dio s vanjskim otpadnim dijelom ploče.
- Mala zaobljenja od `3 mm` u unutarnjim kutovima ostaju neizrezana unutar oštrih kutova džepa od `90°` (to je višak materijala koji ostavlja okruglo vretenasto glodalo od `6 mm`, a ne neželjeno zarezivanje alata u dio).
- Provjerite zračnost i za konturno glodanje (`-12 mm` Z u `G54`) i za proboj svrdla (`-14.803 mm` Z: `1 mm` preko punog promjera plus vrh svrdla od `1.803 mm` ispod pripremka od `12 mm`). Potvrdite da zaštitna podložna ploča dopušta toliko prodiranje te da su svi vijci i drugi elementi za pričvršćivanje izvan putanja alata za bušenje i konturno glodanje duž cijele dubine rezanja tih putanja.

Kliknite **Post** (uz odabran **grblHAL**) da biste zapisali `first-router-part.nc`. Ispravan program počinje metričkim zaglavljem postprocesora `grblhal.cps`, prije svakog `T<n> M6` podiže alat pomoću `G53 G0 Z0`, izvodi `G54`, bušenje u koracima `G73` za `Drill1`, spiralni ulaz za `2D Pocket1`, obodne prolaze s mostićima za `2D Contour1` i uredno završava s `G53 G0 Z0` / `M30` (te ne ispisuje retke `G43`, `G49` ni `%`):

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

## Česta odbijanja za routere

Nekoliko sigurnosnih provjera štiti poslove na routeru prije nego što se zapiše datoteka `.nc` (pogledajte [Postprocesiranje i verifikacija](@/guide/check-and-post/posting.md) i [Popis odbijanja](@/guide/reference/refusals.md)):

- **Kompenzacija polumjera alata `G41` / `G42`:** `grblhal.cps` odbija kompenzaciju Control ili Wear i u poruci je izričito navodi (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Ostavite odabrano **In computer**.
- **Kruto urezivanje navoja (`G84`):** `grblhal.cps` odbija cikluse urezivanja navoja `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Nedostaju sigurnosna visina ili visina povlačenja / `AfterOperation::Home`:** `grblhal.cps` odbija operaciju za koju nije navedena sigurnosna ravnina (clearance) ili ravnina povlačenja (retract) te odbija radnju `Home` nakon operacije.
- **Granice broja okretaja glavnog vretena:** vrijednosti RPM iznad `24000` (ili negativne odnosno beskonačne i nebrojčane vrijednosti) odbijaju se prema rasponu glavnog vretena stroja `Sienci AltMill 4x4`.
- **Mjerenje sondom na grblHAL-u:** `grblhal.cps` odbija operacije mjerenja sondom.
- **Doseg drške i sudari sa stolom / napravama:** duboki izrezi koji premašuju iskoristivu vrijednost `flute_len` uz veću dršku ili putanje alata koje se sudaraju s napravama ili granicama osi Z ne prolaze verifikaciju i blokiraju postprocesiranje.

## Routeri u radionici s RichAuto DSP A11

CamCraft isporučuje namjenski postprocesor `richauto.cps` za **RichAuto DSP A11**. On zapisuje metričke datoteke `.mmg`. Profili strojeva Laguna i Grizzly još se ne isporučuju; konfigurirajte i provjerite datoteku s opisom stroja za svoj router. Gornji grblHAL program nije RichAuto program.

RichAuto postprocesor prema zadanim postavkama koristi jedan alat po programu. Ručna izmjena alata unutar programa zahtijeva opciju postprocesora `ReadT`, ručni upravljač postavljen na Read T i datoteku s opisom stroja koja navodi ručnu izmjenu alata. Pridržavajte se sljedećih postupaka za pripremu upravljačke jedinice iz javno dostupnih OEM priručnika za rukovatelje za RichAuto DSP A11:

- **Formatiranje USB memorije (`FAT16` / `FAT32`) i nazivi datoteka `8.3`:** formatirajte USB memoriju kao **`FAT32`** (ili `FAT16`; memorije od `2–8 GB` obično su najpouzdanije — izbjegavajte exFAT i NTFS) i svaku datoteku nazovite strogo prema pravilu **`8.3`**, velikim ASCII slovima i bez razmaka (na primjer `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Programe veće od nekoliko stotina kilobajta prije pritiska na start kopirajte s `U-Disk` u internu memoriju DSP-a (`512 MB`) kako prekidi USB veze ne bi mogli zaustaviti gibanje usred reza.
- **Provjerite `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Postavite **`AbsCntr = Off`** kako bi se koristila inkrementalna središta lukova (`I`/`J`, u skladu s `G91.1`), umjesto da se `I`/`J` tumače kao apsolutne koordinate središta, što male lukove iskrivljuje u široke kružnice.
  - Prije rezanja sirovca provjerite `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` i `Ign G40` u odnosu na ožičenje svojeg routera.
- **Kalibrirajte pločicu za dodirivanje po osi Z (`C.A.D Thickness`):** pomičnim mjerilom izmjerite visinu aluminijske ili mjedene pločice u milimetrima i spremite točno tu vrijednost u **`MENU -> Machine Setup -> C.A.D Thickness`**. Ručnim pomakom (jog) dovedite X i Y u prednji lijevi kut lima ili ploče (`G54` `(0, 0)`) i pritisnite **`XY→0`** kako biste postavili X/Y ishodište obratka. **`ORIGIN/OK`** vraća na postojeće ishodište obratka; ne postavlja ishodište. Pogledajte [OEM priručnik za RichAuto A11, odjeljke 2.3 i 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Položite pločicu ravno na površinu lima ili ploče ispod reznog alata (po potrebi priključite stezaljku za uzemljenje) i pritisnite **`ON/OFF + MENU`** za automatsko postavljanje nultočke Z (ili dodirnite površinu uz pomoć papirnatog listića i ručno postavite Z na nulu).
- **Uz zadane postavke postprocesora koristite po jednu datoteku `.mmg` za svaki rezni alat.** U CamCraftu isključite operacije drugog alata, odaberite postprocesor RichAuto DSP A11 i za svaki rezni alat postprocesirajte po jednu datoteku **s jednim alatom**: `DRILL1.MMG` za `DR-0600`, zatim `MILL1.MMG` za `EM-0600-4FL`. Prije **probnog hoda u zraku** iznad obratka provjerite u programu i postavkama ručnog upravljača predviđeno ishodište obratka i sigurnosnu visinu. Uvjeti za ručnu izmjenu alata unutar jednog programa navedeni su gore.

## Popis snimki zaslona

Dostupno je snimanje korisničkog sučelja bez prikaza prozora (headless). Sljedeće slike za vodič još treba snimiti i provjeriti:

- Okvir sirovca (`200 × 160 × 12 mm`), model nosača i ishodište `G54` sprijeda lijevo
- Spiralni kosi ulaz operacije `2D Pocket1` i koncentrični prolazi na konstantnoj visini Z unutar središnjeg udubljenja
- Putanja alata `2D Contour1` po vanjskom obodu s prikazom četiri mostića od `8 mm` koji drže izradak na posljednjem prolazu
- Prikaz uklanjanja materijala `Simulate` + `Deviate` za gotov nosač s mostićima

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
