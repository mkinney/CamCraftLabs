+++
title = "Tråd- og sænkgnistning (EDM)"
description = "Operationerne Trådkontur, Sinker Burn og Sinker Side Burn: den EDM-maskine og de betingelser, de kræver, deres indstillinger og standardværdier og de afvisninger, du med størst sandsynlighed møder."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side er referencen for EDM-typerne på båndet [operationer](@/guide/operations/_index.md): **Wire Contour**, den eneste type i gruppen **Wire EDM**, samt **Sinker Burn** og **Sinker Side Burn** (med teksten **Side Burn**), de to typer i gruppen **Sinker EDM**. Om selve fanerne, og hvad et klik vælger, se den side; om hvad en afvisning generelt betyder, se [Sådan læser du en afvisning](@/guide/reference/refusals.md).

Længder er i mm (tommer i et tommedokument); tilspændinger er i mm/min. Trådtyperne kommer først; sænkgnisttyperne følger fra [Sinker EDM](#sinker-edm).

Blå viser operationens bevægelse; stiplet orange viser tilkørsel og tilbagekørsel; grå viser emnet. Disse skematiske figurer er ikke genererede NC-baner og har intet målestoksforhold.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Trådgnistning: maskinen, tråden og postprocessoren

**En trådgnistmaskine.** Trådkontur kræver en opspænding, hvis maskinfil angiver typen `wire_edm`. Biblioteket indeholder **Sodick ALC400G**; dens vandring og grænse for konicitet er angivet. Den leveres også med et startsæt med eksempler: tre betingelser, trådstyrenes højder og automatisk trådning (se **Betingelser** nedenfor). Eksemplerne gør det muligt at generere og postprocessere en første trådkontur. De er ikke tal fra Sodick: udskift dem, før du laver et snit. Til en anden maskine skal du levere en fil med dens egne data (nøglerne findes i [Maskintyper](@/guide/check-and-post/machines.md)). Båndgruppen **Wire EDM** vises kun, når en sådan maskine er monteret. På enhver anden maskine afvises operationen ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), og en trådgnistmaskine tager til gengæld ingen anden type ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Intet biblioteksværktøj.** Tråden er ikke et værktøj fra værktøjsbiblioteket: dens diameter og gnistgabet kommer fra maskinens EDM-**betingelse**, den eneste kilde til begge. En operation, der angiver et værktøj, afvises ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" (en trådkontur-operation monterer intet biblioteksværktøj - tråden er maskinens EDM-betingelse; lad værktøjet stå tomt (den angiver '...'))).

**Betingelser.** Maskinfilen opstiller sine betingelser under `edm.conditions`, hver med et `id` og, for et trådsnit, et `gap` (pr. side) og en `wire_diameter`, taget fra din maskines manual. CamCraft læser kun disse to tal; effekt og skylning forbliver hos styringen, som vælger dem ud fra betingelsens id.

Filen for **Sodick ALC400G** leveres med tre eksempelbetingelser til en tråd på 0.25 mm: `C110` (skrub, gnistgab 0.04 mm), `C120` (trimsnit, gnistgab 0.02 mm) og `C130` (slet, gnistgab 0.01 mm). Hver har noten "EXAMPLE - not a Sodick figure". Filen angiver også eksempler på trådstyrenes højder (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) og `edm.awt: true`, så Sodick-postprocessoren skriver T91 / T90. Sådan udskifter du eksemplerne:

1. Kopiér `sodick-alc400g.mch`, og giv kopien dit eget modelnavn.
2. Skriv i `edm.conditions` én række for hver betingelse i din styrings tabel: dens C-nummer som `id`, dens gnistgab pr. side som `gap` og dens tråd som `wire_diameter`.
3. Slet de eksempelrækker, som din tabel ikke har.
4. Sæt `edm.lower_guide_z` og `edm.upper_guide_z` til højderne på dine trådstyr. Sæt `edm.awt` til `false`, hvis din maskine ikke har automatisk trådning.
5. Montér kopien på opspændingen. En operation, der angiver et fjernet eksempel-id, afvises med angivelse af dette id.

**Postprocessering og kontroller.** De indbyggede postprocessorer **Generic ISO Wire EDM** og **Sodick Wire EDM (Mark 21)** betjener trådmaskiner. En brugerdefineret `.cps`-postprocessor kan erklære `wireEdm = true`; dens manifest og maskinunderstøttelse kontrolleres før postprocessering. Se [Postprocessering](@/guide/check-and-post/posting.md). Maskinens EDM-koder og betingelser skal komme fra den faktiske styrings manual. Programmet kontrollerer trådens snitfuge, profil, trådningspunkt, frigørelsesplan og angivne maskingrænser. Simulate fjerner ikke materiale ved trådarbejde: trådkontrollerne vurderer det.

Sodick-postprocessoren understøtter kun lodrette 2-akse-snit. Den afviser konicitet, 4-akse-profiler, ikke-understøttede bevægelser med vinkelord og G41/G42-forskydninger i H-registre på styringssiden med angivelse af operationens navn. CamCraft verificerer sin genererede trådcenterbane, ikke en forskydning, der vælges separat på styringen. Forskydninger til trimsnit på samme bane understøttes ikke. Når trådmaskinen angiver sin **Tank** (neddykket eller ikke neddykket) og **Flushing** (høj eller lav) i maskineditoren, skriver Sodick-postprocessoren T94 / T89 og T84 / T85 efter hver trådning, før betingelsesordet; er de ikke angivet, programmeres de ikke, men indstilles på styringen. Ord for fyldning af tanken, tømning, skyllepumpe og trådfremføring skrives aldrig. Output til Sodick er fortsat ikke verificeret på en rigtig styring.

