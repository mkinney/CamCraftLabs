+++
title = "Rezanje plazmom"
description = "Operacija Plasma Profile: širina reza, smjer reza, prilazi i odmicanja, male rupe, plazma stol i postprocesor koji su joj potrebni te odbijanja na koja ćete najvjerovatnije naići."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica je referenca za **Plasma Profile** i **Center Punch** u grupi **Plasma** na traci [operacija](@/guide/operations/_index.md). Za same kartice i šta se bira klikom pogledajte tu stranicu; za to šta odbijanje općenito znači pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Dužine su u mm (u inčima u dokumentu u inčima), posmaci u mm/min (in/min).

Plava prikazuje hod operacije; isprekidana narandžasta prikazuje prilaz i odmicanje alata; siva prikazuje obradak. Ove sheme nisu generisane NC putanje i nisu u mjerilu.

## Mašina, alat i postprocesor

**Plazma stol.** Plasma Profile zahtijeva postavku čija je mašina plazma stol, kao što je ugrađeni **Tormach 1300PL**; glodalica, strug ili glodačko-strugarski centar (s pogonjenim alatima) se odbija ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first" (operacija Plasma Profile je rezanje plazmom; prvo postavite plazma stol)). S druge strane, plazma stol ne prihvata nijednu drugu vrstu operacije ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)" (mašina u postavci je plazma stol, koji reže samo plazma operacije, odnosno profil plazmom)).

**Gorionik.** Alat je plazma gorionik, a njegov prečnik je širina reza. Sve drugo se odbija ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width" (profil plazmom koristi plazma gorionik; njegov prečnik je širina reza)); gorionik nema zadat broj okretaja ("a plasma torch turns no spindle - its rpm must be 0 ..." (plazma gorionik ne okreće vreteno; broj okretaja mora biti nula)).

**Plazma postprocesor.** Postprocesor **Tormach PathPilot Plasma** služi za plazma stolove, i samo za njih. Provjera mašine ocjenjuje hod X/Y i posmak u odnosu na stol te odbija naredbu za vreteno, nagnut ili zakrenut pomak ili više alata nego što stol nosi. Z je podizač gorionika: upravljačka jedinica određuje visinu probijanja i visinu reza, pa se dubina rezanja i hod Z ne ocjenjuju, a 3D simulacija pripremka ne pokreće se za gorionik. Umjesto toga, rez kroz cijeli komad ocjenjuju pravila za plazmu na izlaznoj provjeri postprocesora (niže).

## Plasma Profile (profil plazmom)

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Pogled odozgo na hod gorionika od tačke probijanja duž prilaza i vanjskog profila ploče.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile (profil plazmom) koristi početnu i izlaznu tačku. Probijanje je na početku prilaza alata koji stiže u početnu tačku. Odmicanje alata i gašenje gorionika su u izlaznoj tački. Odabir koji neko pravilo za plazmu ne može zadovoljiti odbija se, a poruka ga imenuje.

<a id="stored-torch-recipes"></a>

### Spremljene recepture za gorionik

Plazma gorionik može pohraniti recepture s podacima o rezu prema materijalu i tačnoj debljini ploče. Svaka receptura navodi svoj posmak rezanja i širinu reza. Može sadržavati i visinu reza, visinu probijanja i visinu prijenosa, kašnjenje pri probijanju, procenat i vrijeme čekanja za preskakanje lokve rastopa (puddle jump), jačinu struje, napon luka, kapacitet probijanja i oznaku za početak s ruba. Prazne neobavezne vrijednosti znače vlastitu tabelu upravljačke jedinice; nikakve vrijednosti iz tabela rezanja ne daju se niti se pretpostavljaju.

Recepture se unose putem projekta, biblioteke alata ili MCP definicije alata. Uređivač alata ih čuva, ali još nema uređivač receptura. **Spremljene recepture još ne određuju parametre operacije, putanje alata ni postprocesirani izlaz.** I dalje izričito podešavajte operaciju ili tabelu upravljačke jedinice.

