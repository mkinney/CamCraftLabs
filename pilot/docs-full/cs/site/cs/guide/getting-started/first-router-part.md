+++
title = "Vaše první součást na routeru"
description = "Naprogramujte součást z deskového materiálu na stroji Sienci AltMill 4x4 (grblHAL) a připravte výstup pro dílenské routery RichAuto DSP A11."
weight = 5
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tento návod vás provede zakázkou na CNC routeru pro deskový materiál od nastavení polotovaru po zkontrolovaný soubor `.nc` s použitím strojního profilu **Sienci AltMill 4x4** v CamCraft a vestavěného postprocesoru **grblHAL** (`assets/posts/grblhal.cps`), a doplňuje dílenské poznámky k routerům s ručním ovladačem **RichAuto DSP A11**.

Doprovodný projekt v repozitáři: `examples/first-router-part.camproj` (deska držáku `140 × 100 × 12 mm` vystředěná na deskovém polotovaru `200 × 160 × 12 mm`). Můžete jej otevřít v aplikaci pomocí **Open**, nebo jej spustit bez grafického rozhraní podle [návodu k CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Krok za krokem: od 2D výkresu k programu pro router

Následující oddíly podrobně procházejí součást z doprovodného projektu. Stejné kroky platí obecně pro jakoukoli deskovou součást vyřezanou podle 2D výkresu:

1. **Nastavte desku a stroj.** Načtěte svůj router (například **Tormach 24R** nebo **Sienci AltMill 4x4**), na stránce **Stock** nastavte polotovar **Box** odpovídající tloušťce a rozměrům vaší desky a naimportujte svůj 2D profil DXF na horní plochu polotovaru.
2. **Proveďte řez obrysu s přídržnými můstky.** Přidejte operaci **2D Contour** na řetězec vnějšího profilu, vyberte plochou stopkovou frézu (například `EM-0400-2FL`) a na záložce **Passes** nastavte **Tab count**, **Tab width** a **Tab height** tak, aby součást při nejnižším průchodu zůstala držet v desce. Můstky jsou zapnuté, když je `Tab count` větší než `0`; samostatný přepínač neexistuje. Klikněte na **Generate** a zkontrolujte dráhu nástroje v zobrazovacím okně.
3. **Postprocesing a řez naprázdno.** Klikněte na **Post** a zapište soubor G-kódu pro řídicí jednotku svého routeru. Před obráběním materiálu vždy proveďte nasucho řez naprázdno nad obětovanou deskou.

## Stroj, deskový polotovar a rohové G54

1. **Vyberte profil routeru a postprocesor.** Otevřete výběr stroje a zvolte **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, vřeteno `1200–24000 RPM`). Nastavte postprocesor na **grblHAL** (`grblhal.cps`). Jak CamCraft modeluje routery v rámci druhu stroje `mill`, popisuje stránka [Stroje](@/guide/check-and-post/machines.md).
2. **Definujte deskový polotovar (`Setup > Stock`).** Kolem modelu `140 × 100 × 12 mm` použijte polotovar typu `Box` o rozměrech `200 × 160 × 12 mm`. Na všech čtyřech stranách tak zůstane okraj `30 mm` pro upnutí obvodovými upínkami, mosaznými vruty nebo oboustrannou páskou na vaší obětované desce z MDF.
3. **Pokud jsou upínky blízko řezu, namodelujte je.** CamCraft zatím nemá pro routery samostatný generátor obětované desky, vakuového stolu ani upínek – fyzické upínky namodelujte jako upínací přípravky (viz [Upínání obrobku](@/guide/set-up/workholding.md)), nebo udržujte výšku odskoku bezpečně nad hlavami spojovacích prvků.
4. **Nastavte rohové posunutí počátku (`G54`).** V **Setup > Origin** umístěte `G54` do **levého předního horního rohu** deskového polotovaru (`X = -100`, `Y = -80`, `Z = 12` v souřadnicích dokumentu). V G-kódu z postprocesoru (`G54`) zůstává každá souřadnice X/Y kladná v rozsahu `0..200 mm × 0..160 mm`. Hloubky řezu jsou vůči horní ploše desky záporné: obrys dosahuje `-12 mm` a vrták dosahuje `-14.803 mm` kvůli provrtání (`1 mm` za plný průměr plus `1.803 mm` na hrot vrtáku `118°` pod polotovarem `12 mm`). To odpovídá rohové dotykové destičce pro osu Z nebo snímači počátku položenému na desce. Více o orientaci souřadného systému obrobku (WCS) najdete na stránce [Jednotky a souřadnice](@/guide/reference/units-and-coordinates.md).

