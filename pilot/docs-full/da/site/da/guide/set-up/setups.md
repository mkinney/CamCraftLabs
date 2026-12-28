+++
title = "Opspændinger"
description = "Råemne, nulpunktforskydninger, maskiner, poster og emneholdere for hver opspænding."
weight = 1
aliases = ["guide/setups/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

En opspænding indeholder råemne, nulpunktforskydning, maskine, post, emneholdere og værktøjer til én fastspænding. **Create first setup** (Setup > Setups) gør dokumentets råemne og nulpunktforskydning til en udtrykkelig opspænding. **New setup** tilføjer endnu en. En tom opspænding uden en nedarvet maskine bruger den maskine, der er valgt med **Set as default** i Machines Library. Mislykkede og undertrykte operationer tæller med. **Issues** forklarer oversprungne eller afviste standardvalg, så længe opspændingen er i det åbne projekt og ikke har nogen maskine.

## Opspændingen i browseren

Hver opspænding vises i browseren. Klik på opspændingens egen række {{ <icon name="tree-setup" /> }} for at åbne dens **Settings**-side: om det er den aktive opspænding, hvor dens råemne kommer fra, hvordan maskindelen er justeret, og den WCS-betegnelse, som posten skriver. Nedenunder findes opspændingens rækker:

- {{ <icon name="tree-wcs" /> }} **WCS:** opspændingens nulpunktforskydning.
- {{ <icon name="tree-stock" /> }} **Stock:** opspændingens råemne.
- {{ <icon name="tree-op-group" /> }} **Operations:** opspændingens operationer.
- {{ <icon name="tree-machine" /> }} **Machine:** opspændingens maskine. Den kan følge dokumentets maskine eller have sin egen. **Load machine (.mch)** indlæser en maskinfil. I browseren gælder en maskin- eller postfil, som du indlæser, kun i den aktuelle session og er markeret **(this session)** på listerne. Indlæsning af en fil, hvis maskinnavn allerede er i brug, med en anden tekst, afvises, og den oprindelige er fortsat tilgængelig. En enkelt maskin- eller postfil på over 32 MiB afvises, før browseren læser den. På en maskine, der drejer emnet på en drejeakse, angiver denne side også opspændingens WCS-nulpunkt målt fra drejeaksens omdrejningspunkt, som posten har brug for: se [Sving ved indeksering](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** den postprocessor, som opspændingen skriver med: en indbygget post eller **Load post (.cps)** til dit eget script.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** maskinskruestikker, spændejern og anden emneopspænding, importeret eller placeret fra biblioteket med emneholdere. Se [Emneopspænding og emneholdere](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** de værktøjer, som denne opspændings operationer bruger, i skifterækkefølge.

![Oversigt over en opspænding i CamCraft med browsertræ, maskindel, råemnets omrids, nulpunktforskydning og genererede 2D-værktøjsbaner](../../../images/guide/setup-overview.png)

## Grupper i browseren

Modeller kan organiseres i vedvarende **modelgrupper** i browseren. En gruppe har en fast nøgle (`ModelGroup1`, `ModelGroup2`, ...), der aldrig ændres, og en visningsbetegnelse, som du kan omdøbe. En model hører til højst én gruppe, og en gruppe indeholder ingen geometri: den er aldrig kilde til en operation, og den ændrer hverken råemne, simulering eller postprocesseret output.

Højreklik på en model, og vælg under **Group** enten **Add to group…** (den tilbyder **New model group…** og de eksisterende grupper), **Move to group…** eller **Remove from group**. Højreklik på en grupperække for at få **Rename**, **Add models…**, **Hide group** eller **Show group** samt **Delete group (keep models)**. En grupperække åbner siden Model Group; den vælger gruppen og ikke dens medlemmer. En udfoldningsknap på rækken viser eller skjuler medlemmerne. **Hide group** skjuler medlemmerne i visningen oven i hver models eget øje, så en model, som du havde skjult, forbliver skjult, når gruppen vises igen. Når en gruppe slettes, bevares dens modeller, og hvis sletningen af en model fortrydes, sættes den tilbage på sin plads i sin gruppe.

Grupper gemmes i projektfilen, og en fil uden grupper er uændret. MCP-værktøjerne `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` og `remove_model_from_group` gør det samme som browseren, hver som ét fortrydelsestrin. Transformation, kopiering og arrays af grupper samt indlejrede grupper er ikke med i denne udgivelse.

<a id="place-a-dxf-profile"></a>

## Placér en DXF-profil

En DXF-tegning er en profil på råemnet i én opspænding, ikke en solid model. Opret først råemnet. Åbn **DXF profiles** på siden **Stock**, og vælg **Add DXF profile…**. I desktopprogrammet kan du også slippe en `.dxf`-fil på vinduet for at importere den på den aktive opspændings råemne. Hvis du slipper en fil uden et råemne, afvises det: "make a stock first (Setup > Stock)" (opret først et råemne). Træk og slip i browseren afvises; brug desktopprogrammet til denne arbejdsgang.

Automatiseringskommandoerne `import_dxf` (MCP) og `cam.importDxf(path, { setup, units, join_tol, name })` (script) placerer den på råemnets overside i råemnets nulpunkt. For kasse- og cylinderformede råemner er nulpunktet centrum i XY. Et råemne, der flyttes eller får ændret størrelse, tager sin profil med.

Hver profilrække har **Profile X**, **Profile Y** og **Profile angle (deg)**. Vælg **Place profile** for at anvende placeringen, **Hide profile** eller **Show profile** for at ændre synligheden eller **Delete profile** for at fjerne den. For eksempel placerer X 10 mm, Y 5 mm og vinkel 90 tegningen 10 mm på tværs og 5 mm langs råemnets flade, drejet en kvart omgang. Den tilsvarende automatiseringskommando er `move_dxf_profile`. Profilen bliver på denne flade; den har ingen selvstændig Z-bevægelse. Import, placering og sletning kan fortrydes; at skjule er en visningstilstand.

En tegning uden enheder venter ved **DXF units** og viser sin bredde og højde for begge tolkninger. Vælg **Millimeters** eller **Inches** ud fra de enheder, tegningen er beregnet til. **Cancel** placerer intet; CamCraft gætter aldrig enhederne. Automatisering afviser importen, indtil enhederne er angivet. Læs importoversigten for at se oversprungne DXF-elementer.

To fejl i en tegning koster ikke længere hele omridset. Et gentaget polyliniepunkt (et segment med længden nul) springes over og tælles med i importoversigten som "zero-length polyline segment" (polyliniesegment med længden nul), hvor det før medførte, at tegningen blev afvist. En linje eller bue, hvis ender ligger inden for samlingstolerancen, afvises for sig selv med en meddelelse, der nævner den, og dens naboer samles kun, hvor deres egne ender ligger inden for tolerancen, så resten af et lukket omrids beholder sin sløjfe, og et større mellemrum forbliver åbent.

**Rediger kæderne i en profil.** Hver DXF- eller SVG-profilrække på siden Stock har to handlinger, som er de samme kommandoer, der kan fortrydes, som MCP-værktøjerne. Markér kæder, skriv et mållag, og vælg **Move chains to layer**: et nyt lagnavn opretter laget. **Split into parts** omdanner profilen til én profil for hver maskindel. En afvisning ("DXF profile chains not moved: ..." eller "DXF profile not split: ...") vises på siden og ændrer intet: for eksempel et tomt lagnavn, ingen markeret kæde eller en profil med kun én maskindel.

DXF-import udfolder blokke. Hver INSERT placerer linjerne, buerne, cirklerne, splinerne og ellipserne i sin blok. Placeringen kan flytte, dreje, skalere og spejle blokken og kan gentage den i rækker og kolonner. Indlejrede blokke læses i op til 8 niveauer. Uens skaleringer samt spliner og ellipser i hver placeret størrelse bliver til tangentielle buer inden for 1 µm. En blok, der indeholder sig selv, en manglende blok og for mange kopier afvises med en meddelelse, der nævner dem. En beskadiget fil, der skjuler en MPOLYGON eller en post for en 3D-overflade i en sektion uden geometri, afvises og læses ikke uden den post.

**Understøttede operationer:** 2D-kontur, 2D-affasning, Trace og Gravering kan generere ud fra en hel profil eller valgte kæder eller lag. Affasning kræver lukkede kæder. 2D-lomme, 2D Adaptive og 2D Offset kræver udpegede lukkede kæder eller lag og afviser en hel profil som kilde. Not og Trokoidal not kræver én udpeget kæde; Trådkontur kræver én udpeget lukket kæde. Hver type beholder sine egne kontroller af værktøj, råmateriale og geometri. Andre typer afviser at generere ud fra en profil med en meddelelse, der nævner typen. Se [DXF-profiler](@/guide/operations/operations-2d.md#dxf-profiles) for de øvrige begrænsninger ved fræsning. En 3D-operation kræver en solid model. Højderne modeltop og modelbund har ingen værdi for en profil; brug referencer til råmaterialet eller faste referencer.

**Ændring i filformatet, der bryder kompatibiliteten:** profiler kræver projektformatversion 71 eller nyere. Et build, der kun læser version 70 eller ældre, afviser en nyere fil i stedet for at åbne opspændingen uden dens profiler. Behold en ældre kopi, når du har brug for at gå tilbage til et ældre build.

## Indtastet tekst som omridsformer

Omridstekst laver lukkede bogstavformer i en **TrueType**-skrifttype. Den er forskellig fra de enkeltstregede linjer, der bruges til gravering af tekst. Et bogstavs indre sløjfe, såsom hullet i O, forbliver et hul. Formerne gemmes i projektet som en profil på oversiden af opspændingens råmateriale; skrifttypen er ikke nødvendig for at genåbne den profil.

Der er endnu ingen dialogboks til omridsskrifttyper eller skrifttypevælger i desktopprogrammet. Opret først råmaterialet, og brug derefter en [MCP-agent](@/guide/automate/mcp.md), der er forbundet til programmet, til at kalde `insert_outline_text`. For eksempel placerer MCP-værktøjets argumenter nedenfor venstre ende af grundlinjen 10 mm på tværs og 5 mm langs oversiden af råmaterialet fra dets nulpunkt. Erstat stien til skrifttypen med en fil på den computer, der kører CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` er skrifttypens versalhøjde i mm, fra 0.5 til 1000. `angle` drejer grundlinjen mod uret i grader set ovenfra. `letter_spacing` tilføjer et mellemrum i mm mellem bogstaverne. Brug en `.ttf`-fil eller en `.otf`-fil med TrueType-omrids. CFF-omrids, skrifttypesamlinger, manglende tegn, krydsende eller berørende omrids og tom tekst afvises med en meddelelse, der nævner dem. Opspændingen skal have råmateriale.

Resultatet vises sammen med de andre **DXF profiles** på siden Stock. Brug **Profile X**, **Profile Y**, **Profile angle (deg)** og **Place profile** til at flytte det som beskrevet ovenfor. Indsættelsen er ét fortrydelsestrin. Når projektet gemmes, bevares de lukkede former. De understøttede profiloperationer og deres begrænsninger ovenfor gælder også for omridstekst, herunder overlapningsreglen for samplede områder ved 2D-affasning. For eksempel kan 2D-kontur følge et bogstavomrids, eller 2D-affasning kan bryde dets lukkede kant; ingen af operationerne behandler omridset som en solid maskindel eller giver tilladelse til at lave snit i en maskindel, der skal bevares. En 2D-lomme, Adaptive eller Offset rydder bogstavernes udpegede lukkede kæder. Et bogstavs indre sløjfe (for eksempel i "O") er kun en ø, når den også er udpeget.

## Indtastet tekst til gravering

Indtast teksten på siden for Engrave-operationen: se [Engrave: Indtastet tekst](../../operations/operations-2d/#typed-text). På siden **Stock**, i gruppen med profiler, åbner **Add text…** den samme formular. **Insert text** opretter en profil, der kan fortrydes; vælg den som **Source** for en Engrave-operation. Funktionen er slået fra, mens opspændingen ikke har noget råmateriale, og en afvist tekst bliver i formularen, så du kan rette den. Når du åbner eller starter et andet projekt, ryddes tekstkladden.

## Sammenkædede modeller

Når en model importeres fra en fil i desktopprogrammet, registreres et link til den kildefil. Når den fil ændres, importerer CamCraft den igen via den normale importkommando. Dette bevarer modellens identitet og gør afhængige værktøjsbaner forældede. Generér og verificér jobbet igen efter en ændring i kilden. Som standard genereres eller postprocesseres intet automatisk. Importen er ét fortrydelsestrin. Fortryd bevarer den gamle model, indtil filen ændres igen. Hvis filen mangler eller ikke kan læses, bevares modellen, og problemet rapporteres på statuslinjen.

For at få værktøjsbanerne til at følge med uden et klik skal du slå **Regenerate toolpaths when a linked model changes** til på siden **Tools and import** i **Settings**. Den er slået fra som standard. Når den er slået til, venter CamCraft, indtil filen ikke har ændret sig i cirka et sekund, importerer den igen og regenererer derefter de operationer, som ændringen gjorde Stale (forældede), ligesom **Regenerate all stale** gør. En operation, der var Stale før ændringen, overlades til dig. En operation, der ikke kan regenereres, beholder sin gamle værktøjsbane, forbliver Stale og nævnes på statuslinjen. Intet postprocesseres eller gemmes. Regenereringen er sit eget fortrydelsestrin efter importen. Hvis filen ændres, mens en regenerering kører, lader CamCraft den blive færdig og importerer derefter filen og regenererer igen.

En model fra en SolidCraft-fil af typen `.sc` beholder sine udpegninger ved en sådan genimport, hvor det er muligt. En udpegning af en flade eller et fladeområde følger fladen med det samme SolidCraft-navn, og en udpegning af en kantkæde følger den kæde, der løber mellem de samme navngivne flader på hver side. En udpegning følger kun med, når navnene ikke efterlader nogen tvivl. En udpegning, der ikke kan følge med, forbliver, som den var, genimportrapporten nævner den (en kant for eksempel som `edge 'F2:bottom | F2:side:a'`), operationen vises som en, der skal gennemgås, og genereringen afviser stadig den mistede udpegning med en meddelelse, der nævner den.

**Save As** til en anden mappe bevarer hvert relativt link til den samme fil. Før der gemmes, skriver CamCraft hvert relativt link igen i forhold til den nye mappe (`parts/x.stl`, der gemmes fra `old/` til `new/`, bliver til `../old/parts/x.stl`) som ét fortrydelsestrin, der kun føjes til historikken, når gemningen lykkes. Hvis gemningen mislykkes, sættes linkene tilbage. Absolutte links og en gemning i den samme mappe ændres ikke, og det gør den første gemning af et projekt, der aldrig har været gemt, heller ikke. Et link, der ikke kan skrives relativt (en fil på et andet drev eller en mappe, der ikke kan læses), bliver til den absolutte sti. Vinduet, scriptet `cam.save` og MCP-kommandoen `save_project` gør alle dette, og statuslinjen oplyser, hvor mange links der blev skrevet igen.

For at stoppe opdateringer skal du højreklikke på modellen i browseren og vælge **Unlink from** efterfulgt af filnavnet. Fortryd gendanner linket. MCP-kommandoen `set_model_link` kan linke til en anden sti eller fjerne linket. En flyttet kildefil kræver et nyt link; der er endnu ikke noget betjeningselement Link to file i vinduet. Se [åbning af en fil fra kommandolinjen](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Nulpunktforskydning

Hver opspænding har ét {{ <icon name="tree-wcs" /> }} emnekoordinatsystem. G54 til G59 er kun den betegnelse, som postprocessoren skriver for det. Højder, der måles fra nulpunktforskydningen, aflæser opspændingens nulpunktforskydning.

På WCS-siden accepterer **Pick markers in viewport** kassemarkørerne, maskindelens hjørner og centrene for runde kanter. En kassemarkør har forrang ved overlapning mellem punkter. Et klik på et hjørne på maskindelen placerer emnekoordinatsystemets nulpunkt der; en rund kant leverer sit centrum.

I en opspænding til fræsning deaktiverer WCS-siden **Tilt about X (roll)**, **Tilt about Y (pitch)** og knapperne **Turn X+**, **Turn X-**, **Turn Y+** og **Turn Y-**, fordi fræsning laver snit langs maskinens Z-akse, og genereringen afviser en nulpunktforskydning, der er vippet væk fra Z. Et tip henviser til **Part alignment** på siden Setup, som i stedet drejer maskindelen. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** og **Level** forbliver aktive. En indtastet værdi anvendes, når du forlader dens felt, som ét fortryd-trin. På en drejebænk forbliver vippefelterne og alle seks Turn-knapper aktive. Hvis en eksisterende nulpunktforskydning til fræsning allerede er vippet, advarer siden om, at genereringen vil afvise den: klik på **Level**, og drej derefter maskindelen med Part alignment.

Opspændingens styringselementer til justering kan justere en maskindel ud fra flader, akser, tre punkter eller en cylindervæg. For en cylinder skal du vælge **Pick wall**, markere dens buede væg, vælge målaksen og eventuelt en vinkel eller en vending og derefter vælge **Apply cylinder**. **Place origin** kan bruge en råmaterialeboks, en modelboks eller et markeret hjørnepunkt og samtidig bevare rotationen af WCS. Disse ændringer kan fortrydes. MCP stiller de samme kommandoer til cylinder og nulpunkt til rådighed.

Når en akse i nulpunktforskydningen er vendt, viser WCS-siden postprocessorens afvisning af den vending, hvis postprocessoren afviser den. Siden siger kun, at programmet er spejlet, når postprocessoren tillader vendingen. Når ingen akse er vendt, viser siden ingen bemærkning om vending.

Planfræsning, Kontur, Lomme og 2D Adaptive kan generere markerede features i en justeret fræseopspænding (fræsning). **3D Pocket**, **3D Adaptive** og **3D Finish** virker også dér, herunder styringselementer for områder og markerede begrænsninger i opspændingens koordinatsystem. Ekstra styringselementer for områder på 2D-typerne, vipning kombineret med markeringer og ikke-verificerede operationstyper får stadig afvisninger, der nævner dem ved navn. Hold hver markering sammen med den opspænding, den er beregnet til; hvis justeringen ændres, bliver de berørte baner forældede.

<a id="carrying-stock-to-the-next-setup"></a>

## Overførsel af råmateriale til den næste opspænding

**New setup** med **Carry stock and WCS over** markeret starter den nye opspænding med en kopi af den aktive opspændings råmateriale og placering af nulpunktforskydningen; placer kopien på ny for at beskrive, hvordan maskindelen spændes op igen.

Kopien laves én gang. Hvis råmaterialet i den første opspænding senere gøres større, og den nye opspænding stadig bruger sin egen, uredigerede kopi, holdes postningen tilbage: meddelelsen nævner begge opspændinger, og hvor langt det større råmateriale rager ud over kopien. Indstil råmaterialet i den nye opspænding igen, eller lad den overtage det, som opspændingen før den efterlader. En kopi af en kopi sammenlignes med det første råmateriale, den stammer fra. Et råmateriale, som du selv har indstillet, sammenlignes ikke.

På siden Settings i enhver opspænding efter den første kan råmaterialekilden i stedet være det, som opspændingen før den efterlader. Verifikationen, restbearbejdningen og kontrollerne af emneholderen i den opspænding ser så det materiale, som den tidligere opspænding efterlod, og ikke det oprindelige råmateriale. CamCraft afviser det valg og nævner det ved navn, når programmet ikke kan verificere overførslen, for eksempel mellem opspændinger på forskellige maskiner.

En sidevendt opspænding kan overføre det tidligere råmateriale gennem enhver drejning om X, Y eller Z, ikke kun en kvart omdrejning (90 grader): en trunnion-vipning på 30 grader og en skæv drejning overføres også. Det, der fortsat afvises, og nævnes ved navn, er en overførsel mellem opspændinger på forskellige maskiner, en drejning, der spejler maskindelen, en overførsel på en maskine, der ikke er en fræsemaskine, og en vippet drejning af råmateriale, som højdefeltsimuleringen holder. Ved en sidevendt overførsel bevarer søjlesimuleringen et konservativt hylster: den kan beholde ekstra materiale, men fjerner aldrig materiale, blot fordi opspændingen blev drejet. Læs overførselsnoten i verifikationsrapporten.

Når snithistorikken er for stor til at blive læst nøjagtigt (antallet af søjler gange antallet af snit overstiger ti millioner), som efter en skrubning af hele modellen, overføres en sidevendt opspænding som søjlehylsteret og afvises ikke. Hylsteret er aldrig mindre end emnet og højst én celle større på en vendt flade, og snittene efter vendingen går ind i søjlerne. Den næste opspænding vurderes ikke længere mod den oprindelige blok, så dens kontroller af holder og skaft markerer ikke ubearbejdet råmateriale som maskindelen. Enhver anden afvisning af den nøjagtige læsning, f.eks. ikke-endelig geometri, afviser stadig og nævner det ved navn.

Et boksråmateriale, der bevarer sin snithistorik, bevarer også de bearbejdede vægge og hulrum gennem en sidevendt drejning, uanset om den er en kvart omdrejning eller ej, ikke kun søjlehøjderne. Overførslen bevarer geometrien for værktøjets sweep og læser separate materialeintervaller langs de nye søjler, og senere snit, beskæringer af råmaterialet og yderligere drejninger bevarer dem. Kontrollerne af emneholderen bruger disse intervaller, så en emneholder kan berøre en færdigbearbejdet væg eller sidde i et hulrum uden en falsk kollision. Et senere snit gennem maskindelen fanges stadig.

Bedømmelsen bevarer en overskæring fra et snit før vendingen, selv om hylsteret skjuler den i den nye visning. Den godskriver de affasninger, afgratninger og mærker, der er angivet i den opspænding, man forlader, før overskæringer bevares, også når den næste opspænding starter fra en ny blok. Et snit, der er dybere end den angivne affasning, afgratning eller mærkning, forbliver en overskæring; en senere opspænding kan ikke slette den.

## Kun råmateriale

Et råmateriale, der er lavet ud fra en model, kan være et støbeemne eller et råemne, som allerede ved ankomsten ligger under maskindelen. Markér **The source model is raw stock only (not judged as the part)** på siden Stock, når kildemodellen er dette råemne, og den færdige maskindel har sin egen model. Postprocessorens overskæringskontrol vurderer så ikke kildemodellen som maskindelen. En operation, der bearbejder kildemodellen, vurderer den igen. CamCraft oplyser med navns nævnelse, når et mærke ikke længere passer til sin model.

Når mærket er slået til, vil et råmateriale, der allerede ved sine indgående højder ligger under maskindelen, stadig holde postningen tilbage som en overskæring. For at acceptere det råmateriale i denne session skal du kvittere for de nedarvede underskud: postprocessoren sammenligner så det råmateriale, den modtager, med det råmateriale, programmet efterlader, på det samme simuleringsgitter og rapporterer som en bemærkning antallet af celler, der forbliver i deres indgående højder, den største dybde og dens placering. Et nyt eller dybere underskud holder stadig postningen tilbage. Kvitteringen er tilgængelig via MCP: `set_raw_stock_only` med `report_inherited_deficits`. Den gælder kun for sessionen; når projektet åbnes, ryddes den, og mærket bevares.

Kvitteringen har et snævert anvendelsesområde. Den rapporterer de uændrede underskud, men kun for én opretstående opspænding på søjlemotoren for råmateriale. Den rydder dem ikke i disse tilfælde:

- gennemgangen af råmaterialet strækker sig over mere end én opspænding;
- en planlagt operation bruger en fræser til modslip;
- programmet har en brænder: brænderen fjerner materiale, som søjleråmaterialet aldrig ser;
- en tastesonde kører i en anden opspænding.

Et trådprogram læser aldrig bemærkningen. Råmaterialesimuleringen afviser i alle tilfælde et trådsnit og nævner trådlovene, fordi det er trådlovene, der verificerer det.

Et program, der kun består af tastesonder eller brændere, skærer intet, så dets operationer vurderer intet råmateriale. Gennemgangen af råmaterialet vurderer det program, og postprocessoren afviser det og nævner det ved navn, når gennemgangen ikke kan overføre råmaterialet på tværs af opspændinger.

Uden for dette anvendelsesområde gælder den fulde overskæringskontrol fortsat.

## Guidet opspænding: Ny opspænding

På siden **Setups** (**Setup > Setups**) skal du klikke på **Guided setup…** for at åbne vinduet **Guidet opspænding: Ny opspænding**. Det gennemgår fire trin (eller to, når **Set stock and WCS now** er slået fra) og opretter og aktiverer den nye opspænding i ét fortrydelsestrin:

1. **Machine**: vælg **Machine** og **Post processor** for denne opspænding uden at ændre dokumentets maskine eller nogen anden opspænding. Listen **Post processor** indeholder de postprocessorer, der betjener den valgte maskine, og starter med maskinfilens egen postprocessor (når det er en indbygget postprocessor, der betjener maskinen og afviger fra dokumentets postprocessor). Fjern markeringen i **Set stock and WCS now** (slået til som standard) for at springe siderne Stock og Work origin over: opspændingen bruger så standardværdierne, og en blok eller et nulpunkt, der er indtastet tidligere, anvendes ikke.
2. **Stock**: markér **Replace stock with a block** (første opspænding) eller **Define a block** (senere opspænding) for at placere en aksejusteret blok med **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** og **Bottom Z**.
3. **Work origin**: markér **Place the origin at XYZ** for at indstille **Origin X**, **Origin Y** og **Origin Z** og samtidig bevare den eksisterende orientering (brug den almindelige editor til markeringer i visningsvinduet eller ændringer af orienteringen).
4. **Review**: kontrollerer oversigten over opspændingen før **Finish**. Når du opretter den første opspænding, og der findes operationer, som ikke er tildelt, skal du markere **I understand these changes affect unassigned operations** for at fortsætte.

Guidevinduet har en fast højde på indholdet og statusområdet, så **Back**, **Next**, **Finish** og **Cancel** bliver på én række. Enhver grund til, at du ikke kan fortsætte, vises som et almindeligt tip og ikke som en fejl, og **Next** og **Finish** er de primære knapper. MCP-værktøjets guide lader postprocessoren være uindstillet.

<a id="machines"></a>

## Maskiner

Arbejdsområdeknappen i gruppen Setup monterer en indbygget maskine til fræsning, drejning, fræsedrejning, plasmaskæring, tråd-EDM, sænk-EDM eller laserskæring, og båndet viser kun de operationer, som maskinen kan køre. Fræsedrejning er en drejebænk med drevne værktøjer, ikke drejning på en fræsemaskine: se [Fræsedrejning](@/guide/check-and-post/machines.md#mill-turn). CamCraft leveres også med maskinfiler til flere fræsemaskiner fra Tormach. Vinduet **Machines**, som åbnes fra knuden Machine under en opspænding i Browser, vælger og redigerer maskinen. Dets side **Library** gennemser, validerer og redigerer `.mch`-maskinfiler. Se [Maskintyper](@/guide/check-and-post/machines.md) for, hvad hver type tillader.

Vinduet **Machines** har to sider: **This setup** og **Library**. Det åbner på **This setup**. Siden Library har et søgefelt og kildeknapperne **All**, **Shipped**, **My machines**, **In project** og **Favourites**. Tabellen under dem har én gruppe for hver maskintype: fræsemaskine, drejebænk, mill-turn, plasma, vandskæring, laser, trådgnist og sænkgnist. **My machines** viser de maskinfiler, som du har tilføjet. En maskinfil, som du tilføjer (ny, kopi, import), får en stjerne, og du kan fjerne den. **Favourites** viser maskinerne med stjerne; siden åbner på den, når en maskine har en stjerne, ellers på **All**. Den maskine, som opspændingen bruger, bliver stående i listen under hver knap. En søgning eller en kildeknap åbner hver gruppe, der har et match. Detaljekortet viser egenskaberne for den valgte maskine. **New...** i bundlinjen viser maskintyperne og starter en ny maskinfil af den valgte type. Bundlinjen forbliver synlig, mens du ruller i tabellen eller kortet.

Et enkelt klik vælger en maskine, så du kan se den, og ændrer ikke opspændingen. Listen **Use for** øverst på siden viser navnet på den aktive opspænding, og knappen i bundlinjen har teksten **Use for <setup>** med det navn. Klik på knappen, eller dobbeltklik på en gyldig, ikke-monteret række i tabellen, for at tildele den valgte maskine til den aktive opspænding i ét fortrydelsestrin (Ctrl+Z eller Cmd+Z gendanner den forrige maskine). Vinduet kan vise en opspænding, der ikke er den aktive. Så viser siden Library `<setup> is not the active setup`, og knappen og dobbeltklikket angiver stadig maskinen for den aktive opspænding. Hvis den valgte maskine allerede er monteret, er knappen deaktiveret, og `Cannot assign:` oplyser det. En maskine, der ikke består valideringen, viser `Cannot assign - fails validation`; dens afvisninger vises som rækker i Issues.

Maskinlisten, holderlisten i vinduet med værktøjsbiblioteket, materialelisterne i skæredatarækkerne og værktøjsguidens lister over kildeværktøjer og kildeholdere har et tekstfelt øverst i den åbne liste. Når du skriver, filtreres posterne (der skelnes ikke mellem store og små bogstaver, og enhver del af navnet kan matche); piletasterne flytter markeringen, Enter vælger, og Escape lukker listen og beholder den gamle værdi.

En maskinfil angiver oplysninger såsom aksernes vandring, området for spindelomdrejningstallet og understøttelse af stiv gevindskæring. CamCraft kontrollerer et program mod de oplysninger, som den monterede maskine angiver, før det postes. En maskinfil er ikke en garanti for, at en virkelig maskine er sikker at køre: kontroller dens tal mod din maskines manual.

## Opspændinger på forskellige maskiner

Opspændinger kan ligge på forskellige maskiner eller postprocessorer. Hver sådan gruppe genereres på sin egen maskine, og Post skriver én NC-fil pr. maskine og postprocessor, som hver kontrolleres mod sin egen maskine.

<a id="setup-sheets"></a>

## Opspændingsark

Siden Setups viser hver opspændings værktøjer i skifterækkefølge med skærelængder og ilgangslængder samt den anslåede tid. **Export setup sheets…** skriver én tekstside pr. opspænding. Postning skriver dem ikke.

Hver genereret operation viser også sin egen anslåede tid: på sin række i Browser ("est 2:06"), på statusbåndet på sin Properties-side og på sin linje under sit værktøj i værktøjslisten, med skæretiden og ilgangstiden hver for sig (skæretiden omfatter cyklussernes dvæletider). En operation, der er forældet, mislykket, blokeret eller aldrig genereret, viser ingen tid ("stale" eller "-"), aldrig 0. Hver værktøjsrække i værktøjslisten er summen af værktøjets operationer plus 20 s for hver isætning af værktøjet, vist som sin egen linje "tool change" (værktøjsskift). Mens en operation er forældet, tæller dens gamle bane stadig med i værktøjsrækken, så operationslinjerne summerer ikke til rækken, før du genererer operationen igen. Via MCP giver `get_job` for hver aktuel operation `est_s`, `est_cut_s` og `est_rapid_s` i sekunder.

Under rækken for en operation, hvor **Entry positions (pre-drilled)** er slået til, beder arket operatøren om først at bore indkørselshullerne. Med en aktuel værktøjsbane, der går ned i borede huller, viser det hver indkørsel: dens position, den laveste Z for indstikningen dér, borets diameter samt navn og værktøj for Drill-operationen. Hvis banen ikke går ned i noget boret hul (for eksempel fordi boret er for smalt), oplyser arket det og at operationens indkørsel fortsat gælder. Hvis værktøjsbanen ikke er aktuel, oplyser arket, at indkørselspositionerne ikke er kendt: generer operationen. Positionerne er de steder, hvor en lige nedkørsel med tilspænding i operationen mødes med en sådan nedkørsel i en tidligere Drill-operation i samme opspænding, inden for 0.001 mm. En operation uden denne indstilling udskriver intet.

For den enhed og det nulpunkt, som hvert tal bruger, se [Enheder og koordinater](@/guide/reference/units-and-coordinates.md).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
