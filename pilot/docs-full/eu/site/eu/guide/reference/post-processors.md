+++
title = "Postprozesatzaileen APIa"
description = ".cps manifestua, hook-ak, erregistroak, funtzio laguntzaileak eta arazketarako lan-fluxua."
weight = 8
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

CamCraft postprozesatzaile bat `.cps` luzapena duen JavaScript fitxategi arrunt bat da. Motorrak behin ebaluatzen du, eta gero haren hook-ak deitzen ditu sarrerako erregistro bakoitzeko. Ez dago inportaziorik, fitxategi-sistemaren deirik, ez kontrolagailuarekiko konexiorik. Erabili erreferentzia hau **Load post (.cps)** bidez kargatutako postprozesatzaile bat aztertzeko.

Orri honek CamCraft-en formatu propioa deskribatzen du. Haren iturriak `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` eta `crates/post/src/post/` dira. Kodeak definitzen du uneko portaera.

## Manifestua

Ezarri manifestuaren balioak goiko mailan, hook-en aurretik. Gaitasunen adierazle boolearrek `true` izan behar dute. Ezarri adierazlea postprozesatzaileak portaera hori inplementatu eta probatu ondoren soilik. Adierazpen batek ez du kontrolagailuaren euskarria inplementatzen.

| Propietatea | Balioa eta helburua |
|---|---|
| `description` | Postprozesatzailearen izen irakurgarria, ukapenetan ere erabiltzen dena. |
| `vendor` | Egilearen edo hornitzailearen testua. Proiektuko postprozesatzaile berriek `"Camcraft"` erabiltzen dute. |
| `legal` | Lege-oharraren edo jatorriaren testua. |
| `certificationLevel` | Bateragarritasunari buruzko metadatu deskribatzaileak; ez du makinaren segurtasuna ziurtatzen. |
| `minimumRevision` | Berrikuspenari buruzko metadatu deskribatzaileak; ez du motorraren semantika hautatzen. |
| `extension` | Irteerako atzizkia, adibidez `"nc"`, aplikazioak sortutako fitxategi-izenetarako. CLI autonomoak berariaz emandako irteerako bide-izena erabiltzen du. |
| `setCodePage` | Lehendik dauden postprozesatzaileek erabiltzen duten bateragarritasun-metadatuen esleipena; ez du irteerako kodetzailerik konfiguratzen. |
| `capabilities` | Zenbakizko maskara: 1 fresaketarako, 2 torneaketarako. Aplikazioak postprozesatzaileak zer ardatz nagusi gidatzen duen erabakitzeko erabiltzen du. |
| `serves` | Makina-motaren katea edo array-a: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Barneko postprozesatzaileek erregistro-identitate bat ere badute. |
| `programUnits` | Onartutako programa-unitateak, normalean `"mm inch"` edo `"mm"`. Hazbetetan egindako eskaera batek `inch` behar du. |
| `endUnits` | Unitate-hitzak, adibidez `"G20 G21"` edo `"G700 G710"`; `"note"` balioak haien ordez ohar bat onartzen du. EndUnits aukerarako beharrezkoa. |
| `coolantModes` | `Coolant` irakurtzen du eta hautatutako makina-hozgarriaren kodea idazten du. Hori gabe, uholde-hozgarria ez den beste eskaerak ukatu egiten dira. |
| `afterModes` | `AfterOperation` inplementatzen du, eskatutako geldialdiak edo makina-jatorrirako mugimenduak eta lotura-aldaketako geldialdiak barne. |
| `liveTooling` | Motordun erreminten lan erradiala inplementatzen du, ardatz nagusiaren C angeluekin. |
| `partInSpindle` | Fresatzeko makina batean, pieza ardatz nagusian duen sekzio bat idazten du: pieza gordinaren `G43 H`, mahaiko estazioaren piezaren zero-puntua eta `M3` edo `M4`, erreminta-aldaketarik gabe, eta X erradio gisa. |
| `axisInversion` | Motorraren X/Y fluxu ispilatua inplementatzen du, arku- eta konpentsazio-aldaketak barne. WCS iraulketetarako ere beharrezkoa da. |
| `probeAxisInversion` | Egiaztatutako haztapena inplementatzen du makinaren ardatz ispilatuetan. |
| `threadHands` | `SpindleDirection` irakurtzen du eta hariaren noranzkorako behar den ardatz nagusiaren biraketa-noranzkoa idazten du. |
| `workOffsetIndex` | `WorkOffset` 1etik hasten den zenbaki gisa jasotzen du. Hori gabe, 1–6 zero-puntuak `G54`–`G59` gisa iristen dira. |
| `workOffsetMax` | Onartutako zero-puntu zenbakirik handiena; lehenetsia 6. Baliozko adierazpen bat 1 eta 1000 arteko zenbaki osoa da. |
| `failOnWarning` | `true` balioak programa osoa ukatzen du motorrak edo scriptak abisu bat ematen badu. |
| `continuousThreading` | Txirbila hausteko sartzealdiak kate sinkronizatu bakar gisa inplementatzen ditu. Kontrolagailuaren eskuliburuak bloke jarraituen arteko sinkronizazioa onartu behar du. |
| `taperThreading` | `TaperThread` eta hariaren `Taper` (diametro-aldaketa hariaren luzera-unitateko) irakurtzen ditu, eta hari koniko bat idazten du kontrolaren konikotasun-hitzekin (`G32 X Z F` iraganaldiak, edo `G76` aginduaren `R` hitza, Fanuc tornoaren postprozesatzailean). Hori gabe, hari konikoa ukatu egiten da; inoiz ez da hari zuzen gisa postprozesatzen. |
| `rotariesBeforeTraverse` | `true` balioak adierazten du scriptak ardatz birakariak sekzio bakoitzaren orientaziora biratzen dituela Z seguruan, lehen X/Y desplazamenduaren aurretik. Orduan, lehen desplazamenduaren egiaztapenak pieza eragiketaren beraren orientazioan irakurtzen du. Hori gabe, egiaztapenak aurreko programak utz dezakeen orientazio bakoitza irakurtzen du. Hori adierazten duen erabiltzailearen script propio batek ohar bat jasotzen du ibilbidean. |
| `uprightReturn` | `true` balioak adierazten du scriptak altuera seguru batera atzeratzen dela eta ardatz birakariak zerora biratzen dituela sekzio okertu baten ondorengo sekzio bakoitzaren hasieran, haren lehen X/Y desplazamenduaren aurretik. Hori gabe, motorrak ukatu egiten du, mezuan izendatuz, ardatz birakari bat zerotik kanpo utzi duen sekzio baten ondoren angelurik adierazi gabe hasten den sekzioa. |
| `uprightReturnModel` | `uprightReturn` zer makina-eredutarako den baliozkoa adierazten duen ereduaren izena, ardatz birakari bat makina-eredu bakar batean idazten duen script baterako, adibidez `"FluidNC 4-axis"`. Beste edozein makinatan, motorrak `uprightReturn` adierazten ez duen script gisa irakurtzen du. Hori gabe, adierazpenak makina guztietan balio du. |
| `traverseAtAxisTop` | `true` balioak adierazten du scriptak, sekzio bakoitzean, erremintaren ardatza bere ibiltartearen goiko muturrera atzeratzen duela, gelditu egiten dela operadoreak puntaren altuera eta X/Y ibilbidea egiazta ditzan, lehen X/Y desplazamendua goiko mutur horretan egiten duela, eta ondoren programatutako hasierara jaisten dela hasiera-puntuaren zutabean. Orduan, postprozesatzean, lehen desplazamenduaren egiaztapenak lasaiera-altuera pieza gordinaren goialdearekin eta zutabe horretako pieza-euskarriekin bakarrik alderatzen du. Hori gabe, egiaztapenak lasaiera-altuera loturako pieza-euskarri bakoitzarekin alderatzen du. CamCraft-ekin datorren postprozesatzaile bati bakarrik onartzen zaio adierazpen hau: erabiltzailearen script propio bat adierazpen hori gabe irakurtzen da. Heidenhain Klartext postprozesatzaileak ezartzen du. |
| `manualToolChange` | Scriptak geldialdi bat idazten duen eskuzko erreminta-aldaketako moduen zerrenda, operadoreak erreminta-aldaketa bakoitza egiaztatu ahal izan dezan, adibidez `["manual-retract-top"]`. Moduak makinaren `tooling.tool_change` ezarpenekoak dira: `manual` eta `manual-retract-top`. Makinak scriptak zerrendatzen ez duen eskuzko modu bat adierazten badu, motorrak ukatu egiten du, postprozesatzailea eta makina izendatuz, edozein hook exekutatu aurretik. Modu bat zerrendatzen duen scriptak, gainera, bere gelditze-sekuentzia egiaztatu ez den makina bakoitza ukatu dezake, atzeratzea eta geldialdia makinaren parametroen araberakoak baitira. |
| `trunnionInverseKinematics` | `true` balioak adierazten du scriptak aldibereko 5 ardatzeko sekzio bat postprozesatzen duela RTCPrik gabeko AC mahai-mahai makina batean (`controller.rtcp: false`). Motorrak bloke bakoitza makinaren `X Y Z A C` koordenatuetara ebazten du (B 0 da), eta aitzinapen-bloke bakoitzari denboraren alderantzizko aitzinapena ematen dio `InverseTimeFeed` gisa (min^-1, G93 aginduarentzat; null desplazamendu azkar batean eta lehen kokatze-blokean). `FeedRate` balioak mm/min mantentzen du. Motorrak ukatu egiten ditu, mezuan izendatuz, arku bat, ziklo finko bat, ebakitzailearen konpentsazioa, haztapen-, hariztaketa-, soplete- edo zorrotada-erregistro bat, trunnion (bi aldeetatik eusten den mahai birakari okergarria) geometria osatugabea, eta adierazitako ibiltarte linealetik kanpo dagoen ebatzitako posizio bat. Hori gabe, scriptak fluxua aldatu gabe jasotzen du. |
| `trunnionDatum` | `true` balioak adierazten du script-ak loturaren trunnion-aren muntaketa irakurtzen duela (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, bakoitza `X Y Z` mm-tan) eta sekzioaren bloke bakoitza lan-datum horretatik idazten duela. PARAM bat falta bada, bere balio lehenetsia mantentzen da: makinaren fitxategiko `A.pivot`, zero balioko piezaren desplazamendua, datuma C plateraren zentroan. Hura gabe, motorrak errefusatu egiten du hiruretako bat adierazten duen sekzioa, eta mezuan haren izena aipatzen du. Salbuespena da `trunnionInverseKinematics` iraganaldiak postprozesatzen duen aldibereko sekzio bat. |
| `lineEnding` | `"lf"` (lehenetsia) edo `"crlf"`: programaren lerro bakoitzaren amaiera. Motorrak `onClose` ondoren irakurtzen du; beraz, `onOpen` funtzioak ezar dezake deklaratutako aukera batetik abiatuta. Beste balioak errefusatu egiten dira, eta mezuan haien izena aipatzen da. |
| `linearizeArcs` | `true` balioak arku-erregistro bakoitza korda zuzen gisa idazten du `onLinear` bidez, G2/G3 ez duen kontrol batentzat. Kordaren sagita `chordTolerance` da (mm, 0.01 adierazten ez denean). Motorrak biak `onOpen` ondoren irakurtzen ditu; zenbaki positiboa ez den `chordTolerance` bat errefusatu egiten da, eta mezuan haren izena aipatzen da. |
| `explains` | `"paren"` edo `"semi"`. Postprozesatzaileak `explain(...)` erantsi behar die bere blokeei. |
| `commentMax` | Azalpen-iruzkinaren gehieneko luzera, mugatzaileak barne; lehenetsia 60. Explain aktibatuta dagoenean, 8 eta 255 arteko zenbaki oso bat izan behar du. |
| `explainWords` | Aukerako dialekto-esanahiak: testua, `""` esanahi bat ez idazteko, edo `{said: "...", takes: "S"}` balio-hitz bat sartzeko. |
| `explainTool` | `"station-offset"` erabili T0101 bezalako torno-erremintaren hitzetarako; bestela, erabili erreminten interpretazio partekatua. |
| `declaredOptions` | Ostalariak erakusten dituen eta CLI, MCP eta script-en bidez onartzen diren aukera tipodunak. Ikus behean. |
| `wireEdm` | Hari-sekzioak inplementatzen ditu, haien EDM baldintza barne. |
| `floatingTapping` | Esplizituki eskatutako euskarri flotatzaileko hariztaketa inplementatzen du. Ez du hariztaketa zurruna hariztaketa flotatzaile bihurtzen. |
| `tapChipBreak` | Txirbil-hausteko hariztaketaren (`Q` zero baino handiagoa duen hariztatze-ziklo bat) etenkako urratsa idazten du ardatz nagusia eta aitzinapena sinkronizatuta mantentzen dituen ziklo batean, edo errefusatu egiten du, eta mezuan haren izena aipatzen du. Hura gabe, txirbil-hausteko hariztaketa errefusatu egiten da. Fanuc postprozesatzaileak soilik ezartzen du: `Q` hitza `G84` blokean, `M29 S` ondoren, bere **Rigid tap M29 before G84** aukera aktibatuta dagoela. |
| `fineBoring` | Mandrinaketa fineko ziklo bat inplementatzen du, neurtutako alboko desplazamenduarekin. |
| `millSpindleReverse` | M04 inplementatzen du ezkerretara ebakitzen duen fresaketa-erreminta batentzat. |
| `leftHandTapping` | `TapHand left` irakurtzen du eta ezkerreko hariztatze-ziklo bat idazten du (G74, M04 aginduaren pean, Haas postprozesatzailean). Hura gabe, ezkerreko hariztatzeko ardatza errefusatu egiten da. |
| `wcsRotation` | WCSaren biraketa kontrolaren aldetik inplementatzen du. Makinak ere koordenatuen biraketaren euskarria adierazi behar du. |
| `toolChangeMacros` | Aukerako `{before: "...", after: "..."}` NC kateak, lehen erreminta-aldaketaren eta erreminta-zenbaki desberdin bakoitzaren inguruan. Errepikatutako erreminta-zenbakiek ere hook-a deitzen dute. |

