+++
title = "Alati i biblioteke alata"
description = "Izradite alate, postavite držače alata i brojeve alata te razmjenjujte CamCraft biblioteke alata."
weight = 3
aliases = ["guide/tools/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

<a id="create-and-edit-a-tool"></a>

## Izrada i uređivanje alata

Otvorite {{ <icon name="tools" /> }} **Tools** na lijevoj strani vrpce. Odaberite **New...**, zatim **New tool…**, dajte alatu jedinstven naziv i odaberite njegovu vrstu. Unesite vrijednosti za rezni dio, reznu duljinu, dršku, držač alata, brzinu i posmak. Odaberite **Add tool** kako biste ga spremili.

**Tools** otvara zaseban prozor **Tool library**, a ne usidreno okno. Možete ga držati otvorenim uz prikaz modela dok Properties prikazuje drugi predmet. Stare usidrene kartice Tool library više nema. **View > Tool library…** također otvara taj prozor. Na **Cutting tools** odaberite **Document** za alate ovog posla ili **Catalog** za ugrađene alate. Filtri po vrsti alata i nazivu primjenjuju se na oba izvora. **My library** prikazuje vaše vlastite komponente alata (pogledajte [Komponente alata i složaji](#tool-components-and-stacks)).

Prozor na svakoj stranici ima jedno zaglavlje i jedno podnožje. Zaglavlje sadrži put za povratak, naziv stranice te kartice **Cutting tools** i **Holders**. Podnožje prikazuje savjet i gumbe stranice: **Close** na popisu ili **Duplicate**, **More**, **Revert** i **Apply** na otvorenom alatu. Novi alat ondje ima **Cancel** i **Add tool**.

**Duplicate** je onemogućen dok uređivač sadrži nacrt izmjena koji niste primijenili: polja alata, odabir držača alata ili konturu prilagođenog držača alata, uvezeno ili ponovno postavljeno tijelo ili složaj komponenti koji se razlikuje od spremljenog. Tekst koji se prikaže pri prelasku pokazivačem navodi svaki nacrt s neprimijenjenim izmjenama. **Apply** primjenjuje sve njih. Klik na onemogućeni gumb ne čini ništa i zadržava nacrt. Nakon što primijenite nacrt, Duplicate ponovno radi. **Export…** i **Save to My tools** pod **More** čekaju iz istog razloga: zapisuju spremljeni alat, a ne vrijednosti koje ste upisali.

Popis alata ima jedan redak zaglavlja s jednim okvirom za pretraživanje, **Search tools**. Pretraživanje čita naziv, vrstu, promjer, držač alata, broj alata, broj dijela i dobavljača. Zaglavlje prikazuje "N of M tools". Bočna traka slijeva prikazuje svaku kategoriju alata. Popis ima stupac **Recipes** i stupac **in document**.

Kliknite zaglavlje stupca kako biste sortirali popis: prvi klik sortira od A do Z, sljedeći od Z do A, a treći vraća izvorni redoslijed. Sortiraju zaglavlja od **T** do **Recipes**; stupci s crtežom i s oznakama ne sortiraju. Sortiranje mijenja samo prikaz: ne mijenja nijedan alat i ne dodaje ništa u Undo.

Na popisu Document stupac **Holder** pokazuje koji držač alata alat ima:

| Držač alata | Alat ima | Mjerna duljina |
|---|---|---|
| Naziv, na primjer "BT40 ER32 x 115" | držač alata iz biblioteke | mjerna duljina uvećana za duljinu izboja |
| **Drawn** | nacrtani profil držača alata | **Unknown** |
| **Body** i naziv datoteke | uvezeno tijelo | **Unknown** ili crtica za tijelo tokarskog alata |
| **Assembly** | složaj komponenti | crtica: otvorite alat kako biste vidjeli njegov složaj |
| **No holder** | nema držača alata | crtica |

Nacrtani profil i uvezeno tijelo ne navode mjernu duljinu, a CamCraft je ne pogađa iz konture. Postavite pokazivač na ćeliju Holder kako biste vidjeli što koriste provjere sudara. Za alat za glodanje s **No holder** one koriste valjak držača alata prema dimenzijama alata, a tekst navodi njegovu veličinu.

Da biste u ovom prozoru promijenili alat dokumenta, odaberite ga na popisu Document i odaberite **Edit...**. Alat zauzima cijeli prozor, s crtežom pokraj polja; **‹ List** vraća na popis. Polja su u odjeljcima **Tool**, **Geometry**, **Holder**, **Cutting data** i **Details** (skupina materijala i podaci iz kataloga). Promijenite polja i odaberite **Apply**: brojevi, držač alata i naziv jedan su korak poništavanja. Ako se jedno od njih odbije, ništa se ne sprema, a svaka upisana vrijednost ostaje. Kada alat napustite pomoću **‹ List**, druge stranice ili **Close**, vaše se izmjene također primjenjuju. **Revert** ih odbacuje. Prozor zadržava vlastiti nacrt; upisivanje ondje ne prepisuje zaseban nacrt u Properties. Odabir alata u prozoru ne preusmjerava Properties na taj alat.

Otvoreni alat prikazuje naziv, broj alata, broj zubi, kut zavojnice, materijal alata i rezanje središtem. Prikazuje i duljinu izboja te duljinu od mjerne linije vretena (gauge length) koja iz nje proizlazi. Provjera područja stezanja upozorava vas kada je drška izvan područja stezanja držača alata. Duljina izboja prati duljinu alata izvan držača alata (rezni dio i drška zajedno) dok ne upišete vlastitu mjeru. Nikada ne može biti veća od te duljine: stranica to javlja kada je kraći alat smanji. Zadani prikaz je bočni crtež alata u mjerilu.

Kada dodajete alat na stroju s rezerviranim mjestima u spremniku alata, prozor prikazuje isti sljedeći broj alata koji dodjeljuje **Add tool**. Stroj kojem su sva mjesta za sondu zauzeta dobiva odbijanje s uputom što učiniti. Ako je brzina alata izvan raspona brzina vretena postavljenog stroja, prozor i MCP alat `add_tool` odmah upozoravaju. Provjera stroja navodi rješenje: izmijenite brzinu alata ili primijenite parametre rezanja.

I dalje možete odabrati alat dokumenta u pregledniku kako biste uredili njegove postavke u prozoru Properties. **Edit tool shape** otvara postojeći prozor oblika; ako Properties prikazuje drugi alat, najprije prelazi na ovaj alat radi uređivanja oblika. Uređivanja i uvozi ulaze u povijest poništavanja. Promjena geometrije može učiniti operacije koje koriste taj alat zastarjelima. Ponovno generirajte te operacije prije postprocesiranja.

Izvor **Catalog** u prozoru biblioteke alata nudi ugrađene alate. Odaberite **Add** pokraj dostupnog unosa kako biste ga kopirali u dokument. Kopiju zatim možete uređivati. Odjeljak **Details** u uređivaču pohranjuje skupinu materijala, broj dijela, dobavljača, prevlaku i napomene; kut zavojnice nalazi se u odjeljku **Geometry**. Prenose se s alatom u projektu i u biblioteci. Uvoz uspoređuje alate po imenu, a ne po broju dijela.

Ureznik pohranjuje svoj smjer (lijevi ili desni). Uređivač ureznika ima potvrdni okvir **Left-hand tap**. Napomena uz taj redak kaže da postprocesor koji ne deklarira `leftHandTapping` odbija ovaj ureznik pri postprocesiranju. Stariji alati su desni. Haas postprocesor zapisuje lijevo kruto urezivanje navoja kao G74 uz M04. Nijedan drugi ugrađeni postprocesor ne zapisuje ciklus urezivanja lijevog navoja, pa CamCraft na njemu odbija lijevi ureznik pri postprocesiranju, prije nego što se zapiše ijedna NC datoteka. Poruka navodi operaciju: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Izlaz za desne ureznike nije promijenjen. Smjer se prenosi s alatom u projektima, bibliotekama alata i pri poništavanju.

Rezni alat također pohranjuje svoj smjer. Svaka vrsta alata koji se vrti u vretenu ima redak **Left-hand cutter (M4)**. Za lijevi rezni alat postprocesor zapisuje `M4`. Postprocesor koji ne može preokrenuti smjer vrtnje vretena odbija lijevi rezni alat i u poruci ga imenuje, pri stvaranju i pri postprocesiranju. Promjena smjera čini operacije koje koriste taj alat zastarjelima. Projekt s lijevim reznim alatom zahtijeva projektnu datoteku verzije 83 ili novije.

Odaberite **Edit tool shape** kako biste otvorili `Tool shape: <name>`. Najprije dolazi biblioteka držača alata, a zatim kartice **Body** i **Profile**. Ondje se uređuju uvezena tijela i nacrtani profili; postavke alata ostaju u prozoru Properties. **Close** zatvara prozor oblika i zadržava alat.

Bočni pretpregled crta pojaseve držača alata koje koristi provjera kolizije. Za zadani držač alata stroja koji niste promijenili uključuje i konzervativni minimalni obris u obliku valjka zadanog parametrima, koji koriste provjere. 3D prikaz tijela pojavljuje se dok je gumb Pick aktiviran za odabir vrha ili osi.

3D pretpregled u prozoru biblioteke alata crta spiralne žljebove na svakom alatu s reznim dijelom: na vretenastim, kuglastim i torusnim glodalima, konusnom glodalu (glodalu za skošenje), glodalima za utore za klin, za T-utore, za lastin rep i lollipop glodalima, profilnom glodalu, glodalima za navoje, spiralnom svrdlu i urezniku. Broj zubi i kut zavojnice preuzimaju se iz alata. Tokarski alati, sonda, elektroda te alati sa snopom i žicom zadržavaju jednostavan rotacijski model. Spiralni žljebovi samo su slika: provjere kolizije, neželjenog zarezivanja i verifikacije, simulacija i putanje alata zadržavaju punu rotacijsku ovojnicu alata. Tema boji držač alata, dršku i spiralne žljebove pomoću ključeva `tool_model_holder`, `tool_model_shank` i `tool_model_flute`.

**Waterjet nozzle** je vrsta alata za strojeve za rezanje vodenim mlazom (pogledajte [Vrste strojeva](@/guide/check-and-post/machines.md)).

**Glodala za T-utore, utore za klin i lastin rep** režu podrez operacijom [Podrez utora](@/guide/operations/operations-2d.md#slot-undercut). Promjer je promjer glave, duljina rezne oštrice je visina glave, a promjer i duljina drške pripadaju vratu. Glodalo za lastin rep ima i **Flank angle**, kut između njegove donje plohe i bočne površine, te **Corner radius**, radijus kuta na vrhu. Glava je najšira na ekvatoru tog kuta, jedan kutni radijus iznad vrha; kutni radijus 0 znači oštar kut. Geometrija podreza, provjere neželjenog zarezivanja i simulacija pripremka čitaju kutni radijus, a uređivač alata ga prikazuje.

**Lollipop cutter** ima kuglastu glavu na užem vratu. Promjer je promjer kugle. Duljina rezne oštrice određuje gdje vrat izlazi iz kugle, a ne visinu kugle: kugla se nastavlja do visine od jednog promjera iznad vrha. Kugla od 10 mm s vratom od 4 mm prihvaća duljinu rezne oštrice od 5 mm do približno 9.583 mm; duljina rezne oštrice od 10 mm se odbija. Promjer i duljina drške pripadaju vratu, a zadani rezni alat mora sadržavati cijelu kuglu. Provjere neželjenog zarezivanja i simulacija pripremka procjenjuju cijelu kuglu.

**Centre cutting** navodi može li rezni alat poniranjem ući u materijal. Postavite to prema specifikaciji stvarnog alata. Alati za tokarenje imaju i postavke orijentacije ili dotaknutog kuta. One opisuju točku dotaknutu na stroju; pogledajte [Tokarenje](@/guide/operations/operations-turning.md).

### Tokarski alati iz kataloga

Pet tokarskih alata iz ugrađenog kataloga (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` i `TD-1732-60`) kao materijal alata navodi tvrdi metal, pa za njih postoje prijedlozi parametara rezanja. `TN-1600-0R8` počinje s 2500 rpm, što je unutar ograničenja vretena stroja Tormach 15L Slant-PRO, pa prva operacija poravnavanja (Facing) na tom stroju prolazi postprocesiranje.

## Parametri rezanja za drvo i plastiku

Na kartici **Feeds** operacije otvorite **Cutting data** i odaberite **Workpiece material**. Među mogućnostima su **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** i **HDPE**. Popis sadrži i metal **Copper (C11000)**, s vlastitim recima parametara rezanja. Navedite i **Tool material** i **Flutes** alata. Prijedlog prikazuje brzinu rezanja, posmak po zubu, broj okretaja vretena i posmak. **Apply suggestion** upisuje broj okretaja vretena i posmak kao jednu promjenu koju je moguće poništiti; najprije primijenite ili vratite sve ostale izmjene na stranici operacije.

Primjerice, za džep u šperploči s vretenastim glodalom od tvrdog metala odaberite Plywood, Carbide i stvarni broj zubi reznog alata. Prije primjene pročitajte predloženi broj okretaja i posmak te sve napomene o ograničenjima stroja. Tablice materijala za router odabiru posmak po zubu prema promjeru reznog alata. Ograničenje vretena mijenja predloženi broj okretaja i ponovno izračunava posmak za taj broj okretaja kako bi se zadržao posmak po zubu; prikaz navodi kada se to dogodi. Ovo su početni prijedlozi: provjerite ih prema specifikacijama reznog alata i stroja.

Ako nedostaje materijal, materijal alata ili broj zubi, prikazuje se **No suggestion** s razlogom. Unesite navedeni podatak; CamCraft ga ne pogađa. Skupina **Cutting data** u uređivaču alata ima i **Add material row** za pohranu vlastitog broja okretaja i posmaka za svaki materijal. **Apply** sprema te retke. Ponovljeni materijal ili broj okretaja ili posmak koji nije pozitivan odbija se, a poruka navodi ime alata. Reci i odabir materijala prenose se s projektom.

## Recepti

U prozoru biblioteke alata odjeljak **Cutting data** otvorenog alata sadrži po jedan recept za svaki materijal izratka. Recept čine broj okretaja vretena i posmak alata za taj materijal. Odjeljak to objašnjava na vrhu. Redak materijala pripremka ima zvjezdicu. Svaki redak prikazuje i brzinu rezanja i posmak po zubu koji proizlaze iz njegova broja okretaja i posmaka.

- **Add material…** dodaje redak za materijal za koji alat nema redak.
- **Suggest feeds and speeds** popunjava redak iz tablica parametara rezanja.
- **Copy recipes from tool…** kopira retke drugog alata.

Odaberite **Apply** kako biste zadržali retke. Svaku predloženu vrijednost provjerite prema specifikacijama reznog alata i stroja.

<a id="holders-and-profiles"></a>

## Držači alata i profili

Alat za glodanje bez vlastitog tijela koristi valjak držača alata zadan njegovim promjerom i duljinom. Kartica **Profile** u uređivaču nudi **Draw holder** i **Draw cutter**. Prilagođeni profil držača alata tablica je aksijalnih položaja, radijusa i neobveznih radijusa lukova. Odaberite **Apply profile** kako biste ga spremili. **Draw cutter** uređuje konturu reznog alata, vrata i drške; odaberite **Apply cutter** kako biste spremili tu konturu.

**Holder library** ispod profila držača alata nudi ugrađene držače alata BT30, BT40, CAT40, Tormach TTS i držače alata s ravnom drškom. Odaberite **Library holder**, postavite mjernu duljinu (gauge length) i prepust te odaberite **Apply holder**. Mjerna duljina proteže se od referentne linije vretena do čela držača alata. Prepust se proteže od vrha alata do čela držača alata. Birač provjerava dosjed drške alata u odabranom steznom prihvatu. Alat pohranjuje primijenjeni držač alata pod njegovim imenom iz biblioteke, a Properties prikazuje promjer i duljinu držača alata iz tog unosa. Tablica profila prikazuje njegovu konturu. Ako uredite neku točku i odaberete **Apply profile**, držač alata postaje prilagođeni profil.

Držač alata iz biblioteke je referenca: ime njegova unosa, mjerna duljina i prepust prenose se s alatom. Ispravljeni unos u biblioteci stoga se primjenjuje i na alate koji ga navode. Nepoznati unos ili neispravan dosjed odbija se, a poruka ga imenuje; CamCraft ne zamjenjuje taj držač alata drugim. Primjena nepromijenjene konture zadržava referencu. Uređivanje neke točke čini ga prilagođenim.

**Nekompatibilna promjena formata datoteka:** reference na držače alata zahtijevaju format projekta verzije 70 ili novije te `.camtools` verzije 4 ili novije. Starija izdanja programa koja podržavaju samo projekt verzije 69 ili biblioteku alata verzije 3 odbijaju te novije datoteke. Starija nacrtana kopija učitava se kao prilagođeni profil s istom konturom. Stariji valjak držača alata zadržava vlastite dimenzije; nijedno od toga ne pretvara se neprimjetno u referencu na biblioteku.

Biblioteka držača alata sada ima više konusa i držača alata:

- Držači alata HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 i ISO30 za router, svaki sa steznim glavama za ER stezne čahure i Weldon držačima alata s bočnim stezanjem. Svaki HSK konus ujedno je i prihvat vretena koji datoteka stroja može navesti.
- Držači alata BT50 i CAT50 s ER i Weldon prednjim prihvatima.
- SK50 držači alata (ER16 do ER50, Weldon) i stezne glave sa steznom čahurom ER50 na konusima BT40, CAT40, SK40, BT50, CAT50 i SK50.
- Toplinske stezne glave prema DIN 69882-8 na svakom konusu osim na TTS, HSK-A125 i HSK-E25. Izbornik ih grupira u jedan unos "<taper> Shrink", na primjer "HSK-A100 Shrink".
- Hidraulične ekspanzijske stezne glave na HSK-A63, za provrte od 6 do 32 mm. Izbornik prikazuje jedan redak, "HSK-A63 Hydraulic". Tijelo je nacrtano kao jedan ravni valjak širi od stvarne stezne glave, pa provjera griješi na sigurnu stranu.
- Ugrađene ER stezne čahure od ER11 do ER40. Ugrađena ER stezna glava, stezna čahura i ugrađeni monolitni alat čine slog alata.

Kartica **Holders** u prozoru biblioteke alata otvara stranicu **Holders**. Njezino polje za pretraživanje, **Search taper, clamp, size or name**, pretražuje konus, način stezanja, veličinu i naziv. Držači alata iz biblioteke nalaze se u po jednom sklopivom odjeljku za svaki konus; vaši vlastiti držači alata nalaze se na zasebnom popisu. Kliknite držač alata ili pritisnite Enter ili Space na retku u fokusu da biste vidjeli njegove podatke i alate koji ga koriste. Ugrađeni držač alata ne može se uređivati. Odaberite **Copy as user holder** da biste izradili držač alata koji možete uređivati. Korisnički držač alata otvara se u obrascu: konus, način stezanja, raspon stezanja, mjerna duljina i promjeri. Crtež prikazuje nos vretena i raspon drški. **Apply** ažurira svaki alat koji koristi taj držač alata, u jednom koraku poništavanja. CamCraft odbija izmjenu koja narušava dosjed nekog alata i navodi naziv tog alata.

U obrascu je **Body diameter** najširi čelični dio tijela ispod prirubnice. Ta se vrijednost može uređivati samo kod toplinskog držača alata: tijelo ER ili Weldon držača široko je koliko i njegov nos, pa ondje uredite **Nose diameter**. **Largest diameter** može se samo čitati i prikazuje vrijednost s crteža: prirubnicu ili tijelo, ovisno o tome što je šire. Toplinski držač alata čije tijelo prekriva prirubnica ne može se ponovno učitati s tijelom manjim od svojeg čelika: obrazac i MCP alat `edit_user_holder` odbijaju ga i pritom navode njegov naziv, ili se držač alata otvara u uređivaču komponenata.

**Export…** zapisuje korisničke držače alata iz dokumenta u datoteku držača alata (`.camcomponents`). **Import…** čita takvu datoteku i dodaje njezine držače alata kao korisničke držače alata dokumenta, u jednom koraku poništavanja. MCP alati `export_holders` i `import_holders` rade isto.

U obrascu korisničkog držača alata možete uređivati i konturu točku po točku. **Edit outline…** otvara tablicu **Outline points**: jedan redak za svaku točku, s njezinim vrijednostima **Height** i **Radius** u mm te ikonom koša za njezino uklanjanje. **Add point** dodaje redak, a **Cancel outline** odbacuje izmjenu. Svaka ćelija prima duljinu od 0 do 1000 mm; vrijednost koja nije duljina ili je izvan tog raspona odbija se uz naziv ćelije (na primjer "Point 3 radius must be from 0 to 1000 mm") i ništa se ne mijenja. Dvije točke na osi, kao i svaka točka čijim bi uklanjanjem ostalo manje od tri točke, nemaju ikonu koša. **Apply outline** preuzima i vrijednost koju još upisujete; to je jedan korak poništavanja i ažurira svaki alat koji koristi taj držač alata. **Import model (STEP)…** preuzima konturu iz datoteke `.step` ili `.stp`. Kod držača alata koji steže (ER stezna čahura, Weldon provrt ili provrt za toplinsko stezanje) kontura mora obuhvatiti držač alata od čelne plohe na nosu do mjerne linije, a na tom rasponu njezin radijus mora biti veći od radijusa najveće drške koju držač alata steže. Kontura ili STEP tijelo koje leži unutar provrta kojim se steže odbija se uz naziv, visinu i radijus te se ništa ne primjenjuje. Oba su gumba onemogućena dok u poljima postoje neprimijenjene izmjene.

Provjerite kote prema stvarnom sklopu. Unos u biblioteci ne mjeri držač alata koji je postavljen na vašem stroju.

<a id="imported-and-modular-tool-bodies"></a>

## Uvezena i modularna tijela alata

Dodajte alat prije uvoza tijela. Na kartici **Body** odaberite **Import body…** i odaberite STEP, STL ili OBJ model držača alata ili sklopa. Za alat u vretenu postavite **Tool axis (model direction, tip to spindle)** i **Tip offset (model origin above the tip)**. **Pick tip** i **Pick axis** mogu ih postaviti iz pretpregleda. Odaberite **Apply body** da biste spremili položaj. Orbitiranje, zumiranje i odabiri točaka mijenjaju pretpregled dok se ne primijene.

Držač alata za tokarenje koristi radijalni smjer i smjer vretena te točku vrha u koordinatnom sustavu tokarenja. Kod bušeće šipke možete odabrati koordinatni sustav njezina tijela. Prije primjene tijela provjerite pretpregled i sve postavke zone pločice.

Uvezeno tijelo može sadržavati više modularnih komada. Odjeljak **Assembly** navodi svaki komad i njegove imenovane koordinatne sustave. Odaberite **Attach piece…** da biste dodali STEP, STL ili OBJ adapter ili steznu jedinicu. Prazna polja **Target CSYS** i **Piece CSYS** traže automatski spoj između jedinstvenog para `MCS` i `CSW` prema ISO 13399. Da biste razriješili dvoznačan spoj, odaberite **Target piece** i upišite nazive dvaju koordinatnih sustava. Popis komada koristi indekse koji počinju od nule. **Remove** uklanja jedan komad kao izmjenu koja se može poništiti; ne može ukloniti posljednji komad.

STL i OBJ ne sadrže imenovane STEP koordinatne sustave. Ako automatsko sastavljanje sklopa nema prikladne koordinatne sustave, upotrijebite prikladne STEP modele s imenovanim sustavima ili izričite mogućnosti pozicioniranja dostupne putem [MCP](@/guide/automate/mcp.md). CamCraft odbija spojeve koji nedostaju ili su dvoznačni umjesto da nagađa. Kombinirano tijelo sprema se s projektom i bibliotekom alata.

**Clear body** uklanja primijenjeno tijelo. Alat za glodanje tada se vraća na svoj valjkasti držač alata. Alat za tokarenje bez tijela nema držač alata koji se provjerava. Pročitajte upozorenja operacije i [odbijanja](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Komponente i slogovi alata

Alat se može sastaviti od komponenata: na primjer od držača alata, stezne čahure i tijela rezača ili od držača alata za tokarilicu i pločice. Popis komponenata koje čine alat njegov je slog komponenata. Dokument sadrži tablicu zajedničkih komponenata. Izmjena jedne komponente ažurira svaki alat koji je koristi u jednom koraku poništavanja, a operacije tih alata prelaze u stanje Stale. CamCraft odbija brisanje komponente koju neki alat koristi, kao i slog čiji dijelovi ne pristaju jedan drugome, i pritom navodi naziv.

CamCraft čita ISO 1832 kodove pločica i ISO 5608 kodove držača alata. Provjerava pristaje li pločica u sjedište držača alata i pristaje li drška u prihvat. Za svako neslaganje navodi se razlog.

U prozoru biblioteke alata:

- Kartica **Tool** prikazuje **Component stack** alata. **Apply stack** primjenjuje ga u jednom koraku poništavanja. **Detach to standalone tool** zadržava alat bez njegovih veza s komponentama.
- Slog prikazuje mjernu duljinu, rezni promjer i kutni radijus cijelog sloga. **Swap** stavlja dio koji pristaje na mjesto jednog dijela, u jednom koraku poništavanja.
- Izvor **My library** prikazuje vašu biblioteku komponenata i tablicu komponenata dokumenta. **Show compatible parts** prikazuje samo dijelove koji pristaju odabranom dijelu.
- Uređivač komponenata uređuje naziv, kod pločice i mjernu duljinu držača alata. Njegov gumb **Apply** ažurira svaki alat koji je sastavljen s tim dijelom, u jednom koraku poništavanja.

Čeona glodala i vretenasta glodala s izmjenjivim pločicama i više sjedišta preuzimaju cijeli zapis alata iz komponenata dokumenta: broj zubi, duljinu rezne oštrice, rezanje središtem, materijal alata i retke s režimima rezanja. Jedna izmjena zajedničke pločice ažurira svaki takav alat.

Bušeća šipka u VDI tuljcu s okruglim ili Weldon provrtom također čini alat za tokarenje. Slog se nalazi na aksijalnom mjestu, orijentacija se izvodi iz smjera (desni ili lijevi) sjedišta i pločice, a šipka se oslanja na graničnik u provrtu koji navodi tuljac ili je na svojem navedenom izboju. Izboj je vrijednost **Stick-out** u retku šipke: udaljenost od čelne plohe provrta do rezne točke. To radi i u prolaznom provrtu bez graničnika; navedeni graničnik tada samo ograničava koliko duboko šipka može ući. Navedeni izboj ima prednost pred graničnikom u provrtu, a izboj može navesti i adapter u provrtu. Vrijednosti sloga prikazuju izboj i njegov omjer prema promjeru šipke. Pojasevi zračnosti očitavaju se na tijelima cijelog sloga, tuljca i šipke zajedno, sa šipkom na navedenom izboju. Izboj koji iznosi 0 ili manje, koji ne ostavlja nimalo drške u provrtu ili koji gura dršku preko graničnika u provrtu odbija se uz navođenje naziva. Provrt koji nije usmjeren duž osi tuljca, VDI blok i slog u kojem jedna komponenta ima tijelo za tokarilicu, a druga ga nema, odbijaju se uz navođenje naziva; pogledajte [Čitanje poruke o odbijanju](@/guide/reference/refusals.md).

CamCraft također upozorava, ne blokirajući ništa, kada šipka ili adapter u okruglom ili Weldon provrtu strši više od 4 x promjera svoje drške (D) ili kada je u provrtu stegnuto manje od 3 x D njegove drške. To su preporučene granice koje CamCraft navodi za čeličnu bušeću šipku. Složaj prikazuje upozorenje (na primjer "overhang 4.6 x D exceeds 4 x D"), a MCP odgovor `get_tool_assembly` daje popis `warnings` za to sjedište. Drška s nepoznatim promjerom ne dobiva upozorenje. Za svoju šipku provjerite stvarne granice proizvođača šipke.

Alat za tokarenje može se sastaviti od tokarskog držača alata ili bušeće šipke i izmjenjive rezne pločice. **Component stack** nudi tokarske držače alata i pločice koje u njih dosjedaju. Prikazuje polumjer vrha, orijentaciju i upisanu kružnicu. Složaj daje vrh prema središtu polumjera vrha, orijentaciju (1 do 8), polumjer vrha i jedno tijelo za provjeru zračnosti za cijeli složaj. Izmjena pločice ažurira svaki alat koji je koristi.

Projekt sprema svoju tablicu komponenti i složaj komponenti svakog alata (projektna datoteka verzije 84). Vaše vlastite komponente nalaze se u korisničkoj biblioteci komponenti, `components.camcomponents`, uz ugrađene držače alata i početne alate. **Save to My library** dodaje komponentu u nju. Promjena u biblioteci ulazi u projekt samo kada odaberete **Sync from library**, što je jedan korak za poništavanje. Otvaranje projekta nikada samo od sebe ne primjenjuje promjenu iz biblioteke.

Biblioteka komponenti čuva i podatke komponente o reznom alatu za glodanje te radne podatke pločice, kao neobavezne unose. **Sync from library** kopira u dokument vrijednosti koje navodi unos u biblioteci, istom izmjenom komponente i u jednom koraku za poništavanje zajedno s alatima koji o njoj ovise. Stariji unos u biblioteci koji izostavlja neko polje zadržava vrijednost iz dokumenta. Biblioteka i dalje odbija tijelo tokarskog držača alata i zapis mreže.

**My library** prikazuje "My library is empty" (Moja biblioteka je prazna) i navodi putanju na kojoj će prvo spremanje stvoriti datoteku, sve dok ta datoteka ne postoji. **Change location…** u tom retku otvara odabir mape i premješta **My library** u mapu koju odaberete; **Default location** vraća je natrag. Odabir ostaje sačuvan i nakon ponovnog pokretanja. CamCraft najprije provjerava novu mapu: relativna putanja, mapa koja ne postoji ili datoteka biblioteke u njoj koja se ne može pročitati odbija se uz poruku "My library location not changed: ..." (lokacija biblioteke nije promijenjena) i staro mjesto ostaje. Nova mapa bez datoteke biblioteke dobiva kopiju vaših vlastitih unosa; stara datoteka ostaje netaknuta.

**Body from file…** u uređivaču komponenti postavlja tijelo komponente iz STEP, STL ili OBJ datoteke, u jednom koraku za poništavanje u kojem se svaki alat sastavljen od te komponente ponovno izvodi. Odaberite prema čemu se tijelo procjenjuje: vreteno (Spindle) ili tokarilica (Lathe). STEP datoteka donosi vlastite ISO 13399 koordinatne sustave; za STL ili OBJ datoteku grupa **Mesh body** za svaki koordinatni sustav traži naziv, ishodište, os Z i os X (**Add frame**, **Remove frame**). Grupa prikazuje spremljeni naziv datoteke i koordinatne sustave kao tekst samo za čitanje. Odbijanje se prikazuje u retku za pogreške uređivača s prefiksom "mesh body not set:" (tijelo mreže nije postavljeno). Ručna izmjena tijela uklanja zapis o datoteci. U verziji za preglednik gumb je onemogućen, kao i **Attach piece…**.

Agenti koriste iste naredbe putem `list_tool_components` i drugih alata za [MCP](@/guide/automate/mcp.md).

## Recepti za plazma plamenik

Plazma plamenik može sadržavati recepte s parametrima rezanja za određeni materijal i točnu debljinu ploče. Recept sprema posmak rezanja, širinu reza te neobavezne podatke o probijanju i visini. Projekti, biblioteke alata i MCP definicije alata čuvaju te retke. Stranica alata ih čuva, ali ih ne prikazuje kao obične retke materijala i zasad ne nudi uređivač recepata.

Spremljeni recept zasad ne mijenja operaciju ni postprocesirani program. Za polja, provjeru valjanosti i trenutne granice pogledajte [Spremljeni recepti za plamenik](@/guide/operations/operations-plasma.md#stored-torch-recipes).

## Uvoz i izvoz

**Export library…** zapisuje sve alate iz dokumenta u datoteku `.camtools`, u Tormach PathPilot tablicu alata `.csv` ili u Hurco WinMax biblioteku `.TCM` (odabire se filtrom ili nastavkom pri spremanju). Ako odabrani naziv datoteke nema nastavak, CamCraft dodaje `.camtools`. Izvorni format je JSON s `format: "camcraft-tools"`, poljem `version`, `units: "mm"` i nizom `tools` sa zapisima `{name, definition}`. Pri zapisivanju se odabire verzija koju zahtijevaju spremljeni podaci o alatima; biblioteka s referencama na držače alata zahtijeva barem verziju 4. Biblioteka s lijevim reznim alatom zahtijeva verziju 7. Verzija 8 sadrži komponente alata i složaje alata. Uvoz dodaje komponente alata u istom koraku za poništavanje i ponovno koristi komponentu s istim sadržajem. Drukčiju komponentu s istim id-om odbija. Duljine u datoteci `.camtools` ostaju u milimetrima čak i kada se prikazuju u inčima. Brojevi alata upravljačke jedinice pripadaju dokumentu i ne spremaju se u definicije `.camtools`.

**Import library…** prihvaća datoteke `.camtools` ili `.json` u ovom izvornom formatu, Tormach PathPilot tablice alata `.csv` za glodalice i Hurco WinMax biblioteke alata `.TCM`. Prihvaća i goli JSON niz zapisa `{name, definition}`, kao što su alati koje navodi MCP `get_job`. Sam nastavak `.json` ne čini biblioteku nekog proizvođača kompatibilnom. Formati biblioteka programa Fusion i HSMWorks nisu podržani.

Odaberite način uvoza prije otvaranja datoteke:

| Način rada | Učinak |
| --- | --- |
| **Add (rename duplicates)** | Zadržava postojeće alate. Preskače identičan alat. Drukčiji alat s već korištenim nazivom preimenuje u `Name (2)`, a zatim u sljedeći slobodni sufiks. |
| **Update same-named** | Ažurira na mjestu alate s podudarnim nazivima. Zadržava njihove brojeve u upravljačkoj jedinici i reference operacija. Dodaje nove nazive. |
| **Replace library** | Ažurira podudarne nazive i dodaje nove. Uklanja alate iz dokumenta kojih nema u datoteci, osim ako ih neka operacija koristi. |

**Import tool holders** (u **Settings > Tools and import**; izbornik **Import…** sadrži poveznicu na tu postavku) određuje uvoze li se uz alate i tijela. Zadano je uključeno i pamti se kao korisnička postavka. U načinu Add isključivanje te opcije dodaje gole zapise alata. U načinu Update ili Replace njezino isključivanje zadržava postojeći držač alata u dokumentu; datoteka bez tijela također zadržava taj držač alata. Zadržani držač alata mora dosjedom odgovarati dolaznom alatu. Promjena uvezenog tijela može učiniti operacije zastarjelima.

Isti odjeljak aplikacije za stolno računalo ima redak **cadmpeg program**: punu putanju pretvarača cadmpeg za izvorne CAD datoteke. Ostavite ga praznim za pretraživanje PATH-a. Putanja mora biti apsolutna; odbijena putanja navodi se u statusnom retku i ništa ne mijenja. Zasad se nijedan izvorni format ne pretvara putem njega.

Cijela datoteka i planirani uvoz provjeravaju se prije bilo kakve promjene. Uvoz je jedan korak za poništavanje. Rezultat navodi koji su alati dodani, preimenovani, preskočeni, ažurirani, zamijenjeni ili uklonjeni te koji su držači alata stigli. Za razmjenu bez grafičkog sučelja pogledajte [CLI](@/guide/automate/cli.md) i [MCP](@/guide/automate/mcp.md).

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tablice alata strojeva (Tormach PathPilot i Hurco WinMax)

CamCraft uvozi i izvozi tablice alata upravljačke jedinice tako da brojevi i promjeri alata u vašem poslu odgovaraju vašem stroju ili simulatoru bez ponovnog upisivanja svakog retka.

### Tormach PathPilot (.csv)

**Prijenos alata iz PathPilota u CamCraft:**

1. Na upravljačkoj jedinici PathPilot (ili u PathPilot Hubu) otvorite karticu **Offsets** i odaberite **Export**.
2. Upišite naziv datoteke i spremite datoteku `.csv`. Na stroju kopirajte datoteku na USB pogon s kartice **File**.
3. U CamCraftu uskladite jedinice dokumenta (**mm** ili **Inches**) s jedinicama svog PathPilot stroja (ili proslijedite `"units"` u MCP pozivima ili pozivima iz skripte).
4. Otvorite **Tool library**, odaberite način uvoza (upotrijebite **Replace library** ako zamjenjujete postojeći skup alata koji dijeli brojeve `T`) i odaberite **Import library…** kako biste odabrali datoteku `.csv`.

CamCraft iz svakog popunjenog retka čita broj alata (1–1000), promjer, opis i neobavezne oznake (`R:` kutni radijus, `loc:` duljina rezne oštrice, `<n>FL` broj zubi, materijal i Tormach broj `[part]`). PathPilot polje `Description` zadržava kao naziv alata i preskače prazna mjesta za alat. PathPilot vrijednosti `Z offset` rezervirana su mjesta stroja i ne tretiraju se kao duljina izboja alata; negativne vrijednosti `Max RPM` (kao što je `-2.0` kod sonde) su oznake, a ne brojevi okretaja glavnog vretena. Prije generiranja putanja alata u CamCraftu dopunite polja koja nedostaju, kao što su broj zubi, duljina rezne oštrice, brzine i posmaci te geometrija držača alata.

**Slanje CamCraft alata u PathPilot Hub ili na stroj:**

1. Svakom alatu dodijelite broj u upravljačkoj jedinici koji želite postprocesirati (`1`–`1000`). Pri postprocesiranju CamCraft te brojeve alata upravljačke jedinice zapisuje kao `T<n>` (i korekcije duljine `H<n>`).
2. U **Tool library** odaberite **Export library…** i spremite s nastavkom `.csv` (koristeći jedinice dokumenta koje odgovaraju profilu vašeg PathPilot stroja ili Huba). CamCraft zapisuje obavezni redak zaglavlja `Mill Tool Table` i stupce `Tool number,Description,Z offset,Diameter,...` s korekcijama postavljenima na nulu.
3. U PathPilotu ili PathPilot Hubu otvorite karticu **Offsets**, odaberite **Import** i odaberite izvezenu datoteku `.csv` tako da simulator ili stroj ima iste brojeve i promjere alata kao vaš postprocesirani program `.nc`. Prije rezanja na upravljačkoj jedinici izmjerite dodirom ili unesite Z korekcije alata.

### Hurco WinMax (.TCM)

**Import library…** čita i Hurco WinMax `.TCM` XML biblioteke alata te zadržava brojeve alata, imena, promjere, brojeve zubi, duljine rezne oštrice i alata, kutove, polumjere vrha, korake navoja, imena proizvođača i `AbsoluteGaugeLength` (kao mjernu duljinu držača alata). Kodovi Hurco `ToolType` preslikavaju se strogo na vrste alata u CamCraftu; svaka WinMax vrsta alata za koju CamCraft nema odgovarajuću vrstu (primjerice glodala za utore za klin, glodala lastin rep, glodala za zaobljenje rubova ili alati za povratno plošno upuštanje) odbija se uz navođenje njezina imena, a ne pogađa se.

**Export library…** s nastavkom `.TCM` zapisuje UTF-8 XML s BOM-om i CRLF završecima redaka, koji sadrži samo polja geometrije alata kojima upravlja CamCraft. Stanje upravljačke jedinice (`UsedTime`, `Flags`, `GeometryFlags` i indeksi korekcija sonde) izostavlja se, tako da uvoz u WinMax ne poništava podatke o vijeku trajanja alata ni podatke sonde. Prihvaćaju li se izvezene djelomične `.TCM` datoteke na upravljačkoj jedinici WinMax 9.01, još treba provjeriti na stroju.

Što datoteka navodi kao `AbsoluteGaugeLength` ovisi o držaču alata:

| Držač alata | `AbsoluteGaugeLength` |
| --- | --- |
| Bez tijela držača alata | Duljina držača alata, kako je unesena na alatu |
| Držač alata iz biblioteke (odabran ili zadani držač stroja) | Mjerna duljina iz biblioteke |
| Tijelo tokarskog držača alata (bušeća šipka) | Duljina držača alata, kako je unesena na alatu |
| Nacrtani profil držača alata, uvezeno tijelo držača alata, složaj komponenti | Nema datoteke: izvoz odbija alat |

Nacrtani ili uvezeni držač alata ili složaj komponenti ne navodi duljinu od mjerne linije vretena (gauge length), a nije poznato što upravljačka jedinica WinMax radi s alatom kojemu taj element nedostaje. Izvoz odbija takav alat uz poruku koja ga imenuje i ne zapisuje datoteku. Izvezite ga u `.camtools`, koji čuva cijeli držač alata.

Izvoz odbija i alat čiji promjer držača alata datoteka ne može prenijeti: pri uvozu alat s mjernom duljinom dobiva držač alata promjera dvostruko većeg od promjera drške, najmanje 20 mm. Širi držač alata, primjerice držač alata iz biblioteke, odbija se uz navođenje imena; da biste ga sačuvali, upotrijebite `.camtools`.

## Numeriranje alata

**Tool number** zadaje broj alata na upravljačkoj jedinici stroja. Nula znači položaj alata na popisu alata u dokumentu, počevši od jedan. Izričito zadani broj mora biti između 1 i 99999. Stroj može navesti manje ograničenje upravljačke jedinice (`tooling.max_tool_number`, pogledajte [Strojevi](@/guide/check-and-post/machines.md)); svaki postprocesor odbija broj alata veći od tog ograničenja. Iz broja alata dobivaju se riječ `T` u izlaznom programu i broj korekcije duljine ako ga taj postprocesor upotrebljava. Alati uvezeni iz tablice PathPilot `.csv` ili Hurco `.TCM` zadržavaju brojeve na upravljačkoj jedinici iz svoje datoteke (`T<n>`), a uvoz je jedan korak koji se može poništiti.

Dva različita alata ne mogu imati isti izričito zadani broj. Kasnija provjera pri postprocesiranju otkriva i sukob između izričito zadanog broja i automatskog broja prema položaju na popisu. Provjera se odnosi na alate koji se upotrebljavaju na svakom stroju, uključujući alate iz različitih stezanja na tom stroju. Prije postprocesiranja dodijelite različite brojeve koji odgovaraju tablici alata stvarnog stroja.

## Česta odbijanja

| Poruka ili stanje | Radnja |
| --- | --- |
| `the document has no tools to export` | Prije izvoza dodajte alat. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, nepodržana verzija ili nepodržane mjerne jedinice | Upotrijebite valjanu datoteku `.camtools`, PathPilot `.csv` ili Hurco `.TCM`. Redak 1 PathPilot datoteke ostavite netaknutim. |
| Alat se pojavljuje dvaput, nema ime ili ima nevaljane dimenzije | Ispravite navedeni zapis. Dimenzije moraju biti konačni brojevi i valjane za vrstu alata. |
| Za Hurco vrstu alata CamCraft nema odgovarajuću vrstu alata | Uklonite ili pretvorite navedenu nepodržanu Hurco vrstu alata (primjerice glodalo za utore za klin, lastin rep ili povratno plošno upuštanje). |
| `tool number T<n> is already '<other>'s` | Upotrijebite način rada **Replace library** ili najprije promijenite broj alata u dokumentu koji je u sukobu. |
| `nothing to import` | Svaki uvezeni alat već se podudara s onim u dokumentu. Nije potrebna nikakva promjena. |
| `replace would remove tool` | Zadržite taj alat u biblioteci ili navedenoj operaciji dodijelite drugi alat. |
| Zadržano ili uvezeno tijelo ne pristaje | Ispravite kote alata i tijela ili njihov položaj. Uvoz ne primjenjuje ništa. |
| Uvjet spajanja nedostaje ili je dvosmislen | Zadajte potrebne koordinatne okvire i odaberite navedene koordinatne sustave cilja i dijela koji se spaja. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Upotrijebite Haas postprocesor, koji lijevi ureznik zapisuje kao G74. Na svakom drugom postprocesoru upotrijebite desni ureznik ili navoj izradite na drugi način. |
| `would both post as T` | Dvama navedenim alatima dodijelite različite brojeve na upravljačkoj jedinici. |

Ove provjere ne zamjenjuju mjerenje, ispravnu tablicu alata stroja ni [probnu provjeru programa na stroju](@/guide/fundamentals/proving-out.md).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
