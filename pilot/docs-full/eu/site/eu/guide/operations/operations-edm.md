+++
title = "Harizko eta sartze bidezko elektrohigadura"
description = "Wire Contour, Sinker Burn eta Sinker Side Burn eragiketak: behar dituzten EDM makina eta baldintzak, haien ezarpenak eta balio lehenetsiak, eta gehien aurkituko dituzun errefusatzeak."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri hau [eragiketen](@/guide/operations/_index.md) zintako EDM moten erreferentzia da: **Wire Contour**, **Wire EDM** taldeko mota bakarra, eta **Sinker Burn** eta **Sinker Side Burn** (**Side Burn** izenburuarekin), **Sinker EDM** taldeko bi motak. Fitxei buruz eta klik batek zer hautatzen duen jakiteko, ikus orri hori; errefusatze batek oro har zer esan nahi duen jakiteko, ikus [Errefusatze bat irakurtzea](@/guide/reference/refusals.md).

Luzerak mm-tan daude (hazbetetan, hazbeteko dokumentu batean); aitzinapenak mm/min-tan. Harizko motak datoz lehenengo; murgiltze bidezko motak [Sinker EDM](#sinker-edm) ataletik aurrera datoz.

Urdinak eragiketaren desplazamendua erakusten du; laranja etenak hurbiltzea eta atzeratzea erakusten du; grisak pieza erakusten du. Eskema hauek ez dira sortutako NC ibilbideak, eta ez dute eskalarik.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Harizko elektrohigadura: makina, haria eta postprozesatzailea

**Harizko elektrohigadura-makina bat.** Wire Contour eragiketak makina-fitxategian `wire_edm` mota deklaratzen duen lotura (setup) bat behar du. Liburutegiak **Sodick ALC400G** makina dakar; haren ibiltartea eta konikotasun-muga adierazita daude. Adibidezko hasierako multzo bat ere badakar: hiru baldintza, gidarien altuerak eta hariaren pasatze automatikoa (ikus beherago **Baldintzak**). Adibideei esker, lehen Wire Contour bat sortu eta postprozesatu daiteke. Ez dira Sodick-en balioak: ordeztu itzazu ebaketa egin aurretik. Beste makina baterako, eman haren datuak dituen fitxategi bat (gakoak [Makina motak](@/guide/check-and-post/machines.md) orrian daude). **Wire EDM** zintako taldea mota horretako makina bat muntatuta dagoenean bakarrik agertzen da. Beste edozein makinatan eragiketa errefusatu egiten da ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), eta harizko elektrohigadura-makinak, berriz, ez du beste motarik onartzen ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Liburutegiko erremintarik ez.** Haria ez da erreminta-liburutegiko erreminta bat: haren diametroa eta elektrodoaren eta piezaren arteko tartea makinaren EDM **baldintzatik** datoz, bientzako iturri bakarra baita. Erreminta bat izendatzen duen eragiketa errefusatu egiten da ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Baldintzak.** Makina-fitxategiak bere baldintzak `edm.conditions` atalean zerrendatzen ditu, bakoitza `id` batekin eta, hari bidezko ebaketa baterako, `gap` batekin (alde bakoitzeko) eta `wire_diameter` batekin, zure makinaren eskuliburutik hartuta. CamCraft programak bi zenbaki horiek bakarrik irakurtzen ditu; potentzia eta garbiketa-fluxua zenbakizko kontrolaren esku geratzen dira, eta hark baldintzaren id-aren arabera aukeratzen ditu.

**Sodick ALC400G** fitxategiak 0.25 mm-ko hari baterako adibidezko hiru baldintza dakartza: `C110` (arbastaketa, tartea 0.04 mm), `C120` (akabera-iraganaldi arina, tartea 0.02 mm) eta `C130` (akabera, tartea 0.01 mm). Bakoitzak "EXAMPLE - not a Sodick figure" oharra du. Fitxategiak gidarien adibidezko altuerak (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) eta `edm.awt: true` ere adierazten ditu; beraz, Sodick postprozesatzaileak T91 / T90 idazten du. Adibideak ordezteko:

1. Kopiatu `sodick-alc400g.mch` eta eman kopiari zure modelo-izena.
2. `edm.conditions` atalean, idatzi errenkada bat zure zenbakizko kontrolaren taulako baldintza bakoitzeko: haren C zenbakia `id` gisa, alde bakoitzeko elektrodoaren eta piezaren arteko tartea `gap` gisa, eta haren haria `wire_diameter` gisa.
3. Ezabatu zure taulan ez dauden adibide-errenkadak.
4. Ezarri `edm.lower_guide_z` eta `edm.upper_guide_z` zure gidarien altueretara. Ezarri `edm.awt` `false` baliora zure makinak haria automatikoki pasatzeko gailurik ez badu.
5. Muntatu kopia loturan. Kendutako adibide-id bat izendatzen duen eragiketa errefusatu egiten da, eta mezuak id hori izendatzen du.

**Postprozesatzea eta egiaztapenak.** Harizko makinetarako, barneko **Generic ISO Wire EDM** eta **Sodick Wire EDM (Mark 21)** postprozesatzaileak daude. Erabiltzailearen `.cps` postprozesatzaile batek `wireEdm = true` deklara dezake; postprozesatu aurretik, haren manifestua eta makinaren euskarria egiaztatzen dira. Ikus [Postprozesatzea](@/guide/check-and-post/posting.md). Makinaren EDM kodeak eta baldintzak benetako kontrolaren eskuliburutik hartu behar dira. Programak hariaren ebakiaren zabalera, profila, haria sartzeko puntua, askatze-plana eta makinaren adierazitako mugak egiaztatzen ditu. Simulate-k ez du lehengairik kentzen harizko lanetan: hariaren egiaztapenek epaitzen dute lan hori.

Sodick postprozesatzaileak 2 ardatzeko ebaketa bertikalak soilik onartzen ditu. Konikotasuna, 4 ardatzeko profilak, onartzen ez diren angelu-hitzeko mugimenduak eta kontrolaren aldeko G41/G42 H erregistroko konpentsazioak errefusatu egiten ditu, eta mezuan eragiketaren izena aipatzen du. CamCraft-ek berak sortutako hari-zentroaren ibilbidea egiaztatzen du, ez kontrolean bereiz aukeratutako konpentsazioa. Ez dira onartzen ibilbide bereko akabera-iraganaldi arinen desplazamenduak. Harizko makinak makina-editorean bere **Tank** (urperatua edo urperatu gabea) eta **Flushing** (handia edo txikia) adierazten dituenean, Sodick postprozesatzaileak T94 / T89 eta T84 / T85 idazten ditu haria sartzeko eragiketa bakoitzaren ondoren, baldintza-hitzaren aurretik; adierazi gabe utziz gero, ez dira programatzen eta kontrolean ezartzen dira. Ez dira inoiz idazten depositua betetzeko, husteko, garbiketa-ponpako eta hari-eragingailuko hitzak. Sodick irteera oraindik ez da benetako kontrol batean egiaztatu.

