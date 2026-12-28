+++
title = "Operații de frezare 2D"
description = "Câte o secțiune pentru fiecare tip de frezare 2D și de găurire: la ce folosește, principalele setări și valori implicite, ce selectează și refuzurile pe care le veți întâlni cel mai probabil."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină este referința pentru tipurile din grupurile **Milling 2D** și **Drilling** ale panglicii [operații](@/guide/operations/_index.md) (pentru Probe, adică operațiile cu sonda, consultați [Palparea](@/guide/operations/operations-probing.md)). Pentru filele propriu-zise și pentru ce selectează un clic, consultați acea pagină; pentru ce înseamnă un refuz în general, consultați [Citirea unui refuz](@/guide/reference/refusals.md).

Lungimile sunt în mm (inch într-un document în inch), avansurile în mm/min (in/min). Valorile implicite de mai jos sunt cele cu care pornește o operație nou creată: avans 1200, avans de pătrundere 300, frezare în sensul avansului activată, înălțime de lucru sigură 25 deasupra părții de sus a semifabricatului, partea de sus la partea de sus a modelului, partea de jos la partea de jos a modelului, adâncime de așchiere 5, pas lateral 3 și, unde tipul are unul, un plan de retragere la 10 deasupra părții de sus a semifabricatului. O operație căreia i se schimbă tipul păstrează numerele pe care le avea deja. Pocket, 2D Adaptive și 2D Offset își dimensionează elicea de intrare la 0.4 x raza sculei atunci când sunt create cu o sculă.

Fiecare tip își verifică scula. Operațiile de suprafață frontală, contur, buzunar, Adaptive, Offset, canal, canal trohoidal, Circular și alezare așchiază cu o freză-deget cu capăt plat sau cu o freză cu colț racordat (bull-nose); un canal cu **Floor radius** (un canal cu fundul rotund, cu racordare) așchiază cu o freză-deget cu cap sferic; Trace și Engrave acceptă orice freză sau o sculă conică (cu conicitate); V-Carve acceptă numai o freză de teșit (V-bit); Slot Undercut (degajare de canal) acceptă numai o freză pentru canale T, pentru canale de pană, pentru coadă de rândunică sau de tip lollipop. O sculă greșită este refuzată, iar mesajul îi indică numele ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), iar unui document fără o sculă potrivită i se cere să adauge una în biblioteca de scule.

Folosiți Ctrl+click pentru a construi o selecție de elemente din mai multe muchii. CamCraft acceptă prima muchie chiar și când acea muchie singură nu poate defini o regiune; **Generate** verifică selecția completă. Un rând Boundary activat acceptă fețe ale suprafeței și muchii indiferent de modul de selecție din bara de instrumente. Limitarea sa deschisă poate conține chain-uri separate, care păstrează zona dintre ele. Chain-urile care se intersectează, se ating sau sunt ambigue sunt refuzate; operația de contur urmează în continuare un singur chain de limitare deschis. Limitările Include și Exclude trebuie să rămână închise. O limitare Include sau Exclude poate fi și un chain închis sau un strat întreg al unei schițe DXF poziționate. Un chain deschis este refuzat acolo, iar mesajul îl numește ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

O limitare restrânge traseul sau este refuzată. La o operație de degroșare a unei zone, cum este 2D Pocket, un Include care se află în întregime în interiorul zonei deja prelucrate "adds no area, so it limits nothing" (nu adaugă nicio zonă, deci nu limitează nimic) și este refuzat la generare, cu un mesaj care îl numește: pentru a păstra așchierea în interiorul acelei bucle, setați-o în schimb ca **Boundary**. O limitare văzută din cant de-a lungul axei sculei a operației nu delimitează nicio zonă acolo și este refuzată când o setați. Un traseu salvat înainte de această regulă apare o dată ca **Stale** și se generează din nou.

În **Geometry > Boundary > Tool**, **Inside boundary offset** deplasează muchia sau bucla feței suprafeței selectate înainte de încadrarea sculei: o valoare pozitivă mărește zona spre exterior, iar o valoare negativă o micșorează. **Outside boundary offset** deplasează numai limita dinspre semifabricat a unei limitări deschise; muchia selectată rămâne pe loc. De exemplu, un offset Outside boundary offset de -2 mm trage trecerile de așchiere în gol cu 2 mm spre interior, fără a deplasa muchia dinspre piesă. O zonă închisă nu are o parte exterioară, deci această setare nu are efect acolo. Limitările care se intersectează sau sunt ambigue sunt refuzate în continuare; corectați selecțiile în loc să adăugați un offset.

Albastrul arată deplasarea sculei în operație; portocaliul întrerupt arată apropierea și retragerea; griul arată piesa de prelucrat. Aceste scheme nu sunt trasee NC generate și nu sunt la scară.

<a id="dxf-profiles"></a>

## Profiluri DXF

Un profil DXF aparține semifabricatului unei amplasări; nu este un model solid. Consultați [Amplasarea unui profil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). O operație 2D poate indica profilul ca sursă a sa. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive și 2D Offset se generează din chain-uri sau straturi selectate.** Celelalte tipuri 2D, inclusiv suprafața frontală, refuză, cu un mesaj care le numește, și nu lasă niciun traseu. 2D Contour, 2D Chamfer, Trace și Engrave se generează și dintr-un profil întreg. Teșirea (teșitura) necesită chain-uri desenate închise: un desen tehnic deschis nu indică nicio parte cu material. Pentru a teși o muchie deschisă a piesei, selectați în schimb acea muchie pe model; o muchie deschisă a modelului își ia partea de la peretele de sub ea. Operațiile de contur, Trace și Engrave acceptă și chain-uri deschise, cu propriile restricții. Un profil întreg este refuzat ca sursă pentru 2D Pocket, Adaptive și Offset. Selectați în schimb chain-urile închise dorite sau un strat. Operațiile de canal și de canal trohoidal necesită un singur contur de canal sau o singură linie mediană selectată, nu întregul profil. O operație așchiază un singur chain: creați câte o operație pentru fiecare canal dintr-un strat. O linie mediană poate fi dreaptă sau curbă (linii și arce tangente, vedeți Slot mai jos). Un chain închis este întotdeauna citit ca un contur de canal, niciodată ca o linie mediană. Wire Contour, din afara grupului de frezare, acceptă un singur chain închis selectat, sub rezerva verificărilor sale pentru sârmă și semifabricat. Un profil nu are o parte de sus sau de jos a modelului: folosiți referințe de înălțime la semifabricat sau fixe. Operațiile 3+2 înclinate pe profiluri sunt refuzate.

