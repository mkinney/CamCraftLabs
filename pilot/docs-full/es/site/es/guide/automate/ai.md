+++
title = "Usar la IA con CamCraft"
description = "Configure AI Chat o un agente MCP externo, cree un trabajo CAM, deshaga cambios y confirme el postprocesado."
weight = 3
aliases = ["guide/ai/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Use **AI Chat** para trabajar con un modelo dentro de la aplicación, o conecte un agente MCP externo a la ventana abierta. Ambos usan los comandos del documento y las comprobaciones de seguridad. Una respuesta de la IA es una propuesta. Inspeccione sus tarjetas de herramientas, la geometría y las trayectorias de la herramienta antes de aceptar un programa.

## Configurar el panel integrado en la aplicación

Use la aplicación de escritorio nativa. Abra **View > Panels > AI Chat**. Elija **Provider**, seleccione un modelo en **Choose model** o escriba su nombre en **Model**, y escriba en **Prompt**. Seleccione **Send** para iniciar un turno. **Cancel** detiene el trabajo posterior; inspeccione después las tarjetas de herramientas completadas.

### Proveedores en la nube

Una clave de API es un secreto que permite a CamCraft usar su cuenta del proveedor. Manténgala en secreto, como una contraseña. No la ponga en un mensaje del chat ni en un archivo de proyecto. El uso en la nube puede costar dinero, aparte de una suscripción de chat.

Elija un **Provider** en la nube y después seleccione **Set API key...**. Pegue la clave en el campo de contraseña y seleccione **Save key** (o **Cancel key entry** para cerrar sin guardar). CamCraft guarda la clave en el llavero del sistema operativo. El campo se vacía después de guardar, cancelar o cambiar de proveedor. CamCraft nunca muestra la clave guardada. Para sustituirla, use de nuevo **Set API key...**.

El estado aparece al elegir un proveedor. **Ready (key from keychain)** o **Ready (key from environment; overrides the keychain)** significan que CamCraft ha encontrado una clave. No demuestran que la clave funcione ni que la cuenta tenga créditos. **No key - Set API key...** significa que debe añadir una clave. **Test** permanece desactivado hasta que CamCraft encuentra una clave. Seleccione **Test** para comprobar el acceso con una pequeña solicitud al modelo seleccionado. CamCraft elimina los espacios alrededor del texto de **Model**. Un campo **Model** vacío usa el modelo predeterminado del proveedor y muestra ese ID como texto de sugerencia del campo. El resultado indica el nombre del modelo que se ha probado. Si modifica **Model** después de una prueba, el estado muestra `Model changed. Click Test to test this model.`. Abra **API key help** en el panel para ver los enlaces del proveedor sobre claves, facturación y límites de gasto. Una prueba fallida muestra la causa (por ejemplo, una clave rechazada, un modelo desconocido, la facturación, un límite de frecuencia de solicitudes o la red), el modelo y el host, qué probar y el texto del error del proveedor. La clave nunca se muestra. El registro de la aplicación recibe el mismo texto, así que puede añadirlo a un informe de error. El proveedor puede cobrar esta solicitud. Desactive **Offline only** en **Settings > AI** antes de una prueba en la nube. **Remove** borra solo la entrada del llavero. No revoca la clave en el proveedor ni elimina ninguna variable de entorno.

#### Obtener una clave de Anthropic

1. Inicie sesión en la [consola de Anthropic](https://platform.claude.com/settings/keys) y abra **Settings > API keys**.
2. Seleccione **Create key**. Póngale un nombre, por ejemplo, **CamCraft en mi Mac**. Esto le ayuda a revocar más adelante solo esta clave. Si la consola pregunta **Where does your code run?**, elija **Somewhere else - Use an API key**. Las demás opciones no dan una clave.
3. Copie la clave enseguida. Empieza por `sk-ant-` y la consola la muestra una sola vez.
4. Péguela en **Set API key...** en CamCraft y guárdela.
5. Manténgala en secreto. Para revocarla, bórrela en la misma página de claves de API.
6. Revise la [facturación](https://platform.claude.com/settings/billing) y los [límites de gasto](https://platform.claude.com/settings/spend-limits) antes de usarla. Las solicitudes a la nube consumen créditos.

Consulte las [instrucciones sobre claves de API](https://platform.claude.com/docs/en/get-api-key) de Anthropic.

#### Obtener una clave de OpenAI

1. Inicie sesión en la [página de claves de API de OpenAI](https://platform.openai.com/api-keys).
2. Cree una clave secreta. Póngale un nombre, por ejemplo, **CamCraft en mi Mac**.
3. Cópiela enseguida. Guarde el secreto cuando la página lo muestre.
4. Péguela en **Set API key...** en CamCraft y guárdela.
5. Manténgala en secreto. Para revocarla, bórrela en la misma página de claves de API.
6. Revise la [facturación de la API](https://platform.openai.com/settings/organization/billing/overview) y los [límites](https://platform.openai.com/settings/organization/limits) antes de usarla. Una suscripción a ChatGPT no proporciona créditos de API.

#### Obtener una clave de Gemini

Una suscripción a la aplicación Gemini no incluye una clave de API. Cree la clave en Google AI Studio con su cuenta de Google.

1. Inicie sesión en [Google AI Studio](https://aistudio.google.com/api-keys).
2. Cree una clave de API para su proyecto de Google Cloud. Póngale un nombre que identifique este ordenador.
3. Copie la clave y manténgala en secreto.
4. Péguela en **Set API key...** en CamCraft y guárdela.
5. Para revocar la clave, bórrela en la misma página de claves de API.
6. Lea [Facturación de la API de Gemini](https://ai.google.dev/gemini-api/docs/billing). Revise la facturación y las cuotas del proyecto antes de usarla.

#### Claves de entorno y selección del modelo

| Opción de proveedor | Credencial | Modelo predeterminado | Configuración |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Seleccione este ajuste predefinido para usar el modelo predeterminado, o elija o escriba otro ID de modelo de Claude en **Model**. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Usa la Responses API. No se puede usar un modelo que solo admita Chat Completions. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Seleccione este ajuste predefinido para usar el modelo predeterminado, o elija o escriba otro ID de modelo de Google Gemini. |

Desactive **Offline only** en **Settings > AI** para usar un proveedor en la nube. Envíe una solicitud de solo lectura: “Lee el trabajo actual y dime qué amarre está activo. No cambies nada.” Compruebe que el amarre que devuelve coincide con el del Browser.

La aplicación lee primero la variable de entorno si no está vacía y después el llavero del sistema operativo. Una clave de entorno tiene prioridad sobre una clave guardada, incluida una de sustitución que usted guarde. Para usar la clave guardada, elimine la variable del entorno de arranque de la aplicación. Reinicie la aplicación después de cambiar su entorno de arranque. Una aplicación iniciada desde el Dock normalmente no recibe las variables de su shell.

El servicio del llavero es **camcraft-ai**. Las cuentas son **anthropic**, **openai** y **gemini**. El almacenamiento nativo usa macOS Keychain, Windows Credential Manager o el Secret Service de freedesktop en Linux. Si falla el acceso al llavero, CamCraft informa de ello nombrando expresamente ese fallo. Las claves no se guardan en el proyecto CAM ni en el archivo de preferencias.

#### Avisos de permiso del llavero del sistema operativo

En el primer **Send** después de guardar una clave, macOS puede indicar que CamCraft quiere usar información confidencial guardada en **camcraft-ai**. Puede pedir la contraseña del llavero **login**. Normalmente es su contraseña de inicio de sesión del Mac. Introdúzcala en el aviso de macOS, nunca en el campo de la clave de CamCraft. Elija **Always Allow** para permitir las lecturas posteriores. **Allow** permite una sola lectura, por lo que macOS puede volver a preguntar en el siguiente **Send**. Una comprobación de disponibilidad o **Test** también pueden provocar este aviso.

CamCraft no tiene firma de código. Después de una actualización, macOS puede volver a preguntar porque la aplicación ha cambiado. Es lo esperado.

Windows guarda la clave en **Credential Manager**. Windows puede pedir permiso o la autenticación de la cuenta, o puede permitir el acceso sin ningún aviso. Linux usa **Secret Service**, como un llavero del escritorio. El escritorio puede pedirle que desbloquee el llavero o que apruebe el acceso. Si no hay ningún Secret Service disponible, CamCraft informa de que el almacenamiento no está disponible.

### Ollama y el modo solo sin conexión

Instale Ollama desde la [página de descarga](https://ollama.com/download) y después inícielo. Siga la [guía de inicio rápido](https://docs.ollama.com/quickstart) para instalar un modelo. Por ejemplo, ejecute `ollama pull ornith-1.5:35b` en Terminal. Elija un modelo que quepa en la memoria de su ordenador.

Ollama se ejecuta en http://localhost:11434. El panel usa su punto de conexión compatible con OpenAI en http://localhost:11434/v1. CamCraft no inicia Ollama. Primero inicie la aplicación Ollama o ejecute `ollama serve`. Si la aplicación Ollama está en la barra de menús, el servidor ya está en marcha. Si la aplicación no está en ejecución, inicie el servidor con `ollama serve`. Compruébelo con `curl http://localhost:11434/api/version` o `ollama list`. En Linux, `systemctl status ollama` comprueba el servicio instalado. El estado indica, antes de que envíe un prompt, si el servidor no está disponible o si un modelo no está instalado, y los nombra. Mientras el servidor no está disponible, CamCraft vuelve a comprobarlo cada 5 segundos. **Test** muestra **Testing...** y después un resultado correcto o fallido. Inicie Ollama si el servidor no está disponible. Si falta el modelo, instale exactamente el que se nombra en **Model** y vuelva a seleccionar **Test**.

1. Elija **Offline local (Ollama)** (o **Local Prompt-JSON** o **Local Q&A (Read-Only)**).
2. Deje **Model** vacío (`Automatic: installed tool-capable model`), o elija un modelo instalado en **Choose model**, o escriba su nombre exacto en **Model**. Seleccione **Get Ollama models** para explorar la biblioteca de Ollama, o abra **Ollama setup** para ver los enlaces de descarga e instalación.
3. Marque **Offline only** en **Settings > AI**. El AI Chat tiene un enlace a esa opción.
4. Envíe la solicitud de solo lectura anterior.

Cuando **Model** está vacío en un preajuste local, **Send** llama a `GET /api/tags` y comprueba con `POST /api/show` cada modelo instalado, en el orden del servidor. CamCraft selecciona el primer modelo instalado que admite herramientas y mantiene el modo de confirmación del preajuste seleccionado. Un nombre explícito en **Model** se queda tal como se introdujo y nunca se sustituye automáticamente. Si falla la comprobación de capacidades de un modelo, CamCraft comprueba los demás modelos instalados. La detección se detiene a los 5 s por solicitud y a los 20 s en total. Cuando la detección comprueba todos los modelos instalados sin encontrar ninguno que admita herramientas, CamCraft indica el motivo y sugiere `ollama pull ornith-1.5:35b`. Si se agota el tiempo total, le pide que introduzca un nombre de modelo en **Model**. Si falla la solicitud de la lista de modelos, le pide que inicie Ollama y vuelva a enviar. Si una solicitud de chat falla después de la selección automática, el error nombra el `automatic model` que se eligió.

Defina estas variables de entorno antes de `ollama serve`:

| Variable | Efecto |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Cambia el puerto. El cliente necesitaría `http://127.0.0.1:11500/v1`. El panel todavía no tiene un campo para el punto de conexión; mantenga la dirección predeterminada para CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Expone el servidor a otros ordenadores. Cualquiera en esa red puede usarlo. El panel local de CamCraft solo se conecta a la interfaz de bucle local (loopback); todavía no puede conectarse a un servidor con GPU remoto. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Da más espacio de contexto a la lista de herramientas. Úselo si el ordenador tiene suficiente memoria. Un contexto pequeño puede truncar las herramientas. |
| `OLLAMA_KEEP_ALIVE=30m` | Mantiene el modelo cargado entre mensajes. Esto evita volver a cargarlo en cada Send. |

Con **Offline local (Ollama)**, CamCraft pregunta a Ollama en cada **Send** qué puede hacer el modelo nombrado. Un modelo con herramientas modifica el proyecto. Un modelo sin herramientas propone cambios, y usted confirma cada uno. Un modelo que no puede chatear se rechaza con un mensaje que lo nombra. **Local Prompt-JSON** siempre pregunta antes de cada edición del documento. **Local Q&A (Read-Only)** no ejecuta ninguna herramienta y muestra un aviso destacado. Estos dos mantienen su modo con cualquier modelo de Ollama.

El conjunto de herramientas local incluye `rename_operation`, `edit_tool` y `set_work_material`. Por lo tanto, un modelo local puede cambiar el nombre de una operación de mecanizado, editar una herramienta y definir el material de la pieza. Estas herramientas conservan sus comprobaciones, la confirmación y la función de deshacer habituales.

**Offline only** está en **Settings > AI** y se guarda en las preferencias de la aplicación. Bloquea los preajustes en la nube antes de que una solicitud salga de la aplicación. El cliente HTTP también restringe la conexión a los puntos de conexión de bucle local (loopback). No configura un agente externo: configure por separado el modelo y la política de red de ese agente.

### Otros entornos de ejecución locales: limitación actual

La biblioteca de proveedores define estos puntos de conexión:

| Entorno de ejecución | Punto de conexión | Limitación de configuración en el panel distribuido |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | La dirección base del entorno de ejecución es http://127.0.0.1:8888. No hay ningún preajuste seleccionable en el panel. |
| LM Studio | http://localhost:1234/v1 | No hay ningún preajuste seleccionable en el panel. |
| llama-server | http://127.0.0.1:8080/v1 | El preajuste de la biblioteca para llamadas a herramientas requiere que el entorno de ejecución se inicie con **--jinja**. No hay ningún preajuste seleccionable en el panel. |

El panel no tiene un campo para el punto de conexión. Las tres opciones locales del panel se conectan a Ollama. Iniciar Unsloth Studio, LM Studio o llama-server no hace que el panel se conecte a él. En esta versión no hay ninguna configuración del panel admitida para estos entornos de ejecución. Use un agente MCP externo compatible si este admite su entorno de ejecución. Configure esa conexión en el agente externo. La opción **--jinja** pertenece a llama-server, no a CamCraft.

### Qué envía un turno de chat en modo Native

En el modo Native, cada turno envía la lista de herramientas y un prompt de sistema corto con tres partes: las reglas MCP compartidas (el texto que imprime `camcraft-cli mcp prompt`), las reglas del chat y una línea sobre el documento abierto. Las reglas del chat indican que `params` es un único objeto plano que nunca se envuelve en el nombre del tipo, que `source` es `"stock"` o el nombre de un modelo o perfil del documento, que se use `edit_operation` en lugar de eliminar y añadir, y que se le pregunte a usted antes de eliminar algo. La línea del documento nombra las unidades, los modelos, los perfiles, las herramientas y las operaciones de mecanizado (las operaciones con sus tipos), como máximo veinte nombres en cada lista y después "and N more (see get_job)". El prompt se limita a 4,000 (cuatro mil) caracteres porque viaja en cada solicitud. Con estos nombres, un modelo tiene que adivinar menos nombres y formas de parámetros. Los modos Prompt-JSON y Read-Only no cambian.

En **Offline local (Ollama)**, el modo de un turno depende del modelo. Antes de construir los datos de las herramientas, y mientras el preajuste no fije un modo, el proceso de trabajo consulta a Ollama sobre el modelo una vez en cada turno: un modelo con herramientas recibe el modo Native, y un modelo de chat sin herramientas recibe Prompt-JSON. Un error de la comprobación detiene el turno, y un modelo que no puede chatear se rechaza con un mensaje que lo nombra. **Local Prompt-JSON** y **Local Q&A (Read-Only)** mantienen su propio modo, y la comprobación nunca selecciona el modo de solo lectura. La lista de proveedores tiene una sola fila de OpenAI, **OpenAI (ChatGPT models)**.

### Servidores MCP externos en las preferencias

El archivo de preferencias puede enumerar servidores MCP externos en `externalMcpServers`. Cada entrada tiene un `id` (el espacio de nombres de sus herramientas, que entonces se leen como `<id>__<tool>`), un `command` que se inicia directamente sin shell, sus `args` y `enabled`, que está desactivado de forma predeterminada; CamCraft inicia únicamente las entradas que tienen `enabled: true`. CamCraft tiene un cliente stdio para ellos, pero no hay ninguna página de ajustes para ellos y el panel de chat todavía no los usa. El proceso hijo recibe un entorno vaciado: solo pasa una lista corta de nombres (PATH, HOME, USER, LANG, la carpeta temporal y la pantalla, con sus equivalentes en Windows), además de los nombres que la entrada enumera en `passEnv`. `passEnv` contiene solo nombres de variables, nunca valores. Se rechaza una línea de comandos que parezca contener un secreto. Una entrada también puede contener `trustedHash`, `allowCloudData` y `allowReadOnlyAuto`; CamCraft los guarda y todavía no actúa según ellos. Una entrada que CamCraft rechaza queda fuera de la lista que CamCraft usa, con una nota al cargar las preferencias. El archivo conserva el texto de la entrada, sin cambios, hasta que usted edite la lista.

## Conectar un agente externo

Siga [Configuración de un cliente MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) para ver las rutas de los ejecutables instalados y ejemplos completos, sin interfaz (headless) o conectados, para Claude Code, Claude Desktop, Codex CLI y Cursor. Esa página también explica los archivos de configuración, el uso de comillas, los reinicios y los fallos de conexión. Otros clientes, como Gemini CLI o Antigravity CLI, necesitan admitir MCP local por stdio; siga sus instrucciones de configuración actuales con el mismo puente.

Elija el modo **conectado** para un trabajo que pueda observar. La configuración inicia `camcraft-ui --mcp-port 7777` y después el cliente inicia `camcraft-cli mcp --connect 127.0.0.1:7777` con las rutas de instalación. El agente comparte el documento abierto y su historial de deshacer. El modo sin interfaz (headless) mantiene un documento independiente, no el de la ventana. Confirme la conexión con la [primera comprobación](#first-check) antes de editar. La aplicación solo escucha en la interfaz de bucle local (loopback) y atiende a un cliente a la vez. Desconecte el primer cliente antes de conectar otro. Un cliente inactivo se desconecta después de cinco minutos sin una solicitud completa.

### Scripts sin interfaz (headless)

Para tener un documento independiente sin ventana de la aplicación, registre el mismo servidor solo con el argumento **mcp**, o inicie:

```text
camcraft-cli mcp
```

El servidor lee de la entrada estándar un mensaje JSON-RPC por línea. Escribe las respuestas del protocolo en la salida estándar. Un script debe mantener el proceso activo durante todo el trabajo, enviar las solicitudes en orden y comprobar cada respuesta antes de enviar una solicitud que dependa de ella.

Inicialice la sesión, envíe la notificación de inicialización completada y después solicite el esquema actual:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Los ejemplos siguientes son solicitudes `tools/call` individuales. Normalmente, un agente externo las hace por usted. Un script sin interfaz (headless) puede enviarlas directamente. El modo sin interfaz no tiene la petición de confirmación del panel, por lo que el operador del script debe controlar las rutas de los archivos y el posprocesado. Guarde el proyecto antes de que termine el proceso si necesita conservar su documento.

## Cuatro tareas CAM resueltas

Para este ejemplo, use un soporte en formato STEP con una cajera de fondo plano. Compruebe sus unidades, su alineación y sus cotas antes de empezar. La pieza en bruto del ejemplo mide 100 × 60 × 25 mm, está centrada en XY y va de Z=0 a Z=25. Debe contener su pieza real. Ajuste estas cotas y el sistema de coordenadas de pieza (WCS) a su preforma y a su utillaje. Use un documento nuevo para el ejercicio.

Cada bloque JSON siguiente es una solicitud independiente. Sustituya la ruta del modelo, el nombre del catálogo y el ID de la característica por valores reales de su sesión. Las solicitudes muestran los argumentos de las herramientas; no afirman que una escuadra, una herramienta de corte o una máquina concretas sean seguras.

## 1. Importar un modelo y crear un amarre y la pieza en bruto

Indicación para el panel: “Importe bracket.step como bracket. Cree un amarre llamado Top. Defina una pieza en bruto de tipo caja de 100 por 60 por 25 mm. Sitúe el origen de trabajo en el centro de su cara superior. Muéstreme el resultado y deténgase antes de añadir una operación de mecanizado.”

La importación solicita acceso al archivo. Revise su ruta y seleccione **Allow**, o **Deny** si es incorrecta.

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

Compruebe en la ventana el amarre activo, la colocación del modelo, la pieza en bruto y el sistema de coordenadas de pieza (WCS). Un amarre declarado pasa a ser el activo. Los comandos de la pieza en bruto y del sistema de coordenadas de pieza actúan sobre ese amarre. Una posición distinta del modelo requiere una colocación o alineación distinta de la pieza en bruto; las cotas de la caja no bastan por sí solas para alinear la pieza.

## 2. Mecanizar una cajera en una cara seleccionada, generar trayectorias de la herramienta y leer las advertencias

Seleccione en la vista gráfica el fondo plano de la cajera. Marque **Attach selection** antes de enviar: “Añada una operación de cajera 2D Pocket llamada Pocket floor en esta cara. Use una fresa frontal adecuada del catálogo. Genérela, verifíquela y comunique todas las advertencias. No ejecute el postprocesado.”

Lea la selección real y revise las herramientas y los parámetros disponibles:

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

Use un nombre real del catálogo para una herramienta de corte que se ajuste a la cajera. La operación de mecanizado que se muestra como **2D Pocket** usa el tipo **Pocket**. Confirme sus parámetros actuales en la lista de operaciones devuelta.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Copie **model** e **id** de la cara seleccionada desde **geometry_picks**. Como alternativa, use la fila de la cara correspondiente de `list_features`. Sustituya el ID que aparece abajo; nunca lo adivine. No copie un **name** de visualización en el campo ID. El modo sin interfaz no tiene selección en la vista gráfica, así que use la lista de características y revise la geometría deseada antes de generar.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Lea cada entrada de **findings**: **op**, **move**, **kind**, **message** y **blocks_post**. Los hallazgos a nivel de programa pueden no tener operación de mecanizado ni movimiento. Que una llamada a una herramienta haya terminado correctamente no demuestra que el programa sea seguro. Resuelva los hallazgos que bloquean y revise la trayectoria de la herramienta generada sobre la pieza. Consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

## 3. Cambiar un parámetro y deshacer el turno

Lea primero `get_job` y el esquema de parámetros del tipo. Anote el avance actual. En un turno aparte del panel, pida: “Cambie el avance de Pocket floor a 300 mm/min. No haga ninguna otra modificación. Indíqueme el valor anterior y el nuevo.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Compruebe el nuevo valor y si el estado es obsoleto. Seleccione **Undo Turn** en ese turno terminado para revertir juntos sus cambios. Este botón solo está disponible mientras las modificaciones del turno sigan siendo las últimas entradas del historial. Una modificación manual posterior lo desactiva; no espere que sobrescriba trabajo posterior. Lea de nuevo el trabajo para confirmar el avance original.

En el caso de un agente externo, `undo` deshace el último comando, no un turno de chat determinado. En este ejemplo de una sola modificación, una llamada restaura el avance:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

No envíe además esa llamada después de usar **Undo Turn**. Desharía un comando anterior. Vuelva a generar y verificar después de cambiar un parámetro o de deshacer, siempre que la operación de mecanizado esté obsoleta.

## 4. Verificar un programa y generar el código G con el postprocesado previa confirmación en el panel

Elija primero la máquina y el postprocesado correctos para el control numérico real. Use las páginas de amarre y de máquina para revisar los recorridos, las herramientas, los portaherramientas, los utillajes, el corrector de trabajo y los límites. Los cambios de máquina también requieren aprobación. No use un postprocesado que resulte cómodo solo para eliminar un rechazo.

Indicación para el panel: “Vuelva a generar el trabajo y verifique el programa completo. Explique cada hallazgo. Si lo supera, proponga escribir bracket.nc con el postprocesado que he seleccionado. Espere mi confirmación.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Compruebe el resultado **ok** del programa completo, los problemas de **gate** y **findings**. Resuelva primero todos los hallazgos que bloquean. El ejemplo siguiente usa Fanuc solo si corresponde a la máquina y al control numérico elegidos; en caso contrario, sustitúyalo por el nombre correcto de su postprocesado integrado o por la ruta de su archivo .cps.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

El panel muestra **Confirmation required**, la herramienta y sus argumentos. Revise el destino y el postprocesado. **Allow** permite esta solicitud; **Deny** la rechaza. En la aplicación en vivo, el postprocesado siempre requiere aprobación. La aprobación no evita el filtro del postprocesado. Una operación de mecanizado obsoleta, un sobrecorte, una colisión o un límite de la máquina superado siguen haciendo que se rechace la salida.

Compruebe las rutas de los archivos devueltos. Revise el programa NC en el visor de código G y pruébelo en la máquina con el procedimiento habitual del taller antes de cortar. Consulte [Postprocesado](@/guide/check-and-post/posting.md).

## Privacidad y solución de problemas

Las solicitudes a la nube envían al proveedor seleccionado la indicación, las descripciones de las herramientas y los resultados de la conversación y de las herramientas. Un modelo puede leer detalles del documento mediante sus herramientas. Use un proveedor en la nube solo para datos que tenga permitido enviarle. **Attach selection** es opcional y hay que activarlo. **Attach screenshot** está desactivado porque no se puede capturar la vista gráfica. El modo sin conexión controla el transporte dentro de la aplicación, no otros programas ni su actividad de red.

| Síntoma | Qué comprobar |
|---|---|
| Un modelo no puede llamar a herramientas | CamCraft usa cambios propuestos con un modelo de Ollama sin herramientas, y usted confirma cada uno. Elija un modelo con herramientas para ejecutarlas directamente. |
| Una ventana de contexto pequeña pierde detalles anteriores | Trabaje en turnos cortos con una sola tarea. Pida de nuevo el trabajo actual y revise las respuestas de las herramientas. No considere una respuesta incompleta como una modificación terminada. |
| Un error de conexión rechazada o “could not be reached” (no se pudo establecer la conexión) | Inicie primero el entorno de ejecución local o la escucha de la aplicación. Compruebe el host y el puerto exactos. Los ajustes locales predefinidos del panel necesitan Ollama en el puerto 11434. El puente MCP usa el puerto propio de la aplicación, 7777 en esta guía. |
| HTTP 401 o 403, o una clave rechazada | Compruebe la variable de entorno o la cuenta del llavero que se nombra, el acceso al proveedor y el ID del modelo. Una clave de entorno caducada tiene prioridad sobre el llavero. Reinicie después de cambiar el entorno de arranque. No pegue la clave en la conversación. |
| “offline-only mode blocks cloud provider” (el modo sin conexión impide usar el proveedor en la nube) | Elija un ajuste local predefinido, o desmarque Offline only si realmente quiere usar la nube. |
| Se rechaza una herramienta | Lea el motivo que se indica y revise el documento actual. Una llamada a una herramienta que ha fallado no es una modificación correcta. |
| Un agente en vivo no puede abrir un proyecto | Ábralo usted mismo con File > Open. Las sesiones en vivo no permiten sustituir el documento mediante `open_project`. |

Algunas herramientas de lectura, como `list_features`, admiten `compact` para que las respuestas sean breves, y los modelos locales reciben un conjunto básico de herramientas más reducido. Esta guía describe los controles, las opciones y las herramientas que ya se han publicado.

<a id="first-check"></a>

## Primera comprobación

En el caso de un cliente externo, revise primero el estado de su servidor CamCraft y la lista de herramientas. Listar las herramientas (`tools/list`) no requiere ninguna petición al modelo ni ninguna llamada de pago al proveedor. Si usa una indicación para el agente, su proveedor puede facturar esa conversación:

> Use únicamente el servidor CamCraft. Liste sus herramientas y después llame a `list_operation_types` con `{}`. Indique los tipos de operación de mecanizado disponibles. No importe, edite, genere, guarde ni ejecute el postprocesado de nada.

El resultado es correcto si se obtiene una lista de herramientas no vacía y un resultado con los tipos de operación de mecanizado, los parámetros y los valores predeterminados, no solo la afirmación del modelo de que se ha conectado. En el modo conectado, llame también a `get_job` y compare su amarre con la ventana abierta. Esto es de solo lectura. En el modo sin interfaz, es normal que haya un trabajo independiente vacío. Ninguna de las dos comprobaciones demuestra que un programa de mecanizado sea seguro. En caso de fallo, use [Diagnóstico de la conexión](@/guide/automate/mcp.md#connection-diagnostics). Para el panel integrado en la aplicación, use la indicación de solo lectura sobre el trabajo actual de la sección de configuración del proveedor, más arriba; la configuración del cliente externo no configura AI Chat.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
