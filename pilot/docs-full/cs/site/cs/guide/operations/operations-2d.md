+++
title = "Operace 2D frézování"
description = "Jeden oddíl pro každý druh 2D frézování a obrábění děr: k čemu slouží, jeho hlavní nastavení a výchozí hodnoty, co vybírá a odmítnutí, se kterými se nejspíše setkáte."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka je referencí pro druhy operací ve skupinách **Milling 2D** a **Drilling** na pásu karet [operací](@/guide/operations/_index.md) (pro Probe, tedy dotykovou sondu, viz [Snímání sondou](@/guide/operations/operations-probing.md)). Samotné karty a to, co se vybere kliknutím, popisuje uvedená stránka; co obecně znamená odmítnutí, viz [Jak číst odmítnutí](@/guide/reference/refusals.md).

Délky jsou v mm (v palcovém dokumentu v palcích), posuvové rychlosti v mm/min (in/min). Nově vytvořená operace začíná s těmito výchozími hodnotami: posuvová rychlost 1200, posuvová rychlost zanoření 300, sousledné frézování zapnuto, výška bezpečné vzdálenosti 25 nad horní plochou polotovaru, horní úroveň na horní ploše modelu, spodní úroveň na spodní ploše modelu, hloubka řezu 5, boční krok 3 a tam, kde ji daný druh má, rovina odskoku 10 nad horní plochou polotovaru. Operace, které změníte druh, si ponechá čísla, která už měla. Operace Pocket, 2D Adaptive a 2D Offset nastaví při vytvoření s nástrojem poloměr své nájezdové šroubovice na 0.4 x poloměr nástroje.

Každý druh operace kontroluje svůj nástroj. Face (čelní frézování), Contour (obrys), Pocket, Adaptive, Offset (ofset), Slot (drážka), Trochoidal slot (trochoidální drážka), Circular a Bore (otvor) provádějí řez plochou stopkovou frézou nebo toroidní frézou; Slot se zadaným **Floor radius** (drážka se zaobleným dnem) řeže kulovou stopkovou frézou; Trace a Engrave přijímají libovolnou frézu nebo kuželový nástroj; V-Carve přijímá pouze frézu na srážení hran (V-bit); Slot Undercut (vybrání drážky) přijímá pouze frézu na T-drážky, frézu na drážky pro pera, rybinovou frézu nebo frézu typu lollipop. Nesprávný nástroj je odmítnut se zprávou, která ho jmenuje ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), a u dokumentu bez vhodného nástroje se zobrazí výzva, abyste nějaký přidali do knihovny nástrojů.

Výběr prvku z více hran sestavíte pomocí Ctrl+kliknutí. CamCraft přijme první hranu i tehdy, když tato hrana sama nemůže vymezit oblast; dokončený výběr zkontroluje **Generate**. Aktivovaný řádek Boundary (hranice) přijímá plochy i hrany bez ohledu na režim výběru na panelu nástrojů. Jeho otevřená hranice může obsahovat samostatné řetězce, které ponechávají oblast mezi sebou. Křížící se, dotýkající se nebo nejednoznačné řetězce jsou odmítnuty; Contour (obrys) stále vede po jednom otevřeném hraničním řetězci. Hranice Include a Exclude musí zůstat uzavřené. Hranicí Include nebo Exclude může být také uzavřený řetězec nebo celá vrstva umístěného náčrtu DXF. Otevřený řetězec je tam odmítnut se zprávou, která ho jmenuje ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Hranice buď omezí dráhu, nebo je odmítnuta. U operace vybírání materiálu, například 2D Pocket, hranice Include, která celá leží uvnitř již obrobené oblasti, "adds no area, so it limits nothing" (nepřidává žádnou plochu, takže nic neomezuje) a při generování je odmítnuta se zprávou, která ji jmenuje: chcete-li udržet řez uvnitř této smyčky, nastavte ji místo toho jako **Boundary**. Hranice, která je při pohledu podél osy nástroje dané operace vidět z boku (z hrany), tam nevymezuje žádnou plochu a je odmítnuta už při nastavení. Dráha uložená před zavedením tohoto pravidla se jednou zobrazí jako **Stale** a vygeneruje se znovu.

V **Geometry > Boundary > Tool** posouvá **Inside boundary offset** vybranou hranu nebo smyčku plochy ještě před omezením polohy nástroje: kladná hodnota oblast zvětšuje směrem ven a záporná ji zmenšuje. **Outside boundary offset** posouvá pouze mez otevřené hranice na straně polotovaru; vybraná hrana zůstává na místě. Například Outside boundary offset -2 mm přitáhne řezy naprázdno o 2 mm dovnitř, aniž by posunul hranu na straně součásti. Uzavřená oblast nemá vnější stranu, takže toto nastavení tam nemá žádný účinek. Křížící se nebo nejednoznačné hranice jsou stále odmítány; místo přidávání ofsetu opravte výběr.

Modrá ukazuje pohyb operace; čárkovaná oranžová ukazuje nájezd a odskok; šedá ukazuje obrobek. Tato schémata nejsou vygenerované NC dráhy a nemají žádné měřítko.

<a id="dxf-profiles"></a>

## Profily DXF

