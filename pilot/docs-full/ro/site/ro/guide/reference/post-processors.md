+++
title = "API pentru post-procesor"
description = "Manifestul .cps, hook-urile, înregistrările, funcțiile ajutătoare și fluxul de depanare."
weight = 8
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Un post-procesor CamCraft este un fișier JavaScript simplu cu extensia `.cps`. Motorul îl evaluează o singură dată, apoi îi apelează hook-urile pentru fiecare înregistrare de intrare. Nu există importuri, apeluri către sistemul de fișiere sau conexiuni cu sistemul de control. Folosiți această referință pentru a examina un post-procesor încărcat prin **Load post (.cps)**.

Această pagină descrie formatul propriu al CamCraft. Sursele ei sunt `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` și `crates/post/src/post/`. Codul definește comportamentul actual.

## Manifest

Setați valorile manifestului la nivelul superior, înaintea hook-urilor. Indicatoarele booleene de capabilitate trebuie să fie `true`. Setați un indicator numai după ce post-procesorul implementează și testează acel comportament. O declarație nu implementează suportul din partea sistemului de control.

| Proprietate | Valoare și scop |
|---|---|
| `description` | Numele post-procesorului, lizibil pentru om, folosit și în refuzuri. |
| `vendor` | Text despre autor sau furnizor. Post-procesoarele noi ale proiectului folosesc `"Camcraft"`. |
| `legal` | Text juridic sau despre proveniență. |
| `certificationLevel` | Metadate descriptive de compatibilitate; nu certifică siguranța mașinii. |
| `minimumRevision` | Metadate descriptive de revizie; nu selectează semantica motorului. |
| `extension` | Sufixul fișierului de ieșire, cum ar fi `"nc"`, pentru numele de fișiere generate de aplicație. CLI-ul autonom folosește calea de ieșire indicată explicit. |
| `setCodePage` | Atribuire de metadate de compatibilitate folosită de post-procesoarele existente; nu configurează un codificator de ieșire. |
| `capabilities` | Mască numerică: 1 pentru frezare, 2 pentru strunjire. Aplicația o folosește pentru a stabili care este arborele principal pe care îl comandă post-procesorul. |
| `serves` | Șir sau tablou cu tipul mașinii: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Cele integrate au și o identitate în registru. |
| `programUnits` | Unitățile de program acceptate, în mod normal `"mm inch"` sau `"mm"`. O cerere în inch necesită `inch`. |
| `endUnits` | Cuvintele pentru unități, cum ar fi `"G20 G21"` sau `"G700 G710"`; `"note"` permite în schimb o notă. Obligatoriu pentru opțiunea EndUnits. |
| `coolantModes` | Citește `Coolant` și scrie codul de lichid de răcire selectat al mașinii. Fără aceasta, cererile pentru alt mod decât răcirea abundentă (flood) sunt refuzate. |
| `afterModes` | Implementează `AfterOperation`, inclusiv opririle cerute sau deplasările în poziția de referință și opririle la schimbarea amplasării. |
| `liveTooling` | Implementează prelucrarea radială cu scule antrenate, cu unghiurile C ale arborelui principal. |
| `partInSpindle` | Scrie o secțiune cu piesa în arborele principal pe o mașină de frezat: `G43 H` al semifabricatului, work offset-ul stației de pe masa mașinii și `M3` sau `M4`, fără schimbare de sculă, iar X ca rază. |
| `axisInversion` | Implementează fluxul X/Y oglindit al motorului, inclusiv modificările arcelor și ale compensării. Necesar și pentru inversările WCS. |
| `probeAxisInversion` | Implementează palparea verificată pe axele oglindite ale mașinii. |
| `threadHands` | Citește `SpindleDirection` și scrie sensul de rotație al arborelui principal necesar pentru sensul filetului. |
| `workOffsetIndex` | Primește `WorkOffset` ca număr care începe de la 1. Fără aceasta, offseturile 1–6 sosesc ca `G54`–`G59`. |
| `workOffsetMax` | Cel mai mare număr de offset acceptat; implicit 6. O declarație validă este un număr întreg de la 1 la 1000. |
| `failOnWarning` | `true` refuză întregul program dacă motorul sau scriptul raportează un avertisment. |
| `continuousThreading` | Implementează coborârile pentru ruperea așchiei ca un singur chain sincronizat. Manualul sistemului de control trebuie să confirme sincronizarea pe blocuri consecutive. |
| `taperThreading` | Citește `TaperThread` și `Taper` al filetului (variația diametrului pe unitatea de lungime de-a lungul filetului) și scrie un filet conic cu cuvintele de conicitate ale sistemului de control (treceri `G32 X Z F` sau cuvântul `R` din `G76`, în post-procesorul pentru strung Fanuc). Fără aceasta, un filet conic este refuzat și nu este generat niciodată drept. |
| `rotariesBeforeTraverse` | `true` indică faptul că scriptul rotește axele rotative în poziția fiecărei secțiuni la Z sigur, înainte de prima deplasare X/Y. Verificarea primei deplasări citește atunci piesa în poziția proprie a operației. Fără aceasta, verificarea citește fiecare poziție pe care o poate lăsa programul anterior. Un script propriu al utilizatorului care o declară primește o notă pe traseu. |
| `uprightReturn` | `true` indică faptul că scriptul face retragerea la o înălțime sigură și rotește axele rotative la zero la începutul fiecărei secțiuni care urmează după o secțiune înclinată, înainte de prima ei deplasare X/Y. Fără aceasta, motorul refuză, numind-o în mesaj, o secțiune care începe fără un unghi declarat după o secțiune care a lăsat o axă rotativă în afara poziției zero. |
| `uprightReturnModel` | Numele modelului de mașină pentru care este valabilă `uprightReturn`, pentru un script care scrie o axă rotativă numai pe un singur model de mașină, de exemplu `"FluidNC 4-axis"`. Pe orice altă mașină, motorul citește scriptul ca pe unul care nu declară `uprightReturn`. Fără aceasta, declarația este valabilă pe orice mașină. |
| `traverseAtAxisTop` | `true` indică faptul că scriptul, în fiecare secțiune, face retragerea pe axa sculei până la capătul superior al cursei, se oprește pentru ca operatorul să verifice înălțimea vârfului și traseul X/Y, face prima deplasare X/Y la această înălțime superioară și apoi coboară la startul programat pe verticala punctului de start. La post-procesare, verificarea primei deplasări compară atunci înălțimea de lucru sigură cu partea de sus a semifabricatului și numai cu dispozitivele de prindere de pe această verticală. Fără aceasta, verificarea compară înălțimea de lucru sigură cu fiecare dispozitiv de prindere al amplasării. Această declarație este acceptată numai de la un post-procesor livrat cu CamCraft: un script propriu al utilizatorului este citit fără ea. Post-procesorul Heidenhain Klartext o setează. |
| `manualToolChange` | O listă a modurilor de schimbare manuală a sculei pentru care scriptul scrie o oprire, astfel încât operatorul să poată verifica fiecare schimbare de sculă, de exemplu `["manual-retract-top"]`. Modurile sunt cele din `tooling.tool_change` al mașinii: `manual` și `manual-retract-top`. Dacă mașina declară un mod manual pe care scriptul nu îl listează, motorul refuză înainte de rularea oricărui hook, iar mesajul numește post-procesorul și mașina. Un script care listează un mod poate refuza și el fiecare mașină pe care secvența lui de oprire nu a fost verificată, deoarece retragerea și oprirea depind de parametrii mașinii. |
| `trunnionInverseKinematics` | `true` indică faptul că scriptul post-procesează o secțiune simultană în 5 axe pe o mașină AC cu configurație table-table (ambele axe în masa mașinii), fără RTCP (`controller.rtcp: false`). Motorul rezolvă fiecare bloc în coordonatele mașinii `X Y Z A C` (B este 0) și dă fiecărui bloc cu avans avansul în timp invers ca `InverseTimeFeed` (min^-1, pentru G93; null la o deplasare rapidă și la primul bloc de poziționare). `FeedRate` rămâne în mm/min. Motorul refuză, numind elementul în mesaj, un arc, un ciclu fix, compensarea razei sculei, o înregistrare de palpare, filetare, pistolet sau jet, o geometrie incompletă a mesei basculante (trunnion) și o poziție rezolvată în afara cursei liniare declarate. Fără aceasta, scriptul primește fluxul nemodificat. |
| `trunnionDatum` | `true` indică faptul că scriptul citește montajul mesei basculante (trunnion) al amplasării (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, fiecare `X Y Z` în mm) și scrie fiecare bloc al secțiunii față de acel punct de referință al piesei. Un PARAM absent își păstrează valoarea implicită: `A.pivot` din fișierul mașinii, un offset zero al piesei, punctul de referință în centrul platoului C. Fără aceasta, motorul refuză, numind-o în mesaj, o secțiune care declară una dintre cele trei. Excepție face o secțiune simultană pe care o post-procesează trecerea `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (implicit) sau `"crlf"`: sfârșitul fiecărei linii de program. Motorul citește valoarea după `onClose`, astfel încât `onOpen` o poate seta dintr-o opțiune declarată. Alte valori sunt refuzate, iar mesajul le numește. |
| `linearizeArcs` | `true` scrie fiecare înregistrare de arc ca segmente de coardă drepte prin `onLinear`, pentru un sistem de control fără G2/G3. Săgeata coardei este `chordTolerance` (mm, 0.01 când nu este declarată). Motorul citește ambele valori după `onOpen`; un `chordTolerance` care nu este un număr pozitiv este refuzat, iar mesajul îl numește. |
| `explains` | `"paren"` sau `"semi"`. Post-procesorul trebuie să adauge `explain(...)` la blocurile sale. |
| `commentMax` | Lungimea maximă a comentariului explicativ, inclusiv delimitatorii; implicit 60. Trebuie să fie un număr întreg de la 8 la 255 când Explain este activat. |
| `explainWords` | Semnificații opționale ale dialectului: un text, `""` pentru a omite o semnificație sau `{said: "...", takes: "S"}` pentru a include un cuvânt cu valoare. |
| `explainTool` | `"station-offset"` pentru cuvintele de sculă de strung, cum ar fi T0101; altfel, folosiți interpretarea comună a sculei. |
| `declaredOptions` | Opțiuni cu tip, afișate de aplicația gazdă și acceptate prin CLI, MCP și scripturi. Vedeți mai jos. |
| `wireEdm` | Implementează secțiunile de electroeroziune cu sârmă, inclusiv regimul de electroeroziune (EDM) al acestora. |
| `floatingTapping` | Implementează tarodarea cu portsculă flotantă cerută explicit. Nu transformă tarodarea rigidă în tarodare flotantă. |
| `tapChipBreak` | Scrie ciocănirea unei tarodări cu rupere de așchii (un ciclu de tarodare cu `Q` peste zero) într-un ciclu care menține sincronizate arborele principal și avansul sau o refuză, numind-o în mesaj. Fără aceasta, o tarodare cu rupere de așchii este refuzată. Numai post-procesorul Fanuc o setează: `Q` pe `G84` după `M29 S`, cu opțiunea sa **Rigid tap M29 before G84** activată. |
| `fineBoring` | Implementează un ciclu de alezare fină cu deplasarea sa laterală măsurată. |
| `millSpindleReverse` | Implementează M04 pentru o sculă de frezare cu așchiere pe stânga. |
| `leftHandTapping` | Citește `TapHand left` și scrie un ciclu de tarodare pe stânga (G74 cu M04 în post-procesorul Haas). Fără aceasta, un tarod pe stânga este refuzat. |
| `wcsRotation` | Implementează rotația WCS pe partea sistemului de control. Și mașina trebuie să declare suport pentru rotația coordonatelor. |
| `toolChangeMacros` | Șiruri NC opționale `{before: "...", after: "..."}` în jurul primei schimbări de sculă și al fiecărui număr al sculei diferit. Numerele de sculă repetate apelează totuși hook-ul. |

Definiți `workOffsetName(n)` pentru a afișa în interfață numele pe care comanda CNC îl dă offsetului indexat `n`. Este un ajutor pentru afișare, nu un hook de mișcare. O amplasare cu piesa în arborele principal post-procesează fiecare secțiune la work offset-ul stației de pe masa mașinii a sculei sale, nu la work offset-ul din locul rezervat amplasării. Mesajul de refuz pentru un work offset rotit numește cuvântul acelei stații. Simularea NC procedează la fel pentru o amplasare activă cu piesa în arborele principal: un program care indică un cuvânt de stație este refuzat, iar mesajul numește cuvântul, scula de pe masa mașinii și amplasarea (o origine furnizată de apelant nu anulează refuzul), iar un cuvânt pe care nu îl indică nicio stație utilizată este refuzat ca nepotrivire, cu un mesaj care numește cuvintele stațiilor. Post-procesorul așază o astfel de secțiune pe meridianul XZ și oglindește o stație `+X`, ceea ce sistemul de referință al simulării nu poate inversa. Codul G post-procesat nu se schimbă. Un work offset rotit într-o amplasare cu piesa în arborele principal este refuzat, cu indicarea motivului: secțiunea stației de pe masa mașinii este poziția piesei văzută de la scula de pe masa mașinii și nu conține nicio rotație WCS. Simularea NC refuză și ea un WCS rotit, deoarece mapează numai un WCS perpendicular (o origine și un semn de axă, fără rotație).

Un `serves` nedeclarat nu admite lucrări cu plasmă sau EDM. Pe alte mașini, aplicația verifică și dacă post-procesorul folosește un dialect de frezare sau de strunjire.

Fiecare intrare din `declaredOptions` are un `type` și un `default` corespunzător. Tipurile sunt `boolean`, `integer`, `number`, `string` și `enum`. Câmpurile opționale sunt `title`, `description`, `group`, `min` și `max`. Un enum necesită `choices` nevide: șiruri de caractere sau obiecte `{id, title}`. De exemplu: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Post-procesorul citește valoarea rezolvată ca `postOptions.pauses`. Numele opțiunilor gazdei, inclusiv `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` și `BetweenSetups`, sunt rezervate.

## Ordinea și argumentele hook-urilor

Inițializarea încarcă scriptul, validează opțiunile și transformările de coordonate acceptate, apoi publică `machine`, `program`, `programTools` și `postOptions`. Apelează `onOpen()` o singură dată. Apoi înregistrările rulează în ordinea din flux. Tabelul descrie evenimente, nu impune apelarea fiecărui rând. `onClose()` rulează o singură dată, după ultima înregistrare.

| Eveniment | Hook-uri și argumente |
|---|---|
| Începutul programului | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Un parametru `SpindleSpeed` apelează apoi `onSpindleSpeed()` fără argumente. |
| `TOOL` | `onToolChange(number, name)`, în interiorul oricăror macrouri de schimbare a sculei. |
| Limitele secțiunii | `onSection()` și `onSectionEnd()`. Eticheta nu este un argument. |
| Mișcare | Mai întâi `onCommand(name)`: `Rapid`, `Linear` sau `Circular`; apoi `onRapid()`, `onLinear()` sau `onCircular()`. O pătrundere folosește `onPlunge()`, dacă este definit, altfel `onLinear()`. |
| Ciclu | `onCommand("Drilling")`, apoi `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` pentru o temporizare pozitivă și `onCycleEnd()`. |
| Avertisment | `onComment(text)`. Rămâne un avertisment numărat chiar dacă hook-ul nu emite nimic. |
| Compensare | `onRadiusCompensation(side)`, unde side este `left`, `right` sau `off`. |
| Limitele ciclului de filetare (filet) | `onThreadCycle()` și `onThreadCycleEnd()`. Trecerile de mișcare explicite urmează în continuare; un post-procesor cu ciclu nativ trebuie să filtreze el însuși aceste treceri. |
| Manipularea piesei | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Cerere de măsurare | `onProbe()`. Acesta este separat de mișcarea de palpare. |
| Mișcarea și rezultatul palpării | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Antetul de plasmă și pistoletul | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Marcare | `onMark()`: un marcaj în punctul în care s-a încheiat ultima înregistrare de mișcare, sub un antet `PLASMA` care indică `MARK<ms>`. `properties.MarkDwell` este timpul în secunde. `properties.MarkHead` este `torch` sau `marker`; pentru `marker`, `machine.markingHead` dă `dx`, `dy` (mm), `on` și `off` sau este `null` când fișierul mașinii nu indică niciun cap de marcare. Motorul refuză un `MARK` când scriptul nu are `onMark`, când niciun antet nu indică durata de temporizare sau când pistoletul este aprins. |
| Blocarea THC la plasmă | `onThcOff()` pornește blocarea controlului înălțimii înaintea primei sale mișcări. `onThcOn()` încheie blocarea după ultima sa mișcare. Ambele hook-uri nu primesc argumente. |
| Temporizarea pistoletului de plasmă | `onTorchDwell(seconds)`: pistoletul aprins stă pe loc timp de `seconds` (0.001 până la 60) în punctul în care s-a încheiat ultima înregistrare de mișcare - temporizarea din regula pentru colțuri, la un colț ascuțit. Motorul refuză un `DWELL` când scriptul nu are `onTorchDwell` sau când niciun pistolet nu este aprins. |
| Semnal denumit de plasmă | `onSignalOn()` pornește semnalul înaintea primei sale mișcări. `onSignalOff()` îl încheie după ultima sa mișcare. Ambele hook-uri nu primesc argumente; numele este în `properties.Signal`. |
| Jetul de apă (waterjet) | `onJetOn()` și `onJetOff()`: jetul se deschide înaintea următoarei înregistrări de mișcare și se închide după cea anterioară, sub antetul `WATERJET` al secțiunii. |
| Sfârșitul programului | `onClose()` |

Numai valoarea literală `false` returnată de `onCommand` filtrează acea mișcare sau acel ciclu. Motorul numără înregistrările filtrate și le afișează în urma de execuție. O mișcare filtrată nu mută poziția motorului: următoarea înregistrare începe în ultimul punct scris de program. Un ciclu filtrat începe totuși următorul chain la gaură (X, Y, R). Un program cu o înregistrare filtrată este incomplet. Aplicația îl refuză și nu scrie niciun fișier; mesajul de refuz indică numărul și fiecare `message()` al post-procesorului. Și instrumentul `post` îl refuză, cu excepția cazului în care specificați `--allow-swallowed`. Hook-urile de ciclu de viață, inclusiv evenimentele de palpare și de pistolet, ocolesc `onCommand`. Majoritatea hook-urilor pot lipsi, dar motorul refuză hook-urile lipsă pentru compensare, palpare protejată sau controlul pistoletului când apar acele înregistrări. Blocările THC și semnalele denumite necesită ambele hook-uri din perechea lor și un pistolet aprins. Orice alt comportament neacceptat trebuie să apeleze `message()` cu o cauză clară.

## Înregistrări de intrare

Fluxul `.cnc` începe cu `; HSMW-CNC v1`. Fără acest antet, parserul acceptă formatul vechi `.cl`. Geometria folosește micrometri întregi; avansurile folosesc mm/min înmulțit cu 1000; cuvintele pentru axele rotative folosesc miimi de grad. Hook-urile primesc milimetri, mm/min, grade și secunde. Parserul normalizează marcajele vechi de ciclu în ordinea din program înainte de a atribui indicii înregistrărilor pentru urma de execuție.

| Înregistrare | Conținut |
|---|---|
| `PARAM name value` | Valoare denumită; șirurile de caractere pot conține spații. Valorile reale au șase zecimale în modulul de scriere. |
| `WARN text` | Avertisment de verificare, numărat și transmis către `onComment`. |
| `TOOL number name` | Numărul sculei din bibliotecă (numerotare de la 1) și numele ei. |
| `SECTION label` / `ENDSECTION` | Limitele operației. |
| `Rapid X i Y i Z i` | Punct final al deplasării rapide, în coordonate absolute. |
| `Feed X i Y i Z i F i` | Punct final al mișcării cu avans, în coordonate absolute, și avansul. |
| `Plunge X i Y i Z i F i` | Punct final al pătrunderii, în coordonate absolute, și avansul. |
| `Arc CW` sau `Arc CCW`, urmat de XYZ/F și de două cuvinte pentru centru | `I J` selectează XY, `I K` selectează XZ, `J K` selectează YZ. Centrele sunt absolute, în ciuda numelui proprietății `IJKIncrement`. |
| Sufix de mișcare `A i B i C i` | Unghiurile comandate ale sculei. Acestea poziționează vârful; nu implică o compensare a pivotului. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Ciclu fix. R este înălțimea de retragere, ENTRY înălțimea de intrare, Q pasul de găurire în trepte, P temporizarea în milisecunde, AT ancora chain-ului. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Activează sau anulează compensarea la următoarea mișcare. Fără WEAR, traseul care urmează este conturul piesei; cu WEAR, este traseul centrului frezei. |
| `THREAD …` / `THREAD END` | Descrierea ciclului nativ de filetare în jurul trecerilor explicite. Cuvintele obligatorii sunt enumerate mai jos. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Manipularea piesei; stațiile de transfer sunt numerotate de la 1. |
| `PROBE i` | Cerere de toleranță pentru măsurare. |
| `GUARD x y z F feed` | Poziționare protejată a palpatorului, cu oprire la contact. |
| `TOUCH x y z EXPECT x y z F feed M index` | Ținta palpatorului, punctul de declanșare așteptat, avansul și indicele măsurătorii. Folosiți `-` pentru nicio măsurătoare. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Retragere incrementală după declanșarea palpatorului, punctul final așteptat și avansul. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Rezultatul palpatorului: setează offsetul n (0–5) sau doar confirmă. Repetați grupurile AXIS pentru axele măsurate. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Lățimea tăieturii, înălțimile, întârzierea, compensarea și modul de avans ale secțiunii. Înălțimile și întârzierea nespecificate țin de automatizarea controlerului. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, opțional `PARENTid SMALLfactor` | Începe un contur; SMALL este un factor de avans înmulțit cu 1000. |
| `TORCH OFF Cid` | Încheie același contur. Nicio deplasare rapidă nu este permisă cât timp pistoletul este aprins. |
| `MARK` | Un marcaj (o urmă de punctator) la sfârșitul înregistrării de mișcare anterioare. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Blocarea înălțimii pistoletului de plasmă și semnalele denumite. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Antetul unei secțiuni de tăiere cu jet de apă, înaintea `SECTION` a acesteia. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Deschide sau închide jetul pentru un contur. |
| `START X i Y i Z i` / `END` | Marcaje de poziție în format vechi, consumate fără hook. |

Tipurile de ciclu sunt `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` și `FINEBORE`. Parserul acceptă și cuvintele cu cheie scrise legat sau separat, cum ar fi `X1000`, `X 1000`, `X:1000` sau `X=1000`. Înregistrările de filet necesită `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; indicatorii opționali sunt `ALT 1`, `REP 1`, `DIP 1` și `AIR 1` (deplasarea rapidă de pătrundere a ciclului se face în spațiu liber). LEAD este o valoare zecimală în milimetri; ANGLE este în grade. Celelalte cuvinte geometrice sunt în micrometri. HAND este `right` sau `left`.

