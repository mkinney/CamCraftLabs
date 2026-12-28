+++
title = "Stezanje obratka i stezne naprave"
description = "Škripci, ploče, dodatni pribor, stezne glave i uvezene stezne naprave te šta provjere rade s njima."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Stezna naprava je čelik u koji mašina ne smije udariti. CamCraft je uključuje u provjere sudara: kontrola u postprocesoru čita stezne naprave u njihovom trenutnom stanju, pa se alat ili držač koji bi udario u čeljust škripca ili u stegu odbija, uz navođenje njegovog naziva, prije nego što postprocesor išta generiše. Tek modeliranjem stezanja obratka provjera postaje vrijedna povjerenja. Stezna naprava se nikada ne obrađuje; operacija čiji je izvor stezna naprava odbija se.

Sve navedeno u nastavku dodaje se u pregledniku na čvoru {{ <icon name="tree-fixture" /> }} **Fixtures** postavke (svaka postavka ima svoj), a svako postavljanje ili izmjena je jedan korak za poništavanje. Svaka radnja ima i MCP alat, naveden pod svakom vrstom.

## Ugrađeni škripci

**Add built-in vise…** otvara dijalog s listom veličina (širina čeljusti) i listom **5-axis self-centering**. Standardni škripac ima nepomičnu čeljust i pomičnu čeljust; samocentrirajući škripac primiče obje čeljusti prema svom središtu, pa pripremak stoji centriran. **Place** ga postavlja na mašinu, prilagođenog pripremku postavke: prije postavljanja dijalog pokazuje gdje će škripac biti i koliko se čeljusti otvaraju, ili javlja da postavka još nema pripremak (tada nudi **Open the Stock page**). Kada je **Fit to the stock** označeno, **Turn about Z (yaw)** prihvata zakrete za četvrtinu kruga (`0`, `90`, `180` ili `270` stepeni), tako da čeljusti stežu po Y ili X; ako je pripremak preširok pri trenutnom zakretu, a zakret od 90 stepeni bi omogućio da stane, poruka o odbijanju navodi taj zakret.

U redu škripca, **Jaw opening** uz **Set opening** mijenja otvor čeljusti, a **Open to stock** primiče pomičnu čeljust uz pripremak. MCP: `add_builtin_vise` (s neobaveznim `turn_deg` kada je `fit_to_stock` postavljeno na true), `set_vise`.

## Dodatni pribor

**Add accessory…** dodaje paralelne letve, blok 1-2-3, stepenasti blok, stegu s polugom ili meku čeljust, a svaki od tih elemenata generiše se iz nekoliko dimenzija koje možete kasnije mijenjati. MCP: `add_accessory`, `set_accessory`.

Meka čeljust može se zasnovati na jednoj od devet standardnih predložaka: za čeljusti od 4 in: 4 x 2 x 1 i 4 x 1.5 x 1; za čeljust od 5 in: 5.2 x 2 x 1; za čeljusti od 6 in: 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 i 6 x 2.5 x 1; te za čeljusti od 8 in: 8 x 3 x 1 i 8 x 3 x 1.5 (dužina x visina x debljina, u inčima). Lista služi radi praktičnosti i nije katalog proizvođača. Za čeljust se bilježe i središta vijaka, njen vijak (običan tekst od najviše 40 znakova) i njen materijal, `aluminum` ili `steel`. Razmak središta vijaka mora biti pozitivan i manji od širine čeljusti. Materijal se zasad nigdje ne koristi. MCP `add_accessory` prihvata `preset`; `add_accessory` i `set_accessory` prihvataju `bolt_centres`, `screw` i `material`. Stariji projekti učitavaju se nepromijenjeni.

![Ugrađeni škripac od šest inča drži pripremak na paralelnim letvama, a putanje alata za čeonu i konturnu obradu zaobilaze čeljusti](../../../images/guide/workholding-vise-toolpath.png)