Definitu `workOffsetName(n)` interfazean kontrolak `n` desplazamendu indexatuari ematen dion izena erakusteko. Bistaratze-laguntzaile bat da, ez mugimenduaren hook bat. Pieza ardatz nagusian duen lotura batek sekzio bakoitza bere erremintaren mahaiko estazioaren lan-desplazamenduan postprozesatzen du, ez loturaren lan-desplazamenduaren posizioan. Biratutako lan-desplazamenduaren errefusatze-mezuak estazio-hitz hori aipatzen du. NC simulazioak gauza bera egiten du pieza ardatz nagusian duen lotura aktibo batekin: estazio-hitz bat adierazten duen programa errefusatu egiten da, eta mezuan izenak aipatzen dira (hitza, mahaiko erreminta eta lotura; deitzaileak emandako jatorri batek ez du errefusatzea kentzen), eta erabiltzen ari den estazio batek ere adierazten ez duen hitza bat ez datorrelako errefusatzen da, estazio-hitzak aipatzen dituen mezu batekin. Postprozesatzaileak sekzio hori XZ meridianoan jartzen du eta `+X` estazio bat ispilatzen du, eta simulazioaren koordenatu-markoak ezin du hori alderantzikatu. Postprozesatutako G kodea ez da aldatzen. Pieza ardatz nagusian duen lotura batean biratutako lan-desplazamendu bat errefusatu egiten da, arrazoia adierazita: mahaiko estazioaren sekzioa piezaren posizioa da mahaiko erremintatik ikusita, eta ez du WCS biraketarik. NC simulazioak biratutako WCS bat ere errefusatzen du, WCS elkarzut bat soilik mapatzen duelako (jatorri bat eta ardatzaren zeinu bat, biraketarik gabe).

