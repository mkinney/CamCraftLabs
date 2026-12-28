+++
title = "Operasjoner"
description = "Operasjonstypene, innstillingsfanene deres og generering av verktøybaner."
sort_by = "weight"
weight = 3
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

En operasjon er ett bearbeidingstrinn: et verktøy, et område som skal bearbeides, og hvordan snittet skal tas. Båndet viser operasjonsgruppene den monterte maskinen kan kjøre, så et dokument for en fresemaskin har ingen operasjoner for dreiing, og et dreiebenkdokument har ingen 3D-fresing. En kombinert dreie- og fresemaskin (en dreiebenk med drevne verktøy) viser begge deler.

## Operasjonstyper

| Gruppe | Operasjoner |
|---|---|
| 2D-fresing | Face (planfresing), Contour (kontur), Pocket (lomme), Slot (not), Trochoidal slot (virvelfresing av not), Slot Undercut (undersnitt i not), Trace (sporing), Adaptive (adaptiv), Offset (forskyvning), Engrave (gravering), V-Carve (V-utskjæring), Chamfer (fas), Circular (sirkulær), Thread (gjenge) |
| 3D-fresing | 3D Pocket (lomme), 3D Finish (finbearbeiding), Deburr (avgrading) |
| Hullbearbeiding | Drill (boring), Bore (utboring), Probe (touch-probe) |
| Fleraksebearbeiding | 5-Axis Contour (femakset kontur), 5-Axis Parallel (femakset parallell), Swarf, Adv. Swarf (avansert Swarf), Rotary Contour (roteringsakse-kontur), Rotary Parallel (roteringsakse-parallell), Rotary Offset (roteringsakse-forskyvning), Rotary Flow (roteringsakse-flyt), Rotary Guided (roteringsakse-styrt), Multi-Axis Rough (flerakset grovfresing), 5-Axis Flow (femakset flyt), Multi-Axis Contour (flerakset kontur), Multi-Axis Deburr (flerakset avgrading) |
| Dreiing | Facing (plandreiing), Profile Rough (profilgrovdreiing), Profile Finish (profilfinkutt), Groove Rough (sporgrovdreiing), Groove Finish (sporfinkutt), Part (avstikking), Threading (gjengedreiing), Chamfer (avfasing), Taper (konisk dreiing), Multi-Pass (flere passeringer), Form (formdreiing), Bore (utboring) |
| Plasma | Plasma Profile (plasmaprofil), Center Punch (kjørnemerking) |
| Trådgnisting (EDM) | Wire Contour (trådkontur) |
| Senkgnisting (EDM) | Sinker Burn (senkgnisting), Side Burn (sidegnisting) |
| Vannjet | Waterjet Profile (vannskjæringsprofil) |
| Laser | Laser Profile (laserprofil) |

Hver type 3D-fresing har sin egen del, med innstillinger, standardverdier og vanlige avvisninger, i [Operasjoner for 3D-fresing](@/guide/operations/operations-3d.md).

Noen typer har flere strategier. 3D-typene omfatter adaptiv grovbearbeiding per nivå, waterline, parallell, scallop, radial, spiral, morph, flow, pencil og finbearbeiding av bratte og slake områder. Drill (boring) omfatter sykluser for sentrering, vanlig hullboring, trinnvis boring, dyphullsboring, gjengetapping og utboring, og **Detect holes** finner hullene i modellen for deg. Operasjoner for fresing kan også indekseres (3+2) til et tiltet plan på en maskin som kan tilte.

