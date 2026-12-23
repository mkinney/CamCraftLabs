+++
title = "Řezání plazmou"
description = "Operace Plasma Profile: řezná spára, směr řezu, náběhy a výběhy, malé otvory, potřebný plazmový stůl a postprocesor a odmítnutí, se kterými se setkáte nejspíše."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka je referenční příručkou k operacím **Plasma Profile** a **Center Punch** ve skupině **Plasma** na pásu karet [operací](@/guide/operations/_index.md). O samotných kartách a o tom, co se vybere kliknutím, pojednává uvedená stránka; co obecně znamená odmítnutí, popisuje stránka [Jak číst odmítnutí](@/guide/reference/refusals.md).

Délky jsou v mm (v palcovém dokumentu v palcích), posuvové rychlosti v mm/min (in/min).

Modrá ukazuje pohyb operace; čárkovaná oranžová ukazuje nájezd a odskok; šedá ukazuje obrobek. Tato schémata nejsou vygenerované NC dráhy a nemají žádné měřítko.

## Stroj, nástroj a postprocesor

**Plazmový stůl.** Operace Plasma Profile potřebuje upnutí, jehož strojem je plazmový stůl, například vestavěný **Tormach 1300PL**; frézka, soustruh nebo soustružnicko-frézovací stroj (s poháněnými nástroji) se odmítne ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first" – operace Plasma Profile je plazmový řez, nejprve je třeba osadit plazmový stůl). Plazmový stůl zase nepřijme žádný jiný druh operace ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Hořák.** Nástrojem je plazmový hořák a jeho průměr je šířka řezné spáry. Cokoli jiného se odmítne ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); hořák neuvádí žádné otáčky ("a plasma torch turns no spindle - its rpm must be 0 ..." – plazmový hořák neotáčí žádným vřetenem).

**Plazmový postprocesor.** Postprocesor **Tormach PathPilot Plasma** slouží plazmovým stolům, a pouze jim. Kontrola stroje posuzuje pojezd X/Y a posuvovou rychlost vůči stolu a odmítne slovo pro vřeteno, nakloněný nebo natočený pohyb a také více nástrojů, než kolik stůl pojme. Osa Z je zdvih hořáku: výšku propálení a výšku řezu nastavuje řídicí systém, takže hloubka řezu ani pojezd Z se neposuzují a 3D simulace polotovaru se pro hořák nespouští. Průchozí řez se místo toho posuzuje podle plazmových pravidel při kontrole před postprocesingem (níže).

