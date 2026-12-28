+++
title = "Tastatūra un pele"
description = "Visi īsinājumtaustiņi un rādītāja žesti operētājsistēmām Windows, Linux un macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šajā lapā uzskaitīti taustiņi un rādītāja žesti, kas pašlaik ir piesaistīti programmā CamCraft. Katra rinda ir pārbaudīta pēc koda. Taustiņi izmanto platformas komandtaustiņu: Ctrl sistēmās Windows un Linux, Cmd sistēmā macOS. Ja rindā rakstīts **Control**, tas ir fiziskais Control taustiņš visās platformās, nevis Cmd. Viss, kas nav tabulās, ir sadaļā [Vēl nav piesaistīts](#not-bound-yet).

## Fails un rediģēšana

| Darbība | Windows/Linux | macOS |
|---|---|---|
| Jauns dokuments | Ctrl+N | Cmd+N |
| Atvērt modeli | Ctrl+I | Cmd+I |
| Atvērt projektu | Ctrl+O | Cmd+O |
| Saglabāt | Ctrl+S | Cmd+S |
| Saglabāt kā | Ctrl+Shift+S | Cmd+Shift+S |
| Programmas izvade ar postprocesoru | Ctrl+P | Cmd+P |
| Iziet | Ctrl+Q | Cmd+Q (to pašu dara lietotnes izvēlnes Quit) |
| Atsaukšana | Ctrl+Z | Cmd+Z |
| Atcelt atsaukšanu | Ctrl+Y vai Ctrl+Shift+Y | Cmd+Y vai Cmd+Shift+Y |
| Kopēt atlasīto operāciju | Ctrl+C | Cmd+C |
| Ielīmēt nokopēto operāciju | Ctrl+V | Cmd+V |
| Dzēst atlasīto vienumu | Delete | Fn+Delete (dzēšanas uz priekšu taustiņš; nav pārbaudīts uz aparatūras) |
| Apstiprināt ierakstītu vērtību (parametru un STEP fasešu limita lauki) | Enter | Enter (Return) |

Jauna dokumenta izveide, atvēršana, saglabāšana, postprocesora palaišana, iziešana, kopēšana, ielīmēšana un dzēšana nedarbojas, kamēr tastatūras fokuss ir teksta laukā, tāpēc ierakstīts burts nekad neatver dialoglodziņu. Atsaukšana un atsaukšanas atcelšana darbojas visur.

Taustiņi, kas maina dokumentu aiz loga (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P un I), arī neko nedara, kamēr ir atvērts bibliotēkas, redaktora, iestatījumu vai uzvednes logs, piemēram, instrumentu bibliotēka, un statusa rinda pasaka, kurš logs ir pārņēmis taustiņu; File taustiņi (New, Open, Save, Post, Quit) joprojām darbojas.

## Logi un uzvednes

Escape aizver augšējo logu no logu kaudzes: **Tips**, **Keyboard shortcuts**, **Panel setups**, **Set API key** ievades logu un līdzīgus logus. Viens nospiediens aizver vienu logu, nekad to, kas atrodas zem tā, un, kamēr ir atvērta uzvedne, Escape gaida. Aizverot **Set API key** ievades logu, nekas netiek saglabāts.

Enter nekad neatbild uz uzvedni, kas prasa lēmumu. Uzvednē **Unsaved changes** noklikšķiniet uz **Save**, **Don't Save** vai **Cancel**; pārrakstīšanas uzvednē noklikšķiniet uz **Save As**, **Overwrite** vai **Cancel**. Escape un aizvēršanas poga nozīmē **Cancel**.

## Operācijas

| Darbība | Windows/Linux | macOS |
|---|---|---|
| Ģenerēt atlasīto operāciju | Ctrl+G | Cmd+G |
| Simulēt | Ctrl+M | Cmd+M |
| Meklēt komandas (ārpus teksta lauka) | S | S |

## Skats

| Darbība | Windows/Linux | macOS |
|---|---|---|
| Ietilpināt skatā visu ainu | F | F |
| Pārslēgt perspektīvo un ortogonālo projekciju | P | P |
| Pagriezt skatu par 15 grādiem | Bulttaustiņi: pa kreisi, pa labi, uz augšu vai uz leju | Tāpat |
| Pagriezt skatu par 90 grādiem | Shift kopā ar bulttaustiņu | Tāpat |
| Pietuvināt vai attālināt 1.25 reizes ap skata centru | PageUp vai PageDown | Tāpat |
| Elementu mērīšana: ieslēgt vai aizvērt (ārpus teksta lauka) | I | I |
| Palielināt saskarnes mērogu | Ctrl+Plus vai Ctrl+Equals | Cmd+Plus vai Cmd+Equals |
| Samazināt saskarnes mērogu | Ctrl+Minus | Cmd+Minus |
| Atiestatīt saskarnes mērogu | Ctrl+0 | Cmd+0 |

