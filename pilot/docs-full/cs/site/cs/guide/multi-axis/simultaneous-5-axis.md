+++
title = "5osé simultánní"
description = "Swarf, Flow, obrys a hrubování s pohybující se osou nástroje: předklon, boční naklopení a mez naklopení."
weight = 4
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Při souvislém 5osém obrábění se **osa nástroje pohybuje vůči součásti**, zatímco lineární osy ji sledují. Stroj může natáčet hlavu, obrobek nebo obojí. CamCraft pro to má osm operací: 5-Axis Contour (obrys), 5-Axis Parallel (paralelní), 5-Axis Flow, Swarf, Advanced Swarf (pokročilý Swarf), Multi-Axis Rough (víceosové obrábění: hrubování), Multi-Axis Contour (víceosové obrábění: obrys) a Multi-Axis Deburr (víceosové obrábění: odjehlení), všechny ve skupině **Multi-axis**. Nastavení, výchozí hodnoty, předklon, boční naklopení, maximální naklopení, vyhýbání se stopkou a důvody odmítnutí jednotlivých operací najdete v referenční příručce [Operace víceosového obrábění](@/guide/multi-axis/operations-multiaxis.md). Tato stránka popisuje, co v této příručce chybí: co musí nabízet stroj a postprocesor, kontroly a postup.

## Co je potřeba

- Stroj, který naklápí ve dvou směrech: `tilthead.mch` je jediný dodávaný soubor se dvěma naklápěcími rotačními osami. Ukázková kolébka `ac-trunnion-mach4.mch` naklápí osou A a otáčí součást osou C, ale její postprocesor `mach4.cps` souvislý pohyb odmítá. Soubory Doosan a microARC 4 mají jediný stůl A, který dosáhne polohy jen v rovině kolmé k A; kontrola stroje odmítne polohu, které nelze dosáhnout.
- Postprocesor, který zapisuje TCP: `fanuc.cps` nebo `doosan-dnm.cps`. Všem ostatním dodávaným postprocesorům tento režim souvislého 5osého obrábění chybí. Postprocesory Tormach a Haas podporují plynulé obrábění A kolem X, což je jiný režim. Postprocesor Mach4 podporuje pouze indexované obrábění AC. Postprocesor Haas také zapíše souvislou sekci na kolébce A B bez TCP: polohy os stroje si sám vypočítá a zapíše je v inverzním čase G93 (viz [Postprocesing](@/guide/check-and-post/posting.md)).

## Checks

Viz [Kontroly](@/guide/multi-axis/checks.md). Stručně: kontrola stroje posuzuje pohyby s naklopeným nástrojem vůči pojezdu rotačních os, pravidla dosahu nakloněného nástroje posuzují stopku a držák vůči součásti a upínacím přípravkům a simulace polotovaru programy s naklápěním neposuzuje.

## Postup: dokončování přímkové stěny operací Swarf

1. Načtěte stroj `tilthead.mch` s postprocesorem `fanuc.cps` nebo `doosan-dnm.cps`.
2. Importujte součást s přímkovou stěnou (boční stěna lopatky nebo zešikmená boční stěna).
3. Přidejte **Swarf** s nástrojem typu kulový nástroj. Předklon a boční naklopení ponechte na nule, Max tilt nastavte na 90 a pole **Stepover** nechte prázdné, aby jeho hodnotu určilo Cusp height.
4. Spusťte výpočet. Pokud je model zakřivený ve dvou směrech, hlášení o odmítnutí to uvede; použijte místo toho **5-Axis Parallel**.
5. Spusťte postprocesing a před obráběním si přečtěte výsledek kontroly stroje a všechna varování.

## Neimplementováno

- Obecné vyhýbání se singularitám pro libovolné konfigurace strojů. Podporovaný řešič os A/B zachovává svůj předchozí stav a odmítá přeskoky mezi větvemi řešení během řezu, nemodeluje však dynamiku rotačních os každého řídicího systému.
- Úplná simulace kolizí s tělesem stroje. Zadané těleso vřetena se účastní kontrol upínacích přípravků; to nedokazuje, že nedojde ke kolizi u každé hlavy stroje, stolu, kabelu nebo jiné součásti.
- Posuzování programu s naklápěním v simulaci polotovaru.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