## Plasma Profile

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Pohled shora na pohyb hořáku z bodu propálení po náběhu a vnějším profilu desky.](../../../operation-paths.svg#PlasmaProfile)

Operace Plasma Profile používá počáteční bod a bod výjezdu. Propálení je na náběhu, který dosedá do počátečního bodu. Výběh a vypnutí hořáku jsou v bodě výjezdu. Výběr, u kterého nelze dodržet některé plazmové pravidlo, se odmítne a hlášení ho jmenuje.

<a id="stored-torch-recipes"></a>

### Uložené receptury hořáku

Plazmový hořák může mít uložené receptury řezných dat podle materiálu a přesné tloušťky desky. Každá receptura uvádí svou posuvovou rychlost řezu a šířku řezné spáry. Může také obsahovat výšku řezu, výšku propálení a výšku přenosu oblouku, prodlevu propálení, procentuální hodnotu a prodlevu přeskoku taveniny, proud, napětí oblouku, kapacitu propálení a příznak startu z hrany. Prázdné nepovinné hodnoty znamenají vlastní tabulku řídicího systému; žádné hodnoty z řezných tabulek se nedodávají ani neodvozují.

Receptury se zadávají prostřednictvím projektu, knihovny nástrojů nebo definice nástroje přes MCP. Editor nástrojů je zachovává, ale editor receptur zatím nemá. **Uložené receptury zatím nenastavují parametry operace, dráhy nástroje ani postprocesovaný výstup.** Operaci nebo tabulku řídicího systému i nadále nastavujte výslovně.

Chybná receptura se odmítne s uvedením názvu nástroje. Tloušťka, šířka řezné spáry a posuvová rychlost musí být kladné. Duplicitní záznamy se stejným materiálem a tloušťkou se odmítnou. Deska tlustší, než je uvedená kapacita propálení, vyžaduje start z hrany. Samotný materiál nikdy nevybere recepturu pro tloušťku a nepoužívá se ani nejbližší tloušťka.

### Nastavení operace

**K čemu slouží:** vyřezávání součástí z ploché desky: jeden průchozí řez na každý obrys, s ofsetem řezné spáry na stranu odpadu, obloukovými náběhy a výběhy, otvory řezanými před vnějším obrysem, který součást uvolní, a s pomalejším řezem s propálením ve středu u malých otvorů.

**Výběr:** uzavřené obrysy a otevřené úseky, které se mají řezat, na záložce Geometry. Bez výběru se řeže průchozí silueta modelu. Uzavřený obrys se řeže se spárou na straně odpadu; otevřený úsek se řeže po své ose, bez strany pro spáru a bez náběhů a výběhů.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Šířka řezné spáry | Hořák: průměr hořáku |
| Geometrie | Korekce | In computer (ofsetovaná dráha); nebo In control (v řídicím systému, G41/G42) |
| Geometrie | Směr | Vnější CW, otvory CCW; nebo Reversed: vnější CCW, otvory CW |
| Výšky | Výška bezpečné vzdálenosti (hořák vypnutý) | 25 nad horní plochou polotovaru |
| Výšky | Horní strana desky / Spodní strana desky | horní plocha modelu / spodní plocha modelu |
| Výšky | Výška propálení / Výška řezu | Řídicí systém (prázdné) |
| Průchody | Malý otvor pod | 32 |
| Průchody | Posuvová rychlost u malých otvorů | 65 % |
| Průchody | Přepálení | 0 |
| Průchody | Držet přídržnými můstky | vypnuto |
| Náběh / výjezd | Délka náběhu / Délka výběhu | 5 / 3 |
| Posuvové rychlosti | Posuvová rychlost řezu / Prodleva propálení | AutoFS (prázdné: tabulka materiálů řídicího systému) |

**Řezná spára.** Dráha je dráhou středu hořáku: každý pohyb se zapáleným hořákem je od součásti odsazen o polovinu šířky spáry na stranu odpadu. Volba **In control** vypíše do programu obrys součásti s G41/G42 a ofset nechá na řídicím systému; vyžaduje přímé náběhy a výběhy dlouhé alespoň jako poloměr spáry.

**Směr.** Ve výchozím nastavení se vnější obrysy řežou po směru hodinových ručiček a otvory proti směru, takže kolmá hrana po plazmovém oblouku připadne na součást a zkosená hrana na odpad. Volba **Reversed** obojí prohodí a dráha to uvádí.

**Náběhy a výběhy.** Oblouky na straně odpadu. Náběh nebo výběh, pro který vedle součásti není místo, se zkrátí a dráha to uvede ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). Místo se ověřuje po celé délce náběhu či výběhu, tětivu po tětivě, takže tenká sousední součást mezi dvěma jeho body se nikdy neprotne: náběh či výběh se zkrátí, nebo se odmítne s uvedením názvu, pokud žádná délka nevyhovuje. Stejná zkouška platí pro náběhy a výběhy u vodního paprsku a laseru, pro náběh u malého otvoru a pro linii propálení.

**Malé otvory.** Otvor s průměrem menším než **Small hole below** nebo menším než 1.5x tloušťka desky má náběh z místa blízko svého středu, nemá výběh (místo toho **Overburn** pokračuje za počátek) a řeže se rychlostí **Small hole feed**, která je podílem posuvové rychlosti řezu.

**Přídržné můstky.** Volba **Hold with tabs** ponechává neproříznuté mezery o šířce **Tab width**, které drží součást v desce, aby se nemohla vyklopit do hořáku. **Automatic tabs** rozmístí po každém vnějším obrysu rovnoměrně zadaný počet můstků, nebo můstek po každé zadané rozteči, mimo ostré rohy. Při zadané rozteči není žádný řez mezi dvěma můstky delší než tato rozteč: musí-li se můstek odsunout z rohu, CamCraft přidá ještě jeden můstek. Poloha můstku přidrží obrys nejbližší jejím souřadnicím X, Y. Přepsání nastavení pro obrys dá obrysu nejbližšímu svému bodu vlastní automatické můstky, nebo žádné. Obrys s můstky se řeže po úsecích: u každého můstku hořák zhasne a za ním se znovu zapálí, s přímými náběhy a výběhy. Můstek na malém otvoru nebo na obrysu s počátečním bodem či bodem výjezdu se odmítne s uvedením názvu. Každý úsek přebírá délky náběhu a výběhu svého obrysu, včetně jejich přepsání; styl náběhu nebo výběhu, který by zasahoval přes můstek, se položí kolmo k řezu. Při startu z hrany začíná každý úsek samostatně od hrany desky a úsek, k němuž nevede žádná přímá dráha od hrany desky, se odmítne s uvedením názvu.

**Potlačení jednoho automatického můstku.** Řádky můstků na záložce Passes zobrazují **Suppress an automatic tab**, pokud má některý obrys automatické můstky. Zadejte bod: automatický můstek, jehož střed mezery leží tomuto bodu nejblíže, a to do vzdálenosti šířky můstku plus poloměru řezné spáry, se vynechá a ostatní můstky zůstanou na svých místech. **Remove suppressed tab** bod opět odebere. Bod, který neurčuje žádný automatický můstek, dva body určující stejný můstek, bod, který není konečný, a potlačení u operace bez automatických můstků se odmítnou s uvedením názvu. Příkaz MCP `edit_operation` nastaví seznam pomocí `{"tabs": {"suppress": [[x, y]]}}` a prázdným seznamem ho vymaže.

