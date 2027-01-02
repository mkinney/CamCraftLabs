> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Postprozesatu Agie Classic Cut 2S ebaketa-lan bat

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

CamCraft-ek zuzenean idazten ditu ingerada nominala, baliabideen manifestua eta piezaren scripta. Lana zero higadura-urratsekin irekitzen da. Hotzean lan egiteko matrize-altzairua (0001 materiala), Berco Cut 0.25 mm haria eta Ra 0.30 µm-ko helburuko akabera eskatzen ditu. Egiaztatu instalatutako kontrolean azpilanaren benetako teknologia, ebaketa-urratsik esleitu aurretik. Kontrolak konpentsazioak eta errepaso-iraganaldiak kalkulatzen ditu. CamCraft-en hari-zentroaren aurrebistak 0.005 mm-ko akabera-tarte adierazgarria erabiltzen du.

## Postprozesatu harizko elektrohigadurako lan-eremutik

1. Muntatu **AGIECUT Classic 2S (template)** loturaren makina gisa. Makina-editorean, ireki **EDM** eta gehitu baldintza bat: IDa **AGIE_QN2**, rola **rough** (arbastaketa), hariaren diametroa **0.25 mm** eta aurrebistako tartea **0.005 mm**. Aplikatu aldaketa hau muntatutako makinari. Aukeratu **Agie Wire EDM (AgieVision)** postprozesatzaile-hautatzailean.
2. Definitu ardatzekin lerrokatutako pieza gordin angeluzuzen bat, oinplanoan gehienez 350 × 250 mm-koa. Aukeratu pieza gordinaren lodiera: 15, 20, 40 edo 80 mm. Pieza gordina eta lan-jatorria, biak batera, tarte horretan sartu behar dira. Egiaztatu Agie Control-en instalatutako piezaren zero-erreferentzia eta ardatzen ibiltarte erabilgarria. CamCraft-ek X edo Y ibiltarte-muga adierazia duten profilak ukatzen ditu, haren aurrebistak ezin baitu kontrolean gordetako ibilbide osoa muga horrekin egiaztatu. Jarri lehen lan-jatorria, biratu gabea, pieza gordinaren goialdean. Haren XY posizioak lanaren koordenatuak zehazten ditu.
3. Erabili modelatutako pieza bakar bat eta sortu **Wire Contour** bakar bat. Pieza gordin berean bitik bederatzira puntzoi egiteko, jarraitu beheko **Taldekatu eutsitako puntzoiak** atala. Matrize-irekidura baterako, jarraitu beheko **Aukeratu matrize-irekidura bat** atala. Plaka bateko bi irekiduratarako, jarraitu beheko **Taldekatu matrizearen bi irekidura plaka batean** atala. Puntzoi baterako, hautatu puntzoiaren eredu osoa. Erabili alde zuzenak, horma bertikalak eta pieza gordinaren planoetan mutur lauak dituen puntzoi bat. Aurpegi zeiharrak onartzen dira. Utzi gutxienez 0.4 mm pieza gordin poligono nominalaren inguruan. Izkin zorrotzek pieza gordin gehiago behar izan dezakete: postprozesatzaileak izkin horretan bi aurpegien desplazatutako zuzenen ebakidura-puntua eta hariak ekortutako eremua ere egiaztatzen ditu. CamCraft-ek izkin bakoitza egiaztatzen du pieza gordinaren hautatutako lodierarako neurtutako arbastu-konpentsazioarekin. Pieza gordinaren marjinak hariaren 0.125 mm-ko erradioa barne hartzen du. Barrurantz sartzen diren ingerada batzuk onartzen dira. Barne-izkin estu batek ez du egiaztapena gainditzen, pieza gordinaren hautatutako lodierarako arbastu-konpentsazioak erpin nominalean 0.002 mm baino gehiago uzten badu. Segmentu laburrek eta elkarrengandik hurbil dauden aurpegiek ez dute egiaztapena gainditzen, ondoz ondoko arbastu-ibilbideek elkar jo badezakete. Puntzoiak kanpoko aurpegi zuzen bat izan behar du, sarrera-mugimendua osorik hondakin aldean geratzeko aukera ematen duena. Gorputz gehigarriak, hautatutako azpiprofilak, zuloak eta mailak ukatu egiten dira. Hautatu 0.25 mm-ko hari bat eta **AGIE_QN2** baldintza. Ezarri lan-planoak pieza gordinaren goialdean eta behealdean, eta zehaztu puntzoiari nola eusten zaion. Eusteko ezarpenak berresten du puntzoia askatzen denean euskarria duela. Mantendu haria bertikal. Konikotasuna, lau ardatzeko mekanizazioa, burnout-a, berariazko akabera-iraganaldi arinak, pieza lotuta eusteko material-zubiak eta pieza-euskarrien ereduak ez dira onartzen.
4. Jarri haria pasatzeko aurrez zulatutako 2 mm-ko zulo baten zentroa hondakin aldean. Zulo osoak pieza gordinaren barruan egon behar du. Utzi aurpegi zuzen baten barruko puntu batera elkarzut hurbiltzeko lekua, gutxienez 3 mm-ko sarrera-mugimenduarekin eta sartze-puntuaren alde bakoitzean gutxienez 3 mm aurpegi zuzenarekin. Sortu eragiketa.
5. Ireki **Post**, aukeratu **One program** (programa bakarra) eta utzi postprozesatzailearen ezarpen orokorrak beren balio lehenetsietan. **Wire EDM technology** atalean, ezarri **Separation cut length (mm)** (bereizte-ebaketaren luzera) **1.0** balioan. Ingerada itxi batean, zero balioak bereiztea zehaztu gabe uzten du eta postprozesatzea blokeatzen du. Mozketa ireki baterako, ikusi **Postprozesatu mozketa ireki zuzen bat**. Luzera hau Agie Control-ek sortzen duen bereizte-segmentuari aplikatzen zaio. Egiaztatu haren posizioa, errepaso-iraganaldiak eta askatze-sekuentzia kontrolaren laneko aurrebistan. Idatzi karpeta nagusia eta **Job folder name** (lanaren karpetaren izena) berri bat, adibidez `PUNCH40`. Erabili gehienez zortzi letra larri edo digitu, letra batekin hasita. Postprozesatzaileak direktorio osoa argitaratzen du balidazioaren ondoren. Aurreko lan bat gordetzeko, eman berriari beste izen bat.

