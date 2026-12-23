+++
title = "Prima rulare"
description = "Fereastra, panglica și un prim traseu de sculă."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Încercați-l mai întâi în browser

Când versiunea publicată a acestui site are o variantă pentru browser, [CamCraft în browser](@/app.md) o deschide fără să fie nevoie de instalare (este necesar un browser cu WebGL2: o versiune actuală de Chrome, Firefox, Edge sau Safari), astfel încât puteți explora fereastra descrisă mai jos; dacă nu are, pagina respectivă spune acest lucru, iar pagina principală precizează care este situația. Varianta pentru browser deschide un model sau un proiect cu selectorul de fișiere al browserului. Save și Save As descarcă proiectul. Post descarcă programul când Output este setat la un singur program combinat; varianta cu câte un fișier pentru fiecare operație este refuzată. Fișa de prindere, lista de scule, fișierul STL al semifabricatului prelucrat și exportul bibliotecii de scule se descarcă, de asemenea, ca fișiere. Comenzile pentru fișiere care necesită un dosar sau un selector pe care browserul nu îl are încă (fișierele recente, fișierele de teme, fișierele de dispozitive de prindere și biblioteca de dispozitive de prindere, precum și câteva exporturi, cum ar fi fișierul de inspecție Agie, DXF-ul de profil și fișierele de portscule) sunt estompate sau refuzate, cu motivul afișat în linia de stare. Pentru lucrul propriu-zis, instalați o [versiune desktop](@/guide/getting-started/install.md).

## Fereastra

Comenzile rapide de pe această pagină sunt scrise cu Ctrl. În macOS, apăsați Cmd în locul acestei taste (Cmd+N, Cmd+O și așa mai departe): acolo CamCraft le asociază cu tasta Command.

