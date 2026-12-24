+++
title = "Redoslijed operacija"
description = "Kako poredati operacije posla i kako vam CamCraft pomaže provjeriti redoslijed."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Redoslijed u programu tehnološka je odluka i jedna je od glavnih vještina u CAM-u. Iste operacije drukčijim redoslijedom mogu rezati brže, omogućiti bolje držanje, ostaviti finiju površinu ili slomiti alat. CamCraft postprocesira operacije redoslijedom kojim ih prikazuje preglednik, pa je redoslijed koji odaberete ujedno redoslijed kojim stroj radi.

## Načela i razlozi

- **Najprije čeono glodanje.** Čeonim glodanjem nastaju jedna ravna baza i poznat Z. Svaka dubina koja slijedi mjeri se od površine koju ste rezali, a ne od grubog reza pilom.
- **Gruba obrada prije završne.** Gruba obrada uklanja većinu materijala i ostavlja ravnomjeran dodatak za obradu. Prolaz završne obrade zatim reže uz malo i stalno opterećenje, što održava progib i trošenje alata ujednačenima, a površinu jednoličnom.
- **Teški rezovi dok je izradak krut.** Glavninu materijala uklonite dok je pripremak još puni blok. Tanke stijenke, visoka rebra i mali ispusti dolaze posljednji jer se, kada jednom stoje samostalno, savijaju, vibriraju i mogu se pomaknuti pod rezom.
- **Najprije veliki alati, zatim mali za ono što su veliki ostavili.** Veliko glodalo brzo uklanja materijal, ali ne može ući u uske kutove. Manje zatim čisti samo ono što je ostalo, pa kratko reže i manje se troši.
- **Provrti u koracima.** Najprije zabušite ili centrirajte kako bi svrdlo počelo centrično, zatim bušite, a potom razvrtajte, obradite provrt bušačkom motkom, urežite navoj ureznikom ili ga izradite glodalom za navoje. Hoće li se bušiti prije ili poslije džepa na istom mjestu ovisi o odvođenju strugotine i o proboju: bušenje prije džepa daje glodalu za džep početni provrt, a kod bušenja poslije džepa svrdlo nailazi na ravno dno umjesto na isprekidano.
- **Skošenja i skidanje srha na kraju.** Rub skinite tek nakon što su plohe koje ga tvore završno obrađene, inače sljedeći prolaz ostavlja novi srh ili uklanja skošenje.
- **Izmjene alata nasuprot grupiranju po značajkama.** Ako se sve operacije za jedan alat izvode zajedno, štede se izmjene alata. Ako se sve operacije za jednu značajku izvode zajedno, može se uštedjeti na ponovnom pozicioniranju, a gruba obrada i završna obrada značajke ostaju vremenski blizu. Nijedan pristup ne pobjeđuje uvijek: dajte prednost manjem broju izmjena, osim ako se izradak pomiče ili hladi između prolaza koji se moraju podudarati.
- **Grupirajte po stezanjima.** U prvom stezanju napravite sve što je drugom potrebno da bi se izradak mogao držati i pozicionirati: čistu baznu plohu, pravokutno obrađen rub, provrt za pozicioniranje. Pogledajte [Stezanja](@/guide/set-up/setups.md).
- **Tokarenje.** Poravnajte čelo, napravite grubu obradu izvana, završnu obradu izvana, utor, navoj, a zatim odrežite izradak. Unutarnju obradu (bušenje i izbušivanje) obavite prije nego što izradak oslabe duboki utori ili veliki prepust.
- **Višeosna obrada.** Grupirajte prolaze koji imaju isti nagib ili kut zakretanja i odredite redoslijed zakretanja tako da rotacijska os prijeđe što manji put.

Ovo su navike, a ne zakoni. Tanak i dug izradak možda je bolje završno obraditi usred programa kako bi ostao krut, a mekom materijalu zasebna završna obrada možda uopće nije potrebna. Birajte prema izratku koji je pred vama.

## Kako CamCraft podržava redoslijed

### Promjena redoslijeda

Povucite operaciju u pregledniku da biste je premjestili ili pozovite MCP alat `reorder_operation` da biste jednu premjestili ispred ili iza druge operacije istog stezanja. Oba načina izvršavaju istu naredbu koja se može poništiti, pa jedno poništavanje vraća premještanje. Premještanje operacije u drugo stezanje odbija se: operacija pripada jednom stezanju, stoga je umjesto toga izradite ondje.

Redoslijed se sprema s projektom i jedini je redoslijed u programu. Čita ga postprocesiranje, a tako i simulacija i preostali materijal, pa je ono što vidite u pregledniku ono što se postprocesira i simulira. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md).

### Kasnije operacije vide ranije

O samim vrstama operacija pogledajte [Operacije](@/guide/operations/_index.md).

CamCraft reže pripremak operaciju po operaciju, redoslijedom programa, pa svaka operacija vidi materijal koji su ostavile ranije operacije:

