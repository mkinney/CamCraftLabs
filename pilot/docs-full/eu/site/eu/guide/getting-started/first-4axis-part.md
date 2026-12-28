+++
title = "Zure lehen 4 ardatzeko pieza"
description = "Egin lau gune lauren eta zeharkako arteka baten ebaketa barra biribil batean, Tormach 770MX eta microARC 4 erabiliz, indexatutako aurpegi bat aldi bakoitzean (3+1)."
weight = 6
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Gida honek pieza txiki bat egiten du hasieratik amaierara **Tormach 770MX** batean, **microARC 4** plater zatitzaile-mahaiarekin: barra biribil bat, lau aurpegietako bakoitzean gune lau bat eta horietako batean zeharkako arteka bat dituena. Lana *indexatua* da, 3+1 ere deitua: A ardatzak barra angelu jakin batera biratu eta gelditu egiten da, eta ondoren 3 ardatzeko ebaketa arrunt bat egiten da. A ardatza ez da inoiz biratzen ebaketa batean zehar.

`tormach-770mx-microarc4.mch` makina-fitxategia eta `tormach.cps` postprozesatzailea behar dituzu. Biak CamCraft-ekin batera datoz, `Tormach 770MX + microARC 4` makina eta `Tormach PathPilot` postprozesatzaile gisa.

Biltegiko fitxategi osagarriak:

- `examples/first-4axis-part.camproj`: amaitutako proiektua.
- `examples/models/first-4axis-part.obj`: amaitutako piezaren modeloa.
- `examples/first-4axis-part.nc`: proiektuak postprozesatzean sortzen duen programa. Orri honetako G kodearen zati bakoitza fitxategi honetatik kopiatuta dago.