### Aukeratu matrize-irekidura bat

Erabili gordetzen den 20 mm lodiko plaka bat, aldez aldeko irekidura bakarra, goiko eta beheko aurpegi lauak eta horma bertikalak dituena. Beste plaka-lodiera guztiak ukatu egiten dira: kontrolak 20 mm-rako soilik egiaztatu du matrize-zikloa. Wire Contour eragiketaren **Geometry** fitxan, aukeratu **Edges** eta egin klik bikoitza irekiduraren goiko ertzaren aresta batean ertz osoa hartzeko, edo egin Ctrl+klik edo Shift+klik konektatutako arestetan, banan-banan. Ezarri hariaren aldea **Die** (matrizea) aukeran, eta ezarri **Freed piece captured** loturak askatutako soberakinari eusten dionean. CamCraft-ek hautatutako ertza plakaren altuera osoko irekidurarekin alderatzen du. Hutsune itsu bat, kanpoko ertz bat edo osatu gabeko ertz bat ukatu egiten da.

Solido baten (STEP modelo baten) izkin borobilduak arku gisa idazten dira. CamCraft-ek arku bakoitza modeloaren saretatik irakurtzen du berriro, Wire Contour-ek egiten duen bezala, eta ISO objektuak irekiduraren plano batek dituen `G03` bloke berberak ditu. Orduan **Matrize-irekidura lerro eta arkuz osatutako DXF kate batetik** ataleko baldintzak aplikatzen dira. Arkuak ezin badira idatzi, CamCraft-ek alderdiak horma zuzen gisa erabiltzen ditu, eta bazterketak arkuak zergatik ez ziren idatzi ere azaltzen du.

Horma zuzeneko irekidurak ganbila izan behar du. Kontrolak irekiduraren barrualderantz aplikatzen du matrizearen konpentsazioa; beraz, irekiduraren izkin bakoitza plakaren barne-izkin bat da. Izkin bakoitzak ez du egiaztapena gainditzen, 20 mm-ko errenkadako arbastu-konpentsazioak (0.245 mm) erpin nominalean 0.002 mm baino gehiago uzten badu. Izkin elkarzut batek ez du gainditzen. Saretaren alderdiek, adibideko mutur alderdidunetan bezala, gainditzen dute nahikoa luzeak direnean beren arbastu-izkinak bananduta mantentzeko. Utzi gutxienez 0.4 mm plaka eta pieza gordin horma bakoitzaren eta pieza gordinaren ertzaren artean.

Jarri haria pasatzeko 2 mm-ko zulo osoa irekiduraren barruan. CamCraft zulotik gutxienez 3 mm-ko sarrera-mugimendua eta sartze elkarzutaren alde bakoitzean gutxienez 3 mm horma zuzen dituen horma zuzen hurbilenean sartzen da. Sartze-puntua gutxienez 0.4 mm-ra geratzen da beste horma bakoitzetik. ISO objektuak irekidura nominala zerrendatzen du sartze-puntutik hasita, erlojuaren orratzen aurkako noranzkoan, eta konfigurazioaren scriptak matrizearen aldea adierazten du (`c_die`).

### Taldekatu matrizearen bi irekidura plaka batean

Erabili gordetzen den plaka bat, zehazki aldez aldeko bi irekidura dituena, lotura bakarra, 20 mm-ko pieza gordina eta bi eragiketetarako **AGIE_QN2** hari-baldintza bera. Plakak izan behar du eredu bakarra, planorik kokatu gabe. Sortu **Wire Contour** bat irekidura bakoitzeko. Hautatu irekidura bakoitzaren goiko ertza, sartu irekidura horren barruan haria pasatzeko haren zuloa eta berretsi haren soberakinari eusten zaiola. Irekidura bakoitzak goiko **Aukeratu matrize-irekidura bat** ataleko arauak bete behar ditu. Utzi plakaren zerrenda libre bat X edo Y norabidean bi ebaketa-eremuen artean. Azpilan bakoitzaren ebaketa-eremuak irekidura, haria pasatzeko haren zuloa, 3 mm-ko sarrera-mugimendua, arbastuko izkin urrunena eta hariaren 0.125 mm-ko erradioa hartzen ditu. Sortu bi eragiketak eta postprozesatu lanaren karpeta berri batera, gehienez zazpi karaktereko izenarekin. CamCraft-ek ukatu egiten ditu puntzoi bat eta matrize bat talde berean, irekidura bera bi aldiz hautatzea, beste irekidura-kopuru bat duen plaka eta AGIE_BERCO_RA035.

