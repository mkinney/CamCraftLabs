> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Post-procesați o lucrare Agie Classic Cut 2S

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

CamCraft scrie direct conturul nominal, manifestul de resurse și scriptul piesei. Lucrarea se deschide cu zero pași de eroziune. Aceasta solicită oțel pentru matrițe la rece (material 0001), sârmă Berco Cut de 0.25 mm și o finisare țintă de Ra 0.30 µm. Verificați tehnologia de lucru efectivă pe sistemul de control instalat înainte de a atribui orice etapă de așchiere. Sistemul de control calculează offseturile și tăierile de finisare. Previzualizarea CamCraft la centrul sârmei folosește un interstițiu reprezentativ de finisare de 0.005 mm.

## Post-procesați din spațiul de lucru Wire EDM

1. Montați **AGIECUT Classic 2S (template)** ca mașină a amplasării. În editorul de mașină, deschideți **EDM** și adăugați un regim de așchiere cu identificatorul **AGIE_QN2**, rolul **rough** (degroșare), diametrul sârmei **0.25 mm** și interstițiul de previzualizare **0.005 mm**. Aplicați această modificare mașinii montate. Alegeți **Agie Wire EDM (AgieVision)** în selectorul de post-procesor.
2. Definiți un semifabricat dreptunghiular aliniat la axe de cel mult 350 × 250 mm în plan. Alegeți o grosime a semifabricatului de 15, 20, 40 sau 80 mm. Semifabricatul și originea de lucru împreună trebuie să se încadreze în aceste dimensiuni. Verificați punctul de referință de lucru instalat și cursa disponibilă pe fiecare axă, pe sistemul de control Agie Control. CamCraft refuză profilele cu o limită declarată de cursă pe X sau Y, deoarece previzualizarea sa nu poate verifica întregul traseu rezident față de acea limită. Plasați prima origine de lucru, nerotită, pe partea superioară a semifabricatului. Poziția sa XY determină coordonatele lucrării.
3. Folosiți o singură piesă de prelucrat modelată și creați o operație **Wire Contour**. Pentru două până la nouă poansoane pe același semifabricat, urmați **Grupați poansoanele capturate** de mai jos. Pentru o deschidere de matriță, urmați **Selectați o deschidere de matriță** de mai jos. Pentru două deschideri într-o singură placă, urmați **Grupați două deschideri de matriță într-o singură placă** de mai jos. Pentru un poanson, selectați modelul complet al poansonului. Folosiți un poanson cu laturi drepte, pereți verticali și capete plane la planurile semifabricatului. Fețele înclinate ale suprafeței sunt acceptate. Lăsați cel puțin 0.4 mm de semifabricat în jurul poligonului nominal. Colțurile ascuțite pot necesita mai mult semifabricat: post-procesorul verifică de asemenea intersecția celor două linii cu offset ale fețelor suprafeței și sârma baleiată la acel colț. CamCraft verifică fiecare colț cu offsetul de degroșare măsurat pentru grosimea selectată a semifabricatului. Marginea de semifabricat include raza sârmei de 0.125 mm. Unele contururi reintrante sunt acceptate. Un colț interior strâns eșuează dacă offsetul de degroșare pentru grosimea selectată a semifabricatului lasă mai mult de 0.002 mm la vârful nominal. Segmentele scurte și fețele suprafeței apropiate eșuează dacă traseele adiacente de degroșare s-ar putea întâlni. Poansonul trebuie să aibă o față exterioară a suprafeței dreaptă, care să permită ca lead-ul să rămână complet pe partea de deșeu. Corpurile suplimentare, subprofilurile selectate, găurile și treptele sunt refuzate. Selectați o sârmă de 0.25 mm și regimul de așchiere **AGIE_QN2**. Setați planurile de lucru la partea superioară și inferioară a semifabricatului și specificați cum este capturat poansonul. Setarea de capturare confirmă susținerea poansonului atunci când este eliberat. Mențineți sârma verticală. Conicitatea, prelucrarea în patru axe, erodarea completă a materialului (fără miez), trecerile de finisare explicite, punțile și modelele de dispozitive de prindere nu sunt acceptate.
4. Plasați centrul unei găuri preforate de înfilare de 2 mm în deșeu. Întreaga gaură trebuie să fie în interiorul semifabricatului. Permiteți o apropiere perpendiculară spre interiorul unei fețe drepte a suprafeței, cu cel puțin 3 mm de lead și cel puțin 3 mm de față dreaptă a suprafeței de fiecare parte a intrării. Generați operația.
5. Deschideți **Post**, alegeți **One program** și păstrați setările generale ale post-procesorului la valorile implicite. Sub **Wire EDM technology**, setați **Separation cut length (mm)** (lungimea tăieturii de separare) la **1.0**. Pentru un contur închis, zero lasă separarea nespecificată și blochează post-procesorul. Pentru o tăiere deschisă, consultați **Post-procesați o tăiere deschisă dreaptă**. Această lungime se aplică segmentului de separare pe care îl generează Agie Control. Verificați poziția, tăierile de finisare și secvența de eliberare a acestuia în previzualizarea lucrării de pe sistemul de control. Introduceți folderul părinte și un **Job folder name** nou, cum ar fi `PUNCH40`. Folosiți până la opt litere majuscule sau cifre, începând cu o literă. Post-procesorul publică întregul director după validare. Pentru a păstra o lucrare anterioară, dați celei noi un alt nume.

