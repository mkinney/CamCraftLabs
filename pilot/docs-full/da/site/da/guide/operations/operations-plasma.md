+++
title = "Plasmaskæring"
description = "Operationen Plasma Profile: snitfuge, snitretning, til- og frakørsler, små huller, det plasmabord og den postprocessor, den kræver, og de afvisninger, du med størst sandsynlighed møder."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side er referencen for **Plasma Profile** og **Center Punch** i gruppen **Plasma** på båndet [operationer](@/guide/operations/_index.md). Om selve fanerne, og hvad et klik vælger, se den side; om hvad en afvisning generelt betyder, se [Sådan læser du en afvisning](@/guide/reference/refusals.md).

Længder er i mm (tommer i et tommedokument), tilspændinger i mm/min (in/min).

Blå viser operationens bevægelse; stiplet orange viser tilkørsel og tilbagekørsel; grå viser emnet. Disse skematiske figurer er ikke genererede NC-baner og har intet målestoksforhold.

## Maskinen, værktøjet og postprocessoren

**Et plasmabord.** Plasma Profile kræver en opspænding, hvis maskine er et plasmabord, f.eks. det indbyggede **Tormach 1300PL**; en fræsemaskine, en drejebænk eller en drejefræsemaskine (drevne værktøjer) afvises ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first" (en Plasma Profile-operation er plasmaskærearbejde; opspændingens maskine er en anden - montér først et plasmabord)). Et plasmabord tager til gengæld ingen anden slags ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)" (opspændingens maskine er et plasmabord, som kun udfører snit i plasmaoperationer (en Plasma Profile))).

**En brænder.** Værktøjet er en plasmabrænder, og dens diameter er snitfugens bredde. Alt andet afvises ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width" (en plasmaprofil monterer en plasmabrænder og ikke andet værktøj - dens diameter er snitfugens bredde)); en brænder angiver intet omdrejningstal ("a plasma torch turns no spindle - its rpm must be 0 ..." (en plasmabrænder drejer ingen spindel - dens omdrejningstal skal være nul)).

**En plasmapostprocessor.** Postprocessoren **Tormach PathPilot Plasma** betjener plasmaborde og kun dem. Maskinkontrollen vurderer X/Y-vandring og tilspænding i forhold til bordet og afviser et spindelord, en vippet eller drejet bevægelse eller flere værktøjer, end bordet har. Z er brænderløfteren: styringen indstiller hulslånings- og snithøjden, så skæredybde og Z-vandring vurderes ikke, og 3D-simuleringen af materialet køres ikke for en brænder. Det gennemgående snit vurderes i stedet efter plasmareglerne ved postprocessorens kontrol (nedenfor).

## Plasma Profile

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Set fra oven: brænderens bevægelse fra et hulslåningspunkt langs tilkørslen og pladens ydre profil.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile bruger et startpunkt og et udkørselspunkt. Hulslåningen ligger ved den tilkørsel, der ender i startpunktet. Frakørslen og slukningen af brænderen ligger ved udkørselspunktet. Et valg, som en plasmaregel ikke kan overholde, afvises med en meddelelse, der nævner det.

<a id="stored-torch-recipes"></a>

### Gemte brænderopskrifter

En plasmabrænder kan gemme opskrifter med skæredata efter materiale og nøjagtig pladetykkelse. Hver opskrift angiver sin snittilspænding og snitfuge. Den kan også indeholde snit-, hulslånings- og overførselshøjder, forsinkelse ved hulslåning, procentsats og dvæletid for spring over smeltebadet (puddle jump), strømstyrke, lysbuespænding, hulslåningskapacitet og en markering for kantstart. Tomme valgfrie værdier betyder, at styringens egen tabel gælder; der leveres eller udledes ingen værdier fra skæretabeller.

Opskrifter indlæses via et projekt, et værktøjsbibliotek eller en MCP-værktøjsdefinition. Værktøjseditoren bevarer dem, men har endnu ingen opskriftseditor. **Gemte opskrifter indstiller endnu ikke operationsparametre, værktøjsbaner eller postprocesseret output.** Indstil fortsat operationen eller styringens tabel udtrykkeligt.

En fejlbehæftet opskrift afvises med en meddelelse, der nævner værktøjet. Tykkelse, snitfuge og tilspænding skal være positive. Dubletter med samme materiale og tykkelse afvises. En plade, der er tykkere end den angivne hulslåningskapacitet, kræver kantstart. Materialet alene vælger aldrig en tykkelsesopskrift, og der bruges ingen nærmeste tykkelse.

### Operationsindstillinger

