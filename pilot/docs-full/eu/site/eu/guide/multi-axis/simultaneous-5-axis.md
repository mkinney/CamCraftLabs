+++
title = "5 ardatzeko aldiberekoa"
description = "Swarf, fluxua, ingerada eta arbastaketa, erremintaren ardatza mugitzen dela: aurreranzko inklinazioa, alboko inklinazioa eta inklinazio-muga."
weight = 4
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

5 ardatzeko lan simultaneoan, **erremintaren ardatza piezarekiko mugitzen da**, ardatz linealak jarraitzen duten bitartean. Makinak burua, pieza edo biak bira ditzake. CamCraft-ek zortzi eragiketa ditu horretarako: 5 ardatzeko ingerada, 5 ardatzeko paraleloa, 5 ardatzeko fluxua, Swarf, Swarf aurreratua, ardatz anitzeko arbastaketa, ardatz anitzeko ingerada eta ardatz anitzeko bizarrak kentzea, guztiak **Multi-axis** taldean. Eragiketa bakoitzaren ezarpenak, balio lehenetsiak, aurreranzko inklinazioa, alboko inklinazioa, gehieneko inklinazioa, kirtenaren talkak saihestea eta errefusak [Ardatz anitzeko eragiketak](@/guide/multi-axis/operations-multiaxis.md) erreferentzian daude. Orri honek erreferentzia horrek kanpoan uzten duena azaltzen du: makinak eta postprozesatzaileak eskaini behar dutena, egiaztapenak eta errezeta bat.

## Behar dena

- Bi norabidetan inklinazioa egiten duen makina bat: `tilthead.mch` da inklinazioko bi ardatz birakari dituen hornitutako fitxategi bakarra. Adibideko `ac-trunnion-mach4.mch` erro-mahaiak (trunnion) inklinazioa A-rekin egiten du eta pieza C-rekin biratzen du, baina haren `mach4.cps` postprozesatzaileak mugimendu simultaneoa errefusatzen du. Doosan eta microARC 4 fitxategiek A mahai bakarra dute, eta A-ren zeharkako planoan dagoen jarrera batera baino ezin da iritsi; makinaren egiaztapenak errefusatu egiten du iritsi ezin den jarrera.
- TCP idazten duen postprozesatzaile bat: `fanuc.cps` edo `doosan-dnm.cps`. Hornitutako beste postprozesatzaile bakar batek ere ez du 5 ardatzeko modu simultaneo hau. Tormach eta Haas postprozesatzaileek A X-ren inguruko lan jarraitua onartzen dute, baina hori beste modu bat da. Mach4 postprozesatzaileak AC lan indexatua baino ez du onartzen. Haas postprozesatzaileak atal simultaneo bat ere idazten du A B erro-mahai batean TCPrik gabe: artikulazioen posizioak berak kalkulatzen ditu eta G93 alderantzizko denboran idazten ditu (ikus [Postprozesatzea](@/guide/check-and-post/posting.md)).

## Egiaztapenak (Checks)

Ikus [Egiaztapenak](@/guide/multi-axis/checks.md). Laburbilduz: makinaren egiaztapenak jarrera-mugimenduak ardatz birakarien ibiltartearekin alderatzen ditu, inklinatutako erremintaren irismen-arauek kirtena eta erreminta-etxea piezarekiko eta pieza-euskarriekiko egiaztatzen dituzte, eta pieza gordinaren simulazioak ez ditu erreminta-jarrerak dituzten programak epaitzen.

## Errezeta: horma erregelatu baten akabera Swarf erabiliz

1. Muntatu `tilthead.mch` makina-fitxategia, eta erabili harekin `fanuc.cps` edo `doosan-dnm.cps` postprozesatzailea.
2. Inportatu horma erregelatua duen pieza bat (pala-formako edo konikotasuna duen alboko horma).
3. Gehitu **Swarf** punta esferikoko erreminta batekin. Utzi aurreranzko inklinazioa eta alboko inklinazioa zero balioan, ezarri Max tilt 90 baliora, eta utzi **Stepover** hutsik, Cusp height balioak ezar dezan.
4. Exekutatu. Modeloak kurbadura bikoitza badu, errefusa-mezuak berariaz aipatzen du; erabili orduan **5-Axis Parallel**.
5. Postprozesatu, eta gero irakurri makinaren egiaztapena eta abisu guztiak moztu aurretik.

## Inplementatu gabe

- Edozein makina-konfiguraziotarako singularitateak saihesteko metodo orokorra. Onartutako A/B artikulazio-ebazleak aurreko egoera mantentzen du eta ebaketan adar-aldaketak errefusatzen ditu, baina ez du kontrol guztien ardatz birakarien dinamika modelatzen.
- Makinaren gorputzen talken simulazio osoa. Adierazitako ardatz nagusiaren gorputz bat pieza-euskarriaren egiaztapenetan sartzen da; horrek ez du frogatzen makinaren buru, mahai, kable edo beste osagai guztiekiko lasaiera dagoenik.
- Erreminta-jarrerak dituen programa bat pieza gordinaren simulazioan epaitzea.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