Deklaratu gabeko `serves` batek ez du plasma- edo EDM-lanik onartzen. Beste makinetan, aplikazioak egiaztatzen du, gainera, postprozesatzaileak fresaketa- edo torneaketa-dialekto bat erabiltzen duen.

`declaredOptions` sarrera bakoitzak `type` bat eta harekin bat datorren `default` bat ditu. Motak hauek dira: `boolean`, `integer`, `number`, `string` eta `enum`. Aukerako eremuak hauek dira: `title`, `description`, `group`, `min` eta `max`. Enum batek hutsik ez dagoen `choices` eremua behar du: kateak edo `{id, title}` objektuak. Adibidez: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprozesatzaileak ebatzitako balioa `postOptions.pauses` gisa irakurtzen du. Ostalariaren aukera-izenak erreserbatuta daude, besteak beste `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` eta `BetweenSetups`.

## Hook-en ordena eta argumentuak

Hasieratzeak script-a kargatzen du, aukerak eta onartutako koordenatu-transformazioak balioztatzen ditu, eta gero `machine`, `program`, `programTools` eta `postOptions` argitaratzen ditu. `onOpen()` behin deitzen du. Gero, erregistroak fluxuaren ordenan exekutatzen dira. Taulak gertaerak deskribatzen ditu; ez du eskatzen errenkada guztiak deitzea. `onClose()` behin exekutatzen da azken erregistroaren ondoren.

