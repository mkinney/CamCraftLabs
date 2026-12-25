+++
title = "Žičana i potopna erozija"
description = "Operacije Wire Contour, Sinker Burn i Sinker Side Burn: EDM mašina i skupovi parametara koji su im potrebni, njihove postavke i zadane vrijednosti, te odbijanja na koja ćete najvjerovatnije naići."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica je referenca za EDM vrste na traci [operacija](@/guide/operations/_index.md): **Wire Contour**, jedinu vrstu u grupi **Wire EDM**, te **Sinker Burn** i **Sinker Side Burn** (s natpisom **Side Burn**), dvije vrste u grupi **Sinker EDM**. Za same kartice i šta se odabire klikom pogledajte tu stranicu; za to šta odbijanje općenito znači pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Dužine su u mm (u inčima u dokumentu s inčima); posmaci su u mm/min. Prvo su opisane žičane vrste; vrste s elektrodom slijede od odjeljka [Sinker EDM](#sinker-edm).

Plava prikazuje hod operacije; isprekidana narandžasta prikazuje prilaz i odmicanje alata; siva prikazuje obradak. Ove sheme nisu generisane NC putanje i nisu u mjerilu.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Žičana erozija: mašina, žica i postprocesor

**Mašina za žičanu eroziju.** Wire Contour zahtijeva postavku čija datoteka mašine navodi vrstu `wire_edm`. Biblioteka sadrži **Sodick ALC400G**; njen hod osa i granica konusa su navedeni. Uz nju se isporučuje i početni komplet primjera: tri skupa parametara, visine vodilica i automatsko uvlačenje žice (vidjeti **Skupovi parametara** u nastavku). Primjeri omogućavaju da se prvi Wire Contour generiše i obradi postprocesorom. To nisu Sodick podaci: zamijenite ih prije nego što napravite rez. Za drugu mašinu priložite datoteku s njenim vlastitim podacima (ključevi su opisani u [Vrste mašina](@/guide/check-and-post/machines.md)). Grupa **Wire EDM** na traci prikazuje se samo kada je takva mašina montirana. Na svakoj drugoj mašini operacija se odbija ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), a mašina za žičanu eroziju, s druge strane, ne prihvata nijednu drugu vrstu ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Bez alata iz biblioteke.** Žica nije alat iz biblioteke alata: njen prečnik i radni zazor dolaze iz EDM **skupa parametara** (condition) mašine, koji je jedini izvor za oboje. Operacija koja navodi alat odbija se ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Skupovi parametara.** Datoteka mašine navodi svoje skupove parametara pod `edm.conditions`, svaki s oznakom `id` i, za žičani rez, s vrijednostima `gap` (po strani) i `wire_diameter`, preuzetim iz priručnika vaše mašine. CamCraft čita samo ta dva broja; snaga i ispiranje ostaju na upravljačkoj jedinici, koja ih bira prema oznaci id skupa parametara.

Datoteka **Sodick ALC400G** sadrži tri primjera skupova parametara za žicu od 0.25 mm: `C110` (gruba obrada, zazor 0.04 mm), `C120` (laki završni prolaz žicom, zazor 0.02 mm) i `C130` (završna obrada, zazor 0.01 mm). Svaki ima napomenu "EXAMPLE - not a Sodick figure". Datoteka navodi i primjere visina vodilica (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) te `edm.awt: true`, pa Sodick postprocesor ispisuje T91 / T90. Da biste zamijenili primjere:

1. Kopirajte `sodick-alc400g.mch` i dajte kopiji vlastiti naziv modela.
2. U `edm.conditions` upišite po jedan red za svaki skup parametara iz tabele vaše upravljačke jedinice: njegov C broj kao `id`, njegov radni zazor po strani kao `gap` i njegovu žicu kao `wire_diameter`.
3. Izbrišite primjere redova koje vaša tabela nema.
4. Postavite `edm.lower_guide_z` i `edm.upper_guide_z` na visine svojih vodilica. Postavite `edm.awt` na `false` ako vaša mašina nema automatsko uvlačenje žice.
5. Montirajte kopiju na postavku. Operacija koja navodi uklonjeni id iz primjera odbija se uz navođenje tog imena.

**Postprocesiranje i provjere.** Ugrađeni postprocesori **Generic ISO Wire EDM** i **Sodick Wire EDM (Mark 21)** namijenjeni su mašinama za žičanu eroziju. Korisnički `.cps` postprocesor može deklarisati `wireEdm = true`; njegov manifest i podrška za mašine provjeravaju se prije postprocesiranja. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md). EDM kodovi mašine i skupovi parametara moraju potjecati iz priručnika stvarne upravljačke jedinice. Program provjerava širinu reza žice, konturu, tačku provlačenja žice, plan oslobađanja komada i navedene granice mašine. Simulate ne uklanja materijal pripremka kod rada žicom: taj rad ocjenjuju provjere za žicu.

Postprocesor Sodick podržava samo vertikalne 2-osne rezove. Odbija konus, 4-osne konture, nepodržane pomake zadane adresnom riječju za ugao i odmake G41/G42 iz H-registra na upravljačkoj jedinici, i pritom navodi naziv operacije. CamCraft provjerava putanju središta žice koju je sam generisao, a ne odmak koji se zasebno odabere na upravljačkoj jedinici. Odmaci lakih završnih prolaza po istoj putanji nisu podržani. Kada mašina za žičanu eroziju u uređivaču mašine navodi svoje postavke **Tank** (s uranjanjem ili bez uranjanja) i **Flushing** (visoko ili nisko), postprocesor Sodick upisuje T94 / T89 i T84 / T85 nakon svakog provlačenja žice, prije riječi za skup parametara; ako nisu navedene, ne programiraju se i postavljaju se na upravljačkoj jedinici. Riječi za punjenje i pražnjenje kade, pumpu za ispiranje i pogon žice nikada se ne upisuju. Izlaz za Sodick još nije provjeren na stvarnoj upravljačkoj jedinici.

