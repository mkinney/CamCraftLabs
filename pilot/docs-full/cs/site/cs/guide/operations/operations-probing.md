+++
title = "Snímání sondou"
description = "Operace Probe (snímání, které provádí dotyková sonda): co najde, její nastavení a výchozí hodnoty, co zapisuje do programu a ochrany týkající se doteku sondy."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka je referencí k **Probe** ve skupině **Drilling** na pásu karet [operací](@/guide/operations/_index.md). Samotné karty a to, co se vybere kliknutím, popisuje uvedená stránka; co obecně znamená odmítnutí, viz [Jak číst odmítnutí](@/guide/reference/refusals.md).

Délky jsou v mm (v palcovém dokumentu v palcích), posuvové rychlosti v mm/min (in/min).

Modrá ukazuje pohyb operace; čárkovaná oranžová ukazuje nájezd a odskok; šedá ukazuje obrobek. Tato schémata nejsou vygenerované NC dráhy a nemají žádné měřítko.

## Dotyková sonda (Probe)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Pohled na dotykovou sondu, která se přibližuje k povrchu, měří a odjíždí zpět.](../../../operation-paths.svg#Probe)

**K čemu:** měření součásti na stroji dotykovou sondou ve vřetenu a buď nastavení posunutí počátku podle toho, co sonda najde, nebo kontrola součásti proti modelu. Neprovádí žádný řez a neodebírá z polotovaru žádný materiál.

**Nástroj.** Dotyková sonda; cokoli jiného je odmítnuto: "a probe operation mounts a touch probe, not a ..." (operace snímání používá dotykovou sondu, ne jiný nástroj). Průměr kuličky doteku je průměr nástroje.

**Výběry.** Jeden prvek na kartě Geometry založí operaci; výběr zapíše režim, směry a očekávaný kontakt a jedno vrácení zpět to vezme zpět:

- rovinná plocha: dotyk **Face** proti její vnější normále;
- přímá hrana: dotyk **Edge** na boční ploše pod ní;
- roh: **Outside corner**, jeden dotyk v X a jeden dotyk v Y;
- kruhová svislá stěna nebo její kruhová hrana: **Bore centre** nebo **Boss centre**.

Co dotyková sonda nemůže spolehlivě sejmout, je odmítnuto: "the picked face is not planar - a face touch needs a flat face" (vybraná plocha není rovinná – dotyk na ploše vyžaduje rovinnou plochu); "the picked face looks down - the stylus only descends in Z; probe it from a side" (vybraná plocha směřuje dolů – dotek sondy v ose Z jen sjíždí; snímejte ji ze strany); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (vybraná plocha je odkloněná od os X, Y i Z – sonda snímá podél osy); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (vybraná stěna není svislá (kužel, zaoblení nebo nakloněná stěna) – střed otvoru nebo nálitku se hledá na svislé kruhové stěně).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Hledat | Plocha (Hrana, Vnější roh, Střed otvoru, Střed nálitku, Obdélníkový nálitek / stojina, Obdélníková kapsa / drážka) |
| Geometrie | Směr dotyku | -Z (roh: směry dotyku v X a Y, +Y pro Y) |
| Geometrie | Poloměr (otvor / nálitek) | 10 |
| Geometrie | Délka v X / šířka v Y (obdélník) | 0 / 0 (0 tuto osu přeskočí) |
| Geometrie | Očekávaný kontakt X / Y / Z | 0, 0, 0 (nastaví ho výběr) |
| Výšky | Výška bezpečné vzdálenosti (bezpečná rovina) | 25 nad horní plochou polotovaru |
| Průchody | Bezpečná vzdálenost pro nájezd | 5 |
| Průchody | Vzdálenost hledání dotykovou sondou | 1 |
| Průchody | Odjezd | 1 |
| Průchody | Hloubka pod hranou / odsazení od rohu | 3 / 5 |
| Posuvové rychlosti | Posuvová rychlost hledání / posuvová rychlost měření | 300 / 30 |
| Stroj | Výsledek | Nastavit G54 (Nahlásit a zastavit, Nastavit G54 až G59) |
| Stroj | Tolerance | 0.5 |

Každý dotyk se skládá z rychlého hledání, odjezdu a pomalého opakovaného měřicího snímání; střed je průměr dotyků na protilehlých stěnách. **Obdélníkový nálitek** (nebo stojina) se snímá zvenku dovnitř, dvěma dotyky v X a dvěma v Y; do **obdélníkové kapsy** (nebo drážky) se vjede v jejím středu a snímá se směrem ven. Rozměr 0 svou osu přeskočí, takže stojina nebo drážka se snímá jen v jedné ose. Obdélník udává také chybu rozměru v každé snímané ose: vzdálenost mezi oběma sepnutími minus jmenovitá vzdálenost (kulička doteku se vyruší). Kladná hodnota znamená větší prvek. Chyba rozměru se pouze hlásí; **Tolerance** platí pro střed. **Probe distance** je mez hledání za očekávaným kontaktem, ne cílová poloha: dotyková sonda se zastaví tam, kde se dotkne, a pokud do té doby nic nesepne, vyvolá alarm.

