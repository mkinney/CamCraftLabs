+++
title = "Operacije 3D glodanja"
description = "Po jedno poglavlje za svaku vrstu 3D glodanja: čemu služi, njezine ključne postavke i zadane vrijednosti, što odabire i odbijanja na koja ćete najvjerojatnije naići."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova je stranica referenca za vrste u grupi **Milling 3D** na vrpci [operacija](@/guide/operations/_index.md): 3D Pocket, 3D Finish i Deburr. Za same kartice i za ono što se odabire klikom pogledajte tu stranicu; za to što odbijanje općenito znači pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Duljine su u mm (u inčima u dokumentu u inčima), a posmaci u mm/min (in/min). Zadane vrijednosti u nastavku su one s kojima započinje novostvorena operacija: posmak 1200, posmak poniranja 300, istosmjerno glodanje uključeno, sigurnosna visina 25 iznad vrha pripremka, gornja razina na vrhu modela, donja razina na dnu modela, dubina reza 5 i bočni pomak 3. Operacija kojoj je promijenjena vrsta zadržava brojeve koje je već imala. Nova operacija 3D Pocket stvorena s alatom postavlja polumjer ulazne zavojnice na 0.4 x polumjer alata, zaokruženo na 0.01 mm i ograničeno na polumjer alata. Bez alata početni je polumjer zavojnice 1.

Sve tri vrste rade iz samog modela: područje u kojem rade sjena je modela gledana odozgo, a razine, površine i rubovi dolaze iz faceta modela. Deburr može suziti svoj skup rubova odabranim lancima, kako je opisano u nastavku. 3D Pocket i 3D Finish koriste postavke granice obrade (Boundary) na kartici Geometry (containment, odmak, dodatne granice obrade) za obradu manjeg područja; **3D Pocket** također podržava zaštićene plohe i rubove **Do not touch** (pri čemu rezni dio s utorima, dršku i držač alata drži podalje pri svakom rezu, ulazu, podizanju ljuske, prolazu za preostali materijal i spojnom pomaku brzim hodom, na zadanoj vrijednosti **Clearance** uvećanoj za **Stock to leave**, a istaknuti su u prikazu dok su odabrani). Deburr nema područje koje bi trebalo ograničiti.

**Nekompatibilna promjena datoteke:** zaštita Do not touch koristi verziju 73 formata projekta. Izdanja programa koja čitaju samo verziju 72 ili stariju odbijaju noviju datoteku umjesto da odbace zaštitu. Stariji projekti učitavaju se s praznom zaštitom. Sačuvajte stariju kopiju ako vam je potrebno starije izdanje programa.

U stezanju za glodanje poravnatom s izratkom **3D Pocket**, **3D Adaptive** i **3D Finish** čitaju model, visine i kontrole područja u koordinatnom sustavu tog stezanja. Ondje su podržane odabrane izvorne plohe i kontrole granice obrade (Boundary). To ne omogućuje nagib ravnine operacije ni druge neprovjerene vrste; one i dalje dobivaju odbijanja koja ih imenuju. Pogledajte [Postavke stezanja](@/guide/set-up/setups.md).

Svaka vrsta provjerava svoj alat: 3D Pocket reže ravnim vretenastim glodalom, kuglastim ili torusnim glodalom, 3D Finish kuglastim glodalom (ili, samo u svom uzorku Waterline, ravnim vretenastim ili torusnim glodalom), a Deburr glodalom za skošenja. Pogrešan alat odbija se uz poruku koja ga imenuje ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), a za dokument bez prikladnog alata javlja se da ga treba dodati u biblioteku alata.

