+++
title = "Verktyg och verktygsbibliotek"
description = "Skapa verktyg, ange hållare och verktygsnummer och utbyt verktygsbibliotek i CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

<a id="create-and-edit-a-tool"></a>

## Skapa och redigera ett verktyg

Öppna {{ <icon name="tools" /> }} **Tools** till vänster i menyfliksområdet. Välj **New...**, sedan **New tool…**, ge verktyget ett unikt namn och välj dess typ. Ange värden för skärande del, spånkanaler, skaft, verktygshållare, varvtal och matning. Välj **Add tool** för att spara det.

**Tools** öppnar det separata fönstret **Tool library**, inte en dockad panel. Du kan ha det öppet bredvid visningsfönstret medan Properties visar något annat. Den gamla dockade fliken för verktygsbiblioteket finns inte längre. **View > Tool library…** öppnar också fönstret. På **Cutting tools** väljer du **Document** för jobbets verktyg eller **Catalog** för inbyggda verktyg. Filtren för verktygstyp och namn gäller båda källorna. **My library** visar dina egna verktygskomponenter (se [Verktygskomponenter och staplar](#tool-components-and-stacks)).

Fönstret har en sidrubrik och en sidfot på varje sida. Sidrubriken innehåller vägen tillbaka, sidans namn och flikarna **Cutting tools** och **Holders**. Sidfoten visar ett tips och sidans knappar: **Close** i en lista, eller **Duplicate**, **More**, **Revert** och **Apply** för ett öppet verktyg. Ett nytt verktyg har **Cancel** och **Add tool** där.

**Duplicate** är inaktiverad så länge redigeraren har ett utkast som du inte har tillämpat: verktygsfälten, ett val av verktygshållare eller en kontur för en Custom-hållare, en importerad eller omplacerad kropp, eller en komponentstapel som skiljer sig från den lagrade. Hjälptexten vid muspekaren anger varje utkast med ej tillämpade ändringar. **Apply** för in alla. Ett klick på den inaktiverade knappen gör ingenting och behåller utkastet. När du har tillämpat utkastet fungerar Duplicate igen. **Export…** och **Save to My tools** under **More** väntar av samma skäl: de skriver det lagrade verktyget, inte de värden som du har skrivit in.

Verktygslistan har en rubrikrad med en sökruta, **Search tools**. Sökningen läser namn, typ, diameter, hållare, verktygsnummer, artikelnummer och leverantör. Rubriken visar "N of M tools" (antalet visade verktyg av totalen). Sidofältet till vänster visar varje verktygskategori. Listan har en kolumn **Recipes** och en kolumn **in document**.

Klicka på en kolumnrubrik för att sortera listan: första klicket sorterar A till Z, nästa Z till A och det tredje återgår till den ursprungliga ordningen. Rubrikerna från **T** till **Recipes** sorterar; kolumnerna för ritningen och markeringarna gör det inte. Sorteringen ändrar bara visningen: den ändrar inget verktyg och lägger inte till något i Undo.

I listan Document anger kolumnen **Holder** vilken hållare ett verktyg har:

| Hållare | Verktyget har | Mätlängd |
|---|---|---|
| Ett namn, till exempel "BT40 ER32 x 115" | en hållare från biblioteket | mätlängden plus utsticket |
| **Drawn** | en ritad hållarprofil | **Unknown** |
| **Body** och ett filnamn | en importerad kropp | **Unknown**, eller ett streck för en svarvkropp |
| **Assembly** | en komponentstapel | ett streck: öppna verktyget för att se dess stapel |
| **No holder** | ingen hållare | ett streck |

En ritad profil och en importerad kropp anger ingen mätlängd, och CamCraft gissar inte någon utifrån konturen. Peka på cellen Holder för att se vad kollisionskontrollerna använder. För ett verktyg för fräsning med **No holder** använder de hållarcylindern från verktygets mått, och texten anger dess storlek.

Om du vill ändra ett dokumentverktyg i det här fönstret markerar du det i Document-listan och väljer **Edit...**. Verktyget tar hela fönstret, med sin ritning bredvid fälten; **‹ List** återgår till listan. Fälten står i avsnitten **Tool**, **Geometry**, **Holder**, **Cutting data** och **Details** (materialgruppen och katalogfakta). Ändra fälten och välj **Apply**: talen, verktygshållaren och namnet är ett enda ångra-steg. Om något av dem nekas lagras ingenting och varje inskrivet värde finns kvar. När du lämnar verktyget med **‹ List**, en annan sida eller **Close** tillämpas dina ändringar också. **Revert** förkastar dem. Fönstret har sitt eget utkast; det du skriver där skriver inte över ett separat utkast i Properties. Att markera ett verktyg i fönstret byter inte vad Properties visar.

Ett öppet verktyg visar namnet, verktygsnumret, spånkanalerna, skruvlinjevinkeln, verktygsmaterialet och centrumskär. Det visar också utsticket och den mätlängd som följer av det. En kontroll av spännområdet talar om när skaftet ligger utanför verktygshållarens spännområde. Utsticket följer verktygets längd utanför hållaren (spånkanaler och skaft tillsammans) tills du skriver in ditt eget mått. Det kan aldrig vara längre än den längden: sidan meddelar det när ett kortare verktyg minskar det. Standardvyn är en skalenlig sidoritning av verktyget.

När du lägger till ett verktyg på en maskin med reserverade magasinsplatser visar fönstret samma nästa verktygsnummer som **Add tool** ger. En maskin där alla platser för sond är upptagna får ett avslag som säger vad du ska göra. Om verktygets varvtal ligger utanför spindelns varvtalsområde på den monterade maskinen varnar fönstret och MCP-verktyget `add_tool` direkt. Maskinkontrollen anger åtgärden: redigera verktygets varvtal eller tillämpa skärdata.

Du kan fortfarande markera ett verktyg i dokumentet i Browser för att redigera dess inställningar i Properties. **Edit tool shape** öppnar det befintliga formfönstret; om Properties visar ett annat verktyg byter det först till detta verktyg för formredigering. Redigeringar och importer läggs i ångringshistoriken. En ändring av geometrin kan göra operationerna som använder verktyget inaktuella. Generera de operationerna igen före postning.

Källan **Catalog** i fönstret för verktygsbiblioteket erbjuder inbyggda verktyg. Välj **Add** bredvid en tillgänglig post för att kopiera den till dokumentet. Kopian kan sedan redigeras. Avsnittet **Details** i redigeraren lagrar materialgrupp, artikelnummer, leverantör, beläggning och anteckningar; skruvlinjevinkeln finns i avsnittet **Geometry**. De följer med verktyget i ett projekt och i ett verktygsbibliotek. Import matchar verktyg efter namn, inte efter artikelnummer.

En gängtapp lagrar sin gängriktning. Redigeraren för gängtappar har en kryssruta **Left-hand tap**. Radens tips säger att en postprocessor som inte deklarerar `leftHandTapping` avvisar denna gängtapp vid postning. Äldre verktyg är högergängade. Haas-postprocessorn skriver en vänstergängad stel gängning som G74 under M04. Ingen av de andra inbyggda postprocessorerna skriver någon cykel för vänstergängning, så CamCraft avvisar en vänstergängad gängtapp på dem vid postning, innan någon NC-fil skrivs. Meddelandet anger operationens namn: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Utdata för högergängning är oförändrade. Gängriktningen följer med verktyget i projekt, verktygsbibliotek och ångring.

Ett skärande verktyg lagrar också sin skärriktning. Varje verktygstyp som roterar en spindel har en rad **Left-hand cutter (M4)**. Ett vänsterskärande verktyg postar `M4`. En postprocessor som inte kan reversera spindeln avvisar ett vänsterskärande verktyg och anger verktygets namn, både när det skapas och vid postning. En ändring av skärriktningen gör operationerna som använder verktyget inaktuella. Ett projekt med ett vänsterskärande verktyg kräver projektfilsversion 83 eller senare.

Välj **Edit tool shape** för att öppna `Tool shape: <name>`. Hållarbiblioteket kommer först, följt av flikarna **Body** och **Profile**. Import av kroppar och ritade profiler redigeras där; Properties behåller verktygets inställningar. **Close** stänger formfönstret och behåller verktyget.

Förhandsvisningen från sidan ritar de hållarband som kollisionskontrollen använder. För en maskinstandardhållare som du inte har ändrat ingår även den parametercylinder som kontrollerna använder som undre gräns för hållarens storlek, med marginal åt det säkra hållet. 3D-vyn av kroppen visas medan en Pick-knapp är aktiverad för val av en spets eller en axel.

3D-förhandsvisningen i fönstret för verktygsbiblioteket ritar spiralformade spånkanaler på varje verktyg med en skärande del: ändfräsen, kulfräsen och fräsen med hörnradie, den koniska fräsen (fasfräsen), kilspårsfräsen, T-spårfräsen, laxstjärtsfräsen och klubbfräsen, formfräsen, fräsarna för gängfräsning, spiralborren och gängtappen. Antalet spånkanaler och skruvlinjevinkeln hämtas från verktyget. Svarvverktyg, sonden, elektroden samt strål- och trådverktygen behåller en enkel rotationsmodell. Spånkanalerna är bara en bild: kontrollerna av kollision, oavsiktlig avverkning och verifiering, simuleringen och verktygsbanorna behåller verktygets hela rotationsvolym. Ett tema färgsätter verktygshållaren, skaftet och spånkanalerna med nycklarna `tool_model_holder`, `tool_model_shank` och `tool_model_flute`.

**Waterjet nozzle** är en verktygstyp för vattenskärningsmaskiner (se [Maskintyper](@/guide/check-and-post/machines.md)).

**T-spårfräsar, kilspårsfräsar och laxstjärtsfräsar** skär en motsläppning med en operation av typen [Motsläppning i spår](@/guide/operations/operations-2d.md#slot-undercut). Diametern är huvudets, skärlängden är huvudets höjd och skaftets diameter och längd är halsens. En laxstjärtsfräs har dessutom **Flank angle**, vinkeln mellan dess undersida och dess flank (den lutande sidan), och **Corner radius**, radien på hörnet vid spetsen. Huvudet är bredast vid hörnets ekvator, en hörnradie ovanför spetsen; hörnradien 0 ger ett skarpt hörn. Geometrin för motsläppningen, kontrollerna av oavsiktlig avverkning och materialsimuleringen läser av hörnradien, och verktygsredigeraren visar den.

En **Lollipop cutter** har ett kulhuvud på en smalare hals. Diametern är kulans. Skärlängden anger var halsen lämnar kulan, inte kulans höjd: kulan fortsätter till en diameter ovanför spetsen. En 10 mm kula med en 4 mm hals godtar en skärlängd från 5 mm till cirka 9.583 mm; en skärlängd på 10 mm avvisas. Skaftets diameter och längd är halsens, och den angivna fräsen måste rymma hela kulan. Kontrollerna av oavsiktlig avverkning och materialsimuleringen bedömer hela kulan.

**Centre cutting** anger om fräsen kan dyka rakt ned i material. Ställ in det enligt det verkliga verktygets specifikation. Verktyg för svarvning har även inställningar för orientering eller avkänt hörn. Dessa beskriver punkten som har känts av på maskinen; se [Svarvning](@/guide/operations/operations-turning.md).

### Svarvverktyg i katalogen

De fem svarvverktygen i den inbyggda katalogen (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` och `TD-1732-60`) anger hårdmetall som verktygsmaterial, så att förslag på skärdata kan ges för dem. `TN-1600-0R8` startar på 2500 rpm, vilket ligger inom spindelgränsen för Tormach 15L Slant-PRO, så en första operation för planskärning kan postprocessas för den maskinen.

## Skärdata för trä och plast

På en operations flik **Feeds** öppnar du **Cutting data** och väljer **Workpiece material**. Bland valen finns **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** och **HDPE**. Listan har även metallen **Copper (C11000)**, med egna rader för skärdata. Ange även verktygets **Tool material** och **Flutes**. Förslaget visar skärhastighet, spånbelastning, spindelns rpm och matning. **Apply suggestion** skriver in spindelvärdet och matningen som en enda ändring som kan ångras; verkställ eller återställ först eventuella andra ändringar på operationens sida.

För till exempel en ficka i plywood med en ändfräs i hårdmetall väljer du Plywood, Carbide och fräsens faktiska antal spånkanaler. Läs föreslaget rpm-värde, föreslagen matning och eventuella anmärkningar om maskinens gränser innan du verkställer. Materialtabellerna för överfräsar använder fräsens diameter för att välja spånbelastning. En spindelgräns ändrar det föreslagna rpm-värdet och räknar om matningen vid det värdet så att spånbelastningen behålls; avläsningen anger när detta sker. Detta är förslag på startvärden: kontrollera dem mot specifikationerna för fräsen och maskinen.

Om material, verktygsmaterial eller antal spånkanaler saknas visas **No suggestion** tillsammans med orsaken. Ange den uppgift som nämns; CamCraft gissar den inte. Gruppen **Cutting data** i verktygsredigeraren har även **Add material row** för att lagra egna värden för rpm och matning för varje material. **Apply** sparar dessa rader. Ett upprepat material, eller ett rpm-värde eller en matning som inte är positiv, avvisas med ett meddelande som anger verktygets namn. Raderna och materialvalet följer med projektet.

## Recept

I fönstret för verktygsbiblioteket har avsnittet **Cutting data** för ett öppet verktyg ett recept för varje arbetsmaterial. Ett recept är verktygets spindelvarvtal och matning för det materialet. Avsnittet förklarar detta högst upp. Raden för detaljämnets material har en stjärna. Varje rad visar även skärhastigheten och spånbelastningen som följer av radens varvtal och matning.

- **Add material…** lägger till en rad för ett material som verktyget saknar rad för.
- **Suggest feeds and speeds** fyller i en rad med matning och varvtal från tabellerna för skärdata.
- **Copy recipes from tool…** kopierar raderna från ett annat verktyg.

Välj **Apply** för att behålla raderna. Kontrollera varje föreslaget värde mot specifikationerna för fräsen och maskinen.

<a id="holders-and-profiles"></a>

## Verktygshållare och profiler

Ett verktyg för fräsning utan egen kropp använder den cylinder för verktygshållaren som anges av dess diameter och längd. Redigerarens flik **Profile** har **Draw holder** och **Draw cutter**. En egen profil för en verktygshållare är en tabell med axiella positioner, radier och valfria bågradier. Välj **Apply profile** för att lagra den. **Draw cutter** redigerar konturen för fräsen, halsen och skaftet; välj **Apply cutter** för att lagra den konturen.

**Holder library** under verktygshållarens profil har inbyggda verktygshållare för BT30, BT40, CAT40, Tormach TTS och cylindriskt skaft. Välj **Library holder**, ställ in mätlängd och utstick och välj **Apply holder**. Mätlängden går från spindelns mätlinje till verktygshållarens nos. Utsticket går från verktygets spets till verktygshållarens nos. Väljaren kontrollerar att verktygets skaft passar i den valda inspänningen. Verktyget lagrar den verkställda verktygshållaren med dess namn i biblioteket, och Properties visar verktygshållarens diameter och längd för den posten. Profiltabellen visar dess kontur. Om du redigerar en punkt och väljer **Apply profile** blir verktygshållaren en egen profil.

Bibliotekets verktygshållare är en referens: postens namn, mätlängden och utsticket följer med verktyget. En rättad post i biblioteket når därför de verktyg som anger den. En okänd post eller en ogiltig passning avvisas med ett meddelande som anger namnet; CamCraft byter inte ut den mot en annan verktygshållare. Om du verkställer en oförändrad kontur behålls referensen. Om du redigerar en punkt blir verktygshållaren egen.

**Inkompatibel filändring:** referenser till verktygshållare kräver projektformat version 70 eller senare och `.camtools` version 4 eller senare. Äldre byggen som bara stöder projektversion 69 eller version 3 av verktygsbiblioteket avvisar dessa nyare filer. En äldre ritad kopia läses in som en egen profil med samma kontur. En äldre cylinder för en verktygshållare behåller sina egna mått; ingen av dem omvandlas i tysthet till en referens till biblioteket.

Biblioteket med verktygshållare har nu fler konor och verktygshållare:

- Verktygshållare för HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 och ISO30 för överfräsar, var och en med spännhylsechuckar för ER och Weldon-hållare med sidolåsning. Varje HSK-kona är också ett spindelfäste som en maskinfil kan ange.
- Verktygshållare för BT50 och CAT50 med ER-nos och Weldon-nos.
- Verktygshållare för SK50 (ER16 till ER50, Weldon) och spännhylsechuckar för ER50 på konorna BT40, CAT40, SK40, BT50, CAT50 och SK50.
- Krympchuckar enligt DIN 69882-8 på varje kona utom TTS, HSK-A125 och HSK-E25. Väljaren grupperar dem som en enda post "<taper> Shrink", till exempel "HSK-A100 Shrink".
- Hydrauliska expansionschuckar på HSK-A63, för urborrningar på 6 till 32 mm. Väljaren visar en enda rad, "HSK-A63 Hydraulic". Kroppen ritas som en enda rak cylinder som är bredare än den verkliga chucken, så att kontrollen hamnar på den säkra sidan.
- Inbyggda spännhylsor för ER från ER11 till ER40. En inbyggd ER-chuck, en spännhylsa och ett inbyggt solitt verktyg bildar en verktygsuppbyggnad.

Fliken **Holders** i fönstret för verktygsbiblioteket öppnar sidan **Holders**. Dess sökruta, **Search taper, clamp, size or name**, söker på konan, inspänningen, en storlek och namnet. Bibliotekets verktygshållare finns i ett hopfällbart avsnitt för varje kona; dina egna verktygshållare finns i en egen lista. Klicka på en verktygshållare, eller tryck på Enter eller Space på den markerade raden, för att se dess uppgifter och de verktyg som använder den. En inbyggd verktygshållare kan inte redigeras. Välj **Copy as user holder** för att skapa en verktygshållare som du kan redigera. En egen verktygshållare öppnas i ett formulär: kona, inspänning, spännområde, mätlängd och diametrar. En ritning visar spindelnosen och intervallet för skaftdiametrar. **Apply** uppdaterar varje verktyg som använder verktygshållaren i ett enda ångringssteg. CamCraft avvisar en ändring som bryter passningen för ett verktyg och anger verktygets namn.

I formuläret är **Body diameter** det bredaste stålet på kroppen nedanför flänsen. Endast en verktygshållare för krymppassning redigerar det värdet: en ER- eller Weldon-kropp är lika bred som sin nos, så redigera **Nose diameter** där i stället. **Largest diameter** är skrivskyddat och visar ritningens värde: flänsen eller kroppen, beroende på vilken som är bredast. En verktygshållare för krymppassning vars kropp täcks av flänsen kan inte läsas tillbaka med en kropp som är mindre än dess stål: formuläret och MCP-verktyget `edit_user_holder` avvisar den och anger dess namn, eller så öppnas verktygshållaren i komponentredigeraren.

**Export…** skriver dokumentets egna verktygshållare till en fil för verktygshållare (`.camcomponents`). **Import…** läser en sådan fil och lägger till dess verktygshållare som egna verktygshållare i dokumentet, i ett enda ångringssteg. MCP-verktygen `export_holders` och `import_holders` gör detsamma.

I formuläret för en egen verktygshållare kan du också redigera konturen punkt för punkt. **Edit outline…** öppnar rutnätet **Outline points**: en rad för varje punkt, med dess **Height** och **Radius** i mm, och en papperskorg för att ta bort den. **Add point** lägger till en rad, och **Cancel outline** förkastar redigeringen. Varje cell tar en längd från 0 till 1000 mm; ett värde som inte är en längd, eller som ligger utanför det området, avvisas med cellens namn (till exempel "Point 3 radius must be from 0 to 1000 mm") och ändrar ingenting. De två punkterna på axeln, och alla punkter vars borttagning skulle lämna färre än tre, har ingen papperskorg. **Apply outline** tar även med ett värde som du fortfarande håller på att skriva; det är ett enda ångra-steg och uppdaterar varje verktyg som använder verktygshållaren. **Import model (STEP)…** hämtar konturen från en `.step`- eller `.stp`-fil. För en verktygshållare som spänner fast (en ER-spännhylsa, en Weldon-urborrning eller en urborrning för krympfattning) måste konturen täcka verktygshållaren från nosytan upp till mätlinjen, och över hela den sträckan måste dess radie vara större än radien på det största skaft som verktygshållaren spänner. En kontur eller STEP-kropp som ligger innanför den urborrning som den spänner med avvisas med ett meddelande som anger namnet, höjden och radien, och ingenting tillämpas. Båda knapparna är inaktiverade så länge fälten har ändringar som inte har tillämpats.

Kontrollera måtten mot den verkliga sammanställningen. En post i biblioteket mäter inte den verktygshållare som sitter i din maskin.

<a id="imported-and-modular-tool-bodies"></a>

## Importerade och modulära verktygskroppar

Lägg till verktyget innan du importerar en kropp. Under **Body** väljer du **Import body…** och markerar en STEP-, STL- eller OBJ-modell av en verktygshållare eller en sammanställning. För ett verktyg i spindeln ställer du in **Tool axis (model direction, tip to spindle)** och **Tip offset (model origin above the tip)**. **Pick tip** och **Pick axis** kan ange dessa utifrån förhandsvisningen. Välj **Apply body** för att spara placeringen. Orbitering, zoom och val i vyn ändrar förhandsvisningen tills den tillämpas.

En stålhållare för svarvning använder radiella riktningar och spindelriktningar samt en spetspunkt i svarvningens koordinatram. För en borrstång kan du välja dess kroppsram. Kontrollera förhandsvisningen och eventuella inställningar för vändskärets zon innan du tillämpar kroppen.

En importerad kropp kan innehålla flera modulära delar. Avsnittet **Assembly** listar varje del och dess namngivna koordinatsystem. Välj **Attach piece…** för att lägga till en STEP-, STL- eller OBJ-adapter eller spännenhet. Tomma fält för **Target CSYS** och **Piece CSYS** begär en automatisk sammanfogning mellan ett unikt ISO 13399-par av `MCS` och `CSW`. För att lösa en tvetydig sammanfogning väljer du **Target piece** och anger namnen på de två koordinatsystemen. Listan över delar använder index som börjar på noll. **Remove** tar bort en del som en ändring som kan ångras; den kan inte ta bort den sista delen.

STL och OBJ innehåller inga namngivna STEP-koordinatsystem. Om den automatiska sammanfogningen saknar lämpliga koordinatramar använder du lämpliga namngivna STEP-modeller eller de uttryckliga placeringsalternativ som finns via [MCP](@/guide/automate/mcp.md). CamCraft avvisar saknade eller tvetydiga sammanfogningar i stället för att gissa. Den kombinerade kroppen sparas med projektet och verktygsbiblioteket.

**Clear body** tar bort en tillämpad kropp. Ett verktyg för fräsning återgår då till verktygshållarens cylinder. Ett verktyg för svarvning utan kropp har ingen stålhållare som bedöms. Läs operationens varningar och [avslag](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Verktygskomponenter och stackar

Ett verktyg kan byggas av komponenter: till exempel en verktygshållare, en spännhylsa och en fräskropp, eller en stålhållare för svarv och ett skär. Listan över de komponenter som bygger upp ett verktyg är dess komponentstack. Dokumentet innehåller en tabell med delade komponenter. En redigering av en komponent uppdaterar varje verktyg som använder den i ett enda ångra-steg, och operationerna för dessa verktyg blir Stale. CamCraft nekar borttagning av en komponent som ett verktyg använder, och nekar en stack vars delar inte passar ihop, med ett meddelande som anger namnet.

CamCraft läser skärkoder enligt ISO 1832 och koder för stålhållare enligt ISO 5608. Programmet kontrollerar att ett skär passar i sätet på en stålhållare och att ett skaft passar i en koppling. Varje avvikelse har en namngiven orsak.

I fönstret för verktygsbiblioteket:

- Fliken **Tool** visar verktygets **Component stack**. **Apply stack** tillämpar den som ett enda ångra-steg. **Detach to standalone tool** behåller verktyget utan dess länkar till komponenterna.
- Stacken visar mätlängden, skärdiametern och hörnradien för hela stacken. **Swap** byter ut en del mot en del som passar, i ett enda ångra-steg.
- Källan **My library** visar ditt komponentbibliotek och dokumentets komponenttabell. **Show compatible parts** visar bara de delar som passar den valda delen.
- Komponentredigeraren redigerar namnet, skärkoden och verktygshållarens mätlängd. Dess **Apply** uppdaterar varje verktyg som är byggt med delen, i ett enda ångra-steg.

Vändskärsfräsar för planfräsning och ändfräsar med flera skärsäten hämtar hela sin verktygspost från dokumentets komponenter: antal skär, skärlängd, centrumskärning, verktygsmaterial och rader med skärdata. En enda redigering av det delade skäret uppdaterar varje sådant verktyg.

En borrstång i en VDI-hylsa med rund urborrning eller Weldon-urborrning bygger också ett verktyg för svarvning. Stacken sitter på den axiella stationen, orienteringen härleds från sätets och skärets höger- eller vänsterutförande, och stången ligger an mot det anslag i urborrningen som hylsan anger, eller sitter med sitt angivna utstick. Utsticket är värdet **Stick-out** på stångens rad: avståndet från urborrningens nosyta till skärpunkten. Det fungerar också i en genomgående urborrning utan anslag; ett angivet anslag begränsar då bara hur djupt stången kan gå in. Ett angivet utstick går före anslaget i urborrningen, och en adapter i en urborrning kan också ange ett. Stackens värden visar utsticket och dess förhållande till stångens diameter. Banden för säkerhetsavstånd läses av på kropparna för hela stacken, hylsa och stång tillsammans, med stången vid sitt angivna utstick. Ett utstick som är 0 eller mindre, som inte lämnar något skaft kvar i urborrningen eller som trycker skaftet förbi anslaget i urborrningen avvisas med ett meddelande som anger namnet. En urborrning som inte går längs hylsans axel, ett VDI-block och en stack där en komponent har en svarvkropp och en annan inte har någon avvisas med ett meddelande som anger namnet; se [Läsa ett avslag](@/guide/reference/refusals.md).

CamCraft varnar också, utan att blockera något, när en stång eller adapter i en rund urborrning eller Weldon-urborrning sticker ut mer än 4 x sin skaftdiameter (D), eller när mindre än 3 x D av skaftet är inspänt i urborrningen. Detta är de rekommenderade gränser som CamCraft anger för en borrstång av stål. Stacken visar varningen (till exempel "overhang 4.6 x D exceeds 4 x D"), och svaret från MCP `get_tool_assembly` ger en lista `warnings` för det sätet. Ett skaft utan känd diameter får ingen varning. Kontrollera de gränser som tillverkaren av din stång faktiskt anger.

Ett verktyg för svarvning kan byggas av en stålhållare för svarv eller en borrstång och ett skär. **Component stack** erbjuder stålhållarna för svarv och de skär som passar i dem. Den visar nosradien, orienteringen och den inskrivna cirkeln. Stacken ger spetsen vid nosens centrum, orienteringen (1 till 8), nosradien och en kropp för säkerhetsavstånd för hela stacken. En redigering av skäret uppdaterar varje verktyg som använder det.

Projektet sparar sin komponenttabell och komponentstacken för varje verktyg (projektfilversion 84). Dina egna komponenter finns i användarens komponentbibliotek, `components.camcomponents`, bredvid de inbyggda verktygshållarna och startverktygen. **Save to My library** lägger till en komponent i det. En ändring i biblioteket förs in i ett projekt först när du väljer **Sync from library**, vilket är ett enda ångra-steg. När ett projekt öppnas tillämpas aldrig en ändring i biblioteket av sig själv.

Komponentbiblioteket sparar också en komponents fräsverktygsdata för fräsning och ett skärs kördata, som valfria poster. **Sync from library** kopierar de värden som bibliotekets post anger till dokumentet, genom samma komponentredigering och i ett enda ångra-steg tillsammans med de verktyg som beror på den. En äldre post i biblioteket som utelämnar ett fält behåller dokumentets värde. Biblioteket avvisar fortfarande en svarvkropp och en gallernätspost.

**My library** visar "My library is empty" (Mitt bibliotek är tomt) och anger sökvägen där den första sparningen skapar filen, tills filen finns. **Change location…** på den raden öppnar en mappväljare och flyttar **My library** till en mapp som du väljer; **Default location** går tillbaka. Valet behålls efter en omstart. CamCraft kontrollerar den nya mappen först: en relativ sökväg, en mapp som saknas eller en biblioteksfil där som inte går att läsa avvisas med "My library location not changed: ..." (platsen för mitt bibliotek ändrades inte) och den gamla platsen finns kvar. En ny mapp utan biblioteksfil får en kopia av dina egna poster; den gamla filen rörs inte.

**Body from file…** i komponentredigeraren anger en komponents kropp från en STEP-, STL- eller OBJ-fil, som ett enda ångringssteg där varje verktyg som byggts av komponenten härleds på nytt. Välj hur kroppen ska bedömas: Spindle (spindel) eller Lathe (svarv). En STEP-fil har med sig sina egna ISO 13399-koordinatsystem; för en STL- eller OBJ-fil tar gruppen **Mesh body** (gallernätskropp) emot ett namn, ett origo, en Z-axel och en X-axel för varje koordinatsystem (**Add frame**, **Remove frame**). Gruppen visar det sparade filnamnet och koordinatsystemen som skrivskyddad text. Ett avslag visas på redigerarens felrad med prefixet "mesh body not set:" (gallernätskroppen har inte angetts). Om kroppen redigeras för hand tas uppgiften om filen bort. I webbläsarversionen är knappen inaktiverad, precis som **Attach piece…**.

Agenter använder samma kommandon via `list_tool_components` och de andra verktygen i [MCP](@/guide/automate/mcp.md).

## Recept för plasmabrännare

En plasmabrännare kan ha recept med skärdata för ett material och en exakt plattjocklek. Ett recept lagrar skärmatning, skåra och valfria data för håltagning och höjd. Projekt, verktygsbibliotek och verktygsdefinitioner i MCP bevarar dessa rader. Verktygssidan bevarar dem, men visar dem ännu inte som vanliga materialrader och har ännu ingen receptredigerare.

Det lagrade receptet ändrar ännu inte operationen eller det postade programmet. Se [Lagrade brännarrecept](@/guide/operations/operations-plasma.md#stored-torch-recipes) för fälten, valideringen och de nuvarande begränsningarna.

## Import och export

**Export library…** skriver alla dokumentets verktyg till en `.camtools`-fil, en `.csv`-verktygstabell för Tormach PathPilot eller ett `.TCM`-bibliotek för Hurco WinMax (väljs med filtret eller filändelsen när du sparar). Om det valda filnamnet saknar filändelse lägger CamCraft till `.camtools`. Det egna formatet är JSON med `format: "camcraft-tools"`, en `version`, `units: "mm"` och en `tools`-array med `{name, definition}`-poster. Exporten väljer den version som de lagrade verktygsdata kräver; ett bibliotek med referenser till verktygshållare kräver minst version 4. Ett bibliotek med ett vänsterskärande verktyg kräver version 7. Version 8 innehåller verktygskomponenter och verktygsstaplar. Importen lägger till verktygskomponenterna i samma ångringssteg och återanvänder en komponent med samma innehåll. Den avvisar en annan komponent med samma id. Längder i `.camtools` förblir i millimeter även när visningen använder tum. Kontrollsystemets verktygsnummer hör till dokumentet och lagras inte i `.camtools`-definitioner.

**Import library…** tar emot `.camtools`- eller `.json`-filer i detta egna format, `.csv`-verktygstabeller för fräs från Tormach PathPilot och `.TCM`-verktygsbibliotek från Hurco WinMax. Det tar även emot en fristående JSON-array med `{name, definition}`-poster, till exempel verktygen som MCP `get_job` listar. Enbart filändelsen `.json` gör inte en leverantörs bibliotek kompatibelt. Biblioteksformaten från Fusion och HSMWorks stöds inte.

Välj importläge innan du öppnar filen:

| Läge | Effekt |
| --- | --- |
| **Add (rename duplicates)** | Behåll befintliga verktyg. Hoppa över ett identiskt verktyg. Byt namn på ett avvikande verktyg med ett upptaget namn till `Name (2)`, därefter till nästa lediga suffix. |
| **Update same-named** | Uppdatera verktyg med matchande namn på plats. Behåll deras nummer i kontrollsystemet och referenserna från operationer. Lägg till nya namn. |
| **Replace library** | Uppdatera matchande namn och lägg till nya namn. Ta bort dokumentverktyg som saknas i filen, om inte en operation använder dem. |

**Import tool holders** (i **Settings > Tools and import**; menyn **Import…** har en länk dit) styr om importerade kroppar följer med verktygen. Alternativet är markerat som standard och sparas som en användarinställning. I läget Add läggs verktygsposter utan kropp till om du avmarkerar det. I läget Update eller Replace behålls dokumentets befintliga verktygshållare om du avmarkerar det; en fil utan kropp behåller också den verktygshållaren. Den behållna verktygshållaren måste passa det inkommande verktyget. Om importen ändrar en kropp kan operationer bli inaktuella.

Samma avsnitt i skrivbordsappen har raden **cadmpeg program**: den fullständiga sökvägen till cadmpeg-konverteraren för CAD-filer i CAD-programmens egna format. Lämna den tom för att söka i PATH. En sökväg måste vara absolut; en sökväg som avvisas namnges på statusraden och ändrar ingenting. Inget sådant CAD-format konverteras via den ännu.

Hela filen och den planerade importen kontrolleras innan någon ändring görs. En import är ett enda ångringssteg. Resultatet anger vilka verktyg som lades till, bytte namn, hoppades över, uppdaterades, ersattes eller togs bort, och vilka verktygshållare som kom med. Se [CLI](@/guide/automate/cli.md) och [MCP](@/guide/automate/mcp.md) för utbyte utan grafiskt gränssnitt.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Maskinens verktygstabeller (Tormach PathPilot och Hurco WinMax)

CamCraft importerar och exporterar kontrollsystemets verktygstabeller så att verktygsnumren och diametrarna i ditt jobb stämmer med din maskin eller simulator utan att du behöver skriva in varje rad på nytt.

### Tormach PathPilot (.csv)

**Hämta verktyg från PathPilot till CamCraft:**

1. Öppna fliken **Offsets** i PathPilot-kontrollsystemet (eller PathPilot Hub) och välj **Export**.
2. Skriv ett filnamn och spara `.csv`-filen. På en maskin kopierar du filen till en USB-enhet från fliken **File**.
3. Anpassa dokumentets enheter (**mm** eller **Inches**) i CamCraft till enheterna i din PathPilot-maskin (eller skicka med `"units"` i MCP- eller skriptanrop).
4. Öppna **Tool library**, välj ett importläge (använd **Replace library** om du ersätter en befintlig verktygsuppsättning som delar `T`-nummer) och välj **Import library…** för att välja `.csv`-filen.

CamCraft läser varje ifylld rads verktygsnummer (1–1000), diameter, beskrivning och valfria märkningar (`R:` hörnradie, `loc:` skärlängd, `<n>FL` antal skär, material och Tormach-numret `[part]`). Det behåller PathPilots `Description` som verktygsnamn och hoppar över tomma verktygsplatser. PathPilots värden för `Z offset` är platshållare för maskinen och behandlas inte som verktygets utstick; negativa värden för `Max RPM` (till exempel `-2.0` på en sond) är markörer, inte spindelvarvtal. Komplettera saknade fält, till exempel antal skär, skärlängd, spindelvarvtal/matningar och verktygshållarens geometri, i CamCraft innan du genererar verktygsbanor.

**Skicka CamCraft-verktyg till PathPilot Hub eller maskinen:**

1. Ge varje verktyg det nummer i kontrollsystemet som du vill posta (`1`–`1000`). Vid postning skriver CamCraft dessa verktygsnummer för kontrollsystemet som `T<n>` (och längdoffset `H<n>`).
2. Välj **Export library…** i **Tool library** och spara med filändelsen `.csv` (med de dokumentenheter som stämmer med din PathPilot-maskin eller Hub-profil). CamCraft skriver den obligatoriska rubrikraden `Mill Tool Table` och kolumnerna `Tool number,Description,Z offset,Diameter,...` med nollställda offsetvärden.
3. Öppna fliken **Offsets** i PathPilot eller PathPilot Hub, välj **Import** och markera den exporterade `.csv`-filen så att simulatorn eller maskinen har samma verktygsnummer och diametrar som ditt postade `.nc`-program. Toucha av verktygen eller mata in deras Z-offset i kontrollsystemet innan du börjar skära.

### Hurco WinMax (.TCM)

**Import library…** läser även XML-baserade `.TCM`-verktygsbibliotek från Hurco WinMax och bevarar verktygsnummer, namn, diametrar, antal skär, skär- och verktygslängder, vinklar, spetsradier, gängstigningar, tillverkarnamn och `AbsoluteGaugeLength` (som verktygshållarens mätlängd). Hurcos `ToolType`-koder mappas strikt till CamCrafts verktygstyper; en WinMax-verktygstyp som CamCraft saknar motsvarande typ för (till exempel kilspårs-, laxstjärts-, hörnrundnings- eller bakplaningsfräsar) avvisas, och meddelandet anger dess namn, i stället för att typen gissas.

**Export library…** med filändelsen `.TCM` skriver UTF-8-XML med BOM och CRLF-radslut som endast innehåller de fält för verktygsgeometri som CamCraft äger. Kontrollsystemets tillståndsdata (`UsedTime`, `Flags`, `GeometryFlags` och sondens offsetindex) utelämnas, så att en import till WinMax inte återställer verktygens livslängd eller sonddata. Att ett kontrollsystem med WinMax 9.01 godtar exporterade, ofullständiga `.TCM`-filer måste fortfarande verifieras på maskinen.

Vad filen anger som `AbsoluteGaugeLength` beror på vilken verktygshållare verktyget har:

| Hållare | `AbsoluteGaugeLength` |
| --- | --- |
| Ingen kropp för verktygshållaren | Verktygshållarens längd, så som den har angetts för verktyget |
| Verktygshållare från biblioteket (vald, eller maskinens standard) | Bibliotekets mätlängd |
| Kropp för stålhållare till svarv (en borrstång) | Verktygshållarens längd, så som den har angetts för verktyget |
| Ritad profil för verktygshållare, importerad kropp för verktygshållare, komponentstapel | Ingen fil: exporten avvisar verktyget |

En ritad eller importerad verktygshållare, eller en komponentstapel, anger ingen mätlängd, och det är inte känt vad ett WinMax-styrsystem gör med ett verktyg som saknar elementet. Exporten avvisar ett sådant verktyg, anger det vid namn och skriver ingen fil. Exportera det till `.camtools`, som behåller hållaren hel.

Exporten avvisar även ett verktyg vars hållardiameter filen inte kan lagra: importen ger ett verktyg med mätlängd en verktygshållare med dubbla skaftdiametern, dock minst 20 mm. En bredare verktygshållare, till exempel en från biblioteket, avvisas, och meddelandet anger dess namn; använd `.camtools` för att behålla den.

## Numrering av verktyg

**Tool number** anger verktygets nummer i maskinens kontrollsystem. Noll betyder verktygets position i dokumentets verktygslista, räknat från ett. Ett uttryckligt nummer måste ligga mellan 1 och 99999. En maskin kan ange en lägre gräns för kontrollsystemet (`tooling.max_tool_number`, se [Maskiner](@/guide/check-and-post/machines.md)); varje postprocessor avvisar ett verktygsnummer över den gränsen. Verktygsnumret ger det postade `T`-ordet och numret för längdoffset där postprocessorn använder ett sådant. Verktyg som importeras från en `.csv`-tabell från PathPilot eller en `.TCM`-tabell från Hurco behåller filens nummer för kontrollsystemet (`T<n>`), och importen är ett enda ångringsbart steg.

Två olika verktyg kan inte använda samma uttryckliga nummer. En senare kontroll vid postningen upptäcker även en krock mellan ett uttryckligt nummer och ett automatiskt nummer efter listpositionen. Kontrollen gäller de verktyg som används på varje maskin, även verktyg som används av olika uppställningar på den maskinen. Tilldela unika nummer som stämmer med den verkliga maskinens verktygstabell innan du postar.

## Vanliga avslag

| Meddelande eller villkor | Åtgärd |
| --- | --- |
| `the document has no tools to export` | Lägg till ett verktyg innan du exporterar. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, version som inte stöds eller enheter som inte stöds | Använd en giltig `.camtools`-fil, `.csv`-fil från PathPilot eller `.TCM`-fil från Hurco. Behåll rad 1 från PathPilot oförändrad. |
| Ett verktyg förekommer två gånger, saknar namn eller har ogiltiga mått | Rätta den namngivna posten. Storlekarna måste vara ändliga och giltiga för verktygstypen. |
| Hurco-verktygstypen har inget motsvarande verktygsslag i CamCraft | Ta bort eller konvertera den namngivna Hurco-verktygstypen som inte stöds (till exempel kilspårsfräs, laxstjärtsfräs eller bakplanförsänkare). |
| `tool number T<n> is already '<other>'s` | Använd läget **Replace library** eller numrera först om det verktyg i dokumentet som orsakar konflikten. |
| `nothing to import` | Alla importerade verktyg stämmer redan med dokumentet. Ingen ändring behövs. |
| `replace would remove tool` | Behåll det verktyget i biblioteket eller tilldela den namngivna operationen ett annat verktyg. |
| En behållen eller importerad kropp passar inte | Rätta verktygets och kroppens mått eller placering. Importen tillämpar ingenting. |
| Ett kopplingsvillkor saknas eller är tvetydigt | Ange de referensramar som krävs och välj de namngivna koordinatsystemen för målet och delen. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Använd Haas-postprocessorn, som skriver en vänstergängtapp som G74. Använd en högergängtapp med alla andra postprocessorer, eller gör gängan på annat sätt. |
| `would both post as T` | Ge de två namngivna verktygen olika nummer i kontrollsystemet. |

Dessa kontroller ersätter inte uppmätning, en korrekt verktygstabell i maskinen eller [provkörning av programmet](@/guide/fundamentals/proving-out.md).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
