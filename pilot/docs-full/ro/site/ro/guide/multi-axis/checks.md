+++
title = "Verificări la prelucrarea pe mai multe axe"
description = "Capacitatea de a ajunge și cursa, toleranța de înclinare, coliziunea sculei și a portsculei, rotirea la divizare și ce este refuzat sau doar semnalat cu avertisment."
weight = 5
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Orice lucru pe care o verificare îl semnalează ca nesigur blochează post-procesarea. Verificările de mai jos rulează pentru prelucrarea pe mai multe axe. Fiecare spune ce acoperă și ce nu acoperă.

## Verificarea mașinii: capacitatea de a ajunge și cursa pe fiecare axă

Înainte de post-procesarea unui program, verificarea mașinii evaluează mișcările din cache ale fiecărei operații față de fișierul mașinii montate, cu câte o propoziție pentru fiecare problemă. Pentru mișcările înclinate și cele cu axe rotative, ea spune:

- mișcarea înclină scula, dar mașina nu declară nicio axă rotativă de înclinare;
- mișcarea comandă o literă de axă rotativă pentru care mașina nu declară nicio axă;
- unghiul comandat este în afara cursei acelei axe rotative (se afișează intervalul);
- o singură axă rotativă în jurul lui X nu are capacitatea de a ajunge în poziția respectivă, evaluată prin axa sculei;
- o rotire C a arborelui principal pe o mașină fără axă C sau în afara cursei acesteia.

O mașină care nu declară nicio cursă pentru o axă nu este verificată pentru aceasta ("the unstated-limit law" (legea limitei nedeclarate)). Verificați numerele din fișierul mașinii dumneavoastră față de manualul mașinii. Dacă numărul de probleme depășește limita raportului, restul este numărat.

Un refuz din cauza cursei pe o mașină AC numește mișcarea originală din program, astfel încât să o puteți găsi în traseul sculei.

## Toleranța de înclinare

Regulile privind capacitatea de a ajunge consideră o sculă verticală când înclinarea ei față de +Z este în limita a 1e-9 radians (`UPRIGHT_TILT_RAD`), astfel încât o mișcare înclinată numai din cauza zgomotului de virgulă mobilă (aproximativ 1e-10 degrees, cum poate produce o amplasare rotită) este evaluată ca verticală și nu generează o coliziune falsă a portsculei. O înclinare reală mai mare de atât urmează ramura pentru scula înclinată.

## Coliziunea cozii, a portsculei și a dispozitivului de prindere

De-a lungul mișcărilor înclinate, verificatorul controlează coada și portscula față de semifabricatul neașchiat și față de piesă, precum și benzile dispozitivului de prindere față de sculă, în poziția fiecărei mișcări. O lovire este raportată ca lovire a cozii (o dată pentru fiecare mișcare). Shank avoid la operațiile în 5 axe scoate poziția dintr-o astfel de lovire, în limitele conului Max tilt, înainte ca lovirea să fie raportată.

O operație Rotary Flow pe o axă A care se rotește nu mai primește un refuz fals "spindle housing strikes a fixture" (carcasa arborelui principal lovește un dispozitiv de prindere) atunci când poziția radială traversează ecuatorul liniei A.

## Redarea la o axă rotativă care rotește piesa

Pe o mașină cu o axă rotativă care rotește piesa (de exemplu o axă A pe masa mașinii), redarea simulării desenează cinematica reală. Piesa, semifabricatul și elementele de prindere se rotesc în jurul liniei declarate a axei rotative. Scula rămâne verticală. Versiunile anterioare desenau scula basculată în jurul propriului vârf. Aceasta este doar o schimbare de afișare: nicio verificare nu o citește. Semifabricatul trasat pe care redarea îl afișează în locul casetei simple a semifabricatului se rotește și el odată cu piesa, astfel încât caseta, piesa și semifabricatul așchiat trasat stau în același sistem de referință, în loc ca semifabricatul să rămână unde era în timp ce piesa se rotește.

## Redarea pe o mașină cu cap înclinabil

Pe o mașină cu cap înclinabil, în care o axă rotativă o poartă pe cealaltă, post-procesorul scrie, iar verificarea cursei evaluează unghiurile articulațiilor pe care le rezolvă lanțul de înclinare. Reluarea simulării citește aceeași rezolvare: banda axei rotative și duratele segmentelor folosesc unghiurile articulațiilor, iar afișajul comenzilor de redare indică aceste unghiuri, nu literele A și B din flux. O mașină fără lanț de înclinare rămâne neschimbată. Aceasta este doar o estimare de afișare și de timp; cuvintele post-procesate nu se schimbă.

<a id="index-swing"></a>

## Rotirea la divizare

