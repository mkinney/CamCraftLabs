+++
title = "Operationer"
description = "Operationstyperne, deres indstillingsfaner og generering af værktøjsbaner."
sort_by = "weight"
weight = 3
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

En operation er ét bearbejdningstrin: et værktøj, et område, der skal bearbejdes, og hvordan snittet udføres. Båndet viser de operationsgrupper, som den monterede maskine kan køre, så et dokument til en fræsemaskine har ingen operationer til drejning, og et dokument til en drejebænk har ingen 3D-fræsning. En fræse-drejemaskine (en drejebænk med drevne værktøjer) viser begge.

## Operationstyper

| Gruppe | Operationer |
|---|---|
| 2D-fræsning | Planfræsning, Kontur, Lomme, Not, Trochoidal not, Not med modslip, Sporing, Adaptiv, Forskydning, Gravering, V-gravering, Affasning, Cirkulær, Gevind |
| 3D-fræsning | 3D-lomme, 3D-færdigbearbejdning, Afgratning |
| Boring | Bor, Udboring, Sonde |
| Fleraksebearbejdning | 5-akset kontur, 5-akset parallel, Swarf, Avanc. Swarf, Kontur med drejeakse, Parallel med drejeakse, Forskydning med drejeakse, Flow med drejeakse, Styret med drejeakse, Skrubning med fleraksebearbejdning, 5-akset flow, Kontur med fleraksebearbejdning, Afgratning med fleraksebearbejdning |
| Drejning | Plandrejning, Profilskrubning, Profilfærdigbearbejdning, Notskrubning, Notfærdigbearbejdning, Afstikning, Gevinddrejning, Affasning, Konus, Flere gennemløb, Formdrejning, Udboring |
| Plasma | Plasmaprofil, Kørnermærkning |
| Trådgnistning | Trådkontur |
| Sænkgnistning | Sænkgnistning, Sidegnistning |
| Vandstråle | Vandstråleprofil |
| Laser | Laserprofil |

Hver type 3D-fræsning har sit eget afsnit med indstillinger, standardværdier og almindelige afvisninger i [Operationer til 3D-fræsning](@/guide/operations/operations-3d.md).

Nogle typer har flere strategier. 3D-typerne omfatter adaptiv skrubning pr. niveau samt færdigbearbejdning med vandlinje, parallel, scallop, radial, spiral, morph, flow, pencil og stejl/flad. Bor omfatter cyklusser til centerboring, boring, dybdeboring i trin, dybhulsboring, gevindskæring og udboring, og **Detect holes** finder hullerne i modellen for dig. Operationer til fræsning kan også indekseres (3+2) til et vippet plan på en maskine, der kan vippe.

