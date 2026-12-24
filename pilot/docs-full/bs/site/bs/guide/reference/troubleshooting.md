+++
title = "Rješavanje problema"
description = "Pronađite poruku koju vidite, saznajte šta znači i kako to popraviti."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Ova stranica organizovana je prema onome što vidite. Pronađite poruku (ili njen početak; dijelovi u uglastim zagradama popunjavaju se vašom operacijom, alatom ili brojevima), pročitajte šta znači, a zatim slijedite rješenje. Za pravila na kojima se zasnivaju odbijanja pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

## Aplikacija ne otvara prozor

### `no GPU adapter could render to this window`

**Značenje.** CamCraft crta pomoću grafičke kartice, a nijedan od adaptera koje je isprobao nije mogao prikazati sliku u prozoru. Poruka zatim navodi šta je isprobano i šta je preskočeno.

**Uzroci.** Zastario grafički drajver ili ga nema; udaljena radna površina ili virtuelna mašina bez GPU-a; drajver koji radi samo s jednim grafičkim backendom.

**Rješenje.**
1. Ažurirajte grafički drajver i ponovo pokrenite aplikaciju.
2. Odaberite backend: pokrenite CamCraft s `--gpu-backend dx12`, `metal`, `vulkan` ili `gl`, ili postavite varijablu okruženja `CAMCRAFT_GPU_BACKEND` na jednu od tih vrijednosti. Zastavica ima prednost nad varijablom.
3. Ako se koristi pogrešna kartica, navedite onu koju želite pomoću `--gpu <part of its name>` (ili `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Značenje.** Backend koji ste tražili nije nijedan od ta četiri. CamCraft ga odbija i navodi njegov naziv, umjesto da prešutno odabere drugi.

**Rješenje.** Ispravite pravopis u `--gpu-backend` ili `CAMCRAFT_GPU_BACKEND`. Zastavica bez vrijednosti (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) odbija se na isti način: zadajte joj vrijednost.

## Radno okruženje se zamrzne ili ponovo pokrene kada se CamCraft otvori (Linux, dva GPU-a)

**Značenje.** Imate više od jedne grafičke kartice, a CamCraft je iscrtao svoj prozor na diskretnoj kartici na koju nije priključen nijedan monitor, dok su vaši monitori na drugoj kartici (često onoj ugrađenoj u procesor). Neka Wayland radna okruženja ne uspijevaju preuzeti sliku s kartice na koju nije priključen monitor. Ovo je primijećeno s KDE Plasma 6.8 i Intel Arc karticom na stonom računaru: radno okruženje zapisuje `Vulkan device lost` u dnevnik i može se srušiti, što zatvara sve otvorene prozore. Drugi programi na istoj kartici izazivaju isto, na primjer `vkcube`, pa su uzrok radno okruženje i grafički drajver, a ne CamCraft.

Dnevnik (`camcraft.log`) navodi koja je kartica korištena. Kada je bila dostupna i druga kartica, sadrži i red koji počinje s `gpu: drawing on the discrete`.

**Rješenje.** Odaberite karticu na koju su priključeni vaši monitori:
1. Pokrenite CamCraft s `--gpu <part of its name>`, na primjer `--gpu "UHD Graphics 630"`, ili postavite `CAMCRAFT_GPU` na isti tekst. Nazivi se nalaze u redovima `gpu: seen` u dnevniku.
2. Ili ga pokrenite preko X11 umjesto Waylanda, čime se zadržava diskretna kartica: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU proračun prelazi na CPU

Dnevnik može prijaviti `uncaptured GPU error` ili `GPU compute device lost`. Zajednički računski uređaj tada ostaje onemogućen do kraja rada procesa. CamCraft čuva razlog prvog kvara, zapisuje ga u dnevnik jednom i za kasnije proračune rezanja pripremka koristi CPU. Ne pokušava uzastopno ponovo kreirati računski uređaj koji je otkazao.

Da biste pokrenuli program s onemogućenim GPU proračunom, postavite `CAMCRAFT_GPU_COMPUTE=off` prije pokretanja CamCrafta. Time se ne bira adapter koji iscrtava prozor. Prelazak proračuna na CPU ne predstavlja oporavak od svakog kvara grafičkog drajvera: ako se prozor ne može iscrtati, koristite gore navedene korake za rješavanje problema s prozorom. Prelazak na CPU ne zaobilazi provjeru niti potvrđuje sigurnost mašine.

## Postprocesiranje

Sve ovo pojavljuje se u prozoru **Post refused**; ništa nije zapisano u datoteku.

### `no operations to post`

**Značenje.** Dokument nema nijednu operaciju za zapisivanje.

**Rješenje.** Dodajte operaciju, zatim je generišite i ponovo pokrenite postprocesor.

### `no operations to post: every operation is suppressed`

**Značenje.** Operacije postoje, ali je svaka isključena, pa bi program bio prazan.

**Rješenje.** Ponovo uključite (poništite suppress) operacije koje trebaju biti u programu.

### `<operation>: no toolpath yet - generate it first`

**Značenje.** Operacija nikada nije generisana, pa postprocesor nema šta obraditi.

**Rješenje.** Odaberite operaciju i kliknite **Generate**, zatim ponovo pokrenite postprocesor.

### `<operation>: inputs moved since generation - regenerate before posting`

**Značenje.** Putanja alata te operacije je zastarjela. Model, pripremak, alat, nulta tačka radnog predmeta ili postavke same operacije promijenjeni su nakon generisanja. Stranica operacije prikazuje isto stanje kao `Stale`, zajedno s razlogom.

**Rješenje.** Odaberite operaciju i kliknite **Generate**. Da biste pronašli sve zastarjele operacije, potražite `Stale` na stranicama operacija. Alat istog naziva učitan iz datoteke biblioteke alata također čini zastarjelim operacije koje ga koriste: ponovo ih generišite.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Značenje.** Alat s kojim je operacija napravljena je izbrisan, više nije alat ili ne može izvesti rez za ovu vrstu operacije (poruka navodi šta je operaciji potrebno). Ponovno generisanje ne bi pomoglo, pa se postprocesor blokira i poruka to izričito navodi po imenu.

**Rješenje.** Otvorite operaciju, odaberite odgovarajući alat na njenoj kartici Geometry (ili ponovo dodajte alat) i ponovo kliknite **Generate**.

### `<operation>: tool <n> is not in the library`

**Značenje.** Broj alata te operacije ne postoji u biblioteci alata dokumenta.

**Rješenje.** Dodajte alat ili odaberite drugi za tu operaciju, a zatim ponovo generišite.

### `post blocked - <operation>: <n> warning(s): ...`

**Značenje.** Vlastite provjere operacije pronašle su nešto nesigurno u njenoj putanji alata. Označeni pokreti istaknuti su u prikazu modela. Redovi u nastavku objašnjavaju česta upozorenja.

**Rješenje.** Pročitajte upozorenja, ispravite postavku ili geometriju koju svako od njih navodi i ponovo generišite.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Značenje.** Simulacijom cijelog programa utvrđeno je da je s dijela uklonjen materijal koji nije trebao biti uklonjen, u određenom broju ćelija mreže, uz navedenu najveću dubinu i mjesto.

**Uzroci.** Premali ili negativan dodatak za obradu; alat prevelik za ugao; pripremak ili model pogrešno postavljeni jedan u odnosu na drugi; putanja alata ranije operacije čiji rez zadire u površinu završne obrade.

**Rješenje.**
1. Pokrenite **Simulate** i **Deviate** da vidite gdje.
2. Ispravite operaciju koja tu pravi rez (provjerite njen dodatak za obradu, alat i dubine) i ponovo je generišite.
3. Ponovo pokrenite postprocesor.

### `stock sim did not judge this program: ...`

**Značenje.** Simulacija pripremka nije mogla provjeriti program, pa CamCraft ne može reći da je siguran. Kada ni jedna druga provjera ne pokriva operacije, postprocesor se odbija izvršiti, umjesto da program propusti bez ocjene.

**Rješenje.** Pročitajte razlog iza dvotačke. Tipični razlozi su nedostatak pripremka (pogledajte stavku `no stock yet` u nastavku) ili operacija bez svježeg rezultata: zadajte pripremak, ponovo generišite navedene operacije i ponovo pokrenite postprocesor.

### `<operation> carries no generator-time verify verdict`

**Značenje.** Putanja alata te operacije generisana je bez sigurnosne provjere koja se izvršava pri generisanju, pa je ništa nije ocijenilo.

**Rješenje.** Ponovo generirajte operaciju.

## Operacije zastarijevaju nakon ažuriranja

Nova verzija programa može ispraviti grešku u generatoru putanja alata. Kada takva ispravka promijeni putanju alata, svaka keširana putanja alata koju je projekt sačuvao prije ispravke jednom se prikazuje kao zastarjela. Ponovo generirajte te operacije prije nego što pokrenete postprocesor. Tako stari pogrešan pomak nikada ne može neprimjetno proći kroz postprocesor.

## Upozorenja provjere (sudari)

Ona se prikazuju na stranici operacije i u grafičkom prikazu te blokiraju postprocesor.

### `shank/holder at move <n> collides with the uncut stock` (ili `... the part or an island`)

**Značenje.** Drška ili držač alata pri tom pomaku zalazi u materijal: alat je prekratak za tu dubinu ili je držač preširok za raspoloživi prostor.

**Rješenje.** Upotrijebite duži alat ili veći prepust (**Tools**, držač i dužina alata), vitkiji držač ili manju dubinu rezanja po prolazu, pa ponovo generirajte.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Značenje.** Držač se dijelu ili neobrađenom materijalu približava na manje od svog sigurnosnog razmaka.

**Rješenje.** Isto kao gore: veći prepust ili manji držač.

NC simulacija vanjskog programa (programa koji CamCraft nije generirao) također uzima alat onako kako je montiran: njegov prepust, nacrtani suženi dio i tijelo držača, procijenjene u odnosu na dio, a ne običan valjak. Zato se prsten držača koji u takvom programu udari u dio prijavljuje kao nalaz tijela u simulaciji i ne prolazi neprimjetno.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Značenje.** Brzi pomak prošao bi kroz pripremak umjesto iznad njega. Pomak je ispod sigurnosne ravni ili je u sigurnosnoj ravni, a sama ravan je unutar pripremka. U drugom slučaju operacija nosi i napomenu `Clearance in stock: ...` s visinama.

**Rješenje.** Na kartici Heights operacije podignite sigurnosnu visinu do vrha pripremka ili iznad njega, pa ponovo generirajte. Čeono glodanje kojim se u ranijoj operaciji spusti vrh pripremka ne rješava problem sigurnosne ravni koja je unutar pripremka: prvi pomak operacije i dalje mora proći iznad pripremka kakav je bio na početku (pogledajte stavku o prvom brzom hodu u nastavku).

NC simulacija postprocesiranog ili vanjskog programa reže pripremak redoslijedom iz programa i svaki brzi hod procjenjuje u odnosu na pripremak koji ostaje nakon ranijih pomaka, pa se i tu otkriva brzi hod u pripremak koji još nije odrezan (rez još nije napravljen). Za brzi hod do kojeg provjera nije mogla doći u okviru svog ograničenja ispisuje se "rapid move <n> was not judged (station budget spent)". To ne znači da je prošao provjeru.

### `tool meets the part on rapid move <n>`

**Značenje.** Alat, njegova drška ili njegov držač dodiruje gotovi dio pri brzom pomaku. Pomak može biti podizanje ili spuštanje, a ne samo poprečni prelaz. Ovo nije gornja poruka o pripremku: sigurnosna ravan može biti ispravna. Dijagnostika prikazuje sudare brzog hoda s dijelom u zasebnoj grupi, odvojeno od brzih hodova kroz pripremak, svaki s brojem pomaka. MCP `verify` prijavljuje vrstu `rapid_in_part`. Ovaj nalaz blokira postprocesor.

**Rješenje.** Odaberite imenovani pomak u grafičkom prikazu. Odmaknite ulaz u materijal ili povezni pomak od dijela, povećajte visinu odmicanja ili sigurnosnu visinu, ili upotrijebite kraći ili vitkiji sklop alata. Zatim ponovo generirajte.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Značenje.** Nakon izmjene alata mašina ne zna gdje se alat nalazi iznad radnog stola. Prvo se podiže ili spušta na sigurnosnu visinu, a zatim se na toj visini pomiče do početka operacije. Taj pomak može proći iznad bilo kojeg dijela pripremka ili bilo koje stezne naprave. (Haas postprocesor umjesto toga podiže alat na sigurnu visinu mašine kada je datoteka mašine navodi, a spušta ga na početku operacije. Provjera je ista.) Ovdje je sigurnosna visina `Z<h>` niža od vrha pripremka ili stezne naprave (`Z<t>`), pa bi pomak mogao udariti u to. Provjera uzima u obzir cijeli pripremak kakav je bio na početku i svaku steznu napravu u postavci, gdje god se nalazile, jer mjesto s kojeg alat dolazi nije poznato. Kod zakrenute (3+2) operacije visine se mjere duž zakrenutog alata, od koordinatnog početka zakrenute ravni.

**Rješenje.** Na kartici Heights operacije podignite sigurnosnu visinu iznad `Z<t>`, pa ponovo generirajte. To vrijedi i za operaciju u džepu koji je ranija operacija već izrezala (rez je već napravljen): njena sigurnosna visina i dalje mora biti iznad vrha pripremka kakav je bio na početku i iznad vrha svake stezne naprave.

Pokretanje postprocesora i **Verify** ponovo obavljaju ovu provjeru u odnosu na stezne naprave i pripremak u njihovom sadašnjem stanju, bez ponovnog generiranja. Stezna naprava koju dodate ili povisite nakon Generate otkriva se pri postprocesiranju, a stezna naprava koju odmaknete s puta prvog pomaka više ne zadržava postprocesor. Kada to novo očitavanje ne može završiti ili ne može procijeniti radni stol mašine, ostaju ocjene posljednjeg Generate, a redak postprocesora to navodi. Stranica operacije prikazuje ocjenu posljednjeg Generate sve dok se operacija ponovo ne generira.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Značenje.** Ista provjera kao u gornjoj stavci, na zakrenutoj (3+2) operaciji. Visine se mjere duž zakrenutog alata. `<h>` je sigurnosna visina kako je operacija postavlja, a `<t>` je najviši ugao pripremka ili stezne naprave, izmjeren na isti način. Najviši ugao nalazi se na strani koju zakretanje podiže, pa može biti viši od vrha pripremka kada pripremak stoji uspravno.

**Rješenje.** Na kartici Heights operacije podignite sigurnosnu visinu za najmanje `<d>` mm, pa ponovo generirajte.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Značenje.** Alat, držač ili brzi hod udara u škripac, stegu ili drugu steznu napravu u postavci. Provjera uzima alat onako kako je montiran: prepust, nacrtani suženi dio i tijelo držača. NC simulacija postprocesiranog programa procjenjuje isti montirani oblik u odnosu na stezne naprave.

**Rješenje.** Pomaknite steznu napravu ili joj promijenite veličinu na stranici Fixtures postavke, ili izmijenite operaciju tako da je zaobilazi (duži alat, drugačiji prilaz), pa ponovo generirajte.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Značenje.** Postavka ima stezne naprave, a provjera steznih naprava izvršena je bez kućišta vretena, jer datoteka mašine za njega ne navodi dimenzije (ili nijedna mašina nije montirana: redak tada glasi "no machine is mounted" (nijedna mašina nije montirana)). Alat, drška i držač su provjereni. CamCraft nikada ne pretpostavlja dimenzije kućišta. Izvještaj o provjeri i NC simulacija daju ovaj redak. To je redak "not judged" (nije procijenjeno), a ne uspješan prolaz provjere.

**Rješenje.** Navedite prečnik i dužinu tijela vretena na glavi mašine (`body_diameter` i `body_length` u datoteci `.mch`) ili montirajte mašinu za koju su navedeni, pa ponovo izvršite provjeru. Do tada na mašini provjerite siguran razmak između kućišta vretena i steznih naprava.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Značenje.** Postavka ima stezne naprave, a datoteka mašine navodi samo vrh vretena (`body_nose_only: true`). Provjera steznih naprava procijenila je alat, dršku, držač i vrh vretena, ali ne i širu glavu vretena iznad vrha. Datoteke za Tormach PCNC 770 i PCNC 1100 daju ovaj redak: Tormach objavljuje dimenzije njihovog vrha vretena, ali ne i potpuni oblik glave. To je redak "not judged" (nije procijenjeno), a ne uspješan prolaz provjere.

**Rješenje.** Na mašini provjerite siguran razmak između glave vretena i visokih steznih naprava. Ako znate oblik svoje glave, u vlastitoj kopiji datoteke mašine navedite tijelo koje ga obuhvata i uklonite `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Značenje.** Verifikator Envelope provjerio je ravne, uspravne rezne pomake ravnog prstastog glodala ili torusnog glodala u odnosu na tijelo modela radi neželjenog zasijecanja (lučni ili zakrenuti pomaci iz predostrožnosti se odbijaju kao zasijecanja), ali nije izmjerio preostali materijal za ta glodala. Mjeri ga za 3D Finish Waterline pri njegovoj navedenoj dubini rezanja po prolazu (Stepdown); ovo upozorenje tamo ipak vidite kada model ima više površina nego što provjera uzorkuje ili površinu okrenutu prema dolje unutar nivoa. MCP `verify` to prijavljuje kao vrstu `rest_unjudged`.

**Rješenje.** Budući da se neizmjereni preostali materijal nikada ne smatra nulom, ovo upozorenje zadržava postprocesor. Za operacije završne obrade Envelope upotrijebite loptasto glodalo ili prije postprocesiranja provjerite režim operacije i vrstu alata.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Značenje.** 3D Finish Waterline s ravnim prstastim glodalom ili torusnim glodalom ostavlja materijal koji glodalo ne može dosegnuti: kada bi se postavilo tako da tamo dodiruje model, zarezalo bi u susjednu površinu (rez bi zahvatio i nju). Uobičajeni uzrok je unutrašnji ugao s radijusom manjim od radijusa alata. Broj je najveća količina preostalog materijala, izmjerena na osnovu rezova ove operacije. MCP `verify` to prijavljuje kao vrstu `rest_unformed`.

**Rješenje.** Upozorenje zadržava postprocesor, čak i kada bi kasnija operacija obradila taj ugao. Upotrijebite alat čiji radijus nije veći od radijusa ugla.

## Granice mašine

### `machine <name>: <n> limit problem(s): ...`

**Značenje.** Program traži više nego što montirana mašina, prema navedenim podacima, može izvesti. Svaki problem je imenovan. Dva ćete često vidjeti:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (ili `below`): broj obrtaja vretena je izvan raspona mašine.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: pomak prelazi kraj ose.

**Uzroci.** Program je zaista izvan raspona mašine ili je broj u datoteci mašine pogrešan.

**Rješenje.**
1. Za rpm promijenite broj obrtaja vretena operacije (ili alata).
2. Za hod ose pomaknite nultu tačku radnog predmeta ili dio tako da pomak ostane unutar hoda, ili odaberite drugu mašinu.
3. Ako je broj u datoteci s opisom mašine pogrešan, ispravite ga u uređivaču mašine prema priručniku mašine.

## Pripremak, postavke i stezne naprave

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Značenje.** Operaciji je za proračun potreban pripremak, a postavka ga nema.

**Rješenje.** Idite na Setup > Stock i definirajte pripremak (pogledajte [Postavke](@/guide/set-up/setups.md)), a zatim ponovo generirajte. Dijalog škripca kaže isto drugim riječima: škripac steže pripremak, a ne uvezeni model.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Značenje.** Škripac i pripremak se preklapaju, pa se škripac ne može postaviti.

**Rješenje.** Odmaknite škripac od pripremka tako da se ne preklapaju (ili ispravite veličinu ili položaj pripremka na stranici Stock) i ponovo ga postavite.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Značenje.** Operacija 2D Pocket, 2D Adaptive ili 2D Offset s pripremkom kao izvorom, oko materijala dijela koji ostaje, ne može postaviti rezni alat nigdje u pojasu pripremka nakon primjene kontrola područja i dodatka za obradu. Kod pravougaonog pojasa između pripremka i dijela poruka sadrži `(minimum side width <w>)`; kod zakrivljenih, konkavnih ili pojaseva s više ostrva ta širina se izostavlja. Sve dužine su u jedinicama dokumenta.

**Rješenje.** Upotrijebite manji alat, povećajte marginu pripremka na Setup > Stock, smanjite dodatak za obradu ili umjesto toga vanjsku stranu dijela obradite rezom pomoću **2D Contour**.

## Alati

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Značenje.** Tokarski alat nema orijentaciju pločice, pa CamCraft ne može utvrditi koji se vrh koristi za nuliranje alata.

**Rješenje.** Otvorite alat u uređivaču alata i postavite njegovu tokarsku orijentaciju na broj od 1 do 9 koji odgovara pločici.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Značenje.** Držač alata koji ste nacrtali, uvezli ili odabrali iz biblioteke nije prihvaćen. Slijedi razlog. Za držač iz biblioteke to može biti `a Ø<d> mm shank does not fit - the holder takes <sizes>` ili `there is no holder '<name>' in the holder library`; za tijelo alata `the tool body reaches into the flutes`.

**Rješenje.** Odaberite držač alata koji prima dršku alata ili ispravite profil tako da počinje na kraju drške, pa ga ponovo primijenite. Alat zadržava svoj cilindrični držač dok se profil ne prihvati.

## Program nije zapisan

### `cannot write <path>: <reason>`

**Značenje.** NC program nije bilo moguće sačuvati na mjesto koje ste odabrali. Postprocesor ništa nije zapisao.

**Uzroci.** Folder ne postoji ili je samo za čitanje, datoteka je otvorena u drugom programu ili je disk pun.

**Rješenje.** Zatvorite datoteku tamo gdje je otvorena, odaberite folder u koji možete pisati i ponovo pokrenite postprocesor.

### `<operation>: no post resolved for its setup`

**Značenje.** Postavka ove operacije nema postprocesor.

**Rješenje.** Otvorite stranicu Post te postavke i odaberite ugrađeni postprocesor ili učitajte `.cps` skriptu postprocesora pomoću **Load post (.cps)**.

## Uvoz modela

### `file is empty`

**Značenje.** Datoteka koju ste odabrali nema sadržaja.

**Rješenje.** Ponovo izvezite model iz svog CAD programa i uvezite novu datoteku.

### `corrupt STL: <reason>` (također `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Značenje.** Datoteku nije bilo moguće pročitati kao format na koji upućuje njena ekstenzija. Razlog iza dvotačke navodi gdje je došlo do greške. Ništa nije uvezeno.

**Uzroci.** Datoteka skraćena zbog neuspjelog kopiranja ili preuzimanja; datoteka preimenovana u drugu ekstenziju; izvoz koji je zapisao nešto što nije model.

**Rješenje.** Ponovo izvezite iz CAD programa i provjerite da li se datoteka tamo otvara.

### `STEP model not meshed: <reason>`

**Značenje.** STEP datoteka je pročitana, ali CamCraft nije mogao napraviti mrežu jednog tijela koja ostaje unutar tolerancije uvoza. Razlog navodi tijelo i šta je zaustavilo izradu mreže. Ništa nije uvezeno: mreža koja je izvan svoje tolerancije nikada se ne koristi za putanju alata.

**Uzroci.** Najčešće je to ograničenje generatora mreže, a ne greška u datoteci. Na primjer, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` znači da je generator mreže prestao usitnjavati lice 0 dok su njegovi trouglovi još bili 0.27 mm udaljeni od površine, a za uvoz je potrebno 0.005 mm. Drugi razlozi navode tijelo koje je preveliko za tu toleranciju ili mrežu koja se ne zatvara.

**Rješenje.** Za lice ili ivicu s oznakom `capped` ponovo izvezite tu površinu ili krivu u jednostavnijem obliku (na primjer kao B-spline stepena 3) ili uvezite STL dijela. Za ostale razloge ponovo izvezite model ili uvezite STL.

### Podjela STEP krive odbijena

**Značenje.** Ivica ili kriva povlačenja je prekinuta, daje tačke koje nisu konačne ili prelazi ograničeni budžet izračunavanja. Poruka navodi ivicu i ljusku ili lice nastalo povlačenjem. CamCraft zaustavlja taj uvoz umjesto da neograničeno troši vrijeme na njegovu podjelu.

**Rješenje.** Popravite ili ponovo izvezite izvornu geometriju. Spojeni čvor B-spline krive može biti ispravan; stvarni skok ne može se učiniti sigurnim pomoću grube tolerancije.

Ljuska koja isto lice navodi više od jednom odbija se pri čitanju ljuske, prije nego što se za bilo koje lice napravi mreža. Poruka navodi lice, na primjer "face #53 is used twice". Popravite izvorni model; nemojte povećavati toleranciju da biste to zaobišli.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Značenje.** Napomena, a ne odbijanje. Površinski model (list, a ne zatvoreno tijelo) ima dva lica čije otvorene ivice idu jedna uz drugu, ali nisu spojene: pukotina unutar lista. Napomena navodi svaki par lica jednom (prvih osam, zatim "and N more") i najširi razmak. List se uvozi kao i prije. Za vrlo veliki list umjesto toga se ispisuje "the free edges of the sheet were not checked for gaps between its faces" (slobodne ivice lista nisu provjerene na razmake između njegovih lica).

**Rješenje.** Ako je pukotina bitna za putanju alata, spojite ili zašijte ta lica u CAD programu i ponovo uvezite datoteku.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Značenje.** Za tijelo nije bilo moguće napraviti zatvorenu mrežu, a CamCraft nije mogao navesti lica koja ostaju otvorena. Odbija uvoz umjesto da da model s rupom na koju ne upućuje nijedna poruka.

**Rješenje.** Popravite ili ponovo izvezite tijelo u CAD programu.

### STEP uvoz odbijen zbog tjemena koje ne leži na svojim ivicama

**Značenje.** Nakon popravljanja tijelo i dalje ima razmak na krajnjoj tački veći od granice uvoza. Granica je 0.001 mm kada datoteka ne navodi toleranciju; datoteka koja je navodi dobija tu toleranciju, unutar 0.001 do 0.01 mm. Poruka o odbijanju navodi korištenu granicu, daje razmak i koordinate tjemena s najvećim razmakom u milimetrima, na primjer `vertex (40.000000, 40.000000, 60.500000) mm`, kako biste ga mogli pronaći u CAD programu.

**Rješenje.** Popravite ili ponovo izvezite model na tom tjemenu.

Neke datoteke se čitaju s manje problema nego prije. Tijelo se više ne odbija kada jezgro završi konstruiranu krivu na licu za grešku zaokruživanja prije njegove ivice (eliptična ivica iz programa Fusion na radijusu zaobljenja). Za datoteku čije zakrivljene ivice ne leže na svojim površinama i koja navodi toleranciju mreža se može napraviti još jednom s grubljom tolerancijom od tražene, onoliko koliko to dopuštaju razmaci na ivicama. Taj model ima smanjenu vjernost i provjere ga tako i tretiraju; datoteka za koju se ni tada ne može napraviti mreža odbija se, a poruka navodi traženu toleranciju. Otkazivanje čitanja STEP datoteke sada zaustavlja i izradu krivih na licu s mnogo ivica.

### model '<model>' je bio `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Značenje.** Model je učitan za pregled, ali zatvorenoj STEP ljusci nakon izrade mreže nedostaju stijenke. Stranica modela i status uvoza navode tu rupu. Svaka operacija na modelu odbija se na postprocesoru jer se nijednoj provjeri zasijecanja alata u odnosu na njega ne može vjerovati.

**Rješenje.** Ponovo izvezite model ili uvezite ispravan STL. Veći budžet faceta rješava grube površine, ali ne i ove stijenke koje nedostaju. Uvozi tijela alata i steznih naprava i dalje odbijaju takve ljuske umjesto da ih učitaju nepotpune.

### `unsupported file type: <ext>`

**Značenje.** CamCraft čita STEP, STL i OBJ datoteke; ova ekstenzija nije nijedna od njih.

**Rješenje.** Izvezite model kao STEP (najbolje, zadržava tačne površine), STL ili OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Značenje.** IGES datoteke (`.iges`, `.igs`) i izvorne CAD datoteke (na primjer `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) odbijaju se uz poruku koja navodi taj format: CamCraft nema čitač za njih. Desktop aplikacija ima red **cadmpeg program** u **Settings > Tools and import** za konverter iz izvornih datoteka u STEP, ali se preko njega još ne konvertira nijedan izvorni format. U verziji za preglednik iste datoteke odbijaju se prije nego što uvoz počne.

**Rješenje.** Ponovo izvezite model iz svog CAD programa kao STEP.

### `model exceeds the import limit`

**Značenje.** Model ima više faceta nego što uvoz može sadržavati.

**Rješenje.** Izvezite grublju mrežu ili STEP datoteku (ona se pri uvozu teselira prema zadanom budžetu).

### `imported mesh contains non-finite coordinates`

**Značenje.** Datoteka sadrži koordinatu koja nije broj, pa se modelu ne može vjerovati.

**Rješenje.** Popravite ili ponovo izvezite model u CAD programu.

### `the STEP file states no length unit`

**Značenje.** STEP datoteka nema jedinicu dužine u svojim kontekstima jedinica. CamCraft ne čita model u pretpostavljenoj jedinici, jer pogrešna pretpostavka čini dio 25.4 puta prevelikim ili premalim.

**Rješenje.** U desktop aplikaciji odaberite jedinicu u pitanju **Length unit** koje se prikazuje pri uvozu. Skripta ili MCP klijent ponovo uvozi datoteku s `units` postavljenim na `"mm"` ili `"in"`. Za držač alata ili steznu napravu ponovo izvezite datoteku s navedenom jedinicom. CamCraft ne pamti odgovor: sljedeći uvoz datoteke, uključujući uvoz koji slijedi nakon izmjene povezane datoteke, ponovo postavlja pitanje.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Značenje.** STEP datoteka deklarira više od jedne jedinice dužine i one se ne slažu. CamCraft je odbija umjesto da pogađa razmjeru vašeg dijela.

**Rješenje.** Ponovo izvezite STEP datoteku sa samo jednom jedinicom za dužinu. Datoteka u inčima koja stigne 25.4 puta premala ili prevelika izvezena je bez navedene jedinice: provjerite veličinu na stranici modela i ponovo je izvezite u milimetrima.

### Mreža za mašinsku obradu se odbija ili ponovo pokušava

Mreža za mašinsku obradu je površina koju čitaju provjere neželjenog zasijecanja alata u komad. Ako njeno izmjereno odstupanje od modela prelazi zadanu toleranciju, CamCraft je ponovo pokušava izraditi, jedanput, s upola manjom tetivom, zadržavajući svaku provjeru prihvatljivosti, i zapisuje finiju tetivu u izvještaj o mreži. Odstupanje na splajn površinama i rotacionim površinama mjeri se ortogonalnom projekcijom, a granica odstupanja obuhvata površinu između tačaka uzorkovanja, a ne samo same tačke uzorkovanja. Mreža čija granica odstupanja i dalje prelazi toleranciju odbija se uz poruku koja je navodi po imenu. Ponovo izvezite model s jednostavnijim površinama ili prihvatite veću toleranciju samo ako to dio dopušta.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Značenje.** STEP model je teseliran grublje od uobičajene granice kako bi ostao unutar budžeta faceta, i to piše na stranici modela.

**Rješenje.** Ako su vam potrebne strože provjere, povećajte **STEP facet budget** na stranici modela i ponovo uvezite. Ako je neko lice dostiglo granicu broja izračuna pri profinjavanju ili se zakrivljeno lice nije moglo izmjeriti, veći budžet ne pomaže: ponovo izvezite model ili uvezite STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Značenje.** Sigurnosne provjere operacije zahtijevaju finiji model od uvezenog, pa se rad postprocesora blokira umjesto da se propusti neprovjeren. Srodan oblik poruke završava sa `imported too coarsely to verify; re-import with a larger STEP facet budget`. Dva druga oblika navode svoj uzrok: `imported too coarsely to verify because a face hit the refinement evaluation cap` i `imported too coarsely to verify because a curved face could not be measured`. Uzrok ostaje zapisan uz model kroz izmjene, poništavanje i projektnu datoteku.

**Rješenje.** Uradite ono što poruka kaže. Kod općeg oblika poruke ponovo uvezite model s većim **STEP facet budget**, a zatim ponovo generišite. Kod granice broja izračuna ili neizmjerenog zakrivljenog lica veći budžet ne pomaže: ponovo izvezite model iz svog CAD programa ili uvezite STL, a zatim ponovo generišite.

## Struganje

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Značenje.** Operaciji struganja dodijeljen je alat koji nije pločica za struganje. Ista formulacija poruke javlja se i za Profile Rough (gruba obrada profila), Profile Finish (završna obrada profila), Chamfering (obaranje ivica), Taper Turning (struganje konusa) i Multi-Pass Turning (struganje u više prolaza).

**Rješenje.** Odaberite pločicu za struganje na kartici Geometry te operacije.

### `the part's axis of revolution is not the lathe spindle: ...`

**Značenje.** Dio je nagnut ili je izmaknut od središnje linije vretena, pa bi se struganjem onako kako ga je postprocesor ispisao rezom dobio konus ili ekscentar. Poruka navodi nagib i odmak.

**Rješenje.** Poravnajte osu dijela s globalnom Z osom i pomjerite nultu tačku radnog predmeta na vreteno, kako poruka kaže, a zatim ponovo generišite.

### `a Plasma Profile operation cannot be posted through a lathe post` (također Probe)

**Značenje.** Postprocesor za strug vrti obradak brzinom alata; operacija koja nije strugarska bila bi pogrešno ispisana. Poruka koja počinje sa `a <kind> operation would be posted on the work spindle` isto je takvo odbijanje za operaciju glodanja.

**Rješenje.** Ispišite je postprocesorom za njenu vlastitu mašinu, izvedite rez pogonjenim rotirajućim alatima na revolveru uz C osu ako mašina to ima, ili onemogućite operaciju.

## Plazma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Značenje.** Alat operacije nije gorionik.

**Rješenje.** Odaberite alat tipa gorionik; njegov prečnik je širina reza.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Značenje.** Operacija plazme nema putanju alata, pa provjere redoslijeda rezova i širine reza nisu imale šta ocijeniti.

**Rješenje.** Odaberite operaciju, kliknite **Generate**, a zatim ponovo pokrenite postprocesor.

### `the 3D stock sim does not run for plasma`

**Značenje.** Nije greška: izvještaj kaže da se gorionik ocjenjuje prema pravilima za plazmu (redoslijed rezova, prelazak preko reza i slično), a ne 3D simulacijom pripremka.

**Rješenje.** Nikakvo; ako pravila za plazmu odbiju program, postprocesor navodi problem.

## Prijavite problem ili zatražite novu funkciju

Otvorite **Report an issue** na statusnoj traci, pored **Debug info**. Unesite kratak naslov, a zatim odaberite **Report a bug** ili **Request a feature**. CamCraft u vašem pregledniku otvara unaprijed popunjenu GitHub prijavu (issue). Naslov, dijagnostički podaci i oznaka za grešku ili poboljšanje već su popunjeni. Dodajte šta se dogodilo i korake kojima se to može ponoviti, a zatim pošaljite prijavu na GitHubu. Samo otvaranje preglednika ne šalje prijavu umjesto vas.

Isto dugme traži snimak zaslona cijelog prozora aplikacije i kopira ga u međuspremnik. Zalijepite sliku u opis GitHub prijave. Statusni red potvrđuje kopiranje ili javlja da snimak zaslona nije stigao. Prvo pregledajte otvorene prijave kako ne biste napravili duplikat. Ako CamCraft ne može pročitati sliku prozora, statusni red to javlja i ne ostaje na kopiranju. Kompletan tekstualni izvještaj se zadržava.

## Postavke veze za AI Chat

Otvorite **AI Chat** iz **View > Panels**. Odaberite **Provider** i **Model**. Desktop verzije podržavaju Anthropic, OpenAI (ChatGPT modele), Gemini i Ollama. Sve lokalne unaprijed zadane postavke panela koriste Ollama. Panel nema polje za adresu krajnje tačke (endpoint). Za druga izvršna okruženja i vanjske agente pogledajte [vodič za AI](../../automate/ai/). Ključevi za usluge u oblaku uzimaju se najprije iz `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` ili `GEMINI_API_KEY`, a zatim iz spremišta ključeva operativnog sistema. Koristite **Set API key...** u panelu da sačuvate ključ u spremištu ključeva operativnog sistema; ključevi se ne čuvaju u projektu niti u korisničkim postavkama.

**Offline only** (u **Settings > AI**) pamti se između pokretanja i dopušta samo lokalne (loopback) krajnje tačke na ovom računaru. Isključite tu opciju da biste koristili pružaoca usluga u oblaku. Nelokalna obična HTTP krajnja tačka se odbija. Ovo je samo kratka uputa o vezi; za kompletne korake podešavanja pogledajte [vodič za AI](../../automate/ai/).

## Još nije obuhvaćeno

Odbijanja za žičanu i upustnu eroziju još nisu na ovoj stranici. Ako naiđete na poruku koje ovdje nema, [prijavite je](https://github.com/NeoTech/Camcraft/issues) uz tekst poruke i, ako možete, projektnu datoteku.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
