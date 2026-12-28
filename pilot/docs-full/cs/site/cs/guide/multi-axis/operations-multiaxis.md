+++
title = "Operace víceosového obrábění"
description = "Jeden oddíl pro každý druh víceosového obrábění: k čemu slouží, jeho klíčová nastavení a výchozí hodnoty, co vybírá, kontroly dosahu a kolize a odmítnutí, na která nejspíš narazíte."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka je referencí pro druhy ve skupině **Multi-axis** na pásu karet [operací](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough a Multi-Axis Deburr. Informace o samotných kartách a o tom, co se vybírá kliknutím, najdete na odkazované stránce operací; co obecně znamená odmítnutí, popisuje [Jak číst odmítnutí](@/guide/reference/refusals.md).

Délky jsou v mm (v palcovém dokumentu v palcích), posuvové rychlosti v mm/min (in/min), úhly ve stupních. Níže uvedené výchozí hodnoty má nově vytvořená operace: posuvová rychlost 1200, posuvová rychlost zanoření 300, sousledné frézování zapnuto, výška bezpečné vzdálenosti 25 nad horní plochou polotovaru, horní mez na vrchu modelu, dolní mez na spodku modelu, hloubka řezu 5, boční krok 3 a tolerance 0.05. Operace se změněným typem si ponechá čísla, která už měla; změna typu z indexované operace (3+2) zruší její naklopení.

Modrá ukazuje pohyb operace; čárkovaná oranžová ukazuje nájezd a odskok; šedá ukazuje obrobek. Tato schémata nejsou vygenerované NC dráhy a nemají žádné měřítko.

## Co mají společné všechny druhy víceosového obrábění

**Nástroj.** Níže uvedené druhy pro dokončování a hrubování používají kulový nástroj. Rotary Parallel, Rotary Flow a Rotary Guided přijímají také plochou stopkovou frézu nebo toroidní nástroj, ale program s některým z těchto nástrojů zatím nelze zpracovat postprocesorem (viz [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) a [Rotary Guided](#rotary-guided)). Multi-Axis Deburr místo toho používá frézu na srážení hran. Nesprávný nástroj je odmítnut a hlášení uvede jeho název.

**Orientace nástroje: předstih, boční naklopení a max. naklopení.** Každý druh má na své kartě Průchody stejné tři úhly. Výchozí hodnoty jsou 0 / 0 / 90, s výjimkou Multi-Axis Deburr, jehož max. naklopení začíná na 30 stupních:

| Nastavení | Co dělá |
|---|---|
| Úhel předstihu nástroje | se znaménkem, podél směru posuvu: kladný předstih naklání nástroj dopředu ve směru posuvu od normály povrchu (u druhů s rotační osou od radiálního směru). Záporný předstih ho naklání dozadu, takže je za řezem skloněný proti směru pohybu: obráběči tomu říkají zpoždění |
| Úhel bočního naklopení | napříč směrem posuvu: kladná hodnota naklání konec vřetene vpravo od směru posuvu při pohledu od vřetene; záporná hodnota ho naklání vlevo |
| Max. naklopení | kužel, v němž se vřeteno smí odklonit od normály; kde povrch vyžaduje více, náklon se omezí na okraj kužele |

Soubor projektu a MCP uchovávají boční naklopení pod uloženým názvem `lag_deg`, takže starší projekty a skripty si zachovají své hodnoty. Multi-Axis Deburr se liší: jeho předstih i **Tool lag angle** naklánějí nástroj podél dráhy pohybu a při jízdě se nástroj naklání o předstih minus zpoždění ([Multi-Axis Deburr](#multi-axis-deburr)).

Střed koule se při naklonění nástroje nepohne: orientace určuje, kam míří vřeteno, ne kde vznikne řez. Druhy s kulovým nástrojem ověřují své řezy, počítané jako objem tažené koule, proti modelu, v mezích tolerance daného druhu. Multi-Axis Deburr místo toho kontroluje svůj kužel, stopku a držák nástroje.

**Poznámky základního plánu.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf a Multi-Axis Rough nejprve naplánují body řezu a potom na nich nastaví orientaci nástroje. Dráha s nastavenou orientací si ponechává poznámky tohoto plánu, na prvním místě a ve stejném pořadí, takže poznámka, například o odmítnutém vzorkovacím bodu nebo neobrobeném strmém boku, se zobrazí na stavovém řádku i u operace a při nastavení orientace nástroje se neztratí.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour a Multi-Axis Rough; ve výchozím nastavení vypnuto). Kde by se stopka nástroje v nastavené orientaci dotkla součásti, vřeteno se naklopí do nejbližšího volného úhlu uvnitř kužele max. naklopení; polohy se nikdy neposouvají. Kde žádný úhel v kuželu není volný, generování se zastaví: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Při vypnutém přepínači dotyk stopky i tak zachytí ověření před výstupem postprocesoru.

**Přetočení orientace se provádí mimo materiál.** Změna orientace o více než 30 stupňů mezi pohyby pod rovinou bezpečné vzdálenosti je odmítnuta ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut"); spojovací pohyby místo toho provedou odskok, přetočení a zanoření.

**Stroj musí dané orientace dosáhnout.** Pohyb s náklonem vyžaduje stroj s naklápěcími rotačními osami. Kontrola stroje odmítne každý pohyb, který osazený stroj nedokáže provést, a uvede ho v hlášení: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Stroj, jehož jediná rotační osa se otáčí kolem X (stůl 4. osy), se posuzuje přes tuto jedinou osu: "<machine>'s only rotary, A about X, cannot reach that pose". Vestavěný stroj **Tilt-head 5-axis** dokáže tyto orientace provést; obyčejné VMC to nedokáže, proto práce víceosového obrábění zpracujte postprocesorem se strojem, který své rotační osy uvádí.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Pohled na vrstevnicové průchody s nakloněnou osou nástroje.](../../../operation-paths.svg#Contour5D)

**K čemu:** dokončování strmých stěn vrstevnicovými prstenci, s nástrojem odkloněným od stěny. Zvolte ji místo vrstevnicového režimu operace 3D Finish, když by držák nástroje nebo stopka při svislé orientaci dřely o hlubokou stěnu.

**Výběr:** žádný; prstence obcházejí celý model.

Operace jede pouze po vnějšku modelu. Kde její pásmo Z narazí na vnitřní stěnu otevřenou shora (průchozí okno, díra nebo kapsa), nechala by tuto stěnu neobrobenou, a proto danou úroveň odmítne a v hlášení ji uvede se Z a s X Y otvoru: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Posuňte pásmo (Horní Z a Dolní Z) mimo otvor, nebo vnitřní stěnu obrobte operací 2D Contour nebo 2D Pocket. Otvor, do kterého nástroj nemůže vjet shora (kapsa otevřená jen zdola), se neodmítá.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Horní Z / Dolní Z | Horní mez je rovina prvního prstence, dolní mez rovina poslední úrovně |
| Výšky | Přeskok pod výškou bezpečné vzdálenosti (výška odskoku Z) | vypnuto |
| Průchody | Předstih / boční naklopení / max. naklopení | 0 / 0 / 90 |
| Průchody | Zabránit kolizím stopky | vypnuto |
| Průchody | Výška hřebínku | 0.05: úrovně klesají o 2 x sqrt(poloměr nástroje x výška hřebínku) |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření / Sousledné frézování | 1200 / 300 / zapnuto |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Pohled na rovnoběžné průchody po povrchu s nakloněnou osou nástroje.](../../../operation-paths.svg#Parallel5D)

**K čemu:** řádkové dokončování otevřených, mírně až středně skloněných ploch nakloněným nástrojem. Zvolte ji místo rovnoběžného režimu operace 3D Finish, když úhel předstihu udrží na téměř rovných plochách kulovou špičku mimo její mrtvý střed.

**Výběr:** žádný; pokrývá celý model.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Průchody | Boční krok | Auto: z Výšky hřebínku a nástroje podle vztahu pro hřebínek, násobeno kosinem sklonu |
| Průchody | Předstih / boční naklopení / max. naklopení | 0 / 0 / 90 |
| Průchody | Zabránit kolizím stopky | vypnuto |
| Průchody | Výška hřebínku | 0.05 |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření / Sousledné frézování | 1200 / 300 / zapnuto |

Zadaný boční krok je rozteč na rovné ploše; na svahu se řídí kosinem sklonu terénu.

5-Axis Parallel přijímá počáteční bod a bod výjezdu. Řez začíná v rohu rastru, který je nejblíže počátečnímu bodu. Poslední průchod končí v rohu, který je nejblíže bodu výjezdu. Výběr, v jehož blízkosti není žádný roh, je odmítnut a hlášení ho jmenuje.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Pohled na průchody po zakřiveném povrchu, které sledují směr povrchu.](../../../operation-paths.svg#Flow5D)

**Použití:** dráhy jako u 5-Axis Parallel, ale místo přímého rastru sledují směr nejmenšího zakřivení samotného povrchu. Zvolte ji na plynule navazujících, táhlých plochách, kde přímé dráhy jdou napříč jejich průběhem; rovinné plochy se obrábějí přímými řezy. Nastavení a výchozí hodnoty jsou stejné jako u 5-Axis Parallel; směr se čte z modelu, nenastavuje se.

## Obrys pro víceosové obrábění (Multi-Axis Contour)

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Pohled na nakloněný nástroj, který sleduje vybraný prostorový řetězec.](../../../operation-paths.svg#MultiAxisContour)

**Použití:** vedení koule po vybraných hranách modelu, ať leží kdekoli, s nakloněným nástrojem: zkosení nebo obtažení 3D hrany. Zvolte ji místo 2D Trace, když hrana neleží v jedné rovině.

**Výběr:** jeden nebo více řetězců hran na kartě Geometry. Nová operace neprovede žádný řez, dokud nevyberete řetězce: "multi-axis contour needs at least one picked edge chain of two distinct points" (obrys pro víceosové obrábění vyžaduje alespoň jeden vybraný řetězec hran se dvěma různými body).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Horní Z / Dolní Z | obráběcí okno; řetězec mimo něj je odmítnut, nikdy se neořízne |
| Průchody | Předstih / boční naklopení / max. naklopení | 0 / 0 / 90 |
| Průchody | Zabránit kolizím stopky | vypnuto |
| Průchody | Tolerance | 0.05 (pouze mez pro ověření; nic nevytváří) |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření / Sousledné frézování | 1200 / 300 / zapnuto |

**Časté důvody odmítnutí:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (obrys pro víceosové obrábění vyžaduje kulový nástroj, uvedený nástroj je jiného typu); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (vybraný řetězec leží mimo okno – rozšiřte Top/Bottom u Part Z, nebo vyberte znovu); "multi-axis contour found no model to ride" (obrys pro víceosové obrábění nenašel žádný model, po kterém by jel).

## Swarf

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Pohled na průchody po přímkovém boku s nakloněným nástrojem.](../../../operation-paths.svg#Swarf)

**Použití:** dokončování přímkových boků (povrchů, které jsou v jednom směru přímé, například stěna s úkosem) průchody podél tvořicích přímek. Zvolte ji na přímkových stěnách; dvojitě zakřivené plochy jsou práce pro 5-Axis Parallel.

**Výběr:** žádný; tvořicí přímky se čtou z modelu.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Horní Z / Dolní Z | Top je rovina první přímky, Bottom rovina poslední |
| Průchody | Boční krok | Auto: podle zákona hřebínků, napříč tvořicími přímkami |
| Průchody | Předstih / boční naklopení / max. naklopení | 0 / 0 / 90 |
| Průchody | Výška hřebínku | 0.05 |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření / Sousledné frézování | 1200 / 300 / zapnuto |

![Nebezpečný příklad pětiosého swarf obrábění v CamCraft s červenými kolizními dráhami podél válcové lopatky](../../../images/guide/op-multiaxis-swarf.png)

**Nebezpečný příklad – negenerujte z něj program a neobrábějte podle něj.** V souboru `examples/guide-multiaxis.camproj` má operace `Swarf1` **1197 varování na zásah stopkou** (stopka nebo držák nástroje protíná materiál), **19 varování na zásah při přechodu** (sestava nástroje protíná materiál během změny naklopení), **9 varování na rychloposuv v polotovaru** (pohyby rychloposuvem vjíždějí do zbývajícího materiálu) a **6 varování na rychloposuv v součásti** (nástroj se při pohybu rychloposuvem střetne se součástí). Červené dráhy ukazují tento nebezpečný stav; nejde o ověřený postup swarf obrábění. Post odmítne projekt a tyto kolize jmenuje. Toto odmítnutí je správné. Před použitím tohoto upnutí odhrubujte překážející materiál polotovaru a zvolte sestavu nástroje s dosahem dostatečným k tomu, aby součást minula. Tam, kde sestava nemůže minout bok, upravte úhel předklonu nebo boční naklopení, nebo průchody rozdělte a jinak je nasměrujte. Nastavte výšky bezpečné vzdálenosti a odskoku tak, aby pohyby rychloposuvem a změny naklopení probíhaly mimo zbývající polotovar, součást a upínací přípravky. Před generováním programu nebo obráběním znovu vygenerujte dráhu nástroje a ověřte, že opravená operace nemá žádná varování na zásah stopkou, rychloposuv v polotovaru, zásah při přechodu ani zaříznutí. Program s naklopeným nástrojem, který simulace polotovaru hlásí jako "not judged" (neposouzeno), neznamená, že prošel bezpečnostní kontrolou; viz [Kontroly](@/guide/multi-axis/checks.md).

**Časté důvody odmítnutí:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (swarf nenašel tvořicí přímky, které by mohl sledovat – tento povrch je ve všech směrech zakřiven přibližně stejně; dvojitě zakřivené plochy jsou práce pro pětiosou operaci Parallel nebo pro Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (tvořicí přímky tohoto modelu vedou podél Z (svislé stěny): jeho boky patří vrstevnicovým prstencům, což je práce pro pětiosou operaci Contour, tedy obrys); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (tvořicí přímky se v oblasti stáčejí – nesleduje je žádný jednotný přímý směr průchodu; rozdělte přímkové plochy, nebo dokončete pětiosou operací Parallel); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (síť je příliš hrubá na to, aby v ní byly tvořicí přímky kdekoli vidět: zjemněte ji, nebo dokončete pětiosou operací Parallel).

Každé stoupání při výjezdu s položeným nástrojem se prokazuje přesným výpočtem vzdálenosti od prostoru, kterým nástroj projíždí. Odskok rychloposuvem, který nemůže stoupat přímo vzhůru, nejprve odjede po normále v místě dotyku.

## Advanced Swarf

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Pohled na postupné hrubé a jemné průchody po přímkovém boku.](../../../operation-paths.svg#AdvancedSwarf)

**Použití:** Swarf prováděný od hrubého k jemnému. Každý hrubovací průchod čtyřnásobně uvolní hodnotu Cusp height a zdvojnásobí rozteč; poslední průchod provede řez na zadanou hodnotu Cusp height. Zvolte ji místo operace Swarf, když by jeden průchod odebíral příliš mnoho najednou.

Nastavení jako u operace Swarf a navíc **Pass count** na kartě Passes: 2 u nové operace, 1 až 4 (panel hodnotu omezí na tento rozsah). Důvody odmítnutí jako u operace Swarf.

## Obrys s rotační osou (Rotary Contour)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Pohled na prstencové průchody kolem proložené osy otáčení.](../../../operation-paths.svg#RotaryContour)

**Použití:** dokončování soustruženého obrobku v prstencích kolem jeho osy, s nástrojem nastaveným vůči radiálnímu směru. Osa se řídí nastavením **Rotation axis** dané operace, jinak namontovaným strojem, jinak proložením modelu. Zvolte ji pro součást stojící na své ose; ležící tyč je práce pro Rotary Parallel. Ikony Rotary Contour a Rotary Parallel na panelu nástrojů tento rozdíl ukazují: svislá osa součásti Z a vodorovná osa součásti X.

**Výběr:** žádný.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Horní Z / Dolní Z | mapuje se na polohy podél proložené osy: Top, kde běh začíná, Bottom, kde končí |
| Výšky | Poloměr bezpečné vzdálenosti (Clearance radius) | vypnuto; když je zapnuto, poloměr určuje rychloposuvy a přejezdy a u pole výšky bezpečné vzdálenosti Clearance Z zůstane poznámka. Clearance Z ponechte nad obrobkem: hodnota pod ním může změnit program. Top Z a Bottom Z zůstávají: jsou to polohy podél osy |
| Průchody | Předstih / boční naklopení / max. naklopení | 0 / 0 / 90, od radiálního směru |
| Průchody | Výška hřebínku | 0.05: polohy klesají podle zákona hřebínků |
| Náběh / výjezd | Lead in/out / Lead arc radius | Žádný: radiální zanoření dovnitř a radiální zvednutí ven (Tangential nastaví výchozí poloměr 2 mm) |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření / Sousledné frézování | 1200 / 300 / zapnuto |

**Lead in / Lead out.** Když je **Lead in/out** nastaveno na **Tangential**, každý průchod (u Rotary Contour každý prstenec), do kterého vede radiální zanoření, najíždí na součást po půlkruhu o **Lead arc radius**, tečném k průchodu v jeho začátku. Každý průchod, který končí radiálním zvednutím, odjíždí po zrcadlovém půlkruhu. Kruh leží v rovině průchodu a radiály, takže zanoření se zastaví dva poloměry od součásti. Nástroj během nájezdu i výjezdu drží jednu polohu, takže rotační osa se neotáčí. Každý nájezd i výjezd se kontroluje vůči součásti stejnou kontrolou vůle koule jako průchody a musí zůstat pod poloměrem odskoku. S **Stock to leave** u Rotary Parallel kontrola čte kouli, stopku a držák zvětšené o tuto hodnotu, takže nájezd i výjezd také zachovává přídavek. S položkami **Do not touch** u Rotary Parallel musí každý nájezd i výjezd zachovat také jejich bezpečnou vzdálenost. U nástroje, který neřeže středem, se nájezd nebo výjezd, který by se zanořoval do polotovaru, nezapíše. Nájezd nebo výjezd, který kontrolou neprojde, se vynechá: daný průchod si ponechá své zanoření nebo zvednutí a poznámka uvede průchod a důvod. Poznámky také uvádějí počet zapsaných nájezdů a výjezdů. Spojení, které není radiální, nedostane nájezd ani výjezd, například osová spojení stojící součásti bez radiálních výšek. Poloměr, který není číslem větším než 0, je odmítnut a hlášení to konkrétně uvede. U Rotary Parallel se nájezd i výjezd Tangential odmítne a hlášení to uvede také s plochou stopkovou frézou nebo toroidním nástrojem ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none") a spolu s **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): pro hrubovací úrovně nájezd i výjezd vypněte, nebo nechte hloubku řezu prázdnou. **None** je program bez nájezdů a výjezdů, beze změny.

**Resolved rotation axis.** Na kartě **Passes** zobrazují operace s rotační osou Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow a Rotary Guided pole **Resolved rotation axis** s jeho zdrojem (**Stated by operation**, **Stated by machine** nebo **Fitted from model**), dále **Axis point (setup frame)** a **Axis direction**. Řádky čtou aktuální rozpracované nastavení a používají stejný výpočet osy jako generování. Zobrazí **Unavailable**, když tento výpočet nemůže osu určit.

**Časté důvody odmítnutí:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (normály modelu nemají společnou osu otáčení – soustružený obrobek je práce pro rotační osu; volný tvar dokončete pětiosými druhy operací); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (každá osa odpovídá tomuto modelu stejně dobře – je dokola zakřiven stejně; klenuté plochy jsou práce pro pětiosou operaci Contour, tedy obrys, nebo Parallel); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (osa obrobku leží naplocho na stole – ležící tyč se dokončuje průchody podél ní: Rotary Parallel).

**Součást, která není rotačním tělesem.** Na zadané ose rotace (vlastní osa operace nebo osa stroje) dokončuje Rotary Contour prstenci součást oválnou, vačkovitou nebo s rovinnými ploškami. V každé osové poloze koule jednou oběhne součást, spuštěná na ni v radiálním směru, a kontrola tažené koule prokáže každý pohyb. Prstenec se zastaví tam, kde radiálně vedená koule nemůže dokončit: na ploše u rovníku koule, na ploše tenčí než koule, nebo tam, kde je zadaná stopka či držák nástroje do 0.5 mm od součásti. Poznámka uvede každý druh zastavení s jeho osovými polohami a s materiálem polotovaru, který tam zůstane. Ověření chybějící průchod nehlásí, proto tento zbylý materiál dokončete jinou operací. U takové součásti jsou úhel předklonu, boční naklopení, radiální pásmo, vybrané plochy a položky Do not touch odmítnuty a hlášení je jmenuje. Každý uzavřený prstenec otočí osu A o jednu celou otáčku stejným směrem, takže se A prstenec po prstenci navíjí dál a následující operace ji zase odvine. Stojí to čas cyklu: při rychlosti osy A 360 stupňů za minutu trvá každý prstenec nejméně jednu minutu. Poznámka k programu uvádí počet otáček.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Výškové válce operací s rotační osou

Výška, která je poloměrem kolem osy otáčení, se ve 3D pohledu zobrazuje jako průhledný válec kolem této osy. Má barvu své výšky (Clearance – výška bezpečné vzdálenosti, Retract – odskok, Top, Bottom), na každém konci kružnici, čáry po délce, světlou výplň a jmenovku. Začíná kousek před polotovarem a končí kousek za ním. Bez polotovaru sahá přes celý model.

- U operací s rotační osou Rotary Contour, Rotary Parallel a Rotary Offset stojí válec tam, kam jde **hrot nástroje**. Výška bez poloměru je souřadnice Z a zobrazuje se jako rovina. Když je zapnuto **Clearance radius**, pohyby rychloposuvem používají tento poloměr, a ne výšku bezpečné vzdálenosti Clearance Z, která je na stránce nad ním.
- U operace s rotační osou Rotary Parallel s nastavením **Stock to leave** leží pohyby rychloposuvem a přejezdy o přídavek dále od osy než válec. Například při přídavku 0.5 mm má válec bezpečné vzdálenosti (Clearance) na 16.2 mm pohyby rychloposuvem na 16.7 mm.
- U operací s rotační osou Rotary Flow a Rotary Guided stojí válec tam, kam jde **střed koule**. Jmenovka i legenda výšek uvádějí "(ball center)" (střed koule).
- U operací s rotační osou Rotary Contour a Rotary Parallel přeskakují přejezdy na menším z obou poloměrů. Pokud tam nastavíte výšku odskoku (Retract) nad výšku bezpečné vzdálenosti (Clearance), zobrazí se její válec na poloměru bezpečné vzdálenosti.
- Válec sleduje hodnotu, zatímco ji upravujete. Legenda výšek udává hodnotu s písmenem "R".
- Kliknutí projde válcem až na součást. Válec nemění žádnou dráhu nástroje.
- Pokud pohled neukazuje žádný válec, nelze načíst osu nebo poloměr. Například "Stock OD" (vnější průměr polotovaru) vyžaduje polotovar.

<a id="rotary-parallel"></a>

## Rovnoběžné průchody s rotační osou (Rotary Parallel)

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Pohled na průchody podél tyče v postupných polohách rotační osy.](../../../operation-paths.svg#RotaryParallel)

**Použití:** dokončování soustružené tyče průchody podél její proložené osy, rozmístěnými po obvodu. Zvolte ji pro tyč ležící na stole.

Nastavení jako u Rotary Contour (včetně poznámky k **Clearance radius** na kartě Heights), navíc **Stepover** (Auto: podle zákona pro hřebínky, po obvodu; zadaná hodnota je rozteč po obvodu). Jeho výšky se čtou jako poloměry kolem osy tyče. 3D zobrazení ukazuje nastavený poloměr jako průhledný válec (viz [Válce výšek](#height-cylinders-of-the-rotary-kinds)).

**Nástroj.** Kulový nástroj, stopková fréza s rovným čelem nebo toroidní nástroj. Poslední dva sledují průchody kulového nástroje, přičemž každý bod je odsunut ven, dokud skutečná fréza nedosedne na součást.

> Program se stopkovou frézou s rovným čelem nebo s toroidním nástrojem **zatím nelze postprocesovat**. Kontrola najde zaříznutí skutečné frézy, ale neměří zbytkový materiál, který fréza na součásti ponechá, a proto je postprocesování odmítnuto. Pro součást, kterou chcete obrábět, použijte kulový nástroj.

S těmito dvěma nástroji operace odmítne následující a v hlášení to jmenovitě uvede:

- součást, která není kruhová;
- přídavek k ponechání;
- položky **Do not touch**;
- úhel předklonu nebo záklonu nástroje;
- vybrané plochy;
- radiální horní nebo dolní výšku;
- polotovar, který pokračuje za konec modelu;
- nástroj, který neprovádí řez ve svém středu, tam, kde by potřeboval nájezd po rampě.

**Stock to leave** na kartě Passes (mm, výchozí hodnota 0) ponechá na součásti radiální přídavek, stejně jako u Rotary Flow (viz tam [Přídavek k ponechání](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Hloubka řezu u Rotary Parallel

**Stepdown (radial)** na kartě Passes (mm, ve výchozím stavu prázdné) hrubuje tyč po úrovních stejnými průchody, které ji dokončují, stejně jako u Rotary Flow (úrovně, vynechaný řez naprázdno, válce přejezdů a **Max passes** viz [Hloubka řezu u Rotary Flow](#stepdown-on-rotary-flow)). Rozdíly jsou tyto:

- Průchody se plánují jednou, s hodnotou **Stock to leave** dané operace. Každá úroveň drží tyto průchody vně vlastního válce kolem osy otáčení, takže každá úroveň je rastr dokončování, zvednutý tam, kde součást leží uvnitř válce.
- Při vynechávání řezu naprázdno se polotovar bere jako válec kolem polotovaru daného upnutí, ne polohu po poloze. Nad odstupňovanou tyčí se proto pracovním posuvem projíždí více řezu naprázdno než u Rotary Flow, nikdy méně. S předklonem nebo záklonem nástroje se znovu pracovním posuvem projíždějí pohyby, jejichž řez už provedla vyšší úroveň.
- Každá úroveň najíždí do každého úseku svého řezu podél poloměru. Hloubka řezu proto vyžaduje kulový nástroj, který řeže i středem: nástroj, který musí zajíždět po rampě, je odmítnut a v hlášení jmenovitě uveden.
- Posloupnost úrovní čte svůj vrchol z polotovaru daného upnutí a své dno ze součásti. Zadaná radiální hodnota **Top** nebo **Bottom** na kartě Heights je odmítnuta a v hlášení jmenovitě uvedena; pásmo Z (Top a Bottom u Part Z) stále vymezuje průchody podél tyče. Vybrané plochy omezují řez každé úrovně na vybrané oblasti.
- Položky **Do not touch** jsou chráněny pouze při obrábění v jediné úrovni, tedy bez zadané hloubky řezu. Hloubka řezu s jakoukoli takovou položkou je odmítnuta a v hlášení jmenovitě uvedena: položky zrušte, nebo nechte hloubku řezu prázdnou. Ani součást, která nemá rotační tvar (ovinuté průchody), hloubku řezu nepřijímá.
- Každá úroveň se kontroluje proti součásti s plánovaným kulovým nástrojem. Vedle stěny, která je natočena napříč poloměrem (bok drážky pro pero), je úroveň, která by musela vycouvat do stěny, odmítnuta a v hlášení jmenovitě uvedena; její řez se nikdy neprovede.
- Prázdné pole dává stejný program jako dříve a soubor projektu tyto klíče nezapisuje. Přes MCP nastavte `stepdown` a `max_passes` v `params` u `add_operation` nebo `edit_operation`. Hloubka řezu, která není větší než 0, hodnota Max passes menší než 1 nebo Max passes bez hloubky řezu je odmítnuta, když ji použijete nebo otevřete soubor.

**Častá odmítnutí:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (obrobek stojí na své ose; průchody podél stojící tyče jsou její prstence: Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel čte svou výšku jako poloměr kolem osy tyče: tato hodnota neleží nad poloměrem obrobku; zvětšete ji); "Rotary Parallel: a stepdown needs the setup's stock ..." (hloubka řezu vyžaduje polotovar daného upnutí); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (hloubka řezu čte svůj vrchol z poloměru polotovaru a své dno ze součásti); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (hloubka řezu najíždí do každého úseku podél poloměru a vyžaduje kulový nástroj, který řeže i středem); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (je potřeba N úrovní, ale max passes je M; zvyšte max passes nebo hloubku řezu); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (hloubka řezu se neposuzuje vůči položkám Do not touch; zrušte je u této operace, nebo nechte hloubku řezu prázdnou); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (hloubka řezu obrábí radiální úrovně součásti, která se otáčí kolem své osy, a tato součást není rotační); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes omezuje počet úrovní hloubky řezu; nastavte stepdown, nebo vymažte max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (nájezd průchodu je ověřen jen pro kouli, zatím ne pro plochou stopkovou frézu ani toroidní nástroj; nastavte nájezd průchodu na none) (totéž s "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (oblouk tangenciálního nájezdu je ověřen vůči součásti, ne vůči polotovaru, který zanechají úrovně hloubky řezu; vypněte tangenciální nájezd, nebo nechte hloubku řezu prázdnou).

**Do not touch** na **Geometry > Boundary** chrání plochy modelu nebo řetězce hran, stejně jako u 3D Finish (jak se u nich průchody zastaví, viz [Rotary Guided](#rotary-guided)).

## Rotary Offset

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Zobrazení průchodů hrubování ovíjejících soustružený obrobek.](../../../operation-paths.svg#RotaryOffset)

**Použití:** hrubování soustružené tyče ovíjením: každá úroveň odloupne z povrchu radiální přísuv, přičemž průchody jsou rozmístěny po obvodu tyče. Zvolte ji pro hrubování před Rotary Contour nebo Rotary Parallel.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Výška bezpečné vzdálenosti Z / Horní Z / Dolní Z | polohy podél proložené osy; posloupnost úrovní hrubuje pouze mezi nimi |
| Výšky | Poloměr bezpečné vzdálenosti (Clearance radius) | vypnuto; když je zapnuto, řádek Clearance Z je skrytý: Rotary Offset nečte Clearance Z a jeho hodnota se vrátí, když je poloměr vypnutý. Top Z zůstává: je to poloha podél osy |
| Výšky | Hloubka řezu (radiální) | 5 |
| Průchody | Boční krok | 3, v rozvinuté délce oblouku po obvodu tyče |
| Průchody | Přídavek k ponechání | 0 |
| Průchody | Strategie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Průchody | Předstih / boční naklopení / max. naklopení | 0 / 0 / 90 |
| Průchody | Tolerance | 0.05 (mez pro ověření) |
| Náběh / výjezd | Nájezd | Zanoření (Plunge) dolů v radiálním směru (také Ramp, Helix, Arc) |
| Náběh / výjezd | Konec úrovně | Přímý zdvih (také Arc) |

**Nájezd a konec úrovně.** Když je **Entry** nastaveno na **Plunge**, každá úroveň začíná zanořením v radiálním směru do polotovaru. **Ramp** a **Helix** sestupují do každé úrovně podél řezu nebo kolem otvoru. Úhel rampy a úhel šroubovice jsou skutečné úhly na špičce nástroje, na poloměru dané úrovně, ne na rozvinutém plášti, takže žádná část nájezdu není strmější než úhel, který nastavíte (střed koule, ležící dále od osy, sestupuje pozvolněji). Šroubovice zadaná svým stoupáním si tento pokles na otáčku zachovává. Rampa bez vlastního úhlu jde cik-cak pod úhlem rampy mezi úrovněmi. Když je **Entry** nastaveno na **Plunge**, nic se nepřepočítává: propojení úrovní Keep down, které sjíždí po rampě podél prstence, si zachová svůj úhel rampy mezi úrovněmi měřený na rozvinutém plášti. Když je **Level end** nastaveno na **Arc**, každá úroveň končí čtvrtkruhovým obloukem, který stoupá podél jejího posledního řezu, místo přímého zdvihu. Jeho poloměrem je poloměr oblouku, nebo průměr nástroje, pokud žádný poloměr oblouku není nastaven.

Každý nájezd a každý výjezd se musí vejít do oblasti, kterou úroveň uvolnila, pod poloměrem bezpečné vzdálenosti a mimo součást v programu s polohami nástroje. Kde se některý nevejde, ponechá si daná úroveň zanoření nebo přímý zdvih. Stavový řádek označí úroveň jejím poloměrem a uvede důvod, například "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Pokud se nájezd nebo výjezd v programu s polohami nástroje dostane příliš blízko k součásti (koule, nebo nástroj nad ní podél své polohy, nakloněný o případný předklon nebo boční naklopení: jeho břity, stopka a držák na svých vlastních průměrech, nebo nakreslený krček nástroje a namodelované těleso držáku, pokud je má), všechny úrovně použijí zanoření a přímý zdvih a stavový řádek uvede proč. Tento program se kontroluje stejným způsobem; pokud také neprojde, operace je odmítnuta s oběma důvody. **Level end: Arc** je k dispozici pouze u Rotary Offset. Přes MCP je to parametr operace `links.approach.level_exit_arc` (`true` pro oblouk). Soubor projektu zapisuje tento klíč pouze tehdy, když je oblouk zapnutý.

Když je **Strategy** nastaveno na **Zigzag**, každá úroveň dokončí své stěny uzavíracím prstencem. Ten odstraní hřebínky mezi konci řádků na rovných ploškách a dalších stěnách kolmých k řádkům. Prstenec, který obíhá celou otáčku, vynechá zdvojené hrany švu, takže neprovádí řez po stejné linii švu dvakrát. Hranice, která šev neovíjí, se uzavře normálně. Zkontrolujte vygenerovanou dráhu; tím se nemění níže uvedená odmítnutí švu u Adaptive.

Ovinutí rozevře součást podél jednoho švu. Kde žádný úhel švu neprochází mimo prvky součásti, například u odstupňovaného bubnu ze souboru STEP s kapsou ovinutou do jeho pláště, vede ovinutí řez švu přímo skrz hladký pás vnějšího pláště nebo koncového čela, uprostřed nejširšího takového pásu, v odstupu od všech prvků. Součást je odmítnuta pouze tehdy, když některý prvek obíhá celý obvod, takže na něj narazí každý úhel.

**Běžná odmítnutí:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (ovinutí kolem rotační osy potřebuje uzavřené těleso, ale síť je otevřená: některé hrany ohraničují jen jednu fasetu, v plášti je díra); "at every angle the seam could take (a feature all the way round), ..." (při každém úhlu, který by šev mohl zaujmout, protože některý prvek obíhá celý obvod); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (nesoustružený prvek, například ploška, drážka pro pero nebo příčný otvor, protíná šev ovinutí kolem rotační osy); "the wrapped work has no radial extent to rough" (ovinutý obrobek nemá žádný radiální rozsah k hrubování); "the height window leaves no station of the work to rough" (výškové okno neponechává žádné místo obrobku k hrubování).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Pohled na průchody Flow, které plynule přecházejí mezi dvěma vybranými šroubovicovými hranami na soustruženém rotoru.](../../../operation-paths.svg#RotaryFlow)

**Použití:** dokončování šroubovicového pásu na soustružené součásti, například boku šroubového rotoru nebo spirálové drážky, na rotační ose při souvislém 4osém obrábění. Průchody plynule přecházejí od jedné vybrané vodicí hrany k další, takže každý průchod sleduje šroubovici. Zvolte tuto operaci, když prstence (Rotary Contour) nebo přímé průchody (Rotary Parallel) křižují pás pod nevhodným úhlem.

**Výběr:** jeden nebo více řetězců hran na kartě Geometry: hrany pásu. Žádné Top Z ani Bottom Z zde není: pás ohraničují vybrané řetězce. Vybrané řetězce se čtou jako jedna uspořádaná sada:

- Dva řetězce obrobí jeden pás mezi sebou.
- Tři a více řetězců obrobí jeden pás pro každou sousední dvojici. Řez podél společného hraničního řetězce se provede jednou, ne dvakrát.
- Jediný šroubovicový řetězec obrobí celou otáčku: jeho druhou hranou je další závit téhož řetězce.
- Řetězec, který vede proti směru druhého řetězce ve dvojici, se projde pozpátku a poznámky to uvedou. Výběr nemusíte obracet.

Rotary Flow odmítne sadu vodicích hran, v níž se libovolné dva vodicí řetězce stýkají nebo kříží, nejen sousední. Hlášení o odmítnutí jmenuje obě vodicí hrany a bod křížení.

**Osa rotace.** Osa je zadána, nejen proložena: vlastní osa operace, jinak rotační osa stroje procházející posunutím počátku. Není-li k dispozici ani jedna, osa se proloží modelem stejně jako u Rotary Contour.

Zadaná osa nevyžaduje rotační tvar. Válec se šikmým řezem (jeden konec kolmý, druhý seříznutý pod úhlem), šroubový rotor, oválná nebo laločnatá součást i hřídel s ploškou (tvar D) převezmou zadanou přímku, ať už je to vlastní osa operace, nebo přímka rotační osy stroje. Posuzovací kontrola čte samotnou zadanou přímku, nikdy ne nově proloženou. Když důvěryhodné proložení součásti leží na téže přímce, zadaná přímka se přijme. Když důvěryhodné proložení leží na jiné přímce, operace se odmítne hlášením, které jmenuje vlastní proloženou osu součásti a vyzve vás k vyrovnání součásti, a zadaná přímka se nikdy potichu nepřepíše. Součást bez důvěryhodného rotačního tvaru (volný tvar) převezme první zadanou přímku. U součásti, která je rotační a má několik prvků na koncích, například šikmou čelní rovinu, kontrola toleruje menšinu ploch, které tomu neodpovídají. Koule dosáhne do prohlubní laločnaté součásti a kontrola prostoru opsaného koulí stále ověřuje každý vydaný pohyb vůči každé fasetě. Ostatní druhy operací pro rotační osu nadále odmítají součást, která nemá rotační tvar.

**Držte řez mimo špičku nástroje.** Na špičce se kulový nástroj otáčí téměř nulovou řeznou rychlostí, takže místo řezání tře. Tento řádek na kartě Passes posouvá řez mimo osu nástroje jednou ze dvou metod, které dělají totéž. Jednu vyberte v rozevíracím seznamu; pod ním se zobrazí jen řádky této metody s jedním řádkem, který uvádí, co na stroji dělá:

- **Off** (výchozí): nástroj stojí nad osou a provádí řez ve své středové linii.
- **Tilt the tool**: řádky **Tool lead angle**, **Side tilt angle** a **Max tilt**. Nástroj se o tyto úhly odklání od radiály; **Max tilt** je kužel, do kterého se může odklonit, a nic jiného neomezuje. Na stroji se dvěma rotačními osami se pro udržení odklonu pohybují obě. Na stroji s jednou rotační osou (4osý stůl) úhel předstihu otáčí nástroj kolem této rotační osy s odklonem na tu stranu, na kterou se každý průchod otáčí kolem osy; průchod, který vede podél osy nebo který se otáčí oběma směry (vodicí křivka ve tvaru S), je při generování odmítnut a hlášení to uvede, stejně jako boční naklonění, které naklání nástroj k rotační ose. Na frézovacím soustruhu, jehož jedinou rotační osou je osa C vřetena, drží hodnota C uvedená v programu poháněný nástroj na jeho radiální poloze, takže jakékoli naklopení je při generování odmítnuto a hlášení to uvede. Nástroj zaujme odkloněnou polohu průchodu ve vzduchu nad součástí a v této odkloněné poloze se zanoří dolů k součásti.
- **Shift the tool**: řádek **Lateral shift**. Nástroj zůstává vzpřímený na radiále a koule stojí o tuto hodnotu vedle osy, takže řez provádí její bok, a ne špička: kladná hodnota znamená dopředu (strana -Y stroje, u osy A kolem +X), záporná hodnota dozadu. Výšky zůstávají radiální složkou. Posunutí vyžaduje zadanou osu (vlastní osu operace nebo rotační osu stroje); s proloženou osou je odmítnuto, protože proložená osa nemá přední ani zadní stranu. Posunutí příliš velké na to, aby koule dosáhla k součásti, je odmítnuto hlášením, které je jmenuje.

Změna metody v rozevíracím seznamu nezmění žádnou hodnotu: stará metoda zůstane v programu, dokud nenastavíte hodnotu nové, a potom se odloží. **Off** nastaví obě metody na 0; dokud stránka zůstává na dané operaci, opětovný výběr metody vrátí její hodnoty. Projekt, který uvádí naklopení i posunutí (uložený dříve, než se začaly vzájemně vylučovat, nebo nastavený přes MCP), zobrazí volbu jako vyžadující opravu, s otevřenými řádky obou metod, a generování ho odmítne: "Rotary Flow: lead/side tilt and shift both set; pick one". Nastavte jedno z nich na 0, nebo vyberte metodu, kterou chcete ponechat.

**Nástroj.** Kulový nástroj, plochá stopková fréza nebo toroidní nástroj. Poslední dva sledují průchody Flow kulového nástroje: každý bod se posouvá ven podél osy nástroje, dokud skutečná fréza nedosedne na součást. Na rovné ploše stojí nástroj kolmo k ní, stejně jako poloha koule, a přejede ji jedním pohybem.

> Program se stopkovou frézou s rovným čelem nebo s toroidním nástrojem **zatím nelze postprocesovat**. Kontrola najde zaříznutí skutečné frézy, ale neměří zbytkový materiál, který fréza na součásti ponechá, a proto je postprocesování odmítnuto. Pro součást, kterou chcete obrábět, použijte kulový nástroj.

S těmito dvěma nástroji operace odmítne následující a v hlášení to jmenovitě uvede:

- přídavek k ponechání;
- hloubku řezu;
- nájezd průchodu: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (nájezd průchodu je ověřen jen pro kouli, zatím ne pro plochý ani toroidní nástroj; nastavte nájezd průchodu na none);
- úhel předklonu nebo záklonu nástroje;
- boční posun;
- styly spojení **Spiral** a **Spiral lap** (použijte **Lift**).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Poloměr bezpečné vzdálenosti (Clearance radius) | 25 nad horní plochou polotovaru, čte se jako poloměr středu koule kolem osy; zobrazuje se jako [válec](#height-cylinders-of-the-rotary-kinds) |
| Výšky | Poloměr odskoku | vypnuto: propojovací přejezdy na poloměru bezpečné vzdálenosti |
| Průchody | Osa rotace | podle stroje |
| Průchody | Držte řez mimo špičku nástroje | Off: koule stojí nad osou |
| Průchody | Přídavek k ponechání | 0: koule jede po součásti |
| Průchody | Hloubka řezu (radiální) | Jeden průchod: celá hloubka v jedné úrovni (viz [Hloubka řezu u Rotary Flow](#stepdown-on-rotary-flow)) |
| Průchody | Max. počet průchodů | Bez omezení; zobrazí se po zadání hloubky řezu |
| Průchody | Boční krok | Auto: podle zákona výšky hřebínku; zadaná hodnota je rozteč na vnějším poloměru pásu |
| Průchody | Styl propojení | Lift |
| Průchody | Úhel předstihu / boční naklonění / maximální naklonění (Tilt) | 0 / 0 / 90 |
| Průchody | Boční posunutí (Shift) | 0 |
| Průchody | Výška hřebínku | 0.05: povolená výška hřebínku mezi průchody |
| Náběh / výjezd | Tečný nájezd a výjezd | vypnuto: radiální zanoření na každý průchod a radiální zdvih z něj; zapnuto: poloměr v mm (při zapnutí 2) |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření / Sousledné frézování | 1200 / 300 / zapnuto |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Přídavek u operací s kulovou frézou pro rotační osu

**Stock to leave** na kartě Passes (mm, výchozí hodnota 0) ponechá na součásti materiál pro pozdější průchod. Funguje stejně u Rotary Flow, Rotary Guided a Rotary Parallel. Střed koule stojí o tuto hodnotu dále od součásti podél normály povrchu: operace na součásti plánuje kouli o poloměru `r + stock to leave`. Místa, kde průchody končí na strmém konci a na tenkém konci, a ochrany prostoru opsaného koulí se počítají pro tuto větší kouli, takže každý pohyb zachová přídavek. NC program nadále udává špičku skutečné koule.

- Použijte jej k hrubování nebo předdokončení velkou koulí a potom dokončete operací téhož druhu s menší koulí a hodnotou 0.
- Verify posuzuje program vůči součásti zvětšené o přídavek. Přídavek se nehlásí jako zbytkový materiál. Koule, která zasáhne do přídavku, znamená zaříznutí. Hřebínek mezi průchody se měří pro skutečnou kouli na zvětšeném povrchu, takže výška hřebínku odpovídá té, kterou zanechá skutečná koule.
- Mez bočního kroku je dána skutečnou koulí. Boční krok, který je pro skutečnou kouli při hodnotě 0 příliš velký, je odmítnut i s přídavkem.
- Hodnota 0 dává stejný program jako dříve a soubor projektu tento klíč nezapisuje.
- Záporná hodnota je odmítnuta, když ji použijete nebo když otevřete soubor. Hodnota tak velká, že zvětšená koule nemá konečný rozměr, je odmítnuta při generování.
- Poznámky (Notes) uvádějí přídavek.
- Poloměry bezpečné vzdálenosti a odskoku jsou poloměry středu koule, takže se nemění. U Rotary Parallel jsou to poloměry špičky: rychloposuvy a propojovací přejezdy pak leží o přídavek dále směrem ven.
- U Rotary Parallel drží zadaný radiální pás řez v mezích: průchody zůstávají i s přídavkem mezi zadanými hodnotami Top R a Bottom R. Pokud průchod nemůže zůstat v pásu, operace je odmítnuta a pohyb je jmenován. U Rotary Guided je pás zadán v poloměrech středu koule, takže jej přídavek nemění.
- Následující operace se posuzuje vůči deklarovanému polotovaru, ne vůči polotovaru, který zůstal po průchodu s přídavkem. Je to bezpečné, ale následující operace může hlásit propojovací přejezd nebo držák nástroje v materiálu polotovaru, který je již odebrán.

<a id="stepdown-on-rotary-flow"></a>

### Hloubka řezu u Rotary Flow

**Stepdown (radial)** na kartě Passes (mm, ve výchozím stavu prázdné) hrubuje pás po úrovních stejným vzorem Flow, jakým se pás dokončuje. Každá úroveň je dokončovací vzor, tedy vzor pro dokončování, držený vně válce kolem osy rotace:

- Válec první úrovně leží o jednu hloubku řezu uvnitř vnějšího poloměru polotovaru daného upnutí. Každá další úroveň sahá o další hloubku řezu hlouběji. Poslední úrovní je samotný vzor pro dokončování s vlastní hodnotou **Stock to leave** dané operace (nebo na součásti, když je tato hodnota 0).
- Tam, kde součást leží uvnitř válce dané úrovně, jede tato úroveň po válci. Tam, kde součást vystupuje vně válce, jede úroveň po součásti. V žádném místě podél osy tedy žádná úroveň neřeže o více než jednu hloubku řezu pod úrovní nad ní, měřeno radiálně. To platí jak v drážce příliš úzké pro horní úrovně, tak na volném průměru.
- Každá úroveň se kontroluje proti součásti zvětšené o přídavek, podle stejného pravidla jako u Stock to leave. Verify odebírá polotovar pohyb po pohybu, takže stopka a držák nástroje se u každé úrovně kontrolují proti polotovaru, který po sobě zanechaly předchozí úrovně.
- **Řezy naprázdno se vynechávají.** Pohyb, při kterém celý nástroj zůstává mimo polotovar, se posuvem neprojíždí. Posuvem se znovu neprojíždí ani pohyb, který už odřezala některá vyšší úroveň. Se stylem přejezdu **Lift** se průchod řeže po úsecích, které skutečně řežou. Mezi dvěma úseky provede nástroj odskok na válec přejezdů, pootočí rotační osu a provede zanoření, stejně jako mezi dvěma průchody. Úroveň, která nic neřeže, se vypouští.
  - Polotovar se čte kolem osy, pozici po pozici: odstupňovaná tyč nebo tyč, ve které po dřívějším hrubování zůstala drážka nebo ploška, se čte tak, jak je, ne jako válec kolem ní. Každá faseta sítě polotovaru se počítá ve svém nejvzdálenějším rohu, protože síť kulaté tyče je tětivový mnohoúhelník a skutečná tyč sahá až k rohům. Plošky hranatého nebo šestihranného polotovaru se proto po celé své šířce počítají na úrovni svých rohů.
  - Test čte celý nástroj podél pohybu: kulovou špičku, břity, stopku a držák nástroje (tak, jak je uvádí knihovna nástrojů; nic nad držákem). S předklonem nebo bočním naklopením se nástroj odklání od radiálního směru a pohyb nad nízkým stupněm může i tak zavést břity nebo stopku do vysokého stupně vedle něj. Takový pohyb se řeže.
  - Bez předklonu a bočního naklopení je pohyb totožný s pohybem vyšší úrovně, když oba středy kulové špičky leží vně válce té úrovně. S předklonem nebo bočním naklopením závisí poloha nástroje na směru pojezdu, takže pohyb se považuje za totožný s pohybem vyšší úrovně jen tehdy, když některá vyšší úroveň provedla úplně stejný pohyb: stejné polohy špičky a stejné polohy nástroje.
  - Síť polotovaru musí být uzavřená. Pokud není, hloubka řezu čte válec kolem něj a Notes to uvádějí.
  - Řezem naprázdno je i to, co už odebraly dřívější operace frézování ve stejném upnutí: indexované hrubování (3+2), hrubování s rotační osou nebo 3osé hrubování, s monolitní stopkovou frézou, frézou s rohovým rádiusem nebo kulovým nástrojem. Notes uvádějí, kolik operací se načetlo. Počítá se jen to, co tyto nástroje jistě odřezaly, o několik setin milimetru uvnitř jejich drah. V případě pochybností se pohyb řeže.
  - Nástroj se čte podle svých číselných údajů (průměr, rádius rohu, délka břitu), ne podle nakresleného tvaru frézy.
  - Cykly pro díry, soustružení, nástroje s vyměnitelnými destičkami, potlačené operace, členy složky vzoru a dráhy s korekcí v řídicím systému se nečtou. Nečte se ani operace, která ještě není vygenerovaná. Hloubka řezu ve složce vzoru nečte žádnou dřívější operaci.
  - Nečte se nic, pokud program dovoluje řídicímu systému dráhu vyhlazovat nebo zaoblovat: **Smoothing** zapnuté v nastavení postprocesoru aktivního upnutí nebo vlastního upnutí operace s hloubkou řezu (bez ohledu na druh dřívější operace); Fanuc s funkcí AI contour control; LinuxCNC s řízením dráhy G64 P (výchozí nastavení); Tormach PathPilot, Mach3, Mach4 a TinyG, jejichž záhlaví vždy zapisují G64; soubor skriptu postprocesoru, postprocesor, který zde není uveden, nebo upravená kopie dodávaného postprocesoru. Aby hloubka řezu četla dřívější řezy, použijte LinuxCNC s řízením dráhy G61 nebo postprocesor, který nezapisuje žádné slovo pro zaoblování dráhy.
  - Postprocesor nebo jeho nastavení zvolené až při postprocesingu (`cam.post` ve skriptu nebo `--cps` a `--post-option` na příkazovém řádku) se kontrolují v tu chvíli. Pokud zaoblují dráhu a hloubka řezu četla dřívější řezy, postprocesing se odmítne a hlášení uvede danou operaci s hloubkou řezu. Vyberte tento postprocesor a tato nastavení pro upnutí a vygenerujte hloubku řezu znovu: pak tyto řezy naprázdno řeže.
  - Nečtou se žádné řezy provedené před dotykovou sondou, která nastavuje posunutí počátku: sonda posouvá souřadný systém. Potlačená dotyková sonda se postprocesorem nezapisuje a nic neposouvá.
  - U ofsetů délky a opotřebení nástroje i u vyhlazování, které řídicí systém provádí podle vlastního nastavení, se předpokládá, že je nastavila obsluha, stejně jako u každé jiné operace. Na řídicím systému, který ve výchozím nastavení vyhlazuje (například Haas s G187 zapnutým ve výchozím nastavení nebo Fanuc, jehož AI contour control se nastavuje parametrem), tuto funkci vypněte, nebo nepoužívejte hloubku řezu po dřívějších operacích.
  - Řez naprázdno hlouběji, než mohou dosáhnout břity kulového nástroje, se nevynechává.
  - Když se dřívější operace změní, přesune v programu nebo potlačí, nebo když se změní postprocesor, jeho nastavení nebo **Smoothing**, hloubka řezu přestane být aktuální: vygenerujte ji znovu.
  - Pokud dřívější operace nezanechaly nic k řezání, hloubka řezu se naplánuje tak, jako by nic neodřezaly, a Notes to uvádějí.
- Válce přejezdů a bezpečné vzdálenosti se v případě potřeby zvětší, aby kulový nástroj minul polotovar. Notes uvádějí, kdy se tak stane.
- **Max passes** omezuje počet úrovní. Polotovar, který potřebuje více úrovní, se odmítne; nikdy se neřeže v menším počtu. Lze jej nastavit jen spolu s hloubkou řezu: přepnutím hloubky řezu zpět na jeden průchod se vymaže.
- Notes uvádějí hloubku řezu, úrovně a jejich válce, pohyby vynechané na každé úrovni a každou vypuštěnou úroveň.
- Prázdné pole dává stejný program jako dříve a soubor projektu tyto klíče nezapisuje. Přes MCP nastavte `stepdown` a `max_passes` v `params` u `add_operation` nebo `edit_operation`.
- **Se spirálovým stylem přejezdu** je každá úroveň celá spirála vedená vně válce dané úrovně a nástroj se uvnitř úrovně nezvedá. Poslední úroveň je samotná spirála pro dokončování. Mezi dvěma úrovněmi nástroj odjede na válec bezpečné vzdálenosti, pootočí rotační osu a provede zanoření posuvovou rychlostí zanoření.
  - Řezy naprázdno se vynechávají jen před prvním řezem úrovně a po jejím posledním řezu. Mezi nimi zůstává nástroj dole a jede řeznou posuvovou rychlostí, i tam, kde už plochu dokončila vyšší úroveň. Notes uvádějí, kolik pohybů každé úrovně a kolik milimetrů se projíždí posuvem, aniž by tam zbýval polotovar.
  - **Lift** tyto řezy naprázdno vynechává, ale u každé mezery provede odskok a zanoření. U kulaté tyče v kulatém polotovaru se dá vynechat jen málo nebo nic a spirála je kratší program. U oválu nebo plošky v kulatém polotovaru řežou hluboké úrovně jen část každé otáčky a spirála projíždí zbytek posuvovou rychlostí.
  - Každá úroveň otáčí rotační osu stejným směrem, takže úhel osy od úrovně k úrovni stále roste.
  - Tam, kde spirála sestupuje radiálně dolů po stěně, například do prstencové drážky, zanořuje se každá úroveň na stejném místě hlouběji než úroveň nad ní a hlouběji zanořená kulová špička zabírá v širším úhlu. Bok kulové špičky tam může zabírat více než jednu hloubku řezu polotovaru, v tenkém proužku podél stěny, a její střed o něco více. U drážky 3 mm řezané kulovým nástrojem 2.5 mm s hloubkou řezu 1 mm jsme naměřili až 1.06 mm na středu a 2.56 mm na boku se **Spiral** a 1.13 mm a 2.68 mm se **Spiral lap**. Každá úroveň, která takto sestupuje, vyvolá varování: operace zobrazí **Review**, její stránka a seznam Issues úroveň uvedou a postprocesing se nezablokuje. Varování čte jen dráhu nástroje, ne polotovar vedle sestupu, a proto je opatrné: může uvést i úroveň, jejíž bok nepřekročí jednu hloubku řezu. Kde na tomto zatížení záleží, použijte **Lift**: jeho průchody takto nesestupují.
- Hloubka řezu vyžaduje polotovar daného upnutí. Hloubka řezu, která není větší než 0, Max passes menší než 1 nebo Max passes bez hloubky řezu se odmítne, když ji použijete nebo otevřete soubor.

**Omezení hloubky řezu.**

- Úrovně řežou jen pás. Polotovar vedle pásu, který neobepíná celou součást, zůstává v plné výšce. Stopka nebo držák nástroje mohou na hluboké úrovni narazit do této stěny. Verify pak hlásí kolizi stopky nebo držáku a zablokuje postprocesing. Použijte pás, který pokrývá polotovar, delší břit, nebo nejprve vyhrubujte zbytek.
- Hloubka řezu omezuje radiální hloubku každé úrovně. Na stěně, která se napříč průchodem svažuje, řeže kulový nástroj také do strany, jako při každém průchodu pro dokončování. Řezné zatížení se nekontroluje.
- Předklon nebo boční naklopení, které průchod pro dokončování nedokáže ověřit, se odmítne na každé úrovni a hlášení je uvede jménem.

**Styl přejezdu.** **Lift**, výchozí volba, provede po každém průchodu odskok na přejezdový válec a udělá boční krok. **Spiral** drží nástroj v řezu. Na úplném pásu, kde jsou obě hrany uzavřené smyčky, které se potkávají v rámci bočního kroku, tvoří pás jednu souvislou spirálu: najíždí na první hraně, otáčí se jen jedním směrem, každou otáčku postoupí o jeden boční krok a vyjíždí na druhé hraně. Není tu žádný šev, žádný přejezd ani obtočení dlouhou cestou dokola, takže na švu nezůstane neobrobený ani úzký proužek. U otevřené dvojice hran **Spiral** v každém kole šikmo přejede po povrchu pásu o jeden boční krok; kde povrch neumožňuje prokázat, že je tento přechod bezpečný, zůstane na tom místě přeskok **Lift**. **Spiral lap** zachovává tento vzor s koly a šikmými přechody i na úplném pásu. Když se pás otáčí v ose C s omezeným pojezdem, oba spirálové styly se odmítnou s uvedením názvu: nemají žádný přejezd s odskokem, při kterém by se osa C mohla odvinout. V takovém případě použijte **Lift**, nebo stroj, jehož osa C se otáčí bez omezení.

**Tangenciální nájezd a výjezd.** Karta Lead in / Lead out má stejný nájezd a výjezd jako Rotary Guided. Se zapnutým nájezdem a výjezdem už nástroj neprovádí zanoření přímo dolů na začátek každého průchodu ani se nezvedá přímo z jeho konce, kde by po tom zůstaly stopy na hotovém pásu. Najíždí po půlkružnici se zadaným poloměrem, která navazuje na průchod ve směru pohybu po něm, a vyjíždí po zrcadlové půlkružnici. Kružnice leží v rovině dané průchodem a radiálním směrem od osy a nástroj v ní drží svou orientaci: rotační osa se během nájezdu ani výjezdu neotáčí. S úhlem předklonu nebo záklonu nebo s bočním posunem drží nájezd a výjezd i tuto orientaci. Nájezd nebo výjezd se použije všude, kde se nástroj zvedá: na první průchod, mezi průchody s přejezdem **Lift**, mezi pásy a z posledního průchodu. Přejezd **Spiral**, který zůstává v řezu, žádný nájezd ani výjezd nedostane: spirála má jeden nájezd na začátku a jeden výjezd na konci. Kde přejezd **Spiral** přejde na náhradní přeskok **Lift**, dostane nájezd a výjezd tento přeskok. Každý nájezd a výjezd se před zápisem zkontroluje stejně jako v Rotary Guided: musí zůstat pod poloměrem odskoku (nebo poloměrem bezpečné vzdálenosti) a žádná část nástroje - kulový konec, břitová část, stopka a držák nástroje, každá na svém vlastním průměru a se svým vlastním rovným koncem - se nesmí dotknout součásti nikde během zanoření nebo zdvihu, na půlkružnici ani při natočení nakloněného nástroje ve volném prostoru. Nájezdy a výjezdy se kontrolují vůči modelu, ne vůči polotovaru. Nájezd nebo výjezd, který kontrolou neprojde, se vynechá: daný průchod si ponechá své zanoření nebo zdvih a poznámky uvedou průchod (pass 3 of band 1) a důvod. Poslední poznámka udává počet zapsaných nájezdů a výjezdů. Poloměr, který není větší než 0, se odmítne s uvedením názvu. Nájezd a výjezd zatím nelze kombinovat s **Stepdown** ani s **Stock to leave** nad 0: každá z těchto kombinací se odmítne s uvedením názvu ("the tangential lead is not proved on a stepdown level" (tangenciální nájezd není ověřen na úrovni hloubky řezu), "... with a stock to leave" (... s přídavkem)), protože nájezd a výjezd úrovně se zatím nekontroluje vůči polotovaru, který ponechá úroveň nad ní, a nájezd a výjezd s přídavkem zatím není ověřen v celém průběhu operace. Pro takové průchody nájezd a výjezd vypněte.

**Časté důvody odmítnutí:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (Rotary Flow potřebuje alespoň jeden vybraný vodicí řetězec, ale nedostal žádný - vyberte jednu šroubovicovou hranu pro celou otáčku, nebo dvě hrany, které ohraničují pás); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (pásy mezi řetězci postupují v opačných směrech - vybírejte vodicí řetězce v pořadí pásů po povrchu); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (Rotary Flow chápe výšku bezpečné vzdálenosti jako poloměr středu koule kolem zadané osy - zvyšte ji); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (Rotary Flow potřebuje kulový nástroj, plochou stopkovou frézu nebo toroidní nástroj); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (zatím není ověřeno pro plochý ani toroidní nástroj); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (pohyb otáčí nástroj po dráze, kterou adresy řídicího systému nesledují - otáčejte součást kolem X, nebo použijte kulový nástroj) (plochý nebo toroidní nástroj na součásti otáčené kolem Y, kde by otočení nástroje přetočilo `B` přes 180 stupňů); "Rotary Flow: a stepdown needs the setup's stock ..." (hloubka řezu vyžaduje polotovar daného upnutí); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (je potřeba více úrovní, než povoluje maximální počet průchodů - zvyšte max passes nebo hloubku řezu); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes omezuje počet úrovní hloubky řezu - nastavte stepdown, nebo vymažte max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (úroveň hloubky řezu zde nedokáže udržet spirálu mimo své dno - křivka kříží osu rotace; použijte styl spojení Lift, nebo nechte hloubku řezu prázdnou).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Pohled na průchody vedené po délce soustružené tyče, z nichž každý je ohnutý jako vybraná vodicí hrana, která ho řídí.](../../../operation-paths.svg#RotaryGuided)

**Použití:** dokončování zkroucené nebo drážkované součásti na plynulé 4osé rotační ose, například polotovaru šroubovitého vrtáku, zkroucené tyče nebo šroubu s proměnným stoupáním, pomocí průchodů vedených po délce součásti. Každý průchod sleduje zkroucení vybraných vodítek, takže nástroj vede řez podél drážek, ne napříč nimi. Zvolte tuto operaci, když přímé průchody operace Rotary Parallel kříží zkroucení pod nevhodným úhlem nebo když se smysl zkroucení podél součásti mění.

**Výběr:** jeden nebo více řetězců hran na kartě Geometry: vodítka. Vodítko je hrana, která probíhá po součásti jedním směrem podél osy, ve směru průchodů: hrana drážky, ostrý lom nebo šev podél tyče. Nevybírejte koncovou smyčku ani okraj, který obíhá součást dokola. Rotary Flow je bere jako strany svého pásu, ale vodítkem být nemohou: podél osy se vracejí zpět a Rotary Guided takové vodítko odmítne s uvedením názvu. Uvádí to první řádek skupiny Selection na kartě Geometry a její bublinová nápověda obsahuje úplné pravidlo.

Řetězce se společným koncem se spojí do jednoho vodítka a karta Geometry je pojmenuje **Guide 1**, **Guide 2** atd.: Ctrl+kliknutí (Cmd+kliknutí v macOS) přidá další část švu. Plocha nebo bod se odmítne. Tečný šev modelu STEP (kde zaoblení přechází do stěny) lze vybrat jen tehdy, když má model tabulku ploch B-rep. Pokud se šev nezvýrazní, importujte model znovu.

**Vodítka řídí směr, neohraničují.** Na rozdíl od Rotary Flow vodítka neoznačují okraje oblasti. Průchody pokrývají celou součást po celém obvodu a od konce ke konci podél osy. Mezi dvěma vodítky přechází zkroucení každého průchodu plynule od jednoho vodítka k druhému. Chcete-li obrobit jen část délky, zadejte **Axial window**.

- Každý průchod vede jedním směrem podél osy a řez je vždy stejný: sousledný (nebo jde o nesousledné frézování). Mezi průchody se nástroj zvedne na poloměr odskoku (nebo poloměr bezpečné vzdálenosti) a vrátí se na počáteční stranu.
- Kde se mění smysl zkroucení, průchody ho sledují a osa A se tam obrací; poznámky uvádějí, na které pozici.
- Vodítko, které se podél osy vrací zpět (například koncová smyčka), se odmítne s uvedením názvu: průchod ho nemůže sledovat od konce ke konci. Odmítne se i vodítko, které je podél osy kratší než jeden průměr kulového konce (koncový okraj kolmý k ose podél ní nezabírá žádnou délku). Obě odmítnutí uvádějí, co vybrat místo toho.

**Osa rotace.** Stejně jako u Rotary Flow: vlastní zadaná osa operace, jinak rotační osa stroje procházející posunutím počátku, jinak osa proložená modelem. **Lateral shift** vyžaduje zadanou osu.

**Držte řez mimo špičku nástroje.** Stejný řádek jako u [Rotary Flow](#rotary-flow), přičemž **Tilt the tool** je vyřazeno: tento druh zatím nemá naklápění nástroje a úhel předstihu nebo boční naklonění uvedené v projektu je při generování odmítnuto (volba pak ukazuje Tilt, s otevřenými řádky, aby je bylo možné nastavit na 0). **Shift the tool** otevírá **Lateral shift**.

**Nedotýkat se.** Na kartě Geometry v části **Boundary** zvolte **Pick protected**, vyberte plochy nebo řetězce hran, od kterých se nástroj musí držet dál (hotovou plochu, plochu základny, upnutý konec), zvolte **Done**, nastavte **Clearance** a stiskněte **Apply**. Průchod, při němž by se kulový konec, břitová část nebo stopka dostaly k chráněné položce blíž, než je bezpečná vzdálenost, se před ní zastaví, provede zdvih na poloměr odskoku a za ní znovu začne. Poznámky uvádějí každou chráněnou položku a počet úseků, které se u ní zastavily. Kontroluje se i přejezd nad položkou: je-li poloměr odskoku tak malý, že se zdvih, přejezd nebo zanoření dostanou blíž, než je bezpečná vzdálenost, operace se odmítne s hlášením "raise the retract" (zvyšte odskok); zvyšte **Retract** (a **Clearance**), nebo zmenšete bezpečnou vzdálenost. Každý pohyb se pak zkontroluje vůči chráněným položkám s celým nástrojem včetně držáku nástroje; pohyb, který je stále příliš blízko, se odmítne s uvedením názvu a nelze jej postprocesovat. Osa rotace a vodítka se stále určují z celého modelu. Je-li zadán **Stock to leave**, nástroj se od chráněné položky drží ve vzdálenosti rovné bezpečné vzdálenosti plus přídavku, stejně jako u ostatních druhů. Rotary Parallel funguje stejným způsobem.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Poloměr bezpečné vzdálenosti (Clearance radius) | 25 nad horní plochou polotovaru, čte se jako poloměr středu koule kolem osy; zobrazuje se jako [válec](#height-cylinders-of-the-rotary-kinds) |
| Výšky | Poloměr odskoku | vypnuto: propojovací přejezdy na poloměru bezpečné vzdálenosti |
| Průchody | Osa rotace | podle stroje |
| Průchody | Držte řez mimo špičku nástroje | Off; Shift the tool otevírá **Lateral shift** (0). Tilt the tool nelze vybrat: u tohoto druhu zatím není naklápění nástroje |
| Průchody | Přídavek k ponechání | 0: kulový konec jede po součásti (stejně jako u [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Průchody | Hloubka řezu (radiální) | Jeden průchod: celá hloubka v jedné úrovni (viz [Hloubka řezu v Rotary Guided](#stepdown-on-rotary-guided)) |
| Průchody | Max. počet průchodů | Bez omezení; zobrazí se po zadání hloubky řezu |
| Průchody | Boční krok | Auto: podle zákona pro výšku hřebínku; zadaná hodnota je největší vzdálenost mezi středy kulového konce v sousedních průchodech, a to na každé pozici (průchody jsou rozmístěny nerovnoměrně) |
| Průchody | Výška hřebínku | 0.05: povolená výška hřebínku mezi průchody |
| Průchody | Osové okno | vypnuto: celá součást podél osy; od a do v mm podél osy od nulového bodu daného posunutím počátku |
| Náběh / výjezd | Tečný nájezd a výjezd | vypnuto: radiální zanoření na každý průchod a radiální zdvih z něj; zapnuto: poloměr v mm (při zapnutí 2) |
| Posuvové rychlosti | Posuvová rychlost / Posuvová rychlost zanoření / Sousledné frézování | 1200 / 300 / zapnuto |

**Nástroj.** Kulový nástroj, plochá stopková fréza nebo toroidní nástroj. Plochá stopková fréza a toroidní nástroj sledují průchody kulového nástroje, přičemž každý bod je posunut ven po své radiále, dokud skutečná fréza (svým plochým čelem, jeho okrajem nebo svým rohem) nedosedne na součást. Každý pohyb mezi dvěma takovými body se kontroluje se skutečnou frézou a tam, kde je to nutné, se řez rozdělí na kratší úseky. Kde průchod přejíždí rovnou plochu a rotační osa stojí, úseky ležící na jedné přímce se opět spojí, takže průchod zůstane jedním dlouhým pohybem. Toroidní nástroj, jehož délka břitu je menší než jeho rohový rádius, je odmítnut a hlášení to konkrétně uvede: kontrola neumí vyhodnotit roh takového nástroje na průchodu, který se stáčí.

> Program se stopkovou frézou s rovným čelem nebo s toroidním nástrojem **zatím nelze postprocesovat**. Kontrola najde zaříznutí skutečné frézy, ale neměří zbytkový materiál, který fréza na součásti ponechá, a proto je postprocesování odmítnuto. Pro součást, kterou chcete obrábět, použijte kulový nástroj.

S plochou stopkovou frézou nebo toroidním nástrojem operace odmítne následující položky a ve zprávě je jmenovitě uvede:

- boční posun;
- přídavek k ponechání;
- hloubku řezu nebo maximální počet průchodů;
- tangenciální nájezd;
- položky **Do not touch**;
- polotovar, který pokračuje za některý konec modelu, pokud osové okno nekončí před tímto koncem ve vzdálenosti alespoň rovné průměru nástroje plus toleranci;
- úhel předstihu nebo bočního naklopení (u tohoto druhu operace se odmítá pro každý nástroj).

Nástroj stojí na radiální přímce vedené z osy. Předstih a boční naklopení zatím u tohoto druhu operace nejsou k dispozici; projekt, který je uvádí, je odmítnut a zpráva je jmenovitě uvede. Karta Passes pak zobrazí oba úhly, abyste je mohli nastavit na 0.

**Tangential lead.** Se zapnutým nájezdem se nástroj už nezanořuje přímo dolů na začátek každého průchodu ani se nezvedá přímo z jeho konce, kde by po tom zůstaly stopy na hotovém povrchu. Najíždí po polovině kružnice se zadaným poloměrem, která se napojuje na průchod ve směru pohybu po něm, a vyjíždí po zrcadlové polovině kružnice. Kružnice leží v rovině dané průchodem a radiální přímkou z osy, takže stoupá od dílu stejně jako zanoření, a nástroj při tom zachovává svou orientaci: rotační osa se během nájezdu ani výjezdu neotáčí. Nájezd nebo výjezd se použije všude, kde se nástroj zvedá: na první průchod, mezi průchody, tam, kde průchod rozděluje vzduchová mezera, a z posledního průchodu. Každý nájezd a výjezd se před zapsáním zkontroluje: musí zůstat pod poloměrem odskoku (nebo pod poloměrem bezpečné vzdálenosti) a žádná část nástroje - koule, břitová část, stopka ani držák, každá na svém vlastním průměru a se svým vlastním plochým koncem, zvětšená na všech stranách o případný přídavek (i na svém plochém konci) - se nesmí dotknout dílu nikde během zanoření nebo zdvihu, na polovině kružnice ani při otáčení nakloněného nástroje mimo materiál. Nájezdy a výjezdy se kontrolují proti modelu, ne proti polotovaru: nájezd do mezery, kde je stále polotovar, jím projede posuvovou rychlostí, stejně jako by to udělalo zanoření. Nájezd nebo výjezd, který kontrolou neprojde, se vynechá: daný průchod si ponechá své zanoření nebo zdvih a poznámky uvedou průchod a důvod. Poslední poznámka udává počet zapsaných nájezdů a výjezdů. Poloměr, který není větší než 0, je odmítnut a zpráva ho jmenovitě uvede.

<a id="stepdown-on-rotary-guided"></a>

### Hloubka řezu u operace Rotary Guided

**Stepdown (radial)** na kartě Passes (mm, ve výchozím stavu prázdné) hrubuje díl po úrovních stejnými vedenými průchody, které jej dokončují. Úrovně se řídí stejným pravidlem jako [Hloubka řezu u operace Rotary Flow](#stepdown-on-rotary-flow):

- První úroveň drží průchody vně válce, který leží o jednu hloubku řezu uvnitř vnějšího poloměru polotovaru daného upnutí; každá další úroveň je drží o jednu hloubku řezu hlouběji. Poslední úrovní je samotný průchod dokončování s vlastním nastavením **Stock to leave** dané operace (nebo na dílu, pokud je tato hodnota 0). Žádná úroveň tedy neprovede řez hlubší než jedna hloubka řezu pod úrovní nad ní, měřeno radiálně.
- **Řezy naprázdno se vynechávají.** Úsek průchodu, který leží mimo polotovar nebo který už obrobila úroveň nad ním, se posuvem neprojíždí. Každý průchod se obrábí v rozsazích, kde vzniká řez v polotovaru. Mezi dvěma rozsahy nástroj provede odskok v radiálním směru na spojovací válec, pootočí se do další polohy a provede zanoření po další radiální přímce, stejně jako mezi dvěma průchody. Úroveň, která nevytvoří žádný řez, se vypustí a poznámky to uvedou. Tato verze považuje za polotovar válec kolem polotovaru daného upnutí, ne polotovar, který odebraly dřívější operace.
- Každá úroveň se kontroluje proti dílu zvětšenému o přídavek a celý program se znovu kontroluje se skutečnou koulí proti dílu. Verify odebírá polotovar pohyb za pohybem, takže stopka a držák se u každé úrovně kontrolují proti polotovaru, který zanechaly úrovně před ní.
- **Do not touch** funguje na každé úrovni stejně jako při dokončování: každá úroveň se zastaví před chráněnou položkou a pokračuje za ní a každý přejezd a každé spojení mezi úrovněmi se kontroluje proti těmto položkám. Úroveň, na které kvůli chráněným položkám nezbývá žádný řez, se vypustí a poznámky to uvedou.
- Válce přejezdů a bezpečné vzdálenosti se v případě potřeby zvětší, aby kulový nástroj minul polotovar. Notes uvádějí, kdy se tak stane.
- **Max passes** omezuje počet úrovní. Polotovar, který potřebuje více úrovní, se odmítne; nikdy se neřeže v menším počtu. Lze jej nastavit jen spolu s hloubkou řezu: přepnutím hloubky řezu zpět na jeden průchod se vymaže.
- Poznámky uvádějí hloubku řezu, úrovně a jejich válce a každou vypuštěnou úroveň.
- Prázdné pole dává stejný program jako dříve a soubor projektu tyto klíče nezapisuje. Přes MCP nastavte `stepdown` a `max_passes` v `params` u `add_operation` nebo `edit_operation`.
- Hloubka řezu vyžaduje polotovar daného upnutí a kulový nástroj řezající středem: do každého rozsahu se vstupuje zanořením po poloměru do polotovaru, který zanechala úroveň nad ním. **Lateral shift** s hloubkou řezu funguje; předstih a boční naklopení se u tohoto druhu operace odmítají, ať je hloubka řezu nastavena, nebo ne.
- Hloubka řezu se zapnutým **Tangential lead** je odmítnuta a zpráva to jmenovitě uvede. Nájezd se kontroluje proti dílu, ne proti polotovaru, který zanechaly úrovně nad ním, a jeho oblouk zasahuje za začátek rozsahu: za koncem dílu je to polotovar, ve kterém žádná úroveň neprovedla řez. Pro úrovně hrubování nájezd vypněte; dokončování bez hloubky řezu si jej může ponechat. Hloubka řezu, která není větší než 0, hodnota Max passes menší než 1 nebo Max passes bez hloubky řezu se odmítne při použití nastavení nebo při otevření souboru.

**Časté důvody odmítnutí:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (operace obrábí vybrané řetězce hran - vyberte je v části Geometry); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (je potřeba kulový nástroj, plochá stopková fréza nebo toroidní nástroj); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (toroidní nástroj má délku břitu menší než rohový rádius - použijte nástroj, jehož břit pokrývá celý roh); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (přídavek zatím není ověřen pro plochý ani toroidní nástroj); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (vodicí řetězec se vrací zpět podél osy - vyberte hranu, která vede podél součásti ve směru průchodu); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (vodicí řetězec je v osovém směru kratší než průměr koule - vyberte delší vedení); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (vodicí řetězce si v dané osové poloze odporují); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (koule by překročila osu rotace - použijte menší); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (boční posunutí vyžaduje zadanou rotační osu); "Rotary Guided: a stepdown needs the setup's stock ..." (hloubka řezu vyžaduje polotovar daného upnutí); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (hloubka řezu vyžaduje zanoření po poloměru, ale tento nástroj neřeže středem); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (kontrola platí jen podél radiály zanoření - vypněte tangenciální nájezd, nebo nechte hloubku řezu prázdnou); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (je potřeba více úrovní, než dovoluje maximální počet průchodů); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes omezuje počet úrovní, na které dělí práci hloubka řezu – nastavte ji, nebo vymažte max_passes). Na stroji s omezeným pojezdem rotační osy se průchod, který se otočí za tento pojezd, odmítne a postprocesování se zablokuje se jmenovitým uvedením důvodu.

## Multi-Axis Rough (víceosové obrábění: hrubování)

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Zobrazení úrovní hrubování s osami nástroje, které se u stěn naklánějí.](../../../operation-paths.svg#MultiAxisRough)

**Určení:** hrubování po úrovních jako u operace 3D Pocket, pohyb za pohybem, s vřetenem nakloněným tam, kde to vyžaduje stěna nebo roh, a svislým tam, kde to dno nevyžaduje. Zvolte ji místo 3D Pocket, když by stopka nebo držák při svislé poloze narazily do hluboké stěny.

**Výběr:** žádný; hrubuje kolem celého modelu. Stejně jako [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) na celém modelu odebírá materiál až k obrysu polotovaru, včetně polotovaru daleko od siluety, a pokračuje přes otevřená ústí zářezů, aniž by zanechávala hřebínek o šířce poloměru nástroje. Ostatní díly zůstávají chráněny stejnými kontrolami.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Výšky | Hloubka řezu | 5 |
| Průchody | Boční krok / Přídavek | 3 / 0 |
| Průchody | Strategie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Průchody | Předstih / boční naklopení / max. naklopení | 0 / 0 / 90 |
| Průchody | Zabránit kolizím stopky | vypnuto |
| Průchody | Tolerance | 0.05 (mez pro ověření) |
| Náběh / výjezd | Nájezd | Zanoření |

Důvody odmítnutí jsou stejné jako u operace 3D Pocket, navíc s výše uvedenými kontrolami orientace.

<a id="multi-axis-deburr"></a>

## Multi-Axis Deburr (víceosové obrábění: odjehlení)

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Řez nástrojem na zkosení naklopeným na sraženou hranu, s jedním bokem v rovině zkosení.](../../../operation-paths.svg#MultiAxisDeburr)

**Určení:** sražení hran jako u operace [Deburr](@/guide/operations/operations-3d.md#deburr), s osou nástroje naklopenou na každé sražení. Jeden bok kužele leží v rovině zkosení, takže hrany, na které svislý kužel nedosáhne, dostanou stejné sražení.

**Výběr:** žádný; stejně jako operace Deburr (odjehlení) najde volně přístupné hrany modelu, se stejnými filtry hran a stejnou velikostí sražení. Polotovarem musí být samotný zdrojový model. Upnutí může obsahovat i další součásti. Každý pohyb se proti nim kontroluje při svém vlastním naklopení a také během změny naklopení. Nástroj se jiné součásti nevyhýbá: dráha, která do některé zasahuje, se přesto vytvoří, ale ověření ji označí a postprocesor ji odmítne. Stejná kontrola proběhne znovu při postprocesingu, takže se najde i součást, kterou přidáte nebo přesunete později.

Uzavřená smyčka hran obrácená k nástroji, například ústí okna nebo okraj kapsy, se obrobí jedním řezem po celém obvodu. V každém rohu se nástroj otáčí v místě, kde se protínají linie špičky obou hran (na pokosu), a ne ve vrcholu, takže sražení dostane roh i oba konce každé přímé hrany.

**Nástroj:** fréza na srážení hran. Jiný druh nástroje je odmítnut ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ..." (Víceosové obrábění – odjehlení přikládá bok kužele na sražení – vyžaduje frézu na srážení hran)).

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Šířka sražení | 0.5 |
| Geometrie | Minimální úhel hrany | 40 |
| Geometrie | Nedosažitelné hrany | Přeskočit s poznámkou (nebo Odmítnout) |
| Průchody | Režim os (osa nástroje) | 5osé naklápění (nebo 4osé obrábění s rotační osou, A kolem X) |
| Průchody | Předklon / záklon / max. naklopení | 0 / 0 / 30 |
| Průchody | Ochrana stopky a držáku | Vždy zapnuto |

Mez naklopení, předklon i záklon jsou každý omezeny na 0 až 85 stupňů a hodnota 0 je povolena. Hodnota mimo rozsah je odmítnuta s uvedením názvu pole, rozsahu a hodnoty, například "max_tilt_deg must be from 0 to 85 degrees (got 86)" (max_tilt_deg musí být v povoleném rozsahu stupňů). Náklon, tedy rozdíl mezi předklonem a záklonem, větší než mez naklopení je odmítnut s uvedením všech tří hodnot. MCP `list_operation_types` uvádí rozsah všech tří polí.

**Dosah.** Zde se maximální naklopení měří od přirozené polohy nástroje na hraně a rozdíl předklon minus záklon musí zůstat v jeho mezích. Hrana, pro kterou v rámci maximálního naklopení neexistuje žádná volná poloha, je mimo dosah: **Skip with note** ji vynechá a srazí ostatní, **Refuse** zastaví operaci. Kužel, stopka a držák se v každé poloze kontrolují proti součásti. Pokud jsou hrany volně přístupné, ale žádná poloha nedosáhne na žádnou z nich, operace je odmítnuta s hlášením "no pose reaches the picked edges" (žádná poloha nedosáhne na vybrané hrany) (nebo na volně přístupné hrany uvnitř naprogramovaného okna). Hlášení uvádí maximální naklopení, počet úseků mimo ně a počet úseků blokovaných stopkou, držákem nebo kuželem, každý s prvním místem výskytu. Zvyšte **Max tilt**, použijte Axis5, použijte nástroj, který z držáku vyčnívá dále, nebo tyto hrany sražte v jiném upnutí.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
