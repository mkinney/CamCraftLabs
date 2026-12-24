+++
title = "Soustružnické operace (operace soustružení)"
description = "Jeden oddíl pro každý druh soustružení: k čemu slouží, jeho hlavní nastavení a výchozí hodnoty, jaký nástroj používá a s jakými odmítnutími se setkáte nejčastěji."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka je referencí pro druhy operací ve skupině **Turning** na pásu karet [operací](@/guide/operations/_index.md): Facing (čelní soustružení), Profile Rough (hrubování profilu), Profile Finish (dokončování profilu), Groove Rough (hrubování drážky), Groove Finish (dokončování drážky), Part (upíchnutí), Threading (řezání závitu), Chamfer (zkosení), Taper (kužel), Multi-Pass (víceprůchodové soustružení), Form (tvarové soustružení) a Bore (soustružení otvoru). Pás karet je zobrazuje v dokumentu pro soustruh nebo mill-turn (poháněné nástroje). Samotné karty popisuje uvedená stránka; co odmítnutí znamená obecně, najdete v části [Jak číst odmítnutí](@/guide/reference/refusals.md).

> **Dva významy pojmu „mill-turn“.**
>
> - **Mill-turn (poháněné nástroje)**: soustruh nebo multifunkční soustružnické centrum, které také frézuje poháněnými nástroji v revolverové hlavě, obvykle s osou C a někdy s osou Y. To je druh stroje, který CamCraft nazývá **Mill-turn**: vestavěný `millturn.mch` (Multitasking 5-axis) a karta **Mill-turning** na pásu karet.
> - **Soustružení na frézce**: frézka použitá jako soustruh. Součást se otáčí ve vřetenu frézky, soustružnické nástroje stojí na stole a každý nástroj má vlastní posunutí počátku. Tento režim upnutí je dostupný přes MCP v návaznosti na průzkum v #2580. Umožňuje soustružení a vrtání vrtákem v ose, ale odmítá frézování a vrtání příčných otvorů. Kompletní postup v uživatelském rozhraní a postprocesování zatím není k dispozici.
>
> V této příručce znamená „mill-turn“ vždy druh s poháněnými nástroji.

Délky jsou v mm (v palcovém dokumentu v palcích), posuvové rychlosti v mm/min (in/min). Níže uvedené výchozí hodnoty má nově vytvořená operace: posuvová rychlost 1200, posuvová rychlost zanoření 300, výška bezpečné vzdálenosti 25 nad horní plochou polotovaru, Top of Part Z na horní úrovni modelu, spodní výška (Bottom of Part Z nebo rovina upíchnutí Parting Plane Z) na spodní úrovni modelu a tolerance 0.05. Výjimkou je čelní soustružení: začíná na horní ploše polotovaru a soustruží čelo dolů až k horní úrovni modelu. Operace, u které byl změněn druh, si ponechá čísla, která už měla.

Modrá ukazuje pohyb operace; čárkovaná oranžová ukazuje nájezd a odskok; šedá ukazuje obrobek. Tato schémata nejsou vygenerované NC dráhy a nemají žádné měřítko.

## Co mají všechny druhy soustružení společné

**Počáteční a výjezdové body.** Druh soustružení pracuje s modelem orotovaným kolem jeho osy: jeho mezí je vlastní silueta soustruženého profilu, odečtená mezi oběma výškami, a nastavení hranice (Boundary) neplatí. Každý druh kromě Řezání závitu má na kartě Geometry volby **Start point** a **Exit point**, z nichž každá je bod v rovině (Z, X) soustruhu (MCP: `picks`, kde každý vybraný bod uvádí své `z` a poloměr se odečítá kolem osy soustružení). První průchod začíná v počátečním bodě a poslední průchod odjíždí ve výjezdovém bodě. Pokud žádný bod není zadán, dráha je stejná jako dříve. Řezání závitu si ponechává vlastní pravidlo pro počátek. Bod, který nelze použít, je odmítnut s uvedením názvu operace a bodu:

