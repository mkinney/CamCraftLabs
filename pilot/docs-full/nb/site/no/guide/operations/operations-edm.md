+++
title = "Trådgnisting og senkgnisting"
description = "Operasjonene Wire Contour (trådkontur), Sinker Burn og Sinker Side Burn: EDM-maskinen og betingelsene de trenger, innstillingene og standardverdiene, og avvisningene du mest sannsynlig møter."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden er referansen for EDM-typene på båndet for [operasjoner](@/guide/operations/_index.md): **Wire Contour**, den ene typen i gruppen **Wire EDM**, og **Sinker Burn** og **Sinker Side Burn** (med teksten **Side Burn**), de to typene i gruppen **Sinker EDM**. Se den siden for selve fanene og hva et klikk velger; for hva en avvisning generelt betyr, se [Slik leser du en avvisning](@/guide/reference/refusals.md).

Lengder er i mm (tommer i et tommedokument); matehastigheter er i mm/min. Trådtypene kommer først; senktypene følger fra [Senk-EDM](#sinker-edm).

Blått viser bevegelsen i operasjonen; stiplet oransje viser tilkjøring og retur; grått viser arbeidsstykket. Disse skissene er ikke genererte NC-baner og har ingen målestokk.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Tråd-EDM: maskinen, tråden og postprosessoren

**En tråd-EDM-maskin.** Wire Contour (trådkontur) krever en oppspenning der maskinfilen angir typen `wire_edm`. Biblioteket inneholder **Sodick ALC400G**; vandringen og grensen for konisk skjæring er oppgitt. Den leveres også med et startsett med eksempler: tre betingelser, føringshøyder og automatisk tråding (se **Betingelser** nedenfor). Med eksemplene kan en første Wire Contour genereres og postprosesseres. De er ikke tall fra Sodick: bytt dem ut før du tar snitt. For en annen maskin må du levere en fil med maskinens egne data (nøklene står i [Maskintyper](@/guide/check-and-post/machines.md)). Båndgruppen **Wire EDM** vises bare når en slik maskin er montert. På alle andre maskiner avvises operasjonen ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), og en tråd-EDM tar på sin side ikke imot noen annen type ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Ikke noe verktøy fra biblioteket.** Tråden er ikke et verktøy fra verktøybiblioteket: diameteren og gnistgapet kommer fra maskinens EDM-**betingelse**, den eneste kilden for begge. En operasjon som navngir et verktøy, avvises ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')") (en trådkontur bruker ikke noe verktøy fra biblioteket; la verktøyfeltet stå tomt).

**Betingelser.** Maskinfilen lister betingelsene sine under `edm.conditions`, hver med en `id` og, for et trådsnitt, en `gap` (per side) og en `wire_diameter`, hentet fra håndboken til maskinen din. CamCraft leser bare disse to tallene; effekt og spyling blir værende hos styringen, som velger dem ut fra betingelsens id.

Filen **Sodick ALC400G** leveres med tre eksempelbetingelser for en tråd på 0.25 mm: `C110` (grovskjæring, gap 0.04 mm), `C120` (etterskjæring, gap 0.02 mm) og `C130` (finskjæring, gap 0.01 mm). Hver av dem har merknaden "EXAMPLE - not a Sodick figure" (eksempel, ikke et tall fra Sodick). Filen angir også føringshøyder som eksempel (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) og `edm.awt: true`, slik at Sodick-postprosessoren skriver T91 / T90. Slik bytter du ut eksemplene:

1. Kopier `sodick-alc400g.mch` og gi kopien ditt eget modellnavn.
2. I `edm.conditions` skriver du én rad for hver betingelse i tabellen til styringen din: C-nummeret som `id`, gnistgapet per side som `gap` og tråden som `wire_diameter`.
3. Slett eksempelradene som tabellen din ikke har.
4. Sett `edm.lower_guide_z` og `edm.upper_guide_z` til dine føringshøyder. Sett `edm.awt` til `false` hvis maskinen din ikke har automatisk trådinnføring.
5. Monter kopien på oppspenningen. En operasjon som navngir en fjernet eksempel-id, avvises, og meldingen navngir id-en.

**Postprosessering og kontroller.** De innebygde postprosessorene **Generic ISO Wire EDM** og **Sodick Wire EDM (Mark 21)** betjener trådmaskiner. En brukerlaget `.cps`-postprosessor kan deklarere `wireEdm = true`; manifestet og maskinstøtten kontrolleres før postprosessering. Se [Postprosessering](@/guide/check-and-post/posting.md). Maskinens EDM-koder og betingelser må komme fra håndboken til den faktiske styringen. Programmet kontrollerer trådens snittspalte, profil, trådingspunkt, frigjøringsplan og oppgitte maskingrenser. Simulate fjerner ikke materiale fra emnet ved trådarbeid: trådkontrollene vurderer det.

Sodick-postprosessoren støtter bare vertikale 2-aksede snitt. Den avviser konisk skjæring, 4-aksede profiler, bevegelser med vinkelord som ikke støttes, og G41/G42-forskyvninger med H-register på styringssiden, og oppgir navnet på operasjonen. CamCraft verifiserer sin genererte bane for trådsenteret, ikke en forskyvning som velges separat på styringen. Forskyvninger for etterskjæring i samme bane støttes ikke. Når trådmaskinen angir **Tank** (neddykket eller ikke neddykket) og **Flushing** (høy eller lav) i maskineditoren, skriver Sodick-postprosessoren T94 / T89 og T84 / T85 etter hver tråding, før betingelsesordet; hvis de ikke er angitt, programmeres de ikke og stilles inn på styringen. Ord for fylling og tømming av tanken, spylepumpe og trådmating skrives aldri. Utdata for Sodick er fortsatt ikke verifisert på en virkelig styring.

