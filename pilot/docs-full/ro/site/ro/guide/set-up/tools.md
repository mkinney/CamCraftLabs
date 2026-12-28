+++
title = "Scule și biblioteci de scule"
description = "Creați scule, stabiliți portsculele și numerele sculelor și faceți schimb de biblioteci de scule CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

<a id="create-and-edit-a-tool"></a>

## Crearea și editarea unei scule

Deschideți {{ <icon name="tools" /> }} **Tools** în stânga panglicii. Alegeți **New...**, apoi **New tool…**, dați sculei un nume unic și selectați tipul ei. Introduceți valorile pentru partea așchietoare, canalul elicoidal, coadă, portsculă, turație și avans. Alegeți **Add tool** pentru a o salva.

**Tools** deschide fereastra separată **Tool library**, nu un panou andocat. O puteți ține deschisă lângă fereastra de vizualizare în timp ce Properties afișează alt subiect. Vechea filă andocată Tool library nu mai există. **View > Tool library…** deschide, de asemenea, fereastra. În **Cutting tools**, alegeți **Document** pentru sculele lucrării sau **Catalog** pentru sculele integrate. Filtrele după tipul și numele sculei se aplică ambelor surse. **My library** afișează propriile elemente componente de sculă (consultați [Elemente componente și ansambluri suprapuse de sculă](#tool-components-and-stacks)).

Fereastra are un antet și un subsol pe fiecare pagină. Antetul conține calea de întoarcere, numele paginii și filele **Cutting tools** și **Holders** (scule așchietoare și portscule). Subsolul afișează un indiciu și butoanele paginii: **Close** într-o listă sau **Duplicate**, **More**, **Revert** și **Apply** pe o sculă deschisă. O sculă nouă are acolo **Cancel** și **Add tool**.

**Duplicate** este dezactivat cât timp editorul conține o ciornă pe care nu ați aplicat-o: câmpurile sculei, o alegere de portsculă sau un contur de portsculă Custom, un corp importat sau reașezat ori un ansamblu suprapus de elemente componente care diferă de cel stocat. Textul afișat la trecerea cursorului numește fiecare ciornă cu modificări neaplicate. **Apply** le aplică pe toate. Un clic pe butonul dezactivat nu face nimic și păstrează ciorna. După ce aplicați ciorna, Duplicate funcționează din nou. **Export…** și **Save to My tools** din **More** așteaptă din același motiv: ele scriu scula stocată, nu valorile pe care le-ați introdus.

Lista de scule are un rând de antet cu o singură casetă de căutare, **Search tools**. Căutarea citește numele, tipul, diametrul, portscula, numărul sculei, codul de produs și furnizorul. Antetul afișează "N of M tools" (N din M scule). Bara laterală din stânga afișează fiecare categorie de scule. Lista are o coloană **Recipes** și o coloană **in document**.

Faceți clic pe un cap de coloană pentru a sorta lista: primul clic sortează de la A la Z, următorul de la Z la A, iar al treilea revine la ordinea inițială a listei. Capetele de coloană de la **T** la **Recipes** sortează; coloanele cu desenul și cu marcaje nu sortează. Sortarea schimbă doar vederea: nu modifică nicio sculă și nu adaugă nimic în Undo.

În lista Document, coloana **Holder** arată ce portsculă are o sculă:

| Portsculă | Scula are | Lungime de referință |
|---|---|---|
| Un nume, de exemplu "BT40 ER32 x 115" | o portsculă din bibliotecă | lungimea de referință plus lungimea în consolă |
| **Drawn** | un profil de portsculă desenat | **Unknown** |
| **Body** și un nume de fișier | un corp importat | **Unknown** sau o liniuță pentru un corp de sculă de strung |
| **Assembly** | un ansamblu suprapus de elemente componente | o liniuță: deschideți scula pentru a-i vedea ansamblul suprapus |
| **No holder** | nicio portsculă | o liniuță |

Un profil desenat și un corp importat nu indică nicio lungime de referință, iar CamCraft nu o ghicește din contur. Indicați celula Holder cu cursorul pentru a vedea ce folosesc verificările de coliziune. Pentru o sculă de frezare cu **No holder**, acestea folosesc cilindrul portsculei din cotele sculei, iar textul îi indică dimensiunea.

Pentru a modifica o sculă din document în această fereastră, selectați-o în lista Document și alegeți **Edit...**. Scula ocupă întreaga fereastră, cu desenul tehnic lângă câmpuri; **‹ List** revine la listă. Câmpurile sunt grupate în secțiunile **Tool**, **Geometry**, **Holder**, **Cutting data** și **Details** (grupa de material și datele de catalog). Modificați câmpurile și alegeți **Apply**: valorile numerice, portscula și numele formează un singur pas de anulare. Dacă una dintre ele este refuzată, nu se stochează nimic, iar fiecare valoare introdusă rămâne. Când părăsiți scula prin **‹ List**, printr-o altă pagină sau prin **Close**, modificările sunt și ele aplicate. **Revert** le abandonează. Fereastra își păstrează propria ciornă; ce tastați acolo nu suprascrie o ciornă separată din Properties. Selectarea unei scule în fereastră nu schimbă ținta panoului Properties.

O sculă deschisă afișează numele, numărul sculei, numărul de canale elicoidale, unghiul elicei, materialul sculei și tăierea pe centru. Afișează, de asemenea, lungimea în consolă și lungimea de referință care rezultă din ea. O verificare a domeniului de strângere vă avertizează când coada este în afara domeniului de strângere al portsculei. Lungimea în consolă urmează lungimea sculei din afara portsculei (canale elicoidale și coadă împreună) până când introduceți propria măsură. Nu poate fi niciodată mai mare decât acea lungime: pagina semnalează când o sculă mai scurtă o reduce. Vederea implicită este un desen tehnic lateral al sculei, la scară.

Când adăugați o sculă pe o mașină cu locașuri rezervate, fereastra afișează același număr următor al sculei pe care îl dă **Add tool**. O mașină ale cărei locașuri pentru palpator sunt toate ocupate primește un refuz care spune ce trebuie făcut. Dacă turația sculei este în afara domeniului de turații al arborelui principal al mașinii montate, fereastra și instrumentul MCP `add_tool` avertizează imediat. Verificarea mașinii numește remedierea: editați turația sculei sau aplicați regimul de așchiere.

Puteți selecta în continuare o sculă din document în browser pentru a-i edita setările în Properties. **Edit tool shape** deschide fereastra de formă existentă; dacă Properties afișează altă sculă, trece mai întâi la această sculă pentru editarea formei. Editările și importurile intră în istoricul de anulare. O modificare a geometriei poate face învechite operațiile care folosesc scula. Generați din nou acele operații înainte de post-procesare.

Sursa **Catalog** din fereastra Tool library oferă scule integrate. Alegeți **Add** lângă o intrare disponibilă pentru a o copia în document. Copia poate fi apoi editată. Secțiunea **Details** a editorului stochează grupa de material, codul de produs, furnizorul, acoperirea și notele; unghiul elicei se află în secțiunea **Geometry**. Ele însoțesc scula într-un proiect și într-o bibliotecă. Importul potrivește sculele după nume, nu după codul de produs.

Un tarod își memorează sensul (dreapta sau stânga). Editorul tarodului are o casetă de bifare **Left-hand tap**. Indiciul rândului spune că un post-procesor care nu declară `leftHandTapping` refuză acest tarod la post-procesare. Sculele mai vechi sunt pe dreapta. Post-procesorul Haas scrie o tarodare rigidă pe stânga ca G74 sub M04. Celelalte post-procesoare integrate nu scriu niciun ciclu de tarodare pe stânga, așa că, la fiecare dintre acestea, CamCraft refuză un tarod pe stânga la post-procesare, înainte de a scrie vreun fișier NC. Mesajul numește operația: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Ieșirea pentru dreapta rămâne neschimbată. Sensul însoțește scula în proiecte, în bibliotecile de scule și la anulare.

O sculă așchietoare își memorează, de asemenea, sensul. Fiecare tip de sculă care rotește un arbore principal are un rând **Left-hand cutter (M4)**. O sculă așchietoare pe stânga generează `M4` la post-procesare. Un post-procesor care nu poate inversa arborele principal refuză o sculă așchietoare pe stânga, atât la creare, cât și la post-procesare, și îi indică numele. O schimbare a sensului face învechite operațiile care folosesc scula. Un proiect cu o sculă așchietoare pe stânga necesită versiunea 83 sau mai nouă a fișierului de proiect.

Alegeți **Edit tool shape** pentru a deschide `Tool shape: <name>`. Biblioteca de portscule apare prima, urmată de filele **Body** și **Profile**. Importurile de corpuri și profilurile desenate se editează acolo; Properties păstrează setările sculei. **Close** închide fereastra de formă și păstrează scula.

Previzualizarea laterală desenează benzile portsculei folosite de verificarea de coliziune. Pentru o portsculă implicită a mașinii pe care nu ați modificat-o, ea include limita minimă conservatoare dată de cilindrul parametric, pe care o folosesc verificările. Vederea 3D a corpului apare cât timp un buton Pick este armat pentru alegerea unui vârf sau a unei axe.

Previzualizarea 3D din fereastra Tool library desenează canale elicoidale pe fiecare sculă care are o parte așchietoare: frezele-deget, cele cu cap sferic și cele toroidale, freza cu con (pentru teșitură), freza pentru canal de pană, freza pentru canal în T, freza coadă de rândunică și freza lollipop, freza profilată, frezele de filetat, burghiul elicoidal și tarodul. Numărul de canale elicoidale și unghiul elicei sunt preluate de la sculă. Sculele de strung, palpatorul, electrodul și sculele cu fascicul și cu sârmă păstrează un model de revoluție simplu. Canalele elicoidale sunt doar o reprezentare grafică: verificările de coliziune, de supraașchiere și de validare, simularea și traiectoriile sculei păstrează întreaga anvelopă de revoluție a sculei. O temă colorează portscula, coada și canalele elicoidale prin cheile `tool_model_holder`, `tool_model_shank` și `tool_model_flute`.

Un **Waterjet nozzle** este un tip de sculă pentru mașinile de tăiere cu jet de apă (consultați [Tipuri de mașini](@/guide/check-and-post/machines.md)).

**Frezele pentru canale în T, pentru canale de pană și coadă de rândunică** așchiază o degajare, cu o operație [Degajare în canal](@/guide/operations/operations-2d.md#slot-undercut). Diametrul este cel al capului, lungimea canalului elicoidal este înălțimea capului, iar diametrul și lungimea cozii sunt cele ale gâtului. O freză coadă de rândunică are și un **Flank angle**, unghiul dintre suprafața sa frontală inferioară și flancul său, și o **Corner radius**, raza colțului de la vârf. Capul are lățimea maximă la ecuatorul acelui colț, la o rază la colț deasupra vârfului; o rază la colț de 0 înseamnă un colț ascuțit. Geometria degajării, verificările de supraașchiere și simularea semifabricatului citesc raza la colț, iar editorul de scule o afișează.

O **Lollipop cutter** are un cap sferic pe un gât mai îngust. Diametrul este cel al sferei. Lungimea canalului elicoidal indică locul în care gâtul se desprinde de sferă, nu înălțimea sferei: sfera continuă până la un diametru deasupra vârfului. O sferă de 10 mm cu un gât de 4 mm acceptă o lungime a canalului elicoidal de la 5 mm până la aproximativ 9.583 mm; o lungime a canalului elicoidal de 10 mm este refuzată. Diametrul și lungimea cozii sunt cele ale gâtului, iar scula declarată trebuie să conțină întreaga sferă. Verificările de supraașchiere și simularea semifabricatului evaluează întreaga sferă.

**Centre cutting** indică dacă scula poate face o pătrundere în material. Setați această opțiune conform specificației sculei reale. Sculele de strunjire au și setări de orientare sau de colț atins la reglare. Acestea descriu punctul atins pe mașină la reglare; consultați [Strunjire](@/guide/operations/operations-turning.md).

### Sculele de strung din catalog

Cele cinci scule de strung din catalogul integrat (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` și `TD-1732-60`) declară carbura ca material al sculei, astfel încât sugestiile de date de așchiere sunt disponibile pentru ele. `TN-1600-0R8` pornește la 2500 rpm, valoare aflată în limita arborelui principal al mașinii Tormach 15L Slant-PRO, astfel încât o primă operație de strunjire plană pe acea mașină trece de post-procesor.

## Date de așchiere pentru lemn și materiale plastice

În fila **Feeds** a unei operații, deschideți **Cutting data** și selectați **Workpiece material**. Opțiunile includ **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** și **HDPE**. Lista conține și metalul **Copper (C11000)**, cu propriile rânduri de date de așchiere. Indicați și **Tool material** și **Flutes** ale sculei. Sugestia afișează viteza de așchiere, avansul pe dinte, turația arborelui principal și avansul. **Apply suggestion** scrie turația arborelui principal și avansul ca o singură modificare care poate fi anulată; mai întâi aplicați sau anulați orice alte modificări din pagina operației.

De exemplu, pentru un buzunar în placaj cu o freză-deget din carbură, selectați Plywood, Carbide și numărul real de canale elicoidale ale sculei. Înainte de aplicare, citiți turația și avansul sugerate, precum și eventualele note privind limitele mașinii. Tabelele de materiale pentru router folosesc diametrul sculei pentru a alege avansul pe dinte. O limită a arborelui principal modifică turația sugerată și recalculează avansul la acea turație pentru a păstra avansul pe dinte; afișajul indică atunci când face acest lucru. Acestea sunt sugestii de pornire: verificați-le în raport cu specificațiile sculei și ale mașinii.

Dacă lipsește materialul, materialul sculei sau numărul de canale elicoidale, apare **No suggestion**, împreună cu motivul. Furnizați datele indicate; CamCraft nu le ghicește. Grupul **Cutting data** din editorul de scule are și **Add material row** pentru stocarea propriilor valori de turație și avans pentru fiecare material. **Apply** salvează acele rânduri. Un material repetat sau o turație ori un avans care nu este pozitiv este refuzat cu un mesaj care numește scula. Rândurile și materialul ales se păstrează odată cu proiectul.

## Rețete

În fereastra Tool library, secțiunea **Cutting data** a unei scule deschise conține câte o rețetă pentru fiecare material de prelucrat. O rețetă reprezintă turația arborelui principal și avansul sculei pentru acel material. Secțiunea explică acest lucru în partea de sus. Rândul materialului semifabricatului are o stea. Fiecare rând afișează și viteza de așchiere și avansul pe dinte care rezultă din turația și avansul său.

- **Add material…** adaugă un rând pentru un material pentru care scula nu are niciun rând.
- **Suggest feeds and speeds** completează un rând cu valori preluate din tabelele cu date de așchiere.
- **Copy recipes from tool…** copiază rândurile unei alte scule.

Alegeți **Apply** pentru a păstra rândurile. Verificați fiecare valoare sugerată în raport cu specificațiile sculei și ale mașinii.

<a id="holders-and-profiles"></a>

## Portscule și profiluri

O sculă de frezare fără un corp personalizat folosește cilindrul portsculei definit prin diametrul și lungimea acestuia. Fila **Profile** din editor oferă **Draw holder** și **Draw cutter**. Un profil personalizat de portsculă este un tabel cu poziții axiale, raze și, opțional, raze de arc. Alegeți **Apply profile** pentru a-l stoca. **Draw cutter** editează conturul sculei, al gâtului și al cozii; alegeți **Apply cutter** pentru a stoca acel contur.

**Holder library**, aflată sub profilul portsculei, oferă portscule integrate BT30, BT40, CAT40, Tormach TTS și cu coadă cilindrică. Selectați **Library holder**, setați lungimea de calibru și lungimea în consolă și alegeți **Apply holder**. Lungimea de calibru se măsoară de la linia de calibru a arborelui principal până la partea frontală a portsculei. Lungimea în consolă se măsoară de la vârful sculei până la partea frontală a portsculei. Selectorul verifică dacă coada sculei se potrivește cu sistemul de prindere selectat. Scula stochează portscula aplicată după numele din bibliotecă, iar panoul Properties afișează diametrul și lungimea portsculei din acea intrare. Tabelul profilului afișează conturul acesteia. Dacă editați un punct și alegeți **Apply profile**, portscula devine un profil personalizat.

Portscula din bibliotecă este o referință: numele intrării, lungimea de calibru și lungimea în consolă se păstrează odată cu scula. Prin urmare, o intrare corectată din bibliotecă se aplică și sculelor care o numesc. O intrare necunoscută sau un ajustaj nevalid este refuzat cu un mesaj care îl numește; CamCraft nu înlocuiește portscula cu alta. Aplicarea unui contur nemodificat păstrează referința. Editarea unui punct o transformă într-o portsculă personalizată.

**Modificare incompatibilă a fișierelor:** referințele la portscule necesită formatul de proiect versiunea 70 sau mai nouă și `.camtools` versiunea 4 sau mai nouă. Versiunile mai vechi ale programului, care acceptă numai proiecte până la versiunea 69 sau biblioteca de scule versiunea 3, refuză aceste fișiere mai noi. O copie desenată mai veche se încarcă drept profil personalizat cu același contur. Un cilindru de portsculă mai vechi își păstrează propriile dimensiuni; niciunul nu este convertit în mod tacit într-o referință la bibliotecă.

Biblioteca de portscule are acum mai multe conuri și portscule:

- Portscule HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 și ISO30 pentru router, fiecare cu mandrine cu bucșă elastică ER și portscule Weldon cu fixare laterală. Fiecare con HSK este și o prindere în arborele principal pe care un fișier de mașină o poate numi.
- Portscule BT50 și CAT50 cu părți frontale ER și Weldon.
- Portscule SK50 (de la ER16 la ER50, Weldon) și mandrine cu bucșă elastică ER50 pe conurile BT40, CAT40, SK40, BT50, CAT50 și SK50.
- Mandrine cu fretare DIN 69882-8 pe fiecare con, cu excepția TTS, HSK-A125 și HSK-E25. Selectorul le grupează într-o singură intrare "<taper> Shrink", de exemplu "HSK-A100 Shrink".
- Mandrine hidraulice expandabile pe HSK-A63, pentru alezaje de la 6 până la 32 mm. Selectorul afișează un rând, "HSK-A63 Hydraulic". Corpul este desenat ca un singur cilindru drept, mai lat decât mandrina reală, astfel încât eventuala eroare a verificării este de partea siguranței.
- Bucșe elastice ER integrate de la ER11 până la ER40. O mandrină ER integrată, o bucșă elastică și o sculă monobloc integrată formează un ansamblu de scule.

Fila **Holders** din fereastra Tool library deschide pagina **Holders**. Caseta sa de căutare, **Search taper, clamp, size or name**, caută după con, sistem de prindere, dimensiune și nume. Portsculele din bibliotecă sunt grupate într-o secțiune pliabilă pentru fiecare con; portsculele proprii se află într-o listă separată. Faceți clic pe o portsculă sau apăsați Enter ori Space pe rândul focalizat pentru a vedea datele ei și sculele care o folosesc. O portsculă integrată nu poate fi editată. Alegeți **Copy as user holder** pentru a crea o portsculă pe care o puteți edita. O portsculă de utilizator se deschide într-un formular: con, sistem de prindere, domeniu de prindere, lungime de calibru și diametre. Un desen tehnic prezintă partea frontală a arborelui principal și domeniul cozilor. **Apply** actualizează fiecare sculă care folosește portscula într-un singur pas de anulare. CamCraft refuză o modificare care strică ajustajul unei scule și numește scula.

În formular, **Body diameter** este cea mai lată porțiune de oțel a corpului de sub flanșă. Această valoare se editează numai la o portsculă cu fretare: corpul unei portscule ER sau Weldon este la fel de lat ca partea sa frontală, așa că acolo editați **Nose diameter**. **Largest diameter** poate fi doar citit și afișează valoarea din desenul tehnic: flanșa sau corpul, oricare este mai lat. O portsculă cu fretare al cărei corp este acoperit de flanșă nu poate fi citită înapoi cu un corp mai mic decât oțelul său: formularul și instrumentul MCP `edit_user_holder` o refuză cu un mesaj care o numește sau portscula se deschide în editorul de elemente componente.

**Export…** scrie portsculele de utilizator ale documentului într-un fișier de portscule (`.camcomponents`). **Import…** citește un astfel de fișier și adaugă portsculele din el ca portscule de utilizator ale documentului, într-un singur pas de anulare. Instrumentele MCP `export_holders` și `import_holders` fac același lucru.

Formularul unei portscule de utilizator permite și editarea conturului punct cu punct. **Edit outline…** deschide grila **Outline points**: un rând pentru fiecare punct, cu **Height** și **Radius** în mm și un coș pentru eliminarea punctului. **Add point** adaugă un rând, iar **Cancel outline** renunță la editare. Fiecare celulă acceptă o lungime de la 0 la 1000 mm; o valoare care nu este o lungime sau care este în afara acestui interval este respinsă cu un mesaj care indică numele celulei (de exemplu "Point 3 radius must be from 0 to 1000 mm") și nu modifică nimic. Cele două puncte de pe axă și orice punct a cărui eliminare ar lăsa mai puțin de trei puncte nu au coș. **Apply outline** preia și o valoare pe care încă o tastați; acțiunea este un singur pas de anulare și actualizează fiecare sculă care folosește portscula. **Import model (STEP)…** preia conturul dintr-un fișier `.step` sau `.stp`. Pentru o portsculă care strânge o coadă (cu bucșă elastică ER, cu alezaj Weldon sau cu alezaj pentru fretare), conturul trebuie să acopere portscula de la suprafața frontală din capătul ei până la linia de calibru, iar pe această porțiune raza lui trebuie să fie mai mare decât raza celei mai mari cozi pe care o strânge portscula. Un contur sau un corp STEP care se află în interiorul alezajului de prindere este respins cu un mesaj care îl numește și indică înălțimea și raza, iar nimic nu se aplică. Ambele butoane sunt dezactivate cât timp câmpurile au modificări neaplicate.

Verificați cotele pe ansamblul real. O intrare din bibliotecă nu măsoară portscula montată pe mașina dumneavoastră.

<a id="imported-and-modular-tool-bodies"></a>

## Corpuri de scule importate și modulare

Adăugați scula înainte de a importa un corp. În **Body**, alegeți **Import body…** și selectați un model STEP, STL sau OBJ de portsculă sau de ansamblu. Pentru o sculă montată în arborele principal, setați **Tool axis (model direction, tip to spindle)** și **Tip offset (model origin above the tip)**. **Pick tip** și **Pick axis** le pot stabili din previzualizare. Alegeți **Apply body** pentru a salva poziționarea. Rotirea pe orbită, zoomul și selectările din previzualizare modifică doar previzualizarea până la aplicare.

O portsculă de strunjire folosește direcția radială și direcția arborelui principal, precum și un punct de vârf în sistemul de coordonate de strunjire. O bară de alezat își poate alege sistemul de coordonate al corpului. Verificați previzualizarea și eventualele setări ale zonei plăcuței înainte de a aplica corpul.

Un corp importat poate conține mai multe elemente modulare. Secțiunea **Assembly** listează fiecare element și sistemele lui de coordonate cu nume. Alegeți **Attach piece…** pentru a adăuga un adaptor sau o unitate de prindere STEP, STL sau OBJ. Câmpurile **Target CSYS** și **Piece CSYS** lăsate goale cer o asamblare automată între o pereche unică ISO 13399 `MCS` și `CSW`. Pentru a rezolva o asamblare ambiguă, alegeți **Target piece** și introduceți numele celor două sisteme de coordonate. Lista de elemente folosește indici care încep de la zero. **Remove** elimină un element, iar modificarea poate fi anulată; ultimul element nu poate fi eliminat.

Fișierele STL și OBJ nu conțin sisteme de coordonate STEP cu nume. Dacă asamblarea automată nu are sisteme de coordonate potrivite, folosiți modele STEP adecvate cu sisteme denumite sau opțiunile de poziționare explicită disponibile prin [MCP](@/guide/automate/mcp.md). CamCraft respinge asamblările lipsă sau ambigue în loc să ghicească. Corpul combinat se salvează împreună cu proiectul și cu biblioteca de scule.

**Clear body** elimină un corp aplicat. O sculă de frezare revine atunci la cilindrul portsculei sale. O sculă de strunjire fără corp nu are o portsculă evaluată. Citiți avertismentele operației și [refuzurile](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Elemente componente ale sculei și stive

O sculă poate fi construită din elemente componente: de exemplu o portsculă, o bucșă elastică și un corp de sculă așchietoare sau o portsculă de strung și o plăcuță. Lista elementelor componente care alcătuiesc o sculă este stiva ei de elemente componente. Documentul conține un tabel cu elemente componente partajate. O editare a unui element component actualizează într-un singur pas de anulare fiecare sculă care îl folosește, iar operațiile acelor scule devin Stale. CamCraft refuză ștergerea unui element component folosit de o sculă, precum și o stivă ale cărei elemente componente nu se potrivesc, și indică în mesaj numele elementului în cauză.

CamCraft citește codurile de plăcuță ISO 1832 și codurile de portsculă ISO 5608. Verifică dacă o plăcuță se potrivește în locașul unei portscule și dacă o coadă se potrivește într-un cuplaj. Fiecare nepotrivire are un motiv indicat explicit.

În fereastra Tool library:

- Fila **Tool** afișează **Component stack** pentru sculă. **Apply stack** o aplică într-un singur pas de anulare. **Detach to standalone tool** păstrează scula fără legăturile ei cu elementele componente.
- Stiva afișează lungimea de calibru, diametrul de așchiere și raza la colț ale întregii stive. **Swap** pune o piesă care se potrivește în locul unei piese, într-un singur pas de anulare.
- Sursa **My library** afișează biblioteca dumneavoastră de elemente componente și tabelul de elemente componente al documentului. **Show compatible parts** afișează numai elementele componente care se potrivesc cu elementul component selectat.
- Editorul de element component editează numele, codul plăcuței și lungimea de calibru a portsculei. Butonul său **Apply** actualizează într-un singur pas de anulare fiecare sculă construită cu elementul component respectiv.

Frezele frontale și frezele-deget cu mai multe locașuri pentru plăcuțe amovibile își preiau întreaga înregistrare de sculă din elementele componente ale documentului: canale elicoidale, lungimea canalelor elicoidale, așchiere în centru, materialul sculei și rândurile cu date de așchiere. O singură editare a plăcuței partajate actualizează fiecare sculă de acest fel.

O bară de alezat într-un manșon VDI cu alezaj rotund sau Weldon construiește și ea o sculă de strunjire. Stiva se așază pe postul axial, orientarea se deduce din sensul (dreapta sau stânga) al locașului și al plăcuței, iar bara se sprijină pe opritorul din alezaj declarat de manșon sau se află la consola ei declarată. Consola este valoarea **Stick-out** din rândul barei: distanța de la suprafața frontală din capătul alezajului până la punctul de așchiere. Funcționează și într-un alezaj străpuns fără opritor; în acest caz, un opritor declarat limitează doar adâncimea până la care poate intra bara. O consolă declarată are prioritate față de opritorul din alezaj, iar un adaptor montat într-un alezaj poate declara și el una. Valorile stivei afișează consola și raportul dintre aceasta și diametrul barei. Benzile de distanță liberă se determină pe corpurile întregii stive, manșon și bară împreună, cu bara la consola ei declarată. O consolă egală cu 0 sau mai mică, una care nu lasă nicio porțiune de coadă în alezaj ori una care împinge coada dincolo de opritorul din alezaj este respinsă cu un mesaj care o numește. Un alezaj care nu este orientat de-a lungul axei manșonului, un bloc VDI și o stivă în care un element component are un corp de strung, iar altul nu are, sunt respinse cu un mesaj care le numește; consultați [Citirea unui refuz](@/guide/reference/refusals.md).

CamCraft avertizează de asemenea, fără a bloca nimic, când o bară sau un adaptor într-un alezaj rotund sau Weldon iese în consolă mai mult de 4 x diametrul cozii sale (D) sau când mai puțin de 3 x D din coada sa este prins în alezaj. Acestea sunt limitele recomandate pe care CamCraft le indică pentru o bară de alezat din oțel. Stiva afișează avertismentul (de exemplu "overhang 4.6 x D exceeds 4 x D"), iar răspunsul MCP `get_tool_assembly` oferă o listă `warnings` pentru locașul respectiv. O coadă fără diametru cunoscut nu primește niciun avertisment. Verificați limitele indicate de producătorul real al barei pentru bara dumneavoastră.

O sculă de strunjire poate fi construită dintr-o portsculă de strung sau o bară de alezat și o plăcuță. **Component stack** oferă portsculele de strung și plăcuțele care se potrivesc cu ele. Afișează raza la vârful cuțitului, orientarea și cercul înscris. Stiva furnizează vârful definit prin centrul razei la vârful cuțitului, orientarea (de la 1 la 8), raza la vârful cuțitului și un singur corp pentru verificarea distanței libere, pentru întreaga stivă. O editare a plăcuței actualizează fiecare sculă care o folosește.

Proiectul își salvează tabelul de elemente componente și stiva de elemente componente a fiecărei scule (versiunea 84 a fișierului de proiect). Elementele dumneavoastră componente se află în biblioteca de elemente componente a utilizatorului, `components.camcomponents`, alături de portsculele integrate și de sculele de pornire. **Save to My library** adaugă un element component în ea. O modificare din bibliotecă ajunge într-un proiect numai când alegeți **Sync from library**, ceea ce reprezintă un singur pas de anulare. Deschiderea unui proiect nu aplică niciodată singură o modificare din bibliotecă.

Biblioteca de elemente componente păstrează, ca intrări opționale, și caracteristicile de freză ale unui element component și datele de lucru ale unei plăcuțe. **Sync from library** copiază în document valorile declarate de intrarea din bibliotecă, prin aceeași editare a elementului component și într-un singur pas de anulare împreună cu sculele care depind de el. O intrare mai veche din bibliotecă, din care lipsește un câmp, păstrează valoarea din document. Biblioteca respinge în continuare un corp de strung și o înregistrare de caroiaj.

**My library** afișează "My library is empty" și indică calea unde prima salvare va crea fișierul, până când acel fișier există. **Change location…** de pe acel rând deschide un selector de foldere și mută **My library** într-un folder ales de dumneavoastră; **Default location** revine la locația inițială. Alegerea se păstrează după repornire. CamCraft verifică mai întâi noul folder: o cale relativă, un folder lipsă sau un fișier de bibliotecă din acel folder care nu poate fi citit este respins cu "My library location not changed: ...", iar vechea locație rămâne. Un folder nou fără fișier de bibliotecă primește o copie a intrărilor dumneavoastră; vechiul fișier nu este modificat.

**Body from file…** din editorul de elemente componente definește corpul unui element component dintr-un fișier STEP, STL sau OBJ, ca un singur pas de anulare în care fiecare sculă construită din elementul component este derivată din nou. Alegeți criteriul după care este verificat corpul: Spindle (arbore principal) sau Lathe (strung). Un fișier STEP aduce propriile repere ISO 13399; pentru un fișier STL sau OBJ, grupul **Mesh body** preia pentru fiecare reper un nume, o origine, o axă Z și o axă X (**Add frame**, **Remove frame**). Grupul afișează numele fișierului stocat și reperele ca text doar în citire. Un refuz apare pe linia de eroare a editorului, cu prefixul "mesh body not set:" (corpul din caroiaj nu a fost definit). O editare manuală a corpului elimină înregistrarea fișierului. În versiunea pentru browser, butonul este dezactivat, la fel ca **Attach piece…**.

Agenții folosesc aceleași comenzi prin `list_tool_components` și celelalte instrumente [MCP](@/guide/automate/mcp.md).

## Rețete pentru pistoletul cu plasmă

Un pistolet cu plasmă poate avea rețete cu date de tăiere pentru un material și o grosime exactă a plăcii. O rețetă stochează avansul de tăiere, lățimea tăieturii și, opțional, date de perforare și de înălțime. Proiectele, bibliotecile de scule și definițiile de scule MCP păstrează aceste rânduri. Pagina sculei le păstrează, dar nu le afișează ca rânduri de material simple și nu oferă încă un editor de rețete.

Rețeta stocată nu modifică încă operația sau programul post-procesat. Consultați [Rețete stocate pentru pistolet](@/guide/operations/operations-plasma.md#stored-torch-recipes) pentru câmpuri, validare și limitele actuale.

## Import și export

**Export library…** scrie toate sculele documentului într-un fișier `.camtools`, într-un tabel de scule Tormach PathPilot `.csv` sau într-o bibliotecă Hurco WinMax `.TCM` (în funcție de filtrul de salvare sau de extensie). Dacă numele de fișier ales nu are extensie, CamCraft adaugă `.camtools`. Formatul nativ este JSON cu `format: "camcraft-tools"`, un câmp `version`, `units: "mm"` și un tablou `tools` de înregistrări `{name, definition}`. La scriere se alege versiunea cerută de datele stocate ale sculelor; o bibliotecă cu referințe la portscule necesită cel puțin versiunea 4. O bibliotecă ce conține o sculă așchietoare pe stânga necesită versiunea 7. Versiunea 8 include elementele componente ale sculelor și ansamblurile de scule. Importul adaugă elementele componente ale sculelor în același pas de anulare și reutilizează un element component cu același conținut. Importul refuză un element component diferit cu același id. Lungimile din `.camtools` rămân în milimetri chiar și atunci când afișarea folosește inci. Numerele sculelor din comanda CNC aparțin documentului și nu sunt stocate în definițiile `.camtools`.

**Import library…** acceptă fișiere `.camtools` sau `.json` în acest format nativ, tabele de scule `.csv` Tormach PathPilot pentru mașini de frezat și biblioteci de scule Hurco WinMax `.TCM`. Acceptă și un tablou JSON simplu de înregistrări `{name, definition}`, cum ar fi sculele listate de comanda MCP `get_job`. Extensia `.json` singură nu face compatibilă biblioteca unui furnizor. Formatele de bibliotecă Fusion și HSMWorks nu sunt acceptate.

Alegeți modul de import înainte de a deschide fișierul:

| Mod | Efect |
| --- | --- |
| **Add (rename duplicates)** | Păstrează sculele existente. Omite o sculă identică. Redenumește în `Name (2)` o sculă diferită cu un nume deja folosit, apoi cu următorul sufix liber. |
| **Update same-named** | Actualizează pe loc sculele cu nume care corespund. Păstrează numerele lor din comanda CNC și referințele din operații. Adaugă numele noi. |
| **Replace library** | Actualizează numele care corespund și adaugă numele noi. Elimină sculele din document care lipsesc din fișier, cu excepția celor folosite de o operație. |

**Import tool holders** (în **Settings > Tools and import**; meniul **Import…** conține o legătură către această opțiune) stabilește dacă sculele sunt însoțite de corpurile importate. Este bifată implicit și reținută ca preferință a utilizatorului. În modul Add, debifarea ei adaugă doar înregistrările sculelor, fără corpuri. În modul Update sau Replace, debifarea ei păstrează portscula existentă din document; și un fișier fără corp păstrează această portsculă. Portscula păstrată trebuie să se potrivească cu scula nouă. Modificarea unui corp prin import poate face ca operațiile să nu mai fie actuale.

Aceeași secțiune a aplicației desktop are un rând **cadmpeg program**: calea completă a convertorului cadmpeg pentru fișierele CAD native. Lăsați-l gol pentru a căuta în PATH. Calea trebuie să fie absolută; o cale refuzată este numită pe linia de stare și nu modifică nimic. Deocamdată niciun format nativ nu este convertit prin intermediul lui.

Întregul fișier și importul planificat sunt verificate înaintea oricărei modificări. Un import este un singur pas de anulare. Rezultatul indică ce scule au fost adăugate, redenumite, omise, actualizate, înlocuite sau eliminate și ce portscule au fost aduse. Consultați [CLI](@/guide/automate/cli.md) și [MCP](@/guide/automate/mcp.md) pentru schimbul de date fără interfață grafică.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tabele de scule ale mașinii (Tormach PathPilot și Hurco WinMax)

CamCraft importă și exportă tabele de scule ale comenzii CNC, astfel încât numărul sculei și diametrul din lucrarea dumneavoastră să corespundă cu mașina sau simulatorul, fără a reintroduce fiecare rând.

### Tormach PathPilot (.csv)

**Aduceți sculele din PathPilot în CamCraft:**

1. Pe comanda CNC PathPilot (sau în PathPilot Hub), deschideți fila **Offsets** și alegeți **Export**.
2. Introduceți un nume de fișier și salvați fișierul `.csv`. Pe o mașină, copiați fișierul pe o unitate USB din fila **File**.
3. În CamCraft, potriviți unitățile documentului (**mm** sau **Inches**) cu unitățile mașinii PathPilot (sau transmiteți `"units"` în apelurile MCP/din scripturi).
4. Deschideți **Tool library**, alegeți un mod de import (folosiți **Replace library** dacă înlocuiți un set de scule existent care are aceleași numere `T`) și alegeți **Import library…** pentru a selecta fișierul `.csv`.

Din fiecare rând completat, CamCraft citește numărul sculei (1–1000), diametrul, descrierea și simbolurile opționale (`R:` raza la colț, `loc:` lungimea canalului elicoidal, `<n>FL` numărul de canale elicoidale, materialul și numărul Tormach `[part]`). Păstrează câmpul PathPilot `Description` ca nume al sculei și omite locașurile de scule goale. Valorile PathPilot `Z offset` sunt valori de umplere ale mașinii și nu sunt tratate ca lungime în consolă a sculei; valorile `Max RPM` negative (cum ar fi `-2.0` la o sondă) sunt marcaje, nu turații. Completați în CamCraft câmpurile lipsă, cum ar fi canalele elicoidale, lungimea canalului elicoidal, turațiile/avansurile și geometria portsculei, înainte de a genera traseele sculei.

**Trimiteți sculele din CamCraft către PathPilot Hub sau către mașină:**

1. Atribuiți fiecărei scule numărul din comanda CNC pe care doriți să îl post-procesați (`1`–`1000`). La post-procesare, CamCraft scrie aceste numere ale sculei din comanda CNC ca `T<n>` (și compensările de lungime `H<n>`).
2. În **Tool library**, alegeți **Export library…** și salvați cu extensia `.csv` (folosind unitățile documentului care corespund mașinii PathPilot sau profilului din Hub). CamCraft scrie rândul de antet obligatoriu `Mill Tool Table` și coloanele `Tool number,Description,Z offset,Diameter,...`, cu valorile de compensare puse la zero.
3. În PathPilot sau PathPilot Hub, deschideți fila **Offsets**, alegeți **Import** și selectați fișierul `.csv` exportat, astfel încât simulatorul sau mașina să aibă același număr al sculei și același diametru pentru fiecare sculă ca în programul `.nc` post-procesat. Înainte de așchiere, măsurați prin atingere sau introduceți pe comanda CNC compensările Z ale sculelor.

### Hurco WinMax (.TCM)

**Import library…** citește și bibliotecile de scule XML Hurco WinMax `.TCM`, păstrând numărul sculei, numele, diametrele, numărul de canale elicoidale, lungimile canalului elicoidal/sculei, unghiurile, razele la vârf, pasul filetului, numele producătorilor și `AbsoluteGaugeLength` (ca lungime de referință a portsculei). Codurile Hurco `ToolType` sunt asociate strict cu tipurile de scule CamCraft; orice tip de sculă WinMax pentru care CamCraft nu are un tip corespunzător (cum ar fi frezele pentru canale de pană tip T, frezele coadă de rândunică, frezele de racordare a colțurilor sau sculele de lamare pe spate) este refuzat, cu indicarea numelui în mesaj, în loc să fie ghicit.

**Export library…** cu extensia `.TCM` scrie un XML UTF-8 cu BOM și sfârșituri de linie CRLF, care conține numai câmpurile de geometrie a sculei gestionate de CamCraft. Datele de stare ale comenzii CNC (`UsedTime`, `Flags`, `GeometryFlags` și indicii de compensare ai sondei) sunt omise, astfel încât importul în WinMax să nu reseteze durata de viață a sculelor sau datele sondei. Acceptarea fișierelor `.TCM` parțiale exportate pe o comandă CNC WinMax 9.01 trebuie încă verificată pe mașină.

Ce valoare indică fișierul pentru `AbsoluteGaugeLength` depinde de portscula sculei:

| Portsculă | `AbsoluteGaugeLength` |
| --- | --- |
| Fără corp de portsculă | Lungimea portsculei sculei, așa cum este introdusă la sculă |
| Portsculă din bibliotecă (aleasă sau cea implicită a mașinii) | Lungimea de referință din bibliotecă |
| Corp de portsculă de strung (o bară de alezat) | Lungimea portsculei sculei, așa cum este introdusă la sculă |
| Profil de portsculă desenat, corp de portsculă importat, ansamblu de elemente componente | Niciun fișier: exportul refuză scula |

O portsculă desenată sau importată ori un ansamblu suprapus de elemente componente nu declară o lungime de referință, iar ce face un sistem de control WinMax cu o sculă căreia îi lipsește acest element nu este cunoscut. Exportul refuză o astfel de sculă, cu un mesaj care o numește, și nu scrie niciun fișier. Exportați-o în `.camtools`, care păstrează portscula întreagă.

Exportul refuză și o sculă al cărei diametru de portsculă nu poate fi reprezentat în fișier: la import, o sculă cu lungime de referință primește o portsculă al cărei diametru este dublul diametrului cozii, dar portscula are un diametru de cel puțin 20 mm. O portsculă mai lată, cum ar fi o portsculă din bibliotecă, este refuzată, cu indicarea numelui în mesaj; folosiți `.camtools` pentru a o păstra.

## Numerotarea sculelor

**Tool number** stabilește numărul din comanda CNC al mașinii. Valoarea zero înseamnă poziția sculei în lista de scule a documentului, începând de la unu. Un număr explicit trebuie să fie între 1 și 99999. O mașină poate indica o limită mai mică a comenzii CNC (`tooling.max_tool_number`, consultați [Mașini](@/guide/check-and-post/machines.md)); fiecare post-procesor refuză un număr al sculei mai mare decât aceasta. Numărul sculei furnizează cuvântul `T` post-procesat și numărul compensării de lungime, atunci când post-procesorul folosește un astfel de număr. Sculele importate dintr-un tabel PathPilot `.csv` sau Hurco `.TCM` păstrează numerele din comanda CNC din fișierul lor (`T<n>`), iar importul este un singur pas care poate fi anulat.

Două scule diferite nu pot folosi același număr explicit. O verificare ulterioară a post-procesorului detectează și un conflict între un număr explicit și un număr automat dat de poziția în listă. Verificarea se aplică sculelor folosite pe fiecare mașină, inclusiv sculelor folosite de amplasări diferite pe acea mașină. Înainte de post-procesare, atribuiți numere distincte care corespund tabelului de scule al mașinii reale.

## Refuzuri frecvente

| Mesaj sau situație | Acțiune |
| --- | --- |
| `the document has no tools to export` | Adăugați o sculă înainte de export. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versiune neacceptată sau unități neacceptate | Folosiți un fișier `.camtools`, PathPilot `.csv` sau Hurco `.TCM` valid. Păstrați intact rândul 1 din PathPilot. |
| O sculă apare de două ori, nu are nume sau are dimensiuni nevalide | Corectați înregistrarea numită în mesaj. Dimensiunile trebuie să fie finite și valide pentru tipul de sculă. |
| Tipul de sculă Hurco nu are un fel de sculă corespunzător în CamCraft | Eliminați sau convertiți tipul de sculă Hurco neacceptat numit în mesaj (de exemplu, freză pentru canale de pană, freză coadă de rândunică sau lamator pe spate). |
| `tool number T<n> is already '<other>'s` | Mai întâi folosiți modul **Replace library** sau renumerotați scula din document care intră în conflict. |
| `nothing to import` | Fiecare sculă importată corespunde deja documentului. Nu este necesară nicio modificare. |
| `replace would remove tool` | Păstrați acea sculă în bibliotecă sau atribuiți o altă sculă operației numite în mesaj. |
| Un corp păstrat sau importat nu se potrivește | Corectați cotele sculei și ale corpului sau poziționarea lor. Importul nu aplică nimic. |
| O relație de asamblare lipsește sau este ambiguă | Furnizați reperele necesare și selectați sistemele de coordonate numite ale țintei și ale piesei. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Folosiți post-procesorul Haas, care scrie un tarod pentru filet stânga ca G74. Cu oricare alt post-procesor, folosiți un tarod pentru filet dreapta sau executați filetul în alt mod. |
| `would both post as T` | Dați numere de controler distincte celor două scule numite în mesaj. |

Aceste verificări nu înlocuiesc măsurarea, un tabel de scule corect al mașinii sau [testarea programului pe mașină](@/guide/fundamentals/proving-out.md).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
