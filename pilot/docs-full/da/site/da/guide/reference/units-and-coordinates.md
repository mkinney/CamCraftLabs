+++
title = "Enheder og koordinater"
description = "Hvilken enhed hvert tal er i, og hvilket koordinatsystem hver koordinat måles fra."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

De fleste fejl med enheder og koordinater skyldes, at man antager, at to tal har samme enhed eller samme nulpunkt, når de ikke har det. Denne side angiver for hver slags tal i CamCraft, hvad det måles i og hvorfra.

## Dokumentenhed og programenhed

Inde i CamCraft er alle længder altid i millimeter. **Dokumentenheden** (millimeter eller tommer, valgt med indstillingen **Units** på siden Setup > Stock) er kun en linse: den ændrer, hvordan længder og tilspændinger vises og indtastes, og hvordan meddelelser angiver dem. En værdi, der indtastes i tommer, omregnes til millimeter, når den indtastes, og den gemte geometri og de gemte parametre ændres ikke, når du skifter linsen tilbage.

**Programmets enhed** er den, som postprocessoren skriver, og det er dokumentets enhed: hver postprocessor får det valg oplyst, aldrig maskinfilens.

- De fleste postprocessorer skriver programmer i millimeter eller tommer. Indstil dokumentet til tommer, og generér programmet i tommer.
- Postprocessorerne Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM og Sodick LN2W skriver kun millimeter og afviser et dokument i tommer, idet meddelelsen nævner det ved navn.
- Valget af slutenhed på siden **Post** ("Program's unit", "Inch (G20)", "mm (G21)") bestemmer kun, hvilket enhedsord en postprocessor, der understøtter det, skriver før programmets afslutning, så styringen ikke efterlades i den anden enhed. Standardindstillingen lader programmets egen enhed gælde.

Kontrollér enhedsordet og nogle få koordinater i dit første program, før du kører det.

<a id="imported-models"></a>

## Importerede modeller

- **STEP** angiver sin længdeenhed i filen. CamCraft læser den, før der bygges nogen geometri: millimeter, meter og andre SI-præfikser samt omregningsbaserede enheder såsom tommer skaleres til millimeter ved import. Importoversigten på statuslinjen nævner enheden, for eksempel `length unit: in (stated by the file)`. En fil, hvis kontekster er uenige, eller hvis enhed CamCraft ikke kan omregne, afvises, og meddelelsen nævner den ved navn, i stedet for at der gættes.
- **En STEP-fil, der ikke angiver nogen længdeenhed**, læses aldrig i en gættet enhed. Desktopappen spørger om den enhed, modellen blev tegnet i: **Millimeters (mm)** eller **Inches (in)**. Derefter importerer den filen i den enhed, og oversigten siger `stated at import`. **Cancel** importerer intet. Spørgsmålet kommer igen ved næste import af den fil. Et script eller en MCP-klient angiver enheden med `units` (`"mm"` eller `"in"`); uden den afvises importen. En værktøjsholder eller en emneholder fra en sådan fil afvises: eksportér filen igen med dens enhed.
- **STL** og **OBJ** indeholder ingen enhed. Indlæserne anvender ingen skalering, så deres tal tages, som de er, dvs. som millimeter. En model, der er eksporteret i tommer, ankommer derfor 25.4 gange for lille.
- **DXF- og SVG-profiler** er 2D-tegninger, der ligger på oversiden af råemnet i en opspænding (`import_dxf` og `import_svg` via MCP, `cam.importDxf` og `cam.importSvg` i scripts). En DXF angiver sin enhed i `$INSUNITS`. En SVG angiver sin størrelse i `width` og `height` på `<svg>`-elementet: mm, cm, in, pt, pc eller px (96 px pr. tomme), med `viewBox` for tegningsenhederne. En tegning, der ikke angiver nogen af delene, afvises (meddelelsen nævner den ved navn), indtil du angiver enheden for én tegningsenhed (mm eller in); den bliver aldrig gættet. Y-aksen i SVG peger nedad, så CamCraft vender den: tegningen ser ud, som den gør i Inkscape eller Illustrator. Cirkelbuer forbliver buer; Bezier-kurver og andre ellipser bliver til korte linjer inden for 0.005 mm. Importen anvender gruppetransformationer og bruger etiketter eller ID'er på grupper på øverste niveau som skitselag. Enhedsendelsen på en størrelse som `10MM` læses uden hensyn til store og små bogstaver. For en SVG uden fysisk størrelse skal du angive `units: "mm"` eller `units: "in"` i importindstillingerne. For en SVG med en størrelse skal du udelade `units`. Importen springer tekst, billeder, beskæringsstier, masker og markører over og tæller dem i svaret. Konvertér tekst til stier i editoren, før du eksporterer. Udfyldning og streg læses ikke: en form med en streg importeres som sin centerlinje, ikke som omridset af stregen. For at lave et snit langs omridset skal du konvertere stregen til en sti i editoren. Et typografiark må kun indeholde regler for farvelægning og tekst. En fil med en regel, der skjuler, flytter eller ændrer størrelsen på en form, med et animationselement eller med en reference til en DOCTYPE-entitet afvises (meddelelsen nævner den ved navn): importen skærer aldrig en form, som editoren viser i en anden størrelse eller ikke viser.
- **Kontrollér størrelsen efter hver import.** Stock-siden viser modellernes størrelse og udstrækning. Sammenlign et mål, du kender, for eksempel en plade på 2 in, som skal vise 50.8 mm (eller 2.0000 in med dokumentet i tommer). Et resultat, der afviger med en faktor 25.4, betyder, at filens enhed ikke var den, man havde antaget.
- **STEP-facetbudgettet** er det største antal trekanter, som én STEP-import må danne under tessellering (felt på modelsiden; argumentet `facetBudget` til `cam.import` i scripts). Det er en kvalitetsgrænse, ikke en enhed, men et budget, der er sat for lavt, giver en grov model. En værdi uden for det tilladte område afvises (meddelelsen nævner den ved navn), og budgettet gemmes kun sammen med modellen, når det afviger fra standardværdien.

