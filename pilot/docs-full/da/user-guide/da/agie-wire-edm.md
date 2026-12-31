> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Postprocessér et Agie Classic Cut 2S-job

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

CamCraft skriver den nominelle kontur, ressourcemanifestet og emnescriptet direkte. Jobbet åbnes med nul erosionstrin. Det anmoder om koldarbejdsstål (materiale 0001), Berco Cut-tråd på 0.25 mm og en ønsket slutoverflade på Ra 0.30 µm. Kontrollér den gældende arbejdsteknologi på den installerede styring, før du tildeler nogen snittrin. Styringen beregner forskydningerne og trimsnittene. CamCrafts forhåndsvisning af trådcentrum bruger et repræsentativt gnistgab til færdigbearbejdning på 0.005 mm.

## Postprocessér fra arbejdsområdet Wire EDM

1. Montér **AGIECUT Classic 2S (template)** som opspændingens maskine. Åbn **EDM** i maskineditoren, og tilføj en betingelse med ID **AGIE_QN2**, rollen **rough**, tråddiameter **0.25 mm** og gnistgab til forhåndsvisning **0.005 mm**. Anvend denne ændring på den monterede maskine. Vælg **Agie Wire EDM (AgieVision)** i vælgeren for postprocessorer.
2. Definér et aksejusteret rektangulært råemne på højst 350 × 250 mm set oppefra. Vælg en råemnetykkelse på 15, 20, 40 eller 80 mm. Råemnet og emnets nulpunkt skal tilsammen kunne være inden for dette område. Verificér det installerede emnenulpunkt og den tilgængelige aksevandring på Agie Control. CamCraft afviser profiler med en angivet vandringsgrænse i X eller Y, fordi forhåndsvisningen ikke kan kontrollere hele den bane, der ligger i styringen, mod den grænse. Placér emnets første, uroterede nulpunkt på toppen af råemnet. Dets XY-position bestemmer jobkoordinaterne.
3. Brug ét modelleret emne, og opret én **Wire Contour**. For to til ni stempler på det samme råemne skal du følge **Gruppér fastholdte stempler** nedenfor. For en matriceåbning skal du følge **Vælg en matriceåbning** nedenfor. For to åbninger i én plade skal du følge **Gruppér to matriceåbninger i én plade** nedenfor. For et stempel skal du vælge den komplette stempelmodel. Brug et stempel med lige sider, lodrette vægge og plane ender i råemnets planer. Skrå flader understøttes. Lad der være mindst 0.4 mm råemne rundt om den nominelle polygon. Spidse hjørner kan kræve mere råemne: postprocessoren kontrollerer også skæringen mellem de to forskudte fladelinjer og trådens overstrøgne område ved det hjørne. CamCraft kontrollerer hvert hjørne med den målte forskydning for grovsnittet ved den valgte råemnetykkelse. Råemnets margen omfatter trådradius på 0.125 mm. Nogle konturer med indadgående hjørner understøttes. Et snævert indvendigt hjørne afvises, hvis forskydningen for grovsnittet ved den valgte råemnetykkelse efterlader mere end 0.002 mm ved det nominelle hjørnepunkt. Korte segmenter og tætliggende flader afvises, hvis tilstødende baner for grovsnittet kan mødes. Stemplet skal have en lige udvendig flade, der gør det muligt for tilkørslen at blive helt på spildsiden. Yderligere legemer, valgte delprofiler, huller og trin afvises. Vælg en tråd på 0.25 mm og betingelsen **AGIE_QN2**. Sæt emnets planer til råemnets top og bund, og angiv, hvordan stemplet fastholdes. Indstillingen for fastholdelse bekræfter, at stemplet understøttes, når det frigøres. Hold tråden lodret. Konicitet, fire akser, udbrænding, eksplicitte trimsnit, holdetappe og modeller af emneholdere understøttes ikke.
4. Placér centrum af et forboret iføringshul på 2 mm til tråden i spildet. Hele hullet skal ligge inden for råemnet. Giv plads til en vinkelret tilkørsel til det indre af en lige flade med mindst 3 mm tilkørsel og mindst 3 mm lige flade på hver side af indkørslen. Generér operationen.
5. Åbn **Post**, vælg **One program**, og behold standardværdierne for de generelle postindstillinger. Under **Wire EDM technology** skal du sætte **Separation cut length (mm)** til **1.0**. For en lukket kontur lader værdien nul separationssnittet være uspecificeret og forhindrer postprocesseringen. For en åben afskæring, se **Postprocessér en lige åben afskæring**. Denne længde gælder for det separationssegment, som Agie Control genererer. Kontrollér dets position, trimsnit og frigørelsessekvens i styringens forhåndsvisning af jobbet. Angiv den overordnede mappe og et nyt **Job folder name** såsom `PUNCH40`. Brug op til otte store bogstaver eller cifre, der begynder med et bogstav. Postprocessoren udgiver hele mappen efter validering. Hvis du vil beholde et tidligere job, skal du give det nye et andet navn.

