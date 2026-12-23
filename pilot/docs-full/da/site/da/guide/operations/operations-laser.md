+++
title = "Laserskæring"
description = "Operationen Laser Profile: snitfuge, snitretning, til- og frakørsler, holdetapper, effekt, den laserskærer, den kræver, og de afvisninger, du mest sandsynligt vil møde."
weight = 8
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side er referencen for **Laserprofil**, den eneste type i gruppen **Laser** på båndet for [operationer](@/guide/operations/_index.md). Se den side om selve fanerne og om, hvad et klik vælger; se [Læsning af en afvisning](@/guide/reference/refusals.md) om, hvad en afvisning generelt betyder.

Længder er i mm (tommer i et tommedokument), tilspændinger i mm/min (in/min), tider i sekunder og effekt i procent af laserkildens maksimum.

Blå viser operationens bevægelse; grå viser emnet. Den skematiske figur er ikke en genereret NC-bane og har ingen målestok.

## Maskinen, værktøjet og postprocessoren

**En laserskærer.** Laser Profile kræver en opspænding, hvis maskine er en laserskærer (maskintype `laser`, se [Maskiner](@/guide/check-and-post/machines.md)).

**Et laserhoved.** Værktøjet er et **Laser head**, og dets diameter er snitfugens bredde. Startkataloget har `LZ-KERF-020` (0.2 mm snitfuge). En anden værktøjstype afvises ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (en laserprofil monterer et laserhoved, ikke ... - dets diameter er snitfugens bredde)).

**Postprocessoren Grbl 1.1 Laser.** Den medfølgende maskinskabelon `Grbl laser cutter (template)` (maskintilstanden **Laser cutting**) angiver postprocessoren `Grbl 1.1 Laser`, og det er den eneste postprocessor, en laserskærer får. For hvert snit skriver den en ilgang til hulslåningspunktet, en hulslåning med konstant effekt (`M3` med en `G4`-pause, der varer hulslåningstiden, ingen pause når hulslåningstiden er 0), derefter snittet med dynamisk effekt (`M4`) og `M5` før næste ilgang. S-ordet er effekten: fuld effekt er S1000, medmindre du ændrer postprocessorindstillingen `maxPower`. Programhovedet beder dig om at indstille `$32=1` (lasertilstand) og sætte `$30` til den værdi på styringen før kørslen.

Postprocessoren afviser følgende med en meddelelse, der nævner det ved navn: et afsnit uden lasereffekt (en bane til fræsning, plasma eller vandstråle), en maskine, der ikke er en laserskærer, et spindelomdrejningstal, kølemiddel, **In control**-korrektur (G41/G42), et snit, der ændrer Z, en fast cyklus og et snit uden for den angivne vandring. En anden postprocessor på en laserskærer afvises med en meddelelse, der nævner den ved navn. Materialesimuleringen vurderer ikke den materialefjernelse, laseren foretager.

## Laserprofil

