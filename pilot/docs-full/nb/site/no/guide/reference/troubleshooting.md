+++
title = "Feilsøking"
description = "Finn meldingen du ser, finn ut hva den betyr og hvordan du retter feilen."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Denne siden er ordnet etter det du ser. Finn meldingen (eller begynnelsen av den; delene i vinkelparenteser fylles ut med din operasjon, ditt verktøy eller dine tall), les hva den betyr, og følg deretter løsningen. For reglene bak avvisningene, se [Slik leser du en avvisning](@/guide/reference/refusals.md).

## Appen åpner ikke noe vindu

### `no GPU adapter could render to this window`

**Betydning.** CamCraft tegner med skjermkortet, og ingen av adapterne den prøvde, kunne vise bildet i vinduet. Meldingen fortsetter med en liste over hva som ble prøvd og hva som ble hoppet over.

**Årsaker.** En gammel eller manglende grafikkdriver; et eksternt skrivebord eller en virtuell maskin uten GPU; en driver som bare virker med én grafikkbackend.

**Løsning.**
1. Oppdater grafikkdriveren og start appen på nytt.
2. Velg en backend: start CamCraft med `--gpu-backend dx12`, `metal`, `vulkan` eller `gl`, eller sett miljøvariabelen `CAMCRAFT_GPU_BACKEND` til en av dem. Flagget har forrang foran variabelen.
3. Hvis feil kort brukes, angi det du vil ha med `--gpu <part of its name>` (eller `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Betydning.** Backenden du ba om, er ikke en av de fire. CamCraft avviser den og oppgir navnet, i stedet for å velge en annen uten å si fra.

**Løsning.** Rett stavemåten i `--gpu-backend` eller `CAMCRAFT_GPU_BACKEND`. Et flagg uten verdi (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) avvises på samme måte: gi det en verdi.

## Skrivebordet fryser eller starter på nytt når CamCraft åpnes (Linux, to GPU-er)

**Betydning.** Du har mer enn ett skjermkort, og CamCraft tegnet vinduet sitt på et dedikert kort som ingen skjerm er koblet til, mens skjermene dine er på det andre kortet (ofte det som er innebygd i prosessoren). Noen Wayland-skrivebord klarer ikke å hente bildet fra et kort som ikke driver noen skjerm. Dette er sett med KDE Plasma 6.8 og et Intel Arc-kort på en stasjonær PC: skrivebordet logger `Vulkan device lost` og kan krasje, noe som lukker alle åpne vinduer. Andre programmer på det samme kortet gjør det samme, for eksempel `vkcube`, så årsaken er skrivebordet og grafikkdriveren, ikke CamCraft.

Loggen (`camcraft.log`) viser hvilket kort som ble brukt. Når et annet kort var tilgjengelig, inneholder den også en linje som begynner med `gpu: drawing on the discrete`.

**Løsning.** Velg kortet som skjermene dine er koblet til:
1. Start CamCraft med `--gpu <part of its name>`, for eksempel `--gpu "UHD Graphics 630"`, eller sett `CAMCRAFT_GPU` til den samme teksten. Navnene står i `gpu: seen`-linjene i loggen.
2. Eller kjør CamCraft gjennom X11 i stedet for Wayland; da beholdes det dedikerte kortet: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU-beregningen går over til CPU-en

Loggen kan melde `uncaptured GPU error` eller `GPU compute device lost`. Den delte beregningsenheten forblir da deaktivert så lenge prosessen kjører. CamCraft beholder årsaken til den første feilen, logger den én gang og bruker CPU-en for senere beregninger av snitt i emnet. Programmet oppretter ikke den mislykkede beregningsenheten på nytt gang etter gang.

For å starte med beregningen deaktivert, sett `CAMCRAFT_GPU_COMPUTE=off` før du starter CamCraft. Dette velger ikke adapteren som tegner vinduet. Overgangen til CPU-beregning løser ikke alle feil i grafikkdriveren: hvis vinduet ikke kan tegnes, bruk trinnene for feilsøking av vinduet ovenfor. Overgangen til CPU-en omgår ikke verifiseringen og fastslår ikke at maskinen er sikker.

## Postprosessering

Alle disse vises i vinduet **Post refused**; ingenting ble skrevet til filen.

### `no operations to post`

**Betydning.** Dokumentet har ingen operasjon å skrive.

**Løsning.** Legg til en operasjon, generer den og postprosesser på nytt.

### `no operations to post: every operation is suppressed`

**Betydning.** Det finnes operasjoner, men alle er slått av, så programmet ville blitt tomt.

**Løsning.** Slå på igjen de undertrykte operasjonene som skal være med i programmet.

### `<operation>: no toolpath yet - generate it first`

**Betydning.** Operasjonen har aldri blitt generert, så det er ingenting å postprosessere.

**Løsning.** Velg operasjonen, klikk **Generate** og postprosesser på nytt.

### `<operation>: inputs moved since generation - regenerate before posting`

**Betydning.** Verktøybanen til operasjonen er utdatert. Modellen, emnet, verktøyet, nullpunktsforflytningen eller operasjonens egne innstillinger er endret etter at den ble generert. Operasjonssiden viser den samme tilstanden som `Stale`, med årsaken.

**Løsning.** Velg operasjonen og klikk **Generate**. For å finne alle utdaterte operasjoner, se etter `Stale` på operasjonssidene. Et verktøy med samme navn som lastes fra en verktøybibliotekfil, gjør også operasjonene som bruker det, utdaterte: generer dem på nytt.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Betydning.** Verktøyet operasjonen ble laget med, er slettet, er ikke lenger et verktøy, eller kan ikke skjære denne typen operasjon (meldingen oppgir hva operasjonen krever). Det hjelper ikke å generere på nytt, så postprosesseringen blokkeres, og meldingen oppgir navnet.

**Løsning.** Åpne operasjonen, velg et egnet verktøy på fanen Geometry (eller legg til verktøyet igjen), og klikk **Generate** på nytt.

### `<operation>: tool <n> is not in the library`

**Betydning.** Verktøynummeret til operasjonen finnes ikke i verktøybiblioteket i dokumentet.

**Løsning.** Legg til verktøyet, eller velg et annet for operasjonen, og generer deretter på nytt.

### `post blocked - <operation>: <n> warning(s): ...`

**Betydning.** Operasjonens egne kontroller fant noe utrygt i verktøybanen. De merkede bevegelsene er markert i visningsvinduet. Radene nedenfor forklarer de vanlige advarslene.

**Løsning.** Les advarslene, rett innstillingen eller geometrien hver av dem nevner, og generer på nytt.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Betydning.** Simuleringen av hele programmet fant materiale fjernet fra delen, i et antall rutenettceller, med den største dybden og hvor den er.

**Årsaker.** Et arbeidsmonn som er for lite eller negativt; et verktøy som er for stort for et hjørne; emne eller modell som er feil plassert i forhold til hverandre; verktøybanen til en tidligere operasjon som skjærer inn i den ferdige overflaten.

**Løsning.**
1. Kjør **Simulate** og **Deviate** for å se hvor.
2. Rett operasjonen som skjærer der (kontroller arbeidsmonnet, verktøyet og dybdene) og generer den på nytt.
3. Postprosesser på nytt.

### `stock sim did not judge this program: ...`

**Betydning.** Emnesimuleringen kunne ikke kontrollere programmet, så CamCraft kan ikke si at det er trygt. Når ingen annen kontroll heller dekker operasjonene, avvises postprosesseringen i stedet for å slippe gjennom uten vurdering.

**Løsning.** Les årsaken etter kolonet. Typiske årsaker er manglende emne (se oppføringen `no stock yet` nedenfor) eller en operasjon uten et ferskt resultat: angi emnet, generer de navngitte operasjonene på nytt og postprosesser igjen.

### `<operation> carries no generator-time verify verdict`

**Betydning.** Verktøybanen til operasjonen ble generert uten sikkerhetskontrollen som kjøres ved generering, så ingenting har vurdert den.

**Løsning.** Generer operasjonen på nytt.

## Operasjoner blir utdaterte etter en oppdatering

En ny versjon kan rette en feil i en verktøybanegenerator. Når en slik retting endrer verktøybanen, vises hver bufrede verktøybane som et prosjekt lagret før rettingen, som utdatert én gang. Generer disse operasjonene på nytt før du postprosesserer. En gammel, feil bevegelse kan da aldri bli postprosessert uten at du får vite det.

## Advarsler fra Verify (kollisjoner)

Disse vises på operasjonssiden og i visningsvinduet, og de blokkerer postprosesseringen.

### `shank/holder at move <n> collides with the uncut stock` (eller `... the part or an island`)

**Betydning.** Verktøyets skaft eller holder går inn i materiale ved den bevegelsen: verktøyet er for kort for dybden, eller holderen er for bred for plassen.

**Løsning.** Bruk et lengre verktøy eller større utstikk (**Tools**, verktøyets holder og lengde), en slankere holder eller mindre kuttdybde, og generer på nytt.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Betydning.** Holderen kommer nærmere delen eller det uskårne emnet enn holderens sikkerhetsavstand.

**Løsning.** Den samme som ovenfor: større utstikk eller en mindre holder.

NC-simuleringen av et eksternt program (et program som CamCraft ikke har generert) leser også verktøyet slik det er montert: utstikket, den tegnede halsen og holderkroppen, ikke bare en enkel sylinder, vurdert mot delen. En holderkrage som treffer delen i et slikt program, blir derfor rapportert som et funn på holderkroppen i simuleringen, og passerer ikke i det stille.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Betydning.** En rask bevegelse ville gått gjennom emnet i stedet for over det. Bevegelsen ligger under sikkerhetsavstandens plan, eller den ligger i dette planet mens selve planet er inne i emnet. I det andre tilfellet har operasjonen også merknaden `Clearance in stock: ...` med høydene.

**Løsning.** Hev høyden for sikkerhetsavstand på operasjonens fane Heights til toppen av emnet eller høyere, og generer på nytt. Planfresing av emnet nedover i en tidligere operasjon retter ikke opp et plan for sikkerhetsavstand som er inne i emnet: den første bevegelsen i operasjonen må fortsatt gå klar av emnet slik det var ved starten (se punktet om første hurtiggang nedenfor).

NC-simuleringen av et postprosessert eller eksternt program tar snittene i emnet i programrekkefølge og vurderer hver hurtiggang mot emnet som de tidligere bevegelsene etterlater, slik at en hurtiggang inn i emne der det ennå ikke er tatt snitt, også blir funnet der. En hurtiggang som kontrollen ikke rakk innenfor budsjettet sitt, vises som "rapid move <n> was not judged (station budget spent)". Det betyr ikke at den er godkjent.

### `tool meets the part on rapid move <n>`

**Betydning.** Verktøyet, skaftet eller holderen berører den ferdige delen i en rask bevegelse. Bevegelsen kan være et løft eller en senking, ikke bare en forflytning. Dette er ikke meldingen om emnet ovenfor: planet for sikkerhetsavstand kan være riktig. Diagnostikken viser hurtiggangene mot delen i en egen gruppe, atskilt fra hurtiggangene mot emnet, hver med sitt bevegelsesnummer. MCP `verify` rapporterer typen `rapid_in_part`. Funnet blokkerer postprosesseringen.

**Løsning.** Velg den navngitte bevegelsen i visningsvinduet. Flytt innkjøringen eller forbindelsesbevegelsen bort fra delen, øk høyden for retur eller sikkerhetsavstand, eller bruk en kortere eller slankere verktøyenhet. Generer deretter på nytt.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Betydning.** Etter et verktøybytte vet ikke maskinen hvor verktøyet står sideveis (i X og Y) i forhold til maskinbordet. Det går først opp eller ned til høyden for sikkerhetsavstand, og flytter seg deretter bort til starten av operasjonen i den høyden. Denne bevegelsen kan passere over en hvilken som helst del av emnet eller en hvilken som helst fikstur. (Haas-postprosessoren går i stedet opp til maskinens sikre høyde når maskinfilen angir en, og går ned ved starten av operasjonen. Kontrollen er den samme.) Her er høyden for sikkerhetsavstand `Z<h>` lavere enn toppen av emnet eller av en fikstur (`Z<t>`), så bevegelsen kan kjøre inn i den. Kontrollen leser hele emnet slik det var ved starten, og alle fiksturer i oppspenningen, uansett hvor de står, fordi stedet verktøyet kommer fra ikke er kjent. I en skråstilt (3+2) operasjon måles høydene langs det skråstilte verktøyet, fra origo i det skråstilte planet.

**Løsning.** Hev høyden for sikkerhetsavstand på operasjonens fane Heights over `Z<t>`, og generer på nytt. Dette gjelder også en operasjon i en lomme som en tidligere operasjon allerede har tatt snitt i: høyden for sikkerhetsavstand må fortsatt gå klar av toppen av emnet slik det var ved starten, og toppen av hver fikstur.

Postprosessering og **Verify** leser denne kontrollen på nytt mot fiksturene og emnet slik de står nå, uten ny generering. En fikstur som du legger til eller hever etter Generate, blir fanget opp ved postprosesseringen, og en fikstur som du flytter klar av den første bevegelsen, holder den ikke lenger tilbake. Der den nye lesingen ikke kan fullføres, eller ikke kan vurdere maskinbordet, blir vurderingene fra siste Generate stående, og linjen fra postprosesseringen sier fra om det. Operasjonssiden viser vurderingen fra siste Generate til operasjonen genereres på nytt.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Betydning.** Den samme kontrollen som i punktet ovenfor, i en skråstilt (3+2) operasjon. Høydene måles langs det skråstilte verktøyet. `<h>` er høyden for sikkerhetsavstand slik operasjonen angir den, og `<t>` er det høyeste hjørnet på emnet eller på en fikstur, målt på samme måte. Det høyeste hjørnet er på den siden som skråstillingen løfter, så det kan være høyere enn toppen av emnet når emnet står rett.

**Løsning.** Hev høyden for sikkerhetsavstand på operasjonens fane Heights med minst `<d>` mm, og generer på nytt.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Betydning.** Verktøyet, holderen eller en hurtiggang treffer en skrustikke, klemme eller annen fikstur i oppspenningen. Kontrollen bruker verktøyet slik det er montert: utstikket, den tegnede halsen og holderkroppen. NC-simuleringen av et postprosessert program vurderer den samme monterte formen mot fiksturene.

**Løsning.** Flytt fiksturen eller endre størrelsen på den på oppspenningens side Fixtures, eller endre operasjonen slik at den holder seg klar (et lengre verktøy, en annen tilnærming), og generer på nytt.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Betydning.** Oppspenningen har emneoppspenningsutstyr, og fiksturkontrollen kjørte uten spindelhuset, fordi maskinfilen ikke angir noen størrelse for det (eller ingen maskin er montert: linjen sier da "no machine is mounted"). Verktøyet, skaftet og holderen ble kontrollert. CamCraft antar aldri en størrelse på spindelhuset. Både verifikasjonsrapporten og NC-simuleringen viser denne linjen. Den betyr «ikke vurdert», ikke at noe er godkjent.

**Løsning.** Angi diameteren og lengden på spindelkroppen på maskinens hode (`body_diameter` og `body_length` i `.mch`-filen), eller monter en maskin som angir dem, og verifiser på nytt. Inntil da må du kontrollere sikkerhetsavstanden mellom spindelhuset og emneoppspenningsutstyret på maskinen.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Betydning.** Oppspenningen har emneoppspenningsutstyr, og maskinfilen angir bare spindelnesen (`body_nose_only: true`). Fiksturkontrollen vurderte verktøyet, skaftet, holderen og nesen, men ikke det bredere spindelhodet over nesen. Filene for Tormach PCNC 770 og PCNC 1100 gir denne linjen: Tormach publiserer størrelsen på nesen, men ikke hele formen på hodet. Den betyr «ikke vurdert», ikke at noe er godkjent.

**Løsning.** Kontroller sikkerhetsavstanden mellom spindelhodet og høyt emneoppspenningsutstyr på maskinen. Hvis du kjenner formen på hodet ditt, angi en kropp som omslutter det, i din egen kopi av maskinfilen, og fjern `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Betydning.** Envelope-verifikatoren kontrollerte rette, oppreiste skjærende bevegelser med flat endefres eller bull-nose-fres mot modellens volumkropp for innskjæringer (buebevegelser eller skråstilte bevegelser regnes for sikkerhets skyld som innskjæringer), men den målte ikke gjenstående emne for disse fresene. Den måler det for en 3D Finish Waterline ved den angitte kuttdybden; du ser likevel denne advarselen der når modellen har flere flater enn kontrollen tar prøver av, eller en flate som vender ned innenfor nivåene. MCP `verify` rapporterer dette som typen `rest_unjudged`.

**Løsning.** Fordi umålt gjenstående emne aldri behandles som null, holder denne advarselen tilbake postprosesseringen. Bruk en kulefres til finbearbeidingsoperasjoner med Envelope, eller kontroller operasjonsmodusen og verktøytypen før postprosessering.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Betydning.** En 3D Finish Waterline med flat endefres eller bull-nose-fres etterlater emne som fresen ikke kan nå: stilt slik at den berører modellen der, ville den tatt snitt i en naboflate. Den vanlige årsaken er et innvendig hjørne med mindre radius enn verktøyet. Tallet er det største gjenstående emnet, målt fra snittene i denne operasjonen. MCP `verify` rapporterer dette som typen `rest_unformed`.

**Løsning.** Advarselen holder tilbake postprosesseringen, selv om en senere operasjon ville tatt hjørnet. Bruk et verktøy med en radius som ikke er større enn hjørnets.

## Maskingrenser

### `machine <name>: <n> limit problem(s): ...`

**Betydning.** Programmet krever mer enn det den monterte maskinen oppgir at den kan utføre. Hvert problem er navngitt. To du vil se ofte:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (eller `below`): turtallet er utenfor maskinens område.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: en bevegelse går forbi enden av en akse.

**Årsaker.** Programmet er virkelig utenfor maskinens område, eller tallet i maskinfilen er feil.

**Løsning.**
1. For rpm, endre operasjonens turtall (eller verktøyets).
2. For en vandring, flytt nullpunktsforflytningen eller delen slik at bevegelsen holder seg innenfor vandringen, eller velg en annen maskin.
3. Hvis tallet i maskinfilen er feil, rett det i maskineditoren mot maskinens håndbok.

## Emne, oppspenninger og fiksturer

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Betydning.** Operasjonen trenger et emne å beregne mot, og oppspenningen har ikke noe.

**Løsning.** Gå til Setup > Stock og definer emnet (se [Oppspenninger](@/guide/set-up/setups.md)), og generer deretter på nytt. Skrustikkedialogen sier det samme med andre ord: en skrustikke griper emnet, ikke den importerte modellen.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Betydning.** Skrustikken og emnet overlapper, så skrustikken kan ikke plasseres.

**Løsning.** Flytt skrustikken klar av emnet (eller rett opp emnets størrelse eller posisjon på Stock-siden), og plasser den på nytt.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Betydning.** En 2D Pocket, 2D Adaptive eller 2D Offset med emnet som kilde, rundt delmateriale som skal beholdes, kan ikke plassere fresen noe sted i emnestripen når områdeinnstillingene og arbeidsmonnet er tatt med. For et rektangulært bånd mellom emne og del inneholder meldingen `(minimum side width <w>)`; for buede bånd, konkave bånd eller bånd med flere øyer utelates denne bredden. Alle lengder er i dokumentets enheter.

**Løsning.** Bruk et mindre verktøy, øk emnemarginen under Setup > Stock, reduser arbeidsmonnet, eller lag i stedet snittet rundt utsiden av delen med en **2D Contour**.

## Verktøy

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Betydning.** Et dreieverktøy mangler orientering for vendeskjæret, slik at CamCraft ikke kan vite hvilket hjørne som er målt inn.

**Løsning.** Åpne verktøyet i verktøyeditoren og sett dreieorienteringen til det tallet fra 1 til 9 som passer til vendeskjæret.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Betydning.** Verktøyholderen du tegnet, importerte eller valgte fra biblioteket, ble ikke godtatt. Årsaken følger. For en verktøyholder fra biblioteket kan den være `a Ø<d> mm shank does not fit - the holder takes <sizes>` eller `there is no holder '<name>' in the holder library`; for et verktøylegeme `the tool body reaches into the flutes`.

**Løsning.** Velg en verktøyholder som tar verktøyets skaft, eller rett opp profilen slik at den starter ved enden av skaftet, og bruk den på nytt. Verktøyet beholder holdersylinderen sin til en profil er godtatt.

## Programmet skrives ikke

### `cannot write <path>: <reason>`

**Betydning.** NC-programmet kunne ikke lagres på stedet du valgte. Ingenting ble postprosessert.

**Årsaker.** Mappen finnes ikke eller er skrivebeskyttet, filen er åpen i et annet program, eller disken er full.

**Løsning.** Lukk filen der den er åpen, velg en mappe du kan skrive til, og postprosesser på nytt.

### `<operation>: no post resolved for its setup`

**Betydning.** Operasjonens oppspenning har ingen postprosessor.

**Løsning.** Åpne Post-siden for oppspenningen og velg en innebygd postprosessor, eller last inn et `.cps`-postskript med **Load post (.cps)**.

## Importere en modell

### `file is empty`

**Betydning.** Filen du valgte, har ikke noe innhold.

**Løsning.** Eksporter modellen på nytt fra CAD-programmet og importer den nye filen.

### `corrupt STL: <reason>` (også `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Betydning.** Filen kunne ikke leses i det formatet filtypen oppgir. Årsaken etter kolonet sier hvor det gikk galt. Ingenting ble importert.

**Årsaker.** En fil som er avkortet av en mislykket kopiering eller nedlasting; en fil som har fått endret navn til en annen filtype; en eksport som skrev noe annet enn en modell.

**Løsning.** Eksporter på nytt fra CAD-programmet, og kontroller at filen kan åpnes der.

### `STEP model not meshed: <reason>`

**Betydning.** STEP-filen ble lest, men CamCraft kunne ikke lage et gitternett av én kropp som holder seg innenfor importtoleransen. Årsaken navngir kroppen og hva som stoppet gitternettet. Ingenting ble importert: Et gitternett som er utenfor sin toleranse, brukes aldri til en verktøybane.

**Årsaker.** Oftest en begrensning i gitternettgeneratoren, ikke en feil i filen. For eksempel sier `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` at gitternettgeneratoren sluttet å forfine flate 0 mens trekantene fortsatt lå 0.27 mm fra overflaten, og importen krever 0.005 mm. Andre årsaker navngir en kropp som er for stor for toleransen, eller et gitternett som ikke lukker seg.

**Løsning.** For en flate eller en kant som ble `capped`, eksporter den overflaten eller kurven på nytt i en enklere form (for eksempel som en B-spline av grad 3), eller importer en STL av delen. For de andre årsakene, eksporter modellen på nytt, eller importer en STL.

### Oppdeling av STEP-kurve avvist

**Betydning.** En kant eller sveipet kurve er diskontinuerlig, gir punkter som ikke er endelige, eller overskrider det avgrensede evalueringsbudsjettet. Meldingen navngir kanten og skallet, eller den sveipede flaten. CamCraft stopper den importen i stedet for å bruke ubegrenset tid på å dele den opp.

**Løsning.** Reparer kildegeometrien eller eksporter den på nytt. Et sammenføyd B-spline-knutepunkt kan være gyldig; et reelt sprang kan ikke gjøres trygt med en grov toleranse.

Et skall som fører opp samme flate mer enn én gang, avvises når skallet leses, før det lages gitternett av noen flate. Meldingen navngir flaten, for eksempel "face #53 is used twice". Rett opp kildemodellen; ikke øk en toleranse for å komme forbi det.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Betydning.** En merknad, ikke en avvisning. En overflatemodell (et ark, ikke en lukket volumkropp) har to flater der de åpne kantene løper side om side, men ikke er sammenføyd: en sprekk inne i arket. Merknaden navngir hvert flatepar én gang (de første åtte, deretter "and N more") og det bredeste gapet. Arket importeres som før. Et svært stort ark får i stedet meldingen "the free edges of the sheet were not checked for gaps between its faces".

**Løsning.** Hvis sprekken har betydning for verktøybanen, sy sammen disse flatene i CAD-programmet og importer filen på nytt.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Betydning.** Det kunne ikke lages et lukket gitternett av en volumkropp, og CamCraft kunne ikke navngi flatene som forblir åpne. Programmet avviser importen heller enn å gi en modell med et hull som ingen melding peker på.

**Løsning.** Reparer volumkroppen eller eksporter den på nytt i CAD-programmet.

### STEP-import avvist på grunn av et hjørnepunkt som ligger utenfor kantene sine

**Betydning.** Etter reparasjon (healing) har volumkroppen fortsatt et gap ved et endepunkt som er større enn importgrensen. Grensen er 0.001 mm når filen ikke oppgir noen toleranse; en fil som oppgir en, får den toleransen, innenfor 0.001 til 0.01 mm. Avvisningen oppgir grensen som ble brukt, og gir gapet og koordinatene til hjørnepunktet med det største gapet i millimeter, for eksempel `vertex (40.000000, 40.000000, 60.500000) mm`, slik at du kan finne det i CAD-programmet.

**Løsning.** Reparer modellen eller eksporter den på nytt ved det hjørnepunktet.

Noen filer leses med mindre problemer enn før. En volumkropp avvises ikke lenger når kjernen lar en konstruert kurve på en flate slutte en avrundingsfeil før kanten av flaten (en ellipsekant fra Fusion på en hjørneradius). En fil med buede kanter som ligger utenfor overflatene sine, og som oppgir en toleranse, kan få laget gitternett én gang til med en grovere toleranse enn den som ble bedt om, så langt kantgapene tillater det. Den modellen har redusert nøyaktighet, og kontrollene behandler den deretter; en fil som det ikke kan lages gitternett av selv da, avvises, og meldingen navngir toleransen det ble bedt om. Avbryting av en STEP-innlesing stopper nå også midt i kurvekonstruksjonen for en flate med mange kanter.

### modellen '<model>' ble `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Betydning.** Modellen ble lastet inn for inspeksjon, men et lukket STEP-skall mangler vegger etter at gitternettet ble laget. Modellsiden og importstatusen navngir hullet. Alle operasjoner på modellen avvises ved postprosesseringen fordi ingen kontroll for innskjæring mot den er til å stole på.

**Løsning.** Eksporter modellen på nytt, eller importer en feilfri STL. Et høyere fasettbudsjett avhjelper grove overflater, ikke disse manglende veggene. Import av verktøylegemer og fiksturer avviser fortsatt slike skall i stedet for å laste dem inn ufullstendige.

### `unsupported file type: <ext>`

**Betydning.** CamCraft leser STEP-, STL- og OBJ-filer; denne filtypen er ingen av dem.

**Løsning.** Eksporter modellen som STEP (best, det beholder eksakte overflater), STL eller OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Betydning.** IGES-filer (`.iges`, `.igs`) og CAD-programmers egne filformater (for eksempel `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) avvises uttrykkelig ved navn: CamCraft har ingen leser for dem. Skrivebordsappen har en rad **cadmpeg program** i **Settings > Tools and import** for en konverterer fra slike filer til STEP, men ingen av disse formatene konverteres gjennom den ennå. I nettleserversjonen avvises de samme filene før importen starter.

**Løsning.** Eksporter modellen på nytt som STEP fra CAD-programmet.

### `model exceeds the import limit`

**Betydning.** Modellen har flere fasetter enn en import kan inneholde.

**Løsning.** Eksporter et grovere gitternett, eller en STEP-fil (den tesselleres etter et budsjett ved import).

### `imported mesh contains non-finite coordinates`

**Betydning.** Filen inneholder en koordinat som ikke er et tall, så modellen er ikke til å stole på.

**Løsning.** Reparer modellen eller eksporter den på nytt i CAD-programmet.

### `the STEP file states no length unit`

**Betydning.** STEP-filen har ingen lengdeenhet i enhetskontekstene sine. CamCraft leser ikke modellen i en gjettet enhet, fordi feil gjetning gjør delen 25.4 ganger for stor eller for liten.

**Løsning.** I skrivebordsappen velger du enheten i spørsmålet **Length unit** som importen viser. Et skript eller en MCP-klient importerer filen på nytt med `units` satt til `"mm"` eller `"in"`. For en verktøyholder eller en fikstur, eksporter filen på nytt med enheten oppgitt. CamCraft tar ikke vare på svaret: Neste import av filen, også importen som følger etter en endring i en koblet fil, spør på nytt.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Betydning.** En STEP-fil deklarerer mer enn én lengdeenhet, og de stemmer ikke overens. CamCraft avviser den heller enn å gjette skalaen på delen din.

**Løsning.** Eksporter STEP-filen på nytt med bare én lengdeenhet. En fil i tommer som kommer inn 25.4 ganger for liten eller for stor, ble eksportert uten oppgitt enhet: Kontroller størrelsen på modellsiden og eksporter på nytt i millimeter.

### Et gitternett for maskinering avvises eller prøves på nytt

Et maskineringsgitternett er overflaten som kontrollene for utilsiktet innskjæring leser. Hvis det målte avviket fra modellen overskrider den ønskede toleransen, prøver CamCraft én gang til med halv korde, beholder alle godkjenningskontrollene og noterer den finere korden i gitternettrapporten. Avviket på spline-flater og rotasjonsflater måles med ortogonal projeksjon, og grensen dekker overflaten mellom målepunktene, ikke bare selve målepunktene. Et gitternett der grensen fortsatt overskrider toleransen, avvises med en melding som oppgir navnet. Eksporter en modell med enklere flater på nytt, eller godta en romsligere toleranse bare hvis delen tillater det.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Betydning.** STEP-modellen ble tessellert grovere enn den vanlige øvre grensen for å holde seg innenfor fasettbudsjettet, og modellsiden opplyser om det.

**Løsning.** Hvis du trenger strengere kontroller, øker du **STEP facet budget** på modellsiden og importerer på nytt. Der en flate nådde grensen for antall evalueringer under forfiningen, eller en krum flate ikke kunne måles, hjelper ikke et større budsjett: eksporter modellen på nytt, eller importer en STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Betydning.** Sikkerhetskontrollene i operasjonen trenger en finere modell enn den som ble importert, så postprosesseringen blokkeres i stedet for å bli sluppet gjennom uten å være vurdert. En beslektet variant slutter med `imported too coarsely to verify; re-import with a larger STEP facet budget`. To andre varianter oppgir årsaken: `imported too coarsely to verify because a face hit the refinement evaluation cap` og `imported too coarsely to verify because a curved face could not be measured`. Årsaken lagres sammen med modellen gjennom redigeringer, angring og i prosjektfilen.

**Løsning.** Gjør det meldingen sier. For den generelle varianten importerer du modellen på nytt med et større **STEP facet budget** og genererer deretter på nytt. Ved grensen for antall evalueringer eller en krum flate som ikke er målt, hjelper ikke et større budsjett: eksporter modellen på nytt fra CAD-programmet, eller importer en STL, og generer deretter på nytt.

## Dreiing

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Betydning.** En dreieoperasjon har fått et verktøy som ikke er et vendeskjær for dreiing. Den samme ordlyden innleder meldingen for Profile Rough, Profile Finish, Chamfering, Taper Turning og Multi-Pass Turning.

**Løsning.** Velg et vendeskjær for dreiing i fanen Geometry for operasjonen.

### `the part's axis of revolution is not the lathe spindle: ...`

**Betydning.** Delen står skjevt, eller ligger utenfor senterlinjen til spindelen, så hvis den dreies slik den er postprosessert, vil snittet bli konisk eller eksentrisk. Meldingen oppgir skjevheten og forskyvningen.

**Løsning.** Rett inn aksen til delen med verdens Z-akse og flytt nullpunktsforflytningen til spindelen, slik meldingen sier, og generer deretter på nytt.

### `a Plasma Profile operation cannot be posted through a lathe post` (gjelder også Probe)

**Betydning.** En postprosessor for dreiebenk lar arbeidsstykket rotere med verktøyets turtall; en operasjon som ikke dreies, ville blitt skrevet feil. En melding som begynner med `a <kind> operation would be posted on the work spindle`, er den samme avvisningen for en freseoperasjon (fresing).

**Løsning.** Postprosesser operasjonen med postprosessoren for dens egen maskin, ta snittet med drevne verktøy i C-aksen der maskinen har det, eller undertrykk operasjonen.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Betydning.** Verktøyet i operasjonen er ikke en brenner.

**Løsning.** Velg et brennerverktøy; diameteren er bredden på snittsporet.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Betydning.** En plasmaoperasjon har ingen verktøybane, så kontrollene av snittrekkefølge og snittspor hadde ingenting å vurdere.

**Løsning.** Velg operasjonen, klikk **Generate** og postprosesser på nytt.

### `the 3D stock sim does not run for plasma`

**Betydning.** Ikke en feil: rapporten sier at en brenner vurderes etter plasmareglene (snittrekkefølge, kryssing av snittspor og lignende) og ikke med 3D-simuleringen av emnet.

**Løsning.** Ingen; hvis plasmareglene avviser programmet, oppgir postprosessoren problemet.

## Rapporter et problem eller be om en funksjon

Åpne **Report an issue** på statuslinjen, ved siden av **Debug info**. Skriv inn en kort tittel, og velg deretter **Report a bug** eller **Request a feature**. CamCraft åpner en forhåndsutfylt GitHub-sak i nettleseren din. Tittelen, diagnoseinformasjonen og etiketten for feil eller forbedring er fylt ut. Legg til hva som skjedde og trinnene som gjenskaper det, og send deretter inn saken i GitHub. Det at nettleseren åpnes, sender ikke inn saken for deg.

Den samme knappen ber om et skjermbilde av hele applikasjonsvinduet og kopierer det til utklippstavlen. Lim inn bildet i beskrivelsen av GitHub-saken. Statuslinjen bekrefter kopieringen eller melder at det ikke kom noe skjermbilde. Se først gjennom de åpne sakene for å unngå duplikater. Hvis CamCraft ikke kan lese tilbake bildet av vinduet, sier statuslinjen fra om det og blir ikke stående på kopiering. Den fullstendige tekstrapporten beholdes.

## Tilkoblingsinnstillinger for AI Chat

Åpne **AI Chat** fra **View > Panels**. Velg en **Provider** og en **Model**. Skrivebordsversjonene støtter Anthropic, OpenAI (ChatGPT-modeller), Gemini og Ollama. Alle de lokale forhåndsinnstillingene i panelet bruker Ollama. Panelet har ikke noe felt for endepunkt. For andre kjøremiljøer og eksterne agenter, se [AI-veiledningen](../../automate/ai/). Nøkler for skytjenester hentes først fra `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` eller `GEMINI_API_KEY`, deretter fra operativsystemets nøkkelring. Bruk **Set API key...** i panelet for å lagre en nøkkel i operativsystemets nøkkelring; nøkler lagres ikke i prosjektet eller i innstillingene.

**Offline only** (under **Settings > AI**) huskes mellom hver kjøring og tillater bare loopback-endepunkter på denne datamaskinen. Slå det av for å bruke en skyleverandør. Et ikke-lokalt endepunkt med ukryptert HTTP avvises. Dette er en kort henvisning om tilkobling; se [AI-veiledningen](../../automate/ai/) for alle trinnene i konfigureringen.

## Ikke dekket ennå

Avvisninger for tråd-EDM og senk-EDM er ikke med på denne siden ennå. Hvis du får en melding som ikke står her, [rapporter den](https://github.com/NeoTech/Camcraft/issues) med teksten og, hvis du kan, prosjektfilen.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
