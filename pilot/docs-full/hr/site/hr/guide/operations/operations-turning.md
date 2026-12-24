+++
title = "Operacije tokarenja"
description = "Po jedan odjeljak za svaku vrstu tokarenja: čemu služi, njezine glavne postavke i zadane vrijednosti, alat koji koristi i odbijanja na koja ćete najvjerojatnije naići."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova je stranica referenca za vrste u grupi **Turning** na vrpci [operacija](@/guide/operations/_index.md): Facing (poravnavanje čela), Profile Rough (gruba obrada profila), Profile Finish (završna obrada profila), Groove Rough (gruba obrada utora), Groove Finish (završna obrada utora), Part (odrezivanje), Threading (narezivanje navoja), Chamfer (skošenje), Taper (konus), Multi-Pass (višeprolazna obrada), Form (oblikovno tokarenje) i Bore (tokarenje provrta). Vrpca ih prikazuje u dokumentu za tokarilicu ili mill-turn (pogonjeni alati). Za same kartice pogledajte tu stranicu; za to što odbijanje općenito znači pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

> **Dva značenja pojma "mill-turn".**
>
> - **Mill-turn (pogonjeni alati)**: tokarilica ili višenamjenski centar za tokarenje koji može i glodati pogonjenim alatima u svojoj revolverskoj glavi, obično s osi C, a ponekad i s osi Y. To je vrsta stroja koju CamCraft naziva **Mill-turn**: ugrađeni `millturn.mch` (višenamjenski 5-osni) i kartica **Mill-turning** na vrpci.
> - **Tokarenje na glodalici**: glodalica koja se koristi kao tokarilica. Dio se okreće u vretenu glodalice, tokarski alati stoje na radnom stolu i svaki alat ima vlastitu nultočku obratka. Taj način stezanja i postavljanja dostupan je putem MCP-a, prema istraživanju u #2580. Dopušta tokarenje i bušenje u osi, ali odbija glodanje i bušenje poprečnih provrta. Potpuni tijek rada u korisničkom sučelju i postprocesiranju još nije dostupan.
>
> U ovom vodiču "mill-turn" uvijek znači vrstu s pogonjenim alatima.

Duljine su u mm (u inčima u dokumentu s inčima), posmaci u mm/min (in/min). Zadane vrijednosti u nastavku one su s kojima počinje novostvorena operacija: posmak 1200, posmak poniranja 300, sigurnosna visina 25 iznad vrha pripremka, Z vrha dijela na vrhu modela, donja visina (Z dna dijela ili Z ravnine odrezivanja) na dnu modela i tolerancija 0.05. Poravnavanje čela je iznimka: počinje na vrhu pripremka i poravnava čelo prema dolje do vrha modela. Operacija kojoj je promijenjena vrsta zadržava brojčane vrijednosti koje je već imala.

Plavo prikazuje gibanje operacije; iscrtkano narančasto prikazuje prilaz i povrat alata; sivo prikazuje obradak. Ove sheme nisu generirane NC putanje alata i nisu u mjerilu.

## Što je zajedničko svim vrstama tokarenja

**Početna i izlazna točka.** Vrsta tokarenja radi na temelju modela zarotiranog oko njegove osi: njezina je granica vlastita silueta tokarenog profila, očitana između dviju visina, a postavke granice obrade ne primjenjuju se. Svaka vrsta osim narezivanja navoja ima **Start point** i **Exit point** na kartici Geometry, a svaka je od njih točka u ravnini tokarilice (Z, X) (MCP: `picks`, gdje svaki odabir navodi svoj `z`, a polumjer se očitava oko osi tokarenja). Prvi prolaz počinje u početnoj točki, a zadnji prolaz odlazi u izlaznoj točki. Ako nijedna točka nije zadana, putanja alata ista je kao prije. Narezivanje navoja zadržava vlastito pravilo za početak. Točka koja se ne može upotrijebiti odbija se uz poruku koja navodi operaciju i točku:

- Poravnavanje čela, Gruba obrada profila, Završna obrada profila, Skošenje, Konus i Višeprolazna obrada (vrste s pločicom s vrhom): točka mora biti u zraku, izvan materijala, brzi hod do nje i od nje ne smije presijecati šipku, a posmak između točke i reza mora držati vrh pločice podalje od dijela. Nemoguća točka odbija se uz poruku koja je imenuje.
- Gruba obrada utora i Završna obrada utora: pravilo za nož provjerava širinu noža, a ne jedan krug. Odbijaju se sve ove stavke: točka unutar polumjera šipke ili ispred slobodnog kraja šipke za pola širine noža, brzi hod koji presijeca šipku, posmak čiji pojas dodiruje izradak uvećan za dodatak za završnu obradu (pa bi bok noža prošao kroz stijenku utora), posmak koji ne dolazi uzduž duljine noža i točka na putanji alata noža koja sadrži luk.
- Odrezivanje zadržava središte reza, oba boka noža i odabrani komad; završna provjera reza provodi se na cijeloj putanji alata. Oblikovno tokarenje zadržava profil tjemena i radijalni rez na svakoj udolini, a promjena po Z izvodi se izvan materijala na odabranom polumjeru. Izbušivanje prihvaća polumjer na radijalnom prilazu ili odmaku između centriranog vrha i stijenke te, na polumjeru centriranog vrha, Z uzduž aksijalnog puta. Izbušivanje provjerava vrh, glavu i dršku u odnosu na izradak, sirovi pripremak i dovršene rezove te odbija dijagonalni put koji ne može dokazati. Provjera cijele pločice obuhvaća nepomične naprave i rotirajuće čeljusti, a postprocesiranje je ponavlja prema trenutačnom položaju naprave. Odabrana točka može biti odbijena uz lokalnu stepenicu jer je sigurnosna ovojnica vanjskih vrsta konzervativna.

**Alat.** Svaka vrsta provjerava svoju vrstu alata: Poravnavanje čela, Gruba obrada profila, Završna obrada profila, Skošenje, Konus i Višeprolazna obrada uzimaju izmjenjivu reznu pločicu za tokarenje; Gruba obrada utora, Završna obrada utora i Odrezivanje nož za utore; Narezivanje navoja pločicu za navoj; Oblikovno tokarenje profilni nož; Obrada provrta držač za unutarnje tokarenje. Pogrešan alat odbija se uz poruku koja ga imenuje ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Polumjer vrha pločice, širina noža, širina i kut profila pločice za navoj te širina pojasa i polumjer tjemena profilnog noža zadaju se na alatu, a ne na operaciji.

**Os vretena.** Tokarilica programira svaki promjer oko globalne osi Z preko nultočke obratka. Izradak čija se os otklanja od globalne osi Z, ili je odmaknuta od ishodišta, za više nego što postprocesor može zapisati, odbija se prije generiranja i ponovno pri postprocesiranju: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (os rotacije izratka nije vreteno tokarilice: nagnuta je u odnosu na globalnu os Z; poravnajte os izratka s globalnom osi Z i pomaknite nultočku obratka na nju).

**Brzina rezanja i posmak po okretaju.** Izmjenjiva rezna pločica za tokarenje, nož za utore, profilni nož ili držač za unutarnje tokarenje mogu na stranici alata imati zadane podatke za tokarenje: **Surface speed** (m/min, ft/min u dokumentu u inčima), **Feed per rev** (mm/rev) i vlastiti **Max rpm**. Kada su ti podaci zadani, svaka vrsta tokarenja osim Narezivanja navoja postprocesira konstantnu brzinu rezanja (G96); bez njih se postprocesira rpm alata (G97). Narezivanje navoja uvijek radi s konstantnim rpm: sinkronizirani prolaz to zahtijeva. Prijedlog na kartici Feeds čita najveći promjer rotacije pripremka; kada se primijeni, postavlja posmake u mm/min koji se postprocesiraju kao posmak po okretaju iz tablice.

**Gornja granica rpm.** Stezanje može navesti nazivni maksimalni rpm svoje stezne glave ili stezne čahure (redak za stezni pribor na stranici Setups). Konstantna brzina rezanja ograničava se na najnižu od granica stroja, alata i te granice. Dionica s konstantnim rpm iznad nje odbija se pri postprocesiranju i nikad se ne ograničava potiho: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Držač alata.** Tijelo alata koji drži tokarilica provjerava se pri svakom pomaku u odnosu na pripremak kakav je u tom trenutku; materijal smije dodirivati samo rezni dio.

