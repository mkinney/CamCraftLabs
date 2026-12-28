+++
title = "Operacije 3D glodanja"
description = "Po jedan odjeljak za svaku vrstu 3D glodanja: čemu služi, njene glavne postavke i zadane vrijednosti, šta se za nju odabire i odbijanja na koja ćete najvjerovatnije naići."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica je referenca za vrste operacija u grupi **Milling 3D** na traci [operacija](@/guide/operations/_index.md): 3D Pocket (džep), 3D Finish (završna obrada) i Deburr (skidanje srha). Za same kartice i šta se klikom odabire pogledajte tu stranicu; šta odbijanje općenito znači pogledajte u [Čitanje odbijanja](@/guide/reference/refusals.md).

Dužine su u mm (u inčima u dokumentu s inčima), posmaci u mm/min (in/min). Zadane vrijednosti u nastavku su one s kojima počinje novokreirana operacija: posmak 1200, posmak aksijalnog spuštanja 300, istosmjerno glodanje uključeno, sigurnosna visina 25 iznad vrha pripremka, gornja granica na vrhu modela, donja na dnu modela, dubina rezanja 5 i razmak između prolaza 3. Operacija kojoj je promijenjena vrsta zadržava brojeve koje je već imala. Nova operacija 3D Pocket (džep), kreirana s alatom, postavlja radijus svoje ulazne zavojnice na 0.4 x radijus alata, zaokruženo na 0.01 mm i ograničeno na radijus alata. Bez alata početni radijus zavojnice je 1.

Ove tri vrste rade iz samog modela: područje u kojem rade je sjena modela gledana odozgo, a nivoi, površine i ivice dolaze iz faseta modela. Deburr (skidanje srha) može suziti svoj skup ivica odabranim lancima, kako je opisano u nastavku. 3D Pocket (džep) i 3D Finish (završna obrada) koriste postavke Boundary na kartici Geometry (zadržavanje, odmak, dodatne granice) za rad na manjem području; **3D Pocket** podržava i **Do not touch** za zaštićene površine i ivice (zubi, drška i držač ostaju odmaknuti od njih pri svakom rezu, ulazu, podizanju kod ljuski, prolazu za preostali materijal i poveznom pomaku brzim hodom, na podešenom razmaku **Clearance** plus **Stock to leave**, a istaknute su u prikazu dok su odabrane). Deburr nema područje koje bi se ograničilo.

**Nekompatibilna promjena datoteke:** zaštita Do not touch koristi format projekta verzije 73. Verzije programa koje čitaju samo verziju 72 ili stariju odbijaju noviju datoteku umjesto da odbace zaštitu. Stariji projekti učitavaju se s praznom zaštitom. Sačuvajte stariju kopiju kada vam treba starija verzija programa.

U postavci za glodanje poravnatoj s dijelom, **3D Pocket**, **3D Adaptive** i **3D Finish** čitaju model, visine i postavke područja u koordinatnom sistemu te postavke. Tamo su podržane odabrane izvorne površine i postavke Boundary. Ovo ne omogućava zakretanje ravni operacije niti druge neprovjerene vrste; one se i dalje odbijaju porukama koje ih imenuju. Pogledajte [Postavke](@/guide/set-up/setups.md).

Svaka vrsta provjerava svoj alat: 3D Pocket (džep) reže ravnim vretenastim glodalom, loptastim ili torusnim glodalom, 3D Finish (završna obrada) loptastim glodalom (ili, samo u obrascu Waterline, ravnim vretenastim ili torusnim glodalom), a Deburr (skidanje srha) glodalom za obaranje ivica. Pogrešan alat odbija se porukom koja ga imenuje ("'<tool>' is a <kind>; a <operation> operation cuts with a ...", to jest koji alat ta operacija koristi za rezanje), a za dokument bez odgovarajućeg alata poruka traži da ga dodate u biblioteku alata.

Plava prikazuje hod operacije; isprekidana narandžasta prikazuje prilaz i odmicanje alata; siva prikazuje obradak. Ove sheme nisu generisane NC putanje i nisu u mjerilu.

<a id="3d-pocket"></a>

## 3D Pocket (džep)