<a id="wire-contour"></a>

## Trådkontur

<!-- catalog:examples:start -->
**Eksempler**

Intet eksempel i kataloget endnu.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Set ovenfra af trådens bevægelse fra et starthul rundt om en matriceprofil.](../../../operation-paths.svg#WireContour)

**Til:** at skære én profil gennem emnet med en tråd, der er lodret eller har konicitet. En **matrice** bevarer åbningen (tråden løber inden for profilen, og udfaldsstykket falder ud); et **stempel** bevarer maskindelen (tråden løber uden for den). Snittet starter i et starthul, går lige hen til banen, går én gang rundt om profilen mod uret og går tilbage ud ad samme vej, som det kom.

**Valg:** den ene lukkede profil, der skal skæres, på fanen Geometry. Uden et valg skæres modellens gennemgående silhuet, som så skal være et enkelt omrids. En åben afskæring bruger ét åbent forløb, der når råemnets kant i begge ender, og siden **Left** eller **Right**. **Run-out clearance** angiver, hvor langt indtrædningspunktet og udløbet ligger uden for råemnet.

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Side | Matrice - tråden kører inden for profilen; eller Stempel - tråden kører uden for profilen |
| Geometry | Starthul angivet | fra |
| Geometry | Starthul X / Starthul Y | 0 / 0, når der først sættes flueben |
| Geometry | Skarpe indvendige hjørner ved trådradius | slået fra som standard |
| Geometry | Konicitetsvinkel | 0 grader (lodret) |
| Geometry | 4-akset (øvre og nedre profil) | fra |
| Højder | Emnets overside | modellens overside |
| Højder | Emnets underside | modellens underside |
| Gennemløb | Betingelse | (ingen valgt) |

Der er ingen fane til tilkørsel/frakørsel og ingen fane til tilspænding: tilkørslen er den rette linje fra starthullet, og styringens generator fastsætter skærehastigheden ud fra betingelsen.

**Snitfuge.** Banen er trådens centrum: den ligger i afstanden trådradius + gnistgab fra profilen, på den side, du angiver. Siden gættes aldrig ud fra geometrien. Noterne til den genererede bane angiver siden, forskydningen og dens to led, snitfugens bredde (to gange forskydningen) og starthullet.

**Korrektur.** Wire Contour har en korrekturtilstand: computer, styring eller slid. Med computerkorrektur skriver postprocessoren banen for trådens centrum. Med korrektur i styringen skriver en postprocessor, der understøtter det (Sodick LN2W-postprocessoren), maskindelens kontur og lader styringen lægge trådens offset på med G41 / G42. Trådreglerne vurderer stadig banen for trådens centrum i hver tilstand. En postprocessor, der ikke kan skrive styringens offset, afviser det og nævner det ved navn.

**Føringernes rækkevidde.** En maskindel, hvis nulpunkt ligger i maskindelens bund, kan postprocesseres, når den nedre føring står i Z0. Kontrollen af føringernes rækkevidde opfatter ikke afrundingsstøj i kommatal som et mellemrum, og dens meddelelser udskriver aldrig "-0.000".

**Starthul.** Indtast dets X og Y; det vælges ikke i visningsvinduet. For en matrice er det et hul i udfaldsstykket, inden for profilen; for et stempel er det et hul eller råemnets kant uden for den. I begge tilfælde skal det ligge længere fra profilen end snitfugens forskydning.

**Højder.** Ét gennemløb gennem emnet. Profilen aflæses på oversiden, og banen programmeres i det nederste plan; undersiden skal ligge under oversiden.

**Betingelse.** Listen Condition tilbyder de betingelser, som den monterede maskine angiver. En betingelse, som maskinen ikke længere angiver, vises fortsat som "... (not stated by the machine)" (ikke angivet af maskinen), indtil du vælger en anden.

**Gennemløb og frigørelse.** **Add skim** tilføjer et gennemløb efter skrubsnittet. Vælg hvert trimsnits betingelse, vendemarkering og plads på listen. Brug knapperne til at flytte og fjerne for at ændre rækkefølgen. Trimsnit kan ikke kombineres med konicitet, 4 akser, holdetapper eller udbrænding. **Freed piece captured** angiver, at en opfanger, en magnet eller maskinens fastholdelse fanger det frigjorte stykke. Alternativt kræver **Hold with tabs** et udtrykkeligt angivet antal, en bredde, positioner på profilen og **Tab cut-off condition**. **Burn out the pocket (no core)** fjerner det indvendige med forskudte ringe; **Wall clearance** skal være mindst lig med snitfugens forskydning. En ufuldstændig frigørelsesplan afvises.

**Closing overlap** (overlapning ved lukning, lukkede profiler) fører snittet forbi samlingen med den angivne længde før frakørslen, så der ikke efterlades et mærke ved starten. Et trimsnit får samme overlapning. Den afvises med holdetapper, på et åbent forløb og ved en negativ længde. For et åbent forløb skærer siden **Centre** en slids langs forløbets linje: snitfugen brænder i begge sider, og ingen side bevares. Trimsnit virker også på åbne forløb. Hvert trimsnit går ind igen fra det fri uden for materialet ved forløbets startende. Et vendt trimsnit på et åbent forløb afvises med en meddelelse, der nævner det.

**Konicitet.** En positiv **Taper angle** gør profilen bredere nedad fra det øverste plan; en negativ gør den smallere. Maskinen skal angive en maksimal konicitet. En konicitet forskellig fra nul afvises ved Apply, hvis `edm.max_taper_deg` mangler, vinklen overstiger den, eller en U/V-maskine ikke har føringsplaner. U/V-maskiner bruger deres føringsgeometri. Styringer med vinkelord kræver i stedet en udtrykkeligt angivet retning for positiv vinkel og en hjørneregel i `edm.taper_angle` samt koderne for konicitet. CamCraft modellerer hjørnereglerne `mitre` og `cone`. En keglet tilkørsel, der møder et hjørne, afvises; flyt starthullet. En styring med vinkelord kan ikke skære forskellige øvre og nedre profiler.

**4-akse-profiler.** Vælg én øvre profil i det øverste plan og én nedre profil i det nederste plan. Vælg parring efter buelængde eller **By sync points**, og indstil **Twist tolerance**. Synkroniseringspar kan indtastes eller indsamles med **Pick sync points in the viewport**: klik på et hjørnepunkt på den øvre profil og derefter på et hjørnepunkt på den nedre profil. **Apply** gemmer parrene. En vifte kan holde det ene endepunkt stille, mens det andet gennemløber et stykke. Krydset rækkefølge af par, identiske frembringere og en tvetydig hel omdrejning ved et endepunkt afvises. Adskilte åbne forløb sys ikke sammen til en profil; vælg en flade eller én lukket kantkæde.

Hvor de to profiler drejer i forhold til hinanden, kan en ret tråd ikke ligge i overfladen mellem dem: den holder en afstand på op til vridningstolerancen. **Stand off** angiver hvor. **Only where the surface twists** (standard) skærer hver lige strækning på mål og holder kun tråden på afstand ved selve vridningen. **The same all round** holder hver strækning lige så langt på afstand, som den værste kræver. En vridning, der kræver mere end tolerancen, afvises dér, hvor den er.

**Verify tolerance.** Kontrollen før postprocessering læser modellens facetter. Facetterne på en loftet model ligger uden for dens sande overflade med op til den kordetolerance, modellen blev facetteret med, så et korrekt 4-akset snit kan blive aflæst som en indskæring i modellen på få mikrometer. Angiv den tolerance som snittets **Verify tolerance**: kontrollen lader så snitfugen gå så meget ind i facetterne og ikke mere, og rapporten angiver den dybeste aflæsning, den lod passere. 0 (standard) kontrollerer facetterne, som de er. En indskæring afvises altid med den dybeste aflæsning i enhver højde, så du kan se, om modellens tolerance forklarer den. Værdien skal være mindre end snitfugens forskydning og højst 0.25 mm.

Et snit med en **Taper angle** vurderes efter importfunktionens egen lovede kordetolerance, 0.005 mm. En model, der blev importeret med reduceret nøjagtighed, udvider aldrig den tolerance: en grov model gør kontrollen strengere, ikke lempeligere. En model, hvis nøjagtighed CamCraft ikke kender (et projekt gemt, før CamCraft registrerede gitterets nøjagtighed), afvises med en tekst, der nævner modellen; importer den igen for at give kontrollen en kendt nøjagtighed.

**Indvendige hjørner.** På **Geometry** er **Sharp inside corners at the wire radius** slået fra som standard: et hjørne, en not eller en hals, som snitfugen ikke kan nå, afvises. Slå den kun til, når trådens egen hjørneradius er acceptabel. Banen holder afstanden trådradius + gnistgab i et skarpt indvendigt hjørne, og dens noter angiver det største uskårne restmateriale og dets placering. For eksempel efterlader en 0.25 mm tråd med et gnistgab på 0.02 mm en hjørneradius på 0.145 mm. Det tilladte restmateriale giver mulighed for skarpe hjørner på 60 grader eller mere; det giver ikke mulighed for vilkårligt smalle noter eller spidse hjørner. En afvisning med teksten "even with sharp inside corners stated" (selv med skarpe indvendige hjørner angivet) betyder, at restmaterialet overstiger dette mål for trådradius + gab. Åbn hjørnet til mindst 60 grader, afrund det i modellen, eller vælg en betingelse med tyndere tråd.

Noten nævner også de smalle indsnit: et lavvandet indsnit eller en not, der er smallere end to gange trådradius + gab, forbliver uskåret, og noten oplyser dette med den bredde. Med trimsnit angiver noten, hvad det sidste gennemløb efterlader, fordi intet gennemløb ligger nærmere profilen end det sidste; den slutter med "(after the last pass, skim N)" (efter det sidste gennemløb, trimsnit N) og erstatter noten for skrubgennemløbet.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Monter **AGIECUT Classic 2S (template)**, og konfigurer den til den installerede maskine. I maskinens **EDM**-indstillinger skal du tilføje skrubbetingelsen `AGIE_QN2` for koldarbejdsstål (materiale 0001) og Berco Cut 0.25 mm tråd. Indstil gnistgabet for forhåndsvisningen til 0.005 mm. Brug et rektangulært råemne inden for XY-området på 350 × 250 mm med det første, uroterede emnenulpunkt på råemnets overside. Gnistgabet for forhåndsvisningen placerer tråden i CamCraft. Styringen bruger sin egen teknologi til at forskyde den nominelle kontur.

Generer en lodret **Wire Contour**, og vælg **Agie Wire EDM (AgieVision)** i **Post**. Vælg **One program** og en ny jobmappe. Indstil **Separation cut length (mm)** til 1.0 for lukkede snit og 0 for en åben afskæring. Jobbet åbnes med nul gnisttrin. Hold dets ISO-, SBR- og SBL-filer samlet. Gennemgå den effektive kvalitet, og tildel den tilsvarende TECCUT-teknologi på styringen. Kontroller det faktiske nulpunkt, vandringen og forskydningerne i FORMALCHECK og GRAFICHECK, før du skærer. Kontroller adskillelsen og understøtningen for hvert frigjort stykke ved lukkede snit.

### QN2: materialetykkelse og forskydninger

For et modelleret stempel accepterer QN2 de målte materialetykkelser nedenfor. Matricen, den lige afskæring, gruppen med to stempler og DXF-buestemplet kræver hver især et 20 mm råemne. Målene i tabellen er i millimeter.

| Råemnetykkelse | Grovsnit | Trimsnit 1 | Trimsnit 2 | Trimsnit 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft bruger den målte grovforskydning for den valgte tykkelse til at kontrollere hjørnerne. Margenen på lige flader omfatter trådradius og rundes op til 0.4 mm ved disse tykkelser. Skarpe udvendige hjørner kan kræve mere plads. Postprocessoren afviser tykkelser uden for tabellen.

### Modelleret stempel med indvendige hjørner

Brug ét lukket, lodret solid med flade ender i råemnets planer. Vælg hele stemplet, og sæt **Side** til **Punch**. Bekræft **Freed piece captured**. Placer hele trædehullet på 2 mm i spildmaterialet inde i råemnet. Den vinkelrette tilkørsel kræver mindst 3 mm fra hullet og mindst 3 mm lige flade på hver side af indkørslen.

Et indadgående hak kan godkendes, hvis grovforskydningen når hvert nominelt hjørne inden for 0.002 mm. CamCraft kontrollerer også, at der er plads til hjørnesamlingerne på hvert segment, og at trådens sweep går fri af ikke-tilstødende flader. CamCraft afviser et hak, der er for snævert, eller et stempel uden en fri tilkørsel fra en udvendig flade.

### Konveks gennemgående åbning

På **Geometry** skal du vælge hele den øverste rand af én konveks gennemgående åbning i en lodret plade på 20 mm og sætte **Side** til **Die**. Bekræft **Freed piece captured**, når opspændingen holder udfaldsstykket. CamCraft kontrollerer den valgte rand mod åbningen i fuld højde og afviser en blind bund, en ufuldstændig rand eller pladens yderkant.

Placer hele trædehullet på 2 mm inde i åbningen. Tilkørslen skal nå en lige væg inde fra åbningen og gå fri af de øvrige vægge. CamCraft kontrollerer den tilbageblivende plade og rækkevidden i hjørnerne med grovforskydningen på 0.245 mm. Et retvinklet hjørne består ikke kontrollen af rækkevidden. Jobbet angiver matricesiden, så styringen forskyder ind i åbningen.

### Lige åben afskæring

På **Geometry** skal du vælge én lige kant parallel med X eller Y på det tilbageblivende solid i fuld højde, hvor kanten når til modstående flader på råemnet på 20 mm. Vælg **Left** eller **Right** for at lægge snitfugen på spildsiden, og fjern markeringen i **Start hole stated**. Sæt **Run-out clearance** til højst 3.6 mm.

I **Passes** skal du bekræfte **Both pieces clamped through all passes** og **Stock centered in installed XY travel**. Postprocessoren forlænger snittet 4 mm ud i fri luft uden for materialet i hver ende og placerer separate punkter for indkørsel og udkørsel 3 mm mod spildsiden. Den kontrollerer råemnets hjørner og vandringen med grovforskydningen og trådradius. Opspændingen registrerer den valgte side og to endepunkter uden for materialet med nul separation.

### To stempler i ét job

Brug to **Wire Contour**-operationer på det samme råemne på 20 mm og den samme opspænding. Vælg et forskelligt komplet stempel til hver operation. Brug den samme tråd og den samme QN2-betingelse. Angiv trædehullet, og bekræft opfangningen for hvert stempel. Skæreområderne skal have et tydeligt mellemrum langs X eller Y. Hvert område omfatter stemplet, dets hul og tilkørsel, det fjerneste grovhjørne og trådradius. CamCraft afviser hele jobbet, hvis områderne ikke kan adskilles langs nogen af akserne.

Brug et jobnavn på op til syv store bogstaver eller cifre, der begynder med et bogstav. Jobbet har to ISO-objekter, ét SBR og ét SBL. Tildel teknologi, og kontrollér frigørelsesrækkefølgen for hvert arbejde på styringen.

### DXF-stempel som cirkel eller racetrack-form

Importer en DXF, placer den på råemnets top, og vælg én lukket kæde i **Geometry** til et opfanget lodret **Punch**. Brug et råemne på 20 mm og QN2. En cirkel kræver en radius på 6 til 15 mm og en vandret eller lodret radial tilkørsel. En racetrack-form kræver to lige store tangerende halvcirkler og to lige sider parallelle med X eller Y, hver mindst 6 mm lang. Placer hullet mindst 3 mm fra profilen, og kør ind i racetrack-formen gennem en lige side med mindst 3 mm lige væg på hver side af indkørslen.

Postprocessoren kræver, at centre, radier og endepunkter ligger på ISO-gitteret med fem decimaler. Den kontrollerer, at grovsnittet går fri af resten af tegningen og holder sig inden for råemnet. Forhåndsvisningen bruger en polygon omkring buerne. AgieVision-ISO-objektet skriver nominelle `G03`-buer mod uret med inkrementelle `I`- og `J`-centre.

### Rekvirer CCB035 til ét stempel

Til ét lukket polygonstempel i 20 mm stål med Berco Cut-tråd på 0.25 mm skal du tilføje grovbetingelsen `AGIE_BERCO_RA035` med det samme forhåndsvisningsgab på 0.005 mm og vælge den i **Passes**. Jobbet rekvirerer **CCB035** med Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm og hastighedsindstillingen aktiveret. Det åbner med nul erosionstrin. Andre tykkelser, matriceåbninger, åbne afskæringer, stempelgrupper og DXF-buestempler afvises med denne betingelse.

Før du tildeler teknologien, skal du kontrollere, at TECCUT viser `TYPE:VS` og forvælger `estbca25nsn060b035020`. Kontrollér de fem forskydninger i rækkefølge: 0.234, 0.189, 0.154, 0.139 og 0.129 mm. CamCraft bruger den første forskydning til sine frigangskontroller for grovsnittet. Stop, hvis teknologien eller forskydningerne afviger. Ra 0.35 µm er en rekvireret overfladefinish.

### Anmod om Cobra Cut D 0.25 mm til ét 40 mm stempel

Til ét lukket polygonstempel i 40 mm stål med Cobra Cut D-tråd på 0.25 mm skal du tilføje grovbetingelsen `AGIE_COBRA_RA030` (kvalitet **CCD030**, Ra 0.30 µm, 4 gennemløb) eller `AGIE_COBRA_RA070` (kvalitet **CCD070**, Ra 0.70 µm, 3 gennemløb) med det samme forhåndsvisningsgab på 0.005 mm. Både stykket og arbejdet angiver Cobra-tråden. Kontrollér forskydningerne i rækkefølge: 0.250, 0.170, 0.145 og 0.135 mm for CCD030; 0.245, 0.165 og 0.140 mm for CCD070. Andre tykkelser, matriceåbninger, åbne afskæringer, stempelgrupper og DXF-buestempler afvises med disse betingelser.

### Nominel inspektion til Classic Cut 2S

Brug **Setup → Post → Agie nominal inspection** til at oprette en inspektionsopspænding ud fra én lukket DXF-åbning. Brug et referenceråemne på 10 mm med emnets Z-nulpunkt på dets top og et trådværktøj på 0.25 mm. Angiv centrum for et trædehul på 3 mm, der kan være helt inde i åbningen. Vælg den gemte operation, og brug **Export Agie inspection setup**.

AgieVision-eksporten indeholder den nominelle geometri og nul arbejdstrin. Brug den til at inspicere geometrien på styringen. Se [proceduren for inspektionseksport](@/guide/automate/mcp.md#agie-nominal-inspection) for CLI- og MCP-kommandoerne og styringens kontrolmeddelelser.

## Afvisninger for trådkontur (Wire Contour)

Ved **Apply** eller oprettelse, om betingelsen:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (en trådkontur kræver en trådgnistmaskine monteret på sin opspænding - maskinens EDM-betingelser angiver tråddiameteren og gnistgabet);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (en trådkontur nævner ingen EDM-betingelse) - vælg en på fanen Passes; "it states none - add edm.conditions to the machine file" betyder, at maskinfilen ikke angiver nogen;
- "machine ... states no EDM condition \"...\" (it states ...)" - id'et findes ikke i maskinfilen;
- "machine ...: EDM condition \"...\" states no gap" (eller "no wire_diameter") - tilføj det manglende tal til den betingelse.

Ved **Generate**, om geometrien og starthullet (hver begynder med "wire contour:" (trådkontur)):

- "no profile to cut" (ingen profil at lave snit i);
- En åben profil med siden Die eller Punch: brug Left eller Right til et understøttet åbent snit. Flere lukkede profiler kræver separate operationer og starter.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profilen krydser sig selv - en trådbane kan ikke krydse sin egen snitfuge);
- En profil uden areal, eller en hals, not eller et indvendigt hjørne, der er snævrere, end snitfugen tillader: ret profilen, eller brug en betingelse med tyndere tråd.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (intet starthul er angivet - snittet i en lukket profil starter fra et trædepunkt; tråden kan ikke trædes gennem massivt materiale) - sæt flueben ved **Start hole stated**, og angiv X og Y;
- Et starthul på banen eller inden for dens snitfugeforskydning: flyt hullet længere væk fra profilen. På en matrice trædes tråden inde i udfaldsstykket; på et stempel trædes den uden for den maskindel, der beholdes.
- "the workpiece's bottom (...) does not stand below its top (...)" (emnets bund ligger ikke under dets top).

Du kan klikke på en meddelelse, der nævner et sted, for at indramme stedet i visningen. For andre meddelelser, se [Fejlfinding](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Sænkgnistning

En sænkgnistmaskine (die-sink) brænder et hulrum ved at føre en formet elektrode ned ad Z ind i emnet; elektrodens flade afbildes i maskindelen, et gnistgab større. CamCraft leveres med to typer sænkgnist: **Sinker Burn**, en indstikning til dybden (med en valgfri orbit-bevægelse ved bunden), og **Sinker Side Burn**, den samme indstikning efterfulgt af én sidelæns bevægelse, der skubber én væg udad.

**En sænkgnistmaskine.** Begge typer kræver en opspænding, hvis maskinfil erklærer typen `sinker_edm`, og den fil skal angive en Z-akse ("Z axis: required for a sinker EDM machine"). Der følger ingen maskinfil til sænkgnist med. Båndgruppen **Sinker EDM** vises kun, når en sådan maskine er monteret. På alle andre maskiner afvises operationen ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), og en sænkgnistmaskine tager ikke imod fræsning, drejning, plasma- eller trådarbejde.

**Elektroden er et biblioteksværktøj.** I modsætning til tråden er elektroden et værktøj af typen **Sinker electrode** i værktøjsbiblioteket. Dens flade kan være en rektangulær blok med skarpe hjørner eller en lukket kontur ekstruderet langs Z. MCP-kommandoen `electrode_from_faces` udleder en elektrode fra flader i et formværktøjshulrum, herunder afrundede lommer, L-former og roterede rektangler. Brug `list_features` til at finde den vandrette bund og alle plane lodrette vægge. Angiv disse valg, et `undersize` eller et maskin-`condition`-id (ikke begge), holderens `stub` og `pickup`-forskydningen. En valgfri `orbit`-radius reducerer også elektrodens kontur. Gnistkontrollen anvender betingelsens gnistgab på den udledte flade. På værktøjssiden:

| Værktøjsfelt | Betyder |
|---|---|
| Elektrodens X-mål | gnistfladens mål langs X |
| Elektrodens Y-mål | gnistfladens mål langs Y |
| Sporlængde | elektrodens længde under holderen: den største dybde, den kan gniste, uden at holderen begraves |
| Skaftlængde | pickup-forskydningen fra elektrodens øverste flade op til det pickup, som styringen måler den fra |

For en elektrode, der er defineret som et legeme, er X og Y konturens udstrækning. Projektet og værktøjsbiblioteket bevarer denne kontur; det afvises at ændre et mål uden en tilsvarende kontur. Værktøjets forhåndsvisning forbliver rektangulær, så den viser ikke legemets faktiske tværsnit.

En elektrode drejer ingen spindel, så dens omdrejningstal (rpm) er 0, og den har ingen hjørneradius. Værktøjet afvises, når det angiver andet:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (en sænkgnistelektrode drejer ingen spindel – dens omdrejningstal skal være nul);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (en sænkgnistelektrode angiver sit Y-mål i sin bredde; dens diameter er X-målet);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (en sænkgnistelektrodes flade har skarpe hjørner – en hjørneradius modelleres ikke).

En sænkgnistoperation monterer kun en sænkgnistelektrode, og ingen anden type monterer en: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (ingen sænkgnistelektrode blandt værktøjerne – en Sinker Burn-operation arbejder med en; føj den til værktøjsbiblioteket) eller "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (en Sinker Burn-operation arbejder med en sænkgnistelektrode).

**Betingelser.** Maskinfilen opfører sine betingelser under `edm.conditions`, ligesom for en trådgnistmaskine. En sænkgnistbetingelse angiver et `gap` (gnistgabet pr. side, over 0 og højst 0.5 mm) og kan angive et `undersize` (det undermål pr. side på elektroden, som den ønsker, højst 1 mm og ikke mindre end gnistgabet); den angiver aldrig en `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Gnistningen læser kun gnistgabet: elektrodens spids stopper så langt over gnistbunden.

**Orbit.** En Sinker Burn kan udføre orbit ved bunden. Maskinfilen angiver, hvilke mønstre dens styring tilbyder, under `edm.orbits` (hver med en `kind` - `circular`, `vector` eller `planetary` - og styringens eget `word` for den), og den største orbitradius, den tillader, `edm.max_orbit_radius`. Ingen af delene antages: en maskine, der ikke opfører nogen orbit, accepterer ingen, og en, der ikke angiver et maksimum, accepterer heller ingen.

**Postprocessering.** Postprocessoren "Sinker EDM (ISO)" betjener en sænkgnistmaskine, og den er den eneste, der gør det: enhver anden postprocessor stopper med "... does not serve ..., a sinker EDM machine". Den skriver selv bevægelsesordene og henter alle EDM-koder fra maskinfilens `edm.codes` - enhedsordet (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, eventuelt `{f}`) og `end`. En kode, som maskinen ikke angiver, stopper postprocessoren med kodens navn. Den skriver en lige Sinker Burn og aksejusterede sideværts tilspændinger for en Sinker Side Burn. En sideværts tilspænding skal holde konstant Z og en positiv tilspændingsværdi. Maskinen skal have `edm.codes.side` med `{x}`, `{y}`, `{z}` og `{f}`. En sideværts bevægelse under programmets opløsning afvises. En betingelse, som maskinens `edm.conditions` ikke opfører, og en orbit afvises, og meddelelsen nævner dem ved navn. Ikke afprøvet på en rigtig EDM-styring.

**Verifikation.** Programvurderingen udfører ved hver bevægelse snit i materialet med elektrodens flade, forøget med gnistgabet. En elektrode, der er defineret som et legeme, bruger sin faktiske kontur; en rektangulær elektrode bruger sin kasse. Materialevisningen tegner endnu ikke en sænkgnistelektrode og siger det: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn".

## Sinker Burn

<!-- catalog:examples:start -->
**Eksempler**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Set fra siden: en elektrode, der laver en indstikning i et formværktøjshulrum og kører tilbage.](../../../operation-paths.svg#SinkerBurn)

**Til:** gnistning af et formværktøjshulrum med samme form som elektrodens flade, lige ned i Z. Elektroden kører i ilgang til tilkørselsplanet over gnistpunktet, kører med tilspænding ned til gnistdybden (med spidsen et gnistgab over gnistbunden), udfører eventuelt orbit dér for at udvide hulrummet sideværts og kører i ilgang op igen. Vælg den til et blindt formværktøjshulrum, en forstærkningsribbe eller en detalje, som et fræsningsværktøj ikke kan nå; én operation er én indstikning i ét punkt.

**Valg:** gnistpunktet indtastes som X og Y; det er centrum af elektrodens flade. En orbit har også de valgfrie rækker **Orbit start stated** og **Orbit exit stated** med indtastede X- og Y-koordinater. En Sinker Side Burn har rækkerne **Side move start stated** og **Side move exit stated**. Det er indtastede punkter, ikke valg i visningsvinduet. En lige indstikning uden orbit har ingen start- eller udkørselspunkter.

| Fane | Indstilling | Standard |
|---|---|---|
| Geometry | Gnist ved X / Gnist ved Y | 0 / 0 |
| Geometry | EDM-betingelse | (tom) - indtast maskinens betingelses-id |
| Højder | Tilkørselsplan | udkastets sikkerhedsafstandsplan |
| Højder | Emnets overside | modellens overside |
| Højder | Referenceniveau for formværktøjshulrummets bund | modellens underside |
| Gennemløb | Dybde fra | Emnets overside (dybde nedad); eller formværktøjshulrummets bund (afstand opad); eller elektrodens spids (nedad fra tilkørslen) |
| Gennemløb | Dybde | 5 mm |
| Gennemløb | Rotér visning | Ingen (almindelig indstikning); eller cirkulær, vektor, planetarisk |
| Gennemløb | Orbitradius | 0.1 mm, når et mønster vælges første gang |
| Gennemløb | Vektorer (kun vektor) | 4, fra 1 til 72 |
| Gennemløb | Omgange (kun planetarisk) | 1, fra 1 til 20 |
| Tilspændinger | Servotilspænding | 50 mm/min |

Der er ingen fane for tilkørsel/frakørsel: elektroden går lige ned.

**Dybde.** Dybden regnes fra det referenceniveau, du vælger: nedad fra emnets overside, opad fra referenceniveauet for formværktøjshulrummets bund (en afstand, der efterlades over den; 0 gnister præcis til den) eller nedad fra tilkørselsplanet. Uanset hvad du vælger, må gnistbunden ikke komme forbi referenceniveauet for hulrummets bund eller modellens laveste punkt, og den skal ligge under emnets overside.

**Orbit.** En cirkulær orbit kører én gang rundt i en cirkel med orbitradius ved gnistbunden; en vektororbit går ud og tilbage langs det angivne antal jævnt fordelte retninger; en planetarisk orbit bevæger sig udad i en spiral over det angivne antal omgange og kører derefter cirklen. Hver af dem vender tilbage til centrum før tilbagekørslen. Mønsteret skal være et, som maskinen opfører, og radius skal være inden for dens maksimum.

Noterne til den genererede bane angiver dybden og referenceniveauet, gnistbunden og spidsens Z, gnistgabet og referenceniveauet for formværktøjshulrummets bund samt orbittens mønster, radius og antal bevægelser.

**Dimensionering til skrub og slet.** **Electrode pass** vælger Single electrode (én elektrode), Rough (med undermål) eller Finish (på mål). Rough og Finish angiver også **Finished cavity X/Y**. Betingelsens undermål dimensionerer elektroden. Målkontrollen medregner to gange summen af gnistgabet og orbitradius i XY. En skrubelektrode skal holde sig inden for det færdige formværktøjshulrum; en sletelektrode skal nå dets mål. Spidsens afstand til bunden er undermålet minus orbitradius. En vektororbit til slet kræver et antal retninger, der er deleligt med fire, for at nå alle fire vægge. En orbit, der gnister for meget eller efterlader en sletgnistning under mål, afvises.

**Lag og slid.** **Layer step** kan opdele indstikningen i lag. **Measured wear** og **Measured over** angiver den tabte længde i forhold til den gnistede dybde. De to værdier kræves sammen. Målt slid har forrang for betingelsens slidrate; uden nogen af delene gnistes der uden korrektur. Banens noter angiver slidraten, lagtrinnet, den dybeste kommanderede spidsposition og den resterende elektrodelængde. Korrekturen er stadig underlagt kontrollen af bunden og af elektrodelængden.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Eksempler**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Set fra siden: en elektrode, der laver en indstikning, bevæger sig mod den ene væg og vender tilbage.](../../../operation-paths.svg#SinkerSideBurn)

**Til:** at flytte én væg i et gnistet formværktøjshulrum et lille stykke udad efter indstikningen. Elektroden laver en indstikning som ved en Sinker Burn, kører derefter med tilspænding sideværts langs én akse med det stykke, du angiver, vender tilbage til centrum og kører i ilgang op. Vælg den til at færdiggøre eller dimensionere én side af et hulrum med en elektrode fremstillet med undermål; til en ensartet udvidelse på alle sider skal du i stedet bruge orbit i en Sinker Burn.

Fanerne Geometry, Heights og Feeds (tilspænding) samt **Depth from** og **Depth** under Passes er de samme som for Sinker Burn, med de samme standardværdier. I stedet for orbit har Passes:

| Fane | Indstilling | Standard |
|---|---|---|
| Gennemløb | Gnistet væg | +X-væg; eller -X-væg, +Y-væg, -Y-væg |
| Gennemløb | Væggen flyttes med | 0.1 mm |
| Gennemløb | Elektrodens undermål | 0.2 mm (pr. side) |

**Tilladt forskydning.** Elektroden er mindre end det færdige formværktøjshulrum med sit undermål på hver side; gnistgabet bruger allerede en del af det. Derfor må væggen højst flyttes med undermålet minus betingelsens gnistgab. En større bevægelse ville gniste ind i maskindelen og afvises med en meddelelse, der nævner den; den afkortes aldrig for dig. Startværdierne er et udkast, som du skal redigere, ikke værdier for din maskine.

Noterne til den genererede bane angiver bevægelsen og dens væg, gnistningens Z og spidsens Z, undermålet, gnistgabet og den resterende tilladte forskydning.

Side Burn tilbyder også **Layer step**, **Measured wear** og **Measured over**. Kun målt aksialt slid anvendes; betingelsens slidhastighed alene kompenserer ikke en sidebrænding. Sidebevægelsen og returbevægelsen kører ved den sidste kompenserede spidsposition. Slid på siden gør ikke sidebevægelsen længere.

## Afvisninger ved sænkgnist

Ved **Apply** eller oprettelse, om tallene for en sidebrænding (hver meddelelse begynder med "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (en sidelæns værdi på ... flytter ingen væg - angiv en positiv, endelig værdi);
- "an electrode undersize of ... per side is not a finite, non-negative number" (et elektrodeundermål på ... pr. side er ikke et endeligt, ikke-negativt tal);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (en sidebevægelse på ... mod ... brænder ind i maskindelen - den overstiger elektrodens undermål ... pr. side);
- når en betingelse er navngivet, også de afvisninger for betingelsen og den tilladte flytning, der er anført under Generate nedenfor.

Ved **Generate**, om maskinen og betingelsen (meddelelserne for sidebrændingen siger "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (en Sinker Burn brænder på en sænkgnistmaskine; opspændingens maskine er en ...);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn navngiver ingen EDM-betingelse - navngiv en af betingelserne for maskinen ...; dens gnistspalte bestemmer elektrodens placering) - skriv en på fanen Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (maskinen ... angiver intet EDM-afsnit og derfor ingen betingelse ...) - føj et `edm`-afsnit med `conditions` til maskinfilen;
- "machine ... states no EDM condition \"...\"" (maskinen ... angiver ingen EDM-betingelse ...) - id'et findes ikke i maskinfilen;
- "machine ...: EDM condition \"...\" states no gap" (maskinen ...: EDM-betingelsen ... angiver ingen gnistspalte) - føj gnistspalten til den betingelse.

Om orbitalbevægelsen (kun Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (maskinen ... har ingen orbitalbevægelse af typen ... under edm.orbits - brænd uden orbitalbevægelse, eller vælg et mønster, som maskinen tilbyder);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (maskinen ... angiver ingen maksimal orbitradius (edm.max_orbit_radius) - en orbitalbevægelse af typen ... kan ikke kontrolleres mod den);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (orbitradius ... for ... overstiger den maksimale orbitradius ... for maskinen ...);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (sænkgnist-orbit: en orbitalbevægelse af typen ... med radius ... bevæger intet - angiv en positiv radius).

Om dybden og elektroden (hver meddelelse begynder med "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (en dybde på ... fra ... brænder intet - angiv en positiv dybde);
- "the servo feed ... must be positive" (servotilspændingen ... skal være positiv);
- "the cavity floor datum (...) stands above the work top (...)" (referenceniveauet for formværktøjshulrummets bund (...) ligger over emnets overside (...));
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (en dybde på ... fra ... når Z ..., forbi referenceniveauet for formværktøjshulrummets bund ved Z ...) - brænd mindre dybt, eller sænk referenceniveauet, hvis formværktøjshulrummet virkelig går dybere;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (en dybde på ... fra ... når Z ..., forbi modellens bund ved Z ...);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (brændingens bund Z ... går ikke ind i emnet (emnets overside er Z ...));
- "the approach plane Z ... must stand above the work top Z ..." (tilgangsplanet Z ... skal ligge over emnets overside Z ...) - hæv tilgangsplanet på fanen Heights;
- En gnistspalte, der er lige så stor som brændedybden: brænd dybere, eller vælg en mindre gnistspalte, så elektroden går ind i emnet.
- En brænding, der er dybere end elektrodens længde: brug en længere elektrode, eller brænd mindre dybt, så elektrodeholderen bliver over emnet.

Om den tilladte flytning ved sidebrænding (hver meddelelse begynder med "sinker side burn:"):

- En gnistspalte, der er større end elektrodens undermål: vælg en betingelse, hvis gnistspalte passer til undermålet.
- En flytning, der er større end undermålet minus gnistspalten: flyt væggen mindre, eller brug en elektrode med større undermål.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (en Sinker Side Burn bevæger sig langs én akse - den kan ikke have en orbitalbevægelse (brug en Sinker Burn til orbitalbevægelse)).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