**Ne na radnom vretenu.** Postprocesor za tokarilicu vrti obradak za vrste tokarenja i za Bušenje na osi vretena. Operacija vrste glodanja poslana postprocesoru za tokarilicu odbija se ("a <kind> operation would be posted on the work spindle
- ..."), osim ako njezina putanja alata navodi kut C: to je rad pogonjenim alatom, pri kojem se alat vrti, a obradak drži na osi C.

## Facing (poravnavanje čela)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Bočni pogled na radijalne prolaze za poravnavanje čela na kraju rotirajuće šipke.](../../../operation-paths.svg#Facing)

**Namjena:** poravnavanje čela na kraju šipke okomito na os, uz korake od vrha izratka do ravnine poravnavanja. Odaberite ga da očistite kraj prije obrade profila; vrsta za profil tokari uzduž šipke, a ne preko njezina kraja.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z ravnine poravnavanja | 25 iznad vrha pripremka / vrh pripremka / vrh modela |
| Visine | Dubina po koraku (aksijalna dostava po stupnju) | 0.5 |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

Dubina po koraku mora ostati manja od dvostrukog polumjera vrha pločice, inače bi između stupnjeva ostao greben.

**Česta odbijanja:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (dubina po koraku premašuje doseg vrha; smanjite dubinu po koraku); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (poravnavanje čela je luk, a ne linija; toliki polumjer vrha je matematička točka, a točka ne može poravnavati); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (nema se što poravnati; ravnina poravnavanja je na vrhu ili iznad vrha i izratka i njegova pripremka); "the facing ladder would run ... stations - the stepdown is far too fine ..." (niz stupnjeva za poravnavanje imao bi previše položaja; dubina po koraku je daleko premala).

## Profile Rough (gruba obrada profila)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Bočni pogled na uzastopne prolaze grube obrade izvan tokarenog profila.](../../../operation-paths.svg#ProfileRough)

**Namjena:** gruba obrada vanjskog profila prema dolje nizom radijalnih stupnjeva, uz tanki preostali sloj materijala za prolaz završne obrade. Odaberite je prije Završne obrade profila; odaberite Višeprolaznu obradu za grubu i završnu obradu u jednoj operaciji.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Visine | Dubina po koraku (radijalni sloj po stupnju) | 0.5 |
| Visine | Dodatak za obradu | 0.25 |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

Alat uranja na jednom kraju prozora i izlazi na drugom.

Gruba obrada profila prihvaća rotacijski izradak s konusom i okomitim ramenima. Generiranje koje je odbijalo takav model jer njegove normale nisu imale zajedničku os rotacije sada ponovno prilagođava zajedničku točku normala faceta unutar uobičajene tolerancije udaljenosti i koristi tu prilagodbu samo ako svaki izvorni dodir ostane unutar te tolerancije. Provjere nalijeganja i odbijanja zadržavaju svoje granice, a izradak s velikom izbočinom izvan osi i dalje se odbija uz poruku koja ga imenuje.

**Česta odbijanja:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (dubina po koraku premašuje doseg vrha; smanjite dubinu po koraku); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (zadani dodatak za završnu obradu značio bi materijal koji treba ukloniti; sam profil pripada prolazu završne obrade); "nothing to turn - the height window holds no length of the bar" (nema se što tokariti; visinski prozor ne obuhvaća nijednu duljinu šipke); "the roughing ladder holds no rung" (niz stupnjeva grube obrade nema nijedan stupanj); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (niz stupnjeva grube obrade imao bi previše radijalnih stupnjeva; dubina po koraku je daleko premala).

## Profile Finish (završna obrada profila)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Bočni pogled na jedan prolaz završne obrade uzduž tokarenog profila.](../../../operation-paths.svg#ProfileFinish)

**Namjena:** jedan prolaz vrha pločice uzduž gotovog profila. Odaberite je nakon Grube obrade profila (ili nakon pripremka koji je već blizu konačne mjere).

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

Nema dubine po koraku: niz se sastoji od jednog prolaza.

**Česta odbijanja:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (obrada profila je luk, a ne linija; toliki polumjer vrha je matematička točka, a točka ne može pratiti profil); "nothing to turn - the height window holds no length of the bar" (nema se što tokariti; visinski prozor ne obuhvaća nijednu duljinu šipke); "the turned profile has nothing to ride" (tokareni profil nema ništa što bi se pratilo).

## Groove Rough (gruba obrada utora)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Bočni pogled na uzastopna poniranja noža preko utora.](../../../operation-paths.svg#GrooveRough)

**Namjena:** izrada utora nožem za utore, poniranje po poniranje, uz tanki preostali sloj materijala na stijenkama i dnu. Odaberite je umjesto Grube obrade profila kada profil ima podrez (utor koji pločica s vrhom ne može dosegnuti); dovršite Završnom obradom utora.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Visine | Dubina po koraku | 0.5 |
| Visine | Dodatak za obradu | 0.25 |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak poniranja | 300 |

Širina noža je širina reza: utor se reže po središtima preko prozora.

**Česta odbijanja:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (prozor je uži od noža: utor ne stane tamo gdje je zatražen); "a blade of width ... cuts no band ..." (nož te širine ne reže nikakav pojas); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (zadani dodatak značio bi materijal koji treba ukloniti; dno je dno, a negativan dodatak ne postoji); "grooving needs a positive stepdown" (izrada utora zahtijeva pozitivnu dubinu po koraku); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (prijelaz po središtima imao bi previše prolaza; nož je daleko preuzak za prozor).

## Groove Finish (završna obrada utora)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Bočni pogled na poniranja noža do završno obrađenog dna utora.](../../../operation-paths.svg#GrooveFinish)

**Namjena:** jedno poniranje po središtu do dna utora, bez dodatka. Odaberite je nakon Grube obrade utora.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak poniranja | 300 |

**Česta odbijanja:** odbijanja za prozor i nož kao kod Grube obrade utora te "nothing to groove - the height window holds no length of the bar" (nema se gdje izraditi utor; visinski prozor ne obuhvaća nijednu duljinu šipke).

## Part (odrezivanje)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Bočni pogled na jednu radijalnu putanju alata za odrezivanje prema osi vretena.](../../../operation-paths.svg#Part)

**Namjena:** odrezivanje gotovog izratka sa šipke nožem za utore, na ravnini odrezivanja. Niz stupnjeva spušta se kroz cijelu visinu šipke, a posljednji stupanj dovodi vrh na os. Odaberite ga posljednjeg.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z ravnine odrezivanja | 25 iznad vrha pripremka / dno modela |
| Visine | Dubina po koraku (radijalna dostava po stupnju) | 0.5 |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Izradak je | Odrezani komad |
| Prolazi | Stražnji dodatak | 0 |
| Posmaci | Posmak poniranja | 300 |
| Dodavač šipke | Umetanje šipke prije rezanja / Pomak šipke | isključeno / Graničnik dodavača |
| Dodavač šipke | Vađenje izratka nakon rezanja / Prijenos na protuvreteno | isključeno / isključeno |
| Dodavač šipke | Granica za mjerenje sondom | Isključeno |

**The part is** određuje koji je komad gotovi izradak. Uz **Cut-off piece** zadržava se komad odrezan sa slobodnog kraja. Uz **Chuck piece** zadržava se komad u steznoj glavi, a sa slobodnog se kraja odrezuje komadić. Cijela širina reza ostaje na otpadnoj strani ravnine odrezivanja.

**Back stock** odmiče cijelu širinu reza od ravnine odrezivanja. Izradak na svojoj čeonoj plohi zadržava toliko materijala za kasnije poravnavanje čela. Nula postavlja bočnu stranu noža na tu ravninu.

Kartica Bar feeder (dodavač šipke) ne oblikuje nikakvu putanju alata: ona određuje koje signale postprocesirani program daje oko reza. **Transfer to sub-spindle** se odbija pri provjeri programa na stroju koji nema navedeno drugo glavno vreteno. Uz **Probe budget** postprocesor ispisuje mjerenje gotovog izratka i zaustavlja postprocesiranje kada materijal strši iznad modela više od te vrijednosti.

**Česta odbijanja:** "nothing to part - the parting plane stands off the end of the bar" (nema se što odrezati – ravnina odrezivanja nalazi se izvan kraja šipke); "nothing to part - the parting plane stands in the air past the bar's top" (nema se što odrezati – ravnina odrezivanja nalazi se u praznom prostoru iza vrha šipke); "parting needs a positive stepdown" (za odrezivanje je potrebna pozitivna dubina po koraku).

## Threading (narezivanje navoja)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Prikaz sinkroniziranih zavojnih prolaza narezivanja navoja na rotirajućoj šipki.](../../../operation-paths.svg#Threading)

**Namjena:** narezivanje modeliranog navoja (rotacijski presjek u obliku slova V) jednim reznim vrhom, pločicom za navoje, u prolazima sve veće dubine. Svaki prolaz ide prema steznoj glavi.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Korak navoja | 2 |
| Prolazi | Dubina | 1.08 |
| Prolazi | Dostavno gibanje | 0.4 |
| Prolazi | Smjer navoja | Desni navoj |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

Kut profila V dolazi od alata (kut njegova oblika), a ne od operacije. Desni se navoj postprocesira s M03, a lijevi s M04, pri čemu je pločica montirana za obrnutu vrtnju. Narezivanje navoja postprocesira se s konstantnim brojem okretaja (G97).

**Repeat each depth**, koja je na kartici Passes prema zadanim postavkama isključena, ponavlja svaki prolaz grube obrade na istoj dubini, na istom boku i u istoj fazi zavojnice. Ne ponavlja prolaze završne obrade ni ponovljene prolaze na dnu navoja. Izlaz G32/G33 sadrži tako ponovljene prolaze grube obrade; ciklusi G76 za Fanuc i Tormach PathPilot odbijaju tu opciju jer ti ciklusi svaku dubinu grube obrade režu jedanput.

Uz opciju postprocesora **G76** za Fanuc, dodatak za obradu za završni prolaz i broj ponovljenih prolaza na dnu navoja (spring passes) opisuju provjerene prolaze. Zadani metrički navoj sada ispisuje `R0.4` umjesto `R0` kako bi se izbjegao dodatni prolaz na punoj dubini. G32 ostaje zadani izlaz. G76 odbija naizmjenično dostavno gibanje, navoj s jednim prolazom ili udvostručeni kut boka koji nije 0, 29, 30, 55, 60 ili 80 stupnjeva. Odbija i raspored sa zaokruženim vrijednostima riječi koji ne može odgovarati provjerenom broju prolaza. To su softverske provjere; ponašanje Fanuc ciklusa G76 pri dostavi po boku još treba provjeriti izvođenjem na upravljačkoj jedinici. Prije obrade pročitajte program i potvrdite ciklus upravljačke jedinice.

Jezgra za navoje odbija korak navoja, dubinu ili dostavno gibanje koji nisu konačni i pozitivni, kao i posmak ili posmak poniranja koji nisu konačni, te pritom imenuje dotičnu vrijednost. Za njih ne ispisuje gibanja.

**Česta odbijanja:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (nema se gdje narezati navoj – u prozoru nema udubljenja ispod površine šipke: narezivanje navoja reže MODELIRANI navoj); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (pločica te širine ne odgovara tom koraku navoja – profil V širi je od utora koji treba izrezati); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (navoj te dubine na šipki s tim polumjerom tjemena prelazi preko osi); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (unutar vlastite tolerancije udubljenje navoja ne može se razlikovati od tjemena – povećajte dubinu navoja ili suzite toleranciju); "the bar's axis stands ... degrees off the spindle ..." (os šipke odstupa od glavnog vretena za toliko stupnjeva); "the thread would run more than ... turns ..." (navoj bi imao previše zavoja); "threading needs a positive pitch" (za narezivanje navoja potreban je pozitivan korak navoja; isto vrijedi za dubinu i dostavno gibanje).

## Chamfer (skošenje)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Bočni pogled na prolaz tokarenja preko modeliranog skošenja.](../../../operation-paths.svg#Chamfering)

**Namjena:** praćenje skošenja koje model već ima, pod zadanim kutom, pločicom za tokarenje. Odaberite ovu operaciju umjesto Profile Finish kako biste zasebno obradili jedan modelirani stožac, unutar uskog prozora.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Kut od valjka | 45° |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

**Česta odbijanja:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (model u ovom prozoru nije skošenje s tim kutom – njegova vanjska površina na tom mjestu odstupa od zadanog stošca; modelirajte plohu ili suzite prozor na nju); "a chamfer of ... degrees is a face - facing is its own kind" (skošenje s tim kutom čeona je ploha – poravnavanje čela zasebna je vrsta operacije); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (skošenje s tim kutom je valjak – ova vrsta operacije radi samo sa stošcem).

## Taper (konus)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Bočni pogled na prolaz tokarenja uzduž modeliranog konusa.](../../../operation-paths.svg#TaperTurning)

**Namjena:** praćenje modeliranog konusa između dva zadana promjera pločicom za tokarenje.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Donji promjer / Gornji promjer | 20 / 16 |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

Promjeri su obećanje koje model mora ispuniti unutar tolerancije.

**Česta odbijanja:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (model nije zadani stožac – njegova vanjska površina na tom mjestu odstupa od linije konusa; grubo obradite šipku blizu te linije ili unesite profil stošca u model); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (taj promjer nije valjana mjera – krajevi konusa nalaze se na osi ili ...); "a taper that stands on the axis at both ends is a line, not a part ..." (konus kojemu su oba kraja na osi je crta, a ne izradak).

## Multi-Pass (višeprolazna obrada)

<!-- catalog:examples:start -->
**Primjeri**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Bočni pogled na prolaze grube i završne obrade uzduž tokarenog profila.](../../../operation-paths.svg#MultiPassTurning)

**Namjena:** gruba i završna obrada vanjskog profila u jednoj operaciji: stupnjevani niz prolaza kao u Profile Rough, a zatim prolazi završne obrade koji među sobom dijele preostali dodatak. Odaberite je umjesto para Profile Rough i Profile Finish kada jedan alat obavlja oboje.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Dubina po koraku | 0.5 |
| Prolazi | Dodatak za obradu | 0.25 |
| Prolazi | Prolazi završne obrade | 3 |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

**Česta odbijanja:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (tokarenje s više prolaza bez prolaza završne obrade ostavlja dodatak na izratku – profil nastaje završnom obradom); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (toliki broj prolaza završne obrade je niz za poliranje, a ne program za tokarenje – ova vrsta operacije ograničava broj prolaza); odbijanja za dubinu po koraku i dodatak za završnu obradu kao kod grube obrade Profile Rough.

## Oblikovanje

<!-- catalog:examples:start -->
**Primjeri**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Bočni pogled na oblikovni alat koji ponire u zakrivljeni utor.](../../../operation-paths.svg#FormTurning)

**Namjena:** urezivanje modeliranog oblika (rotacijski utor sa zakrivljenim dnom) poniranjem oblikovnog alata (form gauge) čije mu brušeno zaobljenje odgovara. Odaberite ovu operaciju umjesto Groove Rough kada je dno luk koji taj alat ima na sebi.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

Nema dubine koju treba zadati: određuje je model, a zaobljenje dolazi od alata.

**Česta odbijanja:** "nothing to form - no surface stands ... down from the bar in this window ..." (nema se što oblikovati – u ovom prozoru nema plohe koja je za toliko dublja od površine šipke); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (zaobljenje s tim polumjerom uopće nije luk – za ravno dno služi široki nož); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (pojas te širine brušen je dalje nego što seže njegovo zaobljenje – brusite uže ili s plićim zaobljenjem); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (prozor sadrži previše oblikovanih površina za jednu operaciju; podijelite prozor); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (zaobljenje koje odgovara udubljenju na tom mjestu doseže os ili prolazi kroz nju – to je provrt, a provrti se obrađuju unutarnjim tokarenjem).

## Obrada provrta

<!-- catalog:examples:start -->
**Primjeri**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Bočni pogled na bušaću šipku koja prati stijenku postojećeg provrta.](../../../operation-paths.svg#BoringTurning)

**Namjena:** tokarenje unutarnje stijenke provrta koji izradak već ima, bušaćom šipkom koja vrhom prati stijenku. Odaberite ovu operaciju za unutarnji promjer koji model ima; ondje gdje je model na osi pun, operacija se odbija, jer unutarnje tokarenje ne obavlja bušenje.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosni Z / Z vrha izratka / Z dna izratka | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / posmak poniranja | 1200 / 300 |

Dimenzija koju provrt zadržava proizlazi iz polumjera vrha bušaće šipke, koji se zadaje na alatu.

**Česta odbijanja:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nema se što tokariti iznutra – u prozoru nema otvorenog provrta: na tom je mjestu na osi puni metal, a bušenje nije zadaća ove operacije); "the window's bottom stands within the nose's reach of the hole's floor ..." (dno prozora preblizu je dnu provrta s obzirom na doseg vrha alata); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (vrh prozora preblizu je gornjoj plohi s obzirom na doseg vrha alata – spustite gornji Z najviše na navedenu vrijednost); "nothing to bore - the window holds no wall off the axis" (nema se što tokariti iznutra – u prozoru nema stijenke izvan osi).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