<!-- catalog:examples:start -->
**Primjeri**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Prikaz prolaza grube obrade na uzastopnim nivoima oko 3D modela.](../../../operation-paths.svg#Pocket3D)

**Namjena:** gruba obrada 3D dijela nivo po nivo, od Top Z naniže do Bottom Z. Na svakom nivou alat čisti oko materijala koji se nalazi iznad tog nivoa, tako da nivoi prate oblik modela, a ne jedno ravno dno. Odaberite ovu operaciju umjesto 2D Pocket (džep) kada je dio 3D oblika i ostavite dodatak koji će skinuti 3D Finish (završna obrada).

**Odabir:** nije potreban; gruba obrada izvodi se oko cijelog modela. Operacije koje su u programu ispred nje uzimaju se u obzir: ona reže samo tamo gdje njihov materijal još stoji.

Putanja grube obrade cijelog modela čisti sve do vanjske konture pripremka, uključujući materijal pripremka daleko izvan siluete modela. Kod zareza otvorenog s jedne strane ide preko otvorene ivice, tako da ne ostavlja greben širine radijusa alata. Ostali dijelovi ostaju zaštićeni; putanja koja zareže neki od njih daje upozorenje i ne može se obraditi postprocesorom. Odabrana područja i područja ograničena postavkama Boundary zadržavaju svoje navedene granice. **3D Adaptive** koristi istu ovu putanju grube obrade sa svojom adaptivnom strategijom.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Dubina rezanja | 5 |
| Visine | Skok ispod sigurne visine (Retract Z) | isključeno: svaki povezni pomak penje se na Clearance Z |
| Prolazi | Razmak između prolaza | 3 |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Strategija | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Prolazi | Pass starts at | Auto (Inside, Outside: čitaju ih Waterline, Offset rings i nivoi na kojima Adaptive prelazi na Offset rings) |
| Prolazi | Optimal load (% od D) | oko 14.6 (koriste ga Adaptive i Offset rings) |
| Prolazi | Method (samo Adaptive) | Spiral, spirala (Trochoidal, trohoidni) |
| Prolazi | Odmaknute ljuske (Offset shells) | isključeno |
| Prolazi | Gruba obrada preostalog materijala (Rest roughing) | isključeno |
| Prolazi | Optimizacija posmaka (Feed optimization) | isključeno |
| Prilaz alata / odmicanje alata | Ulaz | Helix, radijus prema veličini alata (1 bez alata); dostupni su i Plunge, Ramp i Arc |
| Prilaz alata / odmicanje alata | Između prolaza / Između nivoa | Keep down / Clearance plane (sigurnosna ravan) |

Adaptive planira svaki nivo uz konstantno opterećenje; nivo koji njegov planer odbije reže se pomoću Offset rings, i putanja to navodi. Takav nivo počinje svoje prstenove tamo gdje određuje **Pass starts at** (Inside ili Outside); uz Auto zadržava redoslijed strategije Offset rings, a napomena putanje navodi stranu. Kod strategije Adaptive, **Method** bira Spiral (spirala) ili Trochoidal (trohoidno glodanje). Trochoidal čisti svaki nivo petljama koje ostaju unutar područja tog nivoa. Petlje ulaze vlastitom zavojnicom za izbušivanje i povezuju se preko ravni odmicanja, pa se postavke Entry (ulaz) i povezivanja ne čitaju na trohoidnom nivou. Nivo koji petlje ne mogu rezati reže se planom Spiral, a putanja navodi njegov Z. Offset shells i Rest roughing (gruba obrada preostalog materijala) zadržavaju Offset rings. **Offset shells** omogućava da prstenovi prate površinu modela između nivoa, pa se strma stijenka reže kao konturnom obradom s konstantnim Z (waterline), a ne stepenasto. **Rest roughing** dodaje završni niz nivoa na pola koraka za ono što nivoi ostave neobrađeno. **Feed optimization** usporava teže zahvate ispod programiranog posmaka (nikada iznad njega).

**Najveći razmak između prolaza.** Razmak između prolaza širi od onoga koji vrh alata očisti ostavlja grebene između redova kod Zigzag i Auto, ili stub u sredini prstenova kod Waterline. Zato granica zavisi od vrha, a prstenovi uzimaju polovinu razmaka između prolaza za redove:

| Alat | Zigzag i Auto | Waterline |
|---|---|---|
| Ravno vretenasto glodalo | prečnik | polovina prečnika |
| Torusno glodalo | ravni dio (prečnik umanjen za dva radijusa zaobljenja vrha) ili 0.6 prečnika, veća od te dvije vrijednosti | polovina toga |
| Loptasto glodalo | 0.6 prečnika | 0.3 prečnika |
| Glodalo s izmjenjivim pločicama s napadnim uglom manjim od 90 stepeni | ravni dio na vrhu: 48.4 mm za čeono glodalo od 45 stepeni, iako je njegov navedeni prečnik 60 mm | polovina ravnog dijela na vrhu: 24.2 mm |

Loptasto glodalo, ili torusno glodalo s velikim radijusom zaobljenja vrha, pri svojoj granici ostavlja grebene od najviše jedne desetine svog prečnika.

Veći razmak između prolaza se odbija porukom koja ga imenuje ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)") (razmak između prolaza ostavlja trake koje alat ne može dosegnuti). Rotary Offset i Multi-Axis Rough imaju iste granice.

