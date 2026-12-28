+++
title = "Operace 3D frézování"
description = "Jeden oddíl pro každý druh 3D frézování: k čemu slouží, jeho hlavní nastavení a výchozí hodnoty, co se u něj vybírá a s jakými odmítnutími se setkáte nejpravděpodobněji."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka je referencí pro druhy operací ve skupině **Milling 3D** na pásu karet [operace](@/guide/operations/_index.md): 3D Pocket, 3D Finish a Deburr. Informace o samotných kartách a o tom, co se vybírá kliknutím, najdete na uvedené stránce; co obecně znamená odmítnutí, popisuje stránka [Jak číst odmítnutí](@/guide/reference/refusals.md).

Délky jsou v mm (v palcovém dokumentu v palcích), posuvové rychlosti v mm/min (in/min). Níže uvedené výchozí hodnoty má nově vytvořená operace na začátku: posuvová rychlost 1200, posuvová rychlost zanoření 300, sousledné frézování zapnuto, výška bezpečné vzdálenosti 25 nad horní plochou polotovaru, horní mez na vrchu modelu, spodní mez na spodku modelu, hloubka řezu 5 a boční krok 3. Operace se změněným typem si ponechá čísla, která už měla. Nová operace 3D Pocket vytvořená s nástrojem nastaví šroubovici nájezdu na 0.4 x poloměr nástroje, zaokrouhleno na 0.01 mm a omezeno na poloměr nástroje. Bez nástroje je počáteční poloměr šroubovice 1.

Tyto tři druhy operací vycházejí přímo z modelu: oblast, ve které pracují, je stín modelu při pohledu shora a úrovně, plochy a hrany pocházejí z facet modelu. Deburr může svou sadu hran zúžit vybranými řetězci, jak je popsáno níže. 3D Pocket a 3D Finish používají nastavení hranic (Boundary) na kartě Geometry (vymezení, ofset, další hranice) k obrábění menší oblasti; **3D Pocket** také podporuje **Do not touch**, tedy chráněné plochy a hrany (břity, stopka a držák nástroje se jim vyhýbají při každém řezu, nájezdu, zdvihu u skořepin, zbytkovém průchodu a propojení rychloposuvem s nastavenou bezpečnou vzdáleností **Clearance** plus **Stock to leave**; při výběru jsou zvýrazněny v zobrazovacím okně). Deburr nemá žádnou oblast k ohraničení.

**Nekompatibilní změna souboru:** ochrana Do not touch používá formát projektu verze 73. Sestavení, která čtou pouze verzi 72 nebo starší, novější soubor odmítnou, místo aby ochranu zahodila. Starší projekty se načtou s prázdnou ochranou. Pokud potřebujete starší sestavení, ponechte si starší kopii.

V upnutí pro frézování zarovnaném podle dílu čtou **3D Pocket**, **3D Adaptive** a **3D Finish** model, výšky a ovládací prvky oblasti v souřadném systému tohoto upnutí. Vybrané zdrojové plochy a ovládací prvky hranic (Boundary) jsou tam podporovány. Tím se nepovoluje naklopení roviny operace ani jiné neověřené druhy operací; ty jsou nadále odmítány a odmítnutí je jmenuje. Viz [Upnutí](@/guide/set-up/setups.md).

Každý druh operace kontroluje svůj nástroj: 3D Pocket provádí řez stopkovou frézou s rovným čelem, kulovým nástrojem nebo frézou s rohovým rádiusem, 3D Finish kulovým nástrojem (nebo, pouze ve vzoru Waterline, stopkovou frézou s rovným čelem či frézou s rohovým rádiusem), Deburr frézou na srážení hran. Nesprávný nástroj je odmítnut a hlášení uvede jeho název ("'<tool>' is a <kind>; a <operation> operation cuts with a ...") a dokument bez vhodného nástroje vás vyzve, abyste jej přidali do knihovny nástrojů.

