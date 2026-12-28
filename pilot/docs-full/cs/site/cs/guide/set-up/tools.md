+++
title = "Nástroje a knihovny nástrojů"
description = "Vytvářejte nástroje, nastavujte držáky a čísla nástrojů a vyměňujte knihovny nástrojů CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

<a id="create-and-edit-a-tool"></a>

## Vytvoření a úprava nástroje

Otevřete {{ <icon name="tools" /> }} **Tools** na levé straně pásu karet. Zvolte **New...**, potom **New tool…**, zadejte jedinečný název nástroje a vyberte jeho typ. Zadejte hodnoty řezné části, břitů, stopky, držáku, otáček a posuvové rychlosti. Uložte nástroj volbou **Add tool**.

**Tools** otevírá samostatné okno **Tool library**, nikoli ukotvený panel. Můžete ho nechat otevřené vedle grafického okna, zatímco Properties zobrazuje jiný objekt. Stará ukotvená karta Tool library byla odstraněna. Okno otevírá také **View > Tool library…**. Na stránce **Cutting tools** zvolte **Document** pro nástroje zakázky nebo **Catalog** pro vestavěné nástroje. Filtry podle typu a názvu nástroje platí pro oba zdroje. **My library** zobrazuje vaše vlastní součásti nástrojů (viz [Součásti a sestavy nástrojů](#tool-components-and-stacks)).

Okno má na každé stránce jedno záhlaví a jedno zápatí. V záhlaví je cesta zpět, název stránky a karty **Cutting tools** a **Holders**. Zápatí zobrazuje nápovědu a tlačítka stránky: **Close** u seznamu, nebo **Duplicate**, **More**, **Revert** a **Apply** u otevřeného nástroje. Nový nástroj tam má **Cancel** a **Add tool**.

**Duplicate** je neaktivní, dokud editor obsahuje koncept, který jste nepoužili: pole nástroje, výběr držáku nebo obrys držáku Custom, importované nebo znovu umístěné těleso, nebo sestavu dílů, která se liší od uložené. Text po najetí myší vyjmenuje každý koncept s nepoužitými změnami. **Apply** je použije všechny. Kliknutí na neaktivní tlačítko nic neudělá a koncept zůstane zachován. Po použití konceptu Duplicate opět funguje. **Export…** a **Save to My tools** pod **More** čekají ze stejného důvodu: zapisují uložený nástroj, ne hodnoty, které jste zadali.

Seznam nástrojů má jeden řádek záhlaví s jedním vyhledávacím polem **Search tools**. Vyhledávání prochází název, typ, průměr, držák, číslo nástroje, číslo dílu a dodavatele. V záhlaví je uvedeno "N of M tools" (N z M nástrojů). Pruh vlevo zobrazuje jednotlivé kategorie nástrojů. Seznam má sloupec **Recipes** a sloupec **in document**.

Kliknutím na záhlaví sloupce seřadíte seznam: první kliknutí řadí od A do Z, další od Z do A a třetí vrátí původní pořadí. Řadit lze podle záhlaví od **T** po **Recipes**; podle sloupců s nákresem a se značkami řadit nelze. Řazení mění jen zobrazení: nemění žádný nástroj a nepřidá nic do historie Undo.

V seznamu Document sloupec **Holder** uvádí, jaký držák nástroj má:

| Držák | Nástroj má | Měrná délka |
|---|---|---|
| Název, například "BT40 ER32 x 115" | držák z knihovny | měrná délka držáku plus vyložení |
| **Drawn** | nakreslený profil držáku | **Unknown** |
| **Body** a název souboru | importované těleso | **Unknown**, nebo pomlčka u soustružnického tělesa |
| **Assembly** | sestavu součástí | pomlčka: sestavu uvidíte po otevření nástroje |
| **No holder** | žádný držák | pomlčka |

Nakreslený profil a importované těleso neudávají žádnou měrnou délku a CamCraft ji z obrysu neodhaduje. Najeďte myší na buňku Holder a uvidíte, s čím počítají kontroly kolizí. U nástroje pro frézování s **No holder** používají válec držáku podle rozměrů nástroje a text uvádí jeho velikost.

Chcete-li v tomto okně změnit nástroj dokumentu, vyberte ho v seznamu Document a zvolte **Edit...**. Nástroj zabere celé okno, s výkresem vedle polí; **‹ List** se vrátí k seznamu. Pole jsou v sekcích **Tool**, **Geometry**, **Holder**, **Cutting data** a **Details** (skupina materiálu a údaje z katalogu). Změňte pole a zvolte **Apply**: čísla, držák a název jsou jeden krok pro vrácení zpět. Pokud je jeden z nich odmítnut, neuloží se nic a každá zadaná hodnota zůstane. Když nástroj opustíte přes **‹ List**, přechodem na jinou stránku nebo přes **Close**, vaše změny se také použijí. **Revert** je zahodí. Okno si udržuje vlastní koncept; psaní v něm nepřepíše samostatný koncept v Properties. Výběr nástroje v okně nepřesměruje Properties.

Otevřený nástroj zobrazuje název, číslo nástroje, břity, úhel šroubovice, materiál nástroje a řezání středem. Zobrazuje také vyložení a referenční délku, která z něj vyplývá. Kontrola upínacího rozsahu vás upozorní, když je stopka mimo upínací rozsah držáku. Vyložení sleduje délku nástroje mimo držák (břity a stopka dohromady), dokud nezadáte vlastní míru. Nikdy nemůže být delší než tato délka: stránka to oznámí, když ho kratší nástroj sníží. Výchozím zobrazením je boční výkres nástroje v měřítku.

Když přidáváte nástroj na stroji s rezervovanými pozicemi, okno ukazuje stejné další číslo nástroje, jaké přidělí **Add tool**. U stroje, jehož pozice pro dotykové sondy jsou všechny obsazené, se zobrazí odmítnutí, které říká, co dělat. Pokud jsou otáčky nástroje mimo rozsah otáček vřetena nasazeného stroje, okno i nástroj MCP `add_tool` na to ihned upozorní. Kontrola stroje uvádí, jak to napravit: upravte otáčky nástroje, nebo použijte řezné podmínky.

Nástroj z dokumentu můžete stále vybrat v Browser a upravit jeho nastavení v Properties. **Edit tool shape** otevře stávající okno tvaru; pokud Properties zobrazuje jiný nástroj, nejprve se přepne na tento nástroj, aby bylo možné upravit jeho tvar. Úpravy a importy se zapisují do historie Undo. Po změně geometrie mohou být operace, které nástroj používají, neaktuální. Před postprocesingem tyto operace znovu vygenerujte.

Zdroj **Catalog** v okně Tool library nabízí vestavěné nástroje. Volbou **Add** vedle dostupné položky ji zkopírujete do dokumentu. Kopii pak lze upravovat. Sekce **Details** v editoru ukládá skupinu materiálu, číslo dílu, dodavatele, povlak a poznámky; úhel šroubovice je v sekci **Geometry**. Přenášejí se s nástrojem v projektu i v knihovně. Import páruje nástroje podle názvu, ne podle čísla dílu.

U závitníku se ukládá, zda je pravý, nebo levý. Editor závitníku má zaškrtávací políčko **Left-hand tap**. Nápověda k řádku uvádí, že postprocesor, který nedeklaruje `leftHandTapping`, tento závitník při postprocesingu odmítne. Starší nástroje jsou pravé. Postprocesor Haas zapisuje levé pevné závitování (rigid tapping) jako G74 pod M04. Žádný jiný vestavěný postprocesor nezapisuje cyklus pro levý závit, takže CamCraft v něm levý závitník při postprocesingu odmítne, ještě než se zapíše jakýkoli NC soubor. Hlášení uvádí název operace: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Výstup pro pravé nástroje se nemění. Údaj o pravém či levém provedení se přenáší s nástrojem v projektech, knihovnách nástrojů i při Undo.

Také u frézy se ukládá, zda je pravá, nebo levá. Každý druh nástroje, který otáčí vřeteno, má řádek **Left-hand cutter (M4)**. Pro levý nástroj postprocesor zapíše `M4`. Postprocesor, který neumí reverzovat vřeteno, levý nástroj odmítne a uvede jeho název, a to při vytvoření i při postprocesingu. Po změně tohoto údaje jsou operace, které nástroj používají, neaktuální. Projekt s levým nástrojem vyžaduje soubor projektu verze 83 nebo novější.

Volbou **Edit tool shape** otevřete `Tool shape: <name>`. Jako první je knihovna držáků, za ní následují karty **Body** a **Profile**. Tam se upravují importovaná tělesa a nakreslené profily; nastavení nástroje zůstává v Properties. **Close** zavře okno tvaru a nástroj ponechá.

Boční náhled vykresluje pásma držáku, která používá kontrola kolizí. U výchozího držáku stroje, který jste nezměnili, zahrnuje i konzervativní minimální obálku v podobě válce z parametrů, kterou používají kontroly. 3D zobrazení tělesa se objeví, když je aktivní tlačítko Pick pro výběr špičky nebo osy.

3D náhled v okně Tool library kreslí šroubovité drážky na každém nástroji s řeznou částí: na stopkových, kulových a toroidních frézách, na kuželové fréze (fréze na zkosení), na frézách na drážky pro pera, na T-drážky, na rybinové a lízátkové fréze, na tvarové fréze, na závitových frézách, na šroubovitém vrtáku a na závitníku. Počet drážek a úhel šroubovice se přebírají z nástroje. Soustružnické nástroje, dotyková sonda, elektroda a paprskové a drátové nástroje si ponechávají jednoduchý rotační model. Drážky jsou jen obrázek: kontroly kolize, zaříznutí a ověření, simulace a dráhy nástroje nadále používají plnou rotační obálku nástroje. Barevný motiv obarvuje držák nástroje, stopku a drážky pomocí klíčů `tool_model_holder`, `tool_model_shank` a `tool_model_flute`.

**Waterjet nozzle** je druh nástroje pro stroje s vodním paprskem (viz [Typy strojů](@/guide/check-and-post/machines.md)).

**Frézy na T-drážky, na drážky pro pera a rybinové frézy** vyřezávají vybrání pomocí operace [Vybrání drážky](@/guide/operations/operations-2d.md#slot-undercut). Průměr je průměr hlavy, délka břitu je výška hlavy a průměr a délka stopky jsou průměr a délka krčku. Rybinová fréza má také **Flank angle**, tedy úhel mezi její spodní plochou a bokem, a **Corner radius**, tedy rádius rohu na špičce. Hlava je nejširší na rovníku tohoto rohu, jeden rádius rohu nad špičkou; rádius rohu 0 znamená ostrý roh. Geometrie vybrání, kontroly zaříznutí a simulace polotovaru čtou rádius rohu a editor nástroje ho zobrazuje.

**Lollipop cutter** má kulovou hlavu na užším krčku. Průměr je průměr koule. Délka břitu udává, kde krček vychází z koule, nikoli výšku koule: koule pokračuje až do výšky jednoho průměru nad špičkou. Koule 10 mm s krčkem 4 mm přijímá délku břitu od 5 mm do přibližně 9.583 mm; délka břitu 10 mm se odmítne. Průměr a délka stopky jsou průměr a délka krčku a zadaná fréza musí obsahovat celou kouli. Kontroly zaříznutí a simulace polotovaru posuzují celou kouli.

**Centre cutting** udává, zda fréza může provádět zanoření do materiálu. Nastavte tuto volbu podle specifikace skutečného nástroje. Nástroje pro soustružení mají také nastavení orientace nebo rohu odměřeného dotykem. Tato nastavení popisují bod, který se na stroji odměřuje dotykem; viz [Soustružení](@/guide/operations/operations-turning.md).

### Soustružnické nástroje z katalogu

Pět soustružnických nástrojů z vestavěného katalogu (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` a `TD-1732-60`) má jako materiál nástroje uveden karbid, takže pro ně fungují návrhy řezných podmínek. `TN-1600-0R8` začíná na 2500 rpm, což je v mezích limitu otáček vřetena stroje Tormach 15L Slant-PRO, takže pro první operaci čelního soustružení na tomto stroji postprocesor vytvoří program.

## Řezné podmínky pro dřevo a plasty

Na kartě **Feeds** operace otevřete **Cutting data** a vyberte **Workpiece material**. Mezi volby patří **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** a **HDPE**. V seznamu je také kov **Copper (C11000)** s vlastními řádky řezných podmínek. Zadejte také **Tool material** a **Flutes** nástroje. Návrh ukazuje řeznou rychlost, posuv na zub, otáčky vřetena a posuvovou rychlost. **Apply suggestion** zapíše otáčky vřetena a posuvovou rychlost jako jednu změnu, kterou lze vrátit zpět; nejprve použijte nebo zrušte všechny ostatní úpravy na stránce operace.

Například pro kapsu v překližce s karbidovou stopkovou frézou vyberte Plywood, Carbide a skutečný počet břitů frézy. Před použitím si přečtěte navržené otáčky a posuvovou rychlost a všechny poznámky k limitům stroje. Tabulky materiálů pro router volí posuv na zub podle průměru frézy. Limit vřetena změní navržené otáčky a přepočítá posuvovou rychlost pro tyto otáčky tak, aby se zachoval posuv na zub; výpis uvádí, kdy k tomu dochází. Jde o výchozí návrhy: ověřte je podle specifikací frézy a stroje.

Chybějící materiál, materiál nástroje nebo počet břitů vede k výsledku **No suggestion** s uvedením důvodu. Doplňte uvedený údaj; CamCraft ho neodhaduje. Skupina **Cutting data** v editoru nástroje obsahuje také **Add material row** pro uložení vlastních otáček a posuvové rychlosti pro každý materiál. **Apply** tyto řádky uloží. Opakovaný materiál nebo nekladné otáčky či posuvová rychlost se odmítnou a hlášení uvede název nástroje. Řádky a volba materiálu se přenášejí s projektem.

## Recepty

V okně Tool library obsahuje sekce **Cutting data** otevřeného nástroje jeden recept pro každý obráběný materiál. Recept tvoří otáčky vřetena a posuvová rychlost nástroje pro daný materiál. Sekce to vysvětluje nahoře. Řádek materiálu polotovaru je označen hvězdičkou. Každý řádek také ukazuje řeznou rychlost a posuv na zub, které vyplývají z jeho otáček a posuvové rychlosti.

- **Add material…** přidá řádek pro materiál, pro který nástroj žádný řádek nemá.
- **Suggest feeds and speeds** vyplní řádek z tabulek řezných podmínek.
- **Copy recipes from tool…** zkopíruje řádky z jiného nástroje.

Volbou **Apply** řádky uložíte. Každou navrženou hodnotu ověřte podle specifikací frézy a stroje.

<a id="holders-and-profiles"></a>

## Držáky nástrojů a profily

Nástroj pro frézování bez vlastního tělesa používá válec držáku nástroje daný jeho průměrem a délkou. Karta **Profile** v editoru nabízí **Draw holder** a **Draw cutter**. Vlastní profil držáku je tabulka osových poloh, poloměrů a volitelných poloměrů oblouků. Volbou **Apply profile** ho uložíte. **Draw cutter** upravuje obrys frézy, krčku a stopky; volbou **Apply cutter** tento obrys uložíte.

**Holder library** pod profilem držáku nabízí vestavěné držáky nástrojů BT30, BT40, CAT40, Tormach TTS a držáky s válcovou stopkou. Vyberte **Library holder**, nastavte měrnou délku a vyložení a zvolte **Apply holder**. Měrná délka se měří od měrné roviny vřetena k čelu držáku. Vyložení se měří od špičky nástroje k čelu držáku. Nástroj pro výběr zkontroluje, zda uložení stopky nástroje odpovídá zvolenému způsobu upínání v držáku. Nástroj ukládá použitý držák pod jeho názvem v knihovně a Properties ukazují průměr a délku držáku z této položky. Tabulka profilu ukazuje jeho obrys. Pokud upravíte bod a zvolíte **Apply profile**, z držáku se stane vlastní profil.

Držák z knihovny je odkaz: název jeho položky, měrná délka a vyložení se přenášejí s nástrojem. Opravená položka knihovny se proto projeví u nástrojů, které ji uvádějí. Neznámá položka nebo neplatné uložení se odmítnou a hlášení uvede jejich název; CamCraft je nenahradí jiným držákem. Použití nezměněného obrysu odkaz zachová. Úpravou bodu vznikne vlastní profil.

**Nekompatibilní změna souboru:** odkazy na držáky vyžadují formát projektu verze 70 nebo novější a `.camtools` verze 4 nebo novější. Starší sestavení, která podporují pouze projekt verze 69 nebo knihovnu nástrojů verze 3, tyto novější soubory odmítnou. Starší nakreslená kopie se načte jako vlastní profil se stejným obrysem. Starší válec držáku si ponechá vlastní rozměry; ani jeden se potichu nepřevede na odkaz do knihovny.

Knihovna držáků nyní obsahuje více kuželů a držáků:

- Držáky HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 a ISO30 pro router, každý s kleštinovými upínači ER a s držáky Weldon s bočním upínacím šroubem. Každý kužel HSK je zároveň upínacím rozhraním vřetena pro držáky, které může uvést soubor stroje.
- Držáky BT50 a CAT50 s koncovkami ER a Weldon.
- Držáky SK50 (ER16 až ER50, Weldon) a kleštinové upínače ER50 na kuželech BT40, CAT40, SK40, BT50, CAT50 a SK50.
- Tepelné upínače podle DIN 69882-8 na každém kuželu kromě TTS, HSK-A125 a HSK-E25. Nástroj pro výběr je seskupuje do jedné položky "<taper> Shrink", například "HSK-A100 Shrink".
- Hydraulické upínače na HSK-A63 pro upínací otvory od 6 do 32 mm. Nástroj pro výběr zobrazuje jeden řádek, "HSK-A63 Hydraulic". Těleso je nakresleno jako jeden přímý válec širší než skutečný upínač, takže kontrola chybuje na bezpečnou stranu.
- Vestavěné kleštiny ER od ER11 do ER40. Vestavěný upínač ER, kleština a vestavěný monolitní nástroj tvoří sestavu nástroje.

Karta **Holders** v okně Tool library otevírá stránku **Holders**. Její vyhledávací pole **Search taper, clamp, size or name** prohledává kužel, způsob upínání nástroje, velikost a název. Držáky z knihovny jsou v jedné sbalitelné sekci pro každý kužel; vaše vlastní držáky jsou v samostatném seznamu. Kliknutím na držák nebo stisknutím Enter či Space na vybraném řádku zobrazíte jeho údaje a nástroje, které ho používají. Vestavěný držák nelze upravovat. Volbou **Copy as user holder** vytvoříte držák, který můžete upravovat. Uživatelský držák se otevře ve formuláři: kužel, způsob upínání nástroje, upínací rozsah, měrná délka a průměry. Nákres ukazuje čelo vřetena a rozsah stopek. **Apply** aktualizuje v jednom kroku zpět každý nástroj, který držák používá. CamCraft odmítne úpravu, která by porušila uložení nástroje, a uvede název nástroje.

Ve formuláři je **Body diameter** nejširší ocelová část tělesa pod přírubou. Upravuje se pouze u tepelného držáku: těleso ER nebo Weldon je stejně široké jako jeho čelní část, proto u nich upravujte **Nose diameter**. **Largest diameter** je jen pro čtení a ukazuje hodnotu z nákresu: přírubu, nebo těleso, podle toho, co je širší. Tepelný držák, jehož těleso zakrývá příruba, nelze zpětně načíst s tělesem menším, než je jeho ocel: formulář i MCP nástroj `edit_user_holder` ho odmítnou a uvedou jeho název, nebo se držák otevře v editoru součástí.

**Export…** zapíše uživatelské držáky dokumentu do souboru držáků (`.camcomponents`). **Import…** takový soubor přečte a přidá jeho držáky do dokumentu jako uživatelské držáky, v jednom kroku zpět. MCP nástroje `export_holders` a `import_holders` dělají totéž.

Formulář uživatelského držáku umí upravovat obrys také bod po bodu. **Edit outline…** otevře mřížku **Outline points**: pro každý bod jeden řádek s hodnotami **Height** a **Radius** v mm a s ikonou koše, která bod odstraní. **Add point** přidá řádek a **Cancel outline** úpravu zahodí. Do každé buňky lze zadat délku od 0 do 1000 mm; hodnota, která není délkou nebo je mimo tento rozsah, je odmítnuta hlášením, které uvádí název buňky (například "Point 3 radius must be from 0 to 1000 mm"), a nic se nezmění. Dva body na ose a každý bod, po jehož odstranění by zůstaly méně než tři body, ikonu koše nemají. **Apply outline** převezme i hodnotu, kterou ještě píšete; jde o jeden krok zpět a aktualizuje se každý nástroj, který držák používá. **Import model (STEP)…** převezme obrys ze souboru `.step` nebo `.stp`. U držáku, který upíná (kleština ER, otvor Weldon nebo otvor pro tepelné upnutí), musí obrys pokrývat držák od čelní plochy nosu až po referenční linii (gauge line) a v celém tomto úseku musí být jeho poloměr větší než poloměr největší stopky, kterou držák upíná. Obrys nebo těleso STEP, které leží uvnitř otvoru, jejž upíná, je odmítnuto hlášením, které je jmenuje a uvádí výšku a poloměr, a nic se nepoužije. Dokud mají pole nepoužité změny, jsou obě tlačítka zakázána.

Zkontrolujte rozměry podle skutečné sestavy. Položka knihovny neměří držák, který je nasazený na vašem stroji.

<a id="imported-and-modular-tool-bodies"></a>

## Importovaná a modulární tělesa nástrojů

Před importem tělesa přidejte nástroj. Na kartě **Body** zvolte **Import body…** a vyberte model držáku nebo sestavy ve formátu STEP, STL nebo OBJ. U nástroje do vřetena nastavte **Tool axis (model direction, tip to spindle)** (osa nástroje) a **Tip offset (model origin above the tip)** (ofset špičky). **Pick tip** a **Pick axis** je dokážou určit z náhledu. Volbou **Apply body** umístění uložíte. Otáčení pohledu, přiblížení a výběry mění náhled, dokud umístění nepoužijete.

Držák pro soustružení používá radiální směr a směr vřetena a bod špičky v souřadné soustavě soustružení. Vyvrtávací tyč může zvolit souřadnou soustavu svého tělesa. Před použitím tělesa zkontrolujte náhled a případná nastavení zóny břitové destičky.

Importované těleso může obsahovat několik modulárních dílů. Část **Assembly** vypisuje každý díl a jeho pojmenované souřadné systémy. Volbou **Attach piece…** přidáte adaptér nebo upínací jednotku ve formátu STEP, STL nebo OBJ. Prázdná pole **Target CSYS** a **Piece CSYS** znamenají požadavek na automatickou vazbu mezi jedinečnou dvojicí `MCS` a `CSW` podle ISO 13399. Chcete-li vyřešit nejednoznačnou vazbu, zvolte **Target piece** a zadejte názvy obou souřadných systémů. Seznam dílů používá indexy začínající od nuly. **Remove** odstraní jeden díl jako změnu, kterou lze vrátit zpět; poslední díl odstranit nemůže.

STL a OBJ nenesou pojmenované souřadné systémy formátu STEP. Pokud automatické sestavení nemá vhodné souřadné soustavy, použijte vhodné pojmenované modely STEP nebo možnosti explicitního umístění dostupné přes [MCP](@/guide/automate/mcp.md). CamCraft chybějící nebo nejednoznačné vazby odmítne, místo aby je odhadoval. Spojené těleso se ukládá s projektem a s knihovnou nástrojů.

**Clear body** odstraní použité těleso. Nástroj pro frézování se pak vrátí k válci svého držáku. Nástroj pro soustružení bez tělesa nemá posuzovaný držák. Přečtěte si varování operace a [odmítnutí](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Součásti a skladby nástrojů

Nástroj lze sestavit ze součástí: například z držáku, kleštiny a tělesa frézy, nebo ze soustružnického držáku a břitové destičky. Seznam součástí, z nichž je nástroj sestaven, je jeho skladba součástí. Dokument obsahuje tabulku sdílených součástí. Úprava jedné součásti aktualizuje v jednom kroku zpět každý nástroj, který ji používá, a operace těchto nástrojů přejdou do stavu Stale. CamCraft odmítne smazání součásti, kterou nějaký nástroj používá, a odmítne i skladbu, jejíž díly k sobě nepasují; v hlášení je jmenuje.

CamCraft čte kódy břitových destiček podle ISO 1832 a kódy držáků podle ISO 5608. Kontroluje, zda destička pasuje do lůžka držáku a zda stopka pasuje do spojky. Každá neshoda má uvedený konkrétní důvod.

V okně knihovny nástrojů:

- Karta **Tool** zobrazuje **Component stack** (skladbu součástí) nástroje. **Apply stack** ji použije jako jeden krok zpět. **Detach to standalone tool** ponechá nástroj bez jeho vazeb na součásti.
- Skladba ukazuje referenční délku, řezný průměr a rádius rohu celé skladby. **Swap** nahradí jeden díl jiným dílem, který pasuje, a to v jednom kroku zpět.
- Zdroj **My library** zobrazuje vaši knihovnu součástí a tabulku součástí dokumentu. **Show compatible parts** zobrazí jen díly, které pasují k vybranému dílu.
- Editor součástí upravuje název, kód břitové destičky a referenční délku držáku. Jeho tlačítko **Apply** aktualizuje v jednom kroku zpět každý nástroj, který je z daného dílu sestaven.

Čelní a stopkové frézy s vyměnitelnými destičkami a více lůžky přebírají celý záznam nástroje ze součástí dokumentu: břity, délku břitů, řezání přes střed, materiál nástroje a řádky řezných podmínek. Jedna úprava sdílené destičky aktualizuje každý takový nástroj.

Vyvrtávací tyč v pouzdru VDI s kruhovým otvorem nebo otvorem Weldon rovněž vytvoří nástroj pro soustružení. Skladba sedí na osové pozici, orientace se odvozuje od pravého či levého provedení lůžka a břitové destičky a tyč se opírá o doraz v otvoru, který udává pouzdro, nebo je nastavena na své udané vyložení. Vyložení je hodnota **Stick-out** v řádku tyče: vzdálenost od čelní plochy nosu otvoru k řeznému bodu. Funguje to také v průchozím otvoru bez dorazu; udaný doraz pak pouze omezuje, jak hluboko může tyč zajít. Udané vyložení má přednost před dorazem v otvoru a udat je může také adaptér v otvoru. Hodnoty skladby ukazují vyložení a jeho poměr k průměru tyče. Pásma vůle se vyhodnocují na tělesech celé skladby, pouzdra i tyče dohromady, s tyčí na jejím udaném vyložení. Vyložení, které je 0 nebo menší, které neponechá v otvoru žádnou stopku nebo které posune stopku za doraz v otvoru, je odmítnuto hlášením, které je jmenuje. Otvor, který nevede podél osy pouzdra, blok VDI a skladba, v níž jedna součást má soustružnické těleso a jiná žádné nemá, jsou odmítnuty hlášením, které je jmenuje; viz [Jak číst odmítnutí](@/guide/reference/refusals.md).

CamCraft také varuje, aniž by cokoli blokoval, když tyč nebo adaptér v kruhovém otvoru nebo v otvoru Weldon vyčnívá o více než 4 x průměr své stopky (D), nebo když je v otvoru upnuto méně než 3 x D její stopky. To jsou doporučené meze, které CamCraft uvádí pro ocelovou vyvrtávací tyč. Skladba zobrazí varování (například "overhang 4.6 x D exceeds 4 x D") a odpověď MCP `get_tool_assembly` uvede u daného lůžka seznam `warnings`. Stopka bez známého průměru žádné varování nedostane. U své tyče zkontrolujte meze skutečného výrobce tyče.

Nástroj pro soustružení lze sestavit ze soustružnického držáku nebo vyvrtávací tyče a břitové destičky. **Component stack** nabízí soustružnické držáky a destičky, které do nich pasují. Zobrazuje poloměr špičky, orientaci a vepsanou kružnici. Skladba udává špičku vztaženou ke středu zaoblení, orientaci (1 až 8), poloměr špičky a jedno těleso pro kontrolu vůle pro celou skladbu. Úprava destičky aktualizuje každý nástroj, který ji používá.

Projekt ukládá svou tabulku součástí a skladbu součástí každého nástroje (verze souboru projektu 84). Vaše vlastní součásti jsou v uživatelské knihovně součástí `components.camcomponents` vedle vestavěných držáků a výchozích nástrojů. **Save to My library** do ní přidá součást. Změna v knihovně se do projektu dostane, jen když zvolíte **Sync from library**, což je jeden krok zpět. Otevření projektu nikdy samo nepoužije změnu z knihovny.

Knihovna součástí uchovává jako nepovinné položky také údaje součásti o fréze pro frézování a provozní údaje břitové destičky. **Sync from library** zkopíruje do dokumentu hodnoty, které položka knihovny uvádí, a to stejnou úpravou součásti a v jednom kroku zpět společně s nástroji, které na ní závisejí. Starší položka knihovny, v níž některé pole chybí, ponechá hodnotu z dokumentu. Knihovna nadále odmítá soustružnické těleso a záznam sítě.

Dokud soubor neexistuje, **My library** hlásí "My library is empty" a uvádí cestu, kde ho první uložení vytvoří. **Change location…** na tomto řádku otevře výběr složky a přesune **My library** do složky, kterou zvolíte; **Default location** ji vrátí zpět. Volba zůstane zachována i po restartu. CamCraft novou složku nejprve zkontroluje: relativní cesta, chybějící složka nebo soubor knihovny v ní, který nelze přečíst, se odmítne s hlášením "My library location not changed: ..." a zůstane staré umístění. Nová složka bez souboru knihovny dostane kopii vašich vlastních položek; starý soubor zůstane nedotčen.

**Body from file…** v editoru součásti nastaví těleso součásti ze souboru STEP, STL nebo OBJ jako jeden krok zpět, ve kterém se znovu odvodí každý nástroj sestavený z této součásti. Zvolte, jak se má těleso posuzovat: Spindle (vřeteno), nebo Lathe (soustruh). Soubor STEP obsahuje vlastní souřadnicové systémy ISO 13399; u souboru STL nebo OBJ převezme skupina **Mesh body** (těleso ze sítě) pro každý souřadnicový systém název, počátek, osu Z a osu X (**Add frame**, **Remove frame**). Skupina zobrazuje uložený název souboru a souřadnicové systémy jako text jen pro čtení. Odmítnutí se zobrazí na chybovém řádku editoru s předponou "mesh body not set:" (těleso ze sítě nenastaveno). Ruční úprava tělesa odstraní záznam o souboru. V sestavení pro prohlížeč je toto tlačítko nedostupné, stejně jako **Attach piece…**.

Agenti používají tytéž příkazy prostřednictvím `list_tool_components` a dalších nástrojů [MCP](@/guide/automate/mcp.md).

## Receptury pro plazmový hořák

Plazmový hořák může mít receptury s řeznými podmínkami pro určitý materiál a přesnou tloušťku plechu. Receptura ukládá posuvovou rychlost řezu, šířku řezné spáry a volitelně údaje o propálení a výšce. Projekty, knihovny nástrojů a definice nástrojů v MCP tyto řádky zachovávají. Stránka nástroje je zachovává, ale zatím je nezobrazuje jako obyčejné řádky materiálů ani nenabízí editor receptur.

Uložená receptura zatím nemění operaci ani postprocesovaný program. Pole, ověřování a současná omezení popisuje [Uložené receptury hořáku](@/guide/operations/operations-plasma.md#stored-torch-recipes).

## Import a export

**Export library…** zapíše všechny nástroje dokumentu do souboru `.camtools`, do tabulky nástrojů Tormach PathPilot `.csv` nebo do knihovny Hurco WinMax `.TCM` (podle filtru při ukládání nebo přípony). Pokud zvolený název souboru nemá příponu, CamCraft doplní `.camtools`. Nativní formát je JSON s `format: "camcraft-tools"`, polem `version`, `units: "mm"` a polem `tools` obsahujícím záznamy `{name, definition}`. Při zápisu se zvolí verze, kterou vyžadují uložená data nástrojů; knihovna s odkazy na držáky nástrojů vyžaduje alespoň verzi 4. Knihovna s levořezným nástrojem vyžaduje verzi 7. Verze 8 obsahuje součásti nástrojů a sestavy nástrojů. Import přidá součásti nástrojů ve stejném kroku zpět a součást se stejným obsahem použije znovu. Jinou součást se stejným id odmítne. Délky v `.camtools` zůstávají v milimetrech, i když se zobrazují v palcích. Čísla nástrojů v řídicím systému patří k dokumentu a v definicích `.camtools` se neukládají.

**Import library…** přijímá soubory `.camtools` nebo `.json` v tomto nativním formátu, tabulky frézovacích nástrojů Tormach PathPilot `.csv` a knihovny nástrojů Hurco WinMax `.TCM`. Přijímá také samotné pole JSON se záznamy `{name, definition}`, například nástroje vypsané příkazem MCP `get_job`. Samotná přípona `.json` ještě nezaručuje, že knihovna od jiného dodavatele je kompatibilní. Formáty knihoven Fusion a HSMWorks nejsou podporovány.

Před otevřením souboru zvolte režim importu:

| Režim | Účinek |
| --- | --- |
| **Add (rename duplicates)** | Stávající nástroje se ponechají. Shodný nástroj se přeskočí. Odlišný nástroj s již použitým názvem se přejmenuje na `Name (2)`, poté s další volnou příponou. |
| **Update same-named** | Nástroje se shodnými názvy se aktualizují na místě. Jejich čísla v řídicím systému a odkazy z operací se zachovají. Nové názvy se přidají. |
| **Replace library** | Shodné názvy se aktualizují a nové se přidají. Nástroje dokumentu, které v souboru chybějí, se odstraní, pokud je nepoužívá žádná operace. |

**Import tool holders** (v **Settings > Tools and import**; v nabídce **Import…** je na ně odkaz) určuje, zda se spolu s nástroji importují i tělesa. Ve výchozím stavu je zaškrtnuto a ukládá se jako uživatelská předvolba. V režimu Add se při zrušení zaškrtnutí přidají pouze záznamy nástrojů bez těles. V režimu Update nebo Replace se při zrušení zaškrtnutí zachová stávající držák nástroje v dokumentu; tento držák se zachová i u souboru bez tělesa. Ponechaný držák musí vyhovovat importovanému nástroji. Změna importovaného tělesa může způsobit, že operace přestanou být aktuální.

Ve stejném oddílu desktopové aplikace je řádek **cadmpeg program**: úplná cesta k převodníku cadmpeg pro nativní soubory CAD. Ponecháte-li jej prázdný, prohledá se PATH. Cesta musí být absolutní; odmítnutá cesta se uvede na stavovém řádku a nic se nezmění. Zatím se přes něj žádný nativní formát nepřevádí.

Před jakoukoli změnou se zkontroluje celý soubor i plánovaný import. Import je jeden krok zpět. Výsledek uvádí, které nástroje byly přidány, přejmenovány, přeskočeny, aktualizovány, nahrazeny nebo odstraněny a které držáky nástrojů byly přijaty. Výměnu dat bez grafického rozhraní popisují [CLI](@/guide/automate/cli.md) a [MCP](@/guide/automate/mcp.md).

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tabulky nástrojů strojů (Tormach PathPilot a Hurco WinMax)

CamCraft importuje a exportuje tabulky nástrojů řídicích systémů, takže čísla nástrojů a průměry ve vaší zakázce odpovídají stroji nebo simulátoru bez přepisování každého řádku.

### Tormach PathPilot (.csv)

**Přenesení nástrojů z PathPilot do CamCraft:**

1. Na řídicím systému PathPilot (nebo v PathPilot Hub) otevřete kartu **Offsets** a zvolte **Export**.
2. Zadejte název a uložte soubor `.csv`. Na stroji zkopírujte soubor na disk USB z karty **File**.
3. V CamCraft nastavte jednotky dokumentu (**mm** nebo **Inches**) podle jednotek svého stroje s PathPilot (nebo ve voláních MCP/skriptů předejte `"units"`).
4. Otevřete **Tool library**, zvolte režim importu (pokud nahrazujete stávající sadu nástrojů se stejnými čísly `T`, použijte **Replace library**) a volbou **Import library…** vyberte soubor `.csv`.

CamCraft z každého vyplněného řádku načte číslo nástroje (1–1000), průměr, popis a volitelné značky (rádius rohu `R:`, délku břitu `loc:`, počet břitů `<n>FL`, materiál a číslo Tormach `[part]`). Údaj `Description` z PathPilot ponechá jako název nástroje a prázdné pozice nástrojů přeskočí. Hodnoty `Z offset` z PathPilot jsou pouze zástupné hodnoty stroje a nepovažují se za vyložení nástroje; záporné hodnoty `Max RPM` (například `-2.0` u dotykové sondy) jsou značky, nikoli otáčky vřetena. Před generováním drah nástroje doplňte v CamCraft chybějící údaje, jako jsou počet břitů, délka břitu, otáčky a posuvové rychlosti a geometrie držáku nástroje.

**Přenesení nástrojů z CamCraft do PathPilot Hub nebo do stroje:**

1. Každému nástroji přiřaďte číslo v řídicím systému, které chcete zapsat postprocesorem (`1`–`1000`). Při postprocesingu CamCraft zapíše tato čísla nástrojů jako `T<n>` (a délkové ofsety `H<n>`).
2. V **Tool library** zvolte **Export library…** a uložte s příponou `.csv` (s jednotkami dokumentu, které odpovídají vašemu stroji s PathPilot nebo profilu Hub). CamCraft zapíše povinný řádek záhlaví `Mill Tool Table` a sloupce `Tool number,Description,Z offset,Diameter,...` s vynulovanými ofsety.
3. V PathPilot nebo PathPilot Hub otevřete kartu **Offsets**, zvolte **Import** a vyberte exportovaný soubor `.csv`, aby měl simulátor nebo stroj stejná čísla nástrojů a průměry jako váš postprocesovaný program `.nc`. Před obráběním změřte dotykem nebo zadejte v řídicím systému ofsety nástrojů v ose Z.

### Hurco WinMax (.TCM)

**Import library…** čte také knihovny nástrojů Hurco WinMax `.TCM` ve formátu XML a zachovává čísla nástrojů, názvy, průměry, počty břitů, délky břitu a nástroje, úhly, rádiusy špičky, stoupání závitů, názvy výrobců a `AbsoluteGaugeLength` (jako měřicí délku držáku nástroje). Kódy Hurco `ToolType` se striktně mapují na druhy nástrojů CamCraft; každý typ nástroje WinMax, pro který CamCraft nemá odpovídající druh (například frézy na drážky pro pera, rybinové frézy, rádiusové frézy na zaoblení hran nebo frézy pro zpětné zahlubování), se odmítne s uvedením jeho názvu, místo aby se odhadoval.

**Export library…** s příponou `.TCM` zapíše XML v UTF-8 s BOM a konci řádků CRLF, které obsahuje pouze pole geometrie nástroje, jež spravuje CamCraft. Stavové údaje řídicího systému (`UsedTime`, `Flags`, `GeometryFlags` a indexy ofsetů dotykové sondy) se vynechávají, aby import do WinMax nevynuloval údaje o životnosti nástroje ani data dotykové sondy. Zda řídicí systém WinMax 9.01 přijme exportované neúplné soubory `.TCM`, je stále nutné ověřit na stroji.

Co soubor uvádí jako `AbsoluteGaugeLength`, závisí na držáku nástroje:

| Držák | `AbsoluteGaugeLength` |
| --- | --- |
| Bez tělesa držáku nástroje | Délka držáku nástroje, jak je zadána u nástroje |
| Držák nástroje z knihovny (vybraný nebo výchozí pro stroj) | Měřicí délka z knihovny |
| Těleso soustružnického držáku nástroje (vyvrtávací tyč) | Délka držáku nástroje, jak je zadána u nástroje |
| Nakreslený profil držáku nástroje, importované těleso držáku, sestava součástí | Žádný soubor: export nástroj odmítne |

Nakreslený nebo importovaný držák či sestava dílů neuvádí referenční délku a není známo, co řídicí systém WinMax udělá s nástrojem, kterému tento prvek chybí. Export takový nástroj odmítne, uvede jeho název a nezapíše žádný soubor. Exportujte ho do `.camtools`, který zachová celý držák.

Export také odmítne nástroj, jehož průměr držáku soubor nedokáže přenést: import dá nástroji s měřicí délkou držák o průměru rovném dvojnásobku průměru stopky, nejméně 20 mm. Širší držák nástroje, například držák z knihovny, se odmítne s uvedením jeho názvu; chcete-li jej zachovat, použijte `.camtools`.

## Číslování nástrojů

**Tool number** nastavuje číslo v řídicím systému stroje. Nula znamená pozici nástroje v seznamu nástrojů dokumentu, počítanou od jedné. Výslovně zadané číslo musí být mezi 1 a 99999. Stroj může uvádět nižší limit řídicího systému (`tooling.max_tool_number`, viz [Stroje](@/guide/check-and-post/machines.md)); každý postprocesor odmítne číslo nástroje, které jej překračuje. Číslo nástroje určuje slovo `T` ve výstupním programu a číslo délkového ofsetu, pokud je daný postprocesor používá. Nástroje importované z tabulky PathPilot `.csv` nebo Hurco `.TCM` si ponechají čísla v řídicím systému ze svého souboru (`T<n>`) a import je jeden krok, který lze vrátit zpět.

Dva různé nástroje nemohou mít stejné výslovně zadané číslo. Pozdější kontrola při postprocesingu zjistí také kolizi mezi výslovně zadaným číslem a automatickým číslem podle pozice v seznamu. Kontrola se týká nástrojů používaných na každém stroji, včetně nástrojů používaných v různých upnutích na tomto stroji. Před postprocesingem přiřaďte různá čísla, která odpovídají tabulce nástrojů skutečného stroje.

## Běžná odmítnutí

| Hlášení nebo stav | Akce |
| --- | --- |
| `the document has no tools to export` | Před exportem přidejte nástroj. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, nepodporovaná verze nebo nepodporované jednotky | Použijte platný soubor `.camtools`, PathPilot `.csv` nebo Hurco `.TCM`. Řádek 1 souboru PathPilot ponechte beze změny. |
| Nástroj je uveden dvakrát, nemá název nebo má neplatné rozměry | Opravte uvedený záznam. Velikosti musí být konečné a platné pro daný typ nástroje. |
| Typ nástroje Hurco nemá v CamCraft odpovídající druh nástroje | Odstraňte nebo převeďte uvedený nepodporovaný typ nástroje Hurco (například fréza na drážky pro pera, rybinová fréza nebo nástroj pro zpětné zahloubení). |
| `tool number T<n> is already '<other>'s` | Nejprve použijte režim **Replace library** nebo přečíslujte kolidující nástroj v dokumentu. |
| `nothing to import` | Každý importovaný nástroj už odpovídá dokumentu. Není potřeba žádná změna. |
| `replace would remove tool` | Ponechte tento nástroj v knihovně nebo přiřaďte uvedené operaci jiný nástroj. |
| Ponechané nebo importované těleso nepasuje | Opravte rozměry nebo umístění nástroje a tělesa. Import neprovede žádnou změnu. |
| Vazba chybí nebo je nejednoznačná | Doplňte požadované souřadné rámce a vyberte uvedené souřadné systémy cíle a kusu. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Použijte postprocesor Haas, který zapisuje levý závitník jako G74. U všech ostatních postprocesorů použijte pravý závitník nebo vyrobte závit jiným způsobem. |
| `would both post as T` | Přidělte oběma uvedeným nástrojům různá čísla v řídicím systému. |

Tyto kontroly nenahrazují měření, správnou tabulku nástrojů stroje ani [odladění programu](@/guide/fundamentals/proving-out.md).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
