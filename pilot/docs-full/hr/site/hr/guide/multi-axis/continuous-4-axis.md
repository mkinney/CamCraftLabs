+++
title = "Kontinuirana 4-osna obrada: operacije s rotacijskom osi"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided: završna obrada i gruba obrada na rotacijskoj osi."
weight = 3
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

U kontinuiranoj 4-osnoj obradi rotacijska os okreće se dok alat reže. U programu CamCraft to obuhvaća pet operacija **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided. Prve tri obrađuju rotacijski oblik, kao što je vratilo ili sirovac brijega. Rotary Flow obrađuje pojas između odabranih vodećih lanaca; Rotary Guided vodi prolaze po duljini izratka, usmjeravane odabranim vodećim lancima. Njihove postavke, zadane vrijednosti i odbijanja opisani su u referenci [Operacije višeosne obrade](@/guide/multi-axis/operations-multiaxis.md); ova stranica obrađuje ono što referenca ne obrađuje: kako se os povezuje sa strojem, posmak, postprocesore i razrađeni primjer.

## Kako se određuje os

Na kartici Passes, **Rotation axis** navodi smjer osi operacije. Ako operacija nema svoju os, CamCraft koristi pravac rotacijske osi montiranog stroja kroz nultočku obratka. Ako nije navedeno ni jedno ni drugo, os se određuje prilagodbom prema mreži. Model se mora slagati s tako određenom osi. Neslaganje se odbija porukom koja ga imenuje.

Postavite nultočku obratka na središnju liniju rotacijske osi. Na stolu s osi A oko X os se pruža duž X. Slovo u postprocesiranom programu određuje montirani stroj: A na strojevima Doosan DNM, microARC 4 ili HRT210, a C na `millturn.mch`. Provjera stroja pri postprocesiranju i dalje ocjenjuje doseg i hod.

## Posmak pri rotacijskom pomaku

`tormach.cps` koristi inverzni vremenski posmak (`G93`) za simultane pomake s osi A oko X. Vrijeme takvog pomaka je dulje od ovih dvaju: vremena potrebnog da alat prijeđe postprocesiranu putanju posmakom operacije i vremena potrebnog da se os A zakrene brzinom navedenom u datoteci s opisom stroja. Pomak koji okreće samo os A ostaje u `G94`, s F u stupnjevima po minuti. `G94` se vraća prije svakog pomaka koji nije posmak `G93` i na kraju odsječka. U datoteci s opisom stroja mora biti navedena brzina osi A (`max_normal_speed`), inače postprocesor odbija. [Vaš prvi program za kontinuiranu 4-osnu obradu](@/guide/getting-started/first-continuous-4axis-part.md) čita takav program redak po redak.

`haas.cps` koristi isto pravilo za vrijeme za os A oko X, uz tri razlike koje proizlaze iz Haasovih priručnika. Pomak koji okreće samo os A također je pomak `G93`: u `G94` upravljačka jedinica pretvara F u brzinu osi A preko postavke Setting 34 (promjer izratka), koju postprocesor ne može vidjeti. Brzi hod koji okreće os A izvodi se kao `G93 G1` najvećim navedenim linearnim posmakom stroja, a ne kao `G0`: u brzom hodu Haasove osi stižu u različito vrijeme. Riječ F iznosi najviše 45000, što je najveći F uz `G93` koji dopušta priručnik za Haas NGC. Uz opciju **Use rotary brake codes**, M11 dolazi prije prvog pomaka `G93`, a M10 nakon `G94`.

Ostali isporučeni postprocesori za pomak sa zakretanjem zapisuju običnu riječ F, bez pretvorbe u inverzno vrijeme ili u stupnjeve u minuti. Ako datoteka s opisom stroja navodi brzinu rotacijske osi, provjera stroja prema njoj ocjenjuje pomak, a `fanuc-lathe.cps` odbija brzi hod osi C kada stroj ne navodi brzinu osi C. Kod tih postprocesora upravljačka jedinica koja za simultane pomake zahtijeva posmak u inverznom vremenu ne može upotrijebiti postprocesirani program takav kakav jest.

## Postprocesori za kontinuirane rotacijske pomake

