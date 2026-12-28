+++
title = "Stezni pribor i naprave"
description = "Škripci, ploče, dodatni pribor, stezne glave i uvezene naprave te što provjere s njima rade."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Naprava je čelik u koji stroj ne smije udariti. CamCraft je uključuje u provjere sudara: kontrola prije postprocesiranja čita naprave u njihovu trenutačnom stanju, pa se alat ili držač alata koji bi udario u čeljust škripca ili u stezaljku odbija uz navođenje imena prije nego što se išta postprocesira. Tek modeliranjem steznog pribora verifikacija postaje dostojna povjerenja. Naprava se nikada ne obrađuje; operacija čiji je izvor naprava odbija se.

Sve navedeno u nastavku dodaje se na čvoru {{ <icon name="tree-fixture" /> }} **Fixtures** stezanja u pregledniku (svako stezanje ima svoje), a svako postavljanje ili uređivanje jedan je korak poništavanja. Svaka radnja ima i MCP alat, naveden pod svakom vrstom.

## Ugrađeni škripci

**Add built-in vise…** otvara dijaloški okvir s popisom veličina (širina čeljusti) i popisom **5-axis self-centering**. Standardni škripac ima nepomičnu čeljust i pomičnu čeljust; samocentrirajući škripac zatvara obje čeljusti prema svojem središtu, pa pripremak stoji centrirano. **Place** postavlja ga na stroj, prilagođenog pripremku stezanja: dijaloški okvir prije postavljanja pokazuje gdje će škripac biti i koliko se čeljusti otvaraju ili javlja da stezanje još nema pripremak (tada nudi **Open the Stock page**). Kada je označeno **Fit to the stock**, **Turn about Z (yaw)** prihvaća zakrete za četvrtinu kruga (`0`, `90`, `180` ili `270` stupnjeva), tako da čeljusti stežu po Y ili po X; ako je pripremak preširok pri trenutačnom zakretu, a zakret od 90 stupnjeva omogućio bi da stane, poruka o odbijanju navodi taj zakret.

U retku škripca **Jaw opening** s gumbom **Set opening** uređuje otvor, a **Open to stock** primiče pomičnu čeljust do pripremka. MCP: `add_builtin_vise` (s neobaveznim `turn_deg` kada je `fit_to_stock` true), `set_vise`.

## Dodatni pribor

**Add accessory…** dodaje paralelne pločice, blok 1-2-3, stepenasti blok, pločastu stezaljku ili meku čeljust, a svaki se element generira iz nekoliko kota koje možete poslije urediti. MCP: `add_accessory`, `set_accessory`.

Meka čeljust može krenuti od jednog od devet gotovih predložaka standardnih veličina: čeljusti od 4 in dimenzija 4 x 2 x 1 i 4 x 1.5 x 1, čeljust od 5 in dimenzija 5.2 x 2 x 1, čeljusti od 6 in dimenzija 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 i 6 x 2.5 x 1 te čeljusti od 8 in dimenzija 8 x 3 x 1 i 8 x 3 x 1.5 (duljina x visina x debljina, u inčima). Popis služi samo kao pomoć i nije katalog dobavljača. Uz čeljust se bilježe i razmak središta vijaka, vijak (običan tekst od najviše 40 znakova) i materijal, `aluminum` ili `steel`. Razmak središta vijaka mora biti pozitivan i manji od širine čeljusti. Zasad ništa ne čita materijal. MCP `add_accessory` prima `preset`; `add_accessory` i `set_accessory` primaju `bolt_centres`, `screw` i `material`. Stariji projekti učitavaju se bez promjena.

![Ugrađeni škripac od šest inča drži pripremak na paralelnim pločicama, a putanje alata za čeono glodanje i glodanje konture obilaze čeljusti](../../../images/guide/workholding-vise-toolpath.png)

