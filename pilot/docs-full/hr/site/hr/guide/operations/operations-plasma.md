+++
title = "Rezanje plazmom"
description = "Operacija Plasma Profile: širina reza, smjer rezanja, prilazi i izlazi alata, male rupe, potreban plazma stol i postprocesor te odbijanja na koja ćete najvjerojatnije naići."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova je stranica referenca za **Plasma Profile** i **Center Punch** u grupi **Plasma** na vrpci [operacija](@/guide/operations/_index.md). Za same kartice i ono što klik odabire pogledajte tu stranicu; za općenito značenje odbijanja pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Duljine su u mm (u inčima u dokumentu s inčima), a posmaci u mm/min (in/min).

Plavo prikazuje gibanje operacije; iscrtkano narančasto prikazuje prilaz i povrat alata; sivo prikazuje obradak. Ove sheme nisu generirane NC putanje alata i nisu u mjerilu.

## Stroj, alat i postprocesor

**Plazma stol.** Plasma Profile treba stezanje čiji je stroj plazma stol, kao što je ugrađeni **Tormach 1300PL**; glodalica, tokarilica ili tokarsko-glodački centar (pogonjeni alati) odbijaju se ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Plazma stol pak ne prihvaća nijednu drugu vrstu operacije ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Plamenik.** Alat je plazma plamenik, a njegov je promjer širina reza. Sve ostalo se odbija: "a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width" (za plazma profil postavlja se plazma plamenik, a ne ...; njegov je promjer širina reza). Plamenik nema zadan broj okretaja: "a plasma torch turns no spindle - its rpm must be 0 ..." (plazma plamenik ne okreće vreteno; njegov broj okretaja mora biti nula ...).

**Plazma postprocesor.** Postprocesor **Tormach PathPilot Plasma** služi za plazma stolove, i samo za njih. Provjera stroja ocjenjuje hod i posmak po X/Y u odnosu na stol te odbija naredbu za vreteno, nagnuto ili zakrenuto gibanje ili više alata nego što ih stol nosi. Os Z je podizač plamenika: upravljačka jedinica postavlja visinu probijanja i visinu rezanja, pa se dubina rezanja i hod po Z ne ocjenjuju, a 3D simulacija pripremka ne pokreće se za plamenik. Umjesto toga rez kroz cijeli dio ocjenjuje se prema pravilima plazme pri provjeri kod postprocesiranja (u nastavku).

## Plasma Profile

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Pogled odozgo na hod plamenika od točke probijanja duž prilaza i vanjskog profila ploče.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile prima početnu točku i izlaznu točku. Probijanje je na prilazu koji završava u početnoj točki. Odmicanje alata i gašenje plamenika su u izlaznoj točki. Odabir koji ne može zadovoljiti neko pravilo plazme odbija se uz poruku koja ga imenuje.

<a id="stored-torch-recipes"></a>

### Spremljeni recepti plamenika

Plazma plamenik može spremati recepte s podacima o rezanju prema materijalu i točnoj debljini ploče. Svaki recept navodi svoj posmak rezanja i širinu reza. Može sadržavati i visine rezanja, probijanja i prijenosa luka, kašnjenje probijanja, postotak i vrijeme čekanja za preskakanje taline, jakost struje, napon luka, kapacitet probijanja i oznaku za početak s ruba. Prazne neobavezne vrijednosti znače da vrijedi vlastita tablica upravljačke jedinice; vrijednosti iz tablica rezanja ne isporučuju se i ne izvode se.

Recepti se unose putem projekta, biblioteke alata ili MCP definicije alata. Uređivač alata čuva ih, ali još nema uređivač recepata. **Spremljeni recepti još ne postavljaju parametre operacije, putanje alata ni izlaz postprocesora.** I dalje izričito postavljajte operaciju ili tablicu upravljačke jedinice.

