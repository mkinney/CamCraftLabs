+++
title = "Tăiere cu laser"
description = "Operația Laser Profile: lățimea tăieturii, direcția de tăietură, mișcările lead, filele de susținere a piesei, puterea, mașina de tăiat cu laser necesară și refuzurile pe care le veți întâlni cel mai probabil."
weight = 8
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină este referința pentru **Profil cu laser**, singurul tip din grupul **Laser** de pe panglica [operațiilor](@/guide/operations/_index.md). Pentru filele propriu-zise și pentru ce selectează un clic, consultați pagina respectivă; pentru ce înseamnă în general un refuz, consultați [Citirea unui refuz](@/guide/reference/refusals.md).

Lungimile sunt în mm (inch într-un document în inch), avansurile în mm/min (in/min), timpii în secunde, iar puterea în procente din puterea maximă a sursei laser.

Albastrul arată cursa operației; griul arată piesa de prelucrat. Schema nu este un traseu NC generat și nu are scară.

## Mașina, scula și post-procesorul

**O mașină de tăiat cu laser.** Operația Laser Profile necesită o amplasare a cărei mașină este o mașină de tăiat cu laser (tip de mașină `laser`, consultați [Mașini](@/guide/check-and-post/machines.md)).

**Un cap laser.** Scula este un **Laser head**, iar diametrul său este lățimea tăieturii. Catalogul de pornire conține `LZ-KERF-020` (lățimea tăieturii 0.2 mm). Alt tip de sculă este refuzat ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (o operație Laser Profile montează un cap laser, nu altă sculă; diametrul lui este lățimea tăieturii)).

**Post-procesorul Grbl 1.1 Laser.** Șablonul de mașină livrat `Grbl laser cutter (template)` (modul de mașină **Laser cutting**) indică post-procesorul `Grbl 1.1 Laser`, iar acesta este singurul post-procesor pe care îl primește o mașină de tăiat cu laser. Pentru fiecare tăietură, el scrie o deplasare rapidă la punctul de perforare, o perforare la putere constantă (`M3` cu o temporizare `G4` egală cu timpul de perforare, fără temporizare când timpul de perforare este 0), apoi tăietura la putere dinamică (`M4`) și `M5` înaintea următoarei deplasări rapide. Cuvântul S este puterea: puterea maximă este S1000, dacă nu modificați opțiunea post-procesorului `maxPower`. Antetul programului vă spune să setați `$32=1` (modul laser) și `$30` la această valoare pe comanda CNC înainte de rulare.

Post-procesorul refuză, cu un mesaj care numește elementul respectiv: o secțiune fără putere laser (un traseu de frezare, plasmă sau jet de apă), o mașină care nu este o mașină de tăiat cu laser, o turație a arborelui principal, lichidul de răcire, compensarea **In control** (G41/G42), o tăietură care modifică Z, un ciclu fix și o tăietură în afara cursei declarate. Un alt post-procesor pe o mașină de tăiat cu laser este refuzat cu un mesaj care îl numește. Simularea semifabricatului nu evaluează îndepărtarea de material cu laser.

## Profil cu laser

