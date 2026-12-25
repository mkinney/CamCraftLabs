+++
title = "Postavke"
description = "Pripremak, nulte tačke radnog predmeta, mašine, postprocesori i stezne naprave, za svaku postavku."
weight = 1
aliases = ["guide/setups/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Postavka sadrži pripremak, nultu tačku radnog predmeta, mašinu, postprocesor, stezne naprave i alate za jedno stezanje. **Create first setup** (Setup > Setups) pretvara pripremak i nultu tačku radnog predmeta dokumenta u izričitu postavku. **New setup** dodaje još jednu. Prazna postavka bez naslijeđene mašine koristi mašinu označenu sa **Set as default** u Machines Library. Neuspjele i potisnute operacije se računaju. **Issues** objašnjava preskočene ili odbijene zadane vrijednosti dok je postavka u otvorenom projektu i nema mašinu.

## Postavka u pregledniku

Svaka postavka prikazuje se u pregledniku. Kliknite na vlastiti red postavke {{ <icon name="tree-setup" /> }} da otvorite njenu stranicu **Settings**: je li to aktivna postavka, odakle dolazi njen pripremak, kako je dio poravnat i oznaka koordinatnog sistema obratka (WCS) koju zapisuje postprocesor. Ispod nje su redovi postavke:

- {{ <icon name="tree-wcs" /> }} **WCS:** nulta tačka radnog predmeta postavke.
- {{ <icon name="tree-stock" /> }} **Stock:** pripremak postavke.
- {{ <icon name="tree-op-group" /> }} **Operations:** operacije postavke.
- {{ <icon name="tree-machine" /> }} **Machine:** mašina postavke. Ona može pratiti mašinu dokumenta ili imati vlastitu. **Load machine (.mch)** učitava datoteku s opisom mašine. U pregledniku, datoteka mašine ili postprocesora koju učitate traje tokom sesije i u listama je označena sa **(this session)**. Učitavanje datoteke čiji je naziv mašine već zauzet, a tekst joj je drugačiji, odbija se i original ostaje dostupan. Pojedinačna datoteka mašine ili postprocesora veća od 32 MiB odbija se prije nego što je preglednik pročita. Na mašini koja okreće obradak na obrtnoj osi ova stranica navodi i koordinatni početak WCS-a postavke mjeren od pivota obrtne ose, koji je potreban postprocesoru: pogledajte [Zakretanje pri indeksiranju](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** postprocesor s kojim postavka zapisuje izlaz: ugrađeni postprocesor ili **Load post (.cps)** za vlastitu skriptu.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** škripci, stege i druge stezne naprave za stezanje obratka, uvezene ili postavljene iz biblioteke steznih naprava. Pogledajte [Stezanje obratka i stezne naprave](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** alati koje koriste operacije ove postavke, po redoslijedu izmjene.

![Pregled CamCraft postavke koji prikazuje stablo preglednika, dio, konturu pripremka, nultu tačku radnog predmeta i generisane 2D putanje alata](../../../images/guide/setup-overview.png)

## Grupe u pregledniku

Modeli se u pregledniku mogu organizovati u trajne **grupe modela**. Grupa ima stabilan ključ (`ModelGroup1`, `ModelGroup2`, ...) koji se nikada ne mijenja i prikazani naziv koji možete preimenovati. Model pripada najviše jednoj grupi, a grupa ne sadrži geometriju: ona nikada nije izvor operacije i ne mijenja pripremak, simulaciju niti postprocesirani izlaz.

Kliknite desnim tasterom na model i pod **Group** odaberite **Add to group…** (nudi **New model group…** i postojeće grupe), **Move to group…** ili **Remove from group**. Kliknite desnim tasterom na red grupe za **Rename**, **Add models…**, **Hide group** ili **Show group** i **Delete group (keep models)**. Red grupe otvara stranicu Model Group; on odabire grupu, a ne njene članove. Strelica za proširivanje u redu prikazuje ili skriva članove. **Hide group** skriva članove u prikazu povrh vlastitog oka svakog modela, pa model koji ste sakrili ostaje skriven kada se grupa ponovo prikaže. Brisanjem grupe njeni modeli ostaju, a poništavanje brisanja modela vraća ga na njegovo mjesto u grupi.

Grupe se čuvaju u datoteci projekta, a datoteka bez grupa ostaje nepromijenjena. MCP alati `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` i `remove_model_from_group` rade isto što i preglednik, svaki kao jedan korak za poništavanje. Transformacije grupa, kopije, nizovi i ugniježđene grupe nisu dio ovog izdanja.

<a id="place-a-dxf-profile"></a>

## Postavljanje DXF profila

DXF crtež je profil na pripremku jedne postavke, a ne solid model. Prvo kreirajte pripremak. Na stranici **Stock** otvorite **DXF profiles** i odaberite **Add DXF profile…**. U desktop aplikaciji možete i prevući jednu `.dxf` datoteku na prozor da je uvezete na pripremak aktivne postavke. Prevlačenje bez pripremka se odbija: "make a stock first (Setup > Stock)" (prvo napravite pripremak). Prevlačenje u pregledniku se odbija; za ovaj postupak koristite desktop aplikaciju.

Komande za automatizaciju `import_dxf` (MCP) i `cam.importDxf(path, { setup, units, join_tol, name })` (skripta) postavljaju ga na gornju stranu pripremka u koordinatnom početku pripremka. Za pripremak u obliku kvadra i cilindra taj koordinatni početak je XY središte. Pripremak kojem se promijeni položaj ili veličina nosi svoj profil sa sobom.

Svaki red profila ima **Profile X**, **Profile Y** i **Profile angle (deg)**. Odaberite **Place profile** da primijenite položaj, **Hide profile** ili **Show profile** da promijenite vidljivost ili **Delete profile** da ga uklonite. Na primjer, X 10 mm, Y 5 mm i ugao 90 postavljaju crtež 10 mm poprijeko i 5 mm uzduž po licu pripremka, zakrenut za četvrtinu okreta. Odgovarajuća komanda za automatizaciju je `move_dxf_profile`. Profil ostaje na tom licu; nema nezavisno pomjeranje po Z. Uvoz, postavljanje i brisanje mogu se poništiti; skrivanje je stanje prikaza.

Crtež bez jedinica čeka kod **DXF units**, gdje se prikazuju njegova širina i visina u oba tumačenja. Odaberite **Millimeters** ili **Inches** prema jedinicama u kojima je crtež zamišljen. **Cancel** ne postavlja ništa; CamCraft nikada ne pogađa jedinice. Automatizacija odbija uvoz dok se jedinice ne navedu. U sažetku uvoza pročitajte koje su DXF stavke preskočene.

Dvije greške u crtežu više ne uzrokuju gubitak cijele konture. Ponovljeni vrh polilinije (segment dužine nula) preskače se i broji u sažetku uvoza kao "zero-length polyline segment", dok je ranije zbog njega crtež bio odbijen. Linija ili luk čiji krajevi leže unutar tolerancije spajanja odbija se zasebno, uz poruku koja imenuje taj element, a njegovi susjedi spajaju se samo tamo gdje njihovi vlastiti krajevi leže unutar tolerancije, tako da ostatak zatvorene konture zadržava svoju petlju, a veći razmak ostaje otvoren.

**Uređivanje lanaca profila.** Svaki red DXF ili SVG profila na stranici Stock ima dvije radnje, iste poništive naredbe kao i MCP alati. Označite lance, upišite ciljni sloj i odaberite **Move chains to layer**: novo ime sloja stvara taj sloj. **Split into parts** pretvara profil u po jedan profil za svaki dio. Odbijanje ("DXF profile chains not moved: ..." ili "DXF profile not split: ...") prikazuje se na stranici i ništa ne mijenja: na primjer, prazno ime sloja, nijedan označen lanac ili profil od jednog dijela.

Uvoz DXF-a razlaže blokove. Svaki INSERT postavlja linije, lukove, kružnice, splajnove i elipse svog bloka. Postavljanje može pomjeriti, okrenuti, skalirati i zrcaliti blok te ga može ponoviti u redovima i kolonama. Ugniježđeni blokovi čitaju se do 8 nivoa. Nejednaka mjerila, kao i splajnovi i elipse u svakoj postavljenoj veličini, pretvaraju se u tangentne lukove s odstupanjem unutar 1 µm. Blok koji sadrži samog sebe, blok koji nedostaje i previše kopija odbijaju se uz poruku koja ih imenuje. Oštećena datoteka koja skriva zapis MPOLYGON ili zapis 3D površine u sekciji bez geometrije odbija se, a ne čita se bez tog zapisa.

**Podržane operacije:** 2D Contour, 2D Chamfer, Trace i operacija graviranja Engrave mogu generisati putanje iz cijelog profila ili iz odabranih lanaca ili slojeva. Chamfer zahtijeva zatvorene lance. Operacija džepa 2D Pocket te operacije 2D Adaptive i 2D Offset zahtijevaju odabrane zatvorene lance ili slojeve i odbijaju cijeli profil kao izvor. Operacije kanala Slot i trohoidnog kanala Trochoidal slot zahtijevaju jedan odabrani lanac; Wire Contour zahtijeva jedan odabrani zatvoreni lanac. Svaka vrsta zadržava vlastite provjere alata, pripremka i geometrije. Ostale vrste odbijaju generisanje iz profila uz poruku koja ih imenuje. Za preostala ograničenja glodanja pogledajte [DXF profili](@/guide/operations/operations-2d.md#dxf-profiles). 3D operacija zahtijeva solid model. Visine vrha i dna modela nemaju vrijednost za profil; koristite reference na pripremak ili fiksne reference.

**Nekompatibilna promjena datoteke:** profili zahtijevaju verziju formata projekta 71 ili noviju. Verzija programa koja čita samo verziju 70 ili stariju odbija noviju datoteku umjesto da otvori postavku bez njenih profila. Sačuvajte stariju kopiju ako se budete trebali vratiti na stariju verziju programa.

## Uneseni tekst kao konturni oblici

Konturni tekst pravi zatvorene oblike slova u **TrueType** fontu. Razlikuje se od jednolinijskih poteza koji se koriste za graviranje teksta. Unutrašnja petlja slova, kao što je otvor u slovu O, ostaje otvor. Oblici se spremaju u projekat kao profil na gornjoj površini pripremka postavke; font nije potreban za ponovno otvaranje tog profila.

Još ne postoji dijalog za konturne fontove niti birač fontova u desktop aplikaciji. Prvo napravite pripremak, a zatim pomoću [MCP agenta](@/guide/automate/mcp.md) povezanog s aplikacijom pozovite `insert_outline_text`. Na primjer, argumenti alata navedeni u nastavku postavljaju lijevi kraj osnovne linije teksta 10 mm poprijeko i 5 mm uzduž gornje površine pripremka od njegovog koordinatnog početka. Zamijenite putanju do fonta datotekom na računaru na kojem radi CamCraft:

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

`height` je visina velikih slova fonta u mm, od 0.5 do 1000. `angle` okreće osnovnu liniju suprotno od kazaljke na satu, u stepenima, gledano odozgo. `letter_spacing` dodaje razmak u mm između slova. Koristite datoteku `.ttf` ili datoteku `.otf` s TrueType konturama. CFF konture, kolekcije fontova, znakovi koji nedostaju, konture koje se sijeku ili dodiruju i prazan tekst odbijaju se uz poruku koja ih imenuje. Postavka mora imati pripremak.

Rezultat se pojavljuje uz ostale **DXF profiles** na stranici Stock. Koristite **Profile X**, **Profile Y**, **Profile angle (deg)** i **Place profile** da ga pomjerite kako je gore opisano. Umetanje je jedan korak za poništavanje. Spremanjem projekta čuvaju se zatvoreni oblici. Gore navedene podržane operacije s profilima i njihova ograničenja vrijede i za konturni tekst, uključujući pravilo o preklapanju uzorkovanih područja za 2D Chamfer. Na primjer, 2D Contour može pratiti konturu slova ili 2D Chamfer može oboriti njen zatvoreni rub; nijedna od tih operacija ne tretira konturu kao solid dio niti daje dozvolu za rez u dijelu koji se zadržava. Operacija džepa 2D Pocket, Adaptive ili Offset čisti odabrane zatvorene lance slova. Unutrašnja petlja slova (na primjer u "O") je ostrvo samo ako je i ona odabrana.

## Uneseni tekst za graviranje

Upišite tekst na stranici operacije graviranja Engrave: pogledajte [Graviranje: uneseni tekst](../../operations/operations-2d/#typed-text). Na stranici **Stock**, u grupi profila, **Add text…** otvara isti obrazac. **Insert text** pravi profil čije se stvaranje može poništiti; odaberite ga kao **Source** operacije graviranja Engrave. Kontrola je isključena dok postavka nema pripremak, a odbijeni tekst ostaje u obrascu da ga ispravite. Otvaranjem ili pokretanjem drugog projekta briše se nacrt teksta.

## Povezani modeli

Uvoz modela iz datoteke u desktop aplikaciji bilježi vezu na tu izvornu datoteku. Kada se ta datoteka promijeni, CamCraft je ponovo uvozi putem uobičajene naredbe za uvoz. Time se zadržava identitet modela, a zavisne putanje alata postaju zastarjele. Nakon promjene izvora ponovo generišite i provjerite skup stezanja i operacija za dio. Prema zadanim postavkama ništa se automatski ne generiše niti obrađuje postprocesorom. Uvoz je jedan korak za poništavanje. Poništavanje zadržava stari model dok se datoteka ponovo ne promijeni. Ako datoteka nedostaje ili se ne može pročitati, model se zadržava, a problem se prijavljuje na statusnoj liniji.

Da bi putanje alata pratile promjene bez klika, uključite **Regenerate toolpaths when a linked model changes** na stranici **Tools and import** u **Settings**. Prema zadanim postavkama ta opcija je isključena. Kada je uključena, CamCraft čeka da se datoteka ne mijenja otprilike jednu sekundu, ponovo je uvozi, a zatim regeneriše operacije koje su zbog promjene postale Stale, kao što to radi **Regenerate all stale**. Operacija koja je bila Stale prije promjene ostavlja se vama. Operacija koja se ne može regenerisati zadržava staru putanju alata, ostaje Stale i navodi se po imenu na statusnoj liniji. Ništa se ne obrađuje postprocesorom niti sprema. Regeneracija je zaseban korak za poništavanje nakon uvoza. Ako se datoteka promijeni dok regeneracija traje, CamCraft pušta da se ona dovrši, a zatim uvozi datoteku i ponovo regeneriše.

Model iz SolidCraft `.sc` datoteke zadržava svoje odabire pri takvom ponovnom uvozu gdje je to moguće. Odabir lica ili zakrpe prati lice s istim SolidCraft imenom, a odabir lanca ivica prati lanac koji se proteže između istih imenovanih lica sa svake strane. Odabir prati model samo kada imena ne ostavljaju nikakvu sumnju. Odabir koji ne može pratiti model ostaje kakav je bio, izvještaj o ponovnom uvozu ga imenuje (ivicu, na primjer, kao `edge 'F2:bottom | F2:side:a'`), operacija se prikazuje kao da zahtijeva pregled, a generisanje i dalje odbija izgubljeni odabir uz poruku koja ga imenuje.

**Save As** u drugi folder zadržava svaku relativnu vezu na istoj datoteci. Prije spremanja CamCraft ponovo zapisuje svaku relativnu vezu u odnosu na novi folder (`parts/x.stl` spremljen iz `old/` u `new/` postaje `../old/parts/x.stl`), kao jedan korak za poništavanje koji ulazi u historiju samo ako spremanje uspije. Neuspjelo spremanje vraća prethodne veze. Apsolutne veze i spremanje u isti folder ne dovode do promjena, kao ni prvo spremanje projekta koji nikada nije bio spremljen. Veza koja se ne može zapisati kao relativna (datoteka na drugom disku ili folder koji se ne može pročitati) postaje apsolutna putanja. Prozor, skripta `cam.save` i MCP `save_project` svi to rade, a statusna linija navodi koliko je veza ponovo zapisano.

Da biste zaustavili ažuriranja, kliknite desnom tipkom miša na model u pregledniku i odaberite **Unlink from**, iza čega slijedi ime njegove datoteke. Poništavanje vraća vezu. MCP `set_model_link` može povezati s drugom putanjom ili ukloniti vezu. Premještena izvorna datoteka zahtijeva novu vezu; u prozoru još nema kontrole Link to file. Pogledajte [otvaranje datoteke iz komandne linije](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Nulta tačka radnog predmeta

Svaka postavka ima jedan {{ <icon name="tree-wcs" /> }} radni koordinatni sistem. G54 do G59 samo je oznaka koju postprocesor za njega zapisuje. Visine koje se mjere od nulte tačke radnog predmeta čitaju nultu tačku radnog predmeta te postavke.

Na stranici koordinatnog sistema obratka (WCS), **Pick markers in viewport** prihvata markere kvadra, uglove dijela i centre kružnih ivica. Marker kvadra ima prednost kada se tačke preklapaju. Klik na ugao dijela postavlja koordinatni početak na to mjesto; kružna ivica daje svoj centar.

Na postavci za glodanje stranica koordinatnog sistema obratka (WCS) onemogućava **Tilt about X (roll)**, **Tilt about Y (pitch)** i dugmad **Turn X+**, **Turn X-**, **Turn Y+** i **Turn Y-**, jer se pri glodanju rez izvodi duž Z ose mašine, a generisanje odbija nultu tačku radnog predmeta koja je nagnuta u odnosu na Z osu. Napomena upućuje na **Part alignment** na stranici Setup, koje umjesto toga okreće dio. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** i **Level** ostaju aktivni. **Set origin** u podnožju stranice, pored **Close**, primjenjuje upisani koordinatni početak. Na tokarskom stroju polja za naginjanje i svih šest dugmadi za okretanje ostaju aktivni. Ako je postojeća nulta tačka radnog predmeta za glodanje već nagnuta, stranica upozorava da će je generisanje odbiti: kliknite **Level**, a zatim okrenite dio pomoću Part alignment.

Komande za poravnanje u postavci mogu poravnati dio prema licima, osama, trima tačkama ili stijenci cilindra. Za cilindar odaberite **Pick wall**, izaberite njegovu zakrivljenu stijenku, odaberite ciljnu osu i, po želji, ugao ili obrtanje, a zatim odaberite **Apply cylinder**. **Place origin** može koristiti okvir pripremka, okvir modela ili izabrani vrh, pri čemu zadržava rotaciju koordinatnog sistema obratka. Ove izmjene mogu se poništiti. MCP nudi iste komande za cilindar i koordinatni početak.

Kada je neka osa nulte tačke radnog predmeta obrnuta, stranica koordinatnog sistema obratka prikazuje odbijanje postprocesora za to obrtanje, ako ga postprocesor odbija. Stranica navodi da je program preslikan kao u ogledalu samo kada postprocesor dopušta to obrtanje. Ako nijedna osa nije obrnuta, stranica ne prikazuje napomenu o obrtanju.

Operacije Face, Contour, Pocket i 2D Adaptive mogu generisati izabrane elemente u poravnatoj postavci za glodanje. **3D Pocket**, **3D Adaptive** i **3D Finish** također rade u njoj, uključujući kontrole područja i izabrane granice u koordinatnom okviru postavke. Dodatne kontrole područja kod 2D vrsta, zakretanje u kombinaciji s izborima i neprovjerene vrste operacija i dalje dobijaju odbijanja u kojima su imenovani. Svaki izbor zadržite uz postavku kojoj je namijenjen; promjena poravnanja čini pogođene putanje alata zastarjelim.

<a id="carrying-stock-to-the-next-setup"></a>

## Prenošenje pripremka u sljedeću postavku

**New setup** s uključenom opcijom **Carry stock and WCS over** započinje novu postavku od kopije pripremka i položaja nulte tačke radnog predmeta iz aktivne postavke; premjestite kopiju tako da opisuje kako je dio ponovo stegnut.

Kopija se pravi jedanput. Ako se pripremak prve postavke kasnije poveća, a nova postavka i dalje koristi vlastitu, neizmijenjenu kopiju, postprocesiranje se blokira: poruka imenuje obje postavke i navodi koliko veći pripremak seže izvan kopije. Ponovo zadajte pripremak nove postavke ili ga pustite da preuzme ono što ostavi postavka prije nje. Kopija kopije poredi se s prvim pripremkom od kojeg potiče. Pripremak koji sami zadate ne poredi se.

Na stranici Settings bilo koje postavke poslije prve, izvor pripremka umjesto toga može biti ono što ostavi postavka prije nje. Provjera, obrada ostatka materijala i provjere steznih naprava te postavke tada vide materijal koji je ostavila ranija postavka, a ne sirovi pripremak. CamCraft odbija taj izbor i u poruci ga imenuje kada ne može provjeriti prenošenje, na primjer između postavki na različitim mašinama.

Bočna postavka može prenijeti raniji pripremak kroz bilo koju rotaciju oko X, Y ili Z, a ne samo kroz četvrtinu okreta (90 stepeni): prenose se i zakretanje od 30 stepeni na nagibnom obrtnom stolu oslonjenom na obje strane i kosa rotacija. I dalje se odbijaju, uz poruku koja imenuje slučaj: prenošenje između postavki na različitim mašinama, rotacija koja preslikava dio kao u ogledalu, prenošenje na mašini koja nije glodalica i nagnuta rotacija pripremka koji drži mehanizam polja. Kod bočnog prenošenja simulacija stupcima zadržava konzervativni omotač: on može zadržati višak materijala, ali nikada ne uklanja materijal samo zato što se postavka zarotirala. Pročitajte napomenu o prenošenju u izvještaju o provjeri.

Kada je historija rezova prevelika da bi se tačno pročitala (broj stupaca pomnožen s brojem rezova prelazi deset miliona), kao poslije grube obrade cijelog modela, bočna postavka prenosi se kao omotač stupaca i ne odbija se. Omotač nikada nije manji od tijela, a na zarotiranom licu veći je najviše za jednu ćeliju, dok se rezovi poslije rotacije upisuju u stupce. Sljedeća postavka više se ne ocjenjuje prema sirovom bloku, pa njene provjere držača alata i drške ne označavaju neobrađeni materijal kao dio. Svako drugo odbijanje tačnog čitanja, kao što je geometrija s beskonačnim ili nevažećim vrijednostima, i dalje se javlja uz poruku koja ga imenuje.

Pripremak u obliku kvadra koji čuva svoju historiju rezova pri bočnoj rotaciji, bila ona četvrtina okreta ili ne, zadržava i obrađene stijenke i šupljine, a ne samo visine stupaca. Prenošenje čuva geometriju prostora koji je alat prešao i čita zasebne intervale materijala duž novih stupaca, a kasniji rezovi, obrezivanja pripremka i dalje rotacije ih zadržavaju. Provjere steznih naprava koriste te intervale, pa stezna naprava može dodirivati završno obrađenu stijenku ili stajati u šupljini bez lažnog sudara. Kasniji rez kroz dio i dalje se otkriva.

Ocjena zadržava neželjeno zasijecanje napravljeno prije rotacije, čak i ako ga taj omotač skriva u novom pogledu. Prije nego što zadrži neželjena zasijecanja, ona uračunava deklarirana skošenja, skidanja srha i oznake postavke koja se napušta, uključujući i slučaj kada sljedeća postavka počinje od novog bloka. Rez dublji od deklarirane završne obrade ostaje neželjeno zasijecanje; kasnija postavka ne može ga izbrisati.

## Samo sirovi pripremak

Pripremak napravljen od modela može biti odljevak ili sirovac koji već na ulazu stoji ispod dijela. Uključite **The source model is raw stock only (not judged as the part)** na stranici Stock kada je izvorni model taj sirovac, a gotovi dio je zaseban model. Provjera neželjenog zasijecanja u postprocesoru tada ne ocjenjuje izvorni model kao dio. Operacija koja obrađuje izvorni model ponovo ga ocjenjuje. CamCraft navodi poimence kada oznaka više ne odgovara svom modelu.

Kada je oznaka uključena, pripremak koji je na svojim ulaznim visinama već ispod dijela i dalje blokira postprocesiranje, kao neželjeno zasijecanje. Da biste prihvatili taj pripremak za sesiju, potvrdite naslijeđene manjkove: postprocesor tada poredi pripremak koji prima s pripremkom koji ostavlja program, na istoj simulacijskoj mreži, i kao napomenu prijavljuje broj ćelija koje ostaju na svojim ulaznim visinama, najveću dubinu i njenu lokaciju. Novi ili dublji manjak i dalje blokira postprocesiranje. Potvrda je dostupna preko MCP-a: `set_raw_stock_only` s `report_inherited_deficits`. Vrijedi samo za sesiju; otvaranje projekta briše je, a zadržava oznaku.

Potvrda ima uzak opseg. Ona prijavljuje nepromijenjene manjkove samo za jednu uspravnu postavku na stupčastom mehanizmu pripremka. Ne uklanja ih u ovim slučajevima:

- praćenje pripremka obuhvata više od jedne postavke;
- planirana operacija koristi alat za podrezivanje;
- program ima gorionik: gorionik uklanja materijal koji stupčasti pripremak nikada ne vidi;
- dodirna sonda radi u drugoj postavci.

Program za žičanu eroziju nikada ne čita tu napomenu. Simulacija pripremka u svakom slučaju odbija rez žicom i imenuje zakone za žicu, jer ga provjeravaju zakoni za žicu.

Program koji sadrži samo dodirne sonde ili gorionike ne pravi nikakav rez, pa njegove operacije ne ocjenjuju pripremak. Taj program ocjenjuje praćenje pripremka, a postprocesor ga odbija i u poruci ga imenuje kada praćenje ne može prenijeti njegov pripremak kroz postavke.

Izvan tog opsega potpuna provjera neželjenog zasijecanja ostaje na snazi.

## Vođeno postavljanje: nova postavka

Na stranici **Setups** (**Setup > Setups**) kliknite **Guided setup…** da otvorite prozor **Vođeno postavljanje: nova postavka**. On vodi kroz četiri koraka (ili dva kada je **Set stock and WCS now** isključeno), te pravi i aktivira novu postavku u jednom koraku koji se može poništiti:

1. **Machine**: odaberite **Machine** i **Post processor** za ovu postavku, bez promjene mašine dokumenta ili bilo koje druge postavke. Lista **Post processor** sadrži postprocesore koji podržavaju izabranu mašinu i počinje vlastitim postprocesorom iz datoteke s opisom mašine (kada je to ugrađeni postprocesor koji podržava mašinu i razlikuje se od postprocesora dokumenta). Isključite **Set stock and WCS now** (uključeno po zadanom) da preskočite stranice za pripremak i koordinatni početak obratka: postavka tada koristi zadane vrijednosti, a ranije upisani blok ili koordinatni početak ne primjenjuju se.
2. **Stock**: uključite **Replace stock with a block** (prva postavka) ili **Define a block** (kasnija postavka) da postavite blok poravnat s osama pomoću **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** i **Bottom Z**.
3. **Work origin**: uključite **Place the origin at XYZ** da zadate **Origin X**, **Origin Y** i **Origin Z** uz zadržavanje postojeće orijentacije (za izbor u prikazu ili promjene orijentacije koristite uobičajeni uređivač).
4. **Review**: provjerava sažetak postavke prije **Finish**. Kada pravite prvu postavku, a postoje nedodijeljene operacije, za nastavak uključite **I understand these changes affect unassigned operations**.

Prozor vodiča zadržava stalnu visinu tijela i područja stanja, tako da **Back**, **Next**, **Finish** i **Cancel** ostaju u jednom redu. Svaki razlog zbog kojeg ne možete nastaviti prikazuje se kao obična napomena, a ne kao greška, a **Next** i **Finish** su primarna dugmad. Vodič MCP alata ostavlja postprocesor nepostavljenim.

<a id="machines"></a>

## Mašine

Dugme radnog prostora u grupi Setup postavlja ugrađenu mašinu za glodanje, struganje, glodanje-struganje, rezanje plazmom, žičanu eroziju, uronsku eroziju ili lasersko rezanje, a traka prikazuje samo operacije koje ta mašina može izvoditi. Glodanje-struganje je strug s pogonjenim rotirajućim alatima na revolveru, a ne struganje na glodalici: pogledajte [Glodačko-strugarski centar](@/guide/check-and-post/machines.md#mill-turn). CamCraft također isporučuje datoteke s opisom mašine za nekoliko Tormach glodalica. Prozor **Machines**, koji se otvara iz čvora Machine neke postavke u Browseru, služi za izbor i uređivanje mašine. Njegova stranica **Library** služi za pregledanje, provjeru ispravnosti i uređivanje `.mch` datoteka s opisom mašine. Pogledajte [Vrste mašina](@/guide/check-and-post/machines.md) da vidite šta svaka vrsta dopušta.

Prozor **Machines** ima dvije stranice: **This setup** i **Library**. Otvara se na stranici **This setup**. Stranica Library ima polje za pretragu i dugmad za izbor izvora **All**, **Shipped**, **My machines**, **In project** i **Favourites**. Tabela ispod njih ima po jednu grupu za svaku vrstu mašine: glodalica, strug, glodačko-strugarski centar, plazma, vodeni mlaz, laser, žičana erozija i potopna erozija. **My machines** prikazuje datoteke mašina koje ste vi dodali. Datoteka mašine koju dodate (nova, kopija, uvoz) dobija zvjezdicu, a tu zvjezdicu možete ukloniti. **Favourites** prikazuje mašine sa zvjezdicom; stranica se otvara na tom izboru kada neka mašina ima zvjezdicu, a inače na **All**. Mašina koju koristi postavka ostaje u listi pod svakim dugmetom. Pretraga ili dugme za izbor izvora otvara svaku grupu u kojoj postoji pogodak. Kartica s detaljima prikazuje svojstva odabrane mašine. **New...** u podnožju prikazuje vrste i započinje novu datoteku mašine te vrste. Podnožje ostaje vidljivo dok pomičete tabelu ili karticu.

Jednim klikom birate mašinu za pregled, a postavka se ne mijenja. Lista **Use for** na vrhu stranice navodi aktivnu postavku, a dugme u podnožju glasi **Use for <setup>** s tim nazivom. Kliknite na dugme ili dvaput kliknite na ispravan red u tabeli čija mašina nije montirana da odabranu mašinu dodijelite aktivnoj postavci u jednom koraku poništavanja (Ctrl+Z ili Cmd+Z vraća prethodnu mašinu). Prozor može prikazivati postavku koja nije aktivna. Tada stranica Library prikazuje `<setup> is not the active setup`, a dugme i dvoklik i dalje upisuju mašinu aktivne postavke. Ako je odabrana mašina već montirana, dugme je onemogućeno i `Cannot assign:` to navodi. Mašina koja ne prođe provjeru ispravnosti prikazuje `Cannot assign - fails validation`; razlozi njenog odbijanja su redovi u Issues.

Lista mašina, lista držača u prozoru biblioteke alata, liste materijala u redovima režima rezanja te liste izvornih alata i držača u vodiču za alat imaju tekstualno polje na vrhu otvorene liste. Kucanjem se filtriraju unosi (ne razlikuju se velika i mala slova, bilo koji dio naziva); tipke sa strelicama pomjeraju izbor, Enter bira, a Escape zatvara listu i zadržava staru vrijednost.

Datoteka mašine navodi podatke kao što su hod osa, raspon broja obrtaja vretena i podrška za kruto urezivanje navoja. CamCraft provjerava program prema podacima koje navodi montirana mašina, prije nego što ga obradi postprocesor. Datoteka mašine nije garancija da je stvarna mašina sigurna za rad: provjerite njene brojčane vrijednosti prema priručniku svoje mašine.

## Postavke na različitim mašinama

Postavke mogu biti na različitim mašinama ili postprocesorima. Svaka takva grupa generiše se na vlastitoj mašini, a Post zapisuje po jednu NC datoteku za svaku mašinu i postprocesor, pri čemu se svaka provjerava prema vlastitoj mašini.

<a id="setup-sheets"></a>

## Planovi stezanja

Stranica postavki prikazuje alate svake postavke redoslijedom izmjene, s dužinama rezova i brzog hoda te procijenjenim vremenom. **Export setup sheets…** zapisuje po jednu tekstualnu stranicu za svaku postavku. Postprocesiranje ih ne zapisuje.

Svaka generisana operacija prikazuje i vlastito procijenjeno vrijeme: u svom redu u pregledniku Browser ("est 2:06"), na statusnoj traci svoje stranice Properties i u svom redu ispod svog alata u listi alata, s odvojenim vremenom rezanja i brzog hoda (vrijeme rezanja, tj. vrijeme za rez, uključuje vrijeme čekanja u ciklusima). Zastarjela, neuspjela, blokirana ili nikad generisana operacija ne prikazuje vrijeme ("stale" ili "-"), a nikada 0. Svaki red alata u listi alata je zbir njegovih operacija uvećan za 20 s za svako ubacivanje alata, što se prikazuje kao zaseban red "tool change" (izmjena alata). Dok je operacija zastarjela, njena stara putanja i dalje se računa u redu alata, pa zbir redova operacija ne odgovara tom redu dok operaciju ponovo ne generišete. Preko MCP-a, `get_job` za svaku ažurnu operaciju daje `est_s`, `est_cut_s` i `est_rapid_s` u sekundama.

Ispod reda operacije u kojoj je uključeno **Entry positions (pre-drilled)**, plan stezanja upućuje operatera da najprije izbuši ulazne rupe. Kada postoji ažurna putanja alata koja se spušta niz izbušene rupe, plan navodi svaki ulaz: njegov položaj, najnižu Z vrijednost aksijalnog spuštanja na tom mjestu, promjer burgije te naziv i alat operacije bušenja (Drill). Ako se putanja ne spušta ni u jednu izbušenu rupu (na primjer, burgija je preuska), plan to navodi, kao i to da ulaz zadan u operaciji ostaje na snazi. Ako putanja alata nije ažurna, plan navodi da položaji ulaza nisu poznati: generišite operaciju. Položaji su mjesta na kojima se pravolinijsko spuštanje posmakom u ovoj operaciji poklapa sa spuštanjem neke ranije operacije bušenja u istoj postavci, unutar 0.001 mm. Operacija bez te uključene opcije ne ispisuje ništa.

Za jedinicu i nultu tačku koje koristi svaki broj pogledajte [Jedinice i koordinate](@/guide/reference/units-and-coordinates.md).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
