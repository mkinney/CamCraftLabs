+++
title = "Jedinice i koordinate"
description = "U kojoj je jedinici svaki broj i od kojeg se koordinatnog sistema mjeri svaka koordinata."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Većina grešaka s jedinicama i koordinatama nastaje zbog pretpostavke da dva broja imaju istu jedinicu ili istu nultu tačku, a nemaju. Ova stranica za svaku vrstu broja u CamCraftu navodi u čemu se mjeri i odakle.

## Jedinica dokumenta i jedinica programa

Unutar CamCrafta svaka dužina je uvijek u milimetrima. **Jedinica dokumenta** (milimetri ili inči, bira se postavkom **Units** na stranici Setup > Stock) samo je leća kroz koju se gleda: mijenja način na koji se dužine i posmaci prikazuju i unose, te kako ih navode poruke. Vrijednost unesena u inčima pretvara se u milimetre pri unosu, a sačuvana geometrija i parametri ne mijenjaju se kada leću vratite nazad.

**Jedinica programa** je ona koju ispisuje postprocesor, a to je jedinica dokumenta: svakom postprocesoru se prosljeđuje taj izbor, a nikada izbor iz datoteke s opisom mašine.

- Većina postprocesora ispisuje programe u milimetrima ili inčima. Postavite dokument na inče i generišite program u inčima.
- Postprocesori za Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie žičanu eroziju (Agie Wire EDM) i Sodick LN2W ispisuju samo milimetre, a dokument u inčima odbijaju uz poruku koja ga imenuje.
- Izbor završnih jedinica na stranici **Post** ("Program's unit", "Inch (G20)", "mm (G21)") određuje samo koju riječ za jedinicu postprocesor koji to podržava ispisuje prije kraja programa, kako upravljačka jedinica ne bi ostala na drugoj mjernoj jedinici. Zadana vrijednost ostavlja na snazi vlastitu jedinicu programa.

Prije pokretanja svog prvog programa provjerite riječ za jedinicu i nekoliko koordinata u njemu.

<a id="imported-models"></a>

## Uvezeni modeli

- **STEP** navodi svoju jedinicu za dužinu u datoteci. CamCraft je čita prije nego što se izgradi bilo kakva geometrija: milimetri, metri i drugi SI prefiksi, kao i jedinice zasnovane na pretvaranju, poput inča, pri uvozu se preračunavaju u milimetre. Sažetak uvoza u statusnom redu imenuje jedinicu, na primjer `length unit: in (stated by the file)`. Datoteka čiji se konteksti ne slažu ili čiju jedinicu CamCraft ne može pretvoriti odbija se uz poruku koja je imenuje, umjesto da se jedinica pogađa.
- **STEP datoteka u kojoj nije navedena jedinica za dužinu** nikada se ne čita s pogođenom jedinicom. Desktop aplikacija pita u kojoj je jedinici model nacrtan: **Millimeters (mm)** ili **Inches (in)**. Zatim uvozi datoteku u toj jedinici, a u sažetku piše `stated at import`. **Cancel** ne uvozi ništa. Pitanje se ponovo pojavljuje pri sljedećem uvozu te datoteke. Skripta ili MCP klijent navodi jedinicu pomoću `units` (`"mm"` ili `"in"`); bez toga se uvoz odbija. Držač alata ili stezna naprava iz takve datoteke se odbija: ponovo izvezite datoteku s njenom jedinicom.
- **STL** i **OBJ** ne sadrže jedinicu. Čitači ne primjenjuju nikakvo skaliranje, pa se njihovi brojevi uzimaju kakvi jesu, to jest kao milimetri. Model izvezen u inčima zato stiže 25.4 puta premalen.
- **DXF i SVG profili** su 2D crteži koji leže na gornjoj plohi pripremka u postavci (`import_dxf` i `import_svg` preko MCP-a, `cam.importDxf` i `cam.importSvg` u skriptama). DXF navodi svoju jedinicu u `$INSUNITS`. SVG navodi svoju veličinu u `width` i `height` elementa `<svg>`: mm, cm, in, pt, pc ili px (96 px po inču), a `viewBox` daje jedinice crteža. Crtež koji ne navodi ni jedno ni drugo odbija se, uz poruku koja ga imenuje, dok ne zadate jedinicu jedne jedinice crteža (mm ili in); ona se nikada ne pogađa. Osa Y u SVG-u pokazuje prema dolje, pa je CamCraft okreće: crtež izgleda kao u programima Inkscape ili Illustrator. Kružni lukovi ostaju lukovi; Bézierove krive i ostale elipse pretvaraju se u kratke linije unutar 0.005 mm. Uvoz primjenjuje transformacije grupa i koristi oznake ili ID-ove grupa najvišeg nivoa kao slojeve skice. Sufiks jedinice u veličini kao što je `10MM` čita se bez obzira na velika i mala slova. Za SVG bez fizičke veličine proslijedite `units: "mm"` ili `units: "in"` u opcijama uvoza. Za SVG koji ima veličinu izostavite `units`. Uvoz preskače tekst, slike, putanje za izrezivanje (clip paths), maske i markere te ih broji u odgovoru. Prije izvoza pretvorite tekst u putanje u uređivaču. Ispuna i linija obrisa (stroke) ne čitaju se: oblik s linijom obrisa uvozi se kao njena središnja linija, a ne kao kontura same linije. Da biste napravili rez po konturi linije obrisa, u uređivaču pretvorite liniju obrisa u putanju. Tablica stilova smije sadržavati samo pravila za bojenje i tekst. Datoteka s pravilom koje skriva, pomjera ili mijenja veličinu oblika, s elementom animacije ili s referencom na DOCTYPE entitet odbija se uz poruku koja je imenuje: uvoz nikada ne pravi rez po obliku koji uređivač prikazuje u drugoj veličini ili ga uopće ne prikazuje.
- **Provjerite veličinu nakon svakog uvoza.** Stranica Stock prikazuje veličinu i gabarite modela. Uporedite jednu mjeru koju poznajete, na primjer ploču od 2 in koja treba pokazivati 50.8 mm (ili 2.0000 in kada je dokument u inčima). Ako rezultat odstupa 25.4 puta, jedinica datoteke nije bila ona koja se pretpostavljala.
- **Budžet STEP faceta** je najveći broj trouglova koji jedan STEP uvoz smije proizvesti pri teselaciji (polje na stranici modela; argument `facetBudget` komande `cam.import` u skriptama). To je granica kvaliteta, a ne jedinica, ali prenisko postavljen budžet daje grub model. Vrijednost izvan dozvoljenog raspona odbija se uz poruku koja je imenuje, a budžet se bilježi uz model samo kada se razlikuje od zadanog.

