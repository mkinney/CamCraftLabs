+++
title = "Ohiko lan-fluxuak"
description = "Zereginetarako errezetak, bloke baten aurpegiketatik beste makina baterako berriro post-prozesatzeraino."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Nola egin azaltzen duten errezeta laburrak, bat zeregin bakoitzeko. Ez dira erreferentzia-dokumentazioa: bakoitzak pantaila sakonki azaltzen duen orrirako esteka du. Errezeta guztiak modu berean amaitzen dira: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, eta gero {{ <icon name="act-post" /> }} **Post**; azken horrek, zerbait segurua ez bada, uko egiten dio eta arazoa duena izenez aipatzen du (ikus [Ukapen bat irakurtzea](@/guide/reference/refusals.md)). Post-prozesatzea ondo pasatzea ez da bermea; irakurri programa eta egin hutsean proba bat (dry run) ([Post-prozesatzea](@/guide/check-and-post/posting.md)).

Errezetek adibide-pieza bakarra erabiltzen dute: biltegiko `testdata/models/Milling-test.step`, STEP eredu txiki bat. Zure edozein STEP piezak berdin balio du.

Errezeta guztiak berdin hasten dira: {{ <icon name="folder-open" /> }} **Model** pieza inportatzeko, {{ <icon name="tree-stock" /> }} **Stock** blokea deskribatzeko, {{ <icon name="tree-wcs" /> }} **Origin** piezaren zero-puntua kokatzeko, eta {{ <icon name="tools" /> }} **Tools** > **New tool…** ebaketa-erremintak sortzeko ([Lehen exekuzioa](@/guide/getting-started/first-run.md)).

## Egin lehengaiaren goialdearen aurpegiketa

1. **Stock** orrian, aukeratu Box, eta erabili **Fit to Models**, blokeak pieza estal dezan. Fit to Models aukerak, lehenik, orrian zirriborratu dituzun lehengaiaren ardatza, forma, kokapena eta biraketa aplikatzen ditu; beraz, ez duzu aurretik Apply sakatu beharrik. Kaxaren aurpegi bakoitzak bere soberakina du: eman goiko aldeari aurpegiketan kendu nahi duzun material gehigarria.
2. Sortu fresa lau bat edo aurpegiketa-fresa bat **Tools** > **New tool…** bidez, nahi duzun pasada-zabalera baino handiagoa.
3. Gehitu **Face** **2D** fitxan. Lehengaiaren goialdetik piezaren goialderaino ebakitzen du, 0.5 mm-ko urratsetan; ebaketa hori aldatzeko, erabili **Cut Z** eta, **Levels** atalean, **Stepdown**, **Heights** fitxan. **Passes** fitxan, ezarri **Stepover (Y spacing)**.
4. Sakatu **Generate**, eta gero **Simulate**: erremintak lehengaiaren goialde osoa garbitu behar du. **Deviate** aukerak geratzen den edozein material erakusten du.

Gehiago: [Eragiketak](@/guide/operations/_index.md).

## Elkarzutu bloke bat bi konfiguraziotan

1. Prestatu lehen aldea goian bezala: **Face**, eta gero **Contour** kanpoaldearen inguruan, azken pasadarako gorde nahi duzun lehengaia utziz.
2. Setup > **Setups** > **New setup**, **Carry stock and WCS over** markatuta. Konfigurazio berria lehenengoaren lehengaiaren eta piezaren zero-puntuaren kopia batetik abiatzen da.
3. Kokatu berriro lehengaia eta piezaren zero-puntua, iraulitako blokea deskribatzeko (konfigurazioaren Settings orrian dago lerrokatzea, **Flip over X** bezalako iraulketak barne).
4. Konfigurazio berriaren Settings orrian, ezarri lehengaiaren iturburu gisa lehen konfigurazioak uzten duena, egiaztapenak aurpegiketa eta profila egindako blokea ikus dezan.
5. Gehitu **Face** azken lodieraraino. **Generate**, **Simulate**.
6. **Post** aukerak konfigurazio bakoitzaren programa idazten du. CamCraft-ek ez du onartzen egiaztatu ezin duen aurreko konfiguraziotik ekarritako lehengairik, adibidez makina desberdinetako konfigurazioen artean.

Gehiago: [Konfigurazioak](@/guide/set-up/setups.md).

## Egin 2D pieza baten hutsunea eta ingerada

