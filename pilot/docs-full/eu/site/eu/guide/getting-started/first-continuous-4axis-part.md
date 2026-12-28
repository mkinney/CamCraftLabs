+++
title = "Zure lehen 4 ardatzeko programa jarraitua"
description = "Prestatu, postprozesatu eta probatu hutsean Rotary Parallel programa bat Tormach 770MX makinan eta microARC 4 mahaian, A ardatza aitzinapen-mugimenduetan biratzen dela."
weight = 7
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Gida honek lan txiki bat hasieratik amaierara egiten du **Tormach 770MX** batean, **microARC 4** plater zatitzailearekin (mahai birakaria): Rotary Parallel iraganaldi bat barra biribil baten luzeran. Lana 4 ardatzeko lan *jarraitua* da: A ardatza eragiketaren barruan biratzen da, eta aitzinapen-mugimendu batzuetan X, Y eta Z ardatzekin batera biratzen da. Lan *indexaturako*, non A ebaketa bakoitzaren aurretik gelditzen den, ikus [Zure lehen 4 ardatzeko pieza](@/guide/getting-started/first-4axis-part.md).

**Egin programa honen airezko ebaketa (materialik ukitu gabeko proba) harekin barra bat ebaki aurretik.** Gidak PathPilot simulagailuko exekuzio bat eta platerean barrarik gabeko airezko ebaketa bat egiten ditu, eta orduan bakarrik ebaketa bat. Bi exekuzio horiek programa jarraitu batek lehenik frogatu behar duena frogatzen dute: kontrolak A hitzak, `G93` aitzinapenak eta `G94` modurako itzulera postprozesatzaileak idatzi dituen bezala irakurtzen dituela.

