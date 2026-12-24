+++
title = "Ús de la IA amb CamCraft"
description = "Configureu AI Chat o un agent MCP extern, creeu una tasca CAM, desfeu edicions i confirmeu el postprocessament."
weight = 3
aliases = ["guide/ai/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Feu servir **AI Chat** per a un model dins de l'aplicació, o connecteu un agent MCP extern a la finestra oberta. Tots dos fan servir les ordres de document i les comprovacions de seguretat. Una resposta de la IA és una proposta. Inspeccioneu les targetes de les accions de la IA (tool cards), la geometria i les trajectòries de l'eina abans d'acceptar un programa.

## Configuració del panell integrat a l'aplicació

Feu servir l'aplicació d'escriptori nativa. Obriu **View > Panels > AI Chat**. Trieu **Provider**, seleccioneu un model a **Choose model** o escriviu-ne el nom a **Model**, i escriviu a **Prompt**. Seleccioneu **Send** per iniciar un torn. **Cancel** atura la feina posterior; després, inspeccioneu les targetes completades de les accions de la IA (tool cards).

### Proveïdors al núvol

Una clau d'API és un secret que permet a CamCraft fer servir el vostre compte del proveïdor. Manteniu-la en secret, com una contrasenya. No la poseu en un missatge del xat ni en un fitxer de projecte. L'ús al núvol pot costar diners, a part d'una subscripció de xat.

Trieu un **Provider** al núvol i seleccioneu **Set API key...**. Enganxeu la clau al camp de contrasenya i seleccioneu **Save key** (o **Cancel key entry** per tancar sense desar). CamCraft desa la clau al clauer del sistema operatiu. El camp es buida després de desar, de cancel·lar o de canviar de proveïdor. CamCraft no mostra mai la clau desada. Per substituir-la, torneu a fer servir **Set API key...**.

L'estat apareix quan trieu un proveïdor. **Ready (key from keychain)** o **Ready (key from environment; overrides the keychain)** vol dir que CamCraft ha trobat una clau. No demostra que la clau funcioni ni que el compte tingui crèdits. **No key - Set API key...** vol dir que heu d'afegir una clau. **Test** continua desactivat fins que CamCraft troba una clau. Seleccioneu **Test** per comprovar l'accés amb una petita sol·licitud al model seleccionat. CamCraft elimina els espais al voltant del text de **Model**. Un camp **Model** buit fa servir el model per defecte del proveïdor i mostra aquest ID com a text indicatiu del camp. El resultat indica el nom del model que s'ha provat. Si editeu **Model** després d'una prova, l'estat mostra `Model changed. Click Test to test this model.`. Obriu **API key help** al panell per trobar els enllaços del proveïdor sobre claus, facturació i límits de despesa. Una prova fallida mostra la causa (per exemple, una clau rebutjada, un model desconegut, la facturació, un límit de freqüència o la xarxa), el model i l'amfitrió, què podeu provar i el text d'error del proveïdor. La clau no es mostra mai. El registre de l'aplicació rep el mateix text, de manera que el podeu afegir a un informe d'error. El proveïdor pot facturar aquesta sol·licitud. Desmarqueu **Offline only** a **Settings > AI** abans d'una prova al núvol. **Remove** només suprimeix l'entrada del clauer. No revoca la clau al proveïdor ni elimina cap variable d'entorn.

#### Obteniu una clau d'Anthropic

1. Inicieu la sessió a la [consola d'Anthropic](https://platform.claude.com/settings/keys) i obriu **Settings > API keys**.
2. Seleccioneu **Create key**. Poseu-li un nom, per exemple **CamCraft on my Mac**. Això us ajuda a revocar només aquesta clau més endavant. Si la consola pregunta **Where does your code run?**, trieu **Somewhere else - Use an API key**. Les altres opcions no proporcionen cap clau.
3. Copieu la clau de seguida. Comença per `sk-ant-`, i la consola només la mostra una vegada.
4. Enganxeu-la a **Set API key...** a CamCraft i deseu-la.
5. Manteniu-la en secret. Suprimiu-la a la mateixa pàgina de claus d'API per revocar-la.
6. Comproveu la [facturació](https://platform.claude.com/settings/billing) i els [límits de despesa](https://platform.claude.com/settings/spend-limits) abans de fer-la servir. Les sol·licituds al núvol consumeixen crèdits.

Vegeu les [instruccions sobre claus d'API](https://platform.claude.com/docs/en/get-api-key) d'Anthropic.

#### Obteniu una clau d'OpenAI

1. Inicieu la sessió a la [pàgina de claus d'API d'OpenAI](https://platform.openai.com/api-keys).
2. Creeu una clau secreta. Poseu-li un nom, per exemple **CamCraft on my Mac**.
3. Copieu-la de seguida. Deseu el secret quan la pàgina el mostri.
4. Enganxeu-la a **Set API key...** a CamCraft i deseu-la.
5. Manteniu-la en secret. Suprimiu-la a la mateixa pàgina de claus d'API per revocar-la.
6. Comproveu la [facturació de l'API](https://platform.openai.com/settings/organization/billing/overview) i els [límits](https://platform.openai.com/settings/organization/limits) abans de fer-la servir. Una subscripció a ChatGPT no proporciona crèdits d'API.

#### Obteniu una clau de Gemini

Una subscripció a l'aplicació Gemini no inclou cap clau d'API. Creeu la clau a Google AI Studio amb el vostre compte de Google.

1. Inicieu la sessió a [Google AI Studio](https://aistudio.google.com/api-keys).
2. Creeu una clau d'API per al vostre projecte de Google Cloud. Poseu-li un nom que identifiqui aquest ordinador.
3. Copieu la clau i manteniu-la en secret.
4. Enganxeu-la a **Set API key...** a CamCraft i deseu-la.
5. Suprimiu la clau a la mateixa pàgina de claus d'API per revocar-la.
6. Llegiu [Facturació de l'API de Gemini](https://ai.google.dev/gemini-api/docs/billing). Comproveu la facturació i les quotes del projecte abans de fer-la servir.

#### Claus d'entorn i selecció del model

| Opció de proveïdor | Credencial | Model per defecte | Configuració |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Seleccioneu aquesta opció predefinida per fer servir el model per defecte, o trieu o escriviu un altre ID de model Claude a **Model**. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Fa servir la Responses API. No es pot fer servir un model que només admeti Chat Completions. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Seleccioneu aquesta opció predefinida per fer servir el model per defecte, o trieu o escriviu un altre ID de model Google Gemini. |

Desmarqueu **Offline only** a **Settings > AI** per fer servir un proveïdor al núvol. Envieu una sol·licitud només de lectura: “Llegeix la tasca actual i digues-me quina estacada està activa. No canviïs res.” Comproveu que l'estacada retornada coincideix amb la del Browser.

L'aplicació llegeix primer la variable d'entorn, si no és buida, i després el clauer del sistema operatiu. Una clau d'entorn té prioritat sobre una clau desada, fins i tot sobre una de substitució que deseu. Elimineu la variable de l'entorn d'inici de l'aplicació per fer servir la clau desada. Reinicieu l'aplicació després de canviar el seu entorn d'inici. Una aplicació iniciada des del Dock normalment no rep variables del vostre intèrpret d'ordres.

El servei del clauer és **camcraft-ai**. Els comptes són **anthropic**, **openai** i **gemini**. L'emmagatzematge natiu fa servir macOS Keychain, Windows Credential Manager o el Secret Service de freedesktop a Linux. CamCraft informa d'un error d'accés al clauer anomenant-lo explícitament. Les claus no es desen al projecte CAM ni al fitxer de preferències.

#### Sol·licituds de permís del clauer del sistema operatiu

En el primer **Send** després de desar una clau, macOS pot indicar que CamCraft vol fer servir informació confidencial desada a **camcraft-ai**. Pot demanar la contrasenya del clauer **login**. Normalment és la vostra contrasenya d'inici de sessió del Mac. Introduïu-la a la finestra de macOS, mai al camp de la clau de CamCraft. Trieu **Always Allow** per permetre les lectures posteriors. **Allow** permet una sola lectura, de manera que macOS pot tornar a preguntar en el següent **Send**. Una comprovació de disponibilitat o **Test** també poden provocar aquesta sol·licitud.

CamCraft no té signatura de codi. Després d'una actualització, macOS pot tornar a preguntar perquè l'aplicació ha canviat. Això és el que s'espera.

Windows desa la clau a **Credential Manager**. Windows pot demanar permís o l'autenticació del compte, o pot permetre l'accés sense cap sol·licitud. Linux fa servir **Secret Service**, com ara un clauer de l'escriptori. L'escriptori us pot demanar que desbloquegeu el clauer o que aproveu l'accés. Si no hi ha cap Secret Service disponible, CamCraft informa que l'emmagatzematge no està disponible.

### Ollama i el mode només sense connexió

Instal·leu Ollama des de la [pàgina de baixades](https://ollama.com/download) i inicieu-lo. Seguiu la [guia d'inici ràpid](https://docs.ollama.com/quickstart) per instal·lar un model. Per exemple, executeu `ollama pull ornith-1.5:35b` al Terminal. Trieu un model que càpiga a la memòria del vostre ordinador.

Ollama s'executa a http://localhost:11434. El tauler fa servir el seu punt d'accés compatible amb OpenAI a http://localhost:11434/v1. CamCraft no inicia Ollama. Primer inicieu l'aplicació Ollama o executeu `ollama serve`. Si l'aplicació Ollama és a la barra de menús, el servidor ja està en marxa. Si l'aplicació no està en marxa, inicieu el servidor amb `ollama serve`. Comproveu-lo amb `curl http://localhost:11434/api/version` o `ollama list`. A Linux, `systemctl status ollama` comprova el servei instal·lat. L'estat indica que el servidor no està disponible o que un model no està instal·lat abans que envieu una indicació. Mentre el servidor no està disponible, CamCraft el torna a comprovar cada 5 segons. **Test** mostra **Testing...** i després el resultat, correcte o fallit. Inicieu Ollama si el servidor no està disponible. Si falta el model, instal·leu exactament el que s'indica a **Model** i torneu a seleccionar **Test**.

1. Trieu **Offline local (Ollama)** (o bé **Local Prompt-JSON** o **Local Q&A (Read-Only)**).
2. Deixeu **Model** buit (`Automatic: installed tool-capable model`), o bé trieu un model instal·lat a **Choose model**, o escriviu-ne el nom exacte a **Model**. Seleccioneu **Get Ollama models** per explorar la biblioteca d'Ollama, o obriu **Ollama setup** per veure els enllaços de baixada i d'instal·lació.
3. Marqueu **Offline only** a **Settings > AI**. L'AI Chat hi té un enllaç.
4. Envieu la petició de només lectura indicada més amunt.

Quan **Model** és buit en un preajust local, **Send** crida `GET /api/tags` i comprova cada model instal·lat, en l'ordre del servidor, amb `POST /api/show`. CamCraft selecciona el primer model instal·lat que admet eines, i manté el mode de confirmació del preajust seleccionat. Un nom explícit a **Model** es manté tal com s'ha introduït i no se substitueix mai automàticament. Si la comprovació de capacitats d'un model falla, CamCraft comprova la resta de models instal·lats. La detecció s'atura als 5 s per petició i als 20 s en total. Quan la detecció comprova tots els models instal·lats sense trobar-ne cap que admeti eines, CamCraft n'explica el motiu i suggereix `ollama pull ornith-1.5:35b`. Si s'esgota el temps total, us demana que introduïu un nom de model a **Model**. Si la petició de la llista de models falla, us demana que inicieu Ollama i torneu a enviar. Si una petició de xat falla després de la selecció automàtica, l'error indica el `automatic model` que s'ha triat.

Definiu aquestes variables d'entorn abans de `ollama serve`:

| Variable | Efecte |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Canvia el port. El client necessitaria `http://127.0.0.1:11500/v1`. El tauler encara no té cap camp per al punt d'accés; per a CamCraft, conserveu l'adreça per defecte. |
| `OLLAMA_HOST=0.0.0.0:11434` | Exposa el servidor a altres ordinadors. Qualsevol persona d'aquesta xarxa el pot fer servir. El tauler local de CamCraft només es connecta al loopback; encara no es pot connectar a un servidor GPU remot. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Dona més espai de context a la llista d'eines. Feu-lo servir si l'ordinador té prou memòria. Un context petit pot truncar les eines. |
| `OLLAMA_KEEP_ALIVE=30m` | Manté el model carregat entre missatges. Així s'evita tornar-lo a carregar a cada Send. |

Amb **Offline local (Ollama)**, CamCraft pregunta a Ollama a cada **Send** què pot fer el model indicat. Un model amb eines modifica el projecte. Un model sense eines proposa canvis, i vós confirmeu cadascun. Un model que no pot xatejar es rebutja, i se n'indica el nom. **Local Prompt-JSON** sempre demana confirmació abans de cada edició del document. **Local Q&A (Read-Only)** no executa cap eina i mostra un bàner. Aquests dos mantenen el seu mode per a tots els models d'Ollama.

El conjunt d'eines locals inclou `rename_operation`, `edit_tool` i `set_work_material`. Per tant, un model local pot canviar el nom d'una operació, editar una eina i definir el material de la peça. Aquestes eines mantenen les comprovacions, la confirmació i la funció de desfer habituals.

**Offline only** és a **Settings > AI** i es desa a les preferències de l'aplicació. Bloqueja els preajustos al núvol abans que cap petició surti de l'aplicació. El client HTTP també restringeix la connexió als punts d'accés de loopback. No configura cap agent extern: definiu per separat el model i la política de xarxa d'aquest agent.

### Altres entorns d'execució locals: límit actual

La biblioteca de proveïdors defineix aquests punts d'accés:

| Entorn d'execució | Punt d'accés | Límit de configuració al tauler distribuït |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | L'adreça base de l'entorn d'execució és http://127.0.0.1:8888. No hi ha cap preajust seleccionable al tauler. |
| LM Studio | http://localhost:1234/v1 | No hi ha cap preajust seleccionable al tauler. |
| llama-server | http://127.0.0.1:8080/v1 | El preajust de la biblioteca per cridar eines espera que l'entorn d'execució s'iniciï amb **--jinja**. No hi ha cap preajust seleccionable al tauler. |

El tauler no té cap camp per al punt d'accés. Les tres opcions locals del tauler es connecten a Ollama. Iniciar Unsloth Studio, LM Studio o llama-server no fa que el tauler s'hi connecti. En aquesta versió no hi ha cap configuració del tauler admesa per a aquests entorns d'execució. Feu servir un agent MCP extern compatible si admet el vostre entorn d'execució. Configureu aquesta connexió a l'agent extern. L'indicador **--jinja** és de llama-server, no de CamCraft.

### Què envia un torn de xat en mode Native

En el mode Native, cada torn envia la llista d'eines i una indicació de sistema curta de tres parts: les regles MCP compartides (el text que mostra `camcraft-cli mcp prompt`), les regles del xat i una línia sobre el document obert. Les regles del xat diuen que `params` és un únic objecte pla que no s'embolcalla mai amb el nom del tipus, que `source` és `"stock"` o el nom d'un model o d'un perfil del document, que cal fer servir `edit_operation` en lloc d'eliminar i afegir, i que cal demanar-vos confirmació abans d'eliminar. La línia del document indica les unitats, els models, els perfils, les eines i les operacions (les operacions amb el seu tipus), com a màxim vint noms a cada llista i després "and N more (see get_job)" (i N més, vegeu get_job). La indicació està limitada a 4,000 caràcters (quatre mil) perquè viatja amb cada petició. Amb aquests noms, un model ha d'endevinar menys noms i formes de paràmetres. Els modes Prompt-JSON i Read-Only no canvien.

Amb **Offline local (Ollama)**, el mode d'un torn depèn del model. Abans de construir la càrrega útil de les eines, i mentre el preajust no fixi cap mode, el procés de treball pregunta a Ollama sobre el model una vegada a cada torn: un model amb eines obté Native, i un model de xat sense eines obté Prompt-JSON. Un error de la comprovació atura el torn, i un model que no pot xatejar es rebutja, i se n'indica el nom. **Local Prompt-JSON** i **Local Q&A (Read-Only)** mantenen el seu propi mode, i la comprovació no selecciona mai el mode de només lectura. La llista de proveïdors té una sola fila d'OpenAI, **OpenAI (ChatGPT models)**.

### Servidors MCP externs a les preferències

El fitxer de preferències pot llistar servidors MCP externs a `externalMcpServers`. Cada entrada té un `id` (l'espai de noms de les seves eines, que llavors es llegeixen `<id>__<tool>`), un `command` que s'inicia directament sense cap shell, els seus `args` i `enabled`, que està desactivat per defecte; CamCraft només inicia les entrades amb `enabled: true`. CamCraft té un client stdio per a aquests servidors, però no hi ha cap pàgina de configuració per a ells i el tauler de xat encara no els fa servir. El procés fill rep un entorn buidat: només passa una llista curta de noms (PATH, HOME, USER, LANG, la carpeta temporal i la pantalla, amb els equivalents de Windows), més els noms que l'entrada llista a `passEnv`. `passEnv` només conté noms de variables, mai valors. Una línia d'ordres que sembla que porta un secret es rebutja. Una entrada també pot contenir `trustedHash`, `allowCloudData` i `allowReadOnlyAuto`; CamCraft els desa i encara no actua en funció d'ells. Una entrada que CamCraft rebutja queda fora de la llista que CamCraft fa servir, amb una nota quan es carreguen les preferències. El fitxer conserva el text de l'entrada, sense canvis, fins que vós mateix editeu la llista.

## Connectar un agent extern

Seguiu [Configurar un client MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) per consultar els camins dels executables instal·lats i exemples complets, sense interfície (headless) o connectats, per a Claude Code, Claude Desktop, Codex CLI i Cursor. Aquesta pàgina també explica els fitxers de configuració, l'ús de cometes, els reinicis i els errors de connexió. Altres clients, com ara Gemini CLI o Antigravity CLI, necessiten compatibilitat amb MCP local per stdio; feu servir les seves instruccions de configuració actuals amb el mateix pont.

Trieu el mode **connectat** (attached) per a una tasca que pugueu observar. La configuració inicia `camcraft-ui --mcp-port 7777` i després el client inicia `camcraft-cli mcp --connect 127.0.0.1:7777` amb els camins instal·lats. L'agent comparteix el document obert i el seu historial de desfer. El mode sense interfície (headless) manté un document separat, no el de la finestra. Confirmeu la connexió amb la [primera comprovació](#first-check) abans de fer cap edició. L'aplicació només escolta al loopback i atén un sol client alhora. Desconnecteu el primer client abans de connectar-ne un altre. Un client inactiu es desconnecta al cap de cinc minuts sense cap petició completa.

### Scripts sense interfície (headless)

Per a un document independent sense finestra d'aplicació, registreu el mateix servidor només amb l'argument **mcp**, o bé inicieu:

```text
camcraft-cli mcp
```

El servidor llegeix de l'entrada estàndard un missatge JSON-RPC per línia. Escriu les respostes del protocol a la sortida estàndard. Un script ha de mantenir el procés actiu durant tota la tasca, enviar les peticions en ordre i comprovar cada resposta abans d'enviar una petició que en depengui.

Inicialitzeu la sessió, envieu la notificació d'inicialització completada i després demaneu l'esquema actiu:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Els exemples següents són peticions `tools/call` individuals. Normalment, un agent extern les fa per vós. Un script sense interfície les pot enviar directament. El mode sense interfície (headless) no té cap petició de confirmació al tauler, de manera que l'operador de l'script ha de controlar els camins dels fitxers i el postprocessament. Deseu el projecte abans que s'acabi el procés si necessiteu conservar-ne el document.

## Quatre tasques de CAM resoltes

Per a aquest exemple, feu servir un suport STEP amb una caixera de fons pla. Comproveu-ne les unitats, l'alineació i les cotes abans de començar. El material en brut de l'exemple fa 100 × 60 × 25 mm, centrat en XY, de Z=0 a Z=25. Ha d'envoltar la vostra peça real. Ajusteu aquestes cotes i el WCS a la vostra peça en brut i al vostre utillatge. Feu servir un document nou per a l'exercici.

Cada bloc JSON següent és una petició independent. Substituïu el camí del model, el nom del catàleg i l'identificador de l'element per valors reals de la vostra sessió. Les peticions mostren els arguments de les eines; no asseguren que un suport, una eina de tall o una màquina concrets siguin segurs.

## 1. Importar un model i crear una estacada i el material en brut

Indicació al tauler: “Importeu bracket.step com a bracket. Creeu una estacada anomenada Top. Definiu un material en brut en forma de caixa de 100 per 60 per 25 mm. Situeu l'origen de treball al centre de la seva cara superior. Mostreu-me el resultat i atureu-vos abans d'afegir cap operació.”

La importació demana accés al fitxer. Reviseu-ne el camí i seleccioneu **Allow**, o bé **Deny** si és incorrecte.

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

Comproveu a la finestra l'estacada activa, la col·locació del model, el material en brut i el WCS. Una estacada que es declara passa a ser l'activa. Les ordres del material en brut i del WCS actuen sobre aquesta estacada. Una posició diferent del model requereix una col·locació o una alineació diferents del material en brut; les cotes de la caixa per si soles no alineen la peça.

## 2. Fer una caixera en una cara seleccionada, generar les trajectòries de l'eina i llegir els avisos

Seleccioneu al visor el fons pla de la caixera. Marqueu **Attach selection** abans d'enviar: “Afegiu una operació 2D Pocket anomenada Pocket floor en aquesta cara. Feu servir una fresa cilíndrica adequada del catàleg. Genereu-la, verifiqueu-la i informeu de tots els avisos. No executeu el postprocessador.”

Llegiu la selecció real i reviseu les eines i els paràmetres disponibles:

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

Feu servir un nom real del catàleg per a una eina de tall que càpiga a la caixera. L'operació que es mostra com a **2D Pocket** fa servir el tipus **Pocket**. Confirmeu-ne els paràmetres actuals a la llista d'operacions retornada.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Copieu el **model** i l'**id** de la cara seleccionada a partir de **geometry_picks**. Com a alternativa, feu servir la fila de la cara corresponent de `list_features`. Substituïu l'identificador de més avall; no l'endevineu mai. No copieu un **name** de visualització al camp de l'identificador. El mode sense finestra no té selecció al visor, de manera que heu de fer servir la llista d'elements i revisar la geometria prevista abans de generar.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Llegiu totes les entrades de **findings**: **op**, **move**, **kind**, **message** i **blocks_post**. Les incidències a escala de programa poden no tenir cap operació ni cap moviment. Que una crida a una eina s'hagi completat correctament no demostra que el programa sigui segur. Resoleu les incidències que bloquegen i reviseu la trajectòria generada sobre la peça. Vegeu [Com llegir un rebuig](@/guide/reference/refusals.md).

## 3. Canviar un paràmetre i desfer el torn

Primer llegiu `get_job` i l'esquema de paràmetres del tipus. Anoteu l'avanç actual. En un torn separat del tauler, demaneu: “Canvieu l'avanç de Pocket floor a 300 mm/min. No feu cap altra modificació. Digueu-me el valor anterior i el nou.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Comproveu el valor nou i l'estat obsolet. Seleccioneu **Undo Turn** en aquest torn completat per restaurar tots els seus canvis alhora. Aquest botó només està disponible mentre les modificacions del torn continuen sent les últimes entrades de l'historial. Una modificació manual posterior el desactiva; no espereu que sobreescrigui la feina posterior. Torneu a llegir la tasca per confirmar l'avanç original.

Per a un agent extern, `undo` desfà l'última ordre, no un torn de xat concret. En aquest exemple d'una sola modificació, una crida restaura l'avanç:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

No envieu també aquesta crida després d'haver fet servir **Undo Turn**. Desfaria una ordre anterior. Després d'un canvi de paràmetre o de desfer qualsevol ordre, torneu a generar i verificar sempre que l'operació estigui obsoleta.

## 4. Verificar un programa i generar el codi G amb el postprocessador, amb confirmació al tauler

Primer trieu la màquina correcta i el postprocessador per al control numèric real. Feu servir les pàgines d'estacada i de màquina per revisar la cursa, les eines, els portaeines, els utillatges, el decalatge d'origen i els límits. Els canvis a la màquina també requereixen aprovació. No feu servir un postprocessador que us vagi bé només per fer desaparèixer un rebuig.

Indicació al tauler: “Torneu a generar la tasca i verifiqueu tot el programa. Expliqueu cada incidència. Si supera la verificació, proposeu escriure bracket.nc amb el postprocessador que he seleccionat. Espereu la meva confirmació.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Comproveu el resultat **ok** del programa complet, els problemes de **gate** i els **findings**. Resoleu primer totes les incidències que bloquegen. L'exemple següent fa servir Fanuc només quan correspon a la màquina i al control numèric triats; si no, substituïu-lo pel nom correcte del vostre postprocessador integrat o pel camí d'un fitxer .cps.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

El tauler mostra **Confirmation required**, l'eina i els seus arguments. Reviseu la destinació i el postprocessador. **Allow** permet aquesta petició; **Deny** la rebutja. A l'aplicació en execució, l'ús del postprocessador sempre requereix aprovació. L'aprovació no permet saltar-se les comprovacions del postprocessador. Una operació obsoleta, un tall no desitjat dins de la peça, una col·lisió o un límit de màquina superat continuen impedint la sortida.

Comproveu els camins dels fitxers retornats. Reviseu el programa NC al visor de codi G i proveu-lo a la màquina amb el procediment habitual del taller abans de tallar. Vegeu [Postprocessament](@/guide/check-and-post/posting.md).

## Privadesa i resolució de problemes

Les peticions al núvol envien al proveïdor seleccionat la indicació, les descripcions de les eines, la conversa i els resultats de les eines. Un model pot llegir detalls del document mitjançant les seves eines. Feu servir un proveïdor al núvol només per a dades que tingueu permís d'enviar-li. **Attach selection** és opcional i s'ha d'activar expressament. **Attach screenshot** està desactivat perquè la captura del visor no està disponible. El mode Offline-only controla el transport de l'aplicació, no els altres programes ni la seva activitat de xarxa.

| Símptoma | Què cal comprovar |
|---|---|
| Un model no pot cridar eines | CamCraft fa servir canvis proposats per a un model d'Ollama sense eines, i vós confirmeu cadascun. Trieu un model amb eines per executar-los directament. |
| Una finestra de context petita perd detalls anteriors | Treballeu en torns curts amb una sola tasca. Torneu a demanar la tasca actual i reviseu les respostes de les eines. No considereu una resposta incompleta com una modificació completada. |
| Un error de connexió rebutjada o “could not be reached” (no s'ha pogut connectar) | Primer inicieu l'entorn d'execució local o el servei d'escolta de l'aplicació. Comproveu l'amfitrió i el port exactes. Les configuracions locals predefinides del tauler necessiten Ollama al port 11434. El pont MCP fa servir el port propi de l'aplicació, 7777 en aquesta guia. |
| HTTP 401 o 403, o una clau rebutjada | Comproveu la variable d'entorn o el compte del clauer indicats, l'accés al proveïdor i l'identificador del model. Una clau d'entorn obsoleta té prioritat sobre el clauer. Reinicieu després de canviar l'entorn d'arrencada. No enganxeu la clau a la conversa. |
| “offline-only mode blocks cloud provider” (el mode sense connexió impedeix l'ús del proveïdor al núvol) | Trieu una configuració local predefinida, o desmarqueu Offline only quan vulgueu fer servir el núvol. |
| Es rebutja una eina | Llegiu el motiu que s'indica i reviseu el document actual. Una crida fallida a una eina no és una modificació correcta. |
| Un agent connectat a l'aplicació no pot obrir un projecte | Obriu-lo vós mateix amb File > Open. Les sessions connectades a l'aplicació no permeten substituir el document mitjançant `open_project`. |

Algunes eines de lectura, com ara `list_features`, admeten `compact` perquè les respostes siguin curtes, i els models locals reben un conjunt bàsic d'eines més reduït. Aquesta guia descriu els controls, les opcions d'ordres i les eines que ja s'han publicat.

<a id="first-check"></a>

## Primera comprovació

Per a un client extern, primer reviseu-hi l'estat del servidor CamCraft i la llista d'eines. Llistar les eines (`tools/list`) no requereix cap petició al model ni cap crida de pagament al proveïdor. Si feu servir una indicació per a l'agent, el seu proveïdor pot facturar aquesta conversa:

> Feu servir només el servidor CamCraft. Llisteu-ne les eines i després crideu `list_operation_types` amb `{}`. Informeu dels tipus d'operació disponibles. No importeu, no modifiqueu, no genereu, no deseu ni executeu el postprocessador.

L'èxit significa una llista d'eines no buida i un resultat amb els tipus d'operació, els paràmetres i els valors per defecte, no només que el model digui que s'ha connectat. En el mode connectat, crideu també `get_job` i compareu la seva estacada amb la finestra oberta. Aquesta crida només llegeix. En el mode sense finestra, és normal que hi hagi una tasca independent buida. Cap de les dues comprovacions no demostra que un programa de mecanització sigui segur. En cas d'errors, consulteu [Diagnòstic de la connexió](@/guide/automate/mcp.md#connection-diagnostics). Per al tauler de l'aplicació, feu servir la indicació de només lectura sobre la tasca actual que hi ha més amunt, a la configuració del proveïdor; la configuració del client extern no configura AI Chat.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
