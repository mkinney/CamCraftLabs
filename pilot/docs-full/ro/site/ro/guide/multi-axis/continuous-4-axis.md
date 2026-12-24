+++
title = "4 axe continuu: operații pe axa rotativă"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow și Rotary Guided: prelucrări de finisare și degroșare pe o axă rotativă."
weight = 3
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

În prelucrarea continuă pe 4 axe, axa rotativă se rotește în timpul așchierii cu scula. În CamCraft, aceasta include cinci operații **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow și Rotary Guided. Primele trei prelucrează o formă de revoluție, cum ar fi un arbore sau un semifabricat de camă. Rotary Flow prelucrează banda dintre chain-urile de ghidare selectate; Rotary Guided execută treceri pe lungimea piesei, dirijate de chain-urile de ghidare selectate. Setările, valorile implicite și refuzurile lor sunt în referința [Operații de prelucrare pe mai multe axe](@/guide/multi-axis/operations-multiaxis.md); această pagină tratează ce nu tratează referința: cum se raportează axa la mașină, avansul, post-procesoarele și un exemplu de lucru.

## Cum este găsită axa

Pe fila Passes, **Rotation axis** declară direcția axei operației. Fără o axă a operației, CamCraft folosește linia axei rotative a mașinii montate, care trece prin work offset. Dacă niciuna nu este declarată, calculează axa potrivind-o pe caroiaj. Modelul trebuie să concorde cu axa rezultată. O nepotrivire este refuzată, iar mesajul o numește.

Plasați work offset pe linia de centru a axei rotative. Pe o masă rotativă A în jurul X, axa este orientată de-a lungul X. Litera scrisă de post-procesor provine de la mașina montată: A pe Doosan DNM, microARC 4 sau HRT210 și C pe `millturn.mch`. Verificarea mașinii la post-procesare evaluează în continuare capacitatea de a ajunge și cursa.

## Avansul la o mișcare a axei rotative

`tormach.cps` folosește avansul în timp invers (`G93`) pentru mișcările simultane cu A în jurul X. Timpul său este cel mai lung dintre doi: timpul în care scula parcurge traiectoria post-procesată la avansul operației și timpul în care A se rotește cu viteza declarată în fișierul mașinii. O mișcare care rotește numai A rămâne în `G94`, cu F în grade pe minut. `G94` revine înaintea fiecărei mișcări care nu este un avans `G93` și la sfârșitul secțiunii. Fișierul mașinii trebuie să declare viteza axei A (`max_normal_speed`), altfel post-procesorul refuză. [Primul dumneavoastră program continuu pe 4 axe](@/guide/getting-started/first-continuous-4axis-part.md) citește un astfel de program linie cu linie.

`haas.cps` folosește aceeași lege de timp pentru o axă A în jurul X, cu trei diferențe care provin din manualele Haas. O mișcare care rotește numai A este tot o mișcare `G93`: în `G94`, comanda CNC transformă F într-o viteză a axei A prin Setting 34 (diametrul piesei), pe care post-procesorul nu îl poate vedea. O deplasare rapidă care rotește A este un `G93 G1` la cel mai mare avans liniar declarat al mașinii, nu un `G0`: în deplasare rapidă, axele Haas ajung în momente diferite. Cuvântul F este cel mult 45000, cel mai mare F în `G93` permis de manualul Haas NGC. Cu opțiunea **Use rotary brake codes**, M11 apare înaintea primei mișcări `G93`, iar M10 după `G94`.

Celelalte post-procesoare livrate scriu un cuvânt F simplu, fără conversie în timp invers sau în grade pe minut pentru o mișcare de rotație. Acolo unde fișierul mașinii declară viteza unei axe rotative, verificarea mașinii evaluează mișcarea în raport cu aceasta, iar `fanuc-lathe.cps` refuză o deplasare rapidă a axei C atunci când mașina nu declară nicio viteză pentru C. Pentru aceste post-procesoare, o comandă CNC care cere avans în timp invers pentru mișcările simultane nu poate folosi programul post-procesat așa cum este.

## Post-procesoare pentru mișcări continue ale axei rotative