Barra modeloa baino harago luzatzen da, plateraren atzaparretaraino. Horregatik, Rotary Parallel eragiketak modeloaren plater aldeko muturreko aurpegia utzi egiten du: aurpegi horretan behera egindako iraganaldi bat barra zeharkatuko lukeen ebaketa bat izango litzateke. Ikus [Plater aldeko muturreko aurpegia](#the-chuck-side-end-face).

`tormach.cps` fitxategiaren irteera jarraitua PathPilot simulagailuan egindako lau proba-mugimendutatik abiatuta idatzi zen. Oraindik ez da programa osorik exekutatu, ez simulagailuan ez makina batean.

`tormach-770mx-microarc4.mch` makina-fitxategia eta `tormach.cps` postprozesatzailea behar dituzu. Biak CamCraft-ekin batera datoz, `Tormach 770MX + microARC 4` makina eta `Tormach PathPilot` postprozesatzaile gisa.

Biltegiko fitxategi osagarriak:

- `examples/first-continuous-4axis-part.camproj`: amaitutako proiektua.
- `examples/models/first-continuous-4axis-part.obj`: modeloa.
- `examples/first-continuous-4axis-part.nc`: proiektuak postprozesatzen duen programa. Orri honetako G kodearen zati bakoitza fitxategi honetatik kopiatuta dago.

Ireki proiektua aplikazioan **Open** erabiliz, edo postprozesatu [komando-lerrotik](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Urratsez urratseko azalpen honek platera mahaiaren ezkerraldean jartzen du. Ardatz birakaria eskuinaldean badago, ikusi [Ardatz birakaria mahaiaren eskuinaldean](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Lana eta barraren lotzea

Pieza gordina 3/4 in-ko barra biribil bat da, microARC 4 platerean, 2 in atzaparretatik kanpo dituela. Modeloa zilindro soil bat da, 0.680 in diametrokoa eta 1.25 in luzekoa, barraren mutur librean. Eragiketa bakar batek, 1/8 in-ko punta esferikoko fresa batekin egindako Rotary Parallel iraganaldi batek, modeloaren akabera egiten du.

![Barraren alboko eta muturreko bistak platerean: G54 X0 muturreko aurpegi librean, Y0 eta Z0 A-ren erdiko lerroan, eta modeloa lerro etenez marraztutako ingerada gisa.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Barraren ardatza X ardatza da, microARC 4 X-ren inguruan biratzen delako. G54 lanaren zero-puntua (work offset) barraren mutur librean dago, A-ren erdiko lerroan.

## Makina, postprozesatzailea eta unitatea

1. **Muntatu makina.** Arakatzailean, egin klik **Machine** errenkadan. **Library** zerrendan, hautatu `Tormach 770MX + microARC 4`.
2. **Hautatu postprozesatzailea.** Arakatzailean, egin klik **Post** errenkadan eta hautatu `Tormach PathPilot` zerrendan.
3. **Ezarri unitatea.** Orri berean, **Program units** errenkadan, aukeratu **Inches**. CNC programa hau `G20` kodearekin hasten da.

Makina-fitxategiak lau gauza adierazten ditu A ardatzari buruz. Alderatu bakoitza zure makinarekin programa batez fidatu aurretik:

| Makina-fitxategian | Balioa | Zerk erabiltzen duen |
|---|---|---|
| X-ren inguruko ardatz birakari bat | `axis` 1, 0, 0 | Eragiketak doitutako ardatzak lerro honetan egon behar du. Postprozesatutako letra A da. |
| A-ren ibiltartea | Adierazi gabe | Aplikazioarekin datorren fitxategiak A-ren zenbaketa jarraitua onartzen du. Ez du A-ren posizio-mugarik ematen, ez makina-egiaztapenerako, ez postprozesatzailerako. |
| `nose_to_axis` | 10.6 (hazbete) | [Indexatzeko biraketaren egiaztapena](@/guide/multi-axis/checks.md). Ardatz nagusiaren muturretik A-ren erdiko lerrora dagoen katalogoko distantzia da, Z goreneko posizioan dagoela. |
| A `max_normal_speed` | 360 (gradu minutuko) | Postprozesatzaileak A-ren biraketa bakoitza abiadura horretara mugatzen du. A-ren abiadurarik ez duen makina-fitxategia ez da onartzen. |

A-ren 360 gradu minutuko abiadura PathPilot simulagailuak proba-mugimenduetan erabili zuena da. Ez da Tormach-ek emandako datu bat. A-ren ibiltartea adierazi gabe dago, bai aplikazioarekin datorren fitxategian, bai adibideko proiektu honetan. Honek ez ditu egiaztatzen PathPilot-en ezarpenak, ezta makinaren kableak eta pieza-euskarriak ere. Zure makinak beste balio batzuk baditu, editatu makina-fitxategiaren kopia bat: ikus [Makina motak](@/guide/check-and-post/machines.md).

## Modeloa, pieza gordina eta piezaren zero-puntua

1. **Inportatu modeloa.** Aukeratu **File** > **Import model…** eta hautatu `examples/models/first-continuous-4axis-part.obj`. OBJ fitxategi batek ez du unitaterik, eta CamCraft-ek haren zenbakiak milimetrotzat irakurtzen ditu. Modeloaren ardatza X ardatza da. Haren mutur librea X 0 puntuan dago, eta ardatza Y 0, Z 0 puntutik igarotzen da.
2. **Ezarri pieza gordina.** Ireki **Setup** taldearen menua (egin klik haren izenean, botoien azpian) eta aukeratu {{ <icon name="tree-stock" /> }} **Stock**. Aukeratu **Box** eta **Fixed size**. Idatzi **Length (X)** 2, **Width (Y)** 0.75 eta **Height (Z)** 0.75, eta gero, **Position and rotation** atalean, **X center** -1, **Y center** 0 eta **Z bottom** -0.375. Balio bakoitza eremutik irtetean aplikatzen da. Kutxa atzaparretatik kanpo dagoen 2 in-ko barra zatia da. Cylinder motako pieza gordina beti Z-ren norabidean dago zutik; beraz, ezin da X-ren norabideko barra bat izan.
3. **Egiaztatu lanaren zero-puntua (work offset).** Egin klik {{ <icon name="tree-wcs" /> }} **Origin** botoian. Utzi **X origin**, **Y origin** eta **Z origin** 0 balioan.

Ez diozu CamCraft-i esaten ardatz birakaria non dagoen. Eragiketa birakari batek modelotik doitzen du biraketa-ardatza, eta ardatz horrek makinaren A ardatzaren lerroan egon behar du. Gero, postprozesatzaileak puntu bakoitza lanaren zero-puntuaren inguruan biratzen du. Beraz, G54 Y0 eta Z0 mahaiaren biraketa-lerroan egon behar dira. Makinan:

- Ezarri G54 X0 barraren mutur libreko aurpegian.
- Aurkitu A-ren erdiko lerroa Y-n: neurtu erloju-konparagailuz platerean dagoen barra biribil baten bi aldeak eta hartu erdiko puntua. Ezarri G54 Y0 hor.
- Aurkitu A-ren erdiko lerroa Z-n: ukitu barraren goiko aldea eta kendu haren erradioa, 0.375 in. Ezarri G54 Z0 hor. Z0 barraren erdigunea da, ez haren goiko aldea.
- Egiaztatu: biratu A 180 gradu eta neurtu barra berriro erloju-konparagailuz. Bi irakurketak desberdinak badira, barra ez da zentratuta biratzen platerean, eta aldearen erdia zure erdiko lerroaren errorea da.
- Ezarri A 0 balioan nahi duzun lekuan. Lan honek ez du angelu jakin bat behar duen elementurik, baina programaren lehen A mugimendua absolutua da.

## Erreminta

Erabili 1/8 in-ko punta esferikoko fresa bat. Haren punta biribilduak iraganaldiaren ukipen-puntu erradialei jarraitzen die. Rotary Parallel eragiketak fresa lau batekin edo fresaketa-erreminta toriko batekin (bull nose) ere planifikatzen du, baina halako programa bat ezin da oraindik postprozesatu: uzten duen materiala ez da neurtzen. Ebaki nahi duzun pieza baterako, erabili punta esferikoko erreminta.

Egin klik {{ <icon name="tools" /> }} **Tools** botoian, eta gero **New...** eta **New tool…** aukeretan. Ezarri **Type** eremuan **Ball nose** eta idatzi balio hauek:

| Eremua | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Aitzinapena (in/min) | 8 |

Aukeratu **Add tool**. Proiektu honetako abiadura eta aitzinapenak adibidearen zenbakiak dira. Ez dira gomendio bat zure makina, erreminta edo materialerako.

Ildaska barraren erradioa (0.375 in) baino luzeagoa da, erreminta muturreko aurpegi librean behera A-ren erdiko lerroraino jaisten delako. Ikus [Egiaztatu](#check-it).

## Eragiketa

Gehitu {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** eragiketa bat zintaren **Multi-axis** taldetik. Ezarri haren **Tool** eremuan `BN 1/8`, punta esferikoko fresa, eta **Source** eremuan modeloa, `first-continuous-4axis-part`. Egin klik **Rename** botoian, idatzi `Journal` eta aukeratu **Apply name**. Gero, ezarri balio hauek:

| Fitxa | Ezarpena | Balioa |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (desaktibatu **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | aktibatuta |

Egin klik {{ <icon name="act-generate" /> }} **Generate** botoian.

Puntu hauek zenbakiak azaltzen dituzte:

- **Segurtasun-distantzia erradio bat da.** Rotary Parallel eragiketak **Clearance Z** balioa barraren ardatzetik neurtutako distantzia gisa irakurtzen du. 0.875 in barraren azaletik 1/2 in kanpora dago. Erreminta erradio horretaraino ateratzen da A bi iraganaldiren artean biratu aurretik.
- **Goiko eta beheko mugek barra osoa hartzen dute.** **Bottom Z** erremintak barra, dagoen bezala, ukitzen duen punturik baxuena da. -0.375 balioan, iraganaldiek barra osoa inguratzen dute. Ardatzaren gainetik dagoen Bottom Z batek barraren goiko arkura mugatzen du ebaketa.
- **Tolerantzia eta iraganaldi-zabalera handiak dira.** Lehen exekuziorako programa laburra izaten laguntzen dute (2871 lerro). Ez dute gainazal onik ematen.

Puntu hauek beste eragiketa jarraituak bereizten dituzte:

- **Rotary Contour** eragiketak bere ardatzaren gainean zutik dagoen barra baten inguruan eraztunak ebakitzen ditu. Ez du onartzen X-ren norabidean etzanda dagoen barra bat, eta Rotary Parallel eragiketara bidaltzen du.
- **Rotary Offset** eragiketak barraren inguruko eraztunetan arbastatzen du. Ebakitzen duen maila bakoitzak A-ren bi bira behar ditu. Aplikazioarekin datorren makina-fitxategiak orain A-ren zenbaketa jarraitua onartzen du; beraz, lehengo -360..360 ibiltarteagatiko ukoa ez da jada aplikatzen. Gida honek Rotary Parallel erabiltzen du bere akabera-iraganaldirako. Hemen ez da Rotary Offset eragiketaren makina-exekuziorik egiaztatu.
- Eragiketa bakar batek ere ez du marrazki bat (testua edo arteka-eredu bat) zilindro baten inguruan biltzen. Ikus [4 ardatzeko lan jarraitua](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Egiaztatu

Egin klik {{ <icon name="act-show-paths" /> }} **Paths** botoian eta begiratu erremintaren ibilbidea. Beheko irudiak postprozesatutako programaren mugimendu bakoitza erakusten du, X barraren luzeran eta A angelua orrian gora.

![Programaren mugimendu bakoitza, zabalduta: aitzinapen-iraganaldiak barraren luzeran doaz A angelu batean, A biratzen dute muturreko aurpegi librean zehar, eta beste angelu batean itzultzen dira; plater aldeko muturrean mugimendu azkarrak daude.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Aitzinapen-mugimenduek iraganaldiak egiten dituzte barraren luzeran. Iraganaldi bat barraren luzeran doa A angelu batean. Mutur librean modeloaren muturretik harago joaten da, A biratzen du muturreko aurpegian zehar, eta beste angelu batean itzultzen da. Plater aldeko muturrean erreminta X-1.25 posizioan gelditzen da, segurtasun-erradioraino ateratzen da, han A biratzen du mugimendu azkarren bidez urrats txikietan, eta berriro sartzen da.

**Muturreko aurpegi librea.** Mutur librean iraganaldiak modeloa baino 1/16 in (erremintaren erradioa) harago joaten dira, eta han erreminta muturreko aurpegian behera A-ren erdiko lerroraino jaisten da: programak aitzinapen-mugimenduak ditu X0.0625 posizioan, Z 0 azpitik dela. Hor erreminta airean dabil, materialik ebaki gabe, pieza gordina X0 puntuan amaitzen delako.

<a id="the-chuck-side-end-face"></a>

### Plater aldeko muturreko aurpegia

Plateraren aldeko muturrean, pieza gordinak 3/4 in gehiago jarraitzen du eredutik haratago, atzaparren barrura. Mutur-aurpegi horretan behera egindako iraganaldi bat 1/8 in zabaleko arteka bat izango litzateke, barraren azaletik erdiraino, eta pieza barratik askatu egingo litzateke. Rotary Parallel eragiketak pieza gordina irakurtzen du eta mutur-aurpegi hori ukitu gabe uzten du. Programak ez du X-1.25 puntutik haratago aitzinapen-mugimendurik, eta X-1.25 puntuan erreminta ereduaren erradioan geratzen da. Eragiketak ohar batean adierazten du hori, milimetrotan:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Araua hau da. Pieza gordinak ereduaren mutur batetik haratago erreminta-diametro bat baino gehiago jarraitzen duenean, bolaren zentroa ez da ereduaren mutur horretatik haratago joaten. Bolaren erdia muturretik haratago doa, eta han ebaketa ez da ereduaren gainazala baino sakonagoa. Pieza gordina ereduarekin batera amaitzen denean, edo erreminta-diametro bat edo gutxiago jarraitzen duenean, mutur-aurpegia ardatz-lerroraino ebakitzen da, mutur askean bezala.

Eragiketak bigarren ohar bat du. Dio iraganaldiak barraren inguru osoan doazela, eta, beraz, makinak pieza A-ren bira oso batean biratu behar duela:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft-ek zuk ezarritako pieza gordina baino ez du ezagutzen. Eman pieza gordinari atzaparretatik kanpo dagoen barraren luzera. Pieza gordina eredua amaitzen den lekuan amaitzen bada, CamCraft-ek han airea dagoela ulertzen du, eta programak barra alderik alde ebakitzen du.

Postprozesatzean, CamCraft-ek egiaztapen hauek ere egiten ditu:

- **Makinaren egiaztapena.** Makina-fitxategi batek A-ren ibiltartea adierazten badu, A angelu bakoitzak ibiltarte horren barruan egon behar du. Banatzen den fitxategiak eta adibide honek ez dute A-ren ibiltarterik adierazten; beraz, egiaztapen honek ez du A-ren posizio-mugarik ematen.
- **Egiaztapen erradiala.** Eragiketa sortzen denean, ebakitzailea ereduarekin alderatzen da, piezan nahi gabeko ebaketarik egiten ote duen ikusteko.

Pieza gordinaren bistaratzeak material-kentzea erakuts dezake pieza biratzen den bitartean. Pieza gordinaren epaiak ez du ardatz birakariko programarik ebaluatzen. {{ <icon name="act-simulate" /> }} **Simulate** bidez lortutako irudi bat ez da piezan nahi gabe egindako ebaketen egiaztapena. **Deviate** aukerak eta postprozesatzearen emaitzak jakinarazten dute pieza gordina ez dela ebaluatu. Postprozesatzearen emaitza honela hasten da:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Horrek adierazten du pieza gordina ez dela ebaluatu. Ez du esan nahi egiaztapena gainditu denik. Programa postprozesatu egiten da, hala ere. Ikus [Egiaztapenak](@/guide/multi-axis/checks.md).

## Postprozesatu programa

Sakatu {{ <icon name="act-post" /> }} **Post** eta gorde `first-continuous-4axis-part.nc` fitxategia. Programa programa indexatu bat bezala hasten da: Z ibiltartearen goialdera doa, eta A bere lehen angelura doa, bere lerro propioan.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

A-ren lehen mugimenduaren ondoren, Z A-ren ardatz-lerrotik dagoen distantzia da. Lehen iraganaldia Z0.3399 posizioan dago, ereduaren erradioan. A biratzen ez duen mugimendua `G94` mugimendu arrunta da: haren F hitza hazbete minutuko da.

### X, Y eta Z-rekin batera A biratzen duen mugimendua: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprozesatzaileak `G93` idazten du X, Y edo Z-rekin batera A biratzen duen lehen aitzinapen-mugimenduan. `G93` denboraren alderantzizko aitzinapena da: F hitza ez da abiadura bat. 1 zati mugimenduaren denbora (minututan) da, eta `G93` lerro bakoitzak bere F hitza du.

- `F7.347` hitzak 1/7.347 minutu adierazten du, 8.2 segundo inguru, 1.089 in-ko mugimendu baterako. Hori da eragiketaren 8 in/min-ko aitzinapena.
- Mugimendu labur batek F hitz handia du. `F812.641` 0.07 segundoko mugimendua da. `G93` moduan F hitz handi batek ez du abiadura handia adierazten.

Postprozesatzaileak `G93` erabiltzen du, PathPilot simulagailuak beste moduarekin egin zuenagatik. `G94` moduan, `G1 X4 A180 F20` aginduak 12 segundo behar izan zituen: kontrolak F X, Y, Z distantziari bakarrik aplikatu zion, eta A denbora berean joan zen (Hub-eko 2. irakurketa). Hala, X, Y, Z distantzia txikia eta A-ren bira handia duen mugimendu batek A distantzia laburrak uzten duen bezain azkar mugituko luke. `G93` moduarekin, postprozesatzaileak mugimendu bakoitzaren denbora adierazten du. Simulagailuak `G93` onartu zuen, eta `G93 G1 X4 A180 F5` 12 segundotan exekutatu zuen, hau da, minutuaren 1/5 (Hub-eko 3. irakurketa).

### A-ren abiadura-muga, eta A bakarrik biratzen duen mugimendua

Postprozesatzaileak bi denboretatik luzeena ematen dio mugimendu bakoitzari: erremintak eragiketaren aitzinapenean bere ibilbidea egiteko behar duen denbora, eta A makina-fitxategiko A abiaduran biratzeko behar den denbora. Ibilbide-luzeraren mugak barne hartzen du XYZ eta A hitz biribilduen artean piezarekiko egiten den ibilbide kurbatua. Biribiltzeak mugimendua motelagoa egiten du, ez azkarragoa.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Mugimendu hauek mutur askeko aurpegian daude; han ibilbidea laburra da eta A-ren bira handia. A-ren abiadurak ezartzen du denbora: A186.086 posiziotik A183.75 posiziora 2.336 gradu daude, eta 2.336 x 154.109 minutuko 360 gradu da.
- `G94` bere lerro propioan dago `G93` aitzinapena ez den mugimendu baten aurretik.
- `G1 A182.334 F360` aginduak A bakarrik biratzen du. `G94` moduan jarraitzen du, eta haren F hitza gradu minutuko da: simulagailuan, `G1 A180 F360` aginduak 30 segundo behar izan zituen (Hub-eko 4. irakurketa).
- `G93` X, Y edo Z-rekin batera A biratzen duen hurrengo mugimenduan dago.

### A-k zenbatzen jarraitzen du

Zati bera 180 gradutik igarotzen da: A182.334, A180, A178.582. Postprozesatzaileak ez du A-177.666 idazten 180 aurreko angelurako. Simulagailuan, A350 posiziotik, `G1 A10 F360` mugimenduak A atzerantz biratu zuen 340 gradutan, eta 10 posizioan gelditu zen (Hub-eko 1. irakurketa): PathPilot-ek A gradu-zenbaki soil gisa irakurtzen du. Ez da 360 gradutan berriro hasten, eta ez du biderik laburrena hartzen. Beraz, A hitz bakoitza aurrekotik hurbilen dagoen angelua da, eta zenbaketak 180tik eta 360tik gora jarraitzen du.

![Programaren lerro bakoitzeko A hitza: -85.741 eta 265.687 gradu artean mantentzen da; grafikoaren eskala ez da makinaren muga bat, eta G93 moduko lerroak behean markatuta daude.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Programa honetan, A -85.741 eta 265.687 gradu artean mantentzen da. Makina-fitxategi pertsonalizatu bateko muga gainditzen duen programa errefusatu egiten da. Banatzen den fitxategiak ez du A-ren horrelako mugarik. Postprozesatzaileak ez du eragiketa baten barruan A desbiratzeko mugimendurik idazten.

### Eragiketaren amaiera

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` azken desplazamendu azkarraren aurretik itzultzen da; beraz, eragiketa bat ere ez da `G93` moduan amaitzen. Programa amaitzean, Z ibiltartearen goialdean dago eta A bere azken angeluan, 265.686. Programa luzeago bateko hurrengo eragiketak Z altxatzen du eta bere lehen A adierazten du, -180 eta 180 artean.

<a id="what-the-post-refuses"></a>

## Postprozesatzaileak errefusatzen duena

`tormach.cps` postprozesatzaileak kasu hauek errefusatzen ditu, errefusa-mezuan kasua izendatuz, eta ez du fitxategirik idazten:

| Kasua | Errefusa-mezuak hau dauka |
|---|---|
| A eragiketa baten barruan aldatzen da, baina makinaren fitxategiak ez du A abiadurarik adierazten | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A-k makina-fitxategi pertsonalizatu batean adierazitako A ibiltartea gainditzen du | `A counts on through 360 (PathPilot does not roll A over)` |
| A biratuko lukeen arku bat, ziklo finko bat edo zunda-mugimendu bat | `the post writes a turning A on straight G0 / G1 moves only` |
| Postprozesatzaileak ezagutzen ez duen hasiera-puntu batetik A biratzen duen mugimendua | `its path and time cannot be judged` |
| A biratzen duen eta bere ibilbidean mantentzeko behar bezain fin zatitu ezin den mugimendua | `still bows` |
| X inguruan biratzen den A ardatz batek egin ezin duen inklinazioa (B edo C inklinazioa) | `the A axis about X cannot reach it` |

Azken-aurreko errenkada bi punturen arteko ibilbideari buruzkoa da. Makinak X, Y eta Z lerro zuzenean mugitzen ditu A biratzen den bitartean; beraz, erreminta ez da piezan zehar zuzen joaten. Postprozesatzaileak horrelako mugimendu bakoitza mugimendu laburragoetan zatitzen du, errorea 0.0002 in baino txikiagoa izan arte. Horregatik ditu programak `G93` lerro labur asko.

Errefusa bat ez da zure proiektuko errore bat. Esan nahi du postprozesatzaileak ezin duela kasu horretarako programa segururik idatzi. Ikus [Errefusa bat irakurtzea](@/guide/reference/refusals.md).

## Frogatu PathPilot simulagailuan

Exekutatu programa PathPilot simulagailu batean makinan exekutatu aurretik. Tormach-en PathPilot HUB-ek 770MX simulagailu bat du.

1. Abiarazi 770MX simulagailu bat. PathPilot-en ezarpenetan, aktibatu 4. ardatza. Lau proba-mugimenduak PathPilot v2.14.4 bertsioarekin eta `4" 4th Axis` motako 4. ardatzarekin exekutatu ziren. Tormach-en microARC 4 dokumentuek makinarako urratsak ematen dituzte.
2. Sartu T1 erreminta-taulan, luzera batekin.
3. Ezarri G54 programak lekua izan dezan: Z0 A-ren ardatz-lerroa da, eta erreminta Z0.875 posiziotik Z0 baino apur bat beherago jaisten da.
4. Kargatu `first-continuous-4axis-part.nc` fitxategia eta exekutatu.

Egiaztatu puntu hauek. Emaitza baten berri emateko, ireki gai (issue) berri bat, eta adierazi CamCraft eta PathPilot bertsioak, erabilitako programa eta ikusi duzuna:

- Programa `G93` edo `G94` lerroetan errorerik gabe kargatzen da, eta `M30` arte exekutatzen da.
- A-ren posizioa 180 da 2686. lerroan. Aurreko lerroetan, A 183.75 eta 182.334 da. Hurrengo lerroetan 178.582 eta 176.25 balioetara jaisten da. Ez da 0 baliotik igarotzen.
- A-ren posizioa -85.741 eta 265.687 artean mantentzen da.
- Lerro honek, 255 zenbakidunak, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, 8 segundo inguru behar ditu.
- Programaren ondoren, kontrola `G94` moduan dago.

## Makinan: blokez bloke, eta gero airean ebaketa-proba

Simulagailuak ez du erakusten zure platera, zure erremintaren luzera, ezta zure mahaia zein noranzkotan biratzen den ere. Ezarri lan-desplazamendua barra platerean dagoela, goian bezala. Ondoren, atera barra, eta egin urrats hauek hurrenkera honetan.

1. **Egiaztatu A-ren noranzkoa.** Jarri barra bat edo erakusle bat platerean, urrats honetarako bakarrik. MDI moduan, erreminta ondo aldenduta dagoela, exekutatu `G0 A90` A0 posiziotik. Zure aurrean zegoen aldea (aurrealdea) gora etorri behar da. Atzealdea igotzen bada, gelditu: noranzkoa alderantzizkoa da postprozesatzaile honetarako. Ez exekutatu programa.
2. **Hustu platera.** Programa X-1.25 posiziora joaten da, eta atzaparrak X-2 posizioan daude. Ziurtatu matxardaren azkoinak ez dituela platerraren gorputza eta atzaparrak jotzen X posizio horretan, erreminta barraren erradioan dagoela.
3. **Ezagutu zure G30 posizioa.** Erreminta-aldaketa gordetako G30 posiziora joaten da, eta A ardatza han biratu daiteke. Mantendu gordetako G30 Z ibiltartearen goiko muturrean.
4. **Exekutatu hasiera bloke bakarreko moduan.** Jarri aitzinapenaren eta desplazamendu azkarren override-ak baxu. Joan lerroz lerro lehen `G93` lerroraino (255. lerroa). Begiratu `G53 G0 Z0` aginduak Z igotzen duela `G0 A44.604` baino lehen, eta bi iraganaldiren arteko desplazamendu azkar bakoitza Z0.875 posizioan dagoela.
5. **Egin programa osoaren aireko proba.** Mantendu platera hutsik eta override-ak baxu, esku bat aitzinapena gelditzeko botoian (feed hold) duzula. Begiratu A posizioa jauzirik gabe igarotzen dela 180tik 2686. lerroaren inguruan.
6. **Egin ebaketa aireko proba on baten ondoren soilik.** Goiko urratsen bat deskribatu bezala gertatu ez bada, gelditu: ez jarri barrarik platerrean programa honetarako.

Urrats bakoitza deskribatu bezala gertatzen bada, zure makinak A jarraitua, `G93` eta `G94` irakurtzen ditu postprozesatzaileak idazten dituen moduan. Mesedez, erregistratu PathPilot bertsioa eta emaitza issue berri batean, CamCraft bertsioarekin eta erabilitako programarekin batera.

## Barraren ebaketa egin aurretik

Programak platerraren aldeko muturreko aurpegia uzten du, beraz ez du barra alde batetik bestera ebakitzen. Oraindik ez da programa jarraitu osorik ebaki makina batean. Puntu hauek zure ardurapean geratzen dira:

- Proiektuko pieza gordinak platerrean dagoen barra izan behar du: 3/4 in-ko zabalera, 2 in atzaparretatik kanpo, eta mutur askea G54 X0 puntuan. Barra luzeagoa edo lodiagoa bada, aldatu pieza gordina eta sortu berriro.
- Iraganaldiak 0.035 in kentzen dizkio barraren erradioari ebaketa bakarrean. X-1.25 posizioan hasten den iraganaldia barraren azalean murgilduz hasten da.
- Abiadura eta aitzinapenak adibideko zenbakiak dira. Ez dira gomendio bat.
- Egin lehen ebaketa override-ak baxu dituzula eta esku bat aitzinapena gelditzeko botoian (feed hold) duzula.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
