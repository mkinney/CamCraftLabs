+++
title = "Lasersko rezanje"
description = "Operacija Laser Profile: širina reza, smjer rezanja, prilazi i izlasci alata, mostići, snaga, potreban laserski rezač i odbijanja na koja ćete najvjerojatnije naići."
weight = 8
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova je stranica referenca za **Lasersko rezanje profila**, jedinu vrstu u grupi **Laser** na vrpci [operacija](@/guide/operations/_index.md). Za same kartice i za to što se odabire klikom pogledajte tu stranicu; za to što odbijanje općenito znači pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Duljine su u mm (u inčima u dokumentu s inčima), posmaci u mm/min (in/min), vremena u sekundama, a snaga u postocima najveće snage laserskog izvora.

Plavo je prikazano kretanje u operaciji, a sivo obradak. Shema nije generirana NC putanja alata i nema mjerilo.

## Stroj, alat i postprocesor

**Laserski rezač.** Laser Profile treba stezanje čiji je stroj laserski rezač (vrsta stroja `laser`, pogledajte [Strojevi](@/guide/check-and-post/machines.md)).

**Laserska glava.** Alat je **Laser head**, a njegov je promjer širina reza. Početni katalog sadrži `LZ-KERF-020` (širina reza 0.2 mm). Druga vrsta alata odbija se ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Postprocesor Grbl 1.1 Laser.** Isporučeni predložak stroja `Grbl laser cutter (template)` (način stroja **Laser cutting**) imenuje postprocesor `Grbl 1.1 Laser` i to je jedini postprocesor koji laserski rezač dobiva. Za svaki rez zapisuje brzi hod do točke probijanja, probijanje pri stalnoj snazi (`M3` s vremenom čekanja `G4` jednakim vremenu probijanja, bez čekanja kad je vrijeme probijanja 0), zatim rez pri dinamičkoj snazi (`M4`) i `M5` prije sljedećeg brzog hoda. Riječ S je snaga: puna snaga je S1000, osim ako promijenite opciju postprocesora `maxPower`. Zaglavlje programa nalaže da prije pokretanja na upravljačkoj jedinici postavite `$32=1` (laserski način rada) i `$30` na tu vrijednost.

Postprocesor odbija, uz poruku koja to imenuje, odsječak bez snage lasera (putanju alata za glodanje, plazmu ili vodeni mlaz), stroj koji nije laserski rezač, broj okretaja, rashladno sredstvo, kompenzaciju **In control** (G41/G42), rez koji mijenja Z, ugrađeni ciklus obrade i rez izvan navedenog hoda. Drugi postprocesor na laserskom rezaču odbija se uz poruku koja ga imenuje. Simulacija pripremka ne procjenjuje uklanjanje materijala laserom.

## Lasersko rezanje profila

