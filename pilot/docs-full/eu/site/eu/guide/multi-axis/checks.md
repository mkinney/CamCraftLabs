+++
title = "Ardatz anitzeko lanaren egiaztapenak"
description = "Irismena eta ibiltartea, inklinazio-tolerantzia, erremintaren eta erreminta-etxearen talka, indexazioko biraketa, eta zer ukatzen den edo zerk ematen duen abisua soilik."
weight = 5
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Egiaztapen batek ez-seguru gisa markatzen duen edozerk postprozesatzea blokeatzen du. Beheko egiaztapenak ardatz anitzeko lanetan egiten dira. Bakoitzak zer hartzen duen eta zer ez esaten du.

## Makinaren egiaztapena: irismena eta ibiltartea ardatz bakoitzeko

Programa bat postprozesatu aurretik, makinaren egiaztapenak eragiketa guztien cachean gordetako mugimenduak muntatutako makinaren fitxategiaren arabera ebaluatzen ditu, arazo bakoitzeko esaldi bat emanez. Mugimendu inklinatuetarako eta ardatz birakariko mugimenduetarako hau esaten du:

- mugimenduak erremintari inklinazioa ematen dio, baina makinak ez du inklinazio-ardatz birakaririk adierazten;
- mugimenduak ardatz birakari baten letra agintzen du, baina makinak ez du letra horretarako ardatzik adierazten;
- agindutako angelua ardatz birakari horren ibiltartetik kanpo dago (tartea inprimatzen du);
- X-ren inguruko ardatz birakari bakar bat ezin da jarrera horretara iritsi, erremintaren ardatzaren arabera ebaluatuta;
- ardatz nagusiaren C biraketa bat C ardatzik ez duen makina batean, edo haren ibiltartetik kanpo.

Makina batek ardatz baterako ibiltarterik adierazten ez badu, ardatz horretan ez da ibiltartea egiaztatzen ("the unstated-limit law", adierazi gabeko mugaren legea). Egiaztatu zure makina-fitxategiko zenbakiak makinaren eskuliburuarekin. Arazoen kopuruak txostenaren muga gainditzen badu, gainerakoak zenbatu egiten dira.

AC makina batean ibiltarteagatiko ukatzeak programaren jatorrizko mugimendua aipatzen du izenez, erremintaren ibilbidean aurki dezazun.

## Inklinazio-perdoia

Irismen-legeek erreminta zutik dagoela jotzen dute +Z-rekiko inklinazioa 1e-9 radianen barruan dagoenean (`UPRIGHT_TILT_RAD`); beraz, koma higikorreko zaratagatik soilik inklinatutako mugimendua (1e-10 gradu inguru, biratutako lotura batek sor dezakeen bezala) zutik dagoela ebaluatzen da, eta ez du erreminta-etxearen talka faltsurik eragiten. Hori baino handiagoa den benetako inklinazio batek inklinazioa duen erremintaren bidea hartzen du.

## Kirtenaren, erreminta-etxearen eta pieza-euskarriaren talka

Inklinatutako mugimenduetan, egiaztatzaileak erremintaren kirtena eta erreminta-etxea mekanizatu gabeko materialarekin eta piezarekin alderatzen ditu, eta pieza-euskarriaren bandak erremintarekin, mugimendu bakoitzaren posean. Talka bat kirtenaren talka gisa jakinarazten da (behin mugimendu bakoitzeko). 5 ardatzeko eragiketetako Shank avoid aukerak posea talka horretatik kanpora eramaten du Max tilt (inklinazio maximoa) konoaren barruan, talka jakinarazi aurretik.

Biratzen ari den A ardatz bateko Rotary Flow eragiketak ez du jada "spindle housing strikes a fixture" (ardatz nagusiaren karkasak pieza-euskarri bat jotzen du) ukatze faltsurik jasotzen pose erradialak A lerroaren ekuatorea zeharkatzen duenean.

## Erreprodukzioa pieza biratzen duen ardatz birakari batean

