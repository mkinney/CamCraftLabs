+++
title = "Kontinuirana obrada u 4 ose: operacije s obrtnom osom"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided: završna obrada i gruba obrada na obrtnoj osi."
weight = 3
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Kod kontinuirane obrade u 4 ose obrtna osa se okreće dok alat izvodi rez. U programu CamCraft to uključuje pet operacija **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided. Prve tri obrađuju rotacijski oblik, kao što je vratilo ili pripremak za brijeg (cam). Rotary Flow obrađuje pojas između odabranih vodećih lanaca; Rotary Guided vodi prolaze po dužini dijela, usmjeravane odabranim vodećim lancima. Njihove postavke, zadane vrijednosti i odbijanja opisani su u referenci [Višeosne operacije](@/guide/multi-axis/operations-multiaxis.md); ova stranica obuhvata ono što referenca ne obuhvata: kako se osa usklađuje s mašinom, posmak, postprocesore i razrađen primjer.

## Kako se određuje osa

Na kartici Passes, **Rotation axis** navodi smjer ose operacije. Ako operacija nema osu, CamCraft koristi liniju obrtne ose montirane mašine kroz nultu tačku radnog predmeta. Ako nijedno nije navedeno, osu određuje prilagođavanjem prema mreži poligona. Model se mora slagati s tako određenom osom. Neslaganje se odbija, uz poruku koja ga imenuje.

Postavite nultu tačku radnog predmeta na središnju liniju obrtne ose. Na stolu A oko X, osa ide duž X. Slovo ose u postprocesiranom programu dolazi od montirane mašine: A na Doosan DNM, microARC 4 ili HRT210, a C na `millturn.mch`. Provjera mašine pri postprocesiranju i dalje ocjenjuje doseg i hod.

## Posmak pri kretanju obrtne ose

`tormach.cps` koristi posmak u inverznom vremenu (`G93`) za simultana kretanja A oko X. Kao vrijeme takvog kretanja uzima se ono od sljedeća dva vremena koje je duže: vrijeme potrebno da alat pređe postprocesiranu trajektoriju posmakom operacije ili vrijeme potrebno da se A okrene brzinom koju navodi datoteka s opisom mašine. Kretanje koje samo okreće A ostaje u `G94` s F u stepenima po minuti. `G94` se vraća prije svakog kretanja čiji posmak nije `G93` i na kraju sekcije. Datoteka s opisom mašine mora navesti brzinu ose A (`max_normal_speed`), inače postprocesor odbija. [Vaš prvi program za kontinuiranu obradu u 4 ose](@/guide/getting-started/first-continuous-4axis-part.md) objašnjava takav program red po red.

`haas.cps` koristi isto vremensko pravilo za A oko X, uz tri razlike koje proizlaze iz Haas priručnika. Kretanje koje samo okreće A također je `G93` kretanje: u `G94` upravljačka jedinica pretvara F u brzinu ose A preko postavke Setting 34 (prečnik dijela), koju postprocesor ne može vidjeti. Brzi hod koji okreće A izvodi se kao `G93 G1` najbržim navedenim linearnim posmakom mašine, a ne kao `G0`: u brzom hodu Haas ose stižu u različito vrijeme. Riječ F iznosi najviše 45000, što je najveći `G93` F koji dozvoljava Haas NGC priručnik. Uz opciju **Use rotary brake codes**, M11 dolazi prije prvog `G93` kretanja, a M10 poslije `G94`.

Ostali isporučeni postprocesori za kretanje sa zakretanjem pišu običnu F riječ, bez pretvaranja u inverzno vrijeme ili stepene po minuti. Gdje datoteka s opisom mašine navodi brzinu obrtne ose, provjera mašine ocjenjuje kretanje prema toj brzini, a `fanuc-lathe.cps` odbija brzi hod C ose kada mašina ne navodi brzinu za C. Kod tih postprocesora upravljačka jedinica koja za simultana kretanja zahtijeva posmak u inverznom vremenu ne može koristiti ispisani program takav kakav jeste.

## Postprocesori za kontinuirana kretanja obrtne ose

