+++
title = "Operații de strunjire"
description = "Câte o secțiune pentru fiecare tip de strunjire: la ce servește, setările principale și valorile lor implicite, scula pe care o folosește și refuzurile pe care le veți întâlni cel mai probabil."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină este referința pentru tipurile din grupul **Turning** al panglicii de [operații](@/guide/operations/_index.md): Strunjire plană, Degroșare profil, Finisare profil, Degroșare canal, Finisare canal, Retezare, Filetare, Teșitură, Conicitate, Treceri multiple, Formă și Alezare. Panglica le afișează într-un document de strung sau mill-turn (scule antrenate). Pentru filele propriu-zise, consultați pagina respectivă; pentru ce înseamnă în general un refuz, consultați [Citirea unui refuz](@/guide/reference/refusals.md).

> **Două sensuri ale termenului "mill-turn".**
>
> - **Mill-turn (scule antrenate)**: un strung sau un centru de strunjire multitasking care și frezează, cu scule antrenate din revolver, de obicei cu o axă C și uneori cu o axă Y. Acesta este tipul de mașină pe care CamCraft îl numește **Mill-turn**: fișierul integrat `millturn.mch` (Multitasking 5-axis) și fila **Mill-turning** din panglică.
> - **Strunjire pe o mașină de frezat**: o mașină de frezat folosită ca strung. Piesa se rotește în arborele principal al mașinii de frezat, cuțitele de strung stau pe masa mașinii și fiecare sculă are propriul work offset. Modul de amplasare corespunzător este disponibil prin MCP, în urma cercetării din #2580. Permite strunjirea și o operație Drill (burghiu) pe centru, dar refuză frezarea și găurirea transversală cu burghiul. Fluxul complet de lucru în interfață și de post-procesare nu este încă disponibil.
>
> În acest ghid, "mill-turn" înseamnă întotdeauna tipul cu scule acționate.

Lungimile sunt în mm (inch într-un document în inch), avansurile în mm/min (in/min). Valorile implicite de mai jos sunt cele cu care pornește o operație nou creată: avans 1200, avans de pătrundere 300, înălțime de lucru sigură 25 deasupra părții de sus a semifabricatului, Top of Part Z (partea de sus a piesei) la partea de sus a modelului, înălțimea inferioară (Bottom of Part Z sau Parting Plane Z, planul de retezare) la partea de jos a modelului și toleranța 0.05. Strunjirea plană este excepția: începe de la partea de sus a semifabricatului și strunjește plan în jos până la partea de sus a modelului. O operație căreia i s-a schimbat tipul păstrează numerele pe care le avea deja.

Albastrul arată deplasarea sculei în operație; portocaliul întrerupt arată apropierea și retragerea; griul arată piesa de prelucrat. Aceste scheme nu sunt trasee NC generate și nu sunt la scară.

## Ce au în comun toate tipurile de strunjire

**Punctele de pornire și de ieșire.** Un tip de strunjire lucrează pe baza modelului rotit în jurul axei sale: limita lui este silueta proprie a profilului strunjit, citită între cele două înălțimi, iar setările de limitare (Boundary) nu se aplică. Fiecare tip, cu excepția filetării, acceptă un **Start point** și un **Exit point** în fila Geometry, fiecare fiind un punct în planul (Z, X) al strungului (MCP: `picks`, unde fiecare punct ales își indică `z`, iar raza se citește față de axa de strunjire). Prima trecere începe în punctul de pornire, iar ultima trecere se încheie cu ieșirea prin punctul de ieșire. Dacă nu este indicat niciun punct, traseul este același ca înainte. Filetarea își păstrează propria regulă de pornire. Un punct care nu poate fi folosit este refuzat cu un mesaj care numește operația și punctul:

- Strunjire plană, Degroșare profil, Finisare profil, Teșitură, Conicitate și Treceri multiple (tipurile cu plăcuță cu rază la vârf): punctul trebuie să fie în aer, în afara materialului, deplasarea rapidă spre și dinspre el nu trebuie să traverseze bara, iar avansul dintre punct și așchiere trebuie să țină vârful cuțitului în afara piesei. Un punct imposibil este refuzat cu un mesaj care îl numește.
- Degroșare canal și Finisare canal: regula lamei verifică lățimea lamei, nu un singur cerc. Sunt refuzate toate acestea: un punct aflat în interiorul razei barei sau înaintea capătului liber al barei cu jumătate din lățimea lamei, o deplasare rapidă care traversează bara, un avans a cărui bandă atinge piesa plus adaosul care trebuie lăsat (astfel încât o latură a lamei ar trece printr-un perete al canalului), un avans care nu vine în lungul lamei și un punct pe un traseu al lamei care are un arc.
- Retezarea păstrează centrul tăieturii, ambele flancuri ale lamei și bucata selectată; verificarea finală a tăieturii se face pe întregul traseu. Strunjirea de formă păstrează profilul bombat și așchierea radială la fiecare adâncitură, iar o schimbare în Z se face prin aer, în afara materialului, la raza selectată. Alezarea preia o rază pe apropierea sau retragerea radială dintre vârful cuțitului centrat și perete și, la raza vârfului cuțitului centrat, o cotă Z de-a lungul traseului axial. Alezarea verifică vârful cuțitului, capul și coada față de piesă, de semifabricatul brut și de așchierile deja efectuate și refuză un traseu diagonal pe care nu îl poate demonstra ca sigur. Verificarea întregii plăcuțe include dispozitivele de prindere fixe și bacurile în rotație, iar post-procesarea o repetă față de poziția curentă a dispozitivului de prindere. Un punct ales poate fi refuzat lângă o treaptă locală, deoarece anvelopa distanței libere a tipurilor exterioare este conservatoare.

**Scula.** Fiecare tip își verifică tipul de sculă: Strunjire plană, Degroșare profil, Finisare profil, Teșitură, Conicitate și Treceri multiple folosesc o plăcuță din carburi metalice pentru strunjire; Degroșare canal, Finisare canal și Retezare, o lamă de canelare; Filetare, o plăcuță de filetat; Formă, o sculă de formă; Alezare, o bară de alezat. O sculă nepotrivită este refuzată cu un mesaj care o numește ("'<tool>' is a <kind>; a <operation> operation cuts with a ..." (scula numită este de alt tip decât cel folosit de operație pentru așchiere)). Raza la vârf a plăcuței, lățimea lamei, lățimea și unghiul profilului de filet ale plăcuței de filetat, precum și lățimea benzii și raza bombamentului sculei de formă se setează la sculă, nu la operație.

**Axa arborelui principal.** Strungul programează fiecare diametru în jurul axei Z globale, prin work offset. O piesă a cărei axă este înclinată față de Z global sau este decalată față de origine cu mai mult decât poate scrie post-procesorul este refuzată, înainte de generare și din nou la post-procesare: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (axa de revoluție a piesei nu este arborele principal al strungului: este înclinată față de Z global; aliniați axa piesei cu Z global și mutați work offset-ul pe ea).

**Viteza de așchiere și avansul pe rotație.** O plăcuță din carburi metalice pentru strunjire, o lamă de canelare, o sculă de formă sau o bară de alezat poate avea date de strunjire indicate în pagina sculei: **Surface speed** (m/min, ft/min într-un document în inch), **Feed per rev** (mm/rev) și propria valoare **Max rpm**. Când acestea sunt indicate, pentru fiecare tip de strunjire, cu excepția filetării, post-procesorul scrie viteză de așchiere constantă (G96); fără ele, este scrisă turația sculei (G97). Filetarea rulează întotdeauna cu turație constantă: o trecere sincronizată are nevoie de ea. Sugestia din fila Feeds citește diametrul de rotire al semifabricatului; odată aplicată, stabilește avansurile în mm/min care se post-procesează ca avansul pe rotație din tabel.

