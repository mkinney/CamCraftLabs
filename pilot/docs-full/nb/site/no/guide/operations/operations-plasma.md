+++
title = "Plasmaskjæring"
description = "Operasjonen Plasma Profile: skjærespalte, snittretning, inn- og utkjøringer, små hull, plasmabordet og postprosessoren den trenger, og avvisningene du mest sannsynlig møter."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden er referansen for **Plasma Profile** og **Center Punch** i gruppen **Plasma** på båndet for [operasjoner](@/guide/operations/_index.md). Om selve fanene og hva et klikk velger, se den siden; om hva en avvisning betyr generelt, se [Å lese en avvisning](@/guide/reference/refusals.md).

Lengder er i mm (tommer i et tommedokument), matehastigheter i mm/min (in/min).

Blått viser bevegelsen i operasjonen; stiplet oransje viser tilkjøring og retur; grått viser arbeidsstykket. Disse skissene er ikke genererte NC-baner og har ingen målestokk.

## Maskinen, verktøyet og postprosessoren

**Et plasmabord.** Plasma Profile trenger en oppspenning der maskinen er et plasmabord, for eksempel det innebygde **Tormach 1300PL**; en fresemaskin, en dreiebenk eller en fres-dreiemaskin (drevne verktøy) avvises ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Et plasmabord tar på sin side ingen andre typer ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)") (maskinen i oppspenningen er et plasmabord, som bare utfører snitt i plasmaoperasjoner).

**En brenner.** Verktøyet er en plasmabrenner, og diameteren er bredden på skjærespalten. Alt annet avvises ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width") (en plasmaprofil monterer en plasmabrenner); en brenner oppgir ikke noe turtall ("a plasma torch turns no spindle - its rpm must be 0 ...") (en plasmabrenner driver ingen spindel).

**En plasmapostprosessor.** Postprosessoren **Tormach PathPilot Plasma** betjener plasmabord, og bare dem. Maskinkontrollen vurderer vandring i X/Y og matehastighet mot bordet, og avviser et spindelord, en skråstilt eller dreid bevegelse, eller flere verktøy enn bordet har plass til. Z er brennerløfteren: styringen setter gjennomslagshøyden og snitthøyden, så skjæredybde og vandring i Z vurderes ikke, og 3D-simuleringen av emnet kjøres ikke for en brenner. Det gjennomgående snittet vurderes i stedet etter plasmareglene ved postprosessorens portkontroll (nedenfor).

## Plasma Profile

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Brennerens bevegelse sett ovenfra, fra et gjennomslagspunkt langs innkjøringen og den ytre profilen på platen.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile bruker et startpunkt og et utkjøringspunkt. Gjennomslaget skjer ved den innkjøringen som ender i startpunktet. Utkjøringen og slukkingen av brenneren ligger ved utkjøringspunktet. Et valg som en plasmaregel ikke kan opprettholde, avvises med en melding som navngir det.

<a id="stored-torch-recipes"></a>

### Lagrede brenneroppskrifter

En plasmabrenner kan lagre oppskrifter med skjæredata etter materiale og nøyaktig platetykkelse. Hver oppskrift oppgir matehastighet for snittet og skjærespalte. Den kan også inneholde snitthøyde, gjennomslagshøyde og overføringshøyde, gjennomslagsforsinkelse, prosent og forsinkelse for smeltebadhopp (puddle jump), strømstyrke, lysbuespenning, gjennomslagskapasitet og et flagg for kantstart. Tomme valgfrie verdier betyr at styringens egen tabell gjelder; ingen verdier fra skjæretabeller følger med eller utledes.

Oppskrifter legges inn gjennom et prosjekt, et verktøybibliotek eller en MCP-verktøydefinisjon. Verktøyredigereren bevarer dem, men har ennå ingen redigerer for oppskrifter. **Lagrede oppskrifter setter ennå ikke operasjonsparametere, verktøybaner eller postprosessert utdata.** Fortsett å angi operasjonen eller tabellen i styringen uttrykkelig.

En ugyldig oppskrift avvises med en melding som navngir verktøyet. Tykkelse, skjærespalte og matehastighet må være positive. Dupliserte oppføringer med samme materiale og tykkelse avvises. En plate som er tykkere enn den oppgitte gjennomslagskapasiteten, krever kantstart. Materialet alene velger aldri en tykkelsesoppskrift, og nærmeste tykkelse brukes ikke.

### Innstillinger for operasjonen

**Bruk:** skjæring av deler ut av flat plate: ett gjennomgående snitt per kontur, med skjærespalten forskjøvet til avfallssiden (forskyvning), buede inn- og utkjøringer, hull før ytterkonturen som frigjør delen, og et langsommere snitt med gjennomslag i sentrum for små hull.

