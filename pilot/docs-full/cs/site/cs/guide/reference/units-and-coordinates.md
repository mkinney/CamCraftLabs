+++
title = "Jednotky a souřadnice"
description = "V jakých jednotkách je které číslo a od kterého souřadného systému se měří která souřadnice."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Většina chyb v jednotkách a souřadnicích vzniká z předpokladu, že dvě čísla mají společnou jednotku nebo počátek, i když tomu tak není. Tato stránka uvádí pro každý druh čísla v CamCraft, v čem a odkud se měří.

## Jednotky dokumentu a jednotky programu

Uvnitř CamCraft jsou všechny délky vždy v milimetrech. **Jednotky dokumentu** (milimetry nebo palce, volí se nastavením **Units** na stránce Setup > Stock) jsou jen způsob zobrazení: mění, jak se zobrazují a zadávají délky a posuvové rychlosti a jak je uvádějí hlášení. Hodnota zadaná v palcích se při zadání převede na milimetry a uložená geometrie ani parametry se po přepnutí zobrazení zpět nezmění.

**Jednotky programu** jsou ty, které zapisuje postprocesor, a jsou to jednotky dokumentu: každému postprocesoru se předává tato volba, nikdy volba ze souboru stroje.

- Většina postprocesorů zapisuje programy v milimetrech nebo v palcích. Nastavte dokument na palce a vygenerujte program v palcích.
- Postprocesory Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM a Sodick LN2W zapisují pouze milimetry a palcový dokument odmítnou s uvedením jeho názvu.
- Volba koncových jednotek na stránce **Post** ("Program's unit" (jednotky programu), "Inch (G20)", "mm (G21)") pouze určuje, které slovo jednotek zapíše před koncem programu postprocesor, který to podporuje, aby řídicí systém nezůstal přepnutý v jiných jednotkách. Výchozí volba ponechá v platnosti jednotky samotného programu.

Před spuštěním svého prvního programu v něm zkontrolujte slovo jednotek a několik souřadnic.

<a id="imported-models"></a>

## Importované modely

- **STEP** deklaruje svou jednotku délky v souboru. CamCraft ji přečte dříve, než vytvoří jakoukoli geometrii: milimetry, metry a další předpony SI i jednotky založené na převodu, například palec, se při importu přepočítají na milimetry. Souhrn importu na stavovém řádku jednotku uvede, například `length unit: in (stated by the file)`. Soubor, jehož kontexty si odporují nebo jehož jednotku CamCraft nedokáže převést, je místo odhadování odmítnut s uvedením názvu.
- **Soubor STEP, který neuvádí žádnou jednotku délky**, se nikdy nenačte v odhadnuté jednotce. Desktopová aplikace se zeptá na jednotku, ve které byl model nakreslen: **Millimeters (mm)** nebo **Inches (in)**. Poté soubor importuje v této jednotce a v souhrnu stojí `stated at import`. **Cancel** neimportuje nic. Otázka se znovu zobrazí při příštím importu tohoto souboru. Skript nebo klient MCP uvádí jednotku pomocí `units` (`"mm"` nebo `"in"`); bez ní je import odmítnut. Držák nástroje nebo upínací přípravek z takového souboru je odmítnut: exportujte soubor znovu i s jeho jednotkou.
- **STL** a **OBJ** žádnou jednotku neobsahují. Čtečky neuplatňují žádné měřítko, takže se jejich čísla berou tak, jak jsou, tedy jako milimetry. Model exportovaný v palcích proto přijde 25.4krát menší.
- **Profily DXF a SVG** jsou 2D výkresy, které leží na horní ploše polotovaru daného upnutí (`import_dxf` a `import_svg` přes MCP, `cam.importDxf` a `cam.importSvg` ve skriptech). DXF uvádí svou jednotku v `$INSUNITS`. SVG uvádí svou velikost v atributech `width` a `height` prvku `<svg>`: mm, cm, in, pt, pc nebo px (96 px na palec), přičemž `viewBox` určuje jednotky výkresu. Výkres, který neuvádí ani jedno, je odmítnut s uvedením názvu, dokud nezadáte jednotku jedné výkresové jednotky (mm nebo in); nikdy se neodhaduje. Osa Y v SVG směřuje dolů, proto ji CamCraft překlopí: výkres vypadá stejně jako v Inkscape nebo Illustratoru. Kruhové oblouky zůstávají oblouky; Bézierovy křivky a ostatní elipsy se převedou na krátké úsečky s odchylkou do 0.005 mm. Import uplatní transformace skupin a popisky nebo ID skupin nejvyšší úrovně použije jako vrstvy náčrtu. Jednotková přípona velikosti, například `10MM`, se čte bez ohledu na velikost písmen. U SVG bez fyzické velikosti předejte v možnostech importu `units: "mm"` nebo `units: "in"`. U SVG s uvedenou velikostí `units` vynechte. Import přeskočí text, obrázky, ořezové cesty, masky a značky a v odpovědi uvede jejich počet. Před exportem v editoru převeďte text na cesty. Výplň a tah se nečtou: tvar s tahem se importuje jako svá osová čára, ne jako obrys tahu. Chcete-li vést řez po obrysu, převeďte v editoru tah na cestu. List stylů smí obsahovat pouze pravidla pro vzhled výplně a tahu a pro text. Soubor s pravidlem, které tvar skrývá, přesouvá nebo mění jeho velikost, s animačním prvkem nebo s odkazem na entitu DOCTYPE je odmítnut s uvedením názvu: import nikdy nevytvoří řez podle tvaru, který editor zobrazuje v jiné velikosti nebo nezobrazuje vůbec.
- **Po každém importu zkontrolujte velikost.** Stránka Stock uvádí velikost a rozsah modelů. Porovnejte jeden rozměr, který znáte, například desku o tloušťce nebo délce 2 in, která by měla ukazovat 50.8 mm (nebo 2.0000 in, je-li dokument v palcích). Výsledek lišící se 25.4krát znamená, že jednotka souboru nebyla ta, která se předpokládala.
- **STEP facet budget** je největší počet trojúhelníků, který smí jeden import STEP vytvořit při teselaci (pole na stránce modelu; ve skriptech argument `facetBudget` příkazu `cam.import`). Je to mez kvality, ne jednotka, ale příliš nízko nastavený rozpočet dává hrubý model. Hodnota mimo povolený rozsah je odmítnuta s uvedením názvu a rozpočet se s modelem ukládá jen tehdy, když se liší od výchozího.

