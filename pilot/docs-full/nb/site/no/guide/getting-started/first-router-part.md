+++
title = "Din første del på en router"
description = "Programmer en del av platemateriale på Sienci AltMill 4x4 (grblHAL) og klargjør utdata for RichAuto DSP A11-verkstedroutere."
weight = 5
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne veiledningen går gjennom en CNC-routerjobb i platemateriale fra definisjon av emnet til en kontrollert `.nc`-fil med CamCrafts maskinprofil **Sienci AltMill 4x4** og den innebygde postprosessoren **grblHAL** (`assets/posts/grblhal.cps`), pluss verkstednotater for routere med håndholdt **RichAuto DSP A11**.

Tilhørende prosjekt i repositoriet: `examples/first-router-part.camproj` (`140 × 100 × 12 mm` braketplate sentrert på et `200 × 160 × 12 mm` plateemne). Du kan åpne det i appen med **Open**, eller kjøre det uten grensesnitt via [CLI-veiledningen](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Gjennomgang: fra en 2D-tegning til et routerprogram

Avsnittene nedenfor går i detalj gjennom delen i det tilhørende prosjektet. De samme trinnene gjelder generelt for enhver platedel som lages med snitt etter en 2D-tegning:

1. **Sett opp platen og maskinen.** Last inn routermaskinen din (for eksempel **Tormach 24R** eller **Sienci AltMill 4x4**), angi et **Box**-emne som samsvarer med tykkelsen og dimensjonene på platen din, på siden **Stock**, og importer 2D DXF-profilen din på toppen av emnet.
2. **Skjær ut konturen med holdetapper.** Legg til en **2D Contour**-operasjon på den ytre profilkjeden, velg en flat endefres (for eksempel `EM-0400-2FL`), og sett **Tab count**, **Tab width** og **Tab height** i fanen **Passes** slik at delen holdes fast i plata i den nederste passeringen. Holdetappene er på når `Tab count` er større enn `0`; det finnes ingen egen av/på-bryter. Klikk **Generate** og kontroller verktøybanen i visningsvinduet.
3. **Postprosesser og prøvekjør i luft.** Klikk **Post** for å skrive G-kodefilen til routerstyringen din. Kjør alltid en tørr prøvekjøring i luft over offerplata, uten kontakt med materialet, før du skjærer i materiale.

## Maskin, plateemne og G54 i hjørnet

1. **Velg routerprofil og postprosessor.** Åpne maskinvelgeren og velg **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, spindel `1200–24000 RPM`). Sett postprosessoren til **grblHAL** (`grblhal.cps`). Se [Maskiner](@/guide/check-and-post/machines.md) for hvordan CamCraft modellerer routere under maskintypen `mill`.
2. **Definer plateemnet (`Setup > Stock`).** Bruk et `Box`-emne på `200 × 160 × 12 mm` rundt modellen på `140 × 100 × 12 mm`. Da blir det en kant på `30 mm` til fastholding på alle fire sider, til klemmer langs omkretsen, messingskruer eller dobbeltsidig tape oppå MDF-offerplata.
3. **Modeller klemmene hvis de sitter nær et snitt.** CamCraft har ennå ingen egen generator for offerplate, vakuumbord eller klemmer for routere – modeller fysiske klemmer som fiksturer (se [Emneoppspenning](@/guide/set-up/workholding.md)), eller hold returhøyden trygt over hodene på festeelementene.
4. **Sett en nullpunktsforflytning i hjørnet (`G54`).** Plasser `G54` i **Setup > Origin** i det **øvre hjørnet foran til venstre** på plateemnet (`X = -100`, `Y = -80`, `Z = 12` i dokumentkoordinater). I postprosessert G-kode (`G54`) forblir alle X/Y-koordinater positive innenfor `0..200 mm × 0..160 mm`. Snittdybdene er negative i forhold til toppen av plata: konturen når `-12 mm`, og boret når `-14.803 mm` for gjennomboring (`1 mm` forbi full diameter pluss `1.803 mm` for borspissen på `118°` under emnet på `12 mm`). Dette samsvarer med en Z-berøringsplate i hjørnet eller en nullpunktskloss som ligger på plata. Se [Enheter og koordinater](@/guide/reference/units-and-coordinates.md) for mer om orienteringen av WCS.

## Verktøyvalg (flat endefres og bor)

Åpne **Setup > Tools** og legg til to katalogverktøy:

- **Flat endefres (`EM-0600-4FL`):** diameter `6 mm`, hjørneradius `0 mm`, skjærelengde `15 mm`, skaftdiameter `8 mm`, `9500 RPM`, mating `1800 mm/min`. Den flate enden skjærer lommebunnen og den utvendige profilen med samme verktøy. Sammenlign alltid brukbar skjærelengde med platetykkelsen før du freser profilen: her rekker skjærene på `15 mm` gjennom hele tykkelsen til plata på `12 mm` med margin, mens en plate på `18 mm` ville presse det bredere skaftet på `8 mm` mot uskåret emnevegg og utløse en avvisning på grunn av rekkevidde.
- **Bor (`DR-0600`):** `6 mm` spiralbor (skjærelengde `18 mm`, `7500 RPM`, mating `620 mm/min`) til de fire monteringshullene på `Ø6.2 mm` i hjørnene. Spiralboret lager de gjennomgående hullene før fresesnittene løsner delen.

