+++
title = "Řezání vodním paprskem"
description = "Operace Waterjet Profile: řezná spára, směr řezu, nájezdy a výjezdy, můstky, potřebný stroj s vodním paprskem a postprocesor a odmítnutí, na která narazíte nejčastěji."
weight = 7
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka je referencí k operaci **Waterjet Profile (profil vodním paprskem)**, jedinému typu ve skupině **Waterjet** na pásu karet [operací](@/guide/operations/_index.md). Samotné karty a to, co se vybírá kliknutím, popisuje uvedená stránka; co odmítnutí obecně znamená, najdete v části [Jak číst odmítnutí](@/guide/reference/refusals.md).

Délky jsou v mm (v palcovém dokumentu v palcích), posuvové rychlosti v mm/min (in/min), časy v sekundách.

Modrá ukazuje pohyb operace; čárkovaná oranžová ukazuje nájezd a odskok; šedá ukazuje obrobek. Tato schémata nejsou vygenerované NC dráhy a nemají žádné měřítko.

## Stroj, nástroj a postprocesor

**Stroj s vodním paprskem.** Operace Waterjet Profile vyžaduje upnutí, jehož strojem je stroj s vodním paprskem (viz [Stroje](@/guide/check-and-post/machines.md)).

**Tryska.** Nástrojem je **Waterjet nozzle** a její průměr je šířka řezné spáry. Jiný typ nástroje je odmítnut ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width") (pro profil vodním paprskem se upíná tryska vodního paprsku, ne jiný nástroj: její průměr je šířka řezné spáry).

**Postprocesor pro vodní paprsek.** Obecný ISO postprocesor pro abrazivní vodní paprsek (`waterjet-iso.cps`) slouží jen strojům s vodním paprskem. Pro každý obrys paprsek zapne a vypne a pro řídicí systém bez G2/G3 umí posílat oblouky jako úsečky. Když postprocesor bez obsluhy paprsku narazí na sekci vodního paprsku, upozornění postprocesoru tento postprocesor jmenovitě uvedou ("... does not define onJetOn / onJetOff - use a waterjet post") (nedefinuje onJetOn / onJetOff: použijte postprocesor pro vodní paprsek).

## Waterjet Profile (profil vodním paprskem)

{{ <icon name="op-waterjet-profile" /> }} ![Pohled shora na pohyb paprsku z bodu průstřelu v odpadu po obloukovém nájezdu a kolem vnějšího profilu v plechu.](../../../operation-paths.svg#WaterjetProfile)

**K čemu:** vyřezávání součástí z rovného plechu: jeden průchozí řez na každý obrys, s ofsetem řezné spáry na stranu odpadu, s nájezdy začínajícími v odpadu a s otvory vyříznutými před vnějším obrysem, který součást uvolní.

**Výběr:** uzavřené obrysy a otevřené úseky k řezu, na kartě Geometry. Bez výběru se řeže průchozí silueta modelu.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Šířka řezné spáry | Tryska: průměr trysky |
| Geometrie | Korekce | In computer (ofsetovaná dráha); nebo In control (v řídicím systému, G41/G42) |
| Geometrie | Směr | Vnější CW, otvory CCW; nebo Reversed: vnější CCW, otvory CW |
| Geometrie | Strana otevřeného úseku | Na středové čáře |
| Geometrie | Posílat oblouky jako úsečky | vypnuto (při zapnutí tolerance úseček 0.01) |
| Výšky | Výška bezpečné vzdálenosti (paprsek vypnutý) / Vršek plechu / Spodek plechu | z upnutí |
| Průchody | Držet přídržnými můstky | vypnuto |
| Náběh / výjezd | Tvar náběhu a výběhu | Oblouk |
| Náběh / výjezd | Délka náběhu / Délka výběhu | 3 / 2 |
| Posuvové rychlosti | Posuvová rychlost řezu | 100 |
| Posuvové rychlosti | Doba průstřelu / Zpoždění abraziva | 1 / 0 |

**Řezná spára.** Dráha je střed paprsku: každý řezný pohyb je od součásti odsazen o polovinu řezné spáry na stranu odpadu. Na vršku plechu se provádí jeden průchozí řez; hloubkové kroky nejsou.

**Přídržné můstky.** **Hold with tabs** ponechává neproříznuté mezery o hodnotě **Tab width**, které drží součást v plechu. **Automatic tabs** rozmístí zadaný počet můstků, nebo můstek po každé rozteči, rovnoměrně kolem každého vnějšího obrysu, mimo ostré rohy. Při zadané rozteči není žádný řez mezi dvěma můstky delší než tato rozteč: pokud se můstek musí posunout z rohu, CamCraft přidá ještě jeden můstek. Poloha můstku drží obrys nejbližší jejím souřadnicím X, Y. Přepsání pro obrys dá obrysu nejbližšímu svému bodu vlastní automatické můstky, nebo žádné. **Suppress an automatic tab** (karta Passes) vynechá automatický můstek nejbližší bodu, který zadáte, v mezích šířky můstku plus poloměru řezné spáry; ostatní můstky zůstanou na svých místech. Bod, který neurčuje žádný automatický můstek, nebo dva body, které určují tentýž, jsou odmítnuty a hlášení je jmenuje. MCP `edit_operation` nastaví seznam pomocí `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (karta Passes) posune první automatický můstek každého obrysu o tuto vzdálenost podél jeho řezu od středu jeho nejdelší hrany; ostatní ho následují, počet se nemění a ofset pokračuje dokola po obrysu. 0 (výchozí hodnota) rozmístí můstky tam, kde byly vždy. MCP `edit_operation` tuto hodnotu nastaví pomocí `{"tabs": {"start_offset": 10}}`.

**Rohové smyčky a přeřez.** Stejně jako u [operace Plasma Profile](@/guide/operations/operations-plasma.md) může vnější roh, v němž se řez stáčí o zadaný úhel nebo více, dostat v odpadu trojúhelníkovou nebo obloukovou smyčku, a **přeřez** vede řez každého uzavřeného obrysu dále za jeho začátek. Nastavují se přes MCP (`corner_loops` a `overcut`), s korekcí v řídicím systému (**In control**) jsou odmítnuty a posuzují se vůči součásti a sousedním součástem s ohledem na řeznou spáru. Smyčka, pro kterou není místo, se zkrátí, nebo je odmítnuta a hlášení ji jmenuje.

**Nájezdy a výjezdy.** Průstřel se provádí v odpadu. Nájezd nebo výjezd, pro který vedle součásti není místo, se zkrátí a u těsného otvoru se průstřel provede v jeho středu.

**Posuvové rychlosti.** Zadejte řezné údaje pro daný materiál a tloušťku plechu podle receptury trysky. Výchozí posuvová rychlost a doba průstřelu jsou jen bezpečný začátek.

**Běžná odmítnutí:** "waterjet profile: no contour to cut" (profil vodním paprskem: žádný obrys k řezání); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (profil vodním paprskem: spodek plechu je nad jeho vrškem); "the kerf width must be a positive number (it is ...)" (šířka řezné spáry musí být kladné číslo); "the cut feed must be a positive number (it is ...)" (posuvová rychlost řezu musí být kladné číslo).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
