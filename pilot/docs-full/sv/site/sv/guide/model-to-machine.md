+++
title = "Från modell till maskin"
description = "Hur en detalj går från en 3D-modell till en maskin i rörelse: CAD, CAM, postprocessor, styrsystem och maskin, och var maskinfilen (.mch) och postprocessorn (.cps) kommer in."
weight = 0
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan besvarar de frågor som nya användare ställer först. Vad är en postprocessor? Hur skiljer den sig från maskinfilen? Vilken postprocessor passar mitt styrsystem? Vilken fil tar jag med mig från mitt CAD-program? Var kommer 3D-utskrift in? Varje avsnitt länkar till sidan med detaljerna.

<a id="the-five-steps"></a>

## De fem stegen

En detalj går igenom fem steg. Varje steg lämnar över en sak till nästa.

| Steg | Vad det gör | Exempel | Lämnar vidare |
|---|---|---|---|
| 1. **CAD** | Ritar formen. Det vet ingenting om verktyg eller maskiner. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Ställer in detaljämne, fastspänningsdon, verktyg och operationer. Genererar verktygsbanan och kontrollerar den sedan för överskärningar och kollisioner. | CamCraft | CL-data (i projektet), sparat som `.cc` |
| 3. **Post** | Omvandlar den neutrala verktygsbanan till G-koddialekten för ett visst styrsystem: ord, talformat, programhuvud, verktygsväxling, kylmedel. | De `.cps`-postprocessorer som medföljer CamCraft | G-kod (`.nc` och andra filändelser) |
| 4. **Styrsystem** | Läser G-koden rad för rad och driver motorerna. Varje märke talar sin egen dialekt och avvisar det som det inte känner till. | PathPilot, Mach3 och Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Programmet som körs, med operatörens offsetvärden |
| 5. **Machine** | Axlar, spindel eller tråd, verktygsväxlare, rundmatningsbord. Dess storlek och gränser avgör vad som är möjligt. | Tormach, Sienci AltMill, Haas | Spån (eller gnistor) |

CamCraft täcker steg 2 och 3. Ett CAD-program täcker steg 1. Steg 4 och 5 hör till verkstaden: styrsystemet följer med maskinen.

Postprocessorn är en översättare och inget mer. Om verktygsbanan är fel skriver postprocessorn troget fel kod. Därför kontrollerar CamCraft programmet innan det postprocessas. Se [Postprocessning](@/guide/check-and-post/posting.md) och [Egenheter hos postprocessorer och maskiner](@/guide/fundamentals/post-and-machine.md).

## Dialogprogrammering: genvägen vid maskinen

**Dialogprogrammering** hoppar över steg 1 till 3. Vid styrsystemet fyller operatören i ett formulär för ett enkelt jobb (planfräsning av ett block, fickfräsning av en rektangel, borrning av en hålcirkel, skärning av en gänga) och styrsystemet skriver själv G-koden. Det finns ingen CAD-modell, ingen CAM och ingen postprocessor.

- **Passar bra för:** snabba engångsjobb och enkla former. Det går snabbt vid maskinen, och ingen dator behövs.
- **Använd CAD och CAM i stället för:** verkliga 3D-former, många operationer, återkommande detaljer och allt som du vill simulera och kontrollera för överskärningar innan du börjar skära.

Exempel på styrsystem med dialogprogrammering är PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS och dialogdelen i ett Sodick-styrsystem för trådgnistning. Många verkstäder använder båda: dialogprogrammering för snabba jobb, CAM för resten. CamCraft ersätter inte ett styrsystem med dialogprogrammering.

## Typer av CNC-maskiner

De fem stegen är desamma för alla typer av maskiner. Det som skiljer är hur maskinen avverkar material, och därmed vilka operationer, vilken maskinfil och vilken postprocessor du behöver. [Maskintyper](@/guide/check-and-post/machines.md) visar vad varje typ tillåter.

