+++
title = "Rješavanje problema"
description = "Pronađite poruku koju vidite, saznajte što znači i kako riješiti problem."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Ova je stranica organizirana prema onome što vidite. Pronađite poruku (ili njezin početak; dijelovi u šiljastim zagradama popunjavaju se vašom operacijom, alatom ili brojevima), pročitajte što znači, a zatim slijedite rješenje. Za pravila na kojima se temelje odbijanja pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

## Aplikacija ne otvara prozor

### `no GPU adapter could render to this window`

**Značenje.** CamCraft crta pomoću grafičke kartice, a nijedan od adaptera koje je isprobao nije mogao prikazati sliku u prozoru. Poruka zatim navodi što je isprobano, a što preskočeno.

**Uzroci.** Star ili nepostojeći grafički upravljački program; udaljena radna površina ili virtualni stroj bez GPU-a; upravljački program koji radi samo s jednim grafičkim backendom.

**Rješenje.**
1. Ažurirajte grafički upravljački program i ponovno pokrenite aplikaciju.
2. Odaberite backend: pokrenite CamCraft s `--gpu-backend dx12`, `metal`, `vulkan` ili `gl` ili postavite varijablu okruženja `CAMCRAFT_GPU_BACKEND` na jednu od tih vrijednosti. Zastavica ima prednost pred varijablom.
3. Ako se koristi pogrešna kartica, navedite onu koju želite pomoću `--gpu <part of its name>` (ili `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Značenje.** Backend koji ste zatražili nije jedan od četiri podržana. CamCraft ga odbija i navodi njegovo ime, umjesto da potiho odabere neki drugi.

**Rješenje.** Ispravite pravopis u `--gpu-backend` ili `CAMCRAFT_GPU_BACKEND`. Zastavica bez vrijednosti (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) odbija se na isti način: zadajte joj vrijednost.

## Radna površina zamrzne se ili se ponovno pokrene kada se CamCraft otvori (Linux, dva GPU-a)

**Značenje.** Imate više od jedne grafičke kartice, a CamCraft je nacrtao svoj prozor na diskretnoj kartici na koju nije priključen nijedan monitor, dok su vaši monitori na drugoj kartici (često onoj ugrađenoj u procesor). Neke Wayland radne površine ne uspijevaju preuzeti sliku s kartice koja ne pogoni nijedan monitor. To je uočeno s KDE Plasma 6.8 i karticom Intel Arc na stolnom računalu: radna površina zapisuje `Vulkan device lost` i može se srušiti, čime se zatvaraju svi otvoreni prozori. Drugi programi na istoj kartici čine isto, na primjer `vkcube`, pa su uzrok radna površina i grafički upravljački program, a ne CamCraft.

Zapisnik (`camcraft.log`) navodi koja je kartica korištena. Kada je bila dostupna druga kartica, sadrži i redak koji počinje s `gpu: drawing on the discrete`.

**Rješenje.** Odaberite karticu na koju su priključeni vaši monitori:
1. Pokrenite CamCraft s `--gpu <part of its name>`, na primjer `--gpu "UHD Graphics 630"`, ili postavite `CAMCRAFT_GPU` na isti tekst. Nazivi se nalaze u recima `gpu: seen` u zapisniku.
2. Ili ga pokrenite preko X11 umjesto preko Waylanda, čime se zadržava diskretna kartica: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU izračun prelazi na CPU

Zapisnik može prijaviti `uncaptured GPU error` ili `GPU compute device lost`. Dijeljeni uređaj za izračun tada ostaje onemogućen do kraja procesa. CamCraft čuva prvi razlog kvara, zapisuje ga jednom i za kasnije izračune rezanja pripremka koristi izvođenje na CPU-u. Ne stvara uvijek iznova uređaj za izračun koji je zakazao.

Za pokretanje s onemogućenim izračunom postavite `CAMCRAFT_GPU_COMPUTE=off` prije pokretanja CamCrafta. Time se ne odabire adapter koji crta prozor. Prelazak izračuna na CPU nije oporavak od svakog kvara grafičkog upravljačkog programa: ako se prozor ne može iscrtati, slijedite gore navedene korake za rješavanje problema s prozorom. Prelazak na CPU ne zaobilazi provjeru niti utvrđuje sigurnost stroja.

## Postprocesiranje

Sve se ovo pojavljuje u prozoru **Post refused**; ništa nije zapisano u datoteku.

### `no operations to post`

**Značenje.** Dokument nema nijednu operaciju za zapisivanje.

**Rješenje.** Dodajte operaciju, zatim je generirajte i ponovno pokrenite postprocesiranje.

### `no operations to post: every operation is suppressed`

**Značenje.** Operacije postoje, ali sve su isključene, pa bi program bio prazan.

**Rješenje.** Poništite potiskivanje operacija koje trebaju biti u programu.

### `<operation>: no toolpath yet - generate it first`

**Značenje.** Operacija nikada nije generirana, pa nema ničega za postprocesiranje.

**Rješenje.** Odaberite operaciju i kliknite **Generate**, zatim ponovno pokrenite postprocesiranje.

### `<operation>: inputs moved since generation - regenerate before posting`

**Značenje.** Putanja alata operacije je zastarjela. Model, pripremak, alat, nultočka obratka ili vlastite postavke operacije promijenili su se nakon njezina generiranja. Stranica operacije prikazuje isto stanje kao `Stale`, zajedno s razlogom.

**Rješenje.** Odaberite operaciju i kliknite **Generate**. Da biste pronašli sve zastarjele operacije, potražite `Stale` na stranicama operacija. Istoimeni alat učitan iz datoteke biblioteke alata također čini zastarjelima operacije koje ga koriste: ponovno ih generirajte.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Značenje.** Alat s kojim je operacija izrađena izbrisan je, više nije alat ili ne može rezati ovu vrstu operacije (poruka navodi što operaciji treba). Ponovno generiranje ne bi pomoglo, pa se postprocesiranje blokira i problem se izričito imenuje.

**Rješenje.** Otvorite operaciju, odaberite prikladan alat na njezinoj kartici Geometry (ili ponovno dodajte alat) i ponovno kliknite **Generate**.

### `<operation>: tool <n> is not in the library`

**Značenje.** Broj alata operacije ne postoji u biblioteci alata dokumenta.

**Rješenje.** Dodajte alat ili odaberite drugi za tu operaciju, zatim ponovno generirajte.

### `post blocked - <operation>: <n> warning(s): ...`

**Značenje.** Vlastite provjere operacije pronašle su nešto nesigurno u njezinoj putanji alata. Sporne kretnje označene su u grafičkom prikazu. Redci u nastavku objašnjavaju česta upozorenja.

**Rješenje.** Pročitajte upozorenja, ispravite postavku ili geometriju koju svako od njih navodi i ponovno generirajte.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Značenje.** Simulacijom cijelog programa utvrđeno je da je s dijela uklonjen materijal, u određenom broju ćelija mreže, uz navedenu najveću dubinu i njezino mjesto.

**Uzroci.** Premali ili negativan dodatak za završnu obradu; prevelik alat za neki kut; pripremak ili model međusobno pogrešno postavljeni; putanja alata ranije operacije koja zarezuje u završnu površinu.

**Rješenje.**
1. Pokrenite **Simulate** i **Deviate** da vidite gdje.
2. Ispravite operaciju koja tamo reže (provjerite njezin dodatak za završnu obradu, alat i dubine) i ponovno je generirajte.
3. Ponovno pokrenite postprocesiranje.

### `stock sim did not judge this program: ...`

**Značenje.** Simulacija pripremka nije mogla provjeriti program, pa CamCraft ne može reći da je siguran. Kada ni nijedna druga provjera ne pokriva operacije, postprocesiranje se odbija umjesto da program prođe neocijenjen.

**Rješenje.** Pročitajte razlog iza dvotočke. Tipični su razlozi da nedostaje pripremak (pogledajte unos `no stock yet` u nastavku) ili da operacija nema svjež rezultat: postavite pripremak, ponovno generirajte navedene operacije i ponovno pokrenite postprocesiranje.

### `<operation> carries no generator-time verify verdict`

**Značenje.** Putanja alata operacije generirana je bez sigurnosne provjere koja se izvodi pri generiranju, pa je ništa nije ocijenilo.

**Rješenje.** Ponovno generirajte operaciju.

## Operacije nakon ažuriranja postaju zastarjele

Nova verzija programa može ispraviti pogrešku u generatoru putanja alata. Kada takav ispravak promijeni putanju alata, svaka predmemorirana putanja alata u projektu spremljenom prije ispravka jednom se prikazuje kao zastarjela. Te operacije ponovno generirajte prije postprocesiranja. Tako stari pogrešan pomak nikada ne može neprimjetno proći kroz postprocesor.

## Upozorenja verifikacije (kolizije)

Ona se prikazuju na stranici operacije i u prozoru prikaza te blokiraju postprocesiranje.

### `shank/holder at move <n> collides with the uncut stock` (ili `... the part or an island`)

**Značenje.** Drška alata ili držač alata pri tom pomaku zadire u materijal: alat je prekratak za tu dubinu ili je držač alata preširok za raspoloživi prostor.

**Rješenje.** Upotrijebite dulji alat ili veći izboj (**Tools**, držač alata i duljina alata), vitkiji držač alata ili manju dubinu po koraku te ponovno generirajte.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Značenje.** Držač alata približava se izratku ili neobrađenom materijalu na manje od svoje zračnosti.

**Rješenje.** Isto kao gore: veći izboj ili manji držač alata.

NC simulacija vanjskog programa (programa koji CamCraft nije generirao) također uzima alat onako kako je ugrađen: njegov izboj, nacrtani vrat i tijelo držača alata, a ocjenjuje ih prema izratku, a ne kao običan valjak. Stoga se prsten držača alata koji u takvom programu udari u izradak prijavljuje kao nalaz simulacije za tijelo držača i ne prolazi neprimjetno.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Značenje.** Brzi pomak prošao bi kroz pripremak umjesto iznad njega. Pomak je ispod sigurnosne ravnine ili je na sigurnosnoj ravnini, a sama je ravnina unutar pripremka. U drugom slučaju operacija nosi i napomenu `Clearance in stock: ...` s visinama.

**Rješenje.** Na kartici Heights operacije podignite sigurnosnu visinu na vrh pripremka ili iznad njega te ponovno generirajte. Čeono glodanje kojim se pripremak snizi u ranijoj operaciji ne ispravlja sigurnosnu ravninu koja je unutar pripremka: prvi pomak operacije i dalje mora proći iznad pripremka kakav je bio na početku (vidi unos o prvom brzom hodu u nastavku).

NC simulacija postprocesiranog ili vanjskog programa reže pripremak redoslijedom programa i svaki brzi hod ocjenjuje prema pripremku koji ostaje nakon prethodnih pomaka, pa se ondje pronalazi i brzi hod u pripremak koji još nije izrezan. Za brzi hod do kojeg provjera nije mogla doći unutar svojeg ograničenja ispisuje se "rapid move <n> was not judged (station budget spent)" (brzi pomak nije ocijenjen, ograničenje provjere je potrošeno). To ne znači da je prošao provjeru.

### `tool meets the part on rapid move <n>`

**Značenje.** Alat, njegova drška ili njegov držač alata dodiruje gotovi izradak pri brzom pomaku. Pomak može biti podizanje ili spuštanje, a ne samo poprečno kretanje. Ovo nije gornja poruka o pripremku: sigurnosna ravnina može biti ispravna. Dijagnostika prikazuje brze hodove u izradak u zasebnoj skupini, odvojeno od brzih hodova u pripremak, svaki s brojem pomaka. MCP `verify` prijavljuje vrstu `rapid_in_part`. Taj nalaz blokira postprocesiranje.

**Rješenje.** Odaberite navedeni pomak u prozoru prikaza. Odmaknite ulaz alata ili spojni pomak od izratka, podignite visinu povrata alata ili sigurnosnu visinu ili upotrijebite kraći ili vitkiji sklop alata. Zatim ponovno generirajte.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Značenje.** Nakon izmjene alata stroj ne zna gdje se alat nalazi iznad stola. Najprije se podiže ili spušta na sigurnosnu visinu, a zatim se na toj visini pomiče poprečno do početka operacije. Taj pomak može prijeći preko bilo kojeg dijela pripremka ili bilo koje naprave. (Haas postprocesor umjesto toga podiže alat na sigurnu visinu stroja kada je datoteka s opisom stroja navodi, a spušta ga na početku operacije. Provjera je ista.) Ovdje je sigurnosna visina `Z<h>` niža od vrha pripremka ili naprave (`Z<t>`), pa bi pomak mogao udariti u njih. Provjera uzima cijeli pripremak kakav je bio na početku i svaku napravu u stezanju, gdje god se nalazili, jer mjesto s kojeg alat dolazi nije poznato. Kod nagnute (3+2) operacije visine se mjere uzduž nagnutog alata, od ishodišta nagnute ravnine.

**Rješenje.** Na kartici Heights operacije podignite sigurnosnu visinu iznad `Z<t>` te ponovno generirajte. To vrijedi i za operaciju u džepu koji je ranija operacija već izrezala: njezina sigurnosna visina i dalje mora biti iznad vrha pripremka kakav je bio na početku te iznad vrha svake naprave.

Postprocesiranje i **Verify** ponovno izvode ovu provjeru prema napravama i pripremku kakvi su sada, bez ponovnog generiranja. Naprava koju dodate ili povisite nakon naredbe Generate otkriva se pri postprocesiranju, a naprava koju maknete s puta prvog pomaka više ne zadržava postprocesiranje. Ako ta nova provjera ne može završiti ili ne može ocijeniti stol stroja, ostaju ocjene posljednje naredbe Generate, što se navodi u retku postprocesora. Stranica operacije prikazuje ocjenu posljednje naredbe Generate dok se operacija ponovno ne generira.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Značenje.** Ista provjera kao u gornjem unosu, ali kod nagnute (3+2) operacije. Visine se mjere uzduž nagnutog alata. `<h>` je sigurnosna visina kako je operacija zadaje, a `<t>` je najviši ugao pripremka ili naprave, mjeren na isti način. Najviši ugao nalazi se na strani koju nagib podiže, pa može biti viši od vrha pripremka u uspravnom položaju.

**Rješenje.** Na kartici Heights operacije podignite sigurnosnu visinu za najmanje `<d>` mm te ponovno generirajte.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Značenje.** Alat, držač alata ili brzi hod udara u strojni škripac, stezaljku ili drugu napravu u stezanju. Provjera uzima alat onako kako je ugrađen: izboj, nacrtani vrat i tijelo držača alata. NC simulacija postprocesiranog programa ocjenjuje isti ugrađeni oblik prema napravama.

**Rješenje.** Pomaknite napravu ili joj promijenite veličinu na stranici Fixtures tog stezanja ili promijenite operaciju tako da je zaobilazi (dulji alat, drukčiji prilaz), a zatim ponovno generirajte.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Značenje.** Stezanje ima stezni pribor, a provjera naprava provedena je bez kućišta vretena jer datoteka s opisom stroja ne navodi njegovu veličinu (ili nijedan stroj nije postavljen: tada redak glasi "no machine is mounted" (nijedan stroj nije postavljen)). Alat, drška i držač alata provjereni su. CamCraft nikada ne pretpostavlja veličinu kućišta. Taj redak ispisuju i izvještaj verifikacije i NC simulacija. To je redak "not judged" (nije ocijenjeno), a ne potvrda da je provjera prošla.

**Rješenje.** Navedite promjer i duljinu tijela vretena na glavi stroja (`body_diameter` i `body_length` u datoteci `.mch`) ili postavite stroj koji ih navodi pa ponovno provedite verifikaciju. Do tada na stroju provjerite zračnost između kućišta vretena i steznog pribora.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Značenje.** Stezanje ima stezni pribor, a datoteka s opisom stroja navodi samo nos vretena (`body_nose_only: true`). Provjera naprava ocijenila je alat, dršku, držač alata i nos, ali ne i širu glavu vretena iznad nosa. Datoteke za Tormach PCNC 770 i PCNC 1100 daju taj redak: Tormach objavljuje veličinu nosa tih strojeva, ali ne i puni oblik glave. To je redak "not judged" (nije ocijenjeno), a ne potvrda da je provjera prošla.

**Rješenje.** Na stroju provjerite zračnost između glave vretena i visokog steznog pribora. Ako znate oblik svoje glave, u vlastitoj kopiji datoteke s opisom stroja navedite tijelo koje je obuhvaća i uklonite `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Značenje.** Verifikator Envelope provjerio je ravne pomake rezanja uspravnim ravnim vretenastim glodalom ili torusnim glodalom prema tijelu modela radi neželjenog zarezivanja (lučni ili nagnuti pomaci iz opreza se smatraju neželjenim zarezivanjem), ali nije izmjerio preostali materijal za ta glodala. Mjeri ga za operaciju 3D Finish Waterline uz njezin zadani Stepdown; ovo upozorenje i ondje vidite kada model ima više ploha nego što provjera uzorkuje ili plohu okrenutu prema dolje unutar razina. MCP `verify` to prijavljuje kao vrstu `rest_unjudged`.

**Rješenje.** Budući da se neizmjereni preostali materijal nikada ne smatra nulom, ovo upozorenje zadržava postprocesiranje. Za operacije završne obrade Envelope upotrijebite kuglasto glodalo ili prije postprocesiranja provjerite način rada operacije i vrstu alata.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Značenje.** Operacija 3D Finish Waterline s ravnim vretenastim glodalom ili torusnim glodalom ostavlja materijal koji glodalo ne može dosegnuti: kada bi se postavilo tako da ondje dodiruje model, zarezalo bi u susjednu plohu. Uobičajeni je uzrok unutarnji kut s polumjerom manjim od polumjera alata. Broj je najveća količina preostalog materijala, izmjerena prema rezovima ove operacije. MCP `verify` to prijavljuje kao vrstu `rest_unformed`.

**Rješenje.** Upozorenje zadržava postprocesiranje, čak i kada bi kasnija operacija obradila taj kut. Upotrijebite alat čiji polumjer nije veći od polumjera kuta.

## Granice stroja

### `machine <name>: <n> limit problem(s): ...`

**Značenje.** Program traži više nego što postavljeni stroj prema svojim podacima može. Svaki je problem imenovan. Dva ćete često vidjeti:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (ili `below`): broj okretaja vretena izvan je raspona stroja.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: pomak prelazi kraj osi.

**Uzroci.** Program je doista izvan raspona stroja ili je broj u datoteci s opisom stroja pogrešan.

**Rješenje.**
1. Za rpm promijenite broj okretaja vretena u operaciji (ili kod alata).
2. Za hod osi pomaknite nultočku obratka ili izradak tako da pomak ostane unutar hoda ili odaberite drugi stroj.
3. Ako je broj u datoteci s opisom stroja pogrešan, ispravite ga u uredniku strojeva prema priručniku stroja.

## Pripremak, stezanja i naprave

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Značenje.** Operaciji je za izračun potreban pripremak, a stezanje ga nema.

**Rješenje.** Otvorite Setup > Stock i definirajte pripremak (pogledajte [Stezanja](@/guide/set-up/setups.md)), a zatim ponovno generirajte. Dijaloški okvir škripca kaže isto drugim riječima: škripac steže pripremak, a ne uvezeni model.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Značenje.** Škripac i pripremak se preklapaju, pa se škripac ne može postaviti.

**Rješenje.** Odmaknite škripac od pripremka (ili ispravite veličinu ili položaj pripremka na stranici Stock) i ponovno ga postavite.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Značenje.** Operacija džepa 2D Pocket, operacija 2D Adaptive ili 2D Offset s izvorom iz pripremka, oko materijala izratka koji ostaje, ne može smjestiti rezni alat nigdje u traci pripremka nakon primjene postavki područja i dodatka za obradu. Kod pravokutnog pojasa između pripremka i izratka poruka sadrži `(minimum side width <w>)`; kod zakrivljenih ili konkavnih pojaseva te pojaseva s više otoka ta se širina izostavlja. Sve su duljine u jedinicama dokumenta.

**Rješenje.** Upotrijebite manji alat, povećajte dodatak pripremka u Setup > Stock, smanjite dodatak za obradu ili umjesto toga obradite vanjsku stranu izratka konturnim glodanjem **2D Contour**.

## Alati

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Značenje.** Tokarski alat nema orijentaciju pločice, pa CamCraft ne može utvrditi koji se vrh dotiče pri određivanju korekcije alata.

**Rješenje.** Otvorite alat u uredniku alata i postavite njegovu tokarsku orijentaciju na broj od 1 do 9 koji odgovara pločici.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Značenje.** Držač alata koji ste nacrtali, uvezli ili odabrali iz biblioteke nije prihvaćen. Slijedi razlog. Za držač alata iz biblioteke to može biti `a Ø<d> mm shank does not fit - the holder takes <sizes>` ili `there is no holder '<name>' in the holder library`; za tijelo alata `the tool body reaches into the flutes`.

**Rješenje.** Odaberite držač alata koji prihvaća dršku alata ili ispravite profil tako da počinje na kraju drške, pa ga ponovno primijenite. Alat zadržava cilindar držača alata dok profil ne bude prihvaćen.

## Program se ne zapisuje

### `cannot write <path>: <reason>`

**Značenje.** NC program nije se mogao spremiti na mjesto koje ste odabrali. Ništa nije postprocesirano.

**Uzroci.** Mapa ne postoji ili je samo za čitanje, datoteka je otvorena u drugom programu ili je disk pun.

**Rješenje.** Zatvorite datoteku ondje gdje je otvorena, odaberite mapu u koju možete zapisivati i ponovno pokrenite postprocesor.

### `<operation>: no post resolved for its setup`

**Značenje.** Stezanje te operacije nema postprocesor.

**Rješenje.** Otvorite stranicu Post tog stezanja i odaberite ugrađeni postprocesor ili učitajte skriptu postprocesora `.cps` pomoću **Load post (.cps)**.

## Uvoz modela

### `file is empty`

**Značenje.** Datoteka koju ste odabrali nema sadržaja.

**Rješenje.** Ponovno izvezite model iz svog CAD programa i uvezite novu datoteku.

### `corrupt STL: <reason>` (također `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Značenje.** Datoteka se nije mogla pročitati u formatu na koji upućuje njezina ekstenzija. Razlog iza dvotočke navodi gdje je došlo do pogreške. Ništa nije uvezeno.

**Uzroci.** Datoteka je skraćena zbog neuspjelog kopiranja ili preuzimanja; datoteka je preimenovana u drugu ekstenziju; izvozom je zapisano nešto što nije model.

**Rješenje.** Ponovno izvezite datoteku iz CAD programa i provjerite otvara li se ondje.

### `STEP model not meshed: <reason>`

**Značenje.** STEP datoteka je pročitana, ali CamCraft nije mogao izraditi mrežu jednog tijela koja ostaje unutar tolerancije uvoza. Razlog navodi tijelo i ono što je zaustavilo izradu mreže. Ništa nije uvezeno: mreža koja je izvan svoje tolerancije nikada se ne koristi za putanju alata.

**Uzroci.** Najčešće je to ograničenje generatora mreže, a ne pogreška u datoteci. Na primjer, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` znači da je generator mreže prestao profinjavati plohu 0 dok su njegovi trokuti još bili 0.27 mm udaljeni od površine, a za uvoz je potrebno 0.005 mm. Drugi razlozi navode tijelo koje je preveliko za toleranciju ili mrežu koja se ne zatvara.

**Rješenje.** Za plohu ili brid s oznakom `capped` ponovno izvezite tu površinu ili krivulju u jednostavnijem obliku (na primjer kao B-spline stupnja 3) ili uvezite STL izratka. Za ostale razloge ponovno izvezite model ili uvezite STL.

### Odbijena podjela STEP krivulje

**Značenje.** Brid ili krivulja povlačenja ima prekid, daje točke koje nisu konačne ili premašuje ograničeni broj dopuštenih izračuna. Poruka navodi brid i ljusku ili plohu nastalu povlačenjem. CamCraft prekida taj uvoz umjesto da neograničeno troši vrijeme na njezinu podjelu.

**Rješenje.** Popravite ili ponovno izvezite izvornu geometriju. Spojni čvor B-spline krivulje može biti ispravan; stvarni skok ne može se učiniti sigurnim grubom tolerancijom.

Ljuska koja istu plohu navodi više puta odbija se pri čitanju ljuske, prije nego što se za ijednu plohu izradi mreža. Poruka navodi plohu, na primjer "face #53 is used twice". Ispravite izvorni model; nemojte povećavati toleranciju kako biste to zaobišli.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Značenje.** Napomena, a ne odbijanje. Plošni model (površina, a ne zatvoreno tijelo) ima dvije plohe čiji otvoreni bridovi idu jedan uz drugi, ali nisu spojeni: pukotina unutar plošnog modela. Napomena navodi svaki par ploha jedanput (prvih osam, a zatim "and N more") i najširi razmak. Plošni model uvozi se kao i prije. Za vrlo velik plošni model umjesto toga prikazuje se "the free edges of the sheet were not checked for gaps between its faces" (slobodni bridovi plošnog modela nisu provjereni na razmake između njegovih ploha).

**Rješenje.** Ako je pukotina bitna za putanju alata, spojite ili zašijte te plohe u CAD programu i ponovno uvezite datoteku.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Značenje.** Za tijelo se nije mogla izraditi zatvorena mreža, a CamCraft nije mogao navesti plohe koje ostaju otvorene. Odbija uvoz umjesto da isporuči model s rupom na koju ne upućuje nijedna poruka.

**Rješenje.** Popravite ili ponovno izvezite tijelo u CAD programu.

### STEP uvoz odbijen zbog vrha koji ne leži na svojim bridovima

**Značenje.** Nakon popravljanja geometrije tijelo i dalje ima razmak između krajnjih točaka veći od granice uvoza. Granica je 0.001 mm kada datoteka ne navodi toleranciju; datoteka koja je navodi dobiva tu toleranciju, unutar raspona od 0.001 do 0.01 mm. U poruci o odbijanju navedena je korištena granica, razmak i koordinate vrha s najvećim razmakom u milimetrima, na primjer `vertex (40.000000, 40.000000, 60.500000) mm`, kako biste ga mogli pronaći u CAD programu.

**Rješenje.** Popravite model na tom vrhu ili ga ponovno izvezite.

Neke se datoteke čitaju s manje poteškoća nego prije. Tijelo se više ne odbija kada jezgra na plohi završi izrađenu krivulju za iznos pogreške zaokruživanja prije njezina brida (Fusionov eliptični brid na kutnom radijusu). Za datoteku čiji zakrivljeni bridovi ne leže na svojim površinama i koja navodi toleranciju mreža se može još jednom izraditi s grubljom tolerancijom od zatražene, onoliko koliko to dopuštaju razmaci na njezinim bridovima. Takav model ima smanjenu vjernost i provjere ga tako i tretiraju; datoteka za koju se ni tada ne može izraditi mreža odbija se, a poruka navodi zatraženu toleranciju. Otkazivanje čitanja STEP datoteke sada zaustavlja rad i usred izrade krivulja na plohi s mnogo bridova.

### model '<model>' je `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Značenje.** Model je učitan za pregled, ali zatvorenoj STEP ljusci nakon izrade mreže nedostaju stijenke. Stranica modela i status uvoza navode rupu. Svaka operacija na tom modelu odbija se pri postprocesiranju jer se nijednoj provjeri neželjenog zarezivanja na njemu ne može vjerovati.

**Rješenje.** Ponovno izvezite model ili uvezite ispravan STL. Veći dopušteni broj faceta rješava problem grubih površina, a ne ovih stijenki koje nedostaju. Uvoz tijela alata i naprava i dalje odbija takve ljuske umjesto da ih učita nepotpune.

### `unsupported file type: <ext>`

**Značenje.** CamCraft čita STEP, STL i OBJ datoteke; ova ekstenzija nije nijedna od njih.

**Rješenje.** Izvezite model kao STEP (najbolje, zadržava točne površine), STL ili OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Značenje.** IGES datoteke (`.iges`, `.igs`) i izvorne CAD datoteke (na primjer `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) izričito se odbijaju: CamCraft nema čitač za njih. Desktop aplikacija ima redak **cadmpeg program** u **Settings > Tools and import** za pretvarač izvornih datoteka u STEP, ali se putem njega još ne pretvara nijedan izvorni format. U verziji za preglednik iste se datoteke odbijaju prije početka uvoza.

**Rješenje.** Ponovno izvezite model iz svog CAD programa kao STEP.

### `model exceeds the import limit`

**Značenje.** Model ima više faceta nego što uvoz može sadržavati.

**Rješenje.** Izvezite grublju mrežu ili STEP datoteku (ona se pri uvozu teselira do zadanog ograničenja).

### `imported mesh contains non-finite coordinates`

**Značenje.** Datoteka sadrži koordinatu koja nije broj, pa se modelu ne može vjerovati.

**Rješenje.** Popravite ili ponovno izvezite model u CAD programu.

### `the STEP file states no length unit`

**Značenje.** STEP datoteka u svojim kontekstima jedinica nema jedinicu duljine. CamCraft ne čita model u pretpostavljenoj jedinici jer pogrešna pretpostavka čini izradak 25.4 puta prevelikim ili premalim.

**Rješenje.** U desktop aplikaciji odaberite jedinicu u pitanju **Length unit** koje se prikazuje pri uvozu. Skripta ili MCP klijent ponovno uvozi datoteku s parametrom `units` postavljenim na `"mm"` ili `"in"`. Za držač alata ili napravu ponovno izvezite datoteku s navedenom jedinicom. CamCraft ne pamti odgovor: pri sljedećem uvozu datoteke, uključujući uvoz koji slijedi nakon promjene povezane datoteke, ponovno postavlja pitanje.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Značenje.** STEP datoteka deklarira više od jedne jedinice duljine i one se ne podudaraju. CamCraft odbija datoteku umjesto da nagađa mjerilo vašeg izratka.

**Rješenje.** Ponovno izvezite STEP datoteku s jednom jedinicom duljine. Datoteka u inčima koja stigne 25.4 puta premala ili prevelika izvezena je bez navedene jedinice: provjerite veličinu na stranici modela i ponovno izvezite u milimetrima.

### Mreža za obradu odbijena je ili se ponovno izrađuje

Mreža za obradu je površina koju čitaju provjere neželjenog zarezivanja alata u dio. Ako njezino izmjereno odstupanje od modela premašuje zadanu toleranciju, CamCraft je jedanput ponovno izrađuje s upola manjom tetivom, zadržava sve provjere prihvatljivosti i bilježi finiju tetivu u izvještaju o mreži. Odstupanje na spline i rotacijskim plohama mjeri se ortogonalnom projekcijom, a granica odstupanja obuhvaća površinu između točaka uzorkovanja, a ne samo same točke uzorkovanja. Mreža čija granica i dalje premašuje toleranciju odbija se, a poruka je imenuje. Ponovno izvezite model s jednostavnijim plohama ili prihvatite labaviju toleranciju samo ako je dio dopušta.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Značenje.** STEP model teseliran je grublje nego uz uobičajenu gornju granicu kako bi ostao unutar ograničenja broja faceta, i to piše na stranici modela.

**Rješenje.** Ako trebate strože provjere, povećajte **STEP facet budget** na stranici modela i ponovno uvezite. Ako je neka ploha dosegnula gornju granicu izračuna pri profinjavanju ili se zakrivljena ploha nije mogla izmjeriti, veće ograničenje broja faceta ne pomaže: ponovno izvezite model ili uvezite STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Značenje.** Sigurnosne provjere operacije trebaju finiji model od uvezenog, pa se izlaz iz postprocesora blokira umjesto da prođe neprocijenjen. Srodni oblik poruke završava s `imported too coarsely to verify; re-import with a larger STEP facet budget`. Dva druga oblika navode svoj uzrok: `imported too coarsely to verify because a face hit the refinement evaluation cap` i `imported too coarsely to verify because a curved face could not be measured`. Uzrok ostaje zabilježen uz model kroz izmjene, poništavanje i datoteku projekta.

**Rješenje.** Učinite ono što poruka kaže. Kod općeg oblika ponovno uvezite model s većim **STEP facet budget**, a zatim ponovno generirajte. Kod gornje granice izračuna ili neizmjerene zakrivljene plohe veće ograničenje broja faceta ne pomaže: ponovno izvezite model iz svog CAD programa ili uvezite STL, a zatim ponovno generirajte.

## Tokarenje

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Značenje.** Operaciji tokarenja dodijeljen je alat koji nije izmjenjiva rezna pločica za tokarenje. Istim tekstom počinju i poruke za Profile Rough (gruba obrada profila), Profile Finish (završna obrada profila), Chamfering (skošavanje), Taper Turning (tokarenje konusa) i Multi-Pass Turning (tokarenje u više prolaza).

**Rješenje.** Odaberite pločicu za tokarenje na kartici Geometry te operacije.

### `the part's axis of revolution is not the lathe spindle: ...`

**Značenje.** Dio je nagnut ili leži izvan središnje crte vretena, pa bi tokarenjem onako kako ga zapisuje postprocesor nastao konus ili ekscentar. Poruka navodi nagib i odmak.

**Rješenje.** Poravnajte os dijela sa svjetskom osi Z i premjestite nultočku obratka na vreteno, kako kaže poruka, a zatim ponovno generirajte.

### `a Plasma Profile operation cannot be posted through a lathe post` (također Probe)

**Značenje.** Postprocesor za tokarilicu vrti obradak brzinom vrtnje alata; operacija koja nije tokarska bila bi pogrešno zapisana. Poruka koja počinje s `a <kind> operation would be posted on the work spindle` isto je takvo odbijanje za operaciju glodanja.

**Rješenje.** Izvedite je kroz postprocesor za stroj kojem je namijenjena, obradite je pogonjenim alatima uz C-os ako ih stroj ima ili isključite operaciju.

## Plazma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Značenje.** Alat operacije nije plamenik.

**Rješenje.** Odaberite alat koji je plamenik; njegov je promjer širina reza.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Značenje.** Operacija plazme nema putanju alata, pa provjere redoslijeda rezova i širine reza nisu imale što procijeniti.

**Rješenje.** Odaberite operaciju, kliknite **Generate**, a zatim ponovno pokrenite postprocesor.

### `the 3D stock sim does not run for plasma`

**Značenje.** Nije riječ o pogrešci: izvještaj kaže da se plamenik procjenjuje prema pravilima za plazmu (redoslijed rezova, križanje rezova i slično), a ne 3D simulacijom pripremka.

**Rješenje.** Nije potrebno; ako pravila za plazmu odbiju program, postprocesor navodi problem.

## Prijavite problem ili zatražite novu značajku

Otvorite **Report an issue** na statusnoj traci, pokraj **Debug info**. Upišite kratak naslov, a zatim odaberite **Report a bug** ili **Request a feature**. CamCraft u vašem pregledniku otvara unaprijed ispunjenu prijavu (issue) na GitHubu. Naslov, dijagnostički podaci i oznaka za pogrešku ili poboljšanje već su ispunjeni. Dodajte što se dogodilo i korake kojima se to može ponoviti, a zatim pošaljite prijavu na GitHubu. Samo otvaranje preglednika ne šalje prijavu umjesto vas.

Isti gumb traži snimku zaslona cijelog prozora aplikacije i kopira je u međuspremnik. Zalijepite sliku u opis prijave na GitHubu. Statusni redak potvrđuje kopiranje ili javlja da snimka zaslona nije stigla. Najprije provjerite otvorene prijave kako biste izbjegli duplikat. Ako CamCraft ne može pročitati sliku prozora, statusni redak to javlja i ne ostaje na kopiranju. Cijeli tekstualni izvještaj ostaje sačuvan.

## Postavke veze za AI Chat

Otvorite **AI Chat** iz **View > Panels**. Odaberite **Provider** i **Model**. Desktop verzije podržavaju Anthropic, OpenAI (ChatGPT modele), Gemini i Ollama. Sve lokalne unaprijed zadane postavke ploče koriste Ollama. Ploča nema polje za krajnju točku. Za druga izvršna okruženja i vanjske agente pogledajte [vodič za AI](../../automate/ai/). Ključevi za usluge u oblaku uzimaju se najprije iz `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` ili `GEMINI_API_KEY`, a zatim iz spremišta ključeva operacijskog sustava. Upotrijebite **Set API key...** na ploči da biste spremili ključ u spremište ključeva operacijskog sustava; ključevi se ne spremaju u projekt ni u korisničke postavke.

Postavka **Offline only** (u **Settings > AI**) pamti se između pokretanja i dopušta samo lokalne (loopback) krajnje točke na ovom računalu. Isključite je da biste koristili pružatelja usluga u oblaku. Nelokalna krajnja točka s običnim HTTP-om odbija se. Ovo je kratka uputa o povezivanju; cijele korake postavljanja potražite u [vodiču za AI](../../automate/ai/).

## Još nije obuhvaćeno

Odbijanja za žičanu i potopnu elektroerozijsku obradu još nisu na ovoj stranici. Ako naiđete na poruku koje ovdje nema, [prijavite je](https://github.com/NeoTech/Camcraft/issues) zajedno s tekstom i, ako možete, datotekom projekta.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
