+++
title = "Agentes de IA (MCP)"
description = "Permitir que un agente de IA maneje CamCraft: configuración, modos de ejecución, herramientas, deshacer y seguridad."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

CamCraft incluye un servidor [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Un agente de IA conectado a él puede preparar un trabajo del mismo modo que usted lo haría en la ventana: importar un modelo, definir la pieza en bruto, añadir herramientas y operaciones de mecanizado, generar trayectorias de la herramienta, verificarlas, generar el programa NC mediante el postprocesado y deshacer lo que ha hecho. Cada cambio que hace un agente ejecuta el mismo comando, que se puede deshacer, que usa la ventana, por lo que las comprobaciones y el historial de deshacer se comportan de forma idéntica.

## Iniciar el servidor

El servidor forma parte de la herramienta de línea de comandos:

```
camcraft-cli mcp
```

Usa JSON-RPC 2.0 a través de la entrada y la salida estándar, un mensaje por línea (el transporte stdio de MCP), de modo que nunca se imprime nada más en stdout. Normalmente no se ejecuta a mano: un cliente MCP lo inicia como proceso hijo y se comunica con él.

### Modos de ejecución

| Modo | Inicio | Qué maneja el agente |
|---|---|---|
| **Sin interfaz** | `camcraft-cli mcp` | Un documento que el servidor mantiene en memoria. Sin ventana. |
| **Conectado a la aplicación abierta** | Inicie la aplicación con `camcraft-ui --mcp-port <port>` (o defina `CAMCRAFT_MCP_PORT`); después el cliente ejecuta `camcraft-cli mcp --connect 127.0.0.1:<port>` | El documento de la ventana abierta, en directo: usted ve trabajar al agente, y sus pasos quedan en el historial de deshacer de la ventana. |

El modo conectado está desactivado a menos que usted lo solicite. La aplicación escucha únicamente en la dirección de bucle invertido (127.0.0.1), atiende a un solo cliente cada vez y, de forma predeterminada, desconecta a un cliente que no envíe ninguna línea completa durante 300 segundos. Una sesión `--mcp-port` activa también cede el turno después de 30 minutos (o después de `--mcp-idle-timeout` cuando este es mayor) si otro cliente está esperando para conectarse. Un cliente en cola que envió un mensaje antes de un cierre limpio sigue contando como en espera, porque TCP no puede distinguir un cierre limpio de un semicierre del lado de escritura que espera una respuesta. El puerto `0` elige un puerto libre.

Use `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` para un periodo de inactividad más largo. `CAMCRAFT_MCP_IDLE_TIMEOUT` proporciona el mismo valor; la opción tiene prioridad. Use un número entero de segundos, no negativo, que quepa en un entero sin signo de 64 bits. `0` desactiva la caducidad por inactividad, incluso después de la autenticación en el enlace con la interfaz, y desactiva la cesión de la sesión a los 30 minutos. Una variable de entorno vacía usa el valor predeterminado. Un valor no válido detiene el arranque con un error que lo nombra. El enlace con la interfaz sigue exigiendo un saludo válido (hello) en un plazo de cinco segundos. Los límites de línea, la exclusividad para un solo cliente y el cierre no cambian. Defina esta opción en la aplicación, no en el puente stdio. El puente no se reconecta automáticamente cuando la aplicación cierra una conexión.

<a id="setting-up-an-mcp-client"></a>

### Configurar un cliente MCP

Use un servidor **stdio local** en su cliente. El cliente inicia `camcraft-cli`; no introduzca la dirección TCP de la aplicación como URL HTTP o SSE. El modo conectado sigue usando la CLI como puente stdio.

Estas instrucciones se comprobaron con el código fuente de CamCraft posterior a v0.26.0 y con la documentación enlazada de los clientes. Los menús de los clientes pueden cambiar.

#### Localizar el ejecutable instalado

Use la ruta completa, no un comando sin ruta que dependa del PATH del cliente. Conserve la instalación completa, incluidos sus recursos.

| Sistema operativo e instalación | Ruta de la CLI | Ruta de la aplicación para el modo conectado |
|---|---|---|
| macOS, aplicación movida a `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Instalador de Windows, carpeta predeterminada por usuario | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Zip portable de Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB o RPM | `/usr/lib/camcraft/camcraft-cli` (también accesible mediante el envoltorio `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (también accesible mediante el envoltorio `/usr/bin/camcraft`) |
| Tarball de Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

En macOS, una ubicación distinta de la aplicación cambia el prefijo. El instalador de Windows hace de forma predeterminada una instalación por usuario. Su modo **all users** propone en cambio `%ProgramFiles%\camcraft`. Cualquiera de las dos carpetas se puede cambiar. Use la carpeta real que figura en el destino del acceso directo. Sustituya `%LOCALAPPDATA%` o `%ProgramFiles%` por la ruta completa antes de ponerla en una entrada del cliente; estas abreviaturas de la tabla no son variables portables de los clientes. Un archivo portable se puede extraer en cualquier sitio. Para AppImage, Flatpak o Snap, use el mecanismo de inicio de ese paquete; no dé por supuesto que su ejecutable interno tiene la ruta del tarball.

Las carpetas de Windows y Linux necesitan `assets/posts` y `assets/machines` junto al ejecutable. El paquete de macOS los guarda en `Contents/Resources/assets`. Los enlaces simbólicos al ejecutable instalado se admiten desde v0.25.0. Una **copia** del binario por sí sola no es una instalación: no puede encontrar esos recursos. No lo saque de su carpeta.

Los ejemplos siguientes usan la ruta de macOS. Sustitúyala por la ruta de su instalación antes de usarlos. En JSON, escape las barras invertidas de Windows, por ejemplo `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. En TOML, una cadena literal como `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` no necesita duplicar las barras invertidas. No ponga comillas de shell dentro del valor de un comando en JSON o TOML.

#### Elegir entre el modo sin interfaz y el conectado

| Cliente | Configuración sin interfaz | Configuración conectada |
|---|---|---|
| Claude Code | `claude mcp add` con el argumento final `mcp`, que se muestra más abajo | El mismo comando con `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` en JSON, `args: ["mcp"]` | La misma entrada con `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` en TOML, `args = ["mcp"]` | La misma tabla con `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` en JSON stdio, `args: ["mcp"]` | La misma entrada con `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Para el modo **conectado**, inicie primero la aplicación instalada. En un Terminal de macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

En Linux, escriba entre comillas la ruta completa de la aplicación instalada del mismo modo. En Windows PowerShell, use el operador de llamada y su ruta real, por ejemplo:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Mantenga esta aplicación abierta. Use el mismo puerto en la configuración del cliente. Desconecte los demás clientes conectados: la aplicación atiende a uno cada vez. Con el puerto `0`, lea el puerto seleccionado en el registro de la aplicación y sustituya `7777` en los ejemplos siguientes. El modo sin interfaz no necesita la aplicación y no comparte el documento ni el historial de deshacer de la ventana abierta. Cada proceso sin interfaz tiene su propio documento en memoria. Guarde el proyecto expresamente si necesita conservar los cambios posteriores después de que el proceso termine.

#### Claude Code

Ejecute **uno** de estos comandos en su shell. Las opciones que preceden a `--` pertenecen a Claude Code; el comando y los argumentos que van después pertenecen a CamCraft. El ámbito de usuario guarda la entrada en `~/.claude.json`, para todos los proyectos.

Sin interfaz:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Conectado:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

En Windows, use el mismo comando con la ruta del ejecutable de Windows entre comillas. No anteponga `&` a esa ruta: quien la ejecuta es Claude Code, no PowerShell. Para cambiar de modo, elimine la entrada anterior con `claude mcp remove --scope user camcraft` y, a continuación, añada la otra forma. Inicie una nueva sesión de Claude Code. Use `claude mcp get camcraft` o `/mcp` para consultar el estado de la conexión y los permisos de las herramientas. Consulte la [referencia de MCP de Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Abra **Settings > Developer > Edit Config**. Incorpore la entrada `camcraft` al objeto `mcpServers` existente; conserve sus otros servidores.

| Sistema operativo | Archivo de configuración |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Sin interfaz:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Conectado, después de iniciar la escucha en la aplicación:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Guarde, cierre Claude Desktop por completo y vuelva a abrirlo. Busque en **Connectors** las herramientas de CamCraft. CamCraft en sí no necesita ningún envoltorio Node.js ni `npx`. Consulte la [guía oficial de configuración de servidores locales](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Incorpore **una** tabla a `~/.codex/config.toml` (o a la configuración que esté en su `CODEX_HOME` personalizado). No declare la misma tabla dos veces. El archivo `.codex/config.toml` de un proyecto de confianza también puede contener esta entrada.

Sin interfaz:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Conectado:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Inicie una nueva sesión de Codex. `codex mcp list` muestra los servidores registrados; use `/mcp` en el cliente de terminal para consultar las herramientas disponibles. Consulte la [referencia de MCP de Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Use `.cursor/mcp.json` en el proyecto, o `~/.cursor/mcp.json` para todos los proyectos de este ordenador. Incorpore el servidor al objeto existente. Estos son ajustes locales del editor/CLI, no una configuración de Cloud Agent alojada.

Sin interfaz:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Conectado:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Guarde el archivo. Revise el servidor en los ajustes de MCP de Cursor, actívelo y vuelva a conectarlo si es necesario. Mantenga activada la aprobación de herramientas durante la primera comprobación. Consulte la [referencia de MCP de Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnóstico de la conexión

| Síntoma | Comprobación y acción |
|---|---|
| No se encuentra el ejecutable, aparece `ENOENT` o el proceso no arranca | Compruebe la ruta completa desde el entorno del cliente. Mantenga los espacios dentro de una sola cadena de comando. Use `camcraft-cli.exe` en Windows. El PATH de un terminal puede ser distinto del PATH de un cliente de escritorio. |
| `no posts folder found` o `no machines folder found` | Restaure el paquete completo. Use su ejecutable instalado o un enlace simbólico, no un binario copiado. Que la lista de herramientas se obtenga correctamente no demuestra por sí solo que los archivos de postprocesado estén presentes. |
| `camcraft-cli: mcp --connect ...` informa de que se ha rechazado la conexión | Primero inicie la aplicación con `--mcp-port 7777`. Haga coincidir el puerto. No configure HTTP/SSE. |
| El cliente conectado se queda esperando o se desconecta | Desconecte el otro cliente. Vuelva a conectar cuando haya transcurrido el tiempo de espera por inactividad de cinco minutos. Revise el registro de la aplicación y el registro MCP del cliente. |
| No hay herramientas después de editar la configuración | Compruebe la sintaxis JSON/TOML, reinicie o vuelva a conectar el cliente y revise en él el estado del servidor y los permisos. |
| Una herramienta rechaza una ruta de archivo | Lea el motivo que se indica. Use una ruta absoluta en el ordenador donde se ejecuta el servidor. Compruebe el acceso y las restricciones de la herramienta. En la ventana en vivo, `open_project` y `new_document` se niegan a reemplazar el documento abierto; use File > Open o File > New en la aplicación. No relaje un rechazo para lograr que una prueba se supere. |

## Qué puede hacer un agente

El flujo habitual es `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. La respuesta del servidor al primer mensaje del cliente lo indica así, y `get_job` devuelve el documento completo en cualquier momento. La lista de herramientas actual y de referencia definitiva es la que devuelva la llamada `tools/list` del cliente; los grupos siguientes son las herramientas del `main` actual.

| Área | Herramientas |
|---|---|
| Documento e historial | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Ayuda | `list_tips` |
| Modelos, grupos de modelos y geometrías compartidas | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Perfiles DXF y SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Texto para grabado | `insert_text` |
| Operaciones rápidas (formas definidas por cotas) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Texto con fuente de contorno (formas cerradas) | `insert_outline_text` |
| Amarres y decalajes de origen | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Utillajes y sujeción de la pieza | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Herramientas y portaherramientas | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materiales y parámetros de corte | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Hoja de preparación de la máquina | `export_setup_sheet_pdf` |
| Trabajo de simulación | `export_sim_job` |
| Cuerpos y números de herramienta | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Componentes y conjuntos de herramienta | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operaciones de mecanizado | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Carpetas de patrones | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Patrones de agujeros a partir de números (sin modelo) | `add_hole_pattern` |
| Anidado en chapa (disposición sin estado) | `nest_sheet` |
| Añadir a una lista de agujeros, o quitar de ella, un agujero seleccionado | `add_picked_hole`, `remove_picked_hole` |
| El plano inclinado (3+2) de una operación de mecanizado plana a partir de una cara plana seleccionada | `set_tilt_from_face` |
| Selección de geometría | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generación, verificación y postprocesado | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Inspección nominal Agie | `create_agie_inspection`, `export_agie_inspection` |
| Importación de mediciones de palpador | `import_probe_results` |

Las herramientas de pestañas de documento solo funcionan en una ventana en vivo conectada. `list_documents` devuelve identificadores estables e indica cuál es la pestaña activa. `activate_document` y `close_document` se niegan a actuar mientras un postprocesado se está ejecutando o deteniendo. Las demás herramientas MCP actúan sobre la pestaña activa; los cambios de pestaña en la GUI no se comunican al agente. El trabajo en espera aguarda hasta que su pestaña vuelva a estar activa.

Una geometría compartida es una lista de selecciones con nombre que las operaciones de mecanizado podrán compartir; las operaciones de mecanizado todavía no pueden vincularse a ninguna. `create_shared_geometry` admite `picks` (identificadores de `list_features` en modelos de pieza o perfiles DXF; las repeticiones exactas se descartan) y una etiqueta opcional, y asigna a la geometría una clave `GeometryN` estable. Las herramientas de cambio de nombre y de eliminación admiten la clave o la etiqueta. El cambio de nombre conserva la clave y las selecciones; la eliminación no modifica ningún modelo, y deshacer recupera sus selecciones. Cada cambio es un solo paso de deshacer, y una selección no válida, una etiqueta vacía o ya usada o un nombre desconocido se rechazan con un mensaje que indica el elemento, sin ningún cambio. `list_shared_geometries` es de solo lectura. Las geometrías compartidas se guardan en el archivo del proyecto; un proyecto que contenga alguna no se puede abrir con una compilación anterior.

`list_tips` devuelve los consejos de Help como datos. Es de solo lectura y no modifica ni el documento ni el historial de deshacer. Los mismos cuatro consejos están en **Help > Tips** en la ventana, y la página de inicio puede mostrar un consejo debajo de las acciones normales. El consejo de la página de inicio se oculta mientras se ejecuta una generación, una importación, un trabajo de IA o un precálculo de la pieza en bruto. **Don't show again** se guarda en las preferencias de cada usuario, y **Help > Tips** sigue disponible y puede restaurar el consejo de la página de inicio. **Show me** abre la página de la guía correspondiente a un consejo.

`finish_setup_guide` crea un nuevo amarre en una sola llamada. Su parámetro opcional `builtin` o `path` asigna al amarre su propia máquina, y su parámetro opcional `post` (el nombre de un postprocesado integrado de `list_posts`) le asigna su propio postprocesado; si se omite `post`, se usa el postprocesado del documento. Una llamada que establece un postprocesado pide confirmación primero, como cualquier cambio de postprocesado.

`list_operation_types` devuelve los parámetros de cada tipo de operación de mecanizado, sus tipos de datos y sus valores predeterminados; `list_tool_catalog` y `list_holder_library` devuelven las herramientas y los portaherramientas integrados que un agente puede añadir. `list_tool_catalog` admite un filtro: `kind` (por ejemplo `"drill"`), un intervalo `min_diameter` / `max_diameter` en mm, `query` (texto contenido en el nombre) y `compact: true` para filas cortas. El catálogo completo es demasiado largo para el límite de respuesta del panel de chat de IA.

`import_model` responde con `source`, el `path` y el `sha256` del archivo al que está vinculado el modelo, tanto en una primera importación como en una actualización. Admite archivos `.sc` y `.solidcraft` de SolidCraft. Una actualización también devuelve `changes`, deja desactualizadas las operaciones de mecanizado del modelo y no genera ni ejecuta el postprocesado. `set_model_link` pertenece al conjunto básico de herramientas que el panel AI Chat envía a un modelo local.

`turn_part` gira las piezas de un amarre como lo hacen las filas de giro de la página Setups. `deg` son tres ángulos alrededor de X, Y y Z: las piezas giran **hasta** esos ángulos respecto a como se modelaron o, con `by: true`, giran **en** esa cantidad desde su posición actual. `pivot` mantiene el punto de la pieza en el origen del sistema de coordenadas de pieza (`wcs_origin`, el valor predeterminado) o mantiene en su sitio el centro de los límites de las piezas (`part_centre`). `setup` indica el nombre del amarre; si se omite, se usa el amarre activo. Una llamada es un solo paso de deshacer. Se rechazan, con un mensaje que indica el elemento, un amarre desconocido, un `deg` que no sean tres números, otro pivote, un amarre sin ninguna pieza y un giro que no cambie nada.

`add_operation` y `edit_operation` admiten `rest.source` con cualquiera de las dos palabras que enumera `list_operation_types`, `entered_tool` o `previous_operations`. Una clave que el grupo rest no tiene, como `rest.previous_tool`, se sigue rechazando con un mensaje que la nombra.

En una operación de mecanizado `Drill`, `top_z` es el plano R de los ciclos de taladrado (donde termina el movimiento rápido y comienza el movimiento de avance, no la boca del agujero). Una `Drill` nueva toma como valor predeterminado de `top_z` 2 mm por encima de la parte superior del modelo (o 2 mm por encima de la parte superior de la pieza en bruto con `add_hole_pattern`). Si se establece `top_z` en la parte superior de un agujero, la operación de mecanizado se sigue generando y pasando por el postprocesado, con una nota `R plane on hole top:`.

En una operación de mecanizado `Contour`, `add_operation` y `edit_operation` admiten los parámetros opcionales `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, valores predeterminados `0.25`, `1`, `0`) y `finish_feed` (mm/min, positivo). Pasar `"finish": {}` activa la secuencia de acabado con sus valores predeterminados, `"finish": null` la elimina, `"finish_feed": null` borra el avance específico para que las pasadas de acabado y las pasadas en vacío hereden `feed`, y omitir cualquiera de las dos claves conserva su valor actual.

`add_accessory` admite `preset` para una mordaza blanda, uno de los nueve tamaños estándar (consulte [Sujeción de la pieza](@/guide/set-up/workholding.md)). `add_accessory` y `set_accessory` admiten `bolt_centres`, `screw` y `material` para una mordaza blanda; `null` borra los centros de los tornillos o el tornillo. Un ajuste predefinido desconocido, un `preset` en otro tipo de accesorio y un material desconocido se rechazan con un mensaje que indica el elemento.

### Referencia de herramientas y prompt para modelos locales

`camcraft-cli mcp reference` imprime una tabla Markdown con todas las herramientas, con sus argumentos y su descripción completa. Lee la misma tabla que `tools/list`, así que nunca está desactualizada. `camcraft-cli mcp prompt` imprime un prompt compacto para un modelo local (por ejemplo, mediante Ollama, LM Studio o `llama-server`): las reglas de trabajo y, a continuación, una línea por herramienta. El preajuste Local Prompt-JSON del panel AI Chat envía las mismas reglas.

### Alineación y orígenes

`align_part_cylinder` recibe un `pick` de pared cilíndrica de `list_features`. Elija `target: "x"`, `"y"` o `"z"` (por defecto, Z). El argumento opcional `flip` invierte el eje; `angle_deg` gira la pieza alineada alrededor de él. Esto cambia la alineación de la pieza, no el sistema de coordenadas de pieza.

`place_setup_origin` mantiene la rotación del sistema de coordenadas de pieza. Asigne a `source` el valor `model_box` o `stock_box`, con `point: "corner"` o `"centre"`. Use `source: "vertex"` con un `pick` de vértice para colocar el origen en un elemento geométrico del modelo. Ambas herramientas aceptan un `setup` con nombre; si se omite, se usa el amarre activo. Cada cambio es un solo paso de deshacer.

### Opciones de postprocesado

`get_post_options {}` lee las opciones del documento. Indique `setup` para leer las opciones resueltas de un amarre con nombre y el estado `follows_document`. `set_post_options` usa el mismo destino explícito: sin `setup` se cambia el documento, incluso cuando otro amarre está activo. Los campos omitidos conservan sus valores actuales.

Por ejemplo, `set_post_options {"setup":"Finish","per_op":true}` asigna a Finish sus propias opciones. `set_post_options {"setup":"Finish","follow":true}` hace que vuelva a seguir al documento. No combine `follow: true` con campos de opciones. Las opciones incluyen `skip_stops`, `per_op`, `threading` (`g32` o `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` y `explain`. Consulte `tools/list` para ver los valores aceptados.

`detect_holes` informa en su campo `skipped` de los agujeros que no crea: léalo antes de dar por hecho que cada agujero se ha convertido en una operación de mecanizado. Un mandrinado rechazado no se sustituye sin aviso por un taladrado. Con `model`, cada agujero tiene un `floor`: `through`, `confirmed` o `unresolved` (una salida en vacío, no un fondo).

### Simulación de CN externo

`simulate_gcode` está disponible mediante el MCP sin interfaz gráfica a través de stdio local. Proporcione un archivo normal local UTF-8 de confianza situado bajo el directorio de trabajo del servidor. La comprobación de la ruta es una convención para entradas de confianza. Una entrada de directorio puede cambiar entre la comprobación y la apertura. Los archivos están limitados a 16 MiB y a un presupuesto del analizador de 100,000 movimientos (cien mil). Los ciclos fijos cuentan según su expansión estimada antes de ejecutarse. Pase `path` y la `initial_position_mm` real como `[X, Y, Z]` en el sistema de referencia de pieza del primer movimiento. Use `tool_map` para vincular un número de herramienta del programa con una herramienta del documento, por ejemplo `{"7":"EM-0400-2FL"}`. Los demás números T usan los números de herramienta del documento. Indique `setup` para seleccionar un amarre con nombre u omítalo para usar el amarre activo. El valor por defecto de `dialect` es `rs274`. Consulte `tools/list` para ver los dialectos de código G ISO de fresado admitidos. PICOMAX Klartext queda fuera del alcance de esta herramienta.

La respuesta incluye el número de secciones y de movimientos, la pieza en bruto muestreada y la desviación cuando el amarre tiene un objetivo. Los hallazgos llevan números de línea del código fuente cuando están disponibles. Los problemas y las notas que afectan a todo el programa describen comprobaciones que no tienen línea de origen o que no se pudieron hacer. Los utillajes se evalúan por sus mallas cerradas, como en `verify`, así que una herramienta puede atravesar el hueco de un tornillo de banco. Un utillaje sin una malla cerrada se evalúa por su caja envolvente. El informe deja intactos el documento y sus operaciones de mecanizado generadas.

### Scripts de postprocesado

`list_posts {}` enumera los postprocesados integrados y los archivos `.cps` del usuario. Cada fila indica los tipos de máquina admitidos, las unidades de programa, la extensión de archivo y las opciones declaradas. `select_post {"post":"Haas"}` selecciona el postprocesado del documento en un solo paso de deshacer. Indique una ruta `.cps` para un script personalizado o `null` para el predeterminado.

`preview_post` ejecuta un script y devuelve el texto del programa sin escribir ningún archivo. Indique `source` o `path`, y un `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Omita `sample` para usar las operaciones de mecanizado del documento y sus máquinas montadas. Indique `machine` solo para una muestra. Un error del script devuelve `ok: false` y la línea del error, contando desde uno. `findings` da las advertencias con la forma de los hallazgos de `verify`.

Cuando la puerta de control del programa o una advertencia rechaza `post` o `preview_post`, la respuesta conserva su texto y añade contenido estructurado: `reason` (el mismo texto) y `findings`, con la forma de los hallazgos de `verify`. Un `post` que se ha escrito enumera sus propias advertencias en `findings`.

`save_post_script {"file":"my-post","source":"..."}` guarda en `CAMCRAFT_POSTS`, o en `camcraft/posts` dentro de la carpeta de datos del usuario. Indique un nombre de archivo simple. Use `"overwrite": true` para reemplazar un archivo existente. La aplicación en ejecución pide confirmación antes de guardar o seleccionar un postprocesado. Inicie el servidor sin interfaz gráfica (`camcraft-cli mcp`) con `--allow-post-save` para permitir guardar.

`get_readback {}` ejecuta el postprocesado montado del documento sin escribir ningún archivo. Puede comprobar un programa del postprocesado integrado Heidenhain Klartext en un sistema de referencia admitido. El informe orientativo da `verdict`, `blocks_post`, `findings` y el número de hallazgos omitidos (`more`). Cada hallazgo indica una regla, la gravedad, la línea del programa o `null`, y un mensaje. Para una salida no admitida, el veredicto es `not-checked` y el informe indica el motivo. Si el postprocesado rechaza el programa, la herramienta devuelve ese rechazo. La respuesta de `post` incluye un informe `readback` del programa que ha escrito, también cuando se usa un postprocesado alternativo.

<a id="agie-nominal-inspection"></a>

### Inspección nominal Agie

Monte la plantilla Classic 2S en el amarre activo. Coloque un DXF en la cara superior de una caja de referencia de 10 mm y fije el origen Z de pieza en su cara superior. Use `list_features` para identificar la cadena cerrada. Pase a `create_agie_inspection` su ID, el nombre del dibujo, el nombre de la operación de mecanizado, la herramienta de hilo de 0.25 mm y el centro del agujero de 3 mm. Las coordenadas de inicio son XY globales en milímetros. La operación de mecanizado no tiene ninguna condición de mecanizado y se puede guardar y volver a abrir.

Llame a `export_agie_inspection` con el nombre de la operación de mecanizado guardada y un directorio nuevo. La última parte del nombre del directorio proporciona el nombre base DOS en mayúsculas del archivo. El equivalente en la CLI es `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. El formulario de creación de la aplicación de escritorio está en **Setup → Post → Agie nominal inspection**. Seleccione la operación de mecanizado guardada para usar **Export Agie inspection setup**.

Importe la geometría ISO y mantenga su SBR junto al SBL durante la importación del script. Cree una pieza nueva y confirme que hay cero pasos de trabajo. La pieza nativa tiene longitud y anchura cero porque el XY físico de la pieza en bruto se desconoce. El contorno usa el origen de pieza del proyecto. El Z físico de la pieza en bruto y el recorrido sin un límite del recorrido de la máquina declarado siguen sin verificar. El trabajo selecciona el movimiento de aproximación perpendicular predeterminado del controlador. La sujeción, las trayectorias de la herramienta reales de entrada y de salida y los ajustes de erosión efectivos siguen sin verificar.

En el Classic 2S fuera de línea, la comprobación formal del trabajo informa de una tecnología sin definir (`Technologie: te definiëren`). La comprobación de la pieza completa informa además de que sus cotas son demasiado pequeñas (`Dimensions X, Y, Z: Waarde te laag`), porque la pieza de inspección registra cero para su longitud y su anchura desconocidas.

### Trabajo de simulación

`export_sim_job` escribe el trabajo de simulación de un amarre en un `directory` nuevo o vacío; `setup` es necesario cuando el proyecto tiene más de uno. Es la misma exportación que [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), donde se enumeran los archivos y los rechazos. No cambia ningún documento.

### Bibliotecas de herramientas y tablas de herramientas de máquina

`import_tool_library` y `export_tool_library` aceptan archivos `.camtools` nativos, así como tablas de herramientas `.csv` de Tormach PathPilot y bibliotecas `.TCM` de Hurco WinMax. Pase los argumentos opcionales `format` (`"auto"`, `"camtools"`, `"pathpilot"` o `"hurco"`) y `units` (`"mm"` o `"inch"`; para las tablas de controlador, por defecto son las unidades del documento). Una exportación `.TCM` de Hurco rechaza una herramienta cuyo portaherramientas no declara la longitud de la herramienta medida desde la línea de referencia del husillo (un perfil dibujado, un cuerpo importado, un conjunto apilado de componentes): exporte esa herramienta a `.camtools`. Consulte [Herramientas y bibliotecas de herramientas](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) para ver la correspondencia de campos y los rechazos.

### Componentes y conjuntos de herramienta

Una herramienta de plaquitas intercambiables se puede construir a partir de componentes: un portaherramientas o adaptador, un cuerpo de fresa con alojamientos para plaquitas y una plaquita. `list_tool_components` enumera los componentes integrados, su biblioteca de componentes y los componentes del documento. Con `compatible_with` conserva solo los componentes compatibles con uno dado, por ejemplo los cuerpos de fresa que admiten una plaquita. `set_tool_assembly` apila componentes del documento en una herramienta, y el diámetro, el radio de la esquina y el cuerpo del portaherramientas de la herramienta se derivan de la pila. `get_tool_assembly` vuelve a leer la pila. `upsert_tool_component` edita un componente compartido, y todas las herramientas construidas con él cambian en el mismo paso de deshacer. `set_tool_component_mesh` asigna a un componente su cuerpo a partir de un archivo STEP, STL u OBJ, colocado según su sistema de referencia de montaje, igual que el cuerpo de un husillo o de un torno. `edit_user_holder` edita un portaherramientas por su forma (cono, sujeción, diámetro del agujero, longitud del portaherramientas desde la línea de referencia, punta y diámetro máximo), como lo hace el formulario de portaherramientas, en un solo paso de deshacer. `sync_tool_component` incorpora al documento la copia de un componente que está en la biblioteca. `save_library_component` y `delete_library_component` cambian el archivo de su biblioteca de componentes. Son ediciones de archivo y no se pueden deshacer. Los componentes integrados son de solo lectura.

### Generación en segundo plano y cancelación

En el modo **Headless** (`camcraft-cli mcp`), `generate` se ejecuta en un hilo de trabajo en segundo plano (para `generate {}` sin nombres, una operación de mecanizado cada vez en el orden de operaciones del programa, saltando las operaciones que ya están actualizadas o que se eliminaron antes de que les llegara el turno). El modo conectado (`--connect`) sigue siendo síncrono.

Una operación de mecanizado rechazada no detiene un `generate` sin nombres: todas las operaciones posteriores se siguen generando, y cada generación es un paso real que se puede deshacer, como en la aplicación. La llamada responde entonces con un error que nombra cada operación de mecanizado rechazada, una línea por cada una en el orden de operaciones del programa, y una última línea `generated: A, B` con las operaciones que sí ha generado. Un `generate` con nombres regenera las operaciones que nombra, sea cual sea su estado. `cam.generate()` en un script funciona de la misma manera. Para reconstruir todas las operaciones de mecanizado, estén actualizadas o no, consulte [Regenerar todo](@/guide/automate/mcp-regenerate-all.md).

Mientras se ejecuta un proceso de trabajo de `generate` sin interfaz gráfica:

- Las demás llamadas responden de inmediato en el hilo de la sesión, así que las respuestas JSON-RPC pueden llegar en un orden distinto al de las solicitudes (se emparejan por `id`).
- `get_job` lee de inmediato el documento en uso e informa del estado actual de la operación de mecanizado (`"never"` o `"stale"`) hasta que el proceso de trabajo haya terminado y entregue la trayectoria de la herramienta (`"ok"`).
- `save_project` responde de inmediato y escribe el documento tal como está en ese momento, sin la trayectoria de la herramienta que aún no se ha entregado (se siguen aplicando las reglas normales de `overwrite` para archivos de solo lectura y archivos desactualizados).
- Un segundo `generate` se rechaza mientras hay un subproceso de trabajo activo, también mientras un subproceso cancelado todavía se está deteniendo (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` y `new_document` se rechazan mientras se ejecuta un subproceso de trabajo (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Se permite editar o deshacer la operación de mecanizado de destino mientras se ejecuta su subproceso de trabajo, pero, cuando el subproceso ha terminado, CamCraft comprueba que la operación de mecanizado y la trayectoria de la herramienta en caché sigan coincidiendo con lo que se preparó; si han cambiado, el resultado se descarta y `generate` responde con un error (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Eliminar la operación de mecanizado de destino mientras se ejecuta su subproceso de trabajo (`delete_operation`, un `undo` de su adición o un cambio de nombre) detiene la generación. La llamada que la eliminó responde primero. A continuación, `generate` responde de inmediato con un error (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), con una línea `not generated: A, B` para las operaciones de mecanizado en cola que deja sin generar. El subproceso se cancela como se indica más abajo y libera su plaza cuando llega a su siguiente punto de cancelación.
- Enviar la notificación JSON-RPC `notifications/cancelled` con `{ "requestId": <id> }` cancela el `generate` en modo headless que coincida: se vacían las operaciones de mecanizado que quedan en cola, no se envía ninguna respuesta para la notificación ni para el id de la solicitud cancelada, y cualquier resultado en curso se descarta sin tocar el documento ni el historial de deshacer. Los generadores compatibles comprueban la cancelación de forma cooperativa para detenerse antes y liberar la plaza del subproceso de trabajo: la escalera de niveles de la cajera 3D y los anillos de nivel constante (waterline) en cada nivel Z, la familia de barrido (Parallel, Scallop, Blend y Swarf) en su siguiente línea, la solevación Morph en su siguiente nivel, las pasadas Pencil y Corner en su siguiente arista o tramo, la comprobación del mango y del portaherramientas del verificador en cada altura de corte, y los límites de inicio y posteriores al mecanizado de restos de un trabajo de generación. Un generador cancelado no devuelve ninguna trayectoria de la herramienta. Las demás pasadas liberan la plaza solo cuando han terminado su paso actual, por lo que un segundo `generate` puede rechazarse durante un tiempo. Al recibir EOF en la entrada estándar, el servidor espera a que un subproceso activo no cancelado haya terminado y escrito su respuesta antes de salir.

### Anidado en chapa

`nest_sheet` coloca piezas 2D sobre chapas rectangulares y responde con la disposición como una propuesta sin estado: las colocaciones en cada chapa, las cantidades y el aprovechamiento, y las piezas sin colocar con el motivo que da el solucionador. Cada colocación indica `tx`, `ty`, `angle_deg` y `mirrored`. Aplíquelos en este orden: refleje en X (`x` a `-x`) cuando `mirrored` esté activado, después gire en sentido antihorario alrededor del origen de las coordenadas de la pieza según `angle_deg` y después desplace según `tx` y `ty`. En una pieza reflejada a 90 o 270 grados, un orden distinto da una posición distinta.

## Sesión de ejemplo

Cada llamada es un `tools/call`; las respuestas que siguen están abreviadas.

1. `import_model { "path": "bracket.step" }` - el modelo se añade al documento.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - pieza en bruto para el amarre activo. Una caja o un cilindro conserva la posición de la pieza en bruto en forma de caja o cilindro del amarre (por ejemplo, después de `fit_stock`); indique `origin` ([x, y, z], mm) para colocarla. Un amarre que todavía no tiene pieza en bruto, o que tiene una pieza en bruto procedente de un modelo, empieza en el origen. Una pieza en bruto procedente de un modelo se asienta sobre su modelo y rechaza `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - la herramienta se incorpora al documento.
4. `list_operation_types {}` y después `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - una operación de mecanizado creada con los valores predeterminados de su tipo. Todavía no está generada.
5. `generate {}` - trayectorias de la herramienta para cada operación de mecanizado que no esté actualizada.
6. `verify {}` - hallazgos por operación de mecanizado y el control previo al postprocesado a nivel de programa; `"ok"` es verdadero solo cuando se escribiría un postprocesado.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - los nombres de los archivos escritos, o los motivos del rechazo.
8. `undo {}` - revierte el último cambio si el resultado no es el que usted quería.

## El panel AI Chat

La ventana tiene un panel acoplable para hablar con un modelo de IA sin salir de la aplicación. Ábralo desde **View > Panels > AI Chat**; se abre junto a Properties. Llama a las mismas herramientas MCP que un agente externo, así que cada edición es un comando que se puede deshacer y pasa las mismas comprobaciones.

Lo que ofrece el panel:

- **Provider** y **Model**. Los proveedores son Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON y Local Q&A (Read-Only). **Choose model** muestra la lista de modelos del proveedor. Las líneas que hay debajo indican dónde se ejecuta el proveedor y qué puede hacer el modelo.
- **Offline only** rechaza cualquier ajuste preestablecido de nube antes de que se envíe nada.
- **Attach selection** envía su selección actual junto con la petición. Está desactivado hasta que usted lo marque. **Attach screenshot** está deshabilitado: el panel indica que la captura de pantalla de la vista gráfica no está disponible.
- Un cuadro **Prompt** con **Send** y **Cancel**. Cada herramienta que llama el modelo aparece como una tarjeta con su estado.
- Un modelo con herramientas ejecuta la mayoría directamente, pero pide permiso antes de usar una herramienta que hace el postprocesado, elimina algo (cada herramienta `delete_`), sustituye el documento, lee o escribe un archivo (cualquier llamada con `path` u `output`), o cambia la máquina, el postprocesado, la cuna basculante (trunnion), el trabajo de chapa, el modo de pieza en el husillo o la capacidad nominal de la sujeción de la pieza. Ejemplos: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** y **load_machine**. Un modelo local sin herramientas, así como **Local Prompt-JSON**, piden permiso antes de cada herramienta que cambia el documento. **Local Q&A (Read-Only)** no ejecuta ninguna herramienta y muestra un aviso destacado. La solicitud de permiso muestra **Confirmation required**, la herramienta y sus argumentos, con **Allow** y **Deny**. Deny indica al modelo que el usuario se ha negado.
- **Undo Turn** revierte con un solo clic todos los cambios de un turno del chat. Queda deshabilitado, y rechaza la acción, una vez que usted ha hecho a mano una edición posterior.

El panel nativo de escritorio se conecta a los proveedores de nube y a Ollama en local. Las claves se toman primero de las variables de entorno, o bien del llavero del sistema operativo mediante **Set API key...** en el panel. Todos los ajustes preestablecidos locales del panel usan Ollama, y el panel no tiene un campo para el endpoint. Consulte [Usar IA con CamCraft](@/guide/automate/ai.md) para ver la configuración de los proveedores, los clientes externos, las limitaciones actuales y cuatro tareas CAM resueltas.

## Deshacer y rehacer

Cada herramienta que modifica algo es un solo paso de deshacer, y `undo` / `redo` recorren el mismo historial que Ctrl+Z / Ctrl+Y. En el modo conectado, ese es el historial de la ventana abierta, así que usted puede deshacer a mano un paso de un agente, y el agente puede deshacer los pasos que ha hecho usted.

## Rechazos

Una herramienta que no puede hacer lo que se le ha pedido responde con un error que nombra la herramienta y el motivo, por ejemplo `edit_operation: ...`, y el documento no cambia. Un argumento que la herramienta no conoce se rechaza en lugar de ignorarse, de modo que una errata nunca se interpreta como "done" (hecho). Se aplican los mismos motivos que da la ventana: consulte [Cómo leer un rechazo](@/guide/reference/refusals.md). Un fallo interno inesperado se captura y se notifica como un rechazo; no finaliza la sesión.

`save_project` sobre el último archivo abierto o guardado se rechaza cuando ese archivo ha cambiado en el disco después de que la sesión lo abriera o lo guardara. Por ejemplo, lo ha escrito una segunda ventana de CamCraft, un `git pull` o un compañero en una carpeta compartida. El error nombra el archivo. Guarde en una ruta distinta, o vuelva a llamar a la herramienta con `overwrite: true` para sustituir el archivo. En la ventana, Save muestra un aviso en el mismo caso.

Algunas ediciones se completan con un campo `warning` de nivel superior en lugar de un rechazo. En una cajera **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` y `set_operation_area` incluyen `"warning"` cuando la herramienta no tiene ninguna posición dentro de la región exacta en la que `generate` hará el corte (después de restar el radio de la herramienta y `stock_to_leave`), para advertir de que `generate` la rechazará por ser más estrecha que la herramienta. En cambio, un `edit_operation` de una operación **Slot** que cambie `width`, `stock_to_leave` o `floor_radius` de modo que la herramienta sea más ancha que `width - 2 * stock_to_leave` se rechaza directamente y deja el documento sin cambios.

## Seguridad

Un agente está sujeto a las mismas reglas que usted. `verify` informa de lo que bloquearía el postprocesado, y `post` lo rechaza e indica sus motivos cuando una operación de mecanizado está desactualizada, las comprobaciones propias de una operación de mecanizado han encontrado algo inseguro, la simulación encuentra un sobrecorte o se supera un límite de la máquina. Un agente no tiene ninguna forma de saltarse estas comprobaciones. Un programa postprocesado se sigue probando de la manera habitual: revíselo en el visor de código G y pruébelo en la máquina (corte en vacío, bloque a bloque, corrector de avance reducido) antes de cortar material. Consulte [Postprocesado](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Primera comprobación

Revise primero el estado del servidor de CamCraft y la lista de herramientas en el cliente. Obtener la lista de herramientas (`tools/list`) no requiere ninguna petición al modelo ni ninguna llamada de pago al proveedor. Si usa una petición a un agente, su proveedor puede facturar esa conversación:

> Use únicamente el servidor CamCraft. Liste sus herramientas y después llame a `list_operation_types` con `{}`. Indique los tipos de operación de mecanizado disponibles. No importe, edite, genere, guarde ni ejecute el postprocesado de nada.

El éxito consiste en una lista de herramientas no vacía y un resultado con tipos de operación de mecanizado, parámetros y valores predeterminados, no solo en que el modelo diga que se ha conectado. En el modo conectado, llame también a `get_job` y compare su amarre con la ventana abierta. Esto es de solo lectura. En el modo headless, es normal que haya un trabajo independiente vacío. Ninguna de las dos comprobaciones demuestra que un programa de mecanizado sea seguro. Si falla, lea [Diagnóstico de la conexión](#connection-diagnostics) antes de pedir cualquier edición.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
