+++
title = "AI gebruiken met CamCraft"
description = "Stel AI Chat of een externe MCP-agent in, maak een CAM-job, maak wijzigingen ongedaan en bevestig het posten."
weight = 3
aliases = ["guide/ai/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Gebruik **AI Chat** voor een model binnen de app, of verbind een externe MCP-agent met het geopende venster. Beide gebruiken de documentopdrachten en veiligheidscontroles. Een antwoord van AI is een voorstel. Inspecteer de kaarten met de toolaanroepen van de AI, de geometrie en de gereedschapsbanen ervan voordat u een programma accepteert.

## Het paneel in de app instellen

Gebruik de native desktop-app. Open **View > Panels > AI Chat**. Kies **Provider**, selecteer een model uit **Choose model** of typ de naam ervan in **Model**, en typ in **Prompt**. Selecteer **Send** om een beurt te starten. **Cancel** stopt het verdere werk; inspecteer daarna de kaarten van de voltooide toolaanroepen van de AI.

### Cloudaanbieders

Een API-sleutel is een geheim waarmee CamCraft uw account bij de aanbieder kan gebruiken. Houd deze geheim, net als een wachtwoord. Zet de sleutel niet in een chatprompt of een projectbestand. Gebruik van de cloud kan geld kosten, los van een chatabonnement.

Kies een cloudaanbieder bij **Provider** en selecteer dan **Set API key...**. Plak de sleutel in het wachtwoordveld en selecteer **Save key** (of **Cancel key entry** om te sluiten zonder op te slaan). CamCraft slaat de sleutel op in de sleutelhanger van het besturingssysteem. Het veld wordt gewist na opslaan, annuleren of het wijzigen van de aanbieder. CamCraft toont de opgeslagen sleutel nooit. Gebruik opnieuw **Set API key...** om deze te vervangen.

De status verschijnt wanneer u een aanbieder kiest. **Ready (key from keychain)** of **Ready (key from environment; overrides the keychain)** betekent dat CamCraft een sleutel heeft gevonden. Dit bewijst niet dat de sleutel werkt of dat er tegoed op het account staat. **No key - Set API key...** betekent dat u een sleutel moet toevoegen. **Test** blijft uitgeschakeld totdat CamCraft een sleutel vindt. Selecteer **Test** om de toegang te controleren met een klein verzoek aan het geselecteerde model. CamCraft verwijdert spaties rond de tekst in **Model**. Een leeg veld **Model** gebruikt het standaardmodel van de aanbieder en toont die ID als aanwijzing in het veld. Het resultaat vermeldt het model dat is getest. Als u **Model** na een test wijzigt, luidt de status `Model changed. Click Test to test this model.`. Open **API key help** in het paneel voor links over de sleutel van de aanbieder, facturering en bestedingslimieten. Een mislukte test toont de oorzaak (bijvoorbeeld een geweigerde sleutel, een onbekend model, facturering, een snelheidslimiet of het netwerk), het model en de host, wat u kunt proberen en de fouttekst van de aanbieder. De sleutel wordt nooit getoond. Het logboek van de app krijgt dezelfde tekst, zodat u deze aan een foutrapport kunt toevoegen. De aanbieder kan dit verzoek in rekening brengen. Schakel vóór een cloudtest **Offline only** uit in **Settings > AI**. **Remove** verwijdert alleen de vermelding in de sleutelhanger. Het trekt de sleutel niet in bij de aanbieder en verwijdert geen omgevingsvariabele.

#### Een Anthropic-sleutel aanvragen

1. Meld u aan bij de [Anthropic-console](https://platform.claude.com/settings/keys) en open dan **Settings > API keys**.
2. Selecteer **Create key**. Geef de sleutel een naam, bijvoorbeeld **CamCraft on my Mac**. Zo kunt u later alleen deze sleutel intrekken. Als de console vraagt **Where does your code run?**, kies dan **Somewhere else - Use an API key**. De andere keuzes geven geen sleutel.
3. Kopieer de sleutel meteen. Deze begint met `sk-ant-`, en de console toont de sleutel maar één keer.
4. Plak de sleutel in **Set API key...** in CamCraft en sla deze op.
5. Houd de sleutel geheim. Verwijder deze op dezelfde pagina met API-sleutels om hem in te trekken.
6. Controleer vóór gebruik de [facturering](https://platform.claude.com/settings/billing) en de [bestedingslimieten](https://platform.claude.com/settings/spend-limits). Cloudverzoeken verbruiken tegoed.

Zie de [instructies voor API-sleutels](https://platform.claude.com/docs/en/get-api-key) van Anthropic.

#### Een OpenAI-sleutel aanvragen

1. Meld u aan op de [pagina met OpenAI API-sleutels](https://platform.openai.com/api-keys).
2. Maak een geheime sleutel aan. Geef deze een naam, bijvoorbeeld **CamCraft on my Mac**.
3. Kopieer de sleutel meteen. Bewaar het geheim wanneer de pagina het toont.
4. Plak de sleutel in **Set API key...** in CamCraft en sla deze op.
5. Houd de sleutel geheim. Verwijder deze op dezelfde pagina met API-sleutels om hem in te trekken.
6. Controleer vóór gebruik de [API-facturering](https://platform.openai.com/settings/organization/billing/overview) en de [limieten](https://platform.openai.com/settings/organization/limits). Een ChatGPT-abonnement levert geen API-tegoed.

#### Een Gemini-sleutel aanvragen

Een abonnement op de Gemini-app bevat geen API-sleutel. Maak de sleutel aan in Google AI Studio met uw Google-account.

1. Meld u aan bij [Google AI Studio](https://aistudio.google.com/api-keys).
2. Maak een API-sleutel aan voor uw Google Cloud-project. Geef deze een naam waaraan deze computer te herkennen is.
3. Kopieer de sleutel en houd deze geheim.
4. Plak de sleutel in **Set API key...** in CamCraft en sla deze op.
5. Verwijder de sleutel op dezelfde pagina met API-sleutels om hem in te trekken.
6. Lees [Facturering van de Gemini API](https://ai.google.dev/gemini-api/docs/billing). Controleer vóór gebruik de facturering en de quota van het project.

#### Sleutels in omgevingsvariabelen en modelkeuze

| Keuze van aanbieder | Inloggegeven | Standaardmodel | Instellen |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Selecteer deze voorinstelling om het standaardmodel te gebruiken, of kies of typ een andere Claude-model-ID in **Model**. |
| OpenAI (ChatGPT-modellen) | OPENAI_API_KEY | `gpt-6.2-sol` | Gebruikt de Responses API. Een model dat alleen Chat Completions ondersteunt, kan niet worden gebruikt. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Selecteer deze voorinstelling om het standaardmodel te gebruiken, of kies of typ een andere model-ID van Google Gemini. |

Schakel **Offline only** uit in **Settings > AI** om een cloudaanbieder te gebruiken. Stuur een alleen-lezenverzoek: “Lees de huidige job en vertel me welke opspanning actief is. Wijzig niets.” Controleer of de teruggegeven opspanning overeenkomt met de Browser.

De app leest eerst de niet-lege omgevingsvariabele en daarna de sleutelhanger van het besturingssysteem. Een sleutel uit de omgeving heeft voorrang op een opgeslagen sleutel, ook op een vervangende sleutel die u opslaat. Verwijder de variabele uit de startomgeving van de app om de opgeslagen sleutel te gebruiken. Start de app opnieuw nadat u de startomgeving ervan hebt gewijzigd. Een app die vanuit het Dock is gestart, ontvangt normaal gesproken geen variabelen uit uw shell.

De service in de sleutelhanger is **camcraft-ai**. De accounts zijn **anthropic**, **openai** en **gemini**. De native opslag gebruikt macOS Keychain, Windows Credential Manager of de freedesktop Secret Service op Linux. CamCraft meldt een mislukte toegang tot de sleutelhanger en noemt daarbij de fout bij naam. Sleutels worden niet opgeslagen in het CAM-project of het voorkeurenbestand.

#### Toestemmingsvragen van de sleutelhanger van het besturingssysteem

Bij de eerste keer **Send** nadat u een sleutel hebt opgeslagen, kan macOS melden dat CamCraft vertrouwelijke informatie wil gebruiken die in **camcraft-ai** is opgeslagen. Er kan om het wachtwoord van de sleutelhanger **login** worden gevraagd. Dit is normaal gesproken het inlogwachtwoord van uw Mac. Voer het in bij de vraag van macOS, nooit in het sleutelveld van CamCraft. Kies **Always Allow** om ook latere leesacties toe te staan. **Allow** staat één leesactie toe, dus macOS kan het bij de volgende keer **Send** opnieuw vragen. Een gereedheidscontrole of **Test** kan deze vraag ook veroorzaken.

CamCraft is niet voorzien van een codehandtekening. Na een update kan macOS opnieuw om toestemming vragen, omdat de applicatie is gewijzigd. Dit is te verwachten.

Windows slaat de sleutel op in **Credential Manager**. Windows kan om toestemming of accountverificatie vragen, of toegang verlenen zonder iets te vragen. Linux gebruikt **Secret Service**, zoals een sleutelbos van de desktopomgeving. De desktopomgeving kan u vragen de sleutelbos te ontgrendelen of de toegang goed te keuren. Als er geen Secret Service beschikbaar is, meldt CamCraft dat de opslag niet beschikbaar is.

### Ollama en de alleen-offlinemodus

Installeer Ollama via de [downloadpagina](https://ollama.com/download) en start het daarna. Volg de [snelstartgids](https://docs.ollama.com/quickstart) om een model te installeren. Voer bijvoorbeeld `ollama pull ornith-1.5:35b` uit in Terminal. Kies een model dat in het geheugen van uw computer past.

Ollama draait op http://localhost:11434. Het paneel gebruikt het OpenAI-compatibele eindpunt ervan op http://localhost:11434/v1. CamCraft start Ollama niet. Start eerst de Ollama-app of voer `ollama serve` uit. Staat de Ollama-app in uw menubalk, dan draait de server al. Draait de app niet, start de server dan met `ollama serve`. Controleer dit met `curl http://localhost:11434/api/version` of `ollama list`. Onder Linux controleert `systemctl status ollama` de geïnstalleerde service. De status meldt een niet-beschikbare server of een niet-geïnstalleerd model met naam voordat u een prompt verzendt. Zolang de server niet beschikbaar is, controleert CamCraft deze elke 5 seconden opnieuw. **Test** toont **Testing...** en daarna het resultaat geslaagd of mislukt. Start Ollama als de server niet beschikbaar is. Installeer precies het model dat in **Model** is genoemd als het ontbreekt, en selecteer dan opnieuw **Test**.

1. Kies **Offline local (Ollama)** (of **Local Prompt-JSON** of **Local Q&A (Read-Only)**).
2. Laat **Model** leeg (`Automatic: installed tool-capable model`), of kies een geïnstalleerd model uit **Choose model**, of typ de exacte naam ervan in **Model**. Selecteer **Get Ollama models** om door de Ollama-bibliotheek te bladeren, of open **Ollama setup** voor download- en installatielinks.
3. Vink **Offline only** aan in **Settings > AI**. De AI Chat bevat een link ernaartoe.
4. Verzend het bovenstaande alleen-lezen verzoek.

Wanneer **Model** leeg is bij een lokale preset, roept **Send** `GET /api/tags` aan en controleert elk geïnstalleerd model in de volgorde van de server met `POST /api/show`. CamCraft selecteert het eerste geïnstalleerde model dat gereedschappen ondersteunt, en behoudt daarbij de bevestigingsmodus van de geselecteerde preset. Een expliciete naam in **Model** blijft staan zoals ingevoerd en wordt nooit automatisch vervangen. Als de controle van de mogelijkheden van één model mislukt, controleert CamCraft de overige geïnstalleerde modellen. Het zoeken stopt na 5 s per verzoek en na 20 s in totaal. Wanneer bij het zoeken alle geïnstalleerde modellen zijn gecontroleerd zonder dat een model is gevonden dat gereedschappen ondersteunt, meldt CamCraft waarom en stelt `ollama pull ornith-1.5:35b` voor. Als het totale tijdbudget verstrijkt, vraagt het u een modelnaam in te voeren in **Model**. Als het verzoek om de modellijst mislukt, vraagt het u Ollama te starten en opnieuw te verzenden. Als een chatverzoek mislukt na automatische selectie, vermeldt de foutmelding het `automatic model` dat is gekozen.

Stel deze omgevingsvariabelen in vóór `ollama serve`:

| Variabele | Effect |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Wijzigt de poort. De client zou `http://127.0.0.1:11500/v1` nodig hebben. Het paneel heeft nog geen veld voor het eindpunt; behoud voor CamCraft het standaardadres. |
| `OLLAMA_HOST=0.0.0.0:11434` | Stelt de server open voor andere computers. Iedereen op dat netwerk kan hem gebruiken. Het lokale paneel van CamCraft maakt alleen verbinding met loopback; het kan nog geen verbinding maken met een externe GPU-server. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Geeft de gereedschapslijst meer contextruimte. Gebruik dit als de computer genoeg geheugen heeft. Een kleine context kan de gereedschappen afkappen. |
| `OLLAMA_KEEP_ALIVE=30m` | Houdt het model geladen tussen berichten. Zo hoeft het niet bij elke Send opnieuw te worden geladen. |

Met **Offline local (Ollama)** vraagt CamCraft bij elke **Send** aan Ollama wat het genoemde model kan. Een model met gereedschappen wijzigt het project. Een model zonder gereedschappen stelt wijzigingen voor, en u bevestigt elke wijziging. Een model dat niet kan chatten, wordt geweigerd, met vermelding van de naam ervan. **Local Prompt-JSON** vraagt altijd om bevestiging vóór elke bewerking van het document. **Local Q&A (Read-Only)** voert geen gereedschappen uit en toont een banner. Deze twee behouden hun modus voor elk Ollama-model.

De lokale set gereedschappen bevat `rename_operation`, `edit_tool` en `set_work_material`. Een lokaal model kan daardoor een bewerking hernoemen, een gereedschap wijzigen en het werkstukmateriaal instellen. Deze gereedschappen behouden hun gebruikelijke controles, bevestiging en ongedaan maken.

**Offline only** staat in **Settings > AI** en wordt opgeslagen in de voorkeuren van de app. Het blokkeert cloudpresets voordat een verzoek de app verlaat. De HTTP-client beperkt de verbinding bovendien tot loopback-eindpunten. Het configureert geen externe agent: stel het model en het netwerkbeleid van die agent afzonderlijk in.

### Andere lokale runtimes: huidige beperking

De providerbibliotheek definieert deze eindpunten:

| Runtime | Eindpunt | Beperking bij het instellen in het meegeleverde paneel |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Het basisadres van de runtime is http://127.0.0.1:8888. Er is geen selecteerbare preset in het paneel. |
| LM Studio | http://localhost:1234/v1 | Er is geen selecteerbare preset in het paneel. |
| llama-server | http://127.0.0.1:8080/v1 | De preset van de bibliotheek voor het aanroepen van gereedschappen verwacht dat de runtime met **--jinja** wordt gestart. Er is geen selecteerbare preset in het paneel. |

Het paneel heeft geen veld voor het eindpunt. Alle drie de lokale keuzes in het paneel maken verbinding met Ollama. Door Unsloth Studio, LM Studio of llama-server te starten, maakt het paneel er nog geen verbinding mee. In deze versie is er geen ondersteunde configuratie van het paneel voor deze runtimes. Gebruik een compatibele externe MCP-agent als die uw runtime ondersteunt. Configureer die verbinding in de externe agent. De vlag **--jinja** hoort bij llama-server, niet bij CamCraft.

### Wat een Native-chatbeurt verzendt

In de Native-modus verzendt elke beurt de gereedschapslijst en een korte systeemprompt van drie delen: de gedeelde MCP-regels (de tekst die `camcraft-cli mcp prompt` afdrukt), de regels van de chat en één regel over het geopende document. De chatregels zeggen dat `params` één plat object is dat nooit in de soortnaam wordt ingepakt, dat `source` `"stock"` is of een model- of profielnaam uit het document, dat `edit_operation` moet worden gebruikt in plaats van verwijderen en toevoegen, en dat u om toestemming moet worden gevraagd vóór een verwijdering. De documentregel noemt de eenheden, modellen, profielen, gereedschappen en bewerkingen (de bewerkingen met hun soorten), hoogstens twintig namen in elke lijst en dan "and N more (see get_job)". De prompt is beperkt tot 4,000 (vierduizend) tekens, omdat hij met elk verzoek meegaat. Met deze namen hoeft een model minder namen en parametervormen te raden. De modi Prompt-JSON en Read-Only zijn niet gewijzigd.

Bij **Offline local (Ollama)** volgt de modus van een beurt het model. Voordat de worker de gereedschapspayload opbouwt, en zolang de preset geen modus vastlegt, vraagt hij Ollama eenmaal per beurt naar het model: een model met gereedschappen krijgt Native, en een chatmodel zonder gereedschappen krijgt Prompt-JSON. Een fout bij deze controle stopt de beurt, en een model dat niet kan chatten, wordt geweigerd, met vermelding van de naam ervan. **Local Prompt-JSON** en **Local Q&A (Read-Only)** behouden hun eigen modus, en de controle selecteert nooit alleen-lezen. De providerlijst heeft één OpenAI-rij, **OpenAI (ChatGPT models)**.

### Externe MCP-servers in de voorkeuren

Het voorkeurenbestand kan externe MCP-servers vermelden in `externalMcpServers`. Elk item heeft een `id` (de naamruimte van zijn gereedschappen, die dan als `<id>__<tool>` worden aangeduid), een `command` dat rechtstreeks zonder shell wordt gestart, de bijbehorende `args`, en `enabled`, dat standaard uit staat; CamCraft start alleen een item met `enabled: true`. CamCraft heeft er een stdio-client voor, maar er is geen instellingenpagina voor en het chatpaneel gebruikt ze nog niet. Het onderliggende proces krijgt een gewiste omgeving: alleen een korte lijst namen wordt doorgegeven (PATH, HOME, USER, LANG, de tijdelijke map en het beeldscherm, met hun Windows-equivalenten), plus de namen die het item in `passEnv` vermeldt. `passEnv` bevat alleen namen van variabelen, nooit waarden. Een opdrachtregel die een geheim lijkt te bevatten, wordt geweigerd. Een item mag ook `trustedHash`, `allowCloudData` en `allowReadOnlyAuto` bevatten; CamCraft slaat ze op en doet er nog niets mee. Een item dat CamCraft weigert, wordt weggelaten uit de lijst die CamCraft gebruikt, met een opmerking wanneer de voorkeuren worden geladen. Het bestand behoudt de tekst van het item, ongewijzigd, totdat u de lijst zelf bewerkt.

## Een externe agent verbinden

Volg [Een MCP-client instellen](@/guide/automate/mcp.md#setting-up-an-mcp-client) voor de paden van de geïnstalleerde uitvoerbare bestanden en volledige headless- of attached-voorbeelden voor Claude Code, Claude Desktop, Codex CLI en Cursor. Die pagina legt ook uit hoe het zit met configuratiebestanden, aanhalingstekens, herstarten en verbindingsfouten. Andere clients, zoals Gemini CLI of Antigravity CLI, hebben ondersteuning voor lokale stdio-MCP nodig; gebruik hun actuele configuratie-instructies met dezelfde bridge.

Kies de modus **attached** voor een opgave die u kunt volgen. De configuratie start `camcraft-ui --mcp-port 7777`, daarna start de client `camcraft-cli mcp --connect 127.0.0.1:7777` met de geïnstalleerde paden. De agent deelt het geopende document en de geschiedenis voor ongedaan maken ervan. De headless-modus houdt een apart document bij, niet het document in het venster. Bevestig de verbinding met de [eerste controle](#first-check) voordat er iets in het document wordt gewijzigd. De app luistert alleen op loopback en bedient één client tegelijk. Verbreek de verbinding van de eerste client voordat u een andere koppelt. De verbinding met een inactieve client wordt verbroken na vijf minuten zonder volledig verzoek.

### Headless scripting

Voor een onafhankelijk document zonder appvenster registreert u dezelfde server met alleen het argument **mcp**, of start u:

```text
camcraft-cli mcp
```

De server leest één JSON-RPC-bericht per regel van de standaardinvoer. Hij schrijft protocolantwoorden naar de standaarduitvoer. Een script moet het proces gedurende de hele opgave actief houden, verzoeken op volgorde verzenden en elk antwoord controleren voordat het een afhankelijk verzoek verzendt.

Initialiseer de sessie, verzend de initialized-melding en vraag dan het actuele schema op:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

De onderstaande voorbeelden zijn afzonderlijke `tools/call`-verzoeken. Een externe agent doet ze normaal gesproken voor u. Een headless-script kan ze rechtstreeks verzenden. De headless-modus heeft geen bevestigingsvraag in een paneel, dus de bediener van het script moet de bestandspaden en het posten zelf beheren. Sla het project op voordat het proces eindigt als u het document ervan wilt behouden.

## Vier uitgewerkte CAM-taken

Gebruik voor dit voorbeeld een STEP-beugel met een vlakke pocketbodem. Controleer de eenheden, uitlijning en afmetingen voordat u begint. Het ruwe materiaal in het voorbeeld is 100 × 60 × 25 mm, gecentreerd in XY, van Z=0 tot Z=25. Het moet uw werkelijke stuk omsluiten. Pas deze afmetingen en het werkstukcoördinatenstelsel (WCS) aan uw onbewerkte stuk en werkstukhouder aan. Gebruik een nieuw document voor de oefening.

Elk JSON-blok hieronder is een afzonderlijk verzoek. Vervang het modelpad, de catalogusnaam en de kenmerk-ID door echte waarden uit uw sessie. De verzoeken tonen de argumenten van het gereedschap; ze beweren niet dat een bepaalde beugel, frees of machine veilig is.

## 1. Een model importeren en een opspanning en ruwmateriaal aanmaken

Prompt in het paneel: “Importeer bracket.step als bracket. Maak een opspanning met de naam Top. Stel een blok ruwmateriaal in van 100 bij 60 bij 25 mm. Leg de oorsprong van het werkstuk in het midden van de bovenkant van dat blok. Laat mij het resultaat zien en stop voordat u een bewerking toevoegt.”

Het importeren vraagt om toegang tot het bestand. Controleer het pad en kies **Allow**, of **Deny** als het niet klopt.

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

Controleer in het venster de actieve opspanning, de plaatsing van het model, het ruwmateriaal en het werkstukcoördinatenstelsel (WCS). Een gedeclareerde opspanning wordt actief. Opdrachten voor ruwmateriaal en WCS werken op die opspanning. Een andere positie van het model vereist een andere plaatsing van het ruwmateriaal of een andere uitlijning; de afmetingen van het blok alleen lijnen het werkstuk niet uit.

## 2. Een pocket frezen op een gekozen vlak, gereedschapsbanen genereren en waarschuwingen lezen

Kies de vlakke bodem van de pocket in de viewport. Vink **Attach selection** aan voordat u dit verzendt: “Voeg op dit vlak een 2D Pocket toe met de naam Pocket floor. Gebruik een geschikte vingerfrees uit de catalogus. Genereer de bewerking, verifieer ze en meld elke waarschuwing. Niet posten.”

Lees de werkelijke selectie uit en bekijk de beschikbare gereedschappen en parameters:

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

Gebruik een echte catalogusnaam van een frees die in de pocket past. De weergegeven bewerking **2D Pocket** gebruikt het type **Pocket**. Controleer de huidige parameters ervan in de teruggegeven lijst met bewerkingen.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Kopieer **model** en **id** van het geselecteerde vlak uit **geometry_picks**. U kunt ook de regel van het overeenkomstige vlak uit `list_features` gebruiken. Vervang de ID hieronder; raad er nooit een. Kopieer geen weergegeven **name** naar het ID-veld. De headless-modus heeft geen selectie in de viewport, gebruik dus de kenmerkenlijst en controleer vóór het genereren de bedoelde geometrie.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Lees elk item in **findings**: **op**, **move**, **kind**, **message** en **blocks_post**. Bevindingen op programmaniveau hoeven geen bewerking of beweging te hebben. Een gereedschapsaanroep die met succes is voltooid, bewijst niet dat het programma veilig is. Los blokkerende bevindingen op en controleer het verloop van de gegenereerde baan over het werkstuk. Zie [Een weigering lezen](@/guide/reference/refusals.md).

## 3. Een parameter wijzigen en de beurt ongedaan maken

Lees eerst `get_job` en het parameterschema van het type. Noteer de huidige voeding. Vraag in een afzonderlijke beurt in het paneel: “Wijzig de voeding van Pocket floor in 300 mm/min. Breng geen andere wijziging aan. Vertel mij de vorige en de nieuwe waarde.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Controleer de nieuwe waarde en de status verouderd. Kies **Undo Turn** bij die voltooide beurt om de wijzigingen ervan in één keer terug te draaien. Deze knop is alleen beschikbaar zolang de wijzigingen van de beurt de laatste items in de geschiedenis zijn. Een latere handmatige wijziging schakelt de knop uit; verwacht niet dat hij later werk overschrijft. Lees de job opnieuw uit om de oorspronkelijke voeding te bevestigen.

Voor een externe agent draait `undo` de laatste opdracht terug, niet een benoemde chatbeurt. In dit voorbeeld met één wijziging herstelt één aanroep de voeding:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Verzend die aanroep niet ook nog nadat u **Undo Turn** hebt gebruikt. Dat zou een eerdere opdracht ongedaan maken. Genereer en verifieer opnieuw na een parameterwijziging of het ongedaan maken, telkens wanneer de bewerking verouderd is.

## 4. Een programma verifiëren en G-code posten met bevestiging in het paneel

Kies eerst de juiste machine en de juiste post voor de werkelijke besturing. Gebruik de pagina's voor opspanning en machine om de slag, gereedschappen, gereedschapshouders, werkstukhouders, nulpuntverschuiving en limieten te controleren. Ook wijzigingen aan de machine vereisen goedkeuring. Gebruik niet een toevallig handige post alleen om een weigering te laten verdwijnen.

Prompt in het paneel: “Genereer de job opnieuw en verifieer het hele programma. Leg elke bevinding uit. Als het slaagt, stel dan voor om bracket.nc te schrijven met de post die ik heb geselecteerd. Wacht op mijn bevestiging.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Controleer het resultaat **ok** voor het hele programma, de **gate**-problemen en de **findings**. Los eerst alle blokkerende bevindingen op. Het volgende voorbeeld gebruikt Fanuc alleen als dat overeenkomt met de gekozen machine en besturing; vervang het anders door de juiste naam van een ingebouwde post of door het juiste .cps-pad.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Het paneel toont **Confirmation required**, het gereedschap en de argumenten ervan. Controleer de bestemming en de post. **Allow** staat dit verzoek toe; **Deny** weigert het. Posten vereist in de actieve app altijd goedkeuring. Goedkeuring omzeilt de postcontrole niet. Een verouderde bewerking, een ongewenste insnijding, een botsing of een overschreden machinelimiet leidt nog steeds tot weigering van de uitvoer.

Controleer de teruggegeven bestandspaden. Bekijk het NC-programma in de G-code-viewer en beproef het op de machine volgens de normale procedure van de werkplaats voordat u gaat verspanen. Zie [Posten](@/guide/check-and-post/posting.md).

## Privacy en probleemoplossing

Cloudverzoeken sturen de prompt, de beschrijvingen van de gereedschappen, het gesprek en de resultaten van de gereedschappen naar de geselecteerde provider. Een model kan via zijn gereedschappen details van het document lezen. Gebruik een cloudprovider alleen voor gegevens die u ernaartoe mag sturen. **Attach selection** is opt-in. **Attach screenshot** is uitgeschakeld omdat het vastleggen van de viewport niet beschikbaar is. De modus Offline only regelt het transport binnen de app, niet andere programma's of hun netwerkactiviteit.

| Symptoom | Wat u moet controleren |
|---|---|
| Een model kan geen gereedschappen aanroepen | CamCraft gebruikt voorgestelde wijzigingen voor een Ollama-model zonder gereedschappen, en u bevestigt elke wijziging. Kies een model met gereedschappen om ze rechtstreeks uit te voeren. |
| Een klein contextvenster verliest eerdere details | Werk in korte beurten met één taak. Vraag opnieuw om de huidige job en controleer de antwoorden van de gereedschappen. Beschouw een onvolledig antwoord niet als een voltooide wijziging. |
| Een fout ‘verbinding geweigerd’ of “could not be reached” (niet bereikbaar) | Start eerst de lokale runtime of de listener van de app. Controleer de exacte host en poort. De lokale presets van het paneel hebben Ollama op poort 11434 nodig. De MCP-bridge gebruikt de aparte poort van de app, 7777 in deze handleiding. |
| HTTP 401 of 403, of een afgewezen sleutel | Controleer de genoemde omgevingsvariabele of het account in de sleutelhanger, de toegang tot de provider en de model-ID. Een verouderde sleutel in de omgeving heeft voorrang op de sleutelhanger. Start opnieuw nadat u de startomgeving hebt gewijzigd. Plak de sleutel niet in het gesprek. |
| “offline-only mode blocks cloud provider” (de modus Offline only blokkeert de cloudprovider) | Kies een lokale preset, of vink Offline only alleen uit als gebruik van de cloud de bedoeling is. |
| Een gereedschap wordt geweigerd | Lees de genoemde reden en controleer het huidige document. Een mislukte gereedschapsaanroep is geen geslaagde wijziging. |
| Een live agent kan geen project openen | Open het zelf met File > Open. Live sessies weigeren het document te vervangen via `open_project`. |

Sommige leesgereedschappen, zoals `list_features`, accepteren `compact` om de antwoorden klein te houden, en lokale modellen krijgen een kleinere kernset van gereedschappen. Deze handleiding beschrijft de bedieningselementen, vlaggen en gereedschappen die zijn uitgebracht.

<a id="first-check"></a>

## Eerste controle

Controleer bij een externe client eerst de status van de CamCraft-server en de lijst met gereedschappen in die client. Het opvragen van de gereedschappen (`tools/list`) vereist geen modelverzoek of betaalde aanroep van een provider. Als u een prompt aan een agent gebruikt, kan de provider ervan dat gesprek in rekening brengen:

> Gebruik alleen de CamCraft-server. Geef een lijst van de gereedschappen ervan en roep daarna `list_operation_types` aan met `{}`. Meld de beschikbare bewerkingstypen. Niet importeren, wijzigen, genereren, opslaan of posten.

Geslaagd betekent een niet-lege lijst met gereedschappen en een resultaat met bewerkingstypen, parameters en standaardwaarden, niet alleen dat het model zegt dat het verbonden is. Roep in de modus attached ook `get_job` aan en vergelijk de opspanning ervan met het geopende venster. Dit is alleen-lezen. In de headless-modus is een lege, onafhankelijke job normaal. Geen van beide controles bewijst dat een verspaningsprogramma veilig is. Gebruik bij storingen [Verbindingsdiagnose](@/guide/automate/mcp.md#connection-diagnostics). Gebruik voor het paneel in de app de alleen-lezen prompt voor de huidige job in de bovenstaande instelling van de provider; de configuratie van de externe client configureert AI Chat niet.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
