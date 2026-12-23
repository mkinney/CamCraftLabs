+++
title = "API postprocesoru"
description = "Manifest .cps, hooky, záznamy, pomocné funkce a postup ladění."
weight = 8
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Postprocesor CamCraft je obyčejný soubor JavaScriptu s příponou `.cps`. Jádro ho jednou vyhodnotí a potom volá jeho hooky pro každý vstupní záznam. Nejsou v něm žádné importy, volání souborového systému ani připojení k řídicímu systému. Tuto referenci použijte ke zkoumání postprocesoru načteného přes **Load post (.cps)**.

Tato stránka popisuje vlastní formát CamCraft. Jejími zdroji jsou `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` a `crates/post/src/post/`. Aktuální chování určuje kód.

## Manifest

Hodnoty manifestu nastavte na nejvyšší úrovni, před hooky. Logické příznaky schopností musí mít hodnotu `true`. Příznak nastavte až poté, co postprocesor toto chování implementuje a otestuje. Deklarace neimplementuje podporu v řídicím systému.

| Vlastnost | Hodnota a účel |
|---|---|
| `description` | Název postprocesoru čitelný pro člověka, používá se také v hlášeních o odmítnutí. |
| `vendor` | Text o autorovi nebo dodavateli. Nové postprocesory projektu používají `"Camcraft"`. |
| `legal` | Text s právními informacemi nebo informacemi o původu. |
| `certificationLevel` | Popisná metadata o kompatibilitě; necertifikují bezpečnost stroje. |
| `minimumRevision` | Popisná metadata o revizi; nevybírají sémantiku jádra. |
| `extension` | Přípona výstupu, například `"nc"`, pro názvy souborů generované aplikací. Samostatné CLI používá svou výslovně zadanou výstupní cestu. |
| `setCodePage` | Přiřazení metadat o kompatibilitě, které používají existující postprocesory; nenastavuje kodér výstupu. |
| `capabilities` | Číselná maska: 1 pro frézování, 2 pro soustružení. Aplikace podle ní posuzuje, které vřeteno postprocesor pohání. |
| `serves` | Řetězec nebo pole s druhem stroje: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Vestavěné postprocesory mají také identitu v registru. |
| `programUnits` | Podporované jednotky programu, obvykle `"mm inch"` nebo `"mm"`. Požadavek na palce vyžaduje `inch`. |
| `endUnits` | Slova jednotek, například `"G20 G21"` nebo `"G700 G710"`; `"note"` místo nich podporuje poznámku. Vyžaduje se pro volbu EndUnits. |
| `coolantModes` | Čte `Coolant` a zapisuje vybraný kód stroje pro chladicí kapalinu. Bez této vlastnosti se požadavky na jiné než zaplavovací chlazení odmítnou. |
| `afterModes` | Implementuje `AfterOperation` včetně vyžádaných zastavení nebo přejezdů do výchozí polohy a zastavení při změně upnutí. |
| `liveTooling` | Implementuje radiální obrábění poháněným nástrojem s úhly C vřetena. |
| `partInSpindle` | Na frézce zapisuje sekci se součástí ve vřetenu: `G43 H` polotovaru, posunutí počátku stanice na stole a `M3` nebo `M4`, žádnou výměnu nástroje a X jako poloměr. |
| `axisInversion` | Implementuje zrcadlený proud X/Y z jádra včetně změn oblouků a korekce. Vyžaduje se také pro překlopení souřadného systému obrobku. |
| `probeAxisInversion` | Implementuje ověřené snímání sondou na zrcadlených osách stroje. |
| `threadHands` | Čte `SpindleDirection` a zapisuje směr otáčení vřetena potřebný pro daný smysl závitu. |
| `workOffsetIndex` | Dostává `WorkOffset` jako číslo počítané od 1. Bez této vlastnosti přicházejí ofsety 1–6 jako `G54`–`G59`. |
| `workOffsetMax` | Nejvyšší podporované číslo ofsetu; výchozí hodnota je 6. Platná deklarace je celé číslo od 1 do 1000. |
| `failOnWarning` | `true` odmítne celý program, pokud jádro nebo skript ohlásí varování. |
| `continuousThreading` | Implementuje zanoření s lámáním třísky jako jeden synchronizovaný řetězec. Příručka řídicího systému musí uvádět, že synchronizace je podporována napříč po sobě jdoucími bloky. |
| `taperThreading` | Čte `TaperThread` a hodnotu `Taper` závitu (změnu průměru na délku podél závitu) a zapisuje kuželový závit pomocí slov řídicího systému pro kužel (průchody `G32 X Z F` nebo slovo `R` cyklu `G76` v postprocesoru pro soustruhy Fanuc). Bez této vlastnosti se kuželový závit odmítne; nikdy se nevygeneruje jako válcový. |
| `rotariesBeforeTraverse` | `true` říká, že skript natočí rotační osy do polohy každé sekce v bezpečné výšce Z před prvním přejezdem v X/Y. Kontrola prvního přejezdu pak posuzuje obrobek ve vlastní poloze dané operace. Bez této deklarace kontrola posuzuje všechny polohy, které může zanechat předchozí program. Vlastní skript uživatele, který ji deklaruje, dostane poznámku u dráhy. |
| `uprightReturn` | `true` říká, že skript na začátku každé sekce, která následuje po nakloněné sekci, provede před prvním přejezdem v X/Y odskok do bezpečné výšky a natočí rotační osy na nulu. Bez této deklarace jádro odmítne sekci, která začíná bez uvedeného úhlu po sekci, jež zanechala některou rotační osu mimo nulu, a v hlášení ji jmenuje. |
| `uprightReturnModel` | Název modelu stroje, pro který platí `uprightReturn`, u skriptu, který zapisuje rotační osu jen na jednom modelu stroje, například `"FluidNC 4-axis"`. Na každém jiném stroji jádro čte skript jako skript, který `uprightReturn` nedeklaruje. Bez této vlastnosti platí deklarace na všech strojích. |
| `traverseAtAxisTop` | `true` říká, že skript v každé sekci provede odskok v ose nástroje na horní mez jejího pojezdu, zastaví, aby obsluha zkontrolovala výšku špičky a dráhu v X/Y, provede v této horní poloze první přejezd v X/Y a potom sjede na naprogramovaný start ve sloupci nad počátečním bodem. Při spuštění postprocesoru pak kontrola prvního přejezdu porovnává výšku bezpečné vzdálenosti s horní plochou polotovaru a jen s upínacími přípravky v tomto sloupci. Bez této deklarace kontrola porovnává výšku bezpečné vzdálenosti s každým upínacím přípravkem daného upnutí. Tato deklarace se uznává jen u dodávaného postprocesoru: vlastní skript uživatele se čte bez ní. Nastavuje ji postprocesor Heidenhain Klartext. |
| `manualToolChange` | Seznam režimů ruční výměny nástroje, pro které skript zapisuje zastavení, aby obsluha mohla zkontrolovat každou výměnu nástroje, například `["manual-retract-top"]`. Jde o režimy z položky `tooling.tool_change` daného stroje: `manual` a `manual-retract-top`. Pokud stroj uvádí ruční režim, který skript v seznamu nemá, jádro ho odmítne ještě před spuštěním jakéhokoli hooku a v hlášení jmenuje režim, postprocesor a stroj. Skript, který režim v seznamu uvádí, může také odmítnout každý stroj, na kterém nebyla ověřena jeho zastavovací sekvence, protože odskok a zastavení závisejí na parametrech stroje. |
| `trunnionInverseKinematics` | `true` říká, že skript zpracovává simultánní 5osou sekci na stroji AC typu stůl–stůl bez RTCP (`controller.rtcp: false`). Jádro přepočítá každý blok do strojních os `X Y Z A C` (B je 0) a každému bloku s pracovním posuvem předá jeho posuvovou rychlost v inverzním čase jako `InverseTimeFeed` (min^-1, pro G93; null u rychloposuvu a u prvního polohovacího bloku). `FeedRate` zůstává v mm/min. Jádro odmítne a v hlášení jmenuje oblouk, pevný cyklus, korekci nástroje, záznam snímání sondou, řezání závitu, hořáku nebo paprsku, neúplnou geometrii kolébky a vypočtenou polohu mimo uvedený lineární pojezd. Bez této deklarace dostává skript proud záznamů beze změny. |
| `trunnionDatum` | `true` říká, že skript čte uložení kolébky pro dané upnutí (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, každý jako `X Y Z` v mm) a zapisuje každý blok sekce od této základny obrobku. Chybějící PARAM si ponechá výchozí hodnotu: `A.pivot` ze souboru stroje, nulový ofset součásti, základnu ve středu talíře C. Bez této deklarace jádro odmítne sekci, která uvádí některou z těchto tří hodnot, a v hlášení ji jmenuje. Výjimkou je simultánní sekce, kterou zpracovává průchod `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (výchozí) nebo `"crlf"`: konec každého řádku programu. Jádro tuto hodnotu čte po `onClose`, takže ji `onOpen` může nastavit podle deklarované volby. Jiné hodnoty se odmítnou a hlášení je jmenuje. |
| `linearizeArcs` | `true` zapisuje každý záznam oblouku jako přímé tětivy prostřednictvím `onLinear`, pro řídicí systém bez G2/G3. Výška oblouku nad tětivou je `chordTolerance` (mm, 0.01, pokud není uvedena). Jádro obě hodnoty čte po `onOpen`; hodnota `chordTolerance`, která není kladné číslo, se odmítne a hlášení ji jmenuje. |
| `explains` | `"paren"` nebo `"semi"`. Postprocesor musí ke svým blokům připojit `explain(...)`. |
| `commentMax` | Maximální délka vysvětlujícího komentáře včetně oddělovačů; výchozí hodnota je 60. Když je zapnuta volba Explain, musí to být celé číslo od 8 do 255. |
| `explainWords` | Volitelné významy pro dialekt: text, `""` pro vynechání významu nebo `{said: "...", takes: "S"}` pro zahrnutí slova s hodnotou. |
| `explainTool` | `"station-offset"` pro nástrojová slova soustruhu, jako je T0101; jinak použijte sdílenou interpretaci nástroje. |
| `declaredOptions` | Typované volby, které zobrazuje hostitelská aplikace a které lze zadat přes CLI, MCP a skripty. Viz níže. |
| `wireEdm` | Implementuje sekce řezání drátem včetně jejich EDM podmínek. |
| `floatingTapping` | Implementuje výslovně vyžádané závitování s plovoucím držákem. Nemění tuhé závitování na závitování s plovoucím držákem. |
| `tapChipBreak` | Zapisuje přerušované kroky závitování s lámáním třísky (závitovací cyklus s `Q` větším než nula) v cyklu, který udržuje vřeteno a posuvovou rychlost synchronizované, nebo je odmítne a v hlášení jmenuje. Bez této vlastnosti se závitování s lámáním třísky odmítne. Nastavuje ji pouze postprocesor Fanuc: `Q` v bloku `G84` po `M29 S`, se zapnutou volbou **Rigid tap M29 before G84**. |
| `fineBoring` | Implementuje cyklus jemného vyvrtávání s jeho naměřeným bočním odsunutím. |
| `millSpindleReverse` | Implementuje M04 pro levořezný nástroj pro frézování. |
| `leftHandTapping` | Čte `TapHand left` a zapisuje cyklus levého závitování (G74 při M04 v postprocesoru Haas). Bez této vlastnosti se levé závitování odmítne. |
| `wcsRotation` | Implementuje natočení souřadného systému obrobku na straně řídicího systému. Stroj musí také uvádět podporu natočení souřadnic. |
| `toolChangeMacros` | Volitelné NC řetězce `{before: "...", after: "..."}` kolem první výměny nástroje a každého odlišného čísla nástroje. Opakovaná čísla nástrojů přesto volají hook. |

Definujte `workOffsetName(n)`, chcete-li v UI zobrazit název, který řídicí systém používá pro ofset s indexem `n`. Je to pomocná funkce pro zobrazení, ne hook pohybu. Upnutí s obrobkem ve vřetenu postuje každou sekci v posunutí počátku stanice na stole, na které je její nástroj, ne na pozici posunutí počátku nastavené v upnutí. Odmítnutí natočeného posunutí počátku uvádí slovo této stanice. NC simulace postupuje stejně u aktivního upnutí s obrobkem ve vřetenu: program, který uvádí slovo stanice, je odmítnut s hlášením, které jej jmenuje (slovo, nástroj na stole a upnutí; počátek zadaný volajícím toto odmítnutí neruší), a slovo, které neuvádí žádná používaná stanice, je odmítnuto jako neshoda s hlášením, které jmenuje slova stanic. Postprocesor umístí takovou sekci na meridián XZ a stanici `+X` zrcadlí, což souřadný rámec simulace nedokáže invertovat. Postovaný G-kód se nemění. Natočené posunutí počátku v upnutí s obrobkem ve vřetenu je odmítnuto s uvedením důvodu: sekce stanice na stole je poloha obrobku viděná z nástroje na stole a nenese žádnou rotaci souřadného systému obrobku. NC simulace odmítá i natočený souřadný systém obrobku, protože mapuje pouze pravoúhle orientovaný souřadný systém obrobku (počátek a znaménko osy, bez rotace).

Nedeklarované `serves` nepřipouští plazmové ani EDM práce. U ostatních strojů aplikace také kontroluje, zda postprocesor používá dialekt pro frézování, nebo pro soustružení.

Každá položka `declaredOptions` má `type` a odpovídající `default`. Typy jsou `boolean`, `integer`, `number`, `string` a `enum`. Volitelná pole jsou `title`, `description`, `group`, `min` a `max`. Výčtový typ vyžaduje neprázdné `choices`: řetězce nebo objekty `{id, title}`. Například: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprocesor čte výslednou hodnotu jako `postOptions.pauses`. Názvy voleb hostitele, mezi nimi `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` a `BetweenSetups`, jsou vyhrazené.

## Pořadí a argumenty hooků

Inicializace načte skript, ověří volby a podporované transformace souřadnic a poté zveřejní `machine`, `program`, `programTools` a `postOptions`. Jednou zavolá `onOpen()`. Záznamy se pak zpracují v pořadí proudu. Tabulka popisuje události, nejde o požadavek volat každý řádek. `onClose()` se spustí jednou po posledním záznamu.

| Událost | Hooky a argumenty |
|---|---|
| Začátek programu | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Parametr `SpindleSpeed` pak zavolá `onSpindleSpeed()` bez argumentů. |
| `TOOL` | `onToolChange(number, name)`, uvnitř případných maker pro výměnu nástroje. |
| Hranice sekcí | `onSection()` a `onSectionEnd()`. Popisek není argumentem. |
| Pohyb | Nejprve `onCommand(name)`: `Rapid`, `Linear` nebo `Circular`; poté `onRapid()`, `onLinear()` nebo `onCircular()`. Zanoření použije `onPlunge()`, je-li definováno, jinak `onLinear()`. |
| Cyklus | `onCommand("Drilling")`, poté `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` při kladné prodlevě a `onCycleEnd()`. |
| Varování | `onComment(text)`. Zůstává započítaným varováním, i když hook nic nezapíše. |
| Korekce | `onRadiusCompensation(side)`, kde strana je `left`, `right` nebo `off`. |
| Hranice závitového cyklu | `onThreadCycle()` a `onThreadCycleEnd()`. Explicitní pohybové průchody stále následují; postprocesor s nativním cyklem musí tyto průchody sám odfiltrovat. |
| Manipulace s obrobkem | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Požadavek na měření | `onProbe()`. Je to něco jiného než pohyb při snímání sondou. |
| Pohyb a výsledek snímání sondou | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Hlavička plazmy a hořák | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Značka | `onMark()`: jedna značka v bodě, kde skončil poslední záznam pohybu, pod hlavičkou `PLASMA`, která uvádí `MARK<ms>`. `properties.MarkDwell` je čas v sekundách. `properties.MarkHead` je `torch`, nebo `marker`; pro `marker` udává `machine.markingHead` hodnoty `dx`, `dy` (mm), `on` a `off`, nebo je `null`, když soubor stroje neuvádí žádnou značkovací hlavu. Jádro odmítne `MARK`, když skript nemá `onMark`, když žádná hlavička neuvádí prodlevu nebo když je hořák zapálený. |
| Zámek THC plazmy | `onThcOff()` spustí zámek řízení výšky před jeho prvním pohybem. `onThcOn()` ukončí zámek po jeho posledním pohybu. Oba hooky nemají žádné argumenty. |
| Prodleva plazmového hořáku | `onTorchDwell(seconds)`: zapálený hořák stojí po dobu `seconds` (0.001 až 60) v bodě, kde skončil poslední záznam pohybu - jde o prodlevu podle pravidla pro rohy v ostrém rohu. Jádro odmítne `DWELL`, když skript nemá `onTorchDwell` nebo když není zapálený žádný hořák. |
| Pojmenovaný signál plazmy | `onSignalOn()` spustí signál před jeho prvním pohybem. `onSignalOff()` jej ukončí po jeho posledním pohybu. Oba hooky nemají žádné argumenty; název je v `properties.Signal`. |
| Paprsek vodního paprsku | `onJetOn()` a `onJetOff()`: paprsek se otevře před následujícím záznamem pohybu a zavře se po předchozím, pod hlavičkou `WATERJET` dané sekce. |
| Konec programu | `onClose()` |

Daný pohyb nebo cyklus odfiltruje pouze doslovná hodnota `false` vrácená z `onCommand`. Jádro odfiltrované záznamy počítá a zobrazuje je v trasování. Odfiltrovaný pohyb neposune polohu v jádru: následující záznam začíná v posledním bodě, který program zapsal. Po odfiltrovaném cyklu přesto začíná další řetězec u díry (X, Y, R). Program s odfiltrovaným záznamem je neúplný. Aplikace jej odmítne a nezapíše žádný soubor; hlášení o odmítnutí uvádí počet a každé `message()` postprocesoru. Nástroj `post` jej také odmítne, pokud nezadáte `--allow-swallowed`. Hooky životního cyklu, včetně událostí snímání sondou a hořáku, obcházejí `onCommand`. Většina hooků může chybět, ale jádro odmítne chybějící hooky pro korekci, chráněné snímání sondou nebo ovládání hořáku, když se takové záznamy vyskytnou. Zámky THC a pojmenované signály vyžadují oba hooky své dvojice a zapálený hořák. Ostatní nepodporované chování musí volat `message()` s jasně uvedenou příčinou.

## Vstupní záznamy

Proud `.cnc` začíná řetězcem `; HSMW-CNC v1`. Bez této hlavičky parser přijímá starší formát `.cl`. Geometrie používá celočíselné mikrometry; posuvové rychlosti používají mm/min násobené 1000; slova rotačních os používají milistupně. Hooky dostávají milimetry, mm/min, stupně a sekundy. Parser převede starší značky cyklů do pořadí programu dříve, než záznamům přiřadí indexy pro trasování.

| Záznam | Obsah |
|---|---|
| `PARAM name value` | Pojmenovaná hodnota; řetězce mohou obsahovat mezery. Reálné hodnoty se v zapisovači zapisují na šest desetinných míst. |
| `WARN text` | Varování z ověření, započítané a předané do `onComment`. |
| `TOOL number name` | Číslo nástroje v knihovně (číslované od 1) a jeho název. |
| `SECTION label` / `ENDSECTION` | Hranice operací. |
| `Rapid X i Y i Z i` | Absolutní koncový bod rychloposuvu. |
| `Feed X i Y i Z i F i` | Absolutní koncový bod pracovního pohybu a posuvová rychlost. |
| `Plunge X i Y i Z i F i` | Absolutní koncový bod zanoření a posuvová rychlost. |
| `Arc CW` nebo `Arc CCW`, následované XYZ/F a dvěma slovy středu | `I J` vybírá XY, `I K` vybírá XZ, `J K` vybírá YZ. Středy jsou absolutní, navzdory názvu vlastnosti `IJKIncrement`. |
| Přípona pohybu `A i B i C i` | Přikázané úhly nástroje. Určují polohu špičky; neznamenají korekci na střed otáčení. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Pevný cyklus. R je výška odskoku, ENTRY výška nájezdu, Q hloubka přerušovaného záběru, P prodleva v milisekundách, AT kotevní bod řetězce. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Zapne nebo zruší korekci při následujícím pohybu. Bez WEAR je následující dráha obrysem obrobku; s WEAR je to dráha středu frézy. |
| `THREAD …` / `THREAD END` | Popis nativního cyklu řezání závitu okolo explicitních průchodů. Povinná slova jsou uvedena níže. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Manipulace s obrobkem; stanice pro předání jsou číslovány od 1. |
| `PROBE i` | Požadavek na toleranci měření. |
| `GUARD x y z F feed` | Chráněné polohování dotykové sondy se zastavením při dotyku. |
| `TOUCH x y z EXPECT x y z F feed M index` | Cíl dotykové sondy, očekávaný bod sepnutí, posuvová rychlost a index měření. Pokud se neměří, použijte `-`. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Přírůstkové odjetí od bodu sepnutí dotykové sondy, očekávaný koncový bod a posuvová rychlost. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Výsledek dotykové sondy: nastavit ofset n (0–5), nebo pouze potvrdit. Skupiny AXIS opakujte pro měřené osy. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Šířka řezné spáry sekce, výšky, prodleva, korekce a režim posuvové rychlosti. Neuvedené výšky a prodlevu určuje automatika řídicí jednotky. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, volitelně `PARENTid SMALLfactor` | Začne obrys; SMALL je koeficient posuvové rychlosti násobený 1000. |
| `TORCH OFF Cid` | Ukončí tentýž obrys. Dokud je hořák zapálený, není povolen žádný rychloposuv. |
| `MARK` | Jedna značka (důlek) na konci předchozího záznamu pohybu. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Zámek výšky plazmového hořáku a pojmenované signály. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Hlavička sekce vodního paprsku, před jejím `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Otevře nebo zavře paprsek pro jeden obrys. |
| `START X i Y i Z i` / `END` | Starší značky polohy, zpracované bez hooku. |

