+++
title = "De la model la mașină"
description = "Cum ajunge o piesă de la un model 3D la o mașină în mișcare: CAD, CAM, post-procesor, comandă CNC și mașină și unde intervin fișierul de mașină (.mch) și post-procesorul (.cps)."
weight = 0
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină răspunde la întrebările pe care utilizatorii noi le pun primele. Ce este un post-procesor? Prin ce diferă de fișierul de mașină? Ce post-procesor se potrivește comenzii mele CNC? Ce fișier aduc din programul meu CAD? Unde se încadrează imprimarea 3D? Fiecare secțiune are o legătură către pagina cu detalii.

<a id="the-five-steps"></a>

## Cele cinci etape

O piesă trece prin cinci etape. Fiecare etapă predă un lucru următoarei.

| Etapă | Ce face | Exemple | Predă mai departe |
|---|---|---|---|
| 1. **CAD** | Desenează forma. Nu știe nimic despre scule sau mașini. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Definește semifabricatul, prinderea piesei, sculele și operațiile. Generează traseul sculei, apoi îl verifică pentru supraașchieri și coliziuni. | CamCraft | Date CL (în interiorul proiectului), salvate ca `.cc` |
| 3. **Post** | Transformă traseul neutru al sculei în dialectul de cod G al unei anumite comenzi CNC: cuvinte, format numeric, antet, schimbarea sculei, lichid de răcire. | Post-procesoarele `.cps` pe care le livrează CamCraft | Cod G (`.nc` și alte extensii) |
| 4. **Comandă CNC** | Citește codul G linie cu linie și acționează motoarele. Fiecare marcă vorbește propriul dialect și refuză ceea ce nu cunoaște. | PathPilot, Mach3 și Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Programul în execuție, cu offseturile operatorului |
| 5. **Machine** | Axe, arbore principal sau sârmă, schimbător de scule, masă rotativă. Dimensiunea și limitele mașinii hotărăsc ce este posibil. | Tormach, Sienci AltMill, Haas | Așchii (sau scântei) |

CamCraft acoperă etapele 2 și 3. Un program CAD acoperă etapa 1. Etapele 4 și 5 țin de atelier: comanda CNC vine odată cu mașina.

Post-procesorul este un traducător și nimic mai mult. Dacă traseul sculei este greșit, post-procesorul scrie fidel un cod greșit. De aceea CamCraft verifică programul înainte de post-procesare. Consultați [Post-procesare](@/guide/check-and-post/posting.md) și [Particularitățile post-procesorului și ale mașinii](@/guide/fundamentals/post-and-machine.md).

## Conversațional: scurtătura de la mașină

**Programarea conversațională** sare peste etapele de la 1 la 3. La comanda CNC, operatorul completează un formular pentru o lucrare simplă (frezarea plană a unui bloc, un buzunar dreptunghiular, găurirea cu burghiul a unui cerc de găuri pentru șuruburi, așchierea unui filet), iar comanda CNC scrie singură codul G. Nu există model CAD, nici CAM și nici post-procesor.

- **Potrivită pentru:** piese unicat rapide și forme simple. Este rapidă la mașină și nu este nevoie de un calculator.
- **Folosiți în schimb CAD și CAM pentru:** forme 3D reale, multe operații, piese repetitive și orice doriți să simulați și să verificați în privința supraașchierilor înainte de așchiere.

Exemple de comenzi CNC conversaționale sunt PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS și partea conversațională a unei comenzi CNC Sodick pentru EDM cu sârmă. Multe ateliere folosesc ambele: programarea conversațională pentru lucrări rapide, CAM pentru rest. CamCraft nu înlocuiește o comandă CNC conversațională.

## Tipuri de mașini CNC

Cele cinci etape sunt aceleași pentru orice tip de mașină. Ceea ce se schimbă este modul în care mașina îndepărtează materialul și, prin urmare, de ce operații, fișier de mașină și post-procesor aveți nevoie. [Tipuri de mașini](@/guide/check-and-post/machines.md) enumeră ce permite fiecare tip.

