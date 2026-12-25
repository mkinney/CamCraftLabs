+++
title = "Tăiere cu plasmă"
description = "Operația Plasma Profile: lățimea tăieturii, direcția de tăietură, mișcările lead, găurile mici, mașina de tăiat cu plasmă și post-procesorul necesare, precum și refuzurile pe care le veți întâlni cel mai probabil."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină este referința pentru **Plasma Profile** și **Center Punch** din grupul **Plasma** de pe panglica [operațiilor](@/guide/operations/_index.md). Pentru filele propriu-zise și pentru ce selectează un clic, consultați pagina respectivă; pentru ce înseamnă în general un refuz, consultați [Citirea unui refuz](@/guide/reference/refusals.md).

Lungimile sunt în mm (inch într-un document în inch), avansurile în mm/min (in/min).

Albastrul arată deplasarea sculei în operație; portocaliul întrerupt arată apropierea și retragerea; griul arată piesa de prelucrat. Aceste scheme nu sunt trasee NC generate și nu sunt la scară.

## Mașina, scula și post-procesorul

**O masă de plasmă.** Plasma Profile are nevoie de o amplasare a cărei mașină este o masă de plasmă, cum ar fi **Tormach 1300PL**, inclusă în program; o mașină de frezat, un strung sau o mașină de strunjire-frezare (cu scule antrenate) este refuzată ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first") (o operație Plasma Profile este o lucrare de tăiere cu plasmă; mașina amplasării este alta, deci montați mai întâi o masă de plasmă). La rândul ei, o masă de plasmă nu acceptă alte tipuri de operații ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)") (mașina amplasării este o masă de plasmă, care execută numai operații cu plasmă).

**Un pistolet.** Scula este un pistolet cu plasmă, iar diametrul său este lățimea tăieturii (kerf). Orice altceva este refuzat ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width") (un profil cu plasmă montează un pistolet cu plasmă, nu altă sculă; diametrul lui este lățimea tăieturii); un pistolet nu are turație declarată ("a plasma torch turns no spindle - its rpm must be 0 ...") (un pistolet cu plasmă nu rotește niciun arbore principal, deci turația lui trebuie să fie zero).

**Un post-procesor pentru plasmă.** Post-procesorul **Tormach PathPilot Plasma** deservește mesele de plasmă, și numai pe acestea. Verificarea mașinii evaluează cursa X/Y și avansul în raport cu masa mașinii și refuză un cuvânt pentru arborele principal, o mișcare înclinată sau rotită ori mai multe scule decât poate avea masa mașinii. Z este dispozitivul de ridicare a pistoletului: comanda numerică stabilește înălțimea de perforare și de tăiere, deci adâncimea de tăietură și cursa Z nu sunt evaluate, iar simularea 3D a semifabricatului nu rulează pentru un pistolet. În schimb, tăietura străpunsă este evaluată de legile plasmei la poarta post-procesorului (mai jos).

## Plasma Profile

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Vedere de sus a cursei pistoletului dintr-un punct de perforare de-a lungul lead-ului și al profilului exterior al plăcii.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile primește un punct de start și un punct de ieșire. Perforarea are loc la mișcarea de apropiere care ajunge în punctul de start. Mișcarea de îndepărtare și oprirea pistoletului au loc în punctul de ieșire. O selecție pentru care o lege a plasmei nu poate fi respectată este refuzată, cu un mesaj care o numește.

<a id="stored-torch-recipes"></a>

### Rețete de pistolet memorate

Un pistolet cu plasmă poate memora rețete cu date de tăiere în funcție de material și de grosimea exactă a plăcii. Fiecare rețetă indică avansul de tăiere și lățimea tăieturii (kerf). Ea mai poate conține înălțimile de tăiere, de perforare și de transfer, întârzierea la perforare, procentul și temporizarea pentru saltul peste baltă (puddle jump), amperajul, tensiunea arcului, capacitatea de perforare și un indicator de pornire de pe margine. Valorile opționale lăsate goale înseamnă tabelul propriu al controlerului; nu sunt furnizate și nu sunt deduse valori din diagrame de tăiere.

