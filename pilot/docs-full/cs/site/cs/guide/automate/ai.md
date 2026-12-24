+++
title = "Používání AI v CamCraft"
description = "Nastavte AI Chat nebo externího agenta MCP, vytvořte CAM zakázku, vracejte úpravy zpět a potvrzujte generování postprocesorem."
weight = 3
aliases = ["guide/ai/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Použijte **AI Chat** pro model uvnitř aplikace, nebo k otevřenému oknu připojte externího agenta MCP. Obě možnosti používají příkazy dokumentu a bezpečnostní kontroly. Odpověď AI je návrh. Než program přijmete, zkontrolujte karty volání nástrojů, geometrii a dráhy nástroje.

## Nastavení panelu v aplikaci

Použijte nativní desktopovou aplikaci. Otevřete **View > Panels > AI Chat**. Zvolte **Provider**, vyberte model z nabídky **Choose model** nebo zadejte jeho název do pole **Model** a pište do pole **Prompt**. Volbou **Send** zahájíte krok konverzace. **Cancel** zastaví další práci; poté zkontrolujte karty dokončených volání nástrojů.

### Cloudoví poskytovatelé

API klíč je tajný údaj, který umožňuje CamCraftu používat váš účet u poskytovatele. Uchovávejte ho v tajnosti jako heslo. Nevkládejte ho do promptu v chatu ani do souboru projektu. Používání cloudu může stát peníze, a to zvlášť nad rámec předplatného chatu.

Zvolte cloudového poskytovatele v poli **Provider** a potom vyberte **Set API key...**. Vložte klíč do pole pro heslo a vyberte **Save key** (nebo **Cancel key entry**, chcete-li zavřít bez uložení). CamCraft ukládá klíč do klíčenky operačního systému. Pole se vymaže po uložení, zrušení nebo změně poskytovatele. CamCraft uložený klíč nikdy nezobrazuje. Chcete-li ho nahradit, použijte znovu **Set API key...**.

Stav se zobrazí, když zvolíte poskytovatele. **Ready (key from keychain)** nebo **Ready (key from environment; overrides the keychain)** znamená, že CamCraft našel klíč. Nedokazuje to, že klíč funguje ani že na účtu je kredit. **No key - Set API key...** znamená, že musíte přidat klíč. **Test** zůstane neaktivní, dokud CamCraft nenajde klíč. Volbou **Test** ověříte přístup malým požadavkem na vybraný model. CamCraft odstraňuje mezery kolem textu v poli **Model**. Je-li pole **Model** prázdné, použije se výchozí model poskytovatele a jeho ID se zobrazí jako nápověda v poli. Výsledek uvádí název testovaného modelu. Upravíte-li po testu pole **Model**, stav zobrazí `Model changed. Click Test to test this model.`. Otevřením **API key help** v panelu získáte odkazy na klíče poskytovatele, fakturaci a limity útraty. Neúspěšný test zobrazí příčinu (například odmítnutý klíč, neznámý model, fakturaci, omezení četnosti požadavků nebo síť), model a hostitele, co vyzkoušet a text chyby od poskytovatele. Klíč se nikdy nezobrazuje. Do protokolu aplikace se zapíše stejný text, takže ho můžete přiložit k hlášení chyby. Poskytovatel může tento požadavek účtovat. Před testem cloudu zrušte zaškrtnutí **Offline only** v **Settings > AI**. **Remove** smaže pouze záznam v klíčence. Nezneplatní klíč u poskytovatele ani neodstraní proměnnou prostředí.

#### Získání klíče Anthropic

1. Přihlaste se do [konzole Anthropic](https://platform.claude.com/settings/keys) a potom otevřete **Settings > API keys**.
2. Vyberte **Create key**. Klíč pojmenujte například **CamCraft on my Mac**. Později tak můžete snáze zneplatnit jen tento klíč. Pokud se konzole zeptá **Where does your code run?**, zvolte **Somewhere else - Use an API key**. Ostatní volby klíč neposkytnou.
3. Klíč ihned zkopírujte. Začíná na `sk-ant-` a konzole ho zobrazí jen jednou.
4. Vložte ho do **Set API key...** v CamCraft a uložte ho.
5. Uchovávejte ho v tajnosti. Chcete-li ho zneplatnit, smažte ho na stejné stránce s API klíči.
6. Před použitím zkontrolujte [fakturaci](https://platform.claude.com/settings/billing) a [limity útraty](https://platform.claude.com/settings/spend-limits). Cloudové požadavky čerpají kredit.

Viz [pokyny k API klíči](https://platform.claude.com/docs/en/get-api-key) od společnosti Anthropic.

#### Získání klíče OpenAI

1. Přihlaste se na [stránku API klíčů OpenAI](https://platform.openai.com/api-keys).
2. Vytvořte tajný klíč. Pojmenujte ho například **CamCraft on my Mac**.
3. Ihned ho zkopírujte. Tajný klíč si uložte, když ho stránka zobrazí.
4. Vložte ho do **Set API key...** v CamCraft a uložte ho.
5. Uchovávejte ho v tajnosti. Chcete-li ho zneplatnit, smažte ho na stejné stránce s API klíči.
6. Před použitím zkontrolujte [fakturaci API](https://platform.openai.com/settings/organization/billing/overview) a [limity](https://platform.openai.com/settings/organization/limits). Předplatné ChatGPT neposkytuje kredit pro API.

#### Získání klíče Gemini

Předplatné aplikace Gemini nezahrnuje API klíč. Klíč vytvořte v Google AI Studio pomocí svého účtu Google.

1. Přihlaste se do [Google AI Studio](https://aistudio.google.com/api-keys).
2. Vytvořte API klíč pro svůj projekt Google Cloud. Dejte mu název, podle kterého poznáte tento počítač.
3. Klíč zkopírujte a uchovávejte ho v tajnosti.
4. Vložte ho do **Set API key...** v CamCraft a uložte ho.
5. Chcete-li klíč zneplatnit, smažte ho na stejné stránce s API klíči.
6. Přečtěte si [Fakturaci Gemini API](https://ai.google.dev/gemini-api/docs/billing). Před použitím zkontrolujte fakturaci a kvóty projektu.

#### Klíče z prostředí a výběr modelu

| Volba poskytovatele | Přihlašovací údaj | Výchozí model | Nastavení |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Vyberte tuto předvolbu, chcete-li použít výchozí model, nebo v poli **Model** vyberte či zadejte jiné ID modelu Claude. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Používá Responses API. Model, který podporuje pouze Chat Completions, nelze použít. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Vyberte tuto předvolbu, chcete-li použít výchozí model, nebo vyberte či zadejte jiné ID modelu Google Gemini. |

Chcete-li použít cloudového poskytovatele, zrušte zaškrtnutí **Offline only** v **Settings > AI**. Odešlete požadavek pouze pro čtení: „Přečti aktuální zakázku a řekni mi, které upnutí je aktivní. Nic neměň.“ Zkontrolujte, že vrácené upnutí odpovídá panelu Browser.

Aplikace nejprve čte neprázdnou proměnnou prostředí a potom klíčenku operačního systému. Klíč z prostředí má přednost před uloženým klíčem, a to i před náhradním klíčem, který uložíte. Chcete-li použít uložený klíč, odstraňte proměnnou z prostředí, ve kterém se aplikace spouští. Po změně tohoto prostředí aplikaci restartujte. Aplikace spuštěná z Docku obvykle nedostává proměnné z vašeho shellu.

Služba v klíčence je **camcraft-ai**. Účty jsou **anthropic**, **openai** a **gemini**. Nativní úložiště používá Klíčenku macOS (Keychain), Správce přihlašovacích údajů systému Windows (Credential Manager) nebo freedesktop Secret Service v Linuxu. Selže-li přístup ke klíčence, CamCraft tuto chybu ohlásí a výslovně ji pojmenuje. Klíče se neukládají do CAM projektu ani do souboru předvoleb.

#### Žádosti operačního systému o přístup ke klíčence

Při prvním **Send** po uložení klíče může macOS oznámit, že CamCraft chce použít důvěrné informace uložené v **camcraft-ai**. Může požadovat heslo ke klíčence **login**. Obvykle je to vaše přihlašovací heslo k Macu. Zadejte ho do dialogu systému macOS, nikdy do pole pro klíč v CamCraft. Volbou **Always Allow** povolíte i pozdější čtení. **Allow** povolí jen jedno čtení, takže macOS se může zeptat znovu při dalším **Send**. Tento dialog může vyvolat také kontrola připravenosti nebo **Test**.

CamCraft nemá digitální podpis kódu. Po aktualizaci se může macOS zeptat znovu, protože se aplikace změnila. Je to očekávané chování.

Windows ukládá klíč do **Credential Manager**. Windows může požadovat oprávnění nebo ověření účtu, nebo může přístup povolit bez dotazu. Linux používá **Secret Service**, například klíčenku desktopového prostředí. Desktopové prostředí vás může požádat o odemknutí klíčenky nebo o schválení přístupu. Není-li k dispozici žádná služba Secret Service, CamCraft ohlásí, že úložiště není dostupné.

### Ollama a režim pouze offline

Nainstalujte Ollama ze [stránky pro stažení](https://ollama.com/download) a potom ji spusťte. Model nainstalujte podle [rychlého úvodu](https://docs.ollama.com/quickstart). Například spusťte v Terminálu `ollama pull ornith-1.5:35b`. Vyberte model, který se vejde do paměti vašeho počítače.

Ollama běží na adrese http://localhost:11434. Panel používá její koncový bod kompatibilní s OpenAI na adrese http://localhost:11434/v1. CamCraft Ollamu nespouští. Nejprve spusťte aplikaci Ollama nebo příkaz `ollama serve`. Pokud je aplikace Ollama v liště nabídek, server už běží. Pokud aplikace neběží, spusťte server příkazem `ollama serve`. Zkontrolujte ho pomocí `curl http://localhost:11434/api/version` nebo `ollama list`. V systému Linux zkontroluje `systemctl status ollama` nainstalovanou službu. Stav uvede nedostupný server nebo nenainstalovaný model ještě před odesláním promptu. Dokud je server nedostupný, CamCraft ho znovu kontroluje každých 5 sekund. **Test** zobrazí **Testing...** a potom výsledek, zda test prošel, nebo selhal. Pokud je server nedostupný, spusťte Ollamu. Pokud chybí model uvedený v poli **Model**, nainstalujte přesně tento model a potom znovu zvolte **Test**.

1. Zvolte **Offline local (Ollama)** (nebo **Local Prompt-JSON** či **Local Q&A (Read-Only)**).
2. Pole **Model** nechte prázdné (`Automatic: installed tool-capable model`), nebo vyberte nainstalovaný model z nabídky **Choose model**, nebo do pole **Model** napište jeho přesný název. Volbou **Get Ollama models** si projdete knihovnu Ollama, nebo otevřete **Ollama setup**, kde jsou odkazy ke stažení a instalaci.
3. V **Settings > AI** zaškrtněte **Offline only**. V AI Chat je na toto nastavení odkaz.
4. Odešlete výše uvedený požadavek pouze pro čtení.

Když je u místního přednastavení pole **Model** prázdné, **Send** zavolá `GET /api/tags` a zkontroluje každý nainstalovaný model v pořadí, v jakém je uvádí server, pomocí `POST /api/show`. CamCraft vybere první nainstalovaný model, který podporuje nástroje, a přitom zachová režim potvrzování zvoleného přednastavení. Výslovně zadaný název v poli **Model** zůstane tak, jak byl zadán, a nikdy se nenahradí automaticky. Pokud zjišťování schopností u jednoho modelu selže, CamCraft zkontroluje zbývající nainstalované modely. Vyhledávání se zastaví po 5 s na jeden požadavek a po 20 s celkem. Když vyhledávání zkontroluje všechny nainstalované modely a nenajde model, který umí používat nástroje, CamCraft sdělí důvod a navrhne `ollama pull ornith-1.5:35b`. Pokud vyprší celkový časový limit, požádá vás o zadání názvu modelu do pole **Model**. Pokud selže požadavek na seznam modelů, požádá vás, abyste spustili Ollamu a odeslali znovu. Pokud po automatickém výběru selže požadavek chatu, chybové hlášení uvede `automatic model`, který byl vybrán.

Tyto proměnné prostředí nastavte před spuštěním `ollama serve`:

| Proměnná | Účinek |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Změní port. Klient by potřeboval `http://127.0.0.1:11500/v1`. Panel zatím nemá pole pro koncový bod; pro CamCraft ponechte výchozí adresu. |
| `OLLAMA_HOST=0.0.0.0:11434` | Zpřístupní server ostatním počítačům. Může ho používat kdokoli v této síti. Místní panel CamCraft se připojuje pouze k loopbacku; ke vzdálenému serveru s GPU se zatím připojit nemůže. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Poskytne seznamu nástrojů více místa v kontextu. Použijte, pokud má počítač dostatek paměti. Malý kontext může nástroje oříznout. |
| `OLLAMA_KEEP_ALIVE=30m` | Ponechá model načtený mezi zprávami. Není tak nutné ho znovu načítat při každém Send. |

Při volbě **Offline local (Ollama)** se CamCraft při každém **Send** zeptá Ollamy, co uvedený model umí. Model s nástroji mění projekt. Model bez nástrojů změny navrhuje a vy každou z nich potvrzujete. Model, který neumí chatovat, je odmítnut a hlášení uvede jeho název. **Local Prompt-JSON** se vždy zeptá před každou úpravou dokumentu. **Local Q&A (Read-Only)** nespouští žádné nástroje a zobrazuje informační pruh. Tyto dvě volby si zachovávají svůj režim pro každý model Ollama.

Místní sada nástrojů obsahuje `rename_operation`, `edit_tool` a `set_work_material`. Místní model tedy může přejmenovat operaci, upravit nástroj a nastavit materiál obrobku. U těchto nástrojů platí obvyklé kontroly, potvrzení a možnost vrácení zpět.

Volba **Offline only** je v **Settings > AI** a ukládá se do předvoleb aplikace. Zablokuje cloudová přednastavení dříve, než požadavek opustí aplikaci. Klient HTTP také omezuje připojení na koncové body loopbacku. Tato volba nenastavuje externího agenta: model a síťová pravidla tohoto agenta nastavte zvlášť.

### Ostatní místní běhová prostředí: současné omezení

Knihovna poskytovatelů definuje tyto koncové body:

| Běhové prostředí | Koncový bod | Omezení nastavení v dodávaném panelu |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Základní adresa běhového prostředí je http://127.0.0.1:8888. V panelu pro něj nelze vybrat žádné přednastavení. |
| LM Studio | http://localhost:1234/v1 | V panelu pro něj nelze vybrat žádné přednastavení. |
| llama-server | http://127.0.0.1:8080/v1 | Přednastavení knihovny pro volání nástrojů předpokládá, že se běhové prostředí spustí s **--jinja**. V panelu pro něj nelze vybrat žádné přednastavení. |

Panel nemá pole pro koncový bod. Všechny tři místní volby panelu se připojují k Ollamě. Spuštění programů Unsloth Studio, LM Studio nebo llama-server nezpůsobí, že se k němu panel připojí. V této verzi není pro tato běhová prostředí v panelu podporováno žádné nastavení. Pokud vaše běhové prostředí podporuje některý kompatibilní externí agent MCP, použijte ho. Toto připojení nastavte v externím agentovi. Přepínač **--jinja** patří programu llama-server, ne programu CamCraft.

### Co odesílá tah chatu v režimu Native

V režimu Native se při každém tahu odesílá seznam nástrojů a krátký systémový prompt o třech částech: sdílená pravidla MCP (text, který vypíše `camcraft-cli mcp prompt`), pravidla chatu a jeden řádek o otevřeném dokumentu. Pravidla chatu říkají, že `params` je jeden plochý objekt, který se nikdy nezabaluje do názvu druhu, že `source` je `"stock"` nebo název modelu či profilu z dokumentu, že se má místo smazání a přidání použít `edit_operation` a že se vás má před smazáním zeptat. Řádek o dokumentu uvádí jednotky, modely, profily, nástroje a operace (operace i s jejich druhy), v každém seznamu nejvýše dvacet názvů a potom "and N more (see get_job)". Prompt je omezen na 4,000 (čtyři tisíce) znaků, protože se posílá s každým požadavkem. S těmito názvy model méně často hádá názvy a tvary parametrů. Režimy Prompt-JSON a Read-Only se nemění.

Při volbě **Offline local (Ollama)** se režim tahu řídí modelem. Než pracovní proces sestaví data s nástroji, a pokud přednastavení režim pevně neurčuje, zeptá se Ollamy na model, a to jednou při každém tahu: model s nástroji dostane režim Native a chatovací model bez nástrojů dostane Prompt-JSON. Chyba při zjišťování schopností tah zastaví a model, který neumí chatovat, je odmítnut a hlášení uvede jeho název. **Local Prompt-JSON** a **Local Q&A (Read-Only)** si zachovávají vlastní režim a zjišťování schopností nikdy nevybere režim pouze pro čtení. Seznam poskytovatelů má jeden řádek pro OpenAI, **OpenAI (ChatGPT models)**.

### Externí servery MCP v předvolbách

Soubor předvoleb může v `externalMcpServers` uvádět externí servery MCP. Každá položka má `id` (jmenný prostor jejích nástrojů, které se pak označují `<id>__<tool>`), `command`, který se spouští přímo bez shellu, své `args` a `enabled`, které je ve výchozím stavu vypnuté; CamCraft spustí pouze položku s `enabled: true`. CamCraft pro ně má klienta stdio, ale zatím pro ně neexistuje stránka nastavení a panel chatu je zatím nepoužívá. Podřízený proces dostane vyčištěné prostředí: projde jen krátký seznam názvů (PATH, HOME, USER, LANG, dočasná složka a displej, s jejich ekvivalenty ve Windows) a navíc názvy, které položka uvádí v `passEnv`. `passEnv` obsahuje pouze názvy proměnných, nikdy hodnoty. Příkazový řádek, který zřejmě obsahuje tajný údaj, je odmítnut. Položka může obsahovat také `trustedHash`, `allowCloudData` a `allowReadOnlyAuto`; CamCraft je ukládá a zatím podle nich nic nedělá. Položka, kterou CamCraft odmítne, se vynechá ze seznamu, který CamCraft používá, a při načtení předvoleb se o tom zobrazí poznámka. Soubor uchovává text položky beze změny, dokud seznam sami neupravíte.

## Připojení externího agenta

Cesty k nainstalovaným spustitelným souborům a úplné příklady pro režim headless i připojený režim pro Claude Code, Claude Desktop, Codex CLI a Cursor najdete v části [Nastavení klienta MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client). Tato stránka vysvětluje také konfigurační soubory, používání uvozovek, restartování a chyby připojení. Ostatní klienti, například Gemini CLI nebo Antigravity CLI, potřebují podporu místního MCP přes stdio; řiďte se jejich aktuálními pokyny ke konfiguraci a použijte stejný můstek.

Pro úlohu, kterou chcete sledovat, zvolte **připojený** režim. Toto nastavení spustí `camcraft-ui --mcp-port 7777` a klient potom spustí `camcraft-cli mcp --connect 127.0.0.1:7777` s cestami podle instalace. Agent sdílí otevřený dokument a jeho historii vracení zpět. Režim headless pracuje se samostatným dokumentem, ne s tím v okně. Před úpravou ověřte připojení [první kontrolou](#first-check). Aplikace naslouchá pouze na loopbacku a obsluhuje vždy jen jednoho klienta. Než připojíte dalšího klienta, odpojte prvního. Nečinný klient se odpojí po pěti minutách bez úplného požadavku.

### Skriptování v režimu headless

Pro nezávislý dokument bez okna aplikace zaregistrujte stejný server pouze s argumentem **mcp**, nebo spusťte:

```text
camcraft-cli mcp
```

Server čte ze standardního vstupu jednu zprávu JSON-RPC na řádek. Odpovědi protokolu zapisuje na standardní výstup. Skript musí udržet proces spuštěný po celou dobu úlohy, odesílat požadavky postupně a před odesláním závislého požadavku zkontrolovat každou odpověď.

Inicializujte relaci, odešlete oznámení o inicializaci a potom si vyžádejte aktuální schéma:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Níže uvedené příklady jsou jednotlivé požadavky `tools/call`. Externí agent je obvykle vytváří za vás. Skript v režimu headless je může odesílat přímo. Režim headless nemá potvrzovací dotaz v panelu, takže cesty k souborům a postprocesing musí hlídat ten, kdo skript provozuje. Pokud potřebujete dokument zachovat, uložte projekt dříve, než proces skončí.

## Čtyři vypracované úlohy CAM

Pro tento příklad použijte držák ve formátu STEP s rovinným dnem kapsy. Než začnete, zkontrolujte jeho jednotky, vyrovnání a rozměry. Polotovar v příkladu má 100 × 60 × 25 mm, je vystředěný v XY a sahá od Z=0 do Z=25. Musí obklopovat vaši skutečnou součást. Tyto rozměry a souřadný systém obrobku upravte podle svého polotovaru a upínacího přípravku. Pro toto cvičení použijte nový dokument.

Každý blok JSON níže je samostatný požadavek. Cestu k modelu, název z katalogu a ID prvku nahraďte skutečnými hodnotami ze své relace. Požadavky ukazují argumenty nástrojů; netvrdí, že konkrétní konzola, fréza nebo stroj jsou bezpečné.

## 1. Importujte model a vytvořte upnutí a polotovar

Zadání v panelu: „Importuj bracket.step jako bracket. Vytvoř upnutí s názvem Top. Nastav kvádrový polotovar 100 krát 60 krát 25 mm. Počátek obrobku umísti do středu jeho horní strany. Ukaž mi výsledek a zastav se, než přidáš operaci.“

Import požádá o přístup k souboru. Zkontrolujte cestu k němu a zvolte **Allow**, nebo **Deny**, pokud je nesprávná.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

V okně zkontrolujte aktivní upnutí, umístění modelu, polotovar a souřadný systém obrobku. Deklarované upnutí se stane aktivním. Příkazy pro polotovar a souřadný systém obrobku působí na toto upnutí. Jiná poloha modelu vyžaduje jiné umístění polotovaru nebo jiné vyrovnání; samotné rozměry kvádru součást nevyrovnají.

## 2. Vyfrézujte kapsu na vybrané ploše, vygenerujte dráhy nástroje a přečtěte varování

Ve výřezu vyberte rovinné dno kapsy. Před odesláním zaškrtněte **Attach selection**: „Přidej na tuto plochu operaci 2D Pocket s názvem Pocket floor. Použij vhodnou stopkovou frézu z katalogu. Vygeneruj ji, ověř ji a nahlas každé varování. Nespouštěj postprocesor.“

Přečtěte aktuální výběr a zkontrolujte dostupné nástroje a parametry:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Použijte skutečný název z katalogu pro frézu, která se do kapsy vejde. Zobrazená operace **2D Pocket** používá druh **Pocket**. Její aktuální parametry si ověřte ve vráceném seznamu operací.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Z **geometry_picks** zkopírujte **model** a **id** vybrané plochy. Případně použijte odpovídající řádek plochy z `list_features`. Níže uvedené ID nahraďte; nikdy ho nehádejte. Do pole ID nekopírujte zobrazovaný **name**. Režim bez okna nemá výběr ve výřezu, proto před generováním použijte seznam prvků a zkontrolujte zamýšlenou geometrii.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Přečtěte každou položku v **findings**: **op**, **move**, **kind**, **message** a **blocks_post**. Nálezy na úrovni programu nemusí mít žádnou operaci ani pohyb. Úspěšně dokončené volání nástroje nedokazuje, že je program bezpečný. Vyřešte blokující nálezy a zkontrolujte celou vygenerovanou dráhu zobrazenou spolu se součástí. Viz [Čtení odmítnutí](@/guide/reference/refusals.md).

## 3. Změňte parametr a vraťte zpět kolo konverzace

Nejprve přečtěte `get_job` a schéma parametrů daného druhu. Poznamenejte si aktuální posuvovou rychlost. V samostatném kole v panelu zadejte: „Změň posuvovou rychlost operace Pocket floor na 300 mm/min. Neprováděj žádnou jinou úpravu. Sděl mi předchozí a novou hodnotu.“

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Zkontrolujte novou hodnotu a stav zastaralosti. U tohoto dokončeného kola zvolte **Undo Turn**, čímž vrátíte zpět všechny jeho změny najednou. Toto tlačítko je dostupné jen tehdy, dokud úpravy z tohoto kola zůstávají nejnovějšími záznamy v historii. Pozdější ruční úprava ho zakáže; nečekejte, že přepíše pozdější práci. Znovu přečtěte úlohu a ověřte, že platí původní posuvová rychlost.

U externího agenta `undo` vrací zpět poslední příkaz, nikoli určité jmenované kolo chatu. V tomto příkladu s jedinou úpravou obnoví posuvovou rychlost jedno volání:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Po použití **Undo Turn** toto volání už neposílejte. Vrátilo by zpět některý dřívější příkaz. Po změně parametru nebo vrácení zpět vždy, když je operace zastaralá, ji znovu vygenerujte a ověřte.

## 4. Ověřte program a vygenerujte G-kód postprocesorem s potvrzením v panelu

Nejprve zvolte správný stroj a postprocesor pro skutečný řídicí systém. Na stránkách upnutí a stroje zkontrolujte pojezdy, nástroje, držáky nástrojů, upínací přípravky, posunutí počátku a meze. Změny stroje také vyžadují schválení. Nesahejte po postprocesoru, který je zrovna po ruce, jen proto, abyste se zbavili odmítnutí.

Zadání v panelu: „Znovu vygeneruj úlohu a ověř celý program. Vysvětli každý nález. Pokud projde, navrhni zápis bracket.nc s postprocesorem, který jsem vybral. Počkej na mé potvrzení.“

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Zkontrolujte výsledek **ok** pro celý program, problémy v **gate** a **findings**. Nejprve vyřešte všechny blokující nálezy. Další příklad používá Fanuc pouze tehdy, když odpovídá zvolenému stroji a řídicímu systému; jinak ho nahraďte správným názvem vestavěného postprocesoru nebo cestou k souboru .cps.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panel zobrazí **Confirmation required**, nástroj a jeho argumenty. Zkontrolujte cílové umístění a postprocesor. **Allow** tento požadavek povolí; **Deny** ho odmítne. Výstup z postprocesoru v běžící aplikaci vždy vyžaduje schválení. Schválení neobchází kontrolu před výstupem z postprocesoru. Zastaralá operace, zaříznutí do součásti, kolize nebo překročená mez stroje výstup i tak odmítnou.

Zkontrolujte vrácené cesty k souborům. Před obráběním zkontrolujte NC program v prohlížeči G-kódu a odlaďte ho na stroji běžným dílenským postupem. Viz [Výstup z postprocesoru](@/guide/check-and-post/posting.md).

## Soukromí a řešení potíží

Cloudové požadavky odesílají zvolenému poskytovateli zadání, popisy nástrojů, konverzaci a výsledky nástrojů. Model může prostřednictvím svých nástrojů číst podrobnosti dokumentu. Cloudového poskytovatele používejte jen pro data, která mu smíte posílat. **Attach selection** je nutné výslovně zapnout. **Attach screenshot** je zakázáno, protože snímání výřezu není k dispozici. Režim pouze offline omezuje jen přenos v rámci aplikace, ne jiné programy ani jejich síťovou aktivitu.

| Příznak | Co zkontrolovat |
|---|---|
| Model nemůže volat nástroje | U modelu Ollama bez podpory nástrojů používá CamCraft navržené změny a každou z nich potvrzujete. Chcete-li je spouštět přímo, vyberte model s podporou nástrojů. |
| Malé kontextové okno ztrácí dřívější podrobnosti | Pracujte v krátkých kolech s jedním úkolem. Vyžádejte si znovu aktuální úlohu a zkontrolujte odpovědi nástrojů. Neúplnou odpověď nepovažujte za dokončenou úpravu. |
| Chyba odmítnutého připojení nebo „could not be reached“ | Nejprve spusťte lokální běhové prostředí nebo naslouchání aplikace. Zkontrolujte přesný hostitel a port. Lokální předvolby panelu vyžadují Ollama na portu 11434. Most MCP používá samostatný port aplikace, v této příručce 7777. |
| HTTP 401 nebo 403, případně odmítnutý klíč | Zkontrolujte uvedenou proměnnou prostředí nebo účet v klíčence, přístup k poskytovateli a ID modelu. Zastaralý klíč v prostředí má přednost před klíčenkou. Po změně spouštěcího prostředí aplikaci restartujte. Nevkládejte klíč do konverzace. |
| „offline-only mode blocks cloud provider“ (režim pouze offline blokuje cloudového poskytovatele) | Zvolte lokální předvolbu, nebo zrušte volbu Offline only, pokud chcete cloud skutečně používat. |
| Nástroj je odmítnut | Přečtěte si uvedený důvod a zkontrolujte aktuální dokument. Neúspěšné volání nástroje není úspěšná úprava. |
| Agent připojený k běžící aplikaci nemůže otevřít projekt | Otevřete ho sami pomocí File > Open. Relace s běžící aplikací odmítají nahrazení dokumentu prostřednictvím `open_project`. |

Některé čtecí nástroje, například `list_features`, přijímají `compact`, aby byly odpovědi malé, a lokální modely dostávají menší základní sadu nástrojů. Tato příručka popisuje ovládací prvky, příznaky a nástroje, které již byly vydány.

<a id="first-check"></a>

## První kontrola

U externího klienta nejprve zkontrolujte stav serveru CamCraft a seznam nástrojů. Výpis nástrojů (`tools/list`) nevyžaduje žádný požadavek na model ani placené volání poskytovatele. Pokud použijete zadání pro agenta, jeho poskytovatel může tuto konverzaci zpoplatnit:

> Používej pouze server CamCraft. Vypiš jeho nástroje a potom zavolej `list_operation_types` s `{}`. Nahlas dostupné druhy operací. Nic neimportuj, neupravuj, negeneruj, neukládej ani nespouštěj postprocesor.

Úspěch znamená neprázdný seznam nástrojů a výsledek s druhy operací, parametry a výchozími hodnotami, nikoli jen tvrzení modelu, že se připojil. V připojeném režimu zavolejte také `get_job` a porovnejte jeho upnutí s otevřeným oknem. Toto volání pouze čte. V režimu bez okna je prázdná nezávislá úloha normální. Ani jedna z těchto kontrol nedokazuje, že je program pro obrábění bezpečný. Při selhání použijte [Diagnostiku připojení](@/guide/automate/mcp.md#connection-diagnostics). U panelu v aplikaci použijte zadání k aktuální úloze pouze pro čtení z výše uvedeného nastavení poskytovatele; konfigurace externího klienta AI Chat nenastavuje.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
