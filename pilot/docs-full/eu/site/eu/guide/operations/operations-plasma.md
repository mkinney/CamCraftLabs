+++
title = "Plasma bidezko ebaketa"
description = "Plasma Profile eragiketa: ebakiaren zabalera, ebaketaren noranzkoa, sarrera- eta irteera-mugimenduak, zulo txikiak, behar dituen plasma-mahaia eta postprozesatzailea, eta gehien aurkituko dituzun errefusak."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri hau [eragiketen](@/guide/operations/_index.md) zintako **Plasma** taldeko **Plasma Profile** eta **Center Punch** eragiketen erreferentzia da. Fitxak beraiek eta klik batek zer hautatzen duen ikusteko, jo orri horretara; errefusa batek oro har zer esan nahi duen jakiteko, ikus [Errefusa bat irakurtzea](@/guide/reference/refusals.md).

Luzerak mm-tan daude (hazbetetan, hazbetetako dokumentu batean), eta aitzinapenak mm/min-tan (in/min).

Urdinak eragiketaren desplazamendua erakusten du; laranja etenak hurbiltzea eta atzeratzea erakusten du; grisak pieza erakusten du. Eskema hauek ez dira sortutako NC ibilbideak, eta ez dute eskalarik.

## Makina, erreminta eta postprozesatzailea

**Plasma-mahai bat.** Plasma Profile eragiketak lotura bat behar du, zeinaren makina plasma-mahai bat den, adibidez barne dagoen **Tormach 1300PL**; fresatzeko makina, tornu edo fresaketa-torneaketa zentro (motordun erremintak) bat errefusatu egiten da ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first") (Plasma Profile eragiketa bat plasma bidezko ebaketa-lana da; muntatu lehenik plasma-mahai bat). Plasma-mahai batek, bere aldetik, ez du beste motarik onartzen ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)") (loturaren makina plasma-mahai bat da, eta plasma-eragiketen ebaketak baino ez ditu egiten).

**Soplete bat.** Erreminta plasma-soplete bat da, eta haren diametroa ebakiaren zabalera da. Beste edozer errefusatu egiten da ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width") (plasma-profil batek plasma-soplete bat muntatzen du; haren diametroa ebakiaren zabalera da); sopleteak ez du rpm-rik adierazten ("a plasma torch turns no spindle - its rpm must be 0 ...").

**Plasma-postprozesatzaile bat.** **Tormach PathPilot Plasma** postprozesatzailea plasma-mahaietarako da, eta haietarako bakarrik. Makinaren egiaztapenak X/Y ibiltartea eta aitzinapena mahaiaren arabera egiaztatzen ditu, eta errefusatu egiten ditu ardatz nagusiaren hitz bat, mugimendu inklinatu edo biratu bat, edo mahaiak daramatzan baino erreminta gehiago. Z sopletearen jasogailua da: kontrolak ezartzen ditu zulatze- eta ebaketa-altuerak; beraz, ebaketa-sakonera eta Z ibiltartea ez dira egiaztatzen, eta pieza gordinaren 3D simulazioa ez da exekutatzen soplete batekin. Horren ordez, aldez aldeko ebaketa plasma-arauen bidez egiaztatzen da postprozesatzeko atean (behean).

## Plasma Profile (plasma-profila)

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Sopletearen ibilbidearen goiko bista, zulatze-puntutik sarrera-mugimenduan eta plakaren kanpo-profilean zehar.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile eragiketak (plasma-profila) hasiera-puntu bat eta irteera-puntu bat hartzen ditu. Zulatzea hasiera-puntura iristen den sarrera-mugimenduan egiten da. Irteera-mugimendua eta sopletearen itzaltzea irteera-puntuan daude. Plasma-arau batek onartu ezin duen hautapena errefusatu egiten da, izena aipatuz.

<a id="stored-torch-recipes"></a>

### Gordetako soplete-errezetak

Plasma-soplete batek ebaketa-datuen errezetak gorde ditzake, materialaren eta plakaren lodiera zehatzaren arabera. Errezeta bakoitzak bere ebaketa-aitzinapena eta ebakiaren zabalera adierazten ditu. Horrez gain, hauek ere izan ditzake: ebaketa-, zulatze- eta transferentzia-altuerak, zulatze-atzerapena, putzu-jauziaren ehunekoa eta geldialdia, amperajea, arku-tentsioa, zulatzeko gaitasuna eta ertzetik hasteko marka. Hutsik utzitako aukerako balioek kontrolagailuaren beraren taula erabiltzea esan nahi dute; ez da ebaketa-taulako baliorik ematen, ez ondorioztatzen.

