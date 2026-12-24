> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Gidatu SolidCraft eta CamCraft kanpoko agente bakar batekin

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Kanpoko MCP bezero bakar bat, esate baterako Claude Code, mahaigaineko bi aplikazioetara konekta daiteke elkarrizketa bakarrean. SolidCraft-ek pieza egiten du. CamCraft-ek gordetako geometria inportatzen du eta haren ebaketak programatzen ditu. Hau ez da CamCraft-en barneko AI Chat SolidCraft-en bezero gisa jardutea.

Gida honek fitxategi lokalak eta mahaigaineko bi leiho ikusgai erabiltzen ditu. Software bidezko egiaztapenean amaitzen da. Ez du makinarik martxan jartzen, ezta makinaren segurtasuna bermatzen ere. Komandoen adibideak iturburu-kodearekin eta laguntzarekin alderatu dira, baina ez dira probatu bi aplikazioko saio oso gisa. Erabili instalatuta dituzun bertsioen tresnen eskemak.

## Konektatu bi leihoak

Lehenik, instalatu mahaigaineko bi aplikazioak eta haiei dagozkien CLIak. Jarri CLIak `PATH` aldagaian, edo erabili haien exekutagarrien bide-izen osoak beheko adibideetan. Sortu adibide honetarako karpeta lokal berariazko bat. Karpetak SolidCraft abiarazi aurretik existitu behar du. Ordeztu beheko leku guztietan `/home/USER/cad-cam-demo` karpeta horren bide-izen absolutuarekin. Ez eman agente bati zure karpeta nagusi osorako sarbidea.

Abiarazi aplikazioak terminal bereizietan:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Bi loopback ataka desberdin dira, ez HTTP URLak. Eduki itzazu lokalean; ez birbidali beste ordenagailu batera eta ez jarri publikoki eskuragarri. SolidCraft-ek kontrol-tokena bere aplikazioak ataka horretarako idazten duen fitxategitik irakurtzen du. Ez kopiatu tokena txat batean edo bezeroaren konfigurazioan. Ikusi haren [MCP dokumentazio](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) publikoa sandbox bidezko paketeei eta token-fitxategia aurkitzeari buruz.