Neispravna receptura se odbija, a poruka navodi ime alata. Debljina, širina reza i posmak moraju biti pozitivni. Dvostruki unosi za isti materijal i debljinu se odbijaju. Ploča deblja od navedenog kapaciteta probijanja zahtijeva početak s ruba. Sam materijal nikada ne bira recepturu za debljinu, a najbliža debljina se ne koristi.

### Postavke operacije

**Namjena:** izrezivanje dijelova iz ravne ploče: po jedan rez kroz cijeli komad za svaku konturu, s odmakom za širinu reza prema strani otpada, lučni prilazi i odmicanja, rupe prije vanjske konture koja oslobađa dio i sporiji rez za male rupe, s probijanjem u sredini.

**Odabir:** zatvorene konture i otvorene linije za rez, na kartici Geometry. Bez odabira reže prolaznu siluetu modela. Zatvorena kontura reže se sa širinom reza na strani otpada; otvorena linija reže se po svojoj srednjoj liniji, bez strane za širinu reza i bez prilaza i odmicanja.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina reza | Gorionik: prečnik gorionika |
| Geometry | Kompenzacija | U računaru (odmaknuta putanja); ili U upravljačkoj jedinici (G41/G42) |
| Geometry | Smjer | Vanjske konture CW, rupe CCW; ili Obrnuto: vanjske konture CCW, rupe CW |
| Visine | Sigurnosna visina (gorionik ugašen) | 25 iznad vrha pripremka |
| Visine | Gornja strana ploče / Donja strana ploče | vrh modela / dno modela |
| Visine | Visina probijanja / Visina reza | Upravljačka jedinica (prazno) |
| Prolazi | Mala rupa ispod | 32 |
| Prolazi | Posmak za male rupe | 65 % |
| Prolazi | Produženo rezanje (overburn) | 0 |
| Prolazi | Držanje mostićima | isključeno |
| Prilaz alata / odmicanje alata | Dužina prilaza alata / Dužina odmicanja alata | 5 / 3 |
| Posmaci | Posmak rezanja / Kašnjenje pri probijanju | AutoFS (prazno: tabela materijala upravljačke jedinice) |

**Širina reza.** Putanja je središte gorionika: svaki pomak s upaljenim gorionikom odmaknut je od dijela za pola širine reza, na strani otpada. **In control** u postprocesoru ispisuje konturu dijela s G41/G42 i prepušta upravljačkoj jedinici da je odmakne; za to su potrebni pravolinijski prilazi i odmicanja dugi najmanje koliko radijus širine reza.

**Smjer.** Prema zadanoj postavci vanjske konture režu se u smjeru kazaljke na satu, a rupe suprotno od kazaljke na satu, tako da okomita ivica koju daje luk pada na dio, a zakošena ivica na otpad. **Reversed** zamjenjuje oba smjera, i putanja to navodi.

**Prilazi i odmicanja.** Lukovi na strani otpada. Prilaz ili odmicanje za koje nema mjesta pored dijela skraćuje se, a putanja to navodi ("lead-in shortened to ... mm - the stated ... mm found no room beside the part" (prilaz alata je skraćen jer za zadatu dužinu nema mjesta pored dijela)). Mjesto se provjerava duž cijelog prilaza ili odmicanja, tetivu po tetivu, tako da se tanak susjedni dio između dvije tačke prilaza ili odmicanja nikada ne presiječe: prilaz ili odmicanje se skraćuje, ili se odbija, a poruka ga imenuje, kada nijedna dužina ne odgovara. Ista provjera vrijedi za prilaze i odmicanja kod vodenog mlaza i lasera, za prilaz alata kod male rupe i za liniju probijanja.

**Male rupe.** Rupa čiji je prečnik manji od **Small hole below**, ili manji od 1.5x debljine ploče, ima prilaz iz blizine svog središta, nema odmicanje alata (umjesto toga **Overburn** prelazi preko početne tačke) i reže se s **Small hole feed** od posmaka rezanja.

