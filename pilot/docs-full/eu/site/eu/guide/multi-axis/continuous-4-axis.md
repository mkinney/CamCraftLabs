+++
title = "4 ardatz jarraituak: ardatz birakariko eragiketak"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow eta Rotary Guided: akabera- eta arbastatze-lanak ardatz birakari batean."
weight = 3
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

4 ardatz jarraituko lanean, ardatz birakaria biratu egiten da erremintak ebaketa egiten duen bitartean. CamCraft-en, horrek bost **Rotary** eragiketa hartzen ditu: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow eta Rotary Guided. Lehenengo hirurek biraketa-forma bat mekanizatzen dute, hala nola ardatz bat edo espeka baten pieza gordina. Rotary Flow eragiketak hautatutako gida-kateen arteko banda mekanizatzen du; Rotary Guided eragiketak piezaren luzeran egiten ditu iraganaldiak, hautatutako gida-kateek gidatuta. Haien ezarpenak, balio lehenetsiak eta ukatzeak [Ardatz anitzeko eragiketak](@/guide/multi-axis/operations-multiaxis.md) erreferentzian daude; orri honek erreferentziak jasotzen ez duena azaltzen du: ardatza makinarekin nola lotzen den, aitzinapena, postprozesatzaileak eta adibide landu bat.

## Ardatza nola aurkitzen den

Passes (iraganaldiak) fitxan, **Rotation axis** eremuak eragiketaren ardatzaren norabidea adierazten du. Eragiketak ardatzik ez badu, CamCraft-ek muntatutako makinaren ardatz birakariaren lerroa erabiltzen du, piezaren zero-puntu gordetik (work offset) igarotzen dena. Bietako bat ere adierazi ez bada, ardatza saretik doitzen du. Modeloak bat etorri behar du ebatzitako ardatzarekin. Bat ez etortzea ukatu egiten da, eta mezuak izenez aipatzen du.

Jarri piezaren zero-puntu gordea (work offset) ardatz birakariaren erdiko lerroan. X-ren inguruko A mahai batean, ardatza X-ren norabidean doa. Postprozesatutako letra muntatutako makinatik dator: A Doosan DNM, microARC 4 edo HRT210 kasuan, eta C `millturn.mch` kasuan. Postprozesatzean, makinaren egiaztapenak irismena eta ibiltartea ebaluatzen ditu halere.

## Aitzinapena ardatz birakariaren mugimendu batean

`tormach.cps` postprozesatzaileak denboraren alderantzizko aitzinapena (`G93`) erabiltzen du X-ren inguruko A-ren aldibereko mugimenduetan. Haren denbora bi hauetatik luzeena da: erremintak postprozesatutako ibilbidea eragiketaren aitzinapenean egiteko behar duen denbora, eta A-k makina-fitxategiak adierazten duen abiaduran biratzeko behar duen denbora. A soilik biratzen duen mugimendua `G94` moduan geratzen da, F gradu minutuko dela. `G94` itzuli egiten da `G93` aitzinapena ez den mugimendu bakoitzaren aurretik eta sekzioaren amaieran. Makina-fitxategiak A-ren abiadura (`max_normal_speed`) adierazi behar du; bestela, postprozesatzaileak ukatu egiten du. [Zure lehen 4 ardatz jarraituko programa](@/guide/getting-started/first-continuous-4axis-part.md) orriak horrelako programa bat irakurtzen du lerroz lerro.

`haas.cps` postprozesatzaileak denbora-lege bera erabiltzen du X-ren inguruko A baterako, Haas-en eskuliburuetatik datozen hiru desberdintasunekin. A soilik biratzen duen mugimendua ere `G93` mugimendua da: `G94` moduan, zenbakizko kontrolak F A-ren abiadura bihurtzen du Setting 34 ezarpenaren bidez (piezaren diametroa), eta postprozesatzaileak ezin du hori ikusi. A biratzen duen abiadura handiko desplazamendu bat `G93 G1` da, makinak adierazitako aitzinapen lineal azkarrenean, ez `G0`: abiadura handiko desplazamenduan, Haas-en ardatzak une desberdinetan iristen dira. F hitza gehienez 45000 da, Haas NGC eskuliburuak onartzen duen `G93` moduko F handiena. **Use rotary brake codes** aukerarekin, M11 lehen `G93` mugimenduaren aurretik dator, eta M10 `G94` kodearen ondoren.

