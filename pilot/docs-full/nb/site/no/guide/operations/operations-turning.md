+++
title = "Operasjoner for dreiing"
description = "Ett avsnitt per type dreiing: hva den brukes til, de viktigste innstillingene og standardverdiene, verktøyet den bruker, og avvisningene du mest sannsynlig vil møte."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden er referansen for typene i gruppen **Turning** på båndet for [operasjoner](@/guide/operations/_index.md): Facing (plandreiing), Profile Rough (profilgrovdreiing), Profile Finish (profilfinkutt), Groove Rough (sporgrovdreiing), Groove Finish (sporfinkutt), Part (avstikking), Threading (gjengedreiing), Chamfer (avfasing), Taper (konisk dreiing), Multi-Pass (flere passeringer), Form (formdreiing) og Bore (utboring). Båndet viser dem i et dokument for dreiebenk eller mill-turn (drevne verktøy). For selve fanene, se den siden; for hva en avvisning betyr generelt, se [Slik leser du en avvisning](@/guide/reference/refusals.md).

> **To betydninger av «mill-turn».**
>
> - **Mill-turn (drevne verktøy)**: en dreiebenk, eller et multitasking-senter for dreiing, som også freser med drevne verktøy i revolveren, vanligvis med en C-akse og noen ganger en Y-akse. Dette er maskintypen som CamCraft kaller **Mill-turn**: den innebygde `millturn.mch` (Multitasking 5-akset) og maskintypen **Mill-turning**.
> - **Dreiing i en fresemaskin**: en fresemaskin brukt som dreiebenk. Delen roterer i fresespindelen, dreieverktøyene står på maskinbordet, og hvert verktøy har sin egen nullpunktsforflytning. Oppspenningsmodusen er tilgjengelig gjennom MCP, etter undersøkelsene i #2580. Den tillater dreiing og en Drill i senter, men avviser fresing og boring av tverrhull. Den komplette arbeidsflyten for brukergrensesnitt og postprosessering er ikke tilgjengelig ennå.
>
> I denne veiledningen betyr «mill-turn» alltid typen med drevne verktøy.

Lengder er i mm (tommer i et tommedokument), matehastigheter i mm/min (in/min). Standardverdiene nedenfor er det en nyopprettet operasjon starter med: mating 1200, innstikksmating 300, sikkerhetshøyde 25 over toppen av emnet, delens topp-Z ved toppen av modellen, den nedre høyden (delens bunn-Z eller avstikkingsplanets Z) ved bunnen av modellen, og toleranse 0.05. Facing (plandreiing) er unntaket: den starter ved toppen av emnet og plandreier ned til toppen av modellen. En operasjon som har fått endret type, beholder tallene den allerede hadde.

Blått viser bevegelsen i operasjonen; stiplet oransje viser tilkjøring og retur; grått viser arbeidsstykket. Disse skissene er ikke genererte NC-baner og har ingen målestokk.

## Dette har alle typer dreiing felles

**Start- og utkjøringspunkter.** En type dreiing arbeider ut fra modellen dreid om sin akse: grensen er den dreide profilens egen silhuett, lest mellom de to høydene, og innstillingene for begrensning gjelder ikke. Alle typer unntatt Threading (gjengedreiing) har et **Start point** og et **Exit point** på fanen Geometry, hvert av dem et punkt i dreiebenkens (Z, X)-plan (MCP: `picks`, der hvert valg oppgir sin `z`, og radiusen leses om dreieaksen). Den første passeringen starter i startpunktet, og den siste passeringen kjører ut i utkjøringspunktet. Når ingen punkt er oppgitt, er banen den samme som før. Threading beholder sin egen startregel. Et punkt som ikke kan brukes, avvises med navns nevnelse, med operasjonen og punktet:

- Facing (plandreiing), Profile Rough (profilgrovdreiing), Profile Finish (profilfinkutt), Chamfer (avfasing), Taper (konisk dreiing) og Multi-Pass (flere passeringer) (typene med vendeskjær med neseradius): punktet må ligge i fri luft, hurtiggangen til og fra det må ikke krysse stangen, og matingen mellom punktet og snittet må holde skjærnesen klar av delen. Et umulig punkt avvises med navns nevnelse.
- Groove Rough (sporgrovdreiing) og Groove Finish (sporfinkutt): regelen for bladet kontrollerer bredden på bladet, ikke én sirkel. Følgende avvises alle: et punkt innenfor stangradiusen eller foran den frie enden av stangen med en halv bladbredde, en hurtiggang som krysser stangen, en mating der båndet berører delen pluss arbeidsmonnet (slik at en side av bladet ville gå gjennom en sporvegg), en mating som ikke kommer langs lengden av bladet, og et punkt på en bladbane som har en bue.
- Part (avstikking) beholder sentrum av snittsporet, begge bladflankene og den valgte biten; den siste kontrollen av snittsporet kjøres på hele banen. Form Turning (formdreiing) beholder kroneprofilen og det radiale snittet i hver bunn, og en endring i Z går klar av materialet, i luft, ved den valgte radiusen. Bore (utboring) bruker en radius ved den radiale innkjøringen eller tilbaketrekkingen mellom den sentrerte nesen og veggen, og, ved den sentrerte neseradiusen, en Z langs den aksiale ruten. Bore kontrollerer nesen, hodet og skaftet mot delen, råemnet og de fullførte snittene, og avviser en diagonal rute som den ikke kan bevise. Kontrollen av hele vendeskjæret omfatter faste fiksturer og roterende bakker, og postprosesseringen gjentar den mot den gjeldende plasseringen av fiksturen. Et valg kan bli avvist ved siden av et lokalt trinn fordi sikkerhetsavstanden rundt de utvendige typene er konservativt beregnet.

**Verktøyet.** Hver type kontrollerer sin verktøytype: Facing (plandreiing), Profile Rough (profilgrovdreiing), Profile Finish (profilfinkutt), Chamfer (avfasing), Taper (konisk dreiing) og Multi-Pass (flere passeringer) bruker et vendeskjær for dreiing; Groove Rough (sporgrovdreiing), Groove Finish (sporfinkutt) og Part (avstikking) et sporstål; Threading (gjengedreiing) et gjengeskjær; Form (formdreiing) et formstål; Bore (utboring) en borestang. Et feil verktøy avvises med en melding som nevner det ved navn ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Vendeskjærets neseradius, stålets bredde, gjengeskjærets bredde og profilvinkel og formstålets båndbredde og kroneradius stilles inn på verktøyet, ikke på operasjonen.

**Spindelaksen.** Dreiebenken programmerer alle diametre om verdens Z-akse gjennom nullpunktsforflytningen. En del med en akse som heller i forhold til verdens Z, eller ligger utenfor origo, med mer enn postprosessoren kan skrive, avvises, både før generering og igjen ved postprosesseringen: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it".

**Skjærehastighet og mating per omdreining.** Et vendeskjær for dreiing, sporstål, formstål eller en borestang kan angi dreiedata på verktøysiden: **Surface speed** (m/min, ft/min i et tommedokument), **Feed per rev** (mm/rev) og sin egen **Max rpm**. Når dette er angitt, poster alle typer for dreiing unntatt Threading (gjengedreiing) konstant skjærehastighet (G96); uten det postes verktøyets turtall (G97). Threading går alltid med konstant turtall: en synkronisert passering krever det. Forslaget i fanen Feeds leser emnets svingdiameter; når det tas i bruk, settes matingene i mm/min som postes som tabellens mating per omdreining.

**Turtallstaket.** En oppspenning kan angi merket maksimalt turtall for chucken eller spennhylsen (raden for emneoppspenning på siden Setups). Konstant skjærehastighet begrenses til den laveste av maskinens grense, verktøyets grense og denne grensen. Et avsnitt med konstant turtall over den avvises ved postprosesseringen, og det kappes aldri i stillhet: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Holderen.** Kroppen til et verktøy som holdes i dreiebenken, kontrolleres ved hver bevegelse mot emnet slik det er i det øyeblikket; bare det skjærende avtrykket kan berøre materialet.

