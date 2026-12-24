+++
title = "Piezaren lotura eta pieza-euskarriak"
description = "Tornuzilak, plakak, osagarriak, platerak eta inportatutako pieza-euskarriak, eta egiaztapenek haiekin egiten dutena."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Pieza-euskarria makinak jo behar ez duen altzairua da. CamCraft-ek talka-egiaztapenetan mantentzen du: postprozesuaren aurreko kontrolak pieza-euskarriak uneko egoeran irakurtzen ditu; beraz, tornuzil-atzapar bat edo brida bat joko lukeen erreminta edo erreminta-etxea errefusatu egiten da, mezuan izena aipatuta, ezer postprozesatu aurretik. Piezaren lotura modelatuta lortzen da egiaztatu ondorengo emaitza fidagarria izatea. Pieza-euskarri bat ez da inoiz mekanizatzen; iturburutzat pieza-euskarri bat duen eragiketa errefusatu egiten da.

Beheko guztia nabigatzaileko loturaren {{ <icon name="tree-fixture" /> }} **Fixtures** nodoan gehitzen da (lotura bakoitzak bereak ditu), eta kokatze edo edizio bakoitza desegiteko urrats bakarra da. Ekintza bakoitzak MCP tresna bat ere badu, mota bakoitzaren azpian izendatua.

## Barneko tornuzilak

**Add built-in vise…** aukerak elkarrizketa-koadro bat irekitzen du, neurrien zerrenda batekin (atzaparraren zabalera) eta **5-axis self-centering** zerrenda batekin. Tornuzil estandar batek atzapar finko bat eta atzapar mugikor bat ditu; tornuzil auto-zentratzaile batek bi atzaparrak bere zentrorantz ixten ditu, eta, beraz, pieza gordina zentratuta geratzen da. **Place** botoiak makinan jartzen du, loturaren pieza gordinera egokituta: elkarrizketa-koadroak erakusten du, kokatu aurretik, non geratuko den tornuzila eta zenbat irekitzen diren atzaparrak, edo adierazten du loturak oraindik ez duela pieza gordinik (**Open the Stock page** aukera eskaintzen du). **Fit to the stock** markatuta dagoenean, **Turn about Z (yaw)** eremuak laurden-biraketak onartzen ditu (`0`, `90`, `180` edo `270` gradu), atzaparrek Y edo X norabidean estutu dezaten; pieza gordina uneko biraketan zabalegia bada eta 90 graduko biraketa batekin sartuko balitz, errefusatze-mezuak biraketa hori aipatzen du.

Tornuzilaren errenkadan, **Jaw opening** eremuak, **Set opening** botoiarekin, atzaparren irekidura editatzen du, eta **Open to stock** aukerak atzapar mugikorra pieza gordinaren kontra ixten du. MCP: `add_builtin_vise` (aukerako `turn_deg` parametroarekin, `fit_to_stock` egia denean), `set_vise`.

## Osagarriak

**Add accessory…** aukerak altxagarri paraleloak, 1-2-3 bloke bat, mailakatutako bloke bat, xafla-brida bat edo atzapar bigun bat gehitzen du; bakoitza geroago editatu ditzakezun kota gutxi batzuetatik sortzen da. MCP: `add_accessory`, `set_accessory`.

Atzapar bigun bat aurrez definitutako bederatzi neurri estandarretako batetik abiatu daiteke: 4 in-eko atzaparrak, 4 x 2 x 1 eta 4 x 1.5 x 1 neurrikoak; 5 in-eko atzapar bat, 5.2 x 2 x 1 neurrikoa; 6 in-eko atzaparrak, 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 eta 6 x 2.5 x 1 neurrikoak; eta 8 in-eko atzaparrak, 8 x 3 x 1 eta 8 x 3 x 1.5 neurrikoak (luzera x altuera x lodiera, hazbetetan). Zerrenda erosotasunerako da, ez da saltzaile baten katalogoa. Atzaparrak bere torlojuen zentroen arteko distantzia, bere torlojua (testu arrunta, gehienez 40 karaktere) eta bere materiala ere gordetzen ditu: `aluminum` edo `steel`. Torlojuen zentroen arteko distantziak positiboa eta atzaparraren zabalera baino txikiagoa izan behar du. Oraindik ezerk ez du materiala irakurtzen. MCP: `add_accessory` tresnak `preset` onartzen du; `add_accessory` eta `set_accessory` tresnek `bolt_centres`, `screw` eta `material` onartzen dituzte. Proiektu zaharragoak aldaketarik gabe kargatzen dira.