Isti dijalog dodaje steznu glavu za strug: steznu glavu s 3 čeljusti, steznu glavu s 4 čeljusti ili steznu glavu sa steznom čahurom. Kada je **Fit to the stock** označeno, stezna glava steže okrugli pripremak postavke, s čelom na donjoj strani pripremka; to polje je pri otvaranju već označeno kada je pripremak okrugao. Stezna glava s čeljustima ima još dvije mogućnosti izbora:

- **Grip**: **Outside** (čeljusti se stežu na obradak) ili **Inside (in a bore)** (čeljusti se šire u provrt obratka; promjer stezanja je promjer tog provrta, a čeljusti se od njega pružaju prema unutra). Unutrašnje stezanje postavlja se prema položaju, jer pripremak ne navodi svoj provrt.
- **Step height** i **Step depth**: stepenaste čeljusti. Obradak naliježe na stepenicu, pa se čelo prilagođene stezne glave nalazi ispod pripremka za visinu stepenice. Za ravne čeljusti ostavite obje vrijednosti na 0.

## Ploče s mrežom rupa i modularni škripci

**Add fixture plate…** dodaje ploču s mrežom rupa (alatnu ploču): veličina, korak rupa, odmak prve rupe i navoj. Mjesta na mreži označavaju se poput ćelija u proračunskoj tabeli. Red ploče nudi **Add mod vise pair…**: blok nepomične čeljusti i podesivi blok, pričvršćene vijcima u odabrane rupe mreže, uz **Place pair**. **Edit jaw block…** ima **Set figures** i **Re-fit to stock**. Na uvezenoj ploči može se prepoznati njena mreža. Ugrađene ploče crtaju se kao puno tijelo (rupe popunjene), što je sigurnija strana za provjere. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Uvezene stezne naprave i biblioteka