Kada se **3D Adaptive** vrati na Offset rings, javlja upozorenje **Adaptive fell back to Offset rings**, koje broji po jedan za svaki nivo (i područje) na kojem je došlo do tog vraćanja. Status na stranici operacije navodi svaku napomenu o vraćanju ispod upozorenja: napomene imenuju svako područje i razlog zašto ga adaptivni planer nije mogao rezati. Na primjer, pomaknuta ljuska zadržava Offset rings zato što se podignuti povratni pomaci adaptivnog plana dokazuju na ravni. Upozorenje o vraćanju je savjetodavno: **izlaz kroz postprocesor nije blokiran**, jer prstenovi i dalje prolaze provjeru. Upozorenje o sudaru ili zasijecanju alata u komad i dalje blokira izlaz kroz postprocesor. Da biste promijenili plan, pregledajte imenovano područje, prilagodite njegovu strategiju ili parametre, pa ponovo generišite.

**Povezni pomaci pored preostalog materijala.** Tamo gdje je ranija operacija ostavila materijal na stijenci (na primjer dodatak za obradu ili preširok alat za ugao), povezni pomak koji se spušta pored te stijenke ne prolazi kroz taj materijal brzim hodom. Brzim hodom se spušta do neposredno iznad preostalog materijala i nastavlja posmakom za aksijalno spuštanje, po istoj liniji. Kod loptastog ili torusnog glodala računa se i ugao alata: brzi hod čiji bi zaobljeni ugao prošao kroz preostali materijal pored stijenke izvodi se posmakom na isti način. Napomene putanje to navode, a Verify odbija brzi hod kroz takav materijal koji je još ostao u programu, i to porukom koja ga imenuje.

**Česta odbijanja:** "nothing to cut: the model fills the pocket at every level" (nema šta rezati: model ispunjava džep na svakom nivou); "nothing left to cut - the operations ahead in the program already machined this area" (nije ostalo ništa za rez: prethodne operacije u programu već su obradile ovo područje); "helix radius must be positive and at most the tool radius" (radijus zavojnice mora biti pozitivan i najviše jednak radijusu alata); "optimal load must be in (0, 50] % of the tool diameter" (optimalno opterećenje, izraženo kao procenat prečnika alata, mora biti u dozvoljenom rasponu); "retract plane sits inside the material" (ravan odmicanja nalazi se unutar materijala).

Kada prostor preostaje, ali rezni alat ne može stati, poruka o odbijanju navodi prečnik alata i dodatak za obradu koji se ostavlja. Koristite manji alat ili smanjite dodatak za obradu samo ako to posao dozvoljava. To se razlikuje od modela koji ispunjava svaki nivo, gdje nema ničega što bi se čistilo.

Prije generisanja uspravnog 3D džepa, CamCraft provjerava da li bi šira drška ili držač alata dosegli materijal na **Bottom of Part Z**. Odbija se i sam dodir. Poruka imenuje alat i pojas njegove drške ili držača: podignite Bottom of Part Z ili upotrijebite alat većeg dosega. Ova konzervativna provjera dubine ne uzima u obzir bočni prostor ni ranije uklonjeni materijal, pa dubok posao može biti odbijen čak i tamo gdje se čini da postoji bočni razmak.

3D Pocket prihvata početnu tačku i izlaznu tačku. Svaki nivo se spušta na svom prvom prstenu u tački najbližoj početnoj tački. Redovi strategije Zigzag počinju od svog bližeg kraja. Operacija završava na svom posljednjem prstenu u tački najbližoj izlaznoj tački. Nemoguć odabir se odbija porukom koja ga imenuje. Adaptive i Rest roughing odbijaju te odabire porukom koja ih imenuje.

Okrugli nivo pod strategijom Adaptive koristi kratku spiralu. Šum zaokruživanja odmaka u konturi više ne daje plan koji je tri puta predug.

Operacija obrade preostalog materijala (3D Pocket, Multi-Axis Rough, rest 2D Pocket ili 2D Adaptive) simulira prethodne operacije u svom pozadinskom zadatku. GUI i MCP pozivi ostaju odzivni dok se operacija priprema.

