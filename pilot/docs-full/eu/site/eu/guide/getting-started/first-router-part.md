+++
title = "Zure lehen router-pieza"
description = "Programatu xafla-materialezko pieza bat Sienci AltMill 4x4 (grblHAL) makinan, eta prestatu irteera RichAuto DSP A11 lantegiko routerretarako."
weight = 5
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Gida honek xafla-materialezko CNC router-lan bat azaltzen du urratsez urrats, pieza gordinaren konfiguraziotik egiaztatutako `.nc` fitxategi bateraino, CamCraft-en **Sienci AltMill 4x4** makina-profila eta integratutako **grblHAL** postprozesatzailea (`assets/posts/grblhal.cps`) erabiliz; gainera, eskuko **RichAuto DSP A11** routerretarako lantegiko oharrak ematen ditu.

Biltegiko proiektu osagarria: `examples/first-router-part.camproj` (`140 × 100 × 12 mm` neurriko euskarri-plaka, `200 × 160 × 12 mm` neurriko xafla formako pieza gordinean zentratua). Aplikazioan ireki dezakezu **Open** erabiliz, edo interfaze grafikorik gabe exekutatu [CLI gida](@/guide/automate/cli.md) baliatuz:

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Urratsez urrats: 2D plano batetik router-programa batera

Beheko atalek proiektu osagarriko pieza zehatz-mehatz azaltzen dute. Urrats berak balio dute 2D plano batetik ebakitzen den edozein xafla-piezatarako:

1. **Konfiguratu xafla eta makina.** Kargatu zure router-makina (adibidez, **Tormach 24R** edo **Sienci AltMill 4x4**), ezarri zure xaflaren lodierarekin eta neurriekin bat datorren **Box** pieza gordina **Stock** orrian, eta inportatu zure 2D DXF profila pieza gordinaren goialdera.
2. **Egin ingeradaren ebaketa eusteko zubiekin.** Gehitu **2D Contour** eragiketa bat kanpoko profil-katean, aukeratu punta lauko fresa bat (adibidez, `EM-0400-2FL`), eta **Passes** fitxan ezarri **Tab count**, **Tab width** eta **Tab height**, pieza xaflari lotuta geratu dadin beheko iraganaldian. Zubiak aktibo daude `Tab count` balioa `0` baino handiagoa denean; ez dago aparteko etengailurik. Sakatu **Generate** eta ikuskatu erremintaren ibilbidea ikuspegi-leihoan.
3. **Postprozesatu eta egin aireko proba.** Sakatu **Post** zure router-kontrolagailurako G kode fitxategia idazteko. Materiala ebaki aurretik, egin beti aireko proba lehor bat mahaiaren babes-oholaren gainetik.

## Makina, xafla formako pieza gordina eta izkinako G54

1. **Hautatu router-profila eta postprozesatzailea.** Ireki makina-hautatzailea eta aukeratu **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, ardatz nagusia `1200–24000 RPM`). Ezarri postprozesatzailea **grblHAL** (`grblhal.cps`). Ikusi [Makinak](@/guide/check-and-post/machines.md), CamCraft-ek routerrak `mill` makina motaren barruan nola modelatzen dituen jakiteko.
2. **Definitu xafla formako pieza gordina (`Setup > Stock`).** Erabili `200 × 160 × 12 mm` neurriko `Box` pieza gordina `140 × 100 × 12 mm` neurriko modeloaren inguruan. Horrela, `30 mm` zabalerako lotzeko ertza geratzen da lau aldeetan, perimetroko bridetarako, letoizko torlojuetarako edo alde biko zintarako, MDFzko babes-oholaren gainean.
3. **Modelatu bridak ebaketa baten ondoan badaude.** CamCraft-ek oraindik ez du routerretarako babes-oholaren, hutseko mahaiaren edo briden sorgailu espezifikorik: modelatu brida fisikoak pieza-euskarri gisa (ikusi [Piezaren lotura](@/guide/set-up/workholding.md)) edo mantendu atzerapen-altuera torlojuen buruen gainetik tarte seguruarekin.
4. **Ezarri izkinako piezaren zero-puntua (`G54`).** **Setup > Origin** atalean, jarri `G54` xafla formako pieza gordinaren **goiko aurreko ezkerreko izkinan** (`X = -100`, `Y = -80`, `Z = 12` dokumentuaren koordenatuetan). Postprozesatutako G kodean (`G54`), X/Y koordenatu guztiak positibo mantentzen dira `0..200 mm × 0..160 mm` tartearen barruan. Ebaketa-sakonerak negatiboak dira xaflaren goialdearekiko: ingerada `-12 mm` sakonerara iristen da, eta barautsa `-14.803 mm` sakonerara, alde batetik bestera zulatzeko (`1 mm` diametro osoaz harago, gehi `1.803 mm` `118°` angeluko barauts-puntarengatik, `12 mm` lodierako pieza gordinaren azpian). Hori bat dator xaflaren gainean jarritako izkinako Z ukitze-plaka edo zero-disko batekin. Ikusi [Unitateak eta koordenatuak](@/guide/reference/units-and-coordinates.md) WCS orientazioari buruz gehiago jakiteko.

