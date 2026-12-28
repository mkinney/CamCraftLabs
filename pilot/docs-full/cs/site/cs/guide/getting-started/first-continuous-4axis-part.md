+++
title = "Váš první program pro plynulé 4osé obrábění"
description = "Připravte, vygenerujte postprocesorem a spusťte jako řez naprázdno program Rotary Parallel na stroji Tormach 770MX s microARC 4, s osou A otáčející se během pohybů posuvovou rychlostí."
weight = 7
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato příručka vás provede jednou malou zakázkou od začátku do konce na stroji **Tormach 770MX** s rotační osou (otočným stolem) **microARC 4**: jde o průchod Rotary Parallel podél kruhové tyče. Jedná se o *plynulé* 4osé obrábění: osa A se otáčí uvnitř operace a při některých pohybech posuvovou rychlostí se otáčí současně s pohybem X, Y a Z. Pro *indexované* obrábění, kde se A před každým řezem zastaví, viz [Vaše první 4osá součást](@/guide/getting-started/first-4axis-part.md).

**Než s tímto programem provedete řez do tyče, spusťte jej jako řez naprázdno.** Příručka prochází spuštěním v simulátoru PathPilot a řezem naprázdno bez tyče ve sklíčidle a teprve potom skutečným řezem. Tyto dva běhy dokazují to, co musí program pro plynulé obrábění prokázat jako první: že řídicí systém čte slova A, posuvové rychlosti v `G93` a návrat do `G94` tak, jak je postprocesor zapsal.

