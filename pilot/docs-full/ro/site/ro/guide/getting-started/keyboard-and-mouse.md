+++
title = "Tastatură și mouse"
description = "Toate comenzile rapide de la tastatură și gesturile cu indicatorul, pentru Windows, Linux și macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină prezintă tastele și gesturile cu indicatorul pe care CamCraft le are asociate în prezent. Fiecare rând a fost verificat în raport cu codul. Tastele folosesc tasta de comandă a platformei: Ctrl pe Windows și Linux, Cmd pe macOS. Acolo unde un rând indică **Control**, este vorba de tasta fizică Control pe orice platformă, nu de Cmd. Tot ce nu se află într-un tabel este în [Încă neasociate](#not-bound-yet).

## Fișier și editare

| Acțiune | Windows/Linux | macOS |
|---|---|---|
| Document nou | Ctrl+N | Cmd+N |
| Deschidere model | Ctrl+I | Cmd+I |
| Deschidere proiect | Ctrl+O | Cmd+O |
| Salvare | Ctrl+S | Cmd+S |
| Salvare ca | Ctrl+Shift+S | Cmd+Shift+S |
| Post-procesați programul | Ctrl+P | Cmd+P |
| Ieșire | Ctrl+Q | Cmd+Q (comanda Quit din meniul aplicației face același lucru) |
| Anulare | Ctrl+Z | Cmd+Z |
| Refacere | Ctrl+Y sau Ctrl+Shift+Y | Cmd+Y sau Cmd+Shift+Y |
| Copierea operației selectate | Ctrl+C | Cmd+C |
| Lipirea operației copiate | Ctrl+V | Cmd+V |
| Ștergerea elementului selectat | Delete | Fn+Delete (tasta de ștergere înainte; neverificată pe hardware) |
| Confirmarea unei valori tastate (câmpurile de parametri și de buget STEP) | Enter | Enter (Return) |

Comenzile pentru document nou, deschidere, salvare, post-procesare, ieșire, copiere, lipire și ștergere nu fac nimic cât timp un câmp de text primește intrarea de la tastatură, astfel încât o literă tastată nu deschide niciodată un dialog. Anularea și refacerea funcționează peste tot.

Tastele care modifică documentul din spatele unei ferestre (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P și I) nu fac nimic nici în timp ce este deschisă o fereastră de bibliotecă, de editor, de setări sau de solicitare, cum ar fi Tool library, iar linia de stare spune ce fereastră deține tasta; tastele File (New, Open, Save, Post, Quit) funcționează în continuare.

## Ferestre și solicitări

Escape închide fereastra de deasupra dintr-o stivă: **Tips**, **Keyboard shortcuts**, **Panel setups**, câmpul de introducere **Set API key** și ferestre similare. O apăsare închide o singură fereastră, niciodată pe cea de dedesubt, iar Escape așteaptă cât timp o solicitare este deschisă. Închiderea câmpului **Set API key** nu memorează nimic.

Enter nu răspunde niciodată la o solicitare care cere o decizie. În **Unsaved changes**, faceți clic pe **Save**, **Don't Save** sau **Cancel**; în solicitarea de suprascriere, faceți clic pe **Save As**, **Overwrite** sau **Cancel**. Escape și butonul de închidere înseamnă **Cancel**.

## Operații

| Acțiune | Windows/Linux | macOS |
|---|---|---|
| Generarea operației selectate | Ctrl+G | Cmd+G |
| Simulare | Ctrl+M | Cmd+M |
| Căutare de comenzi (în afara unui câmp de text) | S | S |

## Vedere

| Acțiune | Windows/Linux | macOS |
|---|---|---|
| Încadrarea întregii scene | F | F |
| Comutare între perspectivă și proiecție ortografică | P | P |
| Rotirea vederii cu 15 grade | Taste săgeată: Left, Right, Up sau Down | La fel |
| Rotirea vederii cu 90 de grade | Shift cu o tastă săgeată | La fel |
| Mărire sau micșorare cu un factor de 1.25, în jurul centrului vederii | PageUp sau PageDown | La fel |
| Măsurare elemente: activare sau închidere (în afara unui câmp de text) | I | I |
| Mărirea scării interfeței | Ctrl+Plus sau Ctrl+Equals | Cmd+Plus sau Cmd+Equals |
| Micșorarea scării interfeței | Ctrl+Minus | Cmd+Minus |
| Resetarea scării interfeței | Ctrl+0 | Cmd+0 |