<a id="wire-contour"></a>

## Hari bidezko ingerada

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Hariak hasiera-zulo batetik matrize-profil baten inguruan egiten duen ibilbidearen goiko bista.](../../../operation-paths.svg#WireContour)

**Zertarako:** piezan zehar profil bat ebakitzeko, hari bertikal edo inklinatu batekin. **Matrize** batean irekidura gordetzen da (haria profilaren barrutik doa eta nukleoa erori egiten da); **puntzoi** batean pieza gordetzen da (haria profilaren kanpotik doa). Ebaketa hasiera-zulo batean hasten da, zuzenean sartzen da ibilbideraino, profilari bira bat ematen dio erlojuaren orratzen aurkako noranzkoan eta etorri den bidetik irteten da.

**Hautapenak:** ebaki beharreko profil itxi bakarra, Geometry fitxan. Ezer hautatu gabe, ereduaren aldez aldeko siluetan egiten du ebaketa, eta orduan silueta horrek ingerada bakarra izan behar du. Trontzaketa ireki batek tarte ireki bakarra erabiltzen du, bi muturretan pieza gordinaren ertzera iristen dena, eta **Left** edo **Right** aldea. **Run-out clearance** eremuak adierazten du haria sartzeko puntua eta irteerako muturra pieza gordinetik zenbat harago dauden.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Side | Matrizea - haria profilaren barrutik doa; edo Puntzoia - haria profilaren kanpotik doa |
| Geometria | Hasiera-zuloa adierazita | desaktibatuta |
| Geometria | Hasiera-zuloaren X / Hasiera-zuloaren Y | 0 / 0 lehen aldiz markatzean |
| Geometria | Barne-izkina zorrotzak hariaren erradioan | desaktibatuta lehenespenez |
| Geometria | Konikotasun-angelua | 0 gradu (bertikala) |
| Geometria | 4 ardatz (goiko eta beheko profilak) | desaktibatuta |
| Altuerak | Piezaren goialdea | ereduaren goialdea |
| Altuerak | Piezaren behealdea | ereduaren behealdea |
| Iraganaldiak | Baldintza | (bat ere ez hautatuta) |

Ez dago Lead in / Lead out fitxarik, ezta Feeds (aitzinapenak) fitxarik ere: sarrera hasiera-zulotik abiatzen den lerro zuzena da, eta kontrolaren sorgailuak baldintzaren arabera ezartzen du ebaketa-abiadura.

**Ebakiaren zabalera.** Ibilbidea hariaren zentroa da: hariaren erradioa + txinparta-tartea urruntzen da profiletik, zuk adierazitako aldera. Aldea ez da inoiz geometriatik asmatzen. Sortutako ibilbidearen oharrek aldea, desplazamendua eta haren bi osagaiak, ebakiaren zabalera (desplazamenduaren bikoitza) eta hasiera-zuloa ematen dituzte.

**Konpentsazioa.** Wire Contour eragiketak konpentsazio-modu bat du: computer, control edo wear. Computer konpentsazioarekin, postprozesatzaileak hari-zentroaren ibilbidea idazten du. Control konpentsazioarekin, hori onartzen duen postprozesatzaile batek (Sodick LN2W postprozesatzailea) piezaren ingerada idazten du eta kontrolari uzten dio hariaren konpentsazioa G41 / G42 bidez aplikatzen. Modu guztietan, hariaren arauek hari-zentroaren ibilbidea epaitzen dute. Kontrolaren konpentsazioa idatzi ezin duen postprozesatzaile batek errefusatu egiten du, eta mezuan izenez aipatzen du.

**Gidarien irismena.** Jatorria piezaren behealdean duen pieza bat postprozesatu egiten da beheko gidaria Z0-n dagoenean. Gidarien irismenaren egiaztapenak ez du koma higikorreko biribiltze-errorea tartetzat hartzen, eta haren mezuek ez dute inoiz "-0.000" inprimatzen.

**Hasiera-zuloa.** Idatzi haren X eta Y; ez da ikuste-leihoan hautatzen. Matrize batean nukleoan egindako zulo bat da, profilaren barruan; puntzoi batean, profiletik kanpoko zulo bat edo pieza gordinaren ertza da. Bi kasuetan, profiletik ebakiaren desplazamendua baino urrunago egon behar du.

**Altuerak.** Iraganaldi bakarra piezan zehar. Profila goialdean irakurtzen da, eta ibilbidea beheko planoan programatzen da; behealdeak goialdearen azpian egon behar du.

**Baldintza.** Condition zerrendak muntatutako makinak adierazten dituen baldintzak eskaintzen ditu. Makinak jada adierazten ez duen baldintza bat "... (not stated by the machine)" (makinak adierazi gabea) gisa ageri da, beste bat hautatu arte.

**Iraganaldiak eta askatzea.** **Add skim** botoiak iraganaldi bat gehitzen du arbastu-ebaketaren ondoren. Hautatu akabera-iraganaldi arin bakoitzaren baldintza, alderantzizko noranzkoaren marka eta zerrendako ordena. Erabili mugitzeko eta kentzeko botoiak ordena hori aldatzeko. Akabera-iraganaldi arinak ezin dira konikotasunarekin, 4 ardatzekin, eusteko zubiekin edo nukleoa erretzearekin konbinatu. **Freed piece captured** aukerak adierazten du biltzaile batek, iman batek edo makinaren euste-sistema batek askatutako pieza harrapatzen duela. Bestela, **Hold with tabs** aukerak kopurua, zabalera, profileko kokapenak eta **Tab cut-off condition** esplizituki adieraztea eskatzen du. **Burn out the pocket (no core)** aukerak barrualdea kentzen du desplazatutako eraztunen bidez; **Wall clearance** balioak gutxienez ebakiaren desplazamenduaren adinakoa izan behar du. Askatze-plan osatugabea errefusatu egiten da.

**Closing overlap** (profil itxiak) eremuak ebaketa juntura baino harago eramaten du, adierazitako luzeran, irteera-mugimenduaren aurretik, hasierako puntuan markarik gera ez dadin. Akabera-iraganaldi arin batek gainjartze bera hartzen du. Errefusatu egiten da eusteko zubiekin, tarte ireki batean eta luzera negatiboarekin. Tarte ireki baterako, **Centre** aldeak arteka bat ebakitzen du tartearen lerroan zehar: ebakiak bi aldeak erretzen ditu eta ez da alderik gordetzen. Akabera-iraganaldi arinek tarte irekietan ere funtzionatzen dute. Iraganaldi arin bakoitza berriro sartzen da tartearen hasierako muturretik, materialik gabeko gunetik. Tarte ireki batean alderantzizko akabera-iraganaldi arina errefusatu egiten da, eta mezuan izenez aipatzen da.

**Konikotasuna.** **Taper angle** positiboak profila zabaltzen du goiko planotik beherantz; negatiboak estutu egiten du. Makinak gehieneko konikotasun bat adierazi behar du. Zero ez den konikotasun bat ezartzea errefusatu egiten da Apply sakatzean, baldin eta `edm.max_taper_deg` falta bada, angeluak balio hori gainditzen badu edo U/V makina batek gida-planorik ez badu. U/V makinek beren gidarien geometria erabiltzen dute. Angelu-hitzeko kontrolek, aldiz, angelu positiboaren noranzko esplizitua eta izkina-araua behar dituzte `edm.taper_angle` gakoan, konikotasun-kodeekin batera. CamCraft-ek `mitre` eta `cone` izkina-arauak modelatzen ditu. Izkina batekin topo egiten duen cone sarrera errefusatu egiten da; mugitu hasiera-zuloa. Angelu-hitzeko kontrol batek ezin du ebaketa egin goiko eta beheko profil desberdinekin.

**4 ardatzeko profilak.** Hautatu goiko profil bat goiko planoan eta beheko profil bat beheko planoan. Aukeratu parekatzea arku-luzeraren arabera edo **By sync points**, eta ezarri **Twist tolerance**. Sinkronizazio-bikoteak idatzi egin daitezke, edo **Pick sync points in the viewport** bidez bildu: egin klik goiko profileko erpin batean, eta gero beheko profileko erpin batean. **Apply** botoiak bikoteak gordetzen ditu. Abaniko-formako sortzaile-multzo batek (fan) mutur bat geldirik eduki dezake, bestea tarte bat zeharkatzen ari den bitartean. Errefusatu egiten dira gurutzatutako bikote-ordena, sortzaile berdin-berdinak eta mutur batean anbiguoa den bira oso bat. Bereizitako tarte irekiak ez dira profil batean josten; hautatu aurpegi bat edo ertz-kate itxi bat.

Bi profilak elkarren kontra biratzen diren tokietan, hari zuzen bat ezin da haien arteko gainazalean egon: gehienez bihurdura-perdoiaren adina urruntzen da. **Stand off** aukerak adierazten du non. **Only where the surface twists** aukerak (lehenetsia) tarte zuzen bakoitzean neurrira egiten du ebaketa, eta haria bihurduran bakarrik urruntzen du. **The same all round** aukerak tarte guztiak urruntzen ditu, tarterik txarrenak behar duen adina. Perdoia baino gehiago behar duen bihurdura bat dagoen tokian bertan errefusatzen da.

**Verify tolerance.** Postprozesatu aurreko egiaztapenak ereduaren fazetak irakurtzen ditu. Loft bidez sortutako eredu baten fazetak benetako gainazalaz harago geratzen dira, eredua fazetatzeko erabilitako korda-perdoiaren adina gehienez; horregatik, ondo egindako 4 ardatzeko ebaketa bat mikra gutxi batzuetako nahi gabeko ebaketa gisa irakur daiteke piezan. Adierazi perdoi hori ebaketaren **Verify tolerance** eremuan: orduan egiaztapenak ebakiari fazetetan horrenbeste sartzen uzten dio, eta ez gehiago, eta txostenak pasatzen utzi duen irakurketarik sakonena adierazten du. 0 balioak (lehenetsia) fazetak diren bezala egiaztatzen ditu. Piezan nahi gabe egindako ebaketa beti errefusatzen da, edozein altueratako irakurketarik sakonena emanez, ereduaren perdoiak azaltzen duen ikus dezazun. Balioak ebakiaren desplazamenduaren azpitik egon behar du, eta gehienez 0.25 mm izan.

**Taper angle** duen ebaketa bat inportatzaileak berak bermatzen duen korda-perdoiarekin epaitzen da, 0.005 mm. Zehaztasun murriztuarekin inportatutako eredu batek ez du inoiz perdoi hori zabaltzen: eredu lakarrak egiaztapena zorrotzago egiten du, ez lasaiago. CamCraft-ek zehaztasuna ezagutzen ez duen eredu bat (CamCraft-ek sarearen zehaztasuna erregistratzen hasi aurretik gordetako proiektu bat) errefusatu egiten da, eredua izendatzen duen mezu batekin; inportatu berriro, egiaztapenak zehaztasun ezaguna izan dezan.

**Barne-izkinak.** **Geometry** fitxan, **Sharp inside corners at the wire radius** desaktibatuta dago lehenespenez: ebakia iritsi ezin den izkina, arteka edo estugunea errefusatu egiten da. Aktibatu hariaren beraren izkinako erradioa onargarria denean soilik. Ibilbideak hariaren erradioa + txinparta-tartea mantentzen du barne-izkina zorrotz batean, eta haren oharrek ebaki gabe geratzen den hondarrik handiena eta haren kokapena adierazten dituzte. Adibidez, 0.25 mm-ko hari batek, 0.02 mm-ko txinparta-tartearekin, 0.145 mm-ko izkinako erradioa uzten du. Baimen-muga horrek 60 gradu edo gehiagoko izkina zorrotzak onartzen ditu; ez ditu onartzen edozein arteka estu edo izkina zorrotz (angelu txikikoak). "even with sharp inside corners stated" (barne-izkina zorrotzak adierazita ere) dioen errefusatze batek esan nahi du soberakinak hariaren erradioa + tartea gainditzen duela. Ireki izkina gutxienez 60 gradura, biribildu ereduan, edo aukeratu hari meheagoko baldintza bat.

Oharrak hozka estuak ere aipatzen ditu: hariaren erradioa + tartea halako bi baino estuagoa den sakonera txikiko hozka edo arteka ebaki gabe geratzen da, eta oharrak hala dio, zabalera horrekin. Akabera-iraganaldi arinak daudenean, oharrak azken iraganaldiak uzten duena ematen du, ez baita iraganaldirik azkena baino profiletik hurbilago geratzen; "(after the last pass, skim N)" testuarekin amaitzen da, eta arbastu-iraganaldiaren oharra ordezten du.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Muntatu **AGIECUT Classic 2S (template)** eta konfiguratu instalatutako makinarako. Makinaren **EDM** ezarpenetan, gehitu `AGIE_QN2` arbastu-baldintza hotzean lan egiteko trokel-altzairurako (0001 materiala) eta 0.25 mm-ko Berco Cut hariarako. Ezarri aurrebistako tartea 0.005 mm-an. Erabili 350 × 250 mm-ko XY eremuaren barruan sartzen den pieza gordin angeluzuzena, lehen lan-jatorri biratu gabea pieza gordinaren goiko aurpegian duela. Aurrebistako tarteak CamCraft-en kokatzen du haria. Kontrolak bere teknologia erabiltzen du ingerada nominala konpentsatzeko.

Sortu **Wire Contour** bertikal bat eta hautatu **Agie Wire EDM (AgieVision)** hemen: **Post**. Aukeratu **One program** eta lan-direktorio berri bat. Ezarri **Separation cut length (mm)** 1.0 balioan ebaketa itxietarako eta 0 balioan mozketa ireki baterako. Lana higadura-urratsak zeroan dituela irekitzen da. Gorde elkarrekin bere ISO, SBR eta SBL fitxategiak. Berrikusi benetako kalitatea eta esleitu dagokion TECCUT teknologia kontrolean. Ebaki aurretik, egiaztatu lanaren benetako zero-puntua, ibiltartea eta konpentsazioak FORMALCHECK eta GRAFICHECK bidez. Ebaketa itxietan, egiaztatu askatutako pieza bakoitzaren bereizketa eta euskarria.

### QN2 pieza gordinaren lodiera eta konpentsazioak

Modelatutako puntzoi baterako, QN2-k behean ageri diren pieza gordinaren lodiera neurtuak onartzen ditu. Matrizeak, mozketa zuzenak, bi puntzoiko taldeak eta DXF arkudun puntzoiak 20 mm-ko pieza gordina behar dute, bakoitzak. Taulako kotak milimetrotan daude.

| Pieza gordinaren lodiera | Arbastaketa | Errepasoa 1 | Errepasoa 2 | Errepasoa 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft-ek hautatutako lodierarako neurtutako arbastu-konpentsazioa erabiltzen du izkinak egiaztatzeko. Aurpegi zuzeneko marjinak hariaren erradioa barne hartzen du, eta lodiera hauetan 0.4 mm-ra biribiltzen da gorantz. Kanpoko izkina zorrotzek leku gehiago behar izan dezakete. Postprozesatzaileak taulatik kanpoko lodierak baztertzen ditu.

### Barne-izkinak dituen modelatutako puntzoia

Erabili solido itxi eta bertikal bakarra, muturrak lauak dituena pieza gordinaren planoetan. Hautatu puntzoi osoa eta ezarri **Side** **Punch** balioan. Berretsi **Freed piece captured**. Jarri haria sartzeko 2 mm-ko zulo osoa hondakin-zatian, pieza gordinaren barruan. Sarrera-mugimendu perpendikularrak gutxienez 3 mm behar ditu zulotik, eta gutxienez 3 mm-ko aurpegi zuzena sarreraren alde bakoitzean.

Barrurantz doan hozka bat onar daiteke arbastu-konpentsazioa izkina nominal bakoitzera 0.002 mm-ko aldearen barruan iristen bada. CamCraft-ek, gainera, egiaztatzen du segmentu bakoitzean bere izkinetako loturak sartzen direla, eta hariak egiten duen ibilbideak ez dituela ukitzen ondoz ondokoak ez diren aurpegiak. Estuegia den hozka bat, edo kanpoko aurpegi batetik sarrera-mugimendu garbirik ez duen puntzoi bat, baztertu egiten du.

### Alde batetik bestera doan irekidura ganbila

**Geometry** atalean, hautatu 20 mm-ko plaka bertikal batean alde batetik bestera doan irekidura ganbil baten goiko ertz osoa, eta ezarri **Side** **Die** balioan. Berretsi **Freed piece captured** loturak hondakin-zatiari eusten dionean. CamCraft-ek hautatutako ertza altuera osoko irekidurarekin alderatzen du, eta hondo itsua, ertz osatugabea edo plakaren kanpoko ertza baztertzen ditu.

Jarri haria sartzeko 2 mm-ko zulo osoa irekiduraren barruan. Sarrera-mugimendua irekiduraren barrutik iritsi behar da horma zuzen batera, gainerako hormak ukitu gabe. CamCraft-ek geratzen den plaka eta izkinetarako irismena 0.245 mm-ko arbastu-konpentsazioarekin egiaztatzen ditu. Izkina elkarzut batek ez du irismenaren egiaztapena gainditzen. Lanak matrize-aldea adierazten du; beraz, kontrolak irekiduraren barrurantz konpentsatzen du.

### Mozketa ireki zuzena

**Geometry** atalean, hautatu geratzen den altuera osoko solidoaren X edo Y ardatzarekiko paraleloa den ertz zuzen bat, 20 mm-ko pieza gordinaren aurrez aurreko aurpegietara iristen dena. Aukeratu **Left** edo **Right**, ebakiaren zabalera hondakinaren aldean jartzeko, eta kendu **Start hole stated** laukiaren marka. Ezarri **Run-out clearance** gehienez 3.6 mm-an.

**Passes** atalean, berretsi **Both pieces clamped through all passes** eta **Stock centered in installed XY travel**. Postprozesatzaileak ebaketa 4 mm luzatzen du mutur bakoitzean materialetik kanpora, eta sarrera- eta irteera-puntu bereiziak kokatzen ditu 3 mm hondakinaren alderantz. Pieza gordinaren izkinak eta ibiltartea arbastu-konpentsazioarekin eta hariaren erradioarekin egiaztatzen ditu. Muntaketak hautatutako aldea eta materialetik kanpoko bi amaiera-puntu gordetzen ditu, zero bereizketarekin.

### Bi puntzoi lan bakarrean

Erabili bi **Wire Contour** eragiketa 20 mm-ko pieza gordin eta lotura berean. Eragiketa bakoitzerako, hautatu beste puntzoi bat, osorik. Erabili hari eta QN2 baldintza bera. Adierazi haria sartzeko zuloa eta berretsi piezari eusten zaiola puntzoi bakoitzean. Ebaketa-eremuek tarte argia izan behar dute beren artean X edo Y norabidean. Eremu bakoitzak puntzoia, haren zuloa eta sarrera-mugimendua, arbastu-izkina urrunena eta hariaren erradioa hartzen ditu. CamCraft-ek lan osoa baztertzen du eremuak bi ardatzetako batean ere bereizi ezin badira.

Erabili gehienez zazpi letra larri edo digituko lan-izen bat, letra batekin hasten dena. Lanak bi ISO objektu, SBR bat eta SBL bat ditu. Kontrolean, esleitu teknologia eta egiaztatu lan bakoitzaren askatze-sekuentzia.

### DXF zirkulu- edo estadio-formako puntzoia

Inportatu DXF bat, kokatu pieza gordinaren goiko aurpegian eta hautatu kate itxi bat **Geometry** atalean, piezari eusten zaion **Punch** bertikal baterako. Erabili 20 mm-ko pieza gordina eta QN2. Zirkulu batek 6 eta 15 mm arteko erradioa eta sarrera-mugimendu erradial horizontal edo bertikala behar ditu. Estadio-formak bi zirkuluerdi ukitzaile berdin eta X edo Y ardatzarekiko paraleloak diren bi alde zuzen behar ditu, bakoitza gutxienez 6 mm luze. Jarri zuloa profiletik gutxienez 3 mm-ra, eta sartu estadio-forman alde zuzen batetik, sarreraren alde bakoitzean gutxienez 3 mm-ko horma zuzena dagoela.

Postprozesatzaileak zentroak, erradioak eta amaiera-puntuak bost hamartarreko ISO saretan egotea eskatzen du. Arbastu-ebaketak planoaren gainerakoa ukitzen ez duela eta pieza gordinaren barruan geratzen dela egiaztatzen du. Aurrebistak arkuen inguruko poligono bat erabiltzen du. AgieVision ISO objektuak erlojuaren orratzen aurkako noranzkoko `G03` arku nominalak idazten ditu, `I` eta `J` zentro inkrementalekin.

### Eskatu CCB035 puntzoi baterako

0.25 mm-ko Berco Cut hariarekin 20 mm-ko altzairuan egindako poligono itxiko puntzoi baterako, gehitu `AGIE_BERCO_RA035` arbastu-baldintza, 0.005 mm-ko aurrebista-tarte berarekin, eta hautatu **Passes** atalean. Lanak **CCB035** eskatzen du, Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm eta abiadura-aukera gaituta. Higadura-urratsak zeroan dituela irekitzen da. Baldintza honekin, beste lodierak, matrize-irekidurak, mozketa irekiak, puntzoi-taldeak eta DXF arkudun puntzoiak baztertu egiten dira.

Teknologia esleitu aurretik, egiaztatu TECCUT-ek `TYPE:VS` erakusten duela eta `estbca25nsn060b035020` aurrez hautatzen duela. Egiaztatu bost konpentsazioak hurrenkera honetan: 0.234, 0.189, 0.154, 0.139 eta 0.129 mm. CamCraft-ek lehen konpentsazioa erabiltzen du arbastuko tarte-egiaztapenetarako. Gelditu teknologia edo konpentsazioak bat ez badatoz. Ra 0.35 µm eskatutako gainazal-akabera da.

### Eskatu Cobra Cut D 0.25 mm 40 mm-ko puntzoi baterako

0.25 mm-ko Cobra Cut D hariarekin 40 mm-ko altzairuan egindako poligono itxiko puntzoi baterako, gehitu `AGIE_COBRA_RA030` arbastu-baldintza (kalitatea **CCD030**, Ra 0.30 µm, 4 iraganaldi) edo `AGIE_COBRA_RA070` (kalitatea **CCD070**, Ra 0.70 µm, 3 iraganaldi), 0.005 mm-ko aurrebista-tarte berarekin. Piezak eta lanak, biek ezartzen dute Cobra haria. Egiaztatu konpentsazioak hurrenkera honetan: 0.250, 0.170, 0.145 eta 0.135 mm CCD030-rako; 0.245, 0.165 eta 0.140 mm CCD070-rako. Baldintza hauekin, beste lodierak, matrize-irekidurak, mozketa irekiak, puntzoi-taldeak eta DXF arkudun puntzoiak baztertu egiten dira.

### Classic Cut 2S ikuskapen nominala

Erabili **Setup → Post → Agie nominal inspection** DXF irekidura itxi bakar batetik ikuskapen-muntaketa bat sortzeko. Erabili 10 mm-ko erreferentziako pieza gordina, lanaren Z zeroa haren goiko aurpegian duela, eta 0.25 mm-ko hari-erreminta bat. Zehaztu irekiduraren barruan osorik sartzen den haria sartzeko 3 mm-ko zulo baten zentroa. Hautatu gordetako eragiketa eta erabili **Export Agie inspection setup**.

AgieVision esportazioak geometria nominala eta zero lan-urrats daramatza. Erabili geometria kontrolean ikuskatzeko. CLI eta MCP komandoak eta kontrolaren egiaztapen-mezuak ikusteko, ikusi [ikuskapena esportatzeko prozedura](@/guide/automate/mcp.md#agie-nominal-inspection).

## Wire Contour eragiketaren ukapenak

**Apply** sakatzean edo sortzean, baldintzari buruz:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (Wire Contour eragiketak harizko elektrohigadurako makina bat behar du bere muntaketan; makinaren EDM baldintzek hariaren diametroa eta txinparta-tartea adierazten dituzte);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (Wire Contour eragiketak ez du EDM baldintzarik izendatzen; aukeratu makinaren baldintzetako bat) - aukeratu bat Passes fitxan; "it states none - add edm.conditions to the machine file" mezuak esan nahi du makinaren fitxategiak ez duela bat ere zerrendatzen;
- "machine ... states no EDM condition \"...\" (it states ...)" (makinak ez du EDM baldintza hori adierazten) - identifikatzailea ez dago makinaren fitxategian;
- "machine ...: EDM condition \"...\" states no gap" (edo "no wire_diameter") - gehitu falta den zenbakia baldintza horri.

**Generate** sakatzean, geometriari eta haria sartzeko zuloari buruz (bakoitza "wire contour:" testuarekin hasten da):

- "no profile to cut" (ez dago ebakitzeko profilik);
- Profil ireki bat Die edo Punch aldearekin: erabili Left edo Right onartutako ebaketa ireki baterako. Profil itxi anitzek eragiketa eta hasiera bereiziak behar dituzte.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profilak bere burua gurutzatzen du; hariaren ibilbideak ezin du bere ebakiaren zabalera gurutzatu);
- Azalerarik gabeko profil bat, edo ebakiaren zabalerak onartzen duena baino estuagoa den lepo, arteka edo barne-izkina bat: zuzendu profila edo erabili hari meheagoko baldintza bat.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (ez da haria sartzeko zulorik adierazi - profil itxi baten ebaketa haria sartzeko puntu batetik hasten da; haria ezin da material solidoan zehar pasatu) - markatu **Start hole stated** eta eman X eta Y;
- Haria sartzeko zuloa ibilbidearen gainean edo haren ebakiaren zabaleraren konpentsazioaren barruan badago: eraman zuloa profiletik urrunago. Matrize batean haria hondakin-zatiaren barruan sartzen da; puntzoi batean, gordetzen den piezatik kanpo.
- "the workpiece's bottom (...) does not stand below its top (...)" (piezaren behealdea ez dago haren goialdearen azpitik).

Leku bat aipatzen duen mezuan klik egin daiteke, leku hori bistan enkoadratzeko. Beste mezuetarako, ikus [Arazoak konpontzea](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Sartze bidezko elektrohigadura

Murgiltze-elektrohigadurako makina batek (sinker edo die-sink EDM) barrunbe bat elektrohigatzen du, forma emandako elektrodo bat Z ardatzean behera piezan sartuz; elektrodoaren aurpegia piezan kopiatzen da, txinparta-tartea handiago. CamCraft-ek bi murgiltze-eragiketa mota dakartza: **Sinker Burn**, sakoneraraino egiten den murgiltze bat (hondoan aukerako orbita batekin), eta **Sinker Side Burn**, murgiltze bera eta ondoren horma bat kanporantz eramaten duen alboko mugimendu bakar bat.

**Murgiltze-elektrohigadurako makina bat.** Bi motek `sinker_edm` mota deklaratzen duen makina-fitxategia duen lotura behar dute, eta fitxategi horrek Z ardatz bat adierazi behar du ("Z axis: required for a sinker EDM machine"). Ez da murgiltze-makinaren fitxategirik banatzen. Zintako **Sinker EDM** taldea horrelako makina bat muntatuta dagoenean bakarrik agertzen da. Beste edozein makinatan eragiketa errefusatu egiten da ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), eta murgiltze-elektrohigadurako makina batek ez du fresaketa, torneaketa, plasma edo hari bidezko lanik onartzen.

**Elektrodoa liburutegiko erreminta bat da.** Haria ez bezala, elektrodoa erreminta-liburutegiko **Sinker electrode** motako erreminta bat da. Haren aurpegia ertz biziko bloke angeluzuzen bat edo Z-n zehar estruitutako ingerada itxi bat izan daiteke. `electrode_from_faces` MCP komandoak elektrodo bat eratortzen du barrunbeko aurpegietatik, besteak beste hutsune biribilduetatik, L formetatik eta laukizuzen biratuetatik. Erabili `list_features` hondo horizontala eta horma lau bertikal guztiak identifikatzeko. Eman hautapen horiek, `undersize` bat edo makinaren `condition` baten id-a (ez biak), erreminta-etxearen `stub` eta `pickup` konpentsazioa. Aukerako `orbit` erradio batek elektrodoaren ingerada ere txikitzen du. Elektrohigaduraren egiaztapenak baldintzaren txinparta-tartea aplikatzen dio eratorritako aurpegiari. Erremintaren orrian:

| Erremintaren eremua | Esanahia |
|---|---|
| Elektrodoaren X neurria | elektrohigatzen duen aurpegiaren neurria X-n zehar |
| Elektrodoaren Y neurria | elektrohigatzen duen aurpegiaren neurria Y-n zehar |
| Ebaketa-zatiaren luzera | elektrodoaren luzera erreminta-etxetik behera: erreminta-etxea lurperatu gabe elektrohigatu dezakeen sakonerarik handiena |
| Kirtenaren luzera | hartze-konpentsazioa, elektrodoaren goiko aurpegitik kontrolak hura neurtzeko erabiltzen duen hartze-punturaino |

Gorputz-elektrodo batean, X eta Y ingeradaren hedadurak dira. Proiektuak eta erreminta-liburutegiak ingerada hori gordetzen dute; bat datorren ingeradarik gabe neurri bat aldatzea errefusatu egiten da. Erremintaren aurrebistak angeluzuzena izaten jarraitzen du, beraz ez du gorputzaren benetako sekzioa erakusten.

Elektrodo batek ez du ardatz nagusirik biratzen; beraz, haren rpm balioa 0 da eta ez du izkinako erradiorik. Erreminta errefusatu egiten da bestelakorik adierazten duenean:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (murgiltze-elektrodo batek ez du ardatz nagusirik biratzen - haren rpm balioak zero izan behar du);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (murgiltze-elektrodo batek bere Y neurria zabaleran adierazten du; diametroa X neurria da);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (murgiltze-elektrodo baten aurpegiak ertz biziak ditu - izkinako erradiorik ez da modelatzen).

Murgiltze-eragiketa batek murgiltze-elektrodo bat bakarrik muntatzen du, eta beste eragiketa motek ez dute halakorik muntatzen: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (erremintetan ez dago murgiltze-elektrodorik; eragiketak halako batekin egiten du ebaketa; gehitu erreminta-liburutegira), edo "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (erreminta beste mota batekoa da; eragiketak murgiltze-elektrodo batekin egiten du ebaketa).

**Baldintzak.** Makina-fitxategiak bere baldintzak `edm.conditions` atalean zerrendatzen ditu, hari bidezko elektrohigadurako makina batean bezala. Murgiltze-baldintza batek `gap` bat adierazten du (txinparta-tartea alde bakoitzeko, 0 baino handiagoa eta gehienez 0.5 mm) eta `undersize` bat adieraz dezake (nahi duen elektrodoaren azpineurria alde bakoitzeko, gehienez 1 mm, tartea baino txikiagoa ez dena); inoiz ez du `wire_diameter` bat adierazten ("wire_diameter is a wire field; this is a sinker EDM machine"). Elektrohigadurak tartea bakarrik irakurtzen du: elektrodoaren punta elektrohigaduraren hondotik distantzia horretara gelditzen da.

**Orbitak.** Sinker Burn batek hondoan orbita egin dezake. Makina-fitxategiak bere kontrolak zein eredu eskaintzen dituen adierazten du `edm.orbits` atalean (bakoitza `kind` bat da - `circular`, `vector` edo `planetary` - eta kontrolak hari ematen dion `word` propioa), bai eta onartzen duen orbita-erradiorik handiena ere, `edm.max_orbit_radius`. Bat ere ez da aurresuposatzen: orbitarik zerrendatzen ez duen makina batek ez du bat ere onartzen, eta gehienekorik adierazten ez duenak ere ez.

**Postprozesatzea.** "Sinker EDM (ISO)" postprozesatzailea murgiltze-elektrohigadurako makinetarako da, eta horretarako balio duen bakarra da: beste edozein postprozesatzaile "... does not serve ..., a sinker EDM machine" mezuarekin gelditzen da. Mugimendu-hitzak berak idazten ditu, eta EDM kode guztiak makina-fitxategiaren `edm.codes` ataletik hartzen ditu: unitate-hitza (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, aukeran `{f}`) eta `end`. Makinak adierazten ez duen kode batek postprozesatzailea gelditzen du, eta mezuak kode horren izena ematen du. Sinker Burn zuzen bat eta, Sinker Side Burn baterako, ardatzekin lerrokatutako alboko aitzinapenak idazten ditu. Alboko aitzinapen batek Z konstantea eta aitzinapen-abiadura positiboa mantendu behar ditu. Makinak `edm.codes.side` eman behar du, `{x}`, `{y}`, `{z}` eta `{f}` dituela. Programaren bereizmena baino txikiagoa den alboko mugimendu bat errefusatu egiten da. Makinaren `edm.conditions` atalak zerrendatzen ez duen baldintza bat eta orbita bat errefusatu egiten dira, eta mezuak haien izena adierazten du. Ez da benetako EDM kontrol batean probatu.

**Egiaztapena.** Programaren epaiak pieza gordinaren ebaketa egiten du elektrodoaren aurpegiarekin, txinparta-tartearen neurrian handituta, mugimendu bakoitzean. Gorputz-elektrodo batek bere benetako ingerada erabiltzen du; elektrodo angeluzuzen batek, bere kutxa. Pieza gordinaren bistak oraindik ez du murgiltze-elektrodorik marrazten, eta hala adierazten du: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (pieza gordinaren bistak oraindik ez du murgiltze-elektrodoaren atomorik - programaren epaiak ebaluatzen du elektrohigadura).

## Sinker Burn

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Barrunbe batean murgiltzen eta atzeratzen den elektrodo baten alboko bista.](../../../operation-paths.svg#SinkerBurn)

**Zertarako:** elektrodoaren aurpegiaren forma duen barrunbe bat elektrohigatzeko, zuzenean Z-n behera. Elektrodoa mugimendu azkarrean joaten da elektrohigadura-puntuaren gaineko hurbiltze-planora, aitzinapenean jaisten da elektrohigadura-sakoneraraino (punta elektrohigaduraren hondotik txinparta-tarte batera duela), aukeran han orbita egiten du barrunbea alboetara zabaltzeko, eta mugimendu azkarrean igotzen da berriro. Aukeratu fresa batek iritsi ezin duen barrunbe itsu, nerbio edo xehetasun baterako; eragiketa bat puntu batean egindako murgiltze bat da.

**Hautapenak:** elektrohigadura-puntua X eta Y gisa idazten da; elektrodoaren aurpegiaren zentroa da. Orbita batek, gainera, aukerako **Orbit start stated** eta **Orbit exit stated** errenkadak ditu, X eta Y koordenatuak idazteko. Sinker Side Burn batek **Side move start stated** eta **Side move exit stated** errenkadak ditu. Puntu idatziak dira, ez leihoan hautatutakoak. Orbitarik gabeko murgiltze zuzen batek ez du hasiera- edo irteera-punturik onartzen.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Elektrohigadura X-n / Elektrohigadura Y-n | 0 / 0 |
| Geometria | EDM baldintza | (hutsik) - idatzi makinaren baldintzaren id-a |
| Altuerak | Hurbiltze-planoa | zirriborroaren lasaiera-planoa |
| Altuerak | Piezaren goialdea | ereduaren goialdea |
| Altuerak | Barrunbearen hondoaren erreferentzia-planoa | ereduaren behealdea |
| Iraganaldiak | Sakoneraren erreferentzia | Piezaren goialdea (sakonera beherantz); edo Barrunbearen hondoa (tartea gorantz); edo Elektrodoaren punta (hurbiltzetik beherantz) |
| Iraganaldiak | Sakonera | 5 mm |
| Iraganaldiak | Orbitatu | Bat ere ez (murgiltze soila); edo Zirkularra, Bektoriala, Planetarioa |
| Iraganaldiak | Orbitaren erradioa | 0.1 mm eredu bat lehen aldiz hautatzean |
| Iraganaldiak | Bektoreak (Bektoriala aukeran soilik) | 4, 1etik 72ra |
| Iraganaldiak | Birak (Planetarioa aukeran soilik) | 1, 1etik 20ra |
| Aitzinapenak | Serbo-aitzinapena | 50 mm/min |

Ez dago Lead in / Lead out fitxarik: elektrodoa zuzenean behera sartzen da.

**Sakonera.** Sakonera zuk aukeratutako erreferentziatik irakurtzen da: piezaren goialdetik beherantz, barrunbearen hondoaren datumetik gorantz (haren gainean utzitako tartea; 0 balioak zehazki datum horretaraino elektrohigatzen du), edo hurbiltze-planotik beherantz. Edozein aukeratuta ere, elektrohigaduraren hondoak ezin du gainditu barrunbearen hondoaren datuma, ez ereduaren punturik baxuena, eta piezaren goialdearen azpitik egon behar du.

**Orbita.** Orbita zirkularrak bira bakarra egiten du elektrohigaduraren hondoan, orbitaren erradioko zirkulu batean; orbita bektoriala tarte berdinez banatutako norabideetan zehar, adierazitako kopuruan, joan eta itzuli egiten da; orbita planetarioa kanporantz doa espiralean, adierazitako bira kopuruan, eta gero zirkulua egiten du. Bakoitza zentrora itzultzen da atzeratu aurretik. Ereduak makinak zerrendatutako bat izan behar du, eta erradioak haren gehienekoaren barruan egon behar du.

Sortutako ibilbidearen oharrek sakonera eta erreferentzia, elektrohigaduraren hondoa eta puntaren Z, txinparta-tartea eta barrunbearen hondoaren datuma, eta orbitaren eredua, erradioa eta mugimendu kopurua ematen dituzte.

**Arbastaketarako eta akaberarako neurriak.** **Electrode pass** aukerak Elektrodo bakarra, Arbastaketa (azpineurrikoa) edo Akabera (neurrira) hautatzen du. Arbastaketa eta Akabera aukerek **Finished cavity X/Y** ere adierazten dute. Baldintzaren azpineurriak ematen dio neurria elektrodoari. Neurriaren egiaztapenak txinparta-tartearen eta XY orbitaren erradioaren batura bi aldiz hartzen du kontuan. Arbastaketa batek amaitutako barrunbearen barruan gelditu behar du; akabera batek haren neurrira iritsi behar du. Puntak hondotik uzten duen tartea azpineurria ken orbitaren erradioa da. Akaberako orbita bektorial batek lauz zatigarria den norabide kopurua behar du lau hormetara iristeko. Gehiegi elektrohigatzen duen edo akabera motz uzten duen orbita bat errefusatu egiten da.

**Geruzak eta higadura.** **Layer step** aukerak murgiltzea geruzatan bana dezake. **Measured wear** eta **Measured over** aukerek elektrohigatutako sakonera jakin batean galdutako luzera adierazten dute. Bi balioak batera eman behar dira. Neurtutako higadurak lehentasuna du baldintzaren tasaren aurretik; bietako bat ere ez badago, elektrohigadura konpentsaziorik gabe egiten da. Ibilbidearen oharrek tasa, geruza-urratsa, agindutako punta sakonena eta elektrodoaren gainerako luzera adierazten dituzte. Konpentsazioak ere hondoaren eta elektrodo-luzeraren egiaztapenak bete behar ditu.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Elektrodo baten alboko bista: murgiltzen da, horma baterantz mugitzen da eta itzultzen da.](../../../operation-paths.svg#SinkerSideBurn)

**Zertarako:** elektrohigatutako barrunbe baten horma bat kanporantz pixka bat mugitzeko, murgiltzearen ondoren. Elektrodoa Sinker Burn batean bezala murgiltzen da; gero, ardatz batean zehar albora mugitzen da aitzinapen-abiaduran, zuk adierazitako neurrian, erdigunera itzultzen da eta mugimendu azkarrean igotzen da. Aukeratu neurriz txikiago egindako elektrodo batekin barrunbe baten alde bati akabera emateko edo hura neurrira eramateko; alde guztietan berdin handitzeko, egin horren ordez Sinker Burn bat orbitarekin.

Geometry, Heights eta Feeds (aitzinapenak) fitxak, eta Passes (iraganaldiak) fitxako **Depth from** eta **Depth**, Sinker Burn eragiketarenak dira, balio lehenetsi berekin. Orbitaren ordez, Passes fitxak hau du:

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Iraganaldiak | Elektrohigatzeko horma | +X horma; edo -X horma, +Y horma, -Y horma |
| Iraganaldiak | Hormaren desplazamendua | 0.1 mm |
| Iraganaldiak | Elektrodoaren azpineurria | 0.2 mm (alde bakoitzeko) |

**Onartutako tartea.** Elektrodoa amaitutako barrunbea baino txikiagoa da, alde bakoitzean bere azpineurriaren adina; txinparta-tarteak horren zati bat hartzen du dagoeneko. Beraz, horma gehienez ere azpineurria ken baldintzaren tartea mugi daiteke. Mugimendu handiago batek piezan elektrohigadura egingo luke; errefusatu egiten da, mezuan izendatuta, eta ez da inoiz zure ordez laburtzen. Hasierako zenbakiak editatzeko zirriborro bat dira, ez zure makinarako balioak.

Sortutako ibilbidearen oharrek mugimendua eta haren horma, elektrohigaduraren Z eta puntaren Z, azpineurria, txinparta-tartea eta geratzen den onartutako tartea ematen dituzte.

Side Burn eragiketak **Layer step**, **Measured wear** eta **Measured over** ere eskaintzen ditu. Neurtutako higadura axiala baino ez da aplikatzen; baldintzaren higadura-tasak bakarrik ez du alboko elektrohigadura bat konpentsatzen. Alboko mugimendua eta itzulera konpentsatutako azken puntan egiten dira. Alboko higadurak ez du alboko mugimendua luzatzen.

## Sinker eragiketen errefusatzeak

**Apply** sakatzean edo sortzean, alboko elektrohigadura baten zenbakiei buruz (bakoitza "sinker side burn:" testuarekin hasten da):

- "a lateral amount of ... moves no wall - state a positive, finite amount";
- "an electrode undersize of ... per side is not a finite, non-negative number";
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side";
- baldintza bat izendatu ondoren, baita beherago Generate atalean zerrendatutako, baldintzari eta onartutako tarteari buruzko errefusatzeak ere.

**Generate** sakatzean, makinari eta baldintzari buruz (alboko elektrohigadurarenek "Sinker Side Burn" diote):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ...";
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" - idatzi bat Geometry fitxan;
- "machine ... states no EDM section, so no condition \"...\"" - gehitu makinaren fitxategiari `conditions` duen `edm` sekzio bat;
- "machine ... states no EDM condition \"...\"" - identifikatzailea ez dago makinaren fitxategian;
- "machine ...: EDM condition \"...\" states no gap" - gehitu tartea baldintza horri.

Orbitari buruz (Sinker Burn eragiketan bakarrik):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers";
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it";
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ...";
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius".

Sakonerari eta elektrodoari buruz (bakoitza "sinker burn:" testuarekin hasten da):

- "a depth of ... from the ... burns nothing - state a positive depth";
- "the servo feed ... must be positive" (servo-aitzinapenak positiboa izan behar du);
- "the cavity floor datum (...) stands above the work top (...)";
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." - egin elektrohigadura sakonera txikiagoan, edo jaitsi erreferentzia-planoa barrunbea benetan sakonagoa bada;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ...";
- "the burn floor Z ... does not enter the work (its top is Z ...)";
- "the approach plane Z ... must stand above the work top Z ..." (hurbiltze-planoak piezaren goialdearen gainetik egon behar du) - igo hurbiltze-planoa Heights fitxan;
- Elektrohigaduraren sakonera bezain handia den txinparta-tartea: egin elektrohigadura sakonago edo hautatu tarte txikiago bat, elektrodoa piezan sar dadin.
- Elektrodoaren luzera baino sakonagoa den elektrohigadura: erabili elektrodo luzeago bat edo egin elektrohigadura sakonera txikiagoan, erreminta-etxea piezaren gainetik gera dadin.

Alboko elektrohigaduraren onartutako tarteari buruz (bakoitza "sinker side burn:" testuarekin hasten da):

- Elektrodoaren azpineurria baino handiagoa den tartea: aukeratu tartea azpineurriaren barruan duen baldintza bat.
- Azpineurria ken tartea baino handiagoa den mugimendua: mugitu horma gutxiago edo erabili azpineurri handiagoko elektrodo bat.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (Sinker Side Burn ardatz bakarrean mugitzen da eta ez du orbitarik onartzen).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