![Sei hazbeteko barneko tornuzila pieza gordina altxagarri paraleloen gainean eusten, aurpegiketa- eta ingerada-ibilbideak atzaparrak jo gabe](../../../images/guide/workholding-vise-toolpath.png)

Elkarrizketa-koadro berak torno-plater bat gehitzen du: 3 atzaparreko platera, 4 atzaparreko platera edo matxarda-platera. **Fit to the stock** markatuta dagoenean, platera loturaren pieza gordin biribilaren gainean ixten da, bere aurpegia pieza gordinaren beheko aldean dela; pieza gordina biribila denean, laukia markatuta irekitzen da. Atzapardun platerak beste bi aukera ditu:

- **Grip**: **Outside** (atzaparrak piezaren gainean ixten dira) edo **Inside (in a bore)** (atzaparrak piezaren zuloaren barruan irekitzen dira; helduleku-diametroa zulo horrena da, eta atzaparrak hortik barrualderantz hedatzen dira). Barruko heldulekua posizio bidez kokatzen da, pieza gordinak ez baitu bere zuloa adierazten.
- **Step height** eta **Step depth**: atzapar mailakatuak. Pieza mailaren gainean pausatzen da; beraz, egokitutako platerearen aurpegia pieza gordinaren azpitik geratzen da, mailaren altuera adina. Utzi biak 0 balioan atzapar lauetarako.

## Finkatze-plakak eta tornuzil modularrak

**Add fixture plate…** aukerak saretadun plaka bat (tresneria-plaka) gehitzen du: tamaina, zuloen arteko tartea (zentrotik zentrora), lehen zuloaren desplazamendua eta haria. Saretako kokapenak kalkulu-orri bateko gelaxkak bezala izendatzen dira. Plaka baten errenkadak **Add mod vise pair…** aukera eskaintzen du: atzapar-bloke finko bat eta bloke doigarri bat, saretako hautatutako zuloetan torlojuz lotuak, **Place pair** botoiarekin. **Edit jaw block…** aukerak **Set figures** eta **Re-fit to stock** botoiak ditu. Inportatutako plaka baten sareta detektatu daiteke. Barneko plakak solido gisa marrazten dira (zuloak beteta), eta hori da egiaztapenetarako aukera segurua. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Inportatutako pieza-euskarriak eta liburutegia

**Import fixture…** aukerak sare-fitxategi bat edo STEP fitxategi bat irakurtzen du pieza-euskarri gisa. Saltzaile baten modelorako urratsak (unitateen egiaztapena, orientazioa, kokapena) [saltzaileen pieza-euskarrien orrian](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md) daude. **Save fixture to library…** aukerak pieza-euskarri bat gordetzen du (izen bereko sarrera bat ordeztu aurretik galdetu egiten du), eta **Insert from library…** aukerak gordetako bat beste lotura edo dokumentu batean kokatzen du. MCP: `add_fixture`.

