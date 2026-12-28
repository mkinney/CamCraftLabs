+++
title = "Probing"
description = "Operasjonen Probe (touch-probe): hva den finner, innstillingene og standardverdiene, hva den skriver inn i programmet, og sikringene rundt målestiften."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden er referansen for **Probe**, i gruppen **Probe** på båndet [operasjoner](@/guide/operations/_index.md). For selve fanene og hva et klikk velger, se den siden; for hva en avvisning betyr generelt, se [Å lese en avvisning](@/guide/reference/refusals.md).

Lengder er i mm (tommer i et tommedokument), matehastigheter i mm/min (in/min).

Blått viser bevegelsen i operasjonen; stiplet oransje viser tilkjøring og retur; grått viser arbeidsstykket. Disse skissene er ikke genererte NC-baner og har ingen målestokk.

## Probe (touch-probe)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Visning av en touch-probe som nærmer seg en overflate, måler og trekker seg tilbake.](../../../operation-paths.svg#Probe)

**Bruksområde:** å måle delen på maskinen med en touch-probe i spindelen, og enten sette en nullpunktsforflytning ut fra det den finner, eller kontrollere delen mot modellen. Den tar ikke noe snitt og fjerner ikke noe av emnet.

**Verktøyet.** En touch-probe; alt annet avvises: "a probe operation mounts a touch probe, not a ..." (en probeoperasjon bruker en touch-probe, ikke noe annet). Diameteren på målekulen er verktøyets diameter.

**Valg.** Ett element i fanen Geometry danner utgangspunktet for operasjonen; valget skriver inn modus, retninger og forventet kontakt, og én angring tar det tilbake:

- en plan flate: en **Face**-berøring mot flatens utoverrettede normal;
- en rett kant: en **Edge**-berøring på sideflaten under den;
- et hjørne: et **Outside corner**, én berøring i X og én i Y;
- en rund loddrett vegg eller kant: et **Bore centre** eller **Boss centre**.

Det som touch-proben ikke kan berøre på en pålitelig måte, avvises: "the picked face is not planar - a face touch needs a flat face" (den valgte flaten er ikke plan – en flateberøring krever en plan flate); "the picked face looks down - the stylus only descends in Z; probe it from a side" (den valgte flaten vender nedover – målestiften går bare nedover i Z; mål den fra en side); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (den valgte flaten står skjevt i forhold til X, Y og Z – en touch-probe berører langs en akse); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (den valgte veggen er ikke loddrett (en kjegle, avrunding eller skrå vegg) – sentrum i en boring eller tapp finnes på en loddrett rund vegg).

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Finn | Face, flate (Edge, kant; Outside corner, utvendig hjørne; Bore centre, senter i boring; Boss centre, senter i tapp; Rectangular boss / web, rektangulær tapp / steg; Rectangular pocket / slot, rektangulær lomme / not) |
| Geometry (geometri) | Berør mot | -Z (et hjørne: berøringsretninger i X og Y, +Y for Y) |
| Geometry (geometri) | Radius (boring / tapp) | 10 |
| Geometry (geometri) | Lengde i X / Bredde i Y (rektangel) | 0 / 0 (0 hopper over den aksen) |
| Geometry (geometri) | Forventet kontakt X / Y / Z | 0, 0, 0 (valget setter den) |
| Heights (høyder) | Sikkerhetshøyde (trygt plan) | 25 over toppen av emnet |
| Passes (passeringer) | Sikkerhetsavstand ved tilkjøring | 5 |
| Passes (passeringer) | Søkeavstand for touch-probe | 1 |
| Passes (passeringer) | Tilbaketrekking | 1 |
| Passes (passeringer) | Dybde under kant / Innrykk fra hjørne | 3 / 5 |
| Feeds (matehastigheter) | Søkematehastighet / Målematehastighet | 300 / 30 |
| Maskin | Resultat | Sett G54 (Rapporter og stopp, Sett G54 til G59) |
| Maskin | Toleranse | 0.5 |

Hver berøring er et raskt søk, en tilbaketrekking og en ny, langsom målende berøring med touch-proben; et senter er middelverdien av berøringer på motstående vegger. En **rektangulær tapp** (eller et steg) berøres innover fra utsiden, to berøringer på tvers i X og to på tvers i Y; en **rektangulær lomme** (eller en not) gås inn i ved senteret og berøres utover. Størrelsen 0 hopper over den tilhørende aksen, slik at et steg eller en not måles med touch-proben bare i én akse. Et rektangel gir også størrelsesavviket i hver akse som måles: avstanden mellom de to utløsningene minus den nominelle avstanden (målekulen oppheves). En positiv verdi er en større geometri. Størrelsesavviket blir bare rapportert; **Tolerance** gjelder for senteret. **Probe distance** er en søkegrense forbi forventet kontakt, ikke et mål: touch-proben stopper der den berører, og gir alarm hvis ingenting utløser den innen da.

