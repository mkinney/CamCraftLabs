+++
title = "Ur-zorrotada bidezko ebaketa"
description = "Waterjet Profile (ur-zorrotadako profila) eragiketa: ebakiaren zabalera, ebaketa-noranzkoa, sarrera- eta irteera-mugimenduak, material-zubiak, behar dituen ur-zorrotadako makina eta postprozesatzailea, eta gehien topatuko dituzun ukapenak."
weight = 7
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri hau **Ur-zorrotada bidezko profila** (profil-ebaketa) eragiketaren erreferentzia da; [eragiketen](@/guide/operations/_index.md) zinta-barrako **Waterjet** taldeko mota bakarra da. Fitxei buruz eta klik batek zer hautatzen duen jakiteko, ikusi orri hori; ukapen batek oro har zer esan nahi duen jakiteko, ikusi [Ukapen bat irakurtzea](@/guide/reference/refusals.md).

Luzerak mm-tan adierazten dira (hazbetetan, hazbeteko dokumentu batean), aitzinapenak mm/min-tan (in/min), eta denborak segundotan.

Urdinak eragiketaren desplazamendua erakusten du; laranja etenak hurbiltzea eta atzeratzea erakusten du; grisak pieza erakusten du. Eskema hauek ez dira sortutako NC ibilbideak, eta ez dute eskalarik.

## Makina, erreminta eta postprozesatzailea

**Ur-zorrotadako makina bat.** Waterjet Profile (profil-ebaketa) eragiketak ur-zorrotadako makina duen lotura bat behar du (ikusi [Makinak](@/guide/check-and-post/machines.md)).

**Tobera bat.** Erreminta **Waterjet nozzle** bat da, eta haren diametroa ebakiaren zabalera da. Beste erreminta mota bat ukatu egiten da ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width", hau da, ur-zorrotadako profilak ur-zorrotadako tobera bat muntatzen du, eta haren diametroa ebakiaren zabalera da).

**Ur-zorrotadako postprozesatzaile bat.** ISO ur-zorrotada urratzailerako postprozesatzaile generikoak (`waterjet-iso.cps`) ur-zorrotadako makinetarako bakarrik balio du. Zorrotada ireki eta itxi egiten du ingerada bakoitzerako, eta arkuak lerro zuzen gisa bidal ditzake G2/G3 gabeko kontrol baterako. Zorrotadarako kakorik (hook) ez duen postprozesatzaile batek ur-zorrotadako sekzio bat aurkitzen duenean, postprozesatzailearen abisuek izendatu egiten dute ("... does not define onJetOn / onJetOff - use a waterjet post").

## Ur-zorrotada bidezko profila

