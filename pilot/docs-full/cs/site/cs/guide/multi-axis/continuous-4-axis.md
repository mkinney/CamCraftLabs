+++
title = "Spojité 4osé obrábění: operace s rotační osou"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow a Rotary Guided: dokončování a hrubování na rotační ose."
weight = 3
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Při spojitém 4osém obrábění se rotační osa otáčí, zatímco nástroj provádí řez. V CamCraft to zahrnuje pět operací **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow a Rotary Guided. První tři obrábějí rotační tvar, například hřídel nebo polotovar vačky. Rotary Flow obrábí pás mezi vybranými vodicími řetězci; Rotary Guided vede průchody po délce součásti, řízené vybranými vodicími řetězci. Jejich nastavení, výchozí hodnoty a důvody odmítnutí najdete v referenci [Operace víceosového obrábění](@/guide/multi-axis/operations-multiaxis.md); tato stránka popisuje to, co reference neobsahuje: jak osa souvisí se strojem, posuvovou rychlost, postprocesory a vypracovaný postup.

## Jak se určí osa

Na kartě Passes udává **Rotation axis** směr osy operace. Bez osy operace použije CamCraft přímku rotační osy nastaveného stroje procházející posunutím počátku. Když není uvedeno ani jedno, proloží osu ze sítě. Model musí s takto určenou osou souhlasit. Neshoda je odmítnuta hlášením, které ji jmenuje.

Posunutí počátku umístěte na osu rotační osy. U stolu s osou A kolem X vede osa podél X. Písmeno ve výstupu postprocesoru vychází z nastaveného stroje: A u Doosan DNM, microARC 4 nebo HRT210 a C u `millturn.mch`. Kontrola stroje při postprocesingu stále posuzuje dosah a pojezd.

## Posuvová rychlost při pohybu rotační osy

`tormach.cps` používá pro simultánní pohyby A kolem X posuvovou rychlost v inverzním čase (`G93`). Doba pohybu je ta delší ze dvou: doba, za kterou nástroj projede dráhu z postprocesoru posuvovou rychlostí operace, a doba, za kterou se osa A otočí rychlostí uvedenou v souboru stroje. Pohyb, který otáčí pouze A, zůstává v `G94` s F ve stupních za minutu. `G94` se vrací před každým pohybem, který není posuvem `G93`, a na konci sekce. Soubor stroje musí uvádět rychlost osy A (`max_normal_speed`), jinak postprocesor program odmítne. [Váš první program pro spojité 4osé obrábění](@/guide/getting-started/first-continuous-4axis-part.md) prochází takový program řádek po řádku.

`haas.cps` používá pro A kolem X stejné pravidlo výpočtu času, se třemi rozdíly, které vyplývají z příruček Haas. Pohyb, který otáčí pouze A, je také pohybem `G93`: v `G94` řídicí systém přepočítává F na rychlost osy A pomocí Setting 34 (průměr součásti), které postprocesor nevidí. Rychloposuv, který otáčí A, se zapíše jako `G93 G1` s nejvyšší uvedenou lineární posuvovou rychlostí stroje, ne jako `G0`: při rychloposuvu dojíždějí osy stroje Haas v různých okamžicích. Slovo F je nejvýše 45000, což je největší F v `G93`, které příručka Haas NGC dovoluje. Při volbě **Use rotary brake codes** je M11 před prvním pohybem `G93` a M10 za `G94`.

Ostatní dodávané postprocesory zapisují pro otáčivý pohyb prosté slovo F bez přepočtu na inverzní čas nebo na stupně za minutu. Když soubor stroje uvádí rychlost rotační osy, kontrola stroje podle ní pohyb posuzuje, a `fanuc-lathe.cps` odmítne rychloposuv osy C, když stroj neuvádí rychlost osy C. U těchto postprocesorů nemůže řídicí systém, který pro simultánní pohyby vyžaduje posuvovou rychlost v inverzním čase, použít vygenerovaný program tak, jak je.

## Postprocesory pro spojité pohyby rotační osy

