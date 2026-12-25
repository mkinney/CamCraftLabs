+++
title = "Rezanje vodenim mlazom"
description = "Operacija Waterjet Profile: širina reza, smjer rezanja, ulazne i izlazne putanje, mostići, stroj za rezanje vodenim mlazom i postprocesor koji su joj potrebni te odbijanja na koja ćete najvjerojatnije naići."
weight = 7
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova je stranica referenca za **Rezanje profila vodenim mlazom**, jedinu vrstu u grupi **Waterjet** na vrpci [operacija](@/guide/operations/_index.md). Za same kartice i za ono što se odabire klikom pogledajte tu stranicu; za to što odbijanje općenito znači pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Duljine su u mm (u inčima u dokumentu s inčima), posmaci u mm/min (in/min), a vremena u sekundama.

Plavo prikazuje gibanje operacije; iscrtkano narančasto prikazuje prilaz i povrat alata; sivo prikazuje obradak. Ove sheme nisu generirane NC putanje alata i nisu u mjerilu.

## Stroj, alat i postprocesor

**Stroj za rezanje vodenim mlazom.** Za Waterjet Profile potrebno je stezanje čiji je stroj stroj za rezanje vodenim mlazom (pogledajte [Strojevi](@/guide/check-and-post/machines.md)).

**Mlaznica.** Alat je **Waterjet nozzle**, a njezin je promjer jednak širini reza. Druga vrsta alata odbija se ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (za profil rezan vodenim mlazom montira se mlaznica za vodeni mlaz, a ne drugi alat – njezin je promjer širina reza)).

**Postprocesor za vodeni mlaz.** Generički ISO postprocesor za rezanje abrazivnim vodenim mlazom (`waterjet-iso.cps`) služi samo strojevima za rezanje vodenim mlazom. Otvara i zatvara mlaz za svaku konturu, a lukove može slati kao ravne linije za upravljačku jedinicu bez G2/G3. Kada postprocesor bez funkcija za upravljanje mlazom naiđe na odjeljak za vodeni mlaz, upozorenja postprocesora imenuju taj postprocesor ("... does not define onJetOn / onJetOff - use a waterjet post" (ne definira onJetOn / onJetOff – upotrijebite postprocesor za vodeni mlaz)).

## Rezanje profila vodenim mlazom

{{ <icon name="op-waterjet-profile" /> }} ![Pogled odozgo na gibanje mlaza od točke probijanja u otpadu duž ulaznog luka i oko vanjskog profila lima.](../../../operation-paths.svg#WaterjetProfile)

**Namjena:** izrezivanje izradaka iz ravnog lima: jedan prolazni rez po konturi, sa širinom reza odmaknutom na otpadnu stranu, ulaznim putanjama koje počinju u otpadu i rupama koje se režu prije vanjske konture koja oslobađa izradak.

**Odabir:** zatvorene konture i otvoreni nizovi koje treba rezati, na kartici Geometry. Ako ništa nije odabrano, reže se prolazna silueta modela.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina reza | Mlaznica: promjer mlaznice |
| Geometry | Kompenzacija | In computer (odmaknuta putanja alata); ili In control (G41/G42) |
| Geometry | Smjer | Vanjska kontura CW, rupe CCW; ili Reversed: vanjska kontura CCW, rupe CW |
| Geometry | Strana otvorene dionice | Na središnjoj liniji |
| Geometry | Lukove slati kao linije | isključeno (tolerancija linija 0.01 kad je uključeno) |
| Visine | Sigurnosna visina (mlaz isključen) / Vrh lima / Dno lima | iz stezanja |
| Prolazi | Držanje mostićima | isključeno |
| Prilaz / odmicanje alata (Lead in / Lead out) | Oblik prilaza i izlaska | Luk |
| Prilaz / odmicanje alata (Lead in / Lead out) | Duljina prilaza alata / Duljina odmicanja alata | 3 / 2 |
| Posmaci | Posmak rezanja | 100 |
| Posmaci | Vrijeme probijanja / Kašnjenje abraziva | 1 / 0 |

**Širina reza.** Putanja alata je središte mlaza: svaki rezni pomak odmaknut je od izratka za polovicu širine reza, na stranu otpada. Izvodi se jedan rez kroz cijelu debljinu, zadan na vrhu lima; nema koraka po dubini.

**Mostići.** **Hold with tabs** ostavlja neprorezane razmake širine **Tab width** koji drže izradak u limu. **Automatic tabs** raspoređuje zadani broj mostića, ili po jedan mostić na svaki razmak, ravnomjerno oko svake vanjske konture, podalje od oštrih uglova. Kad je zadan razmak, nijedan rez između dva mostića nije dulji od tog razmaka: ako se mostić mora odmaknuti od ugla, CamCraft dodaje još jedan mostić. Položaj mostića pripada konturi najbližoj njegovim koordinatama X, Y. Nadjačavanje za konturu daje konturi najbližoj svojoj točki vlastite automatske mostiće ili nijedan. **Suppress an automatic tab** (kartica Passes) izostavlja automatski mostić najbliži točki koju zadate, unutar širine mostića uvećane za polumjer širine reza; ostali mostići zadržavaju svoja mjesta. Točka koja ne označava nijedan automatski mostić, ili dvije točke koje označavaju isti mostić, odbijaju se uz poruku koja ih imenuje. MCP `edit_operation` postavlja popis pomoću `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (kartica Passes) pomiče prvi automatski mostić svake konture za ovoliko duž njezina reza od sredine njezina najduljeg brida; ostali ga slijede, broj mostića ostaje isti, a odmak se nastavlja ukrug po konturi. 0 (zadana vrijednost) postavlja mostiće tamo gdje su uvijek bili. MCP `edit_operation` postavlja ga pomoću `{"tabs": {"start_offset": 10}}`.

**Petlje na uglovima i preklop reza.** Kao kod operacije [Plasma Profile](@/guide/operations/operations-plasma.md), vanjski ugao na kojem rez skreće za zadani kut ili više može dobiti trokutastu ili lučnu petlju u otpadu, a **preklop reza** nastavlja rezati svaku zatvorenu konturu preko njezina početka. Postavljaju se putem MCP-a (`corner_loops` i `overcut`), odbijaju se uz kompenzaciju **In control** i provjeravaju se u odnosu na izradak i njegove susjede, uzimajući u obzir širinu reza. Petlja za koju nema mjesta skraćuje se ili se odbija uz poruku koja je imenuje.

**Prilazi i izlasci.** Probijanje se izvodi u otpadu. Prilaz ili izlazak za koji uz izradak nema mjesta skraćuje se, a uski provrt probija se u svojem središtu.

**Posmaci.** Zadajte parametre rezanja za materijal i debljinu lima prema recepturi mlaznice. Posmak i vrijeme probijanja koje CamCraft nudi kao početno zadane vrijednosti samo su siguran početak.

**Česta odbijanja:** "waterjet profile: no contour to cut" (profil vodenim mlazom: nema konture za rezanje); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (profil vodenim mlazom: donja strana lima je iznad gornje); "the kerf width must be a positive number (it is ...)" (širina reza mora biti pozitivan broj); "the cut feed must be a positive number (it is ...)" (posmak rezanja mora biti pozitivan broj).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