Înainte ca o axă rotativă care rotește piesa (o axă A sau B pe masa mașinii) să facă divizarea, post-procesorul efectuează retragerea sculei la Z de siguranță al mașinii. Apoi filtrul post-procesorului verifică dacă vârful sculei, la acea înălțime, depășește cu o marjă de 5 mm raza pe care semifabricatul, piesele și elementele de prindere ce se rotesc odată cu axa rotativă o descriu în jurul liniei acesteia. O distanță de siguranță prea mică face ca post-procesarea să fie refuzată, cu un mesaj care numește problema.

- Are nevoie de valoarea `nose_to_axis` a axei rotative (distanța de la nasul arborelui principal la linia centrală, la Z de siguranță) în fișierul mașinii. O valoare nedeclarată sau nevalidă duce la refuz, deoarece filtrul nu poate demonstra că rotirea are loc fără atingere.
- Măsoară spațiul baleiat pornind de la pivotul amplasării: un punct de pe linia axei rotative (pentru două axe rotative care rotesc piesa, punctul în care liniile lor se întâlnesc). O amplasare declară unde se află originea sa WCS față de acel pivot: originea WCS minus pivotul, în mm, de-a lungul axelor documentului. `[0, 0, 0]` declară că originea se află pe pivot.
  - **În pagina amplasării.** Faceți clic pe rândul **Machine** al amplasării. Sub rândurile liniei de centru a axei rotative, **WCS origin from the rotary pivot** afișează `not stated` până când amplasarea declară valoarea. Bifați **This setup states its WCS origin from the rotary pivot**: valoarea pornește de la X 0, Y 0, Z 0 (originea pe pivot), iar pagina spune acest lucru. Introduceți alte valori X, Y sau Z în câmpuri, în unitatea documentului. Fiecare modificare este un singur pas de anulare, iar debifarea casetei șterge valoarea. Un câmp refuză un text care nu este un număr finit și o valoare care depășește 100000 mm și spune de ce; valoarea rămâne cum era.
  - **Prin MCP.** `set_setup_wcs_from_pivot` primește `[x, y, z]`, iar `null` șterge valoarea. O coordonată care nu este finită sau care depășește 100000 mm, precum și un apel care nu schimbă nimic, sunt refuzate. `get_rotary_stack` citește valoarea înapoi ca `stated_wcs_from_pivot`.

  Verificarea volumului măturat de ansamblul rotit față de fața suprafeței de montare și de dispozitivele de prindere fixe (mai jos) folosește același pivot. Post-procesorul refuză o amplasare care nu declară nimic (`rotary pivot not stated`): o citire raportată la originea WCS poate fi prea mare sau prea mică atunci când zeroul piesei este pe partea de sus a semifabricatului sau pe o placă.
- Evaluează o linie orizontală a axei rotative (A în jurul X, B în jurul Y). Una verticală (C) păstrează toate înălțimile. O linie înclinată este refuzată, iar mesajul o numește.
- Nu se aplică unei axe rotative care poartă capul (un cap basculant).

Poarta verifică și volumul măturat de ansamblul rotit față de fața suprafeței de montare a mesei rotative și de dispozitivele de prindere fixe. `axis_to_table` din fișierul mașinii declară distanța de la linia de centru a axei rotative la fața suprafeței sale de montare. O coliziune face ca post-procesorul să refuze. O înălțime nedeclarată a feței suprafeței de montare sau elemente fixe din oțel pe care verificarea razei nu le poate evalua dau un rezultat "not judged" (neevaluat) care le numește. Verificați singur aceste distanțe libere; "not judged" nu înseamnă că siguranța a fost confirmată.

## Refuzat sau doar avertizat

| Regim de așchiere | Rezultat |
|---|---|
| Înclinare pe o mașină fără axă rotativă basculantă | Refuzat de verificarea mașinii și de post-procesor |
| Unghiul axei rotative în afara cursei mașinii | Refuzat |
| Înclinare în afara modurilor cu divizare sau simultane acceptate de post-procesorul selectat | Refuzat de post-procesor; un avertisment contorizat blochează post-procesorul |
| Distanță liberă prea mică la rotirea pentru divizare sau `nose_to_axis` nedeclarat | Refuzat, cu numirea cauzei în mesaj |
| Coada sau portscula în piesă ori în semifabricat | Avertisment care blochează post-procesorul |
| Simularea semifabricatului pentru un program cu scula orientată | "Not judged" (neevaluat), cu cauza numită: motorul pe coloane nu poate evalua o sculă înclinată, deci nu se declară că verificarea a fost trecută |
| Volumul măturat de ansamblul rotit față de o față a suprafeței de montare declarată sau de un dispozitiv de prindere fix pe care poarta îl poate evalua | O coliziune face ca post-procesorul să refuze; o geometrie necunoscută dă "not judged" (neevaluat) |
| Corpul declarat al arborelui principal față de geometria dispozitivului de prindere | O coliziune detectată blochează post-procesorul |
| Arborele principal sau corpul complet al mașinii față de piesă și semifabricat | Nu este verificat de verificarea dintre arborele principal și dispozitivul de prindere |

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