## Nástroje, knihovny nástrojů, stroje a držáky nástrojů

- Soubor **knihovny nástrojů** (`format: camcraft-tools`) má na nejvyšší úrovni volitelnou položku `units`. Čtečky přijímají pouze `mm` (nebo chybějící `units`) a cokoli jiného odmítnou ("lengths are mm" (délky jsou v mm)). Všechna čísla v souboru jsou v milimetrech bez ohledu na jednotky dokumentu.
- **Soubor stroje** (`.mch`) uvádí vlastní délkovou jednotku v `kinematics.default.units.length`: `mm`, nebo `inch` / `inches`. Pokud uvádí palce, čtečka při načtení vynásobí každou vzdálenost a každou vzdálenost za minutu hodnotou 25.4, takže pojezdy, bezpečný odskok a podobná čísla jsou uvedena v jednotce souboru a používají se v milimetrech. Okno vlastností stroje zobrazuje čísla tak, jak je uvádí soubor. `units.angle` je ve stupních. Jiná délková jednotka než mm nebo palec způsobí odmítnutí souboru.
- **Držáky nástrojů a upínací přípravky** jsou sítě, a proto pro ně platí pravidlo pro modely: čísla v síti jsou v milimetrech, pokud soubor STEP neurčuje jinak. Soubor STEP, který neuvádí žádnou jednotku, je zde odmítnut. Délky zadávané v příkazech softwarových nástrojů (tools) a MCP jsou v milimetrech, nikoli v jednotce dokumentu.

## Vztažné soustavy a souřadnice