Errezetak proiektu baten, erreminten datuen zerrenda gorde baten edo MCP erreminta-definizio baten bidez sartzen dira. Erreminta-editoreak gorde egiten ditu, baina oraindik ez du errezeta-editorerik. **Gordetako errezetek oraindik ez dituzte ezartzen eragiketaren parametroak, erremintaren ibilbideak edo postprozesatutako irteera.** Jarraitu eragiketa edo kontrolagailuaren taula esplizituki ezartzen.

Errezeta oker bat errefusatu egiten da, erremintaren izena aipatuz. Lodierak, ebakiaren zabalerak eta aitzinapenak positiboak izan behar dute. Material eta lodiera bereko sarrera bikoiztuak errefusatu egiten dira. Adierazitako zulatzeko gaitasuna baino lodiagoa den plaka batek ertzetik hastea eskatzen du. Materialak bakarrik ez du inoiz lodieraren araberako errezetarik hautatzen, eta ez da lodiera hurbilenik erabiltzen.

### Eragiketaren ezarpenak

**Zertarako:** piezak plaka lauetatik ebakitzeko: aldez aldeko ebaketa bat ingerada bakoitzeko, ebakiaren zabaleraren konpentsazioa hondakinaren aldera, arku-formako sarrerak eta irteerak, zuloak pieza askatzen duen kanpo-ingeradaren aurretik, eta zulo txikietarako ebaketa motelago bat, erdian zulatuta.

**Hautapenak:** ebakitzeko ingerada itxiak eta kate irekiak, Geometry fitxan. Hautapenik gabe, modeloaren aldez aldeko silueta ebakitzen du. Ingerada itxi bat ebakitzean, ebakiaren zabalera hondakinaren aldean geratzen da (ebaketa); kate ireki bat bere erdiko lerroan ebakitzen da, ebakiaren aldea aukeratu gabe eta sarrera- eta irteera-mugimendurik gabe.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Ebakiaren zabalera | Soplete: sopletearen diametroa |
| Geometria | Konpentsazioa | In computer (desplazatutako ibilbidea); edo In control (G41/G42) |
| Geometria | Noranzkoa | Kanpoa CW, zuloak CCW; edo Alderantziz: kanpoa CCW, zuloak CW |
| Altuerak | Lasaiera (soplete itzalita) | 25 pieza gordinaren goiko aldearen gainetik |
| Altuerak | Plakaren goiko aldea / Plakaren beheko aldea | ereduaren goialdea / ereduaren behealdea |
| Altuerak | Zulatze-altuera / Ebaketa-altuera | Kontrolagailua (hutsik) |
| Iraganaldiak | Zulo txikia, honen azpitik | 32 |
| Iraganaldiak | Zulo txikien aitzinapena | 65 % |
| Iraganaldiak | Gainerretzea | 0 |
| Iraganaldiak | Eutsi zubitxoekin | desaktibatuta |
| Lead in / Lead out | Sarreraren luzera / Irteeraren luzera | 5 / 3 |
| Aitzinapenak | Ebaketa-aitzinapena / Zulatze-atzerapena | AutoFS (hutsik: kontrolagailuaren material-taula) |

**Ebakiaren zabalera.** Ibilbidea sopletearen erdigunearena da: sopletea piztuta egiten den mugimendu bakoitza piezatik ebakiaren zabaleraren erdia aldenduta doa, hondakinaren aldean. **In control** aukerak piezaren ingerada G41/G42 kodeekin postprozesatzen du, eta kontrolari uzten dio desplazatzen; gutxienez ebakiaren erradioaren luzera duten sarrera- eta irteera-mugimendu zuzenak behar ditu.

**Noranzkoa.** Lehenespenez, kanpo-ingeradak erlojuaren orratzen noranzkoan eta zuloak erlojuaren orratzen kontrako noranzkoan ebakitzen dira; horrela, arkuaren ertz elkarzuta piezan geratzen da, eta ertz alakatua hondakinean. **Reversed** aukerak biak trukatzen ditu, eta ibilbideak hala adierazten du.

