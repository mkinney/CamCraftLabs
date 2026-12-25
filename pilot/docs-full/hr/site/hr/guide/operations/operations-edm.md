+++
title = "Elektroerozija žicom i elektroerozija uranjanjem elektrode"
description = "Operacije Wire Contour, Sinker Burn i Sinker Side Burn: EDM stroj i režimi obrade koji su im potrebni, njihove postavke i zadane vrijednosti te odbijanja na koja ćete najvjerojatnije naići."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova je stranica referenca za EDM vrste na vrpci [operacija](@/guide/operations/_index.md): **Wire Contour**, jedinu vrstu u grupi **Wire EDM**, te **Sinker Burn** i **Sinker Side Burn** (s natpisom **Side Burn**), dvije vrste u grupi **Sinker EDM**. Za same kartice i za ono što se odabire klikom pogledajte tu stranicu; za općenito značenje odbijanja pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Duljine su u mm (u inčima u dokumentu s inčima); posmaci su u mm/min. Najprije dolaze vrste sa žicom; vrste s uronjenom elektrodom slijede od odjeljka [EDM s uronjenom elektrodom](#sinker-edm).

Plavo prikazuje gibanje operacije; iscrtkano narančasto prikazuje prilaz i povrat alata; sivo prikazuje obradak. Ove sheme nisu generirane NC putanje alata i nisu u mjerilu.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Elektroerozijska obrada žicom: stroj, žica i postprocesor

**Stroj za elektroerozijsku obradu žicom.** Wire Contour zahtijeva stezanje čija datoteka s opisom stroja deklarira vrstu `wire_edm`. Biblioteka sadrži **Sodick ALC400G**; navedeni su njegov hod i granica konusa. Uz njega se isporučuje i početni skup primjera: tri režima obrade, visine vodilica i automatsko uvlačenje žice (pogledajte **Režimi obrade** u nastavku). Primjeri omogućuju da se prva operacija Wire Contour generira i postprocesira. To nisu Sodickove vrijednosti: zamijenite ih prije rezanja. Za drugi stroj dodajte datoteku s njegovim vlastitim podacima (ključevi su opisani na stranici [Vrste strojeva](@/guide/check-and-post/machines.md)). Grupa **Wire EDM** na vrpci prikazuje se samo kada je takav stroj postavljen. Na bilo kojem drugom stroju operacija se odbija ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first" (operacija Wire Contour je posao za elektroerozijsku obradu žicom, a stroj u stezanju je druge vrste - najprije postavite stroj za obradu žicom)), a stroj za elektroerozijsku obradu žicom pak ne prihvaća nijednu drugu vrstu ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)" (stroj za obradu žicom izvodi samo operacije obrade žicom (Wire Contour))).

**Bez alata iz biblioteke.** Žica nije alat iz biblioteke alata: njezin promjer i međuelektrodni razmak dolaze iz EDM **režima obrade** stroja, koji je jedini izvor za oboje. Operacija koja navodi alat odbija se ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" (operacija Wire Contour ne koristi alat iz biblioteke - žica je dio EDM režima obrade stroja; ostavite polje alata prazno)).

**Režimi obrade.** Datoteka s opisom stroja navodi svoje režime obrade pod `edm.conditions`, svaki s `id` i, za rezanje žicom, s `gap` (po strani) i `wire_diameter`, preuzetima iz priručnika vašeg stroja. CamCraft čita samo ta dva broja; snaga i ispiranje ostaju na upravljačkoj jedinici, koja ih bira prema oznaci id režima obrade.

Datoteka za **Sodick ALC400G** sadrži tri primjera režima obrade za žicu od 0.25 mm: `C110` (gruba obrada, razmak 0.04 mm), `C120` (lagani završni prolaz, razmak 0.02 mm) i `C130` (završna obrada, razmak 0.01 mm). Svaki ima napomenu "EXAMPLE - not a Sodick figure" (primjer - nije Sodickova vrijednost). Datoteka navodi i primjer visina vodilica (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) te `edm.awt: true`, pa Sodickov postprocesor zapisuje T91 / T90. Da biste zamijenili primjere:

1. Kopirajte `sodick-alc400g.mch` i kopiji dajte vlastiti naziv modela.
2. U `edm.conditions` upišite po jedan redak za svaki režim obrade iz tablice svoje upravljačke jedinice: njegov C broj kao `id`, njegov međuelektrodni razmak po strani kao `gap` i njegovu žicu kao `wire_diameter`.
3. Izbrišite retke primjera kojih nema u vašoj tablici.
4. Postavite `edm.lower_guide_z` i `edm.upper_guide_z` na visine svojih vodilica. Postavite `edm.awt` na `false` ako vaš stroj nema automatski uvlakač žice.
5. Dodijelite kopiju stezanju. Operacija koja navodi uklonjeni id iz primjera odbija se, a poruka navodi tu operaciju po imenu.

**Postprocesiranje i provjere.** Ugrađeni postprocesori **Generic ISO Wire EDM** i **Sodick Wire EDM (Mark 21)** služe strojevima za erodiranje žicom. Korisnički postprocesor `.cps` može deklarirati `wireEdm = true`; njegov manifest i podrška za stroj provjeravaju se prije postprocesiranja. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md). Strojni EDM kodovi i režimi obrade moraju potjecati iz priručnika stvarne upravljačke jedinice. Program provjerava širinu reza žice, profil, točku uvlačenja žice, plan oslobađanja i navedene granice stroja. Simulate ne uklanja materijal pripremka za obradu žicom: o njoj prosuđuju provjere za žicu.

