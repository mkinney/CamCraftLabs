+++
title = "Operacije 2D glodanja"
description = "Po jedan odjeljak za svaku vrstu 2D glodanja i obrade rupa: čemu služi, njene ključne postavke i zadane vrijednosti, šta bira i odbijanja na koja ćete najvjerovatnije naići."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica je referenca za vrste operacija u grupama **Milling 2D** i **Drilling** na vrpci [operacija](@/guide/operations/_index.md) (za Probe pogledajte [Mjerenje sondom](@/guide/operations/operations-probing.md)). Za same kartice i ono što klik bira pogledajte tu stranicu; za to šta odbijanje općenito znači pogledajte [Čitanje poruke o odbijanju](@/guide/reference/refusals.md).

Dužine su u mm (inči u dokumentu u inčima), posmaci u mm/min (in/min). Zadane vrijednosti u nastavku su one s kojima počinje novokreirana operacija: posmak 1200, posmak aksijalnog spuštanja 300, istosmjerno glodanje uključeno, sigurnosna visina 25 iznad vrha pripremka, gornja visina na vrhu modela, donja na dnu modela, dubina rezanja po prolazu 5, razmak između prolaza 3 i, gdje je vrsta ima, ravan odmicanja 10 iznad vrha pripremka. Operacija kojoj je promijenjena vrsta zadržava brojeve koje je već imala. Pocket, 2D Adaptive i 2D Offset, kada se kreiraju s alatom, postavljaju veličinu ulazne zavojnice na 0.4 x radijus alata.

Svaka vrsta operacije provjerava svoj alat. Face, Contour, Pocket, Adaptive, Offset, Slot, Trochoidal slot, Circular i Bore režu ravnim prstastim glodalom ili torusnim glodalom; Slot s **Floor radius** (kanal s okruglim dnom) reže kugličnim prstastim glodalom; Trace i Engrave prihvataju bilo koje glodalo ili konusni alat; V-Carve prihvata samo glodalo za obaranje ivica (V-glodalo); Slot Undercut prihvata samo glodalo za T-kanale, glodalo za utore za klin, glodalo za lastin rep ili lollipop glodalo. Pogrešan alat se odbija uz poruku koja ga imenuje ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), a za dokument bez odgovarajućeg alata javlja se da treba dodati alat u biblioteku alata.

Koristite Ctrl+click da sastavite izbor elemenata od više ivica. CamCraft prihvata prvu ivicu čak i kada ta ivica sama ne može definisati područje; **Generate** provjerava dovršeni izbor. Aktivirani red Boundary prihvata površine i ivice bez obzira na način odabira na alatnoj traci. Njegova otvorena granica može sadržavati odvojene lance koji zadržavaju područje između sebe. Lanci koji se sijeku, dodiruju ili su dvosmisleni odbijaju se; Contour i dalje ide po jednom otvorenom graničnom lancu. Granice Include i Exclude moraju ostati zatvorene. Granica Include ili Exclude može biti i zatvoreni lanac ili cijeli sloj postavljene DXF skice. Otvoreni lanac se tu odbija uz poruku koja ga imenuje ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Granica ograničava putanju ili se odbija. Kod operacije čišćenja kao što je 2D Pocket, Include koji u cijelosti leži unutar već obrađenog područja "adds no area, so it limits nothing" (ne dodaje područje, pa ništa ne ograničava) i pri generisanju se odbija uz poruku koja ga imenuje: da rez zadržite unutar te petlje, umjesto toga je postavite kao **Boundary**. Granica koja se duž ose alata operacije vidi ivično ne omeđuje tu nikakvo područje i odbija se kada je postavite. Putanja alata spremljena prije ovog pravila jednom se prikazuje kao **Stale** i ponovo se generiše.

Na **Geometry > Boundary > Tool**, **Inside boundary offset** pomjera odabranu ivicu ili petlju površine prije ograničavanja alata na područje: pozitivna vrijednost širi područje prema vani, a negativna ga sužava. **Outside boundary offset** pomjera samo granicu otvorene granične linije na strani pripremka; odabrana ivica ostaje na mjestu. Na primjer, Outside boundary offset -2 mm povlači prolaze u praznom hodu 2 mm prema unutra bez pomjeranja ivice na strani dijela. Zatvoreno područje nema vanjsku stranu, pa ta postavka tu nema učinka. Granice koje se sijeku ili su dvosmislene i dalje se odbijaju; ispravite odabir umjesto da dodajete odmak.

Plava prikazuje hod operacije; isprekidana narandžasta prikazuje prilaz i odmicanje alata; siva prikazuje obradak. Ove sheme nisu generisane NC putanje i nisu u mjerilu.

<a id="dxf-profiles"></a>

## DXF profili

