+++
title = "Uppställningar"
description = "Detaljämne, arbetsoffset, maskiner, postprocessorer och fixturer för varje uppställning."
weight = 1
aliases = ["guide/setups/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

En uppställning innehåller detaljämnet, arbetsoffseten, maskinen, postprocessorn, fixturerna och verktygen för en inspänning. **Create first setup** (Setup > Setups) gör dokumentets detaljämne och arbetsoffset till en uttrycklig uppställning. **New setup** lägger till ytterligare en. En tom uppställning utan ärvd maskin använder den maskin i maskinbiblioteket som valts med **Set as default**. Misslyckade och undertryckta operationer räknas. **Issues** förklarar överhoppade eller avvisade standardvärden så länge uppställningen finns i det öppna projektet och saknar maskin.

## Uppställningen i modellträdet

Varje uppställning visas i modellträdet. Klicka på uppställningens egen rad {{ <icon name="tree-setup" /> }} för att öppna dess sida **Settings**: om den är den aktiva uppställningen, var dess detaljämne kommer från, hur detaljen är uppriktad och den beteckning för arbetsstyckskoordinatsystemet (WCS) som postprocessorn skriver. Under den finns uppställningens rader:

- {{ <icon name="tree-wcs" /> }} **WCS:** uppställningens arbetsoffset.
- {{ <icon name="tree-stock" /> }} **Stock:** uppställningens detaljämne.
- {{ <icon name="tree-op-group" /> }} **Operations:** uppställningens operationer.
- {{ <icon name="tree-machine" /> }} **Machine:** uppställningens maskin. Den kan följa dokumentets maskin eller ha en egen. **Load machine (.mch)** läser in en maskinfil. I webbläsaren finns en maskin- eller postfil som du läser in kvar under sessionen och markeras med **(this session)** i listorna. Om du läser in en fil vars maskinnamn redan är upptaget, men med annan text, avvisas den och originalet är fortfarande tillgängligt. En enskild maskin- eller postfil över 32 MiB avvisas innan webbläsaren läser den. På en maskin som vrider arbetsstycket på ett rundmatningsbord anger denna sida även läget för origo i uppställningens arbetsstyckskoordinatsystem (WCS) räknat från rundmatningsbordets vridpunkt, vilket postprocessorn behöver: se [Sväng vid indexering](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** den postprocessor som uppställningen skriver med: en inbyggd postprocessor, eller **Load post (.cps)** för ett eget skript.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** skruvstycken, spännjärn och andra fastspänningsdon, importerade eller placerade från fixturbiblioteket. Se [Fastspänningsdon och fixturer](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** de verktyg som den här uppställningens operationer använder, i den ordning de växlas.

![CamCraft-översikt över en uppställning med modellträd, detalj, detaljämnets kontur, arbetsoffset och genererade 2D-verktygsbanor](../../../images/guide/setup-overview.png)

## Grupper i modellträdet

Modeller kan ordnas i bestående **modellgrupper** i modellträdet. En grupp har en fast nyckel (`ModelGroup1`, `ModelGroup2`, ...) som aldrig ändras och en visningsetikett som du kan byta namn på. En modell tillhör högst en grupp, och en grupp innehåller ingen geometri: den är aldrig källa till en operation, och den ändrar inte detaljämne, simulering eller postad utdata.

Högerklicka på en modell och välj under **Group** alternativet **Add to group…** (det erbjuder **New model group…** och de befintliga grupperna), **Move to group…** eller **Remove from group**. Högerklicka på en grupprad för **Rename**, **Add models…**, **Hide group** eller **Show group** samt **Delete group (keep models)**. En grupprad öppnar sidan Model Group; den markerar gruppen och inte dess medlemmar. En expanderingsknapp på raden visar eller döljer medlemmarna. **Hide group** döljer medlemmarna i vyn utöver varje modells eget ögonreglage, så en modell som du hade dolt förblir dold när gruppen visas igen. Om du tar bort en grupp behålls dess modeller, och om du ångrar borttagningen av en modell läggs den tillbaka på sin plats i gruppen.

Grupper sparas i projektfilen, och en fil utan grupper är oförändrad. MCP-verktygen `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` och `remove_model_from_group` gör samma sak som modellträdet, vart och ett som ett enda ångringssteg. Grupptransformationer, kopior, mönster och kapslade grupper ingår inte i den här utgåvan.

<a id="place-a-dxf-profile"></a>

## Placera en DXF-profil

En DXF-ritning är en profil på detaljämnet i en uppställning, inte en solid modell. Skapa detaljämnet först. Öppna **DXF profiles** på sidan **Stock** och välj **Add DXF profile…**. I skrivbordsappen kan du även släppa en `.dxf`-fil på fönstret för att importera den till den aktiva uppställningens detaljämne. En släppt fil utan detaljämne avvisas: "make a stock first (Setup > Stock)" (skapa först ett detaljämne). Att släppa filer i webbläsaren avvisas; använd skrivbordsappen för detta arbetsflöde.

Automationskommandona `import_dxf` (MCP) och `cam.importDxf(path, { setup, units, join_tol, name })` (skript) placerar den på detaljämnets ovansida vid detaljämnets origo. För block- och cylinderformade detaljämnen är detta origo mittpunkten i XY. Ett detaljämne som flyttas eller får ändrad storlek tar med sig sin profil.

Varje profilrad har **Profile X**, **Profile Y** och **Profile angle (deg)**. Välj **Place profile** för att tillämpa placeringen, **Hide profile** eller **Show profile** för att ändra synligheten eller **Delete profile** för att ta bort den. Till exempel placerar X 10 mm, Y 5 mm och vinkeln 90 ritningen 10 mm i sidled och 5 mm längs detaljämnets yta, vriden ett kvarts varv. Motsvarigheten i automation är `move_dxf_profile`. Profilen ligger kvar på den ytan; den har ingen oberoende förflyttning i Z. Import, placering och borttagning kan ångras; att dölja är bara ett visningsläge.

En ritning utan enheter väntar vid **DXF units** och visar sin bredd och höjd enligt båda tolkningarna. Välj **Millimeters** eller **Inches** utifrån de enheter som ritningen är avsedd för. **Cancel** placerar ingenting; CamCraft gissar aldrig enheterna. Automation avvisar importen tills enheterna har angetts. Läs importsammanfattningen för att se vilka DXF-objekt som hoppades över.

Två fel i ritningen gör inte längre att hela konturen går förlorad. En upprepad brytpunkt i en polylinje (ett segment med längden noll) hoppas över och räknas i importsammanfattningen som "zero-length polyline segment" (polylinjesegment med längden noll), medan den tidigare gjorde att ritningen avvisades. En linje eller båge vars ändar ligger inom sammanfogningstoleransen avvisas för sig, och meddelandet anger den vid namn. Dess grannar sammanfogas bara där deras egna ändar ligger inom toleransen, så resten av en sluten kontur behåller sin slinga och ett större glapp förblir öppet.

**Redigera kedjorna i en profil.** Varje DXF- eller SVG-profilrad på sidan Stock har två åtgärder, samma ångringsbara kommandon som MCP-verktygen. Markera kedjor, skriv in ett mållager och välj **Move chains to layer**: ett nytt lagernamn skapar lagret. **Split into parts** delar upp profilen i en profil för varje detalj. En avvisning ("DXF profile chains not moved: ..." eller "DXF profile not split: ...") visas på sidan och ändrar ingenting: till exempel vid tomt lagernamn, ingen markerad kedja eller en profil med bara en detalj.

DXF-importen expanderar block. Varje INSERT placerar linjerna, bågarna, cirklarna, splinekurvorna och ellipserna i sitt block. Placeringen kan flytta, vrida, skala och spegla blocket och kan upprepa det i rader och kolumner. Kapslade block läses in till 8 nivåer. Olika skalfaktorer, samt splinekurvor och ellipser i varje placerad storlek, blir tangerande bågar inom 1 µm. Ett block som innehåller sig självt, ett saknat block och för många kopior avvisas, och meddelandet anger dem vid namn. En skadad fil som döljer en MPOLYGON-post eller en post för en 3D-yta i en sektion utan geometri avvisas; den läses inte in utan den posten.

**Operationer som stöds:** 2D-kontur, 2D-fas, Trace och gravering kan generera från en hel profil eller från valda kedjor eller lager. Fasning kräver slutna kedjor. 2D-fickfräsning, 2D Adaptive och 2D-offset kräver valda slutna kedjor eller lager och avvisar en hel profil som källa. Spår och spår med trochoidfräsförfarande kräver en vald kedja; trådkontur kräver en vald sluten kedja. Varje typ behåller sina egna kontroller av verktyg, detaljämne och geometri. Andra typer avvisar generering från en profil, och meddelandet anger typen vid namn. Se [DXF-profiler](@/guide/operations/operations-2d.md#dxf-profiles) för övriga begränsningar vid fräsning. En 3D-operation kräver en solid modell. Höjderna för modellens ovansida och undersida har inget värde för en profil; använd referenser till detaljämnet eller fasta referenser.

**Inkompatibel filändring:** profiler kräver projektformat version 71 eller senare. Ett bygge som bara läser version 70 eller tidigare avvisar en nyare fil i stället för att öppna uppställningen utan dess profiler. Behåll en äldre kopia om du behöver gå tillbaka till ett äldre bygge.

## Inskriven text som konturformer

Konturtext skapar slutna bokstavsformer i ett **TrueType**-typsnitt. Den skiljer sig från de enkellinjestreck som används för gravering av text. En bokstavs inre slinga, till exempel hålet i O, förblir ett hål. Formerna lagras i projektet som en profil på ovansidan av uppställningens detaljämne; typsnittet behövs inte för att öppna den profilen igen.

Det finns ännu ingen dialogruta för konturtypsnitt och ingen typsnittsväljare i skrivbordsappen. Skapa först detaljämnet och använd sedan en [MCP-agent](@/guide/automate/mcp.md) som är ansluten till appen för att anropa `insert_outline_text`. Verktygsargumenten nedan placerar till exempel baslinjens vänstra ände 10 mm i sidled och 5 mm i längsled på detaljämnets ovansida, räknat från dess origo. Byt ut sökvägen till typsnittet mot en fil på datorn som kör CamCraft:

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

`height` är typsnittets versalhöjd i mm, från 0.5 till 1000. `angle` vrider baslinjen moturs i grader, sett ovanifrån. `letter_spacing` lägger till ett mellanrum i mm mellan bokstäverna. Använd en `.ttf`-fil eller en `.otf`-fil med TrueType-konturer. CFF-konturer, typsnittssamlingar, saknade tecken, konturer som korsar eller vidrör varandra och tom text nekas med ett meddelande som namnger problemet. Uppställningen måste ha ett detaljämne.

Resultatet visas tillsammans med övriga **DXF profiles** på sidan Stock. Använd **Profile X**, **Profile Y**, **Profile angle (deg)** och **Place profile** för att flytta det enligt beskrivningen ovan. Infogningen är ett enda ångringssteg. När projektet sparas behålls de slutna formerna. De profiloperationer som stöds och deras begränsningar ovan gäller även för konturtext, inklusive regeln för överlapp mellan samplade områden för 2D Chamfer. Till exempel kan 2D Contour följa en bokstavskontur, eller så kan 2D Chamfer fasa dess slutna kant; ingen av operationerna behandlar konturen som en solid detalj eller ger tillåtelse att skära i en detalj som ska behållas. En 2D Pocket, Adaptive eller Offset rensar bokstävernas valda slutna kedjor. En bokstavs inre slinga (till exempel i "O") är en ö endast när den också är vald.

## Inskriven text för gravering

Skriv in texten på sidan för graveringsoperationen Engrave: se [Engrave: Inskriven text](../../operations/operations-2d/#typed-text). På sidan **Stock**, i gruppen för profiler, öppnar **Add text…** samma formulär. **Insert text** skapar en profil som kan ångras; välj den som **Source** för en Engrave-operation. Reglaget är inaktiverat så länge uppställningen saknar detaljämne, och en nekad text ligger kvar i formuläret så att du kan rätta den. Om ett annat projekt öppnas eller påbörjas rensas textutkastet.

## Länkade modeller

När en modell importeras från en fil i skrivbordsappen registreras en länk till källfilen. När filen ändras importerar CamCraft den på nytt med det vanliga importkommandot. Modellens identitet behålls då, och beroende verktygsbanor blir inaktuella. Generera om och verifiera jobbet efter en ändring i källan. Som standard genereras eller postas ingenting automatiskt. Importen är ett enda ångringssteg. Ångra behåller den gamla modellen tills filen ändras igen. Om filen saknas eller inte kan läsas behålls modellen, och problemet rapporteras på statusraden.

Om du vill att verktygsbanorna ska följa med utan ett klick slår du på **Regenerate toolpaths when a linked model changes** på sidan **Tools and import** i **Settings**. Inställningen är avstängd som standard. När den är på väntar CamCraft tills filen har varit oförändrad i ungefär en sekund, importerar den på nytt och genererar sedan om de operationer som ändringen gjorde Stale, på samma sätt som **Regenerate all stale**. En operation som var Stale före ändringen lämnas åt dig. En operation som inte kan genereras om behåller sin gamla verktygsbana, förblir Stale och namnges på statusraden. Ingenting postas eller sparas. Omgenereringen är ett eget ångringssteg efter importen. Om filen ändras medan en omgenerering pågår låter CamCraft den bli klar och importerar sedan filen och genererar om igen.

En modell från en SolidCraft-fil av typen `.sc` behåller sina val vid en sådan återimport där det går. Ett val av en yta eller ett ytområde följer ytan med samma SolidCraft-namn, och ett val av en kantkedja följer kedjan som löper mellan samma namngivna ytor på vardera sidan. Ett val följer med endast när namnen inte lämnar något tvivel. Ett val som inte kan följa med ligger kvar som det var, återimportrapporten namnger det (en kant till exempel som `edge 'F2:bottom | F2:side:a'`), operationen visas som att den behöver granskas, och genereringen nekas fortfarande med ett meddelande som namnger det förlorade valet.

**Save As** till en annan mapp gör att varje relativ länk fortfarande pekar på samma fil. Före sparandet skriver CamCraft om varje relativ länk så att den är relativ till den nya mappen (`parts/x.stl` som sparas från `old/` till `new/` blir `../old/parts/x.stl`), som ett enda ångringssteg som läggs in i historiken först när sparandet lyckas. Om sparandet misslyckas återställs länkarna. Absoluta länkar och sparande i samma mapp ändras inte, och det gör inte heller det första sparandet av ett projekt som aldrig har sparats. En länk som inte kan skrivas som relativ (en fil på en annan enhet, eller en mapp som inte kan läsas) blir den absoluta sökvägen. Fönstret, skriptet `cam.save` och MCP-kommandot `save_project` gör alla detta, och statusraden anger hur många länkar som skrevs om.

Om du vill stoppa uppdateringarna högerklickar du på modellen i bläddraren i CamCraft och väljer **Unlink from** följt av filnamnet. Ångra återställer länken. MCP-kommandot `set_model_link` kan länka till en annan sökväg eller ta bort länken. En källfil som har flyttats behöver en ny länk; det finns ännu inget reglage Link to file i fönstret. Se [öppna en fil från kommandoraden](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Arbetsoffset

Varje uppställning har ett eget {{ <icon name="tree-wcs" /> }} arbetsstyckskoordinatsystem. G54 till G59 är bara den beteckning som postprocessorn skriver för det. Höjder som mäts från arbetsoffseten läser uppställningens offset.

På sidan för koordinatsystemet (WCS) godtar **Pick markers in viewport** boxmarkörerna, detaljens hörn och mittpunkterna för runda kanter. En boxmarkör har företräde när punkter överlappar. Ett klick på ett hörn på detaljen placerar origo där; en rund kant ger sin mittpunkt.

I en uppställning för fräsning inaktiverar sidan för koordinatsystemet (WCS) **Tilt about X (roll)**, **Tilt about Y (pitch)** och knapparna **Turn X+**, **Turn X-**, **Turn Y+** och **Turn Y-**, eftersom fräsning skär längs maskinens Z-axel och genereringen nekar en arbetsoffset som lutar bort från Z. Ett tips hänvisar till **Part alignment** på sidan Setup, som vrider detaljen i stället. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** och **Level** förblir aktiva. Ett inskrivet värde börjar gälla när du lämnar dess fält, som ett enda ångra-steg. I en svarv förblir lutningsfälten och alla sex vridknapparna aktiva. Om en befintlig arbetsoffset för fräsning redan lutar varnar sidan för att genereringen kommer att neka den: klicka på **Level** och vrid sedan detaljen med Part alignment.

Med uppställningens reglage för uppriktning kan en detalj riktas upp utifrån ytor, axlar, tre punkter eller en cylindervägg. För en cylinder väljer du **Pick wall**, markerar dess krökta vägg, väljer målaxel och eventuellt vinkel eller vändning och väljer sedan **Apply cylinder**. **Place origin** kan använda en box för detaljämnet, en box för modellen eller ett valt hörn och behåller samtidigt koordinatsystemets (WCS) rotation. Dessa ändringar kan ångras. MCP erbjuder samma kommandon för cylinder och origo.

När en axel i arbetsoffseten är vänd visar sidan för koordinatsystemet (WCS) postprocessorns nekande för den vändningen, om postprocessorn nekar den. Sidan anger att programmet är spegelvänt endast när postprocessorn tillåter vändningen. Utan någon vänd axel visar sidan inget meddelande om vändning.

Face, Contour, Pocket och 2D Adaptive kan generera valda geometrielement i en uppriktad uppställning för fräsning. **3D Pocket**, **3D Adaptive** och **3D Finish** fungerar också där, inklusive områdesreglage och valda begränsningskurvor i uppställningens koordinatram. Extra områdesreglage för 2D-typerna, lutning i kombination med val och overifierade operationstyper nekas fortfarande med meddelanden som namnger dem. Håll varje val till den uppställning det är avsett för; om uppriktningen ändras blir berörda verktygsbanor inaktuella.

<a id="carrying-stock-to-the-next-setup"></a>

## Föra över detaljämnet till nästa uppställning

**New setup** med **Carry stock and WCS over** ikryssad startar den nya uppställningen från en kopia av den aktiva uppställningens detaljämne och arbetsoffsetens placering; placera om kopian så att den beskriver hur detaljen spänns fast på nytt.

Kopian görs en enda gång. Om den första uppställningens detaljämne senare görs större och den nya uppställningen fortfarande använder sin egen, oredigerade kopia, stoppas postningen: meddelandet namnger båda uppställningarna och hur långt det större detaljämnet sticker ut utanför kopian. Ställ in den nya uppställningens detaljämne igen, eller låt den ta det som uppställningen före lämnar efter sig. En kopia av en kopia jämförs med det första detaljämne den kom från. Ett detaljämne som du själv ställer in jämförs inte.

På sidan Settings för en uppställning efter den första kan källan för detaljämnet i stället vara det som uppställningen före lämnar efter sig. Verifiering, restbearbetning och fixturkontroller i den uppställningen ser då det material som den tidigare uppställningen lämnade, inte det obearbetade detaljämnet. CamCraft nekar det valet, med ett meddelande som namnger det, när programmet inte kan verifiera överföringen, till exempel mellan uppställningar på olika maskiner.

En sidouppställning kan föra över det tidigare detaljämnet genom valfri vridning kring X, Y eller Z, inte bara ett kvartsvarv (90 grader): en vagglutning på 30 grader och en sned vridning förs också över. Det som fortfarande avvisas, och anges vid namn, är en överföring mellan uppställningar på olika maskiner, en vridning som speglar detaljen, en överföring på en maskin som inte är en fräs, och en lutad vridning på ett detaljämne som höjdfältssimuleringen håller. Vid en överföring i sidled behåller kolumnsimuleringen ett försiktigt hölje: det kan behålla extra material, men tar aldrig bort material bara för att uppställningen vreds. Läs överföringsanmärkningen i verifieringsrapporten.

När skärhistoriken är för stor för att läsas exakt (kolumnerna gånger skären överstiger tio miljoner), som efter en grovbearbetning av hela modellen, förs en sidouppställning över som kolumnhöljet och avvisas inte. Höljet är aldrig mindre än kroppen och högst en cell större på en vriden yta, och skären efter vridningen förs in i kolumnerna. Nästa uppställning bedöms inte längre mot det obearbetade blocket, så dess kontroller av verktygshållare och skaft flaggar inte oskuret material som detaljen. Varje annan vägran från den exakta avläsningen, till exempel vid icke-ändlig geometri, avvisar fortfarande och anger orsaken vid namn.

Ett lådformat detaljämne som behåller sin skärhistorik behåller även de bearbetade väggarna och formrummen genom en vridning i en sidouppställning, kvartsvarv eller inte, inte bara kolumnhöjderna. Överföringen behåller geometrin för verktygets svepta volym och läser separata materialintervall längs de nya kolumnerna, och senare skär, beskärningar av detaljämnet och ytterligare vridningar behåller dem. Fixturkontrollerna använder dessa intervall, så en fixtur kan vidröra en färdigbearbetad vägg eller ligga i ett formrum utan en falsk kollision. Ett senare skär genom detaljen fångas fortfarande upp.

Utlåtandet behåller en urgröpning som skurits före vridningen, även om höljet döljer den i den nya vyn. Det tar hänsyn till de deklarerade faserna, avgradningarna och märkningarna i den uppställning som lämnas innan urgröpningar behålls, även när nästa uppställning utgår från ett nytt block. Ett skär som går djupare än den deklarerade färdigbearbetningen förblir en urgröpning; en senare uppställning kan inte radera den.

## Endast obearbetat detaljämne

Ett detaljämne som skapats från en modell kan vara ett gjutgods eller ett råämne som redan ligger under detaljen där det kommer in. Markera **The source model is raw stock only (not judged as the part)** på sidan Stock när källmodellen är det råämnet och den färdiga detaljen är en egen modell. Postprocessorns kontroll av urgröpning bedömer då inte källmodellen som detaljen. En operation som bearbetar källmodellen bedömer den på nytt. CamCraft anger vid namn när en markering inte längre stämmer med sin modell.

Med markeringen på stoppar ett detaljämne som redan vid sina ingående höjder ligger under detaljen fortfarande postningen, som en urgröpning. Om du vill godta det detaljämnet för sessionen kvitterar du de ärvda underskotten: postprocessorn jämför då det detaljämne den tar emot med det detaljämne programmet lämnar, på samma simuleringsrutnät, och rapporterar som en anmärkning antalet celler som ligger kvar på sina ingående höjder, det största djupet och dess läge. Ett nytt eller djupare underskott stoppar fortfarande postningen. Kvitteringen finns tillgänglig via MCP: `set_raw_stock_only` med `report_inherited_deficits`. Den gäller endast under sessionen; när projektet öppnas rensas den, men markeringen behålls.

Kvitteringen har en snäv omfattning. Den rapporterar de oförändrade underskotten endast för en upprätt uppställning i den kolumnbaserade motorn för detaljämnet. Den friar dem inte i följande fall:

- genomgången av detaljämnet omfattar mer än en uppställning;
- en planerad operation använder ett verktyg för motsläppning;
- programmet har en brännare: brännaren tar bort material som det kolumnbaserade detaljämnet aldrig ser;
- en mätsond körs i en annan uppställning.

Ett trådprogram läser aldrig anmärkningen. Simuleringen av detaljämnet avvisar i samtliga fall ett trådskär och anger trådlagarna, eftersom det är trådlagarna som verifierar det.

Ett program med enbart mätsonder eller brännare skär ingenting, så dess operationer bedömer inget detaljämne. Genomgången av detaljämnet bedömer det programmet, och postprocessorn avvisar det och anger det vid namn när genomgången inte kan föra dess detaljämne vidare mellan uppställningar.

Utanför den omfattningen gäller fortfarande den fullständiga kontrollen av urgröpning.

## Guidad uppställning: Ny uppställning

På sidan **Setups** (**Setup > Setups**) klickar du på **Guided setup…** för att öppna fönstret **Guidad uppställning: Ny uppställning**. Det går igenom fyra steg (eller två när **Set stock and WCS now** är av) och skapar och aktiverar den nya uppställningen i ett enda ångringssteg:

1. **Machine**: välj **Machine** och **Post processor** för den här uppställningen utan att ändra dokumentets maskin eller någon annan uppställning. Listan **Post processor** innehåller de postprocessorer som stöder den valda maskinen och börjar med maskinfilens egen postprocessor (när den är en inbyggd postprocessor som stöder maskinen och skiljer sig från dokumentets). Avmarkera **Set stock and WCS now** (på som standard) för att hoppa över sidorna Stock och Work origin: uppställningen använder då standardvärdena, och ett block eller origo som har skrivits in tidigare tillämpas inte.
2. **Stock**: markera **Replace stock with a block** (första uppställningen) eller **Define a block** (senare uppställning) för att placera ett axelparallellt block med **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** och **Bottom Z**.
3. **Work origin**: markera **Place the origin at XYZ** för att ange **Origin X**, **Origin Y** och **Origin Z** och samtidigt behålla den befintliga orienteringen (använd den vanliga redigeraren för val i vyporten eller ändringar av orienteringen).
4. **Review**: kontrollerar sammanfattningen av uppställningen före **Finish**. När du skapar den första uppställningen och det finns otilldelade operationer markerar du **I understand these changes affect unassigned operations** för att fortsätta.

Guidefönstret har en fast höjd på innehållsytan och statusfältet, så att **Back**, **Next**, **Finish** och **Cancel** ligger kvar på en rad. Varje skäl till att du inte kan fortsätta visas som ett enkelt tips, inte som ett fel, och **Next** och **Finish** är de primära knapparna. MCP-verktygets guide lämnar postprocessorn oinställd.

<a id="machines"></a>

## Maskiner

Arbetsyteknappen i gruppen Setup monterar en inbyggd maskin för fräsning, svarvning, svarvfräsning, plasmaskärning, trådgnistning, sänkgnistning eller laserskärning, och menyfliksområdet visar endast de operationer som den maskinen kan köra. Svarvfräsning är en svarv med drivna verktyg, inte svarvning i en fräs: se [Svarvfräsning](@/guide/check-and-post/machines.md#mill-turn). CamCraft levereras även med maskinfiler för flera Tormach-fräsar. Fönstret **Machines**, som öppnas från noden Machine för en uppställning i Browser, används för att välja och redigera maskinen. Dess sida **Library** bläddrar bland, validerar och redigerar maskinfiler av typen `.mch`. Se [Maskintyper](@/guide/check-and-post/machines.md) för vad varje typ tillåter.

Fönstret **Machines** har två sidor: **This setup** och **Library**. Det öppnas på **This setup**. Sidan Library har en sökruta och källknapparna **All**, **Shipped**, **My machines**, **In project** och **Favourites**. Tabellen under dem har en grupp för varje maskintyp: Fräs, Svarv, Svarvfräs, Plasma, Vattenskärning, Laser, Trådgnist och Sänkgnist. **My machines** listar de maskinfiler som du har lagt till. En maskinfil som du lägger till (ny, kopia, import) får en stjärna, och du kan ta bort den. **Favourites** listar de stjärnmärkta maskinerna; sidan öppnas på den när någon maskin har en stjärna, annars på **All**. Maskinen som uppställningen använder finns kvar i listan under varje knapp. En sökning eller en källknapp öppnar varje grupp som har en träff. Detaljkortet visar egenskaperna för den valda maskinen. **New...** i sidfoten listar typerna och startar en ny maskinfil av den typen. Sidfoten förblir synlig medan du rullar tabellen eller kortet.

Ett enkelklick markerar en maskin för granskning och ändrar inte uppställningen. Listan **Use for** högst upp på sidan anger den aktiva uppställningen, och på knappen i sidfoten står **Use for <setup>** med det namnet. Klicka på knappen, eller dubbelklicka på en giltig rad i tabellen vars maskin inte är monterad, för att tilldela den valda maskinen till den aktiva uppställningen i ett enda ångringssteg (Ctrl+Z eller Cmd+Z återställer den föregående maskinen). Fönstret kan visa en uppställning som inte är den aktiva. Då står det `<setup> is not the active setup` på sidan Library, och knappen och dubbelklicket skriver ändå till den aktiva uppställningens maskin. Om den valda maskinen redan är monterad är knappen avstängd, och `Cannot assign:` anger detta. En maskin som inte klarar valideringen visar `Cannot assign - fails validation`; dess avvisningar är rader i Issues.

Maskinlistan, listan över verktygshållare i fönstret för verktygsbiblioteket, materiallistorna på raderna för skärdata samt verktygsguidens listor över källverktyg och källverktygshållare har ett textfält överst i den öppna listan. Det du skriver filtrerar posterna (skiftlägesokänsligt, valfri del av namnet); piltangenterna flyttar markeringen, Enter väljer och Escape stänger listan och behåller det gamla värdet.

En maskinfil anger uppgifter som axlarnas rörelseområde, området för spindelvarvtal och stöd för stel gängning. CamCraft kontrollerar ett program mot de uppgifter som den monterade maskinen anger innan det postas. En maskinfil är ingen garanti för att en verklig maskin är säker att köra: kontrollera dess värden mot maskinens handbok.

## Uppställningar på olika maskiner

Uppställningar kan ligga på olika maskiner eller postprocessorer. Varje sådan grupp genereras på sin egen maskin, och Post skriver en NC-fil per maskin och postprocessor, var och en kontrollerad mot sin egen maskin.

<a id="setup-sheets"></a>

## Uppställningsblad

Sidan Setups listar varje uppställnings verktyg i växlingsordning, med skär- och snabbmatningslängder och den uppskattade tiden. **Export setup sheets…** skriver en textsida per uppställning. Postning skriver dem inte.

Varje genererad operation visar också sin egen beräknade tid: på sin rad i Browser ("est 2:06"), i statusfältet på sin sida i Properties och på sin rad under sitt verktyg i verktygslistan, med tiden för skärning och snabbmatning var för sig (skärtiden omfattar cyklernas fördröjningar). En operation som är inaktuell, misslyckad, blockerad eller aldrig genererad visar ingen tid ("stale" eller "-"), aldrig 0. Varje verktygsrad i verktygslistan är summan av dess operationer plus 20 s för varje laddning av verktyget, som visas på en egen rad "tool change" (verktygsbyte). Så länge en operation är inaktuell räknas dess gamla bana fortfarande med i verktygsraden, så operationsraderna summerar inte till verktygsraden förrän du genererar operationen igen. Via MCP ger `get_job` för varje aktuell operation `est_s`, `est_cut_s` och `est_rapid_s` i sekunder.

Under raden för en operation som har **Entry positions (pre-drilled)** påslaget säger bladet till operatören att först borra hålen för inkörningen. Med en aktuell verktygsbana som går ned i borrade hål listar det varje ingångspunkt: dess position, det lägsta Z-värdet för nedstickningen där, borrens diameter samt namn och verktyg för borroperationen. Om banan inte går ned i något borrat hål (till exempel om borren är för smal) säger bladet det och att operationens inkörning gäller. Om verktygsbanan inte är aktuell säger bladet att ingångspunkterna inte är kända: generera operationen. Positionerna är de platser där en rak nedåtgående matningsrörelse i operationen sammanfaller med en sådan i en tidigare borroperation i samma uppställning, inom 0.001 mm. En operation utan det reglaget skriver inte ut något.

Se [Enheter och koordinater](@/guide/reference/units-and-coordinates.md) för vilken enhet och nollpunkt varje tal använder.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