**Anvendelse:** udskæring af maskindele af flad plade: ét gennemgående snit pr. kontur med snitfugen forskudt til spildsiden, bueformede til- og frakørsler, huller før det omrids, der frigør maskindelen, og et langsommere snit med hulslåning i midten til små huller.

**Valg:** de lukkede konturer og åbne strækninger, der skal skæres, på fanen Geometry. Uden valg skæres modellens gennemgående silhuet. En lukket kontur skæres med snitfugen på spildsiden; en åben strækning skæres på sin midterlinje uden snitfugeside og uden til- og frakørsler.

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Snitfugebredde | Brænder: brænderens diameter |
| Geometry | Korrektur | I computeren (forskudt bane); eller i styringen (G41/G42) |
| Geometry | Retning | Yderkontur CW, huller CCW; eller omvendt: yderkontur CCW, huller CW |
| Højder | Sikkerhedsafstand (brænder slukket) | 25 over materialets overside |
| Højder | Pladens overside / pladens underside | modellens top / modellens bund |
| Højder | Hulslåningshøjde / snithøjde | Styringen (tom) |
| Gennemløb | Lille hul under | 32 |
| Gennemløb | Tilspænding ved små huller | 65 % |
| Gennemløb | Overbrænding | 0 |
| Gennemløb | Hold med holdetapper | fra |
| Tilkørsel / frakørsel | Tilkørselslængde / Frakørselslængde | 5 / 3 |
| Tilspændinger | Snittilspænding / forsinkelse ved hulslåning | AutoFS (tom: styringens materialetabel) |

**Snitfuge.** Banen er brænderens centrum: hver bevægelse med tændt brænder ligger en halv snitfuge fra maskindelen på spildsiden. **In control** udskriver maskindelens omrids med G41/G42 og lader styringen forskyde det; det kræver lige til- og frakørsler, der er mindst så lange som snitfugens radius.

**Retning.** Som standard køres ydre konturer med uret og huller mod uret, så lysbuens vinkelrette kant havner på maskindelen og den skrå kant på spildet. **Reversed** bytter om på begge, og banen angiver det.

**Til- og frakørsler.** Buer på spildsiden. En til- eller frakørsel, der ikke har plads ved siden af maskindelen, afkortes, og banen angiver det ("lead-in shortened to ... mm - the stated ... mm found no room beside the part" (tilkørslen er afkortet til ... mm - der var ikke plads ved siden af maskindelen til de angivne ... mm)). Pladsen afprøves langs hele til- eller frakørslen, korde for korde, så en tynd nabomaskindel mellem to punkter på den aldrig krydses: til- eller frakørslen afkortes eller afvises med en meddelelse, der nævner den, når ingen længde passer. Den samme prøve gælder for til- og frakørsler ved vandskæring og laser, tilkørslen i små huller og hulslåningslinjen.

**Små huller.** Et hul, der på tværs er under **Small hole below** eller under 1.5x pladetykkelsen, får tilkørslen fra nær sin midte, har ingen frakørsel (**Overburn** fortsætter i stedet forbi startpunktet) og skæres med **Small hole feed** af snittilspændingen.

**Holdetapper.** **Hold with tabs** efterlader uskårne mellemrum på **Tab width**, som holder en maskindel fast i pladen, så den ikke kan vippe op i brænderen. **Automatic tabs** lægger et antal holdetapper, eller en holdetap for hver indbyrdes afstand, jævnt rundt om hver ydre kontur, fri af skarpe hjørner. Med en indbyrdes afstand er intet snit mellem to holdetapper længere end denne afstand: hvis en holdetap er nødt til at blive flyttet væk fra et hjørne, tilføjer CamCraft én holdetap mere. En position for en holdetap hører til den kontur, der ligger nærmest dens X, Y. En konturtilsidesættelse giver den kontur, der ligger nærmest dens punkt, sine egne automatiske holdetapper eller slet ingen. En kontur med holdetapper skæres i strækninger: brænderen slukkes ved hver holdetap og tændes igen efter den, med lige til- og frakørsler. En holdetap på et lille hul, eller på en kontur med et startpunkt eller udkørselspunkt, afvises med en meddelelse, der nævner den. Hver strækning får til- og frakørselslængderne fra sin kontur, inklusive tilsidesættelsen af til- og frakørsler; en type til- eller frakørsel, der ville løbe hen over holdetappen, lægges vinkelret på snittet. Med kantstart starter hver strækning for sig uden for pladens kant, og en strækning, som ingen lige bane fra pladens kant kan nå, afvises med en meddelelse, der nævner den.

