+++
title = "Operacije višeosne obrade"
description = "Po jedan odjeljak za svaku vrstu višeosne obrade: čemu služi, njezine glavne postavke i zadane vrijednosti, što odabire, provjere dosega i sudara te odbijanja na koja ćete najvjerojatnije naići."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova je stranica referenca za vrste u skupini **Multi-axis** na vrpci [operacija](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough i Multi-Axis Deburr. Za same kartice i za to što se odabire klikom vidi tu stranicu; za to što odbijanje općenito znači vidi [Čitanje odbijanja](@/guide/reference/refusals.md).

Duljine su u mm (u inčima u dokumentu u inčima), posmaci u mm/min (in/min), kutovi u stupnjevima. Novostvorena operacija počinje sa sljedećim zadanim vrijednostima: posmak 1200, posmak poniranja 300, istosmjerno glodanje uključeno, sigurnosna visina 25 iznad vrha pripremka, gornja razina na vrhu modela, donja razina na dnu modela, dubina reza 5, bočni pomak 3 i tolerancija 0.05. Operacija kojoj je promijenjena vrsta zadržava brojeve koje je već imala; promjenom vrste indeksirane (3+2) operacije njezin se nagib odbacuje.

Plavo prikazuje gibanje operacije; iscrtkano narančasto prikazuje prilaz i povrat alata; sivo prikazuje obradak. Ove sheme nisu generirane NC putanje alata i nisu u mjerilu.

## Što je zajedničko svim vrstama višeosne obrade

**Alat.** Vrste za završnu obradu i grubu obradu navedene u nastavku koriste kuglasto glodalo. Rotary Parallel, Rotary Flow i Rotary Guided prihvaćaju i ravno vretenasto glodalo ili torusno glodalo, ali NC program s jednim od njih još ne može proći postprocesiranje (vidi [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) i [Rotary Guided](#rotary-guided)). Multi-Axis Deburr umjesto toga koristi glodalo za skošenja. Pogrešan alat odbija se uz poruku koja ga imenuje.

**Orijentacija alata: nagib u smjeru posmaka, bočni nagib i najveći nagib.** Svaka vrsta ima ista tri kuta na svojoj kartici Passes. Zadane su vrijednosti 0 / 0 / 90, osim za Multi-Axis Deburr, čiji najveći nagib počinje od 30 stupnjeva:

| Postavka | Što radi |
|---|---|
| Kut nagiba alata u smjeru posmaka | s predznakom, uzduž posmaka: pozitivan nagib u smjeru posmaka naginje alat prema naprijed u smjeru posmaka, od normale na površinu (kod rotacijskih vrsta od radijalnog smjera). Negativan nagib naginje ga unatrag, tako da zaostaje za rezom: to strojari nazivaju zaostajanjem (lag) |
| Kut bočnog nagiba | poprečno na posmak: pozitivna vrijednost naginje kraj vretena udesno od smjera posmaka, gledano od vretena; negativna vrijednost naginje ga ulijevo |
| Najveći nagib | stožac unutar kojeg se vreteno smije otkloniti od normale; gdje površina traži više, nagib se zadržava na rubu stošca |

Datoteka projekta i MCP zadržavaju spremljeni naziv `lag_deg` za bočni nagib, pa stariji projekti i skripte zadržavaju svoje vrijednosti. Multi-Axis Deburr se razlikuje: njegov nagib u smjeru posmaka i **Tool lag angle** naginju alat uzduž smjera gibanja, a nagib alata tijekom vođenja jednak je nagibu u smjeru posmaka umanjenom za kut zaostajanja ([Multi-Axis Deburr](#multi-axis-deburr)).

Središte kugle ne pomiče se kada se alat naginje: orijentacija alata određuje u kojem je smjeru usmjereno vreteno, a ne gdje nastaje rez. Vrste s kuglastim alatom provjeravaju svoje rezove prema modelu kao prebrisani volumen kugle, unutar tolerancije te vrste. Multi-Axis Deburr umjesto toga provjerava svoj stožac, dršku i držač alata.

**Bilješke osnovnog plana.** 5-osno konturno glodanje, 5-osno paralelno glodanje, 5-osno glodanje po toku, glodanje bokom alata i višeosna gruba obrada najprije planiraju točke rezanja, a zatim u njima postavljaju orijentaciju alata. Putanja alata s postavljenom orijentacijom zadržava bilješke tog plana, na prvom mjestu i istim redoslijedom, pa se bilješka poput odbijene točke uzorka ili neobrađenog strmog boka prikazuje u statusnoj traci i na operaciji te se ne gubi pri postavljanju orijentacije alata.

**Avoid shank collisions** (5-osno konturno glodanje, 5-osno paralelno glodanje, 5-osno glodanje po toku, višeosno konturno glodanje i višeosna gruba obrada; prema zadanim postavkama isključeno). Gdje bi drška orijentiranog alata dodirnula dio, vreteno se naginje na najbliži slobodni kut unutar stošca najvećeg nagiba; pozicije se nikada ne pomiču. Gdje nijedan kut u stošcu nije slobodan, generiranje putanje alata staje: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Kada je prekidač isključen, dršku koja dodiruje dio i dalje otkriva verifikacija na provjeri prije postprocesiranja.

**Zakreti orijentacije alata izvode se u zraku.** Promjena orijentacije veća od 30 degrees između pomaka ispod sigurnosne ravnine odbija se ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut"); umjesto toga spojni pomaci povlače alat, zakreću ga i ponovno poniru.

**Stroj mora moći postići orijentaciju alata.** Pomak s nagnutim alatom treba stroj s nagibnim rotacijskim osima. Provjera stroja odbija svaki pomak koji postavljeni stroj ne može izvesti i u poruci ga imenuje: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Stroj čija se jedina rotacijska os okreće oko X (stol 4. osi) ocjenjuje se prema toj jednoj osi: "<machine>'s only rotary, A about X, cannot reach that pose". Ugrađeni stroj **Tilt-head 5-axis** može postići te orijentacije; obični VMC ne može, stoga višeosnu obradu postprocesirajte sa strojem koji ima navedene svoje rotacijske osi.

## 5-osno konturno glodanje

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Prikaz konturnih prolaza na konstantnoj visini Z s nagnutom osi alata.](../../../operation-paths.svg#Contour5D)

**Namjena:** završna obrada strmih stijenki prstenastim prolazima na konstantnoj visini Z, s alatom nagnutim od stijenke. Odaberite je umjesto obrade na konstantnoj visini Z iz operacije 3D Finish kada bi držač alata ili drška pri okomitoj orijentaciji strugali po dubokoj stijenci.

**Odabir:** ništa; prstenastim prolazima obrađuje cijeli model.

Alat vodi samo po vanjskoj strani modela. Gdje njegov Z pojas dođe do unutarnje stijenke otvorene odozgo (prolazni prozor, provrt ili džep), ta bi stijenka ostala neobrađena, pa operacija odbija tu razinu i u poruci navodi Z te X Y otvora: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Pomaknite pojas (Vrh Z i Dno Z) izvan otvora ili obradite unutarnju stijenku 2D konturnim glodanjem ili operacijom 2D džep. Otvor u koji alat ne može ući odozgo (džep otvoren samo odozdo) ne odbija se.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Vrh Z / Dno Z | Vrh je ravnina prvog prstena, Dno ravnina posljednje razine |
| Visine | Skok ispod sigurnosne visine (Povrat Z) | isključeno |
| Prolazi | Prednagib / bočni nagib / najveći nagib | 0 / 0 / 90 |
| Prolazi | Izbjegavanje sudara drške | isključeno |
| Prolazi | Visina šiljka | 0.05: razine se spuštaju za 2 x sqrt(polumjer alata x visina šiljka) |
| Posmaci | Posmak / posmak poniranja / istosmjerno glodanje | 1200 / 300 / uključeno |

## 5-osno paralelno glodanje

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Prikaz paralelnih prolaza po površini s nagnutom osi alata.](../../../operation-paths.svg#Parallel5D)

**Namjena:** završna obrada otvorenih, blago do umjereno nagnutih površina paralelnim prolazima naprijed-natrag, s nagnutim alatom. Odaberite je umjesto paralelne obrade iz operacije 3D Finish kada kut prednagiba na gotovo ravnim površinama drži kuglasti vrh tako da ne reže svojim mrtvim središtem.

**Odabir:** ništa; obuhvaća cijeli model.

| Kartica | Postavka | Zadano |
|---|---|---|
| Prolazi | Bočni pomak | Automatski: iz visine šiljka i alata prema zakonu visine šiljka, pomnoženo s kosinusom nagiba |
| Prolazi | Prednagib / bočni nagib / najveći nagib | 0 / 0 / 90 |
| Prolazi | Izbjegavanje sudara drške | isključeno |
| Prolazi | Visina šiljka | 0.05 |
| Posmaci | Posmak / posmak poniranja / istosmjerno glodanje | 1200 / 300 / uključeno |

Bočni pomak koji sami upišete je razmak na ravnoj površini; na kosini slijedi kosinus nagiba terena.

5-osno paralelno glodanje prihvaća početnu točku i točku izlaska. Rez počinje u uglu rastera najbližem početnoj točki. Posljednji prolaz završava u uglu najbližem točki izlaska. Odabrana točka u čijoj blizini nema nijednog ugla odbija se, a poruka je imenuje.

## 5-osno glodanje po toku

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Prikaz prolaza po zakrivljenoj površini koji slijede smjer površine.](../../../operation-paths.svg#Flow5D)

**Namjena:** linije kao kod 5-osnog paralelnog glodanja, ali umjesto ravnog rastera slijede vlastiti smjer najmanje zakrivljenosti plohe. Odaberite ga na stopljenim, protežno zakrivljenim površinama gdje ravne linije sijeku tok plohe; ravni dijelovi režu se ravnim prolazima. Postavke i zadane vrijednosti iste su kao kod 5-osnog paralelnog glodanja; smjer se očitava iz modela i ne zadaje se.

## Višeosno konturno glodanje

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Prikaz nagnutog alata koji slijedi odabrani prostorni lanac.](../../../operation-paths.svg#MultiAxisContour)

**Namjena:** vođenje kuglastog vrha po odabranim bridovima modela, gdje god se nalazili, s nagnutim alatom: skošenje ili praćenje 3D brida. Odaberite ga umjesto operacije 2D Trace kada brid ne leži u jednoj ravnini.

**Odabir:** jedan ili više lanaca bridova na kartici Geometrija. Nova operacija ne reže ništa dok se ne odaberu lanci: "multi-axis contour needs at least one picked edge chain of two distinct points" (višeosno konturno glodanje treba barem jedan odabrani lanac bridova s dvije različite točke).

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Vrh Z / Dno Z | prozor obrade; lanac izvan njega odbija se, nikada se ne odrezuje |
| Prolazi | Prednagib / bočni nagib / najveći nagib | 0 / 0 / 90 |
| Prolazi | Izbjegavanje sudara drške | isključeno |
| Prolazi | Tolerancija | 0.05 (samo dopušteno odstupanje za verifikaciju; ne stvara nikakve pomake) |
| Posmaci | Posmak / posmak poniranja / istosmjerno glodanje | 1200 / 300 / uključeno |

**Česta odbijanja:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (višeosno konturno glodanje treba kuglasto glodalo); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (odabrani lanac je izvan prozora: proširite Vrh/Dno Z dijela ili ponovite odabir); "multi-axis contour found no model to ride" (višeosno konturno glodanje nije pronašlo model po kojem bi vodilo alat).

## Glodanje bokom alata (Swarf)

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Prikaz prolaza duž pravčastog boka s nagnutim alatom.](../../../operation-paths.svg#Swarf)

**Namjena:** završna obrada pravčastih bokova (ploha ravnih u jednom smjeru, kao što je stijenka s izvlačnim kutom) prolazima duž izvodnica. Odaberite je na pravčastim stijenkama; dvostruko zakrivljene površine posao su za 5-osno paralelno glodanje.

**Odabir:** ništa; izvodnice se očitavaju iz modela.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Vrh Z / Dno Z | Vrh je ravnina prve linije, Dno ravnina posljednje |
| Prolazi | Bočni pomak | Automatski: prema zakonu visine šiljka, poprečno na izvodnice |
| Prolazi | Prednagib / bočni nagib / najveći nagib | 0 / 0 / 90 |
| Prolazi | Visina šiljka | 0.05 |
| Posmaci | Posmak / posmak poniranja / istosmjerno glodanje | 1200 / 300 / uključeno |

![Nesiguran CamCraftov primjer petoosnog glodanja bokom alata s crvenim putanjama alata u sudaru duž cilindrične lopatice](../../../images/guide/op-multiaxis-swarf.png)

**Nesiguran primjer — nemojte ga postprocesirati ni obrađivati.** U datoteci `examples/guide-multiaxis.camproj` operacija `Swarf1` ima **1197 upozorenja o udaru drške** (drška ili držač alata siječe materijal), **19 upozorenja o udaru pri zakretanju** (sklop alata siječe materijal tijekom promjene orijentacije), **9 upozorenja o brzom hodu u pripremak** (pomaci brzim hodom ulaze u preostali materijal) i **6 upozorenja o brzom hodu u dio** (alat dodiruje dio pri pomaku brzim hodom). Crvene putanje alata prikazuju to nesigurno stanje; ovo nije provjeren recept za glodanje bokom alata. Postprocesor odbija projekt i imenuje te sudare. To je odbijanje ispravno. Prije uporabe ovog stezanja grubom obradom uklonite materijal pripremka koji smeta i odaberite sklop alata s dovoljnim dosegom da ne dodiruje dio. Ispravite prednagib ili bočni nagib, ili podijelite i preusmjerite prolaze gdje sklop ne može proći uz bok bez dodira. Postavite sigurnosnu visinu i visinu povrata tako da se pomaci brzim hodom i promjene orijentacije izvode podalje od preostalog pripremka, dijela i naprava. Ponovno generirajte putanju alata i prije postprocesiranja ili obrade provjerite da ispravljena operacija nema upozorenja o udaru drške, brzom hodu u pripremak, udaru pri zakretanju ili zarezivanju alata u dio. Program s orijentiranim alatom koji simulacija pripremka prijavi kao "not judged" nije prošao sigurnosnu provjeru; pogledajte [Provjere](@/guide/multi-axis/checks.md).

**Česta odbijanja:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (nema izvodnica: ploha je u svim smjerovima približno jednako zakrivljena); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (okomite stijenke: to je posao za petoosno konturno glodanje); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (izvodnice se zakreću preko područja); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (mreža je pregruba da bi se izvodnice igdje vidjele).

Svako izlazno podizanje s polegnutim alatom dokazuje se točnom udaljenošću do volumena koji alat prebriše. Povrat brzim hodom koji se ne može podići ravno uvis najprije odlazi duž normale u točki dodira.

## Napredno glodanje bokom alata (Advanced Swarf)

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Prikaz uzastopnih grubih i finih prolaza duž pravčastog boka.](../../../operation-paths.svg#AdvancedSwarf)

**Namjena:** glodanje bokom alata od grubog prema finom. Svaki prolaz grube obrade dopušta četverostruko veću visinu šiljka i udvostručuje razmak; posljednji prolaz reže na navedenu visinu šiljka. Odaberite ga umjesto običnog glodanja bokom alata kada bi jedan prolaz odjednom skidao previše.

Postavke su kao kod glodanja bokom alata, uz **Pass count** na kartici Prolazi: 2 na novoj operaciji, od 1 do 4 (ploča ograničava vrijednost na taj raspon). Odbijanja su kao kod glodanja bokom alata.

## Rotacijsko konturno glodanje

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Prikaz prstenastih prolaza oko prilagođene rotacijske osi.](../../../operation-paths.svg#RotaryContour)

**Namjena:** završna obrada tokarenog obratka prstenastim prolazima oko njegove osi, s orijentacijom alata koja se određuje od radijalnog smjera. Os slijedi postavku **Rotation axis** operacije, inače postavljeni stroj, a inače se prilagođava modelu. Odaberite je za dio koji stoji na svojoj osi; polegnuta šipka posao je za rotacijsko paralelno glodanje. Ikone rotacijskog konturnog glodanja i rotacijskog paralelnog glodanja na alatnoj traci pokazuju tu razliku: uspravna os dijela Z i vodoravna os dijela X.

**Odabir:** ništa.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Vrh Z / Dno Z | preslikano na položaje duž prilagođene osi: Vrh gdje obrada počinje, Dno gdje završava |
| Visine | Sigurnosni polumjer | isključeno; dok je uključeno, polumjer određuje brze hodove i spojne pomake, a uz Clearance Z stoji napomena. Držite Clearance Z iznad obratka: vrijednost ispod njega može promijeniti program. Top Z i Bottom Z ostaju: to su položaji duž osi |
| Prolazi | Prednagib / bočni nagib / najveći nagib | 0 / 0 / 90, mjereno od radijalnog smjera |
| Prolazi | Visina šiljka | 0.05: položaji se nižu prema zakonu visine šiljka |
| Prilaz / odmicanje alata (Lead in / Lead out) | Prilaz/odmicanje alata (Lead in/out) / polumjer luka prilaza (Lead arc radius) | None: radijalno poniranje pri ulazu i radijalno odizanje pri izlazu (Tangential unaprijed upisuje polumjer 2 mm) |
| Posmaci | Posmak / posmak poniranja / istosmjerno glodanje | 1200 / 300 / uključeno |

**Lead in / Lead out.** Kada je **Lead in/out** postavljeno na **Tangential**, svaki prolaz (na Rotary Contour svaki prsten) u koji se ulazi radijalnim poniranjem dolazi na dio po polukrugu koji određuje **Lead arc radius**, tangencijalnom na prolaz u njegovoj početnoj točki. Svaki prolaz koji se napušta radijalnim odizanjem izlazi po zrcaljenom polukrugu. Krug leži u ravnini koju čine prolaz i radijalni smjer, pa poniranje staje na udaljenosti od dva polumjera od dijela. Alat tijekom prilaza ili odmicanja zadržava istu orijentaciju, pa se rotacijska os ne okreće. Svaki prilaz i svako odmicanje provjerava se prema dijelu istom provjerom zračnosti kugle kao i prolazi te mora ostati ispod polumjera povrata alata. Kada je na Rotary Parallel zadano **Stock to leave**, provjera računa s kuglom, drškom i držačem alata uvećanima za tu vrijednost, pa i prilaz i odmicanje čuvaju dodatak za obradu. Kada na Rotary Parallel postoje stavke **Do not touch**, svaki prilaz i svako odmicanje mora poštivati i njihovu zračnost. Uz alat koji ne reže u središtu ne zapisuje se prilaz koji bi ponirao u pripremak. Prilaz ili odmicanje koje ne prođe provjeru izostavlja se: taj prolaz zadržava svoje poniranje ili odizanje, a napomena navodi prolaz i razlog. Napomene navode i broj zapisanih prilaza i odmicanja. Spojni pomak koji nije radijalan ne dobiva prilaz ni odmicanje, na primjer aksijalni spojni pomaci dijela koji stoji uspravno bez radijalnih visina. Polumjer koji nije broj veći od 0 odbija se, a poruka ga imenuje. Na Rotary Parallel prilaz ili odmicanje Tangential također se odbija, uz poruku koja ga imenuje, s ravnim vretenastim glodalom ili torusnim glodalom ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), kao i zajedno s postavkom **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): isključite prilaz i odmicanje za razine grube obrade ili ostavite dubinu reza praznom. **None** je program bez prilaza i odmicanja, nepromijenjen.

**Resolved rotation axis.** Na kartici **Passes** operacije Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided prikazuju **Resolved rotation axis** i izvor te osi (**Stated by operation**, **Stated by machine** ili **Fitted from model**), **Axis point (setup frame)** i **Axis direction**. Ti retci čitaju trenutačni nacrt i koriste isti mehanizam određivanja osi kao i generiranje. Prikazuju **Unavailable** kada taj mehanizam ne može dati pravac.

**Uobičajena odbijanja:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (normale modela nemaju zajedničku os rotacije - tokareni obradak posao je za rotacijsku os; slobodnu formu završno obradite petoosnim vrstama operacija); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (svaka os jednako odgovara ovom modelu - posvuda je jednako zakrivljen; kupolaste površine posao su za petoosno konturno glodanje ili paralelne prolaze); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (os obratka leži vodoravno na radnom stolu - položena šipka završno se obrađuje prolazima duž nje: Rotary Parallel).

**Dio koji nije rotacijsko tijelo.** Na zadanom pravcu rotacije (vlastitoj osi operacije ili osi stroja) Rotary Contour prstenovima završno obrađuje ovalan dio, dio s režnjevima ili dio sa zaravnima. Na svakom aksijalnom položaju kugla jednom obiđe dio, spuštena na njega po radijalnom smjeru, a provjera prijeđenog volumena kugle dokazuje svaki pomak. Prsten se zaustavlja ondje gdje radijalno postavljena kugla ne može dovršiti obradu: na plohi na ekvatoru kugle, na području tanjem od kugle ili ondje gdje su navedena drška ili držač alata unutar 0.5 mm od dijela. Napomena navodi svaku vrstu zaustavljanja s njezinim aksijalnim položajima i materijalom koji je ondje ostao. Verifikacija ne prijavljuje prolaz koji nedostaje, stoga taj preostali materijal završno obradite drugom operacijom. Na takvom dijelu nagib unaprijed, bočni nagib, radijalni pojas, odabrane plohe i stavke Do not touch odbijaju se, a poruka ih imenuje. Svaki zatvoreni prsten okreće os A za jedan puni okret u istom smjeru, pa se A nastavlja namatati, prsten za prstenom, a sljedeća operacija je odmata. To produljuje vrijeme ciklusa: uz brzinu osi A od 360 stupnjeva u minuti svaki prsten traje najmanje jednu minutu. Napomena programa navodi broj punih okreta osi A.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Visinski valjci rotacijskih vrsta

Visina koja je polumjer oko osi rotacije prikazuje se u 3D pogledu kao prozirni valjak oko te osi. Ima boju svoje visine (Clearance, Retract, Top, Bottom), krug na svakom kraju, crte po duljini, svijetlu ispunu i oznaku s nazivom. Počinje malo prije pripremka i završava malo iza njega. Bez pripremka proteže se duž modela.

- Na Rotary Contour, Rotary Parallel i Rotary Offset valjak stoji ondje kuda ide **vrh alata**. Visina bez polumjera je koordinata Z i prikazuje se kao ravna ravnina. Dok je **Clearance radius** uključen, brzi hod koristi taj polumjer, a ne Clearance Z iznad njega na stranici.
- Na Rotary Parallel uz **Stock to leave** brzi hodovi i spojni pomaci udaljeni su od valjka prema van za iznos dodatka za obradu. Na primjer, uz dodatak od 0.5 mm, valjak Clearance na 16.2 mm ima brze hodove na 16.7 mm.
- Na Rotary Flow i Rotary Guided valjak stoji ondje kuda ide **središte kugle**. Oznaka s nazivom i legenda visina navode "(ball center)" (središte kugle).
- Na Rotary Contour i Rotary Parallel spojni pomaci preskaču na manjem od dvaju polumjera. Ako ondje postavite Retract iznad Clearance, njegov se valjak prikazuje na polumjeru Clearance.
- Valjak prati vrijednost dok je uređujete. Legenda visina prikazuje vrijednost s oznakom "R".
- Klik prolazi kroz valjak do dijela. Valjak ne mijenja nijednu putanju alata.
- Ako pogled ne prikazuje valjak, os ili polumjer ne mogu se očitati. Na primjer, za "Stock OD" potreban je pripremak.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Prikaz prolaza duž šipke na uzastopnim rotacijskim položajima.](../../../operation-paths.svg#RotaryParallel)

**Namjena:** završna obrada tokarene šipke prolazima duž njezine prilagođene osi, raspoređenima po opsegu. Odaberite ovu operaciju za šipku koja leži na radnom stolu.

Postavke su kao kod Rotary Contour (uključujući napomenu uz **Clearance radius** na kartici Heights), a uz njih i **Stepover** (Auto: prema zakonu visine šiljka, po opsegu; vrijednost koju sami upišete je razmak po opsegu). Njezine se visine čitaju kao polumjeri oko osi šipke. 3D pogled prikazuje postavljeni polumjer kao prozirni valjak (pogledajte [Visinski valjci](#height-cylinders-of-the-rotary-kinds)).

**Alat.** Kuglasto glodalo, ravno vretenasto glodalo ili torusno glodalo. Posljednja dva slijede prolaze kugle, pri čemu se svaka točka pomiče prema van dok stvarno glodalo ne nalegne na dio.

> Program s ravnim vretenastim glodalom ili torusnim glodalom **još se ne može postprocesirati**. Provjera pronalazi zarezivanje stvarnog glodala u dio, ali ne mjeri materijal koji glodalo ostavlja, pa se postprocesiranje odbija. Za dio koji želite rezati koristite kuglasto glodalo.

S ta dva alata operacija odbija sljedeće i pritom to imenuje:

- dio koji nije okrugao;
- dodatak za završnu obradu;
- stavke **Do not touch**;
- kut nagiba alata unaprijed ili unatrag;
- odabrane plohe;
- radijalnu gornju ili donju visinu;
- pripremak koji se nastavlja preko nekog kraja modela;
- alat koji ne reže u svom središtu, ondje gdje bi mu trebao kosi ulaz u materijal.

**Stock to leave** na kartici Passes (mm, zadano 0) ostavlja na dijelu radijalni dodatak za obradu, kao na Rotary Flow (ondje pogledajte [Stock to leave](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Dubina reza na Rotary Parallel

**Stepdown (radial)** na kartici Passes (mm, zadano prazno) izvodi grubu obradu šipke po razinama istim prolazima kojima se ona završno obrađuje, kao na Rotary Flow (za razine, preskočeno gibanje kroz zrak, valjke spojnih pomaka i **Max passes** pogledajte [Dubina reza na Rotary Flow](#stepdown-on-rotary-flow)). Razlike su sljedeće:

- Prolazi se planiraju jednom, uz vrijednost **Stock to leave** te operacije. Svaka razina zadržava te prolaze izvan vlastitog valjka oko osi rotacije, pa je svaka razina raster završne obrade, odignut ondje gdje se dio nalazi unutar valjka.
- Pri preskakanju gibanja kroz zrak pripremak se uzima kao valjak oko pripremka stezanja, a ne položaj po položaj. Zato se nad stupnjevanom šipkom više gibanja kroz zrak izvodi radnim posmakom nego na Rotary Flow, nikad manje. Uz nagib unaprijed ili unatrag, pomaci koje je razina iznad već izrezala ponovno se izvode radnim posmakom.
- Svaka razina ulazi po polumjeru u svaki raspon koji reže. Zato je za dubinu reza potrebno kuglasto glodalo koje reže u središtu: alat koji mora ulaziti po rampi odbija se, a poruka ga imenuje.
- Niz razina uzima svoj vrh iz pripremka stezanja, a dno iz dijela. Ako na kartici Heights sami upišete radijalnu vrijednost za **Top** ili **Bottom**, ona se odbija, a poruka je imenuje; Z pojas (Top i Bottom za Part Z) i dalje ograničava prolaze duž šipke. Uz odabrane plohe rez svake razine ostaje unutar područja odabranih ploha.
- Stavke **Do not touch** zaobilaze se samo pri obradi u jednom prolazu. Dubina reza s bilo kojom takvom stavkom odbija se uz poruku koja navodi tu stavku: uklonite stavke ili ostavite dubinu reza praznom. Ni dio koji nije rotacijsko tijelo (prolazi s omatanjem) ne prihvaća dubinu reza.
- Svaka se razina provjerava u odnosu na dio s planiranim kuglastim glodalom. Uz stijenku okrenutu poprečno na radijus (bok utora za klin), razina koja bi se morala odmaknuti prema van u samu stijenku odbija se uz poruku koja je navodi i nikada se ne reže.
- Prazno polje daje isti program kao prije, a datoteka projekta ne zapisuje te ključeve. Putem MCP-a zadajte `stepdown` i `max_passes` u `params` naredbe `add_operation` ili `edit_operation`. Dubina reza koja nije veća od 0, vrijednost Max passes manja od 1 ili vrijednost Max passes bez dubine reza odbija se kada je primijenite ili otvorite datoteku.

**Česta odbijanja:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour"; "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it"; "Rotary Parallel: a stepdown needs the setup's stock ..."; "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..."; "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..."; "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..."; "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..."; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (isto s "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty".

**Do not touch** na **Geometry > Boundary** štiti plohe modela ili lance bridova, kao kod operacije 3D Finish (pogledajte [Rotary Guided](#rotary-guided) za način na koji se prolazi zaustavljaju kod njih).

## Rotary Offset

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Prikaz prolaza grube obrade koji se omataju oko tokarenog obratka.](../../../operation-paths.svg#RotaryOffset)

**Namjena:** gruba obrada tokarene šipke omatanjem: svaka razina skida s površine jedan radijalni sloj dostave, a prolazi su raspoređeni oko šipke. Odaberite je za grubu obradu prije operacije Rotary Contour ili Rotary Parallel.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Vrh Z / Dno Z | položaji duž prilagođene osi; razine izvode grubu obradu samo između njih |
| Visine | Sigurnosni polumjer | isključeno; dok je uključeno, redak Clearance Z je skriven: Rotary Offset ne čita Clearance Z, a njegova se vrijednost vraća kada se radijus isključi. Top Z ostaje: to je položaj duž osi |
| Visine | Dubina reza (radijalno) | 5 |
| Prolazi | Bočni pomak | 3, u razvijenoj duljini luka oko šipke |
| Prolazi | Dodatak za obradu | 0 |
| Prolazi | Strategija | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Prolazi | Prednagib / bočni nagib / najveći nagib | 0 / 0 / 90 |
| Prolazi | Tolerancija | 0.05 (dopušteno odstupanje za verifikaciju) |
| Prilaz / odmicanje alata (Lead in / Lead out) | Ulaz alata | Plunge, prema dolje po radijusu (također Ramp, Helix, Arc) |
| Prilaz / odmicanje alata (Lead in / Lead out) | Kraj razine | Ravno podizanje (također Arc) |

**Ulaz alata i kraj razine.** Kada je **Entry** postavljeno na **Plunge**, svaka razina počinje uranjanjem prema dolje po radijusu u pripremak. **Ramp** i **Helix** spuštaju se u svaku razinu duž reza ili oko provrta. Kut rampe i kut zavojnice stvarni su kutovi na vrhu alata, na radijusu svake razine, a ne na razmotanoj plohi, pa nijedan dio ulaza nije strmiji od kuta koji ste zadali (središte kugle, koje je dalje prema van, ima blaži nagib). Zavojnica zadana svojim korakom zadržava taj pad po okretaju. Ramp bez vlastitog kuta ide cik-cak pod kutom rampe s razine na razinu. Kada je **Entry** postavljeno na **Plunge**, ništa se ne preslikava: spojni pomak između razina Keep down koji se po rampi spušta duž prstena zadržava svoj kut rampe s razine na razinu kako je izmjeren na razmotanoj plohi. Kada je **Level end** postavljeno na **Arc**, svaka razina završava lukom od četvrtine kruga koji se diže duž njezina zadnjeg reza, umjesto ravnim podizanjem. Njegov je radijus jednak radijusu luka ili promjeru alata kada radijus luka nije zadan.

Svaki ulaz i svako odmicanje alata moraju stati u područje koje je razina očistila, ispod sigurnosnog radijusa, i ne smiju dolaziti preblizu dijelu u programu s nagnutim položajima alata. Gdje neko od toga ne stane, ta razina zadržava poniranje ili ravno podizanje. Redak statusa navodi razinu po njezinu radijusu i daje razlog, na primjer "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Ako ulaz ili odmicanje alata dođe preblizu dijelu u programu s nagnutim položajima alata (kugla ili alat iznad nje duž svojeg položaja, nagnut uz bilo koji nagib prema naprijed ili bočni nagib: njegov rezni dio, drška i držač alata na vlastitim promjerima, ili nacrtani vrat alata i modelirano tijelo držača alata ako ih alat ima), sve razine koriste poniranje i ravno podizanje, a redak statusa navodi zašto. Taj se program provjerava na isti način; ako ni on ne prođe, operacija se odbija uz oba razloga. **Level end: Arc** dostupno je samo za Rotary Offset. Putem MCP-a to je parametar operacije `links.approach.level_exit_arc` (`true` za luk). Datoteka projekta zapisuje taj ključ samo kada je luk uključen.

Kada je **Strategy** postavljeno na **Zigzag**, svaka razina dovršava svoje stijenke zatvarajućim prstenom. Time se uklanjaju neravnine (cusp) između krajeva redova na ravnim ploštinama i drugim stijenkama okomitima na redove. Prsten koji obuhvaća puni okretaj preskače udvojene bridove šava, pa istu liniju šava ne reže dvaput. Granica obrade koja ne prelazi preko šava zatvara se normalno. Pregledajte generiranu putanju alata; ovo ne mijenja dolje navedena odbijanja zbog šava za Adaptive.

Omatanje otvara dio duž jednog šava. Kada nijedan kut šava ne prolazi slobodno pokraj značajki dijela, na primjer na stupnjevanom bubnju iz STEP datoteke s džepom omotanim u njegovu vanjsku površinu, omatanje postavlja šav ravno preko glatkog pojasa vanjske površine ili čelnog poklopca, po sredini najšireg takvog pojasa, dalje od svih značajki. Dio se odbija samo kada neka značajka ide cijelim krugom, tako da je svaki kut siječe.

**Česta odbijanja:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)"; "at every angle the seam could take (a feature all the way round), ..."; "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..."; "the wrapped work has no radial extent to rough"; "the height window leaves no station of the work to rough".

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Prikaz prolaza koji prate tok i postupno prelaze između dva odabrana zavojita brida na tokarenom rotoru.](../../../operation-paths.svg#RotaryFlow)

**Namjena:** završna obrada zavojitog pojasa na tokarenom dijelu, kao što je bok vijčanog rotora ili utor u obliku spirale, na kontinuiranoj rotacijskoj osi pri obradi u 4 osi. Prolazi postupno prelaze od jednog odabranog vodećeg brida do sljedećeg, pa svaki prolaz prati zavojnicu. Odaberite je kada prstenovi (Rotary Contour) ili ravni prolazi (Rotary Parallel) sijeku pojas pod nepovoljnim kutom.

**Odabiri:** jedan ili više lanaca bridova na kartici Geometry: bridovi pojasa. Nema Top Z ni Bottom Z: odabrani lanci omeđuju pojas. Odabrani lanci čitaju se kao jedan uređeni skup:

- Dva lanca obrađuju jedan pojas između sebe.
- Tri ili više lanaca obrađuju po jedan pojas za svaki susjedni par. Zajednički granični lanac reže se jednom, a ne dvaput.
- Jedan zavojiti lanac obrađuje puni okretaj: njegov je drugi brid sljedeći zavoj istog lanca.
- Lancem koji je usmjeren suprotno od svojeg para prolazi se unatrag, a napomene to navode. Ne morate preokrenuti odabir.

Rotary Flow odbija skup vodilica u kojem se bilo koja dva vodeća lanca dodiruju ili križaju, a ne samo susjedni. Poruka o odbijanju navodi obje vodilice i točku križanja.

**Rotation axis.** Os je zadana, a ne samo prilagođena: to je vlastita os operacije, a inače rotacijska os stroja kroz nultočku obratka. Ako nema nijedne od njih, os se prilagođava modelu kao za Rotary Contour.

Zadana os ne zahtijeva rotacijski oblik. Koso odrezan cilindar (jedan kraj odrezan okomito na os, drugi pod kutom), vijčani rotor, ovalni ili režnjasti dio i dio s D-presjekom prihvaćaju zadani pravac, bilo da je to vlastita os operacije ili pravac rotacijske osi stroja. Provjera čita sam zadani pravac, a nikad ponovno prilagođenu os. Kad pouzdana prilagodba osi dijelu leži na istom pravcu, zadani se pravac prihvaća. Kad pouzdana prilagodba leži na drugom pravcu, operacija se odbija porukom koja navodi vlastitu prilagođenu os dijela i traži da poravnate dio, a zadani se pravac nikad ne zamjenjuje bez obavijesti. Dio bez pouzdanog rotacijskog oblika (slobodni oblik) prihvaća prvi zadani pravac. Na dijelu koji je rotacijski oblik s nekoliko značajki na krajevima, kao što je kosa završna ravnina, provjera dopušta manjinu ploha koje odstupaju. Kugla dopire do udubljenja režnjastog dijela, a provjera prebrisanog volumena kugle i dalje dokazuje svaki generirani pomak prema svakom trokutu mreže. Ostale rotacijske vrste operacija i dalje odbijaju dio koji nije rotacijski oblik.

**Maknite rez s vrha alata.** Na svom se vrhu kuglasto glodalo vrti gotovo bez ikakve brzine rezanja, pa trlja umjesto da reže. Ovaj redak na kartici Passes pomiče rez sa središnje linije alata jednom od dviju metoda koje obavljaju isti posao. Odaberite jednu u padajućem izborniku; ispod nje prikazuju se samo retci te metode, uz jedan redak koji kaže što ona radi na stroju:

- **Off** (zadano): alat stoji iznad osi i reže svojom središnjom linijom.
- **Tilt the tool**: retci **Tool lead angle**, **Side tilt angle** i **Max tilt**. Alat se otklanja od radijalnog smjera za zadane kutove; **Max tilt** je stožac do kojeg se nagib smije otvoriti i ne ograničava ništa drugo. Na stroju s dvije rotacijske osi obje se gibaju kako bi zadržale nagib. Na stroju s jednom rotacijskom osi (4-osni okretni stol) kut prednjačenja zakreće alat oko te rotacijske osi i naginje ga na stranu na koju se svaki prolaz okreće oko osi; prolaz koji ide uzduž osi ili koji se okreće u oba smjera (vodilica u obliku slova S) odbija se pri generiranju porukom koja ga imenuje, a isto tako i bočni nagib, koji naginje alat prema rotacijskoj osi. Na tokarsko-glodačkom centru čija je jedina rotacijska os C os glavnog vretena, oznaka C drži pogonjeni alat na njegovu radijalnom položaju, pa se svaki nagib odbija pri generiranju porukom koja ga imenuje. Alat zauzima nagnuti položaj prolaza u zraku, iznad dijela, i u tom položaju ponire.
- **Shift the tool**: redak **Lateral shift**. Alat ostaje uspravan, u radijalnom smjeru, a kugla stoji toliko pokraj osi, tako da reže njezin bok, a ne vrh: pozitivna vrijednost znači prednju stranu (-Y stroja, na osi A oko +X), a negativna stražnju. Visine i dalje znače radijalnu komponentu. Pomak zahtijeva zadanu os (vlastitu os operacije ili rotacijsku os stroja); s prilagođenom osi on se odbija jer prilagođena os nema ni prednju ni stražnju stranu. Pomak koji je prevelik da bi kugla dosegnula dio odbija se porukom koja ga imenuje.

Promjena metode u padajućem izborniku ne mijenja nijednu vrijednost: stara metoda ostaje u programu dok ne postavite vrijednost nove, a tada se stara stavlja na stranu. **Off** postavlja obje metode na 0; dok stranica ostaje na toj operaciji, ponovni odabir metode vraća njezine vrijednosti. Projekt u kojem su zadani i nagib i pomak (spremljen prije nego što su se međusobno isključivali ili postavljen preko MCP-a) prikazuje izbor kao onaj koji treba ispraviti, s otvorenim retcima obiju metoda, a generiranje ga odbija: "Rotary Flow: lead/side tilt and shift both set; pick one" (zadani su i nagib i pomak; odaberite jedno). Postavite jedno od njih na 0 ili odaberite metodu koju želite zadržati.

**Alat.** Kuglasto glodalo, ravno vretenasto glodalo ili torusno glodalo. Posljednja dva prate prolaze strategije Flow izračunate za kuglasto glodalo: svaka se točka pomiče prema van uzduž osi alata dok stvarni rezni alat ne nalegne na dio. Na ravnoj plohi alat stoji okomito na ravninu, kao i u položaju kuglastog glodala, i prelazi je u jednom pomaku.

> Program s ravnim vretenastim glodalom ili torusnim glodalom **još se ne može postprocesirati**. Provjera pronalazi zarezivanje stvarnog glodala u dio, ali ne mjeri materijal koji glodalo ostavlja, pa se postprocesiranje odbija. Za dio koji želite rezati koristite kuglasto glodalo.

S ta dva alata operacija odbija sljedeće i pritom to imenuje:

- dodatak za završnu obradu;
- dubina reza;
- prilaz ili odmicanje prolaza (pass lead): "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (pomaci prilaza i odmicanja prolaza planirani su i dokazani za kuglasto glodalo, a za ravno ili torusno glodalo još nisu dokazani – postavite pass lead na none);
- kut nagiba alata unaprijed ili unatrag;
- poprečni odmak;
- stilovi spajanja **Spiral** i **Spiral lap** (upotrijebite **Lift**).

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni polumjer | 25 iznad vrha pripremka, čita se kao radijus do središta kugle oko osi; prikazuje se kao [cilindar](#height-cylinders-of-the-rotary-kinds) |
| Visine | Radijus povrata | isključeno: spojni pomaci na sigurnosnom radijusu |
| Prolazi | Os rotacije | prema stroju |
| Prolazi | Maknite rez s vrha alata | Off: kugla stoji iznad osi |
| Prolazi | Dodatak za obradu | 0: kugla ide po samom dijelu |
| Prolazi | Dubina reza (radijalno) | Jedan prolaz: cijela dubina u jednoj razini (pogledajte [Dubina reza na Rotary Flow](#stepdown-on-rotary-flow)) |
| Prolazi | Najveći broj prolaza | Bez ograničenja; prikazuje se kad je zadana dubina reza |
| Prolazi | Bočni pomak | Auto: prema zakonu visine šiljka; zadana vrijednost je razmak na krajnjem vanjskom radijusu pojasa |
| Prolazi | Način spajanja | Lift |
| Prolazi | Kut prednjačenja / bočni nagib / najveći nagib (Tilt) | 0 / 0 / 90 |
| Prolazi | Bočni odmak od osi (Shift) | 0 |
| Prolazi | Visina šiljka | 0.05: dopuštena visina šiljka između prolaza |
| Prilaz / odmicanje alata (Lead in / Lead out) | Tangencijalni ulaz i izlaz | isključeno: radijalno poniranje na svaki prolaz i radijalno podizanje s njega; uključeno: radijus u mm (2 pri uključivanju) |
| Posmaci | Posmak / posmak poniranja / istosmjerno glodanje | 1200 / 300 / uključeno |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Dodatak za obradu kod rotacijskih vrsta operacija s kuglom

**Stock to leave** na kartici Passes (mm, zadano 0) ostavlja materijal na dijelu za kasniji prolaz. Jednako je na operacijama Rotary Flow, Rotary Guided i Rotary Parallel. Središte kugle stoji za toliko dalje od dijela, uzduž normale na površinu: operacija planira kuglu radijusa `r + stock to leave` na dijelu. Zaustavljanja na strmom kraju, zaustavljanja na tankom kraju i zaštite prebrisanog volumena kugle računaju se za tu veću kuglu, pa svaki pomak zadržava dodatak za obradu. NC program i dalje navodi vrh stvarne kugle.

- Upotrijebite ga za grubu ili poluzavršnu obradu velikom kuglom, a zatim obavite završnu obradu istom vrstom operacije i manjom kuglom uz 0.
- Verifikacija ocjenjuje program prema dijelu uvećanom za dodatak za obradu. Dodatak za obradu ne prijavljuje se kao preostali materijal. Kugla koja zađe u dodatak za obradu znači neželjeno zarezivanje. Visina šiljka između prolaza mjeri se za stvarnu kuglu na uvećanoj površini, pa je šiljak onaj koji ostavlja stvarna kugla.
- Ograničenje bočnog pomaka je ono za stvarnu kuglu. Bočni pomak koji je prevelik za stvarnu kuglu uz 0 odbija se i uz dodatak za obradu.
- 0 daje isti program kao i prije, a datoteka projekta ne zapisuje taj ključ.
- Negativna vrijednost odbija se kad je primijenite ili kad otvorite datoteku. Vrijednost toliko velika da uvećana kugla nema konačnu veličinu odbija se pri generiranju.
- Napomene (Notes) navode dodatak za obradu.
- Sigurnosni radijus i radijus povrata radijusi su do središta kugle, pa se ne mijenjaju. Na Rotary Parallel to su radijusi do vrha alata: brzi hodovi i spojni pomaci tada stoje dalje prema van za dodatak za obradu.
- Na Rotary Parallel zadani radijalni pojas ograničava rez: prolazi uz dodatak za obradu ostaju između zadanih vrijednosti Top R i Bottom R. Ako prolaz ne može ostati u pojasu, operacija se odbija i navodi se pomak. Na Rotary Guided pojas je zadan u radijusima do središta kugle, pa ga dodatak za obradu ne mijenja.
- Sljedeća operacija ocjenjuje se prema deklariranom pripremku, a ne prema pripremku koji je ostavio prolaz s dodatkom za obradu. To je sigurno, ali sljedeća operacija može prijaviti spojni pomak ili držač alata u materijalu pripremka koji je već uklonjen.

<a id="stepdown-on-rotary-flow"></a>

### Dubina reza na Rotary Flow

**Stepdown (radial)** na kartici Passes (mm, zadano prazno) izvodi grubu obradu pojasa po razinama, istim uzorkom toka kojim se obavlja i njegova završna obrada. Svaka je razina uzorak završne obrade koji se drži izvan cilindra oko osi rotacije:

- Cilindar prve razine leži za jednu dubinu reza unutar vanjskog radijusa pripremka stezanja. Svaka sljedeća razina drži se još jednu dubinu reza dublje. Posljednja je razina sam uzorak završne obrade, uz vlastitu vrijednost **Stock to leave** te operacije (ili na dijelu kad je ta vrijednost 0).
- Gdje dio leži unutar cilindra neke razine, ta razina ide po cilindru. Gdje dio strši izvan njega, razina ide po dijelu. Stoga ni na jednom mjestu nijedna razina ne reže više od jedne dubine reza ispod razine iznad nje, mjereno radijalno. To vrijedi u utoru preuskom za gornje razine jednako kao i na otvorenom promjeru.
- Svaka se razina provjerava prema dijelu uvećanom za dodatak za obradu, po istom zakonu kao kod postavke Stock to leave. Verifikacija uklanja materijal pripremka pomak po pomak, pa se drška i držač alata svake razine provjeravaju prema pripremku koji su ostavile razine prije nje.
- **Gibanje kroz zrak se preskače.** Pomak pri kojem cijeli alat ostaje izvan pripremka ne izvodi se radnim posmakom. Pomak koji je razina iznad već izrezala također se ne izvodi ponovno radnim posmakom. Uz način spajanja **Lift** prolaz se reže po odsječcima koji stvarno režu. Između dva odsječka alat se povlači na spojni cilindar, rotacijska os se zakreće i alat ponire, kao između dva prolaza. Razina koja ništa ne reže izostavlja se.
  - Pripremak se čita oko osi, položaj po položaj: stupnjevana šipka ili šipka u kojoj je ranija gruba obrada ostavila utor ili ravnu plohu čita se onakva kakva jest, a ne kao cilindar oko nje. Svaki trokut mreže pripremka računa se prema svom krajnjem vanjskom kutu, jer je mreža okrugle šipke mnogokut od tetiva, a stvarna šipka dopire do kutova. Zato se ravne strane četvrtastog ili šesterokutnog pripremka po vlastitoj širini računaju prema svojim kutovima.
  - Provjera uzima u obzir cijeli alat duž pomaka: kuglu, spiralne žljebove, dršku i držač alata (kako ih navodi biblioteka alata; ništa iznad držača alata). Uz prednji ili bočni nagib alat se otklanja od radijalnog smjera, pa pomak preko niske stepenice ipak može zahvatiti visoku stepenicu pokraj nje spiralnim žljebovima ili drškom. Takav se pomak reže.
  - Bez prednjeg i bez bočnog nagiba, pomak se smatra pomakom razine iznad kada oba središta njegove kugle leže izvan valjka te razine. Uz prednji ili bočni nagib položaj alata ovisi o smjeru gibanja, pa se pomak smatra pomakom razine iznad samo kada je neka razina iznad izvela potpuno isti pomak: iste vrhove i iste položaje alata.
  - Mreža pripremka mora biti zatvorena. Ako nije, dubina reza uzima valjak oko nje, a Notes to navode.
  - Ono što su uklonile ranije operacije glodanja istog stezanja također je zrak: indeksirana (3+2) gruba obrada, rotacijska gruba obrada ili 3-osna, monolitnim vretenastim glodalom, torusnim glodalom ili kuglastim glodalom. Notes navode koliko je operacija očitano. Računa se samo ono što ti alati sigurno izrežu, nekoliko stotinki milimetra unutar njihovih putanja alata. U slučaju sumnje pomak se izvodi kao rezni.
  - Alat se očitava prema svojim brojčanim vrijednostima (promjer, kutni radijus, duljina rezne oštrice), a ne prema nacrtanom obliku rezača.
  - Ciklusi za provrte, tokarenje, alati s izmjenjivim pločicama, potisnute operacije, članovi mape niza i putanje alata s kompenzacijom u upravljačkoj jedinici ne uzimaju se u obzir. Ne uzima se u obzir ni operacija koja još nije generirana. Dubina reza u mapi niza ne uzima u obzir nijednu raniju operaciju.
  - Ništa se ne uzima u obzir kada program dopušta da upravljačka jedinica zaglađuje ili stapa putanju alata: **Smoothing** uključen u opcijama postprocesora aktivnog stezanja ili vlastitog stezanja operacije s dubinom reza (bez obzira na vrstu ranije operacije); Fanuc s funkcijom AI contour control; LinuxCNC s upravljanjem putanjom alata G64 P (njegova zadana vrijednost); Tormach PathPilot, Mach3, Mach4 i TinyG, čija zaglavlja uvijek upisuju G64; datoteka skripte postprocesora, ili postprocesor koji ovdje nije naveden, ili uređena kopija isporučenog postprocesora. Kako bi dubina reza uzela u obzir ranije rezove, koristite LinuxCNC s upravljanjem putanjom alata G61 ili postprocesor koji ne upisuje nijednu riječ za stapanje.
  - Postprocesor ili opcije postprocesora koji se biraju tek pri postprocesiranju (`cam.post` u skripti, ili `--cps` i `--post-option` u naredbenom retku) provjeravaju se tada. Ako oni stapaju putanju alata, a dubina reza je uzela u obzir ranije rezove, postprocesiranje se odbija i navodi se ta dubina reza. Odaberite taj postprocesor i te opcije za stezanje i ponovno generirajte dubinu reza: tada ona reže taj zrak.
  - Ništa što je izrezano prije sonde koja postavlja nultočku obratka ne uzima se u obzir: sonda pomiče koordinatni sustav. Potisnuta sonda ne postprocesira se i ne pomiče ništa.
  - Za korekcije duljine i trošenja alata te zaglađivanje koje upravljačka jedinica primjenjuje prema vlastitim postavkama smatra se da ih je postavio operater, kao i za svaku drugu operaciju. Na upravljačkoj jedinici koja prema zadanim postavkama zaglađuje (na primjer Haas sa zadano uključenim G187 ili Fanuc čiji je AI contour control zadan parametrom) to isključite ili nemojte koristiti dubinu reza nakon ranijih operacija.
  - Zrak koji je dublji nego što ga spiralni žljebovi kugle mogu dosegnuti ne preskače se.
  - Kada se ranija operacija promijeni, premjesti u programu ili potisne, ili kada se promijene postprocesor, njegove opcije ili **Smoothing**, dubina reza postaje zastarjela: ponovno je generirajte.
  - Ako ranije operacije nisu ostavile ništa za rezanje, dubina reza planira se kao da nisu ništa izrezale, a Notes to navode.
- Spojni valjak i sigurnosni valjak po potrebi se podižu tako da kugla prolazi iznad pripremka bez dodira. Notes navode kada su podignuti.
- **Max passes** ograničava broj razina. Pripremak za koji je potrebno više razina odbija se i nikada se ne reže u manje njih. Može se zadati samo uz dubinu reza: vraćanje dubine reza na jedan prolaz briše tu vrijednost.
- Notes navode dubinu reza, razine i njihove valjke, pomake preskočene na svakoj razini i svaku ispuštenu razinu.
- Prazno polje daje isti program kao prije, a datoteka projekta ne zapisuje te ključeve. Putem MCP-a zadajte `stepdown` i `max_passes` u `params` naredbe `add_operation` ili `edit_operation`.
- **Uz stil spajanja sa spiralom** svaka je razina cijela spirala, držana izvan valjka te razine, i alat se unutar razine ne podiže. Zadnja je razina sama spirala završne obrade. Između dviju razina alat odlazi na sigurnosni valjak, zakreće se na novi kut i ponire posmakom poniranja.
  - Zrak se preskače samo prije prvog reza razine i nakon njezina zadnjeg reza. Između njih alat ostaje dolje na radnom posmaku, i ondje gdje je razina iznad već obradila to područje. Notes navode koliko se pomaka svake razine, i koliko milimetara, izvodi posmakom bez preostalog materijala.
  - **Lift** preskače taj zrak, ali se povlači i ponire kod svakog prekida. Na okrugloj šipki u okruglom pripremku ima malo ili nimalo toga za preskočiti, a spirala daje kraći program. Kod ovala ili ravne plohe u okruglom pripremku duboke razine režu samo dio svakog okretaja, a spirala ostatak obilazi posmakom.
  - Svaka razina okreće rotacijsku os u istom smjeru, pa kut osi stalno raste iz razine u razinu.
  - Gdje spirala radijalno uranja niz stijenku, kao u prstenasti utor, svaka razina na istom mjestu uranja dublje od one iznad, a dublje postavljena kugla zahvaća širi kut. Ondje bok kugle može zahvatiti više od jedne dubine reza materijala pripremka, u tankom ostatku uz stijenku, a njezina jezgra nešto više. Na utoru od 3 mm rezanom kuglom od 2.5 mm uz dubinu reza od 1 mm izmjerili smo do 1.06 mm na jezgri i 2.56 mm na boku sa **Spiral**, te 1.13 mm i 2.68 mm sa **Spiral lap**. Svaka razina koja uranja daje upozorenje: operacija prikazuje **Review**, njezina stranica i popis Issues navode razinu, a postprocesiranje nije blokirano. Upozorenje uzima u obzir samo putanju alata, a ne pripremak pokraj uranjanja, pa je oprezno: može navesti razinu čiji bok ostaje unutar jedne dubine reza. Koristite **Lift** ondje gdje je to opterećenje važno: njegovi prolazi ne uranjaju.
- Za dubinu reza potreban je pripremak stezanja. Dubina reza koja nije veća od 0, Max passes manji od 1 ili Max passes bez dubine reza odbija se kada ga primijenite ili otvorite datoteku.

**Ograničenja dubine reza.**

- Razine režu samo pojas. Pripremak pokraj pojasa koji ne obuhvaća cijeli dio ostaje u punoj visini. Drška ili držač alata na dubokoj razini mogu dodirnuti tu stijenku. Verifikacija tada prijavljuje udar drške ili držača alata i blokira postprocesiranje. Upotrijebite pojas koji pokriva pripremak, alat s duljom reznom oštricom ili najprije napravite grubu obradu ostatka.
- Dubina reza ograničava radijalnu dubinu svake razine. Na stijenci koja je nagnuta poprečno na prolaz kugla reže i bočno, kao u svakom prolazu završne obrade. Opterećenje pri rezanju ne provjerava se.
- Prednji ili bočni nagib koji prolaz završne obrade ne može dokazati odbija se na svakoj razini, a poruka ga imenuje.

**Link style.** **Lift**, zadana vrijednost, povlači alat nakon svakog prolaza na spojni valjak i pomiče ga bočno. **Spiral** zadržava alat u rezu. Na punom pojasu, gdje su oba ruba zatvorene petlje koje se susreću unutar bočnog pomaka, pojas je jedna neprekinuta spirala: ulazi na prvom rubu, okreće se samo u jednom smjeru, napreduje za jedan bočni pomak po okretaju i izlazi na drugom rubu. Nema šava, nema spojnog pomaka i nema omatanja duljim putem, pa na šavu ne ostaje neizrezani ostatak. Na otvorenom paru rubova **Spiral** koso prelazi po površini pojasa za jedan bočni pomak u svakom krugu; gdje površina ne može dokazati da je taj prijelaz siguran, ondje ostaje skok **Lift**. **Spiral lap** zadržava taj uzorak kruga i kosog prijelaza, i na punom pojasu. Kada se pojas okreće na osi C s ograničenim hodom, oba se stila spirale odbijaju, a poruka ih imenuje: nemaju spojni pomak s povlačenjem na kojem bi se os C odmotala. Ondje koristite **Lift** ili stroj čija se os C okreće bez ograničenja.

**Tangencijalni prilaz i odmicanje alata.** Kartica Lead in / Lead out ima isti prilaz i odmicanje kao Rotary Guided. Kad su prilaz i odmicanje uključeni, alat više ne uranja ravno na početak svakog prolaza niti se diže ravno s njegova kraja, gdje bi ti tragovi ostali na gotovoj traci. Ulazi po polukrugu zadanog radijusa koji se s prolazom spaja u smjeru njegova gibanja, a izlazi po zrcalnom polukrugu. Krug leži u ravnini koju čine prolaz i radijalni pravac od osi, a alat duž njega zadržava svoj položaj: rotacijska os se ne okreće tijekom prilaza ni odmicanja. S kutom nagiba prema naprijed ili unatrag, ili s bočnim odmakom alata od osi, prilaz i odmicanje također zadržavaju taj položaj. Prilaz ili odmicanje koristi se svugdje gdje se alat diže: na prvi prolaz, između prolaza uz spajanje **Lift**, između traka i s posljednjeg prolaza. Spojni pomak **Spiral** koji ostaje u rezu nema prilaza ni odmicanja: spirala dobiva jedan prilaz alata na nju i jedno odmicanje alata s nje. Gdje se spojni pomak **Spiral** vraća na preskok **Lift**, taj preskok dobiva prilaz i odmicanje. Svaki se prilaz i svako odmicanje provjerava prije zapisivanja, kao i kod operacije Rotary Guided: mora ostati ispod radijusa povlačenja (ili sigurnosnog radijusa), i nijedan dio alata - kugla, spiralni žlijeb, drška i držač alata, svaki na vlastitom promjeru i s vlastitim ravnim krajem - ne smije dotaknuti izradak nigdje duž uranjanja ili podizanja, duž polukruga ni pri zakretanju nagnutog alata u slobodnom prostoru izvan materijala. Prilazi i odmicanja provjeravaju se prema modelu, a ne prema pripremku. Prilaz ili odmicanje koje ne prođe provjeru izostavlja se: taj prolaz zadržava svoje uranjanje ili podizanje, a napomene navode prolaz (prolaz 3 trake 1) i razlog. Posljednja napomena navodi broj zapisanih prilaza i odmicanja. Radijus koji nije veći od 0 odbija se uz navođenje njegova naziva. Prilaz i odmicanje još se ne mogu kombinirati s opcijom **Stepdown** ni s vrijednošću **Stock to leave** većom od 0: svaka se od njih odbija uz navođenje naziva ("the tangential lead is not proved on a stepdown level" (tangencijalni prilaz i odmicanje nisu provjereni na razini dubine reza), "... with a stock to leave" (... s dodatkom za završnu obradu)), jer se prilaz i odmicanje neke razine još ne provjeravaju prema pripremku koji ostavlja razina iznad, a prilaz i odmicanje s dodatkom za obradu još nisu provjereni od početka do kraja kroz cijelu operaciju. Za te prolaze isključite prilaz i odmicanje.

**Česta odbijanja:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (Rotary Flow treba barem jedan odabrani vodeći lanac, a nije odabran nijedan - odaberite jedan zavojni brid za puni okretaj ili dva brida koja omeđuju traku); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (trake između lanaca napreduju u suprotnim smjerovima - odaberite vodeće lance redoslijedom traka duž površine); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (Rotary Flow čita svoju sigurnosnu visinu kao radijus središta kugle oko navedene ... - povećajte je); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (Rotary Flow treba kuglasto, ravno vretenasto ili torusno glodalo); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (za ravno ili torusno glodalo to još nije dokazano); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (pomak zakreće alat po putanji alata koju adrese upravljačke jedinice ne prate, uz kružni prijelaz osi B - neka se izradak okreće oko X ili upotrijebite kuglasto glodalo) (ravno ili torusno glodalo na izratku koji se okreće oko Y, gdje bi zakret alata kružno prebacio `B` preko 180 stupnjeva); "Rotary Flow: a stepdown needs the setup's stock ..." (za dubinu reza potreban je pripremak stezanja); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (potrebno je N razina, a najveći broj prolaza je M - povećajte najveći broj prolaza ili dubinu reza); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes ograničava broj razina dubine reza - zadajte stepdown ili izbrišite max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (razina dubine reza ovdje ne može zadržati spiralu izvan svojeg dna - krivulja prelazi os rotacije; upotrijebite način spajanja Lift ili ostavite dubinu reza praznom).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Primjeri**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Prikaz prolaza koji se protežu duž tokarene šipke, svaki savijen poput odabranog vodećeg brida koji ga usmjerava.](../../../operation-paths.svg#RotaryGuided)

**Namjena:** završna obrada uvijenog ili užlijebljenog izratka na kontinuiranoj 4-osnoj rotacijskoj osi, kao što je pripremak spiralnog svrdla, uvijena šipka ili vijak čiji se uspon mijenja, s prolazima koji se protežu duž izratka. Svaki prolaz prati uvijanje odabranih vodilica, pa alat reže duž spiralnih utora, a ne poprijeko njih. Odaberite je kada ravni prolazi operacije Rotary Parallel sijeku uvijanje pod nepovoljnim kutom ili kada uvijanje duž izratka mijenja smjer.

**Odabir:** jedan ili više lanaca bridova na kartici Geometry: vodilice. Vodilica je brid koji se proteže duž izratka, u jednom smjeru duž osi, u smjeru u kojem idu prolazi: brid na spiralnom utoru, pregib ili šav duž šipke. Nemojte odabrati krajnju petlju ni rub koji obilazi oko izratka. Rotary Flow takve uzima kao stranice svoje trake, ali vodilica to ne može biti: takav se brid vraća unatrag duž osi, a Rotary Guided ga odbija uz navođenje njegova naziva. To kaže prvi redak grupe Selection na kartici Geometry, a njegov opis koji se pojavljuje pri prelasku pokazivačem daje potpuno pravilo.

Lanci sa zajedničkim krajem spajaju se u jednu vodilicu, a kartica Geometry imenuje ih **Guide 1**, **Guide 2** i tako dalje: Ctrl+klik (Cmd+klik na macOS) dodaje sljedeći komad šava. Ploha ili točka se odbija. Tangentni šav STEP modela (gdje zaobljenje prelazi u stijenku) može se odabrati samo kada model ima svoju B-rep tablicu ploha. Ako se šav ne osvijetli, ponovno uvezite model.

**Vodilice usmjeravaju; ne omeđuju.** Za razliku od operacije Rotary Flow, vodilice ne označavaju rubove područja. Prolazi pokrivaju cijeli izradak sve uokrug i od kraja do kraja duž osi. Između dviju vodilica uvijanje svakog prolaza postupno prelazi od jedne vodilice do sljedeće. Za obradu samo dijela duljine zadajte **Axial window**.

- Svaki prolaz ide u jednom smjeru duž osi i na isti način reže istosmjernim (ili protusmjernim) glodanjem. Između prolaza alat se diže na radijus povlačenja (ili sigurnosni radijus) i vraća se na početnu stranu.
- Gdje uvijanje mijenja smjer, prolazi ga prate i os A ondje mijenja smjer vrtnje; napomene navode na kojoj poziciji.
- Vodilica koja se vraća unatrag duž osi (na primjer krajnja petlja) odbija se uz navođenje njezina naziva: prolaz je ne može pratiti od kraja do kraja. Odbija se i vodilica koja je duž osi kraća od jednog promjera kugle (rub okomito odsječenog kraja nema nikakvu duljinu duž osi). Oba odbijanja kažu što odabrati umjesto toga.

**Os rotacije.** Kao kod operacije Rotary Flow: vlastita navedena os operacije, inače rotacijska os stroja kroz nultočku obratka, inače os prilagođena modelu. Za **Lateral shift** potrebna je navedena os.

**Keep the cut off the tool's tip.** Isti redak kao kod operacije [Rotary Flow](#rotary-flow), s onemogućenom opcijom **Tilt the tool**: ova vrsta još nema nagib alata, a nagib prema naprijed ili bočni nagib zadan u projektu odbija se pri generiranju (izbor tada glasi Tilt, s otvorenim recima kako bi se mogli postaviti na 0). **Shift the tool** otvara **Lateral shift**.

**Do not touch** (ne dirati). Na kartici Geometry, pod **Boundary** (granica obrade), odaberite **Pick protected**, odaberite plohe ili lance bridova od kojih alat mora ostati podalje (gotovu plohu, baznu plohu, stegnuti kraj), odaberite **Done**, zadajte **Clearance** i zatim pritisnite **Apply**. Prolaz koji bi kuglu, spiralne žljebove ili dršku doveo bliže zaštićenoj stavci od zračnosti zaustavlja se prije nje, diže se na radijus povlačenja i ponovno počinje iza nje. Napomene navode svaku zaštićenu stavku i koliko se dionica zaustavilo na njoj. Provjerava se i spojni pomak iznad stavke: ako je radijus povlačenja tako malen da podizanje, pomak poprijeko ili uranjanje dolaze bliže od zračnosti, operacija se odbija uz poruku "raise the retract" (povećajte povrat); povećajte **Retract** (i **Clearance**) ili smanjite zračnost. Zatim se svaki pomak provjerava prema zaštićenim stavkama s cijelim alatom, uključujući držač alata; pomak koji je i dalje preblizu odbija se uz navođenje njegova naziva i ne može proći postprocesiranje. Os rotacije i vodilice i dalje čitaju cijeli model. Uz **Stock to leave** alat ostaje od zaštićene stavke udaljen za zračnost uvećanu za dodatak za završnu obradu, kao i kod drugih vrsta. Rotary Parallel radi na isti način.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni polumjer | 25 iznad vrha pripremka, čita se kao radijus do središta kugle oko osi; prikazuje se kao [cilindar](#height-cylinders-of-the-rotary-kinds) |
| Visine | Radijus povrata | isključeno: spojni pomaci na sigurnosnom radijusu |
| Prolazi | Os rotacije | prema stroju |
| Prolazi | Maknite rez s vrha alata | Off; Shift the tool otvara **Lateral shift** (0). Tilt the tool ne može se odabrati: ova vrsta još nema nagib alata |
| Prolazi | Dodatak za obradu | 0: kugla klizi po izratku (kao kod operacije [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Prolazi | Dubina reza (radijalno) | Jedan prolaz: cijela dubina u jednoj razini (vidi [Dubina rezanja kod operacije Rotary Guided](#stepdown-on-rotary-guided)) |
| Prolazi | Najveći broj prolaza | Bez ograničenja; prikazuje se kad je zadana dubina reza |
| Prolazi | Bočni pomak | Auto: prema zakonu visine šiljka; zadana vrijednost najveća je udaljenost između središta kugle susjednih prolaza, na svakoj poziciji (prolazi su nejednako razmaknuti) |
| Prolazi | Visina šiljka | 0.05: dopuštena visina šiljka između prolaza |
| Prolazi | Aksijalni prozor | isključeno: cijeli izradak duž osi; od i do u mm duž osi od ishodišta nultočke obratka |
| Prilaz / odmicanje alata (Lead in / Lead out) | Tangencijalni ulaz i izlaz | isključeno: radijalno poniranje na svaki prolaz i radijalno podizanje s njega; uključeno: radijus u mm (2 pri uključivanju) |
| Posmaci | Posmak / posmak poniranja / istosmjerno glodanje | 1200 / 300 / uključeno |

**Alat.** Kuglasto glodalo, ravno vretenasto glodalo ili torusno glodalo. Ravno vretenasto glodalo i torusno glodalo slijede prolaze kugle, pri čemu je svaka točka pomaknuta prema van duž svojeg radijalnog pravca sve dok stvarni rezni alat (njegova ravna čeona ploha, njegov rub ili njegov kut) ne nalegne na izradak. Svaki pomak između dviju takvih točaka provjerava se sa stvarnim reznim alatom i, gdje je to nužno, dijeli na kraće komade. Gdje prolaz prelazi preko ravne plohe dok rotacijska os miruje, komadi na istom pravcu ponovno se spajaju, pa prolaz ostaje jedan dugi pomak. Torusno glodalo čija je duljina rezne oštrice manja od njegova kutnog radijusa odbija se uz navođenje njegova naziva: provjera ne može očitati kut takvog alata u prolazu koji se zakreće.

> Program s ravnim vretenastim glodalom ili torusnim glodalom **još se ne može postprocesirati**. Provjera pronalazi zarezivanje stvarnog glodala u dio, ali ne mjeri materijal koji glodalo ostavlja, pa se postprocesiranje odbija. Za dio koji želite rezati koristite kuglasto glodalo.

Uz ravno vretenasto glodalo ili torusno glodalo operacija odbija sljedeće i u poruci navodi što odbija:

- poprečni odmak;
- dodatak za završnu obradu;
- dubinu reza ili maksimalni broj prolaza;
- tangencijalni ulaz i izlaz;
- stavke **Do not touch**;
- pripremak koji se nastavlja iza nekog kraja modela, osim ako aksijalni prozor završava najmanje za promjer alata plus toleranciju prije tog kraja;
- kut prethođenja ili kut bočnog nagiba (odbija se za svaki alat u ovoj vrsti operacije).

Alat stoji na radijali iz osi. Kut prethođenja i bočni nagib još nisu dostupni u ovoj vrsti operacije; projekt u kojem su zadani odbija se uz poruku koja ih imenuje, a kartica Passes tada prikazuje ta dva kuta kako biste ih mogli postaviti na 0.

**Tangential lead.** Kad su prilaz i odmicanje alata uključeni, alat više ne ponire ravno dolje na početak svakog prolaza niti se diže ravno s njegova kraja, gdje bi ti tragovi ostali na gotovoj površini. Ulazi po polukružnici zadanog polumjera koja se spaja s prolazom u smjeru gibanja po njemu, a izlazi po zrcalnoj polukružnici. Kružnica leži u ravnini koju čine prolaz i radijala iz osi, pa se odiže od dijela kao i poniranje, a alat na njoj zadržava svoj položaj: rotacijska os ne okreće se tijekom prilaza ili odmicanja. Prilaz ili odmicanje primjenjuje se svugdje gdje se alat diže: na prvom prolazu, između prolaza, ondje gdje zračni razmak dijeli prolaz i na kraju zadnjeg prolaza. Svaki prilaz i svako odmicanje provjerava se prije nego što se zapiše: mora ostati ispod polumjera povlačenja (ili sigurnosnog polumjera), a nijedan dio alata - kugla, spiralni žlijeb, drška i držač alata, svaki sa svojim promjerom i vlastitim ravnim krajem, povećan sa svih strana za dodatak za obradu ako postoji (i na ravnom kraju) - ne smije dodirnuti dio nigdje duž poniranja ili dizanja, polukružnice ni zakretanja nagnutog alata u praznom prostoru. Prilazi i odmicanja provjeravaju se prema modelu, a ne prema pripremku: prilaz u prazninu koja je još pripremak prolazi kroz njega radnim posmakom, kao što bi i poniranje. Prilaz ili odmicanje koje ne prođe provjeru izostavlja se: taj prolaz zadržava svoje poniranje ili dizanje, a napomene navode prolaz i razlog. Zadnja napomena navodi broj zapisanih prilaza i odmicanja. Polumjer koji nije veći od 0 odbija se uz poruku koja ga imenuje.

<a id="stepdown-on-rotary-guided"></a>

### Dubina reza u operaciji Rotary Guided

**Stepdown (radial)** na kartici Passes (mm, prema zadanim postavkama prazno) izvodi grubu obradu dijela po razinama istim vođenim prolazima kojima se dio i završno obrađuje. Razine slijede pravilo iz odjeljka [Dubina reza u operaciji Rotary Flow](#stepdown-on-rotary-flow):

- Prva razina zadržava prolaze izvan cilindra koji je za jednu dubinu reza unutar vanjskog polumjera pripremka iz stezanja; svaka sljedeća razina zadržava ih za još jednu dubinu reza prema unutra. Zadnja razina je sam prolaz završne obrade, uz vlastitu vrijednost **Stock to leave** te operacije (ili na dijelu kad je ona 0). Tako nijedna razina ne reže više od jedne dubine reza ispod razine iznad nje, mjereno radijalno.
- **Prazni hod se preskače.** Dionica prolaza koja je izvan pripremka ili koju je razina iznad već izrezala ne prolazi se radnim posmakom. Svaki prolaz reže se u rasponima u kojima se reže pripremak. Između dva raspona alat se povlači po radijali do cilindra spojnih pomaka, zakreće se na sljedeći kut i ponire po sljedećoj radijali, kao i između dva prolaza. Razina koja ništa ne reže izostavlja se, a napomene to navode. Ova verzija kao pripremak uzima cilindar oko pripremka iz stezanja, a ne pripremak koji su uklonile prethodne operacije.
- Svaka razina provjerava se prema dijelu povećanom za dodatak za obradu, a cijeli program još jednom sa stvarnom kuglom prema dijelu. Verifikacija uklanja materijal pripremka pomak po pomak, pa se drška i držač alata na svakoj razini provjeravaju prema pripremku koji su ostavile razine prije nje.
- **Do not touch** djeluje na svakoj razini isto kao na prolazu završne obrade: svaka razina staje prije zaštićenog elementa i nastavlja se iza njega, a svaki spojni pomak i svaki spoj između razina provjerava se prema tim elementima. Razina kojoj zaštićeni elementi ne ostave ništa za rezanje izostavlja se, a napomene to navode.
- Spojni valjak i sigurnosni valjak po potrebi se podižu tako da kugla prolazi iznad pripremka bez dodira. Notes navode kada su podignuti.
- **Max passes** ograničava broj razina. Pripremak za koji je potrebno više razina odbija se i nikada se ne reže u manje njih. Može se zadati samo uz dubinu reza: vraćanje dubine reza na jedan prolaz briše tu vrijednost.
- Notes navode dubinu reza, razine i njihove cilindre te sve izostavljene razine.
- Prazno polje daje isti program kao prije, a datoteka projekta ne zapisuje te ključeve. Putem MCP-a zadajte `stepdown` i `max_passes` u `params` naredbe `add_operation` ili `edit_operation`.
- Za dubinu reza potrebni su pripremak iz stezanja i kuglasto glodalo koje reže preko središta: u svaki se raspon ulazi poniranjem duž polumjera, u pripremak koji je ostavila razina iznad. **Lateral shift** radi zajedno s dubinom reza; kut prethođenja i bočni nagib i dalje se odbijaju u ovoj vrsti operacije, s dubinom reza ili bez nje.
- Dubina reza uz uključen **Tangential lead** odbija se uz poruku koja je imenuje. Ulaz i izlaz provjeravaju se prema dijelu, a ne prema pripremku koji su ostavile razine iznad, a njihov luk prelazi preko početka raspona: iza kraja dijela to je pripremak koji nijedna razina nije izrezala. Isključite taj ulaz i izlaz za razine grube obrade; prolaz završne obrade bez dubine reza može ga zadržati. Dubina reza koja nije veća od 0, Max passes manji od 1 ili Max passes bez dubine reza odbija se kad ga primijenite ili otvorite datoteku.

**Česta odbijanja:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided obrađuje odabrane lance rubova - odaberite ih u odjeljku Geometry); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (Rotary Guided treba kuglasto glodalo, ravno vretenasto glodalo ili torusno glodalo); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (spiralni žlijeb torusnog glodala mora obuhvatiti cijeli kutni radijus); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (vodeći lanac vraća se duž osi; odaberite rub koji ide uzduž dijela u smjeru prolaza); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". Na stroju s ograničenim hodom rotacijske osi prolaz koji se okreće preko tog hoda odbija se, a postprocesiranje se blokira uz poruku koja to imenuje.

## Višeosna gruba obrada

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Pogled na razine grube obrade s osima alata koje se naginju u blizini stijenki.](../../../operation-paths.svg#MultiAxisRough)

**Namjena:** gruba obrada razinu po razinu kao u operaciji 3D Pocket (džep), pomak po pomak, s vretenom nagnutim ondje gdje to zahtijeva stijenka ili kut i okomitim ondje gdje dno to ne traži. Odaberite je umjesto operacije 3D Pocket kad bi drška ili držač alata pri okomitom položaju dosegnuli duboku stijenku.

**Odabir:** ništa; gruba obrada izvodi se oko cijelog modela. Kao i [3D Pocket (džep)](@/guide/operations/operations-3d.md#3d-pocket) za cijeli model, čisti materijal do konture pripremka, uključujući pripremak daleko od siluete, i proteže se preko otvorenih ušća zareza bez ostavljanja grebena širine polumjera alata. Ostali dijelovi ostaju zaštićeni istim provjerama.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Dubina reza | 5 |
| Prolazi | Bočni pomak / Dodatak za obradu | 3 / 0 |
| Prolazi | Strategija | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Prolazi | Prednagib / bočni nagib / najveći nagib | 0 / 0 / 90 |
| Prolazi | Izbjegavanje sudara drške | isključeno |
| Prolazi | Tolerancija | 0.05 (dopušteno odstupanje za verifikaciju) |
| Prilaz / odmicanje alata (Lead in / Lead out) | Ulaz alata | Poniranje |

Odbija u istim slučajevima kao i operacija 3D Pocket (džep), uz gore navedene provjere položaja.

<a id="multi-axis-deburr"></a>

## Višeosno skidanje srha

<!-- catalog:examples:start -->
**Primjeri**

Još nema primjera u katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Presjek alata za skošenje nagnutog na obaranje ruba, s jednom bočnom plohom u ravnini skošenja.](../../../operation-paths.svg#MultiAxisDeburr)

**Namjena:** obaranje ruba kao u operaciji [Skidanje srha (Deburr)](@/guide/operations/operations-3d.md#deburr), s osi alata nagnutom prema svakom obaranju. Jedna bočna ploha konusa leži u ravnini skošenja, pa rubovi koje okomiti konus ne može dosegnuti dobivaju isto obaranje.

**Odabir:** ništa; kao i operacija Deburr, sama pronalazi izložene rubove modela, s istim filtrima rubova i istom veličinom obaranja ruba. Pripremak mora biti sam izvorni model. Stezanje može sadržavati i druge dijelove. Svaki pomak provjerava se prema njima pri vlastitom nagibu, a također i dok se nagib mijenja. Alat ne zaobilazi drugi dio: putanja alata koja ulazi u njega ipak se izrađuje, ali je verifikacija označava, a postprocesor je odbija. Ista se provjera ponovno izvodi pri postprocesiranju, pa se pronalazi i dio koji dodate ili pomaknete naknadno.

Zatvorena petlja rubova koja u kutovima skreće prema strani na kojoj je alat, poput otvora prozora ili ruba džepa, obrađuje se cijela uokrug u jednom komadu. U svakom kutu alat skreće ondje gdje se sastaju linije vrha alata dvaju rubova (na sučeljenju), a ne u samom vrhu kuta, pa se rub skida i u kutu i na oba kraja svakog ravnog ruba.

**Alat:** glodalo za skošenja. Druga vrsta alata odbija se ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ..." (višeosno skidanje srha polaže bok stošca na skošeni rub i zato treba glodalo za skošenja)).

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Širina skidanja ruba | 0.5 |
| Geometry | Minimalni kut ruba | 40 |
| Geometry | Nedostupni rubovi | Preskoči uz napomenu (ili odbij) |
| Prolazi | Način rada osi | 5-osni nagib (ili 4-osna obrada s rotacijskom osi, A oko X) |
| Prolazi | Prednji nagib / stražnji nagib / maks. nagib | 0 / 0 / 30 |
| Prolazi | Zaštita drške i držača alata | Uvijek uključeno |

Granica nagiba, prednji nagib i stražnji nagib ograničeni su svaki na raspon od 0 do 85 stupnjeva, a 0 je dopuštena. Vrijednost izvan raspona odbija se uz navođenje naziva polja, raspona i vrijednosti, na primjer "max_tilt_deg must be from 0 to 85 degrees (got 86)". Otklon, to jest razlika između prednjeg i stražnjeg nagiba, veći od granice nagiba odbija se uz navođenje triju vrijednosti. MCP `list_operation_types` navodi raspon triju polja.

**Doseg.** Ovdje se maksimalni nagib mjeri od prirodnog položaja alata na rubu, a razlika prednjeg i stražnjeg nagiba mora ostati unutar njega. Rub bez slobodnog položaja alata unutar maksimalnog nagiba izvan je dosega: **Skip with note** ostavlja ga i skida ostale rubove, a **Refuse** zaustavlja operaciju. Stožac, drška i držač alata provjeravaju se u odnosu na dio u svakom položaju. Kad postoje izloženi rubovi, ali nijedan položaj ne dohvaća nijedan od njih, operacija se odbija uz poruku "no pose reaches the picked edges" (ili izložene rubove unutar programiranog prozora). Poruka navodi maksimalni nagib, broj segmenata izvan njega i broj segmenata koje blokira drška, držač alata ili stožac, svaki s prvim mjestom. Povećajte **Max tilt**, upotrijebite Axis5, upotrijebite alat koji dalje seže iz svog držača alata ili te rubove obradite u drugom stezanju.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