<a id="wire-contour"></a>

## Kontura žicom

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Pogled odozgo na kretanje žice od početne rupe oko profila matrice.](../../../operation-paths.svg#WireContour)

**Namjena:** rezanje jedne konture kroz obradak vertikalnom ili nagnutom (konusnom) žicom. **Matrica** zadržava otvor (žica ide unutar konture, a otpadna jezgra ispada); **žig** zadržava dio (žica ide izvan njega). Rez počinje u početnoj rupi, vodi pravo do putanje, jednom obilazi konturu suprotno od kazaljke na satu i izlazi istim putem kojim je došao.

**Odabiri:** jedna zatvorena kontura za rezanje, na kartici Geometry. Bez odabira rez ide po prolaznoj silueti modela, koja tada mora biti jedna jedina vanjska kontura. Otvoreno odsijecanje koristi jedan otvoreni niz koji na oba kraja dopire do ruba pripremka i stranu **Left** ili **Right**. **Run-out clearance** navodi koliko daleko tačka provlačenja žice i izlaz stoje izvan pripremka.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Strana (Side) | Die - žica ide unutar konture; ili Punch - žica ide izvan konture |
| Geometry | Početna rupa navedena | isključeno |
| Geometry | X početne rupe / Y početne rupe | 0 / 0 pri prvom označavanju |
| Geometry | Oštri unutrašnji uglovi na radijusu žice | prema zadanim postavkama isključeno |
| Geometry | Ugao konusa | 0 stepeni (vertikalno) |
| Geometry | 4-osno (gornja i donja kontura) | isključeno |
| Visine | Vrh obratka | vrh modela |
| Visine | Dno obratka | dno modela |
| Prolazi | Skup parametara | (ništa nije odabrano) |

Nema kartice za prilaz alata i odmicanje alata niti kartice za posmak: prilaz je prava linija od početne rupe, a generator upravljačke jedinice određuje brzinu rezanja na osnovu skupa parametara.

**Širina reza.** Putanja je središte žice: od konture je udaljena za radijus žice + radni zazor, na strani koju navedete. Strana se nikada ne pogađa na osnovu geometrije. Napomene uz generisanu putanju navode stranu, odmak i njegova dva sabirka, širinu reza (dvostruki odmak) i početnu rupu.

**Kompenzacija.** Wire Contour ima način kompenzacije: računar, upravljačka jedinica ili habanje. Kod kompenzacije na računaru postprocesor upisuje putanju središta žice. Kod kompenzacije na upravljačkoj jedinici postprocesor koji je podržava (postprocesor Sodick LN2W) upisuje konturu dijela i prepušta upravljačkoj jedinici da primijeni odmak žice uz G41 / G42. Pravila za žicu i dalje u svakom načinu ocjenjuju putanju središta žice. Postprocesor koji ne može upisati odmak za upravljačku jedinicu odbija ga porukom koja ga navodi po nazivu.

**Doseg vodilica.** Dio čiji je koordinatni početak na dnu dijela prolazi kroz postprocesor kada je donja vodilica na Z0. Provjera dosega vodilica ne tumači grešku zaokruživanja brojeva s pomičnim zarezom kao razmak, a njene poruke nikada ne ispisuju "-0.000".

**Početna rupa.** Upišite njene koordinate X i Y; ne odabire se u prozoru prikaza. Kod matrice to je rupa u otpadnoj jezgri, unutar konture; kod žiga to je rupa ili rub pripremka izvan nje. U oba slučaja mora biti udaljena od konture više od odmaka reza.

**Visine.** Jedan prolaz kroz obradak. Kontura se očitava na gornjoj strani, a putanja se programira u donjoj ravni; dno mora biti ispod vrha.

**Skup parametara.** Lista Condition nudi skupove parametara koje navodi montirana mašina. Skup parametara koji mašina više ne navodi ostaje prikazan kao "... (not stated by the machine)" (mašina ga ne navodi) dok ne odaberete drugi.

**Prolazi i oslobađanje komada.** **Add skim** dodaje prolaz nakon reza grube obrade. Za svaki laki završni prolaz odaberite skup parametara, oznaku obrnutog smjera i redoslijed na listi. Dugmadima za pomjeranje i uklanjanje mijenjate taj redoslijed. Laki završni prolazi ne mogu se kombinovati s konusom, 4-osnim rezanjem, mostićima niti s izgaranjem cijelog džepa. **Freed piece captured** navodi da oslobođeni komad prihvata hvatač, magnet ili sistem zadržavanja na mašini. Druga mogućnost, **Hold with tabs**, zahtijeva izričito naveden broj, širinu, položaje na konturi i **Tab cut-off condition**. **Burn out the pocket (no core)** uklanja unutrašnjost odmaknutim prstenovima; **Wall clearance** mora biti najmanje jednako odmaku reza. Nepotpun plan oslobađanja se odbija.

**Preklapanje pri zatvaranju** (zatvorene konture) produžava rez preko mjesta spajanja za navedenu dužinu prije odmicanja alata, tako da na početku ne ostaje trag. Laki završni prolaz dobija isto preklapanje. Preklapanje se odbija uz mostiće, na otvorenom nizu i pri negativnoj dužini. Kod otvorenog niza strana **Centre** reže prorez duž linije niza: rez spaljuje obje strane i nijedna se strana ne zadržava. Laki završni prolazi rade i na otvorenim nizovima. Svaki laki završni prolaz ponovo ulazi iz prostora izvan materijala, na početnom kraju niza. Obrnuti laki završni prolaz na otvorenom nizu odbija se porukom koja ga navodi po nazivu.

**Konus.** Pozitivan **Taper angle** širi konturu prema dolje od gornje ravni; negativan je sužava. Mašina mora navoditi maksimalni konus. Zadavanje konusa različitog od nule odbija se pri Apply ako `edm.max_taper_deg` nedostaje, ako ga ugao premašuje ili ako U/V mašina nema ravni vodilica. U/V mašine koriste geometriju svojih vodilica. Upravljačke jedinice koje ugao zadaju adresnom riječju umjesto toga zahtijevaju izričito naveden smjer pozitivnog ugla konusa i pravilo za obradu ćoškova konture u `edm.taper_angle`, uz kodove za konus. CamCraft modelira pravila za ćoškove `mitre` i `cone`. Prilaz alata s pravilom cone koji naiđe na ćošak konture se odbija; pomjerite početnu rupu. Upravljačka jedinica koja ugao zadaje adresnom riječju ne može rezati različite gornje i donje konture.

**4-osne konture.** Odaberite jednu gornju konturu na gornjoj ravni i jednu donju konturu na donjoj ravni. Odaberite uparivanje po dužini luka ili **By sync points** i postavite **Twist tolerance**. Sinhronizacijski parovi mogu se upisati ili prikupiti pomoću **Pick sync points in the viewport**: kliknite jedno tjeme (vertex) gornje konture, a zatim jedno tjeme donje konture. **Apply** sprema parove. Lepeza može držati jednu krajnju tačku nepomičnom dok se druga kreće duž jednog raspona. Ukršten redoslijed parova, identične izvodnice i dvosmislen puni okret u jednoj krajnjoj tački se odbijaju. Odvojeni otvoreni nizovi ne spajaju se u konturu; odaberite lice ili jedan zatvoreni lanac ivica.

Tamo gdje se dvije konture uvijaju jedna u odnosu na drugu, prava žica ne može ležati u površini između njih: odstupa od nje najviše za toleranciju uvijanja. **Stand off** određuje gdje. **Only where the surface twists** (zadano) reže svaki ravni dio na mjeru i odmiče žicu samo na uvijanju. **The same all round** odmiče svaki dio konture onoliko koliko zahtijeva najnepovoljniji dio. Uvijanje za koje je potrebno više od tolerancije odbija se na mjestu na kojem se nalazi.

**Tolerancija provjere.** Provjera prije postprocesiranja čita facete modela. Facete modela dobijenog loftom izlaze izvan njegove stvarne površine najviše za toleranciju tetive s kojom je model podijeljen na facete, pa se ispravan 4-osni rez može očitati kao zasijecanje od nekoliko mikrona. Navedite tu toleranciju kao **Verify tolerance** reza: provjera tada dopušta da rez žice uđe u facete najviše za toliko i nimalo više, a izvještaj navodi najdublje očitanje koje je propustila. 0 (zadano) provjerava facete takve kakve jesu. Zasijecanje se uvijek odbija uz navođenje najdubljeg očitanja na bilo kojoj visini, tako da možete vidjeti objašnjava li ga tolerancija modela. Vrijednost mora biti manja od odmaka reza i najviše 0.25 mm.

Rez s postavkom **Taper angle** ocjenjuje se prema toleranciji tetive koju garantuje sama funkcija uvoza u programu, 0.005 mm. Model uvezen sa smanjenom vjernošću nikada ne proširuje tu toleranciju: grub model čini provjeru strožom, a ne blažom. Model čiju tačnost CamCraft ne poznaje (projekt spremljen prije nego što je CamCraft počeo bilježiti vjernost mreže) odbija se porukom koja imenuje model; uvezite ga ponovo kako bi provjera imala poznatu tačnost.

**Unutrašnji uglovi.** Na kartici **Geometry** opcija **Sharp inside corners at the wire radius** prema zadanim je postavkama isključena: ugao, kanal ili suženje do kojeg rez ne može doći se odbija. Uključite je samo ako je prihvatljiv radijus ugla koji ostavlja sama žica. Putanja na oštrom unutrašnjem uglu zadržava udaljenost od radijusa žice + radnog zazora, a njene napomene navode najveći neodrezani preostali materijal i njegovu lokaciju. Na primjer, žica od 0.25 mm s radnim zazorom od 0.02 mm ostavlja radijus ugla od 0.145 mm. Ova dopuštena granica prihvata oštre uglove od 60 stepeni ili više; ne dopušta proizvoljne uske kanale niti šiljaste uglove. Odbijanje s porukom "even with sharp inside corners stated" (čak i kada su navedeni oštri unutrašnji uglovi) znači da ostatak premašuje taj radijus žice + zazor. Otvorite ugao na najmanje 60 stepeni, zaoblite ga na modelu ili odaberite skup parametara s tanjom žicom.

Napomena navodi i uske zareze: plitak zarez ili kanal uži od dvostrukog zbira polumjera žice i zazora ostaje neizrezan, a napomena to navodi s tom širinom. Kod lakih završnih prolaza žicom napomena navodi šta ostavlja posljednji prolaz, jer nijedan prolaz ne stoji bliže profilu od posljednjeg; ona završava sa "(after the last pass, skim N)" i zamjenjuje napomenu prolaza grube obrade.

<a id="agie-wire-edm-agievision"></a>

## Agie žičana erozija (AgieVision)

Montirajte **AGIECUT Classic 2S (template)** i konfigurišite je za instaliranu mašinu. U postavkama **EDM** mašine dodajte skup parametara za grubu obradu `AGIE_QN2` za čelik za hladni rad (materijal 0001) i žicu Berco Cut 0.25 mm. Postavite zazor za pregled na 0.005 mm. Koristite pravougaoni pripremak unutar XY raspona 350 × 250 mm, s prvim, nezarotiranim radnim koordinatnim početkom na gornjoj strani pripremka. Zazor za pregled određuje položaj žice u CamCraftu. Upravljačka jedinica koristi vlastitu tehnologiju za odmak nominalne konture.

Generišite vertikalnu operaciju **Wire Contour** i odaberite **Agie žičana erozija (AgieVision)** u **Post**. Odaberite **One program** i novi direktorij posla. Postavite **Separation cut length (mm)** na 1.0 za zatvorene rezove, a na 0 za otvoreno odsijecanje. Posao se otvara s nula koraka erozije. Njegove ISO, SBR i SBL datoteke držite zajedno. Pregledajte efektivni kvalitet i na upravljačkoj jedinici dodijelite odgovarajuću TECCUT tehnologiju. Prije rezanja provjerite stvarnu nultu tačku, hod i odmake u FORMALCHECK i GRAFICHECK. Kod zatvorenih rezova provjerite odvajanje i oslanjanje svakog oslobođenog komada.

### Debljina pripremka i odmaci za QN2

Za modelirani žig QN2 prihvata dolje navedene izmjerene debljine pripremka. Matrica, ravno odsijecanje, grupa od dva žiga i žig s DXF lukom zahtijevaju pripremak od 20 mm. Dimenzije u tabeli su u milimetrima.

| Debljina pripremka | Gruba obrada | Doradni rez 1 | Doradni rez 2 | Doradni rez 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft koristi izmjereni odmak za grubu obradu za odabranu debljinu kako bi provjerio uglove. Margina na ravnoj strani uključuje polumjer žice i pri ovim debljinama zaokružuje se naviše na 0.4 mm. Oštri vanjski uglovi mogu zahtijevati više prostora. Postprocesor odbija debljine koje nisu u tabeli.

### Modelirani žig s unutrašnjim uglovima

Koristite jedno zatvoreno, vertikalno tijelo s ravnim krajevima u ravnima pripremka. Odaberite cijeli žig i postavite **Side** na **Punch**. Potvrdite **Freed piece captured**. Postavite cijelu rupu od 2 mm za provlačenje žice u otpadni dio unutar pripremka. Okomiti prilaz zahtijeva najmanje 3 mm od rupe i najmanje 3 mm ravne strane sa svake strane ulaza.

Zarez prema unutra može proći ako odmak za grubu obradu dosegne svaki nominalni ugao unutar 0.002 mm. CamCraft također provjerava da li svaki segment može primiti svoje spojeve u uglovima i da li žica na svom prolasku ne dodiruje nesusjedne strane. Odbija zarez koji je preuzak ili žig bez slobodnog prilaza s vanjske strane.

### Konveksni prolazni otvor

Na **Geometry** odaberite cijeli gornji rub jednog konveksnog prolaznog otvora u vertikalnoj ploči od 20 mm i postavite **Side** na **Die**. Potvrdite **Freed piece captured** kada postavka pridržava izrezani čep. CamCraft provjerava odabrani rub prema otvoru po cijeloj visini i odbija slijepo dno, nepotpun rub ili vanjski rub ploče.

Postavite cijelu rupu od 2 mm za provlačenje žice unutar otvora. Prilaz mora iz unutrašnjosti otvora dosegnuti ravnu stijenku i ne smije dodirnuti ostale stijenke. CamCraft provjerava preostalu ploču i doseg u uglovima s odmakom za grubu obradu od 0.245 mm. Ugao s okomitim stranicama ne prolazi provjeru dosega. Posao navodi stranu matrice, pa upravljačka jedinica primjenjuje odmak prema unutrašnjosti otvora.

### Ravno otvoreno odsijecanje

Na **Geometry** odaberite jednu ravnu ivicu, paralelnu s X ili Y, preostalog tijela pune visine koja doseže suprotne strane pripremka od 20 mm. Odaberite **Left** ili **Right** kako bi širina reza bila na otpadnoj strani i isključite **Start hole stated**. Postavite **Run-out clearance** na najviše 3.6 mm.

U **Passes** potvrdite **Both pieces clamped through all passes** i **Stock centered in installed XY travel**. Postprocesor produžava rez 4 mm izvan materijala, u prazan prostor, na svakom kraju i postavlja odvojene tačke ulaza i izlaza 3 mm prema otpadnoj strani. Provjerava uglove pripremka i hod s odmakom za grubu obradu i polumjerom žice. Postavka bilježi odabranu stranu i dvije krajnje tačke u praznom prostoru, s nultim odvajanjem.

### Dva žiga u jednom poslu

Koristite dvije operacije **Wire Contour** na istom pripremku od 20 mm i istoj postavci. Za svaku operaciju odaberite drugi cijeli žig. Koristite istu žicu i isti QN2 skup parametara. Za svaki žig navedite rupu za provlačenje žice i potvrdite da je komad pridržan. Područja rezanja moraju imati slobodan razmak duž X ili Y. Svako područje obuhvata žig, njegovu rupu i prilaz, najudaljeniji ugao grube obrade i polumjer žice. CamCraft odbija cijeli posao ako se područja ne mogu razdvojiti ni po jednoj osi.

Koristite naziv posla od najviše sedam velikih slova ili cifara, koji počinje slovom. Posao ima dva ISO objekta, jedan SBR i jedan SBL. Na upravljačkoj jedinici dodijelite tehnologiju i provjerite redoslijed oslobađanja za svaki rad (work).

### Žig u obliku DXF kruga ili trkačke staze

Uvezite DXF, postavite ga na gornju stranu pripremka i na **Geometry** odaberite jedan zatvoreni lanac za vertikalni **Punch** čiji je komad pridržan. Koristite pripremak od 20 mm i QN2. Krug zahtijeva polumjer od 6 do 15 mm i horizontalni ili vertikalni radijalni prilaz. Oblik trkačke staze zahtijeva dva jednaka tangentna polukruga i dvije ravne stranice paralelne s X ili Y, svaku dužine najmanje 6 mm. Postavite rupu najmanje 3 mm od profila i uđite u trkačku stazu kroz ravnu stranicu s najmanje 3 mm ravne stijenke sa svake strane ulaza.

Postprocesor zahtijeva da središta, polumjeri i krajnje tačke budu na ISO mreži s pet decimala. Provjerava da li rez grube obrade ne zahvata ostatak crteža i ostaje unutar pripremka. Pregled koristi poligon oko lukova. AgieVision ISO objekat zapisuje nominalne lukove `G03` suprotno od smjera kazaljke na satu, s inkrementalnim središtima `I` i `J`.

### Zahtjev za CCB035 za jedan žig

Za jedan zatvoreni poligonalni žig na čeliku od 20 mm sa žicom Berco Cut 0.25 mm dodajte skup parametara za grubu obradu `AGIE_BERCO_RA035` s istim zazorom za pregled od 0.005 mm i odaberite ga u **Passes**. Posao zahtijeva **CCB035** s Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm i uključenom opcijom brzine. Otvara se s nula koraka erozije. S ovim skupom parametara odbijaju se druge debljine, otvori matrica, otvorena odsijecanja, grupe žigova i žigovi s DXF lukovima.

Prije dodjele tehnologije provjerite da li TECCUT prikazuje `TYPE:VS` i unaprijed bira `estbca25nsn060b035020`. Provjerite pet odmaka redoslijedom: 0.234, 0.189, 0.154, 0.139 i 0.129 mm. CamCraft koristi prvi odmak za provjere sigurnog razmaka pri gruboj obradi. Stanite ako se tehnologija ili odmaci razlikuju. Ra 0.35 µm je zahtijevani kvalitet površine.

### Zahtjev za Cobra Cut D 0.25 mm za jedan žig od 40 mm

Za jedan zatvoreni poligonalni žig na čeliku od 40 mm sa žicom Cobra Cut D 0.25 mm dodajte skup parametara za grubu obradu `AGIE_COBRA_RA030` (kvalitet **CCD030**, Ra 0.30 µm, 4 prolaza) ili `AGIE_COBRA_RA070` (kvalitet **CCD070**, Ra 0.70 µm, 3 prolaza) s istim zazorom za pregled od 0.005 mm. I komad (piece) i rad (work) zadaju Cobra žicu. Provjerite odmake redoslijedom: 0.250, 0.170, 0.145 i 0.135 mm za CCD030; 0.245, 0.165 i 0.140 mm za CCD070. S ovim skupovima parametara odbijaju se druge debljine, otvori matrica, otvorena odsijecanja, grupe žigova i žigovi s DXF lukovima.

### Nominalni pregled za Classic Cut 2S

Koristite **Setup → Post → Agie nominal inspection** da kreirate postavku za pregled iz jednog zatvorenog DXF otvora. Koristite referentni pripremak od 10 mm s radnom nultom tačkom Z na njegovoj gornjoj strani i alat od žice 0.25 mm. Navedite središte rupe od 3 mm za provlačenje žice koja u cijelosti staje unutar otvora. Odaberite sačuvanu operaciju i koristite **Export Agie inspection setup**.

AgieVision izvoz sadrži nominalnu geometriju i nula radnih koraka. Koristite ga za pregled geometrije na upravljačkoj jedinici. Pogledajte [postupak izvoza za pregled](@/guide/automate/mcp.md#agie-nominal-inspection) za CLI i MCP komande i poruke provjere upravljačke jedinice.

## Odbijanja za Wire Contour

Pri **Apply** ili pri kreiranju, u vezi sa skupom parametara:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (za Wire Contour na postavci mora biti montirana mašina za žičanu eroziju; EDM skupovi parametara mašine navode prečnik žice i radni zazor);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" - odaberite jedan na kartici Passes; "it states none - add edm.conditions to the machine file" znači da datoteka s opisom mašine ne navodi nijedan;
- "machine ... states no EDM condition \"...\" (it states ...)" - ID nije u datoteci s opisom mašine;
- "machine ...: EDM condition \"...\" states no gap" (ili "no wire_diameter") - dodajte broj koji nedostaje u taj skup parametara.

Pri **Generate**, u vezi s geometrijom i početnom rupom za provlačenje žice (svaka poruka počinje sa "wire contour:"):

- "no profile to cut" (nema profila za rez);
- Otvoreni profil sa stranom Die ili Punch: za podržani otvoreni rez koristite Left ili Right. Više zatvorenih profila zahtijeva zasebne operacije i početne rupe.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profil presijeca sam sebe; putanja žice ne može presjeći vlastiti prorez);
- Profil bez površine, ili suženje, kanal ili unutrašnji ugao uži nego što širina reza dozvoljava: ispravite profil ili koristite skup parametara s tanjom žicom.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (nije navedena početna rupa - rez zatvorenog profila počinje iz tačke provlačenja žice; žica se ne može provući kroz puni materijal) - označite **Start hole stated** i unesite X i Y;
- Početna rupa na putanji ili unutar njenog odmaka za širinu reza: pomjerite rupu dalje od profila. Kod matrice se žica provlači unutar otpadnog komada; kod žiga se provlači izvan dijela koji se zadržava.
- "the workpiece's bottom (...) does not stand below its top (...)" (donja strana obratka nije ispod njegove gornje strane).

Na poruku koja imenuje neko mjesto možete kliknuti da se to mjesto prikaže u kadru. Za ostale poruke pogledajte [Rješavanje problema](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Uronska erozija

Potopna (kalupna) elektroerozija erodira šupljinu tako što oblikovanu elektrodu pomiče po Z prema dolje u obradak; lice elektrode preslikava se u dio, veće za radni zazor. CamCraft nudi dvije vrste potopne erozije: **Sinker Burn**, spuštanje na dubinu (uz opcionalno orbitiranje na dnu), i **Sinker Side Burn**, isto takvo spuštanje nakon kojeg slijedi jedan bočni pomak koji potiskuje jednu stijenku prema van.

**Mašina za potopnu elektroeroziju.** Obje vrste zahtijevaju postavku čija datoteka s opisom mašine deklariše vrstu `sinker_edm`, a ta datoteka mora navesti Z osu ("Z axis: required for a sinker EDM machine"). Ne isporučuje se nijedna datoteka mašine za potopnu eroziju. Grupa **Sinker EDM** na vrpci prikazuje se samo kada je takva mašina postavljena. Na svakoj drugoj mašini operacija se odbija ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), a mašina za potopnu eroziju ne prima poslove glodanja, struganja, plazme ni žičane erozije.

**Elektroda je alat iz biblioteke.** Za razliku od žice, elektroda je alat vrste **Sinker electrode** u biblioteci alata. Njeno lice može biti pravougaoni blok s oštrim uglovima ili zatvorena kontura izvučena po Z. MCP komanda `electrode_from_faces` izvodi elektrodu iz površina šupljine, uključujući zaobljene džepove, L oblike i zakrenute pravougaonike. Koristite `list_features` da identifikujete vodoravno dno i svaku ravnu vertikalnu stijenku. Navedite te odabire, `undersize` ili id mašinskog skupa parametara `condition` (ne oboje), `stub` držača i odmak `pickup`. Opcionalni radijus `orbit` također smanjuje konturu elektrode. Provjera erozije primjenjuje radni zazor iz skupa parametara na izvedeno lice. Na stranici alata:

| Polje alata | Značenje |
|---|---|
| Veličina elektrode po X | veličina erodirajućeg lica po X |
| Veličina elektrode po Y | veličina erodirajućeg lica po Y |
| Dužina reznog dijela | dužina elektrode ispod držača: najveća dubina do koje može erodirati a da držač ne uroni |
| Dužina drške | odmak tačke preuzimanja, od gornjeg lica elektrode prema gore do tačke preuzimanja od koje je mjeri upravljačka jedinica |

Kod elektrode izvedene kao tijelo, X i Y su gabaritne mjere konture. Projekat i biblioteka alata čuvaju tu konturu; promjena veličine bez odgovarajuće konture se odbija. Pregled alata ostaje pravougaon, pa ne prikazuje stvarni presjek tijela.

Elektroda ne okreće vreteno, pa joj je broj okretaja (rpm) 0 i nema radijus zaobljenja. Alat se odbija ako navodi drugačije:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (potopna elektroda ne okreće vreteno - njen broj okretaja mora biti nula);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (potopna elektroda navodi veličinu po Y u svojoj širini; njen prečnik je veličina po X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (lice potopne elektrode ima oštre uglove - radijus zaobljenja se ne modelira).

Operacija potopne erozije prima samo potopnu elektrodu, i nijedna druga vrsta operacije je ne prima: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (među alatima nema potopne elektrode - operacija Sinker Burn izvodi rez njome; dodajte je u biblioteku alata) ili "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (operacija Sinker Burn izvodi rez potopnom elektrodom).

**Skupovi parametara.** Datoteka s opisom mašine navodi svoje skupove parametara pod `edm.conditions`, kao i za žičanu eroziju. Skup parametara za potopnu eroziju navodi `gap` (radni zazor po strani, veći od 0 i najviše 0.5 mm) i može navesti `undersize` (podmjeru elektrode po strani koju zahtijeva, najviše 1 mm, ne manju od zazora); nikada ne navodi `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Erozija očitava samo zazor: vrh elektrode zaustavlja se za toliko iznad dna erozije.

**Orbitiranja.** Sinker Burn može orbitirati na dnu. Datoteka s opisom mašine navodi pod `edm.orbits` koje obrasce nudi njena upravljačka jedinica (svaki ima `kind` - `circular`, `vector` ili `planetary` - i vlastitu riječ `word` koju upravljačka jedinica koristi za njega), te pod `edm.max_orbit_radius` najveći dozvoljeni radijus orbitiranja. Ništa od toga se ne pretpostavlja: mašina koja ne navodi nijedno orbitiranje ne prima nijedno, a ni mašina koja ne navodi maksimum ne prima nijedno.

**Postprocesiranje.** Postprocesor "Sinker EDM (ISO)" služi mašini za potopnu eroziju i jedini je koji to radi: svaki drugi postprocesor zaustavlja se s porukom "... does not serve ..., a sinker EDM machine". On sam ispisuje riječi za kretanje, a svaki EDM kôd uzima iz `edm.codes` u datoteci s opisom mašine - riječ za jedinice (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, opcionalno `{f}`) i `end`. Ako mašina ne navodi neki kôd, postprocesor se zaustavlja i imenuje taj kôd. Ispisuje pravolinijski Sinker Burn i bočne posmake poravnate s osom za Sinker Side Burn. Bočni posmak mora zadržati konstantan Z i imati pozitivnu brzinu posmaka. Mašina mora imati `edm.codes.side` s `{x}`, `{y}`, `{z}` i `{f}`. Bočni pomak manji od rezolucije programa se odbija. Skup parametara koji mašinski `edm.conditions` ne navodi, kao i orbitiranje, odbijaju se uz poruku koja ih imenuje. Nije isprobano na stvarnoj EDM upravljačkoj jedinici.

**Verifikacija.** Ocjena programa pri svakom pomaku izvodi rez na pripremku licem elektrode, uvećanim za radni zazor. Elektroda izvedena kao tijelo koristi svoju stvarnu konturu; pravougaona elektroda koristi svoj kvadar. Prikaz pripremka još ne crta potopnu elektrodu i to javlja: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn".

## Sinker Burn

<!-- catalog:examples:start -->
**Primjeri**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Bočni pogled na elektrodu koja se spušta u šupljinu i odmiče.](../../../operation-paths.svg#SinkerBurn)

**Namjena:** erodiranje šupljine u obliku lica elektrode, ravno prema dolje po Z. Elektroda se brzim hodom pomiče na prilaznu ravan iznad tačke erozije, posmakom se spušta na dubinu erozije (njen vrh je za radni zazor iznad dna erozije), po izboru tamo orbitira kako bi bočno proširila šupljinu, te se brzim hodom vraća gore. Odaberite je za slijepu šupljinu, rebro ili detalj koji glodalo ne može dosegnuti; jedna operacija je jedno spuštanje u jednoj tački.

**Odabiri:** tačka erozije unosi se kao X i Y; to je središte lica elektrode. Orbitiranje ima i opcionalne redove **Orbit start stated** i **Orbit exit stated** s unesenim koordinatama X i Y. Sinker Side Burn ima redove **Side move start stated** i **Side move exit stated**. To su unesene tačke, a ne odabiri u prozoru prikaza. Ravno spuštanje bez orbitiranja ne prima početnu ni izlaznu tačku.

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Erozija na X / Erozija na Y | 0 / 0 |
| Geometry | EDM skup parametara | (prazno) - upišite id mašinskog skupa parametara |
| Visine | Prilazna ravan | sigurnosna ravan iz radne verzije operacije |
| Visine | Vrh obratka | vrh modela |
| Visine | Referenca dna šupljine | dno modela |
| Prolazi | Dubina od | Vrh obratka (dubina prema dolje); ili dno šupljine (odstojanje prema gore); ili vrh elektrode (prema dolje od prilaza) |
| Prolazi | Dubina | 5 mm |
| Prolazi | Orbitiranje | Nema (obično spuštanje); ili kružno, vektorsko, planetarno |
| Prolazi | Radijus orbitiranja | 0.1 mm kada se obrazac prvi put odabere |
| Prolazi | Vektori (samo vektorsko) | 4, od 1 do 72 |
| Prolazi | Obrtaji (samo planetarno) | 1, od 1 do 20 |
| Posmaci | Servo posmak | 50 mm/min |

Nema kartice Lead in / Lead out (prilaz alata / odmicanje alata): elektroda ulazi ravno prema dolje.

**Dubina.** Dubina se računa od reference koju odaberete: prema dolje od vrha obratka, prema gore od reference dna šupljine (iznad nje ostaje odstojanje; 0 erodira tačno do nje) ili prema dolje od prilazne ravni. Šta god odaberete, dno erozije ne smije preći referencu dna šupljine ni najnižu tačku modela, i mora ležati ispod vrha obratka.

**Orbitiranje.** Kružno orbitiranje jednom prođe kružnicom radijusa orbitiranja na dnu erozije; vektorsko orbitiranje ide prema van i nazad duž zadanog broja ravnomjerno raspoređenih smjerova; planetarno orbitiranje širi se po spirali prema van kroz zadani broj obrtaja, a zatim prolazi kružnicu. Svako se vraća u središte prije odmicanja. Obrazac mora biti jedan od onih koje mašina navodi, a radijus unutar njenog maksimuma.

Napomene generisane putanje navode dubinu i referencu, dno erozije i Z vrha, radni zazor i referencu dna šupljine, te obrazac, radijus i broj pomaka orbitiranja.

**Dimenzionisanje za grubu i završnu obradu.** **Electrode pass** bira Single electrode (jedna elektroda), Rough (gruba obrada, s podmjerom) ili Finish (završna obrada, na mjeru). Rough i Finish također navode **Finished cavity X/Y**. Podmjera iz skupa parametara određuje veličinu elektrode. Provjera mjere uključuje dvostruki zbir radnog zazora i XY radijusa orbitiranja. Gruba obrada mora ostati unutar gotove šupljine; završna obrada mora dosegnuti njenu mjeru. Odstojanje vrha od dna jednako je podmjeri umanjenoj za radijus orbitiranja. Vektorsko orbitiranje u završnoj obradi zahtijeva broj smjerova djeljiv sa četiri kako bi doseglo sve četiri stijenke. Orbitiranje koje previše erodira ili ostavlja završnu obradu ispod mjere se odbija.

**Slojevi i trošenje.** **Layer step** može podijeliti aksijalno spuštanje na slojeve. **Measured wear** i **Measured over** navode izgubljenu dužinu na erodiranu dubinu. Obje vrijednosti su obavezne zajedno. Izmjereno trošenje ima prednost nad stopom iz skupa parametara; bez ijednog od toga erozija nije kompenzirana. Napomene uz putanju navode stopu, korak sloja, najdublju zadanu poziciju vrha i preostalu dužinu elektrode. Kompenzacija i dalje podliježe provjerama dna i dužine elektrode.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Primjeri**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Bočni pogled na elektrodu koja se aksijalno spušta, pomjera prema jednoj stijenci i vraća.](../../../operation-paths.svg#SinkerSideBurn)

**Namjena:** pomjeranje jedne stijenke erodirane šupljine prema van za mali iznos, nakon aksijalnog spuštanja. Elektroda se spušta kao kod operacije Sinker Burn, zatim se posmakom kreće bočno duž jedne ose za iznos koji navedete, vraća se u centar i brzim hodom ide gore. Odaberite je za završnu obradu ili dovođenje na mjeru jedne strane šupljine elektrodom izrađenom s podmjerom; za ravnomjerno povećanje sa svih strana umjesto toga koristite Sinker Burn s orbitiranjem.

Kartice Geometry, Heights i Feeds (posmak), te **Depth from** i **Depth** na kartici Passes, iste su kao kod operacije Sinker Burn, s istim zadanim vrijednostima. Umjesto orbitiranja, kartica Passes sadrži:

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Stijenka koja se erodira | +X stijenka; ili -X stijenka, +Y stijenka, -Y stijenka |
| Prolazi | Stijenka se pomjera za | 0.1 mm |
| Prolazi | Podmjera elektrode | 0.2 mm (po strani) |

**Dozvoljeni pomak.** Elektroda je manja od gotove šupljine za svoju podmjeru na svakoj strani; radni zazor već koristi dio toga. Zato se stijenka smije pomjeriti najviše za podmjeru umanjenu za radni zazor iz skupa parametara. Veći pomak erodirao bi u sam dio i odbija se uz poruku koja ga imenuje, a nikada se ne skraćuje umjesto vas. Početne vrijednosti su prijedlog koji treba urediti, a ne vrijednosti za vašu mašinu.

Napomene uz generisanu putanju navode pomak i njegovu stijenku, Z erozije i Z vrha, podmjeru, radni zazor i preostali dozvoljeni pomak.

Side Burn nudi i **Layer step**, **Measured wear** i **Measured over**. Primjenjuje se samo izmjereno aksijalno trošenje; sama stopa trošenja iz skupa parametara ne kompenzira side burn. Bočni pomak i povratak izvode se na posljednjoj kompenziranoj poziciji vrha. Bočno trošenje ne produžava bočni pomak.

## Odbijanja za Sinker operacije

Pri **Apply** ili kreiranju, odbijanja za brojeve operacije side burn (svaka poruka počinje sa "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (bočni iznos ne pomjera nijednu stijenku - navedite pozitivan, konačan iznos);
- "an electrode undersize of ... per side is not a finite, non-negative number" (podmjera elektrode po strani nije konačan, nenegativan broj);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (bočni pomak erodira u sam dio - prelazi podmjeru elektrode po strani);
- kada se navede skup parametara, i odbijanja zbog skupa parametara i dozvoljenog pomaka navedena niže pod Generate.

Pri **Generate**, o mašini i skupu parametara (poruke za side burn glase "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (Sinker Burn se izvodi na potapajućoj EDM mašini; mašina ove postavke je druge vrste);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn ne navodi skup parametara - navedite jedan od skupova parametara mašine; njegov radni zazor određuje položaj elektrode) - upišite ga na kartici Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (mašina ne navodi EDM sekciju, pa nema ni tog skupa parametara) - dodajte sekciju `edm` sa `conditions` u datoteku s opisom mašine;
- "machine ... states no EDM condition \"...\"" (mašina ne navodi taj skup parametara) - tog identifikatora nema u datoteci s opisom mašine;
- "machine ...: EDM condition \"...\" states no gap" (skup parametara ne navodi zazor) - dodajte zazor tom skupu parametara.

O orbitiranju (samo Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (mašina ne navodi takvo orbitiranje pod edm.orbits - erodirajte bez orbitiranja ili odaberite uzorak koji mašina nudi);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (mašina ne navodi najveći radijus orbitiranja - orbitiranje se ne može provjeriti prema njemu);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (radijus orbitiranja prelazi najveći radijus orbitiranja mašine);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (orbitiranje s tim radijusom ništa ne pomjera - navedite pozitivan radijus).

O dubini i elektrodi (svaka poruka počinje sa "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (ta dubina ništa ne erodira - navedite pozitivnu dubinu);
- "the servo feed ... must be positive" (servo posmak mora biti pozitivan);
- "the cavity floor datum (...) stands above the work top (...)" (bazna površina dna šupljine nalazi se iznad vrha obratka);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (ta dubina prelazi baznu površinu dna šupljine) - erodirajte pliće ili spustite baznu površinu ako šupljina zaista ide dublje;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (ta dubina prelazi dno modela);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (dno erozije ne ulazi u obradak);
- "the approach plane Z ... must stand above the work top Z ..." (ravan prilaza mora biti iznad vrha obratka) - podignite ravan prilaza na kartici Heights;
- Radni zazor velik kao dubina erozije: erodirajte dublje ili odaberite manji zazor kako bi elektroda ušla u obradak.
- Erozija dublja od dužine elektrode: upotrijebite dužu elektrodu ili erodirajte pliće kako bi držač ostao iznad obratka.

O dozvoljenom pomaku kod operacije side burn (svaka poruka počinje sa "sinker side burn:"):

- Zazor veći od podmjere elektrode: odaberite skup parametara čiji zazor odgovara podmjeri.
- Pomak veći od podmjere umanjene za zazor: pomjerite stijenku manje ili upotrijebite elektrodu s većom podmjerom.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (Sinker Side Burn kreće se duž jedne ose - ne prima orbitiranje; za orbitiranje koristite Sinker Burn).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
