+++
title = "Řezání laserem"
description = "Operace Laser Profile: řezná spára, směr řezu, náběhy a výběhy, přídržné můstky, výkon, potřebný laserový řezací stroj a odmítnutí, se kterými se setkáte nejspíše."
weight = 8
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka je referenční příručkou k operaci **Laser Profile (laserový profil)**, jedinému druhu ve skupině **Laser** na pásu karet [operací](@/guide/operations/_index.md). O samotných kartách a o tom, co se vybere kliknutím, pojednává uvedená stránka; co obecně znamená odmítnutí, popisuje stránka [Jak číst odmítnutí](@/guide/reference/refusals.md).

Délky jsou v mm (v palcovém dokumentu v palcích), posuvové rychlosti v mm/min (in/min), časy v sekundách a výkon v procentech maxima laserového zdroje.

Modrá ukazuje pohyb operace, šedá obrobek. Schéma není vygenerovaná NC dráha a nemá měřítko.

## Stroj, nástroj a postprocesor

**Laserový řezací stroj.** Laser Profile vyžaduje upnutí, jehož strojem je laserový řezací stroj (druh stroje `laser`, viz [Stroje](@/guide/check-and-post/machines.md)).

**Laserová hlava.** Nástrojem je **Laser head** a jeho průměr je šířka řezné spáry. Výchozí katalog obsahuje `LZ-KERF-020` (řezná spára 0.2 mm). Jiný druh nástroje je odmítnut ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Postprocesor Grbl 1.1 Laser.** Dodávaná šablona stroje `Grbl laser cutter (template)` (režim stroje **Laser cutting**) uvádí postprocesor `Grbl 1.1 Laser` a je to jediný postprocesor, který laserový řezací stroj dostane. Pro každý řez zapíše rychloposuv do bodu propálení, propálení s konstantním výkonem (`M3` s prodlevou `G4` po dobu propálení, bez prodlevy, když je doba propálení 0), potom řez s dynamickým výkonem (`M4`) a před dalším rychloposuvem `M5`. Slovo S udává výkon: plný výkon je S1000, pokud nezměníte volbu postprocesoru `maxPower`. Hlavička programu vás vyzve, abyste před spuštěním nastavili v řídicím systému `$32=1` (laserový režim) a `$30` na tuto hodnotu.

Postprocesor odmítne a v hlášení jmenuje: úsek bez výkonu laseru (dráhu frézování, plazmy nebo vodního paprsku), stroj, který není laserový řezací stroj, otáčky vřetena, chladicí kapalinu, korekci v řídicím systému (**In control**, G41/G42), řez, který mění Z, pevný cyklus a řez mimo uvedený pojezd. Jiný postprocesor na laserovém řezacím stroji je odmítnut a hlášení ho jmenuje. Simulace polotovaru úběr laserem neposuzuje.

## Laser Profile (laserový profil)

