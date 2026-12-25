+++
title = "Operacije struganja"
description = "Po jedan odjeljak za svaku vrstu struganja: čemu služi, njene glavne postavke i zadane vrijednosti, alat koji koristi i odbijanja na koja ćete najvjerovatnije naići."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica je referenca za vrste u grupi **Turning** na traci [operacija](@/guide/operations/_index.md): Čeono struganje, Gruba obrada profila, Fina obrada profila, Gruba obrada žlijeba, Fina obrada žlijeba, Odsijecanje, Narezivanje navoja, Skošenje, Konus, Višeprolazna obrada, Oblikovno struganje i Izbušivanje. Traka ih prikazuje u dokumentu za strug ili mill-turn (pogonjeni alati). Za same kartice pogledajte tu stranicu; za to šta odbijanje općenito znači, pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

> **Dva značenja pojma "mill-turn".**
>
> - **Mill-turn (pogonjeni alati)**: strug, ili višezadaćni centar za struganje, koji obavlja i glodanje pogonjenim alatima u svojoj revolverskoj glavi, obično s C osom, a ponekad i s Y osom. Ovo je vrsta mašine koju CamCraft naziva **Mill-turn**: ugrađena `millturn.mch` (višezadaćna 5-osna) i kartica **Mill-turning** na traci.
> - **Struganje na glodalici**: glodalica koja se koristi kao strug. Dio se okreće u vretenu glodalice, strugarski alati stoje na radnom stolu, a svaki alat ima vlastitu nultu tačku radnog predmeta. Ovaj način postavke dostupan je putem MCP-a, na osnovu istraživanja u #2580. Dozvoljava struganje i bušenje u osi (Drill), ali odbija glodanje i bušenje poprečnih rupa. Potpuni tok rada u korisničkom interfejsu i postprocesiranju još nije dostupan.
>
> U ovom vodiču "mill-turn" uvijek znači vrstu s pogonjenim alatima.

Dužine su u mm (inči u dokumentu u inčima), posmaci u mm/min (in/min). Novostvorena operacija počinje sa sljedećim zadanim vrijednostima: posmak 1200, posmak pri poniranju 300, sigurnosna visina 25 iznad vrha pripremka, Z vrha dijela (Top of Part Z) na vrhu modela, donja visina (Z dna dijela, Bottom of Part Z, ili Z ravni odsijecanja, Parting Plane Z) na dnu modela i tolerancija 0.05. Čeono struganje je izuzetak: počinje na vrhu pripremka i čeono struže prema dolje do vrha modela. Operacija kojoj je promijenjena vrsta zadržava brojeve koje je već imala.

Plava prikazuje hod operacije; isprekidana narandžasta prikazuje prilaz i odmicanje alata; siva prikazuje obradak. Ove sheme nisu generisane NC putanje i nisu u mjerilu.

## Šta je zajedničko svim vrstama struganja

**Početna i izlazna tačka.** Vrsta struganja radi na osnovu modela zarotiranog oko njegove ose: njena granica je vlastita silueta struganog profila, očitana između dvije visine, a postavke Boundary se ne primjenjuju. Svaka vrsta osim Narezivanja navoja prima **Start point** i **Exit point** na kartici Geometry, od kojih je svaka tačka u ravni struga (Z, X) (MCP: `picks`, gdje svaki odabir navodi svoj `z`, a radijus se očitava oko ose struganja). Prvi prolaz počinje u početnoj tački, a posljednji prolaz izlazi u izlaznoj tački. Ako nijedna tačka nije navedena, putanja je ista kao prije. Narezivanje navoja zadržava vlastito pravilo početka. Tačka koja se ne može koristiti odbija se uz poruku koja imenuje operaciju i tačku:

- Čeono struganje, Gruba obrada profila, Fina obrada profila, Skošenje, Konus i Višeprolazna obrada (vrste s pločicom s vrhom): tačka mora biti u slobodnom prostoru, izvan materijala, brzi hod do nje i od nje ne smije presijecati šipku, a posmak između tačke i reza mora držati vrh alata dalje od dijela. Nemoguća tačka odbija se uz poruku koja je imenuje.
- Gruba obrada žlijeba i fina obrada žlijeba: pravilo noža provjerava širinu noža, a ne jednu kružnicu. Odbijaju se: tačka unutar poluprečnika šipke ili ispred slobodnog kraja šipke za pola širine noža, brzi hod koji presijeca šipku, posmak čiji pojas dodiruje dio uvećan za dodatak za obradu (tako da bi bočna strana noža prošla kroz stijenku žlijeba), posmak koji ne dolazi duž dužine noža i tačka na putanji noža koja ima luk.
- Odsijecanje čuva sredinu širine reza, obje bočne strane noža i odabrani komad; konačna provjera širine reza izvodi se na cijeloj putanji. Profilno struganje čuva profil zaobljenja i radijalni rez u svakom udubljenju, a promjena po Z izvodi se izvan materijala na odabranom poluprečniku. Izbušivanje prihvata poluprečnik na radijalnom prilazu ili odmicanju između centriranog vrha alata i stijenke, a na poluprečniku centriranog vrha alata koordinatu Z duž aksijalne putanje. Izbušivanje provjerava vrh alata, glavu i dršku u odnosu na dio, sirovi pripremak i završene rezove, te odbija dijagonalnu putanju za koju ne može dokazati da je ispravna. Provjera cijele pločice obuhvata nepomične stezne naprave i rotirajuće čeljusti, a postprocesor je ponavlja prema trenutnom položaju stezne naprave. Odabrana tačka može biti odbijena pored lokalne stepenice jer je ovojnica sigurnosnog razmaka kod vanjskih vrsta konzervativna.

**Alat.** Svaka vrsta provjerava svoju vrstu alata: čeono struganje, gruba obrada profila, fina obrada profila, skošenje, konus i višeprolazna obrada koriste pločicu za struganje; gruba obrada žlijeba, fina obrada žlijeba i odsijecanje nož za urezivanje žljebova; narezivanje navoja pločicu za navoj; profilno struganje profilni nož; izbušivanje strugarski nož za unutrašnju obradu. Pogrešan alat odbija se uz navođenje njegovog imena ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Poluprečnik vrha pločice, širina noža, širina i ugao profila pločice za navoj te širina pojasa i poluprečnik zaobljenja profilnog noža zadaju se na alatu, a ne na operaciji.

**Osa vretena.** Tokarski program zadaje svaki prečnik oko svjetske ose Z kroz nultu tačku radnog predmeta. Dio čija je osa nagnuta u odnosu na svjetsku osu Z, ili je pomaknuta od koordinatnog početka, više nego što postprocesor može zapisati, odbija se prije generisanja i ponovo u postprocesoru: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (osa rotacije dijela nije vreteno tokarskog stroja; poravnajte osu dijela sa svjetskom osom Z i pomjerite nultu tačku radnog predmeta na nju).

**Brzina rezanja i posmak po obrtaju.** Za pločicu za struganje, nož za urezivanje žljebova, profilni nož ili strugarski nož za unutrašnju obradu mogu se na stranici alata navesti podaci za struganje: **Surface speed** (m/min, ft/min u dokumentu u inčima), **Feed per rev** (mm/rev) i vlastiti **Max rpm**. Kada su ti podaci navedeni, za svaku vrstu struganja osim narezivanja navoja postprocesor ispisuje konstantnu brzinu rezanja (G96); bez njih ispisuje rpm alata (G97). Narezivanje navoja uvijek radi s konstantnim rpm: sinhronizirani prolaz to zahtijeva. Prijedlog na kartici Feeds očitava zamašni prečnik pripremka; kada se primijeni, postavlja posmake u mm/min koje postprocesor ispisuje kao posmak po obrtaju iz tabele.