Modrá ukazuje pohyb operace; čárkovaná oranžová ukazuje nájezd a odskok; šedá ukazuje obrobek. Tato schémata nejsou vygenerované NC dráhy a nemají žádné měřítko.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Pohled na průchody hrubování v po sobě jdoucích úrovních kolem 3D modelu.](../../../operation-paths.svg#Pocket3D)

**Použití:** hrubování 3D dílu po úrovních, od Top Z dolů po Bottom Z. Na každé úrovni nástroj odebírá materiál kolem toho, který vystupuje nad ni, takže úrovně sledují tvar modelu, a ne jedno rovné dno. Zvolte ji místo 2D Pocket, když má díl 3D tvar, a ponechte na polotovaru přídavek, který odebere 3D Finish.

**Výběr:** není potřeba; hrubuje kolem celého modelu. Operace, které jsou v programu před ní, se berou v úvahu: řez probíhá jen tam, kde po nich ještě stojí materiál.

Dráha hrubování pro celý model odebírá materiál až k obrysu polotovaru, včetně polotovaru daleko mimo siluetu modelu. U zářezu otevřeného do strany vyjíždí za otevřenou hranu, aby nezanechala hřeben o šířce poloměru nástroje. Ostatní díly zůstávají chráněny; dráha, jejíž řez zasáhne některý z nich, vyvolá varování a nelze ji zpracovat postprocesorem. Vybrané oblasti a oblasti řízené hranicemi (Boundary) si zachovávají stanovené meze. **3D Adaptive** používá tutéž dráhu hrubování se svou adaptivní strategií.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Hloubka řezu | 5 |
| Výšky | Přeskok pod výškou bezpečné vzdálenosti (výška odskoku Z) | vypnuto: každé propojení vystoupá do výšky bezpečné vzdálenosti Clearance Z |
| Průchody | Boční krok | 3 |
| Průchody | Přídavek k ponechání | 0 |
| Průchody | Strategie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Průchody | Průchod začíná na | Auto (Inside, Outside: čtou je Waterline, Offset rings a náhradní úrovně Adaptive) |
| Průchody | Optimal load (% z D) | přibližně 14.6 (používá Adaptive a Offset rings) |
| Průchody | Metoda (pouze Adaptive) | Spirálová (trochoidální) |
| Průchody | Ofsetové skořepiny | vypnuto |
| Průchody | Zbytkové hrubování | vypnuto |
| Průchody | Optimalizace posuvové rychlosti | vypnuto |
| Náběh / výjezd | Nájezd | Šroubovice, poloměr podle velikosti nástroje (1 bez nástroje); k dispozici jsou také zanoření (Plunge), Ramp a Arc |
| Náběh / výjezd | Mezi průchody / Mezi úrovněmi | Zůstat dole / Rovina bezpečné vzdálenosti |

Adaptive plánuje každou úroveň při konstantním zatížení; úroveň, kterou jeho plánovač odmítne, se obrobí pomocí Offset rings a u dráhy je to uvedeno. Taková úroveň začíná své kroužky tam, kde určuje **Pass starts at** (Inside nebo Outside); při volbě Auto si ponechá pořadí Offset rings a poznámka k dráze uvede stranu. U strategie Adaptive volí **Method** mezi Spiral a Trochoidal. Trochoidální metoda čistí každou úroveň smyčkami, které zůstávají uvnitř oblasti této úrovně. Smyčky mají vlastní nájezd šroubovicí otvoru a propojují se v rovině odskoku, takže nastavení nájezdu (Entry) a propojení se na trochoidální úrovni nečtou. Úroveň, kterou smyčky nedokážou obrobit, se obrobí řezem podle plánu Spiral a u dráhy je uvedeno její Z. Ofsetové skořepiny (Offset shells) a zbytkové hrubování (Rest roughing) si ponechávají Offset rings. **Offset shells** nechá kroužky sledovat povrch modelu mezi úrovněmi, takže strmá stěna se obrábí jako po vrstevnicích (waterline), a ne do schodů. **Rest roughing** přidá závěrečnou řadu úrovní s polovičním krokem na to, co úrovně nechají stát. **Feed optimization** zpomalí místa s větším záběrem pod naprogramovanou posuvovou rychlost (nikdy ji nepřekročí).

**Největší boční krok.** Boční krok širší, než kolik obrobí špička nástroje, ponechá hřebínky mezi řádky strategií Zigzag a Auto nebo sloupek uprostřed prstenců strategie Waterline. Mez tedy závisí na špičce a prstence snesou poloviční boční krok oproti řádkům:

| Nástroj | Zigzag a Auto | Waterline |
|---|---|---|
| Plochá stopková fréza | průměr | polovina průměru |
| Toroidní | rovná část (průměr minus dva rádiusy rohu) nebo 0.6 průměru, podle toho, co je větší | polovina této hodnoty |
| Kulový nástroj | 0.6 průměru | 0.3 průměru |
| Fréza s vyměnitelnými destičkami s úhlem nastavení menším než 90 stupňů | rovná část na špičce: 48.4 mm u 45stupňové čelní frézy, přestože její uvedený průměr je 60 mm | polovina rovné části na špičce: 24.2 mm |

Kulový nástroj nebo toroidní nástroj s velkým rohovým rádiusem ponechá na své mezi hřebínky vysoké nejvýše desetinu svého průměru.

Širší boční krok je odmítnut a hlášení to konkrétně uvede ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)"). Rotary Offset a Multi-Axis Rough mají stejné meze.