Postprocesori s TCP izlazom zapisuju rotacijsku os koja se mijenja tijekom rezanja: `fanuc.cps` i `doosan-dnm.cps`. `tormach.cps` bez TCP-a zapisuje os A oko X koja se mijenja unutar operacije: sam preračunava svaku točku u koordinatni sustav radnog stola, nastavlja brojati A i preko 360 (PathPilot ne počinje brojati A ispočetka) te pomake koji zakreću os A zapisuje u inverznom vremenu (`G93`), ograničene posmakom i brzinom osi A navedenom za stroj. `haas.cps` također postprocesira kontinuirane pomake osi A oko X bez TCP-a, uz gore navedena pravila za posmak. Postprocesori koji ne podržavaju taj način rada odbijaju ga. Pogledajte [Strojevi, kinematika i TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Rotacijske operacije provode radijalnu provjeru polja: pojas glodala uspoređuje se s prilagođenom plohom, pripremkom i izratkom radi otkrivanja neželjenog zarezivanja alata u izradak. Kod mreže uvezene grublje od obećanog taj se višak oduzima od odstupanja koje provjera dopušta, a preko toga operacija se odbija. Pripremak je tijelo pripremka zadano u stezanju.

## Čeone plohe i stezna glava

Rotary Parallel završno obrađuje cijeli model, uključujući njegove dvije čeone plohe, sve do osi. Šipka na rotacijskoj osi stegnuta je na jednom kraju. Ako model završava ondje gdje se šipka nastavlja u steznu glavu, prolaz po toj čeonoj plohi znači rez kroz šipku. Zato Rotary Parallel očitava pripremak. Ako se pripremak nastavlja iza nekog kraja modela za više od jednog promjera alata, središte kugle ne prelazi taj kraj: čeona ploha ostaje neobrađena, a napomena na operaciji navodi o kojem je kraju riječ. Ako pripremak završava zajedno s modelom ili se nastavlja za jedan promjer alata ili manje, čeona se ploha reže do osi. Neka pripremak bude dug kao stvarna šipka, kako bi CamCraft vidio materijal koji se ondje nalazi, a program provjerite probnim rezom u zraku. Nijedna postavka ne mijenja ovo pravilo.

Rotary Offset treba dva okretaja rotacijske osi za svaku razinu koja reže. Isporučena datoteka za microARC 4 ne navodi granicu hoda osi A i dopušta neprekidno brojanje kuta A. Prijašnje odbijanje zbog hoda -360..360 više se ne primjenjuje. Prilagođena datoteka s opisom stroja može navesti hod osi A; postprocesor odbija vrijednost kuta koja prelazi tu granicu. Time se ne mogu provjeriti postavke upravljačke jedinice, kabeli ni naprave stvarnog stroja.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Rotacijska os na desnoj strani radnog stola

U vodičima korak po korak ([indeksiranom](@/guide/getting-started/first-4axis-part.md) i [kontinuiranom](@/guide/getting-started/first-continuous-4axis-part.md)) stezna glava nalazi se na kraju -X: X0 je na slobodnoj čeonoj plohi šipke, a šipka se pruža prema -X. microARC 4 može stajati i na desnoj strani radnog stola. Tada je stezna glava na kraju +X, a šipka se pruža od X0 prema +X. Što se mijenja:

1. **Datoteka s opisom stroja.** Predznak rotacijskog vektora `axis` određuje smjer vrtnje osi A (`assets/machines/AGENTS.md`). Na desnoj je strani jedinica okrenuta tako da su joj krajevi zamijenili mjesta, pa pozitivan A zakreće izradak u suprotnom smjeru oko osi +X stroja. Postavite **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). To je datoteka za lijevu stranu `tormach-770mx-microarc4.mch` s vrijednošću `"axis": [-1.0, 0.0, 0.0]` na dijelu `arc4`. Postprocesor za Tormach za tu datoteku mijenja predznak svojih riječi A: nagib od 90 stupnjeva postprocesira se kao `G0 A-90` (to fiksira test `a_reversed_a_vector_posts_the_angle_negated` u `crates/app/tests/tormach_fourth_axis.rs`). Ne odlučujte samo prema strani radnog stola: odlučite prema donjoj provjeri u načinu MDI.
2. **Orijentacija izratka.** Slobodnu čeonu plohu šipke postavite na X0 u G54, a kraj uz steznu glavu prema +X. Y0 i Z0 ostaju na središnjici osi A kao i prije. Model i pripremak postavite tako da se šipka pruža od X0 prema +X, onako kako stoji na stroju. Rotary Parallel ostavlja neobrađenom čeonu plohu modela uz steznu glavu, sada na kraju +X, kada se pripremak nastavlja iza nje za više od jednog promjera alata; napomena na operaciji navodi o kojem je kraju riječ. Neka pripremak bude dug kao stvarna šipka.
3. **Provjerite smjer osi A na stroju.** U načinu MDI, s alatom dovoljno odmaknutim, iz položaja A0 izvršite `G0 A90`. Ako strana okrenuta prema prednjoj strani stroja (-Y) dođe na vrh, upotrijebite `tormach-770mx-microarc4.mch`. Ako na vrh dođe stražnja strana (+Y), upotrijebite datoteku za desnu stranu. Nakon promjene ponovno postprocesirajte. Ne pokrećite program prije nego što ova provjera prođe.