Exekutatu bi irekidurako jatorrizko adibidea proiektuaren errotik.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

`DUODI20` karpetak bi ISO fitxategi, SBR bat eta SBL bat ditu. Ezkerreko `CUT1` azpilanak X−35.5 Y0 puntuan pasatzen du haria. Eskuineko `CUT2` azpilanak X24.5 Y0 puntuan pasatzen du haria. Bi azpilanek matrizearen aldea adierazten dute (`c_die`) eta CCB030 kalitate bakarra erreferentziatzen dute. Esleitu TECCUT errenkada azpilan bakoitzari.

Kontrolean lineaz kanpo egindako egiaztapenean, azpilan bakoitzak **Matrijs** eta `CCB030[4]` erakutsi zituen TECCUT ondoren, 0.245, 0.155, 0.140 eta 0.134 mm-ko konpentsazioekin bere irekiduraren barrualderantz. Egiaztapen formalak ez zuen errorerik eman. Trazaketak lehenik bi irekiduren iraganaldi nagusia ebaki zuen, gero 1 mm-ko bi bereizte-ebaketak, eta gero `CUT1` azpilanaren hiru errepaso-iraganaldiak eta `CUT2` azpilanaren hiru errepaso-iraganaldiak. Ebaketa-mugimendu batek ere ez zuen plaka zeharkatu irekidura batetik bestera. Eutsi bi soberakinei kontrolak bereizte-zati bakoitza askatu aurretik. Egiaztatu kontrolaren aurrebistan barruranzko konpentsazio bakoitza eta bi soberakinen askatzea, lana exekutatu aurretik.

<a id="qn2-offsets-by-stock-thickness"></a>

### QN2 konpentsazioak pieza gordinaren lodieraren arabera

Agie Control-ek hari-zentroaren konpentsazio hauek kalkulatu zituen puntzoi angeluzuzen sintetiko baten kanpoko aurpegi zuzenetan. Kota guztiak milimetrotan daude. AgieVision lanak geometria nominala bidaltzen du. Kontrolean gordetako teknologiak konpentsazio bakoitza aplikatzen du. Postprozesatzailearen berrikuspenak hautatutako lodieraren konpentsazioak adierazten ditu. Egiaztatu kontrolean GRAFICHECK eta FORMALCHECK aurretik.

| Pieza gordinaren lodiera | Arbastaketa | Errepasoa 1 | Errepasoa 2 | Errepasoa 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Lasaiera-egiaztapenak arbastu-konpentsazioaren eta hariaren erradioaren batura gorantz biribiltzen du, milimetroaren hurrengo hamarrenera. Lau lodiera horietarako, 0.4 mm ematen du aurpegi zuzen batean. Izkin zorrotz batean, postprozesatzaileak lodiera horretarako ingletea bereizita egiaztatzen du. Beste lodiera guztiak ukatu egiten dira. Kontrolean egindako neurketa propioak behar dituzte.

### Eskatu Ra 0.35 µm 20 mm-ko puntzoi bakar baterako

Hotzeko lanetarako 20 mm-ko matrize-altzairuan poligono itxiko puntzoi bat egiteko, **CCB035** kalitatea eska dezakezu CCB030 kalitatearen ordez. Gehitu muntatutako makina-baldintza bat, honako hauekin: ID **AGIE_BERCO_RA035**, rola **rough** (arbastaketa), hariaren diametroa **0.25 mm** eta aurrebistako tartea **0.005 mm**. Hautatu **AGIE_BERCO_RA035** Wire Contour eragiketaren baldintza-eremuan. Proiektu-fitxategiak hautapena gordetzen du. Lanak **Ra 0.35**, **Te 1.50** eta **Tkm 1.00** eskatzen ditu, abiadura-aukera (**Snelheid** kontrolean) aktibatuta eta beste bi aukerak desaktibatuta. Lanak ez du teknologiarik aktibatzen: inportatu ondoren, lanak **CCB035[0]** erakusten du. Lanaren gainerako fitxategi guztiak CCB030 kalitaterako direnen berdinak dira.

Lineaz kanpoko kontrolean, eskaera honen TECCUT goiburuak **TYPE:VS** erakusten du, eta TECCUT-ek Ra 0.35 teknologia hau aurrehautatzen du: **`estbca25nsn060b035020`**. Identifikatu teknologia izen horren bidez. TECCUT-en lehen zutabeko zenbakia bat-etortze distantzia bat da, eskaeraren arabera aldatzen dena; ez da errenkada-zenbakia. Teknologia hori esleituta, lanak **5 passes** ditu (ebaketa nagusia eta lau errepaso-iraganaldi), konpentsazio hauekin: **0.234, 0.189, 0.154, 0.139 eta 0.129 mm**. Azken errepasoa ebaketa nagusiaren noranzkoan egiten da eta ingeradaren aurpegian amaitzen da. Goiburua, aurrehautatutako teknologia, iraganaldi kopurua edo konpentsazioak desberdinak badira, gelditu eta ez egin ebaketa. Ra eskatutako balioa da; benetako ebaketa batek bakarrik neur dezake gainazala.

