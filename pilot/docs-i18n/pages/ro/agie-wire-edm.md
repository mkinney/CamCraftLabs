> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația reală, mergeți la <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Trimiteți prin post un job Agie Classic Cut 2S

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă se deosebește de pagina în engleză, pagina în engleză este cea corectă.

CamCraft scrie direct conturul nominal, manifestul de resurse și scriptul piesei. Jobul începe cu zero pași de eroziune. Cere oțel pentru matrițe la rece (material 0001), sârmă Berco Cut 0.25 mm și o finisare țintă Ra 0.30 µm. Verificați tehnologia de lucru efectivă pe comanda CNC instalată înainte de a atribui vreun pas de așchiere. Comanda calculează compensările și tăierile. Previzualizarea CamCraft cu centrul sârmei folosește un interval reprezentativ de finisare de 0.005 mm.

## Trimiteți prin post din spațiul de lucru Wire EDM

1. Montați **AGIECUT Classic 2S (template)** ca mașină de amplasare. În editorul de mașini, deschideți **EDM** și adăugați un regim de așchiere cu ID **AGIE_QN2**, rolul **rough**, diametrul sârmei **0.25 mm** și intervalul de previzualizare **0.005 mm**. Aplicați această modificare mașinii montate. Alegeți **Agie Wire EDM (AgieVision)** în selectorul de post.
2. Definiți un semifabricat dreptunghiular, aliniat pe axa mașinii, de cel mult 350 × 250 mm în plan. Alegeți o grosime a semifabricatului de 15, 20, 40 sau 80 mm. Semifabricatul și originea piesei trebuie să încapă împreună în acest interval. Verificați punctul de referință instalat al piesei și cursa axelor mașinii disponibilă pe sistemul de control Agie Control. CamCraft refuză profilurile cu o limită declarată de cursă X sau Y, pentru că previzualizarea lui nu poate verifica traseul complet resident față de acea limită. Puneți prima origine a piesei, nerotită, pe fața superioară a semifabricatului. Poziția ei XY determină coordonatele jobului.
3. Folosiți o singură piesă de prelucrat modelată și creați **Wire Contour**. Pentru două până la nouă pagini pe același semifabricat, urmați mai jos **Grupoți paginile prinse**. Pentru o deschidere de matriță, urmați mai jos **Selectați o deschidere de matriță**. Pentru două deschideri într-o placă, urmați mai jos **Grupoți două deschideri de matriță într-o placă**. Pentru o pagină, selectați modelul complet al paginii. Folosiți o pagină cu laturi drepte, pereți verticali și capete plane la planurile semifabricatului. Fețele înclinate sunt acceptate. Lăsați cel puțin 0.4 mm de semifabricat în jurul poligonului nominal. Colțurile ascuțite pot necesita mai mult semifabricat: postul verifică și intersecția celor două drepte ale fețelor compensate cu zona parcursă de sârmă la acel colț. CamCraft verifică fiecare colț cu compensarea de degroșare măsurată pentru grosimea selectată a semifabricatului. Marginea semifabricatului include raza sârmei de 0.125 mm. Unele contururi reintrante sunt acceptate. Un colț interior îngust eșuează dacă compensarea de degroșare pentru grosimea selectată a semifabricatului lasă mai mult de 0.002 mm la vârful nominal. Segmentele scurte și fețele foarte apropiate eșuează dacă traseele de degroșare învecinate s-ar putea întâlni. Pagina trebuie să aibă o față exterioară dreaptă care permite ca leadul să rămână complet pe partea de rebut. Corpuri suplimentare, subprofiluri selectate, găuri și trepte sunt refuzate. Selectați o sârmă de 0.25 mm și regimul de așchiere **AGIE_QN2**. Setați planurile de lucru pe fața superioară și pe fața inferioară a semifabricatului și precizați cum este prinsă pagina. Setarea de prindere confirmă sprijinul pentru pagină când aceasta este eliberată. Păstrați sârma verticală. Conicitatea, cele patru axe, burnout, skim-urile explicite, limbile și modelele de dispozitiv de prindere nu sunt acceptate.
4. Plasați centrul unei găuri de filetare de 2 mm pre-găurite în rebut. Gaura întreagă trebuie să fie în interiorul semifabricatului. Permiteți o apropiere perpendiculară pe interiorul unei fețe drepte, cu cel puțin 3 mm de lead și cel puțin 3 mm de față dreaptă pe fiecare parte a intrării. Generați operația.
5. Deschideți **Post**, alegeți **One program** și lăsați setările generale ale postului pe valorile lor implicite. Sub **Wire EDM technology**, setați **Separation cut length (mm)** la **1.0**. Pentru un contur închis, zero lasă despărțirea nespecificată și blochează postul. Pentru o tăiere de despărțire dreaptă deschisă, consultați **Trimiteți prin post o tăiere de despărțire dreaptă deschisă**. Această lungime se aplică segmentului de despărțire pe care îl generează Agie Control. Verificați-i poziția, tăierile și ordinea de eliberare în previzualizarea jobului de pe comanda CNC. Introduceți dosarul părinte și un **Job folder name** nou, cum ar fi `PUNCH40`. Folosiți până la opt litere mari sau cifre, începând cu o literă. Postul publică dosarul întreg după validare. Pentru a păstra un job anterior, dați jobului nou un nume diferit.

