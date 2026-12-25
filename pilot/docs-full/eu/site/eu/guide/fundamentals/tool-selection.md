+++
title = "Erreminta-hautaketa eta irismena"
description = "Iristen den erremintarik laburrena aukeratzea, eta CamCraft-ek irismena eta erreminta-etxeak nola egiaztatzen dituen."
weight = 2
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Printzipioak

**Iristen den erremintarik laburrena.** Erreminta baten zurruntasuna euskarririk gabeko luzeraren kuboarekin jaisten da. Erabili erremintarik laburrena eta hegalkinik txikiena (erreminta-etxearen aurpegitik puntarainoko luzera) elementurik sakonenera iristen dena, erreminta-etxearentzako lasaiera utziz. Ikus [Zurruntasuna](@/guide/fundamentals/rigidity.md).

**Diametroa piezaren arabera.** Erreminta batek ezin du bere erradioa baino zorrotzagoa den barne-izkinaren ebaketa egin; beraz, barne-izkinako erradiorik txikienak mugatzen du izkina horren akabera egiteko erremintarik handiena. Arbastaketan erreminta handiagoa erabil daiteke; ondoren, txikiago batek geratzen dena garbitzen du (aurreko erremintak utzitako materialaren mekanizazioa, ikus [Erremintaren ibilbide-estrategia](@/guide/fundamentals/toolpath-strategy.md)). Hutsune estu batean, erreminta zabalerarik estuenean ere sartu behar da, mugitzeko lekuarekin.

**Ildaskak eta materiala.** Ildaska gutxiagok leku gehiago uzten dute txirbilentzat, eta hori egokia da material bigun eta itsaskorretarako eta arteka sakonetarako. Ildaska gehiagok aitzinapen handiagoa ahalbidetzen dute hortzeko aitzinapen berarekin, eta akabera finagoa ematen dute material gogorragoetan. Karburoa HSS baino azkarrago eta zurrunago aritzen da, baina errazago ezpaltzen da talken eraginez.

**Erreminta-etxearen lasaiera.** Erreminta-etxea ebaketa-erreminta baino zabalagoa da. Horma batean behera edo hutsune baten barrura iristean, erreminta-etxeak edo kirtenak pieza edo brida bat jo dezake, puntak jo baino lehen.

## CamCraft-ek egiten duena

Erreminta batek bere diametroa, ebaketa-zatiaren luzera, kirtenaren diametroa eta luzera, erreminta-etxearen diametroa eta luzera, hortz-kopurua, ebaketa-ertzaren materiala eta erdian ebaketa egiten duen ala ez gordetzen du. Erreminta-etxea modelatutako gorputz bat, sare bat edo marraztutako profil bat ere izan daiteke, eta orduan egiaztapenek gorputz hori irakurtzen dute, zilindro soil baten ordez.

- **Zulaketan, irismena sortze-unean egiaztatzen da.** Barauts bat ezin da materialean bere ildaskaren luzera erabilgarria baino sakonago sartu, eta haren erreminta-etxeak pieza gordina ukitu gabe geratu behar du mugimendu guztietan. Bi egiaztapenek ukatu egiten dute, dagokiona izenez aipatuta, ibilbidea postprozesatzailera iritsi baino lehen.
- **Fresaketako irismen-oharrek** erremintaren ebaketa-zatiaren luzera baino sakonago ebaketa egiten duen hutsune-, Adaptive, Offset edo 2D contour eragiketa bat identifikatzen dute. Oharrak berez ez du postprozesatzea gelditzen; hori kirtenaren eta erreminta-etxearen talka-egiaztapenek erabakitzen dute.
- **Talkak simulatutako programan egiaztatzen dira.** Simulazioak markatu egiten ditu kirtena edo erreminta-etxea materialean zehar doan mugimenduak, mugimendu batek erreminta pieza-euskarri batean zehar daraman lekuak, eta abiadura handiko desplazamendu bat pieza gordinean zehar doan lekuak. Markatutako mugimenduak ikuste-leihoan nabarmentzen dira, eta markak dituen programa ez da postprozesatzen. Mugimendu bat bere puntu bakoitzaren altueran irakurtzen da, arkuak eta helizeak barne: zulo baten hondotik gora egiten duen atzeratze helikoidal bat edo haria fresatzeko erreminta bat aipatu egiten da haren kirtena edo erreminta-etxea horma baten ondotik hormaren goialdea baino beherago pasatzen den lekuan, eta horma baten ondoan, hura libratu ondoren bakarrik jaisten den arkua ez da aipatzen.
- **Makinaren erreminta-mugak** (biltegiak onartzen dituen erreminta-luzera eta -diametroa) muntatutako makinarekin egiaztatzen dira, makinak adierazten dituenean.

CamCraft-ek ez duena da "pieza honetako barne-erradiorik txikiena zure erremintaren aldean" adierazten duen txosten bereizi bat. Izkina baterako handiegia den erreminta batek materiala uzten du han, besterik gabe; **Deviate** aukerak geratutako materiala erakusten du, eta erreminta txikiago batekin egindako soberako materialaren mekanizazioak ken dezake.

Ikus [Eragiketak](@/guide/operations/_index.md) eta [glosarioa](@/guide/reference/glossary.md) erreminta-etxearen eta hegalkinaren terminoetarako.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
