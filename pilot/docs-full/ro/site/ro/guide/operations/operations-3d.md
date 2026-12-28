+++
title = "Operații de frezare 3D"
description = "Câte o secțiune pentru fiecare tip de frezare 3D: la ce folosește, setările și valorile implicite principale, ce selectează și refuzurile pe care le veți întâlni cel mai probabil."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină este referința pentru tipurile din grupul **Milling 3D** al panglicii [operații](@/guide/operations/_index.md): 3D Pocket, 3D Finish (finisare) și Deburr (debavurare). Pentru filele propriu-zise și ce selectează un clic, consultați acea pagină; pentru ce înseamnă un refuz în general, consultați [Citirea unui refuz](@/guide/reference/refusals.md).

Lungimile sunt în mm (inch într-un document în inch), iar avansurile în mm/min (in/min). Valorile implicite de mai jos sunt cele cu care pornește o operație nou creată: avans 1200, avans de pătrundere 300, frezare în sensul avansului activată, înălțime de lucru sigură 25 deasupra părții superioare a semifabricatului, partea de sus la partea superioară a modelului, partea de jos la partea inferioară a modelului, adâncime de așchiere 5 și pas lateral 3. O operație căreia i s-a schimbat tipul păstrează numerele pe care le avea deja. O operație 3D Pocket nouă, creată cu o sculă, își dimensionează elicea de intrare la 0.4 x raza sculei, rotunjită la 0.01 mm și limitată la raza sculei. Fără o sculă, raza inițială a elicei este 1.

Cele trei tipuri lucrează pornind de la modelul însuși: zona în care lucrează este umbra modelului văzută de sus, iar nivelurile, suprafețele și muchiile provin din fațetele modelului. Debavurarea (Deburr) își poate restrânge setul de muchii cu chain-uri selectate, după cum este descris mai jos. 3D Pocket și 3D Finish (finisare) preiau setările de limitare (Boundary) din fila Geometry (încadrare, offset, limitări suplimentare) pentru a lucra o zonă mai mică; **3D Pocket** acceptă și fețe ale suprafețelor și muchii protejate cu **Do not touch** (menținând canalele elicoidale, coada și portscula departe de acestea la fiecare așchiere, intrare, ridicare pe înveliș, trecere pentru adaosul rămas și legătură în deplasare rapidă, la distanța configurată **Clearance** (distanța de siguranță) plus **Stock to leave**; fețele și muchiile protejate sunt evidențiate în fereastra de vizualizare cât timp sunt selectate). Deburr nu are nicio zonă de delimitat.

**Modificare incompatibilă a fișierului:** protecția Do not touch folosește versiunea 73 a formatului de proiect. Versiunile programului care citesc numai versiunea 72 sau mai veche refuză fișierul mai nou în loc să renunțe la protecție. Proiectele mai vechi se încarcă cu protecția goală. Păstrați o copie mai veche când aveți nevoie de o versiune mai veche a programului.

Într-o amplasare de frezare aliniată cu piesa, **3D Pocket**, **3D Adaptive** și **3D Finish** citesc modelul, înălțimile și setările de zonă în sistemul de coordonate al acelei amplasări. Acolo sunt acceptate fețele suprafețelor sursă selectate și setările de limitare (Boundary). Aceasta nu activează înclinarea planului de operație sau alte tipuri neverificate; acestea primesc în continuare refuzuri în care sunt numite. Consultați [Amplasări](@/guide/set-up/setups.md).

Fiecare tip își verifică scula: 3D Pocket așchiază cu o freză-deget cu capăt plat, cu o freză sferică sau cu o freză toroidală, 3D Finish (finisare) cu o freză sferică (sau, numai în modelul Waterline, cu o freză-deget cu capăt plat ori cu o freză toroidală), iar Deburr (debavurare) cu o freză de teșit. O sculă nepotrivită este refuzată, iar mesajul o numește ("'<tool>' is a <kind>; a <operation> operation cuts with a ..." (scula numită este de un anumit tip; o operație de tipul indicat așchiază cu altă sculă)), iar un document fără nicio sculă potrivită primește indicația de a adăuga una în biblioteca de scule.

