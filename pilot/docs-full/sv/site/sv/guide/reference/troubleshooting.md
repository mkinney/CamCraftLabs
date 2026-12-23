+++
title = "Felsökning"
description = "Hitta meddelandet du ser, ta reda på vad det betyder och hur du åtgärdar det."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Den här sidan är ordnad efter vad du ser. Hitta meddelandet (eller dess början; delarna inom vinkelparenteser fylls i med din operation, ditt verktyg eller dina tal), läs vad det betyder och följ sedan åtgärden. För reglerna bakom avvisningarna, se [Tolka en avvisning](@/guide/reference/refusals.md).

## Appen öppnar inget fönster

### `no GPU adapter could render to this window`

**Betydelse.** CamCraft ritar med grafikkortet, och ingen av de grafikadaptrar som provades kunde visa bild i fönstret. Meddelandet fortsätter med en lista över vad som provades och vad som hoppades över.

**Orsaker.** En gammal eller saknad grafikdrivrutin; ett fjärrskrivbord eller en virtuell maskin utan GPU; en drivrutin som bara fungerar med en grafikbackend.

**Åtgärd.**
1. Uppdatera grafikdrivrutinen och starta appen igen.
2. Välj en backend: starta CamCraft med `--gpu-backend dx12`, `metal`, `vulkan` eller `gl`, eller sätt miljövariabeln `CAMCRAFT_GPU_BACKEND` till någon av dem. Flaggan har företräde framför variabeln.
3. Om ett av korten är fel, ange det du vill använda med `--gpu <part of its name>` (eller `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Betydelse.** Den backend du begärde är inte någon av de fyra. CamCraft avvisar den och anger den vid namn i stället för att i tysthet välja en annan.

**Åtgärd.** Rätta stavningen i `--gpu-backend` eller `CAMCRAFT_GPU_BACKEND`. En flagga utan värde (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) avvisas på samma sätt: ge den ett värde.

## Skrivbordet fryser eller startar om när CamCraft öppnas (Linux, två GPU:er)

**Betydelse.** Du har mer än ett grafikkort, och CamCraft ritade sitt fönster på ett separat grafikkort som inte har någon bildskärm ansluten, medan dina bildskärmar sitter på det andra kortet (ofta det som är inbyggt i processorn). Vissa Wayland-skrivbordsmiljöer klarar inte att hämta bilden från ett kort som inte driver någon bildskärm. Det har setts med KDE Plasma 6.8 och ett Intel Arc-kort på en stationär dator: skrivbordsmiljön loggar `Vulkan device lost` och kan krascha, vilket stänger alla öppna fönster. Andra program på samma kort gör likadant, till exempel `vkcube`, så orsaken är skrivbordsmiljön och grafikdrivrutinen, inte CamCraft.

Loggen (`camcraft.log`) anger vilket kort som användes. När det fanns ett andra kort innehåller den även en rad som börjar med `gpu: drawing on the discrete`.

**Åtgärd.** Välj det kort som dina bildskärmar är anslutna till:
1. Starta CamCraft med `--gpu <part of its name>`, till exempel `--gpu "UHD Graphics 630"`, eller sätt `CAMCRAFT_GPU` till samma text. Namnen står på loggens `gpu: seen`-rader.
2. Eller kör programmet via X11 i stället för Wayland, vilket behåller det separata grafikkortet: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU-beräkningarna faller tillbaka på CPU:n

Loggen kan rapportera `uncaptured GPU error` eller `GPU compute device lost`. Den delade beräkningsenheten förblir då avstängd under resten av processen. CamCraft sparar den första felorsaken, loggar den en gång och använder CPU-vägen för senare beräkningar av skärning i detaljämnet. Den försöker inte upprepade gånger återskapa den beräkningsenhet som slutat fungera.

Om du vill starta med GPU-beräkningarna avstängda, sätt `CAMCRAFT_GPU_COMPUTE=off` innan du startar CamCraft. Detta väljer inte den grafikadapter som ritar fönstret. Att beräkningarna faller tillbaka på CPU:n innebär inte återhämtning från alla fel i grafikdrivrutinen: om fönstret inte kan ritas, följ felsökningsstegen för fönstret ovan. Reservlösningen med CPU:n kringgår inte verifieringen och fastställer inte heller att maskinen är säker.

## Postning

Alla dessa visas i fönstret **Post refused**; ingenting skrevs till filen.

### `no operations to post`

**Betydelse.** Dokumentet har ingen operation att skriva.

**Åtgärd.** Lägg till en operation, generera den sedan och posta igen.

### `no operations to post: every operation is suppressed`

**Betydelse.** Det finns operationer, men alla är avstängda, så programmet skulle bli tomt.

**Åtgärd.** Upphäv undertryckningen av de operationer som ska vara med i programmet.

### `<operation>: no toolpath yet - generate it first`

**Betydelse.** Operationen har aldrig genererats, så det finns inget att posta.

**Åtgärd.** Markera operationen, klicka på **Generate** och posta sedan igen.

### `<operation>: inputs moved since generation - regenerate before posting`

**Betydelse.** Operationens verktygsbana är inaktuell. Modellen, detaljämnet, verktyget, arbetsoffsetet eller operationens egna inställningar har ändrats efter att den genererades. Operationens sida visar samma tillstånd som `Stale`, med orsaken.

**Åtgärd.** Markera operationen och klicka på **Generate**. För att hitta alla inaktuella operationer, leta efter `Stale` på operationssidorna. Ett verktyg med samma namn som läses in från en fil med ett verktygsbibliotek gör också de operationer som använder det inaktuella: generera om dem.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Betydelse.** Verktyget som operationen byggdes med har tagits bort, är inte längre ett verktyg eller kan inte skära den här typen av operation (meddelandet anger vad operationen behöver). Att generera om skulle inte hjälpa, så postningen blockeras med ett meddelande som anger namnet.

**Åtgärd.** Öppna operationen, välj ett lämpligt verktyg på dess flik Geometry (eller lägg till verktyget igen) och klicka på **Generate** igen.

### `<operation>: tool <n> is not in the library`

**Betydelse.** Operationens verktygsnummer finns inte i dokumentets verktygsbibliotek.

**Åtgärd.** Lägg till verktyget, eller välj ett annat för operationen, och generera sedan om.

### `post blocked - <operation>: <n> warning(s): ...`

**Betydelse.** Operationens egna kontroller hittade något osäkert i dess verktygsbana. De flaggade rörelserna är markerade i vyporten. Raderna nedan förklarar de vanliga varningarna.

**Åtgärd.** Läs varningarna, rätta den inställning eller geometri som var och en anger och generera om.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Betydelse.** Simuleringen av hela programmet visade att material har avverkats från detaljen, i ett antal rutnätsceller, med det största djupet och platsen.

**Orsaker.** Ett bearbetningstillägg som är för litet eller negativt; ett verktyg som är för stort för ett hörn; detaljämnet eller modellen felaktigt placerade i förhållande till varandra; en tidigare operations verktygsbana som skär in i den färdigbearbetade ytan.

**Åtgärd.**
1. Kör **Simulate** och **Deviate** för att se var.
2. Rätta operationen som skär där (kontrollera dess bearbetningstillägg, verktyg och djup) och generera om den.
3. Posta igen.

### `stock sim did not judge this program: ...`

**Betydelse.** Simuleringen av detaljämnet kunde inte kontrollera programmet, så CamCraft kan inte säga att det är säkert. När inte heller någon annan kontroll täcker operationerna avvisas postningen i stället för att godkännas utan bedömning.

**Åtgärd.** Läs orsaken efter kolonet. Vanliga orsaker är att detaljämne saknas (se avsnittet `no stock yet` nedan) eller att en operation saknar ett aktuellt resultat: ange detaljämnet, generera om de namngivna operationerna och posta igen.

### `<operation> carries no generator-time verify verdict`

**Betydelse.** Operationens verktygsbana genererades utan den säkerhetskontroll som körs vid genereringen, så ingenting har bedömt den.

**Åtgärd.** Generera om operationen.

## Operationer blir inaktuella efter en uppdatering

En ny version kan rätta ett fel i en generator för verktygsbanor. När en sådan rättning ändrar verktygsbanan visas varje cachelagrad verktygsbana som ett projekt sparade före rättningen som inaktuell en gång. Generera dessa operationer igen innan du postar. En gammal felaktig rörelse kan då aldrig postas obemärkt.

## Varningar från verifieringen (kollisioner)

Dessa visas på operationens sida och i vyporten, och de blockerar postningen.

### `shank/holder at move <n> collides with the uncut stock` (eller `... the part or an island`)

**Betydelse.** Verktygets skaft eller verktygshållare når in i material vid den rörelsen: verktyget är för kort för djupet, eller så är verktygshållaren för bred för utrymmet.

**Åtgärd.** Använd ett längre verktyg eller större utstick (**Tools**, verktygets hållare och längd), en smalare verktygshållare eller ett mindre nedsteg, och generera om.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Betydelse.** Verktygshållaren kommer närmare detaljen eller det oskurna materialet än dess säkerhetsavstånd.

**Åtgärd.** Samma som ovan: större utstick eller en mindre verktygshållare.

NC-simuleringen av ett externt program (ett program som CamCraft inte har genererat) läser också verktyget så som det är monterat: dess utstick, dess ritade hals och verktygshållarens kropp, bedömda mot detaljen, inte en enkel cylinder. En krage på verktygshållaren som slår i detaljen i ett sådant program rapporteras alltså som ett kroppsfynd i simuleringen och godkänns inte i tysthet.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Betydelse.** En snabbförflyttning skulle gå genom detaljämnet i stället för ovanför det. Rörelsen ligger under frigångsplanet, eller så ligger den i frigångsplanet och själva planet ligger inne i detaljämnet. I det andra fallet har operationen även noteringen `Clearance in stock: ...` med höjderna.

**Åtgärd.** Höj frigångsplanets höjd på operationens flik Heights till detaljämnets överkant eller högre, och generera om. Planskärning som sänker detaljämnet i en tidigare operation rättar inte ett frigångsplan som ligger inne i detaljämnet: operationens första rörelse måste fortfarande gå fritt från detaljämnet så som det var från början (se avsnittet om den första snabbförflyttningen nedan).

NC-simuleringen av ett postat eller externt program skär detaljämnet i programmets ordning och bedömer varje snabbmatning mot det material som de tidigare rörelserna lämnar, så en snabbmatning in i material som ännu inte har skurits hittas också där. En snabbmatning som kontrollen inte hann nå inom sin budget visas som "rapid move <n> was not judged (station budget spent)" (snabbmatningen bedömdes inte, budgeten för stationer är förbrukad). Det är inte ett godkännande.

### `tool meets the part on rapid move <n>`

**Betydelse.** Verktyget, dess skaft eller dess verktygshållare vidrör den färdiga detaljen vid en snabbrörelse. Rörelsen kan vara ett lyft eller en nedgång, inte bara en förflyttning i sidled. Detta är inte meddelandet om detaljämnet ovan: frigångsplanet kan vara korrekt. Diagnostiken visar snabbmatningarna mot detaljen i en egen grupp, skilda från snabbmatningarna mot detaljämnet, var och en med sitt rörelsenummer. MCP `verify` rapporterar typen `rapid_in_part`. Fyndet blockerar postningen.

**Åtgärd.** Välj den namngivna rörelsen i visningsfönstret. Flytta inkörningen eller förbindelserörelsen bort från detaljen, höj återdragningshöjden eller frigångsplanet, eller använd en kortare eller smalare verktygsenhet. Generera sedan om.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Betydelse.** Efter ett verktygsbyte vet maskinen inte var verktyget står över bordet. Den går först upp eller ned till frigångsplanets höjd och förflyttar sig sedan i sidled till operationens start på den höjden. Den rörelsen kan passera över vilken del som helst av detaljämnet eller över vilken fixtur som helst. (Haas-postprocessorn går i stället upp till maskinens säkra höjd när maskinfilen anger en sådan, och går ned vid operationens start. Kontrollen är densamma.) Här är frigångsplanets höjd `Z<h>` lägre än ovansidan av detaljämnet eller av en fixtur (`Z<t>`), så rörelsen kan köra in i det. Kontrollen läser in hela detaljämnet som det var från början och varje fixtur i uppställningen, var de än står, eftersom platsen som verktyget kommer från inte är känd. I en lutad (3+2) operation mäts höjderna längs det lutade verktyget, från det lutade planets origo.

**Åtgärd.** Höj frigångsplanet på operationens flik Heights till över `Z<t>` och generera om. Detta gäller även en operation i en ficka som en tidigare operation redan har skurit ur: dess frigångsplan måste ändå gå fritt från detaljämnets ovansida som den var från början, och från ovansidan av varje fixtur.

Postning och **Verify** gör om den här kontrollen mot fixturerna och detaljämnet som de står nu, utan att du behöver generera om. En fixtur som du lägger till eller höjer efter Generate fångas vid postningen, och en fixtur som du flyttar undan från den första rörelsen håller inte längre kvar postningen. Om den nya kontrollen inte kan slutföras, eller inte kan bedöma maskinbordet, gäller utslagen från senaste Generate fortfarande, och postraden anger detta. Operationens sida visar utslaget från senaste Generate tills operationen genereras igen.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Betydelse.** Samma kontroll som i avsnittet ovan, i en lutad (3+2) operation. Höjderna mäts längs det lutade verktyget. `<h>` är frigångsplanets höjd så som operationen anger den, och `<t>` är det högsta hörnet på detaljämnet eller på en fixtur, mätt på samma sätt. Det högsta hörnet ligger på den sida som lutningen lyfter, så det kan vara högre än detaljämnets ovansida när detaljämnet står upprätt.

**Åtgärd.** Höj frigångsplanet på operationens flik Heights med minst `<d>` mm och generera om.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Betydelse.** Verktyget, verktygshållaren eller en snabbmatning träffar ett skruvstycke, en klämma eller en annan fixtur i uppställningen. Kontrollen använder verktyget så som det är monterat: utsticket, den ritade halsen och verktygshållarens kropp. NC-simuleringen av ett postat program bedömer samma monterade form mot fixturerna.

**Åtgärd.** Flytta eller ändra storlek på fixturen på uppställningens sida Fixtures, eller ändra operationen så att den går fri (ett längre verktyg, en annan ansättning), och generera om.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Betydelse.** Uppställningen har fastspänningsdon, och fixturkontrollen kördes utan spindelhuset eftersom maskinfilen inte anger någon storlek för det (eller ingen maskin är monterad: raden säger då "no machine is mounted" (ingen maskin är monterad)). Verktyget, skaftet och verktygshållaren kontrollerades. CamCraft antar aldrig någon storlek på spindelhuset. Både verifieringsrapporten och NC-simuleringen ger denna rad. Det är en rad av typen "not judged" (inte bedömd), inte ett godkännande.

**Åtgärd.** Ange spindelkroppens diameter och längd på maskinens spindelhuvud (`body_diameter` och `body_length` i `.mch`-filen), eller montera en maskin som anger dem, och verifiera igen. Kontrollera fram till dess säkerhetsavståndet mellan spindelhuset och fastspänningsdonen vid maskinen.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Betydelse.** Uppställningen har fastspänningsdon, och maskinfilen anger bara spindelnosen (`body_nose_only: true`). Fixturkontrollen bedömde verktyget, skaftet, verktygshållaren och nosen, men inte det bredare spindelhuvudet ovanför nosen. Filerna för Tormach PCNC 770 och PCNC 1100 ger denna rad: Tormach publicerar nosens storlek, men inte huvudets hela form. Det är en rad av typen "not judged" (inte bedömd), inte ett godkännande.

**Åtgärd.** Kontrollera säkerhetsavståndet mellan spindelhuvudet och höga fastspänningsdon vid maskinen. Om du känner till formen på ditt spindelhuvud, ange i din egen kopia av maskinfilen en kropp som omsluter det och ta bort `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Betydelse.** Envelope-verifieraren kontrollerade raka, upprätta skärande rörelser med plan ändfräs eller hörnradiefräs mot modellens solid med avseende på överskärningar (bågrörelser och lutade rörelser räknas för säkerhets skull som överskärningar), men den mätte inte återstående material för dessa fräsar. Den mäter det för en 3D Finish Waterline vid dess angivna skärdjup (Stepdown); du ser ändå denna varning där när modellen har fler ytor än kontrollen samplar, eller en nedåtvänd yta inom nivåerna. MCP `verify` rapporterar detta som typen `rest_unjudged`.

**Åtgärd.** Eftersom omätt återstående material aldrig behandlas som noll stoppar denna varning postningen. Använd en fullradiefräs för färdigbearbetningsoperationer med Envelope, eller kontrollera operationens läge och verktygstypen före postning.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Betydelse.** En 3D Finish Waterline med plan ändfräs eller hörnradiefräs lämnar material som fräsen inte kan nå: om den ställdes så att den vidrör modellen där skulle den skära in i en angränsande yta. Den vanliga orsaken är ett innerhörn med mindre radie än verktygets. Talet är den största mängden kvarlämnat material, mätt från denna operations skärrörelser. MCP `verify` rapporterar detta som typen `rest_unformed`.

**Åtgärd.** Varningen stoppar postningen, även om en senare operation skulle bearbeta hörnet. Använd ett verktyg vars radie inte är större än hörnets.

## Maskinens gränser

### `machine <name>: <n> limit problem(s): ...`

**Betydelse.** Programmet kräver mer än den monterade maskinen anger att den klarar. Varje problem namnges. Två som du ofta kommer att se:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (eller `below`): spindelvarvtalet ligger utanför maskinens område.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: en rörelse går förbi änden på en axel.

**Orsaker.** Programmet ligger verkligen utanför maskinens område, eller så är talet i maskinfilen fel.

**Åtgärd.**
1. För varvtalet (rpm), ändra operationens spindelvarvtal (eller verktygets).
2. För en slaglängd, flytta arbetsoffset eller detaljen så att rörelsen håller sig inom slaglängden, eller välj en annan maskin.
3. Om talet i maskinfilen är fel, rätta det i maskinredigeraren mot maskinens manual.

## Detaljämne, uppställningar och fixturer

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Betydelse.** Operationen behöver ett detaljämne att räkna mot, och uppställningen har inget.

**Åtgärd.** Gå till Setup > Stock och definiera detaljämnet (se [Uppställningar](@/guide/set-up/setups.md)) och generera sedan igen. Dialogrutan för skruvstycket säger samma sak med andra ord: ett skruvstycke griper om detaljämnet, inte om den importerade modellen.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Betydelse.** Skruvstycket och detaljämnet överlappar varandra, så skruvstycket kan inte placeras.

**Åtgärd.** Flytta skruvstycket fritt från detaljämnet (eller rätta detaljämnets storlek eller position på sidan Stock) och placera det igen.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Betydelse.** En 2D Pocket, 2D Adaptive eller 2D Offset med detaljämnet som källa, runt detaljmaterial som ska vara kvar, kan inte placera fräsen någonstans i remsan av detaljämnet efter områdesinställningarna och bearbetningstillägget. För ett rektangulärt band mellan detaljämne och detalj innehåller meddelandet `(minimum side width <w>)`; för böjda eller konkava band, eller band med flera öar, utelämnas den bredden. Alla längder anges i dokumentets enheter.

**Åtgärd.** Använd ett mindre verktyg, öka detaljämnets marginal i Setup > Stock, minska bearbetningstillägget, eller skär i stället detaljens utsida med konturoperationen **2D Contour**.

## Verktyg

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Betydelse.** Ett svarvverktyg saknar skärets orientering, så CamCraft kan inte avgöra vilket hörn som har mätts in.

**Åtgärd.** Öppna verktyget i verktygsredigeraren och ställ in dess svarvorientering på det nummer 1 till 9 som motsvarar skäret.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Betydelse.** Verktygshållaren som du ritade, importerade eller valde i biblioteket godtogs inte. Orsaken följer. För en verktygshållare från biblioteket kan den vara `a Ø<d> mm shank does not fit - the holder takes <sizes>` eller `there is no holder '<name>' in the holder library`; för en verktygskropp `the tool body reaches into the flutes`.

**Åtgärd.** Välj en verktygshållare som tar verktygets skaft, eller rätta profilen så att den börjar vid skaftets ände, och tillämpa den igen. Verktyget behåller sin cylindriska verktygshållare tills en profil har godtagits.

## Programmet skrivs inte

### `cannot write <path>: <reason>`

**Betydelse.** NC-programmet kunde inte sparas på den plats du valde. Ingenting postades.

**Orsaker.** Mappen finns inte eller är skrivskyddad, filen är öppen i ett annat program eller disken är full.

**Åtgärd.** Stäng filen i det andra programmet, välj en mapp som du kan skriva till och postprocessa igen.

### `<operation>: no post resolved for its setup`

**Betydelse.** Operationens uppställning har ingen postprocessor.

**Åtgärd.** Öppna uppställningens Post-sida och välj en inbyggd postprocessor, eller läs in ett postprocessorskript av typen `.cps` med **Load post (.cps)**.

## Importera en modell

### `file is empty`

**Betydelse.** Filen som du valde har inget innehåll.

**Åtgärd.** Exportera modellen på nytt från ditt CAD-program och importera den nya filen.

### `corrupt STL: <reason>` (även `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Betydelse.** Filen kunde inte läsas i det format som filändelsen anger. Orsaken efter kolonet talar om var det gick fel. Ingenting importerades.

**Orsaker.** En fil som har blivit avkortad av en misslyckad kopiering eller nedladdning, en fil som har bytt namn till en annan filändelse eller en export som skrev något annat än en modell.

**Åtgärd.** Exportera på nytt från CAD-programmet och kontrollera att filen går att öppna där.

### `STEP model not meshed: <reason>`

**Betydelse.** STEP-filen lästes, men CamCraft kunde inte skapa ett gallernät för en kropp som håller sig inom importtoleransen. Orsaken anger kroppen och vad som stoppade gallernätet. Ingenting importerades: ett gallernät som ligger utanför sin tolerans används aldrig för en verktygsbana.

**Orsaker.** Oftast en begränsning i nätgeneratorn, inte ett fel i filen. Till exempel säger `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` att nätgeneratorn slutade förfina yta 0 medan dess trianglar fortfarande låg 0.27 mm från ytan, och importen kräver 0.005 mm. Andra orsaker anger en kropp som är för stor för toleransen, eller ett gallernät som inte sluter sig.

**Åtgärd.** För en yta eller en kant som fick `capped`: exportera den ytan eller kurvan på nytt i en enklare form (till exempel som en B-spline av grad 3), eller importera en STL-fil av detaljen. För de andra orsakerna: exportera modellen på nytt eller importera en STL-fil.

### Underindelning av STEP-kurva avvisad

**Betydelse.** En kant eller en svept kurva är diskontinuerlig, ger punkter som inte är ändliga eller överskrider den begränsade utvärderingsbudgeten. Meddelandet anger kanten och skalet, eller den svepta ytan. CamCraft stoppar den importen i stället för att lägga obegränsad tid på att underindela den.

**Åtgärd.** Reparera källgeometrin eller exportera den på nytt. En sammanfogad B-spline-nod kan vara giltig; ett verkligt hopp kan inte göras säkert med en grov tolerans.

Ett skal som listar samma yta mer än en gång avvisas när skalet läses, innan något gallernät skapas för någon yta. Meddelandet anger ytan, till exempel "face #53 is used twice" (ytan används två gånger). Rätta källmodellen; vidga inte en tolerans för att komma förbi felet.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Betydelse.** En anmärkning, inte en avvisning. En ytmodell (en öppen ytkropp, inte en sluten solid) har två ytor vars öppna kanter löper sida vid sida men inte är sammanfogade: en spricka inne i ytkroppen. Anmärkningen anger varje par av ytor en gång (de första åtta, därefter "and N more" (och N till)) och det bredaste glappet. Ytkroppen importeras som tidigare. En mycket stor ytkropp får i stället "the free edges of the sheet were not checked for gaps between its faces" (ytkroppens fria kanter kontrollerades inte för glapp mellan dess ytor).

**Åtgärd.** Om sprickan har betydelse för verktygsbanan, sy ihop de ytorna i CAD-programmet och importera filen på nytt.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Betydelse.** Det gick inte att skapa ett slutet gallernät för en solid, och CamCraft kunde inte ange vilka ytor som förblir öppna. CamCraft avvisar importen hellre än att ge en modell med ett hål som inget meddelande pekar ut.

**Åtgärd.** Reparera soliden eller exportera den på nytt i CAD-programmet.

### STEP-import avvisad på grund av ett hörn som ligger utanför sina kanter

**Betydelse.** Efter reparationen har soliden fortfarande ett glapp vid en ändpunkt som är större än importgränsen. Gränsen är 0.001 mm när filen inte anger någon tolerans; en fil som anger en tolerans får den toleransen, inom 0.001 till 0.01 mm. Avvisningen anger den gräns som användes, ger glappet och koordinaterna i millimeter för det hörn som har det största glappet, till exempel `vertex (40.000000, 40.000000, 60.500000) mm`, så att du kan hitta det i CAD-programmet.

**Åtgärd.** Reparera modellen vid det hörnet eller exportera den på nytt.

Vissa filer läses med färre problem än tidigare. En solid avvisas inte längre när kärnan avslutar en konstruerad kurva på en yta en avrundningsmarginal före ytans kant (en ellipsformad Fusion-kant på en hörnradie). En fil vars krökta kanter ligger utanför sina ytor och som anger en tolerans kan få gallernätet skapat en gång till med en grövre tolerans än den begärda, så långt som glappen vid kanterna tillåter. Den modellen har reducerad noggrannhet, och kontrollerna behandlar den därefter; en fil som inte ens då kan få ett gallernät avvisas, och meddelandet anger den begärda toleransen. Om du avbryter en STEP-inläsning stoppas den nu även inne i kurvskapandet för en yta med många kanter.

### modellen '<model>' blev `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Betydelse.** Modellen lästes in för granskning, men ett slutet STEP-skal saknar väggar efter att gallernätet har skapats. Modellsidan och importstatusen anger hålet. Varje operation på modellen avvisas vid postprocessningen eftersom ingen kontroll mot oönskad inskärning i modellen går att lita på.

**Åtgärd.** Exportera modellen på nytt eller importera en felfri STL-fil. En högre facettbudget avhjälper grova ytor, inte dessa saknade väggar. Import av verktygskroppar och fixturer avvisar fortfarande sådana skal i stället för att läsa in dem ofullständiga.

### `unsupported file type: <ext>`

**Betydelse.** CamCraft läser STEP-, STL- och OBJ-filer; den här filändelsen är ingen av dem.

**Åtgärd.** Exportera modellen som STEP (bäst, eftersom exakta ytor bevaras), STL eller OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Betydelse.** IGES-filer (`.iges`, `.igs`) och CAD-programmens egna filer (till exempel `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) avvisas, och meddelandet anger filtypen: CamCraft har ingen läsare för dem. Skrivbordsappen har en rad **cadmpeg program** i **Settings > Tools and import** för en konverterare från sådana filer till STEP, men inget av dessa format konverteras ännu via den. I webbläsarversionen avvisas samma filer innan importen startar.

**Åtgärd.** Exportera modellen på nytt som STEP från ditt CAD-program.

### `model exceeds the import limit`

**Betydelse.** Modellen har fler facetter än en import får innehålla.

**Åtgärd.** Exportera ett grövre gallernät, eller en STEP-fil (den tesselleras enligt en budget vid importen).

### `imported mesh contains non-finite coordinates`

**Betydelse.** Filen innehåller en koordinat som inte är ett tal, så modellen går inte att lita på.

**Åtgärd.** Reparera modellen eller exportera den på nytt i CAD-programmet.

### `the STEP file states no length unit`

**Betydelse.** STEP-filen har ingen längdenhet i sina enhetskontexter. CamCraft läser inte modellen med en gissad enhet, eftersom en felaktig gissning gör detaljen 25.4 gånger för stor eller för liten.

**Åtgärd.** I skrivbordsappen väljer du enheten i frågan **Length unit** som visas vid importen. Ett skript eller en MCP-klient importerar filen på nytt med `units` satt till `"mm"` eller `"in"`. För en verktygshållare eller en fixtur: exportera filen på nytt med enheten angiven. CamCraft sparar inte svaret: nästa import av filen, även den import som följer på en ändring av en länkad fil, frågar igen.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Betydelse.** En STEP-fil deklarerar mer än en längdenhet och de stämmer inte överens. CamCraft avvisar filen hellre än att gissa din detaljs skala.

**Åtgärd.** Exportera STEP-filen på nytt med en enda längdenhet. En fil i tum som kommer in 25.4 gånger för liten eller för stor exporterades utan angiven enhet: kontrollera storleken på modellsidan och exportera på nytt i millimeter.

### Ett gallernät för bearbetning avvisas eller skapas på nytt

Ett gallernät för bearbetning är den yta som kontrollerna mot oönskad inskärning läser. Om dess uppmätta avvikelse från modellen överskrider den begärda toleransen, försöker CamCraft skapa det en gång till med halva kordan, behåller alla godkännandekontroller och registrerar den finare kordan i gallernätsrapporten. Avvikelsen på spline-ytor och rotationsytor mäts med ortogonal projektion, och gränsvärdet täcker ytan mellan provpunkterna, inte bara provpunkterna. Ett gallernät vars gränsvärde fortfarande överskrider toleransen avvisas, och meddelandet namnger det. Exportera på nytt en modell med enklare ytor, eller godta en vidare tolerans endast om detaljen tillåter det.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Betydelse.** STEP-modellen tessellerades grövre än med det vanliga taket för att hålla sig inom facettbudgeten, och modellsidan anger det.

**Åtgärd.** Om du behöver snävare kontroller, höj **STEP facet budget** på modellsidan och importera på nytt. Om en yta nådde taket för antalet utvärderingar vid förfining, eller om en krökt yta inte kunde mätas, hjälper inte en större budget: exportera modellen på nytt eller importera en STL-fil.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Betydelse.** Operationens säkerhetskontroller kräver en finare modell än den som importerades, så postprocessningen blockeras i stället för att godkännas utan bedömning. En besläktad form slutar med `imported too coarsely to verify; re-import with a larger STEP facet budget`. Två andra former anger sin orsak: `imported too coarsely to verify because a face hit the refinement evaluation cap` och `imported too coarsely to verify because a curved face could not be measured`. Orsaken följer med modellen genom ändringar, ångringar och projektfilen.

**Åtgärd.** Gör det som meddelandet säger. För den allmänna formen: importera modellen på nytt med en större **STEP facet budget** och generera sedan på nytt. Vid taket för antalet utvärderingar eller en krökt yta som inte har mätts hjälper inte en större budget: exportera modellen på nytt från ditt CAD-program, eller importera en STL-fil, och generera sedan på nytt.

## Svarvning

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Betydelse.** En operation för svarvning fick ett verktyg som inte är ett skär för svarvning. Samma formulering inleder meddelandet för profilgrovbearbetning, profilfärdigbearbetning, fasning, konisk svarvning och svarvning i flera skär.

**Åtgärd.** Välj ett skär för svarvning på fliken Geometry för operationen.

### `the part's axis of revolution is not the lathe spindle: ...`

**Innebörd.** Detaljen lutar eller ligger vid sidan av spindelns centrumlinje, så om den svarvas så som den postats skär den en kona eller en excenter. Meddelandet anger lutningen och offseten.

**Åtgärd.** Rikta in detaljens axel mot världskoordinaternas Z-axel och flytta arbetsoffseten till spindeln, så som meddelandet säger, och generera sedan om.

### `a Plasma Profile operation cannot be posted through a lathe post` (även sondning)

**Innebörd.** En postprocessor för svarv roterar arbetsstycket med verktygets varvtal; en operation som inte är svarvning skulle skrivas fel. Ett meddelande som börjar med `a <kind> operation would be posted on the work spindle` är samma avvisning för en operation för fräsning.

**Åtgärd.** Posta den med postprocessorn för dess egen maskin, skär den med drivna verktyg i C-axeln om maskinen har det, eller undertryck operationen.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Innebörd.** Operationens verktyg är inte en brännare.

**Åtgärd.** Välj ett verktyg av typen brännare; dess diameter är skårans bredd.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Innebörd.** En plasmaoperation har ingen verktygsbana, så kontrollerna av skärordning och skåra hade inget att bedöma.

**Åtgärd.** Markera operationen, klicka på **Generate** och posta sedan igen.

### `the 3D stock sim does not run for plasma`

**Innebörd.** Inget fel: rapporten säger att en brännare bedöms enligt plasmareglerna (skärordning, korsning av skåran och liknande) och inte av 3D-simuleringen av detaljämnet.

**Åtgärd.** Ingen; om plasmareglerna avvisar programmet anger postprocessorn problemet.

## Rapportera ett problem eller föreslå en funktion

Öppna **Report an issue** på statusraden, bredvid **Debug info**. Skriv en kort rubrik och välj sedan **Report a bug** eller **Request a feature**. CamCraft öppnar ett förifyllt GitHub-ärende i webbläsaren. Rubriken, diagnostikinformationen och etiketten för fel eller förbättring är ifyllda. Lägg till vad som hände och stegen som återskapar det, och skicka sedan in ärendet i GitHub. Att webbläsaren öppnas innebär inte att ärendet skickas in åt dig.

Samma knapp begär en skärmbild av hela programfönstret och kopierar den till urklipp. Klistra in bilden i beskrivningen av GitHub-ärendet. Statusraden bekräftar kopieringen eller meddelar att ingen skärmbild kom fram. Kontrollera först de öppna ärendena för att undvika en dubblett. Om CamCraft inte kan läsa tillbaka fönsterbilden säger statusraden det och blir inte stående på kopiering. Den fullständiga textrapporten behålls.

## Anslutningsinställningar för AI Chat

Öppna **AI Chat** från **View > Panels**. Välj en **Provider** och en **Model**. Skrivbordsversionerna stöder Anthropic, OpenAI (ChatGPT-modeller), Gemini och Ollama. Alla lokala förval i panelen använder Ollama. Panelen har inget fält för slutpunkt. För andra körmiljöer och externa agenter, se [AI-guiden](../../automate/ai/). Molnnycklar hämtas först från `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` eller `GEMINI_API_KEY`, därefter från operativsystemets nyckelring. Använd **Set API key...** i panelen för att spara en nyckel i operativsystemets nyckelring; nycklar sparas inte i projektet eller i inställningarna.

**Offline only** (i **Settings > AI**) sparas mellan körningarna och tillåter bara loopback-slutpunkter på den här datorn. Stäng av det för att använda en molnleverantör. En icke-lokal slutpunkt med okrypterad HTTP avvisas. Det här är bara en kort hänvisning om anslutningen; se [AI-guiden](../../automate/ai/) för alla konfigurationssteg.

## Ännu inte beskrivet

Avvisningar för trådgnistning och sänkgnistning finns inte på den här sidan än. Om du får ett meddelande som inte finns här, [rapportera det](https://github.com/NeoTech/Camcraft/issues) med texten och, om du kan, projektfilen.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