Typy cyklů jsou `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` a `FINEBORE`. Parser přijímá také spojená nebo oddělená klíčovaná slova, například `X1000`, `X 1000`, `X:1000` nebo `X=1000`. Záznamy závitu vyžadují `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; volitelné příznaky jsou `ALT 1`, `REP 1`, `DIP 1` a `AIR 1` (přísuv cyklu rychloposuvem probíhá ve volném prostoru mimo materiál). LEAD je desetinná hodnota v milimetrech; ANGLE je ve stupních. Ostatní geometrická slova jsou v mikrometrech. HAND je `right`, nebo `left`.

## Vlastnosti dostupné hookům

`properties` (také `W`) obsahuje nahromaděné parametry a hodnoty aktuálního záznamu. Volitelné hodnoty před použitím otestujte. Chybějící slova rotačních os nejsou přítomna, nejsou tedy nulová. Pro výstup v posunutí počátku odečtěte `OriginX/Y/Z` od absolutních poloh. Od přírůstků počátek neodečítejte. Jádro před hooky použije deklarované transformace souřadného systému obrobku a os stroje.

| Vlastnosti | Význam |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Bod před záznamem a jeho koncový bod, v mm. U cyklu znamená XYZ střed v XY a dno v Z. |
| `A`, `B`, `C` | Volitelné přikázané úhly ve stupních. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objekt absolutního středu `{I,J}`, `{I,K}` nebo `{J,K}`; rovina `XY`, `XZ`, `YZ`; směr `CW` nebo `CCW`. |
| `FeedRate` | Posuvová rychlost v mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identita a geometrie nástroje. Rádius rohu je zahrnut pouze tehdy, je-li kladný. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | Otáčky za minutu; volitelné požadavky `reverse` na vřeteno; volitelná práce poháněného nástroje `radial`. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Index ofsetu nebo starší G-slovo a počátek upnutí v mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Meze polotovaru a poloměr opisované kružnice při soustružení v mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Překlopená písmena X/Y; natočení souřadného systému obrobku ve stupních; režim rotace `bake` nebo `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Požadavek na chladicí kapalinu, akce na konci sekce a název následujícího upnutí při změně upnutí. Neuvedená chladicí kapalina znamená zaplavování; neuvedená akce znamená pokračovat. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Výšky sekce v mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identita a komentáře; orientace soustružnického nástroje 1–9 také definuje řídicí bod špičky pro příslušné sekce soustružení. |
| `command` | Název události pohybu nebo životního cyklu. |
| `Advance`; `From`, `To`; `Tolerance` | Posun při zakládání v mm, stanice pro předání, tolerance měření v mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Strana, poloměr v mm a `control` nebo `wear`. |
| `CycleType`, `TappingMode` | Záměr cyklu; FLOATINGTAP se změní na `TAP` s `floating`, zatímco TAP používá `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Výšky odskoku a nájezdu cyklu, hloubka přerušovaného záběru v mm, prodleva v sekundách, posuvová rychlost; posuvová rychlost staršího cyklu může být null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Posuvová rychlost rozvinutého řetězce a nejnižší Z; boční posun při jemném vyvrtávání. Tyto hodnoty mohou být null, pokud nejsou k dispozici. |
| `LinearMovementIncludeOpts` | `{L:[1]}` pro zanoření. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Koncový bod a rozměry závitového cyklu. Úhly jsou ve stupních, délky v mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Logické hodnoty závitového cyklu. ChipBreakDips může uvést také předchozí PARAM. |
| `SetWorkOffset` | Cíl výsledku dotykové sondy: **číslováno od 0**, 0–5 pro G54–G59; -1 nenastaví nic. Tím se liší od WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Jmenovitý bod sepnutí při doteku dotykové sondy v mm, posuvová rychlost snímání v mm/min a index měření (-1, pokud žádný není). Ochrana dotykové sondy také používá Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Přírůstkové odjetí dotykové sondy zpět při ústupu v mm. Jeho bod EXPECT aktualizuje polohu v enginu. |
| `Axes` | Pole výsledků dotykové sondy s položkami `{Axis, Expected, Measures}`: písmeno osy, očekávaná souřadnice v mm a indexy měření. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Šířka řezné spáry v mm; `control`/`computer`; volitelné výšky v mm a prodleva v sekundách; `auto`/`stated`; obrácený směr. Na ENDSECTION se vymaže. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | ID obrysu pro hořák, `outer`/`inner`/`open`, volitelný nadřazený obrys a koeficient posuvové rychlosti. |
| `EdmCondition`, `WireSide` | ID řezných podmínek drátu a komentář `die`/`punch`. Pohyby drátu popisují dráhu středu drátu. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Podmínky hloubení, hodnota pickup v mm, typ a poloměr orbitu. Současný postprocesor pro hloubicí EDM orbit odmítá. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Úkos ve stupních, ofsety horního vedení v mm nebo popis 4osého párování. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Úkos zadaný úhlovým slovem: `angle`, `mitre`/`cone`, programovaná rovina Z, úhel se znaménkem. Tam, kde je to použitelné, nahrazují U/V. |

## Globální proměnné a pomocné funkce preludia

`currentPosition` je poloha `{X,Y,Z}` před aktuálním záznamem pohybu. `program` obsahuje `{number, numbered, comment}`; `programNumber` je totéž číslo. Výchozí číslo je 1; výchozí komentář je prázdný. `programTools` je pole položek `{number, name, diameter, kind}` pro hlavičky. `postOptions` obsahuje volby hostitele a vyhodnocené deklarované volby. Pro jednotku programu používejte `postOptions.Units` (výchozí je `mm`). Pro výstup v palcích vydělte délky a posuvové rychlosti hodnotou 25.4 a před pohybem zapište režim jednotek. `machine.units` popisuje vlastní jednotky souboru stroje.

`machine` poskytuje název/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` a `safeRetractZ`. Typ stroje a údaje o EDM jsou zahrnuty tam, kde to přichází v úvahu. Neznámá výška odskoku je null. Nikdy nepředpokládejte, že Z0 stroje je bezpečné. Výstup RTCP vyžaduje geometrickou podporu stroje.

