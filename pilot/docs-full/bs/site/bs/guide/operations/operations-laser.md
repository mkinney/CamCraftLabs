+++
title = "Lasersko rezanje"
description = "Operacija Laser Profile: širina reza, smjer reza, prilazi i odmicanja, mostići, snaga, laserski rezač koji joj je potreban i odbijanja na koja ćete najvjerovatnije naići."
weight = 8
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica je referenca za operaciju **Laserski profil**, jedinu vrstu u grupi **Laser** na traci [operacija](@/guide/operations/_index.md). Za same kartice i ono što se klikom odabire pogledajte tu stranicu; za to šta odbijanje općenito znači pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Dužine su u mm (inči u dokumentu u inčima), posmaci u mm/min (in/min), vremena u sekundama, a snaga u procentima najveće snage laserskog izvora.

Plava boja prikazuje kretanje u operaciji; siva prikazuje obradak. Shema nije generisana NC putanja i nije u mjerilu.

## Mašina, alat i postprocesor

**Laserski rezač.** Laser Profile zahtijeva postavku čija je mašina laserski rezač (vrsta mašine `laser`, pogledajte [Mašine](@/guide/check-and-post/machines.md)).

**Laserska glava.** Alat je **Laser head**, a njegov prečnik je širina reza. Početni katalog sadrži `LZ-KERF-020` (širina reza 0.2 mm). Druga vrsta alata se odbija ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (laserski profil koristi lasersku glavu, a ne drugi alat - njen prečnik je širina reza)).

**Postprocesor Grbl 1.1 Laser.** Isporučeni predložak mašine `Grbl laser cutter (template)` (način rada mašine **Laser cutting**) navodi postprocesor `Grbl 1.1 Laser`, i to je jedini postprocesor koji laserski rezač dobija. Za svaki rez on ispisuje brzi hod do tačke probijanja, probijanje pri konstantnoj snazi (`M3` sa zastojem `G4` u trajanju vremena probijanja, bez zastoja kada je vrijeme probijanja 0), zatim rez pri dinamičkoj snazi (`M4`) i `M5` prije sljedećeg brzog hoda. Riječ S je snaga: puna snaga je S1000, osim ako promijenite opciju postprocesora `maxPower`. Zaglavlje programa upućuje vas da prije pokretanja na upravljačkoj jedinici postavite `$32=1` (laserski način rada) i `$30` na tu vrijednost.

Postprocesor odbija, uz poruku koja to imenuje: sekciju koja nema snagu lasera (putanja za glodanje, plazmu ili vodeni mlaz), mašinu koja nije laserski rezač, broj obrtaja vretena, rashladno sredstvo, kompenzaciju **In control** (G41/G42), rez koji mijenja Z, fiksni ciklus i rez izvan navedenog hoda osa. Drugi postprocesor na laserskom rezaču odbija se uz poruku koja ga imenuje. Simulacija pripremka ne procjenjuje uklanjanje materijala laserom.

## Laserski profil