Programarekin batera datozen gainerako postprozesatzaileek F hitz arrunt bat idazten dute biraketa-mugimendu batean, alderantzizko denborara edo minutuko gradutara bihurtu gabe. Makina-fitxategiak ardatz birakari baten abiadura adierazten duenean, makinaren egiaztapenak abiadura horren arabera ebaluatzen du mugimendua, eta `fanuc-lathe.cps` postprozesatzaileak C ardatzeko abiadura handiko desplazamendu bat ukatzen du makinak C ardatzaren abiadurarik adierazten ez duenean. Postprozesatzaile horien kasuan, aldibereko mugimenduetarako alderantzizko denborako aitzinapena eskatzen duen kontrol batek ezin du postprozesatutako programa dagoen bezala erabili.

## Ardatz birakariaren mugimendu jarraituetarako postprozesatzaileak

TCP irteera duten postprozesatzaileek ebaketan zehar aldatzen den ardatz birakari bat idazten dute: `fanuc.cps` eta `doosan-dnm.cps`. `tormach.cps` postprozesatzaileak eragiketa baten barruan TCPrik gabe aldatzen den X-ren inguruko A ardatz bat idazten du: berak bihurtzen du puntu bakoitza mahaiaren koordenatu-sistemara, A 360tik gora zenbatzen jarraitzen du (PathPilot-ek ez du A berriro hasieratik hasten), eta A biratzen duten mugimenduak alderantzizko denboran (`G93`) idazten ditu, aitzinapenera eta makinaren adierazitako A abiadurara mugatuta. `haas.cps` postprozesatzaileak ere X-ren inguruko A mugimendu jarraituak postprozesatzen ditu TCPrik gabe, goiko aitzinapen-arauekin. Modu hori onartzen ez duten postprozesatzaileek ukatu egiten dute. Ikusi [Makinak, zinematika eta TCP](@/guide/multi-axis/machines-and-tcp.md).

## Egiaztapenak (Checks)

Ardatz birakariko eragiketek eremu erradialaren egiaztapen bat egiten dute: fresaren banda doitutako azalarekin, pieza gordinarekin eta piezarekin alderatzen dute, erremintak nahi gabe egindako ebaketak bilatzeko. Agindutakoa baino zakarrago inportatutako sare baten gaindikina egiaztapenak onartzen duen marjinatik kentzen da, eta hortik aurrera eragiketa ukatu egiten da. Pieza gordina loturaren pieza gordinaren solidoa da.

## Muturreko aurpegiak eta platera

Rotary Parallel eragiketak modelo osoaren akabera egiten du, haren bi muturreko aurpegiak barne, ardatzeraino. Ardatz birakari batean, barra mutur batetik eusten da. Modeloa amaitzen den lekuan barrak platerera jarraitzen badu, muturreko aurpegi horretako iraganaldi bat barra alderik alde zeharkatzen duen ebaketa bat da. Horregatik, Rotary Parallel eragiketak pieza gordina irakurtzen du. Pieza gordinak modeloaren mutur batetik haratago erremintaren diametro bat baino gehiago jarraitzen duen lekuan, bolaren zentroa ez da mutur horretatik haratago joaten: muturreko aurpegia mekanizatu gabe uzten da, eta eragiketako ohar batek muturraren izena ematen du. Pieza gordina modeloarekin batera amaitzen bada, edo erremintaren diametro bat edo gutxiago jarraitzen badu, muturreko aurpegia ardatzeraino ebakitzen da. Egin pieza gordina benetako barra bezain luzea, CamCraft-ek hor dagoen materiala ikus dezan, eta probatu programa airean egindako ebaketa batekin. Ez dago arau hau aldatzen duen ezarpenik.