### Vælg en matriceåbning

Brug en 20 mm tyk plade, der bevares, med én gennemgående åbning, plane endeflader og lodrette vægge. Andre pladetykkelser afvises: styringen har kun kontrolleret matricecyklussen ved 20 mm. På fanen **Geometry** i Wire Contour skal du vælge **Edges** og dobbeltklikke på én kant af åbningens øvre rand for at tage hele randen, eller Ctrl+klikke eller Shift+klikke på dens forbundne kanter én for én. Sæt trådsiden til **Die**, og slå **Freed piece captured** til, når opspændingen holder det frigjorte udfaldsstykke. CamCraft sammenligner den valgte rand med pladens åbning i fuld højde. En blindlomme, en yderkant eller en ufuldstændig rand afvises.

De runde hjørner af et massivt emne (en STEP-model) skrives som buer. CamCraft læser hver bogen tilbage fra modellens gitter, som Wire Contour gør, og ISO-objektet har de samme `G03`-blokke som for en tegning af åbningen. Så gælder betingelserne i **Matriceåbning ud fra en DXF-kæde af linjer og buer**. Hvis buerne ikke kan skrives, bruger CamCraft facetterne som rette vægge, og en afvisning siger også, hvorfor buerne ikke blev skrevet.

En åbning af rette vægge skal være konveks. Styringen forskyder en matrice ind mod åbningens indre, så hvert hjørne i åbningen er et indvendigt hjørne i pladen. Et hjørne afvises, hvis forskydningen for grovsnittet i rækken for 20 mm (0.245 mm) efterlader mere end 0.002 mm ved det nominelle hjørnepunkt; det gælder hvert hjørne. Et retvinklet hjørne afvises. Facetterne i et gitter, som på de facetterede ender i eksemplet, godkendes, når de er lange nok til at holde deres grovsnit-hjørner adskilt. Lad der være mindst 0.4 mm plade og råemne mellem hver væg og råemnets kant.

Placér hele iføringshullet på 2 mm til tråden inden for åbningen. CamCraft kører ind i den nærmeste lige væg, der har mindst 3 mm tilkørsel fra hullet og mindst 3 mm lige væg på hver side af den vinkelrette indkørsel. Indkørselspunktet holder en afstand på mindst 0.4 mm til hver af de øvrige vægge. ISO-objektet angiver den nominelle åbning mod uret fra indkørslen, og opspændingsscriptet angiver matricesiden (`c_die`).

### Gruppér to matriceåbninger i én plade

Brug én plade, der bevares, med præcis to gennemgående åbninger, én opspænding, råemne på 20 mm og den samme trådbetingelse **AGIE_QN2** til begge operationer. Pladen skal være den eneste model, uden nogen indsat tegning. Opret én **Wire Contour** for hver åbning. Vælg den øvre rand på hver åbning, angiv dens eget iføringshul inden for åbningen, og bekræft fastholdelsen af dens udfaldsstykke. Hver åbning skal opfylde reglerne i **Vælg en matriceåbning** ovenfor. Lad der være en fri strimmel plade langs X eller Y mellem de to skæreområder. Skæreområdet for hvert arbejde omfatter åbningen, dens iføringshul, tilkørslen på 3 mm, det yderste hjørne for grovsnittet og trådradius på 0.125 mm. Generér begge operationer, og postprocessér til en ny jobmappe med et navn på op til syv tegn. CamCraft afviser et stempel og en matrice i samme gruppe, den samme åbning valgt to gange, en plade med et andet antal åbninger samt AGIE_BERCO_RA035.