Postprocesory s výstupem TCP zapisují rotační osu, jejíž poloha se mění během řezání: `fanuc.cps` a `doosan-dnm.cps`. `tormach.cps` zapisuje A kolem X, které se mění uvnitř operace, bez TCP: sám převede každý bod do souřadnic stolu, počítá A dál i za 360 (PathPilot hodnotu A nepřetáčí) a pohyby, které otáčejí A, zapisuje v inverzním čase (`G93`) s dodržením posuvové rychlosti a uvedené rychlosti osy A stroje. `haas.cps` také generuje spojité pohyby A kolem X bez TCP, podle výše uvedených pravidel pro posuvovou rychlost. Postprocesory, které tento režim nepodporují, jej odmítnou. Viz [Stroje, kinematika a TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Operace s rotační osou provádějí kontrolu radiálního pole: pás frézy se porovnává s proloženým pláštěm, polotovarem a součástí, aby se odhalilo podříznutí. Síť importovaná hruběji, než bylo přislíbeno, si svou odchylku navíc odečte z přídavku, a pokud přídavek nestačí, operace je odmítnuta. Polotovarem je těleso polotovaru daného upnutí.

## Čelní plochy a sklíčidlo

Rotary Parallel dokončuje celý model, a to včetně jeho dvou čelních ploch, až k ose. Tyč na rotační ose je upnutá na jednom konci. Pokud model končí tam, kde tyč pokračuje do sklíčidla, je průchod po této čelní ploše řezem skrz tyč. Rotary Parallel proto čte polotovar. Když polotovar pokračuje za konec modelu o více než jeden průměr nástroje, střed kulové frézy za tento konec nepřejede: čelní plocha zůstane neobrobená a poznámka u operace tento konec uvede. Když polotovar končí spolu s modelem nebo pokračuje o jeden průměr nástroje či méně, čelní plocha se obrobí až k ose. Polotovar vytvořte tak dlouhý jako skutečná tyč, aby CamCraft viděl materiál, který tam je, a program ověřte řezem naprázdno. Toto pravidlo nelze změnit žádným nastavením.

Rotary Offset potřebuje dvě otáčky rotační osy na každou úroveň s řezem. Dodávaný soubor microARC 4 neuvádí žádný limit pojezdu osy A a dovoluje spojité narůstání hodnot A. Dřívější odmítnutí kvůli pojezdu -360..360 již neplatí. Vlastní soubor stroje může pojezd osy A uvést; postprocesor pak odmítne hodnotu za tímto limitem. Tím se neověřuje nastavení řídicího systému, kabely ani upínací přípravky skutečného stroje.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Rotační osa na pravé straně stolu

Podrobné návody ([indexovaný](@/guide/getting-started/first-4axis-part.md) a [spojitý](@/guide/getting-started/first-continuous-4axis-part.md)) umisťují sklíčidlo na konec -X: X0 je na volné čelní ploše tyče a tyč vede směrem k -X. microARC 4 může být také na pravé straně stolu. Pak je sklíčidlo na konci +X a tyč vede od X0 směrem k +X. Co se změní:

1. **Soubor stroje.** Znaménko vektoru `axis` rotační osy určuje smysl otáčení A (`assets/machines/AGENTS.md`). Na pravé straně je jednotka otočená opačným koncem, takže kladné A otáčí součást kolem osy +X stroje v opačném smyslu. V CamCraft nastavte stroj **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Je to soubor pro levou stranu `tormach-770mx-microarc4.mch` s `"axis": [-1.0, 0.0, 0.0]` u dílu `arc4`. Postprocesor Tormach pro tento soubor obrací znaménko svých slov A: naklopení o 90 stupňů se ve výstupu zapíše jako `G0 A-90` (zajišťuje test `a_reversed_a_vector_posts_the_angle_negated` v `crates/app/tests/tormach_fourth_axis.rs`). Nerozhodujte jen podle strany stolu: rozhodněte podle níže uvedené kontroly v MDI.
2. **Orientace součásti.** Volné čelo tyče umístěte na G54 X0 a konec u sklíčidla na stranu +X. Y0 a Z0 zůstávají jako dříve na ose rotace A. Model a polotovar umístěte tak, aby tyč vedla od X0 směrem k +X, tak jak je upnuta na stroji. Rotary Parallel ponechá čelo modelu na straně sklíčidla, nyní na konci +X, neobrobené, pokud polotovar pokračuje za něj o více než jeden průměr nástroje; poznámka u operace tento konec uvede. Polotovar udělejte stejně dlouhý jako skutečnou tyč.
3. **Zkontrolujte na stroji smysl otáčení osy A.** V režimu MDI, s nástrojem v bezpečné vzdálenosti, spusťte z polohy A0 příkaz `G0 A90`. Pokud se nahoru dostane strana, která směřuje k přední části stroje (-Y), použijte `tormach-770mx-microarc4.mch`. Pokud se nahoru dostane zadní strana (+Y), použijte soubor pro pravou stranu. Po změně znovu spusťte postprocesor. Program nespouštějte, dokud tato kontrola neprojde.

**Co vygeneruje postprocesor.** Součást z [postupu pro indexované obrábění](@/guide/getting-started/first-4axis-part.md), otočená koncem za konec na pravou stranu se souborem pro pravou stranu, vygeneruje program pro levou stranu se změněným znaménkem každého slova X, Y, I a J. Slova Z se nemění. Slova A pro levou stranu jsou `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Na pravé straně jsou stejná, ale pro plochu na spodní straně tyče se vygeneruje `G0 A-180`. Je to stejná poloha jako A180, ale z A90 se rotační osa otočí o 270 degrees na druhou stranu, ne o 90 degrees. Před každou indexací je Z na `G53 G0 Z0`. Toto chování fixuje test `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`).

Tato stránka zatím nemá žádný odečet ze simulátoru pro program pro pravou stranu a ani pro nastavení PathPilot, které rovněž obrací osu A. Pokud takové nastavení zapnete v řídicím systému, osa A se obrátí dvakrát (jednou v postprocesoru, jednou v řídicím systému), proto použijte jen jedno z obou a ověřte to výše uvedenou kontrolou v MDI a řezem naprázdno.

## Postup: dokončování hřídele na stole A

1. Připojte stroj Doosan DNM nebo microARC 4 a jeho postprocesor.
2. Importujte hřídel s osou podél X a umístěte posunutí počátku na osu otáčení rotační osy.
3. Pro hrubování přidejte **Rotary Offset**: nastavte radiální **Stepdown** a horní a dolní stanici.
4. Přidejte **Rotary Parallel** s kulovým nástrojem, Cusp height 0.05, s nulovým předklonem i bočním naklopením.
5. Spusťte obě operace a přečtěte si případná odmítnutí. Výstup vygenerujte postprocesorem Doosan.

Chcete-li hrubovat stejnými průchody, které součást dokončují, nastavte **Stepdown (radial)** na kartě Passes operace Rotary Parallel místo operace Rotary Offset a v téže hrubovací operaci nastavte také **Stock to leave**, aby zbyl materiál na dokončení. Operace pak provádí průchody po úrovních, od vnějšího poloměru polotovaru dolů až k přídavku, a vynechává pohyby, které by byly jen řezem naprázdno. Dokončete druhou operací Rotary Parallel bez hloubky řezu. Viz [Hloubka řezu v Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Zvolte **Rotary Flow** ve skupině **Multi-axis** desktopové aplikace, nebo vytvořte operaci `rotary_flow` přes MCP. Použijte kulový nástroj a na modelu vyberte vodicí řetězce. Dva řetězce ohraničují jeden pás; tři nebo více řetězců obrábí po sobě jdoucí pásy. Jeden šroubovicový řetězec může definovat celou otáčku. Operace kontroluje prostor, který koule při pohybu opíše, vůči součásti. Její ovládací prvky pro osy, nastavení a důvody odmítnutí jsou v [referenci Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Chcete-li z tyčového polotovaru vyhrubovat součást, která není kruhová (ovál, součást s laloky, lopatka), nastavte na kartě Passes **Stepdown (radial)**. Operace pak obrábí stejný vzor po úrovních, z nichž každá leží o jednu hloubku řezu uvnitř úrovně nad ní, od vnějšího poloměru polotovaru dolů až k přídavku, a vynechává pohyby, které by byly jen řezem naprázdno. Pás, který nepokrývá celý polotovar, ponechá vedle sebe stěnu, do které může na hluboké úrovni narazit stopka: ověření (verify) pak zablokuje výstup z postprocesoru. Potom dokončete druhou operací Rotary Flow bez hloubky řezu. Viz [Hloubka řezu v Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Zvolte **Rotary Guided** ve skupině **Multi-axis** desktopové aplikace, vedle Rotary Flow, nebo vytvořte operaci `rotary_guided` přes MCP. Použijte kulový nástroj a na modelu vyberte jeden nebo více vodicích řetězců, například hranu drážky zkroucené tyče. Každý průchod vede po délce součásti jedním směrem a je ohnutý podle vodicích řetězců: ty určují směr průchodů a neohraničují obráběnou oblast. Průchody pokrývají součást po celém obvodu; **Axial window** na kartě Passes je omezuje podél osy.

Praktický postup pro tyč, jejíž zkrut mění smysl (pravý a levý):

1. Upněte tyč na osu A stejně jako pro Rotary Parallel a definujte na ní kruhový polotovar.
2. Přidejte **Rotary Guided** s kulovým nástrojem (například s koulí 6 mm).
3. Na kartě Geometry vyberte řetězce hran jedné drážky: hrany, které vedou podél tyče ve směru průchodů, ne koncové smyčky (ty zpracuje Rotary Flow). Ctrl+kliknutí přidá každý další úsek hrany drážky a na štítcích se zobrazuje **Guide 1**. Pro **Guide 2** vyberte druhý řetězec tam, kam první podél osy nedosahuje; vodicí řetězce, které se podél osy překrývají, musí být zkroucené stejně, jinak je operace odmítne a uvede jejich jména.
4. Nastavte **Cusp height** (nebo zadaný **Stepover**) a pro obrobení jen části délky také **Axial window**.
5. Vygenerujte dráhu. Poznámky uvádějí, kde zkrut mění smysl; osa A tam obrací směr otáčení. Výstup vygenerujte postprocesorem Tormach PathPilot: právě s tímto postprocesorem jsou zafixovány referenční program tohoto druhu operace a případ v katalogu.

Chcete-li tyč před dokončovacím průchodem vyhrubovat stejnými průchody, nastavte **Stepdown (radial)** na kartě Passes první operace Rotary Guided a v téže první operaci nastavte také **Stock to leave**, aby zbyl materiál na dokončení. Operace provádí průchody po úrovních, z nichž každá leží o jednu hloubku řezu uvnitř úrovně nad ní, od vnějšího poloměru polotovaru směrem dolů, a vynechává řez naprázdno. Vyžaduje polotovar daného upnutí a kulový nástroj řezající přes střed. Potom dokončete druhou operací Rotary Guided bez hloubky řezu. Viz [Hloubka řezu v Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Koncová smyčka nebo jiný vodicí řetězec, který se podél osy vrací zpět, dva vodicí řetězce, které si na jedné stanici odporují, plochý nástroj a zadaný předklon nebo boční naklopení jsou odmítnuty s uvedením jejich jména. Nastavení a úplný seznam jsou v [referenci Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Neimplementováno

- Navinutí 2D výkresu (gravírovaného textu nebo vzoru) na válec. Engrave a Trace provádějí řez v plochých rovinách; žádná operace nenavine výkres na rotační osu.
- Posuvová rychlost v režimu inverzního času pro libovolné konfigurace rotačních os. Plynulé režimy Tormach a Haas pokrývají stůl A kolem osy X.
- Nastavení osového omezení pro Rotary Parallel. O tom, které čelo zůstane neobrobené, rozhoduje pouze polotovar.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