## Proprietăți disponibile pentru hook-uri

`properties` (și `W`) conține parametrii acumulați și valorile înregistrării curente. Testați valorile opționale înainte de utilizare. Cuvintele lipsă pentru axele rotative sunt absente, nu zero. Scădeți `OriginX/Y/Z` din pozițiile absolute pentru ieșirea cu work offset. Nu scădeți originea din valorile incrementale. Motorul aplică transformările WCS declarate și ale axelor mașinii înaintea hook-urilor.

| Proprietăți | Semnificație |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punctul dinaintea înregistrării și punctul ei final, în mm. La ciclu, XYZ reprezintă centrul XY și Z-ul de fund. |
| `A`, `B`, `C` | Unghiuri comandate opționale, în grade. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Obiectul centrului în coordonate absolute `{I,J}`, `{I,K}` sau `{J,K}`; planul `XY`, `XZ`, `YZ`; sensul `CW` sau `CCW`. |
| `FeedRate` | Avansul în mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identitatea și geometria sculei. Raza la colț este inclusă numai când este pozitivă. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; cereri opționale `reverse` pentru arborele principal; lucru opțional `radial` cu scule antrenate. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indicele offsetului sau cuvântul G în format vechi și originea amplasării în mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Limitele semifabricatului și raza de baleiere la strunjire, în mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Literele X/Y inversate; rotația WCS în jurul axei Z (yaw) în grade; modul de rotație `bake` sau `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Cererea de lichid de răcire, acțiunea de la sfârșitul secțiunii și numele următoarei amplasări la o schimbare a amplasării. Un lichid de răcire nespecificat înseamnă răcire prin jet abundent (flood); o acțiune nespecificată înseamnă continuare. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Înălțimile secțiunii în mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitate și comentarii; orientarea de strung 1–9 definește și punctul de control al vârfului cuțitului pentru secțiunile de strunjire la care se aplică. |
| `command` | Numele evenimentului de mișcare sau de ciclu de viață. |
| `Advance`; `From`, `To`; `Tolerance` | Avansul de încărcare în mm, stațiile de transfer, toleranța de măsurare în mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Partea, raza în mm și `control` sau `wear`. |
| `CycleType`, `TappingMode` | Intenția ciclului; FLOATINGTAP devine `TAP` (tarod) cu `floating`, iar TAP folosește `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Înălțimile de retragere/intrare ale ciclului, pasul de găurire în trepte în mm, temporizarea în secunde, avansul; avansul de ciclu în format vechi poate fi null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Avansul și Z-ul cel mai de jos ale chain-ului expandat; deplasarea laterală la alezarea fină. Acestea pot fi null când nu sunt disponibile. |
| `LinearMovementIncludeOpts` | `{L:[1]}` pentru pătrunderi. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Punctul final și cotele ciclului de filetare (filet). Unghiurile sunt în grade, lungimile în mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Valori booleene ale ciclului de filetare (filet). Un PARAM anterior poate numi și ChipBreakDips. |
| `SetWorkOffset` | Destinația rezultatului palpatorului: **numerotare de la 0**, 0–5 pentru G54–G59; -1 nu setează niciunul. Aceasta diferă de WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Punctul nominal de declanșare la atingerea cu sonda, în mm, avansul de palpare în mm/min și indicele măsurătorii (-1 dacă nu există). Protecția sondei folosește și ea Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Distanța incrementală de îndepărtare la retragerea sondei, în mm. Punctul EXPECT al acesteia actualizează poziția din motor. |
| `Axes` | Tabloul de rezultate ale sondei, cu elemente `{Axis, Expected, Measures}`: litera axei, coordonata așteptată în mm și indicii măsurătorilor. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Lățimea tăieturii în mm; `control`/`computer`; înălțimi opționale în mm și întârziere în secunde; `auto`/`stated`; sens inversat. Se șterg la ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id-ul conturului pentru pistolet, `outer`/`inner`/`open`, contur părinte opțional și factor de avans. |
| `EdmCondition`, `WireSide` | Id-ul regimului de prelucrare EDM pentru sârmă și comentariul `die`/`punch`. Mișcările sârmei descriu traseul centrului sârmei. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Regimul de prelucrare pentru electroeroziunea cu electrod masiv, pickup în mm, tipul și raza orbitei. Post-procesorul actual pentru electroeroziunea cu electrod masiv refuză o orbită. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Conicitatea în grade, offseturile ghidajului superior în mm sau descrierea împerecherii pe 4 axe. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Conicitate prin cuvânt de unghi: `angle`, `mitre`/`cone`, planul Z programat, unghi cu semn. Acestea înlocuiesc U/V acolo unde este cazul. |