Albastrul arată deplasarea sculei în operație; portocaliul întrerupt arată apropierea și retragerea; griul arată piesa de prelucrat. Aceste scheme nu sunt trasee NC generate și nu sunt la scară.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Exemple**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Vedere a trecerilor de degroșare la niveluri succesive în jurul unui model 3D.](../../../operation-paths.svg#Pocket3D)

**Pentru:** degroșarea unei piese 3D nivel cu nivel, de la Top Z în jos până la Bottom Z. La fiecare nivel, scula curăță în jurul materialului care se ridică deasupra acestuia, astfel încât nivelurile urmează forma modelului, nu un singur fund plat. Alegeți-o în locul operației 2D Pocket când piesa are o formă 3D și lăsați adaos pe semifabricat pentru a fi preluat de o operație 3D Finish (finisare).

**Selecții:** nu este necesară niciuna; face degroșarea în jurul întregului model. Operațiile aflate înaintea ei în program contează: așchiază numai acolo unde materialul lăsat de ele este încă prezent.

Un traseu de degroșare pe întregul model curăță până la conturul semifabricatului, inclusiv materialul aflat mult în afara siluetei modelului. La o crestătură deschisă lateral, traseul trece dincolo de marginea deschisă, pentru a nu lăsa o creastă de mărimea razei sculei. Celelalte piese rămân protejate; un traseu care așchiază una dintre ele produce un avertisment și nu poate fi trecut prin post-procesor. Zonele selectate și cele controlate prin limitare (Boundary) își păstrează limitele declarate. **3D Adaptive** folosește același traseu de degroșare, cu strategia sa adaptivă.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Adâncime de așchiere | 5 |
| Înălțimi | Salt sub înălțimea de lucru sigură (Z de retragere) | dezactivat: fiecare legătură urcă la înălțimea de lucru sigură (Clearance Z) |
| Treceri | Pas lateral | 3 |
| Treceri | Adaos de prelucrare de lăsat | 0 |
| Treceri | Strategie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Treceri | Trecerea începe la | Auto (Inside, Outside: citite de Waterline, Offset rings și nivelurile de revenire ale Adaptive) |
| Treceri | Optimal load (% din D) | aproximativ 14.6 (folosită de Adaptive și Offset rings) |
| Treceri | Metodă (numai Adaptive) | Spiral (Trochoidal) |
| Treceri | Învelișuri offset | dezactivat |
| Treceri | Degroșare de rest | dezactivat |
| Treceri | Optimizarea avansului | dezactivat |
| Apropiere / Îndepărtare | Intrare | Elice, cu raza dimensionată după sculă (1 fără sculă); sunt disponibile și pătrunderea, rampa și arcul |
| Apropiere / Îndepărtare | Între treceri / Între niveluri | Rămâne jos / Plan la înălțimea de lucru sigură |

Adaptive planifică fiecare nivel la o sarcină constantă; un nivel pe care planificatorul său îl refuză este așchiat cu Offset rings, iar traseul precizează acest lucru. Un astfel de nivel își începe inelele acolo unde indică opțiunea pentru începutul trecerii, **Pass starts at** (Inside sau Outside); cu Auto păstrează ordinea Offset rings, iar o notă a traseului numește latura. La Adaptive, **Method** alege Spiral sau Trochoidal. Trochoidal curăță fiecare nivel cu bucle care rămân în interiorul zonei acelui nivel. Buclele intră prin propria elice de alezare și fac legătura peste planul de retragere, astfel încât setările de intrare și de legătură nu sunt citite la un nivel trohoidal. Un nivel pe care buclele nu îl pot așchia este așchiat după planul Spiral, iar traseul îi numește Z-ul. Învelișurile offset și degroșarea de rest păstrează Offset rings. **Offset shells** permite inelelor să urmeze suprafața modelului între niveluri, astfel încât un perete abrupt este așchiat ca într-un traseu waterline, nu în trepte. **Rest roughing** adaugă o serie finală de trepte, la jumătate de pas, pentru ceea ce nivelurile lasă în picioare. **Feed optimization** reduce avansul sub cel programat la așchierile mai grele (nu îl crește niciodată peste acesta).

**Cel mai mare pas radial.** Un pas radial mai lat decât curăță vârful sculei lasă creste între rândurile din Zigzag și Auto sau o coloană neașchiată în mijlocul inelelor din Waterline. Astfel, limita depinde de vârf, iar inelele acceptă jumătate din pasul radial al rândurilor:

| Instrument | Zigzag și Auto | Waterline |
|---|---|---|
| Freză-deget cu capăt drept | diametrul | jumătate din diametru |
| Freză toroidală | porțiunea plată (diametrul minus două raze la colț) sau 0.6 din diametru, valoarea mai mare | jumătate din aceasta |
| Freză sferică | 0.6 din diametru | 0.3 din diametru |
| Freză cu plăcuțe indexabile cu unghi de atac sub 90 de grade | porțiunea plată de la vârf: 48.4 mm pentru freza pentru suprafață frontală de 45 de grade, deși diametrul ei declarat este de 60 mm | jumătate din porțiunea plată de la vârf: 24.2 mm |

O freză sferică sau o freză toroidală cu o rază de colț mare lasă, la limita ei, creste de cel mult o zecime din diametru.

Un pas radial mai lat este refuzat, iar mesajul îl numește ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (pasul radial lasă fâșii la care scula nu are capacitatea de a ajunge)). Rotary Offset și Multi-Axis Rough au aceleași limite.