| Gertaera | Hook-ak eta argumentuak |
|---|---|
| Programaren hasiera | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. `SpindleSpeed` parametro batek gero `onSpindleSpeed()` deitzen du, argumenturik gabe. |
| `TOOL` | `onToolChange(number, name)`, erreminta-aldaketako edozein makroren barruan. |
| Sekzioen mugak | `onSection()` eta `onSectionEnd()`. Etiketa ez da argumentu bat. |
| Mugimendua | Lehenik `onCommand(name)`: `Rapid`, `Linear` edo `Circular`; gero `onRapid()`, `onLinear()` edo `onCircular()`. Murgiltze-mugimendu batek `onPlunge()` erabiltzen du definituta badago, bestela `onLinear()`. |
| Zikloa | `onCommand("Drilling")`, gero `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` geldialdia positiboa denean, eta `onCycleEnd()`. |
| Abisua | `onComment(text)`. Zenbatutako abisu izaten jarraitzen du, hook-ak ezer idazten ez badu ere. |
| Konpentsazioa | `onRadiusCompensation(side)`, non aldea `left`, `right` edo `off` den. |
| Hariztaketa-zikloaren mugak | `onThreadCycle()` eta `onThreadCycleEnd()`. Mugimendu-iraganaldi esplizituak ondoren datoz hala ere; ziklo natiboa erabiltzen duen postprozesatzaile batek berak iragazi behar ditu iraganaldi horiek. |
| Piezen maneiua | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Neurketa-eskaera | `onProbe()`. Hau haztatze-mugimendutik bereizita dago. |
| Haztatze-mugimendua eta emaitza | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plasma-goiburua eta soplete | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Marka | `onMark()`: marka bakar bat azken mugimendu-erregistroa amaitu den puntuan, `MARK<ms>` adierazten duen `PLASMA` goiburu baten pean. `properties.MarkDwell` denbora da, segundotan. `properties.MarkHead` propietatearen balioa `torch` edo `marker` da; `marker` bada, `machine.markingHead` objektuak `dx`, `dy` (mm), `on` eta `off` ematen ditu, edo `null` da makinaren fitxategiak markatze-bururik adierazten ez duenean. Motorrak `MARK` errefusatzen du script-ak `onMark` ez duenean, goiburu batek ere geldialdia adierazten ez duenean, edo soplete piztuta dagoenean. |
| Plasmaren THC blokeoa | `onThcOff()` funtzioak altuera-kontrolaren blokeoa hasten du bere lehen mugimenduaren aurretik. `onThcOn()` funtzioak blokeoa amaitzen du bere azken mugimenduaren ondoren. Hook batek ere ez du argumenturik hartzen. |
| Plasma-sopletearen geldialdia | `onTorchDwell(seconds)`: piztutako soplete geldirik geratzen da `seconds` denboran (0.001 eta 60 artean) azken mugimendu-erregistroa amaitu den puntuan - izkin zorrotz batean izkinen arauak egiten duen geldialdia. Motorrak `DWELL` errefusatzen du script-ak `onTorchDwell` ez duenean edo soplete bat ere piztuta ez dagoenean. |
| Plasmaren izendun seinalea | `onSignalOn()` funtzioak seinalea hasten du bere lehen mugimenduaren aurretik. `onSignalOff()` funtzioak amaitu egiten du bere azken mugimenduaren ondoren. Hook batek ere ez du argumenturik hartzen; izena `properties.Signal` propietatean dago. |
| Ur-zorrotaren zorrotada | `onJetOn()` eta `onJetOff()`: zorrotada hurrengo mugimendu-erregistroaren aurretik irekitzen da eta aurrekoaren ondoren ixten da, sekzioaren `WATERJET` goiburuaren pean. |
| Programaren amaiera | `onClose()` |

`onCommand` funtzioak itzultzen duen `false` literalak soilik iragazten du mugimendu edo ziklo hori. Motorrak iragazitako erregistroak zenbatu eta trazan erakusten ditu. Iragazitako mugimendu batek ez du motorraren posizioa mugitzen: hurrengo erregistroa programak idatzi duen azken puntuan hasten da. Iragazitako ziklo batek hala ere hurrengo katea zuloan hasten du (X, Y, R). Iragazitako erregistro bat duen programa osatugabea da. Aplikazioak errefusatu egiten du eta ez du fitxategirik idazten; errefusatze-mezuak kopurua eta postprozesatzailearen `message()` bakoitza ematen ditu. `post` tresnak ere errefusatu egiten du, `--allow-swallowed` ematen ez baduzu. Bizi-zikloko hook-ek, haztatze- eta soplete-gertaerak barne, `onCommand` saihesten dute. Hook gehienak falta daitezke, baina motorrak errefusatu egiten du konpentsaziorako, haztatze babesturako edo soplete-kontrolerako hook-ak falta izatea erregistro horiek agertzen direnean. THC blokeoek eta izendun seinaleek beren bikotearen bi hook-ak eta piztutako soplete bat behar dituzte. Onartzen ez den beste edozein portaerak `message()` deitu behar du, arrazoi argi batekin.

## Sarrerako erregistroak

`.cnc` fluxua `; HSMW-CNC v1` goiburuarekin hasten da. Goiburu hori gabe, analizatzaileak `.cl` formatu zaharra onartzen du. Geometriak mikrometro osoak erabiltzen ditu; aitzinapenek mm/min bider 1000 erabiltzen dute; ardatz birakarien hitzek miligraduak erabiltzen dituzte. Hook-ek milimetroak, mm/min, graduak eta segundoak jasotzen dituzte. Analizatzaileak ziklo-markatzaile zaharrak programaren ordenara normalizatzen ditu, trazarako erregistro-indizeak esleitu aurretik.