## Erreminten hautaketa (punta lauko fresa dantzaria eta barautsa)

Ireki **Setup > Tools** eta gehitu katalogoko bi ebaketa-erreminta:

- **Punta lauko fresa dantzaria (`EM-0600-4FL`):** `6 mm` diametroa, `0 mm` izkinako erradioa, `15 mm` ebaketa-zatiaren luzera, `8 mm` kirtenaren diametroa, `9500 RPM`, `1800 mm/min` aitzinapena. Punta lauak erreminta berarekin ebakitzen ditu hutsunearen hondoa eta kanpoko profila. Profila ebaki aurretik, konparatu beti ebaketa-zatiaren luzera erabilgarria xaflaren lodierarekin: hemen `15 mm` luzerako ebaketa-zatiak soberan gainditzen du `12 mm` lodierako xafla, baina `18 mm` lodierako xafla batek `8 mm` diametroko kirten zabalagoa mekanizatu gabeko pieza gordinaren hormaren kontra bultzatuko luke, eta irismen-errefusa eragingo luke.
- **Barautsa (`DR-0600`):** `6 mm` barauts helikoidala (`18 mm` ebaketa-zatiaren luzera, `7500 RPM`, `620 mm/min` aitzinapena), izkinetako lau `Ø6.2 mm` muntaketa-zuloetarako. Barauts helikoidalak aldez aldeko zuloak egiten ditu fresaketa-ebaketek pieza askatu aurretik.

Egur lehorrean, MDFan edo kontratxapatuan, ezarri **Coolant = Off** eragiketa bakoitzean, postprozesatzaileak uholde-hozgarria (`M8`) piztu ez dezan. Ikusi [Erremintak](@/guide/set-up/tools.md) eta [Loturak](@/guide/set-up/setups.md).

## Ebaketa-ordena eta eragiketak