Kør det originale eksempel med to åbninger fra projektets rodmappe.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Mappen `DUODI20` indeholder to ISO-filer, én SBR og én SBL. Det venstre arbejde `CUT1` får tråden ført i ved X−35.5 Y0. Det højre arbejde `CUT2` får tråden ført i ved X24.5 Y0. Begge arbejder angiver matricesiden (`c_die`) og henviser til én CCB030-kvalitet. Tildel TECCUT-rækken til hvert arbejde.

Ved offlinekontrollen på styringen viste hvert arbejde **Matrijs** og `CCB030[4]` efter TECCUT med forskydninger på 0.245, 0.155, 0.140 og 0.134 mm inde i dets åbning. Den formelle kontrol meldte ingen fejl. Plottet skar først hovedsnittet i begge åbninger, derefter de to separationssnit på 1 mm, derefter de tre trimsnit i `CUT1` og de tre trimsnit i `CUT2`. Ingen skærende bevægelse krydsede pladen mellem åbningerne. Understøt begge udfaldsstykker, før styringen frigør hver separationsstrækning. Kontrollér hver indadrettet forskydning og frigørelsen af begge udfaldsstykker i styringens forhåndsvisning, før du kører jobbet.

<a id="qn2-offsets-by-stock-thickness"></a>

### QN2-forskydninger efter råemnetykkelse

Agie Control beregnede disse forskydninger af trådcentrum på de lige udvendige flader af et syntetisk rektangulært stempel. Alle mål er i millimeter. AgieVision-jobbet sender nominel geometri. Teknologien, der ligger i styringen, anvender hver forskydning. Postgennemgangen nævner forskydningerne for den valgte tykkelse. Kontrollér dem i styringen før GRAFICHECK og FORMALCHECK.

| Råemnetykkelse | Grovsnit | Trimsnit 1 | Trimsnit 2 | Trimsnit 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Kontrollen af sikkerhedsafstanden runder forskydningen for grovsnittet plus trådradius op til den næste tiendedel millimeter. For disse fire tykkelser giver det 0.4 mm på en lige flade. Ved et spidst hjørne kontrollerer postprocessoren geringen for den pågældende tykkelse separat. Andre tykkelser afvises. De kræver deres egne målinger på styringen.

### Anmod om Ra 0.35 µm til ét stempel på 20 mm

Til ét lukket polygonstempel i 20 mm koldarbejdsstål kan du anmode om kvaliteten **CCB035** i stedet for CCB030. Tilføj en monteret maskinbetingelse med ID **AGIE_BERCO_RA035**, rollen **rough**, tråddiameteren **0.25 mm** og preview-spalten **0.005 mm**. Vælg **AGIE_BERCO_RA035** i betingelsesfeltet for Wire Contour. Projektfilen gemmer valget. Jobbet anmoder om **Ra 0.35**, **Te 1.50** og **Tkm 1.00** med hastighedsoptionen (**Snelheid** på styringen) sat og de to andre optioner deaktiveret. Jobbet aktiverer ingen teknologi: Efter import viser arbejdet **CCB035[0]**. Alle andre filer i jobbet er de samme som for CCB030.

På offline-styringen viser TECCUT-headeren for denne anmodning **TYPE:VS**, og TECCUT forvælger Ra 0.35-teknologien **`estbca25nsn060b035020`**. Identificér teknologien ved dette navn. Tallet i den første TECCUT-kolonne er en matchafstand, der ændrer sig med anmodningen; det er ikke et rækkenummer. Når denne teknologi er tildelt, har arbejdet **5 gennemløb** (hovedsnittet og fire efterskæringer) med disse forskydninger: **0.234, 0.189, 0.154, 0.139 og 0.129 mm**. Den sidste efterskæring kører i hovedsnittets retning og slutter på konturfladen. Hvis headeren, den forvalgte teknologi, antallet af gennemløb eller forskydningerne afviger, skal du stoppe og ikke lave noget snit. Ra er den anmodede værdi; kun et fysisk snit kan måle overfladen.