**Posouvání automatických můstků.** **Automatic tabs start offset** (záložka Passes, zobrazuje se, pokud má některý obrys automatické můstky) posune první automatický můstek každého obrysu o tuto vzdálenost podél jeho řezu, proti směru hodinových ručiček, od středu nejdelší hrany obrysu. Ostatní můstky následují se stejnou roztečí a jejich počet se nemění. Ofset pokračuje dokola po obrysu a každý můstek se jako dosud stále odsune z ostrého rohu nebo od ručního můstku. 0 (výchozí hodnota) rozmístí můstky tam, kde byly vždy. Hodnota, která není číslo, záporná hodnota, hodnota větší než 100000 mm a ofset bez automatických můstků se odmítnou s uvedením názvu. Příkaz MCP `edit_operation` ho nastaví pomocí `{"tabs": {"start_offset": 10}}`.

**Rohové smyčky a přeřezání.** Každý vnější roh, ve kterém řez změní směr o zadaný úhel nebo více, může dostat smyčku v odpadu, buď trojúhelníkovou, nebo obloukovou: řez pokračuje přímo za roh, otočí se v odpadu a vrátí se na další hranu, takže hořák v rohu nezpomaluje a nesetrvává na součásti. **Přeřezání** pokračuje v řezu každého uzavřeného obrysu za jeho počátek; výběh vychází z konce přeřezání. Obojí se nastavuje přes MCP (`corner_loops` s `min_angle`, `size` a `shape` a dále `overcut` v mm); záložka Passes je nezobrazuje. Každá smyčka se ověřuje vůči součásti a jejím sousedům zvětšeným o poloměr řezné spáry. Smyčka, pro kterou není místo, se zkrátí (celkem čtyři pokusy, jako první se zkouší zadaná velikost) a poznámky k dráze to uvedou; pokud žádný pokus nevyhovuje, operace se odmítne s uvedením názvu. Poznámka k dráze uvádí největší dosah položených smyček: zkontrolujte ho vůči hraně desky a upínkám. Obojí se při korekci **In control** odmítne. Obrys s můstky nedostane žádnou smyčku ani přeřezání a malý otvor nedostane žádnou smyčku (malý otvor si ponechává **Overburn**). Plazmový bod výjezdu musí být na konci přeřezání nebo za ním.

**Pravidla dráhy a akční body.** Řádky na záložce Passes a na záložce Lead in / Lead out zobrazují a upravují pravidla, která mění posuvovou rychlost podél řezu. Každé pravidlo je řádek s přepínačem; jeho řádky se zobrazují, jen když je zapnuté, a koeficient posuvové rychlosti se zobrazuje jako procento posuvové rychlosti řezu.

- **Lock THC on small holes** u malých otvorů zablokuje řízení výšky hořáku.
- **Corner rule:** u rohu s úhlem pod **Corner under angle** se řez vede posuvovou rychlostí **Corner feed**, a to od vzdálenosti **Corner before** před rohem po vzdálenost **Corner after** za ním, s volitelným **Corner THC lock**. **Corner dwell** (ve výchozím stavu vypnuto) zastaví zapálený hořák v každém takovém rohu na dobu **Corner dwell time**, 0.001 až 60 s. Postprocesor Tormach PathPilot pro plazmu tam zapíše `G4 P<seconds>`; postprocesor, který neumí zapsat prodlevu, ji odmítne hlášením, které ji jmenuje. Prodlevu v rohu nelze kombinovat se smyčkami v rozích.
- **Cut end rule:** posledních **Cut end distance** řezu se provede posuvovou rychlostí **Cut end feed**, s volitelným zámkem.
- **Lead-in rule** (karta Lead in / Lead out): náběh se provede rychlostí **Lead-in feed**, s volitelným zámkem.
- **Action points:** **Add action point** vytvoří bod (X, Y) s délkou, koeficientem posuvové rychlosti, zámkem THC a volitelným názvem signálu (A-Z, 0-9, `_`). Bod působí na úsek řezu nejbližší jeho poloze, a to v rozsahu své délky. Uchová se nejvýše 256 bodů; **Remove action point** jeden odstraní.

Pravidla vyžadují ofset řezné spáry počítaný počítačem, nikoli G41/G42. Apply je potvrdí jako jednu úpravu, kterou lze vrátit zpět.

