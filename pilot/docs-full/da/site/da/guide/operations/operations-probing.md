+++
title = "Sondering"
description = "Operationen Probe: hvad den finder, dens indstillinger og standardværdier, hvad den skriver i programmet, og sikringerne omkring målestiften."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side er referencen for **Probe** i gruppen **Drilling** på båndet [operationer](@/guide/operations/_index.md). Se den side om selve fanerne, og hvad et klik udpeger; se [Sådan læses en afvisning](@/guide/reference/refusals.md) om, hvad en afvisning generelt betyder.

Længder er i mm (tommer i et tommedokument), tilspændinger i mm/min (in/min).

Blå viser operationens bevægelse; stiplet orange viser tilkørsel og tilbagekørsel; grå viser emnet. Disse skematiske figurer er ikke genererede NC-baner og har intet målestoksforhold.

## Probe

<!-- catalog:examples:start -->
**Eksempler**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Visning af en sonde, der nærmer sig en overflade, måler og trækker sig tilbage.](../../../operation-paths.svg#Probe)

**Til:** at måle maskindelen på maskinen med et tastesystem i spindlen og enten indstille en nulpunktforskydning ud fra det, den finder, eller kontrollere maskindelen mod modellen. Den tager ingen snit og fjerner intet materiale.

**Værktøjet.** Et tastesystem; alt andet afvises: "a probe operation mounts a touch probe, not a ...". Diameteren på målestiftens kugle er værktøjets diameter.

**Udpegninger.** Én feature på fanen Geometry danner udgangspunktet for operationen; udpegningen skriver tilstanden, retningerne og den forventede kontakt, og én fortrydelse tager det tilbage:

- en plan flade: en **Face**-berøring mod fladens udadrettede normal;
- en lige kant: en **Edge**-berøring på sidefladen under den;
- et hjørne: et **Outside corner**, én berøring i X og én berøring i Y;
- en rund lodret væg eller rand: et **Bore centre** eller **Boss centre**.

Det, som sonden ikke kan berøre på pålidelig vis, afvises: "the picked face is not planar - a face touch needs a flat face" (den valgte flade er ikke plan; en berøring af en flade kræver en plan flade); "the picked face looks down - the stylus only descends in Z; probe it from a side" (den valgte flade vender nedad; målestiften går kun nedad i Z; mål den fra en side); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (den valgte flade står skævt i forhold til X, Y og Z; en sonde berører langs en akse); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (den valgte væg er ikke lodret; centrum af en boring eller et fremspring findes på en lodret, rund væg).

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Find | Flade (Kant, Udvendigt hjørne, Centrum af boring, Centrum af fremspring, Rektangulært fremspring / steg, Rektangulær lomme / not) |
| Geometry | Berøringsretning | -Z (et hjørne: berøringsretninger for X og Y, +Y for Y) |
| Geometry | Radius (boring / fremspring) | 10 |
| Geometry | Længde i X / Bredde i Y (rektangel) | 0 / 0 (0 springer den akse over) |
| Geometry | Forventet kontakt X / Y / Z | 0, 0, 0 (udpegningen indstiller den) |
| Højder | Sikkerhedsafstand (sikkert plan) | 25 over materialets overside |
| Gennemløb | Sikkerhedsafstand ved tilnærmelse | 5 |
| Gennemløb | Søgeafstand for sonden | 1 |
| Gennemløb | Tilbagetrækning | 1 |
| Gennemløb | Dybde under kant / Indrykning fra hjørne | 3 / 5 |
| Tilspændinger | Søgetilspænding / Måletilspænding | 300 / 30 |
| Maskine | Resultat | Set G54 (Report and stop, Set G54 til G59) |
| Maskine | Tolerance | 0.5 |

Hver berøring består af en hurtig søgning, en tilbagetrækning og en langsom, målende ny sondering; et centrum er middelværdien af berøringerne på modstående vægge. Et **rektangulært fremspring** (eller et steg) berøres udefra og indad, to berøringer på tværs af X og to på tværs af Y; en **rektangulær lomme** (eller en not) køres ind i ved dens centrum og berøres udad. Et mål på 0 springer den pågældende akse over, så et steg eller en not sonderes kun i én akse. Et rektangel giver også målfejlen på hver sonderet akse: afstanden mellem de to udløsninger minus den nominelle afstand (tastekuglen går ud mod sig selv). En positiv værdi betyder et større element. Målfejlen rapporteres kun; **Tolerance** gælder for centrum. **Probe distance** er en søgegrænse forbi den forventede kontakt, ikke et bestemmelsessted: sonden stopper, hvor den berører, og giver alarm, hvis intet udløser den inden da.

**Hvad den skriver.** Postprocessoren skriver hver berøring som en sonderingsbevægelse (skip), tilbagetrækningen som en inkrementel bevægelse fra det sted, hvor tasterstiften udløste, og bevægelserne mellem berøringerne som beskyttede bevægelser, der stopper ved en uventet kontakt. Derefter resultatet: med **Set G54..G59** skrives den fundne position i den pågældende nulpunktforskydning; med **Report and stop** indstilles intet. I begge tilfælde stopper en fundet position, der ligger længere end **Tolerance** fra modellen, programmet med en meddelelse, og en berøring, der ikke finder noget, giver alarm.

**De værdier, et Tormach-program (PathPilot) rapporterer.** Alle værdier er i programmets enhed (tommer i et G20-program, mm i et G21-program). Hver værdi har en `DEBUG`-linje i statusvisningen, som angiver enheden; programmet stopper ikke for den.

| Parameter | Find | Værdi |
|---|---|---|
| `#190`, `#191` | alle tilstande | afvigelsen for hver fundet akse, i rækkefølgen X, Y, Z: den fundne position minus den forventede position. En boring eller et fremspring giver centrumfejlen i X (`#190`) og i Y (`#191`) |
| `#192` | Boringscentrum, fremspringscentrum, et rektangel sonderet i X og Y | diameterfejlen (eller målfejlen) i X: den målte diameter på tværs af berøringerne i X minus to gange **Radius**, eller for et rektangel den målte længde minus **Length in X** |
| `#193` | Boringscentrum, fremspringscentrum, et rektangel sonderet i X og Y | diameterfejlen (eller målfejlen) i Y, det samme på tværs af berøringerne i Y |

En positiv diameterfejl betyder en boring eller et fremspring, der er større end sit nominelle mål. Diameteren er afstanden mellem de to modstående udløsninger plus tastekuglens diameter (boring) eller minus den (fremspring). Kuglediameteren er diameteren på sondeværktøjet. Diameterfejlen rapporteres kun: ingen tolerance gælder for den, og den ændrer aldrig en nulpunktforskydning. Et rektangels målfejl er den tilsvarende værdi på tværs af dets to modstående berøringer, og dets `DEBUG`-linje viser også `DIA ERROR`. Et rektangel, der kun sonderes i én akse (et steg eller en not), har én fundet akse: dets afvigelse er `#190`, og dets målfejl er `#191`.

Postprocessorerne til Fanuc, Haas, Sinumerik, Mazak, Doosan DNM og Tormach skriver sondering. Postprocessorerne til Heidenhain og Carvera afviser sondering. Et postprocessor-script, der ikke kan skrive en sonderingsbevægelse, afvises med en meddelelse, der nævner det ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). Tormach-postprocessoren rapporterer målfejlene for en boring, et fremspring og et rektangel. De øvrige postprocessorer indstiller eller kontrollerer kun centrum.

