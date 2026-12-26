+++
title = "Enheter og koordinater"
description = "Hvilken enhet hvert tall er oppgitt i, og hvilket koordinatsystem hver koordinat måles fra."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

De fleste feil med enheter og koordinater skyldes at man antar at to tall har samme enhet eller nullpunkt når de ikke har det. Denne siden viser, for hver type tall i CamCraft, hva det måles i og hvor det måles fra.

## Dokumentenhet og programenhet

Inne i CamCraft er alle lengder i millimeter, alltid. **Dokumentenheten** (millimeter eller tommer, valgt med innstillingen **Units** på siden Setup > Stock) er bare en linse: den endrer hvordan lengder og matehastigheter vises og skrives inn, og hvordan meldinger oppgir dem. En verdi som skrives inn i tommer, regnes om til millimeter når den legges inn, og den lagrede geometrien og parameterne endres ikke når du bytter linsen tilbake.

**Programmets enhet** er den postprosessoren skriver, og den er dokumentets enhet: hver postprosessor får oppgitt dette valget, aldri valget fra maskinfilen.

- De fleste postprosessorer skriver programmer i millimeter eller tommer. Sett dokumentet til tommer og generer programmet i tommer.
- Postprosessorene for Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM og Sodick LN2W skriver bare millimeter, og avviser et dokument i tommer med en melding som oppgir navnet.
- Valget av sluttenhet på **Post**-siden ("Program's unit", "Inch (G20)", "mm (G21)") bestemmer bare hvilket enhetsord en postprosessor som støtter det, skriver før programslutt, slik at styringen ikke blir stående i den andre enheten. Standardvalget lar programmets egen enhet fortsatt gjelde.

Kontroller enhetsordet og noen få koordinater i det første programmet ditt før du kjører det.

<a id="imported-models"></a>

## Importerte modeller

- **STEP** angir lengdeenheten i filen. CamCraft leser den før noe geometri bygges: millimeter, meter og andre SI-prefikser, og omregningsbaserte enheter som tommer, skaleres til millimeter ved import. Importsammendraget på statuslinjen oppgir enheten, for eksempel `length unit: in (stated by the file)`. En fil der kontekstene ikke stemmer overens, eller som har en enhet CamCraft ikke kan regne om, avvises med en melding som oppgir navnet, i stedet for at enheten gjettes.
- **En STEP-fil som ikke angir noen lengdeenhet**, leses aldri med en gjettet enhet. Skrivebordsappen spør om enheten modellen ble tegnet i: **Millimeters (mm)** eller **Inches (in)**. Den importerer deretter filen i den enheten, og sammendraget viser `stated at import`. **Cancel** importerer ingenting. Spørsmålet kommer igjen ved neste import av den filen. Et skript eller en MCP-klient oppgir enheten med `units` (`"mm"` eller `"in"`); uten den avvises importen. En verktøyholder eller en fikstur fra en slik fil avvises: eksporter filen på nytt med enheten.
- **STL** og **OBJ** har ingen enhet. Leserne bruker ingen skalering, så tallene tas som de er, det vil si som millimeter. En modell som er eksportert i tommer, blir derfor 25.4 ganger for liten.
- **DXF- og SVG-profiler** er 2D-tegninger som ligger på toppflaten av emnet i en oppspenning (`import_dxf` og `import_svg` over MCP, `cam.importDxf` og `cam.importSvg` i skript). En DXF oppgir enheten sin i `$INSUNITS`. En SVG oppgir størrelsen sin i `width` og `height` i elementet `<svg>`: mm, cm, in, pt, pc eller px (96 px per tomme), med `viewBox` for tegningsenhetene. En tegning som ikke oppgir noen av delene, avvises med en melding som navngir den, inntil du oppgir enheten for én tegningsenhet (mm eller in); den blir aldri gjettet. Y-aksen i SVG peker nedover, så CamCraft speilvender den: tegningen ser ut slik den gjør i Inkscape eller Illustrator. Sirkelbuer forblir buer; Bezier-kurver og andre ellipser blir til korte linjer innenfor 0.005 mm. Importen bruker gruppetransformasjoner, og bruker etikettene eller ID-ene til grupper på øverste nivå som skisselag. Enhetssuffikset til en størrelse som `10MM` leses uten hensyn til store og små bokstaver. For en SVG uten fysisk størrelse angir du `units: "mm"` eller `units: "in"` i importalternativene. For en SVG med fysisk størrelse utelater du `units`. Importen hopper over tekst, bilder, klippebaner, masker og markører og teller dem i svaret. Konverter tekst til baner i redigeringsprogrammet før du eksporterer. Fyll og strek leses ikke: en form med strek importeres som senterlinjen sin, ikke som omrisset av streken. For å skjære omrisset konverterer du streken til en bane i redigeringsprogrammet. Et stilark kan bare inneholde regler for maling og tekst. En fil med en regel som skjuler, flytter eller endrer størrelsen på en form, med et animasjonselement eller med en referanse til en DOCTYPE-entitet, avvises med en melding som navngir dette: importen skjærer aldri en form som redigeringsprogrammet viser med en annen størrelse eller ikke viser.
- **Kontroller størrelsen etter hver import.** Stock-siden rapporterer størrelsen og utstrekningen til modellene. Sammenlign en dimensjon du kjenner, for eksempel en plate på 2 in som skal vise 50.8 mm (eller 2.0000 in med dokumentet i tommer). Et resultat som er feil med en faktor på 25.4, betyr at filens enhet ikke var den man antok.
- **Fasettbudsjettet for STEP** er det største antallet trekanter én STEP-import kan produsere under tesselleringen (et felt på modellsiden; argumentet `facetBudget` til `cam.import` i skript). Det er en kvalitetsgrense, ikke en enhet, men et for lavt budsjett gir en grov modell. En verdi utenfor det tillatte området avvises med en melding som navngir den, og budsjettet lagres sammen med modellen bare når det avviker fra standardverdien.

