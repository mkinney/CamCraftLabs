+++
title = "Eragiketen ordena"
description = "Nola ordenatu lan baten eragiketak, eta nola laguntzen dizun CamCraft-ek ordena egiaztatzen."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Programa baten ordena mekanizazio-erabaki bat da, eta CAMeko trebetasun nagusietako bat da. Eragiketa berak beste ordena batean azkarrago ebaki, hobeto eutsi, akabera finagoa utzi edo erreminta bat apurtu dezake. CamCraft-ek arakatzaileak erakusten dituen ordenan postprozesatzen ditu eragiketak; beraz, zuk aukeratzen duzun ordena da makinak exekutatzen duena.

## Printzipioak, eta zergatik

- **Aurpegiketa lehenik.** Aurpegiketak datum lau bat eta Z ezagun bat sortzen ditu. Ondorengo sakonera guztiak zuk ebakitako gainazal batetik neurtzen dira, ez zerraren ebaketa zakar batetik.
- **Arbastu akabera eman aurretik.** Arbastatzeak material gehiena kentzen du eta soberakin uniformea uzten du. Ondoren, akabera-pasadak karga arin eta konstantearekin ebakitzen du, eta horrek flexioa eta erremintaren higadura egonkor mantentzen ditu, eta gainazala uniforme.
- **Ebaketa astunak pieza zurruna den bitartean.** Kendu material-kantitate handia lehengaia oraindik bloke solidoa den bitartean. Pareta meheak, nerbio altuak eta abatz txikiak azkenerako uzten dira, bakarrik zutik geratzen direnean flexionatu eta bibratu egiten baitute, eta ebaketaren eraginez mugi daitezkeelako.
- **Erreminta handiak lehenik, gero erreminta txikiak haiek utzitakorako.** Ebakitzaile handi batek azkar garbitzen du, baina ezin da izkina estuetan sartu. Gero, txikiago batek geratzen dena bakarrik garbitzen du; beraz, denbora gutxi ematen du ebakitzen eta gutxiago higatzen da.
- **Zuloak etapaka.** Lehenik markatu edo zentratu, barautsa zentratuta has dadin; gero egin zulaketa; eta ondoren otxabutu, egin mandrinaketa, hariztatu hariztatzeko ardatzarekin edo fresatu haria. Leku berean dagoen hutsune baten aurretik ala ondoren zulatu, txirbila ateratzearen eta beste aldetik irtetearen araberakoa da: lehenik zulatzeak hasierako zulo bat ematen dio hutsunearen ebakitzaileari; ondoren zulatzeak, berriz, esan nahi du barautsak hondo laua aurkitzen duela, eten bat duen baten ordez.
- **Alakak eta bizar-kentzea azkenik.** Kamustu ertz bat hura osatzen duten aurpegiak amaitu ondoren soilik; bestela, hurrengo pasadak bizar berria uzten du edo alaka kentzen du.
- **Erreminta-aldaketak ala elementuka taldekatzea.** Erreminta baten eragiketa guztiak batera egiteak erreminta-aldaketak aurrezten ditu. Elementu baten eragiketa guztiak batera egiteak birkokatzea aurreztu dezake, eta elementuaren arbastatzea eta akabera denboran hurbil mantentzen ditu. Bietako batek ere ez du beti irabazten: hobetsi aldaketa gutxiago, bat etorri behar duten pasaden artean pieza mugitzen edo hozten ez bada.
- **Taldekatu konfigurazioka.** Egin lehen konfigurazioan bigarrenak pieza eusteko eta kokatzeko behar duen guztia: datum-aurpegi garbi bat, ertz eskuadratu bat, kokatzeko mandrinaketa bat. Ikusi [Konfigurazioak](@/guide/set-up/setups.md).
- **Torneaketa.** Egin muturraren aurpegiketa, arbastu kanpoaldea, eman kanpoaldeari akabera, egin artekak, egin haria eta gero moztu pieza. Egin barruko lanak (zulaketa eta mandrinaketa) arteka sakonek edo irtengune luze batek pieza ahuldu aurretik.
- **Ardatzaniztuna.** Taldekatu inklinazio edo indexazio-angelu bera duten pasadak, eta ordenatu indexazioak ardatz birakariak ahalik eta gutxien ibil dadin.

Ohiturak dira, ez legeak. Pieza mehe eta luze bati baliteke hobe izatea akabera programaren erdian ematea, zurrun manten dadin, eta baliteke material bigun batek akabera bereizirik batere ez behar izatea. Aukeratu aurrean duzun piezaren arabera.