{{ <icon name="op-laser-profile" /> }} ![Pohled shora na paprsek, který nejprve vyřízne otvor z propálení uvnitř něj a potom obrys desky z propálení v odpadu.](../../../operation-paths.svg#LaserProfile)

**K čemu:** vyřezávání součástí z plochého plechu laserovým paprskem: jeden průchozí řez na každý obrys, s ofsetem řezné spáry na stranu odpadu, s náběhy, které začínají v odpadu, a s otvory vyříznutými dříve než vnější obrys, který součást uvolní. Řez se řídí stejnými pravidly jako [operace Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Výběr:** uzavřené obrysy a otevřené úseky k řezání, na kartě Geometry. Bez výběru řeže průchozí siluetu modelu. Jako zdroj funguje také celý umístěný DXF profil: každý řetězec náčrtu se čte podle jeho umístění, řezná spára leží na straně odpadu (vně vnějšího obrysu, uvnitř otvoru) a otvory se řežou jako první. Smyčka, která není platná, je odmítnuta a hlášení ji jmenuje. Vybrané řetězce DXF profilu jsou nadále odmítány a hlášení je jmenuje.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Šířka řezné spáry | Laserová hlava: průměr laserové hlavy |
| Geometrie | Korekce | In computer (ofsetovaná dráha); nebo In control (v řídicím systému, G41/G42) |
| Geometrie | Směr | Vnější CW, otvory CCW; nebo Reversed: vnější CCW, otvory CW |
| Geometrie | Strana otevřeného úseku | Na středové čáře |
| Geometrie | Posílat oblouky jako úsečky | vypnuto (při zapnutí tolerance úseček 0.01) |
| Výšky | Výška bezpečné vzdálenosti (paprsek vypnutý) / Horní plocha plechu / Spodní plocha plechu | z upnutí |
| Průchody | Držet přídržnými můstky | vypnuto |
| Náběh / výjezd | Tvar náběhu a výběhu | Oblouk |
| Náběh / výjezd | Délka náběhu / Délka výběhu | 2 / 1 |
| Posuvové rychlosti | Posuvová rychlost řezu | 600 |
| Posuvové rychlosti | Výkon | 50 % |
| Posuvové rychlosti | Doba propálení | 0.5 |

**Řezná spára.** Dráha je střed paprsku: každý řezný pohyb vede o polovinu řezné spáry od součásti na straně odpadu. Na horní ploše plechu se provede jeden průchozí řez; nejsou žádné hloubkové kroky.

**Přídržné můstky.** **Hold with tabs** ponechává neproříznuté mezery o hodnotě **Tab width**, které drží součást v plechu. **Automatic tabs** rozmístí zadaný počet můstků, nebo můstek po každé rozteči, rovnoměrně kolem každého vnějšího obrysu, mimo ostré rohy. Při zadané rozteči není žádný řez mezi dvěma můstky delší než tato rozteč: pokud se můstek musí posunout z rohu, CamCraft přidá ještě jeden můstek. Poloha můstku drží obrys nejbližší jejím souřadnicím X, Y. Přepsání pro obrys dá obrysu nejbližšímu svému bodu vlastní automatické můstky, nebo žádné. **Suppress an automatic tab** (karta Passes) vynechá automatický můstek nejbližší bodu, který zadáte, v mezích šířky můstku plus poloměru řezné spáry; ostatní můstky zůstanou na svých místech. Bod, který neurčuje žádný automatický můstek, nebo dva body, které určují tentýž, jsou odmítnuty a hlášení je jmenuje. MCP `edit_operation` nastaví seznam pomocí `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (karta Passes) posune první automatický můstek každého obrysu o tuto vzdálenost podél jeho řezu od středu jeho nejdelší hrany; ostatní ho následují, počet se nemění a ofset pokračuje dokola po obrysu. 0 (výchozí hodnota) rozmístí můstky tam, kde byly vždy. MCP `edit_operation` tuto hodnotu nastaví pomocí `{"tabs": {"start_offset": 10}}`.

**Rohové smyčky a přeřez.** Stejně jako u [operace Plasma Profile](@/guide/operations/operations-plasma.md) může vnější roh, v němž se řez stáčí o zadaný úhel nebo více, dostat v odpadu trojúhelníkovou nebo obloukovou smyčku, a **přeřez** vede řez každého uzavřeného obrysu dále za jeho začátek. Nastavují se přes MCP (`corner_loops` a `overcut`), s korekcí v řídicím systému (**In control**) jsou odmítnuty a posuzují se vůči součásti a sousedním součástem s ohledem na řeznou spáru. Smyčka, pro kterou není místo, se zkrátí, nebo je odmítnuta a hlášení ji jmenuje.

**Výkon.** Výkon se udává v procentech maxima zdroje: více než 0 a nejvýše 100. Stránka na výkon mimo tento rozsah upozorní a příkaz ho odmítne.

**Posuvové rychlosti.** Výkon a posuvovou rychlost pro daný materiál a tloušťku plechu zadejte podle řezných údajů zdroje. Výchozí hodnoty jsou jen počáteční.

**Častá odmítnutí:** "laser profile: no contour to cut" (žádný obrys k řezání); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (výkon je mimo dovolený rozsah maxima zdroje); "laser profile: the kerf width must be a positive number (it is ...)" (šířka řezné spáry musí být kladné číslo); "laser profile: the sheet's bottom (...) stands above its top (...)" (spodní plocha plechu leží nad horní).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
