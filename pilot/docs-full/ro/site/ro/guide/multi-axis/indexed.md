+++
title = "Prelucrare cu divizare: 3+1 și 3+2"
description = "Rotiți masa rotativă la un unghi fix, apoi executați așchierea cu operații obișnuite pe 3 axe."
weight = 2
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Prelucrarea cu divizare ține axele rotative nemișcate în timp ce scula așchiază. Scula sau piesa este menținută într-o singură orientare pe toată durata operației, astfel încât așchierea în sine este o prelucrare obișnuită pe 3 axe. Folosiți-o pentru mai multe fețe ale suprafeței unei piese într-o singură prindere, pentru a ajunge la o față a suprafeței înclinată și pentru a putea folosi scule mai scurte la detalii adânci.

CamCraft are un singur element de comandă pentru ambele variante: grupul **Tilted plane (3+2)** de pe o operație plană. Nu este un mod separat al mașinii.

## Configurare

1. Montați un fișier de mașină cu axa rotativă de care aveți nevoie (consultați [lista fișierelor livrate](@/guide/multi-axis/_index.md)).
2. Adăugați o operație plană. Acceptă înclinarea: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer și Circular. Găurirea, operațiile 3D și cele de prelucrare pe mai multe axe, strunjirea, Trochoidal Slot, Probe și Plasma nu au această opțiune.
3. În proprietățile operației bifați **Tilted plane (3+2)**. Setați **Tool axis A** și **Tool axis B** (în grade) și **Plane origin** X, Y și Z (punctul în care este ancorat planul de așchiere, în mm în coordonate globale). La crearea comenzii, A este limitat la -90..90, iar B la -180..180; orice altă valoare este refuzată. C rămâne la latitudinea mașinii.
4. Fiecare mișcare a operației păstrează aceeași orientare. Selecțiile, compensările (offset) și contururile de delimitare ale operației sunt citite în planul înclinat, cu X și Y proprii ale planului.

Fiecare operație are propria înclinare, deci o singură prindere poate conține mai multe divizări: setați o înclinare diferită pe fiecare operație. Schimbarea înclinării este o editare obișnuită de parametru, care poate fi anulată.

**3+1** este o înclinare cu A setat și B la zero pe o mașină cu o singură masă rotativă A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** setează atât A, cât și B pe o mașină cu două axe rotative (`tilthead.mch`).

## Work offset-ul la fiecare divizare

