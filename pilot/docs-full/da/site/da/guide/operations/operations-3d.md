+++
title = "Operationer til 3D-fræsning"
description = "Et afsnit for hver type 3D-fræsning: hvad den bruges til, dens vigtigste indstillinger og standardværdier, hvad den udvælger, og de afvisninger, du med størst sandsynlighed vil møde."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side er opslagsværket for typerne i gruppen **Milling 3D** på båndet [operationer](@/guide/operations/_index.md): 3D Pocket, 3D Finish og Deburr. Om selve fanerne, og hvad et klik udvælger, se den side; om hvad en afvisning generelt betyder, se [Sådan læses en afvisning](@/guide/reference/refusals.md).

Længder er i mm (tommer i et tommedokument), tilspændinger i mm/min (in/min). Standardværdierne nedenfor er dem, en nyoprettet operation starter med: tilspænding 1200, indstikningstilspænding 300, medløbsfræsning slået til, sikker højde 25 over råemnets top, top ved modellens top, bund ved modellens bund, fremrykdybde 5 og sideværts fremrykning 3. En operation, der skifter type, beholder de tal, den allerede havde. En ny 3D Pocket, der oprettes med et værktøj, sætter radius for skruelinjen ved indkørsel til 0.4 x værktøjsradius, afrundet til 0.01 mm og begrænset til værktøjsradius. Uden et værktøj er skruelinjens startradius 1.

De tre typer arbejder ud fra selve modellen: det område, de arbejder i, er modellens skygge set ovenfra, og niveauer, overflader og kanter kommer fra modellens facetter. Deburr kan indsnævre sit sæt af kanter med udvalgte kæder, som beskrevet nedenfor. 3D Pocket og 3D Finish bruger indstillingerne for begrænsning på fanen Geometry (indeslutning, forskydning, ekstra begrænsninger) til at bearbejde et mindre område; **3D Pocket** understøtter også beskyttede flader og kanter med **Do not touch** (skærene, skaftet og værktøjsholderen holdes fri ved hvert snit, hver indkørsel, hvert skalløft, hvert restgennemløb og hver forbindelse i ilgang med den indstillede sikkerhedsafstand **Clearance** plus **Stock to leave**, og de fremhæves i visningen, mens de er valgt). Deburr har intet område, der skal begrænses.

**Inkompatibel filændring:** Beskyttelsen Do not touch bruger projektformat version 73. Builds, der kun læser version 72 eller tidligere, afviser den nyere fil i stedet for at droppe beskyttelsen. Ældre projekter indlæses med tom beskyttelse. Behold en ældre kopi, når du har brug for et ældre build.

I en opspænding til fræsning, der er justeret efter maskindelen, læser **3D Pocket**, **3D Adaptive** og **3D Finish** modellen, højderne og indstillingerne for området i den opspændings koordinatsystem. Udvalgte kildeflader og indstillingerne for begrænsning understøttes dér. Dette aktiverer ikke vipning af operationsplanet eller andre uverificerede typer; de får stadig afvisninger, der nævner dem ved navn. Se [Opspændinger](@/guide/set-up/setups.md).

Hver type kontrollerer sit værktøj: 3D Pocket tager snit med en flad skaftfræser, kuglefræser eller torusfræser, 3D Finish med en kuglefræser (eller, kun i mønsteret Waterline, en flad skaftfræser eller torusfræser), Deburr med en affasningsfræser. Et forkert værktøj afvises med dets navn ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), og et dokument uden et egnet værktøj får besked om at tilføje et til værktøjsbiblioteket.