Isti dijaloški okvir dodaje tokarsku steznu glavu: steznu glavu s 3 čeljusti, steznu glavu s 4 čeljusti ili steznu glavu sa steznom čahurom. Kada je označeno **Fit to the stock**, stezna glava zatvara se na okrugli pripremak stezanja, s čelom uz donju stranu pripremka; polje je pri otvaranju već označeno ako je pripremak okrugao. Stezna glava s čeljustima ima još dvije mogućnosti:

- **Grip**: **Outside** (čeljusti stežu obradak izvana) ili **Inside (in a bore)** (čeljusti se šire u provrt obratka; promjer stezanja jest promjer tog provrta, a čeljusti se od njega pružaju prema unutra). Unutarnje stezanje postavlja se zadavanjem položaja jer pripremak ne navodi svoj provrt.
- **Step height** i **Step depth**: stepenaste čeljusti. Obradak sjeda na stepenicu, pa je čelo prilagođene stezne glave za visinu stepenice ispod pripremka. Za ravne čeljusti ostavite obje vrijednosti na 0.

## Stezne ploče i modularni škripci

**Add fixture plate…** dodaje ploču s rasterom provrta (alatnu ploču): veličina, korak provrta, odmak prvog provrta i navoj. Mjesta u rasteru imenuju se kao ćelije u proračunskoj tablici. Redak ploče nudi **Add mod vise pair…**: blok s nepomičnom čeljusti i podesivi blok, pričvršćeni vijcima u odabrane provrte rastera, s gumbom **Place pair**. **Edit jaw block…** ima **Set figures** i **Re-fit to stock**. Na uvezenoj ploči moguće je prepoznati raster. Ugrađene ploče crtaju se kao puna tijela (provrti popunjeni), što je za provjere sigurnija varijanta. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Uvezene naprave i biblioteka