| Tip | Îndepărtează materialul prin | Exemple de mașini | În CamCraft |
|---|---|---|---|
| Mașină de frezat (3 axe) | o freză în rotație, piesa fixă | Tormach 770MX și 1100MX, Haas VF-2, Makera Carvera, mașini de frezat LinuxCNC | Da |
| Mașină de frezat cu a 4-a sau a 5-a axă | o freză plus o masă rotativă sau un cap basculant | Tormach cu un microARC 4 | Da: 3+1, 4 axe și 5 axe (consultați [Prelucrare pe mai multe axe](@/guide/multi-axis/_index.md)) |
| Router | un arbore principal rapid deasupra unei mese mari și plane a mașinii | Sienci AltMill, Tormach 24R | Da |
| Strung | o sculă fixă, piesa în rotație | Tormach 8L, 15L, 15LX | Da: strunjire (consultați [Strunjire](@/guide/operations/operations-turning.md)) |
| Plasmă | un arc electric care străpunge tabla | Tormach 1300PL | Da (consultați [Plasmă](@/guide/operations/operations-plasma.md)) |
| Jet de apă | un jet de apă și abraziv la înaltă presiune | Fișiere de mașină pentru jet de apă pe care le scrieți dumneavoastră | Operația de profil Waterjet Profile și post-procesorul `waterjet-iso.cps`. Nu se livrează niciun fișier de mașină pentru jet de apă. Consultați [Jet de apă](@/guide/operations/operations-waterjet.md). |
| EDM cu sârmă | scântei de la o sârmă subțire, piesa în apă | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Da: operația de contur Wire Contour. Post-procesoarele pentru EDM cu sârmă sunt enumerate la [Post-procesare](@/guide/check-and-post/posting.md#post-processors). Consultați [EDM](@/guide/operations/operations-edm.md). |
| EDM cu electrod masiv | scântei de la un electrod profilat | Orice mașină EDM cu electrod masiv care folosește cuvinte în stil ISO | Un șablon generic `sinker-edm.mch` și post-procesorul `sinker-iso.cps`. Completați dumneavoastră codurile sale EDM. |

## Imprimarea 3D urmează un alt traseu

Pentru a **imprima** o piesă în loc de a o obține prin așchiere, lanțul este **CAD, apoi STL (sau 3MF), apoi un slicer, apoi imprimanta**. Slicerul împarte modelul în straturi și scrie codul G al imprimantei. Aceasta este **în afara domeniului CamCraft**. CamCraft creează trasee de sculă pentru așchiere, nu straturi pentru imprimare.

- **Slicere open-source:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Slicere comerciale:** Simplify3D. Pentru imprimantele cu rășină: Lychee Slicer și Chitubox.

Majoritatea producătorilor de imprimante vă îndrumă către unul dintre acestea. Folosiți-l pe cel care are un profil pentru imprimanta dumneavoastră.

<a id="design-files-native-and-neutral"></a>

## Fișiere de proiectare: native și neutre

Fiecare program CAD își salvează propriul fișier **nativ**. Acesta conține întregul istoric al modelării (schițe, extrudări și racordări pe care le puteți edita în continuare). Un fișier **neutru**, cum ar fi STEP, conține doar forma finală, astfel încât orice program îl poate citi.

| Fișier | Provine din | Tip | Se deschide în CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Nativ | Da, direct |
| `.step`, `.stp` | Orice program CAD (export) | Neutru, doar forma | Da, direct |
| `.f3d` | Fusion | Nativ | Nu. CamCraft îl refuză cu un mesaj care îl numește. Exportați STEP sau convertiți-l cu Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Nativ | Nu. Exportați STEP sau convertiți-l cu Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Nativ | Nu. Exportați STEP sau convertiți-l cu Dutchman. |
| `.stl`, `.obj` | Imprimare 3D, scanări | Doar triunghiuri | Da, dar nu există curbe sau fețe adevărate. Consultați [Prima rulare](@/guide/getting-started/first-run.md). |
| `.dxf` | Desene tehnice 2D | Profiluri 2D | Da, ca profil pe semifabricat. Consultați [Plasarea unui profil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logouri, firme și panouri | Grafică vectorială 2D | Da, ca profil pe semifabricat, prin comenzile `import_svg` din MCP și din scripturi. Fereastra desktop nu are încă un element de meniu SVG. |

Există două căi pornind de la programul CAD al altcuiva:

- **Exportați STEP.** Păstrează doar forma și funcționează peste tot.
- **Convertiți cu Dutchman.** Păstrează istoricul editabil în SolidCraft.

**Dutchman** este un convertor separat din fișiere CAD native în proiecte SolidCraft. Citește fișiere native din mai multe programe CAD și scrie un proiect SolidCraft (`.sc`). Păstrează operațiile editabile acolo unde au corespondent și păstrează forma finală acolo unde nu au. Apoi SolidCraft editează proiectul, iar CamCraft îl prelucrează. Dutchman este într-un stadiu incipient de dezvoltare: verificați în rezultatul lui ce s-a transferat. Nu face parte din CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Cine acoperă care pași

| Suită | CAD | CAM | Post-procesor | Comandă CNC | Mașină | Notă |
|---|---|---|---|---|---|---|
| SolidCraft și CamCraft | Da | Da | Da | | | Două aplicații. CamCraft deschide direct `.sc` și STEP și vine cu propriile post-procesoare. |
| Fusion | Da | Da | Da | | | O singură aplicație pentru proiectare, CAM și post-procesoare. |
| SolidWorks și un add-in CAM | Da | Da | Da | | | CAD de la SolidWorks. CAM și post-procesoare de la add-in. |
| Tormach și PathPilot | | | | Da | Da | Producătorul mașinii livrează sistemul de control. PathPilot este bazat pe LinuxCNC. |
| Mach3 sau Mach4 | | | | Da | | Un program de comandă numerică pentru PC, destinat multor mașini de hobby și modernizate. Are nevoie de o placă de control al mișcării. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Fișierul de mașină și post-procesorul: la ce răspunde fiecare

Ambele fișiere descriu partea de mașină, dar pentru cititori diferiți. **Fișierul de mașină** este pentru CamCraft. **Post-procesorul** este pentru sistemul de control.

**Fișierul de mașină (`.mch`): "Ce poate face fizic această mașină?"**

- Cursele și limitele axelor (X, Y, Z, axele rotative A și B, U și V ale sârmei).
- Cinematica: unde se află o axă rotativă și în ce sens se rotește.
- Intervalul de turație și puterea arborelui principal, precum și limitele de avans.
- Capacitatea schimbătorului de scule.
- Pentru electroeroziunea cu sârmă: codurile sale EDM și datele sârmei.
- Ce post-procesor oferă CamCraft pentru ea, atunci când fișierul indică unul.

CamCraft îl folosește pentru planificare și verificare. Refuză un traseu la care mașina nu are capacitatea de a ajunge. **Show work envelope** desenează cursa mașinii ca un contur în vedere. Un exemplu este `assets/machines/tormach-770mx-microarc4.mch`. Consultați [Tipuri de mașini](@/guide/check-and-post/machines.md).

**Post-procesorul (`.cps`): "Cum vrea acest sistem de control să fie scris programul?"**

- Cuvintele G, M și T și pe care dintre ele le acceptă sistemul de control.
- Formatul numerelor (punct zecimal, cifre, inch sau mm).
- Antetul programului, schimbarea sculei, lichidul de răcire și sfârșitul programului.
- Arce (I/J sau R), cicluri fixe și work offset-uri.
- Detalii de dialect, cum ar fi Heidenhain Klartext față de DIN/ISO.

Un exemplu este `assets/posts/tormach.cps`. Consultați [Post-procesare](@/guide/check-and-post/posting.md#post-processors).

Un singur post-procesor poate deservi multe mașini. De exemplu, mai multe fișiere de mașină folosesc în comun post-procesorul Tormach PathPilot. O mașină are nevoie de post-procesorul pe care îl înțelege sistemul ei de control. Un fișier de mașină singur nu înseamnă că există un post-procesor corespunzător.

## Sculele: al treilea lucru de care are nevoie post-procesorul

Pe lângă piesă și mașină, CAM are nevoie de **frezele** dumneavoastră: diametrul, canalele elicoidale, raza la colț, lungimea și portscula. Sistemul de control are propriul **tabel de scule**: numerele locurilor din magazia de scule și lungimile și diametrele pe care le-a măsurat. **Numărul** sculei le leagă pe cele două. Post-procesorul scrie `T5 M6`, iar sistemul de control caută scula 5.

| În CamCraft | Import și export |
|---|---|
| Un **catalog** integrat de scule uzuale din care puteți alege | `.camtools`: biblioteca proprie CamCraft, cu portscule |
| **Biblioteca** dumneavoastră: salvați scule și refolosiți-le în mai multe proiecte | `.csv`: tabelul de scule Tormach PathPilot |
| **Portscule**: alegeți din biblioteca de portscule sau desenați profilul unei portscule | `.TCM`: biblioteca de scule Hurco WinMax |
| **Numerele sculelor**, pe care le setați ca să corespundă buzunarelor mașinii dumneavoastră | |

Importul unui tabel din sistemul de control aduce și numerele sculelor, astfel încât programele generate apelează sculele corecte. Consultați [Scule și biblioteci de scule](@/guide/set-up/tools.md) pentru pași, modurile de import și limitări.

## Ce intră și ce iese din CamCraft

| | Importă | Exportă |
|---|---|---|
| **Modelul piesei** | STEP, `.sc`, STL, OBJ | Rămâne în proiect |
| **Profiluri** | DXF, SVG | Rămâne în proiect |
| **Tools** | `.camtools`, `.csv` PathPilot, `.TCM` Hurco, modele ale corpurilor de sculă | `.camtools`, `.csv` PathPilot, `.TCM` Hurco |
| **Machine** | Fișiere de mașină `.mch` | Editate și salvate în proiect |
| **Fixtures** | Modele de menghine și de dispozitive de prindere. Consultați [Prinderea piesei](@/guide/set-up/workholding.md). | |
| **Program** | | Cod G prin post-procesorul ales și fișe de amplasare |
| **Proiect** | `.cc` (fișiere mai vechi: `.camproj`) | `.cc` (tot ce e mai sus într-un singur fișier; un fișier `.camproj` se deschide în continuare) |

## Perechi de mașini și post-procesoare

Aceste fișiere de mașină și post-procesoare sunt livrate cu CamCraft. Un fișier de mașină este un punct de plecare: verificați cursa, sculele și distanțele de siguranță din el în raport cu mașina dumneavoastră. [Post-procesare](@/guide/check-and-post/posting.md#post-processors) conține lista completă.

| Mașină | Comandă CNC | Fișier de mașină | Post-procesor | Stare |
|---|---|---|---|---|
| Tormach 770MX cu microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Livrat |
| Tormach 1300PL cu plasmă | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Livrat |
| Sienci AltMill 2x4, 4x4 și 4x8 | grblHAL | `sienci-altmill-4x4.mch` și celelalte două dimensiuni | `grblhal.cps` | Livrat |
| Mașini de frezat Haas | Haas | `haas-vf2.mch` și altele | `haas.cps` | Livrat |
| Mașină de frezat cu sistem de control Heidenhain | Heidenhain TNC (DIN/ISO) | Niciunul dedicat | `heidenhain.cps` | Livrat |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Livrat |
| Mașină de frezat LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Livrat |
| Mașină de frezat Mach3 | Mach3 | Șabloane din epoca Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Livrat. Selectați manual post-procesorul și verificați sistemul de control instalat. |
| Mașină de frezat Mach4 | Mach4 | Niciunul dedicat | `mach4.cps` | Livrat |
| Mașină de electroeroziune cu sârmă Sodick ALC400G | **Neconfirmat.** Post-procesorul este scris pentru Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Livrat. Selectați manual post-procesorul. Nu s-a confirmat că sistemul de control ALC400G corespunde post-procesorului Mark 21. |
| Mașină de electroeroziune cu sârmă Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Livrat. Numai milimetri. Înainte de tăiere, înlocuiți valorile tehnologice din exemplu (condițiile de electroeroziune, înălțimile ghidajelor) cu valorile sistemului dumneavoastră de control. |
| Mașină de electroeroziune cu sârmă Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Schiță, neverificată pe un sistem de control. Introduceți cursele și înlocuiți condițiile de electroeroziune din exemplu. Citiți `docs/user-guide/brother-hs70a-first-test.md` înainte de prima tăietură. |

## Ce post-procesor aleg?

1. **Identificați sistemul de control.** Căutați marca și modelul pe ecranul de pornire sau pe plăcuța de identificare a sistemului de control: de exemplu Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL sau Sodick LN2W. Marca mașinii nu este suficientă: același model de router poate fi livrat cu sisteme de control diferite.
2. **Folosiți o potrivire exactă.** Dacă CamCraft are un post-procesor pentru acel sistem de control, folosiți-l. Folosiți fișierul de mașină corespunzător, atunci când există unul.
3. **Altfel, alegeți dialectul cel mai apropiat.** Majoritatea mașinilor de frezat de tip Fanuc citesc post-procesorul Fanuc. LinuxCNC și PathPilot sunt rude apropiate. Siemens și Heidenhain au propriile post-procesoare.
4. **Mai întâi așchiere în gol.** Prima dată când încercați un post-procesor, faceți o așchiere în gol (arborele principal oprit, Z ridicat). Notați fiecare linie pe care sistemul de control o respinge sau pentru care dă un avertisment.
5. **Tot nu se potrivește nimic?** Întrebați pe [Discordul CamCraft](https://discord.gg/bBWjkAgX5) sau deschideți un issue. Indicați modelul sistemului de control și mesajele lui. Descrieți ce vrea sistemul de control. Nu trimiteți programe create de alte software-uri CAM.

<a id="at-the-machine"></a>

## La mașină

Programul este scris. La sistemul de control se întâmplă trei lucruri înainte de așchierea metalului.

1. **Încărcați programul.** Folosiți un stick USB, un director partajat în rețea sau DNC. Unele mașini acceptă un card SD. PathPilot, Mach4 și LinuxCNC deschid fișierul direct. Sistemele de control industriale pot necesita un număr de program sau un nume de fișier stabilit.
2. **Setați work offset-ul și lungimile sculelor.**
   - **Work offset-ul** (`G54` și celelalte) spune unde este zero-ul piesei. Găsiți-l cu un detector de muchii sau cu un palpator.
   - **Lungimile sculelor** se iau prin atingere sau se măsoară cu un senzor de măsurare a sculelor (tool setter) și se memorează în tabelul de scule al sistemului de control, sub numărul fiecărei scule.
   - Fișa de amplasare CamCraft indică ce punct zero și ce scule așteaptă programul. Consultați [Fișe de amplasare](@/guide/set-up/setups.md#setup-sheets).
3. **Verificați programul pe mașină.** Rulați o **așchiere în gol** deasupra piesei (o rulare de probă). Apoi rulați în **single block**, cu **feed override** redus pentru primele mișcări, și țineți o mână lângă butonul de oprire a avansului (feed hold). Verificați prima pătrundere și fiecare schimbare de sculă înainte de a lăsa programul să ruleze. Consultați [Verificarea programului](@/guide/fundamentals/proving-out.md).

## Cum puteți ajuta CamCraft să vă suporte mașina

Majoritatea mașinilor și post-procesoarelor noi provin de la proprietari care ne spun ce face sistemul lor de control. Verificările pe mașini reale sunt cele mai bune dovezi pe care le putem obține.

**Vă rugăm să ne trimiteți:**

- **Mașina și sistemul de control:** marca, modelul, modelul sistemului de control și versiunea software, de pe ecranul de pornire sau de pe plăcuța de identificare.
- **Manualele producătorului:** manuale de programare sau de utilizare și liste de coduri G, M și T de la producătorul mașinii sau al sistemului de control, ca PDF sau ca legătură.
- **Ce acceptă sistemul dumneavoastră de control**, în cuvintele dumneavoastră. De exemplu: "dă alarmă la G21", "vrea Z0 înainte de filetare", "arcele au nevoie de R, nu de I/J".
- **Mesajele de alarmă exacte** și linia care a provocat fiecare mesaj.
- **Rezultatele așchierilor în gol și ale rulărilor de probă** ale programelor CamCraft pe care vi le trimitem.
- **Valorile mașinii dumneavoastră:** cursele, intervalul de turație al arborelui principal, capacitatea schimbătorului de scule, dispunerea axelor rotative, înălțimile ghidajelor.

**Vă rugăm să nu ne trimiteți:**

- Programe create de alte software-uri CAM.
- Fișiere de post-procesor din alte produse CAM.
- Capturi de ecran sau documente ale altor software-uri CAM.
- Orice lucru aflat sub un NDA sau fișiere pe care nu aveți voie să le transmiteți mai departe.

CamCraft este construit în regim clean-room. Poate învăța din documentele producătorului mașinii și din modul în care se comportă mașina dumneavoastră. Nu învață niciodată din codul sau din rezultatele generate de alt produs CAM.

Trimiteți-le pe [Discordul CamCraft](https://discord.gg/bBWjkAgX5) sau deschideți un issue pe [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Cuvinte pe care le veți auzi

Acești termeni se găsesc și în [glosar](@/guide/reference/glossary.md).

| Termen | Înseamnă |
|---|---|
| **STEP** (`.step`, `.stp`) | Formatul neutru de model 3D pe care îl citesc majoritatea programelor CAD și CAM. |
| **Fișier nativ** (`.f3d`, `.sldprt`) | Fișierul propriu al unui program CAD, cu istoricul său editabil de operații. |
| **Dutchman** | Un convertor din fișiere CAD native în proiecte SolidCraft. |
| **`.sc`** | Un fișier de proiect SolidCraft. CamCraft îl deschide direct. |
| **Date CL** | Cutter location (poziția frezei): lista neutră a pozițiilor sculei pe care CAM o creează înaintea oricărui post-procesor. |
| **Cod G** | Programul text pe care îl rulează sistemul de control, cu o mișcare sau o comandă pe linie. |
| **Dialect** | Varianta de cod G a unui anumit sistem de control. Două sisteme de control pot interpreta diferit același cuvânt. |
| **Work offset** (`G54` și altele) | Locul în care se află zeroul piesei pe masa mașinii, stabilit de operator la mașină. |
| **Compensarea sculei** (`H`, `D`) | Lungimea și raza măsurate ale unei scule, memorate în comanda CNC sub numărul sculei. |
| **Numărul locașului sau al sculei** | Numărul `T` pe care îl apelează programul. Trebuie să corespundă sculei încărcate în locul respectiv pe mașină. |
| **Frază cu frază** | Comanda CNC execută o singură linie, apoi așteaptă. Este modul sigur de a parcurge pas cu pas un program nou. |
| **Rulare de probă sau așchiere în gol** | Rularea programului fără așchiere, pentru a găsi în siguranță alarmele și mișcările greșite. |

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