Ordenatu eragiketak barrutik kanpora, inguruko xaflak pieza irmo eutsi dezan azken-azken ebaketara arte (ikusi [Eragiketen ordena](@/guide/check-and-post/order-of-operations.md) eta [2D eragiketak](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill tab > Drill).** Sakatu **Detect holes** `router-part` piezan, aldez aldeko lau zuloak gehitzeko xafla guztiz osorik dagoen bitartean. Utzi **Cycle** `Auto` balioan (`grblhal.cps` postprozesatzaileak txirbila hausteko `G73` etenkako zulaketa idazten du `4 mm` urratsa ezartzen denean), **Clearance** `Top of stock + 15 mm` balioan, **Retract** `Top of stock + 5 mm` balioan, eta **Coolant = Off**. Detektatutako aldez aldeko zuloek diametro osoaz haragoko `1 mm` irteera-gehigarria dute (gehi `118°` angeluko barauts-puntaren `1.803 mm`), `12 mm` lodierako pieza gordinaren azpian: postprozesatutako zulaketaren hondoa `-14.803 mm` da `G54` sisteman (`G73 X53 Y50 Z-14.803 R0 Q4 F115` lehen zulorako). Egiaztatu sakonera hori zulaketa exekutatu aurretik.
2. **`2D Pocket1` (2D tab > Pocket).** Aukeratu `50 × 30 × 4 mm` neurriko erdiko hutsunearen hondoko aurpegia, `EM-0600-4FL` erabiliz. Erabili `Waterline` estrategia, **Entry = Helix** (`1.2 mm` helizearen erradioa), `3 mm` iraganaldi-zabalera, `2 mm` iraganaldi-sakonera, `400 mm/min` murgiltze-aitzinapena eta **Coolant = Off**.
3. **`2D Contour1` (2D tab > Contour — azkena, eusteko zubiekin).** Aukeratu `router-part` piezaren kanpoko beheko ertz-kateak, `EM-0600-4FL` punta lauko fresa dantzari bera erabiliz, `Drill` -> `Pocket` -> `Contour` sekuentziak eskuzko erreminta-aldaketa bakarra egin dezan (`T1 M6` -> `T2 M6`):
   - Mantendu **Side = Outside** eta fresaren konpentsazioa **In computer** (`G40`).
   - Ezarri **Top** `Top of stock (0 mm)` balioan, **Bottom** `Bottom of stock (0 mm)` balioan, eta **Stepdown** `4 mm` balioan (hiru sakonera-iraganaldi: `-4`, `-8`, `-12 mm`).
   - **Passes** fitxan, ezarri eusteko zubiak: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Sakonera osoko azken iraganaldian, fresa perimetroko `8 mm` zabalerako lau zubien gainetik igarotzen da, amaitutako euskarria xaflari lotuta gera dadin, askatu eta erremintaren kontra joan beharrean.

## Simulatu, egiaztatu lasaierak eta postprozesatu `.nc` fitxategira

Sakatu **Simulate**, ibili `Drill1` -> `2D Pocket1` -> `2D Contour1` sekuentzian zehar, eta begiratu **Deviate**:

- Egiaztatu erremintak piezan nahi gabe egindako ebaketen kopurua `0` dela, eta baieztatu perimetroko lau eusteko zubiak kanpoko xafla-soberakinari lotuta jarraitzen dutela.
- Hutsunearen `90°` angeluko izkina zorrotzen barruan, `3 mm` tamainako barne-biribiltze txikiak mekanizatu gabe geratzen dira (`6 mm` neurriko fresa dantzari biribil batek utzitako soberako materiala, ez erremintak piezan nahi gabe egindako ebaketa).
- Egiaztatu lasaiera bai ingeradarentzat (`-12 mm` Z, `G54` sisteman), bai barautsaren irteerarentzat (`-14.803 mm` Z: `1 mm` diametro osoaz harago, gehi `1.803 mm` barauts-puntarengatik, `12 mm` lodierako pieza gordinaren azpian). Baieztatu babes-oholak sartze hori onartzen duela, eta torloju eta beste lotura-elementu guztiak zulaketaren eta ingeradaren ibilbideetatik kanpo geratzen direla ebaketa-sakonera osoan.

Sakatu **Post** (**grblHAL** hautatuta dagoela) `first-router-part.nc` idazteko. Baliozko programa bat `grblhal.cps` postprozesatzailearen goiburu metrikoarekin hasten da, `G53 G0 Z0` bidez igotzen da `T<n> M6` bakoitzaren aurretik, `G54` exekutatzen du, `G73` etenkako zulaketa `Drill1` eragiketarako, helize-sarrera `2D Pocket1` eragiketarako eta zubidun perimetro-iraganaldiak `2D Contour1` eragiketarako, eta garbi amaitzen da `G53 G0 Z0` / `M30` aginduekin (eta ez du `G43`, `G49` edo `%` lerrorik sortzen):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Routerren ohiko errefusak

Hainbat segurtasun-atek babesten dituzte router-lanak `.nc` fitxategi bat idatzi aurretik (ikusi [Postprozesatzea eta egiaztapena](@/guide/check-and-post/posting.md) eta [Errefusen erreferentzia](@/guide/reference/refusals.md)):

- **`G41` / `G42` fresaren konpentsazioa:** `grblhal.cps` postprozesatzaileak Control edo Wear konpentsazioa errefusatzen du, eta mezuan izenez aipatzen du (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Mantendu **In computer** hautatuta.
- **Hariztatze zurruna (`G84`):** `grblhal.cps` postprozesatzaileak `G84` hariztatze-zikloak errefusatzen ditu (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Lasaiera- edo atzerapen-altuerak falta dira / `AfterOperation::Home`:** `grblhal.cps` postprozesatzaileak errefusatu egiten du lasaiera- edo atzerapen-plano adierazirik ez duen eragiketa, eta eragiketa baten ondorengo `Home` ekintza ere errefusatzen du.
- **Biraketa-abiaduraren mugak:** `24000` baino handiagoak diren RPM balioak (edo balio negatiboak edo ez-finituak) errefusatu egiten dira, `Sienci AltMill 4x4` makinaren ardatz nagusiaren tartearen arabera.
- **Haztaketa grblHAL-en:** `grblhal.cps` postprozesatzaileak haztatze-eragiketak errefusatzen ditu.
- **Kirtenaren irismena eta mahaiarekiko / pieza-euskarriarekiko talkak:** kirten lodiagoarekin `flute_len` erabilgarria gainditzen duten ebaki sakonek, edo pieza-euskarriekin edo Z mugekin talka egiten duten erremintaren ibilbideek, ez dute egiaztapena gainditzen eta postprozesatzea blokeatzen dute.

## RichAuto DSP A11 duten lantegiko routerrak

CamCraft-ek **RichAuto DSP A11** kontrolagailurako `richauto.cps` postprozesatzaile espezifikoa dakar. Fitxategi metrikoak idazten ditu, `.mmg` formatuan. Laguna eta Grizzly makina-profilak oraindik ez dira banatzen; konfiguratu eta egiaztatu zure routerrerako makina-fitxategi bat. Goiko grblHAL programa ez da RichAuto programa bat.

Lehenespenez, RichAuto postprozesatzaileak erreminta bakarra erabiltzen du programa bakoitzeko. Programa baten barruan eskuzko aldaketa egiteko, hauek behar dira: `ReadT` post aukera, Read T moduan jarritako eskuko aginte bat, eta eskuzko erreminta-aldaketak adierazten dituen makina-fitxategi bat. Jarraitu kontrolagailua prestatzeko praktika hauei, RichAuto DSP A11 sistemaren OEM operadore-eskuliburu publikoetatik hartuak:

- **USB memoriaren formateatzea (`FAT16` / `FAT32`) eta `8.3` fitxategi-izenak:** Formateatu USB memoria **`FAT32`** gisa (edo `FAT16`; `2–8 GB` arteko unitateak izan ohi dira fidagarrienak — saihestu exFAT eta NTFS) eta izendatu fitxategi guztiak **`8.3`** formatu zorrotzean, ASCII letra larriz eta zuriunerik gabe (adibidez, `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Ehunka kilobyte batzuk baino handiagoak diren programak kopiatu `U-Disk` unitatetik DSParen barne-memoriara (`512 MB`) start sakatu aurretik, USB deskonexioek ebaketaren erdian mugimendua geldiarazi ezin dezaten.
- **Egiaztatu `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Ezarri **`AbsCntr = Off`**, arku-zentro inkrementalak (`I`/`J`, `G91.1` aginduarekin bat datozenak) erabil daitezen, `I`/`J` zentro-koordenatu absolututzat interpretatu beharrean; azken horrek arku txikiak zirkulu zabal bihurtzen ditu.
  - Pieza gordina ebaki aurretik, egiaztatu `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` eta `Ign G40` zure routerraren kableatuarekin alderatuta.
- **Kalibratu zure Z ukipen-plaka (`C.A.D Thickness`):** Neurtu kalibreaz aluminiozko edo letoizko ukipen-plakaren altuera milimetrotan eta gorde zifra zehatz hori hemen: **`MENU -> Machine Setup -> C.A.D Thickness`**. Mugitu X eta Y eskuz (jog) zure xaflaren aurreko ezkerreko izkinara (`G54` `(0, 0)`) eta sakatu **`XY→0`** X/Y lan-jatorria ezartzeko. **`ORIGIN/OK`** botoia lehendik dagoen lan-jatorrira itzultzen da; ez du jatorria ezartzen. Ikusi [RichAuto A11 OEM eskuliburua, 2.3 eta 5.4.1 atalak](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Jarri plaka lau xaflaren gainazalean, fresaren azpian (konektatu lurreko pintza, behar bada), eta sakatu **`ON/OFF + MENU`** Z automatikoki zeroan jartzeko (edo erabili paper-orri bat ukipena sumatzeko eta jarri Z zeroan eskuz).
- **Erabili `.mmg` fitxategi bat fresa bakoitzeko, post ezarpen lehenetsiekin.** Desgaitu (Suppress) CamCraft-en beste erremintaren eragiketak, hautatu RichAuto DSP A11 postprozesatzailea eta postprozesatu **erreminta bakarreko** fitxategi bat ebakitzaile bakoitzeko: `DRILL1.MMG` `DR-0600` erremintarako, eta gero `MILL1.MMG` `EM-0600-4FL` erremintarako. Piezaren gainetik **airezko ebaketa** egin aurretik, egiaztatu programaren eta eskuko agintearen ezarpenak, aurreikusitako lan-jatorriari eta segurtasun-tarteari dagokienez. Programa bakar baten barruan eskuzko aldaketa egiteko baldintzak goian adierazita daude.

## Pantaila-argazkien egiaztapen-zerrenda

Interfazea pantailarik gabe (headless) kapturatzeko aukera erabilgarri dago. Gidaren irudi hauek kapturatzeko eta egiaztatzeko daude oraindik:

- Pieza gordinaren kutxa (`200 × 160 × 12 mm`), euskarriaren eredua eta aurreko ezkerreko `G54` jatorria
- `2D Pocket1` eragiketaren arrapala helikoidala eta ur-lerro iraganaldi zentrokideak erdiko hutsunearen barruan
- `2D Contour1` eragiketaren perimetroko ibilbidea, azken iraganaldian `8 mm`-ko lau euste-zubiak erakusten dituena
- Amaitutako zubidun euskarriaren material-kentzearen `Simulate` + `Deviate` bista

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
