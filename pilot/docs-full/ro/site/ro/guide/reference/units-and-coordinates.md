+++
title = "Unități și coordonate"
description = "În ce unitate este fiecare număr și din ce sistem de referință se măsoară fiecare coordonată."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Cele mai multe greșeli legate de unități și coordonate apar când se presupune că două numere au aceeași unitate sau același zero, deși nu este așa. Această pagină arată, pentru fiecare tip de număr din CamCraft, în ce unitate este măsurat și de unde.

## Unitatea documentului și unitatea programului

În interiorul CamCraft, orice lungime este în milimetri, întotdeauna. **Unitatea documentului** (milimetri sau inci, aleasă cu setarea **Units** din pagina Setup > Stock) este doar o lentilă: schimbă modul în care lungimile și avansurile sunt afișate și introduse, precum și modul în care mesajele le citează. O valoare introdusă în inci este convertită în milimetri la introducere, iar geometria și parametrii stocați nu se modifică atunci când comutați lentila înapoi.

**Unitatea programului** este cea în care scrie post-procesorul și este unitatea documentului: fiecărui post-procesor i se comunică această alegere, niciodată cea din fișierul mașinii.

- Majoritatea post-procesoarelor scriu programe în milimetri sau în inci. Setați documentul la inci și generați programul în inci.
- Post-procesoarele Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM și Sodick LN2W scriu numai în milimetri și refuză un document în inci, iar mesajul de refuz îl numește.
- Opțiunea pentru unitățile de la final din pagina **Post** ("Program's unit", "Inch (G20)", "mm (G21)") stabilește doar ce cuvânt de unitate scrie înaintea sfârșitului de program un post-procesor care o acceptă, astfel încât comanda CNC să nu rămână în cealaltă unitate. Valoarea implicită lasă în vigoare unitatea programului.

Verificați cuvântul de unitate și câteva coordonate din primul program înainte de a-l rula.

<a id="imported-models"></a>

## Modele importate

- **STEP** își declară unitatea de lungime în fișier. CamCraft o citește înainte de a construi orice geometrie: milimetrii, metrii și celelalte prefixe SI, precum și unitățile bazate pe conversie, cum este incul, sunt scalate în milimetri la import. Rezumatul importului din linia de stare numește unitatea, de exemplu `length unit: in (stated by the file)`. Un fișier ale cărui contexte nu concordă sau a cărui unitate CamCraft nu o poate converti este refuzat, iar mesajul de refuz îl numește; unitatea nu este ghicită.
- **Un fișier STEP care nu declară nicio unitate de lungime** nu este citit niciodată într-o unitate ghicită. Aplicația desktop cere unitatea în care a fost desenat modelul: **Millimeters (mm)** sau **Inches (in)**. Apoi importă fișierul în acea unitate, iar rezumatul afișează `stated at import`. **Cancel** nu importă nimic. Întrebarea apare din nou la următorul import al acelui fișier. Un script sau un client MCP declară unitatea cu `units` (`"mm"` sau `"in"`); fără aceasta, importul este refuzat. O portsculă sau un dispozitiv de prindere dintr-un astfel de fișier este refuzat: reexportați fișierul cu unitatea lui.
- **STL** și **OBJ** nu conțin nicio unitate. Cititoarele nu aplică nicio scară, așa că numerele lor sunt preluate ca atare, adică în milimetri. Prin urmare, un model exportat în inci ajunge de 25.4 ori prea mic.
- **Profilurile DXF și SVG** sunt desene tehnice 2D așezate pe fața superioară a semifabricatului unei amplasări (`import_dxf` și `import_svg` prin MCP, `cam.importDxf` și `cam.importSvg` în scripturi). Un fișier DXF își declară unitatea în `$INSUNITS`. Un fișier SVG își declară dimensiunea în `width` și `height` ale elementului `<svg>`: mm, cm, in, pt, pc sau px (96 px la un inci), cu `viewBox` pentru unitățile desenului. Un desen tehnic care nu declară niciuna dintre acestea este refuzat, iar mesajul de refuz îl numește, până când indicați unitatea unei unități de desen (mm sau in); aceasta nu este ghicită niciodată. Axa Y în SVG este îndreptată în jos, așa că CamCraft o inversează: desenul arată la fel ca în Inkscape sau Illustrator. Arcele de cerc rămân arce; curbele Bezier și celelalte elipse devin linii scurte, cu o abatere de cel mult 0.005 mm. Importul aplică transformările grupurilor și folosește etichetele sau ID-urile grupurilor de nivel superior ca straturi de schiță. Sufixul de unitate al unei dimensiuni precum `10MM` este citit fără a ține cont de majuscule și minuscule. Pentru un SVG fără dimensiune fizică, transmiteți `units: "mm"` sau `units: "in"` în opțiunile de import. Pentru un SVG cu dimensiune, omiteți `units`. Importul omite textele, imaginile, traseele de decupare (clip paths), măștile și marcajele și le numără în răspuns. Convertiți textul în trasee în editor înainte de export. Umplerea și conturul nu sunt citite: o formă cu linie de contur este importată ca linia ei centrală, nu ca marginea exterioară a liniei. Pentru a tăia după marginea liniei, convertiți linia de contur într-un traseu în editor. O foaie de stil poate conține numai reguli pentru vopsire și text. Un fișier cu o regulă care ascunde, mută sau redimensionează o formă, cu un element de animație sau cu o referință la o entitate DOCTYPE este refuzat, iar mesajul de refuz îl numește: importul nu produce niciodată o tăietură după o formă pe care editorul o afișează la o altă dimensiune sau nu o afișează.
- **Verificați dimensiunea după fiecare import.** Pagina Stock indică dimensiunea și extinderea modelelor. Comparați o cotă pe care o cunoașteți, de exemplu o placă de 2 in care ar trebui să indice 50.8 mm (sau 2.0000 in cu documentul în inci). Un rezultat care diferă de 25.4 ori înseamnă că unitatea fișierului nu a fost cea presupusă.
- **Bugetul de fațete STEP** este numărul maxim de triunghiuri pe care un import STEP le poate produce la teselare (câmp în pagina modelului; argumentul `facetBudget` al `cam.import` în scripturi). Este o limită de calitate, nu o unitate, dar un buget setat prea mic dă un model grosier. O valoare în afara intervalului permis este refuzată, iar mesajul de refuz o numește; bugetul este înregistrat împreună cu modelul numai când diferă de valoarea implicită.

