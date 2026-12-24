+++
title = "Programa baten proba"
description = "Simulazioa, egiaztatzea eta haren errefusek zer esan nahi duten, hutsean proba, blokez bloke exekutatzea eta lehen piezaren egiaztapena."
weight = 7
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Printzipioak

Programa bat baieztapen bat da: ibilbide bat segurua dela eta material egokia kentzen duela. Frogatu etapaka, etapa bakoitza talka bat baino merkeagoa izanik:

1. **Simulate**: simulatu pieza gordinaren ebaketa, eta alderatu emaitza modeloarekin.
2. **Hutsean proba** egin makinan, ardatz nagusia geldirik eta erreminta piezatik ondo gora dela (adibidez, Z-ko konpentsazioa igota), eta begiratu ibilbide osoa ustekabeko edozer antzemateko.
3. **Blokez bloke** exekutatu lehen ebaketak: lerro bat aldiko, aitzinapenaren eta abiadura handiko desplazamenduaren override-ak jaitsita, eskua gelditzeko botoian, eta geratzen den distantziari begira.
4. **Lehen pieza.** Egin pieza baten ebaketa, neurtu, eta orduan bakarrik ekoitzi sorta.

Softwareak eman zaizkion modeloaren, pieza gordinaren, erremintaren eta makinaren datuak egiaztatzen ditu. Ezin du ikusi sartzea ahaztu zaizun brida bat, ezta erreminta-luzera oker bat ere.

## CamCraft-ek egiten duena

- **Simulate** aukerak programa exekutatzen du pieza gordinaren gainean. **Deviate** aukerak koloreztatu egiten du non geratzen den materiala edo non egin duen programak ebaketa piezan, eta **Frame rest** eta **Frame gouge** aukerak bakoitzaren lekurik txarrenera doaz. **Paths** aukerak cachean dauden erremintaren ibilbideak batera erakusten ditu.
- **Verify** **Post** egitean exekutatzen da. Programa idazten du soilik eragiketa guztiak sortuta eta eguneratuta daudenean, batek ere blokeatzen duen abisurik ez duenean, eta programa osoak egiaztapena gainditzen duenean: piezan nahi gabeko ebaketarik ez, pieza-euskarri bat jotzen duen mugimendurik ez, pieza gordinean zehar doan abiadura handiko desplazamendurik ez, eta muntatutako makinak adierazten duen mugaren bat gainditzen duen mugimendurik ez. Ikus [Postprozesatzea](@/guide/check-and-post/posting.md).
- **Errefusa batek zer esan nahi duen.** Mezuak eragiketa eta arazoa izendatzen ditu. Nahi gabeko ebaketagatiko errefusa batek esan nahi du simulatutako fresak modeloaren materiala kendu duela; abisu batengatiko errefusa batek markatutako mugimenduak izendatzen ditu, eta horiek ikuspegi-leihoan markatuta daude. Mezu arrunten taula [Errefusa bat irakurtzea](@/guide/reference/refusals.md) eta [Arazoak konpontzea](@/guide/reference/troubleshooting.md) orrietan dago.
- **Zergatik errefusatu, abisatu beharrean.** Elkarrizketa-koadro bateko abisu bat klik eginez saihesten da, eta programa hala ere postprozesatzen da. Irteerak erreminta piezaren edo pieza-euskarri baten barrura eraman dezakeenean, CamCraft-ek ez du ezer idazten, eta lehendik dagoen edozein fitxategi ukitu gabe uzten du. Aholku-oharrak eragiketan agertzen dira, postprozesatzea blokeatu gabe. Adibideak: gandorren kalitatea, haztagailuaren bilaketa-distantzia, artekaren irismena, sarreraren aukera eta murgilketa. Irakurri ohar horiek ebaketa egin aurretik; ohar batek ez ditu talka-egiaztapenak ordezkatzen.
- **"Not judged" (ebaluatu gabe) ez da "fine" (ondo).** Ezkutuko materialaren eskaneatze bat bere aurrekontu-mugara iristen bada, ebaluatu gabe gisa jakinarazten da eta postprozesatzea blokeatzen du. Ez da inoiz hartzen geratzen den materiala zero balitz bezala. Programaren pieza gordinaren simulazioa ezin bada osatu, arrazoia jakinarazten du. Postprozesatzen jarraitu daiteke soilik eragiketen egungo egiaztapenek programa estaltzen dutenean eta eskatutako gainerako egiaztapenak gainditzen direnean; bestela, errefusatu egiten da. Envelope moduan, hondo laueko fresa baten edo fresaketa-erreminta toriko (bull nose) baten ebaketa zuzena, erreminta inklinatu gabe egiten dena, modeloaren solidoarekin alderatzen da, nahi gabeko ebaketak bilatzeko; erreminta horiekin egindako edozein arkuk edo erreminta inklinatuta egindako edozein ebaketak segurtasunaren aldera huts egiten du, nahi gabeko ebaketa gisa. Fresa horiekin egindako 3D Finish Waterline baten kasuan, Envelope-k ondoren geratzen den materiala neurtzen du: mailen arteko maila-markak gandor-ohar gisa agertzen dira, eta fresa baino estuagoa den izkina bateko materiala izendatu egiten da (MCP mota `rest_unformed`) eta postprozesatzea blokeatzen du. Hondo laueko fresaren edo fresaketa-erreminta torikoaren beste edozein ebaketatan, Envelope-k ez du geratzen den materiala neurtzen. Inklinatu gabeko erremintaren geometria-egiaztapena amaitu ondoren, `flat or bull-nose rest unmeasured from move <n>` jakinarazten du (MCP mota `rest_unjudged`) eta postprozesatzea blokeatzen du, geratzen den materiala zerotzat hartu beharrean. Ebaluatu ezin den arku batek edo erreminta inklinatuta egindako ebaketa batek, aldiz, nahi gabeko ebaketa bat jakinarazten du, geratzen den materialari buruzko abisu hori gabe. (3D Finish-ek hondo laueko fresa edo fresaketa-erreminta torikoa bere Waterline ereduan bakarrik onartzen du; fresaketako beste Envelope eragiketek oraindik fresa esferikoak behar dituzte.)
- **Fresa esferikoa iritsi ezin den materiala.** Fresa esferikoa inklinatu gabe egindako iraganaldi batean, piezaren beraren materialaren azpian ezkutatutako materiala (zeharkako zulo itxi bat, azpijan bat), fresaren goitik beherako ezein posiziok haren gaineko piezan ebaketa egin gabe ukitu ezin duena, bere sakonerarekin eta lekuarekin izendatzen da (MCP mota `beyond_reach`) eta ez du postprozesatzea blokeatzen: beste lotura batek edo azpijanetarako fresa batek egin behar du haren ebaketa. Fresa inklinatuta egindako iraganaldi batean, material hori iraganaldiaren ondoren geratzen den materiala izaten jarraitzen du eta postprozesatzea blokeatzen du; lepodun fresa esferiko batean, irismena lepoan amaitzen da, beraz lepoa azpitik pasa litekeen sabai baten azpiko materialak ere postprozesatzea blokeatzen du.
- **Lotura-orriek** lotura bakoitzaren erremintak zerrendatzen dituzte aldaketa-hurrenkeran, estimatutako denborarekin, operadorearentzat.

