+++
title = "Loturak"
description = "Pieza gordina, piezaren zero-puntuak, makinak, postprozesatzaileak eta pieza-euskarriak, lotura bakoitzeko."
weight = 1
aliases = ["guide/setups/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Lotura batek pieza behin lotzeko pieza gordina, piezaren zero-puntua (work offset), makina, postprozesatzailea, pieza-euskarriak eta erremintak biltzen ditu. **Create first setup** (Setup > Setups) aukerak dokumentuaren pieza gordina eta piezaren zero-puntua lotura esplizitu bihurtzen ditu. **New setup** aukerak beste bat gehitzen du. Makinarik heredatu ez duen lotura huts batek Machines Library-ko **Set as default** makina erabiltzen du. Huts egin duten eta desaktibatuta dauden eragiketak ere kontatzen dira. **Issues** atalak azaltzen ditu saltatutako edo ukatutako lehenetsiak, lotura irekitako proiektuan dagoen eta makinarik ez duen bitartean.

## Lotura arakatzailean

Lotura bakoitza arakatzailean agertzen da. Egin klik loturaren beraren errenkadan {{ <icon name="tree-setup" /> }} haren **Settings** orria irekitzeko: lotura aktiboa den, pieza gordina nondik datorren, pieza nola lerrokatuta dagoen eta postprozesatzaileak idazten duen WCS etiketa. Haren azpian loturaren errenkadak daude:

- {{ <icon name="tree-wcs" /> }} **WCS:** loturaren piezaren zero-puntua (work offset).
- {{ <icon name="tree-stock" /> }} **Stock:** loturaren pieza gordina.
- {{ <icon name="tree-op-group" /> }} **Operations:** loturaren eragiketak.
- {{ <icon name="tree-machine" /> }} **Machine:** loturaren makina. Dokumentuaren makinari jarrai diezaioke edo berea izan dezake. **Load machine (.mch)** aukerak makina-fitxategi bat kargatzen du. Arakatzailean, kargatzen duzun makina- edo postprozesatzaile-fitxategiak saioak irauten duen bitartean irauten du, eta **(this session)** marka du zerrendetan. Makina-izena dagoeneko hartuta duen eta testu desberdina duen fitxategi bat kargatzea ukatu egiten da, eta jatorrizkoa erabilgarri geratzen da. 32 MiB-tik gorako makina- edo postprozesatzaile-fitxategi bakar bat ukatu egiten da arakatzaileak irakurri aurretik. Pieza ardatz birakari batean biratzen duen makina batean, orri honek loturaren WCS jatorria ardatz birakariaren biraketa-zentrotik neurtuta ere adierazten du, postprozesatzaileak behar baitu: ikusi [Indexatze-biraketa](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** loturak idazteko erabiltzen duen postprozesatzailea: barneratutako postprozesatzaile bat, edo **Load post (.cps)** zure script propiorako.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** tornuzilak, bridak eta piezaren loturarako beste elementu batzuk, inportatuak edo pieza-euskarrien liburutegitik kokatuak. Ikusi [Piezaren lotura eta pieza-euskarriak](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** lotura honetako eragiketek erabiltzen dituzten erremintak, aldaketa-hurrenkeran.

![CamCraft-en loturaren ikuspegi orokorra, arakatzailearen zuhaitza, pieza, pieza gordinaren ingerada, piezaren zero-puntua eta sortutako 2D erremintaren ibilbideak erakusten dituena](../../../images/guide/setup-overview.png)

## Arakatzailearen taldeak

Modeloak **modelo-talde** iraunkorretan antola daitezke arakatzailean. Talde batek inoiz aldatzen ez den gako egonkor bat du (`ModelGroup1`, `ModelGroup2`, ...), eta izena alda diezaiokezun bistaratze-etiketa bat. Modelo bat gehienez talde bakar batekoa da, eta talde batek ez du geometriarik: inoiz ez da eragiketa baten iturburua, eta ez du aldatzen ez pieza gordina, ez simulazioa, ez postprozesatzaileak sortutako irteera.

Egin eskuineko klik modelo batean eta, **Group** atalean, aukeratu **Add to group…** (**New model group…** eta lehendik dauden taldeak eskaintzen ditu), **Move to group…** edo **Remove from group**. Egin eskuineko klik talde baten errenkadan hauetarako: **Rename**, **Add models…**, **Hide group** edo **Show group**, eta **Delete group (keep models)**. Taldearen errenkadak Model Group orria irekitzen du; taldea hautatzen du, ez haren kideak. Errenkadako zabaltze-botoiak kideak erakusten edo ezkutatzen ditu. **Hide group** aukerak kideak ezkutatzen ditu bistan, modelo bakoitzaren beraren begiaren ezarpenaz gain; beraz, zuk ezkutatuta zenuen modelo batek ezkutatuta jarraitzen du taldea berriro erakusten denean. Talde bat ezabatzean haren modeloak mantendu egiten dira, eta modelo baten ezabaketa desegitean taldeko bere lekura itzultzen da.

Taldeak proiektu-fitxategian gordetzen dira, eta talderik gabeko fitxategi bat ez da aldatzen. MCP tresna hauek: `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` eta `remove_model_from_group`, arakatzaileak egiten duen gauza bera egiten dute, bakoitza desegiteko urrats bakar gisa. Taldeen transformazioak, kopiak, matrizeak eta habiaratutako taldeak ez dira bertsio honen barruan sartzen.

<a id="place-a-dxf-profile"></a>

## Kokatu DXF profil bat

DXF plano bat lotura bakar baten pieza gordinaren gaineko profil bat da, ez modelo solido bat. Sortu pieza gordina lehenik. **Stock** orrian, ireki **DXF profiles** eta aukeratu **Add DXF profile…**. Mahaigaineko aplikazioan `.dxf` fitxategi bat leihora arrastatu eta jaregin ere egin dezakezu, lotura aktiboaren pieza gordinera inportatzeko. Pieza gordinik gabe jaregitea ukatu egiten da: "make a stock first (Setup > Stock)" (lehenik sortu pieza gordina). Arakatzailean fitxategiak jaregitea ukatu egiten da; erabili mahaigaineko aplikazioa lan-fluxu honetarako.

Automatizazio-komando hauek, `import_dxf` (MCP) eta `cam.importDxf(path, { setup, units, join_tol, name })` (script), pieza gordinaren goialdean kokatzen dute, pieza gordinaren jatorrian. Kaxa eta zilindro formako pieza gordinetan, jatorri hori XY zentroa da. Lekuz aldatutako edo tamaina aldatutako pieza gordinak bere profila berekin eramaten du.

Profil-errenkada bakoitzak **Profile X**, **Profile Y** eta **Profile angle (deg)** ditu. Aukeratu **Place profile** kokapena aplikatzeko, **Hide profile** edo **Show profile** ikusgaitasuna aldatzeko, edo **Delete profile** profila kentzeko. Adibidez, X 10 mm, Y 5 mm eta 90 angeluak planoa pieza gordinaren aurpegian zeharka 10 mm-ra eta luzetara 5 mm-ra kokatzen dute, laurden-bira biratuta. Automatizazioko baliokidea `move_dxf_profile` da. Profila aurpegi horretan geratzen da; ez du Z mugimendu independenterik. Inportatzea, kokatzea eta ezabatzea desegin daitezke; ezkutatzea bistaren egoera da.

Unitaterik gabeko plano bat **DXF units** atalean zain geratzen da, eta bere zabalera eta altuera erakusten ditu bi irakurketen arabera. Aukeratu **Millimeters** edo **Inches**, planoa zein unitatetan egin nahi izan den kontuan hartuta. **Cancel** aukerak ez du ezer kokatzen; CamCraft-ek ez ditu inoiz unitateak asmatzen. Automatizazioak inportazioa ukatzen du unitateak adierazi arte. Irakurri inportazioaren laburpena, saltatutako DXF elementuak ikusteko.

Planoaren bi akatsek jada ez dute ingerada osoa galtzea eragiten. Polilerro baten errepikatutako erpina (zero luzerako segmentua) saltatu egiten da, eta inportazio-laburpenean "zero-length polyline segment" (zero luzerako polilerro-segmentua) gisa zenbatzen da; lehen, planoa errefusatzea eragiten zuen. Muturrak elkartze-perdoiaren barruan dituen lerro edo arku bat banaka errefusatzen da, mezuan izenez aipatuta, eta haren aldameneko elementuak beren muturrak perdoiaren barruan dauden lekuetan baino ez dira elkartzen; beraz, ingerada itxi baten gainerakoak bere begizta mantentzen du, eta tarte zabalagoa irekita geratzen da.

**Editatu profil baten kateak.** Stock orriko DXF edo SVG profil-errenkada bakoitzak bi ekintza ditu, MCP tresnen komando desegingarri berberak. Markatu kateak, idatzi helburuko geruza bat eta aukeratu **Move chains to layer**: geruza-izen berri batek geruza sortzen du. **Split into parts** aukerak profila pieza bakoitzeko profil banatan bihurtzen du. Errefusa bat ("DXF profile chains not moved: ..." (DXF profilaren kateak ez dira mugitu) edo "DXF profile not split: ..." (DXF profila ez da zatitu)) orrian agertzen da eta ez du ezer aldatzen: adibidez, geruza-izen huts bat, katerik markatu ez izana edo pieza bakarreko profil bat.

DXF inportazioak blokeak hedatu egiten ditu. INSERT bakoitzak bere blokearen lerroak, arkuak, zirkuluak, splineak eta elipseak kokatzen ditu. Kokatzeak blokea mugitu, biratu, eskalatu eta ispilatu dezake, eta errenkadatan eta zutabetan errepikatu dezake. Habiaratutako blokeak 8 mailaraino irakurtzen dira. Eskala desberdinak, eta splineak eta elipseak kokatutako tamaina bakoitzean, 1 µm-ren barruko arku ukitzaile bihurtzen dira. Bere burua daukan bloke bat, falta den bloke bat eta kopia gehiegi errefusatu egiten dira, mezuan izenez aipatuta. MPOLYGON bat edo 3D gainazal-erregistro bat geometriarik gabeko sekzio batean ezkutatzen duen fitxategi hondatu bat errefusatu egiten da; ez da erregistro hori gabe irakurtzen.

**Onartutako eragiketak:** 2D Contour, 2D Chamfer, Trace eta Engrave (grabatu) eragiketak profil oso batetik edo hautatutako kate edo geruzetatik sor daitezke. Chamfer (alaka) eragiketak kate itxiak behar ditu. 2D Pocket, 2D Adaptive eta 2D Offset eragiketek hautatutako kate edo geruza itxiak behar dituzte, eta ez dute profil oso bat iturburu gisa onartzen. Slot (arteka) eta Trochoidal slot eragiketek hautatutako kate bakarra behar dute; Wire Contour eragiketak hautatutako kate itxi bakarra behar du. Mota bakoitzak bere erremintaren, pieza gordinaren eta geometriaren egiaztapenak mantentzen ditu. Beste motek profiletik sortzea errefusatzen dute, mezuan izenez aipatuta. Ikus [DXF profilak](@/guide/operations/operations-2d.md#dxf-profiles) fresaketaren gainerako mugak ezagutzeko. 3D eragiketa batek modelo solido bat behar du. Modeloaren goiko eta beheko altuerek ez dute baliorik profil batentzat; erabili pieza gordinaren erreferentziak edo erreferentzia finkoak.

**Fitxategi-formatuaren aldaketa bateraezina:** profilek proiektu-formatuaren 71 bertsioa edo berriagoa behar dute. 70 bertsioa edo zaharragoa soilik irakurtzen duen konpilazio batek fitxategi berriagoa errefusatu egiten du, lotura bere profilik gabe ireki beharrean. Gorde kopia zaharrago bat konpilazio zaharrago batera itzuli behar duzunerako.

## Idatzitako testua ingerada-forma gisa

Ingerada-testuak letra-forma itxiak sortzen ditu **TrueType** letra-tipo batean. Testua grabatzeko erabiltzen diren lerro bakarreko trazuen desberdina da. Letra baten barruko begizta, O letraren zuloa adibidez, zulo izaten jarraitzen du. Formak proiektuan gordetzen dira, loturaren pieza gordinaren goiko aldean dagoen profil gisa; ez da letra-tipoa behar profil hori berriro irekitzeko.

Oraindik ez dago mahaigaineko aplikazioan ingerada-letra-tipoen elkarrizketa-koadrorik edo letra-tipo hautatzailerik. Sortu lehenik pieza gordina, eta gero erabili aplikaziora konektatutako [MCP agente bat](@/guide/automate/mcp.md) `insert_outline_text` deitzeko. Adibidez, beheko tresna-argumentuek oinarri-lerroaren ezkerreko muturra pieza gordinaren goiko aldean kokatzen dute, haren jatorritik 10 mm zeharka eta 5 mm luzeran. Ordeztu letra-tipoaren bide-izena CamCraft exekutatzen ari den ordenagailuko fitxategi batekin:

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

`height` letra-tipoaren letra larrien altuera da, mm-tan, 0.5 eta 1000 artean. `angle` parametroak oinarri-lerroa erlojuaren orratzen aurkako noranzkoan biratzen du, gradutan, goitik begiratuta. `letter_spacing` parametroak letren artean tarte bat gehitzen du, mm-tan. Erabili `.ttf` fitxategi bat edo TrueType ingeradak dituen `.otf` fitxategi bat. CFF ingeradak, letra-tipo bildumak, falta diren karaktereak, elkar gurutzatzen edo ukitzen duten ingeradak eta testu hutsa errefusatu egiten dira, mezuan izenez aipatuta. Loturak pieza gordina izan behar du.

Emaitza Stock orriko gainerako **DXF profiles** elementuekin batera agertzen da. Erabili **Profile X**, **Profile Y**, **Profile angle (deg)** eta **Place profile** hura mugitzeko, goian azaldu bezala. Txertatzea desegiteko urrats bakarra da. Proiektua gordetzean forma itxiak mantentzen dira. Goian onartutako profil-eragiketak eta haien mugak ingerada-testuari ere aplikatzen zaizkio, 2D Chamfer (alaka) eragiketaren lagindutako eskualdeen gainjartze-araua barne. Adibidez, 2D Contour eragiketa letra baten ingeradari jarraitu dakioke, edo 2D Chamfer eragiketak haren ertz itxia alakatu dezake; bietako batek ere ez du ingerada pieza solidotzat hartzen, ez eta gorde beharreko pieza batean ebaketa egiteko baimenik ematen ere. 2D Pocket, Adaptive edo Offset batek letren hautatutako kate itxiak husten ditu. Letra baten barruko begizta (adibidez "O" letran) uhartea da bera ere hautatzen denean bakarrik.

## Grabatzeko idatzitako testua

Idatzi testua Engrave (grabatu) eragiketaren orrian: ikus [Engrave: Idatzitako testua](../../operations/operations-2d/#typed-text). **Stock** orrian, profilen taldean, **Add text…** aukerak formulario bera irekitzen du. **Insert text** aukerak profil desegingarri bat sortzen du; aukeratu hura Engrave eragiketa baten **Source** gisa. Kontrol-elementu hori desgaituta dago loturak pieza gordinik ez duen bitartean, eta errefusatutako testua formularioan geratzen da, zuzen dezazun. Beste proiektu bat irekitzean edo hastean, testuaren zirriborroa garbitu egiten da.

## Estekatutako modeloak

Mahaigaineko aplikazioan modelo bat fitxategi batetik inportatzean, iturburu-fitxategi horretarako esteka bat erregistratzen da. Fitxategi hori aldatzen denean, CamCraft-ek berriro inportatzen du ohiko inportazio-komandoaren bidez. Horrek modeloaren identitatea mantentzen du, eta haren mendeko erremintaren ibilbideak zaharkituta uzten ditu. Iturburua aldatu ondoren, sortu berriro eta egiaztatu lana. Lehenespenez, ez da ezer automatikoki sortzen, ez eta postprozesatzen ere. Inportazioa desegiteko urrats bakarra da. Desegiteak modelo zaharra mantentzen du fitxategia berriro aldatu arte. Fitxategia falta bada edo irakurri ezin bada, modeloa mantendu egiten da, eta arazoaren berri egoera-barran ematen da.

Erremintaren ibilbideek klikik egin gabe jarraitu dezaten, aktibatu **Regenerate toolpaths when a linked model changes** aukera, **Settings** ataleko **Tools and import** orrian. Lehenespenez desaktibatuta dago. Aktibatuta dagoenean, CamCraft-ek itxaron egiten du fitxategia segundo batez edo aldatu gabe egon arte, berriro inportatzen du, eta gero aldaketak Stale egoeran utzi dituen eragiketak birsortzen ditu, **Regenerate all stale** aukerak egiten duen bezala. Aldaketaren aurretik Stale zegoen eragiketa bat zure esku uzten da. Birsortu ezin den eragiketa batek bere erremintaren ibilbide zaharra mantentzen du, Stale egoeran jarraitzen du, eta egoera-barran izenez aipatzen da. Ez da ezer postprozesatzen ez gordetzen. Birsortzea desegiteko urrats bereizia da, inportazioaren ondorengoa. Fitxategia birsortze bat abian den bitartean aldatzen bada, CamCraft-ek amaitzen uzten dio, eta gero fitxategia inportatu eta berriro birsortzen du.

SolidCraft `.sc` fitxategi batetik datorren modelo batek bere hautapenak mantentzen ditu berrinportazio horretan, ahal den guztietan. Aurpegi- edo adabaki-hautapen batek SolidCraft izen bereko aurpegiari jarraitzen dio, eta ertz-kate baten hautapenak alde bakoitzean izen bereko aurpegien artean doan kateari jarraitzen dio. Hautapen batek izenek zalantzarik uzten ez dutenean bakarrik jarraitzen du. Jarraitu ezin duen hautapena zegoen bezala geratzen da, berrinportazioaren txostenak izenez aipatzen du (ertz bat, adibidez, `edge 'F2:bottom | F2:side:a'` gisa), eragiketa berrikusi beharrekotzat agertzen da, eta sortzeak galdutako hautapena errefusatzen du oraindik, mezuan izenez aipatuta.

**Save As** erabiliz beste karpeta batean gordetzean, esteka erlatibo bakoitzak fitxategi berera zuzenduta jarraitzen du. Gorde aurretik, CamCraft-ek esteka erlatibo bakoitza berriro idazten du karpeta berriarekiko (`parts/x.stl`, `old/` karpetatik `new/` karpetara gordeta, `../old/parts/x.stl` bihurtzen da), desegiteko urrats bakar gisa, eta urrats hori historian sartzen da gordetzea ondo ateratzen denean bakarrik. Gordetzeak huts egiten badu, estekak lehengoratu egiten dira. Esteka absolutuak eta karpeta berean gordetzea ez dira aldatzen, ezta inoiz gorde ez den proiektu baten lehen gordetzea ere. Erlatibo gisa idatzi ezin den esteka bat (beste unitate bateko fitxategi bat, edo irakurri ezin den karpeta bat) bide-izen absolutu bihurtzen da. Leihoak, `cam.save` scriptak eta MCP `save_project` tresnak, denek egiten dute hori, eta egoera-barrak zenbat esteka berriro idatzi dituen adierazten du.

Eguneraketak gelditzeko, egin klik eskuineko botoiarekin arakatzaileko modeloan eta aukeratu **Unlink from** eta ondoren fitxategi-izena duen aukera. Desegiteak esteka lehengoratzen du. MCP `set_model_link` tresnak beste bide-izen batera estekatu edo esteka garbitu dezake. Lekuz aldatutako iturburu-fitxategi batek esteka berri bat behar du; leihoan oraindik ez dago Link to file kontrolik. Ikus [fitxategi bat komando-lerrotik irekitzea](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Piezaren zero-puntua (work offset)

Lotura bakoitzak {{ <icon name="tree-wcs" /> }} laneko koordenatu-sistema bat du. G54 eta G59 artekoa postprozesatzaileak harentzat idazten duen etiketa baino ez da. Piezaren zero-puntutik neurtzen diren altuerek loturaren zero-puntua irakurtzen dute.

WCS orrian, **Pick markers in viewport** aukerak kutxaren markatzaileak, piezaren izkinak eta ertz biribilen zentroak onartzen ditu. Puntuak gainjartzen direnean, kutxaren markatzaileak du lehentasuna. Piezaren izkina batean klik eginez gero, jatorria han kokatzen da; ertz biribil batek bere zentroa ematen du.

Fresaketa-lotura batean, WCS orriak desgaitu egiten ditu **Tilt about X (roll)**, **Tilt about Y (pitch)** eta **Turn X+**, **Turn X-**, **Turn Y+** eta **Turn Y-** botoiak, fresaketak makinaren Z ardatzean zehar egiten baitu ebaketa, eta sortzeak errefusatu egiten baitu Z ardatzetik kanpora inklinazioa duen piezaren zero-puntu bat. Argibide batek Setup orriko **Part alignment** aukerara bideratzen du, zeinak pieza biratzen baitu horren ordez. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** eta **Level** erabilgarri daude beti. Orriaren oinean, **Close** botoiaren ondoan dagoen **Set origin** botoiak idatzitako jatorria aplikatzen du. Tornu batean, inklinazio-eremuak eta sei biratze-botoiak erabilgarri daude. Lehendik dagoen fresaketako piezaren zero-puntu bat jada inklinatuta badago, orriak ohartarazten du sortzeak errefusatu egingo duela: egin klik **Level** botoian, eta gero biratu pieza Part alignment erabiliz.

Loturaren lerrokatze-kontrolek pieza bat lerroka dezakete aurpegiak, ardatzak, hiru puntu edo zilindro-horma bat erabiliz. Zilindro baterako, aukeratu **Pick wall**, hautatu haren horma kurbatua, aukeratu helburu-ardatza eta, nahi izanez gero, angelua edo iraultzea, eta ondoren aukeratu **Apply cylinder**. **Place origin** aukerak pieza gordinaren kutxa, ereduaren kutxa edo hautatutako erpin bat erabil dezake, WCS biraketa mantenduz. Aldaketa horiek desegin daitezke. MCPk zilindroaren eta jatorriaren komando berberak eskaintzen ditu.

Piezaren zero-puntuaren ardatz bat iraulita dagoenean, WCS orriak iraulketa horri dagokion postprozesatzailearen ukoa erakusten du, postprozesatzaileak ukatzen badu. Postprozesatzaileak iraulketa onartzen duenean soilik esaten du orriak programa ispiluan dagoela. Iraulitako ardatzik ez badago, orriak ez du iraulketari buruzko oharrik erakusten.

Face (aurpegiketa), Contour, Pocket eta 2D Adaptive eragiketek hautatutako elementuak sor ditzakete lerrokatutako fresaketa-lotura batean. **3D Pocket**, **3D Adaptive** eta **3D Finish** eragiketek ere funtzionatzen dute bertan, eremu-kontrolak eta loturaren erreferentzia-sisteman hautatutako mugak barne. 2D motetako eremu-kontrol gehigarriek, hautapenekin konbinatutako inklinazioak eta egiaztatu gabeko eragiketa-motek oraindik ere ukoak jasotzen dituzte, eta mezuak izendatzen ditu. Mantendu hautapen bakoitza dagokion loturarekin; lerrokatzea aldatzen bada, eragindako ibilbideak zaharkituta geratzen dira.

<a id="carrying-stock-to-the-next-setup"></a>

## Pieza gordina hurrengo loturara eramatea

**New setup** erabiliz eta **Carry stock and WCS over** markatuta, lotura berria lotura aktiboaren pieza gordinaren eta piezaren zero-puntuaren kokapenaren kopia batetik abiatzen da; kokatu berriro kopia, pieza berriro nola lotzen den deskribatzeko.

Kopia behin bakarrik egiten da. Geroago lehen loturaren pieza gordina handitzen bada eta lotura berriak oraindik bere kopia propioa, editatu gabea, erabiltzen badu, post-prozesatzea blokeatuta geratzen da: mezuak bi loturak izendatzen ditu, eta pieza gordin handiagoa kopiatik zenbat haratago irteten den adierazten du. Ezarri berriro lotura berriaren pieza gordina, edo utzi aurreko loturak uzten duena har dezan. Kopia baten kopia jatorrizko lehen pieza gordinarekin alderatzen da. Zuk zeuk ezarritako pieza gordina ez da alderatzen.

Lehenengoaren ondorengo edozein loturatan, Settings orrian, pieza gordinaren iturburua aurreko loturak uzten duena izan daiteke. Orduan, lotura horren egiaztapenak, aurreko erremintak utzitako materialaren mekanizazioak eta pieza-euskarrien egiaztapenek aurreko loturak utzitako materiala ikusten dute, ez jatorrizko pieza gordina. CamCraft-ek aukera hori ukatu eta izenez aipatzen du, pieza gordinaren eramatea egiaztatu ezin duenean, adibidez makina desberdinetako loturen artean.

Alboz jarritako lotura batek aurreko pieza gordina X, Y edo Z inguruko edozein biratan zehar eraman dezake, ez soilik laurden-bira batean (90 gradu): 30 graduko trunnion-inklinazio bat eta bira zeihar bat ere eramaten dira. Honako hauek oraindik ere ukatu egiten dira, eta mezuak izendatzen ditu: makina desberdinetako loturen arteko eramatea, pieza ispiluan jartzen duen bira, fresatzeko makina ez den makina bateko eramatea, eta eremu-motorrak (field engine) daukan pieza gordinaren bira inklinatua. Alboko eramatean, zutabe-simulazioak bilgarri kontserbadore bat mantentzen du: material gehigarria gorde dezake, baina inoiz ez du materialik kentzen lotura biratu delako soilik. Irakurri eramateari buruzko oharra egiaztapen-txostenean.

Ebaketen historia handiegia denean zehatz irakurtzeko (zutabeen eta ebaketen arteko biderkadurak hamar milioi gainditzen ditu), adibidez eredu osoaren arbastaketa baten ondoren, alboz jarritako lotura zutabe-bilgarri gisa eramaten da, eta ez da ukatzen. Bilgarria inoiz ez da gorputza baino txikiagoa, eta biratutako aurpegi batean gehienez gelaxka bat handiagoa da; biraren ondorengo ebaketak zutabeetan jasotzen dira. Hurrengo lotura ez da jada bloke gordinaren arabera epaitzen; beraz, haren erreminta-etxearen eta kirtenaren egiaztapenek ez dute mekanizatu gabeko pieza gordina pieza gisa markatzen. Irakurketa zehatzaren beste edozein ukok, hala nola geometria ez-finituak, oraindik ere ukoa eragiten du, eta mezuak izendatzen du.

Ebaketen historia gordetzen duen kutxa-formako pieza gordin batek mekanizatutako hormak eta barrunbeak ere mantentzen ditu alboko bira batean zehar, laurden-bira izan ala ez, eta ez zutabeen altuerak soilik. Eramateak erremintaren ekorketa-geometria gordetzen du eta material-tarte bereiziak irakurtzen ditu zutabe berrietan zehar, eta geroagoko ebaketek, pieza gordinaren mozketek eta bira gehiagok mantendu egiten dituzte. Pieza-euskarrien egiaztapenek tarte horiek erabiltzen dituzte; beraz, pieza-euskarri batek akabera emandako horma bat uki dezake edo barrunbe batean egon daiteke talka faltsurik gabe. Piezan zehar geroago egiten den ebaketa bat oraindik ere antzematen da.

Epaiak biraren aurretik egindako nahi gabeko ebaketa (gouge) gordetzen du, bilgarri horrek bista berrian ezkutatzen badu ere. Nahi gabeko ebaketak gorde aurretik, uzten den loturak deklaratutako alakak, bizarrak kendu izana eta markak kontuan hartzen ditu, baita hurrengo lotura bloke berri batetik abiatzen denean ere. Deklaratutako akabera baino sakonagoa den ebaketa batek nahi gabeko ebaketa izaten jarraitzen du; geroagoko lotura batek ezin du ezabatu.

## Pieza gordina soilik

Eredu batetik sortutako pieza gordina galdatutako pieza bat edo totxo bat izan daiteke, iristen den bezala jada piezaren azpitik dagoena. Markatu **The source model is raw stock only (not judged as the part)** Stock orrian, iturburu-eredua totxo hori denean eta amaitutako piezak bere eredu propioa duenean. Orduan, postprozesatzailearen nahi gabeko ebaketen egiaztapenak ez du iturburu-eredua pieza gisa epaitzen. Iturburu-eredua mekanizatzen duen eragiketa batek berriro epaitzen du. CamCraft-ek izenez esaten du marka bat bere ereduarekin bat ez datorrenean.

Marka jarrita ere, sarrerako altueretan jada piezaren azpitik dagoen pieza gordinak post-prozesatzea blokeatzen du, nahi gabeko ebaketa gisa. Pieza gordin hori saiorako onartzeko, onartu heredatutako gabeziak: orduan, postprozesatzaileak jasotzen duen pieza gordina programak uzten duen pieza gordinarekin alderatzen du, simulazio-sare berean, eta ohar gisa jakinarazten ditu sarrerako altueretan geratzen diren gelaxken kopurua, sakonera txarrena eta haren kokapena. Gabezia berri edo sakonago batek oraindik ere post-prozesatzea blokeatzen du. Onarpena MCP bidez egin daiteke: `set_raw_stock_only`, `report_inherited_deficits` aukerarekin. Saioak irauten duen bitartean soilik balio du; proiektua irekitzeak onarpena ezabatzen du eta marka mantentzen du.

Onarpenaren esparrua estua da. Aldatu gabeko gabeziak zutabe bidezko pieza gordinaren motorreko lotura zut bakar baterako soilik jakinarazten ditu. Kasu hauetan ez ditu garbitzen:

- pieza gordinaren segidak (stock walk) lotura bat baino gehiago hartzen du;
- planifikatutako eragiketa batek azpijanerako fresa bat erabiltzen du;
- programak soplete bat du: sopleteak zutabe bidezko pieza gordinak inoiz ikusten ez duen materiala kentzen du;
- ukipen-haztagailu bat beste lotura batean exekutatzen da.

Hari-programa batek ez du inoiz oharra irakurtzen. Pieza gordinaren simulazioak kasu guztietan ukatzen du hari-ebaketa, eta hariaren legeak (wire laws) aipatzen ditu, hariaren legeek egiaztatzen baitute.

Ukipen-haztagailuak edo sopleteak soilik dituen programa batek ez du ezer ebakitzen; beraz, haren eragiketek ez dute pieza gordinik epaitzen. Pieza gordinaren segidak (stock walk) programa hori epaitzen du, eta postprozesatzaileak ukatu eta izenez aipatzen du, segidak ezin duenean haren pieza gordina loturen artean eraman.

Esparru horretatik kanpo, nahi gabeko ebaketen egiaztapen osoa indarrean dago.

## Lotura gidatua: lotura berria

**Setups** orrian (**Setup > Setups**), egin klik **Guided setup…** aukeran **Lotura gidatua: lotura berria** leihoa irekitzeko. Lau urratsetan zehar gidatzen zaitu (edo bi urratsetan, **Set stock and WCS now** desgaituta dagoenean), eta lotura berria desegiteko urrats bakar batean sortu eta aktibatzen du:

1. **Machine**: aukeratu lotura honetarako **Machine** eta **Post processor**, dokumentuaren makina edo beste loturarik aldatu gabe. **Post processor** zerrendak aukeratutako makinarentzat balio duten postprozesatzaileak ditu, eta makina-fitxategiaren postprozesatzaile propioarekin hasten da (hori makinarentzat balio duen eta dokumentuarenaren desberdina den postprozesatzaile integratua denean). Garbitu **Set stock and WCS now** (lehenespenez aktibatuta) Stock eta Work origin orriak saltatzeko: orduan, loturak balio lehenetsiak erabiltzen ditu, eta lehenago idatzitako blokea edo jatorria ez da aplikatzen.
2. **Stock**: markatu **Replace stock with a block** (lehen lotura) edo **Define a block** (ondorengo lotura), ardatzekin lerrokatutako bloke bat kokatzeko **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** eta **Bottom Z** erabiliz.
3. **Work origin**: markatu **Place the origin at XYZ**, **Origin X**, **Origin Y** eta **Origin Z** ezartzeko, lehengo orientazioa mantenduz (ikuspegi-leihoan hautatzeko edo orientazioa aldatzeko, erabili editore arrunta).
4. **Review**: loturaren laburpena egiaztatzen du **Finish** sakatu aurretik. Lehen lotura sortzean esleitu gabeko eragiketak badaude, markatu **I understand these changes affect unassigned operations** jarraitzeko.

Gidaren leihoak gorputzaren altuera eta egoera-eremu finkoak mantentzen ditu, **Back**, **Next**, **Finish** eta **Cancel** errenkada berean egon daitezen. Jarraitu ezin izatearen edozein arrazoi argibide arrunt gisa agertzen da, ez errore gisa, eta **Next** eta **Finish** dira botoi nagusiak. MCP tresnaren gidak postprozesatzailea ezarri gabe uzten du.

<a id="machines"></a>

## Makinak

Setup taldeko lan-eremuaren botoiak makina integratu bat muntatzen du fresaketa, torneaketa, fresaketa-torneaketa zentro, plasma bidezko ebaketa, harizko elektrohigadura, sartze bidezko elektrohigadura edo laser bidezko ebaketarako, eta zintak makina horrek exekuta ditzakeen eragiketak soilik erakusten ditu. Fresaketa-torneaketa zentroa motordun erremintak dituen tornu bat da, ez fresatzeko makina batean egindako torneaketa: ikus [Fresaketa-torneaketa zentroa](@/guide/check-and-post/machines.md#mill-turn). CamCraft-ek Tormach-en hainbat fresatzeko makinaren makina-fitxategiak ere badakartza. **Machines** leihoa Browser-eko lotura baten Machine nodotik irekitzen da, eta bertan makina aukeratu eta editatzen da. Haren **Library** orriak `.mch` makina-fitxategiak arakatu, balioztatu eta editatzen ditu. Ikus [Makina motak](@/guide/check-and-post/machines.md) mota bakoitzak zer onartzen duen jakiteko.

**Machines** leihoak bi orri ditu: **This setup** eta **Library**. **This setup** orrian irekitzen da. Library orriak bilaketa-koadro bat eta iturburu-botoi hauek ditu: **All**, **Shipped**, **My machines**, **In project** eta **Favourites**. Haien azpiko taulak talde bat du makina-mota bakoitzeko: fresatzeko makina, tornua, fresaketa-torneaketa zentroa, plasma, ur-zorrotada, laserra, harizko elektrohigadura eta sartze-elektrohigadura. **My machines** botoiak zuk gehitu dituzun makina-fitxategiak zerrendatzen ditu. Zuk gehitzen duzun makina-fitxategi batek (berria, kopiatua, inportatua) izar bat jasotzen du, eta izarra ken dezakezu. **Favourites** botoiak izardun makinak zerrendatzen ditu; makinaren batek izarra duenean, orria horretan irekitzen da, bestela **All** botoian. Loturak erabiltzen duen makina zerrendan geratzen da botoi guztiekin. Bilaketa batek edo iturburu-botoi batek emaitzaren bat duen talde bakoitza irekitzen du. Xehetasun-txartelak hautatutako makinaren propietateak erakusten ditu. Orri-oineko **New...** botoiak motak zerrendatzen ditu eta mota horretako makina-fitxategi berri bat hasten du. Orri-oina ikusgai geratzen da taula edo txartela korritzen duzun bitartean.

Klik bakar batek makina bat hautatzen du ikuskatzeko, eta ez du lotura aldatzen. Orriaren goialdeko **Use for** zerrendak lotura aktiboa izendatzen du, eta orri-oineko botoian **Use for <setup>** irakurtzen da, izen horrekin. Egin klik botoian, edo egin klik bikoitza taulako baliozko eta muntatu gabeko errenkada batean, hautatutako makina lotura aktiboari esleitzeko, desegiteko urrats bakarrean (Ctrl+Z edo Cmd+Z sakatuta aurreko makina berreskuratzen da). Leihoak aktiboa ez den lotura bat erakuts dezake. Orduan, Library orriak `<setup> is not the active setup` dio, eta botoiak eta klik bikoitzak lotura aktiboaren makina idazten dute hala ere. Hautatutako makina dagoeneko muntatuta badago, botoia desgaituta dago eta `Cannot assign:` mezuak hala dio. Balidazioa gainditzen ez duen makina batek `Cannot assign - fails validation` erakusten du; haren errefusak Issues errenkadak dira.

Makina-zerrendak, erreminta-liburutegiaren leihoko erreminta-etxeen zerrendak, ebaketa-errenkaden material-zerrendek eta erreminta-gidaren jatorrizko erreminta eta erreminta-etxeen zerrendek testu-eremu bat dute irekitako zerrendaren goialdean. Idazteak sarrerak iragazten ditu (maiuskulak eta minuskulak bereizi gabe, izenaren edozein zati); gezi-teklek mugitu egiten dute, Enter teklak hautatu egiten du, eta Escape teklak zerrenda ixten du eta balio zaharra mantentzen du.

Makina-fitxategi batek hainbat datu adierazten ditu, hala nola ardatzen ibiltartea, ardatz nagusiaren biraketa-abiaduraren tartea eta hariztatze zurruna onartzen den. CamCraft-ek programa bat muntatutako makinak adierazten dituen datuekin egiaztatzen du postprozesatu aurretik. Makina-fitxategi batek ez du bermatzen benetako makina bat segurua denik abian jartzeko: egiaztatu haren zenbakiak zure makinaren eskuliburuarekin.

## Loturak makina desberdinetan

Loturak makina edo postprozesatzaile desberdinetan egon daitezke. Halako talde bakoitza bere makinan sortzen da, eta Post aginduak NC fitxategi bat idazten du makina eta postprozesatzaile bakoitzeko, bakoitza bere makinarekin egiaztatuta.

<a id="setup-sheets"></a>

## Lotura-orriak

Setups orriak lotura bakoitzaren erremintak zerrendatzen ditu, aldaketa-ordenan, ebaketa- eta abiadura handiko desplazamendu-luzerekin eta estimatutako denborarekin. **Export setup sheets…** aginduak testu-orri bat idazten du lotura bakoitzeko. Postprozesatzeak ez ditu idazten.

Sortutako eragiketa bakoitzak bere estimatutako denbora ere erakusten du: Browser-eko bere errenkadan ("est 2:06"), bere Properties orriaren egoera-bandan, eta Tool list zerrendan bere erremintaren azpian dagoen bere lerroan, ebaketa-denbora eta abiadura handiko desplazamendu-denbora bereizita (ebaketa-denborak zikloen geldialdiak barne hartzen ditu). Zaharkitutako, huts egindako, blokeatutako edo inoiz sortu gabeko eragiketa batek ez du denborarik erakusten ("stale" edo "-"), inoiz ez 0. Tool list zerrendako erreminta-errenkada bakoitza haren eragiketen batura da, gehi 20 s erreminta kargatzen den aldi bakoitzeko; denbora hori bere "tool change" lerroan erakusten da. Eragiketa bat zaharkituta dagoen bitartean, haren ibilbide zaharrak oraindik zenbatzen du erreminta-errenkadan; beraz, eragiketen lerroen batura ez dator bat errenkadarekin eragiketa berriro sortu arte. MCP bidez, `get_job` aginduak eguneratuta dagoen eragiketa bakoitzaren `est_s`, `est_cut_s` eta `est_rapid_s` ematen ditu, segundotan.

**Entry positions (pre-drilled)** aktibatuta duen eragiketa baten errenkadaren azpian, orriak operadoreari esaten dio lehenik sarrera-zuloak zulatzeko. Zulatutako zuloetatik jaisten den erremintaren ibilbide eguneratu bat dagoenean, sarrera bakoitza zerrendatzen du: haren posizioa, hango murgiltzearen Z baxuena, barautsaren diametroa eta zulaketa-eragiketaren izena eta erreminta. Ibilbidea zulatutako zulo bakar batetik ere jaisten ez bada (adibidez, barautsa estuegia delako), orriak hala dio, eta eragiketaren sarrera bere horretan geratzen dela. Erremintaren ibilbidea eguneratuta ez badago, orriak dio sarrera-posizioak ez direla ezagutzen: sortu eragiketa. Posizioak honako leku hauek dira: eragiketaren aitzinapeneko jaitsiera zuzen batek bat egiten du lotura bereko aurreko zulaketa-eragiketa baten jaitsiera zuzen batekin, 0.001 mm-ko tartearen barruan. Etengailu hori gabeko eragiketa batek ez du ezer inprimatzen.

Zenbaki bakoitzak zein unitate eta zero erabiltzen duen jakiteko, ikusi [Unitateak eta koordenatuak](@/guide/reference/units-and-coordinates.md).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