**Sarrerak eta irteerak.** Arkuak hondakinaren aldean. Piezaren ondoan lekurik ez duen sarrera- edo irteera-mugimendua laburtu egiten da, eta ibilbideak izendatu egiten du ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). Lekua mugimendu osoan zehar egiaztatzen da, kordaz korda; beraz, mugimenduaren bi punturen artean dagoen alboko pieza mehe bat ez da inoiz zeharkatzen: mugimendua laburtu egiten da, edo errefusatu, izena aipatuz, luzera bat ere egokitzen ez denean. Egiaztapen bera egiten da ur-zorrotadaren eta laserraren sarrera- eta irteera-mugimenduetan, zulo txikien sarrera-mugimenduan eta zulatze-lerroan.

**Zulo txikiak.** Diametroa **Small hole below** baliotik beherakoa edo plakaren lodiera halako 1.5x baino txikiagoa duen zuloa bere erdigunetik hurbil hasten da sarrera-mugimenduarekin, ez du irteera-mugimendurik (horren ordez, **Overburn** hasiera-puntutik harago doa), eta ebaketa-aitzinapenaren **Small hole feed** balioan ebakitzen da.

**Eusteko zubiak.** **Hold with tabs** aukerak **Tab width** zabalerako ebaki gabeko tarteak uzten ditu, pieza plakan eusten dutenak, pieza okertu eta sopletearen kontra altxa ez dadin. **Automatic tabs** aukerak zubi kopuru jakin bat, edo tarte bakoitzeko zubi bat, uniformeki banatzen du kanpo-ingerada bakoitzaren inguruan, izkina zorrotzetatik aparte. Tarte bat ezarrita, bi zubiren arteko ebaketa bat ere ez da tarte hori baino luzeagoa: zubi bat izkina batetik urrundu behar bada, CamCraft-ek beste zubi bat gehitzen du. Zubi-posizio bat bere X, Y puntutik hurbilen dagoen ingeradari dagokio. Ingeradaren gainidazketa batek bere puntutik hurbilen dagoen ingeradari bere zubi automatikoak ematen dizkio, edo bat ere ez. Zubiak dituen ingerada zatika ebakitzen da: sopletea zubi bakoitzean itzali eta haren ondoren berriro pizten da, sarrera- eta irteera-mugimendu zuzenekin. Zulo txiki batean, edo hasiera- edo irteera-puntu bat duen ingerada batean, jarritako zubia errefusatu egiten da, izena aipatuz. Zati bakoitzak bere ingeradaren sarrera- eta irteera-luzerak hartzen ditu, sarrera/irteeraren gainidazketa barne; zubiaren gainetik pasatuko litzatekeen sarrera/irteera-estilo bat ebaketarekiko elkarzut jartzen da. Ertzetik hastean, zati bakoitza bere aldetik hasten da plakaren ertzetik kanpo, eta plakaren ertzetik ibilbide zuzen batek ere iristen ez den zatia errefusatu egiten da, izena aipatuz.

**Zubi automatiko bat kentzea.** Iraganaldiak (Passes) fitxako zubien (tab) errenkadek **Suppress an automatic tab** erakusten dute ingerada batek zubi automatikoak dituen bitartean. Eman puntu bat: zubiaren zabalera gehi ebaki-zabaleraren (kerf) erradioaren barruan, hutsunearen erdia puntu horretatik hurbilen duen zubi automatikoa ez da jartzen, eta beste zubiek beren lekuan jarraitzen dute. **Remove suppressed tab** botoiak puntua berriro kentzen du. Baztertu egiten dira, eta mezuak izendatu egiten ditu: zubi automatikorik izendatzen ez duen puntu bat, zubi bera izendatzen duten bi puntu, finitua ez den puntu bat eta zubi automatikorik gabeko eragiketa batean egindako kentze bat. MCPko `edit_operation` komandoak `{"tabs": {"suppress": [[x, y]]}}` erabiliz ezartzen du zerrenda, eta zerrenda huts batekin garbitzen du.

**Zubi automatikoak mugitzea.** **Automatic tabs start offset** eremuak (Iraganaldiak (Passes) fitxan, ingerada batek zubi automatikoak dituen bitartean erakusten da) ingerada bakoitzeko lehen zubi automatikoa distantzia horretan mugitzen du bere ebaketan zehar, erlojuaren orratzen aurkako noranzkoan, ingeradaren ertz luzeenaren erditik hasita. Beste zubiak tarte berarekin datoz atzetik, eta kopurua ez da aldatzen. Desplazamendua ingeradan zehar biraka zenbatzen da, eta zubi bakoitza lehen bezala aldentzen da izkina zorrotzetatik eta eskuzko zubietatik. 0 balioak (lehenetsia) zubiak beti egon diren lekuan jartzen ditu. Baztertu egiten dira, eta mezuak izendatu egiten ditu: zenbakia ez den balio bat, balio negatibo bat, 100000 mm-tik gorako balio bat eta zubi automatikorik gabeko desplazamendu bat. MCPko `edit_operation` komandoak `{"tabs": {"start_offset": 10}}` erabiliz ezartzen du.

