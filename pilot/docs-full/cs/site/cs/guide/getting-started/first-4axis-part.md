+++
title = "Vaše první 4osá součást"
description = "Vyfrézujte čtyři plošky a příčnou drážku na kulaté tyči pomocí Tormach 770MX a microARC 4, vždy jednu indexovanou plochu po druhé (3+1)."
weight = 6
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tento návod vás od začátku do konce provede výrobou jedné malé součásti na stroji **Tormach 770MX** s otočným stolem rotační osy **microARC 4**: je to kulatá tyč s ploškou na každé ze čtyř stran a příčnou drážkou na jedné z nich. Práce je *indexovaná*, také nazývaná 3+1: osa A natočí tyč do daného úhlu a zastaví se, a potom proběhne běžný 3osý řez. Osa A se během řezu nikdy neotáčí.

Potřebujete soubor stroje `tormach-770mx-microarc4.mch` a postprocesor `tormach.cps`. Obojí se dodává s CamCraft, jako stroj `Tormach 770MX + microARC 4` a postprocesor `Tormach PathPilot`.

Doprovodné soubory v repozitáři:

- `examples/first-4axis-part.camproj`: hotový projekt.
- `examples/models/first-4axis-part.obj`: model hotové součásti.
- `examples/first-4axis-part.nc`: program, který projekt generuje přes postprocesor. Každá ukázka G-kódu na této stránce je zkopírována z tohoto souboru.