- **Bara aplicației** este banda întunecată din partea de sus. În stânga are numele CamCraft și meniurile **File**, **Edit**, **View**, **Operations**, **Window** și **Help**; urmează acțiunile rapide **Save**, **Undo** și **Redo**, butonul **Home** (pagina de start, descrisă mai jos) și o filă pentru documentul deschis, cu un buton de închidere. În dreapta se află **Donate**, **Feedback**, **Help** și **Settings**. Fiecare meniu este construit din același tabel de comenzi ca și panglica, deci o comandă se află într-un singur meniu, iar un rând care deschide o casetă de dialog se termină cu "…". **Operations** cuprinde Setups, Stock și Origin, câte un submeniu pentru fiecare secțiune de operații, Generate, precum și Simulate, Paths și Deviate. **View** are submeniul **Panels** (afișarea sau ascunderea panourilor browser, proprietăți, mașini și AI Chat, configurațiile de panouri, resetarea aranjamentului) și submeniul **Theme** (temele, **Browse…** și modurile pentru vederea culorilor). Când fereastra este prea îngustă, meniurile care nu încap se mută într-un meniu **More**.
- **Panglica** este un card aflat sub bara aplicației. Filele ei urmează ordinea lucrului: **Setup**, câte o filă pentru fiecare secțiune de operații pe care o poate executa mașina, **Simulate** și **Post**. O mașină de frezare are Setup, 2D, 3D, Drill, Multi-axis, Simulate și Post; un strung are Setup, Drill, Turn, Simulate și Post. La deschiderea unei operații se selectează fila secțiunii ei. Fiecare grup are numele sub butoanele sale (pe fila Setup: File, Setup, Edit și View; pe o filă de secțiune: Create, Toolpath, Inspect și Output; pe Simulate: Playback, Stock și View; pe Post: Output și File). Faceți clic pe numele unui grup pentru a deschide un meniu cu toate comenzile grupului. Într-o fereastră cu o înălțime de cel puțin 800 de puncte, butoanele au etichete; într-o fereastră mai joasă, rândul afișează doar pictograme, iar indiciul fiecărui buton îi arată comanda. Într-o fereastră îngustă, butoanele devin mai înguste, apoi un grup se pliază într-un singur buton și apoi în meniul **»** de la capătul rândului; nicio comandă nu este eliminată. Tastele Left și Right comută între file.
  - **Setup:** grupul File are {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importul unui model, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (un proiect, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) și **Save As** (Ctrl+Shift+S). Grupul Setup are {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (work offset) și {{ <icon name="tools" /> }} **Tools**. Grupul Edit are **Undo** (Ctrl+Z) și **Redo** (Ctrl+Y). Grupul View are **Panels** și **Theme**. **Panels** afișează sau ascunde Browser, Properties, Machines și AI Chat. **Panel setups...** salvează aranjamentele panourilor; **Reset layout** restabilește aranjamentul implicit.
  - **Modul mașinii** (Milling, Turning, Mill-turning) este un singur buton în stânga rândului de file. Faceți clic pe el, apoi pe un rând, pentru a schimba spațiul de lucru.
  - **Filele de operații** depind de modul mașinii. Milling are **2D**, **3D**, **Drill** și **Multi-axis**; un strung are **Turn**. Grupul Create listează operațiile. Faceți clic dreapta pe o operație pentru a o fixa (cel mult patru fixări). Grupul Toolpath are {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) și **Delete**. Inspect are {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) și {{ <icon name="act-frame-all" /> }} **Frame** (F). Output are **Post** (Ctrl+P).
  - O filă de secțiune își afișează operațiile pe un rând. Dacă fila este prea îngustă, ultimele se pliază sub un buton **More** care le listează pe toate. O operație estompată arată motivul în indiciul ei.
  - **Simulate:** redați traseul sculei cu **Simulate**, comparați semifabricatul prelucrat cu **Deviate**, afișați **Paths** sau încadrați scena cu **Frame**.
  - **Post:** {{ <icon name="act-post" /> }} **Post** scrie programul; **Save** și **Save As** salvează proiectul.
  - **Search commands** este câmpul din capătul drept al rândului de file. Apăsați **S** (când niciun câmp de text nu preia tastatura) sau faceți clic în el, tastați o parte dintr-un nume, o filă, un grup sau o cale de meniu și apăsați Enter ori faceți clic pe un rând pentru a executa comanda, indiferent pe ce filă se află. O comandă care nu poate fi executată în acel moment este listată estompat.
  - **Fold** pliază panglica până la rândul de file, astfel încât vederea câștigă rândul de comenzi; **Open** îl readuce. CamCraft păstrează alegerea pentru următoarea pornire.
- **Browserul** listează documentul: {{ <icon name="tree-part" /> }} modelele, {{ <icon name="tree-setup" /> }} prinderile cu {{ <icon name="tree-stock" /> }} semifabricatul, {{ <icon name="tree-machine" /> }} mașina, {{ <icon name="act-post" /> }} post-procesorul, {{ <icon name="tree-fixture" /> }} dispozitivele de prindere și {{ <icon name="tools" /> }} sculele fiecăreia, precum și {{ <icon name="tree-op-group" /> }} operațiile.
  - Fiecare rând de operație are un cuvânt de stare: **current**, **never** (negenerată încă), **stale**, **review**, **refused** (post-procesorul o refuză) sau **blocked**. Un rând fără semnalări sau cu avertisment își afișează cuvântul la capătul rândului; un rând stale sau review ori unul cu avertismente are și un semn de avertizare. Un rând refused sau blocked ori unul a cărui generare a eșuat are un semn de eroare și un buton "Show ... in Issues" (cu numele operației) în locul cuvântului. Butonul deschide cardul Issues la rândul operației, unde este explicat motivul. Textul afișat la trecerea cursorului începe cu cuvântul de stare și tipul operației și conține avertismentele rândului.
  - Rândurile se pliază cu săgețile lor, iar ochiul de pe un rând îl ascunde sau îl afișează. Butonul radio de pe rândul unei prinderi o face prinderea activă. Trageți o operație pentru a schimba ordinea din program: dacă o plasați în cele 30 de procente de sus ale unui rând, ajunge înaintea acelui rând, iar dacă o plasați în restul rândului, ajunge după el.
  - Tastatura funcționează în arbore: tastele săgeți parcurg rândurile, Left și Right pliază și depliază, Enter deschide un rând la fel ca un clic, iar F2 redenumește un grup de modele.
  - Sculele documentului țin de fereastra **Tool library** - celula Tools din panglică sau meniul View al acestui Browser: fereastra listează fiecare sculă și permite deschiderea, editarea și ștergerea unei scule. Sub o prindere, **Tools in this setup** listează sculele folosite de operațiile prinderii, cu numărul sculei pentru fiecare.
  - Rândul Machine afișează **not set** cu un semn de avertizare când prinderea nu are nicio mașină; un clic deschide pagina mașinii.
  - Cât timp programul nu are nicio operație, un indiciu din partea de jos a browserului afișează "Setup first: machine, stock and work zero, then the operations in program order." (Mai întâi prinderea: mașina, semifabricatul și zeroul piesei, apoi operațiile în ordinea din program.)
  - Aceeași stare, același număr de avertismente și același număr de refuzuri ale post-procesorului apar în banda Properties, în pastile, în rândul din browser și în linia de stare. O operație pe care post-procesorul o refuză nu afișează niciodată "OK" sau "up to date".
- **Panoul de proprietăți** afișează pagina elementului selectat, oricare ar fi acesta. Pentru o sculă, afișează setările acelei scule; răsfoirea bibliotecii de scule se face în fereastra separată **Tool library** (consultați [Scule](@/guide/set-up/tools.md)).
- **Zona de vizualizare** afișează modelul, semifabricatul, traseele sculelor și simularea. Este spațiul pe care cardurile browserului și proprietăților îl lasă liber și este desenată dedesubtul lor. Nu are bară de file.
- **Mesajele** apar ca mici notificări în dreapta jos a zonei de vizualizare. Un mesaj obișnuit dispare după câteva secunde; un refuz sau un avertisment rămâne până când îl închideți. Un refuz al post-procesorului și un import eșuat rămân și în cardul **Probleme**.
- **Banda de stare** din partea de jos afișează în dreapta trei etichete: **unitățile**, **work offset**-ul pe care îl folosește post-procesorul prinderii (de exemplu G54 sau `preset 1` la un post-procesor Heidenhain) și **post-procesorul**. Țineți cursorul peste o etichetă pentru a citi ce reprezintă. Banda nu afișează numărul de operații. **Regenerate all stale** rulează în fundal, cu un card de progres și **Cancel**, iar fereastra rămâne utilizabilă.

### Carduri, pliere și pastile

Browserul, panoul de proprietăți și celelalte panouri sunt carduri cu colțuri rotunjite, cu un mic spațiu între ele și o umbră discretă. Spațiul de lucru se bazează pe gazda de panouri din SolidCraft: puteți să deschideți, să închideți, să pliați, să redimensionați, să stivuiți un card și să îl faceți flotant, precum și să salvați aranjamentul ca o configurație de panouri (**View > Panels**). Configurațiile de panouri salvate de o versiune mai veche sunt convertite la încărcare. O configurație care nu poate fi convertită este refuzată, mesajul indicându-i numele, iar aranjamentul implicit rămâne; încărcarea nu rescrie niciodată fișierul salvat, astfel încât o versiune mai veche îl poate citi în continuare.

Dacă restrângeți un card lateral, acesta rămâne la locul lui sub forma benzii sale de antet: mânerul, titlul cu starea scrisă ca text și o săgeată de extindere, în partea de sus a coloanei și cu lățimea cardului deschis. Restul coloanei revine vederii. Un clic pe săgeată deschide din nou cardul în același loc și la aceeași dimensiune. Un clic sau o tragere pe o bandă restrânsă nu selectează nimic și nu rotește camera pe orbită în vedere. Restrângerea este o stare a vederii: nu este o comandă și nu adaugă nimic în Undo.

### În zona de vizualizare

- **Pastila Display** din partea de jos, la mijloc, este bara de instrumente a zonei de vizualizare. Ea conține **Display** și, în mod implicit, controalele vederii: vederile din față, de sus, din dreapta și izometrică, orbită, panoramare, zoom și încadrarea întregului conținut. Traseele sculei și comutatorul wireframe nu se află pe bara implicită. Afișați traseele sculei cu **Paths** din grupul Inspect al panglicii și alegeți aspectul wireframe în meniul Display, sub **Display mode**. Puteți pune ambele butoane înapoi pe bară. Faceți clic dreapta pe bara de instrumente sau deschideți **Settings > Viewport toolbar** pentru a adăuga un buton (alte vederi, proiecție, trasee ale sculei, wireframe, Generate, Simulate, Post), a elimina unul, a muta unul la stânga sau la dreapta ori a restabili butoanele implicite. Bara poate conține cel mult 12 butoane. Alegerea se păstrează pentru dumneavoastră, nu în proiect. Celelalte instrumente (Move, Rotate, selectare prin obiecte, Orbit, Pan, Zoom, axele globale, proiecție) sunt în meniul Display, în grupul **Tools** din partea de sus a acestuia. Într-o vedere îngustă, pastila se reduce doar la butonul Display, iar meniul lui listează butoanele barei de instrumente ca rânduri. Ea rămâne vizibilă până la o vedere cu o lățime de 128 de puncte și o înălțime de 260 de puncte; sub aceste dimensiuni, vederea nu mai afișează nici pastila, nici busola vederii.
- **Measure features** (un rând din grupul **Look at** din meniul Display, tasta **I** sau **Measure** în Search commands) deschide panoul **Measure**. Rândul este bifat cât timp instrumentul este activ; alegeți-l sau apăsați din nou **I** pentru a închide instrumentul. Faceți clic pe o față a suprafeței, o muchie sau un punct al unei piese, al unui dispozitiv de prindere sau al semifabricatului: o selecție citește elementul respectiv (înălțimea, aria și normala unei fețe a suprafeței, diametrul și adâncimea unei găuri, lungimea unei muchii, coordonatele X Y Z ale unui punct), iar a doua selecție adaugă dX, dY, dZ, distanța în linie dreaptă și, pentru două fețe plane paralele, spațiul dintre ele. Valorile citite sunt în WCS-ul așezării active (implicit) sau în World și indică precizia caroiajului modelului. Măsurarea nu modifică nimic și nu adaugă niciun pas de anulare. Prin MCP, `measure` oferă aceleași valori.
- **Linia de indicații** de sub pastilă numește dispozitivul de intrare activ. În repaus, ea listează acțiunile mouse-ului. Un gest pe ecranul tactil afișează atingerea, orbită cu un deget, panoramare cu două degete și zoom prin ciupire. Un gest pe un touchpad de precizie afișează panoramarea și zoomul prin ciupire. Linia numește și modul camerei în timpul unei trageri.
- **Legenda înălțimilor** din stânga sus listează înălțimile operației deschise, fiecare cu culoarea și valoarea sa. O înălțime Z apare în vedere ca un plan. La o operație cu axă rotativă, o înălțime care este o rază apare ca un cilindru transparent în jurul axei de rotație, iar valoarea ei începe cu "R".
- **Legenda tipurilor de mișcare** din stânga sus listează tipurile de mișcare ale traseelor sculei pe care le afișează vederea (Feed – avans, Plunge – pătrundere, Rapid – deplasare rapidă), fiecare cu culoarea traseului său. Ea apare când sunt afișate traseele, precum și în fila Simulate. Îi face loc legendei înălțimilor cât timp grupul Heights al unei operații este deschis, astfel încât cele două carduri nu apar niciodată împreună.
- **Săgețile de direcție** de pe un traseu sunt mici săgeți pline într-o a doua culoare (turcoaz în zona de vizualizare întunecată). Dimensiunea lor rămâne aproximativ aceeași la orice nivel de zoom, iar un traseu lung are o singură săgeată pentru o porțiune lungă de avans.
- **Busola vederii** din dreapta sus a vederii are șase vârfuri de axă. Faceți clic pe un vârf pentru a privi de-a lungul acelei axe; faceți din nou clic pe el pentru a privi din partea opusă. **Home** încadrează întreaga scenă, iar tragerea pe busolă rotește vederea pe orbită. Vederea izometrică este butonul **Iso** din bara de instrumente. O legendă sub busolă numește work offset-ul activ și vederea.
- **Vederea implicită** privește dinspre operator, din față și de sus (+X, -Y, +Z).
- **WCS page** indică, în textul afișat la trecerea cursorului peste un buton de rotire cu un sfert de tură care este estompat, de ce este estompat. Rândurile Flip X, Flip Y și Flip Z arată ca niște butoane.

### Aspect și contrast

Interfața folosește paleta SolidCraft, fonturile IBM Plex și regula sa de contrast: textul principal are un contrast de cel puțin 4.5:1, iar etichetele secundare de cel puțin 3:1 în temele încorporate. Fila operației deschise și butoanele principale activate folosesc o umplere de accent mai închisă, astfel încât etichetele lor să respecte această regulă. Pastila **Donate** este un control simplu din bara aplicației, în nuanța proprie a barei, astfel încât **Generate** să rămână singura acțiune principală. Avertismentele, erorile și mesajele de succes își păstrează propriile culori. Ferestrele, dialogurile și meniurile au un chenar foarte subțire, colțuri mai rotunjite și o umbră, iar controalele de formular (casete de bifare, butoane, liste derulante, câmpuri numerice) sunt cele ale setului de componente; un câmp numeric pe care îl părăsiți fără să tastați își păstrează valoarea exactă.

Treceți cursorul peste orice buton din panglică pentru a citi ce face. O operație estompată explică motivul în indicația sa, de exemplu "No tool yet - add one (Setup > Tools)" (nicio sculă încă - adăugați una) sau "No stock yet - set up stock first (Setup > Stock)" (niciun semifabricat încă - configurați mai întâi semifabricatul).

Toate comenzile rapide de la tastatură și gesturile mouse-ului, pentru Windows, Linux și macOS, se găsesc pe pagina [Tastatură și mouse](@/guide/getting-started/keyboard-and-mouse.md).

### Pagina de start

Când porniți CamCraft fără a indica un fișier, acesta redeschide proiectul care era deschis la ultima închidere normală, dacă opțiunea **Reopen the last project at start** este activată (Settings > Appearance). În caz contrar, afișează pagina de start în locul panourilor. Pagina listează proiectele recente, începând cu cele mai noi. Faceți clic pe un proiect pentru a-l deschide. Un fișier de proiect care nu mai există este estompat și marcat cu **(missing)**; treceți cursorul peste el pentru a vedea unde se afla. Pagina conține și **Open project…**, **New project** și **Back to the project**.

Butonul **Home** din bara aplicației afișează din nou pagina în orice moment. Apăsați-l din nou sau alegeți **Back to the project** pentru a reveni la document. Pagina se închide singură când documentul se schimbă, de exemplu când se deschide un proiect. Deschiderea unui proiect din pagină cere mai întâi confirmare dacă aveți modificări nesalvate, la fel ca orice deschidere de proiect. Panglica afișează numărul versiunii când este loc.

### Deschiderea unui proiect exemplu

Un pachet de lansare include proiecte exemplu într-un dosar `examples` de lângă program. Alegeți {{ <icon name="file-import" /> }} **Open** în grupul File din fila **Setup**, apoi **Open example** și selectați un proiect. Lista afișează fișierele de proiect (`.cc` și `.camproj`) din acel dosar, în ordinea numelor. Dacă dosarul nu conține niciunul, intrarea afișează **No example projects**. Intrarea lipsește când dosarul lipsește și în versiunea pentru browser. Deschiderea unui exemplu cere mai întâi confirmare dacă aveți modificări nesalvate, la fel ca orice deschidere de proiect.

### Deschiderea unui fișier din linia de comandă

Executabilul pentru desktop acceptă un singur fișier în linia de comandă:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Un fișier model este importat; un fișier de proiect este deschis. Calea poate fi însoțită de opțiuni. Un fișier care nu poate fi citit, o extensie necunoscută sau mai multe căi de fișiere produc un mesaj de stare `open refused` și lasă un proiect gol. Consultați [Linia de comandă](@/guide/automate/cli.md#open-a-file-in-the-window) pentru extensiile acceptate și pentru diferența față de instrumentul fără interfață grafică. Deschiderea fără interfață grafică a unui proiect al cărui fișier model asociat s-a modificat de la ultima salvare deschide totuși proiectul: fișierul modificat este importat din nou, iar deschiderea nu este considerată eșuată.

### Ce vedeți după deschiderea unui document

Deschiderea unui document încadrează camera pe piesa și semifabricatul deschise, astfel încât rotirea pe orbită se face în jurul piesei, nu în jurul țintei vederii anterioare. Apăsați F pentru a încadra din nou în orice moment. La un strung, zona de vizualizare așază axa arborelui principal de la stânga la dreapta, cu sania transversală în sus (un mill-turn, adică un strung cu scule antrenate, păstrează vederea de frezare). Aceasta modifică doar vederea, nu work offset-ul și nici programul generat de post-procesor.

### Notificări de actualizare

Aplicația desktop verifică GitHub Releases la pornire, cel mult o dată la 24 de ore. Când găsește o versiune mai nouă, în panglică apare **Update available: vX.Y.Z**. Selectați acest mesaj pentru a deschide notele de lansare în browser. Pentru a dezactiva verificările la pornire, debifați **Check for updates** în **Settings**.

### Despre

**Settings** are o secțiune **Despre**: ce este CamCraft, legături către responsabilul proiectului și către depozit, **Version**, **Build time** și **Source commit** ale versiunii compilate, legături către notificările pentru componentele terțe și către licența CamCraft, precum și o listă **Contributors** cu numele de utilizator GitHub publice. Lista este stocată în versiunea compilată și se afișează și fără conexiune; o versiune compilată fără ea precizează acest lucru. Roboții, responsabilul proiectului și numele de utilizator din lista de excludere nu sunt afișate. CamCraft este independent de Autodesk, care deține marca comercială HSMWorks.

### Teme și cititoare de ecran

Panglica, titlurile grupurilor ei, filele operațiilor și arborele browserului își preiau dimensiunile și culorile din temă, astfel încât textul și pictogramele se citesc clar atât în Horizon Day, cât și în Teal Night. Rândurile din browser, comutatoarele lor cu ochi și rândurile din meniul contextual au etichete de accesibilitate, astfel încât un cititor de ecran sau un test automat le poate denumi.

Lista de teme de pe pagina **Appearance** din **Settings** începe cu **Dark** și **Light**, urmate de temele integrate în stilul SolidCraft, precum Nord, Gruvbox, Tokyo Night și SolidCraft 95. Listele scurte de teme (**View > Theme** și butonul de temă din panglică) se încheie cu **More themes…**, care deschide acea pagină. O temă schimbă ferestrele, meniurile și panourile; vederea 3D păstrează fundalul temei Dark sau Light, astfel încât traseele sculei, mișcările și avertismentele se citesc la fel în orice temă. **Browse…** încarcă un fișier de temă în formatul propriu al CamCraft sau în formatul de teme SolidCraft. O temă pe care modul activ de vedere cromatică nu o poate citi este refuzată chiar la selectare, iar mesajul îi indică numele ("theme not selected: ..." (temă neselectată)), și nu se schimbă nimic.

### Grosimea liniilor și anti-aliasing

Deschideți **Settings** din bara aplicației, apoi selectați **Graphics** pentru a stabili cum desenează fereastra de vizualizare:

- **Line width** (1, 1.5, 2 sau 3 pt; 1.5 este valoarea implicită) stabilește grosimea traseelor sculei, a planurilor de înălțime, a contururilor și a axelor. Aceste linii au întotdeauna margini netede.
- **Anti-aliasing** (Off, 2x sau 4x; 4x este valoarea implicită) netezește muchiile modelelor și ale semifabricatului. 4x folosește cea mai multă memorie grafică; reduceți valoarea pe un cip grafic integrat lent. O valoare pe care dispozitivul grafic nu o oferă este afișată, dar nu poate fi aleasă.

Ambele opțiuni se păstrează pentru următoarea pornire.

Fereastra **Settings** are în stânga o listă de pagini și un câmp de căutare care găsește o setare pe orice pagină. O opțiune se vede imediat, dar este scrisă numai când faceți clic pe **Apply** sau **OK**. **Cancel** sau Esc anulează toate modificările. **Restore page defaults** readuce pagina deschisă la valorile ei implicite. Setările nu fac parte din istoricul de anulare.

## Cardul Issues

**Issues card** este fereastra de informații și erori de sub vedere. Este un card al gazdei de panouri, la fel ca celelalte, așa că îl puteți andoca, plia și face flotant. O dispunere nouă pornește cu el închis, iar un card închis apare ca o pastilă. Rândul său de file are trei file: **Probleme**, cu numărul de probleme deschise; **Lucrări**, cu numărul de generări în curs și în așteptare; și **Verificări**. Cardul se deschide pe fila Issues.

### Probleme

Fila Issues are câte un rând pentru fiecare problemă deschisă. Fiecare rând este un card de raport: titlul este cauza într-o singură propoziție, subtitlul este cuvântul pentru nivelul ei (eșuat, învechit, de verificat sau notă) și are un singur buton de remediere. Desfășurați un rând pentru detalii; **Copy details** copiază întreaga cauză, iar cauza apare și în textul afișat la trecerea cursorului peste rând. Butonul **Report** al cardului deschide fereastra pentru raportarea unei probleme. Butonul său **Delete** nu șterge nimic: o problemă dispare când cauza ei este remediată, iar linia de stare spune acest lucru. Rândurile eșuate apar primele, iar numărul de pe filă numără toate rândurile.

| Cauza | Butonul | Ce face |
|---|---|---|
| Scula nu este potrivită pentru operație | **Choose tool** | Deschide pagina operației la rândul sculei (Tool) |
| Post-procesorul refuză operația | **Show warnings** | Deschide pagina operației |
| Ultima generare a operației a eșuat (o stare Failed memorată, consultați [Citirea unui refuz](@/guide/reference/refusals.md)) | **Regenerate** | Generează din nou operația, la fel ca butonul ei Generate |
| O fereastră **Post refused** este deschisă | **Show refusal** | Aduce acea fereastră în față |
| Traseul sculei este învechit | **Regenerate** | Generează din nou operația, la fel ca butonul ei Generate |
| Operația are avertismente de citit | **Show warnings** | Deschide pagina operației |
| Operația are numai note privind intrarea | **Show warnings** | Deschide pagina operației |
| O prindere nu are mașină | **Choose machine** | Deschide pagina Machine a acelei prinderi |

O operație care nu a fost niciodată generată nu are rând; browserul o arată ca **never**. Rândurile citesc aceeași stare a operației ca browserul, banda Properties și linia de stare, așa că cele patru nu se contrazic niciodată. Cardul este singurul loc care spune motivul unei erori: o generare eșuată deschide cardul la rândul ei, iar banda și rândul din browser trimit la acesta. Un rând de refuz rămâne după ce editați documentul și adaugă "The document has changed since." (documentul s-a modificat între timp). Rândul dispare când rularea post-procesorului reușește, când închideți fereastra **Post refused** sau când deschideți ori începeți alt document.

### Lucrări

Fila Jobs are un rând pentru generarea în curs: operația, timpul de când rulează, cât a avansat (un procent sau un pas, când generatorul nu dă un total), o bară și **Cancel**. Fiecare lucrare în așteptare are și ea un rând cu **Cancel**. Butonul Cancel al unui rând oprește numai acea lucrare, iar coada continuă; **Cancel generation** din suprapunerea de peste vedere oprește în continuare lucrarea în curs și renunță la coadă. Sub ele, fila listează operațiile eșuate și refuzate (fiecare spune "see Issues" (vedeți Issues)), o eroare pe care nicio stare de operație nu o înregistrează, cu întreaga ei cauză, și încheierile recente prin generare sau anulare. Eticheta filei numără separat lucrările eșuate și cele refuzate, de exemplu "Jobs 0 · 1 failed". O rulare a post-procesorului în curs ocupă primul rând.

### Verificări

Fila Checks are trei rânduri: **Collision**, **Machine travel** și **Fixture**. Fiecare indică reușit, eșuat sau neexecutat. O verificare reușește numai când fiecare operație are un traseu al sculei actual și nu s-a găsit nimic; altfel nu a fost executată și spune câte operații sunt în această situație. Fără mașină, verificările de cursă și de dispozitiv de prindere nu au fost executate. Rândul Fixture își numără corpurile. Dacă nu găsește nicio coliziune și omite un corp, afișează **partly checked** și "Not checked: ghost (no geometry to read)." (neverificat: ghost, nu există geometrie de citit). O verificare eșuată apare în eticheta filei ("Checks · 1 failed"). Condiția de trecere la post-procesor se aplică în continuare.

### Pastila Issues

Pliați sau închideți cardul și acesta devine **Issues pill** în partea din stânga jos a vederii. Pastila afișează "Issues" și apoi un simbol și numerele ca text, de exemplu "1 failed · 1 note". O fereastră **Post refused** deschisă se numără separat ca "refused", astfel încât numărul "failed" este egal cu numărul operațiilor eșuate și refuzate din pastila browserului. Un clic pe pastilă deschide din nou cardul. Butonul de închidere al pastilei nu o golește ("Issues cannot be cleared" (problemele nu pot fi golite)): problemele dispar când cauzele lor sunt remediate.

<a id="a-first-toolpath"></a>

## Un prim traseu al sculei

1. **Importați un model.** Faceți clic pe {{ <icon name="folder-open" /> }} **Model** și alegeți un fișier STL, OBJ sau STEP. Dacă un caroiaj importat are găuri, pagina modelului are **Repair mesh**, care unește vârfurile, umple găurile și raportează ce a modificat. Învelișurile STL și OBJ închise, cu orientare spre interior, sunt întoarse spre exterior la import, astfel încât verificările lor de solid folosesc exteriorul piesei. Un înveliș închis STEP al cărui caroiaj rezultă cu pereți lipsă se poate încărca drept **Incomplete**, pentru vizualizare și prindere. Pagina lui indică gaura; orice operație pe el este refuzată la post-procesor. Exportați din nou un model fără defecte sau importați un STL; mărirea limitei de fațete nu repară pereții lipsă.
2. **Stabiliți semifabricatul.** Faceți clic pe {{ <icon name="tree-stock" /> }} **Stock**. Semifabricatul este o cutie, un cilindru sau o copie a unui model.
3. **Plasați work offset-ul.** Faceți clic pe {{ <icon name="tree-wcs" /> }} **Origin** pentru a stabili sistemul de coordonate al piesei (WCS) în care este scris programul.
4. **Adăugați o sculă.** Faceți clic pe {{ <icon name="tools" /> }} **Tools**, apoi pe **New tool…**. Completați tipul și dimensiunea sculei așchietoare, apoi alegeți **Add tool**. Consultați [Scule și biblioteci de scule](@/guide/set-up/tools.md) pentru portscule, numerele sculelor și importul și exportul bibliotecilor `.camtools`.
5. **Adăugați o operație.** Alegeți una dintr-un grup de operații, de exemplu {{ <icon name="op-face" /> }} **Face** din fila **2D**. Pagina ei se deschide cu filele: Geometrie, Înălțimi, Treceri, Apropiere / Îndepărtare, Avansuri (și Mașină pentru câteva tipuri). Un tip afișează numai filele pentru care are setări.
6. **Generați.** Faceți clic pe {{ <icon name="act-generate" /> }} **Generate** în partea de jos a paginii. **Apply** salvează setările editate fără a genera; **Clear toolpath** elimină traseul, dar păstrează operația.
7. **Verificați-l.** Folosiți {{ <icon name="act-simulate" /> }} **Simulate** pentru a rula programul pe semifabricat și {{ <icon name="tree-stock" /> }} **Deviate** pentru a compara semifabricatul prelucrat cu modelul.
8. {{ <icon name="device-floppy" /> }} **Save** salvează proiectul (`.cc`), apoi {{ <icon name="act-post" /> }} [post-procesați-l](@/guide/check-and-post/posting.md).

Mai multe sarcini: [Fluxuri de lucru uzuale](@/guide/getting-started/workflows.md).

Prime piese complete, fiecare pe o singură mașină: [Prima dumneavoastră piesă pe router](@/guide/getting-started/first-router-part.md) (o lucrare pe router în materiale în plăci) și [Prima dumneavoastră piesă în 4 axe](@/guide/getting-started/first-4axis-part.md) (lucru indexat 3+1 pe un Tormach 770MX cu un microARC 4). Pe aceeași mașină, [Primul dumneavoastră program continuu în 4 axe](@/guide/getting-started/first-continuous-4axis-part.md) rulează post-procesorul și execută o așchiere în gol cu un program care rotește A în timpul mișcărilor de avans.

## Anulare

Fiecare modificare a documentului este o comandă, astfel încât Ctrl+Z și Ctrl+Y (Cmd+Z și Cmd+Y pe macOS) parcurg pas cu pas importurile, semifabricatul, sculele, setările operațiilor și prinderile. Schimbările de temă, mișcarea vederii, trecerea cursorului peste elemente și poziția de redare a simulării nu fac parte din istoric.

Înainte de a importa un model, citiți [Unități și coordonate](@/guide/reference/units-and-coordinates.md): un fișier STL sau OBJ nu are unitate de măsură, iar o eroare de 25.4 ori este ușor de trecut cu vederea.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
