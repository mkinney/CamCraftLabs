+++
title = "Beste CAM sistema batetik bazatoz"
description = "Zure oraingo CAM sistematik CamCraft-era zer ekar dezakezun, nola ekarri eta zer egin behar duzun berriro."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

CamCraft-ek bere formatuak eta formatu neutroak irakurtzen ditu. Ez ditu beste CAM sistemen erreminta-liburutegien fitxategiak, proiektu-fitxategiak edo postprozesadoreak irakurtzen, eta hemen ez da horrelakorik eskatzen. Pieza bat eta erreminta-zerrenda bat formatu arruntetan ekartzen dituzu, eta gainerakoa berriro sortzen duzu. Orri honek prozesu hori azaltzen du, erremintetatik hasita.

## 0.26.0 bertsiora eguneratzea

CamCraft 0.26.0 bertsioak **78** proiektu-formatuan gordetzen du. Onartutako proiektu zaharragoak irekitzen ditu eta kargatzean bihurtzen ditu. Bertsio zaharragoek, 0.25.0 barne, 0.26.0 bertsioak gordetako proiektuak baztertzen dituzte. Gorde kopia zaharrago bat beste norbaitek oraindik bertsio zaharragoa behar badu. Formatu-aldaketa honek bizarrak kentzeko eragiketaren korda-zabaleraren esanahia, konfigurazioak sortzeko ordena eta gordetako erreminta-erreserbak hartzen ditu barne.

Sortu berriro **part-off** eragiketa bakoitza proiektu zaharrago bat postprozesatu aurretik. Ebakiaren zabalera orain osorik dago trontzaketa-planoaren barraren aldean; lehenago cachean gordetako ibilbide bat ezin da postprozesatu berriro sortu arte.

Geroagoko argitalpenek berriro aldatu zuten proiektu-formatua. Argitalpen-oharrek aldaketa bakoitza zerrendatzen dute, eta CamCraft zaharrago batek proiektu berriago bat baztertzen du.

