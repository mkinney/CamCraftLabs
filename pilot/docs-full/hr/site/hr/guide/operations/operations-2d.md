+++
title = "Operacije 2D glodanja"
description = "Po jedan odjeljak za svaku vrstu 2D glodanja i obrade provrta: čemu služi, njezine ključne postavke i zadane vrijednosti, što se za nju odabire i odbijanja na koja ćete najvjerojatnije naići."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova je stranica referenca za vrste u grupama **Milling 2D** i **Drilling** na vrpci [operacija](@/guide/operations/_index.md) (za Probe pogledajte [Mjerenje sondom](@/guide/operations/operations-probing.md)). Za same kartice i ono što klik odabire pogledajte tu stranicu; što odbijanje općenito znači, pogledajte na stranici [Kako čitati odbijanje](@/guide/reference/refusals.md).

Duljine su u mm (u inčima u dokumentu s inčima), a posmaci u mm/min (in/min). Zadane vrijednosti u nastavku su one s kojima počinje novostvorena operacija: posmak 1200, posmak poniranja 300, istosmjerno glodanje uključeno, sigurnosna visina 25 iznad vrha pripremka, gornja visina na vrhu modela, donja visina na dnu modela, dubina reza 5, bočni pomak 3 i, gdje je vrsta ima, ravnina povrata 10 iznad vrha pripremka. Operacija kojoj je promijenjena vrsta zadržava brojeve koje je već imala. Pocket, 2D Adaptive i 2D Offset postavljaju veličinu svoje ulazne zavojnice na 0.4 x polumjer alata kada se stvore s alatom.

Svaka vrsta operacije provjerava svoj alat. Čeono glodanje, konturno glodanje, džep, adaptivna obrada, odmak, utor, trohoidni utor, kružna obrada i obrada provrta režu ravnim vretenastim glodalom ili torusnim glodalom; utor s **Floor radius** (utor sa zaobljenjem na dnu) reže kuglastim vretenastim glodalom; praćenje krivulje i graviranje prihvaćaju bilo koje glodalo ili konusni alat; V-Carve prihvaća samo glodalo za skošenja (V-glodalo); podrez utora prihvaća samo glodalo za T-utore, glodalo za utore za klin, glodalo za lastin rep ili lollipop glodalo. Pogrešan alat odbija se porukom koja ga imenuje ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), a za dokument bez prikladnog alata javlja se da ga dodate u biblioteku alata.

Koristite Ctrl+click za izradu odabira značajke od više bridova. CamCraft prihvaća prvi brid čak i kad taj brid sam za sebe ne može definirati područje; **Generate** provjerava dovršeni odabir. Aktivirani redak granice obrade (Boundary) prihvaća plohe i bridove bez obzira na način odabira na alatnoj traci. Njegova otvorena granica obrade može sadržavati zasebne lance koji zadržavaju područje između sebe. Lanci koji se križaju, dodiruju ili su dvosmisleni odbijaju se; konturno glodanje i dalje prati jedan otvoreni lanac granice obrade. Granice obrade Include i Exclude moraju ostati zatvorene. Granica obrade Include ili Exclude može biti i zatvoreni lanac ili cijeli sloj postavljene DXF skice. Otvoreni lanac ondje se odbija porukom koja ga imenuje ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Granica obrade ili ograničava putanju alata ili se odbija. U operaciji uklanjanja materijala kao što je obrada džepa 2D Pocket, granica obrade Include koja u cijelosti leži unutar već obrađenog područja "adds no area, so it limits nothing" (ne dodaje područje, pa ništa ne ograničava) i pri generiranju se odbija porukom u kojoj se navodi njezin naziv: da biste rez zadržali unutar te petlje, umjesto toga postavite je kao **Boundary**. Granica obrade koja se duž osi alata operacije vidi s brida ondje ne omeđuje nikakvo područje i odbija se kad je postavite. Putanja alata spremljena prije ovog pravila jednom prikazuje **Stale** i ponovno se generira.

Na **Geometry > Boundary > Tool**, **Inside boundary offset** pomiče odabrani brid ili petlju plohe prije ograničavanja alata na granicu obrade: pozitivna vrijednost širi područje prema van, a negativna ga smanjuje. **Outside boundary offset** pomiče samo granicu otvorene granice obrade na strani pripremka; odabrani brid ostaje na mjestu. Na primjer, Outside boundary offset -2 mm povlači prolaze kroz zrak 2 mm prema unutra bez pomicanja brida na strani izratka. Zatvoreno područje nema vanjsku stranu, pa ta postavka ondje nema učinka. Granice obrade koje se križaju ili su dvosmislene i dalje se odbijaju; ispravite odabire umjesto da dodajete odmak.

Plavo prikazuje gibanje operacije; iscrtkano narančasto prikazuje prilaz i povrat alata; sivo prikazuje obradak. Ove sheme nisu generirane NC putanje alata i nisu u mjerilu.

<a id="dxf-profiles"></a>

## DXF profili