**Mostići.** **Hold with tabs** ostavlja neprorezane razmake širine **Tab width** koji drže dio u ploči, tako da se ne može nagnuti prema gorioniku. **Automatic tabs** raspoređuje zadati broj mostića, ili po jedan mostić na svaki razmak, ravnomjerno po svakoj vanjskoj konturi, dalje od oštrih uglova. Kada je zadat razmak, nijedan rez između dva mostića nije duži od tog razmaka: ako se mostić mora pomaknuti s ugla, CamCraft dodaje još jedan mostić. Položaj mostića drži konturu najbližu njegovim X, Y. Posebna postavka za konturu (override) daje konturi najbližoj njenoj tački vlastite automatske mostiće, ili nijedan. Kontura s mostićima reže se u dionicama: gorionik se gasi na svakom mostiću i ponovo pali iza njega, s pravolinijskim prilazima i odmicanjima. Mostić na maloj rupi, ili na konturi s početnom ili izlaznom tačkom, odbija se, a poruka ga imenuje. Svaka dionica preuzima dužine prilaza i odmicanja svoje konture, uključujući posebnu postavku za njih; stil prilaza ili odmicanja koji bi prešao preko mostića postavlja se okomito na rez. Kod početka s ruba svaka dionica zasebno počinje izvan ruba ploče, a dionica do koje ne vodi nijedna pravolinijska putanja od ruba ploče odbija se, a poruka je imenuje.

**Isključivanje jednog automatskog mostića.** Redovi za mostiće na kartici Passes prikazuju **Suppress an automatic tab** dok kontura ima automatske mostiće. Zadajte mu tačku: izostavlja se automatski mostić čija je sredina razmaka najbliža toj tački, unutar udaljenosti jednake širini mostića uvećanoj za polumjer širine reza, a ostali mostići zadržavaju svoja mjesta. **Remove suppressed tab** ponovo uklanja tačku. Tačka koja ne označava nijedan automatski mostić, dvije tačke koje označavaju isti mostić, tačka koja nije konačan broj i isključivanje na operaciji bez automatskih mostića odbijaju se uz poruku koja ih imenuje. MCP `edit_operation` postavlja listu pomoću `{"tabs": {"suppress": [[x, y]]}}`, a praznom listom je briše.

**Pomjeranje automatskih mostića.** **Automatic tabs start offset** (kartica Passes, prikazuje se dok kontura ima automatske mostiće) pomjera prvi automatski mostić svake konture za ovu udaljenost duž njenog reza, suprotno od kazaljke na satu, od sredine najdužeg ruba konture. Ostali mostići slijede s istim korakom, a njihov broj se ne mijenja. Odmak se nastavlja ukrug po konturi, a svaki mostić se i dalje, kao i prije, odmiče od oštrog ugla ili ručnog mostića. 0 (zadana vrijednost) postavlja mostiće tamo gdje su uvijek bili. Vrijednost koja nije broj, negativna vrijednost, vrijednost veća od 100000 mm i odmak bez automatskih mostića odbijaju se uz poruku koja ih imenuje. MCP `edit_operation` ga postavlja pomoću `{"tabs": {"start_offset": 10}}`.

