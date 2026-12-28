+++
title = "Virpošanas operācijas"
description = "Viena sadaļa katram virpošanas veidam: kam tas paredzēts, tā galvenie iestatījumi un noklusējuma vērtības, izmantojamais instruments un atteikumi, ar kuriem visticamāk saskarsieties."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī lapa ir uzziņa par veidiem, kas atrodas [operāciju](@/guide/operations/_index.md) lentes grupā **Turning**: Facing (gala virsmas apvirpošana), Profile Rough (profila rupjapstrāde), Profile Finish (profila galapstrāde), Groove Rough (rievas rupjapstrāde), Groove Finish (rievas galapstrāde), Part (detaļas nogriešana), Threading (vītņgriešana), Chamfer (fāze), Taper (konuss), Multi-Pass (vairāku gājienu virpošana), Form (formas virpošana) un Bore (urbuma izvirpošana). Lente tos rāda virpas vai virpošanas-frēzēšanas (piedziņas instrumenti) dokumentā. Par pašām cilnēm skatiet minēto lapu; par to, ko atteikums nozīmē kopumā, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

> **Divas "mill-turn" nozīmes.**
>
> - **Virpošana-frēzēšana (piedziņas instrumenti)**: virpa vai daudzfunkciju virpošanas centrs, kas arī frēzē ar piedziņas instrumentiem revolvergalvā, parasti ar C asi un dažkārt ar Y asi. Šo darbgalda veidu CamCraft sauc par **Mill-turn**: iebūvētais `millturn.mch` (Multitasking 5-axis) un darbgalda veids **Mill-turning**.
> - **Virpošana uz frēzmašīnas**: frēzmašīna, ko izmanto kā virpu. Detaļa griežas frēzmašīnas vārpstā, virpošanas instrumenti stāv uz galda, un katram instrumentam ir savs darba koordinātu sistēmas nulles punkts. Šis uzstādījuma režīms ir pieejams caur MCP, pamatojoties uz izpēti #2580. Tas atļauj virpošanu un urbšanu pa centru (Drill), bet noraida frēzēšanu un šķērsurbumu urbšanu. Pilna lietotāja saskarne un postprocesēšanas darbplūsma vēl nav pieejama.
>
> Šajā rokasgrāmatā "mill-turn" vienmēr nozīmē veidu ar piedziņas instrumentiem.

Garumi ir mm (collās collu dokumentā), padeves mm/min (in/min). Tālāk norādītās noklusējuma vērtības ir tās, ar kurām sākas tikko izveidota operācija: padeve 1200, iegremdēšanas padeve 300, drošais augstums 25 virs sagataves augšas, Top of Part Z modeļa augšā, apakšējais augstums (Bottom of Part Z vai Parting Plane Z, nogriešanas plakne) modeļa apakšā un pielaide 0.05. Gala virsmas apvirpošana ir izņēmums: tā sākas sagataves augšā un virpo gala virsmu lejup līdz modeļa augšai. Operācija, kurai mainīts veids, saglabā skaitļus, kas tai jau bija.

Zilā krāsa rāda operācijas gājienu; oranža raustīta līnija rāda pieeju un atvirzīšanu; pelēkā krāsa rāda sagatavi. Šīs shēmas nav ģenerētas NC trajektorijas, un tām nav mēroga.

## Kas kopīgs visiem virpošanas veidiem

**Sākuma un izejas punkti.** Virpošanas veids strādā pēc rotācijas ķermeņa, ko modelis veido, griežoties ap savu asi: tā robeža ir paša virpotā profila siluets, ko nolasa starp abiem augstumiem, un Boundary iestatījumi netiek piemēroti. Visiem veidiem, izņemot vītņgriešanu, cilnē Geometry ir **Start point** un **Exit point**, katrs no tiem ir punkts virpas (Z, X) plaknē (MCP: `picks`, kur katrā izvēlē norāda tās `z`, un rādiusu nolasa ap virpošanas asi). Pirmais gājiens sākas sākuma punktā, un pēdējais gājiens aiziet izejas punktā. Ja punkts nav norādīts, trajektorija ir tāda pati kā iepriekš. Vītņgriešana saglabā savu sākuma noteikumu. Punkts, ko nevar izmantot, tiek noraidīts, un paziņojumā ir nosaukta operācija un punkts:

- Facing, Profile Rough, Profile Finish, Chamfer, Taper un Multi-Pass (veidi ar plāksnīti, kurai ir virsotne): punktam jāatrodas brīvā telpā ārpus materiāla, ātrā pārvietošanās uz to un no tā nedrīkst šķērsot stieni, un padeves kustībai starp punktu un griezumu jānotur griežņa virsotne nost no detaļas. Neiespējamu punktu noraida, un paziņojumā tas ir nosaukts.
- Groove Rough un Groove Finish: asmens likums pārbauda asmens platumu, nevis vienu apli. Tiek noraidīts viss šis: punkts stieņa rādiusa robežās vai pirms stieņa brīvā gala par pusi no asmens platuma; ātrā pārvietošana, kas šķērso stieni; padeve, kuras josla pieskaras detaļai kopā ar galapstrādei atstāto materiālu (tā ka viena asmens puse izietu cauri rievas sienai); padeve, kas nepienāk asmens garenvirzienā; un punkts uz tādas asmens trajektorijas, kurā ir loks.
- Nogriešana saglabā griezuma spraugas vidu, abas asmens sānu virsmas un izvēlēto gabalu; galīgā griezuma spraugas pārbaude notiek visā trajektorijā. Formas virpošana saglabā velvējuma profilu un radiālo griezumu katrā ieplakā, un Z maiņas gājiens notiek pa gaisu izvēlētajā rādiusā. Izvirpošana pieņem rādiusu radiālajā pievirzīšanā vai atvirzīšanā starp centrēto virsotni un sienu un, pie centrētās virsotnes rādiusa, Z vērtību aksiālajā maršrutā. Izvirpošana pārbauda virsotni, galviņu un kātu pret detaļu, neapstrādāto sagatavi un pabeigtajiem griezumiem un noraida diagonālu maršrutu, kuru tā nevar pierādīt. Pilnās maināmās plāksnītes pārbaude ietver nekustīgās palīgierīces un rotējošos žokļus, un postprocesēšana to atkārto pret pašreizējo palīgierīces novietojumu. Norādītu punktu var noraidīt blakus lokālam pakāpienam, jo ārējās apstrādes veidu drošības zona ir noteikta ar rezervi.

**Griezējinstruments.** Katrs operācijas veids pārbauda sava instrumenta veidu: Facing, Profile Rough, Profile Finish, Chamfer, Taper un Multi-Pass izmanto virpošanas maināmo plāksnīti; Groove Rough, Groove Finish un Part izmanto rievošanas asmeni; Threading izmanto vītņu maināmo plāksnīti; Form izmanto fasongriezni (form gauge); Bore izmanto izvirpošanas griezni. Nepareizs instruments tiek noraidīts, atteikumā to nosaucot vārdā ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Plāksnītes virsotnes rādiuss, asmens platums, vītņu plāksnītes platums un profila leņķis, kā arī fasongriežņa joslas platums un velvējuma rādiuss tiek iestatīti instrumentam, nevis operācijai.

**Darbvārpstas ass.** Virpa katru diametru programmē ap globālo Z asi caur darba koordinātu sistēmas nulles punktu. Detaļa, kuras ass ir sasvērta pret globālo Z asi vai nobīdīta no sākumpunkta vairāk, nekā postprocesors spēj ierakstīt, tiek noraidīta gan pirms ģenerēšanas, gan vēlreiz postprocesorā: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it".

