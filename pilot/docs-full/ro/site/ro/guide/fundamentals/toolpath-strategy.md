+++
title = "Strategia traseului sculei"
description = "Degroșare adaptivă și convențională, frezare în sensul avansului și frezare contra avansului, strategii de finisare și prelucrarea resturilor."
weight = 3
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Principiile

**Degroșarea convențională** golește un buzunar în inele offset sau în raster. La colțuri și când un inel se închide, scula intră brusc în contact cu mai mult material, astfel că sarcina crește brusc. Avansul și adâncimea trebuie stabilite pentru punctul cel mai defavorabil.

**Degroșarea adaptivă (cu angajare constantă)** modelează traseul astfel încât angajarea sculei să rămână peste tot aproape de o limită stabilită, cu arce în locul întoarcerilor bruște. Deoarece sarcina este constantă, ea permite o așchiere axială mai adâncă și un avans mai mare și distribuie uzura pe toată lungimea canalului elicoidal.

**Frezarea în sensul avansului față de frezarea contra avansului.** La frezarea în sensul avansului, scula se rotește în sensul avansului în punctul de contact: așchia începe groasă și se termină subțire. De obicei dă o finisare mai bună și mai puțină frecare și trage scula în tăietură, de aceea necesită o mașină fără joc. Frezarea contra avansului începe subțire și se termină groasă și împinge scula în afară. La degroșarea unei suprafețe cu crustă dură, aceasta este uneori preferabilă. Frezarea în sensul avansului este alegerea implicită obișnuită.

**Alegerea unei strategii de finisare în funcție de suprafață.** Pereților abrupți li se potrivesc trecerile care urmează niveluri Z constante (waterline). Zonelor puțin înclinate și plane li se potrivesc trecerile care urmează suprafața în raster, deoarece la o trecere waterline distanța dintre treceri crește pe măsură ce suprafața devine mai plană. Pentru funduri este potrivită o singură trecere plană. Majoritatea pieselor 3D au nevoie de ambele: împărțiți după înclinare, astfel încât fiecare strategie să așchieze suprafețele la care dă rezultate bune.

**Prelucrarea resturilor.** După o sculă mare, rămâne material în colțuri și în zonele înguste. O operație ulterioară cu o sculă mai mică poate fi limitată doar la acele zone, în loc să reașchieze totul.

## Ce face CamCraft

- **Adaptive** este un tip de operație (2D). Setarea sa **Method** alege **Spiral** sau **Trochoidal**, cu **Optimal load** și **Stock to leave** în fila Passes. Metoda trohoidală oferă și **Max engagement**, **Loop width** și **Return** (**Auto**, **Microlift** sau **Retract**). **Forward step** aparține operației separate Trochoidal Slot. Buzunarul 3D are și o strategie adaptivă pe fiecare nivel.
- **Climb milling** este o casetă de bifare în fila Feeds a tipurilor de frezare.
- **3D Finish** oferă Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph și Flow. **Steep and shallow** împarte suprafața după înclinare, cu câte o setare pentru fiecare parte.
- **Rest roughing** este o casetă de bifare la buzunarul 3D: o scară de închidere așchiază ceea ce nivelurile lasă neprelucrat. De la o amplasare la alta, semifabricatul poate fi preluat din amplasarea anterioară, astfel încât verificările ulterioare să vadă ce a lăsat cea anterioară.
- Finisarea Pencil urmărește colțurile concave pe care o bilă de referință mai mare le lasă neprelucrate.

Lista completă a tipurilor și a setărilor lor se află pe pagina [Operații](@/guide/operations/_index.md); stabilirea ordinii lor este tratată în [Ordinea operațiilor](@/guide/check-and-post/order-of-operations.md).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