## Pele skatlogā

| Darbība | Windows/Linux | macOS |
|---|---|---|
| Orbitēšana | Velciet ar kreiso pogu (pēc 4 px gājiena) vai velciet ar vidējo pogu | Tāpat. Vilkšanai ar vidējo pogu ir vajadzīga vidējā poga |
| Pārbīde | Velciet ar labo pogu | Tāpat |
| Tālummaiņa | Peles ritenītis ar ritināšanu pa rindām vai lapām, virzienā uz kursoru (skatiet tālāk ritenīša iestatījumus) | Tāpat |
| Atlase (atlasīt modeli vai – attiecīgajos režīmos – skaldni, šķautni vai virsotni) | Klikšķis ar kreiso pogu bez vilkšanas | Klikšķis ar kreiso pogu bez vilkšanas |
| Pārslēgšanās uz standarta skatu ar skata kompasu | Noklikšķiniet ar kreiso pogu uz ass gala (noklikšķiniet vēlreiz, lai iegūtu pretējo pusi) | Tāpat |
| Visa ietilpināšana skatā ar skata kompasu | Noklikšķiniet ar kreiso pogu uz **Home** | Tāpat |
| Orbitēšana ar skata kompasu | Velciet uz kompasa | Tāpat |

Ritenīša iestatījumi atrodas sadaļā **Settings > Navigation**, zem peles shēmas:

- **Reverse zoom direction**: pēc noklusējuma izslēgts. Tas apvērš tālummaiņas virzienu ritenītim, savilkšanas žestam un vilkšanai. **SolidWorks** to ieslēdz, kad izvēlaties šo shēmu.
- **Zoom to the cursor**: pēc noklusējuma ieslēgts. Ja izslēgts, tālummaiņa notiek ap skata centru.
- **Mouse wheel zoom speed**: pēc noklusējuma 1.00x, no 0.25x līdz 4.00x. Ar to maina katra ritenīša soļa mērogu.
- **Smooth wheel zoom**: pēc noklusējuma ieslēgts. Ja izslēgts, katrs ritenīša solis tiek izpildīts vienā kadrā.

Bulttaustiņi un taustiņi PageUp un PageDown darbojas tikai tad, ja rādītājs atrodas virs skata, tastatūras fokuss nav nevienā laukā vai vadīklā un nav atvērta neviena izvēlne vai uznirstošais logs. Atskaņošanā esoša simulācija patur bulttaustiņus sev. Atvērta simulācija patur sev PageUp un PageDown.

Rindas „Orbitēšana” un „Pārbīde” atbilst CamCraft paša peles shēmai, kas ir noklusējuma shēma. Lai mainītu vidējās un labās pogas darbības, atveriet **Settings > Navigation** un izvēlieties **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD vai HFSS. Saraksts ir tāds pats kā SolidCraft, tāpēc abas programmas var izmantot vienu shēmu. Rinda zem saraksta paskaidro, ko dara pele, un padoma rinda skatā atbilst izvēlētajai shēmai. Vilkšana ar kreiso pogu katrā shēmā orbitē, ja vien shēma šai vilkšanai ar nospiestu Shift vai Alt nepiešķir citu darbību. Izvēle tiek saglabāta jums, nevis projektā.

Pogas Orbit, Pan un Zoom fiksē instrumentu **fiziskai pelei**. Šis instruments pārņem vilkšanu ar jebkuru peles pogu. Tiešais skāriens un precīzā skārienpaliktņa žesti neizmanto šo fiksēto peles instrumentu.

Vienkāršs klikšķis tukšā vietā modeļa režīmā notīra atlasi. Labās pogas klikšķis skatlogā neatver izvēlni; tas sāk peles shēmas vilkšanu ar labo pogu (pēc noklusējuma pārbīdi), tāpēc labās pogas klikšķis bez kustības neko nedara.

## Skārienekrāns un skārienpaliktnis

