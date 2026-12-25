+++
title = "Usar a IA con CamCraft"
description = "Configure AI Chat ou un axente MCP externo, faga un traballo CAM, desfaga edicións e confirme o posprocesado."
weight = 3
aliases = ["guide/ai/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Use **AI Chat** para un modelo dentro da aplicación, ou conecte un axente MCP externo á xanela aberta. Ambos usan as ordes do documento e as comprobacións de seguridade. Unha resposta da IA é unha proposta. Inspeccione as tarxetas das accións executadas pola IA (tool cards), a xeometría e as traxectorias da ferramenta antes de aceptar un programa.

## Configurar o panel da aplicación

Use a aplicación de escritorio nativa. Abra **View > Panels > AI Chat**. Escolla **Provider**, seleccione un modelo en **Choose model** ou escriba o seu nome en **Model**, e escriba en **Prompt**. Seleccione **Send** para iniciar unha quenda. **Cancel** detén o traballo posterior; inspeccione despois as tarxetas completadas das ferramentas da IA (tool cards).

### Provedores na nube

Unha chave de API é un segredo que permite a CamCraft usar a súa conta do provedor. Mantéñaa en segredo, como un contrasinal. Non a poña nunha mensaxe do chat nin nun ficheiro de proxecto. O uso na nube pode custar diñeiro, á parte dunha subscrición de chat.

Escolla un **Provider** na nube e despois seleccione **Set API key...**. Pegue a chave no campo de contrasinal e seleccione **Save key** (ou **Cancel key entry** para pechar sen gardar). CamCraft garda a chave no chaveiro do sistema operativo. O campo bórrase despois de gardar, de cancelar ou de cambiar de provedor. CamCraft nunca amosa a chave gardada. Para substituíla, use **Set API key...** de novo.

O estado aparece cando escolle un provedor. **Ready (key from keychain)** ou **Ready (key from environment; overrides the keychain)** significa que CamCraft atopou unha chave. Non demostra que a chave funcione nin que a conta teña crédito. **No key - Set API key...** significa que debe engadir unha chave. **Test** permanece desactivado ata que CamCraft atope unha chave. Seleccione **Test** para comprobar o acceso cunha pequena petición ao modelo seleccionado. CamCraft elimina os espazos ao redor do texto de **Model**. Se **Model** está baleiro, úsase o modelo predeterminado do provedor e o seu ID amósase como suxestión no campo. O resultado indica o nome do modelo probado. Se edita **Model** despois dunha proba, o estado di `Model changed. Click Test to test this model.`. Abra **API key help** no panel para ver as ligazóns do provedor sobre chaves, facturación e límites de gasto. Unha proba errada amosa a causa (por exemplo, unha chave rexeitada, un modelo descoñecido, a facturación, un límite de peticións ou a rede), o modelo e o servidor, o que se pode probar e o texto de erro do provedor. A chave nunca se amosa. O rexistro da aplicación recibe o mesmo texto, de modo que pode engadilo a un informe de erro. O provedor pode cobrar esta petición. Desmarque **Offline only** en **Settings > AI** antes dunha proba na nube. **Remove** elimina unicamente a entrada do chaveiro. Non revoca a chave no provedor nin elimina unha variable de contorno.

#### Obter unha chave de Anthropic

1. Inicie sesión na [consola de Anthropic](https://platform.claude.com/settings/keys) e despois abra **Settings > API keys**.
2. Seleccione **Create key**. Póñalle un nome, por exemplo, **CamCraft on my Mac**. Isto axúdalle a revocar máis tarde só esta chave. Se a consola pregunta **Where does your code run?**, escolla **Somewhere else - Use an API key**. As outras opcións non dan unha chave.
3. Copie a chave de inmediato. Comeza por `sk-ant-`, e a consola amósaa só unha vez.
4. Péguea en **Set API key...** en CamCraft e gárdea.
5. Mantéñaa en segredo. Elimínea na mesma páxina de chaves de API para revocala.
6. Comprobe a [facturación](https://platform.claude.com/settings/billing) e os [límites de gasto](https://platform.claude.com/settings/spend-limits) antes de usala. As peticións na nube consomen crédito.

Consulte as [instrucións sobre chaves de API](https://platform.claude.com/docs/en/get-api-key) de Anthropic.

#### Obter unha chave de OpenAI

1. Inicie sesión na [páxina de chaves de API de OpenAI](https://platform.openai.com/api-keys).
2. Cree unha chave secreta. Póñalle un nome, por exemplo, **CamCraft on my Mac**.
3. Cópiea de inmediato. Garde o segredo cando a páxina o amose.
4. Péguea en **Set API key...** en CamCraft e gárdea.
5. Mantéñaa en segredo. Elimínea na mesma páxina de chaves de API para revocala.
6. Comprobe a [facturación da API](https://platform.openai.com/settings/organization/billing/overview) e os [límites](https://platform.openai.com/settings/organization/limits) antes de usala. Unha subscrición a ChatGPT non proporciona crédito para a API.

#### Obter unha chave de Gemini

Unha subscrición á aplicación Gemini non inclúe unha chave de API. Cree a chave en Google AI Studio coa súa conta de Google.

1. Inicie sesión en [Google AI Studio](https://aistudio.google.com/api-keys).
2. Cree unha chave de API para o seu proxecto de Google Cloud. Póñalle un nome que identifique este computador.
3. Copie a chave e mantéñaa en segredo.
4. Péguea en **Set API key...** en CamCraft e gárdea.
5. Elimine a chave na mesma páxina de chaves de API para revocala.
6. Lea sobre a [facturación da API de Gemini](https://ai.google.dev/gemini-api/docs/billing). Comprobe a facturación e as cotas do proxecto antes de usala.

#### Chaves en variables de contorno e selección do modelo

| Opción de provedor | Credencial | Modelo predeterminado | Configuración |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Seleccione esta opción predefinida para usar o modelo predeterminado, ou escolla ou escriba outro ID de modelo Claude en **Model**. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Usa a Responses API. Non se pode usar un modelo que só admita Chat Completions. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Seleccione esta opción predefinida para usar o modelo predeterminado, ou escolla ou escriba outro ID de modelo Google Gemini. |

Desmarque **Offline only** en **Settings > AI** para usar un provedor na nube. Envíe unha petición de só lectura: “Read the current job and tell me which setup is active. Change nothing.” (Le o traballo actual e dime que amarre está activo. Non cambies nada.) Comprobe que o amarre devolto coincide co do Browser.

A aplicación le primeiro a variable de contorno, se non está baleira, e despois o chaveiro do sistema operativo. Unha chave no contorno ten prioridade sobre unha chave gardada, mesmo sobre unha substituta que garde. Elimine a variable do contorno de inicio da aplicación para usar a chave gardada. Reinicie a aplicación despois de cambiar o seu contorno de inicio. Unha aplicación iniciada desde o Dock normalmente non recibe as variables do seu shell.

O servizo no chaveiro é **camcraft-ai**. As contas son **anthropic**, **openai** e **gemini**. O almacenamento nativo usa macOS Keychain, Windows Credential Manager ou o Secret Service de freedesktop en Linux. CamCraft informa dun fallo de acceso ao chaveiro indicándoo polo seu nome. As chaves non se gardan no proxecto CAM nin no ficheiro de preferencias.

#### Solicitudes de permiso do chaveiro do sistema operativo

No primeiro **Send** despois de gardar unha chave, macOS pode indicar que CamCraft quere usar información confidencial gardada en **camcraft-ai**. Pode pedir o contrasinal do chaveiro **login**. Normalmente é o seu contrasinal de inicio de sesión no Mac. Introdúzao na solicitude de macOS, nunca no campo de chave de CamCraft. Escolla **Always Allow** para permitir as lecturas posteriores. **Allow** permite unha soa lectura, polo que macOS pode volver preguntar no seguinte **Send**. Unha comprobación de dispoñibilidade ou **Test** tamén poden provocar esta solicitude.

CamCraft non ten sinatura de código. Despois dunha actualización, macOS pode volver preguntar porque a aplicación cambiou. Isto é o esperado.

Windows garda a chave en **Credential Manager**. Windows pode pedir permiso ou a autenticación da conta, ou pode permitir o acceso sen preguntar. Linux usa **Secret Service**, como un chaveiro do escritorio. O escritorio pode pedirlle que desbloquee o chaveiro ou que aprobe o acceso. Se non hai ningún Secret Service dispoñible, CamCraft informa de que o almacenamento non está dispoñible.

### Ollama e o modo só sen conexión

Instale Ollama desde a [páxina de descarga](https://ollama.com/download) e despois inícieo. Siga a [guía de inicio rápido](https://docs.ollama.com/quickstart) para instalar un modelo. Por exemplo, execute `ollama pull ornith-1.5:35b` en Terminal. Escolla un modelo que caiba na memoria do seu computador.

Ollama execútase en http://localhost:11434. O panel usa o seu punto de conexión compatible con OpenAI en http://localhost:11434/v1. CamCraft non inicia Ollama. Inicie a aplicación Ollama ou execute `ollama serve` primeiro. Se a aplicación Ollama está na súa barra de menús, o servidor xa está en execución. Se a aplicación non está en execución, inicie o servidor con `ollama serve`. Compróbeo con `curl http://localhost:11434/api/version` ou `ollama list`. En Linux, `systemctl status ollama` comproba o servizo instalado. O estado indica o nome dun servidor non dispoñible ou dun modelo non instalado antes de que envíe unha petición. Mentres o servidor non está dispoñible, CamCraft compróbao de novo cada 5 segundos. **Test** mostra **Testing...** e despois un resultado correcto ou erróneo. Inicie Ollama se o servidor non está dispoñible. Instale o modelo exacto indicado en **Model** se falta, e despois seleccione **Test** de novo.

1. Escolla **Offline local (Ollama)** (ou **Local Prompt-JSON** ou **Local Q&A (Read-Only)**).
2. Deixe **Model** baleiro (`Automatic: installed tool-capable model`), ou escolla un modelo instalado en **Choose model**, ou escriba o seu nome exacto en **Model**. Seleccione **Get Ollama models** para explorar a biblioteca de Ollama, ou abra **Ollama setup** para obter as ligazóns de descarga e instalación.
3. Marque **Offline only** en **Settings > AI**. AI Chat ten unha ligazón a esa opción.
4. Envíe a petición de só lectura anterior.

Cando **Model** está baleiro nunha configuración predefinida local, **Send** chama a `GET /api/tags` e comproba cada modelo instalado, na orde do servidor, con `POST /api/show`. CamCraft selecciona o primeiro modelo instalado que admite ferramentas, e mantén o modo de confirmación da configuración predefinida seleccionada. Un nome explícito en **Model** permanece tal como se introduciu e nunca se substitúe automaticamente. Se falla a consulta das capacidades dun modelo, CamCraft comproba os demais modelos instalados. A busca detense aos 5 s por petición e aos 20 s en total. Cando a busca comproba todos os modelos instalados sen atopar un modelo capaz de usar ferramentas, CamCraft informa do motivo e suxire `ollama pull ornith-1.5:35b`. Se se esgota o tempo total dispoñible, pídelle que introduza un nome de modelo en **Model**. Se falla a petición da lista de modelos, pídelle que inicie Ollama e envíe de novo. Se unha petición de conversa falla despois da selección automática, o erro indica o nome do `automatic model` que se escolleu.

Defina estas variables de contorno antes de `ollama serve`:

| Variable | Efecto |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Cambia o porto. O cliente necesitaría `http://127.0.0.1:11500/v1`. O panel aínda non ten un campo para o punto de conexión; manteña o enderezo predeterminado para CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Expón o servidor a outros computadores. Calquera nesa rede pode usalo. O panel local de CamCraft só se conecta ao bucle local (loopback); aínda non se pode conectar a un servidor remoto con GPU. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Dá á lista de ferramentas máis espazo de contexto. Úseo se o computador ten memoria abondo. Un contexto pequeno pode truncar as ferramentas. |
| `OLLAMA_KEEP_ALIVE=30m` | Mantén o modelo cargado entre mensaxes. Isto evita unha recarga en cada Send. |

Con **Offline local (Ollama)**, CamCraft pregúntalle a Ollama en cada **Send** que pode facer o modelo indicado. Un modelo con ferramentas cambia o proxecto. Un modelo sen ferramentas propón cambios, e vostede confirma cada un. Un modelo que non pode conversar é rexeitado, e a mensaxe indica o seu nome. **Local Prompt-JSON** sempre pregunta antes de cada edición do documento. **Local Q&A (Read-Only)** non executa ningunha ferramenta e mostra un aviso destacado. Estes dous manteñen o seu modo con cada modelo de Ollama.

O conxunto de ferramentas locais inclúe `rename_operation`, `edit_tool` e `set_work_material`. Polo tanto, un modelo local pode cambiar o nome dunha operación, editar unha ferramenta e definir o material da peza. Estas ferramentas manteñen as súas comprobacións, confirmación e opción de desfacer habituais.

**Offline only** está en **Settings > AI** e gárdase nas preferencias da aplicación. Bloquea as configuracións predefinidas na nube antes de que unha petición saia da aplicación. O cliente HTTP tamén restrinxe a conexión aos puntos de conexión do bucle local (loopback). Non configura un axente externo: defina por separado o modelo e a política de rede dese axente.

### Outros contornos de execución locais: limitación actual

A biblioteca de provedores define estes puntos de conexión:

| Contorno de execución | Punto de conexión | Limitación de configuración no panel distribuído |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | O enderezo base do contorno de execución é http://127.0.0.1:8888. Non hai ningunha configuración predefinida que se poida seleccionar no panel. |
| LM Studio | http://localhost:1234/v1 | Non hai ningunha configuración predefinida que se poida seleccionar no panel. |
| llama-server | http://127.0.0.1:8080/v1 | A configuración predefinida da biblioteca para chamar ferramentas espera que o contorno de execución se inicie con **--jinja**. Non hai ningunha configuración predefinida que se poida seleccionar no panel. |

O panel non ten un campo para o punto de conexión. As tres opcións locais do panel conéctanse a Ollama. Iniciar Unsloth Studio, LM Studio ou llama-server non fai que o panel se conecte a el. Nesta versión non hai ningunha configuración do panel compatible con estes contornos de execución. Use un axente MCP externo compatible se admite o seu contorno de execución. Configure esa conexión no axente externo. A opción **--jinja** pertence a llama-server, non a CamCraft.

### O que envía unha quenda de conversa en modo Native

No modo Native, cada quenda envía a lista de ferramentas e unha instrución de sistema curta de tres partes: as regras MCP compartidas (o texto que imprime `camcraft-cli mcp prompt`), as regras da conversa e unha liña sobre o documento aberto. As regras da conversa indican que `params` é un único obxecto plano que nunca vai envolto no nome do tipo, que `source` é `"stock"` ou un nome de modelo ou de perfil do documento, que se use `edit_operation` en lugar de eliminar e engadir, e que se lle pregunte a vostede antes dunha eliminación. A liña do documento indica as unidades, os modelos, os perfís, as ferramentas e as operacións (as operacións cos seus tipos), como máximo vinte nomes en cada lista e despois "and N more (see get_job)". A instrución está limitada a 4,000 (catro mil) caracteres porque vai en cada petición. Con estes nomes, un modelo ten que adiviñar menos nomes e formas de parámetros. Os modos Prompt-JSON e Read-Only non cambian.

En **Offline local (Ollama)**, o modo dunha quenda depende do modelo. Antes de construír os datos das ferramentas, e mentres a configuración predefinida non fixe un modo, o proceso de traballo pregúntalle a Ollama polo modelo unha vez en cada quenda: un modelo con ferramentas recibe Native, e un modelo de conversa sen ferramentas recibe Prompt-JSON. Un erro na consulta detén a quenda, e un modelo que non pode conversar é rexeitado, e a mensaxe indica o seu nome. **Local Prompt-JSON** e **Local Q&A (Read-Only)** manteñen o seu propio modo, e a consulta nunca selecciona o modo de só lectura. A lista de provedores ten unha soa fila de OpenAI, **OpenAI (ChatGPT models)**.

### Servidores MCP externos nas preferencias

O ficheiro de preferencias pode enumerar servidores MCP externos en `externalMcpServers`. Cada entrada ten un `id` (o espazo de nomes das súas ferramentas, que entón se len `<id>__<tool>`), un `command` que se inicia directamente sen intérprete de ordes, os seus `args` e `enabled`, que está desactivado de forma predeterminada; CamCraft só inicia unha entrada con `enabled: true`. CamCraft ten un cliente stdio para eles, pero non hai unha páxina de axustes para eles e o panel de conversa aínda non os usa. O proceso fillo recibe un contorno baleirado: só pasa unha lista curta de nomes (PATH, HOME, USER, LANG, o cartafol temporal e a pantalla, cos seus equivalentes en Windows), ademais dos nomes que a entrada enumera en `passEnv`. `passEnv` só contén nomes de variables, nunca valores. Unha liña de ordes que parece levar un segredo é rexeitada. Unha entrada tamén pode conter `trustedHash`, `allowCloudData` e `allowReadOnlyAuto`; CamCraft gárdaos e aínda non actúa segundo eles. Unha entrada que CamCraft rexeita queda fóra da lista que CamCraft usa, cunha nota ao cargar as preferencias. O ficheiro conserva o texto da entrada, sen cambios, ata que vostede mesmo edite a lista.

## Conectar un axente externo

Siga [Configurar un cliente MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) para ver as rutas dos executables instalados e exemplos completos sen interface gráfica (headless) ou acoplados para Claude Code, Claude Desktop, Codex CLI e Cursor. Esa páxina tamén explica os ficheiros de configuración, o uso das comiñas, os reinicios e os fallos de conexión. Outros clientes, como Gemini CLI ou Antigravity CLI, necesitan compatibilidade con MCP local por stdio; use as súas instrucións de configuración actuais coa mesma ponte.

Escolla o modo **attached** para un traballo que poida observar. A configuración inicia `camcraft-ui --mcp-port 7777` e despois o cliente inicia `camcraft-cli mcp --connect 127.0.0.1:7777` coas rutas instaladas. O axente comparte o documento aberto e o seu historial de desfacer. O modo sen interface gráfica mantén un documento separado, non o da xanela. Confirme a conexión coa [primeira comprobación](#first-check) antes de facer unha edición. A aplicación só escoita no bucle local (loopback) e atende un cliente cada vez. Desconecte o primeiro cliente antes de conectar outro. Un cliente inactivo desconéctase despois de cinco minutos sen unha petición completa.

### Scripts sen interface gráfica

Para un documento independente sen xanela da aplicación, rexistre o mesmo servidor só co argumento **mcp**, ou inicie:

```text
camcraft-cli mcp
```

O servidor le unha mensaxe JSON-RPC por liña da entrada estándar. Escribe as respostas do protocolo na saída estándar. Un script debe manter o proceso activo durante todo o traballo, enviar as peticións en orde e comprobar cada resposta antes de enviar unha petición que dependa dela.

Inicialice a sesión, envíe a notificación de inicialización completada e despois solicite o esquema en vivo:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Os exemplos seguintes son peticións `tools/call` individuais. Normalmente, un axente externo fainas por vostede. Un script sen interface gráfica pode envialas directamente. O modo sen interface gráfica non ten ningunha solicitude de confirmación no panel, polo que o operador do script debe controlar as rutas dos ficheiros e o posprocesamento. Garde o proxecto antes de que remate o proceso se necesita conservar o seu documento.

## Catro tarefas CAM resoltas

Para este exemplo, use un soporte STEP cun caixeado de fondo plano. Comprobe as súas unidades, o aliñamento e as cotas antes de comezar. A peza en bruto do exemplo mide 100 × 60 × 25 mm, centrada en XY, desde Z=0 ata Z=25. Debe conter a súa peza real. Axuste estas cotas e o WCS ao seu material en bruto e ao seu útil de suxeición. Use un documento novo para o exercicio.

Cada bloque JSON de abaixo é unha solicitude independente. Substitúa a ruta do modelo, o nome do catálogo e o ID da característica por valores reais da súa sesión. As solicitudes amosan os argumentos das ferramentas; non afirman que unha escuadra, unha fresa ou unha máquina en particular sexan seguras.

## 1. Importar un modelo e crear un amarre e unha peza en bruto

Petición no panel: “Importe bracket.step como bracket. Cree un amarre chamado Top. Defina unha peza en bruto en forma de caixa de 100 por 60 por 25 mm. Coloque a orixe de traballo no centro da súa parte superior. Amóseme o resultado e deteña antes de engadir unha operación.”

A importación pide acceso ao ficheiro. Revise a súa ruta e seleccione **Allow**, ou **Deny** se é incorrecta.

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

Comprobe na xanela o amarre activo, a colocación do modelo, a peza en bruto e o WCS. Un amarre declarado pasa a ser o activo. As ordes de peza en bruto e de WCS actúan sobre ese amarre. Unha posición distinta do modelo require unha colocación da peza en bruto ou un aliñamento distintos; as cotas da caixa por si soas non aliñan a peza.

## 2. Facer un caixeado nunha cara seleccionada, xerar as traxectorias e ler os avisos

Seleccione na área de visualización o fondo plano do caixeado. Marque **Attach selection** antes de enviar: “Engada un 2D Pocket chamado Pocket floor nesta cara. Use unha fresa cilíndrica axeitada do catálogo. Xéreo, verifíqueo e informe de todos os avisos. Non posprocese.”

Lea a selección real e revise as ferramentas e os parámetros dispoñibles:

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

Use un nome real do catálogo para unha fresa que caiba no caixeado. A operación que se amosa como **2D Pocket** usa o tipo **Pocket**. Confirme os seus parámetros actuais na lista de operacións devolta.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Copie o **model** e o **id** da cara seleccionada desde **geometry_picks**. Como alternativa, use a fila da cara correspondente de `list_features`. Substitúa o ID de abaixo; nunca o adiviñe. Non copie un **name** visible no campo do ID. O modo sen interface non ten selección na área de visualización, así que use a lista de características e revise a xeometría prevista antes da xeración.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Lea todas as entradas de **findings**: **op**, **move**, **kind**, **message** e **blocks_post**. As incidencias a nivel de programa poden non ter operación nin movemento. Unha chamada a unha ferramenta que rematou correctamente non demostra que o programa sexa seguro. Resolva as incidencias bloqueantes e revise a traxectoria xerada sobre a peza. Consulte [Como ler un rexeitamento](@/guide/reference/refusals.md).

## 3. Cambiar un parámetro e desfacer a quenda

Lea primeiro `get_job` e o esquema de parámetros do tipo. Anote o avance actual. Nunha quenda separada do panel, pida: “Cambie o avance de Pocket floor a 300 mm/min. Non faga ningunha outra modificación. Indíqueme o valor anterior e o novo.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Comprobe o novo valor e o estado desactualizado. Seleccione **Undo Turn** nesa quenda rematada para restaurar á vez os seus cambios. Este botón está dispoñible só mentres as modificacións da quenda sigan sendo as últimas entradas do historial. Unha modificación manual posterior desactívao; non espere que sobrescriba o traballo posterior. Lea o traballo de novo para confirmar o avance orixinal.

Para un axente externo, `undo` desfai a última orde, non unha quenda de conversa concreta. Neste exemplo cunha soa modificación, unha chamada restaura o avance:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Non envíe tamén esa chamada despois de usar **Undo Turn**. Desfaría unha orde anterior. Volva xerar e verificar despois de cambiar un parámetro ou de desfacer sempre que a operación estea desactualizada.

## 4. Verificar un programa e posprocesar o código G con confirmación no panel

Escolla primeiro a máquina e o posprocesador correctos para o control numérico real. Use as páxinas de amarre e de máquina para revisar o percorrido, as ferramentas, os portaferramentas, os útiles de suxeición, o cero peza e os límites. Os cambios de máquina tamén requiren aprobación. Non use un posprocesador cómodo simplemente para eliminar un rexeitamento.

Petición no panel: “Volva xerar o traballo e verifique o programa completo. Explique cada incidencia. Se supera a verificación, propoña escribir bracket.nc co posprocesador que seleccionei. Agarde pola miña confirmación.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Comprobe o resultado **ok** do programa completo, os problemas de **gate** e as **findings**. Resolva primeiro todas as incidencias bloqueantes. O seguinte exemplo usa Fanuc só cando coincide coa máquina e o control numérico escollidos; en caso contrario, substitúao polo nome correcto do seu posprocesador integrado ou pola ruta .cps.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

O panel amosa **Confirmation required**, a ferramenta e os seus argumentos. Revise o destino e o posprocesador. **Allow** permite esta solicitude; **Deny** rexéitaa. O posprocesado sempre require aprobación na aplicación en execución. A aprobación non evita a comprobación previa ao posprocesado. Unha operación desactualizada, un corte non desexado na peza, unha colisión ou un límite da máquina superado seguen a rexeitar a saída.

Comprobe as rutas dos ficheiros devoltas. Revise o programa NC no visor de código G e próbeo na máquina co procedemento habitual do taller antes de cortar. Consulte [Posprocesado](@/guide/check-and-post/posting.md).

## Privacidade e resolución de problemas

As solicitudes á nube envían ao provedor seleccionado a petición, as descricións das ferramentas, a conversa e os resultados das ferramentas. Un modelo pode ler detalles do documento mediante as súas ferramentas. Use un provedor na nube só para datos que teña permiso para enviarlle. **Attach selection** é opcional e hai que activalo. **Attach screenshot** está desactivado porque a captura da área de visualización non está dispoñible. O modo sen conexión controla o transporte da propia aplicación, non outros programas nin a súa actividade de rede.

| Síntoma | Que comprobar |
|---|---|
| Un modelo non pode chamar ferramentas | CamCraft usa cambios propostos para un modelo de Ollama sen ferramentas, e vostede confirma cada un. Escolla un modelo con ferramentas para executalas directamente. |
| Unha xanela de contexto pequena perde detalles anteriores | Traballe en quendas curtas cunha soa tarefa. Pida de novo o traballo actual e revise as respostas das ferramentas. Non considere unha resposta incompleta como unha modificación rematada. |
| Un erro de conexión rexeitada ou “could not be reached” (non se puido conectar) | Inicie primeiro o contorno de execución local ou o servizo de escoita da aplicación. Comprobe o servidor e o porto exactos. As configuracións locais predefinidas do panel necesitan Ollama no porto 11434. A ponte MCP usa o porto propio da aplicación, 7777 nesta guía. |
| HTTP 401 ou 403, ou unha clave rexeitada | Comprobe a variable de contorno ou a conta do chaveiro indicada, o acceso ao provedor e o ID do modelo. Unha clave obsoleta no contorno ten prioridade sobre a do chaveiro. Reinicie despois de cambiar o contorno de arranque. Non pegue a clave na conversa. |
| “offline-only mode blocks cloud provider” (o modo sen conexión bloquea o provedor na nube) | Escolla unha configuración local predefinida, ou desmarque Offline only cando queira usar a nube. |
| Rexéitase unha ferramenta | Lea o motivo que se indica e revise o documento actual. Unha chamada fallida a unha ferramenta non é unha modificación realizada. |
| Un axente conectado á aplicación en execución non pode abrir un proxecto | Ábrao vostede con File > Open. As sesións conectadas á aplicación en execución non permiten substituír o documento mediante `open_project`. |

Algunhas ferramentas de lectura, como `list_features`, admiten `compact` para que as respostas sexan breves, e os modelos locais reciben un conxunto básico de ferramentas máis reducido. Esta guía describe os controis, as opcións e as ferramentas que xa se publicaron.

<a id="first-check"></a>

## Primeira comprobación

Nun cliente externo, revise primeiro o estado do seu servidor CamCraft e a lista de ferramentas. A obtención da lista de ferramentas (`tools/list`) non necesita ningunha solicitude ao modelo nin ningunha chamada de pagamento ao provedor. Se usa unha petición ao axente, o provedor deste pode cobrar esa conversa:

> Use só o servidor CamCraft. Enumere as súas ferramentas e despois chame a `list_operation_types` con `{}`. Informe dos tipos de operación dispoñibles. Non importe, modifique, xere, garde nin posprocese nada.

O éxito significa unha lista de ferramentas non baleira e un resultado con tipos de operación, parámetros e valores predeterminados, non só que o modelo diga que se conectou. No modo conectado, chame tamén a `get_job` e compare o seu amarre coa xanela aberta. Isto é só de lectura. No modo sen interface, é normal un traballo independente baleiro. Ningunha das dúas comprobacións demostra que un programa de mecanizado sexa seguro. En caso de fallo, use [Diagnóstico da conexión](@/guide/automate/mcp.md#connection-diagnostics). Para o panel integrado na aplicación, use a petición de só lectura sobre o traballo actual que figura arriba na configuración do provedor; a configuración do cliente externo non configura AI Chat.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