Când **3D Adaptive** revine la Offset rings, emite un avertisment **Adaptive fell back to Offset rings**, care numără câte unul pentru fiecare nivel (și zonă) de revenire. Starea din pagina operației enumeră sub avertisment fiecare notă de revenire: notele numesc fiecare zonă și motivul pentru care planificatorul adaptiv nu a putut-o așchia. De exemplu, un înveliș offset păstrează Offset rings deoarece revenirile ridicate ale planului adaptiv sunt verificate pe un plan. Avertismentul de revenire este consultativ: **post-procesarea nu este reținută**, deoarece inelele sunt în continuare supuse verificării. Un avertisment de coliziune sau de supraașchiere (gouge) blochează în continuare post-procesarea. Pentru a schimba planul, inspectați zona numită și ajustați strategia sau parametrii acesteia, apoi regenerați.

**Legăturile de lângă semifabricatul rămas.** Acolo unde o operație anterioară a lăsat semifabricat pe un perete (de exemplu un adaos de lăsat sau o sculă prea lată pentru un colț), o legătură care coboară lângă acel perete nu trece prin el cu deplasare rapidă. Ea coboară cu deplasare rapidă până imediat deasupra semifabricatului rămas și continuă cu avansul de pătrundere, pe aceeași linie. La o sculă sferică sau bull-nose, se ia în calcul și colțul sculei: o deplasare rapidă al cărei colț rotunjit ar mătura semifabricatul rămas lângă perete se execută în același mod, cu avans. Notele traseului precizează acest lucru, iar Verify refuză o deplasare rapidă printr-un astfel de semifabricat care a rămas într-un program și o numește în mesaj.

**Refuzuri frecvente:** "nothing to cut: the model fills the pocket at every level" (nimic de așchiat: modelul umple buzunarul la fiecare nivel); "nothing left to cut - the operations ahead in the program already machined this area" (nu a mai rămas nimic pentru așchiere: operațiile anterioare din program au prelucrat deja această zonă); "helix radius must be positive and at most the tool radius" (raza elicei trebuie să fie pozitivă și cel mult egală cu raza sculei); "optimal load must be in (0, 50] % of the tool diameter" (încărcarea optimă trebuie să fie în intervalul permis, ca procent din diametrul sculei); "retract plane sits inside the material" (planul de retragere se află în interiorul materialului).

Când rămâne spațiu, dar freza nu încape, mesajul de refuz indică diametrul sculei și adaosul de lăsat. Folosiți o sculă mai mică sau reduceți adaosul de prelucrare numai dacă lucrarea permite acest lucru. Situația diferă de cea a unui model care umple fiecare nivel, unde nu există nicio zonă de degajat.

Înainte de a genera un 3D Pocket vertical, CamCraft verifică dacă o coadă sau o portsculă mai lată ar ajunge la material la **Bottom of Part Z**. Și contactul este refuzat. Mesajul indică scula și zona cozii sau a portsculei: ridicați Bottom of Part Z sau folosiți o sculă cu o capacitate de a ajunge mai mare. Această verificare conservativă a adâncimii nu ține cont de spațiul lateral sau de materialul îndepărtat anterior, astfel încât o lucrare adâncă poate fi refuzată chiar și acolo unde pare să existe distanță liberă laterală.

3D Pocket primește un punct de start și un punct de ieșire. Fiecare nivel coboară pe primul său inel, în punctul cel mai apropiat de punctul de start. Rândurile în zigzag pornesc de la capătul lor mai apropiat. Operația se încheie pe ultimul inel, în punctul cel mai apropiat de punctul de ieșire. O alegere imposibilă este refuzată, iar mesajul o numește. Adaptive și degroșarea de rest (Rest roughing) refuză punctele alese și le numesc în mesaj.

Un nivel rotund în Adaptive primește spirala scurtă. Zgomotul de rotunjire al offsetului din contur nu mai produce un plan de trei ori prea lung.

O operație de rest (3D Pocket, Multi-Axis Rough, 2D Pocket de rest sau 2D Adaptive) simulează operațiile anterioare în propria sarcină de fundal. Interfața grafică (GUI) și apelurile MCP rămân receptive în timp ce operația este pregătită.