**Petlje na uglovima i produženje reza.** Svaki vanjski ugao na kojem rez skreće za zadani ugao ili više može dobiti petlju u otpadnom materijalu, u obliku trougla ili luka: rez se nastavlja pravo iza ugla, okreće se u otpadu i vraća na sljedeći rub, tako da gorionik ne usporava i ne pravi zastoj na dijelu u uglu. **Produženje reza** nastavlja rezati svaku zatvorenu konturu dalje od njenog početka; odmicanje alata polazi od kraja produženja. Oboje se postavlja preko MCP-a (`corner_loops` sa `min_angle`, `size` i `shape`, te `overcut` u mm); kartica Passes ih ne prikazuje. Svaka petlja provjerava se u odnosu na dio i susjedne dijelove proširene za polumjer širine reza. Petlja za koju nema mjesta se skraćuje (ukupno četiri pokušaja, prvo sa zadanom veličinom), a napomene uz putanju to navode; ako nijedan pokušaj ne odgovara, operacija se odbija uz poruku koja je imenuje. Napomena uz putanju daje najveći doseg postavljenih petlji: provjerite ga u odnosu na rub ploče i stege. Oboje se odbija uz kompenzaciju **In control** (u upravljačkoj jedinici). Kontura s mostićima ne dobija ni petlju ni produženje reza, a mala rupa ne dobija petlju (mala rupa zadržava **Overburn**). Izlazna tačka plazme mora biti na kraju produženja reza ili iza njega.

**Pravila putanje i tačke djelovanja.** Redovi na kartici Passes i na kartici Lead in / Lead out (prilaz alata / odmicanje alata) prikazuju i uređuju pravila koja mijenjaju posmak duž reza. Svako pravilo je red s prekidačem; njegovi redovi prikazuju se samo dok je uključeno, a faktor posmaka prikazuje se kao procenat posmaka rezanja.

- **Lock THC on small holes** zaključava regulaciju visine gorionika na malim rupama.
- **Corner rule:** ugao manji od **Corner under angle** reže se s posmakom **Corner feed**, od udaljenosti **Corner before** ispred ugla do udaljenosti **Corner after** iza njega, uz opcionalni **Corner THC lock**. **Corner dwell** (zadano isključeno) zaustavlja upaljeni gorionik na svakom takvom uglu na vrijeme čekanja **Corner dwell time**, od 0.001 do 60 s. Tormach PathPilot plazma postprocesor tu upisuje `G4 P<seconds>`; postprocesor koji ne može upisati vrijeme čekanja odbija ga uz poruku koja ga imenuje. Vrijeme čekanja na uglu ne može se kombinovati s petljama na uglovima.
- **Cut end rule:** posljednja udaljenost **Cut end distance** reza izvodi se s posmakom **Cut end feed**, uz opcionalno zaključavanje.
- **Lead-in rule** (pravilo za prilaz alata, kartica Lead in / Lead out): prilaz alata izvodi se s **Lead-in feed**, uz opcionalno zaključavanje.
- **Action points:** **Add action point** daje tačku (X, Y), dužinu, faktor posmaka, THC zaključavanje i opcionalni naziv signala (A-Z, 0-9, `_`). Tačka djeluje na dionicu reza najbližu njenom položaju, i to na njenoj dužini. Čuva se najviše 256 tačaka; **Remove action point** briše jednu.

Pravila zahtijevaju da odmak za širinu reza izračuna računar, a ne G41/G42. Apply ih potvrđuje kao jednu izmjenu koja se može poništiti.

**Visine i posmaci.** Jedan rez kroz materijal na gornjoj površini ploče; nema koraka po dubini. Prazne visine, posmak i vrijeme čekanja pri probijanju prepuštaju se upravljačkoj jedinici (AutoFS); zadana vrijednost mora biti pozitivna ("a stated feed must be positive - leave it blank for the controller's") (zadani posmak mora biti pozitivan - ostavite ga praznim da ga odredi upravljačka jedinica).

**Zakoni plazme.** Generisanje odbija svaki pomak s upaljenim gorionikom čija bi širina reza zahvatila dio, kao i svaki rub koji rez nikada ne može dosegnuti. Na kontroli u postprocesoru, redoslijed rezova i ukrštanje rezova dovode do odbijanja; ukrštanje širine reza i izdizanje dijela daju upozorenje, navedeno u retku:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (kontura: pomak bi unio širinu reza u dio - odbijeno);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (kontura: gorionik se nikada ne približi rubu dijela na udaljenost širine reza - kanal, zarez ili utor za klin uži od širine reza odmak premošćuje i ne izrezuje; proširite ga preko širine reza ili koristite uži rez);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (redoslijed rezova: kontura se reže nakon konture koja je obuhvata - rupa nakon svoje vanjske konture (ili ostrvo nakon svoje rupe) reže u već oslobođen dio);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (ukrštanje rezova: rez jedne konture siječe rez druge - širina reza prolazi kroz već izrezan dio);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (ukrštanje širine reza: kontura se približava rezu druge konture na udaljenost širine reza - regulacija visine gorionika može spustiti gorionik u otvoreni rez).

