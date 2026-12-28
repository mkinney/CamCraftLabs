+++
title = "Operacije"
description = "Vrste operacija, njihove kartice s postavkama i generiranje putanja alata."
sort_by = "weight"
weight = 3
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Operacija je jedan korak obrade: alat, područje koje treba rezati i način rezanja. Vrpca prikazuje grupe operacija koje postavljeni stroj može izvoditi, pa dokument za glodalicu nema operacija tokarenja, a dokument za tokarilicu nema 3D glodanja. Tokarsko-glodački centar (tokarilica s pogonjenim alatima) prikazuje oboje.

## Vrste operacija

| Grupa | Operacije |
|---|---|
| 2D glodanje | Face (čeono glodanje), Contour (konturno glodanje), Pocket (džep), Slot (utor), Trochoidal slot (trohoidni utor), Slot Undercut (podrez utora), Trace (praćenje krivulje), Adaptive (adaptivno), Offset (odmak), Engrave (graviranje), V-Carve (V-graviranje), Chamfer (skošenje), Circular (kružno), Thread (navoj) |
| 3D glodanje | 3D džep, 3D završna obrada, Skidanje srha |
| Bušenje | Bušenje, Obrada provrta, Sondiranje |
| Višeosna obrada | 5-osno konturno glodanje, 5-osna paralelna obrada, Swarf, Napredni Swarf, Rotacijsko konturno glodanje, Rotacijska paralelna obrada, Rotacijska obrada s odmakom, Rotacijska strujna obrada, Rotacijska vođena obrada, Višeosna gruba obrada, 5-osna strujna obrada, Višeosno konturno glodanje, Višeosno skidanje srha |
| Tokarenje | Facing (poravnavanje čela), Profile Rough (gruba obrada profila), Profile Finish (završna obrada profila), Groove Rough (gruba obrada utora), Groove Finish (završna obrada utora), Part (odrezivanje), Threading (narezivanje navoja), Chamfer (skošenje), Taper (konus), Multi-Pass (višeprolazna obrada), Form (oblikovna obrada), Bore (obrada provrta) |
| Plazma | Plazma rezanje profila, Točkanje središta |
| Erodiranje žicom | Kontura žicom |
| Potopno erodiranje | Erozija upuštanjem, Bočna erozija |
| Rezanje vodenim mlazom | Rezanje profila vodenim mlazom |
| Laser | Lasersko rezanje profila |

Svaka vrsta 3D glodanja ima vlastiti odjeljak s postavkama, zadanim vrijednostima i uobičajenim razlozima odbijanja, u [Operacije 3D glodanja](@/guide/operations/operations-3d.md).

Neke vrste imaju više strategija. 3D vrste obuhvaćaju adaptivnu grubu obradu po razinama, konturnu obradu na konstantnoj visini Z, paralelnu obradu, obradu s kontroliranom visinom šiljka, radijalnu obradu, spiralu, morfiranje, strujnu obradu, obradu unutarnjih kutova i završnu obradu strmih i plitkih područja. Bušenje obuhvaća cikluse zabušivanja, bušenja, bušenja s izvlačenjem svrdla, dubokog bušenja, urezivanja navoja i obrade provrta, a **Detect holes** umjesto vas pronalazi provrte u modelu. Operacije glodanja mogu se i indeksirati (3+2) na nagnutu ravninu na stroju koji može naginjati.