## Nola laguntzen duen CamCraft-ek ordenarekin

### Berrordenatzea

Arrastatu eragiketa bat arakatzailean hura mugitzeko, edo deitu `reorder_operation` MCP tresnari eragiketa bat konfigurazio bereko beste eragiketa baten aurrera edo atzera eramateko. Biek desegin daitekeen komando bera exekutatzen dute; beraz, desegite bakar batek mugimendua leheneratzen du. Eragiketa bat beste konfigurazio batera eramatea ukatzen da: eragiketa konfigurazio bakar batekoa da; beraz, horren ordez, sortu han.

Ordena proiektuarekin gordetzen da, eta programaren ordena bakarra da. Postprozesatzeak irakurtzen du, baita simulazioak eta geratzen den materialaren kalkuluak ere; beraz, arakatzailean ikusten duzuna da postprozesatzen eta simulatzen dena. Ikusi [Postprozesatzea](@/guide/check-and-post/posting.md).

### Geroagoko eragiketek aurrekoak ikusten dituzte

Eragiketa motei buruz, ikusi [Eragiketak](@/guide/operations/_index.md).

CamCraft-ek lehengaia programaren ordenan ebakitzen du aurrera; beraz, eragiketa batek aurrekoek utzitako materiala ikusten du:

- **3D Pocket** eragiketak **Rest roughing** aukera du: itxiera-eskailera bat, maila-pasadek zutik utzitakoa urrats erdiarekin ebakitzen duena (ebaketa osagarria).
- **Drill** eragiketaren irismenaren eta erreminta-etxearen egiaztapenek konfigurazioaren aurreko eragiketek uzten duten gainazala irakurtzen dute. Hutsune baten ondorengo zulaketa hutsunearen hondoaren arabera epaitzen da, ez lehengaiaren jatorrizko goialdearen arabera.
- Konfigurazio berri batek bere lehengaia aurreko konfigurazioak uzten duenetik har dezake; beraz, konfigurazio horren egiaztapenak, aurreko erremintak utzitako materialaren mekanizazioak eta pieza kokatzeko tresneriaren egiaztapenek pieza mekanizatua ikusten dute. Ikusi [Lehengaia hurrengo konfiguraziora eramatea](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Horregatik, eragiketa bat mugitzeak beste batek egiten duena alda dezake. Berrordenatu ondoren, birsortu haren ondorengo eragiketak eta egiaztatu emaitza.

### Ordenaren araberako ukapenak

CamCraft-ek nahiago du ukatu, programa txar bat ebaki baino (ikusi [Ukapen bat irakurtzea](@/guide/reference/refusals.md)). Ukapen batzuk ordenaren ondorio dira, erreminta une horretan zutik dagoen materialaren arabera epaitzen baitute:

- Artekak zuloaren hondoraino iristen ez diren barauts bat errefusatu egiten da, honelako mezu batekin: "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (erreminta ... artekak ... mm-raino iristen dira; hortik aurrera kirtena mekanizatu gabe geratzen den materialean sartzen da aitzinapenean, hau da, talka). Egiaztapenak aurreko eragiketek utzitako lehengaia irakurtzen duenez, barautsaren eragiketa gainazala jaitsi duen hutsune baten ondorera eramateak errefusa kendu dezake, eta hutsunearen aurrera eramateak berriro ekar dezake.
- Airean geratzen den kirten edo erreminta-etxe bat ez da talkatzat jotzen, konfigurazioaren aurreko eragiketa batek han materiala kendu duelako. CamCraft-ek kirtenaren edo erreminta-etxearen talka-epai bakoitza berriro aztertzen du, aurreko eragiketek zutik utzitakoaren arabera, mugimendu azkarrekin eta murgiltzeekin egiten duen bezala. Talka-epaiak bere horretan jarraitzen du mugimendu azkar batean, mugimendu inklinatu batean eta ziklo baten lehen mugimenduan, eta aurreko materiala irakurri ezin den leku guztietan. Oraindik zutik dagoen materialaren gainean dagoen erreminta-etxea errefusatu egiten da halere.
- Hariztatzeko ardatz bat bere hariaren muinean ebaluatzen da. Hari-neurria muinik uzteko handiegia duen hariztatzeko ardatza errefusatu egiten da, arazoa izendatzen duen mezu batekin: "tap leaves no thread core" (hariztatzeko ardatzak ez du hariaren muinik uzten).

Ordena ere ebaluatzen da. Hariztatzeko ardatz bat edo haria fresatzeko erreminta bat programan haren aurretik doanak uzten duen lehengaiaren arabera aztertzen da: konfigurazioaren aurreko eragiketa batek ere behar adina sakonera ireki ez duen zuloa errefusatu egiten da, zulo hori izendatzen duen mezu batekin: "the hole at (x, y) is not drilled yet" ((x, y) puntuko zuloa oraindik ez da zulatu). Jarri hurrenkera honetan: zentraketa, zulaketa, eta gero haria fresatzea edo hariztatzeko ardatzarekin hariztatzea; erabili simulazioa hori baieztatzeko.

Aldez aldeko zulo bat piezaren azpiko aire librera irten daiteke. Barautsa belarri batean zehar hutsune batera igaro denean, hala nola urkila baten bi belarrien arteko tartera edo irtengune baten azpiko airera, hariztatzeko ardatza edo haria fresatzeko erreminta tarte horretara jaits daiteke. Egiaztapenak aurreko eragiketek zuloaren gainean benetan utzi duten materiala irakurtzen du, ez goiko gainazala soilik. Inongo barautsek ireki ez duen lehengaia errefusatu egiten da halere.

### Simulazioa egiaztapen gisa

Postprozesatu aurretik, ibili **Simulate** urratsez urrats programaren ordenan, eta erabili **Deviate** non geratzen den materiala edo programak non egin duen ebaketa piezan bertan ikusteko. Ordena oker bat sarritan han agertzen da lehenik: erreminta bat materialik ebaki gabe airean, sorbalda lodi batekin topo egiten duen akabera-pasada bat, mekanizatu gabe geratzen den materialean sartzen den barauts bat.

## Adibide landu bat

80 x 50 x 20 mm-ko plaka txiki bat, hutsune batekin, aldez aldeko lau zulorekin eta alakatutako kanpoko ertz batekin. Lehen zirriborroa, eragiketak sortu ziren ordenan:

| # | Eragiketa | Tresna |
|---|---|---|
| 1 | Kanpoko ertzaren alaka | 90 graduko alakatzeko fresa |
| 2 | Hutsunea (akabera, sakonera osoa) | 6 mm-ko fresa |
| 3 | Lau zuloren zulaketa | 8 mm-ko barautsa |
| 4 | Goiko aurpegiaren aurpegiketa | 50 mm-ko aurpegiketa-fresa |
| 5 | Hutsunea (arbastaketa) | 12 mm-ko fresa |

Arakatzailean (edo `reorder_operation` erabiliz) berrordenatu ondoren:

| # | Eragiketa | Tresna |
|---|---|---|
| 1 | Goiko aurpegiaren aurpegiketa | 50 mm-ko aurpegiketa-fresa |
| 2 | Hutsunea (arbastaketa) | 12 mm-ko fresa |
| 3 | Hutsunea (akabera) | 6 mm-ko fresa |
| 4 | Lau zuloren zulaketa | 8 mm-ko barautsa |
| 5 | Kanpoko ertzaren alaka | 90 graduko alakatzeko fresa |

Zergatik den hobea bigarren ordena:

- Aurpegiketa hasierara pasatzen da, eta, beraz, ondorengo sakonera guztiak goiko ebaketa-gainazaletik neurtzen dira.
- Hutsunea bitan banatzen da: arbastaketa eta gero akabera. Erreminta handiak material gehiena kentzen du, eta txikiak garbiketa eta akabera besterik ez du egiten, erreminta txikiak dena egin beharrean.
- Zuloak hutsunearen ondoren datoz; beraz, arbastatutako hutsunearen pareta batek ez du barautsa eteten, eta barautsaren irismena orain dagoen gainazalaren arabera egiaztatzen da.
- Alaka azkena doa, hausten dituen goiko aurpegiaren eta hutsunearen ertzak akaberatu ondoren; horrela, ondorengo pasada batek ez du bizarrik uzten haren gainean.
- Erreminta handiak lehenik aritzen dira, eta akabera delikatua azkena.

Lehen zerrendatik bigarrenera igarotzeko, eraman "Goiko aurpegiaren aurpegiketa" eta hutsunearen arbastaketa goialdera, ondoren hutsunearen akabera eta zulaketa, eta "Kanpoko ertzaren alaka" amaierara. Gero, simulatu eta egiaztatu emaitza postprozesatu aurretik.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