Kada se prolaz ponovo započinje unutar nivoa nakon preskoka preko Retract Z ili Clearance Z (na primjer, na drugoj strani ostrva), CamCraft provjerava da li je neki raniji pravolinijski rezni pomak na toj dubini ili ispod nje već prošao preko tačke ponovnog početka, čime se dokazuje da je cijeli disk alata slobodan (lukovi ne dokazuju da je cijeli disk slobodan). Ako nije dokazano da je cijeli disk slobodan i **Entry** nije **Plunge**, CamCraft ovim redoslijedom pokušava sljedeća spuštanja, bez presijecanja ranijeg pomaka i bez aksijalnog spuštanja u puni materijal: vlastiti **Entry** operacije (**Helix**, **Ramp** ili **Arc**) s ravni reza iznad; cik-cak ulaz pod uglom duž prolaza (napomena `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); ili pravo aksijalno spuštanje (napomena `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Kada je **Entry** postavljen na **Plunge** s alatom koji reže po sredini, ili kada je dokazano da je cijeli disk slobodan, ponovni početak se aksijalno spušta bez napomene.

Ako je na alatu isključeno **Centre cutting**, pri ponovnom početku prolaza unutar nivoa provjerava se i da li su raniji rezni pomaci na toj dubini ili ispod nje očistili jezgro alata (unutar polovine radijusa alata, odnosno četvrtine prečnika alata, od ose ponovnog početka). Kada je jezgro još u punom materijalu, CamCraft pokušava **Helix** ili cik-cak ulaz pod uglom duž prvog reza, a ako nijedno ne stane, odbija operaciju porukom koja je imenuje (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Kada su raniji rezovi očistili jezgro, CamCraft i dalje prvo pokušava čist **Helix** ili **Ramp**; ako nijedno ne stane, ne odbija operaciju, nego se aksijalno spušta preko očišćenog jezgra uz napomenu `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Odabrana lica ograničavaju čišćenje.** 3D džep s odabranim licima čisti samo otisak tih lica, koji se određuje onako kako ih određuje 3D Finish i odrezuje na područje obrade. Odabir koji ne može ograničiti čišćenje odbija se porukom koja ga imenuje, a ne tumači se kao cijeli model: nijedno lice, stijenka gledana s ivice duž ose alata, odabiri na više modela ili otisak izvan područja obrade. 3D džep bez odabira, ili s odabranim cijelim entitetom, čisti cijeli model. Džep otvoren prema ivici dijela reže se preko njegove otvorene ivice, kao u operaciji 2D Pocket; urez uži od alata odbija se porukom koja ga imenuje.

**Alat koji ne reže po sredini (čeono glodalo).** CamCraft ulazi u svaki nivo ovim redoslijedom: iz praznog prostora, slobodno od dijela, a zatim bočnim ulaskom posmakom; inače ulazom pod uglom; nikada aksijalnim spuštanjem u metal. 3D džep na cijelom modelu za svaki takav alat ulazi u svaki nivo aksijalnim spuštanjem u praznom prostoru izvan pripremka, kod planova Adaptive te kod Offset rings i Waterline započetih **Outside**. **Stock to leave** proširuje taj prazni pojas, pa se i kada se ostavlja dodatak za obradu u nivo i dalje ulazi iz praznog prostora. Unutar nivoa, ponovni početak prolaza nakon podizanja najprije se spušta na najbližem kraju ranijeg pravog reza, unutar jednog prečnika alata, gdje je disk već očišćen, i odatle ulazi posmakom; gdje takav kraj nije dokazan, vrijedi gore navedeno pravilo za ulaz u materijal. Spojni povezni pomak ili povezni pomak ponovnog početka nikada ne presijeca posmak već izveden na dubini nivoa. Alat se može aksijalno spustiti i tamo gdje su prethodne operacije u programu (ili vlastita etapa obrade preostalog materijala te operacije, u njenom grubom prolazu) očistile sve ispod njegovog diska, pa se čeono glodalo pri završnoj obradi nakon grube obrade spušta ravno tamo gdje je gruba obrada uklonila pripremak, umjesto da ulazi pod uglom od vrha.

Na nivoima Offset rings i Waterline započetim **Outside**, u prsten do kojeg dopire prazan prostor pored pripremka ulazi se sa strane: alat se spušta u praznom prostoru pored pripremka i prilazi pravolinijski od najbliže ivice pripremka, umjesto ulaza pod uglom ili zavojnice. Taj prilaz se koristi samo tamo gdje je dokazano da je slobodan u odnosu na cijelu konturu pripremka i da ne presijeca vlastiti rez nivoa; u suprotnom prsten zadržava gore opisani ulaz u materijal. Prstenovi ovih nivoa kroz postprocesor se ispisuju kao prilagođeni lukovi, a ne kao mnogo kratkih linija.

Kada je uključeno **Entry positions (pre-drilled)**, svaki nivo običnog niza nivoa aksijalno se spušta pravo niz dokazanu rupu prethodne operacije Drill (bušenje) u istoj postavci; pogledajte [Ulaz kroz prethodno izbušenu rupu](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft gruba obrada 3D džepa: nivoi Waterline uklanjaju pripremak iznad zakrivljene površine kupole](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Primjeri**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Prikaz paralelnih prolaza završne obrade koji prate zakrivljenu površinu.](../../../operation-paths.svg#Finish3D)

**Namjena:** završna obrada 3D površina loptastim glodalom, do zadane tolerancije. Jedna vrsta operacije obuhvata sve uzorke završne obrade; uzorak odaberite prema obliku površine. Koristite je nakon što je 3D džep grubo obradio dio.

**Odabiri:** nisu potrebni; putanja pokriva cijeli model. Uz postavke Boundary, putanja za cijeli model odrezuje se na to područje, a napušta ga i ponovo u njega ulazi preko sigurne ravni.

**Do not touch** na **Geometry > Boundary > Boundaries** štiti i površine modela ili lance ivica u operaciji 3D Finish. Odaberite **Pick protected**, odaberite stavke, odaberite **Done**, postavite **Clearance**, a zatim odaberite **Apply**. CamCraft ograničava područje završne obrade tako da cijeli sklop alata (zubi, drška i držač alata) ostaje na razmaku od zaštićenih stavki na svim visinama, od dubina rezanja pa sve do sigurnosne ravni. Clearance se dodaje na pozitivan **Stock to leave**. Završna provjera obuhvata rezove, ulaze u materijal, odmicanja i povezne pomake brzim hodom; nesigurna putanja se odbija i ne može se obraditi postprocesorom. Zaštićene stavke ostaju istaknute dok je operacija odabrana.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Gornji Z / Donji Z | vrh modela / dno modela: ravan prvog prstena i ravan posljednjeg nivoa |
| Visine | Skok ispod sigurne visine (Retract Z) | isključeno |
| Prolazi | Uzorak | Parallel |
| Prolazi | Visina neravnina | 0.05 |
| Prolazi | Tolerancija tetive | Auto: četvrtina visine neravnina |
| Prolazi | Razmak između prolaza | Auto: iz visine neravnina i alata, po zakonu neravnina |
| Prolazi | Minimalni korak | Auto |
| Prolazi | Rampa između linija / Ulaz u prstenove rampom | isključeno / isključeno |
| Prolazi | Ugao rampe (pri ulasku rampom) | 45° |
| Prolazi | Razmak između prolaza na strmim dijelovima (samo Steep and shallow) | Auto |
| Prolazi | Referentna kugla (samo Pencil) | Nema: svaki konkavni ugao |
| Posmaci | Prvo granični prolaz (samo Parallel) | isključeno |
| Posmaci | Posmak duž granice (uz granični prolaz) | Auto: posmak operacije |

**Boundary pass first** izvodi jedan prolaz duž ruba rasterske putanje Parallel prije njenih linija, s posmakom **Boundary feed**. Svaka linija tada počinje u materijalu u kojem je taj prolaz već napravio rez, pa zahvata samo svoj razmak između prolaza. Prolaz prati pravougaonik oko rasterskih linija. Ima sljedeća ograničenja:

- Radi samo s uzorkom Parallel. Svaki drugi uzorak se odbija dok je opcija uključena.
- Potreban mu je loptasti alat. Ravno vretenasto glodalo ili torusno glodalo odbija se dok je opcija uključena.
- Pravougaonik mora biti rub područja u kojem linije izvode rez. Okruglo područje ili područje u obliku slova L, ili smjer koji je zakrenut u odnosu na stranice područja, odbija se: prolaz bi ostavio dio ruba neobrađen. Poruka imenuje tačku do koje prolaz ne dopire.
- Početne i izlazne tačke odbijaju se dok je opcija uključena.
- Postavke Boundary, odabrane površine i stavke **Do not touch** odsijecaju ovaj prolaz kao i svaki drugi pomak. Prolaz ne prati rub koji one stvaraju. Ako zadiru u rastersku putanju, operacija se odbija dok je opcija uključena: ublažite ih ili isključite opciju.

Isključite opciju da biste generisali operaciju bez tog prolaza.

**Chord tolerance** ograničava grešku kada prilagođene linije i lukovi prate model. Odvojena je od postavke **Cusp height**, koja određuje razmak između prolaza. Taj red je skriven za Pencil, Corner i Geodesic, koji ne koriste ovu postavku.

Za uzorke koji nakon plitkih prolaza dodaju prstenove na stijenkama, **Passes > Steep flanks** je prema zadanim postavkama **Waterlines**. Odaberite **Leave uncut** (`waterlines: false`) da preskočite prstenove na bočnim stranama strmijim od 45°. Operacija upozorava da strme bočne strane ostaju neobrađene. Prije sljedeće operacije provjerite preostali materijal. Generisanje odbija operaciju ako nema plitkog reza. Waterline, Blend i Morph zahtijevaju prstenove.

**Fill openings** je prema zadanim postavkama **Off**: putanja prati model, zajedno s rupama i svime ostalim. Zadajte mu širinu, i zatvorene rupe i džepovi u koje disk te širine ne može ući pokrivaju se poklopcem na svom rubu, tako da prolazi prelaze preko njih, a njihove stijenke ostaju neobrađene. Poklopac prati okolnu površinu preko otvora, tako da prolazi preko njega ostaju glatki. Gdje je rub previsok, preširok ili ima premalo tačaka za takvo prilagođavanje, otvor zadržava ravan poklopac, a napomena uz putanju navodi koliko je takvih otvora. Provjera zasijecanja i dalje koristi stvarni model. Geodesic, Pencil i Corner ne mogu popunjavati otvore i odbijaju se uz poruku koja ih imenuje; isključite **Fill openings** ili odaberite drugi uzorak.

Kada je **Ramp ring entries** uključeno, rampa na prstenu koja se ne može napraviti dovodi do odbijanja operacije; ne zamjenjuje se pravim aksijalnim spuštanjem, jer ništa ne dokazuje da je to spuštanje slobodno od preostalog materijala. Poruka o odbijanju navodi visinu odbijene rampe ("ramp entry at z ... refused" (ulaz rampom na z ... odbijen)). Koristite prilaz za koji je dokazano da je slobodan ili drugu strategiju završne obrade.

**Gap link** (`gap_link`) određuje kako 3D Finish prelazi razmak između dionica po površini. **Jump**, zadana vrijednost, zadržava skok s odmicanjem alata. **Straight** pokušava povezni pomak s posmakom na visinama vrha alata u tim dionicama i provjerava kuglu duž cijelog tog pomaka u odnosu na model. Gdje bi ta linija napravila rez u modelu, CamCraft zadržava povezni pomak Jump. Straight stoga ne garantuje neprekidan posmak preko svakog razmaka. Ovaj izbor se primjenjuje na rasterske dionice; prstenovi uzorka Geodesic zadržavaju svoje skokove. Stariji projekti zadržavaju Jump.

Kada je **Hop below clearance (Retract Z)** uključeno, povezni pomak između dva prstena na istom nivou izvodi se na visini odmicanja. CamCraft provjerava taj povezni pomak u odnosu na model, s kuglom duž cijelog pomaka. Ako bi povezni pomak dodirnuo model, umjesto toga se izvodi na sigurnosnoj visini. Mijenja se samo visina tog poveznog pomaka. Povezni pomak koji ne dodiruje model zadržava visinu odmicanja. Spuštanje na sljedeći prsten provjerava se s visine koju koristi povezni pomak.

Kod loptastog glodala nema zadane dubine rezanja: nivoi se spuštaju za 2 x sqrt(radijus alata x visina neravnina), pa je neravnina ispod kugle približno jednaka vrijednosti Cusp height (nešto veća kod grube vrijednosti Cusp height).

**Ravno vretenasto glodalo ili torusno glodalo (samo Waterline).** Odaberite uzorak Waterline i zadajte **Stepdown**. Na svakom nivou od Top do Bottom rez se izvodi kao cijele petlje oko dijela, pravim pomacima, planiranim prema stvarnom obliku glodala, pa na plitkim površinama između nivoa ostaju tragovi stepenica. Alat se brzim hodom ne spušta niže od 1 mm iznad vrha modela i pripremka, a odatle se spušta i podiže posmakom. Nivoi se planiraju na uvezenoj mreži i provjeravaju u odnosu na nju, kao i kod loptastog glodala: zadana STEP mreža može ležati do 0.005 mm unutar stvarne površine, pa putanja koja ne dodiruje mrežu može zalaziti u CAD model do te vrijednosti. Verify provjerava ima li u ovim rezovima zasijecanja, sa stvarnim glodalom, i mjeri materijal koji ostavljaju. Tragovi stepenica između nivoa prikazuju se kao napomena o neravninama i ne zaustavljaju postprocesor, pa se čista operacija Waterline obrađuje postprocesorom. Materijal u uglu užem od glodala prijavljuje se ("... mm left near move <n> where the flat or bull-nose cannot form the model") i zaustavlja postprocesor: koristite alat čiji radijus odgovara uglu. Svaki drugi uzorak odbija ove alate uz poruku koja ih imenuje. Fill openings, ulazi rampom, pravi povezni pomaci preko razmaka (Gap link: Straight), tolerancija tetive koju je korisnik sam unio, postavke područja, odabrane površine, stavke 'Do not touch' te odabrane početne ili izlazne tačke također se za ove alate odbijaju uz poruku koja ih imenuje.

![CamCraft 3D paralelni prolazi završne obrade koji glatko teku preko sferne kupole loptastim glodalom](../../../images/guide/op-3d-finish-parallel.png)

Uzorci, redoslijedom kojim su navedeni na listi Pattern:

- **Waterline:** prstenovi po nivoima samo na stijenkama.
- **Parallel**, **Parallel - multi**, **Scallop:** prvo linije preko ravnih površina (duž jedne ose, obje ose ili dijagonala), a zatim prstenovi obrađuju stijenke. **Ramp** je Parallel s uvijek uključenim kosim ulazima.
- **Radial**, **Spiral**, **Morphed spiral:** tetive kroz centar, jedna kriva koja se uvija prema unutra ili ta kriva s razmakom prema nagibu ispod nje.
- **Contour**, **Project:** koncentrične petlje vanjske konture modela ili ta kontura podignuta na površinu.
- **Steep and shallow:** prstenovi ne zalaze na plitke površine, a stijenke dobijaju vlastiti razmak (Steep stepover).
- **Blend:** linije zadržavaju ravne površine, a prstenovi svaku dionicu na nagibu većem od 30 stepeni, tako da u pojasu do 45 stepeni rez izvode i jedni i drugi, a stepenasti prijelaz na granici se skida.
- **Flat:** samo dna.
- **Pencil**, **Corner:** duž svakog konkavnog ugla, čisteći ono što tamo ostavi deblja referentna kugla (Pencil) ili vlastita kugla operacije (Corner).
- **Geodesic:** prstenovi koji se od otvorene ivice modela šire po površini. Zatvoreno tijelo nema otvorenu ivicu i odbija se.
- **Morph:** prstenovi waterline te vodeća linija na pola puta između svakog para nivoa.
- **Flow:** linije duž prirodnog toka same površine; na dijelovima bez takvog toka postaju prava rasterska putanja.

**Česta odbijanja:** "3D Finish needs a ball-nose tool, '<tool>' is a ..."; "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose"; "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown"; "3D finish tolerance ... mm reaches the scallop ceiling"; "no surface reaches within one ball radius of the requested depths"; "... needs ... levels (cap ...): refine the spacing or the tolerance"; "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance"; "geodesic needs an open boundary to march from - this model is a closed shell"; "flat-area finishing found no floor flatter than one tolerance inside the programmed depths"; "pencil reference diameter ... does not exceed the op's ball".

3D Finish prima početnu tačku i tačku izlaza. One određuju ugao Parallel rastera u kojem rez počinje i u kojem se završava njegov zadnji prolaz. Odabir koji raster ne može zadržati odbija se uz navođenje njegovog imena. Prolaz završne obrade koji se završava na stijenci može se odmaknuti: provjera to odmicanje alata više ne tumači kao brzi hod u dijelu.

<a id="deburr"></a>

## Skidanje srha

<!-- catalog:examples:start -->
**Primjeri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Prikaz putanje alata koja prati izložene ivice 3D modela.](../../../operation-paths.svg#Deburr)

**Namjena:** obaranje izloženih ivica modela glodalom za obaranje ivica: oboda otvorenog modela ili konveksnog pregiba na kojem se sastaju dvije površine. Konus naliježe na oborenu ivicu. Odaberite ovu operaciju umjesto 2D Chamfer za blago obaranje vlastitih ivica modela na bilo kojoj visini; odaberite 2D Chamfer za skošenje zadane širine i ugla na odabranim ivicama.

**Odabiri:** lanci ivica odabiru samo izložene ivice na tim lancima. Uz cijeli model, ili uz odabire koji ne sadrže nijedan lanac ivica, Skidanje srha automatski pronalazi ivice. Odabiri površina određuju model; ne ograničavaju vođenje alata na tu površinu. Postavke granice se odbijaju: nema područja koje bi se ograničilo. Dimenzije i broj prolaza nalaze se na kartici Geometry; nema zasebne kartice Passes niti Lead in / Lead out (prilaz alata / odmicanje alata).

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Način obaranja ivice | Constant width (ili Constant depth) |
| Geometry | Širina obaranja ivice | 0.5; prikazano u načinu Constant width |
| Geometry | Dubina obaranja | 0.25; prikazano u načinu Constant depth |
| Geometry | Profil obaranja | Chamfer (Round se odbija s trenutnim glodalom za obaranje ivica) |
| Geometry | Broj prolaza | 1 (1 do 100) |
| Geometry | Minimalni ugao ivice | 40 stepeni za novu operaciju |
| Geometry | Preskoči okrugle otvore | isključeno; opcionalni minimalni i maksimalni prečnik otvora |
| Geometry | Nedostupne ivice | Skip with note (ili Refuse) |
| Visine | Window Top Z / Window Bottom Z | vrh modela / dno modela |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

Na kartici **Geometry**, **Constant width** održava **širinu tetive** skošenja preko ivice. **Constant depth** održava okomitu dubinu od izvorne ivice do površine skošenja. Nijedno od toga nije direktan Z odmak vrha alata: CamCraft pronalazi dodirne tačke konusa s obje susjedne površine. Otvoreni obod koristi ortogonalnu virtuelnu drugu površinu. Površina bez valjanog dodira s konusom odbija se umjesto da joj se dodijeli približan rez.

Na primjer, tetiva od 0.5 mm na ivici od 90 stepeni ima okomitu dubinu obaranja od 0.25 mm. Postavite **Number of passes** na 2 da biste to obaranje dostigli u dva koraka jednake veličine, od plitkog do pune veličine. Nakon svakog prolaza alat se odmiče na sigurnu visinu prije ponovnog ulaska. **Constant width** preskače klinove oštrije od 30 stepeni; **Constant depth** preskače klinove tuplje od 150 stepeni. Napomene uz putanju navode te preskočene ivice.

Ravni **Window Top Z / Window Bottom Z** ograničavaju vrh alata, a ne samu ivicu. Ivica koja izlazi izvan prozora odsijeca se duž vlastite linije. Svaki prolaz mora stati u prozor: "a pass leaves the tip window" (prolaz izlazi iz prozora vrha alata) znači da treba proširiti prozor ili koristiti manje prolaza. **Round** ostaje nedostupan s glodalom za obaranje ivica s oštrim konusom: "a Round break profile needs a ball-tipped cutter" (za profil obaranja Round potrebno je glodalo s kuglastim vrhom); odaberite **Chamfer**.

**Nekompatibilna promjena datoteke:** format projekta verzije 76 pohranjuje nove dimenzije obaranja. Pri učitavanju operacije Skidanje srha iz verzije 75 ili ranije, njena stara širina množi se sa sqrt(2), čime se stari odmak od ivice pretvara u širinu tetive na ivici od 90 stepeni, i odabire se jedan prolaz Constant width Chamfer. Na primjer, stara širina od 0.5 mm postaje približno 0.7071 mm. Starije verzije programa ne mogu čitati noviji format projekta; po potrebi sačuvajte stariju kopiju i ponovo generišite Skidanje srha da biste prije postprocesiranja provjerili stvarne dodire s površinama.

Na kartici Geometry, **Exclude the picked edges** dodaje odabrane lance ivica na listu isključenih. Isključene ivice ostaju oštre, i onda kada su odabrane i za rezanje. Isključeni lanac koji nedostaje odbija se uz navođenje njegovog imena.

Minimalni ugao ivice uklanja plitke konveksne pregibe iz automatskog skupa ivica. Filter otvora ostavlja prepoznate obode okruglih otvora čiji je prečnik unutar zadanog raspona. Ova dva filtera ne uklanjaju izričito odabranu ivicu. Svaka preskočena grupa daje napomenu uz putanju alata. Starije datoteke bez minimalnog ugla zadržavaju nula stepeni, pa njihov automatski skup ivica ostaje nepromijenjen. Pohranjeni odabir lanca ivica sada daje rez samo na tim ivicama i mora se jednom ponovo generisati.

**Unreachable edges** određuje šta se radi s ivicama strmijim nego što konus može dosegnuti. **Skip with note** ih izostavlja i prijavljuje broj preskočenih. **Refuse** zaustavlja generisanje, navodi taj broj i ne ostavlja nikakvu putanju alata. Ivice izvan visinskog prozora se ne broje. Pročitajte napomene prije postprocesiranja.

**Uobičajena odbijanja:** "Deburr rides its cone over the edge - it needs a chamfer mill" (skidanje srha vodi svoj konus preko ivice - potrebno je glodalo za obaranje ivica); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (obaranje seže ... mm uz bočnu površinu konusa, a spiralni utor alata ima ... mm); "deburr found no exposed edge inside the programmed window" (skidanje srha nije pronašlo nijednu izloženu ivicu unutar programiranog prozora); "deburr clearance plane below the window top - the plunge would start inside the cut" (sigurnosna ravan za skidanje srha je ispod vrha prozora - aksijalno spuštanje počelo bi unutar reza).

Skidanje srha prima početnu tačku i tačku izlaza. Lanac najbliži početnoj tački reže se prvi, od njegovog najbližeg kraja. Rez na lancu najbližem tački izlaza izvodi se zadnji. Nemoguć odabir odbija se uz navođenje njegovog imena. To obuhvata i početnu tačku i tačku izlaza na istom lancu dok preostaju drugi lanci.

## Na modelu smanjene vjernosti

STEP model uvezen grublje nego što uvoznik garantuje označava se kao model smanjene vjernosti. Operacije 3D Pocket (džep) i 3D Finish (završna obrada) i dalje se provjeravaju prema njemu, uz tolerancije pooštrene za onoliko koliko je model grublji: strože, nikada blaže. Kada taj višak potroši cijelu jednu toleranciju (za 3D Finish to je njegova vlastita Cusp height), postprocesor odbija operaciju: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Provjere operacije Skidanje srha još ne uzimaju taj višak u obzir, pa se ona odbija na svakom modelu smanjene vjernosti: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