## Výběr nástrojů (plochá stopková fréza a vrták)

Otevřete **Setup > Tools** a přidejte dva nástroje z katalogu:

- **Plochá stopková fréza (`EM-0600-4FL`):** průměr `6 mm`, rádius rohu `0 mm`, délka ostří `15 mm`, průměr stopky `8 mm`, `9500 RPM`, posuvová rychlost `1800 mm/min`. Plochým čelem tentýž nástroj obrobí dno kapsy i vnější profil. Před obráběním profilu vždy porovnejte využitelnou délku ostří s tloušťkou desky: zde ostří `15 mm` s rezervou přesáhne desku `12 mm`, zatímco u desky `18 mm` by širší stopka `8 mm` narážela do neobrobené stěny polotovaru a vyvolala by odmítnutí kvůli dosahu.
- **Vrták (`DR-0600`):** šroubovitý vrták `6 mm` (délka drážek `18 mm`, `7500 RPM`, posuvová rychlost `620 mm/min`) pro čtyři rohové montážní otvory `Ø6.2 mm`. Šroubovitý vrták vyvrtá průchozí otvory dříve, než řezy při frézování uvolní součást.

U suchého dřeva, MDF nebo překližky nastavte v každé operaci **Coolant = Off**, aby postprocesor nezapnul zaplavovací chladicí kapalinu (`M8`). Viz [Nástroje](@/guide/set-up/tools.md) a [Upnutí](@/guide/set-up/setups.md).

## Pořadí řezů a operace

Operace řaďte zevnitř ven, aby okolní deska držela součást pevně až do úplně posledního řezu (viz [Pořadí operací](@/guide/check-and-post/order-of-operations.md) a [2D operace](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill tab > Drill).** Klikněte na **Detect holes** u `router-part` a načtěte čtyři průchozí otvory, dokud je deska zcela neporušená. Ponechte **Cycle** na `Auto` (`grblhal.cps` vypíše přerušované vrtání `G73` s lámáním třísky, je-li nastaven krok `4 mm`), **Clearance** (výška bezpečné vzdálenosti) na `Top of stock + 15 mm`, **Retract** (odskok) na `Top of stock + 5 mm` a **Coolant = Off** (bez chladicí kapaliny). Zjištěné průchozí otvory zahrnují provrtání `1 mm` za plný průměr (plus hrot vrtáku `118°` o výšce `1.803 mm`) pod polotovarem `12 mm`: dno vrtání z postprocesoru je `-14.803 mm` v `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` pro první otvor). Před spuštěním vrtáku tuto hloubku zkontrolujte.
2. **`2D Pocket1` (2D tab > Pocket).** Pomocí `EM-0600-4FL` vyberte plochu dna středového vybrání `50 × 30 × 4 mm`. Použijte strategii `Waterline`, **Entry = Helix** (nájezd po šroubovici, poloměr šroubovice `1.2 mm`), boční krok `3 mm`, hloubku řezu `2 mm`, posuvovou rychlost při zanoření `400 mm/min` a **Coolant = Off** (bez chladicí kapaliny).
3. **`2D Contour1` (2D tab > Contour — jako poslední, s přídržnými můstky).** Vyberte řetězce vnějších spodních hran `router-part` se stejnou plochou stopkovou frézou `EM-0600-4FL`, aby sled `Drill` -> `Pocket` -> `Contour` vyžadoval jen jednu ruční výměnu nástroje (`T1 M6` -> `T2 M6`):
   - Ponechte **Side = Outside** a korekci frézy **In computer** (`G40`).
   - Nastavte **Top** na `Top of stock (0 mm)`, **Bottom** na `Bottom of stock (0 mm)` a **Stepdown** na `4 mm` (tři hloubkové průchody: `-4`, `-8`, `-12 mm`).
   - Na záložce **Passes** nastavte přídržné můstky: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Při posledním průchodu v plné hloubce fréza přejede přes čtyři můstky `8 mm` na obvodu, takže hotový držák zůstane zajištěný v desce a neutrhne se do nástroje.