## Mouse-ul în fereastra de vizualizare

| Acțiune | Windows/Linux | macOS |
|---|---|---|
| Orbită | Trageți cu butonul stâng (după o cursă de 4 px) sau trageți cu butonul din mijloc | La fel. Tragerea cu butonul din mijloc necesită un buton din mijloc |
| Panoramare | Trageți cu butonul drept | La fel |
| Zoom | Rotița mouse-ului cu derulare pe linii sau pagini, spre cursor (vedeți setările rotiței de mai jos) | La fel |
| Alegere (selectarea unui model sau, în modurile respective, a unei fețe a suprafeței, a unei muchii ori a unui vârf) | Clic stânga fără tragere | Clic stânga fără tragere |
| Aliniere la o vedere standard din busola vederii | Clic stânga pe vârful unei axe (un nou clic pe el pentru partea opusă) | La fel |
| Încadrarea întregii scene cu ajutorul busolei vederii | Clic stânga pe **Home** | La fel |
| Mișcare pe orbită din busola vederii | Trageți pe busolă | La fel |

Setările rotiței se află în **Settings > Navigation**, sub asocierea mouse-ului:

- **Inversare direcție zoom**: dezactivată în mod implicit. Inversează zoomul cu rotița, prin ciupire și prin tragere. **SolidWorks** o activează când alegeți acea asociere.
- **Zoom spre cursor**: activat în mod implicit. Dezactivat, zoomul se face în jurul centrului vederii.
- **Viteza zoomului cu rotița mouse-ului**: 1.00x în mod implicit, de la 0.25x la 4.00x. Stabilește scara fiecărui pas al rotiței.
- **Zoom lin cu rotița**: activat în mod implicit. Dezactivat, fiecare pas al rotiței se aplică într-un singur cadru.

Tastele săgeată și tastele PageUp și PageDown acționează numai când indicatorul este deasupra vederii, niciun câmp sau element de interfață nu are focalizarea tastaturii și niciun meniu sau fereastră pop-up nu este deschisă. O simulare în curs de redare păstrează tastele săgeată. O simulare deschisă păstrează PageUp și PageDown.

Rândurile Orbită și Panoramare descriu asocierea proprie a mouse-ului din CamCraft, cea implicită. Pentru a schimba ce fac butoanele din mijloc și drept, deschideți **Settings > Navigation** și alegeți o opțiune **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD sau HFSS. Lista este aceeași ca în SolidCraft, deci ambele programe pot folosi aceeași asociere. Rândul de sub listă arată ce face mouse-ul, iar rândul de indicații din vedere urmează asocierea. Tragerea cu butonul stâng mișcă vederea pe orbită în fiecare asociere, cu excepția cazului în care asocierea îi dă acelei trageri altă acțiune când țineți apăsată tasta Shift sau Alt. Alegerea este păstrată pentru dumneavoastră, nu în proiect.

Butoanele Orbit, Pan și Zoom mențin activ un instrument pentru un **mouse fizic**. Instrumentul preia tragerea cu mouse-ul, cu orice buton al mouse-ului. Atingerea directă și gesturile pe trackpad de precizie nu folosesc acest instrument de mouse menținut activ.

Un clic simplu într-un spațiu gol, în modul model, anulează selecția. Un clic dreapta în fereastra de vizualizare nu deschide un meniu; el începe tragerea cu butonul drept din asocierea mouse-ului (în mod implicit, o panoramare), astfel încât un clic dreapta fără mișcare nu face nimic.

## Ecran tactil și touchpad