### Selectați o deschidere de matriță

Folosiți o placă reținută cu grosimea de 20 mm, cu o deschidere străpunsă, capace plane și pereți verticali. Alte grosimi de placă sunt refuzate: sistemul de control a verificat ciclul de matriță numai la 20 mm. În fila **Geometry** a operației de contur Wire Contour, alegeți **Edges** și faceți dublu clic pe o muchie a marginii superioare a deschiderii pentru a prelua toată marginea sau faceți Ctrl+click ori Shift+click pe muchiile ei conectate, una câte una. Setați partea sârmei la **Die** și setați **Freed piece captured** atunci când amplasarea reține miezul eliberat. CamCraft compară marginea selectată cu deschiderea pe toată înălțimea plăcii. Un buzunar înfundat, o muchie exterioară sau o margine incompletă sunt refuzate.

Colțurile racordate ale unui corp solid (un model STEP) se scriu ca arce. CamCraft citește fiecare arc înapoi din caroiajul modelului, așa cum face Wire Contour, iar obiectul ISO are aceleași `G03` block-uri ca pentru un desen tehnic al deschiderii. Atunci se aplic condițiile din **Deschidere de matriță dintr-un chain DXF de linii și arce**. Dacă arcele nu pot fi scrise, CamCraft folosește fațetele ca pereți drepți, iar o respingere spune și de ce arcele nu au fost scrise.

O deschidere de pereți drepți trebuie să fie convexă. Sistemul de control compensează o matriță spre interiorul deschiderii, astfel încât fiecare colț al deschiderii este un colț interior al plăcii. Fiecare colț eșuează dacă offsetul de degroșare al rândului de 20 mm (0.245 mm) lasă mai mult de 0.002 mm la vârful nominal. Un colț perpendicular eșuează. Fațetele unui caroiaj, ca la capetele fațetate din exemplu, sunt acceptate când sunt destul de lungi pentru a-și ține colțurile de degroșare separate. Lăsați cel puțin 0.4 mm de placă și semifabricat între fiecare perete și marginea semifabricatului.

Plasați gaura completă de înfilare de 2 mm în interiorul deschiderii. CamCraft intră pe cel mai apropiat perete drept care are cel puțin 3 mm de lead de la gaură și cel puțin 3 mm de perete drept de fiecare parte a intrării perpendiculare. Punctul de intrare rămâne la cel puțin 0.4 mm de fiecare alt perete. Obiectul ISO enumeră deschiderea nominală în sens antiorar de la intrare, iar scriptul de amplasare indică partea matriței (`c_die`).

### Grupați două deschideri de matriță într-o singură placă

Folosiți o placă reținută cu exact două deschideri străpunse, o singură amplasare, semifabricat de 20 mm și același regim de așchiere de sârmă **AGIE_QN2** pentru ambele operații. Placa trebuie să fie singurul model, fără niciun desen tehnic plasat. Creați câte o operație **Wire Contour** pentru fiecare deschidere. Selectați marginea superioară a fiecărei deschideri, introduceți propria sa gaură de înfilare în interiorul acelei deschideri și confirmați capturarea pentru miezul acesteia. Fiecare deschidere trebuie să respecte regulile din **Selectați o deschidere de matriță** de mai sus. Lăsați o bandă liberă de placă de-a lungul axei X sau Y între cele două zone de așchiere. Zona de așchiere a fiecărei prelucrări include deschiderea, gaura sa de înfilare, lead-ul de 3 mm, cel mai îndepărtat colț de degroșare și raza sârmei de 0.125 mm. Generați ambele operații și post-procesați într-un folder de lucrare nou, cu un nume de până la șapte caractere. CamCraft refuză un poanson și o matriță într-un singur grup, aceeași deschidere selectată de două ori, o placă cu un alt număr de deschideri și AGIE_BERCO_RA035.