Egiaztapen guztiak gainditzea ez da berme bat. Egin goiko hutsean proba, blokez bloke exekuzioa eta lehen piezaren urratsak edozein programa berritan.

## Pieza gordinaren simulazioa CamCraft-en

Puntu hauek azaltzen dute pieza gordinaren simulazioak zer egiten duen bertsio honetan:

- Lotura aktiboaren Stock errenkada Browser-ean ezkutatuta dagoenean, simulazioaren erreprodukzio-kontrolen azpiko lerroak hau dio: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Pieza gordina ezkutatuta dago, beraz ez da material-kentzea erakusten. Erakutsi Stock errenkada Browser-ean ikusteko.)
- Programak lotura bat baino gehiago duenean, simulazioak mekanizatu gabeko pieza gordina erakusten du. Hau bistaratzeko bakarrik da. Erreprodukzio-txartelak "Uncut stock shown (display only)" (mekanizatu gabeko pieza gordina erakusten da, bistaratzeko bakarrik) dio, eta bistaren gaineko lerroak eragiketek erabiltzen duten pieza gordina izendatzen du, adibidez "the operations of Setup2 use what Setup1 leaves behind" (bigarren loturaren eragiketek lehenengoak uzten duena erabiltzen dute). Horrelako lotura baten ezarpen-orriak ere hala dio.
- Eremu-motorrak erreminta zabal baten iraganaldi luzeen eta murgiltze sakonen ebaketa zatika egiten du. Erreminta zabal baten mugimendu labur batek ere ebaketa egiten du. Lehen, eremu-motorrak errefusatu egiten zituen zutabe-motorrak ebakitzen zituen mugimenduak.
- Gelaxka kopuru oso bat baino koma higikorreko urrats batzuk luzeagoa den pieza gordinaren alde batek ez du zutabe, xafla edo epai-gelaxka gehigarririk jasotzen.
- Lagin-sarearen gainean dagoen ebaketa-hondo bat solido itxi baliodun bat osatzen duen sare bihurtzen da marching tetrahedra metodoaren bidez, baita haren laginek bi zeinuetako balio oso txikiak irakurtzen dituztenean ere.
- Sare itxiaren egiaztapenak lau aurpegi edo gehiagoko ertz bat errefusatzen du, ez soilik aurpegi kopuru bakoitia duena. Horrelako sare batean, marching tetrahedra metodora jotzen da.
- Pieza gordinaren esportazioak mekanizatutako pieza gordinaren sarea solido itxi gisa idazten du, baita haren izkinak STL fitxategiaren koma higikorreko zehaztasuna baino hurbilago daudenean ere. Idatzi aurretik, fitxategian bat egiten duten izkinak batu eta egiaztatu egiten ditu.
- Amaitutako pieza zeharkatzen duen fresaketako abiadura handiko desplazamendu bertikal bat blokeatu egiten da. Akaberaren cache zaharrak berriro sortu behar dira.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
