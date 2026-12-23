+++
title = "Din første maskindel på en CNC-fræser"
description = "Programmer en maskindel i plademateriale på Sienci AltMill 4x4 (grblHAL), og forbered output til RichAuto DSP A11-fræsere på værkstedet."
weight = 5
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne vejledning gennemgår en CNC-fræseopgave i plademateriale fra opsætning af råemnet til en kontrolleret `.nc`-fil med CamCrafts maskinprofil **Sienci AltMill 4x4** og den indbyggede **grblHAL**-postprocessor (`assets/posts/grblhal.cps`), plus værkstedsnoter til håndholdte **RichAuto DSP A11**-fræsere.

Tilhørende projekt i repositoriet: `examples/first-router-part.camproj` (`140 × 100 × 12 mm` beslagplade centreret på et `200 × 160 × 12 mm` pladeråemne). Du kan åbne det i appen med **Open** eller køre det uden brugerflade via [CLI-vejledningen](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Gennemgang: fra en 2D-tegning til et fræserprogram

Afsnittene nedenfor gennemgår maskindelen i det tilhørende projekt i detaljer. De samme trin gælder generelt for enhver maskindel i plade, der skæres ud efter en 2D-tegning:

1. **Klargør pladen og maskinen.** Indlæs din fræsemaskine (for eksempel **Tormach 24R** eller **Sienci AltMill 4x4**), indstil et **Box**-råemne, der svarer til din plades tykkelse og mål, på siden **Stock**, og importér din 2D DXF-profil på toppen af råemnet.
2. **Lav kontursnittet med holdetappe.** Tilføj en **2D Contour**-operation på den ydre profilkæde, vælg en flad skaftfræser (for eksempel `EM-0400-2FL`), og indstil på fanen **Passes** **Tab count**, **Tab width** og **Tab height**, så maskindelen holdes fast på pladen i det nederste gennemløb. Holdetappe er slået til, når `Tab count` er større end `0`; der er ingen separat til/fra-knap. Klik på **Generate**, og kontrollér værktøjsbanen i visningsvinduet.
3. **Postprocessér og kør et luftsnit.** Klik på **Post** for at skrive G-kodefilen til din routers styring. Kør altid et tørt luftsnit over offerpladen, før der skæres i materiale.

## Maskine, pladeråemne og G54 i hjørnet

1. **Vælg routerprofilen og postprocessoren.** Åbn maskinvælgeren, og vælg **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, spindel `1200–24000 RPM`). Indstil postprocessoren til **grblHAL** (`grblhal.cps`). Se [Maskiner](@/guide/check-and-post/machines.md) om, hvordan CamCraft modellerer routere under maskintypen `mill`.
2. **Definér pladeråemnet (`Setup > Stock`).** Brug et `Box`-råemne på `200 × 160 × 12 mm` omkring modellen på `140 × 100 × 12 mm`. Det giver en fastspændingsbort på `30 mm` på alle fire sider til spændejern langs omkredsen, messingskruer eller dobbeltklæbende tape oven på din offerplade af MDF.
3. **Modellér spændejern, hvis de sidder tæt på et snit.** CamCraft har endnu ingen særskilt generator til offerplade, vakuumbord eller spændejern til routere – modellér fysiske spændejern som emneholdere (se [Emneopspænding](@/guide/set-up/workholding.md)), eller hold tilbagekørselshøjden sikkert over hovederne på skruer og andre fastgørelseselementer.
4. **Indstil en nulpunktforskydning i hjørnet (`G54`).** Placér i **Setup > Origin** `G54` i **det forreste venstre øverste hjørne** af pladeråemnet (`X = -100`, `Y = -80`, `Z = 12` i dokumentkoordinater). I den postprocesserede G-kode (`G54`) forbliver alle X/Y-koordinater positive inden for `0..200 mm × 0..160 mm`. Skæredybderne er negative i forhold til pladens overside: konturen når `-12 mm`, og boret når `-14.803 mm` for at bryde igennem (`1 mm` forbi fuld diameter plus `1.803 mm` til borspidsen på `118°` under råemnet på `12 mm`). Dette passer til en Z-tasteplade i hjørnet eller en nulstillingsklods, der hviler på pladen. Se [Enheder og koordinater](@/guide/reference/units-and-coordinates.md) for mere om orienteringen af WCS.

## Valg af værktøj (flad skaftfræser og bor)

Åbn **Setup > Tools**, og tilføj to katalogværktøjer:

- **Flad skaftfræser (`EM-0600-4FL`):** diameter `6 mm`, hjørneradius `0 mm`, sporlængde `15 mm`, skaftdiameter `8 mm`, `9500 RPM`, tilspænding `1800 mm/min`. Den flade ende skærer både lommens bund og den udvendige profil med samme værktøj. Sammenlign altid den brugbare sporlængde med pladetykkelsen før profilfræsning: her rækker spor på `15 mm` med margin gennem hele tykkelsen af pladen på `12 mm`, mens en plade på `18 mm` ville presse det bredere skaft på `8 mm` mod den uskårne væg i råemnet og udløse en afvisning på grund af rækkevidden.
- **Bor (`DR-0600`):** spiralbor på `6 mm` (sporlængde `18 mm`, `7500 RPM`, tilspænding `620 mm/min`) til de fire monteringshuller på `Ø6.2 mm` i hjørnerne. Spiralboret laver de gennemgående huller, før snittene fra fræsningen løsner maskindelen.

