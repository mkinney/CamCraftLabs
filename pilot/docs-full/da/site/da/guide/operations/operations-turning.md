+++
title = "Operationer til drejning"
description = "Et afsnit for hver type drejning: hvad den er til, dens vigtigste indstillinger og standardværdier, det værktøj, den bruger, og de afvisninger, du med størst sandsynlighed møder."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side er referencen for typerne i gruppen **Turning** på båndet [operationer](@/guide/operations/_index.md): Plandrejning, Profilskrubning, Profilsletdrejning, Rilleskrubning, Rillesletdrejning, Afstikning, Gevinddrejning, Affasning, Konusdrejning, Flere gennemløb, Formdrejning og Udboring. Båndet viser dem i et dokument til en drejebænk eller mill-turn (drevne værktøjer). Om selve fanerne, se den side; om hvad en afvisning generelt betyder, se [Sådan læses en afvisning](@/guide/reference/refusals.md).

> **To betydninger af "mill-turn".**
>
> - **Mill-turn (drevne værktøjer)**: en drejebænk eller et center til multitasking-drejebearbejdning, som også fræser med drevne værktøjer i sin revolver, normalt med en C-akse og undertiden en Y-akse. Det er den maskintype, som CamCraft kalder **Mill-turn**: den indbyggede `millturn.mch` (Multitasking 5-axis) og fanen **Mill-turning** på båndet.
> - **Drejning på en fræsemaskine**: en fræsemaskine brugt som drejebænk. Maskindelen roterer i fræsemaskinens spindel, drejeværktøjerne står på bordet, og hvert værktøj har sin egen nulpunktforskydning. Opspændingstilstanden er tilgængelig via MCP efter undersøgelsen i #2580. Den tillader drejning og et Bor i centrum, men afviser fræsning og boring af tværhuller. Det komplette forløb med brugerflade og postprocessering er endnu ikke tilgængeligt.
>
> I denne vejledning betyder "mill-turn" altid typen med drevne værktøjer.

Længder er i mm (tommer i et tommedokument), tilspændinger i mm/min (in/min). Standardværdierne nedenfor er dem, en nyoprettet operation starter med: tilspænding 1200, indstikningstilspænding 300, sikkerhedsafstand 25 over råemnets top, maskindelens top-Z ved modellens top, den lave højde (maskindelens bund-Z eller afstikningsplanets Z) ved modellens bund og tolerance 0.05. Plandrejning er undtagelsen: den starter ved råemnets top og plandrejer ned til modellens top. En operation, hvis type ændres, beholder de tal, den allerede havde.

Blå viser operationens bevægelse; stiplet orange viser tilkørsel og tilbagekørsel; grå viser emnet. Disse skematiske figurer er ikke genererede NC-baner og har intet målestoksforhold.

## Det, alle typer drejning har til fælles

**Start- og udkørselspunkter.** En type drejning arbejder ud fra modellen drejet om dens akse: dens grænse er den drejede profils egen silhuet, aflæst mellem de to højder, og indstillingerne for begrænsning gælder ikke. Alle typer undtagen Gevinddrejning har et **Start point** og et **Exit point** på fanen Geometry, hver et punkt i drejebænkens (Z, X)-plan (MCP: `picks`, hvor hvert valg angiver sin `z`, og radius aflæses om drejeaksen). Det første gennemløb begynder ved startpunktet, og det sidste gennemløb kører ud ved udkørselspunktet. Når intet punkt er angivet, er banen den samme som før. Gevinddrejning beholder sin egen startregel. Et punkt, der ikke kan bruges, afvises med en meddelelse, der nævner operationen og punktet:

- Plandrejning, Profilskrubning, Profilsletdrejning, Affasning, Konusdrejning og Flere gennemløb (typerne med spidsskæreplatte): punktet skal ligge i fri luft uden for materialet, ilgangen til og fra det må ikke krydse stangen, og tilspændingsbevægelsen mellem punktet og snittet skal holde spidsen fri af maskindelen. Et umuligt punkt afvises med en meddelelse, der nævner det.
- Rilleskrubning og Rillesletdrejning: klingereglen kontrollerer klingens bredde, ikke én cirkel. Følgende afvises alle: et punkt inden for stangens radius eller før stangens frie ende med en halv klingebredde, en ilgang, der krydser stangen, en tilspændingsbevægelse, hvis bånd berører maskindelen plus sletmålet (så en side af klingen ville gå gennem en rillevæg), en tilspændingsbevægelse, der ikke kommer langs klingens længde, og et punkt på en klingebane, der har en bue.
- Afstikning bevarer snitfugens centrum, begge klingens sideflader og det valgte stykke; den endelige kontrol af snitfugen køres på hele banen. Formdrejning bevarer krumningsprofilen og det radiale snit ved hver dal, og en ændring i Z køres fri af materialet ved den valgte radius. Udboring accepterer en radius på den radiale tilkørsel eller frakørsel mellem den centrerede spids og væggen og, ved den radius, hvor spidsen er centreret, en Z langs den aksiale rute. Udboring kontrollerer spidsen, hovedet og skaftet mod maskindelen, råemnet og de udførte snit og afviser en diagonal rute, som den ikke kan bevise er sikker. Kontrollen af hele skæreplatten omfatter faste emneholdere og roterende bakker, og postprocesseringen gentager den mod emneholderens aktuelle placering. Et valg kan blive afvist ved siden af et lokalt trin, fordi indhylningen for sikkerhedsafstand for de udvendige typer er konservativ.

**Værktøjet.** Hver type kontrollerer sin værktøjstype: Plandrejning, Profilskrubning, Profilfærdigbearbejdning, Affasning, Konus og Multi-Pass bruger en skæreplatte til drejning; Rilleskrubning, Rillefærdigbearbejdning og Afstikning en klinge til indstikning; Gevindskæring en skæreplatte til gevind; Formdrejning en formlære; Boring en borestang. Et forkert værktøj afvises med en meddelelse, der nævner det ved navn ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Skæreplattens spidsrunding, klingens bredde, gevindskæreplattens bredde og profilvinkel samt formlærens båndbredde og kroneradius indstilles på værktøjet, ikke på operationen.

**Spindelaksen.** Drejebænken programmerer alle diametre omkring verdens Z via nulpunktforskydningen. En maskindel, hvis akse hælder væk fra verdens Z eller ligger forskudt fra nulpunktet (origo) med mere, end postprocessoren kan skrive, afvises, både før genereringen og igen i postprocessoren: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it".

**Skærehastighed og tilspænding pr. omdrejning.** En skæreplatte til drejning, en klinge til indstikning, en formlære eller en borestang kan angive drejedata på værktøjssiden: **Surface speed** (m/min, ft/min i et dokument i tommer), **Feed per rev** (mm/rev) og sit eget **Max rpm**. Når det er angivet, poster alle drejetyper undtagen Gevindskæring konstant skærehastighed (G96); uden det postes værktøjets omdrejningstal (G97). Gevindskæring kører altid med konstant omdrejningstal: et synkroniseret gennemløb kræver det. Forslaget på fanen Feeds læser råemnets svingdiameter; når det anvendes, sætter det de tilspændinger i mm/min, der postes som tabellens tilspænding pr. omdrejning.

**Loftet for omdrejningstallet.** En opspænding kan angive det nominelle maksimale omdrejningstal for sin centrerpatron eller spændetang (rækken for emneopspænding på siden Setups). Konstant skærehastighed begrænses til den laveste af maskinens grænse, værktøjets grænse og denne grænse. Et afsnit med konstant omdrejningstal, der ligger over den, afvises i postprocessoren og begrænses aldrig i det stille: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Værktøjsholderen.** Kroppen på et værktøj, der holdes i drejebænken, kontrolleres ved hver bevægelse mod råemnet, sådan som det ser ud i det øjeblik; kun det skærende område må røre materialet.