Pieza biratzen duen ardatz birakaria duen makina batean (adibidez, A mahai bat), simulazioaren erreprodukzioak benetako zinematika marrazten du. Pieza, pieza gordina eta piezaren lotura adierazitako ardatz birakariaren lerroaren inguruan biratzen dira. Erreminta zutik geratzen da. Aurreko bertsioek erreminta bere puntaren inguruan kulunkatuta marrazten zuten. Bistaratze-aldaketa bat baino ez da: egiaztapen batek ere ez du irakurtzen. Erreprodukzioak pieza gordinaren kutxa soilaren ordez erakusten duen trazatutako pieza gordina ere piezarekin batera biratzen da; beraz, kutxa, pieza eta ebaketaren trazatutako pieza gordina erreferentzia-sistema berean daude, eta pieza gordina ez da lehen zegoen lekuan geratzen pieza biratzen den bitartean.

## Erreprodukzioa inklinazio-burua duen makina batean

Inklinazio-burua duen makina batean, ardatz birakari batek bestea daramanean, postprozesatzaileak inklinazio-kateak ebazten dituen artikulazio-angeluak idazten ditu, eta ibiltartearen egiaztapenak angelu horiek ebaluatzen ditu. Simulazioaren erreprodukzioak ebazpen bera irakurtzen du: ardatz birakarien bandak eta tarteen denborek artikulazio-angeluak erabiltzen dituzte, eta erreprodukzio-aginteen balio-adierazleak angelu horiek adierazten ditu, ez fluxuko A eta B letrak. Inklinazio-katerik gabeko makina ez da aldatzen. Bistaratzeari eta denbora-estimazioari baino ez die eragiten; postprozesatutako hitzak ez dira aldatzen.

<a id="index-swing"></a>

## Indexatzean biraketak ekortzen duen eremua

Pieza biratzen duen ardatz birakari batek (A edo B mahai batek) indexatu aurretik, postprozesatzaileak erreminta makinaren Z seguruko posiziora atzeratzen du. Ondoren, postprozesatzailearen ateak egiaztatzen du altuera horretan erremintaren punta libre geratzen dela, 5 mm-ko tartearekin, ardatz birakariarekin biratzen diren pieza gordinak, piezek eta piezaren loturak ardatz birakariaren lerroaren inguruan ekortzen duten erradiotik kanpo. Lasaiera txikiegia bada, postprozesua ukatu egiten da, eta mezuak arrazoia izenez aipatzen du.

- Ardatz birakariaren `nose_to_axis` behar du (ardatz nagusiaren muturretik erdiko lerrora dagoen distantzia, Z seguruan) makina-fitxategian. Balioa adierazi gabe badago edo baliogabea bada, ukatu egiten da, ateak ezin baitu erakutsi biraketa libre igarotzen dela.
- Ekortzea loturaren pibotetik neurtzen du: ardatz birakariaren lerroko puntu bat (pieza biratzen duten bi ardatz birakarien kasuan, haien lerroak elkartzen diren puntua). Lotura batek adierazten du non dagoen bere WCS jatorria pibote horrekiko: WCS jatorria ken pibotea, mm-tan, dokumentuaren ardatzen arabera. `[0, 0, 0]` balioak adierazten du jatorria pibotean dagoela.
  - **Loturaren orrian.** Egin klik loturaren **Machine** errenkadan. Ardatz birakariaren erdiko lerroaren errenkaden azpian, **WCS origin from the rotary pivot** eremuak `not stated` erakusten du loturak balioa adierazi arte. Markatu **This setup states its WCS origin from the rotary pivot**: balioa X 0, Y 0, Z 0 balioetan hasten da (jatorria pibotean), eta orriak hala dio. Idatzi beste X, Y edo Z bat eremuetan, dokumentuaren unitatean. Aldaketa bakoitza desegiteko urrats bat da, eta laukia desmarkatzeak balioa ezabatzen du. Eremu batek zenbaki finitua ez den testua eta 100000 mm-tik gorako balioa ukatzen ditu, eta zergatia adierazten du; balioa lehen bezala geratzen da.
  - **MCP bidez.** `set_setup_wcs_from_pivot` komandoak `[x, y, z]` hartzen du, eta `null` balioak balioa ezabatzen du. Finitua ez den edo 100000 mm-tik gorakoa den koordenatua eta ezer aldatzen ez duen deia ukatu egiten dira. `get_rotary_stack` komandoak balioa `stated_wcs_from_pivot` gisa irakurtzen du berriro.

  Ekortutako piezaren egiaztapenak, muntatze-aurpegiaren eta pieza-euskarri finkoen aurka (behean), pibote bera erabiltzen du. Postprozesatzaileak ezer adierazten ez duen lotura ukatzen du (`rotary pivot not stated`): WCS jatorriarekiko irakurketa altuegia edo baxuegia izan daiteke pieza-zeroa pieza gordinaren goialdean edo plaka batean dagoenean.
