+++
title = "Laser bidezko ebaketa"
description = "Laser Profile eragiketa: ebakiaren zabalera, ebaketaren noranzkoa, sarrera- eta irteera-mugimenduak, zubitxoak, potentzia, behar duen laser-ebakigailua eta topatzeko aukera gehien dituzun errefusatzeak."
weight = 8
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri hau **Laser bidezko profila** eragiketaren erreferentzia da; [eragiketen](@/guide/operations/_index.md) zintako **Laser** taldeko mota bakarra da. Fitxei eta klik batek zer hautatzen duen jakiteko, ikus orri hori; errefusatze batek oro har zer esan nahi duen jakiteko, ikus [Errefusatze bat irakurtzea](@/guide/reference/refusals.md).

Luzerak mm-tan daude (hazbetetan, hazbetetako dokumentu batean), aitzinapenak mm/min-tan (in/min), denborak segundotan eta potentzia laser-iturriaren maximoaren ehunekotan.

Urdinak eragiketaren mugimendua erakusten du; grisak, pieza. Eskema ez da sortutako NC ibilbide bat eta ez du eskalarik.

## Makina, erreminta eta postprozesatzailea

**Laser-ebakigailua.** Laser Profile eragiketak makina laser-ebakigailu bat duen lotura bat behar du (makina mota `laser`, ikus [Makinak](@/guide/check-and-post/machines.md)).

**Laser-burua.** Erreminta **Laser head** bat da, eta haren diametroa ebakiaren zabalera da. Hasierako katalogoak `LZ-KERF-020` du (0.2 mm-ko ebakiaren zabalera). Beste erreminta mota bat errefusatu egiten da ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Grbl 1.1 Laser postprozesatzailea.** Programarekin datorren `Grbl laser cutter (template)` makina-txantiloiak (**Laser cutting** makina modua) `Grbl 1.1 Laser` postprozesatzailea izendatzen du, eta hori da laser-ebakigailu batek jasotzen duen postprozesatzaile bakarra. Ebaketa bakoitzerako, hau idazten du: mugimendu azkar bat zulatze-punturaino, zulaketa bat potentzia konstantean (`M3`, zulatze-denborako `G4` geldialdi batekin; geldialdirik ez zulatze-denbora 0 denean), gero ebaketa potentzia dinamikoan (`M4`), eta `M5` hurrengo mugimendu azkarraren aurretik. S hitza potentzia da: potentzia osoa S1000 da, postprozesatzailearen `maxPower` aukera aldatzen ez baduzu. Programaren goiburuak exekutatu aurretik zenbakizko kontrolean `$32=1` (laser modua) eta `$30` balio horretan ezartzeko esaten dizu.

Postprozesatzaileak hauek errefusatzen ditu, izenez aipatuta: laser-potentziarik ez duen sekzio bat (fresaketa-, plasma- edo ur-zorrotada-ibilbide bat), laser-ebakigailua ez den makina bat, biraketa-abiadura bat, hozgarria, **In control** konpentsazioa (G41/G42), Z aldatzen duen ebaketa bat, ziklo finko bat eta adierazitako ibiltartetik kanpoko ebaketa bat. Laser-ebakigailu batean beste postprozesatzaile bat errefusatu egiten da, mezuan izendatuta. Pieza gordinaren simulazioak ez du laser bidezko material-kentzea ebaluatzen.

## Laser bidezko profila

