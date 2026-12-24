+++
title = "Använda AI med CamCraft"
description = "Konfigurera AI Chat eller en extern MCP-agent, skapa ett CAM-jobb, ångra ändringar och bekräfta postprocessning."
weight = 3
aliases = ["guide/ai/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Använd **AI Chat** för en modell inuti appen, eller anslut en extern MCP-agent till det öppna fönstret. Båda använder dokumentkommandona och säkerhetskontrollerna. Ett svar från AI är ett förslag. Granska dess verktygskort, geometri och verktygsbanor innan du godkänner ett program.

## Ställa in panelen i appen

Använd den inbyggda skrivbordsappen. Öppna **View > Panels > AI Chat**. Välj **Provider**, välj en modell i **Choose model** eller skriv dess namn i **Model**, och skriv i **Prompt**. Välj **Send** för att starta en omgång. **Cancel** stoppar fortsatt arbete; granska de slutförda verktygskorten efteråt.

### Molnleverantörer

En API-nyckel är en hemlighet som låter CamCraft använda ditt konto hos leverantören. Håll den hemlig, precis som ett lösenord. Skriv inte in den i en prompt i chatten eller i en projektfil. Användning av molntjänsten kan kosta pengar, separat från ett chattabonnemang.

Välj en molnbaserad **Provider** och välj sedan **Set API key...**. Klistra in nyckeln i lösenordsfältet och välj **Save key** (eller **Cancel key entry** för att stänga utan att spara). CamCraft lagrar nyckeln i operativsystemets nyckelring. Fältet töms när du har sparat, avbrutit eller bytt leverantör. CamCraft visar aldrig den lagrade nyckeln. Använd **Set API key...** igen för att byta ut den.

Statusen visas när du väljer en leverantör. **Ready (key from keychain)** eller **Ready (key from environment; overrides the keychain)** betyder att CamCraft har hittat en nyckel. Det bevisar inte att nyckeln fungerar eller att kontot har krediter. **No key - Set API key...** betyder att du måste lägga till en nyckel. **Test** är inaktiverad tills CamCraft hittar en nyckel. Välj **Test** för att kontrollera åtkomsten med en liten förfrågan till den valda modellen. CamCraft tar bort mellanslag runt texten i **Model**. Ett tomt **Model** använder leverantörens standardmodell och visar dess ID som ledtext i fältet. Resultatet anger vilken modell som testades. Om du redigerar **Model** efter ett test visar statusen `Model changed. Click Test to test this model.`. Öppna **API key help** i panelen för länkar om leverantörens nycklar, fakturering och utgiftsgränser. Ett misslyckat test visar orsaken (till exempel en avvisad nyckel, en okänd modell, fakturering, en anropsgräns eller nätverket), modellen och värddatorn, vad du kan prova och leverantörens feltext. Nyckeln visas aldrig. Appens logg får samma text, så att du kan bifoga den i en felrapport. Leverantören kan debitera denna förfrågan. Avmarkera **Offline only** i **Settings > AI** före ett test mot molnet. **Remove** raderar endast posten i nyckelringen. Den återkallar inte nyckeln hos leverantören och tar inte bort någon miljövariabel.

#### Skaffa en nyckel från Anthropic

1. Logga in på [Anthropics konsol](https://platform.claude.com/settings/keys) och öppna sedan **Settings > API keys**.
2. Välj **Create key**. Ge den ett namn, till exempel **CamCraft on my Mac**. Det hjälper dig att senare återkalla bara denna nyckel. Om konsolen frågar **Where does your code run?**, välj **Somewhere else - Use an API key**. De andra alternativen ger ingen nyckel.
3. Kopiera nyckeln direkt. Den börjar med `sk-ant-`, och konsolen visar den bara en gång.
4. Klistra in den i **Set API key...** i CamCraft och spara den.
5. Håll den hemlig. Radera den på samma sida för API-nycklar för att återkalla den.
6. Kontrollera [faktureringen](https://platform.claude.com/settings/billing) och [utgiftsgränserna](https://platform.claude.com/settings/spend-limits) före användning. Förfrågningar till molnet förbrukar krediter.

Se Anthropics [instruktioner för API-nycklar](https://platform.claude.com/docs/en/get-api-key).

#### Skaffa en nyckel från OpenAI

1. Logga in på [OpenAIs sida för API-nycklar](https://platform.openai.com/api-keys).
2. Skapa en hemlig nyckel. Ge den ett namn, till exempel **CamCraft on my Mac**.
3. Kopiera den direkt. Spara den hemliga nyckeln när sidan visar den.
4. Klistra in den i **Set API key...** i CamCraft och spara den.
5. Håll den hemlig. Radera den på samma sida för API-nycklar för att återkalla den.
6. Kontrollera [API-faktureringen](https://platform.openai.com/settings/organization/billing/overview) och [gränserna](https://platform.openai.com/settings/organization/limits) före användning. Ett ChatGPT-abonnemang ger inga API-krediter.

#### Skaffa en nyckel för Gemini

Ett abonnemang på Gemini-appen inkluderar ingen API-nyckel. Skapa nyckeln i Google AI Studio med ditt Google-konto.

1. Logga in på [Google AI Studio](https://aistudio.google.com/api-keys).
2. Skapa en API-nyckel för ditt Google Cloud-projekt. Ge den ett namn som identifierar denna dator.
3. Kopiera nyckeln och håll den hemlig.
4. Klistra in den i **Set API key...** i CamCraft och spara den.
5. Radera nyckeln på samma sida för API-nycklar för att återkalla den.
6. Läs om [fakturering för Gemini API](https://ai.google.dev/gemini-api/docs/billing). Kontrollera projektets fakturering och kvoter före användning.

#### Nycklar i miljövariabler och val av modell

| Val av leverantör | Autentiseringsuppgift | Standardmodell | Konfiguration |
|---|---|---|---|
| Anthropic (moln) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Välj denna förinställning för att använda standardmodellen, eller välj eller skriv ett annat ID för en Claude-modell i **Model**. |
| OpenAI (ChatGPT-modeller) | OPENAI_API_KEY | `gpt-6.2-sol` | Använder Responses API. En modell som endast stöder Chat Completions kan inte användas. |
| Gemini (moln) | GEMINI_API_KEY | `gemini-4-hydrogen` | Välj denna förinställning för att använda standardmodellen, eller välj eller skriv ett annat ID för en Google Gemini-modell. |

Avmarkera **Offline only** i **Settings > AI** för att använda en molnleverantör. Skicka en förfrågan som bara läser: ”Läs det aktuella jobbet och tala om vilken uppställning som är aktiv. Ändra ingenting.” Kontrollera att den uppställning som returneras stämmer med Browser.

Appen läser först miljövariabeln, om den inte är tom, och sedan operativsystemets nyckelring. En nyckel i miljövariabeln har företräde framför en lagrad nyckel, även en ersättningsnyckel som du sparar. Ta bort variabeln från appens startmiljö för att använda den lagrade nyckeln. Starta om appen när du har ändrat dess startmiljö. En app som startas från Dock får normalt inte variabler från ditt skal.

Tjänsten i nyckelringen är **camcraft-ai**. Kontona är **anthropic**, **openai** och **gemini**. Den inbyggda lagringen använder macOS Keychain, Windows Credential Manager eller freedesktop Secret Service på Linux. Om åtkomsten till nyckelringen misslyckas anger CamCraft felet vid namn. Nycklar lagras inte i CAM-projektet eller i inställningsfilen.

#### Operativsystemets frågor om behörighet till nyckelringen

Vid första **Send** efter att du har lagrat en nyckel kan macOS meddela att CamCraft vill använda konfidentiell information som är lagrad i **camcraft-ai**. Det kan begära lösenordet till nyckelringen **login**. Det är normalt ditt inloggningslösenord på Mac. Ange det i frågerutan från macOS, aldrig i CamCrafts nyckelfält. Välj **Always Allow** för att tillåta senare läsningar. **Allow** tillåter en enda läsning, så macOS kan fråga igen vid nästa **Send**. En kontroll av beredskapen eller **Test** kan också utlösa denna fråga.

CamCraft är inte kodsignerat. Efter en uppdatering kan macOS fråga igen eftersom programmet har ändrats. Detta är väntat.

Windows lagrar nyckeln i **Credential Manager**. Windows kan be om tillåtelse eller autentisering av kontot, eller tillåta åtkomst utan att fråga. Linux använder **Secret Service**, till exempel en nyckelring i skrivbordsmiljön. Skrivbordsmiljön kan be dig att låsa upp nyckelringen eller godkänna åtkomsten. Om ingen Secret Service är tillgänglig meddelar CamCraft att lagringen inte är tillgänglig.

### Ollama och läget för enbart offline

Installera Ollama från [nedladdningssidan](https://ollama.com/download) och starta det sedan. Följ [snabbstarten](https://docs.ollama.com/quickstart) för att installera en modell. Kör till exempel `ollama pull ornith-1.5:35b` i Terminal. Välj en modell som ryms i datorns minne.

Ollama körs på http://localhost:11434. Panelen använder dess OpenAI-kompatibla ändpunkt på http://localhost:11434/v1. CamCraft startar inte Ollama. Starta först Ollama-appen eller kör `ollama serve`. Om Ollama-appen finns i menyraden körs servern redan. Om appen inte körs, starta servern med `ollama serve`. Kontrollera den med `curl http://localhost:11434/api/version` eller `ollama list`. På Linux kontrollerar `systemctl status ollama` den installerade tjänsten. Statusen anger en otillgänglig server eller en modell som inte är installerad innan du skickar en prompt. Så länge servern är otillgänglig kontrollerar CamCraft den igen var 5 sekund. **Test** visar **Testing...** och sedan ett godkänt eller underkänt resultat. Starta Ollama om servern är otillgänglig. Om modellen saknas, installera exakt den modell som anges i **Model** och välj sedan **Test** igen.

1. Välj **Offline local (Ollama)** (eller **Local Prompt-JSON** eller **Local Q&A (Read-Only)**).
2. Lämna **Model** tomt (`Automatic: installed tool-capable model`), välj en installerad modell i **Choose model** eller skriv dess exakta namn i **Model**. Välj **Get Ollama models** för att bläddra i Ollamas bibliotek, eller öppna **Ollama setup** för länkar till nedladdning och installation.
3. Markera **Offline only** i **Settings > AI**. AI Chat har en länk dit.
4. Skicka den skrivskyddade begäran ovan.

När **Model** är tomt i en lokal förinställning anropar **Send** `GET /api/tags` och kontrollerar varje installerad modell med `POST /api/show`, i den ordning servern anger dem. CamCraft väljer den första installerade modellen som har stöd för verktyg och behåller samtidigt den valda förinställningens bekräftelseläge. Ett uttryckligt angivet namn i **Model** står kvar så som det skrevs in och ersätts aldrig automatiskt. Om förmågekontrollen av en modell misslyckas kontrollerar CamCraft de återstående installerade modellerna. Sökningen avbryts efter 5 s per begäran och 20 s totalt. När sökningen har kontrollerat alla installerade modeller utan att hitta någon med verktygsstöd meddelar CamCraft varför och föreslår `ollama pull ornith-1.5:35b`. Om den totala tidsgränsen går ut ombeds du att ange ett modellnamn i **Model**. Om begäran om modellistan misslyckas ombeds du att starta Ollama och skicka igen. Om en chattbegäran misslyckas efter automatiskt val anger felmeddelandet vilken `automatic model` som valdes.

Ställ in dessa miljövariabler före `ollama serve`:

| Variabel | Effekt |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Ändrar porten. Klienten skulle då behöva `http://127.0.0.1:11500/v1`. Panelen har ännu inget fält för ändpunkten; behåll standardadressen för CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Gör servern åtkomlig för andra datorer. Alla på det nätverket kan använda den. CamCrafts lokala panel ansluter bara till loopback; den kan ännu inte ansluta till en fjärransluten GPU-server. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Ger verktygslistan mer kontextutrymme. Använd den om datorn har tillräckligt med minne. En liten kontext kan kapa bort delar av verktygen. |
| `OLLAMA_KEEP_ALIVE=30m` | Håller modellen laddad mellan meddelandena. Då behöver den inte laddas om vid varje Send. |

Med **Offline local (Ollama)** frågar CamCraft vid varje **Send** Ollama vad den angivna modellen kan göra. En modell med verktygsstöd ändrar projektet. En modell utan verktygsstöd föreslår ändringar, och du bekräftar var och en. En modell som inte kan chatta avvisas, och meddelandet anger modellens namn. **Local Prompt-JSON** frågar alltid före varje ändring i dokumentet. **Local Q&A (Read-Only)** kör inga verktyg och visar en banderoll. Dessa två behåller sitt läge för alla Ollama-modeller.

I den lokala verktygsuppsättningen ingår `rename_operation`, `edit_tool` och `set_work_material`. En lokal modell kan därför byta namn på en operation, redigera ett verktyg och ange arbetsstyckets material. För dessa verktyg gäller de vanliga kontrollerna, bekräftelsen och möjligheten att ångra.

**Offline only** finns i **Settings > AI** och sparas i appens inställningar. Det spärrar molnförinställningar innan en begäran lämnar appen. HTTP-klienten begränsar dessutom anslutningen till loopback-ändpunkter. Det konfigurerar inte en extern agent: ställ in agentens modell och nätverkspolicy separat.

### Andra lokala körmiljöer: nuvarande begränsning

Leverantörsbiblioteket definierar dessa ändpunkter:

| Körmiljö | Ändpunkt | Begränsning för konfiguration i den levererade panelen |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Körmiljöns basadress är http://127.0.0.1:8888. Det finns ingen valbar förinställning i panelen. |
| LM Studio | http://localhost:1234/v1 | Det finns ingen valbar förinställning i panelen. |
| llama-server | http://127.0.0.1:8080/v1 | Bibliotekets förinställning för verktygsanrop förutsätter att körmiljön startas med **--jinja**. Det finns ingen valbar förinställning i panelen. |

Panelen har inget fält för ändpunkten. Alla tre lokala alternativ i panelen ansluter till Ollama. Att starta Unsloth Studio, LM Studio eller llama-server får inte panelen att ansluta till dem. I den här versionen finns ingen konfiguration i panelen som stöds för dessa körmiljöer. Använd en kompatibel extern MCP-agent om den har stöd för din körmiljö. Konfigurera den anslutningen i den externa agenten. Flaggan **--jinja** hör till llama-server, inte till CamCraft.

### Vad en chattomgång i Native-läget skickar

I Native-läget skickar varje omgång verktygslistan och en kort systemprompt i tre delar: de gemensamma MCP-reglerna (texten som `camcraft-cli mcp prompt` skriver ut), reglerna för chatten och en rad om det öppna dokumentet. Chattreglerna säger att `params` är ett enda platt objekt som aldrig omsluts av typnamnet, att `source` är `"stock"` eller namnet på en modell eller profil i dokumentet, att `edit_operation` ska användas i stället för att ta bort och lägga till, och att du ska tillfrågas före en borttagning. Dokumentraden anger enheter, modeller, profiler, verktyg och operationer (operationerna med sina typer), högst tjugo namn i varje lista och därefter "and N more (see get_job)". Prompten är begränsad till 4,000 (fyra tusen) tecken eftersom den följer med i varje begäran. Med dessa namn behöver en modell gissa färre namn och parameterstrukturer. Lägena Prompt-JSON och Read-Only har inte ändrats.

Med **Offline local (Ollama)** följer läget för en omgång modellen. Innan arbetsprocessen bygger verktygsdelen av begäran, och så länge förinställningen inte låser ett läge, frågar den Ollama om modellen en gång för varje omgång: en modell med verktygsstöd får Native, och en chattmodell utan verktygsstöd får Prompt-JSON. Ett fel i den förfrågan stoppar omgången, och en modell som inte kan chatta avvisas, och meddelandet anger modellens namn. **Local Prompt-JSON** och **Local Q&A (Read-Only)** behåller sitt eget läge, och förfrågan väljer aldrig det skrivskyddade läget. Leverantörslistan har en enda OpenAI-rad, **OpenAI (ChatGPT models)**.

### Externa MCP-servrar i inställningarna

Inställningsfilen kan lista externa MCP-servrar i `externalMcpServers`. Varje post har ett `id` (namnrymden för dess verktyg, som då får formen `<id>__<tool>`), ett `command` som startas direkt utan skal, dess `args` och `enabled`, som är av som standard; CamCraft startar bara en post med `enabled: true`. CamCraft har en stdio-klient för dem, men det finns ingen inställningssida för dem och chattpanelen använder dem inte än. Underprocessen får en rensad miljö: bara en kort lista med namn släpps igenom (PATH, HOME, USER, LANG, mappen för tillfälliga filer och bildskärmen, med motsvarigheterna i Windows), plus de namn som posten listar i `passEnv`. `passEnv` innehåller bara variabelnamn, aldrig värden. En kommandorad som verkar innehålla en hemlighet avvisas. En post kan också innehålla `trustedHash`, `allowCloudData` och `allowReadOnlyAuto`; CamCraft sparar dem men agerar inte på dem än. En post som CamCraft avvisar utelämnas ur den lista som CamCraft använder, med ett meddelande när inställningarna läses in. Filen behåller postens text oförändrad tills du själv redigerar listan.

## Anslut en extern agent

Följ [Konfigurera en MCP-klient](@/guide/automate/mcp.md#setting-up-an-mcp-client) för sökvägarna till de installerade programfilerna och fullständiga exempel i headless- eller attached-läge för Claude Code, Claude Desktop, Codex CLI och Cursor. Den sidan förklarar också konfigurationsfiler, citattecken, omstarter och anslutningsfel. Andra klienter, till exempel Gemini CLI eller Antigravity CLI, behöver stöd för lokal MCP via stdio; följ deras aktuella konfigurationsanvisningar med samma brygga.

Välj läget **attached** för ett jobb som du kan följa. Konfigurationen startar `camcraft-ui --mcp-port 7777`, och sedan startar klienten `camcraft-cli mcp --connect 127.0.0.1:7777` med de installerade sökvägarna. Agenten delar det öppna dokumentet och dess ångringshistorik. Headless-läget har ett separat dokument, inte det som finns i fönstret. Bekräfta anslutningen med [den första kontrollen](#first-check) före en ändring. Appen lyssnar bara på loopback och betjänar en klient åt gången. Koppla från den första klienten innan du ansluter en annan. En inaktiv klient kopplas från efter fem minuter utan en fullständig begäran.

### Skript i headless-läge

För ett fristående dokument utan appfönster, registrera samma server med enbart argumentet **mcp**, eller starta:

```text
camcraft-cli mcp
```

Servern läser ett JSON-RPC-meddelande per rad från standard input. Den skriver protokollsvaren till standard output. Ett skript måste hålla processen igång under hela jobbet, skicka begäranden i ordning och kontrollera varje svar innan det skickar en begäran som beror på det.

Initiera sessionen, skicka meddelandet initialized och begär sedan det aktuella schemat:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Exemplen nedan är enskilda `tools/call`-begäranden. En extern agent skapar dem normalt åt dig. Ett skript i headless-läge kan skicka dem direkt. Headless-läget har ingen bekräftelsefråga i panelen, så den som kör skriptet måste ha kontroll över filsökvägar och postprocessning. Spara projektet innan processen avslutas om du behöver behålla dess dokument.

## Fyra genomarbetade CAM-uppgifter

Använd ett STEP-fäste med en ficka med plan botten för det här exemplet. Kontrollera dess enheter, uppriktning och mått innan du börjar. Exemplets detaljämne är 100 × 60 × 25 mm, centrerat i XY, från Z=0 till Z=25. Det måste omsluta din verkliga detalj. Anpassa dessa mått och arbetsstyckskoordinatsystemet (WCS) till ditt ämne och din fixtur. Använd ett nytt dokument för övningen.

Varje JSON-block nedan är en separat begäran. Ersätt modellsökvägen, katalognamnet och geometrielementets ID med verkliga värden från din session. Begärandena visar verktygsargumenten; de intygar inte att ett visst fäste, en viss fräs eller en viss maskin är säker.

## 1. Importera en modell och skapa en uppställning och ett detaljämne

Prompt i panelen: ”Importera bracket.step som bracket. Skapa en uppställning med namnet Top. Ange ett lådformat detaljämne på 100 × 60 × 25 mm. Placera arbetsstyckets origo mitt på dess ovansida. Visa mig resultatet och stanna innan du lägger till en operation.”

Importen begär filåtkomst. Granska sökvägen och välj **Allow**, eller **Deny** om den är fel.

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

Kontrollera den aktiva uppställningen, modellens placering, detaljämnet och koordinatsystemet (WCS) i fönstret. En deklarerad uppställning blir aktiv. Kommandona för detaljämne och WCS verkar på den uppställningen. En annan modellposition kräver en annan placering av detaljämnet eller en annan uppriktning; enbart lådans mått riktar inte upp detaljen.

## 2. Fickfräs en vald yta, generera verktygsbanor och läs varningar

Välj fickans plana botten i modellvyn. Markera **Attach selection** innan du skickar: ”Lägg till en 2D Pocket med namnet Pocket floor på den här ytan. Använd en lämplig ändfräs från katalogen. Generera den, verifiera den och rapportera alla varningar. Posta inte.”

Läs det faktiska urvalet och granska de tillgängliga verktygen och parametrarna:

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

Använd ett verkligt katalognamn för en fräs som passar i fickan. Operationen som visas som **2D Pocket** använder typen **Pocket**. Bekräfta dess aktuella parametrar i den returnerade operationslistan.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Kopiera den valda ytans **model** och **id** från **geometry_picks**. Alternativt kan du använda raden för motsvarande yta från `list_features`. Ersätt ID:t nedan; gissa aldrig ett. Kopiera inte ett visningsnamn (**name**) till ID-fältet. Läget utan grafiskt gränssnitt har inget urval i modellvyn, så använd listan över geometrielement och granska den avsedda geometrin före genereringen.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Läs varje post i **findings**: **op**, **move**, **kind**, **message** och **blocks_post**. Anmärkningar på programnivå kan sakna operation eller rörelse. Att ett verktygsanrop slutfördes utan fel bevisar inte att programmet är säkert. Åtgärda blockerande anmärkningar och granska den genererade verktygsbanan över detaljen. Se [Att läsa en vägran](@/guide/reference/refusals.md).

## 3. Ändra en parameter och ångra omgången

Läs först `get_job` och parameterschemat för typen. Notera den aktuella matningen. Skriv i en separat omgång i panelen: ”Ändra matningen för Pocket floor till 300 mm/min. Gör ingen annan ändring. Ange det tidigare och det nya värdet.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Kontrollera det nya värdet och statusen som inaktuell. Välj **Undo Turn** på den slutförda omgången för att återställa alla dess ändringar tillsammans. Knappen är tillgänglig endast så länge omgångens ändringar fortfarande är de senaste posterna i historiken. En senare manuell ändring inaktiverar den; räkna inte med att den skriver över senare arbete. Läs jobbet igen för att bekräfta den ursprungliga matningen.

För en extern agent tar `undo` tillbaka det senaste kommandot, inte en namngiven chattomgång. I det här exemplet med en enda ändring återställer ett anrop matningen:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Skicka inte också det anropet efter att du har använt **Undo Turn**. Det skulle ångra ett tidigare kommando. Generera om och verifiera efter en parameterändring eller ångring när operationen är inaktuell.

## 4. Verifiera ett program och posta G-kod med bekräftelse i panelen

Välj först rätt maskin och postprocessor för det verkliga kontrollsystemet. Använd sidorna för uppställning och maskin för att granska rörelseområde, verktyg, verktygshållare, fixturer, nollpunktsförskjutning och gränser. Ändringar av maskinen kräver också godkännande. Använd inte en bekväm postprocessor bara för att få bort en vägran.

Prompt i panelen: ”Generera om jobbet och verifiera hela programmet. Förklara varje anmärkning. Om det godkänns, föreslå att bracket.nc skrivs med den postprocessor jag har valt. Vänta på min bekräftelse.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Kontrollera resultatet **ok** för hela programmet, problemen under **gate** och **findings**. Åtgärda först alla blockerande anmärkningar. Nästa exempel använder Fanuc endast när det stämmer med den valda maskinen och det valda kontrollsystemet; ersätt det annars med rätt namn på en inbyggd postprocessor eller sökvägen till rätt .cps-fil.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panelen visar **Confirmation required**, verktyget och dess argument. Granska målfilen och postprocessorn. **Allow** tillåter denna begäran; **Deny** avvisar den. Postning kräver alltid godkännande i den öppna appen. Godkännandet går inte förbi postningsspärren. En inaktuell operation, ett oavsiktligt skär in i detaljen, en kollision eller en överskriden maskingräns gör fortfarande att utdata vägras.

Kontrollera de returnerade sökvägarna. Granska NC-programmet i G-kodsvisaren och provkör det i maskinen enligt verkstadens normala rutin före bearbetning. Se [Postning](@/guide/check-and-post/posting.md).

## Integritet och felsökning

Molnbegäranden skickar prompten, verktygsbeskrivningarna, konversationen och verktygsresultaten till den valda leverantören. En modell kan läsa uppgifter om dokumentet via sina verktyg. Använd en molnleverantör endast för data som du får skicka till den. **Attach selection** måste du själv aktivera. **Attach screenshot** är inaktiverat eftersom det inte går att ta en bild av modellvyn. Offlineläget styr appens egen överföring, inte andra program eller deras nätverksaktivitet.

| Symptom | Vad du ska kontrollera |
|---|---|
| En modell kan inte anropa verktyg | CamCraft använder föreslagna ändringar för en Ollama-modell utan verktygsstöd, och du bekräftar var och en. Välj en modell med verktygsstöd för att köra dem direkt. |
| Ett litet kontextfönster tappar tidigare uppgifter | Arbeta i korta omgångar med en uppgift i taget. Be om det aktuella jobbet igen och granska verktygens svar. Betrakta inte ett ofullständigt svar som en slutförd ändring. |
| Ett fel om nekad anslutning eller ”could not be reached” | Starta först den lokala körmiljön eller appens lyssnare. Kontrollera exakt värd och port. Panelens lokala förval kräver Ollama på port 11434. MCP-bryggan använder appens separata port, 7777 i den här guiden. |
| HTTP 401 eller 403, eller en avvisad nyckel | Kontrollera den namngivna miljövariabeln eller kontot i nyckelringen, åtkomsten hos leverantören och modellens ID. En inaktuell nyckel i miljön går före nyckelringen. Starta om efter att du har ändrat startmiljön. Klistra inte in nyckeln i konversationen. |
| ”offline-only mode blocks cloud provider” | Välj ett lokalt förval, eller avmarkera Offline only när molnanvändning är avsedd. |
| Ett verktyg vägras | Läs den angivna orsaken och granska det aktuella dokumentet. Ett misslyckat verktygsanrop är inte en lyckad ändring. |
| En agent i en öppen app kan inte öppna ett projekt | Öppna det själv med File > Open. Sessioner mot en öppen app vägrar att ersätta dokumentet via `open_project`. |

Vissa läsverktyg, till exempel `list_features`, tar `compact` för att hålla svaren korta, och lokala modeller får en mindre uppsättning grundverktyg. Den här guiden beskriver de reglage, flaggor och verktyg som har levererats.

<a id="first-check"></a>

## Första kontrollen

För en extern klient, granska först status för dess CamCraft-server och dess verktygslista. Att lista verktygen (`tools/list`) kräver ingen modellbegäran och inget betalt anrop till en leverantör. Om du använder en prompt till en agent kan agentens leverantör debitera den konversationen:

> Använd endast CamCraft-servern. Lista dess verktyg och anropa sedan `list_operation_types` med `{}`. Rapportera de tillgängliga operationstyperna. Importera, redigera, generera, spara eller posta ingenting.

Lyckat resultat innebär en verktygslista som inte är tom och ett resultat med operationstyper, parametrar och standardvärden, inte bara att modellen säger att den har anslutit. I anslutet läge ska du även anropa `get_job` och jämföra dess uppställning med det öppna fönstret. Detta läser endast och ändrar ingenting. I läget utan fönster är det normalt med ett tomt, fristående jobb. Ingen av kontrollerna bevisar att ett bearbetningsprogram är säkert. Vid fel, använd [Anslutningsdiagnostik](@/guide/automate/mcp.md#connection-diagnostics). För panelen i appen, använd prompten som endast läser det aktuella jobbet, i leverantörsinställningen ovan; konfigurationen för den externa klienten konfigurerar inte AI Chat.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
