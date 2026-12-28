+++
title = "Erremintak eta erreminta-liburutegiak"
description = "Sortu erremintak, ezarri erreminta-etxeak eta erreminta-zenbakiak, eta trukatu CamCraft-en erreminta-liburutegiak."
weight = 3
aliases = ["guide/tools/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

<a id="create-and-edit-a-tool"></a>

## Sortu eta editatu erreminta bat

Ireki {{ <icon name="tools" /> }} **Tools** zintaren ezkerrean. Aukeratu **New...**, gero **New tool…**, eman erremintari izen bakarra eta hautatu haren mota. Sartu ebakitzailearen, ildasken, kirtenaren, erreminta-etxearen, abiaduraren eta aitzinapenaren balioak. Aukeratu **Add tool** gordetzeko.

**Tools** botoiak **Tool library** leiho bereizia irekitzen du, ez panel atrakatu bat. Ikuspegi-leihoaren ondoan irekita utz dezakezu, Properties panelak beste gai bat erakusten duen bitartean. Tool library atrakatze-fitxa zaharra desagertu da. **View > Tool library…** aginduak ere leihoa irekitzen du. **Cutting tools** fitxan, aukeratu **Document** lanaren erremintetarako, edo **Catalog** barneko erremintetarako. Erreminta-motaren eta izenaren iragazkiak bi iturburuei aplikatzen zaizkie. **My library** aukerak zure erreminta-osagaiak erakusten ditu (ikusi [Erreminta-osagaiak eta pilak](#tool-components-and-stacks)).

Leihoak goiburu bat eta orri-oin bat ditu orri bakoitzean. Goiburuak atzera itzultzeko bidea, orriaren izena eta **Cutting tools** eta **Holders** fitxak ditu. Orri-oinak argibide bat eta orriko botoiak erakusten ditu: **Close** zerrenda batean, edo **Duplicate**, **More**, **Revert** eta **Apply** irekitako erreminta batean. Erreminta berri batek **Cancel** eta **Add tool** ditu han.

**Duplicate** desgaituta dago editoreak aplikatu ez duzun zirriborro bat duen bitartean: erreminta-eremuak, erreminta-etxearen hautapen bat edo Custom erreminta-etxe baten ingerada, inportatutako edo berriro kokatutako gorputz bat, edo gordetakoaz bestelakoa den osagai-pila bat. Erakuslea gainean jartzean agertzen den testuak aplikatu gabeko aldaketak dituen zirriborro bakoitza izendatzen du. **Apply** botoiak denak ezartzen ditu. Desgaitutako botoian klik egiteak ez du ezer egiten eta zirriborroa mantentzen du. Zirriborroa aplikatu ondoren, Duplicate berriro dabil. **More** ataleko **Export…** eta **Save to My tools** ere zain daude arrazoi beragatik: gordetako erreminta idazten dute, ez idatzi dituzun balioak.

Erreminta-zerrendak goiburu-errenkada bat du, bilaketa-koadro bakar batekin, **Search tools**. Bilaketak izena, mota, diametroa, erreminta-etxea, erreminta-zenbakia, pieza-zenbakia eta saltzailea irakurtzen ditu. Goiburuak "N of M tools" erakusten du. Ezkerreko barrak erreminta-kategoria bakoitza erakusten du. Zerrendak **Recipes** zutabe bat eta **in document** zutabe bat ditu.

Egin klik zutabe-buru batean zerrenda ordenatzeko: lehen klikak A-tik Z-ra ordenatzen du, hurrengoak Z-tik A-ra, eta hirugarrena zerrendatutako ordenara itzultzen da. **T** zutabetik **Recipes** zutaberainoko buruek ordenatu egiten dute; marrazkiaren eta marken zutabeek ez. Ordenatzeak bista bakarrik aldatzen du: ez du erremintarik aldatzen eta ez du ezer gehitzen Undo historian.

Document zerrendan, **Holder** zutabeak erreminta batek zer erreminta-etxe duen adierazten du:

| Erreminta-etxea | Erremintak duena | Galga |
|---|---|---|
| Izen bat, adibidez "BT40 ER32 x 115" | liburutegiko erreminta-etxe bat | galga-luzera gehi hegalkina |
| **Drawn** | marraztutako erreminta-etxe profil bat | **Unknown** |
| **Body** eta fitxategi-izen bat | inportatutako gorputz bat | **Unknown**, edo marratxo bat tornuko gorputz baten kasuan |
| **Assembly** | osagai-pila bat | marratxo bat: ireki erreminta haren pila ikusteko |
| **No holder** | erreminta-etxerik ez | marratxo bat |

Marraztutako profil batek eta inportatutako gorputz batek ez dute galga-luzerarik adierazten, eta CamCraft-ek ez du ingeradatik bat asmatzen. Jarri erakuslea erreminta-etxearen gelaxkaren gainean talka-egiaztapenek zer erabiltzen duten ikusteko. **No holder** duen fresaketa-erreminta baten kasuan, erremintaren neurrietatik ateratako erreminta-etxe zilindroa erabiltzen dute, eta testuak haren tamaina ematen du.

Leiho honetan dokumentuko erreminta bat aldatzeko, hautatu Document zerrendan eta aukeratu **Edit...**. Erremintak leiho osoa hartzen du, bere marrazkia eremuen ondoan duela; **‹ List** aukerak zerrendara itzultzen du. Eremuak **Tool**, **Geometry**, **Holder**, **Cutting data** eta **Details** (material-taldea eta katalogoko datuak) ataletan daude. Aldatu eremuak eta aukeratu **Apply**: zenbakiak, erreminta-etxea eta izena desegite-urrats bakarra dira. Horietako bat errefusatzen bada, ez da ezer gordetzen eta idatzitako balio bakoitza mantentzen da. Erremintatik **‹ List** bidez, beste orri batera joanez edo **Close** bidez irteten zarenean, zure aldaketak ere aplikatzen dira. **Revert** aukerak baztertu egiten ditu. Leihoak bere zirriborroa gordetzen du; han idazteak ez du Properties paneleko zirriborro bereizi bat gainidazten. Leihoan erreminta bat hautatzeak ez du Properties panelaren helburua aldatzen.

Irekitako erreminta batek izena, erreminta-zenbakia, ildaska-kopurua, helize-angelua, erremintaren materiala eta erdiko ebaketa erakusten ditu. Hegalkina eta hortik ateratzen den galga-luzera ere erakusten ditu. Estutze-tartearen egiaztapen batek abisatzen dizu kirtena erreminta-etxearen estutze-tartetik kanpo dagoenean. Hegalkina erreminta-etxetik kanpo dagoen erremintaren luzeraren (ildaskak eta kirtena batera) araberakoa da, zure neurria idatzi arte. Ezin da inoiz luzera hori baino handiagoa izan: erreminta laburrago batek txikitzen duenean, orriak hala esaten du. Bista lehenetsia erremintaren alboko marrazki bat da, eskalan.

Erreserbatutako erreminta-lekuak dituen makina batean erreminta bat gehitzen duzunean, leihoak **Add tool** botoiak ematen duen hurrengo erreminta-zenbaki bera erakusten du. Haztagailuaren leku guztiak erabilita dituen makina batek errefusa bat jasotzen du, zer egin esaten duena. Erremintaren abiadura muntatutako makinaren ardatz nagusiaren tartetik kanpo badago, leihoak eta MCPren `add_tool` tresnak berehala abisatzen dute. Makinaren egiaztapenak konponbidea adierazten du: editatu erremintaren abiadura, edo aplikatu ebaketa-datuak.

Oraindik ere hauta dezakezu dokumentuko erreminta bat arakatzailean, haren ezarpenak Properties panelean editatzeko. **Edit tool shape** aukerak lehendik dagoen forma-leihoa irekitzen du; Properties panelak beste erreminta bat erakusten badu, lehenik erreminta honetara aldatzen da, forma editatzeko. Edizioak eta inportazioak desegiteko historian sartzen dira. Geometria-aldaketa batek zaharkituta utz ditzake erreminta erabiltzen duten eragiketak. Sortu berriro eragiketa horiek posprozesatu aurretik.

Erreminta-liburutegia leihoko **Catalog** iturburuak erreminta integratuak eskaintzen ditu. Hautatu **Add** erabilgarri dagoen sarrera baten ondoan, dokumentura kopiatzeko. Ondoren, kopia edita daiteke. Editorearen **Details** atalak material-taldea, pieza-zenbakia, saltzailea, estaldura eta oharrak gordetzen ditu; helizearen angelua **Geometry** atalean dago. Erremintarekin batera doaz, bai proiektu batean, bai liburutegi batean. Inportazioak izenaren arabera parekatzen ditu erremintak, ez pieza-zenbakiaren arabera.

Hariztatzeko ardatz batek bere haria-noranzkoa gordetzen du. Hariztatzeko ardatzaren editoreak **Left-hand tap** kontrol-laukia du. Errenkadako argibideak dio `leftHandTapping` deklaratzen ez duen postprozesatzaile batek hariztatzeko ardatz hau errefusatzen duela postprozesatzean. Erreminta zaharragoak eskuinetarakoak dira. Haas postprozesatzaileak ezkerretarako hariztatze zurruna G74 gisa idazten du, M04 pean. Gainerako postprozesatzaile integratuetako batek ere ez du ezkerretarako hariztatze-ziklorik idazten; beraz, CamCraft-ek horietan ezkerretarako hariztatzeko ardatz bat errefusatzen du postprozesatzean, NC fitxategirik idatzi aurretik. Mezuak eragiketa izendatzen du: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Eskuinetarako irteera ez da aldatu. Haria-noranzkoa erremintarekin batera doa proiektuetan, erreminta-liburutegietan eta desegitean.

Erreminta ebakitzaile batek ere bere biraketa-noranzkoa gordetzen du. Ardatz nagusia biratzen duen erreminta mota bakoitzak **Left-hand cutter (M4)** errenkada bat du. Ezkerretarako erreminta batek `M4` idazten du postprozesatzean. Ardatz nagusiaren biraketa alderantzikatu ezin duen postprozesatzaile batek ezkerretarako erreminta errefusatzen du, bai sortzean, bai postprozesatzean, eta mezuak erreminta izendatzen du. Noranzkoa aldatzeak zaharkituta uzten ditu erreminta erabiltzen duten eragiketak. Ezkerretarako erreminta bat duen proiektu batek proiektu-fitxategiaren 83 bertsioa edo berriagoa behar du.

Hautatu **Edit tool shape**, `Tool shape: <name>` irekitzeko. Erreminta-etxeen liburutegia dator lehenik, eta ondoren **Body** eta **Profile** fitxak. Gorputzen inportazioak eta marraztutako profilak hor editatzen dira; Properties panelak erremintaren ezarpenak gordetzen ditu. **Close** aukerak forma-leihoa ixten du, eta erreminta mantentzen du.

Alboko aurrebistak talka-egiaztapenak erabiltzen dituen erreminta-etxearen bandak marrazten ditu. Makinaren erreminta-etxe lehenetsia aldatu ez baduzu, egiaztapenek erabiltzen duten parametro-zilindroaren gutxieneko muga kontserbadorea ere barne hartzen du. Gorputzaren 3D bista Pick botoi bat aktibatuta dagoen bitartean agertzen da, punta edo ardatza hautatzeko.

Erreminta-liburutegia leihoko 3D aurrebistak ildaska helikoidalak marrazten ditu ebaketa-zatia duen erreminta bakoitzean: mutur laueko eta mutur esferikoko fresak, fresaketa-erreminta torikoak, kono-fresa (alaka-fresa), txabeta-ostatuko, T artekako, miru-buztan eta piruleta fresak, forma-fresa, haria fresatzeko erremintak, barauts helikoidala eta hariztatzeko ardatza. Ildaska kopurua eta helizearen angelua erremintatik datoz. Tornuko erremintek, zundak, elektrodoak eta izpi- eta hari-erremintek biraketa-eredu soila mantentzen dute. Ildaskak irudi hutsa dira: talka-egiaztapenek, nahi gabeko ebaketen egiaztapenek eta egiaztatu egiaztapenek, simulazioak eta erremintaren ibilbideek erremintaren biraketa-inguratzaile osoa mantentzen dute. Gai batek erreminta-etxea, kirtena eta ildaskak koloreztatzen ditu `tool_model_holder`, `tool_model_shank` eta `tool_model_flute` gakoekin.

**Waterjet nozzle** ur-zorrotadako makinetarako erreminta mota bat da (ikusi [Makina motak](@/guide/check-and-post/machines.md)).

**T artekako, txabeta-ostatuko eta miru-buztan fresek** azpijan bat ebakitzen dute, [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut) eragiketa batekin. Diametroa buruarena da, ebaketa-zatiaren luzera buruaren altuera da, eta kirtenaren diametroa eta luzera lepoarenak dira. Miru-buztan fresa batek **Flank angle** ere badu, hau da, beheko aurpegiaren eta saihetsaren arteko angelua, eta **Corner radius**, hau da, puntako izkinaren erradioa. Burua izkina horren ekuatorean da zabalena, puntatik izkina-erradio bat gorago; 0 izkina-erradioa izkina zorrotza da. Azpijanaren geometriak, nahi gabeko ebaketen egiaztapenek eta pieza gordinaren simulazioak izkina-erradioa irakurtzen dute, eta erreminta-editoreak erakutsi egiten du.

**Lollipop cutter** batek buru esferiko bat du lepo estuago baten gainean. Diametroa bolarena da. Ebaketa-zatiaren luzerak lepoa boladik non ateratzen den adierazten du, ez bolaren altuera: bola puntatik diametro bat gorago arte jarraitzen du. 4 mm-ko lepoa duen 10 mm-ko bola batek 5 mm-tik 9.583 mm ingurura arteko ebaketa-zatiaren luzera onartzen du; 10 mm-ko ebaketa-zatiaren luzera errefusatu egiten da. Kirtenaren diametroa eta luzera lepoarenak dira, eta adierazitako erremintak bola osoa eduki behar du. Nahi gabeko ebaketen egiaztapenek eta pieza gordinaren simulazioak bola osoa ebaluatzen dute.

**Centre cutting** aukerak erreminta materialean murgil daitekeen ala ez adierazten du. Ezarri benetako erremintaren zehaztapenaren arabera. Torneaketako erremintek orientazio-ezarpenak edo ukituz neurtutako izkinaren ezarpenak ere badituzte. Horiek makinan ukituz neurtutako puntua deskribatzen dute; ikusi [Torneaketa](@/guide/operations/operations-turning.md).

### Katalogoko tornuko erremintak

Katalogo integratuko tornuko bost erremintek (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` eta `TD-1732-60`) karburoa adierazten dute erremintaren material gisa; beraz, ebaketa-parametroen iradokizunek erantzuten dute haientzat. `TN-1600-0R8` erreminta 2500 rpm-an hasten da, Tormach 15L Slant-PRO makinaren ardatz nagusiaren mugaren barruan; beraz, makina horretako lehen aurpegiketa-eragiketa bat postprozesatu egiten da.

## Egurrerako eta plastikoetarako ebaketa-parametroak

Eragiketa baten **Feeds** fitxan, ireki **Cutting data** eta hautatu **Workpiece material**. Aukeren artean daude **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** eta **HDPE**. Zerrendak **Copper (C11000)** metala ere badu, bere ebaketa-parametroen errenkadekin. Adierazi erremintaren **Tool material** eta **Flutes** ere. Iradokizunak ebaketa-abiadura, hortzeko aitzinapena, ardatz nagusiaren rpm-a eta aitzinapena erakusten ditu. **Apply suggestion** aukerak ardatz nagusiaren abiadura eta aitzinapena idazten ditu, desegin daitekeen aldaketa bakar gisa; lehenik, aplikatu edo leheneratu eragiketaren orriko beste edozein edizio.

Adibidez, karburozko fresa batekin kontratxapatuan hutsune bat egiteko, hautatu Plywood, Carbide eta erremintaren benetako ildaska kopurua. Irakurri iradokitako rpm-a eta aitzinapena, bai eta makinaren mugei buruzko oharrak ere, aplikatu aurretik. Fresatzeko makina mota horren (router) materialen taulek erremintaren diametroa erabiltzen dute hortzeko aitzinapena aukeratzeko. Ardatz nagusiaren muga batek iradokitako rpm-a aldatzen du, eta aitzinapena berriro kalkulatzen du rpm horretan, hortzeko aitzinapena mantentzeko; irakurketak adierazi egiten du hori egiten duenean. Hasierako iradokizunak dira: egiaztatu erremintaren eta makinaren zehaztapenekin alderatuta.

Materiala, erremintaren materiala edo ildaska kopurua falta bada, **No suggestion** agertzen da, arrazoiarekin batera. Eman izendatutako datua; CamCraft-ek ez du asmatzen. Erreminta-editorearen **Cutting data** taldeak **Add material row** ere badu, material bakoitzerako zure rpm-a eta aitzinapena gordetzeko. **Apply** aukerak errenkada horiek gordetzen ditu. Errepikatutako material bat, edo positiboa ez den rpm edo aitzinapen bat, errefusatu egiten da, eta mezuak erremintaren izena aipatzen du. Errenkadak eta material-aukera proiektuarekin batera doaz.

## Errezetak

Erreminta-liburutegia leihoan, irekitako erreminta baten **Cutting data** atalak errezeta bat gordetzen du lan-material bakoitzeko. Errezeta bat material horretarako erremintaren ardatz nagusiaren biraketa-abiadura eta aitzinapena da. Atalak goialdean azaltzen du hori. Pieza gordinaren materialaren errenkadak izar bat du. Errenkada bakoitzak, gainera, bere abiaduratik eta aitzinapenetik ateratzen diren ebaketa-abiadura eta hortzeko aitzinapena erakusten ditu.

- **Add material…** aukerak errenkada bat gehitzen du erremintak errenkadarik ez duen material baterako.
- **Suggest feeds and speeds** aukerak errenkada bat betetzen du ebaketa-parametroen tauletatik.
- **Copy recipes from tool…** aukerak beste erreminta baten errenkadak kopiatzen ditu.

Hautatu **Apply** errenkadak mantentzeko. Egiaztatu iradokitako balio bakoitza erremintaren eta makinaren zehaztapenekin alderatuta.

<a id="holders-and-profiles"></a>

## Erreminta-etxeak eta profilak

Gorputz pertsonalizaturik gabeko fresaketa-erreminta batek bere diametroak eta luzerak zehaztutako erreminta-etxearen zilindroa erabiltzen du. Editorearen **Profile** fitxak **Draw holder** eta **Draw cutter** eskaintzen ditu. Erreminta-etxearen profil pertsonalizatu bat posizio axialen, erradioen eta aukerako arku-erradioen taula bat da. Hautatu **Apply profile** hura gordetzeko. **Draw cutter** aukerak erremintaren, lepoaren eta kirtenaren ingerada editatzen du; hautatu **Apply cutter** ingerada hori gordetzeko.

Erreminta-etxearen profilaren azpian dagoen **Holder library** atalak BT30, BT40, CAT40, Tormach TTS eta kirten zuzeneko erreminta-etxe integratuak eskaintzen ditu. Hautatu **Library holder**, ezarri galga-luzera eta irtenaldia, eta hautatu **Apply holder**. Galga-luzera ardatz nagusiaren erreferentzia-lerrotik erreminta-etxearen muturreraino neurtzen da. Irtenaldia erremintaren puntatik erreminta-etxearen muturreraino neurtzen da. Hautatzaileak egiaztatzen du erremintaren kirtena hautatutako lotura-sisteman sartzen dela. Erremintak aplikatutako erreminta-etxea liburutegiko izenaren bidez gordetzen du, eta Properties panelak sarrera horretako erreminta-etxearen diametroa eta luzera erakusten ditu. Profilaren taulak haren ingerada erakusten du. Puntu bat editatu eta **Apply profile** hautatzen baduzu, erreminta-etxea profil pertsonalizatu bihurtzen da.

Liburutegiko erreminta-etxea erreferentzia bat da: haren sarreraren izena, galga-luzera eta irtenaldia erremintarekin batera doaz. Beraz, liburutegiko sarrera zuzendu bat hura izendatzen duten erremintetara iristen da. Sarrera ezezagun bat edo doikuntza baliogabe bat errefusatu egiten da, eta mezuak izendatu egiten du; CamCraft-ek ez du beste erreminta-etxe bat jartzen haren ordez. Aldatu gabeko ingerada bat aplikatzeak erreferentzia mantentzen du. Puntu bat editatzeak pertsonalizatu bihurtzen du.

**Bateragarritasuna hausten duen fitxategi-aldaketa:** erreminta-etxeen erreferentziek proiektu-formatuaren 70 bertsioa edo berriagoa behar dute, eta `.camtools` fitxategiaren 4 bertsioa edo berriagoa. Proiektuaren 69 bertsioa edo erreminta-liburutegiaren 3 bertsioa soilik onartzen duten konpilazio zaharragoek fitxategi berriago hauek errefusatzen dituzte. Marraztutako kopia zahar bat ingerada bereko profil pertsonalizatu gisa kargatzen da. Erreminta-etxearen zilindro zaharrago batek bere neurriak mantentzen ditu; bietako bat ere ez da isilpean liburutegiko erreferentzia bihurtzen.

Erreminta-etxeen liburutegiak orain kono eta erreminta-etxe gehiago ditu:

- HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 eta router ISO30 erreminta-etxeak, bakoitza ER matxardadun erreminta-etxeekin eta Weldon alboko blokeoko erreminta-etxeekin. HSK kono bakoitza ardatz nagusiaren muntaketa bat ere bada, makina-fitxategi batek izenda dezakeena.
- BT50 eta CAT50 erreminta-etxeak, ER eta Weldon muturrekin.
- SK50 erreminta-etxeak (ER16 eta ER50 artekoak, Weldon), eta ER50 matxarda-barauts-etxeak BT40, CAT40, SK40, BT50, CAT50 eta SK50 konoetan.
- DIN 69882-8 uzkurtze bidezko barauts-etxeak kono bakoitzean, TTS, HSK-A125 eta HSK-E25 konoetan izan ezik. Hautatzaileak "<taper> Shrink" sarrera bakar batean biltzen ditu, adibidez "HSK-A100 Shrink".
- Hedapen hidraulikoko barauts-etxeak HSK-A63 konoan, 6 eta 32 mm arteko zuloetarako. Hautatzaileak errenkada bakarra erakusten du, "HSK-A63 Hydraulic". Gorputza benetako barauts-etxea baino zabalagoa den zilindro zuzen bakar gisa marrazten da; beraz, egiaztapena segurtasunaren aldera okertzen da.
- ER matxarda integratuak, ER11 eta ER40 artekoak. ER barauts-etxe integratu batek, matxarda batek eta erreminta solido integratu batek erreminta-pila bat osatzen dute.

Tool library leihoaren **Holders** fitxak **Holders** orria irekitzen du. Haren bilaketa-koadroak, **Search taper, clamp, size or name**, konoa, estutze-sistema, neurri bat eta izena irakurtzen ditu. Liburutegiko erreminta-etxeak kono bakoitzerako atal tolesgarri batean daude; zure erreminta-etxeak beren zerrendan daude. Egin klik erreminta-etxe batean, edo sakatu Enter edo Space fokua duen errenkadan, haren datuak eta hura erabiltzen duten erremintak ikusteko. Erreminta-etxe integratu bat ezin da editatu. Aukeratu **Copy as user holder** editatu dezakezun erreminta-etxe bat egiteko. Erabiltzailearen erreminta-etxe bat formulario batean irekitzen da: konoa, estutze-sistema, estutze-tartea, galga-luzera eta diametroak. Marrazki batek ardatz nagusiaren muturra eta kirtenaren tartea erakusten ditu. **Apply** botoiak erreminta-etxea erabiltzen duen erreminta bakoitza eguneratzen du, desegiteko urrats bakarrean. CamCraft-ek ez du onartzen erreminta baten doikuntza hausten duen edizio bat, eta erreminta izendatzen du.

Formularioan, **Body diameter** erlaitzaren azpiko gorputzaren altzairuaren zabalera handiena da. Uzkurtze bidezko erreminta-etxe batek bakarrik editatzen du: ER edo Weldon gorputz bat bere muturra bezain zabala da; beraz, horietan editatu **Nose diameter**. **Largest diameter** irakurtzeko soilik da, eta marrazkiaren balioa erakusten du: erlaitzarena edo gorputzarena, zabalena dena. Erlaitzak gorputza estaltzen dion uzkurtze bidezko erreminta-etxe bat ezin da berriro irakurri bere altzairua baino gorputz txikiagoarekin: formularioak eta `edit_user_holder` MCP tresnak errefusatu egiten dute, izena aipatuz, edo erreminta-etxea osagaien editorean irekitzen da.

**Export…** aukerak dokumentuko erabiltzailearen erreminta-etxeak erreminta-etxeen fitxategi batean (`.camcomponents`) idazten ditu. **Import…** aukerak halako fitxategi bat irakurtzen du, eta haren erreminta-etxeak dokumentuko erabiltzailearen erreminta-etxe gisa gehitzen ditu, desegiteko urrats bakarrean. `export_holders` eta `import_holders` MCP tresnek gauza bera egiten dute.

Erabiltzailearen erreminta-etxearen formularioak ingerada puntuz puntu ere edita dezake. **Edit outline…** aukerak **Outline points** sareta irekitzen du: puntu bakoitzeko errenkada bat, bere **Height** eta **Radius** balioekin mm-tan, eta hura kentzeko zakarrontzi bat. **Add point** botoiak errenkada bat gehitzen du, eta **Cancel outline** botoiak edizioa baztertzen du. Gelaxka bakoitzak 0 eta 1000 mm arteko luzera bat onartzen du; luzera ez den edo tarte horretatik kanpo dagoen balio bat errefusatu egiten da, gelaxkaren izena aipatuz (adibidez "Point 3 radius must be from 0 to 1000 mm"), eta ez du ezer aldatzen. Ardatzeko bi puntuek, eta kenduz gero hiru puntu baino gutxiago utziko lituzkeen edozein puntuk, ez dute zakarrontzirik. **Apply outline** botoiak oraindik idazten ari zaren balio bat ere hartzen du; desegiteko urrats bakarra da, eta erreminta-etxea erabiltzen duen erreminta bakoitza eguneratzen du. **Import model (STEP)…** aukerak ingerada `.step` edo `.stp` fitxategi batetik hartzen du. Estutzen duen erreminta-etxe batean (ER matxarda, Weldon zuloa edo uzkurtze bidezko zuloa), ingeradak erreminta-etxea estali behar du muturreko aurpegitik galga-lerroraino, eta tarte horretan haren erradioak erreminta-etxeak estutzen duen kirten handienaren erradioa baino handiagoa izan behar du. Estutzen duen zuloaren barruan geratzen den ingerada edo STEP gorputz bat errefusatu egiten da, izena, altuera eta erradioa aipatuz, eta ez da ezer aplikatzen. Bi botoiak desgaituta daude eremuek aplikatu gabeko aldaketak dituzten bitartean.

Egiaztatu kotak benetako muntaketarekin alderatuta. Liburutegiko sarrera batek ez du neurtzen zure makinan instalatutako erreminta-etxea.

<a id="imported-and-modular-tool-bodies"></a>

## Inportatutako erreminta-gorputzak eta gorputz modularrak

Gehitu erreminta gorputz bat inportatu aurretik. **Body** atalean, aukeratu **Import body…** eta hautatu erreminta-etxe edo muntaketa baten STEP, STL edo OBJ eredu bat. Ardatz nagusiko erreminta baterako, ezarri **Tool axis (model direction, tip to spindle)** eta **Tip offset (model origin above the tip)**. **Pick tip** eta **Pick axis** aukerek aurrebistatik koka ditzakete horiek. Aukeratu **Apply body** kokapena gordetzeko. Bista biratzeak, zoomak eta hautaketek aurrebista aldatzen dute, aplikatu arte.

Torneaketako erreminta-etxe batek norabide erradiala eta ardatz nagusiaren norabidea erabiltzen ditu, baita punta-puntu bat torneaketa-erreferentzia-sisteman ere. Mandrinatzeko barra batek bere gorputzaren erreferentzia-sistema aukera dezake. Egiaztatu aurrebista eta plakatxo-eremuaren edozein ezarpen gorputza aplikatu aurretik.

Inportatutako gorputz batek hainbat pieza modular izan ditzake. **Assembly** atalak pieza bakoitza eta haren koordenatu-sistema izendunak zerrendatzen ditu. Aukeratu **Attach piece…** STEP, STL edo OBJ egokitzaile bat edo estutze-unitate bat gehitzeko. **Target CSYS** eta **Piece CSYS** eremuak hutsik uzteak erlazio automatikoa (mate) eskatzen du ISO 13399 `MCS` eta `CSW` bikote bakar baten artean. Erlazio anbiguo bat ebazteko, aukeratu **Target piece** eta sartu bi koordenatu-sistemen izenak. Piezen zerrendak zerotik hasten diren indizeak erabiltzen ditu. **Remove** botoiak pieza bat kentzen du, desegin daitekeen aldaketa gisa; ezin du azken pieza kendu.

STL eta OBJ formatuek ez dute STEP koordenatu-sistema izendunik. Muntaketa automatikoak erreferentzia-sistema egokirik ez badu, erabili STEP eredu izendun egokiak edo [MCP](@/guide/automate/mcp.md) bidez eskuragarri dauden kokapen-aukera esplizituak. CamCraft-ek erlazio falta direnak edo anbiguoak errefusatu egiten ditu, asmatu ordez. Konbinatutako gorputza proiektuarekin eta erreminta-liburutegiarekin gordetzen da.

**Clear body** botoiak aplikatutako gorputz bat kentzen du. Orduan, fresaketa-erreminta bat bere erreminta-etxearen zilindrora itzultzen da. Gorputzik gabeko torneaketa-erreminta batek ez du ebaluatutako erreminta-etxerik. Irakurri eragiketaren abisuak eta [errefusatzeak](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Erreminta-osagaiak eta pilak

Erreminta bat osagaietatik eraiki daiteke: adibidez, erreminta-etxe bat, matxarda bat eta ebakitzailearen gorputz bat, edo tornuko erreminta-etxe bat eta plakatxo bat. Erreminta bat eraikitzen duen osagaien zerrenda haren osagai-pila da. Dokumentuak partekatutako osagaien taula bat du. Osagai baten edizio batek hura erabiltzen duen erreminta bakoitza eguneratzen du, desegiteko urrats bakarrean, eta erreminta horien eragiketak Stale egoerara pasatzen dira. CamCraft-ek ez du onartzen erreminta batek erabiltzen duen osagai bat ezabatzea, ezta piezak elkarrekin doitzen ez diren pila bat ere, eta izena aipatzen du.

CamCraft-ek ISO 1832 plakatxo-kodeak eta ISO 5608 erreminta-etxeen kodeak irakurtzen ditu. Plakatxo bat erreminta-etxe baten eserlekuan doitzen dela eta kirten bat akoplamendu batean doitzen dela egiaztatzen du. Bateraezintasun bakoitzak arrazoi izendun bat du.

Tool library leihoan:

- **Tool** fitxak erremintaren **Component stack** erakusten du. **Apply stack** botoiak desegiteko urrats bakarrean aplikatzen du. **Detach to standalone tool** aukerak erreminta mantentzen du, osagaiekiko loturarik gabe.
- Pilak pila osoaren galga-luzera, ebaketa-diametroa eta izkinako erradioa erakusten ditu. **Swap** aukerak doitzen den pieza bat jartzen du pieza baten lekuan, desegiteko urrats bakarrean.
- **My library** iturburuak zure osagaien liburutegia eta dokumentuaren osagaien taula erakusten ditu. **Show compatible parts** aukerak hautatutako piezarekin doitzen diren piezak bakarrik erakusten ditu.
- Osagaien editoreak izena, plakatxo-kodea eta erreminta-etxearen galga-luzera editatzen ditu. Haren **Apply** botoiak piezatik eraikitako erreminta bakoitza eguneratzen du, desegiteko urrats bakarrean.

Plakatxo trukagarriak eta eserleku anitz dituzten lauketa-fresek eta fresa dantzariek erreminta-erregistro osoa dokumentuaren osagaietatik hartzen dute: hortz-kopurua, ebaketa-zatiaren luzera, erdian ebakitzea, erremintaren materiala eta ebaketa-datuen errenkadak. Partekatutako plakatxoaren edizio bakar batek halako erreminta bakoitza eguneratzen du.

Zulo biribila edo Weldon zuloa duen VDI zorro batean jarritako mandrinatzeko barra batek ere torneaketa-erreminta bat eratzen du. Pila estazio axialean kokatzen da, orientazioa eserlekuaren eta plakatxoaren eskutik (eskuinekoa edo ezkerrekoa) ondorioztatzen da, eta barra zorroak adierazten duen zuloaren topean bermatzen da, edo bere adierazitako hegalkinean. Hegalkina barraren errenkadako **Stick-out** balioa da: zuloaren muturreko aurpegitik ebaketa-punturaino dagoen distantzia. Toperik gabeko aldez aldeko zulo batean ere balio du; adierazitako tope batek, orduan, barra zenbat sakon sar daitekeen baino ez du mugatzen. Adierazitako hegalkin bat zuloaren topearen gainetik lehenesten da, eta zulo batean dagoen egokitzaile batek ere adieraz dezake bat. Pilaren balioek hegalkina eta barraren diametroarekiko erlazioa erakusten dituzte. Lasaiera-bandak pila osoaren gorputzetan irakurtzen dira, zorroa eta barra batera, barra bere adierazitako hegalkinean dagoela. Errefusatu egiten da, izena aipatuz, hegalkina 0 edo txikiagoa bada, zuloan kirtenik uzten ez badu, edo kirtena zuloaren topetik haratago bultzatzen badu. Zorroaren ardatzean zehar ez doan zulo bat, VDI bloke bat, eta osagai batek tornuko gorputza duen eta beste batek ez duen pila bat ere errefusatu egiten dira, izena aipatuz; ikus [Errefusatze bat irakurtzea](@/guide/reference/refusals.md).

CamCraft-ek, ezer blokeatu gabe, abisu bat ere ematen du zulo biribil edo Weldon zulo batean dagoen barra edo egokitzaile bat bere kirtenaren diametroa (D) halako 4 x baino gehiago ateratzen denean, edo bere kirtenaren 3 x D baino gutxiago dagoenean zuloan helduta. Hauek dira CamCraft-ek altzairuzko mandrinatzeko barra baterako ematen dituen gomendatutako mugak. Osagai-pilak abisua erakusten du (adibidez "overhang 4.6 x D exceeds 4 x D"), eta MCPko `get_tool_assembly` erantzunak `warnings` zerrenda bat ematen du eserleku horretan. Diametroa ezezaguna duen kirten bati ez zaio abisurik ematen. Egiaztatu zure barraren fabrikatzaileak benetan ezartzen dituen mugak.

Torneaketako erreminta bat torno-erreminta-etxe edo mandrinatzeko barra batetik eta plakatxo batetik abiatuta eraiki daiteke. **Component stack** atalak torno-erreminta-etxeak eta haietan doitzen diren plakatxoak eskaintzen ditu. Puntaren erradioa, orientazioa eta zirkulu inskribatua erakusten ditu. Osagai-pilak puntaren erradioaren zentroko muturra, orientazioa (1etik 8ra), puntaren erradioa eta pila osorako lasaiera-gorputz bakarra ematen ditu. Plakatxoa editatzeak hura erabiltzen duen erreminta bakoitza eguneratzen du.

Proiektuak bere osagaien taula eta erreminta bakoitzaren osagai-pila gordetzen ditu (proiektu-fitxategiaren 84 bertsioa). Zure osagaiak erabiltzailearen osagai-liburutegian daude, `components.camcomponents` fitxategian, integratutako erreminta-etxeen eta hasierako erreminten ondoan. **Save to My library** aukerak osagai bat gehitzen dio liburutegi horri. Liburutegiko aldaketa bat **Sync from library** aukeratzen duzunean bakarrik sartzen da proiektu batean, eta hori desegiteko urrats bakarra da. Proiektu bat irekitzeak ez du inoiz liburutegiko aldaketarik bere kabuz aplikatzen.

Osagai-liburutegiak fresaketa-ebakitzaile diren osagaien datuak eta plakatxoen lan-datuak ere gordetzen ditu, aukerako sarrera gisa. **Sync from library** aukerak liburutegiko sarrerak adierazten dituen balioak dokumentura kopiatzen ditu, osagaiaren edizio beraren bidez eta haren mende dauden erremintekin batera desegiteko urrats bakarrean. Eremu bat falta duen liburutegiko sarrera zaharrago batek dokumentuko balioa mantentzen du. Liburutegiak oraindik ere ez du onartzen torno-gorputzik ez sare-erregistrorik.

**My library** atalak "My library is empty" dio, eta lehen gordetzeak fitxategia non sortuko duen adierazten duen fitxategi-bidea ematen du, fitxategi hori existitu arte. Lerro horretako **Change location…** aukerak karpeta-hautatzaile bat irekitzen du eta **My library** zuk aukeratutako karpeta batera eramaten du; **Default location** aukerak atzera itzultzen du. Aukera gorde egiten da berrabiarazi ondoren. CamCraft-ek lehenik karpeta berria egiaztatzen du: bide erlatibo bat, falta den karpeta bat edo han dagoen baina irakurtzen ez den liburutegi-fitxategi bat baztertu egiten dira, "My library location not changed: ..." mezuarekin, eta kokaleku zaharra mantentzen da. Liburutegi-fitxategirik ez duen karpeta berri batek zure sarreren kopia bat jasotzen du; fitxategi zaharra ez da ukitzen.

Osagai-editoreko **Body from file…** aukerak osagai baten gorputza STEP, STL edo OBJ fitxategi batetik ezartzen du, desegiteko urrats bakarrean, eta urrats horretan osagaitik eraikitako erreminta bakoitza berriro eratortzen da. Aukeratu gorputza zerk epaitzen duen: Spindle edo Lathe. STEP fitxategi batek bere ISO 13399 erreferentzia-markoak dakartza; STL edo OBJ fitxategi baterako, **Mesh body** taldeak izen bat, jatorri bat, Z ardatz bat eta X ardatz bat hartzen ditu marko bakoitzeko (**Add frame**, **Remove frame**). Taldeak gordetako fitxategi-izena eta markoak irakurtzeko soilik den testu gisa erakusten ditu. Errefusa editorearen errore-lerroan agertzen da, "mesh body not set:" aurrizkiarekin. Gorputza eskuz editatzeak fitxategiaren erregistroa ezabatzen du. Nabigatzailerako bertsioan botoia desgaituta dago, **Attach piece…** botoia bezala.

Agenteek komando berak erabiltzen dituzte `list_tool_components` tresnaren eta [MCP](@/guide/automate/mcp.md) atalaren gainerako tresnen bidez.

## Plasma-zuziaren errezetak

Plasma-zuzi batek ebaketa-datuen errezetak izan ditzake material jakin baterako eta plaka-lodiera zehatz baterako. Errezeta batek ebaketa-aitzinapena, ebakiaren zabalera eta, aukeran, ebaki aurretiko zulaketaren eta altueraren datuak gordetzen ditu. Proiektuek, erreminta-liburutegiek eta MCPko erreminta-definizioek errenkada horiek kontserbatzen dituzte. Erremintaren orriak kontserbatu egiten ditu, baina oraindik ez ditu material-errenkada arrunt gisa erakusten, eta ez du errezeta-editorerik eskaintzen.

Gordetako errezetak ez du oraindik eragiketa edo postprozesatutako programa aldatzen. Ikusi [Gordetako zuzi-errezetak](@/guide/operations/operations-plasma.md#stored-torch-recipes) eremuak, balidazioa eta egungo mugak ezagutzeko.

## Inportatzea eta esportatzea

**Export library…** aukerak dokumentuko erreminta guztiak idazten ditu `.camtools` fitxategi batean, Tormach PathPilot-en `.csv` erreminta-taula batean edo Hurco WinMax-en `.TCM` liburutegi batean (gordetzeko iragazkiaren edo luzapenaren arabera hautatzen da). Aukeratutako fitxategi-izenak luzapenik ez badu, CamCraft-ek `.camtools` gehitzen du. Jatorrizko formatua JSON da, eta hauek ditu: `format: "camcraft-tools"`, `version` bat, `units: "mm"` eta `{name, definition}` erregistroen `tools` array bat. Idazleak gordetako erreminta-datuek eskatzen duten bertsioa hautatzen du; erreminta-etxeen erreferentziak dituen liburutegi batek gutxienez 4 bertsioa behar du. Ezkerreko ebakitzaile bat duen liburutegi batek 7 bertsioa behar du. 8 bertsioak erreminta-osagaiak eta erreminta-pilak daramatza. Inportazioak erreminta-osagaiak desegiteko urrats berean gehitzen ditu, eta eduki bera duen osagai bat berrerabiltzen du. Id bera baina eduki desberdina duen osagai bat baztertzen du. `.camtools` fitxategietako luzerak milimetrotan mantentzen dira, bistaratzeak hazbeteak erabiltzen dituenean ere. Kontrolagailuko erreminta-zenbakiak dokumentuarenak dira eta ez dira `.camtools` definizioetan gordetzen.

**Import library…** aukerak jatorrizko formatu honetako `.camtools` edo `.json` fitxategiak, Tormach PathPilot-en fresatzeko makinaren `.csv` erreminta-taulak eta Hurco WinMax-en `.TCM` erreminta-liburutegiak onartzen ditu. `{name, definition}` erregistroen JSON array soil bat ere onartzen du, hala nola MCPko `get_job` komandoak zerrendatzen dituen erremintak. `.json` luzapena izateak bakarrik ez du saltzaile baten liburutegia bateragarri egiten. Fusion eta HSMWorks liburutegi-formatuak ez dira onartzen.

Aukeratu inportazio-modua fitxategia ireki aurretik:

| Modua | Eragina |
| --- | --- |
| **Add (rename duplicates)** | Lehendik dauden erremintak mantendu. Erreminta berdin-berdina saltatu. Erabilitako izen bat duen erreminta desberdin bati `Name (2)` izena jarri, eta gero hurrengo atzizki librea. |
| **Update same-named** | Izen bera duten erremintak bertan eguneratu. Mantendu haien kontrolagailu-zenbakiak eta eragiketen erreferentziak. Gehitu izen berriak. |
| **Replace library** | Eguneratu bat datozen izenak eta gehitu izen berriak. Kendu fitxategian ez dauden dokumentuko erremintak, eragiketaren batek erabiltzen dituenak izan ezik. |

**Import tool holders** aukerak (**Settings > Tools and import** atalean; **Import…** menuak harako esteka bat du) kontrolatzen du inportatutako gorputzak erremintekin batera datozen. Lehenespenez markatuta dago eta erabiltzailearen hobespen gisa gogoratzen da. Add moduan, marka kentzean erreminta-erregistro soilak gehitzen dira. Update edo Replace moduan, marka kentzean dokumentuan dagoen erreminta-etxea mantentzen da; gorputzik ez duen fitxategi batek ere erreminta-etxe hori mantentzen du. Mantendutako erreminta-etxeak sartzen den erremintarekin doitu behar du. Inportatutako gorputz-aldaketa batek eragiketak zaharkituta utz ditzake.

Mahaigaineko aplikazioaren atal berean **cadmpeg program** errenkada dago: jatorrizko CAD fitxategietarako cadmpeg bihurgailuaren bide osoa. Utzi hutsik PATH aldagaian bilatzeko. Bideak absolutua izan behar du; baztertutako bidea egoera-lerroan aipatzen da eta ez du ezer aldatzen. Oraindik ez da jatorrizko formaturik bihurtzen haren bidez.

Fitxategi osoa eta planifikatutako inportazioa edozein aldaketaren aurretik egiaztatzen dira. Inportazio bat desegiteko urrats bakarra da. Emaitzak adierazten du zein erreminta gehitu, izenez aldatu, saltatu, eguneratu, ordeztu edo kendu diren, eta zein erreminta-etxe iritsi diren. Ikusi [CLI](@/guide/automate/cli.md) eta [MCP](@/guide/automate/mcp.md) interfaze grafikorik gabeko trukerako.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Makinaren erreminta-taulak (Tormach PathPilot eta Hurco WinMax)

CamCraft-ek kontrolagailuaren erreminta-taulak inportatzen eta esportatzen ditu, zure laneko erreminta-zenbakiak eta diametroak zure makinarekin edo simulagailuarekin bat etor daitezen errenkada guztiak berriro idatzi gabe.

### Tormach PathPilot (.csv)

**Ekarri erremintak PathPilot-etik CamCraft-era:**

1. PathPilot kontrolagailuan (edo PathPilot Hub-en), ireki **Offsets** fitxa eta aukeratu **Export**.
2. Idatzi fitxategi-izen bat eta gorde `.csv` fitxategia. Makina batean, kopiatu fitxategia USB unitate batera **File** fitxatik.
3. CamCraft-en, egin bat dokumentuaren unitateak (**mm** edo **Inches**) zure PathPilot makinaren unitateekin (edo eman `"units"` MCP/script deietan).
4. Ireki **Tool library**, aukeratu inportazio-modu bat (erabili **Replace library** baldin eta `T` zenbakiak partekatzen dituen erreminta-multzo bat ordezten ari bazara), eta aukeratu **Import library…** `.csv` fitxategia hautatzeko.

CamCraft-ek betetako errenkada bakoitzaren erreminta-zenbakia (1–1000), diametroa, deskribapena eta aukerako tokenak (`R:` izkinako erradioa, `loc:` erremintaren ebaketa-zatiaren luzera, `<n>FL` arteka-kopurua, materiala eta Tormach-en `[part]` zenbakia) irakurtzen ditu. PathPilot-en `Description` erremintaren izen gisa mantentzen du eta erreminta-leku hutsak saltatzen ditu. PathPilot-en `Z offset` balioak makinaren betegarriak dira eta ez dira erremintaren hegalkintzat hartzen; `Max RPM` balio negatiboak (hala nola `-2.0` haztagailu batean) markatzaileak dira, ez biraketa-abiadurak. Osatu CamCraft-en falta diren eremuak, hala nola artekak, erremintaren ebaketa-zatiaren luzera, abiadurak/aitzinapenak eta erreminta-etxearen geometria, erremintaren ibilbideak sortu aurretik.

**Bidali CamCraft-eko erremintak PathPilot Hub-era edo makinara:**

1. Esleitu erreminta bakoitzari postprozesatu nahi duzun kontrolagailu-zenbakia (`1`–`1000`). Postprozesatzean, CamCraft-ek kontrolagailuko erreminta-zenbaki horiek `T<n>` gisa idazten ditu (eta `H<n>` luzera-konpentsazioak).
2. **Tool library** leihoan, aukeratu **Export library…** eta gorde `.csv` luzapenarekin (zure PathPilot makinarekin edo Hub profilarekin bat datozen dokumentu-unitateak erabiliz). CamCraft-ek beharrezkoa den `Mill Tool Table` goiburu-errenkada eta `Tool number,Description,Z offset,Diameter,...` zutabeak idazten ditu, konpentsazioak zeroan dituztela.
3. PathPilot-en edo PathPilot Hub-en, ireki **Offsets** fitxa, aukeratu **Import**, eta hautatu esportatutako `.csv` fitxategia, simulagailuak edo makinak zure postprozesatutako `.nc` programaren erreminta-zenbaki eta diametro berak izan ditzan. Ebaki aurretik, neurtu ukituz edo sartu erreminten Z konpentsazioak kontrolagailuan.

### Hurco WinMax (.TCM)

**Import library…** aukerak Hurco WinMax `.TCM` XML erreminta-liburutegiak ere irakurtzen ditu, eta gordetzen ditu erreminta-zenbakiak, izenak, diametroak, ildaska-kopuruak, ildaskaren eta erremintaren luzerak, angeluak, muturraren erradioak, hari-neurriak, fabrikatzaileen izenak eta `AbsoluteGaugeLength` (erreminta-etxearen erreferentzia-luzera gisa). Hurco `ToolType` kodeak zorrozki lotzen zaizkie CamCraft erreminta motei; CamCraft-ek baliokiderik ez duen WinMax erreminta mota oro (hala nola txabeta-artekak egiteko, miru-buztan, izkinak biribiltzeko edo zuloaren inguruko eserlekua atzeko aldetik lautzeko (back spotface) fresak) errefusatu egiten da, mezuan izena aipatuta, asmatu beharrean.

**Export library…** aukerak, `.TCM` luzapenarekin, UTF-8 XML fitxategi bat idazten du, BOM eta CRLF lerro-amaierekin, eta CamCraft-en esku dauden erremintaren geometria-eremuak baino ez ditu jartzen. Kontrolaren egoera-datuak (`UsedTime`, `Flags`, `GeometryFlags` eta haztagailuaren konpentsazio-indizeak) kanpoan uzten dira, WinMax-era inportatzeak erremintaren bizitza edo haztagailuaren datuak berrezar ez ditzan. Esportatutako `.TCM` fitxategi partzialak WinMax 9.01 kontrol batek onartzen dituen ala ez, oraindik makinan egiaztatu behar da.

Fitxategiak `AbsoluteGaugeLength` gisa adierazten duena erremintaren erreminta-etxearen araberakoa da:

| Erreminta-etxea | `AbsoluteGaugeLength` |
| --- | --- |
| Erreminta-etxearen gorputzik gabe | Erremintaren erreminta-etxearen luzera, erremintan sartu den bezala |
| Liburutegiko erreminta-etxea (hautatua, edo makinaren lehenetsia) | Liburutegiko erreferentzia-luzera |
| Tornuko erreminta-etxearen gorputza (mandrinatzeko barra bat) | Erremintaren erreminta-etxearen luzera, erremintan sartu den bezala |
| Marraztutako erreminta-etxe profila, inportatutako erreminta-etxe gorputza, osagai-pila | Fitxategirik ez: esportazioak erreminta errefusatzen du |

Marraztutako edo inportatutako erreminta-etxe batek, edo osagai-pila batek, ez du galga-luzerarik adierazten, eta ez dakigu WinMax zenbakizko kontrol batek zer egiten duen elementu hori falta duen erreminta batekin. Esportazioak halako erreminta errefusatzen du, haren izena aipatuz, eta ez du fitxategirik idazten. Esportatu `.camtools` formatura, erreminta-etxea osorik mantentzen baitu.

Esportazioak, halaber, errefusatu egiten du fitxategiak jaso ezin duen erreminta-etxe diametroa duen erreminta: inportazioak, erreferentzia-luzera duen erreminta bati, kirtenaren diametroaren bikoitza duen erreminta-etxea ematen dio, gutxienez 20 mm-koa. Erreminta-etxe zabalagoa, hala nola liburutegiko erreminta-etxe bat, errefusatu egiten da, mezuan izena aipatuta; gordetzeko, erabili `.camtools`.

## Erreminten zenbakitzea

**Tool number** eremuak makinaren kontrolagailuko zenbakia ezartzen du. Zero balioak esan nahi du erremintak dokumentuko erreminta-zerrendan duen posizioa erabiltzen dela, batetik hasita. Zenbaki esplizitu batek 1 eta 99999 artekoa izan behar du. Makina batek kontrolagailuaren muga txikiago bat adieraz dezake (`tooling.max_tool_number`, ikusi [Makinak](@/guide/check-and-post/machines.md)); postprozesatzaile guztiek errefusatzen dute muga horretatik gorako erreminta-zenbakia. Erreminta-zenbakiak ematen ditu postprozesatutako `T` hitza eta luzera-konpentsazioaren zenbakia, postprozesatzaile horrek halakorik erabiltzen duenean. PathPilot `.csv` edo Hurco `.TCM` taula batetik inportatutako erremintek beren fitxategiko kontrolagailu-zenbakiak (`T<n>`) mantentzen dituzte, eta inportazioa desegin daitekeen urrats bakarra da.

Bi erreminta desberdinek ezin dute zenbaki esplizitu bera erabili. Geroagoko postprozesuko egiaztapen batek zenbaki esplizitu baten eta zerrendako posizioaren araberako zenbaki automatiko baten arteko gatazka ere detektatzen du. Egiaztapena makina bakoitzean erabiltzen diren erremintei aplikatzen zaie, makina horretako lotura desberdinek erabiltzen dituzten erremintak barne. Postprozesatu aurretik, esleitu zenbaki desberdinak, benetako makinaren erreminta-taularekin bat datozenak.

## Ohiko errefusatzeak

| Mezua edo egoera | Ekintza |
| --- | --- |
| `the document has no tools to export` | Gehitu erreminta bat esportatu aurretik. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, onartzen ez den bertsioa edo onartzen ez diren unitateak | Erabili baliozko `.camtools` fitxategi bat, PathPilot `.csv` fitxategi bat edo Hurco `.TCM` fitxategi bat. Mantendu PathPilot fitxategiaren 1. errenkada osorik. |
| Erreminta bat bi aldiz agertzen da, ez du izenik, edo neurri baliogabeak ditu | Zuzendu izendatutako erregistroa. Neurriek finituak eta erreminta motarentzat baliozkoak izan behar dute. |
| Hurco erreminta mota batek ez du CamCraft erreminta motarik | Kendu edo bihurtu izendatutako onartu gabeko Hurco erreminta mota (adibidez, txabeta-artekak egiteko fresa, miru-buztan fresa edo zuloaren inguruko eserlekua atzeko aldetik lautzekoa (back spotface)). |
| `tool number T<n> is already '<other>'s` | Lehenik, erabili **Replace library** modua edo aldatu gatazka sortzen duen dokumentuko erremintaren zenbakia. |
| `nothing to import` | Inportatutako erreminta guztiak bat datoz dagoeneko dokumentuarekin. Ez da aldaketarik behar. |
| `replace would remove tool` | Mantendu erreminta hori liburutegian, edo esleitu beste erreminta bat izendatutako eragiketari. |
| Mantendutako edo inportatutako gorputz bat ez da egokitzen | Zuzendu erremintaren eta gorputzaren kotak edo kokapena. Inportazioak ez du ezer aplikatzen. |
| Erlazio (mate) bat falta da edo anbiguoa da | Eman beharrezko erreferentzia-markoak, eta hautatu izendatutako helburuaren eta piezaren koordenatu-sistemak. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Erabili Haas postprozesatzailea, ezkerreko hariztatzeko ardatza G74 gisa idazten baitu. Beste postprozesatzaileetan, erabili eskuineko hariztatzeko ardatz bat, edo egin haria beste modu batera. |
| `would both post as T` | Eman kontrolagailu-zenbaki desberdinak izendatutako bi erremintei. |

Egiaztapen hauek ez dute ordezkatzen neurketa, makinaren erreminta-taula zuzen bat, ezta [programaren proba](@/guide/fundamentals/proving-out.md) ere.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