**Import fixture…** čita mrežu ili STEP datoteku kao napravu. Koraci za model dobavljača (provjera mjernih jedinica, orijentacija, postavljanje) opisani su na [stranici o napravama dobavljača](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** sprema napravu (pita prije nego što zamijeni istoimeni unos), a **Insert from library…** postavlja spremljenu napravu u drugo stezanje ili dokument. MCP: `add_fixture`.

Prozori biblioteke pri vrhu prikazuju datoteku biblioteke, a gumbi im ostaju u nepomičnom podnožju. **Save fixture to library** ima potvrdni okvir za svaku napravu stezanja, izbor **Placed by** (**Model origin** ili **Bottom centre**) i neobaveznu napomenu **Note**. **Insert from library** navodi spremljene naprave s brojem faceta i napomenom te prima bazu (X, Y, Z i tri zakreta) na koju se naprava postavlja u stezanju. Pitanja **Replace in the library** i **Delete from the library** otvaraju se iznad prozora: brisanje mijenja datoteku biblioteke i ne može se poništiti. Enter ne odgovara ni na jedno od tih pitanja; kliknite **Replace** ili **Delete**, a Cancel ili Escape zadržava prozor i uklanja samo pitanje.

Napravu postavite u njezinu retku pomoću **Place…** (X, Y, Z i zakret oko Z) ili pomoću **Locate part…**, koji spaja plohu ili vrh izratka s plohom ili vrhom naprave (jedan do tri uvjeta spajanja, primjerice dno, čeljust i graničnik). Postavljanje koje izradak ili pripremak smjesti unutar naprave daje upozorenje koje navodi oboje i točku blizu mjesta preklapanja. To je upozorenje, a ne odbijanje, jer se škripac često crta zatvoren na nazivni izradak.

## Stezni pribor za tokarenje

Stezna glava je ugrađeni pribor (gore) ili uvezena naprava odnosno naprava iz biblioteke. Za steznu glavu, koja se okreće zajedno s izratkom, ostavite **Fixed (does not turn with the part)** isključeno. Uključite to za konjić ili stol, koji miruje dok rotacijska os okreće izradak i provjerava se u koordinatnom sustavu stroja.

Stezanje za tokarilicu ili tokarsko-glodački centar (pogonjeni alati) na stranici Setups ima i polje **Workholding max rpm** (**Apply rpm** / **Clear rpm**), nazivni maksimalni broj okretaja stezne glave ili stezne čahure. Ta se granica primjenjuje ovako:

- Konstantna brzina rezanja (G96) ograničava se na najmanji od maksimuma stroja, alata i steznog pribora.
- Operaciju s konstantnim brojem okretaja (G97) iznad te granice postprocesor odbija i nikad je ne ograničava prešutno: rez je planiran s tim brojem okretaja, pa ispravak morate napraviti vi.
- Okretanje obratka na C osi (pogonjeni alati) ocjenjuje se usporedbom brzine C osi stroja s tom granicom.

MCP: `set_workholding_max_rpm`.

Tijelo tokarskog držača alata također se ocjenjuje u odnosu na stezni pribor stezanja: čeljusti stezne glave, koje se okreću zajedno s izratkom, i čelik koji miruje, primjerice konjić ili linetu. Kada se indeksira 4. os koja okreće obradak oko X, postprocesor provjerava prolazi li obradak pri okretanju slobodno pokraj plohe na koju je vijcima pričvršćena rotacijska os i pokraj nepomičnih naprava uz nju. Udar dovodi do odbijanja postprocesiranja, uz poruku koja imenuje udareni element, a nepomični čelik koji provjera prostora okretanja ne može očitati navodi se kao neocijenjen.

## Router i plazma

CamCraft nema model vakuumskog stola ni stola s letvama. Za ravnu ploču na routeru [posao s pločom](@/guide/check-and-post/machines.md) određuje ploču, mjesto Z nultočke (vrh ploče ili zaštitna podložna ploča stola), dopuštenu dubinu prorezivanja u zaštitnu podložnu ploču i sigurnosno odstojanje iznad stezaljki. Naprave su čelik koji treba izbjegavati, pa se vijak ili stezaljka mogu modelirati kao uvezena naprava ili naprava iz pribora, a ništa ne drži ploču umjesto vas.

## Kada se pripremak promijeni

Stezna naprava prilagođava se pripremku jedanput. Ne pomiče se kada kasnije promijenite veličinu ili položaj pripremka. Ako su tada škripac, paralelne pločice, ploča, blok ili stezna glava odmaknuti od pripremka ili ulaze u njega, kartica Issues navodi koji i za koliko, a postprocesiranje je zaustavljeno. Pritisnite **Seat on the stock** ili **Part hangs here** ako izradak ništa ne nosi, nego ga drže čeljusti. Kada se pripremak potpuno izmaknuo iz jedinog škripca ili s jedinog bloka, redak navodi udaljenost: ponovno prilagodite steznu napravu pripremku ili je premjestite onamo. Stezna glava koja se ne može zatvoriti na novom pripremku, na primjer na pravokutnom bloku, također zaustavlja postprocesiranje: upotrijebite steznu glavu ili pripremak koji odgovara ili prikažite stvarne čeljusti uvezenom steznom napravom. Nalijeganje uvezene ili nacrtane stezne naprave ovdje se ne provjerava: provjerite ga sami.

## Stezne naprave koje stoje jedna na drugoj

Na stroju blok ili škripac stoji na onome što je ispod njega. Kada model pokazuje razmak između stezne naprave ispod izratka i stezne naprave ispod nje, donja je na stroju viša nego u modelu i rez bi je mogao dosegnuti. Postprocesiranje je tada zaustavljeno: "is modelled 2.000 mm over fixture ... and stands on nothing" (modelirana je iznad druge stezne naprave i ne stoji ni na čemu). **Issues** prikazuje isti redak. Ispravite visine pomoću **Place…**. Ako razmak postoji i na stroju, pritisnite **Gap is right**. Taj odgovor vrijedi samo za tu udaljenost: za drugi razmak pita se ponovno. Kada mreža ima previše ploha da bi se očitala, poruka imenuje svaku steznu napravu koja nije ocijenjena: prije potvrde usporedite te visine sa strojem. Najniža stezna naprava stoji na radnom stolu i ne treba odgovor. Zatik, vijak ili matica koji samo vise u ploči ne nose ništa: poruka tada navodi da se stezna naprava "rests only on" (oslanja samo na) tom elementu, "which is not shown to stand" (za koji nije prikazano da na nečemu stoji). Računa se samo ravan, vodoravan dodir. Okrugla šipka, V-blok ili klin "touches ... on a line or a slope only" (dodiruje samo po crti ili kosini) ili pokazuje udaljenost, i kada mu je visina točna: usporedite ga sa strojem i pritisnite **Gap is right**. Stezaljka sa zrakom ispod sebe ne ocjenjuje se. MCP: `confirm_fixture_gap`.

## Druga stezanja

**New setup** s uključenim **Carry stock and WCS over** kopira pripremak i nultočku obratka; ponovno postavite kopiju kako biste opisali prestezanje. Stezanje čiji je izvor pripremka ono što je ostalo nakon ranijeg stezanja provjerava svoje naprave u odnosu na to preneseno tijelo. Čeljust škripca ili stezaljka koja se nalazi unutar materijala koji je ranije stezanje ostavilo odbija se: naprava stezanja "stands inside the stock carried from" (stoji unutar pripremka prenesenog iz) ranijeg stezanja, stoga pomaknite napravu ili ponovno provjerite stezanje.

**Fit to the stock**, **Open to stock** te namještanje paralelnih pločica, stezne glave i modularnog škripca također koriste to preneseno tijelo. Ako je prvo stezanje čeono obradilo gornju stranu, a drugo preokreće izradak, škripac stoji ispod čeono obrađene strane i čeljusti stežu ono što se nalazi između njih. Ako neka operacija ranijeg stezanja nije ažurna, namještanje se odbija uz poruku koja imenuje tu operaciju: najprije je generirajte ili postavite škripac zadavanjem položaja.

Ugrađeni škripac u takvom stezanju mora biti postavljen uz taj pripremak. Izradak mora ležati na dnu škripca ili na paralelnim pločicama koje stoje na dnu, i obje ga čeljusti moraju dodirivati. Ako to nije tako, kartica Issues navodi što nije u redu i za koliko, provjera Fixture check ne prolazi, a postprocesiranje je zaustavljeno. Postoje dva odgovora:

- **Seat on the stock** pomiče škripac zajedno s paralelnim pločicama i zatvara čeljusti, u jednom koraku koji se može poništiti. Ništa se ne pomiče dok to ne pritisnete.
- **Part hangs here** znači da izradak ništa ne podupire i da ga čeljusti drže na toj visini, primjerice zato što ste izvadili paralelne pločice. To se odnosi samo na visinu. Kada se promijene pripremak, čeljusti, paralelne pločice ili škripac, CamCraft ponovno pita.

Izradak koji leži na ploči, bloku ili paralelnim pločicama bez škripca mora dodirivati neki od tih elemenata. Stezaljka ili graničnik na ploči to ne mijenjaju. Računa se i dno ležišta u mekoj čeljusti. CamCraft još ne provjerava na čemu stoje naprave: kada škripac ili blok stoji iznad ploče s razmakom, postprocesor vam poručuje da provjerite te visine.

Kada je ranije stezanje odrezalo izradak i oslobodilo ga od okvira, drži se samo komad s izratkom. Okvir je još uvijek u pripremku trenutačnog stezanja: zadajte tom stezanju vlastiti pripremak da biste stezali na mjestu gdje je bio okvir. Nalijeganje u uvezenom škripcu ne provjerava se i postprocesor to navodi. Usporedite model sa strojem i pritisnite **I checked the seat**: redak nestaje sve dok se ne promijene pripremak, neki izradak ili naprava. Za okruglu šipku koja leži i rezana je u ranijem stezanju odgovor je isti, jer su njezine okrugle stranice poznate samo s točnošću od otprilike pola milimetra. Ono što odstupa više od toga zaustavlja postprocesiranje, uz navedeni razmak. MCP: `seat_fixture`.

Meke čeljusti za operaciju 2 pribor su u drugom stezanju. Pogledajte [Stezanja](@/guide/set-up/setups.md).

## Česta odbijanja

| Vaša radnja | Što vidite | Rješenje |
|---|---|---|
| Alat ili držač alata dosegne napravu | redak problema iz provjere `<operation>: <hit>` koji navodi pomak i udareni čelik | pomaknite napravu ili promijenite putanju alata ili alat |
| Naprava se ne može ocijeniti (otvorena mreža) | naprava se ocjenjuje prema svom obuhvatnom kvadru, pa se u slučaju dvojbe radije prijavljuje udar | popravite mrežu ili prihvatite obuhvatni kvadar |
| Naprava postavljena unutar izratka ili pripremka | upozorenje: izradak "would sit inside the fixture" (nalazio bi se unutar naprave) ili pripremak "would sink into the fixture" (utonuo bi u napravu) | ponovno je postavite ili ponovno spojite |
| Postprocesirano sa steznom napravom nacrtanom unutar izratka ili neodrezanog pripremka | stezna naprava "is drawn inside" (nacrtana je unutar) izratka ili pripremka, uz točku | postavite steznu napravu ondje gdje stoji na stroju ili ispravite njezinu veličinu, model ili pripremak |
| Stezna naprava kasnijeg stezanja nacrtana u pripremku koji je ranije stezanje moglo odrezati | "not checked for steel inside the work" (nije provjereno ima li čelika unutar obratka), uz steznu napravu i pripremak | provjerite stoji li stezna naprava ondje gdje je pripremak odrezan |
| Čeljust stezne glave unutar pripremka prenesenog stezanja | naprava "stands inside the stock carried from" (stoji unutar pripremka prenesenog iz) ranijeg stezanja | pomaknite napravu |
| Stezna naprava modelirana je iznad razmaka | stezna naprava "is modelled N mm over fixture ... and stands on nothing" (modelirana je N mm iznad druge stezne naprave i ne stoji ni na čemu) | ispravite visine ili pritisnite **Gap is right** u Issues |
| Škripac postavljen prije nego što je u ranijem stezanju čeono poglodana strana pripremka na koju škripac naliježe | "the stock that 'NAME' leaves starts N mm over its floor" | **Seat on the stock** u njegovu retku na kartici Issues |
| Promijenili ste pripremak nakon što ste prilagodili škripac | "the stock starts N mm over the parallels" (pripremak počinje N mm iznad paralelnih pločica) ili "a jaw stands N mm off the stock" (čeljust je N mm odmaknuta od pripremka) | **Seat on the stock** u njegovu retku na kartici Issues |
| Namještanje u stezanju čije ranije operacije nisu ažurne | pripremak koji ostaje nakon ranijeg stezanja "is not known" (nije poznat) | generirajte tu operaciju, zatim ponovno namjestite |
| G97 iznad nazivnog maksimuma stezne glave | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" | smanjite broj okretaja alata ili navedite stvarni nazivni maksimum stezne glave |
| Okretanje C osi iznad nazivnog maksimuma ili brzina C osi nije navedena | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" ili "the machine states no C rate" | navedite stvarni nazivni maksimum stezne glave ili brzinu C osi stroja |
| Uređivali ste otvor uvezene naprave | "is not a built-in vise (an imported fixture has a fixed shape)" (nije ugrađeni škripac; uvezena naprava ima nepromjenjiv oblik) | modelirajte otvor koji ćete koristiti ili upotrijebite ugrađeni škripac |
| Granica ispod 1 rpm ili iznad najveće dopuštene vrijednosti | "a workholding maximum must be at least 1 rpm" | upišite stvarni nazivni maksimum |

## Izostavljeno

Rezanje mekih čeljusti i šiljci konjića nemaju vlastiti model u CamCraftu. Duljina izboja manja od dubine škripca očituje se samo kao udar držača alata ili alata u čeljust, a ne kao zasebna poruka.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