Claude Code erabiltzeko, txertatu sarrera hauek proiektuaren `.mcp.json` fitxategian. Mantendu lehendik dauden sarrerak. Behar izanez gero, ordeztu exekutagarrien izenak bide-izen osoekin. Windows sisteman, idatzi JSON bide-izenetako alderantzizko barrak ihes-sekuentzia gisa: `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Berrabiarazi bezeroa eta onartu bi zerbitzari-sarrerak. Bezeroari begira dagoen zerbitzari bakoitzak MCP erabiltzen du stdio bidez. CLI bakoitzak bere aplikazioaren leihorako zubi-lana egiten du. Beste MCP bezero batean, erabili haren stdio zerbitzarien konfigurazio-formatua, komando eta argumentu-array berberekin; `.mcp.json` Claude Code-ren berariazkoa da. Ez erregistratu ataka hauek Streamable HTTP amaiera-puntu gisa.

Erabili bezeroaren tresnen zerrenda bi konexioak baieztatzeko. Eskatu SolidCraft-i `version {}` eta `inspect_design {}`. Eskatu CamCraft-i `get_job {}`. Aldaketak egin aurretik, baieztatu erantzunek nahi dituzun leihoak deskribatzen dituztela. Bezeroak zerbitzari-izen bat jar diezaieke aurretik tresnen izenei. Gida honetan, **SolidCraft** eta **CamCraft** hitzek zerbitzaria adierazten dute; kode gisa idatzitako izenak zerbitzari bakoitzak argitaratzen dituen tresnak dira, bezeroaren berariazko aurrizkiak gehitu aurretik.

`--connect` gabe, CamCraft-ek leihorik gabeko dokumentu bereizi bat sortzen du. Haren leihoak ez ditu aldaketa horiek erakutsiko. Leihorik gabeko zerbitzariak modeloen estekak erregistratzen ditu, baina ez du leihoaren fitxategi-zaintzailea exekutatzen.

## Adibidea: aldez aldeko zulo bat duen plaka

Erabili adibiderako dokumentu hutsak, ez lehendik dagoen lan bat. Hasi aurretik, gorde lehendik duzun lan guztia. Esan agenteari:

> Erabili SolidCraft milimetrotan neurtutako plaka bat egiteko, 40 × 30 × 10 neurrikoa, 6 mm-ko aldez aldeko zulo batekin X20 Y15 puntuan. Gorde lokalean. Inportatu CamCraft-era eta prestatu zulaketa-eragiketa bat aurrez neurrira moztutako pieza gordin batean. Sortu eta egiaztatu, baina ez postprozesatu. Galdetu makinan edo postprozesatzailean aldaketarik egin aurretik. Gelditu errore bakoitzean edo ustekabeko kota bakoitzean. Ez bidali pantaila-argazkirik edo CAD daturik hodeiko hornitzaile bati nire berariazko baimenik gabe.

### 1. Egin eta gorde pieza SolidCraft-en

Egiaztatu SolidCraft-eko dokumentuaren unitateak milimetroak direla. Erabili haren `describe_command` tresna `{"id":"solid.box"}` eta `{"id":"solid.hole"}` argumentuekin, instalatutako komandoen kontratuak egiaztatzeko. [Modelatze-erreferentzia](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) publikoak komando horien forma dokumentatzen du. Bidali errenkada bakoitza **SolidCraft** zerbitzariari, hurrenkera honetan:

| Tresna | Argumentuak |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Kutxa bere izkin baxuan hasten da, ez zentroan. `depth` gabeko zulo batek dena alderik alde zeharkatzen du. Egiaztatu azken gorputz bakarra dagoela, mugak [0,0,0] puntutik [40,30,10] puntura doazela eta zuloak goiko aurpegia zeharkatzen duela. Ikuskatu elementuen erroreak gorde aurretik. Mantendu gaituta modeloaren cache natiboa `.sc` gordetzean. Ez hartu tresna baten arrakasta-mezua formaren frogatzat.

CamCraft-ek `.sc` eta `.solidcraft` edukiontziak irakurtzen ditu, baina haien cachean gordetako azken geometria soilik. Ez ditu berriro exekutatzen SolidCraft-en parametroak, bozetoak edo elementuen historia. Uneko irakurgailuak hau eskatzen du:

- azken B-rep gorputz bakar bat, ez hainbat gorputz, sare-gorputz bat edo muntaketa-instantzia bat;
- diseinuaren erroko gorputz bat, ez osagai baten barruko gorputz bat. CamCraft-ek errefusatu egiten du estekatutako diseinu bateko, kokatutako kopia bateko edo mugitutako osagai bateko gorputza, eta mezuan haren izena aipatzen du. Oraindik ez du osagaiaren kokapena aplikatzen (#6707).
- dokumentuaren unitateak `mm`, `cm`, `m`, `in` edo `ft` (modeloak bere benetako tamaina du bakoitzean);
- baliozko cache bat, zeinaren dokumentuaren eta datu-kargaren SHA-256 laburpenak (digest) bat datozen;
- onartutako edukiontzi- edo cache-formatu bat eta `SCBREP05` gorputz-kodeketa.

Uneko cache-formatuak `solidcraft-model-cache/8` eta `solidcraft-model-cache/10` dira, eta sortzailea `solidcraft-truck-adapter/4`. SolidCraft-en bertsio berriago batek gordetako fitxategia bateraezina izan daiteke, nahiz eta luzapena `.sc` izan. Irakurri errefusa-mezua; ez saihestu errefusa eta ez aldatu luzapena.

Inportazio natiboa errefusatzen bada, erabili **SolidCraft** zerbitzariaren `export`, `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}` argumentuekin. Ondoren, erabili STEP bide-izen hori beheko CamCraft-eko inportaziorako eta estekarako. Diseinuak beste gorputz batzuk dituenean, esportatu nahi duzun pieza soilik; erabili SolidCraft-en `bodies` esportazio-iragazkia gorputzen benetako izenekin. STEP geometria transferitzeko bidea da, ez historia parametrikoa edo aplikazioen artekoa transferitzeko. Osagaiak dituen diseinu baten STEP kopia (estekatutako diseinu bat, kokatutako kopia bat edo mugitutako osagai bat) muntaketa motako STEP fitxategia da. CamCraft-ek errefusatu egiten du, mezuan izena aipatuz, muntaketak pieza bat mugitzen, biratzen edo errepikatzen duenean, oraindik ez baititu muntaketako kokapenak aplikatzen (#6707).

### 2. Inportatu eta ikuskatu esteka CamCraft-en

Bidali dei hauek **CamCraft** zerbitzariari. Eskatzen zaizunean, baimendu leihoan hain zuzen fitxategi horren irakurketa:

| Tresna | Argumentuak |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Fitxategi batetik inportatzeak dagoeneko estekatzen du modeloa. `get_job` deiaren emaitzan, ikuskatu `models[].source`: `path` eta `sha256` erregistratzen ditu. Baieztatu kotak eta orientazioa leihoan. Modelo batek dagoeneko erabiltzen duen izen batek modelo hori eguneratzen du; beraz, ez erabili berriro `Plate` zerikusirik ez duen pieza baterako.

Lehendik dagoen modelo bat esplizituki estekatzeko, erabili **CamCraft** zerbitzariaren `set_model_link`, `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}` argumentuekin. Horrek fitxategiaren uneko laburpena (digest) erregistratzen du; **ez** du fitxategia inportatzen. Erabili `import_model` geometria desberdin bat sinkronizatzeko, esteka bat ezarri aurretik. Zaintzeari uzteko, erabili `{"model":"Plate","path":null}` tresna berarekin. `set_model_link` `tools.rs::all()` funtzioak osatzen duen erregistroan dago. `LinkWatch` leihoaren barne-zerbitzu bat da, ez deitu beharreko MCP tresna bat.

### 3. Egin zulaketa-eragiketa CamCraft-en

Adibide hau plakaren kanpo-kutxaren neurrira jada moztuta dagoen pieza gordin batekin hasten da. Ez du pieza gordinaren aurpegiketarik egiten, ezta haren kanpoaldea fresatzen ere. Lehenik, ikuskatu eta onartu eskuz adibideko makina-hautaketa. Software-txantiloi bat da, ez zure makina fisikoaren definizio baieztatua.

| Tresna | Argumentuak |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Baieztatu `DR-0600` instalatutako katalogoko 6 mm-ko barautsa dela. Sortu aurretik, egiaztatu haren irismena, erreminta-etxea, aitzinapenak, biraketa-abiadura, zuloen koordenatuak, sakonerak, beheko aldetik irtetea (break-through), pieza gordina eta WCSa. Hemen WCSa plakaren goiko izkina da. `detect_holes` tresnak lehendik dagoen zulaketa (Drill), mandrinaketa (Bore) edo hari (Thread) eragiketa bat betetzen du; haren argumentua eragiketaren `name` da, ez modeloa. Egiaztatu nahi zen zuloa eta hura bakarrik aurkitu duela. Ez jarraitu zulo-zerrenda hutsik badago edo ustekabekoa bada.

Horren ordez hutsuneak dituen pieza baterako, **CamCraft** zerbitzariaren `detect_pockets` tresnak, `{"model":"Plate"}` argumentuekin, antzemandako hutsuneak eta artekak zerrendatzen ditu, eragiketarik sortu gabe. Ikuskatu ondoren, deitu tresna horri, itzulitako elementuaren `index` balioa `create` gisa, dokumentuko `tool` bateragarri bat eta eragiketaren `name` emanez. Adibidez, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` baliozkoa da soilik erreminta hori gehitu eta 0 elementua baieztatu ondoren. Aldez aldeko zuloa duen plakak ez du hutsune-eragiketarik behar. Antzemateak geometria erabiltzen du; ez du hitzematen CAD elementu bakoitzari CAM eragiketa bat dagokionik.