Luzera-unitaterik gabeko **STEP** fitxategi baterako, mahaigaineko aplikazioak galdetzen du modeloa **millimetres** ala **inches** unitateetan marraztu den. Aukeratu nahi den unitatea; Cancel aukerak ez du ezer inportatzen. CamCraft-ek jada ez du milimetroak direnik suposatzen. MCP eta script bidezko inportazioek `units` adierazi behar dute (`"mm"` edo `"in"`). Ikusi [Unitateak eta koordenatuak](@/guide/reference/units-and-coordinates.md#imported-models), lehendik dauden unitate-arauetarako eta erreminta-etxeen eta lotura-tresnerien mugetarako.

## Tresnak

Bidea hau da: esportatu erreminta-zerrenda zure oraingo CAM sistematik forma neutro batean (sistema gehienek CSV edo kalkulu-orri erako erreminta-zerrenda bat idatz dezakete), lotu haren zutabeak CamCraft-en erreminta-eremuekin, idatzi CamCraft-en erreminta-liburutegi fitxategi bat eta inportatu.

Tormach PathPilot erreminta-taula batek (`.csv`) edo Hurco WinMax taula batek (`.TCM`) ez du horrelako fitxategirik behar: CamCraft-ek zuzenean inportatzen du. Ikusi [Makinen erreminta-taulak](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Erreminta-liburutegiaren fitxategia

Erreminta-liburutegia CamCraft-en berezko `camcraft-tools` formatuko JSON fitxategi bat da, 1. bertsiokoa. Aplikazioak `.camtools` luzapena proposatzen du; `.json` izen batek ere balio du. Itxura hau du:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` erakusten den bezala-bezala idatzi behar da. `version` 1 da forma sinple honetan; CamCraft-ek 1etik 11ra bitarteko bertsioak irakurtzen ditu (`max_chip_load` adierazita duen erreminta batek fitxategia 11. bertsiokoa bihurtzen du). `units` aukerakoa da, eta baldin badago, `"mm"` izan behar du: fitxategiko luzera guztiak milimetrotan daude, aplikazioak edozein unitate erakusten duela ere. Hazbetetan dauden erreminta-orriak milimetrotara bihurtu fitxategia idatzi aurretik.
- Erreminta bakoitzak `name` bakarra eta hutsik ez dagoena behar du. Izen errepikatu batek, falta den definizio batek edo CamCraft-en zentzuzkotasun-egiaztapena gainditzen ez duen definizio batek fitxategi osoa baztertzea dakar, eta mezuak arazoa duenaren izena ematen du; ez da ezer erdizka inportatzen.
- Bilgarririk gabeko `{name, definition}` objektuen zerrenda soil bat ere onartzen da.

Erreminta baten `definition` atalak eremu hauek ditu. Eremu guztiak nahitaezkoak dira, aukerakotzat markatuta ez badaude; erabili `0` eremu bat erreminta motari ez dagokionean:

| Eremua | Esanahia |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, torneaketako `turning`, `groove`, `thread` eta `form` motak, eta gehiago; hemen zerrendatuta ez dagoen mota baterako, kopiatu hitza mota horretako erreminta baten esportaziotik (ikusi behean). |
| `diameter` | Ebaketa-diametroa, mm. 0 baino handiagoa eta gehienez 500 izan behar du. |
| `corner_r` | Izkinako erradioa, mm. `0` mutur lauko fresa baterako; gehienez diametroaren erdia. |
| `tip_angle` | Puntaren angelu osoa gradutan, barautsek irakurtzen dutena (adibidez `118`). Aukerakoa; lehenetsitako balioa `0` da. |
| `pitch` | Hariaren hari-neurria mm-tan bira bakoitzeko, hariztatzeko ardatzek irakurtzen dutena. Aukerakoa; lehenetsitako balioa `0` da. |
| `flute_len` | Ebaketa-hortzen luzera, mm. |
| `shank_d`, `shank_len` | Kirtenaren diametroa eta luzera, mm. |
| `holder_d`, `holder_len` | Erreminta-etxearen zilindroaren diametroa eta luzera, mm: talka-egiaztapenek erabiltzen duten erreminta-etxearen gorputz sinplea. |
| `material_group` | Proposatutako abiadurak zein materialetarako diren adierazten duen testu-etiketa. |
| `rpm`, `feed` | Proposatutako biraketa-abiadura (rpm) eta aitzinapena (mm/min). |

Aukerako eremuen artean daude `flutes` (ebaketa-ertzen kopurua, hortz bakoitzeko aitzinapenaren proposamenak irakurtzen duena) eta `number` (kontrolagailuko erreminta-zenbakia; hori gabe, erreminta zerrendan duen posizioarekin postprozesatzen da).

Behar duzun mota baten eremu guztiak ikusteko biderik azkarrena hau da: gehitu mota horretako erreminta bat aplikazioan, exekutatu **Export library...** **Tool library** orrian eta ireki fitxategia; esportazioa irakurri eta eskuz edita dezakezun JSON formateatua da.

### Adibide landu bat: CSVtik `camcraft-tools` formatura

Demagun zure erreminta-zerrendaren esportazioak itxura hau duela (luzerak mm-tan; zutabe-izenak zure sistemak idazten dituenak dira, behin bakarrik lotu behar dituzu):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Dagokion CamCraft fitxategiak hiru erreminta berberak ditu:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Erreparatu bihurketak zer erabaki behar izan duen. `stick_out` zutabea `shank_len` bihurtu da; erreminta-etxearen neurria ez dago CSVan, beraz scriptak erreminta-etxe zilindro lehenetsi bat jartzen du (hemen 40 mm eta 50 mm), eta gero zure benetako erreminta-etxeekin ordeztu behar duzu; `tip_angle` barauts baten puntaren angelua da, CSVak ez zekarrena, beraz scriptak 118 gradu adierazten du. Egiaztatu horietako bakoitza zure erreminta-orriarekin.

Script labur batek egiten du bihurketa. Hau Python 3 da, pakete gehigarririk gabe:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Exekutatu `python convert.py tools.csv shop.camtools` gisa. Zure erreminta-orria hazbetetan badago, biderkatu scriptean luzerak 25.4 balioaz eta aitzinapenak (hazbete minutuko) 25.4 balioaz. Egiaztatu scriptaren irteera inportatuz: CamCraft-ek ulertzen ez duen fitxategia baztertzen du, eta errorea duen erreminta eta eremua izendatzen ditu.

### Liburutegia inportatzea

**Tool library** orrian, aukeratu **Import library...** eta hautatu fitxategia. Botoiaren ondoan, modu-aukera batek esaten du zer egin dokumentuak dagoeneko dituen izenekin:

- **Add (rename duplicates)**: ez du inoiz gainidazten. Dagoeneko duzun baten berdina den erreminta saltatu egiten da; izen bereko baina desberdina den erreminta izen berri batekin sartzen da, adibidez `Name (2)`.
- **Update same-named**: izen bereko erremintak fitxategiko definizioa hartzen du bere lekuan, bere erreminta-zenbakia mantenduz; beraz, hura erabiltzen duten eragiketak lotuta geratzen dira eta zaharkituta gisa agertzen dira berriro sortzen dituzun arte. Dokumentuan falta diren izenak gehitu egiten dira.
- **Replace library**: fitxategia dokumentuaren erreminta-multzo osoa bihurtzen da. Fitxategian falta diren erremintak kendu egiten dira; eragiketa batek horietako bat erabiltzen badu, inportazio osoa baztertzen da eta ez da ezer aldatzen.

Inportazioak egin duenaren berri ematen du (gehituak, izenez aldatuak, saltatuak, eguneratuak eta, Replace moduan, kenduak), eta inportazio bakoitza desegiteko urrats bakarra da. Inportazio bera script batetik egin daiteke `cam.importTools(path, "add" | "update" | "replace")` erabiliz, eta `cam.exportTools(path)` komandoak dokumentuaren erremintak liburutegi-fitxategi gisa idazten ditu berriro, babeskopia erosoa ere badena. Exekutatu scripta `camcraft-cli script` erabiliz; aditzak `assets/scripts/cam.d.ts` fitxategian zerrendatuta daude.

### Erreminta-etxeak

Erreminta bat `holder_d` eta `holder_len` balioetatik sortutako erreminta-etxe zilindro soilarekin hasten da. Erremintak erreminta-etxearen marraztutako profil bat edo erreminta-etxearen kokatutako modelo bat ere izan dezake, erreminta-editorearen Body atalean ezarrita (**Import body...**). Liburutegi-fitxategi batek horrelako gorputzak `body` gako baten pean daramatza eta lehenespenez inportatzen ditu (`holders` egia da `cam.importTools` komandoan; eman `false` kanpoan uzteko, eta orduan laburpenak kanpoan utzitako erreminta-etxeak zenbatzen ditu). Saltzaile baten STEP fitxategitik inportatutako erreminta-etxe modelo batek [saltzaileen lotura-tresnerien gidan](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md) deskribatutako unitate- eta kokapen-egiaztapen berak jarraitzen ditu.

### Egiaztatu ebaketa egin aurretik

Inportatu ondoren, alderatu erreminta batzuk zure erreminta-orriarekin: diametroa, ebaketa-zatiaren luzera, hegalkina eta erreminta-zenbakia. Erreminta-zenbakiak dira garrantzitsuenak. `number` gabeko erreminta zerrendan duen posizioarekin postprozesatzen da, eta CamCraft-ek ez du onartzen bi erreminta zenbaki berarekin postprozesatuko liratekeen programa bat postprozesatzea.

## Modeloak

Ekarri pieza **File > Model** erabiliz. STEP da formatu hobetsia; STL eta OBJ sareak ere onartzen dira. Modeloa milimetrotan gordetzen da. Hazbeteak adierazten dituen STEP fitxategi bat hazbetetan irakurtzen da eta milimetrotan erakusten da; beraz, egiaztatu kota ezagun bat zure planoarekin: 25.4 aldiz desbideratuta badago, konpondu fitxategia aurrera jarraitu aurretik.

STEP eredu bat triangeluzko sare bihurtzen da. Sare horren muga STEP faceta-muga da, lehenetsita 30 million triangelu. Mugarako handiegia den eredu bat sinplifikatuta inportatzen da, eta CamCraft-ek adierazten du zer zehaztasunez hurbiltzen diren haren gainazalak: ereduaren aurkako egiaztapenak zorrotzagoak dira, eta egiaztatzeko lakarregia den eredu baten gaineko eragiketak ukatu egiten dira postprozesatzean. Hori konpontzeko, inportatu berriro muga handiago batekin: ezarri **STEP facet budget (next import)** ereduaren orrian inportatu aurretik, edo pasatu script batetik, `cam.import(path, name, facetBudget)`. Bi kasuetan, 1 000 eta 60 000 000 arteko balioak onartzen ditu.

## Makinak eta postprozesadoreak

Aukeratu **Setup** atalean zure makinatik hurbilen dauden barneko makina eta postprozesadorea; ikus [Konfigurazioak](@/guide/set-up/setups.md) eta [Postprozesatzea](@/guide/check-and-post/posting.md). CamCraft-ek honako hauek dakartza: makina-fitxategiak (`.mch`) fresatzeko makina generikoetarako, torno baterako eta fresaketa-torneaketa zentro baterako (motordun erremintak dituen tornoa), eta hainbat Tormach makina eta beste makina batzuetarako; eta postprozesadoreak (`.cps` scriptak) Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera eta Fanuc Lathe sistemetarako. Halakorik ez duen makina baterako, laguntzaileentzako [Makinak gehitzeko gida](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) gidak azaltzen du zer jasotzen duen makina-fitxategi batek eta nondik datozen haren datuak.

Zure egungo sistemaren postprozesadorea ez da eramaten, eta ez da haren irteera kopiatu behar. Sortu berriro makina `.mch` fitxategi batean zure makinaren eskuliburutik abiatuta, eta erabili edo idatzi CamCraft postprozesadore bat. Ez da ezer inportatzen beste sistema baten makina-fitxategietatik edo postprozesadore-fitxategietatik.

CamCraft-ek makina baterako postprozesatzen duen lehen programa edozein postprozesadore berri bezala probatzen da: irakurri G kodea, egin proba hutsean ardatz nagusia geldirik eta Z igota, eta exekutatu blokez bloke, ezer ebaki aurretik. CamCraft-en egiaztapenak gainditzea ez da zure makina segurua denaren ziurtagiria.

## Kontzeptuak

Zure egungo sistemak bere izenak ditu hauetarako; CamCraft-enak hauek dira:

| Ideia | CamCraften |
|---|---|
| Piezaren lotze eta orientazio bat | **Konfigurazio** bat, nahi izanez gero bere makina eta postprozesadorearekin |
| Laneko koordenatu-sistema | Konfigurazioaren **piezaren zero-puntua**, **Setup > Origin** bidez ezarria |
| Jatorrizko materiala | **Stock**, aurreko konfigurazio batetik jarrai dezakeena |
| Ebaketa-urrats bat | **operation** bat, konfigurazioaren zerrendan |
| Ebakitzaile bat | **tool** bat erreminta-liburutegian, kontrolagailu-zenbaki batekin |
| NC fitxategiaren idazlea | **Postprozesadore** bat (`.cps`), makinaren `.mch` datuekin exekutatua |

CamCraft-ek postprozesatzeari uko egiten dio ezin duenean erakutsi programa bat segurua dela ezagutzen dituen eredu, lehengai, lotura-tresneria eta makina-datuekiko. Ohituta zauden baino zorrotzagoa irudi daiteke; ikus [CamCraft-ek uko egiten duenean](@/guide/reference/refusals.md).

## Zer ez den migratzen

Lehendik dauden erremintaren ibilbideak eta NC programak ez dira inportatzen. Eragiketak berriro sortzen dira CamCraft-en piezatik abiatuta, eta programa berriro postprozesatzen da. Aitzinapenak, abiadurak eta eragiketa-parametro guztiak berriro sartzen dira; eduki zure konfigurazio-orri zaharra pantailaren ondoan hori egiten duzun bitartean. Makinak eta postprozesadoreak goian azaldu bezala sortzen dira berriro.

## Lehen lanerako egiaztapen-zerrenda

1. Instalatu eta egiaztatu aplikazioa ([Instalazioa](@/guide/getting-started/install.md), [Lehen exekuzioa](@/guide/getting-started/first-run.md)).
2. Inportatu zure erreminta-zerrenda eta konparatu zure erreminta-orriarekin.
3. Inportatu pieza eta egiaztatu kota bat, haren unitatea barne.
4. Ezarri makina, postprozesadorea, lehengaia eta piezaren zero-puntua ([Konfigurazioak](@/guide/set-up/setups.md)).
5. Gehitu eragiketak eta sortu; irakurri diagnostikoak.
6. Postprozesatu ([Postprozesatzea](@/guide/check-and-post/posting.md)). Ukapen bat emaitza bat da, ez akats bat: irakurri ([Ukapenak](@/guide/reference/refusals.md)).
7. Irakurri G kodea. Egin proba hutsean ardatz nagusia geldirik eta Z igota, eta ondoren exekutatu blokez bloke kontrolean, materiala ebaki aurretik.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