Ta dva upozorenja ne zaustavljaju postprocesor. Verify navodi svako od njih kao nalaz vrste `plasma_kerf_crossing` ili `plasma_tip_up`, sa `blocks_post: false`. Isti tekst nalazi se u upozorenjima operacije. Pročitajte ih prije postprocesiranja: čist rezultat provjere ne znači da nema upozorenja za plazmu.

**Česta odbijanja:** "plasma profile: no contour to cut" (plazma profil: nema konture za rezanje); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (odabrana kontura siječe samu sebe - putanja reza ne može presijecati vlastitu širinu reza); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (odabrana kontura nema površinu (prsten dužine nula ili s kolinearnim tačkama) - nema ničega oko čega bi se rezalo); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (kompenzacija u upravljačkoj jedinici zahtijeva pravolinijski prilaz alata dužine najmanje jednake polumjeru širine reza - upravljačka jedinica na njemu gradi odmak; navodi se i dužina prilaza alata); "the clearance plane (...) must stand above the cut plane (...)" (sigurnosna ravan mora biti iznad ravni rezanja); "plasma profile: the plate's bottom (...) stands above its top (...)" (plazma profil: donja strana ploče je iznad gornje).

## Center Punch

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Pogled odozgo na glavu u središtu svakog malog kruga, s po jednom oznakom u svakom središtu i bez oznake u velikom krugu.](../../../operation-paths.svg#CenterPunch)

Center Punch obilježava središte svake rupe koja je premala za čisto probijanje. Burgija kasnije slijedi tu oznaku. Operacija ne izvodi nikakav rez.

- **Geometry.** Odaberite krugove ili koristite model: svaki zatvoreni krug u konturi modela je kandidat. **Minimum diameter** i **Maximum diameter** čine raspon. Krug s promjerom unutar raspona dobija jednu oznaku u svom središtu. Ostali krugovi i ostale konture ne dobijaju oznaku. Ako nijedan krug nije u rasponu, operacija se odbija uz poruku koja je imenuje.
- **Dwell.** Vrijeme čekanja za svaku oznaku, od 0.001 s do 60 s.
- **Mark with.** **Torch** pali gorionik tokom vremena čekanja: postprocesor upisuje `M200`, `M209 P<dwell>`, `G15`, `G16` i `M205`, bez ikakvog reznog pomaka. **Marking head** koristi drugu glavu mašine. Ta glava navedena je u datoteci s opisom mašine (pogledajte [Mašine](../../check-and-post/machines/)). Postprocesor šalje gorionik na položaj oznake umanjen za odmak glave te upisuje kod za uključivanje glave, `G4 P<dwell>` i njen kod za isključivanje. Gorionik se ne pali.

Postavite Center Punch ispred rezova njegove postavke. Program se postprocesira redoslijedom iz stabla. Center Punch koji se nalazi iza operacije Plasma Profile (plazma profil) odbija se na kontroli u postprocesoru uz poruku koja ga imenuje: rez je već oslobodio dio, pa kasnije obilježavanje nije sigurno.

Provjera mašine procjenjuje kuda gorionik ide za svaku oznaku, s primijenjenim odmakom glave. Oznaka koja bi gorionik dovela izvan hoda ose X ili Y odbija se uz poruku koja je imenuje. Glava za obilježavanje koja nije navedena u datoteci s opisom mašine također se odbija uz poruku koja je imenuje.

Postavke za rezanje vodenim mlazom i laserom još nemaju ovu operaciju.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