På tørt tre, MDF eller kryssfiner setter du **Coolant = Off** i hver operasjon, slik at postprosessoren ikke slår på flomkjølevæsken (`M8`). Se [Verktøy](@/guide/set-up/tools.md) og [Oppspenninger](@/guide/set-up/setups.md).

## Snittrekkefølge og operasjoner

Ordne operasjonene innenfra og ut, slik at plata rundt fortsetter å holde delen stivt helt til det aller siste snittet (se [Operasjonsrekkefølge](@/guide/check-and-post/order-of-operations.md) og [2D-operasjoner](@/guide/operations/operations-2d.md)):

1. **`Drill1` (fanen Drill > Drill).** Klikk **Detect holes** på `router-part` for å fylle inn de fire gjennomgående hullene mens plata er helt intakt. La **Cycle** stå på `Auto` (`grblhal.cps` skriver `G73` trinnvis boring med sponbryting når det er satt et boretrinn på `4 mm`), sett **Clearance** til `Top of stock + 15 mm`, **Retract** til `Top of stock + 5 mm` og **Coolant = Off**. De registrerte gjennomgående hullene har `1 mm` gjennomboring forbi full diameter (pluss borspissen på `1.803 mm` for `118°`) under emnet på `12 mm`: den postprosesserte borebunnen er `-14.803 mm` i `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` for det første hullet). Kontroller denne dybden før du kjører boret.
2. **`2D Pocket1` (fanen 2D > Pocket).** Velg bunnflaten i den sentrale fordypningen på `50 × 30 × 4 mm` med `EM-0600-4FL`. Bruk strategien `Waterline`, **Entry = Helix** (radius på skruelinjen `1.2 mm`), sidesteg `3 mm`, kuttdybde `2 mm`, innstikksmating `400 mm/min` og **Coolant = Off**.
3. **`2D Contour1` (fanen 2D > Contour – sist, med holdetapper).** Velg de ytre kantkjedene i bunnen av `router-part` med den samme flate endefresen `EM-0600-4FL`, slik at `Drill` -> `Pocket` -> `Contour` bare krever ett manuelt verktøyskift (`T1 M6` -> `T2 M6`):
   - Behold **Side = Outside** og freserkorrigeringen **In computer** (`G40`).
   - Sett **Top** til `Top of stock (0 mm)`, **Bottom** til `Bottom of stock (0 mm)` og **Stepdown** til `4 mm` (tre dybdepasseringer: `-4`, `-8`, `-12 mm`).
   - Sett opp holdetappene i fanen **Passes**: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. I den siste passeringen i full dybde går fresen over fire holdetapper på `8 mm` langs omkretsen, slik at den ferdige braketten forblir festet til plata i stedet for å rive seg løs og havne i fresen.

## Simuler, kontroller sikkerhetsavstander og postprosesser til `.nc`

Klikk **Simulate**, bla gjennom `Drill1` -> `2D Pocket1` -> `2D Contour1` og kontroller **Deviate**:

- Kontroller at det er `0` uønskede innskjæringer, og bekreft at de fire holdetappene langs omkretsen fortsatt henger sammen med avfallet fra plata utenfor.
- Små innvendige hjørneavrundinger på `3 mm` blir stående uskåret i skarpe lommehjørner på `90°` (overskytende materiale som en rund endefres på `6 mm` etterlater, ikke en uønsket innskjæring).
- Kontroller sikkerhetsavstanden for både konturen (`-12 mm` Z i `G54`) og gjennomboringen (`-14.803 mm` Z: `1 mm` forbi full diameter pluss borspissen på `1.803 mm` under emnet på `12 mm`). Bekreft at offerplata tillater denne gjennomtrengningen, og at alle skruer og andre festeelementer går klar av bore- og konturbanene i hele snittdybden.

Klikk **Post** (med **grblHAL** valgt) for å skrive `first-router-part.nc`. Et gyldig program starter med det metriske filhodet fra `grblhal.cps`, løfter via `G53 G0 Z0` før hver `T<n> M6`, kjører `G54`, `G73` trinnvis boring for `Drill1`, innkjøring i skruelinje for `2D Pocket1`, passeringer langs omkretsen med holdetapper for `2D Contour1`, og avslutter ryddig med `G53 G0 Z0` / `M30` (og skriver ingen `G43`-, `G49`- eller `%`-linjer):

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

## Vanlige avvisninger for routere

Flere sikkerhetssperrer beskytter routerjobber før en `.nc`-fil skrives (se [Postprosessering og verifisering](@/guide/check-and-post/posting.md) og [Oversikt over avvisninger](@/guide/reference/refusals.md)):