Postprocesori s TCP izlazom ispisuju obrtnu osu koja se mijenja tokom rezanja: `fanuc.cps` i `doosan-dnm.cps`. `tormach.cps` bez TCP-a ispisuje A oko X koja se mijenja unutar operacije: sam preračunava svaku tačku u koordinatni sistem radnog stola, nastavlja brojati A preko 360 (PathPilot ne vraća A na početak nakon punog okreta) i kretanja koja okreću A ispisuje u inverznom vremenu (`G93`), ograničena posmakom i navedenom brzinom A ose mašine. `haas.cps` također ispisuje kontinuirana kretanja A oko X bez TCP-a, s gore navedenim pravilima za posmak. Postprocesori koji ne podržavaju taj način rada odbijaju ga. Pogledajte [Mašine, kinematika i TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Operacije s obrtnom osom provode radijalnu provjeru polja: pojas glodala provjerava se prema prilagođenoj ovojnici, pripremku i dijelu radi neželjenog zasijecanja. Mreža uvezena grublje nego što je obećano svoj višak odstupanja oduzima od dozvoljenog odstupanja, a preko toga operacija se odbija. Pripremak je tijelo pripremka iz postavke.

## Čeone površine i stezna glava

Rotary Parallel vrši završnu obradu cijelog modela, a to uključuje i njegove dvije čeone površine, sve do ose. Šipka na obrtnoj osi drži se na jednom kraju. Ako model završava tamo gdje se šipka nastavlja u steznu glavu, prolaz po toj čeonoj površini je rez kroz šipku. Zato Rotary Parallel čita pripremak. Gdje se pripremak nastavlja preko kraja modela za više od jednog prečnika alata, centar loptastog vrha ne prelazi taj kraj: čeona površina se ostavlja, a napomena na operaciji navodi o kojem je kraju riječ. Gdje pripremak završava zajedno s modelom, ili se nastavlja za jedan prečnik alata ili manje, čeona površina se reže do ose. Napravite pripremak dugim koliko i stvarna šipka, tako da CamCraft vidi materijal koji tamo postoji, i provjerite program probnim rezom u prazno. Nijedna postavka ne mijenja ovo pravilo.

Rotary Offset za svaki nivo na kojem postoji rez koristi dva okretaja obrtne ose. Isporučena datoteka za microARC 4 ne navodi ograničenje hoda A ose i dozvoljava neprekidno brojanje A. Ranije odbijanje zbog hoda od -360..360 više se ne primjenjuje. Vlastita datoteka s opisom mašine može navesti hod A ose; postprocesor odbija vrijednost koja prelazi to ograničenje. Time se ne provjeravaju postavke upravljačke jedinice, kablovi ni stezne naprave stvarne mašine.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Obrtna osa na desnoj strani radnog stola

Vodiči korak po korak ([indeksirana obrada](@/guide/getting-started/first-4axis-part.md) i [kontinuirana obrada](@/guide/getting-started/first-continuous-4axis-part.md)) postavljaju steznu glavu na -X kraj: X0 je na slobodnoj čeonoj površini šipke, a šipka se pruža prema -X. microARC 4 može stajati i na desnoj strani radnog stola. Tada je stezna glava na +X kraju, a šipka se od X0 pruža prema +X. Šta se mijenja:

1. **Datoteka s opisom mašine.** Predznak vektora `axis` obrtne ose određuje smisao okretanja A (`assets/machines/AGENTS.md`). Na desnoj strani jedinica je okrenuta tako da su joj krajevi zamijenjeni, pa pozitivna A okreće dio u suprotnom smjeru oko mašinske ose +X. Montirajte **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). To je datoteka za lijevu stranu `tormach-770mx-microarc4.mch` s `"axis": [-1.0, 0.0, 0.0]` na dijelu `arc4`. Tormach postprocesor za ovu datoteku mijenja predznak svojih A riječi: zakretanje od 90 stepeni ispisuje se kao `G0 A-90` (utvrđeno testom `a_reversed_a_vector_posts_the_angle_negated` u `crates/app/tests/tormach_fourth_axis.rs`). Nemojte odlučivati samo prema strani radnog stola: odlučite prema donjoj MDI provjeri.
2. **Orijentacija dijela.** Postavite slobodnu čeonu površinu šipke na G54 X0, a kraj kod stezne glave prema +X. Y0 i Z0 ostaju na središnjoj liniji A ose kao i prije. Postavite model i pripremak tako da se šipka od X0 pruža prema +X, onako kako stoji na mašini. Rotary Parallel ostavlja čeonu površinu modela kod stezne glave, sada na +X kraju, kada se pripremak nastavlja preko nje za više od jednog prečnika alata; napomena na operaciji navodi o kojem je kraju riječ. Napravite pripremak dugim koliko i stvarna šipka.
3. **Provjerite smisao okretanja A na mašini.** U MDI načinu, s alatom dobro odmaknutim, iz A0 pokrenite `G0 A90`. Ako strana okrenuta prema prednjoj strani mašine (-Y) dođe gore, koristite `tormach-770mx-microarc4.mch`. Ako gore dođe stražnja strana (+Y), koristite datoteku za desnu stranu. Nakon promjene ponovo obradite postprocesorom. Ne pokrećite program prije nego što ova provjera prođe.