Plavo prikazuje gibanje operacije; iscrtkano narančasto prikazuje prilaz i povrat alata; sivo prikazuje obradak. Ove sheme nisu generirane NC putanje alata i nisu u mjerilu.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Primjeri**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Prikaz prolaza grube obrade na uzastopnim razinama oko 3D modela.](../../../operation-paths.svg#Pocket3D)

**Namjena:** gruba obrada 3D izratka razinu po razinu, od Top Z do Bottom Z. Na svakoj razini alat čisti oko materijala koji stoji iznad nje, pa razine prate oblik modela, a ne jedno ravno dno. Odaberite je umjesto 2D Pocket kada je izradak 3D oblik i ostavite dodatak za obradu koji će skinuti 3D Finish.

**Odabir:** nije potreban; gruba obrada izvodi se oko cijelog modela. Operacije koje su u programu prije nje uzimaju se u obzir: reže samo ondje gdje njihov materijal još stoji.

Putanja alata za grubu obradu cijelog modela čisti sve do konture pripremka, uključujući pripremak daleko izvan siluete modela. Kod zareza otvorenog sa strane prelazi preko otvorenog ruba, tako da ne ostavlja greben veličine polumjera alata. Drugi izratci ostaju zaštićeni; putanja alata koja zareže u neki od njih daje upozorenje i ne može se postprocesirati. Odabrana područja i područja kojima upravlja granica obrade (Boundary) zadržavaju svoje navedene granice. **3D Adaptive** koristi tu istu putanju alata za grubu obradu sa svojom adaptivnom strategijom.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Dubina reza | 5 |
| Visine | Skok ispod sigurnosne visine (Povrat Z) | isključeno: svaki spojni pomak penje se na Clearance Z |
| Prolazi | Bočni pomak | 3 |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Strategija | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Prolazi | Prolaz počinje na | Auto (Inside, Outside: čitaju ih Waterline, Offset rings i zamjenske razine strategije Adaptive) |
| Prolazi | Optimal load (% od D) | oko 14.6 (koriste ga Adaptive i Offset rings) |
| Prolazi | Metoda (samo Adaptive) | Spirala (trohoidno) |
| Prolazi | Odmaknute ljuske | isključeno |
| Prolazi | Gruba obrada preostalog materijala | isključeno |
| Prolazi | Optimizacija posmaka | isključeno |
| Prilaz / odmicanje alata (Lead in / Lead out) | Ulaz alata | Zavojnica, polumjer prema veličini alata (1 bez alata); dostupni su i Plunge, Ramp i Arc |
| Prilaz / odmicanje alata (Lead in / Lead out) | Između prolaza / Između razina | Ostanak dolje / Sigurnosna ravnina |

Adaptive planira svaku razinu s konstantnim opterećenjem; razina koju njegov planer odbije reže se strategijom Offset rings, i to je navedeno u putanji alata. Takva razina započinje svoje prstenove ondje gdje određuje **Pass starts at** (Inside ili Outside); uz Auto zadržava redoslijed strategije Offset rings, a napomena putanje alata navodi stranu. Kod strategije Adaptive **Method** bira između Spiral (spirala) i Trochoidal. Trochoidal čisti svaku razinu petljama koje ostaju unutar područja te razine. Petlje ulaze vlastitom zavojnicom za provrt i povezuju se preko ravnine povlačenja, pa se postavke Entry i spojnih pomaka ne čitaju na trohoidnoj razini. Razina koju petlje ne mogu rezati reže se planom Spiral, a putanja alata navodi njezin Z. Offset shells i Rest roughing zadržavaju Offset rings. **Offset shells** omogućuje da prstenovi prate površinu modela između razina, pa se strma stijenka reže kao kod strategije Waterline umjesto stepenasto. **Rest roughing** dodaje završni niz međurazina na pola koraka za ono što razine ostave neobrađeno. **Feed optimization** usporava teže zahvate ispod programiranog posmaka (nikada iznad njega).

**Najveći bočni pomak.** Bočni pomak veći od onoga što vrh alata čisti ostavlja grebene između redova kod Zigzag i Auto ili stup neobrađenog materijala u sredini prstenova kod Waterline. Stoga granica ovisi o vrhu, a prstenovi dopuštaju polovicu bočnog pomaka redova:

| Alat | Zigzag i Auto | Waterline |
|---|---|---|
| Vretenasto glodalo s okomitim kutovima | promjer | polovica promjera |
| Torusno glodalo | ravni dio (promjer umanjen za dva kutna radijusa) ili 0.6 promjera, ono što je veće | polovica toga |
| Kuglasto glodalo | 0.6 promjera | 0.3 promjera |
| Glodalo s izmjenjivim pločicama i kutom namještanja oštrice manjim od 90 stupnjeva | ravni dio na vrhu: 48.4 mm za čeono glodalo od 45 stupnjeva, iako mu je navedeni promjer 60 mm | polovica ravnog dijela na vrhu: 24.2 mm |

Kuglasto glodalo ili torusno glodalo s velikim kutnim radijusom na svojoj granici ostavlja grebene od najviše desetine svojeg promjera.

Veći bočni pomak odbija se porukom koja ga imenuje ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (bočni pomak ostavlja pojaseve koje alat ne može dosegnuti; navodi se najveća dopuštena vrijednost za tu strategiju)). Rotary Offset i Multi-Axis Rough (višeosna gruba obrada) imaju iste granice.

Kada **3D Adaptive** prijeđe na rezervnu strategiju Offset rings, prikazuje upozorenje **Adaptive fell back to Offset rings**, koje broji po jedan za svaku razinu (i područje) na kojoj se to dogodilo. Status na stranici operacije ispod upozorenja navodi svaku napomenu o takvom prijelazu: napomene imenuju svako područje i razlog zašto ga adaptivni planer nije mogao rezati. Na primjer, ljuska s odmakom (offset shell) zadržava Offset rings jer se podignuti povratni pomaci adaptivnog plana dokazuju na ravnini. Upozorenje o prijelazu samo je informativno: **postprocesiranje se ne zadržava**, jer prsteni i dalje prolaze verifikaciju. Upozorenje na sudar ili neželjeno zarezivanje alata u dio i dalje blokira postprocesiranje. Da biste promijenili plan, pregledajte imenovano područje, prilagodite njegovu strategiju ili parametre, a zatim ponovno generirajte.