Liburutegiko leihoek liburutegiaren fitxategia erakusten dute goialdean, eta botoiak oin finko batean mantentzen dituzte. **Save fixture to library** leihoak kontrol-lauki bat du loturaren pieza-euskarri bakoitzeko, **Placed by** aukera bat (**Model origin** edo **Bottom centre**) eta aukerako **Note** bat. **Insert from library** leihoak gordetako pieza-euskarriak zerrendatzen ditu, bakoitza bere fazeta kopuruarekin eta oharrarekin, eta pieza-euskarria loturan non jarriko den zehazten duen datum erreferentzia jasotzen du (X, Y, Z eta hiru biraketa). **Replace in the library** eta **Delete from the library** galderak leihoaren gainean irekitzen dira: ezabatzeak liburutegiaren fitxategia editatzen du, eta ezin da desegin. Enter teklak ez du galdera bat ere erantzuten; egin klik **Replace** edo **Delete** botoian; Utzi botoiak edo Escape teklak leihoa zabalik uzten du eta galdera bakarrik kentzen du.

Kokatu pieza-euskarri bat bere errenkadan **Place…** erabiliz (X, Y, Z eta yaw) edo **Locate part…** erabiliz; azken horrek piezaren aurpegi edo erpin bat pieza-euskarriaren aurpegi edo erpin batekin lotzen du (erlazio bat eta hiru artean, adibidez hondo bat, atzapar bat eta tope bat). Pieza-euskarriaren barruan pieza edo pieza gordina uzten duen kokapen batek abisu bat ematen du, biak izendatzen dituena eta gainjartzetik hurbil dagoen puntu bat adierazten duena. Abisua da, ez ukapena, tornuzil bat sarritan pieza nominal baten gainean itxita marrazten delako.

## Torneaketako piezaren lotura

Platera barneko osagarri bat da (goian), edo inportatutako nahiz liburutegiko pieza-euskarri bat. Utzi **Fixed (does not turn with the part)** desaktibatuta plater baten kasuan, piezarekin batera biratzen baita. Aktibatu kontrapuntu edo mahai baten kasuan: geldirik egoten da ardatz birakari batek pieza biratzen duen bitartean, eta makinaren erreferentzia-sisteman egiaztatzen da.

Torno edo fresaketa-torneaketa zentro (motordun erremintak) bateko lotura batek **Workholding max rpm** ere badu Setups orrian (**Apply rpm** / **Clear rpm**): platerraren edo matxardaren gehieneko balio izendatua. Honela betearazten da:

- Ebaketa-abiadura konstantea (G96) makinaren, erremintaren eta piezaren loturaren gehieneko balioetatik txikienera mugatzen da.
- Muga hori gainditzen duen rpm konstanteko (G97) eragiketa bat postprozesatzaileak ukatu egiten du, eta ez du inoiz isilean mugatzen: ebaketa rpm horretarako planifikatu zen, beraz, zuk konpondu behar duzu.
- Pieza C ardatzean biratzea (motordun erremintak) makinaren C ardatzaren abiadura mugarekin alderatuz ebaluatzen da.

MCP: `set_workholding_max_rpm`.

Torno-erreminta-etxe baten gorputza ere loturaren pieza-lotzearekin alderatuz egiaztatzen da: platerraren atzaparrak, piezarekin batera biratzen direnak, eta geldirik dagoen altzairua, hala nola kontrapuntu bat edo luneta finko bat. Pieza X ardatzaren inguruan biratzen duen 4. ardatz bat angelu finko batera biratzen denean, postprozesatzaileak egiaztatzen du biratzen ari den piezak ez duela jotzen ardatz birakaria torlojuz lotuta dagoen aurpegia, ezta haren luzeran dauden pieza-euskarri finkoak ere. Talka batek postprozesua ukatzea eragiten du, eta mezuak talka hori izenez aipatzen du; biraketa-egiaztapenak irakurri ezin duen geldirik dagoen altzairua, berriz, ebaluatu gabe gisa izendatzen da.

## Router eta plasma

