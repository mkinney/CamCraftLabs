+++
title = "Amplasări"
description = "Semifabricat, work offset-uri, mașini, post-procesoare și dispozitive de prindere, pentru fiecare amplasare."
weight = 1
aliases = ["guide/setups/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

O amplasare conține semifabricatul, work offset-ul, mașina, post-procesorul, dispozitivele de prindere și sculele pentru o singură prindere a piesei. **Create first setup** (Setup > Setups) transformă semifabricatul și work offset-ul documentului într-o amplasare explicită. **New setup** adaugă încă una. O amplasare goală, fără mașină moștenită, folosește mașina din Machines Library stabilită cu **Set as default**. Operațiile eșuate și cele suprimate se iau în calcul. **Issues** explică valorile implicite omise sau refuzate cât timp amplasarea se află în proiectul deschis și nu are mașină.

## Amplasarea în browser

Fiecare amplasare apare în browser. Faceți clic pe rândul propriu al amplasării {{ <icon name="tree-setup" /> }} pentru pagina ei **Settings**: dacă este amplasarea activă, de unde provine semifabricatul ei, cum este aliniată piesa și eticheta WCS pe care o scrie post-procesorul. Sub acesta se află rândurile amplasării:

- {{ <icon name="tree-wcs" /> }} **WCS:** work offset-ul amplasării.
- {{ <icon name="tree-stock" /> }} **Stock:** semifabricatul amplasării.
- {{ <icon name="tree-op-group" /> }} **Operations:** operațiile amplasării.
- {{ <icon name="tree-machine" /> }} **Machine:** mașina amplasării. Aceasta poate urma mașina documentului sau poate avea propria mașină. **Load machine (.mch)** încarcă un fișier de mașină. În browser, un fișier de mașină sau de post-procesor pe care îl încărcați durează cât sesiunea și este marcat cu **(this session)** în liste. Încărcarea unui fișier al cărui nume de mașină este deja folosit, dar cu un text diferit, este refuzată, iar originalul rămâne disponibil. Un singur fișier de mașină sau de post-procesor de peste 32 MiB este refuzat înainte ca browserul să îl citească. La o mașină care rotește obiectul de prelucrat pe o axă rotativă, această pagină precizează și originea WCS a amplasării față de pivotul axei rotative, de care post-procesorul are nevoie: consultați [Rotirea la divizare](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** post-procesorul cu care scrie amplasarea: un post-procesor încorporat sau **Load post (.cps)** pentru un script propriu.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** menghine, bride și alte elemente de prindere a piesei, importate sau plasate din biblioteca de dispozitive de prindere. Consultați [Prinderea piesei și dispozitivele de prindere](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** sculele folosite de operațiile acestei amplasări, în ordinea schimbării.

![Prezentare generală a unei amplasări în CamCraft, cu arborele browserului, piesa, conturul semifabricatului, work offset-ul și traiectoriile 2D generate](../../../images/guide/setup-overview.png)

## Grupuri în browser

Modelele pot fi organizate în browser în **grupuri de modele** persistente. Un grup are o cheie stabilă (`ModelGroup1`, `ModelGroup2`, ...), care nu se schimbă niciodată, și o etichetă afișată pe care o puteți redenumi. Un model aparține cel mult unui grup, iar un grup nu conține geometrie: nu este niciodată sursa unei operații și nu modifică semifabricatul, simularea sau rezultatul post-procesat.

Faceți clic dreapta pe un model și, sub **Group**, alegeți **Add to group…** (oferă **New model group…** și grupurile existente), **Move to group…** sau **Remove from group**. Faceți clic dreapta pe rândul unui grup pentru **Rename**, **Add models…**, **Hide group** sau **Show group** și **Delete group (keep models)**. Rândul unui grup deschide pagina Model Group; acesta selectează grupul, nu și membrii lui. Un comutator de extindere de pe rând afișează sau ascunde membrii. **Hide group** ascunde membrii în vedere, în plus față de starea stabilită cu pictograma ochi proprie fiecărui model, astfel încât un model pe care îl ascunseserăți rămâne ascuns când grupul este afișat din nou. Ștergerea unui grup îi păstrează modelele, iar anularea ștergerii unui model îl pune înapoi la locul lui în grupul său.

Grupurile sunt salvate în fișierul de proiect, iar un fișier fără grupuri rămâne neschimbat. Instrumentele MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` și `remove_model_from_group` fac același lucru ca browserul, fiecare într-un singur pas de anulare. Transformările de grup, copiile, matricele și grupurile imbricate nu fac parte din această versiune.

<a id="place-a-dxf-profile"></a>

## Plasarea unui profil DXF

Un desen tehnic DXF este un profil pe semifabricatul unei singure amplasări, nu un model solid. Creați mai întâi semifabricatul. Pe pagina **Stock**, deschideți **DXF profiles** și alegeți **Add DXF profile…**. În aplicația desktop puteți, de asemenea, să trageți un singur fișier `.dxf` peste fereastră pentru a-l importa pe semifabricatul amplasării active. O plasare prin tragere fără semifabricat este refuzată: "make a stock first (Setup > Stock)". Plasările prin tragere în browser sunt refuzate; folosiți aplicația desktop pentru acest flux de lucru.

Comenzile de automatizare `import_dxf` (MCP) și `cam.importDxf(path, { setup, units, join_tol, name })` (script) îl plasează pe partea de sus a semifabricatului, în originea semifabricatului. Pentru un semifabricat paralelipipedic sau cilindric, această origine este centrul XY. Un semifabricat mutat sau redimensionat își duce profilul cu el.

Fiecare rând de profil are **Profile X**, **Profile Y** și **Profile angle (deg)**. Alegeți **Place profile** pentru a aplica plasarea, **Hide profile** sau **Show profile** pentru a schimba vizibilitatea ori **Delete profile** pentru a-l elimina. De exemplu, X 10 mm, Y 5 mm și unghiul 90 plasează desenul tehnic la 10 mm transversal și 5 mm longitudinal pe fața suprafeței semifabricatului, rotit cu un sfert de rotație. Echivalentul în automatizare este `move_dxf_profile`. Profilul rămâne pe acea față a suprafeței; nu are o deplasare Z independentă. Importul, plasarea și ștergerea pot fi anulate; ascunderea este o stare a vederii.

Un desen tehnic fără unități așteaptă la **DXF units** și își afișează lățimea și înălțimea în ambele interpretări. Alegeți **Millimeters** sau **Inches** în funcție de unitățile în care a fost conceput desenul tehnic. **Cancel** nu plasează nimic; CamCraft nu ghicește niciodată unitățile. Automatizarea refuză importul până când unitățile sunt precizate. Citiți rezumatul importului pentru elementele DXF omise.

Două defecte ale desenului tehnic nu mai duc la pierderea întregului contur. Un vârf de polilinie repetat (un segment de lungime zero) este omis și numărat în rezumatul importului ca "zero-length polyline segment", pe când înainte desenul tehnic era refuzat. O linie sau un arc ale cărui capete se află în limita toleranței de unire este refuzat individual, printr-un mesaj care îl numește, iar elementele vecine se unesc numai acolo unde propriile lor capete se află în limita toleranței, astfel încât restul unui contur închis își păstrează bucla, iar un interval mai mare rămâne deschis.

**Editați chain-urile unui profil.** Fiecare rând de profil DXF sau SVG de pe pagina Stock (semifabricat) are două acțiuni, aceleași comenzi anulabile ca instrumentele MCP. Bifați chain-uri, tastați un strat țintă și alegeți **Move chains to layer**: un nume de strat nou creează stratul. **Split into parts** transformă profilul în câte un profil pentru fiecare piesă. Un refuz ("DXF profile chains not moved: ..." sau "DXF profile not split: ...") apare pe pagină și nu modifică nimic: de exemplu, un nume de strat necompletat, niciun chain bifat sau un profil format dintr-o singură piesă.

Importul DXF expandează blocurile. Fiecare INSERT plasează liniile, arcele, cercurile, curbele spline și elipsele blocului său. Plasarea poate muta, roti, scala și oglindi blocul și îl poate repeta pe rânduri și coloane. Blocurile imbricate sunt citite până la 8 niveluri. Scările inegale, precum și curbele spline și elipsele la fiecare dimensiune plasată, devin arce tangente cu o abatere de cel mult 1 µm. Un bloc care se conține pe sine, un bloc lipsă și un număr prea mare de copii sunt refuzate printr-un mesaj care le numește. Un fișier deteriorat care ascunde o înregistrare MPOLYGON sau de suprafață 3D într-o secțiune fără geometrie este refuzat, nu citit fără acea înregistrare.

**Operații acceptate:** Contur 2D, Teșitură 2D, Trace și Engrave pot genera dintr-un profil întreg sau din chain-uri ori straturi selectate. Teșitura necesită chain-uri închise. Pocket 2D, Adaptive 2D și Offset 2D necesită chain-uri închise sau straturi alese și refuză un profil întreg ca sursă. Canal și Canal trohoidal necesită un singur chain ales; Contur cu sârmă necesită un singur chain închis ales. Fiecare tip își păstrează propriile verificări pentru sculă, semifabricat și geometrie. Celelalte tipuri refuză generarea din profil printr-un mesaj care numește tipul. Consultați [Profiluri DXF](@/guide/operations/operations-2d.md#dxf-profiles) pentru celelalte limitări de frezare. O operație 3D necesită un model solid. Înălțimile legate de partea de sus și de partea de jos a modelului nu au nicio valoare pentru un profil; folosiți referințe raportate la semifabricat sau fixe.

**Modificare incompatibilă a fișierului:** profilurile necesită versiunea 71 sau mai nouă a formatului de proiect. O compilare care citește numai versiunea 70 sau mai veche refuză un fișier mai nou, în loc să deschidă amplasarea fără profilurile ei. Păstrați o copie mai veche pentru cazul în care trebuie să reveniți la o compilare mai veche.

## Text tastat ca forme de contur

Textul contur creează forme închise de litere într-un font **TrueType**. Este diferit de traseele dintr-o singură linie folosite pentru gravarea textului. Bucla interioară a unei litere, cum este golul din O, rămâne un gol. Formele sunt stocate în proiect ca un profil pe partea de sus a semifabricatului amplasării; fontul nu este necesar pentru a redeschide acel profil.

Încă nu există în aplicația desktop un dialog pentru fonturi de contur sau un selector de fonturi. Creați mai întâi semifabricatul, apoi folosiți un [agent MCP](@/guide/automate/mcp.md) conectat la aplicație pentru a apela `insert_outline_text`. De exemplu, argumentele instrumentului de mai jos așază capătul din stânga al liniei de bază la 10 mm pe lățime și 5 mm în lungul feței de sus a semifabricatului, față de originea acesteia. Înlocuiți calea fontului cu un fișier de pe calculatorul pe care rulează CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` este înălțimea majusculelor fontului în mm, de la 0.5 la 1000. `angle` rotește linia de bază în sens antiorar, în grade, privit de sus. `letter_spacing` adaugă un spațiu în mm între litere. Folosiți un fișier `.ttf` sau un fișier `.otf` cu contururi TrueType. Contururile CFF, colecțiile de fonturi, caracterele lipsă, contururile care se intersectează sau se ating și textul gol sunt refuzate cu un mesaj care numește problema. Amplasarea trebuie să aibă un semifabricat.

Rezultatul apare împreună cu celelalte **DXF profiles** pe pagina Stock. Folosiți **Profile X**, **Profile Y**, **Profile angle (deg)** și **Place profile** pentru a-l muta, așa cum este descris mai sus. Inserarea este un singur pas de anulare. Salvarea proiectului păstrează formele închise. Operațiile pe profil acceptate și limitele lor de mai sus se aplică și textului de contur, inclusiv regula de suprapunere a regiunilor eșantionate pentru operația de teșitură 2D Chamfer. De exemplu, 2D Contour poate urma conturul unei litere, sau 2D Chamfer poate face o teșitură pe marginea lui închisă; niciuna dintre operații nu tratează conturul ca pe o piesă solidă și nu acordă permisiunea de așchiere într-o piesă păstrată. O operație 2D Pocket, Adaptive sau Offset golește chain-urile închise selectate ale literelor. Bucla interioară a unei litere (de exemplu la "O") este o insulă numai atunci când este selectată și ea.

## Text introdus pentru gravare

Introduceți textul pe pagina operației Engrave: consultați [Engrave: Text introdus](../../operations/operations-2d/#typed-text). Pe pagina **Stock**, în grupul de profiluri, **Add text…** deschide același formular. **Insert text** creează un profil care poate fi anulat; alegeți-l ca **Source** al unei operații Engrave. Butonul este dezactivat cât timp amplasarea nu are semifabricat, iar un text refuzat rămâne în formular pentru a-l corecta. Deschiderea sau începerea altui proiect șterge ciorna textului.

## Modele legate

Importul unui model dintr-un fișier în aplicația desktop înregistrează o legătură către acel fișier sursă. Când fișierul se modifică, CamCraft îl importă din nou prin comanda normală de import. Astfel se păstrează identitatea modelului, iar traseele de sculă dependente devin perimate. După o modificare a sursei, regenerați și verificați lucrarea. Implicit, nimic nu se generează și nu trece prin post-procesor în mod automat. Importul este un singur pas de anulare. Anularea păstrează modelul vechi până când fișierul se modifică din nou. Dacă fișierul lipsește sau nu poate fi citit, modelul este păstrat, iar problema este raportată pe linia de stare.

Pentru ca traseele de sculă să urmeze modificările fără un clic, activați **Regenerate toolpaths when a linked model changes** pe pagina **Tools and import** din **Settings**. Opțiunea este dezactivată implicit. Când este activată, CamCraft așteaptă până când fișierul nu s-a mai modificat timp de aproximativ o secundă, îl importă din nou, apoi regenerează operațiile pe care modificarea le-a făcut Stale, așa cum face **Regenerate all stale**. O operație care era Stale înainte de modificare este lăsată în seama dumneavoastră. O operație care nu poate fi regenerată își păstrează vechiul traseu de sculă, rămâne Stale și este numită pe linia de stare. Nimic nu este post-procesat sau salvat. Regenerarea este un pas de anulare separat, după import. Dacă fișierul se modifică în timpul unei regenerări, CamCraft o lasă să se termine, apoi importă fișierul și regenerează din nou.

Un model dintr-un fișier SolidCraft `.sc` își păstrează selecțiile la un astfel de reimport, acolo unde se poate. Selecția unei fețe sau a unui petic urmează fața cu același nume SolidCraft, iar selecția unui chain de muchii urmează chain-ul care trece între aceleași fețe numite de fiecare parte. O selecție urmează fața sau chain-ul numai când numele nu lasă nicio îndoială. O selecție care nu le poate urma rămâne cum era, raportul de reimport o numește (o muchie, de exemplu, ca `edge 'F2:bottom | F2:side:a'`), operația apare ca necesitând verificare, iar generarea o refuză în continuare, cu un mesaj care numește selecția pierdută.

**Save As** într-un alt folder păstrează fiecare legătură relativă către același fișier. Înainte de salvare, CamCraft rescrie fiecare legătură relativă în raport cu noul folder (`parts/x.stl` salvat din `old/` în `new/` devine `../old/parts/x.stl`), ca un singur pas de anulare care intră în istoric numai când salvarea reușește. O salvare eșuată restabilește legăturile. Legăturile absolute și o salvare în același folder nu se modifică și nici prima salvare a unui proiect care nu a fost salvat niciodată. O legătură care nu poate fi scrisă relativ (un fișier pe altă unitate sau un folder care nu poate fi citit) devine calea absolută. Fereastra, scriptul `cam.save` și comanda MCP `save_project` fac toate acest lucru, iar linia de stare spune câte legături au fost rescrise.

Pentru a opri actualizările, faceți clic dreapta pe model în browser și alegeți **Unlink from** urmat de numele fișierului. Anularea restabilește legătura. Comanda MCP `set_model_link` poate crea o legătură către altă cale sau poate șterge legătura. Un fișier sursă mutat are nevoie de o legătură nouă; în fereastră nu există încă un buton Link to file. Consultați [deschiderea unui fișier din linia de comandă](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Work offset

Fiecare amplasare are un singur {{ <icon name="tree-wcs" /> }} sistem de coordonate de lucru. G54 până la G59 este doar eticheta pe care post-procesorul o scrie pentru acesta. Înălțimile măsurate de la work offset citesc offset-ul amplasării.

Pe pagina WCS, **Pick markers in viewport** acceptă marcajele casetei, colțurile piesei și centrele muchiilor rotunde. Un marcaj al casetei are prioritate când punctele se suprapun. Un clic pe un colț al piesei plasează originea acolo; o muchie rotundă îi furnizează centrul.

La o amplasare de frezare, pagina WCS dezactivează **Tilt about X (roll)**, **Tilt about Y (pitch)** și butoanele **Turn X+**, **Turn X-**, **Turn Y+** și **Turn Y-**, deoarece la frezare așchierea se face în lungul axei Z a mașinii, iar generarea refuză un work offset înclinat față de Z. O indicație trimite la **Part alignment** pe pagina Setup, care rotește în schimb piesa. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** și **Level** rămân active. O valoare introdusă se aplică atunci când părăsiți câmpul ei, ca un singur pas de anulare. La un strung, câmpurile de înclinare și toate cele șase butoane de rotire rămân active. Dacă un work offset de frezare existent este deja înclinat, pagina avertizează că generarea îl va refuza: faceți clic pe **Level**, apoi rotiți piesa cu Part alignment.

Opțiunile de aliniere ale amplasării pot alinia o piesă pornind de la fețe, axe, trei puncte sau peretele unui cilindru. Pentru un cilindru, alegeți **Pick wall**, selectați peretele său curbat, alegeți axa țintă și, opțional, un unghi sau o inversare, apoi alegeți **Apply cylinder**. **Place origin** poate folosi o casetă a semifabricatului, o casetă a modelului sau un vârf selectat, păstrând rotația WCS. Aceste modificări pot fi anulate. MCP oferă aceleași comenzi pentru cilindru și origine.

Când o axă a work offset-ului este inversată, pagina WCS afișează refuzul post-procesorului pentru acea inversare, dacă post-procesorul o refuză. Pagina spune că programul este oglindit numai când post-procesorul permite inversarea. Fără nicio axă inversată, pagina nu afișează nicio notă despre inversare.

Operațiile Face (suprafață frontală), Contour (contur), Pocket (buzunar) și 2D Adaptive pot genera elemente selectate într-o amplasare de frezare aliniată. **3D Pocket**, **3D Adaptive** și **3D Finish** funcționează și ele acolo, inclusiv opțiunile pentru zonă și contururile de delimitare selectate în sistemul amplasării. Opțiunile suplimentare pentru zonă la tipurile 2D, înclinarea combinată cu selecții și tipurile de operații neverificate primesc în continuare refuzuri care le numesc. Păstrați fiecare selecție împreună cu amplasarea pentru care este destinată; modificarea alinierii face perimate traseele afectate.

<a id="carrying-stock-to-the-next-setup"></a>

## Transferul semifabricatului în amplasarea următoare

**New setup** cu **Carry stock and WCS over** bifat pornește noua amplasare de la o copie a semifabricatului și a poziției work offset-ului din amplasarea activă; repoziționați copia pentru a descrie cum este prinsă din nou piesa.

Copia se face o singură dată. Dacă semifabricatul primei amplasări este mărit ulterior, iar noua amplasare folosește încă propria copie needitată, post-procesorul este blocat: mesajul numește ambele amplasări și cât depășește semifabricatul mai mare copia. Setați din nou semifabricatul noii amplasări sau lăsați-o să preia ce rămâne după amplasarea dinaintea ei. O copie a unei copii este comparată cu primul semifabricat din care provine. Un semifabricat pe care îl setați dumneavoastră nu este comparat.

Pe pagina Settings a oricărei amplasări de după prima, sursa semifabricatului poate fi în schimb ceea ce rămâne după amplasarea dinaintea ei. Verificarea, prelucrarea de rest și verificările dispozitivului de prindere din acea amplasare văd atunci materialul lăsat de amplasarea anterioară, nu semifabricatul brut. CamCraft refuză această alegere, cu un mesaj care o numește, când nu poate verifica transferul, de exemplu între amplasări pe mașini diferite.

O amplasare cu piesa pusă pe lateral poate prelua semifabricatul anterior prin orice rotire în jurul axelor X, Y sau Z, nu numai printr-un sfert de rotație (90 de grade): o înclinare de 30 de grade pe trunnion și o rotire oblică se preiau și ele. Rămân refuzate, cu un mesaj care le numește, preluarea între amplasări pe mașini diferite, o rotire care oglindește piesa, preluarea pe o mașină care nu este de frezat și o rotire înclinată pe un semifabricat pe care îl păstrează motorul de simulare cu câmp de înălțimi. La o preluare pe lateral, simularea pe coloane păstrează un înveliș acoperitor, prudent: poate reține material în plus, dar nu îndepărtează niciodată material doar pentru că amplasarea s-a rotit. Citiți nota despre preluare din raportul de verificare.

Când istoricul așchierilor este prea mare pentru a fi citit exact (numărul coloanelor înmulțit cu numărul așchierilor depășește zece milioane), de exemplu după o degroșare a întregului model, o amplasare pe lateral este transferată ca înveliș al coloanelor și nu este refuzată. Învelișul nu este niciodată mai mic decât corpul și este cu cel mult o celulă mai mare pe o față rotită, iar așchierile de după rotire sunt trecute în coloane. Amplasarea următoare nu mai este evaluată față de blocul brut, astfel că verificările portsculei și cozii din această amplasare nu semnalează semifabricatul neașchiat drept piesă. Orice alt refuz al citirii exacte, cum ar fi cel pentru o geometrie nefinită, rămâne în continuare un refuz, iar mesajul numește cauza.

Un semifabricat de tip bloc care își păstrează istoricul așchierilor păstrează la o rotire pe lateral, de un sfert de rotație sau nu, și pereții și cavitățile prelucrate, nu numai înălțimile coloanelor. Transferul păstrează geometria măturată de sculă și citește intervale separate de material de-a lungul noilor coloane, iar așchierile ulterioare, decupările semifabricatului și rotirile următoare le păstrează. Verificările dispozitivelor de prindere folosesc aceste intervale, astfel că un dispozitiv de prindere poate atinge un perete finisat sau poate sta într-o cavitate fără o coliziune falsă. O așchiere ulterioară care străpunge piesa este în continuare detectată.

Verdictul păstrează o supraașchiere făcută înainte de rotire, chiar dacă acel înveliș o ascunde în noua vedere. Înainte de a reține supraașchierile, el ia în calcul teșiturile, debavurările și marcajele declarate ale amplasării care se încheie, inclusiv atunci când amplasarea următoare pornește de la un bloc nou. O așchiere mai adâncă decât finisarea declarată rămâne o supraașchiere; o amplasare ulterioară nu o poate șterge.

## Doar semifabricat brut

Un semifabricat creat dintr-un model poate fi o piesă turnată sau un semifabricat debitat care, la intrarea în amplasare, se află deja sub piesă. Bifați **The source model is raw stock only (not judged as the part)** pe pagina Stock când modelul sursă este acel semifabricat, iar piesa finită are propriul model. Verificarea supraașchierilor a post-procesorului nu mai evaluează atunci modelul sursă drept piesă. O operație care prelucrează modelul sursă îl evaluează din nou. Când un marcaj nu mai corespunde modelului său, CamCraft anunță acest lucru și numește elementul în cauză.

Cu marcajul activat, un semifabricat care la înălțimile de intrare se află deja sub piesă blochează în continuare post-procesorul, ca supraașchiere. Pentru a accepta acel semifabricat în sesiunea curentă, confirmați deficitele moștenite: post-procesorul compară atunci semifabricatul pe care îl primește cu semifabricatul pe care îl lasă programul, pe aceeași grilă de simulare, și raportează într-o notă numărul celulelor care rămân la înălțimile de intrare, cea mai mare adâncime și locul ei. Un deficit nou sau mai adânc blochează în continuare post-procesorul. Confirmarea este disponibilă prin MCP: `set_raw_stock_only` cu `report_inherited_deficits`. Ea este valabilă numai pe durata sesiunii; deschiderea proiectului o șterge și păstrează marcajul.

Confirmarea are un domeniu restrâns. Ea raportează deficitele neschimbate numai pentru o singură amplasare în poziție verticală pe motorul de semifabricat pe coloane. Nu le elimină în următoarele cazuri:

- parcurgerea semifabricatului acoperă mai mult de o amplasare;
- o operație planificată folosește o freză pentru degajare;
- programul are un pistolet: pistoletul îndepărtează material pe care semifabricatul pe coloane nu îl vede niciodată;
- un palpator cu atingere rulează în altă amplasare.

Un program pentru sârmă nu citește niciodată nota. Simularea semifabricatului refuză în toate cazurile o tăietură cu sârmă și numește legile sârmei, deoarece legile sârmei sunt cele care o verifică.

Un program format numai din palpatoare cu atingere sau numai din pistolete nu așchiază nimic, astfel că operațiile sale nu evaluează niciun semifabricat. Parcurgerea semifabricatului evaluează acel program, iar post-procesorul îl refuză, numindu-l în mesaj, când parcurgerea nu îi poate transfera semifabricatul între amplasări.

În afara acestui domeniu, verificarea completă a supraașchierilor rămâne în vigoare.

## Configurare ghidată: amplasare nouă

Pe pagina **Setups** (**Setup > Setups**), faceți clic pe **Guided setup…** pentru a deschide fereastra **Configurare ghidată: amplasare nouă**. Aceasta parcurge patru pași (sau doi când **Set stock and WCS now** este dezactivat), apoi creează și activează noua amplasare într-un singur pas de anulare:

1. **Machine**: alegeți **Machine** și **Post processor** pentru această amplasare, fără a modifica mașina documentului sau vreo altă amplasare. Lista **Post processor** conține post-procesoarele care deservesc mașina aleasă și începe cu post-procesorul propriu al fișierului mașinii (când acesta este un post-procesor integrat care deservește mașina și diferă de post-procesorul documentului). Debifați **Set stock and WCS now** (activat implicit) pentru a sări peste paginile Stock și Work origin: amplasarea folosește atunci valorile implicite, iar un bloc sau o origine introduse anterior nu se aplică.
2. **Stock**: bifați **Replace stock with a block** (prima amplasare) sau **Define a block** (o amplasare ulterioară) pentru a plasa un bloc aliniat cu axele prin **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** și **Bottom Z**.
3. **Work origin**: bifați **Place the origin at XYZ** pentru a seta **Origin X**, **Origin Y** și **Origin Z**, păstrând orientarea existentă (folosiți editorul obișnuit pentru selecții în fereastra de vizualizare sau pentru modificări de orientare).
4. **Review**: verifică rezumatul amplasării înainte de **Finish**. Când creați prima amplasare și există operații neatribuite, bifați **I understand these changes affect unassigned operations** pentru a continua.

Fereastra ghidului păstrează o înălțime fixă a corpului și a zonei de stare, astfel încât **Back**, **Next**, **Finish** și **Cancel** rămân pe un singur rând. Orice motiv pentru care nu puteți continua apare ca o indicație simplă, nu ca o eroare, iar **Next** și **Finish** sunt butoanele principale. Ghidul instrumentului MCP lasă post-procesorul nesetat.

<a id="machines"></a>

## Mașini

Butonul spațiului de lucru din grupul Setup montează o mașină integrată pentru frezare, strunjire, frezare-strunjire, tăiere cu plasmă, electroeroziune cu sârmă, electroeroziune cu electrod masiv sau tăiere cu laser, iar panglica afișează numai operațiile pe care le poate executa mașina respectivă. Frezarea-strunjirea înseamnă un strung cu scule antrenate, nu strunjire pe o mașină de frezat: consultați [Frezare-strunjire](@/guide/check-and-post/machines.md#mill-turn). CamCraft include și fișiere de mașină pentru mai multe mașini de frezat Tormach. Fereastra **Machines**, care se deschide din nodul Machine al unei amplasări din Browser, selectează și editează mașina. Pagina sa **Library** răsfoiește, validează și editează fișiere de mașină `.mch`. Consultați [Tipuri de mașini](@/guide/check-and-post/machines.md) pentru ce permite fiecare tip.

Fereastra **Machines** are două pagini: **This setup** și **Library**. Se deschide la **This setup**. Pagina Library are o casetă de căutare și butoanele de sursă **All**, **Shipped**, **My machines**, **In project** și **Favourites**. Tabelul de sub ele are câte un grup pentru fiecare tip de mașină: mașină de frezat, strung, frezare-strunjire, plasmă, jet de apă, laser, electroeroziune cu sârmă și electroeroziune cu electrod masiv. **My machines** listează fișierele de mașină pe care le-ați adăugat. Un fișier de mașină pe care îl adăugați (nou, copiere, import) primește o stea, pe care o puteți elimina. **Favourites** listează mașinile marcate cu stea; pagina se deschide la această listă când o mașină are o stea, altfel la **All**. Mașina folosită de amplasare rămâne în listă la fiecare dintre butoane. O căutare sau un buton de sursă deschide fiecare grup care conține un rezultat. Fișa de detalii afișează proprietățile mașinii selectate. **New...** din subsol listează tipurile și începe un nou fișier de mașină de tipul respectiv. Subsolul rămâne vizibil în timp ce derulați tabelul sau fișa.

Un singur clic selectează o mașină pentru examinare și nu modifică amplasarea. Lista **Use for** din partea de sus a paginii numește amplasarea activă, iar butonul din subsol afișează **Use for <setup>** cu acel nume. Faceți clic pe buton sau dublu clic pe un rând valid și nemontat din tabel pentru a atribui mașina selectată amplasării active într-un singur pas de anulare (Ctrl+Z sau Cmd+Z restabilește mașina anterioară). Fereastra poate afișa o amplasare care nu este cea activă. În acest caz, pagina Library afișează `<setup> is not the active setup`, iar butonul și dublul clic scriu în continuare mașina amplasării active. Dacă mașina selectată este deja montată, butonul este dezactivat, iar `Cannot assign:` indică acest lucru. O mașină care nu trece validarea afișează `Cannot assign - fails validation`; refuzurile sale apar ca rânduri în Issues.

Lista de mașini, lista de portscule din fereastra bibliotecii de scule, listele de materiale ale rândurilor de așchiere și listele de scule și portscule sursă din ghidul de scule au un câmp de text în partea de sus a listei deschise. Textul tastat filtrează intrările (fără a ține cont de majuscule și minuscule, după orice parte a numelui); tastele săgeți deplasează selecția, Enter alege, iar Escape închide lista și păstrează valoarea veche.

Un fișier de mașină declară date precum cursa axelor, intervalul de turație a arborelui principal și suportul pentru tarodare rigidă. Înainte de post-procesare, CamCraft verifică programul față de datele declarate de mașina montată. Un fișier de mașină nu este o garanție că o mașină reală poate fi exploatată în siguranță: verificați valorile din el în manualul mașinii dumneavoastră.

## Amplasări pe mașini diferite

Amplasările pot fi pe mașini sau post-procesoare diferite. Fiecare astfel de grup generează pe propria mașină, iar Post scrie câte un fișier NC pentru fiecare mașină și post-procesor, fiecare verificat față de propria mașină.

<a id="setup-sheets"></a>

## Fișe de amplasare

Pagina Setups listează sculele fiecărei amplasări în ordinea schimbării, împreună cu lungimile de așchiere și de deplasare rapidă și cu timpul estimat. **Export setup sheets…** scrie câte o pagină de text pentru fiecare amplasare. Post-procesarea nu le scrie.

Fiecare operație generată își afișează și propriul timp estimat: pe rândul ei din Browser ("est 2:06"), pe banda de stare a paginii sale Properties și pe linia ei de sub sculă în lista Tool list, cu timpul de așchiere și cel de deplasare rapidă separate (timpul de așchiere include temporizările ciclurilor). O operație învechită, eșuată, blocată sau negenerată niciodată nu afișează niciun timp ("stale" sau "-"), niciodată 0. Fiecare rând de sculă din lista Tool list este suma operațiilor sale plus 20 s pentru fiecare încărcare a sculei, afișate ca linie separată "tool change" (schimbare de sculă). Cât timp o operație este învechită, traseul ei vechi se numără în continuare în rândul sculei, astfel că liniile operațiilor nu însumează valoarea rândului până când nu o generați din nou. Prin MCP, `get_job` oferă pentru fiecare operație actuală `est_s`, `est_cut_s` și `est_rapid_s` în secunde.

Sub rândul unei operații cu **Entry positions (pre-drilled)** activată, fișa îi spune operatorului să execute mai întâi găurile de intrare. Cu un traseu de sculă actual care coboară în găuri executate cu burghiul, fișa enumeră fiecare intrare: poziția ei, cel mai mic Z al pătrunderii în acel loc, diametrul burghiului și numele și scula operației Drill. Dacă traseul nu coboară în nicio gaură executată cu burghiul (de exemplu, burghiul este prea îngust), fișa arată acest lucru și că intrarea operației rămâne valabilă. Dacă traseul de sculă nu este actual, fișa arată că pozițiile de intrare nu sunt cunoscute: generați operația. Pozițiile sunt locurile în care o coborâre dreaptă în avans a operației se întâlnește, în limita a 0.001 mm, cu una a unei operații Drill anterioare din aceeași amplasare. Pentru o operație fără acest comutator nu se tipărește nimic.

Pentru unitatea și originea pe care le folosește fiecare număr, consultați [Unități și coordonate](@/guide/reference/units-and-coordinates.md).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