| Erregistroa | Edukia |
|---|---|
| `PARAM name value` | Izendun balioa; kateek zuriuneak izan ditzakete. Idazleak balio errealak sei hamartarrekin idazten ditu. |
| `WARN text` | Egiaztapen-abisua, zenbatu eta `onComment` funtzioari pasatzen zaiona. |
| `TOOL number name` | Liburutegiko erreminta-zenbakia (1etik hasita) eta haren izena. |
| `SECTION label` / `ENDSECTION` | Eragiketaren mugak. |
| `Rapid X i Y i Z i` | Desplazamendu azkarraren amaiera-puntu absolutua. |
| `Feed X i Y i Z i F i` | Aitzinapen-mugimenduaren amaiera-puntu absolutua eta aitzinapena. |
| `Plunge X i Y i Z i F i` | Murgiltzearen amaiera-puntu absolutua eta aitzinapena. |
| `Arc CW` edo `Arc CCW`, eta ondoren XYZ/F eta zentroaren bi hitz | `I J` hitzek XY hautatzen dute, `I K` hitzek XZ eta `J K` hitzek YZ. Zentroak absolutuak dira, propietatearen izena `IJKIncrement` izan arren. |
| Mugimenduaren atzizkia `A i B i C i` | Aginduzko erreminta-angeluak. Hauek punta kokatzen dute; ez dute biraketa-puntuaren konpentsaziorik esan nahi. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Ziklo finkoa. R atzeratze-altuera da, ENTRY sarrera-altuera, Q etenkako urratsa, P geldialdia milisegundotan eta AT katearen aingura-puntua. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Aktibatu edo ezeztatu konpentsazioa hurrengo mugimenduan. WEAR gabe, ondorengo ibilbidea piezaren ingerada da; WEAR erabilita, fresaren zentroaren ibilbidea da. |
| `THREAD …` / `THREAD END` | Hariztaketa-ziklo natiboaren deskribapena, iraganaldi esplizituak inguratzen dituena (haien aurretik eta ondoren idazten da). Nahitaezko hitzak behean zerrendatzen dira. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Piezen maneiua; transferentzia-estazioak 1etik hasita zenbatzen dira. |
| `PROBE i` | Neurketa-perdoiaren eskaera. |
| `GUARD x y z F feed` | Haztagailuaren posizionamendu babestua, kontaktuan gelditzen dena. |
| `TOUCH x y z EXPECT x y z F feed M index` | Haztagailuaren helburua, espero den ukitze-puntua, aitzinapena eta neurketa-indizea. Erabili `-` neurketarik ez dagoenean. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Haztagailuaren ukitze batetik atzera egiteko mugimendu inkrementala, espero den amaiera-puntua eta aitzinapena. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Haztagailuaren emaitza: ezarri n desplazamendua (0–5) edo berretsi soilik. Errepikatu AXIS taldeak neurtutako ardatzetarako. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Sekzioaren ebakiaren zabalera, altuerak, atzerapena, konpentsazioa eta aitzinapen modua. Adierazi gabeko altuerak eta atzerapena kontrolagailuaren automatizazioaren esku geratzen dira. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, aukeran `PARENTid SMALLfactor` | Hasi ingerada bat; SMALL aitzinapen-faktore bat da, bider 1000. |
| `TORCH OFF Cid` | Amaitu ingerada bera. Ez da desplazamendu azkarrik onartzen soplete piztuta dagoen bitartean. |
| `MARK` | Marka bakar bat (zentro-puntzoi bat) aurreko mugimendu-erregistroaren amaieran. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Plasma-zuziaren altueraren blokeoa eta izendun seinaleak. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Ur-zorrotadako sekzio baten goiburua, bere `SECTION` aurretik. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Ireki edo itxi zorrotada ingerada baterako. |
| `START X i Y i Z i` / `END` | Formatu zaharreko posizio-markatzaileak; hook-ik deitu gabe kontsumitzen dira. |

Ziklo motak hauek dira: `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` eta `FINEBORE`. Analizatzaileak elkartutako edo bereizitako gako-hitzak ere onartzen ditu, hala nola `X1000`, `X 1000`, `X:1000` edo `X=1000`. Hari-erregistroek `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND` behar dituzte; aukerako banderak `ALT 1`, `REP 1`, `DIP 1` eta `AIR 1` dira (zikloaren abiadura handiko sartze-higidura materialik gabeko hutsunean egiten da). LEAD milimetrotan emandako balio hamartarra da; ANGLE gradutan dago. Gainerako geometria-hitzak mikrometrotan daude. HAND `right` edo `left` da.

## Hook-ek erabil ditzaketen propietateak

`properties` objektuak (`W` ere bai) metatutako parametroak eta uneko erregistroaren balioak ditu. Egiaztatu aukerako balioak erabili aurretik. Falta diren ardatz birakarien hitzak ez daude; ez dira zero. Kendu `OriginX/Y/Z` posizio absolutuei piezaren zero-puntuarekiko irteera lortzeko. Ez kendu jatorria balio inkrementalei. Motorrak deklaratutako WCS eta makina-ardatzen transformazioak hook-en aurretik aplikatzen ditu.