{{ <icon name="op-laser-profile" /> }} ![Set ovenfra: strålen skærer først hullet fra en hulslåning inde i det og derefter pladens omrids fra en hulslåning i spildmaterialet.](../../../operation-paths.svg#LaserProfile)

**Til:** udskæring af maskindele af plan plade med en laserstråle: ét gennemgående snit pr. kontur med snitfugen forskudt til spildsiden, til- og frakørsler, der starter i spildmaterialet, og huller, der skæres før det omrids, som frigør maskindelen. Snittet følger de samme regler som [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Valg:** de lukkede konturer og åbne forløb til snit, på fanen Geometry. Uden valg skærer den modellens gennemgående silhuet. En hel placeret DXF-profil virker også som kilde: hver kæde i skitsen læses gennem profilens placering, snitfugen ligger på spildsiden (uden for omridset, inde i et hul), og hullerne skæres først. En ring, der ikke er gyldig, afvises med en meddelelse, der nævner den ved navn. Valgte kæder fra en DXF-profil afvises stadig med en meddelelse, der nævner dem ved navn.

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Snitfugebredde | Laserhoved: laserhovedets diameter |
| Geometry | Korrektur | I computeren (forskudt bane); eller i styringen (G41/G42) |
| Geometry | Retning | Yderkontur CW, huller CCW; eller omvendt: yderkontur CCW, huller CW |
| Geometry | Side for åbent forløb | På centerlinjen |
| Geometry | Send buer som linjer | fra (linjetolerance 0.01, når slået til) |
| Højder | Sikkerhedsafstand (stråle slukket) / Pladens overside / Pladens underside | fra opspændingen |
| Gennemløb | Hold med holdetapper | fra |
| Tilkørsel / frakørsel | Form på til- og frakørsel | Bue |
| Tilkørsel / frakørsel | Tilkørselslængde / Frakørselslængde | 2 / 1 |
| Tilspændinger | Tilspænding ved snit | 600 |
| Tilspændinger | Effekt | 50 % |
| Tilspændinger | Hulslåningstid | 0.5 |

**Snitfuge.** Banen er strålens midte: hver skærebevægelse ligger en halv snitfuge fra maskindelen på spildsiden. Der laves ét gennemgående snit ved pladens overside; der er ingen dybdetrin.

**Holdetapper.** **Hold with tabs** efterlader uskårne mellemrum med bredden **Tab width**, som holder en maskindel fast i pladen. **Automatic tabs** placerer et antal holdetapper, eller en holdetap for hver tapafstand, jævnt rundt om hver ydre kontur, fri af skarpe hjørner. Med en tapafstand er intet snit mellem to holdetapper længere end tapafstanden: hvis det er nødvendigt at flytte en holdetap væk fra et hjørne, tilføjer CamCraft en holdetap mere. En tapposition holder den kontur, der er nærmest dens X, Y. En konturtilsidesættelse giver den kontur, der er nærmest dens punkt, sine egne automatiske holdetapper eller ingen. **Suppress an automatic tab** (fanen Passes) udelader den automatiske holdetap, der er nærmest et punkt, du angiver, inden for tapbredden plus snitfugens radius; de øvrige holdetapper beholder deres pladser. Et punkt, der ikke udpeger nogen automatisk holdetap, eller to punkter, der udpeger den samme, afvises med en meddelelse, der nævner dem ved navn. MCP `edit_operation` sætter listen med `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (fanen Passes) flytter den første automatiske holdetap på hver kontur så langt langs konturens snit fra midten af dens længste kant; de øvrige følger med, antallet er det samme, og forskydningen fortsætter rundt om konturen. 0 (standard) placerer holdetapperne, hvor de altid har ligget. MCP `edit_operation` indstiller det med `{"tabs": {"start_offset": 10}}`.

**Hjørnesløjfer og oversnit.** Ligesom ved [Plasma Profile](@/guide/operations/operations-plasma.md) kan et udvendigt hjørne, der drejer snittet med en angivet vinkel eller mere, få en trekantet eller bueformet sløjfe i spildmaterialet, og **oversnit** fortsætter snittet på hver lukket kontur forbi dens startpunkt. De indstilles via MCP (`corner_loops` og `overcut`), afvises ved **In control**-korrektur og vurderes mod maskindelen og dens nabodele med snitfugen medregnet. En sløjfe, der ikke er plads til, forkortes eller afvises med en meddelelse, der nævner den ved navn.

**Effekt.** Effekten er en procentdel af kildens maksimum: mere end 0 og højst 100. Siden nævner en effekt uden for det område, og kommandoen afviser den.

**Tilspændinger.** Angiv effekten og tilspændingen for materialet og pladetykkelsen ud fra kildens snitdata. Standardværdierne er kun et udgangspunkt.

**Almindelige afvisninger:** "laser profile: no contour to cut" (laserprofil: ingen kontur at skære); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (laserprofil: effekten skal være større end nul og højst hundrede procent af kildens maksimum); "laser profile: the kerf width must be a positive number (it is ...)" (laserprofil: snitfugens bredde skal være et positivt tal); "laser profile: the sheet's bottom (...) stands above its top (...)" (laserprofil: pladens underside ligger over dens overside).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