## Scule, biblioteci de scule, mașini și portscule

- Un fișier de **bibliotecă de scule** (`format: camcraft-tools`) are un câmp opțional `units` la nivelul superior. Cititoarele acceptă numai `mm` (sau lipsa câmpului `units`) și refuză orice altceva ("lengths are mm"). Fiecare număr din fișier este în milimetri, indiferent de unitatea documentului.
- Un **fișier de mașină** (`.mch`) își declară propria unitate de lungime în `kinematics.default.units.length`: `mm` sau `inch` / `inches`. Când declară inch, la încărcare cititorul înmulțește cu 25.4 fiecare distanță și fiecare distanță pe minut, astfel încât cursele, retragerea de siguranță și numerele similare sunt declarate în unitatea fișierului și folosite în milimetri. Foaia de proprietăți a mașinii afișează numerele așa cum le declară fișierul. `units.angle` este în grade. O unitate de lungime diferită de mm sau inch duce la refuzarea fișierului.
- **Portsculele și dispozitivele de prindere** sunt caroiaje, deci urmează regula modelelor: numerele din caroiaj sunt milimetri, cu excepția cazului în care un fișier STEP declară altceva. Un fișier STEP care nu declară nicio unitate este refuzat în acest caz. Lungimile date comenzilor pentru scule și comenzilor MCP sunt în milimetri, nu în unitatea documentului.

## Sisteme de referință și coordonate

