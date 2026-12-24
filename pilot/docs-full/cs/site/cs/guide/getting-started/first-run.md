+++
title = "První spuštění"
description = "Okno, pás karet a první dráha nástroje."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Nejprve vyzkoušení v prohlížeči

Pokud má vydání na tomto webu verzi pro prohlížeč, [CamCraft v prohlížeči](@/app.md) ji otevře bez jakékoli instalace (vyžaduje prohlížeč s WebGL2: aktuální Chrome, Firefox, Edge nebo Safari), takže si můžete prohlédnout níže popsané okno; pokud ji nemá, odkazovaná stránka to uvádí a úvodní stránka říká, která z obou možností platí. Verze pro prohlížeč otevírá model nebo projekt pomocí výběru souborů v prohlížeči. Save a Save As projekt stáhnou. Post stáhne program, pokud je Output nastaveno na jeden sloučený program; jeden soubor pro každou operaci se odmítne. Seřizovací list, seznam nástrojů, STL obrobeného polotovaru a export knihovny nástrojů se také stahují jako soubory. Příkazy pro soubory, které vyžadují složku nebo dialog pro výběr, který prohlížeč zatím nemá (nedávné soubory, soubory motivů, soubory upínacích přípravků a knihovna přípravků a několik exportů, například kontrolní soubor Agie, DXF profilu a soubory držáků nástrojů), jsou zašedlé nebo se odmítnou s důvodem uvedeným na stavovém řádku. Pro skutečnou práci si nainstalujte [desktopové sestavení](@/guide/getting-started/install.md).

## Okno

Klávesové zkratky na této stránce jsou zapsány s klávesou Ctrl. V systému macOS místo ní stiskněte Cmd (Cmd+N, Cmd+O atd.): CamCraft je tam váže na klávesu Command.

