+++
title = "Posmaci i brzine"
description = "Brzina rezanja, posmak po zubu, zahvat i stanjivanje strugotine te gdje ih CamCraft sprema i ograničava."
weight = 1
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Posmaci i brzine su dva broja koji odlučuju hoće li rez biti brz, čist i izvodiv bez loma: koliko se brzo alat okreće i koliko se brzo kreće.

## Principi

**Surface speed** je brzina kojom se rezna ivica kreće kroz materijal na vanjskom prečniku alata. Zavisi od materijala obratka i materijala alata, a ne od veličine alata. **Posmak po zubu** (`fz`) je količina materijala koju svaki zub uzima po obrtaju. Premali posmak uzrokuje trenje umjesto rezanja i troši reznu ivicu; preveliki je preopterećuje.

Dvije formule koje ih pretvaraju u postavke mašine:

- broj obrtaja vretena: `n = Vc x 1000 / (pi x D)`, pri čemu je `Vc` u m/min, `D` u mm, a `n` u rpm (u colovnim jedinicama `n = Vc x 12 / (pi x D)`, gdje je `Vc` u stopama u minuti, a `D` u colima);
- brzina posmaka: `vf = fz x z x n`, pri čemu je `z` broj zuba.

**Zahvat.** Radijalni zahvat (`ae`, razmak između prolaza) je dio prečnika koji bočno učestvuje u rezu; aksijalni zahvat (`ap`, dubina rezanja) je dubina reza. Velika aksijalna dubina uz mali radijalni zahvat uobičajen je način da se iskoristi cijela dužina reznog dijela alata.

**Stanjivanje strugotine.** Kada je radijalni zahvat manji od polovine prečnika, svaki zub izlazi iz reza prije nego što uzme strugotinu pune debljine. Stvarna strugotina je tanja od `fz`. Za rez s okomitim ramenom taj odnos je `2 x sqrt(r - r^2)`, pri čemu je `r = ae / D`. Da biste zadržali željenu debljinu strugotine pri malim razmacima između prolaza, povećajte programirani posmak za recipročnu vrijednost tog odnosa. Kompenzacija ima granicu: pri vrlo malim razmacima između prolaza faktor naglo raste bez kontrole, pa se zadržava na graničnoj vrijednosti.

**Posmaci pri aksijalnom spuštanju i ulasku pod uglom.** Aksijalno spuštanje opterećuje alat aksijalno, gdje je vretenasto glodalo najslabije, a strugotine ne mogu izaći, pa je posmak pri spuštanju mnogo manji od posmaka pri rezanju. Ulaz pod uglom ili spiralni ulaz raspoređuje spuštanje na dužu putanju.

**Očitavanje reza.** Miran, ravnomjeran zvuk je ispravan. Vrištanje ili podrhtavanje znači da su brzina ili zahvat pogrešni. Strugotine trebaju izlaziti kao čisti, ravnomjerno obojeni uvojci. Plave ili tamne strugotine kod čelika, ili istopljene i zavarene strugotine kod aluminija, znače previše toplote za dati posmak. To su znakovi za prve rezove, a ne brojčane vrijednosti.

**Manje kruta mašina** treba manji zahvat i manji posmak prije nego što zatreba manju brzinu. Smanjenje radijalnog zahvata obično je prva promjena.

## Šta radi CamCraft

Na kartici **Feeds** operacije:

- **Spindle speed** se prikazuje i može uređivati kao rpm ili kao brzina rezanja na prečniku alata: m/min u milimetarskom dokumentu, površinske stope u minuti (SFM) u colovnom. Brzina je zapisana uz alat.
- **Feed** i **Plunge feed** su zasebni brojevi u operaciji.
- **Climb milling** je potvrdni okvir (pogledajte [Strategija putanje alata](@/guide/fundamentals/toolpath-strategy.md)).
- Grupa **Cutting data** sadrži materijal obratka iz dokumenta, materijal rezne ivice alata (HSS ili tvrdi metal) i broj zuba. Kada su sva tri podatka navedena, **Suggested** prikazuje početni broj obrtaja (rpm) i posmak prema gornjim formulama. Ništa se ne mijenja dok ne kliknete **Apply suggestion**, a ta primjena je jedan korak koji se može poništiti.
- `camcraft-tools speeds` odbija prečnik alata koji je nula, negativan, nije konačan broj ili je veći od 1000 mm, kao i prečnik toliko mali da broj obrtaja vretena ili posmak izazovu prekoračenje brojčanog opsega. Tada ne ispisuje nikakvu vrijednost. Poruka o odbijanju navodi materijal alata i prečnik. Naredba prihvata prečnik veći od 0 i do 1000 mm. Opcija **Suggest feeds and speeds** u biblioteci alata također odbija prečnik koji nije veći od nule.
- Brojevi u prijedlogu dolaze iz male ugrađene tabele grupa materijala obratka, uključujući metale, plastiku i materijale na bazi drveta za router, s konzervativnim početnim vrijednostima. One su polazna tačka, a ne granica. Prijedlog se drži granice vretena mašine iz postavke. Ako nijedna mašina nije postavljena, drži se granice zadane datoteke s opisom mašine, a to je ona prema kojoj postprocesor provjerava postavku, pa predloženi broj obrtaja (rpm) prolazi kroz postprocesor. Napomene to tada navode ("no machine is mounted on this setup: the post checks it against the default machine file" (na ovoj postavci nije postavljena mašina: postprocesor je provjerava prema zadanoj datoteci s opisom mašine)). Tabela ne pokriva svaku vrstu alata: kada ne može dati prijedlog, to kaže i navodi vrstu alata po imenu.
- Kompenzacija stanjivanja strugotine primjenjuje se samo tamo gdje operacija navodi optimalno opterećenje zahvata. Adaptivno čišćenje to navodi.
- Strugarski alati mogu navesti konstantnu brzinu rezanja i posmak po obrtaju; postprocesor tada upisuje konstantnu brzinu rezanja s ograničenjem maksimalnog broja obrtaja (rpm).

**Ograničenja koja CamCraft provodi.** Prijedlog se ograničava na navedeni raspon vretena i gornju granicu posmaka postavljene mašine, a svako takvo ograničenje navedeno je u prijedlogu. Neovisno o tome, provjera programa ne dopušta da postprocesor obradi operaciju čiji alat radi iznad ili ispod navedenog broja obrtaja (rpm) mašine, kao ni operaciju čija procijenjena snaga vretena premašuje navedenu snagu mašine (samo kada su mašina, materijal, broj zuba i zahvat svi navedeni; CamCraft ne tvrdi ništa na osnovu broja koji nije naveden).

Postavka koja okreće obradak može navesti i **granicu broja obrtaja za stezanje obratka** (dozvoljenu vrijednost stezne glave ili elastične čahure). Pri konstantnoj brzini rezanja gornja granica broja obrtaja (rpm) postaje najniža od granica mašine, alata i stezanja obratka. Pri konstantnom broju obrtaja operacija koja prelazi tu granicu odbija se uz poruku koja je navodi po imenu, a broj obrtaja se ne smanjuje na granicu, jer je rez planiran pri toj brzini. To uključuje struganje na glodalici s dijelom u vretenu, za koje je obavezna dozvoljena vrijednost elastične čahure. Obično glodanje ne okreće obradak. Pogledajte [Postavke](@/guide/set-up/setups.md) i [Stezanje obratka](@/guide/set-up/workholding.md).

CamCraft ne mjeri zvuk ni boju strugotine i ne modelira krutost mašine. Prvi rez je mjesto na kojem saznajete odgovaraju li brojevi.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
