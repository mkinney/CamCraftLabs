+++
title = "Ordinea operațiilor"
description = "Cum să ordonați operațiile unei lucrări și cum vă ajută CamCraft să verificați ordinea."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Ordinea unui program este o decizie de prelucrare și este una dintre principalele competențe în CAM. Aceleași operații într-o ordine diferită pot așchia mai repede, pot asigura o fixare mai bună, pot lăsa o finisare mai frumoasă sau pot rupe o sculă. CamCraft post-procesează operațiile în ordinea în care le afișează browserul, deci ordinea pe care o alegeți este ordinea în care lucrează mașina.

## Principii și motivele lor

- **Mai întâi planarea.** Frezarea plană creează un singur punct de referință plan și un Z cunoscut. Fiecare adâncime care urmează este măsurată de la o suprafață pe care ați obținut-o prin așchiere, nu de la o tăietură brută de fierăstrău.
- **Degroșare înainte de finisare.** Degroșarea îndepărtează cea mai mare parte a materialului și lasă un adaos de prelucrare uniform. Trecerea de finisare așchiază apoi cu o sarcină mică și constantă, ceea ce menține constante devierea și uzura sculei și păstrează suprafața uniformă.
- **Așchieri grele cât timp piesa este rigidă.** Îndepărtați volumul mare de material cât timp semifabricatul este încă un bloc solid. Pereții subțiri, nervurile înalte și bosajele mici se lasă la urmă, deoarece, odată ce rămân izolate, se îndoaie, vibrează și se pot deplasa în timpul așchierii.
- **Mai întâi sculele mari, apoi sculele mici pentru ce au lăsat acestea.** O freză mare curăță repede, dar nu poate intra în colțurile strâmte. Una mai mică curăță apoi doar ceea ce rămâne, deci petrece puțin timp așchiind și are o uzură mai mică.
- **Găurile în etape.** Mai întâi punctați sau centruiți, pentru ca burghiul să pornească drept, apoi găuriți, apoi, după caz, alezați cu alezorul, alezați cu bara de alezat, filetați cu tarodul sau filetați cu freza de filetat. Alegerea între a găuri înainte sau după un buzunar în același loc depinde de evacuarea așchiilor și de străpungere: găurirea făcută prima îi oferă frezei pentru buzunar o gaură de pornire, iar găurirea făcută după înseamnă că burghiul întâlnește un fund plan în locul unuia întrerupt.
- **Teșiturile și debavurarea la urmă.** Teșiți o muchie numai după ce fețele care o formează sunt finisate, altfel trecerea următoare lasă o bavură nouă sau îndepărtează teșitura.
- **Schimbările de sculă față de gruparea pe elemente.** Executarea împreună a tuturor operațiilor pentru o sculă economisește schimbări de sculă. Executarea împreună a tuturor operațiilor pentru un element poate economisi repoziționări și păstrează degroșarea și finisarea elementului apropiate în timp. Nicio variantă nu câștigă întotdeauna: preferați mai puține schimbări, cu excepția cazului în care piesa se mișcă sau se răcește între trecerile care trebuie să se potrivească.
- **Grupați pe amplasări.** Executați în prima amplasare tot ce îi trebuie celei de-a doua pentru a fixa și a poziționa piesa: o față curată ca punct de referință, o muchie la echer, un alezaj de poziționare. Vedeți [Amplasări](@/guide/set-up/setups.md).
- **Strunjire.** Executați strunjirea frontală a capătului, degroșarea exteriorului, finisarea exteriorului, canalele, filetul, apoi retezarea. Executați lucrările interioare (găurire și alezare) înainte ca piesa să fie slăbită de canale adânci sau de o consolă lungă.
- **Prelucrare pe mai multe axe.** Grupați trecerile care au același unghi de înclinare sau de divizare și ordonați divizările astfel încât axa rotativă să aibă o cursă cât mai mică.