## Variabile globale și funcții ajutătoare din preambul

`currentPosition` este poziția `{X,Y,Z}` dinaintea înregistrării de mișcare curente. `program` conține `{number, numbered, comment}`; `programNumber` este același număr. Numărul implicit este 1; comentariul implicit este gol. `programTools` este un tablou de elemente `{number, name, diameter, kind}` pentru antete. `postOptions` conține opțiunile alese de aplicația gazdă și opțiunile declarate, deja rezolvate. Folosiți `postOptions.Units` (`mm` în mod implicit) pentru unitatea programului. Pentru ieșire în inch, împărțiți lungimile și avansurile la 25.4 și scrieți modul de unitate înainte de mișcare. `machine.units` descrie unitățile proprii ale fișierului mașinii.

`machine` furnizează numele/modelul, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` și `safeRetractZ`. Tipul mașinii și datele EDM sunt incluse când este cazul. O înălțime de retragere necunoscută este null. Nu presupuneți niciodată că Z0 al mașinii este sigur. Ieșirea RTCP necesită suportul geometric al mașinii.

| Funcție ajutătoare | Comportament |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Adaugă la o linie în așteptare. writeWord ignoră null, undefined și șirurile goale. |
| `writeln(s)` | Adaugă text și scrie la ieșire linia nevidă în așteptare. |
| `writeBlock(...parts)` | Scrie la ieșire o linie în așteptare, unește părțile nevide cu spații și emite o frază. |
| `writeAddress(letter, value, dp)` | Adaugă o literă și un număr formatat; ignoră valorile null/undefined. Nu adaugă un spațiu. |
| `writeComment(s)` | Emite paranteze; înlocuiește parantezele incluse și caracterele de control cu spații. |
| `writeBlankLine()`; `linesWritten()` | Emite o linie goală; scrie la ieșire linia în așteptare și returnează numărul de linii de ieșire. |
| `getProperty(k)`; `setProperty(k,v)` | Citește sau modifică obiectul curent de proprietăți. |
| `message(s)` | Adaugă un avertisment. Nu emite text NC și blochează scrierea de către aplicație. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Zecimale fixe, cu zerourile de la final eliminate; implicit 3 zecimale. Numerele nevalide devin `"0"`; validați-le mai întâi. Aceste funcții nu convertesc unități. |
| `formatFeed(v)` | Rotunjește un avans finit pozitiv la un număr întreg; valorile nevalide sau nepozitive devin `"0"`. |
| `setLanguageVersion(v)` | Acceptat și ignorat. |
| `explain(...words)` | Comentariu explicativ sau text gol când Explain este dezactivat. Acceptă și un singur tablou. Post-procesorul trebuie să îl adauge. |
| `rotaryRate(letter)` | Limita de avans a axei rotative a mașinii, cu revenire la limita de deplasare rapidă, în grade/min; 0 când nu este specificată. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Limitează avansul pe baza lungimii liniare în mm și a perechilor `[degrees, degrees/min]`. Modul este `composite` sau `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Returnează `{feed,capped}` sau `{refuse:text}` pentru geometria post-procesată. prev păstrează unghiurile anterioare; step și origine descriu rotunjirea la ieșire. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Recitește avansul rotunjit în mm/min; produce un cuvânt F limitat, rotunjit conservator, sau text gol sub minimul utilizabil. |