## Alati, biblioteke alata, mašine i držači alata

- Datoteka **biblioteke alata** (`format: camcraft-tools`) ima neobavezno polje `units` na najvišem nivou. Čitači prihvataju samo `mm` (ili izostavljeno `units`) i odbijaju sve ostalo ("lengths are mm"). Svaki broj u datoteci je u milimetrima, bez obzira na jedinicu dokumenta.
- **Datoteka mašine** (`.mch`) navodi vlastitu jedinicu dužine u `kinematics.default.units.length`: `mm`, ili `inch` / `inches`. Kada navodi inče, čitač pri učitavanju množi svaku udaljenost i svaku udaljenost po minuti sa 25.4, tako da su hodovi, sigurno odmicanje i slični brojevi navedeni u jedinici datoteke, a koriste se u milimetrima. List svojstava mašine prikazuje brojeve onako kako ih datoteka navodi. `units.angle` su stepeni. Ako jedinica dužine nije ni mm ni inč, datoteka se odbija.
- **Držači alata i stezne naprave** su mreže, pa za njih vrijedi pravilo za modele: brojevi u mreži su u milimetrima, osim ako STEP datoteka ne deklarira drugačije. STEP datoteka koja ne deklarira jedinicu tu se odbija. Dužine zadate komandama softverskih alata i MCP-a su u milimetrima, a ne u jedinici dokumenta.

## Koordinatni okviri i koordinate