### Selectați o deschidere de matriță

Folosiți o placă reținută de 20 mm grosime, cu o singură deschidere străpunsă, capace plane și pereți verticali. Alte grosimi ale plăcii sunt refuzate: comanda CNC a verificat ciclul matriței doar la 20 mm. În fila **Geometry** din Wire Contour, alegeți **Edges** și dați Shift-click pe muchiile conectate ale marginii superioare a deschiderii. Setați latura sârmei pe **Die** și setați **Freed piece captured** când amplasarea ține bucata decupată eliberată. CamCraft compară marginea selectată cu deschiderea de înălțime completă a plăcii. O buzunar înfundat, o muchie exterioară sau o margine incompletă sunt refuzate.

Deschiderea trebuie să fie convexă. Comanda CNC deplasează o matriță spre interiorul deschiderii, așa că fiecare colț al deschiderii este un colț interior al plăcii. Fiecare colț eșuează dacă compensarea de degroșare a rândului de 20 mm (0.245 mm) lasă mai mult de 0.002 mm la vârful nominal. Un colț perpendicular eșuează. Fetele fine, ca la capetele facetate ale exemplului, trec. Lăsați cel puțin 0.4 mm de placă și semifabricat între fiecare perete și marginea semifabricatului.

Plasați gaura completă de filetare de 2 mm în interiorul deschiderii. CamCraft intră pe cel mai apropiat perete drept care are cel puțin 3 mm de lead de la gaură și cel puțin 3 mm de perete drept pe fiecare parte a intrării perpendiculare. Punctul de intrare rămâne la cel puțin 0.4 mm de fiecare celălalt perete. Obiectul ISO listează deschiderea nominală în sens trigonometric de la intrare, iar scriptul de amplasare precizează latura matriței (`c_die`).

### Grupoți două deschideri de matriță într-o placă

Folosiți o singură placă reținută cu exact două deschideri străpunse, o singură amplasare, semifabricat de 20 mm și același regim de așchiere **AGIE_QN2** pentru ambele operații. Placa trebuie să fie singurul model, fără niciun desen tehnic plasat. Creați câte o **Wire Contour** pentru fiecare deschidere. Selectați marginea superioară a fiecărei deschideri, introduceți-i gaura lui de filetare în interiorul acelei deschideri și confirmați prinderea bucății decupate. Fiecare deschidere trebuie să îndeplinească regulile din **Selectați o deschidere de matriță** de mai sus. Lăsați o bandă liberă de placă de-a lungul lui X sau Y între cele două zone de tăiere. Zona de tăiere a fiecărei lucrări include deschiderea, gaura ei de filetare, cei 3 mm de lead, cel mai îndepărtat colț de degroșare și raza sârmei de 0.125 mm. Generați ambele operații și trimiteți prin post într-un dosar de job nou, cu un nume de până la șapte caractere. CamCraft refuză o pagină și o matriță într-un grup, aceeași deschidere selectată de două ori, o placă cu un alt număr de deschideri și AGIE_BERCO_RA035.