## Simulace, kontrola bezpečných vzdáleností a postprocesing do `.nc`

Klikněte na **Simulate**, posuvníkem projděte `Drill1` -> `2D Pocket1` -> `2D Contour1` a zkontrolujte **Deviate**:

- Ověřte, že počet zaříznutí je `0`, a potvrďte, že čtyři obvodové přídržné můstky stále spojují součást s vnějším odpadem desky.
- Malá vnitřní zaoblení rohů `3 mm` zůstávají v ostrých rozích kapsy `90°` neobrobená (přebytečný materiál, který zanechala kulatá stopková fréza `6 mm`, nikoli zaříznutí).
- Zkontrolujte bezpečnou vzdálenost jak pro obrys (`-12 mm` Z v `G54`), tak pro provrtání vrtákem (`-14.803 mm` Z: `1 mm` za plný průměr plus hrot vrtáku `1.803 mm` pod polotovarem `12 mm`). Potvrďte, že obětovaná deska tento průnik dovoluje a že všechny vruty a ostatní spojovací prvky zůstávají mimo dráhy vrtáku a obrysu v celé jejich hloubce řezu.

Klikněte na **Post** (se zvoleným **grblHAL**) a zapište `first-router-part.nc`. Platný program začíná metrickou hlavičkou `grblhal.cps`, před každým `T<n> M6` se zvedne pomocí `G53 G0 Z0`, spustí `G54`, přerušované vrtání `G73` pro `Drill1`, šroubovicový nájezd pro `2D Pocket1`, obvodové průchody s můstky pro `2D Contour1` a čistě končí pomocí `G53 G0 Z0` / `M30` (a nevypisuje žádné řádky `G43`, `G49` ani `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Běžná odmítnutí u routerů

Několik bezpečnostních pojistek chrání úlohy pro router ještě před zápisem souboru `.nc` (viz [Postprocesing a ověření](@/guide/check-and-post/posting.md) a [Přehled odmítnutí](@/guide/reference/refusals.md)):

- **Korekce frézy `G41` / `G42`:** `grblhal.cps` odmítá korekci v řídicím systému (Control) nebo korekci opotřebení (Wear) a v hlášení ji výslovně jmenuje (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Ponechte zvolenou možnost **In computer**.
- **Pevné závitování (`G84`):** `grblhal.cps` odmítá závitovací cykly `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Chybějící výšky bezpečné vzdálenosti nebo odskoku / `AfterOperation::Home`:** `grblhal.cps` odmítá operaci, která nemá uvedenou rovinu bezpečné vzdálenosti nebo rovinu odskoku, a odmítá akci `Home` po operaci.
- **Meze otáček vřetena:** hodnoty RPM nad `24000` (nebo záporné hodnoty či hodnoty, které nejsou konečným číslem) jsou odmítnuty podle rozsahu otáček vřetena stroje `Sienci AltMill 4x4`.
- **Snímání sondou na grblHAL:** `grblhal.cps` odmítá operace snímání sondou.
- **Dosah stopky a kolize se stolem / upínacím přípravkem:** hluboké výřezy přesahující využitelnou délku `flute_len` při silnější stopce nebo dráhy nástroje, které jsou v kolizi s přípravky či mezemi osy Z, neprojdou ověřením a zablokují postprocesing.

## Dílenské routery s RichAuto DSP A11

CamCraft obsahuje samostatný postprocesor `richauto.cps` pro **RichAuto DSP A11**. Ten zapisuje metrické soubory `.mmg`. Profily strojů Laguna a Grizzly zatím součástí nejsou; nakonfigurujte a zkontrolujte soubor stroje pro svůj router. Výše uvedený program pro grblHAL není programem pro RichAuto.

Postprocesor RichAuto ve výchozím nastavení počítá s jedním nástrojem na program. Ruční výměna v rámci programu vyžaduje volbu postprocesoru `ReadT`, ruční ovladač nastavený na Read T a soubor stroje, který uvádí ruční výměnu nástrojů. Při přípravě řídicí jednotky dodržujte následující postupy z veřejných uživatelských příruček OEM k RichAuto DSP A11:

- **Formátování USB flash disku (`FAT16` / `FAT32`) a názvy souborů `8.3`:** Naformátujte USB flash disk jako **`FAT32`** (nebo `FAT16`; disky `2–8 GB` bývají obvykle nejspolehlivější – nepoužívejte exFAT ani NTFS) a každý soubor pojmenujte striktně ve formátu **`8.3`** velkými písmeny ASCII bez mezer (například `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Programy větší než několik set kilobajtů před stisknutím tlačítka start zkopírujte z `U-Disk` do interní paměti DSP (`512 MB`), aby odpojení USB nemohlo zastavit pohyb uprostřed řezu.
- **Ověřte `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Nastavte **`AbsCntr = Off`**, aby se používaly přírůstkové středy oblouků (`I`/`J`, odpovídající `G91.1`). Kdyby se `I`/`J` vykládaly jako absolutní souřadnice středu, malé oblouky by se zkazily na rozmáchlé kružnice.
  - Před řezáním polotovaru zkontrolujte `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` a `Ign G40` vůči zapojení svého routeru.
- **Zkalibrujte dotykový snímač osy Z (`C.A.D Thickness`):** Posuvným měřítkem změřte v milimetrech výšku hliníkového nebo mosazného dotykového snímače a přesně tuto hodnotu uložte do **`MENU -> Machine Setup -> C.A.D Thickness`**. Ručním pojezdem v X a Y najeďte do levého předního rohu desky (`G54` `(0, 0)`) a stisknutím **`XY→0`** nastavte pracovní počátek X/Y. **`ORIGIN/OK`** vrací na existující pracovní počátek; počátek nenastavuje. Viz [příručka OEM k RichAuto A11, oddíly 2.3 a 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Položte snímač naplocho na povrch desky pod nástroj (v případě potřeby připojte zemnicí svorku) a stisknutím **`ON/OFF + MENU`** automaticky nastavte počátek Z (nebo se dotkněte přes papírek a počátek Z nastavte ručně).
- **S výchozím nastavením postprocesoru použijte pro každý nástroj jeden soubor `.mmg`.** V CamCraft potlačte operace druhého nástroje, vyberte postprocesor RichAuto DSP A11 a pro každou frézu či vrták vygenerujte jeden **jednonástrojový** soubor: `DRILL1.MMG` pro `DR-0600`, potom `MILL1.MMG` pro `EM-0600-4FL`. Před **řezem naprázdno** nad obrobkem zkontrolujte, zda nastavení programu a ručního ovladače odpovídá zamýšlenému pracovnímu počátku a bezpečné vzdálenosti. Podmínky pro ruční výměnu v rámci jednoho programu jsou uvedeny výše.

## Kontrolní seznam snímků obrazovky

Snímání uživatelského rozhraní v režimu bez zobrazení (headless) je k dispozici. Následující obrázky pro příručku je ještě třeba pořídit a zkontrolovat:

- Kvádr polotovaru (`200 × 160 × 12 mm`), model držáku a počátek `G54` vlevo vpředu
- Šroubovicová rampa `2D Pocket1` a soustředné průchody waterline uvnitř středového vybrání
- Obvodová dráha `2D Contour1` se čtyřmi přídržnými můstky `8 mm` při posledním průchodu
- Pohled `Simulate` + `Deviate` na úběr materiálu u hotového držáku s můstky

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