1. **Soustava modelu.** Souřadnice importované geometrie (v milimetrech, po uplatnění jednotky ze souboru STEP).
2. **Soustava upnutí.** Každé upnutí může držet součást jinak: jeho vyrovnání součásti je tuhá transformace ze soustavy modelu do upnutí, která určuje, která plocha leží na stole nebo která hrana vede podél osy X. Polotovar, souřadný systém obrobku a upínací přípravky daného upnutí jsou umístěny v této soustavě.
3. **WCS (souřadný systém obrobku).** Každé upnutí má právě jeden: počátek a osy. Výběry, které jej nastavují (role počátku a os X, Y, Z z prvků v zobrazení modelu nebo z mřížky kotevních bodů), všechny zařazují do fronty stejný příkaz, který lze vrátit zpět. Výšky "from the work offset" (od posunutí počátku) čtou tentýž souřadný systém obrobku.
4. **Slovo posunutí počátku.** `G54` až `G59` je pouze označení, které postprocesor zapisuje pro souřadný systém obrobku daného upnutí. Jeho změna nic neposune; nevybírá žádný uložený počátek. Upnutí bez označení zapisuje `G54`. Program v jednom souboru, ve kterém dvě upnutí zapisují stejné slovo s různým umístěním, je odmítnut, protože řídicí systém má pro každé slovo jeden registr.
5. **Soustava stroje.** Vlastní souřadnice řídicího systému. Program je zapsán v souřadném systému obrobku: postprocesor odečte počátek souřadného systému obrobku od globálních souřadnic a řídicí systém za běhu opět přičte svou uloženou hodnotu `G54`. Počátek stroje je takový, jaký v řídicím systému nastavíte naměřením dotykem.

Postprocesor přenáší posunutí a také posunutí počátku natočené kolem osy Z u těch postprocesorů a operací, které to podporují (zapečené do XY, nebo pomocí vlastního natočení v řídicím systému). Nakloněné posunutí počátku je odmítnuto s hlášením, které jej jmenuje. Natočení kolem osy Z je odmítnuto také tam, kde není ověřeno, například u snímání sondou, EDM, soustružení, práce s rotační osou, víceosového obrábění a nakloněného obrábění 3+2; tam použijte vyrovnání součásti v upnutí.

**Proč záleží na počátku osy Z.** Každá hodnota Z ve výstupu postprocesoru je vztažena k počátku souřadného systému obrobku. Je-li počátek na horní ploše polotovaru, hloubka 5 mm se zapíše jako `Z-5`; je-li na stole, tentýž řez se zapíše jako kladná hodnota Z. V řídicím systému naměřte dotykem počátek v místě, kam jste umístili počátek souřadného systému obrobku, jinak bude program posunutý o tento rozdíl.

## Polotovar

Polotovar je kvádr, válec nebo těleso vytvořené z modelu, umístěné v soustavě upnutí, stejně jako souřadný systém obrobku. Počátek souřadného systému obrobku je počátek, od kterého je program napsán, a polotovar je pouze materiál; jedno neurčuje druhé. U kvádru nebo válce, který stojí rovnoběžně s osami upnutí, zůstává při otočení součásti přídavek polotovaru na každé straně zachován, takže horní strana zůstává horní. Druhé upnutí může místo toho převzít materiál, který zanechalo předchozí upnutí.

## Rotační osy a soustruhy

- Úhly jsou všude ve stupních: v souborech strojů, v pojezdech rotačních os i ve slovech programu.
- Vektor `axis` rotační osy udává její směr a znaménko vektoru udává smysl otáčení: `[1, 0, 0]` znamená, že kladná hodnota A otáčí nástroj vůči součásti kolem +X v kladném smyslu podle pravidla pravé ruky. Stroj, který se otáčí opačně, uvádí `[-1, 0, 0]` a postprocesor pro Tormach pro něj obrací znaménko slov A.
- Postprocesory pro soustruhy (Fanuc Lathe, Tormach lathe) používají **průměrové** X: slovo X je dvojnásobek poloměru od osy vřetena, v rovině G18 (ZX).

## Časté chyby

- Schéma nebo skript, který by agentovi sdělil nesprávnou jednotku pro ofset držáku, by umístil držák s chybou 25.4násobku: číselné hodnoty předávané softwarovým nástrojům (tools) a MCP jsou v milimetrech, ať dokument zobrazuje cokoli.
- Palcový soubor STL nebo OBJ importovaný bez kontroly rozměrů (25.4krát menší).
- Měření počátku osy Z ze špatného místa nebo označení upnutí jako `G55`, přestože `G55` v řídicím systému nebylo nikdy naměřeno dotykem.
- Čtení čísel v souboru stroje jako milimetrů, i když soubor uvádí `inch`.
- Čtení slova X u soustruhu jako poloměru.
- Čtení čísla v hlášení o odmítnutí ve špatné jednotce: zkontrolujte jednotku, kterou hlášení uvádí.

Viz také [Upnutí](@/guide/set-up/setups.md) a [Postprocesing](@/guide/check-and-post/posting.md).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