**Co zapisuje.** Postprocesor zapíše každý dotyk jako snímací pohyb (skip), odjezd jako přírůstkový pohyb z místa, kde dotek sondy sepnul, a pohyby mezi dotyky jako chráněné pohyby, které se zastaví při neočekávaném kontaktu. Pak následuje výsledek: s **Set G54..G59** se nalezená poloha zapíše do daného posunutí počátku; s **Report and stop** se nic nenastaví. V obou případech nalezená poloha, která je od modelu dál než **Tolerance**, zastaví program s hlášením a dotyk, který nic nenajde, vyvolá alarm.

**Hodnoty, které hlásí program pro Tormach (PathPilot).** Všechny hodnoty jsou v jednotce programu (palce v programu G20, mm v programu G21). Každá hodnota má ve stavovém zobrazení řádek `DEBUG`, který jednotku uvádí; program se kvůli němu nezastaví.

| Parametr | Hledat | Hodnota |
|---|---|---|
| `#190`, `#191` | každý režim | odchylka každé nalezené osy v pořadí X, Y, Z: nalezená poloha minus očekávaná poloha. U otvoru nebo nálitku udává chybu středu v X (`#190`) a v Y (`#191`) |
| `#192` | Střed otvoru, Střed nálitku, obdélník snímaný v X a Y | chyba průměru (nebo rozměru) v X: naměřený průměr z dotyků v X minus dvojnásobek hodnoty **Radius**, nebo u obdélníku naměřená délka minus **Length in X** |
| `#193` | Střed otvoru, Střed nálitku, obdélník snímaný v X a Y | chyba průměru (nebo rozměru) v Y, stejně pro dotyky v Y |

Kladná chyba průměru znamená otvor nebo nálitek, který je větší než jeho jmenovitý rozměr. Průměr je vzdálenost mezi dvěma protilehlými sepnutími plus průměr kuličky snímacího hrotu (otvor), nebo minus tento průměr (nálitek). Průměr kuličky je průměr nástroje dotykové sondy. Chyba průměru se pouze hlásí: neplatí pro ni žádná tolerance a nikdy nemění posunutí počátku. Chyba rozměru obdélníku je stejná hodnota z jeho dvou protilehlých dotyků a její řádek `DEBUG` také uvádí `DIA ERROR`. Obdélník snímaný jen v jedné ose (žebro nebo drážka) má jednu nalezenou osu: jeho odchylka je `#190` a jeho chyba rozměru je `#191`.

Postprocesory Fanuc, Haas, Sinumerik, Mazak, Doosan DNM a Tormach zapisují snímání dotykovou sondou. Postprocesory Heidenhain a Carvera snímání dotykovou sondou odmítají. Skript postprocesoru, který neumí zapsat snímací pohyb, je odmítnut hlášením, které ho jmenuje ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused") (skript nedefinuje snímací pohyb, takže operace s dotykovou sondou je odmítnuta). Postprocesor Tormach hlásí chyby rozměru otvoru, nálitku a obdélníku. Ostatní postprocesory pouze nastavují nebo kontrolují střed.

**Ochranné kontroly.**

- Každý pohyb snímacího hrotu se posuzuje vůči modelu: kulička, která se kdekoli před očekávaným kontaktem nebo po něm přiblíží k součásti na méně než svůj poloměr, znamená snímací hrot projíždějící materiálem; to se označí jako zaříznutí a postprocesování se zablokuje. Nad snímacím hrotem se posuzuje také namodelované těleso dotykové sondy.
- Vzdálenost snímání dotykovou sondou větší než 2 mm je označena ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**Častá odmítnutí:** "the back-off must not exceed the approach clearance" (odjezd nesmí překročit bezpečnou vzdálenost pro nájezd); "probe feeds must be positive and the measuring feed no faster than the seek" (posuvové rychlosti dotykové sondy musí být kladné a měřicí posuvová rychlost nesmí být vyšší než vyhledávací); "an edge is probed along X or Y, not Z" (hrana se snímá podél osy X nebo Y, ne Z); "a corner takes one X touch and one Y touch" (roh vyžaduje jeden dotyk v X a jeden v Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (v otvoru není místo pro kuličku snímacího hrotu a její odjezd); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (obdélníkový nálitek nebo kapsa potřebuje rozměr v X nebo v Y; nula osu vynechá); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (v kapse této šířky v X není místo pro kuličku snímacího hrotu a její odjezd); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (bezpečná rovina není nad snímaným prvkem dost vysoko pro kuličku snímacího hrotu a nájezd); "the probe tolerance must be positive" (tolerance dotykové sondy musí být kladná); "the work offset to set must be one of G54..G59" (nastavované posunutí počátku musí být jedno z uvedených).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