**Ikke på arbeidsspindelen.** En postprosessor for dreiebenk roterer emnet for typene for dreiing og for en Drill på spindelaksen. En type for fresing som sendes til en postprosessor for dreiebenk, avvises ("a <kind> operation would be posted on the work spindle
- ..."), med mindre banen angir en C-vinkel: det er arbeid med drevet verktøy, der verktøyet roterer og emnet holdes på C.

## Facing (plandreiing)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Sidevisning av radiale passeringer for plandreiing av enden på en roterende stang.](../../../operation-paths.svg#Facing)

**Til:** plandreiing av stangenden vinkelrett på aksen, med innsteg fra toppen av delen til plandreiingsplanet. Velg den for å rense enden før profilering; en profiltype dreier langs stangen, ikke på tvers av enden.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Facing Plane Z | 25 over toppen av emnet / toppen av emnet / toppen av modellen |
| Heights (høyder) | Kuttdybde (aksial tilførsel per trinn) | 0.5 |
| Passes (passeringer) | Toleranse | 0.05 |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

Kuttdybden må holde seg under det dobbelte av vendeskjærets neseradius, ellers blir ryggen mellom trinnene stående.

**Vanlige avvisninger:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"; "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"; "nothing to face - the facing plane stands at or above the top of both the part and its stock"; "the facing ladder would run ... stations - the stepdown is far too fine ...".

## Profile Rough (profilgrovdreiing)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Sidevisning av påfølgende passeringer for grovdreiing utenfor en dreid profil.](../../../operation-paths.svg#ProfileRough)

**Til:** grovdreiing av den utvendige profilen nedover en rekke radiale trinn, slik at det blir igjen et tynt lag til en finkuttpassering. Velg den før Profile Finish (profilfinkutt); velg Multi-Pass (flere passeringer) for grovdreiing og finbearbeiding i én operasjon.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Heights (høyder) | Kuttdybde (radialt skall per trinn) | 0.5 |
| Heights (høyder) | Arbeidsmonn | 0.25 |
| Passes (passeringer) | Toleranse | 0.05 |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

Verktøyet stikker inn i den ene enden av vinduet og glir ut i den andre.

Profile Rough (profilgrovdreiing) godtar en rotasjonssymmetrisk del med en konus og rettvinklede skuldre. En generering som tidligere avviste en slik modell fordi normalene ikke hadde noen felles rotasjonsakse, tilpasser nå fellespunktet for fasettnormalene på nytt innenfor den vanlige avstandstoleransen, og bruker den nye tilpasningen bare når alle de opprinnelige kontaktene holder seg innenfor den toleransen. Anleggs- og avvisningskontrollene beholder grensene sine, og en del med en stor klump utenfor aksen avvises fortsatt med en melding som nevner den ved navn.

**Vanlige avvisninger:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"; "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."; "nothing to turn - the height window holds no length of the bar"; "the roughing ladder holds no rung"; "the roughing ladder would run ... radial rungs - the stepdown is far too ...".

## Profile Finish (profilfinkutt)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Sidevisning av én passering for finbearbeiding langs en dreid profil.](../../../operation-paths.svg#ProfileFinish)

**Til:** én kjøring med vendeskjærets nese langs den ferdige profilen. Velg den etter Profile Rough (profilgrovdreiing) (eller etter et emne som allerede er nær målet).

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Passes (passeringer) | Toleranse | 0.05 |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

Det finnes ingen kuttdybde: mønsteret er én kjøring.

**Vanlige avvisninger:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"; "nothing to turn - the height window holds no length of the bar"; "the turned profile has nothing to ride".

## Groove Rough (sporgrovdreiing)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Sidevisning av påfølgende innstikk med stålet på tvers av et spor.](../../../operation-paths.svg#GrooveRough)

**Til:** å stikke ned et spor med et sporstål, innstikk for innstikk, slik at det blir igjen et tynt lag på veggene og bunnen. Velg den framfor Profile Rough (profilgrovdreiing) der profilen har undersnitt (et spor som et vendeskjær med nese ikke når inn i); gjør ferdig med Groove Finish (sporfinkutt).

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Heights (høyder) | Kuttdybde | 0.5 |
| Heights (høyder) | Arbeidsmonn | 0.25 |
| Passes (passeringer) | Toleranse | 0.05 |
| Feeds (matehastigheter) | Innstikksmating | 300 |

Stålets bredde er snittbredden: sporet skjæres etter sentre på tvers av vinduet.

**Vanlige avvisninger:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"; "a blade of width ... cuts no band ..."; "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"; "grooving needs a positive stepdown"; "the center sweep would run more than ... passes - the blade is far too narrow for the window ...".

## Groove Finish (sporfinkutt)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Sidevisning av innstikk med stålet ned til den ferdige bunnen av sporet.](../../../operation-paths.svg#GrooveFinish)

**Til:** ett innstikk per senter ned til bunnen av sporet, uten arbeidsmonn igjen. Velg den etter Groove Rough (sporgrovdreiing).

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Passes (passeringer) | Toleranse | 0.05 |
| Feeds (matehastigheter) | Innstikksmating | 300 |

**Vanlige avvisninger:** avvisningene for vindu og stål i Groove Rough (sporgrovdreiing), og "nothing to groove - the height window holds no length of the bar".

## Part (avstikking)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Sidevisning av én radial avstikkingsbane mot spindelaksen.](../../../operation-paths.svg#Part)

**Til:** å skjære den ferdige delen av stangen med et sporstål, i avstikkingsplanet. Trinnrekken går ned gjennom hele høyden på stangen, og det siste trinnet setter spissen på aksen. Velg den til slutt.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Parting Plane Z | 25 over toppen av emnet / bunnen av modellen |
| Heights (høyder) | Kuttdybde (radial tilførsel per trinn) | 0.5 |
| Passes (passeringer) | Toleranse | 0.05 |
| Passes (passeringer) | Delen er | Avstukket stykke |
| Passes (passeringer) | Bakre emnetillegg | 0 |
| Feeds (matehastigheter) | Innstikksmating | 300 |
| Bar feeder (stangmater) | Last inn stang før snittet / Stangframmating | av / Materstopp |
| Bar feeder (stangmater) | Ta ut delen etter snittet / Overfør til subspindel | av / av |
| Bar feeder (stangmater) | Budsjett for touch-probe | Av |

**The part is** velger hvilket stykke som er den ferdige delen. **Cut-off piece** beholder stykket som skjæres av den frie enden. **Chuck piece** beholder stykket i chucken og skjærer en stubb av den frie enden. Hele snittbredden blir liggende på avfallssiden av avstikkingsplanet.

**Back stock** flytter hele snittbredden bort fra avstikkingsplanet. Delen beholder så mye materiale på endeflaten til en senere passering med plandreiing. Null setter sideflaten på stålet i planet.

Fanen Bar feeder former ingen verktøybane: den angir hva det postede programmet signaliserer rundt snittet. **Transfer to sub-spindle** avvises i programporten på en maskin som ikke angir noen spindel nummer to. **Probe budget** poster en måling av den ferdige delen, og holder tilbake postingen når materiale står mer enn dette budsjettet over modellen.

**Vanlige avvisninger:** "nothing to part - the parting plane stands off the end of the bar"; "nothing to part - the parting plane stands in the air past the bar's top"; "parting needs a positive stepdown".

## Threading (gjengedreiing)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Visning av synkroniserte, skrueformede gjengepasseringer på en roterende stang.](../../../operation-paths.svg#Threading)

**Til:** enpunkts gjengedreiing av en modellert gjenge (et V-tverrsnitt dreid rundt aksen til et rotasjonslegeme) med et gjengeskjær, i passeringer med økende dybde. Hver passering går mot chucken.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Passes (passeringer) | Toleranse | 0.05 |
| Passes (passeringer) | Stigning | 2 |
| Passes (passeringer) | Dybde | 1.08 |
| Passes (passeringer) | Tilførsel | 0.4 |
| Passes (passeringer) | Gjengeretning | Høyregjenge |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

V-ens vinkel kommer fra verktøyet (profilvinkelen), ikke fra operasjonen. Høyregjenge postes med M03; venstregjenge med M04, med vendeskjæret montert for motsatt rotasjon. Threading (gjengedreiing) poster konstant turtall (G97).

**Repeat each depth**, som er av som standard i Passes, gjentar hver grovdreiingspassering med samme dybde, flanke og skruelinjefase. Den gjentar ikke finbearbeidingspasseringene eller fjærpasseringene i gjengebunnen. G32/G33-utdata har med disse gjentatte passeringene; G76-syklusene til Fanuc og Tormach PathPilot avviser valget fordi syklusene deres tar bare ett snitt i hver grovbearbeidingsdybde.

Med postprosessorvalget **G76** for Fanuc beskriver arbeidsmonnet for finkuttet og antallet fjærpasseringer de verifiserte passeringene. Den metriske standardgjengen skriver nå `R0.4` i stedet for `R0`, for å unngå en ekstra passering i full dybde. G32 er fortsatt standardutdata. G76 avviser vekselvis tilførsel, en gjenge med én passering eller en doblet flankevinkel utenom 0, 29, 30, 55, 60 eller 80 grader. Den avviser også en passeringsplan med avrundede ord som ikke kan stemme med det verifiserte antallet passeringer. Dette er programvarekontroller; oppførselen til Fanuc-flanke-G76 må fortsatt prøvekjøres på styringen. Les programmet og bekreft styringens syklus før maskinering.

Gjengekjernen avviser en stigning, dybde eller tilførsel som ikke er endelig og positiv, og en matehastighet eller innstikksmating som ikke er endelig, og navngir verdien. Den skriver ingen bevegelser for dem.

**Vanlige avvisninger:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (ingenting å gjenge - ingen dal ned fra stangens overflate ligger i vinduet: gjenging tar snitt i en MODELLERT gjenge); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (vendeskjæret har ikke pasning til stigningen - V-en er bredere enn sporet den skulle skjære); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (gjengen går forbi aksen); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (gjengen har innenfor sin egen toleranse ingen dal som kan skilles fra toppen - gjør gjengen dypere eller toleransen strammere); "the bar's axis stands ... degrees off the spindle ..." (stangens akse står skjevt i forhold til spindelen); "the thread would run more than ... turns ..." (gjengen ville få for mange omdreininger); "threading needs a positive pitch" (gjenging krever en positiv stigning; eller dybde eller tilførsel).

## Chamfer (avfasing)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Sidevisning av en passering ved dreiing over en modellert fas.](../../../operation-paths.svg#Chamfering)

**Til:** å følge en fas som modellen allerede har, med en angitt vinkel, med et vendeskjær for dreiing. Velg den fremfor Profile Finish for å ta snitt på én modellert kjegle alene, innenfor et smalt vindu.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Passes (passeringer) | Toleranse | 0.05 |
| Passes (passeringer) | Vinkel fra sylinder | 45° |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

**Vanlige avvisninger:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (modellen er ikke en fas med denne vinkelen i vinduet - overflaten avviker fra den angitte kjeglen; modeller flaten eller snevre inn vinduet til den); "a chamfer of ... degrees is a face - facing is its own kind" (en fas med denne vinkelen er en planflate - plandreiing er en egen type); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (en fas med denne vinkelen er en sylinder - typen håndterer bare en kjegle).

## Taper (konisk dreiing)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Sidevisning av en passering ved dreiing langs en modellert konisk flate.](../../../operation-paths.svg#TaperTurning)

**Til:** å følge en modellert konisk flate mellom to angitte diametre med et vendeskjær for dreiing.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Passes (passeringer) | Toleranse | 0.05 |
| Passes (passeringer) | Bunndiameter / toppdiameter | 20 / 16 |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

Diametrene er et løfte som modellen må holde innenfor toleransen.

**Vanlige avvisninger:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (modellen er ikke den angitte kjeglen - overflaten avviker fra den koniske linjen; grovdrei stangen nær den, eller legg kjeglen inn i modellens profil); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (diameteren er ikke et mål - endene på den koniske flaten ligger på aksen eller ...); "a taper that stands on the axis at both ends is a line, not a part ..." (en konisk form som ligger på aksen i begge ender, er en linje, ikke en del).

## Multi-Pass (flere passeringer)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Sidevisning av passeringer for grovbearbeiding og finbearbeiding langs en dreid profil.](../../../operation-paths.svg#MultiPassTurning)

**Til:** grovbearbeiding og finbearbeiding av den utvendige profilen i én operasjon: trappen fra Profile Rough, deretter finbearbeidingspasseringer som deler arbeidsmonnet mellom seg. Velg den fremfor paret Profile Rough og Profile Finish når ett verktøy gjør begge deler.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Passes (passeringer) | Toleranse | 0.05 |
| Passes (passeringer) | Kuttdybde | 0.5 |
| Passes (passeringer) | Arbeidsmonn | 0.25 |
| Passes (passeringer) | Finbearbeidingspasseringer | 3 |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

**Vanlige avvisninger:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (dreiing med flere passeringer uten en passering for finbearbeiding lar emnet stå igjen - finkuttet har ansvaret for profilen); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (så mange passeringer for finbearbeiding er en poleringssekvens, ikke et program for dreiing - typen setter et tak på antall trinn); avvisningene for kuttdybde og arbeidsmonn i Profile Rough.

## Form

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Sidevisning av et formverktøy som stikker ned i et buet spor.](../../../operation-paths.svg#FormTurning)

**Til:** å senke ned en modellert form (et rotert spor med buet bunn) med et formstål der den slipte kronen passer til formen. Velg den fremfor Groove Rough når bunnen er en bue som formstålet har.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Passes (passeringer) | Toleranse | 0.05 |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

Det er ingen dybde å stille inn: modellen angir den, og kronen kommer fra verktøyet.

**Vanlige avvisninger:** "nothing to form - no surface stands ... down from the bar in this window ..." (ingenting å forme - ingen overflate ligger ned fra stangen i dette vinduet); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (en krone med denne radiusen er ingen bue - en flat bunn krever et bredt blad); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (båndet er slipt bredere enn det kronen rekker over - slip smalere eller gjør kronen grunnere); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (vinduet har flere formede overflater enn denne kjernen vil lage program for i én operasjon; del vinduet); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (kronen med pasning til dalen ligger på aksen eller går gjennom den - det er et hull, og hull er utboringsarbeid).

## Bore (utboring)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Sidevisning av en borestang som følger veggen i et eksisterende hull.](../../../operation-paths.svg#BoringTurning)

**Til:** dreiing av innerveggen i et hull som delen allerede har, med en borestang som følger veggen med nesen. Velg den for en innvendig diameter som modellen har; der modellen er massiv på aksen, avviser den, siden utboring ikke borer.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top of Part Z / Bottom of Part Z | 25 over toppen av emnet / toppen av modellen / bunnen av modellen |
| Passes (passeringer) | Toleranse | 0.05 |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

Målet som boringen holder, kommer fra borestangens neseradius, som stilles inn på verktøyet.

**Vanlige avvisninger:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (ingenting å bore ut - ikke noe hulrom står åpent i vinduet: aksen er massivt metall, og denne operasjonen lover ikke å bore); "the window's bottom stands within the nose's reach of the hole's floor ..." (vinduets bunn ligger innenfor nesens rekkevidde av hullets bunn); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (vinduets topp ligger innenfor nesens rekkevidde av et tak - senk topp-Z til høyst den angitte verdien); "nothing to bore - the window holds no wall off the axis" (ingenting å bore ut - vinduet har ingen vegg utenfor aksen).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