- Ardatz birakariaren lerro horizontal bat ebaluatzen du (X-ren inguruko A, Y-ren inguruko B). Lerro bertikal batek (C) altuera guztiak mantentzen ditu. Lerro inklinatu bat ukatu egiten da, eta mezuak izenez aipatzen du.
- Ez zaio aplikatzen burua daraman ardatz birakari bati (inklinazio-burua).

Ateak, gainera, ekortutako pieza ardatz birakariaren muntatze-aurpegiarekin eta pieza-euskarri finkoekin egiaztatzen du. Makinaren `axis_to_table` balioak ardatz birakariaren erdiko lerrotik haren muntatze-aurpegira dagoen distantzia adierazten du. Talka batek postprozesua ukatzea dakar. Muntatze-aurpegiaren altuera adierazi gabe badago, edo erradioaren egiaztapenak ebaluatu ezin duen altzairuzko elementu finkorik badago, "not judged" (ebaluatu gabe) emaitza ematen da, elementuaren izenarekin. Egiaztatu lasaiera horiek zeuk; "not judged" ez da segurtasun-egiaztapena gainditu izana.

## Ukatua edo abisua soilik

| Baldintza | Emaitza |
|---|---|
| Inklinazioa inklinazioko ardatz birakaririk ez duen makina batean | Makinaren egiaztapenak eta postprozesatzaileak ukatua |
| Ardatz birakariaren angelua makinaren ibiltartetik kanpo | Ukatua |
| Inklinazioa hautatutako postprozesatzaileak onartzen dituen modu indexatu edo aldiberekoetatik kanpo | Postprozesatzaileak ukatua; zenbatutako abisu batek postprozesua blokeatzen du |
| Indexatzeko biraketaren lasaiera txikiegia, edo `nose_to_axis` adierazi gabe | Ukatua; mezuak izenez aipatzen du |
| Kirtena edo erreminta-etxea piezan edo pieza gordinean sartuta | Postprozesua blokeatzen duen abisua |
| Poseak dituen programa baten pieza gordinaren simulazioa | "Not judged" (ebaluatu gabe), izenez adierazita: zutabe-motorrak ezin du inklinazioa duen erreminta ebaluatu; beraz, ez da esaten egiaztapena gainditu denik |
| Ekortutako pieza, adierazitako muntatze-aurpegi baten edo ateak ebalua dezakeen pieza-euskarri finko baten aurka | Talka batek postprozesua ukatzea dakar; geometria ezezagunak "not judged" (ebaluatu gabe) ematen du |
| Adierazitako ardatz nagusiaren gorputza pieza-euskarriaren geometriaren aurka | Detektatutako talka batek postprozesua blokeatzen du |
| Ardatz nagusiaren edo makina osoaren gorputza piezaren eta pieza gordinaren aurka | Ardatz nagusiaren eta pieza-euskarriaren arteko egiaztapenak ez du egiaztatzen |

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