**Sikringerne.**

- Hver bevægelse med tasterstiften vurderes mod modellen: en kugle, der et sted før eller efter den forventede kontakt kommer nærmere på maskindelen end sin radius, er en tasterstift, der køres gennem materiale; den markeres som en utilsigtet indskæring (gouge), og postprocesseringen tilbageholdes. Et modelleret sondelegeme vurderes også oven over tasterstiften.
- En sonderingsafstand over 2 mm markeres ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**Almindelige afvisninger:** "the back-off must not exceed the approach clearance" (tilbagetrækningen må ikke overstige sikkerhedsafstanden ved tilkørsel); "probe feeds must be positive and the measuring feed no faster than the seek" (sondens tilspændinger skal være positive, og måletilspændingen må ikke være hurtigere end søgningen); "an edge is probed along X or Y, not Z" (en kant sonderes langs X eller Y, ikke Z); "a corner takes one X touch and one Y touch" (et hjørne kræver én berøring i X og én i Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (boringen har ikke plads til tastekuglen og dens tilbagetrækning); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (et rektangulært fremspring eller en lomme kræver et mål i X eller Y; nul springer en akse over); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (lommen har ikke plads til tastekuglen og dens tilbagetrækning); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (sikkerhedsplanet går ikke fri af det sonderede element med tastekuglen og tilkørslen); "the probe tolerance must be positive" (sondens tolerance skal være positiv); "the work offset to set must be one of G54..G59" (den nulpunktforskydning, der skal indstilles, skal være en af disse).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