Neispravan recept odbija se uz navođenje naziva alata. Debljina, širina reza i posmak moraju biti pozitivni. Dvostruki unosi za isti materijal i debljinu odbijaju se. Ploča deblja od navedenog kapaciteta probijanja zahtijeva početak s ruba. Sam materijal nikada ne odabire recept za neku debljinu i ne koristi se najbliža debljina.

### Postavke operacije

**Namjena:** izrezivanje dijelova iz ravne ploče: jedan rez kroz cijeli dio po konturi, s odmakom za širinu reza na stranu otpada, lučnim prilazima i izlazima, rupama prije vanjske konture koja oslobađa izradak i sporijim rezom s probijanjem u središtu za male rupe.

**Odabir:** zatvorene konture i otvoreni nizovi koje treba izrezati, na kartici Geometry. Bez odabira reže siluetu modela kroz cijeli dio. Zatvorena kontura reže se sa širinom reza na strani otpada; otvoreni niz reže se po svojoj središnjoj liniji, bez strane širine reza i bez prilaza i izlaza.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina reza | Plamenik: promjer plamenika |
| Geometry | Kompenzacija | In computer (odmaknuta putanja alata); ili In control (G41/G42) |
| Geometry | Smjer | Vanjska kontura CW, rupe CCW; ili Reversed: vanjska kontura CCW, rupe CW |
| Visine | Sigurnosna visina (plamenik ugašen) | 25 iznad vrha pripremka |
| Visine | Vrh ploče / Dno ploče | vrh modela / dno modela |
| Visine | Visina probijanja / Visina rezanja | Upravljačka jedinica (prazno) |
| Prolazi | Mala rupa ispod | 32 |
| Prolazi | Posmak za male rupe | 65 % |
| Prolazi | Prežarivanje preko početka | 0 |
| Prolazi | Držanje mostićima | isključeno |
| Prilaz / odmicanje alata (Lead in / Lead out) | Duljina prilaza alata / Duljina odmicanja alata | 5 / 3 |
| Posmaci | Posmak rezanja / Kašnjenje probijanja | AutoFS (prazno: tablica materijala upravljačke jedinice) |

**Širina reza.** Putanja alata je središte plamenika: svako gibanje s upaljenim lukom odmaknuto je od izratka za pola širine reza na stranu otpada. **In control** u postprocesoru ispisuje konturu izratka s G41/G42 i prepušta odmak upravljačkoj jedinici; za to su potrebni ravni prilazi i izlazi dugi najmanje koliko polumjer širine reza.

**Smjer.** Prema zadanim postavkama vanjske konture režu se u smjeru kazaljke na satu, a rupe suprotno od smjera kazaljke na satu, tako da okomiti rub od luka ostaje na izratku, a skošeni rub na otpadu. **Reversed** zamjenjuje oba smjera, a putanja alata to navodi.

**Prilazi i odmicanja alata.** Lukovi na strani otpada. Prilaz ili odmicanje za koje uz izradak nema mjesta skraćuje se, a putanja alata to navodi ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). Mjesto se provjerava duž cijelog prilaza ili odmicanja, tetivu po tetivu, tako da se tanki susjedni izradak koji se nalazi između dviju točaka prilaza ili odmicanja nikada ne prelazi: prilaz ili odmicanje se skraćuje, ili se odbija uz poruku koja ga imenuje ako nijedna duljina ne stane. Ista provjera vrijedi za prilaze i odmicanja alata kod rezanja vodenim mlazom i laserom, za prilaz male rupe i za liniju probijanja.

**Male rupe.** Kod rupe promjera manjeg od **Small hole below**, ili manjeg od 1.5x debljine ploče, prilaz počinje blizu njezina središta, nema odmicanja alata (umjesto toga **Overburn** prelazi preko početka) i reže se s **Small hole feed** posmaka rezanja.

