+++
title = "Ardatz anitzeko eragiketak"
description = "Atal bana ardatz anitzeko mota bakoitzerako: zertarako den, haren ezarpen nagusiak eta balio lehenetsiak, zer hautatzen duen, irismen- eta talka-egiaztapenak, eta aurkitzeko aukera gehien dituzun ukapenak."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri hau [eragiketen](@/guide/operations/_index.md) zintako **Multi-axis** taldeko moten erreferentzia da: 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough eta Multi-Axis Deburr. Fitxei beraiei eta klik batek zer hautatzen duen jakiteko, ikusi orri hori; ukapen batek oro har zer esan nahi duen jakiteko, ikusi [Ukapen bat irakurtzea](@/guide/reference/refusals.md).

Luzerak mm-tan daude (hazbetetan, hazbeteko dokumentu batean), aitzinapenak mm/min-tan (in/min), eta angeluak gradutan. Beheko balio lehenetsiak sortu berri den eragiketa batek hasieran dituenak dira: aitzinapena 1200, murgiltze-aitzinapena 300, aldeko fresaketa aktibatuta, lasaiera 25 pieza gordinaren goialdearen gainetik, goialdea modeloaren goialdean, behealdea modeloaren behealdean, iraganaldi-sakonera (stepdown) 5, iraganaldi-zabalera (stepover) 3 eta perdoia 0.05. Mota aldatu zaion eragiketa batek lehendik zituen zenbakiak gordetzen ditu; indexatutako (3+2) eragiketa batetik mota aldatzean, haren inklinazioa kendu egiten da.

Urdinak eragiketaren desplazamendua erakusten du; laranja etenak hurbiltzea eta atzeratzea erakusten du; grisak pieza erakusten du. Eskema hauek ez dira sortutako NC ibilbideak, eta ez dute eskalarik.

## Ardatz anitzeko mota guztiek partekatzen dutena