**Undertrykkelse af en enkelt automatisk holdetap.** Rækkerne for holdetapper på fanen Passes viser **Suppress an automatic tab**, når en kontur har automatiske holdetapper. Angiv et punkt: den automatiske holdetap, hvis mellemrum har sin midte nærmest dette punkt, inden for holdetappens bredde plus snitfugens radius, udelades, og de andre holdetapper bliver på deres pladser. **Remove suppressed tab** fjerner punktet igen. Et punkt, der ikke udpeger nogen automatisk holdetap, to punkter, der udpeger den samme holdetap, et punkt, der ikke er endeligt, og en undertrykkelse på en operation uden automatiske holdetapper afvises med en meddelelse, der nævner dem. MCP `edit_operation` indstiller listen med `{"tabs": {"suppress": [[x, y]]}}` og rydder den med en tom liste.

**Flytning af de automatiske holdetapper.** **Automatic tabs start offset** (fanen Passes, vises, når en kontur har automatiske holdetapper) flytter den første automatiske holdetap på hver kontur denne afstand langs konturens snit, mod uret, fra midten af konturens længste kant. De andre holdetapper følger med samme deling, og antallet ændres ikke. Forskydningen fortsætter rundt om konturen, og hver holdetap flyttes stadig væk fra et skarpt hjørne eller en manuel holdetap som før. 0 (standard) lægger holdetapperne, hvor de altid har ligget. En værdi, der ikke er et tal, en negativ værdi, en værdi over 100000 mm og en forskydning uden automatiske holdetapper afvises med en meddelelse, der nævner det. MCP `edit_operation` indstiller den med `{"tabs": {"start_offset": 10}}`.

**Hjørnesløjfer og overskæring.** Hvert udvendigt hjørne, hvor snittet drejer en angivet vinkel eller mere, kan få en sløjfe i affaldsmaterialet, som en trekant eller som en bue: snittet fortsætter lige ud forbi hjørnet, vender i affaldsmaterialet og kommer tilbage ind på den næste kant, så brænderen ikke sagtner farten og holder pause på maskindelen ved hjørnet. **Overcut** skærer hver lukket kontur videre forbi dens startpunkt; frakørslen udgår fra enden af overskæringen. Begge indstilles via MCP (`corner_loops` med `min_angle`, `size` og `shape`, og `overcut` i mm); fanen Passes viser dem ikke. Hver sløjfe testes mod maskindelen og dens naboer, forstørret med snitfugens radius. En sløjfe, der ikke er plads til, forkortes (fire forsøg i alt, den angivne størrelse først), og banenoterne oplyser det; hvis intet forsøg passer, afvises operationen, og meddelelsen nævner den ved navn. Banenoten angiver den største rækkevidde for de lagte sløjfer: kontrollér den mod pladekanten og spændejernene. Begge afvises med **In control**-korrektur. En kontur med holdetapper får ingen sløjfe og ingen overskæring, og et lille hul får ingen sløjfe (et lille hul beholder **Overburn**). Et udkørselspunkt for plasma skal ligge ved eller efter overskæringen.

**Baneregler og aktionspunkter.** Rækker på fanen Passes og fanen Lead in / Lead out viser og redigerer regler, der ændrer tilspændingen langs snittet. Hver regel er en række med en kontakt; dens rækker vises kun, mens den er slået til, og en tilspændingsfaktor vises som en procentdel af snittilspændingen.

- **Lock THC on small holes** fastholder brænderhøjdestyringen på små huller.
- **Corner rule:** i et hjørne under **Corner under angle** køres snittet med tilspændingen **Corner feed**, fra **Corner before** foran hjørnet til **Corner after** efter det, med en valgfri **Corner THC lock**. **Corner dwell** (slået fra som standard) stopper den tændte brænder ved hvert sådant hjørne i **Corner dwell time**, 0.001 til 60 s. Tormach PathPilot-postprocessoren til plasma skriver `G4 P<seconds>` dér; en postprocessor, der ikke kan skrive en dvæletid, afviser den og nævner den ved navn. En dvæletid i hjørnet kan ikke kombineres med hjørnesløjfer.
- **Cut end rule:** den sidste **Cut end distance** af et snit køres med tilspændingen **Cut end feed**, med en valgfri lås.
- **Lead-in rule** (fanen Lead in / Lead out): tilkørslen køres med **Lead-in feed**, med en valgfri lås.
- **Action points:** **Add action point** giver et punkt (X, Y), en længde, en tilspændingsfaktor, en THC-lås og et valgfrit signalnavn (A-Z, 0-9, `_`). Punktet virker på det stykke af snittet, der ligger nærmest dets position, over dets længde. Der gemmes højst 256 punkter; **Remove action point** sletter et.

Reglerne kræver computerens snitfugeforskydning, ikke G41/G42. Apply gemmer dem som én redigering, der kan fortrydes.