Rețetele se introduc printr-un proiect, o bibliotecă de scule sau o definiție de sculă MCP. Editorul de scule le păstrează, dar nu are încă un editor de rețete. **Rețetele memorate nu stabilesc încă parametrii operațiilor, traseele de sculă sau codul generat de post-procesor.** Continuați să setați explicit operația sau tabelul controlerului.

O rețetă greșită este refuzată, cu un mesaj care indică numele sculei. Grosimea, lățimea tăieturii (kerf) și avansul trebuie să fie pozitive. Intrările duplicate pentru aceeași combinație de material și grosime sunt refuzate. O placă mai groasă decât capacitatea de perforare indicată necesită o pornire de pe margine. Materialul singur nu selectează niciodată o rețetă de grosime și nu se folosește nicio grosime apropiată.

### Setările operației

**Pentru:** decuparea pieselor din placă plană: câte o tăietură străpunsă pe fiecare contur, cu lățimea tăieturii (kerf) compensată spre partea de deșeu, lead-uri în arc, găurile înaintea conturului exterior care eliberează piesa și o tăiere mai lentă, cu perforare în centru, pentru găurile mici.

**Selecții:** contururile închise și traseele deschise de tăiat, în fila Geometry. Fără selecții, se taie silueta străpunsă a modelului. Un contur închis se taie cu lățimea tăieturii (kerf) pe partea de deșeu; un traseu deschis se taie pe linia lui de axă, fără parte pentru kerf și fără lead-uri.

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Lățimea tăieturii | Pistolet: diametrul pistoletului |
| Geometrie | Compensare | În calculator (traseu cu offset); sau În comanda CNC (G41/G42) |
| Geometrie | Direcție | Exterior CW, găuri CCW; sau Inversat: exterior CCW, găuri CW |
| Înălțimi | Înălțime de lucru sigură (pistolet oprit) | 25 deasupra feței superioare a semifabricatului |
| Înălțimi | Partea de sus a plăcii / Partea de jos a plăcii | partea de sus a modelului / partea de jos a modelului |
| Înălțimi | Înălțime de perforare / Înălțime de tăietură | Controler (gol) |
| Treceri | Gaură mică sub | 32 |
| Treceri | Avans pentru găuri mici | 65 % |
| Treceri | Supraardere | 0 |
| Treceri | Susținere cu file | dezactivat |
| Apropiere / Îndepărtare | Lungimea de apropiere / Lungimea de îndepărtare | 5 / 3 |
| Avansuri | Avans de tăietură / Întârziere la perforare | AutoFS (gol: tabelul de materiale al controlerului) |

**Lățimea tăieturii (kerf).** Traseul este cel al centrului pistoletului: fiecare mișcare cu arcul aprins se află la jumătate din lățimea tăieturii față de piesă, pe partea de deșeu. **In control** face ca post-procesorul să scoată conturul piesei cu G41/G42 și lasă comanda numerică să îl compenseze; sunt necesare lead-uri drepte cu lungimea cel puțin egală cu raza kerf.

**Sens.** Implicit, contururile exterioare se parcurg în sens orar, iar găurile în sens antiorar, astfel încât muchia perpendiculară lăsată de arc rămâne pe piesă, iar muchia înclinată pe deșeu. **Reversed** le inversează pe amândouă, iar traseul indică acest lucru.

**Lead-uri.** Arce pe partea de deșeu. Un lead care nu are loc lângă piesă este scurtat, iar traseul îl numește ("lead-in shortened to ... mm - the stated ... mm found no room beside the part") (mișcarea de apropiere a fost scurtată, deoarece lungimea indicată nu are loc lângă piesă). Spațiul este verificat de-a lungul întregului lead, coardă cu coardă, astfel încât o piesă vecină subțire aflată între două puncte ale lead-ului nu este traversată niciodată: lead-ul este scurtat sau, când nicio lungime nu încape, este refuzat cu un mesaj care îl numește. Aceeași verificare se aplică lead-urilor pentru tăierea cu jet de apă și cu laser, mișcării de apropiere pentru găuri mici și liniei de perforare.

