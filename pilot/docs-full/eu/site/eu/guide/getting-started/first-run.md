+++
title = "Lehen exekuzioa"
description = "Leihoa, zinta eta erremintaren lehen ibilbidea."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Lehenik nabigatzailean probatzea

Gune honen bertsioak nabigatzailerako bertsio bat duenean, [CamCraft nabigatzailean](@/app.md) estekak ezer instalatu gabe irekitzen du (WebGL2 duen nabigatzaile bat behar du: Chrome, Firefox, Edge edo Safari eguneratua), eta, beraz, behean deskribatzen den leihoa arakatu dezakezu; halakorik ez badu, orri horrek hala dio, eta hasierako orriak zein kasu den adierazten du. Nabigatzaileko bertsioak eredu edo proiektu bat irekitzen du nabigatzailearen fitxategi-hautatzailearekin. Save eta Save As komandoek proiektua deskargatzen dute. Post komandoak programa deskargatzen du Output programa konbinatu bakarrera ezarrita dagoenean; eragiketa bakoitzeko fitxategi bat ukatu egiten da. Lotura-orria, erreminta-zerrenda, mekanizatutako pieza gordinaren STL fitxategia eta erreminta-liburutegiaren esportazioa ere fitxategi gisa deskargatzen dira. Nabigatzaileak oraindik ez duen karpeta edo hautatzaile bat behar duten fitxategi-komandoak (azken fitxategiak, gai-fitxategiak, pieza-euskarrien fitxategiak eta liburutegia, eta esportazio batzuk, hala nola Agie ikuskapen-fitxategia, profil DXF eta erreminta-etxeen fitxategiak) grisez agertzen dira, edo ukatu egiten dira eta arrazoia egoera-lerroan erakusten da. Benetako lanerako, instalatu [mahaigaineko bertsio bat](@/guide/getting-started/install.md).

## Leihoa

Orri honetako lasterbideak Ctrl teklarekin idatzita daude. macOS sisteman, sakatu Cmd haren ordez (Cmd+N, Cmd+O eta abar): CamCraft-ek han komando-teklari lotzen dizkio.