DXF profil pripada pripremku određenog stezanja (setup); to nije model tijela. Pogledajte [Postavljanje DXF profila](@/guide/set-up/setups.md#place-a-dxf-profile). 2D operacija može navesti profil kao svoj izvor. **Operacije 2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive i 2D Offset generiraju se iz odabranih lanaca ili slojeva.** Ostale vrste 2D operacija, uključujući čeono glodanje, odbijaju profil porukom koja to imenuje i ne ostavljaju putanju alata. 2D konturno glodanje, 2D skošenje, praćenje krivulje i graviranje generiraju se i iz cijelog profila. Skošenje zahtijeva zatvorene nacrtane lance: otvoreni crtež ne određuje stranu materijala. Za skošenje otvorenog brida izratka umjesto toga odaberite taj brid na modelu; otvoreni brid modela svoju stranu preuzima od stijenke ispod sebe. Konturno glodanje, praćenje krivulje i graviranje podržavaju i otvorene lance, uz vlastita ograničenja. Cijeli profil odbija se kao izvor za 2D džep, adaptivnu obradu i odmak. Umjesto toga odaberite željene zatvorene lance ili sloj. Utor i trohoidni utor zahtijevaju jednu odabranu konturu utora ili središnju liniju, a ne cijeli profil. Jedna operacija reže jedan lanac: napravite po jednu operaciju za svaki utor u sloju. Središnja linija može biti ravna ili zakrivljena (crte i tangentni lukovi, pogledajte Utor u nastavku). Zatvoreni lanac uvijek se čita kao kontura utora, nikada kao središnja linija. Konturno rezanje žicom (Wire Contour), izvan grupe glodanja, podržava jedan odabrani zatvoreni lanac, uz provjere žice i pripremka. Profil nema vrh ni dno modela: koristite reference visina prema pripremku ili fiksne visine. Nagnute 3+2 operacije na profilima odbijaju se.

Za [2D skošenje](#2d-chamfer) nacrtani lanac ne daje dopuštenje za skošenje dijela koji se zadržava. Provjera preklapanja cijelog odabira koristi uzorkovana područja, uz toleranciju za krivulje i rešetku opisanu u nastavku. To nije egzaktan test presjeka izvornih krivulja. Identični lanci i ugniježđeni lanci sa zajedničkom granicom također se odbijaju. Te se provjere primjenjuju prije generiranja pri svakom odmaku vrha i svakoj strani materijala, uključujući Auto. Uzorkovana područja koja su odvojena, strogo ugniježđena, dodiruju se bridom ili dodiruju se u točki ostaju prihvatljiva, uz provjere strane, alata i slobodnog prostora za odmak navedene u nastavku. Analitički ugniježđene krivulje koje su bliže jedna drugoj od pogreške njihova uzorkovanja mogu imati uzorkovane granice koje se križaju i mogu biti odbijene. Sitni aliasing efekti rešetke mogu i stvarni dodir pretvoriti u odbijanje zbog podudarnih granica; ovo nije jamstvo da će se generirati svaki stvarni dodir ili ugniježđena krivulja.

## Dodatak na dnu

Na **Heights** u **Face**, **2D konturno glodanje** ili **2D džep** postavite **Dodatak na dnu** za prilagodbu zadnje razine rezanja. Pozitivna vrijednost ostavlja materijal iznad **Bottom Z** ili **Cut Z**. Negativna vrijednost reže ispod te visine ako to dopuštaju provjere izratka, pripremka i stezne naprave. Nula zadržava uobičajene razine rezanja. **Stock to leave** i dalje određuje radijalni dodatak za obradu na stijenci. CamCraft odbija zadnju razinu na visini **Top Z** operacije ili iznad nje. Za dodatak **Face** različit od nule uključite **Stage down to Cut Z** te postavite **Top Z** i **Stepdown**. **Top Z** daje CamCraftu izričitu granicu za zadnji rez. Za **Face** u jednoj ravnini bez **Top Z** ostavite **Dodatak na dnu** na nuli.

Stariji projekti i recepture rezanja bez spremljene vrijednosti **Dodatak na dnu** učitavaju se s nulom. Biblioteka koja sadrži bilo koji dodatak za obradu različit od nule koristi verziju 2 recepture rezanja. Stariji CamCraft odbija cijelu biblioteku dok bilo koja receptura u njoj ima dodatak za obradu različit od nule. Biblioteka u kojoj su svi dodaci za obradu nula koristi verziju 1.

## Čeono glodanje

<!-- catalog:examples:start -->
**Primjeri**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Pogled odozgo na paralelne prolaze čeonog glodanja preko vrha pripremka.](../../../operation-paths.svg#Face)

**Namjena:** uklanjanje materijala pripremka iznad izratka, obično kao prva operacija. Nova operacija čeonog glodanja reže u koracima od vrha pripremka prema dolje do vrha izratka. Početak i izlaz su **Automatic**. U otvorenoj grupi **Geometry** **Pick start** ili **Pick exit** i klik na izradak ili pripremak upisuju točku; generator je pomiče u kut plohe. **Type X Y** polazi od automatskog kuta. Odaberite ovu operaciju umjesto džepa kad je područje koje treba očistiti cijeli vrh pripremka, a ne područje unutar izratka.

**Odabiri:** nisu potrebni. Prema zadanim postavkama čeono glodanje obuhvaća cijelu konturu pripremka; odabirima se obrada ograničava na manje područje.

Kad odaberete plohu, legenda visina u prozoru prikaza pokazuje redak **Picked face** ispod **Cut**: visinu plohe i materijal pripremka iznad nje. Taj redak ne mijenja nijednu visinu. Ako odabir ne daje ravninu, redak navodi zašto i što umjesto toga odabrati. Na primjer, "open body" (otvoreno tijelo) ima rupu u svojoj mreži: popravite mrežu ili odaberite plohu zatvorenog tijela. U uskom prikazu redak zauzima dva reda ili prikazuje samo visinu ili uzrok.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Cut Z | vrh modela + 0 (vrh pripremka + 0 kad nijedan dio nije učitan) |
| Visine | Stupnjevito do Cut Z (Top Z, Stepdown) | uključeno: Top Z prazan (od vrha pripremka), Stepdown 0.5 mm |
| Visine | Dodatak na dnu | 0 |
| Prolazi | Bočni pomak (razmak po Y) | 3 |
| Prolazi | Rupe | Podizanje preko (ili Rezanje preko zraka, podizanje preko otoka; Rezanje ravno kroz) |
| Prolazi | Prolaz počinje na | Auto, ne koristi se: redovi idu od ruba do ruba, pa nema redoslijeda iznutra ni izvana |

Na **Passes** uključite **Arc turns at row ends** za zaobljenje okreta između redova čeonog glodanja. Uz **Arc radius = half the row spacing** okret je polukrug ondje gdje stane. Za postavljanje manjeg **Arc radius** isključite taj potvrdni okvir. Gdje ima mjesta, CamCraft spaja dva četvrtkružna luka ravnim gibanjem izvan područja čeonog glodanja.

**Do not touch** nalazi se na **Geometry > Boundary > Boundaries**. Odaberite **Pick protected**, odaberite plohe modela ili lance bridova, zatim odaberite **Done** i **Apply**. **Clearance** dodaje prostor oko cijelog sklopa alata (rezni dio, drška i držač alata). Redovi poravnavanja čela zaustavljaju se prije zaštićenih stavki kad svaka razina zadržava sigurnu udaljenost; materijal ondje ostaje neporavnat. Kad zaštićena stavka blokira jednu ili više nižih razina poravnavanja čela tako da bi se čeono glodanje zaustavilo iznad **Cut Z**, CamCraft odbija operaciju porukom koja je imenuje (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) umjesto da se zaustavi ranije samo uz napomenu. Kad nijedna razina nema siguran prostor za poravnavanje čela, CamCraft odbija operaciju porukom `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Zaštićene stavke ostaju istaknute dok je operacija odabrana.

**Najveći bočni pomak.** Čeono glodanje odbija bočni pomak veći od širine koju njegov alat očisti u jednom redu: između dvaju redova ostalo bi rebro. Vretenasto glodalo čisti širinu jednaku svojem promjeru. Torusno glodalo čisti širinu svojeg ravnog dijela, to jest promjer umanjen za dva kutna radijusa: torusno glodalo promjera 10 mm s kutnim radijusom 1 mm dopušta najviše 8 mm. Čeono glodalo s izmjenjivim pločicama čisti širinu jednaku reznom promjeru na vrhu (DC) umanjenom za dva radijusa vrha, a ne veći promjer na gornjem kraju rezne oštrice: glodalo od 45 stupnjeva s DC 50 i radijusom vrha 0.8 mm dopušta najviše 48.4 mm. Novo čeono glodanje za svaki alat počinje s 3 mm, stoga za vretenasto glodalo od 2 mm zadajte manji bočni pomak. Čeono glodanje kojem je dovoljan samo jedan red ne uzima u obzir bočni pomak.

**Što ravni dio ne dosegne.** Torusno glodalo ili glodalo s prilaznim kutom ostavlja materijal iznad Cut Z ondje gdje njegov ravni dio ne dopire: uz stijenku, uz bridove plohe šire od ravnog dijela za koju je dovoljan jedan red i pokraj premoštene rupe. Operacija se tada prikazuje sa stanjem nepotpuno, a njezina napomena navodi veličinu: širinu pojasa, visinu i širinu kutnog grebena ili površinu pokraj rupa. Ravno vretenasto glodalo ne ostavlja takav greben.

**Česta odbijanja:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (bočni pomak ostavlja pojaseve koje alat ne može dosegnuti); "staged facing needs a positive stepdown" (poravnavanje po razinama treba pozitivnu dubinu reza); "Top Z (first cut level) is below Cut Z" (Top Z, prva razina rezanja, ispod je Cut Z); "clearance plane not above the first cut level" (sigurnosna ravnina nije iznad prve razine rezanja); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (poravnavanje ne može doći do Cut Z a da ne zahvati zaštićene stavke).

<a id="2d-contour"></a>

## 2D konturno glodanje

<!-- catalog:examples:start -->
**Primjeri**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Pogled odozgo na jedan odmaknuti profil koji se prati oko stijenke.](../../../operation-paths.svg#Contour)

**Namjena:** jedna stijenka, unutarnja ili vanjska, koja se prati na nizu razina: profili, ispusti i provrti. Odaberite ovu operaciju umjesto džepa kada treba obraditi samo stijenku.

**Odabir:** plohe ili zatvoreni lanci bridova za stijenku; otvoreni lanac može se dodati kao otvorena granica obrade.

**Stranica konturnog glodanja.** 2D Contour ima stranicu u jednom stupcu, a ne kartice. Statusna traka na vrhu prikazuje jednu riječ stanja: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** ili **Blocked**. Ispod nje postavke su u šest sklopivih skupina: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** i **Accuracy and output**. Sklopljena skupina prikazuje sažetak svojih vrijednosti u jednom retku, a skupina s problemom prikazuje znak upozorenja. Svaki redak visine (**Clearance**, **Retract**, **Top**, **Bottom**) ispod sebe prikazuje rezultat kao Z u nultočki obratka tog stezanja; kada se Z u nultočki obratka ne može navesti (zakrenut ili preokrenut WCS ili WCS s izratkom u vretenu), prikazuje globalni Z i navodi razlog. **Generate**, **Apply** i **Close** nalaze se u podnožju stranice; **Rename**, **Clear toolpath**, **Discard edits** i **Delete operation** nalaze se u njezinu izborniku za dodatne naredbe.

**Finish in this operation** (skupina Passes) reže slijed završne obrade nakon prolaza grube obrade. Kad je isključeno, operacija nema zapis o završnoj obradi. Kad je uključeno, početne su vrijednosti: **Finish allowance** (`A`) 0.25 mm (radijalni materijal povrh vrijednosti **Stock to leave** `S` koji skidaju prolazi završne obrade), **Finishing passes** (`N`) 1 (od 1 do 64) i **Spring passes** 0 (od 0 do 4).

- **Radijalni pojasevi:** pojas grube obrade reže na `S + A`, svaki prolaz završne obrade `i` (`1..=N`) reže na `S + A * ((N - i) / N)`, tako da posljednji prolaz završne obrade dolazi na `S`, a svaki ponovljeni prolaz ponavlja tu završnu putanju alata uz stijenku na `S`. Konačna vrijednost **Stock to leave** (`S`) ostaje na stijenci i na dnu. Na primjer, `S = 0` mm, `A = 0.30` mm, `N = 2` i `1` ponovljeni prolaz daju sljedeće dodatke za obradu po pojasevima: `0.30, 0.15, 0, 0` mm. Pojas grube obrade ostavlja `0.30` mm, prvi prolaz završne obrade (1) ostavlja `0.15` mm, drugi prolaz završne obrade (2) reže do `0` mm (`S`), a ponovljeni prolaz ponavlja tu putanju alata uz stijenku na `0` mm. Uz `S = 0.10` mm i isti `A`, `N` i ponovljeni prolaz svaki je pojas veći za `0.10` mm (`0.40, 0.25, 0.10, 0.10`) i ostaje `0.10` mm ostavljenog materijala; dodatak za obradu u završnoj obradi `A` materijal je između pojasa grube obrade i `S`, a ne konačni ostavljeni materijal.
- **Posmak završne obrade:** **Override finish feed** (skupina Tool), kada se uključi, kopira trenutačnu vrijednost **Feed** u **Finish feed** i zatim je zadržava neovisno o kasnijim izmjenama polja **Feed**; kada se isključi, prolazi završne obrade i ponovljeni prolazi ponovno nasljeđuju **Feed**. Zasebno zadana vrijednost ostaje u operaciji dok je slijed isključen.
- **Ulazni i izlazni pomaci, odmicanja i odbijanja:** svaki pojas ponovno koristi postavke ulaznih i izlaznih pomaka operacije i između radijalnih pojaseva odmiče alat na sigurnosnu ravninu. Vrijede postojeća ograničenja kompenzacije alata (G41/G42), a ako se neki kasniji pojas ne može čisto izrezati, operacija se odbija, a poruka je imenuje.
- **Kada koristiti zasebnu operaciju:** upotrijebite zasebnu operaciju grube i zasebnu operaciju završne obrade kada završna obrada treba drukčiji alat ili drukčiju strategiju ulaza alata, a za pražnjenje džepa upotrijebite zaseban prolaz završne obrade operacije **2D džep** umjesto ponavljanja putanje alata za pražnjenje površine. Apply šalje vrijednosti kroz istu izmjenu s mogućnošću poništavanja kao MCP, a neispravna se vrijednost odbija i poruka je imenuje.

Za postavljeni DXF profil svaki otvoreni lanac skice ima izbor **Centerline**, **Left** ili **Right** pod **Per-chain overrides**. Left i Right postavljaju središte alata na udaljenost od lanca jednaku jednom polumjeru glodala uvećanom za **Stock to leave**. Prvi primitiv tog lanca po redoslijedu uvoza određuje njegov smjer. Izravni entiteti prethode razloženim INSERT-ima; vlastite stavke bloka prethode ugniježđenim INSERT-ima. Zrcaljenje se primjenjuje prije ovog izbora. Primitivi različitih smjerova nemaju jedinstven nacrtani smjer, stoga provjerite prijavljene krajnje točke i pretpregled. Left i Right koriste taj smjer nakon naredbe **Reverse**; promjena postavke istosmjernog glodanja u operaciji mijenja smjer rezanja, a ne odabranu fizičku stranu. Centerline zadržava dosadašnje kretanje alata po samom lancu. Izričit izbor Left/Right ima za taj lanac prednost pred postavkom Side operacije. Zatvoreni lanci skice zadržavaju izbore Auto, Inside i Outside.

Ponovni odabir geometrije ili promjena izvora uklanja naslijeđene izbore Left/Right za lance koji više nisu odabrani; Undo vraća izvor zajedno s njegovim izborima. Stari neaktivni retci Inside/Outside ili Reverse nemaju učinka. Izričito zadan redak Left/Right mora imenovati odabrani otvoreni lanac; inače se odbija uz navođenje imena, i nakon otvaranja projekta. Ako se odabrani profil ne može pročitati, CamCraft zadržava njegove izbore i prijavljuje pogrešku čitanja umjesto da ih izbriše bez obavijesti.

MCP koristi istu postavku u `set_operation_geometry`: odabir `sketch_chain` može sadržavati `"side":"left"` ili `"side":"right"`, uz neobavezni `"reverse":true`. Za otvorenu središnju liniju izostavite `side` ili zadajte `null`. Za otvoreni lanac skice `list_features` vraća `drawn_start` i `drawn_end` u globalnim koordinatama. Odaberite Left/Right gledajući od `drawn_start` prema `drawn_end`, a zatim primijenite Reverse. Za zatvoreni lanac oba su polja null. Starija polja `start` i `end` zadržavaju svoj kanonski redoslijed za postojeće klijente i nepromijenjeno kretanje po središnjoj liniji bez zadane strane; ona ne označavaju smjer crtanja. Inside/Outside na otvorenom lancu i Left/Right na zatvorenom lancu odbijaju se uz navođenje imena lanca. Ovi izbori po lancu ne mijenjaju kontrole strane materijala pod **Boundaries** i ne primjenjuju se na 2D skošenje.

Lanac skice sa zadanom stranom koji dodiruje samog sebe, ponovno prolazi istim putem ili ima presavijen odmak odbija se uz navođenje imena lanca. Njegovo glavno kretanje, poniranje, ulazni i izlazni pomaci i njihova produljenja moraju na dubini rezanja biti udaljeni od odabranih zatvorenih stijenki i otvorenih stijenki sa zadanom stranom za polumjer glodala uvećan za **Stock to leave**. Dopušteno odstupanje od te udaljenosti pri okrznuću jednako je manjoj od ovih dviju vrijednosti: 0.01 mm ili polovici tog odmaka; stvarni dodir i dalje dovodi do odbijanja. Ulazni ili izlazni pomak koji presijeca drugi krak te stijenke odbija se čak i na poslovima samo s pripremkom. Putanje alata zatvorenih lanaca provjeravaju se i prema otvorenim stijenkama sa zadanom stranom, uključujući visinu vrha njihova izvora kada se ona prenese u rez. Poruka o odbijanju imenuje stijenku i lanac koji se reže ili navodi da je riječ o skupini kada se više zatvorenih petlji reže u jednom prolazu. Otvorene središnje linije bez zadane strane nisu stijenke i zadržavaju zatraženo kretanje, ali njihovi konačni rezovi također ne smiju zahvatiti stijenku sa zadanom stranom u istoj operaciji. Za namjerno križanje upotrijebite zasebnu operaciju po središnjoj liniji. Ako nema otvorenog lanca sa zadanom stranom, dosadašnje je ponašanje nepromijenjeno. Središnje linije bez zadane strane zadržavaju i dosadašnje poruke o odbijanju. Za to se kretanje odbijaju i mostići te odabiri točke početka i izlaza na izvoru. Dosadašnje provjere kompenzacije control/wear za otvorene lance i dalje vrijede; ulazni i izlazni pomaci, dubinske razine, ulazi alata i spojni pomaci zadržavaju dosadašnje ponašanje. Prije postprocesiranja pregledajte pretpregled i generiranu putanju alata.

Ove dodatne provjere stijenki koriste aproksimacije tetivama, a ne točnu udaljenost od krivulje. CL lukovi zahtijevaju visinu luka nad tetivom od 0.001 mm; uzorci DXF lanaca zahtijevaju 0.0001-0.0005 mm, ovisno o toleranciji operacije. Svaki postupak uzorkovanja ograničava luk na najviše 1024 segmenta. Kada se ta zatražena odstupanja postignu, stvarna zračnost može biti oko 0.0015 mm manja od rezultata dobivenog uzorkovanjem, i to povrh dopuštenog odstupanja pri okrznuću. Na vrlo velikom luku granice uzorkovanja mogu smanjiti točnost njegovih tetiva. Provjera tada zahtijeva veću zračnost, pa ova granica i dalje vrijedi. Vertikalni (XZ ili YZ) ulazni luk može biti odbijen neposredno iznad materijala, unutar dvostruke vrijednosti vlastite pogreške tetive. Ako tetive otvorenog lanca sa zadanom stranom previše odstupaju da bi se provjerilo njegovo vlastito kretanje, lanac se odbija uz navođenje imena. Podijelite tu krivulju na kraće lukove. Zatvoreni se lanac ne odbija samo zbog toga, nego tek kada mu se približi rez sa zadanom stranom.

Promjena uvezene geometrije, slojeva ili redoslijeda crtanja u izvornom crtežu čini operaciju s lancem Left/Right zastarjelom. To uključuje lance koje niste odabrali i promjene koje zadržavaju sve ID-ove lanaca. Ponovno je generirajte.

Uz **Do not touch** pretpregled i dalje prikazuje nazivno kretanje alata. Čita zaštićene stavke kako bi se uskladio s odlukom generiranja; Generate provjerava putanju alata u rezu koja preostaje nakon što je zaštićena područja odrežu. U stezanju s nagnutom nultočkom obratka pretpregled može prikazati kretanje koje Generate odbija.

| Grupa | Postavka | Zadano |
|---|---|---|
| Geometry | Strana | Auto (Inside, Outside); Auto iz odabranih prstenova može odrediti Inside i to javlja |
| Visine | Povrat alata (između prolaza) | vrh pripremka + 10 |
| Visine | Dubina reza | 5 |
| Visine | Dodatak na dnu | 0 |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Broj / širina / visina mostića | 0 / 5 / 1 |
| Prilaz / odmicanje alata (Lead in / Lead out) | Prilaz/odmicanje alata | Linear, duljina 8 (None, Arc, Tangential, Perpendicular) |
| Prilaz / odmicanje alata (Lead in / Lead out) | Ulaz alata | Plunge, polumjer zavojnice 1 |
| Točnost i izlaz | Tolerancija | 0.01 |

Mostić ne smije biti viši od reza. Kada su mostići uključeni, visina mostića veća od dubine reza (Top Z minus Bottom Z) odbija se uz navođenje razloga, na primjer "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", tako da se skok preko mostića nikada ne može podići iznad sigurnosne ravnine.

**Položaji mostića.** Prema zadanim postavkama mostići se ravnomjerno raspoređuju po svakom zatvorenom prstenu. Da biste svaki mostić postavili ondje gdje ga posao zahtijeva, navedite njegov položaj kao točku X/Y modela: na MCP-u `edit_operation` s `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (broj mostića mora biti jednak broju položaja); projektna datoteka čuva ih pod `picks.tabs`, a takva se datoteka sprema kao verzija 104, tako da je stariji CamCraft odbija umjesto da mostiće rasporedi ravnomjerno. Stranica Contour zasad prikazuje samo broj mostića. Svaki položaj pripada njemu najbližem zatvorenom prstenu – odaberite točku na stijenci ili pokraj nje, na udaljenosti od putanje alata glodala ne većoj od jednog i pol promjera alata plus dodatak za obradu – i ondje se centrira jedan mostić. Svaki prsten na koji bi broj mostića stavio mostiće – svaki prsten rezan ispod vrha mostića, a kod konturnog glodanja cijelog modela prstenovi svakog dubinskog pojasa – treba barem jedan položaj: prsten bez položaja mogao bi osloboditi svoj izradak, pa se konturno glodanje odbija, a lokacija u poruci o odbijanju označava taj prsten. Samo prsten na koji ne stane nijedan mostić ostaje cijeli ispod vrha mostića, kao i kada se zadaje broj mostića. Poruka o odbijanju navodi mostić po njegovu broju na popisu. Za mostić vrijedi isto pravilo kao za mostić zadan brojem: ispod vrha mostića ostaje neodrezana njegova širina plus promjer alata, i više ondje gdje kut ili ulazni ili izlazni pomak to zahtijeva da bi se očuvala širina, a mostić se nikada ne pomiče. Položaj na kojem se to pravilo ne može ispuniti odbija se uz navođenje razloga i ništa se ne reže: položaj izvan svih prstenova, dva mostića koja se preklapaju ili srastaju u jedan, mostić dulji od svog prstena, prsten koji se ne reže ispod vrha mostića, mostić u koji zarezuje drugi rez. Početna točka uz navedene položaje, nagnuto (3+2) konturno glodanje, izvor iz DXF skice, otvorene putanje i stavke **Do not touch** zasad dovode do odbijanja navedenih položaja; njihovo odabiranje u prozoru prikaza i popis na stranici Contour dolaze u sljedećoj fazi.

**Side Auto na odabranom prstenu** očitava izradak na razini samog prstena. Gleda neposredno ispod vrha i neposredno iznad dna raspona visina odabranih elemenata i provjerava na kojoj se strani nalazi materijal. Rub slijepog provrta stoga se reže iznutra, iako dno provrta gledano odozgo ispunjava konturu izratka. Ako se te dvije razine ne slažu ili je materijal na obje strane, Auto odbija uz navođenje razloga: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Tada sami postavite Side. Ako ni na jednoj razini nema materijala ni s jedne strane (izradak modeliran samo kao ploha, bez volumena), odlučuje kontura izratka.

Odabrani prsten čija odabrana strana na svakoj razini zadire u izradak također se odbija, umjesto da se reže samo gornja ravnina u zraku. Na primjer, Outside na stijenci rupe: poruka navodi prsten, vrh izratka i rješenje: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Konturno glodanje (Contour) cijelog modela nije promijenjeno. Ondje gdje konturno glodanje cijelog modela ostavi neodrezan materijal pripremka između prijelaza dvaju obrisa, napomena navodi mjesto i visinu ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Putanja alata je ista; uklonite taj materijal obradom džepa ili provjerite može li stijenka ostati stajati.

Otvorena putanja odabrana na izratku reže se na strani na kojoj je zrak, s odmakom jednakim polumjeru alata plus dodatak za obradu. Za putanju odabranu na pripremku odmak se umjesto toga bira postavkom **Side**: Inside ide prema pripremku, a Outside od njega. Auto ide od izratka; za to mu treba izradak kod kojeg je na svakoj razini jasno na kojoj je strani. Nejednoznačna strana se odbija. Prije postprocesiranja pregledajte generiranu putanju alata. CamCraft odbija otvorenu putanju kod koje se strana sa zrakom mijenja ili čiji odmak zarezuje izradak koji se zadržava. Putanja s izvorom na izratku uz koju nema materijala izratka zadržava vođenje po središnjici i to se navodi u napomenama o putanji alata.

Na **Passes** uključite **Arc turns at corners** za zaobljenje kutova koji skreću prema zraku. Kutovi koji skreću prema izratku ostaju oštri, a napomene o putanji alata navode koji su to. **Arc radius = tool radius** je automatska postavka. Isključite je da biste unijeli **Arc radius**.

Unutarnji ulaz **Ramp** spušta se duž prilaza i prstena pod kutom ulaza. Ako kut ulaza nije zadan, iznosi 3 stupnja, neovisno o kutu spojnog pomaka. Ako za tu rampu nema dovoljno mjesta, putanja alata javlja zamjenu i koristi posmak poniranja. Pročitajte generirane napomene o ulazu.

Kod vanjskog konturnog glodanja **Ramp** se također spušta duž prilaza i prstena na svaku razinu. **Helix** koristi istu rampu, a ne orbitiranje po zavojnici; napomena o putanji alata jednom objašnjava tu zamjenu. Zadani **Plunge** nije promijenjen. Ondje gdje na toj razini stoje mostići ili su prilaz i prsten prekratki za kut rampe, putanja alata umjesto toga koristi poniranje uz okrznuće na prilazu i navodi razlog. Pregledajte te napomene i generirano spuštanje. To ne jamči rampu između svih prstenova na istoj dubini.

Ulaz **Arc** kod vanjskog konturnog glodanja spušta se pokraj stijenke, po luku koji završava u smjeru prvog reza. Brzi hod zaustavlja se na visini **Plunge height** iznad vrha pripremka (zadano 2 mm), kao i kod ostalih ulaza. Alat se zatim posmakom poniranja spušta do početka luka. Cijeli se luk izvodi radnim posmakom, uključujući i njegov strmi prvi dio. Da biste usporili luk, postavite **Entry feeds > Ramp / helix / arc feed**.

Rampa preko zakrivljenog ili lučnog prilaza ostaje u zraku prilaza kada se spuštanje ondje može izvesti, a na prstenu se izvodi samo kada je prilaz prazan ili prekratak. Lučni dijelovi rampe zapisuju se kao zavojni lukovi s tolerancijom operacije, a ne kao mnogo kratkih ravnih tetiva; kut rampe vrijedi u oba slučaja. To zamjenjuje raniju rampu koja se nastavljala na samu stijenku.

Uz kompenzaciju u upravljačkoj jedinici ili kompenzaciju trošenja (**In control (G41/G42)** ili **Wear (G41/G42)** pod **Accuracy and output > Cutter compensation > Compensation**), ulazi Ramp i Helix (**Entry > Type**) ili prijelazi između razina (**Linking > Level to level**) odbijaju se uz navođenje razloga (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Budući da se rampa spušta duž prilaza i prstena prije nego što se G41/G42 aktivira, registar polumjera glodala ili trošenja u upravljačkoj jedinici ne primjenjuje se na to spuštanje, pa bi ono moglo zarezati u gotovu stijenku. Upotrijebite ulaz i prijelaz **Plunge** ili **Arc** ili prijeđite na kompenzaciju **In computer**; nemojte uklanjati provjeru kompenzacije da biste dobili putanju alata.

**Kompenzacija u upravljačkoj jedinici i kompenzacija trošenja na otvorenoj konturi.** **In control** i **Wear** rade i na otvorenoj konturi kojoj je poznata strana materijala: na lancu skice postavljenom na Left ili Right, na otvorenoj granici obrade s postavkom Inside ili Outside i na otvorenoj putanji po rubovima odabranoj na izratku uz koju se nalazi materijal. Otvorena središnjica nema stijenku od koje bi se radio odmak i dalje se odbija uz navođenje razloga: lanac skice bez zadane strane, otvorena granica obrade na svojoj središnjici (containment On) ili putanja uz koju nema materijala izratka. Za njih odaberite **In computer**. G41/G42 aktivira se na ulazu, a G40 poništava na izlazu, pa prilazima i odlazima treba mjesta: prilaz i odlaz Perpendicular ili Linear dugi barem koliko je polumjer alata ili, uz prilaz i odlaz Arc ili Tangential, produžeci **Before lead-in** i **After lead-out** (**Lead in / Lead out > Extensions**), svaki dug barem koliko je polumjer alata. Prilaz ili odlaz Linear produžuje se kroz zrak izvan otvorenih krajeva, pa se u uski otvoreni utor i dalje može ući i iz njega izaći usporednim trakama. Mostići, zaobljenja u kutovima, **Overlap past the start**, spojni pomaci bez podizanja alata, ulazi Ramp i Helix i nagnuta (3+2) stezanja i dalje se odbijaju uz kompenzaciju u upravljačkoj jedinici ili kompenzaciju trošenja, kao i odsijecanje zbog **Do not touch** te unutarnji kut ili luk pretijesan za glodalo u načinu kompenzacije u upravljačkoj jedinici.

<div class="guide-pair">

![Putanja alata za 2D konturno glodanje bez prilaza, s izravnim poniranjem na kut obratka](../../../images/guide/op-2d-lead-before.png) *Prije: Lead postavljen na None uranja izravno na konturu.*

![Putanja alata za 2D konturno glodanje s lučnim prilazom od šest milimetara koji tangencijalno zakrivljuje u stijenku](../../../images/guide/op-2d-lead-after.png) *Poslije: lučni prilaz ulazi tangencijalno iz slobodnog pripremka.*

</div>

**Česta odbijanja:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (provrt je uži od alata – prebacite Side na Outside ili odaberite manji alat); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (procjep na (x, y) ne može se rezati jer je uži od promjera alata); "a Contour's open boundary must be an open chain" (otvorena granica obrade za konturno glodanje mora biti otvoreni lanac); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (ta kompenzacija ne radi s tom vrstom ulaza ili prijelaza između razina).

2D konturno glodanje prihvaća plohe i rubove **Do not touch** (grupa Geometry, **Boundaries**). Cijeli alat ne dodiruje ih pri rezovima, prilaznim i izlaznim pomacima, spojnim pomacima i poniranjima. Rez koji ih ne može izbjeći odbija se uz poruku koja ga imenuje.

**Završni slijed.** Kada je uključeno **Finish in this operation** (grupa Passes), konturno glodanje reže završni slijed na odabranim zatvorenim prstenima, na odabranim otvorenim dionicama te na izvorima cijelog modela i pripremka. Pojas grube obrade reže uz dodatak za obradu uvećan za **Finish allowance**. Prolazi završne obrade zatim u jednakim koracima smanjuju preostali materijal do dodatka za obradu, a svaki ponovljeni završni prolaz reže na dodatku za obradu. Na dnu u svakom pojasu ostaje dodatak za obradu. Pojas grube obrade reže s posmakom **Feed**; pojasi završne obrade i ponovljenih prolaza režu s posmakom **Finish feed**, ili s posmakom Feed ako nije zadana druga vrijednost, a posmaci prilaza i izlaza slijede posmak svojeg pojasa. Svaki se pojas planira iznova, sa svojim prilazima i izlazima te razinama dubine, a alat se između pojasa podiže na sigurnosnu ravninu. Jedan se radijalni pojas izreže u potpunosti, sa svim svojim prstenima, dionicama i razinama dubine, prije nego što počne sljedeći pojas. Pojas koji se ne može izrezati dovodi do odbijanja operacije, uz poruku koja imenuje operaciju te navodi pojas i njegovu udaljenost od stijenke, na primjer `rough band 1 of 2 at 6.0000 mm from the wall`.

Jedan popis odabira može sadržavati zatvorene prstene zajedno s otvorenim dionicama. Svaki radijalni pojas tada najprije reže svoje prstene, a zatim svoje dionice, i alat se između njih podiže na sigurnosnu ravninu. Mostići, stavke **Do not touch**, kompenzacija Control ili Wear, nagib 3+2 i DXF skica kao izvor odbijaju se uz završni slijed, uz poruku koja ih imenuje, i ne režu se kao jedan prolaz.

**Početna točka na otvorenoj dionici.** Početna točka koju odaberete na otvorenoj dionici izratka ili pripremka uzima se na onom kraju dionice na kojem rez počinje. Točka je točka dionice, a ne putanje alata. Odabir na drugom kraju, uzduž dionice ili na početku koji bi mogao pripadati dvama krajevima odbija se uz poruku koja ga imenuje, a u poruci o odbijanju navodi se kraj koji treba odabrati.

**Nečitljivi izradci se odbijaju.** Konturno glodanje više ne prijavljuje rez, ni "the part is solid below it" (izradak je ispod toga pun), kada se presjek izratka na nekoj dubini ne može očitati. Putanje alata za cijeli model, za izradak, za izbjegavanje i za odabranu geometriju odbijaju se uz poruku koja izričito navodi da se presjek ne može očitati (na primjer, otvorena ljuska ili ljuska koja nije mnogostrukost). Vanjska kontura koja se normalizacijom svede na ništa više se ne tumači kao slobodan prostor. Popravite ili ponovno uvezite model, a zatim ponovno generirajte.

**Alati koji ne režu središtem.** Alat koji ne reže središtem uranja na prilazu, ili s razine na razinu, samo ondje gdje je cijeli njegov krug izvan pripremka deklariranog za stezanje. CamCraft to dokazuje prema konzervativnom omotaču pripremka, proširenom za pogrešku mreže pripremka (kod okrugle šipke uključena je stvarna kružnica između tetiva mreže). Bez deklariranog pripremka, ili ondje gdje se krug preklapa s omotačem, uranjanje se odbija uz poruku koja ga imenuje, a tako se odbija i pripremak čija je točnost mreže nepoznata.

**Visina početka posmaka.** Grupu **Feed start** na kartici Lead in / Lead out, gdje poniranje prelazi iz brzog hoda na posmak, čitaju samo 2D konturno glodanje i 2D džep. Svaka druga vrsta operacije odbija zadanu visinu uz poruku koja to imenuje (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** ostaje prihvaćen kod svake vrste. Projekt koji je ranije izdanje spremilo sa zadanom visinom na drugoj vrsti operacije otvara se s visinom očitanom kao Auto i s napomenom pri učitavanju koja imenuje operaciju.

## 2D džep

<!-- catalog:examples:start -->
**Primjeri**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Pogled odozgo na prolaze koji čiste unutrašnjost džepa.](../../../operation-paths.svg#Pocket)

**Namjena:** čišćenje unutrašnjosti zatvorenog područja do dna, pri čemu otoci ostaju stajati. **Detect pockets / slots** na stranici Model pronalazi džepove i stvara po jedan za svaki redak.

**Odabir:** ploha dna ili zatvoreni lanac rubova; otvoreni lanac odbija se kao uključna ili isključna granica obrade.

Na DXF profilu odaberite zatvorene lance ili sloj profila. Lanac unutar drugog odabranog lanca istog profila jest otok. Lanci različitih profila nikada ne tvore otoke jedni u drugima. Odabrana petlja jednog profila koja okružuje otok drugog profila čisti i taj otok. Otvoreni lanci i lanci koji se djelomično preklapaju odbijaju se pri odabiru, uz poruku koja ih imenuje. Džep na DXF lancima ne prihvaća nagib. Uklonite nagib. Visine zadajte prema pripremku jer DXF profil nema visine modela. 2D Adaptive i 2D Offset prihvaćaju iste odabire.

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Strategija | Auto (Zigzag, Waterline, Offset rings); Auto uzima Waterline za okruglu konturu, a inače Zigzag |
| Prolazi | Bočni pomak | 3 |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Optimal load (% od D) | približno 14.6 (koristi ga Offset rings) |
| Prolazi | Prolaz počinje na | Auto (Inside, Outside); koriste ga Waterline i Offset rings |
| Visine | Dubina reza | 5 |
| Visine | Dodatak na dnu | 0 |
| Prilaz / odmicanje alata (Lead in / Lead out) | Ulaz alata | Helix, polumjer 1 (Plunge, Ramp, Arc) |

**Korak premalen za postprocesiranje.** Razmak prolaza (bočni pomak ili korak koji daje **Optimal load**) mora biti najmanje 0.001 mm, što je najmanji korak koji postprocesirana koordinata može prikazati. Manji bi korak dao pomake koji se zaokružuju na istu riječ, pa se odbija uz poruku koja ga imenuje, prije nego što se izgradi ikakva geometrija ("stepover ... mm is below the 0.001 mm posting lattice" ili "optimal-load step ...").

**Kosi ulaz bez zadanog kuta.** Ulaz **Ramp** bez zadanog kuta spušta se pod 3 stupnja uzduž prvog reza, nikada strmije. Gdje za takav kosi ulaz nema mjesta, zamjenjuje ga zavojnica, a napomena uz putanju alata to navodi. Gdje nema mjesta ni za zavojnicu, operacija se odbija uz poruku koja to imenuje ("entry refused: no ramp at the default ramp angle and no helix fits"); pokušajte s manjim polumjerom zavojnice ili drugim ulazom. Ulaz nikada ne ponire u puni pripremak umjesto kosog ulaza.

![Odabrana operacija 2D džep s pločom parametara Passes i putanjom alata za džep na više razina u prikazu](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Cik-cak putanja alata za 2D džep sa širokim bočnim pomakom od četiri i pol milimetra, s grubim razmakom prolaza](../../../images/guide/op-2d-stepover-before.png) *Prije: veći bočni pomak (4.5 mm) više razmiče prolaze.*

![Cik-cak putanja alata za 2D džep s finim bočnim pomakom od jednog i osam desetina milimetra, s gustim prolazima po dnu](../../../images/guide/op-2d-stepover-after.png) *Poslije: manji bočni pomak (1.8 mm) gusto slaže prolaze po dnu.*

</div>

<div class="guide-pair">

![Waterline putanja alata za 2D džep s izravnim okomitim poniranjem ravno u dno džepa](../../../images/guide/op-2d-entry-before.png) *Prije: ulaz Plunge uranja ravno po osi Z.*

![Waterline putanja alata za 2D džep sa zavojnim ulazom po spirali koji se postupno spušta na svaku dubinu džepa](../../../images/guide/op-2d-entry-after.png) *Poslije: ulaz Helix spušta se po spirali uzduž programiranog polumjera.*

</div>

**Pass starts at** (kartica Passes) određuje gdje počinje svaka razina prstena. To je ista opcija kao u operaciji 2D Offset:

- **Auto** reže prstene od sredine područja prema van. Kada područje ima otok, a vanjski rub područja sa svih strana leži izvan pripremka, Auto počinje na vanjskom rubu, kao i **Outside**. Tada prolazni rez ne odvaja traku pripremka između otoka i ruba pripremka.
- **Outside** počinje na vanjskom rubu područja i napreduje prema unutra. Uz granicu obrade Outside vanjski je rub rub pripremka.
- **Inside** počinje na stijenci otoka ili izratka i napreduje prema van.

Samo strategije s prstenima (Waterline, Offset rings) imaju redoslijed prstena. Kod prolaza u prstenima oko izratka, spojni pomak između prstena koji ne može ostati na dubini podiže se na ravninu **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** podiže alat na sigurnu visinu, a **Retract plane** ili **Keep down** podiže ga na ravninu povrata, pri čemu je ravnina navedena u skupnoj napomeni o podizanju. Odabir **Helix**, **Ramp** ili **Plunge** uz **Inside** ili **Outside** na strategiji Waterline ili Offset rings zadržava taj ulaz i daje jedno savjetodavno upozorenje (`entry_not_recommended`) koje preporučuje **Arc**. Redovi strategije Zigzag i obrada ostataka materijala zadržavaju vlastiti redoslijed i svoje dosadašnje spojne pomake. Kada na njima postavite Inside ili Outside, napomene uz putanju alata navode da se ta opcija ne koristi.

**Do not touch** primjenjuje se i na 2D džep, uključujući obradu ostataka materijala. Na **Geometry > Boundary > Boundaries** odaberite **Pick protected** i odaberite plohe modela ili lance rubova. Odaberite **Done**, postavite **Clearance** i odaberite **Apply**. Zabranjena zona štiti rezni dio sa zubima, dršku i držač alata pri rezovima, ulazima, spojnim pomacima bez podizanja, spojnim pomacima brzim hodom i završnom podizanju na sigurnu visinu. Clearance dodaje odmak na **Stock to leave**. Rez za koji nema sigurnog prostora odbija se uz poruku koja ga imenuje; pregledajte preostali materijal oko zaštićenih stavki. MCP alat `set_operation_do_not_touch` postavlja istu zaštitu.

Planirano rasterećenje kuta do kojeg nijedan prolaz ne može doći nije izvršen rez. Napomene uz operaciju navode o kojem je kutu granice obrade riječ: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Svaki propušteni kut navodi se jednom, čak i kada se ponavlja na više razina. Materijal ostaje u tom kutu. Pregledajte putanju alata i po potrebi promijenite alat, granicu obrade ili odabir rasterećenja; prije postprocesiranja ponovno generirajte i provjerite.

**Entry positions (pre-drilled)** (kartica Lead in / Lead out): tekst koji se prikazuje kada pokazivač zadržite na prekidaču kaže da alat ponire ravno niz prethodno izbušenu rupu iz ranije operacije bušenja u ovom stezanju kada ta rupa daje alatu slobodan prolaz do te razine; ostale razine zadržavaju način Entry iznad njega.

**Upozorenje pri uređivanju da alat ne stane:** kada alat operacije 2D Pocket nema nijedan položaj unutar točnog područja koje će Generate rezati (nakon oduzimanja polumjera alata i **Stock to leave**), CamCraft upozorava već pri uređivanju umjesto da čeka odbijanje pri generiranju. Isti savjet pojavljuje se na kartici **Geometry** operacije u aplikaciji te kao polje `warning` najviše razine u MCP odgovorima na `add_operation`, `edit_operation`, `set_tool` i `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Izmjena i dalje uspijeva i može se poništiti. Upozorenje se ne prikazuje kada alat stane (na primjer uz granicu obrade **Outside**, pri kojoj rez kreće iz praznog prostora izvan materijala), kada je uključena obrada ostataka materijala ili kada se područje za generator ne može izraditi pri uređivanju (primjerice kod nagnutog 3+2 koordinatnog okvira, zakrenutog WCS-a ili konture iz skice), tako da gruba procjena nikada ne izaziva upozorenje za ispravan džep.

**Česta odbijanja:** "pocket is narrower than the tool" (džep je uži od alata; za pojas oko dijela čiji je izvor pripremak, poruka o odbijanju navodi pojas pripremka, promjer alata, dodatak za obradu po stijenci i, kod pravokutnog pojasa, najmanju širinu stranice te predlaže manji alat, veći dodatak pripremka oko dijela ili 2D Contour); "stepover leaves bands the tool cannot reach" (bočni pomak ostavlja pojaseve koje alat ne može doseći); odabir koji "projects to a line from above and bounds no area" (gledano odozgo projicira se u liniju i ne omeđuje nikakvu površinu).

Pocket, 2D Adaptive i 2D Offset mogu kao stijenke pojasa koristiti i dva otvorena brida dijela. Kontura pripremka zatvara njegove krajeve. Obje stijenke moraju biti vodoravne na istoj visini i pružati se jedna uz drugu bez križanja. **Extend past** produljuje otvorene krajeve pojasa duž stijenki, bez njegova proširivanja. Uz produljenje nula središte alata staje za jedan polumjer unutar ruba pripremka; uz produljenje od najmanje jednog polumjera alat prelazi preko tog ruba. Kombinirani odabiri otvorenih i zatvorenih elemenata, dvosmisleni pojasevi i granica obrade alata On ili Outside odbijaju se.

Slijepi utor u obliku slova U može koristiti plohu svojeg dna ili sva tri gornja brida. Dvije bočne stijenke i zatvoreni kraj definiraju utor; kontura pripremka zatvara njegov otvoreni ulaz. **Extend past** otvara taj ulaz preko ruba pripremka. Odbija se stijenka koja nedostaje, stijenke nejednakih visina ili dvosmislen ulaz.

**Arc turns at corners and links** izvodi zaobljenje kutova u operacijama iz skupine Pocket. Njegova neobavezna postavka **Arc radius**, ako nije navedena, jednaka je polumjeru alata. Navedeni polumjer mora biti najmanje 0.01 mm i ne veći od polumjera alata. Napomene uz putanju alata navode materijal koji zbog zaobljenja ostaje u kutovima. Metoda Trochoidal u Adaptive odbija ovu opciju jer njezine petlje već osiguravaju lučno gibanje.

**Rest machining** na **Passes** omogućuje da manji alat izreže ono što je ostalo nakon prethodne grube obrade. Uključite tu opciju, odaberite **Rest stock from > Previous operations**, a zatim **Apply**. CamCraft na svakoj dubini rezanja očitava pripremak koji su ostavile prethodne operacije ovog stezanja; pritom skriva unesene dimenzije prethodnog alata. **Rest allowance** proširuje područje ostatka materijala tako da se preklapa s prethodnim rezom. Na primjer, grubo obradite džep glodalom od 12 mm, a zatim iza te operacije dodajte Pocket od 6 mm kako biste očistili preostale kutove. Generirajte program po redoslijedu. Ako prethodne operacije na tim dubinama nisu ništa uklonile, reže se cijeli džep; ako ne ostaje ništa, generiranje javlja "no rest material" (nema ostatka materijala).

Obrada ostataka materijala podržava Waterline, Offset rings i Zigzag; Auto koristi Waterline. Stara strategija Pocket Adaptive odbija se. Prethodne putanje alata koje nedostaju ili su zastarjele odbijaju se uz poruku: "generate the program in order" (generirajte program po redoslijedu) ili "regenerate the program in order" (ponovno generirajte program po redoslijedu). Ranija isključena operacija sa zabilježenim rezom također uzrokuje odbijanje; ponovno je uključite ili odaberite **Entered tool**, koji se oslanja na dimenzije koje unesete umjesto da očitava prethodne rezove. Obrada ostataka prema prethodnim operacijama odbija se na nagnutoj operaciji Pocket; uklonite nagib ili upotrijebite Entered tool. Ulaz kroz prethodno izbušenu rupu i obrada ostataka materijala ne mogu se kombinirati; isključite jedno od toga.

**Rupa kroz dno nije otok.** Preko rupe koja se otvara kroz odabrano dno džepa reže se; ona ne ostaje stajati kao otok: cilindrično upuštenje iznad prolazne rupe obrađuje se kao džep alatom koji stane u upuštenje, a u utoru s rupama kroz dno ne ostaju rebra preko njega. **Detect pockets / slots** (i MCP alat `detect_pockets`) kao otoke broje samo one unutarnje prstene kod kojih materijal stoji iznad dna, a ostale navode kao `holes`.

**Otvoreni džep reže se preko svojeg otvorenog brida.** 2D Pocket na odabranom dnu prelazi svaki otvoreni brid iza kojeg nema materijala dijela: središte alata ide preko brida za polovicu polumjera alata, pa ga glodalo prelazi za jedan i pol polumjer i ne ostavlja tanki sloj duž brida ni materijal u kutovima gdje se stijenka spaja s njim. **Stock to leave** primjenjuje se samo na stijenke, ne na otvoreni brid. Zatvoreni džep ostaje nepromijenjen, kao i područje koje ste sami nacrtali pomoću **Boundaries**. Otvoreni zarez koji je malo širi od alata se reže; zarez uži od alata odbija se uz poruku koja ga imenuje (kao i otvoreno odabrano dno s oštrim unutarnjim kutom manjim od približno 84 stupnja). 3D Pocket primjenjuje isto pravilo na svoje odabrane plohe.

<a id="pre-drilled-entry"></a>

### Ulaz kroz prethodno izbušenu rupu

Kada je uključeno **Entry positions (pre-drilled)**, operacije 2D Pocket, 2D Adaptive, 3D Pocket i Slot poniru ravno niz rupu koju je izradila operacija bušenja Drill ispred njih u istom stezanju. Svaka druga vrsta operacije odbija taj prekidač uz poruku koja ga imenuje. Rupa se koristi samo ako je potvrđeno sljedeće:

- izbušena rupa sa svake je strane veća od promjera alata za najmanje 0.1 mm;
- pripremak koji ostaje nakon prethodnog dijela programa otvoren je ispod kruga alata, sve do razine na koju se ulazi;
- stožac vrha svrdla računa se samo ondje gdje je širi od kruga alata.

Nepotvrđena rupa nikada se ne smatra praznim prostorom. Ako nijedna rupa nije potvrđena (nema prethodne operacije Drill, svrdlo je preusko, rupa staje iznad razine, alat ne reže preko središta, 3+2 položaj), ostaje metoda Entry koju ste odabrali, a napomena uz putanju alata navodi razlog.

- **2D Pocket:** koristi se potvrđena rupa iz koje rez može krenuti dalje; svaka razina ponire niz nju.
- **Slot:** prolaz duž utora dijeli se u točki najbližoj rupi: završni dio reže se prema naprijed, a zatim se, nakon novog ulaza niz rupu, početni dio reže unatrag. Utor sa zaobljenim dnom (**Floor radius** veći od 0) još ne očitava rupe i to javlja porukom koja ga imenuje.
- **2D Adaptive:** plan Spiral (spirala) širi se iz rupe, pri čemu krug alata čini njegov početni provrt, a svaka razina ponire niz nju bez zavojnice i bez rampe. Za to su potrebni rupa za koju je potvrđeno da je otvorena do posljednje razine rezanja, njezino središte najmanje 0.05 mm unutar područja središta alata, alat koji reže preko središta i **Pass starts at** postavljen na Auto. Obrada ostataka materijala, metoda Trochoidal i stavke **Do not touch** još ne očitavaju rupe, i svaka od njih to navodi u napomeni.
- **3D Pocket:** na običnom slijedu razina svaka razina ponire niz rupu koja je otvorena do ravnine te razine, čije središte leži unutar područja središta alata na toj razini i iz koje jedna tetiva unutar tog područja doseže plan bez križanja planiranog prolaza. **Pass starts at** Inside ili Outside, kao i razine koje obrađuje HSM plan, zadržavaju vlastiti ulaz.

**Ručno upisana točka ulaza (2D Pocket).** Rupa koju nije izradila nijedna operacija Drill može se zadati ručno, putem MCP `edit_operation` s `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` i `hole_exists`). Točka se prihvaća samo uz izričit odabir `hole_exists: true`, kojim se potvrđuje da rupa stvarno postoji, i samo na operaciji 2D Pocket s uključenim ulazom kroz prethodno izbušenu rupu. Bez tog odabira, na drugoj vrsti operacije ili s neupotrebljivim brojem, odbija se uz poruku koja je imenuje. Pri generiranju točka se odbija, uz navođenje brojčanih vrijednosti, kada je promjer manji od promjera alata uvećanog za 0.1 mm sa svake strane, kada joj središte leži izvan područja koje džep reže, kada je `bottom_z` iznad najdubljeg reza, kada je džep u 3+2 položaju ili kada njezin stupac poniranja ulazi u zaštićeno područje **Do not touch**. Točka koja prođe provjeru pridružuje se rupama prethodnih operacija Drill; putanja alata ima jednu napomenu koja imenuje točku i navodi da ona počiva na vašem odabiru, jer je nijedna operacija ne potvrđuje. Uređivanjem točke putanja alata postaje zastarjela.

## 2D Adaptive

<!-- catalog:examples:start -->
**Primjeri**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Pogled odozgo na petljaste prolaze u džepu s malim radijalnim zahvatom.](../../../operation-paths.svg#Adaptive2D)

**Namjena:** gruba obrada džepa uz stalno bočno opterećenje alata, tako da alat može raditi dublje i brže nego što to dopušta fiksni bočni pomak. Odaberite je umjesto Pocket za tvrde materijale ili duboku grubu obradu; to je isti mehanizam kao Pocket, s razmakom koji određuje opterećenje.

**Odabiri:** kao kod Pocket. Na DXF profilu vrijede odabiri i odbijanja operacije 2D Pocket.

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Optimal load (% od D) | približno 14.6 |
| Prolazi | Dodatak za obradu | 0 |
| Visine | Dubina reza | 5 |
| Prilaz / odmicanje alata (Lead in / Lead out) | Ulaz alata | Helix, polumjer 1 |

Adaptive i Offset rings razmiču svoje prolaze prema **Optimal load** x promjer alata, a ne prema bočnom pomaku. MCP ili skriptni poziv koji navodi `stepover` za 2D Adaptive, ili za 2D ili 3D Pocket s Adaptive ili Offset rings, odbija se uz poruku koja ga imenuje: postavite `optimal_load` (bočni pomak / promjer alata, najviše 0.5) i izostavite `stepover`. Bočni pomak koji je pohranio neki raniji poziv ne odbija se.

Ulaz alata po zavojnici drži se dovoljno plitkim da prvi krug nakon njega ostane unutar granice opterećenja koju koristi planer. Strmiji korak zavojnice zadržava se na toj granici, a putanja alata to javlja ("adaptive: helix pitch held at ... mm"). Kada granica zahtijeva više zavoja nego što se kod zavojnice može postprocesirati, džep se odbija, a poruka ga imenuje; upotrijebite ulaz po rampi ili ulaz poniranjem, ili dublju razinu.

Trohoidni prolazi čišćenja (Trochoidal) u operacijama 2D i 3D Adaptive provjeravaju se prema granici zahvata. Ako prolaz čišćenja zahvaća više od te granice, taj se prolaz sam izvodi u više koraka po dubini, a putanja alata prikazuje imenovano savjetodavno upozorenje.

Kada je uključeno **Entry positions (pre-drilled)**, plan spirale (Spiral) može započeti u dokazanoj izbušenoj rupi iz ranije operacije Drill (bušenje) u istom stezanju; pogledajte [Ulaz alata kroz prethodno izbušenu rupu](#pre-drilled-entry).

**Method** bira spiralu (Spiral) ili trohoidnu metodu (Trochoidal). Trochoidal slijedi središnje staze džepa, uključujući paralelne ogranke oko otoka, a zatim čisti kutove. Uz **Method = Trochoidal** pojavljuju se ove dodatne postavke:

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Najveći zahvat | 90 stupnjeva; korak naprijed smanjuje se kako bi se održala ta granica |
| Prolazi | Širina petlje | Sav raspoloživi prostor; po želji ograničite pojas koji prelaze središta petlji |
| Prolazi | Povratak | Auto: mikroodizanje od 0.3 mm ako sigurnosna visina to dopušta, inače Retract |
| Prolazi | Visina mikroodizanja | 0.3 mm kada je odabran Microlift |
| Posmaci | Posmak povratka | Posmak rezanja; po želji zadajte drugi posmak |

Najveći zahvat mora biti veći od 0 i najviše 180 stupnjeva. Zadana širina petlje mora biti pozitivna; raspoloživi kanal ograničava njezinu stvarnu širinu. Mikroodizanje iznad sigurnosne visine odbija se. Odaberite Retract kada se povratak mora podići više. Ove se postavke ne primjenjuju na spiralu (Spiral).

**Pass starts at** (kartica Passes) određuje gdje počinje svaka razina. To je ista opcija kao u operaciji 2D Offset:

- **Auto** je plan koji je 2D Adaptive oduvijek rezao.
- **Outside** počinje na vanjskom rubu područja i napreduje prema unutra. Gdje područje seže preko ruba pripremka i ima mjesta za ulaz alata u zraku, adaptivni plan reže pojas od slobodnog prostora prema unutra i završava na stijenci izratka. Gdje toga nema (na primjer kod granice obrade Outside koja staje tamo gdje alat dodiruje pripremak, ili kod zatvorenog džepa), prstenovi Offset režu područje od njegova vanjskog ruba prema unutra, a napomene operacije to navode.
- **Inside** počinje u sredini džepa bez otoka i širi se prema van do njegove stijenke (adaptivni plan). Područje u kojem se nalaze otoci ili izradak reže se prstenovima Offset od stijenke otoka ili izratka prema van, a napomene to navode.

Metoda Trochoidal nema redoslijed prstenova: ona odbija Inside i Outside.

**Do not touch** (kartica Geometry, **Boundaries**): kao u operaciji 2D Offset, uz obje metode. 2D Adaptive planira jedno područje za sve razine, pa njegovo zabranjeno područje pokriva svaku razinu od dna do sigurnosne visine. Uz zaštićeni element koji je niži od vrha reza ostavlja više materijala nego 2D Offset, koji zabranjeno područje određuje razinu po razinu.

**Česta odbijanja:** kao kod operacije džepa (Pocket). Uz **Method = Trochoidal**, i **Pass starts at** koji nije Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Pogled odozgo na koncentrične prolaze s odmakom unutar džepa.](../../../operation-paths.svg#Offset2D)

**Namjena:** gruba obrada džepa u koncentričnim prstenovima od granice obrade prema unutra uz stalni bočni pomak. Odaberite je umjesto operacije Adaptive kada se želi ravnomjeran raspored odmaknutih prolaza, a ne stalno opterećenje.

**Odabiri:** kao kod operacije džepa (Pocket). **Postavke:** Stepover 3, Stepdown 5, Stock to leave 0, Entry Helix polumjera 1.

Na DXF profilu 2D Offset prihvaća iste odabire kao operacija džepa 2D Pocket.

**Poznati problem u 0.26.0:** **Inside** i **Outside** u operaciji 2D Offset mogu proizvesti kose linearne rezove i odizanja umjesto predviđenih ravnih prstenova po razinama. Pregledajte te putanje alata prije postprocesiranja; upotrijebite **Auto** ako to utječe na posao. Ova napomena o izdanju vrijedi dok ne bude isporučena verzija s ispravcima.

**Pass starts at** (kartica Passes) određuje gdje počinje svaka razina:

- **Auto** reže prstenove zatvorenog džepa od sredine područja prema van. To je redoslijed kojim je 2D Offset oduvijek rezao. Oko izratka **Auto** odabire Inside ili Outside (vidi dolje).
- **Outside** počinje na vanjskom rubu područja i napreduje prema unutra. Svaki je prsten za jedan bočni pomak unutar prethodnog prstena. Stijenka izratka dolazi posljednja. Uz granicu obrade Outside vanjski je rub zapravo rub pripremka: svaka razina počinje izvan pripremka i završava na stijenci izratka. Upotrijebite to kako biste spriječili utore pune širine u pripremku.
- **Inside** počinje na stijenci izratka ili otoka i napreduje prema van. Svaki prsten prati stijenke, a vanjski rub dolazi posljednji.
- Gdje se prstenovi odmaka dvaju režnjeva spajaju, prstenovi na mjestu spajanja više ne režu prolaz pune širine.
- Neki rezovi i dalje zahvaćaju punu širinu alata. Putanja alata tada prikazuje upozorenje **Pass start** koje imenuje slučaj:
  - **Outside** na zatvorenom džepu: prvi prsten ide uz stijenku džepa.
  - **Inside** uz granicu obrade Outside: prvi prsten ide uz stijenku izratka.
  - **Inside** oko otoka: prvi prsten ide uz stijenku otoka.
  - Mjesto uže od zbroja alata i jednog bočnog pomaka ili pripremak do kojeg početni rub ne doseže.
- Materijal unutar rupe (provrt šupljeg ispusta, pripremak unutar prstenastog izratka) počinje od vlastitog ruba. Uz **Inside** nema rupu od koje bi počeo, pa se reže od sredine prema van, kao što ga reže **Auto**, a napomena to navodi.
- Ako bi prstenovi s početne strane ostavili neodrezan materijal, to se područje umjesto toga reže redoslijedom **Auto**, a upozorenje **Pass start** navodi koliko bi površine ti prstenovi ostavili.

Gdje područje obilazi oko izratka (granica obrade Outside), Auto, Inside i Outside režu iste prstenove. Prstenovi su odmaci izratka, odrezani na područje koje središte alata može dosegnuti. Gdje se prstenovi s dviju strana izratka spajaju, pojas između njih režu prstenovi ispune s manjim korakom. Izbor mijenja samo početnu stranu i redoslijed prstenova:

- **Inside** najprije reže stijenku izratka i napreduje prema van.
- **Outside** reže iste prstenove obrnutim redoslijedom. Vanjski je rub prvi, a stijenka izratka posljednja. Nijedan se prsten ne zaustavlja na stijenci izratka.
- **Auto** odabire Outside kada je pripremak poznat, a vanjski je rub područja sa svih strana u zraku. U svakom drugom slučaju odabire Inside.

Svaki rez punom širinom alata naveden je na putanji alata. Pročitajte te napomene prije postprocesiranja.

**Start** i **Exit** (skupina Entry and exit) određuju gdje alat ulazi u svaku razinu i gdje iz nje izlazi. Kliknite **Type X Y** i upišite X i Y modela ili kliknite **Pick start** ili **Pick exit**, a zatim kliknite u prozor prikaza.

- Prvi prsten svake razine počinje u svojoj točki najbližoj početnoj točki. Tamo se alat spušta poniranjem, po zavojnici ili po rampi. Kod ulaza Arc alat se spušta u zraku izvan pripremka, a njegov luk tamo dolazi na prsten. **Pass starts at** određuje koji je prsten prvi.
- Posljednji prsten svake razine nastavlja se do svoje točke najbliže izlaznoj točki i alat se tamo odiže.
- Točka može biti udaljena od svog prstena najviše 1.5 promjera alata. Udaljenija točka, ili ulaz alata za koji tamo nema mjesta, odbija se, a poruka to imenuje. Točka se ne pomiče.
- Nagnuta (3+2) operacija 2D Offset ne prihvaća te točke.

**Approach distance** (kartica **Lead in / Lead out**, grupa **Approach**) primjenjuje se kada je **Pass starts at** postavljen na **Inside** ili **Outside**. To je udaljenost izvan ruba pripremka na kojoj se alat spušta na dubinu rezanja, u zraku, prije nego što krene prema prvom rezu. Zadana vrijednost je 2 mm, a nula je dopuštena. Za Auto je taj redak skriven. Operacija džepa 2D Pocket i 2D Adaptive imaju isti redak. Jedna izmjena čini jedan korak poništavanja, a datoteka projekta čuva tu vrijednost. Agenti je postavljaju kao `links.approach.approach_distance` pomoću `edit_operation` ili `add_operation`. Negativna vrijednost odbija se, a poruka je imenuje: "the approach distance outside the stock must be zero or a positive length in mm".

**Povezivanje prstenova u ravnini i imenovana podizanja:** kod prolaza Waterline i Offset rings oko izratka (u operacijama 2D Offset i 2D Pocket te kod zamjenskih prstenova operacije 2D Adaptive), kada je **Pass starts at** postavljeno na **Inside**, **Outside** ili **Auto**, prstenovi ostaju na dubini i povezuju se u ravnini rezanja. Uz **Inside** i **Outside**, gdje se rub pripremka nalazi blizu zakrivljene stijenke izratka, CamCraft tumači stijenku izratka kao jednu stijenku (uz toleranciju granice obrade od 10 um koja pokriva razlike pri izravnavanju lukova na obje strane) umjesto da izdvaja sićušne odsječke stijenke; time se izbjegava podizanje alata i prijelaz preko izratka do sićušnih odsječaka te poniranje u materijal na tim mjestima. CamCraft dokazuje ili ravnu tetivu u posmaku kroz zrak ili već obrađeni materijal, ili hod uz rub područja unutar vrijednosti **Max stay-down distance** koji ne reže punom širinom alata. Alat se podiže samo kada se ne može dokazati nijedan spojni pomak u ravnini, prema postavci **Lead in / Lead out > Linking > Between passes**: podiže se na sigurnosnu visinu kada je **Between passes** postavljeno na **Clearance plane**, ili na ravninu povrata kada je **Between passes** postavljeno na **Retract plane** ili **Keep down**. Podizanja su grupirana po razlogu i ravnini. Svaka grupa dodaje jednu napomenu koja navodi ravninu (`the tool lifted to the clearance height` ili `the tool lifted to the retract plane`), broj podizanja, položaj prvog podizanja i razlog (izlazak iz slobodnog područja, udar u napravu Do not touch, prelazak preko planiranog reza, rezanje neobrađenog materijala punom širinom alata, prekoračenje najveće udaljenosti povezivanja bez podizanja alata ili nepostojanje potvrđenog područja). Zatvoreni džepovi, redovi Zigzag i spirale operacije Adaptive zadržavaju dosadašnje spojne pomake.

**Lučni ulaz kroz zrak:** kod prstenastih prolaza oko izratka, kada je **Pass starts at** postavljeno na **Inside** ili **Outside** (ili na **Auto** nakon što se razriješi), odabirom **Entry > Type = Arc** dobiva se ulaz **Arc** koji ponire u zraku izvan obuhvatnog kvadra pripremka, na udaljenosti jednakoj polumjeru alata uvećanom za **Approach distance**, spušta se posmakom na dubinu rezanja i u ravnini rezanja prelazi na prvi prsten tangencijalnim lukom G17. Zadana vrijednost za **Arc radius** je promjer alata (`Auto`), a za **Arc sweep** 90 degrees (`Auto`, najviše 90 degrees); ako nazivni polumjer ne stane, CamCraft pokušava s najviše četiri uzastopna prepolavljanja i dodaje napomenu kada upotrijebi manji polumjer. Nazivni polumjer i ta četiri manja polumjera daju najviše pet pokušaja. Kada uz **Outside** i **Arc** nijedan ulaz kroz zrak ne stane, generiranje se odbija uz izričitu poruku (`entry refused: no air room for an Outside entry...`) umjesto da se prijeđe na zavojnicu ili kosi ulaz; kada nakon podizanja alata ponovni ulaz pada na materijal, najprije pokušava uvod kroz zrak, zatim poniranje na dno već obrađeno na toj dubini, a ako nijedno ne stane, odbija uz izričitu poruku. Prostor u zraku određuje cijela silueta pripremka gledana duž alata, pa se računa i tanka prirubnica pripremka zadanog modelom: 2D Offset, kao i 2D Adaptive koji prijeđe na svoje prstenove, nikada se ne spuštaju kroz nju. Gdje nijedan uvod iz zraka ne dopire do izratka pokraj prirubnice, razina se odbija uz izričitu poruku ("no air room for an Outside entry"). Jednostrana prirubnica šira od tijela odbija se za **Outside**, a 2D Offset s postavkom **Auto** blizu takve prirubnice također se odbija, bez zamjenskog prelaska na Inside. Uz **Inside** i **Arc**, kada nijedan ulaz kroz zrak ne stane, CamCraft upotrebljava imenovani zamjenski ulaz Helix ili Ramp (savjetodavno upozorenje `entry_stand_in`) ili odbija uz izričitu poruku ako nijedan ne stane.

**Upozorenje o zamjenskom poniranju:** u operaciji 2D Pocket (džep) i ostalim planarnim nizovima razina, gdje odabrani ulaz (zavojnica, rampa ili luk) ne stane na nekoj razini, umjesto njega izvodi se aksijalno poniranje posmakom poniranja. Operacija tada nosi jedno savjetodavno upozorenje (`stand_in_dive` preko MCP-a) koje broji razine i navodi prvi pomak; napomene uz putanju alata navode gdje svako poniranje ulazi u materijal. Prije su to navodile samo napomene. Postprocesiranje se ne zadržava jer je rez i dalje provjeren. Upotrijebite manji polumjer zavojnice, kut rampe ili polumjer luka, ili šire područje, tako da odabrani ulaz stane, a ako zadržite zamjensko poniranje, upotrijebite alat koji može rezati pri poniranju.

**Automatski prelazak na Arc u operaciji 2D Offset:** ako promijenite **Pass starts at** s **Auto** na **Inside** ili **Outside** dok je **Entry > Type** još na zadanoj vrijednosti **Helix**, **Entry** se automatski prebacuje na **Arc** kada odaberete **Apply** ili **Generate** (jedan korak Undo vraća i **Auto** i **Helix**). Isti prelazak vrijedi za MCP `add_operation` i `edit_operation` kada je `"entry"` izostavljen. CamCraft zadržava vaš odabrani ulaz kada je `"entry"` izričito zadan u istom MCP pozivu, kada se primijeni recept rezanja, kada je već bio odabran **Plunge** ili **Ramp**, kada se vratite na **Auto** ili kada ponovno odaberete **Helix** nakon prelaska na **Inside** ili **Outside**.

**Izričito odabran ulaz Helix, Ramp ili Plunge:** sve četiri vrste ulaza (**Plunge**, **Ramp**, **Helix** i **Arc**) mogu se i dalje odabrati u **Lead in / Lead out > Entry > Type**. Kada je **Pass starts at** postavljeno na **Inside** ili **Outside** i zadržite **Helix**, **Ramp** ili **Plunge**, CamCraft izvodi odabrani ulaz onako kako je odabran (nema automatskog zamjenskog prelaska na kosi ulaz kada nema drugog izlaza), prikazuje preporuku za Arc neposredno ispod **Type** na stranici **Lead in / Lead out** operacije **2D Offset** i pri generiranju izdaje jedno savjetodavno upozorenje koje ne blokira (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Postprocesiranje se ne zadržava zbog ovog savjetodavnog upozorenja nakon što je rez provjeren.

**Do not touch** (kartica Geometry, **Boundaries**): odaberite plohe ili lance rubova koje treba zaštititi od svakog reza, poniranja, rampe, zavojnice, povezivanja bez podizanja alata i spojnog pomaka u brzom hodu, i to za cijeli sklop alata (rezni dio, drška i držač alata). **Clearance** zadaje dodatni 3D razmak uz **Stock to leave**. Zaštićene plohe i rubovi ostaju istaknuti u prikazu dok je operacija odabrana.

**Nekompatibilna promjena datoteke:** zaštićene operacije zahtijevaju format projekta verzije 73. Starije izdanje programa koje podržava samo verziju 72 ili raniju odbija noviju datoteku. Ne može je otvoriti i zanemariti zaštitu. Stariji projekti učitavaju se bez zaštićenih odabira. Sačuvajte stariju kopiju ako se morate vratiti na starije izdanje.

**Uobičajena odbijanja:** kao kod operacije Pocket (džep); odabir stavke koja je već u odabiru za obradu te operacije ili u granici obrade Include; ili kada oko zaštićene stavke ne ostaje siguran prostor za rezanje.

## Utor

<!-- catalog:examples:start -->
**Primjeri**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Pogled odozgo na ravne prolaze između krajnjih točaka utora.](../../../operation-paths.svg#Slot)

**Namjena:** ravan utor zadane širine između dviju točaka. Utor se upisuje ili se početne vrijednosti preuzimaju iz prikladne odabrane geometrije utora; **Detect pockets / slots** može ga stvoriti duž središnje linije prepoznatog utora.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometry | Širina utora | 4 |
| Geometry | Produženje preko A / Produženje preko B | 0 / 0 |
| Geometry | Polumjer dna | 0 (ravno dno) |
| Prolazi | Bočni pomak / Dodatak za obradu | 3 / 0 |
| Prolazi | Prolaz počinje na | Auto (fiksno) |
| Visine | Dubina reza | 5 |
| Prilaz / odmicanje alata (Lead in / Lead out) | Ulaz alata | Plunge, polumjer zavojnice 1 |

Operacija Utor na svakoj dubini reže jedan neprekinuti prolaz. Kada je širina rezanja jednaka promjeru alata, prati središnju liniju. Kod šireg reza redovi se povezuju, a rez završava obilaskom uz stijenke.

**Zakrivljena središnja linija iz DXF profila.** Odaberite jedan otvoreni lanac linija i tangencijalnih lukova. Krajevi utora preuzimaju se iz krajeva lanca, a upisana širina ostaje. Operacije Utor i Trohoidni utor prate lanac, a područje obrade je kanal koji širina opisuje duž njega. Sljedeće se odbija uz izričitu poruku: oštar kut u lancu ("the picked centerline has a sharp corner"), luk manjeg polumjera od polovice širine utora ("the picked centerline bends at a radius of ...") i utor uži od alata. Na zakrivljenoj središnjoj liniji još nisu dostupni produženja krajeva, dno sa zaobljenjem, odabiri početne ili izlazne točke, prethodno izbušen ulaz ni lučni okreti na krajevima redova. Na zavoju operacija Trohoidni utor može odbiti petlje koje ispunjavaju cijeli kanal ("the centre line turns too tightly for loops this wide"): postavite širinu petlje malo manju od kanala.

Na kartici **Passes** uključite **Arc turns at row ends** za zaobljenje kutova na mjestima gdje se spajaju redovi utora. **Arc radius = tool radius** je automatska postavka. Isključite je kako biste upisali **Arc radius**. Utor s jednim redom nema okreta koji bi se mogao zaobliti. Kod širih utora pročitajte napomene uz putanju alata o materijalu koji ostaje zbog zaobljenja.

U operacijama Face, konturno glodanje (2D Contour) i Utor lučni okreti zadano su isključeni. Izričito zadan polumjer mora biti najmanje 0.01 mm i najviše jednak polumjeru alata.

Polja A i B nalaze se u vlastitom odjeljku **Manual** na kartici Geometry; polje za širinu utora i redci za produženje ostaju izvan njega. Dok je kartica Geometry otvorena za operaciju, ništa nije odabrano i Properties je vidljivo, prikaz označava A i B križićima i crta liniju između njih. Oznake prate svaku izmjenu prije nego što odaberete Apply. Služe samo za prikaz; potvrđena izmjena je promjena parametra koja se može poništiti.

**Provjera širine i dodatka za obradu pri uređivanju:** promjena polja **Slot width**, **Stock to leave** ili **Floor radius** provjerava stane li alat kada potvrdite izmjenu (u aplikaciji s **Apply** i preko MCP-a s `edit_operation`), a dokument ostaje nepromijenjen ako alat ne može stati. Raspoloživi prostor je `width - 2 * stock_to_leave`; rez po središnjoj liniji punom širinom, kod kojeg je promjer alata jednak tom prostoru, dopušten je, a svaki širi alat odbija se uz izričitu poruku (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, ili `no tool fits - make the stock to leave smaller` kada je `width - 2 * stock_to_leave <= 0`). Uređivanje nepovezanih polja, kao što su posmaci ili visine, na postojećem uskom utoru i dalje uspijeva, tako da se starije operacije mogu i dalje uređivati.

**Uobičajena odbijanja:** "slot is narrower than the tool"; "slot width must be positive"; "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less".

**Floor radius** daje utor s dnom sa zaobljenjem (radijusni žlijeb), koji se reže kuglastim vretenastim glodalom. Vrijednost nula daje ravno dno. Bottom Z je najniža točka dna sa zaobljenjem: vrh kugle doseže je na središnjici, a središte kugle nalazi se jedan polumjer kugle iznad nje. Polumjer dna jednak polumjeru kugle daje jedan prolaz po središnjici na svakoj dubini. Veći polumjer dna daje redove međusobno razmaknute najviše za **Stepover**. Jedan je red uvijek na središnjici, a redovi s dviju strana zrcalno su raspoređeni u odnosu na njega. Svaki se red reže do dubine na kojoj kugla dodiruje dno, a alat se između redova podiže na sigurnosnu visinu. Manji bočni pomak ostavlja niže šiljke na dnu. **Stock to leave** ostaje na stijenkama i na dnu sa zaobljenjem, mjereno okomito na dno.

Na oba kraja svaki red ide punom dubinom do krajnje stijenke sa zaobljenjem. Presjek sa zaobljenjem stoga se nastavlja do krajnje stijenke: kraj dna nema rotacijski (kuglasti) oblik. Ako izradak treba kuglasti kraj, upotrijebite 3D operaciju.

Odbija se, uz poruku koja navodi o čemu je riječ: kuglasto vretenasto glodalo na ravnom dnu (kutovi dna ostaju neobrađeni), ravno vretenasto glodalo ili torusno glodalo na dnu sa zaobljenjem, polumjer dna manji od polumjera kugle, polumjer dna manji od polovice širine utora i utor preplitak za svoje dno sa zaobljenjem.

Kad je uključeno **Entry positions (pre-drilled)**, operacija utora (Slot) ponire niz rupu za koju operacija bušenja (Drill) ispred nje u istom stezanju dokazuje da je otvorena; u protivnom ostaje način ulaza koji ste zatražili, a napomena navodi zašto. Pogledajte [Prethodno izbušen ulaz](#pre-drilled-entry).

**Extend past A** i **Extend past B** produljuju prolaz preko svakog kraja, po duljini utora. Vrijednosti moraju biti konačne i ne smiju biti negativne. Produljenja i dalje podliježu provjerama izratka. Produljenje u materijal koji treba ostati blokira postprocesiranje.

## Trohoidni utor

<!-- catalog:examples:start -->
**Primjeri**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Pogled odozgo na petlje koje se preklapaju i napreduju po utoru.](../../../operation-paths.svg#TrochoidalSlot)

**Namjena:** utor širi od alata, koji se prazni malim prolazima u petljama uz mali zahvat alata. Odaberite ga umjesto operacije utora (Slot) u tvrdom materijalu ili kad bi rezanje utora punom širinom preopteretilo alat.

**Geometrija:** upisuje se kao kod operacije utora (Slot).

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Širina utora | 16 |
| Geometry | Širina petlje | Sav raspoloživi prostor (širina umanjena za alat) |
| Visine | Dubina reza | 5 |
| Prolazi | Korak naprijed | 1 |
| Prolazi | Najveći zahvat | 90 deg |
| Prolazi | Povratak | Microlift, visina 0.3 (ili Retract) |
| Prolazi | Polumjer zaglađivanja | 1 |
| Prolazi | Prolaz počinje na | Auto (fiksno) |
| Posmaci | Posmak povratka | 2 x radni posmak |

Na svakoj dubini alat otvara ulazni provrt i reže petlje koje se preklapaju duž utora. Povrat Microlift vraća se po upravo izrezanom luku na nešto višem Z. Rez napreduje tim redoslijedom tako da svaka petlja počinje od mjesta s kojeg je prethodni rez uklonio materijal.

**Najdulji korak naprijed.** Između dviju petlji na stijenci ostaje mali šiljak, a razmak od ulaznog provrta do prve petlje još je veći: u širokom je kanalu veći od jednog polumjera alata. Operacija odbija korak naprijed čiji su šiljci viši od 6.7 % promjera alata (0.67 mm za alat od 10 mm) i navodi najdulji korak koji odgovara. Korak od jednog polumjera alata odgovara uskom kanalu; širok kanal treba kraći korak, a u vrlo širokom kanalu nijedan korak naprijed ne odgovara - poruka o odbijanju tada navodi veći alat ili džep (Pocket) odnosno adaptivnu obradu (Adaptive). Zadana granica zahvata od 90 stupnjeva skraćuje dulji korak. Napomena navodi visinu šiljka kada se isplati dodati glodanje konture kao završnu obradu.

**Česta odbijanja:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot"; "a loop width of ... leaves the channel"; "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)"; "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher".

<a id="slot-undercut"></a>

## Podrez utora

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Presjek koji prikazuje kako se rezač spušta izvan stijenke, posmakom ulazi bočno ispod gornjeg dijela materijala i izlazi natrag.](../../../operation-paths.svg#SlotUndercut)

**Namjena:** dio utora koji je dolje širi nego na otvoru: T-utor, utor za klin, lastin rep, podrezani žlijeb sa zaobljenjem. Glava rezača šira je od njegova vrata, pa se rezač ne može spustiti u utor odozgo. Spušta se izvan stijenke, na dubini posmakom bočno ulazi u utor, ondje izvodi sve prolaze, istim putem posmakom izlazi i tek se tada podiže.

**Alat:** glodalo za T-utore, za utore za klinove, za lastin rep ili lollipop glodalo. U biblioteci alata promjer je promjer glave, duljina rezne oštrice je visina glave, a promjer i duljina drške odnose se na vrat. Kut vrha glodala za lastin rep jest kut između njegove donje plohe i bočne površine (60 za lastin rep od 60 stupnjeva). Kod lollipop glodala duljina rezne oštrice seže do mjesta na kojem vrat izlazi iz kugle.

**Geometrija:** upisuje se. A i B su krajevi središnjice utora. Izbočenje 0 daje ravan utor; svaka druga vrijednost čini središnjicu lukom od A do B (tangens četvrtine njegova kuta, pozitivan u smjeru suprotnom od kazaljke na satu).

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Izbočenje | 0 (ravno) |
| Geometry | Širina podreza | 20 |
| Geometry | Ulazni zalet | 15 |
| Geometry | Širina utora za vrat | 0 (ništa iznad vrata) |
| Visine | Bottom Z | dno podreza (vrh rezača) |
| Prolazi | Bočni pomak | 3 |

Širina podreza mjeri se na najširoj točki rezača: na obodu glodala za T-utore ili utore za klinove, na vanjskom uglu pri vrhu glodala za lastin rep, na ekvatoru lollipop glodala. Prvi prolaz ide po središnjici. Svaki sljedeći par prolaza širi podrez za bočni pomak.

**Najveći bočni pomak.** Slot Undercut (podrezivanje utora) odbija bočni pomak koji ostavlja traku između dvaju prolaza. Glodalo za T-utore ili glodalo za utore za klin čisti ravni dio na svojem dnu: promjer glave umanjen za dva kutna radijusa, pa glodalo od 10 mm s kutnim radijusom 1 mm dopušta najviše 8 mm. Glodalo za lastin rep čisti uski kraj svoje glave: glodalo za lastin rep od 20 mm i 60 stupnjeva s glavom visokom 5 mm dopušta najviše 14.226 mm. Lollipop glodalo dopušta najviše promjer svoje kugle; kugla ostavlja grebene na dnu, a napomena ih navodi kada su visoki. Utor preuzak da bi ostala traka prihvaća svaki bočni pomak.

Ulazni zalet je udaljenost od A, unatrag po liniji utora, do točke u kojoj se rezač spušta i podiže. Postavite tu točku izvan pripremka ili u džep koji je izrezala neka ranija operacija.

Najprije izrežite utor za vrat operacijom utora (Slot) i unesite njegovu širinu kao širinu utora za vrat. Lastin rep ili utor za klin koji je odozgo otvoren ne treba utor za vrat.

**Provjere koje zaustavljaju postprocesiranje:** pomak po Z dok se materijal nalazi u glavi rezača ili iznad nje ("moves the undercut cutter in Z with material in or over its head"); vrat ili držač alata u materijalu iznad glave ("shank/ holder ... collides with the uncut stock"), što se događa kad utor za vrat nedostaje ili je preuzak; glava ili vrat unutar izratka.

**Česta odbijanja:** "entry slot ... mm is too narrow for the ... mm cutter neck"; "undercut width ... mm is narrower than the ... mm cutter head"; "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)"; "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter".

**Simulacija:** prikaz pripremka uklanja stvarni oblik glave i vrata, pa se podrez vidi ispod svojeg gornjeg dijela. Provjera NC programa koja se izvodi prije postprocesiranja čita pripremak odozgo i ostavlja pripremak na mjestu podreza kakav je bio; umjesto nje podrez ocjenjuju gore navedene provjere.

## Trace

<!-- catalog:examples:start -->
**Primjeri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Pogled odozgo na središnju putanju alata koja slijedi odabrani lanac.](../../../operation-paths.svg#Trace)

**Namjena:** vođenje središta alata točno po odabranim bridovima na zadanoj dubini: žljebovi, zarezane linije, rezanje po lancu. Ne primjenjuje se odmak alata, pa se može upotrijebiti bilo koje glodalo ili alat s konusom.

**Odabir:** lanci bridova, otvoreni ili zatvoreni. **Postavke:** Top Z, Bottom Z i Stepdown 5 na kartici Heights, posmaci na kartici Feeds. Nema karticu Passes. **Često odbijanje:** "empty trace region" kad nije odabrano ništa upotrebljivo.

Za označavanje pripremka bez 3D izratka postavite skicu na pripremak i odaberite profil, pojedinačne lance ili sloj. Operacije Trace i graviranje (Engrave) slijede otvorene i zatvorene lance i zadržavaju kružne lukove. Alat se podiže između zasebnih poteza. Verifikacija provjerava oznaku u odnosu na pripremak i može blokirati postprocesiranje ako rez nije siguran.

**Do not touch** na **Geometry > Boundary > Boundaries** štiti plohe modela ili lance bridova. Odaberite **Pick protected**, dovršite odabir i pritisnite **Apply**. Trace dijeli rezne prolaze oko zaštićenih stavki te provjerava ulaze, podizanja i spojne pomake brzim hodom uzimajući u obzir cijeli sklop alata. **Clearance** dodaje razmak; potpuno blokiran rez odbija se uz poruku koja ga imenuje. Poruka o odbijanju navodi svaku zaštićenu stavku koju alat dodiruje, a ne samo prvu, pa ih možete sve ispraviti odjednom. Nemojte istu stavku staviti i u odabir za obradu i u zaštićeni odabir.

Operacija Trace prima **Start point** i **Exit point**, upisane u X i Y koordinatama modela (isti redci kao u operaciji 2D konturno glodanje) ili postavljene preko MCP `edit_operation`. Petlja najbliža početnoj točki prati se prva, od mjesta na kojem se točka s njom susreće; petlja najbliža izlaznoj točki prati se zadnja i završava na mjestu na kojem se izlazna točka s njom susreće. Odabir samo pomiče početne točke zatvorenih petlji i redoslijed petlji, pa je rez isti kao bez odabira. Odabir se odbija uz poruku koja ga imenuje kad je izvan dosega (više od 1.5 promjera alata od petlje), kad je jednako udaljen od dva mjesta, kad jedna zatvorena petlja ne može primiti i početak i izlaz te na nagnutoj operaciji Trace ili onoj odabranoj iz skice.

## Graviranje

<!-- catalog:examples:start -->
**Primjeri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Pogled odozgo na putanju alata za graviranje koja prati središnju crtu oznake.](../../../operation-paths.svg#Engrave)

**Namjena:** isto vođenje po središnjoj crti kao kod operacije Trace, ali nazvano po graviranju teksta i oznaka V-glodalom. Odaberite graviranje kad je posao označavanje, a Trace kad je riječ o funkcionalnom utoru; putanja alata je ista.

**Odabiri i postavke:** kao kod operacije Trace.

**Do not touch** na **Geometry > Boundary > Boundaries** vrijedi i za graviranje. Odaberite zaštićene plohe modela ili lance rubova i postavite **Clearance** kao kod operacije Trace. Putanja alata ostavlja praznine oko njih i drži spiralne žljebove, dršku i držač alata podalje od njih, uključujući pri ulazima, podizanjima i spojnim pomacima brzim hodom. Rez za koji nema sigurnog prostora odbija se. Odaberite **Apply** kako biste potvrdili odabire.

Operacija graviranja prima **Start point** i **Exit point** iz operacije Trace, s istim dosegom od 1.5 promjera alata i istim odbijanjima: petlja najbliža početnoj točki reže se prva, od mjesta na kojem se točka s njom susreće, a petlja najbliža izlaznoj točki reže se zadnja. Odabir zajedno sa stavkama **Do not touch**, na graviranju poteza iz skice ili na nagnutom (3+2) graviranju odbija se uz poruku koja ga imenuje, a ne zanemaruje se. Bez odabira putanja alata ostaje nepromijenjena.

<a id="typed-text"></a>

### Upisani tekst

Da biste gravirali broj dijela ili natpis, upišite ga na stranici Engrave. Na popisu **Source** odaberite **New text…**. Ispod retka Source otvara se obrazac: tekst, visina velikih slova, razmak među slovima, X i Y na pripremku te kut. **Pick on stock** popunjava X i Y iz točke na gornjoj plohi pripremka. **Engrave this text** postavlja tekst kao profil na gornju plohu pripremka i čini ga stavkom Source ove operacije, u jednom koraku poništavanja.

Obrazac odbija iste unose kao i stranica Stock i imenuje svaki od njih: prazan tekst, znak bez glifa (također i mala slova), visinu ili razmak izvan granica ili nepostojanje pripremka. Odbijeni tekst ostaje u obrascu kako biste ga mogli ispraviti.

Kad je Source upisani tekst, **Update text** mijenja taj profil u jednom koraku poništavanja. Novo mjesto znači pomak profila; novi tekst, visina ili razmak ponovno izrađuju profil pod istim nazivom. Profil je običan profil na pripremku: naveden je pod **Stock → Profiles** i može ga koristiti i druga operacija. Ažuriranje ga mijenja za svaku operaciju koja ga koristi i te operacije treba ponovno generirati. **Close text** zatvara obrazac; **Edit text** ponovno ga otvara. Obrazac zna vrijednosti teksta izrađenog u ovoj sesiji; nakon ponovnog otvaranja projekta odaberite **New text…** da biste izradili novi.

## V-Carve

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Pogled odozgo na vrh V-glodala koji prati središnju crtu odabrane konture.](../../../operation-paths.svg#VCarve)

**Namjena:** urezivanje slova, logotipa i drugih zatvorenih oblika konusom V-glodala. Vrh prati središnju crtu svake odabrane konture i ide onoliko duboko koliko je oblik na tom mjestu širok, tako da konus istodobno dodiruje obje stijenke. Odaberite ga umjesto graviranja kad oblik ima širinu, a ne samo crtu.

Središnja crta je **medijalna os**: središta kružnica koje stanu unutar konture i dodiruju njezine stijenke. Njihov lokalni polumjer i vršni kut V-glodala određuju dubinu vrha ispod Top Z. Na primjer, V-glodalo od 90 stupnjeva u ravnom potezu širine 2 mm treba dubinu od približno 1 mm (putanja alata zadržava mali dodatak za obradu na stijenci); uži potez diže se prema površini. **Bottom Z** na **Heights** ograničava tu dubinu. Ako je Bottom Z samo 0.5 mm ispod Top Z, na tom potezu ostaje neočišćeno dno, osim ako je uključeno **Flat clearing** na **Passes**. Odaberite zatvorene konture i V-glodalo; odbijanja za alat i za visinu koja nedostaje, navedena u nastavku, imenuju što treba ispraviti.

**Alat:** glodalo za skošenja (V-glodalo). Kut njegova vrha određuje konus, a njegov spiralni žlijeb mora pokriti najdublji rez.

**Odabiri:** zatvorene konture. V-glodalo reže unutar njih.

Kada je izvor cijeli model, V-glodalo reže unutar konture koju model ima na Top Z. Za to upotrijebite model koji sadrži samo slova, pri čemu je svaka rupa u slovu (kao u slovu O) otvorena prema dnu modela. Dio u koji su slova već ugravirana ili koji pokraj konture ima nižu ravnu plohu odbija se: graviranje bi zarezalo njegovu dovršenu gornju plohu. Umjesto toga odaberite bridove gravure.

Kada je izvor pripremak, V-glodalo reže unutar konture pripremka. Pripremak koji sadrži takav dio također se odbija kada graviranje ide dovoljno duboko da dosegne dio. Isto vrijedi za dio s kosom ili zaobljenom plohom iznad Bottom. Poruka imenuje dio. Da biste gravirali samo pripremak iznad dijela, postavite Bottom iznad dijela.

Odabir na pripremku, na primjer njegove gornje plohe, slijedi isto pravilo kada odabrano područje prekriva gornju plohu takvog dijela, također i odabranog dijela pokraj pripremka. Bridovi gravure i pozadinska površina oko izbočenih slova graviraju se. Postavite Bottom na dno gravure ili na pozadinsku površinu: dublji Bottom se odbija. V-glodalo mora moći pratiti i stijenke gravure. Kada je stijenka položenija od boka V-glodala ili kada u odabranom udubljenju stoji strma ploha, V-Carve se odbija, a poruka navodi dubinu reza. V-glodalo s većim kutom može pratiti položeniju stijenku. Kada se dvije stijenke sastaju u kutu dijela koji je usmjeren u gravuru, moraju biti strmije od boka. Postavite Top na visinu dijela pokraj odabrane konture: kada je dio ondje viši od Top, bok V-glodala ga zarezuje, pa se V-Carve odbija.

Mreža modela ili dijela u pripremku mora pokazivati koja je njezina strana vanjska. Tijelo s facetama orijentiranima u oba smjera ili s otvorenom ljuskom odbija se, jer se gravura u njemu može previdjeti. Razmak u mreži širi od 0.005 mm čini ljusku otvorenom. Odbija se i model sa zatvorenim šupljim prostorom iznad Bottom. Popravite mrežu ili ponovno izvezite model ili odaberite bridove gravure. Isto vrijedi za odabir na pripremku koji prekriva gornju plohu takvog dijela.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Top Z | vrh modela (početna dubina) |
| Visine | Bottom Z | 2 ispod Top Z (najveća dubina vrha) |
| Visine | Dubina reza | 5 |
| Prolazi | Flat clearing | isključeno |
| Prolazi | Floor stepover | 0.25 (prikazuje se samo kad je Flat clearing uključen) |

Gdje je oblik širi od konusa na najvećoj dubini, vrh se zaustavlja na Bottom Z. Flat clearing zatim ravno reže to dno s bočnim pomakom na dnu; kad je isključen, na širokim mjestima ostaje materijal koji konus ne dosegne.

**Najveći bočni pomak na dnu.** Flat clearing odbija bočni pomak na dnu koji može ostaviti rebro pune dubine. Granica je polovica širine koju konus reže na najvećoj dubini: V-glodalo od 90 stupnjeva na dubini 2 mm dopušta najviše 1.990 mm. Oštri vrh ostavlja male grebene pri svakom bočnom pomaku; napomena ih navodi kad su visoki.

**Česta odbijanja:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve reže konusom V-glodala – potrebno je glodalo za skošenja); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (rezna duljina konusa alata prekratka je za najveću dubinu ove operacije V-Carve); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (bočni pomak na dnu ostavlja trake koje alat ne može dosegnuti); "V-Carve needs Top of Part Z: set the height" (V-Carve treba Z vrha dijela: postavite visinu); "this model has a flat floor ... mm under Top beside that outline" (model pokraj te konture ima ravno dno ispod Top); "this model closes a hole of that outline under Top" (model ispod Top zatvara rupu te konture); "the model has a body with facets that are wound both ways" (tijelo s facetama orijentiranima u oba smjera), "with an open shell" (s otvorenom ljuskom), "with an edge that more than two facets share" (s bridom koji dijeli više od dviju faceta), "with no volume" (bez volumena) ili "that is wound inside-out" (orijentirano prema unutra; to je i zatvoren šuplji prostor iznad Bottom of Part Z: postavite Bottom iznad njega); "the picked recess has a steep finished face that the V-bit cannot follow" (odabrano udubljenje ima strmu dovršenu plohu koju V-glodalo ne može pratiti); "this part stands over Top of Part Z beside the picked area" (dio pokraj odabranog područja viši je od Top of Part Z).

<a id="2d-chamfer"></a>

## 2D skošenje

<!-- catalog:examples:start -->
**Primjeri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Prikaz u presjeku konusa alata za skošenje koji naliježe uz plohu skošenja.](../../../operation-paths.svg#Chamfer2D)

**Namjena:** obaranje gornjeg ruba glodalom za skošenja u jednom prolazu: konus alata naliježe na plohu skošenja. Odaberite ga umjesto operacije Deburr za skošenje zadane širine na 2D rubovima.

**Odabiri:** rubovi ili plohe čiji gornji rub dobiva skošenje. Potreban je alat s konusom (za skošenje) čiji konus odgovara kutu.

Uspravna operacija 2D skošenja na zatvorenim petljama s odmakom vrha jednakim nuli prima **Start point** i **Exit point**, na stranici operacije i preko MCP. Svaka se petlja i dalje reže punim obilaskom u vlastitom smjeru, s ulazom i izlazom na odabranom šavu. Kad dva odabira padnu na različite petlje, početna petlja reže se prva, a izlazna zadnja. Dva odvojena mjesta na jednoj petlji, otvorene ili mješovite dionice, ulaz iz skice, nagnuti alat i odmak vrha odbijaju se uz poruku koja ih imenuje.

Na uspravnom stezanju s pripremkom operaciju mogu voditi postavljeni DXF profil ili odabrani zatvoreni lanci skice, bez modela dijela. **Auto** očitava ugniježđenost unutar svakog profila: vanjske petlje su rubovi ispusta, a rupe su rubovi provrta. **Inside** i **Outside** koriste zadanu stranu materijala. Svaki odabrani lanac mora biti zatvoren i zadržati neprazno područje na mreži od 0.000001 mm. Otvoreni lanac ili lanac koji se na mreži uruši uzrokuje odbijanje cijelog odabira, uz poruku koja ga imenuje, umjesto da tiho nestane pokraj drugog lanca.

Skica ne daje dopuštenje za rezanje dijela koji se zadržava. Vrijede postojeće provjere konusa, dosega, odmaka vrha, zračnosti i postprocesora. Kružni lanci skice koriste prilagodbu lukova u XY ograničenu tolerancijom i mogu se ispisati postprocesorom kao G2/G3; ravne stranice ostaju linearne. Prije generiranja bilo koje putanje alata svaki se odabrani par provjerava pri svim odmacima vrha i stranama materijala. Podudarni lanci, proturječne uzorkovane granice i sadržani lanci sa zajedničkim rubom odbijaju se uz poruku koja imenuje oba. Odabir druge strane ne zaobilazi provjeru.

Provjera koristi uzorkovane konture zaokružene na mrežu, a ne točne odnose između izvornih krivulja. Povezana granica koja je negdje strogo izvan drugog područja, a drugdje unutar njega dublje od dopuštenog odstupanja para, odbija se, čak i ako Booleovo čišćenje izgubi njezino tanko odrezano područje. Vrijede i postojeće provjere dubine presjeka i prodiranja prema unutra. Neispravna provjeravana aritmetika mreže ili ona u kojoj dođe do preljeva odbija se uz poruku koja to imenuje.

Dopušteno odstupanje para zbraja stvarne pogreške tetive obaju lanaca, rezerve za aritmetiku postavljanja i 0.000016 mm za učinke mreže. Zatražena pogreška tetive iznosi 0.0001 do 0.0005 mm, ali zbog ograničenja od 1,024 (tisuću dvadeset četiri) koraka stvarna pogreška velikog luka može biti veća. Pri toleranciji 0.01 jednake kružnice R4 imaju dopušteno odstupanje od približno 0.001012884 mm, a jednake kružnice R200 približno 0.001898476 mm. Neka križanja manja od dopuštenog odstupanja i dalje se prihvaćaju; ne pronalazi se svako preklapanje.

Dodirivanje i stroga ugniježđenost nisu uvijek prihvaćeni. Konkretno:

- Kružnice R4 koje se preklapaju za 0.0001 mm mogu imati odvojene uzorke i proći postprocesor.
- Oblik nacrtan unutar drugoga, koji ga dodiruje ili je od njega odvojen sićušnim razmakom, može biti odbijen kada zbog uzorkovanja bilo koje podržane vrste krivulje u ravne segmente dođe do križanja kontura prije zaokruživanja na rešetku. Pri toleranciji 0.01 mm R4 u `(0,0)` i R2 u `(1.19994,1.59992)` imaju nacrtani razmak od 0.0001 mm, no njihove se uzorkovane konture križaju i oblik se odbija. Ne obećava se nikakav najveći razmak niti se jamči da svaki veći razmak prolazi; velike krivulje pri ograničenju od 1,024 koraka (tisuću dvadeset četiri) mogu imati veće pogreške uzorkovanja.
- Sićušni stvarni dodiri ravnih bridova mogu se zaokruživanjem svesti na podudarne granice na rešetki i biti odbijeni.
- Oblik s ravnim stranicama, **kako je nacrtan**, može dodirivati drugi iznutra ili imati pozitivan razmak manji od rešetke, a zatim se zaokruživanjem djelomično naći izvana. Ako ta ista povezana kontura na drugom mjestu seže prema unutra dalje od dopuštenog praga, oblik se odbija. Mali nacrtani razmak može se izgubiti; ne navodi se točan najveći izgubljeni razmak niti se daje jamstvo za svaki dodir ili ugniježđeni oblik. To se odnosi na zaokruživanje na rešetku, neovisno o uzorkovanju krivulja. Za dodire samo s vanjske strane i za uzorkovani oblik koji nakon zaokruživanja ostaje unutra ovo ograničenje zaokruživanja ne uvodi nova odbijanja.

Kontrolni slučajevi na rešetki s ravnom stijenkom, s kosim bridom koji ostaje unutra te s odvojenim i ugniježđenim oblicima mogu se generirati i postprocesirati. Kontrolni slučajevi s lukom i kosom stijenkom također se postprocesiraju pri zadanoj toleranciji spajanja i pri toleranciji spajanja 0.00001 mm. Kontrolni slučaj s unutarnjim dodirom kružnica na osi generira se, ali postojeći nalaz "cross in XY at shared depth" blokira njegovo postprocesiranje. Kosina s unutarnje strane izvan rešetke i unutarnji dodir kružnica u smjeru koji nije uzorkovan odbijaju se. To su određeni kontrolni slučajevi, a ne obećanje za svaki crtež istoga općenitog opisa. Pregledajte imenovano odbijanje i generirano gibanje; samo generiranje ne jamči dopuštenje za postprocesiranje.

Pri odmaku vrha različitom od nule, pomaknuto vođenje koje se preklapa sa susjednim odabranim vođenjem također se odbija uz navođenje naziva lanca; postojeća provjera zračnosti ne ublažava se dopuštenim pragom uzorkovanja. Postojeće ispitivanje pojasa odmaka također ima ograničenje rešetke: preklapanje pojaseva ili razmak među njima manji od rešetke može nestati zaokruživanjem. Za stijenke na X=0 i X=2 i najmanji polumjer konusa 1.0000002 mm, idealno preklapanje pojaseva od 0.0000004 mm manje je od te rešetke. Nova provjera odabira ne mijenja ovo postojeće ograničenje. Postavke **Boundary** ostavite na zadanim vrijednostima: konus skošenja leži na odabranoj stijenci, pa se njegovo vođenje ne može pomaknuti ni odrezati. Ovo postojeće odbijanje jednako vrijedi za izvore iz modela i iz skice; umjesto toga odaberite druge lance.

Putem MCP-a navedite profil kao izvor za `add_operation` ili upotrijebite `list_features` i `set_operation_geometry` za odabir ID-ova njegova lanca ili sloja. Strana i smjer ostaju parametri operacije. Generirajte i provjerite prije postprocesiranja. Spremanje i ponovno otvaranje čuvaju odabrane lance i putanju alata. Novi član otiska (stamp), koji vrijedi samo za skošenje iz skice, čini putanje alata spremljene ranijim PR verzijama zastarjelima, pa se stara putanja alata s preklapanjem ne može postprocesirati samo zato što su joj ulazni podaci nepromijenjeni. Regenerirajte je uz nove provjere odabira. Skošenje iz skice također jednom uzima otisak točne geometrije primitiva svakog korištenog crteža. Zamjena crteža pod istim nazivom više ne može ostaviti staru putanju alata važećom samo zato što su ID-ovi njezinih lanaca nepromijenjeni. Uređivanje bilo kojeg drugog dijela tog istog crteža također može učiniti operaciju zastarjelom; regenerirajte je. ID-ovi lanaca koji se koriste za odabir ostaju stabilni. Otisci skošenja iz modela, operacije Deburr i drugih operacija nisu promijenjeni.

Za skošenje samo dijela rubne petlje solid modela odaberite jedan ili više otvorenih lanaca. Povezani odabiri čine jedan hod. Odvojeni lanci dobivaju zasebne hodove. Glodalo ulazi u svaki hod i izlazi iz njega sa strane zraka. Svaki hod treba stijenku modela na dubini skošenja. Kada **Top of Part Z** stoji iznad odabranog brida i na dubini skošenja ispod te visine nema stijenke, hod umjesto toga očitava stijenku neposredno ispod odabranog brida, a konus radi od visine samog brida. Hod koji nema stijenku ni na jednom od ta dva mjesta odbija se: "the selected open chamfer edge has no model wall at the programmed chamfer depth". Za otvorene lance ostavite isključene postavke **Boundary** koje oblikuju područje.

**Do not touch** na kartici Geometry štiti plohe modela ili lance bridova od operacije 2D Chamfer (skošenje). Odaberite **Pick protected**, odaberite stavke i pritisnite **Apply**. **Clearance** dodaje razmak. Ostale postavke Boundary i dalje ne vrijede. Vođenje konusa je odabrani brid, pa se ne pomiče niti skraćuje oko stavke. Svaki rez, poniranje i spojni pomak provjerava se s obzirom na cijeli alat: konus, žljebove iznad njega, dršku i držač alata. Konus se uzima kao konus, a ne kao valjak oko njega. Spojni pomaci brzim hodom podižu se iznad zaštićene stavke kod uspravnog stezanja. Vođenje koje se i dalje približi na udaljenost manju od zadanog razmaka odbija se uz navođenje naziva (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) i ništa se ne postprocesira. Odaberite otvorene lance kako biste skosili samo bridove koji ostaju slobodni. Ploha samog skošenog brida ne može se zaštititi: konus je reže, a poruka o odbijanju navodi njezin naziv.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina skošenja | 0.8 |
| Geometry | Kut skošenja | 45° |
| Geometry | Strana | Auto |
| Geometry | Tolerancija | 0.01 |

Dno se ne zadaje: proizlazi iz širine i kuta. Nema karticu Passes.

**Česta odbijanja:** "2D Chamfer rides its face on a cone - it needs a chamfer mill"; "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees"; "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at".

Kod zatvorenog prolaza iz izvora modela, operacija 2D Chamfer (skošenje) zapisuje lukove s kružnom interpolacijom (G2/G3) ondje gdje aproksimacija ostaje unutar tolerancije.

## Circular

<!-- catalog:examples:start -->
**Primjeri**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Pogled odozgo na koncentrične prolaze koji obrađuju kružni džep.](../../../operation-paths.svg#Circular)

**Namjena:** okrugli džep zadanog središta i polumjera, rezan u prstenovima, s ravnim ili kupolastim dnom (**Vault - dome floor**). Odaberite ga umjesto operacije Pocket kada je kružnica kota, a ne ploha modela.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Središte X / Središte Y | 0 / 0 |
| Geometry | Polumjer | 25 |
| Geometry | Svod - kupolasto dno | isključeno |
| Prolazi | Bočni pomak / Dodatak za obradu | 3 / 0 |
| Visine | Dubina reza | 5 |
| Prilaz / odmicanje alata (Lead in / Lead out) | Ulaz alata | Plunge, polumjer zavojnice 1 |

Ravni Circular reže sve prstenove jedne razine u jednom obilasku na dubini, s jednim ulazom alata za svaku razinu, na prvom prstenu redoslijeda **Pass starts at**. Spojni pomak od jednog prstena do sljedećeg radijalni je posmak u ravnini rezanja, za koji je pravilom prstenova dokazano da je slobodan, pa se alat ne podiže i ne ulazi ponovno na svakom prstenu. Spojni pomak za koji se to ne može dokazati umjesto toga se podiže, a napomena na putanji alata navodi razlog. Polumjeri prstenova i lukovi svakog prstena ne mijenjaju se.

Ravni Circular prima početnu točku i točku izlaska (kartica Geometry ili klik u prozoru prikaza). Svaka se točka čita kao zraka iz sredine kružnice; uzimaju se samo njezini X i Y. Prvi prsten redoslijeda **Pass starts at** počinje na početnoj zraci, a svaki sljedeći prsten počinje na suprotnoj zraci. Na posljednjoj razini posljednji prsten reže puni krug, a zatim nastavlja, u smjeru rezanja, do izlazne zrake. Točka u sredini, izvan kružnice, na operaciji Circular sa svodom ili na nagnutoj operaciji Circular odbija se uz navođenje naziva. Kada nijedna točka nije zadana, putanja alata se ne mijenja.

Uz odmicanje alata **Perpendicular** posljednji prsten svake razine napušta stijenku posmakom za rezanje, ravno prema sredini kružnice, prije nego što se alat podigne. Prsten premalen za to odmicanje nema mjesta za bočni izlazak: ondje alat posmakom ide ravno gore iz vlastitog reza, a putanja alata to navodi. Kada odmicanje alata nije zadano, putanja alata se ne mijenja.

Podignuti spojni pomak vraća se dolje s Ramp ili Helix koji ste odabrali. Ako to nije moguće, alat umjesto toga ponire. Ako to poniranje uđe u stupac koji nijedan prethodni rez nije očistio, putanja alata upozorava s `EntryStandIn` (broji se svako takvo poniranje), a napomena glasi "plunged into material at the plunge feed" (poniranje u materijal posmakom poniranja). Upozorenje je savjetodavno: postprocesiranje se ne zadržava. Alat koji ne reže središtem nikada ne dobiva takvo poniranje; njegovi se podignuti spojni pomaci vraćaju dolje po zavojnici. Središte koje je od mikronske rešetke pomaknuto za djelić mikrona spaja svoje prstenove u ravnini kao i svako drugo.

Dno **Vault** zadržava redoslijed prsten po prsten: svaki prsten ima vlastiti slijed dubina, a Circular se okomito podiže do ravnine **Clearance** zadane na **Heights**, ondje prelazi i ulazi u sljedeći prsten. Na primjer, uz Top Z 0 i Clearance Z 10 mm, prijelaz između prstenova svoda odvija se na Z 10 čak i kada prstenovi režu ispod Z 0. "clearance plane below the first cut level" se odbija; povećajte Clearance prije generiranja.

**Česta odbijanja:** "circle radius must be positive"; "stepover must stay within the cutter radius - the last ring could leave an uncut core".

## Navoj

<!-- catalog:examples:start -->
**Primjeri**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Pogled na zavojno gibanje alata oko unutarnjeg navoja.](../../../operation-paths.svg#Thread)

**Namjena:** glodanje unutarnjeg navoja zavojnim glodalom za navoje. Odaberite ga umjesto ciklusa urezivanja ureznikom za velike navoje, tvrde materijale ili stroj čije vreteno ne podržava kruto urezivanje navoja. Korak navoja dolazi od alata.

**Odabiri:** provrti, pronađeni s **Detect holes**. Alat: glodalo za navoje (alat tipa ureznik koji nosi korak navoja).

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Bottom Z | vlastito dno svakog provrta (ručno zadavanje nije obavezno) |
| Prolazi | Radijalno dostavno gibanje po prolazu | 0.1 |
| Posmaci | Istosmjerno glodanje | uključeno (desni navoj) |

**Navoj ispod cilindričnog upuštenja** reže se od dna upuštenja prema dolje, u užem provrtu ispod njega. Tri se slučaja odbijaju uz poruku koja ih imenuje, s X Y rupe: provrt koji se ne proteže neprekinuto do dna navoja ("thread milling cuts only a bore it can see" – glodanje navoja reže samo provrt koji vidi); navoj koji zadire u stepenicu, gdje je uski provrt iznad dna navoja dubok manje od jednog koraka navoja; i stepenica koja se nalazi unutar vanjskog promjera navoja, gdje bi je zubi navojnog glodala zarezali.

**Prolazna rupa** narezuje se navojem do svojeg izlaza. Glodalo izlazi iza izlaza za **Break-through** (kartica Heights). Zadana je vrijednost jedan korak navoja ili četvrtina uspona za navoj s više od 4 hoda, jer se luk prilaza alata popne za četvrtinu uspona prije početka navoja. Ako zadate break-through kraći od tog penjanja, operacija ima napomenu koja navodi koliki dio rupe na izlazu nema navoj. Glodalu treba toliko slobodnog prostora ispod dijela.

**Česta odbijanja:** "thread milling needs at least one hole" (glodanje navoja zahtijeva barem jednu rupu); "a thread mill needs a positive pitch to time its helix against" (glodalo za navoje treba pozitivan korak navoja prema kojem usklađuje svoju zavojnicu); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (dostavno gibanje mora biti između nule i dubine navoja u mm koja odgovara ovom koraku); "the thread at (...) reaches into the step ..." (navoj na tom položaju zadire u stepenicu); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (stepenica iznad navoja nalazi se unutar vanjskog promjera navoja).

## Bušenje

<!-- catalog:examples:start -->
**Primjeri**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Bočni pogled na aksijalni hod bušenja i povrat alata.](../../../operation-paths.svg#Drill)

**Namjena:** bušenje, zabušivanje, urezivanje navoja i izbušivanje ugrađenim ciklusima obrade. **Detect holes** puni popis rupa iz modela; nova operacija bušenja počinje prazna i odbija generiranje dok nema rupa.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Ravnina R (ovdje počinje posmak) (`top_z` u MCP-u) | vrh modela + 2 mm |
| Visine | Bottom Z | vlastito dno svake rupe; **Override the hole floors** za zadavanje dna |
| Prolazi | Ciklus | Auto: alat odlučuje (ureznik urezuje navoj, bušaća šipka izbušuje provrt, za svrdlo se ciklus bira prema dubini u materijalu u odnosu na njegov promjer); ili Spot, Drill, Peck, Tap (rigid), Bore, Back bore, Tap (floating holder) (plivajući držač alata), Ream, Fine bore, Deep peck (full retract), Tap (rigid, chip break) (s lomljenjem strugotine) |
| Prolazi | Dubina koraka bušenja | Auto (prema ciklusu) |
| Prolazi | Zadržavanje na dnu | 0 s |

Alati: svrdlo, ureznik ili bušaća šipka.

U MCP-u (`add_operation`, `edit_operation` i `list_operation_types`) `top_z` je ravnina R ciklusa bušenja: visina na kojoj završava brzi hod i počinje posmični pomak, a ne ušće rupe. Nova operacija bušenja prema zadanim postavkama postavlja `top_z` na 2 mm iznad vrha modela, tako da alat prilazi slobodan od plohe, a ureznik dobiva zalet. Ako ravninu R postavite na vrh rupe, CamCraft i dalje generira i postprocesira operaciju te dodaje napomenu (`R plane on hole top:`) koja upozorava da nema prilaznog razmaka ni zaleta za ureznik.

Auto mjeri dubinu svake rupe od njezina ušća, a ne od ravnine R. Zrak između ravnine R i rupe ne računa se. Za svrdlo se do dubine od jednog promjera u materijalu koristi ciklus Drill (`G81`), do četiri promjera Peck s lomljenjem strugotine (`G73`), a dublje od toga peck s punim izvlačenjem (`G83`). Odaberite **Deep peck (full retract)** kako biste dobili `G83` na bilo kojoj rupi, na primjer u ljepljivom materijalu u kojem se strugotina nabija.

Odaberite **Tap (rigid, chip break)** (`chip_break_tap` u MCP-u) za ureznik koji mora lomiti strugotinu u dubokoj rupi ili u materijalu koji stvara duge strugotine. Ureznik urezuje jednu dubinu **Peck depth**, izvlači se unatrag iz navoja i nastavlja rezati. To je sigurno samo na upravljačkoj jedinici koja drži vreteno i posmak sinkroniziranima dok se ureznik izvlači. Zato se nikada ne odabire automatski i zahtijeva unesenu dubinu koraka bušenja: Auto se odbija uz poruku koja ga imenuje. Zapisuje ga samo Fanuc postprocesor, kao `Q` na `G84` nakon `M29 S`, i to samo kada je uključena njegova opcija **Rigid tap M29 before G84**. Svaki drugi postprocesor odbija operaciju uz poruku koja je imenuje i ne zapisuje nikakvu datoteku. Upravljačka jedinica određuje koliko daleko ide svako izvlačenje (kratka udaljenost ili do ravnine R; Fanuc parametar 5200 bit 5). Putanja alata i simulacija prikazuju svako izvlačenje do ravnine R, što je dulja od tih dviju mogućnosti.

Bušenje odbija visinu preskoka, dno, korak bušenja ili izračunato dno koji nisu konačan broj, uz poruku koja ih imenuje, prije nego što isplanira korake bušenja. Cross Drill također provjerava svaki brzi hod koji prelazi u posmak u odnosu na polumjer pripremka i odbija brzi hod koji prelazi preko vretena ili dovodi rub svrdla unutar polumjera pripremka.

Poprečni provrti obrađuju se pogonjenim alatima: potrebna je tokarilica ili tokarsko-glodački centar s revolverskom glavom. Na glodalici, stroju za rezanje plazmom, vodenim mlazom ili laserom te na stroju za elektroerozijsku obradu žicom ili potapajuću elektroerozijsku obradu **Generate** odbija Cross Drill (poprečno bušenje) uz poruku koja ga imenuje ("cross holes are live-tooling work - the mounted machine is a ... with no turret" – za poprečne provrte potrebni su pogonjeni alati, a postavljeni stroj nema revolversku glavu). **Detect holes** na glodalici preskače radijalnu rupu i javlja gdje se nalazi i što učiniti: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (radijalna rupa je preskočena: stroj je glodalica bez revolverske glave – izbušite je u stezanju okrenutom prema njoj).

Poprečno bušenje može koristiti model smanjene vjernosti kada pogreška njegove mreže ostavlja pozitivnu toleranciju provjere. CamCraft povećava potrebni odmak, ulaz, korisnu duljinu i zračnost držača alata kako bi uzeo u obzir tu pogrešku. Također pooštrava provjere brzog hoda u odnosu na dio i radijalne provjere brzog hoda. Ako pogreška potroši cijelu toleranciju, ponovno uvezite model s većim dopuštenim brojem faseta.

Ciklus **Bore** (prošireno izbušivanje provrta: ulaz posmakom, zatim izlaz brzim hodom) zahtijeva zaustavljanje vretena prije povrata alata. Heidenhain, TinyG i Carvera to ne mogu, pa ga odbijaju, sa zadržavanjem ili bez njega: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (izbušivanje zahtijeva zaustavljanje vretena prije povrata brzim hodom – ovaj postprocesor ne podržava prošireno izbušivanje; odbijeno, nije postprocesirano). Obično bušenje i dalje je dostupno na tim postprocesorima. Odaberite drugi postprocesor ili drugi ciklus.

Prepoznavanje rupa drži koaksijalne rupe u zasebnim pločama odvojenima. Dva provrta koja su u istoj osi preko zatvorene šupljine (stijenka šira od stijenki sa svake njezine strane, tako da nijedan ravan alat ne može doći do te stijenke ni s jednog kraja) dvije su rupe, svaka slijepa kod šupljine, a ne jedna stupnjevana prolazna rupa preko praznog prostora.

U operacijama bušenja, obrade provrta i navoja svaka grupa Start point i Exit point ima gumb **Pick**: klik na rupu upisuje središte te rupe. Klik izvan rupa ne upisuje ništa i statusni redak to javlja. Operacija bušenja koja urezuje navoj (**Tap (rigid)**, **Tap (floating holder)** (plivajući držač alata) ili Auto s ureznikom) odbija rupu koju ništa nije izbušilo. CamCraft očitava sirovi pripremak unutar kružnice jezgre navoja od vrha do najniže točke ureznika te pripremak koji ranije operacije tog stezanja ostavljaju ondje gdje je sirovi pripremak na putu. Rupa koja je još zatvorena odbija se uz poruku koja je imenuje, s njezinim položajem, visinom na kojoj je zapreka i promjerom jezgre koji treba izbušiti: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (prije urezivanja dodajte operaciju bušenja najmanje promjera jezgre, dublju od ureznika). Ako prije toga ništa nije rezano ili se prethodni program ne može pročitati, rupa se ne smatra otvorenom. Stezanje bez pripremka nikada se ne smatra zrakom, pa ondje rupu može otvoriti samo prethodni program. Premještanje operacije bušenja iza urezivanja označava urezivanje zastarjelim.

Operacije bušenja, obrade provrta i navoja više ne prijavljuju neželjeno zarezivanje alata u dio pri svakom pomaku kada slijepa rupa ima tanko dno iznad nižeg otvora, a alat stane u rupu. Tanko dno više ne prikazuje otvor ispod kao stijenku rupe. Stijenka koja stoji u rupi, poput ravne plohe D-provrta, ili rupa na modelu uža od deklarirane i dalje zadržava postprocesiranje.

**Česta odbijanja:** "no holes to drill" (nema rupa za bušenje); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (vrh nailazi na čelik iza ušća, prije tražene dubine – uskladite dubinu i veličinu s modelom); "tap leaves no thread core" (ureznik ne ostavlja jezgru navoja); urezivanje navoja u rupu koja nije izbušena.

## Obrada provrta

<!-- catalog:examples:start -->
**Primjeri**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Prikaz kružne interpolacije unutar rupe.](../../../operation-paths.svg#Bore)

**Namjena:** čišćenje i završna obrada rupe vretenastim glodalom manjim od rupe. Strategija **Rings** reže široke rupe u koncentričnim prstenima, razinu po razinu: na svakoj razini alat uranja u središtu, radijalni pomaci otvaraju svaki prstenasti pojas, a zadnji prsten završno obrađuje stijenku. Strategija **Helical** reže cilindrično upuštenje ili rupu promjera do dvostrukog promjera alata bez poniranja (vidi dolje). Odaberite obradu provrta umjesto ciklusa izbušivanja u operaciji bušenja kada nema bušaće šipke odgovarajuće veličine.

**Odabir:** rupe, pronađene pomoću **Detect holes**.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Dubina reza (korak zavojnice za Helical) | 5 |
| Visine | Bottom Z | vlastito dno svake rupe |
| Prolazi | Strategija | Rings (razinu po razinu) |
| Prolazi | Ponovljeni završni prolaz (samo Helical) | isključeno |
| Prolazi | Početak prolaza (samo Rings) | Auto |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Tolerancija | 0.01 |

**Pass starts at** određuje redoslijed prstenova na svakoj razini. **Auto** reže od središta prema van i završava na stijenci. Rupa nema unutarnju stijenku, pa **Inside** daje isti redoslijed. **Outside** najprije reže prsten uz stijenku, a zatim napreduje prema središtu. Svaka razina i dalje počinje uranjanjem u središtu.

**Česta odbijanja:** "boring needs at least one hole" (izbušivanje zahtijeva barem jednu rupu); "clearance plane below a hole entry" (sigurnosna ravnina ispod ulaza u rupu).

Kod slijepe rupe razmak prstenova određuje se prema dosegu rezača na dnu, tako da torusno glodalo ne ostavlja unutarnji greben na dnu. Male rupe zadržavaju jedan prsten kada se njegovi pojasevi na dnu spajaju. Plan koji zahtijeva više od 4,096 (četiri tisuće devedeset šest) prstenova odbija se prije generiranja; provjerite veličine rupe i alata.

Stranica operacije Bore ima grupu **Entry**: poniranje (zadano), **Ramp** ili **Helix**. Kutovi prilazne rampe i zavojnice ograničavaju svako spuštanje. Ulaz po rampi ili po zavojnici radi sve do provrta koji je 0.025 mm širi od alata. Ulaz Arc odbija se uz poruku koja ga imenuje.

Ulaz **Ramp** operacije Bore ide cik-cak duž prvog radijalnog pomaka. Nezadani kut ulaza znači 3 stupnja. Zaseban kut spojnog pomaka ne čini ga strmijim. Ako je taj radijalni pomak prekratak, putanja alata navodi da se kosi ulaz zamjenjuje poniranjem s posmakom poniranja; povratno spuštanje na prsten također je navedeno u napomenama o ulazu.

### Strategija Helical

Postavite **Strategy** na **Helical** na kartici Passes. Za svaki provrt alat se pomiče iznad provrta na sigurnosnoj visini i spušta se na visinu poniranja iznad materijala. Zatim reže jednu neprekinutu zavojnicu, s reznim rubom glodala na gotovoj stijenci, od te visine do dna provrta. Na dnu napravi jedan puni ravni krug kako bi uklonio stepenicu koju ostavlja rampa. Zatim se odmiče od stijenke prema središtu i povlači se. **Spring pass** dodaje drugi krug na dnu bez dodatne dubine. Kod prolaznog provrta zavojnica se nastavlja ispod dna za iznos proboja.

Kartica Heights dubinu reza naziva **Helix pitch**: to je spuštanje po svakom okretaju zavojnice. **Climb milling** na kartici Feeds određuje smjer (istosmjerno glodanje je suprotno od kazaljke na satu, G3). Zavojnica koristi posmak rampe s kartice Lead-in ako ga zadate, a inače posmak rezanja. Kada je na kartici Lead-in uključeno ograničenje **Engagement**, posmak zavojnice i posmak prvog kruga na dnu skaliraju se prema tom ograničenju, i to je navedeno u napomenama putanje alata. Ponovljeni završni prolaz zadržava posmak rezanja. Spojni pomaci među razinama s kartice Lead-in ne primjenjuju se jer zavojnica nema razina.

Jedna zavojnica očisti dno samo kada unutarnji rub glodala dosegne središte. S ravnim vretenastim glodalom najveći je provrt jednak dvostrukom promjeru alata (uvećano za dvostruki dodatak za obradu): vretenasto glodalo Ø6 reže provrte do Ø12. **Detect holes** preskače širi provrt i imenuje ga. Za takav provrt upotrijebite strategiju Rings ili veći alat.

Glodalo koje ne reže preko središta ima na svojoj osi neobrezanu jezgru (četvrtina njegova promjera, isto pravilo kao i za poniranje). Zavojnica reže os provrta samo kada krug na stijenci ostaje barem toliko udaljen od nje, pa je najmanji provrt za takvo glodalo jednak njegovu promjeru uvećanom za polovicu promjera (uvećano za dvostruki dodatak za obradu): Ø9 s vretenastim glodalom Ø6. Alat koji reže preko središta nema takvo ograničenje.

**Pass starts at** ne primjenjuje se na strategiju Helical jer jedna zavojnica po provrtu nema redoslijed prstenova. Ostavite ga na **Auto**.

Primjer: cilindrično upuštenje M6, Ø11 x 7 duboko, s ravnim vretenastim glodalom Ø6 i korakom zavojnice od 1 mm. Alat započinje zavojnicu 2 mm iznad materijala (zadana visina poniranja) i napravi devet okretaja do dna. Zatim reže jedan krug na dnu.

**Odbijanja za Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor"; "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (vrijednost je zaokružena naniže, pa je možete upisati onako kako je prikazana). Zavojnica strmija od 15 stupnjeva bliska je poniranju. To se događa u provrtu koji je tek malo širi od alata. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting"; "Pass starts at ... is not available with the Helical strategy".

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
