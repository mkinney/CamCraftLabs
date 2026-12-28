+++
title = "Primul dumneavoastră program în 4 axe continuu"
description = "Configurați, generați cu post-procesorul și testați prin așchiere în gol un program Rotary Parallel pe Tormach 770MX și microARC 4, cu axa A rotindu-se în timpul mișcărilor de avans."
weight = 7
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Acest ghid parcurge o lucrare mică de la început până la sfârșit pe un **Tormach 770MX** cu o masă rotativă **microARC 4**: o trecere Rotary Parallel de-a lungul unei bare rotunde. Prelucrarea este în 4 axe *continuu*: axa A se rotește în cadrul operației, iar la unele mișcări de avans se rotește împreună cu X, Y și Z. Pentru prelucrarea *cu divizare*, în care A se oprește înaintea fiecărei așchieri, consultați [Prima dumneavoastră piesă în 4 axe](@/guide/getting-started/first-4axis-part.md).

**Efectuați o așchiere în gol cu acest program înainte de a așchia o bară cu el.** Ghidul trece printr-o rulare în simulatorul PathPilot și o așchiere în gol fără nicio bară în platoul cu bacuri și abia apoi printr-o așchiere. Aceste două rulări dovedesc ceea ce un program continuu trebuie să dovedească mai întâi: că sistemul de control citește cuvintele A, avansurile `G93` și revenirea la `G94` așa cum le-a scris post-procesorul.

