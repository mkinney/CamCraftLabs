+++
title = "Prima dumneavoastră piesă pe 4 axe"
description = "Așchiați patru suprafețe plane și un canal transversal pe o bară rotundă cu Tormach 770MX și microARC 4, câte o față indexată pe rând (3+1)."
weight = 6
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Acest ghid realizează o piesă mică, de la început până la sfârșit, pe un **Tormach 770MX** cu o masă rotativă **microARC 4**: o bară rotundă cu câte o porțiune plană pe fiecare dintre cele patru fețe și un canal transversal pe una dintre ele. Lucrarea este *indexată*, numită și 3+1: axa A rotește bara la un unghi și se oprește, apoi rulează o așchiere obișnuită pe 3 axe. Axa A nu se rotește niciodată în timpul unei așchieri.

Aveți nevoie de fișierul de mașină `tormach-770mx-microarc4.mch` și de post-procesorul `tormach.cps`. Ambele sunt livrate cu CamCraft, ca mașina `Tormach 770MX + microARC 4` și post-procesorul `Tormach PathPilot`.

Fișiere însoțitoare din repository:

- `examples/first-4axis-part.camproj`: proiectul terminat.
- `examples/models/first-4axis-part.obj`: modelul piesei finite.
- `examples/first-4axis-part.nc`: programul pe care proiectul îl generează prin post-procesare. Fiecare extras de cod G de pe această pagină este copiat din acest fișier.

