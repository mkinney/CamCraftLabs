+++
title = "Upínání obrobku a upínací přípravky"
description = "Svěráky, desky, příslušenství, sklíčidla a importované upínací přípravky a to, jak s nimi pracují kontroly."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Upínací přípravek je ocel, do které stroj nesmí narazit. CamCraft jej zahrnuje do kontrol kolize: kontrola před postprocesingem čte aktuální stav přípravků, takže nástroj nebo držák nástroje, který by narazil do čelisti svěráku nebo do upínky, je odmítnut a hlášení jej jmenuje, a to dříve, než se cokoli vygeneruje postprocesorem. Teprve s namodelovaným upínáním obrobku stojí ověření za důvěru. Upínací přípravek se nikdy neobrábí; operace, jejímž zdrojem je upínací přípravek, je odmítnuta.

Vše níže uvedené se přidává v prohlížeči na uzlu {{ <icon name="tree-fixture" /> }} **Fixtures** daného upnutí (každé upnutí má vlastní) a každé umístění nebo úprava je jeden krok zpět. Pro každou akci existuje také nástroj MCP, uvedený u každého druhu.

## Vestavěné svěráky

**Add built-in vise…** otevře dialog se seznamem velikostí (šířka čelistí) a se seznamem **5-axis self-centering**. Standardní svěrák má pevnou čelist a pohyblivou čelist; samostředicí svěrák svírá oběma čelistmi ke svému středu, takže polotovar sedí vycentrovaný. **Place** jej umístí na stroj přizpůsobený polotovaru daného upnutí: dialog ještě před umístěním ukáže, kde svěrák dosedne a jak daleko se čelisti rozevřou, nebo oznámí, že upnutí zatím nemá polotovar (nabídne **Open the Stock page**). Když je zaškrtnuto **Fit to the stock**, přijímá **Turn about Z (yaw)** otočení po čtvrtinách otáčky (`0`, `90`, `180` nebo `270` stupňů), aby čelisti svíraly ve směru Y nebo X; pokud je polotovar při aktuálním natočení příliš široký a otočení o 90 stupňů by vyhovělo, hlášení o odmítnutí toto natočení uvede.

Na řádku svěráku upravuje **Jaw opening** s tlačítkem **Set opening** rozevření a **Open to stock** přisune pohyblivou čelist k polotovaru. MCP: `add_builtin_vise` (s volitelným `turn_deg`, když `fit_to_stock` má hodnotu true), `set_vise`.

## Příslušenství

**Add accessory…** přidá paralelní podložky, blok 1-2-3, stupňovitý blok, plochou upínku (přítlačnou příložku) nebo měkkou čelist; každý prvek se vygeneruje z několika rozměrů, které můžete později upravit. MCP: `add_accessory`, `set_accessory`.

Měkká čelist může vycházet z jedné z devíti standardních předvoleb: 4 in čelisti 4 x 2 x 1 a 4 x 1.5 x 1, 5 in čelist 5.2 x 2 x 1, 6 in čelisti 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 a 6 x 2.5 x 1 a 8 in čelisti 8 x 3 x 1 a 8 x 3 x 1.5 (délka x výška x tloušťka, v palcích). Seznam slouží pro pohodlí, není to katalog výrobce. U čelisti se zaznamenává také rozteč jejích šroubů, její šroub (prostý text o nejvýše 40 znacích) a její materiál, `aluminum` nebo `steel`. Rozteč šroubů musí být kladná a menší než šířka čelisti. Materiál zatím nic nečte. MCP `add_accessory` přijímá `preset`; `add_accessory` a `set_accessory` přijímají `bolt_centres`, `screw` a `material`. Starší projekty se načtou beze změny.

![Vestavěný šestipalcový svěrák drží polotovar na paralelních podložkách, dráhy nástroje pro čelní frézování a obrys míjejí čelisti](../../../images/guide/workholding-vise-toolpath.png)