## Verktøy, verktøybibliotek, maskiner og holdere

- En **verktøybibliotek**-fil (`format: camcraft-tools`) har en valgfri `units` på øverste nivå. Leserne godtar bare `mm` (eller ingen `units`) og avviser alt annet ("lengths are mm" (lengder er i mm)). Alle tall i filen er millimeter, uansett hvilken enhet dokumentet har.
- En **maskinfil** (`.mch`) oppgir sin egen lengdeenhet i `kinematics.default.units.length`: `mm`, eller `inch` / `inches`. Når den sier tommer, multipliserer leseren alle avstander og avstander per minutt med 25.4 ved innlasting, slik at vandringer, sikker retur og lignende tall oppgis i filens enhet og brukes i millimeter. Egenskapsarket for maskinen viser tallene slik filen oppgir dem. `units.angle` er grader. En annen lengdeenhet enn mm eller tomme gjør at filen avvises.
- **Verktøyholdere og fiksturer** er gitternett, så de følger regelen for modeller: tallene i gitternettet er millimeter med mindre en STEP-fil oppgir noe annet. En STEP-fil som ikke oppgir noen enhet, avvises der. Lengder som gis til kommandoer for programvareverktøy og MCP, er millimeter, ikke enheten til dokumentet.

## Rammer og koordinater