**Výšky a posuvové rychlosti.** Jeden průchozí řez v úrovni horní strany desky; žádné hloubkové kroky nejsou. Prázdné výšky, posuvová rychlost a prodleva propálení se ponechávají na řídicím systému (AutoFS); zadaná hodnota musí být kladná ("a stated feed must be positive - leave it blank for the controller's").

**Zákony plazmy.** Generování odmítne každý pohyb se zapáleným hořákem, jehož řezná spára by zasáhla do součásti, i každou hranu, které řezná spára nikdy nemůže dosáhnout. Při kontrole před postprocesingem vedou pořadí řezů a křížení řezů k odmítnutí; křížení řezné spáry a zvednutí výřezu vyvolají varování, jmenovitě uvedené na řádku:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused";
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (obrys C...: hořák se k hraně součásti poblíž X... Y... nikdy nepřiblíží na šířku řezné spáry – drážku, zářez nebo drážku pro pero užší než řezná spára (... mm) ofset přemostí a řez v ní nevznikne; rozšiřte ji nad šířku řezné spáry, nebo použijte užší řeznou spáru);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (pořadí řezů: řez obrysu C... následuje po obrysu C..., který jej obklopuje – díra po svém vnějším obrysu (nebo ostrůvek po své díře) řeže do již uvolněné součásti);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (křížení řezů: řez obrysu C... kříží řez obrysu C... – řezná spára prochází již vyříznutou součástí);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (křížení řezné spáry: obrys C... se na šířku řezné spáry přibližuje k řezu obrysu C... – regulace výšky hořáku může hořák stáhnout dolů do otevřené řezné spáry).

Tato dvě varování postprocesing nezablokují. Verify uvede každé z nich jako nález druhu `plasma_kerf_crossing` nebo `plasma_tip_up` s `blocks_post: false`. Stejný text je ve varováních operace. Přečtěte si je před postprocesingem: čistý výsledek ověření neznamená, že žádná plazmová varování nejsou.

**Častá odmítnutí:** "plasma profile: no contour to cut" (plazmový profil: žádný obrys k řezu); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (vybraný obrys kříží sám sebe – dráha řezu nemůže křížit vlastní řeznou spáru); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (vybraný obrys nemá žádnou plochu (smyčka nulové délky nebo s body v přímce) – není co obříznout); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (korekce v řídicím systému vyžaduje přímý náběh dlouhý alespoň jako poloměr řezné spáry – řídicí systém na něm vytvoří ofset; uvádí se i délka náběhu); "the clearance plane (...) must stand above the cut plane (...)" (rovina bezpečné vzdálenosti musí ležet nad rovinou řezu); "plasma profile: the plate's bottom (...) stands above its top (...)" (plazmový profil: spodní strana desky leží nad její horní stranou).

## Center Punch

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Pohled shora na hlavu ve středu každé malé kružnice, s jednou značkou v každém středu a bez značky ve velké kružnici.](../../../operation-paths.svg#CenterPunch)

Center Punch označí střed každé díry, která je příliš malá pro čisté propálení. Na značce se později vrtá vrtákem. Operace neprovádí žádný řez.

- **Geometry.** Vyberte kružnice, nebo použijte model: kandidátem je každá uzavřená kružnice obrysu modelu. **Minimum diameter** a **Maximum diameter** vymezují pásmo. Kružnice s průměrem v pásmu dostane jednu značku ve svém středu. Ostatní kružnice a ostatní obrysy značku nedostanou. Pokud v pásmu není žádná kružnice, operace je odmítnuta hlášením, které ji jmenuje.
- **Dwell.** Doba každé značky, od 0.001 s do 60 s.
- **Mark with.** **Torch** zapálí hořák na dobu prodlevy: postprocesor zapíše `M200`, `M209 P<dwell>`, `G15`, `G16` a `M205`, bez řezného pohybu. **Marking head** používá druhou hlavu stroje. Tuto hlavu uvádí soubor stroje (viz [Stroje](../../check-and-post/machines/)). Postprocesor pošle hořák do polohy značky minus ofset hlavy a zapíše zapínací kód hlavy, `G4 P<dwell>` a její vypínací kód. Hořák se nezapálí.

Zařaďte Center Punch před řezy v jeho upnutí. Program se postprocesorem zapisuje v pořadí stromu. Center Punch, který je za Plasma Profile, je při kontrole před postprocesingem odmítnut hlášením, které jej jmenuje: řez už součást uvolnil, takže pozdější značení není bezpečné.

Kontrola stroje posuzuje, kam se hořák dostane u každé značky, se započteným ofsetem hlavy. Značka, která dostane hořák mimo pojezd osy X nebo Y, je odmítnuta hlášením, které ji jmenuje. Hlášením, které ji jmenuje, je odmítnuta i značkovací hlava, kterou soubor stroje neuvádí.

Upnutí pro vodní paprsek a laser tuto operaci zatím nemají.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