**Mostići.** **Hold with tabs** ostavlja neprorezane razmake širine **Tab width** koji drže izradak u ploči, tako da se ne može nagnuti prema gore i udariti u plamenik. **Automatic tabs** raspoređuje zadani broj mostića, ili po jedan mostić na svaki razmak, ravnomjerno oko svake vanjske konture, podalje od oštrih uglova. Kad je zadan razmak, nijedan rez između dva mostića nije dulji od tog razmaka: ako se mostić mora odmaknuti od ugla, CamCraft dodaje još jedan mostić. Položaj mostića pripada konturi najbližoj njegovim koordinatama X, Y. Nadjačavanje za konturu daje konturi najbližoj svojoj točki vlastite automatske mostiće ili nijedan. Kontura s mostićima reže se u odsječcima: plamenik se gasi na svakom mostiću i ponovno pali iza njega, s ravnim prilazima i izlazima. Mostić na maloj rupi, ili na konturi s početnom ili izlaznom točkom, odbija se uz poruku koja ga imenuje. Svaki odsječak preuzima duljine prilaza i izlaza svoje konture, uključujući njihovo nadjačavanje; oblik prilaza ili izlaza koji bi prešao preko mostića postavlja se okomito na rez. Kod početka s ruba svaki odsječak zasebno počinje izvan ruba ploče, a odsječak do kojeg ne dopire nijedna ravna putanja alata od ruba ploče odbija se uz poruku koja ga imenuje.

**Izostavljanje jednog automatskog mostića.** Redci za mostiće na kartici Passes prikazuju **Suppress an automatic tab** dok kontura ima automatske mostiće. Zadajte točku: automatski mostić čija je sredina razmaka najbliža toj točki, unutar udaljenosti jednake širini mostića uvećanoj za polumjer širine reza, izostavlja se, a ostali mostići ostaju na svojim mjestima. **Remove suppressed tab** ponovno uklanja točku. Točka koja ne označava nijedan automatski mostić, dvije točke koje označavaju isti mostić, točka koja nije konačna i izostavljanje na operaciji bez automatskih mostića odbijaju se uz poruku koja ih imenuje. MCP `edit_operation` postavlja popis pomoću `{"tabs": {"suppress": [[x, y]]}}`, a briše ga praznim popisom.

**Pomicanje automatskih mostića.** **Automatic tabs start offset** (kartica Passes, prikazuje se dok kontura ima automatske mostiće) pomiče prvi automatski mostić svake konture za tu udaljenost duž njezina reza, suprotno od smjera kazaljke na satu, od sredine najduljeg brida konture. Ostali mostići slijede s istim korakom, a njihov se broj ne mijenja. Odmak se nastavlja ukrug po konturi, a svaki se mostić i dalje, kao i prije, odmiče od oštrog kuta ili ručnog mostića. 0 (zadana vrijednost) postavlja mostiće tamo gdje su uvijek bili. Vrijednost koja nije broj, negativna vrijednost, vrijednost veća od 100000 mm i odmak bez automatskih mostića odbijaju se uz poruku koja ih imenuje. MCP `edit_operation` postavlja ga pomoću `{"tabs": {"start_offset": 10}}`.

**Petlje na kutovima i produženi rez.** Svaki vanjski kut koji skreće rez za zadani kut ili više može dobiti petlju u otpadu, u obliku trokuta ili luka: rez se nastavlja ravno iza kuta, okreće se u otpadu i vraća na sljedeći brid, tako da plamenik ne usporava i ne zadržava se na izratku u kutu. **Produženi rez** nastavlja rez svake zatvorene konture preko njezine početne točke; odmicanje alata počinje od kraja produženog reza. Oboje se postavlja preko MCP-a (`corner_loops` s `min_angle`, `size` i `shape` te `overcut` u mm); kartica Passes ih ne prikazuje. Svaka se petlja ispituje u odnosu na izradak i susjedne dijelove, proširene za polumjer širine reza. Petlja za koju nema mjesta skraćuje se (ukupno četiri pokušaja, prvo sa zadanom veličinom), i to se navodi u napomenama putanje alata; ako nijedan pokušaj ne stane, operacija se odbija uz poruku koja je imenuje. Napomena putanje alata navodi najveći doseg postavljenih petlji: provjerite ga u odnosu na rub ploče i stezaljke. Oboje se odbija uz kompenzaciju **In control**. Kontura s mostićima ne dobiva ni petlju ni produženi rez, a mali provrt ne dobiva petlju (mali provrt zadržava **Overburn**). Izlazna točka za plazmu mora biti na kraju produženog reza ili iza njega.

