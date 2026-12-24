+++
title = "Unitateak eta koordenatuak"
description = "Zenbaki bakoitza zein unitatetan dagoen, eta koordenatu bakoitza zein erreferentzia-sistematatik neurtzen den."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Unitate- eta koordenatu-akats gehienak bi zenbakik unitate bera edo zero bera dutela suposatzetik datoz, hala ez denean. Orri honek CamCraft-eko zenbaki mota bakoitza zertan eta nondik neurtzen den zerrendatzen du.

## Dokumentuaren unitatea eta programaren unitatea

CamCraft-en barruan luzera guztiak milimetrotan daude, beti. **Dokumentuaren unitatea** (milimetroak edo hazbeteak, Setup > Stock orriko **Units** ezarpenarekin aukeratua) lente bat besterik ez da: luzerak eta aitzinapenak nola erakusten eta idazten diren, eta mezuek nola aipatzen dituzten aldatzen du. Hazbetetan idatzitako balio bat milimetrotara bihurtzen da sartzen denean, eta gordetako geometria eta parametroak ez dira aldatzen lentea berriro aldatzen duzunean.

**Programaren unitatea** postprozesadoreak idazten duena da, eta dokumentuaren unitatea da: postprozesadore bakoitzari aukera hori ematen zaio, inoiz ez makinaren fitxategikoa.

- Postprozesadore gehienek milimetrotako edo hazbetetako programak idazten dituzte. Jarri dokumentua hazbetetan eta sortu programa hazbetetan.
- Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM eta Sodick LN2W postprozesadoreek milimetrotan bakarrik idazten dute, eta hazbeteko dokumentua errefusatzen dute, mezuan haren izena aipatuz.
- **Post** orriko amaierako unitateen aukerak ("Program's unit", "Inch (G20)", "mm (G21)") hau bakarrik ezartzen du: onartzen duen postprozesadore batek programaren amaieraren aurretik zein unitate-hitz idazten duen, zenbakizko kontrola beste unitatean gera ez dadin. Lehenetsitako aukerak programaren beraren unitatea uzten du indarrean.

Egiaztatu zure lehen programaren unitate-hitza eta koordenatu batzuk exekutatu aurretik.

<a id="imported-models"></a>

## Inportatutako ereduak

- **STEP** formatuak bere luzera-unitatea fitxategian adierazten du. CamCraft-ek geometriarik eraiki aurretik irakurtzen du: milimetroak, metroak eta SI sistemako beste aurrizkiak, eta bihurketan oinarritutako unitateak (hazbetea, adibidez) milimetrotara eskalatzen dira inportatzean. Egoera-lerroko inportazio-laburpenak unitatea izendatzen du, adibidez `length unit: in (stated by the file)`. Testuinguruak bat ez datozen fitxategi bat, edo CamCraft-ek bihurtu ezin duen unitatea duena, errefusatu egiten da (mezuak haren izena aipatzen du), unitatea asmatu beharrean.
- **Luzera-unitaterik adierazten ez duen STEP fitxategi bat** ez da inoiz asmatutako unitate batean irakurtzen. Mahaigaineko aplikazioak eredua zein unitatetan marraztu zen galdetzen du: **Millimeters (mm)** edo **Inches (in)**. Ondoren, fitxategia unitate horretan inportatzen du, eta laburpenak `stated at import` dio. **Cancel** botoiak ez du ezer inportatzen. Galdera berriro agertzen da fitxategi hori hurrengoan inportatzean. Script batek edo MCP bezero batek `units` parametroarekin adierazten du unitatea (`"mm"` edo `"in"`); hori gabe, inportazioa errefusatu egiten da. Halako fitxategi bateko erreminta-etxe bat edo pieza kokatzeko eta lotzeko tresneria bat errefusatu egiten da: esportatu berriro fitxategia bere unitatearekin.
- **STL** eta **OBJ** formatuek ez dute unitaterik. Irakurgailuek ez dute eskalarik aplikatzen; beraz, zenbakiak dauden bezala hartzen dira, hau da, milimetro gisa. Hazbetetan esportatutako eredu bat, ondorioz, 25.4 aldiz txikiegi iristen da.
- **DXF eta SVG profilak** muntaketa baten lehengaiaren goiko aurpegian kokatzen diren 2D marrazkiak dira (`import_dxf` eta `import_svg` MCP bidez, `cam.importDxf` eta `cam.importSvg` scriptetan). DXF fitxategi batek bere unitatea `$INSUNITS` aldagaian adierazten du. SVG fitxategi batek bere tamaina `<svg>` elementuaren `width` eta `height` atributuetan adierazten du: mm, cm, in, pt, pc edo px (96 px hazbeteko), eta marrazki-unitateetarako `viewBox` erabiltzen da. Bietako bat ere adierazten ez duen marrazkia errefusatu egiten da, mezuan izena aipatuta, marrazki-unitate baten unitatea (mm edo in) eman arte; ez da inoiz asmatzen. SVG formatuaren Y ardatza beherantz doa, beraz CamCraft-ek irauli egiten du: marrazkia Inkscape edo Illustrator programetan bezala ikusten da. Arku zirkularrek arku izaten jarraitzen dute; Bezier kurbak eta gainerako elipseak segmentu labur bihurtzen dira, 0.005 mm-ko tartearen barruan. Inportazioak taldeen transformazioak aplikatzen ditu, eta goi-mailako taldeen etiketak edo IDak krokis-geruza gisa erabiltzen ditu. `10MM` bezalako tamaina baten unitate-atzizkia maiuskulak eta minuskulak bereizi gabe irakurtzen da. Tamaina fisikorik gabeko SVG baterako, eman `units: "mm"` edo `units: "in"` inportazio-aukeretan. Tamaina duen SVG baterako, ez eman `units`. Inportazioak testuak, irudiak, mozketa-bideak, maskarak eta markatzaileak alde batera uzten ditu, eta erantzunean zenbatzen ditu. Bihurtu testuak ibilbide editorean, esportatu aurretik. Betegarria eta trazua ez dira irakurtzen: trazua duen forma bere erdiko lerro gisa inportatzen da, ez trazuaren ingerada gisa. Ingeradan ebaketa egiteko, bihurtu trazua ibilbide editorean. Estilo-orri batek margotze- eta testu-arauak soilik izan ditzake. Forma bat ezkutatzen, mugitzen edo tamainaz aldatzen duen arauren bat, animazio-elementuren bat edo DOCTYPE entitate baterako erreferentziaren bat duen fitxategia errefusatu egiten da, mezuan izena aipatuta: inportazioaren ondorioz ez da inoiz ebaketarik egiten editoreak beste tamaina batean erakusten duen edo erakusten ez duen forma batean.
- **Egiaztatu tamaina inportazio bakoitzaren ondoren.** Stock orriak modeloen tamaina eta hedadura ematen ditu. Konparatu ezagutzen duzun kota bat, adibidez 50.8 mm irakurri behar den 2 in-eko plaka bat (edo 2.0000 in, dokumentua hazbetetan badago). Emaitza 25.4 aldiz desbideratuta badago, fitxategiaren unitatea ez zen suposatutakoa.
- **STEP fazeten aurrekontua** STEP inportazio batek teselatzean sor dezakeen triangelu-kopuru handiena da (modeloaren orriko eremua; `cam.import` komandoaren `facetBudget` argumentua scriptetan). Kalitate-muga bat da, ez unitate bat, baina aurrekontu baxuegia ezarriz gero modelo zakarra lortzen da. Onartutako tartetik kanpoko balioa errefusatu egiten da, mezuan izena aipatuta, eta aurrekontua modeloarekin batera gordetzen da balio lehenetsiaren desberdina denean soilik.