- **Aplikační lišta** je tmavý pruh úplně nahoře. Vlevo je název CamCraft a nabídky **File**, **Edit**, **View**, **Operations**, **Window** a **Help**; potom rychlé akce **Save**, **Undo** a **Redo**, tlačítko **Home** (úvodní stránka, viz níže) a záložka otevřeného dokumentu s tlačítkem pro zavření. Vpravo jsou **Donate**, **Feedback**, **Help** a **Settings**. Každá nabídka se sestavuje ze stejné tabulky příkazů jako pás karet, takže příkaz je jen v jedné nabídce a řádek, který otevírá dialog, končí znaky "…". Nabídka **Operations** obsahuje Setups, Stock a Origin, jednu podnabídku pro každou sekci operací, Generate a dále Simulate, Paths a Deviate. Nabídka **View** má podnabídku **Panels** (zobrazení nebo skrytí podoken prohlížeče, vlastností, strojů a AI Chat, sestavy panelů, obnovení rozvržení) a podnabídku **Theme** (motivy, **Browse…** a režimy pro poruchy barvocitu). Když je okno příliš úzké, nabídky, které se do něj nevejdou, se přesunou pod nabídku **More**.
- **Pás karet** je karta pod aplikační lištou. Jeho záložky jdou v pořadí práce: **Setup**, jedna záložka pro každou sekci operací, kterou stroj dokáže provádět, **Simulate** a **Post**. Stroj pro frézování má Setup, 2D, 3D, Drill, Multi-axis, Simulate a Post; soustruh má Setup, Drill, Turn, Simulate a Post. Otevřením operace se vybere záložka její sekce. Každá skupina má svůj název pod tlačítky (na záložce Setup jsou to File, Setup, Edit a View; na záložce sekce Create, Toolpath, Inspect a Output; na Simulate Playback, Stock a View; na Post Output a File). Kliknutím na název skupiny otevřete nabídku všech příkazů skupiny. V okně o výšce alespoň 800 bodů mají tlačítka popisky; v nižším okně řádek zobrazuje jen ikony a tip každého tlačítka uvádí jeho příkaz. V úzkém okně se tlačítka zúží, potom se skupina sbalí do jednoho tlačítka a potom do nabídky **»** na konci řádku; žádný příkaz se nevypustí. Klávesami Left a Right se přechází mezi záložkami.
  - **Setup:** skupina File obsahuje {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (import modelu, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (projekt, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) a **Save As** (Ctrl+Shift+S). Skupina Setup obsahuje {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (posunutí počátku) a {{ <icon name="tools" /> }} **Tools**. Skupina Edit obsahuje **Undo** (Ctrl+Z) a **Redo** (Ctrl+Y). Skupina View obsahuje **Panels** a **Theme**. **Panels** zobrazuje nebo skrývá Browser, Properties, Machines a AI Chat. **Panel setups...** ukládá uspořádání panelů; **Reset layout** obnoví výchozí rozvržení.
  - **Režim stroje** (Milling – frézování, Turning – soustružení, Mill-turning – soustružení s frézováním) je jedno tlačítko vlevo v řádku záložek. Klikněte na něj a potom na řádek, čímž přepnete pracovní prostor.
  - **Záložky operací** závisejí na režimu stroje. Režim Milling (frézování) má **2D**, **3D**, **Drill** a **Multi-axis**; soustruh má **Turn**. Skupina Create obsahuje seznam operací. Kliknutím pravým tlačítkem na operaci ji připnete (nejvýše čtyři připnutí). Skupina Toolpath obsahuje {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) a **Delete**. Skupina Inspect obsahuje {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) a {{ <icon name="act-frame-all" /> }} **Frame** (F). Skupina Output obsahuje **Post** (Ctrl+P).
  - Záložka sekce zobrazuje své operace v řadě. Pokud je záložka příliš úzká, poslední se sbalí pod položku **More**, která je všechny vypíše. Zašedlá operace uvádí důvod ve své bublinové nápovědě.
  - **Simulate:** přehrajte dráhu nástroje pomocí **Simulate**, porovnejte obrobený polotovar pomocí **Deviate**, zobrazte **Paths** nebo scénu zarámujte pomocí **Frame**.
  - **Post:** {{ <icon name="act-post" /> }} **Post** zapíše program; **Save** a **Save As** uloží projekt.
  - **Search commands** je pole na pravém konci řádku záložek. Stiskněte **S** (když klávesnici nemá žádné textové pole) nebo na pole klikněte, napište část názvu, záložky, skupiny nebo cesty v nabídce a stisknutím Enter nebo kliknutím na řádek příkaz spusťte, ať je na kterékoli záložce. Příkaz, který právě nelze spustit, je v seznamu zašedlý.
  - **Fold** sbalí pás karet na řádek záložek, takže pohled získá místo po řádku příkazů; **Open** jej vrátí zpět. CamCraft si volbu zapamatuje pro příští spuštění.
- **Prohlížeč** zobrazuje obsah dokumentu: {{ <icon name="tree-part" /> }} modely, {{ <icon name="tree-setup" /> }} upnutí s jejich {{ <icon name="tree-stock" /> }} polotovarem, {{ <icon name="tree-machine" /> }} strojem, {{ <icon name="act-post" /> }} postprocesorem, {{ <icon name="tree-fixture" /> }} upínacími přípravky a {{ <icon name="tools" /> }} nástroji a také {{ <icon name="tree-op-group" /> }} operace.
  - Každý řádek operace má stavové slovo: **current**, **never** (dosud nevygenerováno), **stale**, **review**, **refused** (postprocesor ji odmítá) nebo **blocked**. Klidný řádek nebo řádek s upozorněním ukazuje své slovo na konci řádku; řádek ve stavu stale nebo review nebo řádek s varováními nese navíc značku varování. Řádek ve stavu refused nebo blocked nebo řádek, jehož generování selhalo, nese místo slova značku chyby a tlačítko "Show ... in Issues" (s názvem operace). Tlačítko otevře kartu Issues na příslušném řádku, kde je uveden důvod. Text zobrazený po najetí myší začíná stavovým slovem a druhem operace a obsahuje varování daného řádku.
  - Řádky se sbalují pomocí šipek a oko na řádku jej skryje nebo zobrazí. Přepínač na řádku upnutí z něj udělá aktivní upnutí. Přetažením operace změníte pořadí v programu: puštěním na horních 30 procent řádku ji zařadíte před tento řádek a puštěním na zbytek za něj.
  - Ve stromu funguje klávesnice: šipkové klávesy procházejí řádky, Left a Right sbalují a rozbalují, Enter otevře řádek stejně jako kliknutí a F2 přejmenuje skupinu modelu.
  - Nástroje dokumentu patří do okna **Tool library** – buňka Tools na pásu karet nebo nabídka View tohoto prohlížeče: okno vypisuje každý nástroj a umožňuje jej otevřít, upravit a odstranit. Pod upnutím **Tools in this setup** vypisuje nástroje, které používají operace tohoto upnutí, s jejich čísly nástrojů.
  - Když upnutí nemá žádný stroj, řádek Machine zobrazuje **not set** se značkou varování; kliknutím se otevře stránka stroje.
  - Dokud program nemá žádnou operaci, nápověda u dolního okraje prohlížeče zobrazuje "Setup first: machine, stock and work zero, then the operations in program order." (Nejprve upnutí: stroj, polotovar a počátek obrobku, potom operace v pořadí programu.)
  - Stejný stav, počet varování a počet odmítnutí postprocesorem se zobrazují v pásu Properties, v pilulkách, na řádku prohlížeče a na stavovém řádku. Operace, kterou postprocesor odmítá, nikdy neukazuje "OK" ani "up to date".
- **Podokno vlastností** zobrazuje stránku toho, co jste vybrali. U nástroje zobrazuje nastavení daného nástroje; procházení knihovny nástrojů probíhá v samostatném okně **Tool library** (viz [Nástroje](@/guide/set-up/tools.md)).
- **Zobrazovací plocha** ukazuje model, polotovar, dráhy nástrojů a simulaci. Je to místo, které nechávají volné karty prohlížeče a vlastností, a vykresluje se pod nimi. Nemá lištu záložek.
- **Zprávy** se zobrazují jako malá oznámení vpravo dole v zobrazovací ploše. Běžná zpráva po několika sekundách zmizí; odmítnutí nebo varování zůstane, dokud je nezavřete. Odmítnuté zpracování postprocesorem a neúspěšný import zůstávají také na kartě **Issues**.
- **Stavový pruh** dole zobrazuje vpravo tři štítky: **jednotky**, **posunutí počátku**, které používá postprocesor daného upnutí (například G54 nebo `preset 1` u postprocesoru pro Heidenhain), a **postprocesor**. Najetím myší na štítek zjistíte, co to je. Pruh nezobrazuje počet operací. **Regenerate all stale** běží na pozadí s kartou průběhu a tlačítkem **Cancel** a okno zůstává použitelné.

### Karty, sbalování a pilulky

Prohlížeč, podokno vlastností a ostatní podokna jsou karty se zaoblenými rohy, malou mezerou mezi sebou a jemným stínem. Pracovní prostor běží na hostiteli panelů ze SolidCraft: kartu můžete otevřít, zavřít, sbalit, změnit její velikost, naskládat ji a nechat ji plovoucí a rozvržení můžete uložit jako sestavu panelů (**View > Panels**). Sestavy panelů uložené starším sestavením se při načtení převedou. Sestava, kterou nelze převést, se odmítne s uvedením jejího názvu a zůstane výchozí rozvržení; načtení nikdy nepřepisuje uložený soubor, takže starší sestavení jej stále může přečíst.

Když sbalíte boční kartu, zůstane na svém místě jako pruh se záhlavím: úchyt, název se stavem vypsaným textem a šipka pro rozbalení, nahoře ve svém sloupci a v šířce otevřené karty. Zbytek sloupce připadne pohledu. Jedním kliknutím na šipku se karta znovu otevře na stejném místě a ve stejné velikosti. Kliknutím ani tažením na sbaleném pruhu se v pohledu nic nevybere ani se pohled neotáčí. Sbalení je stav zobrazení: není to příkaz a do historie Undo nic nepřidává.

### Ve výřezu

- **Pilulka Display** dole uprostřed je panel nástrojů výřezu. Obsahuje **Display** a ve výchozím stavu také ovládací prvky pohledu: pohled zepředu, shora, zprava a izometrický, otáčení pohledu, posouvání pohledu, přibližování a zobrazení všeho. Dráhy nástroje a přepínač drátového zobrazení na výchozím panelu nejsou. Dráhy nástroje zobrazíte pomocí **Paths** ve skupině Inspect na pásu karet a drátový vzhled zvolíte v nabídce Display pod **Display mode**. Obě tlačítka můžete na panel vrátit. Kliknutím pravým tlačítkem na panel nástrojů nebo otevřením **Settings > Viewport toolbar** můžete přidat tlačítko (další pohledy, projekce, dráhy nástroje, drátové zobrazení, Generate, Simulate, Post), některé odebrat, posunout ho doleva nebo doprava nebo obnovit výchozí tlačítka. Na panel se vejde nejvýše 12 tlačítek. Tato volba se ukládá pro vás, ne do projektu. Ostatní nástroje (Move, Rotate, výběr skrz, Orbit, Pan, Zoom, osy světa, projekce) jsou v nabídce Display, ve skupině **Tools** v její horní části. V úzkém pohledu se pilulka zmenší na samotné tlačítko Display a jeho nabídka uvádí tlačítka panelu nástrojů jako řádky. Zůstává viditelná až do velikosti pohledu 128 bodů na šířku a 260 bodů na výšku; pod touto velikostí pohled nezobrazuje žádnou pilulku ani pohledový kompas.
- **Measure features** (řádek skupiny **Look at** v nabídce Display, klávesa **I** nebo **Measure** v Search commands) otevře panel **Measure**. Dokud je nástroj zapnutý, je tento řádek zaškrtnutý; jeho volbou nebo opětovným stisknutím **I** nástroj zavřete. Klikněte na plochu, hranu nebo bod součásti, upínacího přípravku nebo polotovaru: jeden výběr načte daný prvek (výšku, obsah a normálu plochy, průměr a hloubku díry, délku hrany, X Y Z bodu) a druhý výběr přidá dX, dY, dZ, přímou vzdálenost a u dvou rovnoběžných rovinných ploch i mezeru mezi nimi. Odečty jsou v souřadném systému obrobku aktivního upnutí (výchozí) nebo ve World a uvádějí, jak přesná je síť modelu. Měření nic nemění a nepřidává žádný krok zpět. Přes MCP poskytuje stejné odečty `measure`.
- **Řádek s nápovědou** pod pilulkou uvádí aktivní vstup. V klidu vypisuje akce myši. Gesto na dotykové obrazovce ukazuje klepnutí, otáčení pohledu jedním prstem, posouvání dvěma prsty a přibližování sevřením prstů. Gesto na přesném touchpadu ukazuje posouvání a přibližování sevřením prstů. Během tažení řádek uvádí také režim kamery.
- **Legenda výšek** vlevo nahoře uvádí výšky otevřené operace, každou s její barvou a hodnotou. Výška v Z se v pohledu zobrazí jako plochá rovina. U operace s rotační osou se výška, která je poloměrem, zobrazí jako průhledný válec kolem osy otáčení a její hodnota začíná písmenem "R".
- **Legenda typů pohybu** vlevo nahoře uvádí druhy pohybu na drahách nástroje, které pohled zobrazuje (pracovní posuv, zanoření, rychloposuv), každý s barvou jeho dráhy. Zobrazuje se, když jsou zobrazeny dráhy, a na záložce Simulate. Dokud je otevřená skupina Heights některé operace, ustupuje legendě výšek, takže tyto dvě karty nikdy nejsou zobrazeny současně.
- **Směrové šipky** na dráze jsou malé vyplněné šipky v druhé barvě (na tmavém výřezu modrozelené). Jejich velikost zůstává při každé úrovni přiblížení přibližně stejná a dlouhá dráha má na dlouhý úsek pracovního posuvu jednu šipku.
- **Pohledový kompas** vpravo nahoře v pohledu má šest hrotů os. Kliknutím na hrot se podíváte podél dané osy; dalším kliknutím na něj se podíváte z opačné strany. **Home** zobrazí celou scénu a tažením po kompasu se pohled otáčí. Izometrický pohled je tlačítko **Iso** na panelu nástrojů. Popisek pod kompasem uvádí aktivní posunutí počátku a pohled.
- **Výchozí pohled** směřuje ze strany obsluhy, zepředu a shora (+X, -Y, +Z).
- **WCS page** uvádí v textu, který se zobrazí po najetí myší na zašedlé tlačítko otočení o čtvrt otáčky, proč je zašedlé. Řádky Flip X, Flip Y a Flip Z vypadají jako tlačítka.

### Vzhled a kontrast

Rozhraní používá paletu SolidCraft, písma IBM Plex a jeho pravidlo kontrastu: na vestavěných motivech má základní text kontrast alespoň 4.5:1 a vedlejší popisky alespoň 3:1. Záložka otevřené operace a aktivní primární tlačítka používají tmavší zvýrazňovací výplň, aby jejich popisky toto pravidlo splňovaly. Pilulka **Donate** je obyčejný ovládací prvek lišty aplikace ve vlastním odstínu lišty, takže **Generate** zůstává jedinou primární akcí. Varování, chyby a úspěšné výsledky si ponechávají své vlastní barvy. Okna, dialogy a nabídky mají tenký okraj, zaoblenější rohy a stín a formulářové ovládací prvky (zaškrtávací políčka, tlačítka, rozbalovací seznamy, číselná pole) pocházejí z použité sady prvků; číselné pole, které opustíte bez psaní, si ponechá svou přesnou hodnotu.

Po najetí myší na kterékoli tlačítko pásu karet se dočtete, co dělá. Zašedlá operace uvádí důvod ve své bublinové nápovědě, například "No tool yet - add one (Setup > Tools)" (zatím žádný nástroj, přidejte ho) nebo "No stock yet - set up stock first (Setup > Stock)" (zatím žádný polotovar, nejprve ho nastavte).

Všechny klávesové zkratky a gesta myší pro Windows, Linux a macOS najdete na stránce [Klávesnice a myš](@/guide/getting-started/keyboard-and-mouse.md).

### Úvodní stránka

Když spustíte CamCraft bez zadaného souboru a je zapnuta volba **Reopen the last project at start** (Settings > Appearance), znovu otevře projekt, který byl otevřený při posledním řádném ukončení. Jinak místo panelů zobrazí úvodní stránku. Stránka uvádí vaše nedávné projekty od nejnovějšího. Kliknutím na projekt ho otevřete. Soubor projektu, který už na svém místě není, je zašedlý a označený **(missing)**; po najetí myší uvidíte, kde byl. Na stránce jsou také **Open project…**, **New project** a **Back to the project**.

Tlačítko **Home** na liště aplikace stránku kdykoli znovu zobrazí. Chcete-li se vrátit k dokumentu, stiskněte ho znovu nebo zvolte **Back to the project**. Stránka se sama zavře, když se dokument změní, například když se otevře projekt. Pokud máte neuložené změny, otevření projektu z této stránky se nejprve zeptá, stejně jako každé otevření projektu. Pás karet zobrazuje číslo verze, když je na něj místo.

### Otevření ukázkového projektu

Balíček vydání obsahuje ukázkové projekty ve složce `examples` vedle programu. Ve skupině File na záložce **Setup** zvolte {{ <icon name="file-import" /> }} **Open**, potom **Open example** a vyberte projekt. Seznam zobrazuje soubory projektů (`.cc` a `.camproj`) z této složky seřazené podle názvu. Pokud složka žádný neobsahuje, položka má text **No example projects**. Když složka chybí a také v sestavení pro prohlížeč, tato položka se nezobrazuje. Pokud máte neuložené změny, otevření ukázky se nejprve zeptá, stejně jako každé otevření projektu.

### Otevření souboru z příkazového řádku

Spustitelný soubor desktopové aplikace přijímá na příkazovém řádku jeden soubor:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Soubor modelu se importuje; soubor projektu se otevře. Cestu mohou doprovázet volby. Nečitelný soubor, neznámá přípona nebo více cest k souborům vyvolají stavovou zprávu `open refused` a zůstane prázdný projekt. Podporované přípony a rozdíl oproti nástroji bez grafického rozhraní popisuje stránka [Příkazový řádek](@/guide/automate/cli.md#open-a-file-in-the-window). Otevření bez grafického rozhraní u projektu, jehož propojený soubor modelu se od posledního uložení změnil, projekt přesto otevře: změněný soubor se znovu importuje a otevření se nepovažuje za neúspěšné.

### Co uvidíte po otevření dokumentu

Při otevření dokumentu se kamera nastaví na otevřenou součást a polotovar, takže se pohled otáčí kolem součásti, a ne kolem cíle předchozího pohledu. Stisknutím F můžete pohled kdykoli znovu přizpůsobit. U soustruhu je ve výřezu osa vřetena vedena zleva doprava a příčný suport je nahoře (mill-turn, tedy soustruh s poháněnými nástroji, si ponechává frézovací pohled). Tím se mění pouze pohled, ne posunutí počátku ani program vytvořený postprocesorem.

### Oznámení o aktualizacích

Desktopová aplikace při spuštění kontroluje GitHub Releases, nejvýše jednou za 24 hours. Když najde novější verzi, na pásu karet se zobrazí **Update available: vX.Y.Z**. Po výběru se v prohlížeči otevřou poznámky k vydání. Chcete-li kontrolu při spuštění vypnout, zrušte zaškrtnutí **Check for updates** v **Settings**.

### O aplikaci

**Settings** obsahuje oddíl **O aplikaci**: co je CamCraft, odkazy na správce a repozitář, **Version**, **Build time** a **Source commit** daného sestavení, odkazy na oznámení třetích stran a licenci CamCraft a seznam **Contributors** s veřejnými přihlašovacími jmény na GitHubu. Seznam je uložen v sestavení a zobrazuje se i offline; sestavení bez něj to uvede. Boti, správce a přihlašovací jména na seznamu vyřazených (opt-out) se neuvádějí. CamCraft je nezávislý na společnosti Autodesk, která vlastní ochrannou známku HSMWorks.

### Motivy a čtečky obrazovky

Pás karet, popisky jeho skupin, karty operací a strom prohlížeče přebírají velikosti a barvy z motivu, takže text i symboly jsou dobře čitelné v motivu Horizon Day i Teal Night. Řádky prohlížeče, jejich přepínače viditelnosti (ikony oka) a řádky místní nabídky mají popisky pro usnadnění přístupu, takže je čtečka obrazovky nebo automatizovaný test může pojmenovat.

Seznam motivů na stránce **Appearance** v **Settings** uvádí nejprve **Dark** a **Light** a potom vestavěné motivy vzhledu SolidCraft, například Nord, Gruvbox, Tokyo Night a SolidCraft 95. Krátké seznamy motivů (**View > Theme** a tlačítko motivu na pásu karet) končí položkou **More themes…**, která tuto stránku otevře. Motiv mění okna, nabídky a panely; 3D zobrazení si ponechává pozadí motivu Dark nebo Light, takže dráhy nástroje, pohyby a varování jsou ve všech motivech čitelné stejně. **Browse…** načte soubor motivu ve vlastním formátu CamCraft nebo ve formátu motivů SolidCraft. Motiv, který nelze v aktivním režimu barevného vidění přečíst, je už při výběru odmítnut s uvedením jeho názvu ("theme not selected: ...") a nic se nezmění.

### Tloušťka čar a vyhlazování hran

Na liště aplikace otevřete **Settings** a potom vyberte **Graphics**, kde nastavíte, jak se vykresluje zobrazovací okno:

- **Line width** (1, 1.5, 2 nebo 3 pt; výchozí je 1.5) nastavuje tloušťku drah nástroje, výškových rovin, obrysů a os. Tyto čáry mají vždy vyhlazené hrany.
- **Anti-aliasing** (Off, 2x nebo 4x; výchozí je 4x) vyhlazuje hrany modelů a polotovaru. Volba 4x spotřebuje nejvíce grafické paměti; na pomalém integrovaném grafickém čipu nastavte nižší hodnotu. Počet, který grafické zařízení nenabízí, se zobrazí, ale nelze jej zvolit.

Obě volby se uchovají pro příští spuštění.

Okno **Settings** má vlevo seznam stránek a vyhledávací pole, které najde nastavení na kterékoli stránce. Volba se projeví ihned, ale uloží se až po kliknutí na **Apply** nebo **OK**. **Cancel** nebo klávesa Esc vrátí všechny změny zpět. **Restore page defaults** vrátí otevřenou stránku na výchozí hodnoty. Nastavení nejsou součástí historie vracení změn.

## Karta Issues

**Issues card** je okno s informacemi a chybami pod zobrazením modelu. Je to karta hostitele panelů stejně jako ostatní, takže ji můžete ukotvit, sbalit a nechat plovoucí. V novém rozložení je na začátku zavřená a zavřená karta se zobrazuje jako štítek. Její řada záložek má tři záložky: **Issues** s počtem otevřených problémů; **Jobs** s počtem běžících a čekajících generování; a **Checks**. Karta se otevírá na záložce Issues.

### Issues

Záložka Issues má jeden řádek pro každý otevřený problém. Každý řádek je karta hlášení: jeho nadpisem je příčina v jedné větě, podnadpisem slovo označující úroveň (failed, stale, review nebo note) a má jedno tlačítko pro nápravu. Rozbalením řádku zobrazíte podrobnosti; **Copy details** zkopíruje celou příčinu a příčina je také v textu, který se zobrazí po najetí myší na řádek. Tlačítko **Report** na kartě otevře okno pro nahlášení problému. Její tlačítko **Delete** nic nemaže: problém zmizí, až je odstraněna jeho příčina, a stavový řádek to uvádí. Řádky se selháním jsou na prvním místě a číslo na záložce udává počet všech řádků.

| Příčina | Tlačítko | Co dělá |
|---|---|---|
| Nástroj se pro operaci nehodí | **Choose tool** | Otevře stránku operace na řádku Tool (nástroj) |
| Postprocesor operaci odmítá | **Show warnings** | Otevře stránku operace |
| Poslední generování operace selhalo (uložený stav Failed, viz [Jak číst odmítnutí](@/guide/reference/refusals.md)) | **Regenerate** | Znovu vygeneruje operaci stejně jako její tlačítko Generate |
| Je otevřené okno **Post refused** | **Show refusal** | Přenese toto okno do popředí |
| Dráha nástroje je neaktuální | **Regenerate** | Znovu vygeneruje operaci stejně jako její tlačítko Generate |
| Operace má varování, která je třeba přečíst | **Show warnings** | Otevře stránku operace |
| Operace má pouze poznámky k nájezdu | **Show warnings** | Otevře stránku operace |
| Upnutí nemá přiřazený stroj | **Choose machine** | Otevře stránku Machine daného upnutí |

Operace, která nebyla nikdy vygenerována, nemá žádný řádek; prohlížeč ji zobrazuje jako **never**. Řádky čtou stejný stav operace jako prohlížeč, pruh Properties a stavový řádek, takže si tato čtyři místa nikdy neodporují. Karta je jediné místo, které sděluje důvod selhání: neúspěšné generování otevře kartu na příslušném řádku a pruh i řádek v prohlížeči na něj odkazují. Řádek s odmítnutím zůstane i po úpravě dokumentu a doplní se o text "The document has changed since." (dokument se od té doby změnil). Řádek zmizí, když postprocesing proběhne úspěšně, když zavřete okno **Post refused** nebo když otevřete či založíte jiný dokument.

### Jobs

Záložka Jobs má jeden řádek pro běžící generování: operaci, dobu, po kterou běží, jak daleko pokročilo (v procentech, nebo jako krok, pokud generátor neudává celkový počet), ukazatel průběhu a **Cancel**. Také každá čekající úloha má řádek s tlačítkem **Cancel**. Tlačítko Cancel na řádku zastaví pouze danou úlohu a fronta pokračuje; **Cancel generation** v překryvné vrstvě zobrazení stále zastaví běžící úlohu a zruší frontu. Pod nimi záložka uvádí neúspěšné a odmítnuté operace (u každé je "see Issues" (viz Issues)), selhání, které nezaznamenává žádný stav operace, s celou jeho příčinou, a nedávno dokončená a zrušená generování. Popisek záložky počítá neúspěšné a odmítnuté zvlášť, například "Jobs 0 · 1 failed". Běžící postprocesing má první řádek.

### Checks

Záložka Checks má tři řádky: **Collision**, **Machine travel** a **Fixture**. Každý udává stav passed (prošlo), failed (neprošlo) nebo did not run (neproběhlo). Kontrola projde pouze tehdy, když má každá operace aktuální dráhu nástroje a nic nebylo nalezeno; jinak neproběhla a uvede, kolik jich je. Bez stroje kontrola pojezdů a kontrola upínacího přípravku neproběhly. Řádek Fixture počítá svá tělesa. Pokud nenajde žádnou kolizi a některé těleso přeskočí, zobrazí **partly checked** a "Not checked: ghost (no geometry to read)." (Nezkontrolováno: ghost (žádná geometrie k načtení).) Neúspěšná kontrola se zobrazí v popisku záložky ("Checks · 1 failed"). Kontrolní podmínka před postprocesingem platí i nadále.

### Štítek Issues

Když kartu sbalíte nebo zavřete, změní se na **Issues pill** vlevo dole v zobrazení. Na štítku je text "Issues" a za ním symbol a počty jako text, například "1 failed · 1 note". Otevřené okno **Post refused** se počítá zvlášť jako "refused" (odmítnuto), takže počet "failed" (selhalo) odpovídá neúspěšným a odmítnutým operacím ve štítku prohlížeče. Jedním kliknutím na štítek kartu znovu otevřete. Zavírací tlačítko štítku jej nevymaže ("Issues cannot be cleared" (problémy nelze vymazat)): problémy zmizí, až budou odstraněny jejich příčiny.

<a id="a-first-toolpath"></a>

## První dráha nástroje

1. **Importujte model.** Klikněte na {{ <icon name="folder-open" /> }} **Model** a vyberte soubor STL, OBJ nebo STEP. Pokud má importovaná síť díry, je na stránce modelu **Repair mesh**, které sloučí vrcholy, vyplní díry a ohlásí, co změnilo. Uzavřené skořepiny STL a OBJ s orientací ploch dovnitř se při importu obrátí ven, takže kontroly jejich objemových těles používají vnější stranu součásti. Uzavřená skořepina STEP, v jejíž síti chybějí stěny, se může načíst jako **Incomplete** pro prohlížení a přípravu upnutí. Její stránka díru pojmenuje; každou operaci na ní postprocesor odmítne. Exportujte znovu bezvadný model nebo importujte STL; zvýšení limitu počtu plošek chybějící stěny neopraví.
2. **Nastavte polotovar.** Klikněte na {{ <icon name="tree-stock" /> }} **Stock**. Polotovarem je kvádr, válec nebo kopie modelu.
3. **Umístěte posunutí počátku.** Klikněte na {{ <icon name="tree-wcs" /> }} **Origin** a nastavte souřadný systém obrobku (WCS), v němž je program zapsán.
4. **Přidejte nástroj.** Klikněte na {{ <icon name="tools" /> }} **Tools** a potom na **New tool…**. Vyplňte typ a velikost frézy a potom zvolte **Add tool**. Držáky, čísla nástrojů a import a export knihoven `.camtools` popisuje stránka [Nástroje a knihovny nástrojů](@/guide/set-up/tools.md).
5. **Přidejte operaci.** Vyberte některou ze skupiny operací, například {{ <icon name="op-face" /> }} **Face** na kartě **2D**. Její stránka se otevře se záložkami: Geometry, Heights, Passes, Lead in / Lead out, Feeds (a u několika druhů Machine). Daný druh zobrazuje jen záložky, pro které má nastavení.
6. **Vygenerujte dráhu.** Klikněte na {{ <icon name="act-generate" /> }} **Generate** v dolní části stránky. **Apply** potvrdí upravená nastavení bez generování; **Clear toolpath** odstraní dráhu, ale operaci ponechá.
7. **Zkontrolujte výsledek.** Pomocí {{ <icon name="act-simulate" /> }} **Simulate** přehrajete program na polotovaru a pomocí {{ <icon name="tree-stock" /> }} **Deviate** porovnáte obrobený polotovar s modelem.
8. {{ <icon name="device-floppy" /> }} **Save** uložíte projekt (`.cc`) a {{ <icon name="act-post" /> }} jej [postprocesujete](@/guide/check-and-post/posting.md).

Další úlohy: [Běžné pracovní postupy](@/guide/getting-started/workflows.md).

Kompletní první součásti, každá na jednom stroji: [Vaše první součást na routeru](@/guide/getting-started/first-router-part.md) (zakázka z deskového materiálu na routeru) a [Vaše první součást ve 4 osách](@/guide/getting-started/first-4axis-part.md) (indexované obrábění 3+1 na stroji Tormach 770MX s microARC 4). Na stejném stroji [Váš první program pro plynulé 4osé obrábění](@/guide/getting-started/first-continuous-4axis-part.md) postprocesuje a jako řez naprázdno provede program, který během pohybů posuvovou rychlostí otáčí osou A.

## Zpět

Každá změna dokumentu je příkaz, takže klávesami Ctrl+Z a Ctrl+Y (Cmd+Z a Cmd+Y v macOS) procházíte importy, polotovar, nástroje, nastavení operací a upnutí. Změny motivu, pohyb zobrazením, najetí myší a poloha přehrávání simulace nejsou součástí historie.

Před importem modelu si přečtěte [Jednotky a souřadnice](@/guide/reference/units-and-coordinates.md): soubor STL nebo OBJ nemá žádnou jednotku a 25.4násobnou chybu lze snadno přehlédnout.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
