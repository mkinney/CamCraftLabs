+++
title = "Txirbilak ateratzea eta hozgarria"
description = "Ebaketa sakonetatik txirbilak ateratzea, eta CamCraft-ek idazten dituen hozgarri-ezarpenak."
weight = 5
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Printzipioak

**Txirbilek ebaketatik atera behar dute.** Hutsune edo arteka sakon batean geratzen den txirbila berriro ebakitzen da, eta beste ebaketa horrek ertza berotzen du, gainazala markatzen du eta erreminta trabatu dezake. Arriskua handitu egiten da sakonerarekin, arteka estuekin (txirbilek nora joanik ez dutenean) eta material itsaskorrekin.

**Hutsune eta arteka sakonak.** Egin ebaketa sakonera mugatuko urratsetan, ildasken luzera osoa erabili beharrean. Arteka batean, txirbilek ildaskaren kanala baino ez dute irteteko; beraz, erabili ebaketa arinagoa, iraganaldi-sakonera txikiagoa edo ildaska gutxiagoko erreminta.

**Etenkako zulaketa.** Zulo sakon batean, barautsa partzialki edo erabat atzeratzen da zulaketa-urratsen artean, txirbilak ateratzeko eta hozgarria puntaraino iris dadin. Diametro gutxi batzuk baino sakonagoa den zulo batek normalean hori behar du.

**Airea, lainoa edo zorrotada.** Zorrotadako hozgarriak hoztu egiten du eta txirbilak garbitzen ditu, eta egokia da altzairurako eta ebaketa sakonetarako. Lainoa arinagoa da. Aire-zorrotada batek txirbilak garbitzen ditu eta hozgarri etenkariak karburoan eragiten duen talka termikoa saihesten du; aukera arrunta da aluminiorako eta plastikoetarako. Erreminta barrutik doan hozgarriak likidoa zulo sakon baten muturreraino eramaten du.

## CamCraft-ek egiten duena

- **Etenkako zulaketa.** Zulaketa-eragiketaren **Cycle** aukerak **Peck** eskaintzen du txirbila hausteko eta **Deep peck (full retract)** etenaldi bakoitzean erreminta guztiz ateratzeko, zulaketa-, hariztatze- eta mandrinaketa-zikloekin batera. **Peck depth** aukerak sakonera-urratsa ezartzen du. **Dwell at bottom** aukera onartzen duten zikloei aplikatzen zaie.
- **Stepdown** aukerak maila bakoitzeko sakonera mugatzen du hutsuneetan eta artekatan.
- **Coolant** eragiketa bakoitzean aukeratzen da: **Off**, **Flood**, **Mist**, **Air** edo **Through tool**. Postprozesatzaileak makinaren beraren kodea aktibatzen du eragiketarako. **Air** likidorik gabe txirbilak garbitzen dituen aire-zorrotada bat da. Makinak koderik adierazten ez duen aukera batek, adibidez airea aire-sarrerarik ez duen makina batean, edo erreminta barrutiko hozgarria halakorik ez duen makina batean, postprozesatzea blokeatzen du eta aukera hori izenez aipatzen du, kode bat asmatuta idatzi beharrean. Hozgarri-moduak makina-fitxategiak deklaratzen ditu; ikusi [Makina motak](@/guide/check-and-post/machines.md). Hozgarri bakarra airea duen makina batek **Air** aukerarekin hasten ditu eragiketa berriak.
- **Lehenetsitako balioa makinatik dator.** Eragiketa berri bat bere makina-fitxategiak lehenetsi gisa adierazten duen hozgarriarekin hasten da. Grbl, grblHAL, TinyG eta Sienci AltMill router-ek **Off** aukerarekin hasten dituzte eragiketa berriak: zaletuen router gehienek ez dute zorrotadako hozgarririk, eta haien M8 pina askotan konektatu gabe dago edo beste zerbait kontrolatzen du. Flood eta Mist aukeran jarraitzen dute horiek dituen router batentzat. Lehenetsirik adierazten ez duen makina-fitxategi batek **Flood** aukerarekin hasten ditu eragiketa berriak, edo bere lehen hozgarriarekin, zorrotadakorik adierazten ez badu. Eragiketa batek gordeta duen hozgarriari eusten dio; beraz, lehendik dagoen dokumentu bat lehen bezala postprozesatzen da.
- **Dokumentu batek makinaren kopia propioa gordetzen du.** Lehenetsitako balio hau egon aurretik gordetako dokumentu batek oraindik ere **Flood** aukerarekin hasten ditu eragiketa berriak. Aukeratu berriro makina makina-hautatzailean, haren lehenetsia hartzeko.

CamCraft-ek ez du txirbilik modelatzen; beraz, ezin dizu esan arteka bat txirbilez trabatuko den. Aztertu lehen ebaketa.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