Blå viser operationens bevægelse; stiplet orange viser tilkørsel og tilbagekørsel; grå viser emnet. Disse skematiske figurer er ikke genererede NC-baner og har intet målestoksforhold.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Eksempler**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Visning af gennemløb til skrubning i på hinanden følgende niveauer rundt om en 3D-model.](../../../operation-paths.svg#Pocket3D)

**Til:** skrubning af en 3D-maskindel niveau for niveau, fra Top Z ned til Bottom Z. I hvert niveau rydder værktøjet rundt om det materiale, der rager op over niveauet, så niveauerne følger modellens form i stedet for én flad bund. Vælg den frem for 2D Pocket, når maskindelen er en 3D-form, og lad materiale blive tilbage, som en 3D Finish kan fjerne.

**Udvalg:** intet nødvendigt; den skrubber rundt om hele modellen. Operationer før den i programmet tæller med: den tager kun snit, hvor deres materiale stadig står.

En bane til skrubning af hele modellen rydder helt ud til råemnets omrids, også materiale langt uden for modellens silhuet. Ved et indhak, der er åbent til siden, kører den forbi den åbne kant, så den ikke efterlader en kam på grund af værktøjsradius. Andre maskindele forbliver beskyttet; en bane, der laver snit i en af dem, giver en advarsel og kan ikke postprocesseres. Udvalgte områder og områder styret af begrænsninger beholder deres angivne grænser. **3D Adaptive** bruger den samme skrubbebane med sin adaptive strategi.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Fremrykdybde | 5 |
| Højder | Hop under den sikre højde (tilbagekørsel Z) | fra: hver forbindelse går op til den sikre højde (Clearance Z) |
| Gennemløb | Sideværts fremrykning | 3 |
| Gennemløb | Sletmål | 0 |
| Gennemløb | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Gennemløb | Gennemløb starter ved | Auto (Inside, Outside: læses af Waterline, Offset rings og reserveniveauer i Adaptive) |
| Gennemløb | Optimal load (% af D) | ca. 14.6 (bruges af Adaptive og Offset rings) |
| Gennemløb | Metode (kun Adaptive) | Spiral (Trochoidal) |
| Gennemløb | Forskudte skaller | fra |
| Gennemløb | Restskrubning | fra |
| Gennemløb | Optimering af tilspænding | fra |
| Tilkørsel / frakørsel | Indkørsel | Skruelinje, radius efter værktøjets størrelse (1 uden et værktøj); Indstikning, Rampe og Bue er også mulige |
| Tilkørsel / frakørsel | Mellem gennemløb / Mellem niveauer | Bliv nede / Sikkerhedsafstandsplan |

Adaptive planlægger hvert niveau med konstant belastning; et niveau, som dens planlægger afviser, skæres med Offset rings, og banen oplyser det. Et sådant niveau starter sine ringe dér, hvor **Pass starts at** angiver (Inside eller Outside); med Auto beholder det rækkefølgen fra Offset rings, og en note på banen nævner siden. Under Adaptive vælger **Method** Spiral eller Trochoidal. Trochoidal rydder hvert niveau med sløjfer, der bliver inden for det niveaus område. Sløjferne går ind via deres egen skruelinje til udboring og forbindes over tilbagekørselsplanet, så indstillingerne for indkørsel og forbindelser læses ikke på et trochoidalt niveau. Et niveau, som sløjferne ikke kan skære, skæres efter Spiral-planen, og banen nævner dets Z. Offset shells og restskrubning beholder Offset rings. **Offset shells** lader ringene følge modellens overflade mellem niveauerne, så en stejl væg skæres som med en waterline i stedet for som en trappe. **Rest roughing** tilføjer en afsluttende række niveauer med det halve trin til det, niveauerne lader stå. **Feed optimization** sænker tungere indgreb til under den programmerede tilspænding (aldrig over den).

**Den største sideværts fremrykning.** En sideværts fremrykning, der er bredere, end værktøjets spids rydder, efterlader rygge mellem rækkerne i Zigzag og Auto eller en stolpe midt i ringene i Waterline. Grænsen afhænger derfor af spidsen, og ringe tager halvdelen af den sideværts fremrykning for rækker:

| Værktøj | Zigzag og Auto | Waterline |
|---|---|---|
| Skaftfræser med skarpe hjørner | diameteren | den halve diameter |
| Torusfræser | den flade del (diameteren minus to hjørneradier) eller 0.6 af diameteren, den største af dem | halvdelen af det |
| Kuglefræser | 0.6 af diameteren | 0.3 af diameteren |
| Vendeskærsfræser med en indstillingsvinkel under 90 grader | den flade del ved spidsen: 48.4 mm for 45-graders fræseren til planfræsning, selvom dens angivne diameter er 60 mm | halvdelen af den flade del ved spidsen: 24.2 mm |

En kuglefræser eller en torusfræser med en stor hjørneradius efterlader ved sin grænse rygge på højst en tiendedel af sin diameter.

En større sideværts fremrykning afvises med en meddelelse, der nævner den ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (den sideværts fremrykning efterlader bånd, som værktøjet ikke kan nå)). Rotary Offset og Multi-Axis Rough har de samme grænser.

Når **3D Adaptive** skifter tilbage til Offset rings, udløser den advarslen **Adaptive fell back to Offset rings**, som tæller én for hvert niveau (og område), hvor der skiftes tilbage. Status på operationssiden viser hver note om tilbageskiftet under advarslen: noterne nævner hvert område, og hvorfor den adaptive planlægger ikke kunne lave snit i det. For eksempel beholder en offset shell Offset rings, fordi den adaptive plans løftede returbevægelser påvises på et plan. Advarslen om tilbageskift er vejledende: **postprocesseringen holdes ikke tilbage**, fordi ringene stadig bliver verificeret. En advarsel om kollision eller gouge blokerer stadig for postprocessering. Vil du ændre planen, skal du undersøge det nævnte område, justere dets strategi eller parametre og derefter generere igen.

