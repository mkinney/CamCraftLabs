+++
title = "Arazoak konpontzea"
description = "Bilatu ikusten duzun mezua, eta ikasi zer esan nahi duen eta nola konpondu."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Orri hau ikusten duzunaren arabera antolatuta dago. Bilatu mezua (edo haren hasiera; angelu-parentesien arteko zatiak zure eragiketarekin, erremintarekin edo zenbakiekin betetzen dira), irakurri zer esan nahi duen, eta jarraitu konponbideari. Ukapenen atzean dauden arauetarako, ikusi [Ukapen bat irakurtzea](@/guide/reference/refusals.md).

## Aplikazioak ez du leihorik irekitzen

### `no GPU adapter could render to this window`

**Esanahia.** CamCraft-ek txartel grafikoarekin marrazten du, eta probatu dituen egokitzaileetako batek ere ezin izan du leihoan irudirik aurkeztu. Ondoren, mezuak zer probatu den eta zer alde batera utzi den zerrendatzen du.

**Kausak.** Kontrolatzaile grafiko zaharra edo falta dena; GPUrik gabeko urruneko mahaigaina edo makina birtuala; backend grafiko bakar batean soilik funtzionatzen duen kontrolatzailea.

**Konponbidea.**
1. Eguneratu kontrolatzaile grafikoa eta abiarazi aplikazioa berriro.
2. Hautatu backend bat: abiarazi CamCraft `--gpu-backend dx12`, `metal`, `vulkan` edo `gl` aukerarekin, edo ezarri `CAMCRAFT_GPU_BACKEND` ingurune-aldagaia horietako batean. Komando-lerroko aukerak lehentasuna du aldagaiaren gainetik.
3. Txartel bat egokia ez bada, izendatu nahi duzuna `--gpu <part of its name>` erabiliz (edo `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Esanahia.** Eskatu duzun backend-a ez da lauetako bat. CamCraft-ek izena aipatuz ukatzen du, isilean beste bat hautatu beharrean.

**Konponbidea.** Zuzendu idazkera `--gpu-backend` aukeran edo `CAMCRAFT_GPU_BACKEND` aldagaian. Baliorik gabeko aukera bat (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) era berean ukatzen da: eman balio bat.

## Mahaigaina izoztu edo berrabiarazi egiten da CamCraft irekitzean (Linux, bi GPU)

**Esanahia.** Txartel grafiko bat baino gehiago duzu, eta CamCraft-ek bere leihoa monitorerik konektatuta ez duen txartel diskretu batean marraztu du, zure monitoreak beste txartelean dauden bitartean (askotan prozesadorean integratutakoan). Wayland mahaigain batzuek ezin dute irudia hartu monitorerik gidatzen ez duen txartel batetik. KDE Plasma 6.8 eta Intel Arc txartel batekin ikusi da mahaigaineko ordenagailu batean: mahaigainak `Vulkan device lost` erregistratzen du eta huts egin dezake, eta horrek irekitako leiho guztiak ixten ditu. Txartel bereko beste programa batzuek gauza bera eragiten dute, adibidez `vkcube`; beraz, kausa mahaigaina eta kontrolatzaile grafikoa dira, ez CamCraft.

Erregistroak (`camcraft.log`) adierazten du zein txartel erabili den. Bigarren txartel bat eskuragarri zegoenean, `gpu: drawing on the discrete` hasten den lerro bat ere badu.

**Konponbidea.** Hautatu zure monitoreak konektatuta dauden txartela:
1. Abiarazi CamCraft `--gpu <part of its name>` aukerarekin, adibidez `--gpu "UHD Graphics 630"`, edo ezarri `CAMCRAFT_GPU` testu berarekin. Izenak erregistroaren `gpu: seen` lerroetan daude.
2. Edo exekutatu X11 bidez Wayland-en ordez, horrela txartel diskretua mantentzen da: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU bidezko kalkulua CPUra itzultzen da

Erregistroak `uncaptured GPU error` edo `GPU compute device lost` jakinaraz dezake. Orduan, partekatutako kalkulu-gailua desgaituta geratzen da prozesuaren gainerako denboran. CamCraft-ek lehen hutsegitearen arrazoia gordetzen du, behin erregistratzen du, eta CPU bidea erabiltzen du ondorengo lehengai-ebaketen kalkuluetarako. Ez du huts egin duen kalkulu-gailua behin eta berriz birsortzen.

Kalkulua desgaituta hasteko, ezarri `CAMCRAFT_GPU_COMPUTE=off` CamCraft abiarazi aurretik. Horrek ez du leihoa marrazten duen egokitzailea hautatzen. Kalkuluaren ordezko bidea ez da kontrolatzaile grafikoaren hutsegite guztietatik berreskuratzeko modua: leihoa ezin bada errendatu, erabili goiko leihoaren arazoak konpontzeko urratsak. CPUra itzultzeak ez du egiaztapena saihesten, ezta makinaren segurtasuna bermatzen ere.

## Postprozesatzea

Hauek guztiak **Post refused** leihoan agertzen dira; ez da ezer idatzi fitxategian.

### `no operations to post`

**Esanahia.** Dokumentuak ez du idazteko eragiketarik.

**Konponbidea.** Gehitu eragiketa bat, gero sortu eta postprozesatu berriro.

### `no operations to post: every operation is suppressed`

**Esanahia.** Badaude eragiketak, baina guztiak desaktibatuta daude; beraz, programa hutsik geratuko litzateke.

**Konponbidea.** Aktibatu berriro programan egon behar duten eragiketak.

### `<operation>: no toolpath yet - generate it first`

**Esanahia.** Eragiketa ez da inoiz sortu; beraz, ez dago ezer postprozesatzeko.

**Konponbidea.** Hautatu eragiketa eta sakatu **Generate**, gero postprozesatu berriro.

### `<operation>: inputs moved since generation - regenerate before posting`

**Esanahia.** Eragiketaren erremintaren ibilbidea zaharkituta dago. Eredua, lehengaia, erreminta, piezaren zero-puntua (work offset) edo eragiketaren beraren ezarpenak aldatu dira ibilbidea sortu ondoren. Eragiketaren orriak egoera bera erakusten du `Stale` gisa, arrazoiarekin.

**Konponbidea.** Hautatu eragiketa eta sakatu **Generate**. Zaharkitutako eragiketa guztiak aurkitzeko, bilatu `Stale` eragiketen orrietan. Erreminta-liburutegiko fitxategi batetik izen bereko erreminta bat kargatzeak ere zaharkitu egiten ditu hura erabiltzen duten eragiketak: sortu berriro.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Esanahia.** Eragiketa sortzeko erabilitako erreminta ezabatu egin da, jada ez da erreminta bat, edo ezin du mota honetako eragiketaren ebaketa egin (mezuak eragiketak zer behar duen aipatzen du). Berriro sortzeak ez luke lagunduko; beraz, postprozesatzea blokeatu egiten da, eta mezuak izena aipatzen du.

**Konponbidea.** Ireki eragiketa, hautatu erreminta egoki bat haren Geometry fitxan (edo gehitu erreminta berriro), eta sakatu **Generate** berriro.

### `<operation>: tool <n> is not in the library`

**Esanahia.** Eragiketaren erreminta-zenbakia ez dago dokumentuaren erreminta-liburutegian.

**Konponbidea.** Gehitu erreminta, edo hautatu beste bat eragiketarako, eta gero sortu berriro.

### `post blocked - <operation>: <n> warning(s): ...`

**Esanahia.** Eragiketaren beraren egiaztapenek zerbait arriskutsua aurkitu dute haren erremintaren ibilbidean. Markatutako mugimenduak ikuspegi-leihoan nabarmentzen dira. Beheko errenkadek abisu arruntak azaltzen dituzte.

**Konponbidea.** Irakurri abisuak, konpondu bakoitzak aipatzen duen ezarpena edo geometria, eta sortu berriro.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Esanahia.** Programa osoa simulatzean, piezari materiala kendu zaiola ikusi da sareko hainbat gelaxkatan; sakonera txarrena eta non dagoen adierazten da.

**Kausak.** Akaberarako uzten den material (stock-to-leave) txikiegia edo negatiboa; izkina baterako erreminta handiegia; lehengaia edo eredua elkarrekiko gaizki kokatuta; aurreko eragiketa baten erremintaren ibilbidea, akabera-gainazalean ebaketa egiten duena.

**Konponbidea.**
1. Exekutatu **Simulate** eta **Deviate** non gertatzen den ikusteko.
2. Konpondu han ebaketa egiten duen eragiketa (egiaztatu haren akaberarako uzten den materiala, erreminta eta sakonerak) eta sortu berriro.
3. Postprozesatu berriro.

### `stock sim did not judge this program: ...`

**Esanahia.** Lehengaiaren simulazioak ezin izan du programa egiaztatu; beraz, CamCraft-ek ezin du esan segurua denik. Beste egiaztapen batek ere eragiketak estaltzen ez dituenean, postprozesatzea ukatu egiten da, epaitu gabe onartu beharrean.

**Konponbidea.** Irakurri bi puntuen ondorengo arrazoia. Ohiko arrazoiak lehengaia falta izatea (ikusi beheko `no stock yet` sarrera) edo emaitza eguneraturik gabeko eragiketa bat dira: ezarri lehengaia, sortu berriro aipatutako eragiketak eta postprozesatu berriro.

### `<operation> carries no generator-time verify verdict`

**Esanahia.** Eragiketaren erremintaren ibilbidea sortzean egiten den segurtasun-egiaztapenik gabe sortu da; beraz, ezerk ez du epaitu.

**Konponbidea.** Birsortu eragiketa.

## Eragiketak zaharkituta geratzen dira eguneratze baten ondoren

Konpilazio berri batek ibilbide-sortzaile baten akats bat konpon dezake. Konponketa horrek ibilbidea aldatzen duenean, proiektu batek konponketaren aurretik gorde duen cache-ko ibilbide bakoitza behin zaharkitutzat agertzen da. Sortu berriro eragiketa horiek postprozesatu aurretik. Hala, mugimendu oker zahar bat ezin da inoiz oharkabean postprozesatu.

## Egiaztatu komandoaren abisuak (talkak)

Abisu hauek eragiketaren orrian eta bistaratze-leihoan agertzen dira, eta postprozesatzea blokeatzen dute.

### `shank/holder at move <n> collides with the uncut stock` (edo `... the part or an island`)

**Esanahia.** Erremintaren kirtena edo erreminta-etxea materialean sartzen da mugimendu horretan: erreminta laburregia da sakonera horretarako, edo erreminta-etxea zabalegia da lekurako.

**Konponbidea.** Erabili erreminta luzeagoa edo hegalkin handiagoa (**Tools**, erremintaren erreminta-etxea eta luzera), erreminta-etxe meheagoa edo iraganaldi-sakonera txikiagoa, eta birsortu.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Esanahia.** Erreminta-etxea piezatik edo mekanizatu gabe geratzen den materialetik bere lasaiera baino hurbilago iristen da.

**Konponbidea.** Goikoaren bera: hegalkin handiagoa edo erreminta-etxe txikiagoa.

Kanpoko programa baten (CamCraft-ek sortu ez duen programa baten) NC simulazioak ere erreminta instalatuta dagoen bezala irakurtzen du: bere hegalkina, marraztutako lepoa eta erreminta-etxearen gorputza, piezaren aurka ebaluatuta, eta ez zilindro soil bat. Beraz, programa horietan pieza jotzen duen erreminta-etxearen eraztuna simulazioaren gorputz-aurkikuntza gisa jakinarazten da, eta ez da isilean ontzat ematen.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Esanahia.** Mugimendu azkar bat lehengaian zehar joango litzateke, haren gainetik joan beharrean. Mugimendua lasaiera-planoaren azpitik dago, edo lasaiera-planoan dago eta planoa bera lehengaiaren barruan dago. Bigarren kasuan, eragiketak `Clearance in stock: ...` oharra ere badu, altuerekin.

**Konponbidea.** Igo lasaiera-altuera eragiketaren Heights fitxan lehengaiaren goialderaino edo gorago, eta birsortu. Aurreko eragiketa batean lehengaiari aurpegiketa eginda ere, ez da konpontzen lehengaiaren barruan dagoen lasaiera-plano bat: eragiketaren lehen mugimenduak lehengaia libratu behar du oraindik ere, hasieran zegoen bezala (ikusi beheko lehen mugimendu azkarrari buruzko sarrera).

Postprozesatutako edo kanpoko programa baten NC simulazioak programaren ordenan egiten ditu lehengaiaren ebaketak, eta mugimendu azkar bakoitza aurreko mugimenduek uzten duten lehengaiaren aurka ebaluatzen du; beraz, oraindik ebaki gabeko lehengaian sartzen den mugimendu azkarra ere han aurkitzen da. Egiaztapenak bere aurrekontuaren barruan iritsi ezin izan duen mugimendu azkar batek "rapid move <n> was not judged (station budget spent)" dio (mugimendu azkarra ez da ebaluatu; estazio-aurrekontua agortuta). Hori ez da ontzat ematea.

### `tool meets the part on rapid move <n>`

**Esanahia.** Erremintak, haren kirtenak edo erreminta-etxeak amaitutako pieza ukitzen du mugimendu azkar batean. Mugimendua igoera edo jaitsiera bat izan daiteke, ez bakarrik zeharkako desplazamendu bat. Hau ez da goiko lehengaiaren mezua: lasaiera-planoa zuzena izan daiteke. Diagnostikoek piezaren aurkako mugimendu azkarrak beren taldean erakusten dituzte, lehengaiaren aurkakoetatik bereizita, bakoitza bere mugimendu-zenbakiarekin. MCP `verify` komandoak `rapid_in_part` mota jakinarazten du. Aurkikuntzak postprozesatzea blokeatzen du.

**Konponbidea.** Hautatu izendatutako mugimendua bistaratze-leihoan. Aldendu sarrera-mugimendua edo lotze-mugimendua (link) piezatik, igo atzeratze- edo lasaiera-altuera, edo erabili erreminta-muntaketa laburragoa edo meheagoa. Ondoren, birsortu.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Esanahia.** Erreminta aldatu ondoren, makinak ez daki erreminta mahaiaren gainean non dagoen. Lehenik lasaiera-altueraraino igo edo jaisten da, eta gero altuera horretan mugitzen da eragiketaren hasierara. Mugimendu hori lehengaiaren edozein zatiren edo edozein lotura-tresneriaren gainetik pasa daiteke. (Haas postprozesadorea, aldiz, makinaren altuera segururaino igotzen da makinaren fitxategiak halakorik adierazten duenean, eta eragiketaren hasieran jaisten da. Egiaztapena bera da.) Hemen `Z<h>` lasaiera-altuera lehengaiaren edo lotura-tresneria baten goialdea (`Z<t>`) baino baxuagoa da; beraz, mugimenduak hura jo lezake. Egiaztapenak lehengai osoa, hasieran zegoen bezala, eta muntaketa-konfigurazioko (setup) lotura-tresneria guztiak irakurtzen ditu, edonon daudela ere, erreminta nondik datorren ez baita ezagutzen. Inklinatutako (3+2) eragiketa batean, altuerak erreminta inklinatuaren norabidean neurtzen dira, plano inklinatuaren jatorritik.

**Konponbidea.** Igo lasaiera-altuera eragiketaren Heights fitxan `Z<t>` baino gorago, eta birsortu. Hau aurreko eragiketa batek dagoeneko ebaketa egin duen hutsune bateko eragiketari ere aplikatzen zaio: haren lasaiera-altuerak lehengaiaren goialdea, hasieran zegoen bezala, eta lotura-tresneria bakoitzaren goialdea libratu behar ditu oraindik ere.

Postprozesatzeak eta **Verify** botoiak egiaztapen hau berriro irakurtzen dute lotura-tresneriaren eta lehengaiaren uneko egoeraren aurka, birsortu gabe. Generate egin ondoren gehitzen edo igotzen duzun lotura-tresneria postprozesatzean detektatzen da, eta lehen mugimendutik aldentzen duzun lotura-tresneriak ez du gehiago geldiarazten. Irakurketa berri hori amaitu ezin denean, edo makinaren mahaia ebaluatu ezin duenean, azken Generate-aren emaitzek indarrean jarraitzen dute, eta postprozesatzearen lerroak hala adierazten du. Eragiketaren orriak azken Generate-aren emaitza erakusten du, eragiketa berriro sortu arte.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Esanahia.** Goiko sarreraren egiaztapen bera, inklinatutako (3+2) eragiketa batean. Altuerak erreminta inklinatuaren norabidean neurtzen dira. `<h>` eragiketak ezartzen duen lasaiera-altuera da, eta `<t>` lehengaiaren edo lotura-tresneria baten izkinarik altuena, modu berean neurtuta. Izkinarik altuena inklinazioak altxatzen duen aldean dago; beraz, lehengaiak zutik dagoenean duen goialdea baino gorago egon daiteke.

**Konponbidea.** Igo lasaiera-altuera eragiketaren Heights fitxan gutxienez `<d>` mm, eta birsortu.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Esanahia.** Erremintak, erreminta-etxeak edo mugimendu azkar batek muntaketa-konfigurazioko (setup) tornuzil bat, brida bat edo beste lotura-tresneria bat jotzen du. Egiaztapenak erreminta instalatuta dagoen bezala erabiltzen du: hegalkina, marraztutako lepoa eta erreminta-etxearen gorputza. Postprozesatutako programa baten NC simulazioak instalatutako forma bera ebaluatzen du lotura-tresneriaren aurka.

**Konponbidea.** Mugitu edo aldatu tamainaz lotura-tresneria muntaketa-konfigurazioaren Fixtures orrian, edo aldatu eragiketa hura saihets dezan (erreminta luzeagoa, beste hurbilketa bat), eta birsortu.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Esanahia.** Muntaketa-konfigurazioak piezaren lotura-sistema du, eta lotura-tresneriaren egiaztapena ardatz nagusiaren karkasarik gabe egin da, makinaren fitxategiak ez duelako haren tamainarik adierazten (edo ez dago makinarik muntatuta: orduan lerroak "no machine is mounted" dio (ez dago makinarik muntatuta)). Erreminta, kirtena eta erreminta-etxea egiaztatu dira. CamCraft-ek ez du inoiz karkasaren tamainarik suposatzen. Egiaztapen-txostenak eta NC simulazioak lerro hau ematen dute biek. "not judged" (ebaluatu gabe) lerro bat da, ez ontzat ematea.

**Konponbidea.** Adierazi ardatz nagusiaren gorputzaren diametroa eta luzera makinaren buruan (`body_diameter` eta `body_length` `.mch` fitxategian), edo muntatu horiek adierazten dituen makina bat, eta egiaztatu berriro. Ordura arte, egiaztatu makinan ardatz nagusiaren karkasaren eta piezaren lotura-sistemaren arteko lasaiera.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Esanahia.** Muntaketa-konfigurazioak piezaren lotura-sistema du, eta makinaren fitxategiak ardatz nagusiaren muturra baino ez du adierazten (`body_nose_only: true`). Lotura-tresneriaren egiaztapenak erreminta, kirtena, erreminta-etxea eta muturra ebaluatu ditu, baina ez muturraren gaineko ardatz nagusiaren buru zabalagoa. Tormach PCNC 770 eta PCNC 1100 fitxategiek lerro hau ematen dute: Tormach-ek muturraren tamaina argitaratzen du, baina ez buruaren forma osoa. "not judged" (ebaluatu gabe) lerro bat da, ez ontzat ematea.

**Konponbidea.** Egiaztatu makinan ardatz nagusiaren buruaren eta lotura-sistema altuen arteko lasaiera. Zure buruaren forma ezagutzen baduzu, adierazi hura barne hartzen duen gorputz bat makinaren fitxategiaren zure kopian, eta kendu `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Esanahia.** Envelope egiaztatzaileak punta lauko fresa dantzarien edo ertz biribilduko (bull-nose) fresen ebaketa-mugimendu zuzenak, erreminta inklinatu gabe egindakoak, egiaztatu ditu modeloaren solidoaren aurka, piezan nahi gabeko ebaketarik dagoen ikusteko (arkuak edo erreminta inklinatuko mugimenduak nahi gabeko ebaketatzat jotzen dira, segurtasunagatik), baina ez du fresa horientzat geratzen den lehengaia neurtu. 3D Finish Waterline baterako neurtzen du, adierazitako Stepdown balioan; hala ere, abisu hau han ikusiko duzu modeloak egiaztapenak lagintzen dituenak baino aurpegi gehiago dituenean, edo mailen barruan beherantz begiratzen duen aurpegiren bat duenean. MCP `verify` komandoak `rest_unjudged` mota gisa jakinarazten du.

**Konponbidea.** Neurtu gabeko geratzen den lehengaia inoiz ez denez zerotzat hartzen, abisu honek postprozesatzea geldiarazten du. Erabili punta esferikoko (ball-nose) fresa bat Envelope akabera-eragiketetarako, edo egiaztatu eragiketaren modua eta erreminta mota postprozesatu aurretik.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Esanahia.** Punta lauko fresa dantzari batekin edo ertz biribilduko (bull-nose) fresa batekin egindako 3D Finish Waterline batek fresa iritsi ezin den lehengaia uzten du: modeloa han ukitzeko kokatuz gero, aldameneko aurpegi batean ebaketa egingo luke. Ohiko arrazoia erreminta baino erradio txikiagoa duen barruko izkina bat da. Zenbakia geratzen den lehengairik handiena da, eragiketa honen ebaketetatik neurtuta. MCP `verify` komandoak `rest_unformed` mota gisa jakinarazten du.

**Konponbidea.** Abisuak postprozesatzea geldiarazten du, baita geroagoko eragiketa batek izkina hori mekanizatuko balu ere. Erabili izkinarena baino erradio handiagoa ez duen erreminta bat.

## Makinaren mugak

### `machine <name>: <n> limit problem(s): ...`

**Esanahia.** Programak muntatutako makinak egin dezakeela adierazten duena baino gehiago eskatzen du. Arazo bakoitza izendatzen da. Bi hauek maiz ikusiko dituzu:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (edo `below`): ardatz nagusiaren biraketa-abiadura makinaren tartetik kanpo dago.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: mugimendu bat ardatz baten muturretik haratago doa.

**Arrazoiak.** Programa benetan makinaren tartetik kanpo dago, edo makinaren fitxategiko zenbakia okerra da.

**Konponbidea.**
1. rpm-rako, aldatu eragiketaren biraketa-abiadura (edo erremintarena).
2. Ibiltarterako, mugitu piezaren zero-puntua (work offset) edo pieza, mugimendua ibiltartearen barruan gera dadin, edo aukeratu beste makina bat.
3. Makinaren fitxategiko zenbakia okerra bada, zuzendu makina-editorean, makinaren eskuliburuarekin alderatuta.

## Lehengaia, muntaketa-konfigurazioak eta lotze-tresneriak

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Esanahia.** Eragiketak lehengaia behar du kalkuluak egiteko, eta muntaketa-konfigurazioak ez du lehengairik.

**Konponbidea.** Joan Setup > Stock atalera eta definitu lehengaia (ikus [Muntaketa-konfigurazioak](@/guide/set-up/setups.md)), eta ondoren sortu berriro. Tornuzilaren elkarrizketa-koadroak gauza bera dio beste hitz batzuekin: tornuzilak lehengaia estutzen du, ez inportatutako modeloa.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Esanahia.** Tornuzila eta lehengaia gainjarrita daude, eta, beraz, tornuzila ezin da kokatu.

**Konponbidea.** Aldendu tornuzila lehengaitik (edo zuzendu lehengaiaren tamaina edo posizioa Stock orrian) eta kokatu berriro.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Esanahia.** Lehengaia iturri duen eta gordetzen den piezaren materialaren inguruan lan egiten duen 2D Pocket, 2D Adaptive edo 2D Offset batek ezin du fresa lehengai-zerrendako inon kokatu, eremuaren ezarpenak eta akaberarako uzten den materiala aplikatu ondoren. Lehengaiaren eta piezaren arteko zerrenda errektangeluarra denean, mezuak `(minimum side width <w>)` dakar; zerrenda kurbatuek, ahurrek edo hainbat irla dituztenek ez dute zabalera hori ematen. Luzera guztiak dokumentuaren unitateetan daude.

**Konponbidea.** Erabili erreminta txikiago bat, handitu lehengaiaren marjina Setup > Stock atalean, murriztu akaberarako uzten den materiala, edo, horren ordez, egin piezaren kanpoaldeko ebaketa **2D Contour** batekin.

## Tresnak

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Esanahia.** Torno-erreminta batek ez du plakitaren orientaziorik, eta, beraz, CamCraft-ek ezin du jakin zein izkina ukitzen den erreminta neurtzeko.

**Konponbidea.** Ireki erreminta erreminten editorean eta ezarri haren torno-orientazioa plakitari dagokion 1 eta 9 arteko zenbakian.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Esanahia.** Marraztu, inportatu edo liburutegitik hautatu duzun erreminta-etxea ez da onartu. Arrazoia jarraian dator. Liburutegiko erreminta-etxe baten kasuan, `a Ø<d> mm shank does not fit - the holder takes <sizes>` edo `there is no holder '<name>' in the holder library` izan daiteke; erremintaren gorputz baten kasuan, `the tool body reaches into the flutes`.

**Konponbidea.** Aukeratu erremintaren kirtena hartzen duen erreminta-etxe bat, edo zuzendu profila kirtenaren amaieran has dadin, eta aplikatu berriro. Erremintak bere erreminta-etxearen zilindroa mantentzen du profil bat onartu arte.

## Programa ez da idazten

### `cannot write <path>: <reason>`

**Esanahia.** NC programa ezin izan da aukeratu duzun tokian gorde. Ez da ezer postprozesatu.

**Arrazoiak.** Karpeta ez dago edo irakurtzeko soilik da, fitxategia beste programa batean irekita dago, edo diskoa beteta dago.

**Konponbidea.** Itxi fitxategia beste lekuan, aukeratu idazteko baimena duzun karpeta bat, eta postprozesatu berriro.

### `<operation>: no post resolved for its setup`

**Esanahia.** Eragiketaren muntaketa-konfigurazioak ez du postprozesadorerik.

**Konponbidea.** Ireki muntaketa-konfigurazioaren Post orria eta aukeratu integratutako postprozesadore bat, edo kargatu `.cps` postprozesadore-script bat **Load post (.cps)** bidez.

## Modelo bat inportatzea

### `file is empty`

**Esanahia.** Aukeratu duzun fitxategiak ez du edukirik.

**Konponbidea.** Esportatu berriro modeloa zure CAD programatik eta inportatu fitxategi berria.

### `corrupt STL: <reason>` (baita `corrupt OBJ: ...`, `corrupt STEP: ...` ere)

**Esanahia.** Fitxategia ezin izan da irakurri bere luzapenak adierazten duen formatuan. Bi puntuen ondorengo arrazoiak dio non gertatu den errorea. Ez da ezer inportatu.

**Arrazoiak.** Huts egin duen kopia edo deskarga batek moztutako fitxategia; beste luzapen batera berrizendatutako fitxategia; modeloa ez den beste zerbait idatzi duen esportazioa.

**Konponbidea.** Esportatu berriro CAD programatik, eta egiaztatu fitxategia bertan irekitzen dela.

### `STEP model not meshed: <reason>`

**Esanahia.** STEP fitxategia irakurri da, baina CamCraft-ek ezin izan du gorputz baten sarea inportazio-perdoiaren barruan sortu. Arrazoiak gorputza eta sarea zerk gelditu duen adierazten du. Ez da ezer inportatu: bere perdoitik kanpo dagoen sare bat ez da inoiz erabiltzen erremintaren ibilbiderako.

**Arrazoiak.** Gehienetan sare-sortzailearen muga bat da, ez fitxategiaren akats bat. Adibidez, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` mezuak dio sare-sortzaileak 0 aurpegia fintzeari utzi diola haren triangeluak oraindik gainazaletik 0.27 mm-ra zeudenean, eta inportazioak 0.005 mm behar dituela. Beste arrazoi batzuek perdoirako handiegia den gorputz bat edo ixten ez den sare bat adierazten dute.

**Konponbidea.** `capped` gisa markatutako aurpegi edo ertz baten kasuan, esportatu berriro gainazal edo kurba hori forma sinpleago batean (adibidez, 3 graduko B-spline gisa), edo inportatu piezaren STL bat. Beste arrazoietan, esportatu berriro modeloa, edo inportatu STL bat.

### STEP kurbaren zatiketa baztertua

**Esanahia.** Ertz bat edo ekorketa-kurba bat etena da, puntu ez-finituak sortzen ditu, edo ebaluazio-aurrekontu mugatua gainditzen du. Mezuak ertza eta oskola izendatzen ditu, edo ekorketa bidezko aurpegia. CamCraft-ek inportazio hori gelditu egiten du, denbora mugagabea eman beharrean kurba zatitzen.

**Konponbidea.** Konpondu edo esportatu berriro jatorrizko geometria. Elkartutako B-spline korapilo bat baliozkoa izan daiteke; benetako jauzi bat ezin da seguru bihurtu perdoi zakar batekin.

Aurpegi bera behin baino gehiagotan zerrendatzen duen oskola baztertu egiten da oskola irakurtzean, edozein aurpegiren sarea sortu aurretik. Mezuak aurpegia izendatzen du, adibidez "face #53 is used twice" (aurpegia birritan erabilita). Zuzendu jatorrizko modeloa; ez handitu perdoi bat hori saihesteko.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Esanahia.** Ohar bat da, ez ukapen bat. Gainazal-modelo batek (xafla bat, ez solido itxi bat) bi aurpegi ditu, zeinen ertz irekiak elkarren ondoan doazen baina lotu gabe dauden: pitzadura bat xaflaren barruan. Oharrak aurpegi-bikote bakoitza behin izendatzen du (lehen zortziak, eta gero "and N more" (eta beste N)), bai eta tarterik zabalena ere. Xafla lehen bezala inportatzen da. Oso xafla handi batek, horren ordez, "the free edges of the sheet were not checked for gaps between its faces" (xaflaren ertz askeetan ez da egiaztatu aurpegien arteko tarterik dagoen) jasotzen du.

**Konponbidea.** Pitzadurak erremintaren ibilbidean eragina badu, josi aurpegi horiek CAD programan eta inportatu fitxategia berriro.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Esanahia.** Solido baten sarea ezin izan da itxita sortu, eta CamCraft-ek ezin izan ditu irekita geratzen diren aurpegiak izendatu. Inportazioa baztertu egiten du, inongo mezuk adierazten ez duen zulo bat duen modelo bat eman beharrean.

**Konponbidea.** Konpondu edo esportatu berriro solidoa CAD programan.

### STEP inportazioa baztertua, erpin bat bere ertzetatik kanpo dagoelako

**Esanahia.** Konponketa automatikoaren ondoren, solidoak oraindik inportazio-muga baino handiagoa den tarte bat du muturretan. Muga 0.001 mm da fitxategiak perdoirik adierazten ez duenean; perdoi bat adierazten duen fitxategiari perdoi hori ematen zaio, 0.001 eta 0.01 mm artean. Ukapen-mezuak erabilitako muga adierazten du, eta tartea eta tarterik okerrena duen erpinaren koordenatuak milimetrotan ematen ditu, adibidez `vertex (40.000000, 40.000000, 60.500000) mm`, CAD programan aurki dezazun.

**Konponbidea.** Konpondu edo esportatu berriro modeloa erpin horretan.

Fitxategi batzuk lehen baino arazo gutxiagorekin irakurtzen dira. Solido bat jada ez da baztertzen nukleo geometrikoak aurpegi batean sortutako kurba bat biribiltze-errore baten aldera ertzera iritsi gabe amaitzen duenean (Fusion-en elipse-ertz bat izkinako erradio batean). Ertz kurbatuak beren gainazaletatik kanpo dituen eta perdoi bat adierazten duen fitxategi baten sarea beste behin sor daiteke eskatutakoa baino perdoi zakarrago batekin, ertzen arteko tarteek uzten duten neurrian. Modelo horrek fideltasun murriztua du, eta egiaztapenek hala tratatzen dute; hala ere sarea sortu ezin zaion fitxategia baztertu egiten da, eta mezuak eskatutako perdoia adierazten du. STEP irakurketa bat bertan behera uzteak orain ertz asko dituen aurpegi baten kurben sorreraren barruan ere gelditzen du.

### '<model>' modeloa: `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Esanahia.** Modeloa ikuskatzeko kargatu da, baina STEP oskol itxi batek paretak falta ditu sarea sortu ondoren. Modelo-orriak eta inportazio-egoerak zuloa izendatzen dute. Modeloaren gaineko eragiketa guztiak baztertzen dira postprozesatzean, ezin baita fidatu haren aurka egindako, erremintak piezan nahi gabe egindako ebaketen egiaztapenetan.

**Konponbidea.** Esportatu berriro modeloa edo inportatu akatsik gabeko STL bat. Faceta-aurrekontu handiagoak gainazal zakarrak konpontzen ditu, ez falta diren pareta hauek. Erremintaren gorputzen eta lotze-tresnerien inportazioek oraindik ere baztertzen dituzte halako oskolak, osatu gabe kargatu beharrean.

### `unsupported file type: <ext>`

**Esanahia.** CamCraft-ek STEP, STL eta OBJ fitxategiak irakurtzen ditu; luzapen hau ez da horietako bat.

**Konponbidea.** Esportatu modeloa STEP (onena, gainazal zehatzak mantentzen baititu), STL edo OBJ formatuan.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Esanahia.** IGES fitxategiak (`.iges`, `.igs`) eta CAD fitxategi natiboak (adibidez `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) berariaz baztertzen dira, mezuan izendatuta: CamCraft-ek ez du haientzako irakurgailurik. Mahaigaineko aplikazioak **cadmpeg program** errenkada bat du **Settings > Tools and import** atalean, fitxategi natiboak STEP bihurtzen dituen bihurgailu baterako, baina oraindik ez da formatu natiborik bihurtzen haren bidez. Nabigatzailearen bertsioan, fitxategi horiek inportazioa hasi aurretik baztertzen dira.

**Konponbidea.** Esportatu berriro modeloa zure CAD programatik STEP formatuan.

### `model exceeds the import limit`

**Esanahia.** Modeloak inportazio batek izan dezakeena baino faceta gehiago ditu.

**Konponbidea.** Esportatu sare zakarrago bat, edo STEP fitxategi bat (inportatzean aurrekontu baten arabera teselatzen da).

### `imported mesh contains non-finite coordinates`

**Esanahia.** Fitxategiak zenbaki ez den koordenatu bat du, eta, beraz, ezin da modeloaz fidatu.

**Konponbidea.** Konpondu edo esportatu berriro modeloa CAD programan.

### `the STEP file states no length unit`

**Esanahia.** STEP fitxategiak ez du luzera-unitaterik bere unitate-testuinguruetan. CamCraft-ek ez du modeloa asmatutako unitate batean irakurtzen, asmatze oker batek pieza 25.4 aldiz handiegia edo txikiegia egiten baitu.

**Konponbidea.** Mahaigaineko aplikazioan, aukeratu unitatea inportazioak erakusten duen **Length unit** galderan. Script batek edo MCP bezero batek fitxategia berriro inportatzen du `units` parametroan `"mm"` edo `"in"` ezarrita. Erreminta-etxe edo lotze-tresneria baten kasuan, esportatu fitxategia berriro, unitatea adierazita. CamCraft-ek ez du erantzuna gordetzen: fitxategiaren hurrengo inportazioak berriro galdetzen du, baita estekatutako fitxategi bat aldatu ondoren egiten den inportazioak ere.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Esanahia.** STEP fitxategi batek luzera-unitate bat baino gehiago deklaratzen du, eta ez datoz bat. CamCraft-ek baztertu egiten du, zure piezaren eskala asmatu beharrean.

**Konponbidea.** Esportatu berriro STEP fitxategia luzera-unitate bakar batekin. Hazbetetan dagoen fitxategi bat 25.4 aldiz txikiegi edo handiegi iristen bada, unitatea adierazi gabe esportatu da: egiaztatu tamaina ereduaren orrian eta esportatu berriro milimetrotan.

### Mekanizazio-sare bat errefusatu edo berriro saiatzen da

Mekanizazio-sarea erremintak piezan nahi gabe egindako ebaketen egiaztapenek irakurtzen duten gainazala da. Ereduarekiko neurtutako desbideratzeak eskatutako tolerantzia gainditzen badu, CamCraft-ek behin saiatzen du berriro korda erdiarekin, onarpen-egiaztapen guztiak mantenduz, eta korda finagoa sarearen txostenean erregistratzen du. Spline-aurpegietako eta erreboluzio-aurpegietako desbideratzea proiekzio ortogonalaren bidez neurtzen da, eta mugak lagin-puntuen arteko gainazala hartzen du, ez lagin-puntuak bakarrik. Mugak oraindik tolerantzia gainditzen duen sarea errefusatu egiten da, eta mezuak sare hori izenez aipatzen du. Esportatu berriro aurpegi sinpleagoak dituen eredu bat, edo onartu tolerantzia zabalago bat, piezak hala onartzen badu soilik.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Esanahia.** STEP eredua ohiko muga baino lodiago teselatu da faceta-aurrekontuaren barruan geratzeko, eta ereduaren orriak hala dio.

**Konponbidea.** Egiaztapen zorrotzagoak behar badituzu, igo **STEP facet budget** ereduaren orrian eta inportatu berriro. Aurpegi batek fintze-ebaluazioen muga jo badu, edo aurpegi kurbatu bat ezin izan bada neurtu, aurrekontu handiago batek ez du laguntzen: esportatu eredua berriro, edo inportatu STL bat.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Esanahia.** Eragiketaren segurtasun-egiaztapenek inportatutakoa baino eredu finagoa behar dute, eta, beraz, postprozesatzea blokeatu egiten da, epaitu gabe onartu beharrean. Lotutako forma bat honela amaitzen da: `imported too coarsely to verify; re-import with a larger STEP facet budget`. Beste bi formak beren arrazoia aipatzen dute: `imported too coarsely to verify because a face hit the refinement evaluation cap` eta `imported too coarsely to verify because a curved face could not be measured`. Arrazoia ereduarekin batera gordetzen da edizioetan, desegitean eta proiektu-fitxategian.

**Konponbidea.** Egin mezuak dioena. Forma orokorrean, inportatu eredua berriro **STEP facet budget** handiago batekin, eta ondoren sortu berriro. Ebaluazio-mugaren kasuan edo neurtu gabeko aurpegi kurbatu baten kasuan, aurrekontu handiago batek ez du laguntzen: esportatu eredua berriro zure CAD programatik, edo inportatu STL bat, eta ondoren sortu berriro.

## Torneaketa

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Esanahia.** Torneaketa-eragiketa bati torneaketako plakatxoa ez den erreminta bat eman zaio. Hitz berberekin hasten dira mezuak Profile Rough (profil-arbastaketa), Profile Finish (profil-akabera), Chamfering (alakaketa), Taper Turning (torneaketa konikoa, konikotasuna) eta Multi-Pass Turning (pasada anitzeko torneaketa) eragiketetan.

**Konponbidea.** Aukeratu torneaketako plakatxo bat eragiketaren Geometry fitxan.

### `the part's axis of revolution is not the lathe spindle: ...`

**Esanahia.** Pieza okertuta dago, edo ardatz nagusiaren erdiko lerrotik kanpo dago; beraz, postprozesatu den bezala torneatuz gero, konikotasun bat edo pieza eszentriko bat ebakiko luke. Mezuak okerdura eta desplazamendua ematen ditu.

**Konponbidea.** Lerrokatu piezaren ardatza munduko Z ardatzarekin eta eraman makinan gordetako piezaren zero-puntua ardatz nagusira, mezuak dioen bezala; ondoren, sortu berriro.

### `a Plasma Profile operation cannot be posted through a lathe post` (baita haztagailua ere, Probe)

**Esanahia.** Torno-postprozesadore batek pieza erremintaren abiaduran biratzen du; torneatzen ez den eragiketa bat gaizki idatziko litzateke. `a <kind> operation would be posted on the work spindle` hasiera duen mezua errefusatze bera da, fresaketa-eragiketa batentzat.

**Konponbidea.** Postprozesatu bere makinaren postprozesadorearekin, egin ebaketa C ardatzeko motordun erremintekin, makinak halakorik badu, edo ezabatu eragiketa aldi baterako (suppress).

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Esanahia.** Eragiketaren erreminta ez da plasma-zuzi bat.

**Konponbidea.** Aukeratu plasma-zuzi motako erreminta bat; haren diametroa ebakiaren zabalera da.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Esanahia.** Plasma-eragiketa batek ez du erremintaren ibilbiderik; beraz, ebaketa-ordenaren eta ebakiaren zabaleraren egiaztapenek ez zuten zer epaitu.

**Konponbidea.** Hautatu eragiketa, egin klik **Generate** botoian, eta ondoren postprozesatu berriro.

### `the 3D stock sim does not run for plasma`

**Esanahia.** Ez da akats bat: txostenak dio plasma-zuzia plasmaren legeek epaitzen dutela (ebaketa-ordena, ebakiaren zabalera zeharkatzea eta antzekoak), eta ez 3D lehengai-simulazioak.

**Konponbidea.** Ez dago ezer egin beharrik; plasmaren legeek programa errefusatzen badute, postprozesadoreak arazoa izendatzen du.

## Eman arazo baten berri edo eskatu eginbide bat

Ireki **Report an issue** egoera-barran, **Debug info** botoiaren ondoan. Idatzi izenburu labur bat, eta ondoren aukeratu **Report a bug** edo **Request a feature**. CamCraft-ek aurrez betetako GitHub-eko gai (issue) bat irekitzen du zure nabigatzailean. Izenburua, diagnostiko-informazioa eta akats- edo hobekuntza-etiketa beteta daude. Gehitu zer gertatu den eta hura errepikatzeko urratsak, eta ondoren bidali gaia GitHub-en. Nabigatzailea irekitzeak ez du gaia zure ordez bidaltzen.

Botoi berak aplikazioaren leiho osoaren pantaila-argazki bat eskatzen du eta arbelera kopiatzen du. Itsatsi irudia GitHub-eko gaiaren deskribapenean. Egoera-lerroak kopia berresten du, edo pantaila-argazkirik iritsi ez dela jakinarazten du. Begiratu lehenik irekita dauden gaiak, bikoiztuta ez sortzeko. CamCraft-ek ezin badu leihoaren irudia berriro irakurri, egoera-lerroak hala dio eta ez da kopiatzen ari den egoeran geratzen. Testu-txosten osoa gorde egiten da.

## AI Chat-en konexio-ezarpenak

Ireki **AI Chat** hemendik: **View > Panels**. Aukeratu **Provider** bat eta **Model** bat. Mahaigaineko bertsioek Anthropic, OpenAI (ChatGPT ereduak), Gemini eta Ollama onartzen dituzte. Paneleko aurrezarpen lokal guztiek Ollama erabiltzen dute. Panelak ez du amaiera-puntuaren (endpoint) eremurik. Beste exekuzio-ingurune batzuetarako eta kanpoko agenteetarako, ikusi [AAren gida](../../automate/ai/). Hodeiko gakoak lehenik `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` edo `GEMINI_API_KEY` aldagaietatik hartzen dira, eta ondoren sistema eragilearen gako-biltegitik. Erabili paneleko **Set API key...** gako bat sistema eragilearen gako-biltegian gordetzeko; gakoak ez dira proiektuan ez hobespenetan gordetzen.

**Offline only** aukera (**Settings > AI** atalean) gogoratu egiten da exekuzio batetik bestera, eta ordenagailu honetako loopback amaiera-puntuak bakarrik onartzen ditu. Desaktibatu hodeiko hornitzaile bat erabiltzeko. Lokala ez den HTTP arrunteko amaiera-puntu bat errefusatu egiten da. Hau konexioari buruzko ohar labur bat da; ikusi [AAren gida](../../automate/ai/) konfigurazio-urrats guztietarako.

## Oraindik jaso gabe

Harizko eta sartze-elektrohigadurako (sinker EDM) errefusatzeak ez daude oraindik orri honetan. Hemen ez dagoen mezu bat aurkitzen baduzu, [eman horren berri](https://github.com/NeoTech/Camcraft/issues) testuarekin eta, ahal baduzu, proiektu-fitxategiarekin.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
