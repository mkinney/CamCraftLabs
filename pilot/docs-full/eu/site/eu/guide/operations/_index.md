+++
title = "Eragiketak"
description = "Eragiketa motak, haien ezarpen-fitxak eta erremintaren ibilbideak sortzea."
sort_by = "weight"
weight = 3
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Eragiketa bat mekanizazio-urrats bat da: erreminta bat, ebaketa egiteko eremu bat eta ebaketa egiteko modua. Zintak muntatutako makinak exekuta ditzakeen eragiketa-taldeak erakusten ditu; beraz, fresatzeko makinaren dokumentu batek ez du torneaketa-eragiketarik, eta tornu-dokumentu batek ez du 3D fresaketarik. Fresaketa-torneaketa zentro batek (motordun erremintak dituen tornu batek) biak erakusten ditu.

## Eragiketa motak

| Taldea | Eragiketak |
|---|---|
| 2D fresaketa | Lauketa, Ingerada, Hutsunea, Arteka, Arteka trokoidala, Artekaren azpijana, Trazatu, Moldakorra, Offset, Grabatu, V-Carve, Alaka, Zirkularra, Haria |
| 3D fresaketa | 3D hutsunea, 3D akabera, Bizarrak kendu |
| Zulaketa | Zulaketa, Mandrinaketa, Haztagailua |
| Ardatz anitzekoa | 5 ardatzeko ingerada, 5 ardatzeko paraleloa, Swarf, Swarf aurreratua, Ardatz birakariko ingerada, Ardatz birakariko paraleloa, Ardatz birakariko offset, Ardatz birakariko fluxua, Ardatz birakariko gidatua, Ardatz anitzeko arbastaketa, 5 ardatzeko fluxua, Ardatz anitzeko ingerada, Ardatz anitzeko bizarrak kentzea |
| Torneaketa | Aurpegiketa, Profil-arbastaketa, Profil-akabera, Arteka-arbastaketa, Arteka-akabera, Tronzatzea, Hariztaketa, Alaka, Konikotasuna, Iraganaldi anitzekoa, Forma, Mandrinaketa |
| Plasma | Plasma bidezko profila, Zentro-marka |
| Harizko elektrohigadura | Hari bidezko ingerada |
| Sartze bidezko elektrohigadura | Sartze-elektrohigadura, Alboko elektrohigadura |
| Ur-zorrotada | Ur-zorrotada bidezko profila |
| Laserra | Laser bidezko profila |

3D fresaketa mota bakoitzak bere atala du, ezarpenekin, balio lehenetsiekin eta ohiko errefusekin, [3D fresaketa-eragiketak](@/guide/operations/operations-3d.md) orrian.

Mota batzuek estrategia bat baino gehiago dituzte. 3D motek hauek biltzen dituzte: mailakako arbastaketa moldakorra, ur-lerroa, paraleloa, gandor konstantea (scallop), erradiala, espirala, morph, fluxua, barne-izkinen akabera (pencil) eta malda handiko eta txikiko akabera. Zulaketak puntatze-, zulaketa-, txirbila ateratzeko etenkako zulaketa-, zulaketa sakon-, hariztatzeko ardatz- eta mandrinaketa-zikloak biltzen ditu, eta **Detect holes** aukerak modeloko zuloak aurkitzen ditu zure ordez. Fresaketa-eragiketak inklinazioa duen plano batera indexatu (3+2) ere daitezke, inklinazioa egin dezakeen makina batean.

2D fresaketa eta zulo mota bakoitzak bere atala du, ezarpenekin, balio lehenetsiekin eta ohiko errefusekin, [2D fresaketa-eragiketak](@/guide/operations/operations-2d.md) orrian.

<a id="the-settings-tabs"></a>

## Ezarpen-fitxak

