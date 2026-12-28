+++
title = "Operații"
description = "Tipurile de operații, filele lor de setări și generarea traseelor de sculă."
sort_by = "weight"
weight = 3
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

O operație este un pas de prelucrare: o sculă, o zonă de așchiat și modul de așchiere. Panglica afișează grupurile de operații pe care le poate executa mașina montată, astfel că un document de mașină de frezat nu are operații de strunjire, iar un document de strung nu are frezare 3D. O mașină de frezat-strunjit (un strung cu scule antrenate) le afișează pe ambele.

## Tipuri de operații

| Grup | Operații |
|---|---|
| Frezare 2D | Suprafață frontală, Contur, Buzunar, Canal, Canal trohoidal, Degajare canal, Trasare, Adaptiv, Offset, Gravare, V-Carve, Teșitură, Circular, Filet |
| Frezare 3D | Buzunar 3D, Finisare 3D, Debavurare |
| Găurire | Burghiu, Alezare, Sondă |
| Prelucrare pe mai multe axe | Contur în 5 axe, Paralel în 5 axe, Swarf, Swarf avansat, Contur pe axă rotativă, Paralel pe axă rotativă, Offset pe axă rotativă, Curgere pe axă rotativă, Ghidat pe axă rotativă, Degroșare cu prelucrare pe mai multe axe, Curgere în 5 axe, Contur cu prelucrare pe mai multe axe, Debavurare cu prelucrare pe mai multe axe |
| Strunjire | Strunjire plană, Degroșare profil, Finisare profil, Degroșare canal, Finisare canal, Retezare, Filetare, Teșitură, Conicitate, Multi-trecere, Formă, Alezare |
| Plasmă | Profil cu plasmă, Punctare centru |
| EDM cu sârmă | Contur cu sârmă |
| EDM cu electrod masiv | Electroeroziune cu electrod masiv, Electroeroziune laterală |
| Jet de apă | Profil cu jet de apă |
| Laser | Profil cu laser |

Fiecare tip de frezare 3D are propria secțiune, cu setările, valorile implicite și refuzurile frecvente, în [Operații de frezare 3D](@/guide/operations/operations-3d.md).

Unele tipuri includ mai multe strategii. Tipurile 3D acoperă degroșarea adaptivă pe niveluri, waterline, paralel, scallop, radial, spirală, morph, curgere, pencil și finisarea pentru zone abrupte/puțin înclinate. Operația Burghiu acoperă ciclurile de centruire, găurire, găurire în trepte, găurire adâncă, filetare cu tarod și alezare, iar **Detect holes** găsește pentru dumneavoastră găurile din model. Operațiile de frezare pot fi și indexate (3+2) pe un plan înclinat, pe o mașină care poate înclina.

