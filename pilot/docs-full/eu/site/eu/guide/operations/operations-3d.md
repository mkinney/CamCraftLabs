+++
title = "3D fresaketa-eragiketak"
description = "Atal bat 3D fresaketa mota bakoitzeko: zertarako den, haren ezarpen nagusiak eta balio lehenetsiak, zer hautatzen duen, eta gehien aurkituko dituzun ukapenak."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri hau [eragiketen](@/guide/operations/_index.md) zintako **Milling 3D** taldeko moten erreferentzia da: 3D Pocket, 3D Finish (akabera) eta Deburr (bizarrak kendu). Fitxei berei buruz eta klik batek zer hautatzen duen jakiteko, ikus orri hori; ukapen batek oro har zer esan nahi duen jakiteko, ikus [Ukapen bat irakurtzea](@/guide/reference/refusals.md).

Luzerak mm-tan daude (hazbetetan, hazbetetako dokumentu batean), eta aitzinapenak mm/min-tan (in/min). Beheko balio lehenetsiak dira sortu berri den eragiketa batek hasieran dituenak: aitzinapena 1200, murgiltze-aitzinapena 300, aldeko fresaketa aktibatuta, lasaiera-altuera pieza gordinaren goialdetik 25 gorago, goiko muga ereduaren goialdean, beheko muga ereduaren behealdean, iraganaldi-sakonera 5 eta iraganaldi-zabalera 3. Mota aldatu zaion eragiketa batek lehendik zituen zenbakiak mantentzen ditu. Erreminta batekin sortutako 3D Pocket berri batek sarrera-helizearen tamaina erremintaren erradioa bider 0.4 gisa ezartzen du, 0.01 mm-ra biribilduta eta erremintaren erradiora mugatuta. Erremintarik gabe, helizearen hasierako erradioa 1 da.

Hiru motek eredutik bertatik abiatuta lan egiten dute: lan egiten duten eremua ereduaren goitik ikusitako itzala da, eta mailak, gainazalak eta ertzak ereduaren fazetetatik datoz. Deburr (bizarrak kendu) eragiketak bere ertz-multzoa hautatutako kateen bidez murriztu dezake, behean azaltzen den bezala. 3D Pocket eta 3D Finish (akabera) eragiketek Geometry fitxako Boundary ezarpenak onartzen dituzte (containment, desplazamendua, muga gehigarriak) eremu txikiago batean lan egiteko; **3D Pocket** eragiketak, gainera, **Do not touch** bidez babestutako aurpegiak eta ertzak onartzen ditu (ebaketa-ertzak, kirtena eta erreminta-etxea aldenduta mantenduz ebaketa, sarrera, oskol-altxatze, hondar-iraganaldi eta abiadura handiko lotura guztietan, konfiguratutako **Clearance** gehi **Stock to leave** distantziara; hautatuta dauden bitartean leihoan nabarmentzen dira). Deburr eragiketak ez du mugatu beharreko eremurik.

**Bateragarritasuna hausten duen fitxategi-aldaketa:** Do not touch babesak proiektu-formatuaren 73 bertsioa erabiltzen du. 72 bertsioa edo zaharragoa bakarrik irakurtzen duten konpilazioek fitxategi berriagoa ukatu egiten dute, babesa baztertu beharrean. Proiektu zaharragoak babes hutsarekin kargatzen dira. Gorde kopia zaharrago bat konpilazio zaharrago bat behar duzunerako.

Piezarekin lerrokatutako fresaketa-lotura batean, **3D Pocket**, **3D Adaptive** eta **3D Finish** eragiketek lotura horren erreferentzia-sisteman irakurtzen dituzte eredua, altuerak eta eremu-kontrolak. Hautatutako jatorri-aurpegiak eta Boundary kontrolak onartzen dira bertan. Horrek ez du gaitzen eragiketa-planoaren inklinazioa, ezta egiaztatu gabeko beste motarik ere; horiek oraindik ukatu egiten dira, izena aipatuta. Ikus [Loturak](@/guide/set-up/setups.md).

Mota bakoitzak bere erreminta egiaztatzen du: 3D Pocket eragiketak hondo lauko fresa batekin, fresa esferiko batekin edo fresaketa-erreminta toriko batekin ebakitzen du; 3D Finish (akabera) eragiketak fresa esferiko batekin (edo, bere Waterline ereduan soilik, hondo lauko fresa batekin edo fresaketa-erreminta toriko batekin); eta Deburr (bizarrak kendu) eragiketak alakatzeko fresa batekin. Erreminta desegokia ukatu egiten da, eta mezuak izenez aipatzen du ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), eta erreminta egokirik ez duen dokumentu bati erreminta-liburutegian bat gehitzeko esaten zaio.

