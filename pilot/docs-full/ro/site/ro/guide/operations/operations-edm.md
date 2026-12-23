+++
title = "EDM cu sârmă și EDM cu electrod masiv"
description = "Operațiile Wire Contour, Sinker Burn și Sinker Side Burn: mașina EDM și regimurile de așchiere de care au nevoie, setările și valorile lor implicite și refuzurile pe care le veți întâlni cel mai probabil."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină este referința pentru tipurile EDM din panglica de [operații](@/guide/operations/_index.md): **Wire Contour**, singurul tip din grupul **Wire EDM**, precum și **Sinker Burn** și **Sinker Side Burn** (cu eticheta **Side Burn**), cele două tipuri din grupul **Sinker EDM**. Pentru filele propriu-zise și pentru ce selectează un clic, consultați acea pagină; pentru ce înseamnă un refuz în general, consultați [Cum se citește un refuz](@/guide/reference/refusals.md).

Lungimile sunt în mm (în inci într-un document în inci); avansurile sunt în mm/min. Tipurile cu sârmă sunt prezentate primele; tipurile cu electrod masiv urmează începând cu [Sinker EDM](#sinker-edm).

Albastrul arată cursa operației; portocaliul întrerupt arată apropierea și retragerea; griul arată piesa de prelucrat. Aceste scheme nu sunt trasee NC generate și nu sunt la scară.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Electroeroziunea cu sârmă: mașina, sârma și post-procesorul

**O mașină de electroeroziune cu sârmă.** Operația Wire Contour necesită o prindere al cărei fișier de mașină declară tipul `wire_edm`. Biblioteca include **Sodick ALC400G**; cursa și limita de conicitate ale acesteia sunt indicate. Fișierul conține și un set inițial de exemple: trei regimuri de așchiere, înălțimile ghidajelor și înfilarea automată a sârmei (consultați **Regimuri de așchiere** mai jos). Exemplele permit generarea și post-procesarea unei prime operații Wire Contour. Ele nu sunt valori Sodick: înlocuiți-le înainte de așchiere. Pentru altă mașină, furnizați un fișier cu propriile date (cheile sunt descrise în [Tipuri de mașini](@/guide/check-and-post/machines.md)). Grupul **Wire EDM** din panglică apare numai când este montată o astfel de mașină. Pe orice altă mașină, operația este refuzată ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first" (o operație Wire Contour este o lucrare de electroeroziune cu sârmă; montați mai întâi o mașină de electroeroziune cu sârmă)), iar o mașină de electroeroziune cu sârmă, la rândul ei, nu acceptă alt tip de operație ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)" (o mașină de electroeroziune cu sârmă execută numai operații de electroeroziune cu sârmă)).

**Fără sculă din bibliotecă.** Sârma nu este o sculă din biblioteca de scule: diametrul ei și interstițiul de scânteiere provin din **regimul de așchiere** EDM al mașinii, singura sursă pentru ambele. O operație care numește o sculă este refuzată ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" (o operație Wire Contour nu montează nicio sculă din bibliotecă - sârma este dată de regimul de așchiere EDM al mașinii; lăsați scula necompletată)).

**Regimuri de așchiere.** Fișierul mașinii își enumeră regimurile de așchiere sub `edm.conditions`, fiecare cu un `id` și, pentru o tăietură cu sârmă, un `gap` (pe fiecare parte) și un `wire_diameter`, preluate din manualul mașinii dumneavoastră. CamCraft citește numai aceste două numere; puterea și spălarea rămân în sarcina sistemului de control, care le alege după id-ul regimului de așchiere.

Fișierul **Sodick ALC400G** conține trei regimuri de așchiere de exemplu pentru o sârmă de 0.25 mm: `C110` (degroșare, interstițiu 0.04 mm), `C120` (netezire, interstițiu 0.02 mm) și `C130` (finisare, interstițiu 0.01 mm). Fiecare are nota "EXAMPLE - not a Sodick figure" (EXEMPLU - nu este o valoare Sodick). Fișierul indică și înălțimi de exemplu pentru ghidaje (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm), precum și `edm.awt: true`, astfel încât post-procesorul Sodick scrie T91 / T90. Pentru a înlocui exemplele:

1. Copiați `sodick-alc400g.mch` și dați copiei propriul nume de model.
2. În `edm.conditions`, scrieți câte un rând pentru fiecare regim de așchiere din tabelul sistemului de control: numărul său C ca `id`, interstițiul de scânteiere pe fiecare parte ca `gap` și sârma sa ca `wire_diameter`.
3. Ștergeți rândurile de exemplu pe care tabelul dumneavoastră nu le are.
4. Setați `edm.lower_guide_z` și `edm.upper_guide_z` la înălțimile ghidajelor dumneavoastră. Setați `edm.awt` la `false` dacă mașina nu are înfilare automată a sârmei.
5. Montați copia pe prindere. O operație care numește un id de exemplu eliminat este refuzată, iar mesajul indică acest nume.

**Post-procesare și verificări.** Post-procesoarele integrate **Generic ISO Wire EDM** și **Sodick Wire EDM (Mark 21)** deservesc mașinile cu sârmă. Un post-procesor `.cps` al utilizatorului poate declara `wireEdm = true`; manifestul său și compatibilitatea cu mașina sunt verificate înainte de post-procesare. Consultați [Post-procesarea](@/guide/check-and-post/posting.md). Codurile și regimurile de așchiere EDM ale mașinii trebuie să provină din manualul sistemului de control real. Programul verifică tăietura sârmei, profilul, punctul de înfilare, planul de desprindere și limitele declarate ale mașinii. Simulate nu îndepărtează material din semifabricat la lucrările cu sârmă: acestea sunt evaluate de verificările pentru sârmă.