## Erremintak, erreminta-liburutegiak, makinak eta erreminta-etxeak

- **Erreminta-liburutegi** fitxategi batek (`format: camcraft-tools`) goi-mailako `units` eremu aukerakoa du. Irakurgailuek `mm` balioa soilik onartzen dute (edo `units` eremurik ez), eta beste edozer errefusatzen dute ("lengths are mm"). Fitxategiko zenbaki guztiak milimetroak dira, dokumentuaren unitatea edozein dela ere.
- **Makina-fitxategi** batek (`.mch`) bere luzera-unitatea `kinematics.default.units.length` eremuan adierazten du: `mm`, edo `inch` / `inches`. Hazbetea adierazten duenean, irakurgailuak distantzia eta minutuko distantzia guztiak 25.4 balioarekin biderkatzen ditu kargatzean; beraz, ibiltarteak, atzeratze segurua eta antzeko zenbakiak fitxategiaren unitatean adierazten dira eta milimetrotan erabiltzen dira. Makinaren propietate-orriak fitxategian adierazitako eran erakusten ditu zenbakiak. `units.angle` graduak dira. mm eta inch ez den luzera-unitate batek fitxategia errefusarazten du.
- **Erreminta-etxeak eta finkagailuak** sareak dira, beraz modeloen arauari jarraitzen diote: sareko zenbakiak milimetroak dira, STEP fitxategi batek besterik adierazi ezean. Unitaterik adierazten ez duen STEP fitxategia errefusatu egiten da kasu horretan. Tresna- eta MCP-komandoei ematen zaizkien luzerak milimetroak dira, ez dokumentuaren unitatea.

## Erreferentzia-sistemak eta koordenatuak