**Griešanas ātrums un padeve uz apgriezienu.** Virpošanas maināmajai plāksnītei, rievošanas asmenim, fasongrieznim (form gauge) vai izvirpošanas grieznim instrumenta lapā var norādīt virpošanas datus: **Surface speed** (m/min, collu dokumentā ft/min), **Feed per rev** (mm/rev) un savu **Max rpm**. Ja tie ir norādīti, katrs virpošanas veids, izņemot Vītņgriešanu, postprocesorā izvada konstantu griešanas ātrumu (G96); ja nav, tiek izvadīti instrumenta apgriezieni minūtē (G97). Vītņgriešana vienmēr notiek ar konstantiem apgriezieniem: sinhronizētam gājienam tie ir vajadzīgi. Cilnes Feeds ieteikums nolasa sagataves rotācijas diametru; to piemērojot, tiek iestatītas mm/min padeves, ko postprocesors izvada kā tabulas padevi uz apgriezienu.

**Apgriezienu augšējā robeža.** Uzstādījumā var norādīt tā patronas vai cangas nominālo maksimālo apgriezienu skaitu (sagataves nostiprināšanas rinda lapā Setups). Konstantā griešanas ātruma režīmā apgriezieni tiek ierobežoti līdz zemākajai no trim robežām: mašīnas, instrumenta vai šīs. Konstantu apgriezienu posms, kas to pārsniedz, postprocesorā tiek noraidīts, nevis klusi ierobežots: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Turētājs.** Virpā nostiprināta instrumenta ķermenis katrā kustībā tiek pārbaudīts pret sagatavi tādu, kāda tā ir tajā brīdī; materiālam drīkst pieskarties tikai griezošā daļa.