CamCraft afviser AGIE_BERCO_RA035 for andre råemnetykkelser, en matriceåbning, en åben afskæring, en stempelgruppe og en DXF-cirkel eller racetrack-form. Der skrives ingen fil. Brug AGIE_QN2 til disse job.

Kør `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` til en ny mappe `FINE20`.

### Anmod om Cobra Cut D 0.25 mm til ét 40 mm stempel

Til ét lukket polygonstempel i 40 mm koldarbejdsstål kan du bruge Cobra Cut D 0.25 mm tråd. Tilføj en monteret maskinbetingelse med rollen **rough**, tråddiameteren **0.25 mm** og preview-spalten **0.005 mm**, og vælg den i betingelsesfeltet for Wire Contour. Hver betingelse anmoder om sit eget kvalitetsnavn:

| Betingelse | Kvalitet | Anmodning | Gennemløb | Forskydninger i mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tre optioner deaktiveret | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tre optioner deaktiveret | 3 | 0.245, 0.165, 0.140 |

Emnet og arbejdet angiver begge tråden **Cobra Cut D 0.25**. Jobbet bevarer separationen på 1 mm. CamCraft bruger kvalitetens første forskydning til sine kontroller af grovgennemløbets sikkerhedsafstand. Forskydningerne stammer fra to syntetiske offline-job. De er bevægelsesværdier; kun en fysisk maskindel kan måle overfladen. Før du tildeler TECCUT, skal du kontrollere, at styringen viser Cobra Cut D 0.25, den anmodede kvalitet og antallet af gennemløb. Hvis noget af dette afviger, skal du stoppe og ikke lave noget snit.

CamCraft afviser AGIE_COBRA_RA030 og AGIE_COBRA_RA070 for andre råemnetykkelser, en matriceåbning, en åben afskæring, en stempelgruppe og en DXF-cirkel eller racetrack-form. Der skrives ingen fil.

## Prøv det syntetiske stempel

Kør det medfølgende script fra projektets rodmappe med et lokalt build af CamCraft desktop CLI.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Scriptet importerer et originalt rektangulært stempel på 40 × 20 × 20 mm, placerer det i et råemne på 80 × 60 × 20 mm og sætter trådningspunktet i X−30 Y0. Dets post-kald vælger separationssnittet med `options: {separationLengthMm: 1.0}`. Råemnets overside er Z0 i jobbet. Mappen `PUNCH40` indeholder den nominelle kontur i `PUNCH40.ISO`, dens importreference i `PUNCH40.SBR` og emnet, startpunktet og den anmodede kvalitet i `PUNCH40.SBL`. Eksisterende destinationer afvises. Redigér scriptets outputnavn for at lave et andet job.

For en skrå indkørsel skal du køre `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` med en ny destination `POLY20`. Dette femkantede stempel har en skrånende indkørselsflade i forholdet 3:4. Dets trådningshul i X−20.5 Y6 nærmer sig X−12.5 Y0 vinkelret på midten af denne flade.

Kør `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` for en indkørselsflade i forholdet 7:10. Jobbet `SLOPE20` beholder det borede hul i X−20.5 Y6. Dets vinkelrette indkørsel falder mellem ISO-koordinater med fem decimaler. CamCraft kan flytte indkørslen op til 0.00001 mm mod spildsiden og samtidig bevare tilkørslen, pladsen til separationen og grovgennemløbets sikkerhedsafstand. Begge job åbner med nul erosionstrin, ligesom det rektangulære job.

