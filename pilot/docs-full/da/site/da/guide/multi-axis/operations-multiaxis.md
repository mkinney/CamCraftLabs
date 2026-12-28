+++
title = "Operationer til fleraksebearbejdning"
description = "Ét afsnit pr. type fleraksebearbejdning: hvad den er til, dens vigtigste indstillinger og standardværdier, hvad den vælger, kontrollen af rækkevidde og kollision og de afvisninger, du med størst sandsynlighed møder."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side er opslagsværket for typerne i gruppen **Multi-axis** på båndet [operationer](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough og Multi-Axis Deburr. Se den side om selve fanerne, og hvad et klik vælger; se [Sådan læser du en afvisning](@/guide/reference/refusals.md) om, hvad en afvisning generelt betyder.

Længder er i mm (tommer i et tommedokument), tilspændinger i mm/min (in/min), vinkler i grader. Standardværdierne nedenfor er dem, en nyoprettet operation starter med: tilspænding 1200, indstikningstilspænding 300, medløbsfræsning slået til, sikker højde 25 over råemnets top, top ved modellens top, bund ved modellens bund, skæredybde 5, sideværts fremrykning 3 og tolerance 0.05. En operation, hvis type er ændret, beholder de tal, den allerede havde; en typeændring fra en indekseret (3+2) operation fjerner dens vipning.

Blå viser operationens bevægelse; stiplet orange viser tilkørsel og tilbagekørsel; grå viser emnet. Disse skematiske figurer er ikke genererede NC-baner og har intet målestoksforhold.

## Fælles for alle typer fleraksebearbejdning

**Værktøjet.** Typerne til færdigbearbejdning og skrubning nedenfor bruger en kuglefræser. Rotary Parallel, Rotary Flow og Rotary Guided kan også bruge en flad skaftfræser eller en torusfræser, men et program med et af disse kan endnu ikke postprocesseres (se [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) og [Rotary Guided](#rotary-guided)). Multi-Axis Deburr bruger i stedet en affasningsfræser. Et forkert værktøj afvises, og meddelelsen nævner det ved navn.

**Stillingen: fremadvipning, sidevipning og maks. vipning.** Hver type har de samme tre vinkler på sin fane Gennemløb. Standardværdierne er 0 / 0 / 90, undtagen for Multi-Axis Deburr, hvis maks. vipning starter ved 30 grader:

| Indstilling | Hvad den gør |
|---|---|
| Værktøjets fremadvipningsvinkel | med fortegn, langs tilspændingsretningen: en positiv fremadvipning hælder værktøjet fremad i tilspændingsretningen, væk fra overfladens normal (væk fra den radiale retning for drejeaksetyperne). En negativ fremadvipning hælder det bagud, så det slæber efter i snittet: det er det, maskinarbejdere kalder lag |
| Sidevipningsvinkel | på tværs af tilspændingsretningen: en positiv værdi hælder spindelenden til højre for tilspændingsretningen set fra spindlen; en negativ værdi hælder den til venstre |
| Maks. vipning | den kegle, som spindlen må åbne sig i ud fra normalen; hvor overfladen kræver mere, lægges hældningen ind på keglens kant |

Projektfilen og MCP beholder det gemte navn `lag_deg` for sidevipningen, så ældre projekter og scripts beholder deres værdier. Multi-Axis Deburr er anderledes: dens fremadvipning og **Tool lag angle** hælder begge langs bevægelsen, og under kørslen er hældningen fremadvipningen minus lag ([Multi-Axis Deburr](#multi-axis-deburr)).

Kuglens centrum flytter sig ikke, når værktøjet hælder: stillingen afgør, hvilken vej spindlen peger, ikke hvor snittet rammer. Typerne med kugleværktøj verificerer deres snit mod modellen som en fejet kugle, inden for typens tolerance. Multi-Axis Deburr kontrollerer i stedet sin kegle, sit skaft og sin værktøjsholder.

**Noter fra grundplanen.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf og Multi-Axis Rough planlægger først snitpunkterne og stiller derefter værktøjet i dem. Banen med værktøjsstillinger beholder noterne fra den plan, forrest og i rækkefølge, så en note, f.eks. om en afvist prøve eller en uskåret stejl sideflade, vises på statuslinjen og på operationen og ikke går tabt, når værktøjet stilles.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour og Multi-Axis Rough; slået fra som standard). Hvor skaftet på det stillede værktøj ville røre emnet, vippes spindlen til den nærmeste frie vinkel inden for maks. vipningskeglen; positionerne flyttes aldrig. Hvor ingen vinkel i keglen går fri, stopper genereringen: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Når kontakten er slået fra, fanges et skaft, der rører, stadig af verifikationen ved spærren før postprocessering.

**Store stillingsskift sker fri af materialet.** Et stillingsskift på mere end 30 grader mellem bevægelser under sikkerhedsafstandens plan afvises ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (et så stort stillingsskift sker fri af materialet, aldrig i et snit)); forbindelsesbevægelserne laver i stedet en tilbagekørsel, et sving og en indstikning.

**Maskinen skal kunne nå stillingen.** En bevægelse med hældning kræver en maskine med vippende drejeakser. Maskinkontrollen afviser hver bevægelse, som den monterede maskine ikke kan indtage, og nævner den i meddelelsen: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". En maskine, hvis eneste drejeakse drejer omkring X (et bord til 4. akse), vurderes ud fra den ene akse: "<machine>'s only rotary, A about X, cannot reach that pose". Den indbyggede maskine **Tilt-head 5-axis** kan indtage stillingerne; den almindelige VMC kan ikke, så postprocessér fleraksebearbejdning med en maskine, der angiver sine drejeakser.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Eksempler**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Visning af waterline-gennemløb med en hældende værktøjsakse.](../../../operation-paths.svg#Contour5D)

**Til:** færdigbearbejdning af stejle vægge med waterline-ringe, hvor værktøjet hælder væk fra væggen. Vælg den frem for waterline i 3D Finish, når værktøjsholderen eller skaftet ville gnide mod en dyb væg i lodret stilling.

**Valg:** ingen; den lægger ringe om hele modellen.

Den kører kun på ydersiden af modellen. Hvor dens Z-bånd møder en indvendig væg, der er åben oppefra (et gennemgående vindue, et hul eller en lomme), ville den efterlade væggen ubearbejdet, så den afviser niveauet og nævner det i meddelelsen med Z og åbningens X Y: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Flyt båndet (Top Z og Bund Z) ud af åbningen, eller bearbejd den indvendige væg med en 2D Contour eller 2D Pocket. En åbning, som værktøjet ikke kan komme ned i oppefra (en lomme, der kun er åben nedefra), afvises ikke.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikker højde Z / Top Z / Bund Z | Top er den første rings plan, Bund det sidste niveaus |
| Højder | Hop under den sikre højde (tilbagekørsel Z) | fra |
| Gennemløb | Fremadvipning / sidevipning / maks. vipning | 0 / 0 / 90 |
| Gennemløb | Undgå kollisioner med skaftet | fra |
| Gennemløb | Kamhøjde | 0.05: niveauerne falder med 2 x sqrt(værktøjsradius x kamhøjde) |
| Tilspændinger | Tilspænding / indstikningstilspænding / medløbsfræsning | 1200 / 300 / til |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Visning af parallelle gennemløb på en overflade med en hældende værktøjsakse.](../../../operation-paths.svg#Parallel5D)

**Til:** raster-færdigbearbejdning af åbne, fladt til moderat skrånende områder med et hældende værktøj. Vælg den frem for parallel i 3D Finish, når en fremadvipningsvinkel holder kuglen væk fra dens døde centrum på nogenlunde flade områder.

**Valg:** ingen; den dækker hele modellen.

| Fane | Indstilling | Standard |
|---|---|---|
| Gennemløb | Sideværts fremrykning | Auto: ud fra kamhøjde og værktøj efter kamhøjdeloven, gange skråningens cosinus |
| Gennemløb | Fremadvipning / sidevipning / maks. vipning | 0 / 0 / 90 |
| Gennemløb | Undgå kollisioner med skaftet | fra |
| Gennemløb | Kamhøjde | 0.05 |
| Tilspændinger | Tilspænding / indstikningstilspænding / medløbsfræsning | 1200 / 300 / til |

En angivet sideværts fremrykning er afstanden på fladt terræn; på en skråning følger den terrænets cosinus.

5-Axis Parallel kan få et startpunkt og et udkørselspunkt. Snittet starter i det hjørne af rasteret, der er nærmest startpunktet. Det sidste gennemløb slutter i hjørnet nærmest udkørselspunktet. Et valg, der ikke ligger nær noget hjørne, afvises med en meddelelse, der nævner det.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Eksempler**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Visning af gennemløb på en krum overflade, der følger overfladens retning.](../../../operation-paths.svg#Flow5D)

**Til:** de samme linjer som i 5-Axis Parallel, men de følger overfladens egen retning med mindst krumning i stedet for et lige raster. Vælg den på bløde, svungne områder, hvor lige linjer går på tværs af formens forløb; flade områder skæres med lige gennemløb. Indstillingerne og standardværdierne er de samme som i 5-Axis Parallel; retningen aflæses fra modellen og indstilles ikke.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Visning af et skråtstillet værktøj, der følger en valgt rumlig kæde.](../../../operation-paths.svg#MultiAxisContour)

**Til:** at lade kuglen følge valgte modelkanter, uanset hvor de ligger, med et skråtstillet værktøj: en affasning eller sporing langs en 3D-kant. Vælg den frem for 2D Trace, når kanten ikke ligger i ét plan.

**Valg:** en eller flere kantkæder på fanen Geometry. En ny operation tager ikke noget snit, før der er valgt kæder: "multi-axis contour needs at least one picked edge chain of two distinct points".

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikker højde Z / Top Z / Bund Z | bearbejdningsvinduet; en kæde uden for det bliver afvist; den beskæres aldrig |
| Gennemløb | Fremadvipning / sidevipning / maks. vipning | 0 / 0 / 90 |
| Gennemløb | Undgå kollisioner med skaftet | fra |
| Gennemløb | Tolerance | 0.05 (kun rammen for verificeringen; den danner intet) |
| Tilspændinger | Tilspænding / indstikningstilspænding / medløbsfræsning | 1200 / 300 / til |

**Almindelige afvisninger:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..."; "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick"; "multi-axis contour found no model to ride".

## Swarf

<!-- catalog:examples:start -->
**Eksempler**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Visning af gennemløb langs en retlinet flanke med et skråtstillet værktøj.](../../../operation-paths.svg#Swarf)

**Til:** færdigbearbejdning af retlinede flanker (overflader, der er lige i én retning, f.eks. en væg med slipvinkel) med gennemløb langs frembringerne. Vælg den på retlinede vægge; dobbeltkrumme områder er en opgave for 5-Axis Parallel.

**Valg:** ingen; frembringerne aflæses fra modellen.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikker højde Z / Top Z / Bund Z | Top er den første linjes plan, Bottom den sidstes |
| Gennemløb | Sideværts fremrykning | Auto: efter kamloven, på tværs af frembringerne |
| Gennemløb | Fremadvipning / sidevipning / maks. vipning | 0 / 0 / 90 |
| Gennemløb | Kamhøjde | 0.05 |
| Tilspændinger | Tilspænding / indstikningstilspænding / medløbsfræsning | 1200 / 300 / til |

![Usikkert femakset swarf-eksempel i CamCraft med røde kollisionsbaner langs et cylindrisk blad](../../../images/guide/op-multiaxis-swarf.png)

**Usikkert eksempel — må ikke postprocesseres eller bearbejdes.** I `examples/guide-multiaxis.camproj` har `Swarf1` **1197 advarsler om skaftkontakt** (skaftet eller værktøjsholderen skærer ind i materiale), **19 advarsler om kontakt under bevægelse** (værktøjets sammensatte enhed skærer ind i materiale under et stillingsskift), **9 advarsler om ilgang i råemnet** (ilgangsbevægelser går ind i tilbageværende materiale) og **6 advarsler om ilgang i maskindelen** (værktøjet rammer maskindelen under en ilgangsbevægelse). De røde baner viser denne usikre tilstand; dette er ikke en verificeret swarf-opskrift. Post afviser projektet og nævner disse kollisioner. Den afvisning er korrekt. Før du bruger denne opspænding, skal du skrubbe det materiale væk, der er i vejen, og vælge en sammensat enhed for værktøjet med tilstrækkelig rækkevidde til at gå fri af maskindelen. Ret fremadvipningen eller sidevipningen, eller opdel gennemløbene og ret dem ind på ny, hvor den sammensatte enhed ikke kan gå fri af flanken. Indstil højderne for sikkerhedsafstand og tilbagekørsel, så ilgangsbevægelser og stillingsskift sker fri af det tilbageværende materiale, maskindelen og emneholderne. Generér værktøjsbanen igen, og verificér, at den rettede operation ikke har nogen advarsler om skaftkontakt, ilgang i råemnet, kontakt under bevægelse eller overskæring, før du postprocesserer eller bearbejder. Et program med værktøjsstillinger, der rapporteres som "not judged" af råemnesimuleringen, har ikke bestået en sikkerhedskontrol; se [Checks](@/guide/multi-axis/checks.md).

**Almindelige afvisninger:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work"; "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work"; "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel"; "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel".

Hver hævning ved udkørslen under et liggende værktøj eftervises med en nøjagtig afstand til det volumen, værktøjet gennemløber. En ilgang ved tilbagekørsel, der ikke kan gå lige op, kører først væk langs kontaktnormalen.

## Advanced Swarf

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Visning af på hinanden følgende grove og fine gennemløb langs en retlinet flanke.](../../../operation-paths.svg#AdvancedSwarf)

**Til:** Swarf kørt fra groft til fint. Hvert skrubgennemløb gør Cusp height fire gange større og fordobler afstanden; det sidste gennemløb tager snittet til den angivne Cusp height. Vælg den frem for Swarf, når ét gennemløb ville tage for meget på én gang.

Indstillinger som i Swarf plus **Pass count** på fanen Passes: 2 på en ny operation, 1 til 4 (panelet begrænser værdien). Afvisninger som i Swarf.

## Rotary Contour

<!-- catalog:examples:start -->
**Eksempler**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Visning af ringformede gennemløb omkring den tilpassede rotationsakse.](../../../operation-paths.svg#RotaryContour)

**Til:** færdigbearbejdning af et drejet emne i ringe omkring dets akse, med værktøjet stillet skråt i forhold til den radiale retning. Aksen følger operationens **Rotation axis**, ellers den monterede maskine, ellers en tilpasning til modellen. Vælg den til en maskindel, der står på sin akse; en liggende stang er en opgave for Rotary Parallel. Værktøjslinjeikonerne for Rotary Contour og Rotary Parallel viser denne forskel: en opretstående Z-akse for maskindelen og en vandret X-akse for maskindelen.

**Valg:** ingen.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikker højde Z / Top Z / Bund Z | afbildet på stationer langs den tilpassede akse: Top, hvor kørslen starter, Bottom, hvor den slutter |
| Højder | Radius for sikkerhedsafstand | fra; når den er slået til, bestemmer radiussen ilgangene og forbindelserne, og Sikker højde Z beholder en note. Hold Sikker højde Z over emnet: en værdi under det kan ændre programmet. Top Z og Bottom Z bliver stående: de er stationer langs aksen |
| Gennemløb | Fremadvipning / sidevipning / maks. vipning | 0 / 0 / 90, i forhold til den radiale retning |
| Gennemløb | Kamhøjde | 0.05: stationerne går ned efter kamloven |
| Tilkørsel / frakørsel | Lead in/out / Lead arc radius | Ingen: en radial indstikning ind og et radialt løft ud (Tangential foreslår en radius på 2 mm) |
| Tilspændinger | Tilspænding / indstikningstilspænding / medløbsfræsning | 1200 / 300 / til |

**Tilkørsel / frakørsel.** Med **Lead in/out** sat til **Tangential** kører hvert gennemløb (hver ring på Rotary Contour), som en radial indstikning går ind i, ind på maskindelen langs en halvcirkel med **Lead arc radius**, tangent til gennemløbet ved dets start. Hvert gennemløb, som et radialt løft forlader, kører ud langs den spejlede halvcirkel. Cirklen ligger i planet for gennemløbet og radialen, så indstikningen stopper to radier fra maskindelen. Værktøjet holder én stilling gennem til- eller frakørslen, så drejeaksen drejer ikke. Hver til- og frakørsel kontrolleres mod maskindelen med den samme kugleafstandskontrol som gennemløbene, og den skal holde sig under radius for tilbagekørsel. Med en **Stock to leave** på Rotary Parallel læser kontrollen kuglen, skaftet og værktøjsholderen udvidet med den, så en til- eller frakørsel også holder overmålet. Med **Do not touch**-elementer på Rotary Parallel skal hver til- og frakørsel også holde sikkerhedsafstanden til dem. Med et værktøj, der ikke skærer i centrum, skrives en tilkørsel, der ville stikke ned i råmaterialet, ikke. En til- eller frakørsel, der ikke består en kontrol, udelades: det gennemløb beholder sin indstikning eller sit løft, og en note nævner gennemløbet og årsagen. Noterne tæller også de skrevne til- og frakørsler. En forbindelse, der ikke er radial, får ingen til- eller frakørsel, for eksempel de aksiale forbindelser på en stående maskindel uden radiale højder. En radius, der ikke er et tal over 0, afvises med en meddelelse, der nævner den. På Rotary Parallel afvises en Tangential til- og frakørsel også med en meddelelse, der nævner den, med en flad skaftfræser eller en torusfræser ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none") og sammen med en **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): slå til- og frakørslen fra for skrubniveauerne, eller lad fremrykdybden være tom. **None** er programmet uden til- og frakørsler, uændret.

**Resolved rotation axis.** På fanen **Passes** viser Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow og Rotary Guided **Resolved rotation axis** med dens kilde (**Stated by operation**, **Stated by machine** eller **Fitted from model**), **Axis point (setup frame)** og **Axis direction**. Rækkerne læser den aktuelle kladde og bruger den samme beregning af aksen som genereringen. De viser **Unavailable**, når beregningen ikke kan give en linje.

**Almindelige afvisninger:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds"; "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work"; "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel".

**En maskindel, der ikke er et omdrejningslegeme.** På en angivet drejeakselinje (operationens egen akse eller maskinens) færdigbearbejder Rotary Contour en oval maskindel eller en maskindel med flige eller affladninger med ringe. Ved hver aksial station går kuglen én gang rundt om maskindelen, sænket ned på den langs den radiale retning, og kontrollen af det volumen, kuglen gennemløber, efterviser hver bevægelse. En ring stopper, hvor den radiale kugle ikke kan færdigbearbejde: en flade ved kuglens ækvator, et område, der er tyndere end kuglen, eller det angivne skaft eller den angivne værktøjsholder inden for 0.5 mm fra maskindelen. En note nævner hver type stop med de aksiale stationer og det materiale, der er efterladt dér. Verificeringen rapporterer ikke et manglende gennemløb, så færdigbearbejd det materiale med en anden operation. På en sådan maskindel afvises føringsvinkel, sidevipning, et radialt bånd, valgte flader og Do not touch-elementer med en meddelelse, der nævner dem. Hver lukket ring drejer A én hel omgang i samme retning, så A-aksen drejer videre, ring efter ring, og den næste operation drejer den tilbage. Det koster cyklustid: ved en A-hastighed på 360 grader i minuttet tager hver ring mindst ét minut. Programmets note angiver omdrejningerne.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Højdecylindre for typerne med drejeakse

En højde, der er en radius omkring rotationsaksen, vises i 3D-visningen som en gennemsigtig cylinder omkring den akse. Den har farven for sin højde (sikker højde, tilbagekørsel, Top, Bottom), en cirkel i hver ende, linjer langs sin længde, et let fyld og et navneskilt. Den starter lidt før råemnet og stopper lidt efter det. Uden råemne spænder den over modellen.

- På Rotary Contour, Rotary Parallel og Rotary Offset står cylinderen dér, hvor **værktøjsspidsen** går. En højde uden radius er en Z-værdi, og den vises som et fladt plan. Når **Clearance radius** er slået til, bruger ilgangsbevægelserne den radius og ikke Sikker højde Z over den på siden.
- På Rotary Parallel med **Stock to leave** ligger ilgangsbevægelserne og forbindelserne overmålet længere ude end cylinderen. Med et overmål på 0.5 mm har en cylinder for sikkerhedsafstand ved 16.2 mm f.eks. sine ilgangsbevægelser ved 16.7 mm.
- På Rotary Flow og Rotary Guided står cylinderen dér, hvor **kuglens centrum** går. Navneskiltet og højdeforklaringen viser "(ball center)" (kuglens centrum).
- Forbindelserne hopper ved den mindste af de to radier på Rotary Contour og Rotary Parallel. Hvis du dér sætter tilbagekørsel over den sikre højde, vises dens cylinder ved radiussen for sikkerhedsafstanden.
- Cylinderen følger en værdi, mens du redigerer den. Højdeforklaringen angiver værdien med et "R".
- Et klik går gennem cylinderen til maskindelen. Cylinderen ændrer ingen værktøjsbane.
- Hvis visningen ikke viser nogen cylinder, kan aksen eller radiussen ikke aflæses. For eksempel kræver "Stock OD" et råemne.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Eksempler**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Visning af gennemløb langs en stang ved på hinanden følgende positioner for drejeaksen.](../../../operation-paths.svg#RotaryParallel)

**Til:** færdigbearbejdning af en drejet stang med gennemløb langs dens tilpassede akse, fordelt rundt i omkredsen. Vælg den til en stang, der ligger på bordet.

Indstillinger som i Rotary Contour (inklusive bemærkningen om **Clearance radius** på fanen Heights), plus **Stepover** (Auto: efter kamhøjdeloven, rundt i omdrejningen; en angivet værdi er afstanden rundt i omdrejningen). Dens højder læses som radier om stangens akse. 3D-visningen viser en indstillet radius som en gennemsigtig cylinder (se [Højdecylindre](#height-cylinders-of-the-rotary-kinds)).

**Værktøjet.** En kuglefræser, en flad skaftfræser eller en bull-nose-fræser (værktøj med hjørneradius). De sidste to følger kuglens gennemløb, hvor hvert punkt flyttes ud, indtil den rigtige fræser hviler på maskindelen.

> Et program med en flad skaftfræser eller et bull-nose-værktøj **kan endnu ikke postprocesseres**. Kontrollen finder en overskæring med den rigtige fræser, men den måler ikke det materiale, som fræseren efterlader, så postprocesseringen afvises. Brug en kuglefræser til en maskindel, som du vil tage snit i.

Med disse to værktøjer afviser operationen følgende og nævner det ved navn:

- en maskindel, der ikke er rund;
- et sletmål;
- **Do not touch**-elementer;
- en føringsvinkel eller efterløbsvinkel;
- valgte flader;
- en radial top- eller bundhøjde;
- råemne, der fortsætter forbi en ende af modellen;
- et værktøj, der ikke tager snit i sit centrum, på steder, hvor det ville kræve en indkørsel på rampe.

**Stock to leave** på fanen Passes (mm, 0 som standard) efterlader et radialt overmål på maskindelen, som på Rotary Flow (se [Sletmål](#stock-to-leave-on-the-rotary-ball-kinds) dér).

<a id="stepdown-on-rotary-parallel"></a>

### Fremrykdybde på Rotary Parallel

**Stepdown (radial)** på fanen Passes (mm, tom som standard) skrubber stangen i niveauer med de samme gennemløb, som færdigbearbejder den, ligesom på Rotary Flow (se [Fremrykdybde på Rotary Flow](#stepdown-on-rotary-flow) om niveauerne, den oversprungne luft, forbindelsescylindrene og **Max passes**). Forskellene er:

- Gennemløbene planlægges én gang, ved operationens **Stock to leave**. Hvert niveau holder disse gennemløb uden for sin egen cylinder om rotationsaksen, så hvert niveau er rasteret til færdigbearbejdning, løftet dér, hvor maskindelen ligger inden i cylinderen.
- Ved overspringning af luft læses råemnet som cylinderen omkring opspændingens råemne, ikke position for position. Derfor køres der mere luft over en aftrappet stang med tilspænding end på Rotary Flow, aldrig mindre. Med en føring eller et efterløb køres de bevægelser, hvor niveauet ovenover allerede har taget snittet, igen med tilspænding.
- Hvert niveau går langs radius ind i hvert stykke, som det tager snit i. Derfor kræver en fremrykdybde en kugle, der skærer i centrum: Et værktøj, der skal ind på en rampe, afvises, og meddelelsen nævner det ved navn.
- Niveaurækken læser sin top fra opspændingens råemne og sin bund fra maskindelen. En angivet radial **Top** eller **Bottom** på fanen Heights afvises, og meddelelsen nævner den ved navn; Z-båndet (Top and Bottom of Part Z) afgrænser stadig gennemløbene langs stangen. Valgte flader holder hvert niveaus snit over de valgte elementer.
- Der holdes kun fri af **Do not touch**-elementer med det ene gennemløb. En fremrykdybde sammen med et hvilket som helst element afvises, og meddelelsen nævner det ved navn: Fjern elementerne, eller lad fremrykdybden være tom. En maskindel, der ikke er et omdrejningslegeme (omviklingsgennemløbene), kan heller ikke få en fremrykdybde.
- Hvert niveau kontrolleres mod maskindelen med den planlagte kugle. Ved en væg, der vender på tværs af radius (siden af et kilespor), afvises et niveau, som ville være nødt til at trække sig ud ind i væggen, og meddelelsen nævner det ved navn; der tages aldrig et sådant snit.
- Et tomt felt giver det samme program som før, og projektfilen skriver ikke nøglerne. Via MCP angiver du `stepdown` og `max_passes` i `params` for `add_operation` eller `edit_operation`. En fremrykdybde, der ikke er over 0, en Max passes under 1 eller en Max passes uden fremrykdybde afvises, når du anvender den eller åbner filen.

**Almindelige afvisninger:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (emnet står på sin akse - gennemløb langs en stående stang er dens ringe: Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel læser sin højde som en radius om stangens akse, og værdien går ikke fri af emnets radius - hæv den); "Rotary Parallel: a stepdown needs the setup's stock ..." (en fremrykdybde kræver opspændingens råemne); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (en fremrykdybde læser sin top fra råemnets radius og sin bund fra maskindelen); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (en fremrykdybde går ind i hvert stykke langs radius og kræver en kugle, der skærer i centrum); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (der kræves N niveauer, men max passes er M - hæv max passes eller fremrykdybden); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (en fremrykdybde kontrolleres ikke mod Do not touch-elementer - fjern dem på denne operation, eller lad fremrykdybden være tom); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (en fremrykdybde tager snit i radiale niveauer på en maskindel, der drejer om sin akse, og denne maskindel er ikke et omdrejningslegeme); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes begrænser antallet af niveauer for fremrykdybden - angiv stepdown, eller ryd max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (en til- eller frakørsel for gennemløbet er endnu ikke eftervist for en flad skaftfræser eller en torusfræser som værktøj - sæt pass lead til none) (det samme med "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (den tangentielle til- og frakørsels bue er eftervist mod maskindelen, ikke mod det råmateriale, som niveauerne efterlader - slå den tangentielle til- og frakørsel fra, eller lad fremrykdybden være tom).

**Do not touch** under **Geometry > Boundary** beskytter modelflader eller kantkæder, ligesom på 3D Finish (se [Rotary Guided](#rotary-guided) om, hvordan gennemløbene stopper ved dem).

## Rotary Offset

<!-- catalog:examples:start -->
**Eksempler**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Visning af gennemløb til skrubning, der snor sig rundt om et drejet emne.](../../../operation-paths.svg#RotaryOffset)

**Formål:** skrubning af en drejet stang ved omvikling: Hvert niveau skræller et lag med dybden af én radial tilføring af yderfladen, med gennemløbene fordelt rundt om stangen. Vælg den til at skrubbe før Rotary Contour eller Rotary Parallel.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikker højde Z / Top Z / Bund Z | positioner langs den tilpassede akse; niveaurækken skrubber kun mellem dem |
| Højder | Radius for sikkerhedsafstand | slået fra; mens den er slået til, er rækken Clearance Z skjult: Rotary Offset læser ikke Clearance Z, og dens værdi kommer tilbage, når radius er slået fra. Top Z bliver stående: Det er en position langs aksen |
| Højder | Fremrykdybde (radial) | 5 |
| Gennemløb | Sideværts fremrykning | 3, i udfoldet buelængde rundt om stangen |
| Gennemløb | Sletmål | 0 |
| Gennemløb | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Gennemløb | Fremadvipning / sidevipning / maks. vipning | 0 / 0 / 90 |
| Gennemløb | Tolerance | 0.05 (budgettet for verificeringen) |
| Tilkørsel / frakørsel | Indkørsel | Indstikning, ned ad radialen (også rampe, skruelinje, bue) |
| Tilkørsel / frakørsel | Niveauets afslutning | Lige løft (også bue) |

**Indkørsel og niveauets afslutning.** Når **Entry** er sat til **Plunge**, starter hvert niveau med et dyk ned ad radialen ind i råemnet. **Ramp** og **Helix** går ned i hvert niveau langs snittet eller rundt i en boring. Rampevinklen og skruelinjens vinkel er sande vinkler ved værktøjsspidsen, ved hvert niveaus radius, ikke på den udfoldede flade, så ingen del af en indkørsel er stejlere end den vinkel, du angiver (kuglens centrum, som ligger længere ude, har en fladere vinkel). En skruelinje, der er angivet ved sin deling, beholder dette fald pr. omgang. En rampe uden sin egen vinkel kører zigzag med rampevinklen fra niveau til niveau. Når **Entry** er sat til **Plunge**, omregnes intet: En Keep down-forbindelse mellem niveauer, der går ned på en rampe langs en ring, beholder sin rampevinkel fra niveau til niveau, som den er målt på den udfoldede flade. Når **Level end** er sat til **Arc**, slutter hvert niveau med en kvartbue, der stiger langs niveauets sidste snit, i stedet for et lige løft. Dens radius er bueradius, eller værktøjets diameter, når der ikke er angivet en bueradius.

Hver indkørsel og hver frakørsel skal kunne være i det område, som niveauet har ryddet, under radius for sikkerhedsafstanden og fri af maskindelen i det positionerede program. Hvor en ikke kan være der, beholder det niveau indstikningen eller det lige løft. Statuslinjen angiver niveauet ved dets radius og giver årsagen, for eksempel "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Hvis en indkørsel eller frakørsel kommer for tæt på maskindelen i det positionerede program (kuglen eller værktøjet over den langs værktøjets stilling, hældende med en eventuel føring eller sidevipning: dets skær, dets skaft og dets holder med deres egne diametre, eller værktøjets tegnede hals og modellerede holderlegeme, hvor det har dem), bruger alle niveauer indstikningen og det lige løft, og statuslinjen siger hvorfor. Det program kontrolleres på samme måde; hvis det også fejler, afvises operationen med begge årsager. **Level end: Arc** er kun tilgængelig på Rotary Offset. Via MCP er det operationsparameteren `links.approach.level_exit_arc` (`true` for buen). Projektfilen skriver kun denne nøgle, når buen er slået til.

Når **Strategy** er sat til **Zigzag**, færdigbearbejder hvert niveau sine vægge med en afsluttende ring. Dette fjerner spidserne mellem rækkeenderne på plane flader og andre vægge, der står vinkelret på rækkerne. En ring, der går hele omgangen rundt, springer sømmens dobbelte kanter over, så den ikke tager snit i den samme sømlinje to gange. En begrænsning, der ikke går hen over sømmen, lukkes normalt. Efterse den genererede bane; dette ændrer ikke afvisningerne ved sømmen for Adaptive nedenfor.

Omviklingen åbner maskindelen langs én søm. Hvor ingen sømvinkel går fri af maskindelens features, for eksempel på en aftrappet tromle fra en STEP-fil med en lomme viklet ind i yderfladen, lægger omviklingen sit sømsnit lige igennem et glat bånd på yderfladen eller en endeflade, midt i det bredeste af sådanne bånd, væk fra alle features. Kun hvor en feature går hele vejen rundt, så alle vinkler rammer den, afvises maskindelen.

**Almindelige afvisninger:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (udfoldningen om drejeaksen kræver et lukket massivt emne, men gitteret er åbent: kanter afgrænser kun én facet, dvs. et hul i skallen); "at every angle the seam could take (a feature all the way round), ..." (ved alle de vinkler, sømmen kunne have, fordi en feature går hele vejen rundt); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (en feature, der ikke er drejet, f.eks. en plan flade, en notgang eller et tværhul, krydser sømmen i udfoldningen om drejeaksen); "the wrapped work has no radial extent to rough" (det udfoldede emne har ingen radial udstrækning at skrubbe); "the height window leaves no station of the work to rough" (højdevinduet efterlader ingen position på emnet at skrubbe).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Visning af flowgennemløb, der går jævnt over mellem to valgte skruelinjeformede kanter på en drejet rotor.](../../../operation-paths.svg#RotaryFlow)

**Til:** færdigbearbejdning af et skruelinjeformet bånd på en drejet maskindel, f.eks. flanken på en skruerotor eller en spiralformet rille, på en kontinuert 4-akset drejeakse. Gennemløbene går jævnt over fra én valgt styrekant til den næste, så hvert gennemløb følger skruelinjen. Vælg den, når ringe (Rotary Contour) eller lige gennemløb (Rotary Parallel) krydser båndet i en uheldig vinkel.

**Valg:** en eller flere kantkæder på fanen Geometry: båndets kanter. Der er ingen Top Z eller Bottom Z: de valgte kæder afgrænser båndet. De valgte kæder læses som ét ordnet sæt:

- To kæder bearbejder ét bånd mellem sig.
- Tre eller flere kæder bearbejder ét bånd for hvert tilstødende par. En fælles begrænsningskæde får ét snit, ikke to.
- En enkelt skruelinjeformet kæde bearbejder hele omdrejningen: dens anden kant er den næste omgang af den samme kæde.
- En kæde, der løber modsat sin makker, gennemløbes baglæns, og det fremgår af noterne. Du behøver ikke at vende et valg.

Rotary Flow afviser et sæt styrekanter, hvor to vilkårlige styrekæder mødes eller krydser hinanden, ikke kun tilstødende kæder. Afvisningen nævner de to styrekæder og krydsningspunktet.

**Rotation axis.** Aksen er angivet, ikke kun tilpasset: operationens egen akse, ellers maskinens drejeakse gennem nulpunktforskydningen. Uden nogen af dem tilpasses aksen til modellen som ved Rotary Contour.

En angivet akse kræver ikke en omdrejningsform. En cylinder med geringssnit (den ene ende vinkelret, den anden skåret i en vinkel), en skruerotor, en oval maskindel eller en maskindel med lober (afrundede fremspring) og en D-flade tager den angivne linje, uanset om den er operationens egen akse eller maskinens drejeakselinje. Vurderingen læser selve den angivne linje og aldrig en ny tilpasning. Når en pålidelig tilpasning af maskindelen ligger på den samme linje, accepteres den angivne linje. Når en pålidelig tilpasning ligger på en anden linje, afvises operationen med en tekst, der nævner maskindelens egen tilpassede akse og beder dig om at rette maskindelen ind, og den angivne linje tilsidesættes aldrig uden besked. En maskindel uden en pålidelig omdrejningsform (en friform) tager den først angivne linje. På en maskindel, der er et omdrejningslegeme med nogle få features i enderne, f.eks. det skrå endeplan, tolererer godkendelsestesten det mindretal af flader, der afviger. Kuglen når ned i fordybningerne på en maskindel med lober, og kontrollen af den fejede kugle beviser stadig hver udsendt bevægelse mod hver facet. De andre typer med drejeakse afviser fortsat en maskindel, der ikke er en omdrejningsform.

**Hold snittet væk fra værktøjets spids.** Ved spidsen drejer en kuglefræser næsten uden skærehastighed, så den gnider i stedet for at skære. Denne række på fanen Passes flytter snittet væk fra værktøjets centerlinje med en af to metoder, der gør det samme arbejde. Vælg én i dens rulleliste; kun den metodes rækker vises nedenfor, med én linje, der siger, hvad den gør på maskinen:

- **Off** (standard): værktøjet står over aksen og tager snit på sin centerlinje.
- **Tilt the tool**: rækkerne **Tool lead angle**, **Side tilt angle** og **Max tilt**. Værktøjet hælder væk fra radialen med vinklerne; **Max tilt** er den kegle, hældningen må åbne, og den begrænser intet andet. På en maskine med to drejeakser bevæger begge sig for at holde hældningen. På en maskine med én drejeakse (et 4-akset bord) drejer lead-vinklen værktøjet om den drejeakse og hælder det til den side, som hvert gennemløb drejer om aksen; et gennemløb, der løber langs aksen, eller som drejer begge veje (en S-formet ledekurve), afvises ved genereringen med en meddelelse, der nævner det, og det samme gælder en sidehældning, som vipper værktøjet mod drejeaksen. På en fræse-drejemaskine, hvis eneste drejeakse er spindlens C, holder den C-værdi, som programmet angiver, det drevne værktøj på dets radiale position, så enhver vipning afvises ved genereringen med en meddelelse, der nævner det. Værktøjet indtager gennemløbets hældende stilling i luften, over maskindelen, og stikker i samme hældende stilling ned til maskindelen.
- **Shift the tool**: rækken **Lateral shift**. Værktøjet forbliver opret, på radialen, og kuglen står så langt ved siden af aksen, så det er dens side, der tager snittet, og ikke dens spids: en positiv værdi er forsiden (maskinens -Y, på en A-akse omkring +X), en negativ værdi bagsiden. Højderne er fortsat den radiale del. En forskydning kræver en angivet akse (operationens egen eller maskinens drejeakse); med en tilpasset akse afvises den, fordi en tilpasset akse ikke har nogen forside eller bagside. En forskydning, der er så stor, at kuglen ikke kan nå maskindelen, afvises, og meddelelsen nævner den ved navn.

Når du skifter metode i rullelisten, ændres ingen værdi: den gamle metode bliver i programmet, indtil du angiver en værdi for den nye, og så sættes den til side. **Off** sætter begge metoder til 0; så længe siden bliver på operationen, henter et nyt valg af en metode dens værdier tilbage. Et projekt, der angiver både en vipning og en forskydning (gemt, før de udelukkede hinanden, eller indstillet via MCP), viser valget som noget, der skal rettes, med begge metoders rækker åbne, og genereringen afviser det: "Rotary Flow: lead/side tilt and shift both set; pick one" (både lead-/sidehældning og forskydning er angivet; vælg én). Sæt en af dem til 0, eller vælg den metode, der skal beholdes.

**Værktøjet.** En kuglefræser, en flad skaftfræser eller en torusfræser. De sidste to følger kuglens flow-gennemløb: hvert punkt flyttes ud langs værktøjsaksen, indtil den virkelige fræser hviler på maskindelen. På en plan flade står værktøjet vinkelret på den plane flade, ligesom kuglens stilling gør, og krydser den i én bevægelse.

> Et program med en flad skaftfræser eller et bull-nose-værktøj **kan endnu ikke postprocesseres**. Kontrollen finder en overskæring med den rigtige fræser, men den måler ikke det materiale, som fræseren efterlader, så postprocesseringen afvises. Brug en kuglefræser til en maskindel, som du vil tage snit i.

Med disse to værktøjer afviser operationen følgende og nævner det ved navn:

- et sletmål;
- en fremrykdybde;
- en til- eller frakørsel for gennemløbet: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (en til- eller frakørsel er endnu ikke eftervist for et fladt værktøj eller en torusfræser - sæt pass lead til none);
- en føringsvinkel eller efterløbsvinkel;
- en sideværts forskydning;
- forbindelsestyperne **Spiral** og **Spiral lap** (brug **Lift**).

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Radius for sikkerhedsafstand | 25 over råemnets top, læst som en kuglecentrumradius omkring aksen; den vises som en [cylinder](#height-cylinders-of-the-rotary-kinds) |
| Højder | Radius for tilbagekørsel | fra: forbindelser ved radius for sikkerhedsafstand |
| Gennemløb | Rotationsakse | følger maskinen |
| Gennemløb | Hold snittet væk fra værktøjets spids | Off: kuglen står over aksen |
| Gennemløb | Sletmål | 0: kuglen kører på maskindelen |
| Gennemløb | Fremrykdybde (radial) | Ét gennemløb: hele dybden i ét niveau (se [Fremrykdybde på Rotary Flow](#stepdown-on-rotary-flow)) |
| Gennemløb | Maks. gennemløb | Intet loft; vises, når der er angivet en fremrykdybde |
| Gennemløb | Sideværts fremrykning | Auto: efter loven for kamhøjde; en angivet værdi er afstanden ved båndets yderste radius |
| Gennemløb | Forbindelsestype | Løft |
| Gennemløb | Lead / side tilt / max tilt (Tilt) | 0 / 0 / 90 |
| Gennemløb | Lateral shift (Shift) | 0 |
| Gennemløb | Kamhøjde | 0.05: den tilladte kamhøjde mellem gennemløbene |
| Tilkørsel / frakørsel | Tangentiel ind- og udkørsel | fra: den radiale indstikning ned på hvert gennemløb og det radiale løft væk fra det; til: en radius i mm (2 ved aktivering) |
| Tilspændinger | Tilspænding / indstikningstilspænding / medløbsfræsning | 1200 / 300 / til |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Sletmål på kugletyperne med drejeakse

**Stock to leave** på fanen Passes (mm, 0 som standard) efterlader materiale på maskindelen til et senere gennemløb. Det er det samme på Rotary Flow, Rotary Guided og Rotary Parallel. Kuglens centrum står så meget længere fra maskindelen langs overfladens normal: operationen planlægger en kugle med radius `r + stock to leave` på maskindelen. Stoppene ved stejle ender, stoppene ved tynde ender og sikringerne for den fejede kugle beregnes for denne større kugle, så hver bevægelse bevarer overmålet. NC-programmet angiver fortsat spidsen af den rigtige kugle.

- Brug det til at skrubbe eller forslette med en stor kugle, og færdigbearbejd derefter med den samme type og en mindre kugle ved 0.
- Verify vurderer programmet mod maskindelen forøget med overmålet. Overmålet rapporteres ikke som restmateriale. En kugle, der trænger ind i overmålet, er en overskæring. Kammen mellem gennemløbene måles for den rigtige kugle på den forøgede overflade, så kamhøjden er den, som den rigtige kugle efterlader.
- Grænsen for den sideværts fremrykning er den rigtige kugles. En sideværts fremrykning, der er for stor for den rigtige kugle ved 0, afvises også med et overmål.
- 0 giver det samme program som før, og projektfilen skriver ikke nøglen.
- En negativ værdi afvises, når du anvender den eller åbner filen. En værdi, der er så stor, at den forøgede kugle ikke får en endelig størrelse, afvises, når du genererer.
- Notes angiver overmålet.
- Radierne for sikkerhedsafstand og tilbagekørsel er kuglecentrumradier, så de ændres ikke. På Rotary Parallel er de spidsradier: ilgangsbevægelserne og forbindelserne ligger da overmålet længere ude.
- På Rotary Parallel holder et angivet radialt bånd snittet: gennemløbene bliver mellem de angivne Top R og Bottom R med overmålet. Hvis et gennemløb ikke kan blive inden for båndet, afvises operationen, og bevægelsen nævnes. På Rotary Guided er båndet angivet i kuglecentrumradier, så overmålet ændrer det ikke.
- Den næste operation vurderes mod det erklærede råemne, ikke mod det råemne, som gennemløbet med overmål efterlod. Det er sikkert, men den næste operation kan rapportere en forbindelse eller en værktøjsholder i materiale, der allerede er fjernet.

<a id="stepdown-on-rotary-flow"></a>

### Fremrykdybde på Rotary Flow

**Stepdown (radial)** på fanen Passes (mm, tomt som standard) skrubber båndet i niveauer med det samme flowmønster, som færdigbearbejder det. Hvert niveau er mønsteret for færdigbearbejdning, holdt uden for en cylinder omkring rotationsaksen:

- Cylinderen for det første niveau ligger én fremrykdybde inden for den ydre radius af opspændingens råemne. Hvert efterfølgende niveau holder sig én fremrykdybde længere inde. Det sidste niveau er selve mønsteret for færdigbearbejdning ved operationens eget **Stock to leave** (eller på maskindelen, når det er 0).
- Hvor maskindelen ligger inden for et niveaus cylinder, følger niveauet cylinderen. Hvor maskindelen rager uden for den, følger niveauet maskindelen. På hver station tager intet niveau altså et snit, der går mere end én fremrykdybde under niveauet over det, målt radialt. Det gælder både i en rille, der er for smal til de øvre niveauer, og på den åbne diameter.
- Hvert niveau kontrolleres mod maskindelen udvidet med sletspånen, efter samme regel som ved sletspån. Verify fjerner materialet bevægelse for bevægelse, så skaftet og værktøjsholderen på hvert niveau kontrolleres mod det materiale, som niveauerne før det har efterladt.
- **Luft springes over.** En bevægelse, hvor hele værktøjet holder sig uden for materialet, køres ikke med tilspænding. En bevægelse, som et niveau ovenfor allerede har taget som snit, køres heller ikke med tilspænding igen. Med forbindelsestypen **Lift** opdeles gennemløbet i stræk, der tager snit. Mellem to stræk foretager værktøjet en tilbagekørsel til forbindelsescylinderen, indekserer og laver en indstikning, ligesom mellem to gennemløb. Et niveau, der ikke tager noget snit, udelades.
  - Materialet aflæses rundt om aksen, position for position: en afsat stang, eller en stang, hvor en tidligere skrubning har efterladt en not eller en plan flade, aflæses, som den er, ikke som cylinderen omkring den. Hver facet i materialets gitter regnes ved sit yderste hjørne, fordi en rund stangs gitter er en kordepolygon, og den virkelige stang når ud til hjørnerne. De plane sider på et kasseformet eller sekskantet råemne regnes derfor ved deres hjørner i hele deres egen bredde.
  - Testen aflæser hele værktøjet langs bevægelsen: kuglen, sporene, skaftet og værktøjsholderen (som værktøjsbiblioteket angiver dem; intet over værktøjsholderen). Med en fremadhældning eller en sidevipning hælder værktøjet væk fra den radiale retning, og en bevægelse hen over et lavt trin kan stadig føre sporene eller skaftet ind i et højt trin ved siden af. En sådan bevægelse udføres som snit.
  - Uden fremadhældning og uden sidevipning er en bevægelse den samme som niveauet ovenfors egen, når begge dens kuglecentre ligger uden for det niveaus cylinder. Med en fremadhældning eller en sidevipning afhænger værktøjets stilling af kørselsretningen, så en bevægelse regnes kun som niveauet ovenfors egen, når et niveau ovenfor har udført nøjagtig samme bevægelse: de samme spidspositioner og de samme værktøjsstillinger.
  - Materialets gitter skal være lukket. Hvis det ikke er det, aflæser fremrykdybden cylinderen omkring det, og det fremgår af Notes.
  - Det, som de tidligere fræsningsoperationer i samme opspænding har fjernet, er også luft: en indekseret (3+2) skrubning, en skrubning med drejeakse eller en 3-akset skrubning med en massiv skaftfræser, torusfræser eller kuglefræser. Notes angiver, hvor mange operationer der er aflæst. Kun det, som de værktøjer med sikkerhed har fjernet med deres snit, tæller, nogle få hundrededele millimeter inden for deres baner. I tvivlstilfælde udføres bevægelsen som snit.
  - Et værktøj aflæses ud fra sine tal (diameter, hjørneradius, sporlængde), ikke ud fra en tegnet fræserform.
  - Hulcyklusser, drejning, fræsere med vendeskær, undertrykte operationer, medlemmer af en mønstermappe og baner med korrektur i styringen aflæses ikke. En operation, der endnu ikke er genereret, aflæses heller ikke. En fremrykdybde i en mønstermappe aflæser ingen tidligere operation.
  - Intet aflæses, når programmet lader styringen udglatte eller blende banen: **Smoothing** slået til i postindstillingerne for den aktive opspænding eller for den opspænding, som operationen med fremrykdybde hører til (uanset den tidligere operations type); Fanuc med AI-konturstyring; LinuxCNC med banestyringen G64 P (dens standard); Tormach PathPilot, Mach3, Mach4 og TinyG, hvis programhoveder altid skriver G64; en postprocessor-scriptfil, en postprocessor, der ikke er nævnt her, eller en redigeret kopi af en medfølgende postprocessor. Brug LinuxCNC med banestyringen G61, eller en postprocessor, der ikke skriver noget blendingord, for at fremrykdybden kan aflæse de tidligere snit.
  - En postprocessor eller postindstillinger, der først vælges, når du postprocesserer (et scripts `cam.post`, eller `--cps` og `--post-option` på kommandolinjen), kontrolleres på det tidspunkt. Hvis de blender banen, og fremrykdybden har aflæst tidligere snit, afvises postprocesseringen, og meddelelsen nævner fremrykdybden. Vælg den postprocessor og de indstillinger for opspændingen, og generér fremrykdybden igen: den tager så snit i den luft.
  - Intet snit, der er taget før en sonde, som sætter en nulpunktforskydning, aflæses: sonden flytter koordinatsystemet. En undertrykt sonde postprocesseres ikke og flytter intet.
  - Værktøjslængdekorrekturer og slidkorrekturer samt den udglatning, som styringen anvender efter sine egne indstillinger, forudsættes indstillet af operatøren, som ved alle andre operationer. På en styring, der udglatter som standard (for eksempel en Haas med G187 slået til som standard, eller en Fanuc, hvor AI-konturstyringen indstilles med en parameter), skal du slå det fra, eller undlade at bruge en fremrykdybde efter tidligere operationer.
  - Luft, der ligger dybere, end kuglens spor kan nå, springes ikke over.
  - Når en tidligere operation ændres, flyttes i programmet eller undertrykkes, eller når postprocessoren, dens indstillinger eller **Smoothing** ændres, bliver fremrykdybden forældet: generér den igen.
  - Hvis de tidligere operationer ikke har efterladt noget at tage snit i, planlægges fremrykdybden, som om de ikke havde taget noget snit, og det fremgår af Notes.
- Cylinderne for forbindelser og sikkerhedsafstand hæves, hvor det er nødvendigt, så kuglen går fri af materialet. Notes angiver, når de er hævet.
- **Max passes** begrænser antallet af niveauer. Et materiale, der kræver flere niveauer, afvises; der tages aldrig snit i færre niveauer. Den kan kun indstilles sammen med en fremrykdybde: sættes fremrykdybden tilbage til ét gennemløb, ryddes den.
- Notes angiver fremrykdybden, niveauerne og deres cylindre, de bevægelser, der er sprunget over på hvert niveau, og eventuelle udeladte niveauer.
- Et tomt felt giver det samme program som før, og projektfilen skriver ikke nøglerne. Via MCP angiver du `stepdown` og `max_passes` i `params` til `add_operation` eller `edit_operation`.
- **Med en spiralformet forbindelsestype** er hvert niveau hele spiralen, holdt uden for niveauets cylinder, og værktøjet løftes ikke inden for et niveau. Det sidste niveau er selve færdigbearbejdningsspiralen. Mellem to niveauer kører værktøjet ud til cylinderen for sikkerhedsafstand, indekserer og laver en indstikning med indstikningstilspændingen.
  - Luft springes kun over før et niveaus første snit og efter dets sidste snit. Mellem dem bliver værktøjet nede med skæretilspændingen, også hvor niveauet ovenfor allerede har færdigbearbejdet området. Notes angiver, hvor mange bevægelser på hvert niveau, og hvor mange millimeter, der køres med tilspænding, uden at der er materiale tilbage.
  - **Lift** springer den luft over, men laver tilbagekørsel og indstikning ved hvert mellemrum. På en rund stang i et rundt råemne er der kun lidt eller intet at springe over, og spiralen giver det korteste program. På en oval eller en plan flade i et rundt råemne tager de dybe niveauer kun snit i en del af hver omdrejning, og spiralen kører med tilspænding rundt om resten.
  - Alle niveauer drejer drejeaksen samme vej, så aksevinklen bliver ved med at vokse fra niveau til niveau.
  - Hvor spiralen dykker radialt ned langs en væg, som ned i en ringformet rille, dykker hvert niveau dybere end niveauet ovenfor på samme sted, og en dybere kugle stryger over en større vinkel. Dér kan kuglens side møde mere end én fremrykdybde materiale, i en tynd strimmel langs væggen, og dens kerne lidt mere. På en 3 mm rille, hvor der tages snit med en 2.5 mm kugle med en fremrykdybde på 1 mm, har vi målt op til 1.06 mm ved kernen og 2.56 mm ved siden med **Spiral**, og 1.13 mm og 2.68 mm med **Spiral lap**. Hvert niveau, der dykker, giver en advarsel: operationen viser **Review**, dens side og Issues-listen nævner niveauet, og postprocesseringen holdes ikke tilbage. Advarslen aflæser kun værktøjsbanen, ikke materialet ved siden af dykket, så den er forsigtig: den kan nævne et niveau, hvis side holder sig inden for én fremrykdybde. Brug **Lift**, hvor den belastning har betydning: dens gennemløb dykker ikke.
- En fremrykdybde kræver opspændingens materiale. En fremrykdybde, der ikke er større end 0, en Max passes under 1 eller en Max passes uden fremrykdybde afvises, når du anvender den eller åbner filen.

**Begrænsninger for fremrykdybden.**

- Niveauerne tager kun snit i båndet. Materiale ved siden af et bånd, der ikke går rundt om hele maskindelen, bliver stående i fuld højde. Skaftet eller værktøjsholderen på et dybt niveau kan ramme den væg. Verify rapporterer så, at skaftet eller værktøjsholderen rammer, og blokerer postprocesseringen. Brug et bånd, der dækker materialet, brug et værktøj med større sporlængde, eller skrub resten først.
- Fremrykdybden begrænser den radiale dybde for hvert niveau. På en væg, der skråner på tværs af gennemløbet, tager kuglen også snit sidelæns, som ved ethvert gennemløb til færdigbearbejdning. Skærebelastningen kontrolleres ikke.
- En fremadhældning eller sidevipning, som gennemløbet til færdigbearbejdning ikke kan bevise, afvises på alle niveauer, og meddelelsen nævner den ved navn.

**Link style.** **Lift**, som er standard, udfører tilbagekørsel efter hvert gennemløb ud på forbindelsescylinderen og rykker derefter sidelæns. **Spiral** holder værktøjet i snittet. På et helt bånd, hvor begge kanter er lukkede sløjfer, der mødes inden for den sideværts fremrykning, er båndet én sammenhængende spiral: den går ind på den første kant, drejer kun én vej, rykker én sideværts fremrykning frem for hver omdrejning og går ud på den anden kant. Der er ingen søm, ingen forbindelsesbevægelse og ingen omvikling den lange vej rundt, så der efterlades ingen uskåret strimmel ved en søm. På et åbent par kører **Spiral** i en rampe hen over båndets overflade med én sideværts fremrykning pr. omgang; hvor overfladen ikke kan bevise, at den krydsning er sikker, bruges **Lift**-hoppet dér. **Spiral lap** bevarer dette mønster med omgang og rampe, også på et helt bånd. Når båndet drejer på en C-akse med begrænset vandring, afvises begge spiraltyper, og meddelelsen nævner dem ved navn: de har ingen forbindelse med tilbagekørsel, hvor C-aksen kan vikles tilbage. Brug **Lift** dér, eller en maskine, hvis C-akse drejer uden begrænsning.

**Tangential lead.** Fanen Lead in / Lead out har den samme til-/frakørsel som Rotary Guided. Når til-/frakørslen er slået til, laver værktøjet ikke længere en indstikning lige ned på starten af hvert gennemløb og løftes ikke længere lige op fra dets ende, hvor disse mærker ville blive siddende på det færdige bånd. Det kører ind langs en halvcirkel med den angivne radius, som møder gennemløbet i dets bevægelsesretning, og kører ud langs den spejlvendte halvcirkel. Cirklen ligger i det plan, der dannes af gennemløbet og den radiale retning fra aksen, og værktøjet holder sin orientering gennem den: drejeaksen drejer ikke under en tilkørsel eller frakørsel. Med en førings- eller slæbevinkel eller en sideforskydning holder til-/frakørslen også den orientering. Der bruges en til-/frakørsel overalt, hvor værktøjet løftes: ind på det første gennemløb, mellem gennemløb med **Lift**-forbindelsen, mellem bånd og ud af det sidste gennemløb. En **Spiral**-forbindelse, der bliver i snittet, får ingen til-/frakørsel: spiralen får én tilkørsel ind på sig og én frakørsel ud af sig. Hvor en **Spiral**-forbindelse falder tilbage til **Lift**-hoppet, får det hop til-/frakørslen. Hver til-/frakørsel kontrolleres, før den skrives, ligesom i Rotary Guided: den skal holde sig under tilbagekørselsradiussen (eller sikkerhedsafstandsradiussen), og ingen del af værktøjet - kuglen, sporet, skaftet og værktøjsholderen, hver med sin egen diameter og sin egen flade ende - må berøre maskindelen nogen steder langs indstikningen eller løftet, halvcirklen eller drejningen af et hældet værktøj fri af materialet. Til-/frakørslerne kontrolleres mod modellen, ikke mod råmaterialet. En til-/frakørsel, der ikke består kontrollen, udelades: det gennemløb beholder sin indstikning eller sit løft, og noterne nævner gennemløbet (pass 3 of band 1) og årsagen. Den sidste note tæller de til-/frakørsler, der er skrevet. En radius, der ikke er større end 0, afvises, og meddelelsen nævner den ved navn. Til-/frakørslen kan endnu ikke kombineres med en **Stepdown** eller en **Stock to leave** over 0: hver af dem afvises, og meddelelsen nævner den ved navn ("the tangential lead is not proved on a stepdown level" (den tangentielle til-/frakørsel er ikke bevist på et skæredybdeniveau), "... with a stock to leave" (... med et sletmål)), fordi et niveaus til-/frakørsel endnu ikke kontrolleres mod det materiale, som niveauet ovenfor efterlader, og en til-/frakørsel med et overmål er endnu ikke bevist hele vejen gennem operationen. Slå til-/frakørslen fra for de gennemløb.

**Almindelige afvisninger:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (Rotary Flow kræver mindst én valgt ledekæde; der er ingen - vælg én skrueformet kant til en hel omdrejning eller de to kanter, der begrænser båndet); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (båndene mellem kæderne rykker frem i modsatte retninger - vælg ledekæderne i båndrækkefølge hen over overfladen); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (Rotary Flow læser sin sikre højde som en radius til kuglecentrum om den angivne ... - hæv den); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (Rotary Flow kræver en kuglefræser, en flad skaftfræser eller en torusfræser); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (endnu ikke eftervist for en flad fræser eller en torusfræser); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (bevægelsen drejer værktøjet ad en bane, som styringens bogstaver ikke følger - drej maskindelen om X, eller brug en kuglefræser) (et fladt værktøj eller en torusfræser på en maskindel, der drejer om Y, hvor en drejning af værktøjet ville få `B` til at gå rundt gennem 180 grader); "Rotary Flow: a stepdown needs the setup's stock ..." (en fremrykdybde kræver opspændingens råmateriale); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (der kræves N niveauer, men det maksimale antal gennemløb er M - hæv det maksimale antal gennemløb eller fremrykdybden); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes begrænser antallet af niveauer for fremrykdybden - angiv en fremrykdybde, eller ryd max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (et fremrykdybdeniveau kan ikke holde spiralen uden for sin bund her - kurven krydser rotationsaksen; brug forbindelsestypen Lift, eller lad fremrykdybden være tom).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Eksempler**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Visning af gennemløb, der løber i længderetningen på en drejet stang, hvert bøjet ligesom den valgte styrekant, der styrer det.](../../../operation-paths.svg#RotaryGuided)

**Til:** færdigbearbejdning af en snoet maskindel eller en maskindel med spor på en kontinuerlig 4-akset drejeakse, f.eks. et råemne til et spiralbor, en snoet stang eller en skrue, hvis stigning ændrer sig, med gennemløb, der løber i maskindelens længderetning. Hvert gennemløb følger snoningen på de valgte styrekanter, så værktøjets snit går langs sporene, ikke på tværs af dem. Vælg den, når de lige gennemløb fra Rotary Parallel krydser snoningen i en dårlig vinkel, eller når snoningen skifter retning langs maskindelen.

**Valg:** en eller flere kantkæder på fanen Geometry: styrekanterne. En styrekant er en kant, der løber langs maskindelen, i én retning langs aksen, i den retning, gennemløbene går: en sporkant, et knæk eller en søm langs stangen. Vælg ikke en endesløjfe eller en kant, der går rundt om maskindelen. Rotary Flow bruger dem som siderne af sit bånd, men en styrekant kan ikke være en af dem: den vender tilbage langs aksen, og Rotary Guided afviser den og nævner den ved navn. Den første linje i gruppen Selection på fanen Geometry siger dette, og dens svævetip giver hele reglen.

Kæder med en fælles ende samles til én styrekant, og fanen Geometry navngiver dem **Guide 1**, **Guide 2** og så videre: Ctrl+klik (Cmd+klik på macOS) tilføjer det næste stykke af en søm. En flade eller et punkt afvises. En tangentiel søm i en STEP-model (hvor en afrunding møder en væg) kan kun vælges, når modellen har sin B-rep-fladetabel. Hvis sømmen ikke lyser op, skal du importere modellen igen.

**Styrekanterne styrer; de afgrænser ikke.** I modsætning til i Rotary Flow markerer styrekanterne ikke områdets kanter. Gennemløbene dækker hele maskindelen hele vejen rundt og fra ende til ende langs aksen. Mellem to styrekanter går snoningen for hvert gennemløb gradvist over fra den ene styrekant til den næste. For kun at bearbejde en del af længden skal du angive et **Axial window**.

- Hvert gennemløb kører i én retning langs aksen og tager snittet i medløb (eller modløbsfræsning) på samme måde. Mellem gennemløbene løftes værktøjet til tilbagekørselsradiussen (eller sikkerhedsafstandsradiussen) og vender tilbage til startsiden.
- Hvor snoningen skifter retning, følger gennemløbene den, og A-aksen vender dér; noterne angiver ved hvilken position.
- En styrekant, der vender tilbage langs aksen (for eksempel en endesløjfe), afvises, og meddelelsen nævner den ved navn: et gennemløb kan ikke følge den fra ende til ende. En styrekant, der er kortere end én kuglediameter langs aksen (en vinkelret endekant har ingen udstrækning langs aksen), afvises også. Begge afvisninger angiver, hvad du skal vælge i stedet.

**Rotation axis.** Som for Rotary Flow: operationens egen angivne akse, ellers maskinens drejeakse gennem nulpunktforskydningen, ellers den akse, der er tilpasset til modellen. En **Lateral shift** kræver en angivet akse.

**Hold snittet væk fra værktøjets spids.** Den samme række som på [Rotary Flow](#rotary-flow), hvor **Tilt the tool** holdes slået fra: denne type har endnu ingen vipning af værktøjet, og en lead- eller sidehældning angivet af et projekt afvises ved genereringen (valget viser så Tilt, med dets rækker åbne, så de kan sættes til 0). **Shift the tool** åbner **Lateral shift**.

**Do not touch.** På fanen Geometry skal du under **Boundary** vælge **Pick protected**, vælge de flader eller kantkæder, som værktøjet skal holde sig væk fra (en færdigbearbejdet flade, en referenceflade, den fastspændte ende), vælge **Done**, indstille **Clearance** og trykke på **Apply**. Et gennemløb, der ville bringe kuglen, sporene eller skaftet nærmere på et beskyttet element end sikkerhedsafstanden, stopper før det, løftes til tilbagekørselsradiussen og starter igen efter det. Noterne nævner hvert beskyttet element ved navn og angiver, hvor mange strækninger der stoppede ved det. Forbindelsen hen over elementet kontrolleres også: hvis tilbagekørselsradiussen er så lav, at løftet, bevægelsen på tværs eller indstikningen kommer nærmere end sikkerhedsafstanden, afvises operationen med "raise the retract" (hæv tilbagekørslen); hæv **Retract** (og **Clearance**), eller sænk sikkerhedsafstanden. Hver bevægelse kontrolleres derefter mod de beskyttede elementer med hele værktøjet, inklusive værktøjsholderen; en bevægelse, der stadig er for tæt på, afvises, meddelelsen nævner den ved navn, og den kan ikke postprocesseres. Rotationsaksen og styrekanterne bruger stadig hele modellen. Med en **Stock to leave** holder værktøjet en afstand til et beskyttet element på sikkerhedsafstanden plus sletmålet, ligesom i de andre typer. Rotary Parallel virker på samme måde.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Radius for sikkerhedsafstand | 25 over råemnets top, læst som en kuglecentrumradius omkring aksen; den vises som en [cylinder](#height-cylinders-of-the-rotary-kinds) |
| Højder | Radius for tilbagekørsel | fra: forbindelser ved radius for sikkerhedsafstand |
| Gennemløb | Rotationsakse | følger maskinen |
| Gennemløb | Hold snittet væk fra værktøjets spids | Off; Shift the tool åbner **Lateral shift** (0). Tilt the tool kan ikke vælges: denne type har endnu ingen vipning af værktøjet |
| Gennemløb | Sletmål | 0: kuglen følger maskindelen (som i [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Gennemløb | Fremrykdybde (radial) | Ét gennemløb: hele dybden i ét niveau (se [Skæredybde i Rotary Guided](#stepdown-on-rotary-guided)) |
| Gennemløb | Maks. gennemløb | Intet loft; vises, når der er angivet en fremrykdybde |
| Gennemløb | Sideværts fremrykning | Auto: efter kamhøjdeloven; en angivet værdi er den største afstand mellem kuglecentrene i nabogennemløb, ved hver position (gennemløbene er ujævnt fordelt) |
| Gennemløb | Kamhøjde | 0.05: den tilladte kamhøjde mellem gennemløbene |
| Gennemløb | Aksialt vindue | slået fra: hele maskindelen langs aksen; fra og til i mm langs aksen fra nulpunktforskydningens nulpunkt |
| Tilkørsel / frakørsel | Tangentiel ind- og udkørsel | fra: den radiale indstikning ned på hvert gennemløb og det radiale løft væk fra det; til: en radius i mm (2 ved aktivering) |
| Tilspændinger | Tilspænding / indstikningstilspænding / medløbsfræsning | 1200 / 300 / til |

**Værktøjet.** En kuglefræser, en flad skaftfræser eller en torusfræser. Den flade skaftfræser og torusfræseren følger kuglens gennemløb, idet hvert punkt flyttes ud langs sin radial, indtil den virkelige fræser (dens plane endeflade, dens kant eller dens hjørne) hviler på maskindelen. Hver bevægelse mellem to sådanne punkter kontrolleres med den virkelige fræser og deles i kortere stykker, hvor det er nødvendigt. Hvor et gennemløb krydser en plan flade, mens drejeaksen holdes fast, samles stykkerne på én linje igen, så gennemløbet forbliver én lang bevægelse. En torusfræser, hvis sporlængde er kortere end dens hjørneradius, afvises med en meddelelse, der nævner den: kontrollen kan ikke aflæse hjørnet på et sådant værktøj i et gennemløb, der drejer.

> Et program med en flad skaftfræser eller et bull-nose-værktøj **kan endnu ikke postprocesseres**. Kontrollen finder en overskæring med den rigtige fræser, men den måler ikke det materiale, som fræseren efterlader, så postprocesseringen afvises. Brug en kuglefræser til en maskindel, som du vil tage snit i.

Med en flad skaftfræser eller en torusfræser som værktøj afviser operationen følgende og nævner det ved navn:

- en sideværts forskydning;
- et sletmål;
- en fremrykdybde eller et maksimalt antal gennemløb;
- den tangentielle til- og frakørsel;
- **Do not touch**-elementer;
- materiale, der fortsætter forbi en ende af modellen, medmindre det aksiale vindue stopper mindst værktøjsdiameteren plus tolerancen før den ende;
- en føringsvinkel eller sideværts vipningsvinkel (afvises for alle værktøjer i denne type).

Værktøjet står på den radiale linje fra aksen. Føringsvinkel og sideværts vipning er endnu ikke tilgængelige for denne type; et projekt, der angiver dem, afvises med en meddelelse, der nævner dem, og fanen Passes viser så de to vinkler, så du kan sætte dem til 0.

**Tangential lead.** Når den tangentielle til- og frakørsel er slået til, foretager værktøjet ikke længere en indstikning lige ned på starten af hvert gennemløb og løftes heller ikke lige op fra dets ende, hvor disse mærker ville blive siddende på den færdige overflade. Det kører ind langs en halvcirkel med den angivne radius, som møder gennemløbet i gennemløbets bevægelsesretning, og kører ud langs den spejlede halvcirkel. Cirklen ligger i det plan, der dannes af gennemløbet og radialen fra aksen, så den hæver sig fra maskindelen ligesom indstikningen, og værktøjet bevarer sin stilling gennem den: drejeaksen drejer ikke under en til- eller frakørsel. En til- eller frakørsel bruges overalt, hvor værktøjet løftes: ind på det første gennemløb, mellem gennemløbene, hvor et luftmellemrum deler et gennemløb, og ud fra det sidste gennemløb. Hver til- eller frakørsel kontrolleres, før den skrives: den skal holde sig under tilbagekørselsradius (eller sikkerhedsafstandens radius), og ingen del af værktøjet - kuglen, skærdelen, skaftet og værktøjsholderen, hver med sin egen diameter og sin egen flade ende, forøget på alle sider med et eventuelt sletmål (også den flade ende) - må berøre maskindelen noget sted langs indstikningen eller løftet, halvcirklen eller drejningen af et hældet værktøj i fri luft. Til- og frakørslerne kontrolleres mod modellen, ikke mod råmaterialet: en tilkørsel ind i et mellemrum, hvor der stadig er materiale, kører med tilspænding igennem det, ligesom indstikningen ville gøre. En til- eller frakørsel, der ikke består kontrollen, udelades: det gennemløb beholder sin indstikning eller sit løft, og noterne nævner gennemløbet og årsagen. Den sidste note tæller de skrevne til- og frakørsler. En radius, der ikke er over 0, afvises med en meddelelse, der nævner den.

<a id="stepdown-on-rotary-guided"></a>

### Fremrykdybde i Rotary Guided

**Stepdown (radial)** på fanen Passes (mm, tom som standard) skrubber maskindelen i niveauer med de samme styrede gennemløb, som færdigbearbejder den. Niveauerne følger reglen for [Fremrykdybde i Rotary Flow](#stepdown-on-rotary-flow):

- Det første niveau holder gennemløbene uden for en cylinder, der ligger en fremrykdybde inden for den ydre radius af opspændingens råmateriale; hvert niveau derefter holder dem en fremrykdybde længere inde. Det sidste niveau er selve færdigbearbejdningsgennemløbet ved operationens egen **Stock to leave** (eller på maskindelen, når den er 0). Så intet niveau tager et snit mere end en fremrykdybde under niveauet over det, målt radialt.
- **Luft springes over.** En strækning af et gennemløb, der ligger uden for råmaterialet, eller hvor niveauet over allerede har taget snittet, køres ikke med tilspænding. Hvert gennemløb skæres i de delstrækninger, hvor der tages snit i materialet. Mellem to delstrækninger foretager værktøjet en tilbagekørsel langs radialen til forbindelsescylinderen, indekserer og foretager en indstikning langs den næste radial, ligesom mellem to gennemløb. Et niveau, der ikke tager noget snit, udelades, og noterne angiver det. Denne version opfatter råmaterialet som cylinderen omkring opspændingens råmateriale, ikke som det materiale, der er tilbage efter tidligere operationer.
- Hvert niveau kontrolleres mod maskindelen forøget med sletmålet, og hele programmet kontrolleres igen med den virkelige kugle mod maskindelen. Verify fjerner materialet bevægelse for bevægelse, så skaftet og værktøjsholderen på hvert niveau kontrolleres mod det materiale, som de foregående niveauer har efterladt.
- **Do not touch** virker på hvert niveau på samme måde som på færdigbearbejdningsgennemløbet: hvert niveau stopper før et beskyttet element og fortsætter efter det, og hver forbindelsesbevægelse og hver samling mellem niveauer kontrolleres mod elementerne. Et niveau, hvor de beskyttede elementer ikke efterlader noget at tage snit i, udelades, og noterne angiver det.
- Cylinderne for forbindelser og sikkerhedsafstand hæves, hvor det er nødvendigt, så kuglen går fri af materialet. Notes angiver, når de er hævet.
- **Max passes** begrænser antallet af niveauer. Et materiale, der kræver flere niveauer, afvises; der tages aldrig snit i færre niveauer. Den kan kun indstilles sammen med en fremrykdybde: sættes fremrykdybden tilbage til ét gennemløb, ryddes den.
- Noterne angiver fremrykdybden, niveauerne og deres cylindre samt eventuelle udeladte niveauer.
- Et tomt felt giver det samme program som før, og projektfilen skriver ikke nøglerne. Via MCP angiver du `stepdown` og `max_passes` i `params` til `add_operation` eller `edit_operation`.
- En fremrykdybde kræver opspændingens råmateriale og en kugle, der skærer i centrum: hver delstrækning påbegyndes med en indstikning langs radius ned i det materiale, som niveauet over har efterladt. En **Lateral shift** virker sammen med en fremrykdybde; føringsvinkel og sideværts vipning afvises fortsat for denne type, både med og uden en fremrykdybde.
- En fremrykdybde med **Tangential lead** slået til afvises med en meddelelse, der nævner det. En til- eller frakørsel kontrolleres mod maskindelen, ikke mod det materiale, som niveauerne over har efterladt, og dens bue går forbi delstrækningens start: ud over maskindelens ende er det materiale, som intet niveau har taget snit i. Slå den tangentielle til- og frakørsel fra for skrubningsniveauerne; færdigbearbejdningsgennemløbet uden en fremrykdybde kan beholde den. En fremrykdybde, der ikke er over 0, et Max passes under 1 eller et Max passes uden fremrykdybde afvises, når du anvender det eller åbner filen.

**Almindelige afvisninger:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided bearbejder valgte kantkæder - vælg dem i sektionen Geometry); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (kræver en kuglefræser, en flad skaftfræser eller en torusfræser som værktøj); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (sporlængden er kortere end hjørneradien - brug en torusfræser, hvis spor når hele hjørnet); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (et sletmål er endnu ikke eftervist for en flad fræser eller en torusfræser); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (ledekæden vender tilbage langs aksen; vælg en kant, der løber langs maskindelen i gennemløbets retning); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (ledekæden er for kort; vælg en længere ledekæde); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (ledekæderne er uenige ved en aksial position; vælg ledekæder, der følger ét spor, eller ledekæder ved forskellige positioner); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (kuglen ville krydse drejeaksen; brug en mindre kugle); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (en sideværts forskydning kræver en angivet drejeakse); "Rotary Guided: a stepdown needs the setup's stock ..." (en fremrykdybde kræver opspændingens råmateriale); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (hver delstrækning påbegyndes med en indstikning langs radius, og denne kugle skærer ikke i centrum); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (slå den tangentielle til- og frakørsel fra, eller lad fremrykdybden være tom); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (hæv det maksimale antal gennemløb eller fremrykdybden); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes begrænser fremrykdybdens niveauer - angiv stepdown, eller ryd max_passes). På en maskine, hvor drejeaksen har begrænset vandring, afvises et gennemløb, der drejer ud over vandringen, og postprocesseringen blokeres med en meddelelse, der nævner det.

## Fleraksebearbejdning – skrubning

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Visning af skrubningsniveauer med værktøjsakser, der hælder nær vægge.](../../../operation-paths.svg#MultiAxisRough)

**Til:** skrubningen niveau for niveau fra 3D Pocket, bevægelse for bevægelse, med spindlen stillet på skrå, hvor en væg eller et hjørne kræver det, og lodret, hvor en bund ikke kræver andet. Vælg den frem for 3D Pocket, når skaftet eller værktøjsholderen ville nå ind i en dyb væg i lodret stilling.

**Valg:** ingen; den skrubber rundt om hele modellen. Ligesom en [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) på hele modellen rydder den ud til råmaterialets omrids, herunder materiale langt fra silhuetten, og fortsætter hen over åbne udskæringers mundinger uden at efterlade en ryg på størrelse med værktøjets radius. Andre maskindele er fortsat beskyttet af de samme kontroller.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Fremrykdybde | 5 |
| Gennemløb | Sideværts fremrykning / sletmål | 3 / 0 |
| Gennemløb | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Gennemløb | Fremadvipning / sidevipning / maks. vipning | 0 / 0 / 90 |
| Gennemløb | Undgå kollisioner med skaftet | fra |
| Gennemløb | Tolerance | 0.05 (budgettet for verificeringen) |
| Tilkørsel / frakørsel | Indkørsel | Indstikning |

Dens afvisninger er de samme som for 3D Pocket plus kontrollerne af værktøjets stilling ovenfor.

<a id="multi-axis-deburr"></a>

## Fleraksebearbejdning – afgratning

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Snit af et affasningsværktøj, der er vippet ind på en kantbrydning, med den ene flanke i affasningsplanet.](../../../operation-paths.svg#MultiAxisDeburr)

**Til:** kantbrydningen fra afgratningsoperationen [Deburr](@/guide/operations/operations-3d.md#deburr) med værktøjsaksen vippet ind på hver kantbrydning. Den ene flanke af keglen ligger i affasningsplanet, så kanter, som en lodret kegle ikke kan nå, får den samme kantbrydning.

**Valg:** ingen; ligesom afgratningen finder den modellens blotlagte kanter med de samme kantfiltre og den samme størrelse på kantbrydningen. Materialet skal være selve kildemodellen. Opspændingen kan indeholde andre maskindele. Hver bevægelse tjekkes mod dem ved dens egen vipning og også, mens vipningen ændres. Værktøjet styrer ikke uden om en anden maskindel: en bane, der går ind i en, bliver stadig lavet, men verificeringen markerer den, og postprocessoren afviser den. Det samme tjek køres igen ved postning, så en maskindel, som du tilføjer eller flytter senere, også bliver fundet.

En lukket kantsløjfe, der svinger ind mod værktøjet, såsom mundingen af et vindue eller randen af en lomme, skæres hele vejen rundt i ét sammenhængende snit. Ved hvert hjørne drejer værktøjet dér, hvor de to kanters spidslinjer mødes (geringen), ikke ved toppunktet, så både hjørnet og begge ender af hver lige kant får kantbrydningen.

**Værktøj:** en affasningsfræser. En anden værktøjstype afvises ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (afgratning med fleraksebearbejdning lægger keglens sideflade på kantbrydningen – der kræves en affasningsfræser).

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Kantbrydningens bredde | 0.5 |
| Geometry | Mindste kantvinkel | 40 |
| Geometry | Kanter uden for rækkevidde | Skip with note (eller Refuse) |
| Gennemløb | Aksetilstand | 5-akset vipning (eller 4-akset drejeakse, A om X) |
| Gennemløb | Fremadhældning / bagudhældning / maks. vipning | 0 / 0 / 30 |
| Gennemløb | Beskyttelse af skaft og værktøjsholder | Altid slået til |

Vipningsgrænsen, fremadhældningen og bagudhældningen er hver begrænset til 0 til 85 grader, og 0 er tilladt. En værdi uden for området afvises med feltnavn, område og værdi, for eksempel "max_tilt_deg must be from 0 to 85 degrees (got 86)". En samlet hældning, forskellen mellem fremadhældning og bagudhældning, over vipningsgrænsen afvises med de tre værdier. MCP `list_operation_types` angiver området for de tre felter.

**Rækkevidde.** Her måles den maksimale vipning fra kantens naturlige orientering, og fremadhældningen minus bagudhældningen skal holde sig inden for den. En kant uden nogen fri orientering inden for den maksimale vipning er uden for rækkevidde: **Skip with note** udelader den og bryder de andre, **Refuse** stopper operationen. Keglen, skaftet og værktøjsholderen tjekkes mod maskindelen ved hver orientering. Når kanter er blotlagt, men ingen orientering når nogen af dem, afvises operationen med "no pose reaches the picked edges" (eller de blotlagte kanter inden for det programmerede vindue). Meddelelsen angiver den maksimale vipning, antallet af segmenter uden for den og antallet, der blokeres af skaftet, værktøjsholderen eller keglen, hver med sit første sted. Hæv **Max tilt**, brug Axis5, brug et værktøj, der når længere ud fra sin værktøjsholder, eller bryd disse kanter i en anden opspænding.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