- **Aplikazio-barra** goi-goiko zerrenda iluna da. Ezkerrean CamCraft izena eta menu hauek ditu: **File**, **Edit**, **View**, **Operations**, **Window** eta **Help**; ondoren **Save**, **Undo** eta **Redo** ekintza azkarrak, **Home** botoia (hasiera-orria, behean) eta irekitako dokumentuaren fitxa bat, ixteko botoiarekin. Eskuinean **Donate**, **Feedback**, **Help** eta **Settings** ditu. Menu bakoitza zintaren komando-taula beretik eraikitzen da; beraz, komando bakoitza menu bakarrean dago, eta elkarrizketa-koadro bat irekitzen duen errenkada "…" ikurrarekin amaitzen da. **Operations** menuak Setups, Stock eta Origin, eragiketa-atal bakoitzeko azpimenu bat, Generate, eta Simulate, Paths eta Deviate zerrendatzen ditu. **View** menuak **Panels** azpimenua (arakatzailearen, propietateen, makinen eta AI Chat panelak erakutsi edo ezkutatu, panel-konfigurazioak, diseinua berrezarri) eta **Theme** azpimenua (gaiak, **Browse…** eta kolore-ikusmenaren moduak) ditu. Leihoa estuegia denean, sartzen ez diren menuak **More** menu baten atzera pasatzen dira.
- **Zinta** aplikazio-barraren azpiko txartel bat da. Haren fitxek lanaren hurrenkerari jarraitzen diote: **Setup**, makinak egin dezakeen eragiketa-atal bakoitzeko fitxa bat, **Simulate** eta **Post**. Fresaketa-makina batek Setup, 2D, 3D, Drill, Multi-axis, Simulate eta Post ditu; tornu batek Setup, Drill, Turn, Simulate eta Post. Eragiketa bat irekitzean, haren atalaren fitxa hautatzen da. Talde bakoitzak bere izena botoien azpian du (Setup fitxan File, Setup, Edit eta View; atal-fitxa batean Create, Toolpath, Inspect eta Output; Simulate fitxan Playback, Stock eta View; Post fitxan Output eta File). Egin klik talde baten izenean taldearen komando guztien menua irekitzeko. Gutxienez 800 puntuko altuera duen leiho batean botoiek etiketak dituzte; leiho baxuago batean errenkadak ikonoak soilik erakusten ditu, eta botoi bakoitzaren argibideak haren komandoa adierazten du. Leiho estu batean botoiak estutu egiten dira, gero talde bat botoi bakarrean biltzen da, eta ondoren errenkadaren amaierako **»** menuan; ez da komandorik kentzen. Ezker eta Eskuin teklek fitxen artean mugitzen dute.
  - **Setup:** File taldeak hauek ditu: {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (eredu bat inportatu, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (proiektu bat, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) eta **Save As** (Ctrl+Shift+S). Setup taldeak {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (lan-desplazamendua, work offset) eta {{ <icon name="tools" /> }} **Tools** ditu. Edit taldeak **Undo** (Ctrl+Z) eta **Redo** (Ctrl+Y) ditu. View taldeak **Panels** eta **Theme** ditu. **Panels** botoiak Browser, Properties, Machines eta AI Chat erakusten edo ezkutatzen ditu. **Panel setups...** aukerak panelen antolamenduak gordetzen ditu; **Reset layout** aukerak diseinu lehenetsia berrezartzen du.
  - **Makina-modua** (Fresaketa, Torneaketa, Fresatu eta torneatu) fitxen errenkadaren ezkerrean dagoen botoi bakarra da. Egin klik bertan, eta gero errenkada batean, lan-eremua aldatzeko.
  - **Eragiketa-fitxak** makina-moduaren araberakoak dira. Fresaketak **2D**, **3D**, **Drill** eta **Multi-axis** ditu; tornu batek **Turn** du. Create taldeak eragiketak zerrendatzen ditu. Egin klik eskuineko botoiarekin eragiketa batean hura ainguratzeko (gehienez lau aingura). Toolpath taldeak {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) eta **Delete** ditu. Inspect taldeak {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) eta {{ <icon name="act-frame-all" /> }} **Frame** (F) ditu. Output taldeak **Post** (Ctrl+P) du.
  - Atal-fitxa batek bere eragiketak errenkada batean erakusten ditu. Fitxa estuegia bada, azkenak **More** sarrera baten atzean biltzen dira, eta sarrera horrek guztiak zerrendatzen ditu. Grisez dagoen eragiketa batek bere argibidean adierazten du zergatik.
  - **Simulate:** erreproduzitu erremintaren ibilbidea **Simulate** bidez, konparatu mekanizatutako pieza gordina **Deviate** bidez, erakutsi **Paths**, edo enkoadratu eszena **Frame** bidez.
  - **Post:** {{ <icon name="act-post" /> }} **Post** botoiak programa idazten du; **Save** eta **Save As** botoiek proiektua gordetzen dute.
  - **Search commands** fitxen errenkadaren eskuineko muturrean dagoen eremua da. Sakatu **S** (testu-eremu batek ere teklatua ez duenean) edo egin klik bertan, idatzi izen, fitxa, talde edo menu-bide baten zati bat, eta sakatu Enter edo egin klik errenkada batean komandoa exekutatzeko, edozein fitxatan dagoela ere. Une horretan exekutatu ezin den komando bat grisez zerrendatzen da.
  - **Fold** botoiak zinta bere fitxen errenkadara tolesten du, bistak komandoen errenkadaren lekua irabaz dezan; **Open** botoiak berriro ekartzen du. CamCraft-ek aukera hori gordetzen du hurrengo abiorako.
- **Arakatzaileak** dokumentua zerrendatzen du: {{ <icon name="tree-part" /> }} ereduak, {{ <icon name="tree-setup" /> }} loturak (setup) eta haien {{ <icon name="tree-stock" /> }} pieza gordina, {{ <icon name="tree-machine" /> }} makina, {{ <icon name="act-post" /> }} postprozesatzailea, {{ <icon name="tree-fixture" /> }} pieza-euskarriak eta {{ <icon name="tools" /> }} erremintak, eta {{ <icon name="tree-op-group" /> }} eragiketak.
  - Eragiketa-errenkada bakoitzak egoera-hitz bat du: **current**, **never** (oraindik sortu gabe), **stale**, **review**, **refused** (postprozesatzaileak ukatzen du) edo **blocked**. Arazorik gabeko errenkada batek edo ohartarazpena duen batek bere hitza errenkadaren amaieran erakusten du; stale edo review errenkada batek, edo abisuak dituen batek, abisu-ikur bat ere badu. Refused edo blocked errenkada batek, edo sorrerak huts egin duen batek, errore-ikur bat eta "Show ... in Issues" botoi bat (eragiketaren izenarekin) ditu hitzaren ordez. Botoiak Issues txartela irekitzen du errenkada horretan, eta han azaltzen da arrazoia. Kurtsorea gainean jartzean agertzen den testua egoera-hitzarekin eta eragiketa motarekin hasten da, eta errenkadaren abisuak jasotzen ditu.
  - Errenkadak beren geziekin tolesten dira, eta errenkada bateko begiak ezkutatu edo erakutsi egiten du. Lotura-errenkada bateko aukera-botoiak lotura aktibo bihurtzen du. Arrastatu eragiketa bat programaren hurrenkera aldatzeko: errenkada baten goiko ehuneko 30ean jareginez gero, errenkada horren aurretik jartzen da, eta gainerakoan jareginez gero, atzetik.
  - Teklatuak zuhaitzean funtzionatzen du: gezi-teklek errenkadak zeharkatzen dituzte, Ezkerrera eta Eskuinera teklek tolestu eta zabaltzen dute, Enter teklak errenkada bat irekitzen du klik batek bezala, eta F2 teklak eredu-talde bati izena aldatzen dio.
  - Dokumentuaren erremintak **Tool library** leihoarenak dira - zintako Tools gelaxka, edo arakatzaile honen View menua: erreminta guztiak zerrendatzen ditu, eta bat ireki, editatu eta ezabatzen du. Lotura baten azpian, **Tools in this setup** atalak loturaren eragiketek erabiltzen dituzten erremintak zerrendatzen ditu, beren tresna-zenbakiekin.
  - Loturak makinarik ez duenean, Machine errenkadan **not set** irakurtzen da, abisu-marka batekin; klik eginez gero, makinaren orria irekitzen da.
  - Programak eragiketarik ez duen bitartean, arakatzailearen oineko argibide batek hau dio: "Setup first: machine, stock and work zero, then the operations in program order." (Lehenik lotura: makina, pieza gordina eta pieza-zeroa, ondoren eragiketak programaren hurrenkeran.)
  - Egoera bera, abisu kopurua eta postprozesatzailearen ukapen kopurua erakusten dira Properties bandan, piluletan, arakatzailearen errenkadan eta egoera-lerroan. Postprozesatzaileak ukatzen duen eragiketa batean ez da inoiz "OK" edo "up to date" (eguneratuta) irakurtzen.
- **Propietateen panelak** hautatu duzun edozeren orria erakusten du. Erreminta baten kasuan, erreminta horren ezarpenak erakusten ditu; erreminta-liburutegia arakatzeko, **Tool library** leiho bereizia erabiltzen da (ikus [Erremintak](@/guide/set-up/tools.md)).
- **Ikuste-leihoak** eredua, pieza gordina, erremintaren ibilbideak eta simulazioa erakusten ditu. Arakatzailearen eta propietateen txartelek libre uzten duten lekua da, eta haien azpian marrazten da. Ez du fitxa-barrarik.
- **Mezuak** ikuste-leihoaren behealdean eskuinean agertzen dira, ohar txiki gisa. Mezu arrunt bat segundo batzuen buruan desagertzen da; ukapen bat edo abisu bat, berriz, zuk itxi arte geratzen da. Ukatutako postprozesatzea eta huts egindako inportazioa **Arazoak (Issues)** txartelean ere geratzen dira.
- Behealdeko **egoera-barrak** hiru etiketa erakusten ditu eskuinean: **unitateak**, loturaren postprozesatzaileak erabiltzen duen **piezaren zero-puntua** (adibidez G54, edo `preset 1` Heidenhain postprozesatzaile batean) eta **postprozesatzailea**. Pasatu sagua etiketa baten gainetik zer den irakurtzeko. Barrak ez du eragiketa kopururik erakusten. **Regenerate all stale** atzeko planoan exekutatzen da, aurrerapen-txartel batekin eta **Cancel** botoiarekin, eta leihoa erabilgarri geratzen da.

### Txartelak, tolesturak eta pilulak

Arakatzailea, propietateen panela eta beste panelak txartelak dira, izkin biribilduak, haien arteko tarte txiki bat eta itzal leun bat dituztenak. Lan-eremua SolidCraft-en panel-ostalariaren gainean dabil: txartel bat ireki, itxi, tolestu, tamainaz aldatu, pilatu eta flotarazi dezakezu, eta diseinua panel-konfigurazio gisa gorde (**View > Panels**). Bertsio zaharrago batek gordetako panel-konfigurazioak bihurtu egiten dira kargatzean. Bihurtu ezin den konfigurazio bat ukatu egiten da, haren izena adierazita, eta diseinu lehenetsia mantentzen da; kargatzeak ez du inoiz gordetako fitxategia berridazten, beraz bertsio zaharrago batek oraindik irakur dezake.

Alboko txartel bat tolesten baduzu, bere lekuan geratzen da goiburu-zerrenda gisa: heldulekua, izenburua eta haren egoera testu gisa, eta zabaltzeko gezi bat, bere zutabearen goialdean eta irekitako txartelaren zabalerarekin. Zutabearen gainerakoa bistarentzat geratzen da. Geziaren gainean klik bakar batek txartela berriro irekitzen du leku eta tamaina berean. Tolestutako zerrenda batean klik egiteak edo arrastatzeak ez du bistan ezer hautatzen, ezta bista biratzen ere. Tolestura bista-egoera bat da: ez da komando bat eta ez du ezer gehitzen Undo aukeran.

### Ikuste-leihoan

- Behealdeko erdiko **Display pilula** ikuste-leihoaren tresna-barra da. **Display** botoia du eta, lehenespenez, bista-kontrolak: aurreko, goiko, eskuineko eta bista isometrikoak, orbitatzea, lerratzea, zooma eta dena doitzea. Erremintaren ibilbideak eta alanbre-egituraren etengailua ez daude barra lehenetsian. Erakutsi erremintaren ibilbideak zintako Inspect taldeko **Paths** botoiarekin, eta hautatu alanbre-egituraren itxura Display menuan, **Display mode** atalean. Bi botoiak barran berriro jar ditzakezu. Egin eskuineko klik tresna-barran, edo ireki **Settings > Viewport toolbar**, botoi bat gehitzeko (beste bista batzuk, proiekzioa, erremintaren ibilbideak, alanbre-egitura, Generate, Simulate, Post), bat kentzeko, bat ezkerrera edo eskuinera mugitzeko, edo botoi lehenetsiak leheneratzeko. Barrak 12 botoi har ditzake gehienez. Aukera zuretzat gordetzen da, ez proiektuan. Beste tresnak (Move, Rotate, aurreko objektuak zeharkatuz hautatzea, Orbit, Pan, Zoom, munduaren ardatzak, proiekzioa) Display menuan daude, haren goialdeko **Tools** taldean. Bista estu batean, pilula Display botoira soilik txikitzen da, eta haren menuak tresna-barrako botoiak errenkada gisa zerrendatzen ditu. Ikusgai jarraitzen du bistak gutxienez 128 puntuko zabalera eta 260 puntuko altuera dituen bitartean; hortik behera, bistak ez du ez pilularik ez bista-iparrorratzik erakusten.
- **Measure features** aukerak (Display menuko **Look at** taldeko errenkada bat, **I** tekla, edo Search commands eremuko **Measure**) **Measure** panela irekitzen du. Errenkada markatuta dago tresna aktibo dagoen bitartean; hautatu edo sakatu **I** berriro tresna ixteko. Egin klik pieza baten, pieza-euskarri baten edo pieza gordinaren aurpegi, ertz edo puntu batean: hautaketa batek haren elementua irakurtzen du (aurpegi baten altuera, azalera eta normala, zulo baten diametroa eta sakonera, ertz baten luzera, puntu baten X Y Z), eta bigarren hautaketa batek dX, dY, dZ, distantzia zuzena eta, bi aurpegi lau paraleloren kasuan, haien arteko tartea gehitzen ditu. Irakurketak lotura aktiboaren WCS sisteman (lehenetsia) edo World sisteman ematen dira, eta ereduaren sarea zein zehatza den adierazten dute. Neurtzeak ez du ezer aldatzen eta ez du desegiteko urratsik gehitzen. MCP bidez, `measure` komandoak irakurketa berak ematen ditu.
- Pilularen azpiko **argibide-lerroak** sarrera aktiboa adierazten du. Atsedenean, saguaren ekintzak zerrendatzen ditu. Ukipen-pantailako keinu batek sakatzea, hatz bakarreko orbitatzea, bi hatzeko lerratzea eta atximurkako zooma erakusten ditu. Doitasuneko ukipen-panel bateko keinu batek lerratzea eta atximurkako zooma erakusten ditu. Arrastatzeak dirauen bitartean, lerroak kamera-modua ere adierazten du.
- Goialdeko ezkerreko **altueren legendak** irekita dagoen eragiketaren altuerak zerrendatzen ditu, bakoitza bere kolore eta balioarekin. Z altuera bat plano lau gisa erakusten da bistan. Ardatz birakariko eragiketa batean, erradio bat den altuera errotazio-ardatzaren inguruko zilindro zeharrargi gisa erakusten da, eta haren balioa "R" letraz hasten da.
- Goialdeko ezkerreko **mugimendu-moten legendak** bistak erakusten dituen erremintaren ibilbideen mugimendu motak zerrendatzen ditu (Feed, Plunge, Rapid), bakoitza bere ibilbide-kolorearekin. Ibilbideak erakusten direnean agertzen da, eta Simulate fitxan. Eragiketa baten Heights taldea irekita dagoen bitartean, altueren legendari uzten dio lekua, beraz bi txartelak ez dira inoiz batera agertzen.
- Ibilbide bateko **norabide-geziak** bigarren kolore bateko gezi bete txikiak dira (berde urdinxka ikuste-leiho ilunean). Haien tamaina ia berdina da zoom-maila guztietan, eta ibilbide luze batek gezi bakarra du aitzinapen-tarte luze bakoitzeko.
- Bistaren goialdeko eskuineko **bista-iparrorratzak** sei ardatz-mutur ditu. Egin klik mutur batean ardatz horretan zehar begiratzeko; egin klik berriro kontrako aldetik begiratzeko. **Home** botoiak eszena osoa enkoadratzen du, eta iparrorratzean arrastatzeak bista biratzen du. Bista isometrikoa tresna-barrako **Iso** botoia da. Iparrorratzaren azpiko testu batek piezaren zero-puntu aktiboa eta bista adierazten ditu.
- **Bista lehenetsiak** operadorearen aldetik begiratzen du, aurretik eta goitik (+X, -Y, +Z).
- **WCS page** orriak adierazten du, grisez dagoen laurden-birako botoi baten gaineko testuan, zergatik dagoen grisez. Flip X, Flip Y eta Flip Z errenkadek botoien itxura dute.

### Itxura eta kontrastea

Interfazeak SolidCraft-en paleta, IBM Plex letra-tipoak eta haren kontraste-araua erabiltzen ditu: gai integratuetan, gorputz-testua gutxienez 4.5:1 kontrastearekin irakurtzen da eta bigarren mailako etiketak gutxienez 3:1 kontrastearekin. Irekitako eragiketa-fitxak eta gaitutako botoi nagusiek azentu-betegarri ilunagoa erabiltzen dute, haien etiketek arau hori bete dezaten. **Donate** pilula aplikazio-barrako kontrol soil bat da, barraren tonu berekoa, **Generate** izan dadin ekintza nagusi bakarra. Abisuek, erroreek eta arrakasta-mezuek beren koloreak mantentzen dituzte. Leihoek, elkarrizketa-koadroek eta menuek ertz oso mehea, izkin biribilagoak eta itzala dituzte, eta formularioko kontrolak (kontrol-laukiak, botoiak, goitibeherako zerrendak, zenbaki-eremuak) kit-arenak dira; ezer idatzi gabe uzten duzun zenbaki-eremu batek bere balio zehatza mantentzen du.

Pasatu sagua zintako edozein botoiren gainetik zer egiten duen irakurtzeko. Grisez dagoen eragiketa batek bere argibide-koadroan adierazten du zergatik, adibidez "No tool yet - add one (Setup > Tools)" (oraindik ez dago erremintarik; gehitu bat) edo "No stock yet - set up stock first (Setup > Stock)" (oraindik ez dago pieza gordinik; konfiguratu pieza gordina lehenik).

Windows, Linux eta macOS sistemetarako teklatuko lasterbide eta saguaren keinu guztiak [Teklatua eta sagua](@/guide/getting-started/keyboard-and-mouse.md) orrian daude.

### Hasierako orria

CamCraft fitxategirik adierazi gabe abiarazten duzunean, **Reopen the last project at start** aktibatuta badago (Settings > Appearance), azken itxiera garbian irekita zegoen proiektua berriro irekitzen du. Bestela, hasierako orria erakusten du panelen ordez. Orriak zure azken proiektuak zerrendatzen ditu, berrienak lehenik. Egin klik proiektu batean hura irekitzeko. Jada bere lekuan ez dagoen proiektu-fitxategi bat grisez agertzen da, **(missing)** markarekin; jarri kurtsorea gainean non zegoen ikusteko. Orriak **Open project…**, **New project** eta **Back to the project** ere baditu.

Aplikazio-barrako **Home** botoiak edozein unetan erakusten du orria berriro. Sakatu berriro, edo aukeratu **Back to the project**, zure dokumentura itzultzeko. Orria berez ixten da dokumentua aldatzen denean, adibidez proiektu bat irekitzean. Gorde gabeko aldaketak badituzu, orritik proiektu bat irekitzeak lehenik galdetu egiten du, edozein proiektu irekitzean bezala. Zintak bertsio-zenbakia erakusten du lekua dagoenean.

### Ireki adibide-proiektu bat

Argitalpen-paketeak adibide-proiektuak dakartza programaren ondoko `examples` karpeta batean. Aukeratu {{ <icon name="file-import" /> }} **Open** **Setup** fitxako File taldean, gero **Open example**, eta hautatu proiektu bat. Zerrendak karpeta horretako proiektu-fitxategiak (`.cc` eta `.camproj`) erakusten ditu, izenaren hurrenkeran. Karpetan bat ere ez badago, sarrerak **No example projects** dio. Sarrera ez da agertzen karpeta falta denean, ezta nabigatzaileko bertsioan ere. Gorde gabeko aldaketak badituzu, adibide bat irekitzeak lehenik galdetu egiten du, edozein proiektu irekitzean bezala.

### Ireki fitxategi bat komando-lerrotik

Mahaigaineko exekutagarriak fitxategi bat onartzen du komando-lerroan:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Modelo-fitxategi bat inportatu egiten da; proiektu-fitxategi bat ireki egiten da. Fitxategi-bidearekin batera aukerak jar daitezke. Irakurri ezin den fitxategi batek, luzapen ezezagun batek edo fitxategi-bide bat baino gehiagok `open refused` egoera-mezua sortzen dute, eta proiektu huts bat uzten dute. Ikusi [Komando-lerroa](@/guide/automate/cli.md#open-a-file-in-the-window) onartzen diren luzapenak eta interfaze grafikorik gabeko tresnarekiko aldea ezagutzeko. Azken gordetzeaz geroztik estekatutako modelo-fitxategia aldatu zaion proiektu bat interfaze grafikorik gabe irekitzean, proiektua ireki egiten da hala ere: aldatutako fitxategia berriro inportatzen da, eta irekitzea ez da hutsegitetzat hartzen.

### Dokumentu bat ireki ondoren ikusten duzuna

Dokumentu bat irekitzean, kamera irekitako piezan eta pieza gordinean enkoadratzen da; horrela, orbitatzean piezaren inguruan biratzen da, eta ez aurreko bistaren helburuaren inguruan. Sakatu F edozein unetan berriro enkoadratzeko. Tornu batean, bistaratze-leihoak biraketa-ardatza ezkerretik eskuinera jartzen du, zeharkako karroa gorantz duela (torneaketa eta fresaketa zentro batek, hau da, motordun erremintak dituen tornu batek, fresaketako bista mantentzen du). Honek bista bakarrik aldatzen du, ez piezaren zero-puntua (work offset), ezta postprozesatutako programa ere.

### Eguneratze-oharrak

Mahaigaineko aplikazioak GitHub Releases egiaztatzen du abiaraztean, gehienez behin 24 orduan. Bertsio berriago bat aurkitzen duenean, **Update available: vX.Y.Z** agertzen da zintan. Hautatu argitalpen-oharrak zure nabigatzailean irekitzeko. Abiarazteko egiaztapenak desaktibatzeko, kendu **Check for updates** aukeraren marka **Settings** leihoan.

### Honi buruz

**Settings** leihoak **Honi buruz** atal bat du: CamCraft zer den, mantentzailearen eta biltegiaren estekak, konpilazioaren **Version**, **Build time** eta **Source commit** datuak, hirugarrenen oharretarako eta CamCraft lizentziarako estekak, eta GitHub-eko saio-izen publikoen **Contributors** zerrenda. Zerrenda konpilazioan gordeta dago eta lineaz kanpo erakusten da; zerrendarik gabeko konpilazio batek hala adierazten du. Botak, mantentzailea eta zerrendan ez agertzea eskatu dutenen saio-izenak ez dira zerrendatzen. CamCraft independentea da Autodesk enpresarekiko, zeina HSMWorks marka erregistratuaren jabea baita.

### Gaiak eta pantaila-irakurgailuak

Zintak, bere taldeen izenburuek, eragiketen fitxek eta nabigatzailearen zuhaitzak gaitik hartzen dituzte beren tamainak eta koloreak; beraz, testua eta ikonoak argi irakurtzen dira bai Horizon Day gaian, bai Teal Night gaian. Nabigatzailearen errenkadek, haien begi-etengailuek eta laster-menuko errenkadek irisgarritasun-etiketak dituzte; beraz, pantaila-irakurgailu batek edo proba automatizatu batek izendatu egin ditzake.

**Settings** leihoko **Appearance** orriko gaien zerrendak **Dark** eta **Light** ditu lehenik, eta gero SolidCraft-en itxurako gai integratuak, hala nola Nord, Gruvbox, Tokyo Night eta SolidCraft 95. Gaien zerrenda laburrak (**View > Theme** eta zintako gai-botoia) **More themes…** aukerarekin amaitzen dira, eta horrek orri hori irekitzen du. Gai batek leihoak, menuak eta panelak aldatzen ditu; 3D bistak Dark edo Light gaiaren atzealdea mantentzen du; beraz, erremintaren ibilbideak, mugimenduak eta abisuak berdin irakurtzen dira gai guztietan. **Browse…** botoiak gai-fitxategi bat kargatzen du, CamCraft-en formatu propioan edo SolidCraft-en gai-formatuan. Aktibo dagoen kolore-ikusmenaren moduak irakurri ezin duen gai bat hautatzen duzun unean bertan errefusatzen da, gaiaren izena aipatzen duen mezu batekin ("theme not selected: ..."), eta ez da ezer aldatzen.

### Lerro-zabalera eta antialiasing-a

Ireki **Settings** aplikazio-barran, eta hautatu **Graphics** bistaratze-leihoak nola marrazten duen ezartzeko:

- **Line width** (1, 1.5, 2 edo 3 pt; 1.5 da lehenetsia): erremintaren ibilbideen, altuera-planoen, ingeraden eta ardatzen zabalera ezartzen du. Lerro horiek beti dituzte ertz leunak.
- **Anti-aliasing** (Off, 2x edo 4x; 4x da lehenetsia): modeloen eta pieza gordinaren ertzak leuntzen ditu. 4x aukerak erabiltzen du grafiko-memoria gehien; jaitsi ezazu txip grafiko integratu motel batean. Gailu grafikoak eskaintzen ez duen balio bat erakutsi egiten da, baina ezin da aukeratu.

Bi aukerak hurrengo abiarazterako gordetzen dira.

**Settings** leihoak orri-zerrenda bat du ezkerrean, eta bilaketa-eremu bat, ezarpen bat orri guztietan bilatzen duena. Aukera bat berehala ikusten da, baina **Apply** edo **OK** sakatzen duzunean bakarrik idazten da. **Cancel** botoiak, edo Esc teklak, aldaketa guztiak desegiten ditu. **Restore page defaults** botoiak irekitako orria bere balio lehenetsietara itzultzen du. Ezarpenak ez daude desegiteko historian.

## Issues txartela

**Issues card** bistaren azpian dagoen informazio- eta errore-leihoa da. Panel-ostalariaren txartel bat da, besteak bezala; beraz, ainguratu, tolestu eta flotatzen utz dezakezu. Diseinu berri batean itxita egoten da hasieran, eta itxitako txartel bat pilula gisa agertzen da. Bere fitxa-errenkadak hiru fitxa ditu: **Arazoak (Issues)**, irekitako arazoen kopuruarekin; **Lanak (Jobs)**, martxan eta zain dauden sorkuntzen kopuruarekin; eta **Egiaztapenak (Checks)**. Txartela Issues fitxan irekitzen da.

### Arazoak (Issues)

Issues fitxak errenkada bat du irekitako arazo bakoitzeko. Errenkada bakoitza txosten-txartel bat da: izenburua kausa da, esaldi bakarrean; azpititulua, bere mailaren hitza (failed, stale, review edo note); eta konpontzeko botoi bakarra du. Zabaldu errenkada bat haren xehetasunak ikusteko; **Copy details** botoiak kausa osoa kopiatzen du, eta kausa errenkadaren gaineko argibide-testuan ere badago. Txartelaren **Report** botoiak arazo baten berri emateko leihoa irekitzen du. Bere **Delete** botoiak ez du ezer ezabatzen: arazo bat bere kausa konpontzen denean desagertzen da, eta egoera-barrak hala adierazten du. Huts egindako errenkadak lehenik agertzen dira, eta fitxako zenbakiak errenkada guztiak zenbatzen ditu.

| Kausa | Botoia | Zer egiten duen |
|---|---|---|
| Erreminta ez da egokia eragiketarako | **Choose tool** | Eragiketaren orria irekitzen du, erremintaren errenkadan (Tool) |
| Postprozesatzaileak eragiketa errefusatzen du | **Show warnings** | Eragiketaren orria irekitzen du |
| Eragiketaren azken sorkuntzak huts egin du (gordetako Failed egoera bat, ikusi [Errefusatze bat irakurtzea](@/guide/reference/refusals.md)) | **Regenerate** | Eragiketa berriro sortzen du, haren Generate botoiak egiten duen bezala |
| **Post refused** leiho bat zabalik dago | **Show refusal** | Leiho hori aurrera ekartzen du |
| Erremintaren ibilbidea zaharkituta dago | **Regenerate** | Eragiketa berriro sortzen du, haren Generate botoiak egiten duen bezala |
| Eragiketak irakurtzeko abisuak ditu | **Show warnings** | Eragiketaren orria irekitzen du |
| Eragiketak sarrerari buruzko oharrak bakarrik ditu | **Show warnings** | Eragiketaren orria irekitzen du |
| Lotura (setup) batek ez du makinarik | **Choose machine** | Lotura horren Machine orria irekitzen du |

Inoiz sortu ez den eragiketa batek ez du errenkadarik; nabigatzaileak **never** gisa erakusten du. Errenkadek nabigatzaileak, Properties zerrendak eta egoera-barrak irakurtzen duten eragiketa-egoera bera irakurtzen dute; beraz, laurak beti datoz bat. Txartela da hutsegite baten arrazoia esaten duen leku bakarra: huts egindako sorkuntza batek txartela bere errenkadan irekitzen du, eta zerrenda horrek eta nabigatzailearen errenkadak hara bidaltzen zaituzte. Errefusatze-errenkada batek hor jarraitzen du dokumentua editatu ondoren, eta "The document has changed since." gehitzen du. Errenkada desagertzen da postprozesatze bat ondo ateratzen denean, **Post refused** leihoa ixten duzunean, edo beste dokumentu bat irekitzen edo hasten duzunean.

### Lanak (Jobs)

Jobs fitxak errenkada bat du martxan dagoen sorkuntzarako: eragiketa, zenbat denbora daraman martxan, noraino iritsi den (ehuneko bat, edo urrats bat sortzaileak guztizkorik ematen ez duenean), aurrerapen-barra bat eta **Cancel**. Zain dagoen lan bakoitzak ere **Cancel** botoia duen errenkada bat du. Errenkada bateko Cancel botoiak lan hori bakarrik gelditzen du, eta ilarak aurrera jarraitzen du; bistaren gaineko geruzako **Cancel generation** botoiak, berriz, martxan dagoen lana gelditzen du eta ilara baztertzen du. Haien azpian, fitxak huts egin duten eta errefusatu diren eragiketak zerrendatzen ditu (bakoitzak "see Issues" dio), eragiketa-egoera batek ere erregistratzen ez duen hutsegite bat, bere kausa osoarekin, eta sortuta edo bertan behera utzita amaitu diren azken lanak. Fitxaren etiketak huts egindakoak eta errefusatutakoak bereiz zenbatzen ditu, adibidez "Jobs 0 · 1 failed". Martxan dagoen postprozesatze bat lehen errenkadan agertzen da.

### Egiaztapenak (Checks)

Checks fitxak hiru errenkada ditu: **Collision**, **Machine travel** eta **Fixture**. Bakoitzak hau adierazten du: gainditu du, huts egin du edo ez da exekutatu. Egiaztapen bat gainditzeko, eragiketa guztiek erremintaren ibilbide eguneratua izan behar dute eta ez da ezer aurkitu behar; bestela ez da exekutatu, eta zenbat diren esaten du. Makinarik gabe, ibiltartearen eta pieza-euskarriaren egiaztapenak ez dira exekutatu. Fixture errenkadak bere gorputzak zenbatzen ditu. Talkarik aurkitzen ez badu eta gorputzen bat saltatzen badu, **partly checked** eta "Not checked: ghost (no geometry to read)." (egiaztatu gabe: ez dago irakurtzeko geometriarik) erakusten ditu. Huts egin duen egiaztapen bat fitxaren etiketan agertzen da ("Checks · 1 failed"). Postprozesatzeko langak indarrean jarraitzen du.

### Issues pilula

Tolestu edo itxi txartela, eta **Issues pill** bihurtzen da, bistaren beheko ezkerraldean. Pilulak "Issues" (arazoak) dio, eta ondoren ikur bat eta zenbaketak testu gisa, adibidez "1 failed · 1 note". Irekita dagoen **Post refused** leiho bat bereiz zenbatzen da, "refused" (ukatua) gisa; beraz, "failed" (huts egin du) zenbaketa bat dator arakatzailearen pilulako huts egindako eta ukatutako eragiketekin. Pilulan klik bakarra eginda, txartela berriro irekitzen da. Pilularen ixteko botoiak ez du garbitzen ("Issues cannot be cleared", arazoak ezin dira garbitu): arazoak haien kausak konpontzen direnean desagertzen dira.

<a id="a-first-toolpath"></a>

## Erremintaren lehen ibilbidea

1. **Inportatu modelo bat.** Egin klik {{ <icon name="folder-open" /> }} **Model** botoian eta aukeratu STL, OBJ edo STEP fitxategi bat. Inportatutako sare batek zuloak baditu, modeloaren orrian **Repair mesh** botoia dago; horrek erpinak batzen ditu, zuloak betetzen ditu eta zer aldatu duen jakinarazten du. Barrurantz orientatutako harilkatzea duten STL eta OBJ oskol itxiak inportatzean kanporantz jartzen dira; horrela, haien solido-egiaztapenek piezaren kanpoaldea erabiltzen dute. Hormak falta zaizkiola sareratzen den STEP oskol itxi bat **Incomplete** gisa karga daiteke, ikusteko eta muntaketarako. Haren orriak zuloa zein den esaten du; haren gaineko eragiketa oro ukatu egiten da postprozesatzean. Esportatu berriro modelo osasuntsu bat edo inportatu STL bat; faseta-muga igotzeak ez ditu falta diren hormak konpontzen.
2. **Ezarri pieza gordina.** Egin klik {{ <icon name="tree-stock" /> }} **Stock** botoian. Pieza gordina kutxa bat, zilindro bat edo modelo baten kopia da.
3. **Kokatu lan-zeroa.** Egin klik {{ <icon name="tree-wcs" /> }} **Origin** botoian, programa idazteko erabiltzen den laneko koordenatu-sistema (WCS) ezartzeko.
4. **Gehitu erreminta bat.** Egin klik {{ <icon name="tools" /> }} **Tools** botoian, eta gero **New tool…** botoian. Bete ebaketa-erremintaren mota eta neurria, eta gero aukeratu **Add tool**. Erreminta-etxeei, erreminta-zenbakiei eta `.camtools` liburutegien inportazio eta esportazioari buruz, ikusi [Erremintak eta erreminta-liburutegiak](@/guide/set-up/tools.md).
5. **Gehitu eragiketa bat.** Aukeratu bat eragiketa-talde batetik, adibidez {{ <icon name="op-face" /> }} **Face**, **2D** fitxan. Haren orria fitxa hauekin irekitzen da: Geometry (geometria), Heights (altuerak), Passes (iraganaldiak), Lead in / Lead out (sarrera / irteera), Feeds (aitzinapenak) (eta Machine, mota batzuetan). Mota bakoitzak ezarpenak dituen fitxak bakarrik erakusten ditu.
6. **Sortu.** Egin klik orriaren behealdeko {{ <icon name="act-generate" /> }} **Generate** botoian. **Apply** botoiak editatutako ezarpenak gordetzen ditu ibilbidea sortu gabe; **Clear toolpath** botoiak ibilbidea kentzen du, baina eragiketa mantentzen du.
7. **Egiaztatu.** Erabili {{ <icon name="act-simulate" /> }} **Simulate** programa pieza gordinaren gainean erreproduzitzeko, eta {{ <icon name="tree-stock" /> }} **Deviate** mekanizatutako pieza gordina modeloarekin alderatzeko.
8. {{ <icon name="device-floppy" /> }} **Save** botoiaz gorde proiektua (`.cc`), eta {{ <icon name="act-post" /> }} [postprozesatu](@/guide/check-and-post/posting.md).

Zeregin gehiago: [Lan-fluxu arruntak](@/guide/getting-started/workflows.md).

Lehen pieza osoak, bakoitza makina batean: [Zure lehen router pieza](@/guide/getting-started/first-router-part.md) (xafla-materialak router batean mekanizatzeko lan bat) eta [Zure lehen 4 ardatzeko pieza](@/guide/getting-started/first-4axis-part.md) (3+1 lan indexatua Tormach 770MX batean, microARC 4 batekin). Makina berean, [Zure lehen 4 ardatzeko programa jarraitua](@/guide/getting-started/first-continuous-4axis-part.md) gidan, aitzinapen-mugimenduetan A biratzen duen programa bat postprozesatzen da eta materialik ebaki gabe, airean, exekutatzen da.

## Desegin

Dokumentuko aldaketa oro komando bat da; beraz, Ctrl+Z eta Ctrl+Y teklekin (macOS-en Cmd+Z eta Cmd+Y) atzera eta aurrera egin dezakezu inportazioetan, pieza gordinean, erremintetan, eragiketen ezarpenetan eta loturetan. Gaiaren aldaketak, bista mugitzea, kurtsorea gainetik pasatzea eta simulazioaren erreprodukzio-posizioa ez daude historian sartuta.

Modelo bat inportatu aurretik, irakurri [Unitateak eta koordenatuak](@/guide/reference/units-and-coordinates.md): STL edo OBJ fitxategi batek ez du unitaterik, eta erraza da 25.4 aldiko errore bat ez antzematea.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