**Forbindelser ved siden af efterladt materiale.** Hvor en tidligere operation har efterladt materiale på en væg (for eksempel en sletspån eller et værktøj, der er for bredt til et hjørne), kører en forbindelsesbevægelse, der går ned ved siden af væggen, ikke i ilgang gennem det. Den kører i ilgang ned til lige over det efterladte materiale og fortsætter med indstikningstilspændingen på den samme linje. Med en kuglefræser eller en bull-nose-fræser tæller værktøjets hjørne også med: en ilgang, hvis afrundede hjørne ville stryge gennem det efterladte materiale ved siden af væggen, køres med tilspænding på samme måde. Banens noter angiver det, og Verify afviser med en meddelelse, der nævner den, en ilgang gennem sådant materiale, som stadig findes i et program.

**Almindelige afvisninger:** "nothing to cut: the model fills the pocket at every level" (intet at skære: modellen fylder lommen på alle niveauer); "nothing left to cut - the operations ahead in the program already machined this area" (intet tilbage at skære - de forudgående operationer i programmet har allerede bearbejdet området); "helix radius must be positive and at most the tool radius" (skruelinjens radius skal være positiv og højst lig værktøjets radius); "optimal load must be in (0, 50] % of the tool diameter" (den optimale belastning skal ligge i det angivne interval af værktøjsdiameteren); "retract plane sits inside the material" (tilbagekørselsplanet ligger inde i materialet).

Når der er plads tilbage, men fræseren ikke kan være der, nævner afvisningen værktøjsdiameteren og sletspånen. Brug et mindre værktøj, eller reducer kun overmålet, hvis opgaven tillader det. Dette adskiller sig fra en model, der udfylder alle niveauer, hvor der ikke er noget mål at rydde.

Før en lodret 3D Pocket genereres, kontrollerer CamCraft, om et bredere skaft eller en bredere holder ville nå materiale ved **Bottom of Part Z**. Berøring afvises også. Meddelelsen nævner værktøjet og dets bånd på skaft eller holder: hæv Bottom of Part Z, eller brug et værktøj med længere rækkevidde. Denne forsigtige dybdekontrol medregner ikke plads til siden eller materiale, der er fjernet tidligere, så en dyb opgave kan blive afvist, selv hvor der ser ud til at være sikkerhedsafstand til siden.

3D Pocket har et startpunkt og et udkørselspunkt. Hvert niveau går ned på sin første ring i det punkt, der er nærmest startpunktet. Zigzag-rækker starter fra deres nærmeste ende. Operationen slutter på sin sidste ring i det punkt, der er nærmest udkørselspunktet. Et umuligt valg afvises med en meddelelse, der nævner det. Adaptive og Rest roughing afviser valgene med en meddelelse, der nævner dem.

Et rundt niveau under Adaptive får den korte spiral. Afrundingsstøj fra offset i omridset giver ikke længere en plan, der er tre gange for lang.

En restoperation (3D Pocket, Multi-Axis Rough, rest-2D Pocket eller 2D Adaptive) simulerer de forudgående operationer i sit baggrundsjob. GUI- og MCP-kald reagerer fortsat, mens operationen klargøres.