Hver type 2D-fræsning og huloperation har sit eget afsnit med indstillinger, standardværdier og almindelige afvisninger i [Operationer til 2D-fræsning](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Indstillingsfanerne

En operations side grupperer indstillingerne på faner. En type viser kun de faner, den har indstillinger til. 2D-kontur er undtagelsen: dens side er én kolonne med sammenfoldelige grupper med et statusbånd øverst (se [2D-kontur](@/guide/operations/operations-2d.md#2d-contour)).

Fanerne er:

- **Geometry:** værktøjet, og hvad der skal skæres i snittet. Vælg flader, kanter eller sløjfer i viewporten, og indstil derefter inddæmning, forskydning, forlængelse og ekstra eller åbne begrænsninger, hvor typen har et område. Når **Source** er sat til Selection, vises knappen **Align WCS (3-2-1)** kun for typer, der tager valg af referenceelementer (en plan flade, en lige kantkæde og et hjørnepunkt eller en boring). Flow med drejeakse, Styret med drejeakse, Kontur med fleraksebearbejdning, Trådkontur, Sænkgnistning og Sidegnistning med sænkgnist tager ingen sådanne valg, så de viser ingen knap.
- **Heights:** højderne for sikkerhedsafstand, tilbagekørsel, top og bund, og hvorfra hver af dem måles.
- **Passes:** sideværts fremrykning, skæredybde, sletspån og typens egne strategiindstillinger.
- **Lead in / Lead out:** værktøjets tilkørsel, flytning mellem niveauer og frakørsel fra snittet samt forbindelserne mellem snittene.
- **Feeds:** spindelomdrejningstal og tilspændinger.
- **Machine:** kun på de få typer, der styrer deres egen maskinfunktion.

Ændringer på en side afventer, indtil du klikker på **Apply** eller {{ <icon name="act-generate" /> }} **Generate**. **Close** og et skift til en anden side anvender dem også; **Discard edits** i sidens menu med flere valg kasserer dem. Anvendte ændringer kan fortrydes med Ctrl+Z (Cmd+Z på macOS).

Hver type drejning har sit eget afsnit med indstillinger, standardværdier og almindelige afvisninger i [Operationer til drejning](@/guide/operations/operations-turning.md).

## Hvad et klik vælger

**Pick**-knapper har en svag markeringsfarve, når de er inaktive. En aktiveret knap bruger den fulde markeringsfarve og en kontur. Dette markerer det aktive valgmål. Hold markøren over en valgt flade, kant eller et valgt hjørne i viewporten for at fremhæve dens række på fanen Geometry.

Alle sider, der tager et valg fra viewporten (operationsgeometri, begrænsninger, justering af opspændingen, emneholderens sammenkoblinger, emnets nulpunkt), følger den samme regel:

- **En flade er hele fladen.** Når du klikker et vilkårligt sted på en plan flade eller på en glat, krum væg, vælges hele fladen, aldrig en af de trekanter, som modellen er tegnet med.
- **Et klik vælger én flade; et dobbeltklik vælger de tangerende flader.** Et almindeligt klik vælger den ene flade under markøren. Et dobbeltklik tilføjer de flader, der fortsætter fra den uden knæk (en afrunding og de vægge, den forbinder), i samme fortrydelsestrin som det første klik. Tippet i fladetilstand siger det: "Click: one face · Double-click: tangent faces". En rektangelmarkering giver ét element for hver plane eller krumme flade. **Do not touch** følger samme regel: et klik beskytter én flade, og et dobbeltklik beskytter det tangerende bånd.
- **En kant er en rigtig modelkant:** hvor to flader mødes i et knæk, eller den åbne rand på et åbent flademodel-legeme (sheet). Linjerne mellem trekanterne inde i en flade eller rundt om en glat væg kan aldrig vælges.
- **Et punkt er et hjørne**, hvor modelkanter mødes, eller enden af en åben kant. En vertex inde i en flade eller langs en rund kant er ikke et punkt.
- **Kun det, du kan se.** Et klik tager den forreste overflade og kun en kant eller et hjørne, når den eller det er synligt dér. Intet bag maskindelen vælges gennem den; drej visningen for at nå det.
- **Kun det, siden beder om.** Tæt på en feature vinder et hjørne over en kant og en kant over en flade, men kun blandt de typer, siden tager imod: et plan vælges med en flade, så det snapper aldrig til en kant.

Kanttilstand vælger fladen mellem kanterne, når der ikke er nogen kant under markøren; Alt+klik (Option+klik på macOS) vælger et enkelt kantsegment i stedet for hele kæden. Samme regel gælder for de valg, en AI-agent foretager via MCP med feature-id: et id, som et klik ikke kunne have valgt, afvises, og meddelelsen nævner det ved navn.

## Rækkefølge

Operationerne postprocesseres i den rækkefølge, browseren viser dem i. Hvilken rækkefølge du skal vælge, og hvorfor, er beskrevet i [Operationernes rækkefølge](@/guide/check-and-post/order-of-operations.md).

## Snitopskrifter

En snitopskrift gemmer indstillingerne fra en operation, der gav et godt snit, så du kan bruge dem igen på anden geometri. Den indeholder operationens type, dens værktøj, alle parametre (dybder, fremrykdybde, tilspændinger, holdetapper, til- og frakørsler, ramper) og det gældende emnemateriale. Opskrifterne gemmes i dit eget opskriftsbibliotek, ikke i dokumentet.

- **Gem:** højreklik på en operation i browseren, og vælg **Save as Cut Recipe**. Skriv et **Recipe name**, og klik på **Save**. Hvis navnet allerede findes i biblioteket, bliver du spurgt, før den pågældende snitopskrift erstattes.
- **Anvend:** højreklik på rækken **Operations**, og vælg **Apply Cut Recipe…**. Vælg en snitopskrift, og klik derefter på **Apply to Current Pick** for at tilføje operationen på den model eller geometri, du valgte, før du åbnede listen, eller på **Apply to Stock**. Den nye operation er ét fortrydelsestrin og genereres ikke, før du genererer den.

En opskrift afvises, og meddelelsen nævner den ved navn, når dens værktøj ikke længere findes i dokumentet, eller når dens materiale ikke er det gældende materiale; alle kontroller af en ny operation gælder også. Via MCP gør `save_cut_recipe`, `list_cut_recipes` og `apply_cut_recipe` det samme. I det åbne vindue venter en agents `save_cut_recipe`, `rename_cut_recipe` eller `delete_cut_recipe` på, at du tillader filskrivningen.

Denne opskrift er ikke det samme som snitdataene for et vandskærings- eller laserværktøj (pr. materiale og tykkelse) på siden [Maskiner](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generering

{{ <icon name="act-generate" /> }} **Generate** beregner værktøjsbanen og kontrollerer den. En operation kan være i en af tre tilstande (vist med dens ikon i browseren):

- {{ <icon name="badge-never" /> }} **Never generated:** den er aldrig blevet genereret.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** noget, den afhænger af (modellen, råemnet, værktøjet, nulpunktforskydningen eller dens egne indstillinger), er ændret, siden den blev genereret. Generér den igen.
- {{ <icon name="badge-ok" /> }} **Up to date:** den cachede værktøjsbane svarer til sine inddata.

I desktopappen genereres en værktøjsbane i baggrunden. Mens det sker, viser et kort øverst midt i visningsvinduet **Generering** med operationens navn, "(2 of 5)", når flere operationer venter på tur, de sekunder, genereringen har kørt, en statusbjælke og knappen **Cancel generation**. Kortet forsvinder, når værktøjsbanen er færdig, når genereringen afvises (årsagen bliver stående i kortet **Issues**), eller når du annullerer. Cancel bevarer den gamle værktøjsbane og fjerner de operationer, der venter.

Vinduet kan stadig bruges imens: du kan dreje visningen, markere og redigere. Hvis du redigerer, fortryder eller sletter operationen, mens den genereres, kasseres resultatet, og en meddelelse beder dig om at generere den igen, så et gammelt resultat aldrig overskriver nyere indstillinger. **Regenerate all stale** bruger den samme baggrundsproces og det samme statuskort. Hele gruppen af resultater indsættes som ét trin, der kan fortrydes. **Cancel generation** stopper gruppen uden at erstatte de gamle værktøjsbaner. En enkelt Generate, som du starter imens, venter, indtil gruppen er færdig.

Når CamCraft ikke kan beregne en sikker bane for en del af en operation {{ <icon name="badge-warning" /> }}, får du ikke en delvis eller gættet bane: genereringen stopper med en meddelelse, der nævner den indstilling eller geometri, der er skyld i det. Bevægelser, som kontrollerne markerer som usikre, fremhæves i visningsvinduet, og der kan klikkes på en meddelelse, der nævner et sted, for at zoome ind på stedet.

### Tilstanden Failed, status og Cancel

En afvist generering giver en fjerde tilstand, **Failed**: operationen gemmer årsagen og stedet, viser årsagen dér, hvor den viser operationens tilstand, og postprocesseres aldrig. Se [Sådan læses en afvisning](@/guide/reference/refusals.md) for, hvad der fjerner tilstanden.

Mens et job kører, viser operationssiden og statuskortet, hvor langt det er. En 3D-operation viser en procentdel, eller "step 7", når kun trin tælles. En 2D-operation viser ingen procentdel: kortet øverst i visningen viser operationen, de sekunder, den har kørt, og en tom bjælke, og statuslinjen på operationssiden viser kun "Generating". Kun når generatoren kender det samlede omfang, fyldes bjælken, og kun da vises der en procentdel. Procentdelen går aldrig tilbage, og den viser først 100 %, når værktøjsbanen er færdig.

**Cancel generation** i overlejringen stopper baggrundsprocessen ved dens næste kontrolpunkt. Et annulleret job skriver ingen værktøjsbane og ingen historikpost, så en operation, der aldrig er blevet genereret, forbliver sådan, og en gammel værktøjsbane beholder sin egen betegnelse, aktuel eller forældet. Cancel fjerner også de job, der venter i køen, og en Regenerate All-runde. En 2D-generator stoppes kun ved sine to kontrolpunkter: en annullering efter det andet kasserer resultatet, men beregningen kan blive færdig i baggrunden. Åbne problemer for en operation, også en mislykket, vises desuden på [kortet Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Kontrol

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} når skjult) viser alle cachede værktøjsbaner på én gang.
- {{ <icon name="act-simulate" /> }} **Simulate** afspiller programmet mod råemnet. Afspilningskortet nederst i visningen har tilbage, afspil eller pause og frem, en tidslinje med ét navngivet segment for hver operation, tiden, hastigheden og **Stop**, som forlader simuleringen. Klik eller træk på tidslinjen for at flytte afspilningsmarkøren; klik på en operations navn for at gå til dens start. Hold musen over en operations del af tidslinjen for at læse dens navn, dens tid samt dens start og slutning. Tiderne for alle operationer giver tilsammen den samlede tid. Tidslinjen medregner ikke værktøjsskift, pauser eller skift af opspænding. Det er simuleringstider: de bruger maskinens hastigheder, og ilgangen hen til en operation tæller med i den operation. De afviger fra overslagene på værktøjslisten, operationssiden, opspændingsarket og i MCP, som regner hver operations egen bane med en ilgang på 100 mm/s og lægger 20 s til for hvert værktøjsskift. I et vindue, der er for lavt til kortet, bliver Pause og Stop stående i en lille bjælke nederst til højre i visningen. **Next op** (Page Down) og **Previous op** (Page Up) sætter afspilningen på pause ved starten af en operation med det råemne, de tidligere operationer efterlader. Aflæsningen nævner operationen og det værktøj, der er i snit, med dets T-nummer. Et tyndt mærke på tidslinjen viser hvert værktøjsskift, og tippet til hvert segment angiver T-nummeret for dets operation. Når vinduet er for lavt til afspilningsknapperne, bevarer en lille bjælke nederst til højre i visningen **Pause** (eller **Play**) og **Stop**, så du altid kan stoppe afspilningen.
- {{ <icon name="tree-stock" /> }} **Deviate** sammenligner det bearbejdede råemne med modellen og farver de steder, hvor der er materiale tilbage, eller hvor programmet har lavet et snit ind i maskindelen. **Frame rest** og **Frame gouge** flytter visningen til det værste sted med henholdsvis tilbageværende materiale og snit ind i maskindelen.

Typerne til fleraksebearbejdning, Probe, Plasma Profile, Waterjet Profile, Laser Profile og EDM-typerne (Wire Contour, Sinker Burn, Sinker Side Burn) har hver deres egen reference med indstillinger, standardværdier og almindelige afvisninger: [Operationer til fleraksebearbejdning](@/guide/multi-axis/operations-multiaxis.md), [Måling med sonde](@/guide/operations/operations-probing.md), [Plasmaskæring](@/guide/operations/operations-plasma.md), [Vandskæring](@/guide/operations/operations-waterjet.md), [Laserskæring](@/guide/operations/operations-laser.md) og [Trådgnist og sænkgnist (EDM)](@/guide/operations/operations-edm.md).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
