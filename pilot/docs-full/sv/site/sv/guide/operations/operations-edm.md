+++
title = "Trådgnistning och sänkgnistning"
description = "Operationerna Wire Contour (trådkontur), Sinker Burn och Sinker Side Burn: den EDM-maskin och de förhållanden de kräver, deras inställningar och standardvärden samt de nekanden du troligast stöter på."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan är referensen för EDM-typerna i menyfliken för [operationer](@/guide/operations/_index.md): **Wire Contour**, den enda typen i gruppen **Wire EDM**, samt **Sinker Burn** och **Sinker Side Burn** (med etiketten **Side Burn**), de två typerna i gruppen **Sinker EDM**. Om själva flikarna och vad ett klick väljer, se den sidan; om vad ett nekande innebär i allmänhet, se [Att läsa ett nekande](@/guide/reference/refusals.md).

Längder anges i mm (tum i ett dokument i tum); matningar anges i mm/min. Trådtyperna kommer först; sänkgnisttyperna följer från [Sinker EDM](#sinker-edm).

Blått visar operationens förflyttning; streckad orange visar tillkörning och återdragning; grått visar arbetsstycket. Dessa scheman är inte genererade NC-banor och är inte skalenliga.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Trådgnist: maskinen, tråden och postprocessorn

**En trådgnistmaskin.** Konturoperationen Wire Contour kräver en uppställning vars maskinfil deklarerar typen `wire_edm`. Biblioteket innehåller **Sodick ALC400G**; dess rörelseområde och gräns för konicitet är angivna. Filen levereras också med en startuppsättning med exempel: tre förhållanden, styrningarnas höjder och automatisk tråditrädning (se **förhållanden** nedan). Exemplen gör att en första Wire Contour kan genereras och postprocessas. De är inte värden från Sodick: ersätt dem innan du skär. För en annan maskin, tillhandahåll en fil med maskinens egna data (nycklarna finns i [Maskintyper](@/guide/check-and-post/machines.md)). Menyfliksgruppen **Wire EDM** visas bara när en sådan maskin är monterad. På alla andra maskiner nekas operationen ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), och en trådgnistmaskin tar i sin tur ingen annan typ ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Inget verktyg från biblioteket.** Tråden är inte ett verktyg från verktygsbiblioteket: dess diameter och gnistgapet kommer från maskinens EDM-**förhållande**, den enda källan för båda. En operation som anger ett verktyg nekas ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" (en konturoperation med tråd monterar inget verktyg från biblioteket; lämna verktyget tomt)).

**Förhållanden.** Maskinfilen listar sina förhållanden under `edm.conditions`, vart och ett med ett `id` och, för ett trådskär, ett `gap` (per sida) och en `wire_diameter`, hämtade ur maskinens handbok. CamCraft läser bara dessa två tal; effekt och spolning stannar hos styrsystemet, som väljer dem utifrån förhållandets id.

Filen **Sodick ALC400G** levereras med tre exempelförhållanden för en tråd på 0.25 mm: `C110` (grovbearbetning, gap 0.04 mm), `C120` (trimskär, gap 0.02 mm) och `C130` (färdigbearbetning, gap 0.01 mm). Vart och ett har anmärkningen "EXAMPLE - not a Sodick figure" (EXEMPEL - inte ett värde från Sodick). Filen anger också exempelhöjder för styrningarna (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) och `edm.awt: true`, så Sodick-postprocessorn skriver T91 / T90. Så här ersätter du exemplen:

1. Kopiera `sodick-alc400g.mch` och ge kopian ett eget modellnamn.
2. I `edm.conditions` skriver du en rad för varje förhållande i styrsystemets tabell: dess C-nummer som `id`, dess gnistgap per sida som `gap` och dess tråd som `wire_diameter`.
3. Ta bort de exempelrader som din tabell inte har.
4. Sätt `edm.lower_guide_z` och `edm.upper_guide_z` till höjderna för dina styrningar. Sätt `edm.awt` till `false` om din maskin inte har automatisk tråditrädning.
5. Montera kopian på uppställningen. En operation som anger ett borttaget exempel-id nekas, och meddelandet namnger det.

**Postprocessning och kontroller.** De inbyggda postprocessorerna **Generic ISO Wire EDM** och **Sodick Wire EDM (Mark 21)** betjänar trådgnistmaskiner. En användares `.cps`-postprocessor kan deklarera `wireEdm = true`; dess manifest och maskinstöd kontrolleras före postprocessning. Se [Postprocessning](@/guide/check-and-post/posting.md). Maskinens EDM-koder och förhållanden måste komma från det verkliga styrsystemets handbok. Programmet kontrollerar trådens skåra, profil, iträdningspunkt, lossningsplan och angivna maskingränser. Simulate tar inte bort material för trådarbete: trådkontrollerna bedömer det.

Sodick-postprocessorn stöder endast vertikala skär med 2 axlar. Den nekar konicitet, profiler med 4 axlar, rörelser med vinkelord som inte stöds och H-registeroffset med G41/G42 på styrsystemssidan, och anger operationens namn. CamCraft verifierar sin genererade bana för trådens centrum, inte en offset som väljs separat vid styrsystemet. Offset för trimskär på samma bana stöds inte. När trådgnistmaskinen anger sin **Tank** (nedsänkt eller inte nedsänkt) och **Flushing** (hög eller låg) i maskinredigeraren skriver Sodick-postprocessorn T94 / T89 och T84 / T85 efter varje tråditrädning, före förhållandeordet; om de lämnas oangivna programmeras de inte utan ställs in vid styrsystemet. Ord för fyllning av tanken, tömning, spolpump och trådmatning skrivs aldrig. Utdata för Sodick är fortfarande inte verifierade på ett verkligt styrsystem.

