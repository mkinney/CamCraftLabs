+++
title = "Particularități ale post-procesorului și ale mașinii"
description = "Blocul de început, unitățile, ieșirea în punctul central al sculei și verificarea primului program pe o mașină nouă."
weight = 8
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Principiile

**Un post-procesor este un dialect.** Același traseu al sculei este scris diferit pentru comenzi CNC diferite: cum se apelează o schimbare de sculă, cum se scrie un ciclu fix, ce cuvinte acceptă o comandă CNC pe o singură linie.

**Un bloc de început sigur.** Un program nu trebuie să depindă de ce a lăsat în urmă programul anterior. Primul bloc declară explicit modurile: poziționare în coordonate absolute (G90), compensarea razei sculei dezactivată (G40), compensarea lungimii sculei anulată (G49), ciclurile fixe anulate (G80), work offset (G54 și cele înrudite) și planul. Urmează schimbarea sculei și compensarea lungimii sculei.

**Inci sau milimetri.** O comandă CNC lăsată în inci de ultimul program citește valorile în milimetri ca inci, o eroare de 25 de ori. Unitatea este declarată prin G20 (inci) sau G21 (milimetri), într-un bloc separat, înaintea oricărei mișcări, conform RS-274.

**Punctul central al sculei (TCP) sau nu.** Pe o mașină cu axe înclinabile, comanda CNC poate menține vârful sculei în punctul programat în timp ce axele se înclină (TCP, numit și RTCP sau TCPM, cu un cuvânt precum G43.4), sau programul poate fi scris în funcție de pozițiile axelor. O mașină cu trei axe nu are niciuna dintre aceste situații.

**Primul program pe o mașină nouă.** Faceți mai întâi o așchiere în gol. Verificați unitățile, numerele de work offset și de lungime a sculei față de ce este memorat în mașină, sensul de rotație al arborelui principal și modul în care mașina execută o schimbare de sculă. Apoi treceți la [validarea programului](@/guide/fundamentals/proving-out.md).

## Ce face CamCraft

- **Post-procesoarele integrate** sunt scripturi. Exemple: Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera și Fanuc Lathe. Puteți încărca și propriile post-procesoare. Amplasarea își alege post-procesorul și mașina; vedeți [Amplasări](@/guide/set-up/setups.md) și [Tipuri de mașini](@/guide/check-and-post/machines.md).
- **Blocurile de început.** La fiecare operație, post-procesorul din familia Fanuc scrie modul absolut, work offset, dezactivarea compensării razei sculei, anularea compensării lungimii sculei și anularea ciclurilor fixe, apoi schimbarea sculei și compensarea lungimii sculei. Atât post-procesorul Fanuc, cât și cel Haas declară planul XY.
- **Unități.** Setarea **Program units** a documentului alege milimetri sau inci pentru afișare și pentru programul post-procesat. Fișierul mașinii nu face această alegere. Post-procesoarele Fanuc și Haas scriu G21 (milimetri) sau G20 (inci) într-un bloc separat, înaintea oricărei mișcări. Post-procesorul Carvera refuză un document în inci, deoarece firmware-ul mașinii acceptă numai milimetri. Verificați primul bloc față de unitățile pe care le așteaptă comanda CNC.
- **Ieșire cu scula înclinată.** Post-procesorul Fanuc își activează modul punct central al sculei (G43.4) când traseul înclină scula. Fluxul intermediar este specificat astfel încât un post-procesor care menține mașina în regim prismatic să refuze o înregistrare înclinată, în loc să o reinterpreteze ([specificația fluxului](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Vedeți [Tipuri de mașini](@/guide/check-and-post/machines.md) și [Operații de prelucrare pe mai multe axe](@/guide/multi-axis/operations-multiaxis.md).
- **Fișierele de mașină** declară date (cursa axelor, intervalul de turații al arborelui principal, schimbătorul de scule, tarodarea rigidă, codurile pentru lichidul de răcire), iar programul este verificat față de datele declarate. Un fișier de mașină nu garantează că o mașină reală este sigură: verificați valorile lui față de manual. Documentarea unei mașini noi este descrisă în [ghidul de integrare a mașinilor](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Ieșirea post-procesorului este întotdeauna o primă ciornă. Citiți primul program linie cu linie, comparându-l cu manualul comenzii CNC, înainte de a-l rula. Vedeți [Post-procesarea](@/guide/check-and-post/posting.md).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