I tørt træ, MDF eller krydsfiner skal du indstille **Coolant = Off** i hver operation, så postprocessoren ikke tænder for overrisling med skærevæske (`M8`). Se [Værktøj](@/guide/set-up/tools.md) og [Opspændinger](@/guide/set-up/setups.md).

## Snitrækkefølge og operationer

Ordn operationerne indefra og ud, så den omgivende plade bliver ved med at holde maskindelen stift fast indtil det allersidste snit (se [Operationernes rækkefølge](@/guide/check-and-post/order-of-operations.md) og [2D-operationer](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill tab > Drill).** Klik på **Detect holes** på `router-part` for at indsætte de fire gennemgående huller, mens pladen er helt intakt. Lad **Cycle** stå på `Auto` (`grblhal.cps` udskriver `G73` universal-dybdeboring med spånbrud, når der er indstillet et dybdeboringstrin på `4 mm`), **Clearance** på `Top of stock + 15 mm`, **Retract** på `Top of stock + 5 mm` og **Coolant = Off**. De fundne gennemgående huller omfatter `1 mm` gennembrud forbi fuld diameter (plus `1.803 mm` til borspidsen på `118°`) under råemnet på `12 mm`: den udskrevne borebund er `-14.803 mm` i `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` for det første hul). Kontrollér denne dybde, før du kører boret.
2. **`2D Pocket1` (2D tab > Pocket).** Vælg bundfladen i den centrale fordybning på `50 × 30 × 4 mm` med `EM-0600-4FL`. Brug strategien `Waterline`, indkørslen **Entry = Helix** (skruelinjeradius `1.2 mm`), sideværts fremrykning `3 mm`, fremrykdybde `2 mm`, tilspænding ved indstikning `400 mm/min` og **Coolant = Off**.
3. **`2D Contour1` (2D tab > Contour — til sidst, med holdetappe).** Vælg de ydre kantkæder i bunden af `router-part` med den samme flade skaftfræser `EM-0600-4FL`, så `Drill` -> `Pocket` -> `Contour` kun kræver ét manuelt værktøjsskift (`T1 M6` -> `T2 M6`):
   - Behold **Side = Outside** og fræserkorrekturen **In computer** (`G40`).
   - Indstil **Top** til `Top of stock (0 mm)`, **Bottom** til `Bottom of stock (0 mm)` og **Stepdown** til `4 mm` (tre dybdegennemløb: `-4`, `-8`, `-12 mm`).
   - Indstil holdetappene på fanen **Passes**: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. I det sidste gennemløb i fuld dybde går fræseren hen over fire holdetappe på `8 mm` langs omkredsen, så det færdige beslag bliver siddende fast på pladen i stedet for at rive sig løs og ind i fræseren.

## Simulér, kontrollér sikkerhedsafstande og postprocessér til `.nc`

Klik på **Simulate**, spol gennem `Drill1` -> `2D Pocket1` -> `2D Contour1`, og kontrollér **Deviate**:

- Kontrollér, at der er `0` utilsigtede indskæringer, og bekræft, at de fire holdetappe langs omkredsen stadig hænger sammen med pladens ydre spildmateriale.
- Små indvendige hjørneafrundinger på `3 mm` forbliver uskårne i skarpe lommehjørner på `90°` (overskydende materiale efterladt af en rund skaftfræser på `6 mm`, ikke en utilsigtet indskæring).
- Kontrollér sikkerhedsafstanden for både konturen (`-12 mm` Z i `G54`) og borets gennembrud (`-14.803 mm` Z: `1 mm` forbi fuld diameter plus `1.803 mm` til borspidsen under råemnet på `12 mm`). Bekræft, at offerpladen tillader denne indtrængning, og at alle skruer og andre fastgørelseselementer går fri af banerne for bor og kontur i hele deres skæredybde.

Klik på **Post** (med **grblHAL** valgt) for at skrive `first-router-part.nc`. Et gyldigt program begynder med det metriske programhoved fra `grblhal.cps`, løfter med `G53 G0 Z0` før hvert `T<n> M6`, kører `G54`, `G73` universal-dybdeboring for `Drill1`, indkørsel ad en skruelinje for `2D Pocket1` og gennemløb langs omkredsen med holdetappe for `2D Contour1` og slutter rent med `G53 G0 Z0` / `M30` (og udskriver ingen linjer med `G43`, `G49` eller `%`):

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

## Almindelige afvisninger for routere

Flere sikkerhedsspærrer beskytter routeropgaver, før der skrives en `.nc`-fil (se [Postprocessering og verificering](@/guide/check-and-post/posting.md) og [Oversigt over afvisninger](@/guide/reference/refusals.md)):