Kør `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` for en 20 mm bred og 1 mm dyb indadgående kærv. Jobbet `NOTCH20` kører ind i X−20 Y0 fra hullet i X−30 Y0. Kærvens nominelle spids ligger i X0 Y9. Jobbet åbner med nul erosionstrin, ligesom de andre job.

Kør `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` for en matriceåbning. Scriptet vælger hele den øvre rand på en plade på 60 × 60 × 20 mm i et råemne på 70 × 70 × 20 mm. Åbningen med 38 sider har lige vægge ved X±12.5 og facetterede halvcirkelformede ender. Jobbet `DIE20` kører ind i væggen i X−12.5 Y0 fra hullet i X−5.5 Y0. Det åbner med nul erosionstrin. Dets opspændingsscript er stempelopspændingen med matricesiden.

## Gruppér fastholdte stempler

Brug én opspænding med et 20 mm råemne og to til ni komplette modellerede stempler. Opret en **Wire Contour** for hvert stempel. Vælg stempelmodellen, trådsiden **Punch** og det samme trådværktøj og betingelsen **AGIE_QN2** for dem alle. Giv hver operation sit eget trådningshul, og bekræft fastholdelsen separat for hvert stempel. Hver model skal være stemplet for én operation. En anden model, en placeret tegning, en matriceåbning, en åben afskæring eller en tiende operation afvises.

Hold et frit bælte langs X eller Y mellem de komplette skæreområder for hvert par af stempler, også for to stempler, der ikke følger lige efter hinanden i programmet. Hvert stempels område omfatter det massive emne, trådningshullet, tilkørslen på 3 mm, det yderste grovhjørne fra 20 mm-rækken og trådradius på 0.125 mm. CamCraft afviser jobbet, når to områder ikke er adskilt, og meddelelsen angiver navnene på de to arbejder. Denne kontrol kan afvise nogle sikre indlejrede eller diagonale layouts.

Vælg et nyt jobnavn på op til syv bogstaver og cifre. Posten føjer ét ciffer til navnet for hvert ISO-objekt, for eksempel `PAIR201.ISO` og `PAIR202.ISO`. Den ene SBR viser alle ISO-objekter, og den ene SBL har én gruppe med arbejderne `CUT1`, `CUT2` og så videre i programrækkefølge. Alle arbejder bruger råemnets nulpunkt og den ene anmodede kvalitet. Hvert arbejde åbner med nul erosionstrin. Tildel TECCUT til hvert arbejde. Kontrollér i styringens preview profil- og separationsrækkefølgen og trådningshullet for hvert arbejde. Styringen kan gennemføre profilgennemløbene for alle stempler, før den starter deres separationssnit.

Kør det originale eksempel fra repositoriets rodmappe:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Det venstre rektangulære stempel starter i X-30 Y0. Det højre femsidede stempel starter i X1 Y0. Kopiér alle fire filer i mappen `PAIR20` sammen.

Eksemplet med tre stempler skriver et job `TRIO20` med fem filer. Gittereksemplet placerer ni rektangulære stempler med en deling på 32 mm på et råemne på 120 × 100 × 20 mm og skriver elleve filer i mappen `NINE20`. Hvert stempel starter 13 mm til venstre for sit centrum.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Postprocessér en lige åben afskæring

Brug 20 mm koldarbejdsstål, Berco Cut 0.25 mm og AGIE_QN2. Modellér det massive emne, der bevares, som ét prisme i fuld højde. Vælg den lige vægkant parallelt med X eller Y, der når modstående flader på det rektangulære råemne. Vælg i **Geometry** **Left** eller **Right**, så snitfugen ligger på spildsiden, når den valgte kæde gennemløbes. Fjern markeringen i **Start hole stated**. AgieVision-posten forlænger hver ende af det nominelle snit 4 mm ud i fri luft. Den bruger en separat vinkelret tilkørsel i hver ende.