**Import fixture…** čita mrežu ili STEP datoteku kao steznu napravu. Koraci za model proizvođača (provjera jedinica, orijentacija, postavljanje) opisani su na [stranici o steznim napravama proizvođača](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** sprema steznu napravu (pita prije nego što zamijeni unos istog naziva), a **Insert from library…** postavlja spremljenu napravu u drugu postavku ili dokument. MCP: `add_fixture`.

Prozori biblioteke prikazuju datoteku biblioteke na vrhu, a dugmad drže u fiksnom podnožju. **Save fixture to library** ima potvrdni okvir za svaku steznu napravu u postavci, izbor **Placed by** (**Model origin** ili **Bottom centre**) i neobavezno polje **Note**. **Insert from library** navodi sačuvane stezne naprave s brojem faceta i napomenom te preuzima baznu tačku (X, Y, Z i tri zakreta) u koju stezna naprava dolazi u postavci. Pitanja **Replace in the library** i **Delete from the library** otvaraju se preko prozora: brisanje mijenja datoteku biblioteke i ne može se poništiti. Tipka Enter ne odgovara ni na jedno od ta dva pitanja; kliknite **Replace** ili **Delete**, a Cancel ili Escape ostavlja prozor otvorenim i odbacuje samo pitanje.

Postavite steznu napravu u njenom redu pomoću **Place…** (X, Y, Z i zakret oko vertikalne ose) ili **Locate part…**, koji povezuje plohu ili vrh dijela s plohom ili vrhom stezne naprave (jedna do tri veze, kao što su dno, čeljust i graničnik). Položaj pri kojem se dio ili pripremak nalazi unutar stezne naprave daje upozorenje koje imenuje oboje i tačku blizu preklapanja. To je upozorenje, a ne odbijanje, jer se škripac često crta zatvoren na nazivnom dijelu.

## Stezanje obratka pri struganju

Stezna glava je ugrađeni pribor (gore) ili uvezena stezna naprava odnosno stezna naprava iz biblioteke. Ostavite **Fixed (does not turn with the part)** isključeno za steznu glavu, koja se okreće zajedno s dijelom. Uključite ga za konjić ili radni sto, koji miruje dok obrtna osa ili obrtni sto okreće dio i koji se provjerava u koordinatnom sistemu mašine.

Postavka za strug ili glodačko-strugarski centar (s pogonjenim alatima) ima i **Workholding max rpm** na stranici Setups (**Apply rpm** / **Clear rpm**), nazivni maksimum stezne glave ili stezne čahure za stezanje obratka. Ta granica se primjenjuje ovako:

- Konstantna brzina rezanja (G96) ograničava se na najniži od maksimuma mašine, alata i stezne naprave za stezanje obratka.
- Operaciju s konstantnim brojem obrtaja (G97) iznad te granice postprocesor odbija i nikad je prešutno ne ograničava: rez je planiran s tim brojem obrtaja, pa ispravku morate napraviti vi.
- Okretanje obratka po C osi (pogonjeni alati) ocjenjuje se prema brzini C ose mašine u odnosu na granicu.

MCP: `set_workholding_max_rpm`.

Tijelo držača alata na strugu ocjenjuje se i u odnosu na stezanje obratka u postavci: čeljusti stezne glave, koje se okreću zajedno s dijelom, i čelik koji miruje, kao što su konjić ili luneta. Kada 4. osa koja okreće obradak oko X zakreće obradak na zadani ugao, postprocesor provjerava da li obradak pri okretanju prolazi slobodno pored površine na koju je pričvršćena obrtna jedinica i pored fiksnih steznih naprava duž nje. Pri udaru postprocesor odbija izlaz i imenuje ono što je udareno, a čelik koji miruje i koji provjera zakretanja ne može očitati navodi se po imenu kao neocijenjen.

## Ruter i plazma

CamCraft nema model vakuumskog stola ni stola s lamelama. Za ravni lim ili ploču na ruteru, [Sheet job](@/guide/check-and-post/machines.md) navodi tablu, gdje je nulta tačka po Z (gornja površina table ili zamjenjiva podložna ploča), koliko duboko prolazni rez smije zaći u zamjenjivu podložnu ploču i sigurnu visinu za prolaz iznad stega. Stezne naprave su čelik koji treba izbjegavati, pa se vijak ili stega mogu modelirati kao uvezena stezna naprava ili stezna naprava iz pribora, i ništa ne drži tablu umjesto vas.

## Kada se pripremak promijeni

Stezna naprava prilagođava se pripremku jedanput. Ne pomiče se kada kasnije promijenite veličinu ili mjesto pripremka. Ako tada škripac, paralelne letve, ploča, blok ili stezna glava stoje odmaknuto od pripremka ili unutar njega, kartica Issues navodi koji element i za koliko, a izlaz postprocesora se blokira. Pritisnite **Seat on the stock**, ili **Part hangs here** ako dio ništa ne podupire, a drže ga čeljusti. Kada se pripremak pomjerio sasvim izvan jedinog škripca ili s jedinog bloka, red daje udaljenost: ponovo prilagodite steznu napravu pripremku ili je pomjerite tamo. Stezna glava koja se ne može zatvoriti na novom pripremku, kao na pravougaonom bloku, također blokira izlaz postprocesora: upotrijebite steznu glavu ili pripremak koji odgovaraju, ili prikažite stvarne čeljusti pomoću uvezene stezne naprave. Nalijeganje uvezene ili nacrtane stezne naprave ovdje se ne provjerava: provjerite ga sami.

## Stezne naprave koje stoje jedna na drugoj

Na mašini blok ili škripac stoji na onome što je ispod njega. Kada model pokazuje zazor između stezne naprave ispod dijela i stezne naprave ispod nje, donja je na mašini viša nego u modelu, i rez bi je mogao dosegnuti. Tada se izlaz postprocesora blokira: "is modelled 2.000 mm over fixture ... and stands on nothing". **Issues** prikazuje isti red. Ispravite visine pomoću **Place…**. Ako zazor postoji i na mašini, pritisnite **Gap is right**. Taj odgovor vrijedi samo za tu udaljenost: drugi zazor ponovo postavlja pitanje. Kada mreža ima previše lica za čitanje, poruka imenuje svaku steznu napravu koja nije ocijenjena: prije potvrde uporedite te visine s mašinom. Najniža stezna naprava stoji na radnom stolu i ne traži odgovor. Zatik, vijak ili matica koji samo vise u ploči ne nose ništa: poruka tada kaže da stezna naprava "rests only on" njega, "which is not shown to stand". Računa se samo ravan, horizontalan kontakt. Okrugla šipka, V-blok ili klin "touches ... on a line or a slope only" ili pokazuje udaljenost, i kada je njegova visina ispravna: uporedite ga s mašinom i pritisnite **Gap is right**. Stega ispod koje je zrak ne ocjenjuje se. MCP: `confirm_fixture_gap`.

## Druge postavke

**New setup** s uključenom opcijom **Carry stock and WCS over** kopira pripremak i nultu tačku radnog predmeta; ponovo postavite kopiju da opišete ponovno stezanje. Postavka čiji je izvor pripremka ono što je ranija postavka ostavila provjerava svoje stezne naprave u odnosu na to preneseno tijelo. Čeljust škripca ili stega koja se nalazi unutar materijala koji je ranija postavka ostavila odbija se: stezna naprava postavke "stands inside the stock carried from" (stoji unutar pripremka prenesenog iz) ranije postavke, pa pomjerite steznu napravu ili ponovo provjerite stezanje.

**Fit to the stock**, **Open to stock** te uklapanja paralelnih letvi, stezne glave i modularnog škripca također koriste to preneseno tijelo. Kada je prva postavka čeono obradila gornju stranu, a druga prevrće dio na drugu stranu, škripac stoji ispod čeono obrađene strane, a čeljusti se zatvaraju na ono što se nalazi između njih. Ako je neka operacija ranije postavke zastarjela, uklapanje se odbija uz poruku koja imenuje tu operaciju: prvo je generišite ili postavite škripac zadavanjem položaja.

Ugrađeni škripac u takvoj postavci mora biti postavljen uz taj pripremak, tamo gdje se on nalazi. Dio mora ležati na dnu škripca ili na paralelnim letvama koje stoje na dnu, i obje čeljusti ga moraju dodirivati. Ako to nije tako, kartica Issues navodi šta nije u redu i za koliko, provjera Fixture check ne prolazi, a izlaz iz postprocesora se zadržava. Postoje dva rješenja:

- **Seat on the stock** pomjera škripac s njegovim paralelnim letvama i zatvara čeljusti, u jednom koraku koji se može poništiti. Ništa se ne pomjera prije nego što to pritisnete.
- **Part hangs here** znači da dio ništa ne podupire i da ga čeljusti drže na toj visini, na primjer zato što ste izvadili paralelne letve. To se odnosi samo na visinu. Kada se promijene pripremak, čeljusti, paralelne letve ili škripac, CamCraft ponovo pita.

Dio koji bez škripca leži na ploči, bloku ili paralelnim letvama mora dodirivati jedno od toga. Stega ili graničnik na ploči to ne mijenjaju. Računa se i dno gniježđa mekane čeljusti. CamCraft još ne provjerava na čemu stoje stezne naprave: kada škripac ili blok stoji iznad ploče sa zazorom, postprocesor vam kaže da provjerite te visine.

Kada je ranija postavka rezom oslobodila dio iz njegovog okvira, drži se samo komad s dijelom. Okvir je i dalje u pripremku postavke: zadajte postavci vlastiti pripremak da biste stezali tamo gdje je stajao okvir. Nalijeganje na uvezenom škripcu ne provjerava se, i postprocesor to navodi. Uporedite model s mašinom i pritisnite **I checked the seat**: ta stavka nestaje dok se ne promijeni pripremak, dio ili stezna naprava. Okrugla šipka koja leži i koja je rezana u ranijoj postavci ima isto rješenje, jer su njene okrugle strane poznate samo s tačnošću od oko pola milimetra. Ono što odstupa više od toga zadržava se, uz navedeno odstojanje. MCP: `seat_fixture`.

Mekane čeljusti za operaciju 2 su pribor u drugoj postavci. Pogledajte [Postavke](@/guide/set-up/setups.md).

## Česta odbijanja

| Uradili ste | Vidite | Rješenje |
|---|---|---|
| Alat ili držač dosegne steznu napravu | red s problemom iz kontrolne provjere `<operation>: <hit>` koji imenuje kretanje i udareni čelik | pomjerite steznu napravu ili promijenite putanju alata ili alat |
| Stezna naprava se ne može ocijeniti (otvorena mreža) | stezna naprava ocjenjuje se prema svom graničnom kvadru, pri čemu greška ide na stranu prijave udara | popravite mrežu ili prihvatite granični kvadar |
| Postavili ste steznu napravu unutar dijela ili pripremka | upozorenje: dio "would sit inside the fixture" (stajao bi unutar stezne naprave) ili pripremak "would sink into the fixture" (utonuo bi u steznu napravu) | ponovo je postavite ili ponovo zadajte veze |
| Postprocesirano sa steznom napravom nacrtanom u dijelu ili u neobrađenom pripremku | stezna naprava "is drawn inside" dio ili pripremak, uz tačku | postavite steznu napravu tamo gdje stoji na mašini ili ispravite njenu veličinu, model ili pripremak |
| Stezna naprava kasnijeg stezanja nacrtana u pripremku koji je ranije stezanje moglo odrezati | "not checked for steel inside the work", uz steznu napravu i pripremak | uvjerite se da stezna naprava stoji tamo gdje je pripremak odrezan |
| Čeljust stezne glave unutar pripremka prenesene postavke | stezna naprava "stands inside the stock carried from" (stoji unutar pripremka prenesenog iz) ranije postavke | pomjerite steznu napravu |
| Stezna naprava je modelirana iznad zazora | stezna naprava "is modelled N mm over fixture ... and stands on nothing" | ispravite visine ili pritisnite **Gap is right** u Issues |
| Škripac uklopljen prije nego što je ranija postavka čeono obradila njegovu stranu nalijeganja | "the stock that 'NAME' leaves starts N mm over its floor" | **Seat on the stock** u njegovom redu u Issues |
| Promijenili ste pripremak nakon što ste prilagodili škripac | "the stock starts N mm over the parallels" ili "a jaw stands N mm off the stock" | **Seat on the stock** u njegovom redu u Issues |
| Uklapanje u postavci čije su ranije operacije zastarjele | pripremak koji ranija postavka ostavlja "is not known" (nije poznat) | generišite tu operaciju, pa ponovo uradite uklapanje |
| G97 iznad nazivne granice stezne glave | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" | smanjite broj obrtaja alata ili navedite stvarnu nazivnu vrijednost stezne glave |
| Okretanje po C osi iznad nazivne granice ili brzina C ose nije navedena | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" ili "the machine states no C rate" | navedite stvarnu nazivnu vrijednost stezne glave ili brzinu C ose mašine |
| Uredili ste otvor uvezene stezne naprave | "is not a built-in vise (an imported fixture has a fixed shape)" (nije ugrađeni škripac; uvezena stezna naprava ima nepromjenjiv oblik) | modelirajte otvor koji ćete koristiti ili upotrijebite ugrađeni škripac |
| Granica ispod 1 rpm ili iznad najveće dozvoljene | "a workholding maximum must be at least 1 rpm" | upišite stvarnu nazivnu vrijednost |

## Izostavljeno

Obrada mekih čeljusti i šiljci konjića nemaju vlastiti model u CamCraftu. Prepust kraći od dubine škripca pokazuje se samo kao udar držača ili alata u čeljust, a ne kao zasebna poruka.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