Když **3D Adaptive** přejde náhradně na Offset rings, vyvolá varování **Adaptive fell back to Offset rings**, které započítá jednu položku za každou takto nahrazenou úroveň (a oblast). Stav na stránce operace vypíše pod varováním každou poznámku o náhradě: poznámky jmenují každou oblast a důvod, proč ji adaptivní plánovač nedokázal obrobit. Například ofsetová skořepina si ponechává Offset rings, protože zvednuté návraty adaptivního plánu jsou ověřeny jen v rovině. Varování o náhradě je pouze informativní: **postprocesing se neblokuje**, protože kroužky stále procházejí ověřením. Varování na kolizi nebo zaříznutí do dílu nadále blokuje postprocesing. Chcete-li plán řezu změnit, zkontrolujte jmenovanou oblast, upravte její strategii nebo parametry a poté dráhu znovu vygenerujte.

**Přejezdy vedle zbylého polotovaru.** Kde dřívější operace ponechala na stěně zbytek polotovaru (například přídavek, nebo když byl nástroj pro roh příliš široký), přejezd, který vedle této stěny sjíždí dolů, jím neprojíždí rychloposuvem. Rychloposuvem sjede dolů těsně nad zbylý polotovar a dál pokračuje posuvovou rychlostí zanoření po téže přímce. U kulového nástroje nebo nástroje s rohovým rádiusem se počítá i s rohem nástroje: rychloposuv, při kterém by zaoblený roh prošel zbylým polotovarem vedle stěny, se stejným způsobem provede posuvovou rychlostí. Poznámky k dráze to uvádějí a Verify odmítne rychloposuv takovým polotovarem, který v programu ještě zůstal, a v hlášení jej uvede.

**Běžná odmítnutí:** "nothing to cut: the model fills the pocket at every level" (není co řezat: model vyplňuje kapsu v každé hladině); "nothing left to cut - the operations ahead in the program already machined this area" (nezbývá co řezat: předchozí operace v programu už tuto oblast obrobily); "helix radius must be positive and at most the tool radius" (poloměr šroubovice musí být kladný a nejvýše roven poloměru nástroje); "optimal load must be in (0, 50] % of the tool diameter" (optimální zatížení musí být v uvedeném rozsahu průměru nástroje); "retract plane sits inside the material" (rovina odskoku leží uvnitř materiálu).

Když prostor zbývá, ale fréza se do něj nevejde, hlášení o odmítnutí uvede průměr nástroje a přídavek. Menší nástroj použijte nebo přídavek zmenšete jen tehdy, pokud to zakázka dovoluje. Liší se to od modelu, který vyplňuje každou hladinu, kde není co odebírat.

Před vygenerováním operace 3D Pocket se svislým nástrojem CamCraft kontroluje, zda by širší stopka nebo držák nástroje dosáhly na materiál v úrovni **Bottom of Part Z**. Odmítne se i pouhý dotyk. Hlášení uvede nástroj a pásmo jeho stopky nebo držáku: zvyšte Bottom of Part Z nebo použijte nástroj s větším dosahem. Tato konzervativní kontrola hloubky nezohledňuje volné místo po stranách ani dříve odebraný materiál, takže hluboká úloha může být odmítnuta i tam, kde se zdá, že po stranách je dostatečná bezpečná vzdálenost.

3D Pocket přijímá počáteční bod a bod výjezdu. V každé hladině nástroj sestupuje na prvním prstenci v bodě nejbližším počátečnímu bodu. Řádky Zigzag začínají od svého bližšího konce. Operace končí na posledním prstenci v bodě nejbližším bodu výjezdu. Nemožný výběr je odmítnut a hlášení jej uvede. Adaptive a zbytkové hrubování (Rest) tyto výběry odmítnou a hlášení je uvede.

Kruhová hladina v režimu Adaptive použije krátkou spirálu. Šum ze zaokrouhlování ofsetu v obrysu už nevede k plánu třikrát delšímu, než je třeba.

Zbytková operace (3D Pocket, Multi-Axis Rough, zbytkové 2D Pocket nebo 2D Adaptive) simuluje předchozí operace ve své úloze na pozadí. Volání z GUI a MCP zůstávají během přípravy operace responzivní.