Stejný dialog přidává soustružnické sklíčidlo: 3čelisťové sklíčidlo, 4čelisťové sklíčidlo nebo kleštinové sklíčidlo. Když je zaškrtnuto **Fit to the stock**, sklíčidlo sevře kruhový polotovar daného upnutí a jeho čelo je u spodní strany polotovaru; je-li polotovar kruhový, je políčko při otevření zaškrtnuté. Čelisťové sklíčidlo má dvě další volby:

- **Grip**: **Outside** (čelisti svírají obrobek zvenku) nebo **Inside (in a bore)** (čelisti se rozevírají v otvoru obrobku; upínací průměr je průměr tohoto otvoru a čelisti od něj směřují dovnitř). Vnitřní upnutí se umisťuje polohou, protože polotovar svůj otvor neuvádí.
- **Step height** a **Step depth**: stupňovité čelisti. Obrobek sedí na osazení, takže čelo přizpůsobeného sklíčidla je o výšku osazení pod polotovarem. Pro hladké čelisti ponechte obě hodnoty 0.

## Upínací desky a modulární svěráky

**Add fixture plate…** přidá rastrovou (nástrojařskou) desku: velikost, rozteč děr, ofset první díry a závit. Pozice v rastru se označují jako buňky tabulkového procesoru. Řádek desky nabízí **Add mod vise pair…**: blok pevné čelisti a blok stavitelné čelisti přišroubované do zvolených děr rastru, s tlačítkem **Place pair**. **Edit jaw block…** obsahuje **Set figures** a **Re-fit to stock**. U importované desky lze rozpoznat její rastr. Vestavěné desky se vykreslují jako plné (s vyplněnými dírami), což je pro kontroly bezpečnější varianta. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Importované upínací přípravky a knihovna

