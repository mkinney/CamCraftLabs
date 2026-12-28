+++
title = "Višeosne operacije"
description = "Jedan odjeljak za svaku višeosnu vrstu: čemu služi, njene ključne postavke i zadane vrijednosti, šta bira, provjere dosega i sudara i odbijanja na koja ćete najvjerovatnije naići."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica je referenca za vrste u grupi **Multi-axis** na traci [operacija](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough i Multi-Axis Deburr. Za same kartice i šta se bira klikom pogledajte tu stranicu; za to šta odbijanje općenito znači pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Dužine su u mm (inči u dokumentu u inčima), posmaci u mm/min (in/min), uglovi u stepenima. Zadane vrijednosti u nastavku su one s kojima počinje novokreirana operacija: posmak 1200, posmak pri poniranju 300, istosmjerno glodanje uključeno, sigurnosna visina 25 iznad vrha pripremka, gornja granica na vrhu modela, donja na dnu modela, dubina rezanja po prolazu 5, razmak između prolaza 3 i tolerancija 0.05. Operacija kojoj je promijenjen tip zadržava brojeve koje je već imala; promjena tipa iz indeksirane (3+2) operacije uklanja njeno zakretanje.

Plava prikazuje hod operacije; isprekidana narandžasta prikazuje prilaz i odmicanje alata; siva prikazuje obradak. Ove sheme nisu generisane NC putanje i nisu u mjerilu.

## Šta je zajedničko svim višeosnim vrstama

**Alat.** Vrste za završnu obradu i grubu obradu navedene u nastavku koriste loptasto glodalo. Rotary Parallel, Rotary Flow i Rotary Guided prihvataju i ravno vretenasto glodalo ili torusno glodalo, ali NC program s jednim od njih još ne može proći kroz postprocesor (pogledajte [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) i [Rotary Guided](#rotary-guided)). Multi-Axis Deburr umjesto toga koristi glodalo za obaranje ivica. Pogrešan alat se odbija uz navođenje njegovog imena.

**Položaj alata: prednji nagib, bočno zakretanje i maksimalno zakretanje.** Svaka vrsta ima ista tri ugla na svojoj kartici Passes. Zadane vrijednosti su 0 / 0 / 90, osim za Multi-Axis Deburr, čije maksimalno zakretanje počinje od 30 stepeni:

| Postavka | Šta radi |
|---|---|
| Ugao prednjeg nagiba alata | s predznakom, duž posmaka: pozitivan prednji nagib naginje alat prema naprijed u smjeru posmaka, od normale na površinu (od radijalnog smjera kod rotacijskih vrsta). Negativan prednji nagib naginje ga unazad, tako da zaostaje za rezom: to mašinisti nazivaju zaostajanje (lag) |
| Ugao bočnog zakretanja | poprečno na posmak: pozitivna vrijednost naginje kraj vretena udesno od smjera posmaka, gledano s vretena; negativna vrijednost naginje ga ulijevo |
| Maksimalno zakretanje | konus unutar kojeg se vreteno smije otkloniti od normale; gdje površina traži više, nagib se svodi na ivicu konusa |

Datoteka projekta i MCP zadržavaju pohranjeno ime `lag_deg` za bočno zakretanje, tako da stariji projekti i skripte zadržavaju svoje vrijednosti. Multi-Axis Deburr je drugačiji: njegov prednji nagib i **Tool lag angle** naginju duž kretanja, a alat se pri vođenju naginje za prednji nagib umanjen za zaostajanje ([Multi-Axis Deburr](#multi-axis-deburr)).

Centar kugle se ne pomjera kada se alat nagne: položaj alata određuje u kojem smjeru je usmjereno vreteno, a ne gdje pada rez. Vrste s loptastim alatom provjeravaju svoje rezove u odnosu na model kao kuglu povučenu duž putanje, unutar tolerancije te vrste. Multi-Axis Deburr umjesto toga provjerava svoj konus, dršku i držač alata.

**Napomene osnovnog plana.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf i Multi-Axis Rough najprije planiraju tačke reza, a zatim na njima postavljaju alat. Putanja s postavljenim alatom zadržava napomene tog plana, na prvom mjestu i istim redoslijedom, tako da se napomena, kao što je odbijeni uzorak ili neobrađena strma bočna površina, prikazuje u statusnoj liniji i na operaciji te se ne gubi kada se alat postavi.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour i Multi-Axis Rough; zadano isključeno). Tamo gdje bi drška postavljenog alata dodirnula dio, dolazi do zakretanja vretena na najbliži slobodni ugao unutar konusa maksimalnog zakretanja; pozicije se nikad ne pomjeraju. Tamo gdje nijedan ugao u konusu ne daje slobodan prolaz, generisanje se zaustavlja: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (drška alata dodiruje dio na tom pomaku putanje i nijedan položaj unutar konusa maksimalnog zakretanja to ne rješava: proširite konus, skratite alat ili isključite izbjegavanje drške). Kada je prekidač isključen, dršku koja dodiruje dio i dalje otkriva provjera na ulazu u postprocesor.

**Zakretanja položaja alata izvode se u slobodnom prostoru, izvan materijala.** Promjena položaja veća od 30 stepeni između pomaka ispod sigurnosne ravni se odbija ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (odbijeno: toliko veliko zakretanje položaja izvodi se u slobodnom prostoru, nikad tokom reza)); umjesto toga, povezni pomaci odmiču alat, zakreću ga i ponovo ga spuštaju.

**Mašina mora moći zauzeti taj položaj.** Pomak s nagnutim alatom zahtijeva mašinu s obrtnim osama za zakretanje. Provjera mašine odbija svaki pomak koji postavljena mašina ne može izvesti i imenuje ga u poruci: "move ... tilts the tool; <machine> states no tilting rotary" (pomak zakreće alat; mašina nema navedenu obrtnu osu za zakretanje), "move ... commands B ... deg; <machine> states no B axis" (pomak zadaje B, a mašina nema navedenu osu B), "move ... commands A ... deg, the travel is ..." (pomak zadaje A izvan navedenog hoda). Mašina čija se jedina obrtna osa okreće oko X (sto kao 4th osa) ocjenjuje se preko te jedne ose: "<machine>'s only rotary, A about X, cannot reach that pose" (jedina obrtna osa, A oko X, ne može postići taj položaj). Ugrađena mašina **Tilt-head 5-axis** može zauzeti te položaje; obični VMC ne može, pa višeosne poslove propuštajte kroz postprocesor s mašinom koja ima navedene svoje obrtne ose.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Prikaz waterline prolaza s nagnutom osom alata.](../../../operation-paths.svg#Contour5D)

**Namjena:** završna obrada strmih stijenki waterline prstenima, s alatom nagnutim od stijenke. Odaberite je umjesto waterline obrade operacije 3D Finish kada bi držač alata ili drška pri vertikalnom položaju strugali po dubokoj stijenci.

**Odabiri:** nema; prstenovi obuhvataju cijeli model.

Ide samo po vanjskoj strani modela. Tamo gdje njen Z pojas nailazi na unutrašnju stijenku koja je otvorena odozgo (prolazni prozor, rupa ili džep), ta stijenka bi ostala neobrađena, pa operacija odbija taj nivo i u poruci navodi Z te X Y otvora: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ..." (ide samo po vanjskoj strani modela: na tom Z njen pojas nailazi na unutrašnju stijenku). Pomjerite pojas (Top Z i Bottom Z) izvan otvora ili obradite unutrašnju stijenku operacijom 2D Contour ili 2D Pocket. Otvor u koji alat ne može ući odozgo (džep otvoren samo odozdo) ne odbija se.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Clearance Z / Top Z / Bottom Z | Top je ravan prvog prstena, Bottom ravan posljednjeg nivoa |
| Visine | Skok ispod sigurne visine (Retract Z) | isključeno |
| Prolazi | Nagib unaprijed / bočno zakretanje / maks. zakretanje | 0 / 0 / 90 |
| Prolazi | Izbjegavanje sudara drške | isključeno |
| Prolazi | Visina neravnina | 0.05: nivoi se spuštaju za 2 x sqrt(radijus alata x visina neravnina) |
| Posmaci | Posmak / posmak pri spuštanju / istosmjerno glodanje | 1200 / 300 / uključeno |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Prikaz paralelnih prolaza po površini s nagnutom osom alata.](../../../operation-paths.svg#Parallel5D)

**Namjena:** rasterska završna obrada otvorenih površina, blagog do umjerenog nagiba, s nagnutim alatom. Odaberite je umjesto paralelne putanje operacije 3D Finish kada nagib alata unaprijed drži kuglu dalje od njenog mrtvog centra na približno ravnim površinama.

**Odabiri:** nema; pokriva cijeli model.

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Razmak između prolaza | Automatski: iz visine neravnina i alata po zakonu neravnina, pomnoženo kosinusom nagiba |
| Prolazi | Nagib unaprijed / bočno zakretanje / maks. zakretanje | 0 / 0 / 90 |
| Prolazi | Izbjegavanje sudara drške | isključeno |
| Prolazi | Visina neravnina | 0.05 |
| Posmaci | Posmak / posmak pri spuštanju / istosmjerno glodanje | 1200 / 300 / uključeno |

Razmak između prolaza koji sami unesete je razmak na ravnoj površini; na kosini prati kosinus nagiba terena.

5-Axis Parallel prihvata početnu tačku i tačku izlaska. Rez počinje u uglu rastera najbližem početnoj tački. Posljednji prolaz završava u uglu najbližem tački izlaska. Odabir u čijoj blizini nema nijednog ugla odbija se uz poruku koja ga imenuje.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Prikaz prolaza po zakrivljenoj površini koji prate smjer površine.](../../../operation-paths.svg#Flow5D)

**Namjena:** linije operacije 5-Axis Parallel, ali koje prate vlastiti smjer najmanje zakrivljenosti površine umjesto ravnog rastera. Odaberite je na stopljenim, široko zakrivljenim površinama gdje ravne linije presijecaju tok; na ravnim površinama rez se izvodi ravnim prolazima. Postavke i zadane vrijednosti iste su kao kod operacije 5-Axis Parallel; smjer se očitava iz modela, ne zadaje se.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Prikaz nagnutog alata koji prati odabrani prostorni lanac.](../../../operation-paths.svg#MultiAxisContour)

**Namjena:** vođenje kugle po odabranim ivicama modela, gdje god se nalazile, s nagnutim alatom: skošenje ili praćenje krive duž 3D ivice. Odaberite je umjesto operacije 2D Trace kada ivica ne leži u jednoj ravni.

**Odabiri:** jedan ili više lanaca ivica na kartici Geometry. Nova operacija ne pravi nikakav rez dok se ne odaberu lanci: "multi-axis contour needs at least one picked edge chain of two distinct points" (višeosna konturna obrada zahtijeva najmanje jedan odabrani lanac ivica s dvije različite tačke).

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Clearance Z / Top Z / Bottom Z | prozor obrade; lanac izvan njega se odbija, nikad se ne odsijeca |
| Prolazi | Nagib unaprijed / bočno zakretanje / maks. zakretanje | 0 / 0 / 90 |
| Prolazi | Izbjegavanje sudara drške | isključeno |
| Prolazi | Tolerancija | 0.05 (samo dozvoljeno odstupanje pri provjeri; ne stvara ništa) |
| Posmaci | Posmak / posmak pri spuštanju / istosmjerno glodanje | 1200 / 300 / uključeno |

**Česta odbijanja:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (višeosna konturna obrada zahtijeva loptasti alat, a navedeni alat je druge vrste); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (odabrani lanac je izvan prozora: proširite Top/Bottom u Part Z ili ponovo odaberite); "multi-axis contour found no model to ride" (višeosna konturna obrada nije našla model po kojem bi išla).

## Swarf

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Prikaz prolaza duž pravčaste bočne površine s nagnutim alatom.](../../../operation-paths.svg#Swarf)

**Namjena:** završna obrada pravčastih bočnih površina (površina koje su ravne u jednom smjeru, kao što je stijenka s izvlačnim nagibom) prolazima duž izvodnice. Odaberite je na pravčastim stijenkama; dvostruko zakrivljene površine posao su za 5-Axis Parallel.

**Odabiri:** nema; izvodnica se očitava iz modela.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Clearance Z / Top Z / Bottom Z | Top je ravan prve linije, Bottom ravan posljednje |
| Prolazi | Razmak između prolaza | Automatski: po zakonu neravnina, poprečno na izvodnicu |
| Prolazi | Nagib unaprijed / bočno zakretanje / maks. zakretanje | 0 / 0 / 90 |
| Prolazi | Visina neravnina | 0.05 |
| Posmaci | Posmak / posmak pri spuštanju / istosmjerno glodanje | 1200 / 300 / uključeno |

![Nesiguran primjer petoosne swarf obrade u programu CamCraft s crvenim putanjama sudara duž cilindrične lopatice](../../../images/guide/op-multiaxis-swarf.png)

**Nesiguran primjer — ne propuštajte ga kroz postprocesor i ne obrađujte.** U `examples/guide-multiaxis.camproj`, operacija `Swarf1` ima **1197 upozorenja o udaru drške** (drška ili držač alata siječe materijal), **19 upozorenja o udaru pri zakretanju** (sklop alata siječe materijal tokom promjene položaja), **9 upozorenja o brzom hodu kroz pripremak** (pomaci brzim hodom ulaze u preostali materijal) i **6 upozorenja o brzom hodu u dio** (alat dodiruje dio pri pomaku brzim hodom). Crvene putanje prikazuju to nesigurno stanje; ovo nije provjereni recept za swarf obradu. Postprocesor odbija projekat i imenuje te sudare. To odbijanje je ispravno. Prije upotrebe ove postavke uklonite grubom obradom pripremak koji smeta i odaberite sklop alata s dovoljnim dosegom da zaobiđe dio. Ispravite nagib unaprijed ili bočno zakretanje, ili podijelite i preorijentišite prolaze tamo gdje sklop ne može zaobići bočnu površinu. Postavite sigurne visine i visine odmicanja tako da se pomaci brzim hodom i promjene položaja izvode daleko od preostalog pripremka, dijela i steznih naprava. Ponovo generišite putanju alata i prije postprocesora ili obrade provjerite da ispravljena operacija nema upozorenja o udaru drške, brzom hodu kroz pripremak, udaru pri zakretanju ni o neželjenom zasijecanju. Program s nagnutim alatom za koji simulacija pripremka javlja "not judged" (nije ocijenjeno) ne znači da je prošao sigurnosnu provjeru; pogledajte [Provjere](@/guide/multi-axis/checks.md).

**Česta odbijanja:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (nema izvodnice koju bi pratio: ova površina je približno jednako zakrivljena u svim smjerovima; dvostruko zakrivljene površine posao su za paralelnu ili Scallop obradu); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (izvodnica ovog modela ide duž Z, to su vertikalne stijenke: njihove bočne površine pripadaju waterline prstenima, što je posao za konturnu obradu); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (izvodnica se zakreće preko područja i nijedan jedinstven ravni smjer prolaza je ne prati: podijelite pravčaste površine ili izvedite završnu obradu paralelnom obradom); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (mreža je pregruba da bi se izvodnica igdje vidjela: usitnite je ili izvedite završnu obradu paralelnom obradom).

Svako izlazno podizanje s polegnutim alatom dokazuje se tačnim proračunom udaljenosti za zapreminu koju alat prebriše. Brzi hod pri odmicanju koji se ne može podići pravo gore najprije se udaljava duž normale u tački dodira.

## Advanced Swarf

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Prikaz uzastopnih grubih i finih prolaza duž pravčaste bočne površine.](../../../operation-paths.svg#AdvancedSwarf)

**Namjena:** Swarf koji se izvodi od grubog prema finom. Svaki prolaz grube obrade dopušta četverostruko veću vrijednost Cusp height (visina neravnina) i udvostručuje razmak; posljednji prolaz pravi rez do vrijednosti Cusp height koja je unesena u operaciji. Odaberite ga umjesto operacije Swarf kada bi jedan prolaz odjednom uzimao previše.

Postavke su kao kod operacije Swarf, uz **Pass count** na kartici Passes: 2 kod nove operacije, od 1 do 4 (panel ograničava vrijednost na taj raspon). Odbijanja su kao kod operacije Swarf.

## Rotary Contour

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Prikaz kružnih prolaza oko prilagođene ose rotacije.](../../../operation-paths.svg#RotaryContour)

**Namjena:** završna obrada tokarenog obratka prstenima oko njegove ose, s alatom nagnutim u odnosu na radijalni smjer. Osa se uzima iz postavke **Rotation axis** operacije, inače iz postavljene mašine, inače iz prilagođavanja modelu. Odaberite je za dio koji stoji na svojoj osi; šipka koja leži vodoravno posao je za Rotary Parallel. Ikone operacija Rotary Contour i Rotary Parallel na alatnoj traci prikazuju tu razliku: uspravnu osu dijela Z i vodoravnu osu dijela X.

**Odabiri:** nema.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Clearance Z / Top Z / Bottom Z | preslikava se na položaje duž prilagođene ose: Top gdje obrada počinje, Bottom gdje završava |
| Visine | Sigurnosni radijus | isključeno; dok je uključeno, radijus određuje brzi hod i povezne pomake, a uz Clearance Z stoji napomena. Držite Clearance Z iznad obratka: vrijednost ispod njega može promijeniti program. Top Z i Bottom Z ostaju: to su položaji duž ose |
| Prolazi | Nagib unaprijed / bočno zakretanje / maks. zakretanje | 0 / 0 / 90, u odnosu na radijalni pravac |
| Prolazi | Visina neravnina | 0.05: položaji se raspoređuju po zakonu neravnina |
| Prilaz alata / odmicanje alata | Prilaz alata i odmicanje / radijus luka prilaza | None: radijalno spuštanje alata na ulazu i radijalno podizanje na izlazu (Tangential postavlja početni radijus od 2 mm) |
| Posmaci | Posmak / posmak pri spuštanju / istosmjerno glodanje | 1200 / 300 / uključeno |

**Lead in / Lead out.** Kada je **Lead in/out** postavljeno na **Tangential**, svaki prolaz (svaki prsten u operaciji Rotary Contour) u koji se ulazi radijalnim spuštanjem prilazi dijelu po polukrugu čiji je radijus **Lead arc radius**, tangentno na prolaz na njegovom početku. Svaki prolaz koji se napušta radijalnim podizanjem odmiče se po zrcalnom polukrugu. Krug leži u ravni koju čine prolaz i radijalni pravac, pa se spuštanje zaustavlja dva radijusa od dijela. Alat tokom prilaza i odmicanja zadržava istu orijentaciju, pa se obrtna osa ne okreće. Svaki prilaz i svako odmicanje provjerava se prema dijelu istom provjerom razmaka kugle kao i prolazi, i mora ostati ispod radijusa povlačenja alata (Retract). Uz **Stock to leave** u operaciji Rotary Parallel, provjera uzima kuglu, dršku i držač alata uvećane za tu vrijednost, pa i prilaz i odmicanje čuvaju dodatak za obradu. Uz stavke **Do not touch** u operaciji Rotary Parallel, svaki prilaz i odmicanje moraju poštovati i njihov siguran razmak. Uz alat koji ne reže centrom, prilaz koji bi se spuštao u pripremak se ne upisuje. Prilaz ili odmicanje koje ne prođe provjeru se izostavlja: taj prolaz zadržava svoje spuštanje ili podizanje, a napomena navodi prolaz i razlog. Napomene navode i broj upisanih prilaza i odmicanja. Povezni pomak koji nije radijalan ne dobija prilaz ni odmicanje, na primjer aksijalni povezni pomaci uspravnog dijela bez radijalnih visina. Radijus koji nije broj veći od 0 odbija se, a poruka ga navodi po imenu. U operaciji Rotary Parallel, prilaz Tangential također se odbija uz poruku koja ga imenuje ako se koristi ravno vretenasto glodalo ili torusno glodalo ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), kao i zajedno s postavkom **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): isključite prilaz i odmicanje za nivoe grube obrade ili ostavite dubinu rezanja praznom. **None** je program bez prilaza i odmicanja, nepromijenjen.

**Resolved rotation axis.** Na kartici **Passes** operacije Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided prikazuju **Resolved rotation axis** s njenim izvorom (**Stated by operation**, **Stated by machine** ili **Fitted from model**), **Axis point (setup frame)** i **Axis direction**. Ti redovi čitaju trenutni nacrt i koriste isti postupak određivanja ose kao i generisanje. Prikazuju **Unavailable** kada taj postupak ne može dati pravac.

**Česta odbijanja:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds"; "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work"; "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel".

**Dio koji nije rotacioni oblik.** Na zadanoj obrtnoj liniji (vlastitoj osi operacije ili osi mašine), Rotary Contour prstenima izvodi završnu obradu ovalnog ili režnjevitog dijela, ili dijela sa zaravnjenim stranama. Na svakom aksijalnom položaju kugla jednom obiđe oko dijela, spuštena na njega duž radijalnog pravca, a provjera prebrisanog prostora kugle dokazuje svaki pomak. Prsten se prekida tamo gdje radijalno postavljena kugla ne može završiti obradu: na licu na ekvatoru kugle, na mjestu tanjem od kugle ili tamo gdje je zadana drška ili držač alata na manje od 0.5 mm od dijela. Napomena navodi svaku vrstu prekida s njegovim aksijalnim položajima i materijalom koji tu ostaje. Provjera (verify) ne prijavljuje prolaz koji nedostaje, zato taj preostali materijal završno obradite drugom operacijom. Na takvom dijelu ugao nagiba unaprijed (lead), bočno zakretanje, radijalni pojas, odabrana lica i stavke Do not touch odbijaju se, a poruka ih navodi po imenu. Svaki zatvoreni prsten okrene osu A za jedan puni okretaj u istom smjeru, pa se A namotava, prsten za prstenom, a sljedeća operacija je odmotava. To produžava vrijeme ciklusa: pri brzini ose A od 360 stepeni u minuti svaki prsten traje najmanje jednu minutu. Napomena u programu navodi okretaje.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Visinski cilindri obrtnih vrsta operacija

Visina koja je radijus oko ose rotacije prikazuje se u 3D pogledu kao providan cilindar oko te ose. Ima boju svoje visine (Clearance, Retract, Top, Bottom), krug na svakom kraju, linije po dužini, blagu ispunu i oznaku s imenom. Počinje malo prije pripremka i završava malo iza njega. Bez pripremka proteže se preko cijelog modela.

- U operacijama Rotary Contour, Rotary Parallel i Rotary Offset cilindar stoji tamo kuda ide **vrh alata**. Visina bez radijusa je Z vrijednost i prikazuje se kao ravna ravan. Dok je **Clearance radius** uključen, pomaci u brzom hodu koriste taj radijus, a ne Clearance Z iznad njega na stranici.
- U operaciji Rotary Parallel uz **Stock to leave**, pomaci u brzom hodu i povezni pomaci nalaze se dalje od cilindra za iznos dodatka za obradu. Na primjer, uz dodatak od 0.5 mm, cilindar Clearance na 16.2 mm ima pomake u brzom hodu na 16.7 mm.
- U operacijama Rotary Flow i Rotary Guided cilindar stoji tamo kuda ide **centar kugle**. Oznaka s imenom i legenda visina navode "(ball center)" (centar kugle).
- U operacijama Rotary Contour i Rotary Parallel povezni pomaci prelaze na manjem od ta dva radijusa. Ako tu postavite Retract iznad Clearance, njegov cilindar prikazuje se na radijusu Clearance.
- Cilindar prati vrijednost dok je uređujete. Legenda visina prikazuje vrijednost s oznakom "R".
- Klik prolazi kroz cilindar do dijela. Cilindar ne mijenja nijednu putanju alata.
- Ako pogled ne prikazuje cilindar, osa ili radijus se ne mogu očitati. Na primjer, "Stock OD" zahtijeva pripremak.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Prikaz prolaza duž šipke na uzastopnim obrtnim položajima.](../../../operation-paths.svg#RotaryParallel)

**Namjena:** završna obrada tokarene šipke prolazima duž njene prilagođene ose, raspoređenim po obimu. Odaberite je za šipku koja leži na stolu.

Postavke su kao u operaciji Rotary Contour (uključujući napomenu o **Clearance radius** na kartici Heights), uz dodatak postavke **Stepover** (Auto: po zakonu neravnina, po obimu; vrijednost koju sami unesete je razmak po obimu). Njene visine čitaju se kao radijusi oko ose šipke. 3D pogled prikazuje postavljeni radijus kao providan cilindar (vidi [Visinski cilindri](#height-cylinders-of-the-rotary-kinds)).

**Alat.** Loptasto glodalo, ravno vretenasto glodalo ili torusno glodalo. Posljednja dva prate prolaze kugle, pri čemu se svaka tačka pomjera prema van dok stvarni rezač ne nalegne na dio.

> Program s ravnim vretenastim glodalom ili torusnim glodalom **još se ne može obraditi postprocesorom**. Provjera pronalazi neželjeno zasijecanje stvarnog rezača, ali ne mjeri materijal koji rezač ostavlja, pa se izlaz iz postprocesora odbija. Kao alat za dio koji želite rezati koristite loptasto glodalo.

Uz ova dva alata operacija odbija sljedeće, a poruka to navodi po imenu:

- dio koji nije okrugao;
- dodatak za obradu (stock to leave);
- stavke **Do not touch**;
- ugao nagiba alata unaprijed (lead) ili unazad (lag);
- odabrana lica;
- radijalnu gornju ili donju visinu;
- pripremak koji se nastavlja dalje od kraja modela;
- alat koji ne reže u svom centru (rez centrom), tamo gdje bi mu trebao ulaz u materijal rampom.

**Stock to leave** na kartici Passes (mm, zadano 0) ostavlja radijalni dodatak za obradu na dijelu, kao u operaciji Rotary Flow (tamo vidi [Stock to leave](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Dubina rezanja u operaciji Rotary Parallel

**Stepdown (radial)** na kartici Passes (mm, zadano prazno) izvodi grubu obradu šipke po nivoima istim prolazima kojima se izvodi njena završna obrada, kao u operaciji Rotary Flow (vidi [Dubina rezanja u operaciji Rotary Flow](#stepdown-on-rotary-flow) za nivoe, preskočeni prazan hod, povezne cilindre i **Max passes**). Razlike su sljedeće:

- Prolazi se planiraju jednom, uz vrijednost **Stock to leave** te operacije. Svaki nivo drži te prolaze izvan vlastitog cilindra oko ose rotacije, pa je svaki nivo rasterska putanja završne obrade, podignuta tamo gdje dio leži unutar cilindra.
- Pri preskakanju praznog hoda pripremak se uzima kao cilindar oko pripremka postavke, a ne položaj po položaj. Zato se iznad stepenaste šipke više praznog hoda izvodi radnim posmakom nego u operaciji Rotary Flow, nikada manje. Uz nagib alata unaprijed (lead) ili unazad (lag), pomaci čiji je rez nivo iznad već napravio ponovo se izvode radnim posmakom.
- Svaki nivo duž radijusa ulazi u svaku dionicu u kojoj pravi rez. Zato za obradu s dubinom rezanja treba loptasto glodalo koje reže centrom: alat koji mora ulaziti rampom odbija se, a poruka ga navodi po imenu.
- Niz nivoa uzima svoj vrh iz pripremka postavke, a svoje dno iz dijela. Unesena radijalna visina **Top** ili **Bottom** na kartici Heights odbija se, a poruka je navodi po imenu; Z pojas (Top i Bottom za Part Z) i dalje ograničava prolaze duž šipke. Uz odabrana lica rez svakog nivoa ostaje u području odabranih lica.
- Stavke **Do not touch** zaobilazi samo obrada u jednom prolazu. Dubina rezanja uz bilo koju takvu stavku odbija se uz poruku koja to imenuje: uklonite stavke ili ostavite dubinu rezanja praznom. Ni dio koji nije rotacijskog oblika (prolazi omotavanja) ne prihvata dubinu rezanja.
- Svaki nivo se provjerava u odnosu na dio s planiranim kuglastim alatom. Pored stijenke okrenute poprečno na radijus (bočna strana utora za klin), nivo koji bi se morao izvlačiti unazad u stijenku odbija se uz poruku koja ga imenuje, a takav rez se nikada ne izvodi.
- Prazno polje daje isti program kao i prije, a datoteka projekta ne zapisuje te ključeve. Preko MCP-a postavite `stepdown` i `max_passes` u `params` od `add_operation` ili `edit_operation`. Dubina rezanja koja nije veća od 0, Max passes manji od 1 ili Max passes bez dubine rezanja odbija se kada ih primijenite ili otvorite datoteku.

**Česta odbijanja:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (obradak stoji na svojoj osi - prolazi duž uspravne šipke su njeni prstenovi); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (visina se čita kao radijus oko ose šipke i ne prelazi radijus obratka - povećajte je); "Rotary Parallel: a stepdown needs the setup's stock ..." (dubina rezanja zahtijeva pripremak stezanja); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (dubina rezanja uzima vrh iz radijusa pripremka, a dno iz dijela); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (dubina rezanja ulazi u svaki raspon duž radijusa i zahtijeva kuglasti alat koji reže u centru); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (potrebno je više nivoa nego što dozvoljava max passes - povećajte max passes ili dubinu rezanja); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (dubina rezanja ne uzima u obzir te stavke - uklonite ih na ovoj operaciji ili ostavite dubinu rezanja praznom); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (dubina rezanja reže radijalne nivoe dijela koji se okreće oko svoje ose, a ovaj dio nije rotacija); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes ograničava nivoe dubine rezanja); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (prilaz prolaza još nije provjeren za ravno vretenasto glodalo ni za torusni alat - postavite ga na none) (isto s "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (luk tangencijalnog prilaza provjeren je u odnosu na dio, a ne na materijal koji ostavljaju nivoi - isključite tangencijalni prilaz ili ostavite dubinu rezanja praznom).

**Do not touch** na **Geometry > Boundary** štiti površine modela ili lance ivica, kao kod operacije 3D Finish (za način na koji se prolazi zaustavljaju na njima pogledajte [Rotary Guided](#rotary-guided)).

## Rotary Offset

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Prikaz prolaza grube obrade koji se omotavaju oko struganog obratka.](../../../operation-paths.svg#RotaryOffset)

**Za:** grubu obradu strugane šipke omotavanjem: svaki nivo guli s površine sloj debljine jednog radijalnog primaka, a prolazi su raspoređeni oko šipke. Odaberite je za grubu obradu prije operacije Rotary Contour ili Rotary Parallel.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Clearance Z / Top Z / Bottom Z | položaji duž prilagođene ose; ljestvica nivoa izvodi grubu obradu samo između njih |
| Visine | Sigurnosni radijus | isključeno; dok je uključeno, red Clearance Z je skriven: Rotary Offset ne čita Clearance Z, a njegova vrijednost se vraća kada se radijus isključi. Top Z ostaje: to je položaj duž ose |
| Visine | Dubina rezanja (radijalno) | 5 |
| Prolazi | Razmak između prolaza | 3, kao razvijena dužina luka oko šipke |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Strategija | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Prolazi | Nagib unaprijed / bočno zakretanje / maks. zakretanje | 0 / 0 / 90 |
| Prolazi | Tolerancija | 0.05 (dozvoljeno odstupanje pri provjeri) |
| Prilaz alata / odmicanje alata | Ulaz | Plunge, naniže u radijalnom pravcu (također Ramp, Helix, Arc) |
| Prilaz alata / odmicanje alata | Kraj nivoa | Ravno podizanje (također Arc) |

**Ulaz i kraj nivoa.** Kada je **Entry** postavljen na **Plunge**, svaki nivo počinje radijalnim uronom u pripremak. **Ramp** i **Helix** spuštaju se u svaki nivo duž reza ili oko provrta. Ugao rampe i ugao spirale su stvarni uglovi na vrhu alata, na radijusu svakog nivoa, a ne na razvijenom plaštu, tako da nijedan dio ulaza nije strmiji od ugla koji ste postavili (središte kugle, koje je dalje od ose, ima blaži ugao). Spirala zadana svojim korakom zadržava taj pad po okretu. Ramp bez vlastitog ugla ide cik-cak pod uglom rampe od nivoa do nivoa. Kada je **Entry** postavljen na **Plunge**, ništa se ne preslikava: povezni pomak između nivoa tipa Keep down koji se spušta rampom duž prstena zadržava svoj ugao rampe od nivoa do nivoa, mjeren na razvijenom plaštu. Kada je **Level end** postavljen na **Arc**, svaki nivo završava lukom od četvrtine kruga koji se penje duž njegovog posljednjeg reza, umjesto ravnim podizanjem. Njegov radijus je radijus luka, ili prečnik alata kada radijus luka nije postavljen.

Svaki ulaz i svaki izlazni pomak moraju stati u područje koje je nivo već očistio, ispod sigurnosnog radijusa, i ne smiju zahvatiti dio u programu s orijentacijom alata. Gdje neki od njih ne stane, taj nivo zadržava uron ili ravno podizanje. Statusna linija imenuje nivo po njegovom radijusu i navodi razlog, na primjer "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Ako ulaz ili izlazni pomak dođe preblizu dijelu u programu s orijentacijom alata (kugla, ili alat iznad nje duž svoje orijentacije, nagnut uz bilo koji ugao prednjačenja ili bočno zakretanje: njegovi zubi, drška i držač alata na vlastitim prečnicima, ili nacrtani suženi vrat alata i modelirano tijelo držača alata ako ih ima), svi nivoi koriste uron i ravno podizanje, a statusna linija navodi zašto. Taj program se provjerava na isti način; ako i on ne prođe, operacija se odbija uz oba razloga. **Level end: Arc** dostupan je samo na operaciji Rotary Offset. Preko MCP-a to je parametar operacije `links.approach.level_exit_arc` (`true` za luk). Datoteka projekta zapisuje ovaj ključ samo kada je luk uključen.

Kada je **Strategy** postavljena na **Zigzag**, svaki nivo izvodi završnu obradu svojih stijenki zaključnim prstenom. Time se uklanjaju neravnine između krajeva redova na ravnim površinama i drugim stijenkama okomitim na redove. Prsten koji obuhvata puni okret preskače dvostruke ivice šava, tako da ne pravi rez dvaput po istoj liniji šava. Granica koja ne prelazi preko šava zatvara se normalno. Pregledajte generisanu putanju; ovo ne mijenja dolje navedena odbijanja za šav kod strategije Adaptive.

Omotavanje otvara dio duž jednog šava. Gdje nijedan ugao šava ne prolazi slobodno pored elemenata dijela, na primjer na stepenastom bubnju iz STEP datoteke s džepom omotanim u njegov plašt, omotavanje povlači rez svog šava pravo preko glatkog pojasa vanjskog plašta ili čeonog poklopca, po sredini najšireg takvog pojasa, dalje od svih elemenata. Dio se odbija samo kada neki element ide cijelim krugom, tako da ga svaki ugao zahvata.

**Česta odbijanja:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (rotacijsko omotavanje zahtijeva zatvoreno tijelo, a mreža je otvorena); "at every angle the seam could take (a feature all the way round), ..." (pod svakim uglom koji bi šav mogao zauzeti, element ide cijelim krugom); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (element koji nije strugan prelazi preko šava); "the wrapped work has no radial extent to rough" (omotani obradak nema radijalnu dubinu za grubu obradu); "the height window leaves no station of the work to rough" (visinski opseg ne ostavlja nijedan položaj obratka za grubu obradu).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Prikaz prolaza strategije flow koji postepeno prelaze između dvije odabrane zavojne ivice na struganom rotoru.](../../../operation-paths.svg#RotaryFlow)

**Za:** završnu obradu zavojnog pojasa na tokarenom dijelu, kao što je bok vijčanog rotora ili žlijeb u obliku spirale, u kontinuiranoj 4-osnoj obradi s obrtnom osom. Prolazi postepeno prelaze od jedne odabrane vodeće ivice do sljedeće, tako da svaki prolaz prati zavojnicu. Odaberite je kada prstenovi (Rotary Contour) ili ravni prolazi (Rotary Parallel) presijecaju pojas pod nepovoljnim uglom.

**Odabiri:** jedan ili više lanaca ivica na kartici Geometry: ivice pojasa. Nema Top Z ni Bottom Z: odabrani lanci ograničavaju pojas. Odabrani lanci čitaju se kao jedan uređeni skup:

- Dva lanca daju jedan pojas za obradu između njih.
- Tri ili više lanaca daju po jedan pojas za obradu za svaki susjedni par. Rez po zajedničkom graničnom lancu izvodi se jednom, a ne dvaput.
- Jedan jedini zavojni lanac obrađuje puni okret: njegova druga ivica je sljedeći zavoj istog lanca.
- Lanac koji ide suprotno od svog para prolazi se unazad, i to se navodi u napomenama. Ne morate obrtati odabir.

Rotary Flow odbija skup vodilica u kojem se bilo koja dva vodeća lanca dodiruju ili sijeku, ne samo susjedni. Poruka o odbijanju imenuje te dvije vodilice i tačku presjeka.

**Rotation axis.** Osa se zadaje, a ne samo prilagođava: vlastita osa operacije, inače obrtna osa mašine kroz nultu tačku radnog predmeta. Ako nema nijedne, osa se prilagođava modelu kao kod operacije Rotary Contour.

Za zadanu osu nije potreban rotacijski oblik. Koso odrezan cilindar (jedan kraj odrezan okomito, drugi pod uglom), rotor vijčanog kompresora, ovalan ili režnjevit dio i dio s jednom zaravnjenom stranom (D-flat) prihvataju zadani pravac, bilo da je to vlastita osa operacije ili obrtni pravac mašine. Ocjenjivač čita sam zadani pravac, a nikada novo prilagođavanje. Kada pouzdano prilagođena osa dijela leži na istom pravcu, zadani pravac se prihvata. Kada pouzdano prilagođena osa leži na drugom pravcu, operacija se odbija uz poruku koja imenuje vlastitu prilagođenu osu dijela i traži da poravnate dio, a zadani pravac se nikada ne zamjenjuje bez upozorenja. Dio bez pouzdanog rotacijskog oblika (slobodna forma) prihvata prvi zadani pravac. Na dijelu koji je rotacijski, s nekoliko elemenata na krajevima, kao što je kosa krajnja ravan, provjera tolerira manjinu lica koja se ne slažu. Kugla dopire do udubljenja režnjevitog dijela, a provjera prostora koji kugla prebriše i dalje provjerava svaki ispisani pomak prema svakoj faseti. Ostale obrtne vrste i dalje odbijaju dio koji nije rotacijskog oblika.

**Držite rez dalje od vrha alata.** Na svom vrhu loptasto glodalo se okreće gotovo bez brzine rezanja, pa trlja umjesto da reže. Ovaj red na kartici Passes pomjera rez sa središnje linije alata, na jedan od dva načina koji obavljaju isti posao. Odaberite jedan u padajućem izborniku; ispod njega se prikazuju samo redovi tog načina, s jednim retkom koji kaže šta on radi na mašini:

- **Off** (zadano): alat stoji iznad ose i reže na svojoj središnjoj liniji.
- **Tilt the tool**: redovi **Tool lead angle**, **Side tilt angle** i **Max tilt**. Alat se naginje od radijalnog pravca za zadane uglove; **Max tilt** je konus do kojeg se nagib smije otvoriti i ne ograničava ništa drugo. Na mašini s dvije obrtne ose obje se pomjeraju kako bi održale nagib. Na mašini s jednom obrtnom osom (4-osni obrtni stol) ugao prednjačenja zakreće alat oko te obrtne ose, naginjući ga na stranu na koju se svaki prolaz okreće oko ose; prolaz koji ide duž ose, ili koji se okreće u oba smjera (vodilica u obliku S-krive), odbija se pri generisanju uz poruku koja ga imenuje, a isto važi i za bočno zakretanje, koje zakreće alat prema obrtnoj osi. Na glodačko-strugarskom centru čija je jedina obrtna osa C osa vretena, upisana C vrijednost drži pogonjeni alat na njegovom radijalnom položaju, pa se svako zakretanje odbija pri generisanju uz poruku koja ga imenuje. Alat zauzima nagnuti položaj prolaza još van materijala, iznad dijela, i u tom položaju uranja.
- **Shift the tool**: red **Lateral shift**. Alat ostaje uspravan, na radijalnom pravcu, a kugla stoji za toliko pored ose, pa reže njena bočna strana, a ne vrh: pozitivna vrijednost je prednja strana (mašinski -Y, na A osi oko +X), a negativna stražnja. Visine i dalje označavaju radijalni dio. Za pomak je potrebna zadana osa (vlastita osa operacije ili obrtna osa mašine); s prilagođenom osom pomak se odbija, jer prilagođena osa nema prednju ni stražnju stranu. Pomak koji je prevelik da bi kugla dosegla dio odbija se uz poruku koja ga imenuje.

Promjena načina u padajućem izborniku ne mijenja nijednu vrijednost: stari način ostaje u programu dok ne zadate vrijednost novog, a tada se stari ostavlja po strani. **Off** postavlja oba načina na 0; dok stranica ostaje na toj operaciji, ponovni odabir načina vraća njegove vrijednosti. Projekat koji zadaje i zakretanje i pomak (sačuvan prije nego što su se međusobno isključivali ili postavljen preko MCP) prikazuje izbor kao nešto što treba ispraviti, s otvorenim redovima oba načina, a generisanje ga odbija: "Rotary Flow: lead/side tilt and shift both set; pick one". Postavite jedan od njih na 0 ili odaberite način koji želite zadržati.

**Alat.** Loptasto glodalo, ravno vretenasto glodalo ili torusno glodalo. Posljednja dva prate prolaze toka kugle: svaka tačka pomjera se prema van duž ose alata dok se stvarni rezni alat ne osloni na dio. Na ravnoj površini alat stoji okomito na nju, kao i u položaju kugle, i prelazi je jednim pomakom.

> Program s ravnim vretenastim glodalom ili torusnim glodalom **još se ne može obraditi postprocesorom**. Provjera pronalazi neželjeno zasijecanje stvarnog rezača, ali ne mjeri materijal koji rezač ostavlja, pa se izlaz iz postprocesora odbija. Kao alat za dio koji želite rezati koristite loptasto glodalo.

Uz ova dva alata operacija odbija sljedeće, a poruka to navodi po imenu:

- dodatak za obradu (stock to leave);
- spuštanje po dubini (stepdown);
- prilaz ili odmicanje na prolazu (pass lead): "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none";
- ugao nagiba alata unaprijed (lead) ili unazad (lag);
- bočni pomak;
- stilovi veze **Spiral** i **Spiral lap** (koristite **Lift**).

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni radijus | 25 iznad vrha pripremka, čita se kao radijus središta kugle oko ose; prikazuje se kao [cilindar](#height-cylinders-of-the-rotary-kinds) |
| Visine | Radijus povlačenja | isključeno: povezni pomaci na sigurnosnom radijusu |
| Prolazi | Osa rotacije | prati mašinu |
| Prolazi | Držite rez dalje od vrha alata | Off: kugla stoji iznad ose |
| Prolazi | Dodatak za obradu | 0: kugla ide po samom dijelu |
| Prolazi | Dubina rezanja (radijalno) | Jedan prolaz: cijela dubina u jednom nivou (vidi [Dubina rezanja po prolazu u Rotary Flow](#stepdown-on-rotary-flow)) |
| Prolazi | Najveći broj prolaza | Bez ograničenja; prikazuje se kada je zadana dubina rezanja po prolazu |
| Prolazi | Razmak između prolaza | Automatski: prema zakonu visine neravnina; zadana vrijednost je razmak na krajnjem vanjskom radijusu pojasa |
| Prolazi | Način povezivanja | Lift |
| Prolazi | Prednjačenje / bočno zakretanje / najveće zakretanje (Tilt) | 0 / 0 / 90 |
| Prolazi | Bočni pomak (Shift) | 0 |
| Prolazi | Visina neravnina | 0.05: dopuštena visina neravnina između prolaza |
| Prilaz alata / odmicanje alata | Tangencijalni prilaz i odmicanje | isključeno: radijalno uranjanje na svaki prolaz i radijalno podizanje s njega; uključeno: radijus u mm (2 pri uključivanju) |
| Posmaci | Posmak / posmak pri spuštanju / istosmjerno glodanje | 1200 / 300 / uključeno |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Dodatak za obradu (Stock to leave) kod obrtnih vrsta s loptastim glodalom

**Stock to leave** na kartici Passes (mm, zadano 0) ostavlja materijal na dijelu za kasniji prolaz. Isto važi za Rotary Flow, Rotary Guided i Rotary Parallel. Središte kugle stoji za toliko dalje od dijela, duž normale na površinu: operacija na dijelu planira kuglu radijusa `r + stock to leave`. Zaustavljanja na strmim krajevima, zaustavljanja na tankim krajevima i zaštite prostora koji kugla prebriše izračunavaju se za tu veću kuglu, tako da svaki pomak čuva dodatak za obradu. NC program i dalje navodi vrh stvarne kugle.

- Koristite ga za grubu ili poluzavršnu obradu velikom kuglom, a zatim izvedite završnu obradu istom vrstom i manjom kuglom s vrijednošću 0.
- Verify ocjenjuje program prema dijelu uvećanom za dodatak za obradu. Dodatak za obradu ne prijavljuje se kao preostali materijal. Kugla koja zađe u dodatak za obradu znači neželjeno zasijecanje alata. Visina neravnina između prolaza mjeri se za stvarnu kuglu na uvećanoj površini, pa su neravnine one koje ostavlja stvarna kugla.
- Granica razmaka između prolaza je ona od stvarne kugle. Razmak između prolaza koji je prevelik za stvarnu kuglu pri 0 odbija se i kada je zadan dodatak za obradu.
- 0 daje isti program kao prije, a datoteka projekta ne zapisuje taj ključ.
- Negativna vrijednost odbija se kada je primijenite ili kada otvorite datoteku. Vrijednost toliko velika da uvećana kugla nema konačnu veličinu odbija se pri generisanju.
- Notes navode dodatak za obradu.
- Sigurnosni radijus i radijus povlačenja su radijusi središta kugle, pa se ne mijenjaju. U Rotary Parallel to su radijusi vrha: brzi hodovi i povezni pomaci tada su dalje za iznos dodatka za obradu.
- U Rotary Parallel zadani radijalni pojas ograničava rez: prolazi ostaju između zadanih Top R i Bottom R s dodatkom za obradu. Ako prolaz ne može ostati u pojasu, operacija se odbija i poruka imenuje pomak. U Rotary Guided pojas je izražen u radijusima središta kugle, pa ga dodatak za obradu ne mijenja.
- Sljedeća operacija ocjenjuje se prema deklarisanom pripremku, a ne prema pripremku koji je ostavio prolaz s dodatkom za obradu. To je sigurno, ali sljedeća operacija može prijaviti povezni pomak ili držač alata u materijalu pripremka koji je već uklonjen.

<a id="stepdown-on-rotary-flow"></a>

### Dubina rezanja po prolazu u Rotary Flow

**Stepdown (radial)** na kartici Passes (mm, zadano prazno) izvodi grubu obradu pojasa po nivoima, istim obrascem toka kojim se izvodi i njegova završna obrada. Svaki nivo je obrazac završne obrade, zadržan izvan cilindra oko ose rotacije:

- Cilindar prvog nivoa nalazi se za jednu dubinu rezanja po prolazu unutar vanjskog radijusa pripremka postavke. Svaki sljedeći nivo nalazi se još za jednu dubinu rezanja po prolazu dublje. Posljednji nivo je sam obrazac završne obrade, s vlastitom vrijednošću **Stock to leave** te operacije (ili na samom dijelu kada je ona 0).
- Tamo gdje dio leži unutar cilindra nekog nivoa, taj nivo ide po cilindru. Tamo gdje dio viri izvan cilindra, nivo ide po dijelu. Tako ni na jednom položaju nijedan nivo ne reže više od jedne dubine rezanja po prolazu ispod nivoa iznad njega, mjereno radijalno. To važi kako u žlijebu preuskom za gornje nivoe, tako i na otvorenom promjeru.
- Svaki nivo provjerava se prema dijelu uvećanom za dodatak za obradu (stock to leave), po istom pravilu kao Stock to leave. Verify uklanja materijal pripremka pomak po pomak, pa se drška i držač alata svakog nivoa provjeravaju prema pripremku koji su ostavili nivoi prije njega.
- **Prazan hod se preskače.** Pomak pri kojem cijeli alat ostaje izvan pripremka ne izvodi se posmakom. Ni pomak koji je nivo iznad već izrezao ne izvodi se ponovo posmakom. Uz način povezivanja **Lift** prolaz se reže u dionicama koje stvarno režu. Između dvije dionice alat se odmiče do poveznog cilindra, obradak se zakreće na zadani ugao i alat uranja, kao između dva prolaza. Nivo koji ništa ne reže izostavlja se.
  - Pripremak se čita oko ose, položaj po položaj: stepenasta šipka, ili šipka u kojoj je ranija gruba obrada ostavila kanal ili zaravnjenu plohu, čita se onakva kakva jeste, a ne kao cilindar oko nje. Svaka faseta mreže pripremka računa se po svom krajnjem vanjskom vrhu, jer je mreža okrugle šipke poligon od tetiva, a stvarna šipka doseže do vrhova. Zato se ravne plohe četvrtastog ili šestougaonog sirovca po cijeloj svojoj širini računaju prema svojim uglovima.
  - Provjera uzima u obzir cijeli alat duž pomaka: kuglu, zube, dršku i držač (onako kako ih navodi biblioteka alata; ništa iznad držača). S uglom prednjačenja (lead) ili bočnim zakretanjem alat se otklanja od radijalnog pravca, pa pomak iznad niske stepenice i dalje može dovesti zube ili dršku u visoku stepenicu pored nje. Takav se pomak izvodi kao rez.
  - Bez ugla prednjačenja i bez bočnog zakretanja, pomak je već pomak nivoa iznad kada oba njegova položaja centra kugle leže izvan cilindra tog nivoa. S uglom prednjačenja ili bočnim zakretanjem položaj alata zavisi od smjera kretanja, pa se pomak računa kao pomak nivoa iznad samo kada je neki nivo iznad izveo potpuno isti pomak: iste vrhove i iste položaje alata.
  - Mreža pripremka mora biti zatvorena. Ako nije, dubina rezanja uzima cilindar oko nje, a Napomene to navode.
  - Ono što su uklonile ranije operacije glodanja iz istog stezanja također je prazan prostor: indeksirana (3+2) gruba obrada, gruba obrada s obrtnom osom ili 3-osna gruba obrada, s monolitnim vretenastim glodalom, torusnim glodalom ili loptastim glodalom. Napomene navode koliko je operacija pročitano. Računa se samo ono što ti alati sigurno izrežu, nekoliko stotinki milimetra unutar njihovih putanja. U slučaju sumnje pomak se ne preskače, nego se izvodi kao rez.
  - Alat se čita po njegovim brojčanim podacima (prečnik, radijus zaobljenja ivice, dužina reznog dijela alata), a ne po nacrtanom obliku rezača.
  - Ciklusi za rupe, struganje, alati s izmjenjivim pločicama, potisnute operacije, članovi fascikle niza i putanje s kompenzacijom u upravljačkoj jedinici ne čitaju se. Ne čita se ni operacija koja još nije generisana. Dubina rezanja u fascikli niza ne čita nijednu raniju operaciju.
  - Ništa se ne čita kada program dopušta upravljačkoj jedinici da izglađuje ili stapa putanju: **Smoothing** uključen u opcijama postprocesora aktivnog stezanja ili vlastitog stezanja operacije s dubinom rezanja (bez obzira na vrstu ranije operacije); Fanuc s funkcijom AI contour control; LinuxCNC s načinom upravljanja putanjom G64 P (njegova zadana postavka); Tormach PathPilot, Mach3, Mach4 i TinyG, čija zaglavlja uvijek zapisuju G64; skriptna datoteka postprocesora, ili postprocesor koji ovdje nije naveden, ili uređena kopija isporučenog postprocesora. Da bi dubina rezanja čitala ranije rezove, koristite LinuxCNC s načinom upravljanja putanjom G61 ili postprocesor koji ne zapisuje nijednu naredbu za stapanje.
  - Postprocesor ili opcije postprocesora odabrani tek pri pokretanju postprocesora (`cam.post` iz skripte, ili `--cps` i `--post-option` na komandnoj liniji) provjeravaju se tada. Ako oni stapaju putanju, a dubina rezanja je čitala ranije rezove, postprocesor se odbija i poruka imenuje tu dubinu rezanja. Odaberite taj postprocesor i te opcije za stezanje i ponovo generišite dubinu rezanja: ona tada reže i taj prazan prostor.
  - Ne čita se nijedan rez izveden prije sondiranja koje postavlja nultu tačku radnog predmeta: sonda pomjera koordinatni sistem. Potisnuto sondiranje ne ide kroz postprocesor i ništa ne pomjera.
  - Za korekcije dužine i trošenja alata, kao i za izglađivanje koje upravljačka jedinica primjenjuje prema vlastitim postavkama, smatra se da ih je podesio operater, kao i za svaku drugu operaciju. Na upravljačkoj jedinici koja po zadanim postavkama izglađuje (na primjer Haas sa zadano uključenim G187, ili Fanuc čiji je AI contour control postavljen parametrom) isključite to ili nemojte koristiti dubinu rezanja iza ranijih operacija.
  - Prazan prostor dublji od onoga što zubi loptastog glodala mogu dosegnuti ne preskače se.
  - Kada se ranija operacija promijeni, pomjeri u programu ili potisne, ili kada se promijene postprocesor, njegove opcije ili **Smoothing**, dubina rezanja postaje zastarjela: ponovo je generišite.
  - Ako ranije operacije nisu ostavile ništa za rez, dubina rezanja planira se kao da te operacije nisu ništa izrezale, a Napomene to navode.
- Cilindar povezivanja i sigurnosni cilindar podižu se gdje je potrebno, tako da kugla prolazi iznad pripremka bez dodira. Napomene navode kada su podignuti.
- **Max passes** ograničava broj nivoa. Pripremak za koji treba više nivoa odbija se, a rez se nikada ne dijeli na manje njih. Može se postaviti samo uz dubinu rezanja: vraćanje dubine rezanja na jedan prolaz briše tu vrijednost.
- Napomene navode dubinu rezanja, nivoe i njihove cilindre, pomake preskočene na svakom nivou i svaki izostavljeni nivo.
- Prazno polje daje isti program kao i prije, a datoteka projekta ne zapisuje te ključeve. Putem MCP-a postavite `stepdown` i `max_passes` u `params` kod `add_operation` ili `edit_operation`.
- **Uz spiralni stil veze** svaki nivo je cijela spirala, držana izvan cilindra tog nivoa, i alat se ne podiže unutar nivoa. Posljednji nivo je sama spirala završne obrade. Između dva nivoa alat se odmiče na sigurnosni cilindar, zakreće na zadani ugao i spušta u materijal posmakom za spuštanje.
  - Prazan prostor preskače se samo prije prvog reza nivoa i nakon njegovog posljednjeg reza. Između njih alat ostaje dolje na radnom posmaku, čak i tamo gdje je nivo iznad već obradio to područje. Napomene navode koliko se pomaka svakog nivoa, i koliko milimetara, izvodi posmakom tamo gdje više nema materijala.
  - **Lift** preskače taj prazan prostor, ali se odmiče i ponovo spušta u materijal kod svake praznine. Na okrugloj šipki u okruglom pripremku ima malo ili nimalo toga za preskočiti, a spirala daje kraći program. Na ovalu ili ravnoj plohi u okruglom pripremku duboki nivoi imaju rez samo na dijelu svakog okretaja, a spirala ostatak prolazi posmakom.
  - Svaki nivo okreće obrtnu osu u istom smjeru, pa ugao ose stalno raste od nivoa do nivoa.
  - Gdje spirala radijalno ponire niz stijenku, kao u prstenasti žlijeb, svaki nivo na istom mjestu ponire dublje od nivoa iznad, a dublje postavljena kugla zahvata širi ugao. Tamo bok kugle može naići na više od jedne dubine rezanja materijala, u tankoj traci uz stijenku, a njeno jezgro na tek malo više od jedne dubine rezanja. Na žlijebu od 3 mm, pri rezu kuglom od 2.5 mm uz dubinu rezanja od 1 mm, izmjerili smo do 1.06 mm na jezgru i 2.56 mm na boku sa **Spiral**, te 1.13 mm i 2.68 mm sa **Spiral lap**. Svaki nivo koji ponire daje upozorenje: operacija prikazuje **Review**, njena stranica i lista Issues navode taj nivo, a postprocesor se ne zaustavlja. Upozorenje čita samo putanju alata, a ne pripremak pored mjesta poniranja, pa je oprezno: može navesti i nivo čiji bok ostaje unutar jedne dubine rezanja. Koristite **Lift** tamo gdje je to opterećenje važno: njegovi prolazi ne poniru.
- Za dubinu rezanja potreban je pripremak stezanja. Dubina rezanja koja nije veća od 0, Max passes manji od 1 ili Max passes bez dubine rezanja odbija se kada ga primijenite ili otvorite datoteku.

**Ograničenja dubine rezanja.**

- Rez nivoa obuhvata samo pojas. Pripremak pored pojasa koji ne obuhvata cijeli dio ostaje pune visine. Drška ili držač na dubokom nivou mogu naići na tu stijenku. Verify tada prijavljuje udar drške ili držača i blokira postprocesor. Koristite pojas koji pokriva pripremak, duži rezni dio alata ili prvo obavite grubu obradu ostatka.
- Dubina rezanja ograničava radijalnu dubinu svakog nivoa. Na stijenci koja je nagnuta poprečno na prolaz kugla reže i bočno, kao i u svakom prolazu završne obrade. Opterećenje pri rezu se ne provjerava.
- Ugao prednjačenja ili bočno zakretanje koje prolaz završne obrade ne može dokazati odbija se na svakom nivou, a poruka ga imenuje.

**Link style.** **Lift**, zadana postavka, svaki prolaz odmiče na cilindar povezivanja i prelazi na sljedeći. **Spiral** zadržava alat u rezu. Na punom pojasu, gdje su obje ivice zatvorene petlje koje se sastaju unutar razmaka između prolaza, pojas je jedna neprekidna spirala: ulazi na prvoj ivici, okreće se samo u jednom smjeru, napreduje za jedan razmak između prolaza po okretaju i izlazi na drugoj ivici. Nema šava, nema poveznog pomaka i nema obilaska dužim putem, pa na šavu ne ostaje nijedna neizrezana traka. Na otvorenom paru **Spiral** se u svakom krugu koso pomiče preko površine pojasa za jedan razmak između prolaza; gdje površina ne može dokazati da je taj prelaz siguran, tu stoji skok **Lift**. **Spiral lap** zadržava taj obrazac kruga i kosog prelaza, i na punom pojasu. Kada se pojas okreće na C osi čiji je hod ograničen, oba spiralna stila se odbijaju, a poruka ih imenuje: nemaju povezni pomak s odmicanjem na kojem bi se C osa odmotala. Tamo koristite **Lift** ili mašinu čija se C osa okreće bez ograničenja.

**Tangential lead.** Kartica Lead in / Lead out ima isti prilaz/odmicanje kao Rotary Guided. Kada je prilaz/odmicanje uključen, alat se više ne spušta ravno na početak svakog prolaza niti se ravno podiže s njegovog kraja, gdje bi ti tragovi ostali na gotovom pojasu. Alat prilazi po polukrugu zadanog radijusa koji se spaja s prolazom krećući se u njegovom smjeru, a odmiče se po zrcalnom polukrugu. Krug leži u ravni koju čine prolaz i radijalni pravac od ose, a alat zadržava svoj položaj duž cijelog kruga: obrtna osa se ne okreće tokom prilaza ili odmicanja. Kada postoji ugao nagiba alata unaprijed ili unazad, ili bočni pomak, prilaz/odmicanje zadržava i taj položaj. Prilaz/odmicanje se koristi svugdje gdje se alat podiže: na prvi prolaz, između prolaza s poveznim pomakom **Lift**, između pojaseva i s posljednjeg prolaza. Povezni pomak **Spiral** koji ostaje u rezu nema prilaz/odmicanje: spirala dobija jedan prilaz alata na nju i jedno odmicanje alata s nje. Gdje povezni pomak **Spiral** prelazi na skok **Lift**, taj skok dobija prilaz/odmicanje. Svaki prilaz/odmicanje se provjerava prije nego što se upiše, kao i kod operacije Rotary Guided: mora ostati ispod radijusa povlačenja (ili sigurnosnog radijusa), i nijedan dio alata - kugla, rezni dio sa spiralnim utorima, drška i držač alata, svaki na vlastitom prečniku i s vlastitim ravnim krajem - ne smije dodirnuti dio nigdje duž spuštanja ili podizanja, polukruga ili zakretanja nagnutog alata u zraku. Prilazi i odmicanja provjeravaju se prema modelu, a ne prema pripremku. Prilaz/odmicanje koji ne prođe provjeru se izostavlja: taj prolaz zadržava svoje spuštanje ili podizanje, a napomene navode prolaz (pass 3 of band 1) i razlog. Posljednja napomena navodi broj upisanih prilaza i odmicanja. Radijus koji nije veći od 0 odbija se uz poruku koja ga imenuje. Prilaz/odmicanje se još ne može kombinovati s postavkom **Stepdown** ili **Stock to leave** iznad 0: svaka se odbija uz poruku koja je imenuje ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), jer se prilaz/odmicanje nekog nivoa još ne provjerava prema pripremku koji ostavlja nivo iznad, a prilaz/odmicanje s dodatkom za obradu još nije u potpunosti dokazan kroz cijelu operaciju. Za te prolaze isključite prilaz/odmicanje.

**Česta odbijanja:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band"; "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface"; "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it"; "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (ravno ili torusno glodalo na dijelu koji se okreće oko Y, gdje bi zakretanje alata prebacilo `B` preko 180 stepeni); "Rotary Flow: a stepdown needs the setup's stock ..."; "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty".

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Prikaz prolaza koji idu duž tokarene šipke, pri čemu je svaki savijen kao odabrana vodeća ivica koja ga usmjerava.](../../../operation-paths.svg#RotaryGuided)

**Namjena:** završna obrada uvijenog ili užlijebljenog dijela u kontinuiranoj 4-osnoj obradi s obrtnom osom, kao što je pripremak za spiralnu burgiju, uvijena šipka ili vijak čiji se hod mijenja, s prolazima koji idu duž dijela. Svaki prolaz prati uvijanje odabranih vodilica, tako da alat reže duž utora, a ne poprijeko. Odaberite ovu operaciju kada ravni prolazi operacije Rotary Parallel sijeku uvijanje pod nepovoljnim uglom ili kada se smjer uvijanja mijenja duž dijela.

**Odabir:** jedan ili više lanaca ivica na kartici Geometry: vodilice. Vodilica je ivica koja ide duž dijela, u jednom smjeru po osi, u smjeru u kojem idu prolazi: ivica utora, pregib ili šav duž šipke. Nemojte odabrati krajnju petlju ni obrub koji ide oko dijela. Rotary Flow takve ivice uzima kao strane svog pojasa, ali one ne mogu biti vodilica: vraćaju se unazad po osi, pa ih Rotary Guided odbija uz poruku koja ih imenuje. To piše u prvom redu grupe Selection na kartici Geometry, a njen opis pri prelasku mišem daje potpuno pravilo.

Lanci koji dijele krajnju tačku spajaju se u jednu vodilicu, a kartica Geometry ih imenuje **Guide 1**, **Guide 2** i tako dalje: Ctrl+klik (Cmd+klik na macOS) dodaje sljedeći komad šava. Površina ili tačka se odbija. Tangentni šav STEP modela (gdje se zaobljenje spaja sa stijenkom) može se odabrati samo kada model ima svoju B-rep tablicu površina. Ako se šav ne osvijetli, ponovo uvezite model.

**Vodilice usmjeravaju; ne ograničavaju.** Za razliku od operacije Rotary Flow, vodilice ne označavaju ivice područja. Prolazi pokrivaju cijeli dio sve ukrug i od kraja do kraja po osi. Između dvije vodilice uvijanje svakog prolaza postepeno prelazi s jedne vodilice na drugu. Da biste obradili samo dio dužine, zadajte **Axial window**.

- Svaki prolaz ide u jednom smjeru po osi i reže istosmjernim glodanjem (ili suprotnosmjernim) na isti način. Između prolaza alat se podiže na radijus povlačenja (ili sigurnosni radijus) i vraća se na početnu stranu.
- Gdje se smjer uvijanja mijenja, prolazi ga prate i osa A tu mijenja smjer okretanja; napomene navode na kojem se mjestu duž ose to dešava.
- Vodilica koja se vraća unazad po osi (na primjer krajnja petlja) odbija se uz poruku koja je imenuje: prolaz je ne može pratiti od kraja do kraja. Odbija se i vodilica koja je po osi kraća od jednog prečnika kugle (obrub kraja koji je okomito na osu nema nikakvu dužinu po njoj). Obje poruke o odbijanju navode šta odabrati umjesto toga.

**Rotation axis.** Kao kod operacije Rotary Flow: vlastita zadana osa operacije, inače obrtna osa mašine kroz nultu tačku radnog predmeta, inače osa prilagođena modelu. Za **Lateral shift** potrebna je zadana osa.

**Keep the cut off the tool's tip.** Isti red kao kod operacije [Rotary Flow](#rotary-flow), s tim da je **Tilt the tool** onemogućeno: ova vrsta operacije još nema zakretanje alata, a zakretanje unaprijed ili bočno zakretanje zadano u projektu odbija se pri generisanju (izbor tada prikazuje Tilt, s otvorenim redovima kako bi se mogli postaviti na 0). **Shift the tool** otvara **Lateral shift**.

**Do not touch.** Na kartici Geometry, pod **Boundary**, odaberite **Pick protected**, odaberite površine ili lance ivica od kojih se alat mora držati podalje (gotova površina, bazna površina, stegnuti kraj), odaberite **Done**, postavite **Clearance** i pritisnite **Apply**. Prolaz koji bi kuglu, zube ili dršku doveo bliže zaštićenoj stavci od sigurnog razmaka zaustavlja se prije nje, podiže se na radijus povlačenja i ponovo počinje iza nje. Napomene navode svaku zaštićenu stavku i koliko se dionica zaustavilo kod nje. Provjerava se i povezni pomak preko stavke: ako je radijus povlačenja toliko mali da podizanje, pomak preko ili spuštanje dolazi bliže od sigurnog razmaka, operacija se odbija s porukom "raise the retract" (povećajte povlačenje); povećajte **Retract** (i **Clearance**) ili smanjite siguran razmak. Svaki pomak se zatim provjerava prema zaštićenim stavkama s cijelim alatom, uključujući držač alata; pomak koji je i dalje preblizu odbija se uz poruku koja ga imenuje i ne može proći kroz postprocesor. Osa rotacije i vodilice i dalje se određuju prema cijelom modelu. Uz **Stock to leave**, alat ostaje udaljen od zaštićene stavke za siguran razmak plus dodatak za obradu, kao i kod ostalih vrsta operacija. Rotary Parallel radi na isti način.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni radijus | 25 iznad vrha pripremka, čita se kao radijus središta kugle oko ose; prikazuje se kao [cilindar](#height-cylinders-of-the-rotary-kinds) |
| Visine | Radijus povlačenja | isključeno: povezni pomaci na sigurnosnom radijusu |
| Prolazi | Osa rotacije | prati mašinu |
| Prolazi | Držite rez dalje od vrha alata | Off; Shift the tool otvara **Lateral shift** (0). Tilt the tool se ne može odabrati: ova vrsta operacije još nema zakretanje alata |
| Prolazi | Dodatak za obradu | 0: kugla ide po samom dijelu (kao kod operacije [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Prolazi | Dubina rezanja (radijalno) | One pass: cijela dubina u jednom nivou (vidi [Dubina rezanja u operaciji Rotary Guided](#stepdown-on-rotary-guided)) |
| Prolazi | Najveći broj prolaza | Bez ograničenja; prikazuje se kada je zadana dubina rezanja po prolazu |
| Prolazi | Razmak između prolaza | Auto: prema zakonu neravnina; zadana vrijednost je najveća udaljenost između centara kugle susjednih prolaza, na svakom mjestu duž ose (prolazi su neravnomjerno raspoređeni) |
| Prolazi | Visina neravnina | 0.05: dopuštena visina neravnina između prolaza |
| Prolazi | Aksijalni prozor | isključeno: cijeli dio po osi; od i do u mm po osi, mjereno od koordinatnog početka nulte tačke radnog predmeta |
| Prilaz alata / odmicanje alata | Tangencijalni prilaz i odmicanje | isključeno: radijalno uranjanje na svaki prolaz i radijalno podizanje s njega; uključeno: radijus u mm (2 pri uključivanju) |
| Posmaci | Posmak / posmak pri spuštanju / istosmjerno glodanje | 1200 / 300 / uključeno |

**Alat.** Loptasto glodalo, ravno vretenasto glodalo ili torusno glodalo. Ravno vretenasto glodalo i torusno glodalo prate prolaze loptastog glodala, pri čemu se svaka tačka pomjera prema van po svom radijalnom pravcu dok se stvarno glodalo (njegova ravna čeona strana, obrub ili zaobljenje između čela i boka) ne osloni na dio. Svaki pomak između dvije takve tačke provjerava se sa stvarnim glodalom i dijeli na kraće komade gdje je to potrebno. Gdje prolaz prelazi preko ravne plohe dok obrtna osa miruje, komadi na istoj liniji ponovo se spajaju, tako da prolaz ostaje jedan dugi pomak. Torusno glodalo čija je dužina reznog dijela alata manja od poluprečnika zaobljenja između čela i boka odbija se uz poruku koja ga imenuje: provjera ne može očitati to zaobljenje takvog alata na prolazu koji se zakreće.

> Program s ravnim vretenastim glodalom ili torusnim glodalom **još se ne može obraditi postprocesorom**. Provjera pronalazi neželjeno zasijecanje stvarnog rezača, ali ne mjeri materijal koji rezač ostavlja, pa se izlaz iz postprocesora odbija. Kao alat za dio koji želite rezati koristite loptasto glodalo.

S ravnim vretenastim glodalom ili torusnim alatom operacija odbija sljedeće i u poruci to navodi po imenu:

- bočni pomak;
- dodatak za obradu (stock to leave);
- dubinu rezanja po prolazu ili maksimalan broj prolaza;
- tangencijalni prilaz/odmicanje;
- stavke **Do not touch**;
- pripremak koji se nastavlja preko kraja modela, osim ako se aksijalni prozor zaustavlja najmanje za prečnik alata plus toleranciju prije tog kraja;
- ugao prednjeg ili bočnog zakretanja (odbija se za svaki alat na ovoj vrsti operacije).

Alat stoji na radijalnom pravcu od ose. Prednje i bočno zakretanje još nisu dostupni na ovoj vrsti operacije; projekat koji ih zadaje odbija se uz navođenje njihovog imena, a kartica Passes tada prikazuje ta dva ugla kako biste ih mogli postaviti na 0.

**Tangential lead.** Kada je prilaz/odmicanje uključen, alat se više ne spušta aksijalno pravo na početak svakog prolaza niti se diže pravo s njegovog kraja, gdje bi ti tragovi ostali na gotovoj površini. Ulazi po polukrugu zadanog poluprečnika koji se na prolaz nadovezuje krećući se duž njega, a izlazi po zrcalnom polukrugu. Polukrug leži u ravni koju čine prolaz i radijalni pravac od ose, pa se odiže od dijela kao i aksijalno spuštanje, a alat tokom njega zadržava svoj položaj: obrtna osa se ne okreće tokom prilaza ili odmicanja. Prilaz ili odmicanje koristi se svugdje gdje se alat diže: na ulazu u prvi prolaz, između prolaza, gdje praznina bez materijala dijeli prolaz i na izlazu iz posljednjeg prolaza. Svaki prilaz i odmicanje provjerava se prije nego što se upiše: mora ostati ispod poluprečnika povlačenja (ili sigurnosnog poluprečnika), i nijedan dio alata - kugla, spiralni utor, drška i držač alata, svaki sa svojim prečnikom i svojim ravnim krajem, uvećan sa svih strana za dodatak za obradu, ako je zadan (i njegov ravni kraj) - ne smije dodirnuti dio nigdje duž aksijalnog spuštanja ili dizanja, polukruga ili okretanja zakrenutog alata u slobodnom prostoru. Prilazi i odmicanja provjeravaju se prema modelu, a ne prema pripremku: prilaz u prazninu u kojoj je još materijal pripremka prolazi posmakom kroz taj materijal, kao što bi to učinilo i aksijalno spuštanje. Prilaz ili odmicanje koji ne prođe provjeru izostavlja se: taj prolaz zadržava svoje aksijalno spuštanje ili dizanje, a napomene navode prolaz i razlog. Posljednja napomena daje broj upisanih prilaza i odmicanja. Poluprečnik koji nije veći od 0 odbija se uz navođenje njegovog imena.

<a id="stepdown-on-rotary-guided"></a>

### Dubina rezanja u operaciji Rotary Guided

**Stepdown (radial)** na kartici Passes (mm, podrazumijevano prazno) izvodi grubu obradu dijela po nivoima istim vođenim prolazima kojima se izvodi i njegova završna obrada. Nivoi slijede pravilo iz odjeljka [Dubina rezanja u operaciji Rotary Flow](#stepdown-on-rotary-flow):

- Prvi nivo drži prolaze izvan cilindra koji je za jednu dubinu rezanja unutar vanjskog poluprečnika pripremka postavke; svaki sljedeći nivo drži ih za još jednu dubinu rezanja dublje. Posljednji nivo je sam prolaz završne obrade, na vrijednosti **Stock to leave** same operacije (ili na dijelu kada je ona 0). Tako nijedan nivo ne reže više od jedne dubine rezanja ispod nivoa iznad njega, mjereno radijalno.
- **Mjesta bez materijala se preskaču.** Dionica prolaza koja je izvan pripremka, ili koju je nivo iznad već izrezao, ne prolazi se posmakom. Svaki prolaz reže se u dionicama u kojima ima materijala za rez. Između dvije dionice alat se radijalno odmiče do cilindra za povezne pomake, obrtna osa se zakreće u sljedeći položaj, a alat se aksijalno spušta duž sljedećeg radijalnog pravca, kao između dva prolaza. Nivo koji ništa ne reže se izostavlja, i napomene to navode. Ova verzija kao pripremak uzima cilindar oko pripremka postavke, a ne pripremak umanjen za ono što su uklonile ranije operacije.
- Svaki nivo provjerava se prema dijelu uvećanom za dodatak za obradu, a cijeli program još jednom sa stvarnom kuglom prema dijelu. Verify uklanja materijal pripremka pomak po pomak, pa se drška i držač alata na svakom nivou provjeravaju prema pripremku koji su ostavili prethodni nivoi.
- **Do not touch** djeluje na svakom nivou kao i na prolazu završne obrade: svaki nivo se zaustavlja prije zaštićene stavke i nastavlja iza nje, a svaki povezni pomak i svaki spoj između nivoa provjerava se prema tim stavkama. Nivo na kojem zbog zaštićenih stavki ne ostaje ništa za rez izostavlja se, i napomene to navode.
- Cilindar povezivanja i sigurnosni cilindar podižu se gdje je potrebno, tako da kugla prolazi iznad pripremka bez dodira. Napomene navode kada su podignuti.
- **Max passes** ograničava broj nivoa. Pripremak za koji treba više nivoa odbija se, a rez se nikada ne dijeli na manje njih. Može se postaviti samo uz dubinu rezanja: vraćanje dubine rezanja na jedan prolaz briše tu vrijednost.
- Notes navodi dubinu rezanja, nivoe i njihove cilindre, kao i svaki izostavljeni nivo.
- Prazno polje daje isti program kao i prije, a datoteka projekta ne zapisuje te ključeve. Putem MCP-a postavite `stepdown` i `max_passes` u `params` kod `add_operation` ili `edit_operation`.
- Za dubinu rezanja potrebni su pripremak postavke i kugla koja reže u centru: u svaku dionicu ulazi se aksijalnim spuštanjem duž poluprečnika, u materijal koji je ostavio nivo iznad. **Lateral shift** radi uz dubinu rezanja; prednje i bočno zakretanje i dalje se odbijaju na ovoj vrsti operacije, sa njom ili bez nje.
- Dubina rezanja uz uključen **Tangential lead** odbija se uz navođenje imena. Prilaz ili odmicanje provjerava se prema dijelu, a ne prema pripremku koji su ostavili nivoi iznad, a njegov luk prelazi preko početka dionice: preko kraja dijela to je materijal pripremka koji nijedan nivo nije izrezao. Isključite prilaz/odmicanje za nivoe grube obrade; prolaz završne obrade bez dubine rezanja može ga zadržati. Dubina rezanja koja nije veća od 0, Max passes manji od 1 ili Max passes bez dubine rezanja odbija se kada ga primijenite ili otvorite datoteku.

**Česta odbijanja:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (zadajte dubinu rezanja ili obrišite max_passes). Na mašini s ograničenim hodom obrtne ose, prolaz koji se okreće preko tog hoda odbija se, a postprocesor se blokira uz navođenje imena.

## Višeosna gruba obrada

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Prikaz nivoa grube obrade s osama alata koje se zakreću blizu stijenki.](../../../operation-paths.svg#MultiAxisRough)

**Za:** grubu obradu nivo po nivo kao u operaciji za džep 3D Pocket, pomak po pomak, s vretenom postavljenim pod uglom tamo gdje to zahtijeva stijenka ili ugao, a vertikalnim tamo gdje dno to ne traži. Odaberite je umjesto operacije 3D Pocket kada bi drška ili držač alata u vertikalnom položaju dosegli duboku stijenku.

**Odabir:** ništa; gruba obrada se izvodi oko cijelog modela. Kao [3D džep](@/guide/operations/operations-3d.md#3d-pocket) za cijeli model, čisti sve do vanjske konture pripremka, uključujući materijal daleko od siluete, i proteže se preko otvorenih ušća ureza bez ostavljanja grebena veličine poluprečnika alata. Ostali dijelovi ostaju zaštićeni istim provjerama.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Dubina rezanja | 5 |
| Prolazi | Razmak između prolaza / dodatak za obradu | 3 / 0 |
| Prolazi | Strategija | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Prolazi | Nagib unaprijed / bočno zakretanje / maks. zakretanje | 0 / 0 / 90 |
| Prolazi | Izbjegavanje sudara drške | isključeno |
| Prolazi | Tolerancija | 0.05 (dozvoljeno odstupanje pri provjeri) |
| Prilaz alata / odmicanje alata | Ulaz | Aksijalno spuštanje |

Odbijanja su ista kao kod operacije 3D džep, uz prethodno navedene provjere položaja.

<a id="multi-axis-deburr"></a>

## Višeosno skidanje srha

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Presjek alata za skošenje zakrenutog na obaranje ivice, s jednom bočnom stranom na ravni skošenja.](../../../operation-paths.svg#MultiAxisDeburr)

**Za:** obaranje ivica kao u operaciji [Skidanje srha](@/guide/operations/operations-3d.md#deburr), s osom alata zakrenutom prema svakoj oborenoj ivici. Jedna bočna strana konusa leži na ravni skošenja, pa ivice koje vertikalni konus ne može dosegnuti dobijaju isto obaranje.

**Odabir:** ništa; kao i operacija skidanje srha, sama pronalazi izložene ivice modela, s istim filterima ivica i istom veličinom obaranja. Pripremak mora biti sam izvorni model. Postavka može sadržavati i druge dijelove. Svaki pomak provjerava se prema njima pri vlastitom zakretanju, a također i dok se zakretanje mijenja. Alat ne zaobilazi drugi dio: putanja koja u neki ulazi ipak se izrađuje, ali je provjera (verify) označi, a postprocesor je odbija. Ista provjera ponovo se izvodi pri postprocesiranju, pa se pronalazi i dio koji dodate ili pomjerite kasnije.

Zatvorena petlja ivica okrenuta prema alatu, kao što je otvor prozora ili rub džepa, obrađuje se cijelim obimom u jednom neprekinutom rezu. Na svakom uglu alat skreće tamo gdje se sastaju linije vrha za dvije ivice (kosi spoj), a ne u tjemenu ugla, tako da i ugao i oba kraja svake ravne ivice budu oboreni.

**Alat:** glodalo za obaranje ivica. Druga vrsta alata se odbija ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (višeosno skidanje srha polaže bočnu površinu konusa na oborenu ivicu i zahtijeva glodalo za obaranje ivica).

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina obaranja ivice | 0.5 |
| Geometry | Minimalni ugao ivice | 40 |
| Geometry | Nedostupne ivice | Skip with note (ili Refuse) |
| Prolazi | Način rada osa | 5-osno zakretanje (ili 4-osna obrtna obrada, A oko X) |
| Prolazi | Prednji nagib / zadnji nagib / maks. zakretanje | 0 / 0 / 30 |
| Prolazi | Zaštita drške i držača | Uvijek uključeno |

Gornja granica zakretanja, prednji nagib i zadnji nagib ograničeni su svaki na raspon od 0 do 85 stepeni, a 0 je dozvoljena. Vrijednost izvan raspona odbija se uz navođenje naziva polja, raspona i vrijednosti, na primjer "max_tilt_deg must be from 0 to 85 degrees (got 86)". Nagnutost, to jest razlika između prednjeg i zadnjeg nagiba, veća od gornje granice zakretanja odbija se uz navođenje sve tri vrijednosti. MCP `list_operation_types` navodi raspon za ta tri polja.

**Doseg.** Ovdje se maksimalno zakretanje mjeri od prirodnog položaja alata na ivici, a prednji nagib umanjen za zadnji mora ostati unutar njega. Ivica za koju unutar maksimalnog zakretanja nema nijednog položaja bez sudara izvan je dosega: **Skip with note** je preskače i obara ostale, a **Refuse** zaustavlja operaciju. Konus, drška i držač provjeravaju se u odnosu na dio u svakom položaju. Kada postoje izložene ivice, ali nijedan položaj ne doseže nijednu od njih, operacija se odbija uz poruku "no pose reaches the picked edges" (nijedan položaj ne doseže odabrane ivice) (ili izložene ivice unutar programiranog prozora). Poruka navodi maksimalno zakretanje, broj segmenata izvan njega i broj segmenata koje blokiraju drška, držač ili konus, svaki uz prvo mjesto na kojem se to javlja. Povećajte **Max tilt**, koristite Axis5, upotrijebite alat koji dalje doseže od svog držača ili te ivice oborite u drugoj postavci.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