1. Inportatu STEP eredua eta ezarri lehengaia goian bezala.
2. Gehitu **Pocket** **2D** fitxan. **Geometry** fitxan, hautatu leiho grafikoan hutsunearen hondoko aurpegia edo haren begizta (klik batek aurpegi osoa hautatzen du).
3. **Heights** fitxan, ezarri **Bottom Z** hutsunearen hondoan, eta ezarri **Stepdown**, **Levels** atalean. **Passes** fitxan, ezarri **Stepover** eta **Stock to leave**, arbastatzeak akabera-pasada baterako materiala utz dezan.
4. Sakatu **Generate**. Gehitu bigarren **Pocket** bat edo **Contour** bat geometria berean, **Stock to leave** zero balioan duela, akabera-pasadarako, eta **Contour** kanpoaldearen inguruan era berean. Erreminta bakarreko horma-akaberarako, **Finish in this operation** ere aktiba dezakezu **2D Contour** eragiketan (**Passes** -> **Finish allowance**, **Finishing passes** eta **Spring passes**), bigarren eragiketa bat gehitu beharrean; mantendu arbastatzeko eta akaberako eragiketak bereizita beste erreminta bat, beste sarrera-estrategia bat edo **Pocket** akabera-pasada bereizi bat behar duzun bakoitzean.
5. **Simulate** eta **Deviate**; **Frame gouge** eta **Frame rest** botoiek bista puntu txarrenetara eramaten dute.

## Zulo-eredu baten zulaketa eta hariztatzeko ardatzarekin hariztatzea

1. Gehitu **Drill** **Drill** fitxan. Sakatu **Detect holes** ereduko zuloak aurkitzeko, edo hautatu zuloak zuk zeuk: sakatu **Pick holes** Geometry fitxan, gero egin klik bistan zulo baten horman edo ertz biribilean zuloa gehitzeko, eta egin klik zerrendako zulo batean hura kentzeko. Hautaketa bakoitza desegite-urrats bat da. Klikek Models hautapen-modu lehenetsian funtzionatzen dute, eta klik bikoitzaren bigarren klikak ez du zuloa berriro kentzen. Sakatu **Stop picking holes** amaitutakoan. Mandrinaketa- eta hari-eragiketek (Bore eta Thread) botoi bera dute; MCP bidez, `add_picked_hole` eta `remove_picked_hole` komandoek gauza bera egiten dute.
2. Aukeratu zikloa (**Cycle**): zentratzea, zulaketa, etenkako zulaketa, zulaketa sakona edo hariztatzeko ardatzarekin hariztatzea. Etenkako zulaketarako, ezarri **Peck depth**.
3. Gehitu eragiketa bat erreminta bakoitzeko: lehenik zentratzeko barauts bat, gero barautsa, eta gero hariztatzeko ardatz bat (edo **Thread** eragiketa bat **2D** fitxan, haria fresatzeko).
4. **Generate** bakoitza, **Simulate**, eta **Post**. Hariztatze zurrunak hura onartzen duela adierazten duen makina behar du; hori ez duen makina errefusatu egiten da, eta mezuak makinaren izena aipatzen du.

## Alakatu ertzak eta bizarrak kendu

1. Gehitu **Chamfer** **2D** fitxan hautatzen dituzun ertzetarako, edo **Deburr** **3D** fitxan ertz guztiak kamusteko.
2. Erabili alaka-erreminta bat edo fresa esferiko txiki bat; ezarri haren neurria **Tools** atalean.
3. **Generate**, eta gero **Deviate**, ertz-kamustea ereduarekin alderatzeko.

## Gainazal baten 3D arbastaketa eta akabera

1. Gehitu **Adaptive** **2D** fitxan, edo 3D arbastatze-estrategia bat **3D Pocket** atalean, **Passes** fitxako **Stock to leave** ezarrita akaberarako.
2. Gehitu **3D Finish** eta aukeratu estrategia bat (paraleloa, fresa esferikoaren iraganaldien arteko gandorrarena, ur-lerroa, barne-izkinei jarraitzen diena eta beste batzuk). Erabili fresa esferiko bat.
3. Aurreko erremintak utzitako materiala mekanizatzeko, erabili arbastatze-eragiketako **Rest roughing** ezarpena, aurreko eragiketak utzi duenaren gainean lan egin dezan.
4. **Generate** bakoitza, **Simulate**, **Deviate**: begiratu lehenik erremintak piezan nahi gabe egindako ebaketarik dagoen, eta bigarrenik piezan kendu gabe geratu den materialik dagoen.