**Import fixture…** načte síť nebo soubor STEP jako upínací přípravek. Postup pro model od výrobce (kontrola jednotek, orientace, umístění) najdete na [stránce o přípravcích od výrobců](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** uloží přípravek do knihovny (než nahradí položku se stejným názvem, zeptá se) a **Insert from library…** umístí uložený přípravek do jiného upnutí nebo dokumentu. MCP: `add_fixture`.

Okna knihovny zobrazují nahoře soubor knihovny a tlačítka mají v pevném zápatí. **Save fixture to library** obsahuje zaškrtávací políčko pro každý upínací přípravek daného upnutí, volbu **Placed by** (**Model origin** nebo **Bottom centre**) a nepovinné pole **Note**. **Insert from library** vypíše uložené přípravky s počtem jejich faset a poznámkou a přijímá vztažný bod (X, Y, Z a tři natočení), kam se přípravek v upnutí umístí. Otázky **Replace in the library** a **Delete from the library** se otevírají nad oknem: odstranění upraví soubor knihovny a nelze je vrátit zpět. Klávesa Enter neodpoví na žádnou z otázek; klikněte na **Replace** nebo **Delete**, přičemž Cancel nebo Escape ponechá okno otevřené a zruší jen otázku.

Upínací přípravek umístíte na jeho řádku pomocí **Place…** (X, Y, Z a natočení kolem Z) nebo pomocí **Locate part…**, které spojí vazbou plochu nebo vrchol součásti s plochou nebo vrcholem přípravku (jedna až tři vazby, například dno, čelist a doraz). Umístění, při kterém se součást nebo polotovar dostane dovnitř přípravku, vyvolá varování, které obojí jmenuje a uvede bod poblíž překryvu. Jde o varování, nikoli o odmítnutí, protože svěrák se často kreslí sevřený na jmenovité součásti.

## Upínání obrobku při soustružení

Sklíčidlo je vestavěné příslušenství (viz výše) nebo importovaný či knihovní upínací přípravek. U sklíčidla, které se otáčí se součástí, ponechte **Fixed (does not turn with the part)** nezaškrtnuté. Zaškrtněte je u koníku nebo stolu, který stojí, zatímco rotační osa otáčí součástí, a kontroluje se v souřadném systému stroje.

Upnutí pro soustruh nebo frézovací soustružení (poháněné nástroje) má na stránce Setups také **Workholding max rpm** (**Apply rpm** / **Clear rpm**), tedy jmenovité maximum sklíčidla nebo kleštiny. Toto maximum se dodržuje takto:

- Konstantní řezná rychlost (G96) je omezena na nejnižší z maximálních hodnot stroje, nástroje a upínání obrobku.
- Operace s konstantními otáčkami (G97), která toto maximum překračuje, je při postprocesingu odmítnuta a otáčky se nikdy potichu neomezí: řez byl naplánován s těmito otáčkami, takže oprava je na vás.
- Otáčení obrobku v ose C (poháněné nástroje) se posuzuje porovnáním rychlosti osy C stroje s tímto limitem.

MCP: `set_workholding_max_rpm`.

Těleso soustružnického držáku nástroje se také posuzuje vůči upínání obrobku v daném upnutí: vůči čelistem sklíčidla, které se otáčejí se součástí, a vůči oceli, která stojí, například koníku nebo lunetě. Když polohuje 4. osa, která otáčí obrobek kolem X, postprocesor kontroluje, zda otáčející se obrobek mine plochu, k níž je rotační osa přišroubována, a pevné upínací přípravky podél ní. Zjištěný náraz vede k odmítnutí celého postprocesingu a hlášení jmenuje zasažený prvek; stojící ocel, kterou kontrola oběžného průměru nedokáže přečíst, je uvedena jako neposouzená.

## Router a plazma

CamCraft nemá model vakuového ani lamelového stolu. Pro rovnou desku na routeru určuje [Úloha s deskou](@/guide/check-and-post/machines.md) desku, polohu počátku Z (horní plocha desky nebo obětní deska), povolený přesah průchozího řezu do obětní desky a bezpečnou vzdálenost od upínek. Upínací přípravky jsou ocel, které je třeba se vyhnout, takže šroub nebo upínku lze namodelovat jako importovaný přípravek nebo příslušenství, a nic desku neupne za vás.

## Když se změní polotovar

Upínací přípravek se k polotovaru přizpůsobí jednou. Když později změníte velikost nebo umístění polotovaru, neposune se. Pokud potom svěrák, podložky, deska, blok nebo sklíčidlo nedosedají na polotovar nebo do něj zasahují, karta Issues uvede, který z nich a o kolik, a postprocesing je blokován. Stiskněte **Seat on the stock**, nebo **Part hangs here**, pokud součást nic nenese a drží ji čelisti. Když se polotovar posunul úplně mimo jediný svěrák nebo z jediného bloku, řádek uvádí vzdálenost: přizpůsobte přípravek polotovaru znovu, nebo ho tam přesuňte. Sklíčidlo, které se na nový polotovar nemůže sevřít, například na obdélníkový blok, postprocesing také blokuje: použijte sklíčidlo nebo polotovar, které se k sobě hodí, nebo zobrazte skutečné čelisti pomocí importovaného přípravku. Dosednutí importovaného nebo nakresleného přípravku se zde nekontroluje: zkontrolujte ho sami.

## Přípravky, které stojí na sobě

Na stroji stojí blok nebo svěrák na tom, co je pod ním. Když model ukazuje mezeru mezi přípravkem pod součástí a přípravkem pod ním, je ten spodní na stroji výš než v modelu a řez by ho mohl zasáhnout. Postprocesing je pak blokován: "is modelled 2.000 mm over fixture ... and stands on nothing". **Issues** ukazuje stejný řádek. Opravte výšky pomocí **Place…**. Pokud je mezera i na stroji, stiskněte **Gap is right**. Tato odpověď platí jen pro tuto vzdálenost: jiná mezera se ptá znovu. Když má síť příliš mnoho ploch na to, aby ji bylo možné přečíst, hlášení jmenuje každý přípravek, který nebyl posouzen: než potvrdíte, porovnejte tyto výšky se strojem. Nejnižší přípravek stojí na stole a žádnou odpověď nepotřebuje. Čep, šroub nebo matice, které v desce jen visí, nic nenesou: hlášení pak uvede, že přípravek na nich "rests only on", "which is not shown to stand". Počítá se jen rovinný, vodorovný dotyk. Kulatina, V-blok nebo klín "touches ... on a line or a slope only" nebo ukazuje vzdálenost, i když je jeho výška správná: porovnejte ho se strojem a stiskněte **Gap is right**. Upínka, pod kterou je vzduch, se neposuzuje. MCP: `confirm_fixture_gap`.

## Druhá upnutí

**New setup** se zaškrtnutým **Carry stock and WCS over** zkopíruje polotovar a posunutí počátku; kopii znovu umístěte, aby popisovala přeupnutí. Upnutí, jehož zdrojem polotovaru je to, co zůstalo po dřívějším upnutí, posuzuje své upínací přípravky vůči tomuto převzatému tělesu. Čelist svěráku nebo upínka uvnitř materiálu, který dřívější upnutí ponechalo stát, je odmítnuta: přípravek tohoto upnutí "stands inside the stock carried from" (stojí uvnitř polotovaru převzatého z) dřívějšího upnutí, proto přípravek přesuňte nebo znovu zkontrolujte upnutí.

**Fit to the stock**, **Open to stock** a přizpůsobení podložek, sklíčidla a modulárního svěráku používají také toto převzaté těleso. Když první upnutí obrábělo horní stranu a druhé součást otočí, svěrák stojí pod čelně ofrézovanou stranou a čelisti se sevřou na tom, co mezi nimi stojí. Pokud je některá operace dřívějšího upnutí neaktuální, přizpůsobení je odmítnuto a hlášení ji jmenuje: nejprve ji vygenerujte, nebo svěrák umístěte podle polohy.

Vestavěný svěrák v takovém upnutí musí stát u tohoto polotovaru. Součást musí ležet na dně svěráku nebo na podložkách, které na dně stojí, a obě čelisti se jí musí dotýkat. Pokud ne, karta Issues uvede, co je špatně a o kolik, kontrola Fixture neprojde a postprocesing je blokován. Jsou dvě možné odpovědi:

- **Seat on the stock** posune svěrák i s podložkami a sevře čelisti v jednom kroku pro vrácení zpět. Dokud tlačítko nestisknete, nic se nepohne.
- **Part hangs here** říká, že součást nic nenese a čelisti ji drží v této výšce, například protože jste vyjmuli podložky. Týká se jen výšky. Když se změní polotovar, čelisti, podložky nebo svěrák, CamCraft se zeptá znovu.

Součást, která leží na desce, bloku nebo podložkách bez svěráku, se musí dotýkat některého z nich. Upínka nebo doraz na desce to nemění. Počítá se i dno lůžka v měkké čelisti. CamCraft zatím nekontroluje, na čem přípravky stojí: když svěrák nebo blok stojí nad deskou s mezerou, postprocesor vás upozorní, abyste tyto výšky zkontrolovali.

Když dřívější upnutí provedlo řez, který součást uvolnil z rámu, drží se jen kus se součástí. Rám je stále v polotovaru upnutí: dejte upnutí vlastní polotovar, abyste mohli upínat tam, kde rám stál. Dosednutí importovaného svěráku se nekontroluje a postprocesor to uvede. Porovnejte model se strojem a stiskněte **I checked the seat**: řádek zmizí, dokud se nezmění polotovar, součást nebo přípravek. Ležící kulatina, na které byl v dřívějším upnutí proveden řez, má stejnou odpověď, protože její kulaté strany jsou známy jen s přesností asi na půl milimetru. Při větší odchylce je postprocesing blokován a hlášení uvede vzdálenost. MCP: `seat_fixture`.

Měkké čelisti pro operaci 2 jsou příslušenstvím ve druhém upnutí. Viz [Upnutí](@/guide/set-up/setups.md).

## Běžná odmítnutí

| Co jste udělali | Zobrazí se | Náprava |
|---|---|---|
| Nástroj nebo držák nástroje zasáhne do upínacího přípravku | řádek s problémem od kontrolní brány `<operation>: <hit>`, který uvádí pohyb a zasaženou ocel | přesuňte upínací přípravek nebo změňte dráhu nástroje či nástroj |
| Upínací přípravek nelze posoudit (otevřená síť) | upínací přípravek se posuzuje podle svého ohraničujícího kvádru, takže případná chyba je spíše na straně hlášené kolize | opravte síť, nebo přijměte ohraničující kvádr |
| Umístili jste upínací přípravek dovnitř součásti nebo polotovaru | varování: součást "would sit inside the fixture" (by ležela uvnitř upínacího přípravku), nebo polotovar "would sink into the fixture" (by se zanořil do upínacího přípravku) | umístěte jej znovu nebo znovu nastavte vazbu |
| Postprocesováno s přípravkem nakresleným uvnitř součásti nebo neobrobeného polotovaru | přípravek "is drawn inside" (je nakreslen uvnitř) součásti nebo polotovaru, s bodem | umístěte přípravek tam, kde stojí na stroji, nebo opravte jeho velikost, model nebo polotovar |
| Přípravek pozdějšího upnutí nakreslený v polotovaru, do kterého mohlo dřívější upnutí udělat řez | "not checked for steel inside the work" (nezkontrolováno, zda není ocel uvnitř obrobku), s přípravkem a polotovarem | ujistěte se, že přípravek stojí tam, kde je polotovar odebrán řezem |
| Čelist sklíčidla uvnitř polotovaru převzatého do upnutí | upínací přípravek "stands inside the stock carried from" (stojí uvnitř polotovaru převzatého z) dřívějšího upnutí | přesuňte upínací přípravek |
| Přípravek je namodelován nad mezerou | přípravek "is modelled N mm over fixture ... and stands on nothing" (je namodelován nad jiným přípravkem a na ničem nestojí) | opravte výšky, nebo stiskněte **Gap is right** v Issues |
| Svěrák přizpůsobený dříve, než dřívější upnutí čelně ofrézovalo jeho dosedací stranu | "the stock that 'NAME' leaves starts N mm over its floor" (polotovar, který zanechá upnutí NAME, začíná nad dnem svěráku) | **Seat on the stock** na jeho řádku v Issues |
| Po přizpůsobení svěráku jste změnili polotovar | "the stock starts N mm over the parallels" (polotovar začíná nad podložkami) nebo "a jaw stands N mm off the stock" (čelist je odsazena od polotovaru) | **Seat on the stock** na jeho řádku v Issues |
| Přizpůsobení v upnutí, jehož dřívější operace jsou neaktuální | polotovar, který zanechá dřívější upnutí, "is not known" (není znám) | vygenerujte tuto operaci a potom znovu proveďte přizpůsobení |
| G97 nad povolenými otáčkami sklíčidla | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (otáčí obrobkem rychlostí N ot/min, nad maximem upínání obrobku M ot/min v upnutí 'NAME') | snižte otáčky nástroje, nebo zadejte skutečné povolené otáčky sklíčidla |
| Otáčení v ose C nad povolenými otáčkami, nebo není uvedena rychlost osy C | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (otáčí obrobkem v ose C ... nad maximem upínání obrobku v upnutí 'NAME'), nebo "the machine states no C rate" (stroj neuvádí rychlost osy C) | zadejte skutečné povolené otáčky sklíčidla nebo rychlost osy C stroje |
| Upravili jste rozevření importovaného upínacího přípravku | "is not a built-in vise (an imported fixture has a fixed shape)" (není vestavěný svěrák, importovaný upínací přípravek má pevný tvar) | vymodelujte rozevření, které budete používat, nebo použijte vestavěný svěrák |
| Limit pod 1 rpm nebo nad horní mezí | "a workholding maximum must be at least 1 rpm" | zadejte skutečné povolené otáčky |

## Vynecháno

Obrábění měkkých čelistí a hroty koníku nemají v CamCraft vlastní model. Vyložení kratší, než je hloubka svěráku, se projeví pouze jako náraz držáku nástroje nebo nástroje do čelisti, nikoli jako samostatné hlášení.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