- Facing (čelní soustružení), Profile Rough (hrubování profilu), Profile Finish (dokončování profilu), Chamfer (zkosení), Taper (kužel) a Multi-Pass (víceprůchodové soustružení) (druhy s břitovou destičkou se špičkou): bod musí být mimo materiál, rychloposuv k němu a od něj nesmí křížit tyč a pohyb posuvovou rychlostí mezi bodem a řezem musí držet špičku mimo součást. Nemožný bod je odmítnut s uvedením jeho názvu.
- Groove Rough (hrubování drážky) a Groove Finish (dokončování drážky): pravidlo pro nůž testuje šířku nože, ne jednu kružnici. Odmítnuty jsou všechny tyto případy: bod uvnitř poloměru tyče nebo před volným koncem tyče o polovinu šířky nože; rychloposuv, který kříží tyč; pohyb posuvovou rychlostí, jehož pás se dotýká součásti zvětšené o přídavek (takže by některá strana nože prošla stěnou drážky); pohyb posuvovou rychlostí, který nepřichází po délce nože; a bod na dráze nože, která obsahuje oblouk.
- Upíchnutí zachovává střed řezné spáry, obě boční strany nože a vybraný kus; závěrečná kontrola řezné spáry probíhá po celé dráze. Tvarové soustružení zachovává profil vypuklého břitu a radiální řez v každé prohlubni a změna v Z probíhá mimo materiál na zvoleném poloměru. Soustružení otvoru přijímá poloměr na radiálním nájezdu nebo odjezdu mezi vystředěnou špičkou a stěnou a na poloměru vystředěné špičky souřadnici Z podél osové trasy. Soustružení otvoru kontroluje špičku, hlavu a stopku vůči součásti, surovému polotovaru a dokončeným řezům a odmítá diagonální trasu, kterou nedokáže prověřit. Kontrola celé břitové destičky zahrnuje pevné upínací přípravky a rotující čelisti a při postprocesování se opakuje vůči aktuálnímu umístění přípravku. Vybraný bod vedle místního osazení může být odmítnut, protože obálka bezpečné vzdálenosti u vnějších druhů je konzervativní.

**Nástroj.** Každý druh operace kontroluje druh svého nástroje: Facing (čelní soustružení), Profile Rough (hrubování profilu), Profile Finish (dokončování profilu), Chamfer (zkosení), Taper (kužel) a Multi-Pass (víceprůchodové soustružení) používají soustružnickou břitovou destičku; Groove Rough (hrubování drážky), Groove Finish (dokončování drážky) a Part (upíchnutí) zapichovací nůž; Threading (řezání závitu) závitovou břitovou destičku; Form (tvarové soustružení) tvarový nůž; Bore (soustružení otvoru) vyvrtávací tyč. Nesprávný nástroj je odmítnut s uvedením jeho názvu ("'<tool>' is a <kind>; a <operation> operation cuts with a ...") (nástroj je jiného druhu, než jakým daná operace provádí řez). Poloměr špičky destičky, šířka nože, šířka a úhel profilu závitové destičky a šířka pásu a poloměr vypuklého břitu tvarového nože se nastavují u nástroje, ne u operace.

**Osa vřetena.** Program pro soustruh vztahuje každý průměr k ose Z světového souřadného systému prostřednictvím posunutí počátku. Součást, jejíž osa je od světové osy Z odkloněna nebo je mimo počátek o víc, než dokáže postprocesor zapsat, je odmítnuta, a to před generováním i znovu v postprocesoru: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (osa rotace součásti není vřeteno soustruhu; srovnejte osu součásti se světovou osou Z a přesuňte na ni posunutí počátku).

**Řezná rychlost a posuv na otáčku.** Soustružnická břitová destička, zapichovací nůž, tvarový nůž nebo vyvrtávací tyč mohou mít na stránce nástroje zadané údaje pro soustružení: **Surface speed** (m/min, v palcovém dokumentu ft/min), **Feed per rev** (mm/rev) a vlastní **Max rpm**. Je-li řezná rychlost zadána, každý druh soustružení kromě Řezání závitu postprocesuje konstantní řeznou rychlost (G96); není-li zadána, postprocesují se otáčky nástroje (G97). Řezání závitu vždy běží s konstantními otáčkami: synchronizovaný průchod je vyžaduje. Návrh na kartě Feeds vychází z oběžného průměru polotovaru; po použití nastaví posuvové rychlosti v mm/min, které se postprocesují jako posuv na otáčku z tabulky.