**Izkinetako begiztak eta gainebaketa.** Ebaketa adierazitako angelu batean edo gehiagoan biratzen duen kanpoko izkina bakoitzak begizta bat izan dezake hondakinean, triangelu gisa edo arku gisa: ebaketak zuzen jarraitzen du izkinatik harago, hondakinean biratzen du eta hurrengo ertzera itzultzen da, zuzia izkinan moteldu eta piezaren gainean gelditu ez dadin. **Gainebaketak** (overcut) ingerada itxi bakoitza bere hasierako puntutik harago ebakitzen jarraitzen du; irteera-mugimendua gainebaketaren amaieratik abiatzen da. Biak MCP bidez ezartzen dira (`corner_loops`, `min_angle`, `size` eta `shape` parametroekin, eta `overcut` mm-tan); Iraganaldiak (Passes) fitxak ez ditu erakusten. Begizta bakoitza pieza eta haren aldamenekoak ebaki-zabaleraren erradioaz handituta probatzen da. Lekurik ez duen begizta laburtu egiten da (lau saiakera guztira, adierazitako tamaina lehenik), eta ibilbidearen oharrek hala diote; saiakera bakar bat ere sartzen ez bada, eragiketa baztertu egiten da, eta mezuak izendatu egiten du. Ibilbidearen oharrak jarritako begizten helmen handiena ematen du: egiaztatu ezazu plakaren ertzarekiko eta bridekiko. Biak baztertu egiten dira **In control** konpentsazioarekin. Zubiak dituen ingerada batek ez du begiztarik ez gainebaketarik hartzen, eta zulo txiki batek ez du begiztarik hartzen (zulo txiki batek **Overburn** mantentzen du). Plasma-ebaketaren irteera-puntu batek gainebaketaren puntuan edo harago egon behar du.

**Ibilbidearen arauak eta ekintza-puntuak.** Iraganaldiak (Passes) fitxako eta Lead in / Lead out fitxako errenkadek aitzinapena ebaketan zehar aldatzen duten arauak erakutsi eta editatzen dituzte. Arau bakoitza etengailu-errenkada bat da; haren errenkadak araua aktibatuta dagoen bitartean bakarrik erakusten dira, eta aitzinapen-faktore bat ebaketa-aitzinapenaren ehuneko gisa erakusten da.

- **Lock THC on small holes** aukerak zuziaren altuera-kontrola blokeatzen du zulo txikietan.
- **Corner rule:** **Corner under angle** balioaren azpiko izkina bat **Corner feed** aitzinapenarekin ebakitzen da, izkina baino **Corner before** lehenagotik izkinatik **Corner after** haraindira, aukerako **Corner THC lock** blokeoarekin. **Corner dwell** aukerak (lehenespenez desaktibatuta) piztutako zuzia gelditu egiten du horrelako izkina bakoitzean **Corner dwell time** denboran, 0.001 eta 60 s artean. Tormach PathPilot plasma-postprozesatzaileak `G4 P<seconds>` idazten du hor; geldialdi bat idatzi ezin duen postprozesatzaile batek baztertu egiten du, eta mezuak izendatu egiten du. Izkinako geldialdia ez da izkinetako begiztekin konbinatzen.
- **Cut end rule:** ebaketa baten azken **Cut end distance** distantzia **Cut end feed** aitzinapenarekin egiten da, aukerako blokeo batekin.
- **Lead-in rule** (Lead in / Lead out fitxa): sarrera-mugimendua **Lead-in feed** balioarekin egiten da, aukerako blokeo batekin.
- **Action points:** **Add action point** botoiak puntu bat (X, Y), luzera bat, aitzinapen-faktore bat, THC blokeo bat eta aukerako seinale-izen bat (A-Z, 0-9, `_`) ematen ditu. Puntuak bere posiziotik hurbilen dagoen ebaketa-zatian eragiten du, bere luzeran. Gehienez 256 puntu gordetzen dira; **Remove action point** botoiak bat ezabatzen du.

