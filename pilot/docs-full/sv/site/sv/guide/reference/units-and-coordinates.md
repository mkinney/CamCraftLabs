+++
title = "Enheter och koordinater"
description = "Vilken enhet varje tal anges i och från vilket koordinatsystem varje koordinat mäts."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

De flesta misstag med enheter och koordinater beror på att man antar att två tal har samma enhet eller nollpunkt när de inte har det. Den här sidan anger, för varje slags tal i CamCraft, vilken enhet det mäts i och varifrån.

## Dokumentets enhet och programmets enhet

Inuti CamCraft är alla längder alltid i millimeter. **Dokumentenheten** (millimeter eller tum, som väljs med inställningen **Units** på sidan Setup > Stock) är bara en lins: den ändrar hur längder och matningar visas och skrivs in, och hur meddelanden återger dem. Ett värde som skrivs i tum omvandlas till millimeter när det matas in, och den lagrade geometrin och parametrarna ändras inte när du byter tillbaka linsen.

**Programmets enhet** är den som postprocessorn skriver, och den är dokumentets enhet: varje postprocessor får veta det valet, aldrig maskinfilens.

- De flesta postprocessorer skriver program i millimeter eller tum. Ställ in dokumentet på tum och generera programmet i tum.
- Postprocessorerna för Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM och Sodick LN2W skriver bara millimeter och avvisar ett dokument i tum med ett meddelande som namnger det.
- Valet av slutenhet på sidan **Post** ("Program's unit", "Inch (G20)", "mm (G21)") anger bara vilket enhetsord en postprocessor som stöder det skriver före programslutet, så att styrsystemet inte lämnas i den andra enheten. Standardvalet låter programmets egen enhet gälla.

Kontrollera enhetsordet och några koordinater i ditt första program innan du kör det.

<a id="imported-models"></a>

## Importerade modeller

- **STEP** anger sin längdenhet i filen. CamCraft läser den innan någon geometri byggs: millimeter, meter och andra SI-prefix, samt omräkningsbaserade enheter som tum, skalas till millimeter vid importen. Importsammanfattningen på statusraden namnger enheten, till exempel `length unit: in (stated by the file)`. En fil vars kontexter inte stämmer överens, eller vars enhet CamCraft inte kan omvandla, avvisas med ett meddelande som namnger den, i stället för att enheten gissas.
- **En STEP-fil som inte anger någon längdenhet** läses aldrig med en gissad enhet. Skrivbordsappen frågar efter den enhet som modellen ritades i: **Millimeters (mm)** eller **Inches (in)**. Därefter importerar den filen i den enheten, och sammanfattningen säger `stated at import`. **Cancel** importerar ingenting. Frågan kommer igen vid nästa import av den filen. Ett skript eller en MCP-klient anger enheten med `units` (`"mm"` eller `"in"`); utan den avvisas importen. En verktygshållare eller en fixtur från en sådan fil avvisas: exportera filen på nytt med dess enhet.
- **STL** och **OBJ** har ingen enhet. Läsarna tillämpar ingen skalning, så deras tal tas som de är, det vill säga som millimeter. En modell som exporterats i tum blir därför 25.4 gånger för liten.
- **DXF- och SVG-profiler** är 2D-ritningar som ligger på ovansidan av en uppställnings detaljämne (`import_dxf` och `import_svg` via MCP, `cam.importDxf` och `cam.importSvg` i skript). En DXF anger sin enhet i `$INSUNITS`. En SVG anger sin storlek i `width` och `height` för elementet `<svg>`: mm, cm, in, pt, pc eller px (96 px per tum), med `viewBox` för ritningsenheterna. En ritning som inte anger någotdera avvisas, med ett meddelande som namnger den, tills du anger enheten för en ritningsenhet (mm eller in); den gissas aldrig. Y-axeln i SVG pekar nedåt, så CamCraft vänder på den: ritningen ser ut som i Inkscape eller Illustrator. Cirkelbågar förblir bågar; Bézierkurvor och andra ellipser blir korta linjer inom 0.005 mm. Importen tillämpar grupptransformationer och använder etiketter eller ID för grupper på översta nivån som skisslager. Enhetssuffixet för en storlek som `10MM` läses utan hänsyn till stora och små bokstäver. För en SVG utan fysisk storlek, skicka med `units: "mm"` eller `units: "in"` i importalternativen. För en SVG med angiven storlek, utelämna `units`. Importen hoppar över text, bilder, urklippsbanor, masker och markörer och räknar dem i svaret. Konvertera text till banor i redigeraren innan du exporterar. Fyllning och linje läses inte: en form med linje importeras som sin mittlinje, inte som linjens kontur. För att skära konturen, konvertera linjen till en bana i redigeraren. En stilmall får bara innehålla regler för färg och text. En fil med en regel som döljer, flyttar eller ändrar storlek på en form, med ett animationselement eller med en referens till en DOCTYPE-entitet avvisas med ett meddelande som namnger den: importen skär aldrig en form som redigeraren visar i en annan storlek eller inte visar.
- **Kontrollera storleken efter varje import.** Sidan Stock redovisar modellernas storlek och utsträckning. Jämför ett mått som du känner till, till exempel en platta på 2 in som ska visa 50.8 mm (eller 2.0000 in med dokumentet i tum). Ett resultat som är fel med en faktor 25.4 betyder att filens enhet inte var den som antogs.
- **STEP-facettbudgeten** är det största antal trianglar som en STEP-import får skapa vid tessellering (fält på modellsidan; argumentet `facetBudget` till `cam.import` i skript). Det är en kvalitetsgräns, inte en enhet, men en för lågt satt budget ger en grov modell. Ett värde utanför det tillåtna intervallet avvisas med ett meddelande som namnger det, och budgeten sparas med modellen bara när den skiljer sig från standardvärdet.