Profil DXF patří k polotovaru daného upnutí; není to objemový model. Viz [Umístění profilu DXF](@/guide/set-up/setups.md#place-a-dxf-profile). 2D operace může tento profil uvést jako svůj zdroj. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive a 2D Offset generují z vybraných řetězců nebo vrstev.** Ostatní druhy 2D operací, včetně Face (čelní frézování), odmítnou se zprávou, která je jmenuje, a nezanechají žádnou dráhu. 2D Contour (obrys), 2D Chamfer (zkosení), Trace a Engrave generují také z celého profilu. Chamfer vyžaduje uzavřené nakreslené řetězce: otevřený výkres neurčuje stranu materiálu. Chcete-li srazit otevřenou hranu součásti, vyberte místo toho tuto hranu na modelu; otevřená hrana modelu přebírá svou stranu od stěny pod sebou. Contour, Trace a Engrave podporují také otevřené řetězce, s vlastními omezeními. Celý profil je jako zdroj operací 2D Pocket, Adaptive a Offset odmítnut. Místo toho vyberte zamýšlené uzavřené řetězce nebo vrstvu. Slot (drážka) a Trochoidal slot (trochoidální drážka) vyžadují jeden vybraný obrys drážky nebo jednu osu, nikoli celý profil. Jedna operace provede řez po jednom řetězci: pro každou drážku ve vrstvě vytvořte jednu operaci. Osa může být přímá nebo zakřivená (úsečky a tečné oblouky, viz Slot níže). Uzavřený řetězec se vždy čte jako obrys drážky, nikdy jako osa. Wire Contour, který nepatří do skupiny frézování, podporuje jeden vybraný uzavřený řetězec, pokud vyhoví kontrolám drátu a polotovaru. Profil nemá horní ani spodní plochu modelu: použijte výškové reference od polotovaru nebo pevné. Nakloněné operace 3+2 na profilech jsou odmítnuty.

U operace [2D Chamfer](#2d-chamfer) nakreslený řetězec neopravňuje k provedení zkosení na ponechávané součásti. Kontrola překryvu v celém výběru používá navzorkované oblasti s rezervou na křivky a mřížku popsanou níže. Není to přesný test průniku původních křivek. Shodné řetězce a vnořené řetězce se společnou hranicí jsou také odmítnuty. Tyto kontroly se provádějí před generováním při každém ofsetu hrotu a každé straně materiálu, včetně Auto. Oddělené, ostře vnořené, hranami se dotýkající a v bodě se dotýkající navzorkované oblasti zůstávají přípustné, pokud vyhoví níže uvedeným kontrolám strany, nástroje a volného prostoru pro ofset. Analyticky vnořené křivky, které jsou k sobě blíž, než je chyba jejich vzorkování, mohou mít křížící se navzorkované hranice a být odmítnuty. Drobný aliasing mřížky může také ze skutečného dotyku udělat odmítnutí kvůli splývajícím hranicím; není zaručeno, že se každý skutečný dotyk nebo vnořená křivka vygeneruje.

## Přídavek na dně

V **Heights** u operací **Face**, **2D Contour (obrys)** nebo **2D Pocket** nastavte **Přídavek na dně**, chcete-li upravit poslední úroveň řezu. Kladná hodnota ponechá materiál nad **Bottom Z** nebo **Cut Z**. Záporná hodnota řeže pod tuto výšku tam, kde to dovolí kontroly součásti, polotovaru a upínacího přípravku. Nula zachová obvyklé úrovně řezu. **Stock to leave** nadále nastavuje radiální přídavek na stěně. CamCraft odmítne poslední úroveň, která je na úrovni **Top Z** dané operace nebo nad ní. Pro nenulový přídavek u operace **Face** zapněte **Stage down to Cut Z** a nastavte **Top Z** a **Stepdown**. **Top Z** dává CamCraftu výslovnou mez pro poslední řez. U operace **Face** v jedné rovině bez **Top Z** ponechte **Přídavek na dně** na nule.

Starší projekty a řezné recepty bez uloženého **Přídavek na dně** se načtou s nulou. Knihovna, která obsahuje jakýkoli nenulový přídavek, používá řezný recept verze 2. Starší CamCraft odmítne celou knihovnu, dokud má kterýkoli recept v ní nenulový přídavek. Knihovna pouze s nulovými přídavky používá verzi 1.

## Face (čelní frézování)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Pohled shora na rovnoběžné průchody čelního frézování přes horní plochu polotovaru.](../../../operation-paths.svg#Face)

**K čemu:** odebrání polotovaru nad součástí, obvykle jako první operace. Nové čelní frézování (Face) provádí řez od horní plochy polotovaru dolů k horní ploše součásti, po krocích. Počáteční bod a bod výjezdu jsou **Automatic**. V otevřené skupině **Geometry** zapíše bod volba **Pick start** nebo **Pick exit** a kliknutí na součást nebo polotovar; generátor ho přichytí k rohu plochy. **Type X Y** vychází z automatického rohu. Zvolte tuto operaci místo kapsy, pokud je plochou k obrobení celá horní plocha polotovaru, a ne oblast uvnitř součásti.

**Výběry:** žádné nejsou potřeba. Ve výchozím stavu provede čelní frézování celého obrysu polotovaru; výběry ho omezí na menší oblast.

Když vyberete plochu, legenda výšek v pohledovém okně zobrazí pod **Cut** řádek **Picked face**: výšku plochy a polotovar nad ní. Řádek žádnou výšku nemění. Pokud výběr nedává rovinu, řádek uvede proč a co vybrat místo toho. Například "open body" (otevřené těleso) má ve své síti díru: opravte síť, nebo vyberte plochu uzavřeného tělesa. V úzkém pohledu zabírá řádek dvě řádky textu nebo zobrazí jen výšku či příčinu.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Cut Z | horní plocha modelu + 0 (horní plocha polotovaru + 0, když není načtena žádná součást) |
| Výšky | Postupný řez dolů na Cut Z (Top Z, hloubka řezu) | zapnuto: Top Z prázdné (od horní plochy polotovaru), hloubka řezu 0.5 mm |
| Výšky | Přídavek na dně | 0 |
| Průchody | Boční krok (rozteč v Y) | 3 |
| Průchody | Díry | Lift over – přejet nad (nebo Cut across air, lift over islands – řez naprázdno, nad ostrůvky přejet; Cut straight through – řezat rovnou dál) |
| Průchody | Průchod začíná na | Auto, nepoužívá se: řádky vedou od okraje k okraji, takže neexistuje pořadí zevnitř ani zvenku |

V **Passes** zapněte **Arc turns at row ends**, chcete-li zaoblit obraty mezi řádky čelního frézování. S volbou **Arc radius = half the row spacing** je obrat půlkruhem tam, kde se vejde. Chcete-li nastavit menší **Arc radius**, zrušte zaškrtnutí tohoto políčka. Kde je místo, CamCraft spojí dva čtvrtkruhové oblouky přímým pohybem vně oblasti čelního frézování.

**Do not touch** najdete v **Geometry > Boundary > Boundaries** (hranice). Zvolte **Pick protected**, vyberte plochy modelu nebo řetězce hran, potom zvolte **Done** a **Apply**. **Clearance** přidává bezpečnou vzdálenost kolem celé sestavy nástroje (břity, stopka a držák nástroje). Řádky čelního frézování končí před chráněnými položkami, pokud na každé úrovni zbývá bezpečné místo; materiál v těchto místech zůstane neofrézovaný. Když chráněná položka zabrání jedné nebo více nižším úrovním čelního frézování, takže by čelní frézování skončilo nad **Cut Z**, CamCraft operaci odmítne s hlášením, které uvádí názvy (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), místo aby skončil výš jen s poznámkou. Když na žádné úrovni není bezpečné místo pro čelní frézování, CamCraft operaci odmítne s hlášením `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Chráněné položky zůstávají zvýrazněné, dokud je operace vybraná.

**Největší boční krok.** Operace čelního frézování odmítne boční krok širší, než kolik její nástroj obrobí v jednom řádku: mezi dvěma řádky by zůstalo stát žebro. Stopková fréza obrobí šířku rovnou svému průměru. Toroidní fréza obrobí šířku své rovné části, tedy průměr minus dva rádiusy rohu: toroidní fréza 10 mm s rádiusem rohu 1 mm dovolí nejvýše 8 mm. Čelní fréza s vyměnitelnými břitovými destičkami obrobí svůj řezný průměr na špičce (DC) minus dva rádiusy špičky, ne větší průměr na horním okraji svého řezu: fréza s úhlem 45 stupňů, DC 50 a špičkou 0.8 mm dovolí nejvýše 48.4 mm. Nové čelní frézování začíná s hodnotou 3 mm pro každý nástroj, proto pro stopkovou frézu 2 mm nastavte menší boční krok. Čelní frézování, kterému stačí jediný řádek, boční krok nepoužívá.

**Kam rovná část nedosáhne.** Toroidní fréza nebo fréza s úhlem nastavení ponechá materiál nad Cut Z tam, kam její rovná část nedosáhne: podél stěny, podél hran plochy širší než rovná část, která se obrobí jedním řádkem, a vedle přemostěné díry. Operace je potom ve stavu neúplné (incomplete) a její poznámka uvádí velikost: šířku pásu, výšku a šířku rohového hřebene nebo plochu vedle děr. Plochá stopková fréza žádný takový hřeben neponechá.

**Časté důvody odmítnutí:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (boční krok ... mm nechává pásy, na které nástroj nedosáhne (pro tento nástroj nejvýše ... mm)); "staged facing needs a positive stepdown" (etážové čelní frézování vyžaduje kladnou hloubku řezu); "Top Z (first cut level) is below Cut Z" (Top Z, první úroveň řezu, je pod Cut Z); "clearance plane not above the first cut level" (rovina bezpečné vzdálenosti není nad první úrovní řezu); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (čelní frézování nemůže sjet na Cut Z mimo chráněné položky 'Do not touch').

<a id="2d-contour"></a>

## 2D Contour (obrys)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Pohled shora na jeden profil v ofsetu, sledovaný kolem stěny.](../../../operation-paths.svg#Contour)

**K čemu:** jedna stěna, vnitřní nebo vnější, sledovaná v sadě úrovní: profily, nálitky a otvory. Dejte této operaci přednost před kapsou, když je potřeba obrobit jen stěnu.

**Výběry:** plochy nebo uzavřené řetězce hran pro stěnu; otevřený řetězec lze přidat jako otevřenou hranici.

**Stránka operace obrys.** 2D Contour (obrys) má jednosloupcovou stránku, ne karty. Stavový pruh nahoře zobrazuje jedno slovo stavu: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** nebo **Blocked**. Pod ním je šest sbalovacích skupin s nastavením: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** a **Accuracy and output**. Sbalená skupina zobrazuje jednořádkový souhrn svých hodnot a skupina s problémem zobrazuje výstražnou značku. Každý řádek výšky (**Clearance**, **Retract**, **Top**, **Bottom**) pod sebou zobrazuje výsledek jako Z v posunutí počátku daného upnutí; kde nelze určit Z v posunutí počátku (otočený nebo překlopený souřadný systém obrobku, případně souřadný systém pro součást ve vřeteni), zobrazí světové Z a uvede důvod. **Generate**, **Apply** a **Close** jsou v zápatí stránky; **Rename**, **Clear toolpath**, **Discard edits** a **Delete operation** jsou v její nabídce dalších možností.

**Finish in this operation** (skupina Passes) provede po hrubovacím průchodu řez dokončovací sekvencí. Je-li volba vypnutá, operace nemá žádný záznam dokončení. Je-li zapnutá, začíná s hodnotami **Finish allowance** (`A`) 0.25 mm (radiální materiál, který průchody dokončování odeberou navíc k **Stock to leave** `S`), **Finishing passes** (`N`) 1 (1 až 64) a **Spring passes** 0 (0 až 4).

- **Radiální pásma:** hrubovací pásmo řeže na `S + A`, každý průchod dokončování `i` (`1..=N`) řeže na `S + A * ((N - i) / N)`, takže poslední průchod dokončování skončí na `S`, a každý vyjiskřovací průchod zopakuje tuto konečnou dráhu po stěně na `S`. Na stěně a dně zůstane konečný **Stock to leave** (`S`). Například `S = 0` mm, `A = 0.30` mm, `N = 2` a `1` vyjiskřovací průchod dávají přídavky pásem `0.30, 0.15, 0, 0` mm: hrubovací pásmo ponechá `0.30` mm, průchod dokončování 1 ponechá `0.15` mm, průchod dokončování 2 řeže na `0` mm (`S`) a vyjiskřovací průchod zopakuje tuto dráhu po stěně na `0` mm. S `S = 0.10` mm a stejnými hodnotami `A`, `N` a vyjiskřovacím průchodem je každé pásmo o `0.10` mm větší (`0.40, 0.25, 0.10, 0.10`) a zůstane `0.10` mm přídavku k ponechání; dokončovací přídavek `A` je materiál mezi hrubovacím pásmem a `S`, ne konečný ponechaný přídavek.
- **Finish feed:** **Override finish feed** (skupina Tool) po zapnutí zkopíruje aktuální posuvovou rychlost **Feed** do **Finish feed** a potom ji drží nezávisle na pozdějších úpravách hodnoty **Feed**; po vypnutí průchody dokončování a vyjiskřovací průchody opět přebírají **Feed**. Přepsaná hodnota zůstává v operaci, i když je sekvence vypnutá.
- **Nájezdy a výjezdy, odskoky a odmítnutí:** každé pásmo používá stejné nastavení nájezdu a výjezdu jako operace a mezi radiálními pásmy provede odskok do roviny bezpečné vzdálenosti. Platí stávající omezení korekce frézy (G41/G42), a pokud některé pozdější pásmo nelze čistě obrobit řezem, operace je odmítnuta s hlášením, které uvádí její název.
- **Kdy použít samostatnou operaci:** samostatnou hrubovací a dokončovací operaci použijte, když dokončování vyžaduje jiný nástroj nebo jinou strategii nájezdu, a pro plošné vybírání kapsy použijte samostatný dokončovací průchod **2D Pocket**, místo abyste opakovali dráhu plošného vybírání. Apply odešle hodnoty stejnou úpravou s možností vrácení zpět jako MCP a chybná hodnota je odmítnuta s hlášením, které ji jmenuje.

U umístěného profilu DXF má každý otevřený řetězec náčrtu v části **Per-chain overrides** volbu **Centerline**, **Left** nebo **Right**. Left a Right umístí střed nástroje od řetězce o jeden rádius frézy plus **Stock to leave**. Směr řetězce určuje první primitivum v pořadí importu, které k němu patří. Přímé entity mají přednost před rozloženými prvky INSERT; vlastní položky bloku mají přednost před vnořenými prvky INSERT. Zrcadlení se použije před touto volbou. Primitiva se smíšenými směry nemají jeden společný směr kreslení, proto zkontrolujte uvedené koncové body a náhled. Left a Right používají tento směr po použití **Reverse**; změna nastavení sousledného frézování v operaci mění směr řezu, ne zvolenou fyzickou stranu. Centerline zachovává stávající pojezd po řetězci. Výslovná volba Left/Right má pro daný řetězec přednost před nastavením Side operace. Uzavřené řetězce náčrtu si ponechávají volby Auto, Inside a Outside.

Nový výběr geometrie nebo změna zdroje odstraní zděděné volby Left/Right u řetězců, které už nejsou vybrané; Undo obnoví zdroj i jeho volby současně. Staré neaktivní řádky Inside/Outside nebo Reverse nemají žádný účinek. Výslovně zadaný řádek Left/Right musí jmenovat vybraný otevřený řetězec; jinak je odmítnut s hlášením, které uvádí jeho název, a to i po otevření projektu. Pokud vybraný profil nelze načíst, CamCraft jeho volby zachová a ohlásí chybu čtení, místo aby je bez upozornění vymazal.

MCP používá stejné nastavení v `set_operation_geometry`: výběr `sketch_chain` může obsahovat `"side":"left"` nebo `"side":"right"` a volitelně `"reverse":true`. Pro otevřenou osu vynechte `side` nebo zadejte `null`. Pro otevřený řetězec náčrtu vrací `list_features` hodnoty `drawn_start` a `drawn_end` ve světových souřadnicích. Stranu Left/Right volte při pohledu od `drawn_start` směrem k `drawn_end` a potom použijte Reverse. U uzavřeného řetězce jsou obě pole null. Starší pole `start` a `end` si zachovávají své kanonické pořadí pro stávající klienty a pro nezměněný pojezd po ose bez nastavené strany; neurčují směr kreslení. Inside/Outside u otevřeného řetězce a Left/Right u uzavřeného řetězce jsou odmítnuty s hlášením, které uvádí název řetězce. Tyto volby pro jednotlivé řetězce nemění ovládací prvky strany materiálu v **Boundaries** a neplatí pro 2D Chamfer (zkosení).

Řetězec náčrtu se zvolenou stranou, který se sám sebe dotýká, vrací se po sobě nebo má přeložený ofset, je odmítnut s hlášením, které uvádí název řetězce. Jeho hlavní pojezd, zanoření, nájezdy, výjezdy a jejich prodloužení musí v hloubce řezu zůstat od vybraných uzavřených stěn a otevřených stěn se zvolenou stranou nejméně o rádius frézy plus **Stock to leave**. Tolerance pro lehký dotyk je menší z hodnot 0.01 mm a poloviny tohoto ofsetu; skutečný kontakt se stále odmítá. Nájezd nebo výjezd, který kříží jiný úsek této stěny, je odmítnut i u úloh pouze s polotovarem. Dráhy uzavřených řetězců se kontrolují také proti otevřeným stěnám se zvolenou stranou, včetně jejich výšky horní hrany zdroje, pokud se přenáší do řezu. Hlášení o odmítnutí jmenuje stěnu a obráběný řetězec, nebo uvede, že jde o skupinu, když se v jednom průchodu obrábí řezem několik uzavřených smyček. Otevřené osy bez nastavené strany nejsou stěny a zachovávají si požadovaný pohyb, ale jejich konečné řezy musí také míjet stěnu se zvolenou stranou v téže operaci. Pro záměrné křížení použijte samostatnou operaci po ose. Bez otevřeného řetězce se zvolenou stranou se stávající chování nemění. Osy bez nastavené strany si také ponechávají stávající hlášení o odmítnutí. Pro tento pojezd jsou odmítnuty také můstky a výběry startu/výjezdu ze zdroje. Stávající kontroly korekce otevřených řetězců v řídicím systému a korekce opotřebení stále platí; nájezdy a výjezdy, hloubkové úrovně, nájezdy do materiálu a přejezdy se chovají jako dosud. Před postprocesingem zkontrolujte náhled a vygenerovanou dráhu.

Tyto doplňkové kontroly stěn používají aproximaci tětivami, ne přesnou vzdálenost od křivky. U oblouků CL se požaduje vzepětí tětivy 0.001 mm; u vzorků řetězců DXF se požaduje 0.0001-0.0005 mm v závislosti na toleranci operace. Každé vzorkování dělí oblouk nejvýše na 1024 segmentů. Když jsou tyto požadované chyby dosaženy, může být skutečná bezpečná vzdálenost asi o 0.0015 mm menší než navzorkovaný výsledek, a to nad rámec povoleného lehkého dotyku. U velmi velkého oblouku mohou být kvůli mezím vzorkování jeho tětivy méně přesné. Kontrola pak vyžaduje větší bezpečnou vzdálenost, takže tato mez stále platí. Svislý (XZ nebo YZ) nájezdový oblouk může být odmítnut těsně nad materiálem, do vzdálenosti dvojnásobku vlastní chyby tětivy. Pokud se tětivy otevřeného řetězce se zvolenou stranou odchylují natolik, že nelze zkontrolovat jeho vlastní dráhu, řetězec se odmítne s uvedením jeho názvu. Rozdělte takovou křivku na kratší oblouky. Uzavřený řetězec se jen z tohoto důvodu neodmítá, pouze když se k němu přiblíží řez vedený po zvolené straně.

Po změně importované geometrie, hladin nebo pořadí kreslení ve zdrojovém výkresu přestane být aktuální operace s řetězcem Left/Right. Týká se to i řetězců, které jste nevybrali, a změn, při nichž zůstanou všechna ID řetězců stejná. Vygenerujte ji znovu.

Při volbě **Do not touch** náhled stále ukazuje jmenovitou dráhu. Načítá chráněné prvky, aby odpovídal rozhodnutí generování; Generate kontroluje řeznou dráhu, která zůstane po jejím oříznutí chráněnými oblastmi. V upnutí s nakloněným posunutím počátku může náhled ukázat dráhu, kterou Generate odmítne.

| Skupina | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Strana | Auto (Inside, Outside); Auto může podle vybraných smyček zvolit Inside a oznámí to |
| Výšky | Odskok (mezi průchody) | horní plocha polotovaru + 10 |
| Výšky | Hloubka řezu | 5 |
| Výšky | Přídavek na dně | 0 |
| Průchody | Přídavek k ponechání | 0 |
| Průchody | Počet / šířka / výška přídržných můstků | 0 / 5 / 1 |
| Náběh / výjezd | Náběh/výběh | Linear, délka 8 (None, Arc, Tangential, Perpendicular) |
| Náběh / výjezd | Nájezd | Zanoření, poloměr šroubovice 1 |
| Přesnost a výstup | Tolerance | 0.01 |

Přídržný můstek nesmí být vyšší než řez. Se zapnutými můstky se výška můstku větší než hloubka řezu (Top Z minus Bottom Z) odmítne s uvedením názvu, například "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", takže přeskok přes můstek nikdy nemůže vystoupat nad rovinu bezpečné vzdálenosti.

**Polohy přídržných můstků.** Ve výchozím nastavení se můstky rozmístí rovnoměrně po každé uzavřené smyčce. Chcete-li každý můstek umístit tam, kde ho zakázka potřebuje, zadejte jeho polohu jako bod X/Y modelu: v MCP `edit_operation` s `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (počet musí odpovídat počtu poloh); soubor projektu je uchovává pod `picks.tabs` a takový soubor se ukládá jako verze 104, aby ho starší CamCraft raději odmítl, než aby můstky rozmístil rovnoměrně. Stránka Contour zatím zobrazuje jen počet můstků. Každá poloha patří k uzavřené smyčce, která je jí nejblíže - vyberte bod na stěně nebo vedle ní, ve vzdálenosti nejvýše jeden a půl průměru nástroje plus přídavek od dráhy frézy - a na něj se vystředí jeden můstek. Každá smyčka, na kterou by můstky umístilo zadání počtem - každá smyčka řezaná pod horní hranou můstku, u obrysu celého modelu smyčky všech hloubkových pásem - potřebuje alespoň jednu polohu: smyčka bez polohy by mohla svůj díl úplně uvolnit, proto se obrys odmítne a místo uvedené u odmítnutí tuto smyčku označí. Pouze smyčka, na kterou se žádný můstek nevejde, zůstane pod horní hranou můstku celá stát, stejně jako při zadání počtem. Odmítnutí označuje můstek jeho číslem v seznamu. Pro můstek platí stejné pravidlo jako pro můstek zadaný počtem: pod horní hranou můstku zůstane neodřezaná délka rovná jeho šířce plus průměru nástroje, větší tam, kde to kvůli zachování šířky vyžaduje roh nebo náběh, a můstek se nikdy neposune. Poloha, na které toto pravidlo nelze dodržet, se odmítne s uvedením názvu a nic se neobrobí: poloha mimo všechny smyčky, dva můstky, které se překrývají nebo srůstají v jeden, můstek delší než jeho smyčka, smyčka, která se neřeže pod horní hranou můstku, můstek, do kterého zařízne jiný řez. Počáteční bod spolu se zadanými polohami, nakloněný obrys (3+2), zdroj v podobě náčrtu DXF, otevřené úseky a prvky **Do not touch** zatím zadané polohy odmítají; jejich výběr v zobrazení modelu a seznam na stránce Contour přijdou v další etapě.

**Side Auto u vybrané smyčky** vyhodnocuje díl v úrovni samotné smyčky. Dívá se těsně pod horní a těsně nad dolní mez výškového rozsahu vybraných prvků a zjišťuje, na které straně je materiál. Okraj slepého otvoru se proto řeže zevnitř, přestože dno otvoru při pohledu shora vyplňuje vnější obrys dílu. Pokud se obě úrovně neshodují nebo je materiál na obou stranách, Auto operaci odmítne a uvede hlášení: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Potom nastavte Side sami. Pokud žádná úroveň neukazuje materiál na žádné straně (plochý plechový díl), rozhodne vnější obrys dílu.

Vybraná smyčka, u níž zvolená strana ve všech úrovních zasahuje do dílu, se také odmítne, místo aby se vykonal řez naprázdno jen v horní rovině. Příkladem je Outside na stěně díry: hlášení uvede smyčku, horní plochu dílu a nápravu: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Operace Contour na celém modelu se nemění. Kde operace Contour na celém modelu nechá mezi taženými drahami dvou obrysů stát zbytek polotovaru, poznámka uvede místo a výšku ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Dráha nástroje je stejná; tento zbytek polotovaru odstraňte operací kapsy, nebo zkontrolujte, že stěna může zůstat stát.

Otevřený úsek vybraný na dílu se řeže na své volné straně (bez materiálu), s ofsetem o poloměr nástroje plus přídavek. U úseku vybraného na polotovaru místo toho směr ofsetu určuje **Side**: Inside směřuje k polotovaru a Outside od něj. Auto směřuje od dílu; potřebuje díl, jehož strana je ve všech úrovních jednoznačná. Nejednoznačná strana se odmítne. Před postprocesingem zkontrolujte vygenerovanou dráhu. CamCraft odmítne otevřený úsek, jehož volná strana se mění nebo jehož ofset zařízne do ponechaného dílu. Úsek ze zdroje dílu, vedle něhož není žádný materiál dílu, si ponechá dráhu po ose a poznámky k dráze to uvedou.

Na kartě **Passes** zapněte **Arc turns at corners**, aby se zaoblily rohy, které se otáčejí do volného prostoru. Rohy, které se otáčejí k dílu, zůstanou ostré a poznámky k dráze je uvedou. **Arc radius = tool radius** je automatické nastavení. Chcete-li zadat **Arc radius**, zrušte jeho zaškrtnutí.

Vnitřní nájezd **Ramp** sestupuje podél náběhu a smyčky pod úhlem nájezdu. Nenastavený úhel nájezdu znamená 3 stupně, nezávisle na úhlu přejezdu. Pokud je pro tuto rampu příliš málo místa, dráha ohlásí náhradu a použije posuvovou rychlost zanoření. Přečtěte si vygenerované poznámky k nájezdu.

Na vnějším obrysu **Ramp** také sestupuje do každé úrovně podél náběhu a smyčky. **Helix** používá stejnou rampu, ne šroubovicový oběh; poznámka k dráze tuto náhradu jednou vysvětlí. Výchozí **Plunge** se nemění. Kde jsou v dané úrovni přídržné můstky nebo kde jsou náběh a smyčka pro úhel rampy příliš krátké, použije dráha místo toho u náběhu zanoření, při kterém se nástroj materiálu jen lehce dotýká, a uvede důvod. Zkontrolujte tyto poznámky a vygenerovaný sestup. Nezaručuje to rampu mezi všemi smyčkami ve stejné hloubce.

Nájezd **Arc** na vnějším obrysu sestupuje vedle stěny po oblouku, který končí ve směru prvního řezu. Rychloposuv se zastaví ve výšce **Plunge height** nad horní plochou polotovaru (ve výchozím nastavení 2 mm), stejně jako u ostatních nájezdů. Nástroj pak sjede na začátek oblouku posuvovou rychlostí zanoření. Celý oblouk se projíždí řeznou posuvovou rychlostí, včetně jeho strmé první části. Chcete-li oblouk zpomalit, nastavte **Entry feeds > Ramp / helix / arc feed**.

Rampa přes zakřivený nebo obloukový náběh zůstane ve volném prostoru náběhu, pokud se tam sestup vejde, a po smyčce vede jen tehdy, když je náběh prázdný nebo příliš krátký. Obloukové úseky rampy se zapisují jako šroubovicové oblouky s tolerancí operace, ne jako mnoho krátkých přímých tětiv; úhel rampy platí v obou případech. Nahrazuje to dřívější rampu, která pokračovala až na stěnu.

Při korekci v řídicím systému nebo korekci na opotřebení (**In control (G41/G42)** nebo **Wear (G41/G42)** v **Accuracy and output > Cutter compensation > Compensation**) se nájezdy Ramp a Helix (**Entry > Type**) a přechody mezi úrovněmi (**Linking > Level to level**) odmítají s uvedením názvu (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Protože rampa sestupuje podél náběhu a smyčky dříve, než se aktivuje G41/G42, registr poloměru frézy nebo opotřebení v řídicím systému se na tento sestup nevztahuje a sestup by mohl zaříznout do hotové stěny. Použijte nájezd a přechod **Plunge** nebo **Arc**, nebo přepněte na korekci **In computer**; neodstraňujte kontrolu korekce jen proto, abyste získali dráhu.

**Korekce v řídicím systému a korekce opotřebení na otevřeném obrysu.** **In control** a **Wear** fungují také na otevřeném obrysu, u kterého je známá strana materiálu: řetězec ze skici nastavený na Left nebo Right, otevřená hranice s omezením (containment) Inside nebo Outside a otevřený úsek hran vybraný na součásti, vedle kterého je materiál. Otevřená osa nemá žádnou stěnu, vůči které by šlo vytvořit ofset, a nadále se odmítá s hlášením, které ji jmenuje: nenastavený řetězec ze skici, otevřená hranice na své ose (containment On) nebo úsek, vedle kterého není žádný materiál součásti. Pro tyto případy zvolte **In computer**. G41/G42 se aktivuje při náběhu a G40 ji ruší při výběhu, takže náběhy a výběhy potřebují místo: náběh nebo výběh Perpendicular nebo Linear dlouhý alespoň jako poloměr nástroje, nebo u náběhu či výběhu Arc nebo Tangential prodloužení **Before lead-in** a **After lead-out** (**Lead in / Lead out > Extensions**), každé v délce alespoň poloměru nástroje. Náběh nebo výběh Linear pokračuje za otevřené konce mimo materiál, takže i do úzké otevřené drážky lze stále najet a vyjet z ní po rovnoběžných drahách. Přídržné můstky, zaoblení rohů, **Overlap past the start**, propojení bez zdvihu nástroje, nájezdy Ramp a Helix a naklopená (3+2) upnutí zůstávají při korekci v řídicím systému nebo korekci opotřebení odmítnuty, stejně jako oříznutí pomocí **Do not touch** a vnitřní roh nebo oblouk příliš těsný pro frézu v režimu korekce v řídicím systému.

<div class="guide-pair">

![Dráha nástroje 2D obrysu bez náběhu se zanořením přímo na roh obrobku](../../../images/guide/op-2d-lead-before.png) *Před: Lead nastaven na None, zanoření probíhá přímo na obrys.*

![Dráha nástroje 2D obrysu se šestimilimetrovým obloukovým náběhem, který se tečně stáčí do stěny](../../../images/guide/op-2d-lead-after.png) *Po: Obloukový náběh najíždí tečně z volného místa mimo polotovar.*

</div>

**Častá odmítnutí:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (otvor je užší než nástroj); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (mezeru nelze vyříznout, je užší než průměr nástroje); "a Contour's open boundary must be an open chain" (otevřená hranice obrysu musí být otevřený řetězec); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (korekci nelze použít pro tento nájezd nebo přechod mezi úrovněmi).

2D Contour přijímá plochy a hrany **Do not touch** (skupina Geometry, **Boundaries**). Celý nástroj se jim vyhýbá při řezech, nábězích a výbězích, propojeních i zanořeních. Řez, který se jim nemůže vyhnout, je odmítnut s hlášením, které jej jmenuje.

**Sekvence dokončování.** Se zapnutou volbou **Finish in this operation** (skupina Passes) provádí operace obrysu sekvenci dokončování na vybraných uzavřených smyčkách, na vybraných otevřených úsecích a na zdrojích z celého modelu a z polotovaru. Hrubovací pásmo vede řez na přídavku na obrábění zvětšeném o **Finish allowance**. Dokončovací průchody se pak po stejných dílech přibližují ke stěně až na přídavek na obrábění a každý vyjiskřovací průchod vede řez na přídavku na obrábění. Dno zůstává v každém pásmu na přídavku na obrábění. Hrubovací pásmo řeže posuvovou rychlostí **Feed**; dokončovací a vyjiskřovací pásma řežou posuvovou rychlostí **Finish feed**, nebo Feed, pokud není nastavena přepisující hodnota, a posuvová rychlost náběhů a výběhů se řídí posuvovou rychlostí jejich pásma. Každé pásmo se plánuje znovu s vlastními náběhy, výběhy a hloubkovými úrovněmi a nástroj mezi pásmy vyjede do roviny bezpečné vzdálenosti. Jedno radiální pásmo se obrobí celé, se všemi svými smyčkami, úseky a hloubkovými úrovněmi, teprve potom začne další pásmo. Pásmo, které nelze obrobit, způsobí odmítnutí operace s hlášením, které ji jmenuje a uvádí pásmo a jeho vzdálenost od stěny, například `rough band 1 of 2 at 6.0000 mm from the wall`.

Jeden seznam výběru může obsahovat uzavřené smyčky spolu s otevřenými úseky. Každé radiální pásmo pak obrábí nejprve své smyčky a po nich své úseky a nástroj mezi nimi vyjede do roviny bezpečné vzdálenosti. Přídržné můstky, položky **Do not touch**, korekce v řídicím systému nebo korekce opotřebení, naklopení 3+2 a zdroj ze skici DXF se se sekvencí odmítnou s hlášením, které je jmenuje, a neobrobí se jako jediný průchod.

**Počáteční bod na otevřeném úseku.** Počáteční bod, který vyberete na otevřeném úseku součásti nebo polotovaru, se bere na tom konci úseku, kde začíná řez. Je to bod úseku, nikoli dráhy nástroje. Výběr na druhém konci, podél úseku nebo na počátku, který by mohl patřit dvěma koncům, je odmítnut s hlášením, které jej jmenuje, a toto hlášení uvede, který konec vybrat.

**Nečitelné součásti se odmítají.** Operace obrysu již nehlásí řez ani "the part is solid below it" (součást je pod ním plná), když nelze přečíst hloubkový řez součástí. Dráhy z celého modelu, ze součásti, vyhýbací i vybrané dráhy odmítnou s hlášením, které to jmenuje, že řez nelze přečíst (například u otevřené nebo nemanifoldní skořepiny). Vnější obrys, který se po normalizaci zredukuje na nic, se již nevyhodnocuje jako volný. Opravte nebo znovu importujte model a potom generujte znovu.

**Nástroje, které neřežou středem.** Nástroj, který neřeže středem, se zanoří v náběhu nebo z úrovně na úroveň pouze tam, kde je celý jeho kruhový průřez mimo deklarovaný polotovar upnutí. CamCraft to ověřuje vůči konzervativnímu obalu polotovaru, zvětšenému o chybu sítě polotovaru (u kulaté tyče zahrnuje skutečnou kružnici mezi tětivami sítě). Bez deklarovaného polotovaru nebo tam, kde kruhový průřez překrývá tento obal, je zanoření odmítnuto s hlášením, které je jmenuje, a stejně tak polotovar, jehož věrnost sítě není známa.

**Výška začátku posuvu.** Skupinu **Feed start** na kartě Lead in / Lead out, která určuje, kde zanoření přechází z rychloposuvu na posuvovou rychlost, čtou pouze operace 2D Contour (obrys) a 2D Pocket. Jakýkoli jiný druh operace zadanou výšku odmítne s hlášením, které ji jmenuje (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). Hodnota **Auto** se nadále přijímá u všech druhů. Projekt uložený starší verzí se zadanou výškou u jiného druhu operace se otevře s výškou načtenou jako Auto a s poznámkou při načtení, která tuto operaci jmenuje.

## 2D Pocket

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Pohled shora na průchody vybírající vnitřek kapsy.](../../../operation-paths.svg#Pocket)

**Účel:** vybrání vnitřku uzavřené oblasti až na dno, přičemž ostrůvky zůstanou stát. Funkce **Detect pockets / slots** na stránce Model najde kapsy a vytvoří jednu na každý řádek.

**Výběr:** plocha dna nebo uzavřený řetězec hran; otevřený řetězec je jako hranice pro zahrnutí nebo vyloučení odmítnut.

Na profilu DXF vyberte uzavřené řetězce nebo vrstvu profilu. Řetězec uvnitř jiného vybraného řetězce téhož profilu je ostrůvek. Řetězce z různých profilů v sobě navzájem nikdy netvoří ostrůvky. Vybraná smyčka jednoho profilu, která obklopuje ostrůvek jiného profilu, způsobí, že se odfrézuje i tento ostrůvek. Otevřené a částečně se překrývající řetězce se při výběru odmítnou s hlášením, které je jmenuje. Kapsa na řetězcích DXF nepřijímá naklopení. Naklopení zrušte. Výšky nastavte podle polotovaru, protože profil DXF nemá žádné výšky modelu. 2D Adaptive a 2D Offset přijímají stejné výběry.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Průchody | Strategie | Auto (Zigzag, Waterline, Offset rings); Auto volí Waterline pro kruhový obrys, jinak Zigzag |
| Průchody | Boční krok | 3 |
| Průchody | Přídavek k ponechání | 0 |
| Průchody | Optimal load (% z D) | přibližně 14.6 (používá Offset rings) |
| Průchody | Průchod začíná na | Auto (Inside, Outside); používá Waterline a Offset rings |
| Výšky | Hloubka řezu | 5 |
| Výšky | Přídavek na dně | 0 |
| Náběh / výjezd | Nájezd | Helix, poloměr 1 (Plunge, Ramp, Arc) |

**Krok příliš malý pro postprocesor.** Rozteč průchodů (boční krok nebo krok, který dává **Optimal load**) musí být alespoň 0.001 mm, což je nejmenší krok, jaký může zobrazit souřadnice na výstupu z postprocesoru. Menší krok by na výstupu vytvořil pohyby, které se zaokrouhlí na stejné slovo, proto je odmítnut s hlášením, které jej jmenuje, ještě před sestavením jakékoli geometrie ("stepover ... mm is below the 0.001 mm posting lattice", nebo "optimal-load step ...").

**Ramp bez úhlu rampy.** Nájezd **Ramp** bez nastaveného úhlu rampy sestupuje pod úhlem 3 stupňů podél prvního řezu, nikdy strměji. Kde se tato rampa nevejde, nahradí ji šroubovice (helix) a poznámka k dráze ji jmenuje. Kde se nevejde ani šroubovice, je operace odmítnuta s hlášením, které to jmenuje ("entry refused: no ramp at the default ramp angle and no helix fits"); zkuste menší poloměr šroubovice nebo jiný nájezd. Nájezd nikdy nenahradí rampu zanořením do plného polotovaru.

![Vybraná operace 2D kapsy s panelem parametrů Passes a víceúrovňovou dráhou nástroje kapsy v zobrazovacím okně](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Cikcak dráha nástroje 2D kapsy s širokým bočním krokem čtyři a půl milimetru a hrubými rozestupy průchodů](../../../images/guide/op-2d-stepover-before.png) *Před: větší boční krok (4.5 mm) klade průchody dál od sebe.*

![Cikcak dráha nástroje 2D kapsy s jemným bočním krokem jedna celá osm desetin milimetru a hustými průchody po dně](../../../images/guide/op-2d-stepover-after.png) *Po: menší boční krok (1.8 mm) klade průchody po dně těsně k sobě.*

</div>

<div class="guide-pair">

![Dráha nástroje 2D kapsy typu waterline s přímým svislým nájezdem zanořením rovnou do dna kapsy](../../../images/guide/op-2d-entry-before.png) *Před: Nájezd Plunge se zanořuje přímo podél Z.*

![Dráha nástroje 2D kapsy typu waterline se šroubovicovým nájezdem, který postupně sestupuje do každé hloubky kapsy](../../../images/guide/op-2d-entry-after.png) *Po: Nájezd Helix sjíždí po spirále po naprogramovaném poloměru.*

</div>

**Pass starts at** (karta Passes) určuje, kde začíná každá úroveň prstenců. Je to stejná volba jako u 2D Offset:

- **Auto** řeže prstence od středu oblasti směrem ven. Když má oblast ostrůvek a její vnější okraj leží po celém obvodu mimo polotovar, začíná Auto na vnějším okraji, stejně jako **Outside**. Průchozí řez pak neoddělí pruh polotovaru mezi ostrůvkem a okrajem polotovaru.
- **Outside** začíná na vnějším okraji oblasti a postupuje dovnitř. Při omezení (containment) Outside je vnějším okrajem okraj polotovaru.
- **Inside** začíná u stěny ostrůvku nebo součásti a postupuje ven.

Pořadí prstenců mají jen prstencové strategie (Waterline, Offset rings). U prstencových průchodů kolem součásti se přejezd mezi prstenci, který nemůže zůstat v hloubce, zvedne do roviny **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** zvedá do výšky bezpečné vzdálenosti a **Retract plane** nebo **Keep down** zvedá do roviny odskoku, přičemž rovina je uvedena v souhrnné poznámce o zdvihu. Volba **Helix**, **Ramp** nebo **Plunge** spolu s **Inside** nebo **Outside** u strategie Waterline nebo Offset rings tento nájezd ponechá a vyvolá jedno informativní varování (`entry_not_recommended`), které doporučuje **Arc**. Řádky strategie Zigzag a zbytkové obrábění si ponechávají vlastní pořadí a dřívější přejezdy. Když pro ně nastavíte Inside nebo Outside, poznámky k dráze uvádějí, že se tato volba nepoužije.

**Do not touch** platí také pro 2D Pocket, včetně zbytkového obrábění. V části **Geometry > Boundary > Boundaries** zvolte **Pick protected** a vyberte plochy modelu nebo řetězce hran. Zvolte **Done**, nastavte **Clearance** a zvolte **Apply**. Zakázaná oblast chrání břity, stopku a držák nástroje při řezech, nájezdech, přejezdech se sníženým nástrojem (keep-down), přejezdech rychloposuvem a při závěrečném zdvihu do výšky bezpečné vzdálenosti. Hodnota Clearance přidává odstup k **Stock to leave**. Řez, pro který není bezpečné místo, je odmítnut s hlášením, které jej jmenuje; zkontrolujte zbývající polotovar kolem chráněných prvků. Nástroj MCP `set_operation_do_not_touch` nastavuje stejnou ochranu.

Plánovaný rohový výštip, ke kterému se nedostane žádný průchod, není dokončený řez. Poznámky operace označí příslušný roh hranice: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Každý vynechaný roh je uveden jen jednou, i když se týká několika úrovní. V tomto rohu zůstane materiál. Zkontrolujte dráhu a podle potřeby změňte nástroj, hranici nebo volbu výštipu; před postprocesováním dráhu znovu vygenerujte a ověřte.

**Entry positions (pre-drilled)** (karta Lead in / Lead out): text přepínače zobrazený po najetí myší říká, že nástroj provede přímé zanoření do předvrtané díry z dřívější vrtací operace v tomto upnutí, pokud díra uvolňuje místo pro nástroj až do dané úrovně; ostatní úrovně si ponechají metodu Entry (nájezd) nastavenou nad tímto přepínačem.

**Varování na vhodnost nástroje při úpravách:** když nástroj operace 2D Pocket nemá žádnou polohu uvnitř přesné oblasti, kterou bude řezat Generate (po odečtení poloměru nástroje a **Stock to leave**), CamCraft varuje už při úpravě a nečeká na odmítnutí při generování. Stejné upozornění se zobrazí na kartě **Geometry** operace v aplikaci a jako pole `warning` nejvyšší úrovně v odpovědích MCP na `add_operation`, `edit_operation`, `set_tool` a `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Úprava se i tak provede a lze ji vrátit zpět. Žádné varování se nevyvolá, když se nástroj vejde (například s omezením **Outside**, které řeže z volného prostoru), když je zapnuté zbytkové obrábění nebo když oblast generátoru nelze při úpravě sestavit (například naklopený rámec 3+2, otočený souřadný systém obrobku (WCS) nebo obrys z náčrtu), takže přípustná kapsa nikdy nedostane varování na základě hrubého odhadu.

**Běžná odmítnutí:** "pocket is narrower than the tool" (kapsa je užší než nástroj) (u pásu kolem součásti se zdrojem z polotovaru uvádí odmítnutí pás polotovaru, průměr nástroje, přídavek ponechaný na každé stěně a u obdélníkového pásu minimální šířku strany a navrhuje menší nástroj, větší přesah polotovaru nebo 2D Contour); "stepover leaves bands the tool cannot reach" (boční krok nechává pásy, kam nástroj nedosáhne); výběr, který "projects to a line from above and bounds no area" (se při pohledu shora promítá do přímky a neohraničuje žádnou plochu).

Pocket, 2D Adaptive a 2D Offset mohou také použít dvě otevřené hrany součásti jako stěny pásu. Obrys polotovaru uzavírá jeho konce. Obě stěny musí být vodorovné ve stejné výšce a vést podél sebe, aniž by se křížily. **Extend past** prodlužuje otevřené konce pásu podél stěn, aniž by jej rozšiřoval. Při nulovém prodloužení se střed nástroje zastaví o poloměr uvnitř hrany polotovaru; prodloužení alespoň o jeden poloměr dostane nástroj za tuto hranu. Smíšené výběry otevřených a uzavřených prvků, nejednoznačné pásy a omezení polohy nástroje On nebo Outside jsou odmítnuty.

Slepá drážka ve tvaru U může použít plochu svého dna nebo všechny tři horní hrany. Drážku určují dvě boční stěny a uzavřený konec; obrys polotovaru uzavírá její otevřené ústí. **Extend past** otevře toto ústí za hranu polotovaru. Chybějící stěna, nestejné výšky stěn nebo nejednoznačné ústí jsou odmítnuty.

**Arc turns at corners and links** zaobluje rohy u operací kapsovací skupiny. Volitelný parametr **Arc radius** má, pokud není zadán, výchozí hodnotu rovnou poloměru nástroje. Zadaný poloměr musí být alespoň 0.01 mm a nesmí být větší než poloměr nástroje. Poznámky k dráze uvádějí materiál, který v rozích zůstal kvůli zaoblení. Trochoidální metoda u Adaptive tuto volbu odmítá, protože obloukový pohyb už zajišťují její smyčky.

**Rest machining** na kartě **Passes** umožňuje menšímu nástroji uříznout to, co zanechalo dřívější hrubování. Zapněte je, zvolte **Rest stock from > Previous operations** a potom **Apply**. CamCraft v každé hloubce řezu načte polotovar ponechaný dřívějšími operacemi tohoto upnutí; zadané rozměry předchozího nástroje skryje. **Rest allowance** zvětší zbytkovou oblast tak, aby se překrývala s dřívějším řezem. Například kapsu nahrubujte frézou o průměru 12 mm a za ni vložte operaci Pocket s nástrojem 6 mm, která vybere zbývající rohy. Program vygenerujte v daném pořadí. Pokud dřívější operace v těchto hloubkách nic neodebraly, vyřeže se celá kapsa; pokud nic nezbývá, generování ohlásí "no rest material" (žádný zbytkový materiál).

Zbytkové obrábění podporuje Waterline, Offset rings a Zigzag; Auto používá Waterline. Stará strategie Pocket Adaptive je odmítnuta. Chybějící nebo zastaralé dřívější dráhy nástroje jsou odmítnuty s hlášením, které je jmenuje: "generate the program in order" (vygenerujte program v daném pořadí) nebo "regenerate the program in order" (znovu vygenerujte program v daném pořadí). Odmítnutí vyvolá také dřívější potlačená operace se zaznamenaným řezem; zrušte její potlačení nebo zvolte **Entered tool**, která místo načítání předchozích řezů důvěřuje rozměrům, jež zadáte. Zbytkové obrábění podle předchozích operací je u naklopené operace Pocket odmítnuto; zrušte naklopení nebo použijte Entered tool. Předvrtaný nájezd a zbytkové obrábění nelze kombinovat; jedno z nich vypněte.

**Díra skrz dno není ostrůvek.** Díra, která prochází vybraným dnem kapsy, se při řezu přejede a nezůstane stát jako ostrůvek: válcové zahloubení nad průchozí dírou se kapsuje nástrojem, který se do zahloubení vejde, a drážce s dírami ve dně nezůstanou napříč žádná žebra. **Detect pockets / slots** (a nástroj MCP `detect_pockets`) počítají jako ostrůvky jen vnitřní prstence, u nichž materiál vystupuje nad dno, a ostatní uvádějí jako `holes`.

**Otevřená kapsa se řeže až za svou otevřenou hranu.** Operace 2D Pocket na vybraném dně přejíždí každou otevřenou hranu, za kterou nestojí žádný materiál součásti: střed nástroje vyjede za hranu o polovinu poloměru nástroje, takže fréza ji přesáhne o jeden a půl poloměru a nezanechá slupku podél hrany ani materiál v rozích, kde se s ní setkává stěna. **Stock to leave** platí jen pro stěny, ne pro otevřenou hranu. Uzavřená kapsa se nemění a stejně tak oblast, kterou jste sami nakreslili pomocí **Boundaries**. Otevřený zářez, který je o něco širší než nástroj, se vyřeže; zářez užší než nástroj je odmítnut s hlášením, které jej jmenuje (stejně tak otevřené vybrané dno s ostrým vnitřním rohem menším než přibližně 84 stupňů). 3D Pocket uplatňuje na svých vybraných plochách stejné pravidlo.

<a id="pre-drilled-entry"></a>

### Předvrtaný nájezd

Když je zapnuto **Entry positions (pre-drilled)**, operace 2D Pocket, 2D Adaptive, 3D Pocket a Slot provádějí přímé zanoření do díry, kterou před nimi ve stejném upnutí vytvořil vrták v operaci Drill. Jakýkoli jiný druh operace tento přepínač odmítne s hlášením, které jej jmenuje. Díra se použije jen tehdy, když je prokázána:

- průměr vyvrtané díry je alespoň průměr nástroje s přidáním 0.1 mm na každé straně;
- polotovar, který zanechala předcházející část programu, je pod kruhem nástroje otevřený až dolů k úrovni, na kterou se najíždí;
- kužel špičky vrtáku se počítá jen tam, kde je širší než tento kruh.

Neprokázaná díra se nikdy nepovažuje za prázdný prostor. Pokud není prokázána žádná díra (žádná předcházející operace Drill, příliš úzký vrták, díra, která končí nad danou úrovní, nástroj, který neřeže přes střed, poloha 3+2), zůstává v platnosti metoda Entry (nájezd), kterou jste zvolili, a poznámka k dráze uvádí důvod.

- **2D Pocket:** použije se prokázaná díra, kterou může řez opustit; každá úroveň do ní provede zanoření.
- **Slot:** pohyb po drážce se rozdělí v bodě nejbližším díře: koncový úsek se řeže dopředu a potom se po novém nájezdu dírou řeže počáteční úsek pozpátku. Drážka se zaobleným dnem (**Floor radius** větší než 0) zatím díry nenačítá a oznámí to jmenovitě.
- **2D Adaptive:** plán Spiral se rozrůstá od díry, přičemž kruh nástroje tvoří jeho výchozí otvor, a každá úroveň do něj provede zanoření bez šroubovice a bez rampy. K tomu je potřeba díra s prokázaným otevřením až k poslední úrovni řezu, její střed alespoň 0.05 mm uvnitř oblasti středu frézy, nástroj řezající přes střed a **Pass starts at** nastavené na Auto. Zbytkové obrábění, Trochoidální metoda a prvky **Do not touch** zatím díry nenačítají a každá z těchto funkcí to uvede v poznámce.
- **3D Pocket:** při prostém postupu po úrovních provede každá úroveň zanoření do díry, která je otevřená až k rovině dané úrovně, jejíž střed leží uvnitř oblasti středu frézy této úrovně a z níž jedna tětiva uvnitř této oblasti dosáhne k plánu, aniž by zkřížila naplánovaný průchod. **Pass starts at** s volbou Inside nebo Outside a úrovně obsluhované plánem HSM si ponechávají vlastní nájezd.

**Ručně zadaný bod nájezdu (2D Pocket).** Díru, kterou nevytvořila žádná operace Drill, lze zadat ručně přes MCP `edit_operation` s `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` a `hole_exists`). Bod se přijme jen s výslovnou volbou `hole_exists: true`, která říká, že díra tam opravdu je, a jen u operace 2D Pocket se zapnutým nájezdem do předvrtané díry. Bez této volby, u jiného druhu operace nebo s nepoužitelným číslem je odmítnut hlášením, které jej jmenuje. Při generování je bod odmítnut s uvedením čísel, když je průměr menší než průměr nástroje plus 0.1 mm na každé straně, když jeho střed leží mimo oblast řezu kapsy, když je `bottom_z` nad nejhlubším řezem, když je kapsa v poloze 3+2 nebo když jeho sloupec zanoření zasahuje do zakázané oblasti **Do not touch**. Bod, který projde, se přidá k dírám od předchozích operací Drill; dráha má jednu poznámku, která bod jmenuje a uvádí, že se spoléhá na vaši volbu, protože žádná operace jej neověřuje. Po úpravě bodu je dráha neaktuální.

## 2D Adaptive

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Pohled shora na smyčkové průchody kapsou s malým radiálním záběrem.](../../../operation-paths.svg#Adaptive2D)

**Určení:** hrubování kapsy s konstantním bočním zatížením nástroje, takže může jít hlouběji a rychleji, než dovoluje pevný boční krok. Zvolte ji místo Pocket pro tvrdé materiály nebo hluboké hrubování; je to mechanika operace Pocket s roztečí průchodů určenou zatížením.

**Výběry:** jako u Pocket. U profilu DXF platí výběry a odmítnutí operace 2D Pocket.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Průchody | Optimal load (% z D) | přibližně 14.6 |
| Průchody | Přídavek k ponechání | 0 |
| Výšky | Hloubka řezu | 5 |
| Náběh / výjezd | Nájezd | Šroubovice, poloměr 1 |

Adaptive a ofsetové prstence určují rozteč průchodů pomocí **Optimal load** x průměr nástroje, nikoli pomocí bočního kroku. Volání MCP nebo skriptu, které uvádí `stepover` pro 2D Adaptive nebo pro 2D či 3D Pocket s Adaptive nebo ofsetovými prstenci, je odmítnuto hlášením, které tento parametr jmenuje: nastavte `optimal_load` (boční krok / průměr nástroje, nejvýše 0.5) a `stepover` vynechte. Boční krok, který uložilo dřívější volání, se neodmítá.

Nájezd po šroubovici se udržuje dostatečně mělký, aby první kolo po něm zůstalo v mezi zatížení plánovače. Strmější stoupání se drží na této mezi a dráha to uvádí ("adaptive: helix pitch held at ... mm"). Když mez vyžaduje více závitů, než lze u šroubovice vypsat postprocesorem, je kapsa odmítnuta hlášením, které ji jmenuje; použijte nájezd po rampě nebo zanořením, nebo hlubší úroveň.

Trochoidální dočišťovací průchody operací 2D a 3D Adaptive se kontrolují vůči mezi záběru. Pokud dočišťovací průchod zabírá více, než je mez, průchod sám sestupuje do hloubky po krocích a dráha zobrazí pojmenované informativní varování.

Se zapnutou volbou **Entry positions (pre-drilled)** může plán Spiral začít v ověřené vyvrtané díře od dřívější operace Drill (vrták) v upnutí; viz [Nájezd do předvrtané díry](#pre-drilled-entry).

**Method** vybírá Spiral nebo Trochoidal. Trochoidální metoda sleduje středové pruhy kapsy, včetně souběžných větví kolem ostrůvků, a potom dočistí rohy. Při **Method = Trochoidal** se zobrazí tyto další ovládací prvky:

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Průchody | Maximální záběr | 90 stupňů; dopředný krok se zmenšuje, aby se tato mez dodržela |
| Průchody | Šířka smyčky | Veškeré místo; volitelně omezte pás, který pokrývají středy smyček |
| Průchody | Návrat | Auto: mikrozdvih 0.3 mm, pokud to dovolí výška bezpečné vzdálenosti, jinak Retract (odskok) |
| Průchody | Výška mikrozdvihu | 0.3 mm, když je vybrán Microlift |
| Posuvové rychlosti | Posuvová rychlost návratu | Řezná posuvová rychlost; volitelně zadejte jinou posuvovou rychlost |

Maximální záběr musí být větší než 0 a nejvýše 180 stupňů. Zadaná šířka smyčky musí být kladná; její skutečnou šířku omezuje dostupný kanál. Mikrozdvih nad výšku bezpečné vzdálenosti je odmítnut. Pokud musí návrat stoupat výš, zvolte Retract (odskok). Tyto ovládací prvky neplatí pro Spiral.

**Pass starts at** (karta Passes) určuje, kde začíná každá úroveň. Je to stejná volba jako u 2D Offset:

- **Auto** je plán, podle kterého 2D Adaptive vedl řez vždy.
- **Outside** začíná na vnější hraně oblasti a postupuje dovnitř. Tam, kde oblast přesahuje hranu polotovaru a je zde místo pro nájezd mimo materiál, vede adaptivní plán řez pásem z volného prostoru dovnitř a končí na stěně součásti. Tam, kde takové místo není (například u omezení Outside, které končí tam, kde se nástroj dotýká polotovaru, nebo u uzavřené kapsy), vedou řez oblastí ofsetové prstence od její vnější hrany dovnitř a poznámky operace to uvádějí.
- **Inside** začíná uprostřed kapsy bez ostrůvků a rozrůstá se ven k její stěně (adaptivní plán). V oblasti s ostrůvky nebo se součástí uvnitř se řez vede ofsetovými prstenci od stěny ostrůvku nebo součásti směrem ven a poznámky to uvádějí.

Trochoidální metoda nemá žádné pořadí prstenců: Inside a Outside odmítá.

**Do not touch** (karta Geometry, **Boundaries**): jako u 2D Offset, u obou metod. 2D Adaptive plánuje jednu oblast pro všechny úrovně, takže jeho zakázaná oblast platí na každé úrovni od dna až po výšku bezpečné vzdálenosti. Vedle chráněné položky, která je nižší než horní okraj řezu, ponechává více polotovaru než 2D Offset, který se vyhýbá po jednotlivých úrovních.

**Běžná odmítnutí:** jako u Pocket. U trochoidální metody (**Method = Trochoidal**) také **Pass starts at** s jinou hodnotou než Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Pohled shora na soustředné ofsetové průchody uvnitř kapsy.](../../../operation-paths.svg#Offset2D)

**Určení:** hrubování kapsy v soustředných prstencích od hranice dovnitř s pevným bočním krokem. Zvolte ji místo Adaptive, když chcete spíše rovnoměrný ofsetový vzor než konstantní zatížení.

**Výběry:** jako u Pocket. **Nastavení:** boční krok 3, hloubka řezu 5, přídavek (Stock to leave) 0, nájezd po šroubovici (Helix) s poloměrem 1.

U profilu DXF přijímá 2D Offset stejné výběry jako 2D Pocket.

**Známý problém ve verzi 0.26.0:** **Inside** a **Outside** u 2D Offset mohou místo zamýšlených prstenců v jedné úrovni vytvořit lineární řezy po rampě a zdvihy. Před spuštěním postprocesoru tyto dráhy zkontrolujte; pokud se to týká vaší zakázky, použijte **Auto**. Tato poznámka k vydání platí, dokud nevyjde sestavení s opravami.

**Pass starts at** (karta Passes) určuje, kde začíná každá úroveň:

- **Auto** vede řez prstenci uzavřené kapsy od středu oblasti směrem ven. V tomto pořadí vedl 2D Offset řez vždy. Kolem součásti vybere **Auto** možnost Inside nebo Outside (viz níže).
- **Outside** začíná na vnější hraně oblasti a postupuje dovnitř. Každý prstenec je o jeden boční krok dále dovnitř než předchozí prstenec. Stěna součásti přijde na řadu jako poslední. U omezení Outside je vnější hranou hrana polotovaru: každá úroveň začíná vně polotovaru a končí na stěně součásti. Použijte tuto volbu, chcete-li zabránit drážkám v plné šířce v polotovaru.
- **Inside** začíná na stěně součásti nebo ostrůvku a postupuje ven. Každý prstenec sleduje stěny a vnější hrana přijde na řadu jako poslední.
- Tam, kde se spojují ofsetové prstence dvou laloků, už prstence v místě spojení nevedou řez průchodem v plné šířce.
- Některé řezy stále zabírají celou šířku nástroje. Dráha pak zobrazí varování **Pass start**, které jmenuje daný případ:
  - **Outside** u uzavřené kapsy: první prstenec vede podél stěny kapsy.
  - **Inside** u omezení Outside: první prstenec vede podél stěny součásti.
  - **Inside** kolem ostrůvku: první prstenec vede podél stěny ostrůvku.
  - Místo užší než nástroj plus jeden boční krok, nebo polotovar, na který počáteční hrana nedosáhne.
- Materiál uvnitř díry (otvor dutého nálitku, polotovar uvnitř součásti ve tvaru prstence) začíná od své vlastní hrany. S volbou **Inside** nemá díru, ze které by začal, takže se řez vede od středu směrem ven, stejně jako u **Auto**, a poznámka to uvádí.
- Pokud by po prstencích od počáteční strany zůstal stát materiál, vede se v této oblasti řez místo toho v pořadí **Auto** a varování **Pass start** uvádí, jak velká plocha by po prstencích zůstala.

Tam, kde oblast obchází součást (omezení Outside), vedou Auto, Inside i Outside řez stejnými prstenci. Prstence jsou ofsety součásti oříznuté na oblast, kam dosáhne střed nástroje. Tam, kde se spojují prstence ze dvou stran součásti, vedou výplňové prstence s menším krokem řez pásem mezi nimi. Volba mění jen počáteční stranu a pořadí prstenců:

- **Inside** obrábí nejprve stěnu součásti a postupuje ven.
- **Outside** vede řez stejnými prstenci v opačném pořadí. Vnější hrana je první a stěna součásti poslední. Žádný prstenec nekončí na stěně součásti.
- **Auto** vybere Outside, když je polotovar známý a vnější hrana oblasti je po celém obvodu mimo materiál. Ve všech ostatních případech vybere Inside.

Každý řez v plné šířce nástroje je na dráze uveden. Než spustíte postprocesor, přečtěte si tyto poznámky.

**Start** a **Exit** (skupina Entry and exit) určují, kde se na každé úrovni najíždí a kde je výjezd. Klikněte na **Type X Y** a zadejte X a Y v souřadnicích modelu, nebo klikněte na **Pick start** či **Pick exit** a potom klikněte do výřezu.

- První prstenec každé úrovně začíná ve svém bodě nejbližším počátečnímu bodu. Tam se provede zanoření, sjezd po šroubovici nebo po rampě. Nájezd Arc sjíždí dolů mimo materiál, vně polotovaru, a jeho oblouk se tam napojí na prstenec. **Pass starts at** určuje, který prstenec je první.
- Poslední prstenec každé úrovně pokračuje dál až do svého bodu nejbližšího bodu výjezdu a tam se nástroj zvedne.
- Bod smí být od svého prstence vzdálen nejvýše 1.5 průměru nástroje. Vzdálenější bod nebo nájezd, který se tam nevejde, je odmítnut a hlášení jej jmenuje. Bod se neposune.
- Nakloněná operace 2D ofset (3+2) tyto body nepřijímá.

**Approach distance** (karta **Lead in / Lead out**, skupina **Approach**) platí, když je **Pass starts at** nastaveno na **Inside** nebo **Outside**. Je to vzdálenost vně okraje polotovaru, ve které nástroj sjede mimo materiál na hloubku řezu, než najede do prvního řezu. Výchozí hodnota je 2 mm a nula je povolena. Pro Auto je tento řádek skrytý. Operace 2D Pocket a 2D Adaptive mají stejný řádek. Úprava je jeden krok zpět a soubor projektu hodnotu uchovává. Agenti ji nastavují jako `links.approach.approach_distance` pomocí `edit_operation` nebo `add_operation`. Záporná hodnota je odmítnuta a hlášení ji jmenuje: "the approach distance outside the stock must be zero or a positive length in mm".

**Propojení prstenců v rovině a pojmenovaná zvednutí:** u průchodů Waterline a ofsetových prstenců kolem součásti (u operací 2D ofset, 2D Pocket a u náhradních prstenců 2D Adaptive) s volbou **Pass starts at** nastavenou na **Inside**, **Outside** nebo **Auto** zůstávají prstence v hloubce a propojují se v rovině řezu. Při volbě **Inside** a **Outside**, kde okraj polotovaru leží blízko zakřivené stěny součásti, bere CamCraft stěnu součásti jako jednu stěnu (s tolerancí hranice 10 um, která pokrývá rozdíly z nahrazení oblouků úsečkami na obou stranách) a neodděluje z ní drobné úseky stěny; tím se zabrání zvedání a přejíždění přes součást k drobným úsekům a zanořování do materiálu v těchto místech. CamCraft prokáže buď přímou tětivu projetou posuvovou rychlostí mimo materiál nebo již obrobeným materiálem, nebo přesun podél okraje oblasti v mezích **Max stay-down distance**, při kterém nevzniká řez v plné šířce nástroje. Nástroj se zvedne, jen když nelze prokázat žádné propojení v rovině, a to podle nastavení **Lead in / Lead out > Linking > Between passes**: zvedne se do výšky bezpečné vzdálenosti, když je **Between passes** nastaveno na **Clearance plane**, nebo do roviny odskoku, když je **Between passes** nastaveno na **Retract plane** nebo **Keep down**. Zvednutí jsou seskupena podle důvodu a roviny. Každá skupina přidá jednu poznámku, která uvádí rovinu (`the tool lifted to the clearance height` nebo `the tool lifted to the retract plane`), počet zvednutí, polohu prvního zvednutí a důvod (opuštění volné oblasti, náraz do upínacího přípravku Do not touch, křížení plánovaného řezu, řez neobrobeným polotovarem v plné šířce nástroje, překročení maximální vzdálenosti přejezdu bez zvednutí nebo žádná potvrzená oblast). Uzavřené kapsy, řádky Zigzag a spirály Adaptive si ponechávají dřívější propojení.

**Obloukový nájezd mimo materiál:** u prstencových průchodů kolem součásti s volbou **Pass starts at** nastavenou na **Inside** nebo **Outside** (nebo **Auto** po vyhodnocení) dá volba **Entry > Type = Arc** nájezd **Arc**, který se zanoří mimo materiál, vně obalového kvádru polotovaru o poloměr nástroje plus **Approach distance**, sjede posuvovou rychlostí na hloubku řezu a v rovině řezu přejde tečným obloukem G17 na první prstenec. Výchozí hodnota **Arc radius** je průměr nástroje (`Auto`) a výchozí hodnota **Arc sweep** je 90 degrees (`Auto`, nejvýše 90 degrees); pokud se jmenovitý poloměr nevejde, CamCraft zkusí až čtyři postupná půlení a při použití menšího poloměru přidá poznámku. Jmenovitý poloměr a tyto čtyři menší poloměry dávají nejvýše pět pokusů. Když se při volbě **Outside** s **Arc** nevejde žádný nájezd mimo materiál, generování se odmítne s pojmenovaným hlášením (`entry refused: no air room for an Outside entry...`), místo aby přešlo na šroubovici nebo rampu; při opětovném nájezdu po zvednutí nad materiál CamCraft nejprve zkusí nájezd mimo materiál, potom zanoření na dno již obrobené v této hloubce, a pokud se nevejde ani jedno, odmítne a hlášení to uvede. Prostor mimo materiál určuje celá silueta polotovaru při pohledu ve směru nástroje, takže se počítá i tenká příruba polotovaru z modelu: operace 2D ofset a operace 2D Adaptive, která přejde na své prstence, skrz ni nikdy nesjíždějí. Kde žádný nájezd z prostoru mimo materiál nedosáhne za přírubou k součásti, je hladina odmítnuta a hlášení to uvede ("no air room for an Outside entry"). Jednostranná příruba širší než těleso je pro **Outside** odmítnuta a operace 2D ofset s volbou **Auto** poblíž takové příruby je odmítnuta také, bez přechodu na Inside. Když se při volbě **Inside** s **Arc** nevejde žádný nájezd mimo materiál, CamCraft použije pojmenovanou náhradu Helix nebo Ramp (informativní varování `entry_stand_in`), nebo odmítne a hlášení to uvede, pokud se nevejde ani jedna.

**Varování o náhradním zanoření:** u operace 2D Pocket a dalších rovinných strategií po hladinách, kde se zvolený nájezd (šroubovice, rampa nebo oblouk) na některé hladině nevejde, jej nahradí osové zanoření posuvovou rychlostí pro zanoření. Operace pak nese jedno informativní varování (`stand_in_dive` přes MCP), které udává počet hladin a jmenuje první pohyb; poznámky k dráze nástroje uvádějí, kde se každé zanoření provádí. Dříve to uváděly jen poznámky. Postprocesování se nezablokuje, protože řez je stále ověřen. Použijte menší poloměr šroubovice, úhel rampy nebo poloměr oblouku, případně širší oblast, aby se zvolený nájezd vešel, a pokud náhradu ponecháte, nástroj, který umí řezat při zanoření.

**Automatické přepnutí na Arc u operace 2D ofset:** změníte-li **Pass starts at** z **Auto** na **Inside** nebo **Outside**, dokud je **Entry > Type** stále na výchozí hodnotě **Helix**, přepne se **Entry** automaticky na **Arc**, když zvolíte **Apply** nebo **Generate** (jeden krok Undo obnoví **Auto** i **Helix**). Stejné přepnutí platí pro MCP `add_operation` a `edit_operation`, když je `"entry"` vynecháno. CamCraft ponechá vámi zvolený nájezd, když je `"entry"` výslovně nastaveno ve stejném volání MCP, když se použije recept řezu, když už bylo zvoleno **Plunge** nebo **Ramp**, když přepnete zpět na **Auto** nebo když po přechodu na **Inside** nebo **Outside** znovu vyberete **Helix**.

**Výslovně zvolený nájezd Helix, Ramp nebo Plunge:** všechny čtyři typy nájezdu (**Plunge**, **Ramp**, **Helix** a **Arc**) lze stále vybrat v **Lead in / Lead out > Entry > Type**. Když je **Pass starts at** nastaveno na **Inside** nebo **Outside** a ponecháte **Helix**, **Ramp** nebo **Plunge**, CamCraft provede vybraný nájezd tak, jak je zvolen (neexistuje automatická náhradní rampa pro slepá místa), zobrazí doporučení Arc přímo pod **Type** na stránce **Lead in / Lead out** operace **2D Offset** a při generování vyvolá jedno neblokující informativní varování (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Po ověření řezu se postprocesování kvůli tomuto informativnímu varování nezablokuje.

**Do not touch** (karta Geometry, **Boundaries**): vyberte plochy nebo řetězce hran, které chcete chránit před každým řezem, zanořením, rampou, šroubovicí, přejezdem bez zvednutí a propojením rychloposuvem v rozsahu celé sestavy nástroje (břity, stopka a držák nástroje). **Clearance** nastavuje dodatečný 3D odstup navíc k **Stock to leave**. Chráněné plochy a hrany zůstávají ve výřezu zvýrazněné, dokud je operace vybraná.

**Nekompatibilní změna souboru:** chráněné operace vyžadují formát projektu verze 73. Starší sestavení, které podporuje jen verzi 72 nebo nižší, novější soubor odmítne. Nemůže jej otevřít a ochranu ignorovat. Starší projekty se načtou bez chráněných výběrů. Pokud se musíte vrátit ke staršímu sestavení, uschovejte si starší kopii.

**Časté důvody odmítnutí:** stejné jako u operace Pocket; výběr položky, která už je ve výběru obrábění operace nebo v hranici Include; nebo kolem chráněné položky nezbývá bezpečný prostor pro řez.

## Slot (drážka)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Pohled shora na přímé průchody mezi koncovými body drážky.](../../../operation-paths.svg#Slot)

**Použití:** přímá drážka dané šířky mezi dvěma body. Drážka se zadá ručně nebo se převezme z vhodné vybrané geometrie drážky; **Detect pockets / slots** ji může vytvořit podél osy rozpoznané drážky.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometrie | Šířka drážky | 4 |
| Geometrie | Prodloužení za A / Prodloužení za B | 0 / 0 |
| Geometrie | Poloměr dna | 0 (rovné dno) |
| Průchody | Boční krok / Přídavek | 3 / 0 |
| Průchody | Průchod začíná na | Auto (pevné) |
| Výšky | Hloubka řezu | 5 |
| Náběh / výjezd | Nájezd | Zanoření, poloměr šroubovice 1 |

Operace Drážka řeže v každé hloubce jeden souvislý průchod. Když se šířka řezu rovná průměru nástroje, sleduje osu drážky. Širší řez spojí řádky a zakončí je oběhem podél stěn.

**Zakřivená osa z profilu DXF.** Vyberte jeden otevřený řetězec úseček a tečných oblouků. Konce drážky se převezmou z konců řetězce a zadaná šířka zůstává. Operace Drážka a Trochoidální drážka sledují řetězec a obráběnou oblastí je kanál, který šířka opíše podél něj. Odmítnuty jsou a hlášení je jmenuje: ostrý roh v řetězci ("the picked centerline has a sharp corner"), oblouk s poloměrem menším než polovina šířky drážky ("the picked centerline bends at a radius of ...") a drážka užší než nástroj. Na zakřivené ose zatím nejsou k dispozici prodloužení na koncích, zaoblené dno, výběr začátku nebo výjezdu, předvrtaný nájezd a obloukové obraty na koncích řádků. V ohybu může operace Trochoidální drážka odmítnout smyčky, které vyplňují celý kanál ("the centre line turns too tightly for loops this wide"): nastavte šířku smyčky o něco menší než kanál.

Na kartě **Passes** zapněte **Arc turns at row ends**, aby se zaoblily rohy v místech spojení řádků drážky. **Arc radius = tool radius** je automatické nastavení. Chcete-li zadat **Arc radius**, zrušte jeho zaškrtnutí. Drážka s jedním řádkem nemá žádný obrat k zaoblení. U širších drážek si přečtěte v poznámkách k dráze informace o materiálu, který po zaoblení zůstane.

U operací Face (čelní frézování), 2D Contour (obrys) a Slot (drážka) jsou obloukové obraty ve výchozím nastavení vypnuté. Výslovně zadaný poloměr musí být nejméně 0.01 mm a nejvýše roven poloměru nástroje.

Pole A a B jsou na kartě Geometry ve vlastním oddílu **Manual**; šířka drážky a řádky prodloužení zůstávají mimo něj. Když je u operace otevřená karta Geometry, není nic vybráno a panel Properties je viditelný, zobrazovací okno označí body A a B křížky a nakreslí mezi nimi úsečku. Značky sledují každou úpravu ještě předtím, než zvolíte Apply. Slouží jen k zobrazení; potvrzená úprava je změna parametru, kterou lze vrátit zpět.

**Kontrola šířky a přídavku při úpravě:** při změně **Slot width**, **Stock to leave** nebo **Floor radius** se při potvrzení úpravy (v aplikaci přes **Apply** a přes MCP příkazem `edit_operation`) zkontroluje, zda se nástroj vejde, a pokud se vejít nemůže, dokument zůstane beze změny. Dostupný prostor je `width - 2 * stock_to_leave`; řez po ose drážky v plné šířce, kdy se průměr nástroje rovná tomuto prostoru, je povolen a každý širší nástroj je odmítnut hlášením, které ho jmenuje (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, nebo `no tool fits - make the stock to leave smaller`, když `width - 2 * stock_to_leave <= 0`). Úprava nesouvisejících polí, například posuvových rychlostí nebo výšek, u existující úzké drážky stále projde, takže starší operace lze dál upravovat.

**Časté důvody odmítnutí:** "slot is narrower than the tool" (drážka je užší než nástroj); "slot width must be positive" (šířka drážky musí být kladná); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (nástroj je širší, než drážka dovoluje: zvolte menší nástroj).

**Floor radius** vytvoří drážku se zaobleným dnem (rádiusovou drážku), která se řeže kulovou stopkovou frézou. Nula znamená rovné dno. Bottom Z je nejnižší bod zaobleného dna: špička koule ho dosáhne na ose drážky a střed koule je o jeden poloměr koule nad ním. Poloměr dna rovný poloměru koule dá v každé hloubce jeden průchod po ose. Větší poloměr dna dá řady vzdálené od sebe nejvýše o hodnotu **Stepover**. Jedna řada je vždy na ose a řady po obou stranách jsou vůči ní zrcadlové. Každá řada se řeže do hloubky, v níž se koule dotýká dna, a mezi řadami se nástroj zvedne do výšky bezpečné vzdálenosti. Menší boční krok zanechá na dně nižší hřebínky. **Stock to leave** zůstává na stěnách i na zaobleném dně, měřeno kolmo ke dnu.

Na obou koncích jede každá řada v plné hloubce až k zaoblené koncové stěně. Zaoblený příčný průřez tedy pokračuje až ke koncové stěně: konec dna nemá rotační (kulový) tvar. Pokud součást potřebuje kulový konec, použijte 3D operaci.

Odmítá se hlášením, které daný případ jmenuje: kulová stopková fréza na rovném dně (rohy u dna zůstanou neobrobené), válcová stopková fréza s rovným čelem nebo stopková fréza s rohovým rádiusem na zaobleném dně, poloměr dna menší než poloměr koule, poloměr dna menší než polovina šířky drážky a drážka příliš mělká pro své zaoblené dno.

Když je zapnuto **Entry positions (pre-drilled)**, provede drážka (operace Slot) zanoření do díry, u níž vrták (operace Drill) zařazený před ní ve stejném upnutí prokazuje, že je volná; jinak platí způsob nájezdu, který jste zadali, a poznámka uvede proč. Viz [Předvrtaný nájezd](#pre-drilled-entry).

**Extend past A** a **Extend past B** prodlužují průchod za příslušný konec ve směru délky drážky. Hodnoty musí být konečné a nezáporné. Prodloužení i nadále procházejí kontrolami součásti. Prodloužení do materiálu, který má zůstat, zablokuje postprocesing.

## Trochoidal slot (trochoidální drážka)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Pohled shora na překrývající se smyčky postupující podél drážky.](../../../operation-paths.svg#TrochoidalSlot)

**Použití:** drážka širší než nástroj, vybíraná malými smyčkovými průchody, které udržují nízký záběr nástroje. Zvolte ji místo operace Slot u tvrdého materiálu nebo tehdy, když by řez drážky v plné šířce nástroj přetížil.

**Geometrie:** zadává se stejně jako u drážky (operace Slot).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | A / B | (-20, 0) / (20, 0) |
| Geometrie | Šířka drážky | 16 |
| Geometrie | Šířka smyčky | Veškerý prostor (šířka minus nástroj) |
| Výšky | Hloubka řezu | 5 |
| Průchody | Dopředný krok | 1 |
| Průchody | Maximální záběr | 90 deg |
| Průchody | Návrat | Microlift, výška 0.3 (nebo odskok Retract) |
| Průchody | Poloměr vyhlazení | 1 |
| Průchody | Průchod začíná na | Auto (pevné) |
| Posuvové rychlosti | Posuvová rychlost návratu | 2 x řezná posuvová rychlost |

V každé hloubce nástroj vytvoří nájezdový otvor a řeže překrývající se smyčky podél drážky. Návrat Microlift projede zpět po právě vyříznutém oblouku v o něco vyšší souřadnici Z. Řez postupuje v tomto pořadí, takže každá smyčka začíná z místa, kde materiál odebral předchozí řez.

**Nejdelší dopředný krok.** Mezi dvěma smyčkami zůstává na stěně malý hrot a mezera od nájezdového otvoru k první smyčce je ještě širší: u širokého kanálu je širší než jeden poloměr nástroje. Operace odmítne dopředný krok, jehož hroty jsou vyšší než 6.7 % průměru nástroje (0.67 mm u nástroje 10 mm), a uvede nejdelší krok, který vyhoví. Krok o velikosti jednoho poloměru nástroje vyhoví v úzkém kanálu; široký kanál potřebuje kratší krok a ve velmi širokém kanálu žádný dopředný krok nevyhoví - hlášení o odmítnutí uvede větší nástroj nebo operaci Pocket či Adaptive. Výchozí mez záběru 90 stupňů delší krok zkrátí. Poznámka uvede hrot, když se vyplatí obrys pro dokončování.

**Časté důvody odmítnutí:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanál je příliš úzký na to, aby v něm nástroj dělal smyčky - vyřízněte ho jako obyčejnou drážku); "a loop width of ... leaves the channel" (smyčka dané šířky vyjíždí z kanálu); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (dopředný krok ponechá pásy, na které nástroj nedosáhne; pravidlo o hrotech platí jen do uvedené délky kroku pro tento nástroj a kanál; ve velmi širokém kanálu nevyhoví žádný dopředný krok - řez provede větší nástroj nebo operace Pocket či Adaptive); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (mikrozdvih by vedl návrat pracovní posuvovou rychlostí nad rovinou bezpečné vzdálenosti - pro vyšší přeskok použijte návrat s odskokem Retract).

<a id="slot-undercut"></a>

## Vybrání v drážce (Slot Undercut)

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Pohled v řezu na frézu, která sjíždí vně stěny, posouvá se do strany pod stropem a vrací se ven.](../../../operation-paths.svg#SlotUndercut)

**Použití:** ta část drážky, která je dole širší než u ústí: T-drážka, drážka pro pero, rybina, zaoblená drážka s vybráním. Hlava frézy je širší než její krček, takže fréza nemůže sjet do drážky shora. Sjede vně stěny, v hloubce zajede pracovním posuvem do strany do drážky, tam provede všechny průchody, stejnou cestou pracovním posuvem vyjede a teprve potom se zvedne.

**Nástroj:** fréza na T-drážky, fréza na drážky pro pera, rybinová fréza nebo fréza typu lollipop (kulová s krčkem). V knihovně nástrojů je průměr průměrem hlavy, délka břitu je výškou hlavy a průměr a délka stopky patří krčku. Úhel špičky rybinové frézy je úhel mezi její spodní plochou a jejím bokem (60 u rybinové frézy 60 stupňů). Délka břitu u frézy lollipop končí tam, kde krček vychází z koule.

**Geometrie:** zadává se ručně. A a B jsou konce osy drážky. Vyboulení 0 znamená přímou drážku; jakákoli jiná hodnota udělá z osy oblouk z A do B (tangens čtvrtiny jeho úhlu, kladný proti směru hodinových ručiček).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | A / B | (-20, 0) / (20, 0) |
| Geometrie | Vyboulení | 0 (přímá) |
| Geometrie | Šířka vybrání | 20 |
| Geometrie | Délka nájezdu | 15 |
| Geometrie | Šířka drážky pro krček | 0 (nad krčkem nic) |
| Výšky | Bottom Z | dno vybrání (špička frézy) |
| Průchody | Boční krok | 3 |

Šířka vybrání se měří v nejširším místě frézy: na obvodu frézy na T-drážky nebo na drážky pro pera, v rohu špičky rybinové frézy, na rovníku frézy lollipop. První průchod vede po ose. Každá další dvojice průchodů rozšíří vybrání o boční krok.

**Největší boční krok.** Slot Undercut (vybrání v drážce) odmítne boční krok, který mezi dvěma průchody ponechá proužek. Fréza na T-drážky nebo na drážky pro pera obrobí na dně šířku své rovné části: průměr hlavy minus dva rádiusy rohu, takže fréza 10 mm s rádiusem rohu 1 mm dovolí nejvýše 8 mm. Rybinová fréza obrobí úzký konec své hlavy: rybinová fréza 20 mm, 60 stupňů, s hlavou vysokou 5 mm dovolí nejvýše 14.226 mm. Fréza lollipop dovolí nejvýše průměr své koule; koule ponechá na dně hřebínky a poznámka je uvede, když jsou vysoké. Drážka příliš úzká na to, aby vznikl proužek, dovolí libovolný boční krok.

Délka nájezdu je vzdálenost od A zpět po linii drážky k bodu, kde fréza sjíždí dolů a vyjíždí nahoru. Tento bod umístěte mimo polotovar nebo do kapsy, kterou vyřízla dřívější operace.

Nejprve operací Slot vyřízněte drážku pro krček a její šířku zadejte jako šířku drážky pro krček. Rybina nebo drážka pro pero, která je nahoře otevřená, žádnou drážku pro krček nepotřebuje.

**Kontroly, které zablokují postprocesing:** pohyb v ose Z, když materiál stojí v hlavě frézy nebo nad ní ("moves the undercut cutter in Z with material in or over its head" – fréza na vybrání se pohybuje v Z s materiálem v hlavě nebo nad ní); krček nebo držák nástroje v materiálu nad hlavou ("shank/ holder ... collides with the uncut stock" – stopka nebo držák koliduje s neobrobeným polotovarem), což nastane, když drážka pro krček chybí nebo je příliš úzká; hlava nebo krček uvnitř součásti.

**Časté důvody odmítnutí:** "entry slot ... mm is too narrow for the ... mm cutter neck" (nájezdová drážka je pro krček frézy příliš úzká); "undercut width ... mm is narrower than the ... mm cutter head" (šířka vybrání je menší než hlava frézy); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (boční krok ponechá pásy, na které nástroj nedosáhne; uvedena je největší přípustná hodnota pro tento nástroj); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (řez operací Slot Undercut se provádí frézou na T-drážky, na drážky pro pera, rybinovou frézou nebo frézou lollipop).

**Simulace:** zobrazení polotovaru odebírá skutečný tvar hlavy a krčku, takže vybrání je vidět pod svým stropem. Kontrola programu, která probíhá před postprocesingem, čte polotovar shora a polotovar ve vybrání ponechává tak, jak byl; vybrání místo ní posuzují výše uvedené kontroly.

## Trace

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Pohled shora na dráhu po ose sledující vybraný řetězec.](../../../operation-paths.svg#Trace)

**Použití:** vedení středu nástroje přesně po vybraných hranách v dané hloubce: drážky, rýsované čáry, řezání podél řetězce. Nepoužívá se žádný ofset nástroje, takže lze použít jakoukoli frézu nebo kuželový nástroj.

**Výběry:** řetězce hran, otevřené nebo uzavřené. **Nastavení:** Top Z, Bottom Z a Stepdown (hloubka řezu) 5 na kartě Heights, posuvové rychlosti na kartě Feeds. Nemá kartu Passes. **Častý důvod odmítnutí:** "empty trace region" (prázdná oblast obkreslení), když není vybráno nic použitelného.

Chcete-li označit polotovar bez 3D součásti, umístěte na polotovar náčrt a vyberte profil, jednotlivé řetězce nebo vrstvu. Trace a Engrave sledují otevřené i uzavřené řetězce a zachovávají kruhové oblouky. Mezi samostatnými tahy se nástroj zvedá. Verifikace zkontroluje značení vůči polotovaru a může zablokovat postprocesing, pokud řez není bezpečný.

**Do not touch** v **Geometry > Boundary > Boundaries** (hranice) chrání plochy modelu nebo řetězce hran. Zvolte **Pick protected**, dokončete výběr a **Apply**. Trace rozdělí řezné úseky kolem chráněných položek a kontroluje nájezdy, zdvihy a přejezdy rychloposuvem vůči celé sestavě nástroje. **Clearance** (bezpečná vzdálenost) přidává odstup; zcela zablokovaný řez je odmítnut hlášením, které ho jmenuje. Hlášení o odmítnutí jmenuje všechny chráněné položky, se kterými se nástroj setká, nejen první, takže je můžete opravit všechny najednou. Nezařazujte stejnou položku do výběru pro obrábění i do chráněného výběru.

Trace přijímá **Start point** a **Exit point**, zadané v modelových souřadnicích X a Y (stejné řádky jako u operace 2D Contour (obrys)) nebo nastavené přes MCP `edit_operation`. Smyčka nejblíže počátečnímu bodu se trasuje jako první, od místa, kde se s ní bod setkává; smyčka nejblíže bodu výjezdu se trasuje jako poslední a končí tam, kde se s ní bod výjezdu setkává. Výběr bodu pouze posune počáteční body uzavřených smyček a změní pořadí smyček, takže řez je stejný jako bez výběru. Výběr je odmítnut hlášením, které ho jmenuje, když je mimo dosah (dále než 1.5 průměru nástroje od smyčky), když je stejně daleko od dvou míst, když jedna uzavřená smyčka nemůže obsahovat počátek i výjezd, a také u nakloněného Trace nebo u Trace vybraného z náčrtu.

## Engrave

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Pohled shora na gravírovací dráhu sledující osu značení.](../../../operation-paths.svg#Engrave)

**Použití:** stejná jízda po ose jako u Trace, pojmenovaná pro gravírování textu a značek pomocí V-bitu. Engrave zvolte, když jde o značení, Trace, když jde o funkční drážku; dráha je stejná.

**Výběry a nastavení:** jako u Trace.

**Do not touch** na **Geometry > Boundary > Boundaries** (hranice) platí také pro Engrave. Vyberte chráněné plochy modelu nebo řetězce hran a nastavte **Clearance** (bezpečná vzdálenost) jako u Trace. Dráha kolem nich vynechává mezery a udržuje břity, stopku i držák nástroje mimo ně, a to i při nájezdech, zdvizích a spojovacích přejezdech rychloposuvem. Řez, pro který není bezpečný prostor, je odmítnut. Výběr potvrďte volbou **Apply**.

Engrave přijímá **Start point** a **Exit point** z Trace, se stejným dosahem 1.5 průměru nástroje a stejnými odmítnutími: smyčka nejblíže počátečnímu bodu se obrábí jako první, od místa, kde se s ní bod setkává, a řez na smyčce nejblíže bodu výjezdu se provede jako poslední. Výběr bodu spolu s položkami **Do not touch**, u Engrave z tahů náčrtu nebo u nakloněného (3+2) Engrave je odmítnut hlášením, které ho jmenuje, není tiše vypuštěn. Bez výběru se dráha nemění.

<a id="typed-text"></a>

### Psaný text

Chcete-li vygravírovat číslo součásti nebo popisek, napište jej na stránce Engrave. V seznamu **Source** zvolte **New text…**. Pod řádkem Source se otevře formulář: text, výška verzálek, rozestup písmen, souřadnice X a Y na polotovaru a úhel. **Pick on stock** vyplní X a Y z bodu na horní ploše polotovaru. **Engrave this text** umístí text jako profil na horní plochu polotovaru a nastaví jej jako Source této operace, a to v jednom kroku zpět.

Formulář odmítá stejné vstupy jako stránka polotovaru (Stock) a každý z nich jmenuje: prázdný text, znak bez glyfu (také malá písmena), výšku nebo rozestup mimo meze nebo chybějící polotovar. Odmítnutý text zůstane ve formuláři, abyste jej mohli opravit.

Když je jako Source nastaven psaný text, **Update text** změní tento profil v jednom kroku zpět. Nové místo znamená přesunutí profilu; nový text, výška nebo rozestup vytvoří profil znovu pod stejným názvem. Profil je běžný profil polotovaru: je uveden pod **Stock → Profiles** a může jej použít i jiná operace. Aktualizace jej změní pro každou operaci, která jej používá, a tyto operace je nutné znovu vygenerovat. **Close text** formulář zavře; **Edit text** jej znovu otevře. Formulář zná hodnoty textu vytvořeného v této relaci; po opětovném otevření projektu vytvořte nový volbou **New text…**.

## V-Carve

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Pohled shora na špičku V-bitu sledující středovou linii vybraného obrysu.](../../../operation-paths.svg#VCarve)

**Použití:** vyřezávání písmen, log a jiných uzavřených tvarů kuželem V-bitu. Špička sleduje středovou linii každého vybraného obrysu a jde tak hluboko, jak je tvar v daném místě široký, takže se kužel dotýká obou stěn současně. Zvolte jej místo Engrave, když má tvar šířku, a není to jen tah.

Středová linie je **střední osa**: středy kružnic, které se vejdou dovnitř obrysu a dotýkají se jeho stěn. Jejich místní poloměr a vrcholový úhel V-bitu určují hloubku špičky pod Top Z. Například 90-degree V-bit v přímém tahu širokém 2 mm potřebuje hloubku asi 1 mm (dráha ponechává na stěně malý přídavek); v užším tahu špička stoupá směrem k povrchu. **Bottom Z** na kartě **Heights** tuto hloubku omezuje. Je-li Bottom Z jen 0.5 mm pod Top Z, zůstane v tomto tahu neobrobené dno, pokud není zapnuto **Flat clearing** na kartě **Passes**. Vyberte uzavřené obrysy a V-bit; níže uvedená odmítnutí kvůli nástroji a chybějící výšce uvádějí, co je třeba opravit.

**Nástroj:** fréza na srážení hran (V-bit). Úhel její špičky určuje kužel a délka jejího břitu musí pokrýt nejhlubší řez.

**Výběry:** uzavřené obrysy. V-bit vede řez uvnitř nich.

S celým modelem jako zdrojem provádí V-nástroj řez uvnitř obrysu, který má model na Top Z. Použijte k tomu model, který obsahuje jen písmena, přičemž každý otvor písmene (jako v O) je otevřený až ke spodní straně modelu. Součást, která má písmena vyrytá v sobě nebo která má vedle obrysu níže položenou rovnou plochu, je odmítnuta: řez operací Carve by poškodil její hotovou horní plochu. Místo toho vyberte hrany gravírování.

S polotovarem jako zdrojem provádí V-nástroj řez uvnitř obrysu polotovaru. Polotovar, který obsahuje takovou součást, je také odmítnut, pokud řez operací Carve jde dostatečně hluboko, aby součást zasáhl. Totéž platí pro součást se šikmou nebo zaoblenou plochou nad Bottom. Hlášení součást jmenuje. Chcete-li obrobit jen polotovar nad součástí, nastavte Bottom nad součást.

Výběr na polotovaru, například jeho horní plochy, se řídí stejným pravidlem, když vybraná oblast překrývá horní plochu takové součásti, a to i vybrané součásti vedle polotovaru. Hrany gravírování a podklad kolem vystouplých písmen se vyřezávají. Nastavte Bottom na dno gravírování nebo na podklad: hlubší Bottom je odmítnut. V-nástroj musí také sledovat stěny gravírování. Když je stěna plošší než bok V-nástroje nebo když ve vybraném zahloubení stojí strmá plocha, operace V-Carve je odmítnuta a hlášení uvádí hloubku řezu. V-nástroj s větším úhlem může sledovat plošší stěnu. Kde se dvě stěny setkávají v rohu součásti, který směřuje do gravírování, musí být strmější než bok nástroje. Nastavte Top na výšku součásti vedle vybraného obrysu: když je tam součást výš než Top, bok V-nástroje do ní udělá řez a operace V-Carve je odmítnuta.

Síť modelu nebo součásti v polotovaru musí ukazovat, která její strana je vnější. Těleso s ploškami orientovanými oběma směry nebo s otevřenou skořepinou je odmítnuto, protože by v něm mohlo být přehlédnuto gravírování. Otevřenou skořepinu vytvoří mezera v síti širší než 0.005 mm. Odmítnut je také model s uzavřeným dutým prostorem nad Bottom. Opravte síť nebo model znovu exportujte, nebo vyberte hrany gravírování. Totéž platí pro výběr na polotovaru, který překrývá horní plochu takové součásti.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Top Z | horní strana modelu (počáteční hloubka) |
| Výšky | Bottom Z | 2 pod Top Z (maximální hloubka špičky) |
| Výšky | Hloubka řezu | 5 |
| Průchody | Flat clearing | vypnuto |
| Průchody | Boční krok na dně | 0.25 (zobrazí se jen se zapnutým Flat clearing) |

Kde je tvar širší než kužel v maximální hloubce, špička se zastaví na Bottom Z. Flat clearing pak toto dno zarovná řezem s bočním krokem na dně; je-li vypnuto, zůstane v širokých místech materiál, na který kužel nedosáhne.

**Největší boční krok na dně.** Čištění dna odmítne boční krok na dně, který může ponechat žebro v plné hloubce. Mez je polovina šířky řezu kužele v maximální hloubce: 90stupňový V-nástroj v hloubce 2 mm dovolí nejvýše 1.990 mm. Ostrá špička ponechá při každém bočním kroku malé hřebínky; když jsou vysoké, poznámka je uvede.

**Časté důvody odmítnutí:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (řez operací V-Carve se provádí kuželem V-nástroje - je potřeba fréza na srážení hran); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (břit kužele je kratší než maximální hloubka této operace); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (boční krok na dně ponechá pásy, na které nástroj nedosáhne); "V-Carve needs Top of Part Z: set the height" (nastavte výšku Top of Part Z); "this model has a flat floor ... mm under Top beside that outline" (model má vedle tohoto obrysu rovné dno pod Top); "this model closes a hole of that outline under Top" (model uzavírá pod Top díru tohoto obrysu); "the model has a body with facets that are wound both ways" (těleso má plošky orientované oběma směry), "with an open shell" (s otevřenou skořepinou), "with an edge that more than two facets share" (s hranou sdílenou více než dvěma ploškami), "with no volume" (bez objemu) nebo "that is wound inside-out" (orientované naruby) (také uzavřený dutý prostor nad Bottom of Part Z: nastavte Bottom nad něj); "the picked recess has a steep finished face that the V-bit cannot follow" (vybrané zahloubení má strmou hotovou plochu, kterou V-nástroj nedokáže sledovat); "this part stands over Top of Part Z beside the picked area" (tato součást vyčnívá vedle vybrané oblasti nad Top of Part Z).

<a id="2d-chamfer"></a>

## 2D Chamfer (zkosení)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Pohled v řezu na kužel nástroje pro zkosení, který leží podél plochy zkosení.](../../../operation-paths.svg#Chamfer2D)

**Použití:** sražení horní hrany frézou na srážení hran jedním průchodem: kužel nástroje leží na ploše zkosení. Pro zkosení zadané šířky na 2D hranách jej zvolte místo Deburr.

**Výběry:** hrany nebo plochy, jejichž horní hrana dostane zkosení. Je potřeba kuželový nástroj (na zkosení), jehož kužel odpovídá úhlu.

Nenakloněná operace 2D Chamfer (zkosení) na uzavřených smyčkách s nulovým ofsetem špičky přijímá **Start point** a **Exit point**, a to na stránce operace i přes MCP. Řez každou smyčkou se stále provede po celém obvodu v jejím vlastním směru, s nájezdem i výjezdem ve vybraném švu. Když oba vybrané body padnou na různé smyčky, počáteční smyčka se obrábí jako první a smyčka výjezdu jako poslední. Dvě různá místa na jedné smyčce, otevřené nebo smíšené úseky, vstup z náčrtu, nakloněný nástroj a ofset špičky jsou odmítnuty hlášením, které je jmenuje.

U nenakloněného upnutí s polotovarem může operaci bez modelu součásti řídit umístěný profil DXF nebo vybrané uzavřené řetězce z náčrtu. **Auto** vyhodnocuje vnoření uvnitř každého profilu: vnější smyčky jsou hrany nálitků a díry jsou hrany otvorů. **Inside** a **Outside** používají zadanou stranu materiálu. Každý vybraný řetězec musí být uzavřený a na mřížce 0.000001 mm si musí zachovat neprázdnou oblast. Otevřený řetězec nebo řetězec zhroucený na mřížce způsobí odmítnutí celého výběru hlášením, které jej jmenuje, a nezmizí tiše vedle jiného řetězce.

Náčrt nedává svolení k řezu do součásti, která má zůstat zachována. Platí stávající kontroly kužele, dosahu, ofsetu špičky, bezpečné vzdálenosti a postprocesingu. Kruhové řetězce z náčrtu používají prokládání oblouky v XY v mezích tolerance a mohou se postprocesovat jako G2/G3; přímé strany zůstávají lineární. Před generováním jakékoli dráhy se každá vybraná dvojice zkontroluje při všech ofsetech špičky a stranách materiálu. Splývající řetězce, navzájem si odporující vzorkované hranice a vnořené řetězce se společnou hranou jsou odmítnuty hlášením, které jmenuje oba. Volba jiné strany tuto kontrolu neobejde.

Kontrola používá vzorkované obrysy zaokrouhlené na mřížku, ne přesné vztahy mezi původními křivkami. Souvislá hranice, která je někde striktně vně jiné oblasti a jinde uvnitř ní hlouběji než povolená odchylka dvojice, je odmítnuta, i když booleovské čištění ztratí její tenkou oříznutou plochu. Platí také stávající kontroly hloubky průniku a zanoření dovnitř. Neplatná nebo přetékající kontrolovaná aritmetika na mřížce vede k odmítnutí hlášením, které jmenuje příčinu.

Povolená odchylka dvojice je součtem skutečných tětivových chyb obou řetězců, rezerv na aritmetiku umístění a 0.000016 mm na vliv mřížky. Požadovaná tětivová chyba je 0.0001 až 0.0005 mm, ale kvůli stropu 1,024 (tisíc dvacet čtyři) kroků může být skutečná chyba velkého oblouku větší. Při toleranci 0.01 mají stejné kružnice R4 povolenou odchylku asi 0.001012884 mm; stejné kružnice R200 asi 0.001898476 mm. Některá křížení menší než povolená odchylka zůstávají přijata; ne každý překryv je nalezen.

Dotyk a striktní vnoření nejsou přijímány vždy. Zejména:

- Kružnice R4 překrývající se o 0.0001 mm mohou mít oddělené vzorky a lze je postprocesovat.
- Tvar nakreslený uvnitř jiného, který se ho dotýká nebo má od něj nepatrnou mezeru, může být odmítnut, když navzorkování kteréhokoli podporovaného typu křivky na přímé úseky způsobí, že se obrysy zkříží ještě před zaokrouhlením na mřížku. Při toleranci 0.01 mm mají R4 v `(0,0)` a R2 v `(1.19994,1.59992)` nakreslenou mezeru 0.0001 mm, a přesto se jejich vzorkované obrysy kříží a jsou odmítnuty. Není přislíbena žádná největší mezera ani zaručeno, že každá větší mezera projde; velké křivky na stropu 1,024 (tisíc dvacet čtyři) kroků mohou mít větší chyby vzorkování.
- Nepatrné skutečné dotyky přímých hran se mohou zaokrouhlit na splývající hranice na mřížce a být odmítnuty.
- Tvar s rovnými stranami **tak, jak je nakreslen**, se může jiného tvaru dotýkat zevnitř nebo od něj mít kladnou mezeru menší než mřížka a po zaokrouhlení pak částečně vyjít ven. Pokud tentýž souvislý obrys zasahuje dovnitř dále, než je dovolená mez, je odmítnut. Malá nakreslená mezera se může ztratit; neuvádí se přesná největší ztracená mezera ani záruka pro každý dotyk nebo vnořený tvar. Týká se to zaokrouhlení na mřížku, odděleně od vzorkování křivek. Dotyky pouze zvenku a vzorkovaný tvar, který po zaokrouhlení zůstane uvnitř, toto omezení zaokrouhlováním nově neodmítá.

Kontrolní případy mřížky s rovnou stěnou, se šikmou hranou zůstávající uvnitř, s oddělenými a s vnořenými tvary lze vygenerovat i poslat do postprocesoru. Kontrolní případy s obloukem a šikmou stěnou procházejí postprocesorem také při výchozí toleranci spojení i při toleranci spojení 0.00001 mm. Kontrolní případ s vnitřním dotykem kružnic na ose se vygeneruje, ale stávající nález "cross in XY at shared depth" blokuje jeho postprocesing. Vnitřní šikmá hrana mimo mřížku a vnitřní dotyk kružnic ve směru, který není vzorkován, jsou odmítnuty. Jde o konkrétní kontrolní případy, ne o příslib pro každý výkres se stejným obecným popisem. Zkontrolujte odmítnutí s uvedeným názvem i vygenerovaný pohyb; samotné vygenerování nezaručuje, že postprocesing bude povolen.

Při nenulovém ofsetu hrotu je ofsetované vedení, které překrývá sousední vybrané vedení, také odmítnuto s uvedením názvu řetězce; dovolená mez pro vzorkování nezmírňuje stávající kontrolu, kterou provádí bezpečná vzdálenost. Stávající test ofsetových pásem má také omezení dané mřížkou: překryv pásem nebo mezera menší než mřížka se mohou zaokrouhlením ztratit. Pro stěny v X=0 a X=2 a minimální poloměr kužele 1.0000002 mm je ideální překryv pásem 0.0000004 mm pod rozlišením této mřížky. Nová kontrola výběru toto stávající omezení nemění. Nastavení hranice **Boundary** ponechte na výchozích hodnotách: kužel pro zkosení leží na vybrané stěně, takže jeho vedení nelze ofsetovat ani oříznout. Toto stávající odmítnutí platí stejně pro zdroje z modelu i ze skici; vyberte místo toho jiné řetězce.

Přes MCP zadejte profil jako zdroj `add_operation`, nebo pomocí `list_features` a `set_operation_geometry` vyberte ID jeho řetězců nebo vrstev. Strana a směr zůstávají parametry operace. Před postprocesingem vygenerujte a ověřte. Uložení a opětovné otevření zachová vybrané řetězce i dráhu. Kvůli nové složce otisku, která se týká jen operace Chamfer ze skici, jsou dráhy uložené dřívějšími sestaveními z PR zastaralé, takže starou překrývající se dráhu nelze poslat do postprocesoru jen proto, že se její vstupy nezměnily. Vygenerujte ji znovu s novými kontrolami výběru. Operace Chamfer ze skici také do otisku jednou zahrne přesnou geometrii prvků každého použitého výkresu. Nahrazení výkresu jiným pod stejným názvem už nemůže ponechat starou dráhu aktuální jen proto, že se ID jeho řetězců nezměnila. Úprava kterékoli jiné části téhož výkresu může operaci také učinit zastaralou; vygenerujte ji znovu. ID řetězců použitá pro výběr zůstávají stabilní. Otisky operací Chamfer z modelu, Deburr a dalších operací se nemění.

Chcete-li provést zkosení jen části hranové smyčky tělesa modelu, vyberte jeden nebo více otevřených řetězců. Navazující výběry vytvoří jeden úsek. Samostatné řetězce dostanou samostatné úseky. Nástroj do každého úseku najíždí i z něj vyjíždí na straně, kde není materiál. Každý úsek potřebuje stěnu modelu v hloubce zkosení. Když **Top of Part Z** stojí nad vybranou hranou a v hloubce zkosení měřené od této horní úrovně Z dolů se nenajde žádná stěna, úsek místo toho načte stěnu těsně pod vybranou hranou a kužel pracuje od vlastní výšky hrany. Úsek, který nemá stěnu na žádném z těchto dvou míst, je odmítnut: "the selected open chamfer edge has no model wall at the programmed chamfer depth". U otevřených řetězců ponechte nastavení hranice **Boundary**, která tvarují plochu, vypnutá.

**Do not touch** na kartě Geometry chrání plochy modelu nebo řetězce hran před operací 2D Chamfer. Zvolte **Pick protected**, vyberte položky a stiskněte **Apply**. **Clearance** přidává odstup. Ostatní nastavení hranice (Boundary) stále neplatí. Kužel jede po vybrané hraně, takže se kolem položky neposouvá ani neořezává. Každý řez, zanoření a přejezd se kontroluje vůči celému nástroji: kuželu, břitům nad ním, stopce a držáku nástroje. Kužel se posuzuje jako kužel, ne jako válec, který ho obklopuje. Přejezdy rychloposuvem při svislém upnutí stoupají nad chráněnou položku. Vedení, které se i tak přiblíží více, než dovoluje bezpečná vzdálenost, je odmítnuto s uvedením názvu (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) a nic se nepošle do postprocesoru. Chcete-li provést zkosení jen těch hran, které zůstávají mimo, vyberte otevřené řetězce. Plochu samotné hrany se zkosením chránit nelze: kužel ji řeže a odmítnutí ji uvede názvem.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Šířka zkosení | 0.8 |
| Geometrie | Úhel zkosení | 45° |
| Geometrie | Strana | Automaticky |
| Geometrie | Tolerance | 0.01 |

Dno se nenastavuje: vyplývá ze šířky a úhlu. Operace nemá kartu Passes.

**Běžná odmítnutí:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (je potřeba fréza na srážení hran); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (zkosení vyžaduje odpovídající kužel); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (břit kužele je kratší než hloubka, v níž leží tato plocha).

Při uzavřeném průchodu ze zdroje z modelu zapisuje 2D Chamfer oblouky kruhovou interpolací (G2/G3) tam, kde proložení zůstává v toleranci.

## Circular

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Pohled shora na soustředné průchody obrábějící kruhovou kapsu.](../../../operation-paths.svg#Circular)

**Použití:** kruhová kapsa s daným středem a poloměrem, obráběná v prstencích, s rovným nebo klenutým dnem (**Vault - dome floor**). Zvolte ji místo operace Pocket, když je kruh dán rozměrem, ne plochou modelu.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Střed X / střed Y | 0 / 0 |
| Geometrie | Poloměr | 25 |
| Geometrie | Klenba - kupolovité dno | vypnuto |
| Průchody | Boční krok / Přídavek | 3 / 0 |
| Výšky | Hloubka řezu | 5 |
| Náběh / výjezd | Nájezd | Zanoření, poloměr šroubovice 1 |

Plochá operace Circular obrobí všechny prstence jedné úrovně jedním průjezdem v hloubce, s jedním nájezdem na každé úrovni, a to na prvním prstenci podle pořadí **Pass starts at**. Přechod z prstence na další je radiální pohyb posuvovou rychlostí v rovině řezu, jehož bezpečnost je prokázána pravidlem prstenců, takže nástroj u každého prstence nestoupá a znovu nenajíždí. Přechod, u kterého to prokázat nelze, se místo toho provede se zdvihem a poznámka u dráhy uvede důvod. Poloměry prstenců a oblouky jednotlivých prstenců se nemění.

Rovná operace Circular má počáteční bod a bod výjezdu (karta Geometry nebo kliknutí ve výřezu). Každý bod se čte jako polopřímka ze středu kruhu; počítají se jen jeho X a Y. První prstenec pořadí **Pass starts at** začíná na počáteční polopřímce a každý další začíná na protilehlé. Na poslední úrovni udělá poslední prstenec řez po celé otáčce a potom pokračuje ve směru řezu k polopřímce výjezdu. Bod ve středu, mimo kruh, u klenuté operace Circular nebo u nakloněné operace Circular je odmítnut a hlášení to konkrétně uvede. Bez nastaveného bodu se dráha nemění.

Při výjezdu **Perpendicular** opouští poslední prstenec každé úrovně stěnu řeznou posuvovou rychlostí, přímo směrem ke středu kruhu, než se nástroj zdvihne. Prstenec příliš malý pro výjezd nemá místo na odjetí do strany: tam nástroj vyjede posuvovou rychlostí přímo nahoru ze svého vlastního řezu a dráha to uvede. Bez nastaveného výjezdu se dráha nemění.

Zdvižený přechod se vrací dolů pomocí Ramp nebo Helix, podle vaší volby. Kde to není možné, nástroj se místo toho zanoří. Pokud toto zanoření vjede do sloupce, který žádný dřívější řez neuvolnil, dráha vydá varování `EntryStandIn` (počítá každé takové zanoření) a poznámka uvede "plunged into material at the plunge feed" (zanoření do materiálu posuvovou rychlostí pro zanoření). Varování je jen informativní: postprocesing se neblokuje. Nástroj, který neřeže přes střed, takové zanoření nikdy nedostane; jeho zdvižené přechody se vracejí dolů po šroubovici. Střed, který leží mimo mikrometrovou mřížku o zlomek mikrometru, spojuje své prstence v rovině jako každý jiný.

Dno typu **Vault** zachovává pořadí prstenec po prstenci: každý prstenec má vlastní posloupnost hloubek a operace Circular vystoupá svisle do roviny **Clearance** nastavené na **Heights**, tam přejede a najede do dalšího prstence. Například při Top Z 0 a Clearance Z 10 mm probíhá přejezd mezi prstenci klenby v Z 10, i když prstence řežou pod Z 0. "clearance plane below the first cut level" (rovina bezpečné vzdálenosti pod první úrovní řezu) je odmítnuta; před generováním zvyšte Clearance.

**Běžná odmítnutí:** "circle radius must be positive" (poloměr kruhu musí být kladný); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (boční krok nesmí překročit poloměr frézy, jinak může zůstat neobrobené jádro).

## Thread (závit)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Pohled na šroubovicový pohyb nástroje po obvodu vnitřního závitu.](../../../operation-paths.svg#Thread)

**Použití:** frézování vnitřního závitu šroubovicovou závitovou frézou. Zvolte ji místo cyklu závitování závitníkem u velkých závitů, tvrdých materiálů nebo u stroje bez vřetena pro pevné závitování. Stoupání je dáno nástrojem.

**Výběr:** otvory nalezené pomocí **Detect holes**. Nástroj: závitová fréza (nástroj typu závitník, který nese stoupání).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Bottom Z | vlastní dno každého otvoru (lze volitelně přepsat) |
| Průchody | Radiální přísuv na průchod | 0.1 |
| Posuvové rychlosti | Sousledné frézování | zapnuto (pravý závit) |

**Závit pod válcovým zahloubením** se řeže od dna zahloubení dolů, v užším otvoru pod ním. Tři případy jsou odmítnuty s uvedením názvu a s X Y otvoru: otvor, který nevede nepřerušeně dolů až ke dnu závitu ("thread milling cuts only a bore it can see"); závit, který zasahuje do osazení, kde je úzký otvor nad dnem závitu hluboký méně než jedno stoupání; a osazení, které stojí uvnitř velkého průměru závitu, kde by do něj zuby frézy řezaly.

**Průchozí díra** se opatří závitem až ke svému výstupnímu konci. Fréza vyjede za výstupní konec o hodnotu **Break-through** (karta Heights). Výchozí je jedna rozteč, nebo čtvrtina stoupání u závitu s více než 4 chody, protože nájezdový oblouk vystoupá o čtvrtinu stoupání, než závit začne. Pokud zadáte kratší přesah než toto stoupnutí, operace má poznámku, která uvádí, jaká část díry u výstupního konce nemá závit. Fréza potřebuje pod součástí tolik volného místa.

**Běžná odmítnutí:** "thread milling needs at least one hole" (frézování závitu vyžaduje alespoň jeden otvor); "a thread mill needs a positive pitch to time its helix against" (závitová fréza vyžaduje kladné stoupání pro časování šroubovice); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (přísuv musí ležet mezi nulou a hloubkou závitu pro toto stoupání); "the thread at (...) reaches into the step ..." (závit zasahuje do osazení); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (osazení nad závitem stojí uvnitř velkého průměru závitu).

## Drill (vrtání)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Boční pohled na osový vrtací zdvih a odskok.](../../../operation-paths.svg#Drill)

**Použití:** vrtání, navrtávání, závitování a vyvrtávání pevnými cykly. **Detect holes** naplní seznam otvorů z modelu; nová operace Vrtání začíná prázdná a odmítá generovat, dokud nemá otvory.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Rovina R (zde začíná posuvová rychlost) (`top_z` v MCP) | horní plocha modelu + 2 mm |
| Výšky | Bottom Z | vlastní dno každého otvoru; pro zadání vlastního použijte **Override the hole floors** |
| Průchody | Cyklus | Auto: rozhoduje nástroj (závitník řeže závit, vyvrtávací tyč vyvrtává otvor, vrták volí podle hloubky v materiálu vzhledem ke svému průměru); nebo Spot, Drill, Peck, Tap (rigid), Bore, Back bore, Tap (floating holder), Ream, Fine bore, Deep peck (full retract), Tap (rigid, chip break) |
| Průchody | Hloubka kroku přerušovaného vrtání | Auto (podle cyklu) |
| Průchody | Prodleva na dně | 0 s |

Nástroje: vrták, závitník nebo vyvrtávací tyč.

V MCP (`add_operation`, `edit_operation` a `list_operation_types`) je `top_z` rovina R vrtacích cyklů: výška, ve které končí pohyb rychloposuvem a začíná pohyb posuvovou rychlostí, nikoli ústí díry. U nové operace Drill je výchozí hodnota `top_z` 2 mm nad horní plochou modelu, aby nástroj najížděl s odstupem od plochy a závitník měl dráhu pro rozběh před vstupem do díry. Pokud nastavíte rovinu R na horní okraj díry, CamCraft operaci přesto vygeneruje a zpracuje postprocesorem a přidá poznámku (`R plane on hole top:`) s upozorněním, že chybí mezera pro najetí i dráha pro rozběh závitníku.

Auto měří hloubku každé díry od jejího ústí, nikoli od roviny R. Prázdný prostor mezi rovinou R a dírou se nezapočítává. Vrták použije do hloubky jednoho průměru v materiálu cyklus Drill (`G81`), do čtyř průměrů přerušované vrtání s lámáním třísky (`G73`) a při větší hloubce přerušované vrtání s plným odskokem (`G83`). Volbou **Deep peck (full retract)** získáte `G83` u jakékoli díry, například v mazlavém materiálu, ve kterém se hromadí třísky.

Volbu **Tap (rigid, chip break)** (`chip_break_tap` v MCP) použijte pro závitník, který musí v hluboké díře nebo v materiálu s dlouhou třískou lámat třísku. Závitník provede řez o jednu hodnotu **Peck depth**, vycouvá ze závitu a řeže dál. To je bezpečné pouze na řídicím systému, který při couvání závitníku udržuje synchronizaci vřetena a posuvové rychlosti. Proto se tato volba nikdy nepoužije automaticky a vyžaduje zadanou hloubku kroku přerušovaného vrtání: hodnota Auto je odmítnuta a hlášení ji jmenuje. Zapisuje ji pouze postprocesor Fanuc, a to jako `Q` v `G84` po `M29 S`, a pouze se zapnutou volbou **Rigid tap M29 before G84**. Každý jiný postprocesor operaci odmítne, v hlášení ji jmenuje a nezapíše žádný soubor. O tom, jak daleko každé vycouvání sahá, rozhoduje řídicí systém (krátká vzdálenost, nebo až k rovině R; parametr Fanuc 5200 bit 5). Dráha nástroje a simulace zobrazují každé vycouvání až k rovině R, což je delší z obou možností.

Vrtání odmítne nekonečnou nebo neplatnou výšku přeskoku, dno, krok přerušovaného vrtání nebo vypočtené dno a v hlášení danou hodnotu jmenuje, a to ještě před naplánováním kroků. Operace Cross Drill navíc kontroluje vůči poloměru polotovaru každý rychloposuv, po kterém následuje pohyb posuvovou rychlostí, a odmítne rychloposuv, který protíná vřeteno nebo umístí břit vrtáku dovnitř poloměru polotovaru.

Příčné díry se obrábějí poháněnými nástroji: vyžadují soustruh nebo soustružnicko-frézovací centrum s revolverovou hlavou. Na frézce, plazmě, vodním paprsku, laseru, drátové nebo hloubicí elektroerozivní řezačce **Generate** operaci Cross Drill odmítne a v hlášení ji jmenuje ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (příčné díry vyžadují poháněné nástroje - nasazený stroj nemá revolverovou hlavu)). **Detect holes** na frézce radiální díru přeskočí a uvede, kde je a co udělat: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (radiální díra byla přeskočena: stroj je frézka bez revolverové hlavy - vyvrtejte ji vrtákem v upnutí, ve kterém je díra přivrácena k nástroji).

Operace Cross Drill může použít model se sníženou přesností, pokud chyba jeho sítě ponechává kladnou ověřovací toleranci. CamCraft tuto chybu zohlední tím, že zvětší požadovaný odstup, nájezd, dosah a bezpečnou vzdálenost držáku nástroje. Zpřísní také kontroly součásti a radiálních rychloposuvů. Pokud chyba vyčerpá celou toleranci, importujte model znovu s vyšším limitem kroků.

Cyklus **Bore** (rozepsané vyvrtávání otvoru: dovnitř posuvovou rychlostí, ven rychloposuvem) vyžaduje před odskokem zastavení vřetena. Heidenhain, TinyG a Carvera to neumějí, proto jej odmítnou, s prodlevou i bez ní: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". Běžné vrtání zůstává v těchto postprocesorech dostupné. Zvolte jiný postprocesor nebo jiný cyklus.

Detekce děr nespojuje souosé díry v samostatných deskách. Dva otvory, které leží v jedné ose přes uzavřenou dutinu (stěna širší než stěny po obou jejích stranách, takže k ní žádný přímý nástroj nedosáhne z žádného konce), jsou dvě díry, každá slepá u dutiny, a nikoli jedna odstupňovaná průchozí díra přes prázdný prostor.

U operací Drill, Bore a Thread má každá skupina bodu nájezdu (Start point) a bodu výjezdu (Exit point) tlačítko **Pick**: kliknutí na díru zapíše střed této díry. Kliknutí mimo díru nezapíše nic a stavový řádek to oznámí. Operace Drill, která řeže závit (**Tap (rigid)**, **Tap (floating holder)** nebo Auto se závitníkem), odmítne díru, kterou předtím nic neotevřelo. CamCraft čte surový polotovar uvnitř kružnice malého průměru závitu od horní plochy až po nejnižší bod závitníku a tam, kde surový polotovar překáží, také polotovar, který po sobě zanechají dřívější operace upnutí. Díra, která je stále uzavřená, je odmítnuta a hlášení ji jmenuje spolu s její polohou, výškou, v níž něco překáží, a malým průměrem závitu, který je třeba vyvrtat: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (před závitování přidejte vrtací operaci alespoň na malý průměr závitu, hlubší než závitník). Pokud předtím neproběhne žádný řez nebo předchozí program nelze přečíst, díra se nepovažuje za otevřenou. Upnutí bez polotovaru se nikdy nepovažuje za prázdný prostor, takže díru v něm může otevřít pouze předchozí program. Přesunutím operace Drill za závitování se operace závitování označí jako neaktuální.

Operace Drill, Bore a Thread už nehlásí podříznutí při každém pohybu, když má slepá díra tenké dno nad níže ležícím otvorem a nástroj se do díry vejde. Tenké dno už nezpůsobuje, že se otvor pod ním jeví jako stěna díry. Stěna, která zasahuje do díry, například ploška otvoru tvaru D, nebo díra v modelu užší než deklarovaná, nadále blokuje postprocesing.

**Časté důvody odmítnutí:** "no holes to drill" (žádné díry k vrtání); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (hrot narazí na ocel za ústím díry dříve, než dosáhne požadované hloubky - přizpůsobte hloubku a rozměr modelu); "tap leaves no thread core" (závitník neponechá žádné jádro závitu); závitování do díry, která není předem vyvrtaná.

## Bore (vyvrtávání otvoru)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Zobrazení kruhové interpolace uvnitř díry.](../../../operation-paths.svg#Bore)

**Použití:** vybrání a dokončování díry stopkovou frézou menší, než je díra. Strategie **Rings** obrábí široké díry v soustředných kruzích, úroveň po úrovni: na každé úrovni se nástroj zanoří ve středu, radiální pohyby otevřou každé mezikruží a poslední kruh dokončí stěnu. Strategie **Helical** provede řez válcového zahloubení nebo díry o průměru až dvojnásobku průměru nástroje bez zanoření (viz níže). Operaci Bore zvolte místo vyvrtávacího cyklu operace Drill, pokud nemáte vyvrtávací tyč správné velikosti.

**Výběr:** díry nalezené pomocí **Detect holes**.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Hloubka řezu (u Helical stoupání šroubovice) | 5 |
| Výšky | Bottom Z | vlastní dno každé díry |
| Průchody | Strategie | Rings (úroveň po úrovni) |
| Průchody | Vyjiskřovací průchod (pouze Helical) | vypnuto |
| Průchody | Začátek průchodu (pouze Rings) | Automaticky |
| Průchody | Přídavek k ponechání | 0 |
| Průchody | Tolerance | 0.01 |

**Pass starts at** určuje pořadí kruhů na každé úrovni. **Auto** vede řez od středu ven a končí na stěně. Díra nemá vnitřní stěnu, takže **Inside** znamená stejné pořadí. **Outside** provede nejprve řez kruhu u stěny a poté postupuje dovnitř ke středu. Každá úroveň i tak začíná zanořením ve středu.

**Časté důvody odmítnutí:** "boring needs at least one hole" (vyvrtávání vyžaduje alespoň jednu díru); "clearance plane below a hole entry" (rovina bezpečné vzdálenosti leží pod vstupem do díry).

U slepé díry vychází rozteč kruhů z dosahu frézy na dně, takže toroidní fréza nezanechá na vnitřní části dna hřebínek. U malých děr zůstane jediný kruh, pokud se jeho pásy na dně stýkají. Plán, který by vyžadoval více než 4,096 (čtyři tisíce devadesát šest) kruhů, je odmítnut před generováním; zkontrolujte rozměry díry a nástroje.

Stránka Bore obsahuje skupinu **Entry**: zanoření (výchozí), **Ramp** nebo **Helix**. Úhly nájezdové rampy a šroubovice omezují každé klesání. Nájezd po rampě nebo po šroubovici funguje i v díře jen o 0.025 mm širší než nástroj. Nájezd Arc je odmítnut a hlášení ho jmenuje.

Nájezd **Ramp** operace Bore vede cik-cak podél prvního radiálního pohybu. Nezadaný úhel nájezdu znamená 3 stupně. Samostatný úhel propojení ho neudělá strmějším. Pokud je tento pohyb příliš krátký, dráha uvádí, že nájezd nahrazuje zanořením, pro které platí posuvová rychlost zanoření; v poznámkách k nájezdu je uvedeno také zpětné klesání ke kruhu.

### Strategie Helical

Na kartě Passes nastavte **Strategy** na **Helical**. U každé díry se nástroj přesune nad díru ve výšce bezpečné vzdálenosti a sjede do výšky zanoření nad materiálem. Poté provede jeden souvislý řez po šroubovici, při kterém je břit frézy na hotové stěně, odtud až na dno díry. Na dně projede jeden celý rovinný kruh, aby odstranil stupeň po rampě. Potom odjede od stěny do středu a provede odskok. **Spring pass** přidá druhý kruh na dně bez další hloubky. U průchozí díry pokračuje šroubovice pod dno o hodnotu přesahu pro provrtání.

Karta Heights označuje hloubku řezu jako **Helix pitch**: je to pokles na každou otáčku šroubovice. **Climb milling** na kartě Feeds určuje směr (sousledné frézování je proti směru hodinových ručiček, G3). Šroubovice používá posuvovou rychlost rampy z karty Lead-in, pokud ji nastavíte, jinak řeznou posuvovou rychlost. Když je na kartě Lead-in zapnut limit **Engagement**, posuvová rychlost šroubovice a posuvová rychlost prvního kruhu na dně se přizpůsobí tomuto limitu a poznámky k dráze to uvedou. Pružný průchod si ponechá řeznou posuvovou rychlost. Propojení úrovní z karty Lead-in se neuplatní, protože šroubovice nemá žádné úrovně.

Jedna šroubovice vyčistí dno jen tehdy, když vnitřní hrana frézy dosáhne do středu. U stopkové frézy s rovným čelem je největší díra dvojnásobkem průměru nástroje (plus dvojnásobek přídavku): řez stopkovou frézou Ø6 zvládne díry až do Ø12. **Detect holes** širší díru přeskočí a uvede ji. Pro takovou díru použijte strategii Rings nebo větší nástroj.

Fréza, která neřeže přes střed, má u své osy neřezající jádro (čtvrtina jejího průměru, stejné pravidlo jako u zanoření). Řez šroubovice zasáhne osu díry jen tehdy, když kruh na stěně zůstane od této osy vzdálen alespoň o tuto hodnotu, takže nejmenší díra pro takovou frézu je její průměr plus polovina jejího průměru (plus dvojnásobek přídavku): Ø9 se stopkovou frézou Ø6. Nástroj řezající přes střed takové omezení nemá.

**Pass starts at** se u strategie Helical neuplatní, protože jedna šroubovice na díru nemá žádné pořadí kroužků. Ponechte hodnotu **Auto**.

Příklad: zahloubení pro M6, Ø11 x 7 do hloubky, se stopkovou frézou Ø6 s rovným čelem a stoupáním šroubovice 1 mm. Nástroj začne šroubovici 2 mm nad materiálem (výchozí výška zanoření) a provede devět otáček ke dnu. Potom provede řez jednoho kruhu na dně.

**Odmítnutí u strategie Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (díra je pro jednu šroubovici s touto frézou příliš široká: šroubovice nechá na dně jádro); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (šroubovice klesá příliš strmě: nastavte hloubku řezu, tedy stoupání šroubovice, na uvedenou nebo menší hodnotu) (hodnota je zaokrouhlena dolů, takže ji můžete zadat tak, jak je zobrazena). Šroubovice strmější než 15 stupňů se blíží zanoření. Vzniká v díře jen o málo širší než nástroj. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (díra je příliš malá pro šroubovici s frézou, která neřeže přes střed); "Pass starts at ... is not available with the Helical strategy" (toto nastavení není u strategie Helical k dispozici).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