**Găuri mici.** O gaură cu diametrul sub **Small hole below** sau sub 1.5x grosimea plăcii are lead-ul de intrare pornit din apropierea centrului, nu are mișcare de îndepărtare (în schimb, **Overburn** trece dincolo de start) și se taie la **Small hole feed** din avansul de tăietură.

**File.** **Hold with tabs** lasă întreruperi netăiate cu lățimea **Tab width** care țin piesa în placă, astfel încât ea să nu se poată ridica înclinat în pistolet. **Automatic tabs** așază un număr de file, sau câte o filă la fiecare distanță dată, uniform în jurul fiecărui contur exterior, departe de colțurile ascuțite. Când se dă o distanță, nicio tăietură dintre două file nu este mai lungă decât distanța: dacă o filă trebuie mutată de pe un colț, CamCraft adaugă încă o filă. O poziție de filă ține conturul cel mai apropiat de X, Y ale ei. O suprascriere de contur dă conturului cel mai apropiat de punctul ei propriile file automate sau niciuna. Un contur cu file se taie pe porțiuni: pistoletul se stinge la fiecare filă și se reaprinde după ea, cu lead-uri drepte. O filă pe o gaură mică sau pe un contur cu punct de start ori de ieșire este refuzată, cu un mesaj care o numește. Fiecare porțiune preia lungimile lead-urilor conturului său, inclusiv suprascrierea lead-urilor; un stil de lead care ar trece peste filă este așezat perpendicular pe tăietură. La pornirea de pe margine, fiecare porțiune pornește separat din afara marginii plăcii, iar o porțiune la care nu ajunge niciun traseu drept de la marginea plăcii este refuzată, cu un mesaj care o numește.

**Suprimarea unei file automate.** Rândurile pentru file din fila Passes afișează **Suppress an automatic tab** cât timp un contur are file automate. Dați un punct: fila automată al cărei mijloc al întreruperii se află cel mai aproape de acel punct, în limita lățimii filei plus raza kerf, este omisă, iar celelalte file își păstrează locurile. **Remove suppressed tab** elimină din nou punctul. Un punct care nu indică nicio filă automată, două puncte care indică aceeași filă, un punct care nu este finit și o suprimare la o operație fără file automate sunt refuzate, cu un mesaj care le numește. Comanda MCP `edit_operation` setează lista cu `{"tabs": {"suppress": [[x, y]]}}` și o golește cu o listă goală.

**Mutarea filelor automate.** **Automatic tabs start offset** (fila Passes, afișat cât timp un contur are file automate) mută prima filă automată a fiecărui contur cu această distanță de-a lungul tăieturii sale, în sens antiorar, de la mijlocul celei mai lungi muchii a conturului. Celelalte file urmează cu același pas, iar numărul lor nu se schimbă. Offsetul se continuă circular în jurul conturului, iar fiecare filă se mută în continuare de pe un colț ascuțit sau de pe o filă manuală, ca înainte. 0 (valoarea implicită) așază filele acolo unde erau dintotdeauna. O valoare care nu este un număr, o valoare negativă, o valoare de peste 100000 mm și un offset fără file automate sunt refuzate, cu un mesaj care le numește. Comanda MCP `edit_operation` îl setează cu `{"tabs": {"start_offset": 10}}`.