Motorul deține bufferul de ieșire `OUT`, linia în așteptare `LINE` și tabloul de avertismente `MESSAGES`. Folosiți funcțiile ajutătoare în loc să modificați direct aceste buffere. Funcția implicită `onComment` reproduce textul. Hook-urile implicite pentru piesă scriu comentarii; funcția implicită `onProbe` scrie toleranța sub formă de comentariu. Aceste funcții implicite nu implementează un alimentator, un transfer între stații sau un protocol de măsurare.

Nu depindeți de timp sau de valori aleatorii. Aceeași intrare trebuie să producă aceeași ieșire. Hook-urile au limite pentru bucle, recursivitate, stivă și ieșire. Depășirea unei limite este o eroare, nu o permisiune de a publica un program parțial.

## Refuzuri: cauză și corectare

Aplicația verifică documentul înainte de a rula un post-procesor. De asemenea, respinge orice avertisment al motorului. La refuz, lasă neschimbat un fișier de ieșire existent. Utilitarul autonom se comportă diferit în privința avertismentelor, după cum este descris mai jos. Mesajele pot include numele operației, al amplasării, al mașinii sau al post-procesorului înaintea textului din acest tabel. Citiți aceste nume pentru a găsi setarea afectată.

| Textul mesajului sau cuvintele distinctive | Cauză și corectare |
|---|---|
| `no operations to post` / `every operation is suppressed` | Creați o operație sau includeți una în program. |
| `fix the tool before posting` | Sculă lipsă sau nepotrivită. Selectați o sculă validă înainte de generare. |
| `no toolpath yet - generate it first` | Generați operația numită în mesaj. |
| `inputs moved since generation - regenerate before posting` | O intrare s-a modificat. Regenerați și verificați operația. |
| `post blocked -` urmat de probleme de verificare | Remediați problema indicată: supraașchiere, coliziune, limită, prinderea piesei, revizuire sau amplasare. Consultați [Citirea unui refuz](@/guide/reference/refusals.md). |
| Nepotrivire între tipul mașinii și post-procesor; `serves` | Selectați un post-procesor pentru tipul real al mașinii. Un post-procesor personalizat trebuie să declare tipurile pe care le implementează. |
| Unitatea programului / `programUnits` | Selectați o unitate de program acceptată sau un post-procesor testat pentru acea unitate. |
| `EndUnits` / `endUnits` | Eliminați schimbarea de unitate cerută la final sau folosiți un post-procesor care o implementează. |
| `Explain G-code is on` | Dezactivați Explain sau implementați o formă de comentariu acceptată. Corectați un commentMax sau un tabel de explicații nevalid. |
| `does not declare coolantModes` | Folosiți Flood sau un post-procesor care citește lichidul de răcire cerut. Un cod de lichid de răcire lipsă la mașină trebuie de asemenea corectat. |
| `does not declare afterModes` | Folosiți Continue, selectați un mod Between setups potrivit sau folosiți un post-procesor care scrie oprirea/revenirea la punctul de referință necesară. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` sau `millSpindleReverse` | Post-procesorul nu poate exprima comportamentul cerut al arborelui principal/filetului. Selectați un post-procesor testat care îl acceptă; nu adăugați doar un indicator. |
| `floatingTapping is not declared` / deplasarea sau capabilitatea de alezare fină | Folosiți un post-procesor care implementează acel ciclu. Pentru alezarea fină, verificați deplasarea laterală generată. Post-procesorul Fanuc scrie `G76` cu `Q` numai când fișierul mașinii declară `spindle.orientation: true` și `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` sau `-Y`, așa cum îl stabilește parametrul nr. 5101 al comenzii CNC), iar deplasarea operației este pe acea direcție. |
| `does not declare tapChipBreak` | Folosiți post-procesorul Fanuc cu opțiunea **Rigid tap M29 before G84** activată sau alegeți ciclul simplu de tarodare cu tarod. Nu adăugați doar indicatorul: comanda CNC trebuie să mențină sincronizate arborele principal și avansul în timp ce tarodul se retrage. |
| `work offset … is not a work offset number` | Setați un offset număr întreg de la 1 la 1000, în limita permisă de post-procesor. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Selectați un offset acceptat de comanda CNC/post-procesor sau folosiți un post-procesor care îl acceptă. |
| `axisInversion` / `probeAxisInversion` / refuz pentru axă inversată | Folosiți un post-procesor testat pentru configurația reală a axelor. Corectați o definiție de axă a mașinii care nu este acceptată. |
| `WcsRotation Control` / `wcsRotation` | Folosiți Bake into XY sau un sistem de control și un post-procesor care acceptă funcția. Rotația din comanda CNC nu se poate combina cu axe inversate. |
| `on a rotated work offset is not supported` | Folosiți o amplasare nerotită pentru comportamentul numit în mesaj: palpare, EDM, filetare, sculă antrenată, axă rotativă sau arce în afara planului XY. |
| `does not define onRadiusCompensation` | Folosiți compensarea calculată de computer sau implementați hook-urile de compensare ale comenzii CNC și mișcări de lead sigure. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` sau `onProbeResult` | Folosiți un post-procesor cu protocolul de palpare protejată necesar. Un avans simplu nu este un înlocuitor sigur. |
| `wireEdm` / `does not serve a sinker EDM` | Selectați post-procesorul EDM corect și furnizați datele mașinii privind regimurile de prelucrare EDM și codurile. |
| Avertisment privind pistoletul/antetul/conturul | Corectați fluxul: un singur antet, id-uri ON/OFF care corespund, nicio deplasare rapidă cât timp pistoletul este aprins și niciun pistolet aprins la finalul secțiunii sau al programului. Implementați ambele hook-uri pentru pistolet. |
| `post blocked - … warning(s)` | Examinați fiecare avertisment, inclusiv WARN din flux și apelurile de mesaje din script. Corectați cauza și rulați din nou post-procesarea. |
| `post engine:` / eroare de script / eroare de analiză | Corectați linia sursă, înregistrarea de intrare, opțiunea sau datele mașinii numite în mesaj. |
| `post output line limit exceeded` / limită de buclă sau de recursivitate | Eliminați expandarea sau recursivitatea necontrolată. Nu folosiți o ieșire parțială. |