### 4. Sortu, egiaztatu eta gorde CamCraft-en

| Tresna | Argumentuak |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Irakurri sortzeko ohar guztiak eta egiaztapeneko aurkikuntza guztiak. `verify` tresnak `ok`, `held_by`, eragiketen aurkikuntzak eta programa mailako `gate` ematen ditu. MCP truke arrakastatsu bat ez da egiaztapena gainditu izana. Gelditu errefusa bat, ibilbide zaharkitu bat, blokeatzen duen abisu bat edo huts egin duen atebide-kontrol bat (gate) dagoenean. Zuzendu kausa eta egiaztatu berriro; ez kendu segurtasun-egiaztapen bat gainditzea lortzeko. Onartu proiektua idaztea eskatzen zaizunean. Mantendu gordetako `.cc` proiektua CAD fitxategitik bereizita.

## Aldatu CAD fitxategia programa oharkabean aldatu gabe

Gorde SolidCraft-en nahita egindako geometria-aldaketa bat `.sc` fitxategiaren bide-izen berean. STEP ordezko bidea erabiltzen baduzu, esportatu STEP berriro estekatutako STEP bide-izen berera; `.sc` gordetze hutsak ez du STEP fitxategi hori aldatzen.

CamCraft-en proiektua mahaigaineko leihoan irekita dagoen bitartean, `LinkWatch` osagaiak estekatutako fitxategiak egiaztatzen ditu, segundoan behin gutxi gorabehera. Tamaina edo aldaketa-ordua aldatzen denean, fitxategiaren laburpena (digest) egiaztatzen du. SHA-256 berri batek berrinportazio bat jartzen du ilaran, eredu-izen berarekin, `UpdateModel` bidez. Eragindako eragiketak **Stale** egoerara pasatzen dira; eredu horretatik egindako pieza gordina ere eguneratzen da. Ezer ez da bere kabuz birsortzen edo postprozesatzen. Iturburua falta bada edo irakurri ezin bada, eredu zaharra bere horretan geratzen da eta arazoaren berri ematen da. Aurrera egin aurretik, itxaron inportazioa amaitu arte eta ikuskatu ereduaren eta eragiketen egoera `get_job` bidez.