Arauek ordenagailuaren ebaki-zabaleraren konpentsazioa behar dute, ez G41/G42. Apply botoiak desegin daitekeen aldaketa bakar gisa aplikatzen ditu.

**Altuerak eta aitzinapenak.** Aldez aldeko ebaketa bakarra plakaren goiko aldean; ez dago sakonerako mailarik. Hutsik utzitako altuerak, aitzinapena eta zulatze-atzerapena kontrolagailuaren esku uzten dira (AutoFS); adierazitako balio batek positiboa izan behar du ("a stated feed must be positive - leave it blank for the controller's").

**Plasmaren legeak.** Ibilbidea sortzean, baztertu egiten da ebaki-zabalera piezaraino iritsiko litzatekeen piztutako edozein mugimendu, bai eta ebaki-zabalera inoiz iritsi ezin den edozein ertz ere. Postprozesatzeko atean, ebaketen ordenak eta ebaketen gurutzatzeak baztertu egiten dute; ebaki-zabaleren gurutzatze batek eta pieza altxatzeak (tip-up) abisua ematen dute, lerroan izendatuta:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused";
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf";
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed";
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut";
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf".

Bi abisuek ez dute postprozesatzea gelditzen. Egiaztatzeak (Verify) bakoitza `plasma_kerf_crossing` edo `plasma_tip_up` motako aurkikuntza gisa zerrendatzen du, `blocks_post: false` balioarekin. Testu bera dago eragiketaren abisuetan. Irakurri itzazu postprozesatu aurretik: egiaztatze-emaitza garbi batek ez du esan nahi plasma-abisurik ez dagoenik.

**Ohiko baztertze-mezuak:** "plasma profile: no contour to cut"; "picked contour ... crosses itself - a cut path cannot cross its own kerf"; "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around"; "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm"; "the clearance plane (...) must stand above the cut plane (...)"; "plasma profile: the plate's bottom (...) stands above its top (...)".

## Center Punch

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Goiko bista: burua zirkulu txiki bakoitzaren erdigunean, marka bana erdigune bakoitzean eta markarik ez zirkulu handian.](../../../operation-paths.svg#CenterPunch)

Center Punch eragiketak zulatze (pierce) garbi baterako txikiegia den zulo bakoitzaren erdigunea markatzen du. Barauts bat markaren atzetik doa geroago. Eragiketak ez du ezer ebakitzen.

- **Geometry.** Hautatu zirkuluak, edo erabili modeloa: modeloaren ingeradako zirkulu itxi bakoitza hautagai bat da. **Minimum diameter** eta **Maximum diameter** balioek tarte bat osatzen dute. Diametroa tarte horretan duen zirkulu batek marka bat jasotzen du erdigunean. Beste zirkuluek eta beste ingeradek ez dute markarik jasotzen. Tartean zirkulurik ez badago, eragiketa baztertu egiten da, eta mezuak izendatu egiten du.
- **Dwell.** Marka bakoitzaren denbora, 0.001 s eta 60 s artean.
- **Mark with.** **Torch** aukerak zuzia pizten du geldialdiak irauten duen bitartean: postprozesatzaileak `M200`, `M209 P<dwell>`, `G15`, `G16` eta `M205` idazten ditu, ebaketa-mugimendurik gabe. **Marking head** aukerak makinaren bigarren burua erabiltzen du. Makina-fitxategiak adierazten du buru hori (ikus [Makinak](../../check-and-post/machines/)). Postprozesatzaileak zuzia marka ken buruaren desplazamendua den posiziora bidaltzen du, eta buruaren pizteko kodea, `G4 P<dwell>` eta itzaltzeko kodea idazten ditu. Zuzia ez da pizten.

Jarri Center Punch bere loturako (setup) ebaketen aurretik. Programa zuhaitzaren ordenan postprozesatzen da. Plasma Profile baten ondoren dagoen Center Punch bat postprozesatzeko atean baztertzen da, eta mezuak izendatu egiten du: ebaketak pieza askatu du, eta, beraz, geroagoko marka bat ez da segurua.

Makinaren egiaztapenak marka bakoitzerako zuzia nora doan aztertzen du, buruaren desplazamendua aplikatuta. Zuzia X edo Y ibiltartetik kanpo jartzen duen marka bat baztertu egiten da, eta mezuak izendatu egiten du. Makina-fitxategiak adierazten ez duen markatze-buru bat ere baztertu egiten da, eta mezuak izendatu egiten du.

Ur-zorrotadako (waterjet) eta laser loturek ez dute eragiketa hau oraindik.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