| Propietateak | Esanahia |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Erregistroaren aurreko puntua eta haren amaiera-puntua, mm-tan. Zikloetan, XYZ zentroaren XY eta hondoaren Z dira. |
| `A`, `B`, `C` | Aukerako agindutako angeluak, gradutan. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Zentro absolutuaren objektua: `{I,J}`, `{I,K}` edo `{J,K}`; planoa: `XY`, `XZ`, `YZ`; noranzkoa: `CW` edo `CCW`. |
| `FeedRate` | Aitzinapena, mm/min-tan. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Erremintaren identitatea eta geometria. Izkinako erradioa positiboa denean bakarrik sartzen da. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; aukerako `reverse` ardatz nagusiaren eskaerak; aukerako `radial` erreminta motordunaren lana. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Zero-puntuaren indizea edo formatu zaharreko G hitza, eta loturaren jatorria mm-tan. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Pieza gordinaren mugak eta torneaketako ekortze-erradioa, mm-tan. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Irauli diren X/Y letrak; WCSaren yaw angelua gradutan; biraketa modua `bake` edo `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Hozgarri-eskaera, sekzio-amaierako ekintza eta, lotura-aldaketa baterako, hurrengo loturaren izena. Adierazi gabeko hozgarriak flood (ugaria) esan nahi du; adierazi gabeko ekintzak, jarraitu. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Sekzioaren altuerak, mm-tan. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitatea eta iruzkinak; tornuko 1–9 orientazioak erremintaren punta biribilduaren kontrol-puntua ere definitzen du, dagokien torneaketa-sekzioetan. |
| `command` | Mugimenduaren edo bizi-zikloko gertaeraren izena. |
| `Advance`; `From`, `To`; `Tolerance` | Kargaren aitzinatzea mm-tan, transferentzia-estazioak, neurketaren tolerantzia mm-tan. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Aldea, erradioa mm-tan, eta `control` edo `wear`. |
| `CycleType`, `TappingMode` | Zikloaren asmoa; FLOATINGTAP `TAP` bihurtzen da `floating` balioarekin; hariztatzeko ardatzaren TAP zikloak, berriz, `rigid` erabiltzen du. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Zikloaren atzeratze- eta sarrera-altuerak, peck sakonera mm-tan, geldialdia segundotan, aitzinapena; formatu zaharreko zikloaren aitzinapena null izan daiteke. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Zabaldutako katearen aitzinapena eta Z baxuena; mandrinaketa finaren alboko desplazamendua. Eskuragarri ez daudenean, null izan daitezke. |
| `LinearMovementIncludeOpts` | `{L:[1]}` murgiltzeetarako. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Hari-zikloaren amaiera-puntua eta kotak. Angeluak gradutan daude; luzerak, mm-tan. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Hari-zikloaren balio boolearrak. Aurreko PARAM batek ChipBreakDips ere izenda dezake. |
| `SetWorkOffset` | Haztagailuaren emaitzaren helburua: **0-tik hasia**, 0–5 G54–G59 balioetarako; -1 balioak ez du bat ere ezartzen. Hau WorkOffset-en desberdina da. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Haztagailuaren ukitzearen disparo-puntu nominala mm-tan, haztatzeko aitzinapena mm/min-tan eta neurketaren indizea (-1 bat ere ez bada). Haztagailuaren babesak ere Feed erabiltzen du. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Haztagailuaren atzeratzearen atzera-egite inkrementala mm-tan. Haren EXPECT puntuak motorraren posizioa eguneratzen du. |
| `Axes` | Haztagailuaren emaitzen array-a, `{Axis, Expected, Measures}` elementuekin: ardatzaren letra, espero den koordenatua mm-tan eta neurketa-indizeak. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Ebakiaren zabalera mm-tan; `control`/`computer`; aukerako altuerak mm-tan eta atzerapena segundotan; `auto`/`stated`; alderantzizko noranzkoa. ENDSECTION-en garbitzen dira. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Zuziaren ingeradaren id-a, `outer`/`inner`/`open`, aukerako ingerada gurasoa eta aitzinapen-faktorea. |
| `EdmCondition`, `WireSide` | Hariaren baldintzaren id-a eta `die`/`punch` iruzkina. Hariaren mugimenduek hari-zentroaren ibilbidea deskribatzen dute. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Murgiltze bidezko EDMaren baldintza, elektrodoa hartzeko balioa mm-tan, orbita mota eta erradioa. Murgiltze bidezko EDMaren egungo postprozesatzaileak orbita ukatzen du. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Konikotasuna gradutan, goiko gidaren desplazamenduak mm-tan, edo 4 ardatzeko parekatzearen deskribapena. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Angelu-hitzen bidezko konikotasuna: `angle`, `mitre`/`cone`, programatutako planoaren Z, angelu zeinuduna. Hauek U/V ordezkatzen dituzte, dagokionean. |

## Aldagai globalak eta preludioko funtzio laguntzaileak

`currentPosition` uneko mugimendu-erregistroaren aurreko `{X,Y,Z}` posizioa da. `program` objektuak `{number, numbered, comment}` ditu; `programNumber` zenbaki bera da. Lehenetsitako zenbakia 1 da; lehenetsitako iruzkina hutsik dago. `programTools` goiburuetarako `{number, name, diameter, kind}` elementuen array bat da. `postOptions` objektuak ostalariaren aukerak eta deklaratutako aukeren balio ebatziak ditu. Erabili `postOptions.Units` (lehenetsita `mm`) programaren unitaterako. Hazbetetan emandako irteerarako, zatitu luzerak eta aitzinapenak 25.4 balioaz eta idatzi unitate modua mugimenduaren aurretik. `machine.units` propietateak makina-fitxategiaren beraren unitateak deskribatzen ditu.

`machine` objektuak hauek ematen ditu: izena/modeloa, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` eta `safeRetractZ`. Makina mota eta EDMari buruzko datuak dagokionean sartzen dira. Atzeratze-altuera ezezaguna null da. Ez pentsatu inoiz makinaren Z0 posizioa arriskurik gabekoa denik. RTCP irteerak makinaren geometriak hori onartzea behar du.

| Funtzio laguntzailea | Portaera |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Zain dagoen lerro bati eransten dio. writeWord-ek null, undefined eta kate hutsak baztertzen ditu. |
| `writeln(s)` | Eransten du, eta zain dagoen lerro ez-hutsa irteerara bidaltzen du. |
| `writeBlock(...parts)` | Zain dagoen lerroa irteerara bidaltzen du, zati ez-hutsak zuriuneekin elkartzen ditu eta bloke bat idazten du. |
| `writeAddress(letter, value, dp)` | Letra bat eta formatatutako zenbaki bat eransten ditu; null/undefined balioak baztertzen ditu. Ez du zuriunerik gehitzen. |
| `writeComment(s)` | Parentesiak idazten ditu; barruko parentesiak eta kontrol-karaktereak zuriuneekin ordezkatzen ditu. |
| `writeBlankLine()`; `linesWritten()` | Lerro huts bat idazten du; zain dagoena irteerara bidaltzen du eta irteerako lerro kopurua itzultzen du. |
| `getProperty(k)`; `setProperty(k,v)` | Irakurri edo aldatu uneko propietateen objektua. |
| `message(s)` | Abisu bat gehitzen du. Ez du NC testurik idazten, eta aplikazioaren idazketa blokeatzen du. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Hamartar finkoak, amaierako zeroak kenduta; lehenetsita 3 hamartar. Baliogabeko zenbakiak `"0"` bihurtzen dira; balidatu lehenik. Funtzio hauek ez dituzte unitateak bihurtzen. |
| `formatFeed(v)` | Aitzinapen positibo eta finitu bat zenbaki oso batera biribiltzen du; balio baliogabeak edo ez-positiboak `"0"` bihurtzen dira. |
| `setLanguageVersion(v)` | Onartzen da, eta ez da kontuan hartzen. |
| `explain(...words)` | Azalpen-iruzkina, edo testu hutsa Explain desaktibatuta dagoenean. Array bat ere onartzen du. Postprozesatzaileak erantsi egin behar du. |
| `rotaryRate(letter)` | Makinaren ardatz birakariaren aitzinapen-muga, gradu/min-tan; halakorik ezean, abiadura handiko desplazamenduaren muga erabiltzen da; 0 adierazi gabe dagoenean. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Aitzinapena mugatzen du, mm-tan emandako luzera linealetik eta `[degrees, degrees/min]` bikoteetatik abiatuta. Modua `composite` edo `path` da. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | `{feed,capped}` edo `{refuse:text}` itzultzen du, postprozesatzaileak idatzitako geometriarako. prev-ek aurreko angeluak gordetzen ditu; urratsak eta jatorriak irteeraren biribiltzea deskribatzen dute. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Biribildutako aitzinapena berriro irakurtzen du mm/min-tan; modu kontserbadorean biribildutako F hitz mugatua sortzen du, edo testu hutsa balio erabilgarri minimoaren azpitik. |