**Spojni pomaci uz preostali materijal.** Ako je ranija operacija ostavila materijal na stijenci (na primjer dodatak za završnu obradu ili zato što je alat preširok za kut), spojni pomak bez rezanja koji se spušta uz tu stijenku ne prolazi kroz taj materijal brzim hodom. Brzim hodom spušta se do neposredno iznad preostalog materijala i nastavlja posmakom poniranja po istoj liniji. Kod kuglastog ili torusnog glodala računa se i kut alata: brzi hod pri kojem bi zaobljeni kut alata prošao kroz preostali materijal uz stijenku izvodi se posmakom na isti način. To se navodi u napomenama uz putanju alata, a svaki brzi hod kroz takav materijal koji još ostane u programu verifikacija (Verify) odbija porukom koja ga imenuje.

**Česta odbijanja:** "nothing to cut: the model fills the pocket at every level" (nema se što rezati: model ispunjava džep na svakoj razini); "nothing left to cut - the operations ahead in the program already machined this area" (nije ostalo ništa za rezanje: prethodne operacije u programu već su obradile ovo područje); "helix radius must be positive and at most the tool radius" (polumjer zavojnice mora biti pozitivan i ne veći od polumjera alata); "optimal load must be in (0, 50] % of the tool diameter" (optimalno opterećenje mora biti unutar dopuštenog raspona postotka promjera alata); "retract plane sits inside the material" (ravnina povrata alata nalazi se unutar materijala).

Kada prostor još postoji, ali glodalo u njega ne može stati, poruka o odbijanju navodi promjer alata i dodatak za završnu obradu. Upotrijebite manji alat ili smanjite dodatak za obradu samo ako to posao dopušta. To se razlikuje od slučaja u kojem model ispunjava svaku razinu, gdje nema cilja koji bi se očistio.

Prije generiranja uspravnog džepa operacijom 3D Pocket CamCraft provjerava bi li širi dio drške ili držač alata dosegnuo materijal na **Bottom of Part Z**. Odbija se i sam dodir. Poruka imenuje alat i pojas njegove drške ili držača alata: podignite Bottom of Part Z ili upotrijebite alat veće korisne duljine. Ova konzervativna provjera dubine ne uzima u obzir bočni prostor ni ranije uklonjeni materijal, pa duboka obrada dijela može biti odbijena i ondje gdje se čini da postoji bočna zračnost.

Operacija za džep 3D Pocket prihvaća početnu točku i točku izlaska. Svaka se razina spušta na svom prvom prstenu u točki najbližoj početnoj točki. Zigzag redovi počinju od svog bližeg kraja. Operacija završava na svom posljednjem prstenu u točki najbližoj točki izlaska. Nemoguć odabir odbija se porukom koja ga imenuje. Adaptive i gruba obrada Rest roughing odbijaju te odabire porukom koja ih imenuje.

Okrugla razina u strategiji Adaptive dobiva kratku spiralu. Šum zaokruživanja odmaka u konturi više ne daje plan koji je tri puta predug.

Operacija obrade preostalog materijala (džep 3D Pocket, Multi-Axis Rough (višeosna gruba obrada), 2D Pocket ili 2D Adaptive za preostali materijal) u svom pozadinskom zadatku simulira prethodne operacije. GUI i MCP pozivi ostaju responzivni dok se operacija priprema.