Svaka vrsta 2D glodanja i obrade provrta ima vlastiti odjeljak s postavkama, zadanim vrijednostima i uobičajenim razlozima odbijanja, u [Operacije 2D glodanja](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Kartice s postavkama

Stranica operacije grupira njezine postavke na karticama. Pojedina vrsta prikazuje samo kartice za koje ima postavke. Iznimka je 2D konturno glodanje: njegova je stranica jedan stupac sklopivih skupina s trakom stanja na vrhu (vidi [2D konturno glodanje](@/guide/operations/operations-2d.md#2d-contour)).

Kartice su:

- **Geometry:** alat i ono što se reže. Odaberite plohe, rubove ili petlje u prozoru prikaza, zatim postavite ograničenje obrade, odmak, produljenje i dodatne ili otvorene granice obrade ondje gdje vrsta ima područje. Kad je **Source** postavljeno na Selection, gumb **Align WCS (3-2-1)** prikazuje se samo za vrste koje prihvaćaju odabir baza (ravna ploha, lanac ravnih rubova i vrh ili provrt). Rotacijska strujna obrada, Rotacijska vođena obrada, Višeosno konturno glodanje, Kontura žicom, Erozija upuštanjem i Bočna erozija upuštanjem ne prihvaćaju takve odabire, pa ne prikazuju gumb.
- **Heights:** sigurnosna visina, visina povrata, gornja i donja visina te od čega se svaka mjeri.
- **Passes:** bočni pomak, dubina reza, dodatak za završnu obradu i vlastite postavke strategije te vrste.
- **Lead in / Lead out:** kako alat radi prilaz, kako se kreće između razina i izlazi iz reza te spojni pomaci između rezova.
- **Feeds:** broj okretaja vretena i brzine posmaka.
- **Machine:** samo kod nekoliko vrsta koje upravljaju vlastitom funkcijom stroja.

Izmjene na stranici čekaju dok ne kliknete **Apply** ili {{ <icon name="act-generate" /> }} **Generate**. **Close** i prelazak na drugu stranicu također ih primjenjuju; **Discard edits** u izborniku za dodatne naredbe te stranice odbacuje ih. Primijenjene izmjene mogu se poništiti s Ctrl+Z (Cmd+Z na macOS-u).

Svaka vrsta tokarenja ima vlastiti odjeljak s postavkama, zadanim vrijednostima i uobičajenim razlozima odbijanja, u [Operacije tokarenja](@/guide/operations/operations-turning.md).

## Što klik odabire

Gumbi **Pick** u mirovanju imaju blagu nijansu boje odabira. Aktivirani gumb ima punu boju odabira i obrub. Time je označen aktivni cilj odabira. Prijeđite pokazivačem preko odabrane plohe, ruba ili kuta u prozoru prikaza kako biste istaknuli pripadajući redak na kartici Geometry.

Svaka stranica koja prihvaća odabir iz prozora prikaza (geometrija operacije, granice obrade, poravnanje stezanja, uvjeti spajanja naprava, radno ishodište) slijedi isto pravilo:

- **Ploha je cijela ploha.** Klik bilo gdje na ravnoj plohi ili na glatkoj zakrivljenoj stijenci odabire je cijelu, a nikad jedan od trokuta kojima je model iscrtan.
- **Klik uzima jednu plohu; dvoklik uzima tangencijalne plohe.** Običan klik odabire jednu plohu ispod pokazivača. Dvoklik dodaje plohe koje se na nju nastavljaju bez pregiba (zaobljenje i stijenke koje ono spaja), u istom koraku poništavanja kao i prvi klik. Savjet načina Face to i kaže: "Click: one face · Double-click: tangent faces" (Klik: jedna ploha · Dvoklik: tangencijalne plohe). Odabir okvirom uzima po jednu stavku za svaku ravnu ili zakrivljenu plohu. **Do not touch** slijedi isto pravilo: klik štiti jednu plohu, a dvoklik štiti tangencijalni pojas.
- **Rub je stvarni rub modela:** mjesto gdje se dvije plohe sastaju na pregibu ili otvoreni obrub plošnog tijela. Linije između trokuta unutar plohe ili oko glatke stijenke nikad se ne mogu odabrati.
- **Točka je kut** u kojem se sastaju bridovi modela ili kraj otvorenog brida. Vrh unutar plohe ili uzduž kružnog brida nije točka.
- **Samo ono što vidite.** Klik uzima površinu koja je sprijeda, a brid ili kut samo ako je ondje vidljiv. Kroz dio se ne odabire ništa što je iza njega; zakrenite pogled da to dohvatite.
- **Samo ono što stranica traži.** U blizini značajke kut ima prednost pred bridom, a brid pred plohom, ali samo među vrstama koje stranica prihvaća: ravnina se odabire plohom, pa se nikad ne hvata za brid.

Način Edge odabire plohu između bridova kada pod pokazivačem nema brida; Alt+klik (Option+klik na macOS-u) odabire jedan segment brida umjesto cijelog lanca. Isto pravilo vrijedi za odabire koje AI agent obavlja preko MCP-a prema ID-u značajke: ID koji se klikom ne bi mogao odabrati odbija se, a poruka o odbijanju navodi ga po nazivu.

## Redoslijed

Operacije se postprocesiraju redoslijedom kojim ih preglednik navodi. Koji redoslijed odabrati i zašto, objašnjeno je na stranici [Redoslijed operacija](@/guide/check-and-post/order-of-operations.md).

## Recepti rezanja

Recept rezanja čuva postavke operacije koja je dobro rezala, tako da ih možete ponovno upotrijebiti na drugoj geometriji. Sadrži vrstu operacije, njezin alat, svaki parametar (dubine, dubinu reza, posmake, mostiće, prilaze i odmicanja alata, rampe) i važeći materijal obratka. Recepti se čuvaju u vašoj vlastitoj biblioteci recepata, a ne u dokumentu.

- **Spremanje:** kliknite desnom tipkom miša operaciju u pregledniku i odaberite **Save as Cut Recipe**. Upišite **Recipe name** i kliknite **Save**. Ako naziv već postoji u biblioteci, prije zamjene tog recepta traži se potvrda.
- **Primjena:** kliknite desnom tipkom miša redak **Operations** i odaberite **Apply Cut Recipe…**. Odaberite recept, zatim kliknite **Apply to Current Pick** da biste operaciju dodali na model ili geometriju koju ste odabrali prije otvaranja popisa, ili **Apply to Stock**. Nova operacija čini jedan korak poništavanja i ne generira se dok je sami ne generirate.

Recept se odbija, uz poruku koja ga navodi po nazivu, kada njegov alat više nije u dokumentu ili kada njegov materijal nije važeći materijal; vrijede i sve provjere nove operacije. Preko MCP-a isto rade `save_cut_recipe`, `list_cut_recipes` i `apply_cut_recipe`. U otvorenom prozoru agentov `save_cut_recipe`, `rename_cut_recipe` ili `delete_cut_recipe` čeka da dopustite zapisivanje datoteke.

Ovaj recept nije isto što i podaci o rezanju alata za rezanje vodenim mlazom ili laserom (po materijalu i debljini) na stranici [Machines](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generiranje

{{ <icon name="act-generate" /> }} **Generate** izračunava putanju alata i provjerava je. Operacija može biti u jednom od tri stanja (prikazuje ga njezina ikona u pregledniku):

- {{ <icon name="badge-never" /> }} **Never generated:** (nikad generirano) nikad nije generirana.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** (potrebno ponovno generiranje) nešto o čemu ovisi (model, pripremak, alat, nultočka obratka ili njezine vlastite postavke) promijenilo se otkako je generirana. Ponovno je generirajte.
- {{ <icon name="badge-ok" /> }} **Up to date:** (ažurno) spremljena putanja alata odgovara svojim ulaznim podacima.

U aplikaciji za računalo putanja alata generira se u pozadini. Dok to traje, kartica pri vrhu u sredini prozora prikaza pokazuje **Generiranje** s nazivom operacije, "(2 of 5)" kada još operacija čeka na red, broj sekundi koliko traje, traku napretka i gumb **Cancel generation**. Kartica nestaje kada putanja alata bude gotova, kada se generiranje odbije (razlog ostaje na kartici **Issues**) ili kada ga otkažete. Otkazivanje zadržava staru putanju alata i odbacuje operacije koje čekaju.

Prozor u međuvremenu ostaje upotrebljiv: možete zakretati pogled, odabirati i uređivati. Ako operaciju uredite, poništite ili izbrišete dok se generira, njezin se rezultat odbacuje i poruka od vas traži da je ponovno generirate, tako da stari rezultat nikad ne prepisuje novije postavke. **Regenerate all stale** upotrebljava isti pozadinski proces i istu karticu napretka. Cijela se serija primjenjuje kao jedan korak koji se može poništiti. **Cancel generation** zaustavlja seriju bez zamjene starih putanja alata. Pojedinačni Generate koji u međuvremenu pokrenete čeka dok serija ne završi.

Kada CamCraft ne može izračunati sigurnu putanju alata za neki dio operacije {{ <icon name="badge-warning" /> }}, ne daje vam djelomičnu ni nagađanu putanju: generiranje se zaustavlja uz poruku koja navodi postavku ili geometriju koja je uzrok. Pokreti koje provjere označe kao nesigurne označeni su u prozoru prikaza, a na poruku koja navodi mjesto možete kliknuti da se prikaz usmjeri na njega.

### Neuspjelo stanje, napredak i otkazivanje

Odbijeno generiranje daje četvrto stanje, **Failed**: operacija sprema razlog i mjesto, prikazuje razlog ondje gdje prikazuje stanje operacije i nikad se ne postprocesira. Što uklanja to stanje, pogledajte na stranici [Kako čitati odbijanje](@/guide/reference/refusals.md).

Dok se zadatak izvodi, stranica operacije i kartica napretka pokazuju dokle je stigao. 3D operacija prikazuje postotak ili "step 7" kada se broje samo koraci. 2D operacija ne prikazuje postotak: kartica pri vrhu pogleda prikazuje operaciju, broj sekundi koliko traje i praznu traku, a statusni redak stranice operacije ispisuje samo "Generating". Traka se puni i postotak se prikazuje samo kada generator zna ukupan opseg posla. Postotak se nikad ne smanjuje, a 100 % pokazuje tek kada putanja alata bude gotova.

**Cancel generation** u sloju preko prikaza zaustavlja pozadinski proces pri njegovoj sljedećoj provjeri. Otkazani zadatak ne zapisuje putanju alata ni unos u povijest, pa operacija koja nikad nije generirana takva i ostaje, a stara putanja alata zadržava svoju oznaku, aktualna ili zastarjela. Otkazivanje također briše zadatke koji čekaju u redu i krug naredbe Regenerate All. 2D generator zaustavlja se samo na svoje dvije provjere: otkazivanje nakon druge provjere odbacuje rezultat, ali izračun se može dovršiti u pozadini. Otvoreni problemi operacije, uključujući neuspjelu, prikazuju se i na [kartici Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Provjera

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} kada su skrivene) prikazuje sve spremljene putanje alata odjednom.
- {{ <icon name="act-simulate" /> }} **Simulate** izvodi program na pripremku. Kartica za reprodukciju pri dnu pogleda ima tipke za natrag, reprodukciju ili pauzu i naprijed, vremensku crtu s jednim imenovanim segmentom za svaku operaciju, vrijeme, brzinu i **Stop**, kojim se izlazi iz simulacije. Kliknite ili povucite po vremenskoj crti da biste pomaknuli pokazivač reprodukcije; kliknite naziv operacije da biste prešli na njezin početak. Zadržite pokazivač miša iznad dijela vremenske crte koji pripada operaciji da biste pročitali njezin naziv, njezino vrijeme te njezin početak i kraj. Vremena svih operacija zbrojena daju ukupno vrijeme. Vremenska crta ne računa izmjene alata, pauze ni promjene stezanja. To su vremena simulacije: temelje se na brzinama stroja, a brzi hod do operacije ubraja se u tu operaciju. Razlikuju se od procjena na popisu alata, stranici operacije, planu stezanja i u MCP-u, koje računaju vlastitu putanju alata svake operacije uz brzi hod od 100 mm/s i dodaju 20 s za svaku izmjenu alata. U prozoru preniskom za karticu, Pause i Stop ostaju u maloj traci u donjem desnom kutu pogleda. **Next op** (Page Down) i **Previous op** (Page Up) pauziraju reprodukciju na početku operacije, s pripremkom kakav ostave prethodne operacije. Očitanje navodi operaciju i alat koji reže, s njegovim T brojem. Tanka oznaka na vremenskoj crti pokazuje svaku izmjenu alata, a opis koji se pojavljuje uz svaki segment navodi T broj njegove operacije. Kada je prozor prenizak za kontrole reprodukcije, mala traka u donjem desnom kutu pogleda zadržava **Pause** (ili **Play**) i **Stop**, tako da reprodukciju uvijek možete zaustaviti.
- {{ <icon name="tree-stock" /> }} **Deviate** uspoređuje obrađeni pripremak s modelom i bojom označava gdje je ostao materijal ili gdje je program zarezao u dio. **Frame rest** i **Frame gouge** usmjeravaju pogled na najgore mjesto za svaki od ta dva slučaja.

Vrste višeosne obrade, Probe, Plasma Profile, Waterjet Profile, Laser Profile i EDM vrste (Wire Contour, Sinker Burn, Sinker Side Burn) imaju svaka svoju referentnu stranicu s postavkama, zadanim vrijednostima i uobičajenim odbijanjima: [Operacije višeosne obrade](@/guide/multi-axis/operations-multiaxis.md), [Mjerenje sondom](@/guide/operations/operations-probing.md), [Rezanje plazmom](@/guide/operations/operations-plasma.md), [Rezanje vodenim mlazom](@/guide/operations/operations-waterjet.md), [Lasersko rezanje](@/guide/operations/operations-laser.md) i [Žičana i uronska elektroerozija](@/guide/operations/operations-edm.md).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