- **3D Pocket** ima opciju **Rest roughing**: završni niz prolaza koji s upola manjim korakom reže ono što su prolazi po razinama ostavili.
- Provjere dosega i držača alata u operaciji **Drill** čitaju površinu koju ostavljaju ranije operacije tog stezanja. Bušenje nakon džepa provjerava se prema dnu džepa, a ne prema izvornom vrhu pripremka.
- Novo stezanje može preuzeti pripremak od onoga što ostavlja stezanje prije njega, pa verifikacija, obrada ostataka materijala i provjere stezne naprave u tom stezanju vide obrađeni izradak. Pogledajte [Prijenos pripremka u sljedeće stezanje](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Zbog toga premještanje jedne operacije može promijeniti ono što radi druga. Nakon promjene redoslijeda ponovno generirajte operacije koje slijede iza nje i provjerite rezultat.

### Odbijanja koja ovise o redoslijedu

CamCraft radije odbija nego da reže po lošem programu (pogledajte [Kako čitati odbijanje](@/guide/reference/refusals.md)). Neka odbijanja proizlaze iz redoslijeda jer se alat provjerava prema materijalu koji u tom trenutku stoji ondje:

- Svrdlo čiji spiralni žlijeb ne doseže dno rupe odbija se uz poruku kao što je "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (spiralni žlijeb alata prekratak je, pa drška iza njega ulazi u neobrađeni materijal, što je sudar). Budući da provjera očitava pripremak koji ostavljaju ranije operacije, premještanje bušenja iza džepa koji je spustio površinu može ukloniti to odbijanje, a premještanje ispred džepa može ga vratiti.
- Drška ili držač alata koji se nalazi u praznom prostoru, jer je ranija operacija istog stezanja ondje uklonila materijal, ne odbija se. CamCraft svako odbijanje zbog drške ili držača alata ponovno provjerava prema onome što su ranije operacije ostavile, kao što to čini za brze hodove i poniranja. Odbijanje ostaje na snazi za brzi hod, pomak s naginjanjem i prvi pomak ciklusa te svugdje gdje se raniji materijal ne može očitati. Držač alata iznad materijala koji još stoji i dalje se odbija.
- Ureznik se procjenjuje prema jezgri navoja. Ureznik čiji je korak navoja pregrub da bi ostala jezgra odbija se uz poruku koja to izričito navodi ("tap leaves no thread core" (ureznik ne ostavlja jezgru navoja)).

Provjerava se i redoslijed. Ureznik ili glodalo za navoje provjerava se prema pripremku kakav ostavlja program prije njega: rupa koju nijedna ranija operacija tog stezanja nije otvorila dovoljno duboko odbija se uz poruku koja tu rupu imenuje ("the hole at (x, y) is not drilled yet" (rupa na tom položaju još nije izbušena)). Poredajte operacije ovako: zabušivanje, bušenje, zatim glodanje navoja ili urezivanje, i potvrdite to simulacijom.

Prolazna rupa može izlaziti u otvoreni prazni prostor ispod dijela. Kada je svrdlo prošlo kroz ušicu u međuprostor, na primjer u razmak između dviju ušica vilice ili u prazni prostor ispod prevjesa, ureznik ili glodalo za navoje smiju sići u taj međuprostor. Provjera očitava materijal koji su ranije operacije stvarno ostavile iznad rupe, a ne samo gornju površinu. Pripremak koji nijedno svrdlo nije otvorilo i dalje se odbija.

### Simulacija kao provjera

Prije postprocesiranja prođite **Simulate** korak po korak, redoslijedom programa, a pomoću **Deviate** pogledajte gdje je ostao materijal ili gdje je program zarezao u dio. Pogrešan redoslijed često se najprije pokaže ondje: alat koji reže zrak, prolaz završne obrade koji nailazi na debelu stepenicu, svrdlo koje ulazi u neobrađeni materijal.

## Razrađeni primjer

Mala ploča, 80 x 50 x 20 mm, s džepom, četiri prolazne rupe i skošenim vanjskim rubom. Prva verzija, redoslijedom kojim su operacije izrađene:

| # | Operacija | Alat |
|---|---|---|
| 1 | Skošenje vanjskog ruba | Glodalo za skošenja od 90 stupnjeva |
| 2 | Džep (završna obrada, puna dubina) | Vretenasto glodalo 6 mm |
| 3 | Bušenje četiri rupe | Svrdlo 8 mm |
| 4 | Poravnavanje gornje plohe | Čeono glodalo 50 mm |
| 5 | Džep (gruba obrada) | Vretenasto glodalo 12 mm |

Nakon promjene redoslijeda u pregledniku (ili pomoću `reorder_operation`):

| # | Operacija | Alat |
|---|---|---|
| 1 | Poravnavanje gornje plohe | Čeono glodalo 50 mm |
| 2 | Džep (gruba obrada) | Vretenasto glodalo 12 mm |
| 3 | Džep (završna obrada) | Vretenasto glodalo 6 mm |
| 4 | Bušenje četiri rupe | Svrdlo 8 mm |
| 5 | Skošenje vanjskog ruba | Glodalo za skošenja od 90 stupnjeva |

Zašto je drugi redoslijed bolji:

- Čeono glodanje premješta se na početak, pa se svaka kasnija dubina mjeri od obrađene gornje plohe.
- Džep je podijeljen na dva koraka: prvo gruba obrada, zatim završna obrada. Veliki alat uklanja glavninu materijala, a mali samo čisti i obavlja završnu obradu, umjesto da mali alat radi sve.
- Rupe slijede nakon džepa, pa svrdlo ne prekida stijenka džepa preostala nakon grube obrade, a njegov se doseg provjerava prema površini koja tada postoji.
- Skošenje dolazi posljednje, nakon što su dovršeni gornja ploha i rubovi džepa koje ono obara, tako da nijedan kasniji prolaz ne ostavlja srh na njemu.
- Veliki alati rade prvi, a osjetljiva završna obrada izvodi se posljednja.

Da biste od prvog popisa dobili drugi, premjestite „Poravnavanje gornje plohe“ i grubu obradu džepa na vrh, zatim završnu obradu džepa i bušenje, a „Skošenje vanjskog ruba“ na kraj. Potom pokrenite simulaciju i provjerite rezultat prije postprocesiranja.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
