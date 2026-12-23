+++
title = "Fejlfinding"
description = "Find den meddelelse, du ser, og få at vide, hvad den betyder, og hvordan du løser det."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Denne side er ordnet efter, hvad du ser. Find meddelelsen (eller dens begyndelse; delene i vinkelparenteser udfyldes med din operation, dit værktøj eller dine tal), læs, hvad den betyder, og følg derefter løsningen. Reglerne bag afvisningerne finder du i [Sådan læser du en afvisning](@/guide/reference/refusals.md).

## Appen vil ikke åbne et vindue

### `no GPU adapter could render to this window`

**Betydning.** CamCraft tegner med grafikkortet, og ingen af de adaptere, det prøvede, kunne vise billedet i vinduet. Meddelelsen fortsætter med en liste over, hvad der blev prøvet, og hvad der blev sprunget over.

**Årsager.** En gammel eller manglende grafikdriver; et fjernskrivebord eller en virtuel maskine uden GPU; en driver, der kun virker med én grafikbackend.

**Løsning.**
1. Opdatér grafikdriveren, og start appen igen.
2. Vælg en backend: start CamCraft med `--gpu-backend dx12`, `metal`, `vulkan` eller `gl`, eller sæt miljøvariablen `CAMCRAFT_GPU_BACKEND` til en af dem. Flaget har forrang frem for variablen.
3. Hvis det forkerte kort bruges, så angiv det kort, du vil have, med `--gpu <part of its name>` (eller `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Betydning.** Den backend, du bad om, er ikke en af de fire. CamCraft afviser den og nævner dens navn i stedet for i stilhed at vælge en anden.

**Løsning.** Ret stavningen i `--gpu-backend` eller `CAMCRAFT_GPU_BACKEND`. Et flag uden værdi (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) afvises på samme måde: giv det en værdi.

## Skrivebordet fryser eller genstarter, når CamCraft åbnes (Linux, to GPU'er)

**Betydning.** Du har mere end ét grafikkort, og CamCraft tegnede sit vindue på et dedikeret kort, der ikke har nogen skærm tilsluttet, mens dine skærme sidder på det andet kort (ofte det, der er indbygget i processoren). Nogle Wayland-skrivebordsmiljøer kan ikke modtage billedet fra et kort, der ikke driver nogen skærm. Det er set med KDE Plasma 6.8 og et Intel Arc-kort i en stationær computer: skrivebordsmiljøet logger `Vulkan device lost` og kan gå ned, hvilket lukker alle åbne vinduer. Andre programmer på det samme kort gør det samme, for eksempel `vkcube`, så årsagen er skrivebordsmiljøet og grafikdriveren, ikke CamCraft.

Loggen (`camcraft.log`) angiver, hvilket kort der blev brugt. Når der var et andet kort til rådighed, indeholder den også en linje, der starter med `gpu: drawing on the discrete`.

**Løsning.** Vælg det kort, dine skærme er tilsluttet:
1. Start CamCraft med `--gpu <part of its name>`, for eksempel `--gpu "UHD Graphics 630"`, eller sæt `CAMCRAFT_GPU` til den samme tekst. Navnene står i loggens `gpu: seen`-linjer.
2. Eller kør det gennem X11 i stedet for Wayland, så det dedikerede kort fortsat bruges: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU-beregning falder tilbage til CPU'en

Loggen kan melde `uncaptured GPU error` eller `GPU compute device lost`. Den delte beregningsenhed forbliver derefter deaktiveret, så længe processen kører. CamCraft gemmer den første fejlårsag, logger den én gang og bruger CPU-vejen til senere beregninger af snit i råemnet. Det genskaber ikke den fejlede beregningsenhed gentagne gange.

Hvis du vil starte med beregning deaktiveret, skal du sætte `CAMCRAFT_GPU_COMPUTE=off`, før du starter CamCraft. Det vælger ikke den adapter, der tegner vinduet. Et tilbagefald for beregningen er ikke en genoprettelse efter enhver fejl i grafikdriveren: hvis vinduet ikke kan tegnes, skal du bruge trinnene til fejlfinding af vinduet ovenfor. Tilbagefaldet til CPU'en omgår ikke verifikationen og fastslår ikke, at maskinen er sikker.

## Postprocessering

Alle disse vises i vinduet **Post refused**; der blev ikke skrevet noget til filen.

### `no operations to post`

**Betydning.** Dokumentet har ingen operation at skrive.

**Løsning.** Tilføj en operation, generér den derefter, og postprocessér igen.

### `no operations to post: every operation is suppressed`

**Betydning.** Der er operationer, men hver eneste er slået fra, så programmet ville være tomt.

**Løsning.** Ophæv undertrykkelsen af de operationer, der skal være i programmet.

### `<operation>: no toolpath yet - generate it first`

**Betydning.** Operationen blev aldrig genereret, så der er intet at postprocessere.

**Løsning.** Vælg operationen, klik på **Generate**, og postprocessér derefter igen.

### `<operation>: inputs moved since generation - regenerate before posting`

**Betydning.** Operationens værktøjsbane er forældet. Modellen, råemnet, værktøjet, nulpunktforskydningen eller operationens egne indstillinger er ændret, efter at den blev genereret. Operationssiden viser den samme tilstand som `Stale` med årsagen.

**Løsning.** Vælg operationen, og klik på **Generate**. Hvis du vil finde alle forældede operationer, så se efter `Stale` på operationssiderne. Et værktøj med samme navn, der indlæses fra en værktøjsbiblioteksfil, gør også de operationer, der bruger det, forældede: generér dem igen.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Betydning.** Det værktøj, operationen blev bygget med, er slettet, er ikke længere et værktøj eller kan ikke lave snit i denne type operation (meddelelsen nævner, hvad operationen kræver). Det ville ikke hjælpe at generere igen, så postprocesseringen blokeres, og meddelelsen nævner navnet.

**Løsning.** Åbn operationen, vælg et egnet værktøj på dens fane Geometry (eller tilføj værktøjet igen), og klik på **Generate** igen.

### `<operation>: tool <n> is not in the library`

**Betydning.** Operationens værktøjsnummer findes ikke i dokumentets værktøjsbibliotek.

**Løsning.** Tilføj værktøjet, eller vælg et andet til operationen, og generér derefter igen.

### `post blocked - <operation>: <n> warning(s): ...`

**Betydning.** Operationens egne kontroller har fundet noget usikkert i dens værktøjsbane. De markerede bevægelser er fremhævet i viewporten. Rækkerne nedenfor forklarer de almindelige advarsler.

**Løsning.** Læs advarslerne, ret den indstilling eller geometri, som hver af dem nævner, og generér igen.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Betydning.** Simuleringen af hele programmet fandt materiale fjernet fra maskindelen i et antal gitterceller med den største dybde og stedet.

**Årsager.** Et sletmål, der er for lille eller negativt; et værktøj, der er for stort til et hjørne; råemne eller model, der er placeret forkert i forhold til hinanden; en værktøjsbane fra en tidligere operation, der laver snit ind i den færdige overflade.

**Løsning.**
1. Kør **Simulate** og **Deviate** for at se, hvor det er.
2. Ret den operation, der laver snittet der (kontrollér dens sletmål, værktøj og dybder), og generér den igen.
3. Postprocessér igen.

### `stock sim did not judge this program: ...`

**Betydning.** Råemnesimuleringen kunne ikke kontrollere programmet, så CamCraft kan ikke sige, at det er sikkert. Når heller ingen anden kontrol dækker operationerne, afvises postprocesseringen i stedet for at blive godkendt uden vurdering.

**Løsning.** Læs årsagen efter kolonet. Typiske årsager er manglende råemne (se punktet `no stock yet` nedenfor) eller en operation uden et nyt resultat: angiv råemnet, generér de nævnte operationer igen, og postprocessér igen.

### `<operation> carries no generator-time verify verdict`

**Betydning.** Operationens værktøjsbane blev genereret uden den sikkerhedskontrol, der køres ved generering, så intet har vurderet den.

**Løsning.** Generér operationen igen.

## Operationer bliver forældede efter en opdatering

En ny build kan rette en defekt i en værktøjsbanegenerator. Når en sådan rettelse ændrer værktøjsbanen, vises hver cachelagret værktøjsbane, som et projekt har gemt før rettelsen, som forældet én gang. Generér disse operationer igen, før du postprocesserer. En gammel, forkert bevægelse kan så aldrig blive postprocesseret i stilhed.

## Verify-advarsler (kollisioner)

Disse vises på operationssiden og i viewporten og blokerer postprocesseringen.

### `shank/holder at move <n> collides with the uncut stock` (eller `... the part or an island`)

**Betydning.** Værktøjets skaft eller holder når ind i materiale ved den bevægelse: værktøjet er for kort til dybden, eller holderen er for bred til pladsen.

**Løsning.** Brug et længere værktøj eller mere udhæng (**Tools**, værktøjets holder og længde), en slankere holder eller en mindre skæredybde, og generér igen.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Betydning.** Holderen kommer tættere på maskindelen eller det uskårne råemne, end dens sikkerhedsafstand tillader.

**Løsning.** Den samme som ovenfor: mere udhæng eller en mindre holder.

NC-simuleringen af et eksternt program (et program, som CamCraft ikke har genereret) læser også værktøjet, som det er monteret: dets udhæng, dets tegnede hals og dets holderkrop, vurderet mod maskindelen, ikke en simpel cylinder. En krave på holderen, der rammer maskindelen i et sådant program, rapporteres derfor som et fund på holderkroppen i simuleringen og passerer ikke uden melding.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Betydning.** En hurtig bevægelse ville gå gennem råemnet i stedet for over det. Bevægelsen er under sikkerhedsafstandsplanet, eller den er i sikkerhedsafstandsplanet, og selve planet ligger inde i råemnet. I det andet tilfælde har operationen også bemærkningen `Clearance in stock: ...` med højderne.

**Løsning.** Hæv sikkerhedsafstandshøjden på operationens Heights-fane til råemnets top eller derover, og generér igen. Planfræsning af råemnet ned i en tidligere operation løser ikke problemet med et sikkerhedsafstandsplan, der ligger inde i råemnet: operationens første bevægelse skal stadig gå fri af råemnet, som det var ved starten (se afsnittet om den første ilgang nedenfor).

NC-simuleringen af et postprocesseret eller eksternt program tager snittene i råemnet i programmets rækkefølge og vurderer hver ilgang mod det råemne, som de tidligere bevægelser efterlader, så en ilgang ind i råemne, der endnu ikke er skåret væk, findes også dér. En ilgang, som kontrollen ikke kunne nå inden for sit budget, meldes som "rapid move <n> was not judged (station budget spent)" (ilgangen blev ikke vurderet, stationsbudgettet er brugt op). Det betyder ikke, at den er godkendt.

### `tool meets the part on rapid move <n>`

**Betydning.** Værktøjet, dets skaft eller dets holder rører den færdige maskindel ved en hurtig bevægelse. Bevægelsen kan være et løft eller en nedkørsel, ikke kun en tværgående bevægelse. Dette er ikke meddelelsen om råemnet ovenfor: sikkerhedsafstandsplanet kan være korrekt. Diagnostikken viser ilgangene mod maskindelen i deres egen gruppe, adskilt fra ilgangene mod råemnet, hver med sit bevægelsesnummer. MCP `verify` rapporterer typen `rapid_in_part`. Fundet blokerer postprocesseringen.

**Løsning.** Vælg den nævnte bevægelse i viewporten. Flyt indkørslen eller forbindelsesbevægelsen væk fra maskindelen, hæv højden for tilbagekørsel eller sikkerhedsafstand, eller brug en kortere eller slankere værktøjsenhed. Generér derefter igen.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Betydning.** Efter et værktøjsskift ved maskinen ikke, hvor værktøjet står hen over bordet. Den kører først op eller ned til sikkerhedsafstandshøjden og derefter hen til operationens start i den højde. Den bevægelse kan passere hen over enhver del af råemnet eller enhver emneholder. (Haas-postprocessoren kører i stedet op til maskinens sikre højde, når maskinfilen angiver en, og kører ned ved operationens start. Kontrollen er den samme.) Her er sikkerhedsafstandshøjden `Z<h>` lavere end toppen af råemnet eller af en emneholder (`Z<t>`), så bevægelsen kunne køre ind i det. Kontrollen læser hele råemnet, som det var ved starten, og alle emneholdere i opspændingen, uanset hvor de står, fordi det sted, værktøjet kommer fra, ikke er kendt. Ved en vippet (3+2) operation måles højderne langs det vippede værktøj fra det vippede plans referencepunkt.

**Løsning.** Hæv sikkerhedsafstandshøjden på operationens Heights-fane til over `Z<t>`, og generér igen. Dette gælder også for en operation i en lomme, hvor en tidligere operation allerede har taget sit snit: dens sikkerhedsafstandshøjde skal stadig gå fri af råemnets top, som den var ved starten, og toppen af hver emneholder.

Postprocessering og **Verify** udfører denne kontrol igen mod emneholderne og råemnet, som de står nu, uden en ny generering. En emneholder, som du tilføjer eller hæver efter Generate, fanges ved postprocesseringen, og en emneholder, som du flytter fri af den første bevægelse, tilbageholder den ikke længere. Hvor den nye læsning ikke kan gennemføres eller ikke kan vurdere maskinbordet, bliver vurderingerne fra den seneste Generate stående, og postlinjen siger det. Operationssiden viser vurderingen fra den seneste Generate, indtil operationen genereres igen.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Betydning.** Den samme kontrol som i punktet ovenfor, ved en vippet (3+2) operation. Højderne måles langs det vippede værktøj. `<h>` er sikkerhedsafstandshøjden, som operationen angiver den, og `<t>` er det højeste hjørne på råemnet eller på en emneholder, målt på samme måde. Det højeste hjørne er på den side, som vipningen løfter, så det kan være højere end råemnets top, når råemnet står oprejst.

**Løsning.** Hæv sikkerhedsafstandshøjden på operationens Heights-fane med mindst `<d>` mm, og generér igen.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Betydning.** Værktøjet, holderen eller en ilgang rammer en maskinskruestik, et spændejern eller en anden emneholder i opspændingen. Kontrollen bruger værktøjet, som det er monteret: udhænget, den tegnede hals og holderkroppen. NC-simuleringen af et postprocesseret program vurderer den samme monterede form mod emneholderne.

**Løsning.** Flyt emneholderen, eller ændr dens størrelse på opspændingens Fixtures-side, eller ændr operationen, så den går fri (et længere værktøj, en anden tilkørsel), og generér igen.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Betydning.** Opspændingen har emneopspænding, og kontrollen mod emneholdere kørte uden spindelhuset, fordi maskinfilen ikke angiver nogen størrelse for det (eller der er ikke monteret nogen maskine: linjen siger da "no machine is mounted" (ingen maskine er monteret)). Værktøjet, skaftet og holderen blev kontrolleret. CamCraft antager aldrig en størrelse på spindelhuset. Verifikationsrapporten og NC-simuleringen giver begge denne linje. Det er en "not judged"-linje (ikke vurderet), ikke en godkendelse.

**Løsning.** Angiv spindellegemets diameter og længde på maskinens hoved (`body_diameter` og `body_length` i `.mch`-filen), eller montér en maskine, der angiver dem, og verificér igen. Kontrollér indtil da sikkerhedsafstanden mellem spindelhuset og emneopspændingen ved maskinen.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Betydning.** Opspændingen har emneopspænding, og maskinfilen angiver kun spindelnæsen (`body_nose_only: true`). Kontrollen mod emneholdere vurderede værktøjet, skaftet, holderen og næsen, men ikke det bredere spindelhoved over næsen. Filerne til Tormach PCNC 770 og PCNC 1100 giver denne linje: Tormach offentliggør størrelsen på deres spindelnæse, men ikke hovedets fulde form. Det er en "not judged"-linje (ikke vurderet), ikke en godkendelse.

**Løsning.** Kontrollér ved maskinen sikkerhedsafstanden mellem spindelhovedet og høj emneopspænding. Hvis du kender formen på dit spindelhoved, så angiv et legeme, der indeholder det, i din egen kopi af maskinfilen, og fjern `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Betydning.** Envelope-verifikatoren kontrollerede lige, oprette skærende bevægelser med flad skaftfræser eller hjørneradiusfræser mod modellens massive emne for indhak (buede eller vippede bevægelser regnes for en sikkerheds skyld som indhak), men den målte ikke restmaterialet for disse fræsere. Den måler det for en 3D Finish Waterline ved dens angivne skæredybde (Stepdown); du ser stadig denne advarsel dér, når modellen har flere flader, end kontrollen tager stikprøver af, eller en flade, der vender nedad inden for niveauerne. MCP `verify` rapporterer dette som typen `rest_unjudged`.

**Løsning.** Da umålt restmateriale aldrig behandles som nul, tilbageholder denne advarsel postprocesseringen. Brug en kuglefræser til færdigbearbejdning med Envelope-operationer, eller kontrollér operationens tilstand og værktøjstypen før postprocessering.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Betydning.** En 3D Finish Waterline med en flad skaftfræser eller hjørneradiusfræser efterlader materiale, som fræseren ikke kan nå: hvis den blev stillet, så den rørte modellen dér, ville den skære ind i en naboflade. Den sædvanlige årsag er et indvendigt hjørne med en mindre radius end værktøjets. Tallet er det største efterladte materiale, målt ud fra denne operations snit. MCP `verify` rapporterer dette som typen `rest_unformed`.

**Løsning.** Advarslen tilbageholder postprocesseringen, også når en senere operation ville tage hjørnet. Brug et værktøj, hvis radius ikke er større end hjørnets.

## Maskinens grænser

### `machine <name>: <n> limit problem(s): ...`

**Betydning.** Programmet kræver mere, end den monterede maskine angiver, at den kan. Hvert problem nævnes. To, du ofte vil se:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (eller `below`): spindelomdrejningstallet er uden for maskinens område.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: en bevægelse går ud over enden af en akse.

**Årsager.** Programmet er virkelig uden for maskinens område, eller tallet i maskinfilen er forkert.

**Løsning.**
1. Ved rpm skal du ændre operationens spindelomdrejningstal (eller værktøjets).
2. Ved en vandring skal du flytte nulpunktforskydningen eller maskindelen, så bevægelsen holder sig inden for vandringen, eller vælge en anden maskine.
3. Hvis tallet i maskinfilen er forkert, så ret det i maskineditoren efter maskinens manual.

## Råemne, opspændinger og emneholdere

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Betydning.** Operationen skal bruge et råemne at beregne ud fra, og opspændingen har ikke noget.

**Løsning.** Gå til Setup > Stock, og definér råemnet (se [Opspændinger](@/guide/set-up/setups.md)), og generér derefter igen. Dialogen for maskinskruestikken siger det samme med andre ord: en maskinskruestik griber om råemnet, ikke om den importerede model.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Betydning.** Der er overlapning mellem maskinskruestikken og råemnet, så maskinskruestikken kan ikke placeres.

**Løsning.** Flyt maskinskruestikken fri af råemnet (eller ret råemnets størrelse eller position på siden Stock), og placer den igen.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Betydning.** En 2D Pocket, 2D Adaptive eller 2D Offset med råemnet som kilde, der går rundt om det materiale i maskindelen, som skal bevares, kan ikke placere fræseren noget sted i råemnestrimlen, når der er taget højde for områdeindstillingerne og sletmålet. Ved et rektangulært bånd mellem råemne og maskindel indeholder meddelelsen `(minimum side width <w>)`; ved buede bånd, konkave bånd eller bånd med flere øer udelades den bredde. Alle længder er i dokumentets enheder.

**Løsning.** Brug et mindre værktøj, øg råemnets overmål under Setup > Stock (opspændingens råemne), reducer sletmålet, eller skær i stedet ydersiden af maskindelen med et snit i konturoperationen **2D Contour**.

## Værktøjer

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Betydning.** Et drejeværktøj har ingen orientering for skæreplatten, så CamCraft kan ikke afgøre, hvilket hjørne der er målt ind.

**Løsning.** Åbn værktøjet i værktøjseditoren, og sæt dets drejeorientering til det tal fra 1 til 9, der passer til skæreplatten.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Betydning.** Den værktøjsholder, du tegnede, importerede eller valgte fra biblioteket, blev ikke accepteret. Årsagen følger. For en værktøjsholder fra biblioteket kan den være `a Ø<d> mm shank does not fit - the holder takes <sizes>` eller `there is no holder '<name>' in the holder library`; for et værktøjslegeme `the tool body reaches into the flutes`.

**Løsning.** Vælg en værktøjsholder, der passer til værktøjets skaft, eller ret profilen, så den begynder ved enden af skaftet, og anvend den igen. Værktøjet beholder sin holdercylinder, indtil en profil er accepteret.

## Programmet skrives ikke

### `cannot write <path>: <reason>`

**Betydning.** NC-programmet kunne ikke gemmes på det sted, du valgte. Intet blev postprocesseret.

**Årsager.** Mappen findes ikke eller er skrivebeskyttet, filen er åben i et andet program, eller disken er fuld.

**Løsning.** Luk filen der, hvor den ellers er åben, vælg en mappe, du kan skrive til, og postprocesser igen.

### `<operation>: no post resolved for its setup`

**Betydning.** Operationens opspænding har ingen postprocessor.

**Løsning.** Åbn opspændingens side Post, og vælg en indbygget postprocessor, eller indlæs et `.cps`-postscript med **Load post (.cps)**.

## Import af en model

### `file is empty`

**Betydning.** Den fil, du valgte, har intet indhold.

**Løsning.** Eksporter modellen igen fra dit CAD-program, og importer den nye fil.

### `corrupt STL: <reason>` (også `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Betydning.** Filen kunne ikke læses som det format, dens filtype angiver. Årsagen efter kolonet fortæller, hvor det gik galt. Intet blev importeret.

**Årsager.** En fil, der er blevet afkortet af en mislykket kopiering eller download; en fil, der er omdøbt til en anden filtype; en eksport, der har skrevet noget andet end en model.

**Løsning.** Eksporter igen fra CAD-programmet, og kontroller, at filen kan åbnes dér.

### `STEP model not meshed: <reason>`

**Betydning.** STEP-filen blev læst, men CamCraft kunne ikke lave et gitter af et af legemerne, som holder sig inden for importtolerancen. Årsagen nævner legemet, og hvad der stoppede gitteret. Intet blev importeret: et gitter, der ikke overholder sin tolerance, bruges aldrig til en værktøjsbane.

**Årsager.** Oftest en begrænsning i gittergeneratoren, ikke en fejl i filen. For eksempel siger `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm`, at gittergeneratoren holdt op med at forfine flade 0, mens dens trekanter stadig lå 0.27 mm fra overfladen, og importen kræver 0.005 mm. Andre årsager nævner et legeme, der er for stort til tolerancen, eller et gitter, der ikke lukker.

**Løsning.** For en flade eller en kant, der var `capped`, skal du eksportere den overflade eller kurve igen i en enklere form (for eksempel som en B-spline af grad 3) eller importere en STL af maskindelen. Ved de andre årsager skal du eksportere modellen igen eller importere en STL.

### Underopdeling af STEP-kurve afvist

**Betydning.** En kant eller en sweep-kurve er diskontinuert, giver ikke-endelige punkter eller overskrider det begrænsede budget for evalueringer. Meddelelsen nævner kanten og skallen eller sweep-fladen. CamCraft stopper den import i stedet for at bruge ubegrænset tid på at underopdele den.

**Løsning.** Reparer eller eksporter kildegeometrien igen. En samlet knude i en B-spline kan være gyldig; et reelt spring kan ikke gøres sikkert med en grov tolerance.

En skal, der anfører den samme flade mere end én gang, afvises, når skallen læses, før nogen flade får dannet et gitter. Meddelelsen nævner fladen, for eksempel "face #53 is used twice". Ret kildemodellen; gør ikke en tolerance grovere for at komme forbi den.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Betydning.** En bemærkning, ikke en afvisning. En overflademodel (en åben model af sammensatte flader, ikke et lukket massivt emne) har to flader, hvis åbne kanter løber side om side, men ikke er samlet: en revne inde i overflademodellen. Bemærkningen nævner hvert par af flader én gang (de første otte, derefter "and N more") og det bredeste mellemrum. Overflademodellen importeres som før. En meget stor overflademodel får i stedet "the free edges of the sheet were not checked for gaps between its faces".

**Løsning.** Hvis revnen har betydning for værktøjsbanen, skal du sy de flader sammen i CAD-programmet og importere filen igen.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Betydning.** Et massivt emne kunne ikke få dannet et lukket gitter, og CamCraft kunne ikke nævne de flader, der forbliver åbne. Programmet afviser importen i stedet for at levere en model med et hul, som ingen meddelelse peger på.

**Løsning.** Reparer eller eksporter det massive emne igen i CAD-programmet.

### STEP-import afvist på grund af et hjørnepunkt, der ligger ved siden af sine kanter

**Betydning.** Efter healing har det massive emne stadig et mellemrum ved et endepunkt, der er større end importgrænsen. Grænsen er 0.001 mm, når filen ikke angiver nogen tolerance; en fil, der angiver en, får den tolerance, inden for 0.001 til 0.01 mm. Afvisningen oplyser den grænse, der blev brugt, og angiver mellemrummet og koordinaterne i millimeter til hjørnepunktet med det største mellemrum, for eksempel `vertex (40.000000, 40.000000, 60.500000) mm`, så du kan finde det i CAD-programmet.

**Løsning.** Reparer eller eksporter modellen igen ved det hjørnepunkt.

Nogle filer læses med færre problemer end før. Et massivt emne afvises ikke længere, når kernen afslutter en konstrueret kurve på en flade en afrundingsafvigelse før fladens kant (en ellipsekant fra Fusion på en hjørneradius). En fil, hvis buede kanter ligger ved siden af deres overflader, og som angiver en tolerance, kan få dannet gitteret en gang mere med en grovere tolerance end den ønskede, så vidt mellemrummene ved dens kanter tillader det. Den model har reduceret nøjagtighed, og kontrollerne behandler den derefter; en fil, der heller ikke da kan få dannet et gitter, afvises, og meddelelsen nævner den ønskede tolerance. Annullering af en STEP-indlæsning stopper nu også midt i kurvedannelsen for en flade med mange kanter.

### modellen '<model>' blev `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Betydning.** Modellen blev indlæst til inspektion, men en lukket STEP-skal mangler vægge efter gitterdannelsen. Modelsiden og importstatus nævner hullet. Alle operationer på modellen afvises ved postprocesseringen, fordi man ikke kan stole på nogen kontrol mod den for, om værktøjet skærer ind i modellen.

**Løsning.** Eksporter modellen igen, eller importer en fejlfri STL. Et højere facetbudget afhjælper grove overflader, ikke disse manglende vægge. Import af værktøjslegemer og emneholdere afviser stadig sådanne skaller i stedet for at indlæse dem ufuldstændige.

### `unsupported file type: <ext>`

**Betydning.** CamCraft læser STEP-, STL- og OBJ-filer; denne filtype er ingen af dem.

**Løsning.** Eksporter modellen som STEP (bedst, da det bevarer nøjagtige overflader), STL eller OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Betydning.** IGES-filer (`.iges`, `.igs`) og native CAD-filer (for eksempel `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) afvises med en meddelelse, der nævner dem ved navn: CamCraft har ingen indlæser til dem. Desktopprogrammet har en række **cadmpeg program** i **Settings > Tools and import** (værktøjer og import) til en konverter fra native filer til STEP, men endnu konverteres intet nativt format gennem den. I browserversionen afvises de samme filer, før importen starter.

**Løsning.** Eksporter modellen igen fra dit CAD-program som STEP.

### `model exceeds the import limit`

**Betydning.** Modellen har flere facetter, end en import må indeholde.

**Løsning.** Eksporter et grovere gitter eller en STEP-fil (den opdeles i trekanter inden for et budget ved import).

### `imported mesh contains non-finite coordinates`

**Betydning.** Filen indeholder en koordinat, der ikke er et tal, så man kan ikke stole på modellen.

**Løsning.** Reparer eller eksporter modellen igen i CAD-programmet.

### `the STEP file states no length unit`

**Betydning.** STEP-filen har ingen længdeenhed i sine enhedskontekster. CamCraft læser ikke modellen i en gættet enhed, fordi et forkert gæt gør maskindelen 25.4 gange for stor eller for lille.

**Løsning.** I desktopprogrammet skal du vælge enheden i spørgsmålet **Length unit**, som importen viser. Et script eller en MCP-klient importerer filen igen med `units` sat til `"mm"` eller `"in"`. For en værktøjsholder eller en emneholder skal du eksportere filen igen med enheden angivet. CamCraft gemmer ikke svaret: næste import af filen, herunder den import, der følger efter en ændring i en sammenkædet fil, spørger igen.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Betydning.** En STEP-fil erklærer mere end én længdeenhed, og de er ikke ens. CamCraft afviser filen i stedet for at gætte på skalaen for din maskindel.

**Løsning.** Eksporter STEP-filen igen med en enkelt længdeenhed. En fil i tommer, der ankommer 25.4 gange for lille eller for stor, er eksporteret uden en angivet enhed: kontroller størrelsen på modelsiden, og eksporter igen i millimeter.

### Et bearbejdningsgitter afvises eller forsøges igen

Et bearbejdningsgitter er den overflade, som kontrollerne for utilsigtet indskæring læser. Hvis dets målte afvigelse fra modellen overskrider den ønskede tolerance, prøver CamCraft én gang til med den halve korde, beholder alle godkendelseskontroller og registrerer den finere korde i gitterrapporten. Afvigelsen på spline- og omdrejningsflader måles ved ortogonal projektion, og grænsen dækker overfladen mellem samplingspunkterne, ikke kun selve samplingspunkterne. Et gitter, hvis grænse stadig overskrider tolerancen, afvises, og meddelelsen nævner det ved navn. Eksportér en model med enklere flader igen, eller acceptér kun en løsere tolerance, hvis maskindelen tillader det.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Betydning.** STEP-modellen blev tesselleret grovere end den sædvanlige grænse for at holde sig inden for facetbudgettet, og det står på modelsiden.

**Løsning.** Hvis du har brug for strengere kontroller, skal du hæve **STEP facet budget** på modelsiden og importere igen. Hvor en flade ramte evalueringsgrænsen for forfining, eller hvor en krum flade ikke kunne måles, hjælper et større budget ikke: eksportér modellen igen, eller importér en STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Betydning.** Operationens sikkerhedskontroller kræver en finere model end den importerede, så postprocesseringen blokeres i stedet for at blive godkendt uden vurdering. En beslægtet form slutter med `imported too coarsely to verify; re-import with a larger STEP facet budget`. To andre former nævner deres årsag: `imported too coarsely to verify because a face hit the refinement evaluation cap` og `imported too coarsely to verify because a curved face could not be measured`. Årsagen bevares sammen med modellen gennem redigeringer, fortryd og projektfilen.

**Løsning.** Gør, hvad meddelelsen siger. For den generelle form skal du importere modellen igen med et større **STEP facet budget** og derefter generere igen. Ved evalueringsgrænsen eller en umålt krum flade hjælper et større budget ikke: eksportér modellen igen fra dit CAD-program, eller importér en STL, og generér derefter igen.

## Drejning

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Betydning.** En drejeoperation har fået et værktøj, der ikke er en skæreplatte til drejning. Den samme ordlyd begynder for Profile Rough, Profile Finish, Chamfering, Taper Turning og Multi-Pass Turning.

**Løsning.** Vælg en skæreplatte til drejning på operationens Geometry-fane.

### `the part's axis of revolution is not the lathe spindle: ...`

**Betydning.** Maskindelen hælder eller sidder forskudt fra spindlens centerlinje, så hvis den drejes som postprocesseret, ville snittet give en konus eller en excentrisk form. Meddelelsen angiver hældningen og forskydningen.

**Løsning.** Ret maskindelens akse ind efter verdens Z-akse, og flyt nulpunktforskydningen ind på spindlen, som meddelelsen siger, og generér derefter igen.

### `a Plasma Profile operation cannot be posted through a lathe post` (også Probe)

**Betydning.** En drejepostprocessor roterer emnet med værktøjets omdrejningstal; en operation, der ikke drejes, ville blive skrevet forkert. En meddelelse, der begynder med `a <kind> operation would be posted on the work spindle`, er den samme afvisning for en fræsningsoperation.

**Løsning.** Postprocessér den gennem postprocessoren til dens egen maskine, bearbejd den med drevne værktøjer på C-aksen, hvor maskinen har det, eller undertryk operationen.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Betydning.** Operationens værktøj er ikke en brænder.

**Løsning.** Vælg et brænderværktøj; dets diameter er bredden af snitfugen.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Betydning.** En plasmaoperation har ingen værktøjsbane, så kontrollerne af snitrækkefølge og snitfuge havde intet at vurdere.

**Løsning.** Vælg operationen, klik på **Generate**, og postprocessér derefter igen.

### `the 3D stock sim does not run for plasma`

**Betydning.** Ikke en fejl: rapporten siger, at en brænder vurderes efter plasmareglerne (snitrækkefølge, krydsning af snitfuge og lignende) og ikke af 3D-simuleringen af materialet.

**Løsning.** Ingen; hvis plasmareglerne afviser programmet, nævner postprocessoren problemet.

## Rapportér et problem eller anmod om en funktion

Åbn **Report an issue** på statusbjælken ved siden af **Debug info**. Indtast en kort titel, og vælg derefter **Report a bug** eller **Request a feature**. CamCraft åbner et forudfyldt GitHub-issue i din browser. Titlen, diagnoseoplysningerne og etiketten for fejl eller forbedring er udfyldt. Tilføj, hvad der skete, og trinnene, der genskaber det, og indsend derefter issuet i GitHub. At browseren åbnes, indsender det ikke for dig.

Den samme knap anmoder om et skærmbillede af hele programvinduet og kopierer det til udklipsholderen. Indsæt billedet i beskrivelsen af GitHub-issuet. Statuslinjen bekræfter kopieringen eller melder, at der ikke kom noget skærmbillede. Tjek først de åbne issues for at undgå en dublet. Hvis CamCraft ikke kan læse vinduesbilledet tilbage, siger statuslinjen det og bliver ikke stående ved kopiering. Den komplette tekstrapport bevares.

## Forbindelsesindstillinger for AI Chat

Åbn **AI Chat** fra **View > Panels**. Vælg en **Provider** og en **Model**. Desktopversionerne understøtter Anthropic, OpenAI (ChatGPT-modeller), Gemini og Ollama. Alle lokale forudindstillinger i panelet bruger Ollama. Panelet har intet felt til endepunktet. Om andre kørselsmiljøer og eksterne agenter, se [AI-vejledningen](../../automate/ai/). Cloudnøgler hentes først fra `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` eller `GEMINI_API_KEY`, derefter fra operativsystemets nøglering. Brug **Set API key...** i panelet til at gemme en nøgle i operativsystemets nøglering; nøgler gemmes ikke i projektet eller i præferencerne.

**Offline only** (i **Settings > AI**) huskes mellem kørslerne og tillader kun loopback-endepunkter på denne computer. Slå den fra for at bruge en cloududbyder. Et ikke-lokalt endepunkt med almindelig HTTP afvises. Dette er en kort henvisning om forbindelsen; se [AI-vejledningen](../../automate/ai/) for alle trinnene i konfigurationen.

## Endnu ikke dækket

Afvisninger for trådgnist og sænkgnist er ikke på denne side endnu. Hvis du møder en meddelelse, der ikke står her, så [rapportér den](https://github.com/NeoTech/Camcraft/issues) med teksten og, hvis du kan, projektfilen.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