**Pravila putanje alata i akcijske točke.** Redci na karticama Passes i Lead in / Lead out prikazuju i uređuju pravila koja mijenjaju posmak duž reza. Svako je pravilo redak s prekidačem; njegovi se redci prikazuju samo dok je ono uključeno, a faktor posmaka prikazuje se kao postotak posmaka rezanja.

- **Lock THC on small holes** zaključava regulaciju visine plamenika na malim provrtima.
- **Corner rule:** kut manji od vrijednosti **Corner under angle** reže se posmakom **Corner feed**, od udaljenosti **Corner before** ispred kuta do udaljenosti **Corner after** iza njega, uz neobavezni **Corner THC lock**. **Corner dwell** (zadano isključeno) zaustavlja upaljeni plamenik na svakom takvom kutu na vrijeme **Corner dwell time**, od 0.001 do 60 s. Postprocesor Tormach PathPilot za plazmu ondje zapisuje `G4 P<seconds>`; postprocesor koji ne može zapisati vrijeme čekanja odbija ga uz poruku koja ga imenuje. Čekanje na kutu ne može se kombinirati s petljama na kutovima.
- **Cut end rule:** posljednja duljina **Cut end distance** reza izvodi se posmakom **Cut end feed**, uz neobavezno zaključavanje.
- **Lead-in rule** (kartica Lead in / Lead out): prilaz alata izvodi se s **Lead-in feed**, uz neobavezno zaključavanje.
- **Action points:** **Add action point** zadaje točku (X, Y), duljinu, faktor posmaka, zaključavanje THC i neobavezni naziv signala (A-Z, 0-9, `_`). Točka djeluje na onaj odsječak reza koji je najbliži njezinu položaju, u zadanoj duljini. Čuva se najviše 256 točaka; **Remove action point** briše jednu.

Pravila zahtijevaju da odmak za širinu reza izračunava računalo, a ne G41/G42. Apply ih potvrđuje kao jednu izmjenu koja se može poništiti.

**Visine i posmaci.** Jedan rez kroz cijelu ploču na razini njezine gornje strane; nema koraka po dubini. Prazne visine, posmak i vrijeme probijanja prepuštaju se upravljačkoj jedinici (AutoFS); zadana vrijednost mora biti pozitivna ("a stated feed must be positive - leave it blank for the controller's" (zadani posmak mora biti pozitivan - ostavite ga praznim za posmak upravljačke jedinice)).

**Pravila za plazmu.** Generiranje odbija svaki pomak s upaljenim plamenikom čiji bi rez zahvatio izradak te svaki brid do kojeg rez nikada ne može doći. Na provjeri pri postprocesiranju redoslijed rezova i križanje rezova dovode do odbijanja; križanje širina reza i prevrtanje dijela daju upozorenje, navedeno u retku:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (kontura C...: pomak ... unio bi širinu reza u izradak blizu X... Y... - odbijeno);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (kontura C...: plamenik nikada ne dolazi na udaljenost širine reza od ruba izratka blizu X... Y... - utor, zarez ili utor za klin uži od širine reza (... mm) odmak premošćuje i on se ne reže; proširite ga više od širine reza ili upotrijebite uži rez);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (redoslijed rezova: kontura C... reže se nakon konture C... koja je obuhvaća - provrt nakon svoje vanjske konture (ili otok nakon svojeg provrta) reže u već oslobođeni izradak);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (križanje rezova: rez konture C... križa rez konture C... - rez prolazi kroz već izrezani izradak);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (križanje širina reza: kontura C... dolazi na udaljenost širine reza od reza konture C... - regulacija visine plamenika može ga spustiti u otvoreni rez).