Spænd begge de resulterende emner op uafhængigt af hinanden. Hold spændejernene fri af hele trådens bane, de 4 mm haler og begge 3 mm tilkørsler. Grovgennemløbet skærer det afskårne stykke fri før tre yderligere efterskæringer. Med kun en opfanger kan det afskårne stykke flytte sig. Centrér råemnet på midtpunkterne af de installerede X- og Y-vandringer. Bekræft i **Passes** **Both pieces clamped through all passes** og **Stock centered in installed XY travel**. Posten kontrollerer halerne i fri luft, tilkørselspunkterne, arbejdsemnets nulpunkt og trådens udstrækning mod den centrerede vandring på 350 × 250 mm. Den bruger grovforskydningen fra 20 mm-rækken (0.245 mm) plus trådradius på 0.125 mm. Brug en sikkerhedsafstand ved udløbet på 3.6 mm eller mindre.

Vælg **Agie Wire EDM (AgieVision)**, sæt **Separation cut length (mm)** til nul, og vælg en ny outputmappe. Styringen skifter kørselsretning hen over maskindelen fra det ene gennemløb til det næste. Efter TECCUT er de fire gennemløb i 20 mm-rækken forskudt 0.245, 0.155, 0.140 og 0.134 mm mod spildsiden. Gennemse den formelle kontrol og de fire plottede snitgennemløb før bearbejdningen.

Kør et af de to originale eksempler fra repositoriets rodmappe:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Eksemplerne vælger modsatte sider af et syntetisk råemne på 80 × 60 × 20 mm. Hvert eksempel skriver ét AgieVision-job med navnet `LOWER20` eller `UPPER20`. Hvert job åbner med nul erosionstrin og uden separationssnit. Det venstre job har siden `c_left`, og det højre job har `c_right`. Indkørselspunktet `stp1` og udkørselspunktet `stp2` ligger 4 mm uden for modstående råemneflader og 3 mm ude til spildsiden af linjen. Tildel den tilsvarende TECCUT-række på styringen før den formelle kontrol.

## Stempel ud fra en DXF-cirkel eller racetrack-form

Opret et kasseformet råemne med en tykkelse på 20 mm, importer én DXF-profil, og placer den oven på råemnet. Opret et lodret **Wire Contour**-stempel med fastholdelse. Vælg den lukkede kæde for stemplets omrids i **Geometry**. Kæden skal være én DXF-`CIRCLE` eller en stadionform af to rette linjer og to tangentielle halvcirkelformede `ARC`-elementer med samme radius. De lige sider skal være mindst 6 mm lange. Anden geometri i tegningen skal holde sig fri af snittet.

Generatoren og trådlovene bruger en polygon, der omslutter hver sand bue inden for 0.000025 mm. AgieVision-ISO-objektet har de nominelle buer: `G03`-blokke med de nøjagtige buecentre som inkrementelle `I`- og `J`-værdier. Styringen anvender sin egen trådforskydning. Opspændingsscriptet er det samme som for det modellerede stempel.

AgieVision-jobbet har disse begrænsninger:

- Stadionformen har lige sider parallelt med X eller Y. Placer trådiføringshullet mindst 3 mm uden for en lige side, med mindst 3 mm af den side på hver side af den vinkelrette indkørsel.
- Cirklen har en radius fra 6 til 15 mm. Placer trådiføringshullet på en vandret eller lodret radius, mindst 3 mm uden for cirklen. ISO-objektet starter i det punkt på cirklen og har to halvcirkler. Styringen udfører adskillelsen på 1 mm langs cirklen.
- Centrene, radiussen og bueenderne skal ligge på ISO-gitteret med fem decimaler.
- Råemnet skal have mindst 0.4 mm uden for hver bues yderpunkt, og hele hullet skal ligge inden for råemnet. Resten af tegningen skal holde sig uden for det samme område.

Matriceåbninger med buer, andre råemnehøjder og grupper afvises. Kør de originale eksempler fra repository-roden, hvert med en ny destination:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

`RACE20`-jobbet har en R10-stadionform, der er flyttet og drejet 90 grader, med endebuernes centre i X−6 Y1 og X10 Y1. `CIRCLE20`-jobbet har en R10-cirkel med hullet i X−17 Y0. `NORTH15`-jobbet har en R15-cirkel med hullet i X0 Y22.

