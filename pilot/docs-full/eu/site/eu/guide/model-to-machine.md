+++
title = "Eredutik makinara"
description = "Nola iristen den pieza bat 3D eredu batetik mugitzen ari den makina batera: CAD, CAM, postprozesatzailea, kontrola eta makina, eta non kokatzen diren makina-fitxategia (.mch) eta postprozesatzailea (.cps)."
weight = 0
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Orri honek erabiltzaile berriek lehenik egiten dituzten galderei erantzuten die. Zer da postprozesatzaile bat? Zertan desberdintzen da makina-fitxategitik? Zein postprozesatzaile dagokio nire kontrolari? Zein fitxategi ekartzen dut nire CAD programatik? Non kokatzen da 3D inprimaketa? Atal bakoitzak xehetasunak dituen orrira eramaten du.

<a id="the-five-steps"></a>

## Bost urratsak

Pieza bat bost urratsetatik igarotzen da. Urrats bakoitzak gauza bat ematen dio hurrengoari.

| Urratsa | Zer egiten duen | Adibideak | Hurrengoari ematen diona |
|---|---|---|---|
| 1. **CAD** | Forma marrazten du. Ez daki ezer erreminta edo makinei buruz. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Pieza gordina, piezaren lotura, erremintak eta eragiketak ezartzen ditu. Erremintaren ibilbidea sortzen du, eta gero egiaztatzen du ea nahi gabeko ebaketarik edo talkarik duen. | CamCraft | CL datuak (proiektuaren barruan), `.cc` gisa gordeak |
| 3. **Post** | Erremintaren ibilbide neutroa kontrol jakin baten G kode dialekto bihurtzen du: hitzak, zenbaki-formatua, goiburua, erreminta-aldaketa, hozgarria. | CamCraft-ekin datozen `.cps` postprozesatzaileak | G kodea (`.nc` eta beste luzapen batzuk) |
| 4. **Kontrola** | G kodea lerroz lerro irakurtzen du eta motorrak gidatzen ditu. Marka bakoitzak bere dialektoa hitz egiten du, eta ezagutzen ez duena errefusatzen du. | PathPilot, Mach3 eta Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Exekutatzen ari den programa, operadorearen piezaren zero-puntuekin eta erreminta-konpentsazioekin |
| 5. **Machine** | Ardatzak, ardatz nagusia edo haria, erreminta-aldagailua, mahai birakaria. Makinaren neurriak eta mugek erabakitzen dute zer den posible. | Tormach, Sienci AltMill, Haas | Txirbilak (edo txinpartak) |

CamCraftek 2. eta 3. urratsak egiten ditu. CAD programa batek 1. urratsa egiten du. Lantegiari dagozkio 4. eta 5. urratsak: kontrola makinarekin batera dator.

Postprozesatzailea itzultzaile bat da, besterik ez. Erremintaren ibilbidea okerra bada, postprozesatzaileak kode okerra idazten du, zintzo-zintzo. Horregatik, CamCraftek programa egiaztatzen du postprozesatu aurretik. Ikus [Postprozesatzea](@/guide/check-and-post/posting.md) eta [Postprozesatzailearen eta makinaren berezitasunak](@/guide/fundamentals/post-and-machine.md).

## Elkarrizketa-programazioa: lasterbidea makinan

**Elkarrizketa-programazioak** 1etik 3ra bitarteko urratsak saltatzen ditu. Kontrolean, langileak inprimaki bat betetzen du lan sinple baterako (bloke baten aurpegiketa, hutsune angeluzuzen bat, zirkunferentzia batean banatutako zuloen zulaketa, hariztadura baten mekanizazioa), eta kontrolak berak idazten du G kodea. Ez dago CAD eredurik, ez CAMik, ez postprozesatzailerik.