Acestea sunt obișnuințe, nu legi. O piesă subțire și lungă poate fi mai bine finisată la mijlocul programului, pentru a-și păstra rigiditatea, iar un material moale poate să nu aibă deloc nevoie de o finisare separată. Alegeți în funcție de piesa din fața dumneavoastră.

## Cum sprijină CamCraft ordinea

### Reordonarea

Trageți o operație în browser pentru a o muta sau apelați instrumentul MCP `reorder_operation` pentru a muta o operație înaintea sau după altă operație din aceeași amplasare. Ambele rulează aceeași comandă care poate fi anulată, deci o singură anulare revine asupra mutării. Mutarea unei operații într-o altă amplasare este refuzată: operația aparține unei singure amplasări, așa că în loc de aceasta creați-o acolo.

Ordinea este salvată împreună cu proiectul și este singura ordine a programului. Post-procesarea o citește, la fel și simularea și materialul rămas, deci ceea ce vedeți în browser este ceea ce se post-procesează și se simulează. Vedeți [Post-procesarea](@/guide/check-and-post/posting.md).

### Operațiile ulterioare le văd pe cele anterioare

Pentru tipurile de operații propriu-zise, vedeți [Operații](@/guide/operations/_index.md).

CamCraft execută așchierea semifabricatului progresiv, în ordinea din program, astfel încât o operație vede materialul lăsat de cele anterioare:

- **3D Pocket** are o opțiune **Rest roughing**: o succesiune finală de trepte care execută așchierea a ceea ce trecerile pe niveluri au lăsat neprelucrat, la jumătate din pas.
- Verificările **Drill** privind capacitatea de a ajunge și portscula citesc suprafața lăsată de operațiile anterioare ale amplasării. Găurirea după un buzunar este evaluată în raport cu fundul buzunarului, nu cu partea de sus inițială a semifabricatului.
- O amplasare nouă își poate prelua semifabricatul din ceea ce lasă în urmă amplasarea dinaintea ei, astfel încât verificarea, prelucrarea materialului rămas și verificările dispozitivului de prindere din acea amplasare văd piesa prelucrată. Vedeți [Transferul semifabricatului la amplasarea următoare](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Din această cauză, mutarea unei operații poate schimba ceea ce face alta. După o reordonare, regenerați operațiile de după ea și verificați rezultatul.

### Refuzuri care depind de ordine

CamCraft preferă să refuze decât să execute așchierea cu un program greșit (vedeți [Citirea unui refuz](@/guide/reference/refusals.md)). Unele refuzuri decurg din ordine, deoarece evaluează scula în raport cu materialul existent în acel moment:

- Un burghiu al cărui canal elicoidal nu ajunge la fundul găurii este refuzat cu un mesaj precum "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (scula ... canalul elicoidal ajunge la ... mm - dincolo de această limită coada avansează în semifabricat neprelucrat (o coliziune)). Deoarece verificarea citește semifabricatul lăsat de operațiile anterioare, mutarea burghiului după un buzunar care a coborât suprafața poate elimina refuzul, iar mutarea lui înaintea buzunarului îl poate readuce.
- O coadă sau o portsculă care se află în gol, deoarece o operație anterioară a amplasării a îndepărtat materialul de acolo, nu este incriminată. CamCraft reverifică fiecare incriminare a cozii sau a portsculei în raport cu ceea ce operațiile anterioare au lăsat în picioare, așa cum face pentru deplasări rapide și pătrunderi. O incriminare rămâne valabilă pentru o deplasare rapidă, pentru o mișcare înclinată și pentru prima mișcare a unui ciclu, precum și oriunde materialul anterior nu poate fi citit. O portsculă aflată deasupra unui material care este încă în picioare este în continuare refuzată.
- Un tarod este evaluat la miezul filetului. Un tarod al cărui pas este prea mare pentru a lăsa un miez este refuzat printr-un mesaj care îl numește ("tap leaves no thread core") (tarodul nu lasă miez de filet).

Și ordinea este evaluată. Un tarod sau o freză de filetat este verificată în raport cu semifabricatul lăsat de partea de program dinaintea sa: o gaură pe care nicio operație anterioară a amplasării nu a deschis-o suficient de adânc este refuzată printr-un mesaj care o numește ("the hole at (x, y) is not drilled yet") (gaura de la (x, y) nu este încă găurită). Ordonați astfel: punctare, găurire cu burghiul, apoi filetare sau tarodare, și folosiți simularea pentru confirmare.

O gaură străpunsă poate ieși în gol sub piesă. Când burghiul a trecut printr-o ureche într-un spațiu liber, cum ar fi spațiul dintre cele două urechi ale unei furci sau golul de sub o consolă, tarodul sau freza de filetat poate coborî în acel spațiu. Verificarea citește materialul pe care operațiile anterioare l-au lăsat în realitate deasupra găurii, nu doar suprafața de sus. Semifabricatul pe care niciun burghiu nu l-a deschis este în continuare refuzat.

### Simularea ca verificare

Parcurgeți pas cu pas **Simulate** în ordinea din program înainte de post-procesare și folosiți **Deviate** pentru a vedea unde a rămas material sau unde programul a tăiat în piesă. O ordine greșită se vede adesea mai întâi acolo: o sculă care execută așchiere în gol, o trecere de finisare care întâlnește un umăr gros, un burghiu care intră în semifabricat neprelucrat.

## Un exemplu rezolvat

O placă mică, 80 x 50 x 20 mm, cu un buzunar, patru găuri străpunse și o muchie exterioară teșită. O primă variantă, în ordinea în care au fost create operațiile:

| # | Operație | Instrument |
|---|---|---|
| 1 | Teșitură pe muchia exterioară | Freză de teșit de 90 de grade |
| 2 | Buzunar (finisare, adâncime completă) | Freză-deget de 6 mm |
| 3 | Patru găuri cu burghiul | Burghiu de 8 mm |
| 4 | Frezare plană a părții de sus | Freză frontală de 50 mm |
| 5 | Buzunar (degroșare) | Freză-deget de 12 mm |

După reordonarea cu browserul (sau cu `reorder_operation`):

| # | Operație | Instrument |
|---|---|---|
| 1 | Frezare plană a părții de sus | Freză frontală de 50 mm |
| 2 | Buzunar (degroșare) | Freză-deget de 12 mm |
| 3 | Buzunar (finisare) | Freză-deget de 6 mm |
| 4 | Patru găuri cu burghiul | Burghiu de 8 mm |
| 5 | Teșitură pe muchia exterioară | Freză de teșit de 90 de grade |

De ce a doua ordine este mai bună:

- Frezarea plană trece la început, astfel încât fiecare adâncime ulterioară se măsoară de la partea superioară obținută prin așchiere.
- Buzunarul este împărțit în degroșare, apoi finisare. Freza mare îndepărtează grosul materialului, iar cea mică doar curăță și face finisarea, în loc ca freza mică să facă totul.
- Găurile urmează după buzunar, astfel încât burghiul nu este întrerupt de un perete de buzunar rămas după degroșare, iar capacitatea lui de a ajunge este verificată față de suprafața care există acum.
- Teșitura se execută ultima, după ce sunt terminate suprafața frontală superioară și muchiile buzunarului pe care le teșește, astfel încât nicio trecere ulterioară nu lasă bavură pe ea.
- Sculele mari lucrează primele, iar finisarea delicată se face la sfârșit.

Pentru a trece de la prima listă la a doua, mutați "Face top" (frezarea suprafeței frontale superioare) și buzunarul de degroșare la început, apoi buzunarul de finisare și găurirea, iar "Chamfer outer edge" (teșitura muchiei exterioare) la sfârșit. Apoi simulați și verificați rezultatul înainte de post-procesare.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