**Strop otáček.** Upnutí může uvádět jmenovité maximální otáčky svého sklíčidla nebo kleštiny (řádek upínání obrobku na stránce Setups). Konstantní řezná rychlost se omezí na nejnižší z těchto mezí: stroje, nástroje a této. Úsek s konstantními otáčkami, který tuto mez překračuje, se při postprocesingu odmítne a nikdy se potichu neomezí: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Držák.** Těleso nástroje upnutého na soustruhu se při každém pohybu kontroluje vůči polotovaru v jeho stavu v daném okamžiku; materiálu se smí dotýkat jen řezná stopa.

**Ne na vřetenu obrobku.** Postprocesor pro soustruh otáčí obrobkem u druhů soustružení a u operace vrták na ose vřetena. Druh frézování odeslaný do postprocesoru pro soustruh se odmítne ("a <kind> operation would be posted on the work spindle
- ..."), ledaže jeho dráha uvádí úhel C: v takovém případě jde o práci s poháněným nástrojem, kdy se nástroj otáčí a obrobek je držen v ose C.

## Facing (čelní soustružení)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Boční pohled na radiální průchody při čelním soustružení konce rotující tyče.](../../../operation-paths.svg#Facing)

**Účel:** čelní soustružení konce tyče kolmo k ose s postupným přísuvem od vrchu součásti k rovině čelního soustružení. Zvolte je k začištění konce před obráběním profilu; profilový druh soustruží podél tyče, ne napříč jejím koncem.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Rovina čelního soustružení Z | 25 nad vrchem polotovaru / vrch polotovaru / vrch modelu |
| Výšky | Hloubka řezu (osový přísuv na stupeň) | 0.5 |
| Průchody | Tolerance | 0.05 |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

Hloubka řezu musí zůstat menší než dvojnásobek poloměru špičky destičky, jinak by mezi stupni zůstal stát hřebínek.

**Běžná odmítnutí:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"; "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"; "nothing to face - the facing plane stands at or above the top of both the part and its stock"; "the facing ladder would run ... stations - the stepdown is far too fine ...".

## Profile Rough (hrubování profilu)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Boční pohled na po sobě jdoucí průchody hrubování vně soustruženého profilu.](../../../operation-paths.svg#ProfileRough)

**Účel:** hrubování vnějšího profilu po radiálních stupních směrem dolů s ponecháním vrstvy pro dokončovací průchod. Zvolte je před operací Profile Finish (dokončování profilu); pro hrubování a dokončování v jedné operaci zvolte Multi-Pass.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Výšky | Hloubka řezu (radiální vrstva na stupeň) | 0.5 |
| Výšky | Přídavek k ponechání | 0.25 |
| Průchody | Tolerance | 0.05 |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

Nástroj provede zanoření na jednom konci okna a na druhém vyjede ven.

Profile Rough (hrubování profilu) přijímá rotační součást s kuželem a pravoúhlými osazeními. Generování, které takový model odmítlo, protože jeho normály neměly společnou osu rotace, nyní znovu proloží společný bod normál faset v rámci obvyklé tolerance vzdálenosti a nové proložení použije jen tehdy, když každý původní kontakt zůstane v této toleranci. Kontroly dosedání a odmítnutí si zachovávají své meze a součást s velkým výstupkem mimo osu se nadále odmítne hlášením, které ji jmenuje.

**Běžná odmítnutí:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"; "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."; "nothing to turn - the height window holds no length of the bar"; "the roughing ladder holds no rung"; "the roughing ladder would run ... radial rungs - the stepdown is far too ...".

## Profile Finish (dokončování profilu)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Boční pohled na jeden průchod dokončování podél soustruženého profilu.](../../../operation-paths.svg#ProfileFinish)

**Účel:** jeden přejezd špičky destičky podél hotového profilu. Zvolte je po operaci Profile Rough (hrubování profilu) (nebo u polotovaru, který se již blíží výslednému tvaru).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Průchody | Tolerance | 0.05 |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

Hloubka řezu zde není: vzorem je jeden přejezd.

**Běžná odmítnutí:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"; "nothing to turn - the height window holds no length of the bar"; "the turned profile has nothing to ride".

## Groove Rough (hrubování drážky)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Boční pohled na po sobě jdoucí zanoření nože napříč drážkou.](../../../operation-paths.svg#GrooveRough)

**Účel:** zhotovení drážky zapichovacím nožem, zanoření po zanoření, s vrstvou ponechanou na stěnách a dně. Zvolte je místo operace Profile Rough (hrubování profilu) tam, kde má profil vybrání (drážku, na kterou destička se špičkou nedosáhne); dokončete operací Groove Finish (dokončování drážky).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Výšky | Hloubka řezu | 0.5 |
| Výšky | Přídavek k ponechání | 0.25 |
| Průchody | Tolerance | 0.05 |
| Posuvové rychlosti | Posuvová rychlost zanoření | 300 |

Šířka nože je šířkou prořezu: drážka vzniká řezy po jednotlivých středech napříč oknem.

**Běžná odmítnutí:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"; "a blade of width ... cuts no band ..."; "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"; "grooving needs a positive stepdown"; "the center sweep would run more than ... passes - the blade is far too narrow for the window ...".

## Groove Finish (dokončování drážky)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Boční pohled na zanoření nože až na hotové dno drážky.](../../../operation-paths.svg#GrooveFinish)

**Účel:** jedno zanoření na každý střed až na dno drážky, bez ponechaného přídavku. Zvolte je po operaci Groove Rough (hrubování drážky).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Průchody | Tolerance | 0.05 |
| Posuvové rychlosti | Posuvová rychlost zanoření | 300 |

**Běžná odmítnutí:** odmítnutí kvůli oknu a noži jako u operace Groove Rough (hrubování drážky) a "nothing to groove - the height window holds no length of the bar".

## Part (upíchnutí)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Boční pohled na jednu radiální dráhu upíchnutí směrem k ose vřetena.](../../../operation-paths.svg#Part)

**Účel:** upíchnutí hotové součásti z tyče zapichovacím nožem v rovině upíchnutí. Řada stupňů postupuje dolů celou výškou tyče a poslední stupeň přivede špičku na osu. Zvolte je jako poslední.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Rovina upíchnutí Z | 25 nad vrchem polotovaru / spodek modelu |
| Výšky | Hloubka řezu (radiální přísuv na stupeň) | 0.5 |
| Průchody | Tolerance | 0.05 |
| Průchody | Součástí je | Odříznutý kus |
| Průchody | Zadní přídavek | 0 |
| Posuvové rychlosti | Posuvová rychlost zanoření | 300 |
| Podavač tyčí | Zavést tyč před řezem / Posun tyče | vypnuto / Doraz podavače |
| Podavač tyčí | Vyjmout součást po řezu / Předat na protivřeteno | vypnuto / vypnuto |
| Podavač tyčí | Rozpočet dotykové sondy | Vypnuto |

**The part is** určuje, který kus je hotovou součástí. **Cut-off piece** ponechá jako součást kus oddělený řezem z volného konce. **Chuck piece** ponechá jako součást kus ve sklíčidle a z volného konce odřízne krátký zbytek. Celý prořez zůstává na odpadové straně roviny upíchnutí.

**Back stock** posune celý prořez dál od roviny upíchnutí. Součást si na svém čele ponechá toto množství materiálu pro pozdější čelní soustružení. Při nule leží bok nože na rovině.

Karta Podavač tyčí netvaruje žádnou dráhu nástroje: určuje, co postprocesovaný program signalizuje kolem řezu. **Transfer to sub-spindle** se odmítne při kontrole programu u stroje, který neuvádí druhé vřeteno. **Probe budget** zařadí do výstupu měření hotové součásti a zablokuje postprocesing, když materiál nad modelem tento rozpočet překračuje.

**Běžná odmítnutí:** "nothing to part - the parting plane stands off the end of the bar"; "nothing to part - the parting plane stands in the air past the bar's top"; "parting needs a positive stepdown".

## Threading (řezání závitu)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Pohled na synchronizované šroubovicové průchody řezání závitu na rotující tyči.](../../../operation-paths.svg#Threading)

**Účel:** jednobřité řezání modelovaného závitu (rotační průřez tvaru V) závitovou destičkou v průchodech s rostoucí hloubkou. Každý průchod směřuje ke sklíčidlu.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Průchody | Tolerance | 0.05 |
| Průchody | Stoupání | 2 |
| Průchody | Hloubka | 1.08 |
| Průchody | Přísuv | 0.4 |
| Průchody | Směr závitu | Pravý |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

Úhel tvaru V vychází z nástroje (z jeho úhlu profilu), ne z operace. Pravý závit se postprocesuje s M03, levý s M04 a s destičkou namontovanou pro opačné otáčení. Řezání závitu vydává konstantní otáčky (G97).

**Repeat each depth**, na kartě Passes ve výchozím stavu vypnuto, opakuje každý průchod hrubování ve stejné hloubce, na stejném boku a ve stejné fázi šroubovice. Neopakuje průchody dokončování ani vyjiskřovací průchody na dně závitu. Výstup G32/G33 tyto opakované průchody obsahuje; cykly G76 u Fanuc a Tormach PathPilot tuto volbu odmítají, protože tyto cykly provedou v každé hloubce hrubování jen jeden řez.

S volbou postprocesoru Fanuc **G76** popisují přídavek na dokončení a počet vyjiskřovacích průchodů ověřené průchody. Výchozí metrický závit nyní zapisuje `R0.4` místo `R0`, aby nevznikl další průchod v plné hloubce. Výchozím výstupem zůstává G32. G76 odmítá střídavý přísuv, závit na jeden průchod nebo zdvojený úhel boku mimo hodnoty 0, 29, 30, 55, 60 nebo 80 stupňů. Odmítá také rozvrh se zaokrouhlenými hodnotami slov, který nemůže odpovídat ověřenému počtu průchodů. Jde o softwarové kontroly; chování G76 s přísuvem po boku u systému Fanuc je stále třeba ověřit zkušebním během na řídicím systému. Před obráběním si přečtěte program a ověřte cyklus řídicího systému.

Jádro pro závity odmítne stoupání, hloubku nebo přísuv, které nejsou konečné a kladné, a posuvovou rychlost nebo posuvovou rychlost zanoření, které nejsou konečné, a v hlášení je jmenuje. Nezapíše pro ně žádné pohyby.

**Běžná odmítnutí:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (není co závitovat: v okně není žádná prohlubeň pod povrchem tyče; závitování řeže MODELOVANÝ závit); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (destička se do stoupání nevejde: tvar V je širší než drážka, kterou má vyříznout); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (závit této hloubky na tyči s tímto poloměrem vrcholu zasahuje za osu); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (hloubka závitu je v rámci jeho tolerance, takže prohlubeň nelze odlišit od vrcholu: prohlubte závit nebo zpřísněte toleranci); "the bar's axis stands ... degrees off the spindle ..." (osa tyče je odchýlená od vřetena); "the thread would run more than ... turns ..." (závit by měl více než uvedený počet otáček); "threading needs a positive pitch" (závitování vyžaduje kladné stoupání; nebo hloubku, nebo přísuv).

## Chamfer (zkosení)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Boční pohled na průchod při soustružení přes modelované zkosení.](../../../operation-paths.svg#Chamfering)

**K čemu:** kopírování zkosení, které model už má, pod zadaným úhlem, pomocí destičky pro soustružení. Zvolte ji místo operace Profile Finish, když chcete jeden modelovaný kužel obrobit samostatným řezem uvnitř úzkého okna.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Průchody | Tolerance | 0.05 |
| Průchody | Úhel od válce | 45° |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

**Běžná odmítnutí:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (model v tomto okně není zkosení se zadaným úhlem: jeho povrch je v dané poloze mimo zadaný kužel; vymodelujte plochu, nebo na ni okno zužte); "a chamfer of ... degrees is a face - facing is its own kind" (zkosení s tímto úhlem je čelní plocha: čelní soustružení je samostatný typ operace); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (zkosení s tímto úhlem je válec: tento typ operace umí jen kužel).

## Taper (kužel)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Boční pohled na průchod soustružení podél modelovaného kužele.](../../../operation-paths.svg#TaperTurning)

**K čemu:** kopírování modelovaného kužele mezi dvěma zadanými průměry pomocí destičky pro soustružení.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Průchody | Tolerance | 0.05 |
| Průchody | Spodní průměr / Horní průměr | 20 / 16 |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

Průměry jsou příslib, který musí model dodržet v rámci tolerance.

**Běžná odmítnutí:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (model neodpovídá zadanému kuželu: jeho povrch je v dané poloze mimo linii kužele; vyhrubujte tyč v jeho blízkosti, nebo kužel zapracujte do profilu modelu); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (tento průměr není platný rozměr: konce kužele leží na ose nebo …); "a taper that stands on the axis at both ends is a line, not a part ..." (kužel, jehož oba konce leží na ose, je čára, ne součást).

## Multi-Pass (víceprůchodové soustružení)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Boční pohled na průchody hrubování a dokončování podél soustruženého profilu.](../../../operation-paths.svg#MultiPassTurning)

**K čemu:** hrubování a dokončování vnějšího profilu v jedné operaci: odstupňované průchody jako u Profile Rough a po nich dokončovací průchody, které si mezi sebe rozdělí ponechaný přídavek. Zvolte ji místo dvojice Profile Rough a Profile Finish, když obojí zvládne jeden nástroj.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Průchody | Tolerance | 0.05 |
| Průchody | Hloubka řezu | 0.5 |
| Průchody | Přídavek k ponechání | 0.25 |
| Průchody | Průchody dokončování | 3 |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

**Běžná odmítnutí:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (víceprůchodové soustružení bez průchodu dokončování ponechá na součásti materiál polotovaru: za profil odpovídá dokončování); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (tolik průchodů dokončování je leštění, ne soustružnický program: tento typ operace omezuje počet odstupňovaných průchodů na šedesát čtyři); odmítnutí operace Profile Rough týkající se hloubky řezu a přídavku na dokončení.

## Form (tvarové soustružení)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Boční pohled na tvarový nástroj zanořující se do zakřivené drážky.](../../../operation-paths.svg#FormTurning)

**K čemu:** zapíchnutí modelovaného tvaru (rotační drážky se zakřiveným dnem) tvarovým nožem, jehož broušené zaoblení břitu tomuto tvaru odpovídá. Zvolte ji místo operace Groove Rough, když je dno obloukem, který nese sám tvarový nůž.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Průchody | Tolerance | 0.05 |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

Žádnou hloubku nenastavujete: určuje ji model a zaoblení břitu je dáno nástrojem.

**Běžná odmítnutí:** "nothing to form - no surface stands ... down from the bar in this window ..." (není co tvarovat: v tomto okně není pod povrchem tyče žádná plocha); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (zaoblení s tímto poloměrem vůbec není oblouk: rovné dno je práce pro širokou čepel); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (takto široký břit je vybroušen za dosah vlastního zaoblení: vybruste jej užší, nebo s mělčím zaoblením); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (okno obsahuje více tvarových ploch, než toto jádro naprogramuje v jedné operaci: rozdělte okno); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (zaoblení odpovídající prohlubni v dané poloze leží na ose nebo ji přesahuje: to je díra a díry se obrábějí vyvrtáváním).

## Bore (vyvrtávání otvoru)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Boční pohled na vyvrtávací tyč sledující stěnu existující díry.](../../../operation-paths.svg#BoringTurning)

**K čemu:** soustružení vnitřní stěny díry, kterou součást už má, vyvrtávací tyčí, která se po stěně vede svou špičkou. Zvolte ji pro vnitřní průměr, který model má; kde je model na ose plný, operace se odmítne, protože vyvrtávání nevrtá.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Vrch součásti Z / Spodek součásti Z | 25 nad vrchem polotovaru / vrch modelu / spodek modelu |
| Průchody | Tolerance | 0.05 |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření | 1200 / 300 |

Rozměr, který otvor dodrží, vychází z poloměru špičky tyče, nastaveného na nástroji.

**Běžná odmítnutí:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (není co vyvrtávat: v okně není žádný otevřený prostor díry; v dané poloze je na ose plný kov a vrtání tato operace neslibuje); "the window's bottom stands within the nose's reach of the hole's floor ..." (spodek okna je v dosahu špičky ode dna otvoru); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (vršek okna je v dosahu špičky od horní stěny: snižte horní Z nejvýše na uvedenou hodnotu); "nothing to bore - the window holds no wall off the axis" (není co vyvrtávat: okno neobsahuje žádnou stěnu mimo osu).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