Post-procesoarele pot refuza și limite specifice controlerului: turația, retragerea sigură, înălțimea de lucru sigură, avansul ciclului fix, suportul pentru tarodare sau regimul de prelucrare EDM. Folosiți informația numită în mesaj pentru a corecta mașina sau operația. Mențineți refuzul cât timp comportamentul controlerului rămâne neconfirmat.

## Rularea separată a unui post-procesor

Dintr-o copie a codului sursă, compilați numai utilitarul autonom:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Versiunile instalate pot apela direct `post` (`post.exe` pe Windows). Adăugați `--machine path/to/machine.mch` pentru a furniza datele mașinii. Adăugați `--option key=value`, care se poate repeta, pentru opțiunile declarate; utilitarul validează cheia, tipul și intervalul. `--units` acceptă numai `mm` sau `inch`. `--program <n>` setează numărul de program al cuvântului O (de la 1 la 99999), iar `--comment <text>` comentariul programului pe linia cuvântului O. De exemplu, `--option airTest=true` produce un program Haas de test cu așchiere în gol. Cele trei căi poziționale sunt întotdeauna scriptul, fluxul de intrare și programul de ieșire.

Citiți `example.nc`, lista de avertismente și `trace.txt`. Un bloc din urmărire numește înregistrarea de intrare și liniile pe care le-a produs. O înregistrare filtrată indică `(no output)`; blocurile de antet și de final nu au indice de înregistrare. Diagnosticele JavaScript identifică `user.cps` cu poziții în sursă numerotate de la 1.