**Ikke på arbejdsspindlen.** En postprocessor til drejebænk drejer emnet for typerne til drejning og for en boreoperation (Drill) på spindelaksen. En type til fræsning, der sendes til en postprocessor til drejebænk, afvises ("a <kind> operation would be posted on the work spindle
- ..."), medmindre dens bane angiver en C-vinkel: det er arbejde med drevet værktøj, hvor værktøjet roterer, og emnet holdes på C.

## Plandrejning

<!-- catalog:examples:start -->
**Eksempler**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Set fra siden: radiale gennemløb til plandrejning af enden på en roterende stang.](../../../operation-paths.svg#Facing)

**Til:** plandrejning af stangens ende vinkelret på aksen, trinvist ind fra maskindelens top til plandrejningsplanet. Vælg den for at rense enden før profildrejning; en profiltype drejer langs stangen, ikke hen over dens ende.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Plandrejningsplan Z | 25 over råemnets top / råemnets top / modellens top |
| Højder | Skæredybde (aksial tilføring pr. trin) | 0.5 |
| Gennemløb | Tolerance | 0.05 |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

Skæredybden skal holde sig under det dobbelte af skæreplattens spidsrunding, ellers bliver ryggen mellem trinene stående.

**Almindelige afvisninger:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"; "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"; "nothing to face - the facing plane stands at or above the top of both the part and its stock"; "the facing ladder would run ... stations - the stepdown is far too fine ...".

## Profilskrubning

<!-- catalog:examples:start -->
**Eksempler**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Set fra siden: på hinanden følgende gennemløb til skrubning uden for en drejet profil.](../../../operation-paths.svg#ProfileRough)

**Til:** skrubning af den udvendige profil ned ad en række radiale trin, så der efterlades et tyndt lag til en sletspån. Vælg den før Profilfærdigbearbejdning; vælg Multi-Pass til skrubning og færdigbearbejdning i én operation.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Højder | Skæredybde (radialt lag pr. trin) | 0.5 |
| Højder | Sletmål | 0.25 |
| Gennemløb | Tolerance | 0.05 |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

Værktøjet går ind med en indstikning i den ene ende af vinduet og glider ud i den anden.

Profilskrubning accepterer en omdrejningsformet maskindel med en konus og retvinklede skuldre. En generering, der før afviste en sådan model, fordi dens normaler ikke havde nogen fælles rotationsakse, tilpasser nu facetnormalernes fælles punkt igen inden for den sædvanlige afstandstolerance og bruger kun den nye tilpasning, når hver oprindelig kontakt holder sig inden for den tolerance. Kontrollerne for anlæg og afvisning beholder deres grænser, og en maskindel med en stor klump uden for aksen afvises stadig med en meddelelse, der nævner den ved navn.

**Almindelige afvisninger:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"; "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."; "nothing to turn - the height window holds no length of the bar"; "the roughing ladder holds no rung"; "the roughing ladder would run ... radial rungs - the stepdown is far too ...".

## Profilfærdigbearbejdning

<!-- catalog:examples:start -->
**Eksempler**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Set fra siden: ét gennemløb til færdigbearbejdning langs en drejet profil.](../../../operation-paths.svg#ProfileFinish)

**Til:** ét løb med skæreplattens spids langs den færdige profil. Vælg den efter Profilskrubning (eller efter et råemne, der allerede er tæt på).

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Gennemløb | Tolerance | 0.05 |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

Der er ingen skæredybde: ét løb er hele mønsteret.

**Almindelige afvisninger:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"; "nothing to turn - the height window holds no length of the bar"; "the turned profile has nothing to ride".

## Rilleskrubning

<!-- catalog:examples:start -->
**Eksempler**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Set fra siden: på hinanden følgende indstikninger med klingen hen over en rille.](../../../operation-paths.svg#GrooveRough)

**Til:** nedstikning af en rille med en klinge til indstikning, indstikning for indstikning, så der efterlades et tyndt lag på væggene og bunden. Vælg den frem for Profilskrubning, hvor profilen har modslip (en rille, som en skæreplatte med spidsrunding ikke kan nå); færdiggør med Rillefærdigbearbejdning.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Højder | Fremrykdybde | 0.5 |
| Højder | Sletmål | 0.25 |
| Gennemløb | Tolerance | 0.05 |
| Tilspændinger | Tilspænding ved indstikning | 300 |

Klingens bredde er snitfugen: rillen skæres med snit ved centerpositioner hen over vinduet.

**Almindelige afvisninger:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"; "a blade of width ... cuts no band ..."; "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"; "grooving needs a positive stepdown"; "the center sweep would run more than ... passes - the blade is far too narrow for the window ...".

## Rillefærdigbearbejdning

<!-- catalog:examples:start -->
**Eksempler**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Set fra siden: indstikninger med klingen til den færdige rillebund.](../../../operation-paths.svg#GrooveFinish)

**Til:** én indstikning pr. centerposition til rillens bund, uden sletmål. Vælg den efter Rilleskrubning.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Gennemløb | Tolerance | 0.05 |
| Tilspændinger | Tilspænding ved indstikning | 300 |

**Almindelige afvisninger:** afvisningerne for vindue og klinge fra Rilleskrubning og "nothing to groove - the height window holds no length of the bar".

## Afstikning

<!-- catalog:examples:start -->
**Eksempler**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Set fra siden: én radial bane til afstikning mod spindelaksen.](../../../operation-paths.svg#Part)

**Til:** afstikning af den færdige maskindel fra stangen med en klinge til indstikning, ved afstikningsplanet. Trinrækken går ned gennem stangens fulde højde, og det sidste trin sætter spidsen på aksen. Vælg den til sidst.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Afstikningsplan Z | 25 over råemnets top / modellens bund |
| Højder | Skæredybde (radial tilføring pr. trin) | 0.5 |
| Gennemløb | Tolerance | 0.05 |
| Gennemløb | Maskindelen er | Stykket, der afskæres |
| Gennemløb | Tillæg bagpå | 0 |
| Tilspændinger | Tilspænding ved indstikning | 300 |
| Stangfremfører | Indfør stang før snittet / Stangfremføring | fra / Fremførerstop |
| Stangfremfører | Tag maskindelen ud efter snittet / Overfør til modspindel | fra / fra |
| Stangfremfører | Sondebudget | Fra |

**The part is** vælger, hvilket stykke der er den færdige maskindel. **Cut-off piece** beholder det stykke, der afskæres fra den frie ende. **Chuck piece** beholder stykket i centrerpatronen og skærer en stump af den frie ende. Hele snitfugen bliver på skrotsiden af afstikningsplanet.

**Back stock** flytter hele snitfugen væk fra afstikningsplanet. Maskindelen beholder så meget materiale på sin endeflade til et senere gennemløb med plandrejning. Nul placerer klingens sideflade på planet.

Fanen for stangfremføring former ingen værktøjsbane: den angiver, hvad det postede program signalerer omkring snittet. **Transfer to sub-spindle** afvises i programkontrollen på en maskine, der ikke angiver nogen anden spindel. Et **Probe budget** poster en måling af den færdige maskindel og tilbageholder postprocesseringen, når materiale står højere over modellen, end budgettet tillader.

**Almindelige afvisninger:** "nothing to part - the parting plane stands off the end of the bar"; "nothing to part - the parting plane stands in the air past the bar's top"; "parting needs a positive stepdown".

## Gevindskæring

<!-- catalog:examples:start -->
**Eksempler**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Visning af synkroniserede, skrueformede gennemløb til gevindskæring på en roterende stang.](../../../operation-paths.svg#Threading)

**Til:** gevindskæring med enkeltskær af et modelleret gevind (et omdrejningsformet V-tværsnit) med en skæreplatte til gevind, i gennemløb med stigende dybde. Alle gennemløb går mod centrerpatronen.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Gennemløb | Tolerance | 0.05 |
| Gennemløb | Deling | 2 |
| Gennemløb | Dybde | 1.08 |
| Gennemløb | Tilføring | 0.4 |
| Gennemløb | Gevindretning | Højregevind |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

V-formens vinkel kommer fra værktøjet (dets profilvinkel), ikke fra operationen. Højregevind postes med M03; venstregevind med M04, med skæreplatten monteret til omvendt rotation. Gevindskæring poster et konstant omdrejningstal (G97).

**Repeat each depth**, der som standard er slået fra under Passes, gentager hvert skrubningsgennemløb ved samme dybde, flanke og fase på skruelinjen. Den gentager ikke færdigbearbejdningsgennemløbene eller fjedergennemløbene i gevindbunden. G32/G33-output indeholder disse gentagne gennemløb; G76-cyklusser til Fanuc og Tormach PathPilot afviser indstillingen, fordi deres cyklusser kun skærer hver skrubningsdybde én gang.

Med postprocessorindstillingen **G76** til Fanuc beskriver overmålet til færdigbearbejdning og antallet af fjedergennemløb de verificerede gennemløb. Det metriske standardgevind skriver nu `R0.4` i stedet for `R0` for at undgå et ekstra gennemløb i fuld dybde. G32 er fortsat standardoutput. G76 afviser skiftende tilføring, et gevind i ét gennemløb eller en dobbelt flankevinkel uden for 0, 29, 30, 55, 60 eller 80 grader. Den afviser også en plan med afrundede NC-ord, der ikke kan stemme overens med det verificerede antal gennemløb. Det er softwarekontroller; Fanucs adfærd ved G76 med flanketilføring kræver stadig en prøvekørsel på styringen. Læs programmet, og bekræft styringens cyklus før bearbejdningen.

Gevindkernen afviser en deling, dybde eller tilføring, der ikke er endelig og positiv, og en tilspænding eller indstikningstilspænding, der ikke er endelig, og nævner den ved navn. Den skriver ingen bevægelser for dem.

**Typiske afvisninger:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (intet at skære gevind i - der står ingen gevindbund i vinduet ned fra stangens overflade: gevindskæring skærer et MODELLERET gevind); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (skæreplattens bredde passer ikke til delingen - V-formen er bredere end den rille, den skulle skære); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (gevindets dybde går forbi aksen ved stangens topradius); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (gevindets dybde ligger inden for dets egen tolerance, så bunden ikke kan skelnes fra toppen - gør gevindet dybere, eller stram tolerancen); "the bar's axis stands ... degrees off the spindle ..." (stangens akse afviger fra spindlen); "the thread would run more than ... turns ..." (gevindet ville få for mange omgange); "threading needs a positive pitch" (gevindskæring kræver en positiv deling) (eller dybde eller tilføring).

## Affasning

<!-- catalog:examples:start -->
**Eksempler**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Set fra siden: et drejegennemløb hen over en modelleret affasning.](../../../operation-paths.svg#Chamfering)

**Til:** at følge en affasning, som modellen allerede har, i en angivet vinkel med en skæreplatte til drejning. Vælg den frem for Profile Finish for at skære én modelleret kegle for sig inden for et smalt vindue.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Gennemløb | Tolerance | 0.05 |
| Gennemløb | Vinkel fra cylinderen | 45° |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

**Typiske afvisninger:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (modellen er ikke en affasning med den angivne vinkel i dette vindue - dens overflade afviger fra den definerede kegle ved positionen; modellér fladen, eller indsnævr vinduet til den); "a chamfer of ... degrees is a face - facing is its own kind" (en affasning med denne vinkel er en planflade - plandrejning er sin egen type); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (en affasning med denne vinkel er en cylinder - typen kan kun håndtere en kegle).

## Konus

<!-- catalog:examples:start -->
**Eksempler**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Set fra siden: et drejegennemløb langs en modelleret konus.](../../../operation-paths.svg#TaperTurning)

**Til:** at følge en modelleret konus mellem to angivne diametre med en skæreplatte til drejning.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Gennemløb | Tolerance | 0.05 |
| Gennemløb | Bunddiameter / topdiameter | 20 / 16 |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

Diametrene er et løfte, som modellen skal holde inden for tolerancen.

**Typiske afvisninger:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (modellen er ikke den definerede kegle - dens overflade afviger fra konuslinjen ved positionen; skrub stangen tæt på den, eller indarbejd keglen i modellen med en profil); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (diameteren er ikke et gyldigt mål - konussens ender ligger på aksen eller ...); "a taper that stands on the axis at both ends is a line, not a part ..." (en konus, der ligger på aksen i begge ender, er en linje og ikke en maskindel).

## Flere gennemløb

<!-- catalog:examples:start -->
**Eksempler**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Set fra siden: skrubnings- og færdigbearbejdningsgennemløb langs en drejet profil.](../../../operation-paths.svg#MultiPassTurning)

**Til:** skrubning og færdigbearbejdning af den udvendige profil i én operation: stigen fra Profile Rough og derefter færdigbearbejdningsgennemløb, der fordeler sletspånen mellem sig. Vælg den frem for et par med Profile Rough og Profile Finish, når ét værktøj klarer begge dele.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Gennemløb | Tolerance | 0.05 |
| Gennemløb | Fremrykdybde | 0.5 |
| Gennemløb | Sletmål | 0.25 |
| Gennemløb | Færdigbearbejdningsgennemløb | 3 |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

**Typiske afvisninger:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (drejning med flere gennemløb uden et færdigbearbejdningsgennemløb efterlader materialet stående - færdigbearbejdningen har ansvaret for profilen); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (så mange færdigbearbejdningsgennemløb er en poleringssekvens og ikke et drejeprogram - typen sætter en øvre grænse for stigerne); afvisningerne fra Profile Rough vedrørende fremrykdybde og sletspån.

## Form

<!-- catalog:examples:start -->
**Eksempler**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Set fra siden: et formværktøj, der laver en indstikning i en buet rille.](../../../operation-paths.svg#FormTurning)

**Til:** at indstikke en modelleret form (en omdrejningsrille med buet bund) med et formværktøj, hvis slebne runding passer til den. Vælg den frem for Groove Rough, når bunden er en bue, som formværktøjet har.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Gennemløb | Tolerance | 0.05 |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

Der er ingen dybde at indstille: modellen angiver den, og rundingen kommer fra værktøjet.

**Typiske afvisninger:** "nothing to form - no surface stands ... down from the bar in this window ..." (intet at forme - der står ingen overflade ned fra stangen i dette vindue); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (en runding med denne radius er slet ikke en bue - en flad bund kræver et bredt blad); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (båndet med denne bredde er slebet ud over rækkevidden af sin egen runding - slib smallere, eller gør rundingen fladere); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (vinduet indeholder flere formede overflader, end denne kerne vil programmere i én operation; del vinduet); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (rundingen, der passer til rillebunden ved positionen, ligger på aksen eller går gennem den - det er et hul, og huller er udboringsarbejde).

## Boring

<!-- catalog:examples:start -->
**Eksempler**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Set fra siden: en borestang, der følger væggen i et eksisterende hul.](../../../operation-paths.svg#BoringTurning)

**Til:** drejning af den indvendige væg i et hul, som maskindelen allerede har, med en borestang, der følger væggen med sin spids. Vælg den til en indvendig diameter, som modellen har; hvor modellen er massiv på aksen, afviser den, da udboring ikke borer med bor.

| Fane | Indstilling | Standard |
|---|---|---|
| Højder | Sikkerhedsafstand Z / Maskindelens top Z / Maskindelens bund Z | 25 over råemnets top / modellens top / modellens bund |
| Gennemløb | Tolerance | 0.05 |
| Tilspændinger | Tilspænding / tilspænding ved indstikning | 1200 / 300 |

Det mål, boringen holder, kommer fra borestangens spidsrunding, som indstilles på værktøjet.

**Typiske afvisninger:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (intet til udboring - der står intet åbent hul i vinduet: ved positionen er der massivt metal på aksen, og boring med bor er ikke denne operations opgave); "the window's bottom stands within the nose's reach of the hole's floor ..." (vinduets bund ligger inden for spidsens rækkevidde af hullets bund); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (vinduets top ligger inden for spidsens rækkevidde af et loft - sænk den øverste Z-værdi til højst den angivne); "nothing to bore - the window holds no wall off the axis" (intet til udboring - vinduet indeholder ingen væg væk fra aksen).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
