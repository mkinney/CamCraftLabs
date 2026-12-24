+++
title = "Erremintaren ibilbide-estrategia"
description = "Arbastaketa moldakorra eta konbentzionala, aldeko eta kontrako fresaketa, akabera-estrategiak eta soberako materialaren mekanizazioa."
weight = 3
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Printzipioak

**Arbastaketa konbentzionalak** hutsune bat hustu egiten du, eraztun paraleloetan edo sigi-saga. Izkinetan eta eraztun bat ixten denean, erremintak bat-batean material gehiago hartzen du, eta karga gailurrera igotzen da. Aitzinapena eta sakonera punturik txarrenerako ezarri behar dira.

**Arbastaketa moldakorrak (murgilketa konstantekoak)** ibilbidea moldatzen du erremintaren murgilketa leku guztietan ezarritako muga baten inguruan mantentzeko, bira zorrotzen ordez arkuak erabiliz. Karga egonkorra denez, ebaketa axial sakonagoa eta aitzinapen handiagoa ahalbidetzen ditu, eta higadura ebaketa-zatiaren luzera osoan banatzen du.

**Aldeko fresaketa eta kontrako fresaketa.** Aldeko fresaketan, ukipen-puntuan erreminta aitzinapenaren noranzko berean biratzen da: txirbila lodi hasten da eta mehe amaitzen. Normalean akabera hobea ematen du eta igurtzi gutxiago eragiten du, eta erreminta ebaketarantz tiratzen du; beraz, jokorik (backlash) gabeko makina behar du. Kontrako fresaketa mehe hasten da eta lodi amaitzen, eta erreminta aldendu egiten du. Gainazaleko oxido-azal gogor baten arbastaketan, batzuetan hori da egokiagoa. Aldeko fresaketa da ohiko aukera lehenetsia.

**Akabera-estrategia gainazalaren arabera aukeratzea.** Horma aldapatsuetarako egokiak dira Z maila konstanteei jarraitzen dieten pasadak (ur-lerroa). Eremu leun eta lauetarako egokiak dira gainazalari sigi-saga jarraitzen dioten pasadak, ur-lerroko pasadetan tartea handitu egiten baita gainazala lautu ahala. Hondoetarako egokia da iraganaldi lau bakar bat. 3D pieza gehienek biak behar dituzte: zatitu maldaren arabera, estrategia bakoitzak ondo egiten dituen gainazalen ebaketa egin dezan.

**Soberako materialaren mekanizazioa.** Erreminta handi baten ondoren, materiala geratzen da izkinetan eta eremu estuetan. Erreminta txikiago batekin egindako geroagoko eragiketa bat eremu horietara bakarrik muga daiteke, dena berriro ebaki beharrean.

## CamCraft-ek egiten duena

- **Adaptive** eragiketa mota bat da (2D). Haren **Method** aukerak **Spiral** edo **Trochoidal** hautatzen du, eta Passes fitxan **Optimal load** eta **Stock to leave** daude. Trochoidal metodoak **Max engagement**, **Loop width** eta **Return** (**Auto**, **Microlift** edo **Retract**) ere eskaintzen ditu. **Forward step** Trochoidal Slot eragiketa bereiziari dagokio. 3D hutsuneak ere estrategia moldakor bat du maila bakoitzeko.
- **Climb milling** fresaketa-moten Feeds fitxako kontrol-lauki bat da.
- **3D Finish** eragiketak aukera hauek eskaintzen ditu: Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph eta Flow. **Steep and shallow** aukerak gainazala maldaren arabera zatitzen du, eta alde bakoitzerako ezarpen bat du.
- **Rest roughing** 3D hutsuneko kontrol-lauki bat da: itxiera-eskailera batek mailek zutik uzten dutenaren ebaketa egiten du. Lotze-konfigurazioen artean, lehengaia aurreko konfiguraziotik ekar daiteke, geroagoko egiaztapenek aurrekoak utzi duena ikus dezaten.
- Pencil akabera erreferentziako bola handiago batek ebaki gabe uzten dituen izkina ahurretatik doa.

Moten eta haien ezarpenen zerrenda osoa [Eragiketak](@/guide/operations/_index.md) orrian dago; haien hurrenkera [Eragiketen ordena](@/guide/check-and-post/order-of-operations.md) orrian azaltzen da.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
