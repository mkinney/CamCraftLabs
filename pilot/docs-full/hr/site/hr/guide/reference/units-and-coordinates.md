+++
title = "Jedinice i koordinate"
description = "U kojoj je jedinici svaki broj i od kojeg se koordinatnog sustava mjeri svaka koordinata."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Većina pogrešaka s jedinicama i koordinatama nastaje zbog pretpostavke da dva broja imaju zajedničku jedinicu ili nultočku, a nemaju je. Ova stranica za svaku vrstu broja u CamCraftu navodi u čemu se mjeri i odakle.

## Jedinica dokumenta i jedinica programa

Unutar CamCrafta svaka je duljina uvijek u milimetrima. **Jedinica dokumenta** (milimetri ili inči, bira se postavkom **Units** na stranici Setup > Stock) samo je leća kroz koju gledate: mijenja način na koji se duljine i posmaci prikazuju i upisuju te kako ih poruke navode. Vrijednost upisana u inčima pretvara se u milimetre pri unosu, a pohranjena geometrija i parametri ne mijenjaju se kad leću vratite natrag.

**Jedinica programa** je ona koju zapisuje postprocesor, a to je jedinica dokumenta: svakom se postprocesoru prenosi taj izbor, nikad jedinica iz datoteke s opisom stroja.

- Većina postprocesora zapisuje programe u milimetrima ili inčima. Postavite dokument na inče i generirajte program u inčima.
- Postprocesori Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM i Sodick LN2W zapisuju samo milimetre i odbijaju dokument u inčima porukom koja ga izričito navodi.
- Izbor završne jedinice na stranici **Post** ("Program's unit", "Inch (G20)", "mm (G21)") određuje samo koju riječ za jedinicu postprocesor koji to podržava zapisuje prije kraja programa, kako upravljačka jedinica ne bi ostala u drugoj jedinici. Zadana postavka ostavlja na snazi jedinicu samog programa.

Prije pokretanja svog prvog programa provjerite riječ za jedinicu i nekoliko koordinata.

<a id="imported-models"></a>

## Uvezeni modeli

- **STEP** navodi svoju jedinicu duljine u datoteci. CamCraft je čita prije izgradnje bilo kakve geometrije: milimetri, metri i drugi SI prefiksi te jedinice temeljene na pretvorbi, kao što je inč, pri uvozu se preračunavaju u milimetre. Sažetak uvoza na statusnom retku imenuje jedinicu, na primjer `length unit: in (stated by the file)`. Datoteka čiji se konteksti ne slažu ili čiju jedinicu CamCraft ne može pretvoriti odbija se porukom koja je imenuje, umjesto da se jedinica nagađa.
- **STEP datoteka koja ne navodi jedinicu duljine** nikad se ne čita u nagađanoj jedinici. Desktop aplikacija pita u kojoj je jedinici model nacrtan: **Millimeters (mm)** ili **Inches (in)**. Zatim uvozi datoteku u toj jedinici, a u sažetku piše `stated at import`. **Cancel** ne uvozi ništa. Pitanje se ponovno pojavljuje pri sljedećem uvozu te datoteke. Skripta ili MCP klijent navodi jedinicu pomoću `units` (`"mm"` ili `"in"`); bez toga se uvoz odbija. Držač alata ili naprava iz takve datoteke odbija se: ponovno izvezite datoteku s njezinom jedinicom.
- **STL** i **OBJ** ne sadrže jedinicu. Čitači ne primjenjuju nikakvo mjerilo, pa se njihovi brojevi uzimaju takvi kakvi jesu, to jest kao milimetri. Zato model izvezen u inčima stiže 25.4 puta premalen.
- **DXF i SVG profili** 2D su crteži koji leže na gornjoj plohi pripremka u stezanju (`import_dxf` i `import_svg` preko MCP-a, `cam.importDxf` i `cam.importSvg` u skriptama). DXF svoju jedinicu navodi u `$INSUNITS`. SVG svoju veličinu navodi u `width` i `height` elementa `<svg>`: mm, cm, in, pt, pc ili px (96 px po inču), uz `viewBox` za jedinice crteža. Crtež koji ne navodi ni jedno ni drugo odbija se uz poruku koja ga imenuje sve dok ne zadate jedinicu jedne jedinice crteža (mm ili in); ona se nikada ne pogađa. Os Y u SVG-u usmjerena je prema dolje, pa je CamCraft preokreće: crtež izgleda kao u programu Inkscape ili Illustrator. Kružni lukovi ostaju lukovi; Bézierove krivulje i ostale elipse pretvaraju se u kratke dužine unutar 0.005 mm. Uvoz primjenjuje transformacije grupa i koristi oznake ili ID-ove grupa najviše razine kao slojeve skice. Sufiks jedinice uz veličinu kao što je `10MM` čita se bez obzira na velika i mala slova. Za SVG bez fizičke veličine proslijedite `units: "mm"` ili `units: "in"` u opcijama uvoza. Za SVG sa zadanom veličinom izostavite `units`. Uvoz preskače tekst, slike, isječne putanje, maske i markere te ih prebrojava u odgovoru. Prije izvoza u uređivaču pretvorite tekst u krivulje (paths). Ispuna i potez (stroke) ne čitaju se: oblik s potezom uvozi se kao njegova središnja linija, a ne kao kontura poteza. Da biste rezali po konturi, u uređivaču pretvorite potez u krivulju (path). Tablica stilova smije sadržavati samo pravila za bojanje i tekst. Datoteka s pravilom koje skriva, pomiče ili mijenja veličinu oblika, s elementom animacije ili s referencom na DOCTYPE entitet odbija se uz poruku koja to imenuje: uvoz nikada ne reže oblik koji uređivač prikazuje u drukčijoj veličini ili ga uopće ne prikazuje.
- **Provjerite veličinu nakon svakog uvoza.** Stranica Stock prikazuje veličinu i protezanje modela. Usporedite jednu kotu koju znate, na primjer ploču od 2 in koja bi trebala pokazivati 50.8 mm (ili 2.0000 in kad je dokument u inčima). Rezultat koji odstupa 25.4 puta znači da jedinica datoteke nije bila ona koja se pretpostavljala.
- **Ograničenje broja faceta za STEP** najveći je broj trokuta koje jedan uvoz STEP datoteke smije stvoriti pri teselaciji (polje na stranici modela; argument `facetBudget` naredbe `cam.import` u skriptama). To je ograničenje kvalitete, a ne jedinica, no prenisko postavljeno ograničenje daje grub model. Vrijednost izvan dopuštenog raspona odbija se uz poruku koja je imenuje, a ograničenje se bilježi uz model samo kad se razlikuje od zadanog.

