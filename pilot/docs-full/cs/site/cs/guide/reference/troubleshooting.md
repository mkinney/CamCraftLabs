+++
title = "Řešení potíží"
description = "Najděte hlášení, které vidíte, zjistěte, co znamená a jak problém odstranit."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Tato stránka je uspořádána podle toho, co vidíte. Najděte hlášení (nebo jeho začátek; části v lomených závorkách se doplňují podle vaší operace, nástroje nebo čísel), přečtěte si, co znamená, a pak postupujte podle řešení. Pravidla, podle kterých dochází k odmítnutí, najdete v části [Jak číst odmítnutí](@/guide/reference/refusals.md).

## Aplikace neotevře okno

### `no GPU adapter could render to this window`

**Význam.** CamCraft vykresluje pomocí grafické karty a žádný z adaptérů, které vyzkoušel, nedokázal zobrazit obraz v okně. Hlášení dále vypisuje, co bylo vyzkoušeno a co bylo přeskočeno.

**Příčiny.** Starý nebo chybějící grafický ovladač; vzdálená plocha nebo virtuální stroj bez GPU; ovladač, který funguje jen s jedním grafickým backendem.

**Řešení.**
1. Aktualizujte grafický ovladač a spusťte aplikaci znovu.
2. Vyberte backend: spusťte CamCraft s `--gpu-backend dx12`, `metal`, `vulkan` nebo `gl`, případně nastavte proměnnou prostředí `CAMCRAFT_GPU_BACKEND` na jednu z těchto hodnot. Přepínač má přednost před proměnnou.
3. Pokud se použije nesprávná karta, zadejte tu, kterou chcete, pomocí `--gpu <part of its name>` (nebo `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Význam.** Požadovaný backend není žádný z těch čtyř. CamCraft ho odmítne a uvede jeho název, místo aby potichu vybral jiný.

**Řešení.** Opravte zápis v `--gpu-backend` nebo `CAMCRAFT_GPU_BACKEND`. Přepínač bez hodnoty (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) se odmítne stejným způsobem: zadejte mu hodnotu.

## Pracovní prostředí při otevření CamCraftu zamrzne nebo se restartuje (Linux, dvě GPU)

**Význam.** Máte více než jednu grafickou kartu a CamCraft vykreslil své okno na samostatné (diskrétní) kartě, ke které není připojen žádný monitor, zatímco vaše monitory jsou na druhé kartě (často té, která je integrována v procesoru). Některá prostředí Wayland nedokážou převzít obraz z karty, která neobsluhuje žádný monitor. Bylo to pozorováno s KDE Plasma 6.8 a kartou Intel Arc na stolním počítači: pracovní prostředí zapíše do logu `Vulkan device lost` a může spadnout, čímž se zavřou všechna otevřená okna. Jiné programy na stejné kartě způsobují totéž, například `vkcube`, takže příčinou je pracovní prostředí a grafický ovladač, ne CamCraft.

V logu (`camcraft.log`) je uvedeno, která karta byla použita. Pokud byla k dispozici druhá karta, obsahuje také řádek, který začíná `gpu: drawing on the discrete`.

**Řešení.** Vyberte kartu, ke které jsou připojeny vaše monitory:
1. Spusťte CamCraft s `--gpu <part of its name>`, například `--gpu "UHD Graphics 630"`, nebo nastavte `CAMCRAFT_GPU` na stejný text. Názvy jsou v řádcích logu `gpu: seen`.
2. Nebo ho spusťte přes X11 místo Waylandu, přičemž zůstane použita diskrétní karta: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## Výpočty na GPU přecházejí na CPU

Log může hlásit `uncaptured GPU error` nebo `GPU compute device lost`. Sdílené výpočetní zařízení pak zůstane vypnuté po celý zbytek běhu procesu. CamCraft si uchová důvod prvního selhání, jednou ho zapíše do logu a pro pozdější výpočty řezů v polotovaru používá cestu přes CPU. Selhané výpočetní zařízení nevytváří opakovaně znovu.

Chcete-li spustit program s vypnutými výpočty na GPU, nastavte před spuštěním CamCraftu `CAMCRAFT_GPU_COMPUTE=off`. Tím se nevybírá adaptér, který vykresluje okno. Přechod výpočtů na CPU neřeší každé selhání grafického ovladače: pokud se okno nedokáže vykreslit, použijte výše uvedený postup pro potíže s oknem. Náhradní výpočet na CPU neobchází ověření ani nezaručuje bezpečnost stroje.

## Postprocesování

Všechna tato hlášení se zobrazují v okně **Post refused**; do souboru se nic nezapsalo.

### `no operations to post`

**Význam.** Dokument nemá žádnou operaci k zapsání.

**Řešení.** Přidejte operaci, pak ji vygenerujte a znovu spusťte postprocesování.

### `no operations to post: every operation is suppressed`

**Význam.** Operace existují, ale všechny jsou vypnuté, takže program by byl prázdný.

**Řešení.** Zrušte potlačení operací, které mají být v programu.

### `<operation>: no toolpath yet - generate it first`

**Význam.** Operace nebyla nikdy vygenerována, takže není co postprocesovat.

**Řešení.** Vyberte operaci, klikněte na **Generate** a znovu spusťte postprocesování.

### `<operation>: inputs moved since generation - regenerate before posting`

**Význam.** Dráha nástroje operace je zastaralá. Po jejím vygenerování se změnil model, polotovar, nástroj, posunutí počátku nebo vlastní nastavení operace. Stránka operace zobrazuje tentýž stav jako `Stale` spolu s důvodem.

**Řešení.** Vyberte operaci a klikněte na **Generate**. Chcete-li najít všechny zastaralé operace, hledejte na stránkách operací `Stale`. Nástroj se stejným názvem načtený ze souboru knihovny nástrojů také způsobí, že operace, které ho používají, zastarají: vygenerujte je znovu.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Význam.** Nástroj, se kterým byla operace vytvořena, byl smazán, už není nástrojem nebo nedokáže provést řez pro tento druh operace (hlášení uvádí, co operace potřebuje). Opětovné vygenerování by nepomohlo, proto je postprocesování zablokováno a hlášení uvádí, kvůli čemu konkrétně.

**Řešení.** Otevřete operaci, na její kartě Geometry vyberte vhodný nástroj (nebo nástroj znovu přidejte) a znovu klikněte na **Generate**.

### `<operation>: tool <n> is not in the library`

**Význam.** Číslo nástroje dané operace není v knihovně nástrojů dokumentu.

**Řešení.** Přidejte nástroj nebo pro operaci vyberte jiný a pak ji vygenerujte znovu.

### `post blocked - <operation>: <n> warning(s): ...`

**Význam.** Vlastní kontroly operace našly v její dráze nástroje něco nebezpečného. Označené pohyby jsou vyznačeny v zobrazovacím okně. Řádky níže vysvětlují běžná varování.

**Řešení.** Přečtěte si varování, opravte nastavení nebo geometrii, které každé z nich uvádí, a vygenerujte znovu.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Význam.** Simulace celého programu zjistila materiál odebraný ze součásti, a to v určitém počtu buněk mřížky, s uvedením největší hloubky a místa.

**Příčiny.** Příliš malý nebo záporný přídavek na polotovaru; příliš velký nástroj pro roh; polotovar nebo model jsou vůči sobě nesprávně umístěny; dráha nástroje dřívější operace, která dělá řez do dokončeného povrchu.

**Řešení.**
1. Spusťte **Simulate** a **Deviate**, abyste zjistili, kde to je.
2. Opravte operaci, která tam provádí řez (zkontrolujte její přídavek, nástroj a hloubky), a vygenerujte ji znovu.
3. Znovu spusťte postprocesování.

### `stock sim did not judge this program: ...`

**Význam.** Simulace polotovaru nedokázala program zkontrolovat, takže CamCraft nemůže říct, že je bezpečný. Pokud operace nepokrývá ani žádná jiná kontrola, postprocesování se odmítne, místo aby prošlo bez posouzení.

**Řešení.** Přečtěte si důvod za dvojtečkou. Typickými důvody jsou chybějící polotovar (viz položka `no stock yet` níže) nebo operace bez aktuálního výsledku: nastavte polotovar, znovu vygenerujte jmenované operace a znovu spusťte postprocesování.

### `<operation> carries no generator-time verify verdict`

**Význam.** Dráha nástroje operace byla vygenerována bez bezpečnostní kontroly, která probíhá při generování, takže ji nic neposoudilo.

**Řešení.** Vygenerujte operaci znovu.

## Po aktualizaci operace zastarají

Nové sestavení může opravit závadu v generátoru drah nástroje. Když taková oprava změní dráhu nástroje, každá dráha nástroje uložená v mezipaměti, kterou projekt uložil před opravou, se jednou zobrazí jako zastaralá. Před postprocesováním tyto operace znovu vygenerujte. Starý chybný pohyb se pak nikdy nemůže nepozorovaně dostat do výstupního programu.

## Varování ověření (kolize)

Tato varování se zobrazují na stránce operace a v zobrazovacím okně a blokují postprocesování.

### `shank/holder at move <n> collides with the uncut stock` (nebo `... the part or an island`)

**Význam.** Stopka nástroje nebo držák zasahuje při tomto pohybu do materiálu: nástroj je pro danou hloubku příliš krátký nebo je držák pro daný prostor příliš široký.

**Řešení.** Použijte delší nástroj nebo větší vyložení (**Tools**, držák a délka nástroje), štíhlejší držák nebo menší hloubku záběru a vygenerujte znovu.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Význam.** Držák se k součásti nebo neobrobenému polotovaru přiblíží více, než dovoluje jeho bezpečná vzdálenost.

**Řešení.** Stejné jako výše: větší vyložení nebo menší držák.

NC simulace externího programu (programu, který CamCraft nevygeneroval) také čte nástroj tak, jak je upnut: jeho vyložení, nakreslený krček a těleso držáku, a posuzuje je vůči součásti, nikoli jako prostý válec. Když tedy v takovém programu osazení držáku narazí do součásti, simulace to nahlásí jako nález tělesa a neprojde to bez upozornění.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Význam.** Rychloposuv by vedl skrz polotovar, a ne nad ním. Pohyb je pod rovinou bezpečné vzdálenosti, nebo je v rovině bezpečné vzdálenosti a tato rovina sama leží uvnitř polotovaru. Ve druhém případě má operace navíc poznámku `Clearance in stock: ...` s výškami.

**Řešení.** Na kartě Heights dané operace zvyšte výšku bezpečné vzdálenosti na horní plochu polotovaru nebo nad ni a vygenerujte znovu. Snížení polotovaru čelním frézováním v dřívější operaci neopraví rovinu bezpečné vzdálenosti, která leží uvnitř polotovaru: první pohyb operace musí stále minout polotovar v podobě, jakou měl na začátku (viz položka o prvním rychloposuvu níže).

NC simulace postprocesovaného nebo externího programu provádí řezy do polotovaru v pořadí programu a každý rychloposuv posuzuje vůči polotovaru v tom stavu, v jakém ho zanechaly dřívější pohyby, takže se tam najde i rychloposuv do polotovaru v místě, kde řez ještě neproběhl. Rychloposuv, na který se kontrola v rámci svého limitu nedostala, hlásí "rapid move <n> was not judged (station budget spent)". To neznamená, že kontrolou prošel.

### `tool meets the part on rapid move <n>`

**Význam.** Nástroj, jeho stopka nebo jeho držák se při rychlém pohybu dotýká hotové součásti. Tímto pohybem může být zdvih nebo sjezd, nejen přejezd. Nejde o výše uvedené hlášení o polotovaru: rovina bezpečné vzdálenosti může být správně. Diagnostika zobrazuje rychloposuvy do součásti ve vlastní skupině, odděleně od rychloposuvů do polotovaru, každý s číslem pohybu. MCP `verify` hlásí druh `rapid_in_part`. Tento nález blokuje postprocesing.

**Náprava.** Vyberte uvedený pohyb v zobrazovacím okně. Přesuňte nájezd nebo spojovací pohyb dál od součásti, zvyšte výšku odskoku nebo výšku bezpečné vzdálenosti, případně použijte kratší nebo štíhlejší sestavu nástroje. Potom znovu vygenerujte.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Význam.** Po výměně nástroje stroj neví, kde nad stolem nástroj stojí. Nejprve vyjede nahoru nebo sjede dolů na výšku bezpečné vzdálenosti a potom se v této výšce přesune na začátek operace. Tento pohyb může vést nad kteroukoli částí polotovaru nebo nad kterýmkoli upínacím přípravkem. (Postprocesor Haas místo toho vyjede na bezpečnou výšku stroje, pokud ji soubor stroje uvádí, a sjede dolů na začátku operace. Kontrola je stejná.) Zde je výška bezpečné vzdálenosti `Z<h>` níže než vrch polotovaru nebo upínacího přípravku (`Z<t>`), takže pohyb by do něj mohl narazit. Kontrola bere v úvahu celý polotovar ve stavu, v jakém byl na začátku, a každý upínací přípravek v upnutí, ať stojí kdekoli, protože místo, odkud nástroj přijíždí, není známo. U nakloněné operace (3+2) se výšky měří podél nakloněného nástroje od počátku nakloněné roviny.

**Náprava.** Na kartě Heights dané operace zvyšte výšku bezpečné vzdálenosti nad `Z<t>` a znovu vygenerujte. To platí i pro operaci v kapse, jejíž řez již provedla dřívější operace: její výška bezpečné vzdálenosti musí stále být nad vrchem polotovaru ve stavu, v jakém byl na začátku, a nad vrchem každého upínacího přípravku.

Postprocesing a **Verify** provádějí tuto kontrolu znovu vůči upínacím přípravkům a polotovaru v jejich aktuálním stavu, bez nového generování. Upínací přípravek, který po Generate přidáte nebo zvýšíte, se zachytí při postprocesingu, a upínací přípravek, který odsunete z dráhy prvního pohybu, ho už neblokuje. Pokud toto nové vyhodnocení nelze dokončit nebo nelze posoudit stůl stroje, zůstávají v platnosti verdikty z posledního Generate a řádek postprocesingu to uvede. Stránka operace zobrazuje verdikt z posledního Generate, dokud se operace nevygeneruje znovu.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Význam.** Stejná kontrola jako v předchozím oddílu, u nakloněné operace (3+2). Výšky se měří podél nakloněného nástroje. `<h>` je výška bezpečné vzdálenosti, jak ji nastavuje operace, a `<t>` je nejvyšší roh polotovaru nebo upínacího přípravku, měřený stejným způsobem. Nejvyšší roh je na straně, kterou naklopení zvedá, takže může být výše než vrch polotovaru, když polotovar stojí rovně.

**Náprava.** Na kartě Heights dané operace zvyšte výšku bezpečné vzdálenosti alespoň o `<d>` mm a znovu vygenerujte.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Význam.** Nástroj, držák nebo rychloposuv naráží do svěráku, upínky nebo jiného upínacího přípravku v upnutí. Kontrola bere nástroj tak, jak je upnutý: s vyložením, zakresleným krčkem a tělem držáku. NC simulace postprocesovaného programu posuzuje tentýž upnutý tvar vůči upínacím přípravkům.

**Náprava.** Na stránce Fixtures daného upnutí přesuňte upínací přípravek nebo změňte jeho velikost, případně upravte operaci tak, aby se mu vyhnula (delší nástroj, jiné najetí), a znovu vygenerujte.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Význam.** Upnutí obsahuje upínání obrobku a kontrola upínacích přípravků proběhla bez tělesa vřetena, protože soubor stroje pro něj neuvádí žádný rozměr (nebo není nasazen žádný stroj: řádek pak hlásí "no machine is mounted"). Nástroj, stopka a držák zkontrolovány byly. CamCraft nikdy rozměr tělesa vřetena nepředpokládá. Tento řádek uvádí jak zpráva o ověření, tak NC simulace. Je to řádek "not judged" (neposouzeno), neznamená, že kontrola prošla.

**Náprava.** Uveďte průměr a délku tělesa vřetena u hlavy stroje (`body_diameter` a `body_length` v souboru `.mch`), nebo nasaďte stroj, který je uvádí, a proveďte ověření znovu. Do té doby kontrolujte bezpečnou vzdálenost mezi tělesem vřetena a upínáním obrobku přímo na stroji.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Význam.** Upnutí obsahuje upínání obrobku a soubor stroje uvádí pouze konec vřetena (`body_nose_only: true`). Kontrola upínacích přípravků posoudila nástroj, stopku, držák a konec vřetena, ale ne širší hlavu vřetena nad koncem vřetena. Tento řádek dávají soubory Tormach PCNC 770 a PCNC 1100: Tormach zveřejňuje rozměr konce vřetena, ale ne úplný tvar hlavy. Je to řádek "not judged" (neposouzeno), neznamená, že kontrola prošla.

**Náprava.** Na stroji zkontrolujte bezpečnou vzdálenost mezi hlavou vřetena a vysokým upínáním obrobku. Pokud znáte tvar hlavy svého stroje, zadejte ve vlastní kopii souboru stroje těleso, které ji celou obsáhne, a odstraňte `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Význam.** Ověřovač Envelope zkontroloval přímé řezné pohyby svisle stojící stopkové frézy s plochým čelem nebo s rohovým rádiusem vůči tělesu modelu na zaříznutí (obloukové nebo nakloněné pohyby se pro jistotu hodnotí jako zaříznutí), ale materiál zbývající na polotovaru u těchto fréz neměřil. Měří ho u operace 3D Finish Waterline při zadané hloubce řezu (Stepdown); i tam se toto varování zobrazí, když má model více ploch, než kontrola vzorkuje, nebo plochu směřující dolů uvnitř úrovní. MCP `verify` to hlásí jako druh `rest_unjudged`.

**Náprava.** Protože se nezměřený materiál zbývající na polotovaru nikdy nepovažuje za nulový, toto varování blokuje postprocesing. Pro dokončování v operacích Envelope použijte kulový nástroj, nebo před postprocesingem zkontrolujte režim operace a druh nástroje.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Význam.** Operace 3D Finish Waterline se stopkovou frézou s plochým čelem nebo s rohovým rádiusem ponechává na polotovaru materiál, na který fréza nedosáhne: kdyby se ustavila tak, aby se tam dotýkala modelu, provedla by řez do sousední plochy. Obvyklou příčinou je vnitřní roh s menším rádiusem, než má nástroj. Uvedené číslo je největší zbylý přídavek, měřený z řezů této operace. MCP `verify` to hlásí jako druh `rest_unformed`.

**Náprava.** Toto varování blokuje postprocesing, i když by roh obrobila pozdější operace. Použijte nástroj, jehož rádius není větší než rádius rohu.

## Meze stroje

### `machine <name>: <n> limit problem(s): ...`

**Význam.** Program požaduje více, než kolik podle svých údajů dokáže nasazený stroj. Každý problém je pojmenován. Dva z nich uvidíte často:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (nebo `below`): otáčky vřetena jsou mimo rozsah stroje.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: pohyb přejíždí za konec osy.

**Příčiny.** Program je skutečně mimo rozsah stroje, nebo je chybné číslo v souboru stroje.

**Řešení.**
1. U otáček za minutu změňte otáčky vřetena dané operace (nebo nástroje).
2. U zdvihu osy přesuňte posunutí počátku nebo součást tak, aby pohyb zůstal v rozsahu zdvihu, nebo zvolte jiný stroj.
3. Pokud je číslo v souboru stroje chybné, opravte ho v editoru stroje podle příručky stroje.

## Polotovar, upnutí a upínací přípravky

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Význam.** Operace potřebuje pro výpočet polotovar a upnutí žádný nemá.

**Náprava.** Přejděte do Setup > Stock a definujte polotovar (viz [Upnutí](@/guide/set-up/setups.md)), potom znovu vygenerujte. Dialog svěráku říká totéž jinými slovy: svěrák svírá polotovar, ne importovaný model.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Význam.** Svěrák a polotovar se překrývají, takže svěrák nelze umístit.

**Náprava.** Odsuňte svěrák od polotovaru (nebo na stránce Stock opravte velikost či polohu polotovaru) a umístěte svěrák znovu.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Význam.** Operace 2D Pocket, 2D Adaptive nebo 2D Offset se zdrojem z polotovaru kolem materiálu ponechané součásti nemůže po uplatnění ovládacích prvků oblasti a přídavku nikam v pásu polotovaru umístit frézu. U obdélníkového pásu mezi polotovarem a součástí obsahuje hlášení `(minimum side width <w>)`; u zakřivených, konkávních nebo vícenásobně ostrůvkových pásů se tato šířka neuvádí. Všechny délky jsou v jednotkách dokumentu.

**Náprava.** Použijte menší nástroj, v Setup > Stock zvětšete přesah polotovaru, zmenšete přídavek, nebo místo toho proveďte řez po vnější straně součásti obrysovou operací **2D Contour**.

## Nástroje

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Význam.** Soustružnický nástroj nemá zadanou orientaci břitové destičky, takže CamCraft nemůže určit, který roh se odměřuje dotykem.

**Náprava.** Otevřete nástroj v editoru nástrojů a nastavte jeho soustružnickou orientaci na číslo 1 až 9, které odpovídá břitové destičce.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Význam.** Držák, který jste nakreslili, importovali nebo vybrali z knihovny, nebyl přijat. Následuje důvod. U držáku z knihovny to může být `a Ø<d> mm shank does not fit - the holder takes <sizes>` nebo `there is no holder '<name>' in the holder library`; u těla nástroje `the tool body reaches into the flutes`.

**Náprava.** Zvolte držák, do kterého lze upnout stopku nástroje, nebo opravte profil tak, aby začínal na konci stopky, a použijte ho znovu. Dokud není profil přijat, ponechává si nástroj svůj válcový držák.

## Program se nezapíše

### `cannot write <path>: <reason>`

**Význam.** NC program se nepodařilo uložit na zvolené místo. Postprocesing nic nevytvořil.

**Příčiny.** Složka neexistuje nebo je jen pro čtení, soubor je otevřen v jiném programu nebo je disk plný.

**Řešení.** Zavřete soubor v jiném programu, vyberte složku, do které můžete zapisovat, a spusťte postprocesing znovu.

### `<operation>: no post resolved for its setup`

**Význam.** Upnutí této operace nemá žádný postprocesor.

**Řešení.** Otevřete stránku Post daného upnutí a vyberte vestavěný postprocesor, nebo načtěte skript postprocesoru `.cps` pomocí **Load post (.cps)**.

## Import modelu

### `file is empty`

**Význam.** Vybraný soubor nemá žádný obsah.

**Řešení.** Znovu exportujte model ze svého CAD programu a importujte nový soubor.

### `corrupt STL: <reason>` (také `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Význam.** Soubor nebylo možné přečíst jako formát, který udává jeho přípona. Důvod za dvojtečkou říká, kde nastala chyba. Nic se neimportovalo.

**Příčiny.** Soubor zkrácený nezdařeným kopírováním nebo stahováním; soubor přejmenovaný na jinou příponu; export, který zapsal něco jiného než model.

**Řešení.** Znovu exportujte z CAD programu a zkontrolujte, že se soubor v něm otevře.

### `STEP model not meshed: <reason>`

**Význam.** Soubor STEP byl přečten, ale CamCraft nedokázal z jednoho tělesa vytvořit síť, která by zůstala v toleranci importu. Důvod uvádí název tělesa a co zastavilo vytváření sítě. Nic se neimportovalo: síť, která nedodržuje toleranci, se pro dráhu nástroje nikdy nepoužije.

**Příčiny.** Nejčastěji jde o omezení generátoru sítě, ne o chybu v souboru. Například `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` říká, že generátor sítě přestal zjemňovat plochu 0, když její trojúhelníky byly stále 0.27 mm od povrchu, a import vyžaduje 0.005 mm. Jiné důvody uvádějí těleso, které je pro danou toleranci příliš velké, nebo síť, která se neuzavře.

**Řešení.** U plochy nebo hrany, u které bylo hlášeno `capped`, znovu exportujte tento povrch nebo křivku v jednodušší podobě (například jako B-spline stupně 3), nebo importujte STL součásti. U ostatních důvodů znovu exportujte model, nebo importujte STL.

### Dělení křivky STEP odmítnuto

**Význam.** Hrana nebo tažená křivka je nespojitá, dává nekonečné nebo nečíselné body, nebo překračuje omezený rozpočet vyhodnocení. Hlášení uvádí hranu a skořepinu, nebo taženou plochu. CamCraft takový import zastaví, místo aby jejím dělením strávil neomezeně dlouhý čas.

**Řešení.** Opravte nebo znovu exportujte zdrojovou geometrii. Spojený uzel B-spline může být platný; skutečný skok nelze hrubou tolerancí učinit bezpečným.

Skořepina, která uvádí stejnou plochu více než jednou, se odmítne při čtení skořepiny, ještě než se z kterékoli plochy vytvoří síť. Hlášení uvádí danou plochu, například "face #53 is used twice". Opravte zdrojový model; nezvětšujte toleranci, abyste to obešli.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Význam.** Jde o upozornění, ne o odmítnutí. Plošný model (plát, ne uzavřené těleso) má dvě plochy, jejichž otevřené hrany vedou vedle sebe, ale nejsou spojeny: trhlinu uvnitř plátu. Upozornění uvádí každou dvojici ploch jednou (prvních osm, potom "and N more") a největší mezeru. Plát se importuje jako dříve. U velmi velkého plátu se místo toho zobrazí "the free edges of the sheet were not checked for gaps between its faces".

**Řešení.** Pokud trhlina ovlivňuje dráhu nástroje, sešijte nebo spojte tyto plochy v CAD programu a importujte soubor znovu.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Význam.** Z tělesa nebylo možné vytvořit uzavřenou síť a CamCraft nedokázal určit, které plochy zůstávají otevřené. Raději import odmítne, než aby vydal model s otvorem, na který žádné hlášení neukazuje.

**Řešení.** Opravte nebo znovu exportujte těleso v CAD programu.

### Import STEP odmítnut kvůli vrcholu mimo jeho hrany

**Význam.** Po opravě geometrie má těleso stále mezeru mezi koncovými body větší, než je limit importu. Limit je 0.001 mm, když soubor neuvádí žádnou toleranci; soubor, který ji uvádí, dostane tuto toleranci, v rozmezí 0.001 až 0.01 mm. Hlášení o odmítnutí uvádí použitý limit, velikost mezery a souřadnice vrcholu s největší mezerou v milimetrech, například `vertex (40.000000, 40.000000, 60.500000) mm`, abyste ho mohli najít v CAD programu.

**Řešení.** Opravte nebo znovu exportujte model v místě tohoto vrcholu.

Některé soubory se čtou s menšími potížemi než dříve. Těleso se už neodmítne, když jádro ukončí vytvořenou křivku na ploše o zaokrouhlovací chybu před její hranou (eliptická hrana z Fusion na rádiusu rohu). Ze souboru, jehož zakřivené hrany neleží na svých plochách a který uvádí toleranci, lze síť vytvořit ještě jednou s hrubší tolerancí, než byla požadována, a to jen do té míry, do jaké to dovolují mezery na jeho hranách. Takový model má sníženou věrnost a kontroly s ním tak zacházejí; soubor, ze kterého nelze vytvořit síť ani potom, se odmítne a hlášení uvede požadovanou toleranci. Zrušení čtení STEP nyní zastaví i vytváření křivek u plochy s mnoha hranami.

### model '<model>' byl `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Význam.** Model se načetl k prohlížení, ale uzavřené skořepině STEP po vytvoření sítě chybí stěny. Stránka modelu a stav importu uvádějí daný otvor. Každá operace na tomto modelu se při postprocesingu odmítne, protože žádné kontrole zaříznutí vůči němu nelze důvěřovat.

**Řešení.** Znovu exportujte model nebo importujte bezvadný STL. Vyšší rozpočet faset řeší hrubé povrchy, ne tyto chybějící stěny. Importy těles nástrojů a upínacích přípravků takové skořepiny stále odmítají, místo aby je načetly neúplné.

### `unsupported file type: <ext>`

**Význam.** CamCraft čte soubory STEP, STL a OBJ; tato přípona k žádnému z nich nepatří.

**Řešení.** Exportujte model jako STEP (nejlepší volba, zachovává přesné povrchy), STL nebo OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Význam.** Soubory IGES (`.iges`, `.igs`) a nativní soubory CAD (například `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) se odmítají hlášením, které jejich příponu jmenuje: CamCraft pro ně nemá čtečku. Desktopová aplikace má v **Settings > Tools and import** řádek **cadmpeg program** pro převodník z nativních souborů do STEP, ale zatím se přes něj nepřevádí žádný nativní formát. V sestavení pro prohlížeč se tytéž soubory odmítnou ještě před zahájením importu.

**Řešení.** Znovu exportujte model ze svého CAD programu jako STEP.

### `model exceeds the import limit`

**Význam.** Model má více faset, než kolik smí import obsahovat.

**Řešení.** Exportujte hrubší síť nebo soubor STEP (při importu se teseluje v rámci rozpočtu).

### `imported mesh contains non-finite coordinates`

**Význam.** Soubor obsahuje souřadnici, která není číslo, takže modelu nelze důvěřovat.

**Řešení.** Opravte nebo znovu exportujte model v CAD programu.

### `the STEP file states no length unit`

**Význam.** Soubor STEP nemá ve svých kontextech jednotek žádnou jednotku délky. CamCraft nečte model v odhadnuté jednotce, protože při chybném odhadu by byla součást 25.4krát větší nebo menší.

**Řešení.** V desktopové aplikaci zvolte jednotku v dotazu **Length unit**, který import zobrazí. Skript nebo klient MCP importuje soubor znovu s `units` nastaveným na `"mm"` nebo `"in"`. U držáku nástroje nebo upínacího přípravku exportujte soubor znovu s uvedenou jednotkou. CamCraft si odpověď neukládá: při dalším importu souboru, včetně importu, který následuje po změně propojeného souboru, se zeptá znovu.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Význam.** Soubor STEP uvádí více než jednu jednotku délky a ty se neshodují. CamCraft ho raději odmítne, než aby měřítko vaší součásti hádal.

**Řešení.** Znovu exportujte soubor STEP s jedinou jednotkou délky. Soubor v palcích, který se načte 25.4krát menší nebo větší, byl exportován bez uvedené jednotky: zkontrolujte velikost na stránce modelu a znovu ho exportujte v milimetrech.

### Síť pro obrábění je odmítnuta nebo vytvářena znovu

Síť pro obrábění je povrch, který čtou kontroly zaříznutí. Pokud její naměřená odchylka od modelu překročí požadovanou toleranci, CamCraft ji jednou zkusí vytvořit znovu s poloviční tětivou, přičemž zachová všechny přejímací kontroly, a jemnější tětivu zaznamená v hlášení o síti. Odchylka na spline a rotačních plochách se měří kolmým průmětem a tato mez platí pro povrch mezi vzorkovacími body, nejen pro samotné vzorkovací body. Síť, jejíž mez stále překračuje toleranci, se odmítne a hlášení ji jmenuje. Znovu exportujte model s jednoduššími plochami, nebo přijměte volnější toleranci, jen pokud to součást dovoluje.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Význam.** Model STEP byl teselován hruběji než s obvyklým limitem, aby se vešel do rozpočtu faset, a stránka modelu to uvádí.

**Řešení.** Pokud potřebujete přísnější kontroly, zvyšte **STEP facet budget** na stránce modelu a importujte znovu. Tam, kde plocha dosáhla limitu vyhodnocení při zjemňování nebo kde zakřivenou plochu nebylo možné změřit, větší rozpočet nepomůže: exportujte model znovu, nebo importujte STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Význam.** Bezpečnostní kontroly operace potřebují jemnější model, než je ten importovaný, takže postprocesing se zablokuje, místo aby prošel bez posouzení. Příbuzné hlášení končí `imported too coarsely to verify; re-import with a larger STEP facet budget`. Dvě další hlášení uvádějí svou příčinu: `imported too coarsely to verify because a face hit the refinement evaluation cap` a `imported too coarsely to verify because a curved face could not be measured`. Příčina se uchovává s modelem při úpravách, vrácení zpět i v souboru projektu.

**Řešení.** Udělejte, co říká hlášení. U obecného znění hlášení importujte model znovu s větším **STEP facet budget** a potom znovu vygenerujte operaci. Při dosažení limitu vyhodnocení nebo u nezměřené zakřivené plochy větší rozpočet nepomůže: exportujte model znovu ze svého CAD programu, nebo importujte STL, a potom znovu vygenerujte operaci.

## Soustružení

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Význam.** Operace soustružení dostala nástroj, který není soustružnickou destičkou. Stejné znění začíná u operací Profile Rough, Profile Finish, Chamfering, Taper Turning a Multi-Pass Turning.

**Náprava.** Na kartě Geometry dané operace vyberte břitovou destičku pro soustružení.

### `the part's axis of revolution is not the lathe spindle: ...`

**Význam.** Dílec je nakloněný nebo leží mimo osu vřetena, takže při soustružení podle vygenerovaného programu by řez vytvořil kužel nebo výstředný tvar. Hlášení uvádí náklon a ofset.

**Náprava.** Srovnejte osu dílce s globální osou Z a přesuňte posunutí počátku na vřeteno, jak uvádí hlášení, a poté dráhy znovu vygenerujte.

### `a Plasma Profile operation cannot be posted through a lathe post` (také dotyková sonda)

**Význam.** Soustružnický postprocesor otáčí obrobkem otáčkami nástroje; operace, která není soustružením, by se zapsala chybně. Hlášení začínající `a <kind> operation would be posted on the work spindle` znamená stejné odmítnutí u operace frézování.

**Náprava.** Vygenerujte program postprocesorem pro stroj, kterému operace patří, proveďte řez poháněným nástrojem s osou C, pokud to stroj umožňuje, nebo operaci potlačte.

## Plazma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Význam.** Nástrojem operace není hořák.

**Náprava.** Vyberte nástroj typu hořák; jeho průměr je šířka řezné spáry.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Význam.** Plazmová operace nemá žádnou dráhu nástroje, takže kontroly pořadí řezů a řezné spáry neměly co posoudit.

**Náprava.** Vyberte operaci, klikněte na **Generate** a poté znovu spusťte postprocesor.

### `the 3D stock sim does not run for plasma`

**Význam.** Nejde o chybu: protokol uvádí, že hořák se posuzuje podle pravidel pro plazmu (pořadí řezů, křížení řezných spár a podobně), a ne 3D simulací polotovaru.

**Náprava.** Žádná; pokud pravidla pro plazmu program odmítnou, postprocesor problém pojmenuje.

## Nahlášení problému nebo žádost o funkci

Otevřete **Report an issue** na stavovém pruhu vedle **Debug info**. Zadejte krátký název a poté zvolte **Report a bug** nebo **Request a feature**. CamCraft otevře ve vašem prohlížeči předvyplněný požadavek (issue) na GitHubu. Název, diagnostické informace a štítek chyby nebo vylepšení jsou již vyplněny. Doplňte, co se stalo a jakými kroky to lze zopakovat, a poté požadavek na GitHubu odešlete. Otevřením prohlížeče se za vás neodešle.

Stejné tlačítko si vyžádá snímek obrazovky celého okna aplikace a zkopíruje jej do schránky. Vložte obrázek do popisu požadavku na GitHubu. Stavový řádek potvrdí zkopírování nebo oznámí, že žádný snímek obrazovky nedorazil. Nejprve zkontrolujte otevřené požadavky, abyste nevytvořili duplicitu. Pokud CamCraft nedokáže obrázek okna načíst zpět, stavový řádek to oznámí a nezůstane u hlášení o kopírování. Úplná textová zpráva zůstane zachována.

## Nastavení připojení AI Chat

Otevřete **AI Chat** z nabídky **View > Panels**. Zvolte **Provider** a **Model**. Desktopová sestavení podporují Anthropic, OpenAI (modely ChatGPT), Gemini a Ollama. Všechny lokální předvolby panelu používají Ollama. Panel nemá pole pro koncový bod. Pro jiná běhová prostředí a externí agenty viz [příručku k AI](../../automate/ai/). Cloudové klíče se berou nejprve z `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` nebo `GEMINI_API_KEY` a poté z klíčenky operačního systému. Tlačítkem **Set API key...** v panelu uložíte klíč do klíčenky operačního systému; klíče se neukládají do projektu ani do předvoleb.

Volba **Offline only** (v **Settings > AI**) se pamatuje mezi spuštěními a povoluje pouze koncové body zpětné smyčky (loopback) na tomto počítači. Chcete-li používat cloudového poskytovatele, vypněte ji. Nelokální koncový bod s nešifrovaným HTTP je odmítnut. Toto je jen stručná informace o připojení; úplný postup nastavení najdete v [příručce k AI](../../automate/ai/).

## Zatím nepopsáno

Odmítnutí u drátového a hloubicího elektroerozivního obrábění (EDM) na této stránce zatím nejsou. Pokud narazíte na hlášení, které zde není uvedeno, [nahlaste jej](https://github.com/NeoTech/Camcraft/issues) spolu s jeho textem a pokud možno i se souborem projektu.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