Motorrarenak dira `OUT` irteera-bufferra, zain dagoen `LINE` eta `MESSAGES` abisuen array-a. Erabili funtzio laguntzaileak, buffer horiek zuzenean aldatu beharrean. Lehenetsitako `onComment` funtzioak testua errepikatzen du. Piezaren lehenetsitako hook-ek iruzkinak idazten dituzte; lehenetsitako `onProbe` funtzioak tolerantzia iruzkin gisa idazten du. Lehenetsitako horiek ez dute inplementatzen ez elikagailurik, ez estazio arteko transferentziarik, ez neurketa-protokolorik.

Ez egon denboraren edo ausazkotasunaren mende. Sarrera berdinak irteera berdina sortu behar du. Hook-ek aurrekontu mugatuak dituzte begiztetarako, errekurtsiorako, pilarako eta irteerarako. Muga bat gainditzea errore bat da, ez programa partzial bat argitaratzeko baimena.

## Ukapenak: kausa eta zuzenketa

Aplikazioak dokumentua egiaztatzen du postprozesatzaile bat exekutatu aurretik. Motorraren edozein abisu ere ukatu egiten du. Ukatzen duenean, lehendik dagoen irteera-fitxategia aldatu gabe uzten du. Tresna autonomoak abisuekiko portaera desberdina du, behean deskribatua. Mezuek eragiketaren, loturaren, makinaren edo postprozesatzailearen izena izan dezakete taula honetako testuaren aurretik. Irakurri izen horiek eragindako ezarpena aurkitzeko.

| Mezuaren testua edo hitz bereizgarriak | Kausa eta zuzenketa |
|---|---|
| `no operations to post` / `every operation is suppressed` | Sortu eragiketa bat edo sartu bat programan. |
| `fix the tool before posting` | Erreminta falta da edo ez da egokia. Hautatu baliozko erreminta bat erreminta-ibilbidea sortu aurretik. |
| `no toolpath yet - generate it first` | Sortu izendatutako eragiketaren erreminta-ibilbidea. |
| `inputs moved since generation - regenerate before posting` | Sarrera bat aldatu da. Sortu berriro eragiketaren erreminta-ibilbidea, eta egiaztatu eragiketa. |
| `post blocked -` eta ondoren egiaztapen-arazoak | Konpondu izendatutako arazoa: erremintak piezan nahi gabe egindako ebaketa, talka, muga, piezaren lotura, berrikuspena edo muntaketa. Ikus [Ukapen bat irakurtzea](@/guide/reference/refusals.md). |
| Makina mota eta postprozesatzailea ez datoz bat; `serves` | Hautatu benetako makina motarako postprozesatzaile bat. Postprozesatzaile pertsonalizatu batek inplementatzen dituen motak adierazi behar ditu. |
| Programaren unitatea / `programUnits` | Hautatu onartutako programa-unitate bat, edo unitate horretarako probatutako postprozesatzaile bat. |
| `EndUnits` / `endUnits` | Kendu eskatutako amaierako unitate-aldaketa, edo erabili hori inplementatzen duen postprozesatzaile bat. |
| `Explain G-code is on` | Desgaitu Explain edo inplementatu onartutako iruzkin-forma bat. Zuzendu baliogabeko commentMax edo azalpen-taula. |
| `does not declare coolantModes` | Erabili Flood, edo eskatutako hozgarria irakurtzen duen postprozesatzaile bat. Makinaren hozgarri-kode bat falta bada, hori ere zuzendu behar da. |
| `does not declare afterModes` | Erabili Continue, hautatu Between setups modu egoki bat, edo erabili beharrezko geldialdia edo makina-jatorrira itzulera idazten duen postprozesatzaile bat. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` edo `millSpindleReverse` | Postprozesatzaileak ezin du adierazi eskatutako ardatz nagusiaren edo hariaren portaera. Hautatu hori onartzen duen probatutako postprozesatzaile bat; ez mugatu bandera bat gehitzera, hori bakarrik ez baita nahikoa. |
| `floatingTapping is not declared` / mandrinaketa finaren desplazamendua edo gaitasuna | Erabili ziklo hori inplementatzen duen postprozesatzaile bat. Mandrinaketa finerako, egiaztatu sortutako alboko desplazamendua. Fanuc postprozesatzaileak `G76` `Q` balioarekin idazten du soilik makina-fitxategiak `spindle.orientation: true` eta `spindle.fine_bore_shift` adierazten dituenean (`+X`, `-X`, `+Y` edo `-Y`, kontrolaren 5101 zenbakiko parametroak ezartzen duen bezala) eta eragiketaren desplazamendua noranzko horretan dagoenean. |
| `does not declare tapChipBreak` | Erabili Fanuc postprozesatzailea bere **Rigid tap M29 before G84** aukera aktibatuta, edo aukeratu hariztatzeko ardatzaren ziklo arrunta. Ez gehitu bandera soilik: kontrolak ardatz nagusia eta aitzinapena sinkronizatuta mantendu behar ditu hariztatzeko ardatza ateratzen den bitartean. |
| `work offset … is not a work offset number` | Ezarri 1 eta 1000 arteko zero-puntu zenbaki oso bat, postprozesatzailearen mugaren barruan. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Hautatu kontrolak/postprozesatzaileak onartzen duen zero-puntu bat, edo erabili hori onartzen duen postprozesatzaile bat. |
| `axisInversion` / `probeAxisInversion` / alderantzikatutako ardatzaren ukapena | Erabili benetako ardatz-konfiguraziorako probatutako postprozesatzaile bat. Zuzendu onartzen ez den makina-ardatzaren definizioa. |
| `WcsRotation Control` / `wcsRotation` | Erabili Bake into XY, edo onartutako kontrolagailu eta postprozesatzaile bat. Kontrolaren biraketa ezin da alderantzikatutako ardatzekin konbinatu. |
| `on a rotated work offset is not supported` | Erabili biratu gabeko lotura bat izendatutako portaerarako: haztaketa, EDM, hariztaketa, erreminta motorduna, ardatz birakaria edo XY ez den arkua. |
| `does not define onRadiusCompensation` | Erabili ordenagailuko konpentsazioa, edo inplementatu kontrolaren konpentsazio-hook-ak eta sarrera- eta irteera-mugimendu seguruak. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` edo `onProbeResult` | Erabili beharrezko haztaketa babestuaren protokoloa duen postprozesatzaile bat. Aitzinapen-mugimendu arrunt bat ez da ordezko segurua. |
| `wireEdm` / `does not serve a sinker EDM` | Hautatu EDM postprozesatzaile zuzena eta eman haren makinaren baldintza- eta kode-datuak. |
| Zuziaren, goiburuaren edo ingeradaren abisua | Zuzendu fluxua: goiburu bakarra, bat datozen ON/OFF id-ak, abiadura handiko desplazamendurik ez zuzia piztuta dagoen bitartean, eta zuzi piztuta bat ere ez sekzioaren edo programaren amaieran. Inplementatu zuziaren bi hook-ak. |
| `post blocked - … warning(s)` | Ikuskatu abisu guztiak, fluxuko WARN-ak eta script-aren message deiak barne. Zuzendu kausa eta exekutatu berriro postprozesatzailea. |
| `post engine:` / script-errorea / analisi-errorea | Zuzendu izendatutako iturburu-lerroa, sarrera-erregistroa, aukera edo makina-datua. |
| `post output line limit exceeded` / begizta- edo errekurtsio-muga | Kendu kontrolik gabeko hedapena edo errekurtsioa. Ez erabili irteera partzial bat. |