CamCraft-ek ez du huts-mahairik edo xaflen (slat) mahairik modelatzen. Router batean xafla lau baterako, [Sheet job](@/guide/check-and-post/machines.md) atalak xafla zehazten du, Z zeroa non dagoen (xaflaren goialdean edo mahaiaren babes-ohol ordezkagarrian), aldez aldeko ebaketa babes-oholean zenbat sar daitekeen eta bridekiko lasaiera. Pieza-euskarriak saihestu beharreko altzairua dira; beraz, torloju edo brida bat inportatutako edo osagarri motako pieza-euskarri gisa modelatu daiteke, eta ezerk ez dio xaflari eusten zure ordez.

## Bigarren loturak

**New setup** aukerak, **Carry stock and WCS over** markatuta, pieza gordina eta piezaren zero-puntu gordea kopiatzen ditu; kokatu berriro kopia, berriro lotzea deskribatzeko. Pieza gordinaren iturria aurreko loturak utzitakoa duen lotura batek bere pieza-euskarriak gorputz eraman horrekin alderatzen ditu. Aurreko loturak zutik utzitako materialaren barruan dagoen tornuzilaren atzapar edo brida bat ukatu egiten da: loturaren pieza-euskarria aurreko loturaren "stands inside the stock carried from" (handik ekarritako pieza gordinaren barruan dago); beraz, mugitu pieza-euskarria edo egiaztatu berriro pieza-lotzea.

**Fit to the stock**, **Open to stock** eta altxagarri paraleloen, platerraren eta mod vise tornuzilaren doikuntzek ere gorputz eraman hori erabiltzen dute. Lehen loturak goiko aurpegia aurpegitu bazuen eta bigarrenak pieza irauli egiten badu, tornuzila aurpegitutako aldearen azpian geratzen da, eta atzaparrak haien artean dagoenaren gainean ixten dira. Aurreko loturaren eragiketa bat zaharkituta badago, doikuntza ukatu egiten da, eta mezuak eragiketa izenez aipatzen du: sortu lehenik eragiketa hori, edo kokatu tornuzila posizioaren bidez.

Halako lotura batean, barneko tornuzil batek pieza gordin horren mailan egon behar du. Piezak tornuzilaren hondoan edo hondoaren gainean dauden altxagarri paraleloen gainean egon behar du, eta bi atzaparrek ukitu behar dute. Bestela, Issues txartelak zer dagoen gaizki eta zenbat adierazten du, Fixture egiaztapena ez da gainditzen, eta postprozesua blokeatuta geratzen da. Bi irtenbide daude:

- **Seat on the stock** aukerak tornuzila bere altxagarri paraleloekin mugitzen du eta atzaparrak ixten ditu, desegiteko urrats bakar batean. Ez da ezer mugitzen sakatu arte.
- **Part hangs here** aukerak adierazten du ezerk ez duela pieza azpitik eusten eta atzaparrek altuera horretan eusten diotela, adibidez altxagarri paraleloak atera dituzulako. Altuerari bakarrik dagokio. Pieza gordina, atzaparrak, altxagarri paraleloak edo tornuzila aldatzen direnean, CamCraft-ek berriro galdetzen du.

Tornuzilik gabe plaka, bloke edo altxagarri paralelo batzuen gainean dagoen piezak haietako bat ukitu behar du. Plakaren gaineko brida edo tope batek ez du hori aldatzen. Atzapar bigun baten habiaren hondoak ere balio du. CamCraft-ek oraindik ez du egiaztatzen pieza-euskarriak zeren gainean dauden: tornuzil edo bloke bat plaka baten gainean tarte batekin dagoenean, postprozesatzaileak altuera horiek egiaztatzeko esaten dizu.

Aurreko loturak ebaketaz pieza bere markotik askatu zuenean, pieza daukan zatiari bakarrik eusten zaio. Markoa oraindik loturaren pieza gordinean dago: eman loturari bere pieza gordina markoa zegoen lekuan lotzeko. Inportatutako tornuzil baten eserlekua ez da egiaztatzen, eta postprozesatzaileak hala adierazten du. Alderatu eredua makinarekin eta sakatu **I checked the seat**: lerroa desagertu egiten da pieza gordina, pieza bat edo pieza-euskarri bat aldatu arte. Etzanda dagoen eta aurreko lotura batean ebaki zen barra biribil batek irtenbide bera du, haren alde biribilak milimetro erdi inguruko zehaztasunez bakarrik ezagutzen baitira. Hortik gorako desbideratzea blokeatu egiten da, eta distantzia adierazten da. MCP: `seat_fixture`.

