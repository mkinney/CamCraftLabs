+++
title = "Glosarioa"
description = "CamCraft-eko terminoen esanahia, aplikazioak erabiltzen dituen hitzekin, eta termino bakoitza azaltzen duen gidako orria."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Sarrera bakoitzak CamCraft-ek terminoa nola erabiltzen duen azaltzen du, eta hura sakon azaltzen duen gidako orrira estekatzen du. Terminoak alfabetikoki zerrendatuta daude.

**Adaptive.** Milling 2D eragiketa mota bat, eremu bati pasada moldakorretan arbastaketa egiten diona, eta 3D Pocket estrategietako bat ere bada. Ikusi [Eragiketak](@/guide/operations/_index.md).

**Gaitasunak.** `.cps` post-prozesadore batek bere manifestuan deklaratzen duen maskara: 1 fresaketarako eta 2 torneaketarako. Maskararik deklaratzen ez duen post-prozesadorea torneaketarik egiten ez duela ulertzen da; beraz, CamCraft-ek ez du inoiz suposatzen dialekto batek zer ulertzen duen. Ikusi [Post-prozesatzea](@/guide/check-and-post/posting.md#post-processors).

**Eramandako lehengaia.** Konfigurazio batek atzean uzten duen materiala. Geroagoko konfigurazio batek lehengai-iturri gisa har dezake, jatorrizko lehengai gordinaren ordez, egiaztapenak eta aurreko erremintak utzitako materialaren mekanizazioak dagoeneko kendutako materiala kontuan har dezaten. Konfigurazio berriek lehengaia eta piezaren zero-puntua ere har ditzakete konfigurazio aktibotik. Ikusi [Konfigurazioak](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Talka.** Pieza kokatzeko eta lotzeko tresneria jotzen duen mugimendua. Post-prozesadoreak programa osoa egiaztatzen du talken bila, eta mugimenduren batek tresneria jotzen badu, uko egiten dio programa idazteari. Ikusi [Post-prozesatzea](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL datuak.** Cutter location data (ebakitzailearen kokapen-datuak): CAMak sortzen duen erreminta-posizioen zerrenda neutroa, edozein post-prozesadorek G kode bihurtu aurrekoa. Ikusi [Modelotik makinara](@/guide/model-to-machine.md#the-five-steps).

**Dialektoa.** Kontrolagailuaren G kodearen aldaera propioa, post-prozesadorearen script batek idazten duena. Post orriak dialektoak izenez eskaintzen ditu. Ikusi [Post-prozesatzea](@/guide/check-and-post/posting.md#post-processors).

**Proba lehorra.** Programa bat ebaketarik egin gabe exekutatzea (airean egindako ebaketa), alarmak eta mugimendu okerrak segurtasunez aurkitzeko. Ikusi [Modelotik makinara](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** CAD fitxategi natiboak SolidCraft diseinu (`.sc`) bihurtzen dituen bihurgailu bereizia. Ez da CamCraft-en parte. Ikusi [Modelotik makinara](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Eragiketa baten erremintaren ibilbidea kalkulatzen eta egiaztatzen du. Ibilbide segururik egin ezin duen sorkuntza gelditu egiten da, errua duen ezarpena edo geometria izendatzen duen mezu batekin, eta ez du inoiz ibilbide partzialik uzten. Ikusi [Eragiketak](@/guide/operations/_index.md#generating).

**Nahi gabeko ebaketa.** Programaren ebaketa modeloan sartzen den lekuan piezari kendutako materiala. Post-prozesadoreak uko egiten dio nahi gabeko ebaketa duen programari, eta Deviate-k non dagoen erakusten du. Ikusi [Uko bat irakurtzea](@/guide/reference/refusals.md#common-post-refusals).

**Erreminta-etxea.** Ebakitzeko erreminta estutzen duen erreminta-etxea. Erreminta-etxearen profila erreminta-editorean marrazten da edo erreminta-etxeen liburutegitik hartzen da, eta pieza jotzen duen erreminta-etxea abisu gisa markatzen da eragiketan. Gidak xehetasunak ematen ditu [Erremintak eta erreminta-liburutegiak](@/guide/set-up/tools.md#holders-and-profiles) orrian.

**Erreminta-etxearen gorputza.** Erreminta-etxearen gorputza, hau da, bere muturraren gainetik dagoen zatia, erreminta-editorearen Body fitxak marrazten duena. Piezarekiko egiaztatzen da, erreminta-etxearen gainerakoa bezala. Ikusi [Erremintak eta erreminta-liburutegiak](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Motordun erremintak.** Torno baten edo fresaketa-torneaketa zentro baten dorretxoan dagoen erreminta eragindua. Ibilbide batek ardatz nagusiaren C angeluak adierazten dituenean, motordun erreminta bidezko lana da: S hitzak motordun erreminta eragiten du, eta pieza C ardatzean soilik biratzen da. Ikusi [Konfigurazioak](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` komandoak CamCraft MCP zerbitzari gisa eskaintzen du; beraz, AI agente batek interfaze grafikorik gabe gida dezake, leihoak erabiltzen dituen desegin daitezkeen komando berberen bidez. Ikusi [Post-prozesatzea](@/guide/check-and-post/posting.md#headless-posting).

**Fresaketa-torneaketa zentroa.** CamCraft-en, motordun erremintekin fresatu ere egiten duen tornoa (zeregin anitzeko torneaketa-zentro bat), normalean C ardatz batean; beraz, konfigurazio bakarrean fresatzen eta torneatzen du. Setup taldeko Mill-turning aukerak fresaketa- eta torneaketa-eragiketen taldeak erakusten ditu. Makina integratua `millturn.mch` da (Multitasking 5-axis). Hitz bera fresatzeko makina batean egindako torneaketarako ere erabiltzen da batzuetan, baina hori beste konfigurazio bat da: ikusi sarrera hori. Ikusi [Konfigurazioak](@/guide/set-up/setups.md#machines).

**Modeloa.** Pieza deskribatzen duen inportatutako 3D sarea, STEP fitxategia edo SolidCraft diseinua (STL, OBJ, STEP, `.sc` edo `.solidcraft`). Inportatu File taldeko **Model** erabiliz. Ikusi [Lehen exekuzioa](@/guide/getting-started/first-run.md#a-first-toolpath).

**Fitxategi natiboa.** CAD programa baten fitxategi propioa (`.f3d`, `.sldprt`), elementuen historia editagarria duena. CamCraft-ek ez du irekitzen: esportatu STEP formatuan, edo bihurtu Dutchman-ekin. Ikusi [Modelotik makinara](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Eragiketa.** Mekanizazio-urrats bat: erreminta bat, ebaketa egiteko eremu bat eta ebaketa egiteko modua, Geometry, Heights, Passes, Lead in / Lead out, Feeds eta (mota gutxi batzuetan) Machine fitxetan ezarrita. Ikusi [Eragiketak](@/guide/operations/_index.md).

**Pieza.** Mekanizatzen ari den objektu fisikoa. Modeloek deskribatzen dute, lehengaian ebaketa eginez lortzen da, eta Deviate-k mekanizatutako lehengaia harekin alderatzen du. Ikusi [Lehen exekuzioa](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Post-prozesadorea: eragiketak kontrolagailu jakin baten NC programa bihurtzen dituen `.cps` script bat. Konfigurazio batek Post orrian hautatzen du bere post-prozesadorea, edo berea kargatzen du **Load post (.cps)** erabiliz. Ikusi [Post-prozesatzea](@/guide/check-and-post/posting.md#post-processors).

**Fideltasun murriztua.** Inportatzaileak agintzen duena baino sare lodiagoarekin inportatutako STEP modeloa. Modeloaren orriak markatu egiten du, eta programaren atebideak uko egiten dio bermatu ezin dituen epaietan oinarrituta post-prozesatzeari, modeloa urrats-aurrekontu handiagoarekin berriro inportatu arte. Ikusi [Lehen exekuzioa](@/guide/getting-started/first-run.md#a-first-toolpath).

**Ukoa.** CamCraft-ek seguru egin ezin duen ekintza bati uko egitea. Ukatutako post-prozesatze, aldaketa edo sorkuntza batek ez du ezer idazten eta arrazoia adierazten du; ez da kraskadura bat. Ikusi [Uko bat irakurtzea](@/guide/reference/refusals.md).

**Geratzen den materiala.** Aurreko eragiketen ondoren oraindik ebaki gabe dagoen materiala; geroagoko eragiketak eta aurreko erremintak utzitako materialaren mekanizazioa horretatik abiatzen dira. **Frame rest** aukerak bista ebaki gabeko punturik txarrenera eramaten du. Ikusi [Eragiketak](@/guide/operations/_index.md#checking).

**Konfigurazioa.** Pieza makina batean lotzeko modu bat: bere lehengaia, piezaren zero-puntua, makina, post-prozesadorea, kokatzeko eta lotzeko tresneriak, erremintak eta eragiketak. Ikusi [Konfigurazioak](@/guide/set-up/setups.md).

**Konfigurazio-orria.** Konfigurazio baten testu-orri bat, haren erremintak aldaketa-hurrenkeran zerrendatzen dituena, ebaketa-luzerekin, abiadura handiko desplazamenduen luzerekin eta estimatutako denborarekin. **Export setup sheets…** komandoak idazten ditu; post-prozesatzeak ez. Ikusi [Konfigurazioak](@/guide/set-up/setups.md#setup-sheets).

**Single block.** Lerro bat exekutatu eta gero itxaron egiten duen kontrol-modua. Programa berri bat urratsez urrats probatzeko modu segurua da. Ikusi [Programa probatzea](@/guide/fundamentals/proving-out.md).

**Zaharkitua.** Erremintaren ibilbidea jada bere sarrera-datuekin bat ez datorren eragiketa: modeloa, lehengaia, erreminta, piezaren zero-puntua edo eragiketaren beraren ezarpenak aldatu dira ibilbidea sortu ondoren. Eragiketa zaharkitu batek post-prozesatzea blokeatzen du, berriro sortu arte. Ikusi [Eragiketak](@/guide/operations/_index.md#generating).

**Iraganaldi-sakonera.** Pasada bakoitzeko ebaketa-sakonera erremintaren ardatzean zehar; Passes fitxako ezarpen bat da. Ikusi [Eragiketak](@/guide/operations/_index.md#the-settings-tabs).

**Iraganaldi-zabalera.** Ondoz ondoko pasaden arteko alboko distantzia; Passes fitxako ezarpen bat da. Auto aukerak gandorraren legea aplikatzen du, eragiketa motak eskaintzen duenean. Ikusi [Eragiketak](@/guide/operations/_index.md#the-settings-tabs).

**Hegalkina.** Erremintaren puntatik erreminta-etxearen muturreko aurpegira dagoen luzera: artekak gehi kirtena, erremintaren erreminta-etxearen profilean erakusten dena. Ikusi [Erremintak eta erreminta-liburutegiak](@/guide/set-up/tools.md#holders-and-profiles).

**Lehengaia.** Pieza ebaketa bidez ateratzeko erabiltzen den bloke gordina: kutxa bat, zilindro bat edo modelo baten kopia, Setup taldeko **Stock** erabiliz ezarria. Verify-k eta simulazioak bloke horretan egiten dute ebaketa. Ikusi [Konfigurazioak](@/guide/set-up/setups.md).

**Akaberarako uzten den materiala.** Geroagoko eragiketa batek ken dezan piezan uzten den materiala, Passes fitxan **Stock to leave** gisa ezartzen dena. Ikusi [Eragiketak](@/guide/operations/_index.md#the-settings-tabs).

**Erreminta-zenbakia.** Programa batek deitzen duen `T` zenbakia (poltsa-zenbakia ere esaten zaio). Makinan leku horretan kargatutako erremintarekin eta kontrolagailuaren erreminta-taulan erreminta horrek duen errenkadarekin bat etorri behar du. Ikusi [Erremintak eta erreminta-liburutegiak](@/guide/set-up/tools.md).

**Erreminta-konpentsazioa.** Erreminta baten neurtutako luzera (`H`) eta erradioa (`D`), kontrolagailuan haren erreminta-zenbakiaren pean gordeta. Ikusi [Modelotik makinara](@/guide/model-to-machine.md#at-the-machine).

**Erreminta-ardatz nagusia.** Ebaketa-erreminta biratzen duen ardatz nagusia; platerari eusten dion pieza-ardatz nagusia ez bezalakoa. Fresaketa-postprozesadore baten S balioak hori eragiten du. Ikusi [Konfigurazioak](@/guide/set-up/setups.md#machines).

**Erremintaren ibilbidea.** Eragiketa batek sortzen dituen eta eragiketan bertan cachean gordetzen diren ebaketa-erremintaren mugimenduak. **Paths** aukerak cachean dauden ibilbide guztiak batera erakusten ditu. Ikusi [Eragiketak](@/guide/operations/_index.md#generating).

**Torneaketa fresatzeko makinan.** Tornu gisa erabilitako fresatzeko makina: pieza fresatzeko makinaren ardatz nagusian biratzen da, tornuko erremintak mahai gainean daude, eta erreminta bakoitzak bere piezaren zero-puntua du. Lantegi batzuek honi ere "mill-turn" deitzen diote, baina ez da CamCraft-en Mill-turn mota (motordun erremintak tornu batean). CamCraft-ek pieza ardatz nagusian jartzeko modu bat du horretarako fresaketa-konfigurazio batean, MCP bidez soilik ezartzen dena. Pintzaren muturraren eta mahaiko aldameneko erreminten talkak ez dira oraindik egiaztatzen: egiaztatu zeuk lasaiera horiek.

**Egiaztatu.** Programa osoa idatzi aurretik egiten zaion egiaztapena: simulatutako lehengaiak ez du erremintak nahi gabe egindako ebaketarik, mugimendu bakar batek ere ez du lotura-tresneria jotzen, eta mugimendu bakar batek ere ez du gainditzen muntatutako makinak adierazten duen mugarik. Ikusi [Postprozesatzea](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Programa idatzita dagoen laneko koordenatu-sistema. Konfigurazio bakoitzak bat du, eta postprozesadoreak G54 eta G59 arteko etiketa ematen dio. Ikusi [Konfigurazioak](@/guide/set-up/setups.md#work-offset).

**Piezaren zero-puntua.** WCSaren kokapena lehengaian, Setup taldeko **Origin** aukerarekin ezartzen dena. Piezaren zero-puntutik neurtutako altuerek konfigurazioaren zero-puntua irakurtzen dute. Ikusi [Konfigurazioak](@/guide/set-up/setups.md#work-offset).

**Pieza-ardatz nagusia.** Tornu batean edo fresaketa-torneaketa zentro batean platerari eusten dion ardatz nagusia. Torneaketa-sekzio bat haren gainean irekitzen da, eta konfigurazioaren platerarentzat onartutakoa gainditzen duen rpm konstanteko (G97) abiadura baztertu egiten da, ez da mugatzen. Ikusi [Konfigurazioak](@/guide/set-up/setups.md#machines).

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