**Valg:** de lukkede konturene og åpne strekkene som skal skjæres, på Geometry-fanen. Uten valg skjærer den modellens gjennomgående silhuett. En lukket kontur skjæres med skjærespalten på avfallssiden; et åpent strekk får et snitt på senterlinjen, uten spalteside og uten inn- og utkjøringer.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Snittbredde | Brenner: brennerens diameter |
| Geometry (geometri) | Korrigering | I datamaskinen (bane med forskyvning); eller i styringen (G41/G42) |
| Geometry (geometri) | Retning | Ytterkontur CW, hull CCW; eller omvendt: ytterkontur CCW, hull CW |
| Heights (høyder) | Sikkerhetshøyde (brenner av) | 25 over toppen av emnet |
| Heights (høyder) | Toppen av platen / Bunnen av platen | toppen av modellen / bunnen av modellen |
| Heights (høyder) | Gjennomslagshøyde / Snitthøyde | Styringen (tomt felt) |
| Passes (passeringer) | Lite hull under | 32 |
| Passes (passeringer) | Matehastighet for små hull | 65 % |
| Passes (passeringer) | Overbrenning | 0 |
| Passes (passeringer) | Hold med holdetapper | av |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøringslengde / Utkjøringslengde | 5 / 3 |
| Feeds (matehastigheter) | Matehastighet for snitt / Gjennomslagsforsinkelse | AutoFS (tomt: styringens materialtabell) |

**Skjærespalte.** Banen er brennerens senter: hver bevegelse med tent brenner ligger en halv skjærespalte ut fra delen på avfallssiden. **In control** postprosesserer delens ytterkontur med G41/G42 og lar styringen utføre forskyvningen; det krever rette inn- og utkjøringer som er minst like lange som skjærespaltens radius.

**Retning.** Som standard går ytre konturer med klokken og hull mot klokken, slik at lysbuens rettvinklede kant havner på delen og den skrå kanten på avfallet. **Reversed** bytter om på begge, og banen opplyser om det.

**Inn- og utkjøringer.** Buer på avfallssiden. En inn- eller utkjøring som ikke har plass ved siden av delen, kortes inn, og banen oppgir det ("lead-in shortened to ... mm - the stated ... mm found no room beside the part") (innkjøringen er kortet inn fordi den oppgitte lengden ikke fikk plass ved siden av delen). Plassen testes langs hele inn- eller utkjøringen, korde for korde, slik at en tynn nabodel mellom to punkter på den aldri krysses: inn- eller utkjøringen kortes inn, eller avvises med en melding som navngir den når ingen lengde får plass. Den samme testen gjelder for inn- og utkjøringer ved vannskjæring og laserskjæring, innkjøringen i små hull og gjennomslagslinjen.

**Små hull.** Et hull med mindre tverrmål enn **Small hole below**, eller mindre enn 1.5x platetykkelsen, får innkjøring fra nær sentrum, får ingen utkjøring (**Overburn** går i stedet forbi startpunktet), og snittet kjøres med **Small hole feed** av matehastigheten for snitt.

**Holdetapper.** **Hold with tabs** lar det stå uskårne åpninger med bredden **Tab width** som holder en del fast i platen, slik at den ikke kan vippe opp i brenneren. **Automatic tabs** legger ut et antall holdetapper, eller én holdetapp per avstandsintervall, jevnt rundt hver ytre kontur, klar av skarpe hjørner. Med en angitt avstand er ingen snitt mellom to holdetapper lengre enn avstanden: hvis en holdetapp må flyttes bort fra et hjørne, legger CamCraft til én holdetapp til. En holdetapposisjon gjelder konturen som er nærmest dens X, Y. En konturoverstyring gir konturen nærmest punktet sitt egne automatiske holdetapper, eller ingen. En kontur med holdetapper skjæres i strekk: brenneren slukkes ved hver holdetapp og tennes igjen etter den, med rette inn- og utkjøringer. En holdetapp på et lite hull, eller på en kontur med et startpunkt eller utkjøringspunkt, avvises med en melding som navngir den. Hvert strekk får konturens lengder for inn- og utkjøring, også overstyringen av disse; en type inn- eller utkjøring som ville gå over holdetappen, legges vinkelrett på snittet. Med kantstart starter hvert strekk for seg utenfor platekanten, og et strekk som ingen rett bane fra platekanten når, avvises med en melding som navngir det.

