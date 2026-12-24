+++
title = "Torneaketa-eragiketak"
description = "Atal bat torneaketa-mota bakoitzeko: zertarako den, ezarpen nagusiak eta balio lehenetsiak, zer erreminta hartzen duen, eta gehien aurkituko dituzun ukapenak."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri hau [eragiketen](@/guide/operations/_index.md) zintako **Turning** taldeko moten erreferentzia da: Aurpegiketa, Profil-arbastaketa, Profil-akabera, Arteka-arbastaketa, Arteka-akabera, Trontzaketa, Hariztaketa, Alaka, Konikotasuna, Iraganaldi anitzekoa, Forma eta Mandrinaketa. Zintak tornu-dokumentu batean edo torneaketa eta fresaketa zentro (motordun erremintak) baten dokumentu batean erakusten ditu. Fitxei buruz, ikusi orri hori; ukapen batek oro har zer esan nahi duen jakiteko, ikusi [Ukapen bat irakurtzea](@/guide/reference/refusals.md).

> **"Fresaketa-torneaketa zentro" terminoaren bi esanahiak.**
>
> - **Torneaketa eta fresaketa zentroa (motordun erremintak)**: tornu bat, edo ataza anitzeko torneaketa-zentro bat, bere dorretxoko motordun erremintekin fresatu ere egiten duena, normalean C ardatz batekin eta batzuetan Y ardatz batekin. Hau da CamCraft-ek **Mill-turn** deitzen duen makina-mota: barneko `millturn.mch` (Multitasking 5-axis) eta zintako **Mill-turning** fitxa.
> - **Torneaketa fresatzeko makina batean**: tornu gisa erabilitako fresatzeko makina bat. Pieza fresatzeko makinaren ardatz nagusian biratzen da, tornu-erremintak mahaian daude, eta erreminta bakoitzak bere piezaren zero-puntua du. Lotura-modu hau MCP bidez erabil daiteke, #2580 gaiko ikerketari jarraituz. Torneaketa eta zentroan egindako zulaketa (Drill) onartzen ditu, baina fresaketa eta zeharkako zuloen zulaketa ukatzen ditu. Interfazearen eta postprozesatzearen lan-fluxu osoa oraindik ez dago erabilgarri.
>
> Gida honetan, "fresaketa-torneaketa zentro" terminoak beti motordun erreminten mota adierazten du.

Luzerak mm-tan daude (hazbetetan hazbetezko dokumentu batean), aitzinapenak mm/min-tan (in/min). Beheko balio lehenetsiak dira sortu berri den eragiketa batek hasieran dituenak: aitzinapena 1200, murgiltze-aitzinapena 300, lasaiera 25 pieza gordinaren goialdearen gainetik, piezaren goiko Z (Top of Part Z) modeloaren goialdean, beheko altuera (piezaren beheko Z, Bottom of Part Z, edo trontzaketa-planoaren Z, Parting Plane Z) modeloaren behealdean, eta perdoia 0.05. Aurpegiketa da salbuespena: pieza gordinaren goialdean hasten da eta modeloaren goialderaino aurpegitzen du. Mota aldatu zaion eragiketa batek lehendik zituen zenbakiak mantentzen ditu.

Urdinak eragiketaren desplazamendua erakusten du; laranja etenak hurbiltzea eta atzeratzea erakusten du; grisak pieza erakusten du. Eskema hauek ez dira sortutako NC ibilbideak, eta ez dute eskalarik.

## Torneaketa-mota guztiek partekatzen dutena

