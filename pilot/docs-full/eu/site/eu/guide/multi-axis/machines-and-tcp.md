+++
title = "Makinak, zinematika eta TCP"
description = "Mahai-mahai, buru-buru eta inklinazio-buruko makinak, zein ardatz-muga aplikatzen diren, eta postprozesatzaile bakoitzak zer egiten duen inklinazioa duten mugimenduekin."
weight = 1
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Zer esaten dion makina-fitxategi batek CamCraft-i

Makina-fitxategiaren `parts` zuhaitzak ardatz guztiak adierazten ditu, mugitzen diren hurrenkeran. Ardatz birakari motako osagai batek `axis` norabide bat du (zein lerroren inguruan biratzen den), `travel` balio bat gradutan, eta haren azpiko osagaiak. Hortik hiru gauza ondorioztatzen dira:

- **Makinak erremintari inklinazioa ematen dio?** CamCraft-ek geometrikoki erantzuten dio galdera horri. Makina batek inklinazioa eman dezake ardatz birakariren batek Z zutabea ez den norabide bat adierazten badu. C mahai batek (ardatza Z-n zehar) ez du inolako inklinaziorik ematen. Norabiderik adierazten ez duen ardatz birakari batek ez duela inklinaziorik ematen jotzen da: gaitasuna deklaratu egin behar da, ez da inoiz suposatzen.
- **Ardatz birakariak pieza ala erreminta biratzen du?** Zuhaitzean burua azpian duen ardatz birakari batek erreminta biratzen du; bururik ez duenak pieza biratzen du. [Indexatzeko biraketaren egiaztapena](@/guide/multi-axis/checks.md) pieza biratzen duten ardatz birakariei bakarrik aplikatzen zaie.
- **Zer muga aplikatzen dira?** Ardatz birakari bakoitzaren ibiltartea mugimenduz mugimendu ebaluatzen da, eta ardatz linealak beren ibiltarteen arabera ebaluatzen dira.

## Mahaidun, burudun eta inklinazio-burudun makinak

- **Mahai-mahai edo mahaia soilik (trunnion bat edo 4. ardatzeko mahai bat).** Ardatz birakariak pieza biratzen du. Programarekin datozen `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` eta `haas-vf2-hrt210.mch` fitxategiek A mahai bana dute X inguruan. `ac-trunnion-mach4.mch` adibideko trunnion mahaiak A ardatza du X inguruan, C plater bat daramana; haren zenbakiak asmatuak dira. Pieza ardatz birakariaren gainean dago; beraz, piezaren zero-puntuak (work offset) ardatz birakariaren erdiko lerroan egon behar du (ikusi [Lan indexatua](@/guide/multi-axis/indexed.md)).
- **Buru-buru edo inklinazio-burua.** Ardatz birakariek ardatz nagusia daramate; beraz, pieza geldirik egoten da. `tilthead.mch` horrelakoa da: A X inguruan, gero B Y inguruan, gero burua, ardatz bakoitza -120..120 gradura mugatuta.
- **Fresaketa-torneaketa zentroa (motordun erremintak).** `millturn.mch` fitxategiak C ardatz bat du Z inguruan. Ardatz nagusiaren ardatz birakari bat da, motordun erreminten lanetarako eta lan birakarietarako, ez inklinazio bat.

Zergatik den garrantzitsua:

- **Irismena.** Makinaren egiaztapenak ebatzitako ardatz birakarien angeluak haien ibiltarteen arabera ebaluatzen ditu, eta mugimendu linealak beren ibiltarteen arabera.
- **Zer muga aplikatzen diren.** Ardatz birakari bakarra X inguruan duen makina erremintaren ardatzaren bidez ebaluatzen da: adierazitako pose bat, adibidez A0 B180, haren A180 gisa irakurtzen da. Onartutako kate baterako, A X inguruan eta B Y inguruan duena, CamCraft-ek junturen angeluak makina-fitxategiak adierazten duen hurrenkeran ebazten ditu. Postprozesatzaileak, ibiltarte-egiaztapenak eta erreprodukzioak soluzio bera erabiltzen dute.
- **Singulartasunak eta adar-aldaketak.** Onartutako A/B ebazleak junturen aurreko egoerari eusten dio, eta adar-jauzi bat eskatzen duen ebaketa-mugimendua ukatzen du. Hau ez da zenbakizko kontrol guztien ardatz birakarien dinamikaren eredu bat. Probatu programa zenbakizko kontrolaren simulazioan eta egiaztatu makinaren benetako mugak.