## Alati, biblioteke alata, strojevi i držači alata

- Datoteka **biblioteke alata** (`format: camcraft-tools`) ima neobavezno polje `units` na najvišoj razini. Čitači prihvaćaju samo `mm` (ili izostavljeno `units`) i odbijaju sve ostalo ("lengths are mm"). Svaki broj u datoteci je u milimetrima, bez obzira na jedinicu dokumenta.
- **Datoteka s opisom stroja** (`.mch`) navodi vlastitu jedinicu duljine u `kinematics.default.units.length`: `mm`, ili `inch` / `inches`. Kad navodi inče, čitač pri učitavanju množi s 25.4 svaku udaljenost i svaku udaljenost po minuti, pa se hodovi, sigurni povrat alata i slični brojevi navode u jedinici datoteke, a koriste u milimetrima. List svojstava stroja prikazuje brojeve onako kako su navedeni u datoteci. `units.angle` je u stupnjevima. Jedinica duljine koja nije mm ni inč dovodi do odbijanja datoteke.
- **Držači alata i naprave** su mreže, pa za njih vrijedi pravilo za modele: brojevi u mreži su u milimetrima, osim ako STEP datoteka navodi drukčije. STEP datoteka koja ne navodi jedinicu ondje se odbija. Duljine zadane naredbama softverskih alata (tools) i MCP naredbama su u milimetrima, a ne u jedinici dokumenta.

## Koordinatni sustavi i koordinate