**Hasiera- eta irteera-puntuak.** Torneaketa-mota batek bere ardatzaren inguruan biratutako modeloarekin lan egiten du: haren muga biratutako profilaren beraren silueta da, bi altueren artean irakurria, eta Boundary ezarpenak ez dira aplikatzen. Mota guztiek, Hariztaketak izan ezik, **Start point** bat eta **Exit point** bat hartzen dituzte Geometry fitxan, bakoitza tornuaren (Z, X) planoko puntu bat (MCP: `picks`, non hautaketa bakoitzak bere `z` adierazten duen, eta erradioa torneaketa-ardatzaren inguruan irakurtzen den). Lehen iraganaldia hasiera-puntuan hasten da, eta azken iraganaldia irteera-puntutik irteten da. Punturik adierazi ezean, ibilbidea lehengo bera da. Hariztaketak bere hasiera-arauari eusten dio. Erabili ezin den puntu bat ukatu egiten da, eta mezuak eragiketa eta puntua izendatzen ditu:

- Aurpegiketa, Profil-arbastaketa, Profil-akabera, Alaka, Konikotasuna eta Iraganaldi anitzekoa (punta biribildun plakatxoa erabiltzen duten motak): puntuak airean egon behar du, hara eta handik egiten den abiadura handiko desplazamenduak ez du barra zeharkatu behar, eta puntuaren eta ebaketaren arteko aitzinapen-mugimenduak erremintaren punta piezatik aparte mantendu behar du. Ezinezko puntu bat ukatu egiten da, eta mezuak izenez aipatzen du.
- Artekaren arbastaketa eta Artekaren akabera: xaflaren legeak xaflaren zabalera egiaztatzen du, ez zirkulu bakar bat. Errefusatu egiten dira hauek guztiak: barraren erradioaren barruan dagoen puntu bat edo barraren mutur askearen aurretik xaflaren zabaleraren erdira dagoena, barra gurutzatzen duen abiadura handiko desplazamendu bat, bere bandak pieza gehi akaberarako uzten den materiala ukitzen duen aitzinapen bat (beraz, xaflaren alde bat artekaren horma batetik igaroko litzateke), xaflaren luzeran zehar ez datorren aitzinapen bat, eta arku bat duen xafla-ibilbide bateko puntu bat.
- Trontzaketak ebakiaren zabaleraren erdigunea, xaflaren bi saihetsak eta hautatutako zatia mantentzen ditu; ebakiaren zabaleraren azken egiaztapena ibilbide osoan egiten da. Formako torneaketak koroaren profila eta haran bakoitzeko ebaketa erradiala mantentzen ditu, eta Z-ko aldaketa bat airean (materialik ukitu gabe) egiten da hautatutako erradioan. Mandrinaketak erradio bat hartzen du zentratutako puntaren eta hormaren arteko hurbiltze edo erretiratze erradialean, eta, zentratutako puntaren erradioan, Z bat ibilbide axialean zehar. Mandrinaketak punta, burua eta kirtena egiaztatzen ditu piezaren, pieza gordinaren eta egindako ebaketen aurka, eta frogatu ezin duen ibilbide diagonal bat errefusatzen du. Plakatxo osoaren egiaztapenak pieza-euskarri finkoak eta biraka ari diren atzaparrak barne hartzen ditu, eta postprozesatzaileak egiaztapen hori errepikatzen du pieza-euskarrien uneko kokapenarekin. Hautatutako puntu bat errefusatu daiteke tokiko maila baten ondoan, kanpoko moten lasaiera-eremua kontserbadorea delako.

**Erreminta.** Mota bakoitzak bere erreminta mota egiaztatzen du: Aurpegiketak, Profilaren arbastaketak, Profilaren akaberak, Alakak, Konikotasunak eta Iraganaldi anitzekoak torneaketa-plakatxo bat hartzen dute; Artekaren arbastaketak, Artekaren akaberak eta Trontzaketak artekatzeko xafla bat; Hariztaketak hariztatzeko plakatxo bat; Formak forma-galga bat; Mandrinaketak mandrinatzeko barra bat. Erreminta okerra errefusatu egiten da, eta mezuak izendatu egiten du ("'<tool>' is a <kind>; a <operation> operation cuts with a ...") (erreminta hori beste mota batekoa da; eragiketa horrek beste erreminta batekin egiten du ebaketa). Plakatxoaren puntaren erradioa, xaflaren zabalera, hari-plakatxoaren zabalera eta forma-angelua, eta forma-galgaren banda-zabalera eta koroa-erradioa erremintan ezartzen dira, ez eragiketan.

