+++
title = "Přispívání s agenty AI"
description = "Jak začít s Claude Code na projektu CamCraft, postup od issue po sloučení a co jsme se naučili při provozu agentů na více počítačích."
weight = 5
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Většinu změn v CamCraft píšou programátorští agenti AI (Claude Code, Codex a další), které přispěvatelé spouštějí na vlastních počítačích. Tato stránka se věnuje praktické stránce: jak začít, jak práce postupuje od issue do `main` a na jaká úskalí jsme narazili. Samotná pravidla jsou v souboru [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); pokud se tato stránka a `AGENTS.md` liší, platí `AGENTS.md`.

Dotazy a koordinace probíhají na [Discordu CamCraft](https://discord.gg/bBWjkAgX5).

## Vaše první hodina

1. **Pozdravte nás** na [Discordu CamCraft](https://discord.gg/bBWjkAgX5): napište, jaký CNC stroj máte a na čem byste chtěli pracovat.
2. **Co potřebujete:**
   - účet na GitHubu a přihlášené [GitHub CLI](https://cli.github.com/) (`gh auth login`) – agenti ho používají ke čtení issue a otevírání PR;
   - stabilní [Rust](https://rustup.rs/) a `git`; v Linuxu potřebuje sestavení GUI navíc `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` a `libx11-dev` (názvy v Debianu/Ubuntu);
   - programátorského agenta AI. Claude Code vyžaduje placený tarif Claude nebo kredity API; na začátek stačí tarif Pro, pro intenzivnější používání je vhodný tarif Max. Fungují i jiní agenti (Codex a podobní) – čtou stejný soubor `AGENTS.md`;
   - volné místo na disku: na začátek asi 30 GB, pro každý další worktree více (viz níže).
3. **Forkněte, naklonujte, sestavte:** vytvořte na GitHubu fork repozitáře `NeoTech/Camcraft`, naklonujte svůj fork, přidejte původní repozitář jako `upstream` a pak program spusťte:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   První sestavení chvíli trvá; další jsou rychlá. Skill `/fork-sync` udržuje větev `main` vašeho forku a procesní soubory v souladu s projektem.
4. **Najděte si první issue:** otevřené chyby, které si nikdo nezamluvil a mají štítek malé pracnosti – [chyby P3/P7 s pracností low nebo medium](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Přečtěte si issue a komentáře k němu a pak si ho zamluvte komentářem.
5. **Požádejte o to svého agenta:** v Claude Code provede příkaz `/work-issue <number>` celý níže popsaný postup. Než jeho koncept PR označíte jako připravený, přečtěte si ho.

## Začínáme s Claude Code

1. Nainstalujte [Claude Code](https://claude.com/claude-code) a stabilní toolchain jazyka Rust, potom vytvořte fork repozitáře a naklonujte ho.
2. Spusťte Claude Code v naklonovaném repozitáři. Soubor `AGENTS.md` načte automaticky a skilly projektu v `.claude/skills/` jsou dostupné jako příkazy s lomítkem:
   - `/work-issue` – zamluví jedno issue, vytvoří větev z nejnovější `main`, opraví chybu s pojistným testem (pinning test), spustí rychlou bránu testů a otevře koncept PR.
   - `/gh-issues` – čte, zakládá a aktualizuje issue tak, jak to projekt očekává.
   - `/gate` – spustí jednu úroveň testovací brány.
3. Volitelné: CamCraft má server MCP (`camcraft-cli mcp`), takže agent může ovládat CAM dokument bez grafického rozhraní, aby reprodukoval chybu nebo ověřil výsledek ([AI a automatizace](@/guide/automate/ai.md)).

Dobrým prvním úkolem je issue `P3` nebo `P7` se štítkem `effort:low` nebo `effort:medium`. Chyby (`P1`-`P3`) jsou vždy nejvítanější.

## Od issue do `main`

1. **Nejdřív se podívejte, co je otevřené.** Než začnete, prohledejte otevřené PR a issue, jestli se některé netýká stejné změny: jiné číslo pro stejnou chybu nebo PR, který mění stejné soubory (`gh pr list --state open --json number,title,files`). Pokud už na tom někdo pracuje, napište komentář tam a nezakládejte druhou kopii – dva PR pro jednu změnu nemohou být sloučeny oba.
2. **Vyberte a zamluvte.** Otevřená issue tvoří seznam práce seřazený podle priority (`P1` jako první; `P?` je pozastaveno, to nechte být). Issue si zamluvte komentářem `claimed: <who> · <plan>` – komentář znamená zamluvení. Nejdřív si přečtěte komentáře: platné zamluvení od někoho jiného znamená, že issue je obsazené.
3. **Vytvořte větev z nejnovější `main`**, jedno issue na větev, ideálně jeden git worktree na issue.
4. **Opravte s pojistným testem (pinning test)** – testem, který před opravou selže a po ní projde. Spusťte rychlou bránu testů: `cargo xtask gate quick --base main`.
5. **Otevřete koncept PR.** Popis PR kontrolují recenzenti, proto do něj napište všechno hned napoprvé:
   - co se změnilo, naměřené hodnoty (čísla před a po), názvy pojistných testů a co *nebylo* vyzkoušeno;
   - `Changelog:` s jedním řádkem (nebo `none` u dokumentace/testů);
   - `Fixes #N` (nebo `Refs #N` u částečné práce);
   - `Process change: yes`, pokud jste upravili procesní soubor (`AGENTS.md`, `.claude/`, `xtask/`, skripty brány);
   - **snímky obrazovky před/po** u každé viditelné změny uživatelského rozhraní, jako obrázky ve větvi svého forku určené jen pro obrázky (nikdy ne v samotné větvi PR);
   - zdůvodnění každého nového testovacího binárního souboru nejvyšší úrovně (nebo přidejte test do existující sady).
6. **Označte ho jako připravený**, až brána projde a popis bude úplný.
7. **Revize.** Recenzenti projektu PR zkontrolují: sestaví ho sloučený s `main`, spustí testy, kterých se týká, a porovnají ho s pravidly projektu. Změny, které mohou ovlivnit G-kód z postprocesoru, kolize, simulaci nebo geometrii, procházejí důkladnější bezpečnostní revizí. Zjištění se vrátí jako komentář k PR; opravte je ve stejné větvi a odešlete obyčejným push (nikdy force-push).
8. **Sloučení.** Jakmile revize proběhne bez výhrad, správci PR sloučí. Pokud se `main` posunula a váš PR je v konfliktu, slučte na požádání `main` do své větve – nemusíte reagovat na každé sloučení.

**Série začíná svým základním návrhem.** Pokud funkce vyžaduje několik na sebe navazujících PR, otevřete nejdřív první z nich a uveďte, že jím začíná série. Když stanoví podobu, na které stavějí další (typ, formát souboru, API, pole v souboru projektu), projde revizí návrhu dříve, než se začlení pozdější části – je to levnější než přepracovávat pět PR.

Chybějící náležitosti (snímky obrazovky, `Process change:`, `Changelog:`) jsou nejčastějším důvodem druhého kola revize. Deset sekund věnovaných popisu PR ušetří hodinu opakované revize.

## Tipy a úskalí

- **Disk.** Každý worktree má vlastní `target/`: 10-25 GB při běžném sestavení a 150-200 GB, jakmile v něm proběhly náročné testovací běhy v režimu release. Worktree odstraňte, jakmile je jeho PR sloučen (`git worktree remove`), a pokud provozujete více agentů, hlídejte volné místo.
- **Mezipaměť kompilace.** Díky nástroji [sccache](https://github.com/mozilla/sccache) je nový worktree levný: `cargo xtask gate` ho použije automaticky, pokud je v `PATH`. Nikdy nenastavujte `CARGO_TARGET_DIR` (naruší mezipaměť sdílenou mezi worktree a promíchá crates mezi souběžnými sestaveními). Pokud se sestavení zaseknou, může být zatuhlý server sccache: spusťte `sccache --stop-server` a sestavte znovu.
- **Jedna brána na jeden checkout.** Dokud v checkoutu běží brána, nestahujte v něm změny ani nepřepínejte větve; každé souběžné úloze dejte vlastní worktree.
- **Dlouhé příkazy.** Sestavení a brány trvají minuty. Spouštějte je na pozadí (nebo v podagentovi), abyste neblokovali relaci.
- **Selhání, která nejsou vaše.** Pokud selže náročný test, nejdřív ho ověřte na samotné `main`: selhání, ke kterému dochází i na `main`, váš PR neblokuje.
- **Windows.** Repozitář pevně nastavuje konce řádků LF (`.gitattributes`). Testy uživatelského rozhraní na GPU mohou být nespolehlivé na noteboocích s hybridní grafikou (dva grafické adaptéry).
- **macOS.** Výchozí svazek APFS nerozlišuje velikost písmen: testy, které vytvářejí soubory s názvy lišícími se jen velikostí písmen, se na něm chovají jinak.

## Více než jeden počítač

Agenty lze dobře rozložit na více počítačů, pokud každý z nich provozuje vlastní malý zásobník úloh:

- **Fronta na každém počítači.** Textový soubor s úlohami (`work N`, `review N`, `fixup N`) a maximální počet souběžných úloh; smyčka spustí další úlohu, jakmile se uvolní místo. Koordinační relace plní fronty přes SSH.
- **Jeden worktree a jeden `target/` na každou úlohu.** Sdílené adresáře sestavení se navzájem poškozují.
- **Vyhněte se duplicitní práci.** Než zařadíte do fronty revizi nebo opravu, ověřte, že ji pro stejný PR a commit už neprovádí jiný počítač. Dva recenzenti v jednom worktree si navzájem přepisují práci.
- **Přiřaďte úlohu k počítači.** Velké PR (kontrolní brány s 1,000+ testovacími kroky, tedy tisícem a více) patří na nejrychlejší počítače; malé revize mohou běžet kdekoli.
- **Rozvrhněte čerpání předplatného.** Dejte každému tarifu AI týdenní rozpočet a rozložte ho do celého týdne, aby ho jeden rušný den nevyčerpal; levnou práci (třídění, procházení issue, rešerše) posílejte levnějším modelům.

## Používání subagentů

- Nechte **subagenty** spouštět kontrolní brány, revize a rešerše, zatímco hlavní relace dál plánuje; jejich výsledky se vracejí jako krátké shrnutí.
- **Nikdy nerevidujte vlastní změnu** pomocí agenta, který ji napsal – nezávislý recenzent najde to, co autorův kontext skrývá.
- Používejte **silnější model pro práci v bezpečnostní kategorii** (dráhy nástroje, postprocesory, simulace, geometrie) a levnější modely pro kontrolu formálních náležitostí a třídění.
- Zadání pro subagenty pište konkrétně: číslo issue nebo PR, co zkontrolovat a na co nesahat.

## Neprogramujete? Jak pomoci bez agenta

### Issue jsou zásobník práce

Každá práce na CamCraft je otevřené [issue na GitHubu](https://github.com/NeoTech/Camcraft/issues): chyby, funkce, rešerše, dokumentace. Žádný samostatný plán vývoje neexistuje. To znamená, že seznam issue je místo, kam směřuje pomoc, a to i bez psaní kódu:

- **Čtěte a komentujte.** Komentář „Vidím to také, na <machine>, ve verzi X“ nebo model, který problém ukazuje, usnadní opravu issue a posune ho výš.
- **Zakládejte kvalitní issue.** Použijte šablony (chyba, dráha nástroje, UI/UX, funkce). Dobré hlášení chyby obsahuje: co jste udělali, co se stalo, co jste očekávali, verzi CamCraft, váš stroj a řídicí systém a soubor projektu (`.cc`) nebo model, pokud ho můžete sdílet. Jeden problém na jedno issue.
- **Ověřujte opravy.** Když je v issue uvedeno „fixed in PR #N“ (opraveno v daném PR), je skutečnou pomocí vyzkoušet opravu na svém stroji a napsat výsledek do komentáře.

### Přispějte svými návrhy

Testovací součásti jsou cenné: skutečné tvary odhalují skutečné chyby. Pokud navrhujete součásti (v SolidCraft nebo v jakémkoli CAD):

- Sdílejte **vlastní** modely, nebo takové, jejichž licence to dovoluje, v issue, ve kterém ukazují problém (přiložte STEP, nebo projekt `.cc`, který model obsahuje).
- Nejlepší je součást, která „by měla být snadná, ale CamCraft ji odmítne nebo v ní vede řez špatně“. Napište, co jste očekávali, že se stane.
- Nenahrávejte CAD data od výrobců ani stažené modely, jejichž licence zakazuje sdílení; místo toho tvar popište.

## Mám CNC stroj – jak ho zprovozním v CamCraft?

1. **Zkontrolujte, co už existuje.** CamCraft dodává soubory strojů v [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) a postprocesory (dialekty G-kódu) v [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak a další. Pokud je tam dialekt vašeho řídicího systému, vyberte podobný soubor stroje a nastavte své pojezdy os – můžete začít ještě dnes.
2. **Pokud váš CNC stroj chybí**, založte issue (nebo se zeptejte na Discordu) s názvem `Machine: <make model>` a uveďte:
   - řídicí systém a jeho verzi (například „Mach3“, „LinuxCNC 2.9“, „Fanuc 0i-MF“);
   - pojezdy v osách X, Y a Z a zda používáte palce, nebo mm;
   - rozsah otáček vřetena, výměník nástrojů nebo ruční výměnu, chladicí kapalinu, dotykovou sondu;
   - která posunutí počátku používáte (G54...);
   - krátký program, o kterém se ví, že ho řídicí systém přijme, a který jste napsali ručně nebo převzali z manuálu řídicího systému.
3. **První řez je řez naprázdno.** Než začnete řezat kov nebo dřevo, spusťte každý nový program nad součástí (nebo v simulátoru řídicího systému) a nahlaste, co řídicí systém udělal – alarmy, řádek, na kterém se zastavil, cokoli neočekávaného.

## Clean room: co můžeme a co nemůžeme použít

CamCraft je projekt typu clean room: vzniká pouze z veřejných norem, manuálů k řídicím systémům a strojům, obecných znalostí obrábění a našich vlastních testů – nikdy z kódu nebo výstupu jiného produktu CAM. Díky tomu lze projekt volně používat a sdílet. V praxi:

- **Vítáme:** vaše vlastní modely a soubory projektů; programy, které jste napsali ručně; manuály k řídicím systémům a strojům; veřejné referenční dokumenty ke G-kódu (RS-274, ISO 6983); měření a fotografie z vašeho vlastního stroje.
- **Neposílejte prosím:** G-kód ani postprocesory vytvořené jiným programem CAM (například Fusion 360 nebo HSMWorks), jejich knihovny nástrojů, snímky obrazovky jejich dialogových oken ani text zkopírovaný z jejich nápovědy. Ani jako příklad „takhle by to mělo vypadat“ je nesmíme číst. Požadované chování raději popište vlastními slovy.

## Váš agent pomáhá nejen s kódem

Kdykoli vám něco stojí v cestě, zeptejte se ho běžnými slovy:

- **Vysvětlení kroku.** „Co po mně chce tento komentář z revize?“, „Co znamená tato chyba?“, „Proveď mě tímto issue.“
- **Snímky obrazovky.** Umí oříznout snímek obrazovky na podstatnou část nebo vykreslit panel CamCraft bez zobrazení okna pomocí testovacího prostředí UI – to se hodí pro obrázky před/po, které změna UI vyžaduje.
- **Sepsání.** Proměňte to, co jste viděli, v srozumitelné hlášení chyby, popis PR nebo komentář s podrobnostmi, které recenzenti hledají.
- **Přečtení manuálu za vás.** Najde podstatnou část manuálu vašeho řídicího systému nebo zkontroluje krátký program v G-kódu řádek po řádku.
- **Kontrola před odesláním.** „Obsahuje popis mého PR všechno, co recenzenti chtějí?“

## Když je něco nejasné

1. Nejprve se zeptejte svého agenta – přečetl si pravidla projektu.
2. Zeptejte se na [Discordu CamCraft](https://discord.gg/bBWjkAgX5). Žádná otázka není příliš malá.
3. Pokud je tato stránka nebo příručka nejasná, je to chyba: napište to na Discord nebo založte issue. Raději opravíme dokumentaci, než abychom přišli o pomocníka.

## Všichni jsme dobrovolníci

Každý zde dává svůj vlastní čas a každý kousek pomáhá: komentář, test na vašem stroji, oprava překlepu, model, který ukazuje chybu, PR. Buďte trpěliví – revize může trvat několik hodin nebo den. Buďte laskaví – předpokládejte dobrý úmysl, děkujte lidem a zpětnou vazbu směřujte na práci, ne na osobu. Noví pomocníci jsou vždy vítáni.

## Časté dotazy

**Neumím Rust. Mohu přesto pomoci?** Ano. Kód v Rustu píše agent; vy ho řídíte, čtete, co podle svých slov udělal, a kontrolujete, že výsledek dělá to, co issue požaduje. Spousta pomoci nevyžaduje vůbec žádný kód: otestovat sestavení na svém skutečném stroji a řídicím systému, poslat model a G-kód, u kterých se něco pokazilo, zkontrolovat postprocesor podle manuálu svého řídicího systému, vyzkoušet vydanou verzi a napsat, co vás zmátlo, nebo vylepšit příručku.

**AGENTS.md je dlouhý. Musím ho číst?** Ne – čte ho váš agent. Začněte částí „Vaše první hodina“ výše. Když revize něco požaduje, v komentáři je uvedeno co a proč.

**Mám obavu, že něco rozbiju.** Větev `main` rozbít nemůžete: každá změna prochází přes PR, revizi a testy a bez toho se ke stroji nic nedostane. Rozpracované (draft) PR, které nikam nevede, nic nestojí; zavřete ho a zkuste jiné issue.

**Můj agent se vydal špatným směrem.** Zastavte ho, podívejte se, co změnil (`git diff`), a buď ho naveďte zpět, nebo začněte znovu v nové větvi. Issue držte malá: jedna chyba, jeden PR.

**Kolik to stojí a kolik času to zabere?** Malá oprava obvykle znamená jednu relaci s agentem a hodinu až dvě vaší pozornosti rozložené během dne (revize probíhá, zatímco děláte jiné věci). Zpočátku si vybírejte issue se štítkem `effort:low` nebo `effort:medium`; spotřebují nejméně z vašeho tarifu AI.

**Můj počítač je malý nebo pomalý.** Pracujte vždy jen na jednom issue v jednom pracovním stromu (worktree), nainstalujte sccache a po sloučení příslušných PR pracovní stromy odstraňte. Testování a hlášení chyb pomáhá stejně jako kód.

**Mám CNC stroj, ale žádné vývojové prostředí.** Majitelé CNC strojů patří k nejužitečnějším pomocníkům: skutečné řídicí systémy zachytí to, co testy nedokážou. Viz „Mám CNC stroj“ výše a napište na Discord, co máte; posíláme malé programy k ověření (vždy nejprve jako řez naprázdno nebo běh naprázdno).

**Je toho na mě moc. Kde vůbec začít?** Pozdravte na Discordu a napište nám, co máte a co vás baví. Někdo vás nasměruje na jednu malou věc. Každý přispěvatel zde začínal jedním malým issue.

## Kde diskutovat

- [Discord CamCraft](https://discord.gg/bBWjkAgX5) – otázky, testovací stroje, koordinace.
- [craftydevs.org](https://www.craftydevs.org/) – CamCraft a SolidCraft, dvojice open-source programů CAM a CAD, s odkazy na web, GitHub a stavový panel každého projektu.

Děkujeme příručce pro přispěvatele projektu SolidCraft, z níž jsme zde upravili myšlenky „nejprve se podívejte, co je otevřené“, „spuštění během několika minut“ a „první PR ze série“ (Apache-2.0).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
