+++
title = "Posuvové rychlosti a otáčky"
description = "Řezná rychlost, posuv na zub, záběr nástroje a ztenčování třísky a také kde je CamCraft ukládá a omezuje."
weight = 1
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Posuvová rychlost a otáčky jsou dvě čísla, která rozhodují o tom, zda bude řez rychlý, čistý a zda ho nástroj přežije: jak rychle se nástroj otáčí a jak rychle se pohybuje.

## Zásady

**Surface speed** udává, jak rychle se břit pohybuje materiálem na vnějším průměru nástroje. Závisí na materiálu obrobku a materiálu nástroje, ne na velikosti nástroje. **Chip load** (posuv na zub, `fz`) udává, kolik materiálu odebere každý břit za jednu otáčku. Příliš malá hodnota způsobuje, že břit místo řezání tře a zvyšuje se jeho opotřebení; příliš velká hodnota ho přetěžuje.

Dva vzorce, které je převádějí na nastavení stroje:

- otáčky vřetena: `n = Vc x 1000 / (pi x D)`, kde `Vc` je v m/min, `D` v mm a `n` v rpm (v palcových jednotkách `n = Vc x 12 / (pi x D)`, kde `Vc` je ve stopách za minutu a `D` v palcích);
- posuvová rychlost: `vf = fz x z x n`, kde `z` je počet břitů.

**Záběr.** Radiální záběr (`ae`, boční krok) udává, jak velká část průměru je v řezu do strany; osový záběr (`ap`, hloubka řezu) udává, jak hluboko. Velká osová hloubka při malém radiálním záběru je obvyklý způsob, jak využít celou délku břitu.

**Ztenčování třísky.** Když je radiální záběr menší než polovina průměru, každý břit opustí řez dřív, než odebere třísku plné tloušťky. Skutečná tříska je tenčí než `fz`. U řezu s pravoúhlým osazením je tento poměr `2 x sqrt(r - r^2)`, kde `r = ae / D`. Chcete-li při malém bočním kroku zachovat zamýšlenou tloušťku třísky, zvyšte naprogramovanou posuvovou rychlost tak, že ji vynásobíte převrácenou hodnotou tohoto poměru. Tato korekce má mez: při velmi malém bočním kroku koeficient neúměrně roste, proto je omezen.

**Posuvové rychlosti při zanoření a rampě.** Zanoření zatěžuje nástroj axiálně, kde je stopková fréza nejslabší a třísky nemohou odcházet, proto je posuvová rychlost při zanoření mnohem nižší než posuvová rychlost řezání. Nájezd po rampě nebo šroubovici rozloží sestup na delší dráhu.

**Posuzování řezu.** Správný zvuk je stálý a rovnoměrný. Pískání nebo drnčení znamená, že rychlost nebo záběr jsou špatně. Třísky by měly odcházet jako čisté, rovnoměrně zbarvené spirály. Modré nebo tmavé třísky u oceli, případně natavené, slepené třísky u hliníku znamenají příliš mnoho tepla na danou posuvovou rychlost. Jsou to vodítka pro první řezy, ne číselné hodnoty.

**Méně tuhý stroj** potřebuje menší záběr a nižší posuvovou rychlost dříve, než potřebuje nižší rychlost. První změnou je obvykle menší radiální záběr.

## Co dělá CamCraft

Na kartě **Feeds** u operace:

- **Spindle speed** se zobrazují a lze je upravit v ot/min, nebo jako řeznou rychlost na průměru nástroje: v m/min v milimetrovém dokumentu, ve stopách za minutu po povrchu (SFM) v palcovém. Rychlost je uložena u nástroje.
- **Feed** a **Plunge feed** jsou u operace samostatné hodnoty.
- **Climb milling** je zaškrtávací políčko (viz [Strategie drah nástroje](@/guide/fundamentals/toolpath-strategy.md)).
- Skupina **Cutting data** obsahuje materiál obrobku z dokumentu, řezný materiál nástroje (HSS nebo tvrdokov) a počet břitů. Jsou-li zadány všechny tři údaje, **Suggested** zobrazí počáteční otáčky v ot/min a posuvovou rychlost podle výše uvedených vzorců. Nic se nezmění, dokud nekliknete na **Apply suggestion**, a použití návrhu je jeden krok, který lze vrátit zpět.
- `camcraft-tools speeds` odmítne průměr nástroje, který je nulový, záporný, není konečný nebo je větší než 1000 mm, a také průměr tak malý, že otáčky vřetena nebo posuvová rychlost přetečou. V takovém případě nevypíše žádnou hodnotu. Zpráva o odmítnutí uvádí materiál nástroje a průměr. Příkaz přijímá průměr větší než 0 a nejvýše 1000 mm. Funkce **Suggest feeds and speeds** v knihovně nástrojů rovněž odmítne průměr, který není větší než nula.
- Hodnoty návrhu pocházejí z malé vestavěné tabulky skupin materiálů obrobku, včetně kovů, plastů a materiálů na bázi dřeva pro portálové frézky, s opatrnými počátečními hodnotami. Jsou to výchozí hodnoty, ne meze. Návrh dodržuje mez vřetena stroje daného upnutí. Není-li připojen žádný stroj, dodržuje mez výchozího souboru stroje, což je ten, vůči kterému postprocesor upnutí kontroluje, takže s navrženými otáčkami lze program vygenerovat. V poznámkách se to pak uvádí ("no machine is mounted on this setup: the post checks it against the default machine file" (na tomto upnutí není připojen žádný stroj: postprocesor ho kontroluje vůči výchozímu souboru stroje)). Tabulka nepokrývá každý druh nástroje: když nemůže nic navrhnout, uvede to a druh nástroje jmenuje.
- Korekce ztenčení třísky se použije jen tam, kde operace udává optimální zatížení záběru. Adaptivní hrubování ho udává.
- Soustružnické nástroje mohou udávat konstantní řeznou rychlost a posuvovou rychlost na otáčku; postprocesor pak zapíše konstantní řeznou rychlost s omezením maximálních otáček.

**Meze, které CamCraft vynucuje.** Návrh se omezí na udaný rozsah otáček vřetena a maximální posuvovou rychlost připojeného stroje a každé takové omezení je v návrhu uvedeno. Nezávisle na tom kontrola programu odmítne vygenerovat operaci, jejíž nástroj běží nad nebo pod udanými otáčkami stroje, a také operaci, jejíž odhadovaný výkon vřetena překračuje udaný výkon stroje (jen když jsou zadány stroj, materiál, břity i záběr; z nezadané hodnoty CamCraft nic nevyvozuje).

Upnutí, při kterém se obrobek otáčí, může také udávat **mez otáček upínání obrobku** (povolené otáčky sklíčidla nebo kleštiny). Při konstantní řezné rychlosti je stropem otáček nejnižší z mezí stroje, nástroje a upínání obrobku. Při konstantních otáčkách se operace překračující tuto mez odmítne a zpráva ji jmenuje; otáčky se neomezí, protože řez byl naplánován s těmito otáčkami. Patří sem i soustružení součásti upnuté ve vřetenu na frézce, které vyžaduje povolené otáčky kleštiny. Běžné frézování obrobkem neotáčí. Viz [Upnutí](@/guide/set-up/setups.md) a [Upínání obrobku](@/guide/set-up/workholding.md).

CamCraft neměří zvuk ani barvu třísek a nemodeluje tuhost stroje. Teprve na prvním řezu zjistíte, zda hodnoty vyhovují.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