| Pomocná funkce | Chování |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Připojí k rozpracovanému řádku. writeWord ignoruje null, undefined a prázdné řetězce. |
| `writeln(s)` | Připojí a vypíše rozpracovaný neprázdný řádek. |
| `writeBlock(...parts)` | Vypíše rozpracovaný řádek, spojí neprázdné části mezerami a vydá blok. |
| `writeAddress(letter, value, dp)` | Připojí písmeno a naformátované číslo; hodnoty null/undefined ignoruje. Mezeru nepřidává. |
| `writeComment(s)` | Vydá závorky; vložené závorky a řídicí znaky nahradí mezerami. |
| `writeBlankLine()`; `linesWritten()` | Vydá prázdný řádek; vypíše rozpracovaný obsah a vrátí počet výstupních řádků. |
| `getProperty(k)`; `setProperty(k,v)` | Přečte nebo změní aktuální objekt vlastností. |
| `message(s)` | Přidá varování. Nevydá žádný NC text a zabrání aplikaci v zápisu. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Pevný počet desetinných míst s odstraněnými koncovými nulami; výchozí jsou 3 desetinná místa. Z neplatných čísel se stane `"0"`; nejprve je ověřte. Tyto funkce nepřevádějí jednotky. |
| `formatFeed(v)` | Zaokrouhlí kladnou konečnou posuvovou rychlost na celé číslo; z neplatných nebo nekladných hodnot se stane `"0"`. |
| `setLanguageVersion(v)` | Přijímá se a ignoruje. |
| `explain(...words)` | Vysvětlující komentář, nebo prázdný text, když je Explain vypnuté. Přijímá také jedno pole. Postprocesor jej musí sám připojit. |
| `rotaryRate(letter)` | Mez posuvové rychlosti rotační osy stroje, náhradou se použije mez rychloposuvu, ve stupních/min; 0, pokud není uvedena. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Omezí posuvovou rychlost na základě lineární délky v mm a dvojic `[degrees, degrees/min]`. Režim je `composite` nebo `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Vrátí `{feed,capped}` nebo `{refuse:text}` pro geometrii zapsanou postprocesorem. prev uchovává předchozí úhly; step a origin popisují zaokrouhlování výstupu. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Zpětně přečte zaokrouhlenou posuvovou rychlost v mm/min; vytvoří konzervativně zaokrouhlené omezené slovo F, nebo prázdný text pod použitelným minimem. |

Enginu patří výstupní vyrovnávací paměť `OUT`, rozpracovaný řádek `LINE` a pole varování `MESSAGES`. Místo přímých změn těchto vyrovnávacích pamětí používejte pomocné funkce. Výchozí `onComment` opisuje text na výstup. Výchozí háčky pro součásti zapisují komentáře; výchozí `onProbe` zapíše toleranci jako komentář. Tato výchozí chování neimplementují podavač, přesun mezi stanicemi ani protokol měření.

Nespoléhejte na čas ani na náhodnost. Stejný vstup musí dát stejný výstup. Háčky mají omezený rozpočet pro smyčky, rekurzi, zásobník a výstup. Překročení limitu je chyba, nikoli svolení publikovat neúplný program.

## Odmítnutí: příčina a náprava

Aplikace před spuštěním postprocesoru zkontroluje dokument. Odmítne také jakékoli varování enginu. Při odmítnutí ponechá existující výstupní soubor beze změny. Samostatný nástroj zachází s varováními jinak, jak je popsáno níže. Zprávy mohou před textem z této tabulky obsahovat název operace, upnutí, stroje nebo postprocesoru. Přečtěte si tyto názvy, abyste našli dotčené nastavení.

| Text zprávy nebo rozlišující slova | Příčina a náprava |
|---|---|
| `no operations to post` / `every operation is suppressed` | Vytvořte operaci nebo nějakou zahrňte do programu. |
| `fix the tool before posting` | Chybějící nebo nevhodný nástroj. Před generováním vyberte platný nástroj. |
| `no toolpath yet - generate it first` | Vygenerujte uvedenou operaci. |
| `inputs moved since generation - regenerate before posting` | Vstup se změnil. Znovu vygenerujte a ověřte operaci. |
| `post blocked -` a za ním problémy zjištěné ověřením | Odstraňte uvedený problém: zaříznutí, kolizi, limit, upínání obrobku, kontrolu nebo upnutí. Viz [Jak číst odmítnutí](@/guide/reference/refusals.md). |
| Neshoda typu stroje a postprocesoru; `serves` | Vyberte postprocesor pro skutečný typ stroje. Vlastní postprocesor musí uvést typy strojů, které implementuje. |
| Jednotka programu / `programUnits` | Vyberte podporovanou jednotku programu nebo otestovaný postprocesor pro tuto jednotku. |
| `EndUnits` / `endUnits` | Odstraňte požadovanou změnu koncové jednotky nebo použijte postprocesor, který ji implementuje. |
| `Explain G-code is on` | Vypněte Explain nebo implementujte podporovaný tvar komentáře. Opravte neplatnou hodnotu commentMax nebo tabulku vysvětlení. |
| `does not declare coolantModes` | Použijte Flood nebo postprocesor, který čte požadovanou řeznou kapalinu. Opravit je třeba i chybějící kód řezné kapaliny stroje. |
| `does not declare afterModes` | Použijte Continue, vyberte vhodný režim Between setups (mezi upnutími), nebo použijte postprocesor, který zapíše požadované zastavení nebo nájezd do výchozí polohy. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` nebo `millSpindleReverse` | Postprocesor nedokáže vyjádřit požadované chování vřetena nebo závitu. Vyberte otestovaný postprocesor, který je podporuje; nepřidávejte pouze příznak. |
| `floatingTapping is not declared` / posun nebo schopnost jemného vyvrtávání | Použijte postprocesor, který tento cyklus implementuje. U jemného vyvrtávání ověřte vygenerovaný boční posun. Postprocesor Fanuc zapíše `G76` s `Q` pouze tehdy, když soubor stroje uvádí `spindle.orientation: true` a `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` nebo `-Y`, podle toho, jak to nastavuje parametr č. 5101 řídicího systému) a posun operace leží v tomto směru. |
| `does not declare tapChipBreak` | Použijte postprocesor Fanuc se zapnutou volbou **Rigid tap M29 before G84**, nebo zvolte obyčejný cyklus řezání závitu závitníkem. Nepřidávejte pouze příznak: řídicí systém musí během vyjíždění závitníku udržovat vřeteno a posuvovou rychlost synchronizované. |
| `work offset … is not a work offset number` | Nastavte celočíselný ofset od 1 do 1000 s ohledem na limit postprocesoru. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Vyberte ofset, který řídicí systém a postprocesor podporují, nebo použijte postprocesor, který jej podporuje. |
| `axisInversion` / `probeAxisInversion` / odmítnutí kvůli invertované ose | Použijte postprocesor otestovaný pro skutečnou konfiguraci os. Opravte nepodporovanou definici osy stroje. |
| `WcsRotation Control` / `wcsRotation` | Použijte Bake into XY, nebo podporovaný řídicí systém a postprocesor. Otočení prováděné řídicím systémem nelze kombinovat s invertovanými osami. |
| `on a rotated work offset is not supported` | Pro uvedené chování (snímání, EDM, řezání závitů, poháněné nástroje, rotační osa nebo oblouk mimo rovinu XY) použijte neotočené upnutí. |
| `does not define onRadiusCompensation` | Použijte korekci v počítači, nebo implementujte háčky pro korekci v řídicím systému a bezpečné nájezdy a výjezdy. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` nebo `onProbeResult` | Použijte postprocesor s požadovaným chráněným protokolem snímání. Obyčejný pohyb posuvovou rychlostí není bezpečnou náhradou. |
| `wireEdm` / `does not serve a sinker EDM` | Vyberte správný postprocesor EDM a dodejte mu údaje o podmínkách a kódech stroje. |
| Varování týkající se hořáku, hlavičky nebo obrysu | Opravte proud záznamů: jedna hlavička, odpovídající ID u ON/OFF, žádný rychloposuv se zapáleným hořákem a žádný zapálený hořák na konci sekce nebo programu. Implementujte oba háčky pro hořák. |
| `post blocked - … warning(s)` | Prohlédněte každé varování včetně WARN z proudu záznamů a volání message ze skriptu. Odstraňte příčinu a spusťte postprocesor znovu. |
| `post engine:` / chyba skriptu / chyba při parsování | Opravte uvedený řádek zdrojového kódu, vstupní záznam, volbu nebo údaje stroje. |
| `post output line limit exceeded` / limit smyčky nebo rekurze | Odstraňte nekontrolovaně narůstající rozvoj nebo rekurzi. Nepoužívejte neúplný výstup. |

Postprocesory mohou odmítnout také na základě limitů specifických pro daný řídicí systém: otáčky vřetena, bezpečný odskok, výška bezpečné vzdálenosti, posuvová rychlost pevného cyklu, podpora řezání závitů závitníkem nebo podmínky EDM. Podle uvedeného údaje opravte stroj nebo operaci. Dokud chování řídicího systému není potvrzeno, odmítnutí ponechte.

## Samostatné spuštění postprocesoru

Ze staženého zdrojového kódu sestavte pouze samostatný nástroj:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

V nainstalovaných sestaveních lze `post` volat přímo (`post.exe` ve Windows). Přidáním `--machine path/to/machine.mch` dodáte údaje o stroji. Pro deklarované volby přidejte `--option key=value`, lze jej opakovat; nástroj ověří klíč, typ a rozsah. `--units` přijímá pouze `mm` nebo `inch`. `--program <n>` nastaví číslo programu ve slově O (1 až 99999) a `--comment <text>` komentář programu na řádku se slovem O. Například `--option airTest=true` vytvoří program pro Haas ke zkoušce řezu naprázdno. Tři poziční cesty jsou vždy skript, vstupní proud a výstupní program.

Přečtěte si `example.nc`, seznam varování a `trace.txt`. Blok trasování uvádí vstupní záznam a řádky, které vytvořil. U odfiltrovaného záznamu je uvedeno `(no output)`; bloky hlavičky a konce nemají index záznamu. Diagnostika JavaScriptu označuje `user.cps` a pozice ve zdroji číslované od 1.

**Tento nástroj nespouští ověřovací bránu dokumentu.** Zapíše výstup a vrátí úspěch, i když engine hlásí varování. Existuje jedna výjimka: když `onCommand` odfiltroval záznam, nástroj nezapíše žádný program a vrátí neúspěch. `--allow-swallowed` neúplný program zapíše; pohlcený pohyb přitom stále zůstává v posledním zapsaném bodě a pohlcený cyklus stále začíná u díry. Varování jdou na stderr, nebo do `--log`, pokud je zadán, a to i při tomto neúspěchu, a zapíše se také trasování. Protokol se zapisuje pouze tehdy, když existují varování, takže starý protokol může být neaktuální; pro každé spuštění používejte nové cesty k souborům. Chyby parsování, skriptu, voleb a souborů vracejí neúspěch. Nástroj zapisuje program, protokol a trasování do dočasného souboru vedle cílového a ten pak přejmenuje na cílový. Pokud zápis selže, chyba uvede název souboru a program, který už na této cestě byl, zůstane, jak byl: pod jeho názvem nezůstane žádný napůl zapsaný program. Tento ladicí výstup neposílejte do stroje jako ověřený program.

## Malý úplný příklad

Tento postprocesor vytváří textové trasování, nikoli spustitelný G-kód. Ostatní druhy pohybu záměrně odmítá, aby nepodporovaný záznam zůstal viditelný. Uložte jej jako `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Uložte toto jako `example.cnc` a spusťte výše uvedený příkaz:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Výstupem jsou přesně tyto čtyři řádky, každý zakončený znakem nového řádku:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
