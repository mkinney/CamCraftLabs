+++
title = "Operationer til 2D-fræsning"
description = "Ét afsnit for hver type 2D-fræsning og hulbearbejdning: hvad den bruges til, dens vigtigste indstillinger og standardværdier, hvad den vælger, og de afvisninger, du mest sandsynligt vil støde på."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side er opslagsværket for typerne i grupperne **Milling 2D** og **Drilling** på båndet [operationer](@/guide/operations/_index.md) (se [Sondemåling](@/guide/operations/operations-probing.md) vedrørende Probe). Se den side om selve fanerne, og hvad et klik vælger; se [Sådan læses en afvisning](@/guide/reference/refusals.md) om, hvad en afvisning generelt betyder.

Længder er i mm (tommer i et tommedokument), tilspændinger i mm/min (in/min). Standardværdierne herunder er det, en nyoprettet operation starter med: tilspænding 1200, tilspænding ved indstikning 300, medløbsfræsning slået til, sikker højde 25 over råemnets overside, top ved modellens top, bund ved modellens bund, fremrykdybde 5, sideværts fremrykning 3 og, hvor en type har et, et tilbagekørselsplan 10 over råemnets overside. En operation, der har fået ændret type, beholder de tal, den allerede havde. Lomme, 2D Adaptive og 2D Offset sætter skruelinjen til indkørsel til 0.4 x værktøjsradius, når de oprettes med et værktøj.

Hver type kontrollerer sit værktøj. Planfræsning, Kontur, Lomme, Adaptive, Offset, Not, Trochoidal not, Cirkulær og Udboring skærer med en plan skaftfræser eller en hjørneradiusfræser; en Not med en **Floor radius** (en not med rund bund) skærer med en skaftfræser med kugleende; Trace og Engrave kan bruge enhver fræser eller et konusværktøj; V-Carve kan kun bruge en affasningsfræser (V-bit); Not-modslip (Slot Undercut) kan kun bruge en T-notfræser, kilenotfræser, svalehalefræser eller lollipop-fræser. Et forkert værktøj afvises med en meddelelse, der nævner det ved navn ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), og et dokument uden et egnet værktøj får besked om at føje et til værktøjsbiblioteket.

Brug Ctrl+klik til at opbygge et valg af features ud fra flere kanter. CamCraft accepterer den første kant, også når den kant alene ikke kan definere et område; **Generate** kontrollerer det færdige valg. En aktiveret række til begrænsning (Boundary) accepterer flader og kanter uanset værktøjslinjens valgtilstand. Dens åbne begrænsning kan indeholde separate kæder, som bevarer området mellem dem. Kæder, der krydser, berører hinanden eller er tvetydige, afvises; Kontur kører stadig på én åben begrænsningskæde. Include- og Exclude-begrænsninger skal fortsat være lukkede. En Include- eller Exclude-begrænsning kan også være en lukket kæde eller et helt lag fra en placeret DXF-skitse. En åben kæde dér afvises med en meddelelse, der nævner den ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

En begrænsning begrænser banen, ellers bliver den afvist. På en rydningsoperation som 2D Pocket (lomme) gælder, at en Include, der ligger helt inden for det allerede bearbejdede område, "adds no area, so it limits nothing" og afvises med en meddelelse, der nævner den, når du genererer: Hvis snittet skal holdes inden for den sløjfe, skal du i stedet angive den som **Boundary**. En begrænsning, der ses fra kanten langs operationens værktøjsakse, afgrænser intet areal dér, og den afvises, når du angiver den. En værktøjsbane, der er gemt før denne regel, vises én gang som **Stale** og genereres igen.

På **Geometry > Boundary > Tool** flytter **Inside boundary offset** den valgte kant eller fladesløjfe, før værktøjets begrænsning anvendes: En positiv værdi udvider området udad, og en negativ værdi formindsker det. **Outside boundary offset** flytter kun grænsen mod råemnet for en åben begrænsning; den valgte kant bliver, hvor den er. For eksempel trækker en værdi på -2 mm i Outside boundary offset gennemløbene i luften 2 mm indad uden at flytte kanten på maskindelens side. Et lukket område har ingen yderside, så den indstilling har ingen virkning dér. Begrænsninger, der krydser eller er tvetydige, afvises stadig; ret valgene i stedet for at tilføje en forskydning.

Blå viser operationens bevægelse; stiplet orange viser tilkørsel og tilbagekørsel; grå viser emnet. Disse skematiske figurer er ikke genererede NC-baner og har intet målestoksforhold.

<a id="dxf-profiles"></a>

## DXF-profiler

