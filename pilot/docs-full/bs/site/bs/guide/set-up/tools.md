+++
title = "Alati i biblioteke alata"
description = "Kreirajte alate, postavite držače i brojeve alata te razmjenjujte CamCraft biblioteke alata."
weight = 3
aliases = ["guide/tools/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

<a id="create-and-edit-a-tool"></a>

## Kreiranje i uređivanje alata

Otvorite {{ <icon name="tools" /> }} **Tools** na lijevom kraju vrpce. Odaberite **New...**, zatim **New tool…**, dajte alatu jedinstven naziv i odaberite njegov tip. Unesite vrijednosti za rezni dio, spiralni utor, dršku, držač alata, brzinu i posmak. Odaberite **Add tool** da ga sačuvate.

**Tools** otvara zaseban prozor **Tool library**, a ne usidreno okno. Možete ga držati otvorenim pored prikaza modela dok Properties prikazuje drugi predmet. Stare usidrene kartice Tool library više nema. Prozor se otvara i preko **View > Tool library…**. Na stranici **Cutting tools** odaberite **Document** za alate ovog posla ili **Catalog** za ugrađene alate. Filteri po tipu alata i nazivu primjenjuju se na oba izvora. **My library** prikazuje vaše vlastite komponente alata (pogledajte [Komponente i sklopovi alata](#tool-components-and-stacks)).

Prozor na svakoj stranici ima jedno zaglavlje i jedno podnožje. Zaglavlje sadrži put nazad, naziv stranice te kartice **Cutting tools** (rezni alati) i **Holders** (držači alata). Podnožje prikazuje savjet i dugmad stranice: **Close** na listi ili **Duplicate**, **More**, **Revert** i **Apply** na otvorenom alatu. Novi alat tu ima **Cancel** i **Add tool**.

**Duplicate** je onemogućeno dok uređivač sadrži nacrt koji niste primijenili: polja alata, izbor držača alata ili konturu držača alata Custom, uvezeno ili ponovo postavljeno tijelo, ili složaj komponenti koji se razlikuje od sačuvanog. Tekst koji se prikaže pri prelasku mišem navodi svaki nacrt s neprimijenjenim izmjenama. **Apply** primjenjuje ih sve. Klik na onemogućeno dugme ne radi ništa i zadržava nacrt. Nakon što primijenite nacrt, Duplicate ponovo radi. **Export…** i **Save to My tools** pod **More** čekaju iz istog razloga: oni zapisuju sačuvani alat, a ne vrijednosti koje ste upisali.

Lista alata ima jedan red zaglavlja s jednim poljem za pretragu, **Search tools**. Pretraga čita naziv, tip, promjer, držač, broj alata, kataloški broj dijela i dobavljača. Zaglavlje prikazuje "N of M tools" (N od M alata). Bočna traka lijevo prikazuje sve kategorije alata. Lista ima kolonu **Recipes** i kolonu **in document**.

Kliknite na zaglavlje kolone da sortirate listu: prvi klik sortira od A do Z, sljedeći od Z do A, a treći vraća prvobitni redoslijed. Zaglavlja od **T** do **Recipes** sortiraju; kolone s crtežom i oznakama ne sortiraju. Sortiranje mijenja samo prikaz: ne mijenja nijedan alat i ne dodaje ništa u Undo.

U listi Document kolona **Holder** pokazuje koji držač alat ima:

| Držač | Alat ima | Mjerna dužina |
|---|---|---|
| Naziv, na primjer "BT40 ER32 x 115" | držač iz biblioteke | mjerna dužina držača od mjerne linije vretena plus prepust |
| **Drawn** | nacrtani profil držača | **Unknown** |
| **Body** i naziv datoteke | uvezeno tijelo | **Unknown**, ili crtica za tijelo za strug |
| **Assembly** | složaj komponenti | crtica: otvorite alat da vidite njegov složaj komponenti |
| **No holder** | nema držača | crtica |

Nacrtani profil i uvezeno tijelo ne navode mjernu dužinu držača, a CamCraft je ne pogađa iz konture. Pokažite mišem na ćeliju držača (Holder) da vidite šta koriste provjere sudara. Za alat za glodanje s **No holder** one koriste cilindar držača iz dimenzija alata, a tekst navodi njegovu veličinu.

Da biste u ovom prozoru promijenili alat dokumenta, odaberite ga na listi Document i izaberite **Edit...**. Alat zauzima cijeli prozor, sa svojim crtežom pored polja; **‹ List** vraća na listu. Polja su raspoređena u odjeljke **Tool**, **Geometry**, **Holder**, **Cutting data** i **Details** (grupa materijala i kataloški podaci). Promijenite polja i odaberite **Apply**: brojevi, držač alata i naziv čine jedan korak za poništavanje. Ako je nešto od toga odbijeno, ništa se ne sprema, a svaka upisana vrijednost ostaje. Kada napustite alat pomoću **‹ List**, druge stranice ili **Close**, vaše izmjene se također primjenjuju. **Revert** ih odbacuje. Prozor vodi vlastiti nacrt; upisivanje u njemu ne prepisuje zaseban nacrt u Properties. Odabir alata u prozoru ne preusmjerava Properties.

Otvoreni alat prikazuje naziv, broj alata, broj zuba, ugao zavojnice, materijal alata i mogućnost rezanja centrom. Prikazuje i prepust te dužinu od mjerne linije vretena koja iz njega proizlazi. Provjera raspona stezanja upozorava vas kada je drška izvan raspona stezanja držača alata. Prepust prati dužinu alata izvan držača alata (rezni dio i drška zajedno) dok ne upišete vlastitu mjeru. Nikada ne može biti duži od te dužine: stranica to javlja kada ga kraći alat smanji. Zadani pogled je bočni crtež alata u mjerilu.

Kada dodajete alat na mašini s rezervisanim džepovima, prozor prikazuje isti sljedeći broj alata koji daje **Add tool**. Mašina čiji su svi džepovi za sondu zauzeti dobija odbijanje u kojem piše šta treba učiniti. Ako je broj obrtaja alata izvan raspona vretena montirane mašine, prozor i MCP naredba `add_tool` odmah upozoravaju. Provjera mašine navodi rješenje: izmijenite broj obrtaja alata ili primijenite režime rezanja.

I dalje možete odabrati alat iz dokumenta u pregledniku kako biste uredili njegove postavke u Properties. **Edit tool shape** otvara postojeći prozor oblika; ako Properties prikazuje drugi alat, prvo prelazi na ovaj alat radi uređivanja oblika. Izmjene i uvozi upisuju se u historiju poništavanja. Zbog promjene geometrije operacije koje koriste alat mogu postati zastarjele. Ponovo generišite te operacije prije postprocesiranja.

Izvor **Catalog** u prozoru biblioteke alata nudi ugrađene alate. Odaberite **Add** pored dostupne stavke da je kopirate u dokument. Kopija se zatim može uređivati. Odjeljak **Details** u uređivaču sprema grupu materijala, broj dijela, dobavljača, prevlaku i napomene; ugao zavojnice nalazi se u odjeljku **Geometry**. Ti podaci prenose se zajedno s alatom u projektu i u biblioteci. Pri uvozu alati se uparuju po imenu, a ne po broju dijela.

Ureznik pamti svoj smjer (lijevi ili desni). Uređivač ureznika ima potvrdni okvir **Left-hand tap**. Savjet uz taj red kaže da postprocesor koji ne deklarira `leftHandTapping` odbija ovaj ureznik pri postprocesiranju. Stariji alati su desni. Haas postprocesor lijevo kruto urezivanje navoja ispisuje kao G74 uz M04. Nijedan drugi ugrađeni postprocesor ne ispisuje ciklus lijevog urezivanja navoja, pa CamCraft na njemu odbija lijevi ureznik pri postprocesiranju, prije nego što se zapiše ijedna NC datoteka. Poruka navodi operaciju: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Izlaz za desni smjer ostaje nepromijenjen. Smjer se prenosi zajedno s alatom u projektima, bibliotekama alata i pri poništavanju.

I rezni alat pamti svoj smjer (lijevi ili desni). Svaka vrsta alata koja okreće vreteno ima red **Left-hand cutter (M4)**. Za lijevorezni alat postprocesor ispisuje `M4`. Postprocesor koji ne može okretati vreteno unazad odbija lijevorezni alat i pri tome navodi njegovo ime, i pri kreiranju i pri postprocesiranju. Zbog promjene smjera operacije koje koriste alat postaju zastarjele. Projekt s lijevoreznim alatom zahtijeva verziju datoteke projekta 83 ili noviju.

Odaberite **Edit tool shape** da otvorite `Tool shape: <name>`. Prva je biblioteka držača, a zatim slijede kartice **Body** i **Profile**. Tu se uređuju uvezena tijela i nacrtani profili; Properties zadržava postavke alata. **Close** zatvara prozor oblika i zadržava alat.

Bočni pregled crta pojaseve držača koje koristi provjera sudara. Za zadani držač mašine koji niste mijenjali, on uključuje i konzervativni minimalni cilindar iz parametara koji koriste provjere. 3D prikaz tijela pojavljuje se dok je dugme Pick aktivirano za odabir vrha ili ose.

3D pregled u prozoru biblioteke alata crta zavojne zube na svakom alatu s reznim dijelom: na vretenastim, loptastim i torusnim glodalima, konusnom glodalu (za skošenje), glodalima za žlijeb za klin, T-kanal i lastin rep te lollipop glodalima, profilnom glodalu, glodalima za navoje, spiralnoj burgiji i urezniku. Broj zuba i ugao zavojnice preuzimaju se iz alata. Alati za strug, sonda, elektroda te alati sa snopom i žicom zadržavaju jednostavan rotacioni model. Zubi su samo slika: provjere sudara, neželjenog zasijecanja i verifikacije, simulacija i putanje alata zadržavaju puni rotacioni obris alata. Tema boji držač, dršku i zube pomoću ključeva `tool_model_holder`, `tool_model_shank` i `tool_model_flute`.

**Waterjet nozzle** je vrsta alata za mašine za rezanje vodenim mlazom (pogledajte [Vrste mašina](@/guide/check-and-post/machines.md)).

**Glodala za T-kanal, žlijeb za klin i lastin rep** izvode rez s podrezivanjem, operacijom [podrezivanje kanala (Slot Undercut)](@/guide/operations/operations-2d.md#slot-undercut). Prečnik je prečnik glave, dužina reznog dijela je visina glave, a prečnik i dužina drške odnose se na vrat. Glodalo za lastin rep ima i **Flank angle**, ugao između njegove donje površine i bočne površine, te **Corner radius**, radijus zaobljenja ivice na njegovom vrhu. Glava je najšira na ekvatoru tog zaobljenja, za jedan radijus zaobljenja iznad vrha; radijus zaobljenja 0 znači oštru ivicu. Geometrija podrezivanja, provjere neželjenog zasijecanja i simulacija pripremka uzimaju u obzir radijus zaobljenja ivice, a uređivač alata ga prikazuje.

**Lollipop cutter** ima kuglastu glavu na užem vratu. Prečnik je prečnik kugle. Dužina reznog dijela određuje gdje vrat izlazi iz kugle, a ne visinu kugle: kugla se proteže do visine od jednog prečnika iznad vrha. Kugla od 10 mm s vratom od 4 mm prihvata dužinu reznog dijela od 5 mm do približno 9.583 mm; dužina reznog dijela od 10 mm se odbija. Prečnik i dužina drške odnose se na vrat, a zadani rezni alat mora sadržavati cijelu kuglu. Provjere neželjenog zasijecanja i simulacija pripremka uzimaju u obzir cijelu kuglu.

**Centre cutting** određuje može li rezni alat aksijalno zaroniti u materijal obratka. Postavite to prema specifikaciji stvarnog alata. Alati za struganje imaju i postavke orijentacije ili vrška alata (corner) kojim se vrši dodir. One opisuju tačku koja se dodirom izmjeri na mašini; pogledajte [Struganje](@/guide/operations/operations-turning.md).

### Alati za strug iz kataloga

Pet alata za strug iz ugrađenog kataloga (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` i `TD-1732-60`) ima tvrdi metal naveden kao materijal alata, pa za njih postoje prijedlozi režima rezanja. `TN-1600-0R8` počinje s 2500 rpm, što je unutar ograničenja vretena mašine Tormach 15L Slant-PRO, pa prva operacija čeonog struganja na toj mašini prolazi kroz postprocesor.

## Režimi rezanja za drvo i plastiku

Na kartici **Feeds** operacije otvorite **Cutting data** i odaberite **Workpiece material**. Među izborima su **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** i **HDPE**. Na popisu je i metal **Copper (C11000)**, s vlastitim redovima režima rezanja. Navedite i **Tool material** i **Flutes** alata. Prijedlog prikazuje brzinu rezanja, posmak po zubu, broj obrtaja vretena i posmak. **Apply suggestion** upisuje vrijednosti vretena i posmaka kao jednu izmjenu koja se može poništiti; prvo primijenite ili vratite sve ostale izmjene na stranici operacije.

Na primjer, za džep u šperploči s vretenastim glodalom od tvrdog metala odaberite Plywood, Carbide i stvarni broj zuba reznog alata. Prije primjene pročitajte predloženi broj obrtaja i posmak te sve napomene o ograničenjima mašine. Tabele materijala za ruter biraju posmak po zubu prema prečniku reznog alata. Ograničenje vretena mijenja predloženi broj obrtaja i ponovo izračunava posmak za taj broj obrtaja kako bi se zadržao posmak po zubu; prikaz navodi kada se to dogodi. Ovo su početni prijedlozi: provjerite ih prema specifikacijama reznog alata i mašine.

Ako nedostaje materijal, materijal alata ili broj zuba, prikazuje se **No suggestion** s razlogom. Unesite navedeni podatak; CamCraft ga ne pogađa. Grupa **Cutting data** u uređivaču alata ima i **Add material row** za spremanje vlastitog broja obrtaja i posmaka za svaki materijal. **Apply** sprema te redove. Ponovljeni materijal ili broj obrtaja odnosno posmak koji nije pozitivan odbija se uz navođenje imena alata. Redovi i izbor materijala prenose se zajedno s projektom.

## Recepti

U prozoru biblioteke alata odjeljak **Cutting data** otvorenog alata sadrži po jedan recept za svaki materijal obratka. Recept su broj obrtaja vretena i posmak alata za taj materijal obratka. Odjeljak to objašnjava na vrhu. Red s materijalom pripremka označen je zvjezdicom. Svaki red prikazuje i brzinu rezanja i posmak po zubu koji proizlaze iz njegovog broja obrtaja i posmaka.

- **Add material…** dodaje red za materijal za koji alat nema red.
- **Suggest feeds and speeds** popunjava red iz tabela režima rezanja.
- **Copy recipes from tool…** kopira redove drugog alata.

Odaberite **Apply** da zadržite redove. Provjerite svaku predloženu vrijednost prema specifikacijama reznog alata i mašine.

<a id="holders-and-profiles"></a>

## Držači i profili

Alat za glodanje bez prilagođenog tijela koristi cilindar držača zadan njegovim prečnikom i dužinom. Kartica **Profile** u uređivaču nudi **Draw holder** i **Draw cutter**. Prilagođeni profil držača je tabela aksijalnih položaja, radijusa i opcionalnih radijusa lukova. Odaberite **Apply profile** da ga spremite. **Draw cutter** uređuje konturu reznog alata, vrata i drške; odaberite **Apply cutter** da spremite tu konturu.

**Holder library** ispod profila držača nudi ugrađene držače BT30, BT40, CAT40, Tormach TTS i držače s ravnom drškom. Odaberite **Library holder**, postavite mjernu dužinu i prepust, pa odaberite **Apply holder**. Mjerna dužina mjeri se od mjerne linije vretena do vrha držača. Prepust se mjeri od vrha alata do vrha držača. Birač provjerava odgovara li drška alata odabranoj stezi. Alat sprema primijenjeni držač pod njegovim imenom iz biblioteke, a Properties prikazuje prečnik i dužinu držača iz te stavke. Tabela profila prikazuje njegovu konturu. Ako uredite neku tačku i odaberete **Apply profile**, držač postaje prilagođeni profil.

Držač iz biblioteke je referenca: naziv njegove stavke, mjerna dužina i prepust prenose se zajedno s alatom. Zato ispravljena stavka u biblioteci dopire do alata koji je navode. Nepoznata stavka ili neispravno nalijeganje odbija se uz navođenje imena; CamCraft ne zamjenjuje držač drugim. Primjena nepromijenjene konture zadržava referencu. Uređivanje neke tačke pretvara držač u prilagođeni.

**Nekompatibilna promjena datoteke:** reference na držače zahtijevaju verziju formata projekta 70 ili noviju i `.camtools` verziju 4 ili noviju. Starije verzije programa koje podržavaju samo verziju projekta 69 ili verziju 3 biblioteke alata odbijaju ove novije datoteke. Starija nacrtana kopija učitava se kao prilagođeni profil s istom konturom. Stariji cilindar držača zadržava vlastite dimenzije; nijedno se ne pretvara neprimjetno u referencu na biblioteku.

Biblioteka držača sada ima više konusa i držača:

- Držači HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 i ISO30 držači za ruter, svaki sa steznim glavama za ER stezne čahure i Weldon držačima s bočnim stezanjem. Svaki HSK konus je ujedno i prihvat vretena koji datoteka mašine može navesti.
- Držači BT50 i CAT50 s ER i Weldon vrhovima.
- SK50 držači (ER16 do ER50, Weldon) i ER50 stezne glave za stezne čahure na konusima BT40, CAT40, SK40, BT50, CAT50 i SK50.
- DIN 69882-8 stezne glave za toplinsko stezanje na svakom konusu osim TTS, HSK-A125 i HSK-E25. Birač ih grupiše u jednu stavku "<taper> Shrink", na primjer "HSK-A100 Shrink".
- Hidraulične ekspanzione stezne glave na HSK-A63, za provrte od 6 do 32 mm. Birač prikazuje jedan red, "HSK-A63 Hydraulic". Tijelo je nacrtano kao jedan ravni cilindar širi od stvarne stezne glave, tako da provjera griješi na sigurnu stranu.
- Ugrađene ER stezne čahure od ER11 do ER40. Ugrađena ER stezna glava, stezna čahura i ugrađeni puni alat čine sastav alata.

Kartica **Holders** u prozoru Tool library otvara stranicu **Holders**. Njeno polje za pretragu, **Search taper, clamp, size or name**, pretražuje konus, način stezanja, veličinu i naziv. Držači iz biblioteke nalaze se u po jednom sklopivom odjeljku za svaki konus; vaši vlastiti držači su na zasebnom popisu. Kliknite držač ili pritisnite Enter ili Space na fokusiranom redu da vidite njegove podatke i alate koji ga koriste. Ugrađeni držač ne može se uređivati. Odaberite **Copy as user holder** da napravite držač koji možete uređivati. Korisnički držač otvara se u obrascu: konus, način stezanja, raspon stezanja, mjerna dužina i promjeri. Crtež prikazuje vrh vretena i raspon drške. **Apply** ažurira svaki alat koji koristi držač u jednom koraku poništavanja. CamCraft odbija izmjenu koja narušava dosjed nekog alata i navodi naziv tog alata.

U obrascu, **Body diameter** je najširi čelični dio tijela ispod prirubnice. Uređuje se samo kod držača za toplinsko stezanje: ER ili Weldon tijelo široko je koliko i njegov vrh, pa tamo uredite **Nose diameter**. **Largest diameter** je samo za čitanje i prikazuje vrijednost sa crteža: prirubnicu ili tijelo, zavisno od toga šta je šire. Držač za toplinsko stezanje čije tijelo prekriva prirubnica ne može se ponovo učitati s tijelom manjim od njegovog čelika: obrazac i MCP alat `edit_user_holder` odbijaju ga uz poruku koja navodi njegov naziv, ili se držač otvara u uređivaču komponenti.

**Export…** zapisuje korisničke držače dokumenta u datoteku držača (`.camcomponents`). **Import…** čita takvu datoteku i dodaje njene držače kao korisničke držače dokumenta, u jednom koraku poništavanja. MCP alati `export_holders` i `import_holders` rade isto.

Obrazac korisničkog držača može uređivati i konturu tačku po tačku. **Edit outline…** otvara mrežu **Outline points**: po jedan red za svaku tačku, s njenim **Height** i **Radius** u mm, te kantom za njeno uklanjanje. **Add point** dodaje red, a **Cancel outline** odbacuje izmjenu. Svaka ćelija prima dužinu od 0 do 1000 mm; vrijednost koja nije dužina ili je izvan tog raspona odbija se uz naziv ćelije (na primjer "Point 3 radius must be from 0 to 1000 mm") i ništa ne mijenja. Dvije tačke na osi, kao i svaka tačka čijim bi uklanjanjem ostalo manje od tri, nemaju kantu. **Apply outline** prihvata i vrijednost koju još upisujete; to je jedan korak poništavanja i ažurira svaki alat koji koristi držač. **Import model (STEP)…** preuzima konturu iz datoteke `.step` ili `.stp`. Za držač koji steže (ER stezna čahura, Weldon provrt ili provrt za toplinsko stezanje), kontura mora pokriti držač od čelne površine vrha do mjerne linije, a na tom rasponu njen radijus mora biti veći od radijusa najveće drške koju držač steže. Kontura ili STEP tijelo koje leži unutar provrta koji steže odbija se uz poruku koja navodi naziv, visinu i radijus, i ništa se ne primjenjuje. Oba dugmeta su onemogućena dok polja imaju neprimijenjene izmjene.

Provjerite dimenzije prema stvarnom sklopu. Stavka biblioteke ne mjeri držač ugrađen na vašoj mašini.

<a id="imported-and-modular-tool-bodies"></a>

## Uvezena i modularna tijela alata

Dodajte alat prije uvoza tijela. Na **Body** odaberite **Import body…** i izaberite STEP, STL ili OBJ model držača ili sklopa. Za alat koji se steže u vreteno postavite **Tool axis (model direction, tip to spindle)** i **Tip offset (model origin above the tip)**. **Pick tip** i **Pick axis** mogu ih postaviti iz pregleda. Odaberite **Apply body** da sačuvate položaj. Orbitiranje, zumiranje i odabiri mijenjaju pregled dok se ne primijene.

Držač za struganje koristi radijalni smjer i smjer vretena te tačku vrha u koordinatnom sistemu struganja. Strugarski nož za unutrašnju obradu može odabrati koordinatni sistem svog tijela. Provjerite pregled i sve postavke zona pločice prije primjene tijela.

Uvezeno tijelo može sadržavati više modularnih komada. Odjeljak **Assembly** navodi svaki komad i njegove imenovane koordinatne sisteme. Odaberite **Attach piece…** da dodate STEP, STL ili OBJ adapter ili steznu jedinicu. Prazna polja **Target CSYS** i **Piece CSYS** zahtijevaju automatsku vezu između jedinstvenog para `MCS` i `CSW` prema ISO 13399. Da razriješite dvosmislenu vezu, odaberite **Target piece** i unesite nazive oba koordinatna sistema. Popis komada koristi indekse koji počinju od nule. **Remove** uklanja jedan komad kao izmjenu koja se može poništiti; ne može ukloniti posljednji komad.

STL i OBJ ne sadrže imenovane STEP koordinatne sisteme. Ako automatsko sastavljanje sklopa nema odgovarajuće koordinatne sisteme, upotrijebite odgovarajuće imenovane STEP modele ili opcije izričitog postavljanja dostupne putem [MCP-a](@/guide/automate/mcp.md). CamCraft odbija nedostajuće ili dvosmislene veze umjesto da pogađa. Kombinovano tijelo čuva se s projektom i bibliotekom alata.

**Clear body** uklanja primijenjeno tijelo. Alat za glodanje tada se vraća na svoj cilindar držača. Alat za struganje bez tijela nema držač koji se provjerava. Pročitajte upozorenja operacije i [odbijanja](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Komponente i sastavi alata

Alat se može izgraditi od komponenti: na primjer od držača, stezne čahure i tijela glodala, ili od držača za strug i pločice. Popis komponenti koje čine alat je njegov sastav komponenti. Dokument sadrži tabelu zajedničkih komponenti. Izmjena jedne komponente ažurira svaki alat koji je koristi u jednom koraku poništavanja, a operacije tih alata prelaze u stanje Stale. CamCraft odbija, uz navođenje naziva, brisanje komponente koju neki alat koristi, kao i sastav čiji dijelovi ne pristaju jedan drugom.

CamCraft čita ISO 1832 kodove pločica i ISO 5608 kodove držača. Provjerava da li pločica pristaje u sjedište držača i da li drška pristaje u spojnicu. Svako neslaganje ima imenovan razlog.

U prozoru Tool library:

- Kartica **Tool** prikazuje **Component stack** alata. **Apply stack** ga primjenjuje kao jedan korak poništavanja. **Detach to standalone tool** zadržava alat bez njegovih veza s komponentama.
- Sastav prikazuje mjernu dužinu, rezni promjer i radijus vrha cijelog sastava. **Swap** na mjesto jednog dijela stavlja dio koji pristaje, u jednom koraku poništavanja.
- Izvor **My library** prikazuje vašu biblioteku komponenti i tabelu komponenti dokumenta. **Show compatible parts** prikazuje samo dijelove koji pristaju odabranom dijelu.
- Uređivač komponenti uređuje naziv, kod pločice i mjernu dužinu držača. Njegov **Apply** ažurira svaki alat koji je izgrađen od tog dijela, u jednom koraku poništavanja.

Čeona i vretenasta glodala s više sjedišta za izmjenjive pločice preuzimaju cijeli zapis o alatu iz komponenti dokumenta: broj zuba, dužinu reznog dijela, rezanje kroz centar, materijal alata i redove s režimima rezanja. Jedna izmjena zajedničke pločice ažurira svaki takav alat.

Strugarski nož za unutrašnju obradu u VDI čahuri s okruglim ili Weldon provrtom također čini alat za struganje. Sastav se nalazi na aksijalnoj stanici, orijentacija se izvodi iz izvedbe (lijeve ili desne) sjedišta i pločice, a nož se oslanja na graničnik u provrtu koji čahura navodi, ili je na svom navedenom prepustu. Prepust je vrijednost **Stick-out** u redu tog noža: udaljenost od čelne površine vrha provrta do rezne tačke. Radi i u prolaznom provrtu bez graničnika; navedeni graničnik tada samo ograničava koliko duboko nož može ući. Navedeni prepust ima prednost nad graničnikom u provrtu, a može ga navesti i adapter u provrtu. Vrijednosti sastava prikazuju prepust i njegov odnos prema promjeru noža. Pojasevi sigurnosnog razmaka očitavaju se na tijelima cijelog sastava, čahure i noža zajedno, s nožem na njegovom navedenom prepustu. Prepust koji je 0 ili manji, koji ne ostavlja nimalo drške u provrtu ili koji gura dršku iza graničnika u provrtu odbija se uz navođenje naziva. Provrt koji ne ide duž ose čahure, VDI blok i sastav u kojem jedna komponenta ima tijelo za strug, a druga ga nema, odbijaju se uz navođenje naziva; pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

CamCraft također upozorava, bez ikakvog blokiranja, kada nož za unutrašnju obradu ili adapter u okruglom ili Weldon provrtu viri više od 4 x prečnika svoje drške (D), ili kada je u provrtu stegnuto manje od 3 x D njegove drške. Ovo su preporučene granice koje CamCraft navodi za čelični strugarski nož za unutrašnju obradu. Sklop prikazuje upozorenje (na primjer "overhang 4.6 x D exceeds 4 x D"), a MCP odgovor `get_tool_assembly` daje listu `warnings` za to sjedište. Za dršku bez poznatog prečnika ne prikazuje se upozorenje. Provjerite stvarne granice proizvođača za svoj nož.

Alat za struganje može se sastaviti od strugarskog držača alata ili noža za unutrašnju obradu i pločice. **Component stack** nudi strugarske držače i pločice koje im odgovaraju. Prikazuje poluprečnik vrha pločice, orijentaciju i upisanu kružnicu. Sklop daje vrh prema centru radijusa vrha, orijentaciju (od 1 do 8), poluprečnik vrha pločice i jedno tijelo za provjeru sigurnog razmaka za cijeli sklop. Izmjena pločice ažurira svaki alat koji je koristi.

Projekat sprema svoju tabelu komponenti i sklop komponenti svakog alata (verzija projektne datoteke 84). Vaše vlastite komponente nalaze se u korisničkoj biblioteci komponenti, `components.camcomponents`, pored ugrađenih držača i početnih alata. **Save to My library** dodaje komponentu u nju. Izmjena u biblioteci prelazi u projekat samo kada odaberete **Sync from library**, što je jedan korak poništavanja. Otvaranje projekta nikada samo od sebe ne primjenjuje izmjenu iz biblioteke.

Biblioteka komponenti također čuva, kao neobavezne unose, podatke komponente o glodačkom alatu za glodanje i radne podatke pločice. **Sync from library** kopira u dokument vrijednosti koje navodi unos u biblioteci, kroz istu izmjenu komponente i u jednom koraku poništavanja zajedno s alatima koji zavise od nje. Stariji unos u biblioteci u kojem neko polje nedostaje zadržava vrijednost iz dokumenta. Biblioteka i dalje odbija tijelo za strug i zapis mreže.

**My library** prikazuje "My library is empty" (Moja biblioteka je prazna) i navodi putanju na kojoj će prvo spremanje kreirati datoteku, sve dok ta datoteka ne postoji. **Change location…** u tom redu otvara prozor za izbor foldera i premješta **My library** u folder koji odaberete; **Default location** vraća na zadanu lokaciju. Izbor se čuva i nakon ponovnog pokretanja. CamCraft prvo provjerava novi folder: relativna putanja, folder koji ne postoji ili datoteka biblioteke u njemu koja se ne može pročitati odbija se uz poruku "My library location not changed: ..." (lokacija biblioteke nije promijenjena) i stara lokacija ostaje. Novi folder bez datoteke biblioteke dobija kopiju vaših vlastitih unosa; stara datoteka se ne dira.

**Body from file…** u uređivaču komponenti postavlja tijelo komponente iz STEP, STL ili OBJ datoteke, kao jedan korak poništavanja u kojem se svaki alat sastavljen od te komponente ponovo izvodi. Odaberite prema čemu se tijelo provjerava: vreteno (Spindle) ili strug (Lathe). STEP datoteka donosi vlastite ISO 13399 koordinatne sisteme; za STL ili OBJ datoteku grupa **Mesh body** za svaki koordinatni sistem uzima naziv, koordinatni početak, Z osu i X osu (**Add frame**, **Remove frame**). Grupa prikazuje spremljeni naziv datoteke i koordinatne sisteme kao tekst samo za čitanje. Odbijanje se prikazuje u redu za greške uređivača s prefiksom "mesh body not set:" (tijelo mreže nije postavljeno). Ručna izmjena tijela uklanja zapis o datoteci. U verziji za preglednik dugme je onemogućeno, kao i **Attach piece…**.

Agenti koriste iste komande putem `list_tool_components` i drugih alata [MCP](@/guide/automate/mcp.md).

## Recepture za plazma gorionik

Plazma gorionik može sadržavati recepture s režimima rezanja za određeni materijal i tačnu debljinu ploče. Receptura sprema posmak rezanja, širinu reza i neobavezne podatke o probijanju i visini. Projekti, biblioteke alata i MCP definicije alata čuvaju ove redove. Stranica alata ih čuva, ali ih još ne prikazuje kao obične redove materijala niti nudi uređivač receptura.

Spremljena receptura još ne mijenja operaciju niti program ispisan postprocesorom. Za polja, provjeru ispravnosti i trenutna ograničenja pogledajte [Spremljene recepture za gorionik](@/guide/operations/operations-plasma.md#stored-torch-recipes).

## Uvoz i izvoz

**Export library…** zapisuje sve alate dokumenta u datoteku `.camtools`, tabelu alata Tormach PathPilot `.csv` ili biblioteku Hurco WinMax `.TCM` (bira se filterom za spremanje ili ekstenzijom). Ako odabrani naziv datoteke nema ekstenziju, CamCraft dodaje `.camtools`. Izvorni format je JSON s `format: "camcraft-tools"`, poljem `version`, `units: "mm"` i nizom `tools` sa zapisima `{name, definition}`. Zapisivač bira verziju koju zahtijevaju spremljeni podaci o alatima; biblioteka s referencama na držače zahtijeva najmanje verziju 4. Biblioteka s lijevim reznim alatom zahtijeva verziju 7. Verzija 8 sadrži komponente alata i sklopove alata. Uvoz dodaje komponente alata u istom koraku poništavanja i ponovo koristi komponentu s istim sadržajem. Odbija drugačiju komponentu s istim id. Dužine u `.camtools` ostaju u milimetrima čak i kada prikaz koristi inče. Brojevi alata upravljačke jedinice pripadaju dokumentu i ne spremaju se u definicije `.camtools`.

**Import library…** prihvata datoteke `.camtools` ili `.json` u ovom izvornom formatu, Tormach PathPilot `.csv` tabele alata za glodanje i Hurco WinMax `.TCM` biblioteke alata. Također prihvata i sam JSON niz zapisa `{name, definition}`, kao što su alati koje navodi MCP `get_job`. Sama ekstenzija `.json` ne čini biblioteku drugog proizvođača kompatibilnom. Formati biblioteka Fusion i HSMWorks nisu podržani.

Odaberite način uvoza prije otvaranja datoteke:

| Način | Učinak |
| --- | --- |
| **Add (rename duplicates)** | Zadržava postojeće alate. Preskače identičan alat. Drugačiji alat s već korištenim nazivom preimenuje u `Name (2)`, zatim sljedećim slobodnim sufiksom. |
| **Update same-named** | Ažurira na mjestu alate s podudarnim nazivima. Zadržava njihove brojeve na upravljačkoj jedinici i reference operacija. Dodaje nove nazive. |
| **Replace library** | Ažurira podudarne nazive i dodaje nove. Uklanja alate dokumenta kojih nema u datoteci, osim ako ih koristi neka operacija. |

**Import tool holders** (u **Settings > Tools and import**; meni **Import…** ima link do te opcije) određuje da li uvezena tijela dolaze zajedno s alatima. Opcija je zadano uključena i pamti se kao korisnička postavka. U načinu Add, njeno isključivanje dodaje samo zapise alata bez tijela. U načinu Update ili Replace, njeno isključivanje zadržava postojeći držač alata u dokumentu; datoteka bez tijela također zadržava taj držač. Zadržani držač mora odgovarati dolaznom alatu. Promjena tijela koju donese uvoz može učiniti operacije zastarjelim.

Isti odjeljak desktop aplikacije ima red **cadmpeg program**: punu putanju do cadmpeg konvertera za izvorne CAD datoteke. Ostavite prazno da se pretražuje PATH. Putanja mora biti apsolutna; putanja koja je odbijena navodi se u statusnoj traci i ništa ne mijenja. Još se nijedan izvorni format ne konvertuje pomoću njega.

Cijela datoteka i planirani uvoz provjeravaju se prije bilo kakve izmjene. Uvoz je jedan korak poništavanja. Rezultat navodi koji su alati dodani, preimenovani, preskočeni, ažurirani, zamijenjeni ili uklonjeni i koji su držači stigli. Za razmjenu bez grafičkog sučelja pogledajte [CLI](@/guide/automate/cli.md) i [MCP](@/guide/automate/mcp.md).

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tabele alata mašine (Tormach PathPilot i Hurco WinMax)

CamCraft uvozi i izvozi tabele alata upravljačke jedinice, tako da brojevi i prečnici alata u vašem poslu odgovaraju vašoj mašini ili simulatoru bez ponovnog tipkanja svakog reda.

### Tormach PathPilot (.csv)

**Prenos alata iz programa PathPilot u CamCraft:**

1. Na upravljačkoj jedinici PathPilot (ili PathPilot Hub) otvorite karticu **Offsets** i odaberite **Export**.
2. Upišite naziv datoteke i spremite datoteku `.csv`. Na mašini kopirajte datoteku na USB memoriju s kartice **File**.
3. U programu CamCraft uskladite jedinice dokumenta (**mm** ili **Inches**) s jedinicama svoje PathPilot mašine (ili proslijedite `"units"` u MCP/skriptnim pozivima).
4. Otvorite **Tool library**, odaberite način uvoza (koristite **Replace library** ako zamjenjujete postojeći komplet alata koji dijeli brojeve `T`), a zatim odaberite **Import library…** da izaberete datoteku `.csv`.

CamCraft iz svakog popunjenog reda čita broj alata (1–1000), prečnik, opis i neobavezne oznake (poluprečnik vrha alata `R:`, dužina reznog dijela `loc:`, broj zuba `<n>FL`, materijal i Tormach broj `[part]`). Zadržava PathPilot `Description` kao naziv alata i preskače prazna mjesta za alate. PathPilot vrijednosti `Z offset` su privremene vrijednosti mašine i ne tretiraju se kao prepust alata; negativne vrijednosti `Max RPM` (kao što je `-2.0` kod sonde) su oznake, a ne brojevi obrtaja vretena. Prije generisanja putanja alata u programu CamCraft dopunite polja koja nedostaju, kao što su broj zuba, dužina reznog dijela, brzine/posmaci i geometrija držača.

**Slanje CamCraft alata na PathPilot Hub ili na mašinu:**

1. Svakom alatu dodijelite broj na upravljačkoj jedinici koji želite ispisati postprocesorom (`1`–`1000`). Pri ispisu postprocesorom CamCraft te brojeve alata upravljačke jedinice zapisuje kao `T<n>` (i korekcije dužine `H<n>`).
2. U **Tool library** odaberite **Export library…** i spremite s ekstenzijom `.csv` (koristeći jedinice dokumenta koje odgovaraju vašoj PathPilot mašini ili Hub profilu). CamCraft zapisuje obavezni red zaglavlja `Mill Tool Table` i kolone `Tool number,Description,Z offset,Diameter,...` s korekcijama postavljenim na nulu.
3. U programu PathPilot ili PathPilot Hub otvorite karticu **Offsets**, odaberite **Import** i izaberite izvezenu datoteku `.csv` kako bi simulator ili mašina imali iste brojeve i prečnike alata kao vaš program `.nc` ispisan postprocesorom. Prije rezanja izmjerite dodirom ili unesite Z korekcije alata na upravljačkoj jedinici.

### Hurco WinMax (.TCM)

**Import library…** čita i Hurco WinMax `.TCM` XML biblioteke alata, pri čemu čuva brojeve alata, nazive, promjere, brojeve spiralnih utora, dužine utora i alata, uglove, radijuse vrha, korake navoja, nazive proizvođača i `AbsoluteGaugeLength` (kao mjernu dužinu držača alata). Hurco `ToolType` kodovi preslikavaju se strogo na vrste alata u CamCraftu; svaki WinMax tip alata za koji CamCraft nema odgovarajuću vrstu (kao što su glodala za utore za klin, glodala u obliku lastinog repa, glodala za zaobljavanje rubova ili alati za povratno upuštanje) odbija se uz navođenje njegovog naziva, umjesto da se nagađa.

**Export library…** s ekstenzijom `.TCM` zapisuje UTF-8 XML s BOM oznakom i CRLF završecima redova, koji sadrži samo polja geometrije alata kojima upravlja CamCraft. Stanje upravljačke jedinice (`UsedTime`, `Flags`, `GeometryFlags` i indeksi korekcija sonde) izostavlja se, tako da uvoz u WinMax ne poništava podatke o vijeku trajanja alata ni podatke sonde. Prihvatanje izvezenih djelimičnih `.TCM` datoteka na upravljačkoj jedinici WinMax 9.01 još treba provjeriti na mašini.

Šta datoteka navodi kao `AbsoluteGaugeLength` zavisi od držača alata:

| Držač | `AbsoluteGaugeLength` |
| --- | --- |
| Bez tijela držača | Dužina držača alata, kako je unesena kod alata |
| Držač iz biblioteke (odabrani ili zadani držač mašine) | Mjerna dužina iz biblioteke |
| Tijelo držača za strug (strugarski nož za unutrašnju obradu) | Dužina držača alata, kako je unesena kod alata |
| Nacrtani profil držača, uvezeno tijelo držača, sklop komponenti | Nema datoteke: izvoz odbija alat |

Nacrtani ili uvezeni držač alata, ili složaj komponenti, ne navodi dužinu od mjerne linije vretena, a šta WinMax upravljačka jedinica radi s alatom kojem taj element nedostaje nije poznato. Izvoz takav alat odbija, uz navođenje njegovog imena, i ne zapisuje datoteku. Izvezite ga u `.camtools`, koji držač alata čuva u cijelosti.

Izvoz također odbija alat čiji promjer držača datoteka ne može prenijeti: pri uvozu alat s mjernom dužinom dobija držač čiji je promjer dvostruki promjer drške, a najmanje 20 mm. Širi držač, kao što je držač iz biblioteke, odbija se uz navođenje njegovog naziva; da biste ga sačuvali, koristite `.camtools`.

## Numeracija alata

**Tool number** zadaje broj alata na upravljačkoj jedinici mašine. Nula znači položaj alata na listi alata u dokumentu, počevši od jedan. Izričito zadani broj mora biti između 1 i 99999. Mašina može navesti manje ograničenje upravljačke jedinice (`tooling.max_tool_number`, pogledajte [Mašine](@/guide/check-and-post/machines.md)); svaki postprocesor odbija broj alata veći od njega. Broj alata daje riječ `T` koju upisuje postprocesor, kao i broj korekcije dužine tamo gdje ga taj postprocesor koristi. Alati uvezeni iz PathPilot `.csv` ili Hurco `.TCM` tabele zadržavaju brojeve upravljačke jedinice iz svoje datoteke (`T<n>`), a uvoz je jedan korak koji se može poništiti.

Dva različita alata ne mogu koristiti isti izričito zadani broj. Kasnija provjera u postprocesoru otkriva i sukob između izričito zadanog broja i automatskog broja prema položaju na listi. Provjera se odnosi na alate koji se koriste na svakoj mašini, uključujući alate koje koriste različite postavke na toj mašini. Prije pokretanja postprocesora dodijelite različite brojeve koji odgovaraju tabeli alata stvarne mašine.

## Česta odbijanja

| Poruka ili stanje | Radnja |
| --- | --- |
| `the document has no tools to export` | Prije izvoza dodajte alat. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, nepodržana verzija ili nepodržane jedinice | Koristite ispravnu `.camtools`, PathPilot `.csv` ili Hurco `.TCM` datoteku. Red 1 u PathPilot datoteci ostavite netaknut. |
| Alat se pojavljuje dvaput, nema naziv ili ima neispravne veličine | Ispravite navedeni zapis. Veličine moraju biti konačne i valjane za tip alata. |
| Hurco tip alata nema odgovarajuću vrstu alata u CamCraftu | Uklonite ili pretvorite navedeni nepodržani Hurco tip alata (na primjer glodalo za utore za klin, glodalo u obliku lastinog repa ili alat za povratno upuštanje). |
| `tool number T<n> is already '<other>'s` | Koristite način **Replace library** ili prvo promijenite broj alata u dokumentu koji je u sukobu. |
| `nothing to import` | Svaki uvezeni alat već odgovara dokumentu. Nije potrebna nikakva izmjena. |
| `replace would remove tool` | Zadržite taj alat u biblioteci ili navedenoj operaciji dodijelite drugi alat. |
| Zadržano ili uvezeno tijelo ne odgovara | Ispravite dimenzije ili položaj alata i tijela. Uvoz ne primjenjuje ništa. |
| Veza nedostaje ili je dvosmislena | Zadajte potrebne okvire i odaberite navedene koordinatne sisteme cilja i komada. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Koristite postprocesor za Haas, koji lijevi ureznik zapisuje kao G74. Na svakom drugom postprocesoru koristite desni ureznik ili navoj izradite na drugi način. |
| `would both post as T` | Dvama navedenim alatima dodijelite različite brojeve na upravljačkoj jedinici. |

Ove provjere ne zamjenjuju mjerenje, ispravnu tabelu alata mašine ni [probno puštanje programa](@/guide/fundamentals/proving-out.md).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