Rulați exemplul original cu două deschideri din rădăcina proiectului.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Dosarul `DUODI20` conține două fișiere ISO, un SBR și un SBL. Lucrarea stângă `CUT1` filetează la X−35.5 Y0. Lucrarea dreaptă `CUT2` filetează la X24.5 Y0. Ambele lucrări precizează latura matriței (`c_die`) și trimit la o calitate CCB030. Atribuiți rândul TECCUT fiecărei lucrări.

În verificarea offline pe sistemul de control, fiecare lucrare a arătat **Matrijs** și `CCB030[4]` după TECCUT, cu compensări de 0.245, 0.155, 0.140 și 0.134 mm în interiorul deschiderii sale. Verificarea formală nu a raportat erori. Plotul a executat mai întâi trecerea principală a celor două deschideri, apoi cele două despărțiri de 1 mm, apoi cele trei tăieri ale lui `CUT1` și cele trei tăieri ale lui `CUT2`. Nicio mișcare de așchiere nu a traversat placa între deschideri. Sprijiniți ambele bucăți decupate înainte ca sistemul de control să elibereze fiecare secțiune de despărțire. Verificați fiecare compensare spre interior și eliberarea celor două bucăți decupate în previzualizarea sistemului de control înainte de a rula jobul.

<a id="qn2-offsets-by-stock-thickness"></a>

### Compensările QN2 după grosimea semifabricatului

Agie Control a calculat aceste compensări ale centrului sârmei pe fețele exterioare drepte ale unei pagini dreptunghiulare sintetice. Fiecare cotă este exprimată în milimetri. Jobul AgieVision trimite geometria nominală. Tehnologia resident aplică fiecare compensare. Revizuirea postului numește compensările grosimii selectate. Verificați-le pe comanda CNC înainte de GRAFICHECK și FORMALCHECK.

| Grosimea semifabricatului | Degroșare | Tăiere 1 | Tăiere 2 | Tăiere 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Verificarea clearance rotunjește compensarea de degroșare plus raza sârmei în sus la următoarea zecime de milimetru. Pentru aceste patru grosimi, aceasta dă 0.4 mm pe o față dreaptă. La un colț ascuțit, postul verifică bisectarea pentru acea grosime separat. Alte grosimi sunt refuzate. Au nevoie de propriile lor măsurători pe comanda CNC.

### Cereți Ra 0.35 µm pentru o pagină de 20 mm

Pentru o pagină cu poligon închis din oțel pentru matrițe la rece de 20 mm, puteți cere calitatea **CCB035** în loc de CCB030. Adăugați un regim de așchiere al mașinii montate cu ID **AGIE_BERCO_RA035**, rolul **rough**, diametrul sârmei **0.25 mm** și intervalul de previzualizare **0.005 mm**. Selectați **AGIE_BERCO_RA035** în câmpul de regim de așchiere Wire Contour. Fișierul proiectului păstrează selecția. Jobul cere **Ra 0.35**, **Te 1.50** și **Tkm 1.00**, cu opțiunea de viteză (**Snelheid** pe comanda CNC) activată și celelalte două opțiuni dezactivate. Jobul nu armă nicio tehnologie: după import, lucrarea arată **CCB035[0]**. Toate celelalte fișiere ale jobului sunt aceleași ca pentru CCB030.

Pe comanda CNC offline, antetul TECCUT pentru această cerere arată **TYPE:VS**, iar TECCUT preselectează tehnologia Ra 0.35 **`estbca25nsn060b035020`**. Recunoașteți tehnologia după acest nume. Numărul din prima coloană TECCUT este o distanță de potrivire care se schimbă odată cu cererea; nu este un număr de rând. Cu această tehnologie atribuită, lucrarea are **5 treceri** (tăierea principală și patru tăieri de finisare) la aceste compensări: **0.234, 0.189, 0.154, 0.139 și 0.129 mm**. Ultima tăiere de finisare rulează în direcția tăierii principale și se termină pe fața conturului. Dacă antetul, tehnologia preselectată, numărul de treceri sau compensările diferă, opriți și nu treceți la așchiere. Ra este valoarea cerută; doar o tăiere fizică poate măsura suprafața.