- **`G41` / `G42` freserkorrigering:** `grblhal.cps` avviser korrigering av typen Control (i styringen) eller Wear (slitasje) og nevner den ved navn i meldingen (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). La **In computer** være valgt.
- **Stiv gjenging (`G84`):** `grblhal.cps` avviser gjengesykluser med `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Manglende sikkerhetshøyde eller returhøyde / `AfterOperation::Home`:** `grblhal.cps` avviser en operasjon uten angitt sikkerhetsplan eller returplan, og avviser en `Home`-handling etter en operasjon.
- **Grenser for spindelturtall:** RPM-verdier over `24000` (eller negative/ikke-endelige verdier) avvises mot spindelområdet til `Sienci AltMill 4x4`.
- **Probing med grblHAL:** probeoperasjoner avvises av `grblhal.cps`.
- **Skaftets rekkevidde og kollisjoner med bord / fiksturer:** dype utskjæringer som overskrider brukbar `flute_len` med et større skaft, eller verktøybaner som kolliderer med fiksturer eller Z-grenser, består ikke verifiseringen og blokkerer postprosesseringen.

## Verkstedroutere med RichAuto DSP A11

CamCraft leveres med den egne postprosessoren `richauto.cps` for **RichAuto DSP A11**. Den skriver metriske `.mmg`-filer. Maskinprofilene for Laguna og Grizzly følger ikke med ennå; konfigurer og kontroller en maskinfil for routeren din. grblHAL-programmet ovenfor er ikke et RichAuto-program.

RichAuto-postprosessoren bruker som standard ett verktøy per program. Et manuelt skift inne i et program krever postalternativet `ReadT`, en håndkontroll satt til Read T og en maskinfil som angir manuelle verktøyskift. Følg denne praksisen for klargjøring av styringen fra offentlige OEM-brukerhåndbøker for RichAuto DSP A11:

- **Formatering av USB-minnepinne (`FAT16` / `FAT32`) og `8.3`-filnavn:** Formater USB-minnepinnen som **`FAT32`** (eller `FAT16`; stasjoner på `2–8 GB` er vanligvis mest pålitelige – unngå exFAT og NTFS), og gi hver fil et navn som strengt følger **`8.3`**, med store ASCII-bokstaver og uten mellomrom (for eksempel `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Kopier programmer som er større enn noen hundre kilobyte fra `U-Disk` til det interne DSP-minnet (`512 MB`) før du trykker start, slik at brudd i USB-forbindelsen ikke kan stoppe bevegelsen midt i et snitt.
- **Kontroller `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Sett **`AbsCntr = Off`**, slik at inkrementelle buesentre (`I`/`J`, i samsvar med `G91.1`) brukes, i stedet for at `I`/`J` tolkes som absolutte senterkoordinater, noe som ødelegger små buer og gjør dem til store, sveipende sirkler.
  - Kontroller `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` og `Ign G40` mot kablingen på routeren din før du skjærer i emnet.
- **Kalibrer Z-måleklossen (`C.A.D Thickness`):** Mål høyden på måleklossen av aluminium eller messing i millimeter med skyvelære, og lagre nøyaktig dette tallet i **`MENU -> Machine Setup -> C.A.D Thickness`**. Jogg X og Y til hjørnet foran til venstre på plata (`G54` `(0, 0)`) og trykk **`XY→0`** for å sette arbeidsnullpunktet i X/Y. **`ORIGIN/OK`** går tilbake til det eksisterende arbeidsnullpunktet; den setter ikke nullpunktet. Se [OEM-håndboken for RichAuto A11, avsnitt 2.3 og 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Legg klossen flatt på overflaten av plata under fresen (fest jordklemmen hvis det kreves), og trykk **`ON/OFF + MENU`** for å nullstille Z automatisk (eller berør av med et papirblad og nullstill Z manuelt).
- **Bruk én `.mmg`-fil per verktøy med standard postinnstillinger.** Undertrykk operasjonene for det andre verktøyet i CamCraft, velg postprosessoren for RichAuto DSP A11 og postprosesser én fil med **bare ett verktøy** for hvert skjærende verktøy: `DRILL1.MMG` for `DR-0600`, deretter `MILL1.MMG` for `EM-0600-4FL`. Kontroller innstillingene i programmet og på håndkontrollen for tiltenkt arbeidsnullpunkt og sikkerhetshøyde før en **prøvekjøring i luft** over arbeidsstykket. Vilkårene for et manuelt skift inne i ett program er oppgitt ovenfor.

## Sjekkliste for skjermbilder

Opptak av brukergrensesnittet uten skjerm (headless) er tilgjengelig. Følgende bilder til veiledningen må fortsatt tas og kontrolleres:

- Emneboksen (`200 × 160 × 12 mm`), brakettmodellen og `G54`-origo foran til venstre
- Rampen i skruelinje og de konsentriske waterline-passeringene i `2D Pocket1` inne i den sentrale fordypningen
- Banen langs omkretsen i `2D Contour1` som viser de fire holdetappene på `8 mm` i den siste passeringen
- Visning av materialfjerningen med `Simulate` + `Deviate` av den ferdige braketten med holdetapper

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