**Undertrykke én automatisk holdetapp.** Radene for holdetapper på Passes-fanen viser **Suppress an automatic tab** så lenge en kontur har automatiske holdetapper. Oppgi et punkt: den automatiske holdetappen der midten av åpningen ligger nærmest punktet, innenfor holdetappens bredde pluss skjærespaltens radius, utelates, og de andre holdetappene blir stående på sine plasser. **Remove suppressed tab** fjerner punktet igjen. Et punkt som ikke peker ut noen automatisk holdetapp, to punkter som peker ut samme holdetapp, et punkt som ikke er endelig, og en undertrykking på en operasjon uten automatiske holdetapper avvises med en melding som navngir det. MCP `edit_operation` setter listen med `{"tabs": {"suppress": [[x, y]]}}` og tømmer den med en tom liste.

**Flytte de automatiske holdetappene.** **Automatic tabs start offset** (Passes-fanen, vises så lenge en kontur har automatiske holdetapper) flytter den første automatiske holdetappen på hver kontur så langt langs snittet, mot klokken, fra midten av konturens lengste kant. De andre holdetappene følger med samme deling, og antallet endres ikke. Forskyvningen går rundt konturen, og hver holdetapp flyttes fortsatt bort fra et skarpt hjørne eller en manuell holdetapp, som før. 0 (standard) legger holdetappene der de alltid har ligget. En verdi som ikke er et tall, en negativ verdi, en verdi over 100000 mm og en forskyvning uten automatiske holdetapper avvises med en melding som navngir den. MCP `edit_operation` setter den med `{"tabs": {"start_offset": 10}}`.

**Hjørnesløyfer og oversnitt.** Hvert utvendige hjørne som svinger snittet med en angitt vinkel eller mer, kan få en sløyfe i avfallet, som en trekant eller som en bue: snittet går rett videre forbi hjørnet, snur i avfallet og kommer tilbake inn på neste kant, slik at brenneren ikke bremser ned og får en forsinkelse på delen i hjørnet. **Overcut** skjærer hver lukkede kontur videre forbi startpunktet; utkjøringen går ut fra enden av oversnittet. Begge stilles inn via MCP (`corner_loops` med `min_angle`, `size` og `shape`, og `overcut` i mm); fanen Passes viser dem ikke. Hver sløyfe testes mot delen og naboene, utvidet med snittsporets radius. En sløyfe uten plass blir forkortet (fire forsøk i alt, den angitte størrelsen først), og banemerknadene sier fra om det; hvis ingen forsøk får plass, avvises operasjonen med en melding som navngir den. Banemerknaden angir den største rekkevidden til sløyfene som er lagt: kontroller den mot platekanten og klemmene. Begge avvises med korrigering i styringen (**In control**). En kontur med holdetapper får ingen sløyfe og ikke noe oversnitt, og et lite hull får ingen sløyfe (et lite hull beholder **Overburn**). Et utkjøringspunkt for plasma må ligge ved eller forbi oversnittet.

**Baneregler og aksjonspunkter.** Rader i fanen Passes og fanen Lead in / Lead out viser og redigerer regler som endrer matehastigheten langs snittet. Hver regel er en rad med bryter; radene til regelen vises bare når den er på, og en matefaktor vises i prosent av snittmatehastigheten.

- **Lock THC on small holes** holder brennerens høydestyring låst på små hull.
- **Corner rule:** et hjørne under **Corner under angle** skjæres med **Corner feed**, fra **Corner before** foran hjørnet til **Corner after** forbi det, med valgfri **Corner THC lock**. **Corner dwell** (av som standard) stopper den tente brenneren ved hvert slikt hjørne i **Corner dwell time**, 0.001 til 60 s. Plasma-postprosessoren for Tormach PathPilot skriver `G4 P<seconds>` der; en postprosessor som ikke kan skrive en forsinkelse, avviser den med en melding som navngir den. En forsinkelse i hjørnet kan ikke kombineres med hjørnesløyfer.
- **Cut end rule:** de siste **Cut end distance** av et snitt går med matehastigheten **Cut end feed**, med valgfri lås.
- **Lead-in rule** (fanen Lead in / Lead out): innkjøringen går med **Lead-in feed**, med valgfri lås.
- **Action points:** **Add action point** gir et punkt (X, Y), en lengde, en faktor for matehastigheten, en THC-lås og et valgfritt signalnavn (A-Z, 0-9, `_`). Punktet virker på det strekket av snittet som er nærmest posisjonen, over den angitte lengden. Det beholdes høyst 256 punkter; **Remove action point** sletter ett.

Reglene krever datamaskinens forskyvning for snittsporet, ikke G41/G42. Apply lagrer dem som én redigering som kan angres.