CamCraft refuză AGIE_BERCO_RA035 pentru alte grosimi ale semifabricatului, o deschidere de matriță, o tăiere de despărțire dreaptă deschisă, un grup de pagini și un cerc DXF sau o pistă. Niciun fișier nu este scris. Folosiți AGIE_QN2 pentru aceste joburi.

Rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` într-un dosar `FINE20` nou.

### Cereți Cobra Cut D 0.25 mm pentru o pagină de 40 mm

Pentru o pagină cu poligon închis din oțel pentru matrițe la rece de 40 mm, puteți folosi sârmă Cobra Cut D 0.25 mm. Adăugați un regim de așchiere al mașinii montate cu rolul **rough**, diametrul sârmei **0.25 mm** și intervalul de previzualizare **0.005 mm** și selectați-l în câmpul de regim de așchiere Wire Contour. Fiecare regim de așchiere cere propriul nume de calitate:

| Regim de așchiere | Calitate | Cerere | Treceri | Compensări în mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, trei opțiuni dezactivate | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, trei opțiuni dezactivate | 3 | 0.245, 0.165, 0.140 |

Atât piesa, cât și lucrarea setează sârma **Cobra Cut D 0.25**. Jobul păstrează despărțirea de 1 mm. CamCraft folosește prima compensare a calității pentru verificările sale de clearance de degroșare. Compensările vin din două joburi sintetice offline. Ele sunt valori de mișcare; doar o piesă fizică poate măsura suprafața. Înainte de a atribui TECCUT, verificați că comanda CNC arată Cobra Cut D 0.25, calitatea cerută și numărul de treceri. Dacă una diferă, opriți și nu treceți la așchiere.

CamCraft refuză AGIE_COBRA_RA030 și AGIE_COBRA_RA070 pentru alte grosimi ale semifabricatului, o deschidere de matriță, o tăiere de despărțire dreaptă deschisă, un grup de pagini și un cerc DXF sau o pistă. Niciun fișier nu este scris.

## Încercați pagina sintetică

Din rădăcina proiectului, rulați scriptul furnizat cu un build local CamCraft desktop CLI.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Scriptul importă o pagină dreptunghiulară originală de 40 × 20 × 20 mm, o plasează în semifabricatul de 80 × 60 × 20 mm și setează punctul de filetare la X−30 Y0. Apelul său de post alege tăietura de despărțire cu `options: {separationLengthMm: 1.0}`. Fața superioară a semifabricatului este Z0 în job. Dosarul `PUNCH40` conține conturul nominal în `PUNCH40.ISO`, referința sa de import în `PUNCH40.SBR` și piesa, punctul de start și calitatea cerută în `PUNCH40.SBL`. Destinațiile existente sunt refuzate. Editați numele de ieșire al scriptului pentru a face alt job.

Pentru o intrare oblică, rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` cu o destinație `POLY20` nouă. Această pagină pentagonală are o față de intrare înclinată 3:4. Gaura sa de filetare de la X−20.5 Y6 se apropie de X−12.5 Y0 perpendicular pe mijlocul acelei fețe.

Rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` pentru o față de intrare 7:10. Jobul `SLOPE20` păstrează gaura găurită la X−20.5 Y6. Intrarea sa perpendiculară cade între coordonate ISO cu cinci zecimale. CamCraft poate muta intrarea cu până la 0.00001 mm spre rebut, păstrând leadul, spațiul de despărțire și clearance-ul trecerii de degroșare. Ambele joburi începe cu zero pași de eroziune, cum face și jobul dreptunghiular.

Rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` pentru o scobitură reintrantă de 20 mm lățime și 1 mm adâncime. Jobul `NOTCH20` intră la X−20 Y0 din gaura de la X−30 Y0. Vârful nominal al scobiturii este la X0 Y9. Jobul începe cu zero pași de eroziune, cum fac celelalte joburi.

Rulați `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` pentru o deschidere de matriță. Scriptul selectează marginea superioară completă a unei plăci de 60 × 60 × 20 mm din semifabricatul de 70 × 70 × 20 mm. Deschiderea de 38 de laturi are pereți drepte la X±12.5 și capete semicirculare facetate. Jobul `DIE20` intră pe peretele la X−12.5 Y0 din gaura de la X−5.5 Y0. Începe cu zero pași de eroziune. Scriptul său de amplasare este amplasarea paginii cu latura matriței.