Rotary Offset eragiketak ardatz birakariaren bi bira behar ditu ebaketa duen maila bakoitzeko. Programarekin datorren microARC 4 fitxategiak ez du A ardatzaren ibiltarte-mugarik adierazten, eta A zenbaketa jarraitua onartzen du. Lehengo -360..360 ibiltarte-ukapena ez da jada aplikatzen. Makina-fitxategi pertsonalizatu batek A ardatzaren ibiltartea adieraz dezake; postprozesatzaileak muga horretatik gorako zenbaketa ukatzen du. Horrek ez ditu egiaztatzen benetako makina baten kontrolaren ezarpenak, kableak edo pieza-euskarriak.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Ardatz birakari bat mahaiaren eskuineko aldean

Urratsez urratseko gidek ([indexatua](@/guide/getting-started/first-4axis-part.md) eta [jarraitua](@/guide/getting-started/first-continuous-4axis-part.md)) platera -X muturrean jartzen dute: X0 barraren muturreko aurpegi librean dago eta barra -X aldera doa. microARC 4 bat mahaiaren eskuineko aldean ere egon daiteke. Orduan platera +X muturrean dago eta barra X0 puntutik +X aldera doa. Hau da aldatzen dena:

1. **Makina-fitxategia.** Ardatz birakariaren `axis` bektorearen zeinua A-ren biraketa-noranzkoa da (`assets/machines/AGENTS.md`). Eskuineko aldean unitatea muturrak trukatuta jartzen da; beraz, A positibo batek kontrako noranzkoan biratzen du pieza makinaren +X ardatzaren inguruan. Muntatu **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Ezkerreko aldeko `tormach-770mx-microarc4.mch` fitxategia da, `arc4` osagaian `"axis": [-1.0, 0.0, 0.0]` duela. Tormach postprozesatzaileak A hitzen zeinua aldatzen du fitxategi honetarako: 90 graduko inklinazio bat `G0 A-90` gisa postprozesatzen da (`crates/app/tests/tormach_fourth_axis.rs` fitxategiko `a_reversed_a_vector_posts_the_angle_negated` probak finkatzen du). Ez erabaki mahaiaren aldearen arabera bakarrik: erabaki beheko MDI egiaztapenaren arabera.
2. **Piezaren orientazioa.** Jarri barraren muturreko aurpegi librea G54 X0 puntuan eta platerraren aldeko muturra +X aldean. Y0 eta Z0 A ardatzaren erdiko lerroan geratzen dira, lehen bezala. Kokatu modeloa eta pieza gordina barra X0 puntutik +X aldera joan dadin, makinan dagoen bezala. Rotary Parallel eragiketak modeloaren platerraren aldeko muturreko aurpegia, orain +X muturra, mekanizatu gabe uzten du pieza gordinak hartatik haratago erremintaren diametro bat baino gehiago jarraitzen duenean; eragiketako oharrak muturraren izena ematen du. Egin pieza gordina benetako barra bezain luzea.
3. **Egiaztatu A-ren noranzkoa makinan.** MDI moduan, erreminta ongi aldenduta dagoela, exekutatu `G0 A90` A0 posiziotik. Makinaren aurrealdera (-Y) begira dagoen aldea gora etortzen bada, erabili `tormach-770mx-microarc4.mch`. Atzealdea (+Y) gora etortzen bada, erabili eskuineko aldeko fitxategia. Aldaketa baten ondoren, postprozesatu berriro. Ez exekutatu programa egiaztapen hau gainditu aurretik.

**Postprozesatzaileak ematen duena.** [Gida indexatuko](@/guide/getting-started/first-4axis-part.md) piezak, muturrak trukatuta eskuineko aldera eramanda eta eskuineko aldeko fitxategiarekin, ezkerreko aldeko programa ematen du postprozesatzean, X, Y, I eta J hitz bakoitzaren zeinua aldatuta. Z hitzak ez dira aldatzen. Ezkerreko aldeko A hitzak hauek dira: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Eskuineko aldean berdinak dira, baina barraren azpiko aurpegiak `G0 A-180` ematen du. A180 posizioaren berdina da, baina A90 posiziotik ardatz birakaria 270 gradu biratzen da kontrako noranzkoan, ez 90 gradu. Indexazio bakoitzaren aurretik, Z `G53 G0 Z0` posizioan dago. `the_first_4axis_part_on_the_right_side_posts_the_turned_program` probak (`crates/app/tests/first_4axis_part_right_side.rs`) finkatzen du hori.