Skārienekrānā pieskāriens atlasa un vilkšana ar vienu pirkstu orbitē, tāpat kā kreisā poga. Divi pirksti pārbīda skatu, bet savilkšanas žests maina tālummaiņu ap žesta centru. Skārienžests patur skatu, līdz tiek pacelts pēdējais pirksts, tāpēc, paceļot vienu pirkstu, nekad netiek nejauši sākta orbitēšana vai atlase.

Windows precīzajā skārienpaliktnī kustība ar diviem pirkstiem pārbīda skatu, bet savilkšanas žests maina tālummaiņu virzienā uz rādītāju. Peles ritenītis joprojām maina tālummaiņu, kā iepriekš.

Kamēr notiek žests, padoma rinda skatā peles vadības vietā rāda skārienekrāna vai skārienpaliktņa vadību ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom" (skāriens: pieskāriens atlasa, viens pirksts orbitē, divi pirksti pārbīda, savilkšana maina tālummaiņu)). Šīs kustības maina tikai skatu: tās nav atsaukšanas soļi.

Fiksēts peles instruments nemaina šīs skārienekrāna un skārienpaliktņa darbības. Peles ritenītis, kura signāls pienāk kā rindu vai lapu ritināšana, saglabā peles darbību Zoom. Kamēr pirksti atrodas uz ekrāna, ievade pieder tiešajam skārienam, tāpēc sintezēta ritināšana nevar pievienot otru pārbīdi vai tālummaiņu.

## Pārvietošana un pagriešana skatloga joslā

Kad ir aktīvi Move vai Rotate rokturi, velkot rokturi, turiet nospiestu **Shift**, lai piesaistītos joslas solim **Snap**. Sākotnējais pārvietošanas solis ir 1 mm; sākotnējais pagriešanas solis ir 90 grādi. Mainiet Snap atbilstoši uzdevumam. Pārvietošanas attālumi ir dokumentā rādītajās mērvienībās; leņķi ir grādos.

Lai ievadītu vērtību ar tastatūru, skatloga joslā izvēlieties X, Y vai Z, ievadiet attālumu vai leņķi ar zīmi un pēc tam nospiediet **Enter** vai izvēlieties **Set**. Ja ir redzami abi rokturu komplekti, vispirms izvēlieties **Move value** vai **Rotate value**. Vērtība ir relatīva pārvietošana vai pagriešana, nevis absolūtā koordināta. Derīga ievade izmanto to pašu atsaucamo komandu, ko vilkšana ar rokturi. Nederīga ievade vai ievade, kas nav galīgs skaitlis, tiek noraidīta, detaļu nepārvietojot.

## Atlases modifikatori

Atlasītais skatlogā tiek pievienots atvērtās operācijas ģeometrijai skaldņu (Face), šķautņu (Edge) un virsotņu (Vertex) režīmā. Vienkāršs klikšķis aizstāj atlasīto.

| Darbība | Windows/Linux | macOS |
|---|---|---|
| Aizstāt atlasīto ar šo | Klikšķis | Klikšķis |
| Pievienot atlasei skaldni, virsotni vai šķautni | Ctrl+klikšķis vai Shift+klikšķis | Cmd+klikšķis vai Shift+klikšķis |
| Pievienot vienu šķautni vai noņemt to, ja tā jau ir atlasīta (šķautņu režīms) | Ctrl+klikšķis vai Shift+klikšķis | Cmd+klikšķis vai Shift+klikšķis |
| Atlasīt visu skaldnes kontūru, uz kura atrodas šķautne (šķautņu režīms) | Dubultklikšķis uz šķautnes | Dubultklikšķis uz šķautnes |
| Atlasīt vienu režģa segmentu, nevis visu ķēdi (šķautņu režīms, robežas) | Alt+klikšķis | Option+klikšķis |
| Noņemt šķautni no atlases | Ctrl+klikšķis vai Shift+klikšķis uz atlasītās šķautnes | Cmd+klikšķis vai Shift+klikšķis uz atlasītās šķautnes |

Šie ir SolidCraft atlases žesti.

Robežā Ctrl vai Shift (macOS sistēmā Cmd vai Shift) pārslēdz atlasi, dubultklikšķis uz šķautnes noslēdz atlasi ap to skaldnes kontūru, un Alt paņem vienu segmentu – tie paši taustiņi, kas iepriekš. Dubultklikšķis uz skaldnes paņem tangenciālās skaldnes. Ctrl, Cmd vai Shift klikšķis uz jau atlasītas skaldnes vai virsotnes to atkal izņem no atlases, tāpat kā šķautni.

