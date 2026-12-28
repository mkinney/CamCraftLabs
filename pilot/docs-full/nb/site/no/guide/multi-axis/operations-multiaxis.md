+++
title = "Fleraksede operasjoner"
description = "Ett avsnitt per flerakset type: hva den er til, de viktigste innstillingene og standardverdiene, hva den velger, sjekkene av rekkevidde og kollisjon, og avvisningene du mest sannsynlig møter."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden er oppslagsverket for typene i gruppen **Multi-axis** på båndet for [operasjoner](@/guide/operations/_index.md): 5-Axis Contour (femakset kontur), 5-Axis Parallel (femakset parallell), 5-Axis Flow (femakset flyt), Multi-Axis Contour (flerakset kontur), Swarf, Advanced Swarf (avansert Swarf), Rotary Contour (roteringsakse-kontur), Rotary Parallel (roteringsakse-parallell), Rotary Offset (roteringsakse-forskyvning), Rotary Flow (roteringsakse-flyt), Rotary Guided (roteringsakse-styrt), Multi-Axis Rough (flerakset grovfresing) og Multi-Axis Deburr (flerakset avgrading). Selve fanene og hva et klikk velger, er beskrevet på den siden; hva en avvisning betyr generelt, står i [Lese en avvisning](@/guide/reference/refusals.md).

Lengder er i mm (tommer i et tommedokument), matehastigheter i mm/min (in/min), vinkler i grader. Standardverdiene nedenfor er det en nyopprettet operasjon starter med: matehastighet 1200, matehastighet for innstikk 300, medfresing på, sikkerhetshøyde 25 over toppen av emnet, topp ved toppen av modellen, bunn ved bunnen av modellen, kuttdybde 5, kuttbredde 3 og toleranse 0.05. En operasjon som har fått ny type, beholder tallene den allerede hadde; et typebytte fra en indeksert (3+2) operasjon fjerner tiltingen.

Blått viser bevegelsen i operasjonen; stiplet oransje viser tilkjøring og retur; grått viser arbeidsstykket. Disse skissene er ikke genererte NC-baner og har ingen målestokk.

## Det alle fleraksede typer har felles