**Šta daje postprocesor.** Dio iz [vodiča za indeksiranu obradu](@/guide/getting-started/first-4axis-part.md), preokrenut s kraja na kraj na desnu stranu uz datoteku za desnu stranu, daje program kao za lijevu stranu, ali s promijenjenim predznakom svake X, Y, I i J riječi. Z riječi se ne mijenjaju. A riječi za lijevu stranu su `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Na desnoj strani su iste, ali za površinu ispod šipke ispisuje se `G0 A-180`. To je isti položaj kao A180, ali se iz A90 obrtna osa okreće 270 stepeni u suprotnom smjeru, a ne 90 stepeni. Z je na `G53 G0 Z0` prije svakog indeksiranja. Test `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) to utvrđuje.

Ova stranica još nema očitanje sa simulatora za program za desnu stranu, niti za PathPilot postavku koja također obrće A. Ako takvu postavku uključite na upravljačkoj jedinici, A se obrće dva puta (jednom u postprocesoru, jednom u upravljačkoj jedinici), zato koristite samo jedno od toga dvoga i provjerite to gornjom MDI provjerom i probnim rezom u prazno.

## Recept: završna obrada vratila na A radnom stolu

1. Montirajte mašinu Doosan DNM ili microARC 4 i njen postprocesor.
2. Uvezite vratilo s osom duž X i postavite nultu tačku radnog predmeta na središnju liniju obrtne ose.
3. Dodajte **Rotary Offset** za grubu obradu: zadajte radijalni **Stepdown** te gornju i donju stanicu.
4. Dodajte **Rotary Parallel** s loptastim alatom, Cusp height 0.05, uz prednje i bočno zakretanje jednako nuli.
5. Pokrenite obje i pročitajte razloge odbijanja, ako ih ima. Obradite Doosan postprocesorom.