DXF profil pripada pripremku stezanja; to nije solid model. Pogledajte [Postavljanje DXF profila](@/guide/set-up/setups.md#place-a-dxf-profile). 2D operacija može navesti profil kao svoj izvor. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive i 2D Offset generišu se iz odabranih lanaca ili slojeva.** Ostale 2D vrste, uključujući Face, odbijaju uz poruku koja ih imenuje i ne ostavljaju putanju alata. 2D Contour, 2D Chamfer, Trace i Engrave generišu se i iz cijelog profila. Chamfer zahtijeva zatvorene nacrtane lance: otvoreni crtež ne daje stranu materijala. Da biste skosili otvorenu ivicu dijela, umjesto toga odaberite tu ivicu na modelu; otvorena ivica modela uzima svoju stranu od stijenke ispod nje. Contour, Trace i Engrave podržavaju i otvorene lance, uz vlastita ograničenja. Cijeli profil se odbija kao izvor za 2D Pocket, Adaptive i Offset. Umjesto toga odaberite željene zatvorene lance ili sloj. Slot i Trochoidal slot zahtijevaju jednu odabranu konturu ili središnju liniju kanala, a ne cijeli profil. Jedna operacija reže jedan lanac: napravite po jednu operaciju za svaki kanal u sloju. Središnja linija može biti ravna ili zakrivljena (linije i tangentni lukovi, pogledajte Slot u nastavku). Zatvoreni lanac se uvijek čita kao kontura kanala, nikada kao središnja linija. Wire Contour, izvan grupe za glodanje, podržava jedan odabrani zatvoreni lanac, uz svoje provjere žice i pripremka. Profil nema vrh ni dno modela: koristite pripremak ili fiksne visinske reference. Nagnute 3+2 operacije na profilima se odbijaju.

Za [2D Chamfer](#2d-chamfer) nacrtani lanac ne daje dozvolu za skošenje dijela koji se zadržava. Provjera preklapanja za cijeli izbor koristi uzorkovana područja, uz dozvoljeno odstupanje za krivulje i rešetku opisano u nastavku. To nije tačan test presjeka izvornih krivulja. Identični lanci i ugniježđeni lanci koji dijele granicu također se odbijaju. Ove provjere se primjenjuju prije generisanja za svaki odmak vrha i stranu materijala, uključujući Auto. Odvojena i strogo ugniježđena uzorkovana područja, kao i ona koja se dodiruju ivicom ili tačkom, i dalje su prihvatljiva, uz niže navedene provjere strane, alata i slobodnog prostora za odmak. Analitički ugniježđene krivulje koje su bliže jedna drugoj od greške njihovog uzorkovanja mogu imati uzorkovane granice koje se sijeku i biti odbijene. Sitni aliasing efekti rešetke također mogu stvarni dodir pretvoriti u odbijanje zbog podudarnih granica; ovo nije garancija da će se svaki stvarni dodir ili ugniježđena krivulja generisati.

## Floor stock

Na **Heights** u **Face**, **2D Contour** ili **2D Pocket**, postavite **Floor stock** da podesite posljednji nivo rezanja. Pozitivna vrijednost ostavlja materijal iznad **Bottom Z** ili **Cut Z**. Negativna vrijednost reže ispod te visine tamo gdje to dopuštaju provjere dijela, pripremka i stezne naprave. Nula zadržava uobičajene nivoe rezanja. **Stock to leave** i dalje određuje radijalni dodatak za obradu na stijenci. CamCraft odbija posljednji nivo koji je na visini **Top Z** operacije ili iznad nje. Za dodatak za obradu za **Face** različit od nule, uključite **Stage down to Cut Z** i postavite **Top Z** i **Stepdown**. **Top Z** daje CamCraftu izričitu granicu za posljednji rez. Za **Face** u jednoj ravni bez **Top Z**, ostavite **Floor stock** na nuli.

Stariji projekti i recepti rezanja bez spremljenog **Floor stock** učitavaju se s nulom. Biblioteka koja sadrži bilo koji dodatak za obradu različit od nule koristi verziju 2 recepta rezanja. Stariji CamCraft odbija cijelu biblioteku dok god bilo koji recept u njoj ima dodatak za obradu različit od nule. Biblioteka u kojoj su svi dodaci za obradu nula koristi verziju 1.

## Face

<!-- catalog:examples:start -->
**Primjeri**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Pogled odozgo na paralelne prolaze čeonog glodanja preko vrha pripremka.](../../../operation-paths.svg#Face)

**Namjena:** uklanjanje pripremka iznad dijela, obično kao prva operacija. Nova operacija Face reže od vrha pripremka naniže do vrha dijela, u koracima. Početak i izlaz su **Automatic**. U otvorenoj grupi **Geometry**, **Pick start** ili **Pick exit** i klik na dio ili pripremak upisuju tačku; generator je privlači na ugao površine. **Type X Y** kreće od automatskog ugla. Izaberite ovu operaciju umjesto džepa kada je područje koje treba očistiti cijeli vrh pripremka, a ne područje unutar dijela.

**Odabir:** nije potreban. Prema zadanim postavkama čeono obrađuje cijelu konturu pripremka; odabirom se ograničava na manje područje.

Kada odaberete površinu, legenda visina u prikazu modela pokazuje red **Picked face** pod **Cut**: visinu površine i pripremak iznad nje. Taj red ne mijenja nijednu visinu. Ako odabir ne daje ravan, red navodi zašto i šta umjesto toga odabrati. Na primjer, "open body" (otvoreno tijelo) ima rupu u svojoj mreži: popravite mrežu ili odaberite površinu zatvorenog tijela. U uskom prikazu red zauzima dvije linije ili prikazuje samo visinu ili uzrok.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Cut Z | vrh modela + 0 (vrh pripremka + 0 kada nijedan dio nije učitan) |
| Visine | Stage down to Cut Z (Top Z, Stepdown) | uključeno: Top Z prazno (od vrha pripremka), Stepdown 0.5 mm |
| Visine | Floor stock | 0 |
| Prolazi | Stepover (razmak po Y) | 3 |
| Prolazi | Holes | Lift over (ili Cut across air, lift over islands; Cut straight through) |
| Prolazi | Pass starts at | Auto, ne koristi se: redovi idu od ivice do ivice, pa nema redoslijeda iznutra ili izvana |

Na kartici **Passes** uključite **Arc turns at row ends** da zaoblite okrete između redova čeonog glodanja. Uz **Arc radius = half the row spacing**, okret je polukrug tamo gdje može stati. Da postavite manji **Arc radius**, isključite to polje za potvrdu. Tamo gdje ima mjesta, CamCraft spaja dva četvrtinska luka ravnim pomakom izvan područja čeonog glodanja.

**Do not touch** se nalazi na **Geometry > Boundary > Boundaries**. Izaberite **Pick protected**, odaberite površine modela ili lance ivica, zatim izaberite **Done** i **Apply**. **Clearance** dodaje prostor oko cijelog sklopa alata (zubi, drška i držač alata). Redovi čeonog glodanja zaustavljaju se prije zaštićenih stavki kada na svakom nivou ostaje siguran prostor; materijal tu ostaje neobrađen čeonim glodanjem. Kada zaštićena stavka blokira jedan ili više nižih nivoa čeonog glodanja, tako da bi se čeona obrada zaustavila iznad **Cut Z**, CamCraft odbija operaciju uz poruku koja je imenuje (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), umjesto da se zaustavi prije cilja samo uz napomenu. Kada nijedan nivo nema siguran prostor za čeono glodanje, CamCraft odbija uz poruku `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Zaštićene stavke ostaju istaknute dok je operacija odabrana.

**Najveći razmak između prolaza.** Operacija Face odbija razmak između prolaza veći od širine koju njen alat očisti u jednom redu: između dva reda ostalo bi rebro. Vretenasto glodalo očisti širinu jednaku svom prečniku. Torusno glodalo očisti svoj ravni dio, odnosno prečnik umanjen za dva radijusa zaobljenja vrha: torusno glodalo od 10 mm s radijusom zaobljenja vrha od 1 mm uzima najviše 8 mm. Čeono glodalo s izmjenjivim pločicama očisti svoj rezni prečnik na vrhu (DC) umanjen za dva radijusa vrha, a ne veći prečnik na gornjem kraju njegovog reza: glodalo od 45 stepeni s DC 50 i vrhom od 0.8 mm uzima najviše 48.4 mm. Nova operacija Face počinje s 3 mm za svaki alat, zato za vretenasto glodalo od 2 mm postavite manji razmak između prolaza. Čeona obrada kojoj je dovoljan samo jedan red ne čita razmak između prolaza.

**Šta ravni dio ne dosegne.** Torusno glodalo ili glodalo s napadnim uglom ostavlja materijal obratka iznad Cut Z tamo gdje njegov ravni dio ne dopire: uz stijenku, duž ivica površine šire od ravnog dijela koja zahtijeva samo jedan red i pored premoštene rupe. Operacija se tada prikazuje kao nepotpuna, a njena napomena daje veličinu: širinu trake, visinu i širinu grebena u uglu ili površinu pored rupa. Ravno vretenasto glodalo ne ostavlja takav greben.

**Česta odbijanja:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (razmak između prolaza ostavlja trake koje alat ne može dosegnuti); "staged facing needs a positive stepdown" (čeono glodanje u nivoima zahtijeva pozitivnu dubinu rezanja); "Top Z (first cut level) is below Cut Z" (Top Z, nivo prvog reza, nalazi se ispod Cut Z); "clearance plane not above the first cut level" (sigurnosna ravan nije iznad nivoa prvog reza); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (nije moguće čeono obraditi do Cut Z bez dodirivanja zaštićenih stavki).

<a id="2d-contour"></a>

## 2D Contour

<!-- catalog:examples:start -->
**Primjeri**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Pogled odozgo na jedan odmaknuti profil koji se prati oko stijenke.](../../../operation-paths.svg#Contour)

**Namjena:** jedna stijenka, iznutra ili izvana, koja se prati na nizu nivoa: profili, ispusti i provrti. Odaberite ovu operaciju umjesto džepa kada treba rezati samo stijenku.

**Odabir:** površine ili zatvoreni lanci ivica za stijenku; otvoreni lanac može se dodati kao otvorena granica.

**Stranica Contour.** 2D Contour ima stranicu s jednom kolonom, bez kartica. Statusna traka na vrhu prikazuje jednu riječ stanja: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** ili **Blocked**. Ispod nje, šest sklopivih grupa sadrži postavke: **Tool and cutting data** (alat i režimi rezanja), **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** i **Accuracy and output**. Sklopljena grupa prikazuje sažetak svojih vrijednosti u jednom redu, a grupa s problemom prikazuje oznaku upozorenja. Svaki red visine (**Clearance**, **Retract**, **Top**, **Bottom**) ispod sebe prikazuje svoj rezultat kao Z u odnosu na nultu tačku radnog predmeta tog stezanja; tamo gdje se ne može navesti Z u odnosu na nultu tačku radnog predmeta (koordinatni sistem obratka (WCS) koji je zaokrenut, preokrenut ili za dio u vretenu), prikazuje globalni Z i navodi razlog. **Generate**, **Apply** i **Close** nalaze se u dnu stranice; **Rename**, **Clear toolpath**, **Discard edits** i **Delete operation** nalaze se u njenom meniju s dodatnim opcijama.

**Finish in this operation** (grupa Passes) izvodi niz fine obrade nakon prolaza grube obrade. Kada je isključeno, operacija nema zapis o finoj obradi. Kada je uključeno, niz počinje sa **Finish allowance** (`A`) od 0.25 mm (radijalni materijal koji prolazi završne obrade uklanjaju povrh vrijednosti **Stock to leave** `S`), **Finishing passes** (`N`) 1 (1 do 64) i **Spring passes** 0 (0 do 4).

- **Radijalni pojasevi:** pojas grube obrade reže na `S + A`, svaki prolaz završne obrade `i` (`1..=N`) reže na `S + A * ((N - i) / N)`, tako da posljednji prolaz završne obrade dolazi na `S`, a svaki prazni prolaz ponavlja tu konačnu putanju po stijenci na `S`. Konačni **Stock to leave** (`S`) ostaje na stijenci i dnu. Na primjer, `S = 0` mm, `A = 0.30` mm, `N = 2` i `1` prazni prolaz daju dodatke za obradu po pojasevima `0.30, 0.15, 0, 0` mm: pojas grube obrade ostavlja `0.30` mm, prolaz završne obrade 1 ostavlja `0.15` mm, prolaz završne obrade 2 reže do `0` mm (`S`), a prazni prolaz ponavlja tu putanju po stijenci na `0` mm. Uz `S = 0.10` mm i iste `A`, `N` i prazni prolaz, svaki pojas je za `0.10` mm veći (`0.40, 0.25, 0.10, 0.10`) i ostaje `0.10` mm dodatka za obradu koji se ostavlja; dodatak za završnu obradu `A` je materijal između pojasa grube obrade i `S`, a ne konačni dodatak na dijelu.
- **Finish feed:** **Override finish feed** (grupa Tool – alat), kada se uključi, kopira trenutni posmak **Feed** u **Finish feed**, a zatim ga zadržava neovisno o kasnijim izmjenama vrijednosti **Feed**; kada se isključi, prolazi završne obrade i prazni prolazi ponovo preuzimaju **Feed**. Ta zamjenska vrijednost ostaje u operaciji dok je niz isključen.
- **Prilazi i odmicanja, povlačenja i odbijanja:** svaki pojas ponovo koristi postavke prilaza i odmicanja te operacije i između radijalnih pojaseva povlači alat na sigurnosnu ravan. Vrijede postojeća ograničenja kompenzacije glodala (G41/G42), a ako se kod nekog kasnijeg pojasa ne može napraviti čist rez, operacija se odbija, a poruka je imenuje.
- **Kada koristiti zasebnu operaciju:** koristite zasebne operacije grube obrade i fine obrade kada je za završnu obradu potreban drugi alat ili drugačija strategija ulaza, a za čišćenje površine džepa koristite zaseban završni prolaz operacije **2D Pocket** umjesto ponavljanja putanje za čišćenje površine. Apply šalje vrijednosti kroz istu izmjenu kao MCP, koja se može poništiti, a neispravna vrijednost se odbija uz navođenje njenog naziva.

Kod postavljenog DXF profila svaki otvoreni lanac skice ima izbor **Centerline**, **Left** ili **Right** pod **Per-chain overrides**. Left i Right postavljaju središte alata na udaljenost od lanca jednaku jednom poluprečniku glodala plus **Stock to leave**. Prvi primitiv u redoslijedu uvoza koji pripada lancu određuje njegov smjer. Direktni entiteti dolaze prije razvijenih INSERT elemenata; vlastiti elementi bloka dolaze prije ugniježđenih INSERT elemenata. Zrcaljenje se primjenjuje prije ovog izbora. Primitivi mješovitih smjerova nemaju jedinstven nacrtani smjer, zato provjerite prijavljene krajnje tačke i pregled. Left i Right koriste taj smjer nakon **Reverse**; promjena postavke operacije za istosmjerno glodanje mijenja smjer rezanja, a ne odabranu fizičku stranu. Centerline zadržava postojeće vođenje alata po lancu. Izričit izbor Left/Right ima prednost nad postavkom Side operacije za taj lanac. Zatvoreni lanci skice zadržavaju svoje izbore Auto, Inside i Outside.

Ponovni odabir geometrije ili promjena izvora uklanja naslijeđene izbore Left/Right za lance koji više nisu odabrani; Undo zajedno vraća izvor i njegove izbore. Stari neaktivni redovi Inside/Outside ili Reverse nemaju učinka. Izričito zadan red Left/Right mora imenovati odabrani otvoreni lanac; u suprotnom se odbija, a poruka ga imenuje, uključujući i nakon otvaranja projekta. Ako se odabrani profil ne može pročitati, CamCraft zadržava njegove izbore i prijavljuje grešku čitanja umjesto da ih prešutno obriše.

MCP koristi istu postavku u `set_operation_geometry`: odabir `sketch_chain` može sadržavati `"side":"left"` ili `"side":"right"`, uz neobavezni `"reverse":true`. Za otvorenu središnju liniju izostavite `side` ili zadajte `null`. Za otvoreni lanac skice `list_features` vraća `drawn_start` i `drawn_end` u globalnim koordinatama. Left/Right birajte gledajući od `drawn_start` prema `drawn_end`, a zatim primijenite Reverse. Za zatvoreni lanac oba polja su null. Starija polja `start` i `end` zadržavaju svoj kanonski redoslijed za postojeće klijente i za nepromijenjeno kretanje po središnjoj liniji bez odabrane strane; ona ne označavaju smjer na crtežu. Inside/Outside na otvorenom lancu i Left/Right na zatvorenom lancu odbijaju se uz navođenje naziva lanca. Ovi izbori po lancu ne mijenjaju kontrole strane materijala pod **Boundaries** i ne primjenjuju se na 2D Chamfer.

Lanac skice s odabranom stranom koji dodiruje sam sebe, vraća se istim putem ili ima presavijen odmak odbija se uz navođenje naziva lanca. Njegovo glavno vođenje po lancu, aksijalno spuštanje, prilazi i odmicanja te produžeci prilaza i odmicanja moraju na dubini rezanja biti udaljeni od odabranih zatvorenih stijenki i otvorenih stijenki s odabranom stranom najmanje za poluprečnik glodala plus **Stock to leave**. Dopušteno odstupanje za dodir je manja od sljedeće dvije vrijednosti: 0.01 mm ili polovina tog odmaka; stvarni kontakt se i dalje odbija. Prilaz ili odmicanje koje presijeca drugi krak te stijenke odbija se čak i u poslovima koji imaju samo pripremak. Putanje zatvorenih lanaca također se provjeravaju u odnosu na otvorene stijenke s odabranom stranom, uključujući visinu njihovog izvornog vrha kada se ona prenese u rez. Poruka o odbijanju imenuje stijenku i lanac koji se reže ili navodi da se radi o grupi kada se više zatvorenih petlji reže u jednom prolazu. Otvorene središnje linije bez odabrane strane nisu stijenke i zadržavaju zadano kretanje, ali njihovi konačni rezovi također moraju zaobići stijenku s odabranom stranom u istoj operaciji. Za namjerno presijecanje koristite zasebnu operaciju po središnjoj liniji. Ako nema otvorenog lanca s odabranom stranom, dosadašnje ponašanje ostaje nepromijenjeno. Središnje linije bez odabrane strane zadržavaju i svoje dosadašnje poruke o odbijanju. Za to vođenje po lancu odbijaju se i mostići te odabiri početka/izlaza na izvoru. I dalje vrijede postojeće provjere kompenzacije na upravljačkoj jedinici/kompenzacije habanja za otvorene lance; prilazi i odmicanja, nivoi po dubini, ulazi i povezni pomaci zadržavaju dosadašnje ponašanje. Prije postprocesiranja provjerite pregled i generisanu putanju.

Ove dodatne provjere stijenki koriste aproksimacije tetivama, a ne tačnu udaljenost do krive. CL lukovi zahtijevaju visinu luka nad tetivom od 0.001 mm; uzorci DXF lanaca zahtijevaju 0.0001-0.0005 mm, ovisno o toleranciji operacije. Svako uzorkovanje ograničava luk na najviše 1024 segmenta. Kada se te zahtijevane greške postignu, stvarni razmak može biti oko 0.0015 mm manji od uzorkovanog rezultata, i to povrh dopuštenog odstupanja za dodir. Na vrlo velikom luku ograničenja uzorkovanja mogu učiniti njegove tetive manje tačnim. Provjera tada zahtijeva veći razmak, tako da ova granica i dalje vrijedi. Vertikalni (XZ ili YZ) ulazni luk može biti odbijen neposredno iznad materijala, unutar dvostruke vrijednosti vlastite greške tetive. Ako tetive otvorenog lanca s odabranom stranom previše odstupaju da bi se provjerilo njegovo vlastito vođenje po lancu, lanac se odbija, a poruka ga imenuje. Podijelite tu krivu na kraće lukove. Zatvoreni lanac ne odbija se samo zbog toga, nego tek kada mu se približi rez s odabranom stranom.

Promjena uvezene geometrije, slojeva ili redoslijeda crtanja u izvornom crtežu čini operaciju s lancem Left/Right zastarjelom. To se odnosi i na lance koje niste odabrali te na promjene koje zadržavaju svaki ID lanca. Ponovo je generišite.

Uz **Do not touch** pregled i dalje prikazuje nazivno vođenje po lancu. On čita zaštićene stavke kako bi se uskladio s odlukom generisanja; Generate provjerava putanju rezanja koja preostane nakon što je zaštićena područja skrate. U stezanju s nagnutom nultom tačkom radnog predmeta pregled može prikazati vođenje po lancu koje Generate odbija.

| Grupa | Postavka | Zadano |
|---|---|---|
| Geometry | Strana (Side) | Auto (Inside, Outside); Auto se na osnovu odabranih prstenova može razriješiti u Inside, i to javlja |
| Visine | Odmicanje alata (između prolaza) | vrh pripremka + 10 |
| Visine | Dubina rezanja | 5 |
| Visine | Floor stock | 0 |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Broj / širina / visina mostića | 0 / 5 / 1 |
| Prilaz alata / odmicanje alata | Prilaz alata / odmicanje | Linear, dužina 8 (None, Arc, Tangential, Perpendicular) |
| Prilaz alata / odmicanje alata | Ulaz | Plunge, radijus spirale 1 |
| Tačnost i izlaz | Tolerancija | 0.01 |

Mostić ne smije biti viši od reza. Kada su mostići uključeni, visina mostića veća od dubine reza (Top Z minus Bottom Z) odbija se uz poruku koja je imenuje, na primjer "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)" (visina mostića veća je od dubine reza), tako da se preskok mostića nikada ne može podići iznad sigurnosne ravni.

**Položaji mostića.** Prema zadanim postavkama mostići se ravnomjerno raspoređuju po svakom zatvorenom prstenu. Da biste svaki mostić postavili tamo gdje je potreban za posao, zadajte njegov položaj kao X/Y tačku modela: na MCP-u `edit_operation` s `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (broj mora biti jednak broju položaja); datoteka projekta čuva ih pod `picks.tabs`, a takva datoteka snima se kao verzija 104, tako da je stariji CamCraft odbija umjesto da mostiće rasporedi ravnomjerno. Stranica Contour za sada prikazuje samo broj mostića. Svaki položaj pripada zatvorenom prstenu koji mu je najbliži - odaberite na stijenci ili pored nje, unutar jednog i po promjera alata plus dodatak za obradu od putanje alata - i tu se centrira jedan mostić. Svakom prstenu na koji bi broj mostića postavio mostiće - svakom prstenu rezanom ispod vrha mostića, a kod konture cijelog modela prstenovima svakog dubinskog pojasa - potreban je najmanje jedan položaj: prsten bez položaja mogao bi osloboditi svoj dio rezanjem, pa se kontura odbija, a lokacija odbijanja označava taj prsten. Samo prsten na koji ne stane nijedan mostić ostaje cijeli ispod vrha mostića, kao i kod zadavanja broja mostića. Poruka o odbijanju imenuje mostić po njegovom broju na listi. Za ovaj mostić vrijedi isto pravilo kao i za mostić zadan brojem: ispod vrha mostića ostaje neizrezana njegova širina plus promjer alata, a više tamo gdje je to zbog ugla ili prilaza alata potrebno da se zadrži širina; mostić se nikada ne pomjera. Položaj na kojem se pravilo ne može ispoštovati odbija se uz poruku koja ga imenuje i ništa se ne reže: položaj izvan svih prstenova, dva mostića koja se preklapaju ili srastaju u jedan, mostić duži od svog prstena, prsten koji se ne reže ispod vrha mostića, mostić u koji zarezuje drugi rez. Početna tačka uz zadane položaje, nagnuta (3+2) kontura, izvor iz DXF skice, otvorene dionice i stavke **Do not touch** za sada ne prihvataju zadane položaje; njihov odabir u prikazu modela i lista na stranici Contour dolaze u sljedećoj fazi.

**Side Auto na odabranom prstenu** očitava dio na nivou samog prstena. Gleda neposredno ispod vrha i neposredno iznad dna visinskog raspona odabranih elemenata i provjerava na kojoj se strani nalazi materijal. Rub slijepog provrta zato se reže iznutra, iako dno provrta gledano odozgo ispunjava vanjsku konturu dijela. Ako se ta dva nivoa ne slažu ili se materijal nalazi s obje strane, Auto odbija uz poruku koja imenuje razlog: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside" (Side Auto ne može utvrditi na kojoj je strani prstena materijal; postavite Side na Inside ili Outside). Tada sami postavite Side. Ako nijedan nivo ne pokazuje materijal ni s jedne strane (dio od lima), odlučuje vanjska kontura dijela.

Odbija se i odabrani prsten čija izabrana strana na svakom nivou zalazi u dio, umjesto da se reže samo gornja ravan u prazno. Na primjer, Outside na stijenci rupe: poruka imenuje prsten, vrh dijela i rješenje: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment" (odabrani prsten ni na jednom nivou ispod vrha dijela ne nailazi na svoju stijenku: glodalo s vanjske strane prstena zalazi u materijal dijela; ako prsten ograničava rupu, postavite Side na Inside, a u suprotnom provjerite granicu kretanja alata). Contour cijelog modela ostaje nepromijenjen. Gdje Contour cijelog modela ostavlja pripremak da stoji između prolaza alata duž dviju vanjskih kontura, napomena imenuje mjesto i visinu ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off" (kontura cijelog modela: pripremak ostaje između prolaza alata duž dviju vanjskih kontura, kontura ga ne uklanja i tanka stijenka se tu može odlomiti)). Putanja alata je ista; uklonite taj pripremak džepom ili provjerite može li stijenka ostati stajati.

Otvorena dionica odabrana na dijelu reže se sa svoje strane prema praznom prostoru, s odmakom jednakim radijusu alata plus dodatak za obradu. Kod dionice odabrane na pripremku, **Side** umjesto toga bira odmak: Inside ide prema pripremku, a Outside od njega. Auto ide od dijela; za to mu je potreban dio kod kojeg je na svakom nivou jasno s koje se strane nalazi. Nejednoznačna strana se odbija. Pregledajte generisanu putanju prije postprocesiranja. CamCraft odbija otvorenu dionicu čija se strana prema praznom prostoru mijenja ili čiji odmak zarezuje u dio koji se zadržava. Dionica s izvorom na dijelu uz koju nema materijala dijela zadržava kretanje po središnjoj liniji, a napomene o putanji to navode.

Na kartici **Passes** uključite **Arc turns at corners** da biste zaoblili uglove koji skreću prema praznom prostoru. Uglovi koji skreću prema dijelu ostaju oštri, a napomene o putanji ih navode. **Arc radius = tool radius** je automatska postavka. Isključite je da biste unijeli **Arc radius**.

Unutrašnji **Ramp** ulaz spušta se duž prilaza i prstena pod uglom ulaza. Ako ugao ulaza nije zadan, iznosi 3 stepena, nezavisno od ugla poveznog pomaka. Ako za tu rampu nema dovoljno prostora, putanja javlja čime ju je zamijenila i koristi posmak za aksijalno spuštanje. Pročitajte generisane napomene o ulazu.

Na vanjskoj konturi **Ramp** se također spušta duž prilaza alata i prstena na svaki nivo. **Helix** koristi istu rampu, a ne spiralno orbitiranje; napomena o putanji jednom objašnjava tu zamjenu. Zadana vrijednost **Plunge** ostaje nepromijenjena. Tamo gdje na nivou stoje mostići ili su prilaz alata i prsten prekratki za ugao rampe, putanja umjesto toga koristi spuštanje koje na prilazu alata tek okrzne materijal i navodi razlog. Pregledajte te napomene i generisano spuštanje. Ovo ne garantuje rampu između svaka dva prstena na istoj dubini.

**Arc** ulaz na vanjskoj konturi spušta se pored stijenke, po luku koji završava u smjeru prvog reza. Brzi hod zaustavlja se na visini **Plunge height** iznad vrha pripremka (zadano 2 mm), kao i kod ostalih ulaza. Alat se zatim posmakom za aksijalno spuštanje spušta do početka luka. Cijeli luk izvodi se radnim posmakom za rezanje, uključujući i njegov strmi prvi dio. Da biste usporili luk, postavite **Entry feeds > Ramp / helix / arc feed**.

Rampa preko zakrivljenog ili lučnog prilaza alata ostaje u praznom prostoru prilaza alata kada spuštanje tu stane, a po prstenu ide samo kada je prilaz alata prazan ili prekratak. Lučni segmenti rampe zapisuju se kao spiralni lukovi s tolerancijom operacije, a ne kao mnogo kratkih ravnih tetiva; ugao rampe održava se na oba. Ovo zamjenjuje raniju rampu koja se nastavljala sve do stijenke.

Uz kompenzaciju na upravljačkoj jedinici ili kompenzaciju habanja (**In control (G41/G42)** ili **Wear (G41/G42)** pod **Accuracy and output > Cutter compensation > Compensation**), Ramp i Helix ulazi (**Entry > Type**) ili prijelazi između nivoa (**Linking > Level to level**) odbijaju se uz poruku koja ih imenuje (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Budući da se rampa spušta duž prilaza alata i prstena prije nego što se G41/G42 aktivira, registar radijusa glodala ili habanja na upravljačkoj jedinici ne primjenjuje se na to spuštanje, pa bi ono moglo zarezati u gotovu stijenku. Koristite ulaz i prijelaz **Plunge** ili **Arc**, ili prijeđite na kompenzaciju **In computer**; nemojte uklanjati provjeru kompenzacije da biste dobili putanju.

**Kompenzacija na upravljačkoj jedinici i kompenzacija habanja na otvorenoj konturi.** **In control** i **Wear** rade i na otvorenoj konturi čija je strana materijala poznata: na lancu skice postavljenom na Left ili Right, na otvorenoj granici sa zadržavanjem Inside ili Outside i na otvorenoj dionici ivica odabranoj na dijelu uz koju se nalazi materijal. Otvorena središnja linija nema stijenku od koje bi se računao odmak i i dalje se odbija uz poruku koja je imenuje: lanac skice bez postavljene strane, otvorena granica na svojoj središnjoj liniji (zadržavanje On) ili dionica uz koju nema materijala dijela. Za njih odaberite **In computer**. G41/G42 se aktivira pri ulasku, a G40 ga poništava pri izlasku, pa prilazima i odmicanjima treba prostor: Perpendicular ili Linear prilaz ili odmicanje dužine najmanje jednake radijusu alata ili, uz Arc ili Tangential prilaz ili odmicanje, produžeci **Before lead-in** i **After lead-out** (**Lead in / Lead out > Extensions**), svaki dužine najmanje jednake radijusu alata. Linear prilaz ili odmicanje produžava se u prazan prostor izvan otvorenih krajeva, tako da se u uzak otvoreni kanal i dalje može ući i iz njega izaći po paralelnim trakama. Mostići, zaobljenja uglova, **Overlap past the start**, povezni pomaci bez odizanja alata, Ramp i Helix ulazi i nagnuta (3+2) stezanja i dalje se odbijaju uz kompenzaciju na upravljačkoj jedinici ili kompenzaciju habanja, kao i odsijecanje pomoću **Do not touch** te unutrašnji ugao ili luk preuzak za glodalo u načinu kompenzacije na upravljačkoj jedinici.

<div class="guide-pair">

![Putanja alata za 2D konturu bez prilaza alata, koja se aksijalno spušta direktno na ugao obratka](../../../images/guide/op-2d-lead-before.png) *Prije: Lead postavljen na None spušta se aksijalno direktno na konturu.*

![Putanja alata za 2D konturu s lučnim prilazom alata od šest milimetara koji se tangencijalno uvija u stijenku](../../../images/guide/op-2d-lead-after.png) *Poslije: Arc prilaz alata ulazi tangencijalno iz slobodnog dijela pripremka.*

</div>

**Česta odbijanja:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (provrt je uži od alata – prebacite Side na Outside ili odaberite manji alat); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (nije moguće izvesti rez u procjepu: uži je od prečnika alata); "a Contour's open boundary must be an open chain" (otvorena granica operacije Contour mora biti otvoreni lanac); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (ova kompenzacija ne radi s tom vrstom ulaza ili prijelaza).

2D Contour prihvata površine i rubove **Do not touch** (grupa Geometry, **Boundaries**). Cijeli alat ostaje izvan njih pri rezovima, prilazima i odmicanjima, poveznim pomacima i aksijalnim spuštanjima. Rez koji ne može ostati izvan njih odbija se, a poruka ga navodi po nazivu.

**Redoslijed fine obrade.** Kada je uključeno **Finish in this operation** (grupa Passes), operacija Contour izvodi niz prolaza fine obrade na odabranim zatvorenim prstenovima, na odabranim otvorenim nizovima te na izvorima cijelog modela i pripremka. Pojas grube obrade reže na dodatku za obradu uvećanom za **Finish allowance**. Prolazi završne obrade zatim se u jednakim koracima primiču stijenci do dodatka za obradu, a svaki prazni prolaz reže na dodatku za obradu. Dno u svakom pojasu ostaje na dodatku za obradu. Pojas grube obrade reže s **Feed**; pojasevi završne obrade i praznih prolaza režu s **Finish feed**, ili s Feed kada nije zadana druga vrijednost, a posmaci prilaza i odmicanja prate posmak svog pojasa. Svaki pojas planira se iznova, s vlastitim prilazima i odmicanjima te dubinskim nivoima, a alat se između pojaseva podiže na sigurnosnu ravan. Jedan radijalni pojas reže se u cijelosti, sa svakim svojim prstenom, nizom i dubinskim nivoom, prije nego što počne sljedeći pojas. Pojas koji se ne može rezati dovodi do odbijanja operacije, a poruka navodi taj pojas i njegovu udaljenost od stijenke, na primjer `rough band 1 of 2 at 6.0000 mm from the wall`.

Jedna lista odabira može sadržavati zatvorene prstenove zajedno s otvorenim nizovima. Svaki radijalni pojas tada prvo reže svoje prstenove, a zatim svoje nizove, i alat se između ta dva dijela podiže na sigurnosnu ravan. Mostići, stavke **Do not touch**, kompenzacija Control ili Wear, 3+2 zakretanje i izvor iz DXF skice odbijaju se zajedno s ovim redoslijedom fine obrade, uz navođenje naziva, i ne režu se kao jedan prolaz.

**Početna tačka na otvorenom nizu.** Početna tačka koju odaberete na otvorenom nizu dijela ili pripremka uzima se na kraju niza na kojem počinje rez. Ta tačka je tačka niza, a ne putanje alata. Odabir na drugom kraju, duž niza ili na početku koji bi mogao pripadati dvama krajevima odbija se uz navođenje naziva, a poruka o odbijanju navodi koji kraj treba odabrati.

**Nečitljivi dijelovi se odbijaju.** Operacija Contour više ne prijavljuje rez, niti "the part is solid below it" (dio je ispod toga pun), kada se dubinski presjek dijela ne može očitati. Putanje po cijelom modelu, po dijelu, putanje izbjegavanja i odabrane putanje odbijaju se uz poruku s nazivom da se presjek ne može očitati (na primjer otvorena ili non-manifold ljuska). Vanjska kontura koja se nakon normalizacije svede na ništa više se ne tumači kao slobodan prostor. Popravite ili ponovo uvezite model, a zatim ponovo generišite.

**Alati koji ne režu preko centra.** Alat koji ne reže preko centra spušta se aksijalno na prilazu alata, ili s nivoa na nivo, samo tamo gdje je cijeli njegov disk izvan deklarisanog pripremka postavke. CamCraft to dokazuje u odnosu na konzervativni obuhvat pripremka, proširen za grešku mreže pripremka (okrugla šipka uključuje stvarni krug između tetiva mreže). Bez deklarisanog pripremka, ili tamo gdje se disk preklapa s obuhvatom, spuštanje se odbija uz navođenje naziva, kao i pripremak čija je vjernost mreže nepoznata.

**Visina početka posmaka.** Grupu **Feed start** na kartici Lead in / Lead out, koja određuje gdje aksijalno spuštanje alata prelazi s brzog hoda na posmak, čitaju samo 2D Contour i 2D Pocket. Svaka druga vrsta operacije odbija zadanu visinu uz navođenje naziva (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** se i dalje prihvata kod svake vrste. Projekat koji je ranije izdanje sačuvalo sa zadanom visinom kod druge vrste otvara se s visinom očitanom kao Auto i s napomenom pri učitavanju koja navodi operaciju.

## 2D Pocket

<!-- catalog:examples:start -->
**Primjeri**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Pogled odozgo na prolaze koji čiste unutrašnjost džepa.](../../../operation-paths.svg#Pocket)

**Namjena:** čišćenje unutrašnjosti zatvorenog područja do dna, pri čemu ostrva ostaju stajati. **Detect pockets / slots** na stranici Model pronalazi džepove i kreira po jedan za svaki red.

**Odabir:** površina dna ili zatvoreni lanac rubova; otvoreni lanac se odbija za uključujuću ili isključujuću granicu.

Na DXF profilu odaberite zatvorene lance ili sloj profila. Lanac unutar drugog odabranog lanca istog profila je ostrvo. Lanci različitih profila nikada ne stvaraju ostrva jedni u drugima. Odabrana petlja jednog profila koja okružuje ostrvo drugog profila čisti i to ostrvo. Otvoreni lanci i lanci koji se djelimično preklapaju odbijaju se uz navođenje naziva kada ih odaberete. Džep na DXF lancima ne prihvata zakretanje. Poništite zakretanje. Visine zadajte prema pripremku, jer DXF profil nema visine modela. 2D Adaptive i 2D Offset prihvataju iste odabire.

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Strategija | Auto (Zigzag, Waterline, Offset rings); Auto bira Waterline za okruglu konturu, a inače Zigzag |
| Prolazi | Razmak između prolaza | 3 |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Optimal load (% od D) | oko 14.6 (koristi ga Offset rings) |
| Prolazi | Pass starts at | Auto (Inside, Outside); koriste ga Waterline i Offset rings |
| Visine | Dubina rezanja | 5 |
| Visine | Floor stock | 0 |
| Prilaz alata / odmicanje alata | Ulaz | Helix, radijus 1 (Plunge, Ramp, Arc) |

**Korak premali da bi ga postprocesor zapisao.** Razmak prolaza (razmak između prolaza, odnosno korak koji daje **Optimal load**) mora biti najmanje 0.001 mm, što je najmanji korak koji zapisana koordinata može prikazati. Manji korak bi dao pomake koji se zaokružuju na istu riječ, pa se odbija uz navođenje naziva prije nego što se izgradi bilo kakva geometrija ("stepover ... mm is below the 0.001 mm posting lattice" (razmak između prolaza manji je od rastera zapisa), ili "optimal-load step ...").

**Ramp bez ugla rampe.** Ulaz **Ramp** bez zadanog ugla rampe spušta se pod 3 stepena duž prvog reza, nikada strmije. Tamo gdje ta rampa ne stane, umjesto nje koristi se zavojnica, a napomena putanje to navodi. Tamo gdje ne stane ni zavojnica, operacija se odbija uz navođenje naziva ("entry refused: no ramp at the default ramp angle and no helix fits" (ulaz odbijen: ne stane ni rampa pod zadanim uglom ni zavojnica)); pokušajte s manjim radijusom zavojnice ili drugim ulazom. Ulaz se nikada ne spušta aksijalno u puni pripremak umjesto rampe.

![Odabrana operacija 2D džepa s panelom parametara Passes i višenivoskom putanjom alata za džep u prikazu](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![2D cik-cak putanja alata za džep sa širokim razmakom između prolaza od četiri zarez pet milimetara, koji ostavlja grubo raspoređene prolaze](../../../images/guide/op-2d-stepover-before.png) *Prije: veći razmak između prolaza (4.5 mm) jače razmiče prolaze.*

![2D cik-cak putanja alata za džep s malim razmakom između prolaza od jedan zarez osam milimetara, koji gustim prolazima popunjava dno](../../../images/guide/op-2d-stepover-after.png) *Poslije: manji razmak između prolaza (1.8 mm) gusto slaže prolaze po dnu.*

</div>

<div class="guide-pair">

![2D waterline putanja alata za džep s direktnim vertikalnim ulazom Plunge pravo u dno džepa](../../../images/guide/op-2d-entry-before.png) *Prije: ulaz Plunge spušta se pravo duž Z.*

![2D waterline putanja alata za džep sa zavojnim spiralnim ulazom koji se pod uglom postepeno spušta na svaku dubinu džepa](../../../images/guide/op-2d-entry-after.png) *Poslije: ulaz Helix spušta se spiralno po programiranom radijusu.*

</div>

**Pass starts at** (kartica Passes) određuje gdje počinje svaki nivo prstenova. To je ista opcija kao kod 2D Offset:

- **Auto** reže prstenove od sredine područja prema van. Kada područje ima ostrvo, a njegov vanjski rub je sa svih strana izvan pripremka, Auto počinje na vanjskom rubu, kao i **Outside**. Tada rez kroz cijeli komad ne oslobađa traku pripremka između ostrva i ruba pripremka.
- **Outside** počinje na vanjskom rubu područja i napreduje prema unutra. Uz containment Outside, vanjski rub je rub pripremka.
- **Inside** počinje na ostrvu ili stijenci dijela i napreduje prema van.

Samo strategije s prstenovima (Waterline, Offset rings) imaju redoslijed prstenova. Kod prolaza u prstenovima oko dijela, povezni pomak između prstenova koji ne može ostati na dubini podiže se na ravan **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** podiže na sigurnosnu visinu, a **Retract plane** ili **Keep down** podiže na ravan odmicanja, pri čemu je ravan navedena u grupisanoj napomeni o podizanju. Ako odaberete **Helix**, **Ramp** ili **Plunge** uz **Inside** ili **Outside** na Waterline ili Offset rings, taj ulaz se zadržava i pojavljuje se jedno savjetodavno upozorenje (`entry_not_recommended`) koje preporučuje **Arc**. Cik-cak redovi i obrada ostatka materijala zadržavaju vlastiti redoslijed i svoje ranije povezne pomake. Kada na njima postavite Inside ili Outside, napomene putanje navode da se ta opcija ne koristi.

**Do not touch** primjenjuje se i na 2D Pocket, uključujući obradu ostatka materijala. Na **Geometry > Boundary > Boundaries** odaberite **Pick protected** i odaberite površine modela ili lance rubova. Odaberite **Done**, postavite **Clearance** i odaberite **Apply**. Zabranjena zona štiti zube, dršku i držač alata pri rezovima, ulazima, poveznim pomacima na dubini, poveznim pomacima brzim hodom i završnom podizanju na sigurnu visinu. Clearance dodaje dodatni razmak na **Stock to leave**. Rez za koji nema sigurnog prostora odbija se uz navođenje naziva; provjerite preostali pripremak oko zaštićenih stavki. MCP alat `set_operation_do_not_touch` postavlja istu zaštitu.

Planirano rasterećenje ugla do kojeg nijedan prolaz ne može doći nije izvršen rez. Napomene operacije identifikuju ugao granice: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Svaki propušteni ugao navodi se jednom, čak i kada se ponavlja na više nivoa. Materijal ostaje u tom uglu. Provjerite putanju i po potrebi promijenite alat, granicu ili izbor rasterećenja; ponovo generišite i provjerite prije postprocesiranja.

**Entry positions (pre-drilled)** (kartica Lead in / Lead out): tekst koji se prikazuje pri prelasku mišem preko prekidača kaže da se alat spušta pravo niz prethodno izbušenu rupu iz ranije operacije bušenja u ovoj postavci kada rupa daje alatu slobodan prolaz do tog nivoa; ostali nivoi zadržavaju metodu Entry iznad njega.

**Upozorenje o pristajanju alata pri uređivanju:** kada alat operacije 2D Pocket nema nijedan položaj unutar tačnog područja koje će Generate rezati (nakon oduzimanja radijusa alata i **Stock to leave**), CamCraft upozorava već pri uređivanju, umjesto da čeka odbijanje pri generiranju. Isti savjet pojavljuje se na kartici **Geometry** te operacije u aplikaciji i kao polje `warning` najvišeg nivoa u MCP odgovorima za `add_operation`, `edit_operation`, `set_tool` i `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Izmjena ipak uspijeva i može se poništiti. Upozorenje se ne prikazuje kada alat stane (na primjer uz ograničenje **Outside** koje reže krećući iz prostora bez materijala), kada je uključena obrada ostatka materijala ili kada se područje za generator ne može izgraditi pri uređivanju (kao kod zakrenutog 3+2 okvira, rotiranog koordinatnog sistema obratka ili konture iz skice), pa se za ispravan džep nikada ne upozorava na osnovu grube procjene.

**Česta odbijanja:** "pocket is narrower than the tool" (džep je uži od alata; za pojas oko dijela čiji je izvor pripremak, poruka o odbijanju navodi pojas pripremka, prečnik alata, dodatak za obradu po stijenci i, kod pravougaonog pojasa, minimalnu bočnu širinu te predlaže manji alat, širu marginu pripremka ili 2D Contour); "stepover leaves bands the tool cannot reach" (uz taj razmak između prolaza ostaju trake koje alat ne može dosegnuti); izbor koji "projects to a line from above and bounds no area" (gledano odozgo projicira se u liniju i ne omeđuje nikakvu površinu).

Pocket, 2D Adaptive i 2D Offset mogu koristiti i dva otvorena ruba dijela kao stijenke pojasa. Kontura pripremka zatvara njegove krajeve. Obje stijenke moraju biti vodoravne, na istoj visini, i pružati se jedna uz drugu bez presijecanja. **Extend past** produžava otvorene krajeve pojasa duž stijenki, bez njegovog proširivanja. Kada je produženje nula, centar alata zaustavlja se za jedan radijus unutar ruba pripremka; produženje od najmanje jednog radijusa prelazi taj rub. Mješoviti izbor otvorenih i zatvorenih elemenata, dvosmisleni pojasevi i ograničenje alata On ili Outside se odbijaju.

Slijepi kanal u obliku slova U može koristiti svoju površinu dna ili sva tri ruba oboda. Dvije bočne stijenke i zatvoreni kraj određuju kanal; kontura pripremka zatvara njegov otvoreni kraj. **Extend past** otvara taj kraj preko ruba pripremka. Stijenka koja nedostaje, nejednake visine stijenki ili dvosmislen otvoreni kraj se odbijaju.

**Arc turns at corners and links** zaobljava uglove kod operacija iz porodice džepova. Neobavezna postavka **Arc radius**, ako nije navedena, jednaka je radijusu alata. Navedeni radijus mora biti najmanje 0.01 mm i ne veći od radijusa alata. Napomene uz putanju navode materijal koji zbog zaobljavanja ostaje u uglovima. Trohoidna metoda (Trochoidal) kod Adaptive odbija ovu opciju jer njene petlje već daju kružno kretanje.

**Rest machining** na kartici **Passes** omogućava da manji alat reže ono što je ranija gruba obrada ostavila. Uključite je, odaberite **Rest stock from > Previous operations**, a zatim **Apply**. CamCraft na svakoj dubini reza očitava materijal koji su ostavile ranije operacije ove postavke; pritom skriva unesene dimenzije prethodnog alata. **Rest allowance** proširuje područje preostalog materijala tako da se preklapa s ranijim rezom. Na primjer, izvedite grubu obradu džepa glodalom od 12 mm, a zatim iza nje postavite operaciju Pocket s alatom od 6 mm da očisti preostale uglove. Generirajte program po redoslijedu. Ako ranije operacije na tim dubinama nisu ništa očistile, reže se cijeli džep; ako ništa ne preostaje, generiranje javlja "no rest material" (nema preostalog materijala).

Obrada preostalog materijala podržava Waterline, Offset rings i Zigzag; Auto koristi Waterline. Stara strategija Pocket Adaptive se odbija. Ako ranije putanje alata nedostaju ili su zastarjele, operacija se odbija, a poruka ih imenuje: "generate the program in order" (generirajte program po redoslijedu) ili "regenerate the program in order" (ponovo generirajte program po redoslijedu). Ranija potisnuta operacija sa zabilježenim rezom također dovodi do odbijanja; poništite njeno potiskivanje ili odaberite **Entered tool**, koji se oslanja na dimenzije koje unesete umjesto da očitava prethodne rezove. Obrada ostatka na osnovu prethodnih operacija odbija se na zakrenutoj operaciji Pocket; uklonite zakretanje ili koristite Entered tool. Predbušeni ulaz i obrada ostatka ne mogu se kombinirati; isključite jedno od toga.

**Rupa kroz dno nije ostrvo.** Preko rupe koja se otvara kroz odabrano dno džepa reže se, a ne ostavlja se da stoji kao ostrvo: cilindrično upuštenje iznad prolazne rupe obrađuje se kao džep alatom koji stane u to upuštenje, a na kanalu s rupama kroz dno ne ostaju rebra preko njega. **Detect pockets / slots** (i MCP alat `detect_pockets`) kao ostrva broje samo unutrašnje prstenove na kojima materijal stoji iznad dna, a ostale navode kao `holes`.

**Otvoreni džep reže se preko svog otvorenog ruba.** Operacija 2D Pocket na odabranom dnu prelazi svaki otvoreni rub, tamo gdje iza njega nema materijala dijela: centar alata ide preko ruba za pola radijusa alata, pa glodalo prelazi rub za jedan i po radijus i ne ostavlja tanak sloj duž ruba niti materijal u uglovima gdje se stijenka spaja s njim. **Stock to leave** se primjenjuje samo na stijenke, ne na otvoreni rub. Zatvoreni džep ostaje nepromijenjen, kao i područje koje ste sami nacrtali pomoću **Boundaries**. Otvoreni urez koji je malo širi od alata se reže; urez uži od alata odbija se, a poruka ga imenuje (isto vrijedi za otvoreno odabrano dno s oštrim unutrašnjim uglom manjim od približno 84 stepena). 3D Pocket primjenjuje isto pravilo na svoje odabrane površine.

<a id="pre-drilled-entry"></a>

### Predbušeni ulaz

Kada je uključeno **Entry positions (pre-drilled)**, operacije 2D Pocket, 2D Adaptive, 3D Pocket i Slot spuštaju alat ravno niz rupu koju je napravila operacija bušenja (Drill) ispred njih u istoj postavci. Svaka druga vrsta operacije odbija taj prekidač, a poruka ga imenuje. Rupa se koristi samo kada je dokazana:

- prečnik izbušene rupe jednak je najmanje prečniku alata uvećanom za po 0.1 mm sa svake strane;
- pripremak koji ostaje nakon prethodnog dijela programa otvoren je ispod diska alata, sve do nivoa na koji se ulazi;
- konus vrha burgije računa se samo tamo gdje je širi od diska.

Nedokazana rupa nikada se ne tretira kao prazan prostor. Kada nijedna rupa nije dokazana (nema operacije bušenja (Drill) ispred, burgija je preuska, rupa se zaustavlja iznad nivoa, alat ne reže preko centra, 3+2 položaj), ostaje metoda ulaza u materijal (Entry) koju ste odabrali, a napomena uz putanju navodi zašto.

- **2D Pocket:** koristi se dokazana rupa iz koje rez može krenuti prema van; svaki nivo spušta se niz nju.
- **Slot:** prolazak duž kanala dijeli se u njegovoj tački najbližoj rupi: rep se reže prema naprijed, a zatim se glava reže unazad nakon novog ulaza niz rupu. Kanal sa zaobljenim dnom (**Floor radius** veći od 0) još ne očitava rupe i to javlja, navodeći ga po imenu.
- **2D Adaptive:** plan Spiral (spirala) širi se iz rupe, s diskom alata kao svojim provrtom, a svaki nivo spušta se niz nju bez helix i bez ramp ulaza. Za to je potrebna rupa za koju je dokazano da je otvorena do posljednjeg nivoa reza, centar rupe najmanje 0.05 mm unutar područja centra glodala, alat koji reže preko centra i **Pass starts at** postavljen na Auto. Obrada ostatka materijala, trohoidna metoda (Trochoidal) i stavke **Do not touch** još ne očitavaju rupe, i svako od njih to javlja u napomeni.
- **3D Pocket:** na običnom nizu nivoa svaki nivo spušta se niz rupu koja je otvorena do ravni tog nivoa, čiji centar leži unutar područja centra glodala za taj nivo i iz koje jedna tetiva unutar tog područja dopire do plana bez presijecanja planiranog prolaza. Kada je **Pass starts at** postavljen na Inside ili Outside, kao i na nivoima koje opslužuje HSM plan, zadržava se njihov vlastiti ulaz.

**Ručno upisana tačka ulaza (2D Pocket).** Rupa koju nije napravila nijedna operacija bušenja (Drill) može se navesti ručno, putem MCP `edit_operation` s `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` i `hole_exists`). Tačka se prihvata samo uz izričit izbor `hole_exists: true`, koji kaže da rupa zaista postoji, i samo na operaciji 2D Pocket s uključenim predbušenim ulazom. Bez tog izbora, na drugoj vrsti operacije ili s neupotrebljivim brojem, odbija se, a poruka je imenuje. Pri generiranju tačka se odbija, uz navođenje brojeva, kada je prečnik rupe manji od prečnika alata uvećanog za po 0.1 mm sa svake strane, kada njen centar leži izvan područja koje džep reže, kada je `bottom_z` iznad najdubljeg reza, kada je džep u 3+2 položaju ili kada njen stub aksijalnog spuštanja ulazi u zabranjenu zonu **Do not touch**. Tačka koja prođe provjeru pridružuje se rupama prethodnih operacija bušenja; putanja ima jednu napomenu koja imenuje tačku i kaže da se ona zasniva na vašem izboru, jer je nijedna operacija ne dokazuje. Uređivanje tačke čini putanju zastarjelom.

## 2D Adaptive

<!-- catalog:examples:start -->
**Primjeri**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Pogled odozgo na kružne prolaze u džepu s malim radijalnim zahvatom.](../../../operation-paths.svg#Adaptive2D)

**Namjena:** gruba obrada džepa uz konstantno bočno opterećenje alata, tako da može raditi dublje i brže nego što to dozvoljava fiksni razmak između prolaza. Odaberite je umjesto operacije Pocket za tvrde materijale ili duboku grubu obradu; to je mehanizam operacije Pocket, s razmakom koji se određuje prema opterećenju.

**Izbor geometrije:** kao kod operacije Pocket. Na DXF profilu vrijede izbori i odbijanja operacije 2D Pocket.

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Optimal load (% od D) | oko 14.6 |
| Prolazi | Dodatak za obradu | 0 |
| Visine | Dubina rezanja | 5 |
| Prilaz alata / odmicanje alata | Ulaz | Helix, radijus 1 |

Adaptive i Offset rings razmiču svoje prolaze za **Optimal load** x prečnik alata, a ne za razmak između prolaza (stepover). MCP ili skriptni poziv koji navodi `stepover` za 2D Adaptive, ili za 2D ili 3D Pocket na Adaptive ili Offset rings, odbija se, a poruka ga imenuje: postavite `optimal_load` (stepover / prečnik alata, najviše 0.5) i izostavite `stepover`. Stepover koji je spremio raniji poziv ne odbija se.

Ulaz po zavojnici drži se dovoljno blagim da prvi krug nakon njega ostane unutar ograničenja opterećenja koje koristi planer. Strmiji korak zadržava se na toj granici, a putanja alata to navodi ("adaptive: helix pitch held at ... mm"). Kada ta granica zahtijeva više zavoja nego što postprocesor može ispisati za zavojnicu, džep se odbija porukom koja ga imenuje; koristite ulaz u materijal rampom ili aksijalnim spuštanjem, ili dublji nivo.

Trohoidni prolazi čišćenja operacija 2D i 3D Adaptive provjeravaju se prema ograničenju zahvata. Ako prolaz čišćenja zahvata više od ograničenja, taj se prolaz sam izvodi u više koraka po dubini, a putanja alata prikazuje imenovano savjetodavno upozorenje.

Kada je **Entry positions (pre-drilled)** uključeno, plan spirale (Spiral) može početi u dokazano izbušenoj rupi ranije operacije bušenja (Drill) u postavci; pogledajte [Ulaz kroz prethodno izbušenu rupu](#pre-drilled-entry).

**Method** bira spiralu (Spiral) ili trohoidni način (Trochoidal). Trohoidni način prati središnje trake džepa, uključujući paralelne ogranke oko ostrva, a zatim čisti uglove. Uz **Method = Trochoidal** pojavljuju se ove dodatne kontrole:

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Maksimalni zahvat | 90 stepeni; korak naprijed se smanjuje kako bi se ovo ograničenje održalo |
| Prolazi | Širina petlje | Sav raspoloživi prostor; po želji ograničite pojas koji prebrišu središta petlji |
| Prolazi | Povratak | Auto: mikropodizanje od 0.3 mm ako to sigurnosna visina dopušta, inače Retract |
| Prolazi | Visina mikropodizanja | 0.3 mm kada je odabrano Microlift |
| Posmaci | Posmak pri povratku | Radni posmak; po želji navedite drugi posmak |

Maksimalni zahvat mora biti veći od 0 i najviše 180 stepeni. Navedena širina petlje mora biti pozitivna; raspoloživi kanal ograničava njenu stvarnu širinu. Mikropodizanje iznad sigurnosne visine se odbija. Odaberite Retract kada povratak mora ići više. Ove kontrole ne primjenjuju se na spiralu (Spiral).

**Pass starts at** (kartica Passes) određuje gdje počinje svaki nivo. To je ista opcija kao kod operacije 2D Offset:

- **Auto** je plan po kojem je 2D Adaptive uvijek izvodio rez.
- **Outside** počinje na vanjskom rubu područja i napreduje prema unutra. Gdje područje prelazi preko ruba pripremka i ima mjesta za ulaz u slobodnom prostoru izvan materijala, adaptivni plan izvodi rez pojasa od slobodnog prostora prema unutra i završava na stijenci dijela. Gdje to nije slučaj (na primjer, kod granice Outside containment koja staje tamo gdje alat dodiruje pripremak, ili kod zatvorenog džepa), odmaknuti prstenovi (Offset rings) izvode rez područja od njegovog vanjskog ruba prema unutra, a napomene operacije to navode.
- **Inside** počinje u sredini džepa bez ostrva i širi se prema njegovoj stijenci (adaptivni plan). Područje s ostrvima ili s dijelom u njemu obrađuje se tako da odmaknuti prstenovi (Offset rings) izvode rez od stijenke ostrva ili dijela prema van, a napomene to navode.

Trohoidna metoda nema redoslijed prstenova: ona odbija Inside i Outside.

**Do not touch** (kartica Geometry, **Boundaries**): kao kod operacije 2D Offset, s obje metode. 2D Adaptive planira jedno područje za sve nivoe, pa njegova zabranjena zona pokriva svaki nivo od dna do sigurnosne visine. Pored zaštićene stavke koja je niža od vrha reza ostavlja više materijala nego 2D Offset, koji zabranjenu zonu primjenjuje nivo po nivo.

**Uobičajena odbijanja:** kao kod džepa (Pocket). Uz **Method = Trochoidal** (trohoidni način), **Pass starts at** koji nije Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Pogled odozgo na koncentrične odmaknute prolaze unutar džepa.](../../../operation-paths.svg#Offset2D)

**Namjena:** gruba obrada džepa u koncentričnim prstenovima od granice prema unutra s fiksnim razmakom između prolaza. Odaberite ga umjesto operacije Adaptive kada se želi ravnomjeran raspored odmaka, a ne konstantno opterećenje.

**Odabir:** kao kod džepa (Pocket). **Postavke:** razmak između prolaza 3, dubina rezanja po prolazu 5, dodatak za obradu 0, ulaz u materijal zavojnicom polumjera 1.

Na DXF profilu, 2D Offset prihvata iste odabire kao 2D Pocket (džep).

**Poznati problem u 0.26.0:** **Inside** i **Outside** na operaciji 2D Offset mogu proizvesti linearne rezove pod nagibom i podizanja umjesto predviđenih prstenova po nivoima. Pregledajte ove putanje prije postprocesiranja; koristite **Auto** ako ovo utiče na posao. Ova napomena o izdanju važi dok se ne isporuči verzija s ispravkama.

**Pass starts at** (kartica Passes) određuje gdje počinje svaki nivo:

- **Auto** izvodi rez prstenova zatvorenog džepa od sredine područja prema van. To je redoslijed po kojem je 2D Offset uvijek rezao. Oko dijela, **Auto** bira Inside ili Outside (pogledajte ispod).
- **Outside** počinje na vanjskom rubu područja i napreduje prema unutra. Svaki prsten je za jedan razmak između prolaza uvučen u odnosu na prethodni prsten. Stijenka dijela dolazi posljednja. Uz granicu Outside containment, vanjski rub je rub pripremka: svaki nivo počinje izvan pripremka i završava na stijenci dijela. Koristite to da spriječite kanale pune širine u pripremku.
- **Inside** počinje na stijenci dijela ili ostrva i napreduje prema van. Svaki prsten prati stijenke, a vanjski rub dolazi posljednji.
- Tamo gdje se spajaju odmaknuti prstenovi dvaju režnjeva, prstenovi na mjestu spajanja više ne izvode rez u prolazu punom širinom.
- Neki rezovi ipak zahvataju punu širinu alata. Putanja alata tada prikazuje upozorenje **Pass start** koje navodi o kojem je slučaju riječ:
  - **Outside** na zatvorenom džepu: prvi prsten ide duž stijenke džepa.
  - **Inside** uz granicu Outside containment: prvi prsten ide duž stijenke dijela.
  - **Inside** oko ostrva: prvi prsten ide duž stijenke ostrva.
  - Mjesto uže od alata uvećanog za jedan razmak između prolaza, ili materijal pripremka do kojeg početni rub ne dopire.
- Materijal unutar rupe (provrt šupljeg ispusta, pripremak unutar prstenastog dijela) počinje od vlastitog ruba. Uz **Inside** nema rupu od koje bi počeo, pa se njegov rez izvodi od sredine prema van, kao što to radi **Auto**, a napomena to navodi.
- Ako bi prstenovi s početne strane ostavili neobrađen materijal, rez tog područja umjesto toga izvodi se redoslijedom **Auto**, a upozorenje **Pass start** navodi koliku bi površinu prstenovi ostavili.

Gdje područje obilazi dio (granica Outside containment), Auto, Inside i Outside izvode rez istih prstenova. Prstenovi su odmaci dijela, odrezani na područje koje središte alata može dosegnuti. Gdje se spajaju prstenovi s dviju strana dijela, prstenovi za popunjavanje s manjim korakom izvode rez pojasa između njih. Izbor mijenja samo početnu stranu i redoslijed prstenova:

- **Inside** prvo izvodi rez uz stijenku dijela i napreduje prema van.
- **Outside** izvodi rez istih prstenova suprotnim redoslijedom. Vanjski rub je prvi, a stijenka dijela posljednja. Nijedan prsten ne staje na stijenci dijela.
- **Auto** bira Outside kada je pripremak poznat i kada je vanjski rub područja sa svih strana u slobodnom prostoru izvan materijala. U svakom drugom slučaju bira Inside.

Svaki rez punom širinom alata naveden je na putanji. Pročitajte ove napomene prije nego što pokrenete postprocesor.

**Start** i **Exit** (grupa Entry and exit) određuju gdje svaki nivo ulazi i izlazi. Kliknite **Type X Y** i upišite X i Y modela ili kliknite **Pick start** ili **Pick exit**, a zatim kliknite u prikaz modela.

- Prvi prsten svakog nivoa počinje u svojoj tački najbližoj početnoj tački. Tu se spušta aksijalni ulaz, zavojnica ili rampa. Ulaz Arc spušta se u slobodnom prostoru izvan pripremka, a njegov luk tu se spaja s prstenom. **Pass starts at** bira koji je prsten prvi.
- Posljednji prsten svakog nivoa nastavlja do svoje tačke najbliže izlaznoj tački i tu se alat podiže.
- Tačka može biti udaljena od svog prstena najviše 1.5 prečnika alata. Udaljenija tačka, ili ulaz u materijal koji tu ne može stati, odbija se porukom koja to imenuje. Tačka se ne pomjera.
- Nagnuta (3+2) operacija 2D Offset ne prihvata ove tačke.

**Approach distance** (kartica **Lead in / Lead out**, grupa **Approach**) primjenjuje se kada je **Pass starts at** postavljeno na **Inside** ili **Outside**. To je udaljenost izvan ruba pripremka na kojoj se alat spušta na dubinu reza, u slobodnom prostoru, prije nego što priđe prvom rezu. Zadana vrijednost je 2 mm, a nula je dozvoljena. Taj red je sakriven za Auto. 2D Pocket (džep) i 2D Adaptive imaju isti red. Izmjena je jedan korak poništavanja, a datoteka projekta čuva vrijednost. Agenti je postavljaju kao `links.approach.approach_distance` pomoću `edit_operation` ili `add_operation`. Negativna vrijednost odbija se porukom koja je imenuje: "the approach distance outside the stock must be zero or a positive length in mm".

**Povezni pomaci prstenova u ravni i imenovana podizanja:** kod prolaza Waterline i Offset rings oko dijela (na 2D Offset, 2D Pocket i rezervnim prstenovima operacije 2D Adaptive), kada je **Pass starts at** postavljeno na **Inside**, **Outside** ili **Auto**, prstenovi ostaju na dubini i povezuju se u ravni reza. Kod **Inside** i **Outside**, gdje je ivica pripremka blizu zakrivljene stijenke dijela, CamCraft stijenku dijela čita kao jednu stijenku (koristeći graničnu toleranciju od 10 um koja pokriva razlike u aproksimaciji lukova pravim segmentima s obje strane) umjesto da izdvaja sićušne dijelove stijenke; time se izbjegava podizanje preko dijela do sićušnih dijelova i aksijalno spuštanje u materijal na tom mjestu. CamCraft dokazuje ili pravu tetivu u posmaku kroz slobodan prostor ili već odrezan materijal, ili kretanje duž ivice područja unutar **Max stay-down distance** koje ne reže punom širinom alata. Alat se podiže samo kada se ne može dokazati nijedan povezni pomak u ravni, u skladu s postavkom **Lead in / Lead out > Linking > Between passes**: podiže se na sigurnosnu visinu kada je **Between passes** postavljeno na **Clearance plane**, ili na ravan odmicanja kada je **Between passes** postavljeno na **Retract plane** ili **Keep down**. Podizanja se grupišu po razlogu i ravni. Svaka grupa dodaje jednu napomenu koja navodi ravan (`the tool lifted to the clearance height` ili `the tool lifted to the retract plane`), broj podizanja, položaj prvog podizanja i razlog (napuštanje slobodnog područja, udar u steznu napravu označenu s Do not touch, prelazak preko planiranog reza, rezanje neobrađenog materijala punom širinom alata, prekoračenje najveće udaljenosti bez podizanja alata ili nema potvrđenog područja). Zatvoreni džepovi, redovi Zigzag i spirale Adaptive zadržavaju svoje ranije povezne pomake.

**Ulaz Arc iz slobodnog prostora:** kod prstenastih prolaza oko dijela, kada je **Pass starts at** postavljeno na **Inside** ili **Outside** (ili **Auto** nakon što se razriješi), izbor **Entry > Type = Arc** daje ulaz **Arc** koji se aksijalno spušta u slobodnom prostoru izvan okvira pripremka, na udaljenosti od radijusa alata plus **Approach distance**, posmakom se spušta na dubinu reza i u ravni reza tangentnim lukom G17 prelazi na prvi prsten. **Arc radius** je zadano jednak prečniku alata (`Auto`), a **Arc sweep** je zadano 90 stepeni (`Auto`, do 90 stepeni); ako nominalni radijus ne stane, CamCraft pokušava do četiri uzastopna prepolovljavanja i dodaje napomenu kada koristi manji radijus. Nominalni radijus i ova četiri manja radijusa daju najviše pet pokušaja. Kada kod **Outside** s **Arc** nijedan ulaz iz slobodnog prostora ne stane, generisanje se odbija uz izričitu poruku (`entry refused: no air room for an Outside entry...`) umjesto prelaska na zavojnicu ili rampu; pri ponovnom ulazu nakon podizanja na materijal, prvo pokušava prilaz iz slobodnog prostora, zatim aksijalno spuštanje na dno već odrezano na toj dubini, a ako nijedno ne stane, odbija uz izričitu poruku. Slobodan prostor određuje cijela silueta pripremka gledana duž alata, pa se računa i tanka prirubnica pripremka zadanog modelom: 2D Offset, kao i 2D Adaptive koji pređe na svoje prstenove, nikada se ne spuštaju kroz nju. Gdje nijedan prilaz iz slobodnog prostora ne može doći do dijela pored prirubnice, nivo se odbija uz izričitu poruku ("no air room for an Outside entry"). Jednostrana prirubnica šira od tijela odbija se za **Outside**, a i 2D Offset na **Auto** blizu takve prirubnice odbija, bez prelaska na Inside. Kod **Inside** s **Arc**, kada nijedan ulaz iz slobodnog prostora ne stane, CamCraft koristi imenovanu zamjenu Helix ili Ramp (savjetodavno upozorenje `entry_stand_in`) ili odbija uz izričitu poruku ako nijedna ne stane.

**Upozorenje o zamjenskom aksijalnom spuštanju:** na 2D Pocket i drugim ravanskim operacijama s nizom nivoa, gdje odabrani ulaz (zavojnica, rampa ili luk) ne stane na nekom nivou, umjesto njega se izvodi aksijalno spuštanje posmakom za aksijalno spuštanje. Operacija tada nosi jedno savjetodavno upozorenje (`stand_in_dive` preko MCP) koje broji nivoe i imenuje prvi pomak; napomene o putanji alata navode gdje se izvodi svako aksijalno spuštanje. Ranije su to navodile samo napomene. Izlaz iz postprocesora se ne zadržava, jer je rez i dalje provjeren. Koristite manji radijus zavojnice, ugao rampe ili radijus luka, ili šire područje, tako da odabrani ulaz stane, a ako zadržite zamjenu, alat koji može rezati aksijalnim spuštanjem.

**Automatsko prebacivanje na Arc na 2D Offset:** promjena **Pass starts at** s **Auto** na **Inside** ili **Outside**, dok je **Entry > Type** još uvijek zadano **Helix**, automatski prebacuje **Entry** na **Arc** kada odaberete **Apply** ili **Generate** (jedan korak Undo vraća i **Auto** i **Helix**). Isto prebacivanje važi za MCP `add_operation` i `edit_operation` kada se `"entry"` izostavi. CamCraft zadržava vaš odabrani ulaz kada je `"entry"` izričito postavljen u istom MCP pozivu, kada se primijeni recept rezanja, kada je već bio odabran **Plunge** ili **Ramp**, kada se vratite na **Auto** ili kada ponovo odaberete **Helix** nakon prelaska na **Inside** ili **Outside**.

**Izričit ulaz Helix, Ramp ili Plunge:** sve četiri vrste ulaza (**Plunge**, **Ramp**, **Helix** i **Arc**) ostaju dostupne za odabir na **Lead in / Lead out > Entry > Type**. Kada je **Pass starts at** postavljeno na **Inside** ili **Outside**, a vi zadržite **Helix**, **Ramp** ili **Plunge**, CamCraft izvodi odabrani ulaz onako kako je odabran (nema automatskog rezervnog prelaska na rampu kod slijepog kraja), prikazuje preporuku za Arc neposredno ispod **Type** na stranici **Lead in / Lead out** operacije **2D Offset** i pri generisanju izdaje jedno savjetodavno upozorenje koje ne blokira (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Izlaz iz postprocesora se ne zadržava zbog ovog savjetodavnog upozorenja kada je rez provjeren.

**Do not touch** (kartica Geometry, **Boundaries**): odaberite lica ili lance ivica koje treba zaštititi od svakog reza, aksijalnog spuštanja, rampe, zavojnice, povezivanja bez podizanja alata i poveznog pomaka u brzom hodu, za cijeli sklop alata (zubi, drška i držač). **Clearance** postavlja dodatni 3D razmak uz **Stock to leave**. Zaštićena lica i ivice ostaju istaknuti u prozoru prikaza dok je operacija odabrana.

**Nekompatibilna promjena datoteke:** operacije sa zaštitom zahtijevaju verziju 73 formata projekta. Starija verzija programa koja podržava samo verziju 72 ili ranije odbija noviju datoteku. Ne može je otvoriti i zanemariti zaštitu. Stariji projekti se učitavaju bez odabranih zaštićenih elemenata. Sačuvajte stariju kopiju ako se morate vratiti na stariju verziju programa.

**Uobičajena odbijanja:** kao kod operacije Pocket; odabir stavke koja je već u odabiru za obradu operacije ili u Include boundary; ili kada oko zaštićene stavke ne ostaje siguran prostor za rezanje.

## Kanal

<!-- catalog:examples:start -->
**Primjeri**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Pogled odozgo na ravne prolaze između krajnjih tačaka kanala.](../../../operation-paths.svg#Slot)

**Namjena:** ravni kanal zadane širine između dvije tačke. Kanal se unosi ručno ili preuzima iz odgovarajuće odabrane geometrije kanala; **Detect pockets / slots** može ga kreirati duž središnje linije prepoznatog kanala.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometry | Širina kanala | 4 |
| Geometry | Produženje preko A / Produženje preko B | 0 / 0 |
| Geometry | Radijus dna | 0 (ravno dno) |
| Prolazi | Razmak između prolaza / dodatak za obradu | 3 / 0 |
| Prolazi | Pass starts at | Auto (fiksno) |
| Visine | Dubina rezanja | 5 |
| Prilaz alata / odmicanje alata | Ulaz | Plunge, radijus spirale 1 |

Operacija za kanal reže jedan neprekinuti prolaz na svakoj dubini. Prati središnju liniju kada je širina rezanja jednaka prečniku alata. Širi rez spaja redove i završava obilaskom duž stijenki.

**Zakrivljena središnja linija iz DXF profila.** Odaberite jedan otvoreni lanac linija i tangentnih lukova. Krajevi kanala preuzimaju se s krajeva lanca, a unesena širina ostaje. Operacije Slot i Trochoidal slot (trohoidni kanal) prate lanac, a područje obrade je kanal koji širina opisuje duž njega. Sljedeće se odbija uz poruku koja navodi problem: nezaobljen prelom u lancu, pod bilo kojim uglom ("the picked centerline has a sharp corner"), luk čiji je radijus manji od polovine širine kanala ("the picked centerline bends at a radius of ...") i kanal uži od alata. Na zakrivljenoj središnjoj liniji još nisu dostupni produženja krajeva, zaobljeno dno, odabir početne ili izlazne tačke, ulaz u prethodno izbušenu rupu i lučni zaokreti na krajevima redova. Na krivini, Trochoidal slot može odbiti petlje koje ispunjavaju cijeli kanal ("the centre line turns too tightly for loops this wide"): zadajte širinu petlje nešto manju od kanala.

Na **Passes** uključite **Arc turns at row ends** da zaoblite uglove na spojevima redova kanala. **Arc radius = tool radius** je automatska postavka. Isključite je da biste unijeli **Arc radius**. Kanal s jednim redom nema zaokret koji bi se zaoblio. Kod širih kanala pročitajte napomene o putanji u vezi s materijalom koji ostaje zbog zaobljavanja.

Kod operacija Face, 2D Contour i Slot lučni zaokreti su zadano isključeni. Izričito zadani radijus mora biti najmanje 0.01 mm i najviše jednak radijusu alata.

Polja A i B nalaze se u vlastitom odjeljku **Manual** na kartici Geometry; širina kanala i redovi za produženje ostaju izvan njega. Dok je kartica Geometry otvorena na operaciji, a ništa nije odabrano i Properties su vidljiva, prozor prikaza označava A i B križićima i crta liniju između njih. Oznake prate svaku izmjenu prije nego što odaberete Apply. Služe samo za prikaz; potvrđena izmjena je promjena parametra koja se može poništiti.

**Provjera širine i dodatka za obradu pri izmjeni:** promjena **Slot width**, **Stock to leave** ili **Floor radius** provjerava da li alat stane kada potvrdite izmjenu (u aplikaciji pritiskom na **Apply** i preko MCP `edit_operation`), a dokument ostaje nepromijenjen ako alat ne može stati. Raspoloživi prostor je `width - 2 * stock_to_leave`; rez po središnjoj liniji punom širinom, kada je prečnik alata jednak tom prostoru, dozvoljen je, a svaki širi alat odbija se uz poruku koja ga imenuje (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, ili `no tool fits - make the stock to leave smaller` kada je `width - 2 * stock_to_leave <= 0`). Izmjena nepovezanih polja, kao što su posmaci ili visine, na postojećem uskom kanalu i dalje uspijeva, tako da se starije operacije i dalje mogu uređivati.

**Uobičajena odbijanja:** "slot is narrower than the tool" (kanal je uži od alata); "slot width must be positive" (širina kanala mora biti pozitivna); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (alat je preširok za kanal: odaberite uži alat).

**Floor radius** pravi kanal s okruglim dnom (radijusni žlijeb), koji se reže kuglastim prstastim glodalom. Nula znači ravno dno. Bottom Z je najniža tačka okruglog dna: vrh kugle doseže je na središnjoj liniji, a središte kugle je jedan radijus kugle iznad nje. Radijus dna jednak radijusu kugle daje jedan prolaz duž središnje linije na svakoj dubini. Veći radijus dna daje redove razmaknute najviše za **Stepover**. Jedan red je uvijek na središnjoj liniji, a redovi s dvije strane su mu zrcalno simetrični. Svaki red reže se do dubine na kojoj kugla dodiruje dno, a alat se između redova podiže na sigurnosnu visinu. Manji razmak između prolaza ostavlja niže neravnine na dnu. **Stock to leave** ostaje na stijenkama i na okruglom dnu, mjereno okomito na dno.

Na dva kraja svaki red ide punom dubinom do zaobljene krajnje stijenke. Okrugli poprečni presjek zato se nastavlja do krajnje stijenke: kraj dna nije rotacioni (sferni) oblik. Koristite 3D operaciju ako je na dijelu potreban sferni kraj.

Odbija se uz poruku koja imenuje problem: kuglasto prstasto glodalo na ravnom dnu (uglovi dna ostaju neizrezani), ravno prstasto glodalo ili torusno glodalo na okruglom dnu, radijus dna manji od radijusa kugle, radijus dna manji od polovine širine kanala i kanal preplitak za svoje okruglo dno.

Kada je uključeno **Entry positions (pre-drilled)**, operacija kanala (Slot) spušta se aksijalno niz rupu za koju bušenje, koje je ispred nje u istoj postavci, dokazuje da je otvorena; u suprotnom ostaje način ulaza koji ste zatražili, a napomena navodi zašto. Pogledajte [Prethodno izbušen ulaz](#pre-drilled-entry).

**Extend past A** i **Extend past B** produžavaju prolaz preko svakog kraja, duž dužine kanala. Vrijednosti moraju biti konačne i nenegativne. Produženja i dalje prolaze kroz provjere dijela. Produženje u materijal koji se zadržava sprečava postprocesiranje.

## Trohoidni kanal

<!-- catalog:examples:start -->
**Primjeri**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Pogled odozgo na petlje koje se preklapaju i napreduju duž kanala.](../../../operation-paths.svg#TrochoidalSlot)

**Namjena:** kanal širi od alata, koji se čisti malim petljastim prolazima što održavaju mali zahvat alata. Odaberite ga umjesto operacije kanala (Slot) u tvrdom materijalu ili kada bi rez kanala punom širinom preopteretio alat.

**Geometrija:** unosi se ukucavanjem, kao kod operacije kanala (Slot).

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Širina kanala | 16 |
| Geometry | Širina petlje | Sav raspoloživi prostor (širina umanjena za alat) |
| Visine | Dubina rezanja | 5 |
| Prolazi | Korak naprijed | 1 |
| Prolazi | Maksimalni zahvat | 90 deg |
| Prolazi | Povratak | Microlift, visina 0.3 (ili Retract) |
| Prolazi | Radijus zaglađivanja | 1 |
| Prolazi | Pass starts at | Auto (fiksno) |
| Posmaci | Posmak pri povratku | 2 x posmak rezanja |

Na svakoj dubini alat otvara ulazni provrt i reže petlje koje se preklapaju duž kanala. Povratak Microlift vraća se po luku koji je upravo izrezan, na nešto višem Z. Rez napreduje tim redoslijedom tako da svaka petlja počinje od materijala koji je očistio prethodni rez.

**Najduži korak naprijed.** Između dvije petlje na stijenci ostaje mala neravnina, a razmak od ulaznog provrta do prve petlje još je veći: u širokom kanalu veći je od jednog radijusa alata. Operacija odbija korak naprijed čije su neravnine više od 6.7 % promjera alata (0.67 mm za alat od 10 mm) i navodi najduži korak koji odgovara. Korak od jednog radijusa alata odgovara uskom kanalu; široki kanal traži kraći korak, a u vrlo širokom kanalu nijedan korak naprijed ne odgovara - poruka o odbijanju navodi veći alat, ili operaciju Pocket (džep) ili Adaptive. Zadano ograničenje zahvata od 90 stepeni skraćuje duži korak. Napomena navodi visinu neravnine kada se isplati završna obrada konture.

**Česta odbijanja:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanal je preuzak da bi alat u njemu pravio petlje - izrežite ga običnom operacijom kanala (Slot)); "a loop width of ... leaves the channel" (širina petlje izlazi iz kanala); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (korak naprijed ostavlja trake koje alat ne može dosegnuti; pravilo o visini neravnina vrijedi samo do najvećeg navedenog koraka za taj alat i kanal; u vrlo širokom kanalu ne vrijedi nijedan korak naprijed - režite ga većim alatom ili operacijom džepa (Pocket) ili Adaptive); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (Microlift bi povratak vodio posmakom iznad sigurnosne ravni; za viši skok koristite povratak Retract).

<a id="slot-undercut"></a>

## Podrezivanje kanala

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Presjek koji prikazuje glodalo kako se spušta izvan stijenke, posmakom ide bočno ispod nadvišenog dijela i vraća se van.](../../../operation-paths.svg#SlotUndercut)

**Namjena:** dio kanala koji je dolje širi nego na otvoru: T-kanal, utor za klin, lastin rep, okrugli podrezani žlijeb. Glava glodala šira je od njegovog vrata, pa se ne može spustiti u kanal odozgo. Spušta se izvan stijenke, posmakom bočno ulazi u kanal na dubini, tu reže sve prolaze, istim putem posmakom izlazi i tek onda se podiže.

**Alat:** glodalo za T-kanale, glodalo za utore za klin, glodalo za lastin rep ili lollipop glodalo. U biblioteci alata promjer je promjer glave, dužina reznog dijela je visina glave, a promjer i dužina drške su promjer i dužina vrata. Vršni ugao glodala za lastin rep je ugao između njegove donje plohe i njegove bočne strane (60 za lastin rep od 60 stepeni). Dužina reznog dijela lollipop glodala seže do mjesta gdje vrat izlazi iz kugle.

**Geometrija:** unosi se ukucavanjem. A i B su krajevi središnje linije kanala. Bulge 0 daje ravan kanal; svaka druga vrijednost pretvara središnju liniju u luk od A do B (tangens četvrtine njegovog ugla, pozitivan suprotno od kazaljke na satu).

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Ispupčenje (Bulge) | 0 (ravno) |
| Geometry | Širina podreza | 20 |
| Geometry | Zalet do ulaza | 15 |
| Geometry | Širina kanala za vrat | 0 (ništa iznad vrata) |
| Visine | Bottom Z | dno podreza (vrh glodala) |
| Prolazi | Razmak između prolaza | 3 |

Širina podreza mjeri se na najširoj tački glodala: na obodu glodala za T-kanale ili za utore za klin, na vanjskom rubu vrha glodala za lastin rep (gdje se sastaju donja ploha i bočna strana), na ekvatoru lollipop glodala. Prvi prolaz ide po središnjoj liniji. Svaki sljedeći par prolaza proširuje podrez za razmak između prolaza.

**Najveći razmak između prolaza.** Slot Undercut odbija razmak između prolaza koji ostavlja traku između dva prolaza. Glodalo za T-kanale ili utore za klin očisti ravni dio na svom dnu: prečnik glave umanjen za dva radijusa zaobljenja vrha, pa glodalo od 10 mm s radijusom zaobljenja vrha od 1 mm uzima najviše 8 mm. Glodalo za lastin rep očisti uži kraj svoje glave: glodalo za lastin rep od 20 mm, 60 stepeni, s glavom visine 5 mm uzima najviše 14.226 mm. Lollipop glodalo uzima najviše prečnik svoje kugle; kugla ostavlja grebene na dnu, a napomena ih navodi kada su visoki. Kanal preuzak za traku prihvata bilo koji razmak između prolaza.

Zalet do ulaza je udaljenost od A, unazad duž linije kanala, do tačke u kojoj se glodalo spušta i podiže. Postavite tu tačku izvan pripremka ili u džep koji je izrezala ranija operacija.

Najprije izrežite kanal za vrat operacijom kanala (Slot) i unesite njegovu širinu kao širinu kanala za vrat. Lastin rep ili utor za klin koji je otvoren odozgo ne treba kanal za vrat.

**Provjere koje zaustavljaju postprocesor:** pomak po Z dok se materijal nalazi u glavi glodala ili iznad nje ("moves the undercut cutter in Z with material in or over its head"); vrat ili držač alata u materijalu iznad glave ("shank/ holder ... collides with the uncut stock"), a to se dešava kada kanal za vrat nedostaje ili je preuzak; glava ili vrat unutar dijela.

**Česta odbijanja:** "entry slot ... mm is too narrow for the ... mm cutter neck" (ulazni kanal je preuzak za vrat alata); "undercut width ... mm is narrower than the ... mm cutter head" (širina podreza manja je od glave alata); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (razmak između prolaza ostavlja trake koje alat ne može dosegnuti); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Slot Undercut izvodi rez glodalom za T-kanale, za utore za klin, za lastin rep ili lollipop glodalom).

**Simulacija:** prikaz pripremka uklanja stvarni oblik glave i vrata, pa se podrez vidi ispod svog nadvišenog dijela. Provjera programa koja se izvodi prije postprocesora čita pripremak odozgo i ostavlja pripremak kod podreza kakav je bio; umjesto toga podrez ocjenjuju gore navedene provjere.

## Praćenje (Trace)

<!-- catalog:examples:start -->
**Primjeri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Pogled odozgo na putanju po središnjoj liniji koja prati odabrani lanac.](../../../operation-paths.svg#Trace)

**Namjena:** vođenje središta alata tačno po odabranim rubovima na zadanoj dubini: žljebovi, zarezane linije, rezanje duž lanca. Ne primjenjuje se nikakav odmak alata, pa se može koristiti bilo koji alat za glodanje ili alat s konusom.

**Odabir:** lanci rubova, otvoreni ili zatvoreni. **Postavke:** Top Z, Bottom Z i Stepdown (dubina rezanja po prolazu) 5 na kartici Heights, posmaci na kartici Feeds. Nema karticu Passes. **Često odbijanje:** "empty trace region" (prazno područje praćenja) kada nije odabrano ništa upotrebljivo.

Da biste označili pripremak bez 3D dijela, postavite skicu na pripremak i odaberite profil, pojedinačne lance ili sloj. Operacije Trace i Engrave (graviranje) prate otvorene i zatvorene lance i zadržavaju kružne lukove. Alat se podiže između odvojenih poteza. Verifikacija provjerava oznaku u odnosu na pripremak i može spriječiti postprocesiranje ako rez nije siguran.

**Do not touch** u **Geometry > Boundary > Boundaries** štiti površine modela ili lance rubova. Odaberite **Pick protected**, završite odabir i pritisnite **Apply**. Operacija Trace dijeli rezne prolaze oko zaštićenih elemenata i provjerava ulaze, podizanja i povezne pomake brzim hodom u odnosu na cijeli sklop alata. **Clearance** dodaje odstojanje; potpuno blokiran rez odbija se uz poruku koja ga imenuje. Poruka o odbijanju navodi svaki zaštićeni element koji alat dodiruje, a ne samo prvi, tako da ih možete sve ispraviti odjednom. Nemojte isti element staviti i u odabir za obradu i u odabir zaštićenih elemenata.

Operacija Trace prima **Start point** i **Exit point**, unesene u X i Y koordinatama modela (isti redovi kao kod 2D Contour) ili postavljene putem MCP `edit_operation`. Petlja najbliža početnoj tački prati se prva, od mjesta gdje je tačka dotiče; petlja najbliža izlaznoj tački prati se posljednja i završava tamo gdje je izlazna tačka dotiče. Odabir samo pomjera početne tačke zatvorenih petlji i redoslijed petlji, tako da je rez isti kao bez odabira. Odabir se odbija porukom koja ga imenuje kada je izvan dosega (više od 1.5 promjera alata od petlje), kada je jednako udaljen od dva mjesta, kada jedna zatvorena petlja ne može sadržavati i početak i izlaz, te kod nagnute operacije Trace ili one čija je geometrija odabrana iz skice.

## Graviranje

<!-- catalog:examples:start -->
**Primjeri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Pogled odozgo na putanju graviranja koja prati središnju liniju oznake.](../../../operation-paths.svg#Engrave)

**Namjena:** isto vođenje po središnjoj liniji kao kod operacije Trace, nazvano za graviranje teksta i oznaka V-glodalom. Odaberite Engrave kada je posao označavanje, a Trace kada se radi o funkcionalnom žlijebu; putanja je ista.

**Odabir i postavke:** kao kod operacije Trace.

**Do not touch** na **Geometry > Boundary > Boundaries** vrijedi i za graviranje (Engrave). Odaberite zaštićena lica modela ili lance ivica i postavite **Clearance** kao kod operacije Trace. Putanja ostavlja praznine oko njih i drži zube, dršku i držač alata dalje od njih, uključujući pri ulazima, podizanjima i veznim pomacima u brzom hodu. Rez za koji nema sigurnog prostora se odbija. Odaberite **Apply** da potvrdite odabir.

Graviranje (Engrave) prima **Start point** i **Exit point** kao Trace, s istim dosegom od 1.5 promjera alata i istim odbijanjima: rez na petlji najbližoj početnoj tački izvodi se prvi, od mjesta gdje je tačka dotiče, a na petlji najbližoj izlaznoj tački posljednji. Odabir se odbija porukom koja ga imenuje, a ne zanemaruje se, kada se koristi zajedno sa stavkama **Do not touch**, kod graviranja poteza iz skice ili kod nagnutog (3+2) graviranja. Bez odabira putanja ostaje nepromijenjena.

<a id="typed-text"></a>

### Upisani tekst

Da biste gravirali broj dijela ili natpis, upišite ga na stranici Engrave. Na listi **Source** odaberite **New text…**. Ispod reda Source otvara se obrazac: tekst, visina velikih slova, razmak između slova, X i Y na pripremku i ugao. **Pick on stock** popunjava X i Y iz tačke na gornjoj strani pripremka. **Engrave this text** postavlja tekst kao profil na gornju stranu pripremka i čini ga izvorom (Source) ove operacije, u jednom koraku za poništavanje.

Obrazac odbija iste unose kao stranica Stock i imenuje svaki od njih: prazan tekst, znak bez glifa (također i mala slova), visinu ili razmak izvan granica, ili nepostojanje pripremka. Odbijeni tekst ostaje u obrascu da ga ispravite.

Kada je upisani tekst izvor (Source), **Update text** mijenja taj profil u jednom koraku za poništavanje. Novo mjesto znači pomjeranje profila; novi tekst, visina ili razmak ponovo izrađuju profil pod istim nazivom. Profil je običan profil na pripremku: naveden je pod **Stock → Profiles** i može ga koristiti i druga operacija. Ažuriranje ga mijenja za svaku operaciju koja ga koristi, i te operacije treba ponovo generisati. **Close text** zatvara obrazac; **Edit text** ga ponovo otvara. Obrazac zna vrijednosti teksta napravljenog u ovoj sesiji; nakon ponovnog otvaranja projekta odaberite **New text…** da napravite novi.

## V-Carve

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Pogled odozgo na vrh V-glodala koji prati središnju liniju odabrane vanjske konture.](../../../operation-paths.svg#VCarve)

**Namjena:** rezbarenje slova, logotipa i drugih zatvorenih oblika konusom V-glodala. Vrh prati središnju liniju svake odabrane vanjske konture i ide onoliko duboko koliko je oblik širok na tom mjestu, tako da konus istovremeno dodiruje obje stijenke. Odaberite ovu operaciju umjesto graviranja (Engrave) kada oblik ima širinu, a ne samo potez.

Središnja linija je **srednja osa**: središta kružnica koje staju unutar konture i dodiruju njene stijenke. Njihov lokalni polumjer i ukupni ugao vrha V-glodala određuju dubinu vrha ispod Top Z. Na primjer, V-glodalu od 90 stepeni u ravnom potezu širine 2 mm potrebna je dubina od oko 1 mm (putanja zadržava mali razmak od stijenke); kod užeg poteza putanja se diže prema površini. **Bottom Z** na **Heights** ograničava tu dubinu. Ako je Bottom Z samo 0.5 mm ispod Top Z, u ovom potezu ostaje neočišćeno dno, osim ako je uključeno **Flat clearing** na **Passes**. Odaberite zatvorene konture i V-glodalo; dolje navedena odbijanja zbog alata i nedostajuće visine navode šta se mora ispraviti.

**Alat:** glodalo za obaranje ivica (V-glodalo). Ugao njegovog vrha određuje konus, a njegov spiralni utor mora pokriti najdublji rez.

**Odabir:** zatvorene konture. V-glodalo izvodi rez unutar njih.

Kada je izvor cijeli model, V-glodalo izvodi rez unutar konture koju model ima na Top Z. Za to koristite model koji sadrži samo slova, pri čemu je svaka rupa u slovu (kao u O) otvorena do dna modela. Dio u koji su slova ugravirana, ili koji ima nižu ravnu površinu pored konture, odbija se: rezbarenje bi zarezalo njegovu završenu gornju površinu. Umjesto toga odaberite ivice gravure.

Kada je izvor pripremak, V-glodalo izvodi rez unutar konture pripremka. Pripremak koji sadrži takav dio također se odbija, kada rezbarenje ide dovoljno duboko da dosegne dio. Isto vrijedi za dio s kosom ili zaobljenom površinom iznad Bottom. Poruka imenuje dio. Da biste rezbarili samo pripremak iznad dijela, postavite Bottom iznad dijela.

Odabir na pripremku, na primjer njegove gornje površine, slijedi isto pravilo kada odabrano područje pokriva gornju površinu takvog dijela, također i odabranog dijela pored pripremka. Ivice gravure i podloga oko izdignutih slova se rezbare. Postavite Bottom na dno gravure ili na podlogu: dublji Bottom se odbija. V-glodalo mora moći pratiti i stijenke gravure. Kada je stijenka položenija od boka V-glodala, ili kada u odabranom udubljenju stoji strma površina, V-Carve se odbija i poruka daje dubinu reza. V-glodalo sa širim uglom može pratiti položeniju stijenku. Tamo gdje se dvije stijenke sastaju u uglu dijela koji je usmjeren u gravuru, one moraju biti strmije od boka. Postavite Top na visinu dijela pored odabrane konture: kada je dio tamo viši od Top, bok V-glodala ga zarezuje, i V-Carve se odbija.

Mreža modela, ili dijela u pripremku, mora pokazivati koja je njena strana vanjska. Tijelo s facetama orijentisanim na obje strane, ili s otvorenom ljuskom, odbija se, jer gravura u njemu može biti propuštena. Zazor u mreži širi od 0.005 mm čini otvorenu ljusku. Model sa zatvorenom šupljinom iznad Bottom također se odbija. Popravite mrežu ili ponovo izvezite model, ili odaberite ivice gravure. Isto vrijedi za odabir na pripremku koji pokriva gornju površinu takvog dijela.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Top Z | vrh modela (početna dubina) |
| Visine | Bottom Z | 2 ispod Top Z (maksimalna dubina vrha) |
| Visine | Dubina rezanja | 5 |
| Prolazi | Flat clearing | isključeno |
| Prolazi | Floor stepover | 0.25 (prikazuje se samo kada je uključeno Flat clearing) |

Gdje je oblik širi od konusa na maksimalnoj dubini, vrh se zaustavlja na Bottom Z. Flat clearing zatim ravnim rezom obrađuje to dno uz razmak između prolaza na dnu; kada je isključeno, na širokim mjestima ostaje materijal koji konus ne doseže.

**Najveći razmak između prolaza na dnu.** Flat clearing odbija razmak između prolaza na dnu koji može ostaviti rebro pune dubine. Granica je polovina širine reza koji konus pravi na maksimalnoj dubini: za V-glodalo od 90 stepeni na dubini od 2 mm dozvoljeno je najviše 1.990 mm. Oštri vrh ostavlja male grebene na svakom razmaku između prolaza; napomena ih navodi kada su visoki.

**Česta odbijanja:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve izvodi rez konusom V-glodala – potrebno je glodalo za obaranje ivica); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (spiralni utor na konusu je prekratak za maksimalnu dubinu ove operacije V-Carve); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (razmak između prolaza na dnu ostavlja trake koje alat ne može dosegnuti); "V-Carve needs Top of Part Z: set the height" (V-Carve treba Z vrha dijela: postavite visinu); "this model has a flat floor ... mm under Top beside that outline" (ovaj model ima ravno dno ispod Top pored te konture); "this model closes a hole of that outline under Top" (ovaj model zatvara rupu te konture ispod Top); "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" ili "that is wound inside-out" (također zatvorena šupljina iznad Bottom of Part Z: postavite Bottom iznad nje); "the picked recess has a steep finished face that the V-bit cannot follow" (odabrano udubljenje ima strmu završenu površinu koju V-glodalo ne može pratiti); "this part stands over Top of Part Z beside the picked area" (ovaj dio nadvisuje Top of Part Z pored odabranog područja).

<a id="2d-chamfer"></a>

## 2D skošenje

<!-- catalog:examples:start -->
**Primjeri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Presjek koji prikazuje konus alata za skošenje kako naliježe duž površine skošenja.](../../../operation-paths.svg#Chamfer2D)

**Namjena:** obaranje gornje ivice glodalom za obaranje ivica u jednom prolazu: konus alata naliježe na površinu skošenja. Odaberite ovu operaciju umjesto operacije skidanje srha (Deburr) za skošenje zadane širine na 2D ivicama.

**Odabir:** ivice ili lica čija gornja ivica dobija skošenje. Potreban je alat s konusom (za skošenje) čiji konus odgovara uglu.

Uspravna operacija 2D Chamfer na zatvorenim petljama s odmakom vrha jednakim nuli prima **Start point** i **Exit point**, na stranici operacije i putem MCP. Na svakoj petlji se i dalje izvodi rez u punom krugu u njenom vlastitom smjeru, s ulazom i izlazom na odabranom šavu. Kada dva odabira padnu na različite petlje, prva se reže početna petlja, a posljednja izlazna. Dva odvojena mjesta na jednoj petlji, otvoreni ili mješoviti nizovi, ulaz iz skice, nagnut alat i odmak vrha odbijaju se porukom koja ih imenuje.

Kod uspravnog stezanja s pripremkom, postavljeni DXF profil ili odabrani zatvoreni lanci iz skice mogu voditi operaciju bez modela dijela. **Auto** očitava ugniježđenost unutar svakog profila: vanjske petlje su ivice ispusta, a otvori su ivice provrta. **Inside** i **Outside** koriste zadanu stranu materijala. Svaki odabrani lanac mora biti zatvoren i zadržati nepraznu oblast na mreži od 0.000001 mm. Otvoreni lanac ili lanac koji se na mreži sažme dovodi do odbijanja cijelog odabira, uz navođenje njegovog naziva, umjesto da neprimjetno nestane pored drugog lanca.

Skica ne daje dozvolu za rez u dio koji treba ostati. Primjenjuju se postojeće provjere konusa, dosega, odmaka vrha, sigurnog razmaka i postprocesora. Kružni lanci iz skice koriste prilagođavanje lukova u XY ravni ograničeno tolerancijom i postprocesor ih može ispisati kao G2/G3; ravne stranice ostaju linearne. Prije generisanja bilo koje putanje svaki odabrani par provjerava se pri svim odmacima vrha i stranama materijala. Podudarni lanci, sukobljene uzorkovane granice i sadržani lanci koji dijele ivicu odbijaju se uz navođenje oba naziva. Odabir druge strane ne zaobilazi provjeru.

Provjera koristi uzorkovane konture zaokružene na mrežu, a ne tačne odnose između izvornih krivih. Povezana granica koja je negdje strogo izvan druge oblasti, a drugdje zalazi u nju dublje od dozvoljenog praga za par, odbija se, čak i ako Booleovo čišćenje izgubi njenu tanku odsječenu površinu. Primjenjuju se i postojeće provjere dubine presjeka i prodiranja prema unutra. Nevažeća provjeravana aritmetika mreže ili njeno prekoračenje opsega dovode do odbijanja uz navođenje naziva.

Dozvoljeni prag za par zbraja stvarne greške tetive oba lanca, rezerve za aritmetiku postavljanja i 0.000016 mm za efekte mreže. Zahtijevana greška tetive je od 0.0001 do 0.0005 mm, ali zbog ograničenja od 1,024 koraka (hiljadu dvadeset četiri) stvarna greška velikog luka može biti veća. Pri toleranciji 0.01, jednake kružnice R4 imaju dozvoljeni prag od oko 0.001012884 mm, a jednake kružnice R200 oko 0.001898476 mm. Neka presijecanja manja od dozvoljenog praga i dalje se prihvataju; ne pronalazi se svako preklapanje.

Dodirivanje i strogo ugniježđivanje nisu uvijek prihvaćeni. Konkretno:

- Kružnice R4 koje se preklapaju za 0.0001 mm mogu imati odvojene uzorke i proći kroz postprocesor.
- Oblik nacrtan unutar drugog, koji ga dodiruje ili ima sićušan razmak, može biti odbijen kada se zbog uzorkovanja bilo koje podržane vrste krive u ravne segmente konture presijeku prije zaokruživanja na mrežu. Pri toleranciji 0.01 mm, R4 na `(0,0)` i R2 na `(1.19994,1.59992)` imaju nacrtani razmak od 0.0001 mm, a ipak se njihove uzorkovane konture sijeku i bivaju odbijene. Ne obećava se nikakav najveći razmak niti se garantuje da svaki veći razmak radi; velike krive na granici od 1,024 (hiljadu dvadeset četiri) koraka mogu imati veće greške uzorkovanja.
- Sićušni stvarni dodiri ravnih ivica mogu se zaokruživanjem svesti na podudarne granice na mreži i biti odbijeni.
- Oblik s ravnim stranicama, **onako kako je nacrtan**, može dodirivati drugi iznutra ili imati pozitivan razmak manji od koraka mreže, a zatim se zaokruživanjem djelimično naći vani. Ako ta ista povezana kontura zalazi unutra dalje od dopuštenog odstupanja, biva odbijena. Mali nacrtani razmak može se izgubiti; ne navodi se tačan najveći razmak koji se može izgubiti niti se daje garancija za svaki dodir ili ugniježđeni oblik. Ovo se odnosi na zaokruživanje na mrežu, odvojeno od uzorkovanja krivih. Ovo ograničenje zaokruživanja ne uvodi nova odbijanja za dodire samo s vanjske strane ni za uzorkovani oblik koji nakon zaokruživanja ostaje unutra.

Kontrolni primjeri na mreži – s ravnom stijenkom, s kosom ivicom koja ostaje unutra, odvojeni i ugniježđeni – mogu se generisati i obraditi postprocesorom. Kontrolni primjeri s lukom i kosom stijenkom također prolaze kroz postprocesor pri zadanoj toleranciji spajanja i pri toleranciji od 0.00001 mm. Kontrolni primjer s unutrašnjom kružnicom koja dodiruje na osi generiše se, ali postojeći nalaz "cross in XY at shared depth" (presijecanje u XY na zajedničkoj dubini) blokira njegovu obradu postprocesorom. Unutrašnja kosina izvan mreže i unutrašnji dodir kružnica u smjeru koji nije uzorkovan bivaju odbijeni. Ovo su konkretni kontrolni primjeri, a ne obećanje za svaki crtež s istim općim opisom. Pregledajte imenovano odbijanje i generisano kretanje; samo generisanje ne garantuje da je dozvoljena obrada postprocesorom.

Pri odmaku vrha različitom od nule, odmaknuto vođenje konusa koje se preklapa sa susjednim odabranim vođenjem također se odbija uz navođenje imena lanca; dopušteno odstupanje zbog uzorkovanja ne ublažava postojeću provjeru sigurnog razmaka. Postojeća provjera pojasa odmaka također ima ograničenje mreže: preklapanje ili razmak pojaseva manji od koraka mreže može nestati zaokruživanjem. Za stijenke na X=0 i X=2 i minimalni polumjer konusa 1.0000002 mm, idealno preklapanje pojaseva od 0.0000004 mm manje je od koraka te mreže. Nova provjera odabira ne mijenja ovo postojeće ograničenje. Ostavite postavke **Boundary** na zadanim vrijednostima: konus za skošenje leži na odabranoj stijenci, pa se njegovo vođenje ne može ni odmaknuti ni odrezati. Ovo postojeće odbijanje vrijedi jednako za izvore iz modela i iz skice; umjesto toga odaberite druge lance.

Preko MCP-a navedite profil kao izvor za `add_operation` ili upotrijebite `list_features` i `set_operation_geometry` da odaberete ID-ove njegovih lanaca ili slojeva. Strana i smjer ostaju parametri operacije. Prije obrade postprocesorom generišite i provjerite. Spremanje i ponovno otvaranje čuvaju odabrane lance i putanju. Novi član otiska stanja, koji vrijedi samo za Chamfer iz skice, čini zastarjelim putanje spremljene u ranijim PR verzijama programa, pa stara preklapajuća putanja ne može proći postprocesor samo zato što su joj ulazni podaci nepromijenjeni. Ponovo je generišite uz nove provjere odabira. Chamfer iz skice također jednom uzima otisak tačne geometrije primitiva svakog korištenog crteža. Zamjena crteža pod istim imenom više ne može ostaviti staru putanju važećom samo zato što su ID-ovi njegovih lanaca nepromijenjeni. Uređivanje bilo kojeg drugog dijela tog istog crteža također može učiniti operaciju zastarjelom; ponovo je generišite. ID-ovi lanaca koji se koriste za odabir ostaju stabilni. Otisci stanja za Chamfer iz modela, Deburr (skidanje srha) i druge operacije nisu promijenjeni.

Da skosite samo dio petlje ivica na solid modelu, odaberite jedan ili više otvorenih lanaca. Povezani odabiri čine jedan hod. Odvojeni lanci dobijaju odvojene hodove. Alat ulazi u svaki hod i izlazi iz njega sa strane na kojoj nema materijala. Svakom hodu potrebna je stijenka modela na dubini skošenja. Kada se **Top of Part Z** nalazi iznad odabrane ivice, a na dubini skošenja mjerenoj naniže od te gornje visine ne nađe se stijenka, hod umjesto toga očitava stijenku neposredno ispod odabrane ivice, a konus radi od visine same ivice. Hod koji nema stijenku ni na jednom od ta dva mjesta odbija se: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (odabrana otvorena ivica za skošenje nema stijenku modela na programiranoj dubini skošenja). Za otvorene lance ostavite isključenim postavke **Boundary** koje oblikuju područje.

**Do not touch** na kartici Geometry štiti površine modela ili lance ivica od operacije 2D Chamfer. Izaberite **Pick protected**, odaberite stavke i pritisnite **Apply**. **Clearance** dodaje odstojanje. Ostale postavke Boundary i dalje ne vrijede. Konus se vodi po odabranoj ivici, pa se to vođenje ne pomjera niti skraćuje oko stavke. Svaki rez, aksijalno spuštanje i povezni pomak provjeravaju se prema cijelom alatu: konusu, zubima iznad njega, dršci i držaču alata. Konus se uzima kao konus, a ne kao valjak oko njega. Na uspravnoj postavci povezni pomaci u brzom hodu podižu se iznad zaštićene stavke. Vođenje koje i dalje dolazi bliže od sigurnog razmaka odbija se uz navođenje imena (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) i postprocesor ne daje nikakav izlaz. Odaberite otvorene lance da skosite samo ivice koje ostaju na sigurnom razmaku. Lice same ivice koja se skošava ne može se zaštititi: konus ga reže, a poruka o odbijanju ga imenuje.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina skošenja | 0.8 |
| Geometry | Ugao skošenja | 45° |
| Geometry | Strana (Side) | Auto |
| Geometry | Tolerancija | 0.01 |

Dno se ne zadaje: ono proizlazi iz širine i ugla. Nema karticu Passes.

**Česta odbijanja:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (ova operacija skošenja vodi svoju površinu po konusu i treba glodalo za obaranje ivica); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (za skošenje od četrdeset pet stepeni potreban je konus od devedeset stepeni, a navedeni alat ima drugi ugao); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (rezna dužina konusa navedenog alata kraća je od dubine na kojoj se nalazi ova površina).

Na zatvorenom prolazu iz izvora s modela, 2D Chamfer ispisuje lukove kružnom interpolacijom (G2/G3) tamo gdje aproksimacija ostaje unutar tolerancije.

## Circular

<!-- catalog:examples:start -->
**Primjeri**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Pogled odozgo na koncentrične prolaze koji čiste kružni džep.](../../../operation-paths.svg#Circular)

**Namjena:** okrugli džep zadanog centra i polumjera, s rezom u prstenovima, s ravnim ili kupolastim dnom (**Vault - dome floor**). Izaberite ovu operaciju umjesto Pocket kada je kružnica zadana kotom, a ne licem modela.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Centar X / Centar Y | 0 / 0 |
| Geometry | Polumjer | 25 |
| Geometry | Svod - kupolasto dno | isključeno |
| Prolazi | Razmak između prolaza / dodatak za obradu | 3 / 0 |
| Visine | Dubina rezanja | 5 |
| Prilaz alata / odmicanje alata | Ulaz | Plunge, radijus spirale 1 |

Circular s ravnim dnom reže sve prstenove jednog nivoa u jednom obilasku na dubini, s jednim ulazom za svaki nivo, na prvom prstenu prema redoslijedu **Pass starts at**. Povezni pomak s jednog prstena na sljedeći je radijalni posmak u ravni reza, za koji pravilo prstenova dokazuje da je slobodan, pa se alat ne podiže i ne ulazi ponovo na svakom prstenu. Kod poveznog pomaka za koji se to ne može dokazati alat se umjesto toga podiže, a napomena uz putanju navodi razlog. Polumjeri prstenova i lukovi svakog prstena ne mijenjaju se.

Circular s ravnim dnom prihvata početnu tačku i tačku izlaza (kartica Geometry ili klik u prikazu). Svaka tačka tumači se kao zraka iz sredine kružnice; računaju se samo njene X i Y koordinate. Prvi prsten prema redoslijedu **Pass starts at** počinje na početnoj zraci, a svaki sljedeći prsten počinje na suprotnoj zraci. Na posljednjem nivou posljednji prsten reže puni krug, a zatim nastavlja, u smjeru reza, do izlazne zrake. Tačka u sredini, izvan kružnice, na operaciji Circular sa svodom ili na nagnutoj operaciji Circular odbija se uz poruku koja je imenuje. Ako nijedna tačka nije zadana, putanja se ne mijenja.

Uz izlazno odmicanje **Perpendicular**, posljednji prsten svakog nivoa napušta stijenku radnim posmakom, pravo prema sredini kružnice, prije nego što se alat podigne. Prsten koji je premalen za to odmicanje nema prostora za bočni izlazak: tu se alat posmakom podiže ravno gore iz vlastitog reza, a putanja to navodi. Ako izlazno odmicanje nije zadano, putanja se ne mijenja.

Povezni pomak s podizanjem vraća se dolje pomoću Ramp ili Helix, prema vašem izboru. Gdje to nije moguće, alat se umjesto toga spušta aksijalno. Ako takvo aksijalno spuštanje ulazi u stub materijala koji nijedan raniji rez nije očistio, putanja upozorava s `EntryStandIn` (brojeći svako takvo spuštanje), a napomena glasi "plunged into material at the plunge feed" (aksijalno spuštanje u materijal posmakom za spuštanje). Upozorenje je savjetodavno: obrada postprocesorom se ne zadržava. Alat koji nema rez u centru nikada ne dobija takvo spuštanje; njegovi povezni pomaci s podizanjem vraćaju se dolje po zavojnici. Centar koji je za dio mikrona izvan mikronske mreže povezuje svoje prstenove u ravni kao i svaki drugi.

Dno **Vault** zadržava redoslijed prsten po prsten: svaki prsten ima vlastiti niz dubinskih koraka, a Circular se vertikalno podiže do ravni **Clearance** zadane na **Heights**, tu prelazi i ulazi u sljedeći prsten. Naprimjer, uz Top Z 0 i Clearance Z 10 mm, prijelaz između prstenova svoda odvija se na Z 10 čak i kada prstenovi režu ispod Z 0. Poruka "clearance plane below the first cut level" (sigurnosna ravan ispod prvog nivoa reza) znači odbijanje; povećajte Clearance prije generisanja.

**Česta odbijanja:** "circle radius must be positive" (polumjer kružnice mora biti pozitivan); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (razmak između prolaza mora ostati unutar polumjera glodala - posljednji prsten mogao bi ostaviti neobrađeno jezgro).

## Thread (navoj)

<!-- catalog:examples:start -->
**Primjeri**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Prikaz spiralnog kretanja alata oko unutrašnjeg navoja.](../../../operation-paths.svg#Thread)

**Namjena:** glodanje unutrašnjeg navoja spiralnim glodalom za navoje. Izaberite ga umjesto ciklusa urezivanja za velike navoje, tvrde materijale ili mašinu bez vretena za kruto urezivanje. Korak navoja preuzima se iz alata.

**Odabir:** provrti, pronađeni pomoću **Detect holes**. Alat: glodalo za navoje (alat tipa ureznik koji nosi korak navoja).

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Bottom Z | vlastito dno svakog provrta (zamjena vrijednosti nije obavezna) |
| Prolazi | Radijalno primicanje po prolazu | 0.1 |
| Posmaci | Istosmjerno glodanje | uključeno (desni navoj) |

**Navoj ispod cilindričnog upuštenja** reže se od dna upuštenja naniže, u užem provrtu ispod njega. Tri slučaja se odbijaju uz poruku koja ih imenuje, s koordinatama X Y rupe: provrt koji se ne pruža neprekinuto naniže do dna navoja ("thread milling cuts only a bore it can see" (glodanje navoja reže samo provrt koji vidi)); navoj koji zadire u stepenicu, gdje je uski provrt iznad dna navoja dubok manje od jednog koraka; i stepenica koja se nalazi unutar velikog prečnika navoja, gdje bi je zubi glodala rezali.

**Prolazna rupa** dobija navoj sve do svog izlaza. Glodalo prolazi iza izlaza za **Break-through** (kartica Heights). Zadana vrijednost je jedan korak navoja, ili četvrtina hoda navoja za navoj s više od 4 početka, jer se prilazni luk penje za četvrtinu hoda prije nego što navoj počne. Ako navedete break-through kraći od tog uspona, operacija ima napomenu koja navodi koliki dio rupe na njenom izlazu nema navoj. Glodalu je potrebno toliko slobodnog prostora ispod dijela.

**Uobičajena odbijanja:** "thread milling needs at least one hole" (za glodanje navoja potrebna je barem jedna rupa); "a thread mill needs a positive pitch to time its helix against" (glodalu za navoje potreban je pozitivan korak prema kojem usklađuje zavojnicu); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (dostavno gibanje mora biti između nule i dubine navoja koju daje ovaj korak); "the thread at (...) reaches into the step ..." (navoj zadire u stepenicu); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (stepenica iznad navoja nalazi se unutar velikog prečnika navoja).

## Bušenje

<!-- catalog:examples:start -->
**Primjeri**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Bočni pogled na aksijalni hod bušenja i odmicanje alata.](../../../operation-paths.svg#Drill)

**Namjena:** bušenje, zabušivanje, urezivanje navoja i izbušivanje s fiksnim ciklusima. **Detect holes** popunjava listu rupa iz modela; nova operacija Bušenje u početku je prazna i odbija generisanje dok nema rupa.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | R ravan (ovdje počinje posmak) (`top_z` u MCP-u) | vrh modela + 2 mm |
| Visine | Bottom Z | vlastito dno svake rupe; **Override the hole floors** za zadavanje dna |
| Prolazi | Ciklus | Auto: odlučuje alat (ureznik urezuje navoj, nož za unutrašnju obradu izbušuje provrt, a za burgiju se bira prema dubini u materijalu u odnosu na njen prečnik); ili Zabušivanje, Bušenje, Bušenje u koracima, Urezivanje (kruto), Izbušivanje, Povratno izbušivanje, Urezivanje (plutajući držač alata), Razvrtanje, Fino izbušivanje, Duboko bušenje u koracima (potpuno izvlačenje), Urezivanje (kruto, lom strugotine) |
| Prolazi | Dubina koraka bušenja | Auto (prema ciklusu) |
| Prolazi | Vrijeme čekanja na dnu | 0 s |

Alati: burgija, ureznik ili nož za unutrašnju obradu.

U MCP-u (`add_operation`, `edit_operation` i `list_operation_types`), `top_z` je R ravan ciklusa bušenja: visina na kojoj prestaje brzi hod i počinje kretanje posmakom, a ne ulazni rub rupe. Nova operacija Bušenje zadano postavlja `top_z` na 2 mm iznad vrha modela, tako da alat prilazi odmaknut od lica, a ureznik dobija zalet. Ako R ravan postavite na vrh rupe, CamCraft i dalje generiše operaciju i obrađuje je postprocesorom te dodaje napomenu (`R plane on hole top:`) koja upozorava da nema razmaka za prilaz ni zaleta za ureznik.

Auto mjeri dubinu svake rupe od njenog ulaznog ruba, a ne od R ravni. Prazan prostor između R ravni i rupe ne računa se. Za burgiju se uzima ciklus Bušenje (`G81`) do dubine u materijalu od jednog prečnika, Bušenje u koracima s lomom strugotine (`G73`) do četiri prečnika, a preko toga bušenje u koracima s potpunim izvlačenjem (`G83`). Odaberite **Deep peck (full retract)** da dobijete `G83` na bilo kojoj rupi, na primjer u ljepljivom materijalu u kojem se strugotina nabija.

Odaberite **Tap (rigid, chip break)** (`chip_break_tap` u MCP-u) za ureznik koji mora lomiti strugotinu u dubokoj rupi ili u materijalu koji daje dugu, žilavu strugotinu. Ureznik reže jednu vrijednost **Peck depth**, izvlači se iz navoja i nastavlja rez. To je sigurno samo na upravljačkoj jedinici koja održava vreteno i posmak sinhroniziranim dok se ureznik izvlači. Zato se ovo nikada ne bira automatski i potrebna je unesena dubina koraka bušenja: vrijednost Auto se odbija uz poruku koja je imenuje. Samo Fanuc postprocesor to ispisuje, kao `Q` na `G84` nakon `M29 S`, i to samo kada je uključena njegova opcija **Rigid tap M29 before G84**. Svaki drugi postprocesor odbija operaciju uz poruku koja je imenuje i ne zapisuje datoteku. Upravljačka jedinica određuje koliko daleko ide svako izvlačenje (kratko rastojanje ili do R ravni; Fanuc parametar 5200 bit 5). Putanja alata i simulacija prikazuju svako izvlačenje do R ravni, što je duže od ta dva.

Bušenje odbija visinu skoka, dno, dubinu koraka bušenja ili izračunato dno koji nisu konačan broj, uz poruku koja ih imenuje, i to prije nego što planira korake bušenja. Poprečno bušenje također provjerava svaki brzi hod koji prelazi u posmak u odnosu na radijus pripremka te odbija brzi hod koji prelazi preko vretena ili postavlja rub burgije unutar radijusa pripremka.

Poprečne rupe su posao za pogonjene alate: za njih je potreban strug ili glodačko-strugarski centar s revolverskom glavom. Na mašini kao što je glodalica, plazma, vodeni mlaz, laser, žičana erozija ili erozija s uronjenom elektrodom, **Generate** odbija poprečno bušenje uz poruku koja ga imenuje ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (poprečne rupe su posao za pogonjene alate - postavljena mašina nema revolversku glavu)). **Detect holes** na glodalici preskače radijalnu rupu i javlja gdje se nalazi i šta treba uraditi: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (radijalna rupa je preskočena: mašina je glodalica bez revolverske glave - izbušite je u stezanju u kojem je okrenuta prema alatu).

Poprečno bušenje može koristiti model smanjene vjernosti kada greška njegove mreže ostavlja pozitivnu toleranciju verifikacije. CamCraft povećava potrebno odstojanje, ulaz, doseg i zazor držača alata kako bi uzeo u obzir tu grešku. Također pooštrava provjere dijela i radijalnog brzog hoda. Ako greška iskoristi cijelu toleranciju, ponovo uvezite model s većim budžetom STEP faceta.

Ciklus **Bore** (prošireno izbušivanje: ulaz posmakom, zatim izlaz brzim hodom) zahtijeva zaustavljanje vretena prije odmicanja alata. Heidenhain, TinyG i Carvera to ne mogu, pa ga odbijaju, s vremenom čekanja ili bez njega: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (izbušivanje zahtijeva zaustavljanje vretena prije brzog odmicanja - ovaj postprocesor ne podržava prošireno izbušivanje; odbijeno, nije obrađeno postprocesorom). Obično bušenje ostaje dostupno na tim postprocesorima. Odaberite drugi postprocesor ili drugi ciklus.

Detekcija rupa drži razdvojenim koaksijalne rupe u zasebnim pločama. Dva provrta koja su poravnata preko zatvorene šupljine (stijenke šire od stijenki s obje njene strane, tako da je nijedan ravni alat ne može doseći ni s jednog kraja) dvije su rupe, svaka slijepa kod šupljine, a ne jedna stepenasta prolazna rupa preko praznog prostora.

U operacijama Bušenje, Izbušivanje i Navoj svaka grupa za početnu tačku i tačku izlaza ima dugme **Pick**: klik na rupu upisuje centar te rupe. Klik izvan rupe ne upisuje ništa, i statusna linija to javlja. Operacija Bušenje koja urezuje navoj (**Tap (rigid)**, **Tap (floating holder)** ili Auto s ureznikom) odbija rupu koju ništa nije izbušilo. CamCraft čita sirovi pripremak unutar kružnice malog prečnika navoja od vrha naniže do najniže tačke ureznika, a tamo gdje sirovi pripremak smeta, i pripremak koji ostavljaju ranije operacije u stezanju. Rupa koja je još zatvorena odbija se uz poruku koja je imenuje, s njenim položajem, visinom koja smeta i malim prečnikom koji treba izbušiti: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (dodajte prije urezivanja operaciju bušenja prečnika najmanje jednakog malom prečniku, dublju od ureznika). Ako prije toga ništa nije izrezano, ili se program koji prethodi ne može pročitati, smatra se da rupa nije otvorena. Stezanje bez pripremka nikada se ne smatra praznim prostorom, pa tamo rupu može otvoriti samo program koji prethodi. Premještanje operacije Bušenje iza urezivanja navoja označava urezivanje kao zastarjelo.

Operacije Bušenje, Izbušivanje i Navoj više ne prijavljuju neželjeno zasijecanje alata u komad pri svakom pokretu kada slijepa rupa ima tanko dno koje se nalazi iznad nižeg otvora, a alat odgovara rupi. Tanko dno više ne prikazuje otvor ispod kao stijenku rupe. Stijenka koja stoji u rupi, kao što je ravna strana D-provrta, ili rupa u modelu uža od deklarisane, i dalje blokira postprocesor.

**Uobičajena odbijanja:** "no holes to drill" (nema rupa za bušenje); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (vrh nailazi na čelik ispod ulaznog ruba, prije tražene dubine - uskladite dubinu i veličinu s modelom); "tap leaves no thread core" (ureznik ne ostavlja jezgro navoja); urezivanje navoja u rupu koja nije izbušena.

## Izbušivanje

<!-- catalog:examples:start -->
**Primjeri**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Prikaz kružne interpolacije unutar rupe.](../../../operation-paths.svg#Bore)

**Namjena:** čišćenje i završna obrada rupe vretenastim glodalom manjim od rupe. Strategija **Rings** reže široke rupe u koncentričnim prstenovima, nivo po nivo: na svakom nivou alat uranja u centru, radijalni prolazi otvaraju pojas svakog prstena, a posljednji prsten izvodi završnu obradu stijenke. Strategija **Helical** reže cilindrično upuštenje ili rupu prečnika do dvostrukog prečnika alata bez aksijalnog spuštanja u materijal (vidi ispod). Odaberite Izbušivanje umjesto ciklusa izbušivanja u operaciji Bušenje kada nemate nož za unutrašnju obradu odgovarajuće veličine.

**Odabir:** rupe, pronađene pomoću **Detect holes**.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Dubina rezanja (korak zavojnice za Helical) | 5 |
| Visine | Bottom Z | vlastito dno svake rupe |
| Prolazi | Strategija | Rings (nivo po nivo) |
| Prolazi | Prazni prolaz (samo Helical) | isključeno |
| Prolazi | Prolaz počinje na (samo Rings) | Auto |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Tolerancija | 0.01 |

**Pass starts at** određuje redoslijed prstenova na svakom nivou. **Auto** reže od centra prema van i završava na stijenci. Rupa nema unutrašnju stijenku, pa **Inside** daje isti redoslijed. **Outside** prvo reže prsten uz stijenku, a zatim napreduje prema centru. Svaki nivo i dalje počinje uranjanjem u centru.

**Uobičajena odbijanja:** "boring needs at least one hole" (za izbušivanje potrebna je barem jedna rupa); "clearance plane below a hole entry" (sigurnosna ravan je ispod ulaza u rupu).

Za slijepu rupu razmak prstenova računa se prema dosegu glodala na dnu, tako da torusno glodalo ne ostavlja unutrašnji greben na dnu. Male rupe zadržavaju jedan prsten kada se njegovi pojasevi na dnu spajaju. Plan za koji je potrebno više od 4,096 (četiri hiljade devedeset šest) prstenova odbija se prije generisanja; provjerite veličine rupe i alata.

Stranica Bore (izbušivanje) ima grupu **Entry**: aksijalno spuštanje (zadano), **Ramp** ili **Helix**. Uglovi prilazne rampe i zavojnice ograničavaju svako spuštanje. Ulaz pod uglom ili po zavojnici moguć je u rupi koja je najmanje 0.025 mm šira od alata. Ulaz Arc odbija se porukom koja ga imenuje.

Kod izbušivanja, ulaz **Ramp** ide cik-cak duž prvog radijalnog poteza. Ako ugao ulaza nije zadan, on iznosi 3 stepena. Zaseban ugao poveznog pomaka ne čini ga strmijim. Ako je potez prekratak, putanja navodi da ga zamjenjuje aksijalnim spuštanjem uz posmak aksijalnog spuštanja; povratno spuštanje na prsten također je navedeno u napomenama o ulazu.

### Strategija Helical

Na kartici Passes postavite **Strategy** na **Helical**. Za svaku rupu alat se pomjera iznad rupe na sigurnosnoj visini i spušta se na visinu aksijalnog spuštanja iznad materijala. Zatim reže jednu neprekidnu zavojnicu s oštricom glodala na gotovoj stijenci, odatle do dna rupe. Na dnu izvodi jedan puni ravni krug kako bi uklonio stepenicu od rampe. Potom se odmiče od stijenke prema centru i izvlači. **Spring pass** dodaje drugi krug po dnu bez dodatne dubine. Kod prolazne rupe zavojnica se nastavlja ispod dna za iznos proboja.

Na kartici Heights dubina rezanja zove se **Helix pitch**: spuštanje po svakom obrtaju zavojnice. **Climb milling** na kartici Feeds određuje smjer (istosmjerno glodanje ide suprotno od kazaljke na satu, G3). Zavojnica koristi posmak rampe s kartice prilaza alata (Lead-in) ako ste ga postavili, a inače posmak rezanja. Kada je uključeno ograničenje **Engagement** na kartici Lead-in, posmak zavojnice i posmak prvog kruga po dnu skaliraju se na to ograničenje, što je navedeno u napomenama putanje. Spring pass zadržava posmak rezanja. Povezni pomaci između nivoa s kartice Lead-in ne primjenjuju se, jer zavojnica nema nivoa.

Jedna zavojnica očisti dno samo kada unutrašnja ivica glodala dosegne centar. S ravnim vretenastim glodalom najveća rupa je dvostruki prečnik alata (plus dvostruki dodatak za obradu koji se ostavlja): vretenasto glodalo Ø6 reže rupe do Ø12. **Detect holes** preskače širu rupu i imenuje je. Za tu rupu koristite strategiju Rings ili veći alat.

Glodalo koje ne reže preko centra ima na svojoj osi neobrađeno jezgro (četvrtina njegovog prečnika, isto pravilo kao kod aksijalnog spuštanja). Zavojnica reže osu rupe samo kada krug uz stijenku ostaje najmanje toliko udaljen od nje, pa je najmanja rupa za takvo glodalo njegov prečnik plus polovina prečnika (plus dvostruki dodatak za obradu koji se ostavlja): Ø9 s vretenastim glodalom Ø6. Alat koji reže preko centra nema takvo ograničenje.

**Pass starts at** ne primjenjuje se na strategiju Helical, jer jedna zavojnica po rupi nema redoslijed prstenova. Ostavite ga na **Auto**.

Primjer: cilindrično upuštenje za M6, Ø11 x 7 duboko, s ravnim vretenastim glodalom Ø6 i korakom zavojnice od 1 mm. Alat počinje zavojnicu 2 mm iznad materijala (zadana visina aksijalnog spuštanja) i pravi devet obrtaja do dna. Zatim reže jedan krug po dnu.

**Odbijanja za Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (rupa je preširoka za jednu zavojnicu s tim glodalom i na dnu ostaje jezgro); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (zavojnica je prestrma: smanjite dubinu rezanja, to jest korak zavojnice) (vrijednost je zaokružena naniže, pa je možete upisati onako kako je prikazana). Zavojnica strmija od 15 stepeni bliska je aksijalnom spuštanju. Javlja se u rupi koja je samo malo šira od alata. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (rupa je premala za zavojnicu s glodalom koje ne reže preko centra); "Pass starts at ... is not available with the Helical strategy" (ta postavka nije dostupna uz strategiju Helical).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
