+++
title = "Rezanje vodenim mlazom"
description = "Operacija Waterjet Profile (rezanje profila vodenim mlazom): širina reza, smjer reza, prilazi i odmicanja, mostići, potrebna mašina za rezanje vodenim mlazom i postprocesor te odbijanja na koja ćete najvjerovatnije naići."
weight = 7
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica je referenca za **Profil vodenim mlazom**, jedinu vrstu u grupi **Waterjet** na traci [operacija](@/guide/operations/_index.md). Za same kartice i šta se bira klikom pogledajte tu stranicu; za opće značenje odbijanja pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Dužine su u mm (u inčima u inčnom dokumentu), posmaci u mm/min (in/min), vremena u sekundama.

Plava prikazuje hod operacije; isprekidana narandžasta prikazuje prilaz i odmicanje alata; siva prikazuje obradak. Ove sheme nisu generisane NC putanje i nisu u mjerilu.

## Mašina, alat i postprocesor

**Mašina za rezanje vodenim mlazom.** Za Waterjet Profile potrebna je postavka čija je mašina mašina za rezanje vodenim mlazom (pogledajte [Mašine](@/guide/check-and-post/machines.md)).

**Mlaznica.** Alat je **Waterjet nozzle**, a njegov prečnik je širina reza. Druga vrsta alata se odbija ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (profil rezan vodenim mlazom koristi mlaznicu za vodeni mlaz, a ne drugi alat - njen prečnik je širina reza)).

**Postprocesor za vodeni mlaz.** Generički ISO postprocesor za abrazivni vodeni mlaz (`waterjet-iso.cps`) služi samo za mašine za rezanje vodenim mlazom. On otvara i zatvara mlaz za svaku konturu, a lukove može slati kao ravne linije za upravljačku jedinicu bez G2/G3. Kada postprocesor bez funkcija za mlaz naiđe na dionicu za vodeni mlaz, upozorenja postprocesora navode o kojem je postprocesoru riječ ("... does not define onJetOn / onJetOff - use a waterjet post" (ne definiše onJetOn / onJetOff - koristite postprocesor za vodeni mlaz)).

## Profil vodenim mlazom

{{ <icon name="op-waterjet-profile" /> }} ![Pogled odozgo na kretanje mlaza od tačke probijanja u otpadu, lučnim prilazom i oko vanjskog profila lima.](../../../operation-paths.svg#WaterjetProfile)

**Namjena:** izrezivanje dijelova iz ravnog lima: po jedan rez kroz cijelu debljinu za svaku konturu, sa širinom reza pomaknutom na otpadnu stranu, prilazima koji počinju u otpadu i rupama izrezanim prije vanjske konture koja oslobađa dio.

**Odabir:** zatvorene konture i otvorene putanje za rez, na kartici Geometry. Bez odabira reže se silueta modela koja prolazi kroz cijeli komad.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina reza | Mlaznica: prečnik mlaznice |
| Geometry | Kompenzacija | U računaru (odmaknuta putanja); ili U upravljačkoj jedinici (G41/G42) |
| Geometry | Smjer | Vanjske konture CW, rupe CCW; ili Obrnuto: vanjske konture CCW, rupe CW |
| Geometry | Strana otvorene dionice | Na središnjoj liniji |
| Geometry | Šalji lukove kao prave linije | isključeno (tolerancija linija 0.01 kada je uključeno) |
| Visine | Sigurna visina (mlaz isključen) / Vrh lima / Dno lima | iz postavke |
| Prolazi | Držanje mostićima | isključeno |
| Prilaz alata / odmicanje alata | Oblik prilaza i odmicanja | Luk |
| Prilaz alata / odmicanje alata | Dužina prilaza alata / Dužina odmicanja alata | 3 / 2 |
| Posmaci | Posmak pri rezu | 100 |
| Posmaci | Vrijeme probijanja / Kašnjenje abraziva | 1 / 0 |

**Širina reza.** Putanja je središte mlaza: svaki rezni pomak udaljen je od dijela za pola širine reza, na strani otpada. Izvodi se jedan rez kroz cijelu debljinu, zadan na vrhu lima; nema koraka po dubini.

**Mostići.** **Hold with tabs** ostavlja neprorezane razmake širine **Tab width** koji drže dio u limu. **Automatic tabs** raspoređuje zadati broj mostića, ili po jedan mostić na svaki razmak, ravnomjerno po svakoj vanjskoj konturi, dalje od oštrih uglova. Kada je zadat razmak, nijedan rez između dva mostića nije duži od tog razmaka: ako se mostić mora pomaknuti s ugla, CamCraft dodaje još jedan mostić. Položaj mostića drži konturu najbližu njegovim X, Y. Posebna postavka za konturu (override) daje konturi najbližoj njenoj tački vlastite automatske mostiće, ili nijedan. **Suppress an automatic tab** (kartica Passes) izostavlja automatski mostić najbliži tački koju zadate, unutar širine mostića uvećane za radijus širine reza; ostali mostići zadržavaju svoja mjesta. Tačka koja ne označava nijedan automatski mostić, ili dvije tačke koje označavaju isti, odbijaju se, a poruka ih imenuje. MCP `edit_operation` postavlja listu pomoću `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (kartica Passes) pomiče prvi automatski mostić svake konture za ovu udaljenost duž njenog reza od sredine njene najduže ivice; ostali ga slijede, broj ostaje isti, a odmak se nastavlja ukrug po konturi. 0 (zadano) raspoređuje mostiće tamo gdje su uvijek bili. MCP `edit_operation` ga postavlja pomoću `{"tabs": {"start_offset": 10}}`.

**Petlje na uglovima i produženi rez.** Kao i kod [Plasma Profile](@/guide/operations/operations-plasma.md), vanjski ugao na kojem rez skreće za zadati ugao ili više može dobiti trouglastu ili lučnu petlju u otpadu, a **produženi rez (overcut)** reže svaku zatvorenu konturu i dalje preko njene početne tačke. Zadaju se putem MCP-a (`corner_loops` i `overcut`), odbijaju se uz kompenzaciju **In control** i provjeravaju se u odnosu na dio i njegove susjede, uzimajući u obzir širinu reza. Petlja za koju nema mjesta skraćuje se ili se odbija, a poruka je imenuje.

**Prilazi i odmicanja.** Probijanje se izvodi u otpadu. Prilaz ili odmicanje za koje nema mjesta pored dijela skraćuje se, a tijesan otvor probija se u njegovom središtu.

**Posmaci.** Zadajte podatke za rez za dati materijal i debljinu lima prema recepturi mlaznice. Zadani posmak i vrijeme probijanja samo su sigurne početne vrijednosti.

**Česta odbijanja:** "waterjet profile: no contour to cut" (profil za rezanje vodenim mlazom: nema konture za rez); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (profil za rezanje vodenim mlazom: donja strana lima je iznad gornje); "the kerf width must be a positive number (it is ...)" (širina reza mora biti pozitivan broj); "the cut feed must be a positive number (it is ...)" (posmak rezanja mora biti pozitivan broj).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