Pe un ecran tactil, o atingere scurtă alege, iar tragerea cu un deget mișcă vederea pe orbită, la fel ca butonul stâng. Două degete panoramează vederea, iar o ciupire face zoom în jurul centrului gestului. Un gest tactil păstrează vederea până când este ridicat ultimul deget, astfel încât ridicarea unui singur deget nu pornește niciodată din greșeală o mișcare pe orbită sau o alegere.

Pe un touchpad de precizie din Windows, mișcarea cu două degete panoramează vederea, iar o ciupire face zoom spre indicator. Rotița mouse-ului face în continuare zoom, ca înainte.

Cât timp un gest este în curs, rândul de indicații din vedere arată comenzile tactile sau de touchpad în locul celor pentru mouse ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom" (Atingere: atingere scurtă pentru alegere · un deget pentru orbită · două degete pentru panoramare · ciupire pentru zoom)). Aceste mișcări schimbă numai vederea: nu sunt pași de anulare.

Un instrument de mouse fixat nu modifică aceste acțiuni tactile și de touchpad. O rotiță de mouse ale cărei semnale sosesc ca derulare pe linii sau pe pagini păstrează acțiunea Zoom a mouse-ului. Atingerea directă deține controlul introducerii cât timp degetele sunt pe ecran, astfel încât o derulare sintetizată nu poate adăuga o a doua deplasare sau un al doilea zoom.

## Mutarea și rotirea din bara zonei de vizualizare

Cu mânerele Move sau Rotate active, țineți apăsată tasta **Shift** în timp ce trageți un mâner, pentru a-l fixa la pasul **Snap** din bară. Pasul inițial de mutare este de 1 mm; pasul inițial de rotire este de 90 de grade. Modificați Snap în funcție de lucrare. Distanțele de mutare folosesc unitățile afișate ale documentului; unghiurile sunt în grade.

Pentru o valoare tastată, alegeți X, Y sau Z în bara zonei de vizualizare, introduceți o distanță sau un unghi cu semn, apoi apăsați **Enter** sau alegeți **Set**. Când ambele seturi de mânere sunt vizibile, alegeți mai întâi **Move value** sau **Rotate value**. Valoarea este o mutare sau o rotire relativă, nu o coordonată absolută. O intrare validă folosește aceeași comandă, care poate fi anulată, ca tragerea unui mâner. O intrare nevalidă sau care nu este un număr finit este refuzată fără a muta piesa.

## Taste modificatoare pentru selectare

Selecțiile din zona de vizualizare se adaugă la geometria operației deschise în modurile Face (față a suprafeței), Edge (muchie) și Vertex (vârf). Un clic simplu înlocuiește selecțiile.

| Acțiune | Windows/Linux | macOS |
|---|---|---|
| Înlocuirea selecțiilor cu aceasta | Clic | Clic |
| Adăugarea unei fețe a suprafeței, a unui vârf sau a unei muchii la selecții | Ctrl+clic sau Shift+clic | Cmd+clic sau Shift+clic |
| Adăugarea unei singure muchii sau eliminarea ei dacă este deja selectată (modul Edge) | Ctrl+clic sau Shift+clic | Cmd+clic sau Shift+clic |
| Selectarea întregului contur închis al feței suprafeței pe care se află muchia (modul Edge) | Dublu clic pe muchie | Dublu clic pe muchie |
| Selectarea unui singur segment de caroiaj în locul întregului chain (modul Edge, contururi de limitare) | Alt+clic | Option+clic |
| Eliminarea unei muchii din selecții | Ctrl+clic sau Shift+clic pe muchia selectată | Cmd+clic sau Shift+clic pe muchia selectată |

Acestea sunt gesturile de selectare din SolidCraft.

Într-un contur de limitare, Ctrl sau Shift (Cmd sau Shift pe macOS) comută o selecție, un dublu clic pe o muchie închide selecțiile în jurul conturului închis al feței suprafeței lor, iar Alt ia un singur segment, cu aceleași taste ca mai sus. Un dublu clic pe o față a suprafeței ia fețele tangente ale suprafeței. Un Ctrl-, Cmd- sau Shift-clic pe o față a suprafeței sau pe un vârf deja selectat îl scoate din selecție, la fel ca în cazul unei muchii.