{{ <icon name="op-laser-profile" /> }} ![Vedere de sus a fasciculului care taie mai întâi gaura, pornind dintr-o perforare în interiorul ei, apoi conturul plăcii dintr-o perforare în deșeu.](../../../operation-paths.svg#LaserProfile)

**Pentru:** decuparea pieselor din tablă plană cu un fascicul laser: o tăietură străpunsă pentru fiecare contur, cu offsetul lățimii tăieturii spre partea de deșeu, mișcări lead care pornesc în deșeu și găuri tăiate înaintea conturului care eliberează piesa. Tăietura respectă aceleași reguli ca [profilul cu jet de apă](@/guide/operations/operations-waterjet.md).

**Selecții:** contururile închise și tronsoanele deschise de tăiat, în fila Geometry. Fără selecții, operația taie silueta străpunsă a modelului. Un profil DXF întreg, plasat, funcționează și el ca sursă: fiecare chain al schiței este citit prin plasarea sa, lățimea tăieturii se află pe partea de deșeu (în afara conturului, în interiorul unei găuri), iar găurile sunt tăiate primele. Un inel care nu este valid este refuzat cu un mesaj care îl numește. Chain-urile selectate dintr-un profil DXF sunt în continuare refuzate, cu un mesaj care le numește.

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Lățimea tăieturii | Cap laser: diametrul capului laser |
| Geometrie | Compensare | În calculator (traseu cu offset); sau În comanda CNC (G41/G42) |
| Geometrie | Direcție | Exterior CW, găuri CCW; sau Inversat: exterior CCW, găuri CW |
| Geometrie | Partea pentru tronsonul deschis | Pe linia de centru |
| Geometrie | Trimite arcele ca linii | dezactivat (toleranță pentru linii 0.01 când este activat) |
| Înălțimi | Înălțime de lucru sigură (fascicul oprit) / Partea de sus a tablei / Partea de jos a tablei | din amplasare |
| Treceri | Susținere cu file | dezactivat |
| Apropiere / Îndepărtare | Forma mișcării lead | Arc |
| Apropiere / Îndepărtare | Lungimea de apropiere / Lungimea de îndepărtare | 2 / 1 |
| Avansuri | Avans de tăietură | 600 |
| Avansuri | Putere | 50 % |
| Avansuri | Timp de perforare | 0.5 |

**Lățimea tăieturii.** Traseul este centrul fasciculului: fiecare mișcare de tăiere se află la jumătate din lățimea tăieturii față de piesă, pe partea de deșeu. Se execută o singură tăietură străpunsă la partea de sus a tablei; nu există trepte de adâncime.

**File.** **Hold with tabs** lasă întreruperi netăiate de **Tab width** care țin piesa în tablă. **Automatic tabs** așază un număr de file, sau câte o filă la fiecare pas de distanțare, uniform în jurul fiecărui contur exterior, departe de colțurile ascuțite. Cu o distanțare, nicio tăietură între două file nu este mai lungă decât distanțarea: dacă o filă trebuie mutată de pe un colț, CamCraft mai adaugă o filă. O poziție de filă ține conturul cel mai apropiat de X, Y ale sale. O suprascriere de contur dă conturului cel mai apropiat de punctul ei propriile file automate sau niciuna. **Suppress an automatic tab** (fila Passes) omite fila automată cea mai apropiată de un punct pe care îl indicați, în limita lățimii filei plus raza tăieturii; celelalte file își păstrează locurile. Un punct care nu indică nicio filă automată, sau două puncte care indică aceeași filă, sunt refuzate cu un mesaj care le numește. Comanda MCP `edit_operation` setează lista cu `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (fila Passes) mută prima filă automată a fiecărui contur cu această distanță de-a lungul tăieturii sale, de la mijlocul celei mai lungi muchii; celelalte o urmează, numărul rămâne același, iar offsetul se continuă circular în jurul conturului. 0 (valoarea implicită) așază filele unde erau dintotdeauna. Comanda MCP `edit_operation` îl setează cu `{"tabs": {"start_offset": 10}}`.

**Bucle de colț și supratăiere.** Ca la [profilul cu plasmă](@/guide/operations/operations-plasma.md), un colț exterior care întoarce tăietura cu un unghi declarat sau mai mare poate primi o buclă în triunghi sau în arc în deșeu, iar **supratăierea** continuă tăietura fiecărui contur închis dincolo de punctul său de pornire. Acestea se setează prin MCP (`corner_loops` și `overcut`), sunt refuzate cu compensarea **In control** și sunt evaluate față de piesă și de vecinele ei, ținând cont de lățimea tăieturii. O buclă fără loc este scurtată sau refuzată cu un mesaj care o numește.

**Putere.** Puterea este un procent din maximul sursei: mai mare decât 0 și cel mult 100. Pagina semnalează o putere în afara acestui interval, iar comanda o refuză.

**Avansuri.** Indicați puterea și avansul pentru material și grosimea tablei din datele de tăietură ale sursei. Valorile implicite sunt doar un punct de plecare.

**Refuzuri frecvente:** "laser profile: no contour to cut" (profil laser: niciun contur de tăiat); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (puterea trebuie să fie mai mare decât zero și cel mult egală cu maximul sursei); "laser profile: the kerf width must be a positive number (it is ...)" (lățimea tăieturii trebuie să fie un număr pozitiv); "laser profile: the sheet's bottom (...) stands above its top (...)" (partea de jos a tablei se află deasupra părții de sus).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
