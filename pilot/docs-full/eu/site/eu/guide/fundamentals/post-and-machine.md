+++
title = "Postprozesatzailearen eta makinaren berezitasunak"
description = "Hasierako blokea, unitateak, erremintaren erdiko puntuaren irteera eta lehen programa makina berri batean egiaztatzea."
weight = 8
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Printzipioak

**Postprozesatzaile bat dialekto bat da.** Erremintaren ibilbide bera modu desberdinean idazten da kontrol desberdinetarako: nola deitzen den erreminta-aldaketa, nola idazten den ziklo finko bat, zein hitz onartzen dituen kontrol batek lerro bakarrean.

**Hasierako bloke seguru bat.** Programa batek ez luke aurrekoak utzitakoaren mende egon behar. Lehen blokeak moduak esplizituki adierazten ditu: posizionamendu absolutua (G90), fresaren erradio-konpentsazioa desaktibatuta (G40), erremintaren luzera-konpentsazioa bertan behera (G49), ziklo finkoak bertan behera (G80), piezaren zero-puntua (G54 eta antzekoak) eta planoa. Ondoren, erreminta-aldaketa eta luzera-konpentsazioa.

**Hazbetea edo milimetroa.** Azken programak hazbetetan utzitako kontrol batek milimetrotako zenbakiak hazbete gisa irakurtzen ditu: 25 aldiko errorea. Unitatea G20 (hazbetea) edo G21 (milimetroa) kodeak adierazten du, bloke propio batean, edozein mugimenduren aurretik, RS-274 arauaren arabera.

**Erremintaren erdiko puntua (TCP) ala ez.** Ardatz inklinagarriak dituen makina batean, kontrolak erremintaren muturra programatutako puntuan eutsi dezake ardatzen inklinazioa aldatzen den bitartean (TCP, RTCP edo TCPM ere deitua, G43.4 bezalako hitz batekin), edo programa ardatzen posizioen arabera idatz daiteke. Hiru ardatzeko makina batek ez du ez bata ez bestea.

**Makina berri baten lehen programa.** Lehenik, exekutatu programa airean, materialik ebaki gabe. Egiaztatu unitateak, piezaren zero-puntuaren eta erremintaren luzeraren balioak makinak gordeta dituenekin alderatuta, ardatz nagusiaren biraketa-noranzkoa, eta nola egiten duen erreminta-aldaketa. Ondoren, jarraitu [frogatze-prozesuarekin](@/guide/fundamentals/proving-out.md).

## CamCraft-ek egiten duena

- **Barneko postprozesatzaileak** script-ak dira. Adibideak: Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera eta Fanuc Lathe. Zure postprozesatzailea ere kargatu dezakezu. Loturak bere postprozesatzailea eta makina aukeratzen ditu; ikus [Loturak](@/guide/set-up/setups.md) eta [Makina motak](@/guide/check-and-post/machines.md).
- **Hasierako blokeak.** Eragiketa bakoitzean, Fanuc familiako postprozesatzaileak hauek idazten ditu: modu absolutua, piezaren zero-puntua, erradio-konpentsazioa desaktibatuta, luzera-konpentsazioa ezeztatuta eta ziklo finkoak ezeztatuta; ondoren, erreminta-aldaketa eta luzera-konpentsazioa. Fanuc eta Haas postprozesatzaileek XY planoa adierazten dute.
- **Unitateak.** Dokumentuaren **Program units** ezarpenak milimetroak edo hazbeteak aukeratzen ditu pantailarako eta postprozesatutako CNC programarako. Makinaren fitxategiak ez du hori aukeratzen. Fanuc eta Haas postprozesatzaileek G21 (milimetroak) edo G20 (hazbeteak) idazten dute bloke propio batean, edozein mugimenduren aurretik. Carvera postprozesatzaileak hazbetetan dagoen dokumentua errefusatzen du, haren firmwareak milimetroak bakarrik onartzen dituelako. Egiaztatu lehen blokea zure zenbakizko kontrolak espero dituen unitateekin.
- **Irteera inklinatua.** Fanuc postprozesatzaileak erremintaren erdiko puntuaren modua (G43.4) aktibatzen du ibilbideak erremintari inklinazioa ematen dionean. Tarteko fluxua honela zehaztuta dago: makina prismatiko mantentzen duen postprozesatzaile batek erregistro inklinatu bat errefusatu egiten du, beste modu batera interpretatu beharrean ([fluxuaren zehaztapena](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Ikus [Makina motak](@/guide/check-and-post/machines.md) eta [Ardatz anitzeko eragiketak](@/guide/multi-axis/operations-multiaxis.md).
- **Makinen fitxategiek** datuak adierazten dituzte (ardatzen ibiltartea, ardatz nagusiaren abiadura-tartea, erreminta-aldagailua, hariztatze zurruna, hozgarriaren kodeak), eta programa adierazitako datu horien arabera egiaztatzen da. Makinaren fitxategi batek ez du bermatzen benetako makina bat segurua denik: egiaztatu haren zenbakiak eskuliburuarekin. Makina berri bat nola dokumentatu [makinak gehitzeko gidan](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) azaltzen da.

Postprozesatzailearen irteera beti lehen zirriborro bat da. Irakurri lehen programa lerroz lerro zure zenbakizko kontrolaren eskuliburuarekin alderatuz, exekutatu aurretik. Ikus [Postprozesatzea](@/guide/check-and-post/posting.md).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