**Ardatz nagusiaren biraketa-ardatza.** Tornuak diametro guztiak munduko Z ardatzaren inguruan programatzen ditu, piezaren zero-puntuaren (work offset) bidez. Pieza baten ardatza munduko Z-tik okertuta badago, edo jatorritik aldenduta badago, postprozesatzaileak idatz dezakeena baino gehiago, pieza errefusatu egiten da, sorkuntzaren aurretik eta berriro postprozesatzailean: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (piezaren biraketa-ardatza ez da tornuaren ardatz nagusia: munduko Z-tik ... gradu okertuta dago ...; lerrokatu piezaren ardatza munduko Z-rekin eta eraman piezaren zero-puntua haren gainera).

**Ebaketa-abiadura eta bira bakoitzeko aitzinapena.** Torneaketa-plakatxo batek, artekatzeko xafla batek, forma-galga batek edo mandrinatzeko barra batek torneaketa-datuak adieraz ditzake erremintaren orrian: **Surface speed** (m/min, ft/min hazbetetan dagoen dokumentu batean), **Feed per rev** (mm/rev) eta bere **Max rpm** propioa. Datu hori adierazita dagoenean, torneaketa mota guztiek, Hariztaketak izan ezik, ebaketa-abiadura konstantea (G96) idazten dute postprozesuan; adierazi gabe, erremintaren rpm balioa idazten da (G97). Hariztaketa beti rpm konstantean egiten da: iraganaldi sinkronizatu batek hori behar du. Feeds fitxaren iradokizunak pieza gordinaren biraketa-diametroa irakurtzen du; aplikatuz gero, mm/min aitzinapenak ezartzen ditu, eta postprozesatzaileak taulako bira bakoitzeko aitzinapen gisa idazten ditu.

**Rpm-en goiko muga.** Lotura batek bere plateraren edo matxardaren rpm maximo nominala adieraz dezake (Setups orriko pieza-lotzearen errenkada). Ebaketa-abiadura konstantea hiru muga hauetako txikienera mugatzen da: makinarena, erremintarena eta muga hori. Muga hori gainditzen duen rpm konstanteko tarte bat postprozesatzailean errefusatzen da, eta ez da inoiz isilean mugatzen: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (pieza ... rpm-an biratzen du, loturaren pieza-lotzearen ... rpm-ko maximoaren gainetik; jaitsi erremintaren rpm balioa edo adierazi plateraren benetako balio nominala).

**Erreminta-etxea.** Tornuan eutsitako erreminta baten gorputza mugimendu bakoitzean egiaztatzen da, une horretan dagoen pieza gordinaren aurka; ebaketa-aztarnak bakarrik uki dezake materiala.