**Acest utilitar nu rulează poarta de verificare a documentului.** Scrie ieșirea și returnează succes chiar și când motorul raportează avertismente. Există o singură excepție: când `onCommand` a filtrat o înregistrare, utilitarul nu scrie niciun program și returnează eșec. `--allow-swallowed` scrie programul incomplet; o mișcare înghițită rămâne totuși la ultimul punct scris, iar un ciclu înghițit începe totuși de la gaură. Avertismentele merg la stderr sau în `--log` când este furnizat, și în cazul acelui eșec, iar urmărirea este scrisă de asemenea. Un jurnal este scris numai când există avertismente, deci un jurnal vechi poate fi neactualizat; folosiți căi noi la fiecare rulare. Erorile de analiză, de script, de opțiune și de fișier returnează eșec. Utilitarul scrie programul, jurnalul și urmărirea într-un fișier temporar lângă destinație, apoi îl redenumește peste destinație. Dacă o scriere eșuează, eroarea numește fișierul, iar un program care se afla deja la acea cale rămâne cum era: niciun program scris pe jumătate nu este lăsat sub numele lui. Nu trimiteți această ieșire de depanare la o mașină ca program verificat.

## Mic exemplu complet

Acest post-procesor produce o urmărire sub formă de text, nu G-code executabil. Refuză în mod deliberat alte tipuri de mișcare, astfel încât o înregistrare neacceptată să rămână vizibilă. Salvați-l ca `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Salvați acesta ca `example.cnc` și rulați comanda de mai sus:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Ieșirea constă exact din aceste patru linii, fiecare încheiată cu un caracter de linie nouă:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