**Erreminta.** Beheko akabera- eta arbastaketa-motek punta esferikoko fresa (ball-nose) erreminta bat erabiltzen dute. Rotary Parallel, Rotary Flow eta Rotary Guided motek muturreko fresa laua edo fresaketa-erreminta torikoa (bull-nose) ere onartzen dute, baina horietako bat duen CNC programa ezin da oraindik postprozesatu (ikusi [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) eta [Rotary Guided](#rotary-guided)). Multi-Axis Deburr motak, aldiz, alakatzeko fresa bat erabiltzen du. Erreminta desegokia errefusatu egiten da, haren izena aipatuz.

**Posea: aurreranzko inklinazioa, alboko inklinazioa eta inklinazio maximoa.** Mota bakoitzak hiru angelu berberak ditu bere Passes fitxan. Balio lehenetsiak 0 / 0 / 90 dira, Multi-Axis Deburr motan izan ezik; horren inklinazio maximoa 30 gradutan hasten da:

| Ezarpena | Zer egiten duen |
|---|---|
| Erremintaren aurreranzko inklinazio-angelua | zeinuduna, aitzinapenaren norabidean: aurreranzko inklinazio positiboak erreminta aurrerantz makurtzen du aitzinapenarekin batera, gainazalaren normaletik abiatuta (ardatz birakari motetan, norabide erradialetik abiatuta). Balio negatiboak atzerantz makurtzen du, ebaketaren atzetik arrastaka: makinistek lag (atzerapena) deitzen diote horri |
| Alboko inklinazio-angelua | aitzinapenaren zeharka: balio positiboak ardatz nagusiaren muturra aitzinapen-norabidearen eskuinera makurtzen du, ardatz nagusitik ikusita; balio negatiboak ezkerrera makurtzen du |
| Inklinazio maximoa | ardatz nagusia normaletik zabal daitekeen konoa; gainazalak gehiago eskatzen duen lekuan, makurdura konoaren ertzean mugatzen da |

Proiektu-fitxategiak eta MCPk gordetako `lag_deg` izena mantentzen dute alboko inklinaziorako; beraz, proiektu eta script zaharrek beren balioei eusten diete. Multi-Axis Deburr desberdina da: haren aurreranzko inklinazioa eta **Tool lag angle** biak desplazamenduaren norabidean makurtzen dira, eta ibilian erreminta aurreranzko inklinazioa ken atzerapena (lag) adina makurtzen da ([Multi-Axis Deburr](#multi-axis-deburr)).

Bolaren zentroa ez da mugitzen erreminta makurtzen denean: poseak ardatz nagusia norantz begira dagoen erabakitzen du, ez ebaketa non egiten den. Bola-erremintako motek beren ebaketak modeloarekin egiaztatzen dituzte, ekortutako bola gisa, motaren perdoiaren barruan. Multi-Axis Deburr motak, aldiz, bere konoa, kirtena eta erreminta-etxea egiaztatzen ditu.

**Oinarrizko planaren oharrak.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf eta Multi-Axis Rough eragiketek lehenik ebaketa-puntuak planifikatzen dituzte, eta gero erremintaren jarrera ezartzen dute puntu horietan. Jarrera ezarritako ibilbideak plan horren oharrak gordetzen ditu, lehenengo eta ordena berean; horrela, ohar bat, hala nola ukatutako lagin bat edo ebaki gabeko saihets aldapatsu bat, egoera-lerroan eta eragiketan agertzen da, eta ez da galtzen erremintaren jarrera ezartzean.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour eta Multi-Axis Rough; lehenespenez desaktibatuta). Jarrera ezarritako erremintaren kirtenak pieza ukituko lukeen lekuan, ardatz nagusia inklinazio maximoaren konoaren barruko angelu libre hurbilenera inklinatzen da; posizioak ez dira inoiz mugitzen. Konoaren barruko angelu bakar bat ere libre ez badago, ibilbidearen sorkuntza gelditu egiten da: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (erremintaren kirtenak pieza ukitzen du, eta inklinazio maximoaren konoko jarrera bakar batek ere ez du saihesten: zabaldu konoa, laburtu erreminta edo desaktibatu kirtenaren saihestea). Etengailua desaktibatuta badago ere, ukitzen duen kirtena postprozesatzearen atarian egiten den egiaztapenak atzematen du.

**Jarrera-aldaketak airean egiten dira, materialetik kanpo.** Lasaiera-planoaren azpiko mugimenduen artean 30 gradutik gorako jarrera-aldaketa ukatu egiten da ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (jarrera-bira handiak airean egiten dira, inoiz ez ebaketa batean)); horren ordez, loturek atzera egin, biratu eta murgildu egiten dute.

**Makinak jarrera horretara iritsi behar du.** Mugimendu inklinatu batek inklinazio-ardatz birakariak dituen makina behar du. Makinaren egiaztapenak muntatutako makinak egin ezin duen mugimendu bakoitza ukatzen du, eta mezuan izendatu egiten du: "move ... tilts the tool; <machine> states no tilting rotary" (mugimenduak erreminta inklinatzen du; makinak ez du inklinazio-ardatz birakaririk adierazten), "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Ardatz birakari bakarra X-ren inguruan biratzen duen makina (4. ardatzeko mahaia) ardatz bakar horren arabera ebaluatzen da: "<machine>'s only rotary, A about X, cannot reach that pose". Barneko **Tilt-head 5-axis** makinak eutsi diezaieke jarrera horiei; VMC arruntak ezin du; beraz, postprozesatu ardatzaniztun lanak bere ardatz birakariak adierazten dituen makina batekin.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Erreminta-ardatz inklinatua duten ur-lerro iraganaldien bista.](../../../operation-paths.svg#Contour5D)

**Zertarako:** horma aldapatsuei ur-lerro eraztunekin akabera emateko, erreminta hormatik kanporantz inklinatuta. Aukeratu 3D Finish-en ur-lerroaren ordez, jarrera bertikalean erreminta-etxeak edo kirtenak horma sakon bat igurtziko lukeenean.

**Hautaketak:** bat ere ez; eredu osoa eraztunez inguratzen du.

Ereduaren kanpoaldetik bakarrik ibiltzen da. Bere Z bandak goitik irekita dagoen barruko horma batekin (zeharkako leiho bat, zulo bat edo hutsune bat) topo egiten duen lekuan, horma hori ebaki gabe utziko luke; beraz, maila ukatu egiten du, eta mezuan maila hori izendatzen du, irekiduraren Z eta X Y balioekin: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ..." (ereduaren kanpoaldetik bakarrik ibiltzen da, eta bandak barruko horma batekin topo egiten du). Eraman banda (Goiko Z eta Beheko Z) irekiduratik kanpora, edo mekanizatu barruko horma 2D Contour edo 2D Pocket batekin. Erreminta goitik sartu ezin den irekidura bat (behetik bakarrik irekitako hutsune bat) ez da ukatzen.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Goiko Z / Beheko Z | Goia lehen eraztunaren planoa da, Behea azken mailarena |
| Altuerak | Lasaieraren azpitiko jauzia (Atzeratze Z) | desaktibatuta |
| Iraganaldiak | Aurreranzko inklinazioa / alboko inklinazioa / inklinazio maximoa | 0 / 0 / 90 |
| Iraganaldiak | Saihestu kirtenaren talkak | desaktibatuta |
| Iraganaldiak | Gandorraren altuera | 0.05: mailak 2 x sqrt(erremintaren erradioa x gandorraren altuera) jaisten dira |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena / Aldeko fresaketa | 1200 / 300 / aktibatuta |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Erreminta-ardatz inklinatua duten gainazaleko iraganaldi paraleloen bista.](../../../operation-paths.svg#Parallel5D)

**Zertarako:** eremu irekiei, malda txikikoetatik ertainetara, erreminta inklinatuarekin sigi-saga akabera emateko. Aukeratu 3D Finish-en paraleloaren ordez, aurreranzko inklinazio-angeluak bola bere erdigune hiletik aldentzen duenean eremu lau samarretan.

**Hautaketak:** bat ere ez; eredu osoa estaltzen du.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Iraganaldiak | Iraganaldi-zabalera | Auto: gandorraren altueratik eta erremintatik abiatuta, gandorraren legearen arabera, bider maldaren kosinua |
| Iraganaldiak | Aurreranzko inklinazioa / alboko inklinazioa / inklinazio maximoa | 0 / 0 / 90 |
| Iraganaldiak | Saihestu kirtenaren talkak | desaktibatuta |
| Iraganaldiak | Gandorraren altuera | 0.05 |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena / Aldeko fresaketa | 1200 / 300 / aktibatuta |

Adierazitako iraganaldi-zabalera eremu lauko tartea da; malda batean, lurraren kosinuari jarraitzen dio.

5-Axis Parallel eragiketak hasiera-puntu bat eta irteera-puntu bat hartzen ditu. Ebaketa hasiera-puntutik hurbilen dagoen sigi-sagaren izkinan hasten da. Azken iraganaldia irteera-puntutik hurbilen dagoen izkinan amaitzen da. Izkina bat bera ere hurbil ez duen hautaketa ukatu egiten da, eta mezuak izendatu egiten du.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Gainazalaren norabideari jarraitzen dioten gainazal kurbatuko iraganaldien bista.](../../../operation-paths.svg#Flow5D)

**Zertarako:** 5-Axis Parallel eragiketaren lerroak, baina sigi-saga zuzen baten ordez gainazalaren beraren kurbadura txikieneko norabideari jarraituz. Aukeratu lerro zuzenek fluxua gurutzatzen duten eremu leunki lotu eta kurba zabalekoetan; eremu lauetan ebaketa iraganaldi zuzenetan egiten da. Ezarpenak eta balio lehenetsiak 5-Axis Parallel eragiketarenak dira; norabidea eredutik irakurtzen da, ez da ezartzen.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Hautatutako kate espazial bati jarraitzen dion erreminta inklinatuaren bista.](../../../operation-paths.svg#MultiAxisContour)

**Zertarako:** bola ereduaren hautatutako ertzetan zehar eramateko, edonon daudela ere, erreminta inklinatuarekin: 3D ertz batean zeharreko alaka edo trazatua. Aukeratu 2D Trace eragiketaren ordez, ertza plano bakar batean ez dagoenean.

**Hautaketak:** ertz-kate bat edo gehiago Geometria fitxan. Eragiketa berri batek ez du ebaketarik egiten kateak hautatu arte: "multi-axis contour needs at least one picked edge chain of two distinct points" (gutxienez bi puntu desberdineko ertz-kate hautatu bat behar da).

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Goiko Z / Beheko Z | mekanizazio-leihoa; handik kanpoko katea ukatu egiten da, inoiz ez da leihoaren mugetara laburtzen |
| Iraganaldiak | Aurreranzko inklinazioa / alboko inklinazioa / inklinazio maximoa | 0 / 0 / 90 |
| Iraganaldiak | Saihestu kirtenaren talkak | desaktibatuta |
| Iraganaldiak | Perdoia | 0.05 (egiaztatzeko marjina baino ez; ez du ezer sortzen) |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena / Aldeko fresaketa | 1200 / 300 / aktibatuta |

**Ohiko ukapenak:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (bola-muturreko erreminta behar du); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (zabaldu piezaren Z-ren goia edo behea, edo hautatu berriro); "multi-axis contour found no model to ride".

## Swarf

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Saihets erregelatu batean zeharreko iraganaldien bista, erreminta inklinatuarekin.](../../../operation-paths.svg#Swarf)

**Zertarako:** saihets erregelatuei (norabide batean zuzenak diren gainazalak, hala nola irteera-angeludun horma bat) zuzen sortzailean zeharreko iraganaldiekin akabera emateko. Aukeratu horma erregelatuetan; kurbadura bikoitzeko eremuak 5-Axis Parallel eragiketaren lana dira.

**Hautaketak:** bat ere ez; zuzen sortzailea eredutik irakurtzen da.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Goiko Z / Beheko Z | Goia lehen lerroaren planoa da, Behea azkenarena |
| Iraganaldiak | Iraganaldi-zabalera | Auto: gandorraren legearen arabera, zuzen sortzailearen zeharka |
| Iraganaldiak | Aurreranzko inklinazioa / alboko inklinazioa / inklinazio maximoa | 0 / 0 / 90 |
| Iraganaldiak | Gandorraren altuera | 0.05 |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena / Aldeko fresaketa | 1200 / 300 / aktibatuta |

![CamCraft-en bost ardatzeko swarf adibide ez-segurua, pala zilindriko batean zehar talka-ibilbide gorriak dituena](../../../images/guide/op-multiaxis-swarf.png)

**Adibide ez-segurua — ez postprozesatu eta ez mekanizatu.** `examples/guide-multiaxis.camproj` fitxategian, `Swarf1` eragiketak **1197 kirten-talka abisu** ditu (kirtenak edo erreminta-etxeak materiala zeharkatzen du), **19 ekortze-talka abisu** (erreminta-muntaketak materiala zeharkatzen du jarrera-aldaketa batean), **9 abisu mugimendu azkarra pieza gordinean sartzeagatik** (mugimendu azkarrak geratzen den materialean sartzen dira) eta **6 abisu mugimendu azkarrean pieza jotzeagatik** (erremintak pieza jotzen du mugimendu azkar batean). Ibilbide gorriek egoera ez-seguru hori erakusten dute; hau ez da egiaztatutako swarf errezeta bat. Postprozesatzaileak proiektua ukatzen du eta talka horiek izendatzen ditu. Ukapen hori zuzena da. Lotura hau erabili aurretik, kendu arbastuz oztopatzen duen materiala, eta hautatu piezatik libre geratzeko adinako irismena duen erreminta-muntaketa bat. Zuzendu aurreranzko inklinazioa edo alboko inklinazioa, edo zatitu eta berrorientatu iraganaldiak muntaketak saihetsa libratu ezin duen lekuan. Ezarri lasaiera- eta atzeratze-altuerak, mugimendu azkarrak eta jarrera-aldaketak geratzen den materialetik, piezatik eta pieza-euskarrietatik urrun egin daitezen. Sortu berriro erremintaren ibilbidea, eta, postprozesatu edo mekanizatu aurretik, egiaztatu zuzendutako eragiketak ez duela abisurik ez kirten-talkagatik, ez pieza gordineko mugimendu azkarragatik, ez ekortze-talkagatik, ez piezan nahi gabe egindako ebaketagatik (gouge). Pieza gordinaren simulazioak "not judged" (ebaluatu gabe) gisa ematen duen jarrera ezarritako programa bat ez da segurtasun-onespena; ikus [Egiaztapenak](@/guide/multi-axis/checks.md).

**Ohiko ukapenak:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (ez dago jarraitzeko zuzen sortzailerik: gainazal hau antzera kurbatzen da norabide guztietan; kurbadura bikoitzeko eremuak Parallel edo Scallop eragiketen lana dira); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (ereduaren zuzen sortzailea Z-n zehar doa: saihetsak ur-lerro eraztunei dagozkie, Contour eragiketaren lana); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (zuzen sortzailea biratu egiten da eremuan, eta iraganaldi zuzenen norabide bakar batek ere ez dio jarraitzen: zatitu aurpegi erregelatuak edo eman akabera Parallel eragiketarekin); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (sarea lodiegia da zuzen sortzailea inon ikusteko: findu ezazu edo eman akabera Parallel eragiketarekin).

Erreminta etzanda dagoela egiten den irteerako igoera bakoitza ekortutako erremintaren distantzia zehatz baten bidez frogatzen da. Zuzenean gora igo ezin den atzeratze azkar bat lehenik ukipen-normalean zehar aldentzen da.

## Advanced Swarf

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Saihets erregelatu batean zeharreko hurrenez hurreneko iraganaldi lodi eta finen bista.](../../../operation-paths.svg#AdvancedSwarf)

**Zertarako:** Swarf lodietik finera exekutatzeko. Arbastaketa-iraganaldi bakoitzak gandorraren altuera lau aldiz handiagoa onartzen du eta tartea bikoizten du; azken iraganaldiaren ebaketa adierazitako gandorraren altueraraino iristen da. Aukeratu Swarf eragiketaren ordez, iraganaldi bakar batek aldi berean gehiegi kenduko lukeenean.

Swarf eragiketaren ezarpen berak, gehi **Pass count** Iraganaldiak fitxan: 2 eragiketa berri batean, 1 eta 4 artean (panelak tarte horretara mugatzen du). Ukapenak Swarf eragiketaren berak dira.

## Rotary Contour

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Doitutako biraketa-ardatzaren inguruko eraztun-iraganaldien bista.](../../../operation-paths.svg#RotaryContour)

**Zertarako:** torneatutako pieza bati bere ardatzaren inguruko eraztunetan akabera emateko, erremintaren jarrera erradialetik abiatuta ezarrita. Ardatza eragiketaren **Rotation axis** balioak ematen du; halakorik ezean, muntatutako makinak; eta bestela, eredura egindako doikuntzak. Aukeratu bere ardatzaren gainean zutik dagoen pieza baterako; etzanda dagoen barra Rotary Parallel eragiketaren lana da. Rotary Contour eta Rotary Parallel eragiketen tresna-barrako ikonoek alde hori erakusten dute: piezaren Z ardatz bertikala eta piezaren X ardatz horizontala.

**Hautaketak:** bat ere ez.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Goiko Z / Beheko Z | doitutako ardatzean zeharreko estazioetara mapatuta: Goia ibilaldia hasten den lekuan, Behea amaitzen den lekuan |
| Altuerak | Lasaiera-erradioa | desaktibatuta; aktibatuta dagoen bitartean, erradioak ezartzen ditu mugimendu azkarrak eta loturak, eta Clearance Z eremuak ohar bat erakusten du. Mantendu Clearance Z piezaren gainetik: haren azpiko balio batek programa alda dezake. Top Z eta Bottom Z mantentzen dira: ardatzean zeharreko estazioak dira |
| Iraganaldiak | Aurreranzko inklinazioa / alboko inklinazioa / inklinazio maximoa | 0 / 0 / 90, norabide erradialarekiko |
| Iraganaldiak | Gandorraren altuera | 0.05: estazioak gandorraren legearen arabera banatzen dira |
| Lead in / Lead out | Lead in/out / Lead arc radius | None: murgiltze erradiala sartzeko eta altxatze erradiala irteteko (Tangential aukerak 2 mm-ko erradioa jartzen du hasieran) |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena / Aldeko fresaketa | 1200 / 300 / aktibatuta |

**Lead in / Lead out.** **Lead in/out** aukeran **Tangential** ezarrita, murgiltze erradial batez sartzen den iraganaldi bakoitza (Rotary Contour eragiketan, eraztun bakoitza) **Lead arc radius** balioaren zirkuluerdi batetik sartzen da piezara, hasieran iraganaldiaren ukitzaile dela. Altxatze erradial batez irteten den iraganaldi bakoitza ispiluko zirkuluerditik ateratzen da. Zirkulua iraganaldiak eta norabide erradialak osatzen duten planoan dago; beraz, murgiltzea piezatik bi erradiora gelditzen da. Erremintak orientazio bera mantentzen du sarrera- edo irteera-mugimendu osoan; beraz, ardatz birakaria ez da biratzen. Sarrera/irteera-mugimendu guztiak piezarekin egiaztatzen dira, iraganaldien bola-lasaieraren egiaztapen berarekin, eta atzeratze-erradioaren azpitik geratu behar dute. Rotary Parallel eragiketan **Stock to leave** balio bat dagoenean, egiaztapenak bola, kirtena eta erreminta-etxea balio horrekin handituta hartzen ditu; beraz, sarrera/irteera-mugimenduak ere soberakina errespetatzen du. Rotary Parallel eragiketan **Do not touch** elementuak daudenean, sarrera/irteera-mugimendu bakoitzak haien lasaiera ere errespetatu behar du. Erdian ebakitzen ez duen erreminta batekin, pieza gordinean murgilduko litzatekeen sarrera/irteera-mugimendua ez da idazten. Egiaztapen bat gainditzen ez duen sarrera/irteera-mugimendua kanpoan uzten da: iraganaldi horrek bere murgiltzea edo altxatzea mantentzen du, eta ohar batek iraganaldia eta arrazoia adierazten ditu. Oharrek idatzitako sarrera/irteera-mugimenduak ere zenbatzen dituzte. Erradiala ez den lotura-mugimendu batek ez du sarrera/irteera-mugimendurik hartzen, adibidez altuera erradialik gabeko pieza zutik baten lotura-mugimendu axialek. 0 baino handiagoa den zenbaki bat ez den erradioa errefusatu egiten da, eta mezuak izendatu egiten du. Rotary Parallel eragiketan, Tangential sarrera/irteera-mugimendua ere errefusatu egiten da, mezuak izendatuta, hondo laua duen fresa batekin edo fresaketa-erreminta toriko batekin ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none" (iraganaldiaren sarrera/irteera-mugimendua oraindik ez dago frogatuta erreminta lau edo toriko batentzat; ezarri none)), eta baita **Stepdown** balio batekin batera ere ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (sarrera/irteera-mugimendu ukitzailearen arkua piezarekin frogatzen da, ez iraganaldi-sakoneraren mailek uzten duten materialarekin; desaktibatu mugimendu ukitzailea, edo utzi iraganaldi-sakonera hutsik)): desaktibatu sarrera/irteera-mugimendua arbastatze-mailetarako, edo utzi iraganaldi-sakonera hutsik. **None** aukera sarrera/irteera-mugimendurik gabeko programa da, aldaketarik gabe.

**Resolved rotation axis.** **Passes** fitxan, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow eta Rotary Guided eragiketek **Resolved rotation axis** erakusten dute, bere iturburuarekin (**Stated by operation**, **Stated by machine** edo **Fitted from model**), baita **Axis point (setup frame)** eta **Axis direction** ere. Errenkadek uneko zirriborroa irakurtzen dute eta sorkuntzak erabiltzen duen ebazle bera erabiltzen dute. Ebazleak zuzenik eman ezin duenean, **Unavailable** agertzen da.

**Errefusatze ohikoak:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (modeloaren normalek ez dute biraketa-ardatz komunik; torneatutako pieza bat ardatz birakariko lana da; egin forma libreen akabera bost ardatzeko motekin); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (ardatz guztiak berdin egokitzen zaizkio modelo honi; alde guztietara berdin kurbatzen da; kupula-formako eremuak bost ardatzeko Contour edo Parallel lana dira); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (piezaren ardatza mahaiaren gainean etzanda dago; etzandako barra baten akabera harekiko luzetarako iraganaldiekin egiten da: Rotary Parallel).

**Biraketa-gorputza ez den pieza bat.** Adierazitako ardatz birakariaren zuzen batean (eragiketaren ardatza edo makinarena), Rotary Contour eragiketak pieza obalatu, lobulatu edo alde lauak dituen baten akabera egiten du eraztunekin. Estazio axial bakoitzean, bolak bira bat ematen dio piezari, norabide erradialean haren gainera jaitsita, eta ekortutako bolaren egiaztapenak mugimendu guztiak frogatzen ditu. Eraztun bat gelditu egiten da bola erradialak akabera egin ezin duen tokian: bolaren ekuatorean dagoen aurpegi bat, bola baino meheagoa den eremua, edo adierazitako kirtena edo erreminta-etxea piezatik 0.5 mm-ra baino hurbilago dagoenean. Ohar batek gelditze mota bakoitza adierazten du, bere estazio axialekin eta han geratzen den materialarekin. Egiaztatu funtzioak ez du falta den iraganaldirik jakinarazten; beraz, egin material horren akabera beste eragiketa batekin. Halako pieza batean, aurreranzko inklinazioa (lead), alboko inklinazioa, banda erradiala, hautatutako aurpegiak eta Do not touch elementuak errefusatu egiten dira, eta mezuak izendatu egiten ditu. Eraztun itxi bakoitzak A ardatza bira oso bat biratzen du noranzko berean; beraz, A-ren biraketa metatuz doa, eraztunez eraztun, eta hurrengo eragiketak askatzen du. Horrek ziklo-denbora kostatzen du: A-ren abiadura minutuko 360 gradukoa bada, eraztun bakoitzak gutxienez minutu bat behar du. Programaren oharrak bira-kopurua adierazten du.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Ardatz birakariko moten altuera-zilindroak

Biraketa-ardatzaren inguruko erradio bat den altuera 3D bistan ardatz horren inguruko zilindro garden gisa agertzen da. Bere altueraren kolorea du (Clearance, Retract, Top, Bottom), zirkulu bana mutur bakoitzean, luzetarako lerroak, betegarri argi bat eta izen-etiketa bat. Pieza gordina baino pixka bat lehenago hasten da eta haren ondoren pixka bat geroago amaitzen da. Pieza gordinik ez badago, modelo osoa hartzen du.

- Rotary Contour, Rotary Parallel eta Rotary Offset eragiketetan, zilindroa **erremintaren punta** doan tokian dago. Erradiorik gabeko altuera Z bat da, eta plano lau gisa agertzen da. **Clearance radius** aktibatuta dagoen bitartean, mugimendu azkarrek erradio hori erabiltzen dute, eta ez orrian haren gainean dagoen Clearance Z.
- Rotary Parallel eragiketan **Stock to leave** balio batekin, mugimendu azkarrak eta loturak zilindroa baino kanporago daude, soberakina adina. Adibidez, 0.5 mm uzteko balioarekin, 16.2 mm-ko Clearance zilindro batek 16.7 mm-an ditu mugimendu azkarrak.
- Rotary Flow eta Rotary Guided eragiketetan, zilindroa **bolaren zentroa** doan tokian dago. Izen-etiketak eta altueren legendak "(ball center)" (bolaren zentroa) adierazten dute.
- Rotary Contour eta Rotary Parallel eragiketetan, loturek bi erradioetatik txikienean egiten dute jauzi. Han Retract balioa Clearance baino gorago ezartzen baduzu, haren zilindroa Clearance erradioan agertzen da.
- Zilindroak balioari jarraitzen dio editatzen duzun bitartean. Altueren legendak "R" batekin ematen du balioa.
- Klik bat zilindroa zeharkatu eta piezara iristen da. Zilindroak ez du erremintaren ibilbiderik aldatzen.
- Bistak zilindrorik erakusten ez badu, ardatza edo erradioa ezin da irakurri. Adibidez, "Stock OD" aukerak pieza gordina behar du.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Barra batean zeharreko iraganaldien bista, ardatz birakariaren ondoz ondoko posizioetan.](../../../operation-paths.svg#RotaryParallel)

**Zertarako:** torneatutako barra baten akabera egiteko, haren doitutako ardatzean zeharreko iraganaldiekin, biraren inguruan banatuta. Aukeratu mahaiaren gainean etzanda dagoen barra baterako.

Ezarpenak Rotary Contour eragiketaren berdinak dira (Heights fitxako **Clearance radius** oharra barne), eta **Stepover** ere badago (Auto: gandorraren legearen arabera, biraren inguruan; adierazitako balioa biraren inguruko tartea da). Haren altuerak barraren ardatzaren inguruko erradio gisa irakurtzen dira. 3D bistak ezarritako erradioa zilindro garden gisa erakusten du (ikus [Altuera-zilindroak](#height-cylinders-of-the-rotary-kinds)).

**Erreminta.** Ball-nose erreminta bat (fresa esferikoa), hondo laua duen fresa bat edo fresaketa-erreminta toriko bat (bull-nose). Azken biek bolaren iraganaldiei jarraitzen diete, puntu bakoitza kanporantz mugituta, benetako ebakitzailea piezaren gainean bermatu arte.

> Hondo laua duen fresa edo fresaketa-erreminta toriko bat (bull-nose) duen programa bat **oraindik ezin da postprozesatu**. Egiaztapenak benetako ebakitzailearen nahi gabeko ebaketa (gouge) aurkitzen du, baina ez du neurtzen ebakitzaileak uzten duen materiala; beraz, postprozesatzea errefusatu egiten da. Erabili ball-nose erreminta bat ebaki nahi duzun pieza baterako (ebaketa egiteko).

Bi erreminta horiekin, eragiketak honako hauek errefusatzen ditu, eta mezuak izendatu egiten ditu:

- biribila ez den pieza bat;
- akaberarako uzten den material bat (stock to leave);
- **Do not touch** elementuak;
- aurreranzko edo atzeranzko inklinazio-angelu bat (lead edo lag);
- hautatutako aurpegiak;
- goiko edo beheko altuera erradial bat;
- modeloaren mutur batetik haratago jarraitzen duen pieza gordina;
- erdian ebaketa egiten ez duen erreminta bat, arrapala bidezko sarrera beharko lukeen kasuan.

Passes fitxako **Stock to leave** aukerak (mm, lehenetsia 0) soberakin erradial bat uzten du piezan, Rotary Flow eragiketan bezala (ikus han [Stock to leave](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Iraganaldi-sakonera Rotary Parallel eragiketan

Passes fitxako **Stepdown (radial)** aukerak (mm, lehenetsita hutsik) barraren arbastaketa mailaka egiten du, akabera ematen dioten iraganaldi berekin, Rotary Flow eragiketan bezala (ikus [Stepdown on Rotary Flow](#stepdown-on-rotary-flow) mailak, saltatzen diren materialik gabeko mugimenduak, lotura-zilindroak eta **Max passes** ezagutzeko). Hau da desberdina:

- Iraganaldiak behin bakarrik planifikatzen dira, eragiketaren **Stock to leave** balioarekin. Maila bakoitzak iraganaldi horiek biraketa-ardatzaren inguruko bere zilindrotik kanpo mantentzen ditu; beraz, maila bakoitza akaberako sigi-saga bera da, altxatuta pieza zilindroaren barruan dagoen tokietan.
- Materialik gabeko mugimenduak saltatzeko, pieza gordina loturaren pieza gordina inguratzen duen zilindrotzat hartzen da, ez posizioz posizio. Beraz, barra mailakatu baten gainean Rotary Flow eragiketan baino mugimendu gehiago egiten dira aitzinapenean materialik ebaki gabe, inoiz ez gutxiago. Aurreranzko edo atzeranzko inklinazio-angeluarekin (lead edo lag), goiko mailan dagoeneko ebaketa egin duten mugimenduak berriro egiten dira aitzinapenean.
- Maila bakoitza erradioan zehar sartzen da ebaketa egiten duen tarte bakoitzean. Beraz, iraganaldi-sakonerak erdian ebakitzen duen fresa esferikoa behar du: arrapala bidez sartu behar duen erreminta errefusatu egiten da, eta mezuak izendatu egiten du.
- Maila-eskailerak goiko muga loturaren pieza gordinetik hartzen du, eta behekoa piezatik. Heights fitxan adierazitako **Top** edo **Bottom** erradiala errefusatu egiten da, eta mezuak izendatu egiten du; Z bandak (Part Z-ren Top eta Bottom) barran zeharreko iraganaldiak mugatzen jarraitzen du. Hautatutako aurpegiek maila bakoitzaren ebaketa hautaketen gainean mantentzen dute.
- **Do not touch** elementuak iraganaldi bakarrarekin soilik saihesten dira. Edozein elementu duen iraganaldi-sakonera ukatu egiten da, eta mezuak elementua izendatzen du: kendu elementuak, edo utzi iraganaldi-sakonera hutsik. Errevoluzio-forma ez den piezak (biltze-iraganaldiak) ere ez du iraganaldi-sakonerarik onartzen.
- Maila bakoitza piezarekin alderatuta egiaztatzen da, planifikatutako bolarekin. Erradioarekiko zeharka begira dagoen horma baten ondoan (txabeta-bide baten alboa), atzera egitean horman sartu beharko lukeen maila ukatu egiten da, eta mezuak izendatzen du; ez da inoiz haren ebaketarik egiten.
- Hutsik utzita, lehengo programa bera sortzen da, eta proiektu-fitxategiak ez ditu gakoak idazten. MCP bidez, ezarri `stepdown` eta `max_passes`, `add_operation` edo `edit_operation` komandoaren `params` atalean. 0 baino handiagoa ez den iraganaldi-sakonera, 1 baino txikiagoa den Max passes balioa edo iraganaldi-sakonerarik gabeko Max passes balioa ukatu egiten da aplikatzean edo fitxategia irekitzean.

**Ohiko ukoak:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (pieza bere ardatzean zutik dago: zutik dagoen barra batean zeharreko iraganaldiak haren eraztunak dira); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (altuera barraren ardatzaren inguruko erradio gisa irakurtzen da, eta ez du piezaren erradioa gainditzen: igo ezazu); "Rotary Parallel: a stepdown needs the setup's stock ..." (iraganaldi-sakonerak loturaren pieza gordina behar du); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (goialdea pieza gordinaren erradiotik hartzen du, eta behealdea piezatik); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (tarte bakoitzean erradioan zehar sartzen da: erdian ebakitzen duen bola-erreminta behar du); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (maila gehiago behar dira iraganaldien gehienekoak onartzen dituenak baino: igo gehienekoa edo iraganaldi-sakonera); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (iraganaldi-sakonera ez da "Do not touch" elementuekin alderatzen: kendu itzazu eragiketa honetan, edo utzi iraganaldi-sakonera hutsik); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (iraganaldi-sakonerak bere ardatzaren inguruan biratzen den pieza baten maila erradialen ebaketa egiten du, eta pieza hau ez da errevoluziozkoa); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes parametroak iraganaldi-sakoneraren mailak mugatzen ditu: ezarri stepdown, edo garbitu max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (iraganaldiaren sarrera- edo irteera-mugimendua oraindik ez dago frogatuta erreminta lau edo torikoentzat: ezarri none) (gauza bera "a bull-nose tool" testuarekin); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (sarrera- edo irteera-mugimendu tangentzialaren arkua piezarekin alderatuta frogatzen da, ez mailek uzten duten materialarekin: desaktibatu, edo utzi iraganaldi-sakonera hutsik).

**Geometry > Boundary** ataleko **Do not touch** aukerak modeloaren aurpegiak edo ertz-kateak babesten ditu, 3D Finish akabera-eragiketan bezala (ikusi [Rotary Guided](#rotary-guided), iraganaldiak haietan nola gelditzen diren jakiteko).

## Rotary Offset

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Torneatutako pieza baten inguruan biltzen diren arbastatze-iraganaldien bista.](../../../operation-paths.svg#RotaryOffset)

**Zertarako:** torneatutako barra bat inguratuz arbastatzeko: maila bakoitzak sartze erradial bat kentzen du kanpoko azaletik, iraganaldiak barraren inguruan banatuta. Aukeratu Rotary Contour edo Rotary Parallel baino lehen arbastaketa egiteko.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Goiko Z / Beheko Z | doitutako ardatzean zeharreko estazioak; maila-eskailerak haien artean soilik egiten du arbastaketa |
| Altuerak | Lasaiera-erradioa | desaktibatuta; aktibatuta dagoen bitartean, Clearance Z errenkada ezkutatuta dago: Rotary Offset eragiketak ez du Clearance Z irakurtzen, eta haren balioa itzuli egiten da erradioa desaktibatzean. Top Z mantendu egiten da: ardatzean zeharreko estazio bat da |
| Altuerak | Iraganaldi-sakonera (erradiala) | 5 |
| Iraganaldiak | Iraganaldi-zabalera | 3, barraren inguruko arku-luzera garatuan |
| Iraganaldiak | Akaberarako uzten den materiala | 0 |
| Iraganaldiak | Estrategia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Iraganaldiak | Aurreranzko inklinazioa / alboko inklinazioa / inklinazio maximoa | 0 / 0 / 90 |
| Iraganaldiak | Perdoia | 0.05 (egiaztatzeko tolerantzia-tartea) |
| Lead in / Lead out | Sarrera | Plunge, erradioan behera (baita Ramp, Helix, Arc ere) |
| Lead in / Lead out | Maila-amaiera | Igoera zuzena (baita Arc ere) |

**Sarrera eta maila-amaiera.** **Entry** **Plunge** gisa ezarrita, maila bakoitza pieza gordinean erradioan behera murgilduz hasten da. **Ramp** eta **Helix** aukerekin, maila bakoitzera ebaketan zehar edo zulo baten inguruan jaisten da. Arrapala-angelua eta helizearen angelua benetako angeluak dira erremintaren puntan, maila bakoitzaren erradioan, ez xafla destolestuan; beraz, sarreraren zati bat ere ez da ezarritako angelua baino maldatsuagoa (bolaren zentroa, kanporago dagoenez, leunagoa da). Bere hari-neurriaren bidez ezarritako helizeak jaitsiera hori mantentzen du bira bakoitzean. Berezko angelurik ez duen Ramp sarrera sigi-sagan jaisten da, mailatik mailarako arrapala-angeluan. **Entry** **Plunge** gisa ezarrita, ez da ezer mapatzen: eraztun batean zehar arrapalan jaisten den Keep down maila-loturak mailatik mailarako arrapala-angelua mantentzen du, xafla destolestuan neurtuta. **Level end** **Arc** gisa ezarrita, maila bakoitza arku-laurden batekin amaitzen da, azken ebaketan zehar igotzen dena, igoera zuzen baten ordez. Haren erradioa arku-erradioa da, edo erremintaren diametroa, arku-erradiorik ezarri ez bada.

Sarrera bakoitzak eta irteera-mugimendu bakoitzak mailak garbitu duen eremuan kabitu behar du, lasaiera-erradioaren azpitik, eta jarrerak ezarrita dituen programan pieza ukitu gabe. Bat kabitzen ez bada, maila horrek murgiltzea edo igoera zuzena mantentzen du. Egoera-lerroak maila bere erradioaren bidez izendatzen du eta arrazoia ematen du, adibidez "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Sarrera edo irteera-mugimendu bat jarrerak ezarrita dituen programan piezara gehiegi hurbiltzen bada (bola, edo haren gaineko erreminta bere jarreran zehar, aurreranzko edo alboko edozein inklinaziorekin okertuta: haren ildaskak, kirtena eta erreminta-etxea beren diametroetan, edo erremintaren marraztutako lepoa eta erreminta-etxearen gorputz modelatua, halakorik badu), maila guztiek murgiltzea eta igoera zuzena erabiltzen dituzte, eta egoera-lerroak arrazoia adierazten du. Programa hori modu berean egiaztatzen da; hark ere huts egiten badu, eragiketa ukatu egiten da, bi arrazoiak emanda. **Level end: Arc** Rotary Offset eragiketan soilik dago erabilgarri. MCP bidez, eragiketaren `links.approach.level_exit_arc` parametroa da (`true` arkurako). Proiektu-fitxategiak arkua aktibatuta dagoenean soilik idazten du gako hau.

**Strategy** **Zigzag** gisa ezarrita, maila bakoitzak itxiera-eraztun batekin ematen die akabera bere hormei. Horrek errenkada-muturren arteko gandorrak kentzen ditu, gainazal lauetan eta errenkadekiko perpendikularrak diren beste horma batzuetan. Bira osoa inguratzen duen eraztunak josturaren ertz bikoiztuak saltatzen ditu; beraz, ez du jostura-lerro beraren ebaketa birritan egiten. Jostura inguratzen ez duen muga normal ixten da. Ikuskatu sortutako ibilbidea; honek ez ditu aldatzen beherago azaltzen diren Adaptive estrategiaren josturari buruzko ukoak.

Biltzeak pieza jostura batetik irekitzen du. Jostura-angelu bakar bat ere piezaren elementuak ukitu gabe igarotzen ez denean, adibidez STEP fitxategi bateko danbor mailakatu batean, azalean bildutako hutsune bat duena, biltzeak jostura-ebaketa zuzen egiten du kanpoko azaleko edo muturreko tapa bateko banda soil batean zehar, halako banda zabalenaren erdian, elementu guztietatik urrun. Elementu batek bira osoa egiten duenean, angelu guztiek harekin topo eginez, orduan bakarrik ukatzen da pieza.

**Ohiko ukoak:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (ardatz birakariaren biltzeak solido itxi bat behar du, baina sarea irekita dago: ertz batzuek alde bakarra mugatzen dute, zulo bat dago azalean); "at every angle the seam could take (a feature all the way round), ..." (josturak har dezakeen angelu guztietan, elementu batek bira osoa egiten duelako); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (torneatua ez den elementu batek, hala nola gainazal lau batek, txabeta-bide batek edo zeharkako zulo batek, biltzearen jostura gurutzatzen du); "the wrapped work has no radial extent to rough" (bildutako piezak ez du arbastatzeko hedadura erradialik); "the height window leaves no station of the work to rough" (altuera-tarteak ez du piezaren estaziorik uzten arbastatzeko).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Torneatutako errotore batean hautatutako bi ertz helikoidalen artean pixkanaka trantsizioa egiten duten fluxu-iraganaldien bista.](../../../operation-paths.svg#RotaryFlow)

**Zertarako:** torneatutako pieza bateko banda helikoidal baten akabera egiteko, hala nola torloju-errotore baten saihetsa edo arteka espiral bat, 4 ardatzeko etengabeko ardatz birakari batean. Iraganaldiek pixkanaka egiten dute trantsizioa hautatutako gida-ertz batetik hurrengora; beraz, iraganaldi bakoitzak helizeari jarraitzen dio. Aukeratu eraztunek (Rotary Contour) edo iraganaldi zuzenek (Rotary Parallel) banda angelu txarrean gurutzatzen dutenean.

**Hautapenak:** ertz-kate bat edo gehiago Geometry fitxan: bandaren ertzak. Ez dago Top Z edo Bottom Z balioik: hautatutako kateek mugatzen dute banda. Hautatutako kateak multzo ordenatu bakar gisa irakurtzen dira:

- Bi katek banda bakarra mekanizatzen dute haien artean.
- Hiru kate edo gehiagok banda bana mekanizatzen dute ondoz ondoko bikote bakoitzeko. Partekatutako muga-kate baten ebaketa behin egiten da, ez birritan.
- Kate helikoidal bakar batek bira osoa mekanizatzen du: haren bigarren ertza kate beraren hurrengo bira da.
- Bere bikotearen aurkako noranzkoan doan katea atzekoz aurrera ibiltzen da, eta oharrek hala adierazten dute. Ez duzu hautapenik alderantzikatu beharrik.

Rotary Flow eragiketak ukatu egiten du gida-multzoa edozein bi gida-kate elkartzen edo gurutzatzen badira, ez soilik ondoz ondokoak. Ukoak bi gidak eta gurutzatze-puntua izendatzen ditu.

**Rotation axis.** Ardatza adierazi egiten da, ez da doitu bakarrik egiten: eragiketaren ardatz propioa, bestela makinaren ardatz birakaria, piezaren zero-puntutik (work offset) igarotzen dena. Bietako bat ere ez badago, ardatza modeloari doitzen zaio, Rotary Contour eragiketan bezala.

Adierazitako ardatz batek ez du biraketa-formarik behar. Ingletean ebaketa duen zilindro batek (mutur bat elkarzut, bestea angeluan ebakia), torloju-errotore batek, pieza obalatu edo lobulatu batek eta D erako lautasuna duen pieza batek adierazitako lerroa hartzen dute, dela eragiketaren beraren ardatza, dela makinaren ardatz birakariaren lerroa. Ebaluatzaileak adierazitako lerroa bera irakurtzen du, eta inoiz ez birdoikuntza bat. Piezaren doikuntza fidagarri bat lerro berean dagoenean, adierazitako lerroa onartu egiten da. Doikuntza fidagarri bat beste lerro batean dagoenean, eragiketa errefusatu egiten da, mezu batekin: piezaren beraren doitutako ardatza izendatzen du eta pieza lerrokatzeko eskatzen dizu; adierazitako lerroa ez da inoiz isilean gainidazten. Biraketa fidagarririk ez duen pieza batek (forma librekoa) adierazitako lehen lerroa hartzen du. Muturreko elementu gutxi batzuk dituen biraketa-pieza batean, hala nola muturreko plano angeluduna duenean, iragazkiak onartu egiten du bat ez datozen aurpegien gutxiengoa. Bola pieza lobulatu baten haranetara iristen da, eta bola ekortuaren egiaztapenak oraindik ere igorritako mugimendu bakoitza aurpegitxo guztien aurka frogatzen du. Ardatz birakariko gainerako motek oraindik errefusatu egiten dute biraketa-forma ez den pieza bat.

**Mantendu ebaketa erremintaren puntatik kanpo.** Boladun fresa bat bere puntan ia ebaketa-abiadurarik gabe biratzen da, eta, beraz, ebaki beharrean igurtzi egiten du. Passes fitxako errenkada honek ebaketa erremintaren erdiko lerrotik kanpora eramaten du, lan bera egiten duten bi metodotako baten bidez. Aukeratu bat zabalgarrian; metodo horren errenkadak bakarrik agertzen dira azpian, makinan zer egiten duen dioen lerro batekin:

- **Off** (lehenetsia): erreminta ardatzaren gainean dago eta bere erdiko lerroarekin ebaketa egiten du.
- **Tilt the tool**: **Tool lead angle**, **Side tilt angle** eta **Max tilt** errenkadak. Erreminta norabide erradialetik aldentzen da angelu horien arabera; **Max tilt** inklinazioak ireki dezakeen konoa da, eta ez du beste ezer mugatzen. Bi ardatz birakari dituen makina batean, biak mugitzen dira inklinazioari eusteko. Ardatz birakari bakarra duen makina batean (4 ardatzeko mahai bat), aurreratze-angeluak erreminta ardatz birakari horren inguruan biratzen du, iraganaldi bakoitza ardatzaren inguruan biratzen den alderantz okertuz; ardatzean zehar doan iraganaldi bat, edo bi noranzkoetara biratzen dena (S kurbako gida bat), sortzean errefusatu egiten da eta mezuak izendatu egiten du, eta berdin alboko inklinazio bat ere, horrek erreminta ardatz birakarirantz okertzen baitu. Ardatz birakari bakarra ardatz nagusiaren C duen fresaketa-torneaketa zentro batean, C balioaren idazketak erreminta motorduna bere posizio erradialean mantentzen du, eta, beraz, edozein inklinazio sortzean errefusatu egiten da eta mezuak izendatu egiten du. Erremintak iraganaldiaren jarrera inklinatua airean hartzen du, piezaren gainean, eta jarrera horretan murgiltzen da.
- **Shift the tool**: **Lateral shift** errenkada. Erreminta zutik geratzen da, norabide erradialean, eta bola ardatzetik tarte horretara jartzen da alboan; beraz, bere alboak egiten du ebaketa, ez puntak: balio positiboa aurrealdea da (makinaren -Y, +X inguruko A ardatz batean), eta balio negatiboa atzealdea. Altuerek zati erradiala izaten jarraitzen dute. Desplazamendu batek adierazitako ardatz bat behar du (eragiketaren berarena, edo makinaren ardatz birakaria); doitutako ardatz batekin errefusatu egiten da, doitutako ardatz batek ez baitu ez aurrealderik ez atzealderik. Bola piezara iristeko handiegia den desplazamendu bat errefusatu egiten da eta mezuak izendatu egiten du.

Zabalgarrian metodoa aldatzeak ez du baliorik aldatzen: metodo zaharra programan geratzen da metodo berriaren balio bat ezarri arte, eta orduan baztertu egiten da. **Off** aukerak bi metodoak 0 balioan jartzen ditu; orria eragiketa horretan dagoen bitartean, metodo bat berriro aukeratzeak haren balioak itzultzen ditu. Inklinazio bat eta desplazamendu bat adierazten dituen proiektu batek (elkar baztertzen hasi aurretik gordea, edo MCP bidez ezarria) aukera konpondu beharrekotzat erakusten du, bi metodoen errenkadak irekita dituela, eta sortzeak errefusatu egiten du: "Rotary Flow: lead/side tilt and shift both set; pick one" (aurreratze-angelua/alboko inklinazioa eta desplazamendua, biak ezarrita; aukeratu bat). Ezarri bietako bat 0 balioan, edo aukeratu mantendu nahi duzun metodoa.

**Erreminta.** Punta esferikoko fresa, muturreko fresa laua edo fresaketa-erreminta torikoa (bull-nose). Azken biek bolaren fluxu-iraganaldiei jarraitzen diete: puntu bakoitza erremintaren ardatzean zehar kanporantz eramaten da, benetako ebakitzailea piezaren gainean pausatu arte. Aurpegi lau batean, erreminta zati lauarekiko elkarzut dago, bolaren jarreran bezala, eta mugimendu bakarrean zeharkatzen du.

> Hondo laua duen fresa edo fresaketa-erreminta toriko bat (bull-nose) duen programa bat **oraindik ezin da postprozesatu**. Egiaztapenak benetako ebakitzailearen nahi gabeko ebaketa (gouge) aurkitzen du, baina ez du neurtzen ebakitzaileak uzten duen materiala; beraz, postprozesatzea errefusatu egiten da. Erabili ball-nose erreminta bat ebaki nahi duzun pieza baterako (ebaketa egiteko).

Bi erreminta horiekin, eragiketak honako hauek errefusatzen ditu, eta mezuak izendatu egiten ditu:

- akaberarako uzten den material bat (stock to leave);
- iraganaldi-sakonera bat;
- iraganaldiaren sarrera edo irteera bat: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none";
- aurreranzko edo atzeranzko inklinazio-angelu bat (lead edo lag);
- alboko desplazamendu bat;
- **Spiral** eta **Spiral lap** lotura-estiloak (erabili **Lift**).

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera-erradioa | 25 pieza gordinaren goialdearen gainetik, ardatzaren inguruko bolaren zentroaren erradio gisa irakurrita; [zilindro](#height-cylinders-of-the-rotary-kinds) gisa erakusten da |
| Altuerak | Atzeratze-erradioa | desaktibatuta: loturak lasaiera-erradioan |
| Iraganaldiak | Biraketa-ardatza | makinari jarraitzen dio |
| Iraganaldiak | Mantendu ebaketa erremintaren puntatik kanpo | Off: bola ardatzaren gainean dago |
| Iraganaldiak | Akaberarako uzten den materiala | 0: bolak piezaren gainazalari jarraitzen dio, hura ukituz |
| Iraganaldiak | Iraganaldi-sakonera (erradiala) | Iraganaldi bat: sakonera osoa maila bakarrean (ikus [Iraganaldi-sakonera Rotary Flow eragiketan](#stepdown-on-rotary-flow)) |
| Iraganaldiak | Iraganaldi kopuru maximoa | Mugarik ez; iraganaldi-sakonera bat ezarri ondoren erakusten da |
| Iraganaldiak | Iraganaldi-zabalera | Auto: gandorraren legearen arabera; adierazitako balio bat bandaren kanporengo erradioko tartea da |
| Iraganaldiak | Lotura-estiloa | Lift |
| Iraganaldiak | Aurreratze-angelua / alboko inklinazioa / inklinazio maximoa (Tilt) | 0 / 0 / 90 |
| Iraganaldiak | Alboko desplazamendua (Shift) | 0 |
| Iraganaldiak | Gandorraren altuera | 0.05: iraganaldien artean onartzen den gandorra |
| Lead in / Lead out | Sarrera- eta irteera-mugimendu tangentziala | desaktibatuta: murgiltze erradiala iraganaldi bakoitzera eta altxatze erradiala handik; aktibatuta, erradio bat mm-tan (2 aktibatzean) |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena / Aldeko fresaketa | 1200 / 300 / aktibatuta |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Akaberarako uzten den materiala ardatz birakariko boladun eragiketa-motetan

Passes fitxako **Stock to leave** aukerak (mm, lehenespenez 0) materiala uzten du piezan geroko iraganaldi baterako. Berdina da Rotary Flow, Rotary Guided eta Rotary Parallel eragiketetan. Bolaren zentroa hainbeste urrunago geratzen da piezatik, gainazalaren normalean zehar: eragiketak `r + stock to leave` erradioko bola bat planifikatzen du piezaren gainean. Mutur aldapatsuetako geldiuneak, mutur meheetako geldiuneak eta bola ekortuaren babesak bola handiago horretarako kalkulatzen dira, eta, beraz, mugimendu bakoitzak soberakina mantentzen du. NC programak benetako bolaren punta adierazten du oraindik ere.

- Erabili bola handi batekin arbastaketa edo erdi-akabera egiteko, eta gero eman akabera mota berarekin eta bola txikiago batekin, 0 balioan.
- Verify funtzioak programa egiaztatzen du soberakinaz handitutako piezaren aurka. Soberakina ez da aurreko erremintak utzitako material gisa jakinarazten. Soberakinean sartzen den bola bat erremintak piezan nahi gabe egindako ebaketa da. Iraganaldien artean geratzen den gandorraren altuera benetako bolarentzat neurtzen da gainazal handituaren gainean, eta, beraz, gandorra benetako bolak uzten duena da.
- Iraganaldi-zabaleraren muga benetako bolarena da. 0 balioan benetako bolarentzat handiegia den iraganaldi-zabalera soberakin batekin ere errefusatzen da.
- 0 balioak lehengo programa bera ematen du, eta proiektu-fitxategiak ez du gakoa idazten.
- Balio negatibo bat errefusatu egiten da aplikatzen duzunean edo fitxategia irekitzen duzunean. Bola handituak tamaina finiturik ez izateko bezain handia den balio bat sortzen duzunean errefusatzen da.
- Notes atalak soberakina ematen du.
- Lasaiera- eta atzeratze-erradioak bolaren zentroaren erradioak dira, eta, beraz, ez dira aldatzen. Rotary Parallel eragiketan puntaren erradioak dira: orduan, abiadura handiko desplazamenduak eta loturak soberakina adina kanporago geratzen dira.
- Rotary Parallel eragiketan, adierazitako banda erradial batek ebaketa mugatzen du: iraganaldiak adierazitako Top R eta Bottom R artean geratzen dira soberakinarekin. Iraganaldi bat ezin bada bandan geratu, eragiketa errefusatu egiten da eta mugimendua izendatzen da. Rotary Guided eragiketan banda bolaren zentroaren erradiotan dago, eta, beraz, soberakinak ez du aldatzen.
- Hurrengo eragiketa adierazitako pieza gordinaren aurka ebaluatzen da, ez soberakindun iraganaldiak utzitako materialaren aurka. Hau segurua da, baina hurrengo eragiketak jakinaraz dezake lotura bat edo erreminta-etxe bat dagoeneko kenduta dagoen materialean dagoela.

<a id="stepdown-on-rotary-flow"></a>

### Iraganaldi-sakonera Rotary Flow eragiketan

Passes fitxako **Stepdown (radial)** aukerak (mm, lehenespenez hutsik) bandaren arbastaketa mailaka egiten du, akabera ematen dion fluxu-eredu berarekin. Maila bakoitza akabera-eredua da, biraketa-ardatzaren inguruko zilindro baten kanpoaldean mantenduta:

- Lehen mailaren zilindroa loturaren pieza gordinaren kanpo-erradioa baino iraganaldi-sakonera bat barrurago dago. Ondorengo maila bakoitzak iraganaldi-sakonera bat barrurago mantentzen du. Azken maila akabera-eredua bera da, eragiketaren beraren **Stock to leave** balioarekin (edo piezaren gainean, hori 0 denean).
- Pieza maila baten zilindroaren barruan dagoen lekuetan, maila horrek zilindroaren gainazalari jarraitzen dio. Pieza zilindrotik kanpora ateratzen den lekuetan, mailak piezaren gainazalari jarraitzen dio. Beraz, posizio bakoitzean, maila batek ere ez du ebakitzen goiko mailaren azpitik iraganaldi-sakonera bat baino gehiago, erradialki neurtuta. Hau goiko mailentzat estuegia den arteka batean ere betetzen da, baita diametro irekian ere.
- Maila bakoitza akaberarako uzten den materialaz handitutako piezaren aurka egiaztatzen da, Stock to leave aukeraren lege berarekin. Verify funtzioak pieza gordina mugimenduz mugimendu kentzen du, eta, beraz, maila bakoitzaren kirtena eta erreminta-etxea aurreko mailek utzitako materialaren aurka egiaztatzen dira.
- **Materialik gabeko mugimenduak saltatu egiten dira.** Erreminta osoa pieza gordinetik kanpo geratzen den mugimendu bat ez da aitzinamenduan egiten. Goiko maila batek dagoeneko ebaki duen mugimendu bat ere ez da berriro aitzinamenduan egiten. **Lift** lotura-estiloarekin, iraganaldia benetan ebaketa egiten duten tarteetan egiten da. Bi tarteren artean, erreminta lotura-zilindroraino atzeratzen da, pieza angelu finko batera biratzen da eta erreminta murgildu egiten da, bi iraganaldiren artean bezala. Ezer ebakitzen ez duen maila bat kendu egiten da.
  - Pieza gordina ardatzaren inguruan irakurtzen da, posizioz posizio: barra mailakatu bat, edo aurreko arbastaketa batek arteka edo alde lau bat utzi dion barra bat, den bezala irakurtzen da, ez inguruko zilindro gisa. Pieza gordinaren sarearen aurpegitxo bakoitza bere izkina kanporenean zenbatzen da, barra biribil baten sarea korda-poligono bat delako eta benetako barra izkinetaraino iristen delako. Beraz, prisma formako edo sei aldeko pieza gordin baten alde lauak beren izkinen mailan zenbatzen dira beren zabalera osoan.
  - Probak erreminta osoa irakurtzen du mugimenduan zehar: bola, ildaskak, kirtena eta erreminta-etxea (erreminta-liburutegiak adierazten dituen bezala; erreminta-etxearen gainetik ezer ez). Aurreranzko inklinazioarekin (lead) edo alboko inklinazioarekin, erreminta norabide erradialetik okertzen da, eta koska baxu baten gainetik egindako mugimendu batek oraindik ere ildaskak edo kirtena ondoko koska altu batean sar ditzake. Mugimendu horretan ebaketa egiten da.
  - Aurreranzko inklinaziorik (lead) eta alboko inklinaziorik gabe, mugimendu bat gaineko mailaren berea da haren bi bola-zentroak maila horren zilindrotik kanpo daudenean. Aurreranzko inklinazioarekin edo alboko inklinazioarekin, jarrera desplazamenduaren araberakoa da; beraz, mugimendu bat gaineko mailaren beretzat hartzen da soilik gaineko maila batek mugimendu bera-bera egin zuenean: punta berak eta erremintaren jarrera berak.
  - Pieza gordinaren sareak itxia izan behar du. Itxia ez bada, iraganaldi-sakonerak haren inguruko zilindroa irakurtzen du, eta Notes atalak hala adierazten du.
  - Lotura bereko aurreko fresaketa-eragiketek kendutakoa ere airea da: indexatutako (3+2) arbastaketa bat, ardatz birakariko arbastaketa bat edo 3 ardatzeko bat, fresa solido batekin, fresaketa-erreminta toriko batekin edo fresa esferiko batekin. Notes atalak adierazten du zenbat eragiketa irakurri diren. Erreminta horiek ziur ebaki dutena baino ez da zenbatzen, haien ibilbideen barrualderantz milimetro-ehunen batzuk. Zalantzarik dagoenean, mugimenduan ebaketa egiten da.
  - Erreminta bat haren zenbakien arabera irakurtzen da (diametroa, izkinako erradioa, ebaketa-zatiaren luzera), ez marraztutako ebakitzaile-forma baten arabera.
  - Ez dira irakurtzen zulo-zikloak, torneaketa, plaka trukagarriko ebakitzaileak, desgaitutako eragiketak, eredu-karpeta bateko kideak eta kontrolean konpentsazioa duten ibilbideak. Oraindik sortu ez den eragiketa bat ere ez da irakurtzen. Eredu-karpeta batean dagoen iraganaldi-sakonera batek ez du aurreko eragiketarik irakurtzen.
  - Ez da ezer irakurtzen programak kontrolari ibilbidea leuntzen edo nahasten uzten dionean: **Smoothing** aktibatuta lotura aktiboaren edo iraganaldi-sakoneraren beraren loturaren postprozesatzaile-aukeretan (aurreko eragiketa edozein motatakoa dela ere); Fanuc, AI contour control erabiltzen duena; LinuxCNC, G64 P ibilbide-kontrolarekin (lehenetsia); Tormach PathPilot, Mach3, Mach4 eta TinyG, horien goiburuek beti G64 idazten baitute; postprozesatzailearen script-fitxategi bat, edo hemen izendatu gabeko postprozesatzaile bat, edo produktuarekin datorren postprozesatzaile baten kopia editatua. Iraganaldi-sakonerak aurreko ebaketak irakur ditzan, erabili LinuxCNC G61 ibilbide-kontrolarekin, edo nahasketa-hitzik idazten ez duen postprozesatzaile bat.
  - Posprozesatzean bakarrik aukeratutako postprozesatzailea edo postprozesatzaile-aukerak (script baten `cam.post`, edo komando-lerroko `--cps` eta `--post-option`) orduan egiaztatzen dira. Ibilbidea nahasten badute eta iraganaldi-sakonerak aurreko ebaketak irakurri baditu, posprozesatzea baztertu egiten da eta mezuak iraganaldi-sakonera izendatzen du. Hautatu postprozesatzaile hori eta aukera horiek loturarako, eta sortu berriro iraganaldi-sakonera: orduan aire horretan ere ebaketa egiten du.
  - Lan-offset bat ezartzen duen haztagailu-neurketa baten aurretik egindako ebaketa bakar bat ere ez da irakurtzen: haztagailuak erreferentzia-sistema mugitzen du. Desgaitutako haztagailu-neurketa bat ez da posprozesatzen eta ez du ezer mugitzen.
  - Erremintaren luzera- eta higadura-konpentsazioak, eta kontrolak bere ezarpenen arabera aplikatzen duen leuntzea, operadoreak ezarritako moduan daudela jotzen da, beste edozein eragiketatan bezala. Lehenespenez leuntzen duen kontrol batean (adibidez, G187 lehenespenez aktibatuta duen Haas batean, edo AI contour control parametro bidez ezarrita duen Fanuc batean), desaktibatu hori, edo ez erabili iraganaldi-sakonerarik aurreko eragiketen ondoren.
  - Bolaren ildaskak irits daitezkeen baino sakonago dagoen airea ez da saltatzen.
  - Aurreko eragiketa bat aldatzen denean, programan lekuz mugitzen denean edo desgaitzen denean, edo postprozesatzailea, haren aukerak edo **Smoothing** aldatzen direnean, iraganaldi-sakonera zaharkituta geratzen da: sortu berriro.
  - Aurreko eragiketek ebaketa egiteko ezer utzi ez badute, iraganaldi-sakonera haiek ezer ebaki ez balute bezala planifikatzen da, eta Notes atalak hala adierazten du.
- Lotura- eta lasaiera-zilindroak igo egiten dira, beharrezkoa denean, bolak pieza gordina libratzeko. Notes atalak adierazten du noiz igotzen diren.
- **Max passes** aukerak maila kopurua mugatzen du. Maila gehiago behar dituen pieza gordin bat baztertu egiten da; inoiz ez da maila gutxiagotan ebaketa egiten. Iraganaldi-sakonera batekin bakarrik ezar daiteke: iraganaldi-sakonera berriro iraganaldi bakarrera itzultzeak ezabatu egiten du.
- Notes atalak iraganaldi-sakonera, mailak eta haien zilindroak, maila bakoitzean saltatutako mugimenduak eta baztertutako mailak ematen ditu.
- Hutsik utzita, lehengo programa bera ematen du, eta proiektu-fitxategiak ez ditu gakoak idazten. MCP bidez, ezarri `stepdown` eta `max_passes` honako hauen `params` atalean: `add_operation` edo `edit_operation`.
- **Espiral motako lotura-estiloarekin** maila bakoitza espiral osoa da, mailaren zilindrotik kanpo mantendua, eta erreminta ez da altxatzen maila baten barruan. Azken maila akaberako espirala bera da. Bi mailaren artean erreminta lasaiera-zilindrora irteten da, indexatu egiten du eta murgiltze-aitzinapenean murgiltzen da.
  - Airea maila bateko lehen ebaketaren aurretik eta azken ebaketaren ondoren bakarrik saltatzen da. Bien artean erreminta behean geratzen da ebaketa-aitzinapenean, baita gaineko mailak eremua jada akabatu duen lekuan ere. Notes atalak adierazten du maila bakoitzeko zenbat mugimendu, eta zenbat milimetro, egiten diren aitzinapenean materialik geratzen ez den lekuan.
  - **Lift** aukerak aire hori saltatzen du, baina hutsune bakoitzean atzera egiten du eta murgildu egiten da. Pieza gordin biribil bateko barra biribil batean oso gutxi dago saltatzeko, edo ezer ez, eta espirala programa laburragoa da. Pieza gordin biribil bateko obalo batean edo aurpegi lau batean, maila sakonek bira bakoitzaren zati batean bakarrik egiten dute ebaketa, eta espirala aitzinapenean ibiltzen da gainerako guztian.
  - Maila guztiek noranzko berean biratzen dute ardatz birakaria; beraz, ardatzaren angelua handituz doa mailaz maila.
  - Espirala horma batean behera erradialki murgiltzen den lekuetan, eraztun-arteka batean sartzean adibidez, maila bakoitza leku berean gainekoa baino sakonago murgiltzen da, eta sakonago dagoen bola batek angelu zabalagoa ekortzen du. Han bolaren alboak iraganaldi-sakonera bat baino material gehiago aurki dezake, horman zeharreko zerrenda mehe batean, eta haren erdialdeak pixka bat gehiago. 2.5 mm-ko bola batekin 1 mm-ko iraganaldi-sakoneraz ebakitako 3 mm-ko arteka batean, gehienez 1.06 mm neurtu genituen erdialdean eta 2.56 mm alboan **Spiral** aukerarekin, eta 1.13 mm eta 2.68 mm **Spiral lap** aukerarekin. Murgiltzen den maila bakoitzak abisu bat ematen du: eragiketak **Review** erakusten du, haren orriak eta Issues zerrendak maila izendatzen dute, eta posprozesatzea ez da blokeatzen. Abisuak erremintaren ibilbidea bakarrik irakurtzen du, ez murgiltzearen ondoko materiala; beraz, zuhurra da: alboa iraganaldi-sakonera baten barruan geratzen den maila bat ere izenda dezake. Erabili **Lift** karga horrek garrantzia duen lekuetan: haren iraganaldiak ez dira murgiltzen.
- Iraganaldi-sakonera batek loturaren pieza gordina behar du. 0 baino handiagoa ez den iraganaldi-sakonera bat, 1 baino txikiagoa den Max passes balio bat, edo iraganaldi-sakonerarik gabeko Max passes balio bat baztertu egiten da, aplikatzean edo fitxategia irekitzean.

**Iraganaldi-sakoneraren mugak.**

- Mailek banda barruan bakarrik egiten dute ebaketa. Pieza osoa inguratzen ez duen banda baten ondoko materiala altuera osoan geratzen da. Maila sakon bateko kirtenak edo erreminta-etxeak horma hori jo dezake. Orduan Verify (egiaztatu) funtzioak kirtenaren edo erreminta-etxearen talka jakinarazten du eta posprozesatzea blokeatzen du. Erabili pieza gordina estaltzen duen banda bat edo ildaska luzeagoak, edo egin lehenik gainerakoaren arbastaketa.
- Iraganaldi-sakonerak maila bakoitzaren sakonera erradiala mugatzen du. Iraganaldiaren zeharka inklinatuta dagoen horma batean, bolak alboetara ere ebaketa egiten du, edozein akabera-iraganalditan bezala. Ebaketa-karga ez da egiaztatzen.
- Akabera-iraganaldiak frogatu ezin duen aurreranzko inklinazio (lead) edo alboko inklinazio bat maila guztietan baztertzen da, eta mezuak izendatu egiten du.

**Lotura-estiloa.** **Lift** aukerak, lehenetsiak, iraganaldi bakoitza lotura-zilindrora atzeratzen du eta alboko urratsa egiten du. **Spiral** aukerak erreminta ebaketan mantentzen du. Banda oso batean, non bi ertzak iraganaldi-zabaleraren barruan elkartzen diren begizta itxiak diren, banda espiral jarraitu bakarra da: lehen ertzetik sartzen da, noranzko bakarrean biratzen du, bira bakoitzean iraganaldi-zabalera bat aurreratzen du eta bigarren ertzetik irteten da. Ez dago josturarik, ez lotura-mugimendurik, ez bide luzetik egindako birarik; beraz, ez da zerrenda mehe bat ere ebaki gabe geratzen josturan. Ertz-pare ireki batean, **Spiral** aukerak bandaren gainazala arrapalan zeharkatzen du, bira bakoitzean iraganaldi-zabalera bat; gainazalak zeharkatze hori segurua dela frogatu ezin duen lekuan, **Lift** aukeraren jauzia erabiltzen da. **Spiral lap** aukerak bira-eta-arrapala eredu hori mantentzen du, baita banda oso batean ere. Banda ibiltarte mugatua duen C ardatz batean biratzen denean, bi espiral-estiloak baztertu egiten dira, eta mezuak izendatu egiten ditu: ez dute atzeratze-loturarik, C ardatzak metatutako birak atzera biratuz desegiteko. Erabili han **Lift**, edo C ardatzak mugarik gabe biratzen duen makina bat.

**Tangential lead.** Lead in / Lead out fitxak Rotary Guided eragiketaren sarrera- eta irteera-mugimendu bera du. Mugimendu hori aktibatuta, erreminta ez da gehiago zuzen murgiltzen iraganaldi bakoitzaren hasieran, eta ez da zuzen altxatzen haren amaieran, marka horiek akabatutako bandan geratuko bailirateke. Adierazitako erradioko zirkulu-erdi batetik sartzen da, iraganaldia haren noranzkoan mugitzen ari dela elkartzen duena, eta ispilu-irudiko zirkulu-erditik irteten da. Zirkulua iraganaldiak eta ardatzetik datorren erradialak osatzen duten planoan dago, eta erremintak bere jarrera mantentzen du zirkulu horretan zehar: ardatz birakaria ez da biratzen sarrera edo irteera batean. Aurreranzko edo atzeranzko inklinazio-angelua edo alboko desplazamendua dagoenean, sarrerak eta irteerak ere jarrera hori mantentzen dute. Sarrera edo irteera erreminta altxatzen den leku guztietan erabiltzen da: lehen iraganaldira sartzean, **Lift** lotura duten iraganaldien artean, banden artean eta azken iraganalditik irtetean. Ebaketan geratzen den **Spiral** lotura batek ez du sarrerarik ez irteerarik hartzen: espiralak sarrera bakar bat du hartara sartzeko eta irteera bakar bat handik irteteko. **Spiral** lotura bat **Lift** jauzira itzultzen den lekuan, jauzi horrek hartzen ditu sarrera eta irteera. Sarrera eta irteera bakoitza idatzi aurretik egiaztatzen da, Rotary Guided eragiketarenak bezala: atzeratze-erradioaren (edo lasaiera-erradioaren) azpitik geratu behar du, eta erremintaren zati batek ere - bolak, ildaskek, kirtenak eta erreminta-etxeak, bakoitza bere diametroarekin eta bere mutur lauarekin - ezin du pieza ukitu murgiltzean edo altxatzean, zirkulu-erdian, edo makurtutako erreminta baten airean egindako biraketan, inon ere. Sarrerak eta irteerak ereduarekin alderatuta egiaztatzen dira, ez pieza gordinarekin. Egiaztapena gainditzen ez duen sarrera edo irteera kanpoan uzten da: iraganaldi horrek bere murgiltzea edo altxatzea mantentzen du, eta oharrek iraganaldia (1. bandako 3. iraganaldia) eta arrazoia adierazten dituzte. Azken oharrak idatzitako sarrerak eta irteerak zenbatzen ditu. 0 baino handiagoa ez den erradioa errefusatu egiten da, eta mezuak izendatu egiten du. Sarrera eta irteera oraindik ezin dira konbinatu 0 baino handiagoa den **Stepdown** edo **Stock to leave** batekin: bakoitza errefusatu egiten da, eta mezuak izendatu egiten du ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), maila baten sarrera eta irteera oraindik ez baitira egiaztatzen goiko mailak uzten duen materialarekin, eta soberakina duen sarrera edo irteera oraindik ez baitago hasieratik amaierara frogatuta eragiketa osoan. Desaktibatu sarrera eta irteera iraganaldi horietarako.

**Ohiko errefusatzeak:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (gutxienez gida-kate bat hautatu behar da, eta ez da bat ere hautatu: hautatu ertz helikoidal bat bira oso baterako, edo banda mugatzen duten bi ertzak); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (kateen arteko bandak aurkako noranzkoetan aurreratzen dira: hautatu gida-kateak gainazalean zehar banden hurrenkeran); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (lasaiera-altuera bolaren zentroaren erradio gisa irakurtzen da adierazitako ardatzaren inguruan: igo ezazu); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (punta esferikoko fresa, muturreko fresa laua edo fresaketa-erreminta torikoa behar da); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (muturreko fresa lauarekin: hori ez dago oraindik frogatuta erreminta lau edo toriko baterako); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (N mugimenduak erreminta biratzen du kontrolagailuaren letrek jarraitzen ez duten ibilbide batetik: biratu pieza X-ren inguruan, edo erabili punta esferikoko erreminta) (Y-ren inguruan biratutako pieza batean erreminta lau edo toriko bat, erremintaren bira batek `B` 180 gradutik pasaraziko lukeenean); "Rotary Flow: a stepdown needs the setup's stock ..." (iraganaldi-sakonerak loturaren pieza gordina behar du); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (N maila behar dira, baina iraganaldi kopuru maximoa M da: igo iraganaldi kopuru maximoa edo iraganaldi-sakonera); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes parametroak iraganaldi-sakoneraren mailak mugatzen ditu: ezarri stepdown, edo hustu max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (iraganaldi-sakoneraren maila batek ezin du hemen espirala bere hondotik kanpo mantendu, kurbak biraketa-ardatza gurutzatzen baitu: erabili Lift lotura-estiloa, edo utzi iraganaldi-sakonera hutsik).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Tornatutako barra baten luzeran doazen iraganaldien bista; iraganaldi bakoitza hura gidatzen duen hautatutako gida-ertzaren antzera okertuta dago.](../../../operation-paths.svg#RotaryGuided)

**Zertarako:** 4 ardatzeko ardatz birakari jarraitu batean pieza bihurritu edo ildaskadun bat akabera emateko, hala nola barauts helikoidal baten pieza gordina, barra bihurritu bat edo hari-aurrerapena aldatzen den torloju bat, piezaren luzeran doazen iraganaldiekin. Iraganaldi bakoitzak hautatutako giden bihurdurari jarraitzen dio; beraz, erremintak ildasken luzeran ebakitzen du, ez haiek zeharka. Aukeratu Rotary Parallel eragiketaren iraganaldi zuzenek bihurdura angelu txarrean gurutzatzen dutenean, edo bihurduraren noranzkoa piezan zehar aldatzen denean.

**Hautapenak:** Geometry fitxako ertz-kate bat edo gehiago: gidak. Gida bat piezaren luzeran doan ertz bat da, ardatzean zehar noranzko bakarrean, iraganaldiak doazen norabidean: ildaska-ertz bat, tolestura bat edo juntura bat barraren luzeran. Ez hautatu muturreko begizta bat, ez pieza inguratzen duen ertz-eraztun bat. Rotary Flow eragiketak horiek bere bandaren alboak bezala hartzen ditu, baina gida ezin da horrelakoa izan: ardatzean atzera egiten du, eta Rotary Guided eragiketak errefusatu egiten du, mezuan izendatuz. Geometry fitxako Selection taldearen lehen lerroak hori esaten du, eta kurtsorea lerro horren gainean jartzean agertzen den argibideak arau osoa ematen du.

Mutur bat partekatzen duten kateak gida bakar batean elkartzen dira, eta Geometry fitxak **Guide 1**, **Guide 2** eta abar izendatzen ditu: Ctrl+click (Cmd+click macOS-en) erabiliz junturaren hurrengo zatia gehitzen da. Aurpegi bat edo puntu bat errefusatu egiten da. STEP eredu baten juntura ukitzailea (biribiltze bat horma batekin elkartzen den lekuan) ereduak bere B-rep aurpegien taula duenean soilik hauta daiteke. Junturak argirik egiten ez badu, inportatu eredua berriro.

**Gidek norabidea ematen dute; ez dute mugarik jartzen.** Rotary Flow eragiketan ez bezala, gidek ez dituzte eremuaren ertzak markatzen. Iraganaldiek pieza osoa estaltzen dute, inguru guztian eta ardatzean zehar muturretik muturrera. Bi gidaren artean, iraganaldi bakoitzaren bihurdura gida batetik hurrengora pixkanaka aldatzen da. Luzeraren zati bat soilik mekanizatzeko, adierazi **Axial window** bat.

- Iraganaldi guztiak ardatzean zehar noranzko bakarrean doaz, eta ebaketa beti modu berean egiten dute: ebaketa eta aitzinapena noranzko berean (edo kontrako fresaketan). Iraganaldien artean, erreminta atzeratze-erradiora (edo lasaiera-erradiora) altxatzen da eta hasierako aldera itzultzen da.
- Bihurduraren noranzkoa aldatzen den lekuan, iraganaldiek hari jarraitzen diote eta A ardatzak noranzkoa aldatzen du bertan; oharrek zein estaziotan gertatzen den adierazten dute.
- Ardatzean atzera egiten duen gida bat (muturreko begizta bat, adibidez) errefusatu egiten da, eta mezuak izendatu egiten du: iraganaldi batek ezin dio muturretik muturrera jarraitu. Ardatzean zehar bolaren diametro bat baino laburragoa den gida ere errefusatu egiten da (ardatzarekiko elkarzuta den mutur bateko ertz-eraztunak ez du luzerarik hartzen ardatzean). Bi errefusatzeek esaten dute zer hautatu horren ordez.

**Rotation axis.** Rotary Flow eragiketan bezala: eragiketak berak adierazitako ardatza; bestela, makinaren ardatz birakaria, piezaren zero-puntutik igarotzen dena; bestela, ereduari doitutako ardatza. **Lateral shift** batek adierazitako ardatz bat behar du.

**Keep the cut off the tool's tip.** [Rotary Flow](#rotary-flow) ataleko errenkada bera, baina **Tilt the tool** desgaituta: mota honek oraindik ez du erremintaren inklinaziorik, eta proiektu batek adierazitako aurreranzko edo alboko inklinazioa errefusatu egiten da sortzean (orduan aukerak Tilt erakusten du, eta haren errenkadak irekita daude, 0 balioan jar daitezen). **Shift the tool** aukerak **Lateral shift** irekitzen du.

**Do not touch.** Geometry fitxan, **Boundary** atalean, aukeratu **Pick protected**, hautatu erremintak saihestu behar dituen aurpegiak edo ertz-kateak (akabatutako aurpegi bat, erreferentzia-planoko aurpegi bat, eutsitako muturra), aukeratu **Done**, ezarri **Clearance** eta sakatu **Apply**. Bola, ildaskak edo kirtena babestutako elementu batera lasaiera baino gehiago hurbilduko lukeen iraganaldi bat hura baino lehen gelditzen da, atzeratze-erradiora altxatzen da, eta haren ondoren hasten da berriro. Oharrek babestutako elementu bakoitza eta harengatik zenbat tarte gelditu diren adierazten dute. Elementuaren gainetik doan lotura-mugimendua ere egiaztatzen da: atzeratze-erradioa hain txikia bada non altxatzea, zeharkako mugimendua edo murgiltzea lasaiera baino gehiago hurbiltzen den, eragiketa errefusatu egiten da "raise the retract" mezuarekin; igo **Retract** (eta **Clearance**) edo jaitsi lasaiera. Ondoren, mugimendu bakoitza babestutako elementuekin alderatuta egiaztatzen da erreminta osoarekin, erreminta-etxea barne; oraindik hurbilegi dagoen mugimendua errefusatu egiten da, mezuak izendatu egiten du, eta ezin da postprozesatu. Biraketa-ardatzak eta gidek eredu osoa irakurtzen jarraitzen dute. **Stock to leave** bat dagoenean, erreminta babestutako elementutik lasaiera gehi akaberarako uzten den materiala adinako distantziara geratzen da, beste motetan bezala. Rotary Parallel eragiketak modu berean funtzionatzen du.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera-erradioa | 25 pieza gordinaren goialdearen gainetik, ardatzaren inguruko bolaren zentroaren erradio gisa irakurrita; [zilindro](#height-cylinders-of-the-rotary-kinds) gisa erakusten da |
| Altuerak | Atzeratze-erradioa | desaktibatuta: loturak lasaiera-erradioan |
| Iraganaldiak | Biraketa-ardatza | makinari jarraitzen dio |
| Iraganaldiak | Mantendu ebaketa erremintaren puntatik kanpo | Off; Shift the tool aukerak **Lateral shift** (0) irekitzen du. Tilt the tool ezin da hautatu: mota honetan oraindik ez dago erremintaren inklinaziorik |
| Iraganaldiak | Akaberarako uzten den materiala | 0: bola piezaren gainean doa ([Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds) eragiketan bezala) |
| Iraganaldiak | Iraganaldi-sakonera (erradiala) | Iraganaldi bat: sakonera osoa maila bakarrean (ikusi [Stepdown on Rotary Guided](#stepdown-on-rotary-guided)) |
| Iraganaldiak | Iraganaldi kopuru maximoa | Mugarik ez; iraganaldi-sakonera bat ezarri ondoren erakusten da |
| Iraganaldiak | Iraganaldi-zabalera | Auto: gandorraren legearen arabera; adierazitako balio bat ondoz ondoko iraganaldien bola-zentroen arteko distantziarik handiena da, estazio guztietan (iraganaldiak ez daude tarte berdinetan banatuta) |
| Iraganaldiak | Gandorraren altuera | 0.05: iraganaldien artean onartzen den gandorra |
| Iraganaldiak | Leiho axiala (Axial window) | off: pieza osoa ardatzean zehar; hasiera eta amaiera mm-tan, ardatzean zehar, piezaren zero-puntuaren jatorritik |
| Lead in / Lead out | Sarrera- eta irteera-mugimendu tangentziala | desaktibatuta: murgiltze erradiala iraganaldi bakoitzera eta altxatze erradiala handik; aktibatuta, erradio bat mm-tan (2 aktibatzean) |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena / Aldeko fresaketa | 1200 / 300 / aktibatuta |

**Erreminta.** Fresa esferiko bat, hondo lauko fresa bat edo fresaketa-erreminta toriko bat. Hondo lauko fresak eta fresaketa-erreminta torikoak bolaren iraganaldiei jarraitzen diete, eta puntu bakoitza bere erradialean zehar kanporantz eramaten da, benetako ebakitzailea (haren aurpegi laua, ertz-eraztuna edo izkina) piezaren gainean pausatu arte. Horrelako bi punturen arteko mugimendu bakoitza benetako ebakitzailearekin egiaztatzen da, eta beharrezkoa den lekuan zati laburragoetan ebakitzen da. Iraganaldi batek gune lau bat ardatz birakaria geldirik dagoela zeharkatzen duen lekuan, lerro bereko zatiak berriro elkartzen dira, eta iraganaldia mugimendu luze bakarra izaten jarraitzen du. Erremintaren ebaketa-zatiaren luzera izkinako erradioa baino laburragoa duen fresaketa-erreminta torikoa errefusatu egiten da, eta mezuak izendatu egiten du: egiaztapenak ezin du horrelako erreminta baten izkina irakurri biratzen den iraganaldi batean.

> Hondo laua duen fresa edo fresaketa-erreminta toriko bat (bull-nose) duen programa bat **oraindik ezin da postprozesatu**. Egiaztapenak benetako ebakitzailearen nahi gabeko ebaketa (gouge) aurkitzen du, baina ez du neurtzen ebakitzaileak uzten duen materiala; beraz, postprozesatzea errefusatu egiten da. Erabili ball-nose erreminta bat ebaki nahi duzun pieza baterako (ebaketa egiteko).

Hondo lauko fresa batekin edo fresaketa-erreminta toriko batekin, eragiketak honako hauek errefusatzen ditu, mezuan izenez aipatuta:

- alboko desplazamendu bat;
- akaberarako uzten den material bat (stock to leave);
- iraganaldi-sakonera bat edo gehieneko iraganaldi-kopuru bat;
- sarrera- eta irteera-mugimendu ukitzailea;
- **Do not touch** elementuak;
- ereduaren mutur batetik haratago jarraitzen duen pieza gordina, salbu eta leiho axiala mutur horretara iritsi baino lehen gelditzen bada, gutxienez erremintaren diametroa gehi perdoia lehenago;
- aurreranzko edo alboko inklinazio-angelu bat (mota honetan erreminta guztietarako errefusatzen da).

Erreminta ardatzetik irteten den norabide erradialean kokatzen da. Aurreranzko eta alboko inklinazioa ez daude oraindik erabilgarri mota honetan; horiek zehazten dituen proiektua errefusatu egiten da, mezuan izenez aipatuta, eta orduan Passes fitxak bi angeluak erakusten ditu, 0 balioan jar ditzazun.

**Tangential lead.** Sarrera- eta irteera-mugimendua aktibatuta dagoenean, erreminta jada ez da zuzen behera murgiltzen iraganaldi bakoitzaren hasieran, ezta haren amaieratik zuzen altxatzen ere, horrela marka horiek akabatutako gainazalean geratuko bailirateke. Adierazitako erradioko zirkulu erdi batetik sartzen da, zeinak iraganaldiarekin bat egiten baitu haren noranzko berean, eta ispiluan islatutako zirkulu erditik irteten da. Zirkulua iraganaldiak eta ardatzetik irteten den norabide erradialak osatzen duten planoan dago; beraz, piezatik gora altxatzen da, murgiltzeak bezala, eta erremintak bere orientazioari eusten dio bitartean: ardatz birakaria ez da biratzen sarrera- edo irteera-mugimendu batean. Mugimendu hori erreminta altxatzen den leku guztietan erabiltzen da: lehen iraganaldira sartzean, iraganaldien artean, materialik gabeko tarte batek iraganaldi bat zatitzen duen lekuan, eta azken iraganalditik irtetean. Sarrera- edo irteera-mugimendu bakoitza idatzi aurretik egiaztatzen da: atzeratze-erradioaren (edo lasaiera-erradioaren) azpian geratu behar du, eta erremintaren zati batek ere ezin du pieza ukitu murgiltzean edo altxatzean, zirkulu erdian edo inklinatutako erremintak airean egiten duen biraketan, inon ere ez. Zati horiek bola, ildaska, kirtena eta erreminta-etxea dira, bakoitza bere diametroarekin eta bere mutur lauarekin, alde guztietatik akaberarako uzten den materiala gehituta (mutur lauari ere bai). Sarrera- eta irteera-mugimenduak ereduaren arabera egiaztatzen dira, ez pieza gordinaren arabera: oraindik materiala den tarte batera sartzen den mugimendu batek aitzinapenean zeharkatzen du material hori, murgiltzeak egingo lukeen bezala. Egiaztapena gainditzen ez duen mugimendua kanpoan uzten da: iraganaldi horrek bere murgiltzea edo altxatzea mantentzen du, eta oharrek iraganaldia eta arrazoia aipatzen dituzte. Azken oharrak idatzitako sarrera- eta irteera-mugimenduak zenbatzen ditu. 0 baino handiagoa ez den erradioa errefusatu egiten da, mezuan izenez aipatuta.

<a id="stepdown-on-rotary-guided"></a>

### Iraganaldi-sakonera Rotary Guided eragiketan

Passes fitxako **Stepdown (radial)** eremuak (mm, lehenespenez hutsik) piezaren arbastaketa mailaka egiten du, akabera ematen dioten iraganaldi gidatu berberekin. Mailek [Iraganaldi-sakonera Rotary Flow eragiketan](#stepdown-on-rotary-flow) atalaren legea betetzen dute:

- Lehen mailak iraganaldiak zilindro baten kanpoaldean mantentzen ditu; zilindro hori loturako pieza gordinaren kanpo-erradiotik iraganaldi-sakonera bat barrurago dago. Ondorengo maila bakoitzak beste iraganaldi-sakonera bat barrurago mantentzen ditu. Azken maila akabera-iraganaldia bera da, eragiketaren beraren **Stock to leave** balioarekin (edo piezaren gainean, balio hori 0 denean). Beraz, maila batek ere ez du ebaketarik egiten gaineko mailatik iraganaldi-sakonera bat baino beherago, erradialki neurtuta.
- **Airea saltatu egiten da.** Pieza gordinetik kanpo dagoen edo gaineko mailak dagoeneko ebaki duen iraganaldi-zatia ez da aitzinapenean egiten. Iraganaldi bakoitza pieza gordinean ebaketa egiten duten tarteetan mekanizatzen da. Bi tarteren artean, erreminta norabide erradialean atzeratzen da lotura-zilindroraino, angelu berrira biratzen da eta hurrengo norabide erradialean murgiltzen da, bi iraganaldiren artean bezala. Ezer ebakitzen ez duen maila kendu egiten da, eta oharrek hala diote. Bertsio honek loturako pieza gordinaren inguruko zilindrotzat hartzen du pieza gordina, ez aurreko eragiketek kendu ondoren geratzen den materialtzat.
- Maila bakoitza akaberarako uzten den materialarekin handitutako piezaren arabera egiaztatzen da, eta programa osoa berriro, benetako bolarekin, piezaren arabera. Egiaztatzeko simulazioak (Verify) pieza gordinaren materiala mugimenduz mugimendu kentzen du; beraz, maila bakoitzaren kirtena eta erreminta-etxea aurreko mailek utzitako materialaren arabera egiaztatzen dira.
- **Do not touch** aukerak maila guztietan funtzionatzen du, akabera-iraganaldian bezala: maila bakoitza babestutako elementu baten aurretik gelditzen da eta haren ondoren jarraitzen du, eta lotura-mugimendu guztiak, bai eta mailen arteko elkargune guztiak ere, elementuen arabera egiaztatzen dira. Babestutako elementuen ondorioz ebaketa egiteko ezer geratzen ez zaion maila kendu egiten da, eta oharrek hala diote.
- Lotura- eta lasaiera-zilindroak igo egiten dira, beharrezkoa denean, bolak pieza gordina libratzeko. Notes atalak adierazten du noiz igotzen diren.
- **Max passes** aukerak maila kopurua mugatzen du. Maila gehiago behar dituen pieza gordin bat baztertu egiten da; inoiz ez da maila gutxiagotan ebaketa egiten. Iraganaldi-sakonera batekin bakarrik ezar daiteke: iraganaldi-sakonera berriro iraganaldi bakarrera itzultzeak ezabatu egiten du.
- Notes atalak iraganaldi-sakonera, mailak eta haien zilindroak eta kendutako mailak ematen ditu.
- Hutsik utzita, lehengo programa bera ematen du, eta proiektu-fitxategiak ez ditu gakoak idazten. MCP bidez, ezarri `stepdown` eta `max_passes` honako hauen `params` atalean: `add_operation` edo `edit_operation`.
- Iraganaldi-sakonera batek loturako pieza gordina eta erdian ebakitzen duen bola behar ditu: tarte bakoitzean erradioan zeharreko murgiltze batekin sartzen da, gaineko mailak utzitako materialean. **Lateral shift** bat iraganaldi-sakonerarekin erabil daiteke; aurreranzko eta alboko inklinazioa errefusatuta jarraitzen dute mota honetan, iraganaldi-sakonerarekin zein gabe.
- **Tangential lead** aktibatuta duen iraganaldi-sakonera errefusatu egiten da, mezuan izenez aipatuta. Sarrera- edo irteera-mugimendua piezaren arabera egiaztatzen da, ez gaineko mailek utzitako materialaren arabera, eta haren arkua tartearen hasieratik haratago doa: piezaren muturretik haratago, hori inongo mailak ebaketarik egin ez duen materiala da. Desaktibatu mugimendu hori arbastaketa-mailetarako; iraganaldi-sakonerarik gabeko akabera-iraganaldiak mantendu dezake. 0 baino handiagoa ez den iraganaldi-sakonera, 1 baino txikiagoa den Max passes balioa, edo iraganaldi-sakonerarik gabeko Max passes balioa errefusatu egiten da aplikatzen duzunean edo fitxategia irekitzen duzunean.

**Ohiko errefusatzeak:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". Ardatz birakariaren ibiltarte mugatua duen makina batean, ibiltarte horretatik haratago biratzen den iraganaldia errefusatu egiten da, eta postprozesatzailea blokeatu egiten da, mezuan izenez aipatuta.

## Ardatzaniztun arbastaketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Arbastaketa-mailen bista, hormen ondoan inklinatzen diren erreminta-ardatzekin.](../../../operation-paths.svg#MultiAxisRough)

**Zertarako:** 3D Pocket eragiketaren mailaz mailako arbastaketa, mugimenduz mugimendu, ardatz nagusia orientatuta horma edo izkina batek eskatzen duen lekuan, eta bertikal hondo batek eskatzen ez duen lekuan. Aukeratu hau 3D Pocket eragiketaren ordez, orientazio bertikalean kirtena edo erreminta-etxea horma sakon batera iritsiko liratekeenean.

**Hautapenak:** bat ere ez; eredu osoaren inguruan arbastaketa egiten du. Eredu osoko [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) batek bezala, pieza gordinaren ingeradaraino husten du, siluetatik urrun dagoen materiala barne, eta hozka irekien ahoetan zehar hedatzen da, erremintaren erradioko gailurrik utzi gabe. Beste piezak egiaztapen berberek babesten dituzte.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Iraganaldi-sakonera | 5 |
| Iraganaldiak | Iraganaldi-zabalera / Akaberarako uzten den materiala | 3 / 0 |
| Iraganaldiak | Estrategia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Iraganaldiak | Aurreranzko inklinazioa / alboko inklinazioa / inklinazio maximoa | 0 / 0 / 90 |
| Iraganaldiak | Saihestu kirtenaren talkak | desaktibatuta |
| Iraganaldiak | Perdoia | 0.05 (egiaztatzeko tolerantzia-tartea) |
| Lead in / Lead out | Sarrera | Murgiltzea |

Haren errefusatzeak 3D Pocket eragiketarenak dira, gehi goiko orientazio-egiaztapenak.

<a id="multi-axis-deburr"></a>

## Ardatzaniztun bizarrak kendu

<!-- catalog:examples:start -->
**Adibide-kasuak**

Oraindik ez dago katalogoko kasurik.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Ertz-kamuste baten gainera inklinatutako alaka-erreminta baten sekzioa, saihets bat alakaren planoan duela.](../../../operation-paths.svg#MultiAxisDeburr)

**Zertarako:** [Bizarrak kendu](@/guide/operations/operations-3d.md#deburr) eragiketaren ertz-kamustea, erremintaren ardatza ertz-kamuste bakoitzaren gainera inklinatuta. Konoaren saihets bat alakaren planoan kokatzen da; beraz, kono bertikal bat iristen ez den ertzek ertz-kamuste bera jasotzen dute.

**Hautapenak:** bat ere ez; Bizarrak kendu eragiketak bezala, ereduaren agerian dauden ertzak aurkitzen ditu, ertz-iragazki eta ertz-kamustearen neurri berberekin. Pieza gordinak jatorrizko eredua bera izan behar du. Loturak beste pieza batzuk izan ditzake. Mugimendu bakoitza haien arabera egiaztatzen da bere inklinazioan, eta baita inklinazioa aldatzen den bitartean ere. Erremintak ez du beste pieza bat saihesteko ibilbidea aldatzen: pieza batean sartzen den ibilbidea sortu egiten da hala ere, baina egiaztatzean markatu egiten da eta postprozesatzaileak errefusatu egiten du. Egiaztapen bera berriro egiten da postprozesatzean; beraz, geroago gehitzen edo mugitzen duzun pieza bat ere aurkitzen da.

Erremintarantz biratzen den ertz-begizta itxi bat, hala nola leiho baten ahoa edo hutsune baten ertza, inguru osoan eta aldi bakarrean egiten den ebaketa batez lantzen da. Izkina bakoitzean, erreminta bi ertzen punta-lerroak elkartzen diren lekuan (ingletean) biratzen da, ez erpinean; horrela, izkinak eta ertz zuzen bakoitzaren bi muturrek ere jasotzen dute ertz-kamustea.

**Tool:** alakatzeko fresa bat. Beste erreminta mota bat errefusatu egiten da ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (ardatz anitzeko bizarrak kentzeko eragiketak konoaren saihets bat ezartzen du ertz-kamustean, eta alakatzeko fresa behar du).

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Geometria | Ertz-kamustearen zabalera | 0.5 |
| Geometria | Ertzaren gutxieneko angelua | 40 |
| Geometria | Iritsi ezin diren ertzak | Saltatu oharrarekin (edo errefusatu) |
| Iraganaldiak | Ardatz modua | 5 ardatzeko inklinazioa (edo 4 ardatzeko ardatz birakaria, A X-ren inguruan) |
| Iraganaldiak | Aurreranzko / atzeranzko / gehieneko inklinazioa | 0 / 0 / 30 |
| Iraganaldiak | Kirtenaren eta erreminta-etxearen babesa | Beti aktibo |

Inklinazio-muga, aurreranzko inklinazioa eta atzeranzko inklinazioa 0 eta 85 gradu artera mugatuta daude, eta 0 onartzen da. Tartetik kanpoko balio bat errefusatu egiten da, eremuaren izena, tartea eta balioa adieraziz, adibidez "max_tilt_deg must be from 0 to 85 degrees (got 86)". Okertzea, hau da, aurreranzko eta atzeranzko inklinazioen arteko aldea, inklinazio-mugaren gainetik badago, errefusatu egiten da, hiru balioak adieraziz. MCP `list_operation_types` komandoak hiru eremuen tartea adierazten du.

**Reach.** Hemen gehieneko inklinazioa ertzaren jarrera naturaletik neurtzen da, eta aurreranzko inklinazioa ken atzeranzkoa haren barruan egon behar da. Gehieneko inklinazioaren barruan talkarik gabeko jarrerarik ez duen ertza irismenetik kanpo dago: **Skip with note** aukerak ertz hori utzi eta gainerakoak lantzen ditu; **Refuse** aukerak eragiketa gelditzen du. Konoa, kirtena eta erreminta-etxea piezarekiko egiaztatzen dira jarrera guztietan. Ertzak agerian daudenean baina jarrera bakar bat ere haietako batera iristen ez denean, eragiketa errefusatu egiten da "no pose reaches the picked edges" mezuarekin (ez da jarrerarik iristen hautatutako ertzetara) (edo programatutako leihoaren barruko agerian dauden ertzetara). Mezuak gehieneko inklinazioa, haren kanpoan dauden segmentuen kopurua eta kirtenak, erreminta-etxeak edo konoak blokeatutakoen kopurua ematen ditu, bakoitza bere lehen kokalekuarekin. Igo **Max tilt**, erabili Axis5, erabili bere erreminta-etxetik urrunago iristen den erreminta bat, edo landu ertz horiek beste lotura batean.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
