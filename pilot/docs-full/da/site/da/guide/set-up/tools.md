+++
title = "Værktøjer og værktøjsbiblioteker"
description = "Opret værktøjer, angiv værktøjsholdere og værktøjsnumre, og udveksl CamCraft-værktøjsbiblioteker."
weight = 3
aliases = ["guide/tools/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

<a id="create-and-edit-a-tool"></a>

## Opret og rediger et værktøj

Åbn {{ <icon name="tools" /> }} **Tools** til venstre på båndet. Vælg **New...** og derefter **New tool…**, giv værktøjet et entydigt navn, og vælg dets type. Indtast dets værdier for skær, spor, skaft, værktøjsholder, omdrejningstal og tilspænding. Vælg **Add tool** for at gemme det.

**Tools** åbner det separate vindue **Tool library**, ikke et dokpanel. Du kan holde det åbent ved siden af visningsområdet, mens Properties viser et andet emne. Den gamle dokfane Tool library er væk. **View > Tool library…** åbner også vinduet. På **Cutting tools** skal du vælge **Document** for jobbets værktøjer eller **Catalog** for indbyggede værktøjer. Filtrene for værktøjstype og navn gælder for begge kilder. **My library** viser dine egne værktøjskomponenter (se [Værktøjskomponenter og stakke](#tool-components-and-stacks)).

Vinduet har ét sidehoved og én bundlinje på hver side. Sidehovedet har vejen tilbage, sidens navn og fanerne **Cutting tools** og **Holders**. Bundlinjen viser et tip og sidens knapper: **Close** på en liste eller **Duplicate**, **More**, **Revert** og **Apply** på et åbent værktøj. Et nyt værktøj har **Cancel** og **Add tool** dér.

**Duplicate** er deaktiveret, mens editoren indeholder en kladde, som du ikke har anvendt: værktøjsfelterne, et holdervalg eller en Custom-holderkontur, et importeret eller omplaceret legeme eller en komponentstak, der afviger fra den gemte. Teksten, der vises, når markøren holdes over knappen, nævner hver kladde med ikke-anvendte ændringer. **Apply** gennemfører dem alle. Et klik på den deaktiverede knap gør intet og beholder kladden. Når du har anvendt kladden, virker Duplicate igen. **Export…** og **Save to My tools** under **More** venter af samme grund: de skriver det gemte værktøj, ikke de værdier, du har indtastet.

Værktøjslisten har én overskriftsrække med ét søgefelt, **Search tools**. Søgningen læser navn, type, diameter, værktøjsholder, værktøjsnummer, varenummer og leverandør. Overskriften viser "N of M tools" (N af M værktøjer). Skinnen til venstre viser hver værktøjskategori. Listen har en kolonne **Recipes** og en kolonne **in document**.

Klik på en kolonneoverskrift for at sortere listen: det første klik sorterer A til Z, det næste Z til A, og det tredje går tilbage til den viste grundrækkefølge. Overskrifterne fra **T** til **Recipes** sorterer; tegningskolonnen og markeringskolonnerne gør ikke. Sorteringen ændrer kun visningen: den ændrer intet værktøj og føjer intet til Undo.

I listen Document viser kolonnen **Holder**, hvilken holder et værktøj har:

| Holder | Værktøjet har | Målelængde |
|---|---|---|
| Et navn, for eksempel "BT40 ER32 x 115" | en holder fra biblioteket | målelængden plus udhænget |
| **Drawn** | en tegnet holderprofil | **Unknown** |
| **Body** og et filnavn | et importeret legeme | **Unknown**, eller en tankestreg for et drejebænkslegeme |
| **Assembly** | en komponentstak | en tankestreg: åbn værktøjet for at se dets stak |
| **No holder** | ingen holder | en tankestreg |

En tegnet profil og et importeret legeme angiver ingen målelængde, og CamCraft gætter ikke en ud fra konturen. Peg på cellen i kolonnen Holder for at se, hvad kollisionskontrollerne bruger. For et værktøj til fræsning med **No holder** bruger de holdercylinderen ud fra værktøjets mål, og teksten angiver dens størrelse.

Hvis du vil ændre et dokumentværktøj i dette vindue, skal du vælge det på listen Document og vælge **Edit...**. Værktøjet fylder hele vinduet, med sin tegning ved siden af felterne; **‹ List** vender tilbage til listen. Felterne står i sektionerne **Tool**, **Geometry**, **Holder**, **Cutting data** og **Details** (materialegruppen og katalogoplysningerne). Ret felterne, og vælg **Apply**: tallene, værktøjsholderen og navnet er ét fortryd-trin. Hvis et af dem afvises, gemmes intet, og hver indtastet værdi bliver stående. Når du forlader værktøjet med **‹ List**, en anden side eller **Close**, anvendes dine ændringer også. **Revert** kasserer dem. Vinduet har sin egen kladde; indtastning dér overskriver ikke en separat Properties-kladde. Når du vælger et værktøj i vinduet, skifter Properties ikke mål.

Et åbent værktøj viser navnet, værktøjsnummeret, sporene, skruelinjevinklen, værktøjsmaterialet og centerskæring. Det viser også udhænget og den målelængde, der følger af det. En kontrol af spændeområdet oplyser, når skaftet er uden for holderens spændeområde. Udhænget følger længden af værktøjet uden for værktøjsholderen (spor og skaft tilsammen), indtil du indtaster dit eget mål. Det kan aldrig være længere end den længde: siden siger det, når et kortere værktøj gør det kortere. Standardvisningen er en målfast tegning af værktøjet set fra siden.

Når du tilføjer et værktøj på en maskine med reserverede magasinpladser, viser vinduet det samme næste værktøjsnummer, som **Add tool** giver. En maskine, hvor alle sondens magasinpladser er i brug, får en afvisning, der siger, hvad du skal gøre. Hvis værktøjets omdrejningstal er uden for spindelområdet på den monterede maskine, advarer vinduet og MCP-værktøjet `add_tool` med det samme. Maskinkontrollen nævner løsningen: rediger værktøjets omdrejningstal, eller anvend skæredata.

Du kan stadig vælge et værktøj i dokumentet i browseren for at redigere dets indstillinger i Properties. **Edit tool shape** åbner det eksisterende formvindue; hvis Properties viser et andet værktøj, skifter programmet først til dette værktøj, så formen kan redigeres. Redigeringer og importer kommer med i fortrydelseshistorikken. En ændring af geometrien kan gøre de operationer, der bruger værktøjet, forældede. Generér disse operationer igen, før du postprocesserer.

Kilden **Catalog** i vinduet med værktøjsbiblioteket tilbyder indbyggede værktøjer. Vælg **Add** ud for et tilgængeligt element for at kopiere det ind i dokumentet. Kopien kan derefter redigeres. Sektionen **Details** i editoren gemmer materialegruppen, varenummeret, leverandøren, belægningen og noter; skruelinjevinklen findes i sektionen **Geometry**. De følger med værktøjet i et projekt og i et bibliotek. Import matcher værktøjer efter navn, ikke efter varenummer.

En snittap gemmer sin gevindretning. Editoren for snittappe har afkrydsningsfeltet **Left-hand tap**. Tippet i rækken siger, at en postprocessor, som ikke erklærer `leftHandTapping`, afviser denne snittap ved postprocessering. Ældre værktøjer har højregevind. Haas-postprocessoren skriver en stiv gevindskæring med venstregevind som G74 under M04. Ingen af de andre indbyggede postprocessorer skriver en gevindskæringscyklus til venstregevind, så CamCraft afviser en snittap til venstregevind på dem ved postprocesseringen, før der skrives nogen NC-fil. Meddelelsen nævner operationen: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Output for højregevind er uændret. Gevindretningen følger med værktøjet i projekter, værktøjsbiblioteker og fortrydelse.

En fræser gemmer også sin skæreretning. Hver værktøjstype, der drejer en spindel, har rækken **Left-hand cutter (M4)**. En venstreskærende fræser postprocesseres med `M4`. En postprocessor, der ikke kan vende spindlens omdrejningsretning, afviser en venstreskærende fræser og nævner den ved navn, både ved oprettelsen og ved postprocesseringen. En ændring af skæreretningen gør de operationer, der bruger værktøjet, forældede. Et projekt med en venstreskærende fræser kræver projektfilversion 83 eller nyere.

Vælg **Edit tool shape** for at åbne `Tool shape: <name>`. Holderbiblioteket kommer først, efterfulgt af fanerne **Body** og **Profile**. Importerede legemer og tegnede profiler redigeres dér; Properties beholder værktøjets indstillinger. **Close** lukker formvinduet og beholder værktøjet.

Sidevisningen tegner de holderbånd, som kollisionskontrollen bruger. For en maskinstandardholder, som du ikke har ændret, omfatter den den forsigtige mindstegrænse fra parametercylinderen, som kontrollerne bruger. 3D-visningen af legemet vises, mens en Pick-knap er aktiveret til udpegning af en spids eller en akse.

3D-visningen i vinduet med værktøjsbiblioteket tegner skruelinjeformede spor på alle værktøjer med en skærende del: skaftfræserne, kuglefræserne og fræserne med hjørneradius (bull nose), den koniske fræser (affasningsfræseren), kilenotfræseren, T-notfræseren, svalehalefræseren og lollipop-fræseren, formfræseren, gevindfræserne, spiralboret og snittappen. Antallet af spor og skruelinjevinklen kommer fra værktøjet. Drejeværktøjer, sonden, elektroden og stråle- og trådværktøjerne beholder en enkel rotationsmodel. Sporene er kun et billede: kontrollerne for kollision, overskæring og verificering, simuleringen og værktøjsbanerne beholder værktøjets fulde rotationsomrids. Et tema farvelægger holderen, skaftet og sporene med nøglerne `tool_model_holder`, `tool_model_shank` og `tool_model_flute`.

En **Waterjet nozzle** er en værktøjstype til vandskæremaskiner (se [Maskintyper](@/guide/check-and-post/machines.md)).

**T-notfræsere, kilenotfræsere og svalehalefræsere** skærer et modslip med en operation af typen [Modslip i not](@/guide/operations/operations-2d.md#slot-undercut). Diameteren er hovedets, sporlængden er hovedets højde, og skaftets diameter og længde er halsens. En svalehalefræser har også en **Flank angle**, som er vinklen mellem dens bundflade og dens sideflade, og en **Corner radius**, som er radius på hjørnet ved spidsen. Hovedet er bredest ved dette hjørnes ækvator, en hjørneradius over spidsen; en hjørneradius på 0 er et skarpt hjørne. Modslippets geometri, kontrollerne for overskæring og simuleringen af råemnet læser hjørneradius, og værktøjseditoren viser den.

En **Lollipop cutter** har et kugleformet hoved på en smallere hals. Diameteren er kuglens. Sporlængden angiver, hvor halsen går fri af kuglen, ikke kuglens højde: kuglen fortsætter op til én diameter over spidsen. En kugle på 10 mm med en hals på 4 mm accepterer en sporlængde fra 5 mm til ca. 9.583 mm (ni komma fem otte tre millimeter); en sporlængde på 10 mm afvises. Skaftets diameter og længde er halsens, og den angivne fræser skal indeholde hele kuglen. Kontrollerne for overskæring og simuleringen af råemnet vurderer hele kuglen.

**Centre cutting** angiver, om fræseren kan lave indstikning i materiale. Indstil det efter det virkelige værktøjs specifikation. Værktøjer til drejning har også indstillinger for orientering eller for det opmålte hjørne. De beskriver det punkt, der er målt op på maskinen; se [Drejning](@/guide/operations/operations-turning.md).

### Drejeværktøjer i kataloget

De fem drejeværktøjer i det indbyggede katalog (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` og `TD-1732-60`) angiver hårdmetal som deres værktøjsmateriale, så der kan gives forslag til skæredata for dem. `TN-1600-0R8` starter ved 2500 rpm, som ligger inden for spindelgrænsen på Tormach 15L Slant-PRO, så en første Facing-operation (plandrejning) på den maskine kan postprocesseres.

## Skæredata for træ og plast

Åbn **Cutting data** på fanen **Feeds** i en operation, og vælg **Workpiece material**. Valgmulighederne omfatter **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** og **HDPE**. Listen har også metallet **Copper (C11000)** med sine egne rækker med skæredata. Angiv også værktøjets **Tool material** og **Flutes**. Forslaget viser skærehastighed, tilspænding pr. tand, spindelomdrejningstal og tilspænding. **Apply suggestion** skriver spindelomdrejningstallet og tilspændingen som én ændring, der kan fortrydes; anvend eller tilbagefør først eventuelle andre redigeringer på operationens side.

For en lomme i krydsfiner med en skaftfræser af hårdmetal skal du for eksempel vælge Plywood, Carbide og fræserens faktiske antal spor. Læs det foreslåede omdrejningstal og den foreslåede tilspænding og eventuelle bemærkninger om maskinens grænser, før du anvender dem. Materialetabellerne for overfræsere bruger fræserens diameter til at vælge tilspændingen pr. tand. En spindelgrænse ændrer det foreslåede omdrejningstal og genberegner tilspændingen ved det omdrejningstal, så tilspændingen pr. tand bevares; visningen siger, når det sker. Dette er forslag til startværdier: kontrollér dem mod specifikationerne for fræseren og maskinen.

Et manglende materiale, værktøjsmateriale eller antal spor giver **No suggestion** med begrundelsen. Angiv det nævnte input; CamCraft gætter det ikke. Gruppen **Cutting data** i værktøjseditoren har også **Add material row**, så du kan gemme dit eget omdrejningstal og din egen tilspænding for hvert materiale. **Apply** gemmer disse rækker. Et gentaget materiale eller et omdrejningstal eller en tilspænding, der ikke er positiv, afvises med en meddelelse, der nævner værktøjets navn. Rækkerne og materialevalget følger med projektet.

## Opskrifter

I vinduet med værktøjsbiblioteket indeholder sektionen **Cutting data** for et åbent værktøj én opskrift for hvert emnemateriale. En opskrift er værktøjets spindelomdrejningstal og tilspænding for det pågældende materiale. Sektionen forklarer dette øverst. Rækken for råemnets materiale har en stjerne. Hver række viser også den skærehastighed og den tilspænding pr. tand, der følger af dens omdrejningstal og tilspænding.

- **Add material…** tilføjer en række for et materiale, som værktøjet ikke har en række for.
- **Suggest feeds and speeds** udfylder en række med tilspænding og omdrejningstal fra tabellerne med skæredata.
- **Copy recipes from tool…** kopierer rækkerne fra et andet værktøj.

Vælg **Apply** for at beholde rækkerne. Kontrollér hver foreslået værdi mod specifikationerne for fræseren og maskinen.

<a id="holders-and-profiles"></a>

## Holdere og profiler

Et værktøj til fræsning uden et brugerdefineret legeme bruger den holdercylinder, der er angivet ved dens diameter og længde. Editorens fane **Profile** tilbyder **Draw holder** og **Draw cutter**. En brugerdefineret holderprofil er en tabel med aksiale positioner, radier og valgfrie bueradier. Vælg **Apply profile** for at gemme den. **Draw cutter** redigerer omridset af fræser, hals og skaft; vælg **Apply cutter** for at gemme det omrids.

**Holder library** under holderprofilen tilbyder indbyggede holdere af typen BT30, BT40, CAT40, Tormach TTS og med cylindrisk skaft. Vælg **Library holder**, indstil målelængden og udhænget, og vælg **Apply holder**. Målelængden går fra spindlens målelinje til holderens næse. Udhænget går fra værktøjets spids til holderens næse. Vælgeren kontrollerer, at værktøjets skaft passer i den valgte spændetype. Værktøjet gemmer den anvendte holder under dens biblioteksnavn, og Properties viser holderens diameter og længde for det pågældende element. Profiltabellen viser dens omrids. Hvis du redigerer et punkt og vælger **Apply profile**, bliver holderen til en brugerdefineret profil.

Biblioteksholderen er en reference: elementets navn, målelængden og udhænget følger med værktøjet. Et rettet element i biblioteket slår derfor igennem på de værktøjer, der henviser til det med navn. Et ukendt element eller en ugyldig pasning afvises med en meddelelse, der nævner det; CamCraft indsætter ikke en anden holder i stedet. Hvis du anvender et uændret omrids, bevares referencen. Redigering af et punkt gør den brugerdefineret.

**Ikke-bagudkompatibel filændring:** holderreferencer kræver projektformat version 70 eller nyere og `.camtools` version 4 eller nyere. Ældre builds, der kun understøtter projektversion 69 eller værktøjsbibliotek version 3, afviser disse nyere filer. En ældre tegnet kopi indlæses som en brugerdefineret profil med samme omrids. En ældre holdercylinder beholder sine egne mål; ingen af delene konverteres i det skjulte til en biblioteksreference.

Holderbiblioteket har nu flere konustyper og holdere:

- Holdere af typen HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 og ISO30 til overfræsere, hver med ER-spændetangspatroner og Weldon-holdere med sidespænding. Hver HSK-konus er også en spindeloptagelse, som en maskinfil kan angive.
- BT50- og CAT50-holdere med ER- og Weldon-næser.
- SK50-værktøjsholdere (ER16 til ER50, Weldon) og ER50-spændetangsholdere på konusserne BT40, CAT40, SK40, BT50, CAT50 og SK50.
- DIN 69882-8-krympeholdere på alle konusser undtagen TTS, HSK-A125 og HSK-E25. Vælgeren samler dem i én post "<taper> Shrink", for eksempel "HSK-A100 Shrink".
- Hydrauliske ekspansionsholdere på HSK-A63 til boringer fra 6 til 32 mm. Vælgeren viser én række, "HSK-A63 Hydraulic". Kroppen er tegnet som én lige cylinder, der er bredere end den virkelige ekspansionsholder, så kontrollen er på den sikre side.
- Indbyggede ER-spændetænger fra ER11 til ER40. En indbygget ER-spændetangsholder, en spændetang og et indbygget massivt værktøj danner en værktøjsstak.

Fanen **Holders** i vinduet Tool library åbner siden **Holders**. Dens søgefelt, **Search taper, clamp, size or name**, søger i konus, spændetype, en størrelse og navnet. Bibliotekets værktøjsholdere står i en sammenklappelig sektion for hver konus; dine egne værktøjsholdere står i en liste for sig. Klik på en værktøjsholder, eller tryk på Enter eller Space på den fokuserede række, for at se dens data og de værktøjer, der bruger den. En indbygget værktøjsholder kan ikke redigeres. Vælg **Copy as user holder** for at lave en værktøjsholder, som du kan redigere. En brugerdefineret værktøjsholder åbnes i en formular: konus, spændetype, spændeområde, referencelængde og diametre. En tegning viser spindelnæsen og skaftområdet. **Apply** opdaterer hvert værktøj, der bruger værktøjsholderen, i ét fortrydelsestrin. CamCraft afviser en redigering, der ødelægger pasningen for et værktøj, og nævner værktøjet.

I formularen er **Body diameter** det bredeste stål på kroppen under flangen. Kun en værktøjsholder til krympespænding redigerer den: En ER- eller Weldon-krop er lige så bred som sin næse, så rediger **Nose diameter** dér. **Largest diameter** er skrivebeskyttet og viser værdien fra tegningen: flangen eller kroppen, alt efter hvilken der er bredest. En værktøjsholder til krympespænding, hvis krop dækkes af flangen, kan ikke læses tilbage med en krop, der er mindre end dens stål: formularen og MCP-værktøjet `edit_user_holder` afviser den og nævner den ved navn, eller også åbnes værktøjsholderen i komponenteditoren.

**Export…** skriver dokumentets brugerdefinerede værktøjsholdere til en værktøjsholderfil (`.camcomponents`). **Import…** læser en sådan fil og tilføjer dens værktøjsholdere som brugerdefinerede værktøjsholdere i dokumentet i ét fortrydelsestrin. MCP-værktøjerne `export_holders` og `import_holders` gør det samme.

En formular til en brugerdefineret værktøjsholder kan også redigere omridset punkt for punkt. **Edit outline…** åbner gitteret **Outline points**: én række for hvert punkt med dets **Height** og **Radius** i mm og en papirkurv til at fjerne det. **Add point** tilføjer en række, og **Cancel outline** kasserer redigeringen. Hver celle tager en længde fra 0 til 1000 mm; en værdi, der ikke er en længde, eller som ligger uden for dette område, afvises med en meddelelse, der nævner cellen (for eksempel "Point 3 radius must be from 0 to 1000 mm"), og ændrer intet. De to punkter på aksen, og ethvert punkt, hvis fjernelse ville efterlade færre end tre, har ingen papirkurv. **Apply outline** tager også en værdi med, som du stadig er ved at skrive; det er ét fortrydelsestrin og opdaterer hvert værktøj, der bruger værktøjsholderen. **Import model (STEP)…** henter omridset fra en `.step`- eller `.stp`-fil. For en værktøjsholder, der spænder (en ER-spændetang, en Weldon-boring eller en boring til krympespænding), skal omridset dække værktøjsholderen fra næsefladen op til referencelinjen (gauge line), og over den strækning skal dets radius være større end radius på det største skaft, som værktøjsholderen spænder. Et omrids eller en STEP-krop, der ligger inden i den boring, den spænder med, afvises med en meddelelse, der nævner det og angiver højden og radius, og intet anvendes. Begge knapper er deaktiveret, mens felterne har ændringer, der ikke er anvendt.

Kontrollér målene mod den virkelige sammensatte enhed. En post i biblioteket opmåler ikke den værktøjsholder, der er monteret på din maskine.

<a id="imported-and-modular-tool-bodies"></a>

## Importerede og modulære værktøjskroppe

Tilføj værktøjet, før du importerer en krop. På **Body** skal du vælge **Import body…** og vælge en STEP-, STL- eller OBJ-model af en værktøjsholder eller en sammensat enhed. For et værktøj til spindlen skal du indstille **Tool axis (model direction, tip to spindle)** og **Tip offset (model origin above the tip)**. **Pick tip** og **Pick axis** kan placere disse ud fra forhåndsvisningen. Vælg **Apply body** for at gemme placeringen. Rotation af visningen, zoom og udpegninger ændrer forhåndsvisningen, indtil de anvendes.

En værktøjsholder til drejning bruger radiale retninger og spindelretninger samt et spidspunkt i koordinatsystemet for drejning. En borestang kan vælge sit kropskoordinatsystem. Kontrollér forhåndsvisningen og eventuelle indstillinger for skæreplattezoner, før du anvender kroppen.

En importeret krop kan indeholde flere modulære stykker. Sektionen **Assembly** viser hvert stykke og dets navngivne koordinatsystemer. Vælg **Attach piece…** for at tilføje en STEP-, STL- eller OBJ-adapter eller -spændeenhed. Tomme felter **Target CSYS** og **Piece CSYS** anmoder om en automatisk sammenkobling mellem et entydigt ISO 13399-par af `MCS` og `CSW`. For at afklare en tvetydig sammenkobling skal du vælge **Target piece** og indtaste navnene på de to koordinatsystemer. Listen over stykker bruger indekser, der starter ved nul. **Remove** fjerner ét stykke som en ændring, der kan fortrydes; den kan ikke fjerne det sidste stykke.

STL og OBJ indeholder ikke navngivne STEP-koordinatsystemer. Hvis den automatiske samling til en sammensat enhed ikke har egnede koordinatsystemer, skal du bruge egnede navngivne STEP-modeller eller de udtrykkelige placeringsmuligheder, der er tilgængelige via [MCP](@/guide/automate/mcp.md). CamCraft afviser manglende eller tvetydige sammenkoblinger i stedet for at gætte. Den kombinerede krop gemmes med projektet og værktøjsbiblioteket.

**Clear body** fjerner en anvendt krop. Et værktøj til fræsning går derefter tilbage til sin holdercylinder. Et værktøj til drejning uden en krop har ingen værktøjsholder, der bliver vurderet. Læs operationens advarsler og [afvisninger](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Værktøjskomponenter og stakke

Et værktøj kan opbygges af komponenter: for eksempel en værktøjsholder, en spændetang og en fræserkrop, eller en drejeholder og en skæreplatte. Listen over de komponenter, der opbygger et værktøj, er dets komponentstak. Dokumentet indeholder en tabel med delte komponenter. En redigering af én komponent opdaterer hvert værktøj, der bruger den, i ét fortrydelsestrin, og de værktøjers operationer bliver Stale. CamCraft afviser at slette en komponent, som et værktøj bruger, og afviser en stak, hvis dele ikke har den rette pasning, og nævner det ved navn.

CamCraft læser ISO 1832-koder for skæreplatter og ISO 5608-koder for værktøjsholdere. Det kontrollerer, at en skæreplatte har pasning til sædet i en værktøjsholder, og at et skaft har pasning til en kobling. Hver uoverensstemmelse har en navngiven årsag.

I vinduet Tool library:

- Fanen **Tool** viser værktøjets **Component stack**. **Apply stack** anvender den i ét fortrydelsestrin. **Detach to standalone tool** beholder værktøjet uden dets links til komponenterne.
- Stakken viser referencelængden, skærediameteren og hjørneradius for hele stakken. **Swap** sætter en del, der passer (har den rette pasning), i stedet for én del i ét fortrydelsestrin.
- Kilden **My library** viser dit komponentbibliotek og dokumentets komponenttabel. **Show compatible parts** viser kun de dele, der har pasning til den valgte del.
- Komponenteditoren redigerer navnet, skæreplattekoden og værktøjsholderens referencelængde. Dens **Apply** opdaterer hvert værktøj, der er opbygget med delen, i ét fortrydelsestrin.

Planfræsere og skaftfræsere med vendeskær i flere sæder henter hele deres værktøjspost fra dokumentets komponenter: skær, sporlængde, centerskær, værktøjsmateriale og rækker med skæredata. Én redigering af den delte skæreplatte opdaterer hvert sådant værktøj.

En borestang i en VDI-bøsning med en rund boring eller en Weldon-boring danner også et værktøj til drejning. Stakken sidder på den aksiale station, orienteringen udledes af sædets og skæreplattens højre- eller venstreudførelse, og stangen hviler på det anslag i boringen, som bøsningen angiver, eller sidder med sit angivne udhæng. Udhænget er værdien **Stick-out** i stangens række: afstanden fra boringens næseflade til skærepunktet. Det virker også i en gennemgående boring uden anslag; et angivet anslag begrænser så kun, hvor dybt stangen kan gå ind. Et angivet udhæng har forrang for anslaget i boringen, og en adapter i en boring kan også angive et. Stakkens værdier viser udhænget og dets forhold til stangens diameter. Båndene for sikkerhedsafstand aflæses på kroppene i hele stakken, bøsning og stang tilsammen, med stangen ved dens angivne udhæng. Et udhæng, der er 0 eller mindre, der ikke efterlader noget skaft i boringen, eller som skubber skaftet forbi anslaget i boringen, afvises med en meddelelse, der nævner det. En boring, der ikke løber langs bøsningens akse, en VDI-blok og en stak, hvor én komponent har en drejekrop, og en anden ikke har nogen, afvises med en meddelelse, der nævner dem; se [Sådan læser du en afvisning](@/guide/reference/refusals.md).

CamCraft advarer også, uden at blokere noget, når en stang eller adapter i en rund boring eller Weldon-boring stikker mere end 4 x sin skaftdiameter (D) ud, eller når mindre end 3 x D af skaftet er spændt fast i boringen. Det er de anbefalede grænser, som CamCraft angiver for en borestang af stål. Stakken viser advarslen (for eksempel "overhang 4.6 x D exceeds 4 x D"), og MCP-svaret fra `get_tool_assembly` giver en liste `warnings` for det pågældende sæde. Et skaft uden kendt diameter får ingen advarsel. Kontrollér de faktiske grænser fra producenten af borestangen for din stang.

Et værktøj til drejning kan opbygges af en drejeholder eller borestang og en skæreplatte. **Component stack** tilbyder drejeholderne og de skæreplatter, der har pasning til dem. Den viser spidsrundingen, orienteringen og den indskrevne cirkel. Stakken angiver værktøjsspidsen ved spidsrundingens centrum, orienteringen (1 til 8), spidsrundingen og ét legeme til sikkerhedsafstand for hele stakken. En redigering af skærepladen opdaterer hvert værktøj, der bruger den.

Projektet gemmer sin komponenttabel og komponentstakken for hvert værktøj (projektfilversion 84). Dine egne komponenter ligger i brugerens komponentbibliotek, `components.camcomponents`, ved siden af de indbyggede holdere og startværktøjer. **Save to My library** føjer en komponent til det. En ændring i biblioteket kommer kun ind i et projekt, når du vælger **Sync from library**, som er ét fortrydelsestrin. Når et projekt åbnes, anvendes en ændring fra biblioteket aldrig af sig selv.

Komponentbiblioteket gemmer også en komponents oplysninger om skæreværktøjet til fræsning og en skæreplattes skæredata som valgfrie poster. **Sync from library** kopierer de værdier, som biblioteksposten angiver, ind i dokumentet, gennem den samme komponentredigering og i ét fortrydelsestrin sammen med de værktøjer, der afhænger af den. En ældre bibliotekspost, der udelader et felt, bevarer dokumentets værdi. Biblioteket afviser fortsat et drejebænkslegeme og en gitterpost.

**My library** viser "My library is empty" og angiver den sti, hvor den første lagring vil oprette filen, indtil filen findes. **Change location…** på den linje åbner en mappevælger og flytter **My library** til en mappe, du vælger; **Default location** går tilbage. Valget bevares efter en genstart. CamCraft kontrollerer først den nye mappe: en relativ sti, en manglende mappe eller en biblioteksfil dér, som ikke kan læses, afvises med "My library location not changed: ...", og den gamle placering bevares. En ny mappe uden en biblioteksfil får en kopi af dine egne poster; den gamle fil røres ikke.

**Body from file…** i komponenteditoren fastlægger en komponents legeme ud fra en STEP-, STL- eller OBJ-fil som ét fortrydelsestrin, hvor hvert værktøj, der er opbygget af komponenten, udledes på ny. Vælg, hvordan legemet skal bedømmes: Spindle (spindel) eller Lathe (drejebænk). En STEP-fil har sine egne ISO 13399-koordinatsystemer med; for en STL- eller OBJ-fil tager gruppen **Mesh body** (gitterlegeme) et navn, et nulpunkt, en Z-akse og en X-akse for hvert koordinatsystem (**Add frame**, **Remove frame**). Gruppen viser det gemte filnavn og koordinatsystemerne som skrivebeskyttet tekst. En afvisning vises på editorens fejllinje med præfikset "mesh body not set:". En manuel redigering af legemet fjerner registreringen af filen. I browserversionen er knappen deaktiveret, ligesom **Attach piece…** er det.

Agenter bruger de samme kommandoer gennem `list_tool_components` og de andre værktøjer i [MCP](@/guide/automate/mcp.md).

## Opskrifter til plasmabrænder

En plasmabrænder kan have opskrifter med skæredata for et materiale og en nøjagtig pladetykkelse. En opskrift gemmer snittilspænding, snitfuge og valgfrie data for hulslåning og højde. Projekter, værktøjsbiblioteker og MCP-værktøjsdefinitioner bevarer disse rækker. Værktøjssiden bevarer dem, men viser dem ikke som almindelige materialerækker og tilbyder endnu ikke en opskriftseditor.

Den gemte opskrift ændrer endnu ikke operationen eller det postede program. Se [Gemte brænderopskrifter](@/guide/operations/operations-plasma.md#stored-torch-recipes) for felterne, valideringen og de nuværende begrænsninger.

## Import og eksport

**Export library…** skriver alle dokumentets værktøjer til en `.camtools`-fil, en Tormach PathPilot-værktøjstabel i `.csv`-format eller et Hurco WinMax-bibliotek i `.TCM`-format (valgt med gemmefilteret eller filtypen). Hvis det valgte filnavn ikke har nogen filtype, tilføjer CamCraft `.camtools`. Det oprindelige format er JSON med `format: "camcraft-tools"`, en `version`, `units: "mm"` og et `tools`-array med poster af typen `{name, definition}`. Ved skrivningen vælges den version, som de gemte værktøjsdata kræver; et bibliotek med holderreferencer kræver mindst version 4. Et bibliotek med et venstreskærende værktøj kræver version 7. Version 8 indeholder værktøjskomponenter og værktøjsstakke. Importen tilføjer værktøjskomponenterne i det samme fortrydelsestrin og genbruger en komponent med det samme indhold. Den afviser en anden komponent med det samme id. Længder i `.camtools` forbliver i millimeter, også når visningen bruger tommer. Styringens værktøjsnumre hører til dokumentet og gemmes ikke i definitioner i `.camtools`.

**Import library…** accepterer filer af typen `.camtools` eller `.json` i dette oprindelige format, Tormach PathPilot-værktøjstabeller til fræsemaskine i `.csv`-format og Hurco WinMax-værktøjsbiblioteker i `.TCM`-format. Den accepterer også et rent JSON-array med poster af typen `{name, definition}`, såsom de værktøjer, der oplistes af MCP `get_job`. En filtype `.json` alene gør ikke et leverandørbibliotek kompatibelt. Biblioteksformaterne fra Fusion og HSMWorks understøttes ikke.

Vælg importtilstanden, før du åbner filen:

| Tilstand | Virkning |
| --- | --- |
| **Add (rename duplicates)** | Behold eksisterende værktøjer. Spring et identisk værktøj over. Omdøb et andet værktøj med et allerede brugt navn til `Name (2)` og derefter til det næste ledige suffiks. |
| **Update same-named** | Opdater værktøjer med matchende navne på stedet. Behold deres styringsnumre og operationsreferencer. Tilføj nye navne. |
| **Replace library** | Opdater matchende navne, og tilføj nye navne. Fjern dokumentværktøjer, der ikke findes i filen, medmindre en operation bruger dem. |

**Import tool holders** (i **Settings > Tools and import**; menuen **Import…** har et link til den) bestemmer, om importerede legemer følger med værktøjerne. Den er markeret som standard og huskes som en brugerindstilling. I tilstanden Add tilføjes rene værktøjsposter, hvis markeringen fjernes. I tilstanden Update eller Replace bevares en eksisterende holder i dokumentet, hvis markeringen fjernes; en fil uden legeme bevarer også den holder. Den bevarede holder skal have den rette pasning til det indkommende værktøj. Hvis importen ændrer et legeme, kan det gøre operationer forældede.

Samme afsnit i desktopappen har en række **cadmpeg program**: den fulde sti til cadmpeg-konverteren til oprindelige CAD-filer. Lad den stå tom for at søge i PATH. En sti skal være absolut; en sti, der afvises, nævnes på statuslinjen og ændrer intet. Intet oprindeligt format konverteres endnu gennem den.

Hele filen og den planlagte import kontrolleres før enhver ændring. En import er ét fortrydelsestrin. Resultatet angiver, hvilke værktøjer der blev tilføjet, omdøbt, sprunget over, opdateret, erstattet eller fjernet, og hvilke holdere der kom med. Se [CLI](@/guide/automate/cli.md) og [MCP](@/guide/automate/mcp.md) for udveksling uden brugerflade.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Maskinens værktøjstabeller (Tormach PathPilot og Hurco WinMax)

CamCraft importerer og eksporterer styringens værktøjstabeller, så værktøjsnumrene og diametrene i dit job stemmer overens med din maskine eller simulator, uden at du skal indtaste hver række igen.

### Tormach PathPilot (.csv)

**Overfør værktøjer fra PathPilot til CamCraft:**

1. Åbn fanen **Offsets** på PathPilot-styringen (eller PathPilot Hub), og vælg **Export**.
2. Indtast et filnavn, og gem `.csv`-filen. På en maskine kopierer du filen til et USB-drev fra fanen **File**.
3. Sørg i CamCraft for, at dokumentenhederne (**mm** eller **Inches**) svarer til enhederne på din PathPilot-maskine (eller angiv `"units"` i MCP-/scriptkald).
4. Åbn **Tool library**, vælg en importtilstand (brug **Replace library**, hvis du erstatter et eksisterende værktøjssæt, der deler `T`-numre), og vælg **Import library…** for at vælge `.csv`-filen.

CamCraft læser for hver udfyldt række værktøjsnummeret (1–1000), diameteren, beskrivelsen og valgfrie koder (`R:` hjørneradius, `loc:` sporlængde, `<n>FL` antal spor, materiale og Tormach-nummeret `[part]`). Det beholder PathPilot-feltet `Description` som værktøjets navn og springer tomme værktøjspladser over. PathPilot-værdierne i `Z offset` er maskinens pladsholdere og behandles ikke som værktøjets udhæng; negative værdier i `Max RPM` (såsom `-2.0` på en sonde) er markører, ikke omdrejningstal. Udfyld manglende felter såsom spor, sporlængde, omdrejningstal/tilspændinger og holdergeometri i CamCraft, før du genererer værktøjsbaner.

**Send CamCraft-værktøjer til PathPilot Hub eller maskinen:**

1. Tildel hvert værktøj det styringsnummer, du vil poste (`1`–`1000`). Ved postning skriver CamCraft disse værktøjsnumre til styringen som `T<n>` (og `H<n>` som værktøjslængdekorrekturer).
2. Vælg **Export library…** i **Tool library**, og gem med filtypen `.csv` (med de dokumentenheder, der svarer til profilen for din PathPilot-maskine eller Hub). CamCraft skriver den påkrævede overskriftsrække `Mill Tool Table` og kolonnerne `Tool number,Description,Z offset,Diameter,...` med nulstillede værktøjslængdekorrekturer.
3. Åbn fanen **Offsets** i PathPilot eller PathPilot Hub, vælg **Import**, og vælg den eksporterede `.csv`-fil, så simulatoren eller maskinen har de samme værktøjsnumre og diametre som dit postede `.nc`-program. Indmål værktøjslængdekorrekturerne i Z ved berøring, eller indtast dem på styringen, før du bearbejder.

### Hurco WinMax (.TCM)

**Import library…** læser også Hurco WinMax `.TCM` XML-værktøjsbiblioteker og bevarer værktøjsnumre, navne, diametre, antal spor, spor-/værktøjslængder, vinkler, spidsradier, gevindets deling, producentnavne og `AbsoluteGaugeLength` (som holderens referencelængde). Hurcos `ToolType`-koder knyttes kun til CamCrafts værktøjstyper efter en fast tilordning; en WinMax-værktøjstype, som CamCraft ikke har en tilsvarende type til (f.eks. notfræsere til kilenoter, svalehalefræsere, hjørneafrundingsfræsere eller fræsere til bagsideundersænkning), afvises med angivelse af typens navn i stedet for at blive gættet.

**Export library…** med filtypen `.TCM` skriver UTF-8 XML med BOM og CRLF-linjeskift, som kun indeholder de felter for værktøjsgeometri, der hører til CamCraft. Styringens tilstandsdata (`UsedTime`, `Flags`, `GeometryFlags` og indeks for sondens offsets) udelades, så import i WinMax ikke nulstiller værktøjets standtid eller sondedata. Det skal stadig verificeres på maskinen, at en WinMax 9.01-styring accepterer eksporterede, delvise `.TCM`-filer.

Hvad filen angiver som `AbsoluteGaugeLength`, afhænger af værktøjets holder:

| Holder | `AbsoluteGaugeLength` |
| --- | --- |
| Intet holderlegeme | Værktøjets holderlængde, som den er indtastet på værktøjet |
| Biblioteksholder (valgt, eller maskinens standard) | Referencelængden fra biblioteket |
| Holderlegeme til drejebænk (en borestang) | Værktøjets holderlængde, som den er indtastet på værktøjet |
| Tegnet holderprofil, importeret holderlegeme, komponentstak | Ingen fil: eksporten afviser værktøjet |

En tegnet eller importeret værktøjsholder eller en komponentstak angiver ikke nogen målelængde, og det vides ikke, hvad en WinMax-styring gør med et værktøj, der mangler elementet. Eksporten afviser et sådant værktøj ved navn og skriver ingen fil. Eksportér det til `.camtools`, som bevarer værktøjsholderen hel.

Eksporten afviser også et værktøj, hvis holderdiameter filen ikke kan indeholde: Importen giver et værktøj med en referencelængde en holder med en diameter på to gange skaftets diameter, dog mindst 20 mm. En bredere holder, f.eks. en biblioteksholder, afvises med angivelse af navnet; brug `.camtools` for at bevare den.

## Nummerering af værktøjer

**Tool number** angiver maskinens nummer i styringen. Nul betyder værktøjets position i dokumentets værktøjsliste, talt fra en. Et eksplicit nummer skal være mellem 1 og 99999. En maskine kan angive en lavere grænse for styringen (`tooling.max_tool_number`, se [Maskiner](@/guide/check-and-post/machines.md)); alle postprocessorer afviser et værktøjsnummer over den. Værktøjsnummeret giver det udlæste `T`-ord og nummeret på længdekorrekturen, hvor den pågældende postprocessor bruger et sådant. Værktøjer, der importeres fra en PathPilot `.csv`- eller Hurco `.TCM`-tabel, beholder filens numre i styringen (`T<n>`), og importen er ét trin, der kan fortrydes.

To forskellige værktøjer kan ikke bruge det samme eksplicitte nummer. En senere kontrol ved postprocessering opdager også en konflikt mellem et eksplicit nummer og et automatisk nummer efter listeposition. Kontrollen gælder de værktøjer, der bruges på hver maskine, herunder værktøjer, der bruges af forskellige opspændinger på den maskine. Tildel forskellige numre, der svarer til den virkelige maskines værktøjstabel, før postprocessering.

## Almindelige afvisninger

| Meddelelse eller tilstand | Handling |
| --- | --- |
| `the document has no tools to export` | Tilføj et værktøj før eksport. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, ikke-understøttet version eller ikke-understøttede enheder | Brug en gyldig `.camtools`-fil, PathPilot `.csv`-fil eller Hurco `.TCM`-fil. Lad række 1 fra PathPilot være uændret. |
| Et værktøj forekommer to gange, har intet navn eller har ugyldige størrelser | Ret den nævnte post. Størrelser skal være endelige tal og gyldige for værktøjstypen. |
| Hurco-værktøjstypen har ingen tilsvarende værktøjstype i CamCraft | Fjern eller konvertér den nævnte Hurco-værktøjstype, der ikke understøttes (f.eks. notfræser til kilenoter, svalehalefræser eller fræser til bagsideundersænkning). |
| `tool number T<n> is already '<other>'s` | Brug tilstanden **Replace library**, eller omnummerér først det værktøj i dokumentet, der giver konflikten. |
| `nothing to import` | Alle importerede værktøjer stemmer allerede overens med dokumentet. Ingen ændring er nødvendig. |
| `replace would remove tool` | Behold det værktøj i biblioteket, eller tildel et andet værktøj til den nævnte operation. |
| Et bevaret eller importeret legeme passer ikke | Ret værktøjets og legemets mål eller placering. Importen anvender intet. |
| En samlingsbetingelse (mate) mangler eller er tvetydig | Angiv de nødvendige koordinatrammer, og vælg de nævnte koordinatsystemer for målet og for den del, der skal placeres. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Brug Haas-postprocessoren, som skriver en venstregevindtap som G74. På alle andre postprocessorer skal du bruge en højregevindtap eller fremstille gevindet på en anden måde. |
| `would both post as T` | Giv de to nævnte værktøjer forskellige numre i styringen. |

Disse kontroller erstatter ikke opmåling, en korrekt værktøjstabel i maskinen eller [afprøvning af programmet](@/guide/fundamentals/proving-out.md).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