macOS sistēmā atlases modifikators ir Cmd (platformas komandu taustiņš), tāpēc Control paliek brīvs savai sekundārā klikšķa nozīmei.

## Skaldņu vai šķautņu atlase ar rāmi

Atveriet operāciju un izvēlieties skaldņu (Face) vai šķautņu (Edge) atlases režīmu. Turiet nospiestu Ctrl vai Shift (macOS sistēmā Cmd vai Shift) un velciet ar kreiso pogu, lai pievienotu elementus operācijas ģeometrijai. Peles shēmā, kas ir kopīga ar SolidCraft (jebkura, izņemot CamCraft paša shēmu un OpenSCAD), arī vienkārša vilkšana ar kreiso pogu tukšā vietā zīmē rāmi, un kreisā poga nekustina kameru, tāpat kā SolidCraft. CamCraft paša shēmā vienkārša vilkšana ar kreiso pogu orbitē. Šis žests nav pieejams, kamēr ir aktīvs cits ģeometrijas atlasītājs: kamēr notiek Start/Exit punkta izvēle vai darbojas jebkurš cits atlasītājs, vilkšana nezīmē rāmi un nekad neaizstāj operācijas apstrādes ģeometriju.

Velciet pa labi, lai atlasītu elementus, kas pilnībā atrodas rāmī. Velciet pa kreisi, lai atlasītu elementus, kas atrodas rāmī vai pieskaras tam. Paslēptie elementi netiek iekļauti, ja vien nav ieslēgts **Pick through**. Atlase pievieno vienu atsaukšanas soli.

## Labās pogas klikšķa izvēlnes

| Darbība | Windows/Linux | macOS |
|---|---|---|
| Operācija pārlūkā: tās izvēlne (darbības un tipa maiņas saraksts) | Labās pogas klikšķis uz rindas | Control+klikšķis vai klikšķis ar diviem pirkstiem |
| Modelis pārlūkā: izmantot kā palīgierīci vai pārtraukt to izmantot | Labās pogas klikšķis uz rindas | Tāpat |
| Uzstādījuma rinda Operations: Paste (ielīmēt) | Labās pogas klikšķis uz rindas | Tāpat |
| Operācijas poga lentē: piespraust vai atspraust | Labās pogas klikšķis uz pogas | Tāpat |
| Kļūdas ziņojuma rinda lapā vai dialoglodziņā: Copy message (kopēt ziņojumu) | Labās pogas klikšķis uz rindas | Tāpat |

## Ekrāna lasītāji un lauku secība

Katram ievades elementam operāciju lapās ir ekrāna lasītājiem pieejams nosaukums: tā rindas etiķete. Operācijas lapas lauki ievēro Tab un Enter lauku secību. Tas attiecas arī uz stieples tiltiņu skaitu un konusa leņķi, iegremdēšanas elektroerozijas orbitēšanas vektoriem un apgriezieniem, elektroerozijas režīma iestatījumu kopu, atskarpju noņemšanas darba gājienu skaitu un optimālo slodzi.

Šaurā Properties rūtī, piemēram, pie 1280 x 720, STEP fasešu limita poga **Set** un uzstādījuma instrumentu saraksta poga **Edit** joprojām ir sasniedzamas.

<a id="not-bound-yet"></a>

## Vēl nav piesaistīts

Šīm darbībām lietotnē pašlaik nav tastatūras vai peles piesaistes:

- Ctrl ar bulttaustiņiem skata pārbīdei.
- Īsinājumtaustiņš pogām Paths un Deviate vai grupas Setup komandām (Setup, Stock, Origin, Tools).
- Visa atlasīšana (Cmd+A vai Ctrl+A) ārpus teksta lauka.
- Noklusējuma peles shēmā: pārbīde, velkot ar Ctrl, Shift vai Alt, vai tikai ar vidējo pogu. Citās shēmās tas ir.
- Escape vai Enter darbmašīnas redaktorā un instrumenta formas redaktorā. Abos ir melnraksts, ko jūs ievadāt, tāpēc neviens taustiņš to nepiemēro un neatmet: izmantojiet **Apply**, **Revert to mounted** vai aizvēršanas pogu.
- Vidējās pogas klikšķis bez vilkšanas (tas neko nedara).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