**Bucle la colțuri și supratăiere.** Fiecare colț exterior care schimbă direcția tăieturii cu un unghi dat sau mai mare poate primi o buclă în deșeu, în formă de triunghi sau de arc: tăietura continuă drept dincolo de colț, se întoarce în deșeu și revine pe muchia următoare, astfel încât pistoletul să nu încetinească și să nu facă o temporizare pe piesă în colț. **Supratăierea** continuă tăierea fiecărui contur închis dincolo de punctul său de start; mișcarea de îndepărtare pleacă de la capătul supratăierii. Ambele se setează prin MCP (`corner_loops` cu `min_angle`, `size` și `shape`, respectiv `overcut` în mm); fila Passes nu le afișează. Fiecare buclă este verificată față de piesă și de vecinele ei, mărite cu raza kerf. O buclă care nu are loc este scurtată (patru încercări în total, prima cu dimensiunea indicată), iar notele traseului menționează acest lucru; dacă nicio încercare nu încape, operația este refuzată, cu un mesaj care o numește. Nota traseului indică distanța cea mai mare până la care se întind buclele realizate: verificați-o față de marginea plăcii și de bride. Ambele sunt refuzate cu compensarea **In control**. Un contur cu file nu primește nicio buclă și nicio supratăiere, iar o gaură mică nu primește buclă (o gaură mică păstrează **Overburn**). Un punct de ieșire la plasmă trebuie să se afle la capătul supratăierii sau dincolo de el.

**Reguli de traseu și puncte de acțiune.** Rândurile din fila Passes și din fila Lead in / Lead out afișează și editează regulile care modifică avansul de-a lungul tăieturii. Fiecare regulă este un rând cu comutator; rândurile ei apar numai cât timp este activată, iar un factor de avans este afișat ca procent din avansul de tăietură.

- **Lock THC on small holes** blochează sistemul de control al înălțimii pistoletului la găurile mici.
- **Corner rule:** la un colț sub **Corner under angle**, tăierea se face cu avansul **Corner feed**, de la **Corner before** înaintea colțului până la **Corner after** după el, cu o blocare opțională **Corner THC lock**. **Corner dwell** (dezactivat implicit) ține pe loc pistoletul aprins la fiecare astfel de colț pentru durata **Corner dwell time**, între 0.001 și 60 s. Post-procesorul de plasmă Tormach PathPilot scrie acolo `G4 P<seconds>`; un post-procesor care nu poate scrie o temporizare o refuză și o numește în mesaj. O temporizare la colț nu se combină cu buclele de colț.
- **Cut end rule:** ultima porțiune **Cut end distance** a unei tăieturi se execută cu avansul **Cut end feed**, cu o blocare opțională.
- **Lead-in rule** (fila Lead in / Lead out): apropierea se execută cu **Lead-in feed**, cu o blocare opțională.
- **Action points:** **Add action point** adaugă un punct (X, Y), o lungime, un factor de avans, o blocare THC și un nume de semnal opțional (A-Z, 0-9, `_`). Punctul acționează asupra porțiunii de tăietură celei mai apropiate de poziția sa, pe lungimea sa. Se păstrează cel mult 256 de puncte; **Remove action point** șterge unul.

Regulile necesită compensarea lățimii tăieturii calculată de computer, nu G41/G42. Apply le aplică drept o singură modificare care poate fi anulată.

**Înălțimi și avansuri.** O singură tăietură străpunsă la partea de sus a plăcii; nu există trepte de adâncime. Înălțimile, avansul și întârzierea de perforare lăsate necompletate rămân în seama controlerului (AutoFS); o valoare specificată trebuie să fie pozitivă ("a stated feed must be positive - leave it blank for the controller's" (un avans specificat trebuie să fie pozitiv - lăsați-l necompletat pentru cel al controlerului)).

**Legile plasmei.** Generarea refuză orice mișcare cu arcul aprins a cărei tăietură ar ajunge în piesă și orice muchie la care tăietura nu va avea niciodată capacitatea de a ajunge. La poarta post-procesorului, ordinea de tăiere și încrucișarea tăieturilor duc la refuz; o încrucișare de kerf (lățimea tăieturii) și un tip-up dau avertismente, numite pe linie:

- "contour C...: move ... would carry the kerf into the part near X... Y... (conturul C...: mișcarea ... ar duce tăietura în piesă lângă X... Y...)
  - refused"; (refuzat)
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf"; (conturul C...: pistoletul nu ajunge niciodată la o distanță de o lățime de tăietură față de muchia piesei lângă X... Y... - un canal, o crestătură sau un canal de pană mai îngust decât lățimea tăieturii (... mm) este trecut peste de offset, nu este tăiat; lărgiți-l peste lățimea tăieturii sau folosiți o tăietură mai îngustă);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed"; (ordinea de tăiere: conturul C... este tăiat după conturul C..., care îl înconjoară - o gaură tăiată după conturul său exterior (sau o insulă după gaura sa) produce o tăietură într-o piesă deja eliberată);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut"; (încrucișare de tăieturi: tăietura conturului C... o încrucișează pe cea a conturului C... - kerful trece printr-o piesă deja tăiată);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf". (încrucișare de kerf: conturul C... ajunge la o distanță de o lățime de tăietură față de tăietura conturului C... - sistemul de control al înălțimii pistoletului poate coborî brusc în tăietura deschisă).

Cele două avertismente nu blochează post-procesorul. Verify listează fiecare dintre ele drept o constatare de tipul `plasma_kerf_crossing` sau `plasma_tip_up`, cu `blocks_post: false`. Același text apare în avertismentele operației. Citiți-le înainte de post-procesare: un rezultat de verificare curat nu înseamnă că nu există avertismente de plasmă.

**Refuzuri frecvente:** "plasma profile: no contour to cut" (profil cu plasmă: niciun contur de tăiat); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (conturul selectat ... se intersectează cu el însuși - un traseu de tăiere nu își poate încrucișa propria tăietură); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (conturul selectat ... nu are arie (un inel de lungime zero sau coliniar) - nu există nimic în jurul căruia să se taie); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (compensarea în Comandă CNC necesită o apropiere dreaptă de cel puțin raza tăieturii (... mm) - Comandă CNC construiește offsetul pe parcursul ei; apropierea este de ... mm); "the clearance plane (...) must stand above the cut plane (...)" (planul înălțimii de lucru sigure (...) trebuie să fie deasupra planului de tăiere (...)); "plasma profile: the plate's bottom (...) stands above its top (...)" (profil cu plasmă: partea de jos a plăcii (...) este deasupra părții de sus (...)).

## Center Punch

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Vedere de sus a capului în centrul fiecărui cerc mic, cu câte un marcaj în fiecare centru și niciun marcaj în cercul mare.](../../../operation-paths.svg#CenterPunch)

Center Punch marchează centrul fiecărei găuri care este prea mică pentru o perforare curată. Ulterior, un burghiu urmează marcajul. Operația nu execută nicio tăietură.

- **Geometry.** Selectați cercurile sau folosiți modelul: fiecare cerc închis din conturul modelului este un candidat. **Minimum diameter** și **Maximum diameter** definesc un interval. Un cerc cu diametrul în interval primește un marcaj în centru. Celelalte cercuri și celelalte contururi nu primesc niciun marcaj. Dacă niciun cerc nu se află în interval, operația este refuzată și numită în mesaj.
- **Dwell.** Durata de temporizare a fiecărui marcaj, de la 0.001 s până la 60 s.
- **Mark with.** **Torch** aprinde pistoletul pe durata temporizării: post-procesorul scrie `M200`, `M209 P<dwell>`, `G15`, `G16` și `M205`, fără nicio mișcare de tăiere. **Marking head** folosește al doilea cap al mașinii. Fișierul mașinii declară acel cap (consultați [Mașini](../../check-and-post/machines/)). Post-procesorul trimite pistoletul la marcaj minus offsetul capului și scrie codul de pornire al capului, `G4 P<dwell>` și codul său de oprire. Pistoletul nu se aprinde.

Puneți Center Punch înaintea tăieturilor din amplasarea sa. Programul este post-procesat în ordinea din arbore. Un Center Punch aflat după un Plasma Profile este refuzat și numit în mesaj la poarta post-procesorului: tăietura a eliberat piesa, așa că un marcaj ulterior nu este sigur.

Verificarea mașinii evaluează unde ajunge pistoletul la fiecare marcaj, cu offsetul capului aplicat. Un marcaj care duce pistoletul în afara cursei X sau Y este refuzat și numit în mesaj. Un cap de marcare pe care fișierul mașinii nu îl declară este, de asemenea, refuzat și numit în mesaj.

Amplasările pentru jet de apă și laser nu au încă această operație.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