Post-procesoarele cu ieșire TCP scriu o axă rotativă care se modifică în timpul așchierii: `fanuc.cps` și `doosan-dnm.cps`. `tormach.cps` scrie o axă A în jurul X care se modifică în interiorul unei operații fără TCP: transformă el însuși fiecare punct în sistemul de coordonate al mesei rotative, continuă să numere A peste 360 (PathPilot nu readuce A la zero) și scrie mișcările care rotesc A în timp invers (`G93`), limitate de avans și de viteza declarată a axei A a mașinii. `haas.cps` post-procesează și el mișcări continue cu A în jurul X fără TCP, cu regulile de avans de mai sus. Post-procesoarele care nu acceptă acest mod îl refuză. Consultați [Mașini, cinematică și TCP](@/guide/multi-axis/machines-and-tcp.md).

## Verificări

Operațiile pe axa rotativă execută o verificare a câmpului radial: banda frezei față de învelișul ajustat, semifabricat și piesă, pentru a detecta supraașchierea. Un caroiaj importat mai grosier decât s-a promis își recuperează excesul din adaosul de prelucrare, iar peste acesta operația este refuzată. Semifabricatul este corpul solid de semifabricat al amplasării.

## Suprafețele frontale și platoul cu bacuri

Rotary Parallel finisează întregul model, inclusiv cele două suprafețe frontale ale sale, până la axă. O bară pe o axă rotativă este prinsă la un singur capăt. Dacă modelul se termină acolo unde bara continuă în platoul cu bacuri, o trecere pe acea suprafață frontală este o tăietură prin bară. De aceea Rotary Parallel citește semifabricatul. Acolo unde semifabricatul continuă dincolo de un capăt al modelului cu mai mult de un diametru de sculă, centrul bilei nu trece de acel capăt: suprafața frontală este lăsată, iar o notă a operației numește capătul. Acolo unde semifabricatul se termină odată cu modelul sau continuă cu un diametru de sculă ori mai puțin, suprafața frontală este așchiată până la axă. Faceți semifabricatul la fel de lung ca bara reală, astfel încât CamCraft să vadă materialul care există acolo, și probați un program cu o așchiere în gol. Nicio setare nu schimbă această regulă.

Rotary Offset folosește două rotații ale axei rotative pentru fiecare nivel care realizează o așchiere. Fișierul microARC 4 livrat nu declară nicio limită de cursă pentru A și permite numărarea continuă a lui A. Fostul refuz pentru cursa -360..360 nu se mai aplică. Un fișier de mașină personalizat poate declara o cursă pentru A; post-procesorul refuză o valoare care depășește acea limită. Aceasta nu verifică setările comenzii CNC, cablurile sau dispozitivele de prindere ale unei mașini reale.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## O axă rotativă în partea dreaptă a mesei mașinii

Ghidurile pas cu pas ([cu divizare](@/guide/getting-started/first-4axis-part.md) și [continuu](@/guide/getting-started/first-continuous-4axis-part.md)) pun platoul cu bacuri la capătul -X: X0 este pe suprafața frontală liberă a barei, iar bara se întinde spre -X. Un microARC 4 poate fi așezat și în partea dreaptă a mesei mașinii. Atunci platoul cu bacuri este la capătul +X, iar bara se întinde spre +X de la X0. Ce se schimbă:

1. **Fișierul mașinii.** Semnul vectorului `axis` al axei rotative este sensul direcției lui A (`assets/machines/AGENTS.md`). În partea dreaptă, unitatea este întoarsă invers, cu capetele schimbate între ele, astfel încât un A pozitiv rotește piesa în sens contrar în jurul axei +X a mașinii. Montați **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Este fișierul pentru partea stângă `tormach-770mx-microarc4.mch` cu `"axis": [-1.0, 0.0, 0.0]` pe componenta `arc4`. Post-procesorul Tormach inversează semnul cuvintelor sale A pentru acest fișier: o înclinare de 90 de grade se post-procesează ca `G0 A-90` (fixat de `a_reversed_a_vector_posts_the_angle_negated` în `crates/app/tests/tormach_fourth_axis.rs`). Nu decideți doar după partea mesei mașinii: decideți prin verificarea MDI de mai jos.
2. **Orientarea piesei.** Puneți suprafața frontală liberă a barei la G54 X0, iar capătul dinspre platoul cu bacuri la +X. Y0 și Z0 rămân pe linia de centru a axei A, ca înainte. Poziționați modelul și semifabricatul astfel încât bara să se întindă spre +X de la X0, așa cum stă pe mașină. Rotary Parallel lasă neprelucrată suprafața frontală a modelului dinspre platoul cu bacuri, acum capătul +X, când semifabricatul continuă dincolo de ea cu mai mult de un diametru de sculă; nota de pe operație numește capătul. Faceți semifabricatul la fel de lung ca bara reală.
3. **Verificați pe mașină sensul axei A.** În MDI, cu scula la distanță sigură, executați `G0 A90` pornind de la A0. Dacă latura orientată spre partea din față a mașinii (-Y) ajunge sus, folosiți `tormach-770mx-microarc4.mch`. Dacă ajunge sus partea din spate (+Y), folosiți fișierul pentru partea dreaptă. După o modificare, rulați din nou post-procesorul. Nu rulați programul înainte ca această verificare să reușească.

**Ce produce post-procesorul.** Piesa din [ghidul pas cu pas cu divizare](@/guide/getting-started/first-4axis-part.md), întoarsă cu capetele inversate pe partea dreaptă și folosind fișierul pentru partea dreaptă, produce programul pentru partea stângă cu semnul fiecărui cuvânt X, Y, I și J schimbat. Cuvintele Z nu se schimbă. Cuvintele A pentru partea stângă sunt `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Pe partea dreaptă sunt aceleași, dar pentru fața suprafeței de sub bară se scrie `G0 A-180`. Este aceeași poziție ca A180, însă de la A90 axa rotativă se rotește 270 de grade în sens opus, nu 90 de grade. Z este la `G53 G0 Z0` înaintea fiecărei divizări. Testul `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) fixează acest comportament.

Această pagină nu are încă nicio citire din simulator pentru un program pentru partea dreaptă și niciuna pentru o setare PathPilot care inversează și ea axa A. Dacă activați o astfel de setare pe comanda CNC, A este inversată de două ori (o dată în post-procesor, o dată în comanda CNC), deci folosiți numai una dintre cele două și validați cu verificarea MDI de mai sus și cu o așchiere în gol.

## Rețetă: finisarea unui arbore pe o masă rotativă A

1. Montați mașina Doosan DNM sau microARC 4 și post-procesorul ei.
2. Importați arborele cu axa de-a lungul lui X și poziționați work offset-ul pe linia de centru a axei rotative.
3. Adăugați **Rotary Offset** pentru degroșare: setați **Stepdown** radial și stațiile de sus și de jos.
4. Adăugați **Rotary Parallel** cu scula sferică, Cusp height 0.05, lead și înclinarea laterală la zero.
5. Rulați-le pe amândouă și citiți refuzurile, dacă există. Rulați post-procesorul Doosan.