## Værktøjer, værktøjsbiblioteker, maskiner og holdere

- En **værktøjsbiblioteksfil** (`format: camcraft-tools`) har en valgfri `units` på øverste niveau. Indlæserne accepterer kun `mm` (eller ingen `units`) og afviser alt andet ("lengths are mm"). Alle tal i filen er millimeter, uanset dokumentets enhed.
- En **maskinfil** (`.mch`) angiver sin egen længdeenhed i `kinematics.default.units.length`: `mm` eller `inch` / `inches`. Når den angiver tommer, ganger indlæseren alle afstande og alle værdier for afstand pr. minut med 25.4 ved indlæsningen, så vandringer, sikker tilbagekørsel og lignende tal angives i filens enhed og bruges i millimeter. Maskinens egenskabsark viser tallene, som filen angiver dem. `units.angle` er grader. En anden længdeenhed end mm eller tommer medfører, at filen afvises.
- **Værktøjsholdere og emneholdere** er gitre, så de følger reglen for modeller: tallene i gitteret er millimeter, medmindre en STEP-fil angiver noget andet. En STEP-fil, der ikke angiver nogen enhed, afvises dér. Længder, der gives til kommandoer i softwareværktøjer og MCP, er millimeter, ikke dokumentets enhed.

## Koordinatsystemer og koordinater

