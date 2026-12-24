+++
title = "Běžné pracovní postupy"
description = "Návody na úlohy od čelního frézování bloku po nový postprocesing pro jiný stroj."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Krátké návody, jeden na každou úlohu. Nejsou to referenční příručky: každý odkazuje na stránku, která danou obrazovku podrobně vysvětluje. Každý návod končí stejně: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** a potom {{ <icon name="act-post" /> }} **Post**, který při nebezpečném stavu odmítne pokračovat a problém jmenovitě uvede (viz [Jak číst odmítnutí](@/guide/reference/refusals.md)). Úspěšný postprocesing není zárukou; program si přečtěte a vyzkoušejte jej na stroji naprázdno ([Postprocesing](@/guide/check-and-post/posting.md)).

Návody používají jednu vzorovou součást: `testdata/models/Milling-test.step` v repozitáři, malý model STEP. Stejně poslouží jakákoli vaše vlastní součást ve formátu STEP.

Všechny návody začínají stejně: {{ <icon name="folder-open" /> }} **Model** pro import součásti, {{ <icon name="tree-stock" /> }} **Stock** pro popis bloku, {{ <icon name="tree-wcs" /> }} **Origin** pro umístění posunutí počátku, {{ <icon name="tools" /> }} **Tools** > **New tool…** pro vytvoření řezných nástrojů ([První spuštění](@/guide/getting-started/first-run.md)).

## Čelní frézování horní strany polotovaru

1. Na stránce **Stock** zvolte Box a použijte **Fit to Models**, aby blok zakryl součást. Fit to Models nejprve použije osu, tvar, umístění a natočení polotovaru, které máte na stránce rozpracované, takže před ním nemusíte klikat na Apply. Každá strana kvádru má vlastní přídavek: horní straně dejte navíc materiál, který chcete odfrézovat čelním frézováním.
2. V nabídce **Tools** > **New tool…** vytvořte plochou nebo čelní frézu, větší než požadovaná šířka průchodu.
3. Na kartě **2D** přidejte **Face**. Provádí řezy od horní strany polotovaru dolů k horní straně součásti po krocích 0.5 mm. Chcete-li to změnit, použijte **Cut Z** a na stránce **Heights** v části **Levels** položku **Stepdown**. Na stránce **Passes** nastavte **Stepover (Y spacing)**.
4. Klikněte na **Generate** a potom na **Simulate**: nástroj musí obrobit celou horní stranu polotovaru. **Deviate** ukáže případný zbývající materiál.

Více: [Operace](@/guide/operations/_index.md).

## Srovnání bloku do pravých úhlů ve dvou upnutích

1. Připravte první stranu jako výše: **Face** a potom **Contour** po vnějším obvodu, přičemž ponechte tolik polotovaru, kolik chcete mít na poslední průchod.
2. Setup > **Setups** > **New setup** se zaškrtnutou volbou **Carry stock and WCS over**. Nové upnutí začíná s kopií polotovaru a posunutí počátku z prvního upnutí.
3. Znovu umístěte polotovar a posunutí počátku tak, aby popisovaly převrácený blok (vyrovnání najdete na stránce Settings daného upnutí, včetně převrácení, jako je **Flip over X**).
4. Na stránce Settings nového upnutí nastavte jako zdroj polotovaru to, co po sobě zanechá první upnutí, aby ověření vidělo blok po čelním frézování a frézování obrysu.
5. Přidejte **Face** na konečnou tloušťku. **Generate**, **Simulate**.
6. **Post** zapíše program pro každé upnutí. CamCraft odmítne přenesený polotovar, který nemůže ověřit, například mezi upnutími na různých strojích.

Více: [Upnutí](@/guide/set-up/setups.md).

## Kapsa a obrys 2D součásti

1. Importujte model STEP a nastavte polotovar jako výše.
2. Na kartě **2D** přidejte **Pocket**. Na stránce **Geometry** vyberte ve výřezu plochu dna kapsy nebo její smyčku (kliknutí vybere celou plochu).
3. Na stránce **Heights** nastavte **Bottom Z** na dno kapsy a v části **Levels** nastavte **Stepdown**. Na stránce **Passes** nastavte **Stepover** a **Stock to leave** tak, aby po hrubování zůstal materiál pro dokončovací průchod.
4. Klikněte na **Generate**. Pro dokončovací průchod přidejte na stejnou geometrii druhou operaci **Pocket** nebo **Contour** s nulovou hodnotou **Stock to leave** a stejným způsobem **Contour** po vnějším obrysu. Pro dokončení stěny jedním nástrojem můžete místo přidání druhé operace také zapnout **Finish in this operation** v **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** a **Spring passes**); samostatnou hrubovací a dokončovací operaci ponechte vždy, když potřebujete jiný nástroj, jinou strategii nájezdu nebo samostatný dokončovací průchod **Pocket**.
5. **Simulate** a **Deviate**; tlačítka **Frame gouge** a **Frame rest** přesunou pohled na nejhorší místa.

## Vrtání a řezání závitů ve vzoru děr

