+++
title = "5 axe simultane"
description = "Swarf, curgere, contur și degroșare cu axa sculei în mișcare: lead, înclinare laterală și limita de înclinare."
weight = 4
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

În prelucrarea simultană în 5 axe, **axa sculei se mișcă în raport cu piesa**, în timp ce axele liniare urmăresc mișcarea. Mașina poate roti capul, piesa sau ambele. CamCraft are opt operații pentru aceasta: Contur în 5 axe, Paralel în 5 axe, Curgere în 5 axe, Swarf, Swarf avansat, Degroșare cu prelucrare pe mai multe axe, Contur cu prelucrare pe mai multe axe și Debavurare cu prelucrare pe mai multe axe, toate în grupul **Multi-axis**. Setările, valorile implicite, lead, înclinarea laterală, înclinarea maximă, evitarea cozii și refuzurile fiecărei operații sunt în referința [Operații de prelucrare pe mai multe axe](@/guide/multi-axis/operations-multiaxis.md). Această pagină acoperă ceea ce referința respectivă nu include: ce trebuie să ofere mașina și post-procesorul, verificările și o rețetă.

## Ce este necesar

- O mașină care înclină în două direcții: `tilthead.mch` este singurul fișier livrat cu două axe rotative de înclinare. Exemplul cu trunnion `ac-trunnion-mach4.mch` înclină cu A și rotește piesa cu C, dar post-procesorul său `mach4.cps` refuză o mișcare simultană. Fișierele Doosan și microARC 4 au o singură masă a mașinii pe axa A, care poate ajunge la o orientare numai în planul perpendicular pe A; verificarea mașinii refuză o orientare la care aceasta nu poate ajunge.
- Un post-procesor care scrie TCP: `fanuc.cps` sau `doosan-dnm.cps`. Toate celelalte post-procesoare livrate nu au acest mod simultan în 5 axe. Post-procesoarele Tormach și Haas acceptă prelucrarea continuă cu A în jurul lui X, care este un mod diferit. Post-procesorul Mach4 acceptă numai prelucrarea AC indexată. Post-procesorul Haas scrie și o secțiune simultană pe un trunnion A B fără TCP: calculează singur pozițiile articulațiilor și le scrie în timp invers G93 (consultați [Post-procesare](@/guide/check-and-post/posting.md)).

## Verificări

Consultați [Verificări](@/guide/multi-axis/checks.md). Pe scurt: verificarea mașinii evaluează mișcările cu scula orientată față de cursa axelor rotative, regulile privind capacitatea de a ajunge cu scula înclinată evaluează coada și portscula față de piesă și de dispozitivele de prindere, iar simularea semifabricatului nu evaluează programele cu scula orientată.

## Rețetă: finisarea unui perete riglat cu Swarf

1. Montați `tilthead.mch` cu `fanuc.cps` sau `doosan-dnm.cps`.
2. Importați o piesă cu un perete riglat (un perete lateral de paletă sau conic).
3. Adăugați **Swarf** cu o freză sferică drept sculă. Lăsați lead și înclinarea laterală la zero, setați Max tilt la 90 și lăsați **Stepover** necompletat, astfel încât Cusp height să îl stabilească.
4. Rulați operația. Dacă modelul are dublă curbură, mesajul de refuz indică acest lucru; folosiți în schimb **5-Axis Parallel**.
5. Rulați post-procesorul, apoi citiți verificarea mașinii și toate avertismentele înainte de așchiere.

## Neimplementat

- Evitarea generală a singularităților pentru configurații arbitrare de mașină. Solverul acceptat pentru articulațiile A/B își păstrează starea anterioară și refuză schimbările de ramură în timpul așchierii, dar nu modelează dinamica axelor rotative a fiecărui sistem de control.
- O simulare completă a coliziunilor cu corpul mașinii. Un corp declarat al arborelui principal participă la verificările față de dispozitivele de prindere; aceasta nu dovedește că există spațiu liber pentru fiecare cap de mașină, masă a mașinii, cablu sau alt element component.
- Evaluarea unui program cu scula orientată în simularea semifabricatului.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