1. **Sistemul de referință al modelului.** Coordonatele geometriei importate (în milimetri, după aplicarea unității STEP).
2. **Sistemul de referință al amplasării.** Fiecare amplasare poate ține piesa diferit: alinierea piesei este transformarea rigidă din sistemul de referință al modelului în cel al amplasării, în funcție de care față a piesei stă pe masa mașinii sau care muchie este orientată de-a lungul axei X. Semifabricatul, WCS și dispozitivele de prindere ale amplasării sunt plasate în acest sistem de referință.
3. **WCS (sistemul de coordonate de lucru).** Fiecare amplasare are exact unul: o origine și axe. Selecțiile care îl stabilesc (rolurile origine, X, Y, Z din elementele ferestrei de vizualizare sau grila de ancorare) pun toate în coadă aceeași comandă care poate fi anulată. Înălțimile "from the work offset" (din work offset) citesc același WCS.
4. **Cuvântul de work offset.** `G54` până la `G59` este doar eticheta pe care post-procesorul o scrie pentru WCS-ul amplasării. Schimbarea ei nu mută nimic; nu selectează nicio origine memorată. O amplasare fără etichetă scrie `G54`. Un program într-un singur fișier în care două amplasări scriu prin post-procesor același cuvânt cu poziții diferite este refuzat, deoarece comanda CNC păstrează un singur registru pentru fiecare cuvânt.
5. **Sistemul de referință al mașinii.** Coordonatele proprii ale comenzii CNC. Programul este exprimat în WCS: post-procesorul scade originea WCS din coordonatele globale, iar comanda CNC adună înapoi, în timpul rulării, valoarea `G54` memorată. Zeroul mașinii este cel pe care îl setați în comanda CNC prin atingere cu scula.

Post-procesorul transmite translația și un work offset rotit în jurul axei Z, pe post-procesoarele și operațiile care acceptă acest lucru (inclus direct în XY sau prin rotația proprie a comenzii CNC). Un work offset înclinat este refuzat, iar mesajul îl numește. O rotație în jurul axei Z este refuzată și acolo unde nu este verificată, de exemplu la palpare, EDM, strunjire, lucrul cu axă rotativă, prelucrare pe mai multe axe și lucrul înclinat 3+2; acolo folosiți alinierea piesei din amplasare.

**De ce contează zeroul pe Z.** Fiecare valoare Z scrisă de post-procesor este relativă la originea WCS. Dacă originea este pe fața de sus a semifabricatului, o adâncime de 5 mm este scrisă de post-procesor ca `Z-5`; dacă este pe masa mașinii, aceeași așchiere este scrisă ca un Z pozitiv. Setați zeroul în comanda CNC prin atingere în locul în care ați pus originea WCS, altfel programul este deplasat cu diferența respectivă.

## Semifabricat

Semifabricatul este un paralelipiped, un cilindru sau un corp solid creat din model, plasat în sistemul de referință al amplasării, la fel ca WCS. Originea WCS este zeroul față de care este scris programul, iar semifabricatul este doar materialul; una nu îl definește pe celălalt. La un paralelipiped sau un cilindru aliniat cu axele amplasării, rotirea piesei păstrează adaosul de prelucrare al semifabricatului pe fiecare latură, astfel încât partea de sus rămâne sus. O a doua amplasare poate prelua în schimb materialul lăsat de amplasarea anterioară.

## Axe rotative și strunguri

- Unghiurile sunt în grade peste tot: în fișierele de mașină, în cursele axelor rotative și în cuvintele din program.
- Vectorul `axis` al unei axe rotative îi dă direcția, iar semnul vectorului îi dă sensul: `[1, 0, 0]` înseamnă că un A pozitiv rotește scula în jurul axei +X după regula mâinii drepte, în raport cu piesa. O mașină care se rotește în sens invers declară `[-1, 0, 0]`, iar post-procesorul Tormach îi inversează semnul cuvintelor A.
- Post-procesoarele pentru strung (Fanuc Lathe, Tormach lathe) folosesc X ca **diametru**: cuvântul X este de două ori raza față de axa arborelui principal, în planul G18 (ZX).

## Greșeli frecvente

- O schemă sau un script care îi indică unui agent unitatea greșită pentru offsetul unei portscule ar fi plasat portscula cu o eroare de un factor de 25.4: numerele pentru scule și MCP sunt în milimetri, indiferent ce afișează documentul.
- Un STL sau OBJ în inch importat fără verificarea dimensiunii (de 25.4 ori prea mic).
- Măsurarea zeroului pe Z din locul greșit sau etichetarea unei amplasări cu `G55` când `G55` din comanda CNC nu a fost niciodată setat prin atingere.
- Citirea numerelor dintr-un fișier de mașină ca milimetri când fișierul declară `inch`.
- Citirea unui cuvânt X de strung ca rază.
- Citirea unui număr dintr-un refuz în unitatea greșită: verificați unitatea pe care o indică mesajul.

Vedeți și [Amplasări](@/guide/set-up/setups.md) și [Post-procesare](@/guide/check-and-post/posting.md).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
