+++
title = "2D fresaketa-eragiketak"
description = "Atal bat 2D fresaketa- eta zulo-mota bakoitzeko: zertarako den, haren ezarpen nagusiak eta lehenetsitako balioak, zer hautatzen duen, eta gehien aurkituko dituzun errefusatzeak."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri hau [eragiketen](@/guide/operations/_index.md) zintako **Milling 2D** eta **Drilling** taldeetako moten erreferentzia da (Probe motarako, ikus [Zundaketa](@/guide/operations/operations-probing.md)). Fitxei berei eta klik batek zer hautatzen duen jakiteko, ikus orri hori; errefusatze batek oro har zer esan nahi duen jakiteko, ikus [Errefusatze bat irakurtzea](@/guide/reference/refusals.md).

Luzerak mm-tan daude (hazbetetan, hazbetetako dokumentu batean), eta aitzinapenak mm/min-tan (in/min). Beheko balio lehenetsiak dira sortu berri den eragiketa batek hasieran dituenak: aitzinapena 1200, murgiltze-aitzinapena 300, aldeko fresaketa aktibatuta, lasaiera 25 pieza gordinaren goialdearen gainetik, goiko muga modeloaren goialdean, beheko muga modeloaren behealdean, iraganaldi-sakonera 5, iraganaldi-zabalera 3 eta, mota batek halakorik duenean, atzerapen-plano bat 10 pieza gordinaren goialdearen gainetik. Mota aldatu zaion eragiketa batek lehendik zituen zenbakiak mantentzen ditu. Pocket, 2D Adaptive eta 2D Offset eragiketek, erreminta batekin sortzen direnean, sarrerako helizearen neurria 0.4 x erremintaren erradioa ezartzen dute.

Mota bakoitzak bere erreminta egiaztatzen du. Face, Contour, Pocket, Adaptive, Offset, Slot, Trochoidal slot, Circular eta Bore eragiketek fresa lau batekin edo fresaketa-erreminta toriko batekin (bull-nose) egiten dute ebaketa; **Floor radius** duen Slot batek (hondo biribileko arteka) punta esferikoko fresa batekin egiten du ebaketa; Trace eta Engrave eragiketek edozein fresa edo kono-formako erreminta bat onartzen dute; V-Carve eragiketak alakatzeko fresa (V-bit) bat bakarrik onartzen du; Slot Undercut eragiketak T artekarako fresa, txabeta-artekarako fresa, miru-buztan fresa edo piruleta-fresa bat bakarrik onartzen du. Erreminta okerra errefusatu egiten da, eta mezuak haren izena ematen du ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."); erreminta egokirik ez duen dokumentuari, berriz, erreminta-liburutegian bat gehitzeko esaten zaio.

Erabili Ctrl+click hainbat ertzetatik elementu-hautaketa bat osatzeko. CamCraft-ek lehen ertza onartzen du, baita ertz horrek bakarrik eskualde bat definitu ezin duenean ere; **Generate** sakatzean egiaztatzen da hautaketa osoa. Aktibatuta dagoen Boundary errenkada batek aurpegiak eta ertzak onartzen ditu, tresna-barrako hautatze-modua edozein dela ere. Bere muga irekiak kate bereiziak izan ditzake, eta horiek haien arteko eremua mantentzen dute. Elkar gurutzatzen edo ukitzen duten kateak eta anbiguoak errefusatu egiten dira; Contour eragiketak, hala ere, muga irekiko kate bakar bati jarraitzen dio. Include eta Exclude mugek itxita egon behar dute. Include edo Exclude muga bat kate itxi bat edo kokatutako DXF bozeto baten geruza oso bat ere izan daiteke. Han kate ireki bat errefusatu egiten da, eta mezuak izendatu egiten du ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead" (include / exclude muga batek itxi egin behar du; haren hautaketek kate irekia osatzen dute; erabili muga ireki gisa)).

Muga batek ibilbidea mugatzen du, edo bestela errefusatu egiten da. 2D Pocket bezalako husteko eragiketa batean, dagoeneko mekanizatutako eremuaren barruan osorik dagoen Include batek "adds no area, so it limits nothing" (ez du eremurik gehitzen, beraz ez du ezer mugatzen), eta sortzean errefusatu egiten da, mezuan izendatuta: ebaketa begizta horren barruan mantentzeko, ezarri **Boundary** gisa. Eragiketaren erreminta-ardatzean zehar ertzez ikusten den muga batek ez du han eremurik mugatzen, eta ezartzean bertan errefusatzen da. Arau honen aurretik gordetako erremintaren ibilbide bat behin **Stale** gisa agertzen da, eta berriro sortzen da.

**Geometry > Boundary > Tool** atalean, **Inside boundary offset** aukerak hautatutako ertz- edo aurpegi-begizta mugitzen du erreminta mugaren arabera mugatu aurretik (tool containment): balio positibo batek eremua kanporantz handitzen du, eta balio negatibo batek txikitu egiten du. **Outside boundary offset** aukerak muga ireki baten pieza gordinaren aldeko muga bakarrik mugitzen du; hautatutako ertza bere lekuan geratzen da. Adibidez, -2 mm-ko Outside boundary offset balio batek airean egiten diren iraganaldiak 2 mm barrurantz ekartzen ditu, piezaren aldeko ertza mugitu gabe. Eremu itxi batek ez du kanpoko aldarik, beraz ezarpen horrek ez du han eraginik. Elkar gurutzatzen duten mugak edo muga anbiguoak errefusatu egiten dira hala ere; zuzendu hautaketak, offset bat gehitu beharrean.

Urdinak eragiketaren desplazamendua erakusten du; laranja etenak hurbiltzea eta atzeratzea erakusten du; grisak pieza erakusten du. Eskema hauek ez dira sortutako NC ibilbideak, eta ez dute eskalarik.

<a id="dxf-profiles"></a>

## DXF profilak

