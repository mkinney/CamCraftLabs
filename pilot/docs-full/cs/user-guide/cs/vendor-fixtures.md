> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Použití STEP modelu upínacího přípravku nebo svěráku od výrobce

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Výrobci upínacích desek, základových desek a modulárních svěráků zveřejňují STEP modely svého vybavení. Tato stránka ukazuje, jak takový model načíst do CamCraft jako upínací přípravek, natočit ho do správné orientace, umístit ho na stroj a uložit do knihovny upínacích přípravků. Popisky uvedené níže jsou ty, které zobrazuje aplikace.

## 1. Otevřete model: jednotky a měřítko

1. Zvolte **File > Model** (Ctrl+O) a vyberte soubor `.step` (nebo `.stp`).
2. Soubor STEP, který deklaruje palce, se načte v palcích a zobrazí v milimetrech. Zkontrolujte jeden známý rozměr podle výkresu výrobce (například celkovou délku desky). Pokud se liší 25.4krát, jednotka v souboru neodpovídá tomu, co uvádí výkres; než budete pokračovat, vyžádejte si od výrobce metrický nebo opravený model.
3. Stránka **Post** upnutí má volbu **Program units**, **Millimeters** nebo **Inches**. Mění to, jak se čísla zobrazují a zadávají, a jednotku postprocesovaného programu. Samotný model je vždy uložen v milimetrech.
4. Sestava STEP, která prostřednictvím svých výskytů posouvá, otáčí nebo opakuje součást, je odmítnuta a zpráva uvede název daného tělesa. CamCraft zatím neuplatňuje umístění v sestavě (#6707). Před #6707 se taková součást načetla na nesprávné místo, nebo jen v jedné kopii. Vyžádejte si od výrobce model jako jednu součást, nebo ho z CAD programu exportujte jako jednu součást bez struktury sestavy.

## 2. Orientujte model tak, aby seděl na stole

Model musí sedět na stole stroje upínací plochou dolů.

1. Vyberte importovaný model ve stromu prohlížeče a otevřete tak jeho stránku **Model**. Tlačítka **Turn X+ / X- / Y+ / Y- / Z+ / Z-** otočí model o čtvrt otáčky kolem globálních os a projeví se ihned.
2. Pro jakýkoli jiný úhel zadejte **Tilt about X (roll)**, **Tilt about Y (pitch)** a **Turn about Z (yaw)** ve stupních (a **X**, **Y**, **Z** pro jeho posunutí) a potom stiskněte **Apply**. Každou změnu lze vrátit zpět jedním krokem. (Ovládací prvky pro otáčení a **Align WCS (3-2-1)** na **Setup > Origin** posouvají souřadný systém obrobku daného upnutí, ne model. Nepoužívejte je k postavení upínacího přípravku.)
3. Než budete pokračovat, podívejte se na model shora: součást by měla stát tak, jak bude sedět na stroji.

## 3. Označte model jako upínací přípravek

1. Ve stromu prohlížeče otevřete nabídku modelu a zvolte **Use as fixture** (nebo **Stop using as fixture**, chcete-li to vrátit zpět).
2. U upínacího přípravku se kontrolují kolize s dráhami nástroje. Neobrábí se: CamCraft odmítne operaci, jejímž zdrojem je upínací přípravek.
3. Chcete-li přidat upínací přípravek přímo ze souboru, otevřete uzel **Fixtures** daného upnutí a zvolte **Import fixture…**.

## 4. Umístěte přípravek na stroj

1. Otevřete **Setup > Setups**, najděte upínací přípravek v oddílu **Fixtures** a v jeho řádku zvolte **Locate part…**.
2. Vyberte jedno až tři dosednutí: plochu nebo vrchol součásti a potom plochu nebo vrchol upínacího přípravku, na který dosedá. Typickými dosednutími jsou dno, pevná čelist a doraz (tři body, 3-2-1).
3. V případě potřeby nastavte ofset v milimetrech nebo natočení ve stupních a potom zvolte **Apply locate**. CamCraft odmítne umístění, které by dostalo součást dovnitř upínacího přípravku, a uvede důvod.
4. Stejné umístění lze spustit z řádku **Locate in fixture** dané součásti na stránce modelu.

## 5. Uložte přípravek do knihovny a použijte ho znovu

1. Na uzlu **Fixtures** daného upnutí zvolte **Save fixture to library…**. Než CamCraft nahradí položku se stejným názvem, zeptá se.
2. V jiném upnutí nebo dokumentu otevřete uzel **Fixtures**, zvolte **Insert from library…** a potom vyberte položku.

## 6. Omezení, o kterých je třeba vědět

- **Neměnné rozevření čelistí.** Model svěráku od výrobce má jen jedno rozevření čelistí. Vymodelujte ho s rozevřením, které budete používat, nebo použijte vestavěné parametrické svěráky (dodáno v PR #802, #788).
- **Rastr otvorů upínací desky.** Vestavěné upínací desky umisťují upínací přípravky na rastr otvorů v jednom kroku (dodáno v PR #823, #819). K umístění upínacího přípravku, který není na rastru desky, použijte **Locate part…**.
- **Zkontrolujte bezpečné vzdálenosti.** Model je jen tak přesný, jako je soubor od výrobce. Před prvním řezem zkontrolujte bezpečnou vzdálenost podle skutečného vybavení.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
