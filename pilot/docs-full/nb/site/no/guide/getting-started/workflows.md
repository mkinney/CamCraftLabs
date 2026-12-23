+++
title = "Vanlige arbeidsflyter"
description = "Oppskrifter for ulike oppgaver, fra planfresing av en blokk til ny postprosessering for en annen maskin."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Korte fremgangsmåter, én per oppgave. De er ikke et oppslagsverk: hver av dem lenker til siden som forklarer skjermbildet i dybden. Alle oppskriftene avsluttes på samme måte: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** og deretter {{ <icon name="act-post" /> }} **Post**, som avviser hvis noe er utrygt, og da oppgir navnet på det det gjelder (se [Lese en avvisning](@/guide/reference/refusals.md)). En vellykket postprosessering er ingen garanti; les programmet og tørrkjør det ([Postprosessering](@/guide/check-and-post/posting.md)).

Oppskriftene bruker én eksempeldel: `testdata/models/Milling-test.step` i kodelageret, en liten STEP-modell. Alle dine egne STEP-deler virker på samme måte.

Alle oppskriftene starter på samme måte: {{ <icon name="folder-open" /> }} **Model** for å importere delen, {{ <icon name="tree-stock" /> }} **Stock** for å beskrive blokken, {{ <icon name="tree-wcs" /> }} **Origin** for å plassere nullpunktsforflytningen og {{ <icon name="tools" /> }} **Tools** > **New tool…** for å lage skjæreverktøyene ([Første kjøring](@/guide/getting-started/first-run.md)).

## Planfresing av toppen av emnet

1. Velg Box på siden **Stock**, og bruk **Fit to Models** slik at blokken dekker delen. Fit to Models tar først i bruk emnets akse, form, plassering og dreining som du har lagt inn som utkast på siden, så du trenger ikke å klikke Apply først. Hver flate på boksen har sitt eget tillegg: gi toppen det ekstra materialet du vil fjerne ved planfresing.
2. Lag en flatfres eller en fres for planfresing under **Tools** > **New tool…**, større enn passeringsbredden du vil ha.
3. Legg til **Face** i fanen **2D**. Den tar snitt fra toppen av emnet ned til toppen av delen, i trinn på 0.5 mm. Vil du endre dette, bruker du **Cut Z** og, under **Levels**, **Stepdown** på **Heights**. På **Passes** stiller du inn **Stepover (Y spacing)**.
4. Klikk **Generate** og deretter **Simulate**: verktøyet må fjerne materialet over hele toppen av emnet. **Deviate** viser eventuelt materiale som står igjen.

Mer: [Operasjoner](@/guide/operations/_index.md).

## Rettvinkle en blokk i to oppspenninger

1. Sett opp den første siden som ovenfor: **Face**, deretter **Contour** rundt utsiden, og la det materialet du vil spare til den siste passeringen, stå igjen.
2. Setup > **Setups** > **New setup**, med **Carry stock and WCS over** avkrysset. Den nye oppspenningen starter fra en kopi av emnet og nullpunktsforflytningen til den første.
3. Plasser emnet og nullpunktsforflytningen på nytt slik at de beskriver den snudde blokken (siden Settings for oppspenningen har innrettingen, inkludert vendinger som **Flip over X**).
4. På siden Settings for den nye oppspenningen setter du emnekilden til det den første oppspenningen etterlater, slik at verifiseringen ser den planfreste og profilerte blokken.
5. Legg til **Face** ned til endelig tykkelse. **Generate**, **Simulate**.
6. **Post** skriver programmet for hver oppspenning. CamCraft avviser et overført emne som det ikke kan verifisere, for eksempel mellom oppspenninger på forskjellige maskiner.

Mer: [Oppspenninger](@/guide/set-up/setups.md).

## Lomme og kontur på en 2D-del

1. Importer STEP-modellen og angi emnet som ovenfor.
2. Legg til **Pocket** i fanen **2D**. På **Geometry** velger du bunnflaten i lommen eller sløyfen rundt den i visningsområdet (et klikk velger hele flaten).
3. På **Heights** setter du **Bottom Z** til bunnen av lommen, og du stiller inn **Stepdown** under **Levels**. På **Passes** stiller du inn **Stepover** og **Stock to leave** slik at grovfresingen etterlater materiale til en finpassering.
4. Klikk **Generate**. Legg til en ny **Pocket** eller en **Contour** på den samme geometrien med **Stock to leave** lik null for finpasseringen, og **Contour** rundt utsiden på samme måte. For finbearbeiding av veggen med ett verktøy kan du også slå på **Finish in this operation** i **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** og **Spring passes**) i stedet for å legge til en operasjon nummer to; behold separate operasjoner for grovbearbeiding og finbearbeiding når du trenger et annet verktøy, en annen innkjøringsstrategi eller en separat finpassering med **Pocket**.
5. **Simulate** og **Deviate**; knappene **Frame gouge** og **Frame rest** flytter visningen til de verste stedene.

## Bore og gjenge et hullmønster

