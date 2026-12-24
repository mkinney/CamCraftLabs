+++
title = "Piezaren lotura eta finkagailuak"
description = "Tornuzilak, plakak, osagarriak, platerak eta inportatutako finkagailuak, eta egiaztapenek haiekin egiten dutena."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Finkagailua makinak jo behar ez duen altzairua da. CamCraft-ek talka-egiaztapenetan mantentzen du: postprozesuaren aurreko kontrolak finkagailuak uneko egoeran irakurtzen ditu; beraz, tornuzil-baraila edo brida bat joko lukeen erreminta edo erreminta-etxea errefusatu egiten da, mezuan izena aipatuta, ezer postprozesatu aurretik. Piezaren lotura modelatuta lortzen da egiaztatu ondorengo emaitza fidagarria izatea. Finkagailu bat ez da inoiz mekanizatzen; iturburutzat finkagailu bat duen eragiketa errefusatu egiten da.

Beheko guztia nabigatzaileko konfigurazioaren {{ <icon name="tree-fixture" /> }} **Fixtures** nodoan gehitzen da (konfigurazio bakoitzak bereak ditu), eta kokatze edo edizio bakoitza desegiteko urrats bakarra da. Ekintza bakoitzak MCP tresna bat ere badu, mota bakoitzaren azpian izendatua.

## Barneko tornuzilak

**Add built-in vise…** aukerak elkarrizketa-koadro bat irekitzen du, neurrien zerrenda batekin (barailaren zabalera) eta **5-axis self-centering** zerrenda batekin. Tornuzil estandar batek baraila finko bat eta baraila mugikor bat ditu; tornuzil auto-zentratzaile batek bi barailak bere zentrorantz ixten ditu, eta, beraz, totxoa zentratuta geratzen da. **Place** botoiak makinan jartzen du, konfigurazioaren totxora egokituta: elkarrizketa-koadroak erakusten du, kokatu aurretik, non geratuko den tornuzila eta zenbat irekitzen diren barailak, edo adierazten du konfigurazioak oraindik ez duela totxorik (**Open the Stock page** aukera eskaintzen du). **Fit to the stock** markatuta dagoenean, **Turn about Z (yaw)** eremuak laurden-biraketak onartzen ditu (`0`, `90`, `180` edo `270` gradu), barailek Y edo X norabidean estutu dezaten; totxoa uneko biraketan zabalegia bada eta 90 graduko biraketa batekin sartuko balitz, errefusatze-mezuak biraketa hori aipatzen du.

Tornuzilaren errenkadan, **Jaw opening** eremuak, **Set opening** botoiarekin, barailen irekidura editatzen du, eta **Open to stock** aukerak baraila mugikorra totxoaren kontra ixten du. MCP: `add_builtin_vise` (aukerako `turn_deg` parametroarekin, `fit_to_stock` egia denean), `set_vise`.

## Osagarriak

**Add accessory…** aukerak altxagarri paraleloak, 1-2-3 bloke bat, mailakatutako bloke bat, xafla-brida bat edo baraila bigun bat gehitzen du; bakoitza geroago editatu ditzakezun kota gutxi batzuetatik sortzen da. MCP: `add_accessory`, `set_accessory`.

Baraila bigun bat aurrez definitutako bederatzi neurri estandarretako batetik abiatu daiteke: 4 in-eko barailak, 4 x 2 x 1 eta 4 x 1.5 x 1 neurrikoak; 5 in-eko baraila bat, 5.2 x 2 x 1 neurrikoa; 6 in-eko barailak, 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 eta 6 x 2.5 x 1 neurrikoak; eta 8 in-eko barailak, 8 x 3 x 1 eta 8 x 3 x 1.5 neurrikoak (luzera x altuera x lodiera, hazbetetan). Zerrenda erosotasunerako da, ez da saltzaile baten katalogoa. Barailak bere torlojuen zentroen arteko distantzia, bere torlojua (testu arrunta, gehienez 40 karaktere) eta bere materiala ere gordetzen ditu: `aluminum` edo `steel`. Torlojuen zentroen arteko distantziak positiboa eta barailaren zabalera baino txikiagoa izan behar du. Oraindik ezerk ez du materiala irakurtzen. MCP: `add_accessory` tresnak `preset` onartzen du; `add_accessory` eta `set_accessory` tresnek `bolt_centres`, `screw` eta `material` onartzen dituzte. Proiektu zaharragoak aldaketarik gabe kargatzen dira.

![Sei hazbeteko barneko tornuzila totxoa altxagarri paraleloen gainean eusten, aurpegiketa- eta ingerada-ibilbideak barailak jo gabe](../../../images/guide/workholding-vise-toolpath.png)