## TCP, RTCP eta TCPrik eza

TCP (RTCP edo TCPM ere deitua) zenbakizko kontrolaren modu bat da: programatutako puntua erremintaren punta da, eta kontrolak ardatz linealak mugitzen ditu punta ibilbidean mantentzeko, ardatz birakariak biratzen diren bitartean. Modu hori gabe, programak konpentsazio-mugimendu linealak eduki behar ditu. `tormach.cps` eta `haas.cps` postek mugimendu horiek kalkulatzen dituzte X inguruko A mahai baterako. `mach4.cps` postak indexatutako AC trunnion lana onartzen du; ardatz birakarien aldibereko mugimendua ukatzen du.

Postprozesatzaileak `machine.rtcp` irakurtzen du makina-fitxategitik (egiazkoa da ardatz birakari batek Z-tik kanpoko norabide bat adierazten duenean) eta honako hau egiten du:

| Postprozesatu | Inklinazioa duten mugimenduak |
|---|---|
| `fanuc.cps` | `machine.rtcp` egiazkoa denean, `G43.4 H<tool>` aktibatzen du behin erreminta bakoitzeko, eta ardatz birakarien hitzak modu modalean idazten ditu. Honako hauek ukatzen ditu (abisu zenbatua, postprozesua blokeatuta): inklinazio bat, makinak inklinazioa ematen duen ardatz birakaririk ez duenean; makinak ardatz birakaririk adierazten ez duen letra bat; inklinazio bat ziklo finkoen talde baten barruan; eta -X norabidean adierazitako ardatz birakari bakar bat. |
| `doosan-dnm.cps` | `G43.4` bide bera, `machine.rtcp` egiazkoa denean. Faltsua denean, TCPrik gabeko bide batek A mahai bat bakarrik indexatzen du: makinak edo postprozesatzailearen aukerek deklaratutako kodeak behar ditu ardatz birakaria blokeatzeko eta desblokeatzeko, eta B edo C hitzak ukatzen ditu. |
| `tormach.cps` | TCPrik ez. X inguruko mahai bat eragiketen artean indexatzen da; eragiketa baten barruan biratzen den A ardatz bat `G93` moduan idazten da, postprozesatzaileak kalkulatzen dituen X Y Z mugimenduekin. Ikusi [Lan indexatua](@/guide/multi-axis/indexed.md) eta [4 ardatzeko lan jarraitua](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | TCPrik ez. X inguruko A mahai bat eragiketen artean indexatzen da; eragiketa baten barruan biratzen den A ardatz bat `G93` moduan idazten da, postprozesatzaileak kalkulatzen dituen X Y Z mugimenduekin; beste edozein inklinazio ukatu egiten da. Ikusi [Lan indexatua](@/guide/multi-axis/indexed.md) eta [4 ardatzeko lan jarraitua](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | TCPrik ez. AC mahai-mahai trunnion bat indexatzen du, neurtutako pibot-datuekin. Ardatz birakarien aldibereko mugimendua ukatzen du. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Inklinazioa duten mugimendu guztiak ukatzen dituzte: postprozesatzaile hauek ez dute RTCP irteerarik. |
| `carvera.cps` | Inklinazioa duten mugimendu guztiak ukatzen ditu: postprozesatzailea 3 ardatzekoa da. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Tornurako postprozesatzaileak; `fanuc-lathe.cps` postprozesatzaileak C ardatzeko motordun erreminten atalak kudeatzen ditu, eta A/B hitzak ukatzen ditu. |

Ukatutako inklinazio bat postprozesua blokeatzen duen abisu zenbatua da; beraz, ezin da isilean fitxategi batean sartu.

### Zure zenbakizko kontrolak TCPrik ez duenean

Erabili makinaren benetako konfigurazioa onartzen duen postprozesatzaile bat. TCPrik gabe, `tormach.cps` eta `haas.cps` postprozesatzaileek X inguruko A ardatzaren lan jarraitua onartzen dute, eta `mach4.cps` postprozesatzaileak indexatutako AC lana bakarrik onartzen du. Ez hedatu modu horiek ardatz birakarien beste antolamendu batera.

`doosan-dnm.cps` postprozesatzailearen TCPrik gabeko bidean, lehen indexazioa esplizitua da A0 denean ere, baita erreminta-aldaketa baten ondoren ere. Postprozesatzaileak deklaratutako kodeak behar ditu ardatz birakaria blokeatzeko eta desblokeatzeko. Egiaztatu hautatutako postprozesatzailearen eskakizunak haren irteera erabili aurretik.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
