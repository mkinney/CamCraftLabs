+++
title = "Konfigurazioak"
description = "Lehengaia, piezaren zero-puntuak, makinak, post-prozesadoreak eta lotzeko tresneria, konfigurazio bakoitzeko."
weight = 1
aliases = ["guide/setups/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Konfigurazio batek lotura baterako lehengaia, piezaren zero-puntua (work offset), makina, post-prozesadorea, lotzeko tresneria eta erremintak biltzen ditu. **Create first setup** (Setup > Setups) aukerak dokumentuaren lehengaia eta piezaren zero-puntua konfigurazio esplizitu bihurtzen ditu. **New setup** aukerak beste bat gehitzen du. Makinarik heredatu ez duen konfigurazio huts batek Machines Library-ko **Set as default** makina erabiltzen du. Huts egin duten eta desaktibatuta dauden eragiketak ere kontatzen dira. **Issues** atalak azaltzen ditu saltatutako edo ukatutako lehenetsiak, konfigurazioa irekitako proiektuan dagoen eta makinarik ez duen bitartean.

## Konfigurazioa arakatzailean

Konfigurazio bakoitza arakatzailean agertzen da. Egin klik konfigurazioaren beraren errenkadan {{ <icon name="tree-setup" /> }} haren **Settings** orria irekitzeko: konfigurazio aktiboa den, lehengaia nondik datorren, pieza nola lerrokatuta dagoen eta post-prozesadoreak idazten duen WCS etiketa. Haren azpian konfigurazioaren errenkadak daude:

- {{ <icon name="tree-wcs" /> }} **WCS:** konfigurazioaren piezaren zero-puntua (work offset).
- {{ <icon name="tree-stock" /> }} **Stock:** konfigurazioaren lehengaia.
- {{ <icon name="tree-op-group" /> }} **Operations:** konfigurazioaren eragiketak.
- {{ <icon name="tree-machine" /> }} **Machine:** konfigurazioaren makina. Dokumentuaren makinari jarrai diezaioke edo berea izan dezake. **Load machine (.mch)** aukerak makina-fitxategi bat kargatzen du. Arakatzailean, kargatzen duzun makina- edo post-fitxategiak saioak irauten duen bitartean irauten du, eta **(this session)** marka du zerrendetan. Makina-izena dagoeneko hartuta duen eta testu desberdina duen fitxategi bat kargatzea ukatu egiten da, eta jatorrizkoa erabilgarri geratzen da. 32 MiB-tik gorako makina- edo post-fitxategi bakar bat ukatu egiten da arakatzaileak irakurri aurretik. Pieza ardatz birakari batean biratzen duen makina batean, orri honek konfigurazioaren WCS jatorria ardatz birakariaren biraketa-zentrotik neurtuta ere adierazten du, post-prozesadoreak behar baitu: ikusi [Indexatze-biraketa](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** konfigurazioak idazteko erabiltzen duen post-prozesadorea: barneratutako post bat, edo **Load post (.cps)** zure script propiorako.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** tornuzilak, bridak eta piezaren loturarako beste elementu batzuk, inportatuak edo lotzeko tresneriaren liburutegitik kokatuak. Ikusi [Piezaren lotura eta lotzeko tresneria](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** konfigurazio honetako eragiketek erabiltzen dituzten erremintak, aldaketa-hurrenkeran.

![CamCraft-en konfigurazioaren ikuspegi orokorra, arakatzailearen zuhaitza, pieza, lehengaiaren ingerada, piezaren zero-puntua eta sortutako 2D erremintaren ibilbideak erakusten dituena](../../../images/guide/setup-overview.png)

## Arakatzailearen taldeak

Modeloak **modelo-talde** iraunkorretan antola daitezke arakatzailean. Talde batek inoiz aldatzen ez den gako egonkor bat du (`ModelGroup1`, `ModelGroup2`, ...), eta izena alda diezaiokezun bistaratze-etiketa bat. Modelo bat gehienez talde bakar batekoa da, eta talde batek ez du geometriarik: inoiz ez da eragiketa baten iturburua, eta ez du aldatzen ez lehengaia, ez simulazioa, ez post-prozesadoreak sortutako irteera.

Egin eskuineko klik modelo batean eta, **Group** atalean, aukeratu **Add to group…** (**New model group…** eta lehendik dauden taldeak eskaintzen ditu), **Move to group…** edo **Remove from group**. Egin eskuineko klik talde baten errenkadan hauetarako: **Rename**, **Add models…**, **Hide group** edo **Show group**, eta **Delete group (keep models)**. Taldearen errenkadak Model Group orria irekitzen du; taldea hautatzen du, ez haren kideak. Errenkadako zabaltze-botoiak kideak erakusten edo ezkutatzen ditu. **Hide group** aukerak kideak ezkutatzen ditu bistan, modelo bakoitzaren beraren begiaren ezarpenaz gain; beraz, zuk ezkutatuta zenuen modelo batek ezkutatuta jarraitzen du taldea berriro erakusten denean. Talde bat ezabatzean haren modeloak mantendu egiten dira, eta modelo baten ezabaketa desegitean taldeko bere lekura itzultzen da.

Taldeak proiektu-fitxategian gordetzen dira, eta talderik gabeko fitxategi bat ez da aldatzen. MCP tresna hauek: `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` eta `remove_model_from_group`, arakatzaileak egiten duen gauza bera egiten dute, bakoitza desegiteko urrats bakar gisa. Taldeen transformazioak, kopiak, matrizeak eta habiaratutako taldeak ez dira bertsio honen barruan sartzen.

<a id="place-a-dxf-profile"></a>

## Kokatu DXF profil bat

DXF marrazki bat konfigurazio bakar baten lehengaiaren gaineko profil bat da, ez modelo solido bat. Sortu lehengaia lehenik. **Stock** orrian, ireki **DXF profiles** eta aukeratu **Add DXF profile…**. Mahaigaineko aplikazioan `.dxf` fitxategi bat leihora arrastatu eta jaregin ere egin dezakezu, konfigurazio aktiboaren lehengaira inportatzeko. Lehengairik gabe jaregitea ukatu egiten da: "make a stock first (Setup > Stock)" (lehenik sortu lehengaia). Arakatzailean fitxategiak jaregitea ukatu egiten da; erabili mahaigaineko aplikazioa lan-fluxu honetarako.

Automatizazio-komando hauek, `import_dxf` (MCP) eta `cam.importDxf(path, { setup, units, join_tol, name })` (script), lehengaiaren goialdean kokatzen dute, lehengaiaren jatorrian. Kaxa eta zilindro formako lehengaietan, jatorri hori XY zentroa da. Lekuz aldatutako edo tamaina aldatutako lehengaiak bere profila berekin eramaten du.

Profil-errenkada bakoitzak **Profile X**, **Profile Y** eta **Profile angle (deg)** ditu. Aukeratu **Place profile** kokapena aplikatzeko, **Hide profile** edo **Show profile** ikusgaitasuna aldatzeko, edo **Delete profile** profila kentzeko. Adibidez, X 10 mm, Y 5 mm eta 90 angeluak marrazkia lehengaiaren aurpegian zeharka 10 mm-ra eta luzetara 5 mm-ra kokatzen dute, laurden-bira biratuta. Automatizazioko baliokidea `move_dxf_profile` da. Profila aurpegi horretan geratzen da; ez du Z mugimendu independenterik. Inportatzea, kokatzea eta ezabatzea desegin daitezke; ezkutatzea bistaren egoera da.

Unitaterik gabeko marrazki bat **DXF units** atalean zain geratzen da, eta bere zabalera eta altuera erakusten ditu bi irakurketen arabera. Aukeratu **Millimeters** edo **Inches**, marrazkia zein unitatetan egin nahi izan den kontuan hartuta. **Cancel** aukerak ez du ezer kokatzen; CamCraft-ek ez ditu inoiz unitateak asmatzen. Automatizazioak inportazioa ukatzen du unitateak adierazi arte. Irakurri inportazioaren laburpena, saltatutako DXF elementuak ikusteko.

Marrazkiaren bi akatsek jada ez dute ingerada osoa galtzea eragiten. Polilerro baten errepikatutako erpina (zero luzerako segmentua) saltatu egiten da, eta inportazio-laburpenean "zero-length polyline segment" (zero luzerako polilerro-segmentua) gisa zenbatzen da; lehen, marrazkia errefusatzea eragiten zuen. Muturrak elkartze-perdoiaren barruan dituen lerro edo arku bat banaka errefusatzen da, mezuan izenez aipatuta, eta haren aldameneko elementuak beren muturrak perdoiaren barruan dauden lekuetan baino ez dira elkartzen; beraz, ingerada itxi baten gainerakoak bere begizta mantentzen du, eta tarte zabalagoa irekita geratzen da.

**Editatu profil baten kateak.** Stock orriko DXF edo SVG profil-errenkada bakoitzak bi ekintza ditu, MCP tresnen komando desegingarri berberak. Markatu kateak, idatzi helburuko geruza bat eta aukeratu **Move chains to layer**: geruza-izen berri batek geruza sortzen du. **Split into parts** aukerak profila pieza bakoitzeko profil banatan bihurtzen du. Errefusa bat ("DXF profile chains not moved: ..." (DXF profilaren kateak ez dira mugitu) edo "DXF profile not split: ..." (DXF profila ez da zatitu)) orrian agertzen da eta ez du ezer aldatzen: adibidez, geruza-izen huts bat, katerik markatu ez izana edo pieza bakarreko profil bat.

DXF inportazioak blokeak hedatu egiten ditu. INSERT bakoitzak bere blokearen lerroak, arkuak, zirkuluak, splineak eta elipseak kokatzen ditu. Kokatzeak blokea mugitu, biratu, eskalatu eta ispilatu dezake, eta errenkadatan eta zutabetan errepikatu dezake. Habiaratutako blokeak 8 mailaraino irakurtzen dira. Eskala desberdinak, eta splineak eta elipseak kokatutako tamaina bakoitzean, 1 µm-ren barruko arku ukitzaile bihurtzen dira. Bere burua daukan bloke bat, falta den bloke bat eta kopia gehiegi errefusatu egiten dira, mezuan izenez aipatuta. MPOLYGON bat edo 3D gainazal-erregistro bat geometriarik gabeko sekzio batean ezkutatzen duen fitxategi hondatu bat errefusatu egiten da; ez da erregistro hori gabe irakurtzen.

**Onartutako eragiketak:** 2D Contour, 2D Chamfer, Trace eta Engrave (grabatu) eragiketak profil oso batetik edo hautatutako kate edo geruzetatik sor daitezke. Chamfer (alaka) eragiketak kate itxiak behar ditu. 2D Pocket, 2D Adaptive eta 2D Offset eragiketek hautatutako kate edo geruza itxiak behar dituzte, eta ez dute profil oso bat iturburu gisa onartzen. Slot (arteka) eta Trochoidal slot eragiketek hautatutako kate bakarra behar dute; Wire Contour eragiketak hautatutako kate itxi bakarra behar du. Mota bakoitzak bere erreminta-, lehengai- eta geometria-egiaztapenak mantentzen ditu. Beste motek profiletik sortzea errefusatzen dute, mezuan izenez aipatuta. Ikus [DXF profilak](@/guide/operations/operations-2d.md#dxf-profiles) fresaketaren gainerako mugak ezagutzeko. 3D eragiketa batek modelo solido bat behar du. Modeloaren goiko eta beheko altuerek ez dute baliorik profil batentzat; erabili lehengaiaren erreferentziak edo erreferentzia finkoak.

**Fitxategi-formatuaren aldaketa bateraezina:** profilek proiektu-formatuaren 71 bertsioa edo berriagoa behar dute. 70 bertsioa edo zaharragoa soilik irakurtzen duen konpilazio batek fitxategi berriagoa errefusatu egiten du, konfigurazioa bere profilik gabe ireki beharrean. Gorde kopia zaharrago bat konpilazio zaharrago batera itzuli behar duzunerako.

## Idatzitako testua ingerada-forma gisa

Ingerada-testuak letra-forma itxiak sortzen ditu **TrueType** letra-tipo batean. Testua grabatzeko erabiltzen diren lerro bakarreko trazuen desberdina da. Letra baten barruko begizta, O letraren zuloa adibidez, zulo izaten jarraitzen du. Formak proiektuan gordetzen dira, konfigurazioaren lehengaiaren goiko aldean dagoen profil gisa; ez da letra-tipoa behar profil hori berriro irekitzeko.

Oraindik ez dago mahaigaineko aplikazioan ingerada-letra-tipoen elkarrizketa-koadrorik edo letra-tipo hautatzailerik. Sortu lehenik lehengaia, eta gero erabili aplikaziora konektatutako [MCP agente bat](@/guide/automate/mcp.md) `insert_outline_text` deitzeko. Adibidez, beheko tresna-argumentuek oinarri-lerroaren ezkerreko muturra lehengaiaren goiko aldean kokatzen dute, haren jatorritik 10 mm zeharka eta 5 mm luzeran. Ordeztu letra-tipoaren bide-izena CamCraft exekutatzen ari den ordenagailuko fitxategi batekin:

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

`height` letra-tipoaren letra larrien altuera da, mm-tan, 0.5 eta 1000 artean. `angle` parametroak oinarri-lerroa erlojuaren orratzen aurkako noranzkoan biratzen du, gradutan, goitik begiratuta. `letter_spacing` parametroak letren artean tarte bat gehitzen du, mm-tan. Erabili `.ttf` fitxategi bat edo TrueType ingeradak dituen `.otf` fitxategi bat. CFF ingeradak, letra-tipo bildumak, falta diren karaktereak, elkar gurutzatzen edo ukitzen duten ingeradak eta testu hutsa errefusatu egiten dira, mezuan izenez aipatuta. Konfigurazioak lehengaia izan behar du.

Emaitza Stock orriko gainerako **DXF profiles** elementuekin batera agertzen da. Erabili **Profile X**, **Profile Y**, **Profile angle (deg)** eta **Place profile** hura mugitzeko, goian azaldu bezala. Txertatzea desegiteko urrats bakarra da. Proiektua gordetzean forma itxiak mantentzen dira. Goian onartutako profil-eragiketak eta haien mugak ingerada-testuari ere aplikatzen zaizkio, 2D Chamfer (alaka) eragiketaren lagindutako eskualdeen gainjartze-araua barne. Adibidez, 2D Contour eragiketa letra baten ingeradari jarraitu dakioke, edo 2D Chamfer eragiketak haren ertz itxia alakatu dezake; bietako batek ere ez du ingerada pieza solidotzat hartzen, ez eta gorde beharreko pieza batean ebaketa egiteko baimenik ematen ere. 2D Pocket, Adaptive edo Offset batek letren hautatutako kate itxiak husten ditu. Letra baten barruko begizta (adibidez "O" letran) uhartea da bera ere hautatzen denean bakarrik.

## Grabatzeko idatzitako testua

Idatzi testua Engrave (grabatu) eragiketaren orrian: ikus [Engrave: Idatzitako testua](../../operations/operations-2d/#typed-text). **Stock** orrian, profilen taldean, **Add text…** aukerak formulario bera irekitzen du. **Insert text** aukerak profil desegingarri bat sortzen du; aukeratu hura Engrave eragiketa baten **Source** gisa. Kontrol-elementu hori desgaituta dago konfigurazioak lehengairik ez duen bitartean, eta errefusatutako testua formularioan geratzen da, zuzen dezazun. Beste proiektu bat irekitzean edo hastean, testuaren zirriborroa garbitu egiten da.

## Estekatutako modeloak

Mahaigaineko aplikazioan modelo bat fitxategi batetik inportatzean, iturburu-fitxategi horretarako esteka bat erregistratzen da. Fitxategi hori aldatzen denean, CamCraft-ek berriro inportatzen du ohiko inportazio-komandoaren bidez. Horrek modeloaren identitatea mantentzen du, eta haren mendeko erremintaren ibilbideak zaharkituta uzten ditu. Iturburua aldatu ondoren, sortu berriro eta egiaztatu lana. Lehenespenez, ez da ezer automatikoki sortzen, ez eta postprozesatzen ere. Inportazioa desegiteko urrats bakarra da. Desegiteak modelo zaharra mantentzen du fitxategia berriro aldatu arte. Fitxategia falta bada edo irakurri ezin bada, modeloa mantendu egiten da, eta arazoaren berri egoera-barran ematen da.

Erremintaren ibilbideek klikik egin gabe jarraitu dezaten, aktibatu **Regenerate toolpaths when a linked model changes** aukera, **Settings** ataleko **Tools and import** orrian. Lehenespenez desaktibatuta dago. Aktibatuta dagoenean, CamCraft-ek itxaron egiten du fitxategia segundo batez edo aldatu gabe egon arte, berriro inportatzen du, eta gero aldaketak Stale egoeran utzi dituen eragiketak birsortzen ditu, **Regenerate all stale** aukerak egiten duen bezala. Aldaketaren aurretik Stale zegoen eragiketa bat zure esku uzten da. Birsortu ezin den eragiketa batek bere erremintaren ibilbide zaharra mantentzen du, Stale egoeran jarraitzen du, eta egoera-barran izenez aipatzen da. Ez da ezer postprozesatzen ez gordetzen. Birsortzea desegiteko urrats bereizia da, inportazioaren ondorengoa. Fitxategia birsortze bat abian den bitartean aldatzen bada, CamCraft-ek amaitzen uzten dio, eta gero fitxategia inportatu eta berriro birsortzen du.

SolidCraft `.sc` fitxategi batetik datorren modelo batek bere hautapenak mantentzen ditu berrinportazio horretan, ahal den guztietan. Aurpegi- edo adabaki-hautapen batek SolidCraft izen bereko aurpegiari jarraitzen dio, eta ertz-kate baten hautapenak alde bakoitzean izen bereko aurpegien artean doan kateari jarraitzen dio. Hautapen batek izenek zalantzarik uzten ez dutenean bakarrik jarraitzen du. Jarraitu ezin duen hautapena zegoen bezala geratzen da, berrinportazioaren txostenak izenez aipatzen du (ertz bat, adibidez, `edge 'F2:bottom | F2:side:a'` gisa), eragiketa berrikusi beharrekotzat agertzen da, eta sortzeak galdutako hautapena errefusatzen du oraindik, mezuan izenez aipatuta.

**Save As** erabiliz beste karpeta batean gordetzean, esteka erlatibo bakoitzak fitxategi berera zuzenduta jarraitzen du. Gorde aurretik, CamCraft-ek esteka erlatibo bakoitza berriro idazten du karpeta berriarekiko (`parts/x.stl`, `old/` karpetatik `new/` karpetara gordeta, `../old/parts/x.stl` bihurtzen da), desegiteko urrats bakar gisa, eta urrats hori historian sartzen da gordetzea ondo ateratzen denean bakarrik. Gordetzeak huts egiten badu, estekak lehengoratu egiten dira. Esteka absolutuak eta karpeta berean gordetzea ez dira aldatzen, ezta inoiz gorde ez den proiektu baten lehen gordetzea ere. Erlatibo gisa idatzi ezin den esteka bat (beste unitate bateko fitxategi bat, edo irakurri ezin den karpeta bat) bide-izen absolutu bihurtzen da. Leihoak, `cam.save` scriptak eta MCP `save_project` tresnak, denek egiten dute hori, eta egoera-barrak zenbat esteka berriro idatzi dituen adierazten du.

Eguneraketak gelditzeko, egin klik eskuineko botoiarekin arakatzaileko modeloan eta aukeratu **Unlink from** eta ondoren fitxategi-izena duen aukera. Desegiteak esteka lehengoratzen du. MCP `set_model_link` tresnak beste bide-izen batera estekatu edo esteka garbitu dezake. Lekuz aldatutako iturburu-fitxategi batek esteka berri bat behar du; leihoan oraindik ez dago Link to file kontrolik. Ikus [fitxategi bat komando-lerrotik irekitzea](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Piezaren zero-puntua (work offset)

Konfigurazio bakoitzak {{ <icon name="tree-wcs" /> }} laneko koordenatu-sistema bat du. G54 eta G59 artekoa postprozesadoreak harentzat idazten duen etiketa baino ez da. Piezaren zero-puntutik neurtzen diren altuerek konfigurazioaren zero-puntua irakurtzen dute.

WCS orrian, **Pick markers in viewport** aukerak kutxaren markatzaileak, piezaren izkinak eta ertz biribilen zentroak onartzen ditu. Puntuak gainjartzen direnean, kutxaren markatzaileak du lehentasuna. Piezaren izkina batean klik eginez gero, jatorria han kokatzen da; ertz biribil batek bere zentroa ematen du.

Fresaketa-konfigurazio batean, WCS orriak desgaitu egiten ditu **Tilt about X (roll)**, **Tilt about Y (pitch)** eta **Turn X+**, **Turn X-**, **Turn Y+** eta **Turn Y-** botoiak, fresaketak makinaren Z ardatzean zehar egiten baitu ebaketa, eta sortzeak errefusatu egiten baitu Z ardatzetik kanpora inklinazioa duen piezaren zero-puntu bat. Argibide batek Setup orriko **Part alignment** aukerara bideratzen du, zeinak pieza biratzen baitu horren ordez. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** eta **Level** erabilgarri daude beti. Orriaren oinean, **Close** botoiaren ondoan dagoen **Set origin** botoiak idatzitako jatorria aplikatzen du. Tornu batean, inklinazio-eremuak eta sei biratze-botoiak erabilgarri daude. Lehendik dagoen fresaketako piezaren zero-puntu bat jada inklinatuta badago, orriak ohartarazten du sortzeak errefusatu egingo duela: egin klik **Level** botoian, eta gero biratu pieza Part alignment erabiliz.

Konfigurazioaren lerrokatze-kontrolek pieza bat lerroka dezakete aurpegiak, ardatzak, hiru puntu edo zilindro-pareta bat erabiliz. Zilindro baterako, aukeratu **Pick wall**, hautatu haren pareta kurbatua, aukeratu helburu-ardatza eta, nahi izanez gero, angelua edo iraultzea, eta ondoren aukeratu **Apply cylinder**. **Place origin** aukerak lehengaiaren kutxa, ereduaren kutxa edo hautatutako erpin bat erabil dezake, WCS biraketa mantenduz. Aldaketa horiek desegin daitezke. MCPk zilindroaren eta jatorriaren komando berberak eskaintzen ditu.

Piezaren zero-puntuaren ardatz bat iraulita dagoenean, WCS orriak iraulketa horri dagokion post-prozesadorearen ukoa erakusten du, post-prozesadoreak ukatzen badu. Post-prozesadoreak iraulketa onartzen duenean soilik esaten du orriak programa ispiluan dagoela. Iraulitako ardatzik ez badago, orriak ez du iraulketari buruzko oharrik erakusten.

Face (aurpegiketa), Contour, Pocket eta 2D Adaptive eragiketek hautatutako elementuak sor ditzakete lerrokatutako fresaketa-konfigurazio batean. **3D Pocket**, **3D Adaptive** eta **3D Finish** eragiketek ere funtzionatzen dute bertan, eremu-kontrolak eta konfigurazioaren erreferentzia-sisteman hautatutako mugak barne. 2D motetako eremu-kontrol gehigarriek, hautapenekin konbinatutako inklinazioak eta egiaztatu gabeko eragiketa-motek oraindik ere ukoak jasotzen dituzte, eta mezuak izendatzen ditu. Mantendu hautapen bakoitza dagokion konfigurazioarekin; lerrokatzea aldatzen bada, eragindako ibilbideak zaharkituta geratzen dira.

<a id="carrying-stock-to-the-next-setup"></a>

## Lehengaia hurrengo konfiguraziora eramatea

**New setup** erabiliz eta **Carry stock and WCS over** markatuta, konfigurazio berria konfigurazio aktiboaren lehengaiaren eta piezaren zero-puntuaren kokapenaren kopia batetik abiatzen da; kokatu berriro kopia, pieza berriro nola lotzen den deskribatzeko.

Kopia behin bakarrik egiten da. Geroago lehen konfigurazioaren lehengaia handitzen bada eta konfigurazio berriak oraindik bere kopia propioa, editatu gabea, erabiltzen badu, post-prozesatzea blokeatuta geratzen da: mezuak bi konfigurazioak izendatzen ditu, eta lehengai handiagoa kopiatik zenbat haratago irteten den adierazten du. Ezarri berriro konfigurazio berriaren lehengaia, edo utzi aurreko konfigurazioak uzten duena har dezan. Kopia baten kopia jatorrizko lehen lehengaiarekin alderatzen da. Zuk zeuk ezarritako lehengaia ez da alderatzen.

Lehenengoaren ondorengo edozein konfiguraziotan, Settings orrian, lehengaiaren iturburua aurreko konfigurazioak uzten duena izan daiteke. Orduan, konfigurazio horren egiaztapenak, aurreko erremintak utzitako materialaren mekanizazioak eta lotura-tresneriaren egiaztapenek aurreko konfigurazioak utzitako materiala ikusten dute, ez lehengai gordina. CamCraft-ek aukera hori ukatu eta izenez aipatzen du, lehengaiaren eramatea egiaztatu ezin duenean, adibidez makina desberdinetako konfigurazioen artean.

Alboz jarritako konfigurazio batek aurreko lehengaia X, Y edo Z inguruko edozein biratan zehar eraman dezake, ez soilik laurden-bira batean (90 gradu): 30 graduko trunnion-inklinazio bat eta bira zeihar bat ere eramaten dira. Honako hauek oraindik ere ukatu egiten dira, eta mezuak izendatzen ditu: makina desberdinetako konfigurazioen arteko eramatea, pieza ispiluan jartzen duen bira, fresatzeko makina ez den makina bateko eramatea, eta eremu-motorrak (field engine) daukan lehengaiaren bira inklinatua. Alboko eramatean, zutabe-simulazioak bilgarri kontserbadore bat mantentzen du: material gehigarria gorde dezake, baina inoiz ez du materialik kentzen konfigurazioa biratu delako soilik. Irakurri eramateari buruzko oharra egiaztapen-txostenean.

Ebaketen historia handiegia denean zehatz irakurtzeko (zutabeen eta ebaketen arteko biderkadurak hamar milioi gainditzen ditu), adibidez eredu osoaren arbastaketa baten ondoren, alboz jarritako konfigurazioa zutabe-bilgarri gisa eramaten da, eta ez da ukatzen. Bilgarria inoiz ez da gorputza baino txikiagoa, eta biratutako aurpegi batean gehienez gelaxka bat handiagoa da; biraren ondorengo ebaketak zutabeetan jasotzen dira. Hurrengo konfigurazioa ez da jada bloke gordinaren arabera epaitzen; beraz, haren erreminta-etxearen eta kirtenaren egiaztapenek ez dute mekanizatu gabeko lehengaia pieza gisa markatzen. Irakurketa zehatzaren beste edozein ukok, hala nola geometria ez-finituak, oraindik ere ukoa eragiten du, eta mezuak izendatzen du.

Ebaketen historia gordetzen duen kutxa-formako lehengai batek mekanizatutako paretak eta barrunbeak ere mantentzen ditu alboko bira batean zehar, laurden-bira izan ala ez, eta ez zutabeen altuerak soilik. Eramateak erremintaren ekorketa-geometria gordetzen du eta material-tarte bereiziak irakurtzen ditu zutabe berrietan zehar, eta geroagoko ebaketek, lehengaiaren mozketek eta bira gehiagok mantendu egiten dituzte. Lotura-tresneriaren egiaztapenek tarte horiek erabiltzen dituzte; beraz, tresneriak akabera emandako pareta bat uki dezake edo barrunbe batean egon daiteke talka faltsurik gabe. Piezan zehar geroago egiten den ebaketa bat oraindik ere antzematen da.

Epaiak biraren aurretik egindako nahi gabeko ebaketa (gouge) gordetzen du, bilgarri horrek bista berrian ezkutatzen badu ere. Nahi gabeko ebaketak gorde aurretik, uzten den konfigurazioak deklaratutako alakak, bizarrak kendu izana eta markak kontuan hartzen ditu, baita hurrengo konfigurazioa bloke berri batetik abiatzen denean ere. Deklaratutako akabera baino sakonagoa den ebaketa batek nahi gabeko ebaketa izaten jarraitzen du; geroagoko konfigurazio batek ezin du ezabatu.

## Lehengai gordina soilik

Eredu batetik sortutako lehengaia galdatutako pieza bat edo totxo bat izan daiteke, iristen den bezala jada piezaren azpitik dagoena. Markatu **The source model is raw stock only (not judged as the part)** Stock orrian, iturburu-eredua totxo hori denean eta amaitutako piezak bere eredu propioa duenean. Orduan, post-prozesadorearen nahi gabeko ebaketen egiaztapenak ez du iturburu-eredua pieza gisa epaitzen. Iturburu-eredua mekanizatzen duen eragiketa batek berriro epaitzen du. CamCraft-ek izenez esaten du marka bat bere ereduarekin bat ez datorrenean.

Marka jarrita ere, sarrerako altueretan jada piezaren azpitik dagoen lehengaiak post-prozesatzea blokeatzen du, nahi gabeko ebaketa gisa. Lehengai hori saiorako onartzeko, onartu heredatutako gabeziak: orduan, post-prozesadoreak jasotzen duen lehengaia programak uzten duen lehengaiarekin alderatzen du, simulazio-sare berean, eta ohar gisa jakinarazten ditu sarrerako altueretan geratzen diren gelaxken kopurua, sakonera txarrena eta haren kokapena. Gabezia berri edo sakonago batek oraindik ere post-prozesatzea blokeatzen du. Onarpena MCP bidez egin daiteke: `set_raw_stock_only`, `report_inherited_deficits` aukerarekin. Saioak irauten duen bitartean soilik balio du; proiektua irekitzeak onarpena ezabatzen du eta marka mantentzen du.

Onarpenaren esparrua estua da. Aldatu gabeko gabeziak zutabe bidezko lehengai-motorreko konfigurazio zut bakar baterako soilik jakinarazten ditu. Kasu hauetan ez ditu garbitzen:

- lehengaiaren segidak (stock walk) konfigurazio bat baino gehiago hartzen du;
- planifikatutako eragiketa batek azpijanerako fresa bat erabiltzen du;
- programak soplete bat du: sopleteak zutabe bidezko lehengaiak inoiz ikusten ez duen materiala kentzen du;
- ukipen-haztagailu bat beste konfigurazio batean exekutatzen da.

Hari-programa batek ez du inoiz oharra irakurtzen. Lehengaiaren simulazioak kasu guztietan ukatzen du hari-ebaketa, eta hariaren legeak (wire laws) aipatzen ditu, hariaren legeek egiaztatzen baitute.

Ukipen-haztagailuak edo sopleteak soilik dituen programa batek ez du ezer ebakitzen; beraz, haren eragiketek ez dute lehengairik epaitzen. Lehengaiaren segidak (stock walk) programa hori epaitzen du, eta post-prozesadoreak ukatu eta izenez aipatzen du, segidak ezin duenean haren lehengaia konfigurazioen artean eraman.

Esparru horretatik kanpo, nahi gabeko ebaketen egiaztapen osoa indarrean dago.

## Konfigurazio gidatua: konfigurazio berria

**Setups** orrian (**Setup > Setups**), egin klik **Guided setup…** aukeran **Konfigurazio gidatua: konfigurazio berria** leihoa irekitzeko. Lau urratsetan zehar gidatzen zaitu (edo bi urratsetan, **Set stock and WCS now** desgaituta dagoenean), eta konfigurazio berria desegiteko urrats bakar batean sortu eta aktibatzen du:

1. **Machine**: aukeratu konfigurazio honetarako **Machine** eta **Post processor**, dokumentuaren makina edo beste konfiguraziorik aldatu gabe. **Post processor** zerrendak aukeratutako makinarentzat balio duten post-prozesadoreak ditu, eta makina-fitxategiaren post-prozesadore propioarekin hasten da (hori makinarentzat balio duen eta dokumentuarenaren desberdina den post-prozesadore integratua denean). Garbitu **Set stock and WCS now** (lehenespenez aktibatuta) Stock eta Work origin orriak saltatzeko: orduan, konfigurazioak balio lehenetsiak erabiltzen ditu, eta lehenago idatzitako blokea edo jatorria ez da aplikatzen.
2. **Stock**: markatu **Replace stock with a block** (lehen konfigurazioa) edo **Define a block** (ondorengo konfigurazioa), ardatzekin lerrokatutako bloke bat kokatzeko **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** eta **Bottom Z** erabiliz.
3. **Work origin**: markatu **Place the origin at XYZ**, **Origin X**, **Origin Y** eta **Origin Z** ezartzeko, lehengo orientazioa mantenduz (ikuspegi-leihoan hautatzeko edo orientazioa aldatzeko, erabili editore arrunta).
4. **Review**: konfigurazioaren laburpena egiaztatzen du **Finish** sakatu aurretik. Lehen konfigurazioa sortzean esleitu gabeko eragiketak badaude, markatu **I understand these changes affect unassigned operations** jarraitzeko.

Gidaren leihoak gorputzaren altuera eta egoera-eremu finkoak mantentzen ditu, **Back**, **Next**, **Finish** eta **Cancel** errenkada berean egon daitezen. Jarraitu ezin izatearen edozein arrazoi argibide arrunt gisa agertzen da, ez errore gisa, eta **Next** eta **Finish** dira botoi nagusiak. MCP tresnaren gidak post-prozesadorea ezarri gabe uzten du.

<a id="machines"></a>

## Makinak

Setup taldeko lan-eremuaren botoiak makina integratu bat muntatzen du fresaketa, torneaketa, fresaketa-torneaketa zentro, plasma bidezko ebaketa, harizko elektrohigadura, sartze bidezko elektrohigadura edo laser bidezko ebaketarako, eta zintak makina horrek exekuta ditzakeen eragiketak soilik erakusten ditu. Fresaketa-torneaketa zentroa motordun erremintak dituen tornu bat da, ez fresatzeko makina batean egindako torneaketa: ikus [Fresaketa-torneaketa zentroa](@/guide/check-and-post/machines.md#mill-turn). CamCraft-ek Tormach-en hainbat fresatzeko makinaren makina-fitxategiak ere badakartza. **Machines** leihoa Browser-eko konfigurazio baten Machine nodotik irekitzen da, eta bertan makina aukeratu eta editatzen da. Haren **Library** orriak `.mch` makina-fitxategiak arakatu, balioztatu eta editatzen ditu. Ikus [Makina motak](@/guide/check-and-post/machines.md) mota bakoitzak zer onartzen duen jakiteko.

**Machines** leihoak bi orri ditu: **This setup** eta **Library**. **This setup** orrian irekitzen da. Library orriak bilaketa-koadro bat eta iturburu-botoi hauek ditu: **All**, **Shipped**, **My machines**, **In project** eta **Favourites**. Haien azpiko taulak talde bat du makina-mota bakoitzeko: fresatzeko makina, tornua, fresaketa-torneaketa zentroa, plasma, ur-zorrotada, laserra, harizko elektrohigadura eta sartze-elektrohigadura. **My machines** botoiak zuk gehitu dituzun makina-fitxategiak zerrendatzen ditu. Zuk gehitzen duzun makina-fitxategi batek (berria, kopiatua, inportatua) izar bat jasotzen du, eta izarra ken dezakezu. **Favourites** botoiak izardun makinak zerrendatzen ditu; makinaren batek izarra duenean, orria horretan irekitzen da, bestela **All** botoian. Konfigurazioak erabiltzen duen makina zerrendan geratzen da botoi guztiekin. Bilaketa batek edo iturburu-botoi batek emaitzaren bat duen talde bakoitza irekitzen du. Xehetasun-txartelak hautatutako makinaren propietateak erakusten ditu. Orri-oineko **New...** botoiak motak zerrendatzen ditu eta mota horretako makina-fitxategi berri bat hasten du. Orri-oina ikusgai geratzen da taula edo txartela korritzen duzun bitartean.

Klik bakar batek makina bat hautatzen du ikuskatzeko, eta ez du konfigurazioa aldatzen. Orriaren goialdeko **Use for** zerrendak konfigurazio aktiboa izendatzen du, eta orri-oineko botoian **Use for <setup>** irakurtzen da, izen horrekin. Egin klik botoian, edo egin klik bikoitza taulako baliozko eta muntatu gabeko errenkada batean, hautatutako makina konfigurazio aktiboari esleitzeko, desegiteko urrats bakarrean (Ctrl+Z edo Cmd+Z sakatuta aurreko makina berreskuratzen da). Leihoak aktiboa ez den konfigurazio bat erakuts dezake. Orduan, Library orriak `<setup> is not the active setup` dio, eta botoiak eta klik bikoitzak konfigurazio aktiboaren makina idazten dute hala ere. Hautatutako makina dagoeneko muntatuta badago, botoia desgaituta dago eta `Cannot assign:` mezuak hala dio. Balidazioa gainditzen ez duen makina batek `Cannot assign - fails validation` erakusten du; haren errefusak Issues errenkadak dira.

Makina-zerrendak, erreminta-liburutegiaren leihoko erreminta-etxeen zerrendak, ebaketa-errenkaden material-zerrendek eta erreminta-gidaren jatorrizko erreminta eta erreminta-etxeen zerrendek testu-eremu bat dute irekitako zerrendaren goialdean. Idazteak sarrerak iragazten ditu (maiuskulak eta minuskulak bereizi gabe, izenaren edozein zati); gezi-teklek mugitu egiten dute, Enter teklak hautatu egiten du, eta Escape teklak zerrenda ixten du eta balio zaharra mantentzen du.

Makina-fitxategi batek hainbat datu adierazten ditu, hala nola ardatzen ibiltartea, ardatz nagusiaren biraketa-abiaduraren tartea eta hariztatze zurruna onartzen den. CamCraft-ek programa bat muntatutako makinak adierazten dituen datuekin egiaztatzen du postprozesatu aurretik. Makina-fitxategi batek ez du bermatzen benetako makina bat segurua denik abian jartzeko: egiaztatu haren zenbakiak zure makinaren eskuliburuarekin.

## Konfigurazioak makina desberdinetan

Konfigurazioak makina edo postprozesadore desberdinetan egon daitezke. Halako talde bakoitza bere makinan sortzen da, eta Post aginduak NC fitxategi bat idazten du makina eta postprozesadore bakoitzeko, bakoitza bere makinarekin egiaztatuta.

<a id="setup-sheets"></a>

## Konfigurazio-orriak

Setups orriak konfigurazio bakoitzaren erremintak zerrendatzen ditu, aldaketa-ordenan, ebaketa- eta abiadura handiko desplazamendu-luzerekin eta estimatutako denborarekin. **Export setup sheets…** aginduak testu-orri bat idazten du konfigurazio bakoitzeko. Postprozesatzeak ez ditu idazten.

Sortutako eragiketa bakoitzak bere estimatutako denbora ere erakusten du: Browser-eko bere errenkadan ("est 2:06"), bere Properties orriaren egoera-bandan, eta Tool list zerrendan bere erremintaren azpian dagoen bere lerroan, ebaketa-denbora eta abiadura handiko desplazamendu-denbora bereizita (ebaketa-denborak zikloen geldialdiak barne hartzen ditu). Zaharkitutako, huts egindako, blokeatutako edo inoiz sortu gabeko eragiketa batek ez du denborarik erakusten ("stale" edo "-"), inoiz ez 0. Tool list zerrendako erreminta-errenkada bakoitza haren eragiketen batura da, gehi 20 s erreminta kargatzen den aldi bakoitzeko; denbora hori bere "tool change" lerroan erakusten da. Eragiketa bat zaharkituta dagoen bitartean, haren ibilbide zaharrak oraindik zenbatzen du erreminta-errenkadan; beraz, eragiketen lerroen batura ez dator bat errenkadarekin eragiketa berriro sortu arte. MCP bidez, `get_job` aginduak eguneratuta dagoen eragiketa bakoitzaren `est_s`, `est_cut_s` eta `est_rapid_s` ematen ditu, segundotan.

**Entry positions (pre-drilled)** aktibatuta duen eragiketa baten errenkadaren azpian, orriak operadoreari esaten dio lehenik sarrera-zuloak zulatzeko. Zulatutako zuloetatik jaisten den erremintaren ibilbide eguneratu bat dagoenean, sarrera bakoitza zerrendatzen du: haren posizioa, hango murgiltzearen Z baxuena, barautsaren diametroa eta zulaketa-eragiketaren izena eta erreminta. Ibilbidea zulatutako zulo bakar batetik ere jaisten ez bada (adibidez, barautsa estuegia delako), orriak hala dio, eta eragiketaren sarrera bere horretan geratzen dela. Erremintaren ibilbidea eguneratuta ez badago, orriak dio sarrera-posizioak ez direla ezagutzen: sortu eragiketa. Posizioak honako leku hauek dira: eragiketaren aitzinapeneko jaitsiera zuzen batek bat egiten du konfigurazio bereko aurreko zulaketa-eragiketa baten jaitsiera zuzen batekin, 0.001 mm-ko tartearen barruan. Etengailu hori gabeko eragiketa batek ez du ezer inprimatzen.

Zenbaki bakoitzak zein unitate eta zero erabiltzen duen jakiteko, ikusi [Unitateak eta koordenatuak](@/guide/reference/units-and-coordinates.md).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