Urdinak eragiketaren desplazamendua erakusten du; laranja etenak hurbiltzea eta atzeratzea erakusten du; grisak pieza erakusten du. Eskema hauek ez dira sortutako NC ibilbideak, eta ez dute eskalarik.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![3D eredu baten inguruan, elkarren segidako mailetan egindako arbastatze-iraganaldien bista.](../../../operation-paths.svg#Pocket3D)

**Zertarako:** 3D pieza bat mailaz maila arbastatzeko, Top Z-tik Bottom Z-raino. Maila bakoitzean, erremintak maila horren gainetik zutik dagoen materialaren inguruan garbitzen du; beraz, mailek ereduaren formari jarraitzen diote, ez hondo lau bakar bati. Aukeratu hau 2D Pocket-en ordez pieza 3D forma bat denean, eta utzi materiala 3D Finish akabera-eragiketa batek ken dezan.

**Hautapenak:** ez da bat ere behar; eredu osoaren inguruan arbastatzen (arbastu) du. Programan haren aurretik dauden eragiketak kontuan hartzen dira: haien materiala oraindik zutik dagoen lekuan bakarrik ebakitzen du.

Eredu osoko arbastatze-ibilbide batek pieza gordinaren ingeradaraino garbitzen du, ereduaren siluetatik oso kanpo dagoen pieza gordina barne. Alde bat irekia duen hozka batean, ertz irekitik harago jarraitzen du, erremintaren erradioaren neurriko gailurrik ez uzteko. Beste piezak babestuta geratzen dira; horietako bat ebakitzen duen ibilbide batek abisu bat sortzen du eta ezin da postprozesatu. Hautatutako eremuek eta Boundary bidez kontrolatutakoek beren muga adieraziak mantentzen dituzte. **3D Adaptive** eragiketak arbastatze-ibilbide bera erabiltzen du bere estrategia moldakorrarekin.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Iraganaldi-sakonera | 5 |
| Altuerak | Lasaieraren azpitiko jauzia (Atzeratze Z) | desaktibatuta: lotura bakoitza Clearance Z-ra igotzen da |
| Iraganaldiak | Iraganaldi-zabalera | 3 |
| Iraganaldiak | Akaberarako uzten den materiala | 0 |
| Iraganaldiak | Estrategia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Iraganaldiak | Iraganaldiaren hasiera | Auto (Inside, Outside: Waterline estrategiak, Offset rings estrategiak eta Adaptive-ren ordezko mailek irakurtzen dituzte) |
| Iraganaldiak | Karga optimoa (D-ren %) | 14.6 inguru (Adaptive eta Offset rings estrategiek erabiltzen dute) |
| Iraganaldiak | Metodoa (Adaptive soilik) | Espirala (trokoidala) |
| Iraganaldiak | Desplazatutako oskolak | desaktibatuta |
| Iraganaldiak | Hondar-arbastaketa | desaktibatuta |
| Iraganaldiak | Aitzinapenaren optimizazioa | desaktibatuta |
| Lead in / Lead out | Sarrera | Helizea, erremintaren tamainaren araberako erradioa (1 erremintarik gabe); Plunge, Ramp eta Arc ere erabilgarri daude |
| Lead in / Lead out | Iraganaldien artean / Mailen artean | Behean mantendu / Lasaiera-planoa |

Adaptive estrategiak karga konstantean planifikatzen du maila bakoitza; haren planifikatzaileak ukatzen duen maila Offset rings bidez ebakitzen da, eta ibilbideak hala adierazten du. Halako maila batek **Pass starts at** aukerak dioen lekuan hasten ditu eraztunak (Inside edo Outside); Auto aukerarekin, Offset rings estrategiaren ordena mantentzen du, eta ibilbidearen ohar batek aldea aipatzen du. Adaptive estrategian, **Method** aukerak Spiral edo Trochoidal hautatzen du. Trochoidal metodoak maila bakoitza garbitzen du maila horren eremuaren barruan geratzen diren begiztekin. Begiztak beren mandrinaketa-helize propioaren bidez sartzen dira eta atzeratze-planoaren gainetik lotzen dira; beraz, Entry eta lotura-ezarpenak ez dira irakurtzen maila trokoidal batean. Begiztek ebaki ezin duten maila Spiral planak ebakitzen du, eta ibilbideak haren Z aipatzen du. Desplazatutako oskolek eta hondar-arbastaketak Offset rings mantentzen dute. **Offset shells** aukerak eraztunei mailen artean ereduaren gainazalari jarraitzen uzten die; horrela, horma aldapatsu bat ur-lerro baten moduan ebakitzen da, eta ez eskailera baten moduan. **Rest roughing** aukerak amaierako maila-segida bat gehitzen du, urrats erdiarekin, mailek zutik uzten dutenerako. **Feed optimization** aukerak ebaketa astunagoak programatutako aitzinapenaren azpitik moteltzen ditu (inoiz ez du haren gainetik jartzen).

**Iraganaldi-zabalerarik handiena.** Erremintaren puntak garbitzen duena baino iraganaldi-zabalera handiagoak gailurrak uzten ditu Zigzag eta Auto estrategien errenkaden artean, edo zutoin bat Waterline estrategiaren eraztunen erdian. Beraz, muga puntaren araberakoa da, eta eraztunek errenkaden iraganaldi-zabaleraren erdia onartzen dute:

| Tresna | Zigzag eta Auto | Waterline |
|---|---|---|
| Punta lauko fresa | diametroa | diametroaren erdia |
| Fresaketa-erreminta torikoa | zati laua (diametroa ken bi izkina-erradio) edo diametroaren 0.6, bietan handiena | horren erdia |
| Boladun fresa | diametroaren 0.6 | diametroaren 0.3 |
| Plakatxo trukagarriko fresa, 90 gradutik beherako sarrera-angeluduna | puntako zati laua: 48.4 mm 45 graduko lauketa-fresarentzat, nahiz eta adierazitako diametroa 60 mm izan | puntako zati lauaren erdia: 24.2 mm |

Punta esferikoko fresa batek, edo izkina-erradio handiko fresaketa-erreminta toriko batek, bere mugan, diametroaren hamarren bateko gailurrak uzten ditu gehienez.

Iraganaldi-zabalera handiagoa errefusatu egiten da, eta mezuak izendatu egiten du ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)", hau da, erreminta iristen ez den zerrendak geratzen dira). Rotary Offset eta Multi-Axis Rough eragiketek (arbastaketa) muga berak dituzte.

**3D Adaptive** Offset rings estrategiara itzultzen denean, **Adaptive fell back to Offset rings** abisua ematen du, eta bat zenbatzen du itzulera izan duen maila (eta eremu) bakoitzeko. Eragiketaren orriko egoerak itzulera-ohar bakoitza zerrendatzen du abisuaren azpian: oharrek eremu bakoitza izendatzen dute, eta azaltzen dute zergatik ezin izan duen planifikatzaile moldakorrak ebaketa egin. Adibidez, offset shell batek Offset rings mantentzen du, plan moldakorraren itzulera altxatuak plano batean frogatzen direlako. Itzulera-abisua informagarria da: **postprozesatzea ez da blokeatzen**, eraztunak hala ere egiaztatu egiten direlako. Talka-abisu batek edo erremintak piezan nahi gabe egindako ebaketaren abisu batek postprozesatzea blokeatzen du oraindik. Plana aldatzeko, ikuskatu izendatutako eremua, doitu haren estrategia edo parametroak, eta sortu berriro.