Zulo bat editatu ondoren, egiaztatu berriro elementuen hautapenak eta exekutatu berriro `detect_holes`. Hutsune bat editatu ondoren, ikuskatu berriro `detect_pockets` eta berrikusi haren eragiketaren geometria eta sakonerak. Ondoren, sortu eta egiaztatu berriro, berariaz. Leihorik gabeko (headless) CamCraft-ek ez du zaintzaile automatikorik: errepikatu zuk zeuk `import_model` eredu-izen berarekin. Bide-izen absolutuek anbiguotasuna saihesten dute; leihoarekiko esteka erlatiboak gordetako proiektuaren karpetatik abiatuta ebazten dira.

## Aurpegi-hautapenek SolidCraft-en izenei jarraitzen diete

SolidCraft-en `.sc` diseinu batek (ereduaren cache-formatua 10) aurpegi bakoitzaren SolidCraft izena gordetzen du ereduaren facetekin batera. Izenak facetekin bat ez datozen 10 formatuko fitxategi bat lehen bezala inportatzen da, ohar batekin.

Eredua berriro inportatzean, eragiketa baten aurpegi- edo adabaki-hautapen batek bere aurpegiari jarraitzen dio SolidCraft izenaren bidez. Hautapen batek jarraitzen du soilik izenek zalantzarik uzten ez dutenean: mota bereko aurpegi berri bakar batek ditu izen berak. Jarraipena eguneratzearen desegite-urratsaren barruan dago.

Bere aurpegiari jarraitu dion hautapen bat duen eragiketa batek berrikuspen-lerro bat jasotzen du. Berrikuspen-lerroak postprozesatzea geldiarazten du, eragiketa berrikusitzat markatu arte. Jarraitu ezin duen hautapen bakoitza berrinportazioaren mezuan eta `import_model` emaitzaren `picks` gakoan izendatzen da. Hautatu berriro aurpegi horiek. Proiektu-fitxategiak ereduaren iturburu-aurpegien erregistroa aukerako `source_faces` gakoan gordetzen du.

## Desegitearen, onarpenaren eta pribatutasunaren mugak