<a id="wire-contour"></a>

## Trådkontur

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Vy uppifrån av trådens rörelse från ett starthål runt en matrisprofil.](../../../operation-paths.svg#WireContour)

**Används för:** att skära en profil genom arbetsstycket med en vertikal eller lutad tråd. En **matris** behåller öppningen (tråden går innanför profilen och kärnan faller ut); en **stans** behåller detaljen (tråden går utanför den). Skäret börjar vid ett starthål, går rakt in till banan, går ett varv runt profilen moturs och går tillbaka ut samma väg som det kom.

**Val:** den enda slutna profil som ska skäras, på fliken Geometry. Utan ett val skärs modellens genomgående silhuett, som då måste vara en enda kontur. För att kapa med ett öppet snitt används en öppen sträcka som når materialets kant i båda ändar samt sidan **Left** eller **Right**. **Run-out clearance** anger hur långt utanför materialet iträdningspunkten och utloppet ligger.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Sida | Die - tråden går innanför profilen; eller Punch - tråden går utanför profilen |
| Geometry | Starthål angivet | av |
| Geometry | Starthål X / Starthål Y | 0 / 0 när rutan först kryssas i |
| Geometry | Skarpa innerhörn vid trådradien | av som standard |
| Geometry | Konicitetsvinkel | 0 grader (vertikal) |
| Geometry | 4 axlar (övre och undre profil) | av |
| Höjder | Arbetsstyckets ovansida | modellens ovansida |
| Höjder | Arbetsstyckets undersida | modellens undersida |
| Stick | Villkor | (inget valt) |

Det finns ingen flik Lead in / Lead out och ingen flik Feeds (matningar): inkörningen är den räta linjen från starthålet, och styrsystemets generator bestämmer skärhastigheten utifrån bearbetningsvillkoret.

**Skåra.** Banan är trådens centrum: den ligger trådradie + gnistgap från profilen, på den sida du anger. Sidan gissas aldrig utifrån geometrin. Anmärkningarna till den genererade banan anger sidan, offseten och dess två termer, skårans bredd (två gånger offseten) och starthålet.

**Kompensering.** Wire Contour har ett kompenseringsläge: dator, styrsystem eller slitage. Med datorkompensering skriver postprocessorn banan för trådens centrum. Med styrsystemskompensering skriver en postprocessor som stöder det (postprocessorn för Sodick LN2W) detaljens kontur och låter styrsystemet lägga på trådens offset med G41 / G42. Trådreglerna bedömer fortfarande banan för trådens centrum i varje läge. En postprocessor som inte kan skriva styrsystemets offset avvisar den och nämner den vid namn.

**Trådstyrningens räckvidd.** En detalj vars origo ligger i detaljens botten kan postprocessas när den nedre trådstyrningen står vid Z0. Kontrollen av trådstyrningens räckvidd tolkar inte avrundningsfel i flyttal som ett mellanrum, och dess meddelanden skriver aldrig ut "-0.000".

**Starthål.** Skriv in dess X och Y; det väljs inte i visningsfönstret. För en matris är det ett hål i utfallsbiten, innanför profilen; för en stans är det ett hål eller materialets kant utanför den. I båda fallen måste det ligga längre från profilen än skårans offset.

**Höjder.** Ett genomgående stick genom arbetsstycket. Profilen läses av på ovansidan och banan programmeras i bottenplanet; botten måste ligga under ovansidan.

**Bearbetningsvillkor.** Listan Condition erbjuder de villkor som den monterade maskinen anger. Ett villkor som maskinen inte längre anger visas fortfarande som "... (not stated by the machine)" (anges inte av maskinen) tills du väljer ett annat.

**Stick och frigöring.** **Add skim** lägger till ett stick efter grovbearbetningsskäret. Välj varje finsticks bearbetningsvillkor, flagga för omvänd riktning och ordning i listan. Använd knapparna för att flytta och ta bort om du vill ändra ordningen. Finstick kan inte kombineras med kona, 4-axlig bearbetning, flikar eller urbränning. **Freed piece captured** anger att en uppfångare, en magnet eller maskinens fasthållning fångar upp den frigjorda biten. Alternativt kräver **Hold with tabs** att antal, bredd, lägen längs profilen och **Tab cut-off condition** (villkor för att kapa flikarna) anges uttryckligen. **Burn out the pocket (no core)** tar bort det inre med offsetringar; **Wall clearance** måste vara minst lika stort som skårans offset. En ofullständig frigöringsplan avvisas.

**Closing overlap** (överlapp vid slutet, slutna profiler) låter skärningen fortsätta förbi sin skarv med den angivna längden före utkörningen, så att inget märke blir kvar vid starten. Ett finstick får samma överlapp. Det avvisas med flikar, på en öppen sträcka och vid en negativ längd. För en öppen sträcka skär sidan **Centre** en slits längs sträckans linje: skåran bränner på båda sidor och ingen sida bevaras. Finstick fungerar även på öppna sträckor. Varje finstick går in på nytt från tomskär vid sträckans startände. Ett omvänt finstick på en öppen sträcka avvisas och nämns vid namn.

**Kona.** En positiv **Taper angle** vidgar profilen nedåt från det övre planet; en negativ gör den smalare. Maskinen måste ange en största konvinkel. En konvinkel som inte är noll avvisas vid Apply om `edm.max_taper_deg` saknas, om vinkeln överskrider värdet eller om en U/V-maskin saknar trådstyrningsplan. U/V-maskiner använder sin trådstyrningsgeometri. Styrsystem med vinkelord kräver i stället en uttryckligen angiven riktning för positiv vinkel och en hörnregel i `edm.taper_angle`, samt konkoderna. CamCraft modellerar hörnreglerna `mitre` och `cone`. En cone-inkörning som möter ett hörn avvisas; flytta starthålet. Ett styrsystem med vinkelord kan inte skära olika övre och nedre profiler.

**4-axliga profiler.** Välj en övre profil i det övre planet och en nedre profil i bottenplanet. Välj parning efter båglängd eller **By sync points**, och ställ in **Twist tolerance**. Synkpar kan skrivas in eller samlas in med **Pick sync points in the viewport**: klicka på ett hörn på den övre profilen och sedan på ett hörn på den nedre profilen. **Apply** sparar paren. En solfjäder kan hålla den ena ändpunkten stilla medan den andra går längs ett spann. Korsad parordning, identiska generatriser och ett tvetydigt helt varv vid en ändpunkt avvisas. Separata öppna sträckor sys inte ihop till en profil; välj en yta eller en sluten kantkedja.

Där de två profilerna vrider sig i förhållande till varandra kan en rak tråd inte ligga i ytan mellan dem: den står ut från ytan med upp till vridningstoleransen. **Stand off** anger var. **Only where the surface twists** (standardvalet) skär varje rak sträcka till mått och håller tråden på avstånd endast vid vridningen. **The same all round** håller varje sträcka på så stort avstånd som den sämsta behöver. En vridning som kräver mer än toleransen avvisas på det ställe där den finns.

**Verify tolerance** (verifieringstolerans). Kontrollen före postprocessningen läser modellens fasetter. På en loftad modell sticker fasetterna ut förbi dess verkliga yta med upp till den kordatolerans som modellen fasetterades med, så en korrekt 4-axlig skärning kan tolkas som ett överskär på några mikrometer. Ange den toleransen som skärningens **Verify tolerance**: kontrollen låter då skåran gå så långt in i fasetterna, men inte längre, och rapporten anger den djupaste avläsningen som den släppte igenom. 0 (standardvärdet) kontrollerar fasetterna som de är. Ett överskär avvisas alltid, och då anges den djupaste avläsningen oavsett på vilken höjd den finns, så att du kan se om modellens tolerans förklarar det. Värdet måste vara mindre än skårans offset och högst 0.25 mm.

En skärning med en **Taper angle** bedöms enligt importfunktionens eget utlovade kordavärde, 0.005 mm. En modell som importerades med reducerad noggrannhet vidgar aldrig den toleransen: en grov modell gör kontrollen strängare, inte mildare. En modell vars noggrannhet CamCraft inte känner till (ett projekt som sparades innan CamCraft registrerade gallernätets noggrannhet) avvisas med ett meddelande som namnger modellen; importera den igen så att kontrollen får en känd noggrannhet.

**Innerhörn.** På **Geometry** är **Sharp inside corners at the wire radius** avstängt som standard: ett hörn, ett spår eller en midja som skåran inte kan nå avvisas. Slå bara på det när trådens egen hörnradie är godtagbar. Banan behåller avståndet trådradie + gnistgap i ett skarpt innerhörn, och dess anmärkningar anger det största oskurna restmaterialet och var det finns. Till exempel lämnar en 0.25 mm tråd med ett gnistgap på 0.02 mm en hörnradie på 0.145 mm. Det tillåtna restmaterialet medger skarpa hörn på 60 grader eller mer; det medger inte godtyckliga smala spår eller spetsiga hörn. En avvisning med texten "even with sharp inside corners stated" (även med skarpa innerhörn angivna) betyder att restmaterialet överskrider trådradie + gap. Öppna hörnet till minst 60 grader, runda av det i modellen eller välj ett bearbetningsvillkor med tunnare tråd.

Anmärkningen namnger också de smala urtagen: ett grunt urtag eller spår som är smalare än två gånger trådradie + gap förblir oskuret, och anmärkningen säger det med den bredden. Med finstick anger anmärkningen vad det sista sticket lämnar, eftersom inget stick går närmare profilen än det sista; den slutar med "(after the last pass, skim N)" (efter det sista sticket, finstick N) och ersätter anmärkningen från grovbearbetningssticket.

<a id="agie-wire-edm-agievision"></a>

## Agie tråd-EDM (AgieVision)

Montera **AGIECUT Classic 2S (template)** och konfigurera den för den installerade maskinen. I maskinens **EDM**-inställningar lägger du till grovbearbetningsvillkoret `AGIE_QN2` för kallarbetsstål (material 0001) och Berco Cut-tråd på 0.25 mm. Ställ in förhandsvisningsgapet på 0.005 mm. Använd ett rektangulärt detaljämne inom XY-området 350 × 250 mm, med det första, oroterade arbetsorigot på ämnets ovansida. Förhandsvisningsgapet placerar tråden i CamCraft. Styrsystemet använder sin egen teknologi för att lägga offset på den nominella konturen.

Generera en vertikal **Wire Contour** och välj **Agie tråd-EDM (AgieVision)** i **Post**. Välj **One program** och en ny jobbkatalog. Ställ in **Separation cut length (mm)** på 1.0 för slutna skärningar och 0 för en öppen kapning. Jobbet öppnas med noll erosionssteg. Håll ihop dess ISO-, SBR- och SBL-filer. Granska den faktiska kvaliteten och tilldela motsvarande TECCUT-teknologi i styrsystemet. Kontrollera den verkliga referenspunkten, rörelseområdet och offseterna i FORMALCHECK och GRAFICHECK före skärning. Kontrollera frigöringen och stödet för varje lossad bit vid slutna skärningar.

### Materialtjocklek och offset för QN2

För en modellerad stans godtar QN2 de uppmätta materialtjocklekarna nedan. Matrisen, den raka kapningen, gruppen med två stansar och DXF-bågstansen kräver var och en ett 20 mm detaljämne. Måtten i tabellen är i millimeter.

| Detaljämnestjocklek | Grovbearbetning | Trimning 1 | Trimning 2 | Trimning 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft använder den uppmätta offseten för grovbearbetning vid den valda tjockleken för att kontrollera hörnen. Marginalen för raka sidor inkluderar trådradien och avrundas uppåt till 0.4 mm vid dessa tjocklekar. Skarpa ytterhörn kan kräva mer utrymme. Postprocessorn avvisar tjocklekar utanför tabellen.

### Modellerad stans med innerhörn

Använd en sluten, vertikal solid med plana ändar i materialets plan. Välj hela stansen och ställ in **Side** på **Punch**. Bekräfta **Freed piece captured**. Placera hela 2 mm-hålet för trädning i spillet inuti materialet. Den vinkelräta inkörningen behöver minst 3 mm från hålet och minst 3 mm rak yta på vardera sidan om ingångspunkten.

Ett inåtgående urtag kan godkännas om offset för grovbearbetningen når varje nominellt hörn inom 0.002 mm. CamCraft kontrollerar också att varje segment får plats med sina hörnövergångar och att den svepta tråden går fri från ytor som inte är angränsande. Programmet avvisar ett urtag som är för trångt eller en stans utan en fri inkörning från en yttre yta.

### Konvex genomgående öppning

Under **Geometry** väljer du hela den övre randen på en konvex genomgående öppning i en vertikal 20 mm platta och ställer in **Side** på **Die**. Bekräfta **Freed piece captured** när uppspänningen håller kvar utfallsbiten. CamCraft kontrollerar den valda randen mot öppningen i full höjd och avvisar en botten i en ej genomgående öppning, en ofullständig rand eller plattans ytterkant.

Placera hela iträdningshålet på 2 mm inuti öppningen. Inkörningen måste nå en rak vägg inifrån öppningen och gå fri från de andra väggarna. CamCraft kontrollerar den kvarvarande plattan och åtkomsten i hörnen med offset för grovbearbetningen på 0.245 mm. Ett rätvinkligt hörn klarar inte räckviddskontrollen. Jobbet anger die-sidan, så styrsystemet lägger offset in i öppningen.

### Rak öppen avskärning

Under **Geometry** väljer du en rak kant, parallell med X eller Y, på den kvarvarande soliden i full höjd, där kanten når motstående sidor av ett 20 mm detaljämne. Välj **Left** eller **Right** så att skåran hamnar på spillsidan och avmarkera **Start hole stated**. Ställ in **Run-out clearance** på högst 3.6 mm.

Under **Passes** bekräftar du **Both pieces clamped through all passes** och **Stock centered in installed XY travel**. Postprocessorn förlänger skäret 4 mm ut i tomskär i varje ände och placerar separata punkter för inkörning och utkörning 3 mm mot spillsidan. Den kontrollerar detaljämnets hörn och rörelseområdet med offset för grovbearbetningen och trådens radie. Uppställningen registrerar den valda sidan och två ändpunkter i tomskär, med noll separation.

### Två stansar i ett jobb

Använd två **Wire Contour**-operationer på samma 20 mm detaljämne och uppställning. Välj en egen komplett stans för varje operation. Använd samma tråd och QN2-villkor. Ange iträdningshålet och bekräfta infångningen för varje stans. Skärområdena måste ha ett fritt mellanrum längs X eller Y. Varje område omfattar stansen, dess hål och inkörning, det yttersta hörnet vid grovbearbetningen och trådens radie. CamCraft avvisar hela jobbet om områdena inte kan separeras längs någon av axlarna.

Använd ett jobbnamn med högst sju versaler eller siffror, som börjar med en bokstav. Jobbet har två ISO-objekt, en SBR och en SBL. Tilldela teknologi och kontrollera frigöringsordningen för varje arbete i styrsystemet.

### DXF-stans med cirkel eller racerbana

Importera en DXF, placera den på detaljämnets ovansida och välj en sluten kedja under **Geometry** för en infångad vertikal **Punch**. Använd ett 20 mm detaljämne och QN2. En cirkel kräver en radie på 6 till 15 mm och en horisontell eller vertikal radiell inkörning. En racerbana kräver två lika stora tangerande halvcirklar och två raka sidor parallella med X eller Y, var och en minst 6 mm lång. Placera hålet minst 3 mm från profilen och kör in i racerbanan genom en rak sida med minst 3 mm rak vägg på vardera sidan om ingångspunkten.

Postprocessorn kräver att centrum, radier och ändpunkter ligger på ISO-rutnätet med fem decimaler. Den kontrollerar att grovbearbetningens skär går fritt från resten av ritningen och håller sig inom detaljämnet. Förhandsvisningen använder en polygon runt bågarna. AgieVision-ISO-objektet skriver nominella moturs `G03`-bågar med inkrementella centrum `I` och `J`.

### Begär CCB035 för en stans

För en sluten polygonstans i 20 mm stål med Berco Cut 0.25 mm tråd lägger du till villkoret för grovbearbetning `AGIE_BERCO_RA035` med samma förhandsvisningsgap på 0.005 mm och väljer det under **Passes**. Jobbet begär **CCB035** med Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm och hastighetsalternativet aktiverat. Det öppnas med noll erosionssteg. Andra tjocklekar, die-öppningar, öppna avskärningar, stansgrupper och DXF-stansar med bågar avvisas med detta villkor.

Innan du tilldelar teknologin ska du kontrollera att TECCUT visar `TYPE:VS` och förväljer `estbca25nsn060b035020`. Kontrollera de fem offsetvärdena i ordning: 0.234, 0.189, 0.154, 0.139 och 0.129 mm. CamCraft använder det första offsetvärdet för sina kontroller av säkerhetsavstånd vid grovbearbetningen. Stoppa om teknologin eller offsetvärdena skiljer sig. Ra 0.35 µm är en begärd jämnhet hos ytan.

### Begär Cobra Cut D 0.25 mm för en 40 mm stans

För en sluten polygonstans i 40 mm stål med Cobra Cut D 0.25 mm tråd lägger du till villkoret för grovbearbetning `AGIE_COBRA_RA030` (kvalitet **CCD030**, Ra 0.30 µm, 4 stick) eller `AGIE_COBRA_RA070` (kvalitet **CCD070**, Ra 0.70 µm, 3 stick) med samma förhandsvisningsgap på 0.005 mm. Både ämnesbiten och arbetet anger Cobra-tråden. Kontrollera offsetvärdena i ordning: 0.250, 0.170, 0.145 och 0.135 mm för CCD030; 0.245, 0.165 och 0.140 mm för CCD070. Andra tjocklekar, die-öppningar, öppna avskärningar, stansgrupper och DXF-stansar med bågar avvisas med dessa villkor.

### Nominell inspektion för Classic Cut 2S

Använd **Setup → Post → Agie nominal inspection** för att skapa en uppställning för inspektion från en sluten DXF-öppning. Använd ett 10 mm referensämne av material med arbetsnollpunkten i Z på dess ovansida och ett trådverktyg på 0.25 mm. Ange centrum för ett iträdningshål på 3 mm som ryms helt inuti öppningen. Välj den sparade operationen och använd **Export Agie inspection setup**.

AgieVision-exporten innehåller den nominella geometrin och noll arbetssteg. Använd den för att inspektera geometrin i styrsystemet. Se [proceduren för inspektionsexport](@/guide/automate/mcp.md#agie-nominal-inspection) för CLI- och MCP-kommandona och styrsystemets kontrollmeddelanden.

## Avslag för konturoperationen Wire Contour

Vid **Apply** eller när operationen skapas, om villkoret:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (en konturoperation kräver en trådgnistmaskin i sin uppställning – maskinens EDM-villkor anger tråddiametern och gnistgapet);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (konturoperationen anger inget EDM-villkor) – välj ett på fliken Passes; "it states none - add edm.conditions to the machine file" betyder att maskinfilen inte listar något;
- "machine ... states no EDM condition \"...\" (it states ...)" – id:t finns inte i maskinfilen;
- "machine ...: EDM condition \"...\" states no gap" (eller "no wire_diameter") – lägg till det tal som saknas i det villkoret.

Vid **Generate**, om geometrin och starthålet (varje meddelande börjar med "wire contour:" (trådkontur)):

- "no profile to cut" (ingen profil att skära);
- En öppen profil med sidan Die eller Punch: använd Left eller Right för ett öppet skär som stöds. Flera slutna profiler kräver separata operationer och starter.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profilen korsar sig själv – en trådbana kan inte korsa sin egen skåra);
- En profil utan area, eller en midja, ett spår eller ett innerhörn som är trängre än vad skåran tillåter: korrigera profilen eller använd ett villkor med tunnare tråd.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (inget starthål är angivet – en sluten profil skärs från en iträdningspunkt; tråden kan inte träs genom massivt material) – markera **Start hole stated** och ange X och Y;
- Ett starthål på banan eller inom skårans offset: flytta hålet längre från profilen. För en die träs tråden inuti utfallsbiten; för en stans träs den utanför den detalj som behålls.
- "the workpiece's bottom (...) does not stand below its top (...)" (arbetsstyckets undersida ligger inte under dess ovansida).

Ett meddelande som namnger en plats kan klickas för att rama in den. För andra meddelanden, se [Felsökning](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Sänkgnistning

En sänkgnist (die-sink EDM) bränner ett formrum genom att mata en formad elektrod nedåt i Z in i arbetsstycket; elektrodens yta kopieras in i detaljen, ett gnistgap större. CamCraft levererar två typer av sänkgnistoperationer: **Sinker Burn**, en nedsänkning till djupet (med en valfri orbitering vid botten), och **Sinker Side Burn**, samma nedsänkning följd av en förflyttning i sidled som trycker ut en vägg.

**En sänkgnistmaskin.** Båda typerna kräver en uppställning vars maskinfil deklarerar typen `sinker_edm`, och den filen måste ange en Z-axel ("Z axis: required for a sinker EDM machine" (Z-axel: krävs för en sänkgnistmaskin)). Ingen maskinfil för sänkgnist medföljer. Menyfliksgruppen **Sinker EDM** visas bara när en sådan maskin är monterad. På alla andra maskiner avvisas operationen ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first" (en Sinker Burn-operation är sänkgnistarbete – montera först en sänkgnist)), och en sänkgnist tar inte emot något arbete med fräsning, svarvning, plasma eller tråd.

**Elektroden är ett verktyg i biblioteket.** Till skillnad från tråden är elektroden ett verktyg av typen **Sinker electrode** i verktygsbiblioteket. Dess yta kan vara ett rektangulärt block med skarpa hörn eller en sluten kontur extruderad längs Z. MCP-kommandot `electrode_from_faces` härleder en elektrod från formrummets ytor, inklusive rundade fickor, L-former och roterade rektanglar. Använd `list_features` för att identifiera den plana botten och varje plan vertikal vägg. Ange dessa val, en `undersize` eller ett `condition`-id för ett av maskinens villkor (inte båda), hållarens `stub` och offset för `pickup`. En valfri radie för `orbit` minskar också elektrodens kontur. Bränningskontrollen tillämpar villkorets gnistgap på den härledda ytan. På verktygssidan:

| Verktygsfält | Betydelse |
|---|---|
| Elektrodens X-mått | den brännande ytans mått längs X |
| Elektrodens Y-mått | den brännande ytans mått längs Y |
| Skärlängd | elektrodens längd under hållaren: det djupaste den kan bränna utan att hållaren går ner i arbetsstycket |
| Skaftlängd | offset för upptagningen, från elektrodens ovansida upp till den upptagningspunkt som styrsystemet mäter den från |

För en kroppselektrod är X och Y konturens yttermått. Projektet och verktygsbiblioteket behåller den konturen; en måttändring utan en matchande kontur avvisas. Förhandsvisningen av verktyget förblir rektangulär, så den visar inte kroppens verkliga sektion.

En elektrod driver ingen spindel, så dess rpm är 0 och den har ingen hörnradie. Verktyget avvisas när det anger något annat:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (en sänkgnistelektrod driver ingen spindel, och dess rpm måste vara noll);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (en sänkgnistelektrod anger sitt Y-mått i bredden; diametern är X-måttet);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (en sänkgnistelektrods yta har skarpa hörn; en hörnradie modelleras inte).

En sänkgnistoperation monterar endast en sänkgnistelektrod, och ingen annan typ av operation monterar en sådan: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (ingen sänkgnistelektrod bland verktygen; en Sinker Burn-operation skär med en sådan, så lägg till den i verktygsbiblioteket) eller "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (verktyget är av en annan typ; en Sinker Burn-operation skär med en sänkgnistelektrod).

**Betingelser.** Maskinfilen listar sina betingelser under `edm.conditions`, på samma sätt som för en trådgnistmaskin. En sänkgnistbetingelse anger ett `gap` (gnistgapet per sida, över 0 och högst 0.5 mm) och kan ange ett `undersize` (det undermått per sida på elektroden som den vill ha, högst 1 mm och inte mindre än gapet); den anger aldrig en `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Bränningen läser bara gapet: elektrodens spets stannar så långt ovanför bränningens botten.

**Orbiteringar.** En Sinker Burn kan orbitera vid botten. Maskinfilen anger vilka mönster dess styrsystem erbjuder, under `edm.orbits` (vart och ett med en `kind` - `circular`, `vector` eller `planetary` - och styrsystemets eget `word` för det), och den största orbiteringsradie som maskinen tillåter, `edm.max_orbit_radius`. Inget av dem förutsätts: en maskin som inte listar några orbiteringar tar ingen, och en som inte anger något maximum tar inte heller någon.

**Postprocessning.** Postprocessorn "Sinker EDM (ISO)" betjänar en sänkgnistmaskin, och den är den enda som gör det: alla andra postprocessorer stoppar med "... does not serve ..., a sinker EDM machine". Den skriver själv rörelseorden och hämtar varje EDM-kod från maskinfilens `edm.codes` - enhetsordet (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, valfritt `{f}`) och `end`. En kod som maskinen inte anger stoppar postprocessorn, och meddelandet namnger koden. Den skriver en rak Sinker Burn och axelparallella matningar i sidled för en Sinker Side Burn. En matning i sidled måste ha konstant Z och en positiv matningshastighet. Maskinen måste tillhandahålla `edm.codes.side` med `{x}`, `{y}`, `{z}` och `{f}`. En förflyttning i sidled som är mindre än programmets upplösning avvisas. En betingelse som maskinens `edm.conditions` inte listar, liksom en orbitering, avvisas med ett meddelande som namnger det avvisade. Inte provad på ett verkligt EDM-styrsystem.

**Verifiering.** Programkontrollens utslag bygger på att materialet skärs med elektrodens yta, utökad med gnistgapet, vid varje förflyttning. En kroppselektrod använder sin verkliga kontur; en rektangulär elektrod använder sin låda. Materialvyn ritar ännu inte någon sänkgnistelektrod och säger det: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn".

## Sinker Burn

<!-- catalog:examples:start -->
**Exempelfall**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Sidovy av en elektrod som sänks ned i ett formrum och dras tillbaka.](../../../operation-paths.svg#SinkerBurn)

**Används för:** att bränna ett formrum med samma form som elektrodens yta, rakt nedåt i Z. Elektroden går i snabbmatning till inkörningsplanet ovanför bränningspunkten, matar ned till bränndjupet (med spetsen ett gnistgap ovanför bränningens botten), orbiterar eventuellt där för att vidga formrummet i sidled och går i snabbmatning upp igen. Välj den för ett ej genomgående formrum, en förstärkningsribba eller en detaljform som inte går att komma åt med fräsning; en operation är en sänkning i en punkt.

**Val:** bränningspunkten skrivs in som X och Y; den är mitten på elektrodens yta. En orbitering har dessutom de valfria raderna **Orbit start stated** och **Orbit exit stated** med inskrivna X- och Y-koordinater. En Sinker Side Burn har raderna **Side move start stated** och **Side move exit stated**. Detta är inskrivna punkter, inte punkter som väljs i vyporten. En rak sänkning utan orbitering tar inga start- eller utkörningspunkter.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Bränn vid X / Bränn vid Y | 0 / 0 |
| Geometry | EDM-betingelse | (tomt) - skriv in id för maskinens betingelse |
| Höjder | Inkörningsplan | utkastets frigångsplan |
| Höjder | Arbetsstyckets översida | modellens ovansida |
| Höjder | Referensnivå för formrummets botten | modellens undersida |
| Stick | Djup från | Arbetsstyckets översida (djup nedåt); eller Formrummets botten (avstånd uppåt); eller Elektrodens spets (nedåt från inkörningsplanet) |
| Stick | Djup | 5 mm |
| Stick | Orbitera | Ingen (enbart sänkning); eller Cirkulär, Vektor, Planetär |
| Stick | Orbiteringsradie | 0.1 mm när ett mönster väljs första gången |
| Stick | Vektorer (endast Vektor) | 4, från 1 till 72 |
| Stick | Varv (endast Planetär) | 1, från 1 till 20 |
| Matningar | Servomatning | 50 mm/min |

Det finns ingen flik Lead in / Lead out: elektroden går in rakt nedåt.

**Djup.** Djupet räknas från den referensnivå du väljer: nedåt från arbetsstyckets översida, uppåt från referensnivån för formrummets botten (ett avstånd som lämnas ovanför den; 0 bränner exakt till den) eller nedåt från inkörningsplanet. Vilken du än väljer får bränningens botten inte gå förbi referensnivån för formrummets botten eller modellens lägsta punkt, och den måste ligga under arbetsstyckets översida.

**Orbitering.** En cirkulär orbitering går ett varv runt en cirkel med orbiteringsradien vid bränningens botten; en vektororbitering går ut och tillbaka längs det angivna antalet jämnt fördelade riktningar; en planetär orbitering går i en spiralformad bana utåt under det angivna antalet varv och kör sedan cirkeln. Alla återgår till mitten före återdragningen. Mönstret måste vara ett som maskinen listar, och radien måste ligga inom maskinens maximum.

Anteckningarna för den genererade verktygsbanan anger djupet och referensnivån, bränningens botten och spetsens Z, gnistgapet och referensnivån för formrummets botten samt orbiteringens mönster, radie och antal förflyttningar.

**Mått för grovbearbetning och färdigbearbetning.** **Electrode pass** väljer En elektrod, Grovbearbetning (med undermått) eller Färdigbearbetning (till mått). Grovbearbetning och Färdigbearbetning anger dessutom **Finished cavity X/Y**. Betingelsens undermått bestämmer elektrodens mått. Måttkontrollen räknar med dubbla summan av gnistgapet och orbiteringsradien i XY. En grovbearbetning måste hålla sig inom det färdiga formrummet; en färdigbearbetning måste nå dess mått. Spetsens avstånd till botten är undermåttet minus orbiteringsradien. En vektororbitering för färdigbearbetning behöver ett antal riktningar som är delbart med fyra för att nå alla fyra väggarna. En orbitering som bränner för mycket eller lämnar en färdigbearbetning under mått avvisas.

**Lager och slitage.** **Layer step** kan dela upp sänkningen i lager. **Measured wear** och **Measured over** anger förlorad längd över bränt djup. Båda värdena måste anges tillsammans. Uppmätt slitage går före betingelsens slitagetakt; utan någotdera bränns det utan kompensering. Verktygsbanans anteckningar anger slitagetakten, lagersteget, den djupaste kommenderade spetspositionen och elektrodens återstående längd. Kompenseringen måste fortfarande klara kontrollerna av botten och elektrodlängd.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Exempelfall**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Sidovy av en elektrod som sänks ned, förflyttas mot en vägg och återvänder.](../../../operation-paths.svg#SinkerSideBurn)

**Används för:** att flytta en vägg i ett bränt formrum ett litet stycke utåt, efter sänkningen. Elektroden sänks på samma sätt som i en Sinker Burn, matar sedan i sidled längs en axel det stycke du anger, går tillbaka till mitten och går i snabbmatning upp. Välj den för att färdigbearbeta eller måttjustera en sida av ett formrum med en elektrod som tillverkats med undermått; för en jämn förstoring på alla sidor orbiterar du i stället en Sinker Burn.

Flikarna Geometry, Heights och Feeds samt **Depth from** och **Depth** på Passes är desamma som för Sinker Burn, med samma standardvärden. I stället för orbiteringen har Passes:

| Flik | Inställning | Standard |
|---|---|---|
| Stick | Vägg att bränna | +X-väggen; eller -X-väggen, +Y-väggen, -Y-väggen |
| Stick | Väggen flyttas | 0.1 mm |
| Stick | Elektrodens undermått | 0.2 mm (per sida) |

**Tillåten förflyttning.** Elektroden är mindre än det färdiga formrummet med sitt undermått på varje sida; gnistgapet utnyttjar redan en del av det. Väggen får därför flyttas högst undermåttet minus betingelsens gap. En större förflyttning skulle bränna in i detaljen och avvisas med ett meddelande som namnger den; den kortas aldrig av åt dig. De förifyllda talen är ett utkast att redigera, inte värden för din maskin.

Anteckningarna för den genererade verktygsbanan anger förflyttningen och dess vägg, bränningens Z och spetsens Z, undermåttet, gnistgapet och hur mycket som återstår av den tillåtna förflyttningen.

Side Burn erbjuder också **Layer step**, **Measured wear** och **Measured over**. Endast uppmätt axiellt slitage tillämpas; betingelsens slitagetakt ensam kompenserar inte en sidobränning. Förflyttningen i sidled och återgången körs vid den senast kompenserade spetspositionen. Slitage på sidan förlänger inte förflyttningen i sidled.

## Avvisningar vid sänkgnistning

Vid **Apply** eller när operationen skapas, en sidobränningens tal (vart och ett av meddelandena börjar med "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (värdet i sidled flyttar ingen vägg; ange ett positivt, ändligt värde);
- "an electrode undersize of ... per side is not a finite, non-negative number" (elektrodens undermått per sida är inte ett ändligt, icke-negativt tal);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (förflyttningen i sidled bränner in i detaljen; den överskrider elektrodens undermått per sida);
- när en betingelse har angetts, även de avvisningar för betingelse och tillåten förflyttning som listas under Generate nedan.

Vid **Generate**, om maskinen och betingelsen (sidobränningens meddelanden säger "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (en Sinker Burn bränner på en sänkgnistmaskin; uppställningens maskin är av en annan typ);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn anger inget EDM-villkor – ange ett av maskinens villkor; dess gnistgap bestämmer elektrodens läge) – skriv in ett på fliken Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (maskinen har ingen EDM-sektion och därför inget sådant villkor) – lägg till en `edm`-sektion med `conditions` i maskinfilen;
- "machine ... states no EDM condition \"...\"" (maskinen har inget sådant EDM-villkor) – id:t finns inte i maskinfilen;
- "machine ...: EDM condition \"...\" states no gap" (EDM-villkoret anger inget gap) – lägg till gapet i det villkoret.

Om orbiteringen (endast Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (maskinen har ingen sådan orbitering under edm.orbits – gnista utan orbitering, eller välj ett mönster som maskinen erbjuder);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (maskinen anger ingen största orbiteringsradie – en orbitering kan inte kontrolleras mot den);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (orbiteringsradien överskrider maskinens största orbiteringsradie);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (en orbitering med den radien ger ingen rörelse – ange en positiv radie).

Om djupet och elektroden (alla börjar med "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (det djupet gnistar ingenting – ange ett positivt djup);
- "the servo feed ... must be positive" (servomatningen måste vara positiv);
- "the cavity floor datum (...) stands above the work top (...)" (referensnivån för formrummets botten ligger ovanför arbetsstyckets ovansida);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (djupet når förbi referensnivån för formrummets botten) – gnista mindre djupt, eller sänk referensnivån om formrummet verkligen går djupare;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (djupet når förbi modellens botten);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (gnistningens botten går inte in i arbetsstycket);
- "the approach plane Z ... must stand above the work top Z ..." (ansättningsplanet måste ligga ovanför arbetsstyckets ovansida) – höj ansättningsplanet på fliken Heights;
- Ett gnistgap som är lika stort som gnistningsdjupet: gnista djupare eller välj ett mindre gap så att elektroden går in i arbetsstycket.
- En gnistning som är djupare än elektrodens längd: använd en längre elektrod eller gnista mindre djupt så att hållaren håller sig ovanför arbetsstycket.

Om sidognistningens tillåtna förflyttning (alla börjar med "sinker side burn:"):

- Ett gap som är större än elektrodens undermått: välj ett villkor vars gap ryms inom undermåttet.
- En förflyttning som är större än undermåttet minus gapet: flytta väggen mindre eller använd en elektrod med större undermått.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (en Sinker Side Burn rör sig längs en axel – den tar ingen orbitering; orbitera med en Sinker Burn).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
