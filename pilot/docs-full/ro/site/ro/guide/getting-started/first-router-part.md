+++
title = "Prima dumneavoastră piesă pe router"
description = "Programați o piesă din material în plăci pe Sienci AltMill 4x4 (grblHAL) și pregătiți fișierele de ieșire pentru routerele de atelier RichAuto DSP A11."
weight = 5
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Acest ghid parcurge o lucrare pe un router CNC în material în plăci, de la definirea semifabricatului până la un fișier `.nc` verificat, folosind profilul de mașină **Sienci AltMill 4x4** din CamCraft și post-procesorul **grblHAL** integrat (`assets/posts/grblhal.cps`), plus note de atelier pentru routerele **RichAuto DSP A11** cu pupitru portabil.

Proiectul însoțitor din depozit: `examples/first-router-part.camproj` (o placă suport de `140 × 100 × 12 mm`, centrată pe un semifabricat din placă de `200 × 160 × 12 mm`). Îl puteți deschide în aplicație cu **Open** sau îl puteți rula fără interfață grafică prin [ghidul CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Pas cu pas: de la un desen tehnic 2D la un program pentru router

Secțiunile de mai jos prezintă în detaliu piesa din proiectul însoțitor. Aceiași pași se aplică oricărei piese din material în plăci decupate după un desen tehnic 2D:

1. **Pregătiți placa și mașina.** Încărcați mașina router (de exemplu **Tormach 24R** sau **Sienci AltMill 4x4**), definiți pe pagina **Stock** un semifabricat **Box** care corespunde grosimii și cotelor plăcii și importați profilul DXF 2D pe fața de sus a semifabricatului.
2. **Realizați tăietura conturului cu file de fixare.** Adăugați o operație **2D Contour** pe chain-ul profilului exterior, alegeți o freză-deget plată (de exemplu `EM-0400-2FL`), iar în fila **Passes** setați **Tab count**, **Tab width** și **Tab height** astfel încât piesa să rămână fixată de placă la trecerea de jos. Filele de fixare sunt active când `Tab count` este mai mare decât `0`; nu există un comutator separat. Faceți clic pe **Generate** și verificați traseul sculei în fereastra de vizualizare.
3. **Post-procesare și așchiere în gol.** Faceți clic pe **Post** pentru a scrie fișierul G-code pentru comanda CNC a routerului. Executați întotdeauna o așchiere în gol de probă deasupra plăcii de sacrificiu înainte de a tăia materialul.

## Mașina, semifabricatul din placă și G54 în colț

1. **Selectați profilul de router și post-procesorul.** Deschideți selectorul de mașini și alegeți **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, arbore principal `1200–24000 RPM`). Setați post-procesorul la **grblHAL** (`grblhal.cps`). Consultați [Mașini](@/guide/check-and-post/machines.md) pentru modul în care CamCraft modelează routerele în tipul de mașină `mill`.
2. **Definiți semifabricatul din placă (`Setup > Stock`).** Folosiți un semifabricat de tip `Box` de `200 × 160 × 12 mm` în jurul modelului de `140 × 100 × 12 mm`. Rămâne astfel pe toate cele patru laturi o margine de prindere de `30 mm` pentru bride pe perimetru, șuruburi de alamă sau bandă dublu-adezivă pe placa de sacrificiu din MDF.
3. **Modelați bridele dacă se află lângă o tăietură.** CamCraft nu are încă un generator dedicat routerelor pentru plăci de sacrificiu, pentru masa mașinii cu vacuum sau pentru bride — modelați bridele fizice ca dispozitive de prindere (consultați [Prinderea piesei](@/guide/set-up/workholding.md)) sau păstrați înălțimea de retragere cu o rezervă sigură deasupra capetelor elementelor de fixare.
4. **Setați un work offset în colț (`G54`).** În **Setup > Origin**, puneți `G54` în **colțul de sus din față-stânga** al semifabricatului din placă (`X = -100`, `Y = -80`, `Z = 12` în coordonatele documentului). În codul G post-procesat (`G54`), fiecare coordonată X/Y rămâne pozitivă, în intervalul `0..200 mm × 0..160 mm`. Adâncimile de așchiere sunt negative față de partea de sus a plăcii: conturul ajunge la `-12 mm`, iar burghiul ajunge la `-14.803 mm` pentru străpungere (`1 mm` dincolo de diametrul complet plus `1.803 mm` pentru vârful de burghiu de `118°`, sub semifabricatul de `12 mm`). Aceasta corespunde unei plăci de palpare Z de colț sau unui puck de zero așezat pe placă. Consultați [Unități și coordonate](@/guide/reference/units-and-coordinates.md) pentru mai multe informații despre orientarea WCS.

