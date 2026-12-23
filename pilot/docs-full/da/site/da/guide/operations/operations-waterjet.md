+++
title = "Vandskæring"
description = "Operationen Waterjet Profile: snitfuge, snitretning, ind- og udkørsler, holdetappe, den vandskæremaskine og postprocessor, den kræver, og de afvisninger, du med størst sandsynlighed møder."
weight = 7
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side er referencen for **Vandstråleprofil**, den eneste type i gruppen **Waterjet** på båndet [operationer](@/guide/operations/_index.md). Se den side om selve fanerne og om, hvad et klik vælger; se [Sådan læser du en afvisning](@/guide/reference/refusals.md) om, hvad en afvisning generelt betyder.

Længder er i mm (tommer i et tommedokument), tilspændinger i mm/min (in/min), tider i sekunder.

Blå viser operationens bevægelse; stiplet orange viser tilkørsel og tilbagekørsel; grå viser emnet. Disse skematiske figurer er ikke genererede NC-baner og har intet målestoksforhold.

## Maskinen, værktøjet og postprocessoren

**En vandskæremaskine.** Waterjet Profile kræver en opspænding, hvis maskine er en vandskæremaskine (se [Maskiner](@/guide/check-and-post/machines.md)).

**En dyse.** Værktøjet er en **Waterjet nozzle**, og dens diameter er snitfugebredden. En anden værktøjstype afvises ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (en vandskåret profil monterer en vandskæredyse og ikke en anden værktøjstype - dysens diameter er snitfugebredden)).

**En postprocessor til vandskæring.** Den generiske ISO-postprocessor til abrasiv vandskæring (`waterjet-iso.cps`) betjener kun vandskæremaskiner. Den åbner og lukker strålen for hver kontur, og den kan sende buer som rette linjer til en styring uden G2/G3. Når en postprocessor uden strålefunktionerne (hooks) møder en vandskæresektion, nævner postprocessorens advarsler den ("... does not define onJetOn / onJetOff - use a waterjet post" (definerer ikke funktionerne til at tænde og slukke strålen - brug en postprocessor til vandskæring)).

## Vandstråleprofil

{{ <icon name="op-waterjet-profile" /> }} ![Set ovenfra: strålens vandring fra et hulslåningspunkt i affaldsmaterialet langs en bueformet indkørsel og rundt om pladens udvendige profil.](../../../operation-paths.svg#WaterjetProfile)

**Til:** udskæring af maskindele af flad plade: ét gennemgående snit pr. kontur med snitfugen forskudt til affaldssiden, indkørsler, der starter i affaldsmaterialet, og huller, der skæres før den yderkontur, der frigør maskindelen.

**Valg:** de lukkede konturer og åbne forløb, der skal skæres, på fanen Geometry. Uden valg skærer den modellens gennemgående silhuet.

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Snitfugebredde | Dyse: dysens diameter |
| Geometry | Korrektur | I computeren (forskudt bane); eller i styringen (G41/G42) |
| Geometry | Retning | Yderkontur CW, huller CCW; eller omvendt: yderkontur CCW, huller CW |
| Geometry | Side for åbent forløb | På centerlinjen |
| Geometry | Send buer som linjer | fra (linjetolerance 0.01, når slået til) |
| Højder | Sikkerhedsafstand (stråle slukket) / pladens overside / pladens underside | fra opspændingen |
| Gennemløb | Hold med holdetapper | fra |
| Tilkørsel / frakørsel | Form på til- og frakørsel | Bue |
| Tilkørsel / frakørsel | Tilkørselslængde / Frakørselslængde | 3 / 2 |
| Tilspændinger | Tilspænding ved snit | 100 |
| Tilspændinger | Hulslåningstid / abrasivforsinkelse | 1 / 0 |

**Snitfuge.** Banen er strålens centrum: hver skærende bevægelse ligger en halv snitfuge fra maskindelen på affaldssiden. Der laves ét gennemgående snit fra pladens overside; der er ingen dybdetrin.

**Holdetapper.** **Hold with tabs** efterlader uskårne mellemrum med bredden **Tab width**, som holder en maskindel fast i pladen. **Automatic tabs** placerer et antal holdetapper, eller en holdetap for hver tapafstand, jævnt rundt om hver ydre kontur, fri af skarpe hjørner. Med en tapafstand er intet snit mellem to holdetapper længere end tapafstanden: hvis det er nødvendigt at flytte en holdetap væk fra et hjørne, tilføjer CamCraft en holdetap mere. En tapposition holder den kontur, der er nærmest dens X, Y. En konturtilsidesættelse giver den kontur, der er nærmest dens punkt, sine egne automatiske holdetapper eller ingen. **Suppress an automatic tab** (fanen Passes) udelader den automatiske holdetap, der er nærmest et punkt, du angiver, inden for tapbredden plus snitfugens radius; de øvrige holdetapper beholder deres pladser. Et punkt, der ikke udpeger nogen automatisk holdetap, eller to punkter, der udpeger den samme, afvises med en meddelelse, der nævner dem ved navn. MCP `edit_operation` sætter listen med `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (fanen Passes) flytter den første automatiske holdetap på hver kontur så langt langs konturens snit fra midten af dens længste kant; de øvrige følger med, antallet er det samme, og forskydningen fortsætter rundt om konturen. 0 (standard) placerer holdetapperne, hvor de altid har ligget. MCP `edit_operation` indstiller det med `{"tabs": {"start_offset": 10}}`.

**Hjørnesløjfer og oversnit.** Ligesom ved [Plasma Profile](@/guide/operations/operations-plasma.md) kan et udvendigt hjørne, der drejer snittet med en angivet vinkel eller mere, få en trekantet eller bueformet sløjfe i spildmaterialet, og **oversnit** fortsætter snittet på hver lukket kontur forbi dens startpunkt. De indstilles via MCP (`corner_loops` og `overcut`), afvises ved **In control**-korrektur og vurderes mod maskindelen og dens nabodele med snitfugen medregnet. En sløjfe, der ikke er plads til, forkortes eller afvises med en meddelelse, der nævner den ved navn.

**Ind- og udkørsler.** Hulslåningen foretages i affaldsmaterialet. En ind- eller udkørsel, der ikke er plads til ved siden af maskindelen, afkortes, og i et snævert hul foretages hulslåningen i centrum.

**Tilspændinger.** Angiv skæredataene for materialet og pladetykkelsen ud fra dysens opskrift. Standardtilspændingen og standardtiden for hulslåning er kun et sikkert udgangspunkt.

**Typiske afvisninger:** "waterjet profile: no contour to cut" (vandskåret profil: ingen kontur at skære); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (vandskåret profil: pladens underside ligger over dens overside); "the kerf width must be a positive number (it is ...)" (snitfugebredden skal være et positivt tal); "the cut feed must be a positive number (it is ...)" (tilspændingen for snittet skal være et positivt tal).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