CamCraft-ek ez du AGIE_BERCO_RA035 onartzen pieza gordinaren beste lodiera batzuetarako, matrize-irekidura baterako, mozketa ireki baterako, puntzoi-talde baterako, ezta DXF zirkulu edo zirkuitu-forma baterako ere. Ez da fitxategirik idazten. Erabili AGIE_QN2 lan horietarako.

Exekutatu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript`, irteera `FINE20` direktorio berri batera idazteko.

### Eskatu Cobra Cut D 0.25 mm 40 mm-ko puntzoi baterako

Hotzeko lanetarako 40 mm-ko matrize-altzairuan poligono itxiko puntzoi bat egiteko, Cobra Cut D 0.25 mm haria erabil dezakezu. Gehitu muntatutako makina-baldintza bat, rola **rough** (arbastaketa), hariaren diametroa **0.25 mm** eta aurrebistako tartea **0.005 mm** dituena, eta hautatu Wire Contour eragiketaren baldintza-eremuan. Baldintza bakoitzak bere kalitate-izena eskatzen du:

| Baldintza | Kalitatea | Eskaera | Iraganaldiak | Konpentsazioak (mm) |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, hiru aukera desaktibatuta | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, hiru aukera desaktibatuta | 3 | 0.245, 0.165, 0.140 |

Piezak eta lanak, biek, **Cobra Cut D 0.25** haria ezartzen dute. Lanak 1 mm-ko bereizketa mantentzen du. CamCraft-ek kalitatearen lehen konpentsazioa erabiltzen du arbastuko lasaiera-egiaztapenetarako. Konpentsazioak lineaz kanpoko bi lan sintetikotatik datoz. Mugimendu-balioak dira; benetako pieza batek bakarrik neur dezake gainazala. TECCUT esleitu aurretik, egiaztatu kontrolak Cobra Cut D 0.25, eskatutako kalitatea eta iraganaldi kopurua erakusten dituela. Horietako bat desberdina bada, gelditu eta ez egin ebaketa.

CamCraft-ek ez ditu AGIE_COBRA_RA030 eta AGIE_COBRA_RA070 onartzen pieza gordinaren beste lodiera batzuetarako, matrize-irekidura baterako, mozketa ireki baterako, puntzoi-talde baterako, ezta DXF zirkulu edo zirkuitu-forma baterako ere. Ez da fitxategirik idazten.

## Probatu puntzoi sintetikoa

Proiektuaren errotik, exekutatu emandako scripta CamCraft-en mahaigaineko CLIren konpilazio lokal batekin.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Scriptak 40 × 20 × 20 mm-ko puntzoi angeluzuzen original bat inportatzen du, 80 × 60 × 20 mm-ko pieza gordinean kokatzen du eta haria pasatzeko puntua X−30 Y0 puntuan ezartzen du. Haren post-deiak bereizketa-ebaketa `options: {separationLengthMm: 1.0}` bidez hautatzen du. Lanean, pieza gordinaren goiko aldea Z0 da. `PUNCH40` direktorioak ingerada nominala du `PUNCH40.ISO` fitxategian, haren inportazio-erreferentzia `PUNCH40.SBR` fitxategian, eta pieza, hasiera-puntua eta eskatutako kalitatea `PUNCH40.SBL` fitxategian. Lehendik dauden helburuak ez dira onartzen. Editatu scriptaren irteera-izena beste lan bat sortzeko.

Sarrera zeiharra probatzeko, exekutatu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript`, `POLY20` helburu berri batekin. Puntzoi pentagonal honek 3:4 maldako sarrera-aurpegi bat du. Haria pasatzeko zulotik, X−20.5 Y6 puntuan, X−12.5 Y0 puntura hurbiltzen da, aurpegi horren erdialdearekiko perpendikularki.

Exekutatu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` 7:10 maldako sarrera-aurpegi baterako. `SLOPE20` lanak zulatutako zuloa X−20.5 Y6 puntuan mantentzen du. Haren sarrera perpendikularra bost hamartarreko ISO koordenatuen artean geratzen da. CamCraft-ek sarrera gehienez 0.00001 mm mugi dezake hondakin-aldera, sarrera-mugimendua, bereizketarako lekua eta arbastu-iraganaldiaren lasaiera mantenduz. Bi lanak zero higadura-urratsekin irekitzen dira, lan angeluzuzena bezala.

Exekutatu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` 20 mm zabaleko eta 1 mm sakoneko barrurako hozka baterako. `NOTCH20` lana X−20 Y0 puntuan sartzen da, X−30 Y0 puntuko zulotik. Hozkaren mutur nominala X0 Y9 puntuan dago. Lana zero higadura-urratsekin irekitzen da, beste lanak bezala.

