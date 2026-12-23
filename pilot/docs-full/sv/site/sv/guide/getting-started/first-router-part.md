+++
title = "Din första routerdetalj"
description = "Programmera en detalj i skivmaterial på Sienci AltMill 4x4 (grblHAL) och förbered utdata för verkstadsroutrar med RichAuto DSP A11."
weight = 5
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här guiden går igenom ett CNC-routerjobb i skivmaterial, från uppställning av materialet till en kontrollerad `.nc`-fil, med CamCrafts maskinprofil **Sienci AltMill 4x4** och den inbyggda postprocessorn **grblHAL** (`assets/posts/grblhal.cps`), samt verkstadsanteckningar för routrar med handhållen **RichAuto DSP A11**.

Tillhörande projekt i kodförrådet: `examples/first-router-part.camproj` (`140 × 100 × 12 mm` fästplatta centrerad på `200 × 160 × 12 mm` material i skivform). Du kan öppna det i appen med **Open** eller köra det utan grafiskt gränssnitt enligt [CLI-guiden](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Genomgång: från en 2D-ritning till ett routerprogram

Avsnitten nedan går i detalj igenom detaljen i det tillhörande projektet. Samma steg gäller generellt för alla detaljer i skivmaterial som skärs ut efter en 2D-ritning:

1. **Ställ upp skivan och maskinen.** Läs in din routermaskin (till exempel **Tormach 24R** eller **Sienci AltMill 4x4**), ställ in ett material av typen **Box** som motsvarar skivans tjocklek och mått på sidan **Stock**, och importera din 2D-DXF-profil till materialets ovansida.
2. **Skär ut konturen med hållflikar.** Lägg till en **2D Contour**-operation på den yttre profilkedjan, välj en plan ändfräs (till exempel `EM-0400-2FL`) och ställ på fliken **Passes** in **Tab count**, **Tab width** och **Tab height**, så att detaljen hålls fast i skivan under det nedersta sticket. Hållflikarna är aktiva när `Tab count` är större än `0`; det finns inget separat reglage. Klicka på **Generate** och granska verktygsbanan i vyporten.
3. **Posta och kör ett tomskär.** Klicka på **Post** för att skriva G-kodfilen till routerns kontrollsystem. Kör alltid ett torrt tomskär ovanför offerskivan innan du skär i material.

## Maskin, skivmaterial och G54 i hörnet

1. **Välj routerprofil och postprocessor.** Öppna maskinväljaren och välj **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, spindel `1200–24000 RPM`). Ställ in postprocessorn på **grblHAL** (`grblhal.cps`). Se [Maskiner](@/guide/check-and-post/machines.md) för hur CamCraft modellerar routrar under maskintypen `mill`.
2. **Definiera skivämnet (`Setup > Stock`).** Använd ett detaljämne av typen `Box` på `200 × 160 × 12 mm` runt modellen på `140 × 100 × 12 mm`. Det ger en fastspänningskant på `30 mm` på alla fyra sidor för klämmor längs omkretsen, mässingsskruvar eller dubbelhäftande tejp ovanpå din offerskiva av MDF.
3. **Modellera klämmorna om de sitter nära ett skär.** CamCraft har ännu ingen särskild generator för offerskivor, vakuumbord eller klämmor för routrar – modellera fysiska klämmor som fixturer (se [Fastspänningsdon](@/guide/set-up/workholding.md)) eller håll återdragningshöjden säkert ovanför fästelementens huvuden.
4. **Ställ in en arbetsoffset i hörnet (`G54`).** Placera i **Setup > Origin** `G54` i **det främre vänstra övre hörnet** på skivämnet (`X = -100`, `Y = -80`, `Z = 12` i dokumentets koordinater). I den postade G-koden (`G54`) förblir varje X/Y-koordinat positiv inom `0..200 mm × 0..160 mm`. Skärdjupen är negativa i förhållande till skivans ovansida: konturen når `-12 mm` och borren når `-14.803 mm` för genombrott (`1 mm` förbi full diameter plus `1.803 mm` för borrspetsen på `118°` under detaljämnet på `12 mm`). Detta stämmer med en Z-mätplatta eller nollpunktspuck i hörnet som vilar på skivan. Se [Enheter och koordinater](@/guide/reference/units-and-coordinates.md) för mer om orientering av arbetsstyckskoordinatsystemet (WCS).

## Val av verktyg (plan ändfräs och borr)

Öppna **Setup > Tools** och lägg till två katalogverktyg:

- **Plan ändfräs (`EM-0600-4FL`):** diameter `6 mm`, hörnradie `0 mm`, skärlängd `15 mm`, skaftdiameter `8 mm`, `9500 RPM`, matning `1800 mm/min`. Den plana änden skär fickans botten och ytterprofilen med samma verktyg. Jämför alltid användbar skärlängd med skivans tjocklek före profilfräsning: här går skärlängden `15 mm` med marginal förbi skivan på `12 mm`, medan en skiva på `18 mm` skulle trycka det grövre skaftet på `8 mm` mot en oskuren vägg i detaljämnet och utlösa en vägran på grund av räckvidden.
- **Borr (`DR-0600`):** spiralborr `6 mm` (skärlängd `18 mm`, `7500 RPM`, matning `620 mm/min`) för de fyra monteringshålen på `Ø6.2 mm` i hörnen. Spiralborren gör de genomgående hålen innan fräsningen lossar detaljen.

