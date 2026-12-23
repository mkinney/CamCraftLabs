+++
title = "Fluxuri de lucru uzuale"
description = "Rețete de lucru, de la frezarea plană a unui bloc până la rularea din nou a post-procesorului pentru altă mașină."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Rețete practice scurte, câte una pentru fiecare sarcină. Nu sunt o referință: fiecare conține o legătură către pagina care explică ecranul în detaliu. Fiecare rețetă se termină la fel: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, apoi {{ <icon name="act-post" /> }} **Post**, care, dacă ceva este nesigur, refuză și indică pe nume problema (consultați [Citirea unui refuz](@/guide/reference/refusals.md)). O rulare reușită a post-procesorului nu este o garanție; citiți programul și faceți o rulare în gol ([Postprocesare](@/guide/check-and-post/posting.md)).

Rețetele folosesc o singură piesă exemplu: `testdata/models/Milling-test.step` din depozit, un mic model STEP. Orice piesă STEP proprie funcționează la fel.

Toate rețetele încep la fel: {{ <icon name="folder-open" /> }} **Model** pentru a importa piesa, {{ <icon name="tree-stock" /> }} **Stock** pentru a descrie blocul, {{ <icon name="tree-wcs" /> }} **Origin** pentru a plasa work offset, {{ <icon name="tools" /> }} **Tools** > **New tool…** pentru a crea sculele ([Prima rulare](@/guide/getting-started/first-run.md)).

## Frezarea plană a părții de sus a semifabricatului

1. Pe pagina **Stock** alegeți Box și folosiți **Fit to Models**, astfel încât blocul să acopere piesa. Fit to Models aplică mai întâi axa, forma, poziția și rotația semifabricatului pe care le-ați schițat pe pagină, deci nu trebuie să faceți clic pe Apply înainte. Fiecare față a suprafeței cutiei are propriul adaos de prelucrare: dați părții de sus materialul suplimentar pe care doriți să îl frezați plan.
2. Creați o freză plată sau o freză pentru suprafață frontală din **Tools** > **New tool…**, mai mare decât lățimea de trecere dorită.
3. Adăugați **Face** din fila **2D**. Așchierea merge de la partea de sus a semifabricatului până la partea de sus a piesei, în pași de 0.5 mm. Pentru a modifica acest lucru, folosiți **Cut Z** și, sub **Levels**, **Stepdown** pe **Heights**. Pe **Passes**, setați **Stepover (Y spacing)**.
4. Faceți clic pe **Generate**, apoi pe **Simulate**: scula trebuie să curețe întreaga parte de sus a semifabricatului. **Deviate** arată orice material rămas.

Mai multe: [Operații](@/guide/operations/_index.md).

## Aducerea unui bloc la perpendicular în două prinderi

1. Configurați prima parte ca mai sus: **Face**, apoi **Contour** în jurul exteriorului, lăsând materialul de semifabricat pe care doriți să îl păstrați pentru trecerea finală.
2. Setup > **Setups** > **New setup**, cu **Carry stock and WCS over** bifat. Noua prindere pornește de la o copie a semifabricatului și a work offset din prima.
3. Repoziționați semifabricatul și work offset pentru a descrie blocul întors (pagina Settings a prinderii conține alinierea, inclusiv întoarceri precum **Flip over X**).
4. Pe pagina Settings a noii prinderi, setați sursa semifabricatului la ceea ce lasă în urmă prima prindere, astfel încât verificarea să vadă blocul frezat plan și profilat.
5. Adăugați **Face** până la grosimea finală. **Generate**, **Simulate**.
6. **Post** scrie programul pentru fiecare prindere. CamCraft refuză un semifabricat preluat pe care nu îl poate verifica, de exemplu între prinderi pe mașini diferite.

Mai multe: [Prinderi](@/guide/set-up/setups.md).

## Buzunar și contur pe o piesă 2D

1. Importați modelul STEP și setați semifabricatul ca mai sus.
2. Adăugați **Pocket** din fila **2D**. Pe **Geometry**, selectați în zona de vizualizare fața suprafeței de la fundul buzunarului sau conturul ei închis (un clic selectează întreaga față a suprafeței).
3. Pe **Heights** setați **Bottom Z** la fundul buzunarului și setați **Stepdown** sub **Levels**. Pe **Passes** setați **Stepover** și **Stock to leave**, astfel încât degroșarea să lase material pentru o trecere de finisare.
4. Faceți clic pe **Generate**. Adăugați un al doilea **Pocket** sau un **Contour** pe aceeași geometrie, cu **Stock to leave** la zero, pentru trecerea de finisare, și un **Contour** pe conturul exterior, în același mod. Pentru finisarea unui perete cu o singură sculă, puteți și să activați **Finish in this operation** în **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** și **Spring passes**) în loc să adăugați o a doua operație; păstrați operații separate de degroșare și de finisare ori de câte ori aveți nevoie de o sculă diferită, de o strategie de intrare diferită sau de o trecere de finisare **Pocket** separată.
5. **Simulate** și **Deviate**; butoanele **Frame gouge** și **Frame rest** duc vederea la cele mai problematice locuri.

## Găurirea cu burghiul și filetarea cu tarodul a unui model de găuri