## Alegerea sculelor (freză-deget plată și burghiu)

Deschideți **Setup > Tools** și adăugați două scule din catalog:

- **Freză-deget plată (`EM-0600-4FL`):** diametru `6 mm`, rază la colț `0 mm`, lungimea canalelor elicoidale `15 mm`, diametrul cozii `8 mm`, `9500 RPM`, avans `1800 mm/min`. Capătul plat taie fundul buzunarului și profilul exterior cu aceeași sculă. Comparați întotdeauna lungimea utilizabilă a canalelor elicoidale cu grosimea plăcii înainte de frezarea profilului: aici canalele elicoidale de `15 mm` depășesc cu rezervă placa de `12 mm`, în timp ce o placă de `18 mm` ar împinge coada mai groasă de `8 mm` în peretele netăiat al semifabricatului și ar declanșa un refuz legat de capacitatea de a ajunge.
- **Burghiu (`DR-0600`):** burghiu elicoidal de `6 mm` (lungimea canalelor elicoidale `18 mm`, `7500 RPM`, avans `620 mm/min`) pentru cele patru găuri de montare de `Ø6.2 mm` din colțuri. Burghiul elicoidal face găurile străpunse înainte ca tăieturile de frezare să slăbească fixarea piesei.

Pe lemn uscat, MDF sau placaj, setați **Coolant = Off** în fiecare operație, astfel încât post-procesorul să nu pornească lichidul de răcire prin inundare (`M8`). Consultați [Scule](@/guide/set-up/tools.md) și [Amplasări](@/guide/set-up/setups.md).

## Ordinea așchierii și operațiile

