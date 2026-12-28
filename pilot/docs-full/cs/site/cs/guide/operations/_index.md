+++
title = "Operace"
description = "Druhy operací, jejich karty nastavení a generování drah nástroje."
sort_by = "weight"
weight = 3
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Operace je jeden obráběcí krok: nástroj, oblast řezu a způsob řezu. Pás karet zobrazuje skupiny operací, které načtený stroj dokáže provést, takže dokument pro frézku nemá žádné operace soustružení a dokument pro soustruh žádné 3D frézování. Soustružnicko-frézovací stroj (soustruh s poháněnými nástroji) zobrazuje obojí.

## Druhy operací

| Skupina | Operace |
|---|---|
| 2D frézování | Čelní frézování, Obrys, Kapsa, Drážka, Trochoidální drážka, Vybrání drážky, Obkreslení, Adaptivní, Ofset, Gravírování, V-Carve, Zkosení, Kruhové, Závit |
| 3D frézování | 3D Pocket (kapsa), 3D Finish (dokončování), Deburr (odjehlení) |
| Vrtání | Vrtání, Vyvrtávání, Dotyková sonda |
| Víceosové obrábění | 5-Axis Contour (obrys), 5-Axis Parallel (paralelní), Swarf, Adv. Swarf (pokročilý Swarf), Rotary Contour (obrys s rotační osou), Rotary Parallel (paralelní s rotační osou), Rotary Offset (ofset s rotační osou), Rotary Flow (Flow s rotační osou), Rotary Guided (vedené s rotační osou), Multi-Axis Rough (víceosové hrubování), 5-Axis Flow, Multi-Axis Contour (víceosý obrys), Multi-Axis Deburr (víceosé odjehlení) |
| Soustružení | Facing (čelní soustružení), Profile Rough (hrubování profilu), Profile Finish (dokončování profilu), Groove Rough (hrubování drážky), Groove Finish (dokončování drážky), Part (upíchnutí), Threading (řezání závitu), Chamfer (zkosení), Taper (kužel), Multi-Pass (víceprůchodové), Form (tvarové), Bore (vyvrtávání) |
| Plazma | Plazmový profil, Důlčíkování |
| Drátová EDM | Wire Contour (drátový obrys) |
| Hloubicí EDM | Hloubení, Boční hloubení |
| Vodní paprsek | Waterjet Profile (profil vodním paprskem) |
| Laser | Laser Profile (laserový profil) |

Každý druh 3D frézování má vlastní oddíl s nastavením, výchozími hodnotami a běžnými důvody odmítnutí v části [Operace 3D frézování](@/guide/operations/operations-3d.md).

Některé druhy nabízejí několik strategií. 3D druhy zahrnují adaptivní hrubování po jednotlivých úrovních a dokončování po vrstevnicích (waterline), paralelní, s konstantní výškou hřebínku (scallop), radiální, spirálové, morph, flow, tužkové (pencil) a strmých/mělkých oblastí. Operace Vrtání zahrnuje cykly navrtání, vrtání, přerušovaného vrtání, hlubokého vrtání, řezání závitu závitníkem a vyvrtávání otvoru a **Detect holes** za vás najde díry v modelu. Operace frézování lze také indexovat (3+2) do nakloněné roviny na stroji, který umí naklápět.