**Gornja granica rpm.** Za postavku se može navesti nazivni maksimalni rpm njene stezne glave ili stezne čahure (red za stezanje obratka na stranici Setups). Konstantna brzina rezanja ograničava se na najnižu od granica stroja, alata i te granice. Dionica s konstantnim rpm iznad te granice odbija se u postprocesoru, a nikada se ne ograničava prešutno: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (obradak se okreće brže od maksimuma za stezanje obratka; smanjite rpm alata ili navedite stvarnu nazivnu vrijednost stezne glave).

**Držač.** Tijelo alata koji se drži na tokarskom stroju provjerava se pri svakom kretanju u odnosu na pripremak kakav je u tom trenutku; materijal smije dodirivati samo rezni dio.

**Ne na radnom vretenu.** Postprocesor za tokarski stroj okreće obradak za vrste struganja i za bušenje na osi vretena. Vrsta glodanja poslana postprocesoru za tokarski stroj se odbija ("a <kind> operation would be posted on the work spindle
- ..."), osim ako njena putanja navodi ugao C: to je obrada pogonjenim alatom, pri kojoj se alat okreće, a obradak se drži na osi C.

## Čeono struganje

<!-- catalog:examples:start -->
**Primjeri**

- [struganje/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Bočni pogled na radijalne prolaze pri čeonom struganju kraja rotirajuće šipke.](../../../operation-paths.svg#Facing)

**Namjena:** čeono struganje kraja šipke okomito na osu, s postupnim ulaskom od vrha dijela do ravni čeonog struganja. Odaberite ga da očistite kraj prije obrade profila; vrsta za profil struže duž šipke, a ne preko njenog kraja.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z ravni čeonog struganja | 25 iznad vrha pripremka / vrh pripremka / vrh modela |
| Visine | Dubina rezanja (aksijalni primak po stepenici) | 0.5 |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

Dubina rezanja mora ostati manja od dvostrukog poluprečnika vrha pločice, inače bi između stepenica ostao greben.

**Česta odbijanja:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (dubina rezanja prelazi doseg vrha alata; smanjite dubinu rezanja); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (čeono struganje je luk, a ne linija; taj poluprečnik vrha je matematička tačka, a tačkom se ne može čeono strugati); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (nema šta čeono strugati; ravan čeonog struganja je na vrhu ili iznad vrha i dijela i njegovog pripremka); "the facing ladder would run ... stations - the stepdown is far too fine ..." (ljestvica čeonog struganja imala bi previše položaja; dubina rezanja je daleko premala).

## Gruba obrada profila

<!-- catalog:examples:start -->
**Primjeri**

- [struganje/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Bočni pogled na uzastopne prolaze grube obrade izvan struganog profila.](../../../operation-paths.svg#ProfileRough)

**Namjena:** gruba obrada vanjskog profila niz ljestvicu radijalnih stepenica, uz ostavljanje tankog sloja materijala za prolaz fine obrade. Odaberite je prije fine obrade profila; za grubu i završnu obradu u jednoj operaciji odaberite višeprolaznu obradu.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Visine | Dubina rezanja (radijalni sloj po stepenici) | 0.5 |
| Visine | Dodatak za obradu | 0.25 |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

Alat ponire u materijal na jednom kraju prozora, a izlazi klizeći na drugom.

Gruba obrada profila prihvata rotacioni dio s konusom i okomitim ramenima. Generisanje koje je odbijalo takav model jer njegove normale nisu imale zajedničku osu rotacije sada ponovo određuje zajedničku tačku normala faceta unutar uobičajene tolerancije udaljenosti i koristi to novo određivanje samo ako svaki izvorni dodir ostane unutar te tolerancije. Provjere usmjerenja i odbijanja zadržavaju svoje granice, a dio s velikom izbočinom izvan ose i dalje se odbija uz navođenje njegovog imena.

**Česta odbijanja:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (dubina rezanja prelazi doseg vrha alata; smanjite dubinu rezanja); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (takav dodatak za obradu značio bi materijal koji treba ukloniti; sam profil pripada prolazu fine obrade); "nothing to turn - the height window holds no length of the bar" (nema šta strugati; prozor visina ne obuhvata nijednu dužinu šipke); "the roughing ladder holds no rung" (ljestvica grube obrade nema nijednu stepenicu); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (ljestvica grube obrade imala bi previše radijalnih stepenica).

## Fina obrada profila

<!-- catalog:examples:start -->
**Primjeri**

- [struganje/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Bočni pogled na jedan prolaz završne obrade duž struganog profila.](../../../operation-paths.svg#ProfileFinish)

**Namjena:** jedan prolaz vrha pločice duž gotovog profila. Odaberite je nakon grube obrade profila (ili nakon pripremka koji je već blizu konačnog oblika).

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

Nema dubine rezanja po slojevima: obrazac kretanja je jedan prolaz.

**Česta odbijanja:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (obrada profila je luk, a ne linija; taj poluprečnik vrha je matematička tačka, a tačka ne može pratiti profil); "nothing to turn - the height window holds no length of the bar" (nema šta strugati; prozor visina ne obuhvata nijednu dužinu šipke); "the turned profile has nothing to ride" (strugani profil nema šta pratiti).

## Gruba obrada žlijeba

<!-- catalog:examples:start -->
**Primjeri**

- [struganje/žlijeb, odsijecanje (groove-part-off)](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Bočni pogled na uzastopna poniranja noža preko žlijeba.](../../../operation-paths.svg#GrooveRough)

**Namjena:** izrada žlijeba nožem za urezivanje žljebova, ulazak po ulazak, uz ostavljanje tankog sloja materijala na stijenkama i dnu. Odaberite je umjesto grube obrade profila kada je profil podrezan (žlijeb koji pločica s vrhom alata ne može dosegnuti); završite finom obradom žlijeba.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Visine | Dubina rezanja | 0.5 |
| Visine | Dodatak za obradu | 0.25 |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak pri poniranju | 300 |

Širina noža je širina reza: žlijeb se izrađuje rezom po središnjim položajima preko prozora.

**Česta odbijanja:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (prozor je uži od noža: žlijeb ne može stati tamo gdje je zatražen); "a blade of width ... cuts no band ..." (nož te širine ne reže nikakav pojas); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (takav dodatak za obradu značio bi materijal koji treba ukloniti; dno je dno, a negativan dodatak ne postoji); "grooving needs a positive stepdown" (urezivanje žljebova zahtijeva pozitivnu dubinu rezanja); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (bilo bi potrebno previše prolaza; nož je daleko preuzak za prozor).

## Fina obrada žlijeba

<!-- catalog:examples:start -->
**Primjeri**

- [struganje/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [struganje/žlijeb, odsijecanje (groove-part-off)](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Bočni pogled na poniranja noža do gotovog dna žlijeba.](../../../operation-paths.svg#GrooveFinish)

**Namjena:** jedan ulazak po središnjem položaju do dna žlijeba, bez dodatka za obradu. Odaberite je nakon grube obrade žlijeba.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak pri poniranju | 300 |

**Česta odbijanja:** odbijanja za prozor i nož kao kod grube obrade žlijeba, te "nothing to groove - the height window holds no length of the bar" (nema žlijeba za izradu; prozor visina ne obuhvata nijednu dužinu šipke).

## Odsijecanje

<!-- catalog:examples:start -->
**Primjeri**

- [struganje/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [struganje/žlijeb, odsijecanje (groove-part-off)](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Bočni pogled na jednu radijalnu putanju odsijecanja prema osi vretena.](../../../operation-paths.svg#Part)

**Namjena:** odsijecanje gotovog dijela sa šipke nožem za urezivanje žljebova, na ravni odsijecanja. Ljestvica stepenica spušta se kroz cijelu visinu šipke, a posljednja stepenica dovodi vrh alata na osu. Odaberite ga posljednjeg.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z ravni odsijecanja | 25 iznad vrha pripremka / dno modela |
| Visine | Dubina rezanja (radijalni primak po stepenici) | 0.5 |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Gotov dio je | Odsječeni komad |
| Prolazi | Stražnji dodatak materijala | 0 |
| Posmaci | Posmak pri poniranju | 300 |
| Dodavač šipke | Uvlačenje šipke prije reza / Pomicanje šipke naprijed | isključeno / Graničnik dodavača |
| Dodavač šipke | Istovar dijela nakon reza / Prijenos na pomoćno vreteno | isključeno / isključeno |
| Dodavač šipke | Dozvoljena granica za sondu | Isključeno |

**The part is** određuje koji je komad gotov dio. **Cut-off piece** zadržava komad odsječen sa slobodnog kraja. **Chuck piece** zadržava komad u steznoj glavi i odsijeca patrljak sa slobodnog kraja. Cijela širina reza ostaje na otpadnoj strani ravni odsijecanja.

**Back stock** pomjera cijelu širinu reza od ravni odsijecanja. Dio na svojoj čeonoj površini zadržava toliko materijala za kasniji prolaz čeonog struganja. Vrijednost nula postavlja bočnu stranu noža na tu ravan.

Kartica Bar feeder ne oblikuje nijednu putanju alata: ona određuje koje signale postprocesirani program daje oko reza. **Transfer to sub-spindle** se odbija na provjeri programa na mašini koja nema navedeno drugo vreteno. Uz **Probe budget** postprocesor upisuje mjerenje gotovog dijela i zaustavlja postprocesiranje kada materijal stoji iznad modela više od te vrijednosti.

**Česta odbijanja:** "nothing to part - the parting plane stands off the end of the bar" (nema se šta odsjeći - ravan odsijecanja nalazi se izvan kraja šipke); "nothing to part - the parting plane stands in the air past the bar's top" (nema se šta odsjeći - ravan odsijecanja nalazi se u praznom prostoru iza vrha šipke); "parting needs a positive stepdown" (za odsijecanje je potrebna pozitivna dubina rezanja).

## Narezivanje navoja

<!-- catalog:examples:start -->
**Primjeri**

- [struganje/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Prikaz sinhronizovanih spiralnih prolaza narezivanja navoja na rotirajućoj šipki.](../../../operation-paths.svg#Threading)

**Namjena:** narezivanje modeliranog navoja (rotacijski V-presjek) jednom oštricom, pločicom za navoj, u prolazima sve veće dubine. Svaki prolaz ide prema steznoj glavi.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Korak | 2 |
| Prolazi | Dubina | 1.08 |
| Prolazi | Dostavno gibanje | 0.4 |
| Prolazi | Smjer navoja | Desni navoj |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

Ugao V-profila dolazi od alata (ugao njegovog profila), a ne od operacije. Za desni navoj postprocesor ispisuje program s M03, a za lijevi s M04, s pločicom montiranom za obrnutu rotaciju. Za narezivanje navoja postprocesor upisuje konstantan broj obrtaja (G97).

**Repeat each depth**, na kartici Passes podrazumijevano isključeno, ponavlja svaki prolaz grube obrade na istoj dubini, istom boku navoja i u istoj fazi zavojnice. Ne ponavlja prolaze završne obrade niti prazne prolaze u korijenu. Izlaz G32/G33 sadrži te ponovljene prolaze; ciklusi G76 za Fanuc i Tormach PathPilot odbijaju ovu opciju jer svaku dubinu grube obrade režu samo jednom.

Uz opciju **G76** Fanuc postprocesora, dodatak za obradu za završni prolaz i broj praznih prolaza opisuju provjerene prolaze. Za podrazumijevani metrički navoj sada se upisuje `R0.4` umjesto `R0`, kako bi se izbjegao dodatni prolaz na punoj dubini. G32 ostaje podrazumijevani izlaz. G76 odbija naizmjenično dostavno gibanje, navoj s jednim prolazom ili udvostručeni ugao boka navoja koji nije 0, 29, 30, 55, 60 ili 80 stepeni. Također odbija raspored sa zaokruženim vrijednostima riječi koji ne može odgovarati provjerenom broju prolaza. Ovo su softverske provjere; ponašanje Fanuc G76 s dostavom po boku još treba provjeriti probom na upravljačkoj jedinici. Prije obrade pročitajte program i potvrdite ciklus upravljačke jedinice.

Jezgro za navoje odbija korak, dubinu ili dostavno gibanje koji nisu konačni i pozitivni, kao i posmak ili posmak pri poniranju koji nisu konačni, i u poruci navodi o kojoj je vrijednosti riječ. Za njih ne upisuje nikakva kretanja za navoj.

**Česta odbijanja:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (nema se šta narezati - u prozoru nema udubljenja ispod površine šipke: narezivanje navoja reže MODELIRANI navoj); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (pločica te širine ne odgovara tom koraku - V-profil je širi od žlijeba koji treba izrezati); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (navoj te dubine na šipki tog poluprečnika tjemena prelazi preko ose); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (kod navoja te dubine, unutar njegove tolerancije, udubljenje se ne može razlikovati od tjemena - povećajte dubinu navoja ili suzite toleranciju); "the bar's axis stands ... degrees off the spindle ..." (osa šipke odstupa od vretena za toliko stepeni); "the thread would run more than ... turns ..." (navoj bi imao više od dozvoljenog broja zavoja); "threading needs a positive pitch" (za narezivanje navoja potreban je pozitivan korak) (ili dubina, ili dostavno gibanje).

## Skošenje

<!-- catalog:examples:start -->
**Primjeri**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Bočni pogled na prolaz struganja preko modeliranog skošenja.](../../../operation-paths.svg#Chamfering)

**Namjena:** praćenje skošenja koje model već ima, pod zadanim uglom, pločicom za struganje. Odaberite ovu operaciju umjesto Profile Finish (završna obrada profila) kada treba izrezati samo jedan modelirani konus, unutar uskog prozora.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Ugao od cilindra | 45° |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

**Česta odbijanja:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (model u ovom prozoru nije skošenje pod tim uglom - njegova površina na toj poziciji odstupa od zadanog konusa; modelirajte tu površinu ili suzite prozor na nju); "a chamfer of ... degrees is a face - facing is its own kind" (skošenje pod tim uglom je čeona površina - čeono struganje je zasebna vrsta); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (skošenje pod tim uglom je cilindar - ova vrsta radi samo s konusom).

## Konus

<!-- catalog:examples:start -->
**Primjeri**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Bočni pogled na prolaz struganja duž modeliranog konusa.](../../../operation-paths.svg#TaperTurning)

**Namjena:** praćenje modeliranog konusa između dva zadana prečnika pločicom za struganje.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Donji prečnik / Gornji prečnik | 20 / 16 |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

Prečnici su obećanje koje model mora ispuniti unutar tolerancije.

**Česta odbijanja:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (model nije zadani konus - njegova površina na toj poziciji odstupa od linije konusa; uradite grubu obradu šipke blizu njega ili unesite profil konusa u model); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (taj prečnik nije valjana mjera - krajevi konusa leže na osi ili ...); "a taper that stands on the axis at both ends is a line, not a part ..." (konus koji na oba kraja leži na osi je linija, a ne dio).

## Više prolaza

<!-- catalog:examples:start -->
**Primjeri**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Bočni pogled na prolaze grube i završne obrade duž struganog profila.](../../../operation-paths.svg#MultiPassTurning)

**Namjena:** gruba i završna obrada vanjskog profila u jednoj operaciji: stepenasti prolazi kao u Profile Rough (gruba obrada profila), a zatim završni prolazi koji među sobom dijele ostavljeni dodatak za obradu. Odaberite ovu operaciju umjesto para Profile Rough i Profile Finish (završna obrada profila) kada jedan alat radi oboje.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Prolazi | Dubina rezanja | 0.5 |
| Prolazi | Dodatak za obradu | 0.25 |
| Prolazi | Prolazi završne obrade | 3 |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

**Česta odbijanja:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (struganje u više prolaza bez prolaza završne obrade ostavlja dodatak na pripremku - profil određuje završna obrada); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (toliko završnih prolaza je niz za poliranje, a ne program za struganje - ova vrsta ograničava broj stepenastih prolaza); odbijanja za dubinu rezanja i dodatak za obradu kao kod Profile Rough (gruba obrada profila).

## Profilna obrada

<!-- catalog:examples:start -->
**Primjeri**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Bočni pogled na profilni alat koji ponire u zakrivljeni žlijeb.](../../../operation-paths.svg#FormTurning)

**Namjena:** urezivanje modeliranog oblika (rotacijski žlijeb sa zakrivljenim dnom) profilnim nožem čija se brušena zaobljenost poklapa s njim. Odaberite ovu operaciju umjesto Groove Rough (gruba obrada žlijeba) kada je dno luk koji taj nož ima.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

Nema dubine koju treba zadati: određuje je model, a zaobljenost dolazi od alata.

**Česta odbijanja:** "nothing to form - no surface stands ... down from the bar in this window ..." (nema se šta oblikovati - u ovom prozoru nema površine ispod šipke); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (zaobljenost tog poluprečnika uopće nije luk - ravno dno je posao za široki nož); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (traka te širine izbrušena je dalje nego što seže njena zaobljenost - izbrusite uže ili s plićom zaobljenošću); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (prozor sadrži više oblikovanih površina nego što ovo jezgro programira u jednoj operaciji; podijelite prozor); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (zaobljenost koja odgovara udubljenju na toj poziciji leži na osi ili prelazi preko nje - to je rupa, a rupe su posao za izbušivanje).

## Izbušivanje

<!-- catalog:examples:start -->
**Primjeri**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Bočni pogled na nož za unutrašnju obradu koji prati stijenku postojeće rupe.](../../../operation-paths.svg#BoringTurning)

**Namjena:** struganje unutrašnje stijenke rupe koju dio već ima, nožem za unutrašnju obradu koji vrhom prati stijenku. Odaberite ovu operaciju za unutrašnji prečnik koji model ima; gdje je model pun na osi, ona odbija, jer izbušivanje ne obavlja bušenje.

| Kartica | Postavka | Zadano |
|---|---|---|
| Visine | Sigurnosna visina Z / Z vrha dijela / Z dna dijela | 25 iznad vrha pripremka / vrh modela / dno modela |
| Prolazi | Tolerancija | 0.05 |
| Posmaci | Posmak / Posmak pri aksijalnom spuštanju | 1200 / 300 |

Mjera koju provrt drži proizlazi iz poluprečnika vrha noža za unutrašnju obradu, zadanog na alatu.

**Česta odbijanja:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nema se šta izbušivati - u prozoru nema otvorenog prostora rupe: na toj poziciji na osi je puni metal, a bušenje nije zadatak ove operacije za provrt); "the window's bottom stands within the nose's reach of the hole's floor ..." (dno prozora je unutar dosega vrha alata od dna rupe); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (vrh prozora je unutar dosega vrha alata od gornje površine - spustite gornji Z na zadanu vrijednost ili niže); "nothing to bore - the window holds no wall off the axis" (nema se šta izbušivati - prozor ne sadrži nijednu stijenku izvan ose).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