## Stempel ud fra en konveks DXF-sløjfe af tangentielle linjer og buer

En lukket DXF-kæde af `LINE`- og `ARC`-elementer, som ikke er en cirkel eller en stadionform, kan også være et stempel. Vælg kæden som for en stadionform. Disse betingelser gælder:

- Hver samling skal være tangentiel, og sløjfen skal være konveks: hver bue drejer mod uret rundt om stemplet, højst 180 grader. Buerne kan have forskellige radier fra 0.5 til 20 mm.
- Sløjfen har mindst én lige side og højst 128 segmenter.
- Mindst én lige side er parallel med X eller Y. Placer trådiføringshullet mindst 3 mm uden for den side, med mindst 3 mm af den side på hver side af den vinkelrette indkørsel. De andre sider kan være skrå.
- Alle samlinger og buecentre skal ligge på ISO-gitteret med fem decimaler. Postprocessoren kontrollerer den nøjagtige kvadrerede radius i begge ender af hver bue og tangentretningen i hver samling i gitterenheder.
- Råemnet skal have mindst 0.4 mm uden for hvert af sløjfens yderpunkter, og hele hullet skal ligge inden for råemnet. Resten af tegningen skal holde sig uden for det samme område.

Generatoren og trådlovene bruger en polygon med op til 2,048 (to tusind og otteogfyrre) hjørnepunkter, der omslutter hver sand bue inden for 0.000025 mm. AgieVision-ISO-objektet bevarer hvert nominelle endepunkt og buecentrum. Styringen anvender sin egen trådforskydning på hver bue og hvert lige stykke.

Kør de originale eksempler fra repository-roden, hvert med en ny destination:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

`ROUND20`-jobbet har fire hjørnebuer med skiftevis radius 6 og 4 mm og hullet i X0 Y−21. `THREEARC`-jobbet har tre R5-buer, der spænder over cirka 143.13, 126.87 og 90 grader, en skrå lige side og hullet i X12 Y−12.

## Matriceåbning ud fra en DXF-kæde af linjer og buer

En lukket DXF-kæde af `LINE`- og `ARC`-elementer kan være én matriceåbning i en 20 mm plade. Åbningen kan have indadgående partier: dele af pladen kan rage ind i den. Indstil trådsiden til **Die**, vælg kæden som for et stempel, placer trådiføringshullet inde i åbningen, og indstil **Freed piece captured**. Disse betingelser gælder:

- Hver bue går tangentielt over i sine naboer. Kun to lige vægge kan mødes i et skarpt hjørne.
- Et skarpt hjørne, hvor pladen rager ind i åbningen, accepteres: styringen drejer tråden rundt om det. Et skarpt indvendigt hjørne i pladen fejler, hvis skrubforskydningen (0.245 mm) efterlader mere end 0.002 mm i hjørnepunktet. Brug en afrunding der.
- En bue, der drejer mod uret i åbningen, som løber mod uret (en indvendig afrunding i pladen), skal have en radius, der er større end skrubforskydningen på 0.245 mm. Styringen afviser ikke en mindre bue: den udelader buen i hvert gennemløb med en større forskydning og skærer et skarpt hjørne. CamCraft afviser den. Alle buer har radier fra 0.5 til 20 mm.
- Vægge, der ikke er naboer, holder en indbyrdes afstand på mere end to skrubforskydninger plus det længste skrubhjørne, cirka 1 til 1.2 mm.
- Mindst én lige væg er parallel med X eller Y. Placer hullet inde i åbningen mindst 3 mm fra den væg, med mindst 3 mm af væggen på hver side af den vinkelrette indkørsel. Hele 2 mm-hullet er mere end 1 mm fra enhver væg, og den lige tilkørsel holder sig mere end 0.4 mm fra enhver anden væg. CamCraft kører ind i den nærmeste væg af denne slags.
- Alle samlinger og buecentre skal ligge på ISO-gitteret med fem decimaler, med ens kvadrerede radier i begge ender af hver bue. Styringen flytter centrum for en bue, hvis radier afviger en smule, og plotter ingen bane, når de afviger mere.
- Lad der være mindst 0.4 mm plade mellem hver væg og hvert bueyderpunkt i åbningen og råemnets kant. Anden geometri i tegningen må ikke berøre eller gå ind i åbningen.