Sodick postprocesor podržava samo vertikalne 2-osne rezove. Konus, 4-osne profile, nepodržane pomake s adresama kuta i G41/G42 odmake iz H-registra na strani upravljačke jedinice odbija i pritom navodi naziv operacije. Verifikacija u programu CamCraft obuhvaća putanju alata središta žice koju je sam generirao, a ne odmak odabran zasebno na upravljačkoj jedinici. Odmaci za lagane završne prolaze žicom po istoj putanji alata nisu podržani. Kada stroj za erodiranje žicom u uređivaču stroja ima navedene postavke **Tank** (potopljeno ili nepotopljeno) i **Flushing** (visoko ili nisko), Sodick postprocesor ispisuje T94 / T89 i T84 / T85 nakon svakog uvlačenja žice, prije riječi režima obrade; ako nisu navedene, ne programiraju se, nego se postavljaju na upravljačkoj jedinici. Riječi za punjenje spremnika, pražnjenje, pumpu za ispiranje i pogon žice nikada se ne ispisuju. Sodick izlaz još nije provjeren na stvarnoj upravljačkoj jedinici.

<a id="wire-contour"></a>

## Kontura žicom

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Pogled odozgo na hod žice od početnog provrta za uvlačenje žice oko profila matrice.](../../../operation-paths.svg#WireContour)

**Namjena:** rezanje jednog profila kroz obradak vertikalnom ili nagnutom žicom. **Matrica** zadržava otvor (žica ide unutar profila, a jezgra ispada); **žig** zadržava dio (žica ide izvan profila). Rez počinje u početnom provrtu za uvlačenje žice, vodi ravno do putanje alata, jednom obilazi profil suprotno od smjera kazaljke na satu i vraća se van istim putem kojim je došao.

**Odabiri:** jedan zatvoreni profil za rezanje, na kartici Geometry. Bez odabira reže se prolazna silueta modela (kroz cijeli dio), koja tada mora biti jedna jedina kontura. Otvoreno odrezivanje koristi jedan otvoreni niz koji na oba kraja doseže rub pripremka te stranu **Left** ili **Right**. **Run-out clearance** određuje koliko su točka uvlačenja žice i točka izlaza udaljene izvan pripremka.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Strana | Die (matrica) - žica ide unutar profila; ili Punch (žig) - žica ide izvan profila |
| Geometry | Početni provrt zadan | isključeno |
| Geometry | X početnog provrta / Y početnog provrta | 0 / 0 pri prvom označavanju |
| Geometry | Oštri unutarnji kutovi na polumjeru žice | prema zadanim postavkama isključeno |
| Geometry | Kut konusa | 0 stupnjeva (vertikalno) |
| Geometry | 4-osno (gornji i donji profil) | isključeno |
| Visine | Vrh obratka | vrh modela |
| Visine | Dno obratka | dno modela |
| Prolazi | Režim obrade | (ništa nije odabrano) |

Nema kartice Lead in / Lead out ni kartice Feeds: prilaz je ravna linija od početnog provrta, a generator upravljačke jedinice određuje brzinu rezanja prema režimu obrade.

**Širina reza.** Putanja alata je središte žice: od profila je udaljena za polumjer žice + međuelektrodni razmak, na strani koju navedete. Strana se nikada ne pogađa iz geometrije. Napomene uz generiranu putanju alata navode stranu, odmak i njegova dva člana, širinu reza (dvostruki odmak) i početni provrt za uvlačenje žice.

**Kompenzacija.** Wire Contour ima način kompenzacije: computer, control ili wear. Uz kompenzaciju computer postprocesor ispisuje putanju alata središta žice. Uz kompenzaciju control postprocesor koji je podržava (Sodick LN2W postprocesor) ispisuje konturu izratka i prepušta upravljačkoj jedinici da primijeni odmak žice s G41 / G42. Pravila za žicu u svakom načinu i dalje prosuđuju putanju alata središta žice. Postprocesor koji ne može ispisati odmak za upravljačku jedinicu odbija ga i pritom ga imenuje.

**Doseg vodilica.** Dio čije je ishodište na dnu dijela postprocesira se kada je donja vodilica na Z0. Provjera dosega vodilica ne tumači pogrešku zaokruživanja brojeva s pomičnim zarezom kao razmak, a njezine poruke nikada ne ispisuju "-0.000".

**Početni provrt za uvlačenje žice.** Upišite njegove X i Y; ne odabire se u prozoru prikaza. Kod matrice to je provrt u jezgri, unutar profila; kod žiga to je provrt ili rub pripremka izvan profila. U oba slučaja mora biti udaljen od profila više nego što iznosi odmak reza.

**Visine.** Jedan prolaz kroz obradak. Profil se očitava na vrhu, a putanja alata programira se na donjoj ravnini; dno mora biti ispod vrha.

**Režim obrade.** Popis Condition nudi režime obrade koje navodi montirani stroj. Režim obrade koji stroj više ne navodi i dalje se prikazuje kao "... (not stated by the machine)" dok ne odaberete drugi.

**Prolazi i oslobađanje.** **Add skim** dodaje prolaz nakon reza grube obrade. Za svaki lagani završni prolaz žicom odaberite režim obrade, oznaku obrnutog smjera i redoslijed na popisu. Taj redoslijed mijenjajte gumbima za pomicanje i uklanjanje. Lagani završni prolazi žicom ne mogu se kombinirati s konusom, 4-osnom obradom, mostićima ni izgaranjem džepa. **Freed piece captured** znači da hvatač, magnet ili pridržavanje na stroju hvata oslobođeni komad. Druga je mogućnost **Hold with tabs**, za što su potrebni izričito zadani broj, širina, položaji na profilu i **Tab cut-off condition**. **Burn out the pocket (no core)** uklanja unutrašnjost prstenima s odmakom; **Wall clearance** mora iznositi najmanje koliko i odmak reza. Nepotpun plan oslobađanja odbija se.

**Closing overlap** (zatvoreni profili) produljuje rez preko njegova spoja za navedenu duljinu prije odmicanja alata, tako da na početku ne ostane trag. Lagani završni prolaz žicom ima isto preklapanje. Ono se odbija uz mostiće, na otvorenom nizu i uz negativnu duljinu. Kod otvorenog niza strana **Centre** reže prorez duž linije niza: rez spaljuje obje strane i nijedna se strana ne zadržava. Lagani završni prolazi žicom rade i na otvorenim nizovima. Svaki takav prolaz ponovno ulazi izvan materijala na početnom kraju niza. Lagani završni prolaz obrnutog smjera na otvorenom nizu odbija se i pritom se imenuje.

**Konus.** Pozitivan **Taper angle** širi profil prema dolje od gornje ravnine; negativan ga sužava. Stroj mora navesti najveći konus. Postavljanje konusa različitog od nule odbija se pri Apply ako `edm.max_taper_deg` nedostaje, ako ga kut premašuje ili ako U/V stroj nema ravnine vodilica. U/V strojevi koriste geometriju svojih vodilica. Upravljačke jedinice s adresama kuta umjesto toga trebaju izričito zadan smjer pozitivnog kuta i pravilo za kutove u `edm.taper_angle` te kodove za konus. CamCraft modelira pravila za kutove `mitre` i `cone`. Konusni prilaz koji naiđe na kut odbija se; pomaknite početni provrt za uvlačenje žice. Upravljačka jedinica s adresama kuta ne može rezati različit gornji i donji profil.

**4-osni profili.** Odaberite jedan gornji profil na gornjoj ravnini i jedan donji profil na donjoj ravnini. Odaberite uparivanje po duljini luka ili **By sync points** i postavite **Twist tolerance**. Parovi sinkronizacijskih točaka mogu se upisati ili prikupiti s **Pick sync points in the viewport**: kliknite jednu vršnu točku (vertex) na gornjem profilu, a zatim jednu vršnu točku na donjem profilu. **Apply** sprema parove. Lepeza može jednu krajnju točku držati mirnom dok druga prolazi kroz raspon. Prekrižen redoslijed parova, jednake izvodnice i dvosmislen puni okret u jednoj krajnjoj točki odbijaju se. Odvojeni otvoreni nizovi ne spajaju se u profil; odaberite plohu ili jedan zatvoreni lanac bridova.

Ondje gdje se dva profila uvijaju jedan u odnosu na drugi, ravna žica ne može ležati u površini između njih: odmaknuta je od nje najviše za toleranciju uvijanja. **Stand off** određuje gdje. **Only where the surface twists** (zadano) reže svaki ravni odsječak na mjeru, a žicu odmiče samo na uvijanju. **The same all round** odmiče svaki odsječak onoliko koliko treba najnepovoljnijemu. Uvijanje koje zahtijeva više od tolerancije odbija se na mjestu na kojem se nalazi.

**Verify tolerance.** Provjera prije postprocesiranja očitava fasete modela. Fasete modela dobivenog provlačenjem kroz presjeke strše izvan njegove stvarne površine najviše za toleranciju tetive s kojom je model fasetiran, pa se ispravan 4-osni rez može očitati kao neželjeno zarezivanje alata u dio od nekoliko mikrona. Navedite tu toleranciju kao **Verify tolerance** reza: provjera tada dopušta da rez zađe u fasete za toliko i ne više, a izvještaj navodi najdublje očitanje koje je propustila. 0 (zadano) provjerava fasete takve kakve jesu. Neželjeno zarezivanje uvijek se odbija uz navođenje najdubljeg očitanja na bilo kojoj visini, tako da možete vidjeti objašnjava li ga tolerancija modela. Vrijednost mora biti manja od odmaka reza i iznositi najviše 0.25 mm.

Rez za koji je zadan **Taper angle** prosuđuje se prema tetivnoj toleranciji koju jamči sama funkcija za uvoz modela, 0.005 mm. Model uvezen sa smanjenom vjernošću nikada ne proširuje tu toleranciju: grub model čini provjeru strožom, a ne blažom. Model čiju točnost CamCraft ne poznaje (projekt spremljen prije nego što je CamCraft počeo bilježiti vjernost mreže) odbija se porukom koja imenuje model; ponovno ga uvezite kako bi provjera imala poznatu točnost.

**Unutarnji kutovi.** Na kartici **Geometry** opcija **Sharp inside corners at the wire radius** prema zadanim je postavkama isključena: kut, utor ili suženje koje rez ne može dosegnuti odbija se. Uključite je samo kada je prihvatljiv kutni radijus koji ostavlja sama žica. Putanja alata u oštrom unutarnjem kutu zadržava polumjer žice + međuelektrodni razmak, a njezine napomene navode najveći neizrezani ostatak i njegovo mjesto. Na primjer, žica od 0.25 mm s međuelektrodnim razmakom od 0.02 mm ostavlja kutni radijus od 0.145 mm. To dopuštenje prihvaća oštre kutove od 60 stupnjeva ili više; ne prihvaća proizvoljno uske utore ni šiljaste kutove. Odbijanje s porukom "even with sharp inside corners stated" znači da ostatak premašuje taj polumjer žice + razmak. Otvorite kut na najmanje 60 stupnjeva, napravite na njemu zaobljenje u modelu ili odaberite režim obrade s tanjom žicom.

Napomena navodi i uske zareze: plitki zarez ili utor uži od dvostrukog zbroja polumjera žice i razmaka ostaje neizrezan, i napomena to navodi uz tu širinu. Uz lagane završne prolaze žicom napomena navodi što ostaje nakon posljednjeg prolaza, jer nijedan prolaz ne ide bliže profilu od posljednjeg; završava s "(after the last pass, skim N)" i zamjenjuje napomenu prolaza grube obrade.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Montirajte **AGIECUT Classic 2S (template)** i konfigurirajte ga za instalirani stroj. U postavkama **EDM** stroja dodajte režim obrade za grubu obradu `AGIE_QN2` za čelik za hladni rad (materijal 0001) i žicu Berco Cut 0.25 mm. Postavite razmak za pregled na 0.005 mm. Upotrijebite pravokutni pripremak unutar raspona XY od 350 × 250 mm, s prvim, nezakrenutim ishodištem obratka na gornjoj plohi pripremka. Razmak za pregled određuje položaj žice u CamCraftu. Upravljačka jedinica primjenjuje vlastitu tehnologiju za odmak nazivne konture.

Generirajte vertikalni **Wire Contour** i u **Post** odaberite **Agie Wire EDM (AgieVision)**. Odaberite **One program** i novu mapu posla. Postavite **Separation cut length (mm)** na 1.0 za zatvorene rezove, a na 0 za otvoreni odrez. Posao se otvara s nula koraka erozije. Njegove datoteke ISO, SBR i SBL držite zajedno. Pregledajte važeću kvalitetu i na upravljačkoj jedinici dodijelite odgovarajuću tehnologiju TECCUT. Prije rezanja u FORMALCHECK i GRAFICHECK provjerite stvarnu nultočku obratka, hod i odmake. Kod zatvorenih rezova provjerite odvajanje i podupiranje svakog oslobođenog komada.

### Debljina pripremka i odmaci za QN2

Za modelirani žig QN2 prihvaća izmjerene debljine pripremka navedene u nastavku. Matrica, ravni odrez, skupina od dva žiga i DXF žig s lukovima zahtijevaju pripremak od 20 mm. Kote u tablici su u milimetrima.

| Debljina pripremka | Gruba obrada | Doradni prolaz 1 | Doradni prolaz 2 | Doradni prolaz 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft pri provjeri kutova primjenjuje izmjereni odmak grube obrade za odabranu debljinu. Potreban slobodan prostor uz ravnu plohu uključuje polumjer žice i pri tim se debljinama zaokružuje naviše na 0.4 mm. Oštri vanjski kutovi mogu zahtijevati više prostora. Postprocesor odbija debljine kojih nema u tablici.

### Modelirani žig s unutarnjim kutovima

Upotrijebite jedno zatvoreno, vertikalno tijelo s ravnim krajevima u ravninama pripremka. Odaberite cijeli žig i postavite **Side** na **Punch**. Potvrdite **Freed piece captured**. Cijeli provrt od 2 mm za uvlačenje žice smjestite u otpadni materijal unutar pripremka. Okomita ulazna putanja treba najmanje 3 mm od provrta i najmanje 3 mm ravne plohe sa svake strane ulaza.

Zarez usmjeren prema unutra može proći ako odmak grube obrade doseže svaki nazivni kut unutar 0.002 mm. CamCraft također provjerava može li svaki segment primiti svoje spojeve u kutovima i prolazi li žica na cijelom svom putu bez dodira s nesusjednim plohama. Odbija zarez koji je preuzak ili žig bez slobodne ulazne putanje s vanjske plohe.

### Konveksni prolazni otvor

Na kartici **Geometry** odaberite cijeli gornji rub jednog konveksnog prolaznog otvora u vertikalnoj ploči od 20 mm i postavite **Side** na **Die**. Potvrdite **Freed piece captured** kada stezanje drži izrezani otpadni komad. CamCraft provjerava odabrani rub u odnosu na otvor po cijeloj visini i odbija slijepo dno, nepotpun rub ili vanjski rub ploče.

Cijeli provrt od 2 mm za uvlačenje žice smjestite unutar otvora. Ulazna putanja mora iz unutrašnjosti otvora doći do ravne stijenke i ne smije dodirivati ostale stijenke. CamCraft provjerava preostalu ploču i doseg u kutovima s odmakom grube obrade od 0.245 mm. Kut s međusobno okomitim stranicama ne prolazi provjeru dosega. Posao navodi stranu matrice, pa upravljačka jedinica primjenjuje odmak prema unutrašnjosti otvora.

### Ravni otvoreni odrez

Na kartici **Geometry** odaberite jedan ravni brid, paralelan s osi X ili Y, na tijelu pune visine koje ostaje, takav da doseže suprotne plohe pripremka od 20 mm. Odaberite **Left** ili **Right** kako bi rez bio na strani otpada i poništite oznaku **Start hole stated**. Postavite **Run-out clearance** na najviše 3.6 mm.

Na kartici **Passes** potvrdite **Both pieces clamped through all passes** i **Stock centered in installed XY travel**. Postprocesor produljuje rez za 4 mm izvan materijala na svakom kraju i postavlja odvojene točke ulaza i izlaza 3 mm prema strani otpada. Provjerava kutove pripremka i hod uz odmak grube obrade i polumjer žice. Stezanje bilježi odabranu stranu i dvije krajnje točke izvan materijala, s nultim odvajanjem.

### Dva žiga u jednom poslu

Upotrijebite dvije operacije **Wire Contour** na istom pripremku od 20 mm i istom stezanju. Za svaku operaciju odaberite drugi cijeli žig. Upotrijebite istu žicu i isti režim obrade QN2. Za svaki žig navedite provrt za uvlačenje žice i potvrdite prihvat komada. Područja rezanja moraju imati jasan razmak po osi X ili Y. Svako područje obuhvaća žig, njegov provrt i ulaznu putanju, najudaljeniji kut grube obrade i polumjer žice. CamCraft odbija cijeli posao ako se područja ne mogu razdvojiti ni po jednoj osi.

Upotrijebite naziv posla od najviše sedam velikih slova ili znamenki koji počinje slovom. Posao ima dva ISO objekta, jedan SBR i jedan SBL. Na upravljačkoj jedinici dodijelite tehnologiju i provjerite redoslijed oslobađanja za svaki pojedini rad (work).

### DXF žig u obliku kruga ili trkaće staze

Uvezite DXF, postavite ga na gornju plohu pripremka i na kartici **Geometry** odaberite jedan zatvoreni lanac za vertikalni **Punch** s prihvaćenim komadom. Upotrijebite pripremak od 20 mm i QN2. Krug treba polumjer od 6 do 15 mm i vodoravnu ili okomitu radijalnu ulaznu putanju. Oblik trkaće staze treba dva jednaka tangentna polukruga i dvije ravne stranice paralelne s osi X ili Y, svaku duljine najmanje 6 mm. Provrt postavite najmanje 3 mm od profila, a u oblik trkaće staze uđite kroz ravnu stranicu s najmanje 3 mm ravne stijenke sa svake strane ulaza.

Postprocesor zahtijeva da središta, polumjeri i krajnje točke leže na ISO mreži s pet decimala. Provjerava da rez grube obrade ne zahvaća ostatak crteža i da ostaje unutar pripremka. Pregled prikazuje poligon oko lukova. AgieVision ISO objekt zapisuje nazivne lukove `G03` suprotno od smjera kazaljke na satu, s inkrementalnim središtima `I` i `J`.

### Zatražite CCB035 za jedan žig

Za jedan zatvoreni poligonalni žig na čeliku od 20 mm sa žicom Berco Cut 0.25 mm dodajte režim obrade za grubu obradu `AGIE_BERCO_RA035` s istim razmakom za pregled od 0.005 mm i odaberite ga na kartici **Passes**. Posao zahtijeva **CCB035** s Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm i uključenom opcijom brzine. Otvara se s nula koraka erozije. Druge debljine, otvori matrice, otvoreni odrezi, skupine žigova i DXF žigovi s lukovima odbijaju se s ovim režimom obrade.

Prije dodjele tehnologije provjerite prikazuje li TECCUT `TYPE:VS` i je li unaprijed odabrano `estbca25nsn060b035020`. Provjerite pet odmaka prema redoslijedu: 0.234, 0.189, 0.154, 0.139 i 0.129 mm. CamCraft upotrebljava prvi odmak za svoje provjere zračnosti pri gruboj obradi. Stanite ako se tehnologija ili odmaci razlikuju. Ra 0.35 µm zatražena je kvaliteta površine.

### Zatražite Cobra Cut D 0.25 mm za jedan žig od 40 mm

Za jedan zatvoreni poligonalni žig na čeliku od 40 mm sa žicom Cobra Cut D 0.25 mm dodajte režim obrade za grubu obradu `AGIE_COBRA_RA030` (kvaliteta **CCD030**, Ra 0.30 µm, 4 prolaza) ili `AGIE_COBRA_RA070` (kvaliteta **CCD070**, Ra 0.70 µm, 3 prolaza) s istim razmakom za pregled od 0.005 mm. I komad (piece) i rad (work) zadaju žicu Cobra. Provjerite odmake prema redoslijedu: 0.250, 0.170, 0.145 i 0.135 mm za CCD030; 0.245, 0.165 i 0.140 mm za CCD070. Druge debljine, otvori matrice, otvoreni odrezi, skupine žigova i DXF žigovi s lukovima odbijaju se s ovim režimima obrade.

### Nazivna provjera za Classic Cut 2S

Upotrijebite **Setup → Post → Agie nominal inspection** za izradu provjernog stezanja iz jednog zatvorenog DXF otvora. Upotrijebite referentni pripremak od 10 mm s nultočkom obratka po osi Z na njegovoj gornjoj plohi i alat žicu od 0.25 mm. Zadajte središte provrta od 3 mm za uvlačenje žice koji cijeli stane unutar otvora. Odaberite spremljenu operaciju i upotrijebite **Export Agie inspection setup**.

Izvoz za AgieVision sadrži nazivnu geometriju i nula radnih koraka. Upotrijebite ga za provjeru geometrije na upravljačkoj jedinici. Pogledajte [postupak izvoza za provjeru](@/guide/automate/mcp.md#agie-nominal-inspection) za naredbe CLI i MCP te za poruke provjere upravljačke jedinice.

## Odbijanja operacije Wire Contour

Pri naredbi **Apply** ili pri stvaranju, u vezi s režimom obrade:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (operacija Wire Contour treba stroj za erodiranje žicom montiran na svom stezanju; režimi obrade EDM stroja navode promjer žice i radni razmak);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (operacija Wire Contour ne navodi režim obrade EDM; odaberite jedan od režima obrade stroja) - odaberite ga na kartici Passes; "it states none - add edm.conditions to the machine file" znači da datoteka s opisom stroja ne navodi nijedan;
- "machine ... states no EDM condition \"...\" (it states ...)" (stroj ne navodi taj režim obrade EDM) - tog ID-a nema u datoteci s opisom stroja;
- "machine ...: EDM condition \"...\" states no gap" (ili "no wire_diameter") - dodajte broj koji nedostaje u taj režim obrade.

Pri naredbi **Generate**, u vezi s geometrijom i početnim provrtom (svaka poruka počinje s "wire contour:"):

- "no profile to cut" (nema profila za rezanje);
- Otvoreni profil sa stranom Die ili Punch: za podržani otvoreni rez upotrijebite Left ili Right. Više zatvorenih profila zahtijeva zasebne operacije i zasebne početke.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profil presijeca sam sebe; putanja alata, to jest žice, ne može presijecati vlastiti rez);
- Profil bez površine ili suženje, utor ili unutarnji kut uži nego što širina reza dopušta: ispravite profil ili upotrijebite režim obrade s tanjom žicom.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (početni provrt nije naveden: zatvoreni profil reže se iz točke uvlačenja žice, a žica se ne može uvući kroz puni materijal) - označite **Start hole stated** i unesite X i Y;
- Početni provrt na putanji alata ili unutar njezina odmaka za širinu reza: pomaknite provrt dalje od profila. Kod matrice žica se uvlači unutar otpadne jezgre; kod žiga se uvlači izvan dijela koji se zadržava.
- "the workpiece's bottom (...) does not stand below its top (...)" (dno obratka nije ispod njegova vrha).

Poruku koja navodi neko mjesto možete kliknuti kako bi se to mjesto prikazalo u kadru. Za ostale poruke pogledajte [Rješavanje problema](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Potopno erodiranje

Potopna elektroerozija (die-sink EDM) erodira kalupnu šupljinu tako da oblikovanu elektrodu posmiče prema dolje po Z u obradak; ploha elektrode preslikava se u dio, uvećana za međuelektrodni razmak. CamCraft ima dvije vrste operacija potopne erozije: **Sinker Burn**, poniranje do dubine (uz neobavezno orbitiranje na dnu), i **Sinker Side Burn**, isto poniranje nakon kojeg slijedi jedan bočni pomak koji potiskuje jednu stijenku prema van.

**Stroj za potopnu elektroeroziju.** Obje vrste trebaju stezanje čija datoteka s opisom stroja deklarira vrstu `sinker_edm`, a ta datoteka mora navoditi os Z ("Z axis: required for a sinker EDM machine"). Ne isporučuje se nijedna datoteka stroja za potopnu eroziju. Grupa **Sinker EDM** na vrpci prikazuje se samo kada je takav stroj postavljen. Na bilo kojem drugom stroju operacija se odbija ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), a stroj za potopnu eroziju ne prihvaća glodanje, tokarenje, rezanje plazmom ni obradu žicom.

**Elektroda je alat iz biblioteke.** Za razliku od žice, elektroda je alat vrste **Sinker electrode** u biblioteci alata. Njezina ploha može biti pravokutni blok oštrih kutova ili zatvorena kontura izvučena po Z. MCP naredba `electrode_from_faces` izvodi elektrodu iz ploha kalupne šupljine, uključujući zaobljene džepove, L-oblike i zakrenute pravokutnike. Pomoću `list_features` prepoznajte vodoravno dno i svaku ravnu okomitu stijenku. Navedite te odabire, `undersize` ili id za `condition` stroja (ne oboje), vrijednost `stub` držača alata i odmak `pickup`. Neobavezni radijus `orbit` također smanjuje konturu elektrode. Provjera erodiranja primjenjuje međuelektrodni razmak režima obrade na izvedenu plohu. Na stranici alata:

| Polje alata | Značenje |
|---|---|
| Dimenzija elektrode po X | dimenzija erodirajuće plohe po X |
| Dimenzija elektrode po Y | dimenzija erodirajuće plohe po Y |
| Duljina rezne oštrice | duljina elektrode ispod držača alata: najveća dubina do koje može erodirati a da se držač alata ne ukopa |
| Duljina drške | odmak prihvata, od gornje plohe elektrode prema gore do točke prihvata od koje ga upravljačka jedinica mjeri |

Kod elektrode zadane tijelom X i Y su krajnje mjere konture. Projekt i biblioteka alata čuvaju tu konturu; promjena dimenzije bez odgovarajuće konture odbija se. Pretpregled alata ostaje pravokutan, pa ne prikazuje stvarni presjek tijela.

Elektroda ne vrti vreteno, pa je njezin rpm 0 i nema kutni radijus. Alat se odbija kada navodi drukčije:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (elektroda za potopnu eroziju ne vrti vreteno i njezin rpm mora biti nula);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (elektroda za potopnu eroziju navodi dimenziju po Y u svojoj širini; njezin promjer je dimenzija po X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (ploha elektrode za potopnu eroziju ima oštre kutove; kutni radijus se ne modelira).

Operacija potopne erozije prihvaća samo elektrodu za potopnu eroziju, a nijedna druga vrsta operacije je ne prihvaća: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" ili "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode".

**Režimi obrade.** Datoteka s opisom stroja navodi svoje režime obrade pod `edm.conditions`, kao i za erodiranje žicom. Režim obrade za potopnu eroziju navodi `gap` (međuelektrodni razmak po strani, veći od 0 i najviše 0.5 mm) i može navoditi `undersize` (podmjeru elektrode po strani koju zahtijeva, najviše 1 mm, ne manju od razmaka); nikada ne navodi `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Erodiranje čita samo razmak: vrh elektrode zaustavlja se toliko iznad dna erodiranja.

**Orbitiranje.** Sinker Burn može orbitirati na dnu. Datoteka s opisom stroja navodi pod `edm.orbits` koje uzorke nudi njegova upravljačka jedinica (za svaki `kind` - `circular`, `vector` ili `planetary` - i vlastiti `word` upravljačke jedinice za njega) te najveći dopušteni radijus orbitiranja, `edm.max_orbit_radius`. Ništa od toga se ne pretpostavlja: stroj koji ne navodi nijedno orbitiranje ne prihvaća nijedno, a ni stroj koji ne navodi najveći radijus ne prihvaća nijedno.

**Postprocesiranje.** Postprocesor "Sinker EDM (ISO)" namijenjen je stroju za potopnu eroziju i jedini je takav: svaki drugi postprocesor zaustavlja se uz "... does not serve ..., a sinker EDM machine". On sam zapisuje naredbe gibanja, a svaki EDM kod uzima iz `edm.codes` u datoteci stroja - riječ za jedinice (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, neobavezno `{f}`) i `end`. Ako stroj ne navodi neki kod, postprocesor se zaustavlja i imenuje taj kod. Zapisuje ravni Sinker Burn i bočne posmake poravnate s osi za Sinker Side Burn. Bočni posmak mora zadržati stalan Z i pozitivnu brzinu posmaka. Stroj mora imati `edm.codes.side` s `{x}`, `{y}`, `{z}` i `{f}`. Bočni pomak manji od rezolucije programa odbija se. Režim obrade koji `edm.conditions` stroja ne navodi i orbitiranje odbijaju se uz poruku koja ih imenuje. Nije isprobano na stvarnoj upravljačkoj jedinici stroja za elektroeroziju.

**Provjera.** Ocjena programa pri svakom pomaku reže pripremak plohom elektrode uvećanom za međuelektrodni razmak. Elektroda zadana tijelom koristi svoju stvarnu konturu; pravokutna elektroda koristi svoj kvadar. Prikaz pripremka još ne crta elektrodu za potopnu eroziju i to javlja: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn".

## Sinker Burn

<!-- catalog:examples:start -->
**Primjeri**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Bočni pogled na elektrodu koja ponire u kalupnu šupljinu i povlači se.](../../../operation-paths.svg#SinkerBurn)

**Namjena:** erodiranje kalupne šupljine u obliku plohe elektrode, ravno prema dolje po Z. Elektroda se brzim hodom pomiče do ravnine prilaza iznad točke erodiranja, posmičnom brzinom spušta se do dubine erodiranja (vrh joj je za međuelektrodni razmak iznad dna erodiranja), po potrebi ondje orbitira kako bi proširila šupljinu u stranu i brzim se hodom vraća gore. Odaberite je za slijepu kalupnu šupljinu, rebro ili detalj koji alat za glodanje ne može dosegnuti; jedna operacija je jedno poniranje u jednoj točki.

**Odabiri:** točka erodiranja upisuje se kao X i Y; to je središte plohe elektrode. Orbitiranje ima i neobavezne retke **Orbit start stated** i **Orbit exit stated** s upisanim koordinatama X i Y. Sinker Side Burn ima retke **Side move start stated** i **Side move exit stated**. To su upisane točke, a ne odabiri u prozoru prikaza. Ravno poniranje bez orbitiranja ne prima početne ni izlazne točke.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Erodiranje na X / Erodiranje na Y | 0 / 0 |
| Geometry | EDM režim obrade | (prazno) - upišite id režima obrade stroja |
| Visine | Ravnina prilaza | sigurnosna ravnina iz prijedloga operacije |
| Visine | Vrh obratka | vrh modela |
| Visine | Baza dna kalupne šupljine | dno modela |
| Prolazi | Dubina od | Vrh obratka (dubina prema dolje); ili Dno kalupne šupljine (odstojanje prema gore); ili Vrh elektrode (prema dolje od prilaza) |
| Prolazi | Dubina | 5 mm |
| Prolazi | Orbitiranje | Bez (samo poniranje); ili Kružno, Vektorsko, Planetarno |
| Prolazi | Radijus orbitiranja | 0.1 mm pri prvom odabiru uzorka |
| Prolazi | Vektori (samo Vektorsko) | 4, od 1 do 72 |
| Prolazi | Okretaji (samo Planetarno) | 1, od 1 do 20 |
| Posmaci | Servo posmak | 50 mm/min |

Nema kartice Lead in / Lead out (prilaz / odmicanje alata): elektroda ulazi ravno prema dolje.

**Dubina.** Dubina se očitava od baze koju odaberete: prema dolje od vrha obratka, prema gore od baze dna kalupne šupljine (iznad nje ostaje odstojanje; 0 erodira točno do nje) ili prema dolje od ravnine prilaza. Što god odaberete, dno erodiranja ne smije prijeći bazu dna kalupne šupljine ni najnižu točku modela i mora biti ispod vrha obratka.

**Orbitiranje.** Kružno orbitiranje jednom obiđe kružnicu radijusa orbitiranja na dnu erodiranja; vektorsko orbitiranje ide van i natrag po zadanom broju ravnomjerno raspoređenih smjerova; planetarno orbitiranje širi se u spirali kroz zadani broj okretaja, a zatim obiđe kružnicu. Svako se prije povrata alata vraća u središte. Uzorak mora biti jedan od onih koje stroj navodi, a radijus unutar njegova najvećeg dopuštenog.

Napomene generirane putanje alata navode dubinu i bazu, dno erodiranja i Z vrha elektrode, međuelektrodni razmak i bazu dna kalupne šupljine te uzorak, radijus i broj pomaka orbitiranja.

**Dimenzioniranje za grubu i završnu obradu.** **Electrode pass** odabire Single electrode (jedna elektroda), Rough (gruba obrada, podmjerna) ili Finish (završna obrada, na mjeru). Rough i Finish navode i **Finished cavity X/Y**. Podmjera iz režima obrade određuje dimenziju elektrode. Provjera dimenzija uključuje dvostruki zbroj međuelektrodnog razmaka i XY radijusa orbitiranja. Gruba obrada mora ostati unutar gotove kalupne šupljine; završna obrada mora dosegnuti njezinu mjeru. Odstojanje vrha od dna jednako je podmjeri umanjenoj za radijus orbitiranja. Vektorsko orbitiranje za završnu obradu treba broj smjerova djeljiv s četiri kako bi doseglo sve četiri stijenke. Orbitiranje koje erodira previše ili kod završne obrade ne dosegne mjeru odbija se.

**Slojevi i trošenje.** **Layer step** može podijeliti uranjanje u slojeve. **Measured wear** i **Measured over** navode duljinu izgubljenu na erodiranoj dubini. Obje se vrijednosti moraju zadati zajedno. Izmjereno trošenje ima prednost pred stopom trošenja iz režima obrade; bez ijednog od toga erodiranje nije kompenzirano. Bilješke putanje alata navode stopu, korak sloja, najdublji zadani položaj vrha i preostalu duljinu elektrode. Uz kompenzaciju i dalje vrijede provjere dna i duljine elektrode.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Primjeri**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Bočni pogled na elektrodu koja uranja, pomiče se prema jednoj stijenci i vraća se.](../../../operation-paths.svg#SinkerSideBurn)

**Namjena:** pomicanje jedne stijenke erodirane kalupne šupljine prema van za mali iznos, nakon uranjanja. Elektroda uranja kao kod operacije Sinker Burn, zatim se posmakom pomiče bočno po jednoj osi za iznos koji zadate, vraća se u središte i brzim hodom ide gore. Odaberite ovu operaciju za završnu obradu ili dovođenje na mjeru jedne strane kalupne šupljine elektrodom izrađenom s podmjerom; za ravnomjerno povećanje na svim stranama umjesto toga upotrijebite Sinker Burn s orbitiranjem.

Kartice Geometry, Heights i Feeds te **Depth from** i **Depth** na kartici Passes iste su kao kod operacije Sinker Burn, s istim zadanim vrijednostima. Umjesto orbitiranja, kartica Passes ima:

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Stijenka koja se erodira | Stijenka +X; ili stijenka -X, stijenka +Y, stijenka -Y |
| Prolazi | Pomak stijenke | 0.1 mm |
| Prolazi | Podmjera elektrode | 0.2 mm (po strani) |

**Dopušteni pomak.** Elektroda je na svakoj strani manja od gotove kalupne šupljine za iznos svoje podmjere; međuelektrodni razmak već zauzima dio toga. Zato se stijenka smije pomaknuti najviše za podmjeru umanjenu za međuelektrodni razmak iz režima obrade. Veći bi pomak erodirao u izradak i odbija se uz poruku koja ga imenuje, nikad se ne skraćuje umjesto vas. Početni brojevi samo su nacrt koji treba urediti, a ne vrijednosti za vaš stroj.

Bilješke generirane putanje alata navode pomak i njegovu stijenku, Z erodiranja i Z vrha, podmjeru, međuelektrodni razmak i preostali dopušteni pomak.

Side Burn nudi i **Layer step**, **Measured wear** i **Measured over**. Primjenjuje se samo izmjereno aksijalno trošenje; sama stopa trošenja iz režima obrade ne kompenzira bočno erodiranje. Bočni pomak i povratak izvode se na posljednjem kompenziranom položaju vrha. Bočno trošenje ne produljuje bočni pomak.

## Odbijanja kod operacija Sinker

Pri pritisku na **Apply** ili pri stvaranju, za brojeve bočnog erodiranja (svaka poruka počinje s "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (bočni iznos ... ne pomiče nijednu stijenku - zadajte pozitivan, konačan iznos);
- "an electrode undersize of ... per side is not a finite, non-negative number" (podmjera elektrode od ... po strani nije konačan, nenegativan broj);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (bočni pomak od ... prema ... erodira u izradak - premašuje podmjeru elektrode ... po strani);
- kad je režim obrade imenovan, i odbijanja zbog režima obrade i dopuštenog pomaka navedena niže pod Generate.

Pri pritisku na **Generate**, o stroju i režimu obrade (u porukama bočnog erodiranja stoji "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (Sinker Burn erodira na uronskom EDM stroju; stroj u stezanju je ...);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn ne imenuje nijedan EDM režim obrade - imenujte jedan od režima stroja ...; njegov radni razmak određuje položaj elektrode) - upišite ga na kartici Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (stroj ... nema EDM odjeljak, pa nema ni režima obrade "...") - dodajte odjeljak `edm` s `conditions` u datoteku s opisom stroja;
- "machine ... states no EDM condition \"...\"" (stroj ... ne navodi EDM režim obrade "...") - taj ID nije u datoteci s opisom stroja;
- "machine ...: EDM condition \"...\" states no gap" (stroj ...: EDM režim obrade "..." ne navodi razmak) - dodajte razmak tom režimu obrade.

O orbitiranju (samo Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (stroj ... pod edm.orbits ne navodi orbitiranje ... - erodirajte bez orbitiranja ili odaberite uzorak koji stroj nudi);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (stroj ... ne navodi najveći polumjer orbitiranja - orbitiranje ... ne može se prema njemu provjeriti);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (polumjer orbitiranja ... premašuje najveći polumjer orbitiranja stroja ...);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (orbitiranje ... polumjera ... ne pomiče ništa - zadajte pozitivan polumjer).

O dubini i elektrodi (svaka poruka počinje s "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (dubina ... od ... ne erodira ništa - zadajte pozitivnu dubinu);
- "the servo feed ... must be positive" (servo posmak ... mora biti pozitivan);
- "the cavity floor datum (...) stands above the work top (...)" (baza dna kalupne šupljine nalazi se iznad vrha obratka);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (dubina ... od ... doseže Z ..., dalje od baze dna kalupne šupljine na Z ...) - erodirajte pliće ili spustite bazu ako je kalupna šupljina doista dublja;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (dubina ... od ... doseže Z ..., dalje od dna modela na Z ...);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (dno erodiranja Z ... ne ulazi u obradak; njegov je vrh Z ...);
- "the approach plane Z ... must stand above the work top Z ..." (ravnina prilaza Z ... mora biti iznad vrha obratka Z ...) - podignite ravninu prilaza na kartici Heights;
- Međuelektrodni razmak velik koliko i dubina erodiranja: erodirajte dublje ili odaberite manji razmak kako bi elektroda ušla u obradak.
- Erodiranje dublje od duljine elektrode: upotrijebite dulju elektrodu ili erodirajte pliće kako bi držač alata ostao iznad obratka.

O dopuštenom pomaku bočnog erodiranja (svaka poruka počinje s "sinker side burn:"):

- Razmak veći od podmjere elektrode: odaberite režim obrade čiji razmak stane unutar podmjere.
- Pomak veći od podmjere umanjene za razmak: manje pomaknite stijenku ili upotrijebite elektrodu s većom podmjerom.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (Sinker Side Burn pomiče se po jednoj osi - ne prihvaća orbitiranje; za orbitiranje upotrijebite Sinker Burn).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