Eragiketa baten orriak fitxetan biltzen ditu ezarpenak. Mota bakoitzak ezarpenak dituen fitxak baino ez ditu erakusten. 2D Contour da salbuespena: haren orria tolesteko taldeen zutabe bakar bat da, goialdean egoera-banda duela (ikus [2D Contour](@/guide/operations/operations-2d.md#2d-contour)).

Fitxak hauek dira:

- **Geometry:** erreminta eta zer moztu. Hautatu aurpegiak, ertzak edo begiztak ikuspegian, eta ezarri euste-muga, offset-a, luzapena eta muga gehigarriak edo irekiak, motak eremu bat duenean. **Source** Selection baliora ezarrita dagoela, **Align WCS (3-2-1)** botoia datum erreferentziak hautatzea onartzen duten motetan baino ez da agertzen (aurpegi lau bat, ertz zuzenen kate bat eta erpin bat edo zulo zilindriko bat). Ardatz birakariko fluxuak, Ardatz birakariko gidatuak, Ardatz anitzeko ingeradak, Hari bidezko ingeradak, Sartze-elektrohigadurak eta Alboko sartze-elektrohigadurak ez dute halako hautapenik onartzen; beraz, ez dute botoirik erakusten.
- **Heights:** lasaiera-altuera, atzeratze-altuera, goiko eta beheko altuerak, eta bakoitza nondik neurtzen den.
- **Passes:** iraganaldi-zabalera, iraganaldi-sakonera, akaberarako uzten den materiala eta motaren berezko estrategia-ezarpenak.
- **Lead in / Lead out:** erreminta nola sartzen den, nola mugitzen den mailen artean eta nola ateratzen den ebaketatik, eta ebaketen arteko loturak.
- **Feeds:** ardatz nagusiaren biraketa-abiadura eta aitzinapen-abiadurak.
- **Machine:** beren makina-funtzio propio bat gidatzen duten mota gutxi batzuetan bakarrik.

Orri bateko aldaketak zain geratzen dira **Apply** edo {{ <icon name="act-generate" /> }} **Generate** sakatu arte. **Close** botoiak eta beste orri batera aldatzeak ere aplikatu egiten dituzte; orriaren menu gehigarriko **Discard edits** aukerak baztertu egiten ditu. Aplikatutako aldaketak Ctrl+Z bidez desegin daitezke (Cmd+Z macOS-en).

Torneaketa mota bakoitzak bere atala du, ezarpenekin, balio lehenetsiekin eta ohiko errefusekin, [Torneaketa-eragiketak](@/guide/operations/operations-turning.md) orrian.

## Klik batek zer hautatzen duen

**Pick** botoiek hautapen-kolore ahul bat dute inaktibo daudenean. Aktibatutako botoiak hautapen-kolore osoa eta ingerada bat erabiltzen ditu. Horrek uneko hautapen-helburua markatzen du. Jarri kurtsorea ikuspegian hautatutako aurpegi, ertz edo izkina baten gainean, Geometry fitxan haren errenkada nabarmentzeko.

Ikuspegitik hautapen bat hartzen duen orri orok (eragiketaren geometria, mugak, loturaren lerrokatzea, pieza-euskarriaren erlazioak, lanaren jatorria) arau berari jarraitzen dio:

- **Aurpegia aurpegi osoa da.** Aurpegi lau batean edo horma kurbatu leun batean edozein lekutan klik eginez gero, osorik hautatzen da, inoiz ez modeloa marrazteko erabiltzen diren triangeluetako bat.
- **Klik batek aurpegi bat hartzen du; klik bikoitzak aurpegi ukitzaileak hartzen ditu.** Klik arrunt batek kurtsorearen azpiko aurpegi bakarra hautatzen du. Klik bikoitzak hartatik tolesturarik gabe jarraitzen duten aurpegiak gehitzen ditu (biribiltze bat eta hark lotzen dituen hormak), lehen klikaren desegite-urrats berean. Face moduaren argibideak hala dio: "Click: one face · Double-click: tangent faces" (klik: aurpegi bat · klik bikoitza: aurpegi ukitzaileak). Laukizko hautapenak elementu bat hartzen du aurpegi lau edo kurbatu bakoitzeko. **Do not touch** aukerak arau berari jarraitzen dio: klik batek aurpegi bat babesten du, eta klik bikoitzak banda ukitzailea babesten du.
- **Ertza modeloaren benetako ertz bat da:** bi aurpegi tolestura batean elkartzen diren lekua, edo xafla baten ertz irekia. Aurpegi baten barruko edo horma leun baten inguruko triangeluen arteko lerroak ezin dira inoiz hautatu.
- **Puntu bat izkina bat da**, modeloaren ertzak elkartzen diren lekuan, edo ertz ireki baten muturra. Aurpegi baten barruko erpina edo ertz biribil batean zeharreko erpina ez da puntu bat.
- **Ikus dezakezuna bakarrik.** Klik batek aurrean dagoen gainazala hartzen du, eta ertz bat edo izkina bat han ikusgai dagoenean bakarrik. Piezaren atzean dagoen ezer ez da haren bidez hautatzen; biratu bista hara iristeko.
- **Orriak eskatzen duena bakarrik.** Elementu baten inguruan, izkinak irabazten dio ertzari eta ertzak aurpegiari, baina orriak onartzen dituen moten artean bakarrik: plano bat aurpegi baten bidez hautatzen da, beraz ez da inoiz ertz batera atxikitzen.

Ertz moduak ertzen arteko aurpegia hautatzen du kurtsorearen azpian ertzik ez dagoenean; Alt+click (Option+click macOS-en) eginez, kate osoaren ordez ertz-segmentu bakar bat hautatzen da. Arau bera betetzen da AI agente batek MCP bidez elementuaren id-aren arabera egiten dituen hautapenetan: klik batek hautatu ezin izango zukeen id bat errefusatu egiten da, eta mezuak id hori izendatzen du.

## Ordena

Eragiketak arakatzaileak zerrendatzen dituen ordenan postprozesatzen dira. Zein ordena aukeratu, eta zergatik, hemen azaltzen da: [Eragiketen ordena](@/guide/check-and-post/order-of-operations.md).

## Ebaketa-errezetak

Ebaketa-errezeta batek ondo ebaki duen eragiketa baten ezarpenak gordetzen ditu, beste geometria batzuetan berriro erabil ditzazun. Eragiketaren mota, haren erreminta, parametro guztiak (sakonerak, iraganaldi-sakonera, aitzinapenak, euste-zubiak, sarrera- eta irteera-mugimenduak, arrapalak) eta indarrean dagoen piezaren materiala biltzen ditu. Errezetak zure errezeta-liburutegian gordetzen dira, ez dokumentuan.

- **Gorde:** egin eskuineko klik eragiketa batean arakatzailean eta aukeratu **Save as Cut Recipe**. Idatzi **Recipe name** eremuan izen bat eta egin klik **Save** botoian. Izena dagoeneko liburutegian badago, galdetu egiten da ebaketa-errezeta hori ordezkatu aurretik.
- **Aplikatu:** egin eskuineko klik **Operations** errenkadan eta aukeratu **Apply Cut Recipe…**. Hautatu ebaketa-errezeta bat, eta egin klik **Apply to Current Pick** botoian, zerrenda ireki aurretik hautatu duzun modeloan edo geometrian eragiketa gehitzeko, edo **Apply to Stock** botoian. Eragiketa berria desegiteko urrats bakarra da, eta haren erremintaren ibilbidea ez da sortzen zuk sortzeko agindu arte.

Errezeta bat errefusatu egiten da, mezuan haren izena aipatuz, haren erreminta dagoeneko dokumentuan ez dagoenean, edo haren materiala indarrean dagoen materiala ez denean; eragiketa berri baten egiaztapen guztiak ere aplikatzen dira. MCP bidez, `save_cut_recipe`, `list_cut_recipes` eta `apply_cut_recipe` komandoek gauza bera egiten dute. Irekitako leihoan, agente baten `save_cut_recipe`, `rename_cut_recipe` edo `delete_cut_recipe` zain geratzen da zuk fitxategia idaztea baimendu arte.

Errezeta hau ez da ur-zorrotadako edo laserreko erreminta baten ebaketa-datuen gauza bera (materialaren eta lodieraren arabera), [Machines](@/guide/check-and-post/machines.md) orrian daudenak.

<a id="generating"></a>

## Sortzea

{{ <icon name="act-generate" /> }} **Generate** botoiak erremintaren ibilbidea kalkulatzen eta egiaztatzen du. Eragiketa bat hiru egoeratako batean egon daiteke (arakatzaileko ikonoak erakusten du):

- {{ <icon name="badge-never" /> }} **Never generated:** ez da inoiz sortu.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** eragiketak oinarri duen zerbait (modeloa, pieza gordina, erreminta, piezaren zero-puntua edo eragiketaren beraren ezarpenak) aldatu egin da sortu zenetik. Sortu berriro.
- {{ <icon name="badge-ok" /> }} **Up to date:** cachean dagoen erremintaren ibilbidea bat dator bere sarrera-datuekin.

Mahaigaineko aplikazioan, erremintaren ibilbidea atzeko planoan sortzen da. Sortzen ari den bitartean, bista-leihoaren goiko erdialdean txartel batek **Sortzea** erakusten du, eragiketaren izenarekin, "(2 of 5)" eragiketa gehiago beren txandaren zain daudenean, exekutatzen daraman segundo kopurua, aurrerapen-barra bat eta **Cancel generation** botoia. Txartela desagertu egiten da erremintaren ibilbidea iristen denean, sortzea errefusatzen denean (arrazoia **Issues** txartelean geratzen da), edo zuk bertan behera uzten duzunean. Bertan behera uzteak erremintaren ibilbide zaharra mantentzen du eta zain dauden eragiketak baztertzen ditu.

Bitartean leihoa erabilgarri dago: bista bira dezakezu, hautatu eta editatu. Eragiketa sortzen ari den bitartean editatzen, desegiten edo ezabatzen baduzu, haren emaitza baztertu egiten da eta mezu batek berriro sortzeko eskatzen dizu; hala, emaitza zahar batek ez ditu inoiz ezarpen berriagoak gainidazten. **Regenerate all stale** aginduak atzeko planoko prozesu eta aurrerapen-txartel berak erabiltzen ditu. Sorta osoa desegin daitekeen urrats bakar gisa aplikatzen da. **Cancel generation** botoiak sorta gelditzen du, erremintaren ibilbide zaharrak ordezkatu gabe. Bitartean abiarazten duzun Generate bakar bat sorta amaitu arte geratzen da zain.

CamCraft-ek eragiketa baten zati baterako ibilbide segurua kalkulatu ezin duenean {{ <icon name="badge-warning" /> }}, ez dizu ibilbide partzialik edo asmaturik ematen: sortzea gelditu egiten da, akatsa duen ezarpena edo geometria izendatzen duen mezu batekin. Egiaztapenek ez-seguru gisa markatzen dituzten mugimenduak bista-leihoan markatzen dira, eta leku bat izendatzen duen mezu batean klik egin daiteke leku hori enkoadratzeko.

### Failed egoera, aurrerapena eta Cancel

Errefusatutako sortze batek laugarren egoera bat ematen du, **Failed**: eragiketak arrazoia eta lekua gordetzen ditu, arrazoia eragiketaren egoera erakusten duen lekuan erakusten du, eta ez da inoiz postprozesatzen. Egoera hori zerk kentzen duen jakiteko, ikus [Errefusatze bat irakurtzea](@/guide/reference/refusals.md).

Lan bat exekutatzen ari den bitartean, eragiketaren orriak eta aurrerapen-txartelak zenbat aurreratu den erakusten dute. 3D eragiketa batek ehuneko bat erakusten du, edo "step 7", urratsak bakarrik zenbatzen direnean. 2D eragiketa batek ez du ehunekorik erakusten: bistaren goialdeko txartelak eragiketa, exekutatzen daraman segundo kopurua eta barra huts bat erakusten ditu, eta eragiketaren orriko egoera-lerroak "Generating" besterik ez du esaten. Barra betetzen da, eta ehuneko bat agertzen da, sortzaileak guztizkoa ezagutzen duenean bakarrik. Ehunekoa ez da inoiz atzera egiten, eta 100 % erremintaren ibilbidea iristen denean bakarrik adierazten du.

Gainjarritako paneleko **Cancel generation** botoiak prozesua bere hurrengo egiaztapenean gelditzen du. Bertan behera utzitako lan batek ez du erremintaren ibilbiderik ez historia-sarrerarik idazten; beraz, erremintaren ibilbidea inoiz sortu ez zaion eragiketa bat hala geratzen da, eta erremintaren ibilbide zahar batek bere egoera mantentzen du, eguneratua edo zaharkitua. Bertan behera uzteak ilaran zain dauden lanak eta Regenerate All txanda bat ere garbitzen ditu. 2D sortzaile bat bere bi egiaztapenetan bakarrik gelditzen da: bigarrenaren ondoren bertan behera uzteak emaitza baztertzen du, baina kalkulua atzeko planoan amai daiteke. Eragiketa baten arazo irekiak, huts egin duen batenak barne, [Issues txartelean](@/guide/getting-started/first-run.md) ere agertzen dira.

<a id="checking"></a>

## Egiaztatzea

- {{ <icon name="act-show-paths" /> }} **Paths** botoiak ({{ <icon name="act-hide-paths" /> }} ezkutatuta daudenean) cachean dauden erremintaren ibilbide guztiak aldi berean erakusten ditu.
- {{ <icon name="act-simulate" /> }} **Simulate** botoiak programa pieza gordinaren gainean erreproduzitzen du. Bistaren behealdeko erreprodukzio-txartelak atzera, erreproduzitu edo pausatu eta aurrera botoiak ditu, eragiketa bakoitzeko segmentu izendun bat duen denbora-lerro bat, denbora, abiadura eta **Stop**, simulaziotik ateratzen dena. Egin klik edo arrastatu denbora-lerroan erreprodukzio-burua mugitzeko; egin klik eragiketa baten izenean haren hasierara joateko. Eduki sagua denbora-lerroaren eragiketa baten zatiaren gainean haren izena, denbora, eta hasiera eta amaiera irakurtzeko. Eragiketa guztien denborak batuta guztizko denbora ematen dute. Denbora-lerroak ez ditu zenbatzen erreminta-aldaketak, pausak edo lotura-aldaketak. Simulazio-denborak dira: makinaren abiadurak erabiltzen dituzte, eta eragiketa baterako abiadura handiko desplazamendua eragiketa horretan zenbatzen da. Erreminten zerrendako, eragiketaren orriko, lotura-orriko eta MCP-ko estimazioetatik desberdinak dira; horiek eragiketa bakoitzaren ibilbidea 100 mm/s-ko desplazamendu azkarrarekin zenbatzen dute eta 20 s gehitzen dituzte erreminta-aldaketa bakoitzeko. Leihoa txartelarentzat txikiegia denean, Pause eta Stop bistaren beheko eskuinaldeko zerrenda txiki batean geratzen dira. **Next op** (Page Down) eta **Previous op** (Page Up) botoiek erreprodukzioa eragiketa baten hasieran pausatzen dute, aurreko eragiketek uzten duten materialarekin. Irakurketak eragiketa eta ebaketa egiten ari den erreminta izendatzen ditu, haren T zenbakiarekin. Denbora-lerroko marka mehe batek erreminta-aldaketa bakoitza erakusten du, eta segmentu bakoitzaren argibideak bere eragiketaren T zenbakia ematen du. Leihoa erreprodukzio-kontroletarako txikiegia denean, bistaren beheko eskuinaldeko zerrenda txiki batek **Pause** (edo **Play**) eta **Stop** mantentzen ditu, erreprodukzioa beti geldi dezazun.
- {{ <icon name="tree-stock" /> }} **Deviate** botoiak mekanizatutako pieza gordina modeloarekin alderatzen du, eta koloreztatu egiten du non geratu den materiala eta non ebaki duen programak piezaren barrura. **Frame rest** eta **Frame gouge** botoiek kasu bakoitzeko lekurik txarrenera eramaten dute bista.

Ardatz anitzeko motek, Probe, Plasma Profile, Waterjet Profile, Laser Profile eta EDM motek (Wire Contour, Sinker Burn, Sinker Side Burn) beren erreferentzia dute bakoitzak, ezarpenekin, lehenetsitako balioekin eta ohiko errefusatzeekin: [Ardatz anitzeko eragiketak](@/guide/multi-axis/operations-multiaxis.md), [Zundaketa](@/guide/operations/operations-probing.md), [Plasma bidezko ebaketa](@/guide/operations/operations-plasma.md), [Ur-zorrotada bidezko ebaketa](@/guide/operations/operations-waterjet.md), [Laser bidezko ebaketa](@/guide/operations/operations-laser.md) eta [Hari bidezko eta sartze bidezko EDM](@/guide/operations/operations-edm.md).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