**Ez piezaren ardatz nagusian.** Tornuko postprozesatzaile batek pieza biratzen du torneaketa motetarako eta ardatz nagusiaren biraketa-ardatzean egindako zulaketa baterako. Tornuko postprozesatzaile batera bidalitako fresaketa mota bat errefusatu egiten da ("a <kind> operation would be posted on the work spindle
- ..."), salbu eta haren ibilbideak C angelu bat adierazten badu: hori erreminta motordunarekin egiten den lana da, erreminta biraka eta pieza C ardatzean eutsita.

## Aurpegiketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Barra birakari baten muturraren aurpegiketa egiten duten iraganaldi erradialen alboko bista.](../../../operation-paths.svg#Facing)

**Zertarako:** barraren muturraren aurpegiketa ardatzarekiko elkarzut egiteko, piezaren goialdetik aurpegiketa-planoraino mailaz maila sartuz. Aukeratu profila egin aurretik muturra garbitzeko; profil-mota batek barran zehar torneatzen du, ez haren muturrean zehar.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Aurpegiketa-planoa Z | pieza gordinaren goialdetik 25 gora / pieza gordinaren goialdea / ereduaren goialdea |
| Altuerak | Iraganaldi-sakonera (maila bakoitzeko sartze-higidura axiala) | 0.5 |
| Iraganaldiak | Perdoia | 0.05 |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

Iraganaldi-sakonerak plakatxoaren puntaren erradioaren bikoitzaren azpitik egon behar du; bestela, mailen arteko gailurra geratuko litzateke.

**Ohiko errefusak:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (iraganaldi-sakonera puntaren irismenetik kanpo dago; txikitu iraganaldi-sakonera); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (aurpegiketa arku bat da, ez lerro bat; puntaren erradio hori puntu matematiko bat da, eta puntu batek ezin du aurpegiketarik egin); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (ez dago zer aurpegitu: aurpegiketa-planoa piezaren eta haren pieza gordinaren goialdean edo gorago dago); "the facing ladder would run ... stations - the stepdown is far too fine ..." (aurpegiketaren eskailerak ... geltoki izango lituzke; iraganaldi-sakonera txikiegia da).

## Profilaren arbastaketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Torneatutako profil baten kanpoaldeko arbastaketa-iraganaldi jarraituen alboko bista.](../../../operation-paths.svg#ProfileRough)

**Zertarako:** kanpoko profilaren arbastaketa egiteko, maila erradialen eskailera batean behera, akabera-iraganaldi baterako geruza mehe bat utzita. Aukeratu Profilaren akaberaren aurretik; aukeratu Iraganaldi anitzekoa arbastaketa eta akabera eragiketa bakarrean egiteko.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Altuerak | Iraganaldi-sakonera (maila bakoitzeko geruza erradiala) | 0.5 |
| Altuerak | Akaberarako uzten den materiala | 0.25 |
| Iraganaldiak | Perdoia | 0.05 |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

Erreminta leihoaren mutur batean murgiltzen da eta beste muturretik irristatuz ateratzen da.

Profilaren arbastaketak onartzen du kono bat eta sorbalda elkarzutak dituen biraketa-pieza bat. Halako eredu bat bere normalek biraketa-ardatz komunik ez zutelako errefusatu zuen sorkuntza batek orain fazeten normalen puntu komuna berriro doitzen du ohiko distantzia-tolerantziaren barruan, eta doikuntza berria jatorrizko kontaktu guztiak tolerantzia horren barruan geratzen direnean bakarrik erabiltzen du. Norabide- eta errefusa-egiaztapenek beren mugei eusten diete, eta ardatzetik kanpoko konkor handi bat duen pieza oraindik errefusatu egiten da, eta mezuak izendatu egiten du.

**Ohiko errefusak:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (iraganaldi-sakonera puntaren irismenetik kanpo dago; txikitu iraganaldi-sakonera); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (akaberarako uzten den material hori kendu beharreko materiala da: profila bera akabera-iraganaldiari dagokio); "nothing to turn - the height window holds no length of the bar" (ez dago zer torneatu: altuera-leihoak ez du barraren luzerarik hartzen); "the roughing ladder holds no rung" (arbastaketa-eskailerak ez du mailarik); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (arbastaketa-eskailerak ... maila erradial izango lituzke; iraganaldi-sakonera gehiegi aldentzen da egokitik).

## Profilaren akabera

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Torneatutako profil batean zeharreko akabera-iraganaldi bakar baten alboko bista.](../../../operation-paths.svg#ProfileFinish)

**Zertarako:** plakatxoaren puntaren pasaldi bakar bat egiteko amaitutako profilean zehar. Aukeratu Profilaren arbastaketaren ondoren (edo dagoeneko azken neurritik hurbil dagoen pieza gordin baten ondoren).

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Iraganaldiak | Perdoia | 0.05 |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

Ez dago iraganaldi-sakonerarik: ibilbidearen patroia pasaldi bakar bat da.

**Ohiko errefusak:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (profilaren mekanizazioa arku bat da, ez lerro bat; puntaren erradio hori puntu matematiko bat da, eta puntu batek ezin du profil bati jarraitu); "nothing to turn - the height window holds no length of the bar" (ez dago zer torneatu: altuera-leihoak ez du barraren luzerarik hartzen); "the turned profile has nothing to ride" (torneatutako profilak ez du jarraitzeko ezer).

## Artekaren arbastaketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Arteka batean zehar xaflaren murgiltze jarraituen alboko bista.](../../../operation-paths.svg#GrooveRough)

**Zertarako:** arteka bat artekatzeko xafla batekin sakontzeko, murgiltzez murgiltze, hormetan eta hondoan geruza mehe bat utzita. Aukeratu Profilaren arbastaketaren ordez profilak azpijana duenean (punta-plakatxo batek irits ezin dezakeen arteka); egin akabera Artekaren akaberarekin.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Altuerak | Iraganaldi-sakonera | 0.5 |
| Altuerak | Akaberarako uzten den materiala | 0.25 |
| Iraganaldiak | Perdoia | 0.05 |
| Aitzinapenak | Murgiltze-aitzinapena | 300 |

Xaflaren zabalera da ebakiaren zabalera: arteka leihoan zehar zentroz zentroko ebaketen bidez egiten da.

**Ohiko errefusak:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (leihoa xafla baino estuagoa da: arteka ez da eskatutako lekuan sartzen); "a blade of width ... cuts no band ..." (zabalera horretako xaflak ez du bandarik ebakitzen); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (akaberarako uzten den material hori kendu beharreko materiala da: hondoa hondoa da; ez dago utzitako material negatiborik); "grooving needs a positive stepdown" (artekaketak iraganaldi-sakonera positiboa behar du); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (zentroen ekorketak ... iraganaldi baino gehiago egingo lituzke: xafla estuegia da leiho horretan ebaketa egiteko).

## Artekaren akabera

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Artekaren hondo amaituraino egindako xafla-murgiltzeen alboko bista.](../../../operation-paths.svg#GrooveFinish)

**Zertarako:** zentro bakoitzeko murgiltze bat egiteko artekaren hondoraino, materialik utzi gabe. Aukeratu Artekaren arbastaketaren ondoren.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Iraganaldiak | Perdoia | 0.05 |
| Aitzinapenak | Murgiltze-aitzinapena | 300 |

**Ohiko errefusak:** Artekaren arbastaketaren leiho- eta xafla-errefusak, eta "nothing to groove - the height window holds no length of the bar" (ez dago zer artekatu: altuera-leihoak ez du barraren luzerarik hartzen).

## Trontzaketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Ardatz nagusiaren biraketa-ardatzerantz doan trontzaketa-ibilbide erradial baten alboko bista.](../../../operation-paths.svg#Part)

**Zertarako:** amaitutako pieza barratik mozteko artekatzeko xafla batekin, trontzaketa-planoan. Eskailera barraren altuera osoan behera jaisten da, eta azken mailak punta ardatzean jartzen du. Aukeratu eragiketa hau azken eragiketa gisa.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Trontzaketa-planoa Z | pieza gordinaren goialdetik 25 gora / ereduaren behealdea |
| Altuerak | Iraganaldi-sakonera (maila bakoitzeko sartze-higidura erradiala) | 0.5 |
| Iraganaldiak | Perdoia | 0.05 |
| Iraganaldiak | Pieza hau da | Trontzaketaz askatutako zatia |
| Iraganaldiak | Atzeko materiala | 0 |
| Aitzinapenak | Murgiltze-aitzinapena | 300 |
| Barra-elikagailua | Kargatu barra ebaketaren aurretik / Barraren aurrerapena | desaktibatuta / Elikagailuaren topea |
| Barra-elikagailua | Deskargatu pieza ebaketaren ondoren / Transferitu bigarren mailako ardatz nagusira | desaktibatuta / desaktibatuta |
| Barra-elikagailua | Zundaketaren marjina | Desaktibatuta |

**The part is** aukerak hautatzen du zein zati den pieza amaitua. **Cut-off piece** aukerak mutur askean trontzaketaz bereizitako zatia uzten du piezatzat. **Chuck piece** aukerak platerrean dagoen zatia uzten du piezatzat, eta mutur askean zati labur baten ebaketa egiten du. Ebakiaren zabalera osoa trontzaketa-planoaren hondakin-aldean geratzen da.

**Back stock** aukerak ebakiaren zabalera osoa trontzaketa-planotik urruntzen du. Piezak material-kantitate hori gordetzen du bere muturreko aurpegian, geroko aurpegiketa-iraganaldi baterako. Zero balioak labanaren saihetsa planoan jartzen du.

Bar feeder fitxak ez du erremintaren ibilbiderik eratzen: postprozesatzaileak sortutako programak ebaketaren inguruan zer seinale ematen dituen adierazten du. **Transfer to sub-spindle** programaren atean ukatzen da bigarren ardatz nagusirik adierazten ez duen makina batean. **Probe budget** batek pieza amaituaren neurketa bat idazten du programan, eta postprozesatzea gelditzen du materiala modeloaren gainetik aurrekontu hori baino gehiago ateratzen denean.

**Ohiko ukapenak:** "nothing to part - the parting plane stands off the end of the bar" (ez dago trontzatzeko piezarik: trontzaketa-planoa barraren muturretik kanpo dago); "nothing to part - the parting plane stands in the air past the bar's top" (ez dago trontzatzeko piezarik: trontzaketa-planoa airean dago, barraren goialdetik haratago); "parting needs a positive stepdown" (trontzaketak iraganaldi-sakonera positiboa behar du).

## Hariztaketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Biratzen ari den barra batean sinkronizatutako hariztaketa-iraganaldi helikoidalen bista.](../../../operation-paths.svg#Threading)

**Zertarako:** modelatutako hari baten (V formako sekzio errebolutzionatu bat) punta bakarreko hariztaketa, hariztaketa-plakatxo batekin, gero eta sakonagoak diren iraganaldietan. Iraganaldi guztiak platerrerantz doaz.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Iraganaldiak | Perdoia | 0.05 |
| Iraganaldiak | Hari-neurria | 2 |
| Iraganaldiak | Sakonera | 1.08 |
| Iraganaldiak | Sartze-higidura | 0.4 |
| Iraganaldiak | Noranzkoa | Eskuinekoa |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

V-aren angelua erremintatik dator (haren forma-angelua), ez eragiketatik. Eskuineko haria M03-rekin postprozesatzen da; ezkerrekoa M04-rekin, plakatxoa alderantzizko biraketarako muntatuta. Hariztaketak rpm konstantea (G97) postprozesatzen du.

**Repeat each depth** aukerak, Passes fitxan lehenespenez desaktibatuta dagoenak, arbastaketa-iraganaldi bakoitza errepikatzen du sakonera, saihets eta helize-fase berean. Ez ditu errepikatzen akabera-iraganaldiak, ezta hariaren hondoan sakonera berean errepikatutako iraganaldiak ere. G32/G33 irteerak errepikatutako iraganaldi horiek jasotzen ditu; Fanuc eta Tormach PathPilot sistemen G76 zikloek aukera ukatzen dute, haien zikloek arbastaketa-sakonera bakoitzean ebaketa bakarra egiten dutelako.

Fanuc **G76** postprozesatzaile-aukerarekin, akabera-soberakinak eta sakonera berean errepikatutako iraganaldien kopuruak egiaztatutako iraganaldiak deskribatzen dituzte. Lehenetsitako hari metrikoak orain `R0.4` idazten du, `R0` idatzi beharrean, sakonera osoko iraganaldi gehigarri bat saihesteko. G32 da oraindik lehenetsitako irteera. G76 aukerak ukatu egiten ditu sartze-higidura txandakatua, iraganaldi bakarreko haria, eta saihets-angeluaren bikoitza 0, 29, 30, 55, 60 edo 80 gradu ez den kasua. Halaber, ukatu egiten du egiaztatutako iraganaldi-kopuruarekin bat etorri ezin den hitz biribilduen sekuentzia. Software bidezko egiaztapenak dira; Fanuc-en saihetseko G76 portaera oraindik zenbakizko kontrolean exekutatuz probatu behar da. Irakurri programa eta berretsi kontrolaren zikloa mekanizatu aurretik.

Hariaren kalkulu-nukleoak ukatu egiten ditu finitu eta positibo ez den hari-neurri, sakonera edo sartze-higidura, eta finitu ez den aitzinapen edo murgiltze-aitzinapen, eta mezuan izendatu egiten ditu. Ez du haientzako mugimendurik idazten.

**Ohiko ukapenak:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (ez dago hariztatzeko ezer: leihoan ez dago barraren gainazaletik beherako haranik; hariztaketak MODELATUTAKO hari baten ebaketa egiten du); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (plakatxoa ez da hari-neurrian sartzen: V forma eskatutako arteka baino zabalagoa da); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (haria ardatzetik haratago doa); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (hariaren sakonera bere perdoiaren barruan dago eta harana ezin da gailurretik bereizi: sakondu haria edo estutu perdoia); "the bar's axis stands ... degrees off the spindle ..." (barraren ardatza desbideratuta dago ardatz nagusiarekiko); "the thread would run more than ... turns ..." (hariak bira gehiegi izango lituzke); "threading needs a positive pitch" (hariztaketak hari-neurri positiboa behar du; berdin sakonerarekin edo sartze-higidurarekin).

## Alaka

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Modelatutako alaka bat zeharkatzen duen torneaketa-iraganaldi baten alboko bista.](../../../operation-paths.svg#Chamfering)

**Zertarako:** modeloak dagoeneko duen alaka bati jarraitzea, adierazitako angeluan, torneaketa-plakatxo batekin. Aukeratu Profile Finish (profil-akabera) eragiketaren ordez, modelatutako kono bakar baten ebaketa bere aldetik egiteko, leiho estu baten barruan.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Iraganaldiak | Perdoia | 0.05 |
| Iraganaldiak | Angelua zilindroarekiko | 45° |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

**Ohiko ukapenak:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (modeloa ez da angelu horretako alaka leiho honetan: modelatu aurpegia edo estutu leihoa hartara); "a chamfer of ... degrees is a face - facing is its own kind" (angelu horretako alaka aurpegi bat da: aurpegiketa beste eragiketa mota bat da); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (angelu horretako alaka zilindro bat da: eragiketa mota honek konoak bakarrik onartzen ditu).

## Konikotasuna

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Modelatutako kono batean zeharreko torneaketa-iraganaldi baten alboko bista.](../../../operation-paths.svg#TaperTurning)

**Zertarako:** adierazitako bi diametroren artean modelatutako kono bati torneaketa-plakatxo batekin jarraitzea.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Iraganaldiak | Perdoia | 0.05 |
| Iraganaldiak | Beheko diametroa / Goiko diametroa | 20 / 16 |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

Diametroak modeloak perdoiaren barruan bete behar duen promesa dira.

**Ohiko ukapenak:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (modeloa ez da definitutako konoa: arbastu barra haren inguruan, edo eman konoaren profila modeloari); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (diametro hori ez da neurri bat: konoaren muturrak ardatzean daude, edo ...); "a taper that stands on the axis at both ends is a line, not a part ..." (bi muturrak ardatzean dituen konoa lerro bat da, ez pieza bat).

## Iraganaldi anitzekoa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Torneatutako profil batean zeharreko arbastaketa- eta akabera-iraganaldien alboko bista.](../../../operation-paths.svg#MultiPassTurning)

**Zertarako:** kanpoko profilaren arbastaketa eta akabera eragiketa bakarrean egitea: Profile Rough (profil-arbastaketa) eragiketaren sakonera-mailen segida, eta ondoren soberakina beren artean banatzen duten akabera-iraganaldiak. Aukeratu Profile Rough eta Profile Finish (profil-akabera) bikotearen ordez, erreminta bakar batek biak egiten dituenean.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Iraganaldiak | Perdoia | 0.05 |
| Iraganaldiak | Iraganaldi-sakonera | 0.5 |
| Iraganaldiak | Akaberarako uzten den materiala | 0.25 |
| Iraganaldiak | Akabera-iraganaldiak | 3 |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

**Ohiko ukapenak:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (akabera-iraganaldirik gabeko iraganaldi anitzeko torneaketak materiala zutik uzten du: profila akaberari dagokio); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (hainbeste akabera-iraganaldi leuntze-sekuentzia bat da, ez torneaketa-programa bat: eragiketa mota honek segiden kopurua mugatzen du); eta Profile Rough (profil-arbastaketa) eragiketaren iraganaldi-sakonerari eta akaberarako uzten den materialari buruzko ukapenak.

## Forma

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Arteka kurbatu batean murgiltzen den forma-erreminta baten alboko bista.](../../../operation-paths.svg#FormTurning)

**Zertarako:** modelatutako forma bat (hondo kurbatua duen arteka errebolutzionatua) materialean sartzea, forma horrekin bat datorren koroa artezua duen forma-galga batekin. Aukeratu Groove Rough (arteka-arbastaketa) eragiketaren ordez, hondoa galgak daraman arkua denean.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Iraganaldiak | Perdoia | 0.05 |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

Ez dago sakonerarik ezarri beharrik: modeloak adierazten du, eta koroa erremintatik dator.

**Ohiko ukapenak:** "nothing to form - no surface stands ... down from the bar in this window ..." (ez dago konformatzeko ezer: leiho honetan ez dago gainazalik barratik behera); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (erradio horretako koroa ez da arkurik: hondo laua laban zabal bati dagokio); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (banda bere koroaren irismenetik haratago artezten da: artezu estuago edo egin koroa sakonera txikiagokoa); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (leihoak kalkulu-nukleoak eragiketa bakarrean programatuko dituen baino gainazal konformatu gehiago ditu: zatitu leihoa); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (haranera egokitzen den koroa ardatzean dago edo hura zeharkatzen du: zulo bat da, eta zuloak mandrinaketa-lana dira).

## Mandrinaketa

<!-- catalog:examples:start -->
**Adibide-kasuak**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Lehendik dagoen zulo baten hormari jarraitzen dion mandrinatzeko barra baten alboko bista.](../../../operation-paths.svg#BoringTurning)

**Zertarako:** piezak dagoeneko duen zulo baten barruko hormaren torneaketa, mandrinatzeko barra bat bere puntarekin hormari jarraituz. Aukeratu modeloak duen barne-diametro baterako; modeloa ardatzean solidoa den tokian ukatu egiten du, mandrinaketak ez baitu zulaketarik egiten.

| Fitxa | Ezarpena | Lehenetsia |
|---|---|---|
| Altuerak | Lasaiera Z / Piezaren goialdea Z / Piezaren behealdea Z | pieza gordinaren goialdetik 25 gora / ereduaren goialdea / ereduaren behealdea |
| Iraganaldiak | Perdoia | 0.05 |
| Aitzinapenak | Aitzinapena / Murgiltze-aitzinapena | 1200 / 300 |

Mandrinaketak mantentzen duen neurria barraren puntaren erradiotik dator, eta erradio hori erremintan ezartzen da.

**Ohiko ukapenak:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (ez dago mandrinaketarik egiteko: leihoan ez dago zulorik irekita, ardatza metal solidoa da, eta zulaketa ez da eragiketa honen lana); "the window's bottom stands within the nose's reach of the hole's floor ..." (leihoaren behealdea puntaren irismenaren barruan dago zuloaren hondotik); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (leihoaren goialdea puntaren irismenaren barruan dago sabai batetik: jaitsi goiko Z); "nothing to bore - the window holds no wall off the axis" (ez dago mandrinaketarik egiteko: leihoak ez du ardatzetik kanpoko hormarik).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
