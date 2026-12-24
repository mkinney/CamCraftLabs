+++
title = "Întrebări frecvente"
description = "Răspunsuri rapide și unde găsiți ajutor."
weight = 7
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## CamCraft nu pornește în Windows sau calculatorul meu se blochează. Ce ar trebui să încerc?

Începeți cu [Depanare în Windows](@/guide/reference/windows-troubleshooting.md). Acolo sunt explicate opțiunile pentru backendul grafic, verificările pentru un calculator care se blochează și ce să includeți într-un raport de problemă. Dacă CamCraft afișează un mesaj de refuz, căutați-l în [Depanare](@/guide/reference/troubleshooting.md).

## Programul meu post-procesat arată greșit într-un vizualizator G-code online

Comparați mai întâi programul cu vederea traseului sculei din CamCraft. Dacă vederea traseului sculei arată corect, verificați setările vizualizatorului înainte de a raporta o eroare de post-procesor:

- **Modul strung sau modul diametru**: dezactivați modul strung/diametru pentru programele de frezare (de exemplu, **Diameter Mode (Lathe)** din NC Viewer înjumătățește valorile X și deformează arcele).
- **Unități**: potriviți unitățile vizualizatorului (`mm` sau `inch`) cu ieșirea post-procesorului.
- **Modul centrului arcului**: potriviți `G90.1` (absolut) sau `G91.1` (incremental) cu ceea ce emite post-procesorul.

Dacă programul arată în continuare greșit după verificarea acestor setări, includeți în raportul de eroare numele post-procesorului, fișierul de proiect și codul G post-procesat.

<a id="support-camcraft"></a>

## Susțineți CamCraft

Susțineți CamCraft prin [GitHub Sponsors](https://github.com/sponsors/NeoTech) sau faceți o [donație pe Ko-fi](https://ko-fi.com/camcraft).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