Bara continuă dincolo de model, în bacurile platoului cu bacuri. De aceea, Rotary Parallel lasă neprelucrată suprafața frontală a modelului dinspre platoul cu bacuri: o trecere în jos pe acea suprafață frontală ar fi o tăietură prin bară. Consultați [Suprafața frontală dinspre platoul cu bacuri](#the-chuck-side-end-face).

Ieșirea continuă a `tormach.cps` a fost scrisă pe baza a patru mișcări de test în simulatorul PathPilot. Niciun program complet nu a fost încă rulat în simulator sau pe o mașină.

Aveți nevoie de fișierul de mașină `tormach-770mx-microarc4.mch` și de post-procesorul `tormach.cps`. Ambele sunt livrate cu CamCraft, ca mașina `Tormach 770MX + microARC 4` și post-procesorul `Tormach PathPilot`.

Fișiere însoțitoare din repository:

- `examples/first-continuous-4axis-part.camproj`: proiectul finalizat.
- `examples/models/first-continuous-4axis-part.obj`: modelul.
- `examples/first-continuous-4axis-part.nc`: programul pe care proiectul îl generează cu post-procesorul. Fiecare extras de cod G de pe această pagină este copiat din acest fișier.

Deschideți proiectul în aplicație cu **Open** sau post-procesați-l din [linia de comandă](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

În acest exemplu, platoul cu bacuri este poziționat în partea stângă a mesei mașinii. Pentru o masă rotativă în partea dreaptă, consultați [O masă rotativă în partea dreaptă a mesei mașinii](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Lucrarea și modul de prindere a barei

Semifabricatul este o bară rotundă de 3/4 in în platoul cu bacuri microARC 4, cu 2 in în afara bacurilor. Modelul este un cilindru simplu, cu diametrul de 0.680 in și lungimea de 1.25 in, la capătul liber al barei. O singură operație, o trecere Rotary Parallel cu o freză sferică de 1/8 in (freză-deget cu vârf sferic), execută finisarea modelului.

![Vederi din lateral și din capăt ale barei în platoul cu bacuri: G54 X0 la suprafața frontală liberă, Y0 și Z0 pe linia de centru A, iar modelul ca un contur cu linie întreruptă.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Axa barei este axa X, deoarece microARC 4 se rotește în jurul lui X. Work offset G54 este la capătul liber al barei, pe linia de centru A.

## Mașina, post-procesorul și unitatea

1. **Montați mașina.** În browser, faceți clic pe rândul **Machine**. În lista **Library**, alegeți `Tormach 770MX + microARC 4`.
2. **Alegeți post-procesorul.** În browser, faceți clic pe rândul **Post** și alegeți `Tormach PathPilot` din listă.
3. **Setați unitatea.** Pe aceeași pagină, în rândul **Program units**, alegeți **Inches**. Acest program începe cu `G20`.

Fișierul mașinii indică patru lucruri despre axa A. Comparați fiecare dintre ele cu mașina dumneavoastră înainte de a avea încredere într-un program:

| În fișierul mașinii | Valoare | Ce o folosește |
|---|---|---|
| O axă rotativă A în jurul lui X | `axis` 1, 0, 0 | Axa determinată pentru operație trebuie să fie pe această dreaptă. Litera scrisă de post-procesor este A. |
| Cursa A | Neindicată | Fișierul livrat permite numărarea continuă pe A. Nu furnizează nicio limită de poziție A pentru verificarea mașinii sau pentru post-procesor. |
| `nose_to_axis` | 10.6 (inch) | [Verificarea rotirii la divizare](@/guide/multi-axis/checks.md). Este distanța din catalog de la nasul arborelui principal la linia de centru A, cu Z sus. |
| A `max_normal_speed` | 360 (grade pe minut) | Post-procesorul limitează fiecare rotire a axei A la această viteză. Un fișier de mașină fără viteză pentru A este refuzat. |

Viteza A de 360 de grade pe minut este viteza cu care simulatorul PathPilot a rulat mișcările de test. Nu este o valoare de la Tormach. Cursa A nu este indicată nici în fișierul livrat, nici în acest proiect exemplu. Aceasta nu verifică setările PathPilot și nici cablurile și dispozitivele de prindere ale mașinii. Dacă mașina dumneavoastră are alte valori, editați o copie a fișierului mașinii: consultați [Tipuri de mașini](@/guide/check-and-post/machines.md).

## Model, semifabricat și work offset

1. **Importați modelul.** Alegeți **File** > **Import model…** și selectați `examples/models/first-continuous-4axis-part.obj`. Un fișier OBJ nu are unitate de măsură, iar CamCraft îi citește numerele ca milimetri. Axa modelului este axa X. Capătul lui liber este la X 0, iar axa trece prin Y 0, Z 0.
2. **Definiți semifabricatul.** Deschideți meniul grupului **Setup** (faceți clic pe numele lui de sub butoane) și alegeți {{ <icon name="tree-stock" /> }} **Stock**. Alegeți **Box** și **Fixed size**. Introduceți **Length (X)** 2, **Width (Y)** 0.75 și **Height (Z)** 0.75, apoi, sub **Position and rotation**, **X center** -1, **Y center** 0 și **Z bottom** -0.375. Fiecare valoare se aplică atunci când părăsiți câmpul ei. Paralelipipedul reprezintă cei 2 in de bară care ies din bacuri. Un semifabricat de tip Cylinder stă întotdeauna de-a lungul lui Z, așa că nu poate fi o bară de-a lungul lui X.
3. **Verificați work offset-ul.** Faceți clic pe {{ <icon name="tree-wcs" /> }} **Origin**. Păstrați **X origin**, **Y origin** și **Z origin** la 0.

Nu îi spuneți lui CamCraft unde se află masa rotativă. O operație cu axă rotativă determină axa de revoluție pe baza modelului, iar această axă trebuie să fie pe linia axei A a mașinii. Apoi post-procesorul rotește fiecare punct în jurul work offset-ului. Prin urmare, G54 Y0 și Z0 trebuie să fie pe linia în jurul căreia se rotește masa rotativă. Pe mașină:

- Setați G54 X0 pe suprafața frontală de la capătul liber al barei.
- Găsiți linia de centru A în Y: palpați cu ceasul comparator cele două laturi ale unei bare rotunde prinse în platoul cu bacuri și luați mijlocul. Setați acolo G54 Y0.
- Găsiți linia de centru A în Z: atingeți partea de sus a barei și scădeți raza ei, 0.375 in. Setați acolo G54 Z0. Z0 este centrul barei, nu partea ei de sus.
- Verificați: rotiți A cu 180 de grade și palpați din nou bara cu ceasul comparator. Dacă cele două citiri diferă, bara nu se rotește centrat în platoul cu bacuri, iar jumătate din diferență este eroarea liniei de centru.
- Setați A la 0 în poziția dorită. Această lucrare nu are niciun element care să necesite un unghi anume, dar prima deplasare A din program este în coordonate absolute.

## Scula

Folosiți o freză sferică (freză-deget) de 1/8 in. Vârful ei rotunjit urmează punctele de contact radiale ale trecerii. Rotary Parallel planifică traseul și cu o freză-deget cu capăt plat sau cu o sculă toroidală, dar un astfel de program nu poate fi încă trecut prin post-procesor: semifabricatul pe care îl lasă nu este măsurat. Pentru o piesă pe care vreți să o prelucrați prin așchiere, folosiți freza sferică.

Faceți clic pe {{ <icon name="tools" /> }} **Tools**, apoi pe **New...** și **New tool…**. Setați **Type** la **Ball nose** și introduceți aceste valori:

| Câmp | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Avans (in/min) | 8 |

Alegeți **Add tool**. Turația și valorile de avans din acest proiect sunt numerele din exemplu. Ele nu sunt o recomandare pentru mașina, scula sau materialul dumneavoastră.

Canalul elicoidal este mai lung decât raza barei, 0.375 in, deoarece scula coboară pe suprafața frontală liberă până la linia de centru A. Consultați [Verificarea](#check-it).

## Operația

Adăugați o operație {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** din grupul **Multi-axis** al panglicii. Setați câmpul **Tool** la `BN 1/8`, freza sferică (freză-deget), iar câmpul **Source** la model, `first-continuous-4axis-part`. Faceți clic pe **Rename**, tastați `Journal` și alegeți **Apply name**. Apoi setați aceste valori:

| Filă | Setare | Valoare |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (dezactivați **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | activat |

Faceți clic pe {{ <icon name="act-generate" /> }} **Generate**.

Aceste puncte explică numerele:

- **Înălțimea de lucru sigură este o rază.** Rotary Parallel citește **Clearance Z** ca distanță față de axa barei. 0.875 in înseamnă 1/2 in în afara suprafeței exterioare a barei. Scula iese până la această rază înainte ca A să se rotească între două treceri.
- **Limitele de sus și de jos cuprind toată bara.** **Bottom Z** este punctul cel mai de jos în care scula atinge bara așa cum este așezată. La -0.375, trecerile merg de jur împrejurul barei. Un Bottom Z deasupra axei limitează așchierea la arcul superior al barei.
- **Toleranța și pasul lateral sunt grosiere.** Ele mențin programul scurt (2871 de linii) pentru o primă rulare. Nu dau o suprafață bună.

Aceste puncte deosebesc celelalte operații continue:

- **Rotary Contour** așchiază inele în jurul unei bare care stă vertical pe axa ei. Refuză o bară culcată de-a lungul lui X și vă trimite la Rotary Parallel.
- **Rotary Offset** face degroșarea în inele în jurul barei. Fiecare nivel care așchiază necesită două rotații ale lui A. Fișierul de mașină livrat permite acum valori A continue, așa că fostul refuz legat de cursa -360..360 nu se mai aplică. Acest ghid folosește Rotary Parallel pentru trecerea de finisare. Aici nu este stabilită nicio rulare pe mașină pentru Rotary Offset.
- Nicio operație nu înfășoară un desen (text sau un model de canale) în jurul unui cilindru. Consultați [4 axe continuu](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Verificați

Faceți clic pe {{ <icon name="act-show-paths" /> }} **Paths** și priviți traseul sculei. Imaginea de mai jos arată fiecare deplasare din programul post-procesat, cu X de-a lungul barei și unghiul A în susul paginii.

![Fiecare deplasare din program, desfășurată: treceri cu avans care merg de-a lungul barei la un singur unghi A, rotesc A pe suprafața frontală liberă și se întorc la alt unghi, cu deplasări rapide la capătul dinspre platoul cu bacuri.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Deplasările cu avans fac treceri de-a lungul barei. O trecere merge de-a lungul barei la un singur unghi A. La capătul liber, ea depășește capătul modelului, rotește A de-a curmezișul suprafeței frontale și se întoarce la alt unghi. La capătul dinspre platoul cu bacuri, scula se oprește la X-1.25, iese până la raza înălțimii de lucru sigure, rotește A acolo prin deplasări rapide în pași mici și revine spre interior.

**Suprafața frontală liberă.** La capătul liber, trecerile depășesc modelul cu 1/16 in (raza sculei), iar acolo scula coboară pe suprafața frontală până la linia de centru A: programul are deplasări cu avans la X0.0625 cu Z sub 0. Aceasta este așchiere în gol, deoarece semifabricatul se termină la X0.

<a id="the-chuck-side-end-face"></a>

### Suprafața frontală dinspre platoul cu bacuri

La capătul dinspre platoul cu bacuri, semifabricatul continuă 3/4 in dincolo de model, în bacuri. O trecere în jos pe acea suprafață frontală ar fi un canal lat de 1/8 in de la suprafața exterioară a barei până la centrul ei, iar piesa s-ar desprinde de bară. Rotary Parallel citește semifabricatul și lasă neprelucrată acea suprafață frontală. Programul nu are nicio deplasare cu avans dincolo de X-1.25, iar la X-1.25 scula rămâne la raza modelului. Operația spune acest lucru într-o notă, în milimetri:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Regula este aceasta. Acolo unde semifabricatul continuă dincolo de un capăt al modelului cu mai mult de un diametru de sculă, centrul bilei nu depășește acel capăt al modelului. Jumătate din bilă îl depășește, iar acolo nu așchiază mai adânc decât suprafața modelului. Acolo unde semifabricatul se termină odată cu modelul sau continuă cu un diametru de sculă sau mai puțin, suprafața frontală este prelucrată prin așchiere până la linia de centru, ca la capătul liber.

Operația are o a doua notă. Ea spune că trecerile merg de jur împrejurul barei, așa că mașina trebuie să rotească piesa cu o rotație completă a lui A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft cunoaște doar semifabricatul pe care îl definiți. Faceți semifabricatul la fel de lung ca bara care iese din bacuri. Dacă semifabricatul se termină acolo unde se termină modelul, CamCraft consideră că acolo este așchiere în gol, iar programul face o tăietură străpunsă prin bară.

Când rulați post-procesorul, CamCraft efectuează și aceste verificări:

- **Verificarea mașinii.** Dacă un fișier de mașină indică o cursă pentru A, fiecare unghi A trebuie să fie în acea cursă. Fișierul livrat și acest exemplu nu indică nicio cursă pentru A, așa că această verificare nu furnizează nicio limită de poziție pentru A.
- **Verificarea radială.** Când operația este generată, freza este verificată față de model pentru a detecta supraașchierile.

Afișarea semifabricatului poate arăta îndepărtarea de material în timp ce piesa se rotește. Verdictul privind semifabricatul nu evaluează un program cu axă rotativă. O imagine din {{ <icon name="act-simulate" /> }} **Simulate** nu este o verificare a supraașchierilor. **Deviate** și rezultatul post-procesorului raportează că semifabricatul nu a fost evaluat. Rezultatul post-procesorului începe astfel:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Aceasta este o declarație că semifabricatul nu a fost evaluat. Nu înseamnă că verificarea a fost trecută cu succes. Post-procesorul generează totuși programul. Consultați [Verificări](@/guide/multi-axis/checks.md).

## Post-procesați programul

Faceți clic pe {{ <icon name="act-post" /> }} **Post** și salvați `first-continuous-4axis-part.nc`. Programul începe la fel ca un program indexat: Z merge la capătul de sus al cursei, iar A merge la primul său unghi pe o linie separată.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

După prima deplasare A, Z este distanța față de linia de centru A. Prima trecere este la Z0.3399, raza modelului. O deplasare care nu rotește A este o deplasare `G94` obișnuită: cuvântul ei F este în inchi pe minut.

### O deplasare care rotește A împreună cu X, Y și Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Post-procesorul scrie `G93` la prima deplasare cu avans care rotește A împreună cu X, Y sau Z. `G93` este avansul în timp invers: cuvântul F nu este o viteză. El este 1 împărțit la durata deplasării în minute, iar fiecare linie `G93` are propriul cuvânt F.

- `F7.347` înseamnă 1/7.347 minute, adică aproximativ 8.2 secunde, pentru o deplasare de 1.089 in. Acesta este avansul de 8 in/min al operației.
- O deplasare scurtă are un cuvânt F mare. `F812.641` este o deplasare de 0.07 secunde. Un cuvânt F mare în `G93` nu înseamnă o viteză mare.

Post-procesorul folosește `G93` din cauza modului în care s-a comportat simulatorul PathPilot în celălalt mod. În `G94`, `G1 X4 A180 F20` a durat 12 secunde: comanda CNC a aplicat F numai distanței X, Y, Z, iar A s-a deplasat în același timp (citirea Hub 2). O mișcare cu o distanță X, Y, Z mică și o rotație A mare ar roti atunci A atât de repede cât permite distanța scurtă. Cu `G93`, post-procesorul indică timpul fiecărei mișcări. Simulatorul a acceptat `G93` și a executat `G93 G1 X4 A180 F5` în 12 secunde, adică 1/5 minut (citirea Hub 3).

### Limita de viteză a axei A și o mișcare care rotește numai A

Post-procesorul atribuie fiecărei mișcări cel mai lung dintre doi timpi: timpul necesar sculei pentru a-și parcurge traseul cu avansul operației și timpul necesar axei A pentru a se roti cu viteza A din fișierul mașinii. Limita lungimii traseului include traiectoria curbă față de piesă dintre cuvintele XYZ și A rotunjite. Rotunjirea face o mișcare mai lentă, nu mai rapidă.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Aceste mișcări sunt pe suprafața frontală liberă, unde traseul este scurt, iar rotația A este mare. Viteza A stabilește timpul: de la A186.086 la A183.75 sunt 2.336 grade, iar 2.336 x 154.109 înseamnă 360 grade pe minut.
- `G94` este pe o linie separată înaintea unei mișcări care nu este un avans `G93`.
- `G1 A182.334 F360` rotește numai A. Rămâne în `G94`, iar cuvântul său F este în grade pe minut: în simulator, `G1 A180 F360` a durat 30 de secunde (citirea Hub 4).
- `G93` este pe următoarea mișcare care rotește A împreună cu X, Y sau Z.

### A numără în continuare

Același extras trece prin 180 de grade: A182.334, A180, A178.582. Post-procesorul nu scrie A-177.666 pentru unghiul dinaintea lui 180. În simulator, de la A350, mișcarea `G1 A10 F360` a rotit A înapoi cu 340 de grade și s-a oprit la 10 (citirea Hub 1): PathPilot citește A ca pe un simplu număr de grade. Nu o ia de la zero la 360 și nu alege drumul cel mai scurt. Prin urmare, fiecare cuvânt A este unghiul cel mai apropiat de cel precedent, iar numărătoarea continuă dincolo de 180 și dincolo de 360.

![Cuvântul A de pe fiecare linie a programului: rămâne între -85.741 și 265.687 grade; scara graficului nu este o limită a mașinii, iar liniile în G93 sunt marcate dedesubt.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

În acest program, A rămâne între -85.741 și 265.687 grade. Un program care se rotește dincolo de o limită dintr-un fișier de mașină personalizat este refuzat. Fișierul livrat nu are o astfel de limită A. Post-procesorul nu scrie o derotire în interiorul unei operații.

### Sfârșitul operației

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` revine înaintea ultimei deplasări rapide, astfel că nicio operație nu se termină în `G93`. Programul se termină cu Z în capătul de sus al cursei și cu A la ultimul său unghi, 265.686. Următoarea operație a unui program mai lung ridică Z și își indică propriul prim A între -180 și 180.

<a id="what-the-post-refuses"></a>

## Ce refuză post-procesorul

`tormach.cps` refuză aceste cazuri printr-un mesaj care le numește și nu scrie niciun fișier:

| Caz | Mesajul de refuz conține |
|---|---|
| A se schimbă în cadrul unei operații, dar fișierul mașinii nu indică nicio viteză pentru A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A se rotește dincolo de cursa A indicată într-un fișier de mașină personalizat | `A counts on through 360 (PathPilot does not roll A over)` |
| Un arc, un ciclu fix sau o mișcare cu palpatorul care ar roti A | `the post writes a turning A on straight G0 / G1 moves only` |
| O mișcare care rotește A dintr-un punct de pornire pe care post-procesorul nu îl cunoaște | `its path and time cannot be judged` |
| O mișcare care rotește A și nu poate fi împărțită destul de fin ca să rămână pe traseul său | `still bows` |
| O înclinare pe care o axă A în jurul lui X nu o poate realiza (o înclinare B sau C) | `the A axis about X cannot reach it` |

Penultimul rând se referă la traseul dintre două puncte. Mașina deplasează X, Y și Z în linie dreaptă în timp ce A se rotește, astfel că scula nu traversează piesa în linie dreaptă. Post-procesorul împarte fiecare astfel de mișcare în mișcări mai scurte, până când eroarea este mai mică de 0.0002 in. De aceea programul are multe linii `G93` scurte.

Un refuz nu este o eroare în proiectul dumneavoastră. El arată că post-procesorul nu poate scrie un program sigur pentru acel caz. Consultați [Citirea unui refuz](@/guide/reference/refusals.md).

## Verificați programul în simulatorul PathPilot

Rulați programul într-un simulator PathPilot înainte de a-l rula pe mașină. PathPilot HUB de la Tormach are un simulator 770MX.

1. Porniți un simulator 770MX. În setările PathPilot, activați a 4-a axă. Cele patru mișcări de test au fost rulate cu PathPilot v2.14.4 și cu tipul celei de-a 4-a axe `4" 4th Axis`. Documentele Tormach pentru microARC 4 descriu pașii pentru mașină.
2. Introduceți T1 în tabelul de scule, cu o lungime.
3. Setați G54 astfel încât programul să aibă loc: Z0 este linia de centru a axei A, iar scula coboară de la Z0.875 până puțin sub Z0.
4. Încărcați `first-continuous-4axis-part.nc` și rulați-l.

Verificați aceste puncte. Pentru a raporta un rezultat, deschideți un issue nou cu versiunile CamCraft și PathPilot, programul folosit și ceea ce ați observat:

- Programul se încarcă fără nicio eroare pe o linie `G93` sau `G94` și rulează până la `M30`.
- La linia 2686, poziția A este 180. Pe liniile dinaintea ei, A este 183.75 și 182.334. Pe liniile următoare, coboară la 178.582 și 176.25. Nu trece prin 0.
- Poziția A rămâne între -85.741 și 265.687.
- Linia 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, durează aproximativ 8 secunde.
- După program, comanda CNC este în `G94`.

## Pe mașină: bloc cu bloc, apoi o așchiere în gol

Simulatorul nu arată platoul dumneavoastră cu bacuri, lungimea sculei și nici sensul în care se rotește masa mașinii. Setați work offset cu bara în platoul cu bacuri, ca mai sus. Apoi scoateți bara și efectuați acești pași în ordine.

1. **Verificați sensul axei A.** Puneți o bară sau un indicator în platoul cu bacuri numai pentru acest pas. În MDI, cu scula la distanță sigură, rulați `G0 A90` de la A0. Partea care era spre dumneavoastră (fața) trebuie să ajungă sus. Dacă ajunge sus partea din spate, opriți-vă: sensul este inversat pentru acest post-procesor. Nu rulați programul.
2. **Goliți platoul cu bacuri.** Programul merge la X-1.25, iar bacurile sunt la X-2. Asigurați-vă că piulița bucșei elastice trece fără să atingă corpul platoului cu bacuri și bacurile la acel X, cu scula la raza barei.
3. **Cunoașteți-vă poziția G30.** Schimbarea sculei se face în poziția G30 memorată, iar A se poate roti acolo. Păstrați Z din poziția G30 memorată în capătul de sus al cursei.
4. **Rulați începutul bloc cu bloc.** Setați la valori mici corecțiile de avans și de deplasare rapidă. Parcurgeți liniile pas cu pas până la prima linie `G93` (linia 255). Urmăriți ca `G53 G0 Z0` să ridice Z înainte de `G0 A44.604` și ca fiecare deplasare rapidă dintre două treceri să fie la Z0.875.
5. **Rulați întregul program ca așchiere în gol.** Păstrați platoul cu bacuri gol și corecțiile la valori mici, cu o mână pe butonul de oprire a avansului (feed hold). Urmăriți ca poziția A să treacă prin 180 lângă linia 2686 fără salt.
6. **Începeți așchierea numai după o așchiere în gol reușită.** Dacă vreunul dintre pașii de mai sus nu a decurs așa cum este descris, opriți-vă: nu puneți o bară în platoul cu bacuri pentru acest program.

Dacă fiecare pas decurge așa cum este descris, mașina dumneavoastră citește A continuu, `G93` și `G94` așa cum le scrie post-procesorul. Vă rugăm să consemnați versiunea PathPilot și rezultatul într-un issue nou, cu versiunea CamCraft și programul folosit.

## Înainte de așchierea barei

Programul lasă neprelucrată suprafața frontală dinspre platoul cu bacuri, astfel că așchierea nu străpunge bara. Niciun program continuu complet nu a fost încă așchiat pe o mașină. Aceste puncte rămân în sarcina dumneavoastră:

- Semifabricatul din proiect trebuie să fie bara aflată în platoul cu bacuri: 3/4 in în diametru, ieșită 2 in din bacuri, cu capătul liber la G54 X0. Cu o bară mai lungă sau mai groasă, modificați semifabricatul și generați din nou.
- Trecerea îndepărtează 0.035 in din raza barei într-o singură așchiere. O trecere care începe la X-1.25 începe cu o pătrundere în stratul exterior al barei.
- Turația și avansurile sunt valorile din exemplu. Ele nu sunt o recomandare.
- Rulați prima așchiere cu corecții la valori mici și cu o mână pe butonul de oprire a avansului (feed hold).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