Když průchod znovu začíná uvnitř hladiny po přeskoku přes Retract Z (odskok) nebo Clearance Z (výška bezpečné vzdálenosti), například na vzdálené straně ostrůvku, CamCraft kontroluje, zda už nějaký dřívější přímý řezný pohyb v této hloubce nebo pod ní prošel přes bod nového začátku a tím prokázal, že celý kruh nástroje je volný (oblouky volnost celého kruhu neprokazují). Pokud volnost celého kruhu není prokázána a **Entry** není **Plunge**, CamCraft v tomto pořadí zkouší následující sestupy, aniž by křížil dřívější pohyb nebo provedl zanoření do plného materiálu: vlastní **Entry** operace (**Helix**, **Ramp** nebo **Arc**) z roviny řezu nad hladinou; cik-cak rampu podél průchodu (poznámka `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); nebo přímé zanoření (poznámka `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Když je **Entry** nastaveno na **Plunge** a nástroj řeže přes střed, nebo když je prokázáno, že celý kruh je volný, provede se při novém začátku zanoření bez poznámky.

Pokud má nástroj vypnutou volbu **Centre cutting**, při novém začátku průchodu uvnitř hladiny se také kontroluje, zda dřívější řezné pohyby v této hloubce nebo pod ní odebraly materiál pod jádrem nástroje (do poloviny poloměru nástroje, tedy čtvrtiny průměru nástroje, od osy nového začátku). Když je pod jádrem stále plný materiál, CamCraft zkusí **Helix** nebo cik-cak rampu podél prvního řezu, a pokud se nevejde ani jedno, operaci odmítne a uvede její název (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Když dřívější řezy materiál pod jádrem odebraly, CamCraft přesto nejprve zkusí čistý **Helix** nebo **Ramp**; pokud se nevejde ani jedno, operaci neodmítne a provede zanoření nad uvolněným jádrem s poznámkou `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Vybrané plochy omezují vybírání.** 3D Pocket s výběrem ploch vybírá pouze půdorys vybraných ploch, který se určí stejně jako v operaci 3D Finish a ořízne se na obráběnou oblast. Výběr, který nemůže vybírání omezit, je odmítnut a hlášení jej uvede; nebere se jako celý model: žádná plocha, stěna viděná z hrany ve směru osy nástroje, výběry na několika modelech nebo půdorys mimo obráběnou oblast. 3D Pocket bez výběru nebo s výběrem celé entity vybírá celý model. Kapsa otevřená k hraně součásti se obrábí řezem až za její otevřenou hranu, stejně jako v 2D Pocket; zářez užší než nástroj je odmítnut a hlášení jej uvede.

**Nástroj, který neřeže přes střed (fréza pro čelní frézování).** CamCraft vstupuje do každé hladiny v tomto pořadí: z volného prostoru mimo součást a potom najetí ze strany posuvovou rychlostí; jinak po rampě; nikdy zanoření do kovu. 3D Pocket přes celý model vstupuje s každým takovým nástrojem do každé hladiny tak, že provede zanoření ve volném prostoru mimo polotovar, a to u plánů Adaptive a u Offset rings a Waterline se začátkem **Outside**. **Stock to leave** tento volný pás rozšiřuje, takže se do hladiny vstupuje z volného prostoru i tehdy, když se ponechává přídavek. Uvnitř hladiny sjede nástroj při novém začátku průchodu po zdvihu nejprve dolů na nejbližším konci dřívějšího přímého řezu, který neleží dál než jeden průměr nástroje a kde je kruh nástroje už uvolněný, a odtud najede posuvovou rychlostí; kde takový konec není prokázán, platí výše uvedené pravidlo pro nájezd. Spojovací přejezd ani přejezd k novému začátku nikdy nekříží pohyb posuvovou rychlostí, který už byl v hloubce této hladiny proveden. Nástroj může provést zanoření také tam, kde předchozí část programu (nebo vlastní zbytková část operace v jejím hrubém průchodu) odebrala vše pod jeho kruhem, takže fréza pro čelní frézování při dokončování po hrubování sjede přímo dolů tam, kde hrubování odebralo polotovar, místo aby sjížděla po rampě shora.

U hladin Offset rings a Waterline se začátkem **Outside** se na prstenec, na který dosáhne volný prostor vedle polotovaru, najíždí ze strany: nástroj sjede dolů ve volném prostoru vedle polotovaru a najede přímo od nejbližší hrany polotovaru, místo rampy nebo šroubovice. Tento nájezd se použije jen tam, kde je prokázáno, že je volný vůči celému obrysu polotovaru, a nekříží vlastní řez hladiny; jinak si prstenec ponechá výše popsaný nájezd. Prstence těchto hladin se postprocesorem vypisují jako proložené oblouky, ne jako mnoho krátkých úseček.

Když je zapnuto **Entry positions (pre-drilled)**, v každé hladině obyčejného postupu se provede zanoření přímo dolů v ověřené díře po vrtáku z předchozí operace Drill v témže upnutí; viz [Nájezd do předvrtané díry](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Hrubování kapsy 3D v CamCraft: hladiny Waterline odebírají polotovar nad zakřiveným povrchem kopule](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Pohled na rovnoběžné dráhy dokončování sledující zakřivený povrch.](../../../operation-paths.svg#Finish3D)

**Použití:** dokončování 3D povrchů kulovým nástrojem na zadanou toleranci. Jeden druh operace obsahuje všechny dokončovací vzory; vzor volte podle tvaru obráběného terénu. Použijte ji poté, co operace 3D Pocket součást vyhrubovala.

**Výběry:** žádné nejsou potřeba; dráha pokrývá celý model. Při nastavení Boundary (hranice) se dráha pro celý model ořízne na danou oblast a opouští ji a znovu do ní vstupuje přes rovinu bezpečné vzdálenosti.

Volba **Do not touch** v **Geometry > Boundary > Boundaries** (hranice) chrání v operaci 3D Finish také plochy modelu nebo řetězce hran. Zvolte **Pick protected**, vyberte prvky, zvolte **Done**, nastavte **Clearance** a potom stiskněte **Apply**. CamCraft omezí oblast dokončování tak, aby celá sestava nástroje (břity, stopka a držák nástroje) zůstala volná od hloubek řezu až po rovinu bezpečné vzdálenosti. Hodnota Clearance (bezpečná vzdálenost) se přičítá ke kladné hodnotě **Stock to leave**. Závěrečná kontrola zahrnuje řezy, nájezdy, zdvihy a přejezdy rychloposuvem; nebezpečná dráha je odmítnuta a nelze ji zpracovat postprocesorem. Chráněné prvky zůstávají zvýrazněné, dokud je operace vybraná.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Top Z / Bottom Z | horní / spodní úroveň modelu: rovina prvního prstence a rovina poslední hladiny |
| Výšky | Přeskok pod výškou bezpečné vzdálenosti (výška odskoku Z) | vypnuto |
| Průchody | Vzor | Parallel |
| Průchody | Výška hřebínku | 0.05 |
| Průchody | Tolerance tětivy | Auto: čtvrtina výšky hřebínku |
| Průchody | Boční krok | Auto: z výšky hřebínku a nástroje podle vztahu pro hřebínky |
| Průchody | Minimální krok | Automaticky |
| Průchody | Rampa mezi řádky / nájezdy na prstence po rampě | vypnuto / vypnuto |
| Průchody | Úhel rampy (při rampování) | 45° |
| Průchody | Boční krok na strmých plochách (jen Steep and shallow) | Automaticky |
| Průchody | Referenční koule (jen Pencil) | Žádná: každý vnitřní (konkávní) roh |
| Posuvové rychlosti | Nejprve průchod po hranici (jen Parallel) | vypnuto |
| Posuvové rychlosti | Posuvová rychlost na hranici (s průchodem po hranici) | Auto: posuvová rychlost operace |

**Boundary pass first** provede před řádky rastru Parallel jeden řez podél jeho hrany posuvovou rychlostí **Boundary feed** (na hranici). Každý řádek pak začíná v materiálu, který tento průchod už odřezal, takže odebírá jen svůj boční krok. Průchod sleduje obdélník okolo řádků rastru. Má tato omezení:

- Funguje jen se vzorem Parallel. Každý jiný vzor je při zapnutém políčku odmítnut.
- Vyžaduje kulový nástroj. Plochá stopková fréza nebo fréza s rohovým rádiusem je při zapnutém políčku odmítnuta.
- Obdélník musí být hranou oblasti, kterou obrábějí řezy řádků. Kruhová oblast, oblast ve tvaru L nebo směr natočený vůči stranám oblasti se odmítne: průchod by část hrany ponechal neobrobenou. Hlášení uvede bod, na který průchod nedosáhne.
- Počáteční bod a bod výjezdu jsou při zapnutém políčku odmítnuty.
- Nastavení hranice, vybrané plochy a položky **Do not touch** ořezávají tento průchod stejně jako každý jiný pohyb. Průchod nesleduje hranu, kterou tím vytvoří. Pokud se zařezávají do rastru, je operace při zaškrtnutém políčku odmítnuta: zmírněte je, nebo políčko vypněte.

Chcete-li operaci vygenerovat bez tohoto průchodu, políčko vypněte.

**Chord tolerance** omezuje chybu, když proložené úsečky a oblouky sledují model. Je nezávislá na **Cusp height**, která určuje rozestup průchodů. Tento řádek je skrytý pro Pencil, Corner a Geodesic, které toto nastavení nepoužívají.

U vzorů, které po mělkých průchodech přidávají prstence na stěnách, je výchozí hodnotou **Passes > Steep flanks** volba **Waterlines**. Chcete-li vynechat prstence na stěnách strmějších než 45°, vyberte **Leave uncut** (`waterlines: false`). Operace upozorní, že strmé stěny zůstanou neobrobené. Před další operací zkontrolujte zbývající polotovar. Pokud nevznikne žádný mělký řez, generování operaci odmítne. Waterline, Blend a Morph tyto prstence vyžadují.

**Fill openings** je ve výchozím stavu **Off**: dráha sleduje model i s dírami a vším ostatním. Zadáte-li šířku, uzavřené díry a kapsy, do kterých se kotouč této šířky nevejde, se na svém okraji zakryjí víkem, takže průchody přejdou nad nimi a jejich stěny zůstanou neobrobené. Víko navazuje přes otvor na okolní povrch, takže průchody nad ním zůstávají plynulé. Kde je okraj pro takové proložení příliš vysoký, příliš široký nebo má příliš málo bodů, otvor si ponechá ploché víko a poznámka k dráze uvádí, u kolika otvorů se to stalo. Kontrola zaříznutí stále používá skutečný model. Geodesic, Pencil a Corner neumějí otvory vyplňovat a jsou odmítnuty s uvedením svého názvu; vypněte **Fill openings** nebo vyberte jiný vzor.

Když je zapnuto **Ramp ring entries**, prstencová rampa, kterou nelze vytvořit, způsobí odmítnutí operace; nenahradí se přímým zanořením, protože nic neprokazuje, že se zanoření vyhne zbývajícímu polotovaru. Hlášení o odmítnutí uvádí výšku odmítnuté rampy ("ramp entry at z ... refused" – nájezd po rampě odmítnut). Použijte ověřené volné přiblížení nebo jinou strategii dokončování.

**Gap link** (`gap_link`) určuje, jak 3D Finish překoná mezeru mezi úseky na povrchu. Výchozí **Jump** ponechává přeskok s odskokem. **Straight** zkusí spojení posuvovou rychlostí ve výškách špičky na koncích úseků a zkontroluje dráhu koule vůči modelu. Kde by tato spojnice vedla řez do modelu, CamCraft ponechá spojení Jump. Straight proto nezaručuje nepřerušený pohyb posuvovou rychlostí přes každou mezeru. Tato volba platí pro úseky rastru; geodetické prstence si své přeskoky ponechávají. Starší projekty si ponechávají Jump.

Když je zapnuto **Hop below clearance (Retract Z)**, spojení mezi dvěma prstenci na stejné úrovni probíhá ve výšce odskoku. CamCraft toto spojení kontroluje vůči modelu s koulí taženou po dráze. Pokud by se spojení dotklo modelu, proběhne místo toho ve výšce bezpečné vzdálenosti. Mění se pouze výška tohoto spojení. Spojení, které model mine, si ponechá výšku odskoku. Sjezd k dalšímu prstenci se kontroluje z výšky, kterou spojení používá.

U kulového nástroje se hloubka řezu nezadává: úrovně klesají o 2 x sqrt(poloměr nástroje x Cusp height), takže hřebínek pod koulí odpovídá přibližně hodnotě Cusp height (při hrubé hodnotě Cusp height je o něco větší).

**Stopková fréza s plochým čelem nebo s rohovým rádiusem (pouze Waterline).** Vyberte vzor Waterline a zadejte **Stepdown**. Každá úroveň od Top po Bottom se obrábí jako celé smyčky kolem součásti přímými pohyby, naplánované podle vlastního tvaru frézy, takže na mírně skloněných plochách mezi úrovněmi zůstávají stupínky. Nástroj jede rychloposuvem nejníže 1 mm nad horní plochou modelu a polotovaru a odtud posuvovou rychlostí sjíždí dolů a vyjíždí nahoru. Úrovně se plánují na importované síti a kontrolují se vůči ní, stejně jako u kulového nástroje: výchozí síť ze STEP může ležet až 0.005 mm uvnitř skutečného povrchu, takže dráha, která síť míjí, může zasahovat až o tolik do CAD modelu. Verify tyto řezy kontroluje na zaříznutí se skutečnou frézou a měří polotovar, který po nich zůstane. Stupínky mezi úrovněmi se zobrazí jako poznámka o hřebíncích a neblokují postprocesing, takže čistá operace Waterline postprocesorem projde. Polotovar v rohu užším než fréza je uveden v hlášení ("... mm left near move <n> where the flat or bull-nose cannot form the model") a blokuje postprocesing: použijte nástroj, jehož poloměr se do rohu vejde. Každý jiný vzor tyto nástroje odmítne s uvedením jejich názvu. Fill openings, nájezdy po rampě, přímá spojení přes mezery, zadaná tolerance tětivy, ovládací prvky oblasti, vybrané plochy, položky 'Do not touch' a výběr bodu začátku nebo výjezdu jsou pro tyto nástroje rovněž odmítnuty s uvedením názvu.

![Průchody 3D paralelního dokončování v programu CamCraft plynule přecházející přes kulovou kopuli s kulovým nástrojem](../../../images/guide/op-3d-finish-parallel.png)

Vzory v pořadí, v jakém jsou v seznamu Pattern:

- **Waterline:** vodorovné prstence pouze na stěnách.
- **Parallel**, **Parallel - multi**, **Scallop:** nejprve čáry přes ploché oblasti (podél jedné osy, obou os nebo úhlopříček), potom prstence obrobí stěny. **Ramp** je Parallel s vždy zapnutými šikmými nájezdy.
- **Radial**, **Spiral**, **Morphed spiral:** tětivy procházející středem, jedna křivka vinoucí se dovnitř, nebo tato křivka s rozestupy podle sklonu pod ní.
- **Contour**, **Project:** soustředné smyčky obrysu modelu, nebo obrys promítnutý na povrch.
- **Steep and shallow:** prstence se vyhýbají mírně skloněným plochám a stěny mají vlastní rozestup (Steep stepover).
- **Blend:** čáry obrábějí ploché oblasti a prstence každý úsek na plochách se sklonem přes 30 stupňů, takže v pásmu do 45 stupňů vedou řez čáry i prstence a schodovitý okraj na rozhraní se sřízne.
- **Flat:** pouze dna.
- **Pencil**, **Corner:** podél každého vydutého rohu, kde čistí to, co tam zanechá tlustší referenční koule (Pencil) nebo vlastní koule operace (Corner).
- **Geodesic:** prstence, které postupují od otevřené hrany modelu po povrchu. Uzavřené těleso nemá otevřenou hranu a je odmítnuto.
- **Morph:** prstence waterline a navíc vodicí křivka v polovině mezi každou dvojicí úrovní.
- **Flow:** čáry ve směru přirozeného průběhu povrchu; na plochách bez takového směru se z nich stane přímý rastr.

**Časté důvody odmítnutí:** "3D Finish needs a ball-nose tool, '<tool>' is a ..."; "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (stopková fréza s plochým čelem: vzor Parallel vede řez kulovým nástrojem - vyberte vzor Waterline a zadejte hloubku řezu, nebo použijte kulový nástroj); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (nastavte hloubku řezu); "3D finish tolerance ... mm reaches the scallop ceiling" (tolerance dokončování dosahuje horní meze hřebínku); "no surface reaches within one ball radius of the requested depths" (žádný povrch nezasahuje do vzdálenosti jednoho poloměru koule od požadovaných hloubek); "... needs ... levels (cap ...): refine the spacing or the tolerance" (upravte rozestup nebo toleranci); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (zvětšete boční krok nebo toleranci); "geodesic needs an open boundary to march from - this model is a closed shell" (chybí otevřená hranice - model je uzavřená skořepina); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (dokončování rovných ploch nenašlo v naprogramovaných hloubkách žádné dostatečně rovné dno); "pencil reference diameter ... does not exceed the op's ball" (referenční průměr není větší než koule operace).

3D Finish přijímá počáteční bod a bod výjezdu. Ty určují roh rastru Parallel, ve kterém řez začíná a ve kterém končí jeho poslední průchod. Výběr, který rastr nemůže dodržet, je odmítnut s uvedením názvu. Dokončovací průchod, který končí na stěně, může provést odskok: kontrola už tento odskok nevyhodnocuje jako rychloposuv v součásti.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Zobrazení dráhy nástroje sledující obnažené hrany 3D modelu.](../../../operation-paths.svg#Deburr)

**K čemu slouží:** sražení obnažených hran modelu frézou na srážení hran: okraje otevřeného modelu nebo vypouklého zlomu, kde se stýkají dvě plochy. Kužel leží na sražení. Dejte této operaci přednost před 2D Chamfer pro lehké sražení vlastních hran modelu v libovolné výšce; 2D Chamfer zvolte pro zkosení o zadané šířce a úhlu na vybraných hranách.

**Výběry:** řetězce hran vybírají pouze obnažené hrany v těchto řetězcích. Při výběru celého modelu nebo při výběrech, které neobsahují žádný řetězec hran, najde Deburr hrany automaticky. Výběry ploch určují model; neomezují pojíždění nástroje na danou plochu. Nastavení hranice se odmítají: není zde žádná oblast, kterou by bylo možné ohraničit. Rozměry a počet průchodů se nastavují na Geometry; samostatná karta Passes ani Lead in / Lead out zde není.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Režim sražení | Constant width (nebo Constant depth) |
| Geometrie | Šířka sražení | 0.5; zobrazeno v režimu Constant width |
| Geometrie | Hloubka sražení | 0.25; zobrazeno v režimu Constant depth |
| Geometrie | Profil sražení | Zkosení (Round je se stávající frézou na srážení hran odmítnuto) |
| Geometrie | Počet průchodů | 1 (1 až 100) |
| Geometrie | Minimální úhel hrany | 40 stupňů pro novou operaci |
| Geometrie | Vynechat kruhové díry | vypnuto; volitelný minimální a maximální průměr díry |
| Geometrie | Nedosažitelné hrany | Přeskočit s poznámkou (nebo Odmítnout) |
| Výšky | Horní Z okna / Dolní Z okna | horní plocha modelu / spodní plocha modelu |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

Na **Geometry** volba **Constant width** udržuje **šířku tětivy** zkosení napříč hranou. **Constant depth** udržuje kolmou hloubku od původní hrany k ploše zkosení. Ani jedna z nich není přímým ofsetem špičky nástroje v ose Z: CamCraft hledá dotyky kužele s oběma přilehlými plochami. Otevřený okraj používá kolmou virtuální druhou plochu. Plocha bez platného dotyku s kuželem je odmítnuta, místo aby jí byl přiřazen přibližný řez.

Například tětiva 0.5 mm na hraně s úhlem 90 stupňů má kolmou hloubku sražení 0.25 mm. Nastavte **Number of passes** na 2, abyste k tomuto sražení dospěli ve dvou stejně velkých krocích, od mělkého po plnou velikost. Každý průchod před dalším najetím provede odskok do výšky bezpečné vzdálenosti. **Constant width** přeskakuje klíny ostřejší než 30 stupňů; **Constant depth** přeskakuje klíny plošší než 150 stupňů. Poznámky k dráze tyto přeskočené hrany hlásí.

Roviny **Window Top Z / Window Bottom Z** omezují špičku nástroje, ne samotnou hranu. Hrana vedoucí mimo okno se ořízne podél své vlastní přímky. Každý průchod se musí vejít: hlášení "a pass leaves the tip window" znamená, že máte rozšířit okno nebo použít méně průchodů. **Round** zůstává u frézy na srážení hran s ostrým kuželem nedostupné: "a Round break profile needs a ball-tipped cutter" (profil sražení Round vyžaduje frézu s kulovou špičkou); zvolte **Chamfer**.

**Nekompatibilní změna souboru:** formát projektu verze 76 ukládá nové určení velikosti sražení. Při načtení operace Deburr z verze 75 nebo starší se její původní šířka vynásobí sqrt(2), čímž se původní odsazení na hraně s úhlem 90 stupňů převede na šířku tětivy, a vybere se jeden průchod zkosení s nastavením Constant width a Chamfer. Například stará šířka 0.5 mm se změní na přibližně 0.7071 mm. Starší sestavení nedokážou novější formát projektu načíst; starší kopii si ponechte, pokud ji potřebujete. Operaci Deburr vždy přegenerujte, abyste před postprocesingem zkontrolovali její skutečné dotyky s plochami.

Na kartě Geometry přidá **Exclude the picked edges** vybrané řetězce hran do seznamu vyloučených. Vyloučené hrany zůstanou ostré, a to i tehdy, když jsou zároveň vybrány k obrábění. Chybějící vyloučený řetězec vede k odmítnutí a hlášení jej jmenuje.

Minimální úhel hrany odstraní z automatické sady hran mělké vypouklé zlomy. Filtr otvorů vynechá rozpoznané okraje kruhových otvorů s průměrem v zadaném rozsahu. Tyto dva filtry neodstraní výslovně vybranou hranu. Ke každé přeskočené skupině se vytvoří poznámka k dráze nástroje. Starší soubory bez minimálního úhlu si ponechávají nula stupňů, takže jejich automatická sada hran se nemění. Uložený výběr řetězců hran nyní řeže pouze tyto hrany a musí se jednou přegenerovat.

**Unreachable edges** určuje, jak se naloží s hranami strmějšími, než na jaké kužel dosáhne. **Skip with note** je ponechá a nahlásí počet přeskočených. **Refuse** zastaví generování, uvede jejich počet a nevytvoří žádnou dráhu nástroje. Hrany mimo výškové okno se nepočítají. Před postprocesingem si přečtěte poznámky.

**Častá odmítnutí:** "Deburr rides its cone over the edge - it needs a chamfer mill" (Deburr vede kužel po hraně - potřebuje frézu na srážení hran); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (sražení sahá po boku kužele do určité výšky, ale břit nástroje je kratší); "deburr found no exposed edge inside the programmed window" (deburr nenašel v naprogramovaném okně žádnou odkrytou hranu); "deburr clearance plane below the window top - the plunge would start inside the cut" (rovina bezpečné vzdálenosti pro deburr leží pod horní mezí okna - zanoření by začalo uvnitř řezu).

Deburr přijímá počáteční bod a bod výjezdu. Řetězec nejblíže počátečnímu bodu se řeže jako první, od svého bližšího konce. Řetězec nejblíže bodu výjezdu se řeže jako poslední. Nemožný výběr je odmítnut a hlášení jej jmenuje. To zahrnuje i případ, kdy počáteční bod a bod výjezdu leží na jednom řetězci, zatímco zbývají další řetězce.

## U modelu se sníženou přesností

Model STEP importovaný hruběji, než importér slibuje, je označen jako model se sníženou přesností. Operace 3D Pocket a 3D Finish se proti němu stále kontrolují, přičemž jejich tolerance se zpřísní o to, o kolik je model hrubší: kontrola je přísnější, nikdy volnější. Když tento přebytek vyčerpá celou toleranci (u 3D Finish jeho vlastní hodnotu Cusp height), postprocesor operaci odmítne: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Kontroly operace Deburr zatím tento přebytek nečtou, a proto je odmítnuta na každém modelu se sníženou přesností: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