Každý druh 2D frézování a obrábění děr má vlastní oddíl s nastavením, výchozími hodnotami a běžnými důvody odmítnutí v části [Operace 2D frézování](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Karty nastavení

Stránka operace seskupuje její nastavení na kartách. Každý druh zobrazuje jen ty karty, pro které má nastavení. Výjimkou je 2D Contour (obrys): jeho stránka je jeden sloupec sbalitelných skupin se stavovým pruhem nahoře (viz [2D Contour (obrys)](@/guide/operations/operations-2d.md#2d-contour)).

Karty jsou tyto:

- **Geometry:** nástroj a předmět řezu. Ve výřezu vyberte plochy, hrany nebo smyčky a potom u druhů, které mají oblast, nastavte omezení oblasti, ofset, prodloužení a přídavné nebo otevřené hranice. Když je **Source** nastaveno na Selection, tlačítko **Align WCS (3-2-1)** se zobrazí jen u druhů, které přijímají výběr základen (rovinná plocha, řetězec přímých hran a vrchol nebo díra). Rotary Flow (Flow s rotační osou), Rotary Guided (vedené s rotační osou), Multi-Axis Contour (víceosové obrábění: obrys), Wire Contour (drátový obrys), Sinker Burn (hloubení) a Sinker Side Burn (boční hloubení) takový výběr nepřijímají, takže žádné tlačítko nezobrazují.
- **Heights:** výšky bezpečné vzdálenosti, odskoku, horní a dolní a to, odkud se každá z nich měří.
- **Passes:** boční krok, hloubka řezu, přídavek a vlastní nastavení strategie daného druhu.
- **Lead in / Lead out:** jak nástroj vstupuje do řezu, přesouvá se mezi úrovněmi a řez opouští, a také přejezdy mezi řezy.
- **Feeds:** otáčky vřetena a posuvové rychlosti.
- **Machine:** jen u několika druhů, které ovládají vlastní funkci stroje.

Úpravy na stránce se neuplatní, dokud nekliknete na **Apply** nebo {{ <icon name="act-generate" /> }} **Generate**. Uplatní je také **Close** a přechod na jinou stránku; **Discard edits** v nabídce dalších možností stránky je zahodí. Uplatněné úpravy lze vrátit zpět pomocí Ctrl+Z (Cmd+Z v macOS).

Každý druh soustružení má vlastní oddíl s nastavením, výchozími hodnotami a běžnými důvody odmítnutí v části [Operace soustružení](@/guide/operations/operations-turning.md).

## Co se vybere kliknutím

Tlačítka **Pick** mají v nečinnosti slabý odstín barvy výběru. Aktivované tlačítko má plnou barvu výběru a obrys. Tím je označen aktivní cíl výběru. Najetím myší na vybranou plochu, hranu nebo roh ve výřezu zvýrazníte příslušný řádek na kartě Geometry.

Každá stránka, která přijímá výběr z výřezu (geometrie operace, hranice, ustavení upnutí, vazby upínacího přípravku, počátek obrobku), se řídí stejným pravidlem:

- **Plocha znamená celou plochu.** Kliknutí kamkoli na rovinnou plochu nebo na hladkou zakřivenou stěnu vybere ji celou, nikdy jen jeden z trojúhelníků, kterými je model vykreslen.
- **Kliknutí vybere jednu plochu, dvojklik vybere tečné plochy.** Obyčejné kliknutí vybere jednu plochu pod kurzorem. Dvojklik přidá plochy, které na ni navazují bez ostrého zlomu (zaoblení a stěny, které spojuje), a to ve stejném kroku zpět jako první kliknutí. Říká to i nápověda režimu Face: "Click: one face · Double-click: tangent faces" (kliknutí: jedna plocha, dvojklik: tečné plochy). Výběr obdélníkem vezme jednu položku za každou rovinnou nebo zakřivenou plochu. **Do not touch** se řídí stejným pravidlem: kliknutí chrání jednu plochu a dvojklik chrání pás tečných ploch.
- **Hrana je skutečná hrana modelu:** místo, kde se dvě plochy stýkají v ostrém zlomu, nebo otevřený okraj plošného tělesa. Čáry mezi trojúhelníky uvnitř plochy nebo po obvodu hladké stěny nelze nikdy vybrat.
- **Bod je roh**, ve kterém se stýkají hrany modelu, nebo konec otevřené hrany. Vrchol uvnitř plochy nebo na oblé hraně bodem není.
- **Jen to, co vidíte.** Kliknutí vybere povrch vpředu a hranu nebo roh jen tehdy, když jsou tam vidět. Nic, co je za součástí, se skrz ni nevybere; abyste se k tomu dostali, otočte pohled.
- **Jen to, co stránka požaduje.** V blízkosti prvku má roh přednost před hranou a hrana před plochou, ale jen mezi těmi druhy, které stránka přijímá: rovina se vybírá plochou, takže se nikdy nepřichytí k hraně.

Když pod kurzorem není žádná hrana, režim Edge vybere plochu mezi hranami; Alt+click (Option+click v systému macOS) vybere jeden úsek hrany místo celého řetězce. Stejné pravidlo platí pro výběry, které agent AI provádí přes MCP pomocí ID prvku: ID, které by nebylo možné vybrat kliknutím, je odmítnuto a hlášení ho jmenuje.

## Pořadí

Operace se postprocesují v pořadí, v jakém je uvádí prohlížeč. Které pořadí zvolit a proč, popisuje [Pořadí operací](@/guide/check-and-post/order-of-operations.md).

## Receptury řezu

Receptura řezu uchovává nastavení operace, jejíž řez se povedl, abyste je mohli znovu použít na jiné geometrii. Obsahuje druh operace, její nástroj, všechny parametry (hloubky, hloubku řezu, posuvové rychlosti, můstky, nájezdy a výjezdy, rampy) a platný materiál obrobku. Receptury se ukládají do vaší vlastní knihovny receptur, ne do dokumentu.

- **Uložení:** klikněte pravým tlačítkem na operaci v prohlížeči a zvolte **Save as Cut Recipe**. Zadejte **Recipe name** a klikněte na **Save**. Pokud už název v knihovně je, program se před nahrazením dané receptury řezu zeptá.
- **Použití:** klikněte pravým tlačítkem na řádek **Operations** a zvolte **Apply Cut Recipe…**. Vyberte recepturu řezu a potom klikněte na **Apply to Current Pick**, čímž operaci přidáte na model nebo geometrii, které jste vybrali před otevřením seznamu, nebo na **Apply to Stock** (použít na polotovar). Nová operace je jeden krok zpět a nevygeneruje se, dokud ji nevygenerujete.

Receptura je odmítnuta a hlášení ji jmenuje, když její nástroj už v dokumentu není nebo když její materiál není platným materiálem; platí pro ni také všechny kontroly nové operace. Přes MCP dělají totéž `save_cut_recipe`, `list_cut_recipes` a `apply_cut_recipe`. V otevřeném okně čeká příkaz agenta `save_cut_recipe`, `rename_cut_recipe` nebo `delete_cut_recipe`, dokud nepovolíte zápis souboru.

Tato receptura není totéž co řezné údaje nástroje pro vodní paprsek nebo laser (pro daný materiál a tloušťku) na stránce [Stroje](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generování

{{ <icon name="act-generate" /> }} **Generate** vypočítá dráhu nástroje a zkontroluje ji. Operace může být v jednom ze tří stavů (ukazuje ho její ikona v prohlížeči):

- {{ <icon name="badge-never" /> }} **Never generated:** dráha nástroje ještě nikdy nebyla vygenerována.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** něco, na čem operace závisí (model, polotovar, nástroj, posunutí počátku nebo její vlastní nastavení), se od vygenerování změnilo. Vygenerujte ji znovu.
- {{ <icon name="badge-ok" /> }} **Up to date:** dráha nástroje uložená v mezipaměti odpovídá svým vstupům.

V desktopové aplikaci se dráha nástroje generuje na pozadí. Během generování ukazuje karta nahoře uprostřed zobrazovacího okna **Generování** s názvem operace, "(2 of 5)", když na řadu čekají další operace, počet sekund od spuštění, ukazatel průběhu a tlačítko **Cancel generation**. Karta zmizí, když je dráha nástroje hotová, když je generování odmítnuto (důvod zůstane na kartě **Issues**) nebo když ho zrušíte. Cancel ponechá starou dráhu nástroje a vyřadí čekající operace.

Okno se mezitím dá dál používat: můžete otáčet pohled, vybírat a upravovat. Pokud operaci během generování upravíte, vrátíte zpět nebo smažete, její výsledek se zahodí a hlášení vás požádá, abyste ji vygenerovali znovu, takže starý výsledek nikdy nepřepíše novější nastavení. **Regenerate all stale** používá stejný proces na pozadí a stejnou kartu průběhu. Celá dávka se uloží jako jeden krok, který lze vrátit zpět. **Cancel generation** zastaví dávku, aniž by nahradil staré dráhy nástroje. Jednotlivé Generate, které mezitím spustíte, počká, dokud dávka neskončí.

Když CamCraft nedokáže pro některou část operace {{ <icon name="badge-warning" /> }} vypočítat bezpečnou dráhu, nepředá vám neúplnou ani odhadnutou: generování se zastaví s hlášením, které uvádí nastavení nebo geometrii, jež jsou příčinou. Pohyby, které kontroly označí jako nebezpečné, jsou vyznačeny v zobrazovacím okně a na hlášení, které uvádí místo, lze kliknout, aby se na něj zaměřil pohled.

### Stav Failed, průběh a Cancel

Odmítnuté generování dává čtvrtý stav, **Failed**: operace uloží důvod a místo, zobrazuje důvod tam, kde zobrazuje stav operace, a nikdy se nepostprocesuje. Co tento stav odstraní, popisuje [Jak číst odmítnutí](@/guide/reference/refusals.md).

Zatímco úloha běží, stránka operace a karta průběhu ukazují, jak daleko je. 3D operace ukazuje procenta, nebo "step 7", když se počítají jen kroky. 2D operace neukazuje procenta: karta v horní části pohledu ukazuje operaci, počet sekund od spuštění a prázdný ukazatel a stavový řádek na stránce operace uvádí jen "Generating". Ukazatel se plní a procenta se zobrazují jen tehdy, když generátor zná celkový rozsah. Procenta se nikdy nevracejí zpět a 100 % ukazují až ve chvíli, kdy je dráha nástroje hotová.

**Cancel generation** v překryvné vrstvě zastaví proces na pozadí při jeho nejbližší kontrole. Zrušená úloha nezapíše žádnou dráhu nástroje ani záznam v historii, takže operace, která nikdy nebyla vygenerována, zůstane nevygenerovaná a stará dráha nástroje si ponechá svůj stav, aktuální, nebo zastaralá. Cancel také smaže úlohy čekající ve frontě a kolo Regenerate All. 2D generátor se zastaví jen při svých dvou kontrolách: zrušení po druhé z nich zahodí výsledek, ale výpočet může doběhnout na pozadí. Otevřené problémy operace, včetně neúspěšné, se zobrazují také na [kartě Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Kontrola

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }}, když jsou skryté) zobrazí najednou všechny dráhy nástroje uložené v mezipaměti.
- {{ <icon name="act-simulate" /> }} **Simulate** přehraje program na polotovaru. Karta přehrávání v dolní části pohledu obsahuje tlačítka zpět, přehrát nebo pozastavit a vpřed, časovou osu s jedním pojmenovaným úsekem pro každou operaci, čas, rychlost a **Stop**, které ukončí simulaci. Ukazatel přehrávání posunete kliknutím nebo tažením na časové ose; kliknutím na název operace přejdete na její začátek. Podržíte-li myš nad úsekem operace na časové ose, zobrazí se její název, čas, začátek a konec. Časy všech operací dávají dohromady celkový čas. Časová osa nezapočítává výměny nástroje, pauzy ani změny upnutí. Jde o časy simulace: používají rychlosti stroje a rychloposuv k operaci se počítá do této operace. Liší se od odhadů v seznamu nástrojů, na stránce operace, v seřizovacím listu a v MCP, které počítají vlastní dráhu každé operace s rychloposuvem 100 mm/s a za každou výměnu nástroje přičítají 20 s. V okně, které je pro kartu příliš nízké, zůstanou Pause a Stop v malém proužku vpravo dole v pohledu. **Next op** (Page Down) a **Previous op** (Page Up) pozastaví přehrávání na začátku operace s polotovarem tak, jak ho zanechaly předchozí operace. Textový údaj uvádí operaci a nástroj, který řeže, s jeho číslem T. Tenká značka na časové ose ukazuje každou výměnu nástroje a bublinová nápověda každého úseku uvádí číslo T jeho operace. Když je okno pro ovládací prvky přehrávání příliš nízké, malý proužek vpravo dole v pohledu ponechá **Pause** (nebo **Play**) a **Stop**, takže přehrávání můžete vždy zastavit.
- {{ <icon name="tree-stock" /> }} **Deviate** porovná obrobený polotovar s modelem a barevně označí, kde zůstal materiál nebo kde program řezal do součásti. **Frame rest** a **Frame gouge** přesunou pohled na nejhorší místo pro každý z těchto dvou případů.

Druhy operací pro víceosové obrábění, Probe, Plasma Profile, Waterjet Profile, Laser Profile a druhy EDM (Wire Contour, Sinker Burn, Sinker Side Burn) mají každý vlastní referenční stránku s nastavením, výchozími hodnotami a běžnými odmítnutími: [Operace pro víceosové obrábění](@/guide/multi-axis/operations-multiaxis.md), [Měření dotykovou sondou](@/guide/operations/operations-probing.md), [Řezání plazmou](@/guide/operations/operations-plasma.md), [Řezání vodním paprskem](@/guide/operations/operations-waterjet.md), [Řezání laserem](@/guide/operations/operations-laser.md) a [Drátové a hloubicí elektroerozivní obrábění](@/guide/operations/operations-edm.md).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