Hver type 2D-fresing og hulloperasjon har sin egen del, med innstillinger, standardverdier og vanlige avvisninger, i [Operasjoner for 2D-fresing](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Innstillingsfanene

Siden til en operasjon grupperer innstillingene i faner. En type viser bare fanene den har innstillinger for. 2D Contour (kontur) er unntaket: siden er én kolonne med sammenleggbare grupper og et statusfelt øverst (se [2D Contour](@/guide/operations/operations-2d.md#2d-contour)).

Fanene er:

- **Geometry:** verktøyet og hva som skal skjæres. Velg flater, kanter eller sløyfer i visningsvinduet, og angi deretter inneslutning, forskyvning, forlengelse og ekstra eller åpne begrensninger der typen har et område. Når **Source** er satt til Selection, vises knappen **Align WCS (3-2-1)** bare for typer som tar valg av nullpunkt (en plan flate, en rett kantkjede og en verteks eller boring). Rotary Flow (roteringsakse-flyt), Rotary Guided (roteringsakse-styrt), Multi-Axis Contour (flerakset kontur), Wire Contour (trådkontur), Sinker Burn (senkgnisting) og Sinker Side Burn (sidegnisting) tar ingen slike valg, så de viser ingen knapp.
- **Heights:** sikkerhetshøyde, returhøyde, topphøyde og bunnhøyde, og hvor hver av dem måles fra.
- **Passes:** kuttbredde, kuttdybde, arbeidsmonn og typens egne strategiinnstillinger.
- **Lead in / Lead out:** hvordan verktøyet går inn i, flytter seg mellom nivåer og forlater snittet, og overgangene mellom snittene.
- **Feeds:** turtall og matehastigheter.
- **Machine:** bare på de få typene som styrer en egen maskinfunksjon.

Endringer på en side venter til du klikker på **Apply** eller {{ <icon name="act-generate" /> }} **Generate**. **Close** og et bytte til en annen side tar dem også i bruk; **Discard edits** i sidens meny for flere valg forkaster dem. Endringer som er tatt i bruk, kan angres med Ctrl+Z (Cmd+Z på macOS).

Hver type dreiing har sin egen del, med innstillinger, standardverdier og vanlige avvisninger, i [Operasjoner for dreiing](@/guide/operations/operations-turning.md).

## Hva et klikk velger

**Pick**-knappene har en svak utvalgsfarge når de er inaktive. En aktivert knapp har full utvalgsfarge og et omriss. Dette markerer det aktive valgmålet. Hold pekeren over en valgt flate, kant eller et hjørne i visningsvinduet for å utheve raden på fanen Geometry.

Alle sider som tar et valg fra visningsvinduet (operasjonsgeometri, begrensninger, innretting av oppspenningen, fiksturkoblinger, arbeidsorigo), følger den samme regelen:

- **En flate er hele flaten.** Når du klikker hvor som helst på en plan flate, eller på en glatt, buet vegg, velges hele, aldri én av trekantene som modellen tegnes med.
- **Ett klikk velger én flate; et dobbeltklikk velger de tangerende flatene.** Et vanlig klikk velger den ene flaten under markøren. Et dobbeltklikk legger til flatene som fortsetter fra den uten knekk (en avrunding og veggene den går over i), i samme angretrinn som det første klikket. Hintet i Face-modus sier dette: "Click: one face · Double-click: tangent faces" (klikk: én flate, dobbeltklikk: tangerende flater). Et rammevalg tar ett element for hver plane eller krumme flate. **Do not touch** følger samme regel: et klikk beskytter én flate, og et dobbeltklikk beskytter det tangerende båndet.
- **En kant er en virkelig modellkant:** der to flater møtes i en knekk, eller den åpne randen til et flatelegeme uten tykkelse. Linjene mellom trekantene inne i en flate, eller rundt en glatt vegg, kan aldri velges.
- **Et punkt er et hjørne** der modellkanter møtes, eller enden av en åpen kant. En verteks inne i en flate eller langs en rund kant er ikke et punkt.
- **Bare det du kan se.** Et klikk velger overflaten foran, og en kant eller et hjørne bare når det er synlig der. Ingenting bak delen velges gjennom den; drei visningen for å komme til det.
- **Bare det siden spør etter.** Nær et formelement vinner et hjørne over en kant og en kant over en flate, men bare blant typene siden tar imot: et plan velges med en flate, så det fester seg aldri til en kant.

Edge-modus velger flaten mellom kantene når ingen kant er under markøren; Alt+click (Option+click på macOS) velger ett enkelt kantsegment i stedet for hele kjeden. Samme regel gjelder for valg en AI-agent gjør over MCP med id-en til et formelement: en id som et klikk ikke kunne ha valgt, avvises, og meldingen navngir den.

## Rekkefølge

Operasjonene postprosesseres i den rekkefølgen utforskeren viser dem. Hvilken rekkefølge du bør velge, og hvorfor, er beskrevet i [Operasjonsrekkefølge](@/guide/check-and-post/order-of-operations.md).

## Snittoppskrifter

En snittoppskrift tar vare på innstillingene til en operasjon som ga gode snitt, slik at du kan bruke dem igjen på annen geometri. Den inneholder operasjonens type, verktøyet, alle parametere (dybder, kuttdybde, matehastigheter, holdebroer, inn- og utkjøringer, ramper) og det gjeldende materialet i arbeidsstykket. Oppskriftene lagres i ditt eget oppskriftsbibliotek, ikke i dokumentet.

- **Lagre:** høyreklikk på en operasjon i utforskeren og velg **Save as Cut Recipe**. Skriv inn et **Recipe name** og klikk på **Save**. Hvis navnet allerede finnes i biblioteket, blir du spurt før den oppskriften erstattes.
- **Bruk:** høyreklikk på raden **Operations** og velg **Apply Cut Recipe…**. Velg en oppskrift, og klikk deretter på **Apply to Current Pick** for å legge til operasjonen på modellen eller geometrien du valgte før du åpnet listen, eller på **Apply to Stock**. Den nye operasjonen er ett angretrinn og genereres ikke før du genererer den.

En oppskrift avvises, med navnet sitt i meldingen, når verktøyet den bruker ikke lenger finnes i dokumentet, eller når materialet i den ikke er det gjeldende materialet; alle kontrollene av en ny operasjon gjelder også. Over MCP gjør `save_cut_recipe`, `list_cut_recipes` og `apply_cut_recipe` det samme. I det åpne vinduet venter en agents `save_cut_recipe`, `rename_cut_recipe` eller `delete_cut_recipe` på at du tillater skriving til filen.

Denne oppskriften er ikke det samme som snittdataene til et vannskjærings- eller laserverktøy (per materiale og tykkelse) på siden [Maskiner](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generering

{{ <icon name="act-generate" /> }} **Generate** beregner verktøybanen og kontrollerer den. En operasjon kan være i én av tre tilstander (vist med ikonet i utforskeren):

- {{ <icon name="badge-never" /> }} **Never generated:** den har aldri blitt generert.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** noe den avhenger av (modellen, emnet, verktøyet, nullpunktsforflytningen eller dens egne innstillinger) har blitt endret siden den ble generert. Generer den på nytt.
- {{ <icon name="badge-ok" /> }} **Up to date:** den mellomlagrede verktøybanen stemmer med inndataene.

I skrivebordsappen genereres en verktøybane i bakgrunnen. Mens den kjører, viser et kort øverst i midten av visningsområdet **Generering** med operasjonens navn, "(2 of 5)" når flere operasjoner venter på tur, antall sekunder den har kjørt, en fremdriftslinje og knappen **Cancel generation**. Kortet forsvinner når verktøybanen er ferdig, når genereringen avvises (årsaken blir stående i kortet **Issues**), eller når du avbryter. Avbrytelse beholder den gamle verktøybanen og forkaster operasjonene som venter.

Vinduet kan fortsatt brukes i mellomtiden: du kan dreie visningen, velge og redigere. Hvis du redigerer, angrer eller sletter operasjonen mens den genereres, forkastes resultatet, og en melding ber deg generere den på nytt, slik at et gammelt resultat aldri overskriver nyere innstillinger. **Regenerate all stale** bruker den samme bakgrunnsprosessen og det samme fremdriftskortet. Hele bunken legges inn som ett trinn som kan angres. **Cancel generation** stopper bunken uten å erstatte de gamle verktøybanene. En enkelt Generate som du starter i mellomtiden, venter til bunken er ferdig.

Når CamCraft ikke kan beregne en trygg bane for en del av en operasjon {{ <icon name="badge-warning" /> }}, får du ikke en delvis eller gjettet bane: genereringen stopper med en melding som navngir innstillingen eller geometrien som er årsaken. Bevegelser som kontrollene merker som utrygge, markeres i visningsområdet, og en melding som navngir et sted, kan klikkes for å sentrere visningen på det.

### Tilstanden Failed, fremdrift og Cancel

En avvist generering gir en fjerde tilstand, **Failed**: operasjonen lagrer årsaken og stedet, viser årsaken der den viser operasjonens tilstand, og postprosesseres aldri. Se [Lese en avvisning](@/guide/reference/refusals.md) om hva som fjerner den.

Mens en jobb kjører, viser operasjonssiden og fremdriftskortet hvor langt den har kommet. En 3D-operasjon viser en prosentandel, eller "step 7" når bare trinn telles. En 2D-operasjon viser ingen prosentandel: kortet øverst i visningen viser operasjonen, antall sekunder den har kjørt og en tom linje, og statuslinjen på operasjonssiden viser bare "Generating". Linjen fylles, og en prosentandel vises, bare når generatoren kjenner totalen. Prosentandelen går aldri tilbake, og den viser 100 % først når verktøybanen er ferdig.

**Cancel generation** i overlegget stopper bakgrunnsprosessen ved dens neste kontrollpunkt. En avbrutt jobb skriver ingen verktøybane og ingen historikkoppføring, så en operasjon som aldri ble generert, forblir ugenerert, og en gammel verktøybane beholder sin egen status, gjeldende eller utdatert. Cancel fjerner også jobbene som venter i køen, og en Regenerate All-runde. En 2D-generator stoppes bare ved sine to kontrollpunkter: en avbrytelse etter det andre forkaster resultatet, men beregningen kan bli fullført i bakgrunnen. Åpne problemer i en operasjon, også en som har feilet, vises også på [Issues-kortet](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Kontroll

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} når skjult) viser alle mellomlagrede verktøybaner samtidig.
- {{ <icon name="act-simulate" /> }} **Simulate** spiller av programmet mot emnet. Avspillingskortet nederst i visningen har tilbake, spill av eller pause og frem, en tidslinje med ett navngitt segment for hver operasjon, tiden, hastigheten og **Stop**, som avslutter simuleringen. Klikk eller dra på tidslinjen for å flytte avspillingshodet; klikk på navnet til en operasjon for å gå til starten av den. Hold musepekeren over en operasjons del av tidslinjen for å lese navnet, tiden og start og slutt. Tidene for alle operasjonene summeres til totaltiden. Tidslinjen teller ikke med verktøyskift, pauser eller bytte av oppspenning. Dette er simuleringstider: de bruker maskinens hastigheter, og hurtiggangen fram til en operasjon regnes med i den operasjonen. De avviker fra estimatene i verktøylisten, på operasjonssiden, i oppspenningsarket og i MCP, som regner hver operasjons egen bane med en hurtiggang på 100 mm/s og legger til 20 s for hvert verktøyskift. I et vindu som er for lavt for kortet, blir Pause og Stop stående i en liten stripe nederst til høyre i visningen. **Next op** (Page Down) og **Previous op** (Page Up) setter avspillingen på pause ved starten av en operasjon, med emnet slik de tidligere operasjonene etterlater det. Avlesningen navngir operasjonen og verktøyet som tar snittet, med T-nummeret. Et tynt merke på tidslinjen viser hvert verktøyskift, og verktøytipset for hvert segment oppgir T-nummeret til operasjonen. Når vinduet er for lavt for avspillingskontrollene, beholder en liten stripe nederst til høyre i visningen **Pause** (eller **Play**) og **Stop**, slik at du alltid kan stoppe avspillingen.
- {{ <icon name="tree-stock" /> }} **Deviate** sammenligner det bearbeidede emnet med modellen og fargelegger der materiale står igjen, eller der programmet har tatt snitt inn i delen. **Frame rest** og **Frame gouge** flytter visningen til det verste stedet for hver av dem.

Flerakse-typene, Probe, Plasma Profile, Waterjet Profile, Laser Profile og EDM-typene (Wire Contour, Sinker Burn, Sinker Side Burn) har hver sin egen referanse, med innstillinger, standardverdier og vanlige avvisninger: [Flerakseoperasjoner](@/guide/multi-axis/operations-multiaxis.md), [Måling med touch-probe](@/guide/operations/operations-probing.md), [Plasmaskjæring](@/guide/operations/operations-plasma.md), [Vannskjæring](@/guide/operations/operations-waterjet.md), [Laserskjæring](@/guide/operations/operations-laser.md) og [Trådgnist og senkgnist (EDM)](@/guide/operations/operations-edm.md).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