## Grupoți paginile prinse

Folosiți o singură amplasare cu semifabricat de 20 mm și două până la nouă pagini modelate complete. Creați câte o **Wire Contour** pentru fiecare pagină. Selectați modelul paginii, latura sârmei **Punch** și același sculă de sârmă și regim de așchiere **AGIE_QN2** pentru toate. Dați fiecărei operații gaura ei de filetare și confirmați prinderea separat pentru fiecare pagină. Fiecare model trebuie să fie pagina unei operații. Un alt model, un desen tehnic plasat, o deschidere de matriță, o tăiere de despărțire dreaptă deschisă sau o a zecea operație sunt refuzate.

Păstrați o bandă liberă de-a lungul lui X sau Y între zonele complete de tăiere ale fiecărei perechi de pagini, și între două pagini care nu sunt învecinate în program. Zona fiecărei pagini include solidul, gaura de filetare, cei 3 mm de lead, cel mai îndepărtat colț de degroșare al rândului de 20 mm și raza sârmei de 0.125 mm. CamCraft refuză jobul când două zone nu sunt despărțite, iar mesajul numește cele două lucrări. Această verificare poate refuza unele configurații diagonale sau încorporate, deși sunt în siguranță.

Alegeți un nume nou de job de până la șapte litere și cifre. Postul adaugă o cifră la nume pentru fiecare obiect ISO, de exemplu `PAIR201.ISO` și `PAIR202.ISO`. Cel singur SBR listează toate obiectele ISO, iar cel singur SBL are un grup cu lucrările `CUT1`, `CUT2` și așa mai departe în ordinea programului. Toate lucrările folosesc originea semifabricatului și una singură calitate cerută. Fiecare lucrare începe cu zero pași de eroziune. Atribuiți TECCUT fiecărei lucrări. În previzualizarea de pe comanda CNC, verificați profilul și ordinea de despărțire și gaura de filetare a fiecărei lucrări. Comanda CNC poate finaliza trecerile de profil ale tuturor paginilor înainte de a începe tăieturile lor de despărțire.

Rulați exemplul original din rădăcina repozitoriului:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Pagina dreptunghiulară din stânga începe la X-30 Y0. Pagina cu cinci laturi din dreapta începe la X1 Y0. Copiați toate cele patru fișiere ale dosarului `PAIR20` împreună.

Exemplul cu trei pagini scrie un job `TRIO20` cu cinci fișiere. Exemplul cu grilă plasează nouă pagini dreptunghiulare la un pas de 32 mm pe semifabricatul de 120 × 100 × 20 mm și scrie unsprezece fișiere în dosarul `NINE20`. Fiecare pagină începe la 13 mm la stânga centrului ei.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Trimiteți prin post o tăiere de despărțire dreaptă deschisă

Folosiți oțel pentru matrițe la rece de 20 mm, Berco Cut 0.25 mm și AGIE_QN2. Modelați solidul reținut ca o prismă de înălțime completă. Selectați muchia dreaptă de perete paralelă cu X sau cu Y care are capacitatea de a ajunge la fețele opuse ale semifabricatului dreptunghiular. În **Geometry**, alegeți **Left** sau **Right** astfel încât tăietura să fie pe partea de rebut cum este parcurs chainul selectat. Goliți **Start hole stated**. Postul AgieVision prelungește fiecare capăt al tăieturii nominale cu 4 mm în gol. Folosește o apropiere perpendiculară separată la fiecare capăt.

Fixați independent ambele bucăți rezultate. Țineți bridelle la distanță de tot traseul sârmei, de cozile de 4 mm și de ambele apropiere de 3 mm. Trecerea de degroșare separă bucata de rebut înainte de alte trei tăieri de finisare. Un catcher singur permite bucății de rebut să se miște. Centralizați semifabricatul pe punctele de mijloc ale curselor X și Y instalate. În **Passes**, confirmați **Both pieces clamped through all passes** și **Stock centered in installed XY travel**. Postul verifică cozile din gol, punctele de apropiere, originea lucrării și învelitoarea sârmei față de cursa centrata de 350 × 250 mm. Folosește compensarea de degroșare a rândului de 20 mm (0.245 mm) plus raza sârmei de 0.125 mm. Folosiți un clearance de evasare de 3.6 mm sau mai puțin.