- **Fræserkorrektur med `G41` / `G42`:** `grblhal.cps` afviser korrektur af typen Control (i styringen) eller Wear (slid) og nævner den ved navn (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Lad **In computer** være valgt.
- **Stiv gevindskæring (`G84`):** `grblhal.cps` afviser gevindskæringscyklusser med `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Manglende højder for sikkerhedsafstand eller tilbagekørsel / `AfterOperation::Home`:** `grblhal.cps` afviser en operation uden angivet plan for sikkerhedsafstand eller tilbagekørsel og afviser en `Home`-handling efter en operation.
- **Grænser for spindelomdrejningstal:** RPM-værdier over `24000` (eller negative/ikke-endelige værdier) afvises i forhold til spindelområdet på `Sienci AltMill 4x4`.
- **Probning på grblHAL:** probeoperationer afvises af `grblhal.cps`.
- **Skaftets rækkevidde og kollisioner med bord/emneholder:** dybe udskæringer, der overskrider den brugbare `flute_len` med et større skaft, eller værktøjsbaner, der kolliderer med emneholdere eller Z-grænser, består ikke verificeringen og spærrer for postprocessering.

## Værkstedsroutere med RichAuto DSP A11

CamCraft leveres med den dedikerede postprocessor `richauto.cps` til **RichAuto DSP A11**. Den skriver metriske `.mmg`-filer. Maskinprofilerne for Laguna og Grizzly leveres endnu ikke; konfigurér og kontrollér en maskinfil til din router. Ovenstående grblHAL-program er ikke et RichAuto-program.

RichAuto-postprocessoren bruger som standard ét værktøj pr. program. Et manuelt skift i et program kræver postindstillingen `ReadT`, et håndbetjeningspanel indstillet til Read T og en maskinfil, der angiver manuelle værktøjsskift. Følg denne fremgangsmåde til klargøring af styringen fra de offentlige OEM-betjeningsmanualer til RichAuto DSP A11:

- **Formatering af USB-stik (`FAT16` / `FAT32`) og `8.3`-filnavne:** Formatér USB-flashdrevet som **`FAT32`** (eller `FAT16`; drev på `2–8 GB` er typisk mest pålidelige — undgå exFAT og NTFS), og navngiv alle filer med strenge **`8.3`**-filnavne med store ASCII-bogstaver uden mellemrum (for eksempel `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Kopiér programmer, der er større end nogle få hundrede kilobyte, fra `U-Disk` til den interne DSP-hukommelse (`512 MB`), før du trykker på start, så USB-afbrydelser ikke kan stoppe bevægelsen midt i et snit.
- **Kontrollér `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Indstil **`AbsCntr = Off`**, så inkrementelle buecentre (`I`/`J`, svarende til `G91.1`) bruges, i stedet for at `I`/`J` fortolkes som absolutte centerkoordinater, hvilket forvansker små buer til store, vidt udsvingende cirkler.
  - Kontrollér `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` og `Ign G40` i forhold til din routers ledningsføring, før du skærer i råemnet.
- **Kalibrér din Z-tasteklods (`C.A.D Thickness`):** Mål højden på tasteklodsen af aluminium eller messing i millimeter med en skydelære, og gem præcis dette tal i **`MENU -> Machine Setup -> C.A.D Thickness`**. Jog X og Y til pladens forreste venstre hjørne (`G54` `(0, 0)`), og tryk på **`XY→0`** for at indstille emnets referencepunkt i X/Y. **`ORIGIN/OK`** vender tilbage til det eksisterende referencepunkt for emnet; den indstiller ikke referencepunktet. Se [RichAuto A11 OEM-manualen, afsnit 2.3 og 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Læg klodsen fladt på pladens overflade under fræseren (sæt jordklemmen på, hvis det kræves), og tryk på **`ON/OFF + MENU`** for at nulstille Z automatisk (eller tast af med en papirstrimmel, og nulstil Z manuelt).
- **Brug én `.mmg`-fil pr. værktøj med postprocessorens standardindstillinger.** Undertryk det andet værktøjs operationer i CamCraft, vælg RichAuto DSP A11-postprocessoren, og postprocessér én fil **med ét værktøj** for hver fræser eller hvert bor: `DRILL1.MMG` til `DR-0600`, derefter `MILL1.MMG` til `EM-0600-4FL`. Kontrollér programmet og håndbetjeningspanelets indstillinger for det tilsigtede referencepunkt for emnet og sikkerhedsafstanden før et **luftsnit** over emnet. Betingelserne for et manuelt skift i ét program er angivet ovenfor.

## Tjekliste for skærmbilleder

Optagelse af brugerfladen uden skærm (headless) er tilgængelig. Følgende billeder til vejledningen mangler stadig at blive optaget og kontrolleret:

- Råemneboks (`200 × 160 × 12 mm`), beslagmodel og `G54`-referencepunktet forrest til venstre
- `2D Pocket1`: rampe ad en skruelinje og koncentriske waterline-gennemløb inde i den centrale fordybning
- `2D Contour1`-banen langs omkredsen med de fire holdetappe på `8 mm` i det sidste gennemløb
- `Simulate` + `Deviate`: visning af materialefjernelsen for det færdige beslag med holdetappe

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
