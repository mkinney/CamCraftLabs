+++
title = "Posmaci i brzine"
description = "Brzina rezanja, posmak po zubu, zahvat i stanjivanje strugotine te gdje ih CamCraft sprema i kako ih drži unutar granica."
weight = 1
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Posmaci i brzine dva su broja koji odlučuju hoće li rez biti brz, čist i izvediv bez oštećenja: koliko se brzo alat vrti i koliko se brzo giba.

## Načela

**Surface speed** je brzina kojom se rezna oštrica giba kroz materijal na vanjskom promjeru alata. Ovisi o materijalu obratka i materijalu alata, a ne o veličini alata. **Posmak po zubu** (`fz`) je količina materijala koju svaki žlijeb zahvati po okretaju. Ako je premalen, alat trlja umjesto da reže i oštrica se troši; ako je prevelik, preopterećuje je.

Dvije formule koje ih pretvaraju u postavke stroja:

- broj okretaja vretena: `n = Vc x 1000 / (pi x D)`, gdje je `Vc` u m/min, `D` u mm, a `n` u rpm (u colnim jedinicama `n = Vc x 12 / (pi x D)`, gdje je `Vc` u stopama u minuti, a `D` u inčima);
- brzina posmaka: `vf = fz x z x n`, gdje je `z` broj zubi.

**Zahvat.** Radijalni zahvat (`ae`, bočni pomak) govori koliki je dio promjera bočno u rezu; aksijalni zahvat (`ap`, dubina po koraku) govori koliko je rez dubok. Velika aksijalna dubina uz mali radijalni zahvat uobičajen je način da se iskoristi cijela duljina rezne oštrice.

**Stanjivanje strugotine.** Kada je radijalni zahvat manji od polovice promjera, svaki žlijeb izlazi iz reza prije nego što odreže strugotinu pune debljine. Stvarna strugotina tanja je od `fz`. Za rez s okomitim ramenom omjer je `2 x sqrt(r - r^2)`, gdje je `r = ae / D`. Da biste pri malim bočnim pomacima zadržali predviđenu debljinu strugotine, povećajte programirani posmak za recipročnu vrijednost tog omjera. Kompenzacija ima granicu: pri vrlo malim bočnim pomacima faktor nekontrolirano raste, pa se ograničava.

**Posmaci pri poniranju i kosom ulazu.** Poniranje opterećuje alat aksijalno, gdje je vretenasto glodalo najslabije, a strugotine ne mogu izaći, pa je posmak poniranja mnogo manji od radnog posmaka. Kosi ulaz ili ulaz po zavojnici raspoređuje spuštanje na dulju putanju alata.

**Čitanje reza.** Postojan, ujednačen zvuk znači da je sve u redu. Cviljenje ili podrhtavanje znači da su brzina ili zahvat pogrešni. Strugotine trebaju izlaziti kao čisti, ujednačeno obojeni uvojci. Plave ili tamne strugotine kod čelika, odnosno rastaljene, zavarene strugotine kod aluminija, znače previše topline za zadani posmak. To su znakovi za prve rezove, a ne brojčane vrijednosti.

**Manje krutom stroju** potrebni su manji zahvat i manji posmak prije nego manja brzina. Smanjenje radijalnog zahvata obično je prva promjena.

## Što CamCraft radi

Na kartici **Feeds** operacije:

- **Spindle speed** se prikazuje i može se uređivati kao rpm ili kao brzina rezanja preko promjera alata: m/min u milimetarskom dokumentu, površinske stope u minuti (SFM) u colnom. Ta je brzina pohranjena u alatu.
- **Feed** i **Plunge feed** zasebne su vrijednosti u operaciji.
- **Climb milling** je potvrdni okvir (pogledajte [Strategija putanje alata](@/guide/fundamentals/toolpath-strategy.md)).
- Grupa **Cutting data** sadrži materijal obratka iz dokumenta, materijal oštrice alata (HSS ili tvrdi metal) i broj žljebova alata. Kada su navedena sva tri podatka, **Suggested** prikazuje početni rpm i posmak iz gornjih formula. Ništa se ne mijenja dok ne kliknete **Apply suggestion**, a primjena je jedan korak koji se može poništiti.
- `camcraft-tools speeds` odbija promjer alata koji je nula, negativan, nije konačan ili je veći od 1000 mm, kao i promjer toliko malen da broj okretaja vretena ili posmak uzrokuju preljev. Tada ne ispisuje nikakvu vrijednost. Poruka o odbijanju navodi materijal alata i promjer. Naredba prihvaća promjer veći od 0 i do 1000 mm. Funkcija **Suggest feeds and speeds** u biblioteci alata također odbija promjer koji nije veći od nule.
- Brojevi u prijedlogu dolaze iz male ugrađene tablice grupa materijala obratka, koja uključuje metale, plastiku i materijale na bazi drva za glodalice, s konzervativnim početnim vrijednostima. One su polazište, a ne granica. Prijedlog se drži granice vretena stroja iz tog stezanja. Ako nijedan stroj nije postavljen, drži se granice zadane datoteke s opisom stroja, a to je ona prema kojoj postprocesor provjerava stezanje, pa predloženi rpm prolazi postprocesiranje. Napomene to tada i navode ("no machine is mounted on this setup: the post checks it against the default machine file" (na ovom stezanju nije postavljen stroj: postprocesor ga provjerava prema zadanoj datoteci s opisom stroja)). Tablica ne pokriva svaku vrstu alata: kada ne može dati prijedlog, to kaže i navodi vrstu po imenu.
- Kompenzacija stanjivanja strugotine primjenjuje se samo kada operacija navodi optimalno opterećenje zahvata. Adaptivno čišćenje ga navodi.
- Tokarski alati mogu navesti konstantnu brzinu rezanja i posmak po okretaju; postprocesor tada zapisuje konstantnu brzinu rezanja s ograničenjem najvećeg broja okretaja.

**Granice koje CamCraft nameće.** Prijedlog se ograničava na raspon broja okretaja vretena i najveći posmak koje navodi postavljeni stroj, a svako je ograničenje navedeno u prijedlogu. Neovisno o tome, programska provjera odbija postprocesirati operaciju čiji alat radi iznad ili ispod broja okretaja koji navodi stroj, kao i operaciju čija procijenjena snaga na vretenu premašuje navedenu snagu stroja (samo kada su navedeni stroj, materijal, broj zubi i zahvat; CamCraft ne tvrdi ništa na temelju broja koji nije naveden).

Stezanje u kojem se obradak vrti može navesti i **ograničenje broja okretaja steznog pribora** (nazivnu vrijednost stezne glave ili stezne čahure). Pri konstantnoj brzini rezanja gornja granica broja okretaja postaje najniža od granica stroja, alata i steznog pribora. Pri konstantnom broju okretaja operacija koja prelazi tu granicu odbija se uz poruku koja je imenuje, a broj okretaja se ne ograničava, jer je rez planiran pri toj brzini. To uključuje tokarenje na glodalici s izratkom u vretenu, za koje je potrebna nazivna vrijednost stezne čahure. Pri uobičajenom glodanju obradak se ne vrti. Pogledajte [Stezanja](@/guide/set-up/setups.md) i [Stezni pribor](@/guide/set-up/workholding.md).

CamCraft ne mjeri zvuk ni boju strugotine i ne modelira krutost stroja. Tek na prvom rezu saznajete odgovaraju li brojevi.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