1. Legg til **Drill** i fanen **Drill**. Klikk **Detect holes** for å finne hullene i modellen, eller velg hullene selv: klikk **Pick holes** i fanen Geometry, klikk deretter på veggen eller den runde kanten til et hull i visningen for å legge det til, og klikk på et hull som allerede står i listen, for å ta det ut. Hvert valg er ett angretrinn. Klikkene virker i standard valgmodus Models, og det andre klikket i et dobbeltklikk tar ikke hullet ut igjen. Klikk **Stop picking holes** når du er ferdig. Bore og Thread har den samme knappen; over MCP gjør `add_picked_hole` og `remove_picked_hole` det samme.
2. Velg syklusen (**Cycle**): sentrerboring, boring, trinnvis boring, dyphullsboring eller gjenging. For trinnvis boring stiller du inn **Peck depth**.
3. Legg til én operasjon per verktøy: først et NC-senterbor, deretter boret og så en gjengetapp (eller en **Thread**-operasjon i fanen **2D** for å gjengefrese).
4. **Generate** for hver operasjon, **Simulate** og **Post**. Stiv gjenging krever en maskin som oppgir at den støtter det; en maskin uten slik støtte avvises, og meldingen nevner maskinen ved navn.

## Avfasing og avgrading av kanter

1. Legg til **Chamfer** i fanen **2D** for kanter du velger, eller **Deburr** i fanen **3D** for å bryte alle kanter.
2. Bruk et fasverktøy eller en liten kulefres; angi størrelsen under **Tools**.
3. **Generate**, og deretter **Deviate** for å kontrollere kantbruddet mot modellen.

## Grovbearbeid og finbearbeid en overflate i 3D

1. Legg til **Adaptive** i fanen **2D** eller en 3D-strategi for grovbearbeiding under **3D Pocket**, med **Stock to leave** i **Passes** til finkuttet.
2. Legg til **3D Finish** og velg en strategi (parallel, scallop, waterline, pencil og andre). Bruk en kulefres.
3. For restbearbeiding bruker du innstillingen **Rest roughing** i grovoperasjonen, slik at den bearbeider det den forrige operasjonen lot stå igjen.
4. **Generate** for hver operasjon, **Simulate**, **Deviate**: se etter overskjæring først og gjenstående materiale deretter.

## Drei en enkel del på en dreiebenk

1. Klikk på knappen for maskinmodus ved siden av båndfanene og velg **Turning**. Båndet inneholder nå fanen **Turn**.
2. Angi emnet som en sylinder, og sett nullpunktsforflytningen ved chucken eller på endeflaten.
3. Legg til **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** og **Part**, i den rekkefølgen, hver med sitt eget verktøy.
4. **Generate** for hver operasjon i rekkefølge, **Simulate**, og deretter **Post** med postprosessoren Fanuc Lathe.

## Skjær ut en platedel

På en overfres: følg den fullstendige gjennomgangen i [Din første del på overfresen](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, hjørne `G54`, `Drill`, `2D Pocket` og `2D Contour` med holdetapper — **Tab count**, **Tab width** og **Tab height** under **Passes** — pluss merknader om verkstedoverfreser med styringen RichAuto DSP A11).

På et plasmabord: klikk på knappen for maskinmodus og velg **Plasma cutting**, legg til en **Plasma Profile**, og angi **Compensation** og **Direction** på siden for den. Lag brennerverktøyet med **Kerf width**; **Pierce height** ligger på siden for operasjonen.

**Simulate** og **Post** som vanlig.

## Postprosesser en jobb på nytt for en annen maskin

1. Åpne siden **Machine** for oppspenningen og klikk på **Load machine (.mch)**, eller velg en annen maskin, og velg deretter postprosessoren for den på siden **Post**.
2. Generer de utdaterte operasjonene på nytt (**Regenerate all stale**, eller **Generate** for hver av dem).
3. **Post**. Les hva som avvises: en avvisning på grunn av en maskingrense nevner aksen eller innstillingen og grensen. Rett oppspenningen, ikke grensen.

## Bruk verktøybiblioteket

**Tools** kan eksportere et bibliotek (**Export library…**), og **Import library…** leser det inn igjen, slik at verktøy kan gjenbrukes på tvers av jobber.

## Lagre et paneloppsett

Åpne **View > Panels > Panel setups...** etter at du har ordnet panelene. Skriv inn et navn og velg **Save current setup**. Velg **Load** ved siden av et lagret oppsett for å gjenopprette det, eller **Delete** for å fjerne det. **Reset layout** går tilbake til standardoppsettet.

Det lagrede oppsettet husker åpne paneler, størrelser på delte områder, fanerekkefølge, aktive faner, sammenfoldede paneler og plasseringen av flytende vinduer.

Du trenger ikke et lagret oppsett for å beholde panelene der du har plassert dem. Når CamCraft lukkes, tar programmet vare på oppsettet slik det er akkurat da, og neste oppstart åpner med det: en Properties-rute som du har flyttet til venstre, under Browser, er der fortsatt. **Open with the panels as they were at the last close** er slått på som standard. Slå det av for å starte med standardoppsettet. En tilbakestilling (**Reset layout**, eller **Reset to default** i dette vinduet) før du lukker, gir standardoppsettet ved neste oppstart. Hvis oppsettet fra forrige lukking ikke kan leses, brukes det siste oppsettet du lagret eller lastet inn, ellers standardoppsettet, og statuslinjen forteller hvorfor.

Paneloppsett er programinnstillinger i `panel-setups.json`, atskilt fra prosjektet. Når du laster inn et oppsett, endres visningstilstanden, og handlingen legges ikke i angreloggen.

## Ikke ennå

Import av et verktøybibliotek fra et annet system og en maskinmodus for overfres (holdetapper fungerer i dag i en konturoperasjon på fresemaskin) er ikke beskrevet her, fordi de ikke finnes på `main` ennå.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