{{ <icon name="op-laser-profile" /> }} ![Pogled odozgo na snop koji najprije reže rupu, počevši probijanjem unutar nje, a zatim vanjsku konturu ploče, počevši probijanjem u otpadu.](../../../operation-paths.svg#LaserProfile)

**Namjena:** izrezivanje dijelova iz ravnog lima laserskim snopom: po jedan rez kroz cijelu debljinu za svaku konturu, sa širinom reza odmaknutom na stranu otpada, prilazima koji počinju u otpadu i rupama izrezanim prije vanjske konture koja oslobađa dio. Rez slijedi ista pravila kao [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Odabir:** zatvorene konture i otvorene dionice koje treba rezati, na kartici Geometry. Bez odabira reže siluetu modela koja prolazi kroz cijeli komad. Cijeli postavljeni DXF profil također služi kao izvor: svaki lanac skice čita se kroz njen položaj, rez leži na strani otpada (izvan vanjske konture, unutar rupe), a rupe se režu prve. Prsten koji nije ispravan odbija se uz poruku koja ga imenuje. Pojedinačno odabrani lanci DXF profila i dalje se odbijaju uz poruku koja ih imenuje.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina reza | Laserska glava: prečnik laserske glave |
| Geometry | Kompenzacija | U računaru (odmaknuta putanja); ili U upravljačkoj jedinici (G41/G42) |
| Geometry | Smjer | Vanjske konture CW, rupe CCW; ili Obrnuto: vanjske konture CCW, rupe CW |
| Geometry | Strana otvorene dionice | Na središnjoj liniji |
| Geometry | Šalji lukove kao prave linije | isključeno (tolerancija linija 0.01 kada je uključeno) |
| Visine | Sigurna visina (snop isključen) / Gornja strana lima / Donja strana lima | iz postavke |
| Prolazi | Držanje mostićima | isključeno |
| Prilaz alata / odmicanje alata | Oblik prilaza i odmicanja | Luk |
| Prilaz alata / odmicanje alata | Dužina prilaza alata / Dužina odmicanja alata | 2 / 1 |
| Posmaci | Posmak pri rezu | 600 |
| Posmaci | Snaga | 50 % |
| Posmaci | Vrijeme probijanja | 0.5 |

**Širina reza.** Putanja je središte snopa: svaki rezni hod odmaknut je od dijela za pola širine reza, na strani otpada. Izvodi se jedan rez kroz cijelu debljinu na visini gornje strane lima; nema koraka po dubini.

**Mostići.** **Hold with tabs** ostavlja neprorezane razmake širine **Tab width** koji drže dio u limu. **Automatic tabs** raspoređuje zadati broj mostića, ili po jedan mostić na svaki razmak, ravnomjerno po svakoj vanjskoj konturi, dalje od oštrih uglova. Kada je zadat razmak, nijedan rez između dva mostića nije duži od tog razmaka: ako se mostić mora pomaknuti s ugla, CamCraft dodaje još jedan mostić. Položaj mostića drži konturu najbližu njegovim X, Y. Posebna postavka za konturu (override) daje konturi najbližoj njenoj tački vlastite automatske mostiće, ili nijedan. **Suppress an automatic tab** (kartica Passes) izostavlja automatski mostić najbliži tački koju zadate, unutar širine mostića uvećane za radijus širine reza; ostali mostići zadržavaju svoja mjesta. Tačka koja ne označava nijedan automatski mostić, ili dvije tačke koje označavaju isti, odbijaju se, a poruka ih imenuje. MCP `edit_operation` postavlja listu pomoću `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (kartica Passes) pomiče prvi automatski mostić svake konture za ovu udaljenost duž njenog reza od sredine njene najduže ivice; ostali ga slijede, broj ostaje isti, a odmak se nastavlja ukrug po konturi. 0 (zadano) raspoređuje mostiće tamo gdje su uvijek bili. MCP `edit_operation` ga postavlja pomoću `{"tabs": {"start_offset": 10}}`.

**Petlje na uglovima i produženi rez.** Kao i kod [Plasma Profile](@/guide/operations/operations-plasma.md), vanjski ugao na kojem rez skreće za zadati ugao ili više može dobiti trouglastu ili lučnu petlju u otpadu, a **produženi rez (overcut)** reže svaku zatvorenu konturu i dalje preko njene početne tačke. Zadaju se putem MCP-a (`corner_loops` i `overcut`), odbijaju se uz kompenzaciju **In control** i provjeravaju se u odnosu na dio i njegove susjede, uzimajući u obzir širinu reza. Petlja za koju nema mjesta skraćuje se ili se odbija, a poruka je imenuje.

**Snaga.** Snaga je procenat maksimalne snage izvora: veća od 0 i najviše 100. Stranica navodi snagu koja je izvan tog raspona, a komanda je odbija.

**Posmaci.** Zadajte snagu i posmak za materijal i debljinu lima prema podacima o rezu za izvor. Zadane vrijednosti su samo polazište.

**Česta odbijanja:** "laser profile: no contour to cut" (laserski profil: nema konture za rez); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (laserski profil: snaga mora biti veća od nule i ne veća od maksimuma izvora); "laser profile: the kerf width must be a positive number (it is ...)" (laserski profil: širina reza mora biti pozitivan broj); "laser profile: the sheet's bottom (...) stands above its top (...)" (laserski profil: donja strana lima je iznad gornje).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