Bigarren loturan, 2. eragiketarako atzapar bigunak osagarri bat dira. Ikusi [Loturak](@/guide/set-up/setups.md).

## Ohiko errefusatzeak

| Egin duzuna | Ikusten duzuna | Konponbidea |
|---|---|---|
| Erreminta edo erreminta-etxe bat pieza-euskarri batera iristen da | gate egiaztapenaren arazo-lerroa `<operation>: <hit>`, mugimendua eta jotako altzairua izendatzen dituena | mugitu pieza-euskarria, edo aldatu erremintaren ibilbidea edo erreminta |
| Ezin da pieza-euskarri bat ebaluatu (sare irekia) | pieza-euskarria bere muga-kutxaren arabera ebaluatzen da, eta horrek talkaren aldera jotzen du | konpondu sarea, edo onartu kutxa |
| Pieza-euskarri bat piezaren edo pieza gordinaren barruan kokatu duzu | abisua: pieza "would sit inside the fixture" (pieza-euskarriaren barruan geratuko litzateke), edo pieza gordina "would sink into the fixture" (pieza-euskarrian sartuko litzateke) | kokatu berriro edo lotu berriro |
| Platerraren atzaparra ekarritako pieza gordina duen lotura baten pieza gordinaren barruan | pieza-euskarria aurreko loturaren "stands inside the stock carried from" (handik ekarritako pieza gordinaren barruan dago) | mugitu pieza-euskarria |
| Tornuzila doitu da aurreko loturak haren eserleku-aldea aurpegitu aurretik | "the stock that 'NAME' leaves starts N mm over its floor" ('NAME' loturak uzten duen pieza gordina haren hondotik gora hasten da) | **Seat on the stock**, Issues ataleko dagokion errenkadan |
| Doikuntza aurreko eragiketak zaharkituta dituen lotura batean | aurreko loturak uzten duen pieza gordina "is not known" (ez da ezagutzen) | sortu eragiketa hori, eta gero doitu berriro |
| G97, platerraren balio izendatutik gora | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (pieza 'NAME' loturaren pieza-lotzearen gehienekotik gora biratzen du) | jaitsi erremintaren rpm balioa, edo adierazi platerraren benetako balio izendatua |
| C ardatzeko biraketa balio izendatutik gora, edo C ardatzaren abiadurarik adierazi gabe | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (pieza C ardatzean gehienekotik gora biratzen du), edo "the machine states no C rate" (makinak ez du C ardatzaren abiadurarik adierazten) | adierazi platerraren benetako balio izendatua edo makinaren C ardatzaren abiadura |
| Inportatutako pieza-euskarri baten irekiera editatu duzu | "is not a built-in vise (an imported fixture has a fixed shape)" (ez da barneko tornuzil bat; inportatutako pieza-euskarri batek forma finkoa du) | modelatu erabiliko duzun irekiera, edo erabili barneko tornuzil bat |
| 1 rpm-tik beherako edo goiko mugatik gorako muga bat | "a workholding maximum must be at least 1 rpm" (piezaren loturaren gehieneko balioak gutxienez minutuko bira bat izan behar du) | idatzi benetako balio izendatu bat |

## Kanpoan utzita

Atzapar bigunen ebaketak eta kontrapuntuaren puntuek ez dute eredu propiorik CamCraft-en. Tornuzil baten sakonera baino laburragoa den hegalkina erreminta-etxeak edo erremintak atzaparra jotzean bakarrik agertzen da, ez berezko mezu gisa.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