## Verktyg, verktygsbibliotek, maskiner och verktygshållare

- En fil med ett **verktygsbibliotek** (`format: camcraft-tools`) har ett valfritt `units` på översta nivån. Läsarna godtar bara `mm` (eller inget `units`) och avvisar allt annat ("lengths are mm"). Alla tal i filen är i millimeter, oavsett dokumentenheten.
- En **maskinfil** (`.mch`) anger sin egen längdenhet i `kinematics.default.units.length`: `mm`, eller `inch` / `inches`. När den anger inch multiplicerar läsaren varje sträcka och varje sträcka per minut med 25.4 vid inläsningen, så rörelseområden, säker återdragning och liknande tal anges i filens enhet och används i millimeter. Maskinens egenskapsblad visar talen så som filen anger dem. `units.angle` är grader. En annan längdenhet än mm eller inch gör att filen avvisas.
- **Verktygshållare och fixturer** är gallernät, så de följer modellregeln: talen i gallernätet är millimeter om inte en STEP-fil deklarerar något annat. En STEP-fil som inte deklarerar någon enhet avvisas där. Längder som ges till verktygs- och MCP-kommandon är millimeter, inte dokumentets enhet.

## Referensramar och koordinater

1. **Modellens referensram.** Koordinaterna för den importerade geometrin (i millimeter, efter att STEP-enheten har tillämpats).
2. **Uppställningens referensram.** Varje uppställning kan hålla detaljen på olika sätt: dess detaljuppriktning är den stela transformationen från modellens referensram till uppställningen, för vilken yta som ligger mot bordet eller vilken kant som går längs X. Uppställningens detaljämne, WCS-koordinatsystem och fixturer placeras i den referensramen.
3. **WCS (arbetsstyckskoordinatsystem).** Varje uppställning äger exakt ett sådant koordinatsystem: ett origo och axlar. Valen som ställer in det (rollerna origo, X, Y, Z från geometriska element i vyporten, eller ankarrutnätet) köar alla samma kommando, som går att ångra. Höjder "from the work offset" (från nollpunktsförskjutningen) läser samma WCS.
4. **Ordet för nollpunktsförskjutning.** `G54` till `G59` är bara den etikett som postprocessorn skriver för uppställningens WCS-koordinatsystem. Att ändra den flyttar ingenting; den väljer inget lagrat origo. En uppställning utan etikett skriver `G54`. Ett program i en enda fil där två uppställningar postar samma ord med olika placeringar avvisas, eftersom styrsystemet har ett register per ord.
5. **Maskinens referensram.** Styrsystemets egna koordinater. Programmet är uttryckt i WCS-koordinatsystemet: postprocessorn subtraherar WCS-origo från världskoordinaterna, och styrsystemet adderar sitt lagrade `G54`-värde till koordinaterna igen vid körningen. Maskinens nollpunkt är den som du ställer in i styrsystemet genom att tuscha av.

