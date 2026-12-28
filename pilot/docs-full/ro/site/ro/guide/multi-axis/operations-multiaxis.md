+++
title = "Operații de prelucrare pe mai multe axe"
description = "Câte o secțiune pentru fiecare tip de prelucrare pe mai multe axe: la ce servește, setările principale și valorile implicite, ce selectează, verificările privind capacitatea de a ajunge și coliziunile și refuzurile pe care le veți întâlni cel mai probabil."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină este referința pentru tipurile din grupul **Multi-axis** al panglicii de [operații](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough și Multi-Axis Deburr. Pentru filele propriu-zise și ce selectează un clic, vedeți pagina respectivă; pentru ce înseamnă un refuz în general, vedeți [Citirea unui refuz](@/guide/reference/refusals.md).

Lungimile sunt în mm (inci într-un document în inci), avansurile în mm/min (in/min), unghiurile în grade. Valorile implicite de mai jos sunt cele cu care pornește o operație nou creată: avans 1200, avans de pătrundere 300, frezare în sensul avansului activată, înălțime de lucru sigură 25 deasupra feței de sus a semifabricatului, partea de sus la partea de sus a modelului, partea de jos la partea de jos a modelului, adâncime de așchiere 5, pas lateral 3 și toleranță 0.05. O operație căreia i s-a schimbat tipul păstrează numerele pe care le avea deja; schimbarea tipului unei operații cu divizare (3+2) îi elimină înclinarea.

Albastrul arată deplasarea sculei în operație; portocaliul întrerupt arată apropierea și retragerea; griul arată piesa de prelucrat. Aceste scheme nu sunt trasee NC generate și nu sunt la scară.

## Ce au în comun toate tipurile de prelucrare pe mai multe axe

**Scula.** Tipurile de finisare și de degroșare de mai jos folosesc ca sculă o freză sferică. Rotary Parallel, Rotary Flow și Rotary Guided acceptă și o freză-deget plată sau o freză toroidală, dar un program cu una dintre acestea nu poate fi încă trecut prin post-procesor (vedeți [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) și [Rotary Guided](#rotary-guided)). Multi-Axis Deburr folosește în schimb o freză de teșit. O sculă nepotrivită este refuzată, iar mesajul o numește.

**Orientarea sculei: lead, înclinare laterală și înclinare maximă.** Fiecare tip are aceleași trei unghiuri în fila Passes. Valorile implicite sunt 0 / 0 / 90, cu excepția Multi-Axis Deburr, la care înclinarea maximă pornește de la 30 de grade:

| Setare | Ce face |
|---|---|
| Unghiul lead al sculei | cu semn, în lungul avansului: un lead pozitiv înclină scula înainte, în sensul avansului, față de normala la suprafață (față de direcția radială la tipurile rotative, cu axă rotativă). Un lead negativ o înclină înapoi, în urma așchierii: este ceea ce prelucrătorii numesc lag (întârziere) |
| Unghiul de înclinare laterală | transversal pe avans: o valoare pozitivă înclină capătul arborelui principal spre dreapta direcției de avans, privit dinspre arborele principal; o valoare negativă îl înclină spre stânga |
| Înclinare maximă | conul în care arborele principal se poate deschide față de normală; acolo unde suprafața cere mai mult, înclinarea se rabate pe marginea conului |

Fișierul de proiect și MCP păstrează numele stocat `lag_deg` pentru înclinarea laterală, astfel încât proiectele și scripturile mai vechi își păstrează valorile. Multi-Axis Deburr este diferit: lead-ul său și **Tool lag angle** înclină ambele în lungul direcției de deplasare, iar înclinarea în timpul parcurgerii este lead minus lag ([Multi-Axis Deburr](#multi-axis-deburr)).

Centrul bilei nu se mișcă atunci când scula se înclină: orientarea stabilește în ce direcție este îndreptat arborele principal, nu unde ajunge așchierea. Tipurile cu sculă sferică își verifică așchierile față de model ca pe o bilă care mătură un volum, în limita toleranței tipului respectiv. Multi-Axis Deburr verifică în schimb conul, coada și portscula.

**Notele planului de bază.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf și Multi-Axis Rough planifică mai întâi punctele de așchiere, apoi orientează scula în ele. Traseul cu orientări păstrează notele acelui plan, primele și în ordine, astfel încât o notă precum un eșantion refuzat sau un flanc abrupt neprelucrat apare în linia de stare și la operație și nu se pierde când scula este orientată.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour și Multi-Axis Rough; dezactivată implicit). Acolo unde coada sculei orientate ar atinge piesa, arborele principal se înclină la cel mai apropiat unghi liber din conul de înclinare maximă; pozițiile nu se mișcă niciodată. Acolo unde niciun unghi din con nu este liber, generarea se oprește: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (coada sculei atinge piesa pe traseu și nicio orientare din con nu o evită: lărgiți conul, scurtați scula sau dezactivați evitarea cozii). Cu opțiunea dezactivată, o coadă care atinge piesa este totuși detectată de verificarea de la poarta post-procesorului.

**Rotirile orientării au loc în aer, în afara materialului.** O schimbare a orientării cu mai mult de 30 de grade între mișcări sub planul înălțimii de lucru sigure este refuzată ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (refuzat: o rotire a orientării peste această limită are loc în aer, niciodată în timpul așchierii)); în schimb, legăturile fac retragere, rotire și pătrundere.

**Mașina trebuie să aibă capacitatea de a ajunge la orientarea cerută.** O mișcare înclinată are nevoie de o mașină cu axe rotative de înclinare. Verificarea mașinii refuză fiecare mișcare pe care mașina montată nu o poate realiza și o numește în mesaj: "move ... tilts the tool; <machine> states no tilting rotary" (mișcarea înclină scula, dar mașina nu declară nicio axă rotativă de înclinare), "move ... commands B ... deg; <machine> states no B axis" (mișcarea comandă B, dar mașina nu declară nicio axă B), "move ... commands A ... deg, the travel is ..." (mișcarea comandă A, iar cursa este ...). O mașină a cărei singură axă rotativă se rotește în jurul lui X (o masă rotativă pentru axa a 4-a) este evaluată prin acea singură axă: "<machine>'s only rotary, A about X, cannot reach that pose" (singura axă rotativă a mașinii nu poate ajunge la acea orientare). Mașina încorporată **Tilt-head 5-axis** poate realiza orientările; VMC-ul simplu nu poate, așa că treceți prin post-procesor prelucrarea pe mai multe axe cu o mașină care își declară axele rotative.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Exemple**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Vedere a trecerilor waterline cu axa sculei înclinată.](../../../operation-paths.svg#Contour5D)

**Pentru:** finisarea pereților abrupți cu inele waterline, cu scula înclinată în sens opus peretelui, îndepărtată de acesta. Alegeți-o în locul strategiei waterline din 3D Finish când portscula sau coada ar freca un perete adânc la o orientare verticală.

**Selecții:** niciuna; parcurge în inele întregul model.

Parcurge doar exteriorul modelului. Acolo unde banda sa pe Z întâlnește un perete interior deschis de sus (o fereastră străpunsă, o gaură sau un buzunar), ar lăsa acel perete neprelucrat, așa că refuză nivelul și îl numește în mesaj, cu Z și cu X Y ale deschiderii: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ..." (operația de contur parcurge doar exteriorul modelului: la acel Z, banda ei întâlnește un perete interior). Mutați banda (Top Z și Bottom Z) în afara deschiderii sau prelucrați peretele interior cu 2D Contour sau 2D Pocket. O deschidere în care scula nu poate intra de sus (un buzunar deschis doar de jos) nu este refuzată.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Z înălțime de lucru sigură / Z superior / Z inferior | Z superior este planul primului inel, Z inferior cel al ultimului nivel |
| Înălțimi | Salt sub înălțimea de lucru sigură (Z de retragere) | dezactivat |
| Treceri | Lead / înclinare laterală / înclinare maximă | 0 / 0 / 90 |
| Treceri | Evitarea coliziunilor cozii | dezactivat |
| Treceri | Înălțimea crestei | 0.05: nivelurile coboară cu 2 x sqrt(raza sculei x înălțimea crestei) |
| Avansuri | Avans / Avans de pătrundere / Frezare în sensul avansului | 1200 / 300 / activat |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Vedere a trecerilor paralele pe suprafață cu axa sculei înclinată.](../../../operation-paths.svg#Parallel5D)

**Pentru:** finisarea prin baleiere a zonelor deschise, cu pantă mică până la moderată, cu scula înclinată. Alegeți-o în locul strategiei parallel din 3D Finish când un unghi lead ține bila departe de centrul ei mort pe zonele aproape plate.

**Selecții:** niciuna; acoperă întregul model.

| Filă | Setare | Implicit |
|---|---|---|
| Treceri | Pas lateral | Automat: din înălțimea crestei și din sculă, după legea crestelor, înmulțit cu cosinusul pantei |
| Treceri | Lead / înclinare laterală / înclinare maximă | 0 / 0 / 90 |
| Treceri | Evitarea coliziunilor cozii | dezactivat |
| Treceri | Înălțimea crestei | 0.05 |
| Avansuri | Avans / Avans de pătrundere / Frezare în sensul avansului | 1200 / 300 / activat |

Un pas lateral declarat este distanța dintre treceri pe teren plat; pe o pantă, urmează cosinusul terenului.

5-Axis Parallel acceptă un punct de start și un punct de ieșire. Așchierea începe la colțul rasterului cel mai apropiat de punctul de start. Ultima trecere se termină la colțul cel mai apropiat de punctul de ieșire. O selecție lângă care nu se află niciun colț este refuzată, iar mesajul o numește.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Exemple**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Vedere cu treceri pe o suprafață curbă care urmează direcția suprafeței.](../../../operation-paths.svg#Flow5D)

**Pentru:** liniile de la 5-Axis Parallel, dar care urmează direcția de curbură minimă a suprafeței, nu un raster drept. Alegeți-l pe zone racordate și arcuite, unde liniile drepte traversează direcția de curgere; zonele plane se așchiază în treceri drepte. Setările și valorile implicite sunt cele de la 5-Axis Parallel; direcția este citită din model, nu se setează.

## Contur cu prelucrare pe mai multe axe

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Vedere cu o sculă înclinată care urmează un chain spațial selectat.](../../../operation-paths.svg#MultiAxisContour)

**Pentru:** deplasarea bilei de-a lungul muchiilor selectate ale modelului, oriunde s-ar afla, cu o sculă înclinată: o teșitură sau o urmărire de-a lungul unei muchii 3D. Alegeți-l în locul 2D Trace când muchia nu se află într-un singur plan.

**Selecții:** unul sau mai multe chain-uri de muchii în fila Geometry. O operație nouă nu așchiază nimic până când nu sunt selectate chain-uri: "multi-axis contour needs at least one picked edge chain of two distinct points" (conturul cu prelucrare pe mai multe axe necesită cel puțin un chain de muchii selectat, cu două puncte distincte).

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Z înălțime de lucru sigură / Z superior / Z inferior | fereastra de prelucrare; un chain din afara ei este refuzat, niciodată trunchiat |
| Treceri | Lead / înclinare laterală / înclinare maximă | 0 / 0 / 90 |
| Treceri | Evitarea coliziunilor cozii | dezactivat |
| Treceri | Toleranță | 0.05 (doar bugetul de verificare; nu generează nimic) |
| Avansuri | Avans / Avans de pătrundere / Frezare în sensul avansului | 1200 / 300 / activat |

**Refuzuri frecvente:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (Conturul cu prelucrare pe mai multe axe necesită o sculă de tip freză sferică, iar scula numită este de alt tip, pe care mesajul îl indică); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (chain-ul selectat este în afara ferestrei: lărgiți Top/Bottom pentru Z al piesei sau selectați din nou); "multi-axis contour found no model to ride" (conturul cu prelucrare pe mai multe axe nu a găsit niciun model pe care să se deplaseze).

## Swarf

<!-- catalog:examples:start -->
**Exemple**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vedere cu treceri de-a lungul unui flanc riglat, cu o sculă înclinată.](../../../operation-paths.svg#Swarf)

**Pentru:** finisarea flancurilor riglate (suprafețe drepte într-o direcție, cum ar fi un perete cu unghi de înclinare) cu treceri de-a lungul generatoarei. Alegeți-l pe pereți riglați; zonele cu dublă curbură sunt de lucru pentru 5-Axis Parallel.

**Selecții:** niciuna; generatoarea este citită din model.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Z înălțime de lucru sigură / Z superior / Z inferior | Top este planul primei linii, Bottom cel al ultimei |
| Treceri | Pas lateral | Auto: după legea crestelor, transversal pe generatoare |
| Treceri | Lead / înclinare laterală / înclinare maximă | 0 / 0 / 90 |
| Treceri | Înălțimea crestei | 0.05 |
| Avansuri | Avans / Avans de pătrundere / Frezare în sensul avansului | 1200 / 300 / activat |

![Exemplu nesigur de swarf pe cinci axe în CamCraft, cu trasee de coliziune roșii de-a lungul unei pale cilindrice](../../../images/guide/op-multiaxis-swarf.png)

**Exemplu nesigur — nu post-procesați și nu prelucrați.** În `examples/guide-multiaxis.camproj`, `Swarf1` are **1197 avertismente de lovire cu coada** (coada sau portscula intersectează materialul), **19 avertismente de lovire la baleiere** (ansamblul sculei intersectează materialul în timpul unei schimbări de orientare), **9 avertismente de deplasare rapidă în semifabricat** (deplasările rapide intră în materialul rămas) și **6 avertismente de deplasare rapidă în piesă** (scula întâlnește piesa la o deplasare rapidă). Traseele roșii arată această stare nesigură; aceasta nu este o rețetă de swarf verificată. Post-procesorul refuză proiectul și numește aceste coliziuni. Acest refuz este corect. Înainte de a folosi această amplasare, îndepărtați prin degroșare semifabricatul care deranjează și selectați un ansamblu de sculă cu capacitatea de a ajunge suficient de departe încât să nu atingă piesa. Corectați lead-ul sau înclinarea laterală ori divizați și reorientați trecerile acolo unde ansamblul nu poate evita flancul. Setați înălțimea de lucru sigură și înălțimea de retragere astfel încât deplasările rapide și schimbările de orientare să aibă loc la distanță de semifabricatul rămas, de piesă și de dispozitivele de prindere. Regenerați traseul sculei și verificați ca operația corectată să nu aibă avertismente de lovire cu coada, de deplasare rapidă în semifabricat, de lovire la baleiere sau de supraașchiere, înainte de post-procesare sau prelucrare. Un program cu orientări ale sculei raportat ca "not judged" de simularea semifabricatului nu înseamnă că a trecut verificarea de siguranță; consultați [Verificări](@/guide/multi-axis/checks.md).

**Refuzuri frecvente:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (swarf nu a găsit nicio generatoare de urmat: această suprafață se curbează aproximativ la fel în toate direcțiile; zonele cu dublă curbură sunt de lucru pentru Parallel pe cinci axe sau pentru Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (generatoarea acestui model este pe direcția Z, adică pereți verticali: flancurile sale țin de inelele de nivel, deci de operația de contur pe cinci axe); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (generatoarea se rotește de-a lungul regiunii și nicio direcție unică de trecere dreaptă nu o urmează; divizați fețele suprafeței riglate sau faceți finisarea cu Parallel pe cinci axe); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (caroiajul este prea grosier pentru ca generatoarea să fie vizibilă undeva: rafinați-l sau faceți finisarea cu Parallel pe cinci axe).

Fiecare urcare de ieșire cu scula culcată este demonstrată printr-o distanță exactă față de volumul baleiat de sculă. O deplasare rapidă de retragere care nu poate urca drept în sus pleacă mai întâi pe direcția normalei de contact.

## Advanced Swarf

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vedere cu treceri succesive, de la grosiere la fine, de-a lungul unui flanc riglat.](../../../operation-paths.svg#AdvancedSwarf)

**Pentru:** Swarf rulat de la grosier la fin. Fiecare trecere de degroșare mărește de patru ori valoarea Cusp height și dublează distanța dintre treceri; ultima trecere așchiază până la valoarea Cusp height declarată. Alegeți-l în locul Swarf când o singură trecere ar îndepărta prea mult dintr-odată.

Setările sunt ca la Swarf, plus **Pass count** în fila Passes: 2 la o operație nouă, de la 1 la 4 (panoul limitează valoarea). Refuzurile sunt ca la Swarf.

## Contur cu axă rotativă

<!-- catalog:examples:start -->
**Exemple**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Vedere cu treceri inelare în jurul axei de rotație ajustate pe model.](../../../operation-paths.svg#RotaryContour)

**Pentru:** finisarea unei piese de prelucrat strunjite, în inele în jurul axei sale, cu scula orientată abătut de la direcția radială. Axa urmează **Rotation axis** a operației, altfel mașina montată, altfel o axă ajustată pe model. Alegeți-l pentru o piesă care stă în picioare pe axa sa; o bară culcată este de lucru pentru Paralel cu axă rotativă. Pictogramele din bara de instrumente pentru Contur cu axă rotativă și Paralel cu axă rotativă arată această diferență: o axă a piesei Z verticală și o axă a piesei X orizontală.

**Selecții:** niciuna.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Z înălțime de lucru sigură / Z superior / Z inferior | transpuse în poziții de-a lungul axei ajustate pe model: Top unde începe parcursul, Bottom unde se termină |
| Înălțimi | Raza înălțimii de lucru sigure | dezactivată; cât timp este activată, raza stabilește deplasările rapide și legăturile, iar Clearance Z păstrează o notă. Țineți Clearance Z (înălțimea de lucru sigură) deasupra piesei: o valoare sub aceasta poate modifica programul. Top Z și Bottom Z rămân: sunt poziții de-a lungul axei |
| Treceri | Lead / înclinare laterală / înclinare maximă | 0 / 0 / 90, față de direcția radială |
| Treceri | Înălțimea crestei | 0.05: pozițiile coboară cu un pas stabilit după legea crestelor |
| Apropiere / Îndepărtare | Apropiere / Îndepărtare / Raza arcului de lead | Niciuna: o pătrundere radială la intrare și o ridicare radială la ieșire (Tangential propune o rază de 2 mm) |
| Avansuri | Avans / Avans de pătrundere / Frezare în sensul avansului | 1200 / 300 / activat |

**Lead in / Lead out.** Cu **Lead in/out** setat la **Tangential**, fiecare trecere (fiecare inel în Rotary Contour) în care se intră printr-o pătrundere radială ajunge pe piesă de-a lungul unui semicerc cu **Lead arc radius**, tangent la trecere în punctul ei de început. Fiecare trecere din care se iese printr-o ridicare radială se încheie de-a lungul semicercului în oglindă. Cercul se află în planul trecerii și al radialei, deci pătrunderea se oprește la două raze de piesă. Scula păstrează aceeași orientare pe tot parcursul lead-ului, deci axa rotativă nu se rotește. Fiecare lead este verificat față de piesă cu aceeași verificare a distanței libere a bilei ca trecerile și trebuie să rămână sub raza de retragere. Cu un **Stock to leave** în Rotary Parallel, verificarea citește bila, coada și portscula mărite cu acea valoare, astfel încât și un lead păstrează adaosul de prelucrare. Cu elemente **Do not touch** în Rotary Parallel, fiecare lead trebuie să păstreze și distanța lor de siguranță. Cu o sculă care nu așchiază în centru, un lead care ar face o pătrundere în semifabricat nu este scris. Un lead care nu trece o verificare este omis: acea trecere își păstrează pătrunderea sau ridicarea, iar o notă numește trecerea și motivul. Notele numără și lead-urile scrise. O legătură care nu este radială nu primește lead, de exemplu legăturile axiale ale unei piese în picioare fără înălțimi radiale. O rază care nu este un număr peste 0 este refuzată, iar mesajul o numește. În Rotary Parallel, un lead Tangential este refuzat, iar mesajul îl numește, și cu o freză-deget plată sau o freză toroidală ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none" (lead-ul trecerii nu este încă demonstrat pentru o sculă plată sau toroidală - setați lead-ul trecerii la none)), precum și împreună cu o **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (arcul unui lead tangențial este demonstrat față de piesă, nu față de semifabricatul lăsat de nivelurile adâncimii de așchiere - dezactivați lead-ul tangențial sau lăsați necompletată adâncimea de așchiere)): dezactivați lead-ul pentru nivelurile de degroșare sau lăsați necompletată adâncimea de așchiere. **None** este programul fără lead-uri, neschimbat.

**Resolved rotation axis.** În fila **Passes**, Contur cu axă rotativă, Paralel cu axă rotativă, Offset cu axă rotativă, Flux cu axă rotativă și Ghidat cu axă rotativă afișează **Resolved rotation axis** cu sursa sa (**Stated by operation**, **Stated by machine** sau **Fitted from model**), **Axis point (setup frame)** și **Axis direction**. Rândurile citesc ciorna curentă și folosesc același mecanism de determinare ca generarea. Ele afișează **Unavailable** când mecanismul de determinare nu poate da o dreaptă.

**Refuzuri frecvente:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (normalele modelului nu au o axă de rotație comună: o piesă de prelucrat strunjită se lucrează cu axă rotativă; faceți finisarea unei forme libere cu tipurile pe cinci axe); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (orice axă se potrivește la fel de bine acestui model, care se curbează la fel peste tot; zonele bombate sunt de lucru pentru operația de contur pe cinci axe sau pentru Parallel); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (axa piesei stă culcată pe masa mașinii: o bară culcată se finisează cu treceri de-a lungul ei: Rotary Parallel, adică Parallel cu axă rotativă).

**O piesă care nu este un corp de revoluție.** Pe o axă de rotație declarată (axa proprie a operației sau cea a mașinii), Contur cu axă rotativă face finisarea unei piese ovale, lobate sau cu porțiuni plate, folosind inele. La fiecare poziție axială, bila parcurge o dată conturul piesei, coborâtă pe aceasta pe direcția radială, iar verificarea cu bila baleiată demonstrează fiecare mișcare. Un inel se oprește acolo unde bila radială nu poate termina: la o față a suprafeței aflată la ecuatorul bilei, pe o porțiune mai îngustă decât bila sau unde coada ori portscula declarată ajunge la cel mult 0.5 mm de piesă. O notă numește fiecare tip de oprire, cu pozițiile sale axiale și semifabricatul rămas acolo. Verificarea nu raportează o trecere lipsă, așa că finisați acel semifabricat cu o altă operație. La o astfel de piesă, lead-ul, înclinarea laterală, o bandă radială, fețele suprafeței selectate și elementele Do not touch sunt refuzate, iar mesajul le numește. Fiecare inel închis rotește A cu o rotație completă în același sens, astfel că rotația lui A se acumulează, inel după inel, iar operația următoare o derulează înapoi. Aceasta costă timp de ciclu: la o viteză pe A de 360 de grade pe minut, fiecare inel durează cel puțin un minut. Nota programului indică numărul de rotații.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Cilindrii de înălțime ai tipurilor cu axă rotativă

O înălțime care este o rază în jurul axei de rotație apare în vederea 3D ca un cilindru transparent în jurul acelei axe. Are culoarea înălțimii sale (înălțimea de lucru sigură Clearance, retragerea Retract, Top, Bottom), un cerc la fiecare capăt, linii pe lungime, o umplere deschisă și o etichetă cu numele. Începe puțin înainte de semifabricat și se oprește puțin după el. Fără semifabricat, se întinde pe toată lungimea modelului.

- La Contur cu axă rotativă, Paralel cu axă rotativă și Offset cu axă rotativă, cilindrul se află acolo unde ajunge **vârful sculei**. O înălțime fără rază este o cotă Z și apare ca un plan. Cât timp **Clearance radius** (raza înălțimii de lucru sigure) este activată, deplasările rapide folosesc acea rază, nu Clearance Z de deasupra ei din pagină.
- La Paralel cu axă rotativă cu **Stock to leave**, deplasările rapide și legăturile se află mai în exterior decât cilindrul cu valoarea adaosului de prelucrare. De exemplu, cu un adaos de 0.5 mm, un cilindru Clearance (înălțime de lucru sigură) la 16.2 mm are deplasările rapide la 16.7 mm.
- La Flux cu axă rotativă și Ghidat cu axă rotativă, cilindrul se află acolo unde ajunge **centrul bilei**. Eticheta cu numele și legenda înălțimilor indică "(ball center)" (centrul bilei).
- Legăturile sar la cea mai mică dintre cele două raze la Contur cu axă rotativă și Paralel cu axă rotativă. Dacă setați acolo Retract (retragerea) deasupra Clearance (înălțimea de lucru sigură), cilindrul său apare la raza Clearance.
- Cilindrul urmărește o valoare în timp ce o editați. Legenda înălțimilor dă valoarea cu un "R".
- Un clic trece prin cilindru până la piesă. Cilindrul nu modifică niciun traseu al sculei.
- Dacă vederea nu arată niciun cilindru, axa sau raza nu poate fi citită. De exemplu, "Stock OD" necesită un semifabricat.

<a id="rotary-parallel"></a>

## Paralel cu axă rotativă

<!-- catalog:examples:start -->
**Exemple**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Vedere cu treceri de-a lungul unei bare, la poziții succesive ale axei rotative.](../../../operation-paths.svg#RotaryParallel)

**Pentru:** finisarea unei bare strunjite cu treceri de-a lungul axei sale ajustate pe model, distribuite pe circumferință. Alegeți-l pentru o bară culcată pe masa mașinii.

Setările sunt ca la Rotary Contour (inclusiv nota despre **Clearance radius** din fila Heights), plus **Stepover** (Auto: după legea crestei, pe circumferință; o valoare indicată este distanța dintre treceri pe circumferință). Înălțimile sale sunt citite ca raze în jurul axei barei. Vederea 3D arată o rază setată ca un cilindru transparent (consultați [Cilindrii de înălțime](#height-cylinders-of-the-rotary-kinds)).

**Scula.** O freză sferică, o freză-deget plată sau o sculă toroidală. Ultimele două urmează trecerile frezei sferice, cu fiecare punct deplasat în afară până când freza reală se sprijină pe piesă.

> Un program cu o freză-deget plată sau cu o sculă toroidală **nu poate fi încă post-procesat**. Verificarea găsește o supraașchiere făcută de freza reală, dar nu măsoară materialul de semifabricat pe care freza îl lasă, de aceea post-procesarea este refuzată. Folosiți o freză sferică pentru o piesă pentru care doriți să faceți așchierea.

Cu aceste două scule, operația refuză următoarele și numește în mesaj elementul refuzat:

- o piesă care nu este rotundă;
- un adaos de prelucrare de lăsat;
- elementele **Do not touch**;
- un unghi de lead sau de lag;
- fețe selectate ale suprafeței;
- o înălțime radială de sus sau de jos;
- un semifabricat care continuă dincolo de un capăt al modelului;
- o sculă fără așchiere în centru, acolo unde ar avea nevoie de o intrare în rampă.

**Stock to leave** din fila Passes (mm, implicit 0) lasă un adaos de prelucrare radial pe piesă, ca în Rotary Flow (consultați acolo [Adaosul de lăsat](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Adâncimea de așchiere în Rotary Parallel

**Stepdown (radial)** din fila Passes (mm, implicit gol) face degroșarea barei pe niveluri, cu aceleași treceri care fac finisarea ei, ca în Rotary Flow (consultați [Adâncimea de așchiere în Rotary Flow](#stepdown-on-rotary-flow) pentru niveluri, așchierea în gol omisă, cilindrii de legătură și **Max passes**). Ce diferă:

- Trecerile sunt planificate o singură dată, la **Stock to leave** al operației. Fiecare nivel ține acele treceri în afara propriului cilindru din jurul axei de rotație, astfel încât fiecare nivel este rasterul de finisare, ridicat acolo unde piesa se află în interiorul cilindrului.
- Omiterea așchierii în gol citește semifabricatul ca fiind cilindrul din jurul semifabricatului amplasării, nu poziție cu poziție. De aceea, peste o bară în trepte se execută cu avans mai multă așchiere în gol decât în Rotary Flow, niciodată mai puțină. Cu un lead sau un lag, mișcările pentru care nivelul de deasupra a făcut deja așchierea sunt executate din nou cu avans.
- Fiecare nivel intră de-a lungul razei în fiecare porțiune în care face așchierea. De aceea, o adâncime de așchiere necesită o freză sferică cu așchiere în centru: o sculă care trebuie să intre în rampă este refuzată, iar mesajul o numește.
- Scara de niveluri își citește partea de sus din semifabricatul amplasării și partea de jos din piesă. O valoare radială **Top** sau **Bottom** indicată în fila Heights este refuzată, iar mesajul o numește; banda Z (Top și Bottom de tip Part Z) delimitează în continuare trecerile de-a lungul barei. Fețele selectate ale suprafeței păstrează așchierea fiecărui nivel peste elementele selectate.
- Elementele **Do not touch** sunt ocolite numai de trecerea unică. O adâncime de așchiere împreună cu oricare astfel de element este refuzată, iar mesajul îl numește: ștergeți elementele sau lăsați gol câmpul adâncimii de așchiere. Nici o piesă care nu este o formă de revoluție (trecerile de înfășurare) nu acceptă adâncime de așchiere.
- Fiecare nivel este verificat față de piesă cu freza sferică planificată. Lângă un perete orientat transversal pe rază (flancul unui canal de pană), un nivel care ar trebui să se retragă în perete este refuzat, iar mesajul îl numește; așchierea lui nu se face niciodată.
- Câmpul gol dă același program ca înainte, iar fișierul de proiect nu scrie cheile. Prin MCP, setați `stepdown` și `max_passes` în `params` din `add_operation` sau `edit_operation`. O adâncime de așchiere care nu este mai mare decât 0, un Max passes sub 1 sau un Max passes fără adâncime de așchiere este refuzat când îl aplicați sau când deschideți fișierul.

**Refuzuri frecvente:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (piesa de prelucrat stă în picioare pe axa sa - trecerile de-a lungul unei bare verticale sunt inelele ei: Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel citește această înălțime ca rază în jurul axei barei: valoarea nu depășește raza piesei de prelucrat - măriți-o); "Rotary Parallel: a stepdown needs the setup's stock ..." (o adâncime de așchiere necesită semifabricatul amplasării); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (o adâncime de așchiere își citește partea de sus din raza semifabricatului și partea de jos din piesă); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (o adâncime de așchiere intră de-a lungul razei în fiecare porțiune și necesită o freză sferică cu așchiere în centru); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (sunt necesare N niveluri, dar numărul maxim de treceri este M - măriți numărul maxim de treceri sau adâncimea de așchiere); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (o adâncime de așchiere nu este verificată față de elementele "Do not touch" - ștergeți-le din această operație sau lăsați gol câmpul adâncimii de așchiere); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (o adâncime de așchiere taie niveluri radiale ale unei piese care se rotește în jurul axei sale, iar această piesă nu este de revoluție); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limitează nivelurile adâncimii de așchiere - setați stepdown sau ștergeți max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (cu o freză-deget plată: lead-ul trecerii, ale cărui mișcări sunt adăugate după așezare și demonstrate pentru o bilă, nu este încă demonstrat pentru o sculă plată sau toroidală - setați lead-ul trecerii la none) (la fel cu "a bull-nose tool" (o freză toroidală)); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (arcul unui lead tangențial este demonstrat față de piesă, nu față de semifabricatul lăsat de nivelurile adâncimii de așchiere - dezactivați lead-ul tangențial sau lăsați necompletată adâncimea de așchiere).

**Do not touch** din **Geometry > Boundary** protejează fețe ale suprafeței modelului sau chain-uri de muchii, ca în 3D Finish (consultați [Rotary Guided](#rotary-guided) pentru modul în care trecerile se opresc la ele).

## Rotary Offset

<!-- catalog:examples:start -->
**Exemple**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Vedere cu treceri de degroșare care se înfășoară în jurul unei piese de prelucrat strunjite.](../../../operation-paths.svg#RotaryOffset)

**Pentru:** degroșarea unei bare strunjite prin înfășurare: fiecare nivel decojește de pe suprafața exterioară o adâncime radială de așchiere, cu trecerile distribuite în jurul barei. Alegeți-o pentru degroșare înainte de Rotary Contour sau Rotary Parallel.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Z înălțime de lucru sigură / Z superior / Z inferior | stații de-a lungul axei ajustate; scara de niveluri face degroșarea numai între ele |
| Înălțimi | Raza înălțimii de lucru sigure | dezactivat; cât timp este activat, rândul Clearance Z este ascuns: Rotary Offset nu citește Clearance Z, iar valoarea acestuia revine când raza este dezactivată. Top Z rămâne: este o stație de-a lungul axei |
| Înălțimi | Adâncime de așchiere (radială) | 5 |
| Treceri | Pas lateral | 3, ca lungime de arc desfășurată în jurul barei |
| Treceri | Adaos de prelucrare de lăsat | 0 |
| Treceri | Strategie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Treceri | Lead / înclinare laterală / înclinare maximă | 0 / 0 / 90 |
| Treceri | Toleranță | 0.05 (bugetul de verificare) |
| Apropiere / Îndepărtare | Intrare | Pătrundere, în jos pe direcția radială (de asemenea rampă, elice, arc) |
| Apropiere / Îndepărtare | Sfârșitul nivelului | Ridicare dreaptă (de asemenea arc) |

**Intrarea și sfârșitul nivelului.** Când **Entry** este setat la **Plunge**, fiecare nivel începe cu o coborâre pe direcția radială în semifabricat. **Ramp** și **Helix** coboară în fiecare nivel de-a lungul tăieturii sau în jurul unui alezaj. Unghiul rampei și unghiul elicei sunt unghiuri reale la vârful sculei, la raza fiecărui nivel, nu pe foaia desfășurată, astfel încât nicio porțiune a unei intrări nu este mai abruptă decât unghiul setat (la centrul sferei, aflat mai în exterior, panta este mai mică). O elice definită prin pasul ei păstrează această coborâre la fiecare rotație. O intrare Ramp fără unghi propriu merge în zigzag la unghiul de rampă de la un nivel la altul. Când **Entry** este setat la **Plunge**, nimic nu este transpus: o legătură de nivel Keep down care coboară în rampă de-a lungul unui inel își păstrează unghiul de rampă de la un nivel la altul, așa cum este măsurat pe foaia desfășurată. Când **Level end** este setat la **Arc**, fiecare nivel se termină cu un sfert de arc care urcă de-a lungul ultimei sale tăieturi, în locul unei ridicări drepte. Raza acestuia este raza arcului sau diametrul sculei când nu este setată nicio rază a arcului.

Fiecare intrare și fiecare îndepărtare trebuie să încapă în zona pe care nivelul a eliberat-o, sub raza de înălțime de lucru sigură, și să nu atingă piesa în programul cu orientarea sculei aplicată. Unde una nu încape, acel nivel păstrează pătrunderea sau ridicarea dreaptă. Linia de stare numește nivelul după raza sa și dă motivul, de exemplu "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Dacă o intrare sau o îndepărtare ajunge prea aproape de piesă în programul cu orientarea sculei aplicată (sfera, sau scula de deasupra ei de-a lungul orientării sale, înclinată cu orice lead sau înclinare laterală: canalele elicoidale, coada și portscula, fiecare la diametrul propriu, sau gâtul desenat al sculei și corpul modelat al portsculei, acolo unde le are), toate nivelurile folosesc pătrunderea și ridicarea dreaptă, iar linia de stare spune de ce. Acel program este verificat în același mod; dacă și el eșuează, operația este refuzată cu ambele motive. **Level end: Arc** este disponibil numai în Rotary Offset. Prin MCP, este parametrul de operație `links.approach.level_exit_arc` (`true` pentru arc). Fișierul de proiect scrie această cheie numai când arcul este activat.

Când **Strategy** este setat la **Zigzag**, fiecare nivel face finisarea pereților săi cu un inel de închidere. Acesta elimină crestele dintre capetele rândurilor pe porțiunile plate și pe alți pereți perpendiculari pe rânduri. Un inel care înconjoară o rotație completă omite muchiile duplicate ale cusăturii, astfel încât nu face de două ori așchierea aceleiași linii de cusătură. O limitare care nu trece peste cusătură se închide normal. Inspectați traseul generat; aceasta nu modifică refuzurile Adaptive legate de cusătură, de mai jos.

Înfășurarea deschide piesa de-a lungul unei singure cusături. Unde niciun unghi al cusăturii nu permite o trecere pe lângă elementele constructive ale piesei, de exemplu la un tambur în trepte dintr-un fișier STEP cu un buzunar înfășurat în suprafața sa exterioară, înfășurarea își face tăietura de cusătură direct printr-o bandă netedă a suprafeței exterioare sau printr-un capac de capăt, la mijlocul celei mai late astfel de benzi, departe de orice element constructiv. Piesa este refuzată numai acolo unde un element constructiv face întregul ocol, astfel încât orice unghi îl întâlnește.

**Refuzuri frecvente:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (înfășurarea pe axa rotativă are nevoie de un corp solid închis, dar caroiajul este deschis: există muchii care mărginesc o singură fațetă, adică o gaură în înveliș); "at every angle the seam could take (a feature all the way round), ..." (la orice unghi pe care l-ar putea avea linia de îmbinare există un element care face tot ocolul); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (un element care nu este strunjit, de exemplu o teșitură plană, un canal de pană sau o gaură transversală, traversează linia de îmbinare a înfășurării); "the wrapped work has no radial extent to rough" (piesa înfășurată nu are întindere radială pentru degroșare); "the height window leaves no station of the work to rough" (intervalul de înălțimi nu lasă nicio poziție a piesei pentru degroșare).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Vedere a trecerilor de curgere care fac tranziția între două muchii elicoidale selectate pe un rotor strunjit.](../../../operation-paths.svg#RotaryFlow)

**Pentru:** finisarea unei benzi elicoidale pe o piesă strunjită, de exemplu flancul unui rotor cu șurub sau un canal în spirală, pe o axă rotativă continuă, în 4 axe. Trecerile fac tranziția de la o muchie de ghidare selectată la următoarea, astfel încât fiecare trecere urmează elicea. Alegeți-o când inelele (Rotary Contour) sau trecerile drepte (Rotary Parallel) traversează banda sub un unghi nefavorabil.

**Selecții:** unul sau mai multe chain-uri de muchii în fila Geometry: muchiile benzii. Nu există Top Z sau Bottom Z: chain-urile selectate mărginesc banda. Chain-urile selectate sunt citite ca un singur set ordonat:

- Două chain-uri prelucrează o bandă între ele.
- Trei sau mai multe chain-uri prelucrează câte o bandă pentru fiecare pereche adiacentă. Un chain de limitare comun primește o singură tăietură, nu două.
- Un singur chain elicoidal prelucrează rotația completă: a doua sa muchie este următoarea tură a aceluiași chain.
- Un chain orientat în sens opus perechii sale este parcurs invers, iar notele menționează acest lucru. Nu este necesar să inversați o selecție.

Rotary Flow refuză un set de ghidare în care există două chain-uri de ghidare, adiacente sau nu, care se întâlnesc sau se intersectează. Mesajul de refuz numește cele două ghidaje și punctul de intersecție.

**Axa de rotație.** Axa este indicată, nu doar ajustată: axa proprie a operației, altfel axa rotativă a mașinii care trece prin work offset. Dacă lipsesc ambele, axa este ajustată pe model, ca la Rotary Contour.

O axă indicată nu are nevoie de o formă de revoluție. Un cilindru tăiat oblic (un capăt perpendicular pe axă, celălalt obținut printr-o tăietură în unghi), un rotor cu șurub, o piesă ovală sau cu lobi și un profil D-flat preiau dreapta indicată, fie că este axa proprie a operației, fie dreapta axei rotative a mașinii. Evaluatorul citește dreapta indicată însăși, niciodată o reajustare. Când o ajustare de încredere a piesei se află pe aceeași dreaptă, dreapta indicată este acceptată. Când o ajustare de încredere se află pe altă dreaptă, operația este refuzată cu un mesaj care numește axa ajustată proprie a piesei și vă cere să aliniați piesa, iar dreapta indicată nu este niciodată înlocuită fără avertisment. O piesă fără o revoluție de încredere (o formă liberă) preia prima dreaptă indicată. La o piesă care este o formă de revoluție cu câteva elemente la capăt, de exemplu planul de capăt înclinat, filtrul de verificare tolerează minoritatea de fețe ale suprafeței care nu concordă. Bila are capacitatea de a ajunge în văile unei piese cu lobi, iar verificarea volumului măturat de bilă demonstrează în continuare fiecare mișcare emisă față de fiecare fațetă. Celelalte tipuri de operații rotative refuză în continuare o piesă care nu are o formă de revoluție.

**Keep the cut off the tool's tip.** La vârf, o freză sferică se rotește cu o viteză de așchiere aproape nulă, așa că freacă în loc să așchieze. Acest rând din fila Passes mută așchierea în afara axei sculei, printr-una dintre două metode care fac același lucru. Alegeți una din lista derulantă; sub ea apar numai rândurile acelei metode, cu o linie care spune ce face pe mașină:

- **Off** (implicit): scula stă deasupra axei și așchiază pe linia ei centrală.
- **Tilt the tool**: rândurile **Tool lead angle**, **Side tilt angle** și **Max tilt**. Scula se înclină față de radială cu unghiurile date; **Max tilt** este conul pe care îl poate deschide înclinarea și nu limitează nimic altceva. Pe o mașină cu două axe rotative, ambele se mișcă pentru a menține înclinarea. Pe o mașină cu o singură axă rotativă (masa mașinii cu 4 axe), unghiul de lead rotește scula în jurul acelei axe rotative, înclinând-o spre partea în care fiecare trecere se rotește în jurul axei; o trecere care merge de-a lungul axei sau care se rotește în ambele sensuri (un ghidaj în formă de S) este refuzată la generare, cu un mesaj care o numește, la fel și o înclinare laterală, care înclină scula spre axa rotativă. Pe o mașină de frezare-strunjire a cărei singură axă rotativă este axa C a arborelui principal, valoarea C scrisă în program ține scula antrenată în poziția sa radială, astfel încât orice înclinare este refuzată la generare, cu un mesaj care o numește. Scula ia poziția înclinată a trecerii în aer, deasupra piesei, și execută pătrunderea păstrând această poziție.
- **Shift the tool**: rândul **Lateral shift**. Scula rămâne verticală, pe radială, iar bila stă la acea distanță lângă axă, astfel încât așchierea se face cu partea ei laterală, nu cu vârful: o valoare pozitivă înseamnă în față (-Y mașină, pe o axă A în jurul lui +X), o valoare negativă în spate. Înălțimile rămân componenta radială. O deplasare necesită o axă indicată (cea proprie a operației sau axa rotativă a mașinii); cu o axă ajustată este refuzată, deoarece o axă ajustată nu are față sau spate. O deplasare prea mare pentru ca bila să aibă capacitatea de a ajunge la piesă este refuzată printr-un mesaj care o numește.

Schimbarea metodei din lista derulantă nu modifică nicio valoare: vechea metodă rămâne în program până când setați o valoare a celei noi, și atunci este pusă deoparte. **Off** setează ambele metode la 0; cât timp pagina rămâne pe operație, alegerea din nou a unei metode îi readuce valorile. Un proiect care declară atât o înclinare, cât și o deplasare (salvat înainte ca ele să se excludă reciproc sau setat prin MCP) afișează alegerea ca necesitând o corecție, cu rândurile ambelor metode deschise, iar generarea îl refuză: "Rotary Flow: lead/side tilt and shift both set; pick one" (sunt setate atât unghiul de lead sau înclinarea laterală, cât și deplasarea; alegeți una). Setați una dintre ele la 0 sau alegeți metoda pe care o păstrați.

**Scula.** O freză sferică, o freză-deget plată sau o freză toroidală. Ultimele două urmează trecerile de curgere ale bilei: fiecare punct este deplasat spre exterior de-a lungul axei sculei până când freza reală se sprijină pe piesă. Pe o față a suprafeței plană, scula stă perpendiculară pe zona plană, ca în orientarea bilei, și o traversează într-o singură mișcare.

> Un program cu o freză-deget plată sau cu o sculă toroidală **nu poate fi încă post-procesat**. Verificarea găsește o supraașchiere făcută de freza reală, dar nu măsoară materialul de semifabricat pe care freza îl lasă, de aceea post-procesarea este refuzată. Folosiți o freză sferică pentru o piesă pentru care doriți să faceți așchierea.

Cu aceste două scule, operația refuză următoarele și numește în mesaj elementul refuzat:

- un adaos de prelucrare de lăsat;
- o adâncime de așchiere;
- un lead al trecerii: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (un lead al trecerii, ale cărui mișcări sunt planificate și demonstrate pentru o bilă, nu este încă demonstrat pentru o sculă plată sau o freză toroidală - setați lead-ul trecerii la none);
- un unghi de lead sau de lag;
- o deplasare laterală;
- stilurile de legătură **Spiral** și **Spiral lap** (folosiți **Lift**).

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Raza înălțimii de lucru sigure | 25 deasupra părții superioare a semifabricatului, citită ca rază a centrului bilei față de axă; este afișată ca un [cilindru](#height-cylinders-of-the-rotary-kinds) |
| Înălțimi | Raza de retragere | dezactivată: legăturile la raza pentru înălțimea de lucru sigură |
| Treceri | Axa de rotație | urmează mașina |
| Treceri | Feriți așchierea de vârful sculei | Off: bila stă deasupra axei |
| Treceri | Adaos de prelucrare de lăsat | 0: bila urmează piesa |
| Treceri | Adâncime de așchiere (radială) | O singură trecere: întreaga adâncime într-un singur nivel (consultați [Adâncimea de așchiere în Rotary Flow](#stepdown-on-rotary-flow)) |
| Treceri | Număr maxim de treceri | Fără limită; afișat după ce este setată o adâncime de așchiere |
| Treceri | Pas lateral | Auto: după legea crestei; o valoare indicată este distanța dintre treceri la raza cea mai exterioară a benzii |
| Treceri | Stil de legătură | Lift |
| Treceri | Lead / înclinare laterală / înclinare maximă (Tilt) | 0 / 0 / 90 |
| Treceri | Deplasare laterală (Shift) | 0 |
| Treceri | Înălțimea crestei | 0.05: înălțimea de creastă admisă între treceri |
| Apropiere / Îndepărtare | Lead tangențial | dezactivat: pătrunderea radială pe fiecare trecere și ridicarea radială de pe ea; activat, o rază în mm (2 la activare) |
| Avansuri | Avans / Avans de pătrundere / Frezare în sensul avansului | 1200 / 300 / activat |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Stock to leave la tipurile cu bilă pe axa rotativă

**Stock to leave** din fila Passes (mm, implicit 0) lasă material pe piesă pentru o trecere ulterioară. Funcționează la fel în Rotary Flow, Rotary Guided și Rotary Parallel. Centrul bilei stă cu atât mai departe de piesă, de-a lungul normalei la suprafață: operația planifică pe piesă o bilă cu raza `r + stock to leave`. Opririle la capătul abrupt, opririle la capătul subțire și protecțiile pentru volumul măturat de bilă sunt calculate pentru acea bilă mai mare, astfel încât fiecare mișcare păstrează adaosul de prelucrare. Programul NC indică în continuare vârful bilei reale.

- Folosiți-l pentru degroșare sau semifinisare cu o bilă mare, apoi executați finisarea cu același tip și cu o bilă mai mică, la 0.
- Verify evaluează programul în raport cu piesa mărită cu adaosul de prelucrare. Adaosul de prelucrare nu este raportat ca material rămas. O bilă care intră în adaosul de prelucrare produce o supraașchiere. Creasta dintre treceri este măsurată pentru bila reală pe suprafața mărită, astfel încât creasta este cea pe care o lasă bila reală.
- Limita pasului lateral este cea a bilei reale. Un pas lateral prea mare pentru bila reală la 0 este refuzat și cu un adaos de prelucrare.
- 0 produce același program ca înainte, iar fișierul de proiect nu scrie cheia.
- O valoare negativă este refuzată când o aplicați sau când deschideți fișierul. O valoare atât de mare încât bila mărită nu are o dimensiune finită este refuzată la generare.
- Notele indică adaosul de prelucrare.
- Razele pentru înălțimea de lucru sigură și pentru retragere sunt raze ale centrului bilei, deci nu se modifică. În Rotary Parallel ele sunt raze ale vârfului: deplasările rapide și legăturile stau atunci mai departe spre exterior cu adaosul de prelucrare.
- În Rotary Parallel, o bandă radială indicată delimitează așchierea: trecerile rămân între valorile Top R și Bottom R indicate, cu tot cu adaosul de prelucrare. Dacă o trecere nu poate rămâne în bandă, operația este refuzată, iar mișcarea este numită. În Rotary Guided banda este exprimată în raze ale centrului bilei, deci adaosul de prelucrare nu o modifică.
- Următoarea operație este evaluată în raport cu semifabricatul declarat, nu cu semifabricatul lăsat de trecerea cu adaos de prelucrare. Acest lucru este sigur, dar următoarea operație poate raporta o legătură sau o portsculă în material de semifabricat care a fost deja îndepărtat.

<a id="stepdown-on-rotary-flow"></a>

### Adâncimea de așchiere în Rotary Flow

**Stepdown (radial)** din fila Passes (mm, implicit gol) execută degroșarea benzii în niveluri, cu același model de curgere care o finisează. Fiecare nivel este modelul de finisare, ținut în afara unui cilindru în jurul axei de rotație:

- Cilindrul primului nivel este cu o adâncime de așchiere în interiorul razei exterioare a semifabricatului din amplasare. Fiecare nivel următor se ține cu încă o adâncime de așchiere mai în interior. Ultimul nivel este chiar modelul de finisare, la valoarea **Stock to leave** proprie a operației (sau pe piesă, când aceasta este 0).
- Acolo unde piesa se află în interiorul cilindrului unui nivel, acel nivel urmează cilindrul. Acolo unde piesa iese în afara lui, nivelul urmează piesa. Astfel, în nicio secțiune, niciun nivel nu face o așchiere mai mare de o adâncime de așchiere sub nivelul de deasupra, măsurată radial. Acest lucru este valabil atât într-un canal prea îngust pentru nivelurile superioare, cât și pe diametrul deschis.
- Fiecare nivel este verificat față de piesa mărită cu adaosul Stock to leave, după aceeași regulă ca la Stock to leave. Verify îndepărtează semifabricatul mișcare cu mișcare, astfel încât coada și portscula fiecărui nivel sunt verificate față de semifabricatul lăsat de nivelurile dinaintea lui.
- **Așchierea în gol este omisă.** O mișcare în care întreaga sculă rămâne în afara semifabricatului nu este executată cu avans. Nici o mișcare a cărei așchiere a fost deja făcută de un nivel de deasupra nu mai este executată cu avans. Cu stilul de legătură **Lift**, trecerea este executată pe porțiunile care au într-adevăr așchiere. Între două porțiuni, scula face o retragere la cilindrul de legătură, face divizarea și apoi pătrunderea, ca între două treceri. Un nivel care nu are nicio așchiere este eliminat.
  - Semifabricatul este citit în jurul axei, poziție cu poziție: o bară în trepte, sau o bară în care o degroșare anterioară a lăsat un canal sau o suprafață plană, este citită așa cum este, nu ca cilindrul care o înconjoară. Fiecare fațetă a caroiajului semifabricatului contează la colțul ei cel mai exterior, deoarece caroiajul unei bare rotunde este un poligon de coarde, iar bara reală ajunge până la colțuri. Astfel, fețele plane ale unui semifabricat dreptunghiular sau hexagonal contează la nivelul colțurilor lor, pe toată lățimea lor.
  - Testul citește întreaga sculă de-a lungul mișcării: bila, canalele elicoidale, coada și portscula (așa cum le definește biblioteca de scule; nimic deasupra portsculei). Cu un lead sau o înclinare laterală, scula se înclină față de direcția radială, iar o mișcare peste o treaptă joasă poate totuși să ducă canalele elicoidale sau coada într-o treaptă înaltă de lângă ea. O astfel de mișcare are așchiere și este executată.
  - Fără lead și fără înclinare laterală, o mișcare aparține deja nivelului de deasupra atunci când ambele ei centre ale bilei sunt în afara cilindrului acelui nivel. Cu un lead sau o înclinare laterală, poziția sculei depinde de direcția de deplasare, astfel că o mișcare contează ca fiind a nivelului de deasupra numai atunci când un nivel de deasupra a făcut exact aceeași mișcare: aceleași vârfuri și aceleași poziții ale sculei.
  - Caroiajul semifabricatului trebuie să fie închis. Dacă nu este, adâncimea de așchiere citește cilindrul din jurul lui, iar Notes precizează acest lucru.
  - Ceea ce au îndepărtat operațiile de frezare anterioare din aceeași amplasare este, de asemenea, așchiere în gol: o degroșare indexată (3+2), o degroșare pe masă rotativă sau una în 3 axe, cu o freză-deget monobloc, o freză toroidală sau o freză sferică. Notes precizează câte operații au fost citite. Contează numai așchierea pe care acele scule o fac sigur, cu câteva sutimi de milimetru în interiorul traseelor lor. În caz de dubiu, mișcarea este considerată cu așchiere și este executată.
  - O sculă este citită după valorile ei numerice (diametru, rază la colț, lungimea canalelor elicoidale), nu după o formă desenată a sculei.
  - Ciclurile de găurire, strunjirea, sculele cu plăcuțe amovibile, operațiile suprimate, membrii unui folder de tip model și traseele cu compensare în comanda CNC nu sunt citite. Nici o operație care nu este încă generată nu este citită. O adâncime de așchiere dintr-un folder de tip model nu citește nicio operație anterioară.
  - Nu se citește nimic atunci când programul permite comenzii CNC să netezească sau să racordeze traseul: **Smoothing** activat în opțiunile post-procesorului pentru amplasarea activă sau pentru amplasarea în care se află operația cu adâncime de așchiere (indiferent de tipul operației anterioare); Fanuc cu AI contour control; LinuxCNC cu modul de urmărire a traseului G64 P (implicit la acesta); Tormach PathPilot, Mach3, Mach4 și TinyG, ale căror antete scriu întotdeauna G64; un fișier script de post-procesor, sau un post-procesor care nu este numit aici, sau o copie editată a unui post-procesor livrat. Folosiți LinuxCNC cu modul de urmărire a traseului G61, sau un post-procesor care nu scrie niciun cuvânt de racordare, pentru ca adâncimea de așchiere să citească așchierile anterioare.
  - Un post-procesor sau opțiuni ale post-procesorului alese abia la post-procesare (un `cam.post` dintr-un script, sau `--cps` și `--post-option` în linia de comandă) sunt verificate în acel moment. Dacă acestea racordează traseul, iar adâncimea de așchiere a citit așchieri anterioare, post-procesarea este refuzată, iar mesajul numește adâncimea de așchiere. Selectați acel post-procesor și acele opțiuni pentru amplasare și generați din nou adâncimea de așchiere: atunci ea execută și acea așchiere în gol.
  - Nicio așchiere făcută înaintea unui palpator care setează un work offset nu este citită: palpatorul mută sistemul de coordonate. Un palpator suprimat nu este post-procesat și nu mută nimic.
  - Valorile de offset pentru lungimea și uzura sculei, precum și netezirea pe care comanda CNC o aplică prin propriile setări, sunt considerate ca fiind stabilite de operator, ca pentru orice altă operație. Pe o comandă CNC care netezește implicit (de exemplu, un Haas cu G187 activ implicit, sau un Fanuc al cărui AI contour control este activat printr-un parametru), dezactivați această funcție sau nu folosiți o adâncime de așchiere după operații anterioare.
  - Așchierea în gol aflată mai adânc decât capacitatea de a ajunge a canalelor elicoidale ale bilei nu este omisă.
  - Atunci când o operație anterioară se modifică, își schimbă locul în program sau este suprimată, sau când se schimbă post-procesorul, opțiunile lui sau **Smoothing**, adâncimea de așchiere devine neactualizată: generați-o din nou.
  - Dacă operațiile anterioare nu au lăsat nimic pentru așchiere, adâncimea de așchiere este planificată ca și cum ele nu ar fi făcut nicio așchiere, iar Notes precizează acest lucru.
- Cilindrii de legătură și de înălțime de lucru sigură sunt ridicați, acolo unde este necesar, astfel încât bila să treacă liber de semifabricat. Notes precizează când se întâmplă acest lucru.
- **Max passes** limitează numărul de niveluri. Un semifabricat care necesită mai multe niveluri este refuzat; așchierea nu se face niciodată în mai puține. Se poate seta numai împreună cu o adâncime de așchiere: revenirea de la adâncimea de așchiere la o singură trecere îl șterge.
- Notes indică adâncimea de așchiere, nivelurile și cilindrii lor, mișcările omise pe fiecare nivel și orice nivel eliminat.
- Câmpul gol produce același program ca înainte, iar fișierul de proiect nu scrie cheile. Prin MCP, setați `stepdown` și `max_passes` în `params` din `add_operation` sau `edit_operation`.
- **Cu un stil de legătură în spirală**, fiecare nivel este întreaga spirală, menținută în afara cilindrului nivelului, iar scula nu se ridică în interiorul unui nivel. Ultimul nivel este chiar spirala de finisare. Între două niveluri, scula iese la cilindrul de înălțime de lucru sigură, face divizarea și apoi pătrunderea cu avansul de pătrundere.
  - Așchierea în gol este omisă numai înainte de prima așchiere a unui nivel și după ultima lui așchiere. Între ele, scula rămâne jos, cu avansul de așchiere, și acolo unde nivelul de deasupra a finalizat deja suprafața. Notes indică pentru fiecare nivel câte mișcări, și câți milimetri, sunt parcurși cu avans fără să mai existe semifabricat.
  - **Lift** omite acea așchiere în gol, dar face o retragere și o pătrundere la fiecare întrerupere. Pe o bară rotundă dintr-un semifabricat rotund este puțin sau nimic de omis, iar spirala este programul mai scurt. Pe o piesă ovală sau cu o suprafață plană, într-un semifabricat rotund, nivelurile adânci au așchiere numai pe o parte din fiecare rotație, iar spirala parcurge cu avans și restul.
  - Fiecare nivel rotește axa rotativă în același sens, astfel încât unghiul axei crește continuu de la un nivel la altul.
  - Acolo unde spirala coboară radial de-a lungul unui perete, ca într-un canal inelar, fiecare nivel coboară mai adânc decât cel de deasupra în același loc, iar o bilă aflată mai adânc acoperă un unghi mai larg. Acolo, partea laterală a bilei poate întâlni mai mult de o adâncime de așchiere de semifabricat, într-o fâșie subțire de-a lungul peretelui, iar miezul ei ceva mai mult. La un canal de 3 mm, cu așchiere făcută cu o bilă de 2.5 mm la o adâncime de așchiere de 1 mm, am măsurat până la 1.06 mm la miez și 2.56 mm în lateral cu **Spiral**, respectiv 1.13 mm și 2.68 mm cu **Spiral lap**. Fiecare nivel care coboară astfel dă un avertisment: operația afișează **Review**, pagina ei și lista Issues numesc nivelul, iar post-procesarea nu este blocată. Avertismentul citește numai traseul sculei, nu și semifabricatul de lângă coborâre, așa că este prudent: poate numi un nivel a cărui parte laterală rămâne în limita unei adâncimi de așchiere. Folosiți **Lift** acolo unde această încărcare contează: trecerile lui nu coboară astfel.
- O adâncime de așchiere necesită semifabricatul amplasării. O adâncime de așchiere care nu este mai mare decât 0, o valoare Max passes sub 1 sau o valoare Max passes fără adâncime de așchiere este refuzată când o aplicați sau când deschideți fișierul.

**Limitele adâncimii de așchiere.**

- Nivelurile fac așchiere numai în bandă. Semifabricatul de lângă o bandă care nu înconjoară întreaga piesă rămâne la înălțimea completă. Coada sau portscula unui nivel adânc poate atinge acel perete. Verify raportează atunci o lovire cu coada sau cu portscula și blochează post-procesarea. Folosiți o bandă care acoperă semifabricatul, un canal elicoidal mai lung sau faceți mai întâi o degroșare a restului.
- Adâncimea de așchiere limitează adâncimea radială a fiecărui nivel. Pe un perete înclinat transversal pe trecere, bila face așchiere și lateral, ca la orice trecere de finisare. Sarcina de așchiere nu este verificată.
- Un lead sau o înclinare laterală pe care trecerea de finisare nu o poate dovedi ca sigură este refuzată la fiecare nivel, cu un mesaj care o numește.

**Link style.** **Lift**, opțiunea implicită, retrage fiecare trecere pe cilindrul de legătură și face pasul lateral. **Spiral** menține scula în așchiere. Pe o bandă completă, în care ambele muchii sunt bucle închise care se întâlnesc în limita pasului lateral, banda este o singură spirală continuă: intră pe prima muchie, se rotește într-un singur sens, avansează cu un pas lateral la fiecare rotație și iese pe a doua muchie. Nu există nicio îmbinare, nicio mișcare de legătură și nicio înfășurare pe drumul cel lung de jur împrejur, deci nu rămâne nicio fâșie netăiată la o îmbinare. Pe o pereche deschisă, **Spiral** traversează în rampă suprafața benzii cu câte un pas lateral la fiecare tur; acolo unde suprafața nu poate dovedi că traversarea este sigură, se folosește saltul **Lift**. **Spiral lap** păstrează acest model cu tur și rampă, și pe o bandă completă. Când banda se rotește pe o axă C cu cursă limitată, ambele stiluri în spirală sunt refuzate, iar mesajul le numește: ele nu au nicio legătură cu retragere la care să poată derula axa C. Folosiți acolo **Lift** sau o mașină a cărei axă C se rotește fără limită.

**Tangential lead.** Fila Lead in / Lead out are același lead ca la Rotary Guided. Cu lead-ul activat, scula nu mai face o pătrundere dreaptă în jos la începutul fiecărei treceri și nici nu se ridică drept de la capătul ei, acolo unde acele urme ar rămâne pe banda finisată. Ea intră pe un semicerc cu raza indicată, care întâlnește trecerea mișcându-se în lungul ei, și iese pe semicercul în oglindă. Cercul se află în planul format de trecere și de direcția radială dinspre axă, iar scula își păstrează orientarea pe tot parcursul lui: masa rotativă nu se rotește în timpul unui lead. Cu un unghi lead sau lag ori cu o deplasare laterală, lead-ul păstrează și această orientare. Un lead este folosit oriunde scula se ridică: pe prima trecere, între treceri cu legătura **Lift**, între benzi și la ieșirea de pe ultima trecere. O legătură **Spiral** care rămâne în așchiere nu primește lead: spirala primește o singură mișcare de apropiere la intrare și o singură mișcare de îndepărtare la ieșire. Acolo unde o legătură **Spiral** revine la saltul **Lift**, acel salt primește lead-ul. Fiecare lead este verificat înainte de a fi scris, ca la Rotary Guided: trebuie să rămână sub raza de retragere (sau sub raza înălțimii de lucru sigure) și nicio parte a sculei - bila, canalul elicoidal, coada și portscula, fiecare la diametrul propriu și cu capătul plat propriu - nu poate atinge piesa nicăieri pe parcursul pătrunderii sau al ridicării, al semicercului ori al rotirii în aer a unei scule înclinate. Lead-urile sunt verificate față de model, nu față de semifabricat. Un lead care nu trece verificarea este omis: acea trecere își păstrează pătrunderea sau ridicarea, iar notele numesc trecerea (pass 3 of band 1) și motivul. Ultima notă numără lead-urile scrise. O rază care nu este mai mare decât 0 este refuzată, iar mesajul o numește. Lead-ul nu poate fi încă combinat cu o **Stepdown** (adâncime de așchiere) sau cu un **Stock to leave** (adaos de prelucrare) mai mare decât 0: fiecare este refuzată printr-un mesaj care o numește ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), deoarece lead-ul unui nivel nu este încă verificat față de semifabricatul lăsat de nivelul de deasupra, iar un lead cu adaos de prelucrare nu este încă dovedit de la un capăt la altul în cadrul operației. Dezactivați lead-ul pentru acele treceri.

**Refuzuri frecvente:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (este necesar cel puțin un chain de ghidare selectat: o muchie elicoidală pentru o rotație completă sau cele două muchii care mărginesc banda); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (benzile dintre chain-uri avansează în sensuri opuse: selectați chain-urile de ghidare în ordinea benzilor de-a lungul suprafeței); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (înălțimea de lucru sigură este citită ca rază a centrului bilei în jurul axei indicate: măriți-o); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (este necesară o freză sferică, o freză-deget plată sau o freză toroidală); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (nu este încă demonstrat pentru o sculă plată sau toroidală); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (o sculă plată sau toroidală pe o piesă care se rotește în jurul lui Y, unde o rotire a sculei ar face ca `B` să treacă peste 180 de grade); "Rotary Flow: a stepdown needs the setup's stock ..." (o adâncime de așchiere necesită semifabricatul din amplasare); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (sunt necesare mai multe niveluri decât permite numărul maxim de treceri: măriți numărul maxim de treceri sau adâncimea de așchiere); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limitează nivelurile adâncimii de așchiere: stabiliți stepdown sau goliți max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (un nivel nu poate ține aici spirala în afara fundului său, deoarece curba traversează axa de rotație: folosiți stilul de legătură Lift sau lăsați goală adâncimea de așchiere).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Exemple**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Vedere a trecerilor care parcurg lungimea unei bare strunjite, fiecare curbată la fel ca muchia de ghidare selectată care o conduce.](../../../operation-paths.svg#RotaryGuided)

**Pentru:** finisarea unei piese răsucite sau canelate pe o masă rotativă continuă cu 4 axe, cum ar fi un semifabricat de burghiu elicoidal, o bară răsucită sau un șurub al cărui pas al elicei se schimbă, cu treceri care parcurg lungimea piesei. Fiecare trecere urmează răsucirea ghidajelor selectate, astfel încât scula așchiază de-a lungul canalelor elicoidale, nu transversal pe ele. Alegeți-o când trecerile drepte din Rotary Parallel traversează răsucirea sub un unghi nefavorabil sau când răsucirea își schimbă sensul de-a lungul piesei.

**Selecții:** unul sau mai multe chain-uri de muchii în fila Geometry: ghidajele. Un ghidaj este o muchie care se întinde de-a lungul piesei, într-un singur sens de-a lungul axei, în direcția în care merg trecerile: o muchie de canal elicoidal, o cută sau o îmbinare de-a lungul barei. Nu selectați o buclă de capăt sau o margine care înconjoară piesa. Rotary Flow le folosește ca laturi ale benzii sale, dar ele nu pot fi ghidaje: o astfel de buclă sau margine își inversează sensul de-a lungul axei, iar Rotary Guided o refuză și o numește în mesaj. Prima linie a grupului Selection din fila Geometry spune acest lucru, iar indicația afișată la trecerea cu mouse-ul dă regula completă.

Chain-urile care au un capăt comun se unesc într-un singur ghidaj, iar fila Geometry le numește **Guide 1**, **Guide 2** și așa mai departe: Ctrl+click (Cmd+click pe macOS) adaugă următoarea porțiune a unei îmbinări. O față a suprafeței sau un punct sunt refuzate. O îmbinare tangentă a unui model STEP (unde o racordare întâlnește un perete) poate fi selectată numai când modelul are tabelul său de fețe B-rep. Dacă îmbinarea nu se iluminează, importați din nou modelul.

**Ghidajele conduc; ele nu delimitează.** Spre deosebire de Rotary Flow, ghidajele nu marchează muchiile zonei. Trecerile acoperă întreaga piesă de jur împrejur și de la un capăt la altul de-a lungul axei. Între două ghidaje, răsucirea fiecărei treceri face tranziția de la un ghidaj la următorul. Pentru a prelucra numai o parte din lungime, indicați un **Axial window**.

- Fiecare trecere merge într-un singur sens de-a lungul axei și așchiază în același mod, în sensul avansului (sau prin frezare contra avansului). Între treceri, scula se ridică la raza de retragere (sau la raza înălțimii de lucru sigure) și revine la partea de început.
- Unde răsucirea își schimbă sensul, trecerile o urmează, iar axa A își inversează acolo sensul; notele spun la care poziție.
- Un ghidaj care își inversează sensul de-a lungul axei (o buclă de capăt, de exemplu) este refuzat, iar mesajul îl numește: o trecere nu îl poate urma de la un capăt la altul. Un ghidaj mai scurt decât un diametru al bilei de-a lungul axei (o margine de capăt perpendiculară pe axă nu are nicio întindere de-a lungul ei) este și el refuzat. Ambele refuzuri spun ce să selectați în loc.

**Rotation axis.** Ca la Rotary Flow: axa indicată de operația însăși, altfel axa rotativă a mașinii prin work offset, altfel axa ajustată la model. Un **Lateral shift** necesită o axă indicată.

**Keep the cut off the tool's tip.** Același rând ca în [Rotary Flow](#rotary-flow), cu **Tilt the tool** ținut dezactivat: acest tip nu are încă o înclinare a sculei, iar un unghi de lead sau o înclinare laterală declarată de un proiect este refuzată la generare (alegerea afișează atunci Tilt, cu rândurile deschise, astfel încât să poată fi setate la 0). **Shift the tool** deschide **Lateral shift**.

**Do not touch.** În fila Geometry, sub **Boundary**, alegeți **Pick protected**, selectați fețele suprafețelor sau chain-urile de muchii de care scula trebuie să stea departe (o față a suprafeței finisată, o față a suprafeței folosită ca punct de referință, capătul prins), alegeți **Done**, stabiliți **Clearance** și apăsați **Apply**. O trecere care ar aduce bila, canalele elicoidale sau coada mai aproape de un element protejat decât distanța de siguranță se oprește înaintea lui, se ridică la raza de retragere și reîncepe după el. Notele numesc fiecare element protejat și câte porțiuni s-au oprit la el. Este verificată și legătura peste element: dacă raza de retragere este atât de mică încât ridicarea, deplasarea transversală sau pătrunderea ajunge mai aproape decât distanța de siguranță, operația este refuzată cu mesajul "raise the retract" (măriți retragerea); măriți **Retract** (și **Clearance**) sau micșorați distanța de siguranță. Apoi fiecare mișcare este verificată față de elementele protejate cu întreaga sculă, inclusiv portscula; o mișcare care este în continuare prea aproape este refuzată, iar mesajul o numește, și nu poate fi post-procesată. Axa de rotație și ghidajele citesc în continuare întregul model. Cu un **Stock to leave**, scula stă departe de un element protejat la o distanță egală cu distanța de siguranță plus adaosul de prelucrare lăsat pe piesă, ca la celelalte tipuri. Rotary Parallel funcționează în același fel.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Raza înălțimii de lucru sigure | 25 deasupra părții superioare a semifabricatului, citită ca rază a centrului bilei față de axă; este afișată ca un [cilindru](#height-cylinders-of-the-rotary-kinds) |
| Înălțimi | Raza de retragere | dezactivată: legăturile la raza pentru înălțimea de lucru sigură |
| Treceri | Axa de rotație | urmează mașina |
| Treceri | Feriți așchierea de vârful sculei | Off; Shift the tool deschide **Lateral shift** (0). Tilt the tool nu poate fi ales: acest tip nu are încă o înclinare a sculei |
| Treceri | Adaos de prelucrare de lăsat | 0: bila urmează piesa (ca la [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Treceri | Adâncime de așchiere (radială) | O singură trecere: toată adâncimea într-un singur nivel (vedeți [adâncimea de așchiere la Rotary Guided](#stepdown-on-rotary-guided)) |
| Treceri | Număr maxim de treceri | Fără limită; afișat după ce este setată o adâncime de așchiere |
| Treceri | Pas lateral | Auto: după legea crestei; o valoare indicată este cea mai mare distanță dintre centrele bilei la trecerile vecine, în fiecare poziție (trecerile sunt spațiate inegal) |
| Treceri | Înălțimea crestei | 0.05: înălțimea de creastă admisă între treceri |
| Treceri | Axial window | dezactivat: întreaga piesă de-a lungul axei; de la și până la, în mm de-a lungul axei, de la originea work offset |
| Apropiere / Îndepărtare | Lead tangențial | dezactivat: pătrunderea radială pe fiecare trecere și ridicarea radială de pe ea; activat, o rază în mm (2 la activare) |
| Avansuri | Avans / Avans de pătrundere / Frezare în sensul avansului | 1200 / 300 / activat |

**Scula.** O freză sferică, o freză-deget plată sau o freză toroidală. Freza-deget plată și freza toroidală urmează trecerile bilei, fiecare punct fiind deplasat spre exterior de-a lungul radialei sale până când freza reală (suprafața sa frontală plană, muchia circulară sau raza de colț) se sprijină pe piesă. Fiecare mișcare între două astfel de puncte este verificată cu freza reală și împărțită în porțiuni mai scurte acolo unde este necesar. Unde o trecere traversează o zonă plană cu axa rotativă ținută fixă, porțiunile aflate pe aceeași dreaptă sunt unite din nou, astfel încât trecerea rămâne o singură mișcare lungă. O freză toroidală a cărei lungime a canalului elicoidal este mai mică decât raza de colț este refuzată, iar mesajul o numește: verificarea nu poate citi colțul unei astfel de scule pe o trecere care se rotește.

> Un program cu o freză-deget plată sau cu o sculă toroidală **nu poate fi încă post-procesat**. Verificarea găsește o supraașchiere făcută de freza reală, dar nu măsoară materialul de semifabricat pe care freza îl lasă, de aceea post-procesarea este refuzată. Folosiți o freză sferică pentru o piesă pentru care doriți să faceți așchierea.

Cu o freză-deget plată sau o sculă de tip freză toroidală, operația refuză următoarele, cu un mesaj care numește elementul refuzat:

- o deplasare laterală;
- un adaos de prelucrare de lăsat;
- o adâncime de așchiere sau un număr maxim de treceri (max passes);
- lead-ul tangențial;
- elementele **Do not touch**;
- semifabricat care continuă dincolo de un capăt al modelului, cu excepția cazului în care fereastra axială se oprește înainte de acel capăt, la o distanță de cel puțin diametrul sculei plus toleranța;
- un unghi de înclinare lead sau de înclinare laterală (refuzat pentru orice sculă la acest tip).

Scula stă pe radiala care pornește din axă. Înclinarea lead și înclinarea laterală nu sunt încă disponibile pentru acest tip; un proiect care le specifică este refuzat, cu un mesaj care le numește, iar fila Passes afișează atunci cele două unghiuri, ca să le puteți seta la 0.

**Lead tangențial.** Cu lead-ul activat, scula nu mai face o pătrundere drept în jos pe începutul fiecărei treceri și nu se mai ridică drept de pe capătul ei, unde aceste urme ar rămâne pe suprafața finisată. Ea intră pe un semicerc cu raza indicată, care întâlnește trecerea deplasându-se în lungul ei, și iese pe semicercul în oglindă. Cercul se află în planul format de trecere și de radiala care pornește din axă, deci se ridică de pe piesă la fel ca pătrunderea, iar scula își păstrează orientarea pe tot parcursul lui: axa rotativă nu se rotește în timpul unui lead. Un lead se folosește oriunde scula se ridică: la intrarea în prima trecere, între treceri, unde o porțiune de așchiere în gol întrerupe o trecere și la ieșirea din ultima trecere. Fiecare lead este verificat înainte de a fi scris: trebuie să rămână sub raza de retragere (sau sub raza înălțimii de lucru sigure) și nicio parte a sculei - sfera, canalul elicoidal, coada și portscula, fiecare la diametrul propriu și cu capătul plat propriu, mărite pe toate părțile cu eventualul adaos de semifabricat de lăsat (inclusiv la capătul plat) - nu are voie să atingă piesa nicăieri de-a lungul pătrunderii sau al ridicării, al semicercului ori al rotirii în aer a unei scule înclinate. Lead-urile sunt verificate față de model, nu față de semifabricat: un lead într-un gol care este încă semifabricat trece prin el cu avans, așa cum ar face pătrunderea. Un lead care nu trece verificarea este omis: trecerea respectivă își păstrează pătrunderea sau ridicarea, iar notele numesc trecerea și motivul. Ultima notă numără lead-urile scrise. O rază care nu este mai mare decât 0 este refuzată, cu un mesaj care o numește.

<a id="stepdown-on-rotary-guided"></a>

### Adâncimea de așchiere la Rotary Guided

**Stepdown (radial)** din fila Passes (mm, necompletat în mod implicit) execută degroșarea piesei pe niveluri, cu aceleași treceri ghidate care execută și finisarea ei. Nivelurile urmează regula din [Adâncimea de așchiere la Rotary Flow](#stepdown-on-rotary-flow):

- Primul nivel ține trecerile în afara unui cilindru aflat cu o adâncime de așchiere în interiorul razei exterioare a semifabricatului din amplasare; fiecare nivel următor le ține cu încă o adâncime de așchiere mai spre interior. Ultimul nivel este chiar trecerea de finisare, la valoarea **Stock to leave** a operației (sau pe piesă, când aceasta este 0). Astfel, la niciun nivel așchierea nu coboară cu mai mult de o adâncime de așchiere sub nivelul de deasupra, măsurat radial.
- **Zonele de așchiere în gol sunt sărite.** O porțiune de trecere aflată în afara semifabricatului sau pe care nivelul de deasupra a așchiat-o deja nu este parcursă cu avans. Fiecare trecere este executată pe intervalele în care are loc așchierea semifabricatului. Între două intervale, scula efectuează retragerea de-a lungul radialei până la cilindrul de legătură, face divizarea și efectuează pătrunderea de-a lungul radialei următoare, ca între două treceri. Un nivel la care nu are loc nicio așchiere este eliminat, iar notele precizează acest lucru. Această versiune consideră semifabricatul drept cilindrul din jurul semifabricatului din amplasare, nu semifabricatul din care operațiile anterioare au îndepărtat material.
- Fiecare nivel este verificat față de piesa mărită cu adaosul de semifabricat de lăsat, iar întregul program este verificat din nou cu sfera reală față de piesă. Verify îndepărtează materialul din semifabricat mișcare cu mișcare, astfel încât coada și portscula de la fiecare nivel sunt verificate față de semifabricatul lăsat de nivelurile anterioare.
- **Do not touch** funcționează la fiecare nivel la fel ca la trecerea de finisare: fiecare nivel se oprește înainte de un element protejat și continuă după el, iar fiecare legătură și fiecare racordare între niveluri este verificată față de elemente. Un nivel la care elementele protejate nu lasă nimic de așchiat este eliminat, iar notele precizează acest lucru.
- Cilindrii de legătură și de înălțime de lucru sigură sunt ridicați, acolo unde este necesar, astfel încât bila să treacă liber de semifabricat. Notes precizează când se întâmplă acest lucru.
- **Max passes** limitează numărul de niveluri. Un semifabricat care necesită mai multe niveluri este refuzat; așchierea nu se face niciodată în mai puține. Se poate seta numai împreună cu o adâncime de așchiere: revenirea de la adâncimea de așchiere la o singură trecere îl șterge.
- Notes indică adâncimea de așchiere, nivelurile și cilindrii lor, precum și orice nivel eliminat.
- Câmpul gol produce același program ca înainte, iar fișierul de proiect nu scrie cheile. Prin MCP, setați `stepdown` și `max_passes` în `params` din `add_operation` sau `edit_operation`.
- O adâncime de așchiere necesită semifabricatul din amplasare și o freză sferică ce așchiază în centru: în fiecare interval se intră printr-o pătrundere pe direcția razei, în semifabricatul lăsat de nivelul de deasupra. Un **Lateral shift** funcționează cu o adâncime de așchiere; înclinarea lead și cea laterală rămân refuzate la acest tip, cu sau fără adâncime de așchiere.
- O adâncime de așchiere cu **Tangential lead** activat este refuzată, cu un mesaj care numește motivul. Un lead este verificat față de piesă, nu față de semifabricatul lăsat de nivelurile de deasupra, iar arcul său depășește începutul intervalului: dincolo de capătul piesei, acolo este semifabricat pe care niciun nivel nu l-a supus așchierii. Dezactivați lead-ul pentru nivelurile de degroșare; trecerea de finisare fără adâncime de așchiere îl poate păstra. O adâncime de așchiere care nu este mai mare decât 0, o valoare Max passes sub 1 sau o valoare Max passes fără adâncime de așchiere este refuzată când o aplicați sau când deschideți fișierul.

**Refuzuri frecvente:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided prelucrează chain-uri de muchii selectate - selectați-le în secțiunea Geometry); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (este necesară o freză sferică, o freză-deget plată sau o freză toroidală); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (lungimea canalului elicoidal al frezei toroidale este mai mică decât raza de colț - folosiți o freză toroidală al cărei canal elicoidal are capacitatea de a ajunge pe întregul colț); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (adaosul de semifabricat de lăsat nu este încă demonstrat pentru o sculă cu capăt plat sau toroidală); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (chain-ul de ghidare se întoarce de-a lungul axei, iar o trecere nu îl poate urma de la un capăt la altul; selectați o muchie care merge în lungul piesei pe direcția trecerii, nu un contur închis sau o margine de capăt); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (chain-ul de ghidare acoperă de-a lungul axei mai puțin decât un diametru al sferei; selectați o ghidare mai lungă); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (chain-urile de ghidare nu concordă într-o poziție axială; selectați ghidări care urmează același canal elicoidal sau ghidări aflate în poziții diferite); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (sfera ar traversa axa de rotație; folosiți o sferă mai mică); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (o deplasare laterală necesită o axă de rotație specificată); "Rotary Guided: a stepdown needs the setup's stock ..." (o adâncime de așchiere necesită semifabricatul din amplasare); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (se intră în fiecare interval printr-o pătrundere pe direcția razei, iar această freză sferică nu așchiază în centru); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (fiecare nivel este demonstrat față de semifabricatul rămas numai de-a lungul radialei pătrunderii; dezactivați lead-ul tangențial sau lăsați adâncimea de așchiere necompletată); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (sunt necesare mai multe niveluri decât permite max passes; măriți max passes sau adâncimea de așchiere); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes limitează nivelurile adâncimii de așchiere - setați adâncimea de așchiere sau ștergeți max_passes). Pe o mașină cu o cursă limitată a axei rotative, o trecere care se rotește dincolo de cursă este refuzată, iar post-procesarea este blocată, cu un mesaj care numește cauza.

## Degroșare cu prelucrare pe mai multe axe

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Vedere a nivelurilor de degroșare, cu axe ale sculei care se înclină lângă pereți.](../../../operation-paths.svg#MultiAxisRough)

**Pentru:** degroșarea nivel cu nivel a operației 3D Pocket, mișcare cu mișcare, cu arborele principal orientat înclinat acolo unde un perete sau un colț o cere și vertical acolo unde un fund nu cere altceva. Alegeți-o în locul 3D Pocket când coada sau portscula ar ajunge să atingă un perete adânc într-o orientare verticală.

**Selecții:** niciuna; execută degroșarea în jurul întregului model. La fel ca un [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) pe întregul model, curăță materialul până la conturul semifabricatului, inclusiv semifabricatul aflat departe de siluetă, și se extinde peste gurile deschise ale crestăturilor fără să lase o creastă de mărimea razei sculei. Celelalte piese rămân protejate de aceleași verificări.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Adâncime de așchiere | 5 |
| Treceri | Pas lateral / Adaos de semifabricat de lăsat | 3 / 0 |
| Treceri | Strategie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Treceri | Lead / înclinare laterală / înclinare maximă | 0 / 0 / 90 |
| Treceri | Evitarea coliziunilor cozii | dezactivat |
| Treceri | Toleranță | 0.05 (bugetul de verificare) |
| Apropiere / Îndepărtare | Intrare | Pătrundere |

Refuzurile sale sunt cele ale operației 3D Pocket, plus verificările de orientare de mai sus.

<a id="multi-axis-deburr"></a>

## Debavurare cu prelucrare pe mai multe axe

<!-- catalog:examples:start -->
**Exemple**

Încă nu există un exemplu în catalog.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Secțiune printr-o sculă de teșitură înclinată pe o muchie frântă, cu un flanc pe planul teșiturii.](../../../operation-paths.svg#MultiAxisDeburr)

**Pentru:** frângerea muchiilor din [Debavurare](@/guide/operations/operations-3d.md#deburr), cu axa sculei înclinată pe fiecare muchie frântă. Un flanc al conului se așază pe planul teșiturii, astfel încât muchiile la care un con vertical nu are capacitatea de a ajunge primesc aceeași frângere.

**Picks:** niciuna; ca operația de debavurare, găsește muchiile expuse ale modelului, cu aceleași filtre de muchii și aceeași mărime a teșirii muchiei. Semifabricatul trebuie să fie chiar modelul sursă. Amplasarea poate conține și alte piese. Fiecare mișcare este verificată față de ele la propria înclinare, precum și în timp ce înclinarea se schimbă. Scula nu ocolește o altă piesă: un traseu care intră într-una este totuși generat, dar verificarea îl marchează, iar post-procesorul îl refuză. Aceeași verificare rulează din nou la post-procesare, astfel încât este găsită și o piesă pe care o adăugați sau o mutați mai târziu.

O buclă închisă de muchii care este întoarsă spre sculă, cum ar fi gura unei ferestre sau marginea unui buzunar, este prelucrată prin așchiere de jur împrejur, continuu, fără întrerupere. La fiecare colț, scula se întoarce acolo unde se întâlnesc liniile de vârf ale celor două muchii (îmbinarea la onglet), nu în vârful colțului, astfel încât colțul și ambele capete ale fiecărei muchii drepte sunt teșite.

**Tool:** o freză de teșit. Un alt tip de sculă este refuzat ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (Debavurare cu prelucrare pe mai multe axe așază un flanc conic pe muchia teșită – are nevoie de o freză de teșit).

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Lățimea teșirii | 0.5 |
| Geometrie | Unghiul minim al muchiei | 40 |
| Geometrie | Muchii inaccesibile | Skip with note (sau Refuse) |
| Treceri | Modul axelor | Înclinare în 5 axe (sau axă rotativă în 4 axe, A în jurul lui X) |
| Treceri | Lead / lag / înclinare maximă | 0 / 0 / 30 |
| Treceri | Protecția cozii și a portsculei | Mereu activă |

Limita de înclinare, lead și lag sunt fiecare restricționate la intervalul de la 0 la 85 de grade, iar 0 este permis. O valoare din afara intervalului este refuzată cu un mesaj care indică numele câmpului, intervalul și valoarea, de exemplu "max_tilt_deg must be from 0 to 85 degrees (got 86)" (max_tilt_deg trebuie să fie în intervalul permis de grade). O aplecare, adică diferența dintre lead și lag, mai mare decât limita de înclinare este refuzată cu indicarea celor trei valori. MCP `list_operation_types` precizează intervalul celor trei câmpuri.

**Capacitatea de a ajunge.** Aici înclinarea maximă se măsoară față de orientarea naturală a muchiei, iar lead minus lag trebuie să rămână în limitele ei. O muchie fără o orientare liberă în limitele înclinării maxime este în afara capacității de a ajunge: **Skip with note** o lasă și teșește celelalte muchii, iar **Refuse** oprește operația. Conul, coada și portscula sunt verificate față de piesă în fiecare orientare. Când există muchii expuse, dar nicio orientare nu ajunge la vreuna dintre ele, operația este refuzată cu "no pose reaches the picked edges" (nicio orientare nu ajunge la muchiile selectate) (sau la muchiile expuse din fereastra programată). Mesajul indică înclinarea maximă, numărul de segmente din afara ei și numărul celor blocate de coadă, de portsculă sau de con, fiecare cu primul său loc. Măriți **Max tilt**, folosiți Axis5, folosiți o sculă care ajunge mai departe de portscula sa sau teșiți acele muchii într-o altă amplasare.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