Când o trecere se reia în interiorul unui nivel după un salt peste Retract Z sau Clearance Z (de exemplu, de cealaltă parte a unei insule), CamCraft verifică dacă o mișcare de așchiere dreaptă anterioară, la această adâncime sau mai jos, a trecut deja peste punctul de reluare, pentru a dovedi că întregul disc al sculei este liber (arcele nu dovedesc că întregul disc este liber). Dacă nu se dovedește că întregul disc este liber și **Entry** nu este **Plunge**, CamCraft încearcă în ordine următoarele coborâri, fără a traversa o mișcare anterioară și fără pătrundere în material plin: **Entry** proprie a operației (**Helix**, **Ramp** sau **Arc**) din planul de așchiere de deasupra; o rampă în zigzag de-a lungul trecerii (nota `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); sau o pătrundere dreaptă (nota `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Când **Entry** este **Plunge** cu o sculă care taie la centru sau când se dovedește că întregul disc este liber, reluarea se face prin pătrundere, fără notă.

Dacă scula are opțiunea **Centre cutting** dezactivată, la reluarea unei treceri în interiorul unui nivel se verifică și dacă mișcările de așchiere anterioare, la această adâncime sau mai jos, au degajat miezul sculei (la o distanță de axa de reluare de cel mult jumătate din raza sculei sau un sfert din diametrul sculei). Când miezul este încă în material plin, CamCraft încearcă un **Helix** sau o rampă în zigzag de-a lungul primei tăieturi și, dacă niciuna nu încape, refuză operația și o numește în mesaj (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Când tăieturile anterioare au degajat miezul, CamCraft încearcă totuși mai întâi un **Helix** sau un **Ramp** curat; dacă niciuna dintre variante nu încape, nu refuză operația și face pătrunderea peste miezul degajat, cu nota `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Fețele suprafeței selectate limitează degajarea.** Un 3D Pocket cu o selecție de fețe ale suprafeței degajează numai amprenta fețelor suprafeței selectate, determinată așa cum o determină 3D Finish și decupată la regiunea de prelucrare. O selecție care nu poate limita degajarea este refuzată, iar mesajul o numește; ea nu este interpretată ca întregul model: nicio față a suprafeței, un perete văzut din muchie de-a lungul axei sculei, selecții pe mai multe modele sau o amprentă în afara zonei de prelucrare. Un 3D Pocket fără selecții sau cu întreaga entitate selectată degajează întregul model. La un buzunar deschis spre muchia piesei, tăietura trece dincolo de muchia deschisă, ca în 2D Pocket; o crestătură mai îngustă decât scula este refuzată, iar mesajul o numește.

**O sculă care nu taie la centru (o freză frontală).** CamCraft intră în fiecare nivel în această ordine: din zona de așchiere în gol, în afara piesei, apoi cu un avans lateral spre interior; altfel cu o rampă; niciodată cu o pătrundere în metal. Pentru orice astfel de sculă, un 3D Pocket pe întregul model intră în fiecare nivel printr-o pătrundere cu așchiere în gol, în afara semifabricatului, la planurile Adaptive, precum și la Offset rings și Waterline pornite din **Outside**. **Stock to leave** lărgește această bandă de așchiere în gol, astfel încât intrarea într-un nivel se face tot din gol și atunci când se lasă adaos de semifabricat. În interiorul unui nivel, o reluare a trecerii după o ridicare coboară mai întâi la cel mai apropiat capăt, aflat la cel mult un diametru de sculă, al unei tăieturi drepte anterioare, unde discul este deja degajat, și avansează de acolo; unde nu se dovedește existența unui astfel de capăt, rămâne valabilă regula de intrare de mai sus. O legătură de îmbinare sau de reluare nu traversează niciodată un avans deja executat la adâncimea nivelului. Scula poate face pătrunderea și acolo unde operațiile anterioare din program (sau etapa de rest a operației însăși, în trecerea ei grosieră) au degajat tot ce se află sub discul ei, astfel încât o freză frontală care face finisarea după o degroșare pătrunde direct acolo unde degroșarea a îndepărtat semifabricatul, în loc să coboare în rampă de sus.

La nivelurile Offset rings și Waterline pornite din **Outside**, într-un inel la care ajunge zona de așchiere în gol de lângă semifabricat se intră din lateral: scula coboară în gol, lângă semifabricat, și intră cu un lead drept de la cea mai apropiată muchie a semifabricatului, în loc de o rampă sau o elice. Lead-ul este folosit numai acolo unde se dovedește că este liber față de întregul contur al semifabricatului și nu traversează tăietura proprie a nivelului; altfel, inelul păstrează intrarea de mai sus. Inelele acestor niveluri sunt post-procesate ca arce ajustate, nu ca multe linii scurte.

Cu **Entry positions (pre-drilled)** activat, fiecare nivel al scării simple de niveluri face pătrunderea drept în jos printr-o gaură verificată a unei operații Drill (găurire) anterioare din aceeași amplasare; consultați [Intrare pregăurită](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Niveluri Waterline de degroșare 3D pocket în CamCraft care îndepărtează semifabricatul de deasupra unei suprafețe curbe în formă de cupolă](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Exemple**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Vedere cu treceri de finisare paralele care urmează o suprafață curbă.](../../../operation-paths.svg#Finish3D)

**Pentru:** finisarea suprafețelor 3D cu o freză sferică, la o toleranță indicată. Un singur tip de operație cuprinde toate modelele de finisare; alegeți modelul în funcție de relieful suprafeței. Folosiți-l după ce un 3D Pocket a degroșat piesa.

**Selecții:** nu sunt necesare; traseul acoperă întregul model. Cu setări de limitare, traseul pe întregul model este decupat la zonă, iar la ieșirea din zonă și la reintrare trece prin planul înălțimii de lucru sigure.

**Do not touch** din **Geometry > Boundary > Boundaries** protejează și fețele suprafeței modelului sau chain-urile de muchii în 3D Finish. Alegeți **Pick protected**, selectați elementele, alegeți **Done**, setați **Clearance**, apoi **Apply**. CamCraft restrânge zona de finisare astfel încât întregul ansamblu al sculei (canale elicoidale, coadă și portsculă) să rămână liber de la adâncimile de așchiere până la planul înălțimii de lucru sigure. Valoarea Clearance se adaugă la o valoare pozitivă pentru **Stock to leave**. Verificarea finală include tăieturile, intrările, ridicările și legăturile cu deplasare rapidă; un traseu nesigur este refuzat și nu poate fi post-procesat. Elementele protejate rămân evidențiate cât timp operația este selectată.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Top Z / Bottom Z | partea de sus / partea de jos a modelului: planul primului inel și cel al ultimului nivel |
| Înălțimi | Salt sub înălțimea de lucru sigură (Z de retragere) | dezactivat |
| Treceri | Model | Parallel |
| Treceri | Înălțimea crestei | 0.05 |
| Treceri | Toleranța coardei | Auto: un sfert din înălțimea crestei |
| Treceri | Pas lateral | Auto: din înălțimea crestei și sculă, după legea crestelor |
| Treceri | Pas minim | Auto |
| Treceri | Rampă între linii / Intrări în rampă pe inele | dezactivat / dezactivat |
| Treceri | Unghiul rampei (la coborârea în rampă) | 45° |
| Treceri | Pas lateral pe zone abrupte (numai Steep and shallow) | Auto |
| Treceri | Bilă de referință (numai Pencil) | Niciuna: fiecare colț concav |
| Avansuri | Mai întâi trecerea de limitare (numai Parallel) | dezactivat |
| Avansuri | Avansul trecerii de limitare (cu trecerea de limitare) | Auto: avansul operației |

**Boundary pass first** execută o trecere de așchiere de-a lungul marginii rasterului Parallel înaintea liniilor acestuia, cu avansul **Boundary feed**. Fiecare linie începe apoi în material pe care trecerea l-a așchiat deja, astfel încât preia numai pasul său lateral. Trecerea urmează dreptunghiul din jurul liniilor rasterului. Are următoarele limitări:

- Funcționează numai cu modelul Parallel. Orice alt model este refuzat cât timp caseta este bifată.
- Necesită o sculă sferică. O freză-deget plată sau o freză bull-nose este refuzată cât timp caseta este bifată.
- Dreptunghiul trebuie să fie marginea zonei pe care o acoperă așchierea liniilor. O zonă rotundă sau în formă de L ori o direcție rotită față de laturile zonei este refuzată: trecerea ar lăsa o porțiune a marginii neașchiată. Mesajul indică punctul la care trecerea nu ajunge.
- Punctele de start și de ieșire sunt refuzate cât timp caseta este bifată.
- Setările de limitare, fețele suprafeței selectate și elementele **Do not touch** decupează trecerea la fel ca pe orice altă mișcare. Trecerea nu urmărește muchia pe care acestea o creează. Dacă ele taie în raster, operația este refuzată cât timp caseta este bifată: relaxați-le sau debifați caseta.

Debifați caseta pentru a genera operația fără această trecere.

**Chord tolerance** limitează eroarea atunci când liniile și arcele ajustate urmăresc modelul. Este separată de **Cusp height**, care determină distanța dintre treceri. Rândul este ascuns pentru Pencil, Corner și Geodesic, care nu folosesc această setare.

Pentru modelele de parcurgere care adaugă inele pe pereți după trecerile pe zonele puțin înclinate, **Passes > Steep flanks** are implicit valoarea **Waterlines**. Selectați **Leave uncut** (`waterlines: false`) pentru a omite inelele pe flancurile cu înclinare de peste 45°. Operația avertizează că flancurile abrupte rămân neprelucrate. Verificați semifabricatul rămas înainte de operația următoare. Generarea refuză operația dacă nu există nicio așchiere pe zone puțin înclinate. Waterline, Blend și Morph necesită inelele.

**Fill openings** este implicit **Off**: traseul urmărește modelul, cu tot cu găuri. Dacă îi dați o lățime, găurile închise și buzunarele în care nu poate intra un disc cu acea lățime sunt acoperite cu un capac la nivelul marginii lor, astfel încât trecerile zboară peste ele, iar pereții lor rămân neprelucrați. Capacul urmează suprafața din jur de-a lungul deschiderii, astfel încât trecerile rămân line peste el. Acolo unde marginea este prea înaltă, prea lată sau are prea puține puncte pentru această ajustare, deschiderea păstrează un capac plat, iar nota traseului spune câte au fost astfel. Verificarea supraașchierii folosește în continuare modelul real. Geodesic, Pencil și Corner nu pot umple deschideri și sunt refuzate, iar mesajul le numește; goliți **Fill openings** sau alegeți alt model de parcurgere.

Cu **Ramp ring entries** activat, o rampă de inel care nu poate fi realizată duce la refuzarea operației; ea nu este înlocuită cu o pătrundere dreaptă, deoarece nimic nu dovedește că pătrunderea evită semifabricatul rămas. Mesajul de refuz indică înălțimea rampei refuzate ("ramp entry at z ... refused" (intrarea în rampă la z este refuzată)). Folosiți o apropiere dovedit liberă sau altă strategie de finisare.

**Gap link** (`gap_link`) alege cum traversează 3D Finish un gol dintre parcurgerile pe suprafață. **Jump**, valoarea implicită, păstrează saltul cu retragere. **Straight** încearcă o legătură în avans la înălțimile vârfului de la capetele parcurgerilor și verifică bila în mișcare față de model. Acolo unde acea linie ar așchia modelul, CamCraft păstrează legătura Jump. Prin urmare, Straight nu garantează un avans continuu peste fiecare gol. Această alegere se aplică parcurgerilor raster; inelele geodezice își păstrează salturile. Proiectele mai vechi păstrează Jump.

Cu **Hop below clearance (Retract Z)** activat, o legătură între două inele de la același nivel se deplasează la înălțimea de retragere. CamCraft verifică această legătură față de model cu bila în mișcare. Dacă legătura ar atinge modelul, ea se deplasează în schimb la înălțimea de lucru sigură. Se schimbă numai înălțimea acelei legături. O legătură care nu atinge modelul păstrează înălțimea de retragere. Coborârea la inelul următor este verificată de la înălțimea folosită de legătură.

La o freză sferică nu există adâncime de așchiere: nivelurile coboară cu 2 x sqrt(raza sculei x Cusp height), astfel încât creasta de sub bilă are aproximativ valoarea Cusp height (puțin mai mult la o valoare Cusp height grosieră).

**Freză-deget cu capăt plat sau toroidală (numai Waterline).** Alegeți modelul de parcurgere Waterline și specificați un **Stepdown**. Fiecare nivel de la Top la Bottom este prelucrat ca bucle complete în jurul piesei, cu mișcări drepte, planificate cu forma reală a frezei, astfel încât zonele puțin înclinate dintre niveluri păstrează urme în trepte. Scula execută deplasări rapide nu mai jos de 1 mm deasupra părții de sus a modelului și a semifabricatului, iar de acolo coboară și urcă în avans. Nivelurile sunt planificate pe caroiajul importat și verificate față de el, la fel ca pentru freza sferică: un caroiaj STEP implicit se poate afla cu până la 0.005 mm în interiorul suprafeței reale, deci un traseu care nu atinge caroiajul poate pătrunde în modelul CAD cu până la această valoare. Verify verifică aceste așchieri cu freza reală pentru a depista supraașchierea și măsoară semifabricatul pe care îl lasă. Urmele în trepte dintre niveluri apar ca o notă despre creste și nu blochează post-procesorul, deci un Waterline fără probleme trece prin post-procesor. Semifabricatul rămas într-un colț mai strâns decât freza este semnalat ("... mm left near move <n> where the flat or bull-nose cannot form the model" (au rămas milimetri lângă mișcarea indicată, unde freza plată sau toroidală nu poate forma modelul)) și blochează post-procesorul: folosiți o sculă a cărei rază încape în colț. Toate celelalte modele de parcurgere refuză aceste scule și le numesc în mesaj. Și pentru ele sunt refuzate, cu numirea lor în mesaj, umplerea deschiderilor, intrările în rampă, legăturile drepte peste goluri, o toleranță de coardă specificată, comenzile pentru zonă din interfață, fețele suprafeței selectate, elementele 'Do not touch' și selecțiile de puncte de start sau de ieșire.

![Treceri de finisare 3D paralele CamCraft care curg lin peste o calotă sferică, cu o freză sferică](../../../images/guide/op-3d-finish-parallel.png)

Modelele de parcurgere, în ordinea din lista Pattern:

- **Waterline:** inele la nivel constant, numai pe pereți.
- **Parallel**, **Parallel - multi**, **Scallop:** mai întâi linii peste zonele plate (de-a lungul unei axe, al ambelor axe sau al diagonalelor), apoi inelele preiau pereții. **Ramp** este Parallel cu intrările înclinate mereu activate.
- **Radial**, **Spiral**, **Morphed spiral:** coarde prin centru, o singură curbă care se înfășoară spre interior sau aceeași curbă cu spațierea dată de panta de sub ea.
- **Contour**, **Project:** bucle concentrice ale conturului modelului sau conturul proiectat pe suprafață.
- **Steep and shallow:** inelele nu intră pe zonele puțin înclinate, iar pereții au propria spațiere (Steep stepover).
- **Blend:** liniile păstrează zonele plate, iar inelele fiecare parcurgere pe zonele cu înclinare de peste 30 degrees, astfel încât banda de până la 45 degrees este supusă așchierii de către ambele, iar treptele de la graniță sunt îndepărtate.
- **Flat:** numai suprafețele de fund.
- **Pencil**, **Corner:** de-a lungul fiecărui colț concav, curățând ceea ce lasă acolo o bilă de referință mai groasă (Pencil) sau bila proprie a operației (Corner).
- **Geodesic:** inele care avansează pe suprafață pornind de la muchia deschisă a modelului. Un corp solid închis nu are nicio muchie deschisă și este refuzat.
- **Morph:** inelele waterline plus o curbă de ghidare la jumătatea distanței dintre fiecare pereche de niveluri.
- **Flow:** linii de-a lungul direcției naturale a suprafeței; pe zonele fără o astfel de direcție, ele devin rasterul drept.

**Refuzuri frecvente:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (operația de finisare necesită o freză sferică, iar scula indicată este de alt tip); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (scula este o freză-deget cu capăt plat: modelul Parallel execută așchierea cu o freză sferică; alegeți modelul Waterline și specificați adâncimea de așchiere sau folosiți o freză sferică); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (Waterline cu freza-deget plată coboară cu o valoare specificată; setați adâncimea de așchiere); "3D finish tolerance ... mm reaches the scallop ceiling" (toleranța de finisare atinge plafonul crestelor); "no surface reaches within one ball radius of the requested depths" (nicio suprafață nu ajunge la mai puțin de o rază a bilei de adâncimile cerute); "... needs ... levels (cap ...): refine the spacing or the tolerance" (sunt necesare prea multe niveluri; rafinați spațierea sau toleranța); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (rasterul necesită prea multe linii; măriți pasul lateral sau toleranța); "geodesic needs an open boundary to march from - this model is a closed shell" (modelul geodezic necesită o limitare deschisă de la care să pornească, iar acest model este închis); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (finisarea zonelor plate nu a găsit în adâncimile programate niciun fund plat în limita unei toleranțe); "pencil reference diameter ... does not exceed the op's ball" (diametrul de referință pentru Pencil nu depășește bila operației).

3D Finish acceptă un punct de start și un punct de ieșire. Ele aleg colțul rasterului Parallel în care începe așchierea și cel în care se termină ultima trecere. O selecție pe care rasterul nu o poate respecta este refuzată, iar mesajul o numește. O trecere de finisare care se termină pe un perete poate efectua o retragere: verificarea nu mai interpretează această retragere ca pe o deplasare rapidă în piesă.

<a id="deburr"></a>

## Debavurare

<!-- catalog:examples:start -->
**Exemple**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Vedere a unui traseu de sculă care urmărește muchiile expuse ale unui model 3D.](../../../operation-paths.svg#Deburr)

**Utilizare:** teșirea muchiilor expuse ale modelului cu o freză de teșit: marginea unui model deschis sau o muchie convexă unde se întâlnesc două fețe ale suprafeței. Conul frezei se așază pe muchia teșită. Alegeți această operație în locul 2D Chamfer pentru o teșitură ușoară pe muchiile proprii ale modelului, la orice înălțime; alegeți 2D Chamfer pentru o teșitură cu lățime și unghi specificate, pe muchii selectate.

**Selecții:** chain-urile de muchii selectează numai muchiile expuse de pe acele chain-uri. Cu un model întreg sau cu selecții care nu conțin niciun chain de muchii, operația de debavurare găsește automat muchiile. Selecțiile de fețe ale suprafeței indică modelul; ele nu limitează parcursul la acea față a suprafeței. Setările de limitare sunt refuzate: nu există nicio zonă de delimitat. Dimensionarea și numărul de treceri se află în Geometry; nu există o filă separată Passes sau Lead in / Lead out (apropiere / îndepărtare).

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Mod de teșire | Constant width (sau Constant depth) |
| Geometrie | Lățimea teșirii | 0.5; afișat în modul Constant width |
| Geometrie | Adâncime de teșire | 0.25; afișat în modul Constant depth |
| Geometrie | Profil de teșire | Chamfer (teșitură; Round, adică racordare, este refuzat cu freza de teșit actuală) |
| Geometrie | Număr de treceri | 1 (de la 1 la 100) |
| Geometrie | Unghiul minim al muchiei | 40 degrees pentru o operație nouă |
| Geometrie | Omitere găuri rotunde | dezactivat; diametru minim și maxim al găurii, opționale |
| Geometrie | Muchii inaccesibile | Skip with note (sau Refuse) |
| Înălțimi | Window Top Z / Window Bottom Z | partea de sus a modelului / partea de jos a modelului |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

În **Geometry**, **Constant width** menține **lățimea corzii** teșiturii, măsurată transversal pe muchie. **Constant depth** menține adâncimea perpendiculară de la muchia originală până la fața suprafeței teșiturii. Niciuna nu este un offset Z direct al vârfului sculei: CamCraft găsește punctele de contact ale conului cu ambele fețe ale suprafeței adiacente. O margine deschisă folosește o a doua față a suprafeței, virtuală și ortogonală. O față a suprafeței fără un contact valid cu conul este refuzată, în loc să primească o așchiere aproximativă.

De exemplu, o coardă de 0.5 mm pe o muchie de 90 de grade are o adâncime perpendiculară a teșirii de 0.25 mm. Setați **Number of passes** la 2 pentru a ajunge la această teșire în două trepte egale, de la mic la dimensiunea completă. După fiecare trecere, scula face o retragere la înălțimea de lucru sigură înainte de a intra din nou. **Constant width** omite muchiile în formă de pană mai ascuțite de 30 de grade; **Constant depth** omite muchiile în formă de pană mai deschise de 150 de grade. Notele traseului raportează aceste muchii omise.

Planele **Window Top Z / Window Bottom Z** limitează vârful sculei, nu muchia în sine. O muchie care iese în afara ferestrei este retezată de-a lungul propriei linii. Fiecare trecere trebuie să încapă: "a pass leaves the tip window" (o trecere iese din fereastra vârfului) înseamnă că trebuie să lărgiți fereastra sau să folosiți mai puține treceri. **Round** rămâne indisponibil cu o freză de teșit cu con ascuțit: "a Round break profile needs a ball-tipped cutter" (un profil de racordare necesită o freză cu vârf sferic); alegeți **Chamfer**.

**Modificare de fișier incompatibilă:** versiunea 76 a formatului de proiect stochează noua dimensionare a teșirii muchiilor. La încărcarea unei operații de debavurare Deburr din versiunea 75 sau mai veche, vechea lățime este înmulțită cu sqrt(2), ceea ce convertește vechiul decalaj al muchiei în lățimea corzii pe o muchie de 90 de grade, și se selectează o singură trecere de teșitură Chamfer cu Constant width. De exemplu, o lățime veche de 0.5 mm devine aproximativ 0.7071 mm. Versiunile mai vechi ale programului nu pot citi formatul de proiect mai nou; păstrați o copie mai veche dacă este necesar și regenerați operația Deburr pentru a verifica, înainte de post-procesare, contactele ei reale cu fețele suprafeței.

Pe fila Geometry, **Exclude the picked edges** adaugă chain-urile de muchii selectate în lista de excluderi. Muchiile excluse rămân ascuțite, inclusiv atunci când sunt selectate și pentru așchiere. Un chain exclus care lipsește este refuzat, iar mesajul îl numește.

Unghiul minim al muchiei elimină din setul automat de muchii cutele convexe puțin pronunțate. Filtrul de găuri lasă neprelucrate marginile recunoscute ale găurilor rotunde cu diametrul în intervalul indicat. Aceste două filtre nu elimină o muchie selectată explicit. Fiecare grup omis generează o notă a traseului. Fișierele mai vechi fără unghi minim păstrează zero grade, astfel încât setul lor automat de muchii rămâne neschimbat. O selecție stocată de chain-uri de muchii limitează acum așchierea numai la acele muchii și trebuie regenerată o dată.

**Unreachable edges** stabilește ce se întâmplă cu muchiile prea abrupte pentru capacitatea de a ajunge a conului. **Skip with note** le lasă neprelucrate și raportează numărul celor omise. **Refuse** oprește generarea, indică numărul lor și nu lasă niciun traseu. Muchiile din afara ferestrei de înălțime nu se numără. Citiți notele înainte de post-procesare.

**Refuzuri frecvente:** "Deburr rides its cone over the edge - it needs a chamfer mill" (debavurarea Deburr își trece conul peste muchie - are nevoie de o freză de teșit); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (teșirea urcă pe flancul conului mai mult decât permite lungimea canalului elicoidal al sculei); "deburr found no exposed edge inside the programmed window" (debavurarea nu a găsit nicio muchie expusă în fereastra programată); "deburr clearance plane below the window top - the plunge would start inside the cut" (planul de înălțime de lucru sigură al debavurării este sub partea de sus a ferestrei - pătrunderea ar începe în interiorul așchierii).

Operația de debavurare Deburr primește un punct de început și un punct de ieșire. Chain-ul cel mai apropiat de punctul de început este prelucrat primul prin așchiere, pornind de la capătul său cel mai apropiat. Chain-ul cel mai apropiat de punctul de ieșire este prelucrat ultimul prin așchiere. O alegere imposibilă este refuzată, iar mesajul o numește. Aceasta include un punct de început și un punct de ieșire pe același chain atunci când mai rămân și alte chain-uri.

## Pe un model cu fidelitate redusă

Un model STEP importat mai grosier decât promite importatorul este marcat ca având fidelitate redusă. Operațiile 3D Pocket și 3D Finish sunt în continuare verificate față de el, cu toleranțele strânse în funcție de cât de grosier este în plus: mai strict, niciodată mai permisiv. Când excesul consumă o toleranță întreagă (pentru 3D Finish, propria sa valoare Cusp height), post-procesorul refuză operația: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (modelul a fost importat prea grosier pentru a fi verificat; importați-l din nou cu un buget mai mare de fațete STEP). Verificările operației de debavurare Deburr nu iau încă în calcul excesul, așa că aceasta este refuzată pe orice model cu fidelitate redusă: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (acest tip de operație nu poate fi verificat față de el; importați-l din nou cu un buget mai mare de fațete STEP).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