<a id="wire-contour"></a>

## Wire Contour (trådkontur)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

Ingen katalogtilfeller ennå.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Sett ovenfra: trådens vandring fra et starthull rundt en matriseprofil.](../../../operation-paths.svg#WireContour)

**Til:** snitt av én profil gjennom arbeidsstykket med vertikal eller konisk stilt tråd. En **matrise** beholder åpningen (tråden går innenfor profilen, og utfallsstykket faller ut); et **stempel** beholder delen (tråden går utenfor den). Snittet starter i et starthull, går rett inn til banen, går én gang rundt profilen mot urviseren og går ut igjen samme vei som det kom.

**Valg:** den ene lukkede profilen som skal skjæres, på Geometry-fanen. Uten et valg skjærer den modellens gjennomgående silhuett, som da må være én enkelt ytterkontur. En åpen avskjæring (et åpent snitt) bruker én åpen strekning som når emnekanten i begge ender, og siden **Left** eller **Right**. **Run-out clearance** angir hvor langt træpunktet og utløpet ligger utenfor emnet.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Side | Die - tråden går på innsiden av profilen; eller Punch - tråden går på utsiden av profilen |
| Geometry (geometri) | Starthull angitt | av |
| Geometry (geometri) | Starthull X / Starthull Y | 0 / 0 når det hakes av første gang |
| Geometry (geometri) | Skarpe innvendige hjørner ved trådradius | av som standard |
| Geometry (geometri) | Konisk vinkel | 0 grader (vertikal) |
| Geometry (geometri) | 4-akset (øvre og nedre profil) | av |
| Heights (høyder) | Toppen av arbeidsstykket | modellens topp |
| Heights (høyder) | Bunnen av arbeidsstykket | modellens bunn |
| Passes (passeringer) | Betingelse | (ingen valgt) |

Det finnes ingen Lead in / Lead out-fane og ingen Feeds-fane: innkjøringen er den rette linjen fra starthullet, og styringens generator bestemmer skjærehastigheten ut fra betingelsen.

**Snittspor.** Banen er trådens senter: den ligger trådradius + gnistgap ut fra profilen, på den siden du angir. Siden gjettes aldri ut fra geometrien. Merknadene til den genererte banen oppgir siden, forskyvningen og de to leddene i den, snittsporets bredde (to ganger forskyvningen) og starthullet.

**Korrigering.** Wire Contour har en modus for korrigering: computer, control eller wear (slitasje). Med korrigering i datamaskinen skriver postprosessoren banen til trådsenteret. Med korrigering i styringen skriver en postprosessor som støtter det (Sodick LN2W-postprosessoren), konturen til delen og lar styringen legge inn trådens forskyvning under G41 / G42. Trådreglene vurderer fortsatt banen til trådsenteret i hver modus. En postprosessor som ikke kan skrive forskyvningen i styringen, avviser den med en melding som navngir den.

**Føringenes rekkevidde.** En del med origo i bunnen av delen kan postprosesseres når den nedre føringen står på Z0. Kontrollen av føringenes rekkevidde tolker ikke avrundingsfeil i flyttall som et gap, og meldingene fra den skriver aldri "-0.000".

**Starthull.** Skriv inn X og Y for det; det velges ikke i visningsvinduet. For en matrise er det et hull i kjernen, innenfor profilen; for et stempel er det et hull eller emnets kant utenfor den. I begge tilfeller må det ligge mer enn snittsporets forskyvning fra profilen.

**Høyder.** Én passering gjennom arbeidsstykket. Profilen leses på toppen, og banen programmeres i bunnplanet; bunnen må ligge lavere enn toppen.

**Betingelse.** Listen Condition tilbyr betingelsene som den monterte maskinen angir. En betingelse som maskinen ikke lenger angir, blir stående som "... (not stated by the machine)" (ikke angitt av maskinen) til du velger en annen.

**Passeringer og frigjøring.** **Add skim** legger til en passering etter grovsnittet. Velg betingelse, reverseringsflagg og rekkefølge i listen for hver skimpassering. Bruk knappene for å flytte og fjerne til å endre rekkefølgen. Skimpasseringer kan ikke kombineres med konisk snitt, 4-akset, holdetapper eller utbrenning. **Freed piece captured** angir at en oppsamler, magnet eller fastholding i maskinen fanger opp det frigjorte stykket. Alternativt krever **Hold with tabs** et uttrykkelig angitt antall, bredde, posisjoner på profilen og **Tab cut-off condition**. **Burn out the pocket (no core)** fjerner det innvendige materialet med forskjøvne ringer; **Wall clearance** må være minst lik snittsporets forskyvning. En ufullstendig frigjøringsplan avvises.

**Closing overlap** (lukkede profiler) fører snittet forbi skjøten med den angitte lengden før utkjøringen, slik at det ikke blir stående noe merke ved starten. En skimpassering får den samme overlappingen. Den avvises sammen med holdetapper, på en åpen strekning og med negativ lengde. For en åpen strekning skjærer siden **Centre** en spalte langs strekningens linje: snittsporet brenner begge sider, og ingen side beholdes. Skimpasseringer virker også på åpne strekninger. Hver skimpassering går inn på nytt fra fri luft, utenfor materialet, i startenden av strekningen. En reversert skimpassering på en åpen strekning avvises med en melding som navngir den.

**Konisk snitt.** Positiv **Taper angle** gjør profilen bredere nedover fra toppplanet; negativ gjør den smalere. Maskinen må angi en største konisk vinkel. En konisk vinkel forskjellig fra null avvises ved Apply hvis `edm.max_taper_deg` mangler, vinkelen overskrider den, eller en U/V-maskin ikke har føringsplan. U/V-maskiner bruker føringsgeometrien sin. Styringer med vinkelord trenger i stedet en uttrykkelig angitt retning for positiv vinkel og en hjørneregel i `edm.taper_angle`, pluss kodene for konisk skjæring. CamCraft modellerer hjørnereglene `mitre` og `cone`. Med den sistnevnte regelen (kjegle) avvises en innkjøring som møter et hjørne; flytt starthullet. En styring med vinkelord kan ikke skjære forskjellige øvre og nedre profiler.

**4-aksede profiler.** Velg én øvre profil i toppplanet og én nedre profil i bunnplanet. Velg paring etter buelengde eller **By sync points**, og angi **Twist tolerance**. Synkroniseringspar kan skrives inn eller samles med **Pick sync points in the viewport**: klikk på et hjørnepunkt på den øvre profilen og deretter et hjørnepunkt på den nedre profilen. **Apply** lagrer parene. En vifte kan holde det ene endepunktet i ro mens det andre går langs et spenn. Kryssende parrekkefølge, identiske forbindelseslinjer og en tvetydig hel omdreining ved ett endepunkt avvises. Atskilte åpne strekninger sys ikke sammen til en profil; velg en flate eller én lukket kjede av kanter.

Der de to profilene vrir seg i forhold til hverandre, kan ikke en rett tråd ligge i overflaten mellom dem: den holder en avstand på opptil vridningstoleransen. **Stand off** angir hvor. **Only where the surface twists** (standard) skjærer hver rette strekning på mål og holder tråden i avstand bare ved vridningen. **The same all round** holder hver strekning i like stor avstand som den verste trenger. En vridning som krever mer enn toleransen, avvises der den er.

**Verify tolerance.** Kontrollen før postprosessering leser modellens fasetter. Fasettene til en loftet modell ligger utenfor den sanne overflaten med opptil den kordetoleransen modellen ble fasettert med, så et korrekt 4-akset snitt kan tolkes som en overskjæring på noen få mikrometer. Angi denne toleransen som snittets **Verify tolerance**: kontrollen lar da snittsporet gå så mye inn i fasettene og ikke mer, og rapporten oppgir den dypeste målingen den slapp gjennom. 0 (standard) kontrollerer fasettene slik de er. En overskjæring avvises alltid med den dypeste målingen i enhver høyde, slik at du kan se om modellens toleranse forklarer den. Verdien må være mindre enn snittsporets forskyvning og høyst 0.25 mm.

Et snitt med en **Taper angle** vurderes etter importfunksjonens egen garanterte kordetoleranse, 0.005 mm. En modell som ble importert med redusert nøyaktighet, utvider aldri denne toleransen: en grov modell gjør kontrollen strengere, ikke mildere. En modell med en nøyaktighet som CamCraft ikke kjenner (et prosjekt lagret før CamCraft registrerte nøyaktigheten til gitternettet), avvises med en tekst som navngir modellen; importer den på nytt for å gi kontrollen en kjent nøyaktighet.

**Innvendige hjørner.** Under **Geometry** er **Sharp inside corners at the wire radius** av som standard: et hjørne, en not eller en innsnevring som snittsporet ikke når inn i, avvises. Slå det på bare når trådens egen hjørneradius er akseptabel. Banen holder trådradius + gnistgap ved et skarpt innvendig hjørne, og merknadene til banen oppgir den største uskårne resten og hvor den er. For eksempel gir en 0.25 mm tråd med et gnistgap på 0.02 mm en hjørneradius på 0.145 mm. Dette unntaket godtar skarpe hjørner på 60 grader eller mer; det godtar ikke vilkårlige smale noter eller spisse hjørner. En avvisning med teksten "even with sharp inside corners stated" (selv med skarpe innvendige hjørner angitt) betyr at resten er større enn trådradius + gnistgap. Åpne hjørnet til minst 60 grader, avrund det i modellen, eller velg en betingelse med tynnere tråd.

Merknaden nevner også de smale innsnittene: et grunt innsnitt eller en not som er smalere enn to ganger trådradius + gnistgap, forblir uskåret, og merknaden sier det med denne bredden. Med skimpasseringer oppgir merknaden hva den siste passeringen etterlater, fordi ingen passering ligger nærmere profilen enn den siste; den slutter med "(after the last pass, skim N)" (etter siste passering, skimpassering N) og erstatter merknaden fra grovpasseringen.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Monter **AGIECUT Classic 2S (template)** og konfigurer den for den installerte maskinen. I maskinens **EDM**-innstillinger legger du til grovbetingelsen `AGIE_QN2` for kaldarbeidsstål til verktøy (materiale 0001) og Berco Cut-tråd på 0.25 mm. Sett forhåndsvisningsgapet til 0.005 mm. Bruk et rektangulært emne innenfor XY-området på 350 × 250 mm, med det første, uroterte arbeidsorigoet på toppen av emnet. Forhåndsvisningsgapet plasserer tråden i CamCraft. Styringen bruker sin egen teknologi til å beregne forskyvningen av den nominelle konturen.

Generer en vertikal **Wire Contour** og velg **Agie Wire EDM (AgieVision)** i **Post**. Velg **One program** og en ny jobbmappe. Sett **Separation cut length (mm)** til 1.0 for lukkede snitt og 0 for en åpen avskjæring. Jobben åpnes med null erosjonstrinn. Hold ISO-, SBR- og SBL-filene i jobben samlet. Gå gjennom den effektive kvaliteten og tilordne den tilhørende TECCUT-teknologien på styringen. Kontroller det faktiske nullpunktet, vandringen og forskyvningene i FORMALCHECK og GRAFICHECK før skjæring. Kontroller separasjonen og understøttelsen for hvert frigjort stykke ved lukkede snitt.

### Emnetykkelse og forskyvninger for QN2

For et modellert stempel godtar QN2 de målte emnetykkelsene nedenfor. Matrisen, den rette avskjæringen, gruppen med to stempler og DXF-buestempelet krever hver et emne på 20 mm. Dimensjonene i tabellen er i millimeter.

| Emnetykkelse | Grovsnitt | Trimsnitt 1 | Trimsnitt 2 | Trimsnitt 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft bruker den målte forskyvningen for grovsnittet for den valgte tykkelsen til å kontrollere hjørnene. Marginen for den rette flaten omfatter trådradiusen og rundes opp til 0.4 mm ved disse tykkelsene. Skarpe utvendige hjørner kan kreve mer plass. Postprosessoren avviser tykkelser utenfor tabellen.

### Modellert stempel med innvendige hjørner

Bruk ett lukket, vertikalt volumlegeme med flate ender i emnets plan. Velg hele stempelet, og sett **Side** til **Punch**. Bekreft **Freed piece captured**. Plasser hele 2 mm-hullet for innføring av tråden i avfallet inne i emnet. Den vinkelrette innkjøringen trenger minst 3 mm fra hullet og minst 3 mm rett flate på hver side av innkjøringen.

Et innovervendt hakk kan godtas hvis forskyvningen for grovsnittet når hvert nominelt hjørne innenfor 0.002 mm. CamCraft kontrollerer også at hvert segment har plass til hjørneovergangene sine, og at tråden langs hele sin bevegelse går klar av flater som ikke er nabo til segmentet. Det avviser et hakk som er for trangt, eller et stempel uten fri innkjøring fra en utvendig flate.

### Konveks gjennomgående åpning

På **Geometry** velger du hele den øvre randen til én konveks gjennomgående åpning i en vertikal 20 mm plate og setter **Side** til **Die**. Bekreft **Freed piece captured** når oppspenningen holder på utfallsstykket. CamCraft kontrollerer den valgte randen mot åpningen i full høyde og avviser en blind bunn, en ufullstendig rand eller platens ytterkant.

Plasser hele 2 mm-hullet for innføring av tråden inne i åpningen. Innkjøringen må nå en rett vegg fra innsiden av åpningen og gå klar av de andre veggene. CamCraft kontrollerer den gjenværende platen og hvor langt inn i hjørnene tråden når, med forskyvningen for grovsnittet på 0.245 mm. Et rettvinklet hjørne består ikke denne kontrollen. Jobben angir matrisesiden, slik at styringen legger forskyvningen inn i åpningen.

### Rett åpen avskjæring

På **Geometry** velger du én rett, X- eller Y-parallell kant på det gjenværende volumlegemet i full høyde, som når motstående flater på et 20 mm emne. Velg **Left** eller **Right** for å legge snittspalten på avfallssiden, og fjern haken for **Start hole stated**. Sett **Run-out clearance** til høyst 3.6 mm.

I **Passes** bekrefter du **Both pieces clamped through all passes** og **Stock centered in installed XY travel**. Postprosessoren forlenger snittet 4 mm ut i luften i hver ende og plasserer separate innkjørings- og utkjøringspunkter 3 mm mot avfallssiden. Den kontrollerer emnets hjørner og vandringen med forskyvningen for grovsnittet og trådradiusen. Oppspenningen lagrer den valgte siden og to endepunkter i luften, med null separasjon.

### To stempler i én jobb

Bruk to **Wire Contour**-operasjoner på samme 20 mm emne og oppspenning. Velg et eget, komplett stempel for hver operasjon. Bruk samme tråd og QN2-betingelse. Angi hullet for innføring av tråden, og bekreft fastholding for hvert stempel. Skjæreområdene må ha en klar avstand mellom seg langs X eller Y. Hvert område omfatter stempelet, hullet og innkjøringen, det ytterste hjørnet i grovsnittet og trådradiusen. CamCraft avviser hele jobben hvis områdene ikke kan skilles langs noen av aksene.

Bruk et jobbnavn på opptil sju store bokstaver eller sifre, som begynner med en bokstav. Jobben har to ISO-objekter, én SBR og én SBL. Tilordne teknologi, og kontroller frigjøringsrekkefølgen for hvert arbeid på styringen.

### DXF-stempel med sirkel- eller stadionform

Importer en DXF, plasser den på toppen av emnet, og velg én lukket kjede på **Geometry** for et vertikalt **Punch** med fastholding. Bruk 20 mm emne og QN2. En sirkel trenger en radius på 6 til 15 mm og en horisontal eller vertikal radial innkjøring. En stadionform trenger to like store tangerende halvsirkler og to rette sider parallelle med X eller Y, hver minst 6 mm lange. Plasser hullet minst 3 mm fra profilen, og kjør inn i stadionformen gjennom en rett side med minst 3 mm rett vegg på hver side av innkjøringen.

Postprosessoren krever at sentre, radier og endepunkter ligger på ISO-rutenettet med fem desimaler. Den kontrollerer at grovsnittet går klar av resten av tegningen og holder seg innenfor emnet. Forhåndsvisningen bruker en polygon rundt buene. AgieVision-ISO-objektet skriver nominelle `G03`-buer mot klokken med inkrementelle `I`- og `J`-sentre.

### Be om CCB035 for ett stempel

For ett lukket polygonstempel i 20 mm stål med Berco Cut 0.25 mm-tråd legger du til grovbetingelsen `AGIE_BERCO_RA035` med samme forhåndsvisningsgap på 0.005 mm og velger den i **Passes**. Jobben ber om **CCB035** med Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm og hastighetsalternativet aktivert. Den åpnes med null erosjonstrinn. Andre tykkelser, matriseåpninger, åpne avskjæringer, stempelgrupper og DXF-buestempler avvises med denne betingelsen.

Før du tilordner teknologien, kontrollerer du at TECCUT viser `TYPE:VS` og forhåndsvelger `estbca25nsn060b035020`. Kontroller de fem forskyvningene i rekkefølge: 0.234, 0.189, 0.154, 0.139 og 0.129 mm. CamCraft bruker den første forskyvningen i klaringskontrollene for grovsnittet. Stopp hvis teknologien eller forskyvningene avviker. Ra 0.35 µm er en ønsket overflatefinhet.

### Be om Cobra Cut D 0.25 mm for ett 40 mm stempel

For ett lukket polygonstempel i 40 mm stål med Cobra Cut D 0.25 mm-tråd legger du til grovbetingelsen `AGIE_COBRA_RA030` (kvalitet **CCD030**, Ra 0.30 µm, 4 passeringer) eller `AGIE_COBRA_RA070` (kvalitet **CCD070**, Ra 0.70 µm, 3 passeringer) med samme forhåndsvisningsgap på 0.005 mm. Både stykket og arbeidet angir Cobra-tråden. Kontroller forskyvningene i rekkefølge: 0.250, 0.170, 0.145 og 0.135 mm for CCD030; 0.245, 0.165 og 0.140 mm for CCD070. Andre tykkelser, matriseåpninger, åpne avskjæringer, stempelgrupper og DXF-buestempler avvises med disse betingelsene.

### Nominell inspeksjon på Classic Cut 2S

Bruk **Setup → Post → Agie nominal inspection** til å opprette en inspeksjonsoppspenning fra én lukket DXF-åpning. Bruk et 10 mm referanseemne med arbeidsstykkets Z-nullpunkt på toppen og et 0.25 mm trådverktøy. Angi sentrum for et 3 mm hull for innføring av tråden som får plass i sin helhet inne i åpningen. Velg den lagrede operasjonen, og bruk **Export Agie inspection setup**.

AgieVision-eksporten inneholder den nominelle geometrien og null arbeidstrinn. Bruk den til å inspisere geometrien på styringen. Se [fremgangsmåten for inspeksjonseksport](@/guide/automate/mcp.md#agie-nominal-inspection) for CLI- og MCP-kommandoene og styringens kontrollmeldinger.

## Avvisninger for Wire Contour (trådkontur)

Ved **Apply** eller ved oppretting, om betingelsen:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap";
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" - velg en på fanen Passes; "it states none - add edm.conditions to the machine file" betyr at maskinfilen ikke har noen oppført;
- "machine ... states no EDM condition \"...\" (it states ...)" - ID-en finnes ikke i maskinfilen;
- "machine ...: EDM condition \"...\" states no gap" (eller "no wire_diameter") - legg til det manglende tallet i den betingelsen.

Ved **Generate**, om geometrien og starthullet (hver melding begynner med "wire contour:"):

- "no profile to cut";
- En åpen profil med siden Die eller Punch: bruk Left eller Right for et støttet åpent snitt. Flere lukkede profiler trenger egne operasjoner og starter.
- "the profile crosses itself - a wire path cannot cross its own kerf";
- En profil uten areal, eller en innsnevring, et not eller et innvendig hjørne som er trangere enn snittspalten tillater: korriger profilen, eller bruk en betingelse med tynnere tråd.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" - kryss av for **Start hole stated**, og oppgi X og Y;
- Et starthull på banen eller innenfor snittspaltens forskyvning: flytt hullet lenger fra profilen. I en matrise føres tråden inn i utfallsstykket; på et stempel føres den inn utenfor delen som beholdes.
- "the workpiece's bottom (...) does not stand below its top (...)".

Du kan klikke på en melding som navngir et sted, for å ramme det inn i visningen. For andre meldinger, se [Feilsøking](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Senkgnisting (EDM)

En senkgnistmaskin (die-sink EDM) gnister ut et formhulrom ved å mate en formet elektrode nedover i Z inn i arbeidsstykket; elektrodens flate kopieres inn i delen, et gnistgap større. CamCraft leveres med to typer senkgnisting: **Sinker Burn**, en nedføring til dybde (med en valgfri orbitalbevegelse ved bunnen), og **Sinker Side Burn**, den samme nedføringen etterfulgt av én sideveis bevegelse som skyver én vegg utover.

**En senkgnistmaskin.** Begge typene trenger en oppspenning der maskinfilen oppgir typen `sinker_edm`, og den filen må oppgi en Z-akse ("Z axis: required for a sinker EDM machine"). Ingen maskinfil for senkgnisting følger med. Båndgruppen **Sinker EDM** vises bare når en slik maskin er montert. På alle andre maskiner avvises operasjonen ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), og en senkgnistmaskin tar ikke imot arbeid med fresing, dreiing, plasma eller tråd.

**Elektroden er et verktøy i biblioteket.** I motsetning til tråden er elektroden et verktøy av typen **Sinker electrode** i verktøybiblioteket. Arbeidsflaten kan være en rektangulær blokk med skarpe hjørner eller en lukket kontur ekstrudert langs Z. MCP-kommandoen `electrode_from_faces` utleder en elektrode fra flatene i et formhulrom, inkludert avrundede lommer, L-former og roterte rektangler. Bruk `list_features` til å finne den vannrette bunnen og hver plane, loddrette vegg. Oppgi disse valgene, enten `undersize` eller en id for maskinens `condition` (ikke begge), holderens `stub` og forskyvningen `pickup`. En valgfri `orbit`-radius reduserer også elektrodens kontur. Gnistkontrollen legger betingelsens gnistgap på den utledede flaten. På verktøysiden:

| Felt for verktøyet | Betyr |
|---|---|
| Elektrodens X-mål | målet på gnistflaten langs X |
| Elektrodens Y-mål | målet på gnistflaten langs Y |
| Skjærlengde | elektrodens lengde nedenfor holderen: det dypeste den kan gniste uten at holderen kommer nedi |
| Skaftlengde | pickup-forskyvningen, fra elektrodens toppflate opp til pickup-punktet som styringen måler den fra |

For en elektrode laget av en kropp er X og Y konturens ytre mål. Prosjektet og verktøybiblioteket beholder denne konturen; en endring av et mål uten en kontur som passer, avvises. Forhåndsvisningen av verktøyet forblir rektangulær, så den viser ikke det faktiske snittet gjennom kroppen.

En elektrode driver ingen spindel, så turtallet er 0, og den har ingen hjørneradius. Verktøyet avvises når det oppgir noe annet:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (en senkelektrode driver ingen spindel, så turtallet må være null);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (en senkelektrode oppgir Y-målet i bredden; diameteren er X-målet);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (arbeidsflaten på en senkelektrode har skarpe hjørner; en hjørneradius modelleres ikke).

En senkgnistoperasjon monterer bare en senkelektrode, og ingen annen operasjonstype monterer en slik: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (ingen senkelektrode blant verktøyene; operasjonen lager sitt snitt med en slik, så legg den til i verktøybiblioteket), eller "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (operasjonen lager sitt snitt med en senkelektrode).

**Betingelser.** Maskinfilen lister betingelsene sine under `edm.conditions`, som for en trådgnistmaskin. En betingelse for senkgnisting oppgir `gap` (gnistgapet per side, over 0 og høyst 0.5 mm) og kan oppgi `undersize` (undermålet den vil ha på elektroden per side, høyst 1 mm, ikke mindre enn gapet); den oppgir aldri `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine" (dette feltet gjelder tråd; dette er en senkgnistmaskin)). Gnistingen leser bare gapet: elektrodespissen stopper så langt over gnistbunnen.

**Orbitering.** En Sinker Burn kan orbitere ved bunnen. Maskinfilen oppgir hvilke mønstre styringen tilbyr, under `edm.orbits` (hvert med `kind` - `circular`, `vector` eller `planetary` - og styringens eget `word` for det), og den største orbiteringsradiusen den tillater, `edm.max_orbit_radius`. Ingen av delene forutsettes: en maskin som ikke lister noen orbiteringer, godtar ingen, og en maskin som ikke oppgir noe maksimum, godtar heller ingen.

**Posting.** Postprosessoren "Sinker EDM (ISO)" betjener en senkgnistmaskin, og den er den eneste som gjør det: alle andre postprosessorer stopper med "... does not serve ..., a sinker EDM machine" (betjener ikke denne senkgnistmaskinen). Den skriver selv bevegelsesordene og henter hver EDM-kode fra maskinfilens `edm.codes` - enhetsordet (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, eventuelt `{f}`) og `end`. En kode som maskinen ikke oppgir, stopper postprosessoren med en melding som navngir koden. Den skriver en rett Sinker Burn, og sidematinger langs aksene for en Sinker Side Burn. En sidemating må holde konstant Z og ha en positiv matehastighet. Maskinen må ha `edm.codes.side` med `{x}`, `{y}`, `{z}` og `{f}`. En sidebevegelse under programoppløsningen avvises. En betingelse som maskinens `edm.conditions` ikke lister, og en orbitering avvises med en melding som navngir dem. Ikke utprøvd på en ekte EDM-styring.

**Verifikasjon.** Programvurderingen fjerner materiale fra emnet med elektrodens arbeidsflate, utvidet med gnistgapet, ved hver bevegelse. En elektrode laget av en kropp bruker sin faktiske kontur; en rektangulær elektrode bruker sin boks. Emnevisningen tegner ikke en senkelektrode ennå og sier fra om det: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (emnevisningen har ennå ikke noe atom for senkelektroden; programvurderingen bedømmer gnistingen).

## Sinker Burn

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Sidevisning av en elektrode som senkes ned i et formhulrom og trekkes opp igjen.](../../../operation-paths.svg#SinkerBurn)

**Bruksområde:** å gniste et formhulrom med samme form som elektrodens arbeidsflate, rett ned langs Z. Elektroden går i hurtiggang til tilkjøringsplanet over gnistpunktet, går med mating ned til gnistdybden (med spissen ett gnistgap over gnistbunnen), orbiterer eventuelt der for å utvide hulrommet sideveis, og går i hurtiggang opp igjen. Velg den for et blindt formhulrom, en ribbe eller en detalj som et verktøy for fresing ikke når; én operasjon er én nedsenking i ett punkt.

**Valg:** gnistpunktet skrives inn som X og Y; det er sentrum av elektrodens arbeidsflate. En orbitering har også de valgfrie radene **Orbit start stated** og **Orbit exit stated** med innskrevne X- og Y-koordinater. En Sinker Side Burn har radene **Side move start stated** og **Side move exit stated**. Dette er innskrevne punkter, ikke valg i visningsvinduet. En rett nedsenking uten orbitering tar ikke imot start- eller utkjøringspunkter.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Gnist ved X / Gnist ved Y | 0 / 0 |
| Geometry (geometri) | EDM-betingelse | (tom) - skriv inn id-en til maskinens betingelse |
| Heights (høyder) | Tilkjøringsplan | utkastets sikkerhetsplan |
| Heights (høyder) | Toppen av arbeidsstykket | modellens topp |
| Heights (høyder) | Referansehøyde for bunnen av formhulrommet | modellens bunn |
| Passes (passeringer) | Dybde fra | Toppen av arbeidsstykket (dybde nedover); eller Bunnen av formhulrommet (avstand oppover); eller Elektrodespissen (nedover fra tilkjøringen) |
| Passes (passeringer) | Dybde | 5 mm |
| Passes (passeringer) | Roter visningen | None (vanlig nedsenking); eller Circular (sirkulær), Vector (vektor), Planetary (planetær) |
| Passes (passeringer) | Orbiteringsradius | 0.1 mm når et mønster velges første gang |
| Passes (passeringer) | Vektorer (bare Vector) | 4, fra 1 til 72 |
| Passes (passeringer) | Omdreininger (bare Planetary) | 1, fra 1 til 20 |
| Feeds (matehastigheter) | Servomating | 50 mm/min |

Det finnes ingen Lead in / Lead out-fane: elektroden går rett ned.

**Dybde.** Dybden regnes fra referansen du velger: nedover fra toppen av arbeidsstykket, oppover fra referansehøyden for bunnen av formhulrommet (det blir en avstand igjen over den; 0 gnister nøyaktig ned til den), eller nedover fra tilkjøringsplanet. Uansett hva du velger, må gnistbunnen ikke gå forbi referansehøyden for bunnen av formhulrommet eller modellens laveste punkt, og den må ligge under toppen av arbeidsstykket.

**Orbitering.** En sirkulær orbitering går én gang rundt en sirkel med orbiteringsradiusen ved gnistbunnen; en vektororbitering går ut og tilbake langs det oppgitte antallet retninger med lik innbyrdes avstand; en planetær orbitering går i spiral utover over det oppgitte antallet omdreininger og kjører deretter sirkelen. Hver av dem går tilbake til sentrum før returen. Mønsteret må være et som maskinen lister, og radiusen må være innenfor maskinens maksimum.

Merknadene til den genererte banen oppgir dybden og referansen den regnes fra, gnistbunnen og spissens Z, gnistgapet og referansehøyden for bunnen av formhulrommet, samt orbiteringens mønster, radius og antall bevegelser.

**Mål for grov- og fingnisting.** **Electrode pass** velger Single electrode (enkel elektrode), Rough (grov, med undermål) eller Finish (fin, til mål). Rough og Finish oppgir også **Finished cavity X/Y**. Betingelsens undermål bestemmer elektrodens mål. Målkontrollen tar med to ganger summen av gnistgapet og orbiteringsradiusen i XY. En grovelektrode må holde seg innenfor det ferdige formhulrommet; en finelektrode må nå målet. Spissens avstand til bunnen er undermålet minus orbiteringsradiusen. En vektororbitering for fingnisting trenger et antall retninger som er delelig med fire for å nå alle fire veggene. En orbitering som gnister for mye, eller som gjør at fingnistingen ikke når målet, avvises.

**Lag og slitasje.** **Layer step** kan dele nedsenkingen i lag. **Measured wear** og **Measured over** oppgir tapt lengde over gnistet dybde. Begge verdiene må oppgis sammen. Målt slitasje går foran betingelsens slitasjerate; uten noen av dem gnistes det uten korrigering. Merknadene til banen oppgir raten, lagsteget, den dypeste programmerte spissposisjonen og gjenværende elektrodelengde. Korrigeringen er fortsatt underlagt kontrollene av bunnen og elektrodelengden.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Sidevisning av en elektrode som senkes ned, beveger seg mot én vegg og går tilbake.](../../../operation-paths.svg#SinkerSideBurn)

**Bruksområde:** å flytte én vegg i et gnistet formhulrom et lite stykke utover, etter nedsenkingen. Elektroden senkes ned som i en Sinker Burn, går deretter med mating sideveis langs én akse med den verdien du oppgir, går tilbake til sentrum og går i hurtiggang opp. Velg den til å fingniste én side av et formhulrom eller gniste den til riktig mål med en elektrode laget med undermål; for en jevn utvidelse på alle sider, orbiter heller en Sinker Burn.

Fanene Geometry, Heights og Feeds, samt **Depth from** og **Depth** på Passes, er de samme som for Sinker Burn, med samme standardverdier. I stedet for orbiteringen har Passes:

| Fane | Innstilling | Standard |
|---|---|---|
| Passes (passeringer) | Vegg som gnistes | +X-veggen; eller -X-veggen, +Y-veggen, -Y-veggen |
| Passes (passeringer) | Veggen flyttes med | 0.1 mm |
| Passes (passeringer) | Elektrodens undermål | 0.2 mm (per side) |

**Tillatt forflytning.** Elektroden er mindre enn det ferdige formhulrommet med sitt undermål på hver side; gnistgapet bruker allerede en del av dette. Derfor kan veggen flyttes med høyst undermålet minus betingelsens gap. En større bevegelse ville gniste inn i delen og avvises med en melding som navngir den; den blir aldri forkortet for deg. Startverdiene er et utkast du skal redigere, ikke verdier for din maskin.

Merknadene til den genererte banen oppgir bevegelsen og veggen den gjelder, gnist-Z og spiss-Z, undermålet, gnistgapet og hvor mye som gjenstår av den tillatte forflytningen.

Side Burn tilbyr også **Layer step**, **Measured wear** og **Measured over**. Bare målt aksial slitasje brukes; betingelsens slitasjerate alene korrigerer ikke en sidebrenning. Sidebevegelsen og returen kjøres på den sist korrigerte spissposisjonen. Sideslitasje forlenger ikke sidebevegelsen.

## Avvisninger ved senkgnisting

Ved **Apply** eller opprettelse, tallene for en sidebrenning (hver melding begynner med "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (dette sideveise målet flytter ingen vegg - oppgi et positivt, endelig mål);
- "an electrode undersize of ... per side is not a finite, non-negative number" (elektrodens undermål per side er ikke et endelig, ikke-negativt tall);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (sidebevegelsen brenner inn i delen - den overstiger elektrodens undermål per side);
- når en betingelse er oppgitt, også avvisningene for betingelsen og for tillatt forflytning som er listet under Generate nedenfor.

Ved **Generate**, om maskinen og betingelsen (meldingene for sidebrenningen sier "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (en Sinker Burn brenner på en senkgnistmaskin; maskinen i oppspenningen er en annen type);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn oppgir ingen EDM-betingelse - oppgi en av maskinens betingelser, gnistgapet plasserer elektroden) - skriv inn en i Geometry-fanen;
- "machine ... states no EDM section, so no condition \"...\"" (maskinen har ingen EDM-del og dermed ingen slik betingelse) - legg til en `edm`-del med `conditions` i maskinfilen;
- "machine ... states no EDM condition \"...\"" (maskinen oppgir ingen slik EDM-betingelse) - ID-en finnes ikke i maskinfilen;
- "machine ...: EDM condition \"...\" states no gap" (EDM-betingelsen oppgir ikke noe gap) - legg til gapet i den betingelsen.

Om orbiteringen (bare Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (maskinen har ikke denne orbiteringen under edm.orbits - brenn uten orbitering, eller velg et mønster som maskinen tilbyr);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (maskinen oppgir ingen største orbitradius, så orbiteringen kan ikke kontrolleres mot den);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (orbitradiusen overstiger maskinens største orbitradius);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (orbitering med denne radiusen gir ingen bevegelse - oppgi en positiv radius).

Om dybden og elektroden (hver melding begynner med "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (dybden brenner ingenting - oppgi en positiv dybde);
- "the servo feed ... must be positive" (servomatingen må være positiv);
- "the cavity floor datum (...) stands above the work top (...)" (referansenivået for bunnen av formhulrommet ligger over oversiden av arbeidsstykket);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (dybden går forbi referansenivået for bunnen av formhulrommet) - brenn mindre dypt, eller senk dette referansenivået hvis formhulrommet virkelig går dypere;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (dybden går forbi bunnen i modellen);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (bunnen for brenningen går ikke inn i arbeidsstykket);
- "the approach plane Z ... must stand above the work top Z ..." (tilkjøringsplanet må ligge over oversiden av arbeidsstykket) - hev tilkjøringsplanet i Heights-fanen;
- Et gnistgap like stort som brenndybden: brenn dypere eller velg et mindre gap, slik at elektroden går inn i arbeidsstykket.
- En brenning som er dypere enn elektrodelengden: bruk en lengre elektrode eller brenn mindre dypt, slik at elektrodeholderen holder seg over arbeidsstykket.

Om hvor langt sidebrenningen får gå (hver melding begynner med "sinker side burn:"):

- Et gap større enn elektrodens undermål: velg en betingelse med et gap som får plass innenfor undermålet.
- En forflytning større enn undermålet minus gapet: flytt veggen mindre eller bruk en elektrode med større undermål.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (en Sinker Side Burn beveger seg langs én akse - den har ingen orbitering, bruk en Sinker Burn til å orbitere).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
