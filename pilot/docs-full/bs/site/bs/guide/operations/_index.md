+++
title = "Operacije"
description = "Vrste operacija, njihove kartice s postavkama i generisanje putanja alata."
sort_by = "weight"
weight = 3
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Operacija je jedan korak obrade: alat, područje koje se reže i način na koji se izvodi rez. Traka prikazuje grupe operacija koje postavljena mašina može izvesti, pa dokument za glodalicu nema operacije struganja, a dokument za strug nema 3D glodanje. Glodačko-strugarski centar (strug s pogonjenim alatima) prikazuje oboje.

## Vrste operacija

| Grupa | Operacije |
|---|---|
| 2D glodanje | Čeona obrada, Kontura, Džep, Kanal, Trohoidni kanal, Podrezivanje kanala, Vođenje po krivoj, Adaptivna obrada, Odmak, Graviranje, V-graviranje, Skošenje, Kružna obrada, Navoj |
| 3D glodanje | 3D džep, 3D završna obrada, Skidanje srha |
| Bušenje | Bušenje, Izbušivanje, Sondiranje |
| Višeosna obrada | 5-osna kontura, 5-osna paralelna obrada, Swarf, Napredni Swarf, Obrtna kontura, Obrtna paralelna obrada, Obrtni odmak, Obrtni Flow, Obrtna vođena obrada, Višeosna gruba obrada, 5-osna obrada Flow, Višeosna kontura, Višeosno skidanje srha |
| Struganje | Čeono struganje, Gruba obrada profila, Završna obrada profila, Gruba obrada utora, Završna obrada utora, Odsijecanje, Narezivanje navoja, Skošenje, Konus, Višeprolazna obrada, Oblikovno struganje, Izbušivanje |
| Plazma | Plazma profil, Tačkanje centra |
| Žičana erozija | Kontura žicom |
| Uronska erozija | Elektroerozija uranjanjem, Bočna elektroerozija |
| Vodeni mlaz | Profil vodenim mlazom |
| Laser | Laserski profil |

Svaka vrsta 3D glodanja ima svoj odjeljak s postavkama, zadanim vrijednostima i uobičajenim razlozima odbijanja na stranici [Operacije 3D glodanja](@/guide/operations/operations-3d.md).

Neke vrste imaju više strategija. 3D vrste obuhvataju adaptivnu grubu obradu po nivoima, waterline, paralelnu, scallop, radijalnu, spiralnu putanju, morph, flow, pencil i završnu obradu strmih/plitkih površina. Bušenje obuhvata cikluse zabušivanja, bušenja, bušenja s prekidima (peck), dubokog bušenja, urezivanja navoja i izbušivanja, a **Detect holes** pronalazi rupe u modelu umjesto vas. Operacije glodanja mogu se i indeksirati (3+2) na zakrenutu ravan na mašini koja omogućava zakretanje.