- **Egokia da:** ale bakarreko lan azkarretarako eta forma sinpleetarako. Azkarra da makinan, eta ez da ordenagailurik behar.
- **Erabili CAD eta CAM, ordea, hauetarako:** benetako 3D formak, eragiketa asko, errepikatzen diren piezak, eta ebaketa egin aurretik simulatu eta erremintak piezan nahi gabe egindako ebaketarik dagoen egiaztatu nahi duzun edozer.

Elkarrizketa-kontrolen adibideak dira PathPilot-en elkarrizketa-modua (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS eta Sodick hari-kontrol baten elkarrizketa-aldea. Lantegi askok biak erabiltzen dituzte: elkarrizketa-modua lan azkarretarako, eta CAM gainerakoetarako. CamCraftek ez du elkarrizketa-kontrol bat ordezkatzen.

## CNC makina motak

Bost urratsak berdinak dira makina mota guztietan. Aldatzen dena da makinak materiala nola kentzen duen, eta, beraz, zein eragiketa, makina-fitxategi eta postprozesatzaile behar dituzun. [Makina motak](@/guide/check-and-post/machines.md) orrian dago mota bakoitzak zer onartzen duen.

| Mota | Materiala nola kentzen duen | Makinen adibideak | CamCraften |
|---|---|---|---|
| Fresatzeko makina (3 ardatz) | ebaketa-erreminta birakari bat, pieza finko | Tormach 770MX eta 1100MX, Haas VF-2, Makera Carvera, LinuxCNC fresatzeko makinak | Bai |
| Fresatzeko makina, 4. edo 5. ardatza duena | ebaketa-erreminta bat, gehi mahai birakari bat (plater zatitzailea) edo buru inklinagarri bat | Tormach, microARC 4 batekin | Bai: 3+1, 4 ardatz eta 5 ardatz (ikus [Ardatz anitzeko mekanizazioa](@/guide/multi-axis/_index.md)) |
| Router-a | ardatz nagusi azkar bat mahai lau handi baten gainean | Sienci AltMill, Tormach 24R | Bai |
| Tornua | erreminta finko bat, pieza biraka | Tormach 8L, 15L, 15LX | Bai: torneaketa (ikus [Torneaketa](@/guide/operations/operations-turning.md)) |
| Plasma | arku elektriko bat xafla zeharkatuz | Tormach 1300PL | Bai (ikus [Plasma](@/guide/operations/operations-plasma.md)) |
| Ur-zorrotada | presio handiko ur eta urratzaile zorrotada bat | Zuk idazten dituzun ur-zorrotadako makina-fitxategiak | Waterjet Profile eragiketa (ur-zorrotadako profila) eta `waterjet-iso.cps` postprozesatzailea. Ez da ur-zorrotadako makina-fitxategirik banatzen. Ikus [Ur-zorrotada](@/guide/operations/operations-waterjet.md). |
| Harizko elektrohigadura | hari mehe batetik sortutako txinpartak, pieza uretan | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Bai: Wire Contour. Hari-postprozesatzaileak [Postprozesatzea](@/guide/check-and-post/posting.md#post-processors) atalean zerrendatuta daude. Ikus [EDM](@/guide/operations/operations-edm.md). |
| Sartze bidezko elektrohigadura | forma emandako elektrodo batetik sortutako txinpartak | ISO estiloko hitzak dituen sartze bidezko edozein elektrohigadura-makina | `sinker-edm.mch` txantiloi generiko bat eta `sinker-iso.cps` postprozesatzailea. Bere EDM kodeak zuk bete behar dituzu. |

## 3D inprimaketa beste bide bat da

Pieza bat ebaki beharrean **inprimatzeko**, katea hau da: **CAD, gero STL (edo 3MF), gero laminatzaile bat, gero inprimagailua**. Laminatzaileak eredua geruzatan zatitzen du eta inprimagailuaren G kodea idazten du. Hori **CamCraften eremutik kanpo** dago. CamCraftek ebaketarako erremintaren ibilbideak egiten ditu, ez inprimatzeko geruzak.

- **Kode irekiko laminatzaileak:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Laminatzaile komertzialak:** Simplify3D. Erretxina-inprimagailuetarako: Lychee Slicer eta Chitubox.

Inprimagailu-fabrikatzaile gehienek horietako bat gomendatzen dute. Erabili zure inprimagailurako profila duena.

<a id="design-files-native-and-neutral"></a>

## Diseinu-fitxategiak: natiboak eta neutroak

CAD programa bakoitzak bere fitxategi **natiboa** gordetzen du. Elementuen historia osoa dauka (oraindik editatu ditzakezun bozetoak, estrusioak eta biribiltzeak). Fitxategi **neutro** batek, STEP adibidez, azken forma bakarrik dauka, eta horregatik edozein programak irakur dezake.

| Fitxategia | Jatorria | Mota | CamCraften irekitzen da? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Natiboa | Bai, zuzenean |
| `.step`, `.stp` | Edozein CAD programa (esportazioa) | Neutroa, forma bakarrik | Bai, zuzenean |
| `.f3d` | Fusion | Natiboa | Ez. CamCraftek ez du onartzen, eta mezuan formatu hori berariaz aipatzen du. Esportatu STEP, edo bihurtu Dutchman-ekin. |
| `.sldprt`, `.sldasm` | SolidWorks | Natiboa | Ez. Esportatu STEP, edo bihurtu Dutchman-ekin. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Natiboa | Ez. Esportatu STEP, edo bihurtu Dutchman-ekin. |
| `.stl`, `.obj` | 3D inprimaketa, eskaneatzeak | Triangeluak bakarrik | Bai, baina ez dago benetako kurbarik ez aurpegirik. Ikus [Lehen exekuzioa](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D planoak | 2D profilak | Bai, pieza gordinaren gaineko profil gisa. Ikus [Kokatu DXF profil bat](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logotipoak, errotuluak | 2D grafiko bektorialak | Bai, pieza gordinaren gaineko profil gisa, MCP eta script bidezko `import_svg` komandoekin. Mahaigaineko leihoak ez du oraindik SVGrako menu-elementurik. |

Bi bide daude beste norbaiten CAD programatik abiatzeko:

- **Esportatu STEP.** Forma bakarrik gordetzen du, eta edonon funtzionatzen du.
- **Bihurtu Dutchman-ekin.** Historia editagarria gordetzen du SolidCraften.

**Dutchman** CAD fitxategi natiboak SolidCraft diseinu bihurtzen dituen bihurgailu bereizia da. Hainbat CAD programaren fitxategi natiboak irakurtzen ditu, eta SolidCraft diseinu bat (`.sc`) idazten du. Elementu editagarriak gordetzen ditu baliokidea dagoen tokietan, eta azken forma gordetzen du baliokiderik ez dagoen tokietan. Gero, SolidCraftek diseinua editatzen du eta CamCraftek pieza mekanizatzen du. Dutchman garapen-fase goiztiarrean dago: egiaztatu haren emaitza, zer pasatu den ikusteko. Ez da CamCraften parte.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Nork zein urrats betetzen dituen

| Software-multzoa | CAD | CAM | Postprozesatu | Kontrola | Makina | Oharra |
|---|---|---|---|---|---|---|
| SolidCraft eta CamCraft | Bai | Bai | Bai | | | Bi aplikazio. CamCraftek `.sc` eta STEP zuzenean irekitzen ditu, eta bere postprozesatzaileak dakartza. |
| Fusion | Bai | Bai | Bai | | | Aplikazio bakarra diseinurako, CAMerako eta postprozesatzaileetarako. |
| SolidWorks eta CAM gehigarri bat | Bai | Bai | Bai | | | CAD SolidWorks-ena. CAM eta postprozesatzaileak gehigarriarenak. |
| Tormach eta PathPilot | | | | Bai | Bai | Makinaren fabrikatzaileak kontrola ere ematen du. PathPilot LinuxCNC-n oinarrituta dago. |
| Mach3 edo Mach4 | | | | Bai | | PC bidezko kontrol-programa bat, zaletuen makina eta berritutako makina askotarako. Mugimendu-txartel bat behar du. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Makina-fitxategia eta postprozesatzailea: bakoitzak zeri erantzuten dion

Bi fitxategiek makinaren aldea deskribatzen dute, baina irakurle desberdinentzat. **Makina-fitxategia** CamCraftentzat da. **Postprozesatzailea** kontrolarentzat da.

**Makina-fitxategia (`.mch`): "Zer egin dezake fisikoki makina honek?"**

- Ardatzen ibiltarteak eta mugak (X, Y, Z, A eta B ardatz birakariak, U eta V hari-ardatzak).
- Zinematika: non dagoen ardatz birakari bat eta zein noranzkotan biratzen den.
- Ardatz nagusiaren biraketa-abiaduraren tartea eta potentzia, eta aitzinapen-mugak.
- Erreminta-aldagailuaren tamaina.
- Harizko elektrohiguradurarako: bere EDM kodeak eta hariaren datuak.
- CamCraftek makina horretarako zein postprozesatzaile eskaintzen duen, fitxategiak bat adierazten duenean.

CamCraftek planifikatzeko eta egiaztatzeko erabiltzen du. Makinak irits ezin daitekeen ibilbidea baztertu egiten du. **Show work envelope** aukerak makinaren ibiltartea ingerada gisa marrazten du bistan. Adibide bat `assets/machines/tormach-770mx-microarc4.mch` da. Ikus [Makina motak](@/guide/check-and-post/machines.md).

**Postprozesatzailea (`.cps`): "Nola nahi du kontrol honek idatzita?"**

- G, M eta T hitzak, eta horietatik zein onartzen dituen kontrolak.
- Zenbaki-formatua (puntu dezimala, digituak, inch edo mm).
- Programaren goiburua, erreminta-aldaketa, hozgarria eta programaren amaiera.
- Arkuak (I/J edo R), ziklo finkoak eta piezaren zero-puntuak (work offset).
- Dialektoaren xehetasunak, hala nola Heidenhain Klartext ala DIN/ISO.

Adibide bat `assets/posts/tormach.cps` da. Ikus [Postprozesatzea](@/guide/check-and-post/posting.md#post-processors).

Postprozesatzaile batek makina askotarako balio dezake. Adibidez, hainbat makina-fitxategik Tormach PathPilot postprozesatzailea partekatzen dute. Makina batek bere kontrolak ulertzen duen postprozesatzailea behar du. Makina-fitxategi bat izateak bakarrik ez du esan nahi dagokion postprozesatzailea dagoenik.

## Erremintak: postprozesatzaileak behar duen hirugarren gauza

Piezaz eta makinaz gain, CAMek zure **ebaketa-erremintak** behar ditu: diametroa, hortz-kopurua, izkinako erradioa, luzera eta erreminta-etxea. Kontrolak bere **erreminta-taula** du: biltegiko posizio-zenbakiak, eta berak neurtutako luzerak eta diametroak. Erremintaren **zenbakiak** lotzen ditu biak. Postprozesatzaileak `T5 M6` idazten du, eta kontrolak 5 zenbakiko erreminta bilatzen du.

| CamCraften | Inportatzea eta esportatzea |
|---|---|
| Erreminta arrunten **katalogo** integratu bat, bertatik aukeratzeko | `.camtools`: CamCraften liburutegi propioa, erreminta-etxeekin |
| Zure **liburutegia**: gorde erremintak eta berrerabili proiektuetan | `.csv`: Tormach PathPilot-en erreminta-taula |
| **Erreminta-etxeak**: aukeratu erreminta-etxeen liburutegitik, edo marraztu erreminta-etxearen profil bat | `.TCM`: Hurco WinMax-en erreminta-liburutegia |
| Zure makinaren biltegiko posizioekin bat etortzeko ezartzen dituzun **erreminta-zenbakiak** | |

Kontroladore baten taula inportatzean, haren erreminta-zenbakiak ere ekartzen dira, eta, hala, postprozesatutako programek erreminta egokiak deitzen dituzte. Ikus [Erremintak eta erreminta-liburutegiak](@/guide/set-up/tools.md), urratsak, inportatzeko moduak eta mugak ezagutzeko.

## Zer sartzen den CamCraften eta zer ateratzen den

| | Inportatzen du | Esportatzen du |
|---|---|---|
| **Piezaren eredua** | STEP, `.sc`, STL, OBJ | Proiektuan geratzen da |
| **Profilak** | DXF, SVG | Proiektuan geratzen da |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, erremintaren gorputzaren ereduak | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch` makina-fitxategiak | Proiektuan editatu eta gordetzen da |
| **Fixtures** | Tornuzilen eta pieza-euskarrien ereduak. Ikus [Piezaren lotura](@/guide/set-up/workholding.md). | |
| **Program** | | G kodea, aukeratutako postprozesatzailearen bidez, eta lotura-orriak |
| **Proiektua** | `.cc` (fitxategi zaharragoak: `.camproj`) | `.cc` (goiko guztia fitxategi bakarrean; `.camproj` fitxategi bat ere ireki daiteke oraindik) |

## Makina eta postprozesatzaile bikoteak

Makina-fitxategi eta postprozesatzaile hauek CamCraftekin batera datoz. Makina-fitxategi bat abiapuntu bat da: egiaztatu haren ibiltartea, erremintak eta tarte librea zure makinarekin alderatuz. Zerrenda osoa [Postprozesatzea](@/guide/check-and-post/posting.md#post-processors) atalean dago.

| Makina | Kontrola | Makina-fitxategia | Postprozesatu | Egoera |
|---|---|---|---|---|
| Tormach 770MX, microARC 4 batekin | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Barne dator |
| Tormach 1300PL plasma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Barne dator |
| Sienci AltMill 2x4, 4x4 eta 4x8 | grblHAL | `sienci-altmill-4x4.mch` eta beste bi tamainak | `grblhal.cps` | Barne dator |
| Haas fresatzeko makinak | Haas | `haas-vf2.mch` eta beste batzuk | `haas.cps` | Barne dator |
| Heidenhain kontrola duen fresatzeko makina | Heidenhain TNC (DIN/ISO) | Berariazkorik ez | `heidenhain.cps` | Barne dator |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Barne dator |
| LinuxCNC fresatzeko makina | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Barne dator |
| Mach3 fresatzeko makina | Mach3 | Mach3 garaiko txantiloiak: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Barne dator. Hautatu postprozesatzailea eskuz eta egiaztatu instalatutako kontrola. |
| Mach4 fresatzeko makina | Mach4 | Berariazkorik ez | `mach4.cps` | Barne dator |
| Sodick ALC400G harizko elektrohigadura | **Baieztatu gabe.** Postprozesatzailea Mark 21 / EX21 kontrolerako idatzita dago. | `sodick-alc400g.mch` | `sodick-wire.cps` | Barne dator. Hautatu postprozesatzailea eskuz. Ez da baieztatu ALC400G kontrola Mark 21 postprozesatzailearekin bat datorrenik. |
| Sodick LN2W harizko elektrohigadura (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Barne dator. Milimetrotan bakarrik. Ebaketa egin aurretik, ordeztu adibideko teknologia-balioak (baldintzak, gidarien altuerak) zure kontrolaren balioekin. |
| Brother HS-70A harizko elektrohigadura | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Zirriborroa da, kontrol batean egiaztatu gabea. Sartu ibiltarteak eta ordeztu adibideko baldintzak. Irakurri `docs/user-guide/brother-hs70a-first-test.md` lehen ebaketaren aurretik. |

## Zein postprozesatzaile aukeratu behar dut?

1. **Aurkitu zure kontrola.** Begiratu kontrolaren hasierako pantailan edo identifikazio-plakan marka eta modeloa: adibidez Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL edo Sodick LN2W. Makinaren marka ez da nahikoa: router modelo bera kontrol desberdinekin saldu daiteke.
2. **Erabili zehatz-mehatz bat datorrena.** CamCraft-ek kontrol horretarako postprozesatzaile bat badu, erabili. Erabili dagokion makina-fitxategia, halakorik dagoenean.
3. **Bestela, aukeratu dialekto hurbilena.** Fanuc estiloko fresatzeko makina gehienek Fanuc postprozesatzailearen irteera irakurtzen dute. LinuxCNC eta PathPilot oso antzekoak dira. Siemens eta Heidenhain kontrolek beren postprozesatzaileak dituzte.
4. **Lehenik, aireko ebaketa.** Postprozesatzaile bat probatzen duzun lehen aldian, egin ebaketa airean (ardatz nagusia geldirik, Z altxatuta). Idatzi kontrolak baztertzen duen edo abisua ematen duen lerro bakoitza.
5. **Oraindik ez dago egokirik?** Galdetu [CamCraft Discord](https://discord.gg/bBWjkAgX5) zerbitzarian edo ireki gai bat (issue). Eman kontrolaren modeloa eta haren mezuak. Deskribatu kontrolak zer behar duen. Ez bidali beste CAM software batzuek egindako programak.

<a id="at-the-machine"></a>

## Makinan

Programa idatzita dago. Metalean ebaketa egin aurretik, hiru gauza egiten dira kontrolean.

1. **Kargatu programa.** Erabili USB memoria bat, sareko karpeta partekatu bat edo DNC. Makina batzuek SD txartela onartzen dute. PathPilot, Mach4 eta LinuxCNC kontrolek fitxategia zuzenean irekitzen dute. Industria-kontrolek programa-zenbaki bat edo fitxategi-izen jakin bat behar izan dezakete.
2. **Ezarri piezaren zero-desplazamendua eta erremintaren luzerak.**
   - **Piezaren zero-desplazamenduak** (`G54` eta besteak) pieza-zeroa non dagoen adierazten du. Aurkitu ertz-bilatzaile batekin edo haztagailu batekin.
   - **Erremintaren luzerak** erremintaz ukituz hartzen dira, edo erreminta-neurgailu batekin neurtzen dira, eta kontrolaren erreminta-taulan gordetzen dira, erreminta-zenbaki bakoitzaren azpian.
   - CamCraft-en lotura-orriak adierazten du programak zer zero eta zer erreminta espero dituen. Ikus [Lotura-orriak](@/guide/set-up/setups.md#setup-sheets).
3. **Egiaztatu.** Egin **aireko ebaketa** bat piezaren gainetik (hutseko proba, dry run). Ondoren, exekutatu **single block** moduan, lehen mugimenduetarako **feed override** jaitsita, eta izan esku bat aitzinapena gelditzeko botoitik (feed hold) hurbil. Egiaztatu lehen murgiltzea eta erreminta-aldaketa bakoitza programari jarraitzen utzi aurretik. Ikus [Programaren egiaztapena](@/guide/fundamentals/proving-out.md).

## Nola lagundu dezakezun CamCraft-ek zure makina onar dezan

Makina eta postprozesatzaile berri gehienak beren kontrolak zer egiten duen kontatzen diguten jabeengandik datoz. Benetako makinetan egindako egiaztapenak dira lor dezakegun frogarik onena.

**Partekatu, mesedez:**

- **Zure makina eta kontrola:** marka, modeloa, kontrolaren modeloa eta software-bertsioa, hasierako pantailatik edo identifikazio-plakatik hartuta.
- **Fabrikatzailearen eskuliburuak:** programazio- edo eragiketa-eskuliburuak eta makinaren edo kontrolaren fabrikatzailearen G, M eta T kodeen zerrendak, PDF edo esteka gisa.
- **Zure kontrolak zer onartzen duen**, zure hitzetan. Adibidez: "alarma ematen du G21 kodearekin", "Z0 nahi du hariztaketaren aurretik", "arkuek R behar dute, ez I/J".
- **Alarma-mezu zehatzak**, eta bakoitza eragin zuen lerroa.
- Bidaltzen dizkizugun CamCraft programen **aireko ebaketen eta hutseko proben (dry run) emaitzak**.
- **Zure makinaren zenbakiak:** ibiltarteak, ardatz nagusiaren abiadura-tartea, erreminta-aldagailuaren tamaina, ardatz birakarien antolamendua, gidarien altuerak.

**Ez partekatu, mesedez:**

- Beste CAM software batzuek egindako programak.
- Beste CAM produktu batzuen postprozesatzaile-fitxategiak.
- Beste CAM software batzuen pantaila-argazkiak edo dokumentuak.
- Konfidentzialtasun-akordio (NDA) baten pean dagoen edozer, edo beste inori pasatzeko baimenik ez duzun fitxategiak.

CamCraft "clean-room" metodoz eraikitzen da. Makinaren fabrikatzailearen dokumentuetatik eta zure makinaren portaeratik ikas dezake. Inoiz ez du ikasten beste CAM produktu baten kodetik edo irteeratik.

Bidali [CamCraft Discord](https://discord.gg/bBWjkAgX5) zerbitzarira, edo ireki gai bat (issue) [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues) biltegian.

## Entzungo dituzun hitzak

Termino hauek [glosarioan](@/guide/reference/glossary.md) ere badaude.

| Terminoa | Esanahia |
|---|---|
| **STEP** (`.step`, `.stp`) | CAD eta CAM programa gehienek irakurtzen duten 3D modelo-formatu neutroa. |
| **Jatorrizko fitxategia** (`.f3d`, `.sldprt`) | CAD programa baten berezko fitxategia, elementuen historia editagarria duena. |
| **Dutchman** | Jatorrizko CAD fitxategiak SolidCraft diseinu bihurtzen dituen bihurgailua. |
| **`.sc`** | SolidCraft diseinu-fitxategia. CamCraft-ek zuzenean irekitzen du. |
| **CL datuak** | Cutter location (fresaren kokapena): CAMek edozein postprozesaturen aurretik sortzen duen erreminta-posizioen zerrenda neutroa. |
| **G kodea** | Kontrolak exekutatzen duen testu-programa, lerro bakoitzean mugimendu edo komando bat duena. |
| **Dialektoa** | Kontrol jakin baten G kode aldaera. Bi kontrol ez datoz beti bat hitz beraren esanahian. |
| **Work offset** (`G54` eta besteak) | Pieza-zeroa mahaian non dagoen; operadoreak ezartzen du makinan. |
| **Erreminta-konpentsazioa** (`H`, `D`) | Erreminta baten neurtutako luzera eta erradioa, kontrolean haren erreminta-zenbakiaren azpian gordeta. |
| **Biltegiko posizioa edo erreminta-zenbakia** | Programak deitzen duen `T` zenbakia. Makinan leku horretan kargatutako erremintarekin bat etorri behar du. |
| **Single block** | Kontrolak lerro bat exekutatzen du, eta gero itxaron egiten du. Programa berri bat urratsez urrats probatzeko modu segurua da. |
| **Hutseko proba (dry run) edo aireko ebaketa** | Programa ebaketarik egin gabe exekutatzea, alarmak eta mugimendu okerrak modu seguruan aurkitzeko. |

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