På torrt trä, MDF eller plywood ställer du in **Coolant = Off** i varje operation, så att postprocessorn inte slår på flödande kylmedel (`M8`). Se [Verktyg](@/guide/set-up/tools.md) och [Uppställningar](@/guide/set-up/setups.md).

## Skärordning och operationer

Ordna operationerna inifrån och ut, så att den omgivande skivan fortsätter att hålla detaljen stadigt ända till det allra sista skäret (se [Operationernas ordning](@/guide/check-and-post/order-of-operations.md) och [2D-operationer](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill tab > Drill).** Klicka på **Detect holes** på `router-part` för att fylla i de fyra genomgående hålen medan skivan är helt intakt. Låt **Cycle** stå på `Auto` (`grblhal.cps` postar spånbrytande stickborrning `G73` när ett stickdjup på `4 mm` är inställt), **Clearance** på `Top of stock + 15 mm`, **Retract** på `Top of stock + 5 mm` och **Coolant = Off**. De identifierade genomgående hålen inkluderar `1 mm` genombrott förbi full diameter (plus borrspetsen på `1.803 mm` för `118°`) under detaljämnet på `12 mm`: den postade borrbottnen är `-14.803 mm` i `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` för det första hålet). Kontrollera detta djup innan du kör borren.
2. **`2D Pocket1` (2D tab > Pocket).** Välj bottenytan i den centrala fickan på `50 × 30 × 4 mm` med `EM-0600-4FL`. Använd strategin `Waterline`, **Entry = Helix** (skruvlinjens radie `1.2 mm`), sidosteg `3 mm`, skärdjup `2 mm`, nedmatning `400 mm/min` och **Coolant = Off**.
3. **`2D Contour1` (2D tab > Contour — sist, med hållflikar).** Välj de yttre nedre kantkedjorna på `router-part` med samma plana ändfräs `EM-0600-4FL`, så att `Drill` -> `Pocket` -> `Contour` bara kräver ett manuellt verktygsbyte (`T1 M6` -> `T2 M6`):
   - Behåll **Side = Outside** och fräskompensering **In computer** (`G40`).
   - Ställ in **Top** på `Top of stock (0 mm)`, **Bottom** på `Bottom of stock (0 mm)` och **Stepdown** på `4 mm` (tre djupstick: `-4`, `-8`, `-12 mm`).
   - Ställ in hållflikarna på fliken **Passes**: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Under det sista sticket på fullt djup går fräsen över fyra hållflikar på `8 mm` längs omkretsen, så att det färdiga fästet sitter kvar i skivan i stället för att slitas loss in i fräsen.

## Simulera, kontrollera säkerhetsavstånden och posta till `.nc`

Klicka på **Simulate**, spola igenom `Drill1` -> `2D Pocket1` -> `2D Contour1` och kontrollera **Deviate**:

- Kontrollera att det finns `0` överskärningar och bekräfta att de fyra hållflikarna längs omkretsen fortfarande sitter ihop med det yttre spillet av skivan.
- Små avrundningar på `3 mm` i innerhörnen förblir oskurna i skarpa fickhörn på `90°` (överskottsmaterial som lämnas av en rund ändfräs på `6 mm`, inte en överskärning).
- Kontrollera säkerhetsavståndet för både konturen (`-12 mm` Z i `G54`) och borrens genombrott (`-14.803 mm` Z: `1 mm` förbi full diameter plus borrspetsen på `1.803 mm` under detaljämnet på `12 mm`). Bekräfta att offerskivan tillåter denna inträngning och att alla skruvar och andra fästelement går fria från borrens och konturens banor genom hela deras skärdjup.

Klicka på **Post** (med **grblHAL** valt) för att skriva `first-router-part.nc`. Ett giltigt program börjar med det metriska programhuvudet från `grblhal.cps`, lyfter via `G53 G0 Z0` före varje `T<n> M6`, kör `G54`, stickborrning med `G73` för `Drill1`, spiralformad inkörning för `2D Pocket1`, omkretsstick med hållflikar för `2D Contour1` och avslutas korrekt med `G53 G0 Z0` / `M30` (och matar inte ut några rader med `G43`, `G49` eller `%`):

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

## Vanliga vägranden för routrar

Flera säkerhetsspärrar skyddar routerjobb innan en `.nc`-fil skrivs (se [Postning och verifiering](@/guide/check-and-post/posting.md) och [Referens för vägranden](@/guide/reference/refusals.md)):