## Torneatu pieza sinple bat tornu batean

1. Sakatu zinta-fitxen ondoko makina-moduaren botoia eta aukeratu **Turning**. Orain zintak **Turn** fitxa dauka.
2. Ezarri lehengaia zilindro gisa, eta piezaren zero-puntua platerean edo aurpegian.
3. Gehitu **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** eta **Part**, ordena horretan, bakoitza bere erremintarekin.
4. **Generate** bakoitza ordenan, **Simulate**, eta gero **Post** Fanuc Lathe postprozesadorearekin.

## Egin xafla-pieza baten ebaketa

Router batean: jarraitu [Zure lehen router-pieza](@/guide/getting-started/first-router-part.md) orriko urratsez urratseko azalpen osoa (Sienci AltMill 4x4, grblHAL, `G54` izkina, `Drill`, `2D Pocket` eta `2D Contour`, pieza lotuta eusten duten material-zubi txikiekin — **Tab count**, **Tab width** eta **Tab height**, **Passes** fitxan —, eta lantegiko RichAuto DSP A11 router-ari buruzko oharrak).

Plasma-mahai batean: sakatu makina-moduaren botoia eta aukeratu **Plasma cutting**, gehitu **Plasma Profile** bat, eta ezarri **Compensation** eta **Direction** haren orrian. Sortu plasma-zuziaren erreminta **Kerf width** balioarekin; **Pierce height** eragiketaren orrian dago.

**Simulate** eta **Post**, ohi bezala.

## Postprozesatu berriro lan bat beste makina baterako

1. Ireki konfigurazioaren **Machine** orria eta **Load machine (.mch)**, edo aukeratu beste makina bat, eta gero aukeratu haren postprozesadorea **Post** orrian.
2. Sortu berriro zaharkitutako eragiketak (**Regenerate all stale**, edo **Generate** bakoitzean).
3. **Post**. Irakurri zer errefusatzen den: makinaren muga dela-eta egindako errefusatze-mezuak ardatza edo ezarpena eta muga aipatzen ditu. Zuzendu konfigurazioa, ez muga.

## Erabili erreminta-liburutegia

**Tools** atalak liburutegi bat esporta dezake (**Export library…**), eta **Import library…** aukerak bat berriro irakurtzen du; horrela, erremintak lan batetik bestera berrerabiltzen dira.

## Gorde panelen antolaketa bat

Ireki **View > Panels > Panel setups...** panelak antolatu ondoren. Idatzi izen bat eta aukeratu **Save current setup**. Aukeratu gordetako antolaketa baten ondoko **Load** hura berrezartzeko, edo **Delete** hura kentzeko. **Reset layout** aukerak antolaketa lehenetsira itzultzen du.

Gordetako antolaketak irekitako panelak, zatiketen neurriak, fitxen ordena, fitxa aktiboak, tolestutako panelak eta leiho mugikorren kokapenak gordetzen ditu.

Ez duzu gordetako konfiguraziorik behar panelak jarri dituzun lekuan mantentzeko. CamCraft ixten denean, une horretako antolaketa gordetzen du, eta hurrengo abioa harekin irekitzen da: ezkerrera, Browser-aren azpira, eraman duzun Properties panela han dago oraindik. **Open with the panels as they were at the last close** lehenespenez aktibatuta dago. Desaktibatu diseinu lehenetsiarekin abiatzeko. Itxi aurretik berrezartzen baduzu (**Reset layout**, edo **Reset to default** leiho honetan), hurrengo abioan diseinu lehenetsia izango duzu. Azken itxierako antolaketa ezin bada irakurri, gorde edo kargatu duzun azken konfigurazioa erabiltzen da, bestela diseinu lehenetsia, eta egoera-barrak zergatia esaten du.

Panelen konfigurazioak aplikazioaren ezarpenak dira, `panel-setups.json` fitxategian, proiektutik bereizita. Antolaketa bat kargatzeak bistaren egoera aldatzen du, eta ez da desegite-historian sartzen.

## Oraindik ez

Beste sistema batetik erreminta-liburutegi bat inportatzea eta router-makinaren modu bat ez dira hemen deskribatzen (pieza lotuta eusten duten material-zubi txikiek gaur funtzionatzen dute fresatzeko makinaren Contour eragiketan), oraindik ez baitaude `main` adarrean.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