Pentru [2D Chamfer](#2d-chamfer), un chain desenat nu dă permisiunea de a teși (cu teșitură) o piesă păstrată. Verificarea suprapunerilor pe întreaga selecție folosește regiunile eșantionate, cu toleranța pentru curbe și grilă descrisă mai jos. Nu este un test exact de intersecție pentru curbele originale. Chain-urile identice și chain-urile imbricate care au o limitare comună sunt, de asemenea, refuzate. Aceste verificări se aplică înainte de generare la orice offset al vârfului și orice parte cu material, inclusiv Auto. Regiunile eșantionate separate, strict imbricate, care se ating pe o muchie sau într-un punct rămân eligibile, sub rezerva verificărilor de mai jos privind partea, scula și spațiul liber pentru offset. Curbele imbricate analitic, mai apropiate între ele decât eroarea lor de eșantionare, pot avea limitări eșantionate care se intersectează și pot fi refuzate. Micile efecte de aliasing ale grilei pot, de asemenea, transforma o atingere reală într-un refuz pentru limitare coincidentă; nu există garanția că orice atingere reală sau curbă imbricată se va genera.

## Adaos de prelucrare pe fund

În **Heights**, la **Face**, **Contur 2D** sau **2D Pocket**, setați **Adaos de prelucrare pe fund** pentru a ajusta ultimul nivel de așchiere. O valoare pozitivă lasă material deasupra **Bottom Z** sau **Cut Z**. O valoare negativă așchiază sub acea înălțime acolo unde verificările pentru piesă, semifabricat și dispozitivul de prindere permit acest lucru. Zero păstrează nivelurile de așchiere obișnuite. **Stock to leave** setează în continuare adaosul de prelucrare radial pe perete. CamCraft refuză un ultim nivel aflat la **Top Z** al operației sau deasupra acestuia. Pentru un adaos de prelucrare diferit de zero la **Face**, activați **Stage down to Cut Z** și setați **Top Z** și **Stepdown**. **Top Z** îi dă lui CamCraft o limită explicită pentru ultima așchiere. Pentru o operație **Face** într-un singur plan, fără **Top Z**, lăsați **Adaos de prelucrare pe fund** la zero.

Proiectele și rețetele de așchiere mai vechi, fără un **Adaos de prelucrare pe fund** salvat, se încarcă cu zero. O bibliotecă ce conține orice adaos de prelucrare diferit de zero folosește versiunea 2 a rețetei de așchiere. Un CamCraft mai vechi refuză întreaga bibliotecă atât timp cât vreo rețetă din ea are un adaos de prelucrare diferit de zero. O bibliotecă numai cu adaosuri de prelucrare zero folosește versiunea 1.

## Suprafață frontală

<!-- catalog:examples:start -->
**Exemple**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Vedere de sus a trecerilor paralele de frezare plană peste partea de sus a semifabricatului.](../../../operation-paths.svg#Face)

**Pentru:** îndepărtarea semifabricatului de deasupra piesei, de obicei prima operație. O operație Face (suprafață frontală) nouă așchiază în trepte de la partea de sus a semifabricatului până la partea de sus a piesei. Punctele de început și de ieșire sunt **Automatic**. În grupul **Geometry** deschis, **Pick start** sau **Pick exit** și un clic pe piesă sau pe semifabricat scriu punctul; generatorul îl fixează pe un colț al feței suprafeței. **Type X Y** pornește de la colțul automat. Alegeți această operație în locul unui buzunar atunci când zona de curățat este întreaga parte de sus a semifabricatului, nu o regiune din interiorul piesei.

**Selecții:** nu este necesară niciuna. Implicit, prelucrează ca suprafață frontală întregul contur al semifabricatului; selecțiile o limitează la o zonă mai mică.

Când selectați o față a suprafeței, legenda înălțimilor din fereastra de vizualizare afișează un rând **Picked face** sub **Cut**: înălțimea feței suprafeței și semifabricatul de deasupra ei. Rândul nu modifică nicio înălțime. Dacă selecția nu dă un plan, rândul spune de ce și ce să selectați în schimb. De exemplu, un "open body" (corp deschis) are o gaură în caroiajul său: reparați caroiajul sau selectați o față a suprafeței unui corp închis. Într-o vedere îngustă, rândul ocupă două linii sau afișează numai înălțimea ori cauza.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Cut Z | partea de sus a modelului + 0 (partea de sus a semifabricatului + 0 când nu este încărcată nicio piesă) |
| Înălțimi | Coborâre în trepte până la Cut Z (Top Z, adâncime de așchiere) | activat: Top Z gol (de la partea de sus a semifabricatului), adâncime de așchiere 0.5 mm |
| Înălțimi | Adaos de prelucrare pe fund | 0 |
| Treceri | Pas lateral (distanța pe Y) | 3 |
| Treceri | Găuri | Ridicare peste ele (sau așchiere în gol peste ele, cu ridicare peste insule; așchiere continuă, drept înainte) |
| Treceri | Trecerea începe la | Auto, neutilizat: rândurile merg de la o margine la alta, deci nu există o ordine dinspre interior sau dinspre exterior |

În **Passes**, activați **Arc turns at row ends** pentru a face racordarea întoarcerilor dintre rândurile de frezare plană. Cu **Arc radius = half the row spacing**, întoarcerea este un semicerc acolo unde încape. Pentru a seta un **Arc radius** mai mic, debifați acea casetă. Unde este loc, CamCraft unește două arce de un sfert de cerc printr-o mișcare dreaptă în afara zonei de frezare plană.

**Do not touch** se află în **Geometry > Boundary > Boundaries**. Alegeți **Pick protected**, selectați fețe ale suprafeței modelului sau chain-uri de muchii, apoi alegeți **Done** și **Apply**. **Clearance** adaugă spațiu în jurul întregului ansamblu al sculei (canale elicoidale, coadă și portsculă). Rândurile de frezare plană se opresc înainte de elementele protejate atunci când fiecare nivel păstrează un spațiu sigur; materialul de acolo rămâne neprelucrat. Când un element protejat blochează unul sau mai multe niveluri inferioare de frezare plană, astfel încât prelucrarea s-ar opri deasupra **Cut Z**, CamCraft refuză operația cu un mesaj care numește elementele (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), în loc să se oprească mai devreme doar cu o notă. Când niciun nivel nu are spațiu sigur pentru frezare plană, CamCraft refuză cu `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Elementele protejate rămân evidențiate cât timp operația este selectată.

**Cel mai mare pas radial.** O operație Face refuză un pas radial mai lat decât poate curăța scula sa într-un singur rând: între două rânduri ar rămâne o nervură. O freză-deget curăță pe lățimea diametrului său. O freză toroidală curăță pe lățimea porțiunii sale plate, adică diametrul minus două raze la colț: o freză toroidală de 10 mm cu raza la colț de 1 mm acceptă cel mult 8 mm. O freză frontală cu plăcuțe indexabile curăță pe lățimea diametrului de așchiere la vârf (DC) minus două raze ale vârfului sculei așchietoare, nu pe diametrul mai mare din partea de sus a așchierii sale: o freză de 45 de grade cu DC 50 și vârful sculei așchietoare de 0.8 mm acceptă cel mult 48.4 mm. O operație Face nouă pornește de la 3 mm pentru orice sculă, deci setați un pas radial mai mic pentru o freză-deget de 2 mm. O față a suprafeței care necesită un singur rând nu citește niciun pas radial.

**Ce nu poate fi atins de partea plată.** O freză toroidală sau o freză cu unghi de atac lasă material deasupra Cut Z acolo unde partea ei plată nu are capacitatea de a ajunge: de-a lungul unui perete, de-a lungul muchiilor unei fețe a suprafeței mai late decât partea plată, care necesită un singur rând, și lângă o gaură peste care trec trecerile fără ridicare. Operația este atunci afișată cu starea incompletă, iar nota ei dă dimensiunea: lățimea unei benzi, înălțimea și lățimea unei creste de colț sau aria de lângă găuri. O freză-deget plată nu lasă o astfel de creastă.

**Refuzuri frecvente:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (pasul lateral de ... mm lasă benzi la care scula nu are capacitatea de a ajunge (cel mult ... mm pentru această sculă)); "staged facing needs a positive stepdown" (frezarea plană în trepte necesită o adâncime de așchiere pozitivă); "Top Z (first cut level) is below Cut Z" (Top Z (primul nivel de așchiere) este sub Cut Z); "clearance plane not above the first cut level" (planul de înălțime de lucru sigură nu este deasupra primului nivel de așchiere); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (nu se poate executa frezarea plană până la Cut Z ... fără a atinge elementele protejate 'Do not touch' ...).

<a id="2d-contour"></a>

## Contur 2D

<!-- catalog:examples:start -->
**Exemple**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Vedere de sus a unui profil offset urmat în jurul unui perete.](../../../operation-paths.svg#Contour)

**Utilizare:** un singur perete, interior sau exterior, urmărit pe un set de niveluri: profile, bosaje și alezaje. Alegeți această operație în locul unui buzunar atunci când trebuie așchiat doar peretele.

**Selecții:** fețe ale suprafeței sau chain-uri închise de muchii pentru perete; un chain deschis poate fi adăugat ca limitare deschisă.

**Pagina de contur.** 2D Contour are o pagină cu o singură coloană, nu file. O bandă de stare din partea de sus afișează un singur cuvânt de stare: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** sau **Blocked**. Sub ea, șase grupuri pliabile conțin setările: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** și **Accuracy and output**. Un grup pliat afișează un rezumat de un rând al valorilor sale, iar un grup cu o problemă afișează un semn de avertizare. Fiecare rând de înălțime (**Clearance**, **Retract**, **Top**, **Bottom**) afișează dedesubt rezultatul ca Z în work offset-ul amplasării; acolo unde nu se poate indica un Z în work offset (un WCS rotit, întors sau cu piesa în arborele principal), afișează Z global și explică motivul. **Generate**, **Apply** și **Close** se află în partea de jos a paginii; **Rename**, **Clear toolpath**, **Discard edits** și **Delete operation** se află în meniul său cu mai multe opțiuni.

**Finish in this operation** (grupul Passes) execută o secvență de finisare după trecerea de degroșare. Dezactivată, operația nu are nicio înregistrare de finisare. Activată, pornește cu un **Finish allowance** (`A`) de 0.25 mm (materialul radial pe care trecerile de finisare îl îndepărtează în plus față de **Stock to leave** `S`), **Finishing passes** (`N`) 1 (de la 1 la 64) și **Spring passes** 0 (de la 0 la 4).

- **Benzi radiale:** banda de degroșare așchiază la `S + A`, fiecare trecere de finisare `i` (`1..=N`) așchiază la `S + A * ((N - i) / N)`, astfel încât ultima trecere de finisare ajunge la `S`, iar fiecare trecere de calibrare repetă acel traseu final pe perete la `S`. Valoarea finală **Stock to leave** (`S`) rămâne pe perete și pe fund. De exemplu, `S = 0` mm, `A = 0.30` mm, `N = 2` și `1` trecere de calibrare dau adaosurile de prelucrare ale benzilor `0.30, 0.15, 0, 0` mm: banda de degroșare lasă `0.30` mm, trecerea de finisare 1 lasă `0.15` mm, trecerea de finisare 2 așchiază până la `0` mm (`S`), iar trecerea de calibrare repetă acel traseu pe perete la `0` mm. Cu `S = 0.10` mm și aceleași `A`, `N` și trecere de calibrare, fiecare bandă este mai mare cu `0.10` mm (`0.40, 0.25, 0.10, 0.10`) și rămân `0.10` mm de material de lăsat; adaosul de prelucrare pentru finisare `A` este materialul dintre banda de degroșare și `S`, nu materialul care rămâne la final.
- **Finish feed:** **Override finish feed** (grupul Tool) copiază valoarea curentă **Feed** în **Finish feed** atunci când este activată, apoi o păstrează independentă de modificările ulterioare ale **Feed**; debifarea ei face ca trecerile de finisare și de calibrare să preia din nou avansul **Feed**. Valoarea suprascrisă rămâne în operație cât timp secvența de finisare este dezactivată.
- **Lead-uri, retrageri și refuzuri:** fiecare bandă reutilizează setările de lead ale operației și execută o retragere în planul de înălțime de lucru sigură între benzile radiale. Se aplică restricțiile existente pentru compensarea frezei (G41/G42), iar dacă o bandă ulterioară nu poate fi așchiată curat, operația este refuzată cu un mesaj care o numește.
- **Când să folosiți o operație separată:** folosiți operații separate de degroșare și de finisare atunci când finisarea necesită altă sculă sau altă strategie de intrare și folosiți o trecere de finisare **2D Pocket** separată pentru curățarea zonei unui buzunar, în loc să repetați un traseu de curățare a zonei. Apply trimite valorile prin aceeași editare anulabilă ca MCP, iar o valoare greșită este refuzată cu un mesaj care o numește.

Pentru un profil DXF plasat, fiecare chain deschis de schiță are o opțiune **Centerline**, **Left** sau **Right** în **Per-chain overrides**. Left și Right așază centrul sculei la o distanță de o rază a frezei plus **Stock to leave** față de chain. Prima primitivă, în ordinea importului, care aparține chain-ului îi definește direcția. În această ordine, entitățile directe se află înaintea INSERT-urilor expandate; elementele proprii ale unui bloc se află înaintea INSERT-urilor imbricate. Oglindirea se aplică înaintea acestei alegeri. Primitivele cu direcții amestecate nu au o singură direcție desenată, deci verificați capetele raportate și previzualizarea. Left și Right folosesc această direcție după **Reverse**; modificarea setării climb a operației schimbă direcția de așchiere, nu partea fizică aleasă. Centerline păstrează parcursul existent pe chain. O alegere explicită Left/Right are prioritate față de setarea Side a operației pentru acel chain. Chain-urile închise de schiță își păstrează opțiunile Auto, Inside și Outside.

Selectarea din nou a geometriei sau schimbarea sursei elimină alegerile Left/Right moștenite pentru chain-urile care nu mai sunt selectate; Undo restaurează împreună sursa și alegerile ei. Rândurile vechi inactive Inside/Outside sau Reverse nu au niciun efect. Un rând Left/Right furnizat explicit trebuie să numească un chain deschis selectat; altfel este refuzat cu un mesaj care îl numește, inclusiv după deschiderea unui proiect. Dacă profilul selectat nu poate fi citit, CamCraft îi păstrează alegerile și raportează eroarea de citire, în loc să le șteargă fără să anunțe.

MCP folosește aceeași setare în `set_operation_geometry`: o selecție `sketch_chain` poate conține `"side":"left"` sau `"side":"right"`, cu `"reverse":true` opțional. Omiteți `side` sau dați `null` pentru un parcurs deschis pe centru. Pentru un chain deschis de schiță, `list_features` returnează `drawn_start` și `drawn_end` în coordonate globale. Alegeți Left/Right privind de la `drawn_start` spre `drawn_end`, apoi aplicați Reverse. Ambele câmpuri sunt null pentru un chain închis. Câmpurile mai vechi `start` și `end` își păstrează ordinea canonică pentru clienții existenți și pentru deplasarea neschimbată pe centru, fără opțiune setată; ele nu identifică direcția de desenare. Inside/Outside pe un chain deschis și Left/Right pe un chain închis sunt refuzate cu un mesaj care numește chain-ul. Aceste alegeri per chain nu modifică elementele de interfață **Boundaries** pentru partea cu material și nu se aplică operației de teșitură 2D Chamfer.

Un chain de schiță cu parte aleasă care se atinge singur, revine pe același traseu sau are un offset pliat este refuzat cu un mesaj care numește chain-ul. La adâncimea de așchiere, parcursul său principal, pătrunderea, lead-urile și extensiile lead-urilor trebuie să păstreze față de pereții închiși selectați și față de pereții deschiși cu parte aleasă o distanță cel puțin egală cu raza frezei plus **Stock to leave**. Toleranța pentru atingere razantă este cea mai mică dintre 0.01 mm și jumătate din acel offset; un contact efectiv duce în continuare la refuz. Un lead care traversează o altă ramură a acelui perete este refuzat chiar și la lucrările doar cu semifabricat. Traseele chain-urilor închise sunt verificate și față de pereții deschiși cu parte aleasă, inclusiv înălțimea superioară din sursă a acestora, atunci când este preluată în așchiere. Un refuz numește peretele și chain-ul așchiat sau precizează că este un grup, atunci când mai multe bucle închise sunt așchiate într-o singură trecere. Chain-urile deschise parcurse pe centru, fără opțiune setată, nu sunt pereți și își păstrează mișcarea cerută, dar așchierile lor finale trebuie, de asemenea, să ocolească un perete cu parte aleasă din aceeași operație. Folosiți o operație separată pe centru pentru o traversare intenționată. Fără niciun chain deschis cu parte aleasă, comportamentul existent rămâne neschimbat. Parcursurile pe centru fără opțiune setată își păstrează, de asemenea, mesajele de refuz existente. Tab-urile și selecțiile de start/ieșire din sursă sunt și ele refuzate pentru acel parcurs. Verificările existente pentru compensarea din Comandă CNC/compensarea de uzură la chain-urile deschise se aplică în continuare; lead-urile, nivelurile de adâncime, intrările și legăturile își păstrează comportamentul existent. Inspectați previzualizarea și traseul generat înainte de post-procesare.

Aceste verificări suplimentare ale pereților folosesc aproximări prin coarde, nu distanța exactă până la curbă. Arcele CL cer o săgeată a coardei de 0.001 mm; eșantioanele pentru chain-urile DXF cer 0.0001-0.0005 mm, în funcție de toleranța operației. Fiecare eșantionare limitează un arc la 1024 segmente. Când aceste erori cerute sunt atinse, distanța liberă reală poate fi cu aproximativ 0.0015 mm mai mică decât rezultatul eșantionat, pe lângă abaterea admisă la atingere. La un arc foarte mare, limitele eșantionării pot face coardele mai puțin precise. Verificarea cere atunci o distanță liberă mai mare, astfel încât această limită rămâne valabilă. Un arc de intrare vertical (XZ sau YZ) poate fi refuzat chiar deasupra materialului, la cel mult dublul propriei erori de coardă. Dacă coardele unui chain deschis cu latură aleasă au abateri prea mari pentru a-i verifica propria deplasare, chain-ul este refuzat, iar mesajul îl numește. Împărțiți curba în arce mai scurte. Un chain închis nu este refuzat doar din acest motiv, ci numai când o tăietură pe o latură aleasă ajunge aproape de el.

Modificarea geometriei importate, a straturilor sau a ordinii de desenare într-un desen tehnic sursă face ca o operație cu un chain Left/Right să nu mai fie actuală. Aceasta include chain-urile pe care nu le-ați selectat și modificările care păstrează toate ID-urile chain-urilor. Generați din nou operația.

Cu **Do not touch**, previzualizarea arată în continuare deplasarea nominală. Ea citește elementele protejate pentru a corespunde deciziei de la generare; Generate verifică traseul de așchiere care rămâne după ce zonele protejate îl decupează. Într-o amplasare cu un work offset înclinat, previzualizarea poate arăta o deplasare pe care Generate o refuză.

| Grup | Setare | Implicit |
|---|---|---|
| Geometrie | Latura | Auto (Inside, Outside); Auto poate alege Inside pe baza inelelor selectate și anunță acest lucru |
| Înălțimi | Retragere (între treceri) | partea de sus a semifabricatului + 10 |
| Înălțimi | Adâncime de așchiere | 5 |
| Înălțimi | Adaos de prelucrare pe fund | 0 |
| Treceri | Adaos de prelucrare de lăsat | 0 |
| Treceri | Număr / lățime / înălțime file | 0 / 5 / 1 |
| Apropiere / Îndepărtare | Apropiere/ieșire | Linear, lungime 8 (None, Arc, Tangential, Perpendicular) |
| Apropiere / Îndepărtare | Intrare | Pătrundere, raza elicei 1 |
| Precizie și ieșire | Toleranță | 0.01 |

O filă nu trebuie să fie mai înaltă decât tăietura. Cu filele activate, o înălțime a filei mai mare decât adâncimea de așchiere (Top Z minus Bottom Z) este refuzată cu un mesaj care o numește, de exemplu "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", astfel încât un salt peste filă nu poate urca niciodată peste planul de înălțime de lucru sigură.

**Pozițiile filelor.** În mod implicit, filele sunt distribuite uniform de jur împrejurul fiecărui inel închis. Pentru a pune fiecare filă acolo unde o cere lucrarea, indicați-i poziția ca punct X/Y al modelului: prin MCP, `edit_operation` cu `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (numărul trebuie să fie egal cu numărul de poziții); fișierul de proiect le păstrează sub `picks.tabs`, iar un astfel de fișier este salvat ca versiunea 104, astfel încât un CamCraft mai vechi îl refuză în loc să distribuie filele uniform. Deocamdată, pagina Contour arată doar numărul de file. Fiecare poziție aparține inelului închis cel mai apropiat de ea - selectați pe perete sau lângă el, la cel mult un diametru și jumătate al sculei plus adaosul de lăsat față de traseul frezei - și acolo se centrează o filă. Fiecare inel pe care numărul de file l-ar prevedea cu file - fiecare inel așchiat sub partea de sus a filei, iar la un contur pe întregul model inelele fiecărei benzi de adâncime - are nevoie de cel puțin o poziție: un inel fără nicio poziție și-ar putea desprinde piesa, așa că conturul este refuzat, iar locația din refuz marchează acel inel. Numai un inel în care nu încape nicio filă rămâne întreg sub partea de sus a filei, ca și în cazul numărului de file. Un refuz numește o filă prin numărul ei din listă. Fila respectă aceeași regulă ca o filă stabilită prin număr: sub partea de sus a filei rămâne neașchiată lățimea ei plus diametrul sculei, mai lată acolo unde un colț sau un lead o cere pentru a păstra lățimea, și nu este mutată niciodată. O poziție la care regula nu poate fi respectată este refuzată cu un mesaj care o numește și nu se taie nimic: în afara oricărui inel, două file care se suprapun sau se unesc într-una, o filă mai lungă decât inelul ei, un inel care nu este așchiat sub partea de sus a filei, o filă în care intră o altă tăietură. Deocamdată, un punct de pornire alături de poziții indicate, un contur înclinat (3+2), o sursă de tip schiță DXF, contururile deschise și elementele **Do not touch** refuză pozițiile indicate; selectarea lor în viewport și o listă pe pagina Contour vin în etapa următoare.

**Side Auto pe un inel selectat** citește piesa la nivelul propriu al inelului. Se uită imediat sub partea de sus și imediat deasupra părții de jos a intervalului de înălțimi al selecțiilor și întreabă pe ce latură se află material. De aceea, marginea unui alezaj (gaură înfundată) este așchiată din interior, chiar dacă fundul alezajului umple conturul piesei văzut de sus. Dacă cele două niveluri nu concordă sau dacă există material pe ambele laturi, Auto refuză cu un mesaj care numește inelul: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". În acest caz, setați singur Side. Dacă la niciun nivel nu apare material pe vreo latură (o piesă din tablă), decide conturul piesei.

Este refuzat și un inel selectat a cărui latură aleasă se află în piesă la fiecare nivel, în loc să se taie doar planul superior ca așchiere în gol. De exemplu, Outside pe peretele unei găuri: mesajul numește inelul, partea de sus a piesei și remedierea: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Un Contour pe întregul model rămâne neschimbat. Acolo unde un Contour pe întregul model lasă semifabricat neîndepărtat între baleierile a două contururi, o notă numește locul și înălțimea ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Traseul sculei este același; îndepărtați acel material din semifabricat cu un pocket sau verificați că peretele poate rămâne în picioare.

Un contur deschis selectat pe o piesă se taie pe latura sa de așchiere în gol, cu un offset egal cu raza sculei plus adaosul de lăsat. În schimb, pentru un contur selectat pe semifabricat, **Side** alege offsetul: Inside merge spre semifabricat, iar Outside se îndepărtează de el. Auto se îndepărtează de piesă; are nevoie de o piesă a cărei latură poate fi stabilită fără echivoc la fiecare nivel. O latură ambiguă este refuzată. Verificați traseul generat înainte de post-procesare. CamCraft refuză un contur deschis a cărui latură de așchiere în gol se schimbă sau al cărui offset taie piesa păstrată. Un contur cu sursa pe piesă, care nu are material al piesei alături, păstrează o deplasare pe linia de centru, iar notele traseului spun acest lucru.

În **Passes**, activați **Arc turns at corners** pentru racordarea colțurilor care întorc spre zona de așchiere în gol. Colțurile care întorc spre piesă rămân ascuțite, iar notele traseului le identifică. **Arc radius = tool radius** este setarea automată. Dezactivați-o pentru a introduce un **Arc radius**.

O intrare **Ramp** în interior coboară de-a lungul lead-ului și al inelului la unghiul de intrare. Un unghi de intrare nesetat înseamnă 3 degrees, independent de unghiul de legătură. Dacă este prea puțin loc pentru această rampă, traseul raportează înlocuirea făcută și folosește avansul de pătrundere. Citiți notele de intrare generate.

La un contur exterior, **Ramp** coboară de asemenea de-a lungul apropierii și al inelului până la fiecare nivel. **Helix** folosește aceeași rampă, nu o orbită în elice; o notă a traseului explică înlocuirea o singură dată. Valoarea implicită **Plunge** rămâne neschimbată. Acolo unde la nivelul respectiv se află file sau unde apropierea și inelul sunt prea scurte pentru unghiul rampei, traseul folosește în schimb o coborâre razantă la apropiere și numește motivul. Verificați aceste note și coborârea generată. Aceasta nu garantează o rampă între toate inelele de la aceeași adâncime.

O intrare **Arc** la un contur exterior coboară lângă perete, pe un arc care se termină în direcția primei tăieturi. Deplasarea rapidă se oprește la **Plunge height** deasupra părții de sus a semifabricatului (2 mm în mod implicit), ca la celelalte intrări. Apoi scula coboară până la începutul arcului cu avansul de pătrundere. Arcul complet se parcurge cu avansul de așchiere, inclusiv prima sa porțiune abruptă. Pentru a face arcul mai lent, setați **Entry feeds > Ramp / helix / arc feed**.

O rampă pe o apropiere curbă sau în arc rămâne în zona de așchiere în gol a apropierii atunci când coborârea încape acolo și merge pe inel numai când apropierea este goală sau prea scurtă. Porțiunile în arc ale rampei sunt scrise ca arce elicoidale la toleranța operației, nu ca multe coarde drepte scurte; unghiul rampei se păstrează în ambele cazuri. Aceasta înlocuiește rampa anterioară, care continua până pe perete.

Cu compensare în Comandă CNC sau compensare de uzură (**In control (G41/G42)** sau **Wear (G41/G42)** sub **Accuracy and output > Cutter compensation > Compensation**), intrările Ramp și Helix (**Entry > Type**) sau tranzițiile între niveluri (**Linking > Level to level**) sunt refuzate cu un mesaj care le numește (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Deoarece rampa coboară de-a lungul apropierii și al inelului înainte ca G41/G42 să se activeze, registrul de rază a frezei sau de uzură din Comanda CNC nu se aplică acelei coborâri, care ar putea produce o tăietură în peretele finisat. Folosiți o intrare și o tranziție **Plunge** sau **Arc**, ori treceți la compensarea **In computer**; nu eliminați verificarea compensării pentru a obține un traseu.

**Compensarea în comanda CNC și compensarea de uzură pe un contur deschis.** **In control** și **Wear** funcționează și pe un contur deschis a cărui parte cu material este cunoscută: un chain de schiță setat pe Left sau Right, o limitare deschisă cu încadrare Inside sau Outside și un șir deschis de muchii selectat pe o piesă, cu material lângă el. O linie de centru deschisă nu are niciun perete față de care să se aplice offsetul și rămâne refuzată cu un mesaj care o numește: un chain de schiță fără setare, o limitare deschisă pe propria linie de centru (încadrare On) sau un șir fără material al piesei lângă el. Pentru acestea alegeți **In computer**. G41/G42 se activează la intrare, iar G40 anulează compensarea la ieșire, așa că mișcările de tip lead au nevoie de spațiu: un lead Perpendicular sau Linear cu o lungime cel puțin egală cu raza sculei sau, la un lead Arc sau Tangential, câte o extensie **Before lead-in** și **After lead-out** (**Lead in / Lead out > Extensions**), fiecare de cel puțin raza sculei. Un lead Linear se prelungește dincolo de capetele deschise, cu așchiere în gol, astfel încât la un canal deschis îngust intrarea și ieșirea se pot face în continuare pe benzi paralele. Filele, racordările de colț, **Overlap past the start**, legăturile fără ridicare, intrările Ramp și Helix (în elice) și amplasările înclinate (3+2) rămân refuzate cu compensare în comanda CNC sau compensare de uzură, la fel ca o retezare a traseului de către **Do not touch** și un colț interior sau un arc prea strâns pentru freză în modul cu compensare în comanda CNC.

<div class="guide-pair">

![Traseu de contur 2D fără apropiere, cu pătrundere direct pe colțul piesei de prelucrat](../../../images/guide/op-2d-lead-before.png) *Înainte: cu Lead setat pe None, pătrunderea se face direct pe contur.*

![Traseu de contur 2D cu o apropiere în arc de șase milimetri care se curbează tangențial în perete](../../../images/guide/op-2d-lead-after.png) *După: apropierea în arc intră tangențial din zona liberă a semifabricatului.*

</div>

**Refuzuri frecvente:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (alezajul este mai îngust decât scula - comutați Side pe Outside sau alegeți o sculă mai mică); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (interstițiul nu poate fi prelucrat prin așchiere: este mai îngust decât diametrul sculei); "a Contour's open boundary must be an open chain" (limitarea deschisă a unei operații de contur trebuie să fie un chain deschis); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (compensarea nu urmărește intrarea sau tranziția de nivel).

2D Contour acceptă fețe ale suprafețelor și muchii de tip **Do not touch** (grupul Geometry, **Boundaries**). Întreaga sculă le ocolește în așchieri, mișcări de tip lead, legături și pătrunderi. O așchiere care nu le poate ocoli este refuzată cu un mesaj care o numește.

**Secvența de finisare.** Cu **Finish in this operation** activat (grupul Passes), operația Contour prelucrează o secvență de finisare pe inele închise selectate, pe șiruri deschise selectate și pe surse de tip model întreg și semifabricat. Banda de degroșare așchiază la adaosul de semifabricat de lăsat plus **Finish allowance**. Trecerile de finisare coboară apoi în părți egale până la adaosul de semifabricat de lăsat, iar fiecare trecere de calibrare așchiază la adaosul de semifabricat de lăsat. Fundul rămâne la adaosul de semifabricat de lăsat în fiecare bandă. Banda de degroșare lucrează cu **Feed**; benzile de finisare și cele de calibrare lucrează cu **Finish feed** sau cu Feed când nu este setată o valoare proprie, iar avansurile mișcărilor de tip lead urmează avansul benzii lor. Fiecare bandă este planificată din nou, cu propriile mișcări de tip lead și niveluri de adâncime, iar între benzi scula urcă în planul de înălțime de lucru sigură. O bandă radială este prelucrată complet, cu toate inelele, șirurile și nivelurile de adâncime ale ei, înainte de a începe banda următoare. O bandă care nu poate fi prelucrată duce la refuzarea operației cu un mesaj care numește banda și distanța ei față de perete, de exemplu `rough band 1 of 2 at 6.0000 mm from the wall`.

O singură listă de selecție poate conține inele închise împreună cu șiruri deschise. Fiecare bandă radială așchiază atunci mai întâi inelele ei și apoi șirurile ei, iar între cele două scula urcă în planul de înălțime de lucru sigură. Filele, elementele **Do not touch**, compensarea în comanda CNC (Control) sau compensarea de uzură (Wear), o înclinare 3+2 și o sursă de tip schiță DXF sunt refuzate atunci când sunt folosite în combinație cu secvența, cu un mesaj care le numește, și nu sunt prelucrate ca o singură trecere.

**Punctul de început pe un șir deschis.** Un punct de început pe care îl selectați pe un șir deschis al piesei sau al semifabricatului este preluat la acel capăt al șirului de la care începe așchierea. Punctul este un punct al șirului, nu al traseului sculei. O selecție pe celălalt capăt, de-a lungul șirului sau pe un început care ar putea aparține la două capete este refuzată cu un mesaj, iar mesajul de refuz numește capătul care trebuie selectat.

**Piesele care nu pot fi citite sunt refuzate.** O operație Contour nu mai raportează o așchiere sau "the part is solid below it" (piesa este plină dedesubt) atunci când o secțiune în adâncime a piesei nu poate fi citită. Traseele pe model întreg, pe piesă, de evitare și pe elemente selectate refuză cu un mesaj care spune explicit că secțiunea nu poate fi citită (de exemplu, un înveliș deschis sau non-manifold). Un contur exterior care, după normalizare, se reduce la nimic nu mai este considerat liber. Reparați sau reimportați modelul, apoi generați din nou.

**Scule fără tăiere pe centru.** O sculă fără tăiere pe centru coboară prin pătrundere la o apropiere sau de la un nivel la altul numai acolo unde întregul ei disc nu se suprapune cu semifabricatul declarat al amplasării. CamCraft verifică acest lucru față de o acoperire prudentă a semifabricatului, mărită cu eroarea caroiajului semifabricatului (la o bară rotundă este inclus cercul real dintre coardele caroiajului). Fără un semifabricat declarat sau acolo unde discul se suprapune cu acoperirea, coborârea este refuzată cu un mesaj care o numește, la fel ca un semifabricat al cărui caroiaj are o fidelitate necunoscută.

**Înălțimea de început a avansului.** Grupul **Feed start** din fila Lead in / Lead out, care stabilește unde o pătrundere trece de la deplasare rapidă la avans, este citit numai de 2D Contour și 2D Pocket. Orice alt tip de operație refuză o înălțime specificată, cu un mesaj care o numește (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** este în continuare acceptat la toate tipurile. Un proiect salvat de o versiune anterioară cu o înălțime specificată la alt tip de operație se deschide cu înălțimea citită ca Auto și cu o notă de încărcare care numește operația.

## 2D Pocket

<!-- catalog:examples:start -->
**Exemple**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Vedere de sus a trecerilor care curăță interiorul unui buzunar.](../../../operation-paths.svg#Pocket)

**Pentru:** curățarea interiorului unei zone închise până la un fund, cu insulele lăsate în picioare. **Detect pockets / slots** din pagina Model găsește buzunarele și creează câte unul pentru fiecare rând.

**Selecții:** o față a suprafeței de fund sau un chain închis de muchii; un chain deschis este refuzat pentru o limitare de includere sau de excludere.

Pe un profil DXF, selectați chain-uri închise sau un strat al profilului. Un chain aflat în interiorul altui chain selectat din același profil este o insulă. Chain-urile din profiluri diferite nu formează niciodată insule unele în altele. O buclă selectată dintr-un profil, care înconjoară o insulă a altui profil, curăță și acea insulă. Chain-urile deschise și cele care se suprapun parțial sunt refuzate cu un mesaj care le numește atunci când le selectați. Un buzunar pe chain-uri DXF nu acceptă înclinare. Ștergeți înclinarea. Setați înălțimile pornind de la semifabricat, deoarece un profil DXF nu are înălțimi de model. 2D Adaptive și 2D Offset acceptă aceleași selecții.

| Filă | Setare | Implicit |
|---|---|---|
| Treceri | Strategie | Auto (Zigzag, Waterline, Offset rings); Auto alege Waterline pentru un contur rotund, altfel Zigzag |
| Treceri | Pas lateral | 3 |
| Treceri | Adaos de prelucrare de lăsat | 0 |
| Treceri | Optimal load (% din D) | circa 14.6 (folosit de Offset rings) |
| Treceri | Trecerea începe la | Auto (Inside, Outside); folosit de Waterline și Offset rings |
| Înălțimi | Adâncime de așchiere | 5 |
| Înălțimi | Adaos de prelucrare pe fund | 0 |
| Apropiere / Îndepărtare | Intrare | Helix, rază 1 (Plunge, Ramp, Arc) |

**Un pas prea mic pentru post-procesor.** Distanța dintre treceri (pasul lateral sau pasul dat de **Optimal load**) trebuie să fie de cel puțin 0.001 mm, cel mai mic pas pe care îl poate arăta o coordonată scrisă de post-procesor. La un pas mai mic s-ar post-procesa mișcări care se rotunjesc la același cuvânt, așa că este refuzat, cu un mesaj care îl numește, înainte de a se construi vreo geometrie ("stepover ... mm is below the 0.001 mm posting lattice" sau "optimal-load step ...").

**Ramp fără unghi de rampă.** O intrare **Ramp** fără un unghi de rampă setat coboară la 3 grade de-a lungul primei așchieri, niciodată mai abrupt. Unde rampa nu încape, o elice îi ia locul, iar nota traseului o numește. Unde nu încape nici o elice, operația este refuzată cu un mesaj care o numește ("entry refused: no ramp at the default ramp angle and no helix fits"); încercați o rază de elice mai mică sau o altă intrare. Intrarea nu face niciodată o pătrundere în semifabricat plin în locul rampei.

![Operație de buzunar 2D selectată, cu panoul de parametri ai trecerilor (Passes) și cu un traseu de buzunar pe mai multe niveluri în fereastra de vizualizare](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Traseu de buzunar 2D în zigzag cu un pas lateral mare, de patru virgulă cinci milimetri, care lasă o distanță mare între treceri](../../../images/guide/op-2d-stepover-before.png) *Înainte: un pas lateral mai mare (4.5 mm) distanțează mai mult trecerile.*

![Traseu de buzunar 2D în zigzag cu un pas lateral fin, de un milimetru virgulă opt, care acoperă fundul cu treceri dese](../../../images/guide/op-2d-stepover-after.png) *După: un pas lateral mai mic (1.8 mm) așază trecerile apropiat pe tot fundul.*

</div>

<div class="guide-pair">

![Traseu de buzunar 2D waterline cu intrare prin pătrundere verticală direct în fundul buzunarului](../../../images/guide/op-2d-entry-before.png) *Înainte: intrarea Plunge (pătrundere) coboară drept de-a lungul axei Z.*

![Traseu de buzunar 2D waterline cu intrare elicoidală în spirală, care coboară treptat în rampă la fiecare adâncime a buzunarului](../../../images/guide/op-2d-entry-after.png) *După: intrarea Helix (în elice) coboară în spirală pe raza programată.*

</div>

**Pass starts at** (fila Passes) stabilește unde începe fiecare nivel de inele. Este aceeași opțiune ca la 2D Offset:

- **Auto** așchiază inelele de la mijlocul zonei spre exterior. Când zona are o insulă, iar muchia ei exterioară se află de jur împrejur în afara semifabricatului, Auto începe de la muchia exterioară, la fel ca **Outside**. Astfel, o tăietură străpunsă nu desprinde fâșia de semifabricat dintre insulă și marginea semifabricatului.
- **Outside** începe de la muchia exterioară a zonei și lucrează spre interior. Cu o încadrare Outside, muchia exterioară este marginea semifabricatului.
- **Inside** începe de la peretele insulei sau al piesei și lucrează spre exterior.

Numai strategiile cu inele (Waterline, Offset rings) au o ordine a inelelor. La trecerile inelare în jurul unei piese, o legătură între inele care nu poate rămâne la adâncime ridică scula la planul **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** o ridică la înălțimea de lucru sigură, iar **Retract plane** sau **Keep down** o ridică la planul de retragere, planul fiind numit în nota grupată despre ridicări. Selectarea **Helix** (elice), **Ramp** sau **Plunge** cu **Inside** sau **Outside** la Waterline sau Offset rings păstrează acea intrare și generează un singur avertisment consultativ (`entry_not_recommended`) care recomandă **Arc**. Rândurile Zigzag și prelucrarea de rest își păstrează propria ordine și legăturile de dinainte. Când setați Inside sau Outside pentru ele, notele traseului spun că opțiunea nu este folosită.

**Do not touch** se aplică și la 2D Pocket, inclusiv la prelucrarea de rest. În **Geometry > Boundary > Boundaries** (limitare), alegeți **Pick protected** și selectați fețe ale suprafețelor modelului sau chain-uri de muchii. Alegeți **Done**, setați **Clearance** și alegeți **Apply**. Zona interzisă protejează canalele elicoidale, coada și portscula sculei la așchieri, intrări, legături cu scula menținută jos, legături cu deplasare rapidă și la ridicarea finală la înălțimea de lucru sigură. Clearance adaugă o distanță suplimentară la **Stock to leave**. O așchiere fără loc sigur este refuzată cu un mesaj care o numește; verificați semifabricatul rămas în jurul elementelor protejate. Instrumentul MCP `set_operation_do_not_touch` setează aceeași protecție.

O degajare de colț planificată la care nicio trecere nu are capacitatea de a ajunge nu este o așchiere finalizată. Notele operației identifică colțul limitării: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Fiecare colț omis este numit o singură dată, chiar dacă apare pe mai multe niveluri. Materialul rămâne în acel colț. Verificați traseul și schimbați scula, limitarea sau alegerea degajării, după necesități; regenerați și verificați înainte de post-procesare.

**Entry positions (pre-drilled)** (fila Lead in / Lead out): textul afișat la trecerea cursorului peste comutator spune că scula face o pătrundere dreaptă în jos într-o gaură pregăurită de o operație de găurire anterioară din această amplasare, atunci când gaura lasă loc liber sculei până la acel nivel; celelalte niveluri păstrează metoda de intrare setată în câmpul Entry de deasupra comutatorului.

**Avertisment la editare privind încăperea sculei:** când scula unei operații 2D Pocket nu are nicio poziție în interiorul regiunii exacte pe care o va așchia Generate (după scăderea razei sculei și a **Stock to leave**), CamCraft avertizează în momentul editării, fără să aștepte un refuz la generare. Aceeași recomandare apare în fila **Geometry** a operației din aplicație și ca un câmp `warning` de nivel superior în răspunsurile MCP `add_operation`, `edit_operation`, `set_tool` și `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Editarea reușește totuși și poate fi în continuare anulată. Nu se emite niciun avertisment când scula încape (de exemplu, cu limitarea **Outside**, care începe cu așchiere în gol), când prelucrarea de rest este activă sau când regiunea generatorului nu poate fi construită în momentul editării (de exemplu, un sistem 3+2 înclinat, un WCS rotit sau un contur de schiță), astfel încât un buzunar valid nu primește niciodată un avertisment pe baza unei estimări grosiere.

**Refuzuri frecvente:** "pocket is narrower than the tool" (pentru o bandă cu sursa în semifabricat în jurul unei piese, refuzul numește banda de semifabricat, diametrul sculei, adaosul de lăsat pe fiecare perete și, la o bandă dreptunghiulară, lățimea laterală minimă și sugerează o sculă mai mică, o margine mai lată a semifabricatului sau o operație 2D Contour); "stepover leaves bands the tool cannot reach"; o selecție care "projects to a line from above and bounds no area".

Pocket, 2D Adaptive și 2D Offset pot folosi și două muchii deschise ale piesei ca pereți ai unei benzi. Conturul semifabricatului îi închide capetele. Ambii pereți trebuie să fie orizontali la aceeași înălțime și să meargă unul de-a lungul celuilalt fără să se intersecteze. **Extend past** prelungește capetele deschise ale benzii de-a lungul pereților, fără să o lărgească. Cu prelungire zero, centrul sculei se oprește la o rază în interiorul marginii semifabricatului; o prelungire de cel puțin o rază depășește acea margine. Selecțiile mixte, deschise și închise, benzile ambigue și limitarea sculei On sau Outside sunt refuzate.

Un canal înfundat în formă de U poate folosi fața suprafeței de fund sau toate cele trei muchii ale marginii. Cei doi pereți laterali și capătul închis definesc canalul; conturul semifabricatului îi închide gura deschisă. **Extend past** deschide acea gură dincolo de marginea semifabricatului. Un perete lipsă, înălțimi inegale ale pereților sau o gură ambiguă duc la refuz.

**Arc turns at corners and links** realizează racordarea colțurilor la operațiile din familia pocket. Câmpul său opțional **Arc radius** ia implicit valoarea razei sculei când nu este specificat. O rază specificată trebuie să fie de cel puțin 0.01 mm și nu mai mare decât raza sculei. Notele traseului raportează materialul rămas în colțuri din cauza racordării. Metoda trohoidală din Adaptive refuză această opțiune, deoarece buclele sale asigură deja mișcarea în arc.

**Rest machining** din **Passes** permite unei scule mai mici să așchieze ceea ce a lăsat degroșarea anterioară. Activați-o, alegeți **Rest stock from > Previous operations**, apoi **Apply**. CamCraft citește semifabricatul lăsat de operațiile anterioare din această amplasare la fiecare adâncime de așchiere; ascunde cotele introduse ale sculei anterioare. **Rest allowance** mărește zona de rest astfel încât să se suprapună peste așchierea anterioară. De exemplu, faceți degroșarea unui buzunar cu o freză de 12 mm, apoi puneți după ea o operație Pocket de 6 mm pentru a curăța colțurile rămase. Generați programul în ordine. Dacă operațiile anterioare nu au îndepărtat nimic la acele adâncimi, se așchiază întregul buzunar; dacă nu rămâne nimic, generarea raportează "no rest material".

Prelucrarea de rest acceptă Waterline, Offset rings și Zigzag; Auto folosește Waterline. Vechea strategie Pocket Adaptive este refuzată. Traseele anterioare lipsă sau neactualizate sunt refuzate cu un mesaj care le numește: "generate the program in order" sau "regenerate the program in order". O operație anterioară suprimată, cu o așchiere înregistrată, duce și ea la refuz; anulați suprimarea ei sau alegeți **Entered tool**, care se bazează pe cotele introduse de dumneavoastră în loc să citească așchierile anterioare. Prelucrarea de rest din operațiile anterioare este refuzată la o operație Pocket înclinată; eliminați înclinarea sau folosiți Entered tool. Intrarea pregăurită și prelucrarea de rest nu pot fi combinate; dezactivați una dintre ele.

**O gaură prin fund nu este o insulă.** O gaură care străbate fundul selectat al unui buzunar este acoperită de așchiere, nu lăsată în picioare ca insulă: un lamaj deasupra unei găuri străpunse se prelucrează ca buzunar cu o sculă care încape în lamaj, iar un canal cu găuri prin fund nu rămâne cu nervuri de-a curmezișul. **Detect pockets / slots** (și instrumentul MCP `detect_pockets`) numără ca insule numai inelele interioare cu material care se ridică deasupra fundului și le listează pe celelalte ca `holes`.

**Un buzunar deschis se așchiază dincolo de marginea sa deschisă.** O operație 2D Pocket pe un fund selectat depășește fiecare margine deschisă, acolo unde dincolo de ea nu se află material al piesei: centrul sculei trece de margine cu jumătate din raza sculei, astfel încât freza o depășește cu o rază și jumătate și nu lasă nicio pojghiță de-a lungul marginii și niciun material în colțurile unde un perete o întâlnește. **Stock to leave** se aplică numai pereților, nu și marginii deschise. Un buzunar închis rămâne neschimbat, la fel și o zonă pe care ați desenat-o dumneavoastră cu **Boundaries**. O crestătură deschisă puțin mai lată decât scula este așchiată; o crestătură mai îngustă decât scula este refuzată cu un mesaj care o numește (la fel și un fund deschis selectat cu un colț interior ascuțit sub aproximativ 84 de grade). 3D Pocket aplică aceeași regulă fețelor suprafețelor selectate.

<a id="pre-drilled-entry"></a>

### Intrarea pregăurită

Cu **Entry positions (pre-drilled)** (poziții de intrare) activat, operațiile 2D Pocket, 2D Adaptive, 3D Pocket și Slot (canal) fac o pătrundere dreaptă în jos într-o gaură realizată de o operație Drill aflată înaintea lor în aceeași amplasare. Orice alt tip de operație refuză comutatorul cu un mesaj care îl numește. Gaura este folosită numai când este dovedită:

- gaura pregăurită depășește diametrul sculei cu cel puțin 0.1 mm pe fiecare parte;
- semifabricatul lăsat de programul de dinainte este liber sub discul sculei, până la nivelul în care se intră;
- conul vârfului de burghiu contează numai acolo unde este mai lat decât discul.

O gaură nedovedită nu este niciodată considerată spațiu gol. Unde nu este dovedită nicio gaură (nicio operație Drill înainte, un burghiu prea îngust, o gaură care se oprește deasupra nivelului, o sculă care nu taie pe centru, o poziție 3+2), rămâne metoda de intrare aleasă de dumneavoastră, iar o notă a traseului spune de ce.

- **2D Pocket:** se folosește gaura dovedită din care așchierea poate porni; fiecare nivel face o pătrundere în ea.
- **Slot** (canal): parcursul este împărțit în punctul cel mai apropiat de gaură: porțiunea finală se așchiază spre înainte, apoi porțiunea inițială se așchiază în sens invers, după o nouă intrare prin gaură. Un canal cu racordare la fund (un **Floor radius** mai mare decât 0) nu citește încă găurile și spune acest lucru într-un mesaj care îl numește.
- **2D Adaptive:** planul Spiral crește pornind de la gaură, având discul sculei drept alezaj, iar fiecare nivel face o pătrundere în ea fără elice și fără rampă. Pentru aceasta sunt necesare o gaură dovedită liberă până la ultimul nivel de așchiere, un centru aflat la cel puțin 0.05 mm în interiorul zonei centrului frezei, o sculă care taie pe centru și **Pass starts at** setat la Auto. Prelucrarea de rest, metoda trohoidală și elementele **Do not touch** nu citesc încă găurile și fiecare spune acest lucru într-o notă.
- **3D Pocket:** pe scara simplă de niveluri, fiecare nivel face o pătrundere într-o gaură care este deschisă până la planul nivelului, al cărei centru se află în interiorul zonei centrului frezei pentru acel nivel și din care cel puțin o coardă din interiorul acelei zone are capacitatea de a ajunge la trecerile planificate ale nivelului fără să traverseze vreuna dintre ele. **Pass starts at** setat la Inside sau Outside, precum și nivelurile deservite de un plan HSM își păstrează propria intrare.

**Un punct de intrare introdus de la tastatură (2D Pocket).** O gaură care nu a fost făcută de nicio operație Drill (găurire) poate fi declarată manual, prin MCP `edit_operation` cu `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` și `hole_exists`). Punctul este acceptat numai cu alegerea explicită `hole_exists: true`, care declară că gaura există cu adevărat, și numai la o operație 2D Pocket (buzunar) cu intrarea pregăurită activată. Fără această alegere, la alt tip de operație sau cu un număr care nu poate fi folosit, punctul este refuzat, iar mesajul îl numește. La generare, punctul este refuzat, cu indicarea valorilor, când diametrul este mai mic decât diametrul sculei plus 0.1 mm pe fiecare parte, când centrul său se află în afara regiunii așchiate de buzunar, când `bottom_z` este deasupra celei mai adânci așchieri, când buzunarul este poziționat 3+2 sau când coloana sa de pătrundere intră într-o zonă interzisă **Do not touch**. Un punct care trece de verificări se adaugă la găurile operațiilor Drill anterioare; traseul are o notă care numește punctul și spune că el se bazează pe alegerea dumneavoastră, deoarece nicio operație nu îl dovedește. Editarea punctului face ca traseul să nu mai fie actual.

## 2D Adaptive

<!-- catalog:examples:start -->
**Exemple**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Vedere de sus a unor treceri în bucle într-un buzunar, cu angajare radială mică a frezei.](../../../operation-paths.svg#Adaptive2D)

**Pentru:** degroșarea unui buzunar cu o sarcină laterală constantă pe sculă, astfel încât aceasta să poată lucra mai adânc și mai rapid decât permite un pas lateral fix. Alegeți-o în locul operației Pocket (buzunar) pentru materiale dure sau degroșare adâncă; este mecanismul operației Pocket, cu distanța dintre treceri stabilită de sarcină.

**Selecții:** ca la Pocket (buzunar). Pe un profil DXF se aplică selecțiile și refuzurile de la 2D Pocket.

| Filă | Setare | Implicit |
|---|---|---|
| Treceri | Optimal load (% din D) | aproximativ 14.6 |
| Treceri | Adaos de prelucrare de lăsat | 0 |
| Înălțimi | Adâncime de așchiere | 5 |
| Apropiere / Îndepărtare | Intrare | Helix (elice), raza 1 |

Adaptive și inelele Offset își distanțează trecerile prin **Optimal load** x diametrul sculei, nu printr-un pas lateral. Un apel MCP sau de script care specifică un `stepover` pentru 2D Adaptive sau pentru un 2D sau 3D Pocket (buzunar) pe inele Adaptive sau Offset este refuzat, iar mesajul îl numește: setați `optimal_load` (pas lateral / diametrul sculei, cel mult 0.5) și omiteți `stepover`. Un pas lateral memorat de un apel anterior nu este refuzat.

O intrare în elice este menținută suficient de lină pentru ca prima tură de după ea să rămână în limita de sarcină a planificatorului. Un pas mai abrupt este ținut la această limită, iar traseul sculei semnalează acest lucru ("adaptive: helix pitch held at ... mm"). Când limita cere mai multe spire decât se pot post-procesa pentru o elice, buzunarul este refuzat, iar mesajul îl numește; folosiți o intrare în rampă sau prin pătrundere ori un nivel mai adânc.

Trecerile de curățare trohoidale din 2D și 3D Adaptive sunt verificate față de limita de angajare a frezei. Dacă o trecere de curățare ia mai mult decât limita, trecerea coboară singură în trepte, iar traseul sculei afișează un avertisment consultativ cu nume.

Cu **Entry positions (pre-drilled)** (poziții de intrare pregăurite) activată, planul Spiral poate porni dintr-o gaură dovedită, dată cu burghiul de o operație Drill anterioară din aceeași amplasare; consultați [Intrarea pregăurită](#pre-drilled-entry).

**Method** permite alegerea între Spiral și Trochoidal (trohoidal). Trochoidal urmează culoarele mediane ale buzunarului, inclusiv ramurile paralele din jurul insulelor, apoi curăță colțurile. Cu **Method = Trochoidal** apar aceste opțiuni suplimentare:

| Filă | Setare | Implicit |
|---|---|---|
| Treceri | Angajare maximă a frezei | 90 degrees; pasul înainte se micșorează pentru a respecta această limită |
| Treceri | Lățimea buclei | Tot spațiul disponibil; opțional, limitați banda parcursă de centrele buclelor |
| Treceri | Revenire | Auto: o microridicare de 0.3 mm dacă înălțimea de lucru sigură permite, altfel Retract (retragere) |
| Treceri | Înălțimea microridicării | 0.3 mm când este selectat Microlift |
| Avansuri | Avans de revenire | Avansul de așchiere; opțional, specificați alt avans |

Angajarea maximă a frezei trebuie să fie peste 0 și cel mult 180 degrees. O lățime a buclei specificată trebuie să fie pozitivă; canalul disponibil îi limitează lățimea reală. O microridicare peste înălțimea de lucru sigură este refuzată. Alegeți Retract (retragere) când revenirea trebuie să urce mai sus. Aceste opțiuni nu se aplică la Spiral.

**Pass starts at** (fila Passes, treceri) stabilește unde începe fiecare nivel. Este aceeași opțiune ca la 2D Offset:

- **Auto** este planul de așchiere pe care 2D Adaptive l-a folosit întotdeauna.
- **Outside** începe de la muchia exterioară a zonei și lucrează spre interior. Unde zona se extinde dincolo de muchia semifabricatului, cu loc pentru o intrare în zona de așchiere în gol, planul adaptiv așchiază banda dinspre zona de așchiere în gol spre interior și se termină pe peretele piesei. Unde nu se întâmplă așa (de exemplu, la o limitare Outside care se oprește unde scula atinge semifabricatul, sau la un buzunar închis), inelele Offset așchiază zona de la muchia sa exterioară spre interior, iar notele operației spun acest lucru.
- **Inside** începe în mijlocul unui buzunar fără insule și se extinde spre peretele acestuia (planul adaptiv). O zonă cu insule sau cu o piesă în ea este așchiată cu inele Offset de la peretele insulei sau al piesei spre exterior, iar notele spun acest lucru.

Metoda Trochoidal (trohoidală) nu are o ordine a inelelor: refuză Inside și Outside.

**Do not touch** (fila Geometry, **Boundaries**): ca la 2D Offset, cu ambele metode. 2D Adaptive planifică o singură zonă pentru toate nivelurile, așa că zona sa interzisă acoperă fiecare nivel de la fund până la înălțimea de lucru sigură. Lângă un element protejat care este mai jos decât partea de sus a așchierii, lasă mai mult material din semifabricat decât 2D Offset, care ocolește zona interzisă nivel cu nivel.

**Refuzuri frecvente:** ca la Pocket (buzunar). Cu **Method = Trochoidal** (trohoidal), o valoare **Pass starts at** (începutul trecerii) diferită de Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Vedere de sus a unor treceri offset concentrice într-un buzunar.](../../../operation-paths.svg#Offset2D)

**Pentru:** degroșarea unui buzunar în inele concentrice, de la limitare spre interior, cu un pas lateral fix. Alegeți-o în locul operației Adaptive când doriți un model offset uniform în locul unei sarcini constante.

**Selecții:** ca la Pocket (buzunar). **Setări:** pas lateral 3, adâncime de așchiere 5, adaos de lăsat 0, intrare Helix (elice) cu raza 1.

Pe un profil DXF, 2D Offset acceptă aceleași selecții ca 2D Pocket (buzunar).

**Problemă cunoscută în 0.26.0:** **Inside** și **Outside** la 2D Offset pot produce așchieri liniare în rampă și ridicări în locul inelelor de nivel dorite. Verificați aceste trasee înainte de post-procesare; folosiți **Auto** dacă problema afectează lucrarea. Această notă de versiune se aplică până la lansarea unui build cu corecturile.

**Pass starts at** (fila Passes, treceri) stabilește unde începe fiecare nivel:

- **Auto** așchiază inelele unui buzunar închis din mijlocul zonei spre exterior. Aceasta este ordinea pe care 2D Offset a folosit-o întotdeauna. În jurul unei piese, **Auto** selectează Inside sau Outside (vedeți mai jos).
- **Outside** începe de la muchia exterioară a zonei și lucrează spre interior. Fiecare inel este cu un pas lateral mai spre interior decât inelul anterior. Peretele piesei vine ultimul. Cu o limitare Outside, muchia exterioară este muchia semifabricatului: fiecare nivel începe în afara semifabricatului și se termină pe peretele piesei. Folosiți-o pentru a evita canalele pe toată lățimea în semifabricat.
- **Inside** începe de la peretele piesei sau al insulei și lucrează spre exterior. Fiecare inel urmează pereții, iar muchia exterioară vine ultima.
- Unde inelele offset a doi lobi se unesc, inelele nu mai așchiază o trecere pe toată lățimea în locul de unire.
- Unele așchieri folosesc totuși toată lățimea sculei. Traseul sculei afișează atunci un avertisment **Pass start** (începutul trecerii) care numește cazul:
  - **Outside** la un buzunar închis: primul inel merge de-a lungul peretelui buzunarului.
  - **Inside** la o limitare Outside: primul inel merge de-a lungul peretelui piesei.
  - **Inside** în jurul unei insule: primul inel merge de-a lungul peretelui insulei.
  - Un loc mai îngust decât scula plus un pas lateral sau semifabricat la care muchia de pornire nu are capacitatea de a ajunge.
- Materialul din interiorul unei găuri (alezajul unui bosaj gol, semifabricatul din interiorul unei piese în formă de inel) pornește de la propria muchie. Cu **Inside** nu are o gaură de la care să pornească, așa că este așchiat din mijloc spre exterior, așa cum îl așchiază **Auto**, iar o notă spune acest lucru.
- Dacă inelele dinspre partea de pornire ar lăsa material neprelucrat, zona respectivă este așchiată în schimb în ordinea **Auto**, iar un avertisment **Pass start** (începutul trecerii) spune câtă suprafață ar fi lăsat inelele.

Unde zona înconjoară o piesă (o limitare Outside), Auto, Inside și Outside așchiază aceleași inele. Inelele sunt offseturi ale piesei, decupate la zona în care centrul sculei are capacitatea de a ajunge. Unde inelele din două părți ale piesei se unesc, inele de umplere cu un pas mai mic așchiază banda dintre ele. Alegerea schimbă numai partea de pornire și ordinea inelelor:

- **Inside** așchiază mai întâi peretele piesei și lucrează spre exterior.
- **Outside** așchiază aceleași inele în ordine inversă. Muchia exterioară este prima, iar peretele piesei este ultimul. Niciun inel nu se oprește pe peretele piesei.
- **Auto** selectează Outside când semifabricatul este cunoscut și muchia exterioară a zonei se află de jur împrejur în zona de așchiere în gol. În toate celelalte cazuri selectează Inside.

Fiecare așchiere pe toată lățimea sculei este indicată pe traseu. Citiți aceste note înainte de post-procesare.

**Start** și **Exit** (grupul Entry and exit) stabilesc unde intră și unde iese fiecare nivel. Faceți clic pe **Type X Y** și introduceți coordonatele X și Y ale modelului sau faceți clic pe **Pick start** ori **Pick exit** și apoi faceți clic în viewport.

- Primul inel al fiecărui nivel începe în punctul său cel mai apropiat de punctul de pornire. O pătrundere, o elice sau o rampă coboară acolo. O intrare Arc coboară în zona de așchiere în gol, în afara semifabricatului, iar arcul ei întâlnește inelul acolo. **Pass starts at** (începutul trecerii) selectează care inel este primul.
- Ultimul inel al fiecărui nivel continuă până în punctul său cel mai apropiat de punctul de ieșire, iar scula se ridică acolo.
- Un punct se poate afla la cel mult 1.5 diametre de sculă de inelul său. Un punct mai îndepărtat sau o intrare care nu încape acolo este refuzată cu un mesaj care numește elementul în cauză. Punctul nu este mutat.
- O operație 2D Offset înclinată (3+2) nu acceptă aceste puncte.

**Approach distance** (fila **Lead in / Lead out**, grupul **Approach**) se aplică atunci când **Pass starts at** este **Inside** sau **Outside**. Este distanța, în afara marginii semifabricatului, la care scula coboară la adâncimea de așchiere, în zona de așchiere în gol, înainte de a se deplasa spre interior la prima tăietură. Valoarea implicită este 2 mm, iar zero este permis. Rândul este ascuns pentru Auto. 2D Pocket și 2D Adaptive au același rând. O editare este un singur pas de anulare, iar fișierul de proiect păstrează valoarea. Agenții o setează ca `links.approach.approach_distance` cu `edit_operation` sau `add_operation`. O valoare negativă este refuzată cu un mesaj care numește problema: "the approach distance outside the stock must be zero or a positive length in mm" (distanța de apropiere în afara semifabricatului trebuie să fie zero sau o lungime pozitivă în mm).

**Legături între inele în plan și ridicări numite:** la trecerile Waterline și Offset rings în jurul unei piese (la 2D Offset, 2D Pocket și la revenirea pe inele din 2D Adaptive), cu **Pass starts at** setat la **Inside**, **Outside** sau **Auto**, inelele rămân la adâncime și se leagă în planul de așchiere. La **Inside** și **Outside**, unde marginea semifabricatului se află lângă un perete curb al piesei, CamCraft citește peretele piesei ca un singur perete (folosind o toleranță de limitare de 10 um care acoperă diferențele de aplatizare a arcelor pe ambele părți), în loc să separe porțiuni minuscule de perete; astfel se evită ridicarea și traversarea piesei spre porțiuni minuscule și pătrunderea în material acolo. CamCraft demonstrează fie o coardă dreaptă parcursă cu avans prin zona de așchiere în gol sau prin material deja așchiat, fie o deplasare de-a lungul marginii zonei, în limita **Max stay-down distance**, care nu așchiază pe toată lățimea sculei. Scula se ridică numai atunci când nu se poate demonstra nicio legătură în plan, conform **Lead in / Lead out > Linking > Between passes**: se ridică la înălțimea de lucru sigură când **Between passes** este **Clearance plane** sau la planul de retragere când **Between passes** este **Retract plane** sau **Keep down**. Ridicările sunt grupate după motiv și plan. Fiecare grup adaugă o notă care numește planul (`the tool lifted to the clearance height` sau `the tool lifted to the retract plane`), numărul de ridicări, poziția primei ridicări și motivul (ieșirea din zona liberă, lovirea unui dispozitiv de prindere Do not touch, traversarea unei tăieturi planificate, așchierea semifabricatului neprelucrat pe toată lățimea sculei, depășirea distanței maxime de menținere jos sau nicio zonă certificată). Buzunarele închise, rândurile Zigzag și spiralele Adaptive își păstrează legăturile anterioare.

**Intrare în arc în gol:** la trecerile pe inele în jurul unei piese cu **Pass starts at** setat la **Inside** sau **Outside** (sau **Auto**, după ce a fost rezolvat), alegerea **Entry > Type = Arc** dă o intrare **Arc** care face o pătrundere în zona de așchiere în gol, în afara casetei semifabricatului, la distanța de o rază a sculei plus **Approach distance**, coboară cu avans la adâncimea de așchiere și se deplasează în planul de așchiere pe primul inel printr-un arc G17 tangent. **Arc radius** are ca valoare implicită diametrul sculei (`Auto`), iar **Arc sweep** are ca valoare implicită 90 de grade (`Auto`, până la 90 de grade); dacă raza nominală nu încape, CamCraft încearcă cel mult patru înjumătățiri succesive și adaugă o notă când folosește o rază mai mică. Raza nominală și aceste patru raze mai mici dau cel mult cinci încercări. Când nicio intrare în gol nu încape la **Outside** cu **Arc**, generarea refuză cu un mesaj care numește cauza (`entry refused: no air room for an Outside entry...`), în loc să revină la o elice sau la o rampă; la o reintrare după o ridicare pe material, încearcă mai întâi un lead din gol, apoi o pătrundere pe fundul deja așchiat la acea adâncime, și refuză cu un mesaj care numește cauza dacă niciuna nu încape. Spațiul în gol este întreaga siluetă a semifabricatului văzută de-a lungul sculei, deci o flanșă subțire a unui semifabricat de tip model contează: 2D Offset și o operație 2D Adaptive care revine la inelele sale nu coboară niciodată prin ea. Acolo unde niciun lead din gol nu are capacitatea de a ajunge la piesă dincolo de flanșă, nivelul este refuzat cu un mesaj care numește cauza ("no air room for an Outside entry" (nu există spațiu în gol pentru o intrare Outside)). O flanșă pe o singură parte, mai lată decât corpul, este refuzată pentru **Outside**, iar o operație 2D Offset pe **Auto** lângă o astfel de flanșă refuză și ea, fără revenire la Inside. La **Inside** cu **Arc**, când nicio intrare în gol nu încape, CamCraft folosește un înlocuitor Helix sau Ramp numit (avertisment consultativ `entry_stand_in`) sau refuză cu un mesaj care numește cauza dacă niciunul nu încape.

**Avertisment de pătrundere înlocuitoare:** la 2D Pocket și la celelalte scări de niveluri plane, unde intrarea selectată (o elice, o rampă sau un arc) nu încape la un nivel, o pătrundere axială cu avansul de pătrundere o înlocuiește. Operația poartă atunci un singur avertisment consultativ (`stand_in_dive` prin MCP) care numără nivelurile și numește prima mișcare; notele traseului numesc locul în care are loc fiecare pătrundere. Înainte, doar notele spuneau acest lucru. Post-procesorul nu este blocat, deoarece tăietura este totuși verificată. Folosiți o rază mai mică a elicei, un unghi de rampă mai mic sau o rază de arc mai mică ori o zonă mai lată, astfel încât intrarea selectată să încapă, și o sculă care poate așchia prin pătrundere dacă păstrați înlocuitorul.

**Comutare automată la Arc în 2D Offset:** schimbarea **Pass starts at** de la **Auto** la **Inside** sau **Outside**, cât timp **Entry > Type** este încă valoarea implicită **Helix**, comută automat **Entry** la **Arc** când alegeți **Apply** sau **Generate** (un singur pas Undo restabilește atât **Auto**, cât și **Helix**). Aceeași comutare se aplică la `add_operation` și `edit_operation` din MCP când `"entry"` este omis. CamCraft păstrează intrarea aleasă de dumneavoastră când `"entry"` este setat explicit în același apel MCP, când se aplică o rețetă de așchiere, când **Plunge** sau **Ramp** era deja ales, când reveniți la **Auto** sau când selectați din nou **Helix** după trecerea la **Inside** sau **Outside**.

**Intrare Helix, Ramp sau Plunge explicită:** toate cele patru tipuri de intrare (**Plunge**, **Ramp**, **Helix** și **Arc**) rămân selectabile în **Lead in / Lead out > Entry > Type**. Când **Pass starts at** este **Inside** sau **Outside** și păstrați **Helix**, **Ramp** sau **Plunge**, CamCraft execută intrarea selectată așa cum a fost aleasă (nu există o revenire automată la rampă pentru capete închise), afișează recomandarea Arc direct sub **Type** pe pagina **Lead in / Lead out** din **2D Offset** și emite la generare un singur avertisment consultativ neblocant (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Post-procesorul nu este blocat pentru acest avertisment consultativ odată ce tăietura este verificată.

**Do not touch** (fila Geometry, **Boundaries**): selectați fețe ale suprafeței sau chain-uri de muchii pe care să le protejați de orice tăietură, pătrundere, rampă, elice, legătură keep-down și legătură cu deplasare rapidă, pe întregul ansamblu al sculei (canale elicoidale, coadă și portsculă). **Clearance** stabilește o distanțare 3D suplimentară, pe lângă **Stock to leave**. Fețele suprafeței și muchiile protejate rămân evidențiate în viewport cât timp operația este selectată.

**Modificare incompatibilă a fișierului:** operațiile protejate necesită formatul de proiect versiunea 73. O versiune mai veche a programului, care acceptă numai versiunea 72 sau una anterioară, refuză fișierul mai nou. Nu îl poate deschide ignorând protecția. Proiectele mai vechi se încarcă fără selecții protejate. Păstrați o copie mai veche dacă trebuie să reveniți la o versiune mai veche a programului.

**Refuzuri frecvente:** ca la Pocket; selectarea unui element care se află deja în selecția de prelucrare a operației sau în limitarea Include; sau lipsa unui spațiu de așchiere sigur în jurul unui element protejat.

## Slot (canal)

<!-- catalog:examples:start -->
**Exemple**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Vedere de sus a trecerilor drepte dintre capetele canalului.](../../../operation-paths.svg#Slot)

**Pentru:** un canal drept de o lățime dată, între două puncte. Canalul este introdus prin tastare sau preluat din geometria adecvată a unui canal selectat; **Detect pockets / slots** poate crea unul de-a lungul liniei de centru a unui canal recunoscut.

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometrie | Lățimea canalului | 4 |
| Geometrie | Extindere dincolo de A / Extindere dincolo de B | 0 / 0 |
| Geometrie | Raza fundului | 0 (fund plat) |
| Treceri | Pas lateral / Adaos de semifabricat de lăsat | 3 / 0 |
| Treceri | Trecerea începe la | Auto (fix) |
| Înălțimi | Adâncime de așchiere | 5 |
| Apropiere / Îndepărtare | Intrare | Pătrundere, raza elicei 1 |

Operația Slot (canal) așchiază o singură trecere continuă la fiecare adâncime. Ea urmează linia de centru atunci când lățimea de așchiere este egală cu diametrul sculei. O tăietură mai lată unește rândurile și se termină cu o parcurgere de-a lungul pereților.

**Linie de centru curbă dintr-un profil DXF.** Selectați un singur chain deschis de linii și arce tangente. Capetele canalului sunt preluate din capetele chain-ului, iar lățimea introdusă se păstrează. Operațiile Slot (canal) și Trochoidal slot (canal trohoidal) urmează chain-ul, iar zona de prelucrare este canalul pe care lățimea îl generează prin baleiere de-a lungul lui. Următoarele sunt refuzate cu un mesaj care numește problema: un colț ascuțit în chain ("the picked centerline has a sharp corner" (linia de centru selectată are un colț ascuțit)), un arc mai strâns decât jumătate din lățimea canalului ("the picked centerline bends at a radius of ..." (linia de centru selectată se curbează cu o rază de ...)) și un canal mai îngust decât scula. Pe o linie de centru curbă, extinderile de capăt, fundul rotunjit, selecțiile de început sau de ieșire, o intrare pregăurită și virajele în arc la capetele rândurilor nu sunt încă disponibile. La o îndoire, Trochoidal slot poate refuza bucle care umplu întregul canal ("the centre line turns too tightly for loops this wide" (linia de centru virează prea strâns pentru bucle atât de late)): setați o lățime a buclei puțin sub cea a canalului.

În **Passes**, activați **Arc turns at row ends** pentru racordarea colțurilor în care se unesc rândurile canalului. **Arc radius = tool radius** este setarea automată. Debifați-o pentru a introduce o valoare **Arc radius**. Un canal cu un singur rând nu are niciun viraj care să necesite racordare. La canalele mai late, citiți notele traseului pentru materialul rămas în urma racordării.

La operațiile Face (suprafață frontală), 2D Contour (contur) și Slot (canal), virajele în arc sunt dezactivate implicit. O rază explicită trebuie să fie de cel puțin 0.01 mm și cel mult egală cu raza sculei.

Câmpurile A și B se află într-o secțiune proprie, **Manual**, în fila Geometry; lățimea canalului și rândurile de extindere rămân în afara ei. Cât timp fila Geometry este deschisă pentru operație, fără nimic selectat și cu Properties vizibil, fereastra de vizualizare marchează A și B cu cruci și trasează linia dintre ele. Marcajele urmăresc fiecare modificare înainte să alegeți Apply. Ele sunt doar pentru afișare; modificarea confirmată este cea a parametrului, care poate fi anulată.

**Verificarea lățimii și a adaosului de prelucrare la editare:** modificarea **Slot width**, **Stock to leave** sau **Floor radius** verifică dacă scula încape atunci când confirmați modificarea (în aplicație la **Apply** și prin MCP `edit_operation`) și lasă documentul neschimbat dacă scula nu poate încăpea. Spațiul disponibil este `width - 2 * stock_to_leave`; o tăietură pe linia centrală pe toată lățimea, în care diametrul sculei este egal cu acest spațiu, este permisă, iar orice sculă mai lată este refuzată cu un mesaj care o numește (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less` sau `no tool fits - make the stock to leave smaller` când `width - 2 * stock_to_leave <= 0`). Editarea unor câmpuri fără legătură, cum ar fi avansurile sau înălțimile, la un canal îngust existent reușește în continuare, astfel încât operațiile mai vechi rămân editabile.

**Refuzuri frecvente:** "slot is narrower than the tool" (canalul este mai îngust decât scula); "slot width must be positive" (lățimea canalului trebuie să fie pozitivă); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (scula este prea lată pentru canal: alegeți o sculă mai mică sau egală cu limita indicată).

**Floor radius** creează un canal cu fundul rotunjit (un canal cu rază), prelucrat cu o freză-deget cu cap sferic. Zero înseamnă fund plat. Bottom Z este punctul cel mai de jos al fundului rotunjit: vârful sferei ajunge la el pe linia centrală, iar centrul sferei este cu o rază a sferei deasupra lui. O rază a fundului egală cu raza sferei dă o singură trecere pe linia centrală la fiecare adâncime. O rază a fundului mai mare dă rânduri aflate la o distanță de cel mult **Stepover** unul de altul. Un rând este întotdeauna pe linia centrală, iar rândurile din cele două părți îl oglindesc. Fiecare rând este prelucrat la adâncimea la care sfera atinge fundul, iar între rânduri scula se ridică la înălțimea de lucru sigură. Un pas lateral mai mic lasă creste mai joase pe fund. **Stock to leave** rămâne pe pereți și pe fundul rotunjit, măsurat perpendicular pe fund.

La cele două capete, fiecare rând merge la adâncimea sa completă până la peretele de capăt rotunjit. Prin urmare, secțiunea transversală rotunjită continuă până la peretele de capăt: capătul fundului nu este o formă de revoluție (sferică). Folosiți o operație 3D dacă piesa necesită un capăt sferic.

Se refuză, cu un mesaj care numește cazul: o freză-deget cu cap sferic pe un fund plat (colțurile fundului rămân neprelucrate), o freză-deget cu capăt plat sau toroidală pe un fund rotunjit, o rază a fundului mai mică decât raza sferei, o rază a fundului mai mică decât jumătate din lățimea canalului și un canal prea puțin adânc pentru fundul său rotunjit.

Cu **Entry positions (pre-drilled)** activat, o operație de canal (Slot) face pătrunderea printr-o gaură pe care o operație de găurire (Drill), aflată înaintea ei în aceeași amplasare, o dovedește deschisă; altfel, metoda de intrare pe care ați cerut-o rămâne valabilă, iar o notă explică motivul. Consultați [Intrarea pregăurită](#pre-drilled-entry).

**Extend past A** și **Extend past B** prelungesc trecerea dincolo de fiecare capăt, pe lungimea canalului. Valorile trebuie să fie finite și nenegative. Extinderile trec în continuare prin verificările piesei. O extindere în materialul care trebuie păstrat blochează post-procesarea.

## Canal trohoidal

<!-- catalog:examples:start -->
**Exemple**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Vedere de sus a buclelor suprapuse care avansează de-a lungul unui canal.](../../../operation-paths.svg#TrochoidalSlot)

**Pentru:** un canal mai lat decât scula, degroșat prin mici treceri în bucle care mențin redusă angajarea sculei. Alegeți-l în locul operației Slot în material dur sau când o tăietură de canal pe toată lățimea ar suprasolicita scula.

**Geometrie:** se introduce de la tastatură, ca la Slot.

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | A / B | (-20, 0) / (20, 0) |
| Geometrie | Lățimea canalului | 16 |
| Geometrie | Lățimea buclei | Tot spațiul (lățimea minus scula) |
| Înălțimi | Adâncime de așchiere | 5 |
| Treceri | Pas înainte | 1 |
| Treceri | Angajare maximă a frezei | 90 deg |
| Treceri | Revenire | Microlift, înălțime 0.3 (sau retragere, Retract) |
| Treceri | Raza de netezire | 1 |
| Treceri | Trecerea începe la | Auto (fix) |
| Avansuri | Avans de revenire | 2 x avansul de așchiere |

La fiecare adâncime, scula deschide un alezaj de intrare și taie bucle suprapuse de-a lungul canalului. O revenire Microlift reparcurge arcul tocmai tăiat la un Z puțin mai sus. Tăietura avansează în această ordine, astfel încât fiecare buclă pornește din materialul degajat de tăietura precedentă.

**Cel mai mare pas înainte.** Între două bucle rămâne pe perete o mică asperitate, iar distanța de la alezajul de intrare la prima buclă este și mai mare: într-un canal lat, este mai mare decât o rază a sculei. Operația refuză un pas înainte la care înălțimea asperităților depășește 6.7 % din diametrul sculei (0.67 mm pentru o sculă de 10 mm) și numește cel mai lung pas care se încadrează. Un pas de o rază de sculă se potrivește unui canal îngust; un canal lat necesită un pas mai scurt, iar într-un canal foarte lat nu se potrivește niciun pas înainte - refuzul numește o sculă mai mare sau un Pocket ori un Adaptive. Limita implicită de angajare de 90 de grade scurtează un pas mai lung. O notă numește asperitatea atunci când merită un contur de finisare.

**Refuzuri frecvente:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (canalul este prea îngust pentru bucle cu scula: prelucrați-l ca un canal Slot simplu); "a loop width of ... leaves the channel" (lățimea buclei iese din canal); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (pasul înainte lasă fâșii la care scula nu are capacitatea de a ajunge: legea asperității este respectată numai până la un anumit pas pentru această sculă și acest canal; într-un canal foarte lat niciun pas înainte nu o respectă - așchierea se face cu o sculă mai mare, un Pocket sau un Adaptive); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (revenirea Microlift s-ar face cu avans deasupra planului la înălțimea de lucru sigură: folosiți revenirea cu retragere, Retract, pentru un salt mai înalt).

<a id="slot-undercut"></a>

## Degajare de canal

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Secțiune cu freza care coboară în afara peretelui, avansează lateral pe sub partea superioară și iese înapoi.](../../../operation-paths.svg#SlotUndercut)

**Pentru:** porțiunea unui canal care este mai lată jos decât la gură: un canal T, un canal de pană (keyseat), o coadă de rândunică, un canal de degajare rotund. Capul frezei este mai lat decât gâtul ei, deci nu poate coborî în canal de sus. Freza coboară în afara peretelui, intră lateral în canal cu avans la adâncime, execută acolo toate trecerile, iese cu avans pe același drum și abia apoi se ridică.

**Sculă:** o freză pentru canale T, pentru canale de pană (keyseat), coadă de rândunică sau lollipop. În biblioteca de scule, diametrul este cel al capului, lungimea canelurilor este înălțimea capului, iar diametrul și lungimea cozii sunt cele ale gâtului. Unghiul de vârf al unei freze coadă de rândunică este unghiul dintre suprafața frontală de jos și flancul ei (60 pentru o coadă de rândunică de 60 de grade). La o freză lollipop, lungimea canelurilor se termină acolo unde gâtul se desprinde de sferă.

**Geometrie:** se introduce de la tastatură. A și B sunt capetele liniei centrale a canalului. Bulge 0 înseamnă un canal drept; orice altă valoare face din linia centrală un arc de la A la B (tangenta unui sfert din unghiul arcului, pozitivă în sens antiorar).

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | A / B | (-20, 0) / (20, 0) |
| Geometrie | Bombare (Bulge) | 0 (drept) |
| Geometrie | Lățimea degajării | 20 |
| Geometrie | Distanța de intrare | 15 |
| Geometrie | Lățimea canalului pentru gât | 0 (nimic deasupra gâtului) |
| Înălțimi | Bottom Z | fundul degajării (vârful frezei) |
| Treceri | Pas lateral | 3 |

Lățimea degajării se măsoară în punctul cel mai lat al frezei: marginea unei freze pentru canale T sau de pană (keyseat), colțul de vârf al unei freze coadă de rândunică, ecuatorul unei freze lollipop. Prima trecere merge pe linia centrală. Fiecare pereche de treceri care urmează lărgește degajarea cu pasul lateral.

**Cel mai mare pas radial.** Slot Undercut refuză un pas radial care lasă o fâșie între două treceri. O freză pentru canale T sau pentru canale de pană curăță porțiunea plată de la fundul său: diametrul capului minus două raze la colț, deci o freză de 10 mm cu raza la colț de 1 mm acceptă cel mult 8 mm. O freză coadă de rândunică curăță capătul îngust al capului său: o freză coadă de rândunică de 20 mm, la 60 de grade, cu un cap înalt de 5 mm acceptă cel mult 14.226 mm. O freză lollipop acceptă cel mult diametrul bilei sale; bila lasă creste pe fund, iar o notă le numește când sunt înalte. Un canal prea îngust pentru o fâșie acceptă orice pas radial.

Distanța de intrare este distanța de la A, înapoi pe linia canalului, până la punctul în care freza coboară și urcă. Puneți acest punct în afara semifabricatului sau într-un buzunar pe care l-a prelucrat o operație anterioară.

Prelucrați mai întâi canalul pentru gât, cu o operație Slot, și introduceți lățimea lui ca lățime a canalului pentru gât. O coadă de rândunică sau un canal de pană (keyseat) deschis în partea de sus nu necesită canal pentru gât.

**Verificări care blochează post-procesarea:** o deplasare pe Z în timp ce există material în capul frezei sau deasupra lui ("moves the undercut cutter in Z with material in or over its head"); gâtul sau portscula în materialul de deasupra capului ("shank/ holder ... collides with the uncut stock", adică coada sau portscula intră în coliziune cu semifabricatul neprelucrat), ceea ce se întâmplă când canalul pentru gât lipsește sau este prea îngust; capul sau gâtul în interiorul piesei.

**Refuzuri frecvente:** "entry slot ... mm is too narrow for the ... mm cutter neck" (canalul de intrare este prea îngust pentru gâtul frezei); "undercut width ... mm is narrower than the ... mm cutter head" (lățimea degajării este mai mică decât capul frezei); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (pasul radial lasă fâșii la care scula nu are capacitatea de a ajunge); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Slot Undercut lucrează cu o freză pentru canale T, de pană, coadă de rândunică sau lollipop).

**Simulare:** vederea semifabricatului îndepărtează forma reală a capului și a gâtului, astfel încât degajarea se vede sub partea ei superioară. Verificarea programului, care rulează înainte de post-procesare, citește semifabricatul privindu-l de deasupra și lasă semifabricatul unei degajări așa cum era; în schimb, degajarea este evaluată de verificările de mai sus.

## Trace

<!-- catalog:examples:start -->
**Exemple**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Vedere de sus a unui traseu pe linia centrală care urmărește un chain selectat.](../../../operation-paths.svg#Trace)

**Pentru:** deplasarea centrului sculei exact de-a lungul muchiilor selectate, la o adâncime: canale, linii trasate, tăiere de-a lungul unui chain. Nu se aplică niciun offset de sculă, deci se poate folosi orice freză sau o sculă cu conicitate.

**Selecții:** chain-uri de muchii, deschise sau închise. **Setări:** Top Z, Bottom Z și adâncimea de așchiere (Stepdown) 5 în Heights, avansurile în Feeds. Nu are fila Passes. **Refuz frecvent:** "empty trace region" (regiune de trasare goală) când nu este selectat nimic utilizabil.

Pentru a marca semifabricatul fără o piesă 3D, așezați o schiță pe semifabricat și selectați profilul, chain-uri individuale sau un strat. Trace și Engrave urmăresc chain-uri deschise și închise și păstrează arcele de cerc. Scula se ridică între liniile separate. Verificarea controlează marcajul față de semifabricat și poate bloca post-procesarea dacă tăietura nu este sigură.

**Do not touch** din **Geometry > Boundary > Boundaries** protejează fețe ale suprafeței modelului sau chain-uri de muchii. Alegeți **Pick protected**, terminați selectarea și apăsați **Apply**. Trace împarte parcursurile de așchiere în jurul elementelor protejate și verifică intrările, ridicările și legăturile cu deplasare rapidă față de întregul ansamblu al sculei. **Clearance** adaugă o distanță suplimentară; o tăietură complet blocată este refuzată cu un mesaj care o numește. Mesajul de refuz numește fiecare element protejat pe care îl întâlnește scula, nu numai primul, astfel încât le puteți corecta pe toate într-o singură trecere. Nu puneți același element atât în selecția de prelucrare, cât și în cea de protecție.

Trace are un **Start point** și un **Exit point**, introduse în coordonatele X și Y ale modelului (aceleași rânduri ca la Contur 2D) sau setate prin MCP `edit_operation`. Bucla cea mai apropiată de punctul de pornire este parcursă prima, din locul în care punctul o întâlnește; bucla cea mai apropiată de punctul de ieșire este parcursă ultima și se oprește acolo unde punctul de ieșire o întâlnește. O selecție de puncte mută doar punctele de pornire ale buclelor închise și ordinea buclelor, astfel încât așchierea este aceeași ca fără selecții. O selecție este refuzată, iar mesajul o numește, când este în afara capacității de a ajunge (la mai mult de 1.5 diametre de sculă de o buclă), când se află la aceeași distanță de două locuri, când o singură buclă închisă nu poate cuprinde atât pornirea, cât și ieșirea, precum și la un Trace înclinat sau la unul ales dintr-o schiță.

## Engrave

<!-- catalog:examples:start -->
**Exemple**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Vedere de sus a unui traseu de gravare care urmează linia centrală de marcare.](../../../operation-paths.svg#Engrave)

**Pentru:** aceeași deplasare pe linia centrală ca la Trace, denumită pentru gravarea textelor și a marcajelor cu o freză în V. Alegeți Engrave când lucrarea este un marcaj și Trace când este un canal funcțional; traseul este același.

**Selecții și setări:** ca la Trace.

**Do not touch** din **Geometry > Boundary > Boundaries** se aplică și la Engrave. Alegeți fețele suprafețelor modelului sau chain-urile de muchii protejate și setați **Clearance** ca la Trace. Traseul lasă întreruperi în jurul lor și ține la distanță canalele elicoidale, coada și portscula, inclusiv la intrări, la ridicări și la legăturile prin deplasare rapidă. O așchiere pentru care nu există spațiu sigur este refuzată. Alegeți **Apply** pentru a confirma selecțiile.

Engrave are **Start point** și **Exit point** de la Trace, cu aceeași capacitate de a ajunge, de 1.5 diametre de sculă, și aceleași refuzuri: bucla cea mai apropiată de punctul de pornire este așchiată prima, din locul în care punctul o întâlnește, iar bucla cea mai apropiată de punctul de ieșire este așchiată ultima. O selecție de puncte împreună cu elemente **Do not touch**, la un Engrave pe linii de schiță sau la un Engrave înclinat (3+2) este refuzată, iar mesajul o numește; ea nu este ignorată. Fără o selecție de puncte, traseul rămâne neschimbat.

<a id="typed-text"></a>

### Text introdus

Pentru a grava un număr de piesă sau o etichetă, introduceți textul în pagina Engrave. În lista **Source**, alegeți **New text…**. Sub rândul Source se deschide un formular: textul, înălțimea majusculelor, spațierea literelor, X și Y pe semifabricat și unghiul. **Pick on stock** completează X și Y dintr-un punct de pe partea de sus a semifabricatului. **Engrave this text** plasează textul ca profil pe partea de sus a semifabricatului și îl face Source pentru această operație, într-un singur pas de anulare.

Formularul refuză aceleași date de intrare ca pagina Stock și numește fiecare problemă: un text gol, un caracter fără glifă (inclusiv literele mici), o înălțime sau o spațiere în afara limitelor ori lipsa semifabricatului. Un text refuzat rămâne în formular, ca să îl puteți corecta.

Când Source este un text introdus, **Update text** modifică acel profil într-un singur pas de anulare. Un loc nou înseamnă o mutare a profilului; un text, o înălțime sau o spațiere nouă creează din nou profilul, sub același nume. Profilul este un profil normal de semifabricat: apare în **Stock → Profiles** și îl poate folosi și altă operație. O actualizare îl modifică pentru fiecare operație care îl folosește, iar acestea trebuie generate din nou. **Close text** închide formularul; **Edit text** îl deschide din nou. Formularul cunoaște valorile unui text creat în această sesiune; după redeschiderea unui proiect, alegeți **New text…** pentru a crea unul nou.

## V-Carve

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Vedere de sus a vârfului frezei în V care urmează linia centrală a unui contur selectat.](../../../operation-paths.svg#VCarve)

**Pentru:** gravarea în relief adâncit a literelor, a logourilor și a altor forme închise cu conul unei freze în V. Vârful urmează linia centrală a fiecărui contur selectat și coboară cu atât mai adânc cu cât forma este mai lată în acel loc, astfel încât conul atinge simultan cei doi pereți. Alegeți această operație în locul Engrave când forma are lățime, nu este doar o linie.

Linia centrală este **axa mediană**: centrele cercurilor care încap în interiorul conturului și îi ating pereții. Raza lor locală și unghiul inclus al frezei în V stabilesc adâncimea vârfului sub Top Z. De exemplu, o freză în V de 90 de grade într-o linie dreaptă cu lățimea de 2 mm necesită o adâncime de aproximativ 1 mm (traseul păstrează un mic adaos de prelucrare pe perete); o linie mai îngustă urcă spre suprafață. **Bottom Z** din **Heights** limitează această adâncime. Dacă Bottom Z este doar cu 0.5 mm sub Top Z, această linie păstrează un fund necurățat, cu excepția cazului în care **Flat clearing** din **Passes** este activată. Alegeți contururi închise și o freză în V; refuzurile de mai jos privind scula și înălțimea lipsă numesc ce trebuie corectat.

**Sculă:** o freză de teșit (freză în V). Unghiul vârfului ei stabilește conul, iar canalul ei elicoidal trebuie să acopere cea mai adâncă așchiere.

**Selecții:** contururi închise. Freza în V așchiază în interiorul lor.

Cu un model întreg ca sursă, V-bit așchiază în interiorul conturului pe care modelul îl are la Top Z. Folosiți pentru aceasta un model numai cu literele, cu fiecare gaură a unei litere (ca la un O) deschisă până la baza modelului. O piesă care are literele gravate în ea sau care are o față plană mai joasă lângă contur este refuzată: gravarea V-Carve ar tăia fața superioară deja finisată. Selectați în schimb muchiile gravurii.

Cu semifabricatul ca sursă, V-bit așchiază în interiorul conturului semifabricatului. Un semifabricat care conține o astfel de piesă este de asemenea refuzat, când gravarea coboară destul de adânc încât să aibă capacitatea de a ajunge la piesă. Același lucru este valabil pentru o piesă cu o față a suprafeței înclinată sau rotundă deasupra Bottom. Mesajul numește piesa. Pentru a grava numai semifabricatul de deasupra piesei, setați Bottom deasupra piesei.

O selectare pe semifabricat, de exemplu fața lui superioară, respectă aceeași regulă când zona selectată acoperă fața superioară a unei astfel de piese, inclusiv a unei piese selectate de lângă semifabricat. Muchiile gravurii și fundalul din jurul literelor în relief sunt gravate. Setați Bottom la fundul gravurii sau la fundal: un Bottom mai adânc este refuzat. V-bit trebuie să urmeze și pereții gravurii. Când un perete este mai puțin abrupt decât flancul V-bit sau când în adâncitura selectată se află o față a suprafeței abruptă, operația V-Carve este refuzată, iar mesajul dă adâncimea tăieturii. Un V-bit cu un unghi mai mare poate urma un perete mai puțin abrupt. Unde doi pereți se întâlnesc într-un colț al piesei îndreptat spre gravură, ei trebuie să fie mai abrupți decât flancul. Setați Top la înălțimea piesei de lângă conturul selectat: când piesa este acolo mai înaltă decât Top, flancul V-bit o taie, iar operația V-Carve este refuzată.

Caroiajul modelului sau al unei piese din semifabricat trebuie să arate care parte a sa este exteriorul. Un corp cu fațete orientate în ambele sensuri sau cu un înveliș deschis este refuzat, deoarece o gravură din el poate fi omisă. Un gol în caroiaj mai lat de 0.005 mm produce un înveliș deschis. Este refuzat și un model cu un spațiu gol închis deasupra Bottom. Reparați caroiajul sau exportați din nou modelul ori selectați muchiile gravurii. Același lucru este valabil pentru o selectare pe semifabricat care acoperă fața superioară a unei astfel de piese.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Top Z | partea de sus a modelului (adâncimea de început) |
| Înălțimi | Bottom Z | 2 sub Top Z (adâncimea maximă a vârfului) |
| Înălțimi | Adâncime de așchiere | 5 |
| Treceri | Degajare plană | dezactivat |
| Treceri | Pas lateral pe fund | 0.25 (afișat numai cu degajarea plană activată) |

Acolo unde forma este mai lată decât conul la adâncimea maximă, vârful se oprește la Bottom Z. Degajarea plană așchiază apoi acel fund plat, cu pasul lateral pe fund; când este dezactivată, zonele late păstrează materialul la care conul nu are capacitatea de a ajunge.

**Cel mai mare pas radial pe fund.** Flat clearing refuză un pas radial pe fund care poate lăsa o nervură cât întreaga adâncime. Limita este jumătate din lățimea pe care conul o așchiază la adâncimea maximă: un V-bit de 90 de grade la 2 mm adâncime acceptă cel mult 1.990 mm. Vârful ascuțit lasă creste mici la fiecare pas radial; o notă le numește când sunt înalte.

**Refuzuri frecvente:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve așchiază cu conul unui V-bit - necesită o freză de teșit); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (canalul elicoidal al conului este mai scurt decât adâncimea maximă a acestui V-Carve); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (pasul radial pe fund lasă fâșii la care scula nu are capacitatea de a ajunge); "V-Carve needs Top of Part Z: set the height" (V-Carve necesită Top of Part Z: setați înălțimea); "this model has a flat floor ... mm under Top beside that outline" (modelul are un fund plat sub Top lângă acel contur); "this model closes a hole of that outline under Top" (modelul închide sub Top o gaură a acelui contur); "the model has a body with facets that are wound both ways" (modelul are un corp cu fațete orientate în ambele sensuri), "with an open shell" (cu un înveliș deschis), "with an edge that more than two facets share" (cu o muchie comună mai multor de două fațete), "with no volume" (fără volum) sau "that is wound inside-out" (orientat invers) (de asemenea un spațiu gol închis deasupra Bottom of Part Z: setați Bottom deasupra lui); "the picked recess has a steep finished face that the V-bit cannot follow" (adâncitura selectată are o față finisată abruptă pe care V-bit nu o poate urma); "this part stands over Top of Part Z beside the picked area" (această piesă depășește Top of Part Z lângă zona selectată).

<a id="2d-chamfer"></a>

## Teșitură 2D

<!-- catalog:examples:start -->
**Exemple**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Secțiune cu conul sculei de teșit așezat de-a lungul feței suprafeței teșiturii.](../../../operation-paths.svg#Chamfer2D)

**Pentru:** teșirea unei muchii de sus cu o freză de teșit, într-o singură trecere: conul sculei se așază pe fața suprafeței teșiturii. Alegeți această operație în locul operației Debavurare pentru o teșitură cu lățime specificată pe muchii 2D.

**Selecții:** muchiile sau fețele suprafețelor a căror muchie de sus primește teșitura. Este necesară o sculă conică (de teșit) al cărei con corespunde unghiului.

O operație Teșitură 2D verticală pe bucle închise, cu offsetul vârfului egal cu zero, are un **Start point** și un **Exit point**, în pagina operației și prin MCP. Fiecare buclă este în continuare așchiată pe un circuit complet, în propria direcție, cu intrarea și ieșirea la îmbinarea selectată. Când cele două selecții ajung pe bucle diferite, bucla de pornire este așchiată prima, iar bucla de ieșire ultima. Două locuri de îmbinare separate pe aceeași buclă, parcursurile deschise sau mixte, datele de intrare din schiță, o sculă înclinată și un offset al vârfului sunt refuzate, iar mesajul numește cazul respectiv.

Într-o amplasare verticală cu semifabricat, un profil DXF plasat sau chain-uri închise de schiță selectate pot conduce operația fără un model al piesei. **Auto** interpretează imbricarea din fiecare profil: buclele exterioare sunt muchii de bosaj, iar găurile sunt muchii de alezaj. **Inside** și **Outside** folosesc latura specificată a materialului. Fiecare chain selectat trebuie să fie închis și să păstreze o regiune nevidă pe grila de 0.000001 mm. Un chain deschis sau redus de grilă face ca întreaga selecție să fie refuzată, cu un mesaj care îl numește, în loc ca acesta să dispară în mod silențios pe lângă alt chain.

O schiță nu dă permisiunea de a așchia o piesă care trebuie păstrată. Se aplică verificările existente pentru con, capacitatea de a ajunge, offsetul vârfului, distanța de siguranță și post-procesor. Chain-urile circulare de schiță folosesc aproximarea cu arce în XY în limitele toleranței și pot fi post-procesate ca G2/G3; laturile drepte rămân liniare. Înainte de generarea oricărui traseu, fiecare pereche selectată este verificată la toate offseturile vârfului și pentru toate laturile materialului. Chain-urile coincidente, frontierele eșantionate aflate în conflict și chain-urile conținute unul în altul care au o muchie comună sunt refuzate, iar mesajul le numește pe ambele. Alegerea altei laturi nu ocolește verificarea.

Verificarea folosește contururile eșantionate și rotunjite la grilă, nu relațiile exacte dintre curbele originale. O frontieră conexă care într-un loc se află strict în afara altei regiuni, iar în alt loc pătrunde în interiorul ei mai mult decât marja perechii este refuzată, chiar dacă curățarea booleană îi pierde zona subțire decupată. Se aplică și verificările existente ale adâncimii de intersecție și ale pătrunderii spre interior. Un calcul verificat pe grilă care este nevalid sau produce depășire duce la un refuz, cu un mesaj care numește elementul.

Marja perechii adună erorile de coardă reale ale ambelor chain-uri, rezervele pentru calculele de plasare și 0.000016 mm pentru efectele grilei. Eroarea de coardă cerută este de la 0.0001 la 0.0005 mm, dar limita de 1,024 (o mie douăzeci și patru) de pași poate face ca eroarea reală a unui arc mare să fie mai mare. La toleranța 0.01, cercurile R4 egale au o marjă de aproximativ 0.001012884 mm; cercurile R200 egale, de aproximativ 0.001898476 mm. Unele intersecții mai mici decât marja rămân acceptate; nu sunt găsite toate suprapunerile.

Atingerea și imbricarea strictă nu sunt acceptate în toate cazurile. În special:

- Cercurile R4 care se suprapun cu 0.0001 mm pot avea eșantioane separate și pot trece prin post-procesor.
- O formă desenată în interiorul alteia, care o atinge sau are față de ea un interstițiu foarte mic, poate fi refuzată când eșantionarea în segmente drepte a oricărui tip de curbă acceptat face contururile să se intersecteze înainte de rotunjirea la grilă. La toleranța de 0.01 mm, R4 în `(0,0)` și R2 în `(1.19994,1.59992)` au în desen un interstițiu de 0.0001 mm, dar contururile lor eșantionate se intersectează și sunt refuzate. Nu se promite un interstițiu maxim și nu se garantează că orice interstițiu mai mare funcționează; curbele mari aflate la limita de 1,024 (o mie douăzeci și patru) de pași pot avea erori de eșantionare mai mari.
- Atingerile reale foarte mici între muchii drepte pot ajunge prin rotunjire la frontiere de grilă coincidente și pot fi refuzate.
- O formă cu laturi drepte, **așa cum este desenată**, poate atinge o alta din interior sau poate avea față de ea un interstițiu pozitiv mai mic decât grila, iar apoi, prin rotunjire, poate ajunge parțial în exterior. Dacă același contur conectat intră în interior mai mult decât permite marja admisă, este refuzat. Un interstițiu mic din desen se poate pierde; nu se indică un interstițiu maxim exact care se pierde și nu se oferă nicio garanție pentru orice atingere sau formă imbricată. Aceasta privește rotunjirea la grilă, separat de eșantionarea curbelor. Atingerile doar din exterior și o formă eșantionată care rămâne în interior după rotunjire nu sunt refuzate suplimentar din cauza acestei limite de rotunjire.

Exemplele de verificare pe grilă cu perete drept, cu muchie înclinată care rămâne în interior, cu forme separate și cu forme imbricate pot fi generate și trecute prin post-procesor. Exemplele cu arc și perete înclinat trec și ele prin post-procesor la toleranța de îmbinare implicită și la 0.00001 mm. Un exemplu cu cercuri care se ating din interior pe direcția unei axe se generează, dar constatarea existentă "cross in XY at shared depth" (intersecție în XY la o adâncime comună) îi împiedică trecerea prin post-procesor. O latură interioară înclinată în afara grilei și o atingere interioară de cerc într-o direcție neeșantionată sunt refuzate. Acestea sunt exemple de verificare specifice, nu o promisiune pentru orice desen care corespunde aceleiași descrieri generale. Verificați refuzul care indică elementul și mișcarea generată; generarea singură nu garantează că post-procesarea este permisă.

La un offset al vârfului diferit de zero, o traiectorie cu offset care se suprapune peste o traiectorie vecină selectată este de asemenea refuzată, cu un mesaj care indică numele chain-ului; verificarea existentă a distanței libere nu este relaxată de marja de eșantionare. Testul existent al benzii de offset are și el o limită de grilă: o suprapunere sau un interstițiu al benzilor mai mic decât pasul grilei poate dispărea prin rotunjire. Pentru pereți la X=0 și X=2 și o rază minimă a conului de 1.0000002 mm, o suprapunere ideală a benzilor de 0.0000004 mm este sub această grilă. Noua verificare a selecției nu schimbă această limită existentă. Păstrați setările de limitare **Boundary** la valorile implicite: conul unei teșituri se sprijină pe peretele selectat, așa că traiectoria lui nu poate fi deplasată cu offset sau decupată. Acest refuz existent se aplică atât surselor din model, cât și celor din schiță; selectați în schimb alte chain-uri.

Prin MCP, indicați profilul ca sursă pentru `add_operation` sau folosiți `list_features` și `set_operation_geometry` pentru a selecta ID-urile chain-urilor sau ale straturilor lui. Partea și direcția rămân parametri ai operației. Generați și verificați înainte de post-procesare. Salvarea și redeschiderea păstrează chain-urile selectate și traseul. Noul termen din amprentă, folosit doar pentru teșitura din schiță, face ca traseele salvate de versiunile PR anterioare să fie considerate perimate, astfel încât un traseu vechi cu suprapuneri nu poate trece prin post-procesor doar pentru că datele lui de intrare sunt neschimbate. Regenerați-l cu noile verificări ale selecției. Teșitura din schiță (Sketch Chamfer) include de asemenea în amprentă, o singură dată, geometria primitivă exactă a fiecărui desen folosit. Înlocuirea unui desen sub același nume nu mai poate lăsa traseul vechi actual doar pentru că ID-urile chain-urilor sale sunt neschimbate. Editarea oricărei alte porțiuni a aceluiași desen poate de asemenea să facă operația perimată; regenerați-o. ID-urile chain-urilor folosite pentru selecție rămân stabile. Amprentele operațiilor de teșitură din model, ale celor de debavurare și ale celorlalte operații sunt neschimbate.

Pentru a face teșitura doar pe o porțiune din bucla de muchii a unui model solid, selectați unul sau mai multe chain-uri deschise. Selecțiile conectate formează o singură cursă. Chain-urile separate primesc curse separate. Freza intră în fiecare cursă și iese din ea pe partea liberă (în gol). Fiecare cursă are nevoie de un perete al modelului la adâncimea teșiturii. Când nivelul **Top of Part Z** se află deasupra muchiei selectate și nu se găsește niciun perete la adâncimea teșiturii măsurată în jos de la acest nivel, cursa citește în schimb peretele imediat sub muchia selectată, iar conul lucrează de la înălțimea proprie a muchiei. O cursă fără perete în niciunul dintre aceste locuri este refuzată: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (muchia deschisă de teșit selectată nu are perete al modelului la adâncimea programată a teșiturii). Pentru chain-urile deschise, lăsați dezactivate setările de limitare **Boundary** care modelează zona.

**Do not touch** de pe fila Geometry protejează fețele suprafețelor modelului sau chain-urile de muchii de o operație de teșitură 2D Chamfer. Alegeți **Pick protected**, selectați elementele și apăsați **Apply**. **Clearance** adaugă o distanță de siguranță. Celelalte setări de limitare Boundary tot nu se aplică. Traiectoria conului este muchia selectată, deci nu este mutată sau scurtată în jurul unui element. Fiecare așchiere, pătrundere și legătură este verificată față de întreaga sculă: conul, canalele elicoidale de deasupra lui, coada și portscula. Conul este tratat ca un con, nu ca cilindrul din jurul lui. Legăturile în deplasare rapidă trec peste un element protejat la o amplasare verticală. O traiectorie care tot se apropie mai mult decât distanța de siguranță este refuzată cu un mesaj care indică elementul (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) și nimic nu trece prin post-procesor. Selectați chain-uri deschise pentru a teși doar muchiile care rămân la distanță. O față a suprafeței de pe muchia teșită nu poate fi protejată: conul o așchiază, iar mesajul de refuz o indică.

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Lățimea teșiturii | 0.8 |
| Geometrie | Unghiul teșiturii | 45° |
| Geometrie | Latura | Auto |
| Geometrie | Toleranță | 0.01 |

Fundul nu se setează: rezultă din lățime și unghi. Nu există o filă Passes pentru treceri.

**Refuzuri frecvente:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (teșitura își sprijină fața pe un con și are nevoie de o freză de teșit); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (unghiul conului sculei nu corespunde unghiului teșiturii); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (canalul elicoidal al conului este mai scurt decât adâncimea la care se află această față a suprafeței).

La o trecere închisă dintr-o sursă din model, teșitura 2D Chamfer scrie arce cu interpolare circulară (G2/G3) acolo unde aproximarea rămâne în limitele toleranței.

## Circular

<!-- catalog:examples:start -->
**Exemple**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Vedere de sus a trecerilor concentrice care golesc un buzunar circular.](../../../operation-paths.svg#Circular)

**Pentru:** un buzunar circular cu centru și rază date, așchiat în inele, cu fund plat sau boltit (**Vault - dome floor**). Alegeți-l în locul operației Pocket când cercul este dat de o cotă, nu de o față a suprafeței modelului.

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Centru X / Centru Y | 0 / 0 |
| Geometrie | Rază | 25 |
| Geometrie | Vault - fund boltit | dezactivat |
| Treceri | Pas lateral / Adaos de semifabricat de lăsat | 3 / 0 |
| Înălțimi | Adâncime de așchiere | 5 |
| Apropiere / Îndepărtare | Intrare | Pătrundere, raza elicei 1 |

O operație Circular cu fund plat așchiază toate inelele unui nivel într-o singură parcurgere la adâncime, cu o singură intrare pentru fiecare nivel, pe primul inel din ordinea dată de **Pass starts at** pentru trecere. Legătura de la un inel la următorul este un avans radial în planul de așchiere, dovedit liber prin legea inelelor, astfel încât scula nu urcă și nu intră din nou la fiecare inel. O legătură care nu poate fi dovedită liberă se face în schimb cu ridicare, iar o notă de pe traseu indică motivul. Razele inelelor și arcele fiecărui inel nu se schimbă.

Un Circular plat primește un punct de început și un punct de ieșire (fila Geometry sau un clic în viewport). Fiecare punct este citit ca o rază din mijlocul cercului; contează numai X și Y. Primul inel în ordinea **Pass starts at** începe pe raza de început, iar fiecare inel următor începe pe raza opusă. La ultimul nivel, ultimul inel așchiază o rotație completă și apoi continuă, în direcția de așchiere, până la raza de ieșire. Un punct în mijloc, în afara cercului, pe un Circular de tip boltă sau pe un Circular înclinat este refuzat, iar mesajul îl numește. Fără niciun punct setat, traseul nu se modifică.

Cu o îndepărtare **Perpendicular**, ultimul inel al fiecărui nivel părăsește peretele cu avansul de așchiere, drept spre mijlocul cercului, înainte ca scula să se ridice. Un inel prea mic pentru mișcarea lead nu are loc pentru ieșire laterală: acolo scula avansează drept în sus din propria așchiere, iar traseul indică acest lucru. Dacă nu este setată nicio îndepărtare, traseul nu se schimbă.

O legătură cu ridicare coboară înapoi prin rampa (Ramp) sau elicea (Helix) pe care ați ales-o. Unde acest lucru nu este posibil, scula face în schimb o pătrundere. Dacă această pătrundere intră într-o coloană pe care nicio așchiere anterioară nu a degajat-o, traseul avertizează cu `EntryStandIn` (numărând fiecare astfel de pătrundere), iar nota spune "plunged into material at the plunge feed" (pătrundere în material cu avansul de pătrundere). Avertismentul este informativ: post-procesarea nu este blocată. O sculă care nu așchiază în centru nu primește niciodată această pătrundere; legăturile ei cu ridicare coboară înapoi pe o elice. Un centru abătut de la grila de microni cu o fracțiune de micron își leagă inelele în plan la fel ca oricare altul.

Un fund **Vault** păstrează ordinea inel cu inel: fiecare inel are propria scară de adâncimi, iar Circular urcă vertical până la planul **Clearance** setat pe **Heights**, traversează acolo și intră în următorul inel. De exemplu, cu Top Z 0 și Clearance Z 10 mm, transferul dintre inelele boltite traversează la Z 10 chiar și atunci când inelele așchiază sub Z 0. Un mesaj "clearance plane below the first cut level" (planul de înălțime de lucru sigură este sub primul nivel de așchiere) înseamnă refuz; măriți Clearance înainte de generare.

**Refuzuri frecvente:** "circle radius must be positive" (raza cercului trebuie să fie pozitivă); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (pasul lateral trebuie să nu depășească raza frezei, altfel ultimul inel ar putea lăsa un miez neașchiat).

## Filet

<!-- catalog:examples:start -->
**Exemple**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Vedere a cursei elicoidale a sculei în jurul unui filet interior.](../../../operation-paths.svg#Thread)

**Pentru:** frezarea unui filet interior cu o freză de filetat elicoidală. Alegeți-o în locul unui ciclu de tarodare pentru filete mari, materiale dure sau o mașină fără arbore principal pentru tarodare rigidă. Pasul filetului este dat de sculă.

**Selecții:** găuri, găsite cu **Detect holes**. Scula: o freză de filetat (o sculă de tip tarod care are definit pasul).

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Bottom Z | fundul propriu al fiecărei găuri (suprascriere opțională) |
| Treceri | Pătrundere radială pe trecere | 0.1 |
| Avansuri | Frezare în sensul avansului | activat (filet pe dreapta) |

**Un filet sub un lamaj** este așchiat de la fundul lamajului în jos, în alezajul mai îngust de sub el. Trei cazuri sunt refuzate cu un mesaj care indică problema, cu X Y ale găurii: un alezaj care nu continuă neîntrerupt în jos până la fundul filetului ("thread milling cuts only a bore it can see", adică frezarea filetului așchiază doar un alezaj pe care îl poate vedea); un filet care intră în treaptă, unde alezajul îngust are deasupra fundului filetului o adâncime mai mică decât un pas; și o treaptă aflată în interiorul diametrului mare al filetului, unde dinții frezei ar așchia-o.

**O gaură străpunsă** este filetată până la ieșirea ei. Freza trece dincolo de ieșire cu **Break-through** (fila Heights). Valoarea implicită este un pas al filetului sau un sfert din pasul elicei pentru un filet cu mai mult de 4 începuturi, deoarece arcul de apropiere urcă un sfert din pasul elicei înainte să înceapă filetul. Dacă indicați un break-through mai scurt decât această urcare, operația are o notă care spune cât din gaură, la ieșire, nu are filet. Freza are nevoie de acel spațiu liber sub piesă.

**Refuzuri frecvente:** "thread milling needs at least one hole" (frezarea filetului necesită cel puțin o gaură); "a thread mill needs a positive pitch to time its helix against" (o freză de filetat necesită un pas pozitiv pentru sincronizarea elicei); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (pătrunderea trebuie să fie între zero și adâncimea filetului corespunzătoare acestui pas); "the thread at (...) reaches into the step ..." (filetul intră în treaptă); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (treapta de deasupra filetului se află în interiorul diametrului mare al filetului).

## Găurire

<!-- catalog:examples:start -->
**Exemple**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Vedere laterală a unei curse axiale de găurire și a retragerii.](../../../operation-paths.svg#Drill)

**Pentru:** găurire, centruire, tarodare și alezare în ciclu, cu cicluri fixe. **Detect holes** completează lista de găuri din model; o operație nouă Drill (găurire) pornește goală și refuză generarea până când are găuri.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Planul R (avansul începe aici) (`top_z` în MCP) | partea de sus a modelului + 2 mm |
| Înălțimi | Bottom Z | fundul propriu al fiecărei găuri; **Override the hole floors** pentru a seta unul |
| Treceri | Ciclu | Auto: scula decide (un tarod tarodează, o bară de alezat alezează, un burghiu alege în funcție de adâncimea în material raportată la diametrul său); sau Spot, Drill, Peck (găurire în trepte), Tap (rigid), Bore (alezare), Back bore, Tap (floating holder) (portsculă flotantă), Ream, Fine bore, Deep peck (full retract) (retragere completă), Tap (rigid, chip break) (rupere a așchiilor) |
| Treceri | Adâncime de găurire în trepte | Auto (în funcție de ciclu) |
| Treceri | Temporizare la fund | 0 s |

Scule: burghiu, tarod sau bară de alezat.

În MCP (`add_operation`, `edit_operation` și `list_operation_types`), `top_z` este planul R al ciclurilor de găurire: înălțimea la care se oprește deplasarea rapidă și începe deplasarea cu avans, nu gura găurii. La o operație nouă de găurire cu burghiul, `top_z` are implicit valoarea de 2 mm deasupra părții de sus a modelului, astfel încât scula să se apropie fără să atingă suprafața frontală, iar tarodul să aibă o distanță de intrare. Dacă puneți planul R pe partea de sus a unei găuri, CamCraft tot generează și post-procesează operația și adaugă o notă (`R plane on hole top:`) care avertizează că nu există distanță de apropiere sau distanță de intrare pentru tarod.

Auto măsoară adâncimea fiecărei găuri de la gura ei, nu de la planul R. Spațiul gol dintre planul R și gaură nu se ia în calcul. Un burghiu primește ciclul Drill (`G81`) până la un diametru adâncime în material, găurirea în trepte cu rupere a așchiilor (`G73`) până la patru diametre, iar dincolo de aceasta găurirea în trepte cu retragere completă (`G83`). Alegeți **Deep peck (full retract)** pentru a obține `G83` la orice gaură, de exemplu într-un material cleios care îndeasă așchiile.

Alegeți **Tap (rigid, chip break)** (`chip_break_tap` în MCP) pentru un tarod care trebuie să rupă așchia într-o gaură adâncă sau într-un material care dă așchii lungi. Tarodul execută o așchiere pe o **Peck depth**, iese înapoi din filet și continuă așchierea. Acest lucru este sigur numai pe o comandă CNC care menține arborele principal și avansul sincronizate în timp ce tarodul iese înapoi. De aceea nu este niciodată automat și necesită o adâncime de găurire în trepte introdusă: Auto este refuzat, iar mesajul îl numește. Numai post-procesorul Fanuc îl scrie, ca `Q` pe `G84` după `M29 S`, și numai cu opțiunea sa **Rigid tap M29 before G84** activată. Orice alt post-procesor refuză operația, numind-o în mesaj, și nu scrie niciun fișier. Comanda CNC decide cât de departe merge fiecare retragere (o distanță mică sau până la planul R; parametrul Fanuc 5200 bit 5). Traseul sculei și simularea arată fiecare retragere până la planul R, care este cea mai lungă dintre cele două.

Găurirea cu burghiul refuză o înălțime de salt, un fund, o adâncime de găurire în trepte sau un fund calculat care nu este un număr finit și numește în mesaj valoarea respectivă, înainte de a planifica treptele de găurire. O găurire transversală cu burghiul verifică, de asemenea, față de raza semifabricatului fiecare deplasare rapidă care intră în avans și refuză o deplasare rapidă care traversează arborele principal sau pune muchia burghiului în interiorul razei semifabricatului.

Găurile transversale sunt lucrări cu scule antrenate: necesită un strung sau un centru de strunjire-frezare cu revolver. Pe o mașină de frezat, cu plasmă, cu jet de apă, cu laser, de electroeroziune cu fir sau de electroeroziune prin copiere, **Generate** refuză o găurire transversală cu burghiul și o numește în mesaj ("cross holes are live-tooling work - the mounted machine is a ... with no turret") („găurile transversale sunt lucrări cu scule antrenate - mașina montată este de tipul ... fără revolver”). **Detect holes** pe o mașină de frezat omite o gaură radială și spune unde este și ce trebuie făcut: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" („gaura radială de ... mm de la (x, y, z), pe direcția (dx, dy, dz), a fost omisă: mașina este o mașină de frezat fără revolver - dați-o cu burghiul într-o amplasare orientată spre ea”).

O găurire transversală poate folosi un model cu fidelitate redusă atunci când eroarea de caroiaj a acestuia lasă o toleranță de verificare pozitivă. CamCraft mărește distanța de siguranță necesară, intrarea, capacitatea de a ajunge și distanța liberă a portsculei pentru a ține cont de această eroare. De asemenea, înăsprește verificările piesei și ale deplasărilor rapide radiale. Dacă eroarea consumă întreaga toleranță, importați din nou modelul cu un buget de pași mai mare.

Ciclul **Bore** (o alezare expandată: intrare cu avans, apoi ieșire cu deplasare rapidă) necesită oprirea arborelui principal înainte de retragere. Heidenhain, TinyG și Carvera nu pot face acest lucru, așa că îl refuză, cu sau fără temporizare: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" („alezarea necesită oprirea arborelui principal înainte de retragerea rapidă - alezarea expandată nu este acceptată de acest post-procesor; refuzată, nepost-procesată”). Găurirea obișnuită rămâne disponibilă pe aceste post-procesoare. Alegeți alt post-procesor sau alt ciclu.

Detectarea găurilor păstrează separate găurile coaxiale din plăci diferite. Două alezaje aliniate de o parte și de alta a unei cavități închise (un perete mai lat decât pereții de pe fiecare parte a lui, astfel încât nicio sculă dreaptă nu are capacitatea de a ajunge la el din niciun capăt) sunt două găuri, fiecare fiind o gaură înfundată la cavitate, și nu o singură gaură străpunsă în trepte care trece prin spațiul gol.

La operațiile de găurire cu burghiul, alezare și filetare, fiecare grup Start point (punct de pornire) și Exit point (punct de ieșire) are un buton **Pick**: un clic pe o gaură scrie centrul acelei găuri. Un clic în afara oricărei găuri nu scrie nimic, iar linia de stare indică acest lucru. O operație de găurire cu burghiul care tarodează (**Tap (rigid)**, **Tap (floating holder)** sau Auto cu un tarod) refuză o gaură pe care nimic nu a dat-o cu burghiul. CamCraft citește semifabricatul brut din interiorul cercului interior al filetului, de sus până la punctul cel mai de jos al tarodului, precum și semifabricatul lăsat de operațiile anterioare ale amplasării acolo unde semifabricatul brut stă în cale. O gaură care este încă închisă este refuzată, iar mesajul o numește, indicând poziția ei, înălțimea care stă în cale și diametrul interior de dat cu burghiul: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" („adăugați înaintea tarodării o operație de găurire cu diametrul cel puțin egal cu diametrul interior de ... mm, mai adâncă decât tarodul”). Dacă nu s-a executat nicio așchiere anterior sau dacă programul anterior nu poate fi citit, gaura este considerată nedeschisă. O amplasare fără semifabricat nu este niciodată considerată spațiu gol, așa că acolo numai programul anterior poate deschide gaura. Mutarea operației de găurire cu burghiul după tarodare marchează tarodarea ca neactualizată.

Operațiile de găurire cu burghiul, alezare și filetare nu mai raportează o supraașchiere la fiecare mișcare atunci când o gaură înfundată are un fund subțire aflat deasupra unei deschideri inferioare, iar scula încape în gaură. Fundul subțire nu mai prezintă deschiderea de dedesubt ca pe un perete al găurii. Un perete care stă în gaură, cum ar fi partea plată a unui alezaj în D, sau o gaură din model mai îngustă decât cea declarată blochează în continuare post-procesorul.

**Refuzuri frecvente:** "no holes to drill" („nu există găuri de dat cu burghiul”); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" („vârful întâlnește oțel la ... după gura găurii, înainte de cei ... mm ceruți - ... potriviți adâncimea și dimensiunea cu modelul”); "tap leaves no thread core" („tarodul nu lasă miez de filet”); un tarod într-o gaură care nu a fost dată cu burghiul.

## Alezare

<!-- catalog:examples:start -->
**Exemple**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Vedere a interpolării circulare în interiorul unei găuri.](../../../operation-paths.svg#Bore)

**Pentru:** degajarea și finisarea unei găuri cu o freză-deget mai mică decât gaura. Strategia **Rings** execută așchierea găurilor largi în inele concentrice, nivel cu nivel: la fiecare nivel scula coboară în centru, baleieri radiale deschid fiecare bandă inelară, iar ultimul inel execută finisarea peretelui. Strategia **Helical** execută prin așchiere un lamaj sau o gaură de până la două ori diametrul sculei fără pătrundere (vezi mai jos). Alegeți alezarea în locul unui ciclu de alezare din operația de găurire cu burghiul atunci când nu există o bară de alezat de dimensiunea potrivită.

**Selecții:** găuri, găsite cu **Detect holes**.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Adâncime de așchiere (Pasul elicei pentru Helical) | 5 |
| Înălțimi | Bottom Z | fundul propriu al fiecărei găuri |
| Treceri | Strategie | Rings (nivel cu nivel) |
| Treceri | Spring pass (numai la Helical) | dezactivat |
| Treceri | Trecerea începe la (numai la Rings) | Auto |
| Treceri | Adaos de prelucrare de lăsat | 0 |
| Treceri | Toleranță | 0.01 |

**Pass starts at** stabilește ordinea inelelor la fiecare nivel. **Auto** execută așchierea de la centru spre exterior și se termină pe perete. O gaură nu are perete interior, așa că **Inside** înseamnă aceeași ordine. **Outside** execută mai întâi așchierea inelului de la perete, apoi avansează spre centru. Fiecare nivel începe în continuare cu coborârea în centru.

**Refuzuri frecvente:** "boring needs at least one hole" („alezarea necesită cel puțin o gaură”); "clearance plane below a hole entry" („planul înălțimii de lucru sigure se află sub intrarea unei găuri”).

La o gaură înfundată, distanța dintre inele folosește capacitatea de a ajunge a sculei la fund, astfel încât o freză toroidală să nu lase o creastă interioară pe fund. Găurile mici păstrează un singur inel atunci când benzile lui de pe fund se întâlnesc. Un plan care necesită mai mult de 4,096 (patru mii nouăzeci și șase) de inele este refuzat înainte de generare; verificați dimensiunile găurii și ale sculei.

Pagina operației de alezare are un grup **Entry**: pătrundere (implicit), **Ramp** sau **Helix**. Unghiurile rampei de apropiere și ale elicei limitează fiecare coborâre. O intrare în rampă sau în elice funcționează la găuri cu cel puțin 0.025 mm mai largi decât scula. O intrare Arc este refuzată, iar mesajul o numește.

O intrare **Ramp** la alezare merge în zigzag de-a lungul primei baleieri radiale. Un unghi de intrare nesetat înseamnă 3 grade. Un unghi de legătură separat nu o face mai abruptă. Dacă baleierea este prea scurtă, traseul precizează că o înlocuiește cu o pătrundere la avansul de pătrundere; coborârea de revenire la un inel este, de asemenea, menționată în notele de intrare.

### Strategia Helical

Setați **Strategy** la **Helical** în fila Passes (Treceri). Pentru fiecare gaură, scula se deplasează deasupra găurii la înălțimea de lucru sigură și coboară până la înălțimea de pătrundere de deasupra materialului. Apoi execută prin așchiere o singură elice continuă, cu muchia sculei pe peretele finisat, de acolo până la fundul găurii. La fund execută un cerc plat complet pentru a îndepărta treapta rampei. Apoi se îndepărtează de perete spre centru și execută retragerea. **Spring pass** adaugă un al doilea cerc pe fund, fără adâncime suplimentară. La o gaură străpunsă, elicea continuă dincolo de fund cu valoarea depășirii la străpungere.

Fila Heights numește adâncimea de așchiere **Helix pitch**: coborârea la fiecare spiră a elicei. **Climb milling** din fila Feeds stabilește direcția (frezarea în sensul avansului se face în sens antiorar, G3). Elicea folosește avansul de rampă din fila de apropiere (Lead-in), dacă stabiliți unul, iar altfel avansul de așchiere. Când limita **Engagement** din fila de apropiere (Lead-in) este activată, avansul elicei și avansul primului cerc pe fund sunt scalate la limită, iar notele traseului precizează acest lucru. Trecerea suplimentară (spring pass) păstrează avansul de așchiere. Legăturile dintre niveluri din fila de apropiere (Lead-in) nu se aplică, deoarece elicea nu are niveluri.

O singură elice curăță fundul numai când muchia interioară a frezei ajunge în centru. Cu o freză-deget cu capăt plat, cea mai mare gaură are de două ori diametrul sculei (plus de două ori adaosul rămas pe semifabricat): o freză-deget Ø6 prelucrează prin așchiere găuri de până la Ø12. **Detect holes** omite o gaură mai largă și o numește. Pentru acea gaură, folosiți strategia Rings sau o sculă mai mare.

O freză care nu așchiază în centru are un miez neașchiat în axa sa (un sfert din diametrul ei, aceeași regulă ca la pătrundere). Elicea așchiază axa găurii numai când cercul de pe perete rămâne cel puțin la această distanță de axă, astfel încât cea mai mică gaură pentru o asemenea freză are diametrul frezei plus jumătate din diametrul ei (plus de două ori adaosul rămas pe semifabricat): Ø9 cu o freză-deget Ø6. O sculă care așchiază în centru nu are această limită.

**Pass starts at** (începutul trecerii) nu se aplică strategiei Helical, deoarece o singură elice pe gaură nu are o ordine a inelelor. Lăsați-l pe **Auto**.

Exemplu: un lamaj M6, Ø11 x 7 adâncime, cu o freză-deget cu capăt plat Ø6 și un pas al elicei de 1 mm. Scula începe elicea la 2 mm deasupra materialului (înălțimea de pătrundere implicită) și face nouă spire până la fund. Apoi așchiază un cerc pe fund.

**Refuzuri pentru Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (gaura este prea largă pentru o singură elice cu freza respectivă: elicea lasă un miez pe fund); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (elicea din gaură coboară prea abrupt: setați adâncimea de așchiere (pasul elicei) la valoarea indicată sau mai mică) (valoarea este rotunjită în jos, deci o puteți introduce așa cum este afișată). O elice mai abruptă de 15 grade este aproape o pătrundere. Apare într-o gaură doar puțin mai largă decât scula. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (gaura este prea mică pentru o elice cu o freză care nu așchiază în centru); "Pass starts at ... is not available with the Helical strategy" (opțiunea pentru începutul trecerii nu este disponibilă cu strategia Helical).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