**Højder og tilspændinger.** Ét gennemgående snit ved pladens overside; der er ingen dybdetrin. Tomme højder, tom tilspænding og tom forsinkelse ved hulslåning overlades til styringen (AutoFS); en angivet værdi skal være positiv ("a stated feed must be positive - leave it blank for the controller's").

**Plasmareglerne.** Genereringen afviser enhver bevægelse med tændt brænder, hvor snitfugen ville nå maskindelen, og enhver kant, som snitfugen aldrig kan nå. Ved kontrollen før postprocessering fører snitrækkefølge og krydsende snit til afvisning; en krydsende snitfuge og en vipning giver en advarsel, nævnt på linjen:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused";
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf"; (kontur: brænderen kommer aldrig inden for en snitfuge fra maskindelens kant; en not, et hak eller en kilenot, der er smallere end snitfugen, springes over af forskydningen og skæres ikke; gør den bredere end snitfugen, eller brug en smallere snitfuge)
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed"; (snitrækkefølge: en kontur skæres efter den kontur, der omslutter den; et hul efter sin yderkontur (eller en ø efter sit hul) skærer i en maskindel, der allerede er skåret fri)
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut"; (krydsende snit: én konturs snit krydser en anden konturs; snitfugen går gennem en maskindel, der allerede er skåret)
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf". (krydsende snitfuge: en kontur kommer inden for en snitfuge fra en anden konturs snit; brænderhøjdestyringen kan dykke ned i den åbne snitfuge)

De to advarsler stopper ikke postprocesseringen. Verify opfører hver af dem som et fund af typen `plasma_kerf_crossing` eller `plasma_tip_up`, med `blocks_post: false`. Den samme tekst står i operationens advarsler. Læs dem, før du postprocesserer: et rent Verify-resultat betyder ikke, at der ikke er nogen plasmaadvarsler.

**Almindelige afvisninger:** "plasma profile: no contour to cut" (plasmaprofil: ingen kontur at skære); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (den valgte kontur krydser sig selv; en snitbane kan ikke krydse sin egen snitfuge); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (den valgte kontur har intet areal; der er ikke noget at skære rundt om); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (korrektur i styringen kræver en lige tilkørsel på mindst snitfugens radius; styringen opbygger forskydningen over den); "the clearance plane (...) must stand above the cut plane (...)" (planet for sikkerhedsafstand skal ligge over snitplanet); "plasma profile: the plate's bottom (...) stands above its top (...)" (pladens underside ligger over dens overside).

## Center Punch

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Set ovenfra: hovedet i centrum af hver lille cirkel, med ét mærke i hvert centrum og intet mærke i den store cirkel.](../../../operation-paths.svg#CenterPunch)

Center Punch mærker centrum af hvert hul, der er for lille til en ren hulslåning. Et bor følger senere mærket. Operationen tager ingen snit.

- **Geometry.** Udpeg cirklerne, eller brug modellen: hver lukket cirkel i modellens omrids er en kandidat. **Minimum diameter** og **Maximum diameter** danner et interval. En cirkel med en diameter i intervallet får ét mærke i sit centrum. Andre cirkler og andre konturer får intet mærke. Hvis ingen cirkel ligger i intervallet, afvises operationen, og meddelelsen nævner den ved navn.
- **Dwell.** Dvæletiden for hvert mærke, fra 0.001 s til 60 s.
- **Mark with.** **Torch** tænder brænderen i dvæletiden: postprocessoren skriver `M200`, `M209 P<dwell>`, `G15`, `G16` og `M205`, uden nogen skærende bevægelse. **Marking head** bruger maskinens andet hoved. Maskinfilen angiver dette hoved (se [Maskiner](../../check-and-post/machines/)). Postprocessoren sender brænderen til mærket minus hovedets forskydning og skriver hovedets tændkode, `G4 P<dwell>` og dets slukkode. Brænderen tændes ikke.

Placér Center Punch før snittene i dens opspænding. Programmet postprocesseres i træets rækkefølge. En Center Punch, der ligger efter en Plasma Profile, afvises ved kontrollen før postprocessering, og meddelelsen nævner den ved navn: snittet har skåret maskindelen fri, så et senere mærke er ikke sikkert.

Maskinkontrollen vurderer, hvor brænderen kører hen for hvert mærke, med hovedets forskydning medregnet. Et mærke, der bringer brænderen uden for X- eller Y-vandringen, afvises, og meddelelsen nævner det ved navn. Et mærkehoved, som maskinfilen ikke angiver, afvises også, og meddelelsen nævner det ved navn.

Opspændinger til vandskæring og laser har endnu ikke denne operation.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