Pentru a face degroșarea cu aceleași treceri care finisează piesa, setați un **Stepdown (radial)** în fila Passes a unei operații Rotary Parallel, în locul Rotary Offset, cu un **Stock to leave** pentru finisare. Aceasta își execută apoi trecerile pe niveluri, de la raza exterioară a semifabricatului în jos până la adaosul de prelucrare lăsat pe piesă, și omite mișcările care ar face doar așchiere în gol. Finisați cu o a doua operație Rotary Parallel fără adâncime de așchiere. Consultați [Adâncimea de așchiere la Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Alegeți **Rotary Flow** în grupul **Multi-axis** din aplicația desktop sau creați o operație `rotary_flow` prin MCP. Folosiți o sculă de tip freză sferică și selectați pe model chain-uri de ghidare. Două chain-uri delimitează o bandă; trei sau mai multe prelucrează benzi succesive. Un singur chain elicoidal poate defini o rotație completă. Operația verifică în raport cu piesa volumul măturat de vârful sferic. Opțiunile de control al axei, setările și refuzurile sunt descrise în [referința Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Pentru a face din semifabricat bară degroșarea unei piese care nu este rotundă (un oval, o piesă cu lobi, o paletă), setați un **Stepdown (radial)** în fila Passes. Operația execută apoi același model de treceri pe niveluri, fiecare ținut la o adâncime de așchiere în interiorul nivelului de deasupra, de la raza exterioară a semifabricatului în jos până la adaosul de prelucrare lăsat pe piesă, și omite mișcările care ar face doar așchiere în gol. O bandă care nu acoperă tot semifabricatul lasă lângă ea un perete, pe care coada sculei îl poate lovi la un nivel adânc: verificarea blochează atunci post-procesorul. Apoi finisați cu o a doua operație Rotary Flow fără adâncime de așchiere. Consultați [Adâncimea de așchiere la Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Alegeți **Rotary Guided** în grupul **Multi-axis** din aplicația desktop, lângă Rotary Flow, sau creați o operație `rotary_guided` prin MCP. Folosiți o sculă de tip freză sferică și selectați pe model unul sau mai multe chain-uri de ghidare, de exemplu muchia unui canal elicoidal al unei bare răsucite. Fiecare trecere parcurge lungimea piesei într-un singur sens, curbată ca ghidajele: ghidajele conduc trecerile și nu delimitează zona. Trecerile acoperă piesa de jur împrejur; o **Axial window** din fila Passes le limitează de-a lungul axei.

O rețetă detaliată pentru o bară a cărei răsucire își schimbă sensul:

1. Montați bara pe axa A ca pentru Rotary Parallel, cu un semifabricat rotund care o cuprinde.
2. Adăugați **Rotary Guided** cu o sculă sferică (de exemplu, o bilă de 6 mm).
3. În fila Geometry, selectați chain-urile de muchii ale unui singur canal elicoidal: muchiile care merg de-a lungul barei în direcția trecerilor, nu buclele de la capete (pe acelea le preia Rotary Flow). Ctrl+clic adaugă fiecare porțiune a muchiei canalului, iar pe etichete apare **Guide 1**. Selectați un al doilea chain pentru **Guide 2** acolo unde primul nu ajunge de-a lungul axei; ghidajele care se suprapun de-a lungul axei trebuie să se răsucească la fel, altfel operația le refuză și le numește în mesaj.
4. Setați **Cusp height** (sau un **Stepover** specificat) și, pentru a prelucra o parte din lungime, **Axial window**.
5. Generați. Notele arată unde își schimbă sensul răsucirea; axa A își inversează acolo sensul. Rulați post-procesorul Tormach PathPilot: este post-procesorul pe care îl fixează programul de referință al acestui tip de operație și cazul din catalog.

Pentru a face degroșarea barei cu aceleași treceri înainte de finisare, setați un **Stepdown (radial)** în fila Passes a unei prime operații Rotary Guided, cu un **Stock to leave** pentru finisare. Aceasta execută trecerile pe niveluri, fiecare ținut la o adâncime de așchiere în interiorul nivelului de deasupra, de la raza exterioară a semifabricatului în jos, și omite așchierea în gol. Are nevoie de semifabricatul amplasării și de o freză sferică ce taie în centru. Apoi finisați cu o a doua operație Rotary Guided fără adâncime de așchiere. Consultați [Adâncimea de așchiere la Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

O buclă de capăt sau un alt ghidaj care se întoarce înapoi de-a lungul axei, două ghidaje care nu concordă într-o stație, o sculă plată și un lead sau o înclinare laterală specificate sunt refuzate, iar mesajul numește elementul refuzat. Setările și lista completă se află în [referința Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Neimplementat

- Înfășurarea unui desen tehnic 2D (text de gravat sau un model) în jurul unui cilindru. Engrave și Trace execută așchierea în planuri drepte; nicio operație nu desfășoară un desen tehnic pe o axă rotativă.
- Avans în timp invers pentru configurații rotative arbitrare. Modurile continue Tormach și Haas acoperă o masă rotativă A în jurul lui X.
- O setare pentru o limită pe direcție axială la Rotary Parallel. Numai semifabricatul decide care suprafață frontală rămâne neprelucrată.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