- **`G41` / `G42` fräskompensering:** `grblhal.cps` vägrar kompensering i kontrollsystemet (Control) och slitagekompensering (Wear) och nämner den vid namn i meddelandet (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Behåll **In computer** valt.
- **Styv gängning (`G84`):** `grblhal.cps` vägrar gängcykler med `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Frigångshöjder eller återdragningshöjder saknas / `AfterOperation::Home`:** `grblhal.cps` vägrar en operation utan angivet frigångsplan eller återdragningsplan och vägrar en `Home`-åtgärd efter en operation.
- **Gränser för spindelvarvtal:** RPM-värden över `24000` (eller negativa/icke-ändliga värden) avvisas mot spindelområdet för `Sienci AltMill 4x4`.
- **Mätning med prob på grblHAL:** mätoperationer med prob vägras av `grblhal.cps`.
- **Skaftets räckvidd och kollisioner med bord eller fixtur:** djupa urtag som överskrider användbar `flute_len` med ett grövre skaft, eller verktygsbanor som kolliderar med fixturer eller Z-gränser, underkänns vid verifieringen och blockerar postningen.

## Verkstadsroutrar med RichAuto DSP A11

CamCraft levereras med den särskilda postprocessorn `richauto.cps` för **RichAuto DSP A11**. Den skriver metriska `.mmg`-filer. Maskinprofilerna för Laguna och Grizzly levereras inte ännu; konfigurera och kontrollera en maskinfil för din router. grblHAL-programmet ovan är inte ett RichAuto-program.

RichAuto-postprocessorn använder som standard ett verktyg per program. Ett manuellt byte inom ett program kräver postalternativet `ReadT`, en handenhet inställd på Read T och en maskinfil som anger manuella verktygsbyten. Följ dessa rutiner för förberedelse av kontrollsystemet från de offentliga OEM-bruksanvisningarna för RichAuto DSP A11:

- **Formatering av USB-minne (`FAT16` / `FAT32`) och `8.3`-filnamn:** Formatera USB-minnet som **`FAT32`** (eller `FAT16`; enheter på `2–8 GB` är oftast mest tillförlitliga – undvik exFAT och NTFS) och namnge varje fil strikt enligt **`8.3`** med versala ASCII-filnamn utan mellanslag (till exempel `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Kopiera program som är större än några hundra kilobyte från `U-Disk` till DSP:ns internminne (`512 MB`) innan du trycker på start, så att avbrott i USB-anslutningen inte kan stoppa rörelsen mitt i ett skär.
- **Verifiera `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Ställ in **`AbsCntr = Off`** så att inkrementella bågcentrum (`I`/`J`, i enlighet med `G91.1`) används, i stället för att `I`/`J` tolkas som absoluta centrumkoordinater, vilket förvränger små bågar till svepande cirklar.
  - Kontrollera `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` och `Ign G40` mot routerns kabeldragning innan du skär i detaljämnet.
- **Kalibrera din Z-mätpuck (`C.A.D Thickness`):** Mät höjden på mätpucken av aluminium eller mässing i millimeter med skjutmått och spara exakt det värdet i **`MENU -> Machine Setup -> C.A.D Thickness`**. Jogga X och Y till det främre vänstra hörnet på skivan (`G54` `(0, 0)`) och tryck på **`XY→0`** för att ställa in arbetsorigo i X/Y. **`ORIGIN/OK`** återgår till befintligt arbetsorigo; den ställer inte in origo. Se [OEM-manualen för RichAuto A11, avsnitt 2.3 och 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Lägg pucken plant på skivans yta under fräsen (anslut jordklämman om det krävs) och tryck på **`ON/OFF + MENU`** för att automatiskt nollställa Z (eller känn av med ett pappersblad och nollställ Z manuellt).
- **Använd en `.mmg`-fil per verktyg med postprocessorns standardinställningar.** Inaktivera det andra verktygets operationer i CamCraft, välj postprocessorn för RichAuto DSP A11 och posta en fil med **ett enda verktyg** för varje fräs eller borr: `DRILL1.MMG` för `DR-0600` och sedan `MILL1.MMG` för `EM-0600-4FL`. Kontrollera programmet och handenhetens inställningar för avsett arbetsorigo och säkerhetsavstånd före ett **tomskär** ovanför arbetsstycket. Villkoren för ett manuellt byte inom ett program anges ovan.

## Checklista för skärmbilder

Skärmdumpning av gränssnittet utan skärm (headless) är tillgänglig. Följande bilder till guiden återstår att ta och kontrollera:

- Detaljämnets box (`200 × 160 × 12 mm`), fästets modell och origo för `G54` längst fram till vänster
- Spiralformad ramp och koncentriska waterline-stick i `2D Pocket1` inuti den centrala försänkningen
- Omkretsbanan i `2D Contour1` som visar de fyra hållflikarna på `8 mm` under det sista sticket
- Vy över materialavverkningen i `Simulate` + `Deviate` för det färdiga fästet med hållflikar

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