Orri honek ez du oraindik simulagailuko irakurketarik eskuineko aldeko programa baterako, ezta A alderantzikatzen duen PathPilot ezarpen baterako ere. Kontrolean halako ezarpen bat jartzen baduzu, A bi aldiz alderantzikatzen da (behin postprozesatzailean, behin kontrolean); beraz, erabili bietako bat bakarrik, eta probatu goiko MDI egiaztapenarekin eta airean egindako ebaketa batekin.

## Errezeta: ardatz baten akabera A mahai batean

1. Muntatu Doosan DNM edo microARC 4 makina, eta haren postprozesatzailea.
2. Inportatu ardatza bere ardatz geometrikoa X-ren norabidean duela, eta jarri piezaren zero-puntua ardatz birakariaren erdiko lerroan.
3. Gehitu **Rotary Offset** arbastaketa egiteko: ezarri **Stepdown** erradiala eta goiko eta beheko estazioak.
4. Gehitu **Rotary Parallel** boladun erremintarekin, Cusp height 0.05, aitzinapen-norabideko eta alboko inklinazioa zero direla.
5. Exekutatu biak eta irakurri ukapenak, halakorik bada. Postprozesatu Doosan postprozesatzailearekin.

Piezaren akabera egiten duten iraganaldi berberekin arbastaketa egiteko, ezarri **Stepdown (radial)** bat Rotary Parallel baten Passes fitxan, Rotary Offset erabili beharrean, akaberarako **Stock to leave** balio batekin. Orduan, iraganaldien ebaketa mailaka egiten du, pieza gordinaren kanpoko erradiotik akaberarako utzi beharreko materialeraino, eta airea bakarrik ebakiko luketen mugimenduak saltatzen ditu. Egin akabera bigarren Rotary Parallel batekin, iraganaldi-sakonerarik gabe. Ikusi [Iraganaldi-sakonera Rotary Parallel eragiketan](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Aukeratu **Rotary Flow** mahaigaineko aplikazioaren **Multi-axis** taldean, edo sortu `rotary_flow` eragiketa bat MCP bidez. Erabili boladun erreminta bat eta hautatu gida-kateak modeloan. Bi katek banda bat mugatzen dute; hiruk edo gehiagok elkarren segidako bandak mekanizatzen dituzte. Kate helikoidal bakar batek bira oso bat defini dezake. Eragiketak bolak egindako ibilbide osoa egiaztatzen du piezarekiko. Haren ardatz-kontrolak, ezarpenak eta ukapenak [Rotary Flow erreferentzian](@/guide/multi-axis/operations-multiaxis.md#rotary-flow) daude.

Biribila ez den pieza bat (obalo bat, lobuluak dituen pieza bat, alabe bat) barra formako pieza gordin batetik arbastatzeko, ezarri **Stepdown (radial)** bat Passes fitxan. Orduan, eragiketak eredu beraren ebaketa mailaka egiten du, maila bakoitza goikoa baino iraganaldi-sakonera bat barrurago, pieza gordinaren kanpoko erradiotik akaberarako utzi beharreko materialeraino, eta airea bakarrik ebakiko luketen mugimenduak saltatzen ditu. Pieza gordin osoa hartzen ez duen banda batek horma bat uzten du ondoan, eta maila sakon bateko kirtenak jo dezake: orduan, egiaztatzeak postprozesatzea blokeatzen du. Ondoren, egin akabera bigarren Rotary Flow batekin, iraganaldi-sakonerarik gabe. Ikusi [Iraganaldi-sakonera Rotary Flow eragiketan](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Aukeratu **Rotary Guided** mahaigaineko aplikazioaren **Multi-axis** taldean, Rotary Flow-ren ondoan, edo sortu `rotary_guided` eragiketa bat MCP bidez. Erabili boladun erreminta bat eta hautatu gida-kate bat edo gehiago modeloan, adibidez barra bihurritu baten ildaskaren ertz bat. Iraganaldi bakoitzak piezaren luzera egiten du noranzko bakarrean, gidak bezala okertuta: gidek iraganaldiak gidatzen dituzte, eta ez dute eremua mugatzen. Iraganaldiek pieza bira osoan estaltzen dute; Passes fitxako **Axial window** aukerak ardatzean zehar mugatzen ditu.

Errezeta landu bat, bihurduraren noranzkoa aldatzen den barra baterako:

1. Muntatu barra A ardatzean Rotary Parallel eragiketarako bezala, gainetik estaltzen duen pieza gordin biribil batekin.
2. Gehitu **Rotary Guided** boladun erreminta batekin (adibidez, 6 mm-ko bola batekin).
3. Geometry fitxan, hautatu ildaska bakar baten ertz-kateak: barran zehar iraganaldien norabidean doazen ertzak, ez muturreko begiztak (horiek Rotary Flow eragiketak hartzen ditu). Ctrl+klik eginez ildaska-ertzaren zati bakoitza gehitzen da, eta etiketek **Guide 1** jartzen dute. Hautatu bigarren kate bat **Guide 2** gisa, lehenengoa ardatzean zehar iristen ez den lekurako; ardatzean zehar gainjartzen diren gidek berdin bihurritu behar dute, bestela eragiketak ukatu egiten ditu eta haien izenak ematen ditu.
4. Ezarri **Cusp height** (edo adierazitako **Stepover** bat) eta, luzeraren zati bat mekanizatzeko, **Axial window**.
5. Sortu. Oharrek adierazten dute non aldatzen den bihurduraren noranzkoa; A ardatzak han aldatzen du noranzkoa. Egin post-prozesatzea Tormach PathPilot postprozesatzailearekin: mota honen erreferentziazko programak (golden) eta katalogoko kasuak finkatzen duten postprozesatzailea da.

Akaberaren aurretik barraren arbastaketa iraganaldi berberekin egiteko, ezarri **Stepdown (radial)** bat lehen Rotary Guided eragiketa baten Passes fitxan, akaberarako **Stock to leave** batekin. Iraganaldien ebaketa mailaka egiten du, maila bakoitza goikoa baino iraganaldi-sakonera bat barrurago, pieza gordinaren kanpo-erradiotik beherantz, eta airean egingo liratekeen mugimenduak saltatzen ditu. Loturaren pieza gordina eta erdian ebakitzen duen punta-bolako fresa behar ditu. Ondoren, egin akabera iraganaldi-sakonerarik gabeko bigarren Rotary Guided batekin. Ikus [Iraganaldi-sakonera Rotary Guided eragiketan](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Muturreko begizta bat edo ardatzean zehar atzera egiten duen beste gida bat, estazio berean bat ez datozen bi gida, punta lauko erreminta bat eta adierazitako aurreranzko edo alboko inklinazio bat baztertu egiten dira, eta mezuak baztertutakoa izendatzen du. Ezarpenak eta zerrenda osoa [Rotary Guided erreferentzian](@/guide/multi-axis/operations-multiaxis.md#rotary-guided) daude.

## Inplementatu gabe

- 2D marrazki bat (grabatutako testua edo eredu bat) zilindro baten inguruan biltzea. Engrave (grabatu) eta Trace eragiketek plano lauetan egiten dute ebaketa; eragiketa batek ere ez du marrazkirik ardatz birakari baten gainera zabaltzen.
- Alderantzizko denborako aitzinapena (inverse-time) edozein ardatz birakari konfiguraziotarako. Tormach eta Haas modu jarraituek X inguruko A mahai bat hartzen dute.
- Rotary Parallel eragiketaren muga axial baterako ezarpena. Pieza gordinak bakarrik erabakitzen du muturreko zein aurpegi geratzen den.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