Alegeți **Agie Wire EDM (AgieVision)**, setați **Separation cut length (mm)** pe zero și alegeți un dosar de ieșire nou. Controlerul alternează cursa peste piesă la trecerile următoare. După TECCUT, cele patru treceri ale rândului de 20 mm sunt compensate cu 0.245, 0.155, 0.140 și 0.134 mm spre rebut. Inspectați verificarea formală și cele patru treceri de așchiere trasate înainte de prelucrare.

Rulați oricare dintre exemplele originale din rădăcina repozitoriului:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Exemplele selectează laturile opuse ale unui semifabricat sintetic de 80 × 60 × 20 mm. Fiecare scrie un job AgieVision, numit `LOWER20` sau `UPPER20`. Fiecare job începe cu zero pași de eroziune și fără nicio tăietură de despărțire. Jobul din stânga are latura `c_left` și jobul din dreapta are `c_right`. Punctul de intrare `stp1` și punctul de ieșire `stp2` sunt la 4 mm dincolo de fețele opuse ale semifabricatului și la 3 mm pe partea de rebut a liniei. Atribuiți rândul TECCUT corespunzător pe comanda CNC înainte de verificarea formală.

## Pagină dintr-un cerc DXF sau o pistă

Creați un semifabricat cub de 20 mm grosime, importați un profil DXF și plasați-l pe fața superioară a semifabricatului. Creați o **Wire Contour** verticală, prinsă, pentru pagină. În **Geometry**, selectați chainul închis al conturului paginii. Chainul trebuie să fie un singur `CIRCLE` DXF, sau o pistă din două drepte și două entități `ARC` semicirculare tangente cu aceeași rază. Laturile drepte trebuie să aibă cel puțin 6 mm lungime. Altă geometrie a desenului tehnic trebuie să rămână la distanță de tăietură.

Generatorul și legile sârmei folosesc un poligon care încadrează fiecare arc adevărat în 0.000025 mm. Obiectul ISO AgieVision are arcele nominale: blocurile `G03` cu centrele exacte ale arcelor ca valori incremental `I` și `J`. Comanda CNC își aplică propriul offset al sârmei. Scriptul de amplasare este al paginii modelate.

Jobul AgieVision are aceste limite:

- Pista are laturi drepte paralele cu X sau Y. Plasați gaura de filetare la cel puțin 3 mm în afara unei laturi drepte, cu cel puțin 3 mm din acea latură pe fiecare parte a intrării perpendiculare.
- Cercul are o rază de la 6 la 15 mm. Plasați gaura de filetare pe o rază orizontală sau verticală, la cel puțin 3 mm dincolo de cerc. Obiectul ISO începe de la acel punct al cercului și are două semicercuri. Comanda CNC aplică despărțirea de 1 mm de-a lungul cercului.
- Centrele, raza și capetele arcelor trebuie să fie pe grila ISO cu cinci zecimale.
- Semifabricatul trebuie să aibă cel puțin 0.4 mm dincolo de fiecare extrem al arcelor, iar gaura completă trebuie să fie în interiorul semifabricatului. Restul desenului tehnic trebuie să rămână în afara aceleiași zone.

Deschiderile de matriță cu arce, alte înălțimi ale semifabricatului și grupurile sunt refuzate. Rulați exemplele originale din rădăcina repozitoriului, fiecare cu o destinație nouă:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Jobul `RACE20` are o pistă R10, mutată și rotită cu 90 de grade, cu centrele capacelor ei la X−6 Y1 și X10 Y1. Jobul `CIRCLE20` are un cerc R10 cu gaura la X−17 Y0. Jobul `NORTH15` are un cerc R15 cu gaura la X0 Y22.

## Pagină dintr-o buclă DXF convexă de drepte și arce tangente

Un chain DXF închis de entități `LINE` și `ARC` care nu este un cerc sau o pistă poate fi, de asemenea, o pagină. Selectați chainul ca pentru o pistă. Aceste condiții se aplică:

- Fiecare îmbinare trebuie să fie tangentă, iar bucla trebuie să fie convexă: fiecare arc se rotește în sens trigonometric în jurul paginii, cu cel mult 180 de grade. Arcele pot avea raze diferite de la 0.5 la 20 mm.
- Bucla are cel puțin o latură dreaptă și cel mult 128 de segmente.
- Cel puțin o latură dreaptă este paralelă cu X sau Y. Plasați gaura de filetare la cel puțin 3 mm în afara acelei laturi, cu cel puțin 3 mm din acea latură pe fiecare parte a intrării perpendiculare. Celelalte laturi pot fi oblice.
- Toate îmbinările și centrele arcelor trebuie să fie pe grila ISO cu cinci zecimale, cu raze pătrate egale la ambele capete ale fiecărui arc. Postul verifică raza pătrată exactă la ambele capete ale fiecărui arc și direcția tangentă la fiecare îmbinare în unități de grilă.
- Semifabricatul trebuie să aibă cel puțin 0.4 mm dincolo de fiecare extrem al buclei, iar gaura completă trebuie să fie în interiorul semifabricatului. Restul desenului tehnic trebuie să rămână în afara aceleiași zone.

Generatorul și legile sârmei folosesc un poligon de până la 2,048 de vârfuri care încadrează fiecare arc adevărat în 0.000025 mm. Obiectul ISO AgieVision păstrează fiecare punct final nominal și centrul arcului. Comanda CNC își aplică propriul offset al sârmei la fiecare arc și fiecare dreaptă.

Rulați exemplele originale din rădăcina repozitoriului, fiecare cu o destinație nouă:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Jobul `ROUND20` are patru arce de colț cu raze alternate de 6 și 4 mm, iar gaura la X0 Y−21. Jobul `THREEARC` are trei arce de R5 care acoperă aproximativ 143.13, 126.87 și 90 de grade, o latură dreaptă oblică și gaura la X12 Y−12.

## Deschidere de matriță dintr-un chain DXF de drepte și arce

Un chain DXF închis de entități `LINE` și `ARC` poate fi o deschidere de matriță într-o placă de 20 mm. Deschiderea poate fi reintrantă: unele piese din placă pot proiecta în ea. Setați latura sârmei pe **Die**, selectați chainul ca pentru o pagină, plasați gaura de filetare în interiorul deschiderii și setați **Freed piece captured**. Aceste condiții se aplică:

- Fiecare arc se alătură vecinilor săi tangent. Doar două pereți drepte se pot întâlni la un colț ascuțit.
- Un colț ascuțit unde placa proiectează în deschidere este acceptat: comanda CNC rotește sârma în jurul lui. Un colț interior ascuțit al plăcii eșuează dacă compensarea de degroșare (0.245 mm) lasă mai mult de 0.002 mm la vârf. Folosiți o racordare acolo.
- Un arc care se rotește în sens trigonometric în deschiderea în sens trigonometric (o racordare interioară a plăcii) trebuie să aibă o rază mai mare decât compensarea de degroșare, 0.245 mm. Comanda CNC nu refuză un arc mai mic: lasă acel arc în afara fiecărei treceri ale cărei compensare este mai mare și execută tăietura unui colț ascuțit. CamCraft îl refuză. Toate arcele au raze de la 0.5 la 20 mm.
- Pereții care nu sunt vecini rămân la o distanță de mai mult de două compensări de degroșare plus cel mai lung colț de degroșare, aproximativ 1 la 1.2 mm.
- Cel puțin un perete drept este paralel cu X sau Y. Plasați gaura la cel puțin 3 mm în interiorul acelui perete, cu cel puțin 3 mm din perete pe fiecare parte a intrării perpendiculare. Gaura completă de 2 mm este la mai mult de 1 mm de fiecare perete, iar leadul drept rămâne la mai mult de 0.4 mm de fiecare celălalt perete. CamCraft intră pe cel mai apropiat astfel de perete.
- Toate îmbinările și centrele arcelor trebuie să fie pe grila ISO cu cinci zecimale, cu raze pătrate egale la ambele capete ale fiecărui arc. Comanda CNC mută centrul unui arc ale căror raze diferă ușor și nu trasază niciun traseu când ele diferă mai mult.
- Lăsați cel puțin 0.4 mm de placă între fiecare perete și extremul arcului deschiderii și marginea semifabricatului. Altă geometrie a desenului tehnic nu trebuie să atingă sau să intre în deschidere.

