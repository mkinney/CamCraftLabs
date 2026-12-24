+++
title = "Lan indexatua: 3+1 eta 3+2"
description = "Biratu ardatz birakaria angelu finko batera, eta egin ebaketa 3 ardatzeko eragiketa arruntekin."
weight = 2
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Lan indexatuan, ardatz birakariak geldirik daude erremintak ebakitzen duen bitartean. Erreminta edo pieza orientazio berean mantentzen da eragiketa osoan, beraz ebaketa bera 3 ardatzeko lan arrunta da. Erabili pieza baten hainbat aurpegi lotura bakarrean lantzeko, aurpegi inklinatu batera iristeko, eta elementu sakonetan erreminta laburragoak erabiltzeko.

CamCraft-ek kontrol bakarra du bi motetarako: eragiketa lau bateko **Tilted plane (3+2)** taldea. Ez da makina-modu bereizi bat.

## Konfiguratzea

1. Muntatu behar duzun ardatz birakaria duen makina-fitxategi bat (ikus [aplikazioarekin datozenen zerrenda](@/guide/multi-axis/_index.md)).
2. Gehitu eragiketa lau bat. Hauek onartzen dute inklinazioa: Face (aurpegiketa), 2D Contour, 2D Pocket, Slot (arteka), Trace, 2D Adaptive, Offset 2D, Engrave (grabatu), 2D Chamfer (alaka) eta Circular. Zulaketak, 3D eta ardatzaniztun eragiketek, torneaketak, Trochoidal Slot, Probe (zunda) eta Plasma eragiketek ez dute inklinaziorik.
3. Haren propietateetan, markatu **Tilted plane (3+2)**. Ezarri **Tool axis A** eta **Tool axis B** (graduak), eta **Plane origin** X, Y eta Z (ebaketa-planoa ainguratzen den puntua, munduko mm-tan). Komandoa sortzean, A -90..90 tartera mugatuta dago eta B -180..180 tartera; beste edozer baztertu egiten da. C makinaren esku geratzen da.
4. Eragiketaren mugimendu guztiek orientazio bakar hori mantentzen dute. Eragiketaren hautapenak, desplazamenduak eta mugak plano inklinatuan irakurtzen dira, planoaren beraren X eta Y ardatzekin.

Eragiketa bakoitzak bere inklinazioa du, beraz lotura batek hainbat indexazio izan ditzake: ezarri inklinazio desberdin bat eragiketa bakoitzean. Inklinazioa aldatzea desegin daitekeen parametro-edizio arrunt bat da.