Post-procesorul Sodick acceptă numai tăieturi verticale în 2 axe. El refuză conicitatea, profilurile în 4 axe, mișcările cu cuvânt de unghi neacceptate și compensările G41/G42 prin registre H pe partea sistemului de control, iar mesajul numește operația. CamCraft verifică traseul generat de el pentru centrul sârmei, nu o compensare aleasă separat la sistemul de control. Compensările pentru treceri de netezire pe același traseu nu sunt acceptate. Când mașina cu sârmă își declară în editorul de mașini **Tank** (submersat sau nesubmersat) și **Flushing** (presiune înaltă sau joasă), post-procesorul Sodick scrie T94 / T89 și T84 / T85 după fiecare înfilare a sârmei, înaintea cuvântului pentru regimul de așchiere; dacă nu sunt declarate, ele nu sunt programate și se setează la sistemul de control. Cuvintele pentru umplerea rezervorului, golire, pompa de spălare și antrenarea sârmei nu sunt scrise niciodată. Ieșirea Sodick rămâne neverificată pe un sistem de control real.

<a id="wire-contour"></a>

## Contur cu sârmă

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Vedere de sus a cursei sârmei de la o gaură de pornire în jurul profilului unei matrițe.](../../../operation-paths.svg#WireContour)

**Pentru:** tăierea unui profil străpuns în piesa de prelucrat cu o sârmă verticală sau înclinată. O **matriță** păstrează deschiderea (sârma rulează în interiorul profilului, iar miezul cade); un **poanson** păstrează piesa (sârma rulează în exteriorul acestuia). Tăietura începe la o gaură de pornire, are un lead drept până la traseu, parcurge o dată profilul în sens antiorar și are un lead de ieșire înapoi pe același drum pe care a venit.

**Selecții:** singurul profil închis de tăiat, pe fila Geometry. Fără o selecție, se taie silueta străpunsă a modelului, care trebuie atunci să fie un singur contur. O tăietură deschisă de separare folosește un singur traseu deschis care ajunge la marginea semifabricatului la ambele capete și latura **Left** sau **Right**. **Run-out clearance** indică la ce distanță dincolo de semifabricat se află punctul de înfilare și punctul de ieșire.

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Latura | Die (matriță) - sârma rulează în interiorul profilului; sau Punch (poanson) - sârma rulează în exteriorul profilului |
| Geometrie | Gaură de pornire indicată | dezactivat |
| Geometrie | Gaură de pornire X / Gaură de pornire Y | 0 / 0 la prima bifare |
| Geometrie | Colțuri interioare ascuțite la raza sârmei | dezactivat implicit |
| Geometrie | Unghi de conicitate | 0 grade (vertical) |
| Geometrie | 4 axe (profil superior și profil inferior) | dezactivat |
| Înălțimi | Partea de sus a piesei de prelucrat | partea de sus a modelului |
| Înălțimi | Partea de jos a piesei de prelucrat | partea de jos a modelului |
| Treceri | Regim de așchiere | (niciunul ales) |

Nu există o filă Lead in / Lead out (apropiere / îndepărtare) și nici o filă Feeds (avans): lead-ul este linia dreaptă de la gaura de pornire, iar generatorul comenzii CNC stabilește viteza de tăiere pe baza regimului de așchiere.

**Tăietura (kerf).** Traseul este centrul sârmei: se află la distanța raza sârmei + interstițiul de scânteiere față de profil, pe partea pe care o indicați. Partea nu este niciodată ghicită din geometrie. Notele traseului generat indică partea, offsetul și cei doi termeni ai săi, lățimea tăieturii (de două ori offsetul) și gaura de pornire.

**Compensare.** Wire Contour are un mod de compensare: computer, control sau uzură (wear). La compensarea computer, post-procesorul scrie traseul centrului sârmei. La compensarea control, un post-procesor care o acceptă (post-procesorul Sodick LN2W) scrie conturul piesei și lasă comanda CNC să aplice offsetul sârmei cu G41 / G42. Legile sârmei evaluează în continuare traseul centrului sârmei în fiecare mod. Un post-procesor care nu poate scrie offsetul din comanda CNC îl refuză și îl numește în mesaj.

**Capacitatea de a ajunge a ghidajului.** O piesă a cărei origine este la baza piesei trece prin post-procesor atunci când ghidajul inferior este la Z0. Verificarea capacității de a ajunge a ghidajului nu interpretează eroarea de rotunjire în virgulă mobilă ca pe un interval liber, iar mesajele ei nu afișează niciodată "-0.000".

**Gaura de pornire.** Introduceți coordonatele X și Y ale acesteia; nu se selectează în fereastra de vizualizare. La o matriță, este o gaură în dop, în interiorul profilului; la un poanson, este o gaură sau marginea semifabricatului, în afara profilului. În ambele cazuri, trebuie să se afle față de profil la o distanță mai mare decât offsetul tăieturii.

**Heights.** O singură trecere străpunsă prin piesa de prelucrat. Profilul se citește pe partea de sus, iar traseul se programează pe planul de jos; partea de jos trebuie să se afle sub partea de sus.

**Condition.** Lista Condition (regimuri de așchiere) oferă regimurile de așchiere declarate de mașina montată. Un regim de așchiere pe care mașina nu îl mai declară rămâne afișat ca "... (not stated by the machine)" (nedeclarat de mașină) până când alegeți altul.

**Treceri și eliberare.** **Add skim** adaugă o trecere după tăietura de degroșare. Alegeți pentru fiecare trecere de finisare regimul de așchiere, indicatorul de inversare și ordinea în listă. Folosiți butoanele de mutare și de eliminare pentru a schimba această ordine. Trecerile de finisare nu pot fi combinate cu conicitate, 4 axe, file sau ardere completă (burnout). **Freed piece captured** declară că un dispozitiv de captare, un magnet sau un sistem de reținere al mașinii prinde piesa eliberată. Ca alternativă, **Hold with tabs** necesită un număr explicit, o lățime, poziții pe profil și **Tab cut-off condition**. **Burn out the pocket (no core)** îndepărtează interiorul prin inele de offset; **Wall clearance** trebuie să fie cel puțin egal cu offsetul tăieturii. Un plan de eliberare incomplet este refuzat.

**Closing overlap** (profile închise) continuă tăietura dincolo de punctul de închidere cu lungimea indicată, înainte de îndepărtare, astfel încât să nu rămână nicio urmă la început. O trecere de finisare preia aceeași suprapunere. Aceasta este refuzată împreună cu file, pe un parcurs deschis și la o lungime negativă. Pentru un parcurs deschis, partea **Centre** taie o fantă de-a lungul liniei parcursului: tăietura arde pe ambele părți și nu se păstrează nicio parte. Trecerile de finisare funcționează și pe parcursuri deschise. Fiecare trecere de finisare intră din nou din zona de așchiere în gol, la capătul de început al parcursului. O trecere de finisare inversată pe un parcurs deschis este refuzată, iar mesajul o numește.

**Conicitate.** O valoare pozitivă pentru **Taper angle** lărgește profilul în jos, pornind de la planul superior; o valoare negativă îl îngustează. Mașina trebuie să declare o conicitate maximă. Setarea unei conicități diferite de zero este refuzată la Apply dacă `edm.max_taper_deg` lipsește, dacă unghiul o depășește sau dacă o mașină U/V nu are planuri de ghidare. Mașinile U/V folosesc geometria ghidajelor lor. Comenzile CNC cu cuvinte de unghi necesită în schimb o direcție explicită a unghiului pozitiv și o regulă de colț în `edm.taper_angle`, plus codurile de conicitate. CamCraft modelează regulile de colț `mitre` și `cone`. O apropiere de tip cone care întâlnește un colț este refuzată; mutați gaura de pornire. O comandă CNC cu cuvinte de unghi nu poate tăia profile superioare și inferioare diferite.

**Profile pe 4 axe.** Selectați un profil superior pe planul superior și un profil inferior pe planul inferior. Alegeți împerecherea după lungimea arcului sau **By sync points** și setați **Twist tolerance**. Perechile de sincronizare pot fi introduse de la tastatură sau colectate cu **Pick sync points in the viewport**: faceți clic pe un vârf al profilului superior, apoi pe un vârf al profilului inferior. **Apply** salvează perechile. Un evantai poate ține un capăt pe loc în timp ce celălalt parcurge un interval. Ordinea încrucișată a perechilor, generatoarele identice și o rotație completă ambiguă la un capăt sunt refuzate. Parcursurile deschise separate nu sunt unite într-un profil; selectați o față a suprafeței sau un singur chain închis de muchii.

Acolo unde cele două profile se răsucesc unul față de celălalt, o sârmă dreaptă nu poate sta în suprafața dintre ele: se depărtează de aceasta cu cel mult toleranța de torsiune. **Stand off** indică unde. **Only where the surface twists** (implicit) taie la cotă fiecare porțiune dreaptă și depărtează sârma numai la torsiune. **The same all round** depărtează fiecare porțiune atât cât are nevoie cea mai defavorabilă. O torsiune care necesită mai mult decât toleranța este refuzată, în locul în care se află.

**Toleranța de verificare.** Verificarea dinaintea post-procesării citește fațetele modelului. Fațetele unui model generat prin loft depășesc suprafața lui reală cu cel mult toleranța de coardă la care a fost fațetat modelul, astfel că o tăietură corectă pe 4 axe poate apărea ca o pătrundere în piesă de câțiva microni. Indicați această toleranță în câmpul **Verify tolerance** al tăieturii: verificarea permite atunci ca tăietura să intre în fațete cu atât și nu mai mult, iar raportul indică cea mai adâncă valoare pe care a lăsat-o să treacă. 0 (implicit) verifică fațetele așa cum sunt. O pătrundere în piesă este întotdeauna refuzată, cu indicarea celei mai adânci valori la orice înălțime, astfel încât să puteți vedea dacă toleranța modelului o explică. Valoarea trebuie să fie mai mică decât offsetul tăieturii și cel mult 0.25 mm.

O tăietură cu **Taper angle** este evaluată după toleranța de coardă garantată de importator, 0.005 mm. Un model care a fost importat cu fidelitate redusă nu lărgește niciodată această toleranță: un model grosier face verificarea mai strictă, nu mai permisivă. Un model a cărui precizie CamCraft nu o cunoaște (un proiect salvat înainte ca CamCraft să înregistreze fidelitatea caroiajului) este refuzat printr-un mesaj care numește modelul; importați-l din nou pentru ca verificarea să aibă o precizie cunoscută.

**Colțuri interioare.** În **Geometry**, **Sharp inside corners at the wire radius** este dezactivată implicit: un colț, un canal sau o gâtuire în care tăietura nu are capacitatea de a ajunge este refuzată. Activați-o numai dacă raza la colț proprie a sârmei este acceptabilă. Traseul păstrează raza sârmei + interstițiul de scânteiere la un colț interior ascuțit, iar notele sale indică cel mai mare adaos de prelucrare rămas netăiat și locul acestuia. De exemplu, o sârmă de 0.25 mm cu un interstițiu de scânteiere de 0.02 mm lasă o rază la colț de 0.145 mm. Această permisiune admite colțuri ascuțite de 60 de grade sau mai mult; nu admite canale înguste arbitrare sau colțuri sub unghi ascuțit. Un refuz care spune "even with sharp inside corners stated" (chiar și cu colțurile interioare ascuțite declarate) înseamnă că materialul rămas depășește această valoare rază sârmă + interstițiu. Deschideți colțul la cel puțin 60 de grade, faceți o racordare a lui în model sau alegeți un regim de așchiere cu sârmă mai subțire.

Nota numește și crestăturile înguste: o crestătură puțin adâncă sau un canal, dacă are lățimea mai mică decât dublul valorii rază sârmă + interstițiu, rămâne netăiat, iar nota semnalează acest lucru, cu lățimea respectivă. Cu treceri de finisare, nota indică ce lasă ultima trecere, deoarece nicio trecere nu se află mai aproape de profil decât ultima; ea se încheie cu "(after the last pass, skim N)" (după ultima trecere, finisare N) și înlocuiește nota trecerii de degroșare.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Montați **AGIECUT Classic 2S (template)** și configurați-o pentru mașina instalată. În setările **EDM** ale mașinii, adăugați regimul de așchiere de degroșare `AGIE_QN2` pentru oțel de matrițe pentru lucru la rece (material 0001) și sârmă Berco Cut de 0.25 mm. Setați interstițiul de previzualizare la 0.005 mm. Folosiți un semifabricat dreptunghiular care se încadrează în deschiderea XY de 350 × 250 mm, cu prima origine de lucru, nerotită, pe partea de sus a semifabricatului. Interstițiul de previzualizare poziționează sârma în CamCraft. Comanda CNC folosește propria tehnologie pentru a aplica offsetul conturului nominal.

Generați un **Wire Contour** vertical și selectați **Agie Wire EDM (AgieVision)** în **Post**. Alegeți **One program** și un director nou pentru lucrare. Setați **Separation cut length (mm)** la 1.0 pentru tăieturile închise și la 0 pentru o retezare deschisă. Lucrarea se deschide cu zero pași de eroziune. Păstrați împreună fișierele ei ISO, SBR și SBL. Verificați calitatea efectivă și atribuiți în comanda CNC tehnologia TECCUT corespunzătoare. Verificați punctul de referință, cursa și offseturile efective în FORMALCHECK și GRAFICHECK înainte de tăiere. La tăieturile închise, verificați separarea și sprijinirea fiecărei piese eliberate.

### Grosimea semifabricatului și offseturile pentru QN2

Pentru un poanson modelat, QN2 acceptă grosimile măsurate ale semifabricatului de mai jos. Matrița, retezarea dreaptă, grupul de două poansoane și poansonul cu arce din DXF necesită fiecare un semifabricat de 20 mm. Cotele din tabel sunt în milimetri.

| Grosimea semifabricatului | Degroșare | Tăiere de finisare 1 | Tăiere de finisare 2 | Tăiere de finisare 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft folosește offsetul de degroșare măsurat pentru grosimea selectată ca să verifice colțurile. Marja pentru fața suprafeței drepte include raza sârmei și se rotunjește în sus la 0.4 mm la aceste grosimi. Colțurile exterioare ascuțite pot necesita mai mult spațiu. Post-procesorul refuză grosimile din afara tabelului.

### Poanson modelat cu colțuri interioare

Folosiți un singur corp solid închis, vertical, cu capete plane în planurile semifabricatului. Selectați poansonul complet și setați **Side** la **Punch**. Confirmați **Freed piece captured**. Amplasați întreaga gaură de înfilare de 2 mm în deșeu, în interiorul semifabricatului. Lead-ul perpendicular necesită cel puțin 3 mm de la gaură și cel puțin 3 mm de față a suprafeței drepte de fiecare parte a intrării.

O crestătură spre interior poate fi acceptată dacă offsetul de degroșare are capacitatea de a ajunge în fiecare colț nominal cu o abatere de cel mult 0.002 mm. CamCraft verifică, de asemenea, dacă pe fiecare segment încap îmbinările sale din colțuri și dacă sârma, în deplasarea ei, nu atinge fețele suprafeței neadiacente. Programul refuză o crestătură prea strâmtă sau un poanson fără un lead liber dinspre o față a suprafeței exterioare.

### Decupare străpunsă convexă

În **Geometry**, selectați întreaga muchie superioară a unei singure decupări străpunse convexe dintr-o placă verticală de 20 mm și setați **Side** la **Die**. Confirmați **Freed piece captured** atunci când prinderea reține miezul decupat. CamCraft verifică muchia selectată față de decuparea pe toată înălțimea și refuză fundul unei găuri înfundate, o muchie incompletă sau marginea exterioară a plăcii.

Amplasați întreaga gaură de înfilare de 2 mm în interiorul decupării. Lead-ul trebuie să aibă capacitatea de a ajunge din interiorul decupării la un perete drept și să nu atingă ceilalți pereți. CamCraft verifică placa rămasă și capacitatea de a ajunge în colțuri cu offsetul de degroșare de 0.245 mm. Un colț perpendicular nu trece verificarea capacității de a ajunge. Lucrarea indică latura matriței, astfel încât comanda CNC aplică offsetul spre interiorul decupării.

### Debitare deschisă dreaptă

În **Geometry**, selectați o singură muchie dreaptă, paralelă cu X sau cu Y, a corpului solid păstrat, care are toată înălțimea semifabricatului; muchia trebuie să ajungă la două fețe opuse ale semifabricatului de 20 mm. Alegeți **Left** sau **Right** pentru a pune tăietura pe partea de deșeu și debifați **Start hole stated**. Setați **Run-out clearance** la cel mult 3.6 mm.

În **Passes**, confirmați **Both pieces clamped through all passes** și **Stock centered in installed XY travel**. Post-procesorul prelungește tăietura la fiecare capăt cu 4 mm de așchiere în gol și plasează puncte separate de intrare și de ieșire la 3 mm spre partea de deșeu. El verifică colțurile semifabricatului și cursa cu offsetul de degroșare și raza sârmei. Amplasarea înregistrează partea aleasă și două capete în gol, cu separare zero.

### Două poansoane într-o singură lucrare

Folosiți două operații **Wire Contour** pe același semifabricat de 20 mm și în aceeași prindere. Selectați pentru fiecare operație un alt poanson complet. Folosiți aceeași sârmă și același regim de așchiere QN2. Indicați gaura de înfilare și confirmați reținerea piesei pentru fiecare poanson. Zonele de tăiere trebuie să aibă între ele un spațiu liber de-a lungul axei X sau Y. Fiecare zonă include poansonul, gaura și lead-ul său, cel mai îndepărtat colț de degroșare și raza sârmei. CamCraft refuză întreaga lucrare dacă zonele nu pot fi separate de-a lungul niciunei axe.

Folosiți un nume de lucrare de cel mult șapte litere mari sau cifre, care începe cu o literă. Lucrarea are două obiecte ISO, un SBR și un SBL. Atribuiți tehnologia și verificați succesiunea de eliberare pentru fiecare lucrare pe comanda CNC.

### Poanson DXF circular sau în formă de pistă

Importați un DXF, așezați-l pe partea de sus a semifabricatului și selectați în **Geometry** un singur chain închis pentru un **Punch** vertical cu piesa reținută. Folosiți un semifabricat de 20 mm și QN2. Un cerc necesită o rază de la 6 la 15 mm și un lead radial orizontal sau vertical. Un contur în formă de pistă necesită două semicercuri tangente egale și două laturi drepte paralele cu X sau cu Y, fiecare lungă de cel puțin 6 mm. Amplasați gaura la cel puțin 3 mm de profil și faceți intrarea în conturul în formă de pistă printr-o latură dreaptă, cu cel puțin 3 mm de perete drept de fiecare parte a intrării.

Post-procesorul cere ca centrele, razele și capetele să se afle pe grila ISO cu cinci zecimale. El verifică dacă tăietura de degroșare nu atinge restul desenului tehnic și rămâne în limitele semifabricatului. Previzualizarea folosește un poligon în jurul arcelor. Obiectul ISO AgieVision scrie arce nominale `G03` în sens antiorar, cu centre incrementale `I` și `J`.

### Solicitarea CCB035 pentru un singur poanson

Pentru un singur poanson poligonal închis din oțel de 20 mm, cu sârmă Berco Cut 0.25 mm, adăugați regimul de așchiere de degroșare `AGIE_BERCO_RA035` cu același interstițiu de previzualizare de 0.005 mm și selectați-l în **Passes**. Lucrarea solicită **CCB035** cu Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm și opțiunea de viteză activată. Ea se deschide cu zero pași de eroziune. Alte grosimi, decupările de matriță, tăieturile deschise de debitare, grupurile de poansoane și poansoanele DXF cu arce sunt refuzate cu acest regim de așchiere.

Înainte de a atribui tehnologia, verificați că TECCUT afișează `TYPE:VS` și preselectează `estbca25nsn060b035020`. Verificați cele cinci offseturi în ordine: 0.234, 0.189, 0.154, 0.139 și 0.129 mm. CamCraft folosește primul offset pentru verificările sale de degajare la degroșare. Opriți-vă dacă tehnologia sau offseturile diferă. Ra 0.35 µm este o finisare a suprafeței solicitată.

### Solicitați Cobra Cut D 0.25 mm pentru un poanson de 40 mm

Pentru un singur poanson poligonal închis din oțel de 40 mm, cu sârmă Cobra Cut D 0.25 mm, adăugați regimul de așchiere de degroșare `AGIE_COBRA_RA030` (calitatea **CCD030**, Ra 0.30 µm, 4 treceri) sau `AGIE_COBRA_RA070` (calitatea **CCD070**, Ra 0.70 µm, 3 treceri), cu același interstițiu de previzualizare de 0.005 mm. Atât piesa, cât și lucrarea stabilesc sârma Cobra. Verificați offseturile în ordine: 0.250, 0.170, 0.145 și 0.135 mm pentru CCD030; 0.245, 0.165 și 0.140 mm pentru CCD070. Alte grosimi, decupările de matriță, tăieturile deschise de debitare, grupurile de poansoane și poansoanele DXF cu arce sunt refuzate cu aceste regimuri de așchiere.

### Inspecție nominală Classic Cut 2S

Folosiți **Setup → Post → Agie nominal inspection** pentru a crea o amplasare de inspecție dintr-o singură decupare DXF închisă. Folosiți un semifabricat de referință de 10 mm cu zeroul Z al lucrării pe partea sa de sus și o sculă de tip sârmă de 0.25 mm. Specificați centrul unei găuri de înfilare de 3 mm care încape în întregime în interiorul decupării. Selectați operația salvată și folosiți **Export Agie inspection setup**.

Exportul AgieVision conține geometria nominală și zero pași de lucru. Folosiți-l pentru a inspecta geometria pe comanda CNC. Consultați [procedura de export pentru inspecție](@/guide/automate/mcp.md#agie-nominal-inspection) pentru comenzile CLI și MCP și pentru mesajele de verificare ale comenzii CNC.

## Refuzuri Wire Contour

La **Apply** sau la creare, referitor la regimul de așchiere:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (o operație de contur Wire Contour necesită o mașină wire EDM montată în amplasarea sa; regimurile de așchiere EDM ale mașinii indică diametrul sârmei și interstițiul de scânteie);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (o operație de contur Wire Contour nu numește niciun regim de așchiere EDM; alegeți unul dintre regimurile mașinii cu sârmă) - alegeți unul în fila Passes; "it states none - add edm.conditions to the machine file" (mașina nu indică niciunul; adăugați edm.conditions în fișierul mașinii) înseamnă că fișierul mașinii nu conține niciunul;
- "machine ... states no EDM condition \"...\" (it states ...)" (mașina nu indică acel regim de așchiere EDM) - id-ul nu se află în fișierul mașinii;
- "machine ...: EDM condition \"...\" states no gap" (regimul de așchiere EDM nu indică interstițiul) (sau "no wire_diameter") - adăugați valoarea numerică lipsă la acel regim de așchiere.

La **Generate**, referitor la geometrie și la gaura de start (fiecare mesaj începe cu "wire contour:" (contur cu sârmă)):

- "no profile to cut" (nu există niciun profil pentru tăietură);
- Un profil deschis cu latura Die sau Punch: folosiți Left sau Right pentru o tăietură deschisă acceptată. Mai multe profiluri închise necesită operații și puncte de start separate.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profilul se autointersectează; un traseu al sârmei nu își poate traversa propria tăietură);
- Un profil fără arie sau o gâtuire, un canal ori un colț interior mai strâns decât permite tăietura: corectați profilul sau folosiți un regim de așchiere pentru o sârmă mai subțire.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (nu este indicată nicio gaură de start; un profil închis se execută prin tăietură pornind dintr-un punct de înfilare, iar sârma nu poate fi înfilată prin material plin) - bifați **Start hole stated** și introduceți X și Y;
- O gaură de start pe traseu sau în limita offsetului de tăietură al acestuia: mutați gaura mai departe de profil. La o matriță, sârma se înfilează în interiorul miezului decupat; la un poanson, în afara piesei păstrate.
- "the workpiece's bottom (...) does not stand below its top (...)" (partea de jos a piesei de prelucrat nu se află sub partea ei de sus).

Puteți face clic pe un mesaj care numește un loc pentru a încadra acel loc în vizualizare. Pentru alte mesaje, consultați [Depanare](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## EDM cu electrod masiv

O mașină EDM cu electrod-formă (sinker, die-sink) erodează o cavitate avansând un electrod profilat în jos pe Z, în piesa de prelucrat; suprafața frontală a electrodului este copiată în piesă, mai mare cu un interstițiu de scânteie. CamCraft oferă două tipuri de operații cu electrod-formă: **Sinker Burn**, o pătrundere până la adâncime (cu o orbită opțională la fund), și **Sinker Side Burn**, aceeași pătrundere urmată de o singură deplasare laterală care împinge un perete spre exterior.

**O mașină EDM cu electrod-formă.** Ambele tipuri necesită o amplasare al cărei fișier de mașină declară tipul `sinker_edm`, iar acel fișier trebuie să indice o axă Z ("Z axis: required for a sinker EDM machine" (axa Z este obligatorie pentru o mașină EDM cu electrod-formă)). Nu se livrează niciun fișier de mașină cu electrod-formă. Grupul **Sinker EDM** din panglică apare numai când este montată o astfel de mașină. Pe orice altă mașină, operația este refuzată ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first" (o operație Sinker Burn este o lucrare EDM cu electrod-formă; montați mai întâi o astfel de mașină)), iar o mașină EDM cu electrod-formă nu acceptă lucrări de frezare, strunjire, plasmă sau cu sârmă.

**Electrodul este o sculă din bibliotecă.** Spre deosebire de sârmă, electrodul este o sculă de tipul **Sinker electrode** din biblioteca de scule. Suprafața sa frontală poate fi un bloc dreptunghiular cu colțuri ascuțite sau un contur închis extrudat de-a lungul axei Z. Comanda MCP `electrode_from_faces` derivă un electrod din fețele suprafeței unei cavități, inclusiv din buzunare rotunjite, forme în L și dreptunghiuri rotite. Folosiți `list_features` pentru a identifica fundul orizontal și fiecare perete vertical plan. Furnizați aceste selecții, fie un `undersize`, fie un id `condition` de regim de așchiere al mașinii (nu ambele), `stub` al portsculei și offsetul `pickup`. O rază `orbit` opțională reduce, de asemenea, conturul electrodului. Verificarea eroziunii aplică interstițiul de scânteie al regimului de așchiere pe fața suprafeței derivată. În pagina sculei:

| Câmpul sculei | Înseamnă |
|---|---|
| Dimensiunea X a electrodului | dimensiunea pe X a suprafeței frontale care erodează |
| Dimensiunea Y a electrodului | dimensiunea pe Y a suprafeței frontale care erodează |
| Lungimea canalelor | lungimea electrodului sub portsculă: adâncimea maximă la care poate eroda fără ca portscula să intre în material |
| Lungimea cozii | offsetul pickup, de la fața de sus a electrodului în sus până la punctul pickup de la care îl măsoară comanda CNC |

Pentru un electrod de tip corp, X și Y sunt dimensiunile de gabarit ale conturului. Proiectul și biblioteca de scule păstrează acest contur; modificarea unei dimensiuni fără un contur corespunzător este respinsă. Previzualizarea sculei rămâne dreptunghiulară, deci nu arată secțiunea reală a corpului.

Un electrod nu rotește niciun arbore principal, deci turația lui este 0 și nu are rază la colț. Scula este respinsă când declară altceva:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (un electrod de electroeroziune prin străpungere nu rotește niciun arbore principal - turația lui trebuie să fie zero (el declară ...));
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (un electrod de electroeroziune prin străpungere își declară dimensiunea Y în lățime (el declară ...); diametrul lui este dimensiunea X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (suprafața frontală a unui electrod de electroeroziune prin străpungere are colțuri ascuțite - o rază la colț de ... nu este modelată).

O operație de electroeroziune prin străpungere montează doar un electrod de străpungere și niciun alt tip de operație nu montează unul: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (niciun electrod de străpungere printre sculele ... - o operație Sinker Burn face așchierea cu unul; adăugați-l în biblioteca de scule) sau "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" ('...' este un ...; o operație Sinker Burn face așchierea cu un electrod de străpungere).

**Regimuri de așchiere.** Fișierul mașinii își enumeră regimurile de așchiere sub `edm.conditions`, ca la o mașină EDM cu sârmă. Un regim de așchiere pentru străpungere declară un `gap` (interstițiul de scânteie pe fiecare parte, mai mare de 0 și cel mult 0.5 mm) și poate declara un `undersize` (subdimensionarea electrodului pe fiecare parte pe care o cere, cel mult 1 mm, nu mai mică decât interstițiul); nu declară niciodată un `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine" (wire_diameter este un câmp pentru sârmă; aceasta este o mașină EDM prin străpungere)). Erodarea citește doar interstițiul: vârful electrodului se oprește la această distanță deasupra fundului de erodare.

**Orbite.** O operație Sinker Burn poate executa o orbită la fund. Fișierul mașinii spune ce modele oferă sistemul său de control, sub `edm.orbits` (fiecare cu un `kind` - `circular`, `vector` sau `planetary` - și cu propriul `word` al sistemului de control pentru el), precum și cea mai mare rază de orbită pe care o permite, `edm.max_orbit_radius`. Niciuna nu este presupusă: o mașină care nu enumeră orbite nu acceptă niciuna, iar una care nu declară o valoare maximă nu acceptă niciuna nici ea.

**Postprocesare.** Post-procesorul "Sinker EDM (ISO)" deservește o mașină EDM prin străpungere și este singurul care face asta: orice alt post-procesor se oprește cu "... does not serve ..., a sinker EDM machine" (... nu deservește ..., o mașină EDM prin străpungere). El scrie singur cuvintele de mișcare și preia fiecare cod EDM din `edm.codes` din fișierul mașinii - cuvântul pentru unitate (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, opțional `{f}`) și `end`. Un cod pe care mașina nu îl declară oprește post-procesorul cu un mesaj care numește codul. Scrie un Sinker Burn drept și avansuri laterale aliniate cu o axă pentru un Sinker Side Burn. Un avans lateral trebuie să păstreze un Z constant și o viteză de avans pozitivă. Mașina trebuie să furnizeze `edm.codes.side` cu `{x}`, `{y}`, `{z}` și `{f}`. O mișcare laterală sub rezoluția programului este respinsă. Un regim de așchiere pe care `edm.conditions` al mașinii nu îl enumeră, precum și o orbită, sunt respinse cu un mesaj care le numește. Nu a fost încercat pe un sistem de control EDM real.

**Verificare.** Verdictul programului face așchierea semifabricatului cu suprafața frontală a electrodului, mărită cu interstițiul de scânteie, la fiecare mișcare. Un electrod de tip corp își folosește conturul real; un electrod dreptunghiular își folosește paralelipipedul. Vederea semifabricatului nu desenează încă un electrod de străpungere și spune acest lucru: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (vederea semifabricatului nu are încă un atom pentru electrodul de străpungere - verdictul programului (atomul paralelipiped al motorului pe coloane) evaluează erodarea).

## Sinker Burn

<!-- catalog:examples:start -->
**Exemple**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Vedere laterală a unui electrod care pătrunde într-o cavitate și se retrage.](../../../operation-paths.svg#SinkerBurn)

**Pentru:** erodarea unei cavități de forma suprafeței frontale a electrodului, drept în jos pe Z. Electrodul face deplasări rapide până la planul de apropiere de deasupra punctului de erodare, coboară cu avans până la adâncimea de erodare (vârful lui rămâne la un interstițiu de scânteie deasupra fundului de erodare), opțional execută acolo o orbită pentru a lărgi cavitatea lateral și revine sus prin deplasări rapide. Alegeți-o pentru o cavitate de tip gaură înfundată, o nervură sau un detaliu la care o sculă de frezare nu are capacitatea de a ajunge; o operație înseamnă o singură pătrundere într-un singur punct.

**Selecții:** punctul de erodare se introduce ca X și Y; el este centrul suprafeței frontale a electrodului. O orbită are și rândurile opționale **Orbit start stated** și **Orbit exit stated**, cu coordonate X și Y introduse, pentru începutul și ieșirea din orbită. Un Sinker Side Burn are rândurile **Side move start stated** și **Side move exit stated**. Acestea sunt puncte introduse de la tastatură, nu selecții în fereastra de vizualizare. O pătrundere dreaptă fără orbită nu primește puncte de început sau de ieșire.

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Erodare la X / Erodare la Y | 0 / 0 |
| Geometrie | Regim de așchiere EDM | (gol) - introduceți id-ul regimului de așchiere al mașinii |
| Înălțimi | Plan de apropiere | planul înălțimii de lucru sigure din ciornă |
| Înălțimi | Partea superioară a piesei | partea de sus a modelului |
| Înălțimi | Punct de referință al fundului cavității | partea de jos a modelului |
| Treceri | Adâncime măsurată de la | Partea superioară a piesei (adâncime în jos); sau Fundul cavității (distanță rămasă în sus); sau Vârful electrodului (în jos de la apropiere) |
| Treceri | Adâncime | 5 mm |
| Treceri | Orbită | Niciuna (pătrundere simplă); sau Circulară, Vectorială, Planetară |
| Treceri | Raza orbitei | 0.1 mm când se alege prima dată un model |
| Treceri | Vectori (numai Vectorială) | 4, de la 1 la 72 |
| Treceri | Rotații (numai Planetară) | 1, de la 1 la 20 |
| Avansuri | Avans servo | 50 mm/min |

Nu există o filă Lead in / Lead out (apropiere / îndepărtare): electrodul intră drept în jos.

**Adâncime.** Adâncimea se citește de la punctul de referință pe care îl alegeți: în jos de la partea superioară a piesei, în sus de la punctul de referință al fundului cavității (o distanță rămasă deasupra lui; 0 erodează exact până la el) sau în jos de la planul de apropiere. Oricare ați alege, fundul de erodare nu are voie să treacă de punctul de referință al fundului cavității sau de cel mai de jos punct al modelului și trebuie să se afle sub partea superioară a piesei.

**Orbită.** O orbită circulară parcurge o dată un cerc cu raza orbitei la fundul de erodare; o orbită vectorială iese și se întoarce pe numărul dat de direcții distribuite uniform; o orbită planetară se depărtează în spirală pe numărul dat de rotații, apoi parcurge cercul. Fiecare revine în centru înainte de retragere. Modelul trebuie să fie unul enumerat de mașină, iar raza să se încadreze în valoarea ei maximă.

Notele traseului generat indică adâncimea și punctul de referință, fundul de erodare și Z-ul vârfului, interstițiul de scânteie și punctul de referință al fundului cavității, precum și modelul orbitei, raza și numărul de mișcări.

**Dimensionare pentru degroșare și finisare.** **Electrode pass** selectează un singur electrod, degroșare (subdimensionat) sau finisare (la cotă). Degroșarea și finisarea declară și **Finished cavity X/Y**. Subdimensionarea din regimul de așchiere dimensionează electrodul. Verificarea dimensiunii include de două ori suma dintre interstițiul de scânteie și raza orbitei XY. O degroșare trebuie să rămână în interiorul cavității finite; o finisare trebuie să ajungă la cota acesteia. Distanța vârfului față de fund este subdimensionarea minus raza orbitei. O orbită vectorială de finisare are nevoie de un număr de direcții divizibil cu patru pentru a avea capacitatea de a ajunge la toți cei patru pereți. O orbită care erodează în exces sau lasă finisarea sub cotă este respinsă.

**Straturi și uzură.** **Layer step** poate împărți pătrunderea în straturi. **Measured wear** și **Measured over** declară lungimea pierdută raportată la adâncimea erodată. Ambele valori sunt necesare împreună. Uzura măsurată are prioritate față de rata din regimul de așchiere; fără niciuna dintre ele, erodarea este necompensată. Notele traseului indică rata, pasul straturilor, cel mai adânc vârf comandat și lungimea rămasă a electrodului. Compensarea respectă în continuare verificările pentru fund și pentru lungimea electrodului.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Exemple**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Vedere laterală a unui electrod care pătrunde, se deplasează spre un perete și revine.](../../../operation-paths.svg#SinkerSideBurn)

**Pentru:** deplasarea spre exterior, cu o valoare mică, a unui perete al unei cavități erodate, după pătrundere. Electrodul face o pătrundere ca la Sinker Burn, apoi avansează lateral pe o axă cu valoarea pe care o declarați, revine în centru și urcă prin deplasări rapide. Alegeți-o pentru a face finisarea sau dimensionarea unei laturi a unei cavități cu un electrod realizat subdimensionat; pentru o mărire uniformă pe toate laturile, folosiți în schimb un Sinker Burn cu orbită.

Filele Geometry, Heights și Feeds, precum și **Depth from** și **Depth** din Passes, sunt cele de la Sinker Burn, cu aceleași valori implicite. În locul orbitei, Passes are:

| Filă | Setare | Implicit |
|---|---|---|
| Treceri | Peretele erodat | peretele +X; sau peretele -X, peretele +Y, peretele -Y |
| Treceri | Peretele se deplasează cu | 0.1 mm |
| Treceri | Subdimensionarea electrodului | 0.2 mm (pe fiecare parte) |

**Deplasare admisă.** Electrodul este mai mic decât cavitatea finită cu subdimensionarea lui pe fiecare parte; interstițiul de scânteie folosește deja o parte din aceasta. Deci peretele se poate deplasa cu cel mult subdimensionarea minus interstițiul din regimul de așchiere. O deplasare mai mare ar eroda în piesă și este respinsă cu un mesaj care o numește, nefiind niciodată scurtată automat. Valorile inițiale sunt o ciornă de editat, nu valori pentru mașina dumneavoastră.

Notele traseului generat indică deplasarea și peretele ei, Z-ul de erodare și Z-ul vârfului, subdimensionarea, interstițiul de scânteie și deplasarea admisă rămasă.

Side Burn oferă și **Layer step**, **Measured wear** și **Measured over**. Se aplică numai uzura axială măsurată; rata de uzură din regimul de așchiere singură nu compensează un side burn. Mișcarea laterală și revenirea se execută la ultimul vârf compensat. Uzura laterală nu lungește mișcarea laterală.

## Refuzuri la electroeroziunea prin străpungere

La **Apply** sau la creare, mesajele despre valorile unui side burn (fiecare începe cu "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (o valoare laterală de ... nu deplasează niciun perete - declarați o valoare pozitivă și finită);
- "an electrode undersize of ... per side is not a finite, non-negative number" (o subdimensionare a electrodului de ... pe fiecare parte nu este un număr finit și nenegativ);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (o mișcare laterală de ... spre ... erodează în piesă - depășește subdimensionarea electrodului ... pe fiecare parte);
- odată ce este indicat un regim de așchiere, și refuzurile privind regimul de așchiere și deplasarea admisă enumerate mai jos, la Generate.

La **Generate**, despre mașină și regimul de așchiere (mesajele pentru side burn spun "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (un Sinker Burn erodează pe o mașină EDM prin străpungere; mașina din prindere este un ...);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (operația Sinker Burn nu indică niciun regim de erodare EDM; indicați unul dintre regimurile de erodare ale mașinii, deoarece interstițiul său de scânteiere poziționează electrodul) - introduceți unul în fila Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (mașina nu declară nicio secțiune EDM, deci niciun regim de erodare „...”) - adăugați în fișierul mașinii o secțiune `edm` cu `conditions`;
- "machine ... states no EDM condition \"...\"" (mașina nu declară regimul de erodare EDM „...”) - id-ul nu se află în fișierul mașinii;
- "machine ...: EDM condition \"...\" states no gap" (regimul de erodare EDM „...” nu declară niciun interstițiu) - adăugați interstițiul la acel regim de erodare.

Despre orbită (numai Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (mașina nu listează această orbită în edm.orbits; erodați fără orbită sau alegeți un model oferit de mașină);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (mașina nu declară o rază maximă a orbitei, deci orbita nu poate fi verificată față de aceasta);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (raza orbitei depășește raza maximă a orbitei mașinii);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (o orbită cu această rază nu produce nicio mișcare; indicați o rază pozitivă).

Despre adâncime și electrod (fiecare mesaj începe cu "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (adâncimea indicată nu erodează nimic; indicați o adâncime pozitivă);
- "the servo feed ... must be positive" (avansul servo trebuie să fie pozitiv);
- "the cavity floor datum (...) stands above the work top (...)" (punctul de referință al fundului cavității se află deasupra părții de sus a piesei);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (adâncimea ajunge la Z, dincolo de punctul de referință al fundului cavității) - erodați mai puțin adânc sau coborâți punctul de referință, în cazul în care cavitatea este într-adevăr mai adâncă;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (adâncimea ajunge la Z, dincolo de fundul modelului);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (fundul erodării nu intră în piesă);
- "the approach plane Z ... must stand above the work top Z ..." (planul de apropiere trebuie să se afle deasupra părții de sus a piesei) - ridicați planul de apropiere în fila Heights;
- Un interstițiu de scânteiere la fel de mare ca adâncimea de erodare: erodați mai adânc sau alegeți un interstițiu mai mic, astfel încât electrodul să intre în piesă.
- O erodare mai adâncă decât lungimea electrodului: folosiți un electrod mai lung sau erodați mai puțin adânc, astfel încât portelectrodul să rămână deasupra piesei.

Despre deplasarea admisă a erodării laterale (fiecare mesaj începe cu "sinker side burn:"):

- Un interstițiu mai mare decât subdimensionarea electrodului: alegeți un regim de erodare al cărui interstițiu se încadrează în subdimensionare.
- O deplasare mai mare decât subdimensionarea minus interstițiul: deplasați peretele mai puțin sau folosiți un electrod cu o subdimensionare mai mare.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (o operație Sinker Side Burn se deplasează pe o singură axă și nu acceptă orbită; pentru orbită folosiți Sinker Burn).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