1. **Okvir modela.** Koordinate uvezene geometrije (u milimetrima, nakon primjene STEP jedinice).
2. **Okvir postavke.** Svaka postavka može držati dio drugačije: njeno poravnanje dijela je kruta transformacija iz okvira modela u postavku, koja određuje koja je ploha na radnom stolu ili koja ivica ide duž X. Pripremak, koordinatni sistem obratka (WCS) i stezne naprave te postavke smješteni su u tom okviru.
3. **WCS (koordinatni sistem obratka).** Svaka postavka ima tačno jedan: koordinatni početak i ose. Odabiri kojima se on zadaje (koordinatni početak, uloge X, Y, Z iz elemenata u prikazu ili mreža sidrišnih tačaka) svi stavljaju u red istu komandu koja se može poništiti. Visine zadate "from the work offset" (od nulte tačke radnog predmeta) čitaju taj isti WCS.
4. **Riječ za nultu tačku radnog predmeta.** `G54` do `G59` samo je oznaka koju postprocesor ispisuje za koordinatni sistem obratka (WCS) postavke. Njena promjena ništa ne pomjera; ne bira nikakav pohranjeni koordinatni početak. Postavka bez oznake ispisuje `G54`. Program u jednoj datoteci u kojem dvije postavke kroz postprocesor daju istu riječ s različitim položajima odbija se, jer upravljačka jedinica ima jedan registar po riječi.
5. **Okvir mašine.** Vlastite koordinate upravljačke jedinice. Program je izražen u koordinatnom sistemu obratka (WCS): postprocesor oduzima koordinatni početak WCS-a od globalnih koordinata, a upravljačka jedinica pri izvršavanju ponovo dodaje svoju pohranjenu vrijednost `G54`. Nulta tačka mašine je ono što postavite u upravljačkoj jedinici dodirivanjem alatom (touch-off).

Postprocesor prenosi translaciju, kao i nultu tačku radnog predmeta zakrenutu oko Z na postprocesorima i operacijama koje to podržavaju (uračunato u XY ili kao vlastita rotacija upravljačke jedinice). Nagnuta nulta tačka radnog predmeta odbija se uz poruku koja je imenuje. Rotacija oko Z također se odbija tamo gdje nije provjerena, na primjer kod mjerenja sondom, EDM-a, struganja, obrtne, višeosne i nagnute 3+2 obrade; tu koristite poravnanje dijela u postavci.

**Zašto je nulta tačka po Z važna.** Svaki Z koji ispiše postprocesor relativan je u odnosu na koordinatni početak WCS-a. Ako je koordinatni početak na vrhu pripremka, dubina od 5 mm ispisuje se kao `Z-5`; ako je na radnom stolu, isti rez ispisuje se kao pozitivan Z. Na upravljačkoj jedinici dodirivanjem alatom (touch-off) odredite nultu tačku na mjestu gdje ste postavili koordinatni početak WCS-a, inače je program pomjeren za tu razliku.

## Pripremak

Pripremak je kvadar, cilindar ili tijelo izvedeno iz modela, smješten u okviru postavke, kao i koordinatni sistem obratka (WCS). Koordinatni početak WCS-a je nulta tačka od koje se piše program, a pripremak je samo materijal; jedno ne određuje drugo. Kod kvadra ili cilindra koji je poravnat s osama postavke (nije zakošen), okretanje dijela zadržava dodatak za obradu pripremka na svakoj strani, pa vrh ostaje vrh. Druga postavka može umjesto toga preuzeti materijal koji ostavlja prethodna postavka.

## Obrtne ose i strugovi

- Uglovi su svuda u stepenima: u datotekama mašina, hodovima obrtnih osa i riječima programa.
- Vektor `axis` obrtne ose daje njen pravac, a predznak vektora je njen smisao: `[1, 0, 0]` znači da pozitivno A zakreće alat u odnosu na dio oko +X po pravilu desne ruke. Mašina koja se okreće u suprotnom smjeru navodi `[-1, 0, 0]`, a Tormach postprocesor za nju mijenja predznak svojih A riječi.
- Postprocesori za strugove (Fanuc Lathe, Tormach lathe) koriste **prečnički** X: riječ X je dvostruki polumjer od ose glavnog vretena, u ravni G18 (ZX).

## Česte greške

- Shema ili skripta koja agentu navede pogrešnu jedinicu za odmak držača alata postavila bi držač alata na položaj pogrešan 25.4 puta: brojevi za softverske alate i MCP su u milimetrima, bez obzira na to šta dokument prikazuje.
- STL ili OBJ u inčima uvezen bez provjere veličine (25.4 puta premalen).
- Mjerenje nulte tačke po Z od pogrešnog mjesta ili označavanje postavke sa `G55` dok `G55` na upravljačkoj jedinici nikada nije određen dodirivanjem alatom.
- Čitanje brojeva iz datoteke mašine kao milimetara kada datoteka navodi `inch`.
- Čitanje riječi X na strugu kao polumjera.
- Čitanje broja iz poruke o odbijanju u pogrešnoj jedinici: provjerite jedinicu koju poruka navodi.

Pogledajte i [Postavke](@/guide/set-up/setups.md) i [Postprocesiranje](@/guide/check-and-post/posting.md).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