Svaka vrsta 2D glodanja i obrade rupa ima svoj odjeljak s postavkama, zadanim vrijednostima i uobičajenim razlozima odbijanja na stranici [Operacije 2D glodanja](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Kartice s postavkama

Stranica operacije grupiše njene postavke po karticama. Vrsta prikazuje samo kartice za koje ima postavke. Izuzetak je 2D kontura: njena stranica je jedna kolona sklopivih grupa sa statusnom trakom na vrhu (pogledajte [2D kontura](@/guide/operations/operations-2d.md#2d-contour)).

Kartice su:

- **Geometry:** alat i šta treba rezati. Odaberite lica, ivice ili petlje u prikazu, a zatim postavite granicu zadržavanja, odmak, produženje i dodatne ili otvorene granice tamo gdje vrsta ima područje. Kada je **Source** postavljeno na Selection, dugme **Align WCS (3-2-1)** prikazuje se samo za vrste koje primaju odabir baza (ravno lice, lanac ravnih ivica te vrh ili provrt). Obrtni Flow, Obrtna vođena obrada, Višeosna kontura, Kontura žicom, Elektroerozija uranjanjem i Bočna elektroerozija uranjanjem ne primaju takve odabire, pa ne prikazuju to dugme.
- **Heights:** sigurna visina, visina odmicanja, gornja i donja visina te od čega se svaka mjeri.
- **Passes:** razmak između prolaza, dubina rezanja po prolazu, dodatak za obradu i vlastite postavke strategije te vrste.
- **Lead in / Lead out:** kako alat ulazi u rez (prilaz alata), prelazi između nivoa i izlazi iz reza, te povezni pomaci između rezova.
- **Feeds:** broj obrtaja vretena i brzine posmaka.
- **Machine:** samo kod nekoliko vrsta koje upravljaju vlastitom funkcijom mašine.

Izmjene na stranici ostaju na čekanju dok ne kliknete **Apply** ili {{ <icon name="act-generate" /> }} **Generate**. Primjenjuju ih i **Close** te prelazak na drugu stranicu; **Discard edits** u meniju s dodatnim opcijama stranice ih odbacuje. Primijenjene izmjene mogu se poništiti pomoću Ctrl+Z (Cmd+Z na macOS).

Svaka vrsta struganja ima svoj odjeljak s postavkama, zadanim vrijednostima i uobičajenim razlozima odbijanja na stranici [Operacije struganja](@/guide/operations/operations-turning.md).

## Šta se odabire klikom

Dugmad **Pick** u mirovanju imaju blijedu nijansu boje odabira. Aktivirano dugme koristi punu boju odabira i obris. Time se označava aktivno odredište odabira. Zadržite pokazivač iznad odabranog lica, ivice ili ugla u prikazu da biste istaknuli njegov red na kartici Geometry.

Svaka stranica koja prima odabir iz prikaza (geometrija operacije, granice, poravnanje postavke, veze stezne naprave, radni koordinatni početak) slijedi isto pravilo:

- **Lice je cijelo lice.** Klik bilo gdje na ravnom licu ili na glatkoj zakrivljenoj stijenci odabire cijelo to lice, a nikada jedan od trouglova kojima je model iscrtan.
- **Klik uzima jedno lice; dvoklik uzima tangentna lica.** Običan klik odabire jedno lice pod kursorom. Dvoklik dodaje lica koja se na njega nastavljaju bez pregiba (zaobljenje i stijenke koje ono spaja), u istom koraku poništavanja kao i prvi klik. Savjet u načinu rada Face to i kaže: "Click: one face · Double-click: tangent faces" (klik: jedno lice · dvoklik: tangentna lica). Odabir pravougaonikom uzima po jednu stavku za svako ravno ili zakrivljeno lice. **Do not touch** slijedi isto pravilo: klik štiti jedno lice, a dvoklik štiti tangentni pojas.
- **Ivica je stvarna ivica modela:** mjesto gdje se dva lica sastaju na pregibu ili otvoreni rub plošnog tijela. Linije između trouglova unutar lica ili oko glatke stijenke nikada se ne mogu odabrati.
- **Tačka je ugao** u kojem se sastaju ivice modela ili kraj otvorene ivice. Vrh unutar lica ili duž okrugle ivice nije tačka.
- **Samo ono što možete vidjeti.** Klik bira površinu koja je sprijeda, a ivicu ili ugao samo kada su tu vidljivi. Ništa iza dijela ne može se odabrati kroz njega; zakrenite pogled da to dohvatite.
- **Samo ono što stranica traži.** Blizu nekog detalja ugao ima prednost pred ivicom, a ivica pred licem, ali samo među vrstama koje stranica prihvata: ravan se bira licem, pa nikada ne skače na ivicu.

Način rada za ivice bira lice između ivica kada pod kursorom nema ivice; Alt+klik (Option+klik na macOS-u) bira jedan segment ivice umjesto cijelog lanca. Isto pravilo važi za odabire koje AI agent pravi preko MCP-a po ID-u elementa (feature id): ID koji se klikom nije mogao odabrati odbija se uz navođenje njegovog imena u poruci.

## Redoslijed

Operacije prolaze kroz postprocesor redoslijedom kojim su navedene u pregledniku. Koji redoslijed odabrati i zašto, objašnjeno je u odjeljku [Redoslijed operacija](@/guide/check-and-post/order-of-operations.md).

## Recepti za rez

Recept za rez čuva postavke operacije čiji je rez dobro ispao, tako da ih možete ponovo koristiti na drugoj geometriji. Sadrži vrstu operacije, njen alat, svaki parametar (dubine, dubinu rezanja po prolazu, posmake, mostiće, prilaze i odmicanja, rampe) i materijal obratka koji trenutno važi. Recepti se čuvaju u vašoj vlastitoj biblioteci recepata, a ne u dokumentu.

- **Spremanje:** kliknite desnim tasterom na operaciju u pregledniku i odaberite **Save as Cut Recipe**. Upišite **Recipe name** i kliknite **Save**. Ako ime već postoji u biblioteci, program pita prije nego što zamijeni taj recept za rez.
- **Primjena:** kliknite desnim tasterom na red **Operations** i odaberite **Apply Cut Recipe…**. Odaberite recept za rez, zatim kliknite **Apply to Current Pick** da dodate operaciju na model ili geometriju koju ste odabrali prije otvaranja popisa, ili **Apply to Stock**. Nova operacija je jedan korak za poništavanje i ne generiše se dok je vi ne generišete.

Recept se odbija, uz navođenje njegovog imena u poruci, kada njegov alat više nije u dokumentu ili kada njegov materijal nije materijal koji trenutno važi; primjenjuju se i sve provjere nove operacije. Preko MCP-a isto rade `save_cut_recipe`, `list_cut_recipes` i `apply_cut_recipe`. U otvorenom prozoru agentov `save_cut_recipe`, `rename_cut_recipe` ili `delete_cut_recipe` čeka da dozvolite upis u datoteku.

Ovaj recept nije isto što i podaci o rezu za alat za rezanje vodenim mlazom ili laserom (po materijalu i debljini) na stranici [Mašine](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generisanje

{{ <icon name="act-generate" /> }} **Generate** izračunava putanju alata i provjerava je. Operacija može biti u jednom od tri stanja (prikazuje ga njena ikona u pregledniku):

- {{ <icon name="badge-never" /> }} **Never generated:** nikada nije generisana.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** nešto od čega zavisi (model, pripremak, alat, nulta tačka radnog predmeta ili njene vlastite postavke) promijenilo se otkako je generisana. Generišite je ponovo.
- {{ <icon name="badge-ok" /> }} **Up to date:** keširana putanja alata odgovara svojim ulaznim podacima.

U desktop aplikaciji putanja alata generiše se u pozadini. Dok to traje, kartica pri vrhu u sredini grafičkog prikaza pokazuje **Generisanje** s imenom operacije, "(2 of 5)" kada još operacija čeka na red, broj sekundi koliko generisanje traje, traku napretka i dugme **Cancel generation**. Kartica nestaje kada putanja alata stigne, kada se generisanje odbije (razlog ostaje na kartici **Issues**) ili kada ga otkažete. Otkazivanje zadržava staru putanju alata i odbacuje operacije koje čekaju.

Prozor se u međuvremenu i dalje može koristiti: možete zakretati pogled, odabirati i uređivati. Ako uredite, poništite ili obrišete operaciju dok se generiše, njen rezultat se odbacuje i poruka traži da je ponovo generišete, tako da stari rezultat nikada ne prepiše novije postavke. **Regenerate all stale** koristi isti pozadinski proces i karticu napretka. Cijela serija se primjenjuje kao jedan korak koji se može poništiti. **Cancel generation** zaustavlja seriju bez zamjene starih putanja alata. Pojedinačno generisanje (Generate) koje pokrenete u međuvremenu čeka dok serija ne završi.

Kada CamCraft ne može izračunati sigurnu putanju za neki dio operacije {{ <icon name="badge-warning" /> }}, ne daje vam djelimičnu niti nagađanu putanju: generisanje se zaustavlja uz poruku koja navodi postavku ili geometriju koja je uzrok. Kretanja koja provjere označe kao nesigurna obilježena su u grafičkom prikazu, a na poruku koja navodi neko mjesto možete kliknuti da ga uokvirite u pogledu.

### Stanje neuspjeha, napredak i otkazivanje

Odbijeno generisanje daje četvrto stanje, **Failed**: operacija sprema razlog i mjesto, prikazuje razlog tamo gdje prikazuje stanje operacije i nikada ne ide u postprocesor. Pogledajte [Čitanje poruke o odbijanju](@/guide/reference/refusals.md) da saznate šta uklanja to stanje.

Dok posao traje, stranica operacije i kartica napretka pokazuju dokle je stigao. 3D operacija prikazuje postotak ili "step 7" kada se broje samo koraci. 2D operacija ne prikazuje postotak: kartica pri vrhu pogleda prikazuje operaciju, broj sekundi koliko traje i praznu traku, a statusni red na stranici operacije piše samo "Generating". Traka se puni, a postotak se prikazuje, samo kada generator zna ukupan obim posla. Postotak se nikada ne vraća unazad i pokazuje 100 % tek kada putanja alata stigne.

**Cancel generation** u sloju preko prikaza zaustavlja pozadinski proces pri njegovoj sljedećoj provjeri. Otkazani posao ne upisuje ni putanju alata ni zapis u historiju, pa operacija koja nikada nije generisana takva i ostaje, a stara putanja alata zadržava svoju oznaku, current ili stale. Otkazivanje također briše poslove koji čekaju u redu i krug Regenerate All. 2D generator zaustavlja se samo na svoje dvije provjere: otkazivanje nakon druge provjere odbacuje rezultat, ali se proračun može dovršiti u pozadini. Otvoreni problemi operacije, uključujući i neuspjelu, prikazuju se i na [kartici Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Provjera

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} kada su skrivene) prikazuje sve keširane putanje alata odjednom.
- {{ <icon name="act-simulate" /> }} **Simulate** izvršava program na pripremku. Kartica za reprodukciju na dnu pogleda ima korak nazad, reprodukciju ili pauzu i korak naprijed, vremensku liniju s po jednim imenovanim segmentom za svaku operaciju, vrijeme, brzinu i **Stop**, koji izlazi iz simulacije. Kliknite ili povucite po vremenskoj liniji da pomjerite pokazivač reprodukcije; kliknite na ime operacije da skočite na njen početak. Zadržite miš iznad dijela vremenske linije koji pripada operaciji da pročitate njeno ime, njeno vrijeme te njen početak i kraj. Vremena svih operacija zajedno daju ukupno vrijeme. Vremenska linija ne računa izmjene alata, pauze ni promjene stezanja. Ovo su vremena simulacije: koriste brzine mašine, a brzi hod do operacije računa se u tu operaciju. Razlikuju se od procjena na popisu alata, stranici operacije, planu stezanja i u MCP-u, koje računaju vlastitu putanju alata svake operacije uz brzi hod od 100 mm/s i dodaju 20 s za svaku izmjenu alata. U prozoru koji je prenizak za karticu, Pause i Stop ostaju u maloj traci dolje desno u pogledu. **Next op** (Page Down) i **Previous op** (Page Up) pauziraju reprodukciju na početku operacije, s pripremkom kakav ostave prethodne operacije. Očitanje navodi operaciju i alat koji izvodi rez, s njegovim T brojem. Tanka oznaka na vremenskoj liniji pokazuje svaku izmjenu alata, a opis uz svaki segment daje T broj njegove operacije. Kada je prozor prenizak za kontrole reprodukcije, mala traka dolje desno u pogledu zadržava **Pause** (ili **Play**) i **Stop**, tako da uvijek možete zaustaviti reprodukciju.
- {{ <icon name="tree-stock" /> }} **Deviate** upoređuje obrađeni pripremak s modelom i bojama označava gdje je ostao materijal ili gdje je program zarezao u dio. **Frame rest** i **Frame gouge** prebacuju pogled na najgore mjesto za svaki od ta dva slučaja.

Višeosne vrste operacija, Probe, Plasma Profile, Waterjet Profile, Laser Profile i EDM vrste (Wire Contour, Sinker Burn, Sinker Side Burn) imaju svaka svoju referentnu stranicu, s postavkama, zadanim vrijednostima i čestim odbijanjima: [Višeosne operacije](@/guide/multi-axis/operations-multiaxis.md), [Mjerenje sondom](@/guide/operations/operations-probing.md), [Rezanje plazmom](@/guide/operations/operations-plasma.md), [Rezanje vodenim mlazom](@/guide/operations/operations-waterjet.md), [Lasersko rezanje](@/guide/operations/operations-laser.md) i [Žičana i potopna elektroerozija](@/guide/operations/operations-edm.md).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
