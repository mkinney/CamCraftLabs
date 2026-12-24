+++
title = "Stezanja"
description = "Pripremak, nultočke obratka, strojevi, postprocesori i naprave za svako stezanje."
weight = 1
aliases = ["guide/setups/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Stezanje sadrži pripremak, nultočku obratka, stroj, postprocesor, naprave i alate za jedno upinjanje. **Create first setup** (Setup > Setups) pretvara pripremak i nultočku obratka iz dokumenta u izričito zadano stezanje. **New setup** dodaje još jedno. Prazno stezanje bez naslijeđenog stroja koristi stroj iz biblioteke Machines Library označen s **Set as default**. Neuspjele i potisnute operacije također se broje. **Issues** objašnjava preskočene ili odbijene zadane vrijednosti dok se stezanje nalazi u otvorenom projektu i nema stroj.

## Stezanje u pregledniku

Svako stezanje prikazuje se u pregledniku. Kliknite vlastiti redak stezanja {{ <icon name="tree-setup" /> }} da biste otvorili njegovu stranicu **Settings**: je li to aktivno stezanje, odakle dolazi njegov pripremak, kako je izradak poravnat i koju oznaku WCS-a zapisuje postprocesor. Ispod njega nalaze se redci stezanja:

- {{ <icon name="tree-wcs" /> }} **WCS:** nultočka obratka za stezanje.
- {{ <icon name="tree-stock" /> }} **Stock:** pripremak stezanja.
- {{ <icon name="tree-op-group" /> }} **Operations:** operacije stezanja.
- {{ <icon name="tree-machine" /> }} **Machine:** stroj stezanja. Može slijediti stroj dokumenta ili imati vlastiti. **Load machine (.mch)** učitava datoteku stroja. U pregledniku datoteka stroja ili postprocesora koju učitate traje do kraja sesije i na popisima je označena s **(this session)**. Učitavanje datoteke čiji je naziv stroja već zauzet, a tekst joj je drukčiji, odbija se i izvorna datoteka ostaje dostupna. Pojedinačna datoteka stroja ili postprocesora veća od 32 MiB odbija se prije nego što je preglednik pročita. Na stroju koji zakreće obradak na rotacijskoj osi ova stranica navodi i ishodište WCS-a stezanja u odnosu na središte zakretanja rotacijske osi, koje je potrebno postprocesoru: pogledajte [Pomak pri indeksiranju](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** postprocesor kojim stezanje ispisuje program: ugrađeni postprocesor ili **Load post (.cps)** za vlastitu skriptu.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** škripci, stezaljke i drugi stezni pribor, uvezeni ili postavljeni iz biblioteke naprava. Pogledajte [Stezni pribor i naprave](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** alati koje koriste operacije ovog stezanja, redoslijedom izmjene.

![Pregled stezanja u CamCraftu koji prikazuje stablo preglednika, izradak, obris pripremka, nultočku obratka i generirane 2D putanje alata](../../../images/guide/setup-overview.png)

## Grupe u pregledniku

Modeli se u pregledniku mogu organizirati u trajne **grupe modela**. Grupa ima stalni ključ (`ModelGroup1`, `ModelGroup2`, ...) koji se nikad ne mijenja i prikazni naziv koji možete preimenovati. Model pripada najviše jednoj grupi, a grupa ne sadrži geometriju: nikad nije izvor operacije i ne mijenja pripremak, simulaciju ni izlaz postprocesora.

Kliknite model desnom tipkom miša i pod **Group** odaberite **Add to group…** (nudi **New model group…** i postojeće grupe), **Move to group…** ili **Remove from group**. Kliknite redak grupe desnom tipkom miša za naredbe **Rename**, **Add models…**, **Hide group** ili **Show group** te **Delete group (keep models)**. Redak grupe otvara stranicu Model Group; time se odabire grupa, a ne njezini članovi. Prekidač za proširivanje u retku prikazuje ili skriva članove. **Hide group** skriva članove u prikazu povrh vlastite ikone oka svakog modela, pa model koji ste sakrili ostaje skriven kada se grupa ponovno prikaže. Brisanjem grupe njezini se modeli zadržavaju, a poništavanje brisanja modela vraća ga na njegovo mjesto u grupi.

Grupe se spremaju u datoteku projekta, a datoteka bez grupa ostaje nepromijenjena. MCP alati `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` i `remove_model_from_group` rade isto što i preglednik, svaki kao jedan korak poništavanja. Transformacije grupa, kopije, polja i ugniježđene grupe nisu dio ovog izdanja.

<a id="place-a-dxf-profile"></a>

## Postavljanje DXF profila

DXF crtež je profil na pripremku jednog stezanja, a ne model tijela. Najprije izradite pripremak. Na stranici **Stock** otvorite **DXF profiles** i odaberite **Add DXF profile…**. U aplikaciji za stolno računalo možete i povući jednu datoteku `.dxf` na prozor da biste je uvezli na pripremak aktivnog stezanja. Ispuštanje datoteke bez pripremka odbija se: "make a stock first (Setup > Stock)" (najprije izradite pripremak). Ispuštanje datoteka u pregledniku odbija se; za ovaj postupak koristite aplikaciju za stolno računalo.

Naredbe za automatizaciju `import_dxf` (MCP) i `cam.importDxf(path, { setup, units, join_tol, name })` (skripta) postavljaju ga na gornju stranu pripremka u ishodištu pripremka. Za pripremak u obliku kvadra i cilindrični pripremak to je ishodište središte u ravnini XY. Pripremak koji se pomakne ili kojem se promijeni veličina nosi svoj profil sa sobom.

Svaki redak profila ima **Profile X**, **Profile Y** i **Profile angle (deg)**. Odaberite **Place profile** da primijenite položaj, **Hide profile** ili **Show profile** da promijenite vidljivost ili **Delete profile** da ga uklonite. Na primjer, X 10 mm, Y 5 mm i kut 90 postavljaju crtež 10 mm poprijeko i 5 mm uzduž plohe pripremka, zakrenut za četvrtinu okretaja. Odgovarajuća naredba za automatizaciju je `move_dxf_profile`. Profil ostaje na toj plohi; nema neovisan pomak po osi Z. Uvoz, postavljanje i brisanje mogu se poništiti; skrivanje je stanje prikaza.

Crtež bez mjernih jedinica čeka na **DXF units** i prikazuje svoju širinu i visinu prema oba tumačenja. Odaberite **Millimeters** ili **Inches** prema jedinicama u kojima je crtež zamišljen. **Cancel** ne postavlja ništa; CamCraft nikad ne pogađa jedinice. Automatizacija odbija uvoz dok se jedinice ne navedu. U sažetku uvoza pročitajte koje su DXF stavke preskočene.

Dvije pogreške u crtežu više ne uzrokuju gubitak cijele konture. Ponovljeni vrh polilinije (segment duljine nula) preskače se i u sažetku uvoza broji kao "zero-length polyline segment" (segment polilinije duljine nula), dok se prije zbog toga odbijao cijeli crtež. Linija ili luk čiji krajevi leže unutar tolerancije spajanja odbija se zasebno, uz poruku koja ga imenuje, a njegovi se susjedi spajaju samo ako njihovi vlastiti krajevi leže unutar tolerancije, pa ostatak zatvorene konture zadržava svoju petlju, a veći razmak ostaje otvoren.

**Uređivanje lanaca profila.** Svaki redak DXF ili SVG profila na stranici Stock ima dvije radnje, iste naredbe s mogućnošću poništavanja kao MCP alati. Označite lance, upišite ciljni sloj i odaberite **Move chains to layer**: novi naziv sloja stvara taj sloj. **Split into parts** pretvara profil u po jedan profil za svaki dio. Odbijanje ("DXF profile chains not moved: ..." ili "DXF profile not split: ...") prikazuje se na stranici i ništa ne mijenja: na primjer prazan naziv sloja, nijedan označen lanac ili profil koji se sastoji od jednog dijela.

Uvoz DXF-a razlaže blokove. Svaki INSERT postavlja linije, lukove, kružnice, spline krivulje i elipse svojeg bloka. Postavljanje može pomaknuti, zakrenuti i zrcaliti blok te mu promijeniti mjerilo, a može ga i ponoviti u redovima i stupcima. Ugniježđeni blokovi čitaju se do 8 razina. Nejednaka mjerila, kao i spline krivulje i elipse u svakoj postavljenoj veličini, pretvaraju se u tangentne lukove unutar 1 µm. Blok koji sadrži sam sebe, blok koji nedostaje i prevelik broj kopija odbijaju se uz poruku koja ih imenuje. Oštećena datoteka koja zapis MPOLYGON ili zapis 3D plohe skriva u odjeljku bez geometrije odbija se; ne učitava se bez tog zapisa.

**Podržane operacije:** 2D konturno glodanje, 2D skošenje, Trace i graviranje mogu se generirati iz cijelog profila ili iz odabranih lanaca ili slojeva. Skošenje zahtijeva zatvorene lance. Operacije 2D džep, 2D Adaptive i 2D Offset zahtijevaju odabrane zatvorene lance ili slojeve i ne prihvaćaju cijeli profil kao izvor. Operacije Utor i Trohoidalni utor zahtijevaju jedan odabrani lanac; Wire Contour zahtijeva jedan odabrani zatvoreni lanac. Svaka vrsta zadržava vlastite provjere alata, pripremka i geometrije. Ostale vrste odbijaju generiranje iz profila uz poruku koja ih imenuje. Za ostale granice glodanja pogledajte [DXF profili](@/guide/operations/operations-2d.md#dxf-profiles). 3D operacija zahtijeva model tijela. Visine vrha modela i dna modela nemaju vrijednost za profil; upotrijebite reference na pripremak ili fiksne reference.

**Nekompatibilna promjena datoteke:** profili zahtijevaju format projekta verzije 71 ili novije. Verzija programa koja čita samo verziju 70 ili stariju odbija noviju datoteku, umjesto da otvori stezanje bez njegovih profila. Sačuvajte stariju kopiju ako se trebate vratiti na stariju verziju programa.

## Upisani tekst kao konturni oblici

Konturni tekst stvara zatvorene oblike slova u **TrueType** fontu. Razlikuje se od jednolinijskih poteza koji se koriste za graviranje teksta. Unutarnja petlja slova, kao što je otvor u slovu O, ostaje otvor. Oblici se spremaju u projekt kao profil na gornjoj strani pripremka stezanja; za ponovno otvaranje tog profila font nije potreban.

Još ne postoji dijalog za konturne fontove ni birač fontova u stolnoj aplikaciji. Najprije stvorite pripremak, a zatim pomoću [MCP agenta](@/guide/automate/mcp.md) povezanog s aplikacijom pozovite `insert_outline_text`. Na primjer, argumenti MCP alata u nastavku postavljaju lijevi kraj osnovne linije 10 mm poprijeko i 5 mm uzduž gornje strane pripremka od njezina ishodišta. Zamijenite put do fonta datotekom na računalu na kojem radi CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` je visina velikih slova fonta u mm, od 0.5 do 1000. `angle` zakreće osnovnu liniju suprotno od kazaljke na satu, u stupnjevima, gledano odozgo. `letter_spacing` dodaje razmak u mm između slova. Upotrijebite datoteku `.ttf` ili datoteku `.otf` s TrueType konturama. CFF konture, zbirke fontova, znakovi koji nedostaju, konture koje se križaju ili dodiruju i prazan tekst odbijaju se uz poruku koja ih imenuje. Stezanje mora imati pripremak.

Rezultat se pojavljuje zajedno s ostalima u odjeljku **DXF profiles** na stranici Stock. Pomaknite ga pomoću **Profile X**, **Profile Y**, **Profile angle (deg)** i **Place profile** kako je gore opisano. Umetanje je jedan korak poništavanja. Spremanjem projekta zatvoreni se oblici čuvaju. Gore navedene podržane operacije s profilima i njihove granice vrijede i za konturni tekst, uključujući pravilo o preklapanju uzorkovanih područja za 2D skošenje. Na primjer, 2D konturno glodanje može pratiti konturu slova ili 2D skošenje može skositi njezin zatvoreni rub; nijedna od tih operacija ne tretira konturu kao puni dio niti daje dopuštenje za rezanje dijela koji treba sačuvati. Operacija 2D džep, Adaptive ili Offset čisti odabrane zatvorene lance slova. Unutarnja petlja slova (na primjer u "O") otok je samo ako je i ona odabrana.

## Upisani tekst za graviranje

Tekst upišite na stranici operacije graviranja: pogledajte [Graviranje: upisani tekst](../../operations/operations-2d/#typed-text). Na stranici **Stock**, u skupini profila, **Add text…** otvara isti obrazac. **Insert text** stvara profil čije se stvaranje može poništiti; odaberite ga kao **Source** operacije graviranja. Taj je element sučelja onemogućen dok stezanje nema pripremak, a odbijeni tekst ostaje u obrascu da ga ispravite. Otvaranjem ili pokretanjem drugog projekta briše se nedovršeni tekst.

## Povezani modeli

Uvoz modela iz datoteke u stolnoj aplikaciji bilježi vezu na tu izvornu datoteku. Kad se ta datoteka promijeni, CamCraft je ponovno uvozi uobičajenom naredbom za uvoz. Time se zadržava identitet modela, a ovisne putanje alata postaju zastarjele. Nakon promjene izvora ponovno generirajte i provjerite posao. Prema zadanim postavkama ništa se ne generira niti postprocesira automatski. Uvoz je jedan korak poništavanja. Poništavanjem se zadržava stari model dok se datoteka ponovno ne promijeni. Ako datoteka nedostaje ili se ne može pročitati, model se zadržava, a problem se prijavljuje u statusnoj traci.

Da bi se putanje alata ažurirale bez ijednog klika, uključite **Regenerate toolpaths when a linked model changes** na stranici **Tools and import** u **Settings**. Prema zadanim postavkama ta je opcija isključena. Kad je uključena, CamCraft čeka dok se datoteka otprilike jednu sekundu ne mijenja, ponovno je uvozi, a zatim regenerira operacije koje su zbog promjene dobile stanje Stale, kao što to čini **Regenerate all stale**. Operacija koja je bila u stanju Stale prije promjene ostavlja se vama. Operacija koja se ne može regenerirati zadržava staru putanju alata, ostaje u stanju Stale i navodi se u statusnoj traci. Ništa se ne postprocesira niti sprema. Regeneriranje je zaseban korak poništavanja nakon uvoza. Ako se datoteka promijeni dok traje regeneriranje, CamCraft ga pušta da završi, a zatim uvozi datoteku i ponovno regenerira.

Model iz SolidCraft datoteke `.sc` zadržava svoje odabire pri takvom ponovnom uvozu gdje god može. Odabir plohe ili zakrpe prati plohu s istim SolidCraft nazivom, a odabir lanca bridova prati lanac koji se sa svake strane proteže između istih imenovanih ploha. Odabir se prenosi samo kad nazivi ne ostavljaju nikakvu dvojbu. Odabir koji se ne može prenijeti ostaje kakav je bio, izvještaj o ponovnom uvozu imenuje ga (brid, na primjer, kao `edge 'F2:bottom | F2:side:a'`), operacija se prikazuje kao da je treba pregledati, a generiranje i dalje odbija izgubljeni odabir uz poruku koja ga imenuje.

**Save As** u drugu mapu zadržava svaku relativnu vezu na istoj datoteci. Prije spremanja CamCraft svaku relativnu vezu ponovno zapisuje relativno u odnosu na novu mapu (`parts/x.stl` spremljeno iz `old/` u `new/` postaje `../old/parts/x.stl`), kao jedan korak poništavanja koji ulazi u povijest samo ako spremanje uspije. Neuspjelo spremanje vraća prijašnje veze. Apsolutne veze i spremanje u istu mapu ostaju bez promjena, a isto vrijedi i za prvo spremanje projekta koji nikad nije bio spremljen. Veza koja se ne može zapisati relativno (datoteka na drugom pogonu ili mapa koja se ne može pročitati) postaje apsolutni put. Prozor, skripta `cam.save` i MCP `save_project` svi to rade, a statusna traka javlja koliko je veza ponovno zapisano.

Da biste zaustavili ažuriranja, kliknite model u pregledniku desnom tipkom miša i odaberite **Unlink from**, iza čega slijedi naziv njegove datoteke. Poništavanje vraća vezu. MCP `set_model_link` može povezati s drugim putem ili ukloniti vezu. Premještena izvorna datoteka treba novu vezu; u prozoru još nema elementa sučelja Link to file. Pogledajte [otvaranje datoteke iz naredbenog retka](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Nultočka obratka

Svako stezanje ima jedan {{ <icon name="tree-wcs" /> }} koordinatni sustav obratka. G54 do G59 samo su oznaka koju postprocesor zapisuje za njega. Visine koje se mjere od nultočke obratka čitaju nultočku tog stezanja.

Na stranici WCS opcija **Pick markers in viewport** prihvaća markere kvadra, uglove izratka i središta kružnih bridova. Kad se točke preklapaju, prednost ima marker kvadra. Klik na ugao izratka postavlja ishodište na to mjesto; kružni brid daje svoje središte.

Pri stezanju za glodanje stranica WCS onemogućuje **Tilt about X (roll)**, **Tilt about Y (pitch)** i gumbe **Turn X+**, **Turn X-**, **Turn Y+** i **Turn Y-**, jer se pri glodanju reže uzduž osi Z stroja, a generiranje odbija nultočku obratka nagnutu u odnosu na os Z. Napomena upućuje na **Part alignment** na stranici Setup, koji umjesto toga zakreće izradak. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** i **Level** ostaju aktivni. **Set origin** u podnožju stranice, pokraj **Close**, primjenjuje upisano ishodište. Na tokarilici polja za nagib i svih šest gumba za zakretanje ostaju aktivni. Ako je postojeća nultočka obratka za glodanje već nagnuta, stranica upozorava da će je generiranje odbiti: kliknite **Level**, a zatim zakrenite izradak pomoću Part alignment.

Kontrole za poravnavanje u stezanju mogu poravnati dio prema plohama, osima, trima točkama ili stijenki valjka. Za valjak odaberite **Pick wall**, označite njegovu zakrivljenu stijenku, odaberite ciljnu os i po želji kut ili obrtanje, a zatim odaberite **Apply cylinder**. Naredba **Place origin** može koristiti kvadar pripremka, kvadar modela ili odabrani vrh, a pritom zadržava rotaciju WCS-a. Te se promjene mogu poništiti. MCP nudi iste naredbe za valjak i ishodište.

Kada je neka os nultočke obratka obrnuta, stranica WCS prikazuje odbijanje postprocesora za to obrtanje ako ga postprocesor odbija. Stranica navodi da je program zrcaljen samo kada postprocesor dopušta to obrtanje. Ako nijedna os nije obrnuta, stranica ne prikazuje napomenu o obrtanju.

Operacije čeonog glodanja, konturnog glodanja, obrade džepa (džep) i 2D Adaptive mogu generirati putanje za odabrane značajke u poravnatom stezanju za glodanje. Operacije **3D Pocket**, **3D Adaptive** i **3D Finish** također ondje rade, uključujući kontrole područja i odabrane granice obrade u koordinatnom sustavu stezanja. Dodatne kontrole područja na 2D vrstama, nagib u kombinaciji s odabirima i neprovjerene vrste operacija i dalje se odbijaju uz navođenje naziva. Svaki odabir zadržite uz stezanje za koje je namijenjen; promjenom poravnanja zahvaćene putanje alata postaju zastarjele.

<a id="carrying-stock-to-the-next-setup"></a>

## Prijenos pripremka u sljedeće stezanje

Naredba **New setup** s uključenom opcijom **Carry stock and WCS over** započinje novo stezanje s kopijom pripremka i položaja nultočke obratka iz aktivnog stezanja; premjestite kopiju tako da opiše kako je dio ponovno stegnut.

Kopija se izrađuje samo jednom. Ako se pripremak prvog stezanja kasnije poveća, a novo stezanje i dalje koristi vlastitu, neuređenu kopiju, postprocesiranje se zadržava: poruka navodi oba stezanja i koliko veći pripremak strši izvan kopije. Ponovno postavite pripremak novog stezanja ili mu dopustite da preuzme ono što prethodno stezanje ostavi za sobom. Kopija kopije uspoređuje se s prvim pripremkom iz kojeg potječe. Pripremak koji sami postavite ne uspoređuje se.

Na stranici Settings bilo kojeg stezanja nakon prvog izvor pripremka može umjesto toga biti ono što prethodno stezanje ostavi za sobom. Verifikacija, obrada ostataka materijala i provjere naprava tog stezanja tada vide materijal koji je ostavilo ranije stezanje, a ne sirovi pripremak. CamCraft odbija taj izbor uz navođenje naziva kada ne može provjeriti prijenos, na primjer između stezanja na različitim strojevima.

Bočno stezanje može prenijeti raniji pripremak kroz bilo koji zakret oko osi X, Y ili Z, ne samo kroz zakret za četvrtinu kruga (90 stupnjeva): prenose se i nagib nagibnog okretnog stola od 30 stupnjeva te kosi zakret. I dalje se, uz navođenje naziva, odbija prijenos između stezanja na različitim strojevima, zakret koji zrcali dio, prijenos na stroju koji nije glodalica i nagnuti zakret na pripremku koji se vodi u mehanizmu field. Kod bočnog prijenosa stupčana simulacija zadržava konzervativnu ovojnicu: može zadržati višak materijala, ali nikada ne uklanja materijal samo zato što je stezanje zakrenuto. Pročitajte napomenu o prijenosu u izvještaju o verifikaciji.

Kada je povijest rezova prevelika za točno očitavanje (broj stupaca pomnožen s brojem rezova veći je od deset milijuna), kao nakon grube obrade cijelog modela, bočno se stezanje prenosi kao ovojnica stupaca i ne odbija se. Ovojnica nikada nije manja od tijela i na zakrenutoj je plohi najviše jednu ćeliju veća, a rezovi nakon zakreta upisuju se u stupce. Sljedeće se stezanje više ne ocjenjuje prema sirovom bloku, pa njegove provjere držača alata i drške ne označavaju neobrađeni materijal kao dio. Svako drugo odbijanje točnog očitavanja, na primjer zbog geometrije s nekonačnim vrijednostima, i dalje se javlja uz navođenje naziva.

Kvadrasti pripremak koji čuva svoju povijest rezova zadržava kroz bočni zakret, bio on za četvrtinu kruga ili ne, i obrađene stijenke i udubljenja, a ne samo visine stupaca. Prijenos čuva geometriju prostora koji je alat prebrisao i očitava zasebne intervale materijala duž novih stupaca, a kasniji rezovi, odrezivanja pripremka i daljnji zakreti zadržavaju ih. Provjere naprava koriste te intervale, pa naprava može dodirivati završno obrađenu stijenku ili sjediti u udubljenju bez lažnog sudara. Kasniji rez kroz dio i dalje se otkriva.

Ocjena zadržava neželjeno zarezivanje u dio napravljeno prije zakreta, čak i ako ga ta ovojnica skriva u novom pogledu. Prije nego što zadrži neželjena zarezivanja, uvažava deklarirana skošenja, skidanja srha i oznake stezanja koje se napušta, uključujući slučaj kada sljedeće stezanje počinje s novim blokom. Rez dublji od deklarirane završne obrade ostaje neželjeno zarezivanje; kasnije ga stezanje ne može izbrisati.

## Samo sirovi pripremak

Pripremak izrađen iz modela može biti odljevak ili sirovac koji je već pri dolasku mjestimice ispod dijela. Uključite **The source model is raw stock only (not judged as the part)** na stranici Stock kada je izvorni model taj sirovac, a gotovi dio ima vlastiti model. Provjera neželjenog zarezivanja u postprocesoru tada ne ocjenjuje izvorni model kao dio. Operacija koja obrađuje izvorni model ponovno ga ocjenjuje. CamCraft navodi naziv kada oznaka više ne odgovara svom modelu.

Kada je oznaka uključena, pripremak koji je na svojim ulaznim visinama već ispod dijela i dalje zadržava postprocesiranje kao neželjeno zarezivanje. Da biste prihvatili taj pripremak za trenutačnu sesiju, potvrdite naslijeđene manjkove: postprocesor tada uspoređuje pripremak koji prima s pripremkom koji ostavlja program, na istoj simulacijskoj mreži, i u napomeni navodi broj ćelija koje ostaju na svojim ulaznim visinama, najveću dubinu i njezino mjesto. Novi ili dublji manjak i dalje zadržava postprocesiranje. Potvrda je dostupna putem MCP-a: `set_raw_stock_only` s parametrom `report_inherited_deficits`. Vrijedi samo za tu sesiju; otvaranje projekta poništava je, a oznaku zadržava.

Potvrda ima usko područje primjene. Nepromijenjene manjkove prijavljuje samo za jedno uspravno stezanje na mehanizmu pripremka sa stupcima. Ne uklanja ih u ovim slučajevima:

- obilazak pripremka obuhvaća više od jednog stezanja;
- planirana operacija koristi glodalo za podrez;
- program sadrži plamenik: plamenik uklanja materijal koji stupčani pripremak nikada ne vidi;
- dodirna sonda radi u drugom stezanju.

Program za žicu nikada ne čita tu napomenu. Simulacija pripremka u svakom slučaju odbija rez žicom i navodi zakone za žicu, jer se on provjerava prema zakonima za žicu (verifikacija).

Program koji sadrži samo dodirne sonde ili plamenike ne reže ništa, pa njegove operacije ne ocjenjuju nikakav pripremak. Obilazak pripremka ocjenjuje taj program, a postprocesor ga odbija uz navođenje naziva kada obilazak ne može prenijeti njegov pripremak kroz stezanja.

Izvan tog područja primjene i dalje vrijedi potpuna provjera neželjenog zarezivanja.

## Vođeno postavljanje: novo stezanje

Na stranici **Setups** (**Setup > Setups**) kliknite **Guided setup…** da biste otvorili prozor **Vođeno postavljanje: novo stezanje**. On vas vodi kroz četiri koraka (ili dva kada je opcija **Set stock and WCS now** isključena) te stvara i aktivira novo stezanje u jednom koraku koji se može poništiti:

1. **Machine**: odaberite **Machine** i **Post processor** za ovo stezanje, bez promjene stroja dokumenta ili bilo kojeg drugog stezanja. Popis **Post processor** sadrži postprocesore koji podržavaju odabrani stroj, a počinje vlastitim postprocesorom iz datoteke s opisom stroja (kada je to ugrađeni postprocesor koji podržava taj stroj i razlikuje se od postprocesora dokumenta). Isključite opciju **Set stock and WCS now** (zadano uključena) da biste preskočili stranice Stock i Work origin: stezanje tada koristi zadane vrijednosti, a ranije upisani blok ili ishodište ne primjenjuju se.
2. **Stock**: uključite **Replace stock with a block** (prvo stezanje) ili **Define a block** (kasnije stezanje) da biste postavili blok poravnat s osima pomoću **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** i **Bottom Z**.
3. **Work origin**: uključite **Place the origin at XYZ** da biste postavili **Origin X**, **Origin Y** i **Origin Z** uz zadržavanje postojeće orijentacije ishodišta (za odabir u grafičkom prikazu ili promjene orijentacije koristite uobičajeni uređivač).
4. **Review**: provjerava sažetak stezanja prije naredbe **Finish**. Kada stvarate prvo stezanje, a postoje nedodijeljene operacije, za nastavak uključite **I understand these changes affect unassigned operations**.

Prozor vodiča zadržava stalnu visinu glavnog dijela i područja statusa, tako da **Back**, **Next**, **Finish** i **Cancel** ostaju u jednom retku. Svaki razlog zbog kojeg ne možete nastaviti prikazuje se kao obični savjet, a ne kao pogreška, a **Next** i **Finish** primarni su gumbi. Vodič MCP alata ostavlja postprocesor nepostavljenim.

<a id="machines"></a>

## Strojevi

Gumb radnog prostora u grupi Setup postavlja ugrađeni stroj za glodanje, tokarenje, tokarsko-glodačku obradu, rezanje plazmom, elektroerozijsku obradu žicom (Wire EDM), elektroerozijsko upuštanje (Sinker EDM) ili lasersko rezanje, a vrpca prikazuje samo operacije koje taj stroj može izvoditi. Tokarsko-glodačka obrada znači tokarilicu s pogonjenim alatima, a ne tokarenje na glodalici: pogledajte [Tokarsko-glodačka obrada](@/guide/check-and-post/machines.md#mill-turn). CamCraft isporučuje i datoteke s opisom stroja za nekoliko glodalica Tormach. Prozor **Machines**, koji se otvara iz čvora Machine nekog stezanja u pregledniku Browser, služi za odabir i uređivanje stroja. Njegova stranica **Library** pregledava, provjerava i uređuje datoteke s opisom stroja `.mch`. Pogledajte [Vrste strojeva](@/guide/check-and-post/machines.md) da biste saznali što svaka vrsta dopušta.

Prozor **Machines** ima dvije stranice: **This setup** i **Library**. Otvara se na stranici **This setup**. Stranica Library ima okvir za pretraživanje i gumbe izvora **All**, **Shipped**, **My machines**, **In project** i **Favourites**. Tablica ispod njih ima po jednu skupinu za svaku vrstu stroja: glodalica, tokarilica, tokarsko-glodački centar, plazma, rezanje vodenim mlazom, laser, erodiranje žicom i erodiranje upuštanjem. **My machines** navodi datoteke s opisom stroja koje ste dodali. Datoteka s opisom stroja koju dodate (nova, kopirana, uvezena) dobiva zvjezdicu, a tu zvjezdicu možete ukloniti. **Favourites** navodi strojeve sa zvjezdicom; stranica se otvara na tom izvoru kada neki stroj ima zvjezdicu, a inače na **All**. Stroj koji stezanje koristi ostaje na popisu kod svakog gumba. Pretraživanje ili gumb izvora otvara svaku skupinu u kojoj ima pogodaka. Kartica s pojedinostima prikazuje svojstva odabranog stroja. **New...** u podnožju navodi vrste i započinje novu datoteku s opisom stroja te vrste. Podnožje ostaje vidljivo dok se pomičete po tablici ili kartici.

Jedan klik odabire stroj radi pregleda i ne mijenja stezanje. Popis **Use for** na vrhu stranice navodi aktivno stezanje, a na gumbu u podnožju piše **Use for <setup>** s tim nazivom. Kliknite gumb ili dvaput kliknite valjani redak u tablici čiji stroj nije postavljen kako biste odabrani stroj dodijelili aktivnom stezanju u jednom koraku poništavanja (Ctrl+Z ili Cmd+Z vraća prethodni stroj). Prozor može prikazivati stezanje koje nije aktivno. Tada na stranici Library piše `<setup> is not the active setup`, a gumb i dvoklik i dalje zapisuju stroj aktivnog stezanja. Ako je odabrani stroj već postavljen, gumb je onemogućen, a `Cannot assign:` to navodi. Stroj koji ne prođe provjeru valjanosti prikazuje `Cannot assign - fails validation`; razlozi njegova odbijanja navedeni su kao redci u Issues.

Popis strojeva, popis držača alata u prozoru biblioteke alata, popisi materijala u recima parametara rezanja te popisi izvornih alata i držača alata u vodiču za alate imaju tekstno polje na vrhu otvorenog popisa. Tipkanje filtrira stavke (ne razlikuje velika i mala slova, traži bilo koji dio naziva); tipke sa strelicama pomiču odabir, Enter odabire, a Escape zatvara popis i zadržava staru vrijednost.

Datoteka s opisom stroja navodi podatke kao što su hod osi, raspon broja okretaja vretena i podrška za kruto urezivanje navoja. Prije postprocesiranja CamCraft provjerava program prema podacima koje navodi postavljeni stroj. Datoteka s opisom stroja nije jamstvo da je na stvarnom stroju sigurno pokrenuti program: provjerite njezine brojeve prema priručniku svojeg stroja.

## Stezanja na različitim strojevima

Stezanja mogu biti na različitim strojevima ili postprocesorima. Svaka takva skupina generira se na vlastitom stroju, a Post zapisuje po jednu NC datoteku za svaki stroj i postprocesor, od kojih se svaka provjerava prema vlastitom stroju.

<a id="setup-sheets"></a>

## Planovi stezanja

Stranica Setups navodi alate svakog stezanja redoslijedom izmjene, s duljinama rezanja i brzog hoda te procijenjenim vremenom. **Export setup sheets…** zapisuje po jednu tekstnu stranicu za svako stezanje. Postprocesiranje ih ne zapisuje.

Svaka generirana operacija prikazuje i vlastito procijenjeno vrijeme: u svojem retku u Browseru ("est 2:06"), na statusnoj traci svoje stranice Properties i u svojem retku ispod svojeg alata na popisu Tool list, s odvojenim vremenom rezanja i brzog hoda (vrijeme rezanja uključuje vremena čekanja u ciklusima). Zastarjela, neuspjela, blokirana ili nikad generirana operacija ne prikazuje vrijeme ("stale" ili "-"), nikad 0. Svaki redak alata na popisu Tool list zbroj je njegovih operacija uvećan za 20 s za svako umetanje alata, što je prikazano u zasebnom retku "tool change". Dok je operacija zastarjela, njezina stara putanja alata i dalje se računa u retku alata, pa zbroj redaka operacija ne odgovara tom retku dok je ponovno ne generirate. Preko MCP-a `get_job` daje za svaku ažurnu operaciju `est_s`, `est_cut_s` i `est_rapid_s` u sekundama.

Ispod retka operacije s uključenom opcijom **Entry positions (pre-drilled)** plan stezanja upućuje operatera da najprije izbuši ulazne rupe. Kada je putanja alata ažurna i spušta se niz izbušene rupe, plan navodi svaki ulaz: njegov položaj, najniži Z poniranja na tom mjestu, promjer svrdla te naziv i alat operacije Drill. Ako se putanja alata ne spušta ni niz jednu izbušenu rupu (na primjer, svrdlo je preusko), plan to navodi, kao i da ulaz alata zadan u operaciji ostaje na snazi. Ako putanja alata nije ažurna, plan navodi da položaji ulaza nisu poznati: generirajte operaciju. Ti su položaji mjesta na kojima se ravno spuštanje posmakom u toj operaciji poklapa, unutar 0.001 mm, sa spuštanjem neke ranije operacije Drill u istom stezanju. Operacija bez te opcije ne ispisuje ništa.

Za jedinicu i nultočku koje koristi pojedini broj pogledajte [Jedinice i koordinate](@/guide/reference/units-and-coordinates.md).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