**Ne uz sagataves darbvārpstas.** Virpas postprocesors liek sagatavei rotēt virpošanas veidiem un urbšanai pa darbvārpstas asi. Frēzēšanas veids, kas nosūtīts virpas postprocesoram, tiek noraidīts ("a <kind> operation would be posted on the work spindle
- ..."), ja vien tā trajektorijā nav norādīts C leņķis: tas ir darbs ar dzīto instrumentu, kur instruments griežas un sagatave tiek turēta ar C asi.

## Facing (gala virsmas apvirpošana)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Sānskats: radiāli gājieni, kas veic rotējoša stieņa gala virsmas apvirpošanu.](../../../operation-paths.svg#Facing)

**Paredzēts:** stieņa gala virsmas apvirpošanai perpendikulāri asij, pakāpeniski virzoties no detaļas augšas līdz gala virsmas apvirpošanas plaknei. Izvēlieties to, lai notīrītu galu pirms profila apstrādes; profila apstrādes veids virpo gar stieni, nevis pāri tā galam.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Gala virsmas apvirpošanas plaknes Z | 25 virs sagataves augšas / sagataves augša / modeļa augša |
| Augstumi | Pielikšanas dziļums (aksiālā pielikšana uz pakāpi) | 0.5 |
| Gājieni | Pielaide | 0.05 |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

Pielikšanas dziļumam jāpaliek mazākam par divkāršu maināmās plāksnītes virsotnes rādiusu, citādi starp pakāpēm paliktu izcilnis.

**Biežākie atteikumi:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"; "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"; "nothing to face - the facing plane stands at or above the top of both the part and its stock"; "the facing ladder would run ... stations - the stepdown is far too fine ...".

## Profile Rough (profila rupjapstrāde)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Sānskats: secīgi rupjapstrādes gājieni virpota profila ārpusē.](../../../operation-paths.svg#ProfileRough)

**Paredzēts:** ārējā profila rupjapstrādei pa radiālu pakāpju virkni, atstājot plānu materiāla kārtu galapstrādes gājienam. Izvēlieties to pirms Profile Finish; izvēlieties Multi-Pass, lai rupjapstrādi un galapstrādi veiktu vienā operācijā.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Augstumi | Pielikšanas dziļums (radiālā kārta uz pakāpi) | 0.5 |
| Augstumi | Galapstrādei atstātais materiāls | 0.25 |
| Gājieni | Pielaide | 0.05 |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

Instruments veic iegremdēšanu vienā loga galā un izslīd ārā otrā.

Profile Rough pieņem rotācijas detaļu ar konusu un perpendikulāriem pakāpieniem. Ģenerēšana, kas šādu modeli noraidīja, jo tā normālēm nebija kopīgas rotācijas ass, tagad no jauna piemeklē skaldiņu normāļu kopīgo punktu parastās attāluma pielaides robežās un izmanto šo jauno rezultātu tikai tad, ja visi sākotnējie saskares punkti paliek šīs pielaides robežās. Balstīšanās un noraidīšanas pārbaudes saglabā savas robežvērtības, un detaļa ar lielu izvirzījumu ārpus ass joprojām tiek noraidīta, atteikumā to nosaucot vārdā.

**Biežākie atteikumi:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"; "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."; "nothing to turn - the height window holds no length of the bar"; "the roughing ladder holds no rung"; "the roughing ladder would run ... radial rungs - the stepdown is far too ...".

## Profile Finish (profila galapstrāde)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Sānskats: viens galapstrādes gājiens gar virpotu profilu.](../../../operation-paths.svg#ProfileFinish)

**Paredzēts:** vienam maināmās plāksnītes virsotnes gājienam gar gatavo profilu. Izvēlieties to pēc Profile Rough (vai pēc sagataves, kas jau ir tuvu gatavajai formai).

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Gājieni | Pielaide | 0.05 |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

Pielikšanas dziļuma nav: shēma ir viens gājiens.

**Biežākie atteikumi:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"; "nothing to turn - the height window holds no length of the bar"; "the turned profile has nothing to ride".

## Groove Rough (rievas rupjapstrāde)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Sānskats: secīgas asmens iegremdēšanas pāri rievai.](../../../operation-paths.svg#GrooveRough)

**Paredzēts:** rievas izveidei ar rievošanas asmeni, veicot vienu iegremdēšanu pēc otras un atstājot plānu materiāla kārtu uz sienām un dibena. Izvēlieties to Profile Rough vietā, ja profilā ir apakšgriezums (rieva, ko maināmā plāksnīte ar virsotni nevar sasniegt); galapstrādi veiciet ar Groove Finish.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Augstumi | Pielikšanas dziļums | 0.5 |
| Augstumi | Galapstrādei atstātais materiāls | 0.25 |
| Gājieni | Pielaide | 0.05 |
| Padeves | Iegremdēšanas padeve | 300 |

Asmens platums ir griezuma platums: rievu izgriež pa centru pozīcijām pāri logam.

**Biežākie atteikumi:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"; "a blade of width ... cuts no band ..."; "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"; "grooving needs a positive stepdown"; "the center sweep would run more than ... passes - the blade is far too narrow for the window ...".

## Groove Finish (rievas galapstrāde)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Sānskats: asmens iegremdēšanas līdz gatavās rievas dibenam.](../../../operation-paths.svg#GrooveFinish)

**Paredzēts:** vienai iegremdēšanai katrā centra pozīcijā līdz rievas dibenam, neatstājot materiālu. Izvēlieties to pēc Groove Rough.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Gājieni | Pielaide | 0.05 |
| Padeves | Iegremdēšanas padeve | 300 |

**Biežākie atteikumi:** Groove Rough loga un asmens atteikumi, kā arī "nothing to groove - the height window holds no length of the bar".

## Part (detaļas nogriešana)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Sānskats: viena radiāla nogriešanas trajektorija virzienā uz darbvārpstas asi.](../../../operation-paths.svg#Part)

**Paredzēts:** gatavās detaļas nogriešanai no stieņa ar rievošanas asmeni nogriešanas plaknē. Pakāpju virkne iet lejup cauri visam stieņa augstumam, un pēdējā pakāpe noved smaili uz ass. Izvēlieties to kā pēdējo.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Nogriešanas plaknes Z | 25 virs sagataves augšas / modeļa apakša |
| Augstumi | Pielikšanas dziļums (radiālā pielikšana uz pakāpi) | 0.5 |
| Gājieni | Pielaide | 0.05 |
| Gājieni | Detaļa ir | Nogrieztais gabals |
| Gājieni | Aizmugures uzlaide | 0 |
| Padeves | Iegremdēšanas padeve | 300 |
| Stieņa padevējs | Ielādēt stieni pirms griešanas / Stieņa izvirzīšana | izslēgts / Padevēja atdure |
| Stieņa padevējs | Izņemt detaļu pēc griešanas / Pārnest uz papildu darbvārpstu | izslēgts / izslēgts |
| Stieņa padevējs | Mērīšanas pielaides robeža | Izslēgts |

**The part is** nosaka, kurš gabals ir gatavā detaļa. **Cut-off piece** saglabā gabalu, kas nogriezts no brīvā gala. **Chuck piece** saglabā gabalu patronā un nogriež atlikumu no brīvā gala. Viss griezuma platums paliek nogriešanas plaknes atgriezuma pusē.

**Back stock** pārbīda visu griezuma platumu prom no nogriešanas plaknes. Detaļas gala virsmā paliek šāda daudzuma materiāls vēlākam gala virsmas apvirpošanas gājienam. Ar vērtību nulle asmens sānu virsma atrodas uz plaknes.

Cilne Bar feeder neveido instrumenta trajektoriju: tā nosaka, kādus signālus postprocesētā programma dod ap griezumu. **Transfer to sub-spindle** tiek noraidīts programmas pārbaudē mašīnai, kurai nav norādīta otra vārpsta. **Probe budget** liek postprocesoram izvadīt gatavās detaļas mērījumu un aiztur postprocesēšanu, ja materiāls izvirzās virs modeļa vairāk par šo budžetu.

**Biežākie atteikumi:** "nothing to part - the parting plane stands off the end of the bar" (nav ko nogriezt – nogriešanas plakne atrodas aiz stieņa gala); "nothing to part - the parting plane stands in the air past the bar's top" (nav ko nogriezt – nogriešanas plakne atrodas tukšā telpā aiz stieņa augšas); "parting needs a positive stepdown" (nogriešanai nepieciešams pozitīvs pielikšanas dziļums).

## Threading (vītņgriešana)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Sinhronizētu spirālveida vītņgriešanas gājienu skats uz rotējoša stieņa.](../../../operation-paths.svg#Threading)

**Paredzēts:** modelētas vītnes (rotēta V profila šķērsgriezuma) griešanai ar viena punkta instrumentu, izmantojot vītņošanas maināmo plāksnīti, gājienos ar pieaugošu dziļumu. Katrs gājiens virzās patronas virzienā.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Gājieni | Pielaide | 0.05 |
| Gājieni | Vītnes solis | 2 |
| Gājieni | Dziļums | 1.08 |
| Gājieni | Pielikšana | 0.4 |
| Gājieni | Vītnes virziens | Labā |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

V profila leņķi nosaka instruments (tā profila leņķis), nevis operācija. Labo vītni postprocesors izvada ar M03; kreiso – ar M04, maināmo plāksnīti uzstādot pretējam rotācijas virzienam. Vītņgriešanai postprocesors izvada nemainīgus apgriezienus minūtē (G97).

**Repeat each depth** (cilnē Passes pēc noklusējuma izslēgts) atkārto katru rupjapstrādes gājienu tajā pašā dziļumā, tajā pašā vītnes sānā un tajā pašā spirāles fāzē. Tas neatkārto galapstrādes gājienus un atkārtotos gājienus vītnes pamatnē. G32/G33 izvadē šie atkārtotie gājieni ir iekļauti; Fanuc un Tormach PathPilot G76 cikli šo opciju noraida, jo to cikli katru rupjapstrādes dziļumu griež vienu reizi.

Ar Fanuc **G76** postprocesora opciju galapstrādes uzlaide un atkārtoto gājienu skaits apraksta pārbaudītos gājienus. Noklusējuma metriskajai vītnei tagad tiek rakstīts `R0.4`, nevis `R0`, lai izvairītos no lieka pilna dziļuma gājiena. G32 joprojām ir noklusējuma izvade. G76 noraida pamīšus pielikšanu, viena gājiena vītni vai divkāršotu sāna leņķi, kas nav 0, 29, 30, 55, 60 vai 80 grādi. Tas noraida arī tādu gājienu sadalījumu ar noapaļotām vārdu vērtībām, kas nevar atbilst pārbaudītajam gājienu skaitam. Šīs ir programmatūras pārbaudes; Fanuc G76 cikla darbība ar sānu pielikšanu vēl jāpārbauda ar izmēģinājuma palaidi vadības sistēmā. Pirms apstrādes izlasiet programmu un pārliecinieties par vadības sistēmas ciklu.

Vītnes aprēķina kodols noraida vītnes soli, dziļumu vai pielikšanu, kas nav galīga un pozitīva vērtība, kā arī padevi vai iegremdēšanas padevi, kas nav galīga vērtība, un atteikumā nosauc attiecīgo lielumu. Tas tiem nevieno kustību neieraksta.

**Biežākie atteikumi:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (nav ko vītņot – logā nav ieplakas zem stieņa virsmas: vītņgriešana griež MODELĒTU vītni); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (šāda platuma maināmā plāksnīte neder šādam solim – V profils ir platāks par rievu, kas jāizgriež); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (šāda dziļuma vītne uz stieņa ar šādu virsotņu rādiusu sniedzas pāri asij); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (vītnes dziļums ir tās pielaides robežās, un ieplaku nevar atšķirt no virsotnes – palieliniet vītnes dziļumu vai samaziniet pielaidi); "the bar's axis stands ... degrees off the spindle ..." (stieņa ass ir nobīdīta leņķī pret vārpstu); "the thread would run more than ... turns ..." (vītnei būtu vairāk vijumu par pieļaujamo); "threading needs a positive pitch" (vītņgriešanai nepieciešams pozitīvs solis; vai dziļums, vai pielikšana).

## Chamfer (fāze)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Sānskats uz virpošanas gājienu pāri modelētai fāzītei.](../../../operation-paths.svg#Chamfering)

**Paredzēts:** virzībai pa fāzīti, kas modelī jau ir, norādītā leņķī ar virpošanas maināmo plāksnīti. Izvēlieties to Profile Finish vietā, lai šaurā logā atsevišķi apstrādātu vienu modelētu konusu.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Gājieni | Pielaide | 0.05 |
| Gājieni | Leņķis pret cilindru | 45° |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

**Biežākie atteikumi:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (modelis šajā logā nav fāzīte ar norādīto leņķi – tā virsma attiecīgajā pozīcijā atkāpjas no uzdotā konusa; modelējiet skaldni vai sašauriniet logu līdz tai); "a chamfer of ... degrees is a face - facing is its own kind" (šāda leņķa fāzīte ir gala virsma – gala virsmas virpošana ir atsevišķs operācijas veids); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (šāda leņķa fāzīte ir cilindrs – šis operācijas veids apstrādā tikai konusu).

## Taper (konuss)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Sānskats uz virpošanas gājienu gar modelētu konusu.](../../../operation-paths.svg#TaperTurning)

**Paredzēts:** virzībai pa modelētu konusu starp diviem norādītiem diametriem ar virpošanas maināmo plāksnīti.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Gājieni | Pielaide | 0.05 |
| Gājieni | Apakšējais diametrs / augšējais diametrs | 20 / 16 |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

Diametri ir solījums, kas modelim jāievēro pielaides robežās.

**Biežākie atteikumi:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (modelis nav uzdotais konuss – tā virsma attiecīgajā pozīcijā atkāpjas no konusa līnijas; veiciet stieņa rupjapstrādi tā tuvumā vai iezīmējiet konusu modeļa profilā); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (šāds diametrs nav izmērs – konusa gali atrodas uz ass vai ...); "a taper that stands on the axis at both ends is a line, not a part ..." (konuss, kura abi gali atrodas uz ass, ir līnija, nevis detaļa).

## Multi-Pass (vairāku gājienu virpošana)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Sānskats uz rupjapstrādes un galapstrādes gājieniem gar virpotu profilu.](../../../operation-paths.svg#MultiPassTurning)

**Paredzēts:** ārējā profila rupjapstrādei un galapstrādei vienā operācijā: vispirms Profile Rough pakāpienveida gājieni, pēc tam galapstrādes gājieni, kas sadala savā starpā atstāto materiālu. Izvēlieties to Profile Rough un Profile Finish pāra vietā, ja abus darbus veic viens instruments.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Gājieni | Pielaide | 0.05 |
| Gājieni | Pielikšanas dziļums | 0.5 |
| Gājieni | Galapstrādei atstātais materiāls | 0.25 |
| Gājieni | Galapstrādes gājieni | 3 |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

**Biežākie atteikumi:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (vairāku gājienu virpošana bez galapstrādes gājiena atstāj sagataves materiālu – profilu izveido galapstrāde); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (tik daudz galapstrādes gājienu ir pulēšanas secība, nevis virpošanas programma – šis operācijas veids ierobežo gājienu sēriju skaitu); Profile Rough atteikumi par pielikšanas dziļumu un atstājamo materiālu (rupjapstrādes operācijai).

## Form (formas virpošana)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Sānskats uz formas instrumentu, kas iegremdējas lokveida rievā.](../../../operation-paths.svg#FormTurning)

**Paredzēts:** modelētas formas (rotētas rievas ar lokveida dibenu) iegriešanai ar formas griezni, kura slīpētais izliekums tai atbilst. Izvēlieties to Groove Rough vietā, ja rievas dibens ir loks, kāds ir formas grieznim.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Gājieni | Pielaide | 0.05 |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

Dziļums nav jāiestata: to nosaka modelis, un izliekumu nosaka instruments.

**Biežākie atteikumi:** "nothing to form - no surface stands ... down from the bar in this window ..." (nav ko veidot – šajā logā nav nevienas virsmas, kas atrastos dziļāk par stieņa ārējo virsmu); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (šāda rādiusa izliekums nemaz nav loks – plakanam dibenam vajag platu asmeni); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (josla ir noslīpēta platāka, nekā sniedzas tās izliekums – slīpējiet šaurāku vai ar seklāku izliekumu); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (logā ir vairāk veidoto virsmu, nekā šis kodols ieprogrammē vienā operācijā; sadaliet logu); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (izliekums, kas atbilst ieplakai šajā pozīcijā, atrodas uz ass vai šķērso to – tas ir caurums, un caurumi jāapstrādā ar izvirpošanu).

## Urbuma izfrēzēšana (Bore)

<!-- catalog:examples:start -->
**Piemēri**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Sānskats uz izvirpošanas griezni, kas seko esoša cauruma sienai.](../../../operation-paths.svg#BoringTurning)

**Paredzēts:** detaļā jau esoša cauruma iekšējās sienas virpošanai ar izvirpošanas griezni, kas ar savu virsotni virzās pa sienu. Izvēlieties to modelī esošam iekšējam diametram; ja modelis uz ass ir pilns, operācija atsakās, jo izvirpošana nav urbšana.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Drošais Z / Detaļas augšas Z / Detaļas apakšas Z | 25 virs sagataves augšas / modeļa augša / modeļa apakša |
| Gājieni | Pielaide | 0.05 |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

Izmēru, ko notur urbums, nosaka izvirpošanas griežņa virsotnes rādiuss, kas iestatīts instrumentā.

**Biežākie atteikumi:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nav ko izvirpot – logā nav neviena atvērta cauruma: šajā pozīcijā uz ass ir viengabala metāls, un šī operācija neurbj); "the window's bottom stands within the nose's reach of the hole's floor ..." (loga apakša ir tik tuvu cauruma dibenam, ka virsotne to sasniedz); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (loga augša ir tik tuvu augšējai virsmai, ka virsotne to sasniedz; samaziniet augšējo Z līdz norādītajai vērtībai vai zemāk); "nothing to bore - the window holds no wall off the axis" (nav ko izvirpot – logā nav sienas ārpus ass).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