Postprocessorn överför translation, och en nollpunktsförskjutning roterad kring Z i de postprocessorer och operationer som stöder det (inbakad i XY, eller med styrsystemets egen rotation). En lutad nollpunktsförskjutning avvisas, och meddelandet namnger den. En rotation kring Z avvisas också där den inte är verifierad, till exempel vid probning, EDM, svarvning, bearbetning med rotationsaxel, fleraxlig bearbetning och lutad 3+2-bearbetning; använd uppställningens detaljuppriktning där.

**Varför Z-nollpunkten är viktig.** Varje postat Z är relativt WCS-koordinatsystemets origo. Om origo ligger på detaljämnets ovansida postas ett djup på 5 mm som `Z-5`; om det ligger på bordet postas samma skär som ett positivt Z. Tuscha av styrsystemet på den plats där du lade WCS-origot, annars förskjuts programmet med skillnaden.

## Detaljämne

Detaljämnet är ett block, en cylinder eller en solid från modell som placeras i uppställningens referensram, precis som WCS-koordinatsystemet. WCS-origot är den nollpunkt som programmet skrivs utifrån, och detaljämnet är bara materialet; det ena definierar inte det andra. För ett block eller en cylinder som står vinkelrätt mot uppställningen behåller detaljämnet sin arbetsmån på varje sida när detaljen vrids, så ovansidan förblir ovansida. En andra uppställning kan i stället ta det material som den föregående uppställningen lämnar.

## Rotationsaxlar och svarvar

- Vinklar är grader överallt: i maskinfiler, i rotationsaxlars rörelseområden och i programord.
- En rotationsaxels `axis`-vektor anger dess riktning, och vektorns tecken anger rotationsriktningen: `[1, 0, 0]` betyder att ett positivt A vrider verktyget enligt högerhandsregeln kring +X i förhållande till detaljen. En maskin som vrider åt andra hållet anger `[-1, 0, 0]`, och Tormach-postprocessorn byter då tecken på sina A-ord.
- Svarvpostprocessorer (Fanuc Lathe, Tormach lathe) använder X som **diameter**: X-ordet är två gånger radien från spindelaxeln, i G18-planet (ZX).

## Vanliga misstag

- Ett schema eller skript som angav fel enhet för en hållaroffset för en agent skulle ha placerat verktygshållaren fel med en faktor 25.4: verktygs- och MCP-tal är millimeter, vad dokumentet än visar.
- En STL- eller OBJ-fil i tum som importeras utan storlekskontroll (25.4 gånger för liten).
- Att mäta Z-nollpunkten från fel plats, eller att märka en uppställning med `G55` när styrsystemets `G55` aldrig har tuschats av.
- Att läsa en maskinfils tal som millimeter när filen anger `inch`.
- Att läsa ett X-ord i en svarv som en radie.
- Att läsa ett tal i ett avvisningsmeddelande med fel enhet: kontrollera vilken enhet meddelandet anger.

Se även [Uppställningar](@/guide/set-up/setups.md) och [Postprocessning](@/guide/check-and-post/posting.md).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