ISO-objektet angiver den nominelle åbning mod uret fra indkørslen med `G01`-, `G02`- og `G03`-blokke og inkrementelle `I`/`J`-centre. Opspændingsscriptet er matriceopspændingen (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

`REENT20`-jobbet har R2-hjørner, en tand med to skarpe spidser på højre væg, en tunge med en R4-rundet spids på den øverste væg og hullet i X0 Y−7. På en offlinekopi af styringens software blev jobbet importeret med nul trin, modtog TECCUT-rækken for 20 mm og bestod FORMALCHECK. Plottet viste skrubgennemløbet inde i åbningen, en koncentrisk bue for hver afrunding, en rund vending ved hver tandspids og adskillelsen på 1 mm før indkørslen.

## Åbn jobbet i Agie Control

Hold alle filer i jobmappen samlet. En stempelgruppe har ét ISO-objekt for hvert arbejde: importer hvert af dem. Åbn **Imp/exp** i styringens filhåndtering, og importer ISO-objektet til **ISO Sys**. Importer derefter SBL-filen til **SBL Sys**, og behold den tilhørende SBR-fil ved siden af SBL-filen. Vælg **New workpiece → Script Files** i emnelisten, vælg den importerede SBL-fil, og bekræft med **OK**.

Vælg det nyoprettede emne. Efter en gentaget import kan et tidligere emne beholde sine bearbejdningstrin. Sammenhold det nye arbejdes ISO-geometri og trådiføringshul med opspændingen. Kontrollér, at det nye arbejde viser **[0]**. På dette tidspunkt bør **FORMALCHECK** melde udefineret teknologi.

1. Åbn **Work Details** på det nye arbejde. Kontrollér stål **0001**, tråd **Berco Cut 0.25**, den råemnehøjde, du valgte (**15**, **20**, **40** eller **80 mm** for et stempel, **20 mm** for en matrice), og den gældende arbejdskvalitet. De ønskede **CCB030**-værdier er **Ra 0.30**, **Te 1.50** og **Tkm 1.00** med tre valgmuligheder slået fra. For **CCB035** er den ønskede Ra **0.35**, og hastighedsvalget er slået til. Kontrollér de to valgmuligheder, som styringen viser. En kvalitet med samme navn, der allerede ligger i styringen, kan have andre værdier.
2. Hvis en synlig værdi afviger, skal du bruge **Quality → Define** på dette arbejde til at vælge de ønskede værdier. Bekræft de gældende indstillinger, før du fortsætter.
3. Åbn **Technology**, vælg **TECCUT**, og vælg **Assign** på den tilsvarende række. Efterse de genererede trin. Forskydningerne for skrub og trim skal stemme overens med rækken for den valgte råemnetykkelse i [QN2-forskydninger efter råemnetykkelse](#qn2-offsets-by-stock-thickness), i samme rækkefølge. Postprocessorens gennemgang nævner de samme fire forskydninger. For **CCB035** skal du i stedet kontrollere teknologinavnet og de fem forskydninger under **Anmod om Ra 0.35 µm til ét stempel på 20 mm**. En matriceplade og en åben afskæring er altid 20 mm tykke, så de bruger 20 mm-rækken. For 20 mm råemne er forskydningerne **0.245, 0.155, 0.140 og 0.134 mm**.
4. Kør **FORMALCHECK**. Gennemgå fejl og advarsler. Gem emnet, og kør **GRAFICHECK**. Kontrollér det indstillede XY-nulpunkt og vandringen, tilkørslen fra hullet og korrekturen: uden for et stempel, inden for en matriceåbning. Verificér adskillelsesstykket på 1 mm, trimsekvensen og understøtningen til frigørelse af stemplet eller udfaldsstykket. CamCraft beordrer ikke en manuel pause før frigørelsessnittet.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=da&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=da&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2).