DXF profil bat lotura baten pieza gordinari dagokio; ez da eredu solido bat. Ikus [Kokatu DXF profil bat](@/guide/set-up/setups.md#place-a-dxf-profile). 2D eragiketa batek profila izenda dezake bere iturburu gisa. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive eta 2D Offset eragiketak hautatutako kate edo geruzetatik sortzen dira.** Beste 2D motek, Face barne, errefusatu egiten dute, mezuan izendatuta, eta ez dute erremintaren ibilbiderik uzten. 2D Contour, 2D Chamfer, Trace eta Engrave profil oso batetik ere sortzen dira. Chamfer eragiketak marraztutako kate itxiak behar ditu: marrazki ireki batek ez du materialaren aldea ematen. Piezaren ertz ireki bat alakatzeko, hautatu ertz hori ereduan; ereduko ertz ireki batek azpiko hormatik hartzen du bere aldea. Contour, Trace eta Engrave eragiketek kate irekiak ere onartzen dituzte, beren murrizketekin. Profil oso bat errefusatu egiten da 2D Pocket, Adaptive eta Offset eragiketen iturburu gisa. Horren ordez, hautatu nahi dituzun kate itxiak edo geruza bat. Slot eta Trochoidal slot eragiketek hautatutako arteka-ingerada edo erdiko lerro bakar bat behar dute, ez profil osoa. Eragiketa batek kate bakar baten ebaketa egiten du: egin eragiketa bat geruza bateko arteka bakoitzeko. Erdiko lerro bat zuzena edo kurbatua izan daiteke (zuzenak eta arku ukitzaileak, ikus Slot beherago). Kate itxi bat beti arteka-ingerada gisa irakurtzen da, inoiz ez erdiko lerro gisa. Wire Contour eragiketak, fresaketa-taldetik kanpo dagoenak, hautatutako kate itxi bakar bat onartzen du, bere hariaren eta pieza gordinaren egiaztapenen mende. Profil batek ez du ereduaren goialderik ez behealderik: erabili pieza gordinaren edo altuera finkoko erreferentziak. Profilen gaineko 3+2 eragiketa okertuak errefusatu egiten dira.

[2D Chamfer](#2d-chamfer) eragiketan, marraztutako kate batek ez du baimenik ematen mantendu beharreko pieza bat alakatzeko. Hautaketa osoaren gainjartze-egiaztapenak laginketa bidez lortutako eskualdeak erabiltzen ditu, behean deskribatzen den kurba- eta sareta-tartearekin. Ez da jatorrizko kurben arteko ebaki-proba zehatza. Kate berdin-berdinak eta muga bat partekatzen duten habiaratutako kateak ere errefusatu egiten dira. Egiaztapen horiek sortu aurretik aplikatzen dira, puntaren offset eta materialaren alde guztietan, Auto barne. Laginketa bidez lortutako eskualde bereiziak, zorrozki habiaratuak, ertzez ukitzen direnak eta puntu batean ukitzen direnak onargarriak dira oraindik, beheko alde-, erreminta- eta offset-lasaiera-egiaztapenen mende. Analitikoki habiaratuta dauden kurbak beren laginketa-errorea baino hurbilago badaude, gerta daiteke laginketa bidezko mugak elkar gurutzatzea eta kurbak errefusatzea. Sareta-efektu txikiek benetako ukitze bat ere muga bateratuen ziozko errefusa bihur dezakete; horrek ez du bermatzen benetako ukitze edo habiaratutako kurba guztiak sortuko direnik.

## Hondoko soberakina

**Face**, **2D Contour** edo **2D Pocket** eragiketako **Heights** atalean, ezarri **Hondoko soberakina** azken ebaketa-maila doitzeko. Balio positibo batek materiala uzten du **Bottom Z** edo **Cut Z** balioaren gainetik. Balio negatibo batek altuera horren azpitik ebakitzen du, piezaren, pieza gordinaren eta pieza-euskarriaren egiaztapenek uzten duten lekuetan. Zero balioak ohiko ebaketa-mailak mantentzen ditu. **Stock to leave** aukerak hormaren soberakin erradiala ezartzen jarraitzen du. CamCraft-ek errefusatu egiten du eragiketaren **Top Z** balioan edo gorago dagoen azken maila. Zero ez den **Face** soberakin baterako, aktibatu **Stage down to Cut Z** eta ezarri **Top Z** eta **Stepdown**. **Top Z** balioak muga esplizitu bat ematen dio CamCraft-i azken ebaketarako. **Top Z** gabeko plano bakarreko **Face** eragiketa baterako, utzi **Hondoko soberakina** zeroan.

**Hondoko soberakina** gordeta ez duten proiektu eta ebaketa-errezeta zaharrak zero balioarekin kargatzen dira. Zero ez den soberakinen bat duen liburutegi batek ebaketa-errezeten 2. bertsioa erabiltzen du. CamCraft zaharrago batek liburutegi osoa errefusatzen du, bertako errezetaren batek zero ez den soberakina duen bitartean. Zero balioko soberakinak bakarrik dituen liburutegi batek 1. bertsioa erabiltzen du.

## Lauketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Pieza gordinaren goialdean zeharreko lauketa-iraganaldi paraleloen goiko bista.](../../../operation-paths.svg#Face)

**Zertarako:** piezaren gainean dagoen pieza gordina kentzeko; normalean lehen eragiketa izaten da. Face lauketa berri batek pieza gordinaren goialdetik piezaren goialderaino ebakitzen du, mailaka. Hasiera eta irteera **Automatic** dira. Irekitako **Geometry** taldean, **Pick start** edo **Pick exit** eta piezan edo pieza gordinean klik batek puntua idazten dute; sortzaileak aurpegiaren izkina batera doitzen du. **Type X Y** aukera izkina automatikotik abiatzen da. Aukeratu eragiketa hau hutsune-eragiketa (pocket) baten ordez, garbitu beharreko eremua pieza gordinaren goialde osoa denean, eta ez piezaren barruko eskualde bat.

**Picks:** ez da hautaketarik behar. Lehenespenez, pieza gordinaren ingerada osoaren lauketa egiten du; hautaketek eremu txikiago batera mugatzen dute.

Aurpegi bat hautatzen duzunean, leihoko altueren legendak **Picked face** errenkada bat erakusten du **Cut** atalaren azpian: aurpegiaren altuera eta haren gaineko pieza gordina. Errenkadak ez du altuerarik aldatzen. Hautaketak planorik ematen ez badu, errenkadak zergatia eta horren ordez zer hautatu esaten du. Adibidez, "open body" (gorputz ireki) batek zulo bat du bere sarean: konpondu sarea, edo hautatu gorputz itxi baten aurpegi bat. Bista estu batean, errenkadak bi lerro hartzen ditu, edo altuera edo arrazoia bakarrik erakusten du.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Cut Z | ereduaren goialdea + 0 (pieza gordinaren goialdea + 0, piezarik kargatu ez denean) |
| Altuerak | Stage down to Cut Z (Top Z, Stepdown) | aktibatuta: Top Z hutsik (pieza gordinaren goialdetik), Stepdown 0.5 mm |
| Altuerak | Hondoko soberakina | 0 |
| Iraganaldiak | Iraganaldi-zabalera (Y tartea) | 3 |
| Iraganaldiak | Zuloak | Gainetik altxatuta igaro (edo Ebaketa airean zehar jarraitu, uharteen gainetik altxatu; Ebaketa zuzen jarraitu, altxatu gabe) |
| Iraganaldiak | Iraganaldiaren hasiera | Auto, ez da erabiltzen: errenkadak ertzetik ertzera doaz, beraz ez dago barrutik edo kanpotik hasteko ordenarik |

**Passes** atalean, aktibatu **Arc turns at row ends** lauketa-errenkaden arteko itzuliak biribiltzeko. **Arc radius = half the row spacing** aukerarekin, itzulia zirkunferentziaerdi bat da, sartzen den lekuan. **Arc radius** txikiago bat ezartzeko, garbitu kontrol-lauki hori. Lekua dagoen tokian, CamCraft-ek bi arku laurden lotzen ditu lauketa-eremutik kanpoko mugimendu zuzen batekin.

**Do not touch** **Geometry > Boundary > Boundaries** atalean dago. Aukeratu **Pick protected**, hautatu ereduaren aurpegiak edo ertz-kateak, eta ondoren aukeratu **Done** eta **Apply**. **Clearance** balioak tartea gehitzen du erreminta-muntaia osoaren inguruan (hortzak, kirtena eta erreminta-etxea). Lauketa-errenkadak babestutako elementuetara iritsi aurretik gelditzen dira, maila guztiek tarte segurua gordetzen dutenean; hango materiala lauketarik gabe geratzen da. Babestutako elementu batek beheko lauketa-maila bat edo gehiago blokeatzen dituenean eta, ondorioz, lauketa **Cut Z** baino gorago geldituko litzatekeenean, CamCraft-ek eragiketa errefusatu egiten du, mezuan izendatuta (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), ohar batekin soilik laburrago gelditu beharrean. Maila bakar batek ere lauketarako leku segururik ez duenean, CamCraft-ek mezu honekin errefusatzen du: `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Babestutako elementuak nabarmenduta geratzen dira eragiketa hautatuta dagoen bitartean.

**Iraganaldi-zabalerarik handiena.** Face eragiketak errefusatu egiten du erremintak errenkada bakarrean garbitzen duena baino iraganaldi-zabalera handiagoa: nerbio bat geratuko litzateke bi errenkaden artean. Muturreko fresa batek bere diametroa garbitzen du. Fresaketa-erreminta toriko (bull-nose) batek bere zati laua garbitzen du, hau da, diametroa ken bi izkina-erradio: 1 mm-ko izkina-erradioa duen 10 mm-ko fresaketa-erreminta toriko batek gehienez 8 mm onartzen du. Plakatxodun lauketa-fresa batek puntako ebaketa-diametroa (DC) ken bi punta-erradio garbitzen du, ez ebaketaren goialdeko diametro zabalagoa: DC 50 eta 0.8 mm-ko punta biribildua dituen 45 graduko fresa batek gehienez 48.4 mm onartzen du. Face berri bat 3 mm-rekin hasten da erreminta guztietan; beraz, ezarri iraganaldi-zabalera txikiagoa 2 mm-ko muturreko fresa batentzat. Errenkada bakarra behar duen aurpegi batek ez du iraganaldi-zabalerarik irakurtzen.

**Zati lauak iristen ez duena.** Fresaketa-erreminta toriko batek edo sarrera-angelua duen fresa batek materiala uzten du Cut Z gainean, bere zati laua iristen ez den lekuan: horma batean zehar, errenkada bakarra behar duen eta zati laua baino zabalagoa den aurpegi baten ertzetan zehar, eta zubiz gaindituriko zulo baten ondoan. Eragiketa orduan osatu gabe gisa agertzen da, eta haren oharrak neurria ematen du: banda baten zabalera, izkina-gailur baten altuera eta zabalera, edo zuloen ondoko eremua. Muturreko fresa lau batek ez du halako gailurrik uzten.

**Ohiko ukapenak:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (iraganaldi-zabalera horrek erreminta iristen ez den bandak uzten ditu); "staged facing needs a positive stepdown" (mailakako lauketak iraganaldi-sakonera positiboa behar du); "Top Z (first cut level) is below Cut Z" (Top Z, lehen ebaketa-maila, Cut Z azpitik dago); "clearance plane not above the first cut level" (lasaiera-planoa ez dago lehen ebaketa-mailaren gainetik); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (ezin da aurpegia Cut Z mailaraino landu babestutako elementuak ukitu gabe).

<a id="2d-contour"></a>

## 2D Contour

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Horma baten inguruan jarraitutako profil desplazatu baten goiko bista.](../../../operation-paths.svg#Contour)

**Zertarako:** horma bat, barrukoa edo kanpokoa, maila-multzo batean jarraitzeko: profilak, abatzak eta zuloak. Aukeratu hau hutsune-eragiketa baten ordez horma bakarrik ebaki behar denean.

**Hautapenak:** aurpegiak edo ertz-kate itxiak hormarako; kate ireki bat muga ireki gisa gehi daiteke.

**Contour orria.** 2D Contour eragiketak zutabe bakarreko orri bat du, ez fitxak. Goiko egoera-bandak egoera-hitz bat ematen du: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** edo **Blocked**. Haren azpian, sei talde tolesgarrik dituzte ezarpenak: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** eta **Accuracy and output**. Tolestutako talde batek bere balioen lerro bakarreko laburpena erakusten du, eta arazo bat duen taldeak abisu-marka bat. Altuera-errenkada bakoitzak (**Clearance**, **Retract**, **Top**, **Bottom**) bere emaitza azpian erakusten du, loturaren piezaren zero-puntuan neurtutako Z gisa; piezaren zero-puntuko Z balio bat eman ezin denean (biratutako edo iraulitako WCS bat, edo pieza ardatz nagusian duen WCS bat), munduko Z balioa erakusten du eta zergatia esaten du. **Generate**, **Apply** eta **Close** orriaren oinean daude; **Rename**, **Clear toolpath**, **Discard edits** eta **Delete operation**, berriz, haren menu gehigarrian.

**Finish in this operation** (Passes taldea) aukerak akabera-ebaketen sekuentzia bat egiten du arbastu-iraganaldiaren ondoren. Desaktibatuta, eragiketak ez du akabera-erregistrorik. Aktibatuta, balio hauekin hasten da: 0.25 mm-ko **Finish allowance** (`A`), hau da, akabera-iraganaldiek **Stock to leave** `S` geruzaren gainetik kentzen duten material erradiala; **Finishing passes** (`N`) 1 (1 eta 64 artean); eta **Spring passes** 0 (0 eta 4 artean).

- **Banda erradialak:** arbastu-bandaren ebaketa `S + A` balioan egiten da; `i` akabera-iraganaldi bakoitzak (`1..=N`) `S + A * ((N - i) / N)` balioan ebakitzen du, azken akabera-iraganaldia `S` balioan gera dadin; eta akabera-iraganaldi errepikatu (spring pass) bakoitzak hormaren azken ibilbide hori errepikatzen du `S` balioan. Amaierako **Stock to leave** (`S`) horman eta hondoan geratzen da. Adibidez, `S = 0` mm, `A = 0.30` mm, `N = 2` eta akabera-iraganaldi errepikatu `1` erabilita, banden soberakinak `0.30, 0.15, 0, 0` mm dira: arbastu-bandak `0.30` mm uzten du, 1 akabera-iraganaldiak `0.15` mm uzten du, 2 akabera-iraganaldiak `0` mm-raino (`S`) ebakitzen du, eta akabera-iraganaldi errepikatuak `0` mm-ko hormaren ibilbide hori errepikatzen du. `S = 0.10` mm balioarekin eta `A`, `N` eta akabera-iraganaldi errepikatu berberekin, banda bakoitza `0.10` mm handiagoa da (`0.40, 0.25, 0.10, 0.10`) eta akaberarako uzten den `0.10` mm material geratzen da; `A` akabera-soberakina arbastu-bandaren eta `S` balioaren arteko materiala da, ez amaierako soberakina.
- **Finish feed:** **Override finish feed** aukerak (Tool taldea), gaitzen denean, uneko **Feed** aitzinapena **Finish feed** eremura kopiatzen du, eta gero balio horri eusten dio, **Feed** eremuan ondoren egiten diren aldaketak gorabehera; aukera garbitzean, akabera-iraganaldiek eta iraganaldi errepikatuek berriro **Feed** balioa hartzen dute. Gainidatzitako balioa eragiketan geratzen da sekuentzia desaktibatuta dagoen bitartean.
- **Sarrera- eta irteera-mugimenduak, atzeratzeak eta ukapenak:** banda bakoitzak eragiketaren sarrera- eta irteera-mugimenduen ezarpenak berrerabiltzen ditu, eta banda erradialen artean lasaiera-planoraino atzeratzen da. Erremintaren erradio-konpentsazioaren (G41/G42) lehendik dauden murrizketak aplikatzen dira, eta ondorengo banda baten ebaketa garbia ezin bada egin, eragiketa ukatu egiten da, haren izena aipatuta.
- **Noiz erabili eragiketa bereizi bat:** erabili arbastu- eta akabera-eragiketa bereiziak akaberak beste erreminta bat edo beste sartze-estrategia bat behar duenean, eta erabili **2D Pocket** akabera-iraganaldi bereizi bat hutsunearen eremua garbitzeko, eremua garbitzen duen ibilbide bat errepikatu beharrean. Apply botoiak MCPk erabiltzen duen edizio desegingarri beraren bidez bidaltzen ditu balioak, eta balio oker bat ukatu egiten da, haren izena aipatuta.

Kokatutako DXF profil batean, bozeto-kate ireki bakoitzak **Centerline**, **Left** edo **Right** aukera du **Per-chain overrides** atalean. Left eta Right aukerek erremintaren zentroa katetik distantzia honetara jartzen dute: fresaren erradio bat gehi **Stock to leave**. Inportazio-ordenan katearen lehen primitiboak zehazten du haren noranzkoa. Zuzeneko entitateak zabaldutako INSERTen aurretik doaz; bloke baten elementu propioak habiaratutako INSERTen aurretik doaz. Ispilatzea aukera hau baino lehen aplikatzen da. Noranzko nahasiak dituzten primitiboek ez dute marraztutako noranzko bakarra; beraz, egiaztatu jakinarazitako muturrak eta aurrebista. Left eta Right aukerek **Reverse** aplikatu ondorengo noranzko hori erabiltzen dute; eragiketaren aldeko fresaketaren ezarpena aldatzeak ebaketa-noranzkoa aldatzen du, ez hautatutako alde fisikoa. Centerline aukerak katearen gaineko lehendik dagoen ibilbidea mantentzen du. Left/Right aukera esplizitu batek lehentasuna du kate horretan eragiketaren Side ezarpenaren gainetik. Bozeto-kate itxiek beren Auto, Inside eta Outside aukerak mantentzen dituzte.

Geometria berriro hautatzeak edo jatorria aldatzeak jada hautatuta ez dauden kateen heredatutako Left/Right aukerak kentzen ditu; Undo komandoak jatorria eta haren aukerak batera leheneratzen ditu. Inside/Outside edo Reverse errenkada zahar inaktiboek ez dute eraginik. Esplizituki emandako Left/Right errenkada batek hautatutako kate ireki bat izendatu behar du; bestela, ukatu egiten da, haren izena aipatuta, baita proiektu bat ireki ondoren ere. Hautatutako profila irakurri ezin bada, CamCraft-ek haren aukerak gordetzen ditu eta irakurketa-errorea jakinarazten du, isilean garbitu beharrean.

MCPk ezarpen bera erabiltzen du hemen: `set_operation_geometry`. `sketch_chain` hautapen batek `"side":"left"` edo `"side":"right"` eraman dezake, eta aukeran `"reverse":true`. Erdiko lerro irekirako, utzi `side` eremua kanpoan, edo eman `null`. Bozeto-kate ireki baterako, `list_features` komandoak `drawn_start` eta `drawn_end` itzultzen ditu munduko koordenatuetan. Aukeratu Left/Right `drawn_start` puntutik `drawn_end` punturantz begiratuta, eta gero aplikatu Reverse. Kate itxi batean bi eremuak null dira. `start` eta `end` eremu zaharragoek beren ordena kanonikoa mantentzen dute lehendik dauden bezeroentzat eta aldaketarik gabeko, ezarri gabeko erdiko lerroaren ibilbidearentzat; ez dute marrazkiaren noranzkoa adierazten. Kate ireki batean Inside/Outside eta kate itxi batean Left/Right ukatu egiten dira, katearen izena aipatuta. Kate bakoitzeko aukera hauek ez dituzte aldatzen **Boundaries** ataleko materialaren aldearen ezarpenak, eta ez dira aplikatzen 2D Chamfer (alaka) eragiketan.

Aldea ezarrita duen bozeto-kate bat bere burua ukitzen badu, bere gainetik itzultzen bada edo desplazamendu tolestua badu, ukatu egiten da, katearen izena aipatuta. Haren ibilbide nagusiak, murgiltzeak, sarrera- eta irteera-mugimenduek eta horien luzapenek, ebaketa-sakoneran, gutxienez fresaren erradioa gehi **Stock to leave** distantziara egon behar dute hautatutako horma itxietatik eta aldea ezarrita duten horma irekietatik. Ukitze arinerako onartzen den tartea 0.01 mm eta desplazamendu horren erdia, bietatik txikiena, da; benetako kontaktua hala ere ukatu egiten da. Horma horren beste tarte bat gurutzatzen duen sarrera- edo irteera-mugimendua ukatu egiten da, baita pieza gordina soilik duten lanetan ere. Kate itxien ibilbideak aldea ezarrita duten horma irekiekin ere egiaztatzen dira, ebaketara eramaten denean haien jatorriaren goiko altuera barne. Ukapen batek horma eta ebakitzen ari den katea izendatzen ditu, edo taldea dela dio iraganaldi bakarrean hainbat begizta itxi ebakitzen direnean. Ezarri gabeko erdiko lerro irekiak ez dira hormak, eta eskatutako mugimendua mantentzen dute, baina haien azken ebaketek ere eragiketa bereko aldea ezarrita duen horma bat saihestu behar dute. Nahita gurutzatu nahi baduzu, erabili erdiko lerroaren eragiketa bereizi bat. Aldea ezarrita duen kate irekirik ez badago, lehengo portaera ez da aldatzen. Ezarri gabeko erdiko lerroek lehendik dituzten ukapen-mezuak ere mantentzen dituzte. Tabs (pieza eusten duten material-zubi txikiak) eta jatorriaren hasiera-/irteera-hautapenak ere ukatu egiten dira ibilbide horretarako. Kate irekien zenbakizko kontroleko/higadurako konpentsazioaren lehendik dauden egiaztapenak aplikatzen dira oraindik; sarrera- eta irteera-mugimenduek, sakonera-mailek, sartzeek eta loturek lehengo portaera mantentzen dute. Ikuskatu aurrebista eta sortutako ibilbidea postprozesatu aurretik.

Hormaren egiaztapen gehigarri hauek korda bidezko hurbilketak erabiltzen dituzte, ez kurbarako distantzia zehatza. CL arkuek 0.001 mm-ko korda-gezia eskatzen dute; DXF kateen laginek 0.0001-0.0005 mm eskatzen dute, eragiketaren perdoiaren arabera. Lagintzaile bakoitzak arku bat gehienez 1024 segmentutara mugatzen du. Eskatutako errore horiek lortzen direnean, benetako tartea laginketaren emaitza baino 0.0015 mm inguru txikiagoa izan daiteke, ukitze arinerako onartzen den tarteaz gain. Arku oso handi batean, lagintzailearen mugek haren kordak zehaztasun gutxiagokoak bihur ditzakete. Orduan egiaztapenak tarte handiagoa eskatzen du; beraz, muga horrek balio du oraindik. Sartzeko arku bertikal bat (XZ edo YZ) materialaren gain-gainean uka daiteke, bere korda-errorearen bikoitzaren barruan. Aldea ezarrita duen kate ireki baten kordak kurbatik gehiegi desbideratzen badira haren ibilbidea bera egiaztatu ahal izateko, katea ukatu egiten da, haren izena aipatuta. Zatitu kurba hori arku laburragoetan. Kate itxi bat ez da honengatik soilik ukatzen; aldea ezarrita duen ebaketa bat haren ondora hurbiltzen denean bakarrik ukatzen da.

Jatorrizko plano batean inportatutako geometria, geruzak edo marrazte-ordena aldatzeak zaharkituta uzten du Left/Right katea duen eragiketa. Horrek barne hartzen ditu hautatu ez dituzun kateak, eta kateen ID guztiak mantentzen dituzten aldaketak. Sortu berriro.

**Do not touch** erabiltzean, aurrebistak ibilbide nominala erakusten du oraindik. Babestutako elementuak irakurtzen ditu, sorkuntzaren erabakiarekin bat etortzeko; Generate botoiak eremu babestuek moztu ondoren geratzen den ebaketa-ibilbidea egiaztatzen du. Work offset-a (makinan gordetako piezaren zero-puntua) okertuta duen lotura batean, aurrebistak Generate-k ukatzen duen ibilbide bat erakuts dezake.

| Taldea | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Side | Auto (Inside, Outside); hautatutako eraztunen arabera, Auto aukerak Inside har dezake, eta hala adierazten du |
| Altuerak | Atzeratzea (iraganaldien artean) | pieza gordinaren goialdea + 10 |
| Altuerak | Iraganaldi-sakonera | 5 |
| Altuerak | Hondoko soberakina | 0 |
| Iraganaldiak | Akaberarako uzten den materiala | 0 |
| Iraganaldiak | Euste-zubien kopurua / zabalera / altuera | 0 / 5 / 1 |
| Lead in / Lead out | Sarrera-/irteera-mugimendua | Linear, luzera 8 (None, Arc, Tangential, Perpendicular) |
| Lead in / Lead out | Sarrera | Plunge, helize-erradioa 1 |
| Zehaztasuna eta irteera | Perdoia | 0.01 |

Euste-zubi bat ez da ebaketa baino altuagoa izan behar. Euste-zubiak aktibatuta daudenean, ebaketa-sakonera (Top Z ken Bottom Z) baino handiagoa den zubi-altuera errefusatu egiten da, eta mezuak izendatu egiten du, adibidez "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)"; beraz, zubi gaineko jauzia ezin da inoiz lasaiera-planotik gora igo.

**Euste-zubien posizioak.** Lehenespenez, euste-zubiak eraztun itxi bakoitzaren inguruan uniformeki banatzen dira. Zubi bakoitza lanak behar duen lekuan jartzeko, adierazi haren posizioa ereduko X/Y puntu gisa: MCPn, `edit_operation`, `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` parametroekin (kopuruak posizioen kopurua izan behar du); proiektu-fitxategiak `picks.tabs` atalean gordetzen ditu, eta halako fitxategia 104 bertsio gisa gordetzen da, CamCraft zaharrago batek errefusatu dezan, zubiak tarte berdinetan banatu beharrean. Oraingoz, Contour orriak zubien kopurua baino ez du erakusten. Posizio bakoitza hurbilen duen eraztun itxiari dagokio - hautatu horman edo haren ondoan, erremintaren ibilbidetik gehienez erremintaren diametroa halako bat eta erdi gehi akaberarako uzten den materialaren distantziara - eta zubi bat han zentratzen da. Zubi-kopuruak zubiz hornituko lukeen eraztun orok - zubiaren goialdetik behera ebakitzen den eraztun bakoitzak, eta eredu osoaren ingeradan sakonera-banda guztietako eraztunek - gutxienez posizio bat behar du: posiziorik gabeko eraztun batek bere pieza askatu lezake; beraz, ingerada errefusatu egiten da eta errefusaren kokapenak eraztun hori markatzen du. Zubirik sartzen ez den eraztun bat baino ez da osorik geratzen zubiaren goialdetik behera, zubi-kopuruarekin gertatzen den bezala. Errefusa-mezu batek zubia zerrendako zenbakiaren bidez izendatzen du. Zubiak kopuru bidezko zubiaren arau bera betetzen du: zubiaren goialdetik behera, haren zabalera gehi erremintaren diametroa ebaki gabe uzten da; zabalago uzten da izkina batek edo sarrera- edo irteera-mugimendu batek zabalerari eusteko hala behar duenean, eta ez da inoiz lekuz aldatzen. Arauak bete ezin duen posizio bat errefusatu egiten da, mezuak izendatuta, eta ez da ezer ebakitzen: eraztun guztietatik kanpoko posizioa; gainjartzen diren edo bat bihurtzen diren bi zubi; bere eraztuna baino luzeagoa den zubi bat; zubiaren goialdetik behera ebakitzen ez den eraztun bat; beste ebaketa batek ebakitzen duen zubi bat. Oraingoz, adierazitako posizioak errefusatu egiten dira kasu hauetan: adierazitako posizioez gain hasiera-puntu bat dagoenean, ingerada inklinatu batean (3+2), DXF bozeto-iturburu batekin, tarte irekietan eta **Do not touch** elementuekin; posizioak ikuspegian hautatzea eta Contour orriko zerrenda bat hurrengo fasean etorriko dira.

**Side Auto hautatutako eraztun batean** aukerak pieza eraztunaren beraren mailan irakurtzen du. Hautapenen altuera-tartearen goialdearen azpi-azpian eta behealdearen gain-gainean begiratzen du, eta zein aldetan dagoen materiala aztertzen du. Beraz, zulo itsu baten ertzaren ebaketa barrutik egiten da, nahiz eta goitik begiratuta zuloaren hondoak piezaren ingerada betetzen duen. Bi mailak bat ez badatoz, edo materiala bi aldeetan badago, Auto aukerak errefusatu egiten du, mezuan izendatuta: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Orduan, ezarri zuk zeuk Side. Maila batek ere ez badu materialik erakusten ez alde batean ez bestean (xafla-pieza bat), piezaren ingeradak erabakitzen du.

Hautatutako aldea maila guztietan piezaren barruan geratzen den eraztun hautatua ere errefusatu egiten da, goiko planoa bakarrik airean ebaki beharrean. Adibidez, Outside zulo baten horman: mezuak eraztuna, piezaren goialdea eta konponbidea izendatzen ditu: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Eredu osoaren Contour bat ez da aldatzen. Eredu osoaren Contour batek bi ingeraden ekortzeen artean materiala zutik uzten duenean, ohar batek lekua eta altuera izendatzen ditu ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Erremintaren ibilbidea bera da; kendu material hori Pocket eragiketa batekin, edo egiaztatu horma zutik iraun daitekeela.

Piezan hautatutako tarte ireki batean, ebaketa haren aire-aldean egiten da, erremintaren erradioa gehi akaberarako uzten den materiala desplazatuta. Pieza gordinean hautatutako tarte baten kasuan, berriz, **Side** aukerak erabakitzen du desplazamendua: Inside pieza gordinerantz doa, eta Outside pieza gordinetik urruntzen da. Auto piezatik urruntzen da; horretarako, pieza zein aldetan dagoen argi egon behar du maila guztietan. Alde anbiguoa errefusatu egiten da. Ikuskatu sortutako ibilbidea postprozesatu aurretik. CamCraftek errefusatu egiten du tarte ireki bat, haren aire-aldea aldatzen bada edo haren desplazamenduak gorde beharreko pieza ebakitzen badu. Iturburua pieza duen tarte batek ondoan piezaren materialik ez badu, erdiko lerrotik jarraitzen du, eta ibilbidearen oharrek hala adierazten dute.

**Passes** atalean, aktibatu **Arc turns at corners** aire aldera biratzen diren izkinak biribiltzeko. Piezarantz biratzen diren izkinak zorrotz geratzen dira, eta ibilbidearen oharrek identifikatzen dituzte. **Arc radius = tool radius** ezarpen automatikoa da. Kendu haren marka **Arc radius** balio bat sartzeko.

Barruko **Ramp** sarrera bat sarrera-mugimenduan eta eraztunean zehar jaisten da, sarrera-angeluan. Sarrera-angelua ezarri gabe badago, 3 gradukoa da, lotura-angelua edozein dela ere. Arrapala horretarako leku gutxiegi badago, ibilbideak ordezkapenaren berri ematen du eta murgiltze-aitzinapena erabiltzen du. Irakurri sortutako sarrera-oharrak.

Kanpoko ingerada batean, **Ramp** ere sarrera-mugimenduan eta eraztunean zehar jaisten da maila bakoitzera. **Helix** aukerak arrapala bera erabiltzen du, ez helize-formako orbita bat; ibilbidearen ohar batek behin azaltzen du ordezkapena. Lehenetsitako **Plunge** ez da aldatzen. Mailan euste-zubiak daudenean, edo sarrera-mugimendua eta eraztuna arrapala-angelurako laburregiak direnean, ibilbideak azal-azaleko murgiltze bat erabiltzen du sarrera-mugimenduan, eta arrazoia izendatzen du. Ikuskatu ohar horiek eta sortutako jaitsiera. Horrek ez du hitzematen sakonera bereko eraztun guztien artean arrapala bat egongo denik.

Kanpoko ingerada batean, **Arc** sarrera bat hormaren ondoan jaisten da, lehen ebaketaren norabidean amaitzen den arku batean. Abiadura handiko desplazamendua pieza gordinaren goialdearen gaineko **Plunge height** altueran gelditzen da (lehenespenez 2 mm), beste sarreretan bezala. Ondoren, erreminta arkuaren hasieraraino jaisten da murgiltze-aitzinapenean. Arku osoa ebaketa-aitzinapenean egiten da, haren lehen zati malkartsua barne. Arkua motelago egiteko, ezarri **Entry feeds > Ramp / helix / arc feed**.

Sarrera-mugimendu kurbatu edo arku-formako baten gaineko arrapala sarrera-mugimenduaren airean geratzen da jaitsiera han sartzen denean, eta eraztunean jarraitzen du soilik sarrera-mugimendua hutsik dagoenean edo laburregia denean. Arrapalaren arku-zatiak arku helikoidal gisa idazten dira eragiketaren perdoiarekin, ez korda zuzen labur askoren gisa; arrapala-angelua bietan mantentzen da. Horrek hormaraino jarraitzen zuen lehengo arrapala ordezkatzen du.

Kontroleko edo higadurako konpentsazioarekin (**In control (G41/G42)** edo **Wear (G41/G42)**, **Accuracy and output > Cutter compensation > Compensation** atalean), Ramp eta Helix (helize) sarrerak (**Entry > Type**) edo maila-trantsizioak (**Linking > Level to level**) errefusatu egiten dira, eta mezuak izendatu egiten ditu (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Arrapala sarrera-mugimenduan eta eraztunean zehar jaisten denez G41/G42 aktibatu aurretik, kontrolaren erreminta-erradioaren edo higaduraren erregistroa ez zaio jaitsiera horri aplikatzen, eta jaitsierak ebaketa egin lezake akabatutako horman. Erabili **Plunge** edo **Arc** sarrera eta trantsizioa, edo aldatu **In computer** konpentsaziora; ez kendu konpentsazioaren egiaztapena ibilbide bat lortzeko.

**Kontroleko eta higadurako konpentsazioa ingerada ireki batean.** **In control** eta **Wear** aukerek materialaren aldea ezaguna den ingerada ireki batean ere funtzionatzen dute: Left edo Right ezarritako bozeto-kate bat, Inside edo Outside euste-muga duen muga ireki bat, eta piezan hautatutako ertz-tarte ireki bat, ondoan materiala duena. Erdiko lerro ireki batek ez du desplazamendua egiteko erreferentziako hormarik, eta errefusatuta jarraitzen du, mezuak izendatuta: ezarri gabeko bozeto-kate bat, bere erdiko lerroan dagoen muga ireki bat (containment On), edo ondoan piezaren materialik ez duen tarte bat. Horietarako, aukeratu **In computer**. G41/G42 sartzean aktibatzen da, eta G40 kodeak konpentsazioa ezeztatzen du irtetean; beraz, sarrera- eta irteera-mugimenduek lekua behar dute: gutxienez erremintaren erradioaren luzerako Perpendicular edo Linear mugimendu bat, edo, Arc edo Tangential mugimenduarekin, **Before lead-in** eta **After lead-out** luzapen bana (**Lead in / Lead out > Extensions**), bakoitza gutxienez erremintaren erradiokoa. Linear mugimendu bat mutur irekietatik harago luzatzen da airean; beraz, arteka ireki estu batean ere lerro paraleloetatik sar eta irten daiteke. Kontroleko edo higadurako konpentsazioarekin errefusatuta jarraitzen dute euste-zubiek, izkina-biribiltzeek, **Overlap past the start** aukerak, erreminta behean mantentzen duten loturek, Ramp eta Helix (helize) sarrerek eta piezaren lotura inklinatuek (3+2), baita **Do not touch** bidezko muxarratzeak eta, kontrol moduan, erremintarentzat estuegia den barruko izkinak edo arkuak ere.

<div class="guide-pair">

![Sarrera-mugimendurik gabeko 2D ingeradaren erremintaren ibilbidea, zuzenean piezaren izkinan murgiltzen dena](../../../images/guide/op-2d-lead-before.png) *Aurretik: Lead None ezarrita, zuzenean ingeradan murgiltzen da.*

![2D ingeradaren erremintaren ibilbidea, sei milimetroko arku-formako sarrera-mugimendua horman tangentzialki kurbatzen dela](../../../images/guide/op-2d-lead-after.png) *Ondoren: arku-formako sarrera-mugimendua pieza gordinik gabeko eremutik tangentzialki sartzen da.*

</div>

**Ohiko errefusak:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (zuloa erreminta baino estuagoa da: aldatu Side aukera Outside-ra edo hautatu erreminta txikiago bat); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (ezin da tartea ebaki: erremintaren diametroa baino estuagoa da); "a Contour's open boundary must be an open chain" (Contour eragiketa baten muga irekiak kate irekia izan behar du); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (konpentsazio hori ezin da sarrera edo maila-trantsizio mota horrekin erabili).

2D Contour eragiketak **Do not touch** aurpegiak eta ertzak onartzen ditu (Geometry taldea, **Boundaries**). Erreminta osoa haietatik aparte geratzen da ebaketetan, sarrera- eta irteera-mugimenduetan, lotura-mugimenduetan eta murgiltzeetan. Aparte geratu ezin den ebaketa errefusatu egiten da, eta mezuak izendatu egiten du.

**Akabera-sekuentzia.** **Finish in this operation** aktibatuta dagoenean (Passes taldea), Contour eragiketak akabera-sekuentzia bat ebakitzen du hautatutako eraztun itxietan, hautatutako tarte irekietan eta eredu osoko eta pieza gordineko iturburuetan. Arbastaketa-bandak akaberarako uzten den materiala gehi **Finish allowance** uzten duen distantzian ebakitzen du. Ondoren, akabera-iraganaldiak zati berdinetan hurbiltzen dira akaberarako uzten den materialeraino, eta akabera-iraganaldi errepikatu bakoitzak akaberarako uzten den materialaren distantzian ebakitzen du. Hondoan, banda guztietan akaberarako uzten den materiala geratzen da. Arbastaketa-bandak **Feed** aitzinapenarekin ebakitzen du; akabera-bandek eta iraganaldi errepikatuen bandek **Finish feed** aitzinapenarekin ebakitzen dute, edo Feed aitzinapenarekin balio berezirik ezarri ez bada, eta sarrera- eta irteera-mugimenduen aitzinapenek beren bandaren aitzinapenari jarraitzen diote. Banda bakoitza berriro planifikatzen da, bere sarrera- eta irteera-mugimenduekin eta sakonera-mailekin, eta erreminta lasaiera-planora igotzen da banden artean. Banda erradial bat osorik ebakitzen da, bere eraztun, tarte eta sakonera-maila guztiekin, hurrengo banda hasi aurretik. Ebaki ezin den banda batek eragiketa errefusarazten du, eta mezuak banda eta hormatik duen distantzia adierazten ditu, adibidez `rough band 1 of 2 at 6.0000 mm from the wall`.

Hautapen-zerrenda bakar batek eraztun itxiak eta tarte irekiak batera izan ditzake. Orduan, banda erradial bakoitzak lehenik bere eraztunak ebakitzen ditu eta ondoren bere tarteak, eta erreminta lasaiera-planora igotzen da bien artean. Material-zubiak, **Do not touch** elementuak, Control edo Wear konpentsazioa, 3+2 inklinazio bat eta DXF bozeto-iturburu bat errefusatu egiten dira sekuentziarekin, mezuak izendatuta, eta ez dira iraganaldi bakar gisa ebakitzen.

**Hasiera-puntua tarte ireki batean.** Piezaren edo pieza gordinaren tarte ireki batean hautatzen duzun hasiera-puntua ebaketa hasten den tartearen muturrean hartzen da. Puntua tartearen puntu bat da, ez erremintaren ibilbidearena. Beste muturrean, tartean zehar, edo bi muturrenak izan daitekeen hasiera batean egindako hautapena errefusatu egiten da, eta errefus-mezuak zein mutur hautatu behar den adierazten du.

**Irakurri ezin diren piezak errefusatu egiten dira.** Contour eragiketak ez du jada ebaketarik jakinarazten, ezta "the part is solid below it" (pieza solidoa da horren azpian) ere, piezaren sakonera-sekzio bat irakurri ezin denean. Eredu osoko, piezako, saihesteko eta hautatutako ibilbideek errefusatu egiten dute, eta mezuak sekzioa irakurri ezin dela adierazten du (adibidez, oskol ireki edo non-manifold bat). Normalizatzean ezer gabe geratzen den kanpoko ingerada bat ez da jada libretzat hartzen. Konpondu edo inportatu berriro eredua, eta sortu berriro.

**Erdian ebakitzen ez duten erremintak.** Erdian ebakitzen ez duen erreminta bat sarrera-mugimendu batean, edo maila batetik bestera, soilik murgiltzen da bere disko osoa loturan deklaratutako pieza gordinetik kanpo dagoen lekuan. CamCraft-ek pieza gordinaren estalki kontserbadore baten aurka egiaztatzen du hori, pieza gordinaren sarearen errorearen arabera handituta (barra biribil batek sarearen korden arteko benetako biribila hartzen du barne). Pieza gordinik deklaratu gabe, edo diskoa estalkiarekin gainjartzen den lekuan, murgiltzea errefusatu egiten da, eta mezuak izendatu egiten du; gauza bera gertatzen da sarearen zehaztasuna ezezaguna duen pieza gordin batekin.

**Aitzinapenaren hasiera-altuera.** Lead in / Lead out fitxako **Feed start** taldea, non murgiltze bat abiadura handiko desplazamendutik aitzinapenera aldatzen den, 2D Contour eta 2D Pocket eragiketek soilik irakurtzen dute. Beste edozein eragiketa motak adierazitako altuera bat errefusatzen du, eta mezuak izendatu egiten du (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** onartuta jarraitzen du mota guztietan. Aurreko bertsio batek beste mota batean adierazitako altuera batekin gordetako proiektu bat irekitzean, altuera Auto gisa irakurtzen da, eta kargatze-ohar batek eragiketaren izena ematen du.

## 2D Pocket

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Hutsune baten barrualdea garbitzen duten iraganaldien goiko bista.](../../../operation-paths.svg#Pocket)

**Zertarako:** eremu itxi baten barrualdea hondo bateraino garbitzeko, uharteak zutik utzita. Model orrialdeko **Detect pockets / slots** aukerak hutsuneak bilatzen ditu eta bat sortzen du errenkada bakoitzeko.

**Hautapenak:** hondo-aurpegi bat edo ertz-kate itxi bat; kate irekia errefusatu egiten da barne hartzeko edo kanpo uzteko muga baterako.

DXF profil batean, hautatu kate itxiak edo profilaren geruza bat. Profil bereko hautatutako beste kate baten barruan dagoen katea uharte bat da. Profil desberdinetako kateek ez dute inoiz uhartrik sortzen elkarren artean. Profil bateko hautatutako begizta batek beste profil bateko uharte bat inguratzen badu, uharte hori ere garbitzen du. Kate irekiak eta partzialki gainjartzen diren kateak errefusatu egiten dira hautatzen dituzunean, eta mezuak izendatu egiten ditu. DXF kateetan egindako hutsune batek ez du inklinaziorik onartzen. Kendu inklinazioa. Ezarri altuerak pieza gordinetik abiatuta, DXF profil batek ez baitu eredu-altuerarik. 2D Adaptive eta 2D Offset eragiketek hautapen berak onartzen dituzte.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Iraganaldiak | Estrategia | Auto (Zigzag, Waterline, Offset rings); Auto aukerak Waterline hartzen du ingerada biribila denean, eta Zigzag bestela |
| Iraganaldiak | Iraganaldi-zabalera | 3 |
| Iraganaldiak | Akaberarako uzten den materiala | 0 |
| Iraganaldiak | Karga optimoa (D-ren %) | 14.6 inguru (Offset rings aukerak erabiltzen du) |
| Iraganaldiak | Iraganaldiaren hasiera | Auto (Inside, Outside); Waterline eta Offset rings aukerek erabiltzen dute |
| Altuerak | Iraganaldi-sakonera | 5 |
| Altuerak | Hondoko soberakina | 0 |
| Lead in / Lead out | Sarrera | Helizea, 1 erradioa (Plunge, Ramp, Arc) |

**Postprozesatzeko txikiegia den urratsa.** Iraganaldien arteko tarteak (iraganaldi-zabalera, edo **Optimal load** aukerak ematen duen urratsa) gutxienez 0.001 mm izan behar du, hau da, postprozesatutako koordenatu batek erakus dezakeen urratsik txikiena. Urrats txikiago batek hitz berera biribiltzen diren mugimenduak sortuko lituzke, eta, beraz, edozein geometria eraiki aurretik errefusatzen da, mezu batek izendatuta ("stepover ... mm is below the 0.001 mm posting lattice", edo "optimal-load step ...").

**Ramp arrapala-angelurik gabe.** Arrapala-angelurik ezarri gabeko **Ramp** sarrera bat 3 graduko angeluan jaisten da lehen ebaketan zehar, inoiz ez aldapatsuago. Arrapala hori sartzen ez den lekuan, helize batek ordezten du, eta ibilbidearen oharrak adierazten du. Helizerik ere sartzen ez den lekuan, eragiketa errefusatu egiten da, eta mezuak arrazoia adierazten du ("entry refused: no ramp at the default ramp angle and no helix fits"); saiatu helize-erradio txikiago batekin edo beste sarrera batekin. Sarrera ez da inoiz pieza gordin solidoan murgiltzen arrapalaren ordez.

![2D Pocket eragiketa hautatuta, Passes parametro-panelarekin eta maila anitzeko hutsunearen erremintaren ibilbidearekin ikuspegi-leihoan](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Hutsune baten 2D zigzag erremintaren ibilbidea, lau koma bost milimetroko iraganaldi-zabalera handiarekin, iraganaldiak elkarrengandik urrun utzita](../../../images/guide/op-2d-stepover-before.png) *Aurretik: iraganaldi-zabalera handiagoak (4.5 mm) iraganaldiak elkarrengandik urrunago jartzen ditu.*

![Hutsune baten 2D zigzag erremintaren ibilbidea, bat koma zortzi milimetroko iraganaldi-zabalera txikiarekin, hondoa iraganaldi trinkoz betez](../../../images/guide/op-2d-stepover-after.png) *Ondoren: iraganaldi-zabalera txikiagoak (1.8 mm) iraganaldiak elkarrengandik hurbil biltzen ditu hondo osoan.*

</div>

<div class="guide-pair">

![Hutsune baten 2D waterline erremintaren ibilbidea, murgiltze bertikal zuzeneko sarrerarekin hutsunearen hondoraino](../../../images/guide/op-2d-entry-before.png) *Aurretik: Plunge sarrera zuzenean murgiltzen da Z ardatzean.*

![Hutsune baten 2D waterline erremintaren ibilbidea, sarrera helikoidal espiralarekin, hutsunearen sakonera bakoitzera pixkanaka jaitsiz](../../../images/guide/op-2d-entry-after.png) *Ondoren: Helix sarrera kiribilean jaisten da programatutako erradioan zehar.*

</div>

**Pass starts at** aukerak (Passes fitxa) eraztunen maila bakoitza non hasten den ezartzen du. 2D Offset eragiketako aukera bera da:

- **Auto** aukerak eremuaren erdialdetik kanpora ebakitzen ditu eraztunak. Eremuak uharte bat duenean eta eremuaren kanpoko ertza pieza gordinetik kanpo geratzen denean inguru osoan, Auto kanpoko ertzean hasten da, **Outside** aukerak bezala. Orduan, aldez aldeko ebaketa batek ez du askatzen uhartearen eta pieza gordinaren ertzaren arteko pieza gordinaren tira.
- **Outside** aukera eremuaren kanpoko ertzean hasten da eta barrurantz lan egiten du. Outside motako euste-mugarekin, kanpoko ertza pieza gordinaren ertza da.
- **Inside** aukera uhartearen edo piezaren horman hasten da eta kanporantz lan egiten du.

Eraztun-estrategiek soilik (Waterline, Offset rings) dute eraztunen hurrenkera. Pieza baten inguruko eraztun-iraganaldietan, sakoneran geratu ezin den eraztunen arteko lotura bat **Between passes** planora igotzen da (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** aukera lasaiera-altuerara igotzen da, eta **Retract plane** edo **Keep down** aukera atzeratze-planora igotzen da, eta planoa igoeren ohar taldekatuan izendatzen da. Waterline edo Offset rings estrategietan **Helix**, **Ramp** edo **Plunge** sarrera **Inside** edo **Outside** aukerarekin hautatzen bada, sarrera hori mantentzen da eta **Arc** gomendatzen duen ohartarazpen bakar bat sortzen da (`entry_not_recommended`). Zigzag errenkadek eta aurreko erremintak utzitako materialaren mekanizazioak beren hurrenkera eta lehengo loturak mantentzen dituzte. Haietan Inside edo Outside ezartzen duzunean, ibilbidearen oharrek aukera ez dela erabiltzen diote.

**Do not touch** aukera 2D Pocket eragiketari ere aplikatzen zaio, aurreko erremintak utzitako materialaren mekanizazioa barne. **Geometry > Boundary > Boundaries** atalean, aukeratu **Pick protected** eta hautatu ereduaren aurpegiak edo ertz-kateak. Aukeratu **Done**, ezarri **Clearance**, eta aukeratu **Apply**. Debeku-eremuak hortzak, kirtena eta erreminta-etxea babesten ditu ebaketetan, sarreretan, sakonera mantentzen duten loturetan, abiadura handiko loturetan eta amaierako lasaiera-igoeran. Clearance balioak tarte gehigarria eransten dio **Stock to leave** balioari. Leku segururik ez duen ebaketa errefusatu egiten da, eta mezuak izendatu egiten du; ikuskatu babestutako elementuen inguruan geratzen den materiala. `set_operation_do_not_touch` MCP tresnak babes bera ezartzen du.

Iraganaldi bakar bat ere irits ezin daitekeen izkinako azpijan planifikatu bat ez da osatutako ebaketa bat. Eragiketaren oharrek mugaren izkina identifikatzen dute: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Huts egindako izkina bakoitza behin izendatzen da, baita hainbat mailatan ere. Materiala izkina horretan geratzen da. Ikuskatu ibilbidea eta aldatu erreminta, muga edo azpijan-aukera, behar den moduan; sortu berriro eta egiaztatu postprozesatu aurretik.

**Entry positions (pre-drilled)** (Lead in / Lead out fitxa): etengailuaren gainean kurtsorea jartzean agertzen den testuak dio erreminta zuzenean murgiltzen dela lotura honetako aurreko zulaketa-eragiketa batek aurrez zulatutako zulo batean, zuloak erremintari maila horretaraino bidea libre uzten dionean; beste mailek haren gaineko Entry metodoa mantentzen dute.

**Erremintaren doikuntzari buruzko abisua editatzean:** 2D Pocket baten erremintak posiziorik ez duenean Generate aginduak ebakiko duen eremu zehatzaren barruan (erremintaren erradioa eta **Stock to leave** kendu ondoren), CamCraft-ek editatzean bertan ohartarazten du, sorkuntzak errefusatu arte itxaron gabe. Aholku bera agertzen da aplikazioan eragiketaren **Geometry** fitxan, eta goi-mailako `warning` eremu gisa MCP-ko `add_operation`, `edit_operation`, `set_tool` eta `set_operation_area` aginduen erantzunetan (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Edizioa, hala ere, ondo burutzen da, eta desegin egin daiteke. Ez da abisurik sortzen erreminta sartzen denean (adibidez, materialik ez dagoen tokitik ebakitzen duen **Outside** mugarekin), aurreko erremintak utzitako materialaren mekanizazioa aktibatuta dagoenean, edo sortzailearen eremua editatzean eraiki ezin denean (hala nola 3+2 inklinatutako erreferentzia-sistema batekin, biratutako WCS batekin edo bozeto-ingerada batekin); beraz, gutxi gorabeherako estimazio batek ez du inoiz abisurik sortzen baliozko hutsune baterako.

**Errefusatze ohikoak:** "pocket is narrower than the tool" (hutsunea erreminta baino estuagoa da; pieza baten inguruan pieza gordinetik ateratako banda baten kasuan, errefusatze-mezuak pieza gordinaren banda, erremintaren diametroa, horma bakoitzean akaberarako uzten den materiala eta, banda angeluzuzen batean, alboaren gutxieneko zabalera adierazten ditu, eta erreminta txikiago bat, pieza gordinaren marjina zabalago bat edo 2D Contour bat iradokitzen du); "stepover leaves bands the tool cannot reach" (iraganaldi-zabalerak erreminta iritsi ezin den bandak uzten ditu); eta hautapen bat, zeina "projects to a line from above and bounds no area" (goitik lerro gisa proiektatzen da eta ez du eremurik mugatzen).

Pocket, 2D Adaptive eta 2D Offset eragiketek piezaren bi ertz ireki ere erabil ditzakete banda baten horma gisa. Pieza gordinaren ingeradak haren muturrak ixten ditu. Bi hormek altuera berean berdinduta egon behar dute, eta bata bestearen ondoan joan behar dute, elkar gurutzatu gabe. **Extend past** aukerak bandaren mutur irekiak hormetan zehar luzatzen ditu, banda zabaldu gabe. Luzapena zero denean, erremintaren zentroa pieza gordinaren ertzetik erradio bat barrurago gelditzen da; gutxienez erradio bateko luzapenak ertz hori gainditzen du. Errefusatu egiten dira hautapen irekiak eta itxiak nahastea, banda anbiguoak eta erremintaren On edo Outside muga.

U formako arteka itsu batek bere hondoko aurpegia edo goiko hiru ertzak erabil ditzake. Bi alboko hormek eta mutur itxiak arteka definitzen dute; pieza gordinaren ingeradak haren aho irekia ixten du. **Extend past** aukerak aho hori pieza gordinaren ertzetik harago irekitzen du. Errefusatu egiten dira horma bat falta izatea, altuera desberdineko hormak edo aho anbiguo bat.

**Arc turns at corners and links** aukerak hutsune-familiako eragiketen izkinak biribiltzen ditu. Haren aukerako **Arc radius**, adierazten ez bada, erremintaren erradioa da. Adierazitako erradioak gutxienez 0.01 mm izan behar du, eta ezin da erremintaren erradioa baino handiagoa izan. Ibilbidearen oharrek biribiltzeak izkinetan utzitako materialaren berri ematen dute. Adaptive eragiketaren Trochoidal metodoak aukera hau errefusatzen du, haren begiztek dagoeneko ematen baitute arku-mugimendua.

**Passes** fitxako **Rest machining** aukerari esker, erreminta txikiago batek aurreko arbastaketak utzitakoa ebaki dezake. Gaitu, aukeratu **Rest stock from > Previous operations** eta sakatu **Apply**. CamCraft-ek lotura honetako aurreko eragiketek ebaketa-sakonera bakoitzean utzitako materiala irakurtzen du; aurreko erremintaren eskuz sartutako kotak ezkutatu egiten ditu. **Rest allowance** aukerak hondar-materialaren eremua handitzen du, aurreko ebaketarekin gainjar dadin. Adibidez, arbastu hutsune bat 12 mm-ko fresa batekin, eta ondoren jarri 6 mm-ko Pocket bat, geratzen diren izkinak garbitzeko. Sortu programa ordenan. Aurreko eragiketek sakonera horietan ezer garbitu ez badute, hutsune osoa ebakitzen da; ezer geratzen ez bada, sorkuntzak "no rest material" (ez dago hondar-materialik) jakinarazten du.

Aurreko erremintak utzitako materialaren mekanizazioak Waterline, Offset rings eta Zigzag onartzen ditu; Auto aukerak Waterline erabiltzen du. Pocket Adaptive estrategia zaharra errefusatu egiten da. Aurreko eragiketen erreminta-ibilbideak falta badira edo zaharkituta badaude, errefusatu egiten da, eta mezuak izenez aipatzen ditu: "generate the program in order" (sortu programa ordenan) edo "regenerate the program in order" (sortu berriro programa ordenan). Erregistratutako ebaketa bat duen aurreko eragiketa ezabatu gabe desgaituta (suppressed) badago ere, errefusatu egiten da; gaitu berriro, edo aukeratu **Entered tool**, zeinak zuk idazten dituzun kotez fidatzen baita aurreko ebaketak irakurri beharrean. Previous operations aukeran oinarritutako hondar-mekanizazioa errefusatu egiten da Pocket inklinatu batean; kendu inklinazioa edo erabili Entered tool. Aurrez zulatutako sarrera eta hondar-materialaren mekanizazioa ezin dira konbinatu; desaktibatu bietako bat.

**Hondoa zeharkatzen duen zulo bat ez da uharte bat.** Hutsune baten hautatutako hondoan irekitzen den zuloa gainetik ebakitzen da, ez da uharte gisa zutik uzten: aldez aldeko zulo baten gaineko abeilanaketa zilindrikoa abeilanaketan sartzen den erreminta batekin husten da, eta hondoan zuloak dituen arteka batean ez da nerbiorik geratzen zeharka. **Detect pockets / slots** aukerak (eta MCP-ko `detect_pockets` tresnak) hondoaren gainetik materiala zutik duten barruko eraztunak bakarrik zenbatzen dituzte uhartetzat, eta gainerakoak `holes` gisa zerrendatzen dituzte.

**Hutsune ireki bat bere ertz irekitik harago ebakitzen da.** Hautatutako hondo baten gaineko 2D Pocket batek ertz ireki bakoitza gainditzen du, haren haraindian piezaren materialik ez dagoenean: erremintaren zentroa ertzetik harago joaten da erremintaren erradio erdia; beraz, fresak erradio bat eta erdi gainditzen du ertza, eta ez du geruza mehe bat uzten ertzean zehar, ezta materialik ere horma batek ertzarekin bat egiten duen izkinetan. **Stock to leave** hormei bakarrik aplikatzen zaie, ez ertz irekiari. Hutsune itxia ez da aldatzen, ezta zuk zeuk **Boundaries** aukerarekin marraztutako eremua ere. Erreminta baino pixka bat zabalagoa den koska irekia ebaki egiten da; erreminta baino estuagoa den koska errefusatu egiten da, eta mezuak izenez aipatzen du (berdin 84 gradu inguru baino gutxiagoko barne-izkina zorrotza duen hautatutako hondo irekia ere). 3D Pocket eragiketak arau bera aplikatzen du hautatutako aurpegietan.

<a id="pre-drilled-entry"></a>

### Aurrez zulatutako sarrera

**Entry positions (pre-drilled)** aktibatuta dagoenean, 2D Pocket, 2D Adaptive, 3D Pocket eta Slot eragiketak zuzen murgiltzen dira lotura berean haien aurretik dagoen Drill eragiketa batek egindako zulo batetik behera. Beste edozein eragiketa-motak etengailua errefusatzen du, eta mezuak izenez aipatzen du. Zuloa egiaztatuta dagoenean bakarrik erabiltzen da:

- zulatutako zuloa gutxienez erremintaren diametroa gehi 0.1 mm alde bakoitzean da;
- aurretik doan programak utzitako materiala irekita dago erremintaren diskoaren azpian, sartzen den mailaraino;
- barautsaren puntako konoa diskoa baino zabalagoa den tokian bakarrik hartzen da kontuan.

Egiaztatu gabeko zulo bat ez da inoiz materialik gabeko hutsarte gisa hartzen. Zulorik egiaztatzen ez denean (aurretik Drill eragiketarik ez, barauts estuegia, mailaren gainetik amaitzen den zuloa, erdian ebakitzen ez duen erreminta, 3+2 posizioa), zuk aukeratutako Entry metodoak bere horretan jarraitzen du, eta ibilbideko ohar batek zergatia adierazten du.

- **2D Pocket:** ebaketa abia daitekeen zulo egiaztatua erabiltzen da; maila bakoitza hartatik behera murgiltzen da.
- **Slot:** ibilaldia zulotik hurbilen dagoen puntuan zatitzen da: buztana aurrerantz ebakitzen da, eta gero burua alderantzizko noranzkoan ebakitzen da, zulotik behera beste sarrera bat egin ondoren. Hondo biribileko artekak (0 baino handiagoa den **Floor radius** batekoak) oraindik ez ditu zuloak irakurtzen, eta mezu batek hala dio, izenez aipatuta.
- **2D Adaptive:** Spiral plana zulotik hazten da, erremintaren diskoa abiapuntuko zulotzat hartuta, eta maila bakoitza hartatik behera murgiltzen da, helizerik eta arrapalarik gabe. Horretarako behar dira azken ebaketa-mailaraino irekita dagoela egiaztatutako zulo bat, fresaren zentroaren eremuaren mugatik gutxienez 0.05 mm barrurago dagoen zentro bat, erdian ebakitzen duen erreminta bat eta **Pass starts at** aukeran Auto. Aurreko erremintak utzitako materialaren mekanizazioak, Trochoidal metodoak eta **Do not touch** elementuek oraindik ez dituzte zuloak irakurtzen, eta bakoitzak ohar batean adierazten du.
- **3D Pocket:** maila-segida arruntean, maila bakoitza zulo batetik behera murgiltzen da, baldin eta zulo hori mailaren planoraino irekita badago, haren zentroa mailaren fresa-zentroaren eremuaren barruan badago, eta handik eremu horren barruko korda bat planera iristen bada, planifikatutako iraganaldirik gurutzatu gabe. **Pass starts at** aukeran Inside edo Outside dagoenean, eta HSM plan batek hartzen dituen mailetan, bakoitzak bere sarrera mantentzen du.

**Eskuz idatzitako sarrera-puntu bat (2D Pocket).** Drill eragiketa batek egin ez duen zulo bat eskuz adieraz daiteke, MCP-ko `edit_operation` aginduaren bidez, `links.approach.predrilled_point` erabiliz (`x`, `y`, `diameter`, `bottom_z` eta `hole_exists`). Puntua `hole_exists: true` aukera esplizituarekin bakarrik onartzen da, zeinak esaten baitu zuloa benetan hor dagoela, eta aurrez zulatutako sarrera aktibatuta duen 2D Pocket batean bakarrik. Aukera hori gabe, beste eragiketa-mota batean, edo erabili ezin den zenbaki batekin, errefusatu egiten da, eta mezuak izenez aipatzen du. Sortzean, puntua errefusatu egiten da, zenbakiak adierazita, diametroa erremintaren diametroa gehi 0.1 mm alde bakoitzean baino txikiagoa denean, haren zentroa hutsuneak ebakitzen duen eremutik kanpo dagoenean, `bottom_z` ebaketa sakonenaren gainetik dagoenean, hutsunea 3+2 posizioan dagoenean, edo haren murgiltze-zutabea **Do not touch** babes-eremu batean sartzen denean. Onartzen den puntu bat aurreko Drill eragiketen zuloei gehitzen zaie; ibilbideak ohar bat du, puntua izendatzen duena eta zure aukeran oinarritzen dela esaten duena, ez baitu eragiketa batek ere egiaztatzen. Puntua editatzeak ibilbidea zaharkituta uzten du.

## 2D Adaptive

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Hutsune bateko begizta formako iraganaldien goiko bista, murgilketa erradial txikiarekin.](../../../operation-paths.svg#Adaptive2D)

**Zertarako:** hutsune baten arbastaketa, erremintaren gaineko alboko karga konstantearekin, iraganaldi-zabalera finko batek uzten duena baino sakonago eta azkarrago lan egin ahal izateko. Aukeratu Pocket eragiketaren ordez material gogorretarako edo arbastaketa sakonerako; Pocket eragiketaren mekanismo bera da, baina tartea kargak ezartzen du.

**Hautapenak:** Pocket eragiketan bezala. DXF profil batean, 2D Pocket eragiketaren hautapenak eta errefusatzeak aplikatzen dira.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Iraganaldiak | Karga optimoa (D-ren %) | 14.6 inguru |
| Iraganaldiak | Akaberarako uzten den materiala | 0 |
| Altuerak | Iraganaldi-sakonera | 5 |
| Lead in / Lead out | Sarrera | Helize, erradioa 1 |

Adaptive eta Offset rings estrategiek beren iraganaldien arteko tartea **Optimal load** x erremintaren diametroa eginez zehazten dute, ez iraganaldi-zabalera baten bidez. 2D Adaptive eragiketarako, edo Adaptive nahiz Offset rings erabiltzen duen 2D edo 3D Pocket baterako, `stepover` bat adierazten duen MCP edo script dei bat errefusatu egiten da, eta mezuak izenez aipatzen du: ezarri `optimal_load` (iraganaldi-zabalera / erremintaren diametroa, gehienez 0.5) eta utzi `stepover` kanpoan. Aurreko dei batek gordetako iraganaldi-zabalera ez da errefusatzen.

Helize-sarrera behar bezain etzana mantentzen da, haren ondorengo lehen itzulia planifikatzailearen karga-mugaren barruan gera dadin. Hari-neurri handiagoa muga horretan eusten da, eta erremintaren ibilbideak hala adierazten du ("adaptive: helix pitch held at ... mm"). Mugak helize batek post-prozesatzean eman ditzakeen baino bira gehiago eskatzen dituenean, hutsunea errefusatu egiten da, eta mezuak izendatu egiten du; erabili arrapala- edo murgiltze-sarrera bat, edo maila sakonago bat.

2D eta 3D Adaptive eragiketen Trochoidal garbiketa-iraganaldiak murgilketa-mugarekin egiaztatzen dira. Garbiketa-iraganaldi batek mugak baino gehiago hartzen badu, iraganaldiak bere kabuz egiten du behera sakonera-mailaka, eta erremintaren ibilbideak izena duen aholku-abisu bat erakusten du.

**Entry positions (pre-drilled)** aktibatuta dagoenean, Spiral (espiral) plana loturako aurreko Drill (zulaketa) eragiketa batek egindako zulo frogatu batean has daiteke; ikus [Aldez aurretik zulatutako sarrera](#pre-drilled-entry).

**Method** aukerak Spiral (espiral) edo Trochoidal hautatzen du. Trochoidal metodoak hutsunearen erdiko lerroei jarraitzen die, uharteen inguruko adar paraleloak barne, eta ondoren izkinak garbitzen ditu. **Method = Trochoidal** denean, kontrol gehigarri hauek agertzen dira:

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Iraganaldiak | Murgilketa maximoa | 90 gradu; aurrerako urratsa estutu egiten da muga horri eusteko |
| Iraganaldiak | Begizta-zabalera | Leku guztia; aukeran, mugatu begizten zentroek ekortzen duten banda |
| Iraganaldiak | Itzulera | Auto: 0.3 mm-ko mikroaltxaketa lasaierak uzten badu; bestela, Retract |
| Iraganaldiak | Mikroaltxaketaren altuera | 0.3 mm, Microlift hautatzen denean |
| Aitzinapenak | Itzulerako aitzinapena | Ebaketa-aitzinapena; aukeran, adierazi beste aitzinapen bat |

Murgilketa maximoak 0 baino handiagoa eta gehienez 180 gradukoa izan behar du. Adierazitako begizta-zabalerak positiboa izan behar du; erabilgarri dagoen kanalak mugatzen du haren benetako zabalera. Lasaieraren gainetik doan mikroaltxaketa errefusatu egiten da. Hautatu Retract itzulerak gorago igo behar duenean. Kontrol hauek ez dira Spiral (espiral) metodoari aplikatzen.

**Pass starts at** aukerak (Passes fitxa) maila bakoitzeko iraganaldia non hasten den ezartzen du. 2D Offset eragiketako aukera bera da:

- **Auto** 2D Adaptive eragiketak beti ebaki izan duen plana da (ebaketa-plana).
- **Outside** eremuaren kanpoko ertzean hasten da eta barrurantz egiten du lan. Eremua pieza gordinaren ertzetik haratago iristen bada eta airean (materialik gabeko lekuan) sartzeko lekua badago, plan moldakorrak banda airetik barrurantz ebakitzen du (ebaketa) eta piezaren horman amaitzen du. Lekurik ez badago (adibidez, erremintak pieza gordina ukitzen duen lekuan gelditzen den Outside euste-muga batean, edo hutsune itxi batean), Offset eraztunek eremua kanpoko ertzetik barrurantz ebakitzen dute, eta eragiketaren oharrek hala adierazten dute.
- **Inside** uharterik gabeko hutsune baten erdian hasten da eta haren hormaraino hazten da kanporantz (plan moldakorra). Barruan uharteak edo pieza bat dituen eremua Offset eraztunekin ebakitzen da (ebaketa), uhartearen edo piezaren hormatik kanporantz, eta oharrek hala adierazten dute.

Trochoidal metodoak ez du eraztun-ordenarik: Inside eta Outside errefusatu egiten ditu.

**Do not touch** (Geometry fitxa, **Boundaries**): 2D Offset eragiketan bezala, bi metodoekin. 2D Adaptive eragiketak eremu bakarra planifikatzen du maila guztietarako; beraz, haren debekualdeak maila bakoitza hartzen du, hondotik lasaiera-altueraraino. Ebaketaren goialdea baino baxuagoa den elementu babestu baten ondoan, 2D Offset eragiketak baino material gehiago uzten du, hark mailaz maila saihesten baititu debekualdeak.

**Ohiko ukoak:** Pocket eragiketan bezala. **Method = Trochoidal** denean, Auto ez den **Pass starts at** (iraganaldiaren hasiera) balio bat.

## 2D Offset

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Hutsune baten barruko offset iraganaldi zentrokideen goiko bista.](../../../operation-paths.svg#Offset2D)

**Zertarako:** hutsune baten arbastatzea eraztun zentrokidetan, mugatik barrurantz, iraganaldi-zabalera finkoarekin. Aukeratu Adaptive eragiketaren ordez karga konstantea baino offset eredu erregularra nahi denean.

**Hautapenak:** Pocket eragiketan bezala. **Ezarpenak:** iraganaldi-zabalera 3, iraganaldi-sakonera 5, akaberarako uzten den materiala 0, helize-sarreraren erradioa 1.

DXF profil batean, 2D Offset eragiketak 2D Pocket eragiketaren hautapen berak onartzen ditu.

**0.26.0 bertsioko arazo ezaguna:** 2D Offset eragiketako **Inside** eta **Outside** aukerek arrapalan egindako ebaketa linealak eta altxaketak sor ditzakete, nahi ziren mailako eraztunen ordez. Ikuskatu ibilbide horiek post-prozesatu aurretik; erabili **Auto** honek lanean eragina badu. Bertsio-ohar hau zuzenketak dituen bertsio bat argitaratu arte aplikatzen da.

**Pass starts at** aukerak (Passes fitxa) maila bakoitzeko iraganaldia non hasten den ezartzen du:

- **Auto** aukerak hutsune itxi baten eraztunak eremuaren erditik kanporantz ebakitzen ditu (ebaketa). Hori da 2D Offset eragiketak beti erabili izan duen ordena. Pieza baten inguruan, **Auto** aukerak Inside edo Outside hautatzen du (ikus beherago).
- **Outside** eremuaren kanpoko ertzean hasten da eta barrurantz egiten du lan. Eraztun bakoitza aurrekoa baino iraganaldi-zabalera bat barrurago dago. Piezaren horma azkena egiten da. Outside euste-muga batekin, kanpoko ertza pieza gordinaren ertza da: maila bakoitza pieza gordinetik kanpo hasten da eta piezaren horman amaitzen da. Erabili pieza gordinean zabalera osoko artekak saihesteko.
- **Inside** piezaren edo uhartearen horman hasten da eta kanporantz egiten du lan. Eraztun bakoitzak hormei jarraitzen die, eta kanpoko ertza azkena egiten da.
- Bi lobuluren offset eraztunak bat egiten duten lekuan, eraztunek jada ez dute zabalera osoko iraganaldirik ebakitzen (ebaketa) elkargunean.
- Ebaketa batzuek oraindik erremintaren zabalera osoa hartzen dute. Orduan, erremintaren ibilbideak **Pass start** (iraganaldiaren hasiera) abisu bat erakusten du, kasua izendatzen duena:
  - **Outside** hutsune itxi batean: lehen eraztuna hutsunearen horman zehar doa.
  - **Inside** Outside euste-muga batean: lehen eraztuna piezaren horman zehar doa.
  - **Inside** uharte baten inguruan: lehen eraztuna uhartearen horman zehar doa.
  - Erreminta gehi iraganaldi-zabalera bat baino estuagoa den leku bat, edo hasierako ertza iristen ez den materiala.
- Zulo baten barruko materiala (abatz huts baten barne-zulokoa, eraztun formako pieza baten barruko materiala) bere ertzetik hasten da. **Inside** aukerarekin, ez du abiatzeko zulorik; beraz, materialaren ebaketa erditik kanporantz egiten da, **Auto** aukerak ebakitzen duen bezala, eta ohar batek hala adierazten du.
- Hasierako aldetik abiatutako eraztunek materiala ebaki gabe zutik utziko balute, eremu hori **Auto** ordenan ebakitzen da horren ordez (ebaketa), eta **Pass start** (iraganaldiaren hasiera) abisu batek adierazten du zenbat eremu utziko zuketen eraztunek.

Eremuak pieza bat inguratzen duenean (Outside euste-muga bat), Auto, Inside eta Outside aukerek eraztun berak ebakitzen dituzte (ebaketa). Eraztunak piezaren offsetak dira, erremintaren zentroa irits daitekeen eremura moztuak. Piezaren bi aldetako eraztunak bat egiten duten lekuan, urrats txikiagoko betetze-eraztunek ebakitzen dute haien arteko banda. Aukerak hasierako aldea eta eraztunen ordena soilik aldatzen ditu:

- **Inside** aukerak piezaren hormaren ebaketa egiten du lehenik, eta kanporantz egiten du lan.
- **Outside** aukerak eraztun berak ebakitzen ditu (ebaketa), kontrako ordenan. Kanpoko ertza lehena da eta piezaren horma azkena. Eraztun bat ere ez da piezaren horman gelditzen.
- **Auto** aukerak Outside hautatzen du pieza gordina ezagutzen denean eta eremuaren kanpoko ertza inguru osoan airean (materialik gabeko lekuan) dagoenean. Gainerako kasu guztietan, Inside hautatzen du.

Erremintaren zabalera osoko ebaketa bakoitza ibilbidean izendatzen da. Irakurri ohar horiek post-prozesatu aurretik.

**Start** eta **Exit** aukerek (Entry and exit taldea) maila bakoitza non sartzen eta non irteten den ezartzen dute. Egin klik **Type X Y** botoian eta idatzi modeloaren X eta Y, edo egin klik **Pick start** edo **Pick exit** botoian eta ondoren egin klik ikuspegi-leihoan.

- Maila bakoitzeko lehen eraztuna hasiera-puntutik hurbilen duen puntuan hasten da. Murgiltze, helize edo arrapala bat han jaisten da. Arc sarrera bat airean jaisten da, pieza gordinetik kanpo, eta haren arkuak han egiten du bat eraztunarekin. **Pass starts at** (iraganaldiaren hasiera) aukerak hautatzen du zein eraztun den lehena.
- Maila bakoitzeko azken eraztunak aurrera jarraitzen du irteera-puntutik hurbilen duen punturaino, eta erreminta han altxatzen da.
- Puntu bat bere eraztunetik gehienez erremintaren 1.5 diametrotara egon daiteke. Urrunago dagoen puntu bat, edo han sartzen ez den sarrera bat, errefusatu egiten da, eta mezuak izendatu egiten du. Puntua ez da mugitzen.
- Okertutako (3+2) 2D Offset eragiketa batek ez ditu puntu horiek onartzen.

**Approach distance** (**Lead in / Lead out** fitxa, **Approach** taldea) **Pass starts at** (iraganaldiaren hasiera) **Inside** edo **Outside** denean aplikatzen da. Pieza gordinaren ertzetik kanporako distantzia da: bertan jaisten da erreminta ebaketa-sakoneraraino, airean, lehen ebaketan sartu aurretik. Balio lehenetsia 2 mm da, eta zero onartzen da. Errenkada ezkutatuta dago Auto aukerarekin. 2D Pocket eta 2D Adaptive eragiketek errenkada bera dute. Edizio bat desegite-urrats bakarra da, eta proiektu-fitxategiak balioa gordetzen du. Agenteek `links.approach.approach_distance` gisa ezartzen dute, `edit_operation` edo `add_operation` erabiliz. Balio negatibo bat errefusatu egiten da, eta mezuak izendatu egiten du: "the approach distance outside the stock must be zero or a positive length in mm" (pieza gordinetik kanpoko hurbiltze-distantziak zero edo mm-tan adierazitako luzera positiboa izan behar du).

**Planoko eraztun-loturak eta izendatutako altxatzeak:** pieza baten inguruko Waterline eta Offset rings iraganaldietan (2D Offset eta 2D Pocket eragiketetan, eta 2D Adaptive eragiketak eraztunetara jotzen duenean), **Pass starts at** aukeran **Inside**, **Outside** edo **Auto** ezarrita dagoela, eraztunak sakoneran geratzen dira eta ebaketa-planoan lotzen dira. **Inside** eta **Outside** aukeretan, pieza gordinaren ertza piezaren horma kurbatu batetik hurbil dagoen lekuan, CamCraft-ek piezaren horma horma bakar gisa irakurtzen du (10 um-ko muga-perdoia erabiliz, bi aldeetako arku-lautzearen aldeak estaltzen dituena), horma-tarte txikiak bereizi ordez; horrela saihesten da piezaren gainetik tarte txiki horietara altxatuta joatea eta han materialean murgiltzea. CamCraft-ek bietako bat frogatzen du: airetik edo dagoeneko ebakitako materialetik doan aitzinapen-korda zuzen bat, edo eremuaren ertzean zehar **Max stay-down distance** barruan egiten den ibilaldi bat, erremintaren zabalera osoan ebakitzen ez duena. Erreminta planoko loturarik frogatu ezin denean bakarrik altxatzen da, **Lead in / Lead out > Linking > Between passes** ezarpenari jarraituz: lasaiera-altueraraino altxatzen da **Between passes** aukeran **Clearance plane** dagoenean, edo atzeratze-planoraino **Between passes** aukeran **Retract plane** edo **Keep down** dagoenean. Altxatzeak arrazoiaren eta planoaren arabera taldekatzen dira. Talde bakoitzak ohar bat gehitzen du, honako hauek adierazten dituena: planoa (`the tool lifted to the clearance height` edo `the tool lifted to the retract plane`), altxatze-kopurua, lehen altxatzearen posizioa eta arrazoia (eremu libretik irtetea, Do not touch pieza-euskarri bat jotzea, planifikatutako ebaketa bat gurutzatzea, mekanizatu gabeko pieza gordina erremintaren zabalera osoan ebakitzea, erreminta altxatu gabeko distantzia maximoa gainditzea, edo ziurtatutako eremurik ez egotea). Hutsune itxiek, Zigzag errenkadek eta Adaptive espiralek lehengo loturei eusten diete.

**Arc sarrera airean:** pieza baten inguruko eraztun-iraganaldietan, **Pass starts at** aukeran **Inside** edo **Outside** ezarrita dagoela (edo **Auto**, behin ebatzita), **Entry > Type = Arc** hautatzeak **Arc** sarrera bat ematen du: erreminta airean murgiltzen da, pieza gordinaren kutxatik kanpo, erremintaren erradioa gehi **Approach distance** balioaren distantziara; aitzinapenean jaisten da ebaketa-sakoneraraino; eta ebaketa-planoan lehen eraztunera sartzen da G17 arku ukitzaile baten bidez. **Arc radius** balio lehenetsia erremintaren diametroa da (`Auto`), eta **Arc sweep** balio lehenetsia 90 gradu da (`Auto`, gehienez 90 gradu); erradio nominala sartzen ez bada, CamCraft-ek jarraian lau aldiz arte erdibitzen du, eta ohar bat gehitzen du erradio txikiago bat erabiltzen duenean. Erradio nominalak eta lau erradio txikiago horiek gehienez bost saiakera ematen dituzte. **Outside** aukeran **Arc** sarrerarekin airean sarrerarik sartzen ez denean, sortzeak errefusatu egiten du, arrazoia izendatzen duen mezu batekin (`entry refused: no air room for an Outside entry...`), helize edo arrapala batera jo ordez; materialaren gainera altxatu ondoren berriro sartzean, lehenik airetiko sarrera-mugimendu bat saiatzen du, gero sakonera horretan dagoeneko ebakitako hondora murgiltzea, eta bietako bat ere sartzen ez bada, errefusatu egiten du eta mezuak izendatzen du. Aireko tartea zehazteko, erremintaren norabidetik ikusitako pieza gordinaren silueta osoa hartzen da; beraz, modelotik hartutako pieza gordin baten erlaitz mehe bat ere pieza gordin gisa hartzen da kontuan: 2D Offset, eta bere eraztunetara jotzen duen 2D Adaptive bat, ez dira inoiz hartan zehar jaisten. Airetik datorren sarrera-mugimendu bakar bat ere erlaitzaz haraindiko piezara iristen ez den lekuan, maila errefusatu egiten da, eta mezuak izendatzen du ("no air room for an Outside entry"). Gorputza baino zabalagoa den alde bakarreko erlaitz bat errefusatu egiten da **Outside** aukerarako, eta halako erlaitz baten ondoan **Auto** aukeran dagoen 2D Offset batek ere errefusatzen du, Inside aukerara jo gabe. **Inside** aukeran **Arc** sarrerarekin, airean sarrerarik sartzen ez denean, CamCraft-ek izendatutako Helix edo Ramp ordezko bat erabiltzen du (aholku-abisua: `entry_stand_in`), edo, bietako bat ere sartzen ez bada, errefusatu egiten du eta mezuak izendatzen du.

**Ordezko murgiltzearen abisua:** 2D Pocket eragiketan eta mailaz mailako beste eragiketa lauetan, hautatutako sarrera (helize, arrapala edo arku bat) maila batean sartzen ez denean, murgiltze-aitzinapenean egindako murgiltze axial batek ordezkatzen du. Orduan, eragiketak aholku-abisu bakar bat darama (`stand_in_dive` MCP bidez), mailak zenbatzen dituena eta lehen mugimendua izendatzen duena; erremintaren ibilbidearen oharrek murgiltze bakoitza non egiten den adierazten dute. Lehen, oharrek bakarrik esaten zuten hori. Postprozesatzea ez da blokeatzen, ebaketa egiaztatuta dagoelako hala ere. Erabili helize-erradio, arrapala-angelu edo arku-erradio txikiagoa, edo eremu zabalagoa, hautatutako sarrera sar dadin, eta, ordezkoa mantentzen baduzu, murgilduta ebaki dezakeen erreminta bat.

**2D Offset eragiketan Arc aukerara aldatze automatikoa:** **Pass starts at** aukera **Auto** baliotik **Inside** edo **Outside** baliora aldatzen baduzu **Entry > Type** oraindik lehenetsitako **Helix** denean, **Entry** automatikoki **Arc** baliora aldatzen da **Apply** edo **Generate** hautatzen duzunean (Undo urrats bakar batek **Auto** eta **Helix** biak leheneratzen ditu). Aldaketa bera aplikatzen da MCP bidezko `add_operation` eta `edit_operation` aginduetan `"entry"` ematen ez denean. CamCraft-ek zuk hautatutako sarrerari eusten dio MCP dei berean `"entry"` esplizituki ezartzen denean, ebaketa-errezeta bat aplikatzen denean, **Plunge** edo **Ramp** dagoeneko hautatuta zegoenean, **Auto** aukerara itzultzen zarenean, edo **Inside** edo **Outside** aukerara aldatu ondoren **Helix** berriro hautatzen duzunean.

**Helix, Ramp edo Plunge sarrera esplizitua:** lau sarrera-motak (**Plunge**, **Ramp**, **Helix** eta **Arc**) hauta daitezke beti **Lead in / Lead out > Entry > Type** aukeran. **Pass starts at** aukeran **Inside** edo **Outside** dagoenean eta **Helix**, **Ramp** edo **Plunge** mantentzen duzunean, CamCraft-ek hautatutako sarrera hautatu bezala exekutatzen du (ez dago irteerarik gabeko arrapalara automatikoki jotzerik), Arc gomendioa erakusten du **Type** eremuaren azpi-azpian **2D Offset** eragiketaren **Lead in / Lead out** orrian, eta blokeatzen ez duen aholku-abisu bakar bat ematen du sortzean (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Behin ebaketa egiaztatuta, postprozesatzea ez da blokeatzen aholku-abisu horregatik.

**Do not touch** (Geometry fitxa, **Boundaries**): hautatu aurpegiak edo ertz-kateak ebaketa, murgiltze, arrapala, helize, erreminta altxatu gabeko lotura eta abiadura handiko lotura guztietatik babesteko, erremintaren muntaketa osoa kontuan hartuta (hortzak, kirtena eta erreminta-etxea). **Clearance** aukerak 3D tarte gehigarria ezartzen du, **Stock to leave** balioaz gain. Babestutako aurpegiak eta ertzak nabarmenduta geratzen dira leihatilan eragiketa hautatuta dagoen bitartean.

**Bateraezintasuna dakarren fitxategi-aldaketa:** babesa duten eragiketek proiektu-formatuaren 73 bertsioa behar dute. 72 bertsioa edo lehenagokoak soilik onartzen dituen konpilazio zaharrago batek fitxategi berriagoa errefusatzen du. Ezin du ireki eta babesa alde batera utzi. Proiektu zaharragoak babesteko hautapenik gabe kargatzen dira. Gorde kopia zaharrago bat konpilazio zaharrago batera itzuli behar baduzu.

**Errefusatzeko arrazoi ohikoak:** Pocket eragiketaren berberak; eragiketaren mekanizazio-hautapenean edo Include boundary mugan dagoeneko dagoen elementu bat hautatzea; edo babestutako elementu baten inguruan ebakitzeko leku segururik ez uztea.

## Arteka

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Artekaren muturretako puntuen arteko iraganaldi zuzenen goiko bista.](../../../operation-paths.svg#Slot)

**Zertarako:** bi punturen artean zabalera jakin bateko arteka zuzen bat. Arteka idatziz sartzen da, edo hautatutako arteka-geometria egoki batetik hartzen da; **Detect pockets / slots** aukerak arteka bat sor dezake ezagututako arteka baten erdiko lerroan zehar.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometria | Artekaren zabalera | 4 |
| Geometria | Luzatu A-tik harago / Luzatu B-tik harago | 0 / 0 |
| Geometria | Hondoko erradioa | 0 (hondo laua) |
| Iraganaldiak | Iraganaldi-zabalera / Akaberarako uzten den materiala | 3 / 0 |
| Iraganaldiak | Iraganaldiaren hasiera | Auto (finkoa) |
| Altuerak | Iraganaldi-sakonera | 5 |
| Lead in / Lead out | Sarrera | Plunge, helize-erradioa 1 |

Arteka eragiketak iraganaldi jarraitu bat ebakitzen du sakonera bakoitzean. Erdiko lerroari jarraitzen dio ebaketa-zabalera erremintaren diametroaren berdina denean. Ebaketa zabalago batek errenkadak lotzen ditu eta hormetan zeharreko itzuli batekin amaitzen da.

**Erdiko lerro kurbatua DXF profil batetik.** Hautatu lerroz eta arku ukitzailez osatutako kate ireki bat. Artekaren muturrak katearen muturretatik hartzen dira, eta idatzitako zabalera mantentzen da. Arteka eta Arteka trokoidal eragiketek kateari jarraitzen diote, eta mekanizatzen den eremua zabalerak katean zehar ekortzen duen kanala da. Hauek errefusatu egiten dira, eta mezuak arazoa izendatzen du: katean izkina zorrotz bat ("the picked centerline has a sharp corner"), artekaren zabaleraren erdia baino estuagoa den arku bat ("the picked centerline bends at a radius of ..."), eta erreminta baino estuagoa den arteka bat. Erdiko lerro kurbatu batean, oraindik ez daude erabilgarri muturretako luzapenak, hondo biribila, hasiera- edo irteera-puntuen hautapena, aldez aurretik zulatutako sarrera eta errenkada-muturretako arku-birak. Tolesgune batean, Arteka trokoidal eragiketak kanal osoa betetzen duten begiztak errefusa ditzake ("the centre line turns too tightly for loops this wide"): ezarri kanala baino pixka bat txikiagoa den begizta-zabalera.

**Passes** fitxan, aktibatu **Arc turns at row ends** artekaren errenkadak elkartzen diren izkinak biribiltzeko. **Arc radius = tool radius** da ezarpen automatikoa. Kendu haren marka **Arc radius** bat sartzeko. Errenkada bakarreko artekak ez du biribiltzeko birarik. Arteka zabalagoetan, irakurri ibilbidearen oharrak biribiltzeak utzitako materialaren berri izateko.

Lauketa, 2D Contour eta Arteka eragiketetan, arku-birak desaktibatuta daude lehenespenez. Erradio esplizitu batek gutxienez 0.01 mm izan behar du, eta gehienez erremintaren erradioa.

A eta B eremuak Geometry fitxako beren **Manual** atalean daude; Artekaren zabalera eta luzapen-errenkadak hortik kanpo geratzen dira. Geometry fitxa eragiketan irekita dagoen bitartean, ezer hautatu gabe eta Properties ikusgai dagoela, leihatilak A eta B gurutzeekin markatzen ditu eta bien arteko lerroa marrazten du. Markek edizio bakoitzari jarraitzen diote Apply hautatu aurretik. Bistaratzeko baino ez dira; berretsitako edizioa da desegin daitekeen parametro-aldaketa.

**Zabaleraren eta soberakinaren egiaztapena editatzean:** **Slot width**, **Stock to leave** edo **Floor radius** aldatzean, erreminta sartzen den egiaztatzen da edizioa berresten duzunean (aplikazioan **Apply** sakatzean eta MCP bidezko `edit_operation` aginduan), eta dokumentua aldatu gabe geratzen da erreminta sartu ezin bada. Leku erabilgarria `width - 2 * stock_to_leave` da; erremintaren diametroa leku horren berdina denean, erdiko lerroko zabalera osoko ebaketa onartzen da, eta erreminta zabalago oro errefusatu egiten da, mezuak izendatzen duela (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, edo `no tool fits - make the stock to leave smaller` baldin eta `width - 2 * stock_to_leave <= 0`). Lehendik dagoen arteka estu batean zerikusirik ez duten eremuak editatzeak, hala nola aitzinapenak edo altuerak, arrakasta izaten jarraitzen du; horrela, eragiketa zaharragoak editagarriak dira oraindik.

**Errefusatzeko arrazoi ohikoak:** "slot is narrower than the tool" (arteka erreminta baino estuagoa da); "slot width must be positive" (artekaren zabalerak positiboa izan behar du); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (erreminta artekarako zabalegia da: hautatu erreminta txikiago bat).

**Floor radius** aukerak hondo biribileko arteka bat (erradio-ildaska bat) egiten du, punta esferikoko fresa batekin ebakia. Zero balioak hondo laua ematen du. Bottom Z hondo biribilaren punturik baxuena da: bolaren punta erdiko lerroan iristen da hara, eta bolaren zentroa bolaren erradio bat gorago dago. Bolaren erradioaren berdina den hondo-erradio batek iraganaldi bat ematen du erdiko lerrotik sakonera bakoitzean. Hondo-erradio handiago batek lerroak ematen ditu, elkarrengandik gehienez **Stepover** balioko tartera. Lerro bat beti erdiko lerroan dago, eta bi aldeetako lerroak haren ispilu dira. Lerro bakoitza bolak hondoa ukitzen duen sakoneraraino ebakitzen da, eta erreminta lasaiera-altueraraino igotzen da lerroen artean. Iraganaldi-zabalera txikiago batek gandor baxuagoak uzten ditu hondoan. **Stock to leave** hormetan eta hondo biribilean geratzen da, hondoarekiko perpendikularki neurtuta.

Bi muturretan, lerro bakoitza sakonera osoan doa muturreko horma biribileraino. Beraz, zeharkako sekzio biribila muturreko hormaraino jarraitzen du: hondoaren muturra ez da biraketa-forma (esferikoa). Erabili 3D eragiketa bat piezak mutur esferikoa behar badu.

Mezuan izenez aipatuta errefusatzen dira: punta esferikoko fresa bat hondo lauan (hondoko izkinak ebaki gabe geratzen dira), fresa lau bat edo fresaketa-erreminta toriko bat hondo biribilean, bolaren erradioa baino txikiagoa den hondo-erradio bat, artekaren zabaleraren erdia baino txikiagoa den hondo-erradio bat, eta bere hondo biribilerako sakonera nahikorik ez duen arteka bat.

**Entry positions (pre-drilled)** aktibatuta dagoenean, Arteka eragiketa bat zulo batean murgiltzen da, baldin eta lotura berean haren aurretik dagoen Zulaketa eragiketa batek zulo hori irekita dagoela frogatzen badu; bestela, zuk eskatutako sarrera-metodoa mantentzen da, eta ohar batek arrazoia azaltzen du. Ikus [Aurrez zulatutako sarrera](#pre-drilled-entry).

**Extend past A** eta **Extend past B** aukerek iraganaldia mutur bakoitzetik haratago luzatzen dute, artekaren luzeran zehar. Balioek finituak eta ez-negatiboak izan behar dute. Luzapenak ere piezaren egiaztapenetatik pasatzen dira. Mantendu beharreko materialean sartzen den luzapen batek postprozesatzea blokeatzen du.

## Arteka trokoidala

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Arteka batean zehar aurrera egiten duten begizta gainjarrien goiko bista.](../../../operation-paths.svg#TrochoidalSlot)

**Zertarako:** erreminta baino zabalagoa den arteka bat, erremintak materialarekin duen kontaktua txikia mantentzen duten begizta-formako iraganaldi txikiekin hustua. Aukeratu Arteka eragiketaren ordez material gogorrean, edo zabalera osoko arteka-ebaketa batek erreminta gainkargatuko lukeenean.

**Geometria:** Arteka eragiketan bezala idazten da.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Artekaren zabalera | 16 |
| Geometria | Begizta-zabalera | Leku osoa (zabalera ken erreminta) |
| Altuerak | Iraganaldi-sakonera | 5 |
| Iraganaldiak | Aurrerako urratsa | 1 |
| Iraganaldiak | Murgilketa maximoa | 90 deg |
| Iraganaldiak | Itzulera | Microlift, altuera 0.3 (edo Retract) |
| Iraganaldiak | Leuntze-erradioa | 1 |
| Iraganaldiak | Iraganaldiaren hasiera | Auto (finkoa) |
| Aitzinapenak | Itzulerako aitzinapena | 2 x ebaketa-aitzinapena |

Sakonera bakoitzean, erremintak sarrerako zulo bat irekitzen du eta begizta gainjarriak ebakitzen ditu artekan zehar. Microlift itzulerak ebaki berri duen arkua atzera egiten du, Z pixka bat altuagoan. Ebaketa sekuentzia horretan aurreratzen da, begizta bakoitza aurreko ebaketak hustutako materialetik has dadin.

**Aurrerako urratsik luzeena.** Bi begiztaren artean gandor txiki bat geratzen da horman, eta sarrerako zulotik lehen begiztara dagoen tartea are zabalagoa da: kanal zabal batean, erremintaren erradio bat baino zabalagoa da. Eragiketak errefusatu egiten du gandorrak erremintaren diametroaren 6.7 % baino altuagoak (0.67 mm 10 mm-ko erreminta batentzat) uzten dituen aurrerako urratsa, eta egokia den urratsik luzeena aipatzen du. Erremintaren erradio bateko urratsa egokia da kanal estu batean; kanal zabal batek urrats laburragoa behar du, eta oso kanal zabal batean aurrerako urrats bat ere ez da egokia - errefusa-mezuak erreminta handiago bat, edo Pocket edo Adaptive eragiketa bat aipatzen du. Erremintak materialarekin duen kontaktu-angeluaren muga lehenetsiak, 90 gradukoak, urrats luzeagoa laburtzen du. Ohar batek gandorra aipatzen du akabera-ingerada bat merezi duenean.

**Ohiko errefusak:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanala estuegia da erremintak begiztak egiteko; ebaki Arteka arrunt gisa); "a loop width of ... leaves the channel" (begiztaren zabalera kanaletik ateratzen da); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (aurrerako urratsak erreminta iristen ez den zerrendak uzten ditu); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (microlift-ak itzulera lasaiera-planoaren gainetik eramango luke aitzinapenean; erabili Retract itzulera gorago jauzi egiteko).

<a id="slot-undercut"></a>

## Artekaren azpijana

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Ebakitzailearen sekzio-bista: hormatik kanpo jaisten da, sabaiaren azpian alboraka aitzinatzen da eta berriro ateratzen da.](../../../operation-paths.svg#SlotUndercut)

**Zertarako:** arteka baten behealdea ahoa baino zabalagoa den zatia: T arteka, txabeta-habia, miru-buztana, azpijan-ildaska biribila. Ebakitzailearen burua bere lepoa baino zabalagoa da; beraz, ezin da goitik artekara jaitsi. Hormatik kanpo jaisten da, sakonera horretan alboraka aitzinatzen da artekan sartzeko, iraganaldi guztiak han ebakitzen ditu, bide beretik aitzinapenean ateratzen da eta orduan bakarrik igotzen da.

**Erreminta:** T artekarako, txabeta-habiarako, miru-buztanerako edo lollipop erako ebakitzailea. Erreminta-liburutegian, diametroa buruarena da, ebaketa-zatiaren luzera buruaren altuera da, eta kirtenaren diametroa eta luzera lepoarenak dira. Miru-buztan fresaren puntako angelua beheko aurpegiaren eta saihetsaren arteko angelua da (60, 60 graduko miru-buztan baterako). Lollipop baten ebaketa-zatiaren luzera lepoa bolatik ateratzen den lekuraino doa.

**Geometria:** idatziz sartzen da. A eta B artekaren erdiko lerroaren muturrak dira. Bulge 0 arteka zuzena da; beste edozein baliok erdiko lerroa A-tik B-rako arku bihurtzen du (haren angeluaren laurdenaren tangentea, positiboa erlojuaren orratzen aurkako noranzkoan).

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Sabeldura | 0 (zuzena) |
| Geometria | Azpijanaren zabalera | 20 |
| Geometria | Sarrerako hurbilketa-tartea | 15 |
| Geometria | Lepoaren artekaren zabalera | 0 (ezer ez lepoaren gainean) |
| Altuerak | Bottom Z | azpijanaren hondoa (ebakitzailearen punta) |
| Iraganaldiak | Iraganaldi-zabalera | 3 |

Azpijanaren zabalera ebakitzailearen punturik zabalenean neurtzen da: T artekarako edo txabeta-habiarako ebakitzaile baten ertzean, miru-buztan fresa baten puntako izkinan, lollipop baten ekuatorean. Lehen iraganaldia erdiko lerroan doa. Haren ondorengo iraganaldi-bikote bakoitzak iraganaldi-zabalera adina zabaltzen du azpijana.

**Iraganaldi-zabalerarik handiena.** Slot Undercut eragiketak errefusatu egiten du bi iraganaldiren artean zerrenda bat uzten duen iraganaldi-zabalera. T artekarako edo txabeta-habiarako ebakitzaile batek bere zati laua garbitzen du bere hondoan: buruaren diametroa ken bi izkina-erradio; beraz, 1 mm-ko izkina-erradioa duen 10 mm-ko ebakitzaile batek gehienez 8 mm onartzen du. Miru-buztan batek bere buruaren mutur estua garbitzen du: 5 mm-ko buru-altuera duen 20 mm-ko eta 60 graduko miru-buztan batek gehienez 14.226 mm onartzen du. Lollipop batek gehienez bere bolaren diametroa onartzen du; bolak gailurrak uzten ditu hondoan, eta ohar batek izendatzen ditu altuak direnean. Zerrenda bat izateko estuegia den arteka batek edozein iraganaldi-zabalera onartzen du.

Sarrerako hurbilketa-tartea A-tik, artekaren lerroan atzera, ebakitzailea jaisten eta igotzen den puntura arteko distantzia da. Jarri puntu hori pieza gordinetik kanpo, edo aurreko eragiketa batek ebakitako hutsune batean.

Ebaki lehenik lepoarentzako arteka, Arteka eragiketa batekin, eta eman haren zabalera lepoaren artekaren zabalera gisa. Goitik irekita dagoen miru-buztan batek edo txabeta-habia batek ez du lepoarentzako artekarik behar.

**Postprozesatzea geldiarazten duten egiaztapenak:** Z mugimendu bat materiala ebakitzailearen buruan edo haren gainean dagoen bitartean ("moves the undercut cutter in Z with material in or over its head" (azpijan-ebakitzailea Z ardatzean mugitzen du, materiala haren buruan edo buruaren gainean dagoela)); lepoa edo erreminta-etxea buruaren gaineko materialean ("shank/ holder ... collides with the uncut stock" (kirtenak edo erreminta-etxeak talka egiten du ebaki gabeko pieza gordinarekin)), lepoaren arteka falta denean edo estuegia denean gertatzen dena; burua edo lepoa piezaren barruan.

**Ohiko errefusak:** "entry slot ... mm is too narrow for the ... mm cutter neck" (sarrerako arteka estuegia da ebakitzailearen leporako); "undercut width ... mm is narrower than the ... mm cutter head" (azpijanaren zabalera ebakitzailearen burua baino estuagoa da); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (iraganaldi-zabalerak erreminta iristen ez den zerrendak uzten ditu); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Artekaren azpijana eragiketak T artekarako, txabeta-habiarako, miru-buztanerako edo lollipop ebakitzailearekin egiten du ebaketa).

**Simulazioa:** pieza gordinaren bistak buruaren eta lepoaren benetako forma kentzen du; beraz, azpijana bere sabaiaren azpian ikusten da. Postprozesatu aurretik exekutatzen den programaren egiaztapenak pieza gordina goitik irakurtzen du eta azpijan bateko materiala zegoen bezala uzten du; horren ordez, goiko egiaztapenek epaitzen dute azpijana.

## Trazatu

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Hautatutako kate bati jarraitzen dion erdiko lerroko ibilbide baten goiko bista.](../../../operation-paths.svg#Trace)

**Zertarako:** erremintaren zentroa hautatutako ertzetan zehar zehatz-mehatz eramateko, sakonera jakin batean: ildaskak, marraztutako lerroak, kate batean zehar ebakitzea. Ez da erreminta-konpentsaziorik aplikatzen; beraz, edozein fresa edo kono-formako erreminta erabil daiteke.

**Hautapenak:** ertz-kateak, irekiak edo itxiak. **Ezarpenak:** Top Z, Bottom Z eta Stepdown 5 Heights fitxan, aitzinapenak Feeds fitxan. Ez du Passes (iraganaldiak) fitxarik. **Ohiko errefusa:** "empty trace region" (trazatzeko eremu hutsa), erabilgarria den ezer hautatzen ez denean.

Pieza gordina 3D piezarik gabe markatzeko, jarri bozeto bat pieza gordinaren gainean eta hautatu profila, banakako kateak edo geruza bat. Trazatu eta Grabatu eragiketek kate irekiei eta itxiei jarraitzen diete eta arku zirkularrak mantentzen dituzte. Erreminta igo egiten da trazu bereizien artean. Egiaztapenak marka pieza gordinarekin alderatzen du, eta postprozesatzea blokea dezake ebaketa segurua ez bada.

**Geometry > Boundary > Boundaries** atalean, **Do not touch** aukerak modeloaren aurpegiak edo ertz-kateak babesten ditu. Aukeratu **Pick protected**, amaitu hautaketa eta sakatu **Apply**. Trazatu eragiketak ebaketa-tarteak zatitzen ditu babestutako elementuen inguruan, eta sarrerak, igoerak eta lotura azkarrak erreminta-muntaketa osoarekin egiaztatzen ditu. **Clearance** balioak tarte gehigarria uzten du; erabat blokeatutako ebaketa bat errefusatu egiten da, eta mezuak izenez aipatzen du. Errefusa-mezuak erremintak ukitzen dituen babestutako elementu guztiak aipatzen ditu, ez lehenengoa bakarrik; beraz, denak pasada bakarrean konpon ditzakezu. Ez jarri elementu bera mekanizazio-hautapenean eta babestuen hautapenean.

Trace eragiketak **Start point** eta **Exit point** onartzen ditu, modeloaren X eta Y koordenatuetan idatzita (2D Contour eragiketaren errenkada berak) edo MCP bidez `edit_operation` erabiliz ezarrita. Hasiera-puntutik hurbilen dagoen begizta trazatzen da lehenengo, puntua harekin elkartzen den lekutik hasita; irteera-puntutik hurbilen dagoen begizta azkena trazatzen da, eta irteera-puntua harekin elkartzen den lekuan gelditzen da. Hautapen batek begizta itxien hasiera-puntuak eta begizten ordena soilik aldatzen ditu; beraz, ebaketa hautapenik gabekoaren berdina da. Hautapen bat errefusatu egiten da, eta mezuak izendatu egiten du, irismenetik kanpo dagoenean (begizta batetik erreminta-diametro 1.5 baino urrunago), bi lekutatik distantzia berera dagoenean, begizta itxi bakar batek hasiera eta irteera biak hartu ezin dituenean, eta Trace okertu batean edo bozeto batetik hautatutako batean.

## Grabatu

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Markatzeko erdiko lerroari jarraitzen dion grabatze-ibilbide baten goiko bista.](../../../operation-paths.svg#Engrave)

**Zertarako:** Trace eragiketaren erdiko lerroaren ibilbide bera, V-fresa batekin testua eta markak grabatzeko izendatua. Aukeratu Grabatu lana markatzea denean, eta Trace arteka funtzionala denean; ibilbidea bera da.

**Hautapenak eta ezarpenak:** Trace eragiketan bezala.

**Geometry > Boundary > Boundaries** ataleko **Do not touch** Grabatu eragiketari ere aplikatzen zaio. Hautatu babestu beharreko modeloaren aurpegiak edo ertz-kateak, eta ezarri **Clearance** Trace eragiketan bezala. Ibilbideak hutsuneak uzten ditu haien inguruan, eta ildaskak, kirtena eta erreminta-etxea haietatik urrun mantentzen ditu, baita sarreretan, altxatzeetan eta abiadura handiko loturetan ere. Leku segururik ez duen ebaketa errefusatu egiten da. Aukeratu **Apply** hautapenak berresteko.

Grabatu eragiketak Trace eragiketaren **Start point** eta **Exit point** onartzen ditu, 1.5 erreminta-diametroko irismen berarekin eta uko berekin: hasiera-puntutik hurbilen dagoen begizta ebakitzen da lehenengo, puntua harekin elkartzen den lekutik hasita, eta irteera-puntutik hurbilen dagoen begizta azkena. Hautapen bat **Do not touch** elementuekin batera, bozeto-trazu baten grabatze-eragiketan edo grabatze okertu (3+2) batean erabiltzen bada, errefusatu egiten da eta mezuak izendatu egiten du; ez zaio ezikusiarena egiten. Hautapenik gabe, ibilbidea ez da aldatzen.

<a id="typed-text"></a>

### Idatzitako testua

Pieza-zenbaki bat edo etiketa bat grabatzeko, idatzi Engrave orrian. **Source** zerrendan, aukeratu **New text…**. Inprimaki bat irekitzen da Source errenkadaren azpian: testua, letra larrien altuera, letren arteko tartea, pieza gordinaren X eta Y eta angelua. **Pick on stock** aukerak X eta Y betetzen ditu pieza gordinaren goialdeko puntu batetik. **Engrave this text** aukerak testua profil gisa kokatzen du pieza gordinaren goialdean, eta eragiketa honen Source bihurtzen du, desegiteko urrats bakarrean.

Inprimakiak Stock orriak errefusatzen dituen sarrera berak errefusatzen ditu, eta bakoitza izendatzen du: testu hutsa, gliforik gabeko karakterea (letra xeheak ere bai), mugetatik kanpoko altuera edo tartea, edo pieza gordinik ez egotea. Errefusatutako testua inprimakian geratzen da, zuk zuzen dezazun.

Source gisa idatzitako testu bat dagoenean, **Update text** aukerak profil hori aldatzen du desegiteko urrats bakarrean. Leku berri bat profilaren lekualdatze bat da; testu, altuera edo tarte berri batek profila berriro sortzen du izen berarekin. Profila pieza gordinaren profil arrunt bat da: **Stock → Profiles** atalean agertzen da, eta beste eragiketa batek ere erabil dezake. Eguneratze batek profila erabiltzen duen eragiketa bakoitzerako aldatzen du, eta eragiketa horiek berriro sortu behar dira. **Close text** aukerak inprimakia ixten du; **Edit text** aukerak berriro irekitzen du. Inprimakiak saio honetan sortutako testu baten balioak ezagutzen ditu; proiektu bat berriro ireki ondoren, aukeratu **New text…** berri bat sortzeko.

## V-Carve

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![V-fresaren punta hautatutako ingerada baten erdiko lerroari jarraitzen, goiko bista.](../../../operation-paths.svg#VCarve)

**Zertarako:** letrak, logotipoak eta beste forma itxi batzuk V-fresa baten konoarekin tailatzeko. Puntak hautatutako ingerada bakoitzaren erdiko lerroari jarraitzen dio, eta forma leku horretan zenbat eta zabalagoa izan, orduan eta sakonago jaisten da; horrela, konoak bi hormak aldi berean ukitzen ditu. Aukeratu Grabatu eragiketaren ordez formak zabalera duenean, eta ez trazu bat soilik.

Erdiko lerroa **erdiko ardatza** da: ingeradaren barruan sartzen diren eta haren hormak ukitzen dituzten zirkuluen zentroak. Zirkulu horien tokiko erradioak eta V-fresaren barne-angeluak ezartzen dute puntaren sakonera Top Z azpitik. Adibidez, 90 graduko V-fresa batek 2 mm zabal den trazu zuzen batean 1 mm inguruko sakonera behar du (ibilbideak soberakin txiki bat uzten du horman); trazu estuago bat gainazalerantz igotzen da. **Heights** ataleko **Bottom Z** balioak sakonera hori mugatzen du. Bottom Z Top Z baino 0.5 mm beherago besterik ez badago, trazu honetan hondoaren zati bat garbitu gabe geratzen da, **Passes** ataleko **Flat clearing** gaituta ez badago. Hautatu ingerada itxiak eta V-fresa bat; beheko erreminta-ukoek eta falta den altueraren ukoek zer zuzendu behar den adierazten dute.

**Erreminta:** alakatzeko fresa bat (V-fresa). Haren puntaren angeluak konoa ezartzen du, eta haren ildaskak ebaketarik sakonena estali behar du.

**Hautapenak:** ingerada itxiak. V-fresak haien barruan egiten du ebaketa.

Modelo oso bat iturburu denean, V-fresak modeloak Top Z-n duen ingeradaren barruan egiten du ebaketa. Erabili horretarako letrak bakarrik dituen modelo bat, letra baten zulo bakoitza (O batean bezala) modeloaren hondoraino irekita duena. Letrak grabatuta dituen pieza bat, edo ingeradaren ondoan beheragoko aurpegi lau bat duena, errefusatu egiten da: grabaketak haren goiko aurpegi akabatua ebakiko luke. Hautatu, horren ordez, grabatuaren ertzak.

Pieza gordina iturburu denean, V-fresak pieza gordinaren ingeradaren barruan egiten du ebaketa. Halako pieza bat duen pieza gordina ere errefusatu egiten da, grabaketa piezaraino iristeko bezain sakona denean. Gauza bera gertatzen da Bottom gainean aurpegi inklinatu edo kurbatu bat duen pieza batekin. Mezuak pieza izendatzen du. Piezaren gaineko pieza gordina bakarrik grabatzeko, ezarri Bottom piezaren gainetik.

Pieza gordinean egindako hautaketa batek, adibidez haren goiko aurpegian, arau bera betetzen du hautatutako eremuak halako pieza baten goiko aurpegia estaltzen duenean, baita pieza gordinaren ondoan hautatutako pieza batena ere. Grabatuaren ertzak eta letra goratuen inguruko hondoa grabatu egiten dira. Ezarri Bottom grabatuaren hondoan, edo atzeko hondoan: Bottom sakonago bat errefusatu egiten da. V-fresak grabatuaren hormei ere jarraitu behar die. Horma bat V-fresaren ebaketa-aldea baino etzanagoa denean, edo hautatutako barrunbean aurpegi aldapatsu bat dagoenean, V-Carve errefusatu egiten da eta mezuak ebaketaren sakonera ematen du. Angelu zabalagoko V-fresa batek horma etzanago bati jarrai diezaioke. Bi horma grabatuaren barrura zuzentzen den piezaren izkina batean elkartzen direnean, ebaketa-aldea baino aldapatsuagoak izan behar dute. Ezarri Top hautatutako ingeradaren ondoko piezaren altueran: han pieza Top baino altuagoa bada, V-fresaren ebaketa-aldeak ebaki egiten du, eta V-Carve errefusatu egiten da.

Modeloaren sareak, edo pieza gordineko pieza batenak, erakutsi behar du haren zein alde den kanpokoa. Bi noranzkoetan harilkatutako fasetak dituen edo oskol irekia duen gorputz bat errefusatu egiten da, haren barruko grabatu bat oharkabean pasa baitaiteke. Sarean 0.005 mm baino zabalagoa den hutsarte batek oskol irekia sortzen du. Bottom gainean barne-hutsune itxi bat duen modeloa ere errefusatu egiten da. Konpondu sarea edo esportatu modeloa berriro, edo hautatu grabatuaren ertzak. Gauza bera gertatzen da pieza gordinean egindako hautaketa batek halako pieza baten goiko aurpegia estaltzen duenean.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Top Z | modeloaren goialdea (hasierako sakonera) |
| Altuerak | Bottom Z | Top Z baino 2 beherago (puntaren gehieneko sakonera) |
| Altuerak | Iraganaldi-sakonera | 5 |
| Iraganaldiak | Flat clearing | desaktibatuta |
| Iraganaldiak | Floor stepover | 0.25 (flat clearing aktibatuta dagoenean soilik erakusten da) |

Forma gehieneko sakoneran konoa baino zabalagoa den lekuetan, punta Bottom Z balioan gelditzen da. Orduan, Flat clearing aukerak hondo hori lau uzten duen ebaketa egiten du, hondoko iraganaldi-zabalera erabiliz; desaktibatuta dagoenean, leku zabaletan konoa iristen ez den materiala geratzen da.

**Hondoko iraganaldi-zabalerarik handiena.** Flat clearing aukerak errefusatu egiten du sakonera osoko nerbio bat utz dezakeen hondoko iraganaldi-zabalera. Muga konoak gehieneko sakoneran egiten duen ebaketaren zabaleraren erdia da: 2 mm-ko sakoneran dagoen 90 graduko V-fresa batek gehienez 1.990 mm onartzen du. Punta zorrotzak gailur txikiak uzten ditu iraganaldi-zabalera bakoitzean; altuak direnean, ohar batek aipatzen ditu.

**Ohiko ukoak:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve eragiketak V-fresaren konoarekin egiten du ebaketa; alakatzeko fresa behar du); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (konoaren ildaska laburregia da eragiketaren gehieneko sakonerarako); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (hondoko iraganaldi-zabalerak erreminta iristen ez den zerrendak uzten ditu); "V-Carve needs Top of Part Z: set the height" (piezaren goialdeko Z behar da: ezarri altuera); "this model has a flat floor ... mm under Top beside that outline" (modeloak hondo lau bat du Top azpian, ingerada horren ondoan); "this model closes a hole of that outline under Top" (modeloak ingerada horren zulo bat ixten du Top azpian); "the model has a body with facets that are wound both ways" (modeloak bi noranzkoetan harilkatutako fasetak dituen gorputz bat du), "with an open shell" (oskol irekiarekin), "with an edge that more than two facets share" (bi faseta baino gehiagok partekatzen duten ertz batekin), "with no volume" (bolumenik gabe) edo "that is wound inside-out" (barrutik kanpora harilkatua) (baita Bottom of Part Z gaineko barne-hutsune itxi bat ere: ezarri Bottom haren gainetik); "the picked recess has a steep finished face that the V-bit cannot follow" (hautatutako barrunbeak V-fresak jarraitu ezin duen aurpegi akabatu aldapatsu bat du); "this part stands over Top of Part Z beside the picked area" (pieza hau Top of Part Z baino gorago dago hautatutako eremuaren ondoan).

<a id="2d-chamfer"></a>

## 2D alaka

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Alakatzeko erremintaren konoa alakaren aurpegian etzanda, ebakidura-bista.](../../../operation-paths.svg#Chamfer2D)

**Zertarako:** goiko ertz bat alakatzeko fresa batekin iraganaldi bakarrean kamusteko: erremintaren konoa alakaren aurpegian etzaten da. Aukeratu Bizarrak kendu eragiketaren ordez 2D ertzetan zabalera zehatz bateko alaka bat egiteko.

**Hautapenak:** goiko ertzean alaka jasoko duten ertzak edo aurpegiak. Erreminta koniko bat (alakatzekoa) behar du, konoa angeluarekin bat datorrena.

Begizta itxien gaineko 2D alaka bertikal batek, puntaren konpentsazioa zero duenean, **Start point** eta **Exit point** onartzen ditu, eragiketaren orrian eta MCP bidez. Begizta bakoitzean ebaketa zirkuitu osoan egiten da oraindik, bere noranzkoan, eta hautatutako juntura-puntuan sartu eta irteten da. Bi hautapenak begizta desberdinetan erortzen direnean, hasierako begizta ebakitzen da lehenengo, eta irteerakoa azkena. Honako hauek errefusatu egiten dira, eta mezuak izendatu egiten ditu: begizta berean bi kokaleku bereizi, ibilaldi irekiak edo mistoak, bozeto-sarrera, erreminta okertua eta puntaren konpentsazioa.

Pieza gordina duen lotura bertikal batean, kokatutako DXF profil batek edo hautatutako bozeto-kate itxiek eragiketa gida dezakete piezaren modelorik gabe. **Auto** aukerak profil bakoitzaren barruko habiaratzea irakurtzen du: kanpoko begiztak abatz-ertzak dira, eta barruko hutsuneak zulo-ertzak. **Inside** eta **Outside** aukerek materialaren zehaztutako aldea erabiltzen dute. Hautatutako kate bakoitzak itxia izan behar du, eta eskualde ez-huts bat mantendu behar du 0.000001 mm-ko saretan. Kate ireki batek edo saretan kolapsatutako batek hautapen osoa errefusatzea eragiten du, eta mezuak izendatu egiten du; ez da isilean desagertzen beste kate baten ondoan.

Bozeto batek ez du baimenik ematen gorde beharreko pieza batean ebaketa egiteko. Lehendik dauden kono-, irismen-, puntaren konpentsazio-, lasaiera- eta postprozesatzaile-egiaztapenak aplikatzen dira. Bozeto-kate zirkularrek tolerantziak mugatutako XY arku-doikuntza erabiltzen dute, eta postprozesatzean G2/G3 sor dezakete; alde zuzenak lineal geratzen dira. Edozein ibilbide sortu aurretik, hautatutako bikote bakoitza puntaren konpentsazio eta materialaren alde guztietan egiaztatzen da. Kate bat datozenak, lagindutako muga kontrajarriak eta ertz bat partekatzen duten barneko kateak errefusatu egiten dira, eta mezuak bien izenak ematen ditu. Beste alde bat aukeratzeak ez du egiaztapena saihesten.

Egiaztapenak lagindutako eta saretara biribildutako ingeradak erabiltzen ditu, ez jatorrizko kurben arteko erlazio zehatzak. Muga konexu bat errefusatu egiten da lekuren batean beste eskualde batetik zorrozki kanpo badago eta beste lekuren batean haren barruan bikotearen tarte onargarria baino urrunago badago, nahiz eta eragiketa boolearraren garbiketak haren mozketa-eremu mehea galdu. Lehendik dauden ebakidura-sakonerako eta barrurako sartze-egiaztapenak ere aplikatzen dira. Egiaztatutako sare-aritmetika baliogabea edo gainezka egiten duena errefusatu egiten da, eta mezuak izendatu egiten du.

Bikotearen tarte onargarriak bi kateen benetako korda-erroreak, kokatze-aritmetikaren marjinak eta saretaren eraginetarako 0.000016 mm batzen ditu. Eskatutako korda-errorea 0.0001 eta 0.0005 mm artekoa da, baina 1,024 (mila eta hogeita lau) urratseko mugak arku handi baten benetako errorea handiagoa izatea eragin dezake. 0.01 tolerantziarekin, R4 zirkulu berdinek 0.001012884 mm inguruko tarte onargarria dute; R200 zirkulu berdinek, 0.001898476 mm ingurukoa. Tarte onargarria baino txikiagoak diren gurutzatze batzuk onartu egiten dira oraindik; ez dira gainjartze guztiak aurkitzen.

Ukitzea eta habiaratze hertsia ez dira kasu guztietan onartzen. Bereziki:

- 0.0001 mm gainjartzen diren R4 zirkuluek lagin bereiziak izan ditzakete, eta postprozesatu daitezke.
- Beste forma baten barruan marraztutako forma bat, hura ukituz edo tarte txiki-txiki batekin, ukatu egin daiteke, onartutako edozein kurba mota segmentu zuzenetan lagintzean ingeradek elkar gurutzatzen badute saretara biribildu aurretik. 0.01 mm-ko perdoiarekin, `(0,0)` puntuko R4 eta `(1.19994,1.59992)` puntuko R2 zirkuluen artean marraztutako 0.0001 mm-ko tartea dago, eta hala ere haien ingerada laginduak gurutzatu egiten dira eta ukatu egiten dira. Ez da agintzen tarterik handienik, ezta tarte handiago guztiek funtzionatuko dutenik ere; 1,024 (mila eta hogeita lau) urratseko mugara iristen diren kurba handiek laginketa-errore handiagoak izan ditzakete.
- Ertz zuzenen arteko benetako ukitze txiki-txikiak saretaren muga bat bera izatera biribil daitezke, eta ukatu.
- Alde zuzenak dituen forma batek, **marraztuta dagoen bezala**, beste bat barrutik uki dezake edo sareta baino txikiagoa den tarte positiboa izan dezake, eta gero, biribiltzean, zati batean kanpoan gera daiteke. Ingerada konektatu horixe barrualdean tarte onartua baino urrunago sartzen bada, ukatu egiten da. Marraztutako tarte txiki bat gal daiteke; ez da ematen gal daitekeen tarterik handienaren balio zehatzik, ezta ukitze edo forma habiaratu guztietarako bermerik ere. Hori saretara biribiltzeari dagokio, kurben laginketatik bereiz. Biribiltze-muga honek ez du ukapen berririk eragiten ez kanpotik soilik gertatzen diren ukitzeetan, ez biribildu ondoren barruan geratzen den forma laginduan.

Saretaren proba-kasu hauek sortu eta postprozesatu daitezke: horma zuzenekoa, barruan geratzen den ertz inklinatukoa, forma bereiziena eta forma habiaratuena. Arku eta horma inklinatuko proba-kasuak ere postprozesatu egiten dira, lotze-perdoi lehenetsiarekin eta 0.00001 mm-koarekin. Zirkulu batek ardatzaren norabidean barrutik ukitzen duen proba-kasua sortu egiten da, baina lehendik dagoen "cross in XY at shared depth" oharrak haren postprozesatzea blokeatzen du. Saretatik kanpoko barruko ertz inklinatua eta laginik gabeko norabide batean gertatzen den zirkuluaren barruko ukitzea ukatu egiten dira. Proba-kasu zehatzak dira, ez deskribapen orokor bera duen marrazki orori buruzko promesa. Berrikusi izena aipatzen duen ukapena eta sortutako mugimendua; sortu izanak bakarrik ez du bermatzen postprozesatzeko baimena.

Puntaren desplazamendua zero ez denean, hautatutako aldameneko ibilbide batekin gainjartzen den ibilbide desplazatua ere ukatu egiten da, katearen izena aipatuta; laginketaren tarte onartuak ez du lehendik dagoen lasaiera-egiaztapena leuntzen. Lehendik dagoen desplazamendu-banden probak ere saretaren muga du: sareta baino txikiagoa den banden gainjartze edo tarte bat biribiltzean desager daiteke. X=0 eta X=2 posizioetako hormetan eta 1.0000002 mm-ko gutxieneko kono-erradioarekin, banden 0.0000004 mm-ko gainjartze ideala sareta horren azpitik dago. Hautapenaren egiaztapen berriak ez du lehendik dagoen muga hori aldatzen. Utzi **Boundary** ezarpenak beren balio lehenetsietan: alakaren konoa hautatutako horman bermatzen da, beraz, haren ibilbidea ezin da desplazatu ez moztu. Lehendik dagoen ukapen hori berdin aplikatzen zaie modelo-iturriei eta bozeto-iturriei; hautatu beste kate batzuk horren ordez.

MCP bidez, izendatu profila `add_operation` tresnaren iturri gisa, edo erabili `list_features` eta `set_operation_geometry` haren kate- edo geruza-ID-ak hautatzeko. Aldea eta norabidea eragiketaren parametroak dira oraindik. Sortu eta egiaztatu postprozesatu aurretik. Gordetzean eta berriro irekitzean, hautatutako kateak eta ibilbidea mantendu egiten dira. Bozetoko Chamfer eragiketarako soilik den zigiluaren osagai berriak zaharkituta uzten ditu aurreko PR bertsioek gordetako ibilbideak; beraz, gainjartzea duen ibilbide zahar bat ezin da postprozesatu sarrerak aldatu ez direlako soilik. Sortu berriro hautapen-egiaztapen berriekin. Bozetoko Chamfer eragiketak, gainera, erabilitako plano bakoitzaren oinarrizko elementuen geometria zehatzaren hatz-marka hartzen du behin. Plano bat izen bereko beste batekin ordezteak ezin du jada ibilbide zaharra eguneratutzat utzi haren kate-ID-ak aldatu ez direlako soilik. Plano horren beste edozein zati editatzeak ere eragiketa zaharkituta utz dezake; sortu berriro. Hautapenerako erabiltzen diren kate-ID-ek egonkor jarraitzen dute. Modeloko Chamfer, Deburr (bizarrak kendu) eta beste eragiketen zigiluak ez dira aldatu.

Modelo solido baten ertz-begiztaren zati bat bakarrik alakatzeko, hautatu kate ireki bat edo gehiago. Elkarri lotutako hautapenek ibilaldi bakarra osatzen dute. Kate bereiziek ibilaldi bereiziak osatzen dituzte. Fresa ibilaldi bakoitzean materialik gabeko aldetik sartzen eta ateratzen da. Ibilaldi bakoitzak modeloaren horma bat behar du alakaren sakoneran. **Top of Part Z** hautatutako ertzaren gainetik dagoenean eta haren azpian alakaren sakoneran hormarik aurkitzen ez denean, ibilaldiak hautatutako ertzaren justu azpiko horma irakurtzen du horren ordez, eta konoak ertzaren beraren altueratik lan egiten du. Bi lekuetako batean ere hormarik ez duen ibilaldia ukatu egiten da: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (hautatutako alaka-ertz irekiak ez du modeloaren hormarik programatutako alaka-sakoneran). Kate irekietarako, utzi desaktibatuta eremua moldatzen duten **Boundary** ezarpenak.

Geometry fitxako **Do not touch** aukerak modeloaren aurpegiak edo ertz-kateak babesten ditu 2D Chamfer eragiketa batetik. Aukeratu **Pick protected**, hautatu elementuak eta sakatu **Apply**. **Clearance** ezarpenak tarte gehigarria eransten du. Gainerako Boundary ezarpenak ez dira aplikatzen oraindik ere. Konoaren ibilbidea hautatutako ertza da; beraz, ez da elementu baten inguruan mugitzen ez mozten. Ebaketa, murgiltze eta lotura bakoitza erreminta osoarekin egiaztatzen da: konoa, haren gaineko artekak, kirtena eta erreminta-etxea. Konoa kono gisa hartzen da, ez haren inguruko zilindro gisa. Abiadura handiko loturak babestutako elementu baten gainetik igotzen dira piezaren lotura bertikal batean. Hala ere lasaiera baino hurbilago pasatzen den ibilbidea ukatu egiten da, izena aipatuta (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`), eta ez da ezer postprozesatzen. Hautatu kate irekiak, tartea mantentzen duten ertzak bakarrik alakatzeko. Alakatutako ertzaren beraren aurpegi bat ezin da babestu: konoak ebaki egiten du, eta ukapen-mezuak haren izena ematen du.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Alakaren zabalera | 0.8 |
| Geometria | Alakaren angelua | 45° |
| Geometria | Side | Auto |
| Geometria | Perdoia | 0.01 |

Hondoa ez da ezartzen: zabaleratik eta angelutik ondorioztatzen da. Ez du Passes fitxarik.

**Ohiko ukapenak:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (alakatze-eragiketak bere aurpegia kono baten gainean eramaten du: alakatzeko fresa behar du); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (berrogeita bost graduko alakak laurogeita hamar graduko konoa behar du; erremintak ... gradu ditu); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (konoaren arteka laburregia da aurpegi hau dagoen sakonerarako).

Modelo-iturri bateko iraganaldi itxi batean, 2D Chamfer eragiketak arkuak interpolazio zirkularrarekin (G2/G3) idazten ditu, doikuntza perdoiaren barruan geratzen den lekuetan.

## Zirkularra

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Hutsune zirkular bat husten duten iraganaldi zentrokideen goiko bista.](../../../operation-paths.svg#Circular)

**Zertarako:** zentro eta erradio jakineko hutsune biribil bat, eraztunetan ebakia, hondo lauarekin edo kupula-formakoarekin (**Vault - dome floor**). Aukeratu Pocket eragiketaren ordez, zirkulua kota bat denean eta ez modeloaren aurpegi bat.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Zentroa X / Zentroa Y | 0 / 0 |
| Geometria | Erradioa | 25 |
| Geometria | Ganga - kupula-formako hondoa | desaktibatuta |
| Iraganaldiak | Iraganaldi-zabalera / Akaberarako uzten den materiala | 3 / 0 |
| Altuerak | Iraganaldi-sakonera | 5 |
| Lead in / Lead out | Sarrera | Plunge, helize-erradioa 1 |

Circular lau batek maila bateko eraztun guztiak ibilaldi bakarrean ebakitzen ditu sakoneran, maila bakoitzeko sarrera bakarrarekin, **Pass starts at** ordenako lehen eraztunean. Eraztun batetik hurrengorako lotura aitzinapen erradiala da ebaketa-planoan, eta eraztunen legeak frogatzen du bidea libre dagoela; beraz, erreminta ez da eraztun bakoitzean igo eta berriro sartzen. Frogatu ezin den lotura batean erreminta altxatu egiten da, eta ibilbideko ohar batek arrazoia adierazten du. Eraztunen erradioak eta eraztun bakoitzaren arkuak ez dira aldatzen.

Circular lau batek hasiera-puntu bat eta irteera-puntu bat onartzen ditu (Geometry fitxa, edo klik bat ikuspegi-leihoan). Puntu bakoitza zirkuluaren erdigunetik abiatzen den zuzenerdi gisa irakurtzen da; haren X eta Y balioek soilik balio dute. **Pass starts at** ordenako lehen eraztuna hasierako zuzenerdian hasten da, eta hurrengo eraztun bakoitza aurkako zuzenerdian. Azken mailan, azken eraztunak bira oso bat ebakitzen du eta gero aurrera jarraitzen du, ebaketaren noranzkoan, irteerako zuzenerdiraino. Erdigunean edo zirkulutik kanpo dagoen puntu bat, edo Vault motako Circular batean edo inklinatutako Circular batean jarritakoa, ukatu egiten da, eta mezuak izena ematen du. Punturik ezarri ez bada, ibilbidea ez da aldatzen.

**Perpendicular** motako irteera-mugimenduarekin, maila bakoitzeko azken eraztuna ebaketa-aitzinapenean aldentzen da hormatik, zuzen zirkuluaren erdigunerantz, erreminta altxatu aurretik. Irteera-mugimendurako txikiegia den eraztun batek ez du lekurik alboetara ateratzeko: han erreminta aitzinapenean zuzen gora ateratzen da bere ebaketatik, eta ibilbideak hala adierazten du. Irteera-mugimendurik ezarri ez bada, ibilbidea ez da aldatzen.

Altxatutako lotura bat hautatu duzun Ramp edo Helix bidez jaisten da berriro. Hori posible ez den lekuan, erreminta zuzen murgiltzen da. Murgiltze hori aurreko ebaketa batek garbitu ez duen zutabe batean sartzen bada, ibilbideak `EntryStandIn` abisua ematen du (horrelako murgiltze bakoitza zenbatuz), eta oharrak "plunged into material at the plunge feed" dio (materialean murgildu da murgiltze-aitzinapenean). Abisua informaziorako da: postprozesatzea ez da blokeatzen. Erdian ebakitzen ez duen erreminta batek ez du inoiz murgiltze hori egiten; haren altxatutako loturak helize bidez jaisten dira berriro. Mikrako saretatik mikra-zati batez kanpo dagoen zentro batek beste edozeinek bezala lotzen ditu bere eraztunak planoan.

**Vault** motako hondo batek eraztunez eraztuneko ordena mantentzen du: eraztun bakoitzak bere sakonera-mailen segida du, eta Circular eragiketa bertikalki igotzen da **Heights** fitxan ezarritako **Clearance** planora, han zeharkatzen du, eta hurrengo eraztunean sartzen da. Adibidez, Top Z 0 eta Clearance Z 10 mm badira, Vault eraztunen arteko lekualdaketa Z 10 altueran egiten da, baita eraztunek Z 0 azpitik ebakitzen dutenean ere. "clearance plane below the first cut level" (lasaiera-planoa lehen ebaketa-mailaren azpitik) kasua ukatu egiten da; igo Clearance sortu aurretik.

**Ohiko ukapenak:** "circle radius must be positive" (zirkuluaren erradioak positiboa izan behar du); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (iraganaldi-zabalerak fresaren erradioaren barruan egon behar du; azken eraztunak ebaki gabeko muin bat utz lezake).

## Haria

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Erremintak barne-hari baten inguruan egiten duen ibilbide helikoidalaren bista.](../../../operation-paths.svg#Thread)

**Zertarako:** barne-hari baten fresaketa helize-formako hari-fresa batekin. Aukeratu hariztatzeko ardatzaren zikloaren ordez hari handietarako, material gogorretarako, edo hariztatze zurruneko ardatz nagusirik ez duen makina baterako. Hari-neurria erremintatik hartzen da.

**Hautapenak:** zuloak, **Detect holes** bidez aurkituak. Erreminta: hari-fresa bat (hari-neurria duen hariztatzeko ardatz motako erreminta).

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Bottom Z | zulo bakoitzaren hondoa (gainidaztea aukerakoa) |
| Iraganaldiak | Sartze-higidura erradiala iraganaldi bakoitzeko | 0.1 |
| Aitzinapenak | Aldeko fresaketa | aktibatuta (eskuineko haria) |

**Lamaketa baten azpiko haria** lamaketaren hondotik beherako ebaketa gisa egiten da, haren azpiko zulo estuagoan. Hiru kasu baztertzen dira, eta mezuak kasua aipatzen du, zuloaren X Y adierazita: hariaren hondoraino etenik gabe jaisten ez den zuloa ("thread milling cuts only a bore it can see" (hari-fresaketak ikus dezakeen zuloa bakarrik ebakitzen du)); mailaraino sartzen den haria, hau da, zulo estuak hariaren hondotik gora hari-neurri bat baino sakonera txikiagoa duenean; eta hariaren diametro nagusiaren barrualdean dagoen maila, non fresatzeko erremintaren hortzek hura ebakiko luketen.

**Alderik alde doan zulo bat** irteeraraino hariztatzen da. Fresa irteeratik harago doa **Break-through** balioaren adina (Heights fitxa). Lehenetsia hari-neurri bat da, edo aurrerapenaren (lead) laurden bat 4 sarrera baino gehiago dituen hari batean, sarrera-arkua aurrerapenaren laurden bat igotzen baita haria hasi aurretik. Igoera hori baino break-through laburragoa adierazten baduzu, eragiketak ohar bat du, zuloaren zenbat geratzen den haririk gabe irteeran esaten duena. Fresak leku libre hori behar du piezaren azpian.

**Ohiko baztertzeak:** "thread milling needs at least one hole" (hari-fresaketak gutxienez zulo bat behar du); "a thread mill needs a positive pitch to time its helix against" (haria fresatzeko erremintak hari-neurri positiboa behar du bere helizea sinkronizatzeko); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (sartze-higidurak zeroaren eta hari-neurri honi dagokion ... mm-ko hari-sakoneraren artean egon behar du); "the thread at (...) reaches into the step ..." ((...) puntuko haria mailaraino sartzen da); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." ((...) puntuko hariaren gaineko maila hariaren ... mm-ko diametro nagusiaren barrualdean dago).

## Zulaketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Zulaketa-ibilaldi axial baten eta atzerapenaren alboko bista.](../../../operation-paths.svg#Drill)

**Zertarako:** zulaketa, puntuatze-zulaketa, hariztaketa eta mandrinaketa-zikloak, ziklo finkoekin. **Detect holes** botoiak eredutik betetzen du zuloen zerrenda; Zulaketa berri bat hutsik hasten da, eta ez du ezer sortzen zuloak izan arte.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | R planoa (aitzinapena hemen hasten da) (`top_z` MCPn) | ereduaren goialdea + 2 mm |
| Altuerak | Bottom Z | zulo bakoitzaren hondoa; **Override the hole floors** bat ezartzeko |
| Iraganaldiak | Zikloa | Auto: erremintak erabakitzen du (hariztatzeko ardatzak hariztatu egiten du, mandrinatzeko barrak mandrinaketa egiten du, eta barautsak materialeko sakoneraren eta bere diametroaren arabera aukeratzen du); edo Puntuaketa, Zulaketa, Etenkako zulaketa, Hariztaketa (zurruna), Mandrinaketa, Atzeko mandrinaketa, Hariztaketa (erreminta-etxe flotagarria), Otxabuketa, Mandrinaketa fina, Etenkako zulaketa sakona (atzerapen osoa), Hariztaketa (zurruna, txirbil-haustea) |
| Iraganaldiak | Sartze bakoitzaren sakonera (peck) | Auto (zikloaren arabera) |
| Iraganaldiak | Geldialdia hondoan | 0 s |

Erremintak: barautsa, hariztatzeko ardatza edo mandrinatzeko barra.

MCPn (`add_operation`, `edit_operation` eta `list_operation_types`), `top_z` zulaketa-zikloen R planoa da: abiadura handiko desplazamendua gelditu eta aitzinapen-mugimendua hasten den altuera, ez zuloaren ahoa. Zulaketa berri batean, `top_z` lehenespenez ereduaren goialdetik 2 mm gora dago, erreminta aurpegitik aparte hurbil dadin eta hariztatzeko ardatzak sarrera-tartea izan dezan. R planoa zulo baten goialdean ezartzen baduzu, CamCraft-ek hala ere eragiketa sortu eta postprozesatzen du, eta ohar bat gehitzen du (`R plane on hole top:`), ez dagoela hurbiltze-tarterik edo hariztatzeko ardatzaren sarrera-tarterik ohartarazteko.

Auto aukerak zulo bakoitzaren sakonera haren ahotik neurtzen du, ez R planotik. R planoaren eta zuloaren arteko hutsunea ez da zenbatzen. Barautsak Zulaketa-zikloa (`G81`) hartzen du materialean diametro bateko sakoneraraino, txirbila hausteko etenkako zulaketa (`G73`) lau diametroraino, eta atzerapen osoko etenkako zulaketa (`G83`) hortik aurrera. Aukeratu **Deep peck (full retract)** edozein zulotan `G83` lortzeko, adibidez txirbilak pilatzen dituen material itsaskor batean.

Aukeratu **Tap (rigid, chip break)** (`chip_break_tap` MCPn) zulo sakon batean edo material harikor batean txirbila hautsi behar duen hariztatzeko ardatz baterako. Hariztatzeko ardatzak **Peck depth** bateko ebaketa egiten du, haritik atzera ateratzen da eta ebaketan jarraitzen du. Hau segurua da soilik hariztatzeko ardatza atzera ateratzen den bitartean ardatz nagusia eta aitzinapena sinkronizatuta mantentzen dituen zenbakizko kontrol batean. Horregatik, ez da inoiz automatikoa, eta sartze bakoitzaren sakonera (peck) idatzi behar da: Auto baztertu egiten da, eta mezuak Auto aipatzen du. Fanuc postprozesatzaileak bakarrik idazten du, `Q` gisa `G84` aginduan, `M29 S` ondoren, eta soilik haren **Rigid tap M29 before G84** aukera aktibatuta dagoenean. Beste postprozesatzaile bakoitzak eragiketa baztertzen du, mezuan haren izena aipatuta, eta ez du fitxategirik idazten. Zenbakizko kontrolak erabakitzen du atzera-irteera bakoitza noraino doan (distantzia labur bat edo R planoa; Fanuc-en 5200 parametroa, 5 bita). Erremintaren ibilbideak eta simulazioak atzera-irteera bakoitza R planoraino erakusten dute, hori baita bietatik luzeena.

Zulaketak baztertu egiten du finitua ez den jauzi-altuera, hondo, sartze bakoitzaren sakonera (peck) edo ebatzitako hondo bat, mezuan haren izena aipatuta, zulaketaren sartzeak (pecks) planifikatu aurretik. Cross Drill zulaketak, gainera, aitzinapenean sartzen den abiadura handiko desplazamendu bakoitza pieza gordinaren erradioarekin egiaztatzen du, eta baztertu egiten du ardatz nagusia gurutzatzen duen edo barautsaren ertza pieza gordinaren erradioaren barruan jartzen duen abiadura handiko desplazamendua.

Zeharkako zuloak motordun erremintekin egiteko lanak dira: tornu bat edo dorretxodun fresaketa-torneaketa zentro bat behar dute. Fresatzeko makina, plasma, ur-zorrotada, laser, harizko elektrohigadura edo sartze-elektrohigadura makina batean, **Generate** botoiak Cross Drill zulaketa baztertzen du, mezuan haren izena aipatuta ("cross holes are live-tooling work - the mounted machine is a ... with no turret", hau da, zeharkako zuloak motordun erreminten lana dira, eta muntatutako makinak ez du dorretxorik). Fresatzeko makina batean, **Detect holes** botoiak zulo erradiala saltatzen du, eta non dagoen eta zer egin behar den esaten du: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (zulo erradiala saltatu da: makina dorretxorik gabeko fresatzeko makina da; egin zulaketa zulora begira dagoen lotura batean).

Zeharkako zulaketa batek fideltasun txikiagoko eredu bat erabil dezake, haren sare-erroreak egiaztapen-tolerantzia positiboa uzten duenean. CamCraft-ek handitu egiten ditu beharrezko aldentze-distantzia, sarrera, irismena eta erreminta-etxearen lasaiera, errore hori kontuan hartzeko. Piezaren eta abiadura handiko desplazamendu erradialen egiaztapenak ere zorroztu egiten ditu. Erroreak tolerantzia osoa hartzen badu, inportatu eredua berriro urrats-muga handiago batekin.

**Bore** zikloak (mandrinaketa hedatua: sartu aitzinapenean, atera abiadura handian) ardatz nagusia gelditzea behar du atzeratu aurretik. Heidenhain, TinyG eta Carvera-k ezin dute hori egin, eta, beraz, baztertu egiten dute, geldialdiarekin edo gabe: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (mandrinaketak ardatz nagusia gelditzea behar du abiadura handiko atzerapenaren aurretik; postprozesatzaile honek ez du mandrinaketa hedatua onartzen; baztertu egin da eta ez da postprozesatu). Zulaketa arrunta erabilgarri dago postprozesatzaile horietan. Aukeratu beste postprozesatzaile bat, edo beste ziklo bat.

Zuloen detekzioak bereizita mantentzen ditu plaka desberdinetako zulo ardazkideak. Barrunbe itxi baten bi aldeetan lerrokatuta dauden bi zulo (alde bakoitzeko hormak baino zabalagoa den horma bat, halako moldez non erreminta zuzen bat ezin baita hara iritsi ez mutur batetik ez bestetik) bi zulo dira, bakoitza barrunbean itsua, eta ez hutsunea zeharkatzen duen aldez aldeko zulo mailakatu bakar bat.

Zulaketa, Mandrinaketa eta Haria eragiketetan, Start point eta Exit point talde bakoitzak **Pick** botoi bat du: zulo batean klik eginez gero, zulo horren zentroa idazten da. Zulorik ez dagoen lekuan klik eginez gero, ez da ezer idazten, eta egoera-barrak hala adierazten du. Hariztatzen duen Zulaketa batek (**Tap (rigid)**, **Tap (floating holder)**, edo Auto hariztatzeko ardatz batekin) baztertu egiten du ezerk zulatu ez duen zuloa. CamCraft-ek hariaren zirkulu txikiaren barruko pieza gordina irakurtzen du, goialdetik hariztatzeko ardatzaren punturik baxueneraino, eta, pieza gordina bidean dagoen lekuan, loturako aurreko eragiketek uzten duten materiala. Oraindik itxita dagoen zuloa baztertu egiten da, eta mezuak zuloa aipatzen du, haren posizioa, bidean dagoen altuera eta zulatu beharreko diametroa (hariaren diametro txikia) adierazita: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (gehitu hariztaketaren aurretik zulaketa-eragiketa bat, gutxienez hariaren ... mm-ko diametro txikia duena eta hariztatzeko ardatza baino sakonagoa). Aurretik ebaketarik ez egotea, edo aurreko programa bat irakurri ezin izatea, zuloa irekita ez dagoela hartzen da. Pieza gordinik gabeko lotura ez da inoiz hutsunetzat hartzen; beraz, han aurreko programak bakarrik ireki dezake zuloa. Zulaketa hariztaketaren ondorera mugitzen bada, hariztaketa zaharkituta gisa markatzen da.

Zulaketa, Mandrinaketa eta Haria eragiketek jada ez dute mugimendu bakoitzean erremintak piezan nahi gabe egindako ebaketarik jakinarazten, zulo itsu batek beheko irekigune baten gainean dagoen hondo mehea duenean eta erreminta, neurriz, zuloan kabitzen denean. Hondo meheak jada ez du beheko irekigunea zuloaren horma gisa erakusten. Zuloaren barruan dagoen horma batek, adibidez D formako zulo baten alde lauak, edo adierazitakoa baino estuagoa den ereduko zulo batek, postprozesatzea blokeatzen du oraindik.

**Ohiko baztertzeak:** "no holes to drill" (ez dago zulaketa egiteko zulorik); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (puntak altzairua jotzen du ahotik aurrera, eskatutako sakonerara iritsi gabe; egokitu sakonera eta neurria eredura); "tap leaves no thread core" (hariztatzeko ardatzak ez du hariaren muinik uzten); zulatu gabeko zulo batean egindako hariztaketa.

## Mandrinaketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Zulo baten barruko interpolazio zirkularraren bista.](../../../operation-paths.svg#Bore)

**Zertarako:** zuloa baino txikiagoa den fresa batekin zulo bat hustea eta haren akabera egitea. **Rings** estrategiak zulo zabalen ebaketa eraztun zentrokideetan egiten du, mailaz maila: maila bakoitzean erreminta erdigunean murgiltzen da, ekortze erradialek eraztun-zerrenda bakoitza irekitzen dute, eta azken eraztunak hormaren akabera egiten du. **Helical** estrategiak lamaketa baten edo erremintaren diametroaren bikoitzerainoko zulo baten ebaketa egiten du murgiltzerik gabe (ikus behean). Aukeratu Mandrinaketa, Zulaketaren mandrinaketa-ziklo baten ordez, neurri egokiko mandrinatzeko barrarik ez dagoenean.

**Hautaketak:** zuloak, **Detect holes** botoiarekin aurkituak.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Iraganaldi-sakonera (Helical estrategian, helizearen hari-neurria) | 5 |
| Altuerak | Bottom Z | zulo bakoitzaren hondoa |
| Iraganaldiak | Estrategia | Rings (mailaz maila) |
| Iraganaldiak | Sakonera berean errepikatutako iraganaldia (Helical estrategian soilik) | desaktibatuta |
| Iraganaldiak | Iraganaldiaren hasiera (Rings estrategian soilik) | Auto |
| Iraganaldiak | Akaberarako uzten den materiala | 0 |
| Iraganaldiak | Perdoia | 0.01 |

**Pass starts at** (iraganaldiaren hasiera) aukerak maila bakoitzeko eraztunen ordena ezartzen du. **Auto** aukerak erdigunetik kanporantz egiten du ebaketa, eta horman amaitzen du. Zulo batek ez du barneko hormarik; beraz, **Inside** aukerak ordena bera du. **Outside** aukerak lehenik hormako eraztunaren ebaketa egiten du, eta gero erdigunerantz egiten du lan. Maila bakoitza, hala ere, erdiguneko murgiltzearekin hasten da.

**Ohiko baztertzeak:** "boring needs at least one hole" (mandrinaketak gutxienez zulo bat behar du); "clearance plane below a hole entry" (lasaiera-planoa zulo baten sarreraren azpitik dago).

Zulo itsu batean, eraztunen arteko tarteak erremintak hondoan duen irismena erabiltzen du, fresaketa-erreminta torikoak barneko koskarik utz ez dezan hondoan. Zulo txikiek eraztun bakarra mantentzen dute haren hondoko zerrendak elkartzen direnean. 4,096 (lau mila eta laurogeita hamasei) eraztun baino gehiago behar dituen plana baztertu egiten da sortu aurretik; berrikusi zuloaren eta erremintaren neurriak.

Bore (mandrinaketa) orriak **Entry** taldea du: murgiltzea (lehenetsia), **Ramp** edo **Helix**. Hurbiltze-arrapalaren eta helizearen angeluek jaitsiera bakoitza mugatzen dute. Arrapala- edo helize-sarrerak erreminta baino 0.025 mm zabalagoa den zuloraino funtzionatzen du. Arc sarrera ukatu egiten da, eta mezuak izenez aipatzen du.

Bore (mandrinaketa) eragiketaren **Ramp** sarrera sigi-sagan doa lehen ekortze erradialean zehar. Sarrera-angelurik ezarri ezean, 3 gradukoa da. Lotura-angelu bereizi batek ez du aldapatsuagoa egiten. Ekortzea laburregia bada, ibilbideak adierazten du haren ordez murgiltze bat egiten duela murgiltze-aitzinapenean; eraztun batera itzultzeko jaitsiera ere sarrera-oharretan aipatzen da.

### Helical estrategia

Ezarri **Strategy** aukeran **Helical** Passes fitxan. Zulo bakoitzean, erreminta zuloaren gainera mugitzen da lasaiera-altueran, eta materialaren gaineko murgiltze-altueraraino jaisten da. Gero, helize jarraitu bakar bat ebakitzen du, ebakigailuaren ertza amaitutako horman duela, hortik zuloaren hondoraino. Hondoan, zirkulu lau oso bat egiten du arrapalaren maila kentzeko. Ondoren, hormatik erdialdera aldentzen da eta atzeratu egiten da. **Spring pass** aukerak hondoko bigarren zirkulu bat gehitzen du, sakonera gehigarririk gabe. Aldez aldeko zulo batean, helizeak hondotik harago jarraitzen du, irteerako gaindiketaren (break-through) beste.

Heights fitxak **Helix pitch** deitzen dio iraganaldi-sakonerari: helizearen bira bakoitzeko jaitsiera. Feeds fitxako **Climb milling** aukerak noranzkoa ezartzen du (aldeko fresaketa erlojuaren orratzen aurkako noranzkoan da, G3). Helizeak Lead-in fitxako arrapala-aitzinapena erabiltzen du, bat ezartzen baduzu, eta bestela ebaketa-aitzinapena. Lead-in fitxako **Engagement** muga aktibatuta dagoenean, helizearen aitzinapena eta hondoko lehen zirkuluaren aitzinapena mugara eskalatzen dira, eta ibilbidearen oharrek hala adierazten dute. Spring pass iraganaldiak ebaketa-aitzinapena mantentzen du. Lead-in fitxako mailen arteko loturak ez dira aplikatzen, helizeak ez baitu mailarik.

Helize bakar batek ebakigailuaren barneko ertza erdira iristen denean bakarrik garbitzen du hondoa. Hondo lauko fresa batekin, zulorik handiena erremintaren diametroaren bikoitza da (gehi akaberarako uzten den materialaren bikoitza): Ø6 fresa batek Ø12 arteko zuloak ebakitzen ditu. **Detect holes** komandoak zulo zabalagoak saltatzen ditu eta izenez aipatzen ditu. Zulo horretarako, erabili Rings estrategia edo erreminta handiago bat.

Erdian ebakitzen ez duen ebakigailu batek ebaki gabeko muin bat du bere ardatzean (bere diametroaren laurdena, murgiltzeko erregela bera). Helizeak zuloaren ardatza ebakitzen du soilik hormako zirkulua ardatzetik gutxienez distantzia horretara geratzen denean; beraz, halako ebakigailu batentzako zulorik txikiena bere diametroa gehi diametroaren erdia da (gehi akaberarako uzten den materialaren bikoitza): Ø9, Ø6 fresa batekin. Erdian ebakitzen duen erremintak ez du halako mugarik.

**Pass starts at** ez zaio Helical estrategiari aplikatzen, zulo bakoitzeko helize bakar batek ez baitu eraztunen ordenarik. Utzi **Auto** balioan.

Adibidea: M6 abeilanaketa zilindriko bat, Ø11 x 7 sakonekoa, Ø6 hondo lauko fresa batekin eta 1 mm-ko helizearen hari-neurriarekin. Erremintak materialaren gainetik 2 mm-ra hasten du helizea (murgiltze-altuera lehenetsia), eta bederatzi bira egiten ditu hondoraino. Gero, hondoko zirkulu bat ebakitzen du.

**Helical estrategiaren ukapenak:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor"; "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (balioa beherantz biribiltzen da; beraz, erakusten den bezala idatz dezakezu). 15 gradu baino aldapatsuagoa den helize bat murgiltze batetik hurbil dago. Erreminta baino apur bat bakarrik zabalagoa den zulo batean gertatzen da. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting"; "Pass starts at ... is not available with the Helical strategy".

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