{{ <icon name="op-laser-profile" /> }} ![Izpiaren goitiko bista: lehenik zuloa ebakitzen du, haren barruko zulaketa batetik, eta gero plakaren ingerada, hondakinean egindako zulaketa batetik.](../../../operation-paths.svg#LaserProfile)

**Zertarako:** piezak xafla lauetatik laser-izpi batekin ebakitzeko: aldez aldeko ebaketa bat ingerada bakoitzeko, ebakiaren zabalera hondakinaren alderantz konpentsatuta, hondakinean hasten diren sarrera-mugimenduak, eta zuloak pieza askatzen duen kanpo-ingerada baino lehen ebakita. Ebaketak [Waterjet Profile](@/guide/operations/operations-waterjet.md) eragiketaren arau berberak betetzen ditu.

**Hautapenak:** ebaki beharreko ingerada itxiak eta segida irekiak, Geometry fitxan. Hautapenik gabe, ereduaren aldez aldeko silueta ebakitzen du. Kokatutako DXF profil oso batek ere balio du iturburu gisa: bozetoaren kate guztiak haren kokapenaren arabera irakurtzen dira, ebakiaren zabalera hondakinaren aldean geratzen da (kanpo-ingeradatik kanpo, zulo baten barruan), eta zuloak ebakitzen dira lehenik. Baliozkoa ez den eraztun bat errefusatu egiten da, mezuan izendatuta. DXF profil baten hautatutako kateak oraindik errefusatu egiten dira, mezuan izendatuta.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Ebakiaren zabalera | Laser-burua: laser-buruaren diametroa |
| Geometria | Konpentsazioa | In computer (desplazatutako ibilbidea); edo In control (G41/G42) |
| Geometria | Noranzkoa | Kanpoa CW, zuloak CCW; edo Alderantziz: kanpoa CCW, zuloak CW |
| Geometria | Segida irekiaren aldea | Erdiko lerroaren gainean |
| Geometria | Bidali arkuak zuzen gisa | desaktibatuta (lerroen perdoia 0.01 aktibatuta dagoenean) |
| Altuerak | Lasaiera (izpia itzalita) / Xaflaren goialdea / Xaflaren behealdea | loturatik |
| Iraganaldiak | Eutsi zubitxoekin | desaktibatuta |
| Lead in / Lead out | Sarrera- eta irteera-mugimenduaren forma | Arkua |
| Lead in / Lead out | Sarreraren luzera / Irteeraren luzera | 2 / 1 |
| Aitzinapenak | Ebaketa-aitzinapena | 600 |
| Aitzinapenak | Potentzia | 50 % |
| Aitzinapenak | Zulatze-denbora | 0.5 |

**Ebakiaren zabalera.** Ibilbidea izpiaren erdigunea da: ebaketa-mugimendu bakoitza piezatik ebakiaren zabaleraren erdira dago, hondakinaren aldean. Aldez aldeko ebaketa bakarra egiten da xaflaren goialdean; ez dago sakonera-urratsik.

**Eusteko zubiak.** **Hold with tabs** aukerak **Tab width** zabalerako ebaki gabeko tarteak uzten ditu, pieza xaflan eusten dutenak. **Automatic tabs** aukerak zubi kopuru jakin bat, edo tarte bakoitzeko zubi bat, uniformeki banatzen du kanpo-ingerada bakoitzaren inguruan, izkina zorrotzetatik aparte. Tarte bat ezarrita, bi zubiren arteko ebaketa bat ere ez da tarte hori baino luzeagoa: zubi bat izkina batetik urrundu behar bada, CamCraft-ek beste zubi bat gehitzen du. Zubi-posizio bat bere X, Y puntutik hurbilen dagoen ingeradari dagokio. Ingeradaren gainidazketa batek bere puntutik hurbilen dagoen ingeradari bere zubi automatikoak ematen dizkio, edo bat ere ez. **Suppress an automatic tab** aukerak (Passes fitxa) zuk emandako puntu batetik hurbilen dagoen zubi automatikoa kentzen du, zubiaren zabalera gehi ebakiaren erradioaren barruan; beste zubiak beren lekuan geratzen dira. Zubi automatikorik izendatzen ez duen puntu bat, edo zubi bera izendatzen duten bi puntu, errefusatu egiten dira, izena aipatuz. MCP `edit_operation` komandoak `{"tabs": {"suppress": [[x, y]]}}` bidez ezartzen du zerrenda. **Automatic tabs start offset** aukerak (Passes fitxa) ingerada bakoitzaren lehen zubi automatikoa distantzia horretan mugitzen du haren ebaketan zehar, ertzik luzeenaren erditik; besteek jarraitu egiten diote, kopurua ez da aldatzen, eta desplazamenduak ingerada osoan bira egiten du. 0 balioak (lehenetsia) zubiak beti egon diren lekuan jartzen ditu. MCP `edit_operation` komandoak `{"tabs": {"start_offset": 10}}` bidez ezartzen du.

**Izkinetako begiztak eta gainebaketa.** [Plasma Profile](@/guide/operations/operations-plasma.md) eragiketan bezala, ebaketa adierazitako angelu batean edo handiagoan biratzen duen kanpo-izkina batek triangelu- edo arku-formako begizta bat izan dezake hondakinean, eta **gainebaketak** ingerada itxi bakoitza bere hasieratik harago ebakitzen du. MCP bidez ezartzen dira (`corner_loops` eta `overcut`), errefusatu egiten dira **In control** konpentsazioarekin, eta piezarekiko eta inguruko piezekiko egiaztatzen dira, ebakiaren zabalera kontuan hartuta. Lekurik ez duen begizta bat laburtu egiten da, edo errefusatu, izena aipatuz.

**Potentzia.** Potentzia iturriaren potentzia maximoaren ehuneko bat da: 0 baino handiagoa eta gehienez 100. Orriak tarte horretatik kanpoko potentzia adierazten du, eta komandoak errefusatu egiten du.

**Aitzinapenak.** Adierazi materialerako eta xaflaren lodierarako potentzia eta aitzinapena, iturriaren ebaketa-datuetatik hartuta. Balio lehenetsiak abiapuntu bat besterik ez dira.

**Ohiko errefusak:** "laser profile: no contour to cut" (laser-profila: ez dago ebaketa egiteko ingeradarik); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (laser-profila: potentziak positiboa izan behar du eta ezin du iturriaren maximoa gainditu); "laser profile: the kerf width must be a positive number (it is ...)" (laser-profila: ebakiaren zabalerak zenbaki positiboa izan behar du); "laser profile: the sheet's bottom (...) stands above its top (...)" (laser-profila: xaflaren beheko aldea goikoaren gainetik dago).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