Elkarrizketa-koadro berak torno-plater bat gehitzen du: 3 barailako platera, 4 barailako platera edo pintza-platera. **Fit to the stock** markatuta dagoenean, platera konfigurazioaren totxo biribilaren gainean ixten da, bere aurpegia totxoaren beheko aldean dela; totxoa biribila denean, laukia markatuta irekitzen da. Barailadun platerak beste bi aukera ditu:

- **Grip**: **Outside** (barailak piezaren gainean ixten dira) edo **Inside (in a bore)** (barailak piezaren mandrinaketaren barruan irekitzen dira; helduleku-diametroa mandrinaketa horrena da, eta barailak hortik barrualderantz hedatzen dira). Barruko heldulekua posizio bidez kokatzen da, totxoak ez baitu bere mandrinaketa adierazten.
- **Step height** eta **Step depth**: baraila mailakatuak. Pieza mailaren gainean pausatzen da; beraz, egokitutako platerearen aurpegia totxoaren azpitik geratzen da, mailaren altuera adina. Utzi biak 0 balioan baraila lauetarako.

## Finkatze-plakak eta tornuzil modularrak

**Add fixture plate…** aukerak saretadun plaka bat (tresneria-plaka) gehitzen du: tamaina, zuloen arteko tartea (zentrotik zentrora), lehen zuloaren desplazamendua eta haria. Saretako kokapenak kalkulu-orri bateko gelaxkak bezala izendatzen dira. Plaka baten errenkadak **Add mod vise pair…** aukera eskaintzen du: baraila-bloke finko bat eta bloke doigarri bat, saretako hautatutako zuloetan torlojuz lotuak, **Place pair** botoiarekin. **Edit jaw block…** aukerak **Set figures** eta **Re-fit to stock** botoiak ditu. Inportatutako plaka baten sareta detektatu daiteke. Barneko plakak solido gisa marrazten dira (zuloak beteta), eta hori da egiaztapenetarako aukera segurua. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Inportatutako finkagailuak eta liburutegia

**Import fixture…** aukerak sare-fitxategi bat edo STEP fitxategi bat irakurtzen du finkagailu gisa. Saltzaile baten modelorako urratsak (unitateen egiaztapena, orientazioa, kokapena) [saltzaileen finkagailuen orrian](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md) daude. **Save fixture to library…** aukerak finkagailu bat gordetzen du (izen bereko sarrera bat ordeztu aurretik galdetu egiten du), eta **Insert from library…** aukerak gordetako bat beste konfigurazio edo dokumentu batean kokatzen du. MCP: `add_fixture`.

Liburutegiko leihoek liburutegiaren fitxategia erakusten dute goialdean, eta botoiak oin finko batean mantentzen dituzte. **Save fixture to library** leihoak kontrol-lauki bat du konfigurazioaren finkagailu bakoitzeko, **Placed by** aukera bat (**Model origin** edo **Bottom centre**) eta aukerako **Note** bat. **Insert from library** leihoak gordetako finkagailuak zerrendatzen ditu, bakoitza bere fazeta kopuruarekin eta oharrarekin, eta finkagailua konfigurazioan non jarriko den zehazten duen datum erreferentzia jasotzen du (X, Y, Z eta hiru biraketa). **Replace in the library** eta **Delete from the library** galderak leihoaren gainean irekitzen dira: ezabatzeak liburutegiaren fitxategia editatzen du, eta ezin da desegin. Enter teklak ez du galdera bat ere erantzuten; egin klik **Replace** edo **Delete** botoian; Utzi botoiak edo Escape teklak leihoa zabalik uzten du eta galdera bakarrik kentzen du.

Kokatu finkagailu bat bere errenkadan **Place…** erabiliz (X, Y, Z eta yaw) edo **Locate part…** erabiliz; azken horrek piezaren aurpegi edo erpin bat finkagailuaren aurpegi edo erpin batekin lotzen du (lotura bat eta hiru artean, adibidez hondo bat, baraila bat eta tope bat). Pieza edo lehengaia finkagailuaren barruan uzten duen kokapen batek abisu bat ematen du, biak izendatzen dituena eta gainjartzetik hurbil dagoen puntu bat adierazten duena. Abisua da, ez ukapena, tornuzil bat sarritan pieza nominal baten gainean itxita marrazten delako.

## Torneaketako piezaren lotura

Platera barneko osagarri bat da (goian), edo inportatutako nahiz liburutegiko finkagailu bat. Utzi **Fixed (does not turn with the part)** desaktibatuta plater baten kasuan, piezarekin batera biratzen baita. Aktibatu kontrapuntu edo mahai baten kasuan: geldirik egoten da ardatz birakari batek pieza biratzen duen bitartean, eta makinaren erreferentzia-sisteman egiaztatzen da.

Torno edo fresaketa-torneaketa zentro (motordun erremintak) bateko konfigurazio batek **Workholding max rpm** ere badu Setups orrian (**Apply rpm** / **Clear rpm**): platerraren edo pintzaren gehieneko balio izendatua. Honela betearazten da:

- Ebaketa-abiadura konstantea (G96) makinaren, erremintaren eta piezaren loturaren gehieneko balioetatik txikienera mugatzen da.
- Muga hori gainditzen duen rpm konstanteko (G97) eragiketa bat postprozesadoreak ukatu egiten du, eta ez du inoiz isilean mugatzen: ebaketa rpm horretarako planifikatu zen, beraz, zuk konpondu behar duzu.
- Pieza C ardatzean biratzea (motordun erremintak) makinaren C ardatzaren abiadura mugarekin alderatuz ebaluatzen da.

MCP: `set_workholding_max_rpm`.

Torno-erreminta-etxe baten gorputza ere konfigurazioaren piezaren loturarekin alderatuz egiaztatzen da: platerraren atzaparrak, piezarekin batera biratzen direnak, eta geldirik dagoen altzairua, hala nola kontrapuntu bat edo luneta finko bat. Pieza X ardatzaren inguruan biratzen duen 4. ardatz bat angelu finko batera biratzen denean, postprozesadoreak egiaztatzen du biratzen ari den piezak ez duela jotzen ardatz birakaria torlojuz lotuta dagoen aurpegia, ezta haren luzeran dauden finkagailu finkoak ere. Talka batek postprozesua ukatzea eragiten du, eta mezuak talka hori izenez aipatzen du; biraketa-egiaztapenak irakurri ezin duen geldirik dagoen altzairua, berriz, ebaluatu gabe gisa izendatzen da.

## Router eta plasma

CamCraft-ek ez du huts-mahairik edo xaflen (slat) mahairik modelatzen. Router batean xafla lau baterako, [Sheet job](@/guide/check-and-post/machines.md) atalak xafla zehazten du, Z zeroa non dagoen (xaflaren goialdean edo mahaiaren babes-ohol ordezkagarrian), aldez aldeko ebaketa babes-oholean zenbat sar daitekeen eta bridekiko lasaiera. Finkagailuak saihestu beharreko altzairua dira; beraz, torloju edo brida bat inportatutako finkagailu edo osagarri-finkagailu gisa modelatu daiteke, eta ezerk ez dio xaflari eusten zure ordez.

## Bigarren konfigurazioak

**New setup** aukerak, **Carry stock and WCS over** markatuta, lehengaia eta piezaren zero-puntu gordea kopiatzen ditu; kokatu berriro kopia, berriro lotzea deskribatzeko. Lehengaiaren iturria aurreko konfigurazioak utzitakoa duen konfigurazio batek bere finkagailuak gorputz eraman horrekin alderatzen ditu. Aurreko konfigurazioak zutik utzitako materialaren barruan dagoen tornuzilaren baraila edo brida bat ukatu egiten da: konfigurazioaren finkagailua aurreko konfigurazioaren "stands inside the stock carried from" (handik ekarritako lehengaiaren barruan dago); beraz, mugitu finkagailua edo egiaztatu berriro lotura.

**Fit to the stock**, **Open to stock** eta altxagarri paraleloen, platerraren eta mod vise tornuzilaren doikuntzek ere gorputz eraman hori erabiltzen dute. Lehen konfigurazioak goiko aurpegia aurpegitu bazuen eta bigarrenak pieza irauli egiten badu, tornuzila aurpegitutako aldearen azpian geratzen da, eta barailak haien artean dagoenaren gainean ixten dira. Aurreko konfigurazioaren eragiketa bat zaharkituta badago, doikuntza ukatu egiten da, eta mezuak eragiketa izenez aipatzen du: sortu lehenik eragiketa hori, edo kokatu tornuzila posizioaren bidez.

Halako konfigurazio batean, barneko tornuzil batek lehengai horren mailan egon behar du. Piezak tornuzilaren hondoan edo hondoaren gainean dauden altxagarri paraleloen gainean egon behar du, eta bi barailek ukitu behar dute. Bestela, Issues txartelak zer dagoen gaizki eta zenbat adierazten du, Fixture egiaztapena ez da gainditzen, eta postprozesua blokeatuta geratzen da. Bi irtenbide daude:

- **Seat on the stock** aukerak tornuzila bere altxagarri paraleloekin mugitzen du eta barailak ixten ditu, desegiteko urrats bakar batean. Ez da ezer mugitzen sakatu arte.
- **Part hangs here** aukerak adierazten du ezerk ez duela pieza azpitik eusten eta barailek altuera horretan eusten diotela, adibidez altxagarri paraleloak atera dituzulako. Altuerari bakarrik dagokio. Lehengaia, barailak, altxagarri paraleloak edo tornuzila aldatzen direnean, CamCraft-ek berriro galdetzen du.