**Soberan geratutako materialaren ondoko loturak.** Aurreko eragiketa batek horma batean materiala utzi duen lekuan (adibidez, akaberarako utzitako materiala, edo izkina baterako zabalegia den erreminta baten ondorioz), horma horren ondoan jaisten den lotura batek ez du material hori mugimendu azkarrean zeharkatzen. Mugimendu azkarrean soberan geratutako materialaren justu gainera arte jaisten da, eta murgiltze-aitzinapenean jarraitzen du, lerro berean. Boladun fresa edo fresaketa-erreminta toriko batekin, erremintaren ertza ere kontuan hartzen da: ertz biribilduak hormaren ondoan soberan geratutako materiala ekortuko lukeen mugimendu azkar bat modu berean egiten da aitzinapenean. Ibilbidearen oharrek hala adierazten dute, eta programa batean halako materiala zeharkatzen duen mugimendu azkar bat oraindik geratzen bada, Verify (egiaztatu) funtzioak mugimendu hori errefusatu egiten du, eta mezuak izendatu egiten du.

**Ohiko errefusak:** "nothing to cut: the model fills the pocket at every level" (ez dago ebaketarako ezer: modeloak hutsunea betetzen du maila guztietan); "nothing left to cut - the operations ahead in the program already machined this area" (ez da ebaketarako ezer geratzen: programan aurretik dauden eragiketek eremu hau dagoeneko mekanizatu dute); "helix radius must be positive and at most the tool radius" (helizearen erradioak positiboa izan behar du, eta gehienez erremintaren erradioa); "optimal load must be in (0, 50] % of the tool diameter" (karga optimoak erremintaren diametroaren tarte horretan egon behar du); "retract plane sits inside the material" (atzeratze-planoa materialaren barruan dago).

Lekua geratzen denean baina fresa sartzen ez denean, errefusa-mezuak erremintaren diametroa eta akaberarako uzten den materiala adierazten ditu. Erabili erreminta txikiagoa, edo murriztu soberakina, lanak onartzen badu soilik. Hori ez da gauza bera modeloak maila guztiak betetzen dituenean: kasu horretan ez dago garbitzeko helbururik.

Inklinatu gabeko 3D hutsune bat sortu aurretik, CamCraft-ek egiaztatzen du ea kirten edo erreminta-etxe zabalago bat materialera iritsiko litzatekeen **Bottom of Part Z** kotan. Ukitzea ere errefusatu egiten da. Mezuak erreminta eta haren kirtenaren edo erreminta-etxearen tartea izendatzen ditu: igo piezaren Bottom of Part Z balioa edo erabili urrunago iristen den erreminta bat. Sakonera-egiaztapen kontserbadore honek ez du kontuan hartzen alboko lekua, ezta aurretik kendutako materiala ere; beraz, lan sakon bat errefusatu egin daiteke alboan lasaiera dagoela dirudien lekuan ere.

3D hutsune eragiketak hasiera-puntu bat eta irteera-puntu bat onartzen ditu. Maila bakoitza bere lehen eraztunean jaisten da, hasiera-puntutik hurbilen dagoen puntuan. Zigzag errenkadak beren mutur hurbilenetik hasten dira. Eragiketa azken eraztunean amaitzen da, irteera-puntutik hurbilen dagoen puntuan. Ezinezko hautaketa bat errefusatu egiten da, eta mezuak izendatu egiten du. Adaptive estrategiak eta hondar-arbastaketak (Rest roughing) puntu-hautaketak errefusatu egiten dituzte, eta mezuak izendatu egiten ditu.

Adaptive estrategian, maila borobil batek kiribil laburra hartzen du. Ingeradako offsetaren biribiltze-zaratak jada ez du hiru aldiz luzeegia den planik ematen.

Aurreko erremintak utzitako materialaren eragiketa batek (3D hutsunea, ardatz anitzeko arbastaketa, edo 2D hutsune edo 2D Adaptive hondar-eragiketa) aurreko eragiketak simulatzen ditu bere atzeko planoko lanean. GUI eta MCP deiek erantzuten jarraitzen dute eragiketa prestatzen den bitartean.

Retract Z edo Clearance Z gaineko jauzi baten ondoren iraganaldi bat maila baten barruan berrabiatzen denean (adibidez, uharte baten beste aldean), CamCraft-ek egiaztatzen du ea sakonera horretan edo beherago egindako aurreko ebaketa-mugimendu zuzen bat berrabiatze-puntuaren gainetik igaro den, erremintaren disko osoa libre dagoela frogatzeko (arkuek ez dute frogatzen disko osoa libre dagoenik). Disko osoa libre dagoela frogatzen ez bada eta **Entry** ez bada **Plunge**, CamCraft-ek jaitsiera hauek probatzen ditu, ordena honetan, aurreko mugimendu bat zeharkatu gabe eta solidoan murgildu gabe: eragiketaren beraren **Entry** (**Helix**, **Ramp** edo **Arc**), goiko ebaketa-planotik; zigzag arrapala bat iraganaldian zehar (oharra: `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); edo murgiltze zuzen bat (oharra: `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). **Entry** aukera **Plunge** denean erdian ebakitzen duen erreminta batekin, edo disko osoa libre dagoela frogatzen denean, berrabiatzea oharrik gabe murgiltzen da.

