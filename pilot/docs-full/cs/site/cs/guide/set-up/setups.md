+++
title = "Upnutí"
description = "Polotovar, posunutí počátku, stroje, postprocesory a upínací přípravky pro každé upnutí."
weight = 1
aliases = ["guide/setups/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Upnutí obsahuje polotovar, posunutí počátku, stroj, postprocesor, upínací přípravky a nástroje pro jedno sevření obrobku. **Create first setup** (Setup > Setups) udělá z polotovaru a posunutí počátku dokumentu explicitní upnutí. **New setup** přidá další. Prázdné upnutí bez zděděného stroje použije stroj nastavený v knihovně strojů (Machines Library) pomocí **Set as default**. Neúspěšné a potlačené operace se počítají. **Issues** vysvětluje přeskočená nebo odmítnutá výchozí nastavení, dokud je upnutí v otevřeném projektu a nemá stroj.

## Upnutí v prohlížeči

Každé upnutí se zobrazuje v prohlížeči. Kliknutím na vlastní řádek upnutí {{ <icon name="tree-setup" /> }} otevřete jeho stránku **Settings**: zda je to aktivní upnutí, odkud pochází jeho polotovar, jak je součást vyrovnána a jaké označení souřadného systému obrobku zapisuje postprocesor. Pod ním jsou řádky upnutí:

- {{ <icon name="tree-wcs" /> }} **WCS:** posunutí počátku daného upnutí.
- {{ <icon name="tree-stock" /> }} **Stock:** polotovar daného upnutí.
- {{ <icon name="tree-op-group" /> }} **Operations:** operace daného upnutí.
- {{ <icon name="tree-machine" /> }} **Machine:** stroj daného upnutí. Může se řídit strojem dokumentu, nebo mít vlastní. **Load machine (.mch)** načte soubor stroje. V prohlížeči vydrží soubor stroje nebo postprocesoru, který načtete, po dobu relace a v seznamech je označen **(this session)**. Načtení souboru, jehož název stroje je již obsazen, ale s jiným textem, je odmítnuto a původní soubor zůstane k dispozici. Jednotlivý soubor stroje nebo postprocesoru větší než 32 MiB je odmítnut ještě předtím, než ho prohlížeč přečte. U stroje, který otáčí obrobkem na rotační ose, tato stránka také udává počátek souřadného systému obrobku daného upnutí vzhledem ke středu otáčení rotační osy, který postprocesor potřebuje: viz [Vykývnutí při indexování](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** postprocesor, se kterým upnutí zapisuje výstup: vestavěný postprocesor, nebo **Load post (.cps)** pro váš vlastní skript.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** svěráky, upínky a další upínací prvky, importované nebo umístěné z knihovny upínacích přípravků. Viz [Upínání obrobku a upínací přípravky](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** nástroje, které používají operace daného upnutí, v pořadí výměny.

![Přehled upnutí v programu CamCraft se stromem prohlížeče, součástí, obrysem polotovaru, posunutím počátku a vygenerovanými dráhami nástroje 2D](../../../images/guide/setup-overview.png)

## Skupiny v prohlížeči

Modely lze v prohlížeči uspořádat do trvalých **skupin modelů**. Skupina má stálý klíč (`ModelGroup1`, `ModelGroup2`, ...), který se nikdy nemění, a zobrazovaný popisek, který můžete přejmenovat. Model patří nejvýše do jedné skupiny a skupina neobsahuje žádnou geometrii: nikdy není zdrojem operace a nemění polotovar, simulaci ani postprocesovaný výstup.

Klikněte pravým tlačítkem na model a v části **Group** zvolte **Add to group…** (nabízí **New model group…** a existující skupiny), **Move to group…** nebo **Remove from group**. Kliknutím pravým tlačítkem na řádek skupiny vyvoláte **Rename**, **Add models…**, **Hide group** nebo **Show group** a **Delete group (keep models)**. Řádek skupiny otevře stránku Model Group; vybere skupinu, nikoli její členy. Rozbalovací přepínač na řádku zobrazí nebo skryje členy. **Hide group** skryje členy v zobrazení nad rámec vlastní ikony oka každého modelu, takže model, který jste měli skrytý, zůstane skrytý i po opětovném zobrazení skupiny. Odstraněním skupiny se její modely zachovají a vrácení odstranění modelu ho vrátí na jeho místo ve skupině.

Skupiny se ukládají do souboru projektu a soubor bez skupin se nemění. Nástroje MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` a `remove_model_from_group` dělají totéž co prohlížeč, každý jako jeden krok zpět. Transformace skupin, kopie, pole a vnořené skupiny nejsou součástí tohoto vydání.

<a id="place-a-dxf-profile"></a>

## Umístění profilu DXF

Výkres DXF je profil na polotovaru jednoho upnutí, ne objemový model. Nejprve vytvořte polotovar. Na stránce **Stock** otevřete **DXF profiles** a zvolte **Add DXF profile…**. V desktopové aplikaci můžete také přetáhnout jeden soubor `.dxf` do okna a importovat ho tak na polotovar aktivního upnutí. Přetažení bez polotovaru je odmítnuto: "make a stock first (Setup > Stock)" (nejprve vytvořte polotovar). Přetažení v prohlížeči je odmítnuto; pro tento postup použijte desktopovou aplikaci.

Automatizační příkazy `import_dxf` (MCP) a `cam.importDxf(path, { setup, units, join_tol, name })` (skript) ho umístí na horní stranu polotovaru do počátku polotovaru. U polotovaru tvaru kvádru a válce je tímto počátkem střed v rovině XY. Přesunutý polotovar nebo polotovar se změněnou velikostí nese svůj profil s sebou.

Každý řádek profilu má **Profile X**, **Profile Y** a **Profile angle (deg)**. Volbou **Place profile** použijete umístění, volbou **Hide profile** nebo **Show profile** změníte viditelnost a volbou **Delete profile** profil odstraníte. Například X 10 mm, Y 5 mm a úhel 90 umístí výkres 10 mm napříč a 5 mm podél plochy polotovaru, otočený o čtvrt otáčky. Automatizačním ekvivalentem je `move_dxf_profile`. Profil zůstává na této ploše; nemá nezávislý pohyb v ose Z. Import, umístění a odstranění lze vrátit zpět; skrytí je jen stav zobrazení.

Výkres bez jednotek čeká v části **DXF units**, která ukazuje jeho šířku a výšku v obou výkladech. Zvolte **Millimeters** nebo **Inches** podle jednotek, ve kterých byl výkres zamýšlen. **Cancel** neumístí nic; CamCraft jednotky nikdy neodhaduje. Automatizace import odmítne, dokud nejsou jednotky zadány. Přečtěte si v souhrnu importu přeskočené položky DXF.

Dvě vady výkresu už nezpůsobí ztrátu celého obrysu. Opakovaný vrchol křivky polyline (segment nulové délky) se přeskočí a v souhrnu importu se započítá jako "zero-length polyline segment" (segment křivky polyline nulové délky), zatímco dříve vedl k odmítnutí výkresu. Úsečka nebo oblouk, jejichž konce leží od sebe v mezích tolerance spojení, se odmítne samostatně a hlášení je jmenuje. Jejich sousedé se spojí jen tam, kde jejich vlastní konce leží v mezích tolerance, takže zbytek uzavřeného obrysu si zachová smyčku a širší mezera zůstane otevřená.

**Úprava řetězců profilu.** Každý řádek profilu DXF nebo SVG na stránce Stock (polotovar) má dvě akce, které jsou stejnými vratnými příkazy jako nástroje MCP. Zaškrtněte řetězce, zadejte cílovou hladinu a zvolte **Move chains to layer**: nový název hladiny tuto hladinu vytvoří. **Split into parts** rozdělí profil na jeden profil pro každou součást. Odmítnutí ("DXF profile chains not moved: ..." nebo "DXF profile not split: ...") se zobrazí na stránce a nic nezmění: například prázdný název hladiny, žádný zaškrtnutý řetězec nebo profil o jedné součásti.

Import DXF rozkládá bloky. Každý INSERT umístí úsečky, oblouky, kružnice, splajny a elipsy svého bloku. Umístění může blok posunout, otočit, změnit jeho měřítko a zrcadlit ho a může ho opakovat v řadách a sloupcích. Vnořené bloky se čtou do 8 úrovní. Nestejná měřítka a také splajny a elipsy v každé umístěné velikosti se převádějí na tečné oblouky s odchylkou do 1 µm. Blok, který obsahuje sám sebe, chybějící blok a příliš mnoho kopií se odmítnou a hlášení je jmenuje. Poškozený soubor, který skrývá záznam MPOLYGON nebo záznam 3D plochy v sekci bez geometrie, se odmítne, místo aby se načetl s vynecháním tohoto záznamu.

**Podporované operace:** 2D Contour (obrys), 2D Chamfer (zkosení), Trace a Engrave lze generovat z celého profilu nebo z vybraných řetězců či hladin. Zkosení (Chamfer) vyžaduje uzavřené řetězce. 2D Pocket, 2D Adaptive a 2D Offset (ofset) vyžadují vybrané uzavřené řetězce nebo hladiny a celý profil jako zdroj odmítnou. Drážka (Slot) a trochoidální drážka (Trochoidal slot) vyžadují jeden vybraný řetězec; Wire Contour (obrys) vyžaduje jeden vybraný uzavřený řetězec. Každý druh si zachovává vlastní kontroly nástroje, polotovaru a geometrie. Ostatní druhy generování z profilu odmítnou a hlášení je jmenuje. Zbývající omezení frézování najdete v části [Profily DXF](@/guide/operations/operations-2d.md#dxf-profiles). Operace 3D potřebuje objemový model. Výšky vztažené k horní a spodní straně modelu nemají u profilu žádnou hodnotu; použijte reference na polotovar nebo pevné reference.

**Nekompatibilní změna souboru:** profily vyžadují formát projektu verze 71 nebo novější. Sestavení, které čte pouze verzi 70 nebo starší, novější soubor odmítne, místo aby otevřelo upnutí bez jeho profilů. Pokud se potřebujete vrátit ke staršímu sestavení, uschovejte si starší kopii.

## Napsaný text jako obrysové tvary

Obrysový text vytváří uzavřené tvary písmen v písmu **TrueType**. Liší se od jednočárových tahů používaných pro gravírování textu. Vnitřní smyčka písmene, například otvor v O, zůstává otvorem. Tvary jsou v projektu uloženy jako profil na horní straně polotovaru daného upnutí; k opětovnému otevření tohoto profilu není písmo potřeba.

V desktopové aplikaci zatím není dialog pro obrysové fonty ani výběr fontu. Nejprve vytvořte polotovar a potom pomocí [agenta MCP](@/guide/automate/mcp.md) připojeného k aplikaci zavolejte `insert_outline_text`. Například níže uvedené argumenty nástroje umístí levý konec účaří 10 mm napříč a 5 mm podél horní strany polotovaru od jejího počátku. Cestu k fontu nahraďte souborem v počítači, na kterém běží CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` je výška verzálek fontu v mm, od 0.5 do 1000. `angle` otáčí účaří proti směru hodinových ručiček ve stupních při pohledu shora. `letter_spacing` přidává mezi písmena mezeru v mm. Použijte soubor `.ttf` nebo soubor `.otf` s obrysy TrueType. Obrysy CFF, kolekce fontů, chybějící znaky, křížící se nebo dotýkající se obrysy a prázdný text jsou odmítnuty a hlášení je jmenuje. Upnutí musí mít polotovar.

Výsledek se zobrazí spolu s ostatními **DXF profiles** na stránce Stock. K jeho přesunutí použijte **Profile X**, **Profile Y**, **Profile angle (deg)** a **Place profile** podle popisu výše. Vložení je jeden krok zpět. Uložením projektu se uzavřené tvary zachovají. Na obrysový text se vztahují i výše uvedené podporované operace s profily a jejich omezení, včetně pravidla pro překryv vzorkovaných oblastí u 2D Chamfer. Například 2D Contour může sledovat obrys písmene nebo 2D Chamfer může zkosením srazit jeho uzavřený okraj; žádná z těchto operací nepovažuje obrys za objemovou součást ani nedává povolení k řezu do ponechávané součásti. Operace 2D Pocket, Adaptive nebo Offset vyklidí vybrané uzavřené řetězce písmen. Vnitřní smyčka písmene (například v "O") je ostrůvkem jen tehdy, je-li také vybrána.

## Zadaný text pro gravírování

Text zadejte na stránce operace Engrave: viz [Engrave: Zadaný text](../../operations/operations-2d/#typed-text). Na stránce **Stock** otevře ve skupině profilů **Add text…** stejný formulář. **Insert text** vytvoří profil, jehož vložení lze vrátit zpět; zvolte jej jako **Source** operace Engrave. Ovládací prvek je neaktivní, dokud upnutí nemá polotovar, a odmítnutý text zůstane ve formuláři, abyste jej mohli opravit. Otevřením nebo založením jiného projektu se rozepsaný text smaže.

## Propojené modely

Import modelu ze souboru v desktopové aplikaci zaznamená odkaz na tento zdrojový soubor. Když se soubor změní, CamCraft jej znovu importuje běžným příkazem pro import. Tím se zachová identita modelu a závislé dráhy nástroje se stanou zastaralými. Po změně zdroje úlohu znovu vygenerujte a ověřte. Ve výchozím nastavení se nic negeneruje ani nepostprocesuje automaticky. Import je jeden krok zpět. Vrácení zpět ponechá starý model, dokud se soubor znovu nezmění. Chybějící nebo nečitelný soubor model zachová a problém ohlásí na stavovém řádku.

Chcete-li, aby se dráhy nástroje aktualizovaly bez kliknutí, zapněte **Regenerate toolpaths when a linked model changes** na stránce **Tools and import** v **Settings**. Ve výchozím nastavení je tato volba vypnutá. Je-li zapnutá, CamCraft počká, až se soubor přibližně jednu sekundu nemění, znovu jej importuje a potom znovu vygeneruje operace, které se kvůli změně staly Stale, stejně jako to dělá **Regenerate all stale**. Operace, která byla Stale už před změnou, zůstane na vás. Operace, kterou nelze znovu vygenerovat, si ponechá starou dráhu nástroje, zůstane Stale a je jmenována na stavovém řádku. Nic se nepostprocesuje ani neukládá. Nové vygenerování je samostatný krok zpět po importu. Pokud se soubor změní během generování, CamCraft je nechá dokončit, potom soubor importuje a vygeneruje znovu.

Model ze souboru SolidCraft `.sc` si při takovém opětovném importu zachová své výběry, pokud je to možné. Výběr plochy nebo záplaty sleduje plochu se stejným názvem v SolidCraft a výběr řetězce hran sleduje řetězec, který vede mezi stejnojmennými plochami na obou stranách. Výběr se přenese jen tehdy, když názvy nepřipouštějí žádnou pochybnost. Výběr, který přenést nelze, zůstane, jak byl, hlášení o opětovném importu jej jmenuje (hranu například jako `edge 'F2:bottom | F2:side:a'`), operace je označena jako vyžadující kontrolu a generování ztracený výběr nadále odmítá a jmenuje jej.

**Save As** do jiné složky zachová u každého relativního odkazu stejný soubor. Před uložením CamCraft každý relativní odkaz zapíše znovu vzhledem k nové složce (z `parts/x.stl` se při uložení z `old/` do `new/` stane `../old/parts/x.stl`), a to jako jeden krok zpět, který se do historie zapíše jen tehdy, když uložení proběhne úspěšně. Neúspěšné uložení vrátí odkazy zpět. Absolutní odkazy se při uložení nemění, při uložení do stejné složky se nemění nic z odkazů a totéž platí pro první uložení projektu, který nebyl nikdy uložen. Odkaz, který nelze zapsat jako relativní (soubor na jiném disku nebo složka, kterou nelze přečíst), se nahradí absolutní cestou. Okno, skript `cam.save` i MCP `save_project` to všechny dělají a stavový řádek uvádí, kolik odkazů bylo zapsáno znovu.

Chcete-li aktualizace zastavit, klikněte v prohlížeči pravým tlačítkem na model a zvolte **Unlink from** následované názvem souboru. Vrácením zpět se odkaz obnoví. MCP `set_model_link` může odkaz nasměrovat na jinou cestu nebo jej zrušit. Přesunutý zdrojový soubor potřebuje nový odkaz; v okně zatím není ovládací prvek Link to file. Viz [otevření souboru z příkazového řádku](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Posunutí počátku

Každé upnutí má vlastní pracovní souřadný systém {{ <icon name="tree-wcs" /> }}. G54 až G59 je jen označení, které pro něj zapisuje postprocesor. Výšky, které se měří od posunutí počátku, čtou ofset daného upnutí.

Na stránce souřadného systému obrobku (WCS) přijímá **Pick markers in viewport** značky kvádru, rohy součásti a středy kruhových hran. Když se body překrývají, má přednost značka kvádru. Kliknutím na roh součásti se tam umístí počátek; u kruhové hrany se použije její střed.

U upnutí pro frézování stránka souřadného systému obrobku (WCS) deaktivuje **Tilt about X (roll)**, **Tilt about Y (pitch)** a tlačítka **Turn X+**, **Turn X-**, **Turn Y+** a **Turn Y-**, protože frézování obrábí podél osy Z stroje a generování odmítne posunutí počátku naklopené mimo osu Z. Nápověda odkazuje na **Part alignment** na stránce Setup, které místo toho otočí součást. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** a **Level** zůstávají aktivní. Zadaná hodnota se použije, když opustíte její pole, jako jeden krok pro vrácení zpět. U soustruhu zůstávají pole naklopení i všech šest tlačítek otáčení aktivní. Je-li existující posunutí počátku pro frézování už naklopené, stránka varuje, že je generování odmítne: klikněte na **Level** a potom otočte součást pomocí Part alignment.

Ovládací prvky pro vyrovnání v upnutí umí vyrovnat součást podle ploch, os, tří bodů nebo stěny válce. U válce zvolte **Pick wall**, vyberte jeho zakřivenou stěnu, zvolte cílovou osu a volitelně úhel nebo překlopení a potom zvolte **Apply cylinder**. **Place origin** může použít kvádr polotovaru, kvádr modelu nebo vybraný vrchol a přitom zachová natočení souřadného systému obrobku (WCS). Tyto změny lze vrátit zpět. MCP nabízí stejné příkazy pro válec a počátek.

Když je některá osa posunutí počátku překlopená, stránka souřadného systému obrobku (WCS) zobrazí odmítnutí tohoto překlopení postprocesorem, pokud je postprocesor odmítá. Stránka uvádí, že program je zrcadlený, pouze když postprocesor překlopení povoluje. Není-li překlopená žádná osa, stránka žádnou poznámku o překlopení nezobrazuje.

Face, Contour, Pocket a 2D Adaptive umí generovat z vybraných prvků ve vyrovnaném upnutí pro frézování. Fungují tam také **3D Pocket**, **3D Adaptive** a **3D Finish**, včetně ovládacích prvků oblasti a vybraných hranic v souřadné soustavě upnutí. Další ovládací prvky oblasti u 2D druhů operací, naklopení v kombinaci s výběry a neověřené druhy operací jsou stále odmítány s uvedením názvu. Každý výběr ponechte u upnutí, pro které je určen; změnou vyrovnání se dotčené dráhy stanou zastaralými.

<a id="carrying-stock-to-the-next-setup"></a>

## Přenesení polotovaru do dalšího upnutí

**New setup** se zaškrtnutou volbou **Carry stock and WCS over** založí nové upnutí z kopie polotovaru a umístění posunutí počátku aktivního upnutí; kopii znovu umístěte tak, aby popisovala, jak je součást znovu upnuta.

Kopie se vytvoří jednorázově. Pokud se polotovar prvního upnutí později zvětší a nové upnutí stále používá vlastní, neupravenou kopii, postprocesování je zablokováno: hlášení jmenuje obě upnutí a uvádí, o kolik větší polotovar přesahuje kopii. Nastavte polotovar nového upnutí znovu, nebo je nechte převzít to, co po sobě zanechá předchozí upnutí. Kopie kopie se porovnává s prvním polotovarem, ze kterého pochází. Polotovar, který nastavíte sami, se neporovnává.

Na stránce Settings kteréhokoli upnutí po prvním může být zdrojem polotovaru místo toho to, co po sobě zanechá předchozí upnutí. Ověření, zbytkové obrábění a kontroly upínacích přípravků daného upnutí pak vidí materiál, který zanechalo dřívější upnutí, nikoli surový polotovar. CamCraft tuto volbu odmítne a jmenuje ji, když nemůže přenesení ověřit, například mezi upnutími na různých strojích.

Upnutí z boku může převzít dřívější polotovar přes libovolné otočení kolem X, Y nebo Z, nejen přes čtvrt otáčky (90 stupňů): přenese se i naklopení kolébky o 30 stupňů a šikmé otočení. Nadále se odmítá, a hlášení to konkrétně uvede, přenos mezi upnutími na různých strojích, otočení, které součást zrcadlí, přenos na stroji, který není frézka, a nakloněné otočení u polotovaru, který drží výškové pole. U přenosu z boku si sloupcová simulace ponechává konzervativní obálku: může ponechat materiál navíc, ale nikdy neodstraní materiál jen proto, že se upnutí otočilo. Přečtěte si poznámku o přenosu ve zprávě o ověření.

Když je historie řezů příliš velká na přesné načtení (součin počtu sloupců a počtu řezů přesáhne deset milionů), například po hrubování celého modelu, upnutí na bok se neodmítne, ale přenese se jako sloupcová obálka. Obálka není nikdy menší než těleso a na otočené ploše je nejvýše o jednu buňku větší a řezy po otočení se zapisují do sloupců. Další upnutí se už neposuzuje vůči surovému bloku, takže jeho kontroly držáku nástroje a stopky neoznačují neobrobený polotovar jako díl. Jakékoli jiné odmítnutí přesného načtení, například kvůli geometrii s hodnotami, které nejsou konečné, se stále hlásí jako odmítnutí s uvedením jména.

Kvádrový polotovar, který si uchovává historii řezů, si při otočení na bok, ať už o čtvrt otáčky, nebo ne, zachová nejen výšky sloupců, ale i obrobené stěny a dutiny. Přenos zachovává geometrii objemu, který nástroj opsal, a načítá oddělené intervaly materiálu podél nových sloupců a pozdější řezy, ořezy polotovaru a další otočení je zachovávají. Kontroly upínacích přípravků tyto intervaly používají, takže se přípravek může dotýkat dokončené stěny nebo sedět v dutině, aniž by vznikla falešná kolize. Pozdější řez skrz součást se stále zachytí.

Verdikt si ponechává podříznutí vyřezané před otočením, i když ho tato obálka v novém pohledu skrývá. Než podříznutí ponechá, uzná deklarovaná zkosení, odjehlení a značení opouštěného upnutí, a to i tehdy, když další upnutí začíná z nového bloku. Řez hlubší než deklarované dokončení zůstává podříznutím; pozdější upnutí ho nemůže vymazat.

## Pouze surový polotovar

Polotovar vytvořený z modelu může být odlitek nebo předpřipravený polotovar, který už na začátku v některých místech leží pod dílem. Když je zdrojový model tímto polotovarem a hotový díl je samostatný model, zaškrtněte na stránce Stock volbu **The source model is raw stock only (not judged as the part)**. Kontrola podříznutí v postprocesoru pak neposuzuje zdrojový model jako díl. Operace, která zdrojový model obrábí, ho znovu posuzuje. Když označení už neodpovídá svému modelu, CamCraft to oznámí s uvedením jména.

Se zapnutým označením polotovar, který už ve svých vstupních výškách leží pod dílem, stále blokuje postprocesor jako podříznutí. Chcete-li tento polotovar pro danou relaci přijmout, potvrďte zděděné úbytky: postprocesor pak porovná polotovar, který dostane, s polotovarem, který program zanechá, na stejné simulační mřížce a v poznámce uvede počet buněk, které zůstávají ve svých vstupních výškách, největší hloubku a její polohu. Nový nebo hlubší úbytek postprocesor stále blokuje. Potvrzení je dostupné přes MCP: `set_raw_stock_only` s `report_inherited_deficits`. Platí jen pro danou relaci; otevřením projektu se zruší a označení zůstane.

Potvrzení má úzký rozsah. Nezměněné úbytky hlásí jen pro jedno svislé upnutí na sloupcovém výpočetním jádru polotovaru. V těchto případech je neodstraní:

- sledování polotovaru zahrnuje více než jedno upnutí;
- některá naplánovaná operace používá frézu na vybrání;
- program obsahuje hořák: hořák odebírá materiál, který sloupcový polotovar vůbec nezachytí;
- v jiném upnutí běží dotyková sonda.

Drátový program tuto poznámku nikdy nečte. Simulace polotovaru drátový řez odmítne v každém případě a uvede pravidla drátového řezání, protože ověřují ho právě ona.

Program, který obsahuje jen dotykové sondy nebo hořáky, nic neřeže, takže jeho operace neposuzují žádný polotovar. Takový program je posuzován sledováním polotovaru, a když sledování nedokáže přenést jeho polotovar mezi upnutími, postprocesor program odmítne s uvedením jména.

Mimo tento rozsah zůstává v platnosti úplná kontrola podříznutí.

## Průvodce upnutím: nové upnutí

Na stránce **Setups** (**Setup > Setups**) klikněte na **Guided setup…** a otevře se okno **Průvodce upnutím: nové upnutí**. Provede vás čtyřmi kroky (nebo dvěma, když je volba **Set stock and WCS now** vypnutá) a v jednom kroku zpět vytvoří a aktivuje nové upnutí:

1. **Machine**: pro toto upnutí zvolte **Machine** a **Post processor**, aniž by se změnil stroj dokumentu nebo jakékoli jiné upnutí. Seznam **Post processor** obsahuje postprocesory, které podporují zvolený stroj, a začíná vlastním postprocesorem ze souboru stroje (pokud jde o vestavěný postprocesor, který stroj podporuje a liší se od postprocesoru dokumentu). Zrušením volby **Set stock and WCS now** (ve výchozím stavu zapnutá) přeskočíte stránky Stock (polotovar) a Work origin (počátek obrobku): upnutí pak použije výchozí hodnoty a dříve zadaný blok nebo počátek se nepoužije.
2. **Stock**: zaškrtnutím **Replace stock with a block** (první upnutí) nebo **Define a block** (pozdější upnutí) umístíte blok zarovnaný s osami pomocí **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** a **Bottom Z**.
3. **Work origin**: zaškrtnutím **Place the origin at XYZ** nastavíte **Origin X**, **Origin Y** a **Origin Z** při zachování stávající orientace (pro výběr ve výřezu nebo změnu orientace použijte běžný editor).
4. **Review**: před **Finish** zkontroluje souhrn upnutí. Když vytváříte první upnutí a existují nepřiřazené operace, pokračujte zaškrtnutím **I understand these changes affect unassigned operations**.

Okno průvodce si zachovává pevnou výšku obsahu a stavové oblasti, takže **Back**, **Next**, **Finish** a **Cancel** zůstávají v jednom řádku. Každý důvod, proč nemůžete pokračovat, se zobrazí jako prostá nápověda, ne jako chyba, a **Next** a **Finish** jsou hlavní tlačítka. Průvodce softwarového nástroje MCP ponechává postprocesor nenastavený.

<a id="machines"></a>

## Stroje

Tlačítko pracovního prostoru ve skupině Setup nasadí vestavěný stroj pro frézování, soustružení, soustružení s frézováním, plazmové řezání, drátové EDM, hloubicí EDM nebo laserové řezání a pás karet zobrazí jen operace, které tento stroj dokáže provádět. Mill-turning je soustruh s poháněnými nástroji, ne soustružení na frézce: viz [Soustružení s frézováním (Mill-turn)](@/guide/check-and-post/machines.md#mill-turn). CamCraft také obsahuje soubory strojů pro několik frézek Tormach. Okno **Machines**, které se otevírá z uzlu Machine u upnutí v panelu Browser, slouží k výběru a úpravě stroje. Jeho stránka **Library** umožňuje procházet, ověřovat a upravovat soubory strojů `.mch`. Co jednotlivé druhy umožňují, popisuje část [Typy strojů](@/guide/check-and-post/machines.md).

Okno **Machines** má dvě stránky: **This setup** a **Library**. Otevírá se na stránce **This setup**. Stránka Library obsahuje vyhledávací pole a tlačítka zdrojů **All**, **Shipped**, **My machines**, **In project** a **Favourites**. Tabulka pod nimi má jednu skupinu pro každý druh stroje: Mill, Lathe, Mill-turn, Plasma, Waterjet, Laser, Wire EDM a Sinker EDM. **My machines** obsahuje soubory strojů, které jste přidali. Soubor stroje, který přidáte (nový, kopie, import), dostane hvězdičku a můžete ji odebrat. **Favourites** obsahuje stroje s hvězdičkou; stránka se na této volbě otevře, když má některý stroj hvězdičku, jinak na **All**. Stroj, který upnutí používá, zůstává v seznamu pod každým tlačítkem. Vyhledávání nebo tlačítko zdroje rozbalí každou skupinu, ve které je shoda. Karta podrobností ukazuje vlastnosti vybraného stroje. **New...** v zápatí nabídne druhy a založí nový soubor stroje daného druhu. Zápatí zůstává viditelné i při posouvání tabulky nebo karty.

Jedním kliknutím vyberete stroj k prohlédnutí a upnutí se tím nezmění. Seznam **Use for** v horní části stránky uvádí aktivní upnutí a tlačítko v zápatí má s jeho názvem popisek **Use for <setup>**. Kliknutím na tlačítko nebo dvojklikem na platný, nenasazený řádek v tabulce přiřadíte vybraný stroj aktivnímu upnutí v jednom kroku zpět (Ctrl+Z nebo Cmd+Z obnoví předchozí stroj). Okno může zobrazovat upnutí, které není aktivní. Stránka Library pak uvádí `<setup> is not the active setup` a tlačítko i dvojklik stále zapisují stroj aktivního upnutí. Pokud je vybraný stroj už nasazený, tlačítko je neaktivní a `Cannot assign:` to oznamuje. Stroj, který neprojde ověřením, zobrazí `Cannot assign - fails validation`; důvody jeho odmítnutí jsou řádky v Issues.

Seznam strojů, seznam držáků nástrojů v okně knihovny nástrojů, seznamy materiálů v řádcích řezných podmínek a seznamy zdrojových nástrojů a držáků v průvodci nástrojem mají v horní části otevřeného seznamu textové pole. Psaním se položky filtrují (bez ohledu na velikost písmen, podle kterékoli části názvu); šipkami se pohybujete, Enter vybere a Escape zavře seznam a ponechá původní hodnotu.

Soubor stroje uvádí údaje, jako je pojezd os, rozsah otáček vřetena a podpora pevného závitování. Před postprocesingem CamCraft kontroluje program vůči údajům, které uvádí nasazený stroj. Soubor stroje není zárukou, že skutečný stroj lze bezpečně spustit: porovnejte jeho čísla s návodem ke svému stroji.

## Upnutí na různých strojích

Upnutí mohou být na různých strojích nebo postprocesorech. Každá taková skupina se generuje na svém vlastním stroji a Post zapíše jeden NC soubor pro každou kombinaci stroje a postprocesoru, přičemž každý se kontroluje vůči svému stroji.

<a id="setup-sheets"></a>

## Seřizovací listy

Stránka Setups uvádí nástroje každého upnutí v pořadí výměn spolu s délkami řezných pohybů a rychloposuvů a odhadovaným časem. **Export setup sheets…** zapíše pro každé upnutí jednu textovou stránku. Postprocesing je nezapisuje.

Každá vygenerovaná operace ukazuje také vlastní odhadovaný čas: na svém řádku v Browser ("est 2:06"), ve stavovém pruhu své stránky Properties a na svém řádku pod příslušným nástrojem v Tool list, přičemž čas řezu a čas rychloposuvu jsou uvedeny zvlášť (čas řezu zahrnuje prodlevy cyklů). Neaktuální, neúspěšná, zablokovaná nebo nikdy nevygenerovaná operace neukazuje žádný čas ("stale" nebo "-"), nikdy 0. Každý řádek nástroje v Tool list je součtem jeho operací plus 20 s za každé založení nástroje, které je uvedeno na samostatném řádku "tool change" (výměna nástroje). Dokud je operace neaktuální, její stará dráha se v řádku nástroje stále započítává, takže řádky operací nedávají v součtu hodnotu tohoto řádku, dokud operaci znovu nevygenerujete. Přes MCP vrací `get_job` pro každou aktuální operaci `est_s`, `est_cut_s` a `est_rapid_s` v sekundách.

Pod řádkem operace se zapnutou volbou **Entry positions (pre-drilled)** list říká obsluze, aby nejprve vyvrtala nájezdové díry. Pokud je dráha nástroje aktuální a sjíždí do vyvrtaných děr, list uvádí každý nájezd: jeho polohu, nejnižší Z zanoření v tomto místě, průměr vrtáku a název a nástroj operace Drill. Pokud dráha nesjíždí do žádné vyvrtané díry (například vrták je příliš úzký), list to uvede a také to, že platí nájezd dané operace. Pokud dráha nástroje není aktuální, list uvádí, že nájezdové polohy nejsou známé: vygenerujte operaci. Polohy jsou místa, kde se přímý sestup posuvovou rychlostí v této operaci setkává se sestupem dřívější operace Drill ve stejném upnutí, s přesností do 0.001 mm. Operace bez tohoto přepínače nevytiskne nic.

Které jednotky a který počátek používá každé číslo, viz [Jednotky a souřadnice](@/guide/reference/units-and-coordinates.md).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