**Što daje postprocesor.** Za izradak iz [indeksiranog vodiča korak po korak](@/guide/getting-started/first-4axis-part.md), okrenut na desnu stranu tako da su mu krajevi zamijenili mjesta, postprocesor uz datoteku za desnu stranu daje program za lijevu stranu s promijenjenim predznakom svake riječi X, Y, I i J. Riječi Z se ne mijenjaju. Riječi A za lijevu stranu su `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Na desnoj su strani iste, ali za plohu ispod šipke postprocesor daje `G0 A-180`. To je isti položaj kao A180, ali se iz A90 rotacijska os okreće za 270 stupnjeva u suprotnom smjeru, a ne za 90 stupnjeva. Z je na `G53 G0 Z0` prije svakog zakretanja na zadani kut. To fiksira test `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`).

Ova stranica još nema očitanje sa simulatora za program za desnu stranu, a nema ga ni za postavku u PathPilotu koja također obrće os A. Ako takvu postavku uključite na upravljačkoj jedinici, A se obrće dva puta (jednom u postprocesoru, jednom u upravljačkoj jedinici), stoga upotrijebite samo jedno od toga i provjerite to gornjom provjerom u načinu MDI i probnim rezom u zraku.

## Postupak: završna obrada vratila na radnom stolu s osi A

1. Postavite stroj Doosan DNM ili microARC 4 i njegov postprocesor.
2. Uvezite vratilo tako da mu os leži uzduž X, a nultočku obratka postavite na središnjicu rotacijske osi.
3. Za grubu obradu dodajte **Rotary Offset**: zadajte radijalni **Stepdown** te gornju i donju postaju.
4. Dodajte **Rotary Parallel** s kuglastim alatom, uz Cusp height 0.05 te s nagibom u smjeru posmaka i bočnim nagibom postavljenima na nulu.
5. Pokrenite obje operacije i pročitajte odbijanja, ako ih ima. Postprocesirajte postprocesorom za Doosan.

Za grubu obradu istim prolazima kojima se izradak završno obrađuje, umjesto operacije Rotary Offset na kartici Passes operacije Rotary Parallel zadajte **Stepdown (radial)**, uz **Stock to leave** za završnu obradu. Ona tada izvodi svoje prolaze po razinama, od vanjskog polumjera pripremka sve do dodatka za završnu obradu, i preskače pomake koji bi rezali samo zrak. Završite drugom operacijom Rotary Parallel bez zadane dubine po koraku. Pogledajte [Dubina po koraku u operaciji Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Odaberite **Rotary Flow** u grupi **Multi-axis** desktop aplikacije ili izradite operaciju `rotary_flow` putem MCP-a. Upotrijebite kuglasto glodalo i na modelu odaberite vodeće lance. Dva lanca omeđuju jedan pojas; tri ili više njih obrađuju uzastopne pojaseve. Jedan zavojni lanac može definirati puni okretaj. Operacija provjerava prostor koji kugla prebriše u odnosu na izradak. Njezini elementi za upravljanje osi, postavke i odbijanja opisani su u [referenci za Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Za grubu obradu izratka koji nije okrugao (ovalni, izradak s bregovima, lopatica) iz šipke kao pripremka, na kartici Passes zadajte **Stepdown (radial)**. Operacija tada reže isti uzorak po razinama, pri čemu se svaka drži jednu dubinu po koraku unutar razine iznad nje, od vanjskog polumjera pripremka sve do dodatka za završnu obradu, i preskače pomake koji bi rezali samo zrak. Pojas koji ne pokriva cijeli pripremak ostavlja uza se stijenku u koju drška alata na dubokoj razini može udariti: verifikacija tada blokira postprocesiranje. Zatim završite drugom operacijom Rotary Flow bez zadane dubine po koraku. Pogledajte [Dubina po koraku u operaciji Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Odaberite **Rotary Guided** u grupi **Multi-axis** desktop aplikacije, pokraj operacije Rotary Flow, ili izradite operaciju `rotary_guided` putem MCP-a. Upotrijebite kuglasto glodalo i na modelu odaberite jedan ili više vodećih lanaca, na primjer brid žlijeba na uvijenoj šipki. Svaki prolaz ide duljinom izratka u jednom smjeru, savijen poput vodilica: vodilice usmjeravaju prolaze i ne omeđuju područje. Prolazi pokrivaju izradak sa svih strana; **Axial window** na kartici Passes ograničava ih uzduž osi.

Razrađeni postupak za šipku čije uvijanje mijenja smjer:

1. Postavite šipku na os A kao za Rotary Parallel, s okruglim pripremkom preko nje.
2. Dodajte **Rotary Guided** s kuglastim alatom (na primjer s kuglom od 6 mm).
3. Na kartici Geometry odaberite lance bridova jednog žlijeba: bridove koji se pružaju uzduž šipke u smjeru prolaza, a ne krajnje petlje (njih koristi Rotary Flow). Ctrl+click dodaje svaki dio brida žlijeba, a na oznakama piše **Guide 1**. Odaberite drugi lanac za **Guide 2** ondje gdje prvi ne doseže uzduž osi; vodilice koje se preklapaju uzduž osi moraju se jednako uvijati, inače ih operacija odbija i navodi po imenu.
4. Zadajte **Cusp height** (ili izričito zadani **Stepover**), a za obradu dijela duljine i **Axial window**.
5. Generirajte. U napomenama je navedeno gdje uvijanje mijenja smjer (desni u lijevi ili obrnuto); os A ondje mijenja smjer vrtnje. Postprocesirajte postprocesorom Tormach PathPilot: to je postprocesor na koji su vezani referentni (golden) program ove vrste i kataloški slučaj.

Za grubu obradu šipke istim prolazima prije završne obrade postavite **Stepdown (radial)** na kartici Passes prve operacije Rotary Guided, uz **Stock to leave** za završnu obradu. Ona reže prolaze po razinama, pri čemu je svaka razina jednu dubinu po koraku unutar razine iznad nje, od vanjskog polumjera pripremka prema dolje, i preskače gibanja kroz zrak. Potrebni su joj pripremak zadan u stezanju i kuglasto glodalo koje reže središtem. Zatim obavite završnu obradu drugom operacijom Rotary Guided bez dubine po koraku. Pogledajte [Dubina po koraku u operaciji Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Krajnja petlja ili druga vodilica koja se vraća unatrag duž osi, dvije vodilice koje se ne slažu na istom mjestu duž osi, ravni alat te zadani nagib naprijed (lead) ili bočni nagib odbijaju se uz poruku koja ih imenuje. Postavke i potpuni popis nalaze se u [referenci za Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Nije implementirano

- Omatanje 2D crteža (teksta za graviranje ili uzorka) oko valjka. Operacije graviranja (Engrave) i Trace režu u ravnim ravninama; nijedna operacija ne razvija crtež na rotacijsku os.
- Posmak s inverznim vremenom (inverse-time) za proizvoljne konfiguracije rotacijskih osi. Kontinuirani načini rada za Tormach i Haas pokrivaju stol A oko osi X.
- Postavka za aksijalnu granicu operacije Rotary Parallel. Samo pripremak određuje koja čeona ploha ostaje.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