Kada prolaz ponovno počinje unutar razine nakon preskoka preko Retract Z ili Clearance Z (na primjer na drugoj strani otoka), CamCraft provjerava je li raniji pravocrtni rezni pomak na toj dubini ili ispod nje već prešao preko točke ponovnog početka, čime se dokazuje da je cijeli krug alata slobodan (lukovi ne dokazuju da je cijeli krug slobodan). Ako nije dokazano da je cijeli krug slobodan i **Entry** nije **Plunge**, CamCraft redoslijedom isprobava ova spuštanja, bez presijecanja ranijeg pomaka i bez poniranja u puni materijal: vlastiti **Entry** operacije (**Helix**, **Ramp** ili **Arc**) s rezne ravnine iznad; cik-cak rampa duž prolaza (napomena `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); ili ravno poniranje (napomena `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Kada je **Entry** postavljen na **Plunge** uz alat koji reže središtem ili kada je dokazano da je cijeli krug slobodan, pri ponovnom početku alat ponire bez napomene.

Ako je za alat isključeno **Centre cutting**, pri ponovnom početku prolaza unutar razine provjerava se i jesu li raniji rezni pomaci na toj dubini ili ispod nje očistili jezgru alata (unutar polovice polumjera alata, odnosno četvrtine promjera alata, oko osi ponovnog početka). Kada je jezgra još u punom materijalu, CamCraft pokušava **Helix** ili cik-cak rampu duž prvog reza te odbija operaciju porukom koja je imenuje ako nijedno od toga ne stane (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Kada su raniji rezovi očistili jezgru, CamCraft ipak najprije pokušava čisti **Helix** ili **Ramp**; ako nijedno ne stane, ne odbija operaciju, nego ponire preko očišćene jezgre uz napomenu `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Odabrane plohe ograničavaju čišćenje.** Džep 3D Pocket s odabranim plohama čisti samo tlocrtni otisak odabranih ploha, koji se određuje onako kako ih određuje 3D Finish i obrezuje na područje obrade. Odabir koji ne može ograničiti čišćenje odbija se porukom koja ga imenuje, a ne tumači se kao cijeli model: nijedna ploha, stijenka koja se gledano duž osi alata vidi samo kao rub, odabiri na više modela ili otisak izvan područja obrade. 3D Pocket bez odabira ili na cijelom entitetu čisti cijeli model. Džep otvoren prema rubu dijela reže se i preko otvorenog ruba, kao u 2D Pocket; usjek uži od alata odbija se porukom koja ga imenuje.

**Alat koji ne reže središtem (čeono glodalo).** CamCraft ulazi u svaku razinu ovim redoslijedom: iz praznog prostora, izvan dijela, pa bočnim ulaskom posmakom; inače po rampi; nikada poniranjem u metal. Operacija za džep 3D Pocket na cijelom modelu ulazi u svaku razinu poniranjem u praznom prostoru izvan pripremka za svaki takav alat, na planovima Adaptive te na Offset rings i Waterline pokrenutima s **Outside**. **Stock to leave** proširuje taj pojas praznog prostora, pa se u razinu i dalje ulazi iz praznog prostora kada se ostavlja dodatak. Unutar razine, ponovni početak prolaza nakon podizanja alata najprije se spušta na najbližem kraju ranijeg pravocrtnog reza, unutar jednog promjera alata, gdje je krug već očišćen, i odatle ulazi posmakom; ako takav kraj nije dokazan, vrijedi gore navedeno pravilo ulaza. Spojni pomak za povezivanje ili ponovni početak nikada ne presijeca posmični pomak već izveden na dubini razine. Alat smije ponirati i ondje gdje je prethodni dio programa (ili vlastiti dio operacije za preostali materijal, u svom grubom prolazu) očistio sve ispod njegova kruga, pa čeono glodalo koje izvodi završnu obradu nakon grube obrade ponire ravno ondje gdje je gruba obrada uklonila materijal pripremka, umjesto da se s vrha spušta po rampi.

Na razinama Offset rings i Waterline pokrenutima s **Outside**, u prsten do kojeg dopire prazan prostor pored pripremka ulazi se sa strane: alat se spušta u praznom prostoru pored pripremka i uvodi ravno od najbližeg ruba pripremka, umjesto po rampi ili zavojnici. Taj se uvodni pomak koristi samo kada je dokazano da je slobodan u odnosu na cijelu konturu pripremka i kada ne presijeca vlastiti rez razine; inače prsten zadržava gore opisani ulaz. Prsteni ovih razina postprocesiraju se kao prilagođeni lukovi, a ne kao mnogo kratkih linija.

Kada je uključeno **Entry positions (pre-drilled)**, svaka razina običnog niza razina ponire ravno u dokazanu rupu operacije bušenja (Drill) koja prethodi u istom stezanju; pogledajte [Ulaz kroz prethodno izbušenu rupu](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft gruba obrada 3D džepa: razine konturne obrade na konstantnoj visini Z uklanjaju materijal pripremka iznad zakrivljene površine kupole](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Primjeri**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Prikaz paralelnih prolaza završne obrade koji prate zakrivljenu površinu.](../../../operation-paths.svg#Finish3D)

**Namjena:** završna obrada 3D površina kuglastim glodalom, na zadanu toleranciju. Jedna vrsta operacije obuhvaća sve uzorke završne obrade; uzorak odaberite prema obliku terena. Upotrijebite je nakon što je džep 3D Pocket grubo obradio dio.

**Odabiri:** nisu potrebni; putanja alata pokriva cijeli model. Uz postavke granice obrade (Boundary), putanja alata za cijeli model obrezuje se na to područje te ga napušta i ponovno u njega ulazi preko sigurnosne ravnine.

**Do not touch** na **Geometry > Boundary > Boundaries** štiti i plohe modela ili lance bridova u operaciji 3D Finish. Odaberite **Pick protected**, odaberite stavke, odaberite **Done**, postavite **Clearance**, a zatim pritisnite **Apply**. CamCraft ograničava područje završne obrade tako da cijeli sklop alata (rezni dio, drška i držač alata) ne dolazi u dodir sa zaštićenim stavkama na cijeloj visini, od dubina rezanja do sigurnosne ravnine. Vrijednost Clearance pribraja se pozitivnoj vrijednosti **Stock to leave**. Konačna provjera obuhvaća rezove, ulaze, podizanja i spojne pomake brzim hodom; nesigurna putanja alata odbija se i ne može se postprocesirati. Zaštićene stavke ostaju istaknute dok je operacija odabrana.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Gornji Z / donji Z | vrh modela / dno modela: ravnina prvog prstena i ravnina posljednje razine |
| Visine | Skok ispod sigurnosne visine (Povrat Z) | isključeno |
| Prolazi | Uzorak | Parallel |
| Prolazi | Visina šiljka | 0.05 |
| Prolazi | Tolerancija tetive | Automatski: četvrtina visine šiljka |
| Prolazi | Bočni pomak | Automatski: iz visine šiljka i alata prema zakonu šiljka |
| Prolazi | Minimalni korak | Auto |
| Prolazi | Rampa između linija / Ulazi u prstenove po rampi | isključeno / isključeno |
| Prolazi | Kut rampe (pri ulazu po rampi) | 45° |
| Prolazi | Bočni pomak na strmim dijelovima (samo Steep and shallow) | Auto |
| Prolazi | Referentna kugla (samo Pencil) | Nema: svaki konkavni kut |
| Posmaci | Najprije prolaz po granici obrade (samo Parallel) | isključeno |
| Posmaci | Posmak na granici obrade (uz prolaz po granici obrade) | Automatski: posmak operacije |

**Boundary pass first** reže jedan prolaz uz rub rasterske putanje Parallel prije njezinih linija, s posmakom **Boundary feed**. Svaka linija tada počinje u materijalu koji je taj prolaz već izrezao, pa zahvaća samo širinu svojeg bočnog pomaka. Prolaz slijedi pravokutnik oko linija rasterske putanje. Za taj prolaz vrijede sljedeća ograničenja:

- Radi samo s uzorkom Parallel. Svaki drugi uzorak odbija se dok je potvrdni okvir uključen.
- Potreban mu je kuglasti alat. Ravno vretenasto glodalo ili torusno glodalo odbija se dok je potvrdni okvir uključen.
- Pravokutnik mora biti rub područja koje linije režu. Okruglo područje ili područje u obliku slova L, kao i smjer zakrenut u odnosu na stranice područja, odbija se: prolaz bi ostavio dio ruba neizrezan. U poruci se navodi točka do koje prolaz ne dopire.
- Početne i izlazne točke odbijaju se dok je potvrdni okvir uključen.
- Postavke granice obrade, odabrane plohe i stavke **Do not touch** obrezuju taj prolaz kao i svaki drugi pomak. Prolaz ne slijedi rub koji one stvaraju. Ako zarežu u rastersku putanju, operacija se odbija dok je potvrdni okvir uključen: ublažite ih ili isključite potvrdni okvir.

Isključite potvrdni okvir da biste generirali operaciju bez tog prolaza.

**Chord tolerance** ograničava pogrešku kada prilagođene linije i lukovi slijede model. Odvojena je od postavke **Cusp height**, koja određuje razmak prolaza. Taj je redak skriven za Pencil, Corner i Geodesic, koji ne koriste ovu postavku.

Za uzorke koji nakon prolaza po položitim dijelovima dodaju prstenove na stijenkama, **Passes > Steep flanks** zadano je postavljeno na **Waterlines**. Odaberite **Leave uncut** (`waterlines: false`) da biste preskočili prstenove na bokovima strmijima od 45°. Operacija upozorava da strmi bokovi ostaju neizrezani. Provjerite preostali materijal prije sljedeće operacije. Generiranje odbija operaciju ako nema reza na položitim dijelovima. Waterline, Blend i Morph zahtijevaju prstenove.

**Fill openings** je zadano **Off**: putanja alata slijedi model, zajedno s rupama i svime ostalim. Zadajte širinu, pa se zatvorene rupe i džepovi u koje disk te širine ne može ući pokrivaju poklopcem na svojem rubu, tako da prolazi prelaze preko njih, a njihove stijenke ostaju neizrezane. Poklopac slijedi okolnu površinu preko otvora, pa prolazi preko njega ostaju glatki. Ako je rub previsok, preširok ili ima premalo točaka za takvo prilagođavanje, otvor zadržava ravni poklopac, a u napomeni uz putanju alata piše koliko ih je takvih. Provjera neželjenog zarezivanja i dalje koristi stvarni model. Geodesic, Pencil i Corner ne mogu popunjavati otvore i odbijaju se uz poruku koja ih imenuje; isključite **Fill openings** ili odaberite drugi uzorak.

Kada je uključeno **Ramp ring entries**, rampa na prstenu koja se ne može izvesti uzrokuje odbijanje operacije; ne zamjenjuje se ravnim poniranjem, jer ništa ne dokazuje da poniranje prolazi bez dodira s preostalim materijalom. U poruci o odbijanju navodi se visina odbijene rampe ("ramp entry at z ... refused"). Upotrijebite prilaz za koji je dokazano da je slobodan ili drugu strategiju završne obrade.

**Gap link** (`gap_link`) određuje kako 3D Finish prelazi razmak između dionica na površini. **Jump**, zadana vrijednost, zadržava preskok s povratom alata. **Straight** pokušava spojni pomak s posmakom na visinama vrha alata na krajevima dionica i provjerava volumen koji kugla pritom prijeđe u odnosu na model. Gdje bi ta linija rezala model, CamCraft zadržava spoj Jump. Straight stoga ne jamči neprekinut posmak preko svakog razmaka. Ovaj se izbor primjenjuje na dionice rasterske putanje; geodetski prstenovi zadržavaju svoje preskoke. Stariji projekti zadržavaju Jump.

Kada je uključeno **Hop below clearance (Retract Z)**, spojni pomak između dvaju prstenova na istoj razini izvodi se na visini povrata alata. CamCraft provjerava taj spojni pomak u odnosu na model pomoću volumena koji kugla prijeđe. Ako bi spojni pomak dodirnuo model, umjesto toga izvodi se na sigurnosnoj visini. Mijenja se samo visina tog spojnog pomaka. Spojni pomak koji ne dodiruje model zadržava visinu povrata. Spuštanje na sljedeći prsten provjerava se od visine koju spojni pomak koristi.

S kuglastim glodalom nema dubine reza: razine se spuštaju za 2 x sqrt(polumjer alata x Cusp height), pa je šiljak ispod kugle približno jednak vrijednosti Cusp height (malo veći pri gruboj vrijednosti Cusp height).

**Ravno vretenasto glodalo ili torusno glodalo (samo Waterline).** Odaberite uzorak Waterline i zadajte **Stepdown**. Svaka razina od Top do Bottom reže se kao cijele petlje oko izratka ravnim pomacima, isplaniranima prema stvarnom obliku glodala, pa na položitim dijelovima između razina ostaju tragovi stepenica. Alat se brzim hodom ne spušta niže od 1 mm iznad vrha modela i pripremka, a odande se s posmakom spušta i podiže. Razine se planiraju na uvezenoj mreži i provjeravaju u odnosu na nju, kao i kod kuglastog alata: zadana STEP mreža može ležati do 0.005 mm unutar stvarne površine, pa putanja alata koja ne dira mrežu može najviše za toliko zadirati u CAD model. Verifikacija (Verify) provjerava te rezove na neželjeno zarezivanje sa stvarnim glodalom i mjeri materijal koji ostaje za njima. Tragovi stepenica između razina prikazuju se kao napomena o šiljku i ne zaustavljaju postprocesiranje, pa se čisti Waterline može postprocesirati. Preostali materijal u kutu užem od glodala navodi se u poruci ("... mm left near move <n> where the flat or bull-nose cannot form the model" (materijal ostaje ondje gdje ravno ili torusno glodalo ne može oblikovati model)) i zaustavlja postprocesiranje: upotrijebite alat čiji polumjer odgovara kutu. Svaki drugi uzorak odbija ove alate i u poruci ih imenuje. Za njih se također odbijaju, uz poruku koja ih imenuje: popunjavanje otvora, ulazi po rampi, ravni spojni pomaci preko razmaka, zadana tolerancija tetive, ograničenja područja, odabrane plohe, stavke 'Do not touch' te odabir početne ili izlazne točke.

![CamCraft 3D paralelni prolazi završne obrade koji glatko teku preko sferne kupole kuglastim glodalom](../../../images/guide/op-3d-finish-parallel.png)

Uzorci, redoslijedom kojim su navedeni na popisu Pattern:

- **Waterline:** prstenovi na razinama, samo na stijenkama.
- **Parallel**, **Parallel - multi**, **Scallop:** najprije linije po ravnim dijelovima (uzduž jedne osi, obiju osi ili po dijagonalama), a zatim prstenovi obrađuju stijenke. **Ramp** je Parallel s uvijek uključenim kosim ulazima.
- **Radial**, **Spiral**, **Morphed spiral:** tetive kroz središte, jedna spirala koja se uvija prema unutra ili ta ista krivulja s razmakom prema nagibu ispod nje.
- **Contour**, **Project:** koncentrične petlje konture modela ili kontura podignuta na površinu.
- **Steep and shallow:** prstenovi se ne izvode na položitim dijelovima, a stijenke dobivaju vlastiti razmak (Steep stepover).
- **Blend:** linije zadržavaju ravne dijelove, a prstenovi svaki prolaz na dijelovima strmijima od 30 stupnjeva, pa pojas do 45 stupnjeva režu i jedni i drugi, čime se uklanja stepenasti rub na njihovoj granici.
- **Flat:** samo ravna dna.
- **Pencil**, **Corner:** uzduž svakog konkavnog kuta, čiste ono što ondje ostavlja deblja referentna kugla (Pencil) ili kugla same operacije (Corner).
- **Geodesic:** prstenovi koji se od otvorenog ruba modela šire po površini. Zatvoreno tijelo nema otvoreni rub i odbija se.
- **Morph:** prstenovi Waterline i još jedna vodilica na pola puta između svakog para razina.
- **Flow:** linije uzduž prirodnog smjera same površine; na dijelovima bez takvog smjera prelaze u ravnu rastersku putanju.

**Uobičajena odbijanja:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (potreban je kuglasti alat); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (alat je ravno vretenasto glodalo, a uzorak Parallel reže kuglastim glodalom: odaberite uzorak Waterline i zadajte dubinu reza ili upotrijebite kuglasto glodalo); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (s ravnim vretenastim glodalom treba zadati dubinu reza); "3D finish tolerance ... mm reaches the scallop ceiling" (tolerancija završne obrade doseže gornju granicu šiljka); "no surface reaches within one ball radius of the requested depths" (nijedna ploha ne dolazi unutar jednog polumjera kugle od traženih dubina); "... needs ... levels (cap ...): refine the spacing or the tolerance" (potrebno je previše razina: prilagodite razmak ili toleranciju); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (rasterska putanja treba previše linija: povećajte bočni pomak ili toleranciju); "geodesic needs an open boundary to march from - this model is a closed shell" (Geodesic treba otvoreni rub od kojeg kreće, a model je zatvorena ljuska); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (završna obrada ravnih površina nije našla dovoljno ravno dno unutar programiranih dubina); "pencil reference diameter ... does not exceed the op's ball" (referentni promjer za Pencil nije veći od kugle operacije).

3D Finish prima početnu točku i izlaznu točku. One određuju kutnu točku rastera Parallel u kojoj rez počinje i u kojoj završava njegov zadnji prolaz. Odabir koji raster ne može zadržati odbija se, a poruka ga navodi po imenu. Završni prolaz koji završava na stijenci može imati povrat alata: provjera taj povrat više ne tumači kao brzi hod u izratku.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Primjeri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Prikaz putanje alata koja prati izložene bridove 3D modela.](../../../operation-paths.svg#Deburr)

**Namjena:** lomljenje izloženih bridova modela glodalom za skošenja: ruba otvorenog modela ili konveksnog pregiba na kojem se sastaju dvije plohe. Konus alata leži na plohi lomljenja brida. Odaberite ovu operaciju umjesto 2D Chamfer za lagano lomljenje vlastitih bridova modela na bilo kojoj visini; odaberite 2D Chamfer za skošenje zadane širine i kuta na odabranim bridovima.

**Odabiri:** lanci bridova odabiru samo izložene bridove na tim lancima. Uz cijeli model ili uz odabire koji ne sadrže nijedan lanac bridova, Deburr sam pronalazi bridove. Odabiri ploha određuju model; ne ograničavaju hod alata na tu plohu. Postavke granice obrade odbijaju se: nema područja koje bi se ograničilo. Dimenzije i broj prolaza nalaze se na kartici Geometry; nema zasebne kartice Passes ni Lead in / Lead out.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Način lomljenja brida | Constant width (ili Constant depth) |
| Geometry | Širina skidanja ruba | 0.5; prikazuje se u načinu Constant width |
| Geometry | Dubina lomljenja brida | 0.25; prikazuje se u načinu Constant depth |
| Geometry | Profil lomljenja brida | Chamfer (Round se odbija s trenutačnim glodalom za skošenja) |
| Geometry | Broj prolaza | 1 (od 1 do 100) |
| Geometry | Minimalni kut ruba | 40 stupnjeva za novu operaciju |
| Geometry | Preskoči okrugle provrte | isključeno; neobavezni najmanji i najveći promjer provrta |
| Geometry | Nedostupni rubovi | Preskoči uz napomenu (ili odbij) |
| Visine | Window Top Z / Window Bottom Z | vrh modela / dno modela |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

Na kartici **Geometry** opcija **Constant width** održava **širinu tetive** skošenja preko brida. Opcija **Constant depth** održava okomitu dubinu od izvornog brida do plohe skošenja. Nijedna od njih nije izravni Z odmak vrha alata: CamCraft pronalazi dodire konusa s objema susjednim plohama. Otvoreni rub koristi ortogonalnu virtualnu drugu plohu. Ploha bez valjanog dodira s konusom odbija se umjesto da joj se dodijeli približan rez.

Na primjer, tetiva od 0.5 mm na bridu od 90 stupnjeva ima okomitu dubinu lomljenja od 0.25 mm. Postavite **Number of passes** na 2 da biste do te veličine lomljenja došli u dva jednaka koraka po veličini, od plitkog do pune veličine. Svaki prolaz prije ponovnog ulaska ima povrat alata na sigurnosnu visinu. Opcija **Constant width** preskače klinove oštrije od 30 stupnjeva; opcija **Constant depth** preskače klinove tuplje od 150 stupnjeva. Napomene uz putanju alata navode te preskočene bridove.

Ravnine **Window Top Z / Window Bottom Z** ograničavaju vrh alata, a ne sam brid. Brid koji izlazi izvan prozora obrezuje se duž vlastite linije. Svaki prolaz mora stati u prozor: "a pass leaves the tip window" (prolaz izlazi iz prozora vrha alata) znači da treba proširiti prozor ili upotrijebiti manje prolaza. **Round** i dalje nije dostupan s glodalom za skošenja s oštrim konusom: "a Round break profile needs a ball-tipped cutter" (profil lomljenja Round zahtijeva glodalo s kuglastim vrhom); odaberite **Chamfer**.

**Nekompatibilna promjena datoteke:** format projekta verzije 76 sprema nove dimenzije lomljenja brida. Pri učitavanju operacije Deburr iz verzije 75 ili starije njezina se stara širina množi sa sqrt(2), čime se stari odmak od brida pretvara u širinu tetive na bridu od 90 stupnjeva, i odabire se jedan prolaz skošenja (Chamfer) u načinu Constant width. Na primjer, stara širina od 0.5 mm postaje približno 0.7071 mm. Starije verzije programa ne mogu čitati noviji format projekta; po potrebi zadržite stariju kopiju i ponovno generirajte Deburr kako biste prije postprocesiranja provjerili njegove stvarne dodire s plohama.

Na kartici Geometry opcija **Exclude the picked edges** dodaje odabrane lance bridova na popis isključenih. Isključeni bridovi ostaju oštri, i kada su odabrani i za rezanje. Isključeni lanac koji nedostaje odbija se, a poruka ga navodi po imenu.

Najmanji kut brida uklanja blage konveksne pregibe iz automatskog skupa bridova. Filtar provrta izostavlja rubove prepoznatih okruglih provrta unutar zadanog raspona promjera. Ta dva filtra ne uklanjaju izričito odabran brid. Za svaku preskočenu skupinu daje se napomena uz putanju alata. Starije datoteke bez najmanjeg kuta zadržavaju nula stupnjeva, pa njihov automatski skup bridova ostaje nepromijenjen. Spremljeni odabir lanaca bridova sada reže samo te bridove i mora se jednom ponovno generirati.

Postavka **Unreachable edges** određuje postupanje s bridovima strmijima od onih koje konus može dosegnuti. Opcija **Skip with note** ostavlja te bridove i javlja broj preskočenih. **Refuse** zaustavlja generiranje, navodi njihov broj i ne ostavlja nikakvu putanju alata. Bridovi izvan visinskog prozora ne broje se. Pročitajte napomene prije postprocesiranja.

**Česta odbijanja:** "Deburr rides its cone over the edge - it needs a chamfer mill" (Deburr vodi konus alata po bridu - potrebno je glodalo za skošenja); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (lomljenje seže toliko mm uz bok konusa, a alat ima toliko mm duljine rezne oštrice); "deburr found no exposed edge inside the programmed window" (Deburr nije pronašao nijedan izloženi brid unutar programiranog prozora); "deburr clearance plane below the window top - the plunge would start inside the cut" (sigurnosna ravnina za Deburr niža je od vrha prozora - poniranje bi počelo unutar reza).

Deburr prima početnu točku i izlaznu točku. Lanac najbliži početnoj točki reže se prvi, počevši od kraja najbližeg toj točki. Lanac najbliži izlaznoj točki reže se zadnji. Nemoguć odabir odbija se, a poruka ga navodi po imenu. To uključuje početnu točku i izlaznu točku na istom lancu dok preostaju drugi lanci.

## Na modelu smanjene vjernosti

STEP model uvezen grublje nego što uvoznik obećava označava se kao model smanjene vjernosti. Operacije 3D Pocket i 3D Finish i dalje se provjeravaju prema njemu, a njihove se tolerancije postrožuju za onoliko koliko je model grublji: strože, nikad blaže. Kada taj višak potroši cijelu toleranciju (za 3D Finish to je njegova vlastita vrijednost Cusp height), postprocesor odbija operaciju: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (model je uvezen pregrubo da bi se mogao provjeriti; ponovno ga uvezite s većim brojem STEP faseta). Provjere operacije Deburr još ne uzimaju taj višak u obzir, pa se ona odbija na svakom modelu smanjene vjernosti: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (ova se vrsta operacije ne može provjeriti prema njemu; ponovno uvezite model s većim brojem STEP faseta).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