| Typ | Avverkar material med | Exempel på maskiner | I CamCraft |
|---|---|---|---|
| Fräs (3-axlig) | ett roterande skärverktyg, detaljen fast | Tormach 770MX och 1100MX, Haas VF-2, Makera Carvera, LinuxCNC-fräsar | Ja |
| Fräs med en 4:e eller 5:e axel | ett skärverktyg plus ett rundmatningsbord eller ett tiltbart huvud | Tormach med en microARC 4 | Ja: 3+1, 4-axlig och 5-axlig (se [Fleraxlig bearbetning](@/guide/multi-axis/_index.md)) |
| Router | en snabb spindel över ett stort plant bord | Sienci AltMill, Tormach 24R | Ja |
| Svarv | ett fast verktyg, detaljen roterar | Tormach 8L, 15L, 15LX | Ja: svarvning (se [Svarvning](@/guide/operations/operations-turning.md)) |
| Plasma | en elektrisk ljusbåge genom plåt | Tormach 1300PL | Ja (se [Plasma](@/guide/operations/operations-plasma.md)) |
| Vattenskärning | en högtrycksstråle av vatten och abrasivmedel | Maskinfiler för vattenskärning som du skriver själv | Operationen Waterjet Profile och postprocessorn `waterjet-iso.cps`. Ingen maskinfil för vattenskärning medföljer. Se [Vattenskärning](@/guide/operations/operations-waterjet.md). |
| Trådgnistning | gnistor från en tunn tråd, detaljen i vatten | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Ja: Wire Contour. Postprocessorerna för trådgnistning finns listade under [Postprocessning](@/guide/check-and-post/posting.md#post-processors). Se [Gnistbearbetning](@/guide/operations/operations-edm.md). |
| Sänkgnistning | gnistor från en formad elektrod | Alla sänkgnistmaskiner med ord i ISO-stil | En allmän `sinker-edm.mch`-mall och postprocessorn `sinker-iso.cps`. Du fyller i maskinens EDM-koder. |

## 3D-utskrift är en annan väg

För att **skriva ut** en detalj i stället för att skära den är kedjan **CAD, sedan STL (eller 3MF), sedan ett slicerprogram och sedan skrivaren**. Slicerprogrammet delar upp modellen i lager och skriver skrivarens G-kod. Detta ligger **utanför CamCrafts område**. CamCraft skapar verktygsbanor för skärning, inte lager för utskrift.

- **Slicerprogram med öppen källkod:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Kommersiella slicerprogram:** Simplify3D. För resinskrivare: Lychee Slicer och Chitubox.

De flesta skrivartillverkare hänvisar dig till något av dessa. Använd det som har en profil för din skrivare.

<a id="design-files-native-and-neutral"></a>

## Konstruktionsfiler: egna och neutrala format

Varje CAD-program sparar en fil i sitt **eget** format. Den innehåller hela funktionshistoriken (skisser, extruderingar och avrundningar som du fortfarande kan redigera). En fil i ett **neutralt** format, till exempel STEP, innehåller bara den slutliga formen, så vilket program som helst kan läsa den.

| Fil | Från | Typ | Öppnas i CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Eget format | Ja, direkt |
| `.step`, `.stp` | Valfritt CAD-program (export) | Neutralt, endast form | Ja, direkt |
| `.f3d` | Fusion | Eget format | Nej. CamCraft avvisar filen och namnger den i meddelandet. Exportera STEP, eller konvertera den med Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Eget format | Nej. Exportera STEP, eller konvertera den med Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Eget format | Nej. Exportera STEP, eller konvertera den med Dutchman. |
| `.stl`, `.obj` | 3D-utskrift, skanningar | Endast trianglar | Ja, men det finns inga äkta kurvor eller ytor. Se [Första starten](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D-ritningar | 2D-profiler | Ja, som en profil på detaljämnet. Se [Placera en DXF-profil](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logotyper, skyltar | 2D-vektorgrafik | Ja, som en profil på detaljämnet, via kommandona `import_svg` i MCP och skript. Skrivbordsfönstret har ännu inget menyval för SVG. |

Det finns två vägar från någon annans CAD-program:

- **Exportera STEP.** Det bevarar bara formen, och det fungerar överallt.
- **Konvertera med Dutchman.** Det bevarar en redigerbar historik i SolidCraft.

**Dutchman** är en fristående konverterare från nativa CAD-filer till SolidCraft-konstruktioner. Den läser nativa filer från flera CAD-program och skriver en SolidCraft-konstruktion (`.sc`). Den behåller redigerbara funktioner där de har en motsvarighet, och den behåller den slutliga formen där de inte har det. Därefter redigerar SolidCraft konstruktionen och CamCraft bearbetar den. Dutchman är i ett tidigt utvecklingsskede: kontrollera i resultatet vad som har följt med. Den ingår inte i CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Vad som täcker vilka steg

| Programpaket | CAD | CAM | Postprocessa | Styrsystem | Maskin | Anmärkning |
|---|---|---|---|---|---|---|
| SolidCraft och CamCraft | Ja | Ja | Ja | | | Två appar. CamCraft öppnar `.sc` och STEP direkt och levereras med egna postprocessorer. |
| Fusion | Ja | Ja | Ja | | | En app för konstruktion, CAM och postprocessorer. |
| SolidWorks och ett CAM-tillägg | Ja | Ja | Ja | | | CAD från SolidWorks. CAM och postprocessorer från tillägget. |
| Tormach och PathPilot | | | | Ja | Ja | Maskintillverkaren levererar styrsystemet. PathPilot bygger på LinuxCNC. |
| Mach3 eller Mach4 | | | | Ja | | Ett PC-baserat styrsystem (program) för många hobbymaskiner och ombyggda maskiner. Det kräver ett rörelsestyrkort. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Maskinfil och postprocessor: vad var och en svarar på

Båda filerna beskriver maskinsidan, men för olika läsare. **Maskinfilen** är till för CamCraft. **Postprocessorn** är till för styrsystemet.

**Maskinfil (`.mch`): ”Vad kan den här maskinen fysiskt göra?”**

- Axlarnas rörelseområden och gränser (X, Y, Z, rotationsaxlarna A och B, trådaxlarna U och V).
- Kinematik: var en rotationsaxel sitter och åt vilket håll den roterar.
- Spindelvarvtalets område och spindeleffekt, samt gränser för matningen.
- Verktygsväxlarens storlek.
- För trådgnist: dess EDM-koder och tråddata.
- Vilken postprocessor CamCraft erbjuder för den, när filen anger en.

CamCraft använder den för att planera och kontrollera. Det avvisar en bana som maskinen inte kan nå. **Show work envelope** ritar maskinens rörelseområde som en kontur i vyn. Ett exempel är `assets/machines/tormach-770mx-microarc4.mch`. Se [Maskintyper](@/guide/check-and-post/machines.md).

**Postprocessor (`.cps`): ”Hur vill det här styrsystemet ha det skrivet?”**

- G-, M- och T-ord, och vilka av dem styrsystemet accepterar.
- Talformat (decimaltecken, siffror, tum eller mm).
- Programhuvud, verktygsväxling, kylmedel och programslut.
- Cirkelbågar (I/J eller R), fasta cykler och nollpunktsförskjutningar.
- Dialektdetaljer, till exempel Heidenhain Klartext kontra DIN/ISO.

Ett exempel är `assets/posts/tormach.cps`. Se [Postprocessning](@/guide/check-and-post/posting.md#post-processors).

En postprocessor kan användas för många maskiner. Till exempel delar flera maskinfiler på postprocessorn för Tormach PathPilot. En maskin behöver den postprocessor som dess styrsystem förstår. Enbart en maskinfil betyder inte att det finns en motsvarande postprocessor.

## Verktyg: det tredje som postprocessorn behöver

Förutom detaljen och maskinen behöver CAM dina **skärande verktyg**: diameter, antal skär, hörnradie, längd och verktygshållare. Styrsystemet har sin egen **verktygstabell**: fackplatsnummer samt de längder och diametrar som det har mätt. Verktygs**numret** kopplar ihop de två. Postprocessorn skriver `T5 M6`, och styrsystemet slår upp verktyg 5.

| I CamCraft | Import och export |
|---|---|
| En inbyggd **katalog** med vanliga verktyg att välja bland | `.camtools`: CamCrafts eget bibliotek, med verktygshållare |
| Ditt **bibliotek**: spara verktyg och återanvänd dem i olika projekt | `.csv`: verktygstabellen för Tormach PathPilot |
| **Verktygshållare**: välj ur hållarbiblioteket eller rita en hållarprofil | `.TCM`: verktygsbiblioteket i Hurco WinMax |
| **Verktygsnummer** som du ställer in så att de stämmer med maskinens fackplatser | |

När du importerar en tabell från ett styrsystem följer dess verktygsnummer med, så att de postade programmen anropar rätt verktyg. Se [Verktyg och verktygsbibliotek](@/guide/set-up/tools.md) för stegen, importlägena och begränsningarna.

## Vad som går in i och ut ur CamCraft

| | Importerar | Exporterar |
|---|---|---|
| **Detaljmodell** | STEP, `.sc`, STL, OBJ | Stannar i projektet |
| **Profiler** | DXF, SVG | Stannar i projektet |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, modeller av verktygskroppar | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch`-maskinfiler | Redigeras och sparas i projektet |
| **Fixtures** | Modeller av skruvstycken och fixturer. Se [Fastspänningsdon](@/guide/set-up/workholding.md). | |
| **Program** | | G-kod via den valda postprocessorn, och uppställningsblad |
| **Projekt** | `.cc` (äldre filer: `.camproj`) | `.cc` (allt ovan i en enda fil; en `.camproj`-fil går fortfarande att öppna) |

## Par av maskin och postprocessor

Dessa maskinfiler och postprocessorer levereras med CamCraft. En maskinfil är en utgångspunkt: kontrollera dess rörelseområde, verktyg och säkerhetsavstånd mot din maskin. [Postprocessning](@/guide/check-and-post/posting.md#post-processors) har den fullständiga listan.

| Maskin | Styrsystem | Maskinfil | Postprocessa | Status |
|---|---|---|---|---|
| Tormach 770MX med microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Medföljer |
| Tormach 1300PL plasma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Medföljer |
| Sienci AltMill 2x4, 4x4 och 4x8 | grblHAL | `sienci-altmill-4x4.mch` och de andra två storlekarna | `grblhal.cps` | Medföljer |
| Haas-fräsar | Haas | `haas-vf2.mch` med flera | `haas.cps` | Medföljer |
| Fräs med Heidenhain-styrsystem | Heidenhain TNC (DIN/ISO) | Ingen särskild | `heidenhain.cps` | Medföljer |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Medföljer |
| LinuxCNC-fräs | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Medföljer |
| Mach3-fräs | Mach3 | Mallar från Mach3-tiden: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Medföljer. Välj postprocessorn manuellt och kontrollera det installerade styrsystemet. |
| Mach4-fräs | Mach4 | Ingen särskild | `mach4.cps` | Medföljer |
| Sodick ALC400G trådgnist | **Inte bekräftat.** Postprocessorn är skriven för Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Medföljer. Välj postprocessorn manuellt. Det har inte bekräftats att styrsystemet i ALC400G passar postprocessorn för Mark 21. |
| Sodick LN2W trådgnist (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Medföljer. Endast millimeter. Byt ut exempelvärdena för teknologin (bearbetningsparametrar, trådstyrningarnas höjder) mot ditt styrsystems värden innan du skär. |
| Brother HS-70A trådgnist | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Ett utkast, inte verifierat på något styrsystem. Ange rörelseområdena och byt ut exempelparametrarna för bearbetningen. Läs `docs/user-guide/brother-hs70a-first-test.md` före det första skäret. |

## Vilken postprocessor ska jag välja?

1. **Ta reda på vilket styrsystem du har.** Titta på styrsystemets startskärm eller typskylt för fabrikat och modell: till exempel Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL eller Sodick LN2W. Maskinens märke räcker inte: en och samma routermodell kan levereras med olika styrsystem.
2. **Använd en exakt matchning.** Om CamCraft har en postprocessor för det styrsystemet, använd den. Använd den motsvarande maskinfilen när det finns en.
3. **Välj annars den närmaste dialekten.** De flesta fräsar av Fanuc-typ läser Fanuc-postprocessorns kod. LinuxCNC och PathPilot är nära släkt. Siemens och Heidenhain har egna postprocessorer.
4. **Tomskär först.** Första gången du provar en postprocessor, kör ett tomskär (spindeln avstängd, Z upplyft). Anteckna varje rad som styrsystemet avvisar eller varnar för.
5. **Passar fortfarande ingen?** Fråga på [CamCrafts Discord](https://discord.gg/bBWjkAgX5) eller öppna ett ärende. Ange styrsystemets modell och dess meddelanden. Beskriv vad styrsystemet vill ha. Skicka inte program som har gjorts med annan CAM-programvara.

<a id="at-the-machine"></a>

## Vid maskinen

Programmet är skrivet. Tre saker sker vid styrsystemet innan du skär i metall.

1. **Ladda programmet.** Använd ett USB-minne, en nätverksresurs eller DNC. Vissa maskiner tar ett SD-kort. PathPilot, Mach4 och LinuxCNC öppnar filen direkt. Industriella styrsystem kan kräva ett programnummer eller ett bestämt filnamn.
2. **Ställ in nollpunktsförskjutningen och verktygslängderna.**
   - **Nollpunktsförskjutningen** (`G54` och de andra) anger var detaljens nollpunkt ligger. Hitta den med en kantsökare eller en sond.
   - **Verktygslängderna** tas upp genom att verktyget får nudda en yta, eller mäts med en verktygsmätare, och sparas i styrsystemets verktygstabell under varje verktygsnummer.
   - CamCrafts uppställningsblad anger vilken nollpunkt och vilka verktyg programmet förutsätter. Se [Uppställningsblad](@/guide/set-up/setups.md#setup-sheets).
3. **Provkör det.** Kör ett **tomskär** ovanför detaljen (en torrkörning). Kör sedan i **single block** med **feed override** nedvriden under de första rörelserna, och håll en hand nära matningsstoppet. Kontrollera den första nedmatningen och varje verktygsväxling innan du låter programmet gå. Se [Inkörning](@/guide/fundamentals/proving-out.md).

## Så kan du hjälpa CamCraft att stödja din maskin

De flesta nya maskiner och postprocessorer kommer från ägare som berättar för oss vad deras styrsystem gör. Kontroller på riktiga maskiner är de bästa belägg vi kan få.

**Dela gärna med dig av:**

- **Din maskin och ditt styrsystem:** fabrikat, modell, styrsystemets modell och programvaruversion, från startskärmen eller typskylten.
- **Tillverkarens handböcker:** programmerings- eller användarhandböcker och listor över G-, M- och T-koder från maskintillverkaren eller styrsystemstillverkaren, som PDF eller länk.
- **Vad ditt styrsystem accepterar**, med dina egna ord. Till exempel: ”det larmar på G21”, ”det vill ha Z0 före gängning”, ”cirkelbågar kräver R, inte I/J”.
- **Exakta larmmeddelanden**, och raden som orsakade vart och ett.
- **Resultat från tomskär och torrkörningar** av CamCraft-program som vi skickar till dig.
- **Din maskins mått och data:** rörelseområden, spindelns varvtalsområde, verktygsväxlarens storlek, rotationsaxlarnas uppbyggnad, trådstyrningarnas höjder.

**Dela inte:**

- Program som har gjorts med annan CAM-programvara.
- Postprocessorfiler från andra CAM-produkter.
- Skärmbilder eller dokument från annan CAM-programvara.
- Något som omfattas av ett sekretessavtal (NDA), eller filer som du inte får lämna vidare.

CamCraft byggs enligt clean room-principen. Det kan lära sig av maskintillverkarens dokument och av hur din maskin beter sig. Det lär sig aldrig av en annan CAM-produkts kod eller utdata.

Skicka det till [CamCrafts Discord](https://discord.gg/bBWjkAgX5), eller öppna ett ärende på [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Ord som du kommer att höra

Dessa termer finns också i [ordlistan](@/guide/reference/glossary.md).

| Term | Betydelse |
|---|---|
| **STEP** (`.step`, `.stp`) | Det neutrala 3D-modellformat som de flesta CAD- och CAM-program läser. |
| **Nativ fil** (`.f3d`, `.sldprt`) | Ett CAD-programs egen fil, med dess redigerbara funktionshistorik. |
| **Dutchman** | En konverterare från nativa CAD-filer till SolidCraft-konstruktioner. |
| **`.sc`** | En SolidCraft-konstruktionsfil. CamCraft öppnar den direkt. |
| **CL-data** | Cutter location (verktygets läge): den neutrala lista över verktygspositioner som CAM skapar före all postprocessning. |
| **G-kod** | Textprogrammet som styrsystemet kör, en rörelse eller ett kommando per rad. |
| **Dialekt** | Ett visst styrsystems variant av G-kod. Två styrsystem kan tolka samma ord olika. |
| **Work offset** (`G54` med flera) | Var detaljens nollpunkt ligger på bordet, inställt av operatören vid maskinen. |
| **Verktygsoffset** (`H`, `D`) | Ett verktygs uppmätta längd och radie, lagrade i styrsystemet under dess verktygsnummer. |
| **Magasinplats eller verktygsnummer** | Det `T`-nummer som programmet anropar. Det måste stämma med det verktyg som sitter på den platsen i maskinen. |
| **Enkelblock** | Styrsystemet kör en rad och väntar sedan. Det är det säkra sättet att stega igenom ett nytt program. |
| **Torrkörning eller tomskärning** | Att köra programmet utan att skära, för att hitta larm och felaktiga rörelser på ett säkert sätt. |

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
