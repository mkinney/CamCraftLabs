+++
title = "Pořadí operací"
description = "Jak seřadit operace zakázky a jak vám CamCraft pomáhá pořadí zkontrolovat."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Pořadí programu je technologické rozhodnutí a je to jedna z hlavních dovedností v CAM. Tytéž operace v jiném pořadí mohou řezat rychleji, lépe držet obrobek, zanechat hezčí povrch nebo zlomit nástroj. CamCraft postprocesuje operace v pořadí, v jakém je zobrazuje prohlížeč, takže pořadí, které zvolíte, je pořadí, v jakém stroj pracuje.

## Zásady a jejich důvody

- **Nejprve čelní frézování.** Čelní frézování vytvoří jednu rovnou základnu a známou souřadnici Z. Každá další hloubka se měří od povrchu, který jste obrobili řezem, ne od hrubého řezu pilou.
- **Hrubování před dokončováním.** Hrubování odebere většinu materiálu a ponechá rovnoměrný přídavek. Dokončovací průchod pak řeže s lehkým, stálým zatížením, což udržuje průhyb a opotřebení nástroje stabilní a povrch rovnoměrný.
- **Těžké řezy, dokud je součást tuhá.** Hlavní objem odeberte, dokud je polotovar ještě plný blok. Tenké stěny, vysoká žebra a malé nálitky obrábějte nakonec, protože jakmile stojí samostatně, ohýbají se, chvějí se a mohou se pod řezem pohnout.
- **Nejprve velké nástroje, potom malé na to, co po nich zbylo.** Velká fréza odebírá materiál rychle, ale nedostane se do těsných rohů. Menší pak začistí jen to, co zbylo, takže tráví v řezu málo času a méně se opotřebuje.
- **Díry po etapách.** Nejprve díru navrtejte navrtávákem nebo středicím vrtákem, aby vrták začal přesně, potom vrtejte a pak vystružte, vyvrtejte otvor, řežte závit závitníkem nebo frézujte závit. Zda vrtat před kapsou na stejném místě, nebo po ní, závisí na odvodu třísek a na chování při proražení: vrtání předem dá fréze na kapsu startovací otvor, vrtání dodatečně znamená, že vrták narazí na rovné dno místo přerušovaného.
- **Zkosení a odjehlení nakonec.** Hranu srazte až po dokončení ploch, které ji tvoří, jinak další průchod zanechá nový otřep nebo zkosení odstraní.
- **Výměny nástrojů versus seskupování podle prvků.** Provedení všech operací pro jeden nástroj najednou šetří výměny nástrojů. Provedení všech operací pro jeden prvek najednou může ušetřit přejíždění na novou pozici a hrubování a dokončování prvku proběhnou krátce po sobě. Ani jeden způsob nevítězí vždy: upřednostněte méně výměn, s výjimkou případů, kdy se součást mezi průchody, které na sebe musí navazovat, pohne nebo vychladne.
- **Seskupujte podle upnutí.** V prvním upnutí proveďte vše, co druhé potřebuje k upnutí a ustavení součásti: čistou základní plochu, hranu v pravém úhlu, ustavovací otvor. Viz [Upnutí](@/guide/set-up/setups.md).
- **Soustružení.** Zarovnejte čelo, ohrubujte vnější tvar, dokončete vnější tvar, udělejte drážku, závit a potom upíchněte. Vnitřní obrábění (vrtání a vyvrtávání) proveďte dříve, než součást zeslabí hluboké drážky nebo dlouhé vyložení.
- **Víceosové obrábění.** Seskupte průchody se společným naklopením nebo úhlem indexování a indexované polohy seřaďte tak, aby se rotační osa pohybovala co nejméně.

Jsou to zvyklosti, ne zákony. Tenkou dlouhou součást může být lepší dokončit uprostřed programu, aby zůstala tuhá, a měkký materiál nemusí samostatné dokončení vůbec potřebovat. Volte podle součásti, kterou máte před sebou.

## Jak CamCraft podporuje práci s pořadím

### Změna pořadí

Operaci přesunete přetažením v prohlížeči, nebo zavoláte nástroj MCP `reorder_operation` a přesunete ji před nebo za jinou operaci téhož upnutí. Obojí spouští stejný vratný příkaz, takže jedno vrácení zpět přesun zruší. Přesun operace do jiného upnutí se odmítne: operace patří k jednomu upnutí, proto ji místo toho vytvořte tam.

Pořadí se ukládá s projektem a je to jediné pořadí programu. Čte ho postprocesování, stejně jako simulace a výpočet zbytkového materiálu, takže to, co vidíte v prohlížeči, se postprocesuje a simuluje. Viz [Postprocesování](@/guide/check-and-post/posting.md).

### Pozdější operace vidí ty dřívější

Samotné druhy operací popisují [Operace](@/guide/operations/_index.md).

CamCraft provádí řezy do polotovaru postupně v pořadí programu, takže operace vidí materiál, který po sobě zanechaly dřívější operace:

- **3D Pocket** má volbu **Rest roughing**: závěrečnou sérii průchodů s polovičním krokem, která řezem odebere to, co nechaly stát průchody po úrovních.
- Kontroly dosahu a držáku nástroje u operace **Drill** čtou povrch, který zanechaly dřívější operace daného upnutí. Vrtání po kapse se posuzuje vůči dnu kapsy, ne vůči původnímu vršku polotovaru.
- Nové upnutí může převzít jako polotovar to, co po sobě zanechá předchozí upnutí, takže ověření, obrábění zbytkového materiálu a kontroly upínacích přípravků v tomto upnutí vidí obrobenou součást. Viz [Přenesení polotovaru do dalšího upnutí](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Proto může přesunutí jedné operace změnit, co dělá jiná. Po změně pořadí znovu vygenerujte operace, které následují za ní, a zkontrolujte výsledek.

### Odmítnutí závislá na pořadí

CamCraft raději odmítne, než aby vytvořil řezy špatným programem (viz [Jak číst odmítnutí](@/guide/reference/refusals.md)). Některá odmítnutí vyplývají z pořadí, protože posuzují nástroj vůči materiálu, který v daném okamžiku stojí:

- Vrták, jehož břit nedosáhne na dno díry, se odmítne hlášením, jako je "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (břit nástroje dosahuje jen do uvedené hloubky v mm – za ní stopka najíždí posuvovou rychlostí do neobrobeného polotovaru, jde o kolizi). Protože kontrola čte polotovar po dřívějších operacích, přesunutí vrtáku za kapsu, která snížila povrch, může odmítnutí odstranit a přesunutí před kapsu ho může vrátit.
- Stopka nebo držák nástroje, které se nacházejí ve volném prostoru, protože dřívější operace daného upnutí tam materiál odebrala, se jako kolizní neoznačí. CamCraft každé takové zjištění u stopky nebo držáku znovu prověří vůči tomu, co nechaly stát dřívější operace, stejně jako u rychloposuvů a zanoření. Zjištění kolize zůstává v platnosti u rychloposuvu, u pohybu s naklopením a u prvního pohybu cyklu a také všude, kde dřívější materiál nelze přečíst. Držák nad materiálem, který stále stojí, se nadále odmítá.
- Závitník se posuzuje podle jádra svého závitu. Závitník, jehož stoupání je tak hrubé, že nezůstane žádné jádro, se odmítne hlášením, které ho jmenuje ("tap leaves no thread core" (závitník nenechává jádro závitu)).

Posuzuje se i pořadí. Závitník nebo závitová fréza se porovnávají s polotovarem, který po sobě zanechá předcházející část programu: díra, kterou žádná dřívější operace daného upnutí neotevřela dost hluboko, se odmítne hlášením, které ji jmenuje ("the hole at (x, y) is not drilled yet" (díra na uvedené pozici ještě není vyvrtaná)). Seřaďte navrtání, vrtání a potom řezání nebo frézování závitu a ověřte to simulací.

Průchozí díra může pod součástí vyústit do volného prostoru. Když vrták prošel patkou do mezery, například do mezery mezi dvěma oky vidlice nebo do volného prostoru pod převisem, závitník nebo závitová fréza mohou sjet dolů do této mezery. Kontrola čte materiál, který nad dírou skutečně zanechaly dřívější operace, nejen horní povrch. Polotovar, který žádný vrták neotevřel, se nadále odmítá.

### Simulace jako kontrola

Před postprocesováním projděte **Simulate** krok za krokem v pořadí programu a pomocí **Deviate** zjistěte, kde zůstal materiál nebo kde program řezem zasáhl do součásti. Špatné pořadí se často projeví nejdříve tam: nástroj v řezu naprázdno, dokončovací průchod, který narazí na silné osazení, vrták vnikající do neobrobeného polotovaru.

## Řešený příklad

Malá deska 80 x 50 x 20 mm s kapsou, čtyřmi průchozími dírami a zkosenou vnější hranou. První návrh v pořadí, v jakém byly operace vytvořeny:

| # | Operace | Nástroj |
|---|---|---|
| 1 | Zkosení vnější hrany | Fréza na srážení hran 90 stupňů |
| 2 | Kapsa (dokončení, plná hloubka) | Stopková fréza 6 mm |
| 3 | Vrtání čtyř děr | Vrták 8 mm |
| 4 | Čelní frézování horní plochy | 50 mm fréza pro čelní frézování |
| 5 | Kapsa (hrubování) | 12 mm stopková fréza |

Po změně pořadí v prohlížeči (nebo pomocí `reorder_operation`):

| # | Operace | Nástroj |
|---|---|---|
| 1 | Čelní frézování horní plochy | 50 mm fréza pro čelní frézování |
| 2 | Kapsa (hrubování) | 12 mm stopková fréza |
| 3 | Kapsa (dokončení) | Stopková fréza 6 mm |
| 4 | Vrtání čtyř děr | Vrták 8 mm |
| 5 | Zkosení vnější hrany | Fréza na srážení hran 90 stupňů |

Proč je druhé pořadí lepší:

- Čelní frézování se přesune na začátek, takže každá další hloubka se měří od horní plochy po řezu.
- Kapsa je rozdělena na hrubování a následné dokončení. Velká fréza odebere většinu materiálu a malá jen začistí a dokončí, místo aby malá fréza dělala všechno.
- Díry přicházejí na řadu po kapse, takže vrtáku nepřekáží hrubá stěna kapsy a jeho dosah se kontroluje vůči povrchu, který tam v tu chvíli je.
- Zkosení se dělá jako poslední, až jsou hotové horní plocha a hrany kapsy, které sráží, takže na něm žádný pozdější průchod nezanechá otřep.
- Velké nástroje jdou jako první a jemné dokončování jako poslední.

Abyste z prvního seznamu dostali druhý, přesuňte "Face top" (čelní frézování horní plochy) a hrubování kapsy na začátek, za ně dokončení kapsy a operaci s vrtákem a "Chamfer outer edge" (zkosení vnější hrany) na konec. Potom před postprocesováním spusťte simulaci a zkontrolujte výsledek.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