Pe macOS, tasta modificatoare pentru selectare este Cmd (tasta de comandă a platformei), astfel încât Control rămâne liberă pentru rolul său de clic secundar.

## Selectarea fețelor suprafeței sau a muchiilor cu un dreptunghi

Deschideți o operație și alegeți modul de selecție Face (față a suprafeței) sau Edge (muchie). Țineți apăsat Ctrl sau Shift (Cmd sau Shift pe macOS) și trageți cu butonul stâng pentru a adăuga elemente la geometria ei. Într-o mapare a mouse-ului comună cu SolidCraft (oricare în afară de cea proprie CamCraft și de OpenSCAD), o tragere simplă cu butonul stâng pe un spațiu gol desenează și ea dreptunghiul, iar butonul stâng nu mișcă nicio cameră, ca în SolidCraft. În maparea proprie CamCraft, o tragere simplă cu butonul stâng rotește camera pe orbită. Acest gest nu este disponibil cât timp este activ un alt selector de geometrie: cât timp colectează o selectare a punctului Start/Exit (pornire/ieșire) sau orice alt selector, o tragere nu desenează un dreptunghi și nu înlocuiește niciodată geometria de prelucrare a operației.

Trageți spre dreapta pentru a selecta elementele aflate în întregime în dreptunghi. Trageți spre stânga pentru a selecta elementele din interior sau cele pe care le atinge. Elementele ascunse sunt excluse, cu excepția cazului în care **Pick through** este activat. Selectarea adaugă un singur pas de anulare.

## Meniurile de clic dreapta

| Acțiune | Windows/Linux | macOS |
|---|---|---|
| Operație în browser: meniul ei (acțiunile și lista de schimbare a tipului) | Clic dreapta pe rând | Control-clic sau clic cu două degete |
| Model în browser: folosirea sau încetarea folosirii ca dispozitiv de prindere | Clic dreapta pe rând | La fel |
| Rândul Operations (operații) al unei amplasări: Paste (lipire) | Clic dreapta pe rând | La fel |
| Un buton de operație din panglică: fixarea sau anularea fixării lui | Clic dreapta pe buton | La fel |
| Un rând cu mesaj de eroare dintr-o pagină sau un dialog: Copy message (copiere mesaj) | Clic dreapta pe rând | La fel |

## Cititoare de ecran și ordinea câmpurilor

Fiecare câmp de introducere din paginile operațiilor are un nume accesibil pentru cititoarele de ecran: eticheta rândului său. Câmpurile unei pagini de operație urmează ordinea de parcurgere cu Tab și Enter. Aceasta include numărul de punți de susținere și unghiul de conicitate la EDM cu fir, vectorii și numărul de rotații ale orbitei la EDM cu electrod masiv, regimul de prelucrare EDM, numărul de treceri de debavurare și sarcina optimă.

Într-un panou Properties îngust, de exemplu la 1280 x 720, butonul **Set** al bugetului de fațete STEP și butonul **Edit** al listei de scule a amplasării rămân accesibile.

<a id="not-bound-yet"></a>

## Încă fără asociere

Următoarele nu au în prezent nicio asociere cu tastatura sau cu mouse-ul în aplicație:

- Ctrl împreună cu tastele săgeți pentru deplasarea vederii.
- O scurtătură pentru Paths (trasee) și Deviate sau pentru comenzile grupului Setup (amplasare): Setup, Stock (semifabricat), Origin (origine), Tools (scule).
- Selectarea tuturor (Cmd+A sau Ctrl+A) în afara unui câmp de text.
- În maparea implicită a mouse-ului: deplasarea vederii prin tragere cu Ctrl, Shift sau Alt ori numai cu butonul din mijloc. Alte mapări au aceste funcții.
- Escape sau Enter în editorul mașinii și în editorul formei sculei. Ambele păstrează o ciornă pe care o tastați, așa că nicio tastă nu o aplică și nu o abandonează: folosiți **Apply**, **Revert to mounted** sau butonul de închidere.
- Un clic cu butonul din mijloc fără tragere (nu face nimic).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