1. **Koordinatni sustav modela.** Koordinate uvezene geometrije (u milimetrima, nakon primjene jedinice iz STEP datoteke).
2. **Koordinatni sustav stezanja.** U svakom stezanju izradak se može držati drukčije: poravnanje izratka je kruta transformacija iz koordinatnog sustava modela u stezanje, kojom se određuje koja je ploha na radnom stolu ili koji se brid pruža duž osi X. Pripremak, WCS i naprave stezanja postavljaju se u tom koordinatnom sustavu.
3. **WCS (koordinatni sustav obratka).** Svako stezanje ima točno jedan: ishodište i osi. Svi odabiri kojima se on postavlja (uloge ishodišta te osi X, Y i Z iz značajki u prikazu modela ili raster sidrišnih točaka) stavljaju u red istu naredbu koja se može poništiti. Visine "from the work offset" (od nultočke obratka) čitaju taj isti WCS.
4. **Riječ za nultočku obratka.** `G54` do `G59` samo je oznaka koju postprocesor zapisuje za WCS stezanja. Njezina promjena ništa ne pomiče; njome se ne odabire nikakvo pohranjeno ishodište. Stezanje bez oznake zapisuje `G54`. Program u jednoj datoteci u kojem dva stezanja ispisuju istu riječ s različitim položajima odbija se jer upravljačka jedinica ima samo jedan registar po riječi.
5. **Koordinatni sustav stroja.** Vlastite koordinate upravljačke jedinice. Program je izražen u koordinatama WCS-a: postprocesor oduzima ishodište WCS-a od globalnih koordinata, a upravljačka jedinica pri izvođenju ponovno dodaje svoju pohranjenu vrijednost `G54`. Nultočka stroja je ono što u upravljačkoj jedinici postavite dodirivanjem.

Postprocesor prenosi translaciju, kao i nultočku obratka zakrenutu oko Z na postprocesorima i operacijama koji to podržavaju (uračunato u XY ili vlastitom rotacijom upravljačke jedinice). Nagnuta nultočka obratka odbija se uz poruku koja je imenuje. Rotacija oko Z također se odbija ondje gdje nije provjerena, na primjer kod mjerenja sondom, EDM-a, tokarenja, rada s rotacijskom osi, višeosne obrade i 3+2 obrade s nagibom; ondje upotrijebite poravnanje izratka u stezanju.

**Zašto je nultočka osi Z važna.** Svaka ispisana vrijednost Z odnosi se na ishodište WCS-a. Ako je ishodište na vrhu pripremka, dubina od 5 mm ispisuje se kao `Z-5`; ako je na radnom stolu, isti se rez ispisuje kao pozitivan Z. Na upravljačkoj jedinici dodirivanjem postavite nultočku na mjestu na koje ste stavili ishodište WCS-a, inače će program biti pomaknut za tu razliku.

## Pripremak

Pripremak je kvadar, valjak ili tijelo izrađeno iz modela, postavljen u koordinatnom sustavu stezanja, kao i WCS. Ishodište WCS-a je nultočka od koje se program piše, a pripremak je samo materijal; jedno ne određuje drugo. Kod kvadra ili valjka koji je poravnat s osima stezanja (nije zakošen) zakretanje izratka zadržava dodatak za obradu pripremka na svakoj strani, tako da gornja strana ostaje gornja. Drugo stezanje može umjesto toga preuzeti materijal koji ostavi prethodno stezanje.

## Rotacijske osi i tokarilice

- Kutovi su svugdje u stupnjevima: u datotekama s opisom stroja, hodovima rotacijskih osi i riječima programa.
- Vektor `axis` rotacijske osi određuje njezin smjer, a predznak vektora smisao vrtnje: `[1, 0, 0]` znači da pozitivan A zakreće alat oko +X prema pravilu desne ruke u odnosu na izradak. Stroj koji se zakreće u suprotnom smislu navodi `[-1, 0, 0]`, a postprocesor Tormach zbog toga mijenja predznak svojih A riječi.
- Postprocesori za tokarilice (Fanuc Lathe, Tormach lathe) koriste X kao **promjer**: riječ X jednaka je dvostrukom polumjeru od osi rotacije, u ravnini G18 (ZX).

## Česte pogreške

- Shema ili skripta koja agentu navede pogrešnu jedinicu za odmak držača alata postavila bi držač alata s pogreškom od 25.4 puta: brojevi koji se zadaju softverskim alatima (tools) i MCP-u su u milimetrima, bez obzira na to što dokument prikazuje.
- STL ili OBJ u inčima uvezen bez provjere veličine (25.4 puta premalen).
- Mjerenje nultočke osi Z od pogrešnog mjesta ili označavanje stezanja s `G55`, a da `G55` u upravljačkoj jedinici nikada nije postavljen dodirivanjem.
- Čitanje brojeva iz datoteke s opisom stroja kao milimetara kad datoteka navodi `inch`.
- Čitanje riječi X na tokarilici kao polumjera.
- Čitanje broja u poruci o odbijanju u pogrešnoj jedinici: provjerite jedinicu koju poruka navodi.

Pogledajte i [Stezanja](@/guide/set-up/setups.md) te [Postprocesiranje](@/guide/check-and-post/posting.md).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
