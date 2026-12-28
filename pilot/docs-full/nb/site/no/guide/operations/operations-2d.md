+++
title = "Operasjoner for 2D-fresing"
description = "Ett avsnitt for hver operasjonstype for 2D-fresing og hull: hva den brukes til, de viktigste innstillingene og standardverdiene, hva den velger, og avvisningene du mest sannsynlig vil møte."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden er oppslagsverket for typene i gruppene **Milling 2D** og **Drilling** på båndet for [operasjoner](@/guide/operations/_index.md) (se [Måling med touch-probe](@/guide/operations/operations-probing.md) for Probe). Se den siden om selve fanene og hva et klikk velger; se [Slik leser du en avvisning](@/guide/reference/refusals.md) om hva en avvisning generelt betyr.

Lengder er i mm (tommer i et tommedokument), matehastigheter i mm/min (in/min). Standardverdiene nedenfor er det en nyopprettet operasjon starter med: matehastighet 1200, matehastighet ved nedstikk 300, medfresing på, sikkerhetshøyde 25 over toppen av emnet, topp ved toppen av modellen, bunn ved bunnen av modellen, kuttdybde 5, kuttbredde 3 og, der en type har det, et returplan 10 over toppen av emnet. En operasjon som har fått ny type, beholder tallene den allerede hadde. Pocket (lomme), 2D Adaptive og 2D Offset (forskyvning) setter skruelinjen for innkjøringen til 0.4 x verktøyradiusen når de opprettes med et verktøy.

Hver type kontrollerer verktøyet sitt. Face (planfresing), Contour (kontur), Pocket (lomme), Adaptive, Offset (forskyvning), Slot (not), Trochoidal slot (virvelfresing av not), Circular og Bore (utboring) skjærer med en flat endefres eller bull-nose; en Slot med en **Floor radius** (en not med rund bunn) skjærer med en kuleendefres; Trace og Engrave godtar en hvilken som helst fres eller et konisk verktøy; V-Carve godtar bare en fasfres (V-bit); Slot Undercut (undersnitt i not) godtar bare en T-notfres, kilesporfres, svalehalefres eller lollipop-fres. Feil verktøy avvises med en melding som nevner det ved navn ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), og et dokument uten noe egnet verktøy får beskjed om å legge til et i verktøybiblioteket.

Bruk Ctrl+click for å bygge opp et utvalg av elementer fra flere kanter. CamCraft godtar den første kanten selv når den kanten alene ikke kan definere et område; **Generate** kontrollerer det ferdige utvalget. En aktivert Boundary-rad godtar flater og kanter uavhengig av valgmodusen på verktøylinjen. Den åpne begrensningen kan inneholde separate kjeder som beholder området mellom seg. Kjeder som krysser hverandre, berører hverandre eller er tvetydige, avvises; Contour (kontur) følger fortsatt én åpen begrensningskjede. Include- og Exclude-begrensninger må fortsatt være lukkede. En Include- eller Exclude-begrensning kan også være en lukket kjede eller et helt lag i en plassert DXF-skisse. En åpen kjede der avvises med en melding som nevner den ved navn ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

En begrensning begrenser banen, eller den avvises. I en utfresingsoperasjon som 2D Pocket (lomme) vil en Include som ligger helt inne i området som allerede er bearbeidet, "adds no area, so it limits nothing", og den avvises med en melding som nevner den ved navn når du genererer: for å holde snittet innenfor den sløyfen, angi den som **Boundary** i stedet. En begrensning som ses rett fra kanten langs operasjonens verktøyakse, avgrenser ikke noe område der, og den avvises når du angir den. En verktøybane som ble lagret før denne regelen, vises som **Stale** én gang og genereres på nytt.

På **Geometry > Boundary > Tool** flytter **Inside boundary offset** den valgte kanten eller flatesløyfen før verktøyinneslutningen: en positiv verdi utvider området utover, og en negativ verdi krymper det. **Outside boundary offset** flytter bare grensen på emnesiden av en åpen begrensning; den valgte kanten blir liggende. For eksempel trekker Outside boundary offset -2 mm passeringene i luft 2 mm innover uten å flytte kanten på delsiden. Et lukket område har ingen ytterside, så innstillingen har ingen virkning der. Begrensninger som krysser hverandre eller er tvetydige, avvises fortsatt; rett opp valgene i stedet for å legge til en forskyvning.

Blått viser bevegelsen i operasjonen; stiplet oransje viser tilkjøring og retur; grått viser arbeidsstykket. Disse skissene er ikke genererte NC-baner og har ingen målestokk.

<a id="dxf-profiles"></a>

## DXF-profiler