Pe o mașină cu axă rotativă de masă, work offset-ul este amplasat în sistemul de coordonate al prinderii, iar post-procesorul pentru divizare rotește masa mașinii în jurul liniei de centru a axei rotative. `tormach.cps` și `haas.cps` își scriu traseul înclinat în sistemul de coordonate divizat, deci Y0 și Z0 ale work offset-ului trebuie să se afle pe linia de centru a axei A; fiecare precizează acest lucru într-o notă la prima divizare. Verificarea rotirii la divizare pornește de la aceeași presupunere: originea WCS se află pe linia axei rotative. O prindere a cărei origine WCS este în altă parte (o primă latură cu zeroul de lucru pe partea de sus a semifabricatului) specifică distanța dintre origine și pivot, iar verificarea măsoară de acolo ([Rotirea la divizare](@/guide/multi-axis/checks.md#index-swing)).

Modul în care o divizare este post-procesată depinde de post-procesor:

- `tormach.cps` scrie doar A, ca `G0 A..` după o retragere la Z sigur al mașinii, la începutul unei secțiuni. Pe o față a suprafeței prelucrată cu divizare nu scrie niciun cuvânt A pe o mișcare de așchiere. Refuză o înclinare B sau C, un A dincolo de cursa declarată, un arc sub o înclinare (un traseu înclinat este format din coarde), o mișcare care rotește A și nu este un `G0` / `G1` drept, precum și o înclinare pe o mașină fără axa A în jurul lui X. Un A care se rotește în interiorul unei operații este scris în `G93` (vedeți [4 axe continuu](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` scrie A în același mod, ca `G53 G0 Z` la Z sigur al mașinii și apoi `G0 A..` singur, la începutul unei secțiuni, cu `M11` înaintea lui și `M10` după el când opțiunea **Use rotary brake codes** este activată. Readuce A la 0 la sfârșitul programului. Refuză o înclinare B sau C, un A dincolo de cursa declarată, un arc, un ciclu fix sau o mișcare de palpator pe un A divizat ori pe o mișcare care rotește A, un A care se rotește în interiorul unei operații pe o mașină care nu declară o viteză pentru A, precum și o înclinare pe o mașină fără axa A în jurul lui X. Un A care se rotește în interiorul unei operații este scris în `G93` (vedeți [4 axe continuu](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` și `doosan-dnm.cps`, cu `machine.rtcp` adevărat, activează `G43.4` și scriu unghiurile (vedeți [Mașini, cinematică și TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` acceptă prelucrarea AC divizată cu două axe rotative pe masa mașinii (table-table), cu date de pivot măsurate. Refuză mișcarea rotativă simultană. Folosiți masa basculantă (trunnion) din exemplu numai după ce ați înlocuit cotele ei inventate cu valori măsurate.
- Celelalte post-procesoare refuză înclinarea.

## Un DXF într-o prindere 3+2

Când o a doua prindere preia semifabricatul din model și îl rotește printr-o aliniere a piesei (de exemplu A -90), vechea față a suprafeței superioare a semifabricatului stă pe o latură. `import_dxf` în acea prindere așază profilul pe planul superior propriu al prinderii: înălțimea este cel mai mare Z al semifabricatului rotit în sistemul prinderii, adică partea de sus a semifabricatului pe care o arată `get_job`. Planul trebuie să fie orizontal în sistemul prinderii, deci rotirea este numai în jurul lui Z. Originea XY și rotirea în jurul lui Z sunt cele ale semifabricatului dinaintea alinierii, astfel încât alinierea nu deplasează profilul. Un semifabricat din model care este înclinat fără o aliniere care să explice înclinarea, precum și un semifabricat fără o parte superioară finită, sunt refuzate, iar mesajul le numește. `import_svg`, `insert_text` și `insert_outline_text` indică același motiv când semifabricatul nu are o parte superioară plană. Un semifabricat drept și fiecare prindere simplă în 3 axe își păstrează amplasarea.

## Ce se verifică

- Verificarea mașinii la post-procesare: o înclinare pe o mașină care nu declară nicio axă rotativă de înclinare, un unghi în afara cursei unei axe rotative și o poziție la care singura axă rotativă a mașinii nu are capacitatea de a ajunge sunt numite fiecare și blochează post-procesarea.
- Compensarea frezei în comanda CNC nu se aplică unui contur înclinat (2D Contour): alegeți **In computer**.
- Coada sculei și portscula față de piesă și de dispozitivele de prindere, de-a lungul mișcărilor înclinate.
- Balansul la divizare: vedeți [Verificări](@/guide/multi-axis/checks.md).

![Exemplu nesigur CamCraft de frezare plană divizată, cu avertismente de pătrundere nedorită peste o piesă de prelucrat dreptunghiulară](../../../images/guide/op-indexed-3plus2.png)

**Exemplu nesigur. Nu post-procesați și nu prelucrați.** Captura de ecran arată un traseu anterior pentru `Indexed Face1` din `examples/guide-multiaxis.camproj`. Arată **30 de avertismente de pătrundere nedorită**, unde freza intră în suprafața de finisare protejată, și **1 avertisment de primă deplasare rapidă prea joasă**. După o schimbare de sculă, prima deplasare rapidă poate traversa orice parte a semifabricatului. În captura de ecran, cel mai înalt colț este la 11.114 mm de originea planului, de-a lungul axei sculei înclinate, iar înălțimea de lucru sigură este de numai 10 mm de-a lungul acelei axe.

Operația salvată setează acum înălțimea de lucru sigură la 34 mm și Top Z la 30 mm, cu o adâncime de așchiere de 1.5 mm. În referința de înălțime a operației, cel mai înalt colț al semifabricatului este la 31.114 mm. Prima așchiere îndepărtează cel mult 1.114 mm din semifabricat, iar înălțimea de lucru sigură este deasupra acelui colț. Traseul regenerat are în continuare **51 de avertismente de pătrundere nedorită**, unde traversează suprafața de finisare protejată. Post-procesorul refuză proiectul cât timp aceste avertismente rămân.

Pentru o prindere de prelucrare, setați înălțimea de lucru sigură deasupra semifabricatului și a tuturor dispozitivelor de prindere. Aliniați planul înclinat și originea lui cu fața a suprafeței dorită, apoi corectați adâncimea de așchiere și limitarea de așchiere astfel încât freza să ocolească modelul finisat protejat. Regenerați traseul sculei și verificați că nu există avertismente de pătrundere nedorită sau de coliziune înainte de post-procesare sau prelucrare. Un program cu orientare setată pe care simularea semifabricatului îl raportează ca "not judged" (neevaluat) nu a trecut o verificare de siguranță. Vedeți [Verificări](@/guide/multi-axis/checks.md).

## Rețetă: un bloc cu trei fețe, 3+1

Pe o mașină cu o masă a mașinii rotativă pe A (de exemplu, fișierul Tormach microARC 4).

1. Fixați blocul cu bride pe masa rotativă și așezați work offset pe linia ei de centru.
2. Op 1: 2D Pocket sau Face pe partea de sus, fără înclinare (A0).
3. Op 2: copiați-o, bifați **Tilted plane (3+2)**, A = 90, B = 0 și setați Plane origin (originea planului) în punctul de pe acea față a suprafeței.
4. Op 3: la fel, cu A = -90.
5. Rulați fiecare operație, apoi Post.

Pe o masă a mașinii cu o singură axă A, această setare pentru plan înclinat are capacitatea de a ajunge la unghiuri A de la -90 la 90 de grade. Pentru a ajunge la fața opusă a piesei, folosiți o a doua prindere cu alinierea piesei **Flip over X**. În acea prindere aliniată, folosiți operații plane fără plan înclinat; combinarea alinierii prinderii cu un plan înclinat este refuzată.

## Rețetă: o gaură înclinată, 3+2

Operația Drill (găurire) din CamCraft nu are înclinare, așa că o gaură care nu este verticală se prelucrează prin așchiere ca un cerc: pe o mașină cu cap basculant, adăugați o operație **Circular** (un buzunar circular cu centrul și raza declarate), bifați **Tilted plane (3+2)**, setați A și B astfel încât axa sculei să fie orientată de-a lungul găurii, setați Plane origin (originea planului) în punctul de intrare al găurii și setați adâncimea. Un ciclu de găurire în unghi nu este implementat.

## Neimplementat

- Cicluri de găurire înclinate.
- Evaluarea unui program înclinat în simularea semifabricatului: un program cu orientare setată este raportat explicit, pe nume, ca "not judged" (neevaluat), în loc să fie evaluat ca și cum scula ar sta vertical. Verificările de mai sus privind capacitatea de a ajunge și coada sculei rulează în continuare.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