**3+1** A ezarrita eta B zeroan dituen inklinazioa da, A mahai bakarra duen makina batean (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** moduak A eta B biak ezartzen ditu bi ardatz birakari dituen makina batean (`tilthead.mch`).

## Piezaren zero-puntua indexazio bakoitzean

Mahai birakaria duen makina batean, piezaren zero-puntua loturaren erreferentzia-sisteman kokatzen da, eta indexatutako postprozesatzaileak mahaia ardatz birakariaren erdiko lerroaren inguruan biratzen du. `tormach.cps` eta `haas.cps` postprozesatzaileek ibilbide inklinatua indexatutako erreferentzia-sisteman idazten dute, beraz piezaren zero-puntuaren Y0 eta Z0 A ardatzaren erdiko lerroan egon behar dira; bakoitzak hori adierazten du ohar batean lehen indexazioan. Indexazioko biraketaren egiaztapenak suposizio bera egiten du: WCS jatorria ardatz birakariaren lerroan dago. WCS jatorria beste nonbait duen lotura batek (lehen alde bat, pieza-zeroa pieza gordinaren goialdean duena) adierazten du jatorria pibotetik zein distantziara dagoen, eta egiaztapenak handik neurtzen du ([Indexazioko biraketa](@/guide/multi-axis/checks.md#index-swing)).

Indexazio bat nola post-prozesatzen den postprozesatzailearen araberakoa da:

- `tormach.cps` postprozesatzaileak A bakarrik idazten du, `G0 A..` gisa, makinaren Z segurura atzeratu ondoren, sekzio baten hasieran. Aurpegi indexatu batean ez du A hitzik idazten ebaketa-mugimendu batean. Hauek baztertzen ditu: B edo C inklinazio bat, adierazitako ibiltartetik kanpoko A bat, inklinaziopeko arku bat (ibilbide inklinatua kordez osatuta dago), A biratzen duen eta `G0` / `G1` zuzena ez den mugimendu bat, eta inklinazio bat X inguruko A ardatzik ez duen makina batean. Eragiketa baten barruan biratzen den A bat `G93` moduan idazten da (ikus [4 ardatzeko mekanizazio jarraitua](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` postprozesatzaileak A modu berean idazten du: `G53 G0 Z` makinaren Z segurura eta gero `G0 A..` bakarrik, sekzio baten hasieran, `M11` aurretik eta `M10` ondoren dituela **Use rotary brake codes** aukera aktibatuta dagoenean. Programaren amaieran A 0-ra itzultzen du. Hauek baztertzen ditu: B edo C inklinazio bat; adierazitako ibiltartetik kanpoko A bat; arku bat, ziklo finko bat edo zunda-mugimendu bat, A indexatuta dagoenean edo mugimendu horrek A biratzen duenean; A ardatzaren abiadurarik adierazten ez duen makina batean eragiketa baten barruan biratzen den A bat; eta inklinazio bat X inguruko A ardatzik ez duen makina batean. Eragiketa baten barruan biratzen den A bat `G93` moduan idazten da (ikus [4 ardatzeko mekanizazio jarraitua](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` eta `doosan-dnm.cps` postprozesatzaileek, `machine.rtcp` true denean, `G43.4` aktibatzen dute eta angeluak idazten dituzte (ikus [Makinak, zinematika eta TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` postprozesatzaileak AC mahai-mahai lan indexatua onartzen du neurtutako pibote-datuekin. Ardatz birakarien aldibereko mugimendua baztertzen du. Erabili adibideko plater kulunkaria (trunnion) soilik haren asmatutako kotak neurtutako balioekin ordeztu ondoren.
- Beste postprozesatzaileek inklinazioa baztertzen dute.

## DXF bat 3+2 lotura batean

Bigarren lotura batek pieza gordina eredutik hartzen duenean eta piezaren lerrokatze batekin biratzen duenean (adibidez A -90), pieza gordinaren goiko aurpegi zaharra alboz zutik geratzen da. Lotura horretan, `import_dxf` komandoak profila loturaren beraren goiko planoan etzaten du: altuera biratutako pieza gordinaren Z altuena da loturaren erreferentzia-sisteman, hau da, `get_job` komandoak erakusten duen pieza gordinaren goialdea. Planoak horizontala izan behar du loturaren erreferentzia-sisteman, beraz biraketa Z inguruan bakarrik da. XY jatorria eta Z inguruko biraketa pieza gordinak lerrokatzearen aurretik zituenak dira, beraz lerrokatzeak ez du profila mugitzen. Inklinazioa azaltzen duen lerrokatzerik gabe inklinatuta dagoen eredutik hartutako pieza gordina eta goialde finiturik gabeko pieza gordina baztertu egiten dira, eta mezuak arazoa izendatzen du. `import_svg`, `insert_text` eta `insert_outline_text` komandoek arrazoi bera aipatzen dute pieza gordinak goiko aurpegi laurik ez duenean. Pieza gordin zutik bat eta 3 ardatzeko lotura arrunt bakoitza lehengo kokapenean geratzen dira.

## Zer egiaztatzen den

- Makinaren egiaztapena post-prozesatzean: inklinazio bat ardatz birakari inklinagarririk adierazten ez duen makina batean, ardatz birakari baten ibiltartetik kanpoko angelu bat, eta makinaren ardatz birakari bakarrak lortu ezin duen orientazio bat; bakoitza izendatu egiten da eta post-prozesatzea blokeatzen du.
- Kontrolaren aldeko fresa-konpentsazioa ez da erabilgarria 2D Contour inklinatu batean: aukeratu **In computer**.
- Erremintaren kirtena eta erreminta-etxea piezaren eta pieza-euskarrien aurka, mugimendu inklinatuetan zehar.
- Indexazioko biraketa: ikus [Egiaztapenak](@/guide/multi-axis/checks.md).

![CamCraft-en aurpegiketa indexatuaren adibide ez-segurua, pieza angeluzuzen baten gaineko sarkada-abisuekin (gouge)](../../../images/guide/op-indexed-3plus2.png)

**Adibide ez-segurua. Ez post-prozesatu eta ez mekanizatu.** Pantaila-argazkiak `examples/guide-multiaxis.camproj` fitxategiko `Indexed Face1` eragiketaren lehenagoko ibilbide bat erakusten du. **30 sarkada-abisu (gouge)** erakusten ditu, fresa babestutako akabera-gainazalean sartzen den lekuetan, eta **first-traverse-low motako abisu 1**. Erreminta-aldaketa baten ondoren, lehen desplazamendu azkarrak pieza gordinaren edozein zati zeharka dezake. Pantaila-argazkian, izkina altuena planoaren jatorritik 11.114 mm-ra dago erremintaren ardatz inklinatuan zehar, eta lasaiera-altuera (clearance) 10 mm baino ez da ardatz horretan.

Gordetako eragiketak orain lasaiera-altuera 34 mm-an eta Top Z 30 mm-an ezartzen ditu, 1.5 mm-ko iraganaldi-sakonerarekin. Eragiketaren altuera-erreferentzian, pieza gordinaren izkina altuena 31.114 mm-an dago. Lehen ebaketak gehienez 1.114 mm material kentzen du, eta lasaiera-altuera izkina horren gainetik dago. Birsortutako ibilbideak oraindik **51 sarkada-abisu (gouge)** ditu, babestutako akabera-gainazala zeharkatzen duen lekuetan. Postprozesatzaileak proiektua baztertzen du abisu horiek dirauten bitartean.

Mekanizatzeko lotura batean, ezarri lasaiera-altuera pieza gordinaren eta pieza-euskarri guztien gainetik. Lerrokatu plano inklinatua eta haren jatorria nahi den aurpegiarekin, eta ondoren zuzendu ebaketa-sakonera eta ebaketa-muga, babestutako eredu amaitua fresak uki ez dezan. Birsortu erremintaren ibilbidea eta egiaztatu ez dagoela sarkada- (gouge) edo talka-abisurik, post-prozesatu edo mekanizatu aurretik. Pieza gordinaren simulazioak "not judged" (ebaluatu gabe) gisa jakinarazten duen orientazio inklinatuko programa batek ez du segurtasun-egiaztapenik gainditu. Ikus [Egiaztapenak](@/guide/multi-axis/checks.md).

## Errezeta: hiru aldeko bloke bat, 3+1

A mahaia duen makina batean (adibidez, Tormach microARC 4 fitxategia).

1. Lotu blokea ardatz birakarian eta kokatu piezaren zero-puntua haren erdiko lerroan.
2. Eragiketa 1: 2D Pocket edo Face (aurpegiketa) goialdean, inklinaziorik gabe (A0).
3. Eragiketa 2: kopiatu aurrekoa, markatu **Tilted plane (3+2)**, A = 90, B = 0, eta ezarri Plane origin (planoaren jatorria) aurpegi horretako puntuan.
4. Eragiketa 3: gauza bera A = -90 balioarekin.
5. Exekutatu eragiketa bakoitza, eta ondoren Post.

A ardatz bakarreko mahai batean, plano inklinatuaren aukera honek -90 eta 90 gradu arteko A angeluak lortzen ditu. Kontrako aurpegira iristeko, erabili bigarren lotura bat, piezaren **Flip over X** lerrokatzearekin. Lerrokatutako lotura horretan, erabili plano inklinaturik gabeko eragiketa lauak; loturaren lerrokatzea plano inklinatu batekin konbinatzea ukatu egiten da.

## Errezeta: zulo inklinatu bat, 3+2

CamCraft-en Drill (zulaketa) eragiketak ez du inklinaziorik; beraz, bertikaletik kanpoko zulo bat zirkulu-ebaketa gisa egiten da: inklinazio-burua duen makina batean, gehitu **Circular** eragiketa bat (adierazitako zentro eta erradio baten inguruko hutsune zirkularra), markatu **Tilted plane (3+2)**, ezarri A eta B erremintaren ardatza zuloan zehar joan dadin, ezarri Plane origin (planoaren jatorria) zuloaren sarrera-puntuan, eta ezarri sakonera. Angeluan egindako zulaketa-zikloa ez dago inplementatuta.

## Inplementatu gabe

- Zulaketa-ziklo inklinatuak.
- Programa inklinatu bat pieza gordinaren simulazioan ebaluatzea: posea duen programa bat espresuki "not judged" (ebaluatu gabe) gisa jakinarazten da, erreminta bertikal balego bezala ebaluatu beharrean. Goiko irismen- eta kirten-egiaztapenak exekutatu egiten dira hala ere.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