Za grubu obradu istim prolazima kojima se vrši završna obrada dijela, na kartici Passes operacije Rotary Parallel, umjesto Rotary Offset, zadajte **Stepdown (radial)**, uz **Stock to leave** za završnu obradu. Tada ona reže svoje prolaze po nivoima, od vanjskog radijusa pripremka naniže do dodatka za obradu, i preskače kretanja koja bi rezala samo zrak. Završite drugom operacijom Rotary Parallel bez zadane dubine rezanja. Pogledajte [Dubina rezanja u Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Odaberite **Rotary Flow** u grupi **Multi-axis** desktop aplikacije ili kreirajte operaciju `rotary_flow` putem MCP-a. Koristite loptasti alat i odaberite vodeće lance na modelu. Dva lanca omeđuju jedan pojas; tri ili više njih obrađuju uzastopne pojaseve. Jedan zavojni lanac može definirati puni okretaj. Operacija provjerava prostor koji loptasti vrh prebriše prema dijelu. Njene kontrole za osu, postavke i razlozi odbijanja nalaze se u [referenci za Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Za grubu obradu iz šipkastog pripremka dijela koji nije okrugao (ovalni dio, dio s bregovima, lopatica), zadajte **Stepdown (radial)** na kartici Passes. Operacija tada reže isti obrazac po nivoima, pri čemu je svaki za jednu dubinu rezanja unutar nivoa iznad, od vanjskog radijusa pripremka naniže do dodatka za obradu, i preskače kretanja koja bi rezala samo zrak. Pojas koji ne pokriva cijeli pripremak ostavlja pored sebe stijenku, u koju drška alata na dubokom nivou može udariti: provjera tada blokira postprocesor. Zatim završite drugom operacijom Rotary Flow bez zadane dubine rezanja. Pogledajte [Dubina rezanja u Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Odaberite **Rotary Guided** u grupi **Multi-axis** desktop aplikacije, pored Rotary Flow, ili kreirajte operaciju `rotary_guided` putem MCP-a. Koristite loptasti alat i na modelu odaberite jedan ili više vodećih lanaca, na primjer rub utora uvijene šipke. Svaki prolaz ide dužinom dijela u jednom smjeru, savijen poput vodilja: vodilje usmjeravaju prolaze i ne ograničavaju područje. Prolazi pokrivaju dio sve ukrug; **Axial window** na kartici Passes ograničava ih duž ose, tj. u aksijalnom smjeru.

Razrađen recept za šipku čija uvijenost mijenja smjer (lijevo/desno):

1. Montirajte šipku na A osu kao za Rotary Parallel, s okruglim pripremkom preko nje.
2. Dodajte **Rotary Guided** s loptastim alatom (na primjer, kugla od 6 mm).
3. Na kartici Geometry odaberite rubne lance jednog utora: rubove koji idu duž šipke u smjeru prolaza, a ne krajnje petlje (njih uzima Rotary Flow). Ctrl+klik dodaje svaki dio ruba utora, a na oznakama piše **Guide 1**. Odaberite drugi lanac za **Guide 2** tamo gdje prvi ne doseže duž ose; vodilje koje se preklapaju duž ose moraju biti jednako uvijene, inače ih operacija odbija i navodi ih po imenu.
4. Zadajte **Cusp height** (ili navedeni **Stepover**) i, za obradu samo dijela dužine, **Axial window** (aksijalni prozor).
5. Generišite putanju. Napomene navode gdje uvijanje mijenja smjer; tu osa A mijenja smjer obrtanja. NC program izradite postprocesorom Tormach PathPilot: to je postprocesor koji za ovu vrstu fiksiraju referentni (golden) program i slučaj iz kataloga.

Da biste prije završne obrade izvršili grubu obradu šipke istim prolazima, na kartici Passes prve operacije Rotary Guided zadajte **Stepdown (radial)**, uz **Stock to leave** za završnu obradu. Ona reže prolaze po nivoima, pri čemu je svaki za jednu dubinu rezanja unutar nivoa iznad, počevši od vanjskog radijusa pripremka naniže, i preskače prazan hod. Potrebni su joj pripremak iz postavke i loptasto glodalo koje reže po centru. Zatim izvršite završnu obradu drugom operacijom Rotary Guided bez zadate dubine rezanja po prolazu. Pogledajte [Dubina rezanja u operaciji Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Krajnja petlja ili druga vodilica koja se vraća unazad duž ose, dvije vodilice koje se ne slažu na istom mjestu duž ose, ravni alat i zadato prednje (lead) ili bočno zakretanje alata odbijaju se, uz navođenje po imenu. Postavke i potpuni spisak nalaze se u [referenci za Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Nije implementirano

- Omotavanje 2D crteža (teksta za graviranje ili šare) oko cilindra. Engrave i Trace izrađuju rez u ravnoj ravni; nijedna operacija ne razvija crtež na obrtnu osu.
- Posmak u režimu inverznog vremena za proizvoljne konfiguracije obrtnih osa. Kontinuirani režimi za Tormach i Haas pokrivaju obrtni sto ose A oko X.
- Postavka za aksijalnu granicu operacije Rotary Parallel. Samo pripremak određuje koja čeona površina na kraju ostaje.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