**Hva den skriver.** Postprosessoren skriver hver berøring som en probebevegelse (skip), tilbaketrekkingen som en inkrementell bevegelse fra der målestiften ble utløst, og bevegelsene mellom berøringene som beskyttede bevegelser som stopper ved uventet kontakt. Deretter resultatet: med **Set G54..G59** skrives den funne posisjonen inn i den nullpunktsforflytningen; med **Report and stop** blir ingenting satt. I begge tilfeller vil en funnet posisjon som er lenger enn **Tolerance** fra modellen, stoppe programmet med en melding, og en berøring som ikke finner noe, gir alarm.

**Verdiene et Tormach-program (PathPilot) rapporterer.** Alle verdier er i programmets enhet (tommer i et G20-program, mm i et G21-program). Hver verdi har en `DEBUG`-linje i statusvisningen som oppgir enheten; programmet stopper ikke for den.

| Parameter | Finn | Verdi |
|---|---|---|
| `#190`, `#191` | alle moduser | avviket for hver akse som er funnet, i rekkefølgen X, Y, Z: funnet posisjon minus forventet posisjon. En boring eller tapp gir senteravviket i X (`#190`) og i Y (`#191`) |
| `#192` | Bore centre (senter i boring), Boss centre (senter i tapp), et rektangel målt i X og Y | diameteravviket (eller størrelsesavviket) i X: den målte diameteren over X-berøringene minus to ganger **Radius**, eller for et rektangel den målte lengden minus **Length in X** |
| `#193` | Bore centre (senter i boring), Boss centre (senter i tapp), et rektangel målt i X og Y | diameteravviket (eller størrelsesavviket) i Y, det samme over Y-berøringene |

Et positivt diameteravvik er en boring eller en tapp som er større enn sin nominelle størrelse. Diameteren er avstanden mellom de to motstående utløsningene pluss diameteren på målekulen (boring) eller minus den (tapp). Kulediameteren er diameteren på touch-probe-verktøyet. Diameteravviket blir bare rapportert: ingen toleranse gjelder for det, og det endrer aldri en nullpunktsforflytning. Størrelsesavviket for et rektangel er den samme verdien over de to motstående berøringene, og `DEBUG`-linjen viser `DIA ERROR` også. Et rektangel som måles med touch-probe bare i én akse (et steg eller en not), har én funnet akse: avviket er `#190` og størrelsesavviket er `#191`.

Postprosessorene for Fanuc, Haas, Sinumerik, Mazak, Doosan DNM og Tormach skriver måling med touch-probe. Postprosessorene for Heidenhain og Carvera avviser måling med touch-probe. Et postprosessorskript som ikke kan skrive en probebevegelse, avvises med navns nevnelse ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). Tormach-postprosessoren rapporterer størrelsesavvikene for en boring, en tapp og et rektangel. De andre postprosessorene setter eller kontrollerer bare senteret.

**Sikringene.**

- Hver bevegelse med målestiften vurderes mot modellen: en kule som kommer nærmere delen enn sin egen radius hvor som helst før eller etter den forventede kontakten, er en målestift som drives gjennom materiale; den flagges som en innskjæring, og postprosesseringen holdes tilbake. Et modellert touch-probe-hus vurderes også over målestiften.
- En måleavstand for touch-probe på over 2 mm flagges ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**Vanlige avvisninger:** "the back-off must not exceed the approach clearance" (tilbaketrekkingen må ikke være større enn sikkerhetsavstanden ved innkjøring); "probe feeds must be positive and the measuring feed no faster than the seek" (matehastighetene for touch-proben må være positive, og målematingen ikke raskere enn søket); "an edge is probed along X or Y, not Z" (en kant måles langs X eller Y, ikke Z); "a corner takes one X touch and one Y touch" (et hjørne krever én berøring i X og én i Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (boringen har ikke plass til målekulen og tilbaketrekkingen); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (en rektangulær tapp eller lomme trenger en størrelse; null hopper over en akse); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (lommen har ikke plass til målekulen og tilbaketrekkingen); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (sikkerhetsplanet går ikke klar av geometrien); "the probe tolerance must be positive" (toleransen for touch-proben må være positiv); "the work offset to set must be one of G54..G59" (nullpunktsforflytningen som skal settes, må være en av disse).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
