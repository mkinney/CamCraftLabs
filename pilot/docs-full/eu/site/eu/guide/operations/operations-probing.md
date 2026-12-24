+++
title = "Haztatzea"
description = "Haztagailu-eragiketa (Probe): zer aurkitzen duen, haren ezarpenak eta balio lehenetsiak, programan zer idazten duen eta haztagailuaren orratzaren (stylus) inguruko babesak."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri hau **Probe** eragiketaren erreferentzia da; [eragiketen](@/guide/operations/_index.md) zintako **Drilling** taldean dago. Fitxei berei eta klik batek zer hautatzen duen jakiteko, ikus orri hori; baztertze-mezu batek oro har zer esan nahi duen jakiteko, ikus [Baztertze-mezu bat irakurtzea](@/guide/reference/refusals.md).

Luzerak mm-tan daude (hazbetetan, hazbetetako dokumentu batean), eta aitzinapenak mm/min-tan (in/min).

Urdinak eragiketaren desplazamendua erakusten du; laranja etenak hurbiltzea eta atzeratzea erakusten du; grisak pieza erakusten du. Eskema hauek ez dira sortutako NC ibilbideak, eta ez dute eskalarik.

## Probe (haztagailua)

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Haztagailu baten bista: gainazal batera hurbiltzen, neurtzen eta atzera egiten.](../../../operation-paths.svg#Probe)

**Zertarako:** pieza makinan bertan neurtzeko, ardatz nagusian muntatutako ukipen-haztagailu batekin, eta bi hauetako bat egiteko: aurkitzen duenetik abiatuta piezaren zero-puntu gordetu bat (work offset) ezartzeko, edo pieza modeloarekin alderatuta egiaztatzeko. Ez du ezer ebakitzen eta ez du lehengairik kentzen.

**Erreminta.** Ukipen-haztagailu bat; beste edozer baztertu egiten da: "a probe operation mounts a touch probe, not a ...". Orratzaren (stylus) bolaren diametroa da erremintaren diametroa.

**Hautaketak.** Geometry fitxako elementu bakar batek abiarazten du eragiketa; hautaketak modua, noranzkoak eta espero den kontaktua idazten ditu, eta desegite bakar batek atzera egiten du:

- aurpegi laua: **Face** ukitze bat, aurpegiaren kanporanzko normalaren aurka;
- ertz zuzena: **Edge** ukitze bat ertzaren azpiko alboko aurpegian;
- izkina: **Outside corner** bat, X ukitze bat eta Y ukitze bat;
- pareta edo ertz-eraztun biribil bertikala: **Bore centre** edo **Boss centre**.

Zundak benetan ukitu ezin duena ukatu egiten da: "the picked face is not planar - a face touch needs a flat face"; "the picked face looks down - the stylus only descends in Z; probe it from a side"; "the picked face stands ... off X, Y and Z - a probe touches along an axis"; "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall".

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Aurkitu | Aurpegia (Ertza, Kanpoko izkina, Mandrinaketaren zentroa, Abatzaren zentroa, Abatz angeluzuzena / nerbioa, Hutsune angeluzuzena / arteka) |
| Geometria | Ukitzearen noranzkoa | -Z (izkina: X eta Y ukitze-noranzkoak, +Y Y-rako) |
| Geometria | Erradioa (mandrinaketa / abatza) | 10 |
| Geometria | Luzera X-n / Zabalera Y-n (laukizuzena) | 0 / 0 (0 balioak ardatz hori saltatzen du) |
| Geometria | Espero den kontaktua X / Y / Z | 0, 0, 0 (hautaketak ezartzen du) |
| Altuerak | Lasaiera (plano segurua) | 25 lehengaiaren goiko aldearen gainetik |
| Pasadak | Hurbiltze-lasaiera | 5 |
| Pasadak | Zundaketa-distantzia | 1 |
| Pasadak | Atzera-egitea | 1 |
| Pasadak | Ertzaren azpiko sakonera / Izkinatik barrurako tartea | 3 / 5 |
| Aitzinapenak | Bilaketa-aitzinapena / Neurketa-aitzinapena | 300 / 30 |
| Makina | Emaitza | Set G54 (Report and stop, Set G54 eta G59 artean) |
| Makina | Perdoia | 0.5 |

Ukitze bakoitza bilaketa azkar bat, atzera-egite bat eta neurketa-zundaketa motel berri bat da; zentroa aurkako paretetako ukitzeen batezbestekoa da. **Abatz angeluzuzen** bat (edo nerbio bat) kanpotik barrura ukitzen da, bi ukitze X-n zehar eta bi Y-n zehar; **hutsune angeluzuzen** batean (edo arteka batean) zentrotik sartzen da eta kanporantz ukitzen da. 0 neurriak bere ardatza saltatzen du; beraz, nerbio bat edo arteka bat ardatz bakarrean zundatzen da. Laukizuzen batek zundatutako ardatz bakoitzeko tamaina-errorea ere ematen du: bi aktibazioen arteko distantzia ken distantzia nominala (orratzaren bola ezeztatu egiten da). Balio positiboak elementua handiagoa dela adierazten du. Tamaina-errorearen berri ematen da soilik; **Tolerance** zentroari aplikatzen zaio. **Probe distance** espero den kontaktutik harako bilaketa-muga da, ez helmuga bat: zunda ukitzen duen lekuan gelditzen da, eta alarma ematen du ordurako ezer aktibatu ez bada.

**Zer idazten duen.** Postprozesadoreak ukitze bakoitza zundaketa-mugimendu (skip) gisa idazten du, atzera-egitea orratza aktibatu den lekutik abiatutako mugimendu inkremental gisa, eta ukitzeen arteko mugimenduak ustekabeko kontaktu batean gelditzen diren mugimendu babestu gisa. Ondoren emaitza dator: **Set G54..G59** aukerarekin, aurkitutako posizioa piezaren zero-puntu horretan idazten da; **Report and stop** aukerarekin ez da ezer ezartzen. Bi kasuetan, aurkitutako posizioa modelotik **Tolerance** balioa baino urrunago badago, programa mezu batekin gelditzen da, eta ezer aurkitzen ez duen ukitzeak alarma ematen du.

**Tormach (PathPilot) programa batek ematen dituen balioak.** Balio guztiak programaren unitatean daude (hazbeteak G20 programa batean, mm G21 programa batean). Balio bakoitzak `DEBUG` lerro bat du egoera-pantailan, unitatea adierazten duena; programa ez da horregatik gelditzen.

| Parametroa | Aurkitu | Balioa |
|---|---|---|
| `#190`, `#191` | modu guztiak | aurkitutako ardatz bakoitzaren desbideratzea, X, Y, Z ordenan: aurkitutako posizioa ken espero zen posizioa. Mandrinaketa edo abatz batek zentroaren errorea ematen du X-n (`#190`) eta Y-n (`#191`) |
| `#192` | Mandrinaketaren zentroa, Abatzaren zentroa, X-n eta Y-n zundatutako laukizuzena | X diametroaren (edo tamainaren) errorea: X ukitzeen artean neurtutako diametroa ken **Radius** balioaren bikoitza, edo laukizuzen baten kasuan neurtutako luzera ken **Length in X** |
| `#193` | Mandrinaketaren zentroa, Abatzaren zentroa, X-n eta Y-n zundatutako laukizuzena | Y diametroaren (edo tamainaren) errorea, gauza bera Y ukitzeen artean |

Diametro-errore positiboak adierazten du mandrinaketa edo abatza bere tamaina nominala baino handiagoa dela. Diametroa aurkako bi aktibazioen arteko distantzia da, gehi orratzaren bolaren diametroa (mandrinaketa) edo ken diametro hori (abatza). Bolaren diametroa zunda-erremintaren diametroa da. Diametro-errorearen berri ematen da soilik: ez zaio perdoirik aplikatzen, eta ez du inoiz piezaren zero-puntu bat aldatzen. Laukizuzen baten tamaina-errorea balio bera da bere aurkako bi ukitzeen artean, eta haren `DEBUG` lerroak ere `DIA ERROR` dio. Ardatz bakarrean zundatutako laukizuzen batek (nerbio bat edo arteka bat) aurkitutako ardatz bakarra du: haren desbideratzea `#190` da eta haren tamaina-errorea `#191` da.

Fanuc, Haas, Sinumerik, Mazak, Doosan DNM eta Tormach postprozesadoreek zundaketa idazten dute. Heidenhain eta Carvera postprozesadoreek zundaketa ukatzen dute. Zundaketa-mugimendu bat idatzi ezin duen postprozesadore-script bat ukatu egiten da, eta mezuak izenez aipatzen du ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). Tormach postprozesadoreak mandrinaketa, abatz eta laukizuzen baten tamaina-erroreen berri ematen du. Gainerako postprozesadoreek zentroa soilik ezartzen edo egiaztatzen dute.

**Babesak.**

- Orratzaren mugimendu bakoitza modeloarekin alderatzen da: espero den kontaktuaren aurretik edo ondoren, edozein lekutan, bolaren zentroa piezatik bolaren erradioa baino distantzia txikiagora iristen bada, orratza materialean zehar eramaten ari da; nahi gabeko ebaketa gisa markatzen da, eta postprozesatzea blokeatu egiten da. Zundaren gorputza modelatuta badago, orratzaren gainetik hori ere egiaztatzen da.
- 2 mm-tik gorako zundaketa-distantzia markatu egiten da ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**Ohiko ukapenak:** "the back-off must not exceed the approach clearance"; "probe feeds must be positive and the measuring feed no faster than the seek"; "an edge is probed along X or Y, not Z"; "a corner takes one X touch and one Y touch"; "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off"; "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)"; "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off"; "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach"; "the probe tolerance must be positive"; "the work offset to set must be one of G54..G59".

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