Rulați exemplul original cu două deschideri din rădăcina proiectului.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Folderul `DUODI20` conține două fișiere ISO, unul SBR și unul SBL. Prelucrarea din stânga `CUT1` înfilează la X−35.5 Y0. Prelucrarea din dreapta `CUT2` înfilează la X24.5 Y0. Ambele prelucrări indică partea matriței (`c_die`) și se referă la o calitate CCB030. Atribuiți rândul TECCUT fiecărei prelucrări.

La verificarea offline pe sistemul de control, fiecare prelucrare a afișat **Matrijs** și `CCB030[4]` după TECCUT, cu offseturi de 0.245, 0.155, 0.140 și 0.134 mm în interiorul deschiderii sale. Verificarea formală nu a raportat nicio eroare. Trasarea a executat mai întâi așchierea trecerii principale a ambelor deschideri, apoi cele două separări de 1 mm, apoi cele trei tăieri de finisare ale `CUT1` și cele trei tăieri de finisare ale `CUT2`. Nicio mișcare de așchiere nu a traversat placa între deschideri. Susțineți ambele miezuri înainte ca sistemul de control să elibereze fiecare secțiune de separare. Verificați fiecare offset spre interior și eliberarea ambelor miezuri în previzualizarea sistemului de control înainte de a rula lucrarea.

<a id="qn2-offsets-by-stock-thickness"></a>

### Offseturi QN2 după grosimea semifabricatului

Agie Control a calculat aceste offseturi la centrul sârmei pe fețele exterioare drepte ale suprafeței unui poanson dreptunghiular sintetic. Toate cotele sunt în milimetri. Lucrarea AgieVision trimite geometria nominală. Tehnologia rezidentă aplică fiecare offset. Revizuirea post-procesorului denumește offseturile pentru grosimea selectată. Verificați-le în sistemul de control înainte de GRAFICHECK și FORMALCHECK.

| Grosimea semifabricatului | Degroșare | Tăiere de finisare 1 | Tăiere de finisare 2 | Tăiere de finisare 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Verificarea distanței de siguranță rotunjește în sus offsetul de degroșare plus raza sârmei până la următoarea zecime de milimetru. Pentru aceste patru grosimi, aceasta dă 0.4 mm pe o față dreaptă a suprafeței. La un colț ascuțit, post-procesorul verifică separat îmbinarea în unghi pentru acea grosime. Alte grosimi sunt refuzate. Acestea necesită propriile măsurători pe sistemul de control.

### Solicitați Ra 0.35 µm pentru un poanson de 20 mm

Pentru un poanson cu poligon închis din oțel pentru matrițe la rece de 20 mm, puteți solicita calitatea **CCB035** în locul calității CCB030. Adăugați un regim de așchiere al mașinii montate cu identificatorul **AGIE_BERCO_RA035**, rolul **rough** (degroșare), diametrul sârmei **0.25 mm** și interstițiul de previzualizare **0.005 mm**. Selectați **AGIE_BERCO_RA035** în câmpul de regim de așchiere al operației Wire Contour. Fișierul de proiect păstrează selecția. Lucrarea solicită **Ra 0.35**, **Te 1.50** și **Tkm 1.00**, cu opțiunea de viteză (**Snelheid** pe sistemul de control) activată și celelalte două opțiuni dezactivate. Lucrarea nu activează nicio tehnologie: după import, prelucrarea afișează **CCB035[0]**. Toate celelalte fișiere ale lucrării sunt aceleași ca pentru CCB030.

Pe sistemul de control offline, antetul TECCUT pentru această cerere afișează **TYPE:VS**, iar TECCUT preselectează tehnologia Ra 0.35 **`estbca25nsn060b035020`**. Identificați tehnologia după acest nume. Numărul din prima coloană TECCUT este o distanță de potrivire care se modifică în funcție de cerere; nu este un număr de rând. Cu această tehnologie atribuită, lucrarea are **5 treceri** (așchierea principală și patru tăieri de finisare) la aceste offseturi: **0.234, 0.189, 0.154, 0.139 și 0.129 mm**. Ultima tăiere de finisare se execută în direcția așchierii principale și se termină pe fața conturului. Dacă antetul, tehnologia preselectată, numărul de treceri sau offseturile diferă, opriți-vă și nu efectuați așchierea. Ra este valoarea solicitată; doar o așchiere fizică poate măsura suprafața.