**Plafonul de rpm.** O amplasare poate specifica turația maximă nominală (rpm) a platoului cu bacuri sau a bucșei elastice (rândul pentru prinderea piesei de pe pagina Setups). Viteza de așchiere constantă este limitată la cea mai mică dintre limita mașinii, cea a sculei și această limită. O secțiune cu turație constantă care depășește această limită este refuzată de post-procesor, niciodată plafonată în tăcere: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Portscula.** Corpul unei scule ținute pe strung este verificat la fiecare mișcare față de semifabricat, așa cum se află acesta în acel moment; numai amprenta așchietoare poate atinge materialul.

**Nu pe arborele principal al piesei.** Un post-procesor de strung rotește piesa pentru tipurile de strunjire și pentru o operație Drill (burghiu) pe axa arborelui principal. Un tip de frezare trimis la un post-procesor de strung este refuzat ("a <kind> operation would be posted on the work spindle
- ..."), cu excepția cazului în care traseul său specifică un unghi C: aceasta este o prelucrare cu scule antrenate, cu scula în rotație și piesa ținută pe C.

## Strunjire plană

<!-- catalog:examples:start -->
**Exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Vedere laterală a trecerilor radiale de strunjire plană la capătul unei bare în rotație.](../../../operation-paths.svg#Facing)

**Pentru:** strunjirea plană a capătului barei, perpendicular pe axă, avansând în trepte de la partea de sus a piesei până la planul de strunjire plană. Alegeți-o pentru a curăța capătul înainte de profilare; un tip de profil strunjește de-a lungul barei, nu pe capătul ei.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z plan de strunjire plană | 25 deasupra părții de sus a semifabricatului / partea de sus a semifabricatului / partea de sus a modelului |
| Înălțimi | Adâncime de așchiere (pătrundere axială pe treaptă) | 0.5 |
| Treceri | Toleranță | 0.05 |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

Adâncimea de așchiere trebuie să rămână sub dublul razei la vârf a plăcuței din carburi metalice, altfel creasta dintre trepte ar rămâne.

**Refuzuri frecvente:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (o adâncime de așchiere de ... depășește capacitatea de a ajunge a vârfului sculei așchietoare ... - micșorați adâncimea de așchiere); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (strunjirea plană este un arc, nu o linie - o rază la vârf de ... este un punct matematic, iar un punct nu poate strunji plan); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (nimic de strunjit plan - planul de strunjire plană se află la nivelul sau deasupra părții de sus atât a piesei, cât și a semifabricatului ei); "the facing ladder would run ... stations - the stepdown is far too fine ..." (scara de strunjire plană ar avea ... poziții - adâncimea de așchiere este mult prea mică ...).

## Degroșare profil

<!-- catalog:examples:start -->
**Exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Vedere laterală a trecerilor succesive de degroșare în exteriorul unui profil strunjit.](../../../operation-paths.svg#ProfileRough)

**Pentru:** degroșarea profilului exterior, coborând pe o scară de trepte radiale și lăsând un strat subțire pentru o trecere de finisare. Alegeți-o înainte de Finisare profil; alegeți Multi-Pass pentru degroșare și finisare într-o singură operație.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Înălțimi | Adâncime de așchiere (strat radial pe treaptă) | 0.5 |
| Înălțimi | Adaos de prelucrare de lăsat | 0.25 |
| Treceri | Toleranță | 0.05 |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

Scula intră prin pătrundere la un capăt al ferestrei și iese prin alunecare la celălalt.

Degroșare profil acceptă o piesă de revoluție cu un con și umeri perpendiculari. O generare care refuza un astfel de model deoarece normalele sale nu aveau o axă de rotație comună reajustează acum punctul comun al normalelor fațetelor, în limita toleranței obișnuite de distanță, și folosește reajustarea numai când fiecare contact inițial rămâne în această toleranță. Verificările de orientare și de refuz își păstrează limitele, iar o piesă cu o proeminență mare în afara axei este în continuare refuzată printr-un mesaj care o numește.

**Refuzuri frecvente:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (o adâncime de așchiere de ... depășește capacitatea de a ajunge a vârfului sculei așchietoare: o bilă cu raza ... curăță un strat gros de ... - micșorați adâncimea de așchiere); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (un adaos de semifabricat de lăsat de ... este semifabricat de îndepărtat - profilul însuși revine trecerii de finisare ...); "nothing to turn - the height window holds no length of the bar" (nimic de strunjit - fereastra de înălțime nu cuprinde nicio lungime din bară); "the roughing ladder holds no rung" (scara de degroșare nu conține nicio treaptă); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (scara de degroșare ar avea ... trepte radiale - adâncimea de așchiere este mult prea ...).

## Finisare profil

<!-- catalog:examples:start -->
**Exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Vedere laterală a unei treceri de finisare de-a lungul unui profil strunjit.](../../../operation-paths.svg#ProfileFinish)

**Pentru:** o singură parcurgere a profilului finit cu vârful sculei așchietoare, adică al plăcuței din carburi metalice. Alegeți-o după Degroșare profil (sau după un semifabricat deja apropiat de forma finală).

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Treceri | Toleranță | 0.05 |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

Nu există adâncime de așchiere: modelul de prelucrare este o singură parcurgere.

**Refuzuri frecvente:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (profilarea este un arc, nu o linie - o rază la vârf de ... este un punct matematic, iar un punct nu poate urmări un profil); "nothing to turn - the height window holds no length of the bar" (nimic de strunjit - fereastra de înălțime nu cuprinde nicio lungime din bară); "the turned profile has nothing to ride" (profilul strunjit nu are nimic de urmărit).

## Degroșare canal

<!-- catalog:examples:start -->
**Exemple**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Vedere laterală a pătrunderilor succesive ale lamei de-a latul unui canal.](../../../operation-paths.svg#GrooveRough)

**Pentru:** executarea unui canal cu o lamă de canelare, pătrundere cu pătrundere, lăsând un strat subțire pe pereți și pe fund. Alegeți-o în locul operației Degroșare profil acolo unde profilul are o degajare (un canal în care vârful sculei așchietoare al unei plăcuțe din carburi metalice nu are capacitatea de a ajunge); terminați cu Finisare canal.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Înălțimi | Adâncime de așchiere | 0.5 |
| Înălțimi | Adaos de prelucrare de lăsat | 0.25 |
| Treceri | Toleranță | 0.05 |
| Avansuri | Avans de pătrundere | 300 |

Lățimea lamei este lățimea tăieturii: canalul se execută prin așchiere la centre succesive de-a latul ferestrei.

**Refuzuri frecvente:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (fereastra are lungimea ..., iar lama lățimea ... - fereastra este mai îngustă decât lama: un canal nu încape unde a fost cerut); "a blade of width ... cuts no band ..." (o lamă cu lățimea ... nu produce nicio bandă de așchiere ...); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (un adaos de semifabricat de lăsat de ... este semifabricat de îndepărtat - fundul este fundul; un adaos negativ nu există); "grooving needs a positive stepdown" (canelarea necesită o adâncime de așchiere pozitivă); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (parcurgerea centrelor ar depăși ... treceri - lama este mult prea îngustă pentru fereastră ...).

## Finisare canal

<!-- catalog:examples:start -->
**Exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Vedere laterală a pătrunderilor lamei până la fundul finit al canalului.](../../../operation-paths.svg#GrooveFinish)

**Pentru:** o pătrundere pentru fiecare centru până la fundul canalului, fără adaos. Alegeți-o după Degroșare canal.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Treceri | Toleranță | 0.05 |
| Avansuri | Avans de pătrundere | 300 |

**Refuzuri frecvente:** refuzurile operației Degroșare canal privind fereastra și lama, precum și "nothing to groove - the height window holds no length of the bar" (nimic de canelat - fereastra de înălțime nu cuprinde nicio lungime din bară).

## Retezare

<!-- catalog:examples:start -->
**Exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Vedere laterală a unui traseu radial de retezare spre axa arborelui principal.](../../../operation-paths.svg#Part)

**Pentru:** retezarea piesei finite din bară cu o lamă de canelare, la planul de retezare. Scara coboară pe întreaga înălțime a barei, iar ultima treaptă aduce vârful pe axă. Alegeți-o ultima.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z plan de retezare | 25 deasupra părții de sus a semifabricatului / partea de jos a modelului |
| Înălțimi | Adâncime de așchiere (pătrundere radială pe treaptă) | 0.5 |
| Treceri | Toleranță | 0.05 |
| Treceri | Piesa este | Bucata retezată |
| Treceri | Semifabricat păstrat în spate | 0 |
| Avansuri | Avans de pătrundere | 300 |
| Alimentator de bară | Încărcare bară înainte de așchiere / Avansare bară | dezactivat / Opritor alimentator |
| Alimentator de bară | Descărcare piesă după așchiere / Transfer pe arborele secundar | dezactivat / dezactivat |
| Alimentator de bară | Buget pentru palpator | Dezactivat |

**The part is** selectează care bucată este piesa finită. **Cut-off piece** păstrează bucata retezată de la capătul liber. **Chuck piece** păstrează bucata din platoul cu bacuri și retează un ciot de la capătul liber. Întreaga tăietură rămâne pe partea de deșeu a planului de retezare.

**Back stock** depărtează întreaga tăietură de planul de retezare. Piesa păstrează această cantitate de material pe suprafața frontală, pentru o trecere ulterioară de strunjire plană. Zero așază flancul lamei pe plan.

Fila alimentatorului de bară (Bar feeder) nu modelează niciun traseu de sculă: ea stabilește ce semnalează programul post-procesat în jurul așchierii. **Transfer to sub-spindle** este refuzat la poarta programului pe o mașină care nu declară un al doilea arbore principal. Un **Probe budget** introduce în program o măsurare a piesei finite și blochează post-procesarea când există material deasupra modelului peste acest buget.

**Refuzuri frecvente:** "nothing to part - the parting plane stands off the end of the bar" (nimic de retezat - planul de retezare se află în afara capătului barei); "nothing to part - the parting plane stands in the air past the bar's top" (nimic de retezat - planul de retezare se află în aer, dincolo de partea de sus a barei); "parting needs a positive stepdown" (retezarea necesită o adâncime de așchiere pozitivă).

## Filetare

<!-- catalog:examples:start -->
**Exemple**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Vedere a trecerilor elicoidale sincronizate de filetare pe o bară în rotație.](../../../operation-paths.svg#Threading)

**Pentru:** filetarea cu un singur vârf a unui filet modelat (o secțiune în V de revoluție) cu o plăcuță din carburi metalice pentru filetare, în treceri de adâncime crescătoare. Fiecare trecere se deplasează spre platoul cu bacuri.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Treceri | Toleranță | 0.05 |
| Treceri | Pasul filetului | 2 |
| Treceri | Adâncime | 1.08 |
| Treceri | Pătrundere pe trecere | 0.4 |
| Treceri | Sensul filetului | Filet dreapta |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

Unghiul profilului în V provine de la sculă (unghiul său de formă), nu de la operație. Filetul dreapta se post-procesează cu M03; filetul stânga cu M04, cu plăcuța din carburi metalice montată pentru rotație inversă. Pentru filetare, post-procesorul emite o turație constantă (G97).

**Repeat each depth**, dezactivată implicit în fila Passes, repetă fiecare trecere de degroșare la aceeași adâncime, pe același flanc și în aceeași fază a elicei. Nu repetă trecerile de finisare și nici trecerile de netezire de la fundul filetului. Ieșirea G32/G33 conține aceste treceri repetate; ciclurile G76 Fanuc și Tormach PathPilot refuză opțiunea, deoarece ciclurile lor execută așchierea la fiecare adâncime de degroșare o singură dată.

Cu opțiunea de post-procesor Fanuc **G76**, adaosul de prelucrare pentru finisare și numărul de treceri de netezire descriu trecerile verificate. Filetul metric implicit scrie acum `R0.4`, în loc de `R0`, pentru a evita o trecere suplimentară la adâncimea completă. G32 rămâne ieșirea implicită. G76 refuză pătrunderea alternantă, un filet dintr-o singură trecere sau un unghi de flanc dublat diferit de 0, 29, 30, 55, 60 sau 80 de grade. Refuză, de asemenea, o succesiune de treceri cu valori rotunjite care nu poate corespunde numărului de treceri verificat. Acestea sunt verificări software; comportamentul G76 Fanuc pe flanc necesită încă o rulare de probă pe comanda CNC. Citiți programul și confirmați ciclul comenzii CNC înainte de prelucrare.

Nucleul de calcul al filetului refuză un pas, o adâncime sau o pătrundere care nu este finită și pozitivă, precum și un avans sau un avans de pătrundere care nu este finit, și le numește în mesaj. Nu scrie mișcări pentru acestea.

**Refuzuri frecvente:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (nimic de filetat: în fereastră nu există niciun gol coborât de la suprafața barei; filetarea execută prin așchiere un filet MODELAT); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (plăcuța din carburi metalice este prea lată pentru pas: V-ul este mai lat decât canalul a cărui așchiere i s-a cerut); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (un filet cu această adâncime, pe o bară cu această rază la creastă, trece dincolo de axă); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (în limita propriei toleranțe, golul filetului nu se poate deosebi de creastă; măriți adâncimea filetului sau strângeți toleranța); "the bar's axis stands ... degrees off the spindle ..." (axa barei este înclinată față de arborele principal); "the thread would run more than ... turns ..." (filetul ar avea prea multe spire); "threading needs a positive pitch" (filetarea necesită un pas pozitiv) (sau o adâncime, sau o pătrundere pozitivă).

## Teșitură

<!-- catalog:examples:start -->
**Exemple**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Vedere laterală a unei treceri de strunjire peste o teșitură modelată.](../../../operation-paths.svg#Chamfering)

**Pentru:** parcurgerea cu o plăcuță din carburi metalice pentru strunjire, la un unghi indicat, a unei teșituri pe care modelul o are deja. Alegeți-o în locul operației de finisare a profilului (Profile Finish) pentru a prelucra prin așchiere un singur con modelat, separat, într-o fereastră îngustă.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Treceri | Toleranță | 0.05 |
| Treceri | Unghi față de cilindru | 45° |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

**Refuzuri frecvente:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (în această fereastră modelul nu este o teșitură cu unghiul cerut: suprafața lui se abate de la conul definit; modelați fața teșiturii sau îngustați fereastra la ea); "a chamfer of ... degrees is a face - facing is its own kind" (o teșitură cu acest unghi este o suprafață frontală; strunjirea plană este un tip separat); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (o teșitură cu acest unghi este un cilindru; acest tip de operație lucrează numai cu conuri).

## Conicitate

<!-- catalog:examples:start -->
**Exemple**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Vedere laterală a unei treceri de strunjire de-a lungul unei conicități modelate.](../../../operation-paths.svg#TaperTurning)

**Pentru:** parcurgerea cu o plăcuță din carburi metalice pentru strunjire a unei conicități modelate, între două diametre indicate.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Treceri | Toleranță | 0.05 |
| Treceri | Diametru inferior / Diametru superior | 20 / 16 |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

Diametrele sunt o promisiune pe care modelul trebuie să o respecte în limita toleranței.

**Refuzuri frecvente:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (modelul nu este conul definit: suprafața lui se abate de la linia conicității; faceți degroșarea barei în apropierea ei sau includeți conul în profilul modelului); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (acest diametru nu este o dimensiune: capetele conicității se află pe axă sau ...); "a taper that stands on the axis at both ends is a line, not a part ..." (o conicitate cu ambele capete pe axă este o linie, nu o piesă).

## Treceri multiple

<!-- catalog:examples:start -->
**Exemple**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Vedere laterală a trecerilor de degroșare și de finisare de-a lungul unui profil strunjit.](../../../operation-paths.svg#MultiPassTurning)

**Pentru:** degroșarea și finisarea profilului exterior într-o singură operație: treptele de degroșare a profilului (Profile Rough), apoi treceri de finisare care își împart adaosul rămas. Alegeți-o în locul perechii formate din degroșarea profilului (Profile Rough) și finisarea profilului (Profile Finish) atunci când o singură sculă le face pe amândouă.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Treceri | Toleranță | 0.05 |
| Treceri | Adâncime de așchiere | 0.5 |
| Treceri | Adaos de prelucrare de lăsat | 0.25 |
| Treceri | Treceri de finisare | 3 |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

**Refuzuri frecvente:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (strunjirea cu treceri multiple fără nicio trecere de finisare lasă adaosul de semifabricat neprelucrat; finisarea este cea care realizează profilul); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (atâtea treceri de finisare înseamnă o secvență de lustruire, nu un program de strunjire; acest tip de operație limitează numărul de trepte); refuzurile operației de degroșare a profilului (Profile Rough) privind adâncimea de așchiere și adaosul de semifabricat lăsat.

## Formă

<!-- catalog:examples:start -->
**Exemple**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Vedere laterală a unei scule de formă care plonjează într-un canal curbat.](../../../operation-paths.svg#FormTurning)

**Pentru:** executarea prin plonjare a unei forme modelate (un canal de revoluție cu fundul curbat) cu o sculă de formă a cărei bombare rectificată corespunde acesteia. Alegeți-o în locul operației de degroșare a canalului (Groove Rough) atunci când fundul este un arc pe care îl are scula de formă.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Treceri | Toleranță | 0.05 |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

Nu există nicio adâncime de setat: modelul o indică, iar bombarea provine de la sculă.

**Refuzuri frecvente:** "nothing to form - no surface stands ... down from the bar in this window ..." (nimic de format: în această fereastră nicio suprafață nu se află coborâtă față de bară); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (o bombare cu această rază nu este deloc un arc; un fund plat corespunde unei lame late); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (lățimea rectificată depășește capacitatea de a ajunge a propriei bombări; rectificați mai îngust sau cu o bombare mai puțin adâncă); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (fereastra conține mai multe suprafețe de formă decât poate programa nucleul într-o singură operație; împărțiți fereastra); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (bombarea care se potrivește golului ajunge pe axă sau o depășește; aceasta este o gaură, iar găurile se prelucrează prin alezare).

## Alezare

<!-- catalog:examples:start -->
**Exemple**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Vedere laterală a unei bare de alezat care urmează peretele unei găuri existente.](../../../operation-paths.svg#BoringTurning)

**Pentru:** strunjirea peretelui interior al unei găuri pe care piesa o are deja, cu o bară de alezat care parcurge peretele cu vârful sculei așchietoare. Alegeți-o pentru un diametru interior pe care îl are modelul; acolo unde modelul este plin pe axă, operația refuză, deoarece alezarea nu găurește cu burghiul.

| Filă | Setare | Implicit |
|---|---|---|
| Înălțimi | Înălțime de lucru sigură Z / Z partea de sus a piesei / Z partea de jos a piesei | 25 deasupra părții de sus a semifabricatului / partea de sus a modelului / partea de jos a modelului |
| Treceri | Toleranță | 0.05 |
| Avansuri | Avans / Avans de pătrundere | 1200 / 300 |

Dimensiunea pe care o păstrează alezajul provine din raza la vârf a barei, setată la sculă.

**Refuzuri frecvente:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nimic de alezat: în fereastră nu există golul deschis al niciunei găuri; în poziția indicată axa este în metal plin, iar găurirea nu ține de această operație); "the window's bottom stands within the nose's reach of the hole's floor ..." (partea de jos a ferestrei se află în limita capacității de a ajunge a vârfului sculei așchietoare față de fundul găurii); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (partea de sus a ferestrei se află în limita capacității de a ajunge a vârfului sculei așchietoare față de un plafon; coborâți Z superior la valoarea indicată sau mai jos); "nothing to bore - the window holds no wall off the axis" (nimic de alezat: fereastra nu conține niciun perete în afara axei).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