Exekutatu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` matrize-irekidura baterako. Scriptak 60 × 60 × 20 mm-ko plaka baten goiko ertz osoa hautatzen du, 70 × 70 × 20 mm-ko pieza gordinean. 38 aldeko irekidurak horma zuzenak ditu X±12.5 kokapenetan eta mutur erdizirkular facetatuak. `DIE20` lana X−12.5 Y0 puntuan sartzen da horman, X−5.5 Y0 puntuko zulotik. Zero higadura-urratsekin irekitzen da. Haren konfigurazio-scripta puntzoiaren konfigurazioa da, matrize-aldearekin.

## Taldekatu eutsitako puntzoiak

Erabili lotura bakar bat, 20 mm-ko pieza gordinarekin eta bi eta bederatzi artean modelatutako puntzoi osorekin. Sortu **Wire Contour** bat puntzoi bakoitzerako. Hautatu puntzoiaren modeloa, hariaren **Punch** aldea, eta hari-erreminta bera eta **AGIE_QN2** baldintza denetarako. Eman eragiketa bakoitzari haria pasatzeko bere zuloa, eta berretsi kaptura puntzoi bakoitzerako bereiz. Modelo bakoitzak eragiketa bakar baten puntzoia izan behar du. Ez da onartzen beste modelorik, kokatutako planorik, matrize-irekidurarik, mozketa irekirik edo hamargarren eragiketarik.

Utzi banda libre bat X edo Y ardatzean zehar puntzoi-bikote bakoitzaren ebaketa-eremu osoen artean, baita programan elkarren ondoan ez dauden bi puntzoiren artean ere. Puntzoi bakoitzaren eremuak barne hartzen ditu solidoa, haria pasatzeko zuloa, 3 mm-ko sarrera-mugimendua, 20 mm-ko errenkadaren arbastuko izkinarik urrunena eta 0.125 mm-ko hari-erradioa. CamCraft-ek ez du lana onartzen bi eremu bereizita ez daudenean, eta mezuak bi lanen izenak ematen ditu. Egiaztapen honek baliteke seguruak diren zenbait diseinu habiaratu edo diagonal ez onartzea.

Aukeratu lan-izen berri bat, gehienez zazpi letra eta zifrakoa. Postprozesatzaileak zifra bat gehitzen dio izenari ISO objektu bakoitzeko, adibidez `PAIR201.ISO` eta `PAIR202.ISO`. SBR bakarrak ISO objektu guztiak zerrendatzen ditu, eta SBL bakarrak talde bat du, `CUT1`, `CUT2` eta abarreko lanekin, programaren ordenan. Lan guztiek pieza gordinaren jatorria eta eskatutako kalitate bakarra erabiltzen dute. Lan bakoitza zero higadura-urratsekin irekitzen da. Esleitu TECCUT lan bakoitzari. Kontrolaren aurrebistan, egiaztatu lan bakoitzaren profil- eta bereizketa-sekuentzia eta haria pasatzeko zuloa. Kontrolak puntzoi guztien profil-iraganaldiak amai ditzake, haien bereizketa-ebaketak hasi aurretik.

Exekutatu adibide originala biltegiaren errotik:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Ezkerreko puntzoi angeluzuzena X-30 Y0 puntuan hasten da. Eskuineko bost aldeko puntzoia X1 Y0 puntuan hasten da. Kopiatu `PAIR20` direktorioko lau fitxategiak elkarrekin.

Hiru puntzoiko adibideak bost fitxategiko `TRIO20` lana idazten du. Sareta-adibideak bederatzi puntzoi angeluzuzen kokatzen ditu, zentrotik zentrora 32 mm-ko distantziarekin, 120 × 100 × 20 mm-ko pieza gordinean, eta hamaika fitxategi idazten ditu `NINE20` direktorioan. Puntzoi bakoitza bere zentrotik 13 mm ezkerrera hasten da.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Postprozesatu mozketa ireki zuzen bat

Erabili hotzeko lanetarako 20 mm-ko matrize-altzairua, Berco Cut 0.25 mm eta AGIE_QN2. Modelatu gelditzen den solidoa altuera osoko prisma bakar gisa. Hautatu pieza gordin angeluzuzenaren aurkako aurpegietara iristen den horma-ertz zuzena, X edo Y ardatzarekiko paraleloa. **Geometry** atalean, aukeratu **Left** edo **Right**, ebakiaren zabalera hondakin-aldean gera dadin hautatutako katea zeharkatzen den noranzkoan. Kendu **Start hole stated** aukeraren marka. AgieVision postprozesatzaileak ebaketa nominalaren mutur bakoitza 4 mm luzatzen du materialetik kanpora. Mutur bakoitzean hurbilketa perpendikular bereizi bat erabiltzen du.

Lotu bi pieza emaitzak bereiz, bakoitza bere bridarekin. Mantendu bridak hariaren ibilbide osotik, 4 mm-ko luzapenetatik eta 3 mm-ko bi hurbilketetatik aparte. Arbastu-iraganaldiak soberakina askatzen du, beste hiru errepaso-iraganaldien aurretik. Jasotzaile bat bakarrik jartzeak ez du eragozten soberakina mugitzea. Zentratu pieza gordina instalatutako X eta Y ibiltarteen erdiko puntuetan. **Passes** atalean, berretsi **Both pieces clamped through all passes** eta **Stock centered in installed XY travel**. Postprozesatzaileak materialetik kanpoko luzapenak, hurbilketa-puntuak, lanaren jatorria eta hariaren inguratzailea egiaztatzen ditu, zentratutako 350 × 250 mm-ko ibiltartearen aurrean. 20 mm-ko errenkadaren arbastu-konpentsazioa (0.245 mm) gehi 0.125 mm-ko hari-erradioa erabiltzen du. Erabili 3.6 mm edo gutxiagoko irteera-lasaiera.

Aukeratu **Agie Wire EDM (AgieVision)**, ezarri **Separation cut length (mm)** zero balioan eta aukeratu irteera-direktorio berri bat. Kontrolagailuak piezan zeharreko mugimenduaren noranzkoa txandakatzen du ondoz ondoko iraganaldietan. TECCUT ondoren, 20 mm-ko errenkadaren lau iraganaldiak 0.245, 0.155, 0.140 eta 0.134 mm-ko konpentsazioa dute hondakin-aldera. Mekanizatu aurretik, ikuskatu egiaztapen formala eta marraztutako lau ebaketa-iraganaldiak.

Exekutatu bi adibide originaletako edozein biltegiaren errotik:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Adibideek 80 × 60 × 20 mm-ko pieza gordin sintetiko baten aurkako aldeak hautatzen dituzte. Bakoitzak AgieVision lan bat idazten du, `LOWER20` edo `UPPER20` izenekoa. Lan bakoitza zero higadura-urratsekin eta bereizketa-ebaketarik gabe irekitzen da. Ezkerreko lanak `c_left` aldea du eta eskuinekoak `c_right`. `stp1` sarrera-puntua eta `stp2` irteera-puntua pieza gordinaren aurkako aurpegietatik 4 mm harago eta lerrotik 3 mm hondakin-aldera daude. Egiaztapen formalaren aurretik, esleitu dagokion TECCUT errenkada kontrolean.

## Puntzoia DXF zirkulu edo zirkuitu-forma batetik

Sortu 20 mm-ko lodierako kutxa-formako pieza gordina, inportatu DXF profil bat eta jarri pieza gordinaren goiko aurpegian. Sortu **Wire Contour** puntzoi bertikal bat, askatutako pieza atxikita duena. **Geometry** atalean, hautatu puntzoiaren ingeradaren kate itxia. Kateak DXF `CIRCLE` bakarra izan behar du, edo pista-forma bat: bi lerro zuzenek eta erradio bereko bi `ARC` entitate erdizirkular ukitzailek osatua. Alde zuzenek gutxienez 6 mm-ko luzera izan behar dute. Planoaren gainerako geometriak ebaketatik aparte geratu behar du.

Sorgailuak eta hariaren legeek benetako arku bakoitza 0.000025 mm-ko tartearen barruan inguratzen duen poligono bat erabiltzen dute. AgieVision ISO objektuak arku nominalak ditu: `G03` blokeak, arkuen zentro zehatzak `I` eta `J` balio inkrementalen bidez emanda. Kontrolak bere hari-konpentsazioa aplikatzen du. Konfigurazio-scripta modelatutako puntzoiarena da.

AgieVision lanak muga hauek ditu:

- Pista-formak X edo Y ardatzarekiko paraleloak diren alde zuzenak ditu. Jarri haria pasatzeko zuloa alde zuzen batetik kanpora, gutxienez 3 mm-ra, sarrera perpendikularraren alde bakoitzean alde zuzen horren gutxienez 3 mm geratzen direla.
- Zirkuluak 6 eta 15 mm arteko erradioa du. Jarri haria pasatzeko zuloa erradio horizontal edo bertikal batean, zirkulutik kanpora gutxienez 3 mm-ra. ISO objektua zirkuluaren puntu horretan hasten da eta bi erdizirkulu ditu. Kontrolak 1 mm-ko bereizketa zirkuluan zehar aplikatzen du.
- Zentroek, erradioak eta arkuen muturrek bost hamartarreko ISO saretan egon behar dute.
- Pieza gordinak gutxienez 0.4 mm izan behar ditu arku bakoitzaren muturreko puntutik harago, eta zulo osoak pieza gordinaren barruan egon behar du. Planoaren gainerakoak eremu horretatik kanpo geratu behar du.

Arkuak dituzten matrize-irekidurak, pieza gordinaren beste altuerak eta taldeak ez dira onartzen. Exekutatu jatorrizko adibideak biltegiaren errotik, bakoitza helburu berri batekin:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

`RACE20` lanak R10 pista-forma bat du, lekuz aldatua eta 90 gradu biratua, muturreko erdizirkuluen zentroak X−6 Y1 eta X10 Y1 puntuetan dituela. `CIRCLE20` lanak R10 zirkulu bat du, zuloa X−17 Y0 puntuan duela. `NORTH15` lanak R15 zirkulu bat du, zuloa X0 Y22 puntuan duela.

## Puntzoia lerro eta arku ukitzailez osatutako DXF begizta ganbil batetik

`LINE` eta `ARC` entitatez osatutako DXF kate itxi bat, zirkulua edo pista-forma ez dena, puntzoia ere izan daiteke. Hautatu katea pista-forma baterako bezala. Baldintza hauek bete behar dira:

- Juntura bakoitzak ukitzailea izan behar du, eta begiztak ganbila izan behar du: arku bakoitzak erlojuaren orratzen aurkako noranzkoan biratzen du puntzoiaren inguruan, gehienez 180 gradu. Arkuek 0.5 eta 20 mm arteko erradio desberdinak izan ditzakete.
- Begiztak gutxienez alde zuzen bat eta gehienez 128 segmentu ditu.
- Gutxienez alde zuzen bat X edo Y ardatzarekiko paraleloa da. Jarri haria pasatzeko zuloa alde horretatik kanpora, gutxienez 3 mm-ra, sarrera perpendikularraren alde bakoitzean alde zuzen horren gutxienez 3 mm geratzen direla. Gainerako aldeak zeiharrak izan daitezke.
- Juntura eta arku-zentro guztiek bost hamartarreko ISO saretan egon behar dute. Postprozesatzaileak arku bakoitzaren bi muturretako erradioaren karratu zehatza eta juntura bakoitzeko norabide ukitzailea egiaztatzen ditu sareta-unitateetan.
- Pieza gordinak gutxienez 0.4 mm izan behar ditu begiztaren muturreko puntu bakoitzetik harago, eta zulo osoak pieza gordinaren barruan egon behar du. Planoaren gainerakoak eremu horretatik kanpo geratu behar du.

Sorgailuak eta hariaren legeek gehienez 2,048 (bi mila eta berrogeita zortzi) erpineko poligono bat erabiltzen dute, benetako arku bakoitza 0.000025 mm-ko tartearen barruan inguratzen duena. AgieVision ISO objektuak amaiera-puntu eta arku-zentro nominal bakoitza mantentzen du. Kontrolak bere hari-konpentsazioa aplikatzen dio arku eta zuzen bakoitzari.

Exekutatu jatorrizko adibideak biltegiaren errotik, bakoitza helburu berri batekin:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

`ROUND20` lanak lau izkina-arku ditu, 6 eta 4 mm-ko erradioak txandakatuta, eta zuloa X0 Y−21 puntuan. `THREEARC` lanak 143.13, 126.87 eta 90 gradu inguru hartzen dituzten hiru R5 arku, alde zuzen zeihar bat eta zuloa X12 Y−12 puntuan ditu.

## Matrize-irekidura lerro eta arkuz osatutako DXF kate batetik

`LINE` eta `ARC` entitatez osatutako DXF kate itxi bat 20 mm-ko plaka bateko matrize-irekidura bat izan daiteke. Irekidurak sarguneak izan ditzake: plakaren zatiak irekiduraren barrurantz irten daitezke. Ezarri hariaren aldea **Die** baliora, hautatu katea puntzoi baterako bezala, jarri haria pasatzeko zuloa irekiduraren barruan eta aktibatu **Freed piece captured**. Baldintza hauek bete behar dira:

- Arku bakoitza modu ukitzailean lotzen da ondoko elementuekin. Bi horma zuzen soilik elkar daitezke izkina bizi batean.
- Plaka irekiduraren barrurantz irteten den lekuko izkina bizia onartzen da: kontrolak haria haren inguruan biratzen du. Plakaren barne-izkina bizi batek huts egiten du, arbastuko konpentsazioak (0.245 mm) 0.002 mm baino gehiago uzten badu erpinean. Erabili biribiltze bat hor.
- Erlojuaren orratzen aurkako noranzkoko irekiduran noranzko berean biratzen duen arku batek (plakaren barne-biribiltze bat) arbastuko konpentsazioa, 0.245 mm, baino erradio handiagoa izan behar du. Kontrolak ez dio uko egiten arku txikiago bati: konpentsazio handiagoa duen iraganaldi bakoitzetik kanpo uzten du arku hori, eta ebaketa izkina bizi batekin egiten du. CamCraft-ek ez du halako arkurik onartzen. Arku guztiek 0.5 eta 20 mm arteko erradioak dituzte.
- Elkarren ondokoak ez diren hormak arbastuko bi konpentsazio gehi arbastuko izkina luzeena baino gehiago bereizita geratzen dira, hau da, 1 eta 1.2 mm artean gutxi gorabehera.
- Gutxienez horma zuzen bat X edo Y ardatzarekiko paraleloa da. Jarri zuloa irekiduraren barruan, horma horretatik gutxienez 3 mm-ra, sarrera perpendikularraren alde bakoitzean hormaren gutxienez 3 mm geratzen direla. 2 mm-ko zulo osoa horma guztietatik 1 mm baino urrunago dago, eta sarrera-mugimendu zuzena beste horma guztietatik 0.4 mm baino urrunago geratzen da. CamCraft horrelako horma hurbilenean sartzen da.
- Juntura eta arku-zentro guztiek bost hamartarreko ISO saretan egon behar dute, arku bakoitzaren bi muturretan erradioaren karratu berdinekin. Erradioak apur bat desberdinak dituen arkuaren zentroa mugitu egiten du kontrolak, eta ez du ibilbiderik marrazten aldea handiagoa denean.
- Utzi gutxienez 0.4 mm plaka pieza gordinaren ertzaren eta irekiduraren horma eta arku-muturreko puntu bakoitzaren artean. Planoaren beste geometriak ez du irekidura ukitu behar, ezta bertan sartu ere.

ISO objektuak irekidura nominala zerrendatzen du sarreratik hasita, erlojuaren orratzen aurkako noranzkoan, `G01`, `G02` eta `G03` blokeekin eta `I`/`J` zentro inkrementalekin. Konfigurazio-scripta matrizearen konfigurazioa da (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

`REENT20` lanak R2 izkinak, bi punta zorrotz dituen hortz bat eskuineko horman, R4 punta biribila duen mihi bat goiko horman eta zuloa X0 Y−7 puntuan ditu. Kontrolaren softwarearen lineaz kanpoko kopia batean, lana zero urratsekin inportatu zen, 20 mm-rako TECCUT errenkada hartu zuen eta FORMALCHECK gainditu zuen. Grafikoak arbastuko iraganaldia irekiduraren barruan, arku zentrokide bat biribiltze bakoitzeko, bira biribil bat hortz-punta bakoitzean eta sarreraren aurreko 1 mm-ko bereizketa erakutsi zituen.

## Ireki lana Agie kontrolean

Mantendu lanaren direktorioko fitxategi guztiak elkarrekin. Puntzoi-talde batek ISO objektu bana du lan bakoitzeko: inportatu horietako bakoitza. Kontrolaren fitxategi-kudeatzailean, ireki **Imp/exp** eta inportatu ISO objektua **ISO Sys** atalera. Ondoren, inportatu SBL fitxategia **SBL Sys** atalera, dagokion SBR fitxategia SBL fitxategiaren ondoan mantenduz. Piezen zerrendan, aukeratu **New workpiece → Script Files**, hautatu inportatutako SBL fitxategia eta berretsi **OK** sakatuta.

Hautatu sortu berri den pieza. Inportazioa errepikatu ondoren, lehenagoko pieza batek bere mekanizazio-urratsak gorde ditzake. Ziurtatu lan berriaren ISO geometria eta haria pasatzeko zuloa bat datozela loturarekin. Egiaztatu lan berriak **[0]** erakusten duela. Une honetan, **FORMALCHECK** egiaztapenak teknologia definitu gabea dela jakinarazi behar luke.

1. Ireki **Work Details** lan berrian. Egiaztatu altzairua **0001**, haria **Berco Cut 0.25**, hautatu duzun pieza gordinaren altuera (**15**, **20**, **40** edo **80 mm** puntzoi baterako, **20 mm** matrize baterako) eta lanaren indarrean dagoen kalitatea. Eskatutako **CCB030** balioak **Ra 0.30**, **Te 1.50** eta **Tkm 1.00** dira, hiru aukera desgaituta dituela. **CCB035** kalitaterako, eskatutako Ra **0.35** da eta abiadura-aukera aktibatuta dago. Egiaztatu kontrolak erakusten dituen bi aukerak. Kontrolean lehendik gordeta dagoen eta izen bera duen kalitate batek balio desberdinak izan ditzake.
2. Ikusgai dagoen baliorik desberdina bada, erabili **Quality → Define** lan honetan, eskatutako balioak hautatzeko. Berretsi indarrean dauden ezarpenak aurrera jarraitu aurretik.
3. Ireki **Technology**, hautatu **TECCUT** eta aukeratu **Assign** dagokion errenkadan. Ikuskatu sortutako urratsak. Arbastuko eta errepaso-iraganaldien konpentsazioek bat etorri behar dute [QN2 konpentsazioak pieza gordinaren lodieraren arabera](#qn2-offsets-by-stock-thickness) ataleko hautatutako lodieraren errenkadarekin, hurrenkera horretan. Postprozesatzailearen berrikuspenak lau konpentsazio berak aipatzen ditu. **CCB035** kalitaterako, egiaztatu horren ordez teknologiaren izena eta **Eskatu Ra 0.35 µm 20 mm-ko puntzoi bakar baterako** ataleko bost konpentsazioak. Matrize-plaka batek eta ebakitze ireki batek beti 20 mm-ko lodiera dute, beraz, 20 mm-ko errenkada erabiltzen dute. 20 mm-ko pieza gordinerako, konpentsazioak **0.245, 0.155, 0.140 eta 0.134 mm** dira.
4. Exekutatu **FORMALCHECK**. Aztertu erroreak eta abisuak. Gorde pieza eta exekutatu **GRAFICHECK**. Begiratu instalatutako XY datum erreferentzia eta ibiltartea, zulotik egiten den hurbiltzea eta konpentsazioa: puntzoi batean kanpoaldetik, matrize-irekidura batean barrualdetik. Egiaztatu 1 mm-ko banatze-sekzioa, errepaso-iraganaldien sekuentzia eta puntzoia edo barruko hondakina askatzen denean eusteko euskarria. CamCraft-ek ez du eskuzko etenaldirik agintzen banatze-sekzioaren ebaketaren aurretik.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=eu&commit=485ba2026fa8702e87091060be95f53cab10e857) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=eu&commit=485ba2026fa8702e87091060be95f53cab10e857).