Når et gennemløb genstarter inde i et niveau efter et hop over Retract Z eller Clearance Z (for eksempel på den anden side af en ø), kontrollerer CamCraft, om en tidligere lige skærende bevægelse i eller under den dybde allerede er passeret hen over genstartspunktet, for at påvise, at hele værktøjsskiven er fri (buer påviser ikke, at hele skiven er fri). Hvis det ikke er påvist, at hele skiven er fri, og **Entry** ikke er **Plunge**, prøver CamCraft disse nedkørsler i rækkefølge uden at krydse en tidligere bevægelse eller lave indstikning i massivt materiale: operationens egen **Entry** (**Helix**, **Ramp** eller **Arc**) fra snitplanet ovenfor; en zigzag-rampe langs gennemløbet (note `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); eller en lige indstikning (note `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Når **Entry** er **Plunge** med et værktøj, der skærer over centrum, eller når det er påvist, at hele skiven er fri, laver genstarten indstikning uden en note.

Hvis værktøjet har **Centre cutting** slået fra, kontrollerer en genstart af et gennemløb inde i et niveau også, om tidligere skærende bevægelser i eller under den dybde har ryddet værktøjets kerne (inden for den halve værktøjsradius eller en fjerdedel af værktøjsdiameteren fra genstartsaksen). Når kernen stadig står i massivt materiale, prøver CamCraft en **Helix** eller en zigzag-rampe langs det første snit og afviser operationen med en meddelelse, der nævner den, hvis ingen af delene kan være der (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Når tidligere snit har ryddet kernen, prøver CamCraft stadig først en ren **Helix** eller **Ramp**; hvis ingen af delene kan være der, afviser den ikke operationen, men laver indstikning over den ryddede kerne med noten `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Valgte flader begrænser rydningen.** En 3D Pocket med et valg af flader rydder kun fodaftrykket af de valgte flader, fundet på samme måde som 3D Finish finder dem og beskåret til bearbejdningsområdet. Et valg, der ikke kan begrænse rydningen, afvises med en meddelelse, der nævner det, og tolkes ikke som hele modellen: ingen flade, en væg set fra kanten langs værktøjsaksen, valg på flere modeller eller et fodaftryk uden for bearbejdningsområdet. En 3D Pocket uden valg, eller på hele entiteten, rydder hele modellen. Ved en lomme, der er åben ud til maskindelens kant, går snittet forbi den åbne kant, ligesom i 2D Pocket; et indhak, der er smallere end værktøjet, afvises med en meddelelse, der nævner det.

**Et værktøj, der ikke skærer over centrum (en planfræser).** CamCraft går ind i hvert niveau i denne rækkefølge: fra fri luft, fri af maskindelen, og derefter en tilspænding ind fra siden; ellers en rampe; aldrig en indstikning i metal. En 3D Pocket på hele modellen går for ethvert sådant værktøj ind i hvert niveau med en indstikning i fri luft uden for råemnet, på Adaptive-planer og på Offset rings og Waterline startet **Outside**. **Stock to leave** gør dette luftbånd bredere, så indkørslen i et niveau stadig sker fra fri luft, når der efterlades materiale. Inde i et niveau går en genstart af et gennemløb efter et løft først ned ved den nærmeste ende, inden for én værktøjsdiameter, af et tidligere lige snit, hvor skiven allerede er ryddet, og kører derfra ind med tilspænding; hvor ingen sådan ende er påvist, gælder indkørselsreglen ovenfor. En sammenkoblings- eller genstartsforbindelse krydser aldrig en tilspændingsbevægelse, der allerede er udført i niveauets dybde. Værktøjet må også lave indstikning, hvor det forudgående program (eller operationens egen restdel i dens grove gennemløb) har ryddet alt under værktøjets skive, så en planfræser, der laver færdigbearbejdning efter en skrubning, dykker lige ned, hvor skrubningen har ryddet materialet, i stedet for at køre på rampe fra toppen.

På niveauer med Offset rings og Waterline, der er startet **Outside**, sker indkørslen fra siden i en ring, som luften ved siden af råemnet når ind til: værktøjet går ned i fri luft ved siden af råemnet og kører lige ind fra den nærmeste kant af råemnet, i stedet for en rampe eller en skruelinje. Denne indføring bruges kun, hvor den er påvist fri mod hele råemnets omrids og ikke krydser niveauets eget snit; ellers beholder ringen indkørslen ovenfor. Ringene på disse niveauer postprocesseres som tilpassede buer, ikke som mange korte linjer.

Med **Entry positions (pre-drilled)** slået til laver hvert niveau i den almindelige niveaustige indstikning lige ned i et påvist hul fra en forudgående boreoperation i den samme opspænding; se [Forboret indkørsel](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft 3D-lomme med skrubning i Waterline-niveauer, der rydder materiale over en buet kuppelformet overflade](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Eksempler**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Visning af parallelle gennemløb til færdigbearbejdning, der følger en buet overflade.](../../../operation-paths.svg#Finish3D)

**Til:** færdigbearbejdning af 3D-overflader med en kuglefræser til en angivet tolerance. Én operationstype rummer alle mønstre til færdigbearbejdning; vælg mønsteret efter terrænet. Brug den, efter at en 3D Pocket har skrubbet maskindelen.

**Valg:** ingen nødvendige; banen dækker hele modellen. Med begrænsningsindstillinger beskæres banen for hele modellen til området, og den forlader og genindtræder gennem sikkerhedsafstandens plan.

**Do not touch** under **Geometry > Boundary > Boundaries** beskytter også modelflader eller kantkæder i 3D Finish. Vælg **Pick protected**, vælg elementerne, vælg **Done**, indstil **Clearance**, og vælg derefter **Apply**. CamCraft indskrænker området for færdigbearbejdning, så hele den sammensatte enhed af værktøjet (skær, skaft og holder) holdes fri fra snitdybderne op til sikkerhedsafstandens plan. Clearance lægges til en positiv **Stock to leave**. Den endelige kontrol omfatter snit, indkørsler, løft og forbindelser i ilgang; en usikker bane afvises og kan ikke postprocesseres. Beskyttede elementer forbliver fremhævet, mens operationen er valgt.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Top Z / Bottom Z | modellens top / modellens bund: den første rings plan og det sidste niveaus |
| Højder | Hop under den sikre højde (tilbagekørsel Z) | fra |
| Gennemløb | Mønster | Parallel |
| Gennemløb | Kamhøjde | 0.05 |
| Gennemløb | Kordetolerance | Auto: en fjerdedel af kamhøjden |
| Gennemløb | Sideværts fremrykning | Auto: ud fra kamhøjde og værktøj efter kamloven |
| Gennemløb | Mindste trin | Auto |
| Gennemløb | Rampe mellem linjer / Rampeindkørsler på ringe | fra / fra |
| Gennemløb | Rampevinkel (ved rampekørsel) | 45° |
| Gennemløb | Sideværts fremrykning på stejle områder (kun Steep and shallow) | Auto |
| Gennemløb | Referencekugle (kun Pencil) | Ingen: alle konkave hjørner |
| Tilspændinger | Gennemløb langs begrænsningen først (kun Parallel) | fra |
| Tilspændinger | Tilspænding langs begrænsningen (med gennemløbet langs begrænsningen) | Auto: operationens tilspænding |

**Boundary pass first** tager ét snit i ét gennemløb langs kanten af Parallel-rasteret før rasterets linjer med den tilspænding, der står i **Boundary feed**. Hver linje starter derefter i materiale, som gennemløbet allerede har skåret, så den kun tager sin sideværts fremrykning. Gennemløbet følger rektanglet omkring rasterlinjerne. Det har disse begrænsninger:

- Det kører kun med mønsteret Parallel. Hvert andet mønster afvises, mens feltet er slået til.
- Det kræver et kugleværktøj. En plan skaftfræser eller en bull-nose afvises, mens feltet er slået til.
- Rektanglet skal være kanten af det område, som linjerne tager snit i. Et rundt eller L-formet område, eller en retning, der er drejet væk fra områdets sider, afvises: gennemløbet ville efterlade en del af kanten uskåret. Meddelelsen nævner det punkt, som gennemløbet ikke når.
- Startpunkter og punkter for udkørsel afvises, mens feltet er slået til.
- Indstillinger for begrænsning, valgte flader og **Do not touch**-elementer klipper gennemløbet ligesom alle andre bevægelser. Gennemløbet følger ikke den kant, de danner. Hvis de gør indsnit i rasteret, afvises operationen, mens feltet er slået til: løsn dem, eller slå feltet fra.

Slå feltet fra for at generere operationen uden gennemløbet.

**Chord tolerance** begrænser fejlen, når tilpassede linjer og buer følger modellen. Den er adskilt fra **Cusp height**, som styrer afstanden mellem gennemløbene. Rækken er skjult for Pencil, Corner og Geodesic, som ikke bruger denne indstilling.

For mønstre, der tilføjer ringe på væggene efter de flade gennemløb, er standarden for **Passes > Steep flanks** **Waterlines**. Vælg **Leave uncut** (`waterlines: false`) for at springe ringene over på sider, der er stejlere end 45°. Operationen advarer om, at de stejle sider forbliver uskårne. Kontrollér det resterende materiale før næste operation. Genereringen afviser operationen, hvis der ikke er noget fladt snit. Waterline, Blend og Morph kræver ringene.

**Fill openings** er **Off** som standard: banen følger modellen med huller og det hele. Giv den en bredde, så dækkes lukkede huller og lommer, som en skive med den bredde ikke kan komme ind i, med et låg ved deres rand, så gennemløbene passerer hen over dem, og deres vægge forbliver uskårne. Låget følger den omgivende overflade hen over åbningen, så gennemløbene forbliver jævne over den. Hvor randen er for høj, for bred eller har for få punkter til den tilpasning, beholder åbningen et plant låg, og banens note angiver, hvor mange der gjorde det. Kontrollen for indskæring bruger stadig den rigtige model. Mønstrene Geodesic, Pencil og Corner kan ikke udfylde åbninger og afvises, idet meddelelsen nævner dem ved navn; ryd **Fill openings**, eller vælg et andet mønster.

Når **Ramp ring entries** er slået til, afvises operationen, hvis en ringrampe ikke kan laves; den erstattes ikke af en lige indstikning, fordi intet beviser, at indstikningen går fri af det resterende materiale. Afvisningen angiver højden på den afviste rampe ("ramp entry at z ... refused" (rampeindkørsel afvist)). Brug en dokumenteret fri tilkørsel eller en anden strategi til færdigbearbejdning.

**Gap link** (`gap_link`) vælger, hvordan 3D Finish krydser et mellemrum mellem forløb på overfladen. **Jump**, som er standard, beholder hoppet med tilbagekørsel. **Straight** forsøger en forbindelse med tilspænding i forløbenes spidshøjder og kontrollerer den fremførte kugle mod modellen. Hvor den linje ville lave et snit i modellen, beholder CamCraft Jump-forbindelsen. Straight garanterer derfor ikke en sammenhængende tilspænding hen over hvert mellemrum. Dette valg gælder for rasterforløbene; geodætiske ringe beholder deres hop. Ældre projekter beholder Jump.

Når **Hop below clearance (Retract Z)** er slået til, kører en forbindelse mellem to ringe på samme niveau i højden for tilbagekørsel. CamCraft kontrollerer den forbindelse mod modellen med den fremførte kugle. Hvis forbindelsen ville røre modellen, kører den i stedet i højden for sikkerhedsafstand. Kun højden på den forbindelse ændres. En forbindelse, der går fri af modellen, beholder højden for tilbagekørsel. Nedkørslen til den næste ring kontrolleres fra den højde, som forbindelsen bruger.

Med en kuglefræser er der ingen fremrykdybde: niveauerne falder med 2 x sqrt(værktøjsradius x Cusp height), så kammen under kuglen er omtrent Cusp height (lidt mere ved en grov Cusp height).

**Plan skaftfræser eller bull-nose (kun Waterline).** Vælg mønsteret Waterline, og angiv en **Stepdown**. Hvert niveau fra Top til Bottom tages som snit i hele sløjfer rundt om maskindelen med lige bevægelser, planlagt med fræserens egen form, så fladt terræn mellem niveauerne beholder trinmærker. Værktøjet kører ikke i ilgang lavere end 1 mm over toppen af modellen og råemnet og kører med tilspænding ned og op derfra. Niveauerne planlægges på det importerede gitter og kontrolleres mod det, ligesom kuglefræserens: et standard-STEP-gitter kan ligge op til 0.005 mm inden for den sande overflade, så en bane, der går fri af gitteret, kan gå op til så langt ind i CAD-modellen. Verify kontrollerer disse snit for indskæringer med den rigtige fræser og måler det materiale, de efterlader. Trinmærker mellem niveauerne vises som en note om kamme og blokerer ikke for postprocesseringen, så en ren Waterline kan postprocesseres. Materiale i et hjørne, der er snævrere end fræseren, nævnes ("... mm left near move <n> where the flat or bull-nose cannot form the model") og blokerer for postprocesseringen: brug et værktøj, hvis radius giver pasning i hjørnet. Alle andre mønstre afviser disse værktøjer, og meddelelsen nævner dem ved navn. Fill openings, indkørsler med rampe, lige forbindelser over mellemrum, en angivet kordetolerance, områdeindstillinger, valgte flader, 'Do not touch'-elementer og valg af start eller udkørsel afvises også for dem, og meddelelsen nævner dem ved navn.

![CamCraft 3D parallelle gennemløb til færdigbearbejdning, der løber jævnt hen over en kugleformet kuppel med en kuglefræser](../../../images/guide/op-3d-finish-parallel.png)

Mønstrene i samme rækkefølge som i listen Pattern:

- **Waterline:** kun ringe i niveau på væggene.
- **Parallel**, **Parallel - multi**, **Scallop:** først linjer hen over det flade terræn (langs én akse, begge akser eller diagonalerne), derefter tager ringene væggene. **Ramp** er Parallel med de skrå indkørsler (rampe) altid slået til.
- **Radial**, **Spiral**, **Morphed spiral:** korder gennem centrum, én kurve, der snor sig indad, eller den kurve med afstande efter hældningen under den.
- **Contour**, **Project:** koncentriske sløjfer af modellens omrids, eller omridset løftet op på overfladen.
- **Steep and shallow:** ringene holder sig væk fra fladt terræn, og væggene får deres egen sideværts fremrykning (Steep stepover).
- **Blend:** linjerne beholder det flade terræn, og ringene får alle forløb på terræn stejlere end 30 grader, så båndet op til 45 grader får snit fra begge, og trappetrinene ved grænsen skæres væk.
- **Flat:** kun bundene.
- **Pencil**, **Corner:** langs hvert konkavt hjørne, hvor de renser det, som en tykkere referencekugle (Pencil) eller operationens egen kugle (Corner) efterlader der.
- **Geodesic:** ringe, der breder sig ud fra modellens åbne kant langs overfladen. Et lukket solidt legeme har ingen åben kant og afvises.
- **Morph:** waterline-ringene plus en ledekurve midtvejs mellem hvert par af niveauer.
- **Flow:** linjer langs overfladens egen retning; på terræn uden en sådan retning bliver de til det lige raster.

**Almindelige afvisninger:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (operationen kræver en kuglefræser som værktøj); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (værktøjet er en plan skaftfræser: mønsteret Parallel tager snit med en kuglefræser - vælg mønsteret Waterline, og angiv dets fremrykdybde, eller brug en kuglefræser); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (med den plane skaftfræser skal fremrykdybden indstilles); "3D finish tolerance ... mm reaches the scallop ceiling" (tolerancen for færdigbearbejdning når loftet for kamme); "no surface reaches within one ball radius of the requested depths" (ingen overflade når inden for én kugleradius af de ønskede dybder); "... needs ... levels (cap ...): refine the spacing or the tolerance" (for mange niveauer: forfin afstanden eller tolerancen); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (for mange rasterlinjer: øg den sideværts fremrykning eller tolerancen); "geodesic needs an open boundary to march from - this model is a closed shell" (geodesic kræver en åben begrænsning at brede sig ud fra - modellen er en lukket skal); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (færdigbearbejdning af plane områder fandt ingen bund inden for de programmerede dybder, som er plan inden for én tolerance); "pencil reference diameter ... does not exceed the op's ball" (referencediameteren for pencil er ikke større end operationens kugle).

3D Finish tager et startpunkt og et punkt for udkørsel. De vælger det hjørne af Parallel-rasteret, hvor snittet starter, og hvor dets sidste gennemløb slutter. Et valg, som rasteret ikke kan overholde, afvises, og meddelelsen nævner det ved navn. Et gennemløb til færdigbearbejdning, der slutter på en væg, kan lave en tilbagekørsel: kontrollen læser ikke længere den tilbagekørsel som en ilgang inde i maskindelen.

<a id="deburr"></a>

## Afgratning

<!-- catalog:examples:start -->
**Eksempler**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Visning af en værktøjsbane, der følger blotlagte kanter på en 3D-model.](../../../operation-paths.svg#Deburr)

**Til:** at bryde blotlagte kanter på modellen med en affasningsfræser: randen på en åben model eller en konveks fold, hvor to flader mødes. Keglen ligger på den brudte kant. Vælg den frem for 2D Chamfer til en let kantbrydning på modellens egne kanter i enhver højde; vælg 2D Chamfer til en affasning med en angivet bredde og vinkel på valgte kanter.

**Valg:** kædevalg af kanter vælger kun de blotlagte kanter i de kæder. Med en hel model, eller med valg uden nogen kantkæde, finder Afgratning kanterne automatisk. Valg af flader udpeger modellen; de begrænser ikke kørslen til den flade. Indstillinger for begrænsning afvises: der er intet område at begrænse. Størrelse og antal gennemløb findes under Geometry; der er ingen separat fane Passes eller Lead in / Lead out (tilkørsel / frakørsel).

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Kantbrydningstilstand | Constant width (eller Constant depth) |
| Geometry | Kantbrydningens bredde | 0.5; vises i tilstanden Constant width |
| Geometry | Brydningsdybde | 0.25; vises i tilstanden Constant depth |
| Geometry | Brydningsprofil | Affasning (Round afvises med den nuværende affasningsfræser) |
| Geometry | Antal gennemløb | 1 (1 til 100) |
| Geometry | Mindste kantvinkel | 40 grader for en ny operation |
| Geometry | Spring runde huller over | fra; valgfri mindste og største huldiameter |
| Geometry | Kanter uden for rækkevidde | Skip with note (eller Refuse) |
| Højder | Vinduets øverste Z / vinduets nederste Z | modellens top / modellens bund |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

På **Geometry** fastholder **Constant width** affasningens **kordebredde** hen over kanten. **Constant depth** fastholder den vinkelrette dybde fra den oprindelige kant til affasningsfladen. Ingen af dem er en direkte Z-forskydning af værktøjsspidsen: CamCraft finder keglens kontaktpunkter med begge tilstødende flader. En åben rand bruger en ortogonal virtuel anden flade. En flade uden en gyldig keglekontakt afvises i stedet for at få et tilnærmet snit.

For eksempel har en korde på 0.5 mm på en 90-graders kant en vinkelret brydningsdybde på 0.25 mm. Sæt **Number of passes** til 2 for at nærme dig den brydning i to lige store trin, fra lille til fuld størrelse. Hvert gennemløb foretager en tilbagekørsel til den sikre højde, før det går ind igen. **Constant width** springer kiler over, der er spidsere end 30 grader; **Constant depth** springer kiler over, der er fladere end 150 grader. Banens noter rapporterer disse oversprungne kanter.

Planerne **Window Top Z / Window Bottom Z** begrænser værktøjsspidsen, ikke selve kanten. En kant, der løber uden for vinduet, afkortes langs sin egen linje. Hvert gennemløb skal kunne være der: "a pass leaves the tip window" betyder, at du skal gøre vinduet større eller bruge færre gennemløb. **Round** er fortsat ikke tilgængelig med en affasningsfræser med spids kegle: "a Round break profile needs a ball-tipped cutter" (en Round-brydningsprofil kræver en fræser med kuglespids); vælg **Chamfer**.

**Inkompatibel filændring:** projektformat version 76 gemmer den nye størrelsesangivelse for kantbrydningen. Indlæsning af en afgratning fra version 75 eller tidligere multiplicerer dens gamle bredde med sqrt(2), så den gamle tilbagerykning fra kanten omregnes til kordebredde på en 90-graders kant, og vælger ét affasningsgennemløb med Constant width. For eksempel bliver en gammel bredde på 0.5 mm til ca. 0.7071 mm. Ældre builds kan ikke læse det nyere projektformat; behold om nødvendigt en ældre kopi, og generér afgratningen igen for at kontrollere dens faktiske fladekontakter før postprocessering.

På Geometry føjer **Exclude the picked edges** valgte kantkæder til listen over udelukkede kanter. Udelukkede kanter forbliver skarpe, også når de tillige er valgt til skæring. En manglende udelukket kæde afvises med angivelse af dens navn.

Den mindste kantvinkel fjerner svage konvekse knæk fra det automatiske kantsæt. Hulfilteret udelader genkendte rande af runde huller inden for det angivne diameterområde. Disse to filtre fjerner ikke en udtrykkeligt valgt kant. Hver oversprunget gruppe giver en note til værktøjsbanen. Ældre filer uden mindste vinkel beholder nul grader, så deres automatiske kantsæt forbliver uændret. Et gemt valg af kantkæder giver nu kun snit på disse kanter og skal genereres igen én gang.

**Unreachable edges** bestemmer, hvad der sker med kanter, der er stejlere, end keglen kan nå. **Skip with note** lader dem være og rapporterer antallet af oversprungne. **Refuse** stopper genereringen, angiver antallet og efterlader ingen værktøjsbane. Kanter uden for højdevinduet tæller ikke med. Læs noterne før postprocessering.

**Almindelige afvisninger:** "Deburr rides its cone over the edge - it needs a chamfer mill" (afgratning fører sin kegle hen over kanten - den kræver en affasningsfræser); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (kantbrydningen når for langt op ad keglens side i forhold til værktøjets sporlængde); "deburr found no exposed edge inside the programmed window" (afgratning fandt ingen fritliggende kant inden for det programmerede vindue); "deburr clearance plane below the window top - the plunge would start inside the cut" (afgratningens plan for sikkerhedsafstand ligger under vinduets top - indstikningen ville starte inde i snittet).

Afgratning tager et startpunkt og et udkørselspunkt. Kæden nærmest startpunktet får det første snit, fra dens nærmeste ende. Kæden nærmest udkørselspunktet får det sidste snit. Et umuligt valg afvises med angivelse af dets navn. Det omfatter et startpunkt og et udkørselspunkt på samme kæde, mens der er andre kæder tilbage.

## På en model med reduceret nøjagtighed

En STEP-model, der er importeret grovere, end importfunktionen lover, markeres som havende reduceret nøjagtighed. 3D-lommefræsning og 3D-sletfræsning kontrolleres stadig mod den, med tolerancer strammet med så meget, som den er grovere: strengere, aldrig løsere. Når overskridelsen opbruger en hel tolerance (for 3D-sletfræsning dens egen kamhøjde), afviser postprocessoren operationen: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Kontrollerne for afgratning læser endnu ikke overskridelsen, så den afvises på enhver model med reduceret nøjagtighed: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