Ta dva upozorenja ne zaustavljaju postprocesiranje. Verifikacija navodi svako od njih kao nalaz vrste `plasma_kerf_crossing` ili `plasma_tip_up`, s `blocks_post: false`. Isti je tekst u upozorenjima operacije. Pročitajte ih prije postprocesiranja: čist rezultat verifikacije ne znači da nema upozorenja za plazmu.

**Česta odbijanja:** "plasma profile: no contour to cut" (plazma profil: nema konture za rezanje); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (odabrana kontura križa samu sebe - putanja alata za rezanje ne smije križati vlastiti rez); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (odabrana kontura nema površinu (prsten nulte duljine ili s kolinearnim točkama) - nema se oko čega rezati); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (kompenzacija u upravljačkoj jedinici zahtijeva ravni prilaz dug najmanje koliko polumjer širine reza - upravljačka jedinica na njemu uspostavlja odmak; navodi se i duljina prilaza); "the clearance plane (...) must stand above the cut plane (...)" (sigurnosna ravnina mora biti iznad ravnine rezanja); "plasma profile: the plate's bottom (...) stands above its top (...)" (plazma profil: donja strana ploče nalazi se iznad gornje).

## Center Punch

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Pogled odozgo na glavu u središtu svake male kružnice, s po jednom oznakom u svakom središtu i bez oznake u velikoj kružnici.](../../../operation-paths.svg#CenterPunch)

Center Punch označava središte svakog provrta koji je premalen za čisto probijanje. Svrdlo kasnije slijedi oznaku. Operacija ništa ne reže.

- **Geometry.** Odaberite kružnice ili upotrijebite model: svaka zatvorena kružnica među konturama modela kandidat je. **Minimum diameter** i **Maximum diameter** određuju raspon. Kružnica s promjerom unutar raspona dobiva jednu oznaku u središtu. Ostale kružnice i ostale konture ne dobivaju oznaku. Ako nijedna kružnica nije u rasponu, operacija se odbija uz poruku koja je imenuje.
- **Dwell.** Trajanje svake oznake, od 0.001 s do 60 s.
- **Mark with.** **Torch** pali plamenik na vrijeme čekanja: postprocesor zapisuje `M200`, `M209 P<dwell>`, `G15`, `G16` i `M205`, bez pomaka rezanja. **Marking head** upotrebljava drugu glavu stroja. Datoteka s opisom stroja navodi tu glavu (pogledajte [Strojevi](../../check-and-post/machines/)). Postprocesor šalje plamenik na položaj oznake umanjen za odmak glave te zapisuje kod za uključivanje glave, `G4 P<dwell>` i njezin kod za isključivanje. Plamenik se ne pali.

Postavite Center Punch prije rezova njegova stezanja. Program se postprocesira redoslijedom iz stabla. Center Punch koji se nalazi nakon operacije Plasma Profile odbija se na provjeri pri postprocesiranju uz poruku koja ga imenuje: rez je već oslobodio izradak, pa kasnije označavanje nije sigurno.

Provjera stroja ocjenjuje kamo plamenik ide za svaku oznaku, uz primijenjen odmak glave. Oznaka zbog koje bi plamenik bio izvan hoda po osi X ili Y odbija se uz poruku koja je imenuje. Glava za označavanje koju datoteka s opisom stroja ne navodi također se odbija uz poruku koja je imenuje.

Stezanja za rezanje vodenim mlazom i laserom još nemaju ovu operaciju.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