Ireki proiektua aplikazioan **Open** erabiliz, edo postprozesatu [komando-lerrotik](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

4 ardatzeko lan jarraitua, non A ebaketan zehar biratzen den, beste lan bat da, eta ez da hemen urratsez urrats azaltzen. `tormach.cps` postprozesatzaileak postprozesatzen du. Eskuz idatzitako lau mugimendu-probak, PathPilot simulagailuan exekutatuta, zenbakizko kontrolaren portaera berresten dute. Postprozesatutako programa jarraituak oraindik simulagailuan exekutatzea eta hardwarean egiaztatzea behar du. Ikusi [Zure lehen 4 ardatzeko programa jarraitua](@/guide/getting-started/first-continuous-4axis-part.md), [4 ardatzeko lan jarraitua](@/guide/multi-axis/continuous-4-axis.md) eta beheko [Postprozesatzaileak ukatzen duena](#what-the-post-refuses) atala.

Urratsez urratseko azalpen honek platera mahaiaren ezkerraldean jartzen du. Ardatz birakaria eskuinaldean badago, ikusi [Ardatz birakaria mahaiaren eskuinaldean](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Pieza eta nola eusten den

Pieza gordina 6061 aluminiozko 3/4 in-eko barra biribil bat da, gutxienez 2.5 in luze. Lotu microARC 4 platerean, atzaparretatik 1.5 in kanpora utzita. Ebaketa bakoitza azalekoa da, beraz lehen exekuzioak arrisku txikia du.

| Eragiketa | Indexazioa | Tresna | Ebaketa |
|---|---|---|---|
| A-90 gune laua | `G0 A-90` | T1, 1/4 in-eko punta lauko fresa | Gune lau bat barraren azaletik 0.020 in beherago |
| A0 gune laua | `G0 A0` | T1 | Gune lau bat goiko aurpegian, azaletik 0.015 in beherago |
| A90 gune laua | `G0 A90` | T1 | Gune lau bat azaletik 0.018 in beherago, A-90en aurrez aurre |
| A180 gune laua | `G0 A180` | T1 | Gune lau bat azaletik 0.021 in beherago, A0 posizioaren aurrez aurre |
| A0 zeharkako arteka | `G0 A0` | T2, 1/8 in-eko punta lauko fresa | 1/8 in zabaleko arteka bat goiko gune lauan zeharka, mutur libretik 1/2 in-era, barraren azaletik 0.030 in beherago |

Zeharkako artekak A0 posizioan goian zegoen aurpegia markatzen du.

Gune lau bakoitzak mutur biribilak ditu, 1/4 in-eko erremintak barran zeharreko iraganaldi bakarrean egiten duelako. Gune lau baten erdiko lerroan, mutur bakoitza 0.125 in harago hedatzen da erremintaren zentroak hartzen duen tartetik. `first-4axis-part.obj` modeloak mutur biribil horiek barne hartzen ditu.

CamCraft-ek ez du lotura bat egiten angelu bakoitzerako. Lotura bakar batek bost eragiketak biltzen ditu, eta eragiketa bakoitzak bere indexazioa du. Orri honen oinarrian dauden arauak ikusteko, ikusi [Lan indexatua](@/guide/multi-axis/indexed.md).

## Makina, postprozesatzailea eta unitatea

1. **Muntatu makina.** Arakatzailean, egin klik **Machine** errenkadan. **Library** zerrendan, hautatu `Tormach 770MX + microARC 4`. Makina berehala muntatzen da. Makina-fitxategiak A izeneko ardatz birakari bat adierazten du, X-ren inguruan biratzen dena eta ibiltarte-mugarik gabea (PathPilot-ek A jarraitutzat hartzen du, software bidezko mugarik gabe). Halaber, `nose_to_axis` 10.6 adierazten du (hazbetetan, ardatz nagusiaren muturretik A-ren erdiko lerrora, Z-ren goiko muturrean). [Indexazioko biraketa-tartearen egiaztapenak](@/guide/multi-axis/checks.md) zenbaki hori erabiltzen du.
2. **Hautatu postprozesatzailea.** Arakatzailean, egin klik **Post** errenkadan eta hautatu `Tormach PathPilot` zerrendan.
3. **Ezarri unitatea.** Orri berean, **Program units** errenkadan, aukeratu **Inches**. Dokumentuaren unitatea postprozesatutako CNC programaren unitatea ere bada, beraz programa hau `G20` kodearekin hasten da.

## Modeloa, pieza gordina eta piezaren zero-puntua

1. **Inportatu modeloa.** Aukeratu **File** > **Import model…** eta hautatu `examples/models/first-4axis-part.obj`. OBJ fitxategi batek ez du unitaterik, eta CamCraft-ek haren zenbakiak milimetrotan irakurtzen ditu. Stock orriak modeloaren neurria erakusten du: 1.5 x 0.75 x 0.75 in. Barraren ardatza X ardatza da. Mutur librea X 0 puntuan dago, eta ardatza Y 0, Z 0 puntutik igarotzen da.
2. **Doitu pieza gordina.** Ireki **Setup** taldearen menua (egin klik haren izenean, botoien azpian) eta aukeratu {{ <icon name="tree-stock" /> }} **Stock**. Aukeratu **Box** eta **Around the model**, eta ezarri **Add sides**, **Add top** eta **Add bottom** 0 balioan. Balio bakoitza eremutik irtetean aplikatzen da. Pieza gordina orain barra biribila sartzen den kutxa da: **Length (X)** 1.5, **Width (Y)** 0.75 eta **Height (Z)** 0.75, eta (**Position and rotation** atalean) **X center** -0.75, **Y center** 0 eta **Z bottom** -0.375. Cylinder motako pieza gordina beti Z-ren norabidean dago zutik, beraz ezin da X-ren norabideko barra bat izan. Kutxak barra ukitzen du lanak ebaketa egiten duen lau aurpegietan.
3. **Egiaztatu piezaren zero-puntua.** Egin klik {{ <icon name="tree-wcs" /> }} **Origin** botoian. Utzi **X origin**, **Y origin** eta **Z origin** 0 balioan. Orduan, G54 zero-puntua barraren mutur librean dago, A-ren erdiko lerroan.

Piezaren zero-puntuak A-ren erdiko lerroan egon behar du. `tormach.cps` postprozesatzaileak ebaketa indexatu bakoitza biratutako piezaren koordenatu-sisteman idazten du, eta hori zuzena da soilik G54 Y0 eta Z0 pieza biratzen den lerroan daudenean. Makinan:

- Ezarri G54 X0 barraren mutur libreko aurpegian.
- Ezarri G54 Y0 erdiko lerroan: neurtu barraren bi aldeak adierazle batekin eta hartu erdiko puntua.
- Ezarri G54 Z0 erdiko lerroan: ukitu barraren goialdea eta kendu erradioa, 0.375 in. Z0 barraren zentroa da, ez haren goialdea.
- Markatu marra bat barraren goialdean, A0 posizioan. Zeharkako artekaren ebaketak marra hori ebaki behar du.

## Tresnak

Egin klik {{ <icon name="tools" /> }} **Tools** botoian, eta ondoren **New...** eta **New tool…** aukeretan. Editorea fresa batekin hasten da. Sortu bi erreminta:

| Eremua | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Aitzinapena (in/min) | 15 | 8 |

T1 1/4 in-eko punta lauko fresa bat da. Haren mutur lauak gune lau azaleko bakoitza iraganaldi bakarrean egiten du. T2 1/8 in-eko punta lauko fresa bat da. Haren diametroa zeharkako artekaren zabalerarekin bat dator. Mantendu goiko taulan gordetako `EM 1/4` eta `EM 1/8` izenak.

Aukeratu **Add tool** bakoitzerako. Erremintak T1 eta T2 gisa postprozesatzen dira, zerrendako ordenan. Zure makinaren erreminta-taulak beste zenbaki batzuk erabiltzen baditu, ezarri **Tool number** erreminta bakoitzean (0 balioak erabili gabeko hurrengo zenbakia hartzen du). Ikusi [Erremintak eta erreminta-liburutegiak](@/guide/set-up/tools.md).

## Bost eragiketak

Eragiketa bakoitza zintaren **2D** taldeko {{ <icon name="op-slot" /> }} **Slot** bat da: idatzitako bi punturen arteko iraganaldi zuzen bakarra. Beheko tauletako errenkada bakoitzerako:

1. Gehitu **Slot** bat. Ezarri haren **Tool**, eta utzi **Source** Stock aukeran.
2. Egin klik **Rename** botoian, idatzi izena eta aukeratu **Apply name**.
3. **Geometry** fitxan, idatzi bi muturrak **Manual** atalean (**A X**, **A Y**, **B X**, **B Y**), baita **Slot width** ere.
4. **Heights** fitxan, ezarri hiru altuerak eta **Stepdown**. Altuera bakoitzerako, ezarri **From** **Top of stock** aukeran eta idatzi **Offset**.
5. **Heights** fitxan, markatu **Tilted plane (3+2)** indexatutako aurpegi baterako, eta idatzi **Tool axis A** eta **Tool axis B**. Utzi **Plane origin X**, **Plane origin Y** eta **Plane origin Z** 0 balioan: orduan, planoaren jatorria A-ren erdiko lerroan dago. A0 posizioko gune lauak eta zeharkako artekak ez dute inklinaziorik behar.
6. **Feeds** fitxan, idatzi **Feed** eta **Plunge feed**.
7. Egin klik {{ <icon name="act-generate" /> }} **Generate** botoian.

Eragiketa bakoitzaren indexazioa:

| Eragiketa | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| A-90 gune laua | EM 1/4 | aktibatuta | -90 | 0 |
| A0 gune laua | EM 1/4 | desaktibatuta | | |
| A90 gune laua | EM 1/4 | aktibatuta | 90 | 0 |
| A180 gune laua | EM 1/4 | aktibatuta | 0 | 180 |
| A0 zeharkako arteka | EM 1/8 | desaktibatuta | | |

Eragiketa bakoitzaren ebaketa (hazbetetan):

| Eragiketa | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| A-90 gune laua | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| A0 gune laua | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| A90 gune laua | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| A180 gune laua | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| A0 zeharkako arteka | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Utzi gainerako ezarpenak balio lehenetsietan. Eragiketa berri batek **Coolant** Flood aukeran du, beraz programak `M8` idazten du.

Hiru datuk azaltzen dituzte zenbaki hauek:

- **Pieza gordinaren goiko gainazala berdina da aurpegi guztietan.** Eragiketa inklinatu batek bere altuerak planoaren jatorritik neurtzen ditu, erremintaren ardatzean zehar. Planoaren jatorria A ardatzaren erdiko lerroan dago eta pieza gordinaren kutxa haren gainean zentratuta dago; beraz, pieza gordinaren goialdea erdiko lerrotik 0.375 in-era dago lau aurpegietan. Gune lau bakoitzak beheko desplazamendu desberdin bat erabiltzen du.
- **Artekaren muturrak plano inklinatuan idazten dira.** A-90, A90 eta A 0 B 180 posizioetan, planoaren X makinaren X da, barran zehar. Erabili aurpegi horren X tartea, Y zeroan jarrita bi muturretan.
- **Goikoaren aurkako aurpegia A 0, B 180 da.** Orriak **Tool axis A** -90 eta 90 artean bakarrik onartzen du; `-90..90` tartetik kanpoko angelua errefusatu egiten da, errefusa-mezuak haren izena ematen du eta A 0, B 180 posiziora bideratzen du. Idatzi A 0 eta B 180 aurpegi horretarako. Makinaren egiaztapenak eta postprozesatzaileak posizio hori A180 gisa irakurtzen dute.

Eragiketa inklinatu batek idatzitako geometria edo modelo osoa hartzen du. Hautatutako aurpegi edo ertz bat errefusatu egiten du: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (plano inklinatu batek oraindik ezin du hautapen bat indexatu; horren ordez, hautatu modelo osoa). Horregatik erabiltzen ditu pieza honek idatzitako artekak.

<a id="check-it"></a>

## Egiaztatu

Egin klik {{ <icon name="act-show-paths" /> }} **Paths** aukeran eta begiratu erremintaren ibilbide bakoitza: iraganaldi bat lau aurpegietako bakoitzean zehar, eta iraganaldi bat goialdean zeharka.

Postprozesatzen duzunean, CamCraft-ek egiaztapen hauek egiten ditu programa indexatuan:

- **Makinaren egiaztapena.** A angelu bakoitzak makinaren fitxategiak adierazten duen ibiltartearen barruan egon behar du.
- **Indexazioko biraketa.** Indexazio bakoitzaren aurretik, programak Z ibiltartearen goialderaino igotzen du. Egiaztapenak ziurtatzen du erremintaren punta libre geratzen dela pieza gordinak eta piezak A biratzean ekortzen duten erradiotik, 5 mm-ko tartearekin. Makinaren fitxategiko `nose_to_axis` balioa erabiltzen du. Ez du ezagutzen zure platera, ezta haren atzaparrak ere. Gainera, G54 A ardatzaren erdiko lerrotik non dagoen jakin behar du. Egin klik loturaren **Machine** errenkadan eta markatu **This setup states its WCS origin from the rotary pivot**. X, Y eta Z 0 balioarekin hasten dira: lan honetan G54 Y0 Z0 A ardatzaren erdiko lerroan dago; beraz, utzi balio horiek. Hori gabe, postprozesatzea errefusatu egiten da (`rotary pivot not stated`).
- **Kirtena eta erreminta-etxea.** Erremintaren kirtena eta erreminta-etxea pieza gordinarekin eta piezarekin alderatzen dira mugimendu inklinatuetan zehar.

Pieza gordinaren bistaratzeak erreminta inklinatuak kendutako materiala erakuts dezake. Pieza gordinaren epaiak ez du programa inklinaturik epaitzen. {{ <icon name="act-simulate" /> }} **Simulate** bidez lortutako irudi bat ez da erremintak piezan nahi gabe egindako ebaketen egiaztapena. **Deviate** aukerak eta postprozesatzearen emaitzak jakinarazten dute pieza gordina ez dela epaitu. Postprozesatzearen emaitzak hau dio:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Pieza gordina ez dela epaitu dioen adierazpena da hau. Ez du esan nahi egiaztapena gainditu denik. Programa postprozesatu egiten da hala ere. Pieza honen froga PathPilot simulagailua eta hutsean egindako ebaketa-proba dira, beherago azalduak. Ikusi [Egiaztapenak](@/guide/multi-axis/checks.md).

## Postprozesatu programa

Egin klik {{ <icon name="act-post" /> }} **Post** aukeran eta gorde `first-4axis-part.nc`. Egoera-lerroak bost eragiketen berri ematen du eta "did not judge" (ez du epaitu) abisua errepikatzen du. Bloke bakoitzean iruzkin bat izateko, markatu lehenik **Explain G-code (add a comment to each block)** Post orrian.

Programa hazbetetan hasten da, T1 erremintara aldatzen da eta lehen indexazioa egiten du:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Irakurri hurrenkera honetan:

- **Indexazioa.** `G53 G0 Z0` aginduak Z ibiltartearen goialderaino igotzen du. Ondoren, `G0 A-90` aginduak mahaia biratzen du, bere lerroan bakarrik. Ebaketa-mugimenduetan ez dago A hitzik.
- Lehen indexazioaren aurreko **bi oharrek** operadoreari adierazten diote G54 non egon behar den, eta programak ez duela ardatz birakaria blokeatzeko koderik idazten. microARC 4 mahaiak ez du ardatza blokeatzeko mekanismorik.
- **Ebaketa.** Indexazioaren ondoren, Z erdiko lerrotik dagoen distantzia da. A-90 posizioan, erremintaren erdigunea X-0.9 puntutik X-0.4 puntura doa Z0.355 altueran. Barraren azala, Z0.375 altueran, pieza gordinaren goialdea da.
- Ardatz nagusia piztuta geratzen da. Lau gune lauek T1 erabiltzen dute 6000 rpm-tan. Haien artean programak ez du `M5` kodea idazten, ez `S6000 M3` berririk, ez eta `M9` ere. Indexazioak bakarrik igotzen du Z ibiltartearen goialderaino.

Indexazio bakoitzak dagokion aurpegia erremintara ekartzen du. Alderatu gune lau bakoitzaren bi `G1` lerroetako X muturrak eta Z altuera. Y zeroan geratzen da, iraganaldi bakoitza bere aurpegiaren erdian zehar doalako. A 0, B 180 posizioa A180 gisa postprozesatzen da.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Zeharkako artekan T2 erremintara aldatzen da. Erreminta-aldaketa `G30` aginduarekin hasten da, eta ardatz-hitzik gabeko `G30` batek ardatz bakoitza gordetako G30 posiziora eramaten du, A barne. Horregatik, eragiketak berriro adierazten du bere indexazioa erreminta aldatu ondoren:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Arteka 0.010 in-eko urratsetan sakontzen da Z0.345 arte, eta programa Z ibiltartearen goialdean dagoela amaitzen da. Amaieran ez du `G30` agindurik ez A mugimendurik idazten. Azken eragiketa A0 posizioan dago; beraz, mahaia A0 posizioan geratzen da:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Frogatu PathPilot simulagailuan

CamCraft-en pieza gordinaren simulazioak ez du programa hau epaitzen; beraz, exekutatu PathPilot simulagailu batean makinan exekutatu aurretik. Tormach-en PathPilot HUB plataformak 770MX simulagailu bat du.

1. Abiarazi 770MX simulagailu bat. PathPilot-en ezarpenetan, hautatu microARC 4 4. ardatz gisa. Tormach-en microARC 4 dokumentuek urratsak ematen dituzte.
2. Sartu T1 eta T2 erreminta-taulan, bakoitza bere luzerarekin.
3. Ezarri G54 programak lekua izan dezan: Z0 barraren erdigunea da, eta ebaketak Z0.36 inguruan daude.
4. Kargatu `first-4axis-part.nc` eta exekutatu.

Egiaztatu puntu hauek:

- Programa errorerik gabe kargatzen da eta `M30` koderaino exekutatzen da.
- Bost indexazio-lerro daude, ordena honetan: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` da indexazio bakoitzaren aurreko lerroa, eta Z ibiltartearen goialdean dago A biratzen denean.
- A bere lerroan bakarrik biratzen da. A posizioa ez da aldatzen `G1` mugimendu batean.
- A angelu bakoitzean, gune laua aurpegi horren X tarteari eta Z altuerari dagokio.

## Makinan

Simulagailuak ez ditu erakusten zure platera, zure erreminten luzerak, ezta zure mahaia zein noranzkotan biratzen den ere. Egin urrats hauek ordena honetan:

1. **Egiaztatu A noranzkoa.** MDI moduan, erreminta ondo aldenduta dagoela, exekutatu `G0 A90` A0 posiziotik. Zure aurrean zegoen barraren aldeak (aurrealdeak) gora etorri behar du. Atzealdea igotzen bada, gelditu: noranzkoa alderantzizkoa da postprozesatzaile honentzat. Ez exekutatu programa.
2. **Egiaztatu matxardaren azkoina platerarekiko.** A90 gune laua da platerera gehien hurbiltzen dena. Haren erremintaren erdigunea X-1 puntura iristen da Z0.357 altueran. Egiaztatu azkoinaren lasaiera posizio horretan, barraren 1.5 in atzaparretatik kanpo dituela.
3. **Egiaztatu biraketa-tartea Z-ren goialdean.** Eraman Z eskuz (jog) goraino (`G53 G0 Z0`) eta ziurtatu erremintaren punta eta azkoina ez direla barra, platera eta atzaparrak jotzen A-ren bira oso batean. Indexazioko biraketaren egiaztapenak pieza gordina eta pieza bakarrik ezagutzen ditu.
4. **Ezagutu zure G30 posizioa.** Erreminta-aldaketa bakoitza gordetako G30 posiziora joaten da, eta A han bira daiteke. Mantendu gordetako G30 Z ibiltartearen goialdean, eta ziurtatu erremintak ez duela pieza jotzen gordetako A posizioan.
5. **Lehenik, egin proba hutsean.** Igo G54 Z 1 in eta exekutatu programa aitzinapenaren eta abiadura handiko desplazamenduen override-ak baxu jarrita, blokez bloke moduan. Begiratu `G0 A` lerro bakoitza.
6. **Egin ebaketa.** Ondoren, itzuli G54 Z bere lekura eta egin pieza honen ebaketa. Eduki esku bat aitzinapena gelditzeko botoian (feed hold). X-0.68 in puntuan, neurtu 0.712 in A-90 eta A90 gune lauen artean. X-0.35 in puntuan, neurtu 0.714 in A0 eta A180 gune lauen artean.

<a id="what-the-post-refuses"></a>

## Postprozesatzaileak errefusatzen duena

`tormach.cps` postprozesatzaileak A indexatzen du eragiketen artean. Ebaketa egin bitartean A biratzen duen eragiketa ere postprozesatzen du (4 ardatzeko jarraitua, adibidez Rotary Parallel): A-k 360tik gora zenbatzen jarraitzen du, eta A biratzen duten mugimenduak `G93` moduan exekutatzen dira. Kasu hauek errefusatzen ditu, mezuan kasua izendatuz, eta ez du fitxategirik idazten:

| Kasua | Errefusa-mezuak hau dauka |
|---|---|
| A eragiketa baten barruan aldatzen da, baina makinaren fitxategiak ez du A abiadurarik adierazten | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A noranzko berean biratzen jarraitzen du A ibiltartetik haratago (A-k zenbatzen jarraitzen du, PathPilot-ek ez du berriro hasieratik zenbatzen) | `A counts on through 360` |
| X inguruan biratzen den A ardatz batek egin ezin duen inklinazioa (B edo C inklinazioa) | `the A axis about X cannot reach it` |
| Makinaren fitxategiko ibiltartetik kanpoko A angelua | `is beyond the A axis travel` |
| Arku bat eragiketa indexatu batean | `arc on an indexed A` ... `the indexed frame posts lines only` |

microARC 4 mahairako 4 ardatzeko irteera jarraitua onartzen da. PathPilot simulagailuan eskuz idatzitako lau mugimendu-probak kontrolaren portaera baieztatzen dute. Postprozesatutako programa jarraituak oraindik simulagailuko exekuzio bat eta hardwarearen egiaztapen bat behar ditu. Egin programa jarraituaren proba hutsean, poliki, harekin ebaketa egin aurretik.

Lan indexatuaren beste muga batzuk gaur egun:

- Drill zulaketak ez du inklinaziorik onartzen; beraz, alboko aurpegi bateko zuloa ez da zulaketa-ziklo bat. Ikusi [Lan indexatua](@/guide/multi-axis/indexed.md).
- Pieza gordinaren simulazioak ez du programa inklinaturik epaitzen (goian).

## Gehitzeko irudiak

Interfazearen pantaila-argazkiak pantailarik gabe (headless) atera daitezke. Gidaren irudi hauek atera eta egiaztatu behar dira oraindik:

- Barra, pieza gordinaren kutxa eta makinan gordetako piezaren zero-puntua A ardatzaren erdiko lerroan.
- Heights fitxa, **Tilted plane (3+2)** markatuta dagoela Flat A90 eragiketarako.
- Erremintaren bost ibilbideak, **Paths** aktibatuta dagoela.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