{{ <icon name="op-laser-profile" /> }} ![Pogled odozgo na zraku koja najprije reže rupu, počevši probijanjem unutar nje, a zatim vanjsku konturu ploče, počevši probijanjem u otpadnom materijalu.](../../../operation-paths.svg#LaserProfile)

**Namjena:** izrezivanje dijelova iz ravnog lima laserskom zrakom: jedan prolazni rez po konturi, sa širinom reza odmaknutom na otpadnu stranu, prilazima koji počinju u otpadnom materijalu i rupama koje se režu prije vanjske konture koja oslobađa dio. Rez slijedi ista pravila kao [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Odabir:** zatvorene konture i otvorene dionice koje treba rezati, na kartici Geometry. Bez odabira reže prolaznu siluetu modela. Kao izvor može poslužiti i cijeli postavljeni DXF profil: svaki lanac skice čita se prema njezinu smještaju, širina reza leži na otpadnoj strani (izvan vanjske konture, unutar rupe), a rupe se režu prve. Prsten koji nije valjan odbija se uz poruku koja ga imenuje. Odabrani lanci DXF profila i dalje se odbijaju uz poruku koja ih imenuje.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina reza | Laserska glava: promjer laserske glave |
| Geometry | Kompenzacija | In computer (odmaknuta putanja alata); ili In control (G41/G42) |
| Geometry | Smjer | Vanjska kontura CW, rupe CCW; ili Reversed: vanjska kontura CCW, rupe CW |
| Geometry | Strana otvorene dionice | Na središnjoj liniji |
| Geometry | Lukove slati kao linije | isključeno (tolerancija linija 0.01 kad je uključeno) |
| Visine | Sigurna visina (zraka isključena) / Vrh lima / Dno lima | iz stezanja |
| Prolazi | Držanje mostićima | isključeno |
| Prilaz / odmicanje alata (Lead in / Lead out) | Oblik prilaza i izlaska | Luk |
| Prilaz / odmicanje alata (Lead in / Lead out) | Duljina prilaza alata / Duljina odmicanja alata | 2 / 1 |
| Posmaci | Posmak rezanja | 600 |
| Posmaci | Snaga | 50 % |
| Posmaci | Vrijeme probijanja | 0.5 |

**Širina reza.** Putanja alata je središte zrake: svaki rezni pomak odmaknut je od dijela za pola širine reza, na otpadnu stranu. Izvodi se jedan prolazni rez na vrhu lima; nema koraka po dubini.

**Mostići.** **Hold with tabs** ostavlja neprorezane razmake širine **Tab width** koji drže izradak u limu. **Automatic tabs** raspoređuje zadani broj mostića, ili po jedan mostić na svaki razmak, ravnomjerno oko svake vanjske konture, podalje od oštrih uglova. Kad je zadan razmak, nijedan rez između dva mostića nije dulji od tog razmaka: ako se mostić mora odmaknuti od ugla, CamCraft dodaje još jedan mostić. Položaj mostića pripada konturi najbližoj njegovim koordinatama X, Y. Nadjačavanje za konturu daje konturi najbližoj svojoj točki vlastite automatske mostiće ili nijedan. **Suppress an automatic tab** (kartica Passes) izostavlja automatski mostić najbliži točki koju zadate, unutar širine mostića uvećane za polumjer širine reza; ostali mostići zadržavaju svoja mjesta. Točka koja ne označava nijedan automatski mostić, ili dvije točke koje označavaju isti mostić, odbijaju se uz poruku koja ih imenuje. MCP `edit_operation` postavlja popis pomoću `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (kartica Passes) pomiče prvi automatski mostić svake konture za ovoliko duž njezina reza od sredine njezina najduljeg brida; ostali ga slijede, broj mostića ostaje isti, a odmak se nastavlja ukrug po konturi. 0 (zadana vrijednost) postavlja mostiće tamo gdje su uvijek bili. MCP `edit_operation` postavlja ga pomoću `{"tabs": {"start_offset": 10}}`.

**Petlje na uglovima i preklop reza.** Kao kod operacije [Plasma Profile](@/guide/operations/operations-plasma.md), vanjski ugao na kojem rez skreće za zadani kut ili više može dobiti trokutastu ili lučnu petlju u otpadu, a **preklop reza** nastavlja rezati svaku zatvorenu konturu preko njezina početka. Postavljaju se putem MCP-a (`corner_loops` i `overcut`), odbijaju se uz kompenzaciju **In control** i provjeravaju se u odnosu na izradak i njegove susjede, uzimajući u obzir širinu reza. Petlja za koju nema mjesta skraćuje se ili se odbija uz poruku koja je imenuje.

**Snaga.** Snaga je postotak najveće snage izvora: veća od 0 i najviše 100. Stranica imenuje snagu izvan tog raspona, a naredba je odbija.

**Posmaci.** Zadajte snagu i posmak za materijal i debljinu lima prema podacima o rezanju za izvor. Zadane vrijednosti samo su polazište.

**Česta odbijanja:** "laser profile: no contour to cut"; "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)"; "laser profile: the kerf width must be a positive number (it is ...)"; "laser profile: the sheet's bottom (...) stands above its top (...)".

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