Fiecare tip de frezare 2D și de prelucrare a găurilor are propria secțiune, cu setările, valorile implicite și refuzurile frecvente, în [Operații de frezare 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Filele de setări

Pagina unei operații își grupează setările pe file. Un tip afișează numai filele pentru care are setări. Contur 2D este excepția: pagina sa este o singură coloană de grupuri pliabile, cu o bandă de stare în partea de sus (consultați [Contur 2D](@/guide/operations/operations-2d.md#2d-contour)).

Filele sunt:

- **Geometry:** scula și ce se așchiază. Selectați fețe ale suprafețelor, muchii sau bucle în fereastra de vizualizare, apoi setați încadrarea, offsetul, extinderea și limitările suplimentare sau deschise, acolo unde tipul are o zonă. Cu **Source** setat la Selection, butonul **Align WCS (3-2-1)** apare numai pentru tipurile care acceptă selecții de puncte de referință (o față a suprafeței plană, un chain drept de muchii și un vârf sau un alezaj). Contur cu prelucrare pe mai multe axe, Curgere pe axă rotativă, Ghidat pe axă rotativă, Contur cu sârmă, Sinker Burn și Sinker Side Burn nu acceptă astfel de selecții, deci nu afișează niciun buton.
- **Heights:** înălțimea de lucru sigură, înălțimea de retragere, înălțimile superioară și inferioară și reperul de la care se măsoară fiecare.
- **Passes:** setările trecerilor de prelucrare: pasul lateral, adâncimea de așchiere, adaosul de lăsat și setările de strategie proprii tipului.
- **Lead in / Lead out:** cum intră scula (apropierea), cum se deplasează între niveluri și cum iese din așchiere (îndepărtarea), precum și legăturile dintre tăieturi.
- **Feeds:** turația arborelui principal și vitezele de avans.
- **Machine:** numai la cele câteva tipuri care comandă o funcție a mașinii specifică tipului respectiv.

Modificările de pe o pagină rămân în așteptare până când faceți clic pe **Apply** sau pe {{ <icon name="act-generate" /> }} **Generate**. **Close** și trecerea la altă pagină le aplică și ele; **Discard edits** din meniul cu mai multe opțiuni al paginii le abandonează. Modificările aplicate pot fi anulate cu Ctrl+Z (Cmd+Z pe macOS).

Fiecare tip de strunjire are propria secțiune, cu setările, valorile implicite și refuzurile frecvente, în [Operații de strunjire](@/guide/operations/operations-turning.md).

## Ce selectează un clic

Butoanele **Pick** au o nuanță de selecție ștearsă când sunt inactive. Un buton armat folosește culoarea de selecție plină și un contur. Aceasta marchează ținta de selecție activă. Treceți cu cursorul peste o față a suprafeței, o muchie sau un colț selectat în fereastra de vizualizare pentru a evidenția rândul corespunzător din fila Geometry.

Fiecare pagină care preia o selecție din fereastra de vizualizare (geometria operației, limitările, alinierea amplasării, constrângerile dispozitivelor de prindere, originea piesei) urmează aceeași regulă:

- **O față a suprafeței înseamnă întreaga față.** Un clic oriunde pe o față plană sau pe un perete curbat neted o selectează în întregime, niciodată doar unul dintre triunghiurile cu care este desenat modelul.
- **Un clic ia o singură față; un dublu clic ia fețele tangente.** Un clic simplu selectează doar fața suprafeței de sub cursor. Un dublu clic adaugă fețele care continuă din ea fără muchie vie (o racordare și pereții pe care îi unește), în același pas de anulare ca primul clic. Indicația modului pentru fețe spune acest lucru: "Click: one face · Double-click: tangent faces" (clic: o față · dublu clic: fețe tangente). O selecție cu chenar ia câte un element pentru fiecare față plană sau curbă. **Do not touch** urmează aceeași regulă: un clic protejează o singură față, iar un dublu clic protejează banda tangentă.
- **O muchie este o muchie reală a modelului:** locul unde două fețe ale suprafeței se întâlnesc într-o muchie vie sau marginea deschisă a unei suprafețe fără grosime. Liniile dintre triunghiurile din interiorul unei fețe sau din jurul unui perete neted nu pot fi selectate niciodată.
- **Un punct este un colț** în care se întâlnesc muchii ale modelului sau capătul unei muchii deschise. Un vârf din interiorul unei fețe a suprafeței sau de pe o muchie rotundă nu este un punct.
- **Numai ce puteți vedea.** Un clic ia suprafața din față, iar o muchie sau un colț numai când este vizibil acolo. Nimic din spatele piesei nu se selectează prin ea; rotiți vederea ca să ajungeți la el.
- **Numai ce cere pagina.** Lângă un element geometric, un colț are prioritate față de o muchie, iar o muchie față de o față a suprafeței, dar numai între tipurile pe care le acceptă pagina: un plan se selectează printr-o față, așa că selecția nu se fixează niciodată pe o muchie.

Modul pentru muchii selectează fața suprafeței dintre muchii când sub cursor nu se află nicio muchie; Alt+click (Option+click pe macOS) selectează un singur segment de muchie în locul întregului chain. Aceeași regulă este valabilă pentru selecțiile pe care un agent AI le face prin MCP după ID-ul elementului: un ID pe care un clic nu l-ar fi putut selecta este refuzat, cu un mesaj care îl numește.

## Ordinea

Operațiile trec prin post-procesor în ordinea în care le afișează browserul. Ce ordine să alegeți și de ce este explicat în [Ordinea operațiilor](@/guide/check-and-post/order-of-operations.md).

## Rețete de așchiere

O rețetă de așchiere păstrează setările unei operații care a dat o așchiere bună, ca să le puteți folosi din nou pe altă geometrie. Ea conține tipul operației, scula acesteia, toți parametrii (adâncimi, adâncimea de așchiere, avansuri, punți, lead-uri, rampe) și materialul piesei de prelucrat în vigoare. Rețetele sunt păstrate în biblioteca dumneavoastră de rețete, nu în document.

- **Salvare:** faceți clic dreapta pe o operație în browser și alegeți **Save as Cut Recipe** (salvare ca rețetă de așchiere). Introduceți un **Recipe name** și faceți clic pe **Save**. Dacă numele există deja în bibliotecă, vi se cere confirmarea înainte de înlocuirea rețetei respective.
- **Aplicare:** faceți clic dreapta pe rândul **Operations** și alegeți **Apply Cut Recipe…** (aplicare rețetă de așchiere). Alegeți o rețetă, apoi faceți clic pe **Apply to Current Pick** pentru a adăuga operația pe modelul sau geometria pe care ați selectat-o înainte de a deschide lista, sau pe **Apply to Stock** pentru semifabricat. Noua operație reprezintă un singur pas de anulare și nu este generată până când nu o generați.

O rețetă este refuzată, cu un mesaj care o numește, când scula ei nu mai este în document sau când materialul ei nu este materialul în vigoare; se aplică și toate verificările unei operații noi. Prin MCP, `save_cut_recipe`, `list_cut_recipes` și `apply_cut_recipe` fac același lucru. În fereastra deschisă, comenzile `save_cut_recipe`, `rename_cut_recipe` sau `delete_cut_recipe` ale unui agent așteaptă să permiteți scrierea fișierului.

Această rețetă nu este același lucru cu datele de așchiere ale unei scule waterjet sau laser (pe material și grosime) de pe pagina [Mașini](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generarea

{{ <icon name="act-generate" /> }} **Generate** calculează traiectoria sculei și o verifică. O operație se poate afla într-una dintre trei stări (indicată de pictograma din browser):

- {{ <icon name="badge-never" /> }} **Never generated:** nu a fost generată niciodată.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** ceva de care depinde (modelul, semifabricatul, scula, work offset-ul sau propriile setări) s-a modificat de când a fost generată. Generați-o din nou.
- {{ <icon name="badge-ok" /> }} **Up to date:** traseul sculei din memoria cache corespunde datelor sale de intrare.

În aplicația desktop, traiectoria se generează în fundal. Cât timp rulează, un card aflat sus, în centrul zonei de vizualizare, afișează **Generarea** împreună cu numele operației, "(2 of 5)" când mai multe operații își așteaptă rândul, secundele scurse, o bară de progres și un buton **Cancel generation**. Cardul dispare când traiectoria este gata, când generarea este refuzată (motivul rămâne în cardul **Issues**) sau când anulați. Anularea păstrează vechea traiectorie și renunță la operațiile care așteaptă.

Între timp, fereastra rămâne utilizabilă: puteți roti vederea, selecta și edita. Dacă editați, anulați modificarea sau ștergeți operația în timp ce se generează, rezultatul este abandonat și un mesaj vă cere să o generați din nou, astfel încât un rezultat vechi să nu suprascrie niciodată setări mai noi. **Regenerate all stale** folosește același proces de fundal și același card de progres. Întregul lot este aplicat ca un singur pas care poate fi anulat. **Cancel generation** oprește lotul fără a înlocui vechile traiectorii. O comandă Generate individuală pe care o porniți între timp așteaptă până se încheie lotul.

Când CamCraft nu poate calcula un traseu sigur pentru o porțiune a unei operații {{ <icon name="badge-warning" /> }}, nu vă oferă un traseu parțial sau ghicit: generarea se oprește cu un mesaj care numește setarea sau geometria care cauzează problema. Mișcările pe care verificările le semnalează ca nesigure sunt marcate în zona de vizualizare, iar pe un mesaj care numește un loc puteți face clic pentru a-l încadra în vedere.

### Starea de eșec, progresul și anularea

O generare refuzată dă o a patra stare, **Eșuată**: operația memorează motivul și locul, afișează motivul acolo unde afișează starea operației și nu ajunge niciodată la post-procesor. Consultați [Cum se citește un refuz](@/guide/reference/refusals.md) pentru a afla ce elimină această stare.

Cât timp rulează o sarcină, pagina operației și cardul de progres arată cât de departe a ajuns. O operație 3D afișează un procent sau "step 7" (pasul) când se numără numai pașii. O operație 2D nu afișează niciun procent: cardul din partea de sus a vederii arată operația, secundele scurse și o bară goală, iar linia de stare a paginii operației spune doar "Generating" (se generează). Bara se umple și apare un procent numai când generatorul cunoaște totalul. Procentul nu scade niciodată și arată 100 % numai când traiectoria este gata.

**Cancel generation** din suprapunere oprește procesul de lucru la următoarea lui verificare. O sarcină anulată nu scrie nicio traiectorie și nicio înregistrare în istoric, așa că o operație care nu a fost generată niciodată rămâne negenerată, iar o traiectorie veche își păstrează propria stare, actuală sau învechită. Anularea golește și sarcinile care așteaptă în coadă, precum și o rundă Regenerate All. Un generator 2D este oprit numai în cele două puncte de verificare ale sale: o anulare după al doilea abandonează rezultatul, dar calculul se poate termina în fundal. Problemele nerezolvate ale unei operații, inclusiv ale uneia eșuate, apar și în [Cardul Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Verificarea

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} când sunt ascunse) afișează simultan toate traiectoriile din memoria cache.
- {{ <icon name="act-simulate" /> }} **Simulate** rulează programul pe semifabricat. Cardul de redare din partea de jos a vederii are înapoi, redare sau pauză și înainte, o cronologie cu câte un segment denumit pentru fiecare operație, timpul, viteza și **Stop**, care iese din simulare. Faceți clic sau trageți pe cronologie pentru a muta cursorul de redare; faceți clic pe numele unei operații pentru a merge la începutul ei. Țineți mouse-ul deasupra porțiunii din cronologie care corespunde unei operații pentru a citi numele, durata, începutul și sfârșitul ei. Duratele tuturor operațiilor însumate dau timpul total. Cronologia nu ia în calcul schimbările de sculă, pauzele sau schimbările de amplasare. Aceștia sunt timpi de simulare: folosesc vitezele mașinii, iar deplasarea rapidă către o operație se numără la acea operație. Ei diferă de estimările din lista de scule, din pagina operației, din fișa de amplasare și din MCP, care calculează traseul propriu al fiecărei operații la o deplasare rapidă de 100 mm/s și adaugă 20 s pentru fiecare schimbare de sculă. Într-o fereastră prea scundă pentru card, Pause și Stop rămân într-o bandă mică în dreapta jos a vederii. **Next op** (Page Down) și **Previous op** (Page Up) pun redarea pe pauză la începutul unei operații, cu semifabricatul pe care îl lasă operațiile anterioare. Afișajul numește operația și scula care efectuează așchierea, cu numărul ei T. Un mic marcaj pe cronologie arată fiecare schimbare de sculă, iar indicația fiecărui segment dă numărul T al operației sale. Când fereastra este prea scundă pentru butoanele de redare, o bandă mică în dreapta jos a vederii păstrează **Pause** (sau **Play**) și **Stop**, astfel încât puteți opri oricând redarea.
- {{ <icon name="tree-stock" /> }} **Deviate** compară semifabricatul prelucrat cu modelul și colorează locurile unde a rămas material sau unde programul a făcut o tăietură în piesă. **Frame rest** și **Frame gouge** duc vederea la cel mai nefavorabil loc din fiecare categorie.

Tipurile de prelucrare pe mai multe axe, Probe, Plasma Profile, Waterjet Profile, Laser Profile și tipurile EDM (Wire Contour, Sinker Burn, Sinker Side Burn) au fiecare propria pagină de referință, cu setări, valori implicite și refuzuri frecvente: [Operații de prelucrare pe mai multe axe](@/guide/multi-axis/operations-multiaxis.md), [Măsurarea cu palpatorul](@/guide/operations/operations-probing.md), [Tăierea cu plasmă](@/guide/operations/operations-plasma.md), [Tăierea cu jet de apă](@/guide/operations/operations-waterjet.md), [Tăierea cu laser](@/guide/operations/operations-laser.md) și [EDM cu sârmă și cu electrod masiv](@/guide/operations/operations-edm.md).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