{{ <icon name="op-waterjet-profile" /> }} ![Zorrotadaren ibilbidearen goiko bista: hondakinean dagoen zulatze-puntutik abiatu, sarrera-arku batetik joan eta xaflaren kanpoko profila inguratzen du.](../../../operation-paths.svg#WaterjetProfile)

**Zertarako:** xafla lauetatik piezak ebakitzea: aldez aldeko ebaketa bat ingerada bakoitzeko, ebakiaren zabalera hondakin-aldera desplazatuta, hondakinean hasten diren sarrera-mugimenduak, eta pieza askatzen duen kanpo-ingeradaren aurretik ebakitako zuloak.

**Hautapenak:** ebaketa egin beharreko ingerada itxiak eta tarte irekiak, Geometry fitxan. Hautapenik gabe, modeloaren aldez aldeko siluetaren ebaketa egiten du.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Ebakiaren zabalera | Tobera: toberaren diametroa |
| Geometria | Konpentsazioa | In computer (desplazatutako ibilbidea); edo In control (G41/G42) |
| Geometria | Noranzkoa | Kanpoa CW, zuloak CCW; edo Alderantziz: kanpoa CCW, zuloak CW |
| Geometria | Segida irekiaren aldea | Erdiko lerroaren gainean |
| Geometria | Bidali arkuak zuzen gisa | desaktibatuta (lerroen perdoia 0.01 aktibatuta dagoenean) |
| Altuerak | Lasaiera (zorrotada itzalita) / Xaflaren goialdea / Xaflaren behealdea | loturatik |
| Iraganaldiak | Eutsi zubitxoekin | desaktibatuta |
| Lead in / Lead out | Sarrera- eta irteera-mugimenduaren forma | Arkua |
| Lead in / Lead out | Sarreraren luzera / Irteeraren luzera | 3 / 2 |
| Aitzinapenak | Ebaketa-aitzinapena | 100 |
| Aitzinapenak | Zulatze-denbora / Urratzailearen atzerapena | 1 / 0 |

**Ebakiaren zabalera.** Ibilbidea zorrotadaren erdigunea da: ebaketa-mugimendu bakoitza piezatik ebakiaren zabaleraren erdira dago, hondakinaren aldean. Aldez aldeko ebaketa bakarra egiten da xaflaren goialdean; ez dago sakonera-urratsik.

**Eusteko zubiak.** **Hold with tabs** aukerak **Tab width** zabalerako ebaki gabeko tarteak uzten ditu, pieza xaflan eusten dutenak. **Automatic tabs** aukerak zubi kopuru jakin bat, edo tarte bakoitzeko zubi bat, uniformeki banatzen du kanpo-ingerada bakoitzaren inguruan, izkina zorrotzetatik aparte. Tarte bat ezarrita, bi zubiren arteko ebaketa bat ere ez da tarte hori baino luzeagoa: zubi bat izkina batetik urrundu behar bada, CamCraft-ek beste zubi bat gehitzen du. Zubi-posizio bat bere X, Y puntutik hurbilen dagoen ingeradari dagokio. Ingeradaren gainidazketa batek bere puntutik hurbilen dagoen ingeradari bere zubi automatikoak ematen dizkio, edo bat ere ez. **Suppress an automatic tab** aukerak (Passes fitxa) zuk emandako puntu batetik hurbilen dagoen zubi automatikoa kentzen du, zubiaren zabalera gehi ebakiaren erradioaren barruan; beste zubiak beren lekuan geratzen dira. Zubi automatikorik izendatzen ez duen puntu bat, edo zubi bera izendatzen duten bi puntu, errefusatu egiten dira, izena aipatuz. MCP `edit_operation` komandoak `{"tabs": {"suppress": [[x, y]]}}` bidez ezartzen du zerrenda. **Automatic tabs start offset** aukerak (Passes fitxa) ingerada bakoitzaren lehen zubi automatikoa distantzia horretan mugitzen du haren ebaketan zehar, ertzik luzeenaren erditik; besteek jarraitu egiten diote, kopurua ez da aldatzen, eta desplazamenduak ingerada osoan bira egiten du. 0 balioak (lehenetsia) zubiak beti egon diren lekuan jartzen ditu. MCP `edit_operation` komandoak `{"tabs": {"start_offset": 10}}` bidez ezartzen du.

**Izkinetako begiztak eta gainebaketa.** [Plasma Profile](@/guide/operations/operations-plasma.md) eragiketan bezala, ebaketa adierazitako angelu batean edo handiagoan biratzen duen kanpo-izkina batek triangelu- edo arku-formako begizta bat izan dezake hondakinean, eta **gainebaketak** ingerada itxi bakoitza bere hasieratik harago ebakitzen du. MCP bidez ezartzen dira (`corner_loops` eta `overcut`), errefusatu egiten dira **In control** konpentsazioarekin, eta piezarekiko eta inguruko piezekiko egiaztatzen dira, ebakiaren zabalera kontuan hartuta. Lekurik ez duen begizta bat laburtu egiten da, edo errefusatu, izena aipatuz.

**Sarrerak eta irteerak.** Hasierako zulaketa hondakinean egiten da. Piezaren ondoan lekurik ez duen sarrera- edo irteera-mugimendua laburtu egiten da, eta zulo estu bat bere erdigunean zulatzen da.

**Aitzinapenak.** Adierazi materialaren eta xaflaren lodieraren ebaketa-datuak, toberaren errezetatik hartuta. Aitzinapen lehenetsia eta zulaketa-denbora abiapuntu seguru bat baino ez dira.

**Ohiko ukoak:** "waterjet profile: no contour to cut" (ur-zorrotadako profila: ez dago ebaketa egiteko ingeradarik); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (ur-zorrotadako profila: xaflaren behealdea bere goialdearen gainetik dago); "the kerf width must be a positive number (it is ...)" (ebakiaren zabalerak zenbaki positiboa izan behar du); "the cut feed must be a positive number (it is ...)" (ebaketa-aitzinapenak zenbaki positiboa izan behar du).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
