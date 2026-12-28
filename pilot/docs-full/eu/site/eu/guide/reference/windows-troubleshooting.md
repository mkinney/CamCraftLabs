+++
title = "Windows-eko arazoak konpontzea"
description = "Probatu beste grafiko-backend bat, egiaztatu blokeatzen den PC bat eta bildu arazoaren txosten erabilgarri bat."
weight = 6
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Aplikazioa ez da abiarazten edo berehala ixten da

Probatu beste grafiko-backend bat: CamCraft-ek bere leihoa marrazteko erabiltzen duen bidea. Itxi CamCraft, egin klik eskuineko botoiaz haren Windows-eko lasterbidean, hautatu **Properties** eta editatu **Target**. Utzi fitxategi exekutagarriaren bide-izena komatxo artean, eta gehitu aukera ixteko komatxoaren ondoren. Adibidez, bide-izenaren ordez zure instalaziokoa jarrita:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Egin klik **Apply** botoian eta abiarazi lasterbide hori. Probatu backend bat aldiko:

- `--gpu-backend vulkan` aukerak Vulkan erabiltzen du. AMD adaptadore integratu batean, CamCraft-ek dagoeneko probatzen du Vulkan Direct3D 12 baino lehen. Hautaketa automatikoan pantaila beltz geratzen bada, abiarazi aukera honekin.
- `--gpu-backend dx12` aukerak Direct3D 12 erabiltzen du, Windows-en jatorrizko grafiko-interfazea. Txartel diskretu batek, eta ordenagailu eramangarri hibrido batek, lehenik backend hau probatzen dute oraindik.
- `--gpu-backend gl` aukerak OpenGL erabiltzen du, kontrolatzaile batek beste backendekin arazoak dituenean lagun dezakeen beste grafiko-interfaze bat.

Aukera hauek ez dute kontrolatzailerik konpontzen, eta ez dute bermatzen backend bat zure PCan ibiliko denik. Idatzi zein abiarazten diren ondo. Kendu aukera hautaketa automatikora itzultzeko. Izena duen errore-mezu baterako, ikusi [Arazoak konpontzea](@/guide/reference/troubleshooting.md).

## PC osoa blokeatzen da edo pantailak “elurra” erakusten du

Blokeatutako mahaigain batek edo hondatutako irudi batek adieraz dezake grafiko-kontrolatzailea edo hardwarea trabatu egin dela CamCraft bere 3D bista marrazten ari den bitartean. Hori ez da CamCraft-en leihoa soilik ixtea bezalakoa. Sintomak bakarrik ezin du identifikatu osagai akastuna. Txosten batean, txartel grafiko integratua (Radeon) duen mahaigaineko Ryzen 5 bat agertu zen; horrek ez du frogatzen antzeko PC guztiek arazo bera dutenik.

Gorde zure lana probak egin aurretik. Egin egiaztapen hauek ordena honetan, aldi bakoitzean gauza bakarra aldatuz:

1. Instalatu [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) edo [NVIDIA](https://www.nvidia.com/en-us/drivers/) enpresaren grafiko-kontrolatzaile egoki berriena, zure grafiko-hardwarearekin eta Windows bertsioarekin bat datorrena. Berrabiarazi eta saiatu berriro.
2. Plakan integratutako grafikoek PCaren RAM nagusia partekatzen dute. BIOSean **XMP** edo **EXPO** memoria-profil bat gaituta badago, probatu desgaituta, RAMaren ezarpen estandarrekin egiaztatzeko. Idatzi jatorrizko ezarpena, gero berrezarri ahal izateko. Plaka nagusiak **UMA Frame Buffer Size** eskaintzen badu, ohiko **Auto** ezarpena da abiapuntua. Probatu eskuz 2–4 GB esleitzea soilik plakaren fabrikatzaileak onartzen badu eta RAM nahikoa baduzu; erabilgarri dauden aukerak eta tamaina egokiak instalatutako RAMaren araberakoak dira. Diagnostikorako saiakera bat da hau, ez blokeoentzako konponbide frogatua. RAMa grafikoentzat erreserbatzen du eta Windowsentzat gutxiago uzten du. Ikusi [AMDren UMA gida](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Begiratu PCaren edo plaka nagusiaren fabrikatzailearen laguntza-orrian ea BIOS eguneraketarik dagoen. Jarraitu fabrikatzaile horren argibideak zure modelo zehatzerako, eta mantendu elikadura konektatuta eguneraketa osoan zehar.
4. Egiaztatu CPUaren eta grafikoen tenperaturak hardware-fabrikatzailearen mugen arabera. Utzi probak egiteari tenperaturak muga horietatik gora igotzen badira. Egiaztatu hozte-sistema eta eskatu hardwarearen laguntza teknikoa PCak ezegonkor jarraitzen badu.

## PCa bera probatzea

Lehenik gorde lana eta itxi beste aplikazioak. Estres-probek PC ezegonkor bat blokeatu edo berrabiarazi dezakete. Tresna hauek doako edizioak dituzte erabilera pertsonalerako; diagnostikorako aukera gisa aipatzen dira, ez CamCraft-ek gomendatzen dituelako:

| Tresna | Zer egiaztatzen duen |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | RAMa probatzen du USB unitate batetik abiarazi ondoren. Jarraitu USBa prestatzeko bere argibideak; proba-irudia idazteak hautatutako USB unitatea ezabatzen du. |
| [OCCT](https://www.ocbase.com/occt) | CPUaren, RAMaren eta grafikoen egonkortasuna probatzen du, tenperatura monitorizatuz. Exekutatu proba bat aldi bakoitzean. |
| [HWiNFO64](https://www.hwinfo.com/) | Hardwarearen sentsoreak erakusten ditu, CPUaren eta grafikoen tenperaturak barne; berak ez die estres-probarik egiten. |

Proba bat gainditzeak ez du frogatzen osagai edo kontrolatzaile guztiak ondo daudenik. Idatzi erroreak eta tenperaturak, blokeatzen den PC bat behin eta berriz proba bera egitera behartu ordez.

## Zer bidali behar diguzun

Adierazi CamCraft-en **bertsioa**, zure Windows bertsioa, zein backend probatu duzun eta zein urratsetan egin duen huts zehazki. Esan CamCraft bakarrik itxi den ala PC osoak erantzuteari utzi dion. Erantsi errorearen testua eta arazoa erreproduzitzen duen proiektu txiki bat, partekatu badezakezu.

Sakatu **Windows+R**, idatzi `dxdiag`, sakatu **Enter** eta ondoren aukeratu **Save All Information**. Txostenak zure hardware grafikoa eta kontrolatzaileak deskribatzen ditu. **PC name** ere barne hartzen du. Irakurri txostena partekatu aurretik eta kendu argitaratu nahi ez duzun informazio pertsonala.

CamCraft-ek erregistro-fitxategi bat gordetzen du, `%APPDATA%\camcraft\camcraft.log`, eta diagnostiko berak idazten ditu aplikazioa abiarazi duen terminalean. Abiarazte bakoitzak fitxategiari gehitzen dio. Aurkitzeko, sakatu **Windows+R**, idatzi `%APPDATA%\camcraft` eta sakatu **Enter**.

Beste backend grafiko bat probatzeko, ireki **Command Prompt** (`cmd.exe`) eta exekutatu honako hau, zure fitxategi exekutagarriaren bide-izena erabiliz:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Erreproduzitu arazoa eta itxi CamCraft. Partekatu aurretik, begiratu erregistroan informazio pertsonalik dagoen. PC osoa blokeatzen bada, baliteke azken mezuak ez idaztea.

Bidali txostena eta eskuragarri dagoen erregistroa [GitHub-eko arazo (issue)](https://github.com/NeoTech/Camcraft/issues) batean edo [CamCraft-en Discord](https://discord.gg/bBWjkAgX5) zerbitzarian. Bertako txostenak publikoak izan daitezke.

## Windows ARM gailuetan eta makina birtualetan

Windowserako bertsioa x64 konpilazio bat da. ARM gailuetako Windows 11k x64 emulazio bidez exekutatzen du, eta horrek gainkarga gehitzen du. Makina birtualak, gainera, Windowsi eskaintzen dizkioten egokitzaile grafikoen eta kontrolatzaileen mende daude.

Jakinarazitako kasu batean, Parallels ARM makina birtual batek software bidezko errendatzaile batekin exekutatu zuen CamCraft; errendatzaile horrek CPUan marrazten du, eta motelagoa izan zen. Konfigurazio horretan jakinarazitako emaitza bat da, ez beste makina birtual edo ARM PC batzuentzako bateragarritasun-bermea. Adierazi zure txostenean makina birtualaren produktua, Windows bertsioa eta egokitzaile grafikoa.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