1. Adăugați **Drill** din fila **Drill**. Faceți clic pe **Detect holes** pentru a găsi găurile din model sau selectați singur găurile: faceți clic pe **Pick holes** în fila Geometry, apoi faceți clic în vedere pe peretele sau pe muchia rotundă a unei găuri pentru a o adăuga și faceți clic pe o gaură din listă pentru a o scoate. Fiecare selectare este un pas de anulare. Clicurile funcționează în modul de selecție implicit Models, iar al doilea clic dintr-un dublu clic nu scoate gaura din nou. Faceți clic pe **Stop picking holes** când ați terminat. Bore (alezare) și Thread (filet) au același buton; prin MCP, `add_picked_hole` și `remove_picked_hole` fac același lucru.
2. Alegeți ciclul (**Cycle**): spot (centrare), drill (găurire cu burghiul), peck (găurire în trepte), deep (găurire adâncă) sau tap (filetare cu tarodul). Pentru găurirea în trepte, setați **Peck depth**.
3. Adăugați câte o operație pentru fiecare sculă: întâi un burghiu de punctat, apoi burghiul, apoi un tarod (sau o operație **Thread** din fila **2D** pentru frezarea filetului).
4. **Generate** pentru fiecare, **Simulate** și **Post**. Tarodarea rigidă necesită o mașină care declară că o acceptă; o mașină fără această funcție este refuzată, iar mesajul îi indică numele.

## Teșitură și debavurare pe muchii

1. Adăugați **Chamfer** din fila **2D** pentru muchiile pe care le alegeți sau **Deburr** din fila **3D** pentru a rupe toate muchiile.
2. Folosiți o sculă pentru teșitură sau o freză mică cu cap sferic; setați-i dimensiunea în **Tools**.
3. **Generate**, apoi **Deviate** pentru a verifica ruperea muchiei față de model.

## Degroșarea și finisarea 3D a unei suprafețe

1. Adăugați **Adaptive** din fila **2D** sau o strategie de degroșare 3D din **3D Pocket**, cu **Stock to leave** în **Passes** pentru finisare.
2. Adăugați **3D Finish** și alegeți o strategie (paralelă, cu creastă constantă, la nivel constant, creion și altele). Folosiți o freză cu cap sferic.
3. Pentru prelucrarea materialului rămas, folosiți setarea **Rest roughing** la degroșare, astfel încât aceasta să lucreze pe ceea ce a lăsat operația anterioară.
4. **Generate** pentru fiecare, **Simulate**, **Deviate**: căutați întâi pătrunderile nedorite ale sculei în piesă, apoi materialul rămas.

## Strunjirea unei piese simple pe un strung

1. Faceți clic pe butonul pentru modul mașinii, de lângă filele panglicii, și alegeți **Turning**. Panglica include acum fila **Turn**.
2. Definiți semifabricatul ca cilindru și work offset la platoul cu bacuri sau la suprafața frontală.
3. Adăugați **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** și **Part**, în această ordine, fiecare cu propria sculă.
4. **Generate** pentru fiecare, în ordine, **Simulate**, apoi **Post** cu post-procesorul Fanuc Lathe.

## Tăierea unei piese din material sub formă de placă

Pe un router: urmați ghidul complet din [Prima dumneavoastră piesă pe router](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, colț `G54`, `Drill`, `2D Pocket` și `2D Contour` cu file de prindere — **Tab count**, **Tab width** și **Tab height** din **Passes** — plus note despre routerul de atelier cu RichAuto DSP A11).

Pe masa mașinii cu plasmă: faceți clic pe butonul pentru modul mașinii și alegeți **Plasma cutting**, adăugați o operație **Plasma Profile** și setați **Compensation** și **Direction** pe pagina acesteia. Creați scula de tip pistolet cu **Kerf width**; **Pierce height** se află pe pagina operației.

**Simulate** și **Post** ca de obicei.

## Re-postarea unei lucrări pentru altă mașină

1. Deschideți pagina **Machine** a așezării și **Load machine (.mch)** sau alegeți altă mașină, apoi alegeți post-procesorul acesteia pe pagina **Post**.
2. Regenerați operațiile neactualizate (**Regenerate all stale** sau **Generate** pentru fiecare).
3. **Post**. Citiți ce este refuzat: un refuz din cauza limitelor mașinii indică axa sau setarea și limita. Corectați așezarea, nu limita.

## Folosirea bibliotecii de scule

**Tools** poate exporta o bibliotecă (**Export library…**), iar **Import library…** o citește înapoi, astfel încât sculele sunt refolosite de la o lucrare la alta.

## Salvarea unui aranjament de panouri

Deschideți **View > Panels > Panel setups...** după ce ați aranjat panourile. Introduceți un nume și alegeți **Save current setup**. Alegeți **Load** lângă un aranjament salvat pentru a-l restaura sau **Delete** pentru a-l elimina. **Reset layout** revine la aranjamentul implicit.

Aranjamentul salvat păstrează panourile deschise, dimensiunile diviziunilor, ordinea filelor, filele active, panourile restrânse și pozițiile ferestrelor flotante.

Nu aveți nevoie de o configurație salvată pentru ca panourile să rămână acolo unde le-ați pus. Când CamCraft se închide, păstrează aranjamentul din acel moment, iar următoarea pornire se deschide cu el: un panou Properties pe care l-ați mutat în stânga, sub Browser, este tot acolo. **Open with the panels as they were at the last close** este activată implicit. Dezactivați-o pentru a porni cu aspectul implicit. O resetare (**Reset layout** sau **Reset to default** în această fereastră) înainte de închidere dă aspectul implicit la următoarea pornire. Dacă aranjamentul de la ultima închidere nu poate fi citit, se folosește ultima configurație pe care ați salvat-o sau încărcat-o, altfel aspectul implicit, iar linia de stare spune de ce.

Configurațiile de panouri sunt setări ale aplicației aflate în `panel-setups.json`, separate de proiect. Încărcarea unui aranjament schimbă starea vederii și nu intră în istoricul de anulare.

## Încă nu

Importul unei biblioteci de scule dintr-un alt sistem și un mod de mașină pentru router (filele de prindere funcționează astăzi la operația de contur Contour pe mașina de frezat) nu sunt descrise aici deoarece nu sunt încă în `main`.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