**Verktøyet.** Typene for finbearbeiding og grovbearbeiding nedenfor bruker en kulefres. Rotary Parallel (roteringsakse-parallell), Rotary Flow og Rotary Guided (roteringsakse-styrt) tar også en flat endefres eller et verktøy med hjørneradius (bull-nose), men et program med ett av disse kan ikke postprosesseres ennå (se [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) og [Rotary Guided](#rotary-guided)). Multi-Axis Deburr (flerakset avgrading) bruker i stedet en fasfres. Et feil verktøy avvises, og meldingen navngir det.

**Stillingen: forvinkel, sidehelling og maks. tilting.** Hver type har de samme tre vinklene på fanen Passes (passeringer). Standardverdiene er 0 / 0 / 90, unntatt for Multi-Axis Deburr (flerakset avgrading), der maks. tilting starter på 30 grader:

| Innstilling | Hva det gjør |
|---|---|
| Forvinkel for verktøyet | med fortegn, langs matingen: en positiv forvinkel heller verktøyet forover i materetningen, bort fra overflatenormalen (bort fra den radiale retningen for typene med roteringsakse). En negativ forvinkel heller det bakover, slik at det slepes etter snittet: dette er det maskinarbeidere kaller lag (ettervinkel) |
| Sidehellingsvinkel | på tvers av matingen: en positiv verdi heller spindelenden til høyre for materetningen, sett fra spindelen; en negativ verdi heller den til venstre |
| Maks. tilting | kjeglen som spindelen kan åpne seg til fra normalen; der overflaten krever mer, legges hellingen inn på kanten av kjeglen |

Prosjektfilen og MCP beholder det lagrede navnet `lag_deg` for sidehellingen, slik at eldre prosjekter og skript beholder verdiene sine. Multi-Axis Deburr (flerakset avgrading) er annerledes: forvinkelen og **Tool lag angle** heller begge langs bevegelsen, og kjøringen heller med forvinkelen minus ettervinkelen ([Multi-Axis Deburr](#multi-axis-deburr)).

Sentrum av kulen flytter seg ikke når verktøyet heller: stillingen bestemmer hvilken vei spindelen peker, ikke hvor snittet havner. Typene med kuleverktøy verifiserer snittene sine mot modellen som en sveipet kule, innenfor toleransen til typen. Multi-Axis Deburr (flerakset avgrading) sjekker i stedet kjeglen, skaftet og verktøyholderen.

**Merknader fra grunnplanen.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf og Multi-Axis Rough planlegger først snittpunktene og stiller deretter inn verktøyet på dem. Den innstilte banen beholder merknadene fra den planen, først og i rekkefølge, slik at en merknad som et avvist prøvepunkt eller en bratt sideflate som ikke er skåret, vises på statuslinjen og på operasjonen, og ikke går tapt når stillingen til verktøyet settes.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour og Multi-Axis Rough; av som standard). Der skaftet på det innstilte verktøyet ville berøre delen, tilter spindelen til den nærmeste klare vinkelen innenfor kjeglen for maks. tilting; posisjonene flyttes aldri. Der ingen vinkel i kjeglen går klar, stopper genereringen: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (skaftet på verktøyet berører delen ved bevegelse ... i banen med verktøystillingene, og ingen stilling innenfor kjeglen for maks. tilting (... grader) går klar - utvid kjeglen, kort ned verktøyet eller slå av unngåelsen for skaftet). Med bryteren av blir et skaft som berører, likevel fanget opp av verifiseringen i porten før postprosesseringen.

**Stillingssvinger skjer i luften, klar av materialet.** En endring av stillingen på mer enn 30 grader mellom bevegelser under sikkerhetsplanet avvises ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (en så stor sving av stillingen skjer i luften, klar av materialet, aldri i et snitt)); forbindelsesbevegelsene utfører i stedet retur, sving og innstikk.

**Maskinen må kunne nå stillingen.** En bevegelse med helling trenger en maskin med tiltende roteringsakser. Maskinsjekken avviser hver bevegelse som den monterte maskinen ikke kan utføre, og navngir den: "move ... tilts the tool; <machine> states no tilting rotary" (bevegelsen tilter verktøyet; maskinen oppgir ingen tiltende roteringsakse), "move ... commands B ... deg; <machine> states no B axis" (bevegelsen kommanderer B; maskinen oppgir ingen B-akse), "move ... commands A ... deg, the travel is ..." (bevegelsen kommanderer A, vandringen er ...). En maskin der den eneste roteringsaksen dreier om X (et bord for 4. akse), vurderes gjennom denne ene aksen: "<machine>'s only rotary, A about X, cannot reach that pose" (den eneste roteringsaksen, A om X, kan ikke nå stillingen). Den innebygde maskinen **Tilt-head 5-axis** kan innta stillingene; den vanlige VMC-en kan ikke, så postprosesser flerakset arbeid med en maskin som oppgir roteringsaksene sine.

## 5-Axis Contour (femakset kontur)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Visning av vannlinjepasseringer med en hellende verktøyakse.](../../../operation-paths.svg#Contour5D)

**Til:** finbearbeiding av bratte vegger med vannlinjeringer, der verktøyet heller bort fra veggen. Velg den framfor vannlinje i 3D Finish når verktøyholderen eller skaftet ville gnidd mot en dyp vegg i loddrett stilling.

**Valg:** ingen; den legger ringer rundt hele modellen.

Den kjører bare på utsiden av modellen. Der Z-båndet møter en innvendig vegg som er åpen ovenfra (et gjennomgående vindu, et hull eller en lomme), ville den la veggen stå uskåret, så den avviser nivået og navngir det med Z og X Y for åpningen: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ..." (femakset kontur kjører bare på utsiden av modellen: ved Z møter båndet en innvendig vegg). Flytt båndet (Top Z og Bottom Z) ut av åpningen, eller bearbeid den innvendige veggen med 2D Contour (kontur) eller 2D Pocket (lomme). En åpning som verktøyet ikke kan gå inn i ovenfra (en lomme som bare er åpen nedenfra), avvises ikke.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top Z / Bottom Z | Topp er planet til den første ringen, Bunn planet til det siste nivået |
| Heights (høyder) | Hopp under sikkerhetshøyden (retur Z) | av |
| Passes (passeringer) | Forvinkel / sidehelling / maks. tilting | 0 / 0 / 90 |
| Passes (passeringer) | Unngå kollisjoner med skaftet | av |
| Passes (passeringer) | Kamhøyde | 0.05: nivåene senkes med 2 x sqrt(verktøyradius x kamhøyde) |
| Feeds (matehastigheter) | Matehastighet / matehastighet for innstikk / medfresing | 1200 / 300 / på |

## 5-Axis Parallel (femakset parallell)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Visning av parallelle passeringer over en overflate med en hellende verktøyakse.](../../../operation-paths.svg#Parallel5D)

**Til:** finbearbeiding i raster av åpne, slake til moderat bratte områder med et hellende verktøy. Velg den framfor parallell i 3D Finish når en forvinkel holder kulen unna dødpunktet i sentrum på nokså flate områder.

**Valg:** ingen; den dekker hele modellen.

| Fane | Innstilling | Standard |
|---|---|---|
| Passes (passeringer) | Kuttbredde | Auto: ut fra kamhøyde og verktøy etter kamloven, ganget med cosinus til helningen |
| Passes (passeringer) | Forvinkel / sidehelling / maks. tilting | 0 / 0 / 90 |
| Passes (passeringer) | Unngå kollisjoner med skaftet | av |
| Passes (passeringer) | Kamhøyde | 0.05 |
| Feeds (matehastigheter) | Matehastighet / matehastighet for innstikk / medfresing | 1200 / 300 / på |

En oppgitt kuttbredde er avstanden på flatt underlag; i en helning følger den cosinus til terrenget.

5-Axis Parallel (femakset parallell) tar et startpunkt og et utkjøringspunkt. Snittet starter i rasterhjørnet nærmest startpunktet. Den siste passeringen slutter i hjørnet nærmest utkjøringspunktet. Et valgt punkt som ikke ligger nær noe hjørne, avvises med en melding som navngir det.

## 5-Axis Flow (femakset flyt)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Visning av buede overflatepasseringer som følger overflatens retning.](../../../operation-paths.svg#Flow5D)

**Til:** linjene fra 5-Axis Parallel, men slik at de følger overflatens egen retning med minst krumning i stedet for et rett raster. Velg den på sammenhengende, svungne områder der rette linjer går på tvers av flyten; på flate områder går snittet i rette passeringer. Innstillingene og standardverdiene er de samme som for 5-Axis Parallel; retningen leses fra modellen og stilles ikke inn.

## Multi-Axis Contour (flerakset kontur)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Visning av et skråstilt verktøy som følger en valgt romlig kjede.](../../../operation-paths.svg#MultiAxisContour)

**Til:** å føre kulen langs valgte modellkanter uansett hvor de ligger, med et skråstilt verktøy: en fas eller en sporing langs en 3D-kant. Velg den fremfor 2D Trace når kanten ikke ligger i ett plan.

**Valg:** én eller flere kantkjeder på Geometry-fanen. En ny operasjon gir ingen snitt før kjeder er valgt: "multi-axis contour needs at least one picked edge chain of two distinct points" (flerakse-kontur trenger minst én valgt kantkjede med to ulike punkter).

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top Z / Bottom Z | bearbeidingsvinduet; en kjede utenfor det avvises, den klippes aldri |
| Passes (passeringer) | Forvinkel / sidehelling / maks. tilting | 0 / 0 / 90 |
| Passes (passeringer) | Unngå kollisjoner med skaftet | av |
| Passes (passeringer) | Toleranse | 0.05 (kun grensen for verifiseringen; den lager ingenting) |
| Feeds (matehastigheter) | Matehastighet / matehastighet for innstikk / medfresing | 1200 / 300 / på |

**Vanlige avvisninger:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (Flerakse-kontur trenger et verktøy av typen kulefres, '...' er en ...); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (utvid topp/bunn for delens Z eller velg på nytt); "multi-axis contour found no model to ride" (flerakse-kontur fant ingen modell å følge).

## Swarf

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Visning av passeringer langs en regelflateflanke med et skråstilt verktøy.](../../../operation-paths.svg#Swarf)

**Til:** finbearbeiding av regelflateflanker (overflater som er rette i én retning, for eksempel en vegg med slippvinkel) med passeringer langs regellinjen. Velg den på vegger som er regelflater; dobbeltkrumme områder er en jobb for 5-Axis Parallel (femakset parallell).

**Valg:** ingen; regellinjen leses fra modellen.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top Z / Bottom Z | Top er planet til den første linjen, Bottom planet til den siste |
| Passes (passeringer) | Kuttbredde | Auto: etter kamhøydeloven, på tvers av regellinjen |
| Passes (passeringer) | Forvinkel / sidehelling / maks. tilting | 0 / 0 / 90 |
| Passes (passeringer) | Kamhøyde | 0.05 |
| Feeds (matehastigheter) | Matehastighet / matehastighet for innstikk / medfresing | 1200 / 300 / på |

![Usikkert CamCraft-eksempel på femakset swarf med røde kollisjonsbaner langs et sylindrisk blad](../../../images/guide/op-multiaxis-swarf.png)

**Usikkert eksempel – skal ikke postprosesseres eller maskineres.** I `examples/guide-multiaxis.camproj` har `Swarf1` **1197 advarsler om skafttreff** (skaftet eller verktøyholderen går inn i materiale), **19 advarsler om sveipetreff** (verktøyenheten går inn i materiale under en stillingsendring), **9 advarsler om hurtiggang i emnet** (hurtiggangsbevegelser går inn i gjenværende materiale) og **6 advarsler om hurtiggang i delen** (verktøyet treffer delen under en bevegelse i hurtiggang). De røde banene viser denne usikre tilstanden; dette er ikke en verifisert oppskrift for swarf. Postprosesseringen avviser prosjektet og navngir disse kollisjonene. Denne avvisningen er korrekt. Før du bruker denne oppspenningen, må du grovbearbeide bort emnemateriale som er i veien, og velge en verktøyenhet med nok rekkevidde til å gå klar av delen. Korriger ledevinkelen eller sidetiltingen, eller del opp og omorienter passeringene der verktøyenheten ikke kan gå klar av flanken. Still inn sikkerhetshøyden og returhøyden slik at hurtiggangsbevegelser og stillingsendringer skjer klar av gjenværende emne, del og fiksturer. Generer verktøybanen på nytt, og verifiser at den korrigerte operasjonen ikke har advarsler om skafttreff, hurtiggang i emnet, sveipetreff eller overskjæring før du postprosesserer eller maskinerer. Et program med stilt verktøy som emnesimuleringen rapporterer som "not judged", er ikke godkjent som sikkert; se [Kontroller](@/guide/multi-axis/checks.md).

**Vanlige avvisninger:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (swarf fant ingen regellinje å følge – denne overflaten krummer omtrent likt i alle retninger; dobbeltkrumme områder er en jobb for femakse-parallell eller Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (modellens regellinje går langs Z (vertikale vegger): flankene hører til vannlinjeringene, som er en jobb for femakse-kontur); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (regellinjen dreier over området – ingen enkelt rett passeringsretning følger den; del opp regelflatene eller finbearbeid med femakse-parallell); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (gitternettet er for grovt til at regellinjen kan ses noe sted: forfin det eller finbearbeid med femakse-parallell).

Hver stigning ved utkjøring under et liggende verktøy bevises med en eksakt avstand til verktøyets sveipte volum. En retur i hurtiggang som ikke kan gå rett opp, går først ut langs kontaktnormalen.

## Advanced Swarf (avansert Swarf)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Visning av påfølgende grove og fine passeringer langs en regelflateflanke.](../../../operation-paths.svg#AdvancedSwarf)

**Til:** Swarf kjørt fra grovt til fint. Hver grovpassering slakker Cusp height til det firedobbelte og dobler avstanden; den siste passeringen tar snittet til den oppgitte Cusp height. Velg den fremfor Swarf når én passering ville ta for mye på én gang.

Innstillinger som for Swarf, pluss **Pass count** på Passes-fanen: 2 på en ny operasjon, 1 til 4 (panelet begrenser verdien til dette). Avvisninger som for Swarf.

## Rotary Contour (roteringsakse-kontur)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Visning av ringpasseringer rundt den tilpassede rotasjonsaksen.](../../../operation-paths.svg#RotaryContour)

**Til:** finbearbeiding av et dreid arbeidsstykke i ringer rundt aksen, med verktøyet stilt ut fra den radiale retningen. Aksen følger operasjonens **Rotation axis**, ellers den monterte maskinen, ellers en tilpasning til modellen. Velg den for en del som står på aksen sin; en stang som ligger flatt, er en jobb for Rotary Parallel. Verktøylinjeikonene for Rotary Contour og Rotary Parallel viser denne forskjellen: en stående delakse Z og en liggende delakse X.

**Valg:** ingen.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top Z / Bottom Z | avbildet på stasjoner langs den tilpassede aksen: Top der kjøringen starter, Bottom der den slutter |
| Heights (høyder) | Sikkerhetsradius | av; når den er på, bestemmer radiusen hurtiggangene og forbindelsesbevegelsene, og Clearance Z beholder en merknad. Hold Clearance Z over arbeidsstykket: en verdi under det kan endre programmet. Top Z og Bottom Z blir stående: de er stasjoner langs aksen |
| Passes (passeringer) | Forvinkel / sidehelling / maks. tilting | 0 / 0 / 90, ut fra den radiale retningen |
| Passes (passeringer) | Kamhøyde | 0.05: stasjonene går nedover etter kamhøydeloven |
| Lead in / Lead out (innkjøring / utkjøring) | Lead in/out / Lead arc radius | Ingen: et radialt innstikk inn og et radialt løft ut (Tangential foreslår en radius på 2 mm) |
| Feeds (matehastigheter) | Matehastighet / matehastighet for innstikk / medfresing | 1200 / 300 / på |

**Lead in / Lead out.** Med **Lead in/out** satt til **Tangential** kjører hver passering (hver ring i Rotary Contour) som startes med et radialt innstikk, inn på delen langs en halvsirkel med **Lead arc radius**, tangent til passeringen i startpunktet. Hver passering som avsluttes med et radialt løft, kjører ut langs den speilvendte halvsirkelen. Sirkelen ligger i planet til passeringen og radialen, så innstikket stopper to radier fra delen. Verktøyet holder én stilling gjennom inn- og utkjøringen, så roteringsaksen dreier ikke. Hver inn- og utkjøring kontrolleres mot delen med den samme kontrollen av sikkerhetsavstanden til kulen som passeringene, og den må holde seg under returradiusen. Med et **Stock to leave** i Rotary Parallel leser kontrollen kulen, skaftet og holderen utvidet med det, så en inn- eller utkjøring beholder arbeidsmonnet også. Med **Do not touch**-elementer i Rotary Parallel må hver inn- og utkjøring også holde sikkerhetsavstanden til dem. Med et verktøy som ikke er senterskjærende, skrives ikke en innkjøring som ville stikke ned i emnet. En inn- eller utkjøring som ikke består en kontroll, utelates: den passeringen beholder innstikket eller løftet sitt, og en merknad navngir passeringen og årsaken. Merknadene teller også inn- og utkjøringene som er skrevet. En forbindelse som ikke er radial, får ingen inn- og utkjøring, for eksempel de aksiale forbindelsene på en stående del uten radiale høyder. En radius som ikke er et tall over 0, avvises med en melding som navngir den. I Rotary Parallel avvises en Tangential inn- og utkjøring også, med en melding som navngir årsaken, med en flat endefres eller et verktøy med hjørneradius ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), og sammen med en **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): slå av inn- og utkjøringen for grovbearbeidingsnivåene, eller la kuttdybden stå tom. **None** er programmet uten inn- og utkjøringer, uendret.

**Resolved rotation axis.** På **Passes**-fanen viser Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow og Rotary Guided **Resolved rotation axis** med kilden (**Stated by operation**, **Stated by machine** eller **Fitted from model**), **Axis point (setup frame)** og **Axis direction**. Radene leser gjeldende utkast og bruker samme løser som genereringen. De viser **Unavailable** når løseren ikke kan gi en linje.

**Vanlige avvisninger:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (modellens normaler har ingen felles rotasjonsakse – et dreid arbeidsstykke er en jobb for roteringsakse; finbearbeid en friform med femakse-typene); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (alle akser passer like godt til denne modellen – den krummer likt hele veien rundt; kuppelformede områder er en jobb for femakse-kontur eller parallell); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (arbeidsstykkets akse ligger flatt på bordet – en liggende stang finbearbeides med passeringer langs den: Roteringsakse-parallell).

**En del som ikke er et omdreiningslegeme.** På en oppgitt rotasjonslinje (operasjonens egen akse eller maskinens) finbearbeider Rotary Contour (roteringsakse-kontur) en oval, fliket eller avflatet del med ringer. Ved hver aksiale stasjon går kulen én gang rundt delen, senket ned på den langs den radiale retningen, og kontrollen med sveipet kule beviser hver bevegelse. En ring stopper der den radiale kulen ikke kan finbearbeide: en flate ved kulens ekvator, et område som er tynnere enn kulen, eller det oppgitte skaftet eller den oppgitte verktøyholderen innenfor 0.5 mm fra delen. En merknad navngir hver type stopp med de aksiale stasjonene og emnematerialet som er igjen der. Verifiseringen rapporterer ikke en manglende passering, så finbearbeid dette gjenstående emnematerialet med en annen operasjon. På en slik del avvises ledevinkel, sidetilting, et radialt bånd, valgte flater og Do not touch-elementer med en melding som navngir dem. Hver lukkede ring dreier A én hel omdreining i samme retning, så A vikler seg videre, ring etter ring, og neste operasjon vikler den tilbake. Dette koster syklustid: ved en A-hastighet på 360 grader i minuttet tar hver ring minst ett minutt. Programmets merknad oppgir omdreiningene.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Høydesylindere for roteringsakse-typene

En høyde som er en radius om rotasjonsaksen, vises i 3D-visningen som en gjennomsiktig sylinder om den aksen. Den har fargen til høyden sin (sikkerhetshøyde, retur, topp, bunn), en sirkel i hver ende, linjer langs lengden, en lys fylling og en navnelapp. Den begynner litt før emnet og slutter litt etter det. Uten emne spenner den over modellen.

- I Rotary Contour, Rotary Parallel og Rotary Offset står sylinderen der **verktøyspissen** går. En høyde uten radius er en Z-verdi, og den vises som et flatt plan. Når **Clearance radius** er på, bruker hurtiggangsbevegelsene den radiusen og ikke Clearance Z over den på siden.
- I Rotary Parallel med **Stock to leave** ligger hurtiggangsbevegelsene og forbindelsesbevegelsene så mye som overmålet lenger ut enn sylinderen. Med 0.5 mm igjen har for eksempel en sylinder for sikkerhetsradiusen på 16.2 mm hurtiggangsbevegelsene på 16.7 mm.
- I Rotary Flow og Rotary Guided står sylinderen der **kulesenteret** går. Navnelappen og høydenes tegnforklaring sier "(ball center)" (kulesenter).
- Forbindelsesbevegelsene hopper på den minste av de to radiene i Rotary Contour og Rotary Parallel. Hvis du setter returhøyden over sikkerhetshøyden der, vises sylinderen for returhøyden ved sikkerhetsradiusen.
- Sylinderen følger en verdi mens du redigerer den. Høydenes tegnforklaring viser verdien med en "R".
- Et klikk går gjennom sylinderen til delen. Sylinderen endrer ingen verktøybane.
- Hvis visningen ikke viser noen sylinder, kan aksen eller radiusen ikke leses. For eksempel trenger "Stock OD" et emne.

<a id="rotary-parallel"></a>

## Rotary Parallel (roteringsakse-parallell)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Visning av passeringer langs en stang ved påfølgende posisjoner for roteringsaksen.](../../../operation-paths.svg#RotaryParallel)

**Til:** finbearbeiding av en dreid stang med passeringer langs den tilpassede aksen, fordelt rundt omdreiningen. Velg den for en stang som ligger på maskinbordet.

Innstillinger som for Rotary Contour (inkludert merknaden om **Clearance radius** på fanen Heights), pluss **Stepover** (Auto: etter kamhøydeloven, rundt omkretsen; en angitt verdi er avstanden rundt omkretsen). Høydene leses som radier om stangens akse. 3D-visningen viser en angitt radius som en gjennomsiktig sylinder (se [Høydesylindere](#height-cylinders-of-the-rotary-kinds)).

**Verktøyet.** En kulefres, en plan endefres eller et verktøy med hjørneradius. De to siste følger kulens passeringer, med hvert punkt flyttet utover til den virkelige fresen hviler mot delen.

> Et program med en plan endefres eller et verktøy med hjørneradius **kan ikke postprosesseres ennå**. Kontrollen oppdager det hvis den virkelige fresen skjærer inn i delen, men den måler ikke emnet som fresen lar stå igjen, så postprosesseringen avvises. Bruk en kulefres for en del som du vil frese.

Med disse to verktøyene avviser operasjonen følgende og nevner det ved navn:

- en del som ikke er rund;
- et arbeidsmonn som skal stå igjen;
- **Do not touch**-elementer;
- en fremvinkel eller etterslepsvinkel;
- valgte flater;
- en radial topp- eller bunnhøyde;
- emne som fortsetter forbi en ende av modellen;
- et verktøy som ikke skjærer i sentrum, der det ville trenge en innkjøring med rampe for å komme til snitt.

**Stock to leave** på fanen Passes (mm, 0 som standard) lar et radialt arbeidsmonn stå igjen på delen, som i Rotary Flow (se [Arbeidsmonn](#stock-to-leave-on-the-rotary-ball-kinds) der).

<a id="stepdown-on-rotary-parallel"></a>

### Kuttdybde i Rotary Parallel

**Stepdown (radial)** på fanen Passes (mm, tom som standard) grovbearbeider stangen i nivåer med de samme passeringene som finbearbeider den, som i Rotary Flow (se [Kuttdybde i Rotary Flow](#stepdown-on-rotary-flow) for nivåene, luften som hoppes over, forbindelsessylinderne og **Max passes**). Dette er forskjellig:

- Passeringene planlegges én gang, med operasjonens **Stock to leave**. Hvert nivå holder disse passeringene utenfor sin egen sylinder om rotasjonsaksen, så hvert nivå er finbearbeidingsrasteret, løftet der delen ligger innenfor sylinderen.
- Luften som hoppes over, bestemmes ved at emnet leses som sylinderen rundt oppspenningens emne, ikke posisjon for posisjon. Derfor kjøres mer luft med mating over en trappet stang enn i Rotary Flow, aldri mindre. Med en fremvinkel eller etterslepsvinkel kjøres bevegelsene som nivået over allerede har tatt i snitt, med mating på nytt.
- Hvert nivå kjører inn i hvert spenn det tar i snitt, langs radien. Derfor krever en kuttdybde en kulefres som skjærer i sentrum: et verktøy som må kjøre inn med rampe, avvises, og meldingen nevner det ved navn.
- Nivåstigen henter toppen fra oppspenningens emne og bunnen fra delen. En angitt radial **Top** eller **Bottom** på fanen Heights avvises, og meldingen nevner den ved navn; Z-båndet (Top of Part Z og Bottom of Part Z) avgrenser fortsatt passeringene langs stangen. Valgte flater holder snittet på hvert nivå over de valgte flatene.
- **Do not touch**-elementer holdes klar av bare i den ene passeringen. En kuttdybde sammen med et slikt element avvises, og meldingen nevner det ved navn: fjern elementene, eller la kuttdybden stå tom. En del som ikke er et omdreiningslegeme (omviklingspasseringene), tar heller ingen kuttdybde.
- Hvert nivå kontrolleres mot delen med den planlagte kulen. Ved en vegg som vender på tvers av radien (siden i et kilespor), avvises et nivå som måtte ha trukket seg ut inn i veggen, og meldingen nevner det ved navn; det tas aldri i snitt.
- Tomt felt gir samme program som før, og prosjektfilen skriver ikke nøklene. Gjennom MCP angir du `stepdown` og `max_passes` i `params` for `add_operation` eller `edit_operation`. En kuttdybde som ikke er over 0, en Max passes under 1, eller en Max passes uten kuttdybde avvises når du bruker den eller åpner filen.

**Vanlige avvisninger:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour"; "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it"; "Rotary Parallel: a stepdown needs the setup's stock ..."; "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..."; "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..."; "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..."; "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..."; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (det samme med "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty".

**Do not touch** under **Geometry > Boundary** beskytter modellflater eller kantkjeder, som i 3D Finish (se [Rotary Guided](#rotary-guided) for hvordan passeringene stopper ved dem).

## Rotary Offset

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Visning av grovbearbeidingspasseringer som vikles rundt et dreid arbeidsstykke.](../../../operation-paths.svg#RotaryOffset)

**Til:** grovbearbeiding av en dreid stang ved omvikling: hvert nivå skreller av ytterlaget med én radial innmating, med passeringene fordelt rundt stangen. Velg den for å grovbearbeide før Rotary Contour eller Rotary Parallel.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Clearance Z / Top Z / Bottom Z | posisjoner langs den tilpassede aksen; nivåstigen grovbearbeider bare mellom dem |
| Heights (høyder) | Sikkerhetsradius | av; mens den er på, er raden Clearance Z skjult: Rotary Offset leser ikke Clearance Z, og verdien kommer tilbake når radien er av. Top Z blir stående: den er en posisjon langs aksen |
| Heights (høyder) | Kuttdybde (radial) | 5 |
| Passes (passeringer) | Kuttbredde | 3, i utbrettet buelengde rundt stangen |
| Passes (passeringer) | Arbeidsmonn | 0 |
| Passes (passeringer) | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes (passeringer) | Forvinkel / sidehelling / maks. tilting | 0 / 0 / 90 |
| Passes (passeringer) | Toleranse | 0.05 (verifiseringsbudsjettet) |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøring | Plunge (dykk), radialt nedover (også Ramp, Helix, Arc) |
| Lead in / Lead out (innkjøring / utkjøring) | Nivåslutt | Rett løft (også bue) |

**Innkjøring og nivåslutt.** Med **Entry** satt til **Plunge** starter hvert nivå med et dykk radialt ned i emnet. **Ramp** og **Helix** går ned i hvert nivå langs snittet eller rundt en boring. Rampevinkelen og skruelinjevinkelen er sanne vinkler ved verktøyspissen, på radien til hvert nivå, ikke på den utbrettede flaten, så ingen del av en innkjøring er brattere enn vinkelen du har angitt (kulesenteret, som ligger lenger ut, har en slakere vinkel). En skruelinje som er angitt med stigningen, beholder dette fallet per omdreining. En Ramp uten egen vinkel går i sikksakk med rampevinkelen fra nivå til nivå. Med **Entry** satt til **Plunge** blir ingenting omregnet: en Keep down-forbindelse mellom nivåer som ramper langs en ring, beholder rampevinkelen fra nivå til nivå slik den måles på den utbrettede flaten. Med **Level end** satt til **Arc** slutter hvert nivå med en kvartbue som stiger langs det siste snittet, i stedet for et rett løft. Radien er bueradien, eller verktøydiameteren når ingen bueradius er angitt.

Hver innkjøring og hver utkjøring må få plass i området som nivået har ryddet, under sikkerhetsradien, og gå klar av delen i programmet med verktøystillingene. Der en av dem ikke får plass, beholder det nivået dykket eller det rette løftet. Statuslinjen nevner nivået med radien og oppgir årsaken, for eksempel "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Hvis en innkjøring eller utkjøring kommer for nær delen i programmet med verktøystillingene (kulen, eller verktøyet over den langs stillingen, på skrå med eventuell fremvinkel eller sidetilting: skjærene, skaftet og verktøyholderen med sine egne diametre, eller verktøyets tegnede hals og modellerte holderkropp der det har dem), bruker alle nivåer dykket og det rette løftet, og statuslinjen sier hvorfor. Det programmet kontrolleres på samme måte; hvis det også underkjennes, avvises operasjonen med begge årsakene. **Level end: Arc** er bare tilgjengelig i Rotary Offset. Over MCP er det operasjonsparameteren `links.approach.level_exit_arc` (`true` for buen). Prosjektfilen skriver denne nøkkelen bare når buen er på.

Med **Strategy** satt til **Zigzag** avslutter hvert nivå veggene sine med en lukkende ring. Dette fjerner kammene mellom radendene på plane flater og andre vegger som står vinkelrett på radene. En ring som går en hel omdreining, hopper over sømmens dupliserte kanter, så den tar ikke to snitt langs den samme sømlinjen. En begrensning som ikke går over sømmen, lukkes normalt. Inspiser den genererte banen; dette endrer ikke avvisningene for Adaptive-sømmen nedenfor.

Omviklingen åpner delen langs én søm. Der ingen sømvinkel går klar av delens funksjoner, for eksempel på en trappet trommel fra en STEP-fil med en lomme viklet inn i overflaten, legger omviklingen sømsnittet rett gjennom et glatt bånd på den ytre overflaten eller en endeflate, midt i det bredeste slike båndet, unna alle funksjoner. Delen avvises bare der en funksjon går hele veien rundt, slik at alle vinkler treffer den.

**Vanlige avvisninger:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (utbrettingen for roteringsaksen trenger en lukket volumkropp, men gitternettet er åpent: kanter grenser bare til én fasett, altså et hull i skallet); "at every angle the seam could take (a feature all the way round), ..." (ved alle vinkler sømmen kunne ha, fordi en funksjon går hele veien rundt); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (en funksjon som ikke er dreid, for eksempel en plan flate, et kilespor eller et tverrhull, krysser sømmen til utbrettingen for roteringsaksen); "the wrapped work has no radial extent to rough" (det utbrettede arbeidsstykket har ingen radial utstrekning å grovbearbeide); "the height window leaves no station of the work to rough" (høydevinduet etterlater ingen posisjon på arbeidsstykket å grovbearbeide).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Visning av flytpasseringer som går gradvis over mellom to valgte skrueformede kanter på en dreid rotor.](../../../operation-paths.svg#RotaryFlow)

**Brukes til:** finbearbeiding av et skrueformet bånd på en dreid del, for eksempel sideflaten på en skruerotor eller et spiralspor, på en kontinuerlig 4-akset roteringsakse. Passeringene går gradvis over fra én valgt ledekant til den neste, slik at hver passering følger skruelinjen. Velg den når ringer (Rotary Contour, konturbearbeiding) eller rette passeringer (Rotary Parallel) krysser båndet i en ugunstig vinkel.

**Valg:** én eller flere kantkjeder i fanen Geometry: kantene til båndet. Det finnes ingen Top Z eller Bottom Z: de valgte kjedene avgrenser båndet. De valgte kjedene leses som ett ordnet sett:

- To kjeder bearbeider ett bånd mellom seg.
- Tre eller flere kjeder bearbeider ett bånd for hvert nabopar. En felles begrensningskjede får bare ett snitt, ikke to.
- En enkelt skrueformet kjede bearbeider hele omdreiningen: den andre kanten er den neste runden av den samme kjeden.
- En kjede som løper motsatt vei av den andre i paret, gjennomløpes baklengs, og merknadene sier fra om det. Du trenger ikke å snu et valg.

Rotary Flow avviser et sett med ledekjeder der to ledekjeder møtes eller krysser hverandre, uansett hvilke to det er, ikke bare naboer. Avvisningen oppgir de to ledekjedene og krysningspunktet.

**Rotation axis.** Aksen angis, den blir ikke bare tilpasset: operasjonens egen akse, ellers maskinens roteringsakse gjennom nullpunktsforflytningen. Uten noen av disse tilpasses aksen til modellen, som for Rotary Contour (konturbearbeiding).

En angitt akse krever ikke en omdreiningsform. En sylinder med gjæringssnitt (den ene enden vinkelrett, den andre skåret på skrå), en skruerotor, en oval del eller en del med lober og en D-flat bruker den angitte linjen, enten det er operasjonens egen akse eller linjen til maskinens roteringsakse. Vurderingen leser selve den angitte linjen og aldri en ny tilpasning. Når en pålitelig tilpasning av delen ligger på den samme linjen, godtas den angitte linjen. Når en pålitelig tilpasning ligger på en annen linje, avvises operasjonen med en tekst som oppgir delens egen tilpassede akse og ber deg rette inn delen, og den angitte linjen overstyres aldri uten beskjed. En del uten pålitelig omdreiningsform (en friformflate) bruker den første angitte linjen. På en del som er et omdreiningslegeme med noen få funksjoner i enden, for eksempel det skrå endeplanet, tolererer kontrollen det mindretallet av flater som avviker. Kulen når ned i dalene på en del med lober, og kontrollen av kulens sveipte volum beviser fortsatt hver utsendte bevegelse mot hver fasett. De andre operasjonstypene for roteringsakse avviser fortsatt en del som ikke er en omdreiningsform.

**Hold snittet unna spissen på verktøyet.** I spissen dreier en kulefres med nesten ingen skjærehastighet, så den gnir i stedet for å skjære. Denne raden i fanen Passes flytter snittet bort fra senterlinjen til verktøyet, med en av to metoder som gjør den samme jobben. Velg en i nedtrekkslisten; bare radene for den metoden vises under den, med en linje som sier hva den gjør på maskinen:

- **Off** (standard): verktøyet står over aksen og skjærer på senterlinjen sin.
- **Tilt the tool** (vipp verktøyet): radene **Tool lead angle**, **Side tilt angle** og **Max tilt**. Verktøyet heller bort fra radialen med vinklene; **Max tilt** er konusen som hellingen kan åpne, og den begrenser ikke noe annet. På en maskin med to roteringsakser beveger begge seg for å holde hellingen. På en maskin med én roteringsakse (et 4-akset bord) dreier ledevinkelen verktøyet om den roteringsaksen, og heller det mot den siden hver passering dreier om aksen; en passering som går langs aksen, eller som dreier begge veier (en S-formet ledekurve), avvises ved generering med en melding som navngir den, og det samme gjelder en sidetilt, som vipper verktøyet mot roteringsaksen. På en mill-turn der den ene roteringsaksen er C-aksen til spindelen, holder C-verdien som programmet angir, det drevne verktøyet på sin radiale posisjon, så all tilting avvises ved generering med en melding som navngir den. Verktøyet inntar passeringens skrå stilling i luft, over delen, og stikker ned til delen i den samme stillingen.
- **Shift the tool** (forskyv verktøyet): raden **Lateral shift**. Verktøyet forblir oppreist, på radialen, og kulen står så langt ved siden av aksen, slik at siden tar snittet og ikke spissen: en positiv verdi er forsiden (maskinens -Y, på en A-akse om +X), en negativ verdi er baksiden. Høydene angir fortsatt bare den radiale avstanden. En forskyvning krever en angitt akse (operasjonens egen, eller maskinens roteringsakse); med en tilpasset akse avvises den, fordi en tilpasset akse ikke har noen forside eller bakside. En forskyvning som er så stor at kulen ikke når delen, avvises, og meldingen navngir den.

Å bytte metode i nedtrekkslisten endrer ingen verdi: den gamle metoden blir værende i programmet til du angir en verdi for den nye, og da settes den til side. **Off** setter begge metodene til 0; så lenge siden blir stående på operasjonen, henter et nytt valg av en metode verdiene tilbake. Et prosjekt som angir både en tilt og en forskyvning (lagret før de utelukket hverandre, eller satt gjennom MCP), viser valget som noe som må rettes, med radene for begge metodene åpne, og generering avviser det: "Rotary Flow: lead/side tilt and shift both set; pick one". Sett en av dem til 0, eller velg metoden du vil beholde.

**Verktøyet.** En kulefres, en flat endefres eller et verktøy med hjørneradius (bull-nose). De to siste følger kulens flow-passeringer: hvert punkt flyttes utover langs verktøyaksen til den virkelige fresen hviler på delen. På en plan flate står verktøyet vinkelrett på den plane flaten, slik kulens stilling gjør, og krysser den i én bevegelse.

> Et program med en plan endefres eller et verktøy med hjørneradius **kan ikke postprosesseres ennå**. Kontrollen oppdager det hvis den virkelige fresen skjærer inn i delen, men den måler ikke emnet som fresen lar stå igjen, så postprosesseringen avvises. Bruk en kulefres for en del som du vil frese.

Med disse to verktøyene avviser operasjonen følgende og nevner det ved navn:

- et arbeidsmonn som skal stå igjen;
- en kuttdybde;
- en inn- eller utkjøring på passeringen: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none";
- en fremvinkel eller etterslepsvinkel;
- en sideforskyvning;
- forbindelsestypene **Spiral** og **Spiral lap** (bruk **Lift**).

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Sikkerhetsradius | 25 over toppen av emnet, lest som en kulesentrumsradius om aksen; den vises som en [sylinder](#height-cylinders-of-the-rotary-kinds) |
| Heights (høyder) | Returradius | av: koblinger ved sikkerhetsradien |
| Passes (passeringer) | Rotasjonsakse | følger maskinen |
| Passes (passeringer) | Hold snittet unna spissen på verktøyet | Off: kulen står over aksen |
| Passes (passeringer) | Arbeidsmonn | 0: kulen følger delen |
| Passes (passeringer) | Kuttdybde (radial) | Én passering: hele dybden i ett nivå (se [Kuttdybde i Rotary Flow](#stepdown-on-rotary-flow)) |
| Passes (passeringer) | Maks. antall passeringer | Ingen øvre grense; vises når en kuttdybde er angitt |
| Passes (passeringer) | Kuttbredde | Auto: etter kamhøydeloven; en angitt verdi er avstanden ved båndets ytterste radius |
| Passes (passeringer) | Koblingstype | Lift |
| Passes (passeringer) | Lead / side tilt / max tilt (Tilt) | 0 / 0 / 90 |
| Passes (passeringer) | Lateral shift (Shift) | 0 |
| Passes (passeringer) | Kamhøyde | 0.05: tillatt kamhøyde mellom passeringene |
| Lead in / Lead out (innkjøring / utkjøring) | Tangentiell inn- og utføring | av: radialt innstikk ned på hver passering og radialt løft av den; på: en radius i mm (2 når den slås på) |
| Feeds (matehastigheter) | Matehastighet / matehastighet for innstikk / medfresing | 1200 / 300 / på |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Arbeidsmonn i kuleoperasjonene for roteringsakse

**Stock to leave** i fanen Passes (mm, 0 som standard) lar det stå igjen materiale på delen til en senere passering. Det er likt i Rotary Flow, Rotary Guided og Rotary Parallel. Kulesentrum står så mye lenger ut fra delen, langs overflatens normal: operasjonen planlegger en kule med radius `r + stock to leave` på delen. Stoppene ved bratte ender, stoppene ved tynne ender og kontrollene av kulens sveipte volum beregnes for denne større kulen, så hver bevegelse beholder arbeidsmonnet. NC-programmet angir fortsatt spissen på den virkelige kulen.

- Bruk det til å grovbearbeide eller halvfinbearbeide med en stor kule, og finbearbeid deretter med samme operasjonstype og en mindre kule med 0.
- Verify vurderer programmet mot delen utvidet med arbeidsmonnet. Arbeidsmonnet rapporteres ikke som restmateriale. En kule som går inn i arbeidsmonnet, gir en overskjæring. Kammen mellom passeringene måles for den virkelige kulen på den utvidede overflaten, så kamhøyden er den som den virkelige kulen etterlater.
- Grensen for kuttbredden er den virkelige kulens grense. En kuttbredde som er for stor for den virkelige kulen med 0, avvises også med et arbeidsmonn.
- 0 gir det samme programmet som før, og prosjektfilen skriver ikke nøkkelen.
- En negativ verdi avvises når du tar den i bruk eller åpner filen. En verdi som er så stor at den utvidede kulen ikke får noen endelig størrelse, avvises når du genererer.
- Notes oppgir arbeidsmonnet.
- Sikkerhetsradien og returradien er kulesentrumsradier, så de endres ikke. I Rotary Parallel er de spissradier: hurtiggangsbevegelsene og koblingene ligger da arbeidsmonnet lenger ut.
- I Rotary Parallel holder et angitt radialt bånd snittet innenfor: passeringene holder seg mellom angitt Top R og Bottom R med arbeidsmonnet. Hvis en passering ikke kan holde seg i båndet, avvises operasjonen, og bevegelsen navngis. I Rotary Guided er båndet angitt i kulesentrumsradier, så arbeidsmonnet endrer det ikke.
- Den neste operasjonen vurderes mot det deklarerte emnet, ikke mot emnet som passeringen med arbeidsmonn etterlot. Dette er trygt, men den neste operasjonen kan rapportere en kobling eller en verktøyholder i emnemateriale som allerede er fjernet.

<a id="stepdown-on-rotary-flow"></a>

### Kuttdybde i Rotary Flow

**Stepdown (radial)** i fanen Passes (mm, tom som standard) grovbearbeider båndet i nivåer med det samme flytmønsteret som finbearbeider det. Hvert nivå er mønsteret for finbearbeiding, holdt utenfor en sylinder om rotasjonsaksen:

- Sylinderen til det første nivået ligger én kuttdybde innenfor ytterradiusen til oppspenningens emne. Hvert nivå etter det holder én kuttdybde lenger inn. Det siste nivået er selve mønsteret for finbearbeiding, med operasjonens eget **Stock to leave** (eller på delen når det er 0).
- Der delen ligger innenfor sylinderen til et nivå, følger nivået sylinderen. Der delen stikker utenfor den, følger nivået delen. På hver posisjon langs aksen tar derfor intet nivå et snitt dypere enn én kuttdybde under nivået over, målt radialt. Dette gjelder både i et spor som er for smalt for de øvre nivåene, og på den åpne diameteren.
- Hvert nivå kontrolleres mot delen utvidet med arbeidsmonnet, etter samme regel som for Stock to leave. Verify fjerner emnet bevegelse for bevegelse, slik at skaftet og verktøyholderen på hvert nivå kontrolleres mot emnet som nivåene før har etterlatt.
- **Luft hoppes over.** En bevegelse der hele verktøyet holder seg utenfor emnet, kjøres ikke med mating. En bevegelse der et nivå over allerede har tatt snittet, kjøres heller ikke med mating en gang til. Med koblingsstilen **Lift** deles passeringen i strekk som faktisk tar snitt. Mellom to strekk går verktøyet i retur til koblingssylinderen, indekserer og stikker ned, som mellom to passeringer. Et nivå som ikke tar noe snitt, utelates.
  - Emnet leses rundt aksen, posisjon for posisjon: en trinnet stang, eller en stang der en tidligere grovbearbeiding har etterlatt en not eller en plan flate, leses slik den er, ikke som sylinderen rundt den. Hver fasett i emnets gitternett regnes ved sitt ytterste hjørne, fordi gitternettet til en rundstang er en korde-polygon og den virkelige stangen går ut til hjørnene. Derfor regnes de plane flatene på et firkantet eller sekskantet råemne ved hjørnene sine over hele sin egen bredde.
  - Testen leser hele verktøyet langs bevegelsen: kulen, skjærene, skaftet og verktøyholderen (slik verktøybiblioteket oppgir dem; ingenting over verktøyholderen). Med foroverhelling eller sidehelling heller verktøyet bort fra den radiale retningen, og en bevegelse over et lavt trinn kan likevel føre skjærene eller skaftet inn i et høyt trinn ved siden av. En slik bevegelse tar et snitt og kjøres.
  - Uten foroverhelling og uten sidehelling regnes en bevegelse som nivået over sin egen når begge kulesentrene ligger utenfor sylinderen til det nivået. Med foroverhelling eller sidehelling avhenger verktøystillingen av bevegelsesretningen, så en bevegelse regnes som nivået over sin egen bare når et nivå over har utført nøyaktig samme bevegelse: de samme spissene og de samme verktøystillingene.
  - Emnets gitternett må være lukket. Hvis det ikke er det, leser kuttdybdefunksjonen sylinderen rundt det, og Notes opplyser om det.
  - Det som de tidligere operasjonene for fresing i samme oppspenning har fjernet, regnes også som luft: en indeksert grovbearbeiding (3+2), en grovbearbeiding med roteringsakse eller en 3-akset, med en massiv endefres, endefres med hjørneradius eller kulefres. Notes opplyser hvor mange operasjoner som ble lest. Bare det disse verktøyene helt sikkert har tatt snitt i, regnes med, noen hundredels millimeter innenfor banene deres. Ved tvil kjøres bevegelsen som et snitt.
  - Et verktøy leses ut fra tallene sine (diameter, hjørneradius, skjærlengde), ikke ut fra en tegnet fresform.
  - Hullsykluser, dreiing, fres med vendeskjær, undertrykte operasjoner, medlemmer av en mønstermappe og baner med korrigering i styringen leses ikke. En operasjon som ennå ikke er generert, leses heller ikke. En kuttdybde i en mønstermappe leser ingen tidligere operasjon.
  - Ingenting leses når programmet lar styringen glatte eller blende banen: **Smoothing** slått på i postprosessorvalgene for den aktive oppspenningen eller for kuttdybdeoperasjonens egen oppspenning (uansett hvilken type den tidligere operasjonen er); Fanuc med AI-konturstyring; LinuxCNC med banestyringen G64 P (standard der); Tormach PathPilot, Mach3, Mach4 og TinyG, der programhodet alltid skriver G64; en skriptfil for postprosessoren, en postprosessor som ikke er nevnt her, eller en redigert kopi av en medfølgende postprosessor. Bruk LinuxCNC med banestyringen G61, eller en postprosessor som ikke skriver noe blendingsord, for at kuttdybdeoperasjonen skal lese de tidligere snittene.
  - En postprosessor eller postprosessorvalg som velges først når du postprosesserer (`cam.post` i et skript, eller `--cps` og `--post-option` på kommandolinjen), kontrolleres da. Hvis de blender banen og kuttdybdeoperasjonen har lest tidligere snitt, avvises postprosesseringen, og meldingen navngir kuttdybdeoperasjonen. Velg den postprosessoren og de valgene for oppspenningen, og generer kuttdybdeoperasjonen på nytt: den kjører da gjennom denne luften.
  - Ingen snitt som er tatt før en touch-probe som setter en nullpunktsforflytning, leses: touch-proben flytter koordinatsystemet. En undertrykt touch-probe-operasjon postprosesseres ikke og flytter ingenting.
  - Forskyvninger for verktøylengde og slitasje, og glattingen som styringen utfører etter sine egne innstillinger, regnes som satt av operatøren, som for alle andre operasjoner. På en styring som glatter som standard (for eksempel en Haas med G187 på som standard, eller en Fanuc der AI-konturstyringen er satt med en parameter), må du slå dette av, eller ikke bruke en kuttdybde etter tidligere operasjoner.
  - Luft som ligger dypere enn skjærene på kulefresen kan nå, hoppes ikke over.
  - Når en tidligere operasjon endres, flyttes i programmet eller undertrykkes, eller når postprosessoren, valgene for den eller **Smoothing** endres, blir kuttdybdeoperasjonen utdatert: generer den på nytt.
  - Hvis de tidligere operasjonene ikke har etterlatt noe å ta snitt i, planlegges kuttdybden som om de ikke hadde tatt noen snitt, og Notes opplyser om det.
- Koblingssylinderen og sylinderen for sikkerhetsradiusen heves der det trengs, slik at kulen går klar av emnet. Notes opplyser når de er hevet.
- **Max passes** begrenser antall nivåer. Et emne som trenger flere nivåer, avvises, og snittene blir aldri fordelt på færre nivåer. Den kan bare settes sammen med en kuttdybde: hvis du stiller kuttdybden tilbake til én passering, tømmes den.
- Notes oppgir kuttdybden, nivåene og sylindrene deres, bevegelsene som er hoppet over på hvert nivå, og eventuelle utelatte nivåer.
- Tomt felt gir samme program som før, og prosjektfilen skriver ikke nøklene. Via MCP setter du `stepdown` og `max_passes` i `params` til `add_operation` eller `edit_operation`.
- **Med en spiralformet koblingsstil** er hvert nivå hele spiralen, holdt utenfor nivåets sylinder, og verktøyet løftes ikke innenfor et nivå. Det siste nivået er selve finbearbeidingsspiralen. Mellom to nivåer går verktøyet ut til sylinderen for sikkerhetsradiusen, indekserer og stikker ned med matehastigheten for nedstikk.
  - Luft hoppes bare over før det første snittet i et nivå og etter det siste snittet. Mellom disse blir verktøyet nede med matehastigheten for snitt, også der nivået over allerede har ferdigbearbeidet flaten. Notes oppgir hvor mange bevegelser på hvert nivå, og hvor mange millimeter, som kjøres med mating uten at det er noe emne igjen.
  - **Lift** hopper over denne luften, men går i retur og stikker ned ved hvert mellomrom mellom strekkene som tar snitt. På en rundstang i et rundt råemne er det lite eller ingenting å hoppe over, og spiralen gir det korteste programmet. På en oval eller en plan flate i et rundt råemne tar de dype nivåene snitt i bare en del av hver omdreining, og spiralen mater rundt resten.
  - Hvert nivå dreier roteringsaksen samme vei, så aksevinkelen fortsetter å øke fra nivå til nivå.
  - Der spiralen dykker radialt ned langs en vegg, som ned i et ringspor, dykker hvert nivå dypere enn nivået over på samme sted, og en dypere kule sveiper over en større vinkel. Der kan siden av kulen møte mer enn én kuttdybde med emne, i en tynn strimmel langs veggen, og kjernen litt mer. På et 3 mm spor med snitt tatt med en 2.5 mm kule med 1 mm kuttdybde har vi målt opptil 1.06 mm ved kjernen og 2.56 mm ved siden med **Spiral**, og 1.13 mm og 2.68 mm med **Spiral lap**. Hvert nivå som dykker, gir en advarsel: operasjonen viser **Review**, siden for operasjonen og Issues-listen navngir nivået, og postprosesseringen holdes ikke tilbake. Advarselen leser bare verktøybanen, ikke emnet ved siden av dykket, så den er forsiktig: den kan navngi et nivå der siden holder seg innenfor én kuttdybde. Bruk **Lift** der denne belastningen har betydning: passeringene der dykker ikke.
- En kuttdybde krever at oppspenningen har et emne. En kuttdybde som ikke er større enn 0, en Max passes under 1 eller en Max passes uten kuttdybde avvises når du bruker den eller åpner filen.

**Begrensninger for kuttdybden.**

- Nivåene tar snitt bare i båndet. Emne ved siden av et bånd som ikke går rundt hele delen, blir stående i full høyde. Skaftet eller verktøyholderen på et dypt nivå kan treffe denne veggen. Verify rapporterer da et treff med skaft eller verktøyholder og blokkerer postprosesseringen. Bruk et bånd som dekker emnet, lengre skjær, eller grovbearbeid resten først.
- Kuttdybden begrenser den radiale dybden på hvert nivå. På en vegg som skråner på tvers av passeringen, tar kulen også snitt sideveis, som ved enhver passering for finbearbeiding. Skjærebelastningen kontrolleres ikke.
- En foroverhelling eller sidehelling som passeringen for finbearbeiding ikke kan bevise, avvises på hvert nivå, og meldingen navngir den.

**Link style.** **Lift**, som er standard, returnerer hver passering til forbindelsessylinderen og flytter seg sidelengs til neste. **Spiral** holder verktøyet i snittet. På et helt bånd, der begge kantene er lukkede sløyfer som møtes innenfor kuttbredden, er båndet én sammenhengende spiral: den går inn på den første kanten, roterer bare én vei, rykker frem én kuttbredde per omdreining og går ut på den andre kanten. Det finnes ingen skjøt, ingen forbindelsesbevegelse og ingen omvikling den lange veien rundt, så det blir ikke stående igjen noen ubearbeidet flis ved en skjøt. På et åpent par går **Spiral** i rampe på tvers av båndets overflate med én kuttbredde for hver runde. Der overflaten ikke kan bevise at denne kryssingen er trygg, brukes **Lift**-hoppet. **Spiral lap** beholder dette mønsteret med runde og rampe, også på et helt bånd. Når båndet roterer på en C-akse med begrenset vandring, avvises begge spiraltypene, og meldingen nevner typen ved navn: de har ingen returforbindelse der C-aksen kan vikles tilbake. Bruk **Lift** der, eller en maskin der C roterer uten begrensning.

**Tangential lead.** Fanen Lead in / Lead out har den samme inn- og utkjøringen som Rotary Guided. Med inn-/utkjøringen på dykker verktøyet ikke lenger rett ned på starten av hver passering, og løfter seg heller ikke rett opp fra slutten, der slike merker ville blitt stående på det ferdige båndet. Det går inn langs en halvsirkel med angitt radius som møter passeringen i samme bevegelsesretning, og går ut langs den speilvendte halvsirkelen. Sirkelen ligger i planet gjennom passeringen og radialen fra aksen, og verktøyet holder stillingen gjennom hele sirkelen: roteringsaksen roterer ikke under en inn- eller utkjøring. Med en lead- eller lag-vinkel, eller når verktøyet er forskjøvet sideveis fra aksen (Lateral shift), holder inn-/utkjøringen også den stillingen. En inn-/utkjøring brukes overalt der verktøyet løftes: inn på den første passeringen, mellom passeringer med **Lift**-forbindelsen, mellom bånd og ut av den siste passeringen. En **Spiral**-forbindelse som blir i snittet, får ingen inn-/utkjøring: spiralen får én innkjøring inn på den og én utkjøring ut av den. Der en **Spiral**-forbindelse går over til **Lift**-hoppet, får det hoppet inn-/utkjøringen. Hver inn-/utkjøring kontrolleres før den skrives, på samme måte som i Rotary Guided: den må holde seg under returradiusen (eller sikkerhetsradiusen), og ingen del av verktøyet – kulen, skjærdelen, skaftet og verktøyholderen, hver med sin egen diameter og med sin egen flate ende – får berøre delen noe sted langs dykket eller løftet, halvsirkelen eller dreiningen av et skråstilt verktøy i luften. Inn- og utkjøringene kontrolleres mot modellen, ikke mot emnet. En inn-/utkjøring som ikke består kontrollen, utelates: den passeringen beholder dykket eller løftet sitt, og merknadene oppgir passeringen (passering 3 i bånd 1) og årsaken. Den siste merknaden teller inn-/utkjøringene som er skrevet. En radius som ikke er større enn 0, avvises, og meldingen nevner den ved navn. Inn-/utkjøringen kan ennå ikke kombineres med en **Stepdown** eller en **Stock to leave** større enn 0: hver av dem avvises, og meldingen nevner den ved navn ("the tangential lead is not proved on a stepdown level" (den tangentielle inn-/utkjøringen er ikke bevist på et kuttdybdenivå), "... with a stock to leave" (... med et arbeidsmonn)), fordi inn-/utkjøringen på et nivå ennå ikke kontrolleres mot emnet som nivået over etterlater, og en inn-/utkjøring med arbeidsmonn ennå ikke er bevist fra ende til annen gjennom operasjonen. Slå av inn-/utkjøringen for disse passeringene.

**Vanlige avvisninger:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (Rotary Flow trenger minst én valgt ledekjede, men fikk ingen – velg én skrueformet kant for en hel omdreining, eller de to kantene som avgrenser båndet); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (båndene mellom kjedene rykker frem i motsatte retninger – velg ledekjedene i båndrekkefølge langs overflaten); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (Rotary Flow leser sikkerhetshøyden som en radius til kulesenteret om den angitte ... – øk den); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (Rotary Flow trenger en kulefres, en flat endefres eller et hjørneradiusverktøy); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (med en flat endefres er ... ennå ikke bevist for et flatt verktøy eller et hjørneradiusverktøy); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (et flatt verktøy eller et hjørneradiusverktøy på en del som dreies om Y, der en dreining av verktøyet ville ført `B` rundt gjennom 180 grader); "Rotary Flow: a stepdown needs the setup's stock ..." (en kuttdybde krever oppspenningens emne); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (trenger N nivåer, men maks antall passeringer er M – øk maks antall passeringer eller kuttdybden); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes begrenser antall nivåer for kuttdybden – angi en kuttdybde, eller tøm max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (et kuttdybdenivå kan ikke holde spiralen utenfor bunnen sin her – kurven krysser rotasjonsaksen; bruk forbindelsestypen Lift, eller la kuttdybden stå tom).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Visning av passeringer som går i lengderetningen på en dreid stang, hver bøyd slik som den valgte ledekanten som styrer den.](../../../operation-paths.svg#RotaryGuided)

**Bruksområde:** finbearbeiding av en vridd del eller en del med spor på en kontinuerlig 4-akset roteringsakse, for eksempel et råemne til et spiralbor, en vridd stang eller en skrue med varierende stigning, med passeringer som går i delens lengderetning. Hver passering følger vridningen til de valgte ledekantene, slik at verktøyet tar snitt langs sporene, ikke på tvers av dem. Velg denne når de rette passeringene i Rotary Parallel krysser vridningen i en ugunstig vinkel, eller når vridningen skifter mellom høyre og venstre langs delen.

**Valg:** én eller flere kantkjeder på Geometry-fanen: ledekantene. En ledekant er en kant som går langs delen, i én retning langs aksen, i den retningen passeringene går: en sporkant, en brettkant eller en skjøt langs stangen. Ikke velg en endesløyfe eller en randkant som går rundt delen. Rotary Flow bruker slike som sidene i båndet sitt, men en ledekant kan ikke være en slik: den snur tilbake langs aksen, og Rotary Guided avviser den og nevner den ved navn. Den første linjen i Selection-gruppen på Geometry-fanen sier dette, og verktøytipset der gir hele regelen.

Kjeder som deler et endepunkt, slås sammen til én ledekant, og Geometry-fanen gir dem navnene **Guide 1**, **Guide 2** og så videre: Ctrl+klikk (Cmd+klikk på macOS) legger til neste del av en skjøt. En flate eller et punkt avvises. En tangentskjøt i en STEP-modell (der en avrunding møter en vegg) kan bare velges når modellen har sin B-rep-flatetabell. Hvis skjøten ikke lyser opp, importerer du modellen på nytt.

**Ledekantene styrer; de avgrenser ikke.** I motsetning til i Rotary Flow markerer ledekantene ikke kantene på området. Passeringene dekker hele delen, hele veien rundt og fra ende til ende langs aksen. Mellom to ledekanter går vridningen til hver passering gradvis over fra den ene ledekanten til den neste. For å bearbeide bare en del av lengden angir du et **Axial window**.

- Hver passering går i én retning langs aksen og tar snitt med medfres (eller motfresing) på samme måte. Mellom passeringene løftes verktøyet til returradiusen (eller sikkerhetsradiusen) og går tilbake til startsiden.
- Der vridningen skifter mellom høyre og venstre, følger passeringene den, og A-aksen snur der; merknadene oppgir ved hvilken stasjon.
- En ledekant som snur tilbake langs aksen (for eksempel en endesløyfe), avvises, og meldingen nevner den ved navn: en passering kan ikke følge den fra ende til ende. En ledekant som er kortere enn én kulediameter langs aksen (en rett avskåret endekant har ingen utstrekning langs den), avvises også. Begge avvisningene sier hva du skal velge i stedet.

**Rotation axis.** Som for Rotary Flow: operasjonens egen angitte akse, ellers maskinens roteringsakse gjennom nullpunktsforflytningen, ellers aksen som er tilpasset modellen. En **Lateral shift** krever en angitt akse.

**Hold snittet unna spissen på verktøyet.** Den samme raden som i [Rotary Flow](#rotary-flow), med **Tilt the tool** holdt av: denne typen har ingen verktøytilt ennå, og en ledevinkel eller sidetilt som et prosjekt angir, avvises ved generering (valget viser da Tilt, med radene åpne slik at de kan settes til 0). **Shift the tool** åpner **Lateral shift**.

**Ikke berør.** På Geometry-fanen, under **Boundary**, velger du **Pick protected**, velger flatene eller kantkjedene som verktøyet må holde seg unna (en ferdigbearbeidet flate, en referanseflate, den fastspente enden), velger **Done**, angir **Clearance** og trykker på **Apply**. En passering som ville ført kulen, skjærene eller skaftet nærmere et beskyttet element enn sikkerhetsavstanden, stopper før det, løftes til returradiusen og starter igjen etter det. Merknadene nevner hvert beskyttet element og hvor mange strekninger som stoppet ved det. Forbindelsen over elementet kontrolleres også: hvis returradiusen er så liten at løftet, forflytningen over eller dykket kommer nærmere enn sikkerhetsavstanden, avvises operasjonen med "raise the retract" (øk returen); øk **Retract** (og **Clearance**) eller reduser sikkerhetsavstanden. Hver bevegelse kontrolleres deretter mot de beskyttede elementene med hele verktøyet, verktøyholderen inkludert; en bevegelse som fortsatt er for nær, avvises, meldingen nevner den ved navn, og den kan ikke postprosesseres. Rotasjonsaksen og ledekantene leser fortsatt hele modellen. Med et **Stock to leave** holder verktøyet seg sikkerhetsavstanden pluss arbeidsmonnet unna et beskyttet element, som i de andre typene. Rotary Parallel virker på samme måte.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Sikkerhetsradius | 25 over toppen av emnet, lest som en kulesentrumsradius om aksen; den vises som en [sylinder](#height-cylinders-of-the-rotary-kinds) |
| Heights (høyder) | Returradius | av: koblinger ved sikkerhetsradien |
| Passes (passeringer) | Rotasjonsakse | følger maskinen |
| Passes (passeringer) | Hold snittet unna spissen på verktøyet | Off; Shift the tool åpner **Lateral shift** (0). Tilt the tool kan ikke velges: ingen verktøytilt for denne typen ennå |
| Passes (passeringer) | Arbeidsmonn | 0: kulen følger delen (som i [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Passes (passeringer) | Kuttdybde (radial) | Én passering: hele dybden i ett nivå (se [Kuttdybde i Rotary Guided](#stepdown-on-rotary-guided)) |
| Passes (passeringer) | Maks. antall passeringer | Ingen øvre grense; vises når en kuttdybde er angitt |
| Passes (passeringer) | Kuttbredde | Auto: etter kamhøydeloven; en angitt verdi er den største avstanden mellom kulesentrene i nabopasseringer, ved hver stasjon (passeringene får ujevn avstand) |
| Passes (passeringer) | Kamhøyde | 0.05: tillatt kamhøyde mellom passeringene |
| Passes (passeringer) | Aksialt vindu | av: hele delen langs aksen; fra og til i mm langs aksen fra origo for nullpunktsforflytningen |
| Lead in / Lead out (innkjøring / utkjøring) | Tangentiell inn- og utføring | av: radialt innstikk ned på hver passering og radialt løft av den; på: en radius i mm (2 når den slås på) |
| Feeds (matehastigheter) | Matehastighet / matehastighet for innstikk / medfresing | 1200 / 300 / på |

**Verktøyet.** En kulefres, en flat endefres eller et verktøy med hjørneradius (bull-nose). Den flate endefresen og hjørneradiusfresen følger kulens passeringer, med hvert punkt flyttet utover langs sin radial til den virkelige fresen (den flate endeflaten, kanten eller hjørnet) hviler på delen. Hver bevegelse mellom to slike punkter kontrolleres med den virkelige fresen og deles opp i kortere stykker der det må gjøres. Der en passering krysser et flatt parti mens roteringsaksen holdes i ro, settes stykkene på samme linje sammen igjen, slik at passeringen forblir én lang bevegelse. En hjørneradiusfres med en skjærlengde som er kortere enn hjørneradiusen, avvises med en melding som navngir den: kontrollen kan ikke lese hjørnet på et slikt verktøy i en passering som dreier.

> Et program med en plan endefres eller et verktøy med hjørneradius **kan ikke postprosesseres ennå**. Kontrollen oppdager det hvis den virkelige fresen skjærer inn i delen, men den måler ikke emnet som fresen lar stå igjen, så postprosesseringen avvises. Bruk en kulefres for en del som du vil frese.

Med en flat endefres eller et verktøy med hjørneradius (bull-nose) avviser operasjonen følgende, og meldingen nevner det ved navn:

- en sideforskyvning;
- et arbeidsmonn som skal stå igjen;
- en kuttdybde eller et maksimalt antall passeringer;
- den tangentielle inn- og utkjøringen;
- **Do not touch**-elementer;
- emne som fortsetter forbi en ende av modellen, med mindre det aksiale vinduet stopper minst verktøydiameteren pluss toleransen før den enden;
- en fremover- eller sidehellingsvinkel (avvises for alle verktøy for denne typen).

Verktøyet står på radialen fra aksen. Fremoverhelling og sidehelling er ikke tilgjengelig for denne typen ennå; et prosjekt som angir dem, avvises med en melding som nevner dem ved navn, og fanen Passes viser da de to vinklene slik at du kan sette dem til 0.

**Tangential lead.** Med inn- og utkjøringen slått på stikker verktøyet ikke lenger rett ned på starten av hver passering, og løftes heller ikke rett av fra enden, der disse merkene ville blitt stående på den ferdige overflaten. Det går inn langs en halvsirkel med den angitte radiusen som møter passeringen i dens bevegelsesretning, og går ut langs den speilvendte halvsirkelen. Sirkelen ligger i planet som dannes av passeringen og radialen fra aksen, så den stiger opp fra delen slik innstikket gjør, og verktøyet beholder stillingen gjennom den: roteringsaksen dreier ikke under en inn- eller utkjøring. En inn- eller utkjøring brukes overalt der verktøyet løftes: inn på den første passeringen, mellom passeringer, der et luftgap deler en passering, og ut fra den siste passeringen. Hver inn- og utkjøring kontrolleres før den skrives: den må holde seg under returradiusen (eller sikkerhetsradiusen), og ingen del av verktøyet - kulen, skjærdelen, skaftet og verktøyholderen, hver med sin egen diameter og med sin egen flate ende, utvidet på alle sider med et eventuelt arbeidsmonn (også den flate enden) - får berøre delen noe sted langs innstikket eller løftet, halvsirkelen eller dreiingen av et hellende verktøy i luften. Inn- og utkjøringene kontrolleres mot modellen, ikke emnet: en innkjøring i et gap som fortsatt er emne, går gjennom det med matehastighet, slik innstikket ville gjort. En inn- eller utkjøring som ikke består kontrollen, utelates: den passeringen beholder innstikket eller løftet sitt, og merknadene nevner passeringen og årsaken. Den siste merknaden teller inn- og utkjøringene som er skrevet. En radius som ikke er større enn 0, avvises med en melding som nevner den ved navn.

<a id="stepdown-on-rotary-guided"></a>

### Kuttdybde i Rotary Guided

**Stepdown (radial)** på fanen Passes (mm, tom som standard) grovfreser delen i nivåer med de samme styrte passeringene som finbearbeider den. Nivåene følger regelen i [Kuttdybde i Rotary Flow](#stepdown-on-rotary-flow):

- Det første nivået har passeringene utenfor en sylinder som ligger én kuttdybde innenfor ytterradiusen til oppspenningens emne; hvert nivå etter det har dem én kuttdybde lenger inn. Det siste nivået er selve finbearbeidingspasseringen, med operasjonens egen **Stock to leave** (eller på delen når den er 0). Dermed tar ingen nivåer et snitt dypere enn én kuttdybde under nivået over, målt radialt.
- **Luft hoppes over.** Et parti av en passering som ligger utenfor emnet, eller som nivået over allerede har skåret, kjøres ikke med mating. Hver passering kjøres i de strekningene som tar snitt i emnet. Mellom to strekninger går verktøyet i retur langs radialen til forbindelsessylinderen, indekserer og stikker ned langs neste radial, som mellom to passeringer. Et nivå som ikke skjærer noe, utelates, og merknadene sier det. Denne versjonen leser emnet som sylinderen rundt oppspenningens emne, ikke emnet slik tidligere operasjoner har etterlatt det.
- Hvert nivå kontrolleres mot delen utvidet med arbeidsmonnet, og hele programmet kontrolleres på nytt med den virkelige kulen mot delen. Verify fjerner emnet bevegelse for bevegelse, så skaftet og verktøyholderen på hvert nivå kontrolleres mot emnet som nivåene før det har etterlatt.
- **Do not touch** virker på hvert nivå slik den gjør på finbearbeidingspasseringen: hvert nivå stopper før et beskyttet element og fortsetter etter det, og hver forbindelse og hver overgang mellom nivåer kontrolleres mot elementene. Et nivå der de beskyttede elementene ikke lar noe være igjen å ta snitt i, utelates, og merknadene sier det.
- Koblingssylinderen og sylinderen for sikkerhetsradiusen heves der det trengs, slik at kulen går klar av emnet. Notes opplyser når de er hevet.
- **Max passes** begrenser antall nivåer. Et emne som trenger flere nivåer, avvises, og snittene blir aldri fordelt på færre nivåer. Den kan bare settes sammen med en kuttdybde: hvis du stiller kuttdybden tilbake til én passering, tømmes den.
- Merknadene oppgir kuttdybden, nivåene og sylindrene deres, og eventuelle utelatte nivåer.
- Tomt felt gir samme program som før, og prosjektfilen skriver ikke nøklene. Via MCP setter du `stepdown` og `max_passes` i `params` til `add_operation` eller `edit_operation`.
- En kuttdybde krever oppspenningens emne og en kulefres som skjærer i senter: hver strekning startes med et innstikk langs radiusen, ned i emnet som nivået over har etterlatt. En **Lateral shift** virker med en kuttdybde; fremoverhelling og sidehelling avvises fortsatt for denne typen, både med og uten kuttdybde.
- En kuttdybde med **Tangential lead** slått på avvises med en melding som nevner den ved navn. En inn- eller utkjøring kontrolleres mot delen, ikke mot emnet som nivåene over har etterlatt, og buen går utenfor starten av strekningen: forbi enden av delen er det emne som ingen nivåer har tatt snitt i. Slå av inn- og utkjøringen for grovfresingsnivåene; finbearbeidingspasseringen uten kuttdybde kan beholde den. En kuttdybde som ikke er større enn 0, en Max passes under 1, eller en Max passes uten kuttdybde avvises når du tar i bruk innstillingen med Apply, eller når du åpner filen.

**Vanlige avvisninger:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided bearbeider valgte kantkjeder - velg dem i Geometry-delen); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (krever en kulefres, en flat endefres eller et hjørneradiusverktøy); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (skjærlengden er kortere enn hjørneradiusen; bruk en hjørneradiusfres der skjæret dekker hele hjørnet); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (med en flat endefres er et arbeidsmonn ennå ikke bevist for et flatt verktøy eller et hjørneradiusverktøy); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (ledekjeden snur tilbake langs aksen; velg en kant som går langs delen i passeringsretningen, ikke en endesløyfe eller en rand); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (ledekjeden dekker mindre enn én kulediameter langs aksen; velg en lengre ledekant); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (ledekjedene er uenige ved en aksial posisjon; velg ledekanter som følger ett spor, eller ledekanter ved ulike posisjoner); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (kulen ville krysset rotasjonsaksen; bruk en mindre kule); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (en sideforskyvning krever en angitt rotasjonsakse); "Rotary Guided: a stepdown needs the setup's stock ..." (en kuttdybde krever oppspenningens emne); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (hver strekning startes med et innstikk; denne kulefresen skjærer ikke i senter); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (kuttdybden beviser hvert nivå mot emnet bare langs innstikkets radial; slå av den tangentielle inn- og utkjøringen, eller la kuttdybden være tom); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (det trengs flere nivåer enn maksimalt antall passeringer tillater; øk max passes eller kuttdybden); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes begrenser kuttdybdens nivåer – angi kuttdybde, eller tøm max_passes). På en maskin med begrenset vandring på roteringsaksen avvises en passering som dreier forbi vandringen, og postprosesseringen blokkeres med en melding som nevner den ved navn.

## Multi-Axis Rough (flerakset grovfresing)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Visning av grovfresingsnivåer med verktøyakser som heller nær vegger.](../../../operation-paths.svg#MultiAxisRough)

**Til:** den nivåvise grovfresingen i 3D Pocket (lomme), bevegelse for bevegelse, med spindelen stilt på skrå der en vegg eller et hjørne krever det, og loddrett der en bunn ikke krever det. Velg den fremfor 3D Pocket når skaftet eller verktøyholderen ville nådd borti en dyp vegg i loddrett stilling.

**Valg:** ingen; den grovfreser rundt hele modellen. Som en [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) (lomme) over hele modellen rydder den helt ut til emnets omriss, også emne langt fra silhuetten, og fortsetter tvers over åpne hakkmunninger uten å etterlate en rygg på en verktøyradius. Andre deler er fortsatt beskyttet av de samme kontrollene.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Kuttdybde | 5 |
| Passes (passeringer) | Kuttbredde / arbeidsmonn | 3 / 0 |
| Passes (passeringer) | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes (passeringer) | Forvinkel / sidehelling / maks. tilting | 0 / 0 / 90 |
| Passes (passeringer) | Unngå kollisjoner med skaftet | av |
| Passes (passeringer) | Toleranse | 0.05 (verifiseringsbudsjettet) |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøring | Plunge (innstikk) |

Avvisningene er de samme som for 3D Pocket (lomme), pluss stillingskontrollene ovenfor.

<a id="multi-axis-deburr"></a>

## Multi-Axis Deburr (flerakset avgrading)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Snitt av et fasverktøy vippet mot en kantbrytning, med én flanke i fasens plan.](../../../operation-paths.svg#MultiAxisDeburr)

**Til:** kantbrytningen fra [Deburr](@/guide/operations/operations-3d.md#deburr) (avgrading) med verktøyaksen vippet mot hver brytning. Én flanke på kjeglen ligger i fasens plan, slik at kanter som en loddrett kjegle ikke når, får den samme brytningen.

**Valg:** ingen; på samme måte som Deburr (avgrading) finner den de eksponerte kantene på modellen, med de samme kantfiltrene og den samme størrelsen på kantbrytningen. Emnet må være selve kildemodellen. Oppspenningen kan inneholde andre deler. Hver bevegelse kontrolleres mot dem med sin egen tilt, og også mens tilten endres. Verktøyet styrer ikke utenom en annen del: en bane som går inn i en slik del, blir likevel laget, men verifiseringen merker den, og postprosessoren avviser den. Den samme kontrollen kjøres på nytt ved postprosessering, slik at en del som du legger til eller flytter senere, også blir funnet.

En lukket kantsløyfe som vender mot verktøyet, for eksempel åpningen på et vindu eller kanten rundt en lomme, skjæres hele veien rundt i ett sammenhengende snitt. I hvert hjørne dreier verktøyet der spisslinjene til de to kantene møtes (gjæringen), ikke i verteksen, slik at både hjørnet og begge ender av hver rette kant får kantbrytningen.

**Verktøy:** en fasfres. En annen verktøytype avvises ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (flerakset avgrading legger en kjegleflanke på kantbrytningen og trenger en fasfres).

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Bredde på kantbrytning | 0.5 |
| Geometry (geometri) | Minste kantvinkel | 40 |
| Geometry (geometri) | Utilgjengelige kanter | Hopp over med merknad (eller Avvis) |
| Passes (passeringer) | Aksemodus | 5-akset tilt (eller 4-akset roteringsakse, A om X) |
| Passes (passeringer) | Forhelling / etterhelling / maks. tilt | 0 / 0 / 30 |
| Passes (passeringer) | Vern av skaft og verktøyholder | Alltid på |

Tiltgrensen, forhellingen og etterhellingen er hver begrenset til 0 til 85 grader, og 0 er tillatt. En verdi utenfor området avvises med feltnavn, område og verdi, for eksempel "max_tilt_deg must be from 0 to 85 degrees (got 86)" (feltet må ligge innenfor området). En helning, det vil si forskjellen mellom forhelling og etterhelling, som er større enn tiltgrensen, avvises med de tre verdiene. MCP `list_operation_types` oppgir området for de tre feltene.

**Rekkevidde.** Her måles maks. tilt fra den naturlige stillingen til kanten, og forhelling minus etterhelling må holde seg innenfor den. En kant uten noen fri stilling innenfor maks. tilt er utenfor rekkevidde: **Skip with note** utelater den og bryter de andre, **Refuse** stopper operasjonen. Kjeglen, skaftet og verktøyholderen kontrolleres mot delen i hver stilling. Når kanter er eksponert, men ingen stilling når noen av dem, avvises operasjonen med "no pose reaches the picked edges" (ingen stilling når de valgte kantene), eller de eksponerte kantene innenfor det programmerte vinduet. Meldingen oppgir maks. tilt, antall segmenter utenfor den og antallet som er blokkert av skaftet, verktøyholderen eller kjeglen, hver med det første stedet. Øk **Max tilt**, bruk Axis5, bruk et verktøy som når lenger ut fra verktøyholderen, eller bryt disse kantene i en annen oppspenning.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
