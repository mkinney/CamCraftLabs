> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Milling Machine Simulator 2 jokoan probatzea

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Milling Machine Simulator 2 jokoak "Five-axis CNC mill" (bost ardatzeko CNC fresatzeko makina) bat du: Grob G550 baten antolaera duen fresatzeko makina horizontala. CamCraft-ek makina horretarako makina-fitxategi bat du, eta haren programak Fanuc postprozesatzailearekin sortzen ditu. Gida honek azaltzen dizu programa bat nola postprozesatu, jokoan lehen aldiz nola exekutatu eta zer egiaztatu. Lan hau #7522 issue-an jasota dago. Kontatu han zer ikusten duzun.

CamCraft ez da oraindik jokoarekin probatu. Jo programa bakoitza probatu gabetzat, beheko materialik ebakitzen ez duen proba-sorta exekutatu arte.

## Makina

- **Makina-fitxategia:** `Horizontal 5-axis A/B (G550-style, MMS2)` makinen liburutegian (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Ardatzak:** ardatz nagusia horizontala da, Z norabidean. X horizontala da, Y gorantz doa. Mahaia beso kulunkari baten gainean dago (A, X inguruan, -45 eta +225 deg artean). Plater zatitzailea (B) besoaren gainean doa eta mugarik gabe biratzen da.
- **A0 B0 posizioan mahaia gorantz begira dago.** Orduan B lerro bertikalaren (Y) inguruan biratzen da. A90 posizioan mahaiaren aurpegia ardatz nagusira begira dago.
- **Ibiltarteak:** X 510, Y 825, Z 1350 mm (jokoak erakusten dituen zenbakiak).
- **Kontrola:** Fanuc estiloko G kodea, 5 ardatzeko erreminta-puntaren kontrolarekin (`G43.4`). Programak erremintaren punta makinan gordetako piezaren zero-puntuarekiko adierazten du, eta kontrolak A eta B biratzen ditu eta X, Y eta Z mugitzen ditu, punta ibilbidean geratu dadin. Jokoak makinan gordetako piezaren zero-puntua A0 B0 posizioan ezartzen du.

Ezagutzen ez diren balioak EXAMPLE gisa markatuta daude makina-fitxategian, edo ez dira adierazten (ikus "Galdera irekiak").

## Konfiguratu lana CamCraft-en

1. **Makina:** hautatu `Horizontal 5-axis A/B (G550-style, MMS2)` loturarako. Haren postprozesatzailea `Fanuc` da.
2. **Postprozesatzailearen aukera:** Fanuc postprozesatzailearen aukeretan ("Behavior" taldea), ezarri **Tool offset words** aukera **Mounted tool** baliora. Jokoak ardatz nagusian dagoen erremintaren luzera eta erradioa hartzen ditu; beraz, postprozesatzaileak orduan `G43`, `G43.4` eta `G41`/`G42` idazten ditu, `H` hitzik eta `D` hitzik gabe. Aukera honekin postprozesatzaileak higadura-konpentsazioa baztertzen du: jokoak erremintaren erradio osoa aplikatzen du. Komando-lerrotik: `--option toolOffsetWords=mounted`.
3. **Makinan gordetako piezaren zero-puntua (WCS):** programaren X, Y eta Z balioek jokoak A0 B0 posizioan dituenak izan behar dute. Biratu loturaren WCS honela:
   - WCS X makinaren X norabidean doa (ezkerretik eskuinera, mahaiari begira zaudela);
   - WCS Y gorantz zuzentzen da, mahaiaren aurpegitik kanpora (Z gorantz duela modelatutako pieza batean, WCS Y ereduaren +Z da);
   - WCS Z piezatik ardatz nagusirantz zuzentzen da (horizontala).

   Egiaztatu WCS hirukotea bistaratze-leihoan postprozesatu aurretik. Orduan piezaren goiko aurpegira A90 posizioan iristen da. A0 B0 posizioko 3 ardatzeko eragiketa batek ardatz nagusira begira dagoen piezaren aurpegian egiten du ebaketa.
4. **Jatorria:** ahal duzunean, jarri WCS jatorria B ardatzean (plater zatitzailearen, hau da, mahai birakariaren, erdian), adibidez pieza gordinaren goiko aurpegiaren erdian. CamCraft-en indexazio-egiaztapenak berak A eta B lerroak jatorritik igarotzen direla suposatzen du. `G43.4` irteera ez dago horren mende: jokoak punta zuk ezartzen duzun makinan gordetako piezaren zero-puntuarekiko mantentzen du.

## Postprozesatu

Postprozesatu ohi bezala eta gorde programa `.nc` fitxategi gisa. Programak:

- `%` eta `O` zenbaki batekin hasten da, eta `G21` (mm) idazten du;
- `G43.4` aktibatzen du lehen mugimendu inklinatuaren aurretik, eta A eta B `G00`/`G01` blokeetan idazten ditu; aitzinapena mm/min-tan dago (`G94`);
- makinaren A eta B angeluak idazten ditu (A positiboak mahaiaren aurpegia ardatz nagusirantz biratzen du, ikus "Galdera irekiak");
- B-ri 360 deg gainditzen uzten dio: B-k bide laburrena hartzen du azken angelutik; beraz, B 180 zeharkatzen duen iraganaldi batek 190 baliora jarraitzen du, ez da -170 baliora itzultzen;
- eragiketen artean, Z altxatzen du `G91 G28 Z0` bidez eta A eta B zerora itzultzen ditu. Une horretan B 270 edo 360 balioan badago, beste hainbeste biratzen da atzera, Z altxatuta dagoela.

CamCraft-ek uko egiten dio honako hauek postprozesatzeari, eta izenez aipatzen ditu:

- -45..225 deg tartetik kanpoko A bat;
- A edo B bere erremintaren ardatza aldatzen dena baino askoz gehiago biratuko lukeen ebaketa bat. Hori A90 inguruan gertatzen da, non B-k ez baitu esanahirik: ibilbide bat mahaiaren erdiko lerroaren gainetik igarotzen bada erreminta lerro horren norabidean duela, B-k bira erdia egin behar du bertan. Zatitu ibilbidea edo eman erremintari inklinazioa, bertikaletik urruntzeko;
- ziklo finko inklinatu bat (`G81`-`G89`, `G43.4` aktibo dagoela).

## Kargatu jokoan

Kopiatu `.nc` fitxategia jokoak programak irakurtzen dituen karpetara, eta ireki bost ardatzeko fresatzeko makinan. Jokoak blokeak bere pantailan erakusten ditu.

## Lehen proba segurua: materialik ebakitzen ez duen proba-sorta

Erabili lehenik `docs/tester-kits/horizontal-ab-5axis-mms2/` karpetako programak. Punta 100 mm-ko kubo batetik gutxienez 10 mm-ra mantentzen dute, eta ez dute inoiz ebaketarik egiten. Irakurri karpeta horretako README, programa bakoitzak zer egiten duen jakiteko.

1. Jarri 100 mm-ko kubo bat mahaian, B ardatzean zentratuta. Erabili gehienez 10 mm-ko diametroa eta 80 mm-ko luzera duen erreminta bat.
2. A0 B0 posizioan, ezarri G54 kuboaren goiko aurpegiaren erdian. **Lehen exekuziorako, ezarri G54 Y aurpegia baino 100 mm gorago.** Orduan dena kuboaren gainetik 100 mm-ra exekutatzen da.
3. Exekutatu `indexed_faces.nc` **single block** moduan, **aitzinapenaren eta abiadura handiko desplazamenduen override-ak baxu jarrita**, jokoak aukera horiek baditu. Begiratu bloke bakoitza hurrengoa hasi aurretik.
4. Lehen exekuzioa ondo badoa, ezarri G54 Y berriro aurpegian eta exekutatu programa berriz. Gero, exekutatu `tcp_cone.nc` modu berean.

## Zer egiaztatu

- **Programa kargatzen da.** Esaguzu jokoak baztertzen badu `%`, `O0001` lerroa, `G43 Z200.` `H` gabe, edo beste edozein bloke. Eman lerroa.
- **+A noranzkoa.** Lehen `A90.` blokean, mahaiaren aurpegiak ardatz nagusirantz biratu behar du. Kontrako aldera biratzen bada, gelditu: makina-fitxategiaren A zeinua okerra da jokorako.
- **+B noranzkoa.** `indexed_faces.nc` programan, `B90.` blokeak +X aldean (A0 B0 posizioan) zegoen kuboaren aurpegia ardatz nagusira ekartzen du. -X aurpegia etortzen bada, B zeinua okerra da.
- **Erreminta-puntaren kontrola.** `tcp_cone.nc` programan, puntak puntu berean geratu behar du A eta B biratzen diren bitartean. `indexed_faces.nc` programan, goiko aurpegiaren gaineko airean egindako lau karratuek (B0, B90, B180, B-90) kuboaren leku berean egon behar dute.
- **B-k aurrera jarraitzen du.** B 270 balioraino igotzen da alboetan eta 360 balioraino konoan. Ez du atzera biratu behar 180 balioan.
- **Talkarik ez.** CamCraft-ek erremintaren gorputza kuboarekin bakarrik egiaztatu du. Ez du ezagutzen beso kulunkariaren, mahaiaren edo ardatz nagusiaren karkasaren forma. Zaindu horiek A-ren inklinazioa -45 eta 90 aldera doanean.

## CamCraft-ek hemen egiaztatzen ez duena

- `camcraft-sim` tresnak ezin ditu A eta B hitzak dituzten programak irakurri; beraz, pieza gordinaren simulazioa ez da haietan exekutatzen. Probatzailearen sortako probek erremintaren gorputza kuboarekin egiaztatzen dute, beren eredu propioa erabiliz.
- CamCraft-en makina-egiaztapenak A ibiltartea, mugimendu bakoitzaren junturen adarra, eta X, Y eta Z programak adierazten dituen bezala (punta, makinan gordetako piezaren zero-puntuarekiko) ebaluatzen ditu. Ez ditu karroen posizioak ebaluatzen `G43.4` aktibo dagoenean: jokoak punta karroen posizio bihurtzen du, eta CamCraft-ek ez daki non dauden ardatz birakarien zentroak. Egiaztapena gainditzen duen programa bat, hala ere, karro baten mugara irits daiteke jokoan.

## Erantzun gabeko galderak

Erantzun itzazu hemen: #7522. Erantzun bakoitzak makina-fitxategia aldatzen du, eta batzuek programa aldatzen dute.

1. Non dago A ardatzaren lerroa makina-zerotik, eta non dago B mahaiaren zentroa? Zein altueratan dago mahaiaren goialdea B zentroaren gainetik?
2. Zer noranzkotan biratzen da mahaia +A denean eta +B denean?
3. Zein dira X, Y, Z ardatzen (mm/min) eta A eta B ardatzen (deg/min) abiadura handiko desplazamenduen abiadurak eta aitzinapen handiena?
4. Non egiten da erreminta-aldaketa? Non dago makinaren Z0: atzeratze-posizioa al da, mahaitik urrun?
5. Jokoak baztertu edo alde batera uzten al du `H` hitz bat `G43`/`G43.4` blokean eta `D` hitz bat `G41`/`G42` blokean?
6. B-ren bistaratzea 360 deg-ra iristean berriro hasieratik hasten da, ala bira anitzeko balio bat mantentzen du (adibidez 720)?
7. Zein da biraketa-abiadura handiena, eta zenbat erreminta-leku daude?
8. Jokoak onartzen al ditu `%` eta `O` zenbakiaren lerroa programaren hasieran?

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