- **Desegiteko bi pila:** CamCraft-en `undo {}` komandoak CamCraft-en historia bakarrik aldatzen du. SolidCraft-en `undo {}` komandoak SolidCraft-en historia bakarrik aldatzen du. Elkarrizketa bat ez da transakzio banatu bat. CamCraft-en AI Chat-eko **Undo Turn** aukerak ez ditu desegiten kanpoko bezero batek SolidCraft-en egindako aldaketak. Ikuskatu bi aplikazioak desegin aurretik; baliteke pertsona batek editatzeren bat egin izana agentearen deien artean.
- **Fitxategiak bereiz daude:** inportazio bat desegiteak ez du SolidCraft-en egindako gordetze bat desegiten. Leihoko zaintzaileak ez du fitxategiaren laburpen (digest) bera berehala berriro aplikatzen desegin ondoren; fitxategiaren beste aldaketa batek beste inportazio bat eragin dezake. Gorde berariaz leheneratutako CAD geometria, hori bada nahi den egoera partekatua.
- **Eskuzko berrespena:** eduki aktibatuta kanpoko bezeroaren onarpen-eskaerak. Eskatu berrespen esplizitua `post`, `load_machine` eta `edit_machine` deietarako, argumentu zehatzak ikusgai direla. CamCraft-en leiho biziaren onarpen-ateak ez ditu inoiz dei horiek automatikoki onartzen. Fitxategien eta mugen aldaketek ere berrespena eska dezakete. Onarpena behar duen dei bat leiho biziaren aurka exekutatzen denean, CamCraft-ek `"Approve <tool>?"` elkarrizketa-koadro bat irekitzen du CamCraft leihoan eta deia ukatu egiten du bertan onartu arte; ondoren, bezeroak dei bera berriro bidali behar du argumentu berberekin (CamCraft-en beste elkarrizketa-koadro bat irekita badago, itxi lehenik eta saiatu berriro). Leihorik gabeko (headless) zerbitzari batek ez du leihoko onarpen-interfaze hori eskaintzen; ez pentsatu eskaintzen duenik. Ibilbide gidatu honek ez du `post` deirik egiten. Geroko edozein postprozesatze egin aurretik, pertsona batek berretsi behar ditu makina, zenbakizko kontrola, postprozesatzailea, piezaren lotura, erremintak, piezaren zero-puntuak eta erreminta-konpentsazioak eta irteerako bide-izena. Software bidezko egiaztapenak ezin du makina bat ziurtatu.
- **Hodeiko pribatutasuna:** tokiko MCP konexio batek ez du kanpoko agentea tokiko bihurtzen. Tresnen argumentuek eta erantzunek CAD parametroak, izenak, kotak, fitxategien bide-izenak eta pantaila-argazkiak bidal diezazkiokete agentearen eredu-hornitzaileari. Lortu datu horietarako baimen esplizitua hodeiko eredu bat erabili aurretik. Bestela, erabili benetan tokiko/lineaz kanpoko agente eta eredu bat. Egiaztatu bezero horren sareko, erregistroko eta datuak atxikitzeko ezarpen propioak. Gorde aplikazio batetik bestera pasatzeko CAD fitxategiak disko lokalean; ez itsatsi haien byte gordinak elkarrizketan.
- **Ez dago heredatutako pribatutasun-aterik:** CamCraft aplikazioaren barneko `ai_offline_only` ezarpenak, hautapenaren eta pantaila-argazkien etengailuek eta hornitzailearen erantzun-mugek ez dute kanpoko bezero bat kontrolatzen. Ez pentsatu bezeroak irudi-blokeak kentzen dituenik edo proposatutako zerbitzari bakoitzeko hodei-politika bat betearazten duenik. Desgaitu kanpoko bezeroan irudiak itzultzen dituzten tresnak, onartuta ez badaude. Berrikusi irakurtzeko soilik diren deiak ere: diseinu bat irakurtzeak hura ezagutaraz dezake, fitxategirik aldatzen ez bada ere.

## Iturburuak eta irakurketa gehiago

CamCraft-en kontratuak `034e91b8b78fa64989d18e1d5d17344531c4762c` bertsioan egiaztatu dira:

- [Tresnen erregistroa eta eskemak](../../crates/app/src/mcp/tools.rs), haren [eredu-estekaren tresna](../../crates/app/src/mcp/model_link_tools.rs) eta [tresnen erreferentzia sortua](../agents/mcp-tools.md).
- [CLI zubia](../../crates/app/src/mcp/bridge.rs), [abiarazte-aukerak](start-options.md) eta [zuzeneko onarpen-atea](../../crates/app/src/mcp/live.rs).
- [SolidCraft-en jatorrizko fitxategien irakurgailua](../../crates/kernel/src/solidcraft/mod.rs), [cachearen murrizketak](../../crates/kernel/src/solidcraft/cache.rs) eta [leihoko esteken zaintzailea](../../crates/ui/src/model_link_watch.rs).

SolidCraft-en MCP dokumentazio publikoa eta modelatze-erreferentzia goian estekatuta daude, `69ac4646de58dc64befd804157e95120a1622803` bertsioan. Irakurri instalatutako bertsioaren aldaketak ezagutzeko. Interfazeen erreferentziak dira, ez ibilbide gidatu hau bi aplikazioetan exekutatu denaren froga.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