1. **Modeloaren erreferentzia-sistema.** Inportatutako geometriaren koordenatuak (milimetrotan, STEP unitatea aplikatu ondoren).
2. **Muntaketaren erreferentzia-sistema.** Muntaketa bakoitzak modu desberdinean eduki dezake pieza: haren pieza-lerrokatzea modeloaren erreferentzia-sistematik muntaketara doan transformazio zurruna da, zein aurpegi dagoen mahaiaren gainean edo zein ertz doan X ardatzean zehar zehazten duena. Muntaketaren lehengaia, WCS sistema eta finkagailuak erreferentzia-sistema horretan kokatzen dira.
3. **WCS (laneko koordenatu-sistema).** Muntaketa bakoitzak zehazki bat du: jatorri bat eta ardatzak. Hura ezartzen duten hautaketek (leihoko elementuetatik hartutako jatorri-, X, Y eta Z rolak, edo ainguren sareta) desegin daitekeen komando bera jartzen dute ilaran. "from the work offset" (gordetako zero-puntutik) neurtutako altuerek WCS bera irakurtzen dute.
4. **Zero-puntu gordearen hitza.** `G54` eta `G59` artekoa postprozesadoreak muntaketaren WCS sistemarako idazten duen etiketa baino ez da. Hura aldatzeak ez du ezer mugitzen; ez du gordetako jatorririk hautatzen. Etiketarik gabeko muntaketa batek `G54` idazten du. Fitxategi bakarreko programa batean bi muntaketek hitz bera kokapen desberdinekin ateratzen badute, programa errefusatu egiten da, kontrolak erregistro bakarra baitu hitz bakoitzeko.
5. **Makinaren erreferentzia-sistema.** Kontrolaren beraren koordenatuak. Programa WCS sistemaren arabera dago: postprozesadoreak WCS jatorria kentzen die munduko koordenatuei, eta kontrolak gordetako `G54` balioa gehitzen du berriro exekuzio-garaian. Makinaren zeroa zuk kontrolean erreminta ukiaraziz ezartzen duzuna da.

Postprozesadoreak translazioa eramaten du, eta Z ardatzaren inguruan biratutako zero-puntu gordea, hori onartzen duten postprozesadore eta eragiketetan (XY koordenatuetan txertatuta, edo kontrolaren beraren biraketaren bidez). Inklinatutako zero-puntu gorde bat errefusatu egiten da, mezuan izena aipatuta. Z ardatzaren inguruko biraketa ere errefusatu egiten da egiaztatuta ez dagoen kasuetan, adibidez haztapenean, EDMn, torneaketan, ardatz birakariko lanetan, ardatzaniztun lanetan eta 3+2 lan inklinatuetan; kasu horietan, erabili muntaketaren pieza-lerrokatzea.

**Zergatik den garrantzitsua Z zeroa.** Ateratako Z balio guztiak WCS jatorriarekiko erlatiboak dira. Jatorria lehengaiaren goialdean badago, 5 mm-ko sakonera `Z-5` gisa ateratzen da; mahaian badago, ebaketa bera Z positibo gisa ateratzen da. Hartu zeroa kontrolean WCS jatorria jarri duzun lekuan; bestela, programa diferentzia horretan desplazatuta geratzen da.

## Lehengaia

Lehengaia muntaketaren erreferentzia-sisteman kokatutako kutxa, zilindro edo modelotik sortutako solido bat da, WCS sistema bezala. WCS jatorria programa idazteko erreferentzia den zeroa da, eta lehengaia materiala baino ez da; batak ez du bestea definitzen. Muntaketarekiko elkarzut dagoen kutxa edo zilindro baten kasuan, pieza biratzean lehengaiaren soberakina mantendu egiten da alde bakoitzean, beraz goialdeak goialde izaten jarraitzen du. Bigarren muntaketa batek, horren ordez, aurreko muntaketak uzten duen materiala har dezake.

## Ardatz birakariak eta tornuak

- Angeluak graduak dira leku guztietan: makina-fitxategietan, ardatz birakarien ibiltarteetan eta programako hitzetan.
- Ardatz birakari baten `axis` bektoreak haren norabidea ematen du, eta bektorearen zeinuak haren noranzkoa: `[1, 0, 0]` balioak esan nahi du A positibo batek erreminta biratzen duela piezari dagokionez, +X ardatzaren inguruan, eskuineko eskuaren arauaren arabera. Kontrako noranzkoan biratzen duen makina batek `[-1, 0, 0]` adierazten du, eta Tormach postprozesadoreak haren A hitzen zeinua aldatzen du horretarako.
- Tornuko postprozesadoreek (Fanuc Lathe, Tormach lathe) X **diametroan** erabiltzen dute: X hitza ardatz nagusiaren biraketa-ardatzetik dagoen erradioaren bikoitza da, G18 (ZX) planoan.

## Ohiko akatsak

- Agente bati erreminta-etxearen desplazamendu baten unitate okerra adierazten dion eskema edo script batek erreminta-etxea 25.4 aldiz desbideratuta kokatuko zukeen: tresnen eta MCPren zenbakiak milimetroak dira, dokumentuak erakusten duena edozein dela ere.
- Hazbetetan dagoen STL edo OBJ bat tamaina egiaztatu gabe inportatzea (25.4 aldiz txikiegia).
- Z zeroa leku okerretik neurtzea, edo muntaketa bati `G55` etiketa jartzea kontrolaren `G55` zero-puntua inoiz hartu ez denean.
- Makina-fitxategi baten zenbakiak milimetrotzat irakurtzea, fitxategiak `inch` dioenean.
- Tornuko X hitz bat erradiotzat irakurtzea.
- Errefusatze-mezu bateko zenbaki bat unitate okerrean irakurtzea: egiaztatu mezuak adierazten duen unitatea.

Ikusi halaber [Muntaketak](@/guide/set-up/setups.md) eta [Postprozesatzea](@/guide/check-and-post/posting.md).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