Deschideți proiectul în aplicație cu **Open** sau post-procesați-l din [linia de comandă](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Prelucrarea continuă pe 4 axe, în care A se rotește în timpul așchierii, este o lucrare diferită și nu este parcursă aici. `tormach.cps` o post-procesează. Patru teste de mișcare scrise manual, în simulatorul PathPilot, confirmă comportamentul sistemului de control. Programul continuu post-procesat necesită încă o rulare în simulator și o verificare pe mașina fizică. Consultați [Primul program continuu pe 4 axe](@/guide/getting-started/first-continuous-4axis-part.md), [Prelucrare continuă pe 4 axe](@/guide/multi-axis/continuous-4-axis.md) și [Ce refuză post-procesorul](#what-the-post-refuses) de mai jos.

În acest exemplu, platoul cu bacuri este poziționat în partea stângă a mesei mașinii. Pentru o masă rotativă în partea dreaptă, consultați [O masă rotativă în partea dreaptă a mesei mașinii](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Piesa și modul în care este prinsă

Semifabricatul este o bară rotundă de 3/4 in din aluminiu 6061, cu o lungime de minimum 2.5 in. Prindeți-o în platoul cu bacuri microARC 4, cu 1.5 in în afara bacurilor. Fiecare așchiere este puțin adâncă, așa că o primă rulare prezintă un risc mic.

| Operație | Divizare | Instrument | Așchiere |
|---|---|---|---|
| Suprafață plană A-90 | `G0 A-90` | T1, freză-deget cu capăt plat de 1/4 in | O suprafață plană la 0.020 in sub suprafața exterioară a barei |
| Suprafață plană A0 | `G0 A0` | T1 | O suprafață plană la 0.015 in sub suprafața exterioară, pe fața de sus |
| Suprafață plană A90 | `G0 A90` | T1 | O suprafață plană la 0.018 in sub suprafața exterioară, opusă celei de la A-90 |
| Suprafață plană A180 | `G0 A180` | T1 | O suprafață plană la 0.021 in sub suprafața exterioară, opusă celei de la A0 |
| Canal transversal A0 | `G0 A0` | T2, freză-deget cu capăt plat de 1/8 in | Un canal lat de 1/8 in de-a curmezișul suprafeței plane de sus, la 1/2 in de capătul liber, la 0.030 in sub suprafața exterioară a barei |

Canalul transversal marchează fața care era sus la A0.

Fiecare suprafață plană are capete rotunjite, deoarece scula de 1/4 in o execută într-o singură trecere de-a lungul barei. Pe linia de centru a unei suprafețe plane, fiecare capăt se extinde cu 0.125 in dincolo de intervalul parcurs de centrul sculei. Modelul `first-4axis-part.obj` include aceste capete rotunjite.

CamCraft nu creează câte o amplasare pentru fiecare unghi. O singură amplasare conține toate cele cinci operații, iar fiecare operație are propria divizare. Consultați [Prelucrarea cu divizare](@/guide/multi-axis/indexed.md) pentru regulile pe care se bazează această pagină.

## Mașina, post-procesorul și unitatea

1. **Montați mașina.** În browser, faceți clic pe rândul **Machine**. În lista **Library**, alegeți `Tormach 770MX + microARC 4`. Mașina este montată imediat. Fișierul mașinii declară o axă rotativă numită A, în jurul lui X, fără limită de cursă (PathPilot tratează A ca axă continuă, fără limită software). De asemenea, declară `nose_to_axis` 10.6 (inch, de la nasul arborelui principal la linia de centru A, cu Z în capătul de sus). [Verificarea rotirii la divizare](@/guide/multi-axis/checks.md) folosește acest număr.
2. **Alegeți post-procesorul.** În browser, faceți clic pe rândul **Post** și alegeți `Tormach PathPilot` din listă.
3. **Setați unitatea.** Pe aceeași pagină, în rândul **Program units**, alegeți **Inches**. Unitatea documentului este și unitatea programului generat de post-procesor, așa că acest program începe cu `G20`.

## Model, semifabricat și work offset

1. **Importați modelul.** Alegeți **File** > **Import model…** și selectați `examples/models/first-4axis-part.obj`. Un fișier OBJ nu are unitate, iar CamCraft citește numerele din el ca milimetri. Pagina Stock (semifabricat) arată dimensiunea modelului: 1.5 x 0.75 x 0.75 in. Axa barei este axa X. Capătul liber este la X 0, iar axa trece prin Y 0, Z 0.
2. **Potriviți semifabricatul.** Deschideți meniul grupului **Setup** (faceți clic pe numele lui de sub butoane) și alegeți {{ <icon name="tree-stock" /> }} **Stock**. Alegeți **Box** și **Around the model** și setați **Add sides**, **Add top** și **Add bottom** la 0. Fiecare valoare se aplică atunci când părăsiți câmpul ei. Semifabricatul este acum paralelipipedul în care încape bara rotundă: **Length (X)** 1.5, **Width (Y)** 0.75 și **Height (Z)** 0.75, cu (sub **Position and rotation**) **X center** -0.75, **Y center** 0 și **Z bottom** -0.375. Un semifabricat Cylinder stă întotdeauna de-a lungul lui Z, deci nu poate fi o bară de-a lungul lui X. Paralelipipedul atinge bara pe cele patru fețe pe care lucrarea le prelucrează prin așchiere.
3. **Verificați work offset-ul.** Faceți clic pe {{ <icon name="tree-wcs" /> }} **Origin**. Păstrați **X origin**, **Y origin** și **Z origin** la 0. Work offset-ul G54 se află atunci la capătul liber al barei, pe linia de centru A.

Work offset-ul trebuie să fie pe linia de centru A. `tormach.cps` scrie fiecare așchiere cu divizare în sistemul de referință al piesei rotite, iar acest lucru este corect numai când G54 Y0 și Z0 sunt pe linia în jurul căreia se rotește piesa. Pe mașină:

- Setați G54 X0 pe suprafața frontală de la capătul liber al barei.
- Setați G54 Y0 pe linia de centru: palpați cu ceasul comparator cele două laturi ale barei și luați mijlocul.
- Setați G54 Z0 pe linia de centru: atingeți partea de sus a barei și scădeți raza, 0.375 in. Z0 este centrul barei, nu partea ei de sus.
- Marcați o linie pe partea de sus a barei la A0. Tăietura canalului transversal trebuie să treacă peste această linie.

## Instrumente

Faceți clic pe {{ <icon name="tools" /> }} **Tools**, apoi pe **New...** și **New tool…**. Editorul pornește cu o freză-deget. Creați două scule:

| Câmp | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Avans (in/min) | 15 | 8 |

T1 este o freză-deget cu capăt plat de 1/4 in. Capătul ei plat execută fiecare suprafață plană puțin adâncă într-o singură trecere. T2 este o freză-deget cu capăt plat de 1/8 in. Diametrul ei corespunde lățimii canalului transversal. Păstrați numele salvate `EM 1/4` și `EM 1/8` din tabelul de mai sus.

Alegeți **Add tool** pentru fiecare. Sculele apar după post-procesare ca T1 și T2, în ordinea din listă. Dacă tabelul de scule al mașinii dumneavoastră folosește alte numere, setați **Tool number** la fiecare sculă (0 ia următorul număr nefolosit). Consultați [Scule și biblioteci de scule](@/guide/set-up/tools.md).

## Cele cinci operații

Fiecare operație este un {{ <icon name="op-slot" /> }} **Slot** din grupul **2D** al panglicii: o singură trecere dreaptă între două puncte introduse de la tastatură. Pentru fiecare rând din tabelele de mai jos:

1. Adăugați un **Slot**. Setați **Tool** al său și lăsați **Source** pe Stock (semifabricat).
2. Faceți clic pe **Rename**, tastați numele și alegeți **Apply name**.
3. În fila **Geometry**, introduceți cele două capete în secțiunea **Manual** (**A X**, **A Y**, **B X**, **B Y**), precum și **Slot width**.
4. În fila **Heights**, setați cele trei înălțimi și **Stepdown**. Pentru fiecare înălțime, setați **From** la **Top of stock** și introduceți **Offset**.
5. În fila **Heights**, bifați **Tilted plane (3+2)** pentru o față prelucrată cu divizare și introduceți **Tool axis A** și **Tool axis B**. Păstrați **Plane origin X**, **Plane origin Y** și **Plane origin Z** la 0: originea planului este atunci pe linia de centru A. Suprafața plană de la A0 și canalul transversal nu necesită înclinare.
6. În fila **Feeds**, introduceți **Feed** și **Plunge feed**.
7. Faceți clic pe {{ <icon name="act-generate" /> }} **Generate**.

Divizarea fiecărei operații:

| Operație | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Suprafață plană A-90 | EM 1/4 | activat | -90 | 0 |
| Suprafață plană A0 | EM 1/4 | dezactivat | | |
| Suprafață plană A90 | EM 1/4 | activat | 90 | 0 |
| Suprafață plană A180 | EM 1/4 | activat | 0 | 180 |
| Canal transversal A0 | EM 1/8 | dezactivat | | |

Așchierea fiecărei operații (inch):

| Operație | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Suprafață plană A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Suprafață plană A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Suprafață plană A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Suprafață plană A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Canal transversal A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Păstrați celelalte setări la valorile implicite. O operație nouă are **Coolant** pe Flood, așa că programul scrie `M8`.

Trei lucruri explică aceste numere:

- **Partea de sus a semifabricatului este aceeași pe fiecare față.** O operație înclinată își măsoară înălțimile de-a lungul axei sculei, de la originea planului. Originea planului este pe linia de centru A, iar paralelipipedul semifabricatului este centrat pe ea, astfel că partea de sus a semifabricatului este la 0.375 in de linia de centru pe toate cele patru fețe. Fiecare suprafață plană folosește un offset inferior diferit.
- **Capetele canalului se introduc în planul înclinat.** Pentru A-90, A90 și A 0 B 180, X-ul planului este X-ul mașinii, de-a lungul barei. Folosiți intervalul X pentru acea față, cu Y setat la zero la ambele capete.
- **Fața opusă celei de sus este A 0, B 180.** Pagina acceptă **Tool axis A** numai de la -90 la 90; un unghi în afara intervalului `-90..90` este refuzat cu un mesaj care numește câmpul și indică A 0, B 180. Introduceți A 0 și B 180 pentru acea față. Verificarea mașinii și post-procesorul citesc această poziție ca A180.

O operație înclinată acceptă geometrie introdusă de la tastatură sau un model întreg. Ea refuză o față sau o muchie selectată: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (un plan înclinat nu poate încă face divizarea pentru o selecție; alegeți în schimb un model întreg). De aceea această piesă folosește canale introduse de la tastatură.

<a id="check-it"></a>

## Verificați

Faceți clic pe {{ <icon name="act-show-paths" /> }} **Paths** și examinați fiecare traiectorie: o trecere de-a lungul fiecăreia dintre cele patru fețe și o trecere de-a curmezișul părții de sus.

Când rulați post-procesorul, CamCraft efectuează aceste verificări asupra programului cu divizare:

- **Verificarea mașinii.** Fiecare unghi A trebuie să fie în cursa declarată de fișierul mașinii.
- **Rotirea la divizare.** Înainte de fiecare divizare, programul ridică Z la capătul de sus al cursei. Verificarea se asigură că vârful sculei trece în afara razei pe care o mătură semifabricatul și piesa când A se rotește, cu o margine de 5 mm. Folosește `nose_to_axis` din fișierul mașinii. Nu cunoaște platoul cu bacuri al dumneavoastră și nici bacurile lui. De asemenea, trebuie să știe unde se află G54 față de linia de centru A. Faceți clic pe rândul **Machine** al amplasării și bifați **This setup states its WCS origin from the rotary pivot**. X, Y și Z pornesc de la 0: în această lucrare, G54 Y0 Z0 este pe linia de centru A, deci păstrați-le. Fără aceasta, post-procesarea este refuzată (`rotary pivot not stated`).
- **Coada și portscula.** Coada și portscula sculei sunt verificate față de semifabricat și piesă de-a lungul mișcărilor înclinate.

Afișarea semifabricatului poate arăta îndepărtarea de material de către scula înclinată. Verdictul privind semifabricatul nu evaluează un program înclinat. O imagine din {{ <icon name="act-simulate" /> }} **Simulate** nu este o verificare a supraașchierii. **Deviate** și rezultatul post-procesării raportează că semifabricatul nu a fost evaluat. Rezultatul post-procesării spune:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Aceasta este o declarație că semifabricatul nu a fost evaluat. Nu înseamnă că verificarea a fost trecută. Programul este totuși generat de post-procesor. Dovada pentru această piesă este simulatorul PathPilot și o așchiere în gol, mai jos. Consultați [Verificări](@/guide/multi-axis/checks.md).

## Post-procesați programul

Faceți clic pe {{ <icon name="act-post" /> }} **Post** și salvați `first-4axis-part.nc`. Linia de stare raportează cele cinci operații și repetă avertismentul "did not judge" (nu a evaluat). Pentru a obține un comentariu la fiecare bloc, bifați mai întâi **Explain G-code (add a comment to each block)** în pagina Post.

Programul începe în inch, schimbă la T1 și face prima divizare:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Citiți-l în această ordine:

- **Divizarea.** `G53 G0 Z0` ridică Z la capătul de sus al cursei. Apoi `G0 A-90` rotește masa rotativă, singur pe linia sa. Niciun cuvânt A nu apare pe o mișcare de așchiere.
- **Cele două note** dinaintea primei divizări îi spun operatorului unde trebuie să fie G54 și că programul nu scrie niciun cod de blocare. microARC 4 nu are dispozitiv de blocare.
- **Așchierea.** După divizare, Z este distanța față de linia de centru. La A-90, centrul sculei parcurge cursa de la X-0.9 la X-0.4, la Z0.355. Suprafața exterioară a barei, la Z0.375, este partea de sus a semifabricatului.
- Arborele principal rămâne pornit. Cele patru suprafețe plate folosesc T1 la 6000 rpm. Între ele, programul nu scrie niciun `M5`, niciun `S6000 M3` nou și niciun `M9`. Numai divizarea ridică Z la capătul de sus al cursei.

Fiecare divizare aduce la sculă fața corespunzătoare. Comparați punctele finale X și înălțimea Z din cele două linii `G1` ale fiecărei suprafețe plate. Y rămâne zero, deoarece fiecare trecere merge de-a lungul mijlocului feței sale. Poziția A 0, B 180 este scrisă de post-procesor ca A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Canalul transversal trece la T2. Schimbarea sculei începe cu `G30`, iar un `G30` fără cuvinte de axă mută fiecare axă în poziția G30 memorată, inclusiv A. De aceea, operația indică din nou divizarea sa după schimbarea sculei:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Canalul coboară în pași de 0.010 in până la Z0.345, iar programul se termină cu Z la capătul de sus al cursei. La sfârșit nu scrie niciun `G30` și nicio mișcare A. Ultima operație este la A0, așa că masa rotativă rămâne la A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Verificați programul în simulatorul PathPilot

Simularea semifabricatului din CamCraft nu evaluează acest program, așa că rulați-l într-un simulator PathPilot înainte de a-l rula pe mașină. PathPilot HUB de la Tormach are un simulator 770MX.

1. Porniți un simulator 770MX. În setările PathPilot, selectați microARC 4 ca a 4-a axă. Documentele Tormach pentru microARC 4 descriu pașii.
2. Introduceți T1 și T2 în tabelul de scule, fiecare cu câte o lungime.
3. Setați G54 astfel încât programul să aibă loc: Z0 este centrul barei, iar tăieturile sunt la aproximativ Z0.36.
4. Încărcați `first-4axis-part.nc` și rulați-l.

Verificați aceste puncte:

- Programul se încarcă fără eroare și rulează până la `M30`.
- Există cinci linii de divizare, în această ordine: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` este linia dinaintea fiecărei divizări, iar Z este la capătul de sus al cursei când A se rotește.
- A se rotește numai pe linia sa proprie. Poziția A nu se schimbă în timpul unei mișcări `G1`.
- La fiecare unghi A, suprafața plată respectă întinderea pe X și înălțimea Z pentru acea față.

## Pe mașină

Simulatorul nu arată platoul cu bacuri, lungimile sculelor și nici sensul în care se rotește masa rotativă a dumneavoastră. Parcurgeți acești pași în ordine:

1. **Verificați sensul axei A.** În MDI, cu scula bine depărtată, rulați `G0 A90` pornind de la A0. Partea barei care era îndreptată spre dumneavoastră (fața din față) trebuie să ajungă sus. Dacă sus ajunge partea din spate, opriți-vă: sensul este inversat pentru acest post-procesor. Nu rulați programul.
2. **Verificați piulița bucșei elastice față de platoul cu bacuri.** Suprafața plată A90 ajunge cel mai departe spre platoul cu bacuri. Centrul sculei ajunge la X-1, la Z0.357. Verificați distanța liberă dintre piuliță și platoul cu bacuri în acea poziție, cu 1.5 in de bară în afara bacurilor.
3. **Verificați spațiul de rotire cu Z sus.** Deplasați manual (jog) axa Z până sus (`G53 G0 Z0`) și asigurați-vă că vârful sculei și piulița nu ating bara, platoul cu bacuri și bacurile pe parcursul unei rotații complete a axei A. Verificarea rotirii la divizare cunoaște numai semifabricatul și piesa.
4. **Cunoașteți poziția G30.** Fiecare schimbare de sculă merge în poziția G30 memorată, iar A se poate roti acolo. Păstrați Z din poziția G30 memorată la capătul de sus al cursei și asigurați-vă că scula nu atinge piesa la A memorat.
5. **Mai întâi efectuați o așchiere în gol.** Ridicați G54 Z cu 1 in și rulați programul cu corecția avansului și corecția deplasării rapide reduse, bloc cu bloc. Urmăriți fiecare linie `G0 A`.
6. **Așchiați.** Apoi readuceți G54 Z la loc și așchiați piesa. Țineți o mână pe butonul de oprire a avansului (feed hold). La X-0.68 in, măsurați 0.712 in între suprafețele plate A-90 și A90. La X-0.35 in, măsurați 0.714 in între suprafețele plate A0 și A180.

<a id="what-the-post-refuses"></a>

## Ce refuză post-procesorul

`tormach.cps` efectuează divizarea axei A între operații. De asemenea, scrie o operație care rotește A în timpul așchierii (în 4 axe continuu, de exemplu Rotary Parallel): A continuă să numere dincolo de 360, iar mișcările care rotesc A rulează în `G93`. Refuză următoarele cazuri, numindu-le în mesaj, și nu scrie niciun fișier:

| Caz | Mesajul de refuz conține |
|---|---|
| A se schimbă în cadrul unei operații, dar fișierul mașinii nu indică nicio viteză pentru A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A continuă să se rotească într-un singur sens dincolo de cursa A (A numără mai departe, PathPilot nu o readuce la zero) | `A counts on through 360` |
| O înclinare pe care o axă A în jurul lui X nu o poate realiza (o înclinare B sau C) | `the A axis about X cannot reach it` |
| Un unghi A în afara cursei din fișierul mașinii | `is beyond the A axis travel` |
| Un arc într-o operație cu divizare | `arc on an indexed A` ... `the indexed frame posts lines only` |

Ieșirea în 4 axe continuu pentru microARC 4 este acceptată. Patru teste de mișcare scrise manual în simulatorul PathPilot confirmă comportarea sistemului de control. Programul continuu generat de post-procesor mai are nevoie de o rulare în simulator și de o verificare pe echipament. Efectuați lent o așchiere în gol cu un program continuu înainte de a așchia cu el.

Alte limite actuale ale prelucrării cu divizare:

- Operația Drill (cu burghiu) nu acceptă o înclinare, așa că o gaură pe o față laterală nu este un ciclu de găurire. Consultați [Prelucrarea cu divizare](@/guide/multi-axis/indexed.md).
- Simularea semifabricatului nu evaluează un program cu înclinare (vezi mai sus).

## Imagini de adăugat

Capturarea interfeței fără afișaj (headless) este disponibilă. Aceste imagini pentru ghid mai trebuie capturate și verificate:

- Bara, paralelipipedul semifabricatului și work offset-ul pe linia de centru A.
- Fila Heights cu **Tilted plane (3+2)** bifat pentru Flat A90.
- Cele cinci traiectorii de sculă cu **Paths** activat.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