Otevřete projekt v aplikaci pomocí **Open**, nebo jej zpracujte postprocesorem z [příkazového řádku](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Plynulé 4osé obrábění, při kterém se osa A otáčí během řezu, je jiná úloha a zde se neprochází. Postprocesor `tormach.cps` je umí vygenerovat. Chování řídicího systému potvrzují čtyři ručně napsané testy pohybu v simulátoru PathPilot. Vygenerovaný plynulý program ještě vyžaduje běh v simulátoru a ověření na stroji. Viz [Váš první plynulý 4osý program](@/guide/getting-started/first-continuous-4axis-part.md), [Plynulé 4osé obrábění](@/guide/multi-axis/continuous-4-axis.md) a [Co postprocesor odmítá](#what-the-post-refuses) níže.

Tento postup počítá se sklíčidlem na levé straně stolu. Pro rotační osu na pravé straně viz [Rotační osa na pravé straně stolu](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Součást a její upnutí

Polotovarem je kruhová tyč 3/4 in z hliníku 6061, dlouhá nejméně 2.5 in. Upněte ji do sklíčidla microARC 4 tak, aby z čelistí vyčnívala 1.5 in. Každý řez je mělký, takže první spuštění nese jen malé riziko.

| Operace | Indexace | Nástroj | Řez |
|---|---|---|---|
| Ploška A-90 | `G0 A-90` | T1, plochá stopková fréza 1/4 in | Ploška 0.020 in pod povrchem tyče |
| Ploška A0 | `G0 A0` | T1 | Ploška 0.015 in pod povrchem na horní ploše |
| Ploška A90 | `G0 A90` | T1 | Ploška 0.018 in pod povrchem, naproti A-90 |
| Ploška A180 | `G0 A180` | T1 | Ploška 0.021 in pod povrchem, naproti A0 |
| Příčná drážka A0 | `G0 A0` | T2, plochá stopková fréza 1/8 in | Drážka široká 1/8 in napříč horní ploškou, 1/2 in od volného konce, 0.030 in pod povrchem tyče |

Příčná drážka označuje plochu, která byla při A0 nahoře.

Každá ploška má zaoblené konce, protože ji nástroj 1/4 in vytvoří jedním průchodem podél tyče. Na ose plošky přesahuje každý konec o 0.125 in rozsah, který projede střed nástroje. Model `first-4axis-part.obj` tyto zaoblené konce obsahuje.

CamCraft nevytváří pro každý úhel samostatné upnutí. Jedno upnutí obsahuje všech pět operací a každá operace má vlastní indexaci. Pravidla, o která se tato stránka opírá, najdete v části [Indexované obrábění](@/guide/multi-axis/indexed.md).

## Stroj, postprocesor a jednotky

1. **Namontujte stroj.** V prohlížeči klikněte na řádek **Machine**. V seznamu **Library** vyberte `Tormach 770MX + microARC 4`. Stroj se ihned namontuje. Soubor stroje uvádí rotační osu s názvem A kolem X bez omezení pojezdu (PathPilot považuje osu A za plynulou, bez softwarového limitu). Uvádí také `nose_to_axis` 10.6 (v palcích, od čela vřetena k ose A při ose Z v horní poloze). Toto číslo používá [kontrola výkyvu při indexaci](@/guide/multi-axis/checks.md).
2. **Vyberte postprocesor.** V prohlížeči klikněte na řádek **Post** a v seznamu vyberte `Tormach PathPilot`.
3. **Nastavte jednotku.** Na téže stránce v řádku **Program units** zvolte **Inches**. Jednotka dokumentu je zároveň jednotkou postprocesovaného programu, takže tento program začíná kódem `G20`.

## Model, polotovar a posunutí počátku

1. **Importujte model.** Zvolte **File** > **Import model…** a vyberte `examples/models/first-4axis-part.obj`. Soubor OBJ nemá jednotku a CamCraft čte jeho čísla jako milimetry. Stránka Stock zobrazuje velikost modelu: 1.5 x 0.75 x 0.75 in. Osou tyče je osa X. Volný konec je na X 0 a osa prochází bodem Y 0, Z 0.
2. **Přizpůsobte polotovar.** Otevřete nabídku skupiny **Setup** (klikněte na její název pod tlačítky) a zvolte {{ <icon name="tree-stock" /> }} **Stock**. Zvolte **Box** a **Around the model** a nastavte **Add sides**, **Add top** a **Add bottom** na 0. Každá hodnota se použije, když opustíte její pole. Polotovarem je nyní kvádr, do kterého se kruhová tyč vejde: **Length (X)** 1.5, **Width (Y)** 0.75 a **Height (Z)** 0.75, přičemž (pod **Position and rotation**) **X center** je -0.75, **Y center** 0 a **Z bottom** -0.375. Polotovar Cylinder stojí vždy podél osy Z, takže nemůže představovat tyč podél osy X. Kvádr se dotýká tyče na čtyřech plochách, na kterých tato úloha provádí řez.
3. **Zkontrolujte posunutí počátku.** Klikněte na {{ <icon name="tree-wcs" /> }} **Origin**. Ponechte **X origin**, **Y origin** a **Z origin** na 0. Posunutí počátku G54 je pak na volném konci tyče, na ose A.

Posunutí počátku musí být na ose A. `tormach.cps` zapisuje každý indexovaný řez v souřadné soustavě natočené součásti a to je správné jen tehdy, když G54 Y0 a Z0 leží na přímce, kolem které se součást otáčí. Na stroji:

- Nastavte G54 X0 na čelní ploše volného konce tyče.
- Nastavte G54 Y0 na osu: indikujte obě strany tyče a vezměte střed.
- Nastavte G54 Z0 na osu: dotkněte se vrchu tyče a odečtěte poloměr 0.375 in. Z0 je střed tyče, ne její vrch.
- Na vrchu tyče při A0 vyznačte rysku. Příčná drážka musí tuto rysku protnout řezem.

## Nástroje

Klikněte na {{ <icon name="tools" /> }} **Tools**, potom na **New...** a **New tool…**. Editor začíná se stopkovou frézou. Vytvořte dva nástroje:

| Pole | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Posuvová rychlost (in/min) | 15 | 8 |

T1 je plochá stopková fréza 1/4 in. Její rovné čelo vytvoří každou mělkou plošku jedním průchodem. T2 je plochá stopková fréza 1/8 in. Její průměr odpovídá šířce příčné drážky. Ponechte uložené názvy `EM 1/4` a `EM 1/8` z tabulky výše.

U každého nástroje zvolte **Add tool**. Nástroje se do programu zapíší jako T1 a T2, v pořadí seznamu. Pokud tabulka nástrojů vašeho stroje používá jiná čísla, nastavte u každého nástroje **Tool number** (0 použije další nevyužité číslo). Viz [Nástroje a knihovny nástrojů](@/guide/set-up/tools.md).

## Pět operací

Každá operace je {{ <icon name="op-slot" /> }} **Slot** ze skupiny **2D** na pásu karet: jeden přímý průchod mezi dvěma zadanými body. Pro každý řádek níže uvedených tabulek:

1. Přidejte **Slot**. Nastavte jeho **Tool** a ponechte **Source** na hodnotě Stock.
2. Klikněte na **Rename**, zadejte název a zvolte **Apply name**.
3. Na záložce **Geometry** zadejte oba konce v sekci **Manual** (**A X**, **A Y**, **B X**, **B Y**) a **Slot width**.
4. Na záložce **Heights** nastavte tři výšky a **Stepdown**. U každé výšky nastavte **From** na **Top of stock** a zadejte **Offset**.
5. Na záložce **Heights** zaškrtněte pro indexovanou plochu **Tilted plane (3+2)** a zadejte **Tool axis A** a **Tool axis B**. Ponechte **Plane origin X**, **Plane origin Y** a **Plane origin Z** na 0: počátek roviny je pak na ose A. Ploška při A0 a příčná drážka žádné naklopení nepotřebují.
6. Na záložce **Feeds** zadejte **Feed** a **Plunge feed**.
7. Klikněte na {{ <icon name="act-generate" /> }} **Generate**.

Indexace jednotlivých operací:

| Operace | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Ploška A-90 | EM 1/4 | zapnuto | -90 | 0 |
| Ploška A0 | EM 1/4 | vypnuto | | |
| Ploška A90 | EM 1/4 | zapnuto | 90 | 0 |
| Ploška A180 | EM 1/4 | zapnuto | 0 | 180 |
| Příčná drážka A0 | EM 1/8 | vypnuto | | |

Řez jednotlivých operací (v palcích):

| Operace | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Ploška A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Ploška A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Ploška A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Ploška A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Příčná drážka A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Ostatní nastavení ponechte na výchozích hodnotách. Nová operace má **Coolant** nastaveno na Flood, takže program zapíše `M8`.

K vysvětlení těchto čísel slouží tři skutečnosti:

- **Vrch polotovaru je na každé ploše stejný.** Nakloněná operace měří své výšky podél osy nástroje od počátku roviny. Počátek roviny je na ose A a kvádr polotovaru je na tuto osu vystředěný, takže vrch polotovaru je na všech čtyřech plochách 0.375 in od osy. Každá ploška používá jiný spodní ofset.
- **Konce drážky se zadávají v nakloněné rovině.** Pro A-90, A90 a A 0 B 180 je osa X roviny osou X stroje, podél tyče. Použijte rozsah v X pro danou plochu a na obou koncích nastavte Y na nulu.
- **Plocha naproti horní je A 0, B 180.** Stránka přijímá **Tool axis A** pouze od -90 do 90; úhel mimo `-90..90` je odmítnut hlášením, které tuto položku jmenuje a odkazuje na A 0, B 180. Pro tuto plochu zadejte A 0 a B 180. Kontrola stroje i postprocesor čtou tuto polohu jako A180.

Nakloněná operace přijímá zadanou geometrii nebo celý model. Vybranou plochu nebo hranu odmítne: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (nakloněná rovina zatím neumí indexovat vybraný prvek, vyberte místo toho celý model). Proto tato součást používá zadané drážky.

<a id="check-it"></a>

## Kontrola

Klikněte na {{ <icon name="act-show-paths" /> }} **Paths** a prohlédněte si každou dráhu nástroje: jeden průchod po každé ze čtyř ploch a jeden průchod napříč vrchem.

Při postprocesingu provádí CamCraft nad indexovaným programem tyto kontroly:

- **Kontrola stroje.** Každý úhel A musí ležet v rozsahu pojezdu, který uvádí soubor stroje.
- **Výkyv při indexaci.** Před každou indexací program zvedne osu Z na horní konec pojezdu. Kontrola ověří, že špička nástroje je s rezervou 5 mm mimo poloměr, který polotovar a součást opisují při otáčení osy A. Používá hodnotu `nose_to_axis` ze souboru stroje. Vaše sklíčidlo ani jeho čelisti nezná. Potřebuje také vědět, kde je G54 vzhledem k ose A. Klikněte na řádek **Machine** daného upnutí a zaškrtněte **This setup states its WCS origin from the rotary pivot**. X, Y a Z začínají na 0: v této úloze je G54 Y0 Z0 na ose A, takže je ponechte. Bez toho je postprocesing odmítnut (`rotary pivot not stated`).
- **Stopka a držák.** Stopka a držák nástroje se kontrolují vůči polotovaru a součásti podél nakloněných pohybů.

Zobrazení polotovaru může ukázat úběr materiálu nakloněným nástrojem. Vyhodnocení polotovaru nakloněný program neposuzuje. Obraz z funkce {{ <icon name="act-simulate" /> }} **Simulate** není kontrolou zaříznutí do součásti. **Deviate** i výsledek postprocesingu hlásí, že polotovar nebyl posouzen. Výsledek postprocesingu uvádí:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Toto je sdělení, že polotovar nebyl posouzen. Neznamená to, že prošel. Program se přesto postprocesuje. Ověřením pro tuto součást je simulátor PathPilot a řez naprázdno, viz níže. Viz [Kontroly](@/guide/multi-axis/checks.md).

## Postprocesing programu

Klikněte na {{ <icon name="act-post" /> }} **Post** a uložte `first-4axis-part.nc`. Stavový řádek hlásí pět operací a opakuje varování "did not judge" (neposouzeno). Chcete-li komentář u každého bloku, zaškrtněte nejprve na stránce Post volbu **Explain G-code (add a comment to each block)**.

Program začíná v palcích, vymění nástroj na T1 a provede první indexaci:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Čtěte jej v tomto pořadí:

- **Indexace.** `G53 G0 Z0` zvedne osu Z na horní konec pojezdu. Potom `G0 A-90` otočí stůl, samostatně na svém řádku. Žádné slovo A není na řezném pohybu.
- **Dvě poznámky** před první indexací sdělují obsluze, kde musí být G54 a že program nezapisuje žádný kód pro upínání osy. MicroARC 4 nemá upínání osy.
- **Řez.** Po indexování je Z vzdálenost od středové osy. Při A-90 se střed nástroje pohybuje z X-0.9 do X-0.4 na Z0.355. Povrch tyče na Z0.375 je horní plocha polotovaru.
- Vřeteno zůstává zapnuté. Čtyři plošky používají T1 při 6000 rpm. Mezi nimi program nezapisuje žádné `M5`, žádné nové `S6000 M3` ani žádné `M9`. Pouze indexování zvedne Z na horní konec pojezdu.

Každé indexování natočí příslušnou plochu k nástroji. U každé plošky porovnejte koncové body X a výšku Z ve dvou řádcích `G1`. Y zůstává nula, protože každý průchod vede středem své plochy. Poloha A 0, B 180 se v postprocesoru zapíše jako A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Pro příčnou drážku se mění nástroj na T2. Výměna nástroje začíná příkazem `G30` a `G30` bez slov os přesune každou osu do uložené polohy G30, včetně A. Operace proto po výměně nástroje znovu uvádí své indexování:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Drážka se prohlubuje v krocích po 0.010 in až na Z0.345 a program končí se Z na horním konci pojezdu. Na konci nezapisuje žádné `G30` ani žádný pohyb A. Poslední operace je při A0, takže stůl zůstává na A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Ověřte program v simulátoru PathPilot

Simulace polotovaru v CamCraft tento program neposuzuje, proto jej před spuštěním na stroji spusťte v simulátoru PathPilot. PathPilot HUB od firmy Tormach má simulátor 770MX.

1. Spusťte simulátor 770MX. V nastavení PathPilot vyberte microARC 4 jako 4. osu. Postup uvádějí dokumenty firmy Tormach k microARC 4.
2. Zadejte T1 a T2 do tabulky nástrojů, každý s délkou.
3. Nastavte G54 tak, aby měl program dost místa: Z0 je střed tyče a řezy jsou přibližně na Z0.36.
4. Načtěte `first-4axis-part.nc` a spusťte jej.

Zkontrolujte tyto body:

- Program se načte bez chyby a proběhne až do `M30`.
- Indexovacích řádků je pět, v tomto pořadí: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` je řádek před každým indexováním a Z je na horním konci pojezdu, když se A otáčí.
- A se otáčí jen na svém vlastním řádku. Poloha A se během pohybu `G1` nemění.
- Při každém úhlu A odpovídá ploška rozsahu X a výšce Z pro danou plochu.

## Na stroji

Simulátor neukazuje vaše sklíčidlo, délky vašich nástrojů ani směr, kterým se otáčí váš stůl. Proveďte tyto kroky v uvedeném pořadí:

1. **Zkontrolujte směr osy A.** V režimu MDI, s nástrojem v dostatečné vzdálenosti, spusťte z A0 příkaz `G0 A90`. Strana tyče, která směřovala k vám (přední), se musí dostat nahoru. Pokud se nahoru dostane zadní strana, zastavte: směr je pro tento postprocesor obrácený. Program nespouštějte.
2. **Zkontrolujte kleštinovou matici vůči sklíčidlu.** Ploška A90 sahá nejdále směrem ke sklíčidlu. Střed nástroje pro ni dosahuje X-1 na Z0.357. Zkontrolujte bezpečnou vzdálenost matice v této poloze s tyčí vyčnívající 1.5 in z čelistí.
3. **Zkontrolujte prostor pro otáčení na horním konci Z.** Najeďte ručně Z nahoru (`G53 G0 Z0`) a ujistěte se, že špička nástroje a matice během jedné celé otáčky A nenarazí do tyče, sklíčidla ani čelistí. Kontrola prostoru pro otáčení při indexování zná pouze polotovar a součást.
4. **Znejte svou polohu G30.** Každá výměna nástroje najíždí do uložené polohy G30 a A se tam může otáčet. Uloženou hodnotu G30 Z ponechte na horním konci pojezdu a ujistěte se, že nástroj při uložené hodnotě A nenarazí do součásti.
5. **Nejprve proveďte řez naprázdno.** Posuňte G54 Z o 1 in nahoru a spusťte program se sníženým override posuvové rychlosti a rychloposuvu, po jednotlivých blocích. Sledujte každý řádek `G0 A`.
6. **Řez.** Potom vraťte G54 Z zpět a obrobte součást. Mějte ruku na tlačítku feed hold. Na X-0.68 in změřte 0.712 in přes plošky A-90 a A90. Na X-0.35 in změřte 0.714 in přes plošky A0 a A180.

<a id="what-the-post-refuses"></a>

## Co postprocesor odmítá

`tormach.cps` indexuje A mezi operacemi. Zapíše také operaci, která otáčí A během řezu (plynulé 4osé obrábění, například Rotary Parallel): A pokračuje v počítání i za 360 a pohyby, které otáčejí A, běží v režimu `G93`. V následujících případech práci odmítne s hlášením, které daný případ pojmenuje, a nezapíše žádný soubor:

| Případ | Hlášení o odmítnutí obsahuje |
|---|---|
| A se mění uvnitř jedné operace, ale soubor stroje neuvádí žádnou rychlost osy A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A se otáčí stále jedním směrem za pojezd osy A (A počítá dál, PathPilot hodnotu nepřetočí zpět na začátek) | `A counts on through 360` |
| Naklopení, které osa A kolem X nedokáže provést (náklon v B nebo C) | `the A axis about X cannot reach it` |
| Úhel A mimo pojezd uvedený v souboru stroje | `is beyond the A axis travel` |
| Oblouk v indexované operaci | `arc on an indexed A` ... `the indexed frame posts lines only` |

Výstup pro plynulé 4osé obrábění na microARC 4 je podporován. Čtyři ručně psané testy pohybu v simulátoru PathPilot potvrzují chování řídicího systému. Zapsaný program pro plynulé obrábění ještě potřebuje ověření v simulátoru a kontrolu na hardwaru. Než s programem pro plynulé obrábění provedete řez, spusťte jej pomalu jako řez naprázdno.

Další současná omezení indexovaného obrábění:

- Operace vrtáku Drill nepřijímá naklopení, takže díra na boční ploše není vrtací cyklus. Viz [Indexované obrábění](@/guide/multi-axis/indexed.md).
- Simulace polotovaru neposuzuje naklopený program (viz výše).

## Obrázky k doplnění

Snímání uživatelského rozhraní bez displeje (headless) je k dispozici. Tyto obrázky pro příručku je ještě třeba pořídit a zkontrolovat:

- Tyč, kvádr polotovaru a posunutí počátku na středové ose A.
- Karta Heights se zaškrtnutou volbou **Tilted plane (3+2)** pro Flat A90.
- Pět drah nástroje se zapnutou volbou **Paths**.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