Erremintak **Centre cutting** desaktibatuta badu, maila baten barruko iraganaldi-berrabiatze batek hau ere egiaztatzen du: ea sakonera horretan edo beherago egindako aurreko ebaketa-mugimenduek erremintaren erdigunea garbitu duten (berrabiatze-ardatzetik erremintaren erradioaren erdiaren, edo diametroaren laurdenaren, barruan). Erdigunea oraindik ebaki gabeko materialean badago, CamCraft-ek **Helix** bat edo lehen ebaketan zeharreko zigzag arrapala bat probatzen du, eta, bietako bat ere sartzen ez bada, eragiketa errefusatzen du, izendatuz (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Aurreko ebaketek erdigunea garbitu dutenean, CamCraft-ek hala ere **Helix** edo **Ramp** garbi bat probatzen du lehenik; bietako bat ere sartzen ez bada, ez du eragiketa errefusatzen, eta garbitutako erdigunearen gainean murgiltzen da, ohar honekin: `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Hautatutako aurpegiek garbiketa mugatzen dute.** Aurpegi-hautaketa duen 3D hutsune batek hautatutako aurpegien oin-arrastoa bakarrik garbitzen du; oin-arrasto hori 3D akabera eragiketak aurkitzen duen bezala aurkitzen da, eta mekanizazio-eremura mugatzen da. Garbiketa mugatu ezin duen hautaketa bat errefusatu egiten da, mezuak izendatuz, eta ez da modelo osotzat hartzen: aurpegirik ez, erremintaren ardatzaren norabidean ertzez ikusten den horma, hainbat modelotako hautaketak, edo mekanizazio-eremutik kanpoko oin-arrasto bat. Hautaketarik gabeko edo entitate osoaren gaineko 3D hutsune batek modelo osoa garbitzen du. Piezaren ertzera irekitako hutsune batean, ebaketa ertz irekitik haratago egiten da, 2D hutsunean bezala; erreminta baino estuagoa den koska bat errefusatu egiten da, mezuak izendatuz.

**Erdian ebakitzen ez duen erreminta (lauketa-fresa).** CamCraft maila bakoitzean ordena honetan sartzen da: materialik gabeko lekutik, piezatik aparte, eta gero alboranzko aitzinapen batekin; bestela, arrapala batekin; inoiz ez metalean murgilduz. Modelo osoko 3D hutsune batean, halako erreminta guztiak pieza gordinetik kanpo, materialik gabeko lekuan, murgilduz sartzen dira maila bakoitzean, bai Adaptive planetan, bai **Outside** aukeran hasitako Offset rings eta Waterline estrategietan. **Stock to leave** balioak materialik gabeko tarte hori zabaltzen du; beraz, akaberarako materiala uzten denean ere, mailan materialik gabeko lekutik sartzen da. Maila baten barruan, altxatze baten ondorengo iraganaldi-berrabiatze bat lehenik aurreko ebaketa zuzen baten mutur hurbilenean jaisten da (erremintaren diametro baten barruan), diskoa dagoeneko garbituta dagoen lekuan, eta handik sartzen da aitzinapenean; halako muturrik frogatzen ez bada, goiko sarrera-araua aplikatzen da. Lotze- edo berrabiatze-lotura batek ez du inoiz zeharkatzen mailaren sakoneran dagoeneko egindako aitzinapen-mugimendu bat. Erreminta murgildu ere egin daiteke programan aurretik dagoenak (edo eragiketaren beraren hondar-zatiak, bere iraganaldi lodian) haren disko azpiko guztia garbitu duen lekuan; horrela, arbastaketa baten ondoren akabera egiten duen lauketa-fresa zuzenean murgiltzen da arbastaketak materiala garbitu duen lekuan, goitik arrapalan jaitsi ordez.

**Outside** aukeran hasitako Offset rings eta Waterline mailetan, pieza gordinaren ondoko materialik gabeko lekua iristen den eraztun batean albotik sartzen da: erreminta pieza gordinaren ondoan, materialik gabeko lekuan, jaisten da, eta pieza gordinaren ertz hurbilenetik zuzen sartzen da, arrapalaren edo helizearen ordez. Sarrera-mugimendu hori pieza gordinaren ingerada osoarekiko libre dagoela frogatzen den eta mailaren beraren ebaketa zeharkatzen ez duen lekuan bakarrik erabiltzen da; bestela, eraztunak goiko sarrera mantentzen du. Maila horietako eraztunak arku doitu gisa postprozesatzen dira, ez lerro labur asko gisa.

**Entry positions (pre-drilled)** aktibatuta dagoenean, maila-segida arruntaren maila bakoitza zuzen murgiltzen da lotura berean aurretik dagoen zulaketa (Drill) batek egindako eta frogatutako zulo batean behera; ikus [Aurrez zulatutako sarrera](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft 3D hutsunearen arbastatze-ur-lerroen mailak, kupula-formako gainazal kurbatu baten gaineko materiala garbitzen](../../../images/guide/op-3d-pocket-roughing.png)

## 3D akabera

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Gainazal kurbatu bati jarraitzen dioten akabera-iraganaldi paraleloen bista.](../../../operation-paths.svg#Finish3D)

**Zertarako:** 3D gainazalen akabera boladun fresa batekin, adierazitako perdoiaren barruan. Eragiketa mota bakar batek akabera-eredu guztiak biltzen ditu; aukeratu eredua gainazalaren formaren arabera. Erabili 3D hutsune batek pieza arbastatu ondoren.

**Picks:** ez da hautaketarik behar; ibilbideak modelo osoa hartzen du. Boundary ezarpenekin, modelo osoko ibilbidea eremura mozten da, eta lasaiera-planotik irteten eta berriro sartzen da.

**Geometry > Boundary > Boundaries** ataleko **Do not touch** aukerak modeloaren aurpegiak edo ertz-kateak ere babesten ditu 3D Finish eragiketan. Aukeratu **Pick protected**, hautatu elementuak, aukeratu **Done**, ezarri **Clearance**, eta gero sakatu **Apply**. CamCraft-ek akabera-eremua murrizten du, erremintaren muntaketa osoa (ildaskak, kirtena eta erreminta-etxea) libre gera dadin ebaketa-sakoneretatik lasaiera-planoraino. Lasaiera **Stock to leave** balio positiboari gehitzen zaio. Azken egiaztapenak ebaketak, sarrerak, altxatzeak eta abiadura handiko loturak hartzen ditu barne; ibilbide ez-seguru bat ukatu egiten da eta ezin da postprozesatu. Babestutako elementuak nabarmenduta geratzen dira eragiketa hautatuta dagoen bitartean.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Goiko Z / Beheko Z | modeloaren goialdea / modeloaren behealdea: lehen eraztunaren planoa eta azken mailarena |
| Altuerak | Lasaieraren azpitiko jauzia (Atzeratze Z) | desaktibatuta |
| Iraganaldiak | Eredua | Parallel |
| Iraganaldiak | Gandorraren altuera | 0.05 |
| Iraganaldiak | Korda-perdoia | Auto: gandorraren altueraren laurdena |
| Iraganaldiak | Iraganaldi-zabalera | Auto: gandorraren altueratik eta erremintatik, gandorraren legearen arabera |
| Iraganaldiak | Gutxieneko urratsa | Auto |
| Iraganaldiak | Arrapala lerroen artean / Arrapala-sarrerak eraztunetan | desaktibatuta / desaktibatuta |
| Iraganaldiak | Arrapalaren angelua (arrapala erabiltzean) | 45° |
| Iraganaldiak | Malda handiko iraganaldi-zabalera (Steep and shallow ereduan bakarrik) | Auto |
| Iraganaldiak | Erreferentziazko bola (Pencil ereduan bakarrik) | Bat ere ez: izkina ahur guztiak |
| Aitzinapenak | Mugako iraganaldia lehenengo (Parallel ereduan bakarrik) | desaktibatuta |
| Aitzinapenak | Mugako aitzinapena (mugako iraganaldiarekin) | Auto: eragiketaren aitzinapena |

**Boundary pass first** aukerak iraganaldi bat egiten du Parallel sigi-sagaren ertzean zehar, haren lerroen aurretik, **Boundary feed** aitzinapenean. Ondoren, lerro bakoitza iraganaldiak dagoeneko ebaketa egin duen materialean hasten da, eta, beraz, bere iraganaldi-zabalera baino ez du hartzen. Iraganaldiak sigi-sagaren lerroen inguruko laukizuzenari jarraitzen dio. Muga hauek ditu:

- Parallel ereduarekin bakarrik dabil. Beste eredu guztiak ukatu egiten dira laukia markatuta dagoen bitartean.
- Bola-erreminta bat behar du. Fresa lau bat edo fresaketa-erreminta toriko bat ukatu egiten da laukia markatuta dagoen bitartean.
- Laukizuzenak lerroek ebaketa egiten duten eremuaren ertza izan behar du. Eremu biribil bat edo L formako bat, edo eremuaren aldeekiko biratuta dagoen norabide bat, ukatu egiten da: iraganaldiak ertzaren zati bat ebaketarik gabe utziko luke. Mezuak iraganaldia iristen ez den puntua adierazten du.
- Hasiera- eta irteera-puntuak ukatu egiten dira laukia markatuta dagoen bitartean.
- Mugen ezarpenek, hautatutako aurpegiek eta **Do not touch** elementuek iraganaldia mozten dute, beste edozein mugimendu bezala. Iraganaldiak ez dio jarraitzen haiek sortzen duten ertzari. Sigi-sagaren barrura sartzen badira, eragiketa ukatu egiten da laukia markatuta dagoen bitartean: arindu itzazu, edo desmarkatu laukia.

Desmarkatu laukia eragiketa iraganaldirik gabe sortzeko.

**Chord tolerance** (korda-perdoia) ezarpenak errorea mugatzen du doitutako lerroek eta arkuek modeloari jarraitzen diotenean. **Cusp height** ezarpenetik bereizita dago; azken horrek iraganaldien arteko tartea kontrolatzen du. Errenkada ezkutatuta dago Pencil, Corner eta Geodesic ereduetan, haiek ez baitute ezarpen hau erabiltzen.

Malda txikiko iraganaldien ondoren horma-eraztunak gehitzen dituzten ereduetan, **Passes > Steep flanks** aukeraren balio lehenetsia **Waterlines** da. Hautatu **Leave uncut** (`waterlines: false`) 45° baino malda handiagoko saihetsetako eraztunak saltatzeko. Eragiketak ohartarazten du malda handiko saihetsak ebaketarik gabe geratzen direla. Egiaztatu geratzen den materiala hurrengo eragiketaren aurretik. Sorkuntzak eragiketa ukatzen du malda txikiko ebaketarik ez badago. Waterline, Blend eta Morph ereduek eraztunak behar dituzte.

**Fill openings** aukera **Off** dago lehenespenez: ibilbideak modeloari jarraitzen dio, zulo eta guzti. Eman zabalera bat, eta zabalera horretako disko bat sartu ezin den zulo eta hutsune itxiak tapa batez estaltzen dira beren ertzean; beraz, iraganaldiak haien gainetik pasatzen dira eta haien hormak ebaketarik gabe geratzen dira. Tapak inguruko gainazalari jarraitzen dio irekiduran zehar, eta horrela iraganaldiak leun geratzen dira haren gainean. Ertza doikuntza horretarako altuegia edo zabalegia denean, edo puntu gutxiegi dituenean, irekidurak tapa laua mantentzen du, eta ibilbidearen oharrak esaten du zenbatek egin duten hori. Erremintak piezan nahi gabe egindako ebaketen egiaztapenak benetako modeloa erabiltzen du oraindik. Geodesic, Pencil eta Corner ereduek ezin dituzte irekidurak bete, eta ukatu egiten dira, mezuak ereduaren izena emanez; desmarkatu **Fill openings** edo hautatu beste eredu bat.

**Ramp ring entries** aktibatuta dagoela, egin ezin den eraztun-arrapala batek eragiketa ukatzen du; ez da murgiltze zuzen batekin ordezkatzen, ezerk ez baitu frogatzen murgiltzeak geratzen den materiala libratzen duenik. Ukapen-mezuak ukatutako arrapalaren altuera adierazten du ("ramp entry at z ... refused"). Erabili libre dagoela frogatuta dagoen hurbilketa bat edo beste akabera-estrategia bat.

**Gap link** (`gap_link`) aukerak erabakitzen du 3D Finish eragiketak nola gurutzatzen duen gainazaleko ibilaldien arteko hutsarte bat. **Jump** aukerak, lehenetsiak, atzeratze-jauzia mantentzen du. **Straight** aukerak aitzinapeneko lotura bat saiatzen du ibilaldien puntaren altueretan, eta bolaren ekorketa modeloarekin egiaztatzen du. Lerro horrek modeloan ebaketa egingo lukeen lekuetan, CamCraft-ek Jump lotura mantentzen du. Beraz, Straight aukerak ez du bermatzen aitzinapen jarraitua hutsarte guztietan. Aukera hau sigi-sagaren ibilaldiei aplikatzen zaie; eraztun geodesikoek beren jauziak mantentzen dituzte. Proiektu zaharrek Jump mantentzen dute.

**Hop below clearance (Retract Z)** aktibatuta dagoela, maila bereko bi eraztunen arteko lotura atzeratze-altueran doa. CamCraft-ek lotura hori modeloarekin egiaztatzen du bolaren ekorketa erabiliz. Loturak modeloa ukituko balu, lasaiera-altueran doa horren ordez. Lotura horren altuera bakarrik aldatzen da. Modeloa libratzen duen loturak atzeratze-altuera mantentzen du. Hurrengo eraztunerako jaitsiera loturak erabiltzen duen altueratik egiaztatzen da.

Fresa esferikoarekin ez dago iraganaldi-sakonerarik: mailak 2 x sqrt(erremintaren erradioa x Cusp height) jaisten dira, eta, beraz, bolaren azpiko gandorra gutxi gorabehera Cusp height balioa da (zertxobait handiagoa Cusp height lodi batekin).

**Fresa laua edo fresaketa-erreminta torikoa (Waterline ereduan bakarrik).** Hautatu Waterline eredua eta adierazi **Stepdown** bat. Top eta Bottom arteko maila bakoitzean, ebaketa piezaren inguruko begizta osoetan egiten da, mugimendu zuzenekin, ebakitzailearen beraren formarekin planifikatuta; beraz, mailen arteko malda txikiko eremuan maila-markak geratzen dira. Abiadura handian, erreminta beti modeloaren eta pieza gordinaren goialdea baino gutxienez 1 mm gorago mantentzen da, eta altuera horretatik behera eta gora aitzinapenean mugitzen da. Mailak inportatutako sarearen gainean planifikatzen dira eta harekin egiaztatzen dira, bolarenak bezala: STEP sare lehenetsi bat benetako gainazalaren barrurantz 0.005 mm-raino egon daiteke; beraz, sarea libratzen duen ibilbide bat CAD modeloan distantzia horretaraino sar daiteke. Verify funtzioak ebaketa hauetan erremintak piezan nahi gabe egindako ebaketarik dagoen egiaztatzen du benetako ebakitzailearekin, eta haiek uzten duten materiala neurtzen du. Mailen arteko markak gandor-ohar gisa agertzen dira eta ez dute postprozesatzea blokeatzen; beraz, Waterline garbi bat postprozesatu egiten da. Ebakitzailea baino estuagoa den izkina batean geratzen den materiala mezu batek adierazten du ("... mm left near move <n> where the flat or bull-nose cannot form the model"), eta postprozesatzea blokeatzen du: erabili erradioa izkinan sartzen den erreminta bat. Beste eredu guztiek erreminta hauek ukatzen dituzte, mezuan haien izena emanez. Irekiduren betetzea, arrapala-sarrerak, hutsarteetako lotura zuzenak, adierazitako korda-perdoia, eremu-kontrolak, hautatutako aurpegiak, 'Do not touch' elementuak eta hasiera- edo irteera-hautaketak ere ukatu egiten dira erreminta hauekin, mezuak ukatutakoaren izena emanez.

![CamCraft-en 3D akabera-iraganaldi paraleloak kupula esferiko baten gainean leunki igarotzen, fresa esferiko batekin](../../../images/guide/op-3d-finish-parallel.png)

Ereduak, Pattern zerrendaren ordenan:

- **Waterline:** maila-eraztunak hormetan bakarrik.
- **Parallel**, **Parallel - multi**, **Scallop:** lehenik lerroak eremu lauaren gainean (ardatz batean, bi ardatzetan edo diagonaletan zehar), eta gero eraztunek hormak hartzen dituzte. **Ramp** Parallel eredua da, sarrera inklinatuak beti aktibatuta dituela.
- **Radial**, **Spiral**, **Morphed spiral:** zentrotik igarotzen diren kordak, barrurantz kiribiltzen den kurba bakar bat, edo kurba hori azpiko maldaren arabera tartekatuta.
- **Contour**, **Project:** modeloaren ingeradaren begizta zentrokideak, edo ingerada gainazalera jasota.
- **Steep and shallow:** eraztunak malda txikiko eremutik kanpo geratzen dira, eta hormek beren tartea hartzen dute (Steep stepover).
- **Blend:** lerroek eremu laua hartzen dute, eta eraztunek 30 gradutik gorako eremuko ibilaldi guztiak; beraz, 45 gradura arteko bandan bien ebaketa egiten da, eta mugako eskailera-forma kendu egiten da.
- **Flat:** hondoak bakarrik.
- **Pencil**, **Corner:** izkina ahur bakoitzean zehar, erreferentziazko bola lodiago batek (Pencil) edo eragiketaren beraren bolak (Corner) bertan uzten duena garbituz.
- **Geodesic:** modeloaren ertz irekitik gainazalean zehar aurrera egiten duten eraztunak. Solido itxi batek ez du ertz irekirik, eta ukatu egiten da.
- **Morph:** ur-lerroko eraztunak, gehi gida bat maila-pare bakoitzaren erdibidean.
- **Flow:** gainazalaren beraren zuntzaren norabideko lerroak; zuntzik gabeko eremuan sigi-saga zuzen bihurtzen dira.

**Ohiko ukapenak:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (akabera-eragiketak fresa esferikoa behar du, eta adierazitako erreminta beste mota batekoa da); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (erreminta fresa laua da: Parallel ereduak fresa esferikoarekin egiten du ebaketa; hautatu Waterline eredua eta adierazi iraganaldi-sakonera, edo erabili fresa esferikoa); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (fresa lauarekin adierazitako sakoneran jaisten da: ezarri iraganaldi-sakonera); "3D finish tolerance ... mm reaches the scallop ceiling" (akaberaren tolerantzia gandorraren goiko mugara iristen da); "no surface reaches within one ball radius of the requested depths" (ez dago gainazalik eskatutako sakoneretatik bolaren erradio bateko distantzian); "... needs ... levels (cap ...): refine the spacing or the tolerance" (maila gehiegi behar dira: doitu tartea edo tolerantzia); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (sigi-sagak lerro gehiegi behar ditu: handitu iraganaldi-zabalera edo tolerantzia); "geodesic needs an open boundary to march from - this model is a closed shell" (eredu geodesikoak muga ireki bat behar du abiatzeko, eta modelo hau oskol itxia da); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (eremu lauen akaberak ez du aurkitu tolerantzia bat baino lauagoa den hondorik programatutako sakoneren barruan); "pencil reference diameter ... does not exceed the op's ball" (Pencil ereduaren erreferentzia-diametroa ez da eragiketaren bola baino handiagoa).

3D Finish eragiketak hasiera-puntu bat eta irteera-puntu bat onartzen ditu. Ebaketa sigi-saga paraleloaren zein izkinatan hasten den eta azken iraganaldia non amaitzen den aukeratzen dute. Sigi-sagak mantendu ezin duen hautapena errefusatu egiten da, eta mezuak izendatu egiten du. Horma batean amaitzen den akabera-iraganaldia atzeratu daiteke: egiaztapenak jada ez du atzeratze hori piezaren barruko abiadura handiko desplazamendutzat hartzen.

<a id="deburr"></a>

## Bizarrak kendu

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![3D eredu baten agerian dauden ertzei jarraitzen dien erremintaren ibilbide baten bista.](../../../operation-paths.svg#Deburr)

**Zertarako:** ereduaren agerian dauden ertzak alakatzeko fresa batekin kamusteko: eredu ireki baten ertz-bira, edo bi aurpegi elkartzen diren tolestura ganbil bat. Konoa ertz-kamustearen gainean geratzen da. Aukeratu hau 2D Chamfer eragiketaren ordez ereduaren beraren ertzetan, edozein altueratan, ertz-kamuste arin bat egiteko; aukeratu 2D Chamfer hautatutako ertzetan zabalera eta angelu jakin bateko alaka bat egiteko.

**Hautapenak:** ertz-kateek kate horietan agerian dauden ertzak bakarrik hautatzen dituzte. Eredu osoarekin, edo ertz-katerik ez duten hautapenekin, Bizarrak kendu eragiketak automatikoki aurkitzen ditu ertzak. Aurpegi-hautapenek eredua izendatzen dute; ez dute ibilbidea aurpegi horretara mugatzen. Muga-ezarpenak errefusatu egiten dira: ez dago mugatzeko eremurik. Neurriak eta iraganaldi kopurua Geometry fitxan daude; ez dago Passes edo Lead in / Lead out fitxa bereizirik.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Ertz-kamustearen modua | Zabalera konstantea (edo Sakonera konstantea) |
| Geometria | Ertz-kamustearen zabalera | 0.5; Zabalera konstantea moduan erakusten da |
| Geometria | Ertz-kamustearen sakonera | 0.25; Sakonera konstantea moduan erakusten da |
| Geometria | Ertz-kamustearen profila | Alaka (Biribila errefusatu egiten da uneko alakatzeko fresarekin) |
| Geometria | Iraganaldi kopurua | 1 (1 eta 100 artean) |
| Geometria | Ertzaren gutxieneko angelua | 40 gradu eragiketa berri baterako |
| Geometria | Saltatu zulo biribilak | desaktibatuta; aukeran, zuloaren gutxieneko eta gehieneko diametroa |
| Geometria | Iritsi ezin diren ertzak | Saltatu oharrarekin (edo errefusatu) |
| Altuerak | Leihoaren goiko Z / Leihoaren beheko Z | ereduaren goialdea / ereduaren behealdea |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

**Geometry** fitxan, **Constant width** aukerak alakaren **korda-zabalera** mantentzen du, ertzarekiko zeharka neurtuta. **Constant depth** aukerak jatorrizko ertzetik alakaren aurpegira dagoen sakonera perpendikularra mantentzen du. Bietako bat ere ez da erreminta-puntaren Z konpentsazio zuzena: CamCraft programak konoak ondoko bi aurpegiekin dituen kontaktuak aurkitzen ditu. Ertz-bira ireki batek bigarren aurpegi birtual ortogonal bat erabiltzen du. Kono-kontaktu baliodunik ez duen aurpegia errefusatu egiten da, gutxi gorabeherako ebaketa bat esleitu beharrean.

Adibidez, 90 graduko ertz batean 0.5 mm-ko korda batek 0.25 mm-ko ertz-kamustearen sakonera perpendikularra du. Ezarri **Number of passes** 2 baliora ertz-kamuste hori neurri berdineko bi urratsetan lortzeko, sakonera txikitik neurri osoraino. Iraganaldi bakoitza lasaiera-altueraraino atzeratzen da berriro sartu aurretik. **Constant width** moduak 30 gradu baino zorrotzagoak diren ziriak saltatzen ditu; **Constant depth** moduak 150 gradu baino lauagoak direnak saltatzen ditu. Ibilbidearen oharrek saltatutako ertz horien berri ematen dute.

**Window Top Z / Window Bottom Z** planoek erremintaren punta mugatzen dute, ez ertza bera. Ertz bat leihotik kanpora badoa, leihoaren barruko zatira mugatzen da, bere lerroari jarraituz; kanpoko zatia ez da mekanizatzen. Iraganaldi guztiek leihoan sartu behar dute: "a pass leaves the tip window" mezuak esan nahi du leihoa zabaldu edo iraganaldi gutxiago erabili behar dela. **Round** ez dago erabilgarri kono zorrotzeko alakatzeko fresa batekin: "a Round break profile needs a ball-tipped cutter"; aukeratu **Chamfer**.

**Bateragarritasuna hausten duen fitxategi-aldaketa:** proiektu-formatuaren 76 bertsioak ertz-kamustearen neurri-sistema berria gordetzen du. 75 edo lehenagoko bertsio bateko Bizarrak kendu eragiketa bat kargatzean, haren zabalera zaharra sqrt(2) balioaz biderkatzen da, 90 graduko ertz batean ertzetiko distantzia zaharra korda-zabalera bihurtuz, eta Zabalera konstanteko alaka-iraganaldi bakarra hautatzen da. Adibidez, 0.5 mm-ko zabalera zaharra gutxi gorabehera 0.7071 mm bihurtzen da. Bertsio zaharragoek ezin dute proiektu-formatu berriagoa irakurri; gorde kopia zaharrago bat behar izanez gero, eta birsortu Bizarrak kendu eragiketa haren benetako aurpegi-kontaktuak egiaztatzeko postprozesatu aurretik.

Geometry fitxan, **Exclude the picked edges** aukerak hautatutako ertz-kateak gehitzen ditu baztertuen zerrendara. Baztertutako ertzak zorrotz geratzen dira, baita ebakitzeko ere hautatuta daudenean. Baztertutako kate bat falta bada, errefusatu egiten da, eta mezuak izendatu egiten du.

Gutxieneko ertz-angeluak tolestura ganbil leunak kentzen ditu ertz-multzo automatikotik. Zulo-iragazkiak adierazitako diametro-tartearen barruan ezagututako zulo biribilen ertzak uzten ditu. Bi iragazki horiek ez dute esplizituki hautatutako ertzik kentzen. Saltatutako talde bakoitzak erremintaren ibilbidearen ohar bat sortzen du. Gutxieneko angelurik ez duten fitxategi zaharragoek zero gradu mantentzen dute, eta, beraz, haien ertz-multzo automatikoa ez da aldatzen. Gordetako ertz-kateen hautapen batek orain ertz horiek bakarrik ebakitzen ditu, eta behin birsortu behar da.

**Unreachable edges** ezarpenak konoa iritsi daitekeena baino malda handiagoko ertzak kontrolatzen ditu. **Skip with note** aukerak bere horretan uzten ditu, eta saltatutakoen kopuruaren berri ematen du. **Refuse** aukerak sorrera gelditzen du, kopurua adierazten du eta ez du erremintaren ibilbiderik uzten. Altuera-leihotik kanpoko ertzak ez dira zenbatzen. Irakurri oharrak postprozesatu aurretik.

**Ohiko errefusatzeak:** "Deburr rides its cone over the edge - it needs a chamfer mill" (bizarrak kendu eragiketak konoa ertzaren gainetik eramaten du: alakatzeko fresa bat behar du); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (ertz-kamustea konoaren saihetsean gora iristen da, eta erremintaren arteka-luzera da mezuko bigarren balioa); "deburr found no exposed edge inside the programmed window" (bizarrak kendu eragiketak ez du agerian dagoen ertzik aurkitu programatutako leihoan); "deburr clearance plane below the window top - the plunge would start inside the cut" (lasaiera-planoa leihoaren goialdearen azpitik dago: murgiltzea ebaketaren barruan hasiko litzateke).

Bizarrak kendu eragiketak hasiera-puntu bat eta irteera-puntu bat onartzen ditu. Hasiera-puntutik hurbilen dagoen katea ebakitzen da lehenengo, haren muturrik hurbilenetik. Irteera-puntutik hurbilen dagoen katea azkenik ebakitzen da. Ezinezko hautapena errefusatu egiten da, eta mezuak izendatu egiten du. Horren barruan sartzen da hasiera-puntu bat eta irteera-puntu bat kate berean egotea beste kate batzuk geratzen diren bitartean.

## Fideltasun murriztuko eredu batean

Inportatzaileak agintzen duena baino zakarrago inportatutako STEP eredu bat fideltasun murriztukotzat markatzen da. 3D Pocket eta 3D Finish eragiketak haren arabera egiaztatzen dira oraindik ere, eta haien perdoiak estutu egiten dira eredua zenbat zakarragoa den kontuan hartuta: zorrotzago, inoiz ez lasaiago. Soberakinak perdoi oso bat agortzen duenean (3D Finish eragiketaren kasuan, haren Cusp height balioa), postprozesatzaileak eragiketa errefusatu egiten du: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Bizarrak kendu eragiketaren egiaztapenek ez dute oraindik soberakina irakurtzen, eta, beraz, fideltasun murriztuko edozein eredutan errefusatu egiten da: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