**Høyder og matehastigheter.** Ett gjennomgående snitt ved platens overside; det er ingen dybdetrinn. Tomme felt for høyder, matehastighet og forsinkelse ved gjennomslag overlates til styringen (AutoFS); en angitt verdi må være positiv ("a stated feed must be positive - leave it blank for the controller's" (en angitt matehastighet må være positiv – la feltet stå tomt for å bruke styringens verdi)).

**Plasmareglene.** Genereringen avviser enhver bevegelse med tent brenner der snittsporet ville nå inn i delen, og enhver kant som snittsporet aldri kan nå. Ved postprosesseringssperren avviser kontrollene av snittrekkefølge og snittkryssing; kryssing av snittspor og vipping gir en advarsel, navngitt på linjen:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (kontur C...: bevegelsen ville føre snittsporet inn i delen nær det angitte punktet – avvist);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (kontur C...: brenneren kommer aldri innenfor en snittsporbredde fra delens kant nær punktet – en not, et hakk eller et kilespor som er smalere enn snittsporet, blir forbigått av forskyvningen og ikke skåret; gjør det bredere enn snittsporet, eller bruk et smalere snittspor);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (snittrekkefølge: en kontur skjæres etter konturen som omslutter den – et hull etter ytterkonturen sin (eller en øy etter hullet sitt) skjærer i en del som allerede er frigjort);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (snittkryssing: snittet til én kontur krysser snittet til en annen – snittsporet går gjennom en del som allerede er skåret);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (kryssing av snittspor: en kontur kommer innenfor en snittsporbredde fra snittet til en annen kontur – brennerens høydestyring kan dykke ned i det åpne snittsporet).

De to advarslene stopper ikke postprosesseringen. Verify viser hver av dem som et funn av typen `plasma_kerf_crossing` eller `plasma_tip_up`, med `blocks_post: false`. Den samme teksten står i operasjonens advarsler. Les dem før du postprosesserer: et rent verifiseringsresultat betyr ikke at det ikke finnes plasmaadvarsler.

**Vanlige avvisninger:** "plasma profile: no contour to cut" (plasmaprofil: ingen kontur å skjære); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (den valgte konturen krysser seg selv – en snittbane kan ikke krysse sitt eget snittspor); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (den valgte konturen har ikke noe areal (en ring med null lengde eller kollineær ring) – det er ingenting å skjære rundt); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (korrigering i styringen krever en rett innkjøring på minst snittsporets radius – styringen bygger opp forskyvningen over den; meldingen oppgir lengden på innkjøringen); "the clearance plane (...) must stand above the cut plane (...)" (sikkerhetsplanet må ligge over snittplanet); "plasma profile: the plate's bottom (...) stands above its top (...)" (plasmaprofil: platens underside ligger over oversiden).

## Center Punch

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Hodet sett ovenfra i sentrum av hver liten sirkel, med ett merke i hvert sentrum og ikke noe merke i den store sirkelen.](../../../operation-paths.svg#CenterPunch)

Center Punch merker sentrum i hvert hull som er for lite til et rent gjennomslag. Et bor følger merket senere. Operasjonen skjærer ingenting, det blir ikke noe snitt.

- **Geometry.** Velg sirklene, eller bruk modellen: hver lukkede sirkel i modellens omriss er en kandidat. **Minimum diameter** og **Maximum diameter** danner et område. En sirkel med en diameter i området får ett merke i sentrum. Andre sirkler og andre konturer får ikke noe merke. Hvis ingen sirkel er i området, avvises operasjonen med en melding som navngir den.
- **Dwell.** Forsinkelsestiden for hvert merke, fra 0.001 s til 60 s.
- **Mark with.** **Torch** tenner brenneren under forsinkelsen: postprosessoren skriver `M200`, `M209 P<dwell>`, `G15`, `G16` og `M205`, uten skjærebevegelse. **Marking head** bruker maskinens andre hode. Maskinfilen angir dette hodet (se [Maskiner](../../check-and-post/machines/)). Postprosessoren sender brenneren til merket minus hodets forskyvning, og skriver hodets på-kode, `G4 P<dwell>` og av-koden. Brenneren tennes ikke.

Plasser Center Punch før snittene i samme oppspenning. Programmet postprosesseres i rekkefølgen i treet. En Center Punch som står etter en Plasma Profile, avvises ved postprosesseringssperren med en melding som navngir den: snittet har frigjort delen, så et senere merke er ikke trygt.

Maskinkontrollen vurderer hvor brenneren går for hvert merke, med hodets forskyvning tatt med. Et merke som setter brenneren utenfor vandringen i X eller Y, avvises med en melding som navngir det. Et merkehode som maskinfilen ikke angir, avvises også med en melding som navngir det.

Oppspenninger for vannskjæring og laser har ikke denne operasjonen ennå.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