Tornuzilik gabe plaka, bloke edo altxagarri paralelo batzuen gainean dagoen piezak haietako bat ukitu behar du. Plakaren gaineko brida edo tope batek ez du hori aldatzen. Baraila bigun baten habiaren hondoak ere balio du. CamCraft-ek oraindik ez du egiaztatzen finkagailuak zeren gainean dauden: tornuzil edo bloke bat plaka baten gainean tarte batekin dagoenean, postprozesadoreak altuera horiek egiaztatzeko esaten dizu.

Aurreko konfigurazioak ebaketaz pieza bere markotik askatu zuenean, pieza daukan zatiari bakarrik eusten zaio. Markoa oraindik konfigurazioaren lehengaian dago: eman konfigurazioari bere lehengaia markoa zegoen lekuan lotzeko. Inportatutako tornuzil baten eserlekua ez da egiaztatzen, eta postprozesadoreak hala adierazten du. Alderatu eredua makinarekin eta sakatu **I checked the seat**: lerroa desagertu egiten da lehengaia, pieza bat edo finkagailu bat aldatu arte. Etzanda dagoen eta aurreko konfigurazio batean ebaki zen barra biribil batek irtenbide bera du, haren alde biribilak milimetro erdi inguruko zehaztasunez bakarrik ezagutzen baitira. Hortik gorako desbideratzea blokeatu egiten da, eta distantzia adierazten da. MCP: `seat_fixture`.

Bigarren konfigurazioan, 2. eragiketarako baraila bigunak osagarri bat dira. Ikusi [Konfigurazioak](@/guide/set-up/setups.md).

## Ohiko errefusatzeak

| Egin duzuna | Ikusten duzuna | Konponbidea |
|---|---|---|
| Erreminta edo erreminta-etxe bat finkagailu batera iristen da | gate egiaztapenaren arazo-lerroa `<operation>: <hit>`, mugimendua eta jotako altzairua izendatzen dituena | mugitu finkagailua, edo aldatu erremintaren ibilbidea edo erreminta |
| Ezin da finkagailu bat ebaluatu (sare irekia) | finkagailua bere muga-kutxaren arabera ebaluatzen da, eta horrek talkaren aldera jotzen du | konpondu sarea, edo onartu kutxa |
| Finkagailu bat piezaren edo lehengaiaren barruan kokatu duzu | abisua: pieza "would sit inside the fixture" (finkagailuaren barruan geratuko litzateke), edo lehengaia "would sink into the fixture" (finkagailuan sartuko litzateke) | kokatu berriro edo lotu berriro |
| Platerraren atzaparra ekarritako lehengaia duen konfigurazio baten lehengaiaren barruan | finkagailua aurreko konfigurazioaren "stands inside the stock carried from" (handik ekarritako lehengaiaren barruan dago) | mugitu finkagailua |
| Tornuzila doitu da aurreko konfigurazioak haren eserleku-aldea aurpegitu aurretik | "the stock that 'NAME' leaves starts N mm over its floor" ('NAME' konfigurazioak uzten duen lehengaia haren hondotik gora hasten da) | **Seat on the stock**, Issues ataleko dagokion errenkadan |
| Doikuntza aurreko eragiketak zaharkituta dituen konfigurazio batean | aurreko konfigurazioak uzten duen lehengaia "is not known" (ez da ezagutzen) | sortu eragiketa hori, eta gero doitu berriro |
| G97, platerraren balio izendatutik gora | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (pieza 'NAME' konfigurazioaren piezaren loturaren gehienekotik gora biratzen du) | jaitsi erremintaren rpm balioa, edo adierazi platerraren benetako balio izendatua |
| C ardatzeko biraketa balio izendatutik gora, edo C ardatzaren abiadurarik adierazi gabe | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (pieza C ardatzean gehienekotik gora biratzen du), edo "the machine states no C rate" (makinak ez du C ardatzaren abiadurarik adierazten) | adierazi platerraren benetako balio izendatua edo makinaren C ardatzaren abiadura |
| Inportatutako finkagailu baten irekiera editatu duzu | "is not a built-in vise (an imported fixture has a fixed shape)" (ez da barneko tornuzil bat; inportatutako finkagailu batek forma finkoa du) | modelatu erabiliko duzun irekiera, edo erabili barneko tornuzil bat |
| 1 rpm-tik beherako edo goiko mugatik gorako muga bat | "a workholding maximum must be at least 1 rpm" (piezaren loturaren gehieneko balioak gutxienez minutuko bira bat izan behar du) | idatzi benetako balio izendatu bat |

## Kanpoan utzita

Baraila bigunen ebaketak eta kontrapuntuaren puntuek ez dute eredu propiorik CamCraft-en. Tornuzil baten sakonera baino laburragoa den hegalkina erreminta-etxeak edo erremintak baraila jotzean bakarrik agertzen da, ez berezko mezu gisa.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