1. Na kartě **Drill** přidejte **Drill**. Kliknutím na **Detect holes** najdete díry v modelu, nebo si je vyberte sami: klikněte na **Pick holes** na kartě Geometry, potom ve výřezu kliknutím na stěnu nebo kruhovou hranu díry díru přidejte a kliknutím na díru v seznamu ji odeberte. Každý výběr je jeden krok pro vrácení zpět. Klikání funguje ve výchozím režimu výběru Models a druhé kliknutí dvojkliku díru znovu neodebere. Až budete hotovi, klikněte na **Stop picking holes**. Operace Bore a Thread mají stejné tlačítko; přes MCP dělají totéž `add_picked_hole` a `remove_picked_hole`.
2. Zvolte cyklus (**Cycle**): navrtání, vrtání, přerušované vrtání, hluboké vrtání nebo závitování. U přerušovaného vrtání nastavte **Peck depth**.
3. Přidejte jednu operaci na každý nástroj: nejprve NC navrtávák, potom vrták a nakonec závitník (nebo operaci **Thread** na kartě **2D** pro frézování závitu).
4. U každé operace **Generate**, potom **Simulate** a **Post**. Tuhé závitování vyžaduje stroj, který uvádí jeho podporu; stroj bez ní je odmítnut a hlášení jej jmenuje.

## Zkosení a odjehlení hran

1. Pro hrany, které vyberete, přidejte **Chamfer** na kartě **2D**, nebo pro sražení všech hran přidejte **Deburr** na kartě **3D**.
2. Použijte nástroj na zkosení nebo malou kulovou frézu; její velikost nastavte v části **Tools**.
3. **Generate** a potom **Deviate** pro kontrolu sražení hran vůči modelu.

## 3D hrubování a dokončení plochy

1. Přidejte **Adaptive** na kartě **2D** nebo 3D strategii hrubování v nabídce **3D Pocket** a nastavte **Stock to leave** na stránce **Passes**, aby zbyl materiál na dokončení.
2. Přidejte **3D Finish** a zvolte strategii (parallel, scallop, waterline, pencil a další). Použijte kulovou frézu.
3. Pro obrábění zbytkového materiálu použijte u hrubovací operace nastavení **Rest roughing**, aby obráběla to, co zanechala předchozí operace.
4. U každé operace **Generate**, potom **Simulate** a **Deviate**: nejprve hledejte zaříznutí do dílu, potom zbylý materiál.

## Soustružení jednoduché součásti na soustruhu

1. Klikněte na tlačítko režimu stroje vedle karet pásu karet a vyberte **Turning**. Pás karet nyní obsahuje kartu **Turn**.
2. Nastavte polotovar jako válec a posunutí počátku u sklíčidla nebo na čelní ploše.
3. Přidejte **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** a **Part** v tomto pořadí, každou s vlastním nástrojem.
4. Postupně u každé operace **Generate**, potom **Simulate** a nakonec **Post** s postprocesorem Fanuc Lathe.

## Vyříznutí dílu z desky

Na routeru: postupujte podle úplného návodu v části [Váš první díl na routeru](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, roh `G54`, `Drill`, `2D Pocket` a `2D Contour` s přídržnými můstky — **Tab count**, **Tab width** a **Tab height** na stránce **Passes** — a k tomu poznámky k dílenskému routeru s RichAuto DSP A11).

Na plazmovém stole: klikněte na tlačítko režimu stroje a vyberte **Plasma cutting**, přidejte **Plasma Profile** a na její stránce nastavte **Compensation** a **Direction**. Nástroj hořáku vytvořte s hodnotou **Kerf width**; **Pierce height** je na stránce operace.

**Simulate** a **Post** jako obvykle.

## Nové postprocesování úlohy pro jiný stroj

1. Otevřete u upnutí stránku **Machine** a použijte **Load machine (.mch)**, nebo vyberte jiný stroj, a potom na stránce **Post** vyberte jeho postprocesor.
2. Znovu vygenerujte zastaralé operace (**Regenerate all stale**, nebo **Generate** u každé z nich).
3. **Post**. Přečtěte si, co bylo odmítnuto: odmítnutí kvůli mezi stroje uvádí osu nebo nastavení a příslušnou mez. Opravte upnutí, ne mez.

## Použití knihovny nástrojů

V části **Tools** lze exportovat knihovnu (**Export library…**) a příkaz **Import library…** ji načte zpět, takže nástroje lze znovu používat v dalších úlohách.

## Uložení rozložení panelů

Po uspořádání panelů otevřete **View > Panels > Panel setups...**. Zadejte název a zvolte **Save current setup**. Volbou **Load** vedle uloženého rozložení je obnovíte, volbou **Delete** je odstraníte. **Reset layout** vrátí výchozí rozložení.

Uložené rozložení uchovává otevřené panely, velikosti rozdělení, pořadí karet, aktivní karty, sbalené panely a polohy plovoucích oken.

Abyste panely zůstaly tam, kam jste je umístili, nepotřebujete uloženou sestavu. Při zavření si CamCraft zapamatuje rozložení z daného okamžiku a při příštím spuštění se s ním otevře: podokno Properties, které jste přesunuli doleva pod panel Browser, tam stále bude. Volba **Open with the panels as they were at the last close** je ve výchozím nastavení zapnutá. Vypnete-li ji, program se spustí s výchozím rozložením. Obnovení (**Reset layout**, nebo **Reset to default** v tomto okně) provedené před zavřením způsobí, že se při příštím spuštění použije výchozí rozložení. Pokud rozložení z posledního zavření nelze načíst, použije se poslední sestava, kterou jste uložili nebo načetli, jinak výchozí rozložení, a stavový řádek uvede důvod.

Sestavy panelů jsou nastavení aplikace v souboru `panel-setups.json`, oddělená od projektu. Načtení rozložení mění stav zobrazení a nezapisuje se do historie pro vrácení zpět.

## Zatím ne

Import knihovny nástrojů z jiného systému a režim stroje pro router (můstky dnes fungují u operace obrysu na frézce) zde nejsou popsány, protože zatím nejsou ve větvi `main`.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