Tyč pokračuje za model do čelistí sklíčidla. Rotary Parallel proto ponechává koncovou plochu modelu na straně sklíčidla neobrobenou: průchod dolů po této ploše by byl řezem skrz tyč. Viz [Koncová plocha na straně sklíčidla](#the-chuck-side-end-face).

Výstup pro plynulé obrábění z `tormach.cps` byl napsán podle čtyř testovacích pohybů v simulátoru PathPilot. Žádný úplný program zatím nebyl spuštěn v simulátoru ani na stroji.

Potřebujete soubor stroje `tormach-770mx-microarc4.mch` a postprocesor `tormach.cps`. Obojí se dodává s CamCraft, jako stroj `Tormach 770MX + microARC 4` a postprocesor `Tormach PathPilot`.

Doprovodné soubory v repozitáři:

- `examples/first-continuous-4axis-part.camproj`: hotový projekt.
- `examples/models/first-continuous-4axis-part.obj`: model.
- `examples/first-continuous-4axis-part.nc`: program, který projekt vygeneruje postprocesorem. Každá ukázka G-kódu na této stránce je zkopírována z tohoto souboru.

Otevřete projekt v aplikaci pomocí **Open**, nebo jej zpracujte postprocesorem z [příkazového řádku](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Tento postup počítá se sklíčidlem na levé straně stolu. Pro rotační osu na pravé straně viz [Rotační osa na pravé straně stolu](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Zakázka a upnutí tyče

Polotovarem je kruhová tyč 3/4 in ve sklíčidle microARC 4, která vyčnívá 2 in z čelistí. Model je obyčejný válec o průměru 0.680 in a délce 1.25 in na volném konci tyče. Jedna operace, průchod Rotary Parallel kulovým nástrojem (stopková fréza 1/8 in), model obrobí načisto.

![Boční pohled a pohled z čela na tyč ve sklíčidle: G54 X0 na volné koncové ploše, Y0 a Z0 na středové ose A a model jako čárkovaný obrys.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Osou tyče je osa X, protože microARC 4 se otáčí kolem X. Posunutí počátku G54 je na volném konci tyče, na středové ose A.

## Stroj, postprocesor a jednotky

1. **Vyberte stroj.** V prohlížeči klikněte na řádek **Machine**. V seznamu **Library** vyberte `Tormach 770MX + microARC 4`.
2. **Vyberte postprocesor.** V prohlížeči klikněte na řádek **Post** a v seznamu vyberte `Tormach PathPilot`.
3. **Nastavte jednotky.** Na téže stránce v řádku **Program units** zvolte **Inches**. Tento program začíná příkazem `G20`.

Soubor stroje uvádí o ose A čtyři údaje. Než budete programu důvěřovat, porovnejte každý z nich se svým strojem:

| V souboru stroje | Hodnota | Co ji používá |
|---|---|---|
| Rotační osa A kolem X | `axis` 1, 0, 0 | Osa proložená operací musí ležet na této přímce. Zapisované písmeno je A. |
| Pojezd osy A | Neuveden | Dodávaný soubor povoluje plynulé počítání úhlu A. Neposkytuje žádnou mez polohy A pro kontrolu stroje ani pro postprocesor. |
| `nose_to_axis` | 10.6 (palce) | [Kontrola prostoru pro otáčení při indexování](@/guide/multi-axis/checks.md). Jde o katalogovou vzdálenost od čela vřetene ke středové ose A na horním konci Z. |
| A `max_normal_speed` | 360 (stupňů za minutu) | Postprocesor omezuje každé otočení A na tuto rychlost. Soubor stroje bez rychlosti osy A je odmítnut. |

Rychlost osy A 360 stupňů za minutu je rychlost, kterou simulátor PathPilot použil při testovacích pohybech. Není to údaj od firmy Tormach. Pojezd osy A není uveden ani v dodávaném souboru, ani v tomto ukázkovém projektu. Tím se neověřuje nastavení PathPilot ani kabely a upínací přípravky stroje. Pokud má váš stroj jiné hodnoty, upravte kopii souboru stroje: viz [Typy strojů](@/guide/check-and-post/machines.md).

## Model, polotovar a posunutí počátku

1. **Importujte model.** Zvolte **File** > **Import model…** a vyberte `examples/models/first-continuous-4axis-part.obj`. Soubor OBJ nemá žádnou jednotku a CamCraft čte jeho čísla jako milimetry. Osou modelu je osa X. Jeho volný konec je v X 0 a osa prochází bodem Y 0, Z 0.
2. **Nastavte polotovar.** Otevřete nabídku skupiny **Setup** (klikněte na její název pod tlačítky) a zvolte {{ <icon name="tree-stock" /> }} **Stock**. Zvolte **Box** a **Fixed size**. Zadejte **Length (X)** 2, **Width (Y)** 0.75 a **Height (Z)** 0.75 a potom pod **Position and rotation** **X center** -1, **Y center** 0 a **Z bottom** -0.375. Každá hodnota se použije, když opustíte její pole. Kvádr představuje 2 in tyče, které vyčnívají z čelistí. Polotovar typu Cylinder vždy stojí podél osy Z, takže nemůže představovat tyč podél osy X.
3. **Zkontrolujte posunutí počátku.** Klikněte na {{ <icon name="tree-wcs" /> }} **Origin**. Ponechte **X origin**, **Y origin** a **Z origin** na 0.

CamCraftu nesdělujete, kde je rotační osa. Operace s rotační osou proloží modelem osu rotace a tato osa musí ležet na přímce osy A stroje. Postprocesor pak každý bod otočí kolem posunutí počátku. G54 Y0 a Z0 tedy musí ležet na přímce, kolem které se stůl otáčí. Na stroji:

- Nastavte G54 X0 na čelní ploše volného konce tyče.
- Najděte osu A ve směru Y: změřte úchylkoměrem obě strany kulaté tyče ve sklíčidle a vezměte střed. Tam nastavte G54 Y0.
- Najděte osu A ve směru Z: dotkněte se vrcholu tyče a odečtěte její poloměr, 0.375 in. Tam nastavte G54 Z0. Z0 je střed tyče, ne její vrchol.
- Zkontrolujte to: otočte osu A o 180 stupňů a tyč znovu změřte úchylkoměrem. Pokud se obě hodnoty liší, tyč ve sklíčidle hází a polovina rozdílu je chyba vaší osy.
- Nastavte A na 0 tam, kde ji chcete mít. Tato úloha nemá žádný prvek, který by vyžadoval jeden určitý úhel, ale první pohyb osy A v programu je absolutní.

## Nástroj

Použijte stopkovou frézu typu kulový nástroj o průměru 1/8 in. Její zaoblená špička sleduje radiální body dotyku daného průchodu. Rotary Parallel plánuje dráhy také s plochou stopkovou frézou nebo s nástrojem s rohovým rádiusem, ale takový program zatím nelze zpracovat postprocesorem: polotovar, který po něm zůstane, se neměří. Pro součást, kterou chcete skutečně obrobit, použijte kulový nástroj.

Klikněte na {{ <icon name="tools" /> }} **Tools**, potom na **New...** a **New tool…**. Nastavte **Type** na **Ball nose** a zadejte tyto hodnoty:

| Pole | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Posuvová rychlost (in/min) | 8 |

Zvolte **Add tool**. Otáčky a posuvové rychlosti v tomto projektu jsou hodnoty pro tento příklad. Nejsou to doporučení pro váš stroj, nástroj ani materiál.

Řezná část je delší než poloměr tyče, 0.375 in, protože nástroj sjíždí po čele volného konce dolů k ose A. Viz [Zkontrolujte to](#check-it).

## Operace

Ze skupiny **Multi-axis** na pásu karet přidejte {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel**. Nastavte u ní **Tool** na `BN 1/8`, tedy stopkovou frézu typu kulový nástroj, a **Source** na model `first-continuous-4axis-part`. Klikněte na **Rename**, napište `Journal` a zvolte **Apply name**. Potom nastavte tyto hodnoty:

| Karta | Nastavení | Hodnota |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (vypněte **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | zapnuto |

Klikněte na {{ <icon name="act-generate" /> }} **Generate**.

Následující body vysvětlují uvedená čísla:

- **Bezpečná vzdálenost je poloměr.** Rotary Parallel čte **Clearance Z** jako vzdálenost od osy tyče. 0.875 in je 1/2 in vně povrchu tyče. Nástroj vyjede na tento poloměr, než se osa A mezi dvěma průchody otočí.
- **Horní a dolní mez zahrnují celou tyč.** **Bottom Z** je nejnižší bod, ve kterém se nástroj dotýká tyče v poloze, v jaké leží. Při -0.375 vedou průchody kolem celé tyče. Hodnota Bottom Z nad osou omezí řez na horní oblouk tyče.
- **Tolerance a boční krok jsou hrubé.** Díky nim je program pro první spuštění krátký (2871 řádků). Nedávají dobrý povrch.

Následující body odlišují ostatní plynulé operace:

- **Rotary Contour** vede řez v prstencích kolem tyče, která stojí na své ose. Tyč ležící podél osy X odmítne a odkáže na Rotary Parallel.
- **Rotary Offset** hrubuje v prstencích kolem tyče. Každá úroveň, na které probíhá řez, vyžaduje dvě otáčky osy A. Dodávaný soubor stroje nyní dovoluje plynulé počítání úhlu A, takže dřívější odmítnutí kvůli rozsahu pojezdu -360..360 už neplatí. Tento návod používá pro dokončování Rotary Parallel. Žádný běh Rotary Offset na stroji zde není doložen.
- Žádná operace neovine výkres (text nebo vzor drážek) kolem válce. Viz [Plynulé obrábění ve 4 osách](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Kontrola

Klikněte na {{ <icon name="act-show-paths" /> }} **Paths** a prohlédněte si dráhu nástroje. Obrázek níže ukazuje každý pohyb vygenerovaného programu, s osou X podél tyče a úhlem A směrem nahoru po stránce.

![Každý pohyb programu v rozvinutém zobrazení: průchody posuvovou rychlostí, které vedou podél tyče při jednom úhlu A, otočí osu A přes čelo volného konce a vracejí se při jiném úhlu, s rychloposuvy na konci u sklíčidla.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Pohyby posuvovou rychlostí tvoří průchody podél tyče. Průchod vede podél tyče při jednom úhlu A. Na volném konci přejede za konec modelu, otočí osu A přes čelo a vrací se při jiném úhlu. Na konci u sklíčidla se nástroj zastaví v X-1.25, vyjede na poloměr bezpečné vzdálenosti, tam otočí osu A rychloposuvy po malých krocích a vrátí se zpět dovnitř.

**Čelo na volném konci.** Na volném konci vedou průchody 1/16 in (poloměr nástroje) za model a tam nástroj sjíždí po čele dolů k ose A: program má pohyby posuvovou rychlostí v X0.0625 se Z pod 0. Je tam prázdný prostor, protože polotovar končí v X0.

<a id="the-chuck-side-end-face"></a>

### Čelo na straně sklíčidla

Na konci u sklíčidla pokračuje polotovar 3/4 in za model, do čelistí. Průchod dolů po tomto čele by vytvořil drážku širokou 1/8 in od povrchu tyče až k jejímu středu a součást by se od tyče oddělila. Rotary Parallel čte polotovar a toto čelo vynechá. Program nemá žádný pohyb posuvovou rychlostí za X-1.25 a v X-1.25 zůstává nástroj na poloměru modelu. Operace to oznamuje v poznámce, v milimetrech:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Pravidlo je následující. Kde polotovar pokračuje za konec modelu o více než jeden průměr nástroje, střed koule za tento konec modelu nejede. Polovina koule jej přesahuje a tam řez nejde hlouběji než povrch modelu. Kde polotovar končí spolu s modelem nebo pokračuje o jeden průměr nástroje či méně, vede řez na čele až k ose, stejně jako na volném konci.

Operace má druhou poznámku. Ta říká, že průchody vedou kolem celé tyče, takže stroj musí součást otočit o celou otáčku osy A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft zná pouze polotovar, který nastavíte. Nastavte polotovar tak dlouhý, jako je část tyče vyčnívající z čelistí. Pokud polotovar končí tam, kde končí model, CamCraft tam vyhodnotí prázdný prostor a program provede řez skrz tyč.

Při spuštění postprocesoru provádí CamCraft také tyto kontroly:

- **Kontrola stroje.** Pokud soubor stroje uvádí pojezd osy A, musí každý úhel A ležet v tomto pojezdu. Dodávaný soubor ani tento příklad pojezd osy A neuvádějí, takže tato kontrola nemá žádnou mez polohy osy A.
- **Radiální kontrola.** Při generování operace se fréza kontroluje vůči modelu na podřezání.

Zobrazení polotovaru může ukazovat úběr materiálu, zatímco se součást otáčí. Verdikt o polotovaru neposuzuje program s rotační osou. Obrázek z {{ <icon name="act-simulate" /> }} **Simulate** není kontrolou podřezání. **Deviate** a výsledek postprocesoru hlásí, že polotovar nebyl posouzen. Výsledek postprocesoru začíná takto:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Toto je sdělení, že polotovar nebyl posouzen. Neznamená to, že kontrolou prošel. Program se přesto postprocesorem vygeneruje. Viz [Kontroly](@/guide/multi-axis/checks.md).

## Postprocesing programu

Klikněte na {{ <icon name="act-post" /> }} **Post** a uložte `first-continuous-4axis-part.nc`. Program začíná stejně jako indexovaný program: Z vyjede na horní konec pojezdu a A najede na svůj první úhel na samostatném řádku.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Po prvním pohybu osy A udává Z vzdálenost od osy A. První průchod je v Z0.3399, což je poloměr modelu. Pohyb, který neotáčí osu A, je obyčejný pohyb `G94`: jeho slovo F udává palce za minutu.

### Pohyb, který otáčí osu A spolu s X, Y a Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprocesor zapíše `G93` u prvního pohybu posuvovou rychlostí, který otáčí osu A spolu s X, Y nebo Z. `G93` je posuvová rychlost v inverzním čase: slovo F není rychlost. Je to 1 děleno dobou pohybu v minutách a každý řádek `G93` má své vlastní slovo F.

- `F7.347` znamená 1/7.347 minuty, tedy asi 8.2 sekundy, pro pohyb o délce 1.089 in. To je posuvová rychlost operace 8 in/min.
- Krátký pohyb má velké slovo F. `F812.641` je pohyb trvající 0.07 sekundy. Velké slovo F v `G93` neznamená vysokou rychlost.

Postprocesor používá `G93` kvůli tomu, co simulátor PathPilot dělal v druhém režimu. V režimu `G94` trval blok `G1 X4 A180 F20` 12 sekund: řídicí systém uplatnil F jen na vzdálenost v X, Y, Z a osa A se pohybovala zároveň po stejnou dobu (Hub, měření 2). Pohyb s malou vzdáleností v X, Y, Z a velkým otočením A by pak otáčel osou A tak rychle, jak to dovolí krátká vzdálenost. S `G93` postprocesor udává dobu každého pohybu. Simulátor přijal `G93` a provedl `G93 G1 X4 A180 F5` za 12 sekund, což je 1/5 minuty (Hub, měření 3).

### Omezení rychlosti osy A a pohyb, který otáčí pouze osou A

Postprocesor dává každému pohybu delší ze dvou dob: dobu, za kterou nástroj projede svou dráhu posuvovou rychlostí operace, a dobu, za kterou se osa A otočí rychlostí osy A ze souboru stroje. Horní mez délky dráhy zahrnuje zakřivenou trajektorii vůči součásti mezi zaokrouhlenými slovy XYZ a A. Zaokrouhlení pohyb zpomaluje, nezrychluje.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Tyto pohyby jsou na volné čelní ploše, kde je dráha krátká a otočení osy A velké. Dobu určuje rychlost osy A: od A186.086 do A183.75 je to 2.336 stupně a 2.336 x 154.109 je 360 stupňů za minutu.
- `G94` je na samostatném řádku před pohybem, který není pohybem posuvovou rychlostí v režimu `G93`.
- `G1 A182.334 F360` otáčí pouze osou A. Zůstává v režimu `G94` a jeho slovo F je ve stupních za minutu: v simulátoru trval blok `G1 A180 F360` 30 sekund (Hub, měření 4).
- `G93` je na dalším pohybu, který otáčí osou A spolu s X, Y nebo Z.

### Úhel A se počítá dál

Stejný úryvek prochází přes 180 stupňů: A182.334, A180, A178.582. Postprocesor nezapisuje A-177.666 pro úhel před 180. V simulátoru z polohy A350 pohyb `G1 A10 F360` otočil osu A zpět o 340 stupňů a zastavil se na 10 (Hub, měření 1): PathPilot čte A jako obyčejný počet stupňů. Nepřetáčí se na 360 a nejede kratší cestou. Každé slovo A je proto úhel nejbližší předchozímu a počítání pokračuje přes 180 i přes 360.

![Slovo A na každém řádku programu: zůstává mezi -85.741 a 265.687 stupni; měřítko grafu není mezí stroje a řádky v režimu G93 jsou vyznačeny dole.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

V tomto programu zůstává osa A mezi -85.741 a 265.687 stupni. Program, který se otočí za mez ve vlastním souboru stroje, je odmítnut. Dodávaný soubor žádnou takovou mez osy A nemá. Postprocesor nezapisuje uvnitř operace zpětné odvinutí osy.

### Konec operace

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` se vrací před posledním rychloposuvem, takže žádná operace nekončí v režimu `G93`. Program končí se Z na horním konci pojezdu a s A na posledním úhlu, 265.686. Další operace delšího programu zvedne Z a uvede svůj vlastní první úhel A mezi -180 a 180.

<a id="what-the-post-refuses"></a>

## Co postprocesor odmítá

`tormach.cps` tyto případy odmítne, v hlášení je pojmenuje a nezapíše žádný soubor:

| Případ | Hlášení o odmítnutí obsahuje |
|---|---|
| A se mění uvnitř jedné operace, ale soubor stroje neuvádí žádnou rychlost osy A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| Osa A se otočí za pojezd osy A uvedený ve vlastním souboru stroje | `A counts on through 360 (PathPilot does not roll A over)` |
| Oblouk, pevný cyklus nebo pohyb dotykové sondy, který by otočil osou A | `the post writes a turning A on straight G0 / G1 moves only` |
| Pohyb, který otáčí osou A z počátečního bodu, který postprocesor nezná | `its path and time cannot be judged` |
| Pohyb, který otáčí osou A a nelze jej rozdělit dost jemně, aby zůstal na své dráze | `still bows` |
| Naklopení, které osa A kolem X nedokáže provést (náklon v B nebo C) | `the A axis about X cannot reach it` |

Předposlední řádek tabulky se týká dráhy mezi dvěma body. Stroj pohybuje osami X, Y a Z po přímce, zatímco se otáčí osa A, takže nástroj neprochází přes součást rovně. Postprocesor dělí každý takový pohyb na kratší pohyby, dokud není chyba menší než 0.0002 in. Proto má program mnoho krátkých řádků `G93`.

Odmítnutí není chyba ve vašem projektu. Říká, že postprocesor pro tento případ nedokáže zapsat bezpečný program. Viz [Jak číst odmítnutí](@/guide/reference/refusals.md).

## Ověřte program v simulátoru PathPilot

Než program spustíte na stroji, spusťte jej v simulátoru PathPilot. PathPilot HUB od firmy Tormach obsahuje simulátor 770MX.

1. Spusťte simulátor 770MX. V nastavení PathPilot zapněte 4. osu. Čtyři zkušební pohyby byly provedeny s PathPilot v2.14.4 a typem 4. osy `4" 4th Axis`. Postup pro stroj popisují dokumenty firmy Tormach k microARC 4.
2. Zadejte T1 do tabulky nástrojů, s délkou.
3. Nastavte G54 tak, aby měl program dost místa: Z0 je osa rotace A a nástroj jede od Z0.875 dolů až mírně pod Z0.
4. Načtěte `first-continuous-4axis-part.nc` a spusťte jej.

Zkontrolujte tyto body. Chcete-li nahlásit výsledek, založte nové issue a uveďte verze CamCraft a PathPilot, použitý program a to, co jste pozorovali:

- Program se načte bez chyby na řádku `G93` nebo `G94` a doběhne až k `M30`.
- Na řádku 2686 je poloha osy A 180. Na řádcích před ním je A 183.75 a 182.334. Na dalších řádcích klesá na 178.582 a 176.25. Neprochází přes 0.
- Poloha osy A zůstává mezi -85.741 a 265.687.
- Řádek 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, trvá přibližně 8 sekund.
- Po skončení programu je řídicí systém v režimu `G94`.

## Na stroji: blok po bloku, potom řez naprázdno

Simulátor neukazuje vaše sklíčidlo, délku vašeho nástroje ani směr, kterým se otáčí váš stůl. Nastavte posunutí počátku s tyčí ve sklíčidle, jak je popsáno výše. Potom tyč vyjměte a proveďte tyto kroky v uvedeném pořadí.

1. **Zkontrolujte směr osy A.** Pouze pro tento krok upněte do sklíčidla tyč nebo ukazatel. V režimu MDI, s nástrojem v bezpečné vzdálenosti, spusťte z polohy A0 příkaz `G0 A90`. Strana, která směřovala k vám (přední), se musí dostat nahoru. Pokud se nahoru dostane zadní strana, zastavte: směr je pro tento postprocesor obrácený. Program nespouštějte.
2. **Vyprázdněte sklíčidlo.** Program jede na X-1.25 a čelisti jsou na X-2. Ujistěte se, že matice kleštiny na tomto X s nástrojem na poloměru tyče mine těleso sklíčidla i čelisti.
3. **Znejte svou polohu G30.** Výměna nástroje probíhá v uložené poloze G30 a osa A se tam může otáčet. Uloženou hodnotu Z pro G30 ponechte na horním konci pojezdu.
4. **Začátek spusťte blok po bloku.** Nastavte override posuvové rychlosti a rychloposuvu na nízkou procentní hodnotu. Krokujte po řádcích až k prvnímu řádku `G93` (řádek 255). Sledujte, že `G53 G0 Z0` zvedne osu Z před `G0 A44.604` a že každý rychloposuv mezi dvěma průchody je na Z0.875.
5. **Proveďte celý program jako řez naprázdno.** Sklíčidlo nechte prázdné, override posuvové rychlosti a rychloposuvu na nízké procentní hodnotě a ruku mějte na tlačítku pro zastavení posuvu (feed hold). Sledujte, že poloha osy A poblíž řádku 2686 projde přes 180 bez skoku.
6. **Do řezu jděte až po úspěšném řezu naprázdno.** Pokud některý z výše uvedených kroků neproběhl podle popisu, zastavte: pro tento program neupínejte do sklíčidla tyč.

Pokud každý krok proběhne podle popisu, váš stroj čte spojitou osu A, `G93` a `G94` tak, jak je zapisuje postprocesor. Zaznamenejte prosím do nového issue verzi PathPilot a výsledek, spolu s verzí CamCraft a použitým programem.

## Než provedete řez do tyče

Program ponechává koncovou plochu na straně sklíčidla, takže neprovede řez skrz tyč. Na stroji zatím nebyl obroben žádný úplný spojitý program. Tyto body zůstávají na vás:

- Polotovar v projektu musí odpovídat tyči, která je ve sklíčidle: průměr 3/4 in, vyložení 2 in z čelistí, volný konec na G54 X0. U delší nebo tlustší tyče změňte polotovar a znovu vygenerujte.
- Průchod odebere jedním řezem 0.035 in z poloměru tyče. Průchod, který začíná na X-1.25, začíná zanořením do povrchové vrstvy tyče.
- Otáčky a posuvové rychlosti jsou hodnoty z tohoto příkladu. Nejsou to doporučení.
- První řez proveďte s overridem posuvové rychlosti a rychloposuvu na nízké procentní hodnotě a s rukou na tlačítku pro zastavení posuvu (feed hold).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