1. **Modellens koordinatsystem.** Koordinaterne for den importerede geometri (i millimeter, efter at STEP-enheden er anvendt).
2. **Opspændingens koordinatsystem.** Hver opspænding kan holde maskindelen på sin egen måde: dens emnejustering er den stive transformation fra modellens koordinatsystem til opspændingen, som bestemmer, hvilken flade der ligger på bordet, eller hvilken kant der løber langs X. Opspændingens råemne, WCS og emneholdere er placeret i dette koordinatsystem.
3. **WCS (emnekoordinatsystem).** Hver opspænding har præcis ét: et referencepunkt og akser. De valg, der fastlægger det (referencepunkt, X-, Y- og Z-roller fra features i visningsvinduet eller ankergitteret), sætter alle den samme kommando, der kan fortrydes, i kø. Højder "from the work offset" (fra nulpunktforskydningen) læser dette samme WCS.
4. **Ordet for nulpunktforskydning.** `G54` til `G59` er kun den betegnelse, som postprocessoren skriver for opspændingens WCS. At ændre den flytter ingenting; den vælger ikke noget gemt referencepunkt. En opspænding uden betegnelse skriver `G54`. Et program i én fil, hvor to opspændinger udskriver det samme ord med forskellige placeringer, afvises, fordi styringen kun har ét register pr. ord.
5. **Maskinens koordinatsystem.** Styringens egne koordinater. Programmet er udtrykt i WCS: postprocessoren trækker WCS-referencepunktet fra verdenskoordinaterne, og styringen lægger sin gemte `G54`-værdi til igen under kørslen. Maskinnulpunktet er det, du indstiller i styringen ved berøring.

Postprocessoren overfører parallelforskydning og en nulpunktforskydning, der er drejet om Z, på de postprocessorer og operationer, der understøtter det (indregnet i XY eller som styringens egen rotation). En skråtstillet nulpunktforskydning afvises (meddelelsen nævner den ved navn). En rotation om Z afvises også, hvor den ikke er verificeret, for eksempel ved tastning, EDM, drejebearbejdning, arbejde med drejeakse, fleraksebearbejdning og skråtstillet 3+2-bearbejdning; brug dér opspændingens justering af maskindelen.

**Hvorfor Z-nul er vigtigt.** Alle udskrevne Z-værdier er relative til WCS-referencepunktet. Hvis referencepunktet ligger på råemnets overside, udskrives en dybde på 5 mm som `Z-5`; hvis det ligger på bordet, udskrives det samme snit som en positiv Z. Indstil styringen ved berøring det sted, hvor du har placeret WCS-referencepunktet, ellers forskydes programmet med forskellen.

## Råemne

Råemnet er en kasse, en cylinder eller et massivt emne dannet ud fra modellen, placeret i opspændingens koordinatsystem ligesom WCS. WCS-referencepunktet er det nulpunkt, programmet skrives ud fra, og råemnet er kun materialet; det ene fastlægger ikke det andet. For en kasse eller cylinder, der står vinkelret i forhold til opspændingen, bevarer en drejning af maskindelen råemnets overmål på hver side, så oversiden forbliver overside. En anden opspænding kan i stedet overtage det materiale, som den foregående opspænding efterlader.

## Drejeakser og drejebænke

- Vinkler er grader overalt: i maskinfiler, drejeaksernes vandringer og programord.
- En drejeakses `axis`-vektor angiver dens retning, og vektorens fortegn angiver dens omløbsretning: `[1, 0, 0]` betyder, at en positiv A drejer værktøjet efter højrehåndsreglen om +X i forhold til maskindelen. En maskine, der drejer den modsatte vej, angiver `[-1, 0, 0]`, og Tormach-postprocessoren skifter fortegn på sine A-ord for den.
- Postprocessorer til drejebænke (Fanuc Lathe, Tormach lathe) bruger **diameter**-X: X-ordet er to gange radius fra spindelaksen, i G18-planet (ZX).

## Almindelige fejl

- Et skema eller script, der oplyste en agent om den forkerte enhed for en holders forskydning, ville have placeret holderen forkert med en faktor 25.4: tal til softwareværktøjer og MCP er millimeter, uanset hvad dokumentet viser.
- En STL eller OBJ i tommer importeret uden kontrol af størrelsen (25.4 gange for lille).
- At måle Z-nul fra det forkerte sted eller at betegne en opspænding `G55`, mens styringens `G55` aldrig er blevet indstillet ved berøring.
- At læse tallene i en maskinfil som millimeter, når filen angiver `inch`.
- At læse X-ordet på en drejebænk som en radius.
- At læse et tal i en afvisning i den forkerte enhed: kontrollér den enhed, som meddelelsen angiver.

Se også [Opspændinger](@/guide/set-up/setups.md) og [Postprocessering](@/guide/check-and-post/posting.md).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