Ordonați operațiile din interior spre exterior, astfel încât placa din jur să țină rigid piesa până la ultima tăietură (consultați [Ordinea operațiilor](@/guide/check-and-post/order-of-operations.md) și [Operații 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (fila Drill > Drill).** Faceți clic pe **Detect holes** pe `router-part` pentru a prelua cele patru găuri străpunse cât timp placa este complet intactă. Lăsați **Cycle** pe `Auto` (`grblhal.cps` post-procesează găurire în trepte `G73` cu rupere de așchii când este setată o treaptă de `4 mm`), **Clearance** la `Top of stock + 15 mm`, **Retract** la `Top of stock + 5 mm` și **Coolant = Off**. Găurile străpunse detectate includ o străpungere de `1 mm` dincolo de diametrul complet (plus vârful de burghiu de `1.803 mm`, la `118°`), sub semifabricatul de `12 mm`: fundul găurii post-procesat este `-14.803 mm` în `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` pentru prima gaură). Verificați această adâncime înainte de a porni burghiul.
2. **`2D Pocket1` (fila 2D > Pocket).** Alegeți fața suprafeței de la fundul degajării centrale de `50 × 30 × 4 mm`, folosind `EM-0600-4FL`. Folosiți strategia `Waterline`, **Entry = Helix** (raza elicei `1.2 mm`), pas lateral de `3 mm`, adâncime de așchiere de `2 mm`, avans de pătrundere de `400 mm/min` și **Coolant = Off**.
3. **`2D Contour1` (fila 2D > Contour — ultima, cu file de fixare).** Alegeți chain-urile muchiilor exterioare de jos ale `router-part`, folosind aceeași freză-deget plată `EM-0600-4FL`, astfel încât `Drill` -> `Pocket` -> `Contour` să necesite o singură schimbare manuală a sculei (`T1 M6` -> `T2 M6`):
   - Păstrați **Side = Outside** și compensarea frezei **In computer** (`G40`).
   - Setați **Top** la `Top of stock (0 mm)`, **Bottom** la `Bottom of stock (0 mm)` și **Stepdown** la `4 mm` (trei treceri în adâncime: `-4`, `-8`, `-12 mm`).
   - În fila **Passes**, setați filele de fixare: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. La trecerea finală la adâncimea completă, freza trece peste patru file de `8 mm` de pe perimetru, astfel încât suportul finisat rămâne fixat de placă în loc să se smulgă și să ajungă în sculă.

## Simulați, verificați distanțele libere și post-procesați în `.nc`

Faceți clic pe **Simulate**, parcurgeți cu cursorul `Drill1` -> `2D Pocket1` -> `2D Contour1` și verificați **Deviate**:

- Verificați că există `0` supraașchieri și confirmați că cele patru file de fixare de pe perimetru rămân unite cu restul exterior al plăcii.
- Mici racordări de colț interior de `3 mm` rămân neașchiate în colțurile ascuțite de `90°` ale buzunarului (material în exces lăsat de o freză-deget rotundă de `6 mm`, nu o supraașchiere).
- Verificați distanța liberă atât pentru contur (`-12 mm` Z în `G54`), cât și pentru străpungerea burghiului (`-14.803 mm` Z: `1 mm` dincolo de diametrul complet plus vârful de burghiu de `1.803 mm`, sub semifabricatul de `12 mm`). Confirmați că placa de sacrificiu permite această pătrundere și că toate șuruburile și celelalte elemente de fixare rămân în afara traseelor burghiului și conturului pe toată adâncimea lor de așchiere.

Faceți clic pe **Post** (cu **grblHAL** selectat) pentru a scrie `first-router-part.nc`. Un program valid începe cu antetul metric al `grblhal.cps`, ridică scula prin `G53 G0 Z0` înainte de fiecare `T<n> M6`, execută `G54`, găurirea în trepte `G73` pentru `Drill1`, intrarea elicoidală pentru `2D Pocket1`, trecerile pe perimetru cu file de fixare pentru `2D Contour1` și se încheie corect cu `G53 G0 Z0` / `M30` (și nu emite linii `G43`, `G49` sau `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Refuzuri frecvente pentru router

Mai multe bariere de siguranță protejează lucrările pentru router înainte de scrierea unui fișier `.nc` (consultați [Post-procesare și verificare](@/guide/check-and-post/posting.md) și [Referința refuzurilor](@/guide/reference/refusals.md)):

- **Compensarea frezei `G41` / `G42`:** `grblhal.cps` refuză compensarea din comanda CNC sau compensarea de uzură și o numește în mesaj (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Păstrați **In computer** selectat.
- **Tarodare rigidă (`G84`):** `grblhal.cps` refuză ciclurile de tarodare `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Înălțimi de lucru sigure sau de retragere lipsă / `AfterOperation::Home`:** `grblhal.cps` refuză o operație fără un plan declarat pentru înălțimea de lucru sigură sau pentru retragere și refuză o acțiune `Home` după o operație.
- **Limite de turație:** valorile RPM peste `24000` (sau valorile negative ori care nu sunt finite) sunt refuzate în raport cu gama arborelui principal al `Sienci AltMill 4x4`.
- **Palpare pe grblHAL:** operațiile de palpare sunt refuzate de `grblhal.cps`.
- **Capacitatea de a ajunge a cozii și coliziuni cu masa mașinii / dispozitivul de prindere:** decupajele adânci care depășesc `flute_len` utilizabilă, cu o coadă mai groasă, sau traseele de sculă care intră în coliziune cu dispozitivele de prindere ori cu limitele Z nu trec verificarea și blochează post-procesarea.

## Routere de atelier cu RichAuto DSP A11

CamCraft include post-procesorul dedicat `richauto.cps` pentru **RichAuto DSP A11**. Acesta scrie fișiere metrice `.mmg`. Profilurile de mașină Laguna și Grizzly nu sunt încă incluse; configurați și verificați un fișier de mașină pentru routerul dumneavoastră. Programul grblHAL de mai sus nu este un program RichAuto.

Post-procesorul RichAuto folosește implicit o sculă pentru fiecare program. O schimbare manuală în cadrul unui program necesită opțiunea de post-procesor `ReadT`, un pendant setat pe Read T și un fișier de mașină care declară schimbarea manuală a sculei. Urmați aceste practici de pregătire a comenzii CNC din manualele de operare OEM publice ale RichAuto DSP A11:

- **Formatarea stick-ului USB (`FAT16` / `FAT32`) și numele de fișiere `8.3`:** formatați unitatea flash USB ca **`FAT32`** (sau `FAT16`; unitățile de `2–8 GB` sunt de obicei cele mai fiabile — evitați exFAT sau NTFS) și denumiți fiecare fișier strict în format **`8.3`**, cu majuscule ASCII și fără spații (de exemplu, `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Copiați programele mai mari de câteva sute de kilobytes de pe `U-Disk` în memoria internă a DSP (`512 MB`) înainte de a apăsa start, astfel încât deconectările USB să nu poată opri mișcarea în mijlocul tăierii.
- **Verificați `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Setați **`AbsCntr = Off`** astfel încât să fie folosite centre de arc incrementale (`I`/`J`, în acord cu `G91.1`), în loc ca `I`/`J` să fie interpretate drept coordonate absolute ale centrului, ceea ce transformă arcele mici în cercuri largi.
  - Verificați `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` și `Ign G40` în raport cu cablajul routerului înainte de a tăia semifabricatul.
- **Calibrați puck-ul de palpare Z (`C.A.D Thickness`):** măsurați cu șublerul, în milimetri, înălțimea puck-ului de palpare din aluminiu sau alamă și salvați exact această valoare în **`MENU -> Machine Setup -> C.A.D Thickness`**. Deplasați prin jog axele X și Y în colțul din față-stânga al plăcii (`G54` `(0, 0)`) și apăsați **`XY→0`** pentru a seta originea de lucru X/Y. **`ORIGIN/OK`** revine la originea de lucru existentă; nu setează originea. Consultați [manualul OEM RichAuto A11, secțiunile 2.3 și 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Așezați puck-ul plat pe suprafața plăcii, sub sculă (atașați clema de masă dacă este necesar), și apăsați **`ON/OFF + MENU`** pentru aducerea automată la zero a axei Z (sau palpați cu o foaie de hârtie și puneți Z la zero manual).
- **Folosiți câte un fișier `.mmg` pentru fiecare sculă, cu setările implicite ale post-procesorului.** Suprimați în CamCraft operațiile celeilalte scule, selectați post-procesorul RichAuto DSP A11 și post-procesați câte un fișier **cu o singură sculă** pentru fiecare freză sau burghiu: `DRILL1.MMG` pentru `DR-0600`, apoi `MILL1.MMG` pentru `EM-0600-4FL`. Verificați setările programului și ale pendantului pentru originea de lucru dorită și pentru înălțimea de lucru sigură înainte de o **așchiere în gol** deasupra piesei de prelucrat. Condițiile pentru o schimbare manuală în cadrul unui singur program sunt precizate mai sus.

## Lista de capturi de ecran

Este disponibilă capturarea interfeței fără afișaj (headless). Următoarele imagini pentru ghid mai trebuie capturate și verificate:

- Semifabricatul paralelipipedic (`200 × 160 × 12 mm`), modelul suportului și originea `G54` din față-stânga
- Rampa elicoidală `2D Pocket1` și trecerile waterline concentrice în degajarea centrală
- Traseul pe perimetru `2D Contour1`, cu cele patru file de fixare de `8 mm` la ultima trecere
- Vedere `Simulate` + `Deviate` a îndepărtării materialului pentru suportul finisat cu file de fixare

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