CamCraft refuză AGIE_BERCO_RA035 pentru alte grosimi ale semifabricatului, o deschidere de matriță, o tăiere deschisă, un grup de poansoane și un cerc sau o pistă DXF. Nu se scrie niciun fișier. Folosiți AGIE_QN2 pentru acele lucrări.

Rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` într-un director `FINE20` nou.

### Solicitați Cobra Cut D 0.25 mm pentru un poanson de 40 mm

Pentru un poanson poligonal închis în oțel de matriță la rece de 40 mm, puteți folosi sârmă Cobra Cut D 0.25 mm. Adăugați un regim de așchiere al mașinii montate cu rolul **rough** (degroșare), diametrul sârmei **0.25 mm** și interstițiul de previzualizare **0.005 mm** și selectați-l în câmpul pentru regimul de așchiere din Wire Contour (contur cu fir). Fiecare regim de așchiere solicită propriul nume de calitate:

| Regim de așchiere | Calitate | Cerere | Treceri | Offseturi în mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, trei opțiuni dezactivate | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, trei opțiuni dezactivate | 3 | 0.245, 0.165, 0.140 |

Atât piesa, cât și prelucrarea setează sârma **Cobra Cut D 0.25**. Lucrarea păstrează separarea de 1 mm. CamCraft folosește primul offset al calității pentru verificările sale de distanță de siguranță la degroșare. Offseturile provin din două lucrări sintetice offline. Acestea sunt valori de mișcare; doar o piesă fizică poate măsura suprafața. Înainte de a atribui TECCUT, verificați că sistemul de control afișează Cobra Cut D 0.25, calitatea solicitată și numărul de treceri. Dacă vreuna diferă, opriți-vă și nu efectuați așchierea.

CamCraft refuză AGIE_COBRA_RA030 și AGIE_COBRA_RA070 pentru alte grosimi ale semifabricatului, o deschidere de matriță, o tăiere deschisă, un grup de poansoane și un cerc sau o pistă DXF. Nu se scrie niciun fișier.

## Încercați poansonul sintetic

Din rădăcina proiectului, rulați scriptul furnizat cu o versiune locală CamCraft desktop CLI.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Scriptul importă un poanson rectangular original de 40 × 20 × 20 mm, îl plasează într-un semifabricat de 80 × 60 × 20 mm și setează punctul de introducere a sârmei la X−30 Y0. Apelul său de post-procesor selectează așchierea de separare cu `options: {separationLengthMm: 1.0}`. Partea superioară a semifabricatului este Z0 în lucrare. Directorul `PUNCH40` conține conturul nominal în `PUNCH40.ISO`, referința sa de import în `PUNCH40.SBR` și piesa, punctul de pornire și calitatea solicitată în `PUNCH40.SBL`. Destinațiile existente sunt refuzate. Editați numele de ieșire al scriptului pentru a crea o altă lucrare.

Pentru o intrare oblică, rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` cu o destinație `POLY20` nouă. Acest poanson pentagonal are o față de intrare cu pantă 3:4. Gaura sa de introducere a sârmei de la X−20.5 Y6 se apropie de X−12.5 Y0 perpendicular pe mijlocul acelei fețe.

Rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` pentru o față de intrare 7:10. Lucrarea `SLOPE20` păstrează gaura burghiată la X−20.5 Y6. Intrarea sa perpendiculară cade între coordonate ISO cu cinci zecimale. CamCraft poate muta intrarea cu până la 0.00001 mm spre deșeu, păstrând lead-ul, spațiul de separare și distanța de siguranță a trecerii de degroșare. Ambele lucrări se deschid cu zero pași de eroziune, la fel ca lucrarea rectangulară.

Rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` pentru o crestătură reentrantă cu lățimea de 20 mm și adâncimea de 1 mm. Lucrarea `NOTCH20` intră la X−20 Y0 din gaura de la X−30 Y0. Vârful nominal al crestăturii este la X0 Y9. Lucrarea se deschide cu zero pași de eroziune, la fel ca celelalte lucrări.

Rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` pentru o deschidere de matriță. Scriptul selectează marginea superioară completă a unei plăci de 60 × 60 × 20 mm într-un semifabricat de 70 × 70 × 20 mm. Deschiderea cu 38 de laturi are pereți drepți la X±12.5 și capete semicirculare fațetate. Lucrarea `DIE20` intră în perete la X−12.5 Y0 din gaura de la X−5.5 Y0. Se deschide cu zero pași de eroziune. Scriptul său de amplasare este amplasarea de poanson cu partea de matriță.

## Grupați poansoanele capturate

Folosiți o singură amplasare cu semifabricat de 20 mm și două până la nouă poansoane modelate complete. Creați un **Wire Contour** pentru fiecare poanson. Selectați modelul poansonului, partea sârmei **Punch** și aceeași sculă de sârmă și același regim de așchiere **AGIE_QN2** pentru toate. Dați fiecărei operații propria gaură de introducere a sârmei și confirmați captura separat pentru fiecare poanson. Fiecare model trebuie să fie poansonul unei singure operații. Un alt model, un desen tehnic plasat, o deschidere de matriță, o tăiere deschisă sau o a zecea operație sunt refuzate.

Păstrați o bandă liberă de-a lungul axei X sau Y între zonele complete de tăiere ale fiecărei perechi de poansoane, inclusiv între două poansoane care nu sunt adiacente în program. Zona fiecărui poanson include corpul solid, gaura de introducere a sârmei, lead-ul de 3 mm, cel mai îndepărtat colț de degroșare al rândului de 20 mm și raza sârmei de 0.125 mm. CamCraft refuză lucrarea când două zone nu sunt separate, iar mesajul numește cele două prelucrări. Această verificare poate refuza unele aranjamente imbricate sau diagonale sigure.

Alegeți un nume nou de lucrare de cel mult șapte litere și cifre. Post-procesorul adaugă o cifră la nume pentru fiecare obiect ISO, de exemplu `PAIR201.ISO` și `PAIR202.ISO`. Singurul SBR enumeră toate obiectele ISO, iar singurul SBL are un singur grup cu prelucrările `CUT1`, `CUT2` și așa mai departe în ordinea din program. Toate prelucrările folosesc originea semifabricatului și aceeași calitate solicitată. Fiecare prelucrare se deschide cu zero pași de eroziune. Atribuiți TECCUT fiecărei prelucrări. În previzualizarea sistemului de control, verificați secvența de profil și separare și gaura de introducere a sârmei a fiecărei prelucrări. Sistemul de control poate finaliza trecerile de profil ale tuturor poansoanelor înainte de a începe așchierile lor de separare.

Rulați exemplul original din rădăcina depozitului:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Poansonul rectangular din stânga pornește de la X-30 Y0. Poansonul cu cinci laturi din dreapta pornește de la X1 Y0. Copiați împreună toate cele patru fișiere din directorul `PAIR20`.

Exemplul cu trei poansoane scrie o lucrare `TRIO20` cu cinci fișiere. Exemplul tip grilă plasează nouă poansoane rectangulare la un pas de 32 mm pe un semifabricat de 120 × 100 × 20 mm și scrie unsprezece fișiere în directorul `NINE20`. Fiecare poanson pornește la 13 mm la stânga centrului său.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Post-procesați o tăiere deschisă dreaptă

Folosiți oțel de matriță la rece de 20 mm, Berco Cut 0.25 mm și AGIE_QN2. Modelați corpul solid păstrat ca o prismă pe toată înălțimea. Selectați muchia dreaptă a peretelui, paralelă cu X sau Y, care ajunge la fețele opuse ale semifabricatului rectangular. În **Geometry**, alegeți **Left** sau **Right** astfel încât tăietura să se afle pe partea deșeului pe măsură ce este parcurs chain-ul selectat. Debifați **Start hole stated**. Post-procesorul AgieVision prelungește fiecare capăt al așchierii nominale cu 4 mm în zona de așchiere în gol. Folosește o apropiere perpendiculară separată la fiecare capăt.

Fixați cu bride ambele piese rezultate în mod independent. Păstrați bridele departe de întregul traseu al sârmei, de prelungirile de 4 mm și de ambele apropieri de 3 mm. Trecerea de degroșare detașează bucata tăiată înainte de încă trei tăieri de finisare. Dacă folosiți doar un colector, bucata tăiată se poate mișca. Centrați semifabricatul pe mijloacele curselor X și Y instalate. În **Passes**, confirmați **Both pieces clamped through all passes** și **Stock centered in installed XY travel**. Post-procesorul verifică prelungirile de așchiere în gol, punctele de apropiere, originea lucrării și anvelopa sârmei față de cursa centrată de 350 × 250 mm. Folosește offsetul de degroșare al rândului de 20 mm (0.245 mm) plus raza sârmei de 0.125 mm. Folosiți o distanță de siguranță la ieșire de 3.6 mm sau mai mică.

Alegeți **Agie Wire EDM (AgieVision)**, setați **Separation cut length (mm)** la zero și alegeți un director de ieșire nou. Sistemul de control alternează sensul de deplasare de-a lungul piesei la treceri succesive. După TECCUT, cele patru treceri ale rândului de 20 mm au un offset de 0.245, 0.155, 0.140 și 0.134 mm spre deșeu. Inspectați verificarea formală și cele patru treceri de așchiere trasate înainte de prelucrare.

Rulați oricare dintre exemplele originale din rădăcina depozitului:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Exemplele selectează laturi opuse ale unui semifabricat sintetic de 80 × 60 × 20 mm. Fiecare scrie o singură lucrare AgieVision, numită `LOWER20` sau `UPPER20`. Fiecare lucrare se deschide cu zero pași de eroziune și fără așchiere de separare. Lucrarea din stânga are latura `c_left`, iar lucrarea din dreapta are `c_right`. Punctul de intrare `stp1` și punctul de ieșire `stp2` sunt la 4 mm dincolo de fețele opuse ale semifabricatului și la 3 mm spre partea deșeului față de linie. Atribuiți rândul TECCUT corespunzător pe sistemul de control înainte de verificarea formală.

## Poanson dintr-un cerc sau dintr-o pistă DXF

Creați un semifabricat paralelipipedic cu grosimea de 20 mm, importați un profil DXF și plasați-l pe partea superioară a semifabricatului. Creați un poanson **Wire Contour** vertical capturat. În **Geometry**, selectați chain-ul închis al conturului poansonului. Chain-ul trebuie să fie o entitate DXF `CIRCLE` sau o pistă formată din două linii drepte și două entități `ARC` semicirculare tangente cu aceeași rază. Laturile drepte trebuie să aibă o lungime de cel puțin 6 mm. Celelalte elemente geometrice ale desenului tehnic trebuie să rămână departe de așchiere.

Generatorul și legile pentru sârmă folosesc un poligon care încadrează fiecare arc real la cel mult 0.000025 mm. Obiectul ISO AgieVision conține arcele nominale: fraze `G03` cu centrele exacte ale arcelor ca valori incrementale `I` și `J`. Sistemul de control aplică propriul offset al sârmei. Scriptul de amplasare este cel al poansonului modelat.

Lucrarea AgieVision are următoarele limite:

- Conturul tip pistă are laturi drepte paralele cu X sau Y. Plasați gaura de introducere a sârmei la cel puțin 3 mm în exteriorul unei laturi drepte, cu cel puțin 3 mm din acea latură de fiecare parte a intrării perpendiculare.
- Cercul are o rază de la 6 la 15 mm. Plasați gaura de introducere a sârmei pe o rază orizontală sau verticală, la cel puțin 3 mm dincolo de cerc. Obiectul ISO începe în acel punct al cercului și are două semicercuri. Sistemul de control aplică separarea de 1 mm de-a lungul cercului.
- Centrele, raza și capetele arcelor trebuie să se afle pe grila ISO cu cinci zecimale.
- Semifabricatul trebuie să aibă cel puțin 0.4 mm dincolo de fiecare extrem al arcului, iar gaura completă trebuie să fie în interiorul semifabricatului. Restul desenului tehnic trebuie să rămână în afara aceleiași zone.

Deschiderile de matriță cu arce, alte înălțimi ale semifabricatului și grupurile sunt refuzate. Rulați exemplele originale din rădăcina repository-ului, fiecare cu o destinație nouă:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Lucrarea `RACE20` are un contur tip pistă R10, deplasat și rotit cu 90 de grade, cu centrele capetelor la X−6 Y1 și X10 Y1. Lucrarea `CIRCLE20` are un cerc R10 cu gaura la X−17 Y0. Lucrarea `NORTH15` are un cerc R15 cu gaura la X0 Y22.

## Poanson dintr-o buclă DXF convexă de linii și arce tangente

Un chain DXF închis din entități `LINE` și `ARC` care nu este un cerc sau un contur tip pistă poate fi, de asemenea, un poanson. Selectați chain-ul ca pentru un contur tip pistă. Se aplică următoarele condiții:

- Fiecare îmbinare trebuie să fie tangentă, iar bucla trebuie să fie convexă: fiecare arc se rotește în sens antiorar în jurul poansonului, cu cel mult 180 de grade. Arcele pot avea raze diferite, de la 0.5 la 20 mm.
- Bucla are cel puțin o latură dreaptă și cel mult 128 de segmente.
- Cel puțin o latură dreaptă este paralelă cu X sau Y. Plasați gaura de introducere a sârmei la cel puțin 3 mm în exteriorul acelei laturi, cu cel puțin 3 mm din acea latură de fiecare parte a intrării perpendiculare. Celelalte laturi pot fi oblice.
- Toate îmbinările și centrele arcelor trebuie să se afle pe grila ISO cu cinci zecimale. Post-procesorul verifică exact pătratul razei la ambele capete ale fiecărui arc și direcția tangentei la fiecare îmbinare, în unități ale grilei.
- Semifabricatul trebuie să aibă cel puțin 0.4 mm dincolo de fiecare extrem al buclei, iar gaura completă trebuie să fie în interiorul semifabricatului. Restul desenului tehnic trebuie să rămână în afara aceleiași zone.

Generatorul și legile pentru sârmă folosesc un poligon cu până la 2,048 (două mii patruzeci și opt) de vârfuri care încadrează fiecare arc real la cel mult 0.000025 mm. Obiectul ISO AgieVision păstrează fiecare punct final nominal și centru al arcului. Sistemul de control aplică propriul offset al sârmei fiecărui arc și fiecărui segment drept.

Rulați exemplele originale din rădăcina repository-ului, fiecare cu o destinație nouă:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Lucrarea `ROUND20` are patru arce de colț cu raze alternante de 6 și 4 mm și gaura la X0 Y−21. Lucrarea `THREEARC` are trei arce de R5 care se întind pe aproximativ 143.13, 126.87 și 90 de grade, o latură dreaptă oblică și gaura la X12 Y−12.

## Deschidere de matriță dintr-un chain DXF de linii și arce

Un chain DXF închis din entități `LINE` și `ARC` poate fi o deschidere de matriță într-o placă de 20 mm. Deschiderea poate fi reintrantă: porțiuni ale plăcii pot ieși în interiorul ei. Setați partea sârmei la **Die**, selectați chain-ul ca pentru un poanson, plasați gaura de introducere a sârmei în interiorul deschiderii și setați **Freed piece captured**. Se aplică următoarele condiții:

- Fiecare arc se îmbină tangențial cu vecinii săi. Doar doi pereți drepți se pot întâlni într-un colț ascuțit.
- Un colț ascuțit în care placa iese în deschidere este acceptat: sistemul de control rotește sârma în jurul lui. Un colț interior ascuțit al plăcii eșuează dacă offsetul de degroșare (0.245 mm) lasă mai mult de 0.002 mm la vârf. Folosiți o racordare acolo.
- Un arc care se rotește în sens antiorar în deschiderea antiorară (o racordare interioară a plăcii) trebuie să aibă o rază mai mare decât offsetul de degroșare, 0.245 mm. Sistemul de control nu refuză un arc mai mic: omite acel arc din fiecare trecere al cărei offset este mai mare și taie un colț ascuțit. CamCraft îl refuză. Toate arcele au raze de la 0.5 la 20 mm.
- Pereții care nu sunt vecini rămân la o distanță mai mare de două offseturi de degroșare plus cel mai lung colț de degroșare, aproximativ 1 până la 1.2 mm.
- Cel puțin un perete drept este paralel cu X sau Y. Plasați gaura în interiorul deschiderii, la cel puțin 3 mm de acel perete, cu cel puțin 3 mm din perete de fiecare parte a intrării perpendiculare. Întreaga gaură de 2 mm se află la mai mult de 1 mm de fiecare perete, iar lead-ul drept rămâne la mai mult de 0.4 mm de orice alt perete. CamCraft intră pe cel mai apropiat astfel de perete.
- Toate punctele de îmbinare și centrele arcelor trebuie să se afle pe grila ISO cu cinci zecimale, cu pătratele razelor egale la ambele capete ale fiecărui arc. Sistemul de control mută centrul unui arc ale cărui raze diferă ușor și nu desenează niciun traseu când diferă mai mult.
- Lăsați cel puțin 0.4 mm de placă între fiecare perete și extrem al arcului deschiderii și marginea semifabricatului. Celelalte elemente geometrice ale desenului tehnic nu trebuie să atingă deschiderea și nici să intre în ea.

Obiectul ISO enumeră deschiderea nominală în sens antiorar de la intrare cu fraze `G01`, `G02` și `G03` și centre incrementale `I`/`J`. Scriptul de amplasare este amplasarea pentru matriță (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Lucrarea `REENT20` are colțuri R2, un dinte cu două vârfuri ascuțite pe peretele din dreapta, o limbă cu vârf rotund R4 pe peretele de sus și gaura la X0 Y−7. Pe o copie offline a software-ului sistemului de control, lucrarea s-a importat cu zero pași, a preluat rândul TECCUT pentru 20 mm și a trecut de FORMALCHECK. Graficul a arătat trecerea de degroșare în interiorul deschiderii, un arc concentric pentru fiecare racordare, o întoarcere rotundă la fiecare vârf al dintelui și separarea de 1 mm înainte de intrare.

## Deschideți lucrarea în Agie Control

Păstrați împreună toate fișierele din directorul lucrării. Un grup de poansoane are câte un obiect ISO pentru fiecare prelucrare: importați-le pe fiecare. În managerul de fișiere al sistemului de control, deschideți **Imp/exp** și importați obiectul ISO în **ISO Sys**. Apoi importați fișierul SBL în **SBL Sys**, păstrând fișierul SBR corespunzător lângă SBL. În lista de piese de prelucrat, alegeți **New workpiece → Script Files**, selectați SBL-ul importat și confirmați cu **OK**.

Selectați piesa nou creată. După un import repetat, o piesă anterioară își poate păstra pașii de prelucrare. Potriviți geometria ISO și gaura de introducere a sârmei ale noii lucrări cu amplasarea. Verificați că noua lucrare afișează **[0]**. În acest moment, **FORMALCHECK** ar trebui să raporteze tehnologie nedefinită.

1. Deschideți **Work Details** pentru noua lucrare. Verificați oțelul **0001**, sârma **Berco Cut 0.25**, înălțimea semifabricatului pe care ați selectat-o (**15**, **20**, **40** sau **80 mm** pentru un poanson, **20 mm** pentru o matriță) și calitatea efectivă a lucrării. Valorile **CCB030** solicitate sunt **Ra 0.30**, **Te 1.50** și **Tkm 1.00**, cu trei opțiuni dezactivate. Pentru **CCB035**, valoarea Ra solicitată este **0.35**, iar opțiunea de viteză este activată. Verificați cele două opțiuni pe care le afișează sistemul de control. O calitate rezidentă cu același nume poate conține valori diferite.
2. Dacă vreuna dintre valorile vizibile diferă, folosiți **Quality → Define** pe această lucrare pentru a selecta valorile solicitate. Confirmați setările efective înainte de a continua.
3. Deschideți **Technology**, selectați **TECCUT** și alegeți **Assign** pe rândul corespunzător. Inspectați pașii generați. Offseturile de degroșare și de finisare trebuie să corespundă cu rândul pentru grosimea selectată a semifabricatului din [Offseturi QN2 după grosimea semifabricatului](#qn2-offsets-by-stock-thickness), în această ordine. Raportul post-procesorului menționează aceleași patru offseturi. Pentru **CCB035**, verificați în schimb numele tehnologiei și cele cinci offseturi de sub **Solicitați Ra 0.35 µm pentru un poanson de 20 mm**. O placă de matriță și o tăiere deschisă au întotdeauna grosimea de 20 mm, deci folosesc rândul de 20 mm. Pentru semifabricatul de 20 mm, offseturile sunt **0.245, 0.155, 0.140 și 0.134 mm**.
4. Rulați **FORMALCHECK**. Inspectați erorile și avertismentele. Salvați piesa și rulați **GRAFICHECK**. Verificați punctul de referință XY instalat și cursa, apropierea din gaură și compensarea: în exteriorul unui poanson, în interiorul unei deschideri de matriță. Verificați secțiunea de separare de 1 mm, secvența tăierilor de finisare și suportul pentru eliberarea poansonului sau a miezului. CamCraft nu programează o pauză manuală înainte de tăierea secțiunii de separare.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=ro&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=ro&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).