1. **Modellramme.** Koordinatene til den importerte geometrien (i millimeter, etter at STEP-enheten er brukt).
2. **Oppspenningsramme.** Hver oppspenning kan holde delen på sin måte: delens innretting er den stive transformasjonen fra modellrammen til oppspenningen, altså hvilken flate som ligger mot bordet, eller hvilken kant som går langs X. Emnet, WCS og fiksturene til oppspenningen plasseres i denne rammen.
3. **WCS (arbeidskoordinatsystem).** Hver oppspenning eier nøyaktig ett: et origo og akser. Valgene som setter det (rollene origo, X, Y, Z fra elementer i visningsområdet, eller ankerrutenettet) legger alle den samme angrebare kommandoen i kø. Høyder "from the work offset" (fra nullpunktsforflytningen) leser det samme WCS.
4. **Ord for nullpunktsforflytning.** `G54` til `G59` er bare etiketten postprosessoren skriver for WCS i oppspenningen. Å endre den flytter ingenting; den velger ikke noe lagret origo. En oppspenning uten etikett skriver `G54`. Et program i én fil der to oppspenninger poster det samme ordet med ulike plasseringer, avvises, fordi styringen har ett register per ord.
5. **Maskinramme.** Styringens egne koordinater. Programmet er uttrykt i WCS: postprosessoren trekker WCS-origo fra verdenskoordinatene, og styringen legger til sin lagrede `G54`-verdi igjen under kjøring. Maskinens nullpunkt er det du setter i styringen ved å tangere.

Postprosessoren tar med translasjon, og en nullpunktsforflytning rotert om Z på de postprosessorene og operasjonene som støtter det (regnet inn i XY, eller med styringens egen rotasjon). En skråstilt nullpunktsforflytning avvises med en melding som navngir den. En rotasjon om Z avvises også der den ikke er verifisert, for eksempel ved probing, EDM, dreiing, arbeid med roteringsakse, flerakse og 3+2-bearbeiding med skråstilling; bruk der innrettingen av delen i oppspenningen.

**Hvorfor Z-null betyr noe.** Hver postede Z er relativ til WCS-origo. Hvis origo ligger på toppen av emnet, postes en dybde på 5 mm som `Z-5`; hvis det ligger på bordet, postes det samme snittet som en positiv Z. Tanger inn i styringen på det stedet der du plasserer WCS-origo, ellers blir programmet forskjøvet med differansen.

## Emne

Emnet er en boks, en sylinder eller et volumlegeme laget fra modellen, plassert i rammen til oppspenningen, på samme måte som WCS. WCS-origo er nullpunktet programmet skrives ut fra, og emnet er bare materialet; det ene definerer ikke det andre. For en boks eller sylinder som står rett i forhold til oppspenningen, beholdes emnets overmål på hver side når delen roteres, så toppen forblir toppen. En annen oppspenning kan i stedet ta over materialet som den forrige oppspenningen etterlater.

## Roteringsakser og dreiebenker

- Vinkler er i grader overalt: i maskinfiler, i vandringer for roteringsakser og i ord i programmet.
- Vektoren `axis` til en roteringsakse angir retningen, og fortegnet til vektoren angir dreieretningen: `[1, 0, 0]` betyr at en positiv A dreier verktøyet om +X etter høyrehåndsregelen, relativt til delen. En maskin som dreier motsatt vei, oppgir `[-1, 0, 0]`, og Tormach-postprosessoren snur da fortegnet på A-ordene sine.
- Postprosessorer for dreiebenk (Fanuc Lathe, Tormach lathe) bruker **diameter**-X: X-ordet er to ganger radien fra spindelaksen, i G18-planet (ZX).

## Vanlige feil

- Et skjema eller skript som oppgir feil enhet for en holderforskyvning til en agent, ville ha plassert holderen feil med en faktor på 25.4: tall som gis til programvareverktøy og MCP, er millimeter, uansett hva dokumentet viser.
- En STL eller OBJ i tommer importert uten kontroll av størrelsen (25.4 ganger for liten).
- Å måle Z-null fra feil sted, eller å merke en oppspenning `G55` mens `G55` i styringen aldri er blitt satt ved tangering.
- Å lese tallene i en maskinfil som millimeter når filen sier `inch`.
- Å lese X-ordet på en dreiebenk som en radius.
- Å lese et tall i en avvisning i feil enhet: kontroller enheten som meldingen oppgir.

Se også [Oppspenninger](@/guide/set-up/setups.md) og [Postprosessering](@/guide/check-and-post/posting.md).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