Obiectul ISO listează deschiderea nominală în sens trigonometric de la intrare cu blocurile `G01`, `G02` și `G03` și centre incremental `I`/`J`. Scriptul de amplasare este amplasarea matriței (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Jobul `REENT20` are colțuri R2, un dinte cu două vârfuri ascuțite pe peretele din dreapta, o limbă cu o racordare rotundă R4 pe peretele de sus și gaura la X0 Y−7. Pe o copie offline a software-ului de pe comanda CNC, jobul a fost importat cu zero pași, a luat rândul TECCUT pentru 20 mm și a trecut de FORMALCHECK. Plotul a arătat trecerea de degroșare în interiorul deschiderii, un arc concentric pentru fiecare racordare, o racordare la fiecare vârf al dintelui și despărțirea de 1 mm înainte de intrare.

## Deschideți jobul în Agie Control

Păstrați toate fișierele dosarului jobului împreună. Un grup de pagini are un obiect ISO pentru fiecare lucrare: importați pe fiecare dintre ele. În managerul de fișiere al sistemului de control, deschideți **Imp/exp** și importați obiectul ISO în **ISO Sys**. Apoi importați SBL-ul în **SBL Sys**, păstrând SBR-ul corespunzător lângă SBL. În lista de piese de prelucrat alegeți **New workpiece → Script Files**, selectați SBL-ul importat și confirmați cu **OK**.

Selectați piesa nou creată. După un import repetat, o piesă anterioară poate să își păstreze pașii de prelucrare. Potriviti geometria ISO și gaura de filetare a noii lucrări cu amplasarea. Verificați că noua lucrare arată **[0]**. La acest punct **FORMALCHECK** ar trebui să raporteze tehnologie nedefinită.

1. Deschideți **Work Details** pe noua lucrare. Verificați oțelul **0001**, sârma **Berco Cut 0.25**, înălțimea semifabricatului pe care ați selectat-o (**15**, **20**, **40** sau **80 mm** pentru o pagină, **20 mm** pentru o matriță) și calitatea efectivă de lucru. Valorile cerute **CCB030** sunt **Ra 0.30**, **Te 1.50** și **Tkm 1.00**, cu trei opțiuni dezactivate. Pentru **CCB035** Ra-ul cerut este **0.35** și opțiunea de viteză este setată. Verificați cele două opțiuni pe care comanda CNC le afișează. O calitate resident cu același nume poate conține valori diferite.
2. Dacă vreo valoare vizibilă diferă, folosiți **Quality → Define** pe această lucrare pentru a selecta valorile cerute. Confirmați setările efective înainte de a continua.
3. Deschideți **Technology**, selectați **TECCUT** și alegeți **Assign** pe rândul corespunzător. Inspectați pașii generați. Compensările de degroșare și de finisare trebuie să se potrivească cu rândul grosimii selectate a semifabricatului din [Compensările QN2 după grosimea semifabricatului](#qn2-offsets-by-stock-thickness), în acea ordine. Revizuirea postului numește aceleași patru compensări. Pentru **CCB035**, verificați în schimb numele tehnologiei și cele cinci compensări din **Cereți Ra 0.35 µm pentru o pagină de 20 mm**. O placă de matriță și o tăiere de despărțire dreaptă deschisă sunt mereu groase de 20 mm, așa că folosesc rândul de 20 mm. Pentru semifabricat de 20 mm, compensările sunt **0.245, 0.155, 0.140 și 0.134 mm**.
4. Rulați **FORMALCHECK**. Inspectați erorile și avertizările. Salvați piesa și rulați **GRAFICHECK**. Verificați punctul de referință XY instalat și cursa, apropierea din gaură și compensarea: în afara unei pagini, în interiorul unei deschideri de matriță. Verificați secțiunea de despărțire de 1 mm, ordinea de finisare și sprijinul pentru eliberarea paginii sau a bucății decupate. CamCraft nu comandă o pauză manuală înainte de tăietura secțiunii.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