Postprozesatzaileek kontrolagailuaren muga espezifikoak ere uka ditzakete: biraketa-abiadura, atzeratze segurua, lasaiera, ziklo finkoaren aitzinapena, hariztaketa egiteko gaitasuna edo EDM baldintza. Erabili izendatutako datua makina edo eragiketa zuzentzeko. Mantendu ukapena kontrolagailuaren portaera berretsi gabe dagoen bitartean.

## Exekutatu postprozesatzaile bat bere kabuz

Iturburu-kodearen kopia batetik, konpilatu tresna independentea bakarrik:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Instalatutako bertsioek zuzenean dei dezakete `post` (`post.exe` Windows-en). Gehitu `--machine path/to/machine.mch` makinaren datuak emateko. Gehitu `--option key=value`, behin baino gehiagotan erabil daitekeena, deklaratutako aukeretarako; tresnak gakoa, mota eta tartea balioztatzen ditu. `--units` aukerak `mm` edo `inch` bakarrik onartzen du. `--program <n>` aukerak O hitzaren programa-zenbakia ezartzen du (1 eta 99999 artean), eta `--comment <text>` aukerak O hitzaren lerroko programa-iruzkina. Adibidez, `--option airTest=true` aukerak Haas air-test programa bat ematen du. Posizio bidezko hiru bide-izenak beti dira script-a, sarrerako fluxua eta irteerako programa.

Irakurri `example.nc`, abisuen zerrenda eta `trace.txt`. Arrastoaren bloke batek sarrerako erregistroa eta hark sortutako lerroak adierazten ditu. Iragazitako erregistro batek `(no output)` dio; goiburuko eta amaierako blokeek ez dute erregistro-indizerik. JavaScript diagnostikoek `user.cps` identifikatzen dute, 1etik hasten diren iturburu-posizioekin.

**Tresna honek ez du dokumentuaren egiaztapen-atea exekutatzen.** Irteera idazten du eta arrakasta itzultzen du, motorrak abisuak ematen dituenean ere. Salbuespen bat dago: `onCommand` funtzioak erregistro bat iragazi duenean, tresnak ez du programarik idazten eta hutsegitea itzultzen du. `--allow-swallowed` aukerak programa osatugabea idazten du; irentsitako mugimendu bat azken idatzitako puntuan geratzen da oraindik, eta irentsitako ziklo bat zuloan hasten da oraindik. Abisuak stderr-era doaz, edo `--log` ematen denean hartara, hutsegite horretan ere bai, eta arrastoa ere idazten da. Erregistro-fitxategia abisuak daudenean bakarrik idazten da, beraz, erregistro zahar bat zaharkituta egon daiteke; erabili bide-izen berriak exekuzio bakoitzean. Analisi-, script-, aukera- eta fitxategi-erroreek hutsegitea itzultzen dute. Tresnak programa, erregistroa eta arrastoa helburuaren ondoko aldi baterako fitxategi batean idazten ditu, eta gero helburuaren gainera aldatzen du izena. Idazketa batek huts egiten badu, erroreak fitxategia izendatzen du, eta bide-izen horretan jada zegoen programa zegoen bezala geratzen da: ez da erdizka idatzitako programarik geratzen haren izenpean. Ez bidali arazketa-irteera hau makina batera egiaztatutako programa gisa.

## Adibide txiki osoa

Postprozesatzaile honek testu-arrasto bat sortzen du, ez exekuta daitekeen G kodea. Nahita ukatzen ditu gainerako mugimendu mota guztiak, onartzen ez den erregistro bat ikusgai gera dadin. Gorde `example.cps` izenarekin:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Gorde hau `example.cnc` izenarekin eta exekutatu goiko komandoa:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Irteera zehazki lau lerro hauek dira, bakoitza lerro-jauzi batekin amaitzen dela:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