En DXF-profil hører til råemnet i en opspænding; den er ikke en massiv model. Se [Placér en DXF-profil](@/guide/set-up/setups.md#place-a-dxf-profile). En 2D-operation kan angive profilen som sin kilde. **2D Contour, 2D Chamfer, Trace, Engrave, Not, Trochoidal not, 2D Pocket, 2D Adaptive og 2D Offset genererer ud fra valgte kæder eller lag.** Andre 2D-typer, herunder planfræsning, afviser med en meddelelse, der nævner dem ved navn, og efterlader ingen værktøjsbane. 2D Contour, 2D Chamfer, Trace og Engrave genererer også ud fra en hel profil. Affasning kræver lukkede tegnede kæder: En åben tegning angiver ingen materialeside. Hvis du vil lave en affasning på en åben kant på maskindelen, skal du i stedet vælge kanten på modellen; en åben modelkant får sin side fra væggen under den. Kontur, Trace og Engrave understøtter også åbne kæder med deres egne begrænsninger. En hel profil afvises som kilde til 2D Pocket (lomme), Adaptive og Offset. Vælg i stedet de ønskede lukkede kæder eller et lag. Not og Trochoidal not kræver ét valgt notomrids eller én valgt centerlinje, ikke hele profilen. Én operation skærer én kæde: Opret én operation for hver not i et lag. En centerlinje kan være lige eller buet (linjer og tangentielle buer, se Not nedenfor). En lukket kæde læses altid som et notomrids, aldrig som en centerlinje. Wire Contour (tråd), uden for gruppen for fræsning, understøtter én valgt lukket kæde, som skal bestå operationens kontroller af tråd og råemne. En profil har ingen top eller bund fra en model: Brug råemnet eller faste højder som reference. Vippede 3+2-operationer på profiler afvises.

For [2D Chamfer](#2d-chamfer) (affasning) giver en tegnet kæde ikke tilladelse til at affase en maskindel, der skal bevares. Kontrollen af overlapning for hele valget bruger de samplede områder med den margin for kurver og raster, der er beskrevet nedenfor. Det er ikke en nøjagtig skæringstest for de oprindelige kurver. Identiske kæder og indlejrede kæder med fælles begrænsning afvises også. Disse kontroller anvendes før generering ved enhver spidsforskydning og materialeside, herunder Auto. Samplede områder, der er adskilte, strengt indlejrede, berører hinanden med en kant eller berører hinanden i et punkt, kan stadig komme i betragtning, forudsat at de består kontrollerne nedenfor af side, værktøj og friplads til forskydningen. Analytisk indlejrede kurver, der ligger tættere på hinanden end deres samplingsfejl, kan få samplede begrænsninger, der krydser hinanden, og blive afvist. Meget små rastereffekter kan også gøre en reel berøring til en afvisning på grund af sammenfaldende begrænsninger; dette er ikke en garanti for, at enhver ægte berøring eller indlejret kurve vil kunne genereres.

## Bundovermål

På **Heights** i **Face**, **2D-kontur** (kontur) eller **2D-lomme** (lomme) kan du indstille **Bundovermål** for at justere det sidste snitniveau i bunden. En positiv værdi efterlader materiale over **Bottom Z** eller **Cut Z**. En negativ værdi skærer under denne højde, hvis kontrollerne af maskindel, råemne og emneholder tillader det. Nul bevarer de sædvanlige snitniveauer. **Stock to leave** angiver stadig det radiale overmål på væggen. CamCraft afviser et sidste niveau, der ligger på eller over operationens **Top Z**. Ved et overmål forskelligt fra nul i **Face** skal du slå **Stage down to Cut Z** til og indstille **Top Z** og **Stepdown**. **Top Z** giver CamCraft en udtrykkelig grænse for det sidste snit. For **Face** i et enkelt plan uden **Top Z** skal **Bundovermål** stå på nul.

Ældre projekter og snitopskrifter uden gemt **Bundovermål** (bund) indlæses med nul. Et bibliotek, der indeholder et overmål forskelligt fra nul, bruger version 2 af snitopskrifter. En ældre CamCraft afviser hele biblioteket, så længe en opskrift i det har et overmål forskelligt fra nul. Et bibliotek, hvor alle overmål er nul, bruger version 1.

## Planfræsning

<!-- catalog:examples:start -->
**Eksempler**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Parallelle gennemløb til planfræsning hen over råemnets overside, set ovenfra.](../../../operation-paths.svg#Face)

**Formål:** at fjerne råmaterialet over maskindelen, normalt som den første operation. En ny planfræsning tager snit fra råemnets overside ned til toppen af maskindelen, i trin. Start og udkørsel er **Automatic**. I den åbne gruppe **Geometry** skriver **Pick start** eller **Pick exit** og et klik på maskindelen eller råemnet punktet; generatoren fastgør det til et hjørne på fladen. **Type X Y** starter fra det automatiske hjørne. Vælg den frem for en lomme, når området, der skal ryddes, er hele råemnets overside og ikke et område inde i maskindelen.

**Valg:** ingen påkrævet. Som standard udføres planfræsning af hele råemnets omrids; valg begrænser den til et mindre område.

Når du vælger en flade, viser højdeforklaringen i visningsvinduet en række **Picked face** under **Cut**: fladens højde og råemnet over den. Rækken ændrer ingen højde. Hvis valget ikke giver et plan, angiver rækken hvorfor, og hvad du skal vælge i stedet. For eksempel har et "open body" et hul i sit gitter: Reparér gitteret, eller vælg en flade på et lukket legeme. I en smal visning bruger rækken to linjer eller viser kun højden eller årsagen.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Cut Z | modellens top + 0 (råemnets overside + 0, når der ikke er indlæst en maskindel) |
| Højder | Trinvist ned til Cut Z (Top Z, fremrykdybde) | til: Top Z tom (fra råemnets overside), fremrykdybde 0.5 mm |
| Højder | Bundovermål | 0 |
| Gennemløb | Sideværts fremrykning (Y-afstand) | 3 |
| Gennemløb | Huller | Løft over (eller snit hen over luften, løft over øer; snit lige igennem) |
| Gennemløb | Gennemløb starter ved | Auto, bruges ikke: rækkerne går fra kant til kant, så der er ingen rækkefølge indefra eller udefra |

På **Passes** skal du slå **Arc turns at row ends** til for at afrunde vendingerne mellem rækkerne ved planfræsning. Med **Arc radius = half the row spacing** er vendingen en halvcirkel, hvor der er plads til den. Hvis du vil angive en mindre **Arc radius**, skal du fjerne markeringen i det afkrydsningsfelt. Hvor der er plads, forbinder CamCraft to kvartcirkelbuer med en lige bevægelse uden for planfræsningsområdet.

**Do not touch** findes under **Geometry > Boundary > Boundaries**. Vælg **Pick protected**, vælg modelflader eller kantkæder, og vælg derefter **Done** og **Apply**. **Clearance** lægger plads til omkring hele værktøjets sammensatte enhed (skær, skaft og holder). Planfræsningsrækkerne stopper før de beskyttede elementer, når hvert niveau stadig har sikker plads; materialet dér bliver ikke planfræset. Når et beskyttet element blokerer et eller flere lavere planfræsningsniveauer, så planfræsningen ville stoppe over **Cut Z**, afviser CamCraft operationen og nævner den ved navn (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) i stedet for at stoppe for tidligt med kun en bemærkning. Når intet niveau har sikker plads til planfræsning, afviser CamCraft med `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Beskyttede elementer forbliver fremhævet, mens operationen er valgt.

**Den største sideværts fremrykning.** En planfræsning afviser en sideværts fremrykning, der er bredere, end dens værktøj rydder i én række: en kam af ubearbejdet materiale ville blive stående mellem to rækker. En skaftfræser rydder sin diameter. En torusfræser rydder sin flade del, det vil sige diameteren minus to hjørneradier: en 10 mm torusfræser med en hjørneradius på 1 mm kan højst have 8 mm. En planfræser med vendeskær rydder sin skærediameter ved spidsen (DC) minus to næseradier, ikke den større diameter øverst i dens snit: en 45 graders fræser med DC 50 og en næseradius på 0.8 mm kan højst have 48.4 mm. En ny planfræsning starter med 3 mm for hvert værktøj, så angiv en mindre sideværts fremrykning for en 2 mm skaftfræser. En planfræsning, der kun kræver én række, læser ingen sideværts fremrykning.

**Det, den flade del ikke når.** En torusfræser eller en fræser med en indstillingsvinkel efterlader materiale over Cut Z, hvor dens flade del ikke når: langs en væg, langs kanterne af en flade, der er bredere end den flade del og kun tager én række, og ved siden af et overbroet hul. Operationen vises så som ufuldstændig, og dens note angiver størrelsen: bredden af et bånd, højden og bredden af en hjørneryg eller arealet ved siden af hullerne. En flad skaftfræser efterlader ingen sådan ryg.

**Almindelige afvisninger:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (den sideværts fremrykning efterlader bånd, som værktøjet ikke kan nå); "staged facing needs a positive stepdown" (trinvis planfræsning kræver en positiv fremrykdybde); "Top Z (first cut level) is below Cut Z" (det første snitniveau ligger under snitdybden); "clearance plane not above the first cut level" (planet for sikkerhedsafstand ligger ikke over det første snitniveau); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (planfræsningen kan ikke nå ned uden at komme for tæt på beskyttede elementer).

<a id="2d-contour"></a>

## 2D-kontur

<!-- catalog:examples:start -->
**Eksempler**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Set ovenfra: én forskudt profil, der følges rundt om en væg.](../../../operation-paths.svg#Contour)

**Til:** én væg, indvendig eller udvendig, der følges i en række niveauer: profiler, fremspring og boringer. Vælg den frem for en lomme, når kun væggen skal bearbejdes.

**Valg:** flader eller lukkede kantkæder til væggen; en åben kæde kan tilføjes som en åben begrænsning.

**Siden Contour.** 2D-kontur har en side med én kolonne, ikke faner. Et statusfelt øverst viser ét statusord: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** eller **Blocked**. Nedenunder indeholder seks foldbare grupper indstillingerne: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** og **Accuracy and output**. En foldet gruppe viser en oversigt på én linje over sine værdier, og en gruppe med et problem viser et advarselsmærke. Hver højderække (**Clearance**, **Retract**, **Top**, **Bottom**) viser under sig sit resultat som Z i opspændingens nulpunktforskydning; hvor der ikke kan angives et Z i nulpunktforskydningen (et drejet eller vendt WCS eller et WCS med maskindelen i spindlen), viser den verdens-Z og oplyser hvorfor. **Generate**, **Apply** og **Close** findes nederst på siden; **Rename**, **Clear toolpath**, **Discard edits** og **Delete operation** findes i sidens menu med flere valg.

**Finish in this operation** (gruppen Passes) udfører en sekvens af færdigbearbejdningssnit efter skrubgennemløbet. Når den er slået fra, har operationen ingen færdigbearbejdningspost. Når den er slået til, starter den med en **Finish allowance** (`A`) på 0.25 mm (det radiale materiale oven på **Stock to leave** `S`, som færdigbearbejdningsgennemløbene fjerner), **Finishing passes** (`N`) 1 (1 til 64) og **Spring passes** 0 (0 til 4).

- **Radiale bånd:** skrubbåndets snit ligger ved `S + A`, hvert færdigbearbejdningsgennemløb `i` (`1..=N`) går i snit ved `S + A * ((N - i) / N)`, så det sidste færdigbearbejdningsgennemløb ender ved `S`, og hvert fjedergennemløb gentager den sidste bane langs væggen ved `S`. Det endelige **Stock to leave** (`S`) bliver tilbage på væggen og bunden. For eksempel giver `S = 0` mm, `A = 0.30` mm, `N = 2` og `1` fjedergennemløb båndenes overmål `0.30, 0.15, 0, 0` mm: skrubbåndet efterlader `0.30` mm, færdigbearbejdningsgennemløb 1 efterlader `0.15` mm, færdigbearbejdningsgennemløb 2 går i snit til `0` mm (`S`), og fjedergennemløbet gentager den bane langs væggen ved `0` mm. Med `S = 0.10` mm og samme `A`, `N` og fjedergennemløb er hvert bånd `0.10` mm større (`0.40, 0.25, 0.10, 0.10`), og der bliver `0.10` mm sletmål tilbage; færdigbearbejdningsovermålet `A` er materialet mellem skrubbåndet og `S`, ikke det endelige sletmål.
- **Finish feed:** **Override finish feed** (gruppen Tool) kopierer den aktuelle tilspænding i **Feed** til **Finish feed**, når den slås til, og holder den derefter uafhængig af senere ændringer af **Feed**; hvis den slås fra, arver færdigbearbejdnings- og fjedergennemløbene igen **Feed**. Den tilsidesatte værdi bliver i operationen, mens sekvensen er slået fra.
- **Ind- og udkørsler, tilbagekørsler og afvisninger:** hvert bånd genbruger operationens indstillinger for ind- og udkørsel, og mellem de radiale bånd sker der tilbagekørsel til planet for sikkerhedsafstand. De eksisterende begrænsninger for fræserkorrektur (G41/G42) gælder, og hvis et senere bånd ikke kan skæres med et rent snit, afvises operationen, og den nævnes ved navn.
- **Hvornår en separat operation skal bruges:** brug separate operationer til skrubning og sletning, når færdigbearbejdningen kræver et andet værktøj eller en anden indkørselsstrategi, og brug et separat sletgennemløb med **2D-lomme** til rydning af lommens areal i stedet for at gentage en bane til arealrydning. Apply sender værdierne gennem den samme redigering, der kan fortrydes, som MCP, og en ugyldig værdi afvises og nævnes ved navn.

For en placeret DXF-profil har hver åben skitsekæde et valg mellem **Centerline**, **Left** eller **Right** under **Per-chain overrides**. Left og Right placerer værktøjets centrum én fræserradius plus **Stock to leave** fra kæden. Den første primitiv i importrækkefølgen, der hører til kæden, bestemmer dens retning. Direkte elementer kommer før udfoldede INSERTs; en bloks egne elementer kommer før indlejrede INSERTs. Spejling udføres før dette valg. Primitiver med blandede retninger har ikke én samlet tegnet retning, så kontrollér de oplyste endepunkter og forhåndsvisningen. Left og Right bruger denne retning efter **Reverse**; hvis operationens indstilling for medløb ændres, ændres skæreretningen, ikke den valgte fysiske side. Centerline bevarer den hidtidige kørsel på kæden. Et udtrykkeligt valg af Left/Right har forrang for operationens indstilling Side for den kæde. Lukkede skitsekæder beholder deres valg Auto, Inside og Outside.

Når geometri vælges igen, eller kilden ændres, fjernes de nedarvede Left/Right-valg for kæder, der ikke længere er valgt; Undo gendanner kilden og dens valg samlet. Gamle inaktive rækker med Inside/Outside eller Reverse har ingen virkning. En udtrykkeligt angivet Left/Right-række skal nævne en valgt åben kæde; ellers afvises den og nævnes ved navn, også efter åbning af et projekt. Hvis den valgte profil ikke kan læses, beholder CamCraft dens valg og melder læsefejlen i stedet for at slette dem uden besked.

MCP bruger den samme indstilling i `set_operation_geometry`: et `sketch_chain`-valg kan indeholde `"side":"left"` eller `"side":"right"` med valgfrit `"reverse":true`. Udelad `side`, eller angiv `null`, for en åben centerlinje. For en åben skitsekæde returnerer `list_features` `drawn_start` og `drawn_end` i verdenskoordinater. Vælg Left/Right set fra `drawn_start` mod `drawn_end`, og anvend derefter Reverse. Begge felter er null for en lukket kæde. De ældre felter `start` og `end` beholder deres kanoniske rækkefølge af hensyn til eksisterende klienter og uændret kørsel på centerlinjer uden angivet side; de angiver ikke tegningsretningen. Inside/Outside på en åben kæde og Left/Right på en lukket kæde afvises, og kæden nævnes ved navn. Disse valg pr. kæde ændrer ikke indstillingerne for materialeside under **Boundaries** og gælder ikke for 2D-affasning.

En skitsekæde med valgt side, som berører sig selv, løber tilbage ad sig selv eller har en foldet forskydning, afvises, og kæden nævnes ved navn. Dens hovedkørsel, indstikning, ind- og udkørsler og forlængelser af disse skal i skæredybden holde en afstand på fræserradius plus **Stock to leave** til de valgte lukkede vægge og de åbne vægge med valgt side. Den tilladte strejfning er den mindste af 0.01 mm og halvdelen af den forskydning; faktisk berøring afvises stadig. En ind- eller udkørsel, der krydser et andet ben af den væg, afvises, selv i opgaver, der kun har et råemne og ingen emnemodel. Baner for lukkede kæder kontrolleres også mod de åbne vægge med valgt side, herunder deres højde for kildens overside, når den føres med ind i snittet. En afvisning nævner væggen og den kæde, der skæres, eller oplyser, at det er en gruppe, når flere lukkede sløjfer skæres i ét gennemløb. Åbne centerlinjer uden angivet side er ikke vægge og beholder deres ønskede bevægelse, men deres endelige snit skal også holde fri af en væg med valgt side i samme operation. Brug en separat centerlinjeoperation til en tilsigtet krydsning. Uden en åben kæde med valgt side er adfærden uændret. Centerlinjer uden angivet side beholder også deres hidtidige afvisningsmeddelelser. Holdetappe og valg af kildens start-/udkørselspunkt afvises også for den kørsel. De eksisterende kontroller for styrings-/slidkorrektur på åbne kæder gælder stadig; ind- og udkørsler, dybdeniveauer, indkørsler og forbindelsesbevægelser beholder deres hidtidige adfærd. Kontrollér forhåndsvisningen og den genererede bane, før du postprocesserer.

Disse ekstra vægkontroller bruger kordetilnærmelser, ikke den nøjagtige afstand til kurven. CL-buer kræver en pilhøjde på 0.001 mm for korden; punktprøver på DXF-kæder kræver 0.0001-0.0005 mm, afhængigt af operationens tolerance. Hver sampler begrænser en bue til højst 1024 segmenter. Når de krævede fejlgrænser opnås, kan den faktiske sikkerhedsafstand være omkring 0.0015 mm mindre end det samplede resultat ud over den tilladte strejfemargen. På en meget stor bue kan samplerens begrænsninger gøre dens korder mindre nøjagtige. Kontrollen kræver da mere sikkerhedsafstand, så denne grænse stadig holder. En lodret indkørselsbue (XZ eller YZ) kan blive afvist lige over materialet, inden for to gange dens egen kordefejl. Hvis korderne på en åben kæde med valgt side afviger for meget til at kontrollere dens egen kørsel, afvises kæden med angivelse af dens navn. Del den kurve op i kortere buer. En lukket kæde afvises ikke alene af den grund, kun når et snit med valgt side kommer tæt på den.

Hvis den importerede geometri, lagene eller tegnerækkefølgen i en kildetegning ændres, bliver en operation med en Left/Right-kæde forældet. Det gælder også kæder, du ikke har valgt, og ændringer, der bevarer alle kæde-id'er. Generér den igen.

Med **Do not touch** viser forhåndsvisningen stadig den nominelle kørsel. Den læser de beskyttede elementer for at svare til genereringens afgørelse; Generate kontrollerer den skærende bane, der er tilbage, efter at de beskyttede områder har beskåret den. I en opspænding med en skråtstillet nulpunktforskydning kan forhåndsvisningen vise en kørsel, som Generate afviser.

| Gruppe | Indstilling | Standard |
|---|---|---|
| Geometry | Side | Auto (Inside, Outside); Auto kan ud fra de valgte ringe ende med Inside og oplyser det |
| Højder | Tilbagekørsel (mellem gennemløb) | råemnets top + 10 |
| Højder | Fremrykdybde | 5 |
| Højder | Bundovermål | 0 |
| Gennemløb | Sletmål | 0 |
| Gennemløb | Holdetappe: antal / bredde / højde | 0 / 5 / 1 |
| Tilkørsel / frakørsel | Tilkørsel/frakørsel | Linear, længde 8 (None, Arc, Tangential, Perpendicular) |
| Tilkørsel / frakørsel | Indkørsel | Indstikning, skruelinjeradius 1 |
| Nøjagtighed og output | Tolerance | 0.01 |

En holdetap må ikke være højere end snittet. Når holdetappe er slået til, afvises en holdetaphøjde over snitdybden (Top Z minus Bottom Z) med angivelse af navnet, for eksempel "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", så et hop over en holdetap aldrig kan komme op over planet for sikkerhedsafstand.

**Holdetappenes placering.** Som standard fordeles holdetappene jævnt rundt om hver lukket ring. Hvis hver holdetap skal placeres der, hvor opgaven kræver det, angives dens position som et X/Y-punkt på modellen: på MCP `edit_operation` med `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (antallet skal være lig med antallet af positioner); projektfilen gemmer dem under `picks.tabs`, og en sådan fil gemmes som version 104, så en ældre CamCraft afviser den i stedet for at fordele holdetappene jævnt. Siden Contour viser indtil videre kun antallet af holdetappe. Hver position hører til den lukkede ring, der er nærmest - vælg på væggen eller ved siden af den, inden for halvanden værktøjsdiameter plus sletmålet fra fræserens bane - og der centreres én holdetap dér. Hver ring, som holdetapantallet ville give holdetappe - hver ring, der skæres under holdetappens top, og på en kontur af hele modellen ringene i alle dybdebånd - skal have mindst én position: en ring uden position kunne skære sin maskindel fri, så konturen afvises, og afvisningens placering markerer den ring. Kun en ring, hvor der ikke er plads til nogen holdetap, bliver stående hel under holdetappens top, ligesom med holdetapantallet. En afvisning angiver en holdetap med dens nummer på listen. Holdetappen følger samme regel som en optalt holdetap: dens bredde plus værktøjsdiameteren efterlades uskåret under holdetappens top, bredere hvor et hjørne eller en til- eller frakørsel kræver det for at holde bredden, og den flyttes aldrig. En position, hvor reglen ikke kan overholdes, afvises med angivelse af navnet, og der skæres intet: uden for alle ringe, to holdetappe, der overlapper eller vokser sammen til én, en holdetap, der er længere end sin ring, en ring, der ikke skæres under holdetappens top, en holdetap, som et andet snit skærer ind i. Et startpunkt sammen med angivne positioner, en skråtstillet (3+2) kontur, en DXF-skitsekilde, åbne forløb og **Do not touch**-elementer afviser indtil videre angivne positioner; valg af dem i visningsvinduet og en liste på siden Contour kommer i næste trin.

**Side Auto på en valgt ring** aflæser maskindelen i ringens eget niveau. Den ser lige under toppen og lige over bunden af de valgte elementers højdeområde og undersøger, hvilken side der har materiale. Snittet ved kanten af en blind boring tages derfor indefra, selv om boringens bund udfylder maskindelens omrids set ovenfra. Hvis de to niveauer er uenige, eller der er materiale på begge sider, afviser Auto med angivelse af navnet: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Indstil da selv Side. Hvis intet niveau viser materiale på nogen af siderne (en maskindel i plade), afgør maskindelens omrids det.

En valgt ring, hvis valgte side ligger inde i maskindelen i alle niveauer, afvises også, i stedet for at der kun skæres i luften i det øverste plan. Det gælder for eksempel Outside på en hulvæg: meddelelsen angiver ringen, maskindelens top og løsningen: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". En Contour af hele modellen er uændret. Hvor en Contour af hele modellen efterlader råemnemateriale stående mellem de områder, der bearbejdes langs to omrids, angiver en note stedet og højden ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Værktøjsbanen er den samme; fjern det materiale med en lomme, eller kontrollér, at væggen kan blive stående.

Et åbent forløb, der er valgt på en maskindel, tager sit snit på luftsiden, forskudt med værktøjsradius plus sletmål. For et forløb, der i stedet er valgt på råemnet, vælger **Side** forskydningen: Inside går ind mod råemnet, og Outside går væk fra det. Auto går væk fra maskindelen; det kræver en maskindel, hvor siden er entydig i alle niveauer. En tvetydig side afvises. Kontrollér den genererede bane, før du postprocesserer. CamCraft afviser et åbent forløb, hvis luftside skifter, eller hvis forskydning giver snit i den maskindel, der skal bevares. Et forløb med maskindelen som kilde uden materiale fra maskindelen ved siden af beholder en kørsel på midterlinjen, og banens noter oplyser det.

Slå **Arc turns at corners** til på **Passes** for at afrunde hjørner, der drejer ud mod luften. Hjørner, der drejer ind mod maskindelen, forbliver skarpe, og banens noter angiver dem. **Arc radius = tool radius** er den automatiske indstilling. Fjern markeringen for at indtaste en **Arc radius**.

En indvendig **Ramp**-indkørsel går ned langs tilkørslen og ringen med indkørselsvinklen. En indkørselsvinkel, der ikke er angivet, betyder 3 grader, uafhængigt af forbindelsesvinklen. Hvis der er for lidt plads til den rampe, oplyser banen, hvad den bruger i stedet, og bruger indstikningens tilspænding. Læs de genererede noter om indkørslen.

På en udvendig kontur går **Ramp** også ned langs tilkørslen og ringen til hvert niveau. **Helix** bruger den samme rampe, ikke en cirkelbevægelse i skruelinje; en note til banen forklarer erstatningen én gang. Standardvalget **Plunge** er uændret. Hvor der står holdetappe i niveauet, eller tilkørslen og ringen er for korte til rampevinklen, bruger banen i stedet et strejfende dyk ved tilkørslen og angiver årsagen. Kontrollér disse noter og den genererede nedkørsel. Dette lover ikke en rampe mellem alle ringe i samme dybde.

En **Arc**-indkørsel på en udvendig kontur går ned ved siden af væggen på en bue, der ender i retningen af det første snit. Ilgangen stopper i **Plunge height** over råemnets top (2 mm som standard), som ved de andre indkørsler. Værktøjet går derefter ned til buens start med indstikningens tilspænding. Hele buen køres med skæretilspændingen, også dens stejle første del. Indstil **Entry feeds > Ramp / helix / arc feed** for at gøre buen langsommere.

En rampe over en krum eller bueformet tilkørsel bliver i tilkørslens frie luft, når der er plads til faldet dér, og kører kun på ringen, når tilkørslen er tom eller for kort. Rampens buestykker skrives som buer i skruelinje med operationens tolerance, ikke som mange korte lige korder; rampevinklen holder på begge. Dette erstatter den tidligere rampe, der fortsatte ind på væggen.

Med korrektur i styringen eller slidkorrektur (**In control (G41/G42)** eller **Wear (G41/G42)** under **Accuracy and output > Cutter compensation > Compensation**) afvises Ramp- og Helix-indkørsler (**Entry > Type**) eller niveauskift (**Linking > Level to level**) med angivelse af navnet (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Da rampen går ned langs tilkørslen og ringen, før G41/G42 kobles ind, gælder styringens register for fræserradius eller slid ikke for denne nedkørsel, som derfor kan skære ind i den færdige væg. Brug **Plunge** eller **Arc** til indkørsel og niveauskift, eller skift til korrekturen **In computer**; fjern ikke kontrollen af korrekturen for at få en bane.

**Styringskorrektur og slidkorrektur på en åben kontur.** **In control** og **Wear** virker også på en åben kontur, hvor materialesiden er kendt: en skitsekæde sat til Left eller Right, en åben begrænsning med indeslutningen Inside eller Outside og et åbent kantforløb valgt på en maskindel med materiale ved siden af. En åben centerlinje har ingen væg at forskyde i forhold til og afvises fortsat, idet meddelelsen nævner den: en skitsekæde uden angivet side, en åben begrænsning på sin centerlinje (indeslutningen On) eller et forløb uden maskindelens materiale ved siden af. Vælg **In computer** til disse. G41/G42 aktiveres på vej ind, og G40 annullerer på vej ud, så til- og frakørslerne skal have plads: en Perpendicular- eller Linear-bevægelse på mindst værktøjsradius i længden eller, med en Arc- eller Tangential-bevægelse, en forlængelse **Before lead-in** og **After lead-out** (**Lead in / Lead out > Extensions**) på mindst værktøjsradius hver. En Linear-bevægelse går forbi de åbne ender ud i det fri, hvor der ikke er materiale, så en smal åben not stadig kan have indkørsel og udkørsel på parallelle spor. Holdetappe, hjørneafrundinger, **Overlap past the start**, forbindelser, der holder værktøjet nede, indkørsler med Ramp (rampe) og Helix (skruelinje) og vippede (3+2) opspændinger afvises fortsat under styringskorrektur eller slidkorrektur, og det samme gælder en beskæring fra **Do not touch** og et indvendigt hjørne eller en bue, der er for snæver til fræseren i tilstanden med korrektur i styringen.

<div class="guide-pair">

![2D-konturværktøjsbane uden tilkørsel med indstikning direkte på emnets hjørne](../../../images/guide/op-2d-lead-before.png) *Før: Med Lead sat til None sker indstikningen direkte på konturen.*

![2D-konturværktøjsbane med en bueformet tilkørsel på seks millimeter, der krummer tangentielt ind i væggen](../../../images/guide/op-2d-lead-after.png) *Efter: Den bueformede tilkørsel går tangentielt ind fra et område, der er fri for materiale.*

</div>

**Almindelige afvisninger:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (boringen er smallere end værktøjet - skift Side til Outside, eller vælg et mindre værktøj); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (kan ikke tage et snit i mellemrummet: det er smallere end værktøjets diameter); "a Contour's open boundary must be an open chain" (en konturs åbne begrænsning skal være en åben kæde); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (korrekturen kan ikke bruges med den valgte indkørsel eller niveauovergang).

2D-kontur tager **Do not touch**-flader og -kanter (gruppen Geometry, **Boundaries**). Hele værktøjet holder sig fri af dem i snit, til- og frakørsler, forbindelser og indstikninger. Et snit, der ikke kan holde sig fri, afvises, og meddelelsen nævner det.

**Slettesekvens.** Når **Finish in this operation** er slået til (gruppen Passes), udfører konturen en slettesekvens på valgte lukkede ringe, på valgte åbne forløb og på kilderne hele modellen og råemne. Skrubbåndet tager sit snit ved sletmålet plus **Finish allowance**. Færdigbearbejdningsgennemløbene rykker derefter i lige store trin tættere på væggen, indtil der er nået ned til sletmålet, og hvert efterløbsgennemløb skærer ved sletmålet. Bunden forbliver ved sletmålet i alle bånd. Skrubbåndet skærer med **Feed**; færdigbearbejdningsbåndene og efterløbsbåndene skærer med **Finish feed** eller med Feed (tilspændingen), når der ikke er angivet en tilsidesættelse, og tilspændingen ved til- og frakørsel følger tilspændingen for deres bånd. Hvert bånd planlægges på ny med sine egne til- og frakørsler og dybdeniveauer, og værktøjet løftes til sikkerhedsafstandsplanet mellem båndene. Ét radialt bånd skæres helt færdigt, med alle dets ringe, forløb og dybdeniveauer, før det næste bånd starter. Et bånd, der ikke kan skæres, får operationen til at blive afvist, og meddelelsen nævner båndet og dets afstand fra væggen, for eksempel `rough band 1 of 2 at 6.0000 mm from the wall`.

Én valgliste kan indeholde lukkede ringe sammen med åbne forløb. Hvert radialt bånd tager så først snittene i sine ringe og derefter i sine forløb, og værktøjet løftes til sikkerhedsafstandsplanet mellem de to. Holdetappe, **Do not touch**-elementer, styringskorrektur eller slidkorrektur, en 3+2-vipning og en DXF-skitsekilde afvises sammen med sekvensen, idet meddelelsen nævner dem, og skæres ikke som et enkelt gennemløb.

**Startpunkt på et åbent forløb.** Et startpunkt, som du vælger på et åbent forløb på maskindelen eller på råemnet, tages i den ende af forløbet, hvor snittet starter. Punktet er et punkt på forløbet, ikke på værktøjsbanen. Et valg i den anden ende, langs forløbet eller på en start, som to ender kunne eje, afvises, idet meddelelsen nævner det, og afvisningen nævner den ende, der skal vælges.

**Ulæselige maskindele afvises.** En kontur rapporterer ikke længere et snit eller "the part is solid below it" (maskindelen er massiv under det), når et dybdesnit gennem maskindelen ikke kan læses. Baner for hele modellen, for maskindele, for undgåelse og for valgt geometri afviser, idet meddelelsen nævner, at dybdesnittet ikke kan læses (for eksempel en åben eller ikke-manifold skal). Et ydre omrids, der ved normalisering bliver til ingenting, læses ikke længere som frit. Reparer eller genimporter modellen, og generer derefter igen.

**Værktøjer uden centerskær.** Et værktøj uden centerskær dykker ved en tilkørsel eller fra niveau til niveau kun dér, hvor hele dets cirkelskive er fri af det erklærede råemne i opspændingen. CamCraft beviser dette mod en konservativ overdækning af råemnet, forøget med fejlen i råemnets gitter (en rund stang omfatter den ægte runding mellem gitterets korder). Uden erklæret råemne, eller hvor skiven har en overlapning med overdækningen, afvises dykket, idet meddelelsen nævner det, og det samme gælder et råemne, hvis gitternøjagtighed er ukendt.

**Starthøjde for tilspænding.** Gruppen **Feed start** på fanen Lead in / Lead out (tilkørsel / frakørsel), hvor en indstikning skifter fra ilgang til tilspænding, læses kun af 2D-kontur og 2D-lomme. Alle andre operationstyper afviser en angivet højde, idet meddelelsen nævner det (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** accepteres fortsat på alle typer. Et projekt, der er gemt af en tidligere udgivelse med en angivet højde på en anden type, åbnes med højden læst som Auto og en indlæsningsnote, der nævner operationen.

## 2D-lomme

<!-- catalog:examples:start -->
**Eksempler**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Set ovenfra af gennemløb, der rydder indersiden af en lomme.](../../../operation-paths.svg#Pocket)

**Til:** at rydde indersiden af et lukket område ned til en bund, så øer bliver stående. **Detect pockets / slots** på siden Model finder lommer og opretter en pr. række.

**Valg:** en bundflade eller en lukket kantkæde; en åben kæde afvises som inkluderende eller ekskluderende begrænsning.

På en DXF-profil skal du vælge lukkede kæder eller et lag i profilen. En kæde inden i en anden valgt kæde fra samme profil er en ø. Kæder fra forskellige profiler danner aldrig øer i hinanden. En valgt sløjfe fra én profil, der ligger rundt om en ø fra en anden profil, rydder også den ø. Åbne kæder og delvist overlappende kæder afvises, idet meddelelsen nævner dem, når du vælger dem. En lomme på DXF-kæder kan ikke vippes. Fjern vipningen. Angiv højderne ud fra råemnet, fordi en DXF-profil ikke har nogen modelhøjder. 2D Adaptive og 2D Offset tager de samme valg.

| Fane | Indstilling | Standard |
|---|---|---|
| Gennemløb | Strategi | Auto (Zigzag, Waterline, Offset rings); Auto vælger Waterline til et rundt omrids, ellers Zigzag |
| Gennemløb | Sideværts fremrykning | 3 |
| Gennemløb | Sletmål | 0 |
| Gennemløb | Optimal load (% af D) | ca. 14.6 (bruges af Offset rings) |
| Gennemløb | Gennemløb starter ved | Auto (Inside, Outside); bruges af Waterline og Offset rings |
| Højder | Fremrykdybde | 5 |
| Højder | Bundovermål | 0 |
| Tilkørsel / frakørsel | Indkørsel | Skruelinje, radius 1 (indstikning, rampe, bue) |

**Et trin, der er for lille til at postprocessere.** Afstanden mellem gennemløbene (den sideværts fremrykning eller det trin, som **Optimal load** giver) skal være mindst 0.001 mm, det mindste trin, som en postprocesseret koordinat kan vise. Et mindre trin ville give postede bevægelser, der afrundes til samme ord, så det afvises, idet meddelelsen nævner det, før der bygges nogen geometri ("stepover ... mm is below the 0.001 mm posting lattice" eller "optimal-load step ...").

**Rampe uden rampevinkel.** En **Ramp**-indkørsel uden angivet rampevinkel går ned med 3 grader langs det første snit, aldrig stejlere. Hvor den rampe ikke kan være der, træder en skruelinje i stedet, og banenoten nævner den. Hvor der heller ikke er plads til en skruelinje, afvises operationen, idet meddelelsen nævner det ("entry refused: no ramp at the default ramp angle and no helix fits"); prøv en mindre radius på skruelinjen eller en anden indkørsel. Indkørslen laver aldrig en indstikning i massivt råemne i stedet for rampen.

![2D-lommeoperation valgt, med parameterpanelet Passes og en værktøjsbane for en lomme i flere niveauer i visningsvinduet](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![2D-zigzagværktøjsbane for en lomme med en bred sideværts fremrykning på fire komma fem millimeter, der giver stor afstand mellem gennemløbene](../../../images/guide/op-2d-stepover-before.png) *Før: større sideværts fremrykning (4.5 mm) giver større afstand mellem gennemløbene.*

![2D-zigzagværktøjsbane for en lomme med en fin sideværts fremrykning på en komma otte millimeter, der fylder bunden med tætte gennemløb](../../../images/guide/op-2d-stepover-after.png) *Efter: mindre sideværts fremrykning (1.8 mm) lægger gennemløbene tæt hen over bunden.*

</div>

<div class="guide-pair">

![2D-værktøjsbane af typen waterline for en lomme med direkte lodret indstikning som indkørsel lige ned i lommens bund](../../../images/guide/op-2d-entry-before.png) *Før: Indkørsel med indstikning dykker lige ned langs Z.*

![2D-værktøjsbane af typen waterline for en lomme med skrueformet spiralindkørsel, der ramper gradvist ned til hver dybde i lommen](../../../images/guide/op-2d-entry-after.png) *Efter: Indkørsel i skruelinje går spiralformet ned langs den programmerede radius.*

</div>

**Pass starts at** (fanen Passes) angiver, hvor hvert niveau af ringe starter. Det er den samme indstilling som i 2D Offset:

- **Auto** skærer ringene fra midten af området og udad. Når området har en ø, og dets yderkant ligger uden for råemnet hele vejen rundt, starter Auto ved yderkanten, ligesom **Outside** gør. Så frigør et gennemgående snit ikke strimlen af råemnet mellem øen og råemnets kant.
- **Outside** starter ved områdets yderkant og arbejder indad. Med indeslutningen Outside er yderkanten råemnets kant.
- **Inside** starter ved øens eller maskindelens væg og arbejder udad.

Kun ringstrategierne (Waterline, Offset rings) har en ringrækkefølge. Ved ringgennemløb omkring en maskindel løfter en ringforbindelse, der ikke kan blive i dybden, til planet **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** løfter til sikkerhedsafstandens højde, og **Retract plane** eller **Keep down** løfter til tilbagekørselsplanet, og planet nævnes i den samlede bemærkning om løft. Hvis du vælger **Helix**, **Ramp** eller **Plunge** sammen med **Inside** eller **Outside** på Waterline eller Offset rings, bevares den indkørsel, og der udløses én vejledende advarsel (`entry_not_recommended`), som anbefaler **Arc**. Zigzag-rækker og restbearbejdning beholder deres egen rækkefølge og deres tidligere forbindelser. Når du indstiller Inside eller Outside på dem, angiver bemærkningerne til banen, at indstillingen ikke bruges.

**Do not touch** gælder også for 2D Pocket, herunder restbearbejdning. Under **Geometry > Boundary > Boundaries** skal du vælge **Pick protected** og udpege modelflader eller kantkæder. Vælg **Done**, indstil **Clearance**, og vælg **Apply**. Det spærrede område beskytter skærene, skaftet og værktøjsholderen ved snit, indkørsler, forbindelser med værktøjet holdt nede, ilgangsforbindelser og det afsluttende løft til den sikre højde. Clearance lægger ekstra afstand til **Stock to leave**. Et snit uden sikker plads afvises, og meddelelsen nævner det ved navn; kontrollér det resterende materiale omkring de beskyttede elementer. MCP-værktøjet `set_operation_do_not_touch` indstiller den samme beskyttelse.

En planlagt hjørneaflastning, som intet gennemløb kan nå, er ikke et udført snit. Operationens bemærkninger angiver hjørnet på begrænsningen: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Hvert hjørne, der ikke blev nået, nævnes én gang, også på tværs af flere niveauer. Materialet bliver stående i det hjørne. Kontrollér banen, og skift værktøj, begrænsning eller valg af aflastning efter behov; generér igen, og verificér før postprocessering.

**Entry positions (pre-drilled)** (fanen Lead in / Lead out): kontaktens svævetekst siger, at værktøjet foretager en lige indstikning ned i et forboret hul fra en tidligere boreoperation i denne opspænding, når hullet giver værktøjet fri passage ned til det niveau; de øvrige niveauer beholder den Entry-metode (indkørsel), der står over den.

**Advarsel om værktøjets pasning under redigering:** når værktøjet i en 2D Pocket ikke har nogen position inden for netop det område, som Generate vil skære (efter fratrækning af værktøjsradius og **Stock to leave**), advarer CamCraft allerede under redigeringen i stedet for at vente på, at genereringen afvises. Samme råd vises på operationens fane **Geometry** i appen og som et felt `warning` på øverste niveau i MCP-svarene fra `add_operation`, `edit_operation`, `set_tool` og `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Redigeringen gennemføres stadig og kan fortsat fortrydes. Der udløses ingen advarsel, når værktøjet passer (for eksempel med **Outside**-indeslutning, hvor snittet begynder i fri luft uden for materialet), når restbearbejdning er slået til, eller når generatorområdet ikke kan opbygges under redigeringen (f.eks. en vippet 3+2-ramme, et roteret WCS eller en skitsekontur), så en gyldig lomme aldrig får en advarsel på grundlag af et groft skøn.

**Almindelige afvisninger:** "pocket is narrower than the tool" (for et bånd omkring en maskindel med materialet som kilde nævner afvisningen materialebåndet, værktøjsdiameteren, sletmålet pr. væg og, for et rektangulært bånd, den mindste sidebredde, og den foreslår et mindre værktøj, en større materialemargen eller en 2D Contour); "stepover leaves bands the tool cannot reach"; en udpegning, der "projects to a line from above and bounds no area".

Pocket, 2D Adaptive og 2D Offset kan også bruge to åbne kanter på maskindelen som væggene i et bånd. Materialets omrids lukker båndets ender. Begge vægges kanter skal være vandrette og ligge i samme højde, og de skal løbe langs hinanden uden at krydse. **Extend past** forlænger båndets åbne ender langs væggene uden at gøre det bredere. Uden forlængelse stopper værktøjets centrum en radius inden for materialets kant; en forlængelse på mindst en radius går fri af den kant. Blandede udpegninger af åbne og lukkede kanter, tvetydige bånd og værktøjsindeslutningen On eller Outside afvises.

En U-formet blind not kan bruge sin bundflade eller alle tre randkanter. De to sidevægge og den lukkede ende definerer noten; materialets omrids lukker dens åbne munding. **Extend past** åbner denne munding ud over materialets kant. En manglende væg, forskellige væghøjder eller en tvetydig munding afvises.

**Arc turns at corners and links** afrunder hjørner i lommefamilien. Den valgfri **Arc radius** er som standard lig med værktøjsradius, når den ikke er angivet. En angivet radius skal være mindst 0.01 mm og må ikke være større end værktøjsradius. Bemærkningerne til banen oplyser om materiale, der efterlades i hjørnerne på grund af afrundingen. Trochoidal-metoden i Adaptive afviser denne indstilling, fordi dens sløjfer allerede leverer buebevægelsen.

**Rest machining** under **Passes** lader et mindre værktøj skære det, som tidligere skrubning har efterladt. Aktivér det, vælg **Rest stock from > Previous operations**, og vælg derefter **Apply**. CamCraft aflæser det materiale, som tidligere operationer i denne opspænding har efterladt, i hver snitdybde; de indtastede mål for det forrige værktøj skjules. **Rest allowance** udvider restområdet, så der opstår en overlapning med det tidligere snit. Skrub for eksempel en lomme med en 12 mm fræser, og placér derefter en 6 mm Pocket efter den for at rydde de resterende hjørner. Generér programmet i rækkefølge. Hvis tidligere operationer intet har ryddet i de dybder, skæres hele lommen; hvis der intet er tilbage, melder genereringen "no rest material".

Rest understøtter Waterline, Offset rings og Zigzag; Auto bruger Waterline. Den gamle strategi Pocket Adaptive afvises. Manglende eller forældede tidligere værktøjsbaner afvises, og meddelelsen nævner dem ved navn: "generate the program in order" eller "regenerate the program in order". En operation tidligere i programmet, som er undertrykt og har et registreret snit, medfører også afvisning; ophæv undertrykkelsen, eller vælg **Entered tool**, som stoler på de mål, du indtaster, i stedet for at aflæse tidligere snit. Rest baseret på tidligere operationer afvises på en vippet Pocket; fjern vipningen, eller brug Entered tool. Forboret indkørsel og rest kan ikke kombineres; slå en af dem fra.

**Et hul gennem bunden er ikke en ø.** Et hul, der åbner gennem den udpegede bund i en lomme, fræses der hen over og efterlades ikke stående som en ø: en cylindrisk forsænkning over et gennemgående hul lommefræses med et værktøj, der passer til forsænkningen, og en not med huller gennem bunden får ingen ribber af uskåret materiale tilbage på tværs af sig. **Detect pockets / slots** (og MCP-værktøjet `detect_pockets`) tæller kun de indre ringe med materiale stående over bunden som øer og opfører de øvrige som `holes`.

**En åben lomme fræses forbi sin åbne kant.** En 2D Pocket på en udpeget bund går forbi hver åben kant, hvor der ikke står materiale fra maskindelen uden for den: værktøjets centrum går en halv værktøjsradius forbi kanten, så fræseren passerer den med halvanden radius og ikke efterlader nogen hinde langs kanten eller materiale i hjørnerne, hvor en væg møder den. **Stock to leave** gælder kun for væggene, ikke for den åbne kant. En lukket lomme er uændret, og det samme er et område, som du selv har tegnet med **Boundaries**. Et åbent hak, der er lidt bredere end værktøjet, fræses; et hak, der er smallere end værktøjet, afvises, og meddelelsen nævner det ved navn (det samme gælder en åben udpeget bund med et skarpt indvendigt hjørne på under cirka 84 grader). 3D Pocket følger samme regel på sine udpegede flader.

<a id="pre-drilled-entry"></a>

### Forboret indkørsel

Når **Entry positions (pre-drilled)** er slået til, foretager 2D Pocket, 2D Adaptive, 3D Pocket og Slot en lige indstikning ned i et hul, som en Drill-operation (bor) før dem i samme opspænding har lavet. Enhver anden operationstype afviser kontakten med en meddelelse, der nævner den ved navn. Hullet bruges kun, når det er påvist:

- det borede hul er mindst værktøjsdiameteren plus 0.1 mm på hver side;
- det materiale, som det forudgående program har efterladt, er åbent under værktøjsskiven helt ned til det niveau, der køres ind på;
- keglen i borets spids tæller kun med, hvor den er bredere end skiven.

Et hul, der ikke er påvist, regnes aldrig som tomt rum. Hvor intet hul er påvist (ingen Drill forinden, et bor, der er for smalt, et hul, der stopper over niveauet, et værktøj, der ikke er centerskærende, en 3+2-stilling), gælder den Entry-metode (indkørsel), du har valgt, og en bemærkning på banen forklarer hvorfor.

- **2D Pocket:** det påviste hul, som snittet kan udgå fra, bruges; hvert niveau foretager en indstikning ned i det.
- **Slot:** forløbet deles i det punkt, der ligger nærmest hullet: den sidste del fræses forlæns, og derefter fræses den første del baglæns efter en ny indkørsel ned i hullet. En not med rund bund (en **Floor radius** over 0) aflæser endnu ikke hullerne og meddeler dette med angivelse af navnet.
- **2D Adaptive:** Spiral-planen vokser ud fra hullet med værktøjsskiven som sin boring, og hvert niveau foretager en indstikning ned i det uden skruelinje og uden rampe. Dette kræver et hul, der er påvist åbent til det sidste snitniveau, et centrum mindst 0.05 mm inde i området for fræserens centrum, et centerskærende værktøj og **Pass starts at** Auto. Restbearbejdning, Trochoidal-metoden og **Do not touch**-elementer aflæser endnu ikke huller, og hver af dem oplyser det i en bemærkning.
- **3D Pocket:** på den almindelige niveaustige foretager hvert niveau en indstikning ned i et hul, som er åbent til niveauets plan, hvis centrum ligger inden for niveauets område for fræserens centrum, og hvorfra en enkelt korde inden for det område når den planlagte bane uden at krydse et planlagt gennemløb. **Pass starts at** Inside eller Outside samt de niveauer, som en HSM-plan betjener, beholder deres egen indkørsel.

**Et indtastet indkørselspunkt (2D Pocket, lomme).** Et hul, som intet Drill (bor) har lavet, kan angives manuelt via MCP `edit_operation` med `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` og `hole_exists`). Punktet accepteres kun med det udtrykkelige valg `hole_exists: true`, som siger, at hullet virkelig er der, og kun på en 2D Pocket med forboret indkørsel slået til. Uden det valg, på en anden type eller med et tal, der ikke kan bruges, afvises det med navns nævnelse. Ved generering afvises punktet med angivelse af tallene, når diameteren er mindre end værktøjsdiameteren plus 0.1 mm på hver side, når dets centrum ligger uden for det område, som lommen bearbejder med snit, når `bottom_z` ligger over det dybeste snit, når lommen er 3+2-orienteret, eller når dets indstikningssøjle går ind i en **Do not touch**-friholdelseszone. Et punkt, der består, føjes til hullerne fra de foregående Drill-operationer; banen får én bemærkning, der nævner punktet og siger, at det hviler på dit valg, fordi ingen operation dokumenterer det. Redigeres punktet, bliver banen forældet.

## 2D Adaptive

<!-- catalog:examples:start -->
**Eksempler**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Lommen set ovenfra med sløjfeformede gennemløb med lille radialt indgreb.](../../../operation-paths.svg#Adaptive2D)

**Til:** skrubning af en lomme med konstant sidebelastning på værktøjet, så det kan køre dybere og hurtigere, end en fast sideværts fremrykning tillader. Vælg den frem for Pocket (lomme) til hårde materialer eller dyb skrubning; det er det samme maskineri som i Pocket, hvor afstanden bestemmes af belastningen.

**Valg:** som for Pocket (lomme). På en DXF-profil gælder valgene og afvisningerne for 2D Pocket.

| Fane | Indstilling | Standard |
|---|---|---|
| Gennemløb | Optimal load (% af D) | cirka 14.6 |
| Gennemløb | Sletmål | 0 |
| Højder | Fremrykdybde | 5 |
| Tilkørsel / frakørsel | Indkørsel | Skruelinje, radius 1 |

Adaptive og Offset rings fastlægger afstanden mellem gennemløbene ud fra **Optimal load** x værktøjsdiameteren, ikke ud fra en sideværts fremrykning. Et MCP- eller scriptkald, der angiver en `stepover` for 2D Adaptive eller for en 2D eller 3D Pocket (lomme) med Adaptive eller Offset rings, afvises med navns nævnelse: angiv `optimal_load` (sideværts fremrykning / værktøjsdiameter, højst 0.5), og udelad `stepover`. En sideværts fremrykning, som et tidligere kald har gemt, afvises ikke.

En indkørsel ad en skruelinje holdes så flad, at den første omgang efter den bliver inden for planlæggerens belastningsgrænse. En stejlere deling holdes på den grænse, og værktøjsbanen oplyser det ("adaptive: helix pitch held at ... mm" (skruelinjens deling holdt på ... mm)). Når grænsen kræver flere omgange, end en skruelinje kan postprocesseres med, afvises lommen med navns nævnelse; brug en indkørsel med rampe eller indstikning eller et dybere niveau.

De trokoide oprensningsgennemløb i 2D og 3D Adaptive kontrolleres mod indgrebsgrænsen. Hvis et oprensningsgennemløb tager mere end grænsen, deler gennemløbet sig selv op i dybdetrin, og værktøjsbanen viser en navngiven vejledende advarsel.

Når **Entry positions (pre-drilled)** er slået til, kan Spiral-planen starte i et påvist boret hul fra en tidligere Drill-operation (bor) i opspændingen; se [Forboret indkørsel](#pre-drilled-entry).

**Method** vælger Spiral eller Trochoidal. Trochoidal følger lommens midterbaner, herunder parallelle forgreninger omkring øer, og renser derefter hjørnerne op. Med **Method = Trochoidal** vises disse ekstra indstillinger:

| Fane | Indstilling | Standard |
|---|---|---|
| Gennemløb | Maks. indgreb | 90 grader; fremrykningen fremad mindskes for at holde denne grænse |
| Gennemløb | Sløjfebredde | Al den plads, der er; begræns eventuelt det bånd, som sløjfecentrene dækker |
| Gennemløb | Returbevægelse | Auto: et mikroløft på 0.3 mm, hvis den sikre højde tillader det, ellers Retract (tilbagekørsel) |
| Gennemløb | Højde for mikroløft | 0.3 mm, når Microlift er valgt |
| Tilspændinger | Returtilspænding | Skæretilspænding; angiv eventuelt en anden tilspænding |

Maks. indgreb skal være over 0 og højst 180 grader. En angivet sløjfebredde skal være positiv; den tilgængelige kanal begrænser den faktiske bredde. Et mikroløft op over den sikre højde afvises. Vælg Retract (tilbagekørsel), når returbevægelsen skal løfte højere. Disse indstillinger gælder ikke for Spiral.

**Pass starts at** (fanen Passes) bestemmer, hvor hvert niveau starter. Det er den samme indstilling som på 2D Offset:

- **Auto** er den plan, som 2D Adaptive altid har taget sine snit efter.
- **Outside** starter ved områdets yderkant og arbejder indad. Hvor området rækker ud over råemnets kant med plads til en indkørsel i fri luft, tager den adaptive plan snit i båndet fra luften og indad og slutter på maskindelens væg. Hvor det ikke gør det (for eksempel en Outside-afgrænsning, der stopper, hvor værktøjet rører råemnet, eller en lukket lomme), tager Offset-ringe snit i området fra yderkanten og indad, og operationens bemærkninger oplyser det.
- **Inside** starter midt i en lomme uden øer og vokser ud til dens væg (den adaptive plan). Et område med øer eller en maskindel i sig bearbejdes med snit i Offset-ringe fra øens eller maskindelens væg og udad, og bemærkningerne oplyser det.

Metoden Trochoidal har ingen ringrækkefølge: den afviser Inside og Outside.

**Do not touch** (fanen Geometry, **Boundaries**): som i 2D Offset, med begge metoder. 2D Adaptive planlægger ét område for alle niveauer, så dens friholdelseszone dækker hvert niveau fra bunden op til sikkerhedsafstandens højde. Ved siden af et beskyttet element, der er lavere end toppen af snittet, efterlader den mere materiale end 2D Offset, som holder afstand niveau for niveau.

**Typiske afvisninger:** som for Pocket (lomme). Med **Method = Trochoidal** desuden en anden **Pass starts at** end Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Koncentriske, parallelforskudte gennemløb i en lomme set ovenfra.](../../../operation-paths.svg#Offset2D)

**Til:** skrubning af en lomme i koncentriske ringe fra begrænsningen og indad med en fast sideværts fremrykning. Vælg den frem for Adaptive, når der ønskes et jævnt mønster af parallelforskudte baner i stedet for en konstant belastning.

**Valg:** som for Pocket (lomme). **Indstillinger:** sideværts fremrykning 3, skæredybde 5, sletmål 0, indkørsel skruelinje med radius 1.

På en DXF-profil tager 2D Offset de samme valg som 2D Pocket (lomme).

**Kendt problem i 0.26.0:** **Inside** og **Outside** på 2D Offset kan give lineære snit på rampe og løft i stedet for de tilsigtede plane ringe. Kontrollér disse baner før postprocessering; brug **Auto**, hvis dette påvirker opgaven. Denne udgivelsesnote gælder, indtil en build med rettelserne udsendes.

**Pass starts at** (fanen Passes) bestemmer, hvor hvert niveau starter:

- **Auto** tager snittene i ringene i en lukket lomme fra midten af området og udad. Det er den rækkefølge, 2D Offset altid har brugt. Omkring en maskindel vælger **Auto** Inside eller Outside (se nedenfor).
- **Outside** starter ved områdets yderkant og arbejder indad. Hver ring ligger én sideværts fremrykning inden for den foregående ring. Maskindelens væg kommer sidst. Med en Outside-afgrænsning er yderkanten råemnets kant: hvert niveau starter uden for råemnet og slutter på maskindelens væg. Brug den til at undgå noter i fuld bredde i råemnet.
- **Inside** starter ved maskindelens eller øens væg og arbejder udad. Hver ring følger væggene, og yderkanten kommer sidst.
- Hvor de parallelforskudte ringe fra to udbugtninger smelter sammen, tager ringene ikke længere et snit i fuld bredde ved sammensmeltningen.
- Nogle snit tager stadig hele værktøjets bredde. Værktøjsbanen viser så en **Pass start**-advarsel, der nævner tilfældet:
  - **Outside** på en lukket lomme: den første ring løber langs lommens væg.
  - **Inside** på en Outside-afgrænsning: den første ring løber langs maskindelens væg.
  - **Inside** omkring en ø: den første ring løber langs øens væg.
  - Et sted, der er smallere end værktøjet plus én sideværts fremrykning, eller materiale i råemnet, som startkanten ikke når.
- Materiale inde i et hul (boringen i en hul tap, materialet inde i en ringformet maskindel) starter fra sin egen kant. Med **Inside** har det intet hul at starte fra, så det bearbejdes med snit fra midten og udad, sådan som **Auto** gør det, og en bemærkning oplyser det.
- Hvis ringene fra startsiden ville lade materiale stå tilbage, tages snittene i det område i stedet i **Auto**-rækkefølgen, og en **Pass start**-advarsel oplyser, hvor stort et areal ringene ville have efterladt.

Hvor området går rundt om en maskindel (en Outside-afgrænsning), tager Auto, Inside og Outside snit i de samme ringe. Ringene er parallelforskydninger af maskindelen, beskåret til det område, som værktøjets centrum kan nå. Hvor ringene fra to sider af maskindelen smelter sammen, bearbejder udfyldningsringe med et mindre trin båndet mellem dem. Valget ændrer kun startsiden og ringenes rækkefølge:

- **Inside** tager først snittet på maskindelens væg og arbejder udad.
- **Outside** tager snit i de samme ringe i modsat rækkefølge. Yderkanten kommer først, og maskindelens væg kommer sidst. Ingen ring stopper på maskindelens væg.
- **Auto** vælger Outside, når råemnet er kendt, og områdets yderkant ligger i fri luft hele vejen rundt. I alle andre tilfælde vælges Inside.

Hvert snit i fuld værktøjsbredde nævnes på banen. Læs disse bemærkninger, før du postprocesserer.

**Start** og **Exit** (gruppen Entry and exit) bestemmer, hvor hvert niveau har indkørsel og udkørsel. Klik på **Type X Y**, og indtast modellens X og Y, eller klik på **Pick start** eller **Pick exit**, og klik derefter i visningsvinduet.

- Den første ring på hvert niveau starter i det punkt på ringen, der ligger nærmest startpunktet. En indstikning, en skruelinje eller en rampe går ned dér. En Arc-indkørsel går ned i fri luft uden for råemnet, og dens bue møder ringen dér. **Pass starts at** vælger, hvilken ring der er den første.
- Den sidste ring på hvert niveau fortsætter til det punkt på ringen, der ligger nærmest udkørselspunktet, og værktøjet løftes dér.
- Et punkt må højst ligge 1.5 værktøjsdiametre fra sin ring. Et punkt, der ligger længere væk, eller en indkørsel, der ikke er plads til dér, afvises med en meddelelse, der nævner det ved navn. Punktet flyttes ikke.
- En vippet (3+2) 2D Offset tager ikke imod disse punkter.

**Approach distance** (fanen **Lead in / Lead out**, gruppen **Approach**) gælder, når **Pass starts at** er **Inside** eller **Outside**. Det er den afstand uden for materialets kant, hvor værktøjet går ned til snitdybden i fri luft, før det kører ind til det første snit. Standardværdien er 2 mm, og nul er tilladt. Rækken er skjult ved Auto. 2D Pocket og 2D Adaptive har den samme række. En redigering er ét fortryd-trin, og projektfilen gemmer værdien. Agenter indstiller den som `links.approach.approach_distance` med `edit_operation` eller `add_operation`. En negativ værdi afvises med en meddelelse, der nævner den ved navn: "the approach distance outside the stock must be zero or a positive length in mm".

**Ringforbindelser i planet og navngivne løft:** ved Waterline- og Offset rings-gennemløb omkring en maskindel (på 2D Offset, 2D Pocket og ring-reserveløsningen i 2D Adaptive) med **Pass starts at** indstillet til **Inside**, **Outside** eller **Auto** bliver ringene i dybden og forbindes i snitplanet. Ved **Inside** og **Outside**, hvor materialets kant ligger tæt på en buet væg på maskindelen, læser CamCraft maskindelens væg som én væg (med en begrænsningstolerance på 10 um, der dækker forskellene fra udfladningen af buer på begge sider) i stedet for at skille små vægstykker fra; dette undgår, at værktøjet løftes hen over maskindelen til små stykker og laver en indstikning i materialet dér. CamCraft beviser enten en lige korde med tilspænding gennem fri luft eller allerede bortskåret materiale, eller en kørsel langs områdets kant inden for **Max stay-down distance**, som ikke snitter i fuld værktøjsbredde. Værktøjet løftes kun, når ingen forbindelse i planet kan bevises, og følger da **Lead in / Lead out > Linking > Between passes**: det løftes til sikkerhedsafstandens højde, når **Between passes** er **Clearance plane**, eller til tilbagekørselsplanet, når **Between passes** er **Retract plane** eller **Keep down**. Løftene grupperes efter årsag og plan. Hver gruppe tilføjer én note, der nævner planet (`the tool lifted to the clearance height` eller `the tool lifted to the retract plane`), antallet af løft, positionen for det første løft og årsagen (det frie område forlades, en Do not touch-emneholder rammes, et planlagt snit krydses, uskåret materiale snittes i fuld værktøjsbredde, den maksimale afstand med værktøjet nede overskrides, eller der er intet certificeret område). Lukkede lommer, Zigzag-rækker og Adaptive-spiraler beholder deres tidligere forbindelser.

**Bueindkørsel i fri luft:** ved ringgennemløb omkring en maskindel med **Pass starts at** indstillet til **Inside** eller **Outside** (eller **Auto**, når den er afgjort) giver valget **Entry > Type = Arc** en **Arc**-indkørsel, der laver en indstikning i fri luft uden for materialets omsluttende boks i en afstand af værktøjsradius plus **Approach distance**, kører med tilspænding ned til snitdybden og bevæger sig i snitplanet ind på den første ring med en tangerende G17-bue. **Arc radius** er som standard værktøjsdiameteren (`Auto`), og **Arc sweep** er som standard 90 grader (`Auto`, op til 90 grader); hvis der ikke er plads til den nominelle radius, prøver CamCraft op til fire halveringer efter hinanden og tilføjer en note, når der bruges en mindre radius. Den nominelle radius og disse fire mindre radier giver højst fem forsøg. Når der ikke er plads til en indkørsel fra fri luft ved **Outside** med **Arc**, afviser genereringen med en meddelelse, der nævner fejlen ved navn (`entry refused: no air room for an Outside entry...`), i stedet for at falde tilbage til en skruelinje eller rampe; ved en ny indkørsel på materiale efter et løft prøver den først en indkørselsbevægelse fra fri luft, derefter en indstikning ned på den bund, der allerede er snittet i den dybde, og afviser med en navngiven meddelelse, hvis der ikke er plads til nogen af dem. Den frie plads i luften bestemmes af hele materialets silhuet set langs værktøjet, så en tynd flange på et modelmateriale tæller med: 2D Offset, og en 2D Adaptive, der falder tilbage til sine ringe, går aldrig ned gennem den. Hvor ingen indkørselsbevægelse fra fri luft når maskindelen forbi flangen, afvises niveauet med en navngiven meddelelse ("no air room for an Outside entry"). En ensidet flange, der er bredere end materialets hoveddel, afvises ved **Outside**, og en 2D Offset på **Auto** nær en sådan flange afviser også, uden at falde tilbage til Inside. Ved **Inside** med **Arc**, når der ikke er plads til en indkørsel fra fri luft, bruger CamCraft en navngiven Helix- eller Ramp-erstatning (vejledende advarsel `entry_stand_in`) eller afviser med en navngiven meddelelse, hvis der ikke er plads til nogen af dem.

**Advarsel om erstatningsindstikning:** i 2D Pocket og de andre operationer med trapper af plane niveauer gælder, at når den valgte indkørsel (en skruelinje, rampe eller bue) ikke kan være der på et niveau, træder en aksial indstikning med indstikningstilspændingen i stedet for den. Operationen har så én vejledende advarsel (`stand_in_dive` over MCP), der tæller niveauerne og nævner den første bevægelse; værktøjsbanens noter nævner, hvor hver indstikning går ned. Før stod dette kun i noterne. Postprocesseringen holdes ikke tilbage, fordi snittet stadig er verificeret. Brug en mindre skruelinjeradius, rampevinkel eller bueradius, eller et bredere område, så der er plads til den valgte indkørsel, og et værktøj, der kan lave snit ved indstikning, hvis du beholder erstatningen.

**Automatisk skift til Arc i 2D Offset:** hvis du ændrer **Pass starts at** fra **Auto** til **Inside** eller **Outside**, mens **Entry > Type** stadig er standardværdien **Helix**, skifter **Entry** automatisk til **Arc**, når du vælger **Apply** eller **Generate** (ét Undo-trin gendanner både **Auto** og **Helix**). Det samme skift gælder ved MCP `add_operation` og `edit_operation`, når `"entry"` er udeladt. CamCraft beholder din valgte indkørsel, når `"entry"` angives udtrykkeligt i det samme MCP-kald, når en snitopskrift anvendes, når **Plunge** eller **Ramp** allerede var valgt, når du skifter tilbage til **Auto**, eller når du vælger **Helix** igen efter at være skiftet til **Inside** eller **Outside**.

**Udtrykkelig Helix-, Ramp- eller Plunge-indkørsel:** alle fire indkørselstyper (**Plunge**, **Ramp**, **Helix** og **Arc**) kan fortsat vælges under **Lead in / Lead out > Entry > Type**. Når **Pass starts at** er **Inside** eller **Outside**, og du beholder **Helix**, **Ramp** eller **Plunge**, kører CamCraft den valgte indkørsel som valgt (der er ingen automatisk rampe som reserveløsning ved en blindgyde), viser anbefalingen af Arc direkte under **Type** på siden **Lead in / Lead out** i **2D Offset** og udsender én ikke-blokerende vejledende advarsel ved genereringen (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Postprocesseringen holdes ikke tilbage på grund af denne vejledende advarsel, når snittet er verificeret.

**Do not touch** (fanen Geometry, **Boundaries**): vælg flader eller kantkæder, der skal beskyttes mod alle snit, indstikninger, ramper, skruelinjer, forbindelser med værktøjet nede og forbindelser i ilgang på tværs af hele værktøjets sammensatte enhed (skær, skaft og holder). **Clearance** angiver ekstra 3D-afstand ud over **Stock to leave**. Beskyttede flader og kanter forbliver fremhævet i visningsområdet, så længe operationen er markeret.

**Inkompatibel filændring:** beskyttede operationer kræver projektformat version 73. En ældre version, der kun understøtter version 72 eller tidligere, afviser den nyere fil. Den kan ikke åbne filen og ignorere beskyttelsen. Ældre projekter indlæses uden beskyttede valg. Gem en ældre kopi, hvis du skal kunne vende tilbage til en ældre version.

**Almindelige afvisninger:** som for Pocket; valg af et element, der allerede er med i operationens bearbejdningsvalg eller Include-begrænsning; eller at der ikke er sikker plads til at snitte omkring et beskyttet element.

## Not

<!-- catalog:examples:start -->
**Eksempler**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Set ovenfra af lige gennemløb mellem notens endepunkter.](../../../operation-paths.svg#Slot)

**Til:** en lige not med en given bredde mellem to punkter. Noten indtastes eller udfyldes ud fra egnet valgt notgeometri; **Detect pockets / slots** kan oprette en langs en genkendt nots centerlinje.

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometry | Notbredde | 4 |
| Geometry | Forlæng forbi A / Forlæng forbi B | 0 / 0 |
| Geometry | Bundradius | 0 (flad bund) |
| Gennemløb | Sideværts fremrykning / sletmål | 3 / 0 |
| Gennemløb | Gennemløb starter ved | Auto (fast) |
| Højder | Fremrykdybde | 5 |
| Tilkørsel / frakørsel | Indkørsel | Indstikning, skruelinjeradius 1 |

Not udfører ét sammenhængende snitgennemløb i hver dybde. Det følger centerlinjen, når snitbredden er lig med værktøjsdiameteren. Et bredere snit forbinder rækkerne og slutter med en omgang langs væggene.

**Buet centerlinje fra en DXF-profil.** Vælg én åben kæde af linjer og tangerende buer. Notens ender udfyldes ud fra kædens ender, og den indtastede bredde gælder. Not og Trokoidal not følger kæden, og bearbejdningsområdet er den kanal, som bredden gennemløber langs den. Følgende afvises med en meddelelse, der nævner fejlen ved navn: et skarpt hjørne i kæden ("the picked centerline has a sharp corner"), en bue, der er snævrere end halvdelen af notbredden ("the picked centerline bends at a radius of ..."), og en not, der er smallere end værktøjet. På en buet centerlinje er forlængelser ved enderne, en rund bund, valg af start eller udkørsel, en forboret indkørsel og buevendinger ved rækkernes ender endnu ikke tilgængelige. I en bøjning kan Trokoidal not afvise sløjfer, der fylder hele kanalen ("the centre line turns too tightly for loops this wide"): angiv en sløjfebredde lidt mindre end kanalen.

Under **Passes** skal du slå **Arc turns at row ends** til for at afrunde hjørnerne, hvor notens rækker mødes. **Arc radius = tool radius** er den automatiske indstilling. Fjern markeringen for at indtaste en **Arc radius**. En not med en enkelt række har ingen vending at afrunde. Ved bredere noter skal du læse banens noter om materiale, der efterlades på grund af afrundingen.

I Face, 2D Contour og Not er buevendinger slået fra som standard. En udtrykkeligt angivet radius skal være mindst 0.01 mm og højst værktøjsradius.

Felterne A og B står i deres eget afsnit **Manual** på fanen Geometry; Slot width (notbredde) og rækkerne til forlængelse står uden for det. Mens fanen Geometry er åben på operationen, intet er valgt, og Properties er synligt, markerer visningsvinduet A og B med krydser og tegner linjen mellem dem. Markeringerne følger hver redigering, før du vælger Apply. De er kun til visning; den bekræftede redigering er den parameterændring, der kan fortrydes.

**Kontrol af bredde og overmål ved redigering:** Ændring af **Slot width**, **Stock to leave** eller **Floor radius** kontrollerer værktøjets pasning, når du bekræfter redigeringen (i appen med **Apply** og via MCP `edit_operation`), og dokumentet forbliver uændret, hvis værktøjet ikke kan være der. Den plads, der er til rådighed, er `width - 2 * stock_to_leave`; et snit i fuld bredde langs centerlinjen, hvor værktøjsdiameteren er lig med denne plads, er tilladt, og ethvert bredere værktøj afvises med en meddelelse, der nævner det (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, eller `no tool fits - make the stock to leave smaller`, når `width - 2 * stock_to_leave <= 0`). Redigering af felter, der ikke har med dette at gøre, såsom tilspændinger eller højder på en eksisterende smal not, lykkes stadig, så ældre operationer fortsat kan redigeres.

**Almindelige afvisninger:** "slot is narrower than the tool" (noten er smallere end værktøjet); "slot width must be positive" (notbredden skal være positiv); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (værktøjet er for bredt til noten: vælg et mindre værktøj).

**Floor radius** giver en not med rund bund (en radiusrille), hvor snittet tages med en kugleskaftfræser. Nul giver en flad bund. Bottom Z er det laveste punkt på den runde bund: kuglespidsen når det på centerlinjen, og kuglens centrum ligger én kugleradius over det. En bundradius, der er lig med kugleradius, giver ét gennemløb langs centerlinjen i hver dybde. En større bundradius giver rækker med en indbyrdes afstand på højst **Stepover**. Én række ligger altid på centerlinjen, og rækkerne på de to sider spejler hinanden. Snittet i hver række går til den dybde, hvor kuglen rører bunden, og værktøjet løftes til sikkerhedsafstandens højde mellem rækkerne. En mindre sideværts fremrykning efterlader lavere kamme på bunden. **Stock to leave** bliver stående på væggene og på den runde bund, målt vinkelret på bunden.

I de to ender kører hver række i sin fulde dybde hen til den runde endevæg. Det runde tværsnit fortsætter derfor helt til endevæggen: enden af bunden er ikke en omdrejningsform (sfærisk form). Brug en 3D-operation, hvis maskindelen skal have en sfærisk ende.

Følgende afvises med en meddelelse, der nævner det: en kugleskaftfræser på en flad bund (bundens hjørner bliver ikke skåret), en flad skaftfræser eller en skaftfræser med hjørneradius på en rund bund, en bundradius, der er mindre end kugleradius, en bundradius, der er mindre end den halve notbredde, og en not, der er for lav til sin runde bund.

Når **Entry positions (pre-drilled)** er slået til, foretager operationen Not en indstikning ned i et hul, som en boreoperation (bor) før den i samme opspænding beviser er åbent; ellers gælder den indkørselsmetode, du har bedt om, og en note forklarer hvorfor. Se [Forboret indkørsel](#pre-drilled-entry).

**Extend past A** og **Extend past B** fører gennemløbet ud over hver ende, i nottens længderetning. Værdierne skal være endelige og ikke-negative. Forlængelserne gennemgår stadig kontrollerne af maskindelen. En forlængelse ind i materiale, der skal bevares, blokerer postprocesseringen.

## Trokoidal not

<!-- catalog:examples:start -->
**Eksempler**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Set ovenfra: overlappende sløjfer, der bevæger sig frem langs en not.](../../../operation-paths.svg#TrochoidalSlot)

**Til:** en not, der er bredere end værktøjet, og som ryddes med små sløjfeformede gennemløb, der holder værktøjets indgreb lavt. Vælg den frem for Not i hårdt materiale, eller når et notsnit i fuld bredde ville overbelaste værktøjet.

**Geometri:** indtastes på samme måde som for Not.

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Notbredde | 16 |
| Geometry | Sløjfebredde | Al pladsen (bredden minus værktøjet) |
| Højder | Fremrykdybde | 5 |
| Gennemløb | Trin fremad | 1 |
| Gennemløb | Maks. indgreb | 90 deg |
| Gennemløb | Returbevægelse | Mikroløft, højde 0.3 (eller tilbagekørsel, Retract) |
| Gennemløb | Udglatningsradius | 1 |
| Gennemløb | Gennemløb starter ved | Auto (fast) |
| Tilspændinger | Returtilspænding | 2 x skæretilspændingen |

I hver dybde åbner værktøjet en indkørselsboring og tager overlappende sløjfesnit langs noten. Ved en Microlift-retur kører værktøjet tilbage ad den bue, hvor det netop har taget snit, i en lidt højere Z. Snittet skrider frem i denne rækkefølge, så hver sløjfe starter fra materiale, der er ryddet af det foregående snit.

**Det længste fremadgående trin.** Mellem to sløjfer bliver der en lille spids tilbage på væggen, og afstanden fra indkørselsboringen til den første sløjfe er endnu større: i en bred kanal er den større end en værktøjsradius. Operationen afviser et fremadgående trin, hvis spidser er højere end 6.7 % af værktøjsdiameteren (0.67 mm for et 10 mm værktøj), og nævner det længste trin, der kan være der. Et trin på en værktøjsradius kan være i en smal kanal; en bred kanal kræver et kortere trin, og i en meget bred kanal kan intet fremadgående trin være der - afvisningen nævner et større værktøj eller en Pocket eller en Adaptive. Standardgrænsen for indgreb på 90 grader afkorter et længere trin. En note nævner spidsen, når en færdigbearbejdningskontur kan betale sig.

**Almindelige afvisninger:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanalen er for smal til, at værktøjet kan køre sløjfer i den: tag snittet som en almindelig not); "a loop width of ... leaves the channel" (sløjfebredden går uden for kanalen); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (det fremadgående trin efterlader bånd, som værktøjet ikke kan nå; i en meget bred kanal holder intet fremadgående trin - et større værktøj eller en lomme eller en Adaptive kan tage snittet); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (mikroløftet ville føre returen med tilspænding over sikkerhedsplanet: brug returen med tilbagekørsel for at springe højere).

<a id="slot-undercut"></a>

## Not med modslip

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Snit, der viser fræseren, som går ned uden for væggen, kører sidelæns ind under taget og ud igen.](../../../operation-paths.svg#SlotUndercut)

**Til:** den del af en not, der er bredere forneden end ved åbningen: en T-not, en kilenot, en svalehale, en rund modslipsrille. Fræserens hoved er bredere end dens hals, så den kan ikke gå ned i noten ovenfra. Den går ned uden for væggen, kører sidelæns med tilspænding ind i noten i dybden, udfører alle snit dér, kører ud igen samme vej med tilspænding og løftes først derefter.

**Værktøj:** en T-notfræser, kilenotfræser, svalehalefræser eller lollipop-fræser. I værktøjsbiblioteket er diameteren hovedets diameter, sporlængden er hovedets højde, og skaftets diameter og længde er halsens. En svalehalefræsers spidsvinkel er vinklen mellem dens bundflade og dens sideflade (60 for en 60-graders svalehale). En lollipop-fræsers sporlængde går til det sted, hvor halsen går ud fra kuglen.

**Geometri:** indtastes. A og B er enderne af nottens centerlinje. Udbuling 0 giver en lige not; enhver anden værdi gør centerlinjen til en bue fra A til B (tangens til en fjerdedel af buens vinkel, positiv mod uret).

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Udbuling | 0 (lige) |
| Geometry | Modslippets bredde | 20 |
| Geometry | Tilløb før indkørsel | 15 |
| Geometry | Bredde på noten til halsen | 0 (intet over halsen) |
| Højder | Bottom Z | modslippets bund (fræserens spids) |
| Gennemløb | Sideværts fremrykning | 3 |

Modslippets bredde måles ved fræserens bredeste punkt: randen på en T-not- eller kilenotfræser, spidshjørnet på en svalehalefræser, ækvator på en lollipop-fræser. Det første gennemløb kører på centerlinjen. Hvert efterfølgende par gennemløb gør modslippet bredere med den sideværts fremrykning.

**Den største sideværts fremrykning.** Slot Undercut afviser en sideværts fremrykning, der efterlader en stribe mellem to gennemløb. En T-notfræser eller kilenotfræser rydder den flade del ved sin bund: hovedets diameter minus to hjørneradier, så en 10 mm fræser med en hjørneradius på 1 mm kan højst have 8 mm. En svalehale rydder den smalle ende af sit hoved: en svalehale på 20 mm og 60 grader med et 5 mm højt hoved kan højst have 14.226 mm. En lollipop-fræser kan højst have sin kuglediameter; kuglen efterlader rygge på bunden, og en note nævner dem, når de er høje. En not, der er for smal til en stribe, accepterer enhver sideværts fremrykning.

Tilløbet før indkørslen er afstanden fra A, tilbage langs nottens linje, til det punkt, hvor fræseren går ned og kommer op. Placer dette punkt uden for råemnet eller i en lomme, hvor en tidligere operation har taget snit.

Tag først snittet til noten til halsen med en Not-operation, og angiv dens bredde som bredden på noten til halsen. En svalehale eller en kilenot, der er åben foroven, kræver ingen not til halsen.

**Kontroller, der stopper postprocesseringen:** en Z-bevægelse, mens der står materiale i eller over fræserens hoved ("moves the undercut cutter in Z with material in or over its head"); halsen eller holderen i materiale over hovedet ("shank/ holder ... collides with the uncut stock"), hvilket er følgen af en manglende eller for smal not til halsen; hovedet eller halsen inde i maskindelen.

**Almindelige afvisninger:** "entry slot ... mm is too narrow for the ... mm cutter neck" (indkørselsnoten er for smal til fræserens hals); "undercut width ... mm is narrower than the ... mm cutter head" (modslippets bredde er mindre end fræserens hoved); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (den sideværts fremrykning efterlader bånd, som værktøjet ikke kan nå); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Slot Undercut tager snit med en T-not-, kilenot-, svalehale- eller lollipop-fræser).

**Simulering:** råemnevisningen fjerner materiale efter hovedets og halsens faktiske form, så modslippet ses under sit tag. Den programkontrol, der kører før en postprocessering, aflæser råemnet ovenfra og lader råemnet ved et modslip stå, som det var; kontrollerne ovenfor vurderer modslippet i stedet.

## Trace

<!-- catalog:examples:start -->
**Eksempler**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Set ovenfra: en bane på centerlinjen, der følger en valgt kæde.](../../../operation-paths.svg#Trace)

**Til:** at føre værktøjets centrum nøjagtigt langs valgte kanter i en dybde: riller, ridsede linjer, snit langs en kæde. Der anvendes ingen værktøjsforskydning, så enhver fræser eller et konusværktøj kan bruges.

**Valg:** kantkæder, åbne eller lukkede. **Indstillinger:** Top Z, Bottom Z og Stepdown (skæredybde) 5 på Heights, tilspændinger på Feeds. Der er ingen fane Passes. **Almindelig afvisning:** "empty trace region" (tomt trace-område), når der ikke er valgt noget brugbart.

For at mærke råemnet uden en 3D-maskindel skal du placere en skitse på råemnet og vælge profilen, enkelte kæder eller et lag. Trace og Engrave følger åbne og lukkede kæder og bevarer cirkelbuer. Værktøjet løftes mellem separate streger. Verifikationen kontrollerer mærkningen mod råemnet og kan blokere postprocesseringen, hvis snittet ikke er sikkert.

**Do not touch** på **Geometry > Boundary > Boundaries** beskytter modelflader eller kantkæder. Vælg **Pick protected**, afslut udvælgelsen, og tryk på **Apply**. Trace opdeler snitforløbene omkring beskyttede elementer og kontrollerer indkørsler, løft og ilgangsforbindelser mod hele den sammensatte enhed af værktøj og holder. **Clearance** tilføjer ekstra afstand; et helt blokeret snit afvises med en meddelelse, der nævner det. Afvisningen nævner hvert beskyttet element, som værktøjet møder, ikke kun det første, så du kan rette dem alle på én gang. Sæt ikke det samme element i både bearbejdningsvalget og det beskyttede valg.

Trace har et **Start point** og et **Exit point**, som indtastes i modellens X og Y (de samme rækker som i 2D-kontur) eller indstilles gennem MCP `edit_operation`. Løkken nærmest startpunktet følges først, fra det sted hvor punktet møder den; løkken nærmest udkørselspunktet følges sidst og stopper, hvor udkørselspunktet møder den. Et udpeget punkt flytter kun startpunkterne på lukkede løkker og løkkernes rækkefølge, så snittet er det samme som uden udpegede punkter. Et udpeget punkt afvises med en meddelelse, der nævner det ved navn, når det er uden for rækkevidde (mere end 1.5 værktøjsdiametre fra en løkke), når det har samme afstand til to steder, når én lukket løkke ikke kan rumme både starten og udkørslen, og på en vippet Trace eller en Trace, der er valgt fra en skitse.

## Engrave

<!-- catalog:examples:start -->
**Eksempler**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Set ovenfra: en graveringsbane, der følger markeringens centerlinje.](../../../operation-paths.svg#Engrave)

**Til:** samme kørsel på centerlinjen som Trace, men navngivet til gravering af tekst og markeringer med et V-bor. Vælg Engrave, når opgaven er markering, og Trace, når det er en funktionel rille; banen er den samme.

**Valg og indstillinger:** som i Trace.

**Do not touch** under **Geometry > Boundary > Boundaries** gælder også for Engrave. Vælg beskyttede modelflader eller kantkæder, og indstil **Clearance** som i Trace. Banen efterlader mellemrum omkring dem og holder spor, skaft og værktøjsholder fri, også ved indkørsler, løft og forbindelser i ilgang. Et snit uden sikker plads afvises. Vælg **Apply** for at bekræfte valgene.

Engrave har samme **Start point** og **Exit point** som Trace, med den samme rækkevidde på 1.5 værktøjsdiametre og de samme afvisninger: Løkken nærmest startpunktet skæres først, fra det sted hvor punktet møder den, og løkken nærmest udkørselspunktet skæres sidst. Et udpeget punkt sammen med **Do not touch**-elementer, på en Engrave af skitsestreger eller på en vippet (3+2) Engrave afvises med en meddelelse, der nævner det ved navn; det bliver ikke bare udeladt. Uden et udpeget punkt er banen uændret.

<a id="typed-text"></a>

### Indtastet tekst

Hvis du vil gravere et maskindelsnummer eller en etiket, skal du indtaste det på siden Engrave. Vælg **New text…** på listen **Source**. Der åbnes en formular under rækken Source: teksten, versalhøjden, bogstavafstanden, råemnets X og Y samt vinklen. **Pick on stock** udfylder X og Y ud fra et punkt på råemnets overside. **Engrave this text** placerer teksten som en profil på råemnets overside og gør den til Source for denne operation, i ét fortryd-trin.

Formularen afviser de samme indtastninger som siden Stock og nævner hver enkelt: en tom tekst, et tegn uden en glyf (også små bogstaver), en højde eller afstand uden for grænserne eller intet råemne. En afvist tekst bliver stående i formularen, så du kan rette den.

Når en indtastet tekst er Source, ændrer **Update text** den profil i ét fortryd-trin. En ny placering er en flytning af profilen; en ny tekst, højde eller afstand danner profilen igen under samme navn. Profilen er en almindelig råemneprofil: Den står under **Stock → Profiles**, og en anden operation kan også bruge den. En opdatering ændrer den for hver operation, der bruger den, og de skal genereres igen. **Close text** lukker formularen; **Edit text** åbner den igen. Formularen kender værdierne for en tekst, der er oprettet i denne session; når et projekt er åbnet igen, skal du vælge **New text…** for at oprette en ny.

## V-Carve

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Set ovenfra: spidsen af V-boret, der følger centerlinjen i et valgt omrids.](../../../operation-paths.svg#VCarve)

**Til:** udskæring af bogstaver, logoer og andre lukkede former med konussen på et V-bor. Spidsen følger centerlinjen i hvert valgt omrids og går lige så dybt, som formen er bred på det sted, så konussen rører de to vægge samtidig. Vælg den frem for Engrave, når formen har en bredde og ikke kun er en streg.

Centerlinjen er **medialaksen**: centrene for de cirkler, der kan være inden for omridset og rører dets vægge. Deres lokale radius og V-borets spidsvinkel bestemmer spidsens dybde under Top Z. For eksempel kræver et 90-graders V-bor i en lige, 2 mm bred streg cirka 1 mm dybde (banen bevarer et lille overmål på væggen); en smallere streg stiger op mod overfladen. **Bottom Z** under **Heights** begrænser den dybde. Hvis Bottom Z kun ligger 0.5 mm under Top Z, beholder denne streg en bund, der ikke er ryddet, medmindre **Flat clearing** under **Passes** er slået til. Vælg lukkede omrids og et V-bor; afvisningerne nedenfor om værktøj og manglende højde angiver, hvad der skal rettes.

**Værktøj:** en affasningsfræser (V-bor). Dens spidsvinkel bestemmer konussen, og dens spor skal dække det dybeste snit.

**Valg:** lukkede omrids. V-boret skærer sine snit inden for dem.

Når en hel model er kilden, skærer V-fræseren inden for det omrids, som modellen har ved Top Z. Brug en model med kun bogstaverne til dette, hvor hvert hul i et bogstav (som i et O) er åbent til bunden af modellen. En maskindel, der har bogstaverne graveret ind i sig, eller som har en lavere plan flade ved siden af omridset, afvises: udskæringen ville tage snit i dens færdige topflade. Vælg i stedet graveringens kanter.

Når råemnet er kilden, skærer V-fræseren inden for råemnets omrids. Et råemne, der rummer en sådan maskindel, afvises også, når udskæringen går så dybt, at den når maskindelen. Det samme gælder for en maskindel med en skrå eller en rund flade over Bottom. Meddelelsen nævner maskindelen. Hvis du kun vil tage snit i råemnet over maskindelen, skal du sætte Bottom over maskindelen.

Et valg på råemnet, for eksempel dets topflade, følger den samme regel, når det valgte område dækker topfladen på en sådan maskindel, også på en valgt maskindel ved siden af råemnet. Graveringens kanter og grundfladen rundt om ophøjede bogstaver udskæres. Sæt Bottom til graveringens bund eller til grundfladen: en dybere Bottom afvises. V-fræseren skal også følge graveringens vægge. Når en væg er fladere end V-fræserens frigangsflade, eller når en stejl flade står i den valgte fordybning, afvises V-Carve, og meddelelsen angiver snitdybden. En V-fræser med en større vinkel kan følge en fladere væg. Hvor to vægge mødes i et hjørne på maskindelen, der peger ind i graveringen, skal de være stejlere end frigangsfladen. Sæt Top til højden af maskindelen ved siden af det valgte omrids: når maskindelen er højere end Top dér, tager V-fræserens frigangsflade snit i den, og V-Carve afvises.

Gitteret i modellen, eller i en maskindel i råemnet, skal vise, hvilken side af det der er udvendig. Et legeme med facetter, der er viklet begge veje, eller med en åben skal, afvises, fordi en gravering i det kan blive overset. Et mellemrum i gitteret, der er bredere end 0.005 mm, giver en åben skal. En model med et lukket hulrum over Bottom afvises også. Reparér gitteret, eller eksportér modellen igen, eller vælg graveringens kanter. Det samme gælder for et valg på råemnet, der dækker topfladen på en sådan maskindel.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Top Z | modellens overside (startdybden) |
| Højder | Bottom Z | 2 under Top Z (spidsens maksimale dybde) |
| Højder | Fremrykdybde | 5 |
| Gennemløb | Plan rydning | fra |
| Gennemløb | Sideværts fremrykning i bunden | 0.25 (vises kun, når plan rydning er slået til) |

Hvor formen er bredere end konussen ved den maksimale dybde, stopper spidsen ved Bottom Z. Den plane rydning tager derefter snit, der gør den bund plan, med den sideværts fremrykning for bunden; er den slået fra, beholder de brede steder det materiale, som konussen ikke når.

**Den største sideværts fremrykning på bunden.** Flat clearing afviser en sideværts fremrykning på bunden, der kan efterlade en kam i fuld dybde. Grænsen er halvdelen af den bredde, keglen tager snit i ved den største dybde: en 90 graders V-fræser i 2 mm dybde må højst have 1.990 mm. Den skarpe spids efterlader små rygge ved hver sideværts fremrykning; en note nævner dem, når de er høje.

**Almindelige afvisninger:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve tager snit med keglen på en V-fræser og kræver en affasningsfræser); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (keglen har for kort spor til den største dybde); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (den sideværts fremrykning på bunden efterlader bånd, som værktøjet ikke kan nå); "V-Carve needs Top of Part Z: set the height" (angiv højden for maskindelens overside); "this model has a flat floor ... mm under Top beside that outline" (modellen har en flad bund under Top ved siden af omridset); "this model closes a hole of that outline under Top" (modellen lukker et hul i omridset under Top); "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" eller "that is wound inside-out" (også et lukket hulrum over Bottom of Part Z: sæt Bottom over det); "the picked recess has a steep finished face that the V-bit cannot follow" (den valgte fordybning har en stejl færdig flade, som V-fræseren ikke kan følge); "this part stands over Top of Part Z beside the picked area" (maskindelen rager op over Top ved siden af det valgte område).

<a id="2d-chamfer"></a>

## 2D-affasning

<!-- catalog:examples:start -->
**Eksempler**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Snitbillede af affasningsværktøjets konus, der ligger langs affasningsfladen.](../../../operation-paths.svg#Chamfer2D)

**Til:** at bryde en overkant med en affasningsfræser i ét gennemløb: Værktøjets konus ligger på affasningsfladen. Vælg den frem for Afgratning til en affasning med en angivet bredde på 2D-kanter.

**Valg:** de kanter eller flader, hvis overkant skal have affasningen. Kræver et værktøj med konus (affasningsværktøj), hvis konus passer til vinklen.

En opretstående 2D-affasning på lukkede løkker med en spidsforskydning på nul har et **Start point** og et **Exit point**, både på operationens side og gennem MCP. Hver løkke skæres stadig i et helt omløb i sin egen retning med indkørsel og udkørsel ved den valgte søm. Når de to udpegede punkter havner på forskellige løkker, skæres startløkken først og udkørselsløkken sidst. To separate sæder på én løkke, åbne eller blandede forløb, input fra en skitse, et vippet værktøj og en spidsforskydning afvises med en meddelelse, der nævner det ved navn.

I en opretstående opspænding med råemne kan en placeret DXF-profil eller valgte lukkede skitsekæder styre operationen uden en model af maskindelen. **Auto** aflæser indlejringen i hver profil: Ydre løkker er kanter på fremspring, og huller er boringskanter. **Inside** og **Outside** bruger den angivne materialeside. Hver valgt kæde skal være lukket og bevare et område, der ikke er tomt, på gitteret på 0.000001 mm. En åben kæde eller en kæde, der klapper sammen på gitteret, får hele udvalget afvist med en meddelelse, der nævner kæden ved navn, i stedet for at den forsvinder uden varsel ved siden af en anden kæde.

En skitse giver ingen tilladelse til at skære i en maskindel, der skal bevares. De eksisterende kontroller af konus, rækkevidde, spidsforskydning, sikkerhedsafstand og postprocessering gælder. Cirkulære skitsekæder bruger buetilpasning i XY inden for tolerancen og kan postes som G2/G3; lige sider forbliver lineære. Før der genereres nogen bane, kontrolleres hvert valgt par ved alle spidsforskydninger og materialesider. Sammenfaldende kæder, modstridende samplede begrænsninger og indeholdte kæder, der deler en kant, afvises med begge navne. At vælge en anden side omgår ikke kontrollen.

Kontrollen bruger de samplede omrids, der er afrundet til gitteret, og ikke de nøjagtige relationer mellem de oprindelige kurver. En sammenhængende begrænsning, der et sted ligger strengt uden for et andet område og et andet sted ligger længere inde i det end den tilladte afvigelse for parret, afvises, også selv om den boolske oprydning mister dens tynde afklippede areal. De eksisterende kontroller af, hvor dybt omridsene overlapper hinanden, og af indadgående indtrængning gælder også. Ugyldig kontrolleret gitteraritmetik eller overløb i den afvises med en meddelelse, der nævner det ved navn.

Den tilladte afvigelse for parret lægger begge kæders faktiske kordefejl, margener for regneunøjagtighed ved placeringen og 0.000016 mm for gittereffekter sammen. Den ønskede kordefejl er 0.0001 til 0.0005 mm, men grænsen på 1,024 trin (et tusind og fireogtyve) kan gøre den faktiske fejl på en stor bue større. Ved tolerance 0.01 har lige store R4-cirkler en tilladt afvigelse på cirka 0.001012884 mm; lige store R200-cirkler cirka 0.001898476 mm. Nogle krydsninger, der er mindre end den tilladte afvigelse, accepteres stadig; ikke alle overlapninger findes.

Berøring og streng indlejring accepteres ikke i alle tilfælde. Især gælder:

- R4-cirkler, der overlapper med 0.0001 mm, kan få adskilte samplingspunkter og blive postet.
- En form, der er tegnet inden i en anden og rører den eller har et meget lille mellemrum til den, kan blive afvist, når samplingen af en hvilken som helst understøttet kurvetype til lige segmenter får omridsene til at krydse hinanden før afrundingen til gitteret. Ved tolerance 0.01 mm har R4 i `(0,0)` og R2 i `(1.19994,1.59992)` et tegnet mellemrum på 0.0001 mm, men deres samplede omrids krydser hinanden og afvises. Der loves intet største mellemrum, og der er ingen garanti for, at ethvert større mellemrum virker; store kurver ved grænsen på 1,024 trin (et tusind og fireogtyve) kan have større samplingsfejl.
- Meget små reelle berøringer mellem lige kanter kan blive afrundet til sammenfaldende begrænsninger på gitteret og blive afvist.
- En figur med lige sider kan **som tegnet** berøre en anden indefra eller have et positivt mellemrum, der er mindre end gitteret, og derefter blive afrundet delvist udenfor. Hvis den samme sammenhængende kontur når længere ind end den tilladte margen, afvises den. Et lille tegnet mellemrum kan gå tabt; der angives hverken et nøjagtigt største tabt mellemrum eller en garanti for enhver berøring eller indlejret figur. Dette drejer sig om afrunding til gitteret, adskilt fra sampling af kurver. Berøringer kun udefra og en samplet figur, der bliver indenfor efter afrunding, afvises ikke som noget nyt på grund af denne afrundingsgrænse.

Kontroltilfældene på gitteret med lige vægge, med skrå kanter, der bliver indenfor, med adskilte figurer og med indlejrede figurer kan generere og postprocesseres. Kontroltilfældene med bue/skrå væg postprocesseres også ved standardsamletolerancen og ved en samletolerance på 0.00001 mm. Et kontroltilfælde med en indvendig cirkelberøring i en akseretning genererer, men det eksisterende fund "cross in XY at shared depth" (krydsning i XY i fælles dybde) spærrer for postprocesseringen. En indvendig skråning uden for gitteret og en indvendig cirkelberøring i en retning, der ikke er samplet, afvises. Dette er bestemte kontroltilfælde, ikke et løfte om enhver tegning med den samme brede beskrivelse. Gennemgå den navngivne afvisning og den genererede bevægelse; generering alene garanterer ikke tilladelse til at postprocessere.

Ved en spidsforskydning forskellig fra nul afvises en forskudt føring, der har en overlapning med en valgt naboføring, også med kædens navn; den eksisterende kontrol af sikkerhedsafstanden lempes ikke af samplingsmargenen. Den eksisterende test af forskydningsbåndet har også en gittergrænse: en overlapning eller et mellemrum mellem båndene, der er mindre end gitteret, kan forsvinde ved afrunding. For vægge ved X=0 og X=2 og en mindste kegleradius på 1.0000002 mm er en ideel overlapning mellem båndene på 0.0000004 mm mindre end gitteret. Den nye udvælgelseskontrol ændrer ikke denne eksisterende grænse. Lad indstillingerne under **Boundary** stå på deres standardværdier: keglen i en affasning ligger på den valgte væg, så dens føring kan ikke forskydes eller beskæres af en begrænsning. Denne eksisterende afvisning gælder både for modelkilder og skitsekilder; vælg i stedet andre kæder.

Via MCP skal du angive profilen som kilde for `add_operation` eller bruge `list_features` og `set_operation_geometry` til at vælge dens kæde- eller lag-id'er. Side og retning forbliver operationsparametre. Generér og verificér, før du postprocesserer. Når du gemmer og genåbner, bevares de valgte kæder og banen. Det nye stempelled, der kun gælder affasning fra skitse, gør baner gemt af tidligere PR-builds forældede, så en gammel overlappende bane ikke kan postprocesseres, blot fordi dens input er uændrede. Regenerér den med de nye udvælgelseskontroller. Affasning fra skitse tager også ét fingeraftryk af den nøjagtige primitivgeometri i hver anvendt tegning. Hvis en tegning erstattes under samme navn, kan den gamle bane ikke længere forblive aktuel, blot fordi dens kæde-id'er er uændrede. Redigering af en hvilken som helst anden del af den samme tegning kan også gøre operationen forældet; regenerér den. De kæde-id'er, der bruges til udvælgelse, forbliver stabile. Stemplerne for affasning fra model, afgratning (Deburr) og andre operationer er uændrede.

Hvis du kun vil lave en affasning på en del af en kantsløjfe på en solid model, skal du vælge en eller flere åbne kæder. Sammenhængende valg giver ét forløb. Adskilte kæder giver adskilte forløb. Fræseren kører ind i og ud af hvert forløb på luftsiden. Hvert forløb kræver en modelvæg i affasningsdybden. Når **Top of Part Z** står over den valgte kant, og der ikke findes nogen væg i affasningsdybden under den, aflæser forløbet i stedet væggen lige under den valgte kant, og keglen arbejder ud fra kantens egen højde. Et forløb uden en væg nogen af de to steder afvises: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (den valgte åbne affasningskant har ingen modelvæg i den programmerede affasningsdybde). Lad de **Boundary**-indstillinger til begrænsning, der former området, være slået fra for åbne kæder.

**Do not touch** på fanen Geometry beskytter modelflader eller kantkæder mod en 2D Chamfer. Vælg **Pick protected**, udpeg elementerne, og vælg **Apply**. **Clearance** lægger ekstra afstand til. De øvrige indstillinger for begrænsning (Boundary) gælder stadig ikke. Keglens føring er den valgte kant, så den hverken flyttes eller beskæres omkring et element. Hvert snit, hver indstikning og hver forbindelsesbevægelse kontrolleres mod hele værktøjet: keglen, sporene over den, skaftet og værktøjsholderen. Keglen regnes som en kegle, ikke som cylinderen omkring den. Forbindelser i ilgang hæver sig over et beskyttet element i en oprejst opspænding. En føring, der stadig kommer nærmere end sikkerhedsafstanden, afvises ved navn (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`), og intet postprocesseres. Vælg åbne kæder for kun at lave affasning på de kanter, der går fri. En flade på selve den affasede kant kan ikke beskyttes: keglen skærer i den, og afvisningen nævner den.

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Affasningsbredde | 0.8 |
| Geometry | Affasningsvinkel | 45° |
| Geometry | Side | Auto |
| Geometry | Tolerance | 0.01 |

Bunden indstilles ikke: den følger af bredden og vinklen. Operationen har ingen fane Passes.

**Almindelige afvisninger:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (denne affasningsoperation fører sin flade på en kegle – den kræver en affasningsfræser); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (en femogfyrre graders affasning kræver en halvfems graders kegle; værktøjet har ... grader); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (keglen på ... har ... mm spor, mindre end den dybde på ... mm, som denne flade står i).

På et lukket gennemløb fra en modelkilde skriver 2D Chamfer buer med cirkulær interpolation (G2/G3), hvor buetilpasningen holder sig inden for tolerancen.

## Circular

<!-- catalog:examples:start -->
**Eksempler**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Set fra oven: koncentriske gennemløb, der rydder en cirkulær lomme.](../../../operation-paths.svg#Circular)

**Til:** en rund lomme med et givet centrum og en given radius, fræset med snit i ringe, med en flad bund eller en kuplet bund (**Vault - dome floor**). Vælg den frem for Pocket, når cirklen er et mål, ikke en modelflade.

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Center X / Center Y | 0 / 0 |
| Geometry | Radius | 25 |
| Geometry | Vault - kuplet bund | fra |
| Gennemløb | Sideværts fremrykning / sletmål | 3 / 0 |
| Højder | Fremrykdybde | 5 |
| Tilkørsel / frakørsel | Indkørsel | Indstikning, skruelinjeradius 1 |

En flad Circular tager snittene i alle ringene i ét niveau i én omgang i dybden, med én indkørsel for hvert niveau, på den første ring i rækkefølgen **Pass starts at**. Forbindelsen fra en ring til den næste er en radial tilspænding i snitplanet, der ifølge ringreglen er bevist fri, så værktøjet ikke skal op og køre ind igen ved hver ring. En forbindelse, der ikke kan bevises fri, løftes i stedet, og en note på banen angiver årsagen. Ringenes radier og buerne i hver ring ændres ikke.

En flad Circular kan få et startpunkt og et udkørselspunkt (fanen Geometry eller et klik i viewporten). Hvert punkt læses som en stråle fra cirklens midte; kun dets X og Y tæller. Den første ring i rækkefølgen **Pass starts at** starter på startstrålen, og hver følgende ring starter på den modsatte stråle. På det sidste niveau tager den sidste ring snittet en hel omgang rundt og fortsætter derefter i snitretningen til udkørselsstrålen. Et punkt i midten, uden for cirklen, på en vault-Circular eller på en vippet Circular afvises ved navn. Når der ikke er sat noget punkt, ændres banen ikke.

Med en **Perpendicular** frakørsel forlader den sidste ring i hvert niveau væggen med skæretilspændingen, lige mod cirklens midte, før værktøjet løftes. En ring, der er for lille til frakørslen, har ikke plads til at gå ud til siden: dér kører værktøjet med tilspænding lige op ud af sit eget snit, og banen oplyser det. Når der ikke er sat nogen frakørsel, ændres banen ikke.

En løftet forbindelse kommer ned igen ad den Ramp (rampe) eller Helix, du har valgt. Hvor det ikke er muligt, laver værktøjet i stedet en indstikning. Hvis den indstikning går ned i en søjle, som intet tidligere snit har ryddet, advarer banen med `EntryStandIn` (hver sådan indstikning tælles med), og noten siger "plunged into material at the plunge feed" (indstukket i materiale med indstikningstilspændingen). Advarslen er vejledende: postprocesseringen holdes ikke tilbage. Et værktøj, der ikke er centerskærende, får aldrig den indstikning; dets løftede forbindelser kommer ned igen ad en skruelinje. Et centrum, der ligger en brøkdel af en mikrometer ved siden af mikrometergitteret, forbinder sine ringe i planet ligesom ethvert andet.

En **Vault**-bund beholder rækkefølgen ring for ring: hver ring har sin egen dybdestige, og Circular kører lodret op til **Clearance**-planet for sikkerhedsafstanden, der er sat under **Heights**, krydser dér og kører ind i den næste ring. For eksempel krydser flytningen mellem vault-ringe med Top Z 0 og Clearance Z 10 mm ved Z 10, selv når ringene tager snit under Z 0. En "clearance plane below the first cut level" (sikkerhedsafstandens plan under det første snitniveau) afvises; hæv Clearance, før du genererer.

**Almindelige afvisninger:** "circle radius must be positive" (cirklens radius skal være positiv); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (den sideværts fremrykning skal holde sig inden for fræserens radius – den sidste ring kunne efterlade en uskåret kerne).

## Gevind

<!-- catalog:examples:start -->
**Eksempler**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Visning af værktøjets skruelinjeformede vandring rundt i et indvendigt gevind.](../../../operation-paths.svg#Thread)

**Til:** fræsning af et indvendigt gevind med en skruelinjeformet gevindfræser. Vælg den frem for en snittapcyklus til store gevind, hårde materialer eller en maskine uden spindel til stiv gevindskæring. Delingen kommer fra værktøjet.

**Valg:** huller, fundet med **Detect holes**. Værktøj: en gevindfræser (et snittapværktøj, der angiver delingen).

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Bottom Z | hvert huls egen bund (kan eventuelt tilsidesættes) |
| Gennemløb | Radial tilføring pr. gennemløb | 0.1 |
| Tilspændinger | Medløbsfræsning | til (et højregevind) |

**Et gevind under et tapsænkerhul** skæres fra bunden af tapsænkerhullet og nedad, i den smallere boring under det. Tre tilfælde afvises ved navn, med hullets X Y: en boring, der ikke løber ubrudt ned til gevindets bund ("thread milling cuts only a bore it can see" (gevindfræsning skærer kun i en boring, den kan se)); et gevind, der når op i trinnet, hvor den smalle boring er mindre end én deling dyb over gevindets bund; og et trin, der står inden for gevindets udvendige diameter (major diameter), hvor fræserens fortanding ville tage et snit i det.

**Et gennemgående hul** gevindskæres helt til sin udgang. Fræseren kører forbi udgangen med værdien **Break-through** (fanen Heights). Standard er én deling eller en fjerdedel af stigningen for et gevind med mere end 4 løb, fordi tilkørselsbuen stiger en fjerdedel af stigningen, før gevindet begynder. Hvis du angiver en kortere gennembrydning end denne stigning i buen, har operationen en note, der siger, hvor meget af hullet ved udgangen der ikke har gevind. Fræseren kræver så meget fri plads under maskindelen.

**Almindelige afvisninger:** "thread milling needs at least one hole" (gevindfræsning kræver mindst ét hul); "a thread mill needs a positive pitch to time its helix against" (en gevindfræser kræver en positiv deling at afstemme sin skruelinje efter); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (tilføringen skal ligge mellem nul og den gevinddybde i mm, som denne deling giver); "the thread at (...) reaches into the step ..." (gevindet ved (...) når ind i trinnet); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (trinnet over gevindet ved (...) står inden for gevindets udvendige diameter i mm).

## Bor

<!-- catalog:examples:start -->
**Eksempler**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Set fra siden: en aksial borebevægelse og tilbagekørsel.](../../../operation-paths.svg#Drill)

**Til:** boring med bor, centerboring, gevindskæring og udboring med faste cyklusser. **Detect holes** udfylder hullisten ud fra modellen; en ny Bor-operation starter tom og nægter at generere, indtil den har huller.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | R-plan (tilspændingen starter her) (`top_z` i MCP) | modellens top + 2 mm |
| Højder | Bottom Z | hvert huls egen bund; **Override the hole floors** for at angive en |
| Gennemløb | Cyklus | Auto: værktøjet bestemmer (en snittap skærer gevind, en borestang laver en boring, et bor vælger efter dybden i materialet i forhold til sin diameter); eller Centerboring, Bor, Dybdeboring i trin, Gevindskæring (stiv), Udboring, Bagudboring, Gevindskæring (flydende holder), Rivning, Finboring, Dybhulsboring i trin (fuld tilbagekørsel), Gevindskæring (stiv, spånbrydning) |
| Gennemløb | Dybde pr. boretrin (peck) | Auto (efter cyklussen) |
| Gennemløb | Dvæletid ved bunden | 0 s |

Værktøjer: bor, snittap eller borestang.

I MCP (`add_operation`, `edit_operation` og `list_operation_types`) er `top_z` borecyklussernes R-plan: den højde, hvor ilgangsbevægelsen stopper og tilspændingsbevægelsen starter, ikke hullets munding. En ny Bor-operation sætter som standard `top_z` til 2 mm over modellens top, så værktøjet kører frem fri af fladen, og en snittap får tilløb. Hvis du sætter R-planet på toppen af et hul, genererer og postprocesserer CamCraft stadig operationen og tilføjer en note (`R plane on hole top:`) for at advare om, at der ikke er nogen tilkørselsafstand eller noget tilløb for snittappen.

Auto måler hvert huls dybde fra dets munding, ikke fra R-planet. Luften mellem R-planet og hullet tæller ikke med. Et bor bruger Bor-cyklussen (`G81`) op til én diameter i materialet, dybdeboring i trin med spånbrydning (`G73`) op til fire diametre og dybdeboring i trin med fuld tilbagekørsel (`G83`) derudover. Vælg **Deep peck (full retract)** for at få `G83` på et hvilket som helst hul, for eksempel i et klæbrigt materiale, hvor spånerne pakker sig.

Vælg **Tap (rigid, chip break)** (`chip_break_tap` i MCP) til en snittap, der skal bryde sin spån i et dybt hul eller i et sejt materiale med lange spåner. Snittappen skærer én **Peck depth**, kører baglæns ud af gevindet og fortsætter snittet. Dette er kun sikkert på en styring, der holder spindlen og tilspændingen synkroniseret, mens snittappen kører baglæns ud. Derfor vælges det aldrig automatisk, og det kræver en indtastet dybde pr. trin (den dybde, snittappen skærer før hver tilbagekørsel): Auto afvises, og meddelelsen nævner det ved navn. Kun Fanuc-postprocessoren skriver det, som `Q` på `G84` efter `M29 S`, og kun når dens indstilling **Rigid tap M29 before G84** er slået til. Alle andre postprocessorer afviser operationen, nævner den ved navn og skriver ingen fil. Styringen bestemmer, hvor langt hver tilbagekørsel går (et kort stykke eller til R-planet; Fanuc-parameter 5200 bit 5). Værktøjsbanen og simuleringen viser hver tilbagekørsel til R-planet, som er den længste af de to.

Bor-operationen afviser en ikke-endelig hophøjde, bund, trindybde (peck) eller beregnet bund og nævner den ved navn, før den planlægger boretrinene. En Cross Drill kontrollerer også hver ilgang, der går over i tilspændingen, mod råemnets radius og afviser en ilgang, der krydser spindlen eller placerer borets æg inden for råemnets radius.

Tværhuller er arbejde for drevne værktøjer: de kræver en drejebænk eller et dreje-fræsecenter med revolver. På en fræsemaskine eller en plasma-, vandstråle-, laser-, trådgnist- eller sænkgnistmaskine afviser **Generate** en Cross Drill og nævner den ved navn ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (tværhuller er arbejde for drevne værktøjer - den monterede maskine har ingen revolver)). **Detect holes** på en fræsemaskine springer et radialt hul over og angiver, hvor det er, og hvad du skal gøre: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (det radiale hul blev sprunget over: maskinen er en fræsemaskine uden revolver - bor det i en opspænding, der vender mod det).

En Cross Drill kan bruge en model med reduceret nøjagtighed, når dens gitterfejl efterlader en positiv verifikationstolerance. CamCraft øger den krævede afstand, indkørsel, rækkevidde og sikkerhedsafstand til holderen for at tage højde for denne fejl. Programmet strammer også kontrollerne af ilgang mod maskindelen og af radial ilgang. Hvis fejlen bruger hele tolerancen, skal du importere modellen igen med et højere trinbudget.

**Bore**-cyklussen (en udboring skrevet ud som enkeltbevægelser: ind med tilspænding, derefter ud i ilgang) kræver et spindelstop før tilbagekørslen. Heidenhain, TinyG og Carvera kan ikke gøre det, så de afviser den, med eller uden dvæletid: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (udboring kræver et spindelstop før tilbagekørsel i ilgang - udboring skrevet ud som enkeltbevægelser understøttes ikke af denne postprocessor; afvist, ikke postprocesseret). Almindelig boring med bor er fortsat tilgængelig på disse postprocessorer. Vælg en anden postprocessor eller en anden cyklus.

Hulregistreringen holder koaksiale huller i separate plader adskilt. To boringer, der flugter hen over et lukket hulrum (en væg, der er bredere end væggene på hver side af den, så intet lige værktøj når den fra nogen af enderne), er to huller, der hver er blinde ved hulrummet, og ikke ét gennemgående trinhul hen over luften.

I Bor, Udboring og Gevind har hver gruppe for Startpunkt og Udkørselspunkt en **Pick**-knap: et klik på et hul indskriver centrum af det hul. Et klik, der ikke rammer et hul, indskriver ingenting, og statuslinjen siger det. En Bor-operation, der skærer gevind (**Tap (rigid)**, **Tap (floating holder)** eller Auto med en snittap), afviser et hul, som intet har boret. CamCraft aflæser råemnet inden for gevindets kernecirkel fra toppen ned til snittappens laveste punkt, og det materiale, som de tidligere operationer i opspændingen efterlader, hvor råemnet er i vejen. Et hul, der stadig er lukket, afvises, og meddelelsen nævner det med dets position, den højde, der står i vejen, og den kernediameter, der skal bores: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (tilføj en boreoperation med mindst kernediameteren, dybere end snittappen, før snittappen). Hvis der ikke er udført noget snit forud, eller et forudgående program ikke kan læses, regnes hullet som ikke åbent. En opspænding uden råemne regnes aldrig som luft, så kun det forudgående program kan åbne hullet dér. Hvis Bor-operationen flyttes til efter snittappen, markeres snittappen som forældet.

Bor, Udboring og Gevind rapporterer ikke længere en overskæring ved hver bevægelse, når et blindt hul har en tynd bund, der står over en lavereliggende åbning, og værktøjet kan være i hullet. Den tynde bund viser ikke længere åbningen nedenunder som en væg i hullet. En væg, der står i hullet, såsom den flade side i en D-boring, eller et hul i modellen, der er smallere end det angivne, tilbageholder stadig postprocesseringen.

**Almindelige afvisninger:** "no holes to drill" (ingen huller at bore med bor); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (spidsen møder stål efter mundingen, før den ønskede dybde i mm - afstem dybden og størrelsen med modellen); "tap leaves no thread core" (snittappen efterlader ingen gevindkerne); en gevindskæring i et hul, der ikke er boret.

## Udboring

<!-- catalog:examples:start -->
**Eksempler**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Visning af cirkulær interpolation inde i et hul.](../../../operation-paths.svg#Bore)

**Til:** udfræsning og færdigbearbejdning af et hul med en skaftfræser, der er mindre end hullet. Strategien **Rings** skærer brede huller i koncentriske ringe, niveau for niveau: på hvert niveau dykker værktøjet i centrum, radiale strøg åbner hvert ringbånd, og den sidste ring færdigbearbejder væggen. Strategien **Helical** udfører snittet i en cylindrisk forsænkning eller et hul op til to gange værktøjsdiameteren uden indstikning (se nedenfor). Vælg Udboring (Bore) frem for en udboringscyklus i Bor (Drill), når der ikke findes en borestang i den rigtige størrelse.

**Valg:** huller, fundet med **Detect holes**.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Fremrykdybde (skruelinjens deling for Helical) | 5 |
| Højder | Bottom Z | hvert huls egen bund |
| Gennemløb | Strategi | Rings (niveau for niveau) |
| Gennemløb | Fjedergennemløb (kun Helical) | fra |
| Gennemløb | Gennemløbet starter ved (kun Rings) | Auto |
| Gennemløb | Sletmål | 0 |
| Gennemløb | Tolerance | 0.01 |

**Pass starts at** bestemmer rækkefølgen af ringene på hvert niveau. **Auto** tager snittene fra centrum og udad og slutter på væggen. Et hul har ingen indervæg, så **Inside** giver den samme rækkefølge. **Outside** skærer først vægringen og arbejder sig derefter ind mod centrum. Hvert niveau starter stadig med dykket i centrum.

**Almindelige afvisninger:** "boring needs at least one hole" (udboring kræver mindst ét hul); "clearance plane below a hole entry" (planet for sikkerhedsafstand ligger under indkørslen til et hul).

For et blindt hul bruger ringafstanden fræserens rækkevidde ved bunden, så en fræser med hjørneradius ikke efterlader en indvendig ryg i bunden. Små huller beholder en enkelt ring, når dens bundbånd mødes. En plan, der kræver mere end 4,096 (fire tusind og seksoghalvfems) ringe, afvises før genereringen; gennemgå hul- og værktøjsstørrelserne.

Siden Udboring har en **Entry**-gruppe (indkørsel): indstikning (standard), **Ramp** eller **Helix**. Vinklerne for tilkørselsrampen og skruelinjen begrænser hver nedkørsel. En indkørsel med rampe eller skruelinje virker ned til et hul, der er 0.025 mm bredere end værktøjet. En Arc-indkørsel afvises, og meddelelsen nævner den ved navn.

En **Ramp**-indkørsel i Udboring (en rampe) går i zigzag langs det første radiale strøg. En indkørselsvinkel, der ikke er angivet, betyder 3 grader. En separat linkvinkel gør den ikke stejlere. Hvis strøget er for kort, angiver banen, at den i stedet bruger en indstikning med indstikningstilspændingen; returnedkørslen til en ring nævnes også i indkørselsnoterne.

### Strategien Helical

Sæt **Strategy** til **Helical** på fanen Passes. For hvert hul kører værktøjet hen over hullet i sikkerhedsafstandens højde og går ned til indstikningshøjden over materialet. Derefter fræser det ét sammenhængende snit i en skruelinje med fræserens skær på den færdige væg, derfra og ned til hullets bund. Ved bunden kører det én hel flad cirkel for at fjerne trinnet efter rampen. Derefter går det fri af væggen ind til centrum og foretager tilbagekørsel. **Spring pass** tilføjer endnu en cirkel ved bunden uden ekstra dybde. I et gennemgående hul fortsætter skruelinjen forbi bunden med gennembrydningsmålet.

Fanen Heights kalder fremrykdybden **Helix pitch**: faldet for hver omgang i skruelinjen. **Climb milling** på fanen Feeds bestemmer retningen (medløb er mod uret, G3). Skruelinjen bruger rampetilspændingen på fanen Lead-in (tilkørsel), når du har angivet en, og ellers skæretilspændingen. Når grænsen **Engagement** på fanen Lead-in (tilkørsel) er slået til, skaleres skruelinjens tilspænding og tilspændingen for den første cirkel ved bunden til grænsen, og banens noter oplyser det. Fjedergennemløbet beholder skæretilspændingen. Niveauforbindelserne på fanen Lead-in (tilkørsel) gælder ikke, fordi skruelinjen ingen niveauer har.

Én skruelinje rydder kun bunden, når fræserens inderste skærkant når ind til centrum. Med en flad skaftfræser er det største hul to gange værktøjsdiameteren (plus to gange sletspånen): en Ø6 skaftfræser skærer huller op til Ø12. **Detect holes** springer et bredere hul over og nævner det. Brug strategien Rings eller et større værktøj til det hul.

En fræser, der ikke skærer over centrum, har en uskåret kerne ved sin akse (en fjerdedel af dens diameter, samme regel som for en indstikning). Skruelinjen skærer kun hullets akse, når cirklen ved væggen holder sig mindst så langt fra den, så det mindste hul for en sådan fræser er dens diameter plus den halve diameter (plus to gange sletspånen): Ø9 med en Ø6 skaftfræser. Et værktøj, der skærer over centrum, har ingen sådan grænse.

**Pass starts at** gælder ikke for strategien Helical, fordi én skruelinje pr. hul ikke har nogen rækkefølge af ringe. Lad den stå på **Auto**.

Eksempel: et M6-tapsænkerhul, Ø11 x 7 dybt, med en Ø6 flad skaftfræser og en skruelinje med en deling på 1 mm. Værktøjet starter skruelinjen 2 mm over materialet (standardhøjden for indstikning) og laver ni omgange ned til bunden. Derefter skærer det én cirkel ved bunden.

**Afvisninger for Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (hullet er for bredt til én skruelinje med fræseren: skruelinjen efterlader en kerne ved bunden); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (skruelinjen i hullet går for stejlt ned: sæt fremrykdybden (skruelinjens deling) til den viste værdi eller mindre) (værdien er rundet ned, så du kan indtaste den, som den vises). En skruelinje, der er stejlere end 15 grader, er tæt på at være en indstikning. Det sker i et hul, der kun er lidt bredere end værktøjet. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (hullet er for lille til en skruelinje med en fræser, der ikke skærer over centrum); "Pass starts at ... is not available with the Helical strategy" (indstillingen er ikke tilgængelig med strategien Helical).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
