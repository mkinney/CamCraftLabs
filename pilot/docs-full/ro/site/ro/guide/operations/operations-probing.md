+++
title = "Palpare"
description = "Operația Probe (cu palpator): ce găsește, setările și valorile implicite, ce scrie în program și protecțiile din jurul tijei palpatorului."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Această pagină este referința pentru **Probe**, din grupul **Drilling** al panglicii de [operații](@/guide/operations/_index.md). Pentru filele propriu-zise și ce selectează un clic, consultați acea pagină; pentru ce înseamnă un refuz în general, consultați [Citirea unui refuz](@/guide/reference/refusals.md).

Lungimile sunt în mm (inch într-un document în inch), avansurile în mm/min (in/min).

Albastrul arată deplasarea sculei în operație; portocaliul întrerupt arată apropierea și retragerea; griul arată piesa de prelucrat. Aceste scheme nu sunt trasee NC generate și nu sunt la scară.

## Palpator

<!-- catalog:examples:start -->
**Exemple**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Vedere a unui palpator care se apropie de o suprafață, măsoară și se retrage.](../../../operation-paths.svg#Probe)

**Pentru:** măsurarea piesei pe mașină cu un palpator cu atingere montat în arborele principal și fie setarea unui work offset pe baza a ceea ce găsește, fie verificarea piesei față de model. Nu execută nicio tăietură și nu îndepărtează material din semifabricat.

**Scula.** Un palpator cu atingere; orice altceva este refuzat: "a probe operation mounts a touch probe, not a ..." (o operație de palpare montează un palpator cu atingere, nu ...). Diametrul bilei tijei este diametrul sculei.

**Selecții.** Un element din fila Geometry inițializează operația; selecția scrie modul, direcțiile și contactul așteptat, iar o singură anulare le revocă:

- o față a suprafeței plană: o atingere **Face** în sens opus normalei sale exterioare;
- o muchie dreaptă: o atingere **Edge** pe fața suprafeței laterale de sub ea;
- un colț: un **Outside corner**, o atingere pe X și o atingere pe Y;
- un perete sau o margine verticală rotundă: un **Bore centre** sau un **Boss centre**.

Ce nu poate atinge corect palpatorul este refuzat: "the picked face is not planar - a face touch needs a flat face" (fața suprafeței selectată nu este plană - atingerea unei fețe necesită o față plană); "the picked face looks down - the stylus only descends in Z; probe it from a side" (fața suprafeței selectată este orientată în jos - tija coboară doar pe Z; palpați-o dintr-o parte); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (fața suprafeței selectată este abătută cu ... față de X, Y și Z - un palpator atinge de-a lungul unei axe); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (peretele selectat nu este vertical (un con, o racordare sau un perete înclinat) - centrul unui alezaj sau al unui bosaj se găsește pe un perete vertical rotund).

| Filă | Setare | Implicit |
|---|---|---|
| Geometrie | Găsire | Față a suprafeței (Muchie, Colț exterior, Centru de alezaj, Centru de bosaj, Bosaj / nervură dreptunghiulară, Buzunar / canal dreptunghiular) |
| Geometrie | Atingere spre | -Z (un colț: direcțiile de atingere X și Y, +Y pentru Y) |
| Geometrie | Rază (alezaj / bosaj) | 10 |
| Geometrie | Lungime pe X / Lățime pe Y (dreptunghi) | 0 / 0 (0 omite acea axă) |
| Geometrie | Contact așteptat X / Y / Z | 0, 0, 0 (selecția îl setează) |
| Înălțimi | Înălțime de lucru sigură (plan de siguranță) | 25 deasupra feței superioare a semifabricatului |
| Treceri | Distanță de siguranță la apropiere | 5 |
| Treceri | Distanță de palpare | 1 |
| Treceri | Retragere | 1 |
| Treceri | Adâncime sub muchie / Distanță spre interior de la colț | 3 / 5 |
| Avansuri | Avans de căutare / Avans de măsurare | 300 / 30 |
| Mașină | Rezultat | Setare G54 (Raportare și oprire, Setare G54 până la G59) |
| Mașină | Toleranță | 0.5 |

Fiecare atingere constă dintr-o căutare rapidă, o retragere și o nouă palpare lentă de măsurare; un centru este media atingerilor pe pereți opuși. Un **bosaj dreptunghiular** (sau o nervură) este atins din exterior spre interior, cu două atingeri pe X și două pe Y; în cazul unui **buzunar dreptunghiular** (sau al unui canal), se intră în centrul său și se atinge spre exterior. O dimensiune de 0 omite axa respectivă, așa că o nervură sau un canal se palpează doar pe o axă. Un dreptunghi oferă și eroarea de dimensiune pe fiecare axă palpată: distanța dintre cele două declanșări minus distanța nominală (bila tijei se anulează). O valoare pozitivă înseamnă un element mai mare. Eroarea de dimensiune este doar raportată; **Tolerance** se aplică centrului. **Probe distance** este o limită de căutare dincolo de contactul așteptat, nu o destinație: palpatorul se oprește unde atinge și dă alarmă dacă nu se declanșează nimic până atunci.

**Ce scrie.** Post-procesorul scrie fiecare atingere ca o mișcare de palpare (skip), retragerea ca o mișcare incrementală din locul în care s-a declanșat tija, iar mișcările dintre atingeri ca mișcări protejate care se opresc la un contact neașteptat. Apoi rezultatul: cu **Set G54..G59**, poziția găsită este scrisă în acel work offset; cu **Report and stop** nu se setează nimic. În ambele cazuri, o poziție găsită mai departe de model decât **Tolerance** oprește programul cu un mesaj, iar o atingere care nu găsește nimic dă alarmă.

**Valorile raportate de un program Tormach (PathPilot).** Toate valorile sunt în unitatea programului (inch într-un program G20, mm într-un program G21). Fiecare valoare are în afișajul de stare o linie `DEBUG` care numește unitatea; programul nu se oprește pentru ea.

| Parametru | Găsire | Valoare |
|---|---|---|
| `#190`, `#191` | toate modurile | abaterea fiecărei axe găsite, în ordinea X, Y, Z: poziția găsită minus poziția așteptată. Un alezaj sau un bosaj dă eroarea centrului pe X (`#190`) și pe Y (`#191`) |
| `#192` | Centru alezaj, Centru bosaj, un dreptunghi palpat în X și Y | eroarea diametrului (sau a dimensiunii) pe X: diametrul măsurat între atingerile pe X minus de două ori **Radius**, sau, pentru un dreptunghi, lungimea măsurată minus **Length in X** |
| `#193` | Centru alezaj, Centru bosaj, un dreptunghi palpat în X și Y | eroarea diametrului (sau a dimensiunii) pe Y, la fel, între atingerile pe Y |

O eroare de diametru pozitivă înseamnă un alezaj sau un bosaj mai mare decât dimensiunea sa nominală. Diametrul este distanța dintre cele două declanșări opuse plus diametrul bilei tijei palpatoare (alezaj) sau minus acesta (bosaj). Diametrul bilei este diametrul sculei de tip palpator. Eroarea de diametru este doar raportată: nu i se aplică nicio toleranță și nu modifică niciodată un work offset. Eroarea de dimensiune a unui dreptunghi este aceeași valoare, între cele două atingeri opuse ale sale, iar linia ei `DEBUG` afișează și ea `DIA ERROR`. Un dreptunghi palpat pe o singură axă (o nervură sau un canal) are o singură axă găsită: abaterea ei este `#190`, iar eroarea de dimensiune este `#191`.

Post-procesoarele Fanuc, Haas, Sinumerik, Mazak, Doosan DNM și Tormach scriu palparea. Post-procesoarele Heidenhain și Carvera refuză palparea. Un script de post-procesor care nu poate scrie o mișcare de palpare este refuzat cu un mesaj care îl numește ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused" (scriptul de post-procesor nu definește onProbeMove și nu poate scrie o mișcare de palpare (skip), așa că operația cu sonda este refuzată)). Post-procesorul Tormach raportează erorile de dimensiune ale unui alezaj, ale unui bosaj și ale unui dreptunghi. Celelalte post-procesoare doar setează sau verifică centrul.

**Protecțiile.**

- Fiecare mișcare a tijei palpatoare este verificată față de model: o bilă care ajunge față de piesă la o distanță mai mică decât raza ei, oriunde înainte sau după contactul așteptat, înseamnă o tijă împinsă prin material, semnalată ca supraașchiere (gouge), iar post-procesarea este blocată. Un corp de sondă modelat este verificat și el, deasupra tijei.
- O distanță a sondei de peste 2 mm este semnalată ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)" (căutarea poate merge atât de departe dincolo de contactul așteptat, peste supracursa admisă pentru tija palpatoare; post-procesarea nu este blocată)).

**Refuzuri frecvente:** "the back-off must not exceed the approach clearance" (retragerea nu trebuie să depășească distanța de siguranță la apropiere); "probe feeds must be positive and the measuring feed no faster than the seek" (avansurile sondei trebuie să fie pozitive, iar avansul de măsurare nu mai mare decât cel de căutare); "an edge is probed along X or Y, not Z" (o muchie se palpează pe axa X sau Y, nu Z); "a corner takes one X touch and one Y touch" (un colț cere o atingere pe X și una pe Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (un alezaj de această rază nu are loc pentru bila tijei și retragerea ei); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (un bosaj sau un buzunar dreptunghiular cere o dimensiune în X sau în Y; zero omite o axă); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (un buzunar cu această lățime în X nu are loc pentru bila tijei și retragerea ei); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (planul de siguranță Z nu se află deasupra elementului palpat la o distanță care să acopere bila tijei și apropierea); "the probe tolerance must be positive" (toleranța de palpare trebuie să fie pozitivă); "the work offset to set must be one of G54..G59" (work offset-ul de setat trebuie să fie din intervalul indicat).

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