En DXF-profil hører til emnet i en oppspenning; den er ikke en volummodell. Se [Plasser en DXF-profil](@/guide/set-up/setups.md#place-a-dxf-profile). En 2D-operasjon kan angi profilen som kilde. **2D Contour (kontur), 2D Chamfer (fas), Trace, Engrave, Slot (not), Trochoidal slot (virvelfresing av not), 2D Pocket (lomme), 2D Adaptive og 2D Offset (forskyvning) genererer fra valgte kjeder eller lag.** Andre 2D-typer, inkludert Face (planfresing), avvises med en melding som nevner dem ved navn, og lager ingen verktøybane. 2D Contour, 2D Chamfer, Trace og Engrave genererer også fra en hel profil. Chamfer krever lukkede tegnede kjeder: en åpen tegning angir ingen materialside. For å fase en åpen kant på delen, velg heller den kanten på modellen; en åpen modellkant får siden sin fra veggen under den. Contour, Trace og Engrave støtter også åpne kjeder, med sine egne restriksjoner. En hel profil avvises som kilde for 2D Pocket, Adaptive og Offset. Velg i stedet de tiltenkte lukkede kjedene eller et lag. Slot og Trochoidal slot krever ett valgt notomriss eller én valgt senterlinje, ikke hele profilen. Én operasjon skjærer én kjede: lag én operasjon for hver not i et lag. En senterlinje kan være rett eller buet (linjer og tangerende buer, se Slot nedenfor). En lukket kjede leses alltid som et notomriss, aldri som en senterlinje. Wire Contour, utenfor gruppen for fresing, støtter én valgt lukket kjede, med forbehold om kontrollene for tråd og emne. En profil har ingen modelltopp eller modellbunn: bruk emne eller faste høydereferanser. Skråstilte 3+2-operasjoner på profiler avvises.

For [2D Chamfer](#2d-chamfer) (fas) gir en tegnet kjede ingen tillatelse til å fase en del som skal beholdes. Overlappskontrollen for hele utvalget bruker de samplede områdene, med slingringsmonnet for kurver og rutenett som er beskrevet nedenfor. Den er ikke en eksakt skjæringstest for de opprinnelige kurvene. Identiske kjeder og nøstede kjeder som deler en begrensning, avvises også. Disse kontrollene utføres før generering ved hver spissforskyvning og materialside, inkludert Auto. Samplede områder som er adskilte, strengt nøstede, berører hverandre langs en kant eller i et punkt, er fortsatt tillatt, med forbehold om kontrollene for side, verktøy og forskyvningsklaring nedenfor. Analytisk nøstede kurver som ligger tettere enn samplingsfeilen, kan få samplede begrensninger som krysser hverandre, og bli avvist. Ørsmå rutenettaliaser kan også gjøre en reell berøring til en avvisning på grunn av sammenfallende begrensninger; det er ingen garanti for at hver reelle berøring eller nøstede kurve vil bli generert.

## Emne igjen på bunnen

På **Heights** i **Face**, **2D Contour (kontur)** eller **2D Pocket (lomme)**, angir du **Emne igjen på bunnen** for å justere det siste snittnivået. En positiv verdi lar det stå igjen materiale over **Bottom Z** eller **Cut Z**. En negativ verdi skjærer under den høyden der kontrollene av del, emne og fikstur tillater det. Null beholder de vanlige snittnivåene. **Stock to leave** angir fortsatt det radiale tillegget på veggen. CamCraft avviser et siste nivå på eller over operasjonens **Top Z**. For et tillegg ulik null i **Face**, slå på **Stage down to Cut Z** og angi **Top Z** og **Stepdown**. **Top Z** gir CamCraft en uttrykkelig grense for det siste snittet. For **Face** i ett enkelt plan uten **Top Z**, la **Emne igjen på bunnen** stå på null.

Eldre prosjekter og snittoppskrifter uten lagret **Emne igjen på bunnen** lastes med null. Et bibliotek som inneholder et tillegg ulik null, bruker versjon 2 av snittoppskriften. En eldre CamCraft avviser hele biblioteket så lenge en oppskrift i det har et tillegg ulik null. Et bibliotek der alle tillegg er null, bruker versjon 1.

## Face (planfresing)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Toppvisning av parallelle passeringer for planfresing over toppen av emnet.](../../../operation-paths.svg#Face)

**Til:** å fjerne emnet over delen, vanligvis den første operasjonen. En ny Face (planfresing) skjærer fra toppen av emnet ned til toppen av delen, i trinn. Start og utkjøring er **Automatic**. I den åpne gruppen **Geometry** skriver **Pick start** eller **Pick exit** og et klikk på delen eller emnet punktet; generatoren fester det til et hjørne av flaten. **Type X Y** starter fra det automatiske hjørnet. Velg den fremfor en lomme når området som skal ryddes, er hele toppen av emnet, ikke et område inne i delen.

**Picks:** ingen er nødvendige. Den planfreser hele emneomrisset som standard; valg avgrenser den til et mindre område.

Når du velger en flate, viser høydeforklaringen i visningsvinduet en **Picked face**-rad under **Cut**: høyden på flaten og emnet over den. Raden endrer ingen høyde. Hvis valget ikke gir noe plan, sier raden hvorfor og hva du skal velge i stedet. For eksempel har en "open body" et hull i gitternettet sitt: reparer gitternettet, eller velg en flate på et lukket legeme. I en smal visning bruker raden to linjer, eller viser bare høyden eller årsaken.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Snitt-Z | toppen av modellen + 0 (toppen av emnet + 0 når ingen del er lastet inn) |
| Heights (høyder) | Trinnvis ned til snitt-Z (Topp-Z, kuttdybde) | på: Topp-Z tom (fra toppen av emnet), kuttdybde 0.5 mm |
| Heights (høyder) | Emne igjen på bunnen | 0 |
| Passes (passeringer) | Kuttbredde (Y-avstand) | 3 |
| Passes (passeringer) | Hull | Løft over (eller Snitt tvers gjennom luften, løft over øyer; Snitt rett gjennom) |
| Passes (passeringer) | Passeringen starter ved | Auto, brukes ikke: radene går fra kant til kant, så det finnes ingen rekkefølge innenfra eller utenfra |

På **Passes** slår du på **Arc turns at row ends** for å runde av vendingene mellom radene i planfresingen. Med **Arc radius = half the row spacing** er vendingen en halvsirkel der den får plass. For å angi en mindre **Arc radius**, fjern haken i den avmerkingsboksen. Der det er plass, forbinder CamCraft to kvartbuer med en rett bevegelse utenfor området for planfresing.

**Do not touch** finnes under **Geometry > Boundary > Boundaries**. Velg **Pick protected**, velg modellflater eller kantkjeder, og velg deretter **Done** og **Apply**. **Clearance** legger til plass rundt hele verktøyoppsettet (skjærdel, skaft og verktøyholder). Planfresingsradene stopper før de beskyttede elementene når hvert nivå beholder trygg plass; materialet der blir ikke planfrest. Når et beskyttet element sperrer ett eller flere nedre planfresingsnivåer, slik at planfresingen ville stoppet over **Cut Z**, avviser CamCraft operasjonen og navngir elementet (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) i stedet for å stoppe for tidlig med bare en merknad. Når ingen nivåer har trygg plass til planfresing, avviser CamCraft med `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Beskyttede elementer forblir uthevet mens operasjonen er valgt.

**Største kuttbredde.** En Face (planfresing) avviser en kuttbredde som er større enn det verktøyet dekker i én rad: en ribbe ville blitt stående mellom to rader. En endefres dekker hele diameteren sin. En hjørneradiusfres dekker den flate delen, det vil si diameteren minus to hjørneradier: en 10 mm hjørneradiusfres med 1 mm hjørneradius tar høyst 8 mm. En planfres med vendeskjær dekker skjærediameteren ved spissen (DC) minus to neseradier, ikke den større diameteren øverst i snittet: en 45 grader fres med DC 50 og 0.8 mm neseradius tar høyst 48.4 mm. En ny Face starter på 3 mm for hvert verktøy, så angi en mindre kuttbredde for en 2 mm endefres. En planfresing som bare tar én rad, leser ingen kuttbredde.

**Det den flate delen ikke når.** Et verktøy med hjørneradius eller en fres med innstillingsvinkel etterlater materiale over Cut Z der den flate delen ikke når: langs en vegg, langs kantene på en flate som er bredere enn den flate delen og tas i én rad, og ved siden av et hull som passeringene går tvers over. Operasjonen vises da som ufullstendig, og merknaden oppgir størrelsen: bredden på et bånd, høyden og bredden på en hjørnerygg, eller arealet ved siden av hullene. En flat endefres etterlater ingen slik rygg.

**Vanlige avslag:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (kuttbredden etterlater bånd som verktøyet ikke når); "staged facing needs a positive stepdown" (trinnvis planfresing krever en positiv kuttdybde); "Top Z (first cut level) is below Cut Z" (nivået for det første snittet ligger under Cut Z); "clearance plane not above the first cut level" (sikkerhetsplanet ligger ikke over nivået for det første snittet); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (kan ikke planfrese ned til Cut Z uten å komme i konflikt med beskyttede elementer).

<a id="2d-contour"></a>

## 2D Contour (kontur)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Toppvisning av én profil med forskyvning, fulgt rundt en vegg.](../../../operation-paths.svg#Contour)

**Til:** én vegg, innvendig eller utvendig, som følges på et sett med nivåer: profiler, knaster og boringer. Velg den fremfor en lomme når bare veggen må freses.

**Valg:** flater eller lukkede kantkjeder for veggen; en åpen kjede kan legges til som en åpen begrensning.

**Contour-siden.** 2D Contour (kontur) har en side med én kolonne, ikke faner. Et statusfelt øverst viser ett statusord: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** eller **Blocked**. Under det ligger innstillingene i seks sammenleggbare grupper: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** og **Accuracy and output**. En sammenlagt gruppe viser et sammendrag av verdiene på én linje, og en gruppe med et problem viser et varselmerke. Hver høyderad (**Clearance**, **Retract**, **Top**, **Bottom**) viser under seg resultatet som Z i oppspenningens nullpunktsforflytning; der ingen Z i nullpunktsforflytningen kan oppgis (en dreid eller vendt WCS, eller en WCS med delen i spindelen), viser den verdens-Z og forklarer hvorfor. **Generate**, **Apply** og **Close** står nederst på siden; **Rename**, **Clear toolpath**, **Discard edits** og **Delete operation** ligger i sidens meny for flere valg.

**Finish in this operation** (gruppen Passes) tar en sekvens med finsnitt etter grovpasseringen. Når den er av, har operasjonen ingen oppføring for finbearbeiding. Når den er på, starter den med en **Finish allowance** (`A`) på 0.25 mm (det radiale materialet oppå **Stock to leave** `S` som finbearbeidingspasseringene fjerner), **Finishing passes** (`N`) 1 (1 til 64) og **Spring passes** 0 (0 til 4).

- **Radiale bånd:** grovbåndet skjærer ved `S + A`, hver finbearbeidingspassering `i` (`1..=N`) skjærer ved `S + A * ((N - i) / N)`, slik at den siste finbearbeidingspasseringen havner på `S`, og hver fjærpassering gjentar den siste banen langs veggen ved `S`. Endelig **Stock to leave** (`S`) blir igjen på veggen og i bunnen. For eksempel gir `S = 0` mm, `A = 0.30` mm, `N = 2` og `1` fjærpassering båndene arbeidsmonnene `0.30, 0.15, 0, 0` mm: grovbåndet etterlater `0.30` mm, finbearbeidingspassering 1 etterlater `0.15` mm, finbearbeidingspassering 2 skjærer til `0` mm (`S`), og fjærpasseringen gjentar denne banen langs veggen ved `0` mm. Med `S = 0.10` mm og samme `A`, `N` og fjærpassering er hvert bånd `0.10` mm større (`0.40, 0.25, 0.10, 0.10`), og det blir igjen `0.10` mm arbeidsmonn; finmonnet `A` er materialet mellom grovbåndet og `S`, ikke det som til slutt blir igjen på emnet.
- **Finish feed:** **Override finish feed** (gruppen Tool) kopierer gjeldende **Feed** til **Finish feed** når den slås på, og holder deretter verdien uavhengig av senere endringer i **Feed**; når den slås av, arver finbearbeidings- og fjærpasseringene **Feed** igjen. Overstyringen blir værende i operasjonen mens sekvensen er av.
- **Inn- og utløp, returer og avslag:** hvert bånd bruker operasjonens innstillinger for inn- og utløp på nytt og går i retur til sikkerhetsplanet mellom de radiale båndene. De eksisterende begrensningene for verktøyradiuskorrigering (G41/G42) gjelder, og hvis et senere bånd ikke kan tas med et rent snitt, avvises operasjonen og navngis.
- **Når du bør bruke en separat operasjon:** bruk separate operasjoner for grov- og finbearbeiding når finbearbeidingen krever et annet verktøy eller en annen innkjøringsstrategi, og bruk en separat finpassering med **2D Pocket (lomme)** ved utfresing av en lomme i stedet for å gjenta en bane som rydder området. Apply sender verdiene gjennom den samme angrebare redigeringen som MCP, og en ugyldig verdi avvises og navngis.

For en plassert DXF-profil har hver åpne skissekjede et valg mellom **Centerline**, **Left** eller **Right** under **Per-chain overrides**. Left og Right plasserer verktøysenteret én fresradius pluss **Stock to leave** fra kjeden. Det første primitivet i importrekkefølgen som tilhører kjeden, bestemmer retningen. Direkte entiteter kommer før utvidede INSERT-er; en blokks egne elementer kommer før nestede INSERT-er. Speiling utføres før dette valget. Primitiver med blandede retninger gir ingen entydig tegnet retning, så kontroller de rapporterte endepunktene og forhåndsvisningen. Left og Right bruker denne retningen etter **Reverse**; å endre operasjonens innstilling for medfresing/motfresing endrer skjæreretningen, ikke den valgte fysiske siden. Centerline beholder den eksisterende kjøringen på selve kjeden. Et uttrykkelig valg av Left/Right går foran operasjonens Side-innstilling for den kjeden. Lukkede skissekjeder beholder valgene Auto, Inside og Outside.

Å velge geometri på nytt eller endre kilden fjerner arvede Left/Right-valg for kjeder som ikke lenger er valgt; Undo gjenoppretter kilden og valgene sammen. Gamle, inaktive Inside/Outside- eller Reverse-rader har ingen virkning. En uttrykkelig angitt Left/Right-rad må navngi en valgt åpen kjede; ellers avvises den og navngis, også etter at et prosjekt er åpnet. Hvis den valgte profilen ikke kan leses, beholder CamCraft valgene for den og rapporterer lesefeilen i stedet for å slette dem uten å si fra.

MCP bruker den samme innstillingen i `set_operation_geometry`: et `sketch_chain`-valg kan inneholde `"side":"left"` eller `"side":"right"`, med valgfri `"reverse":true`. Utelat `side`, eller angi `null`, for en åpen senterlinje. For en åpen skissekjede returnerer `list_features` `drawn_start` og `drawn_end` i verdenskoordinater. Velg Left/Right sett fra `drawn_start` mot `drawn_end`, og bruk deretter Reverse. Begge feltene er uten verdi (JSON-verdien «null», ikke tallet null) for en lukket kjede. De eldre feltene `start` og `end` beholder sin kanoniske rekkefølge for eksisterende klienter og uendret kjøring langs senterlinjen uten valgt side; de angir ikke tegningsretningen. Inside/Outside på en åpen kjede og Left/Right på en lukket kjede avvises med kjedens navn. Disse valgene per kjede endrer ikke materialsideinnstillingene under **Boundaries** og gjelder ikke for 2D Chamfer.

En skissekjede med valgt side som berører seg selv, går tilbake over seg selv eller har en forskyvning som folder seg, avvises med kjedens navn. Hovedkjøringen, nedstikket, inn- og utløpene og forlengelsene av dem må i skjæredybden holde en avstand til de valgte lukkede veggene og de åpne veggene med valgt side på fresradius pluss **Stock to leave**. Det tillatte avviket ved streifing er det minste av 0.01 mm og halve denne forskyvningen; faktisk berøring avvises fortsatt. Et inn- eller utløp som krysser en annen del av den veggen, avvises selv i jobber med bare emne. Baner for lukkede kjeder kontrolleres også mot de åpne veggene med valgt side, inkludert høyden på kildens toppnivå når den føres inn i snittet. Et avslag navngir veggen og kjeden det tas snitt langs, eller sier at det er en gruppe når flere lukkede sløyfer skjæres i én passering. Åpne senterlinjer uten valgt side er ikke vegger og beholder den bevegelsen det er bedt om, men de endelige snittene deres må også gå klar av en vegg med valgt side i samme operasjon. Bruk en separat senterlinjeoperasjon for en tilsiktet kryssing. Uten noen åpen kjede med valgt side er virkemåten uendret. Senterlinjer uten valgt side beholder også de eksisterende avslagsmeldingene. Holdetapper og valg av start/utkjøring på kilden avvises også for den kjøringen. De eksisterende kontrollene av control/wear-korrigering for åpne kjeder gjelder fortsatt; inn- og utløp, dybdenivåer, innkjøringer og forbindelser oppfører seg som før. Inspiser forhåndsvisningen og den genererte banen før postprosessering.

Disse ekstra veggkontrollene bruker kordetilnærminger, ikke nøyaktig avstand til kurven. CL-buer ber om en pilhøyde på 0.001 mm for kordene; samplingen av DXF-kjeder ber om 0.0001-0.0005 mm, avhengig av bearbeidingens toleranse. Hver sampler begrenser en bue til 1024 segmenter. Når de forespurte feilgrensene oppnås, kan den faktiske sikkerhetsavstanden være omtrent 0.0015 mm mindre enn det samplede resultatet, utover den tillatte streifemarginen. På en svært stor bue kan samplerens begrensninger gjøre kordene mindre nøyaktige. Kontrollen krever da større sikkerhetsavstand, slik at denne grensen fortsatt gjelder. En vertikal (XZ eller YZ) innkjøringsbue kan bli avvist like over materialet, innenfor det dobbelte av sin egen kordefeil. Hvis kordene til en åpen kjede med valgt side avviker for mye til at kjedens egen kjørebane kan kontrolleres, avvises kjeden, og meldingen navngir den. Del opp kurven i kortere buer. En lukket kjede avvises ikke av denne grunnen alene, bare når et snitt med valgt side kommer nær den.

Hvis du endrer den importerte geometrien, lagene eller tegnerekkefølgen i en kildetegning, blir en bearbeiding med en Left/Right-kjede utdatert. Dette gjelder også kjeder du ikke har valgt, og endringer som beholder alle kjede-ID-er. Generer den på nytt.

Med **Do not touch** viser forhåndsvisningen fortsatt den nominelle kjørebanen. Den leser de beskyttede elementene for å samsvare med avgjørelsen ved generering; Generate kontrollerer skjærebanen som gjenstår etter at de beskyttede områdene har klippet den. I en oppspenning med en skråstilt nullpunktsforflytning kan forhåndsvisningen vise en kjørebane som Generate avviser.

| Gruppe | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Side | Auto (Inside, Outside); Auto kan ende på Inside ut fra de valgte ringene, og sier da fra om det |
| Heights (høyder) | Retur (mellom passeringer) | emnets topp + 10 |
| Heights (høyder) | Kuttdybde | 5 |
| Heights (høyder) | Emne igjen på bunnen | 0 |
| Passes (passeringer) | Arbeidsmonn | 0 |
| Passes (passeringer) | Antall / bredde / høyde for holdetapper | 0 / 5 / 1 |
| Lead in / Lead out (innkjøring / utkjøring) | Til-/frakjøring | Linear, lengde 8 (None, Arc, Tangential, Perpendicular) |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøring | Plunge, skruelinjeradius 1 |
| Accuracy and output (nøyaktighet og utdata) | Toleranse | 0.01 |

En holdetapp må ikke være høyere enn snittet. Når holdetapper er slått på, avvises en holdetapphøyde som er større enn snittdybden (Top Z minus Bottom Z) med en melding som navngir feilen, for eksempel "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", slik at et hopp over en holdetapp aldri kan gå høyere enn sikkerhetsplanet.

**Plassering av holdetapper.** Som standard fordeles holdetappene jevnt rundt hver lukkede ring. For å sette hver holdetapp der jobben krever det, angir du plasseringen som et X/Y-punkt på modellen: på MCP, `edit_operation` med `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (antallet må være lik antall plasseringer); prosjektfilen lagrer dem under `picks.tabs`, og en slik fil lagres som versjon 104, slik at en eldre CamCraft avviser den i stedet for å fordele holdetappene jevnt. Contour-siden viser foreløpig bare antall holdetapper. Hver plassering tilhører den lukkede ringen som er nærmest - velg på veggen eller ved siden av den, innenfor halvannen verktøydiameter pluss arbeidsmonnet fra fresebanen - og én holdetapp sentreres der. Hver ring som antall holdetapper ville gitt holdetapper - hver ring med snitt under toppen av holdetappen, og på en kontur av hele modellen ringene i alle dybdebånd - trenger minst én plassering: en ring uten plassering kan føre til at delen dens skjæres løs, så konturen avvises, og posisjonen i avvisningen markerer den ringen. Bare en ring der ingen holdetapp får plass, blir stående hel under toppen av holdetappen, slik den også gjør med antall holdetapper. En avvisning angir en holdetapp med nummeret i listen. Holdetappen følger samme regel som en holdetapp angitt med antall: bredden pluss verktøydiameteren blir stående uskåret under toppen av holdetappen, bredere der et hjørne eller en til- eller frakjøring krever det for å beholde bredden, og den flyttes aldri. En plassering der regelen ikke kan oppfylles, avvises med en melding som navngir den, og ingenting skjæres: utenfor alle ringer, to holdetapper som overlapper eller vokser sammen til én, en holdetapp som er lengre enn ringen sin, en ring uten snitt under toppen av holdetappen, eller en holdetapp som et annet snitt skjærer inn i. Et startpunkt sammen med angitte plasseringer, en skråstilt (3+2) kontur, en DXF-skissekilde, åpne strekninger og **Do not touch**-elementer avviser foreløpig angitte plasseringer; valg av dem i visningsvinduet og en liste på Contour-siden kommer i neste leveranse.

**Side Auto på en valgt ring** leser delen på ringens eget nivå. Den ser like under toppen og like over bunnen av høydeområdet til valgene og undersøker hvilken side som har materiale. Kanten på en blind boring får derfor snittet fra innsiden, selv om bunnen i boringen fyller delens omriss sett ovenfra. Hvis de to nivåene ikke stemmer overens, eller det er materiale på begge sider, avviser Auto med en melding som navngir årsaken: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Still da inn Side selv. Hvis ingen nivåer viser materiale på noen av sidene (en platedel), avgjør delens omriss.

En valgt ring der den valgte siden ligger inne i delen på alle nivåer, avvises også, i stedet for at bare topplanet kjøres i luft. For eksempel Outside på en hullvegg: meldingen navngir ringen, toppen av delen og løsningen: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". En Contour av hele modellen er uendret. Der en Contour av hele modellen lar emne stå igjen mellom sveipene til to omriss, angir en merknad stedet og høyden ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Verktøybanen er den samme; fjern dette emnematerialet med en lomme, eller kontroller at veggen kan bli stående.

En åpen strekning valgt på en del skjæres på siden uten materiale, med en forskyvning lik verktøyradiusen pluss arbeidsmonnet. For en strekning valgt på emnet velger **Side** i stedet forskyvningen: Inside går mot emnet, og Outside går bort fra det. Auto går bort fra delen; det krever at det på alle nivåer er entydig hvilken side delen ligger på. En tvetydig side avvises. Kontroller den genererte banen før postprosessering. CamCraft avviser en åpen strekning der den materialfrie siden skifter, eller der forskyvningen gir et snitt i delen som skal beholdes. En strekning med delen som kilde og uten delmateriale ved siden av beholder kjøring på senterlinjen, og banemerknadene sier fra om det.

På **Passes** slår du på **Arc turns at corners** for å runde av hjørner som svinger mot den materialfrie siden. Hjørner som svinger mot delen, forblir skarpe, og banemerknadene angir hvilke. **Arc radius = tool radius** er den automatiske innstillingen. Fjern haken for å angi en **Arc radius**.

En innvendig **Ramp**-innkjøring går nedover langs tilkjøringen og ringen med innkjøringsvinkelen. En innkjøringsvinkel som ikke er angitt, betyr 3 grader, uavhengig av koblingsvinkelen. Hvis det er for liten plass til denne rampen, melder banen hva som er brukt i stedet, og bruker matehastigheten for dykking. Les de genererte merknadene om innkjøring.

På en utvendig kontur går **Ramp** også nedover langs tilkjøringen og ringen til hvert nivå. **Helix** bruker den samme rampen, ikke en sirkulerende skruelinjebane; en banemerknad forklarer erstatningen én gang. Standardvalget **Plunge** er uendret. Der det står holdetapper på nivået, eller tilkjøringen og ringen er for korte for rampevinkelen, bruker banen i stedet et streifende dykk ved tilkjøringen og oppgir årsaken. Kontroller disse merknadene og den genererte nedføringen. Dette lover ikke en rampe mellom alle ringer på samme dybde.

En **Arc**-innkjøring på en utvendig kontur går ned ved siden av veggen, på en bue som ender i retningen til det første snittet. Hurtiggangen stopper ved **Plunge height** over toppen av emnet (2 mm som standard), som for de andre innkjøringene. Verktøyet går deretter ned til starten av buen med matehastigheten for dykking. Hele buen kjøres med matehastigheten for skjæring, også den bratte første delen. For å gjøre buen langsommere stiller du inn **Entry feeds > Ramp / helix / arc feed**.

En rampe over en krum eller bueformet tilkjøring holder seg i det materialfrie området ved tilkjøringen når høydeforskjellen får plass der, og går på ringen bare når tilkjøringen er tom eller for kort. Buedelene av rampen skrives som skruelinjebuer med bearbeidingens toleranse, ikke som mange korte rette korder; rampevinkelen holdes på begge. Dette erstatter den tidligere rampen som fortsatte inn på veggen.

Med korrigering i styringen eller slitasjekorrigering (**In control (G41/G42)** eller **Wear (G41/G42)** under **Accuracy and output > Cutter compensation > Compensation**) avvises Ramp og Helix (skruelinje), både som innkjøring (**Entry > Type**) og som nivåovergang (**Linking > Level to level**), med en melding som navngir dem (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Fordi rampen går nedover langs tilkjøringen og ringen før G41/G42 kobles inn, gjelder ikke styringens register for fresradius eller slitasje for denne nedføringen, som dermed kan gi et snitt inn i den ferdige veggen. Bruk **Plunge** eller **Arc** som innkjøring og overgang, eller bytt til **In computer**-korrigering; ikke fjern korrigeringskontrollen for å få en bane.

**Styrings- og slitasjekorrigering på en åpen kontur.** **In control** og **Wear** virker også på en åpen kontur der materialsiden er kjent: en skissekjede satt til Left eller Right, en åpen begrensning med Inside- eller Outside-avgrensning, og et åpent kantstrekk valgt på en del med materiale ved siden av. En åpen senterlinje har ingen vegg å lage forskyvning mot og avvises fortsatt med en melding som navngir den: en skissekjede som ikke er satt til noen side, en åpen begrensning på senterlinjen sin (avgrensning On), eller et strekk uten delmateriale ved siden av. Velg **In computer** for disse. G41/G42 kobles inn på veien inn, og G40 opphever på veien ut, så til- og frakjøringene trenger plass: en Perpendicular- eller Linear-bevegelse for til- eller frakjøring som er minst like lang som verktøyradiusen, eller, med en Arc- eller Tangential-bevegelse, en forlengelse med **Before lead-in** og **After lead-out** (**Lead in / Lead out > Extensions**) på minst verktøyradiusen hver. En Linear til- eller frakjøring går forbi de åpne endene ute i luften, klar av materialet, slik at en smal, åpen not fortsatt kan ha innkjøring og utkjøring på parallelle spor. Holdetapper, hjørneavrundinger, **Overlap past the start**, forbindelser som holder verktøyet nede, innkjøringer av typen Ramp og Helix (skruelinje) og tiltede (3+2) oppspenninger avvises fortsatt med styrings- eller slitasjekorrigering. Det samme gjelder en trimming fra **Do not touch** og et innvendig hjørne eller en bue som er for trang for fresen i modus for korrigering i styringen.

<div class="guide-pair">

![2D-konturbane uten tilkjøring som dykker rett ned på hjørnet av arbeidsstykket](../../../images/guide/op-2d-lead-before.png) *Før: Lead satt til None dykker rett ned på konturen.*

![2D-konturbane med bueformet tilkjøring på seks millimeter som svinger tangentielt inn i veggen](../../../images/guide/op-2d-lead-after.png) *Etter: Bueformet tilkjøring går tangentielt inn fra fritt emne.*

</div>

**Vanlige avvisninger:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (boringen er smalere enn verktøyet – bytt Side til Outside eller velg et mindre verktøy); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (kan ikke ta snitt i spalten: den er smalere enn diameteren til verktøyet); "a Contour's open boundary must be an open chain" (den åpne begrensningen til en kontur må være en åpen kjede); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (korrigeringen kan ikke brukes på den valgte innkjøringen eller nivåovergangen).

2D Contour (kontur) tar imot flater og kanter for **Do not touch** (gruppen Geometry, **Boundaries**). Hele verktøyet holder seg klar av dem i snitt, til- og frakjøringer, forbindelser og dykk. Et snitt som ikke kan holde seg klar, avvises med en melding som navngir det.

**Finbearbeidingssekvens.** Med **Finish in this operation** slått på (gruppen Passes) kjører Contour (konturoperasjonen) en finbearbeidingssekvens på valgte lukkede ringer, på valgte åpne strekk og på kilder fra hele modellen og emnet. Grovbåndet skjærer ved arbeidsmonnet pluss **Finish allowance**. Finbearbeidingspasseringene rykker deretter inn mot veggen i like store deler til arbeidsmonnet gjenstår, og hver fjærpassering skjærer ved arbeidsmonnet. Bunnen blir stående med arbeidsmonnet i alle bånd. Grovbåndet skjærer med **Feed**; finbearbeidings- og fjærbåndene skjærer med **Finish feed**, eller med Feed når ingen egen verdi er satt, og matehastighetene for til- og frakjøring følger matehastigheten til båndet sitt. Hvert bånd planlegges på nytt med egne til- og frakjøringer og dybdenivåer, og verktøyet løftes til sikkerhetsplanet mellom båndene. Ett radialt bånd skjæres helt ferdig, med alle sine ringer, strekk og dybdenivåer, før neste bånd starter. Et bånd som ikke kan skjæres, gjør at operasjonen avvises med en melding som navngir båndet og avstanden fra veggen, for eksempel `rough band 1 of 2 at 6.0000 mm from the wall`.

Én valgliste kan inneholde lukkede ringer sammen med åpne strekk. Hvert radiale bånd skjærer da ringene først og strekkene etterpå, og verktøyet løftes til sikkerhetsplanet mellom de to. Holdetapper, elementer for **Do not touch**, styrings- eller slitasjekorrigering, en 3+2-tilt og en DXF-skissekilde avvises sammen med sekvensen, med en melding som navngir dem, og skjæres ikke som en enkelt passering.

**Startpunkt på et åpent strekk.** Et startpunkt som du velger på et åpent strekk på delen eller emnet, tas i den enden av strekket der snittet starter. Punktet er et punkt på strekket, ikke på verktøybanen. Et valg i den andre enden, langs strekket, eller på en start som to ender kan eie, avvises med en melding som navngir det, og avvisningen navngir enden du skal velge.

**Uleselige deler avvises.** En Contour (konturoperasjon) melder ikke lenger om et snitt, eller "the part is solid below it" (delen er massiv under det), når et dybdesnitt gjennom delen ikke kan leses. Baner fra hele modellen, fra del, fra unngåelse og fra valg avviser med en melding som navngir at snittet ikke kan leses (for eksempel et åpent eller ikke-manifold skall). Et ytre omriss som normaliseres til ingenting, tolkes ikke lenger som fritt for materiale. Reparer modellen eller importer den på nytt, og generer deretter igjen.

**Verktøy uten senterskjær.** Et verktøy uten senterskjær dykker ved en tilkjøring, eller fra nivå til nivå, bare der hele skiven går klar av det deklarerte emnet i oppspenningen. CamCraft beviser dette mot en konservativ overdekning av emnet, utvidet med emnets gitternettfeil (for en rund stang er den virkelige rundingen mellom kordene i gitternettet tatt med). Uten deklarert emne, eller der skiven overlapper overdekningen, avvises dykket med en melding som navngir det, og det samme gjelder et emne der nøyaktigheten til gitternettet er ukjent.

**Høyde for matestart.** Gruppen **Feed start** i fanen Lead in / Lead out, der et dykk går over fra hurtiggang til mating, leses bare av 2D Contour (kontur) og 2D Pocket (lomme). Alle andre operasjonstyper avviser en angitt høyde med en melding som navngir den (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** godtas fortsatt i alle typer. Et prosjekt som er lagret i en tidligere utgave med en angitt høyde i en annen type, åpnes med høyden lest som Auto og en merknad ved innlasting som navngir operasjonen.

## 2D Pocket (lomme)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Toppvisning av passeringer som tømmer innsiden av en lomme.](../../../operation-paths.svg#Pocket)

**Til:** tømming av innsiden av et lukket område ned til en bunn, med øyer stående igjen. **Detect pockets / slots** på Model-siden finner lommer og oppretter én per rad.

**Valg:** en bunnflate eller en lukket kantkjede; en åpen kjede avvises for en begrensning av typen include eller exclude.

På en DXF-profil velger du lukkede kjeder eller et lag i profilen. En kjede inne i en annen valgt kjede i samme profil er en øy. Kjeder fra forskjellige profiler danner aldri øyer i hverandre. En valgt sløyfe fra én profil som ligger rundt en øy fra en annen profil, tømmer også den øya. Åpne kjeder og delvis overlappende kjeder avvises med en melding som navngir dem, når du velger dem. En lomme på DXF-kjeder tar ingen tilt. Fjern tilten. Still inn høydene ut fra emnet, fordi en DXF-profil ikke har noen modellhøyder. 2D Adaptive og 2D Offset (forskyvning) tar de samme valgene.

| Fane | Innstilling | Standard |
|---|---|---|
| Passes (passeringer) | Strategi | Auto (Zigzag, Waterline, Offset rings (forskyvningsringer)); Auto velger Waterline for et rundt omriss, ellers Zigzag |
| Passes (passeringer) | Kuttbredde | 3 |
| Passes (passeringer) | Arbeidsmonn | 0 |
| Passes (passeringer) | Optimal belastning (% av D) | omtrent 14.6 (brukes av Offset rings (forskyvningsringer)) |
| Passes (passeringer) | Passeringen starter ved | Auto (Inside, Outside); brukes av Waterline og Offset rings (forskyvningsringer) |
| Heights (høyder) | Kuttdybde | 5 |
| Heights (høyder) | Emne igjen på bunnen | 0 |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøring | Helix (skruelinje), radius 1 (Plunge, Ramp, Arc) |

**Et steg som er for lite til å postprosesseres.** Avstanden mellom passeringene (kuttbredden, eller steget som **Optimal load** gir) må være minst 0.001 mm, det minste steget en postprosessert koordinat kan vise. Et mindre steg ville gitt bevegelser som avrundes til samme ord, så det avvises med en melding som navngir det, før noen geometri bygges ("stepover ... mm is below the 0.001 mm posting lattice", eller "optimal-load step ...").

**Ramp uten rampevinkel.** En innkjøring av typen **Ramp** uten innstilt rampevinkel går ned med 3 grader langs det første snittet, aldri brattere. Der den rampen ikke får plass, brukes en skruelinje i stedet, og merknaden til banen navngir den. Der heller ingen skruelinje får plass, avvises operasjonen med en melding som navngir årsaken ("entry refused: no ramp at the default ramp angle and no helix fits" (innkjøring avvist: ingen rampe med standard rampevinkel og ingen skruelinje får plass)); prøv en mindre skruelinjeradius eller en annen innkjøring. Innkjøringen dykker aldri ned i massivt emne i stedet for rampen.

![2D-lommeoperasjon valgt, med parameterpanelet Passes og en lommeverktøybane i flere nivåer i visningsvinduet](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![2D-sikksakkbane i lomme med bred kuttbredde på fire komma fem millimeter som gir grov avstand mellom passeringene](../../../images/guide/op-2d-stepover-before.png) *Før: større kuttbredde (4.5 mm) gir større avstand mellom passeringene.*

![2D-sikksakkbane i lomme med fin kuttbredde på en komma åtte millimeter som fyller bunnen med tette passeringer](../../../images/guide/op-2d-stepover-after.png) *Etter: mindre kuttbredde (1.8 mm) legger passeringene tett over hele bunnen.*

</div>

<div class="guide-pair">

![2D Waterline-bane i lomme med direkte vertikal innkjøring med dykk rett ned i bunnen av lommen](../../../images/guide/op-2d-entry-before.png) *Før: Plunge-innkjøring dykker rett ned langs Z.*

![2D Waterline-bane i lomme med innkjøring i skruelinje som ramper gradvis ned til hver dybde i lommen](../../../images/guide/op-2d-entry-after.png) *Etter: Helix-innkjøring (skruelinje) går i spiral ned langs den programmerte radiusen.*

</div>

**Pass starts at** (fanen Passes) angir hvor hvert nivå med ringer starter. Det er det samme alternativet som på 2D Offset (forskyvning):

- **Auto** skjærer ringene fra midten av området og utover. Når området har en øy, og ytterkanten ligger utenfor emnet hele veien rundt, starter Auto ved ytterkanten, slik **Outside** gjør. Da vil et gjennomgående snitt ikke frigjøre stripen av emnet mellom øya og emnekanten.
- **Outside** starter ved ytterkanten av området og arbeider seg innover. Med avgrensningen Outside er ytterkanten emnekanten.
- **Inside** starter ved veggen til øya eller delen og arbeider seg utover.

Bare ringstrategiene (Waterline, Offset rings) har en ringrekkefølge. Ved ringpasseringer rundt en del løfter en ringforbindelse som ikke kan bli liggende i dybden, til planet **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** løfter til sikkerhetshøyden, og **Retract plane** eller **Keep down** løfter til returplanet, og planet navngis i den samlede merknaden om løft. Velger du **Helix**, **Ramp** eller **Plunge** med **Inside** eller **Outside** på Waterline eller Offset rings, beholdes denne innkjøringen, og det gis én rådgivende advarsel (`entry_not_recommended`) som anbefaler **Arc**. Zigzag-rader og restbearbeiding beholder sin egen rekkefølge og sine tidligere forbindelser. Når du setter Inside eller Outside på dem, sier merknadene til banen at valget ikke brukes.

**Do not touch** gjelder også 2D Pocket, inkludert restbearbeiding. Under **Geometry > Boundary > Boundaries** velger du **Pick protected** og plukker modellflater eller kantkjeder. Velg **Done**, angi **Clearance**, og velg **Apply**. Sperresonen beskytter skjærene, skaftet og verktøyholderen i snitt, innkjøringer, forbindelser med verktøyet nede, forbindelser i hurtiggang og det siste løftet til sikkerhetshøyden. Sikkerhetsavstanden legger til ekstra avstand til **Stock to leave**. Et snitt uten trygg plass avvises med en melding som navngir det; kontroller det gjenstående emnet rundt beskyttede elementer. MCP-verktøyet `set_operation_do_not_touch` setter den samme beskyttelsen.

En planlagt hjørneavlastning som ingen passering kan nå, er ikke et fullført snitt. Merknadene til bearbeidingen angir hjørnet på begrensningen: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Hvert utelatte hjørne nevnes én gang, også når det gjelder flere nivåer. Materialet blir stående i det hjørnet. Kontroller banen og endre verktøyet, begrensningen eller valget av avlastning etter behov; generer på nytt og verifiser før postprosessering.

**Entry positions (pre-drilled)** (fanen Lead in / Lead out): bryterens hjelpetekst sier at verktøyet går rett ned i et forboret hull fra en tidligere borebearbeiding i denne oppspenningen når hullet gir verktøyet klaring ned til det nivået; andre nivåer beholder innkjøringsmetoden (Entry) over den.

**Advarsel om verktøypasning under redigering:** når verktøyet til en 2D Pocket ikke har noen posisjon inne i nøyaktig det området som Generate vil skjære i lommen (etter at verktøyradius og **Stock to leave** er trukket fra), advarer CamCraft allerede under redigeringen i stedet for å vente på at genereringen avvises. Det samme rådet vises på fanen **Geometry** for bearbeidingen i appen og som et `warning`-felt på øverste nivå i MCP-svarene fra `add_operation`, `edit_operation`, `set_tool` og `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Endringen gjennomføres likevel og kan fortsatt angres. Det gis ingen advarsel når verktøyet passer (for eksempel med inneslutningen **Outside**, som skjærer inn fra fritt rom), når restbearbeiding er på, eller når generatorområdet ikke kan bygges under redigeringen (for eksempel med en tiltet 3+2-ramme, et rotert WCS eller en skissekontur), slik at en gyldig lomme aldri får en advarsel på grunnlag av et grovt overslag.

**Vanlige avvisninger:** "pocket is narrower than the tool" (lommen er smalere enn verktøyet; for et bånd rundt en del med emnet som kilde navngir avvisningen emnebåndet, verktøydiameteren, arbeidsmonnet per vegg og, for et rektangulært bånd, den minste sidebredden, og foreslår et mindre verktøy, en bredere emnemargin eller en 2D Contour (kontur)); "stepover leaves bands the tool cannot reach" (kuttbredden etterlater bånd som verktøyet ikke kan nå); et utvalg som "projects to a line from above and bounds no area" (projiseres til en linje ovenfra og avgrenser ikke noe areal).

Lommeoperasjonen Pocket, 2D Adaptive og 2D Offset kan også bruke to åpne kanter på delen som veggene i et bånd. Emnets omriss lukker endene. Begge veggene må ligge plant i samme høyde og gå langs hverandre uten å krysse. **Extend past** forlenger de åpne endene av båndet langs veggene, uten å gjøre det bredere. Med null forlengelse stopper verktøysenteret én radius innenfor emnekanten; en forlengelse på minst én radius går klar av den kanten. Blandede åpne og lukkede utvalg, tvetydige bånd og verktøyinneslutningen On eller Outside avvises.

En U-formet blind not kan bruke bunnflaten eller alle de tre øvre kantene. De to sideveggene og den lukkede enden definerer noten; emnets omriss lukker den åpne munningen. **Extend past** åpner munningen forbi emnekanten. En manglende vegg, ulike vegghøyder eller en tvetydig munning avvises.

**Arc turns at corners and links** runder av hjørner i lommeoperasjonene. Den valgfrie **Arc radius** er lik verktøyradiusen når den ikke er angitt. En angitt radius må være minst 0.01 mm og ikke større enn verktøyradiusen. Merknadene til banen rapporterer materiale som blir stående i hjørnene på grunn av avrundingen. Virvelfresingsmetoden (Trochoidal) i Adaptive avviser dette valget, fordi sløyfene allerede gir buebevegelsen.

**Rest machining** under **Passes** lar et mindre verktøy skjære det som tidligere grovbearbeiding har etterlatt. Aktiver den, velg **Rest stock from > Previous operations**, og deretter **Apply**. CamCraft leser emnet som tidligere bearbeidinger i denne oppspenningen har etterlatt, i hver snittdybde; de innlagte dimensjonene for forrige verktøy skjules. **Rest allowance** utvider restområdet slik at det overlapper det tidligere snittet. Grovfres for eksempel en lomme med en 12 mm fres, og legg deretter en 6 mm Pocket etter den for å rydde de gjenværende hjørnene. Generer programmet i rekkefølge. Hvis tidligere bearbeidinger ikke har ryddet noe i disse dybdene, skjæres hele lommen; hvis ingenting gjenstår, melder genereringen "no rest material" (ikke noe restmateriale).

Restbearbeiding støtter Waterline, Offset rings og Zigzag; Auto bruker Waterline. Den gamle strategien Pocket Adaptive avvises. Manglende eller utdaterte tidligere verktøybaner avvises med en melding som navngir dem: "generate the program in order" (generer programmet i rekkefølge) eller "regenerate the program in order" (generer programmet på nytt i rekkefølge). En bearbeiding tidligere i programmet som er undertrykt og har et registrert snitt, gir også avvisning; opphev undertrykkingen eller velg **Entered tool**, som stoler på dimensjonene du skriver inn, i stedet for å lese tidligere snitt. Restbearbeiding fra tidligere bearbeidinger avvises på en tiltet lomme; fjern tiltingen eller bruk Entered tool. Forboret innkjøring og restbearbeiding kan ikke kombineres; slå av en av dem.

**Et hull gjennom bunnen er ikke en øy.** Et hull som åpner seg gjennom den valgte bunnen i en lomme, freses over og blir ikke stående igjen som en øy: en planforsenking over et gjennomgående hull lommefreses med et verktøy som passer i planforsenkingen, og en not med hull gjennom bunnen får ingen ribber stående på tvers. **Detect pockets / slots** (og MCP-verktøyet `detect_pockets`) teller bare de indre ringene med materiale som stikker opp over bunnen, som øyer, og lister de andre som `holes`.

**En åpen lomme skjæres forbi den åpne kanten.** En 2D Pocket på en valgt bunn går forbi hver åpne kant, der det ikke står noe materiale fra delen utenfor: verktøysenteret går forbi kanten med en halv verktøyradius, slik at fresen passerer den med halvannen radius og ikke etterlater noen hinne langs kanten eller materiale i hjørnene der en vegg møter den. **Stock to leave** gjelder bare veggene, ikke den åpne kanten. En lukket lomme er uendret, og det samme er et område som du har tegnet selv med **Boundaries**. Et åpent hakk som er litt bredere enn verktøyet, skjæres; et hakk som er smalere enn verktøyet, avvises med en melding som navngir det (det samme gjelder en åpen valgt bunn med et skarpt innvendig hjørne på under omtrent 84 grader). 3D Pocket følger samme regel på de valgte flatene.

<a id="pre-drilled-entry"></a>

### Forboret innkjøring

Med **Entry positions (pre-drilled)** slått på går lommeoperasjonene 2D Pocket, 2D Adaptive og 3D Pocket samt noteoperasjonen Slot rett ned i et hull som en Drill-bearbeiding foran dem i samme oppspenning har laget, som innkjøring. Alle andre typer avviser bryteren med en melding som navngir typen. Hullet brukes bare når det er påvist:

- det borede hullet er minst verktøydiameteren pluss 0.1 mm på hver side;
- emnet som programmet foran etterlater, er åpent under verktøyskiven, helt ned til nivået det kjøres inn på;
- kjeglen på borspissen teller bare der den er bredere enn skiven.

Et hull som ikke er påvist, tolkes aldri som tomrom. Der ingen hull er påvist (ingen Drill foran, et bor som er for smalt, et hull som stopper over nivået, et verktøy som ikke skjærer over senter, en 3+2-stilling), gjelder innkjøringsmetoden (Entry) som du har valgt, og en merknad på banen forklarer hvorfor.

- **2D Pocket:** det påviste hullet som snittet i lommen kan gå ut fra, brukes; hvert nivå går rett ned i det.
- **Slot:** forløpet langs noten deles i punktet nærmest hullet: halen skjæres forover, deretter skjæres hodet bakover etter en ny innkjøring ned i hullet. En not med rund bunn (en **Floor radius** over 0) leser ikke hullene ennå og sier fra om det med en melding som navngir dette.
- **2D Adaptive:** Spiral-planen vokser ut fra hullet, med verktøyskiven som sin boring, og hvert nivå går rett ned i det uten skruelinje og uten rampe. Dette krever et hull som er påvist åpent ned til siste snittnivå, et senter minst 0.05 mm innenfor området for fresesenteret, et verktøy som skjærer over senter, og **Pass starts at** satt til Auto. Restbearbeiding, virvelfresingsmetoden (Trochoidal) og **Do not touch**-elementer leser ikke hull ennå, og hver av dem sier fra om det i en merknad.
- **3D Pocket:** i lommefresing med den vanlige nivåstigen går hvert nivå rett ned i et hull som er åpent til nivåets plan, som har senteret innenfor nivåets område for fresesenteret, og der én korde innenfor det området går fra hullet til den planlagte banen uten å krysse en planlagt passering. **Pass starts at** Inside eller Outside, og nivåene som dekkes av en HSM-plan, beholder sin egen innkjøring.

**Et inntastet innkjøringspunkt (2D Pocket).** Et hull som ingen Drill har laget, kan angis for hånd, gjennom MCP `edit_operation` med `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` og `hole_exists`). Punktet godtas bare med det uttrykkelige valget `hole_exists: true`, som sier at hullet virkelig er der, og bare på en 2D Pocket med forboret innkjøring slått på. Uten det valget, på en annen type, eller med et tall som ikke kan brukes, avvises det med en melding som navngir det. Ved generering avvises punktet, med tallene oppgitt, når diameteren er mindre enn verktøydiameteren pluss 0.1 mm på hver side, når senteret ligger utenfor området som lommen freser, når `bottom_z` er over det dypeste snittet, når lommen er stilt i 3+2, eller når innstikkssøylen går inn i en sperresone for **Do not touch**. Et punkt som godkjennes, legges til hullene fra Drill-bearbeidingene foran; banen får én merknad som navngir punktet og sier at det hviler på ditt valg, fordi ingen bearbeiding påviser det. Redigering av punktet gjør banen utdatert.

## 2D Adaptive

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Sett ovenfra: sløyfeformede lommepasseringer med lite radialt inngrep.](../../../operation-paths.svg#Adaptive2D)

**Formål:** grovfresing av en lomme med konstant sidebelastning på verktøyet, slik at det kan gå dypere og raskere enn en fast kuttbredde tillater. Velg den framfor Pocket for harde materialer eller dyp grovfresing; det er maskineriet til Pocket, med avstanden bestemt av belastningen.

**Valg:** som i Pocket. På en DXF-profil gjelder valgene og avvisningene for 2D Pocket.

| Fane | Innstilling | Standard |
|---|---|---|
| Passes (passeringer) | Optimal belastning (% av D) | omtrent 14.6 |
| Passes (passeringer) | Arbeidsmonn | 0 |
| Heights (høyder) | Kuttdybde | 5 |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøring | Helix (skruelinje), radius 1 |

Adaptive og Offset rings fordeler passeringene etter **Optimal load** x verktøydiameteren, ikke etter en kuttbredde. Et MCP- eller skriptkall som angir en `stepover` for 2D Adaptive, eller for en 2D eller 3D Pocket med Adaptive eller Offset rings, avvises med en melding som navngir den: angi `optimal_load` (kuttbredde / verktøydiameter, høyst 0.5) og utelat `stepover`. En kuttbredde som et tidligere kall har lagret, avvises ikke.

En skruelinjeinnkjøring holdes så slak at den første runden etter den holder seg innenfor planleggerens belastningsgrense. En brattere stigning holdes på denne grensen, og verktøybanen sier fra om det ("adaptive: helix pitch held at ... mm"). Når grensen krever flere omdreininger enn en skruelinje kan postprosesseres med, avvises lommen med en melding som navngir den; bruk innkjøring med rampe eller innstikk, eller et dypere nivå.

Opprenskingspasseringene med virvelfresing i 2D og 3D Adaptive kontrolleres mot inngrepsgrensen. Hvis en opprenskingspassering tar mer enn grensen, går passeringen av seg selv ned i flere dybdetrinn, og verktøybanen viser en navngitt veiledende advarsel.

Med **Entry positions (pre-drilled)** slått på kan Spiral-planen starte i et påvist boret hull fra en tidligere Drill-bearbeiding i oppspenningen; se [Forboret innkjøring](#pre-drilled-entry).

**Method** velger Spiral eller Trochoidal. Trochoidal følger midtlinjene i lommen, inkludert parallelle grener rundt øyer, og renser deretter opp i hjørnene. Med **Method = Trochoidal** vises disse ekstra innstillingene:

| Fane | Innstilling | Standard |
|---|---|---|
| Passes (passeringer) | Maks. inngrep | 90 grader; steget framover minskes for å holde denne grensen |
| Passes (passeringer) | Sløyfebredde | All tilgjengelig plass; begrens eventuelt båndet som sløyfesentrene sveiper over |
| Passes (passeringer) | Retur | Auto: et mikroløft på 0.3 mm hvis sikkerhetshøyden tillater det, ellers Retract |
| Passes (passeringer) | Mikroløfthøyde | 0.3 mm når Microlift er valgt |
| Feeds (matehastigheter) | Returmating | Skjæremating; angi eventuelt en annen mating |

Maks. inngrep må være over 0 og høyst 180 grader. En angitt sløyfebredde må være positiv; den tilgjengelige kanalen begrenser den faktiske bredden. Et mikroløft som går over sikkerhetshøyden, avvises. Velg Retract når returen må gå høyere. Disse innstillingene gjelder ikke for Spiral.

**Pass starts at** (fanen Passes) bestemmer hvor hvert nivå starter. Det er det samme alternativet som i 2D Offset:

- **Auto** er planen for snittene som 2D Adaptive alltid har brukt.
- **Outside** starter ved ytterkanten av området og arbeider seg innover. Der området når forbi emnekanten med plass til en innkjøring i friluft, tar den adaptive planen snittene i båndet fra friluften og innover og ender på veggen til delen. Der det ikke gjør det (for eksempel en Outside-avgrensning som stopper der verktøyet berører emnet, eller en lukket lomme), tar Offset rings snittene i området fra ytterkanten og innover, og merknadene til bearbeidingen sier det.
- **Inside** starter midt i en lomme uten øyer og vokser utover til veggen (den adaptive planen). Et område med øyer eller en del i seg får snittene tatt med Offset rings fra veggen på øya eller delen og utover, og merknadene sier det.

Metoden Trochoidal har ingen ringrekkefølge: den avviser Inside og Outside.

**Do not touch** (fanen Geometry, **Boundaries**): som i 2D Offset, med begge metodene. 2D Adaptive planlegger ett område for alle nivåer, så sperresonen dekker hvert nivå fra bunnen og opp til sikkerhetshøyden. Ved siden av et beskyttet element som er lavere enn toppen av snittet, lar den mer av emnet stå igjen enn 2D Offset, som holder seg unna nivå for nivå.

**Vanlige avvisninger:** som i Pocket. Med **Method = Trochoidal**, en **Pass starts at** som er noe annet enn Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Sett ovenfra: konsentriske passeringer med forskyvning inne i en lomme.](../../../operation-paths.svg#Offset2D)

**Formål:** grovfresing av en lomme i konsentriske ringer fra begrensningen og innover med fast kuttbredde. Velg den framfor Adaptive når du vil ha et jevnt mønster med forskyvning i stedet for konstant belastning.

**Valg:** som i Pocket. **Innstillinger:** Kuttbredde 3, Kuttdybde 5, Arbeidsmonn 0, Innkjøring Helix (skruelinje), radius 1.

På en DXF-profil tar 2D Offset de samme valgene som 2D Pocket.

**Kjent problem i 0.26.0:** **Inside** og **Outside** i 2D Offset kan gi rampede lineære snitt og løft i stedet for de tiltenkte ringene i nivå. Inspiser disse banene før postprosessering; bruk **Auto** hvis dette påvirker jobben. Denne versjonsmerknaden gjelder til en build med rettelsene blir utgitt.

**Pass starts at** (fanen Passes) bestemmer hvor hvert nivå starter:

- **Auto** tar snittene i ringene til en lukket lomme fra midten av området og utover. Dette er rekkefølgen 2D Offset alltid har brukt. Rundt en del velger **Auto** Inside eller Outside (se nedenfor).
- **Outside** starter ved ytterkanten av området og arbeider seg innover. Hver ring ligger én kuttbredde lenger inn enn ringen før. Veggen på delen kommer sist. Med en Outside-avgrensning er ytterkanten emnekanten: hvert nivå starter utenfor emnet og ender på veggen til delen. Bruk det for å unngå noter i full bredde i emnet.
- **Inside** starter ved veggen på delen eller øya og arbeider seg utover. Hver ring følger veggene, og ytterkanten kommer sist.
- Der ringene med forskyvning fra to utbuktninger møtes, tar ringene ikke lenger et snitt i full bredde i møtepunktet.
- Noen snitt tar likevel hele verktøybredden. Verktøybanen viser da en **Pass start**-advarsel som navngir tilfellet:
  - **Outside** på en lukket lomme: den første ringen går langs veggen i lommen.
  - **Inside** på en Outside-avgrensning: den første ringen går langs veggen på delen.
  - **Inside** rundt en øy: den første ringen går langs veggen på øya.
  - Et sted som er smalere enn verktøyet pluss én kuttbredde, eller emne som startkanten ikke når.
- Materiale inne i et hull (boringen i en hul knast, emnet inne i en ringformet del) starter fra sin egen kant. Med **Inside** har det ikke noe hull å starte fra, så snittene tas fra midten og utover, slik **Auto** tar dem, og en merknad sier det.
- Hvis ringene fra startsiden ville latt materiale stå igjen, tas snittene i det området i **Auto**-rekkefølgen i stedet, og en **Pass start**-advarsel sier hvor stort område ringene ville ha latt stå igjen.

Der området går rundt en del (en Outside-avgrensning), tar Auto, Inside og Outside de samme snittene i ringene. Ringene er forskyvninger av delen, avkortet til området som verktøysenteret kan nå. Der ringene fra to sider av delen møtes, tar fyllringer med mindre steg snittene i båndet mellom dem. Valget endrer bare startsiden og ringrekkefølgen:

- **Inside** tar snittet langs veggen på delen først og arbeider seg utover.
- **Outside** tar snittene i de samme ringene i motsatt rekkefølge. Ytterkanten er først og veggen på delen sist. Ingen ring stopper på veggen på delen.
- **Auto** velger Outside når emnet er kjent og ytterkanten av området ligger i friluft hele veien rundt. I alle andre tilfeller velger den Inside.

Hvert snitt med full verktøybredde er navngitt på banen. Les disse merknadene før du postprosesserer.

**Start** og **Exit** (gruppen Entry and exit) bestemmer hvor hvert nivå kjører inn og ut. Klikk **Type X Y** og skriv inn modellens X og Y, eller klikk **Pick start** eller **Pick exit** og klikk deretter i visningsvinduet.

- Den første ringen på hvert nivå starter i punktet på ringen som er nærmest startpunktet. Et innstikk, en skruelinje eller en rampe går ned der. En Arc-innkjøring går ned i friluft utenfor emnet, og buen møter ringen der. **Pass starts at** velger hvilken ring som er først.
- Den siste ringen på hvert nivå fortsetter fram til punktet på ringen som er nærmest utkjøringspunktet, og verktøyet løftes der.
- Et punkt kan ligge opptil 1.5 verktøydiametre fra ringen sin. Et punkt som ligger lenger unna, eller en innkjøring som ikke får plass der, avvises med en melding som navngir det. Punktet blir ikke flyttet.
- En skråstilt (3+2) 2D Offset tar ikke imot disse punktene.

**Approach distance** (fanen **Lead in / Lead out**, gruppen **Approach**) gjelder når **Pass starts at** er **Inside** eller **Outside**. Det er avstanden utenfor emnekanten der verktøyet går ned til snittdybden, i luften utenfor materialet, før det kjører inn til det første snittet. Standardverdien er 2 mm, og null er tillatt. Raden er skjult for Auto. 2D Pocket og 2D Adaptive har den samme raden. En redigering er ett angresteg, og prosjektfilen beholder verdien. Agenter setter den som `links.approach.approach_distance` med `edit_operation` eller `add_operation`. En negativ verdi avvises med en melding som navngir den: "the approach distance outside the stock must be zero or a positive length in mm".

**Ringforbindelser i planet og navngitte løft:** for Waterline- og Offset rings-passeringer rundt en del (på 2D Offset, 2D Pocket og ringreserveløsningen i 2D Adaptive) med **Pass starts at** satt til **Inside**, **Outside** eller **Auto** blir ringene værende i dybden og forbindes i snittplanet. Med **Inside** og **Outside**, der emnekanten ligger nær en buet vegg på delen, leser CamCraft delveggen som én vegg (med en begrensningstoleranse på 10 um som dekker forskjeller fra utflating av buer på begge sider) i stedet for å skille ut ørsmå veggstrekninger; dette unngår at verktøyet løftes tvers over delen til ørsmå strekninger og dykker ned i materiale der. CamCraft påviser enten en rett korde i mating gjennom luft eller allerede bearbeidet materiale, eller en forflytning langs kanten av området innenfor **Max stay-down distance** som ikke skjærer med full verktøybredde. Verktøyet løftes bare når ingen forbindelse i planet kan påvises, i henhold til **Lead in / Lead out > Linking > Between passes**: det løftes til sikkerhetshøyden når **Between passes** er **Clearance plane**, eller til returplanet når **Between passes** er **Retract plane** eller **Keep down**. Løftene grupperes etter årsak og plan. Hver gruppe legger til én merknad som navngir planet (`the tool lifted to the clearance height` eller `the tool lifted to the retract plane`), antall løft, posisjonen til det første løftet og årsaken (forlater det frie området, treffer en Do not touch-fikstur, krysser et planlagt snitt, skjærer uskåret emne med full verktøybredde, overskrider den maksimale avstanden for å bli nede, eller ikke noe sertifisert område). Lukkede lommer, Zigzag-rader og Adaptive-spiraler beholder sine tidligere forbindelser.

**Bueinnkjøring i luften:** på ringpasseringer rundt en del med **Pass starts at** satt til **Inside** eller **Outside** (eller **Auto** når den er avklart) gir valget **Entry > Type = Arc** en **Arc**-innkjøring som dykker ned i luften utenfor emneboksen, i en avstand lik verktøyradiusen pluss **Approach distance**, mater ned til snittdybden og kjører i snittplanet inn på den første ringen med en tangentiell G17-bue. **Arc radius** er som standard lik verktøydiameteren (`Auto`), og **Arc sweep** er som standard 90 grader (`Auto`, opptil 90 grader); hvis den nominelle radiusen ikke får plass, prøver CamCraft opptil fire påfølgende halveringer og legger til en merknad når en mindre radius brukes. Den nominelle radiusen og disse fire mindre radiene gir høyst fem forsøk. Når ingen innkjøring i luften får plass med **Outside** og **Arc**, avviser genereringen med en melding som navngir årsaken (`entry refused: no air room for an Outside entry...`), i stedet for å gå over til en skruelinje eller rampe; når verktøyet etter et løft skal inn igjen der det er materiale, prøves først en tilføring gjennom luften, deretter dykking ned på bunnen som allerede er skåret i den dybden, og genereringen avviser med en melding som navngir årsaken hvis ingen av delene får plass. Luftrommet bestemmes av hele silhuetten til emnet sett langs verktøyet, så en tynn flens på et modellemne teller med: 2D Offset, og en 2D Adaptive som går over til ringene sine, går aldri ned gjennom den. Der ingen tilføring fra luften når delen forbi flensen, avvises nivået med en melding som navngir årsaken ("no air room for an Outside entry"). En ensidig flens som er bredere enn kroppen, avvises for **Outside**, og en 2D Offset på **Auto** nær en slik flens avviser også, uten å gå over til Inside. Med **Inside** og **Arc**, når ingen innkjøring i luften får plass, bruker CamCraft en navngitt Helix- eller Ramp-erstatning (veiledende advarsel `entry_stand_in`) eller avviser med en melding som navngir årsaken hvis ingen av dem får plass.

**Advarsel om erstatningsdykk:** på 2D Pocket og de andre plane nivåstigene, der den valgte innkjøringen (en skruelinje, rampe eller bue) ikke får plass på et nivå, erstattes den av et aksialt dykk med dykkmating. Operasjonen får da én veiledende advarsel (`stand_in_dive` over MCP) som teller nivåene og navngir den første bevegelsen; merknadene til verktøybanen navngir hvor hvert dykk går ned. Før var det bare merknadene som sa dette. Postprosesseringen holdes ikke tilbake, fordi snittet fortsatt er verifisert. Bruk en mindre skruelinjeradius, rampevinkel eller bueradius, eller et bredere område, slik at den valgte innkjøringen får plass, og et verktøy som kan dykkfrese hvis du beholder erstatningen.

**Automatisk bytte til Arc på 2D Offset:** når **Pass starts at** endres fra **Auto** til **Inside** eller **Outside** mens **Entry > Type** fortsatt står på standardverdien **Helix**, byttes **Entry** automatisk til **Arc** når du velger **Apply** eller **Generate** (ett angresteg gjenoppretter både **Auto** og **Helix**). Det samme byttet gjelder for MCP `add_operation` og `edit_operation` når `"entry"` er utelatt. CamCraft beholder innkjøringen du har valgt når `"entry"` er satt uttrykkelig i det samme MCP-kallet, når en snittoppskrift tas i bruk, når **Plunge** eller **Ramp** allerede var valgt, når du bytter tilbake til **Auto**, eller når du velger **Helix** på nytt etter å ha gått til **Inside** eller **Outside**.

**Uttrykkelig valgt Helix-, Ramp- eller Plunge-innkjøring:** alle de fire innkjøringstypene (**Plunge**, **Ramp**, **Helix** og **Arc**) kan fortsatt velges under **Lead in / Lead out > Entry > Type**. Når **Pass starts at** er **Inside** eller **Outside** og du beholder **Helix**, **Ramp** eller **Plunge**, kjører CamCraft den valgte innkjøringen slik den er valgt (det finnes ingen automatisk reserverampe for blindveier), viser anbefalingen om Arc rett under **Type** på siden **Lead in / Lead out** i **2D Offset**, og gir én veiledende advarsel som ikke blokkerer, ved genereringen (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Postprosesseringen holdes ikke tilbake på grunn av denne veiledende advarselen når snittet er verifisert.

**Do not touch** (fanen Geometry, **Boundaries**): velg flater eller kantkjeder som skal beskyttes mot alle snitt, dykk, ramper, skruelinjer, nedeholdte forflytninger og forbindelser i hurtiggang, for hele verktøyoppsettet (skjær, skaft og holder). **Clearance** angir ekstra 3D-sikkerhetsavstand i tillegg til **Stock to leave**. Beskyttede flater og kanter forblir uthevet i visningsvinduet så lenge operasjonen er valgt.

**Filendring som bryter kompatibiliteten:** beskyttede operasjoner krever prosjektformat versjon 73. En eldre versjon av programmet som bare støtter versjon 72 eller tidligere, avviser den nyere filen. Den kan ikke åpne filen og ignorere beskyttelsen. Eldre prosjekter lastes inn uten beskyttede utvalg. Behold en eldre kopi hvis du må gå tilbake til en eldre versjon av programmet.

**Vanlige avvisninger:** som for Pocket; valg av et element som allerede er i operasjonens bearbeidingsutvalg eller Include-begrensning; eller at det ikke blir igjen trygg plass til å skjære rundt et beskyttet element.

## Slot (not)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Sett ovenfra av rette passeringer mellom endepunktene til noten.](../../../operation-paths.svg#Slot)

**For:** en rett not med en gitt bredde mellom to punkter. Noten tastes inn eller fylles ut fra egnet valgt notgeometri; **Detect pockets / slots** kan opprette en langs senterlinjen til en gjenkjent not.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometry (geometri) | Notbredde | 4 |
| Geometry (geometri) | Forleng forbi A / Forleng forbi B | 0 / 0 |
| Geometry (geometri) | Bunnradius | 0 (flat bunn) |
| Passes (passeringer) | Kuttbredde / arbeidsmonn | 3 / 0 |
| Passes (passeringer) | Passeringen starter ved | Auto (fast) |
| Heights (høyder) | Kuttdybde | 5 |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøring | Plunge, skruelinjeradius 1 |

Operasjonen Slot (not) skjærer én sammenhengende passering i hver dybde. Den følger senterlinjen når snittbredden er lik verktøydiameteren. Et bredere snitt forbinder radene og avslutter med en runde langs veggene.

**Buet senterlinje fra en DXF-profil.** Velg én åpen kjede av linjer og tangentielle buer. Endene på noten hentes fra endene på kjeden, og den inntastede bredden gjelder. Slot (not) og Trochoidal slot (virvelfresing av not) følger kjeden, og bearbeidingsområdet er kanalen som bredden sveiper ut langs den. Disse avvises med en melding som navngir problemet: et skarpt hjørne i kjeden ("the picked centerline has a sharp corner"), en bue som er trangere enn halve notbredden ("the picked centerline bends at a radius of ..."), og en not som er smalere enn verktøyet. På en buet senterlinje er endeforlengelser, rund bunn, valg av start- eller utkjøringspunkt, forboret innkjøring og buevendinger ved radendene ikke tilgjengelig ennå. I en bøy kan Trochoidal slot avvise sløyfer som fyller hele kanalen ("the centre line turns too tightly for loops this wide"): angi en sløyfebredde som er litt mindre enn kanalen.

På **Passes** slår du på **Arc turns at row ends** for å avrunde hjørnene der radene i noten møtes. **Arc radius = tool radius** er den automatiske innstillingen. Fjern haken for å angi en **Arc radius**. En not med én rad har ingen vending å avrunde. På bredere noter må du lese merknadene til banen om materiale som blir stående igjen på grunn av avrundingen.

For Face (planfresing), 2D Contour (kontur) og Slot (not) er buevendinger slått av som standard. En uttrykkelig angitt radius må være minst 0.01 mm og høyst lik verktøyradiusen.

Feltene A og B ligger i sin egen seksjon **Manual** på fanen Geometry; Slot width (notbredden) og radene for forlengelse ligger utenfor den. Når fanen Geometry er åpen på operasjonen, ingenting er valgt og Properties er synlig, markerer visningsvinduet A og B med kryss og tegner linjen mellom dem. Merkene følger hver endring før du velger Apply. De er bare for visning; den bekreftede endringen er parameterendringen som kan angres.

**Kontroll av bredde og bearbeidingstillegg ved redigering:** når du endrer **Slot width**, **Stock to leave** eller **Floor radius** (bunnradius), kontrolleres det at verktøyet får plass idet du bekrefter endringen (i appen med **Apply** og gjennom MCP `edit_operation`), og dokumentet forblir uendret hvis verktøyet ikke får plass. Den tilgjengelige plassen er `width - 2 * stock_to_leave`; et snitt i full bredde langs senterlinjen, der verktøydiameteren er lik denne plassen, er tillatt, og ethvert bredere verktøy avvises med en melding som oppgir navnet (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, eller `no tool fits - make the stock to leave smaller` når `width - 2 * stock_to_leave <= 0`). Redigering av andre felt, som matehastigheter eller høyder, på en eksisterende smal not går fortsatt gjennom, slik at eldre operasjoner kan redigeres.

**Vanlige avvisninger:** "slot is narrower than the tool" (noten er smalere enn verktøyet); "slot width must be positive" (notbredden må være positiv); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (verktøyets og notens bredde oppgis: velg et verktøy med den oppgitte bredden eller mindre).

**Floor radius** (bunnradius) gir en not med rund bunn (et radiusspor), som freses med en kuleendefres. Null gir flat bunn. Bottom Z er det laveste punktet på den runde bunnen: kulespissen når dit på senterlinjen, og kulesenteret ligger én kuleradius over. En bunnradius lik kuleradiusen gir én passering langs senterlinjen i hver dybde. En større bunnradius gir rader med en innbyrdes avstand som ikke er større enn **Stepover**. Én rad ligger alltid på senterlinjen, og radene på de to sidene speiler hverandre om den. Hver rad freses til dybden der kulen berører bunnen, og mellom hver rad løftes verktøyet til sikkerhetshøyden. En mindre kuttbredde gir lavere rygger på bunnen. **Stock to leave** blir stående på veggene og på den runde bunnen, målt vinkelrett på bunnen.

I de to endene går hver rad i full dybde fram til den runde endeveggen. Det runde tverrsnittet fortsetter derfor helt til endeveggen: enden av bunnen er ikke en rotert (kuleformet) form. Bruk en 3D-operasjon hvis delen trenger en kuleformet ende.

Følgende avvises, og meldingen oppgir det ved navn: en kuleendefres på flat bunn (hjørnene ved bunnen blir ikke frest), en flat endefres eller en endefres med hjørneradius (bull-nose) på rund bunn, en bunnradius mindre enn kuleradiusen, en bunnradius mindre enn halve notbredden, og en not som er for grunn for den runde bunnen.

Med **Entry positions (pre-drilled)** slått på stikker en Slot-not ned i et hull som en Drill-operasjon tidligere i samme oppspenning beviselig har åpnet; ellers gjelder innkjøringsmetoden du ba om, og en merknad forklarer hvorfor. Se [Forboret innkjøring](#pre-drilled-entry).

**Extend past A** og **Extend past B** lar passeringen gå forbi hver ende, i notens lengderetning. Verdiene må være endelige og ikke negative. Forlengelsene går fortsatt gjennom kontrollene mot delen. En forlengelse inn i materiale som skal bli stående, blokkerer postprosesseringen.

## Trochoidal slot (virvelfresing av not)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Toppvisning av overlappende sløyfer som beveger seg framover langs en not.](../../../operation-paths.svg#TrochoidalSlot)

**Bruksområde:** en not som er bredere enn verktøyet, og som freses ut med små sløyfepasseringer som holder verktøyets inngrep lavt. Velg den framfor Slot i harde materialer, eller når et notsnitt i full bredde ville overbelaste verktøyet.

**Geometri:** skrives inn på samme måte som for en not i Slot.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | A / B | (-20, 0) / (20, 0) |
| Geometry (geometri) | Notbredde | 16 |
| Geometry (geometri) | Sløyfebredde | All tilgjengelig plass (bredden minus verktøyet) |
| Heights (høyder) | Kuttdybde | 5 |
| Passes (passeringer) | Steg framover | 1 |
| Passes (passeringer) | Maks. inngrep | 90 deg |
| Passes (passeringer) | Retur | Microlift, høyde 0.3 (eller Retract-retur) |
| Passes (passeringer) | Glattingsradius | 1 |
| Passes (passeringer) | Passeringen starter ved | Auto (fast) |
| Feeds (matehastigheter) | Returmating | 2 x skjærematingen |

I hver dybde åpner verktøyet en boring for innkjøring og freser overlappende sløyfer langs noten. En Microlift-retur går tilbake langs buen den nettopp har frest, i en litt høyere Z. Snittet rykker fram i denne rekkefølgen, slik at hver sløyfe starter fra materiale som det foregående snittet har fjernet.

**Lengste steg framover.** Mellom to sløyfer blir det stående en liten spiss på veggen, og avstanden fra innkjøringsboringen til den første sløyfen er enda større: i en bred kanal er den større enn én verktøyradius. Operasjonen avviser et steg framover der spissene er høyere enn 6.7 % av verktøydiameteren (0.67 mm for et 10 mm verktøy), og oppgir det lengste steget som går. Et steg på én verktøyradius går i en smal kanal; en bred kanal trenger et kortere steg, og i en svært bred kanal går ikke noe steg framover - avvisningen nevner et større verktøy, eller en Pocket eller en Adaptive. Standardgrensen for inngrep på 90 grader korter ned et lengre steg. En merknad nevner spissen når en finbearbeiding av konturen lønner seg.

**Vanlige avvisninger:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanalen er for smal til at verktøyet kan gå i sløyfer i den – fres den som en vanlig not med Slot); "a loop width of ... leaves the channel" (sløyfebredden går utenfor kanalen); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (steget framover etterlater bånd som verktøyet ikke når; i en svært bred kanal går ikke noe steg framover – et større verktøy, eller en Pocket eller en Adaptive, freser den); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (mikroløftet ville gitt en retur med matehastighet over sikkerhetsplanet – bruk Retract-retur for å løfte høyere).

<a id="slot-undercut"></a>

## Slot Undercut (undersnitt i not)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Snittvisning av fresen som går ned utenfor veggen, mates sidelengs inn under taket og ut igjen.](../../../operation-paths.svg#SlotUndercut)

**Bruksområde:** den delen av en not som er bredere nede enn i åpningen: en T-not, et kilespor, en svalehale, et rundt undersnittspor. Fresehodet er bredere enn halsen, så fresen kan ikke gå ned i noten ovenfra. Den går ned utenfor veggen, mates sidelengs inn i noten i dybden, tar alle passeringene der, mates ut igjen samme vei og løftes først deretter.

**Verktøy:** en T-notfres, kilesporfres, svalehalefres eller lollipop-fres. I verktøybiblioteket er diameteren hodets diameter, skjærelengden er hodets høyde, og skaftdiameteren og skaftlengden er halsens. Spissvinkelen til en svalehalefres er vinkelen mellom bunnflaten og sideflaten (60 for en svalehalefres på 60 grader). Skjærelengden til en lollipop-fres går til der halsen går ut fra kulen.

**Geometri:** skrives inn. A og B er endene på notens senterlinje. Bulge 0 gir en rett not; enhver annen verdi gjør senterlinjen til en bue fra A til B (tangens til en fjerdedel av buevinkelen, positiv mot klokken).

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | A / B | (-20, 0) / (20, 0) |
| Geometry (geometri) | Bulge (krumning) | 0 (rett) |
| Geometry (geometri) | Undersnittbredde | 20 |
| Geometry (geometri) | Tilløp ved innkjøring | 15 |
| Geometry (geometri) | Notbredde for halsen | 0 (ingenting over halsen) |
| Heights (høyder) | Bottom Z | bunnen i undersnittet (fresens spiss) |
| Passes (passeringer) | Kuttbredde | 3 |

Undersnittbredden måles på det bredeste punktet på fresen: ytterkanten på en T-notfres eller kilesporfres, spisshjørnet på en svalehalefres, ekvator på en lollipop-fres. Den første passeringen går på senterlinjen. Hvert par passeringer etter den gjør undersnittet bredere med kuttbredden.

**Største kuttbredde.** Slot Undercut avviser en kuttbredde som etterlater en stripe mellom to passeringer. En T-notfres eller kilesporfres dekker den flate delen ved bunnen sin: hodediameteren minus to hjørneradier, så en 10 mm fres med 1 mm hjørneradius tar høyst 8 mm. En svalehalefres dekker den smale enden av hodet: en 20 mm svalehalefres på 60 grader med et 5 mm høyt hode tar høyst 14.226 mm. En lollipop-fres tar høyst kulediameteren sin; kulen etterlater rygger på bunnen, og en merknad nevner dem når de er høye. En not som er for smal til at det blir en stripe, tar enhver kuttbredde.

Tilløpet ved innkjøring er avstanden fra A, bakover langs notens linje, til punktet der fresen går ned og kommer opp. Legg dette punktet utenfor emnet, eller i en lomme som en tidligere operasjon har frest.

Fres noten for halsen først, med en Slot-operasjon, og oppgi bredden på den som notbredde for halsen. En svalehale eller et kilespor som er åpent oppover, trenger ingen not for halsen.

**Kontroller som stopper postprosesseringen:** en Z-bevegelse mens det står materiale i eller over fresehodet ("moves the undercut cutter in Z with material in or over its head" – undersnittfresen flyttes i Z med materiale i eller over hodet); halsen eller holderen i materiale over hodet ("shank/ holder ... collides with the uncut stock" – skaftet eller holderen kolliderer med emnet som ikke er frest), noe en manglende eller for smal not for halsen fører til; hodet eller halsen inne i delen.

**Vanlige avvisninger:** "entry slot ... mm is too narrow for the ... mm cutter neck" (noten for innkjøring er for smal for fresehalsen); "undercut width ... mm is narrower than the ... mm cutter head" (undersnittbredden er smalere enn fresehodet); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (kuttbredden etterlater bånd som verktøyet ikke når); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Slot Undercut freser med en T-notfres, kilesporfres, svalehalefres eller lollipop-fres).

**Simulering:** emnevisningen fjerner den virkelige formen på hodet og halsen, så undersnittet vises under taket sitt. Programkontrollen som kjøres før en postprosessering, leser emnet ovenfra og lar emnet i et undersnitt stå slik det var; kontrollene ovenfor vurderer undersnittet i stedet.

## Trace

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Toppvisning av en senterlinjebane som følger en valgt kjede.](../../../operation-paths.svg#Trace)

**Bruksområde:** å føre verktøyets senter nøyaktig langs valgte kanter i en bestemt dybde: spor, risselinjer, fresing langs en kjede. Ingen verktøyforskyvning brukes, så en hvilken som helst fres eller et konisk verktøy kan brukes.

**Valg:** kantkjeder, åpne eller lukkede. **Innstillinger:** Top Z, Bottom Z og kuttdybde 5 på Heights, matehastigheter på Feeds. Den har ingen fane Passes. **Vanlig avvisning:** "empty trace region" (tomt område for Trace) når ingenting brukbart er valgt.

For å merke et emne uten en 3D-del plasserer du en skisse på emnet og velger profilen, enkeltkjeder eller et lag. Trace og Engrave følger åpne og lukkede kjeder og beholder sirkelbuer. Verktøyet løftes mellom atskilte strøk. Verifiseringen kontrollerer merkingen mot emnet og kan blokkere postprosesseringen hvis snittet er utrygt.

**Do not touch** under **Geometry > Boundary > Boundaries** beskytter modellflater eller kantkjeder. Velg **Pick protected**, fullfør valget og trykk på **Apply**. Trace deler opp skjærebanene rundt beskyttede elementer og kontrollerer innkjøringer, løft og forbindelser i hurtiggang mot hele verktøyoppstillingen. **Clearance** legger til ekstra sikkerhetsavstand; et helt blokkert snitt avvises med en melding som oppgir navnet. Avvisningen nevner alle beskyttede elementer som verktøyet treffer, ikke bare det første, slik at du kan rette alle i én omgang. Ikke legg det samme elementet i både utvalget for bearbeiding og det beskyttede utvalget.

Trace har et **Start point** og et **Exit point**, som tastes inn i modellens X og Y (de samme radene som i 2D Contour (kontur)) eller settes via MCP `edit_operation`. Sløyfen nærmest startpunktet følges først, fra stedet der punktet møter den; sløyfen nærmest utkjøringspunktet følges sist, og banen stopper der utkjøringspunktet møter den. Et valg flytter bare startpunktene til lukkede sløyfer og rekkefølgen på sløyfene, så snittet er det samme som uten valg. Et valg avvises, med en melding som navngir det, når det er utenfor rekkevidde (mer enn 1.5 verktøydiametre fra en sløyfe), når det har samme avstand til to steder, når én lukket sløyfe ikke kan ha både start og utkjøring, og på en vippet Trace eller en som er valgt fra en skisse.

## Engrave

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Sett ovenfra: en graveringsbane som følger senterlinjen til merkingen.](../../../operation-paths.svg#Engrave)

**Til:** samme kjøring langs senterlinjen som Trace, med eget navn for gravering av tekst og merking med et V-skjær. Velg Engrave når jobben er merking, og Trace når det er et funksjonelt spor; banen er den samme.

**Valg og innstillinger:** som for Trace.

**Do not touch** under **Geometry > Boundary > Boundaries** gjelder også for Engrave. Velg beskyttede modellflater eller kantkjeder, og still inn **Clearance** som for Trace. Banen lar det være opphold rundt dem og holder skjærene, skaftet og verktøyholderen klar av dem, også ved innkjøringer, løft og forbindelser i hurtiggang. Et snitt uten trygg plass avvises. Velg **Apply** for å bekrefte valgene.

Engrave har **Start point** og **Exit point** fra Trace, med samme rekkevidde på 1.5 verktøydiametre og de samme avvisningene: sløyfen nærmest startpunktet skjæres først, fra stedet der punktet møter den, og sløyfen nærmest utkjøringspunktet skjæres sist. Et valg sammen med **Do not touch**-elementer, på en Engrave av skissestreker eller på en vippet (3+2) Engrave avvises, med en melding som navngir det, og blir ikke bare oversett. Uten et valg er banen uendret.

<a id="typed-text"></a>

### Inntastet tekst

Hvis du vil gravere et delenummer eller en etikett, taster du det inn på Engrave-siden. Velg **New text…** i **Source**-listen. Et skjema åpnes under Source-raden: teksten, versalhøyden, bokstavavstanden, X og Y på emnet og vinkelen. **Pick on stock** fyller ut X og Y fra et punkt på toppen av emnet. **Engrave this text** plasserer teksten som en profil på toppen av emnet og gjør den til Source for denne operasjonen, i ett angretrinn.

Skjemaet avviser de samme inndataene som Stock-siden, og navngir hver enkelt: en tom tekst, et tegn uten glyf (også små bokstaver), en høyde eller avstand utenfor grensene, eller manglende emne. En avvist tekst blir stående i skjemaet, slik at du kan rette den.

Med en inntastet tekst som Source endrer **Update text** denne profilen i ett angretrinn. Et nytt sted flytter profilen; ny tekst, høyde eller avstand lager profilen på nytt under samme navn. Profilen er en vanlig emneprofil: den står oppført under **Stock → Profiles**, og en annen operasjon kan også bruke den. En oppdatering endrer den for alle operasjoner som bruker den, og de må genereres på nytt. **Close text** lukker skjemaet; **Edit text** åpner det igjen. Skjemaet kjenner verdiene til en tekst som er laget i denne økten; etter at et prosjekt er åpnet på nytt, velger du **New text…** for å lage en ny.

## V-Carve

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Sett ovenfra: spissen på V-skjæret følger midtlinjen til en valgt omrissfigur.](../../../operation-paths.svg#VCarve)

**Til:** utskjæring av bokstaver, logoer og andre lukkede former med konusen på et V-skjær. Spissen følger midtlinjen til hvert valgte omriss og går så dypt som formen er bred på det stedet, slik at konusen berører de to veggene samtidig. Velg den fremfor Engrave når formen har bredde, og ikke bare er en strek.

Midtlinjen er **medialaksen**: sentrene til sirkler som får plass inne i omrisset og berører veggene. Deres lokale radius og den inkluderte vinkelen på V-skjæret bestemmer spissdybden under Top Z. For eksempel trenger et 90-graders V-skjær i en rett, 2 mm bred strek omtrent 1 mm dybde (banen holder en liten margin til veggen); en smalere strek stiger mot overflaten. **Bottom Z** under **Heights** begrenser denne dybden. Hvis Bottom Z bare er 0.5 mm under Top Z, får denne streken en bunn som ikke er ryddet, med mindre **Flat clearing** under **Passes** er slått på. Velg lukkede omriss og et V-skjær; avvisningene for verktøy og manglende høyde nedenfor angir hva som må rettes.

**Verktøy:** en fasfres (V-skjær). Spissvinkelen bestemmer konusen, og skjærlengden må dekke det dypeste snittet.

**Valg:** lukkede omriss. V-skjæret tar snitt innenfor dem.

Med en hel modell som kilde skjærer V-fresen innenfor omrisset som modellen har ved Top Z. Bruk en modell av bare bokstavene til dette, der hvert hull i en bokstav (som i en O) er åpent ned til bunnen av modellen. En del som har bokstavene gravert i seg, eller som har en lavere plan flate ved siden av omrisset, avvises: graveringen ville skåret i den ferdige toppflaten. Velg kantene på graveringen i stedet.

Med emnet som kilde skjærer V-fresen innenfor omrisset av emnet. Et emne som inneholder en slik del, avvises også når graveringen går så dypt at den når delen. Det samme gjelder en del med en skrå eller en rund flate over Bottom. Meldingen navngir delen. Vil du bare gravere i emnet over delen, setter du Bottom over delen.

Et valg på emnet, for eksempel toppflaten på det, følger samme regel når det valgte området dekker toppflaten på en slik del, også for en valgt del ved siden av emnet. Kantene på graveringen, og grunnflaten rundt opphøyde bokstaver, graveres. Sett Bottom til bunnen av graveringen, eller til grunnflaten: en dypere Bottom avvises. V-fresen må også kunne følge veggene i graveringen. Når en vegg er flatere enn flanken på V-fresen, eller når en bratt flate står i den valgte forsenkningen, avvises V-Carve, og meldingen oppgir dybden på snittet. En V-fres med større vinkel kan følge en flatere vegg. Der to vegger møtes i et hjørne på delen som peker inn i graveringen, må de være brattere enn flanken. Sett Top til høyden på delen ved siden av det valgte omrisset: når delen er høyere enn Top der, skjærer flanken på V-fresen i den, og V-Carve avvises.

Gitternettet til modellen, eller til en del i emnet, må vise hvilken side av det som er utsiden. En kropp med fasetter som har omløpsretning begge veier, eller med et åpent skall, avvises, fordi en gravering i den kan bli oversett. En glipe i gitternettet som er bredere enn 0.005 mm, gir et åpent skall. En modell med et lukket hulrom over Bottom avvises også. Reparer gitternettet eller eksporter modellen på nytt, eller velg kantene på graveringen. Det samme gjelder et valg på emnet som dekker toppflaten på en slik del.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Top Z | modelltoppen (startdybden) |
| Heights (høyder) | Bottom Z | 2 under Top Z (største dybde for spissen) |
| Heights (høyder) | Kuttdybde | 5 |
| Passes (passeringer) | Rydding av flat bunn | av |
| Passes (passeringer) | Sidesteg i bunnen | 0.25 (vises bare når rydding av flat bunn er på) |

Der formen er bredere enn konusen ved største dybde, stopper spissen ved Bottom Z. Rydding av flat bunn tar da snitt som gjør denne bunnen flat, med sidesteget for bunnen; når den er av, beholder de brede stedene materialet som konusen ikke når.

**Største kuttbredde på bunnen.** Flat rydding avviser en kuttbredde på bunnen som kan etterlate en ribbe med full dybde. Grensen er halve bredden som konusen skjærer ved maksimal dybde: en 90 grader V-fres som går 2 mm dypt, tar høyst 1.990 mm. Den skarpe spissen etterlater små rygger ved hver kuttbredde; en merknad nevner dem når de er høye.

**Vanlige avvisninger:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)"; "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve"; "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)"; "V-Carve needs Top of Part Z: set the height"; "this model has a flat floor ... mm under Top beside that outline"; "this model closes a hole of that outline under Top"; "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" eller "that is wound inside-out" (også et lukket hulrom over Bottom of Part Z: sett Bottom over det); "the picked recess has a steep finished face that the V-bit cannot follow"; "this part stands over Top of Part Z beside the picked area".

<a id="2d-chamfer"></a>

## 2D Chamfer (fas)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Snittvisning av konusen på fasverktøyet som ligger langs fasflaten.](../../../operation-paths.svg#Chamfer2D)

**Til:** å bryte en toppkant med en fasfres i én passering: konusen på verktøyet ligger mot fasflaten. Velg den fremfor Deburr (avgrading) for en fas med angitt bredde på 2D-kanter.

**Valg:** kantene eller flatene der toppkanten skal få fasen. Krever et konisk verktøy (fasverktøy) med en konus som passer til vinkelen.

En 2D Chamfer (fas) uten vipping på lukkede sløyfer med null spissforskyvning har et **Start point** og et **Exit point**, på operasjonssiden og via MCP. Hver sløyfe skjæres fortsatt i et fullt omløp i sin egen retning, med innkjøring og utkjøring ved den valgte sømmen. Når de to valgene havner på forskjellige sløyfer, skjæres startsløyfen først og utkjøringssløyfen sist. To atskilte plasseringer på én sløyfe, åpne eller blandede forløp, skisse som inndata, et vippet verktøy og en spissforskyvning avvises, med en melding som navngir det.

I en oppspenning uten vipping med emne kan en plassert DXF-profil eller valgte lukkede skissekjeder styre operasjonen uten en delmodell. **Auto** leser nestingen i hver profil: ytre sløyfer er kanter på tapper, og hull er boringskanter. **Inside** og **Outside** bruker den angitte materialsiden. Hver valgte kjede må være lukket og beholde et område som ikke er tomt, på rutenettet på 0.000001 mm. En kjede som er åpen eller klapper sammen på rutenettet, fører til at hele utvalget avvises, med en melding som navngir den; den forsvinner ikke stille ved siden av en annen kjede.

En skisse gir ingen tillatelse til å ta snitt i en del som skal beholdes. De eksisterende kontrollene av konus, rekkevidde, spissforskyvning, sikkerhetsavstand og postprosessering gjelder. Sirkulære skissekjeder bruker toleransebegrenset buetilpasning i XY og kan gi G2/G3 ved postprosessering; rette sider forblir lineære. Før noen bane genereres, kontrolleres hvert valgte par ved alle spissforskyvninger og materialsider. Sammenfallende kjeder, samplede grenser i konflikt og kjeder inne i hverandre som deler en kant, avvises, og begge navnene oppgis. Å velge en annen side går ikke utenom kontrollen.

Kontrollen bruker de samplede omrissene som er avrundet til rutenettet, ikke eksakte forhold mellom de opprinnelige kurvene. En sammenhengende grense som et sted ligger strengt utenfor et annet område, og et annet sted ligger lenger inne i det enn parmarginen, avvises, selv om den boolske oppryddingen mister det tynne avklippede området. De eksisterende kontrollene av hvor dypt områdene overlapper hverandre, og av inntrengning innover gjelder også. Ugyldig kontrollert rutenettaritmetikk, eller overflyt i den, avvises med en melding som navngir det.

Parmarginen legger sammen de faktiske kordefeilene til begge kjedene, aritmetiske tillegg for plassering og 0.000016 mm for rutenetteffekter. Den ønskede kordefeilen er 0.0001 til 0.0005 mm, men taket på 1,024 (tusen og tjuefire) trinn kan gjøre den faktiske feilen for en stor bue større. Ved toleranse 0.01 har like R4-sirkler en margin på omtrent 0.001012884 mm; like R200-sirkler omtrent 0.001898476 mm. Noen kryssinger som er mindre enn marginen, godtas fortsatt; ikke alle overlapp blir funnet.

Berøring og streng nesting godtas ikke i alle tilfeller. Særlig gjelder:

- R4-sirkler som overlapper med 0.0001 mm, kan få atskilte samplinger og bli postprosessert.
- En form tegnet inne i en annen, som berører den eller har et svært lite mellomrom, kan bli avvist når sampling av en hvilken som helst støttet kurvetype til rette segmenter får omrissene til å krysse hverandre før avrundingen til rutenettet. Ved toleranse 0.01 mm har R4 i `(0,0)` og R2 i `(1.19994,1.59992)` et tegnet mellomrom på 0.0001 mm, men likevel krysser de samplede omrissene hverandre og avvises. Det loves ikke noe største mellomrom, og det garanteres ikke at alle større mellomrom fungerer; store kurver ved taket på 1,024 (tusen og tjuefire) trinn kan ha større samplingsfeil.
- Svært små reelle berøringer mellom rette kanter kan bli avrundet til sammenfallende grenser på rutenettet og avvises.
- En form med rette sider, **slik den er tegnet**, kan berøre en annen fra innsiden eller ha et positivt gap som er mindre enn rutenettet, og deretter bli avrundet slik at den havner delvis utenfor. Hvis den samme sammenhengende konturen rekker lenger inn enn marginen, avvises den. Et lite tegnet gap kan gå tapt; det oppgis ingen eksakt verdi for det største tapte gapet og ingen garanti for hver berøring eller nøstede form. Dette gjelder avrundingen til rutenettet, atskilt fra samplingen av kurver. Berøringer som bare er på utsiden, og en samplet form som blir værende innenfor etter avrunding, får ingen ny avvisning på grunn av denne avrundingsgrensen.

Testtilfellene for rutenettet med rett vegg, med skrå kant som holder seg innenfor, med atskilte former og med nøstede former kan genereres og postprosesseres. Testtilfellene med bue og skrå vegg kan også postprosesseres med standard sammenføyningstoleranse og med 0.00001 mm. Et testtilfelle med en sirkel som berører innvendig i en akseretning, kan genereres, men det eksisterende funnet "cross in XY at shared depth" blokkerer postprosesseringen. En innvendig skråkant utenfor rutenettet og en innvendig sirkelberøring i en retning som ikke samples, avvises. Dette er bestemte testtilfeller, ikke et løfte om hver tegning med den samme brede beskrivelsen. Kontroller den navngitte avvisningen og den genererte bevegelsen; generering alene garanterer ikke at du får lov til å postprosessere.

Når spissforskyvningen ikke er null, avvises også en forskjøvet føringsbane som overlapper en valgt nabobane, med navnet på kjeden; den eksisterende kontrollen av sikkerhetsavstand blir ikke slakkere på grunn av samplingsmarginen. Den eksisterende testen av forskyvningsbåndet har også en rutenettgrense: en overlapping eller et gap mellom bånd som er mindre enn rutenettet, kan forsvinne i avrundingen. For vegger ved X=0 og X=2 og minste kjegleradius 1.0000002 mm ligger en ideell båndoverlapping på 0.0000004 mm under dette rutenettet. Den nye utvalgskontrollen endrer ikke denne eksisterende grensen. La **Boundary**-innstillingene stå på standardverdiene: kjeglen til en fas ligger på den valgte veggen, så føringsbanen kan ikke forskyves eller klippes. Denne eksisterende avvisningen gjelder både modellkilder og skissekilder; velg andre kjeder i stedet.

Gjennom MCP angir du profilen som kilde for `add_operation`, eller bruker `list_features` og `set_operation_geometry` til å velge kjede-ID-ene eller lag-ID-ene. Side og retning er fortsatt parametere for operasjonen. Generer og verifiser før du postprosesserer. Lagring og gjenåpning bevarer de valgte kjedene og banen. Det nye leddet i stempelet, som bare gjelder Chamfer fra skisse, gjør baner lagret av tidligere PR-bygg utdaterte, slik at en gammel overlappende bane ikke kan postprosesseres bare fordi inndataene er uendret. Regenerer den med de nye utvalgskontrollene. Sketch Chamfer lager også et fingeravtrykk av den eksakte primitivgeometrien til hver brukte tegning, én gang. Å erstatte en tegning med en annen under samme navn kan ikke lenger la den gamle banen forbli gjeldende bare fordi kjede-ID-ene er uendret. Redigering av en hvilken som helst annen del av den samme tegningen kan også gjøre operasjonen utdatert; regenerer den. Kjede-ID-ene som brukes til valg, holder seg stabile. Stemplene til Model Chamfer, Deburr og andre operasjoner er uendret.

Hvis du vil fase bare en del av kantsløyfen på en solid modell, velger du én eller flere åpne kjeder. Valg som henger sammen, gir én kjøring. Atskilte kjeder får atskilte kjøringer. Fresen går inn i og ut av hver kjøring på den frie siden, der det ikke er materiale. Hver kjøring trenger en modellvegg på fasdybden. Når **Top of Part Z** ligger over den valgte kanten og det ikke finnes noen vegg på fasdybden under den, leser kjøringen i stedet veggen rett under den valgte kanten, og kjeglen arbeider fra kantens egen høyde. En kjøring som ikke har vegg på noen av stedene, avvises: "the selected open chamfer edge has no model wall at the programmed chamfer depth". La **Boundary**-innstillingene som former områder, være av for åpne kjeder.

**Do not touch** på Geometry-fanen beskytter modellflater eller kantkjeder mot en 2D Chamfer. Velg **Pick protected**, plukk elementene og trykk **Apply**. **Clearance** legger til ekstra sikkerhetsavstand. De andre innstillingene for Boundary gjelder fortsatt ikke. Kjeglens føringsbane er den valgte kanten, så den blir ikke flyttet eller trimmet rundt et element. Hvert snitt, hvert innstikk og hver forbindelse kontrolleres mot hele verktøyet: kjeglen, skjærene over den, skaftet og holderen. Kjeglen leses som en kjegle, ikke som sylinderen rundt den. Forbindelser i hurtiggang går over et beskyttet element i en oppreist oppspenning. En føringsbane som likevel kommer nærmere enn sikkerhetsavstanden, avvises med navn (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`), og ingenting postprosesseres. Velg åpne kjeder for å fase bare kantene som går klar. En flate på selve den fasede kanten kan ikke beskyttes: kjeglen skjærer i den, og avvisningen navngir den.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Fasbredde | 0.8 |
| Geometry (geometri) | Fasvinkel | 45° |
| Geometry (geometri) | Side | Auto |
| Geometry (geometri) | Toleranse | 0.01 |

Bunnen stilles ikke inn: den følger av bredden og vinkelen. Den har ingen Passes-fane.

**Vanlige avvisninger:** "2D Chamfer rides its face on a cone - it needs a chamfer mill"; "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees"; "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at".

På en lukket passering fra en modellkilde skriver 2D Chamfer buer med sirkulærinterpolasjon (G2/G3) der tilpasningen holder seg innenfor toleransen.

## Circular

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Sett ovenfra: konsentriske passeringer som rydder en sirkulær lomme.](../../../operation-paths.svg#Circular)

**Til:** en rund lomme med gitt senter og radius, skåret i ringer, med flat bunn eller hvelvet bunn (**Vault - dome floor**). Velg den framfor Pocket når sirkelen er en dimensjon, ikke en modellflate.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Senter X / Senter Y | 0 / 0 |
| Geometry (geometri) | Radius | 25 |
| Geometry (geometri) | Vault - hvelvet bunn | av |
| Passes (passeringer) | Kuttbredde / arbeidsmonn | 3 / 0 |
| Heights (høyder) | Kuttdybde | 5 |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøring | Plunge, skruelinjeradius 1 |

En flat Circular skjærer alle ringene på ett nivå i én sammenhengende gjennomgang i dybden, med én innkjøring for hvert nivå, på den første ringen i rekkefølgen **Pass starts at**. Forbindelsen fra en ring til den neste er en radial mating i snittplanet, bekreftet fri av ringregelen, så verktøyet går ikke opp og inn igjen ved hver ring. En forbindelse som ikke kan bekreftes, løftes i stedet, og en merknad på banen angir årsaken. Ringradiene og buene i hver ring endres ikke.

En flat Circular tar et startpunkt og et utkjøringspunkt (Geometry-fanen, eller et klikk i visningsvinduet). Hvert punkt leses som en stråle fra midten av sirkelen; bare X og Y teller. Den første ringen i rekkefølgen **Pass starts at** starter på startstrålen, og hver neste ring starter på den motsatte strålen. På det siste nivået skjærer den siste ringen en hel omdreining og fortsetter deretter, i snittretningen, til utkjøringsstrålen. Et punkt i midten, utenfor sirkelen, eller på en Circular med Vault, eller på en skråstilt Circular, avvises med navn. Uten noe punkt satt endres ikke banen.

Med en **Perpendicular** utkjøring forlater den siste ringen på hvert nivå veggen med skjærende matehastighet, rett mot midten av sirkelen, før verktøyet løftes. En ring som er for liten for utkjøringen, har ikke plass til å gå ut sidelengs: der mater verktøyet rett opp ut av sitt eget snitt, og banen sier fra om det. Uten noen utkjøring satt endres ikke banen.

En løftet forbindelse går ned igjen med den Ramp eller Helix som du valgte. Der det ikke er mulig, går verktøyet rett ned med innstikk i stedet. Hvis innstikket går inn i en søyle som ingen tidligere snitt har ryddet, varsler banen med `EntryStandIn` (teller hvert slikt innstikk), og merknaden sier "plunged into material at the plunge feed" (innstikk i materiale med innstikksmating). Varselet er veiledende: postprosesseringen holdes ikke tilbake. Et verktøy som ikke skjærer over senter, får aldri dette innstikket; de løftede forbindelsene går ned igjen i en skruelinje. Et senter som ligger en brøkdel av en mikrometer utenfor mikrometerrutenettet, forbinder ringene sine i planet som alle andre.

En **Vault**-bunn beholder rekkefølgen ring for ring: hver ring har sin egen dybdestige, og Circular går loddrett opp til sikkerhetsplanet **Clearance** som er satt på **Heights**, krysser der og går inn i den neste ringen. For eksempel, med Top Z 0 og Clearance Z 10 mm, krysser forflytningen mellom Vault-ringene ved Z 10 selv når ringene skjærer under Z 0. En "clearance plane below the first cut level" (sikkerhetsplan under første snittnivå) avvises; øk Clearance før du genererer.

**Vanlige avvisninger:** "circle radius must be positive"; "stepover must stay within the cutter radius - the last ring could leave an uncut core".

## Thread (gjenge)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Visning av den skruelinjeformede verktøybevegelsen rundt en innvendig gjenge.](../../../operation-paths.svg#Thread)

**Til:** fresing av en innvendig gjenge med en skruelinjeformet gjengefres. Velg den framfor en gjengesyklus med gjengetapp for store gjenger, harde materialer eller en maskin uten spindel for stiv gjenging. Stigningen kommer fra verktøyet.

**Valg:** hull, funnet med **Detect holes**. Verktøy: en gjengefres (et verktøy av typen gjengetapp som har stigningen).

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Bottom Z | hvert hulls egen bunn (overstyring er valgfri) |
| Passes (passeringer) | Radial tilførsel per passering | 0.1 |
| Feeds (matehastigheter) | Medfresing | på (en høyregjenge) |

**En gjenge under en planforsenking** skjæres fra bunnen av planforsenkingen og nedover, i den smalere boringen under den. Tre tilfeller avvises med navn, med hullets X Y: en boring som ikke går ubrutt ned til gjengens bunn ("thread milling cuts only a bore it can see"); en gjenge som rekker inn i trinnet, der den smale boringen er mindre enn én stigning dyp over gjengens bunn; og et trinn som står innenfor gjengens ytterdiameter, der tennene på gjengefresen ville skjære i det.

**Et gjennomgående hull** gjenges helt til utløpet. Fresen går forbi utløpet med **Break-through** (fanen Heights). Standardverdien er én stigning, eller en fjerdedel av den aksiale fremføringen på én omdreining for en gjenge med mer enn 4 innganger, fordi innkjøringsbuen stiger en fjerdedel av denne fremføringen før gjengen begynner. Hvis du angir en break-through som er kortere enn høyden buen stiger, har operasjonen en merknad som sier hvor mye av hullet ved utløpet som ikke får gjenge. Fresen trenger så mye ledig plass under delen.

**Vanlige avvisninger:** "thread milling needs at least one hole" (fresing av gjenger krever minst ett hull); "a thread mill needs a positive pitch to time its helix against" (en gjengefres krever en positiv stigning å tilpasse skruelinjen etter); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (tilførselen må ligge mellom null og gjengedybden som denne stigningen gir); "the thread at (...) reaches into the step ..." (gjengen strekker seg inn i trinnet); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (trinnet over gjengen står innenfor gjengens ytre diameter).

## Drill (boring)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Sidevisning av et aksialt boreslag og retur.](../../../operation-paths.svg#Drill)

**Til:** boring, senterboring, gjengetapping og syklusutboring med faste sykluser. **Detect holes** fyller hullisten fra modellen; en ny Drill (boring) starter tom og nekter å generere før den har hull.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | R-plan (matingen starter her) (`top_z` i MCP) | modellens topp + 2 mm |
| Heights (høyder) | Bottom Z | hvert hulls egen bunn; **Override the hole floors** for å angi en |
| Passes (passeringer) | Syklus | Auto: verktøyet avgjør (en gjengetapp gjengetapper, en borestang utfører utboring, et bor velger etter dybden i materiale i forhold til diameteren sin); eller Spot (senterboring), Drill (boring), Peck (trinnvis boring), Tap (rigid) (stiv gjengetapping), Bore (utboring), Back bore (bakutboring), Tap (floating holder) (gjengetapping med flytende verktøyholder), Ream (brotsjing), Fine bore (finutboring), Deep peck (full retract) (dyp trinnvis boring med full retur), Tap (rigid, chip break) (stiv gjengetapping med sponbryting) |
| Passes (passeringer) | Dybde per trinn | Auto (etter syklusen) |
| Passes (passeringer) | Forsinkelse ved bunnen | 0 s |

Verktøy: bor, gjengetapp eller borestang.

I MCP (`add_operation`, `edit_operation` og `list_operation_types`) er `top_z` R-planet til boresyklusene: høyden der hurtiggangen stopper og matingen starter, ikke hullåpningen. En ny Drill (boring) setter som standard `top_z` til 2 mm over modellens topp, slik at verktøyet kommer inn klar av flaten og en gjengetapp får innløp. Hvis du setter R-planet på toppen av et hull, genererer og postprosesserer CamCraft fortsatt operasjonen, og legger til en merknad (`R plane on hole top:`) som varsler at det ikke er noen tilkjøringsavstand eller noe innløp for gjengetappen.

Auto måler dybden til hvert hull fra hullåpningen, ikke fra R-planet. Luften mellom R-planet og hullet telles ikke med. Et bor bruker syklusen Drill (boring, `G81`) ned til én diameter i materiale, Peck med sponbryting (trinnvis boring, `G73`) til fire diametere, og trinnvis boring med full retur (`G83`) utover det. Velg **Deep peck (full retract)** for å få `G83` på et hvilket som helst hull, for eksempel i et seigt materiale der sponet pakker seg.

Velg **Tap (rigid, chip break)** (`chip_break_tap` i MCP) for en gjengetapp som må bryte sponet i et dypt hull eller i et materiale som gir lange spon. Gjengetappen tar et snitt på én **Peck depth**, trekkes tilbake ut av gjengen og skjærer videre. Dette er trygt bare på en styring som holder spindelen og matingen synkronisert mens gjengetappen trekkes tilbake. Derfor velges den aldri automatisk, og den krever en inntastet dybde per trinn: Auto avvises, og meldingen nevner det ved navn. Bare Fanuc-postprosessoren skriver den, som `Q` på `G84` etter `M29 S`, og bare når alternativet **Rigid tap M29 before G84** er på. Alle andre postprosessorer avviser operasjonen, nevner den ved navn og skriver ingen fil. Styringen avgjør hvor langt hver tilbaketrekking går (en kort avstand eller til R-planet; Fanuc-parameter 5200 bit 5). Verktøybanen og simuleringen viser hver tilbaketrekking til R-planet, som er den lengste av de to.

Drill (boring) avviser en ikke-endelig hopphøyde, bunn, trinndybde eller beregnet bunn, og nevner den ved navn, før den planlegger trinnene. En Cross Drill (tverrboring) kontrollerer også hver hurtiggang som går over i mating, mot emneradiusen, og avviser en hurtiggang som krysser spindelen eller plasserer boreggen innenfor emneradiusen.

Tverrhull er arbeid for drevne verktøy: de krever en dreiebenk eller en dreiefresemaskin med revolver. På en fresemaskin eller en plasma-, vannskjærings-, laser-, trådgnist- eller senkgnistmaskin avviser **Generate** en Cross Drill (tverrboring) og nevner den ved navn ("cross holes are live-tooling work - the mounted machine is a ... with no turret"). **Detect holes** på en fresemaskin hopper over et radialt hull og sier hvor det er og hva du skal gjøre: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (det radiale hullet ble hoppet over: maskinen er en fresemaskin uten revolver – bor det i en oppspenning som vender mot det).

En tverrboring kan bruke en modell med redusert nøyaktighet når gitternettfeilen etterlater en positiv verifikasjonstoleranse. CamCraft øker den påkrevde avstanden, innkjøringen, rekkevidden og sikkerhetsavstanden for holderen for å ta hensyn til denne feilen. Programmet skjerper også kontrollene av delen og av de radiale hurtiggangene. Hvis feilen bruker opp hele toleransen, importerer du modellen på nytt med et høyere trinnbudsjett.

**Bore**-syklusen (en utvidet utboring: mating inn, deretter hurtiggang ut) krever spindelstopp før returen. Heidenhain, TinyG og Carvera kan ikke gjøre det, så de avviser den, med eller uten forsinkelse: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". Vanlig boring er fortsatt tilgjengelig i disse postprosessorene. Velg en annen postprosessor eller en annen syklus.

Hulldeteksjonen holder koaksiale hull i separate plater atskilt. To boringer som ligger på linje på hver sin side av et lukket hulrom (en vegg som er bredere enn veggene på hver side av den, slik at intet rett verktøy når den fra noen av endene), er to hull, hvert av dem blindt ved hulrommet, og ikke ett gjennomgående trinnhull tvers gjennom luften.

I Drill (boring), Bore (utboring) og Thread (gjenge) har hver gruppe for startpunkt og utkjøringspunkt en **Pick**-knapp: et klikk på et hull skriver inn senteret til det hullet. Et klikk som ikke treffer et hull, skriver ingenting, og statuslinjen sier fra om det. En Drill som gjengetapper (**Tap (rigid)**, **Tap (floating holder)**, eller Auto med en gjengetapp) avviser et hull som ingenting har boret. CamCraft leser råemnet innenfor gjengens kjernesirkel fra toppen og ned til gjengetappens laveste punkt, og emnet som de tidligere operasjonene i oppspenningen etterlater der råemnet er i veien. Et hull som fortsatt er lukket, avvises og nevnes ved navn, med posisjonen, høyden som står i veien, og kjernediameteren som skal bores: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap". Når det ikke er tatt noe snitt på forhånd, eller et program foran ikke kan leses, regnes hullet som ikke åpent. En oppspenning uten emne regnes aldri som luft, så bare programmet foran kan åpne hullet der. Hvis du flytter Drill til etter gjengetappingen, merkes gjengetappingen som utdatert.

Drill (boring), Bore (utboring) og Thread (gjenge) melder ikke lenger om overskjæring ved hver bevegelse når et blindhull har en tynn bunn som ligger over en lavere åpning og verktøyet får plass i hullet. Den tynne bunnen viser ikke lenger åpningen under som en vegg i hullet. En vegg som står i hullet, for eksempel den flate siden i en D-boring, eller et modellhull som er trangere enn det oppgitte, holder fortsatt tilbake postprosesseringen.

**Vanlige avvisninger:** "no holes to drill"; "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model"; "tap leaves no thread core" (gjengetappen etterlater ingen gjengekjerne); en gjengetapping i et hull som ikke er boret.

## Bore (utboring)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Visning av sirkulærinterpolasjon inne i et hull.](../../../operation-paths.svg#Bore)

**Til:** utfresing og finbearbeiding av et hull med en endefres som er mindre enn hullet. **Rings**-strategien tar snitt i vide hull i konsentriske ringer, nivå for nivå: på hvert nivå dykker verktøyet ned i sentrum, radiale sveip åpner hvert ringbånd, og den siste ringen finbearbeider veggen. **Helical**-strategien tar snittet i en planforsenking eller et hull på opptil to ganger verktøydiameteren uten å stikke rett ned (se nedenfor). Velg Bore (utboring) framfor en utboringssyklus i Drill (boring) når du ikke har en borestang i riktig størrelse.

**Valg:** hull, funnet med **Detect holes**.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Kuttdybde (skruelinjens stigning for Helical) | 5 |
| Heights (høyder) | Bottom Z | hvert hulls egen bunn |
| Passes (passeringer) | Strategi | Rings (nivå for nivå) |
| Passes (passeringer) | Fjærpassering (bare Helical) | av |
| Passes (passeringer) | Passeringen starter ved (bare Rings) | Auto |
| Passes (passeringer) | Arbeidsmonn | 0 |
| Passes (passeringer) | Toleranse | 0.01 |

**Pass starts at** angir rekkefølgen på ringene på hvert nivå. **Auto** tar snittene fra sentrum og utover og slutter på veggen. Et hull har ingen innervegg, så **Inside** gir samme rekkefølge. **Outside** tar snittet i veggringen først og arbeider seg deretter inn mot sentrum. Hvert nivå starter fortsatt med dykket i sentrum.

**Vanlige avvisninger:** "boring needs at least one hole" (utboring krever minst ett hull); "clearance plane below a hole entry" (sikkerhetsplanet ligger under en hullinnkjøring).

For et blindhull beregnes ringavstanden ut fra verktøyets rekkevidde ved bunnen, slik at en fres med hjørneradius ikke etterlater en rygg inne på bunnen. Små hull beholder én enkelt ring når bunnbåndene dens møtes. En plan som krever mer enn 4,096 (fire tusen og nittiseks) ringer, avvises før generering; kontroller størrelsene på hullet og verktøyet.

Siden for Bore (utboring) har en **Entry**-gruppe (innkjøring): rett nedstikk (standard), **Ramp** eller **Helix** (skruelinje). Vinklene for tilkjøringsrampen og skruelinjen begrenser hver nedføring. En innkjøring med rampe eller skruelinje virker ned til et hull som er 0.025 mm videre enn verktøyet. En Arc-innkjøring avvises og nevnes ved navn.

En **Ramp**-innkjøring i Bore (utboring) går i sikksakk langs det første radiale sveipet. En innkjøringsvinkel som ikke er angitt, betyr 3 grader. En separat forbindelsesvinkel gjør den ikke brattere. Hvis sveipet er for kort, opplyser banen om at den i stedet bruker et rett nedstikk med nedstikksmatingen; returnedføringen til en ring nevnes også i merknadene for innkjøringen.

### Helical-strategien

Sett **Strategy** til **Helical** på fanen Passes. For hvert hull beveger verktøyet seg over hullet i sikkerhetshøyden og går ned til dykkehøyden over materialet. Deretter tar det ett sammenhengende snitt i en skruelinje, med fresens skjærekant på den ferdige veggen, derfra til bunnen av hullet. På bunnen kjører det én hel flat sirkel for å fjerne trinnet etter rampen. Så beveger det seg bort fra veggen til senteret og går i retur. **Spring pass** legger til en ny sirkel på bunnen uten ekstra dybde. I et gjennomgående hull fortsetter skruelinjen forbi bunnen med gjennomslagslengden.

Fanen Heights kaller kuttdybden **Helix pitch**: fallet for hver omdreining av skruelinjen. **Climb milling** på fanen Feeds bestemmer retningen (medfresing går mot urviseren, G3). Skruelinjen bruker rampematingen fra fanen Lead-in når du har satt en, ellers skjærematingen. Når grensen **Engagement** på fanen Lead-in er på, skaleres matingen i skruelinjen og matingen i den første sirkelen på bunnen til grensen, og merknadene til banen sier det. Fjærpasseringen beholder skjærematingen. Forbindelsene mellom nivåer på fanen Lead-in gjelder ikke, fordi skruelinjen ikke har nivåer.

Én skruelinje rydder bunnen bare når den indre skjærekanten på fresen når senteret. Med en flat endefres er det største hullet to ganger verktøydiameteren (pluss to ganger arbeidsmonnet): en Ø6 endefres tar snitt i hull opp til Ø12. **Detect holes** hopper over et større hull og oppgir navnet på det. Bruk strategien Rings eller et større verktøy for det hullet.

En fres som ikke er senterskjærende, har en kjerne ved sin akse som ikke skjærer (en firedel av diameteren, samme regel som for et dykk). Skruelinjen tar snitt ved hullets akse bare når veggsirkelen holder seg minst så langt fra den, så det minste hullet for en slik fres er diameteren pluss halve diameteren (pluss to ganger arbeidsmonnet): Ø9 med en Ø6 endefres. Et senterskjærende verktøy har ingen slik grense.

**Pass starts at** gjelder ikke strategien Helical, fordi én skruelinje per hull ikke har noen ringrekkefølge. La den stå på **Auto**.

Eksempel: en M6 planforsenking, Ø11 x 7 dyp, med en Ø6 flat endefres og en stigning på skruelinjen på 1 mm. Verktøyet starter skruelinjen 2 mm over materialet (standard dykkehøyde) og gjør ni omdreininger ned til bunnen. Deretter tar det et snitt i én sirkel på bunnen.

**Helical refusals:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (hullet er for stort for én skruelinje, og det blir stående en kjerne på bunnen); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (skruelinjen er for bratt, reduser kuttdybden, altså stigningen; verdien er rundet ned, så du kan skrive den inn slik den vises). En skruelinje som er brattere enn 15 grader, er nær et dykk. Det forekommer i et hull som bare er litt større enn verktøyet. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (hullet er for lite for en skruelinje med en fres som ikke er senterskjærende); "Pass starts at ... is not available with the Helical strategy".

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
