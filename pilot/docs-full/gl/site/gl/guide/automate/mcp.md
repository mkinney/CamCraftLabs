+++
title = "Axentes de IA (MCP)"
description = "Permita que un axente de IA manexe CamCraft: configuración, modos de execución, ferramentas, desfacer e seguridade."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

CamCraft inclúe un servidor [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Un axente de IA conectado a el pode construír un traballo do mesmo xeito que o faría vostede na xanela: importar un modelo, definir a peza en bruto, engadir ferramentas e operacións, xerar traxectorias de ferramenta, verificalas, posprocesar o programa NC e desfacer o que fixo. Cada cambio que fai un axente executa a mesma orde que se pode desfacer que usa a xanela, polo que as comprobacións e o historial de desfacer se comportan de forma idéntica.

## Iniciar o servidor

O servidor forma parte da ferramenta de liña de ordes:

```
camcraft-cli mcp
```

Comunícase mediante JSON-RPC 2.0 pola entrada e a saída estándar, cunha mensaxe por liña (o transporte stdio de MCP), polo que nunca se imprime nada máis en stdout. Normalmente non se executa a man: un cliente MCP iníciao como proceso fillo e fala con el.

### Modos de execución

| Modo | Inicio | O que manexa o axente |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Un só documento que o servidor mantén en memoria. Sen xanela. |
| **Conectado á aplicación aberta** | Inicie a aplicación con `camcraft-ui --mcp-port <port>` (ou defina `CAMCRAFT_MCP_PORT`) e despois o cliente executa `camcraft-cli mcp --connect 127.0.0.1:<port>` | O documento da xanela aberta, en directo: vostede ve traballar o axente, e os seus pasos quedan no historial de desfacer da xanela. |

O modo conectado está desactivado a menos que o solicite. A aplicación só escoita no enderezo de bucle local (127.0.0.1), atende un só cliente de cada vez e, de forma predeterminada, desconecta un cliente que non envía ningunha liña completa durante 300 segundos. Unha sesión `--mcp-port` activa tamén cede o sitio despois de 30 minutos (ou despois de `--mcp-idle-timeout` cando ese valor é maior) se outro cliente agarda para conectarse. Un cliente en cola que enviou unha mensaxe antes dun peche limpo aínda conta como agardando, porque TCP non pode distinguir un peche limpo dun medio peche do lado de escritura que agarda unha resposta. O porto `0` escolle un porto libre.

Defina `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` para un período de inactividade máis longo. `CAMCRAFT_MCP_IDLE_TIMEOUT` fornece o mesmo valor; a opción ten prioridade. Use segundos enteiros non negativos que caiban nun enteiro sen signo de 64 bits. `0` desactiva a caducidade por inactividade, tamén despois da autenticación na ligazón da interface de usuario, e desactiva a cesión da sesión aos 30 minutos. Unha variable de contorno baleira usa o valor predeterminado. Un valor non válido detén o inicio cun erro que o nomea. A ligazón da interface de usuario segue a requirir un hello válido nun prazo de cinco segundos. Os límites de liña, a propiedade por un só cliente e o apagado non cambian. Defina esta opción na aplicación, non na ponte stdio. A ponte non se volve conectar automaticamente cando a aplicación pecha unha conexión.

<a id="setting-up-an-mcp-client"></a>

### Configurar un cliente MCP

Use no seu cliente un servidor **stdio local**. O cliente inicia `camcraft-cli`; non introduza o enderezo TCP da aplicación como URL HTTP ou SSE. O modo conectado segue a usar a CLI como ponte stdio.

Estas instrucións comprobáronse co código fonte de CamCraft posterior á v0.26.0 e coa documentación dos clientes ligada. Os menús dos clientes poden cambiar.

#### Localizar o executable instalado

Use a ruta completa, non un comando sen ruta que dependa do PATH do cliente. Conserve a instalación completa, incluídos os seus recursos.

| SO e instalación | Ruta da CLI | Ruta da aplicación para o modo conectado |
|---|---|---|
| macOS, coa aplicación movida a `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Instalador de Windows, cartafol predeterminado por usuario | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Zip portable de Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| DEB ou RPM de Linux | `/usr/lib/camcraft/camcraft-cli` (tamén accesible a través de `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (tamén accesible a través de `/usr/bin/camcraft`) |
| Arquivo tar de Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

En macOS, unha localización distinta da aplicación cambia o prefixo. O instalador de Windows fai de forma predeterminada unha instalación por usuario. O seu modo **all users** propón `%ProgramFiles%\camcraft` no seu lugar. Calquera dos dous cartafoles pódese cambiar. Use o cartafol real que aparece no destino do atallo. Substitúa `%LOCALAPPDATA%` ou `%ProgramFiles%` pola ruta completa antes de poñela nunha entrada do cliente; estas abreviaturas da táboa non son variables portables dos clientes. Un arquivo portable pódese extraer en calquera lugar. Para AppImage, Flatpak ou Snap, use o mecanismo de inicio dese paquete; non supoña que o seu executable interno ten a ruta do arquivo tar.

Os cartafoles de Windows e Linux necesitan `assets/posts` e `assets/machines` xunto ao executable. O paquete de macOS gárdaos en `Contents/Resources/assets`. As ligazóns simbólicas ao executable instalado admítense desde a v0.25.0. Unha **copia** só do binario non é unha instalación: non pode atopar eses recursos. Non o mova fóra do seu cartafol.

Os exemplos seguintes usan a ruta de macOS. Substitúaa pola ruta da súa instalación antes de usalos. En JSON, escape as barras invertidas de Windows, por exemplo `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. En TOML, unha cadea literal como `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` non necesita barras invertidas dobres. Non poña comiñas do intérprete de comandos dentro do valor dun comando JSON ou TOML.

#### Escoller entre o modo sen xanela e o conectado

| Cliente | Configuración sen xanela | Configuración conectada |
|---|---|---|
| Claude Code | `claude mcp add` co argumento final `mcp`, que se mostra máis abaixo | O mesmo comando con `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | A mesma entrada con `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | A mesma táboa con `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | A mesma entrada con `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Para o modo **conectado**, inicie primeiro a aplicación instalada. Nun Terminal de macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

En Linux, poña entre comiñas a ruta completa da aplicación instalada da mesma maneira. En Windows PowerShell, use o operador de chamada e a súa ruta real, por exemplo:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Manteña aberta esta aplicación. Use o mesmo porto na configuración do cliente. Desconecte os outros clientes conectados: a aplicación atende só un á vez. Para o porto `0`, lea o porto escollido no rexistro da aplicación e substitúa `7777` máis abaixo. O modo sen xanela non necesita a aplicación e non comparte o documento nin o historial de desfacer da xanela aberta. Cada proceso sen xanela ten o seu propio documento en memoria. Garde o proxecto explicitamente se necesita conservar as edicións posteriores despois de que o proceso remate.

#### Claude Code

Execute **un** destes comandos no seu intérprete de comandos. As opcións anteriores a `--` pertencen a Claude Code; o comando e os argumentos posteriores pertencen a CamCraft. O ámbito de usuario garda a entrada en `~/.claude.json`, para todos os proxectos.

Sen xanela:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Conectado:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

En Windows, use o mesmo comando cunha ruta do executable de Windows entre comiñas. Non poña `&` diante desa ruta: quen a inicia é Claude Code, non PowerShell. Para cambiar de modo, elimine a entrada antiga con `claude mcp remove --scope user camcraft` e despois engada a outra forma. Inicie unha nova sesión de Claude Code. Use `claude mcp get camcraft` ou `/mcp` para comprobar o estado da conexión e os permisos das ferramentas. Consulte a [referencia de MCP de Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Abra **Settings > Developer > Edit Config**. Combine a entrada `camcraft` co obxecto `mcpServers` existente; conserve os demais servidores.

| SO | Ficheiro de configuración |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Sen xanela:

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

Conectado, despois de iniciar a escoita da aplicación:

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

Garde, peche completamente Claude Desktop e volva abrilo. Comprobe en **Connectors** que están as ferramentas de CamCraft. CamCraft en si non necesita ningún envoltorio de Node.js nin de `npx`. Consulte a [guía oficial de configuración de servidores locais](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Incorpore **unha** táboa en `~/.codex/config.toml` (ou na configuración que estea no seu `CODEX_HOME` personalizado). Non declare a mesma táboa dúas veces. O ficheiro `.codex/config.toml` dun proxecto de confianza tamén pode conter esta entrada.

Sen xanela:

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

Inicie unha nova sesión de Codex. `codex mcp list` mostra os servidores rexistrados; use `/mcp` no cliente de terminal para examinar as ferramentas dispoñibles. Consulte a [referencia de MCP de Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Use `.cursor/mcp.json` no proxecto, ou `~/.cursor/mcp.json` para todos os proxectos deste computador. Combine o servidor co obxecto existente. Estes son axustes locais do editor/CLI, non unha configuración de Cloud Agent aloxada.

Sen xanela:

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

Garde o ficheiro. Comprobe o servidor nos axustes de MCP de Cursor, actíveo e volva conectalo se é necesario. Manteña activada a aprobación das ferramentas durante a primeira comprobación. Consulte a [referencia de MCP de Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnóstico da conexión

| Síntoma | Comprobación e acción |
|---|---|
| Non se atopa o executable, `ENOENT`, ou o proceso non se inicia | Comprobe a ruta completa desde o contorno do cliente. Manteña os espazos dentro dunha soa cadea de comando. Use `camcraft-cli.exe` en Windows. O PATH dun terminal pode ser distinto do PATH dun cliente de escritorio. |
| `no posts folder found` ou `no machines folder found` | Restaure o paquete completo. Use o seu executable instalado ou unha ligazón simbólica, non un binario copiado. Que a lista de ferramentas se obteña correctamente non demostra por si só que os recursos dos posprocesadores estean presentes. |
| `camcraft-cli: mcp --connect ...` informa de que se rexeitou a conexión | Inicie primeiro a aplicación con `--mcp-port 7777`. Faga coincidir o porto. Non configure HTTP/SSE. |
| O cliente conectado queda á espera ou desconéctase | Desconecte o outro cliente. Volva conectarse despois do límite de inactividade de cinco minutos. Comprobe o rexistro da aplicación e o rexistro MCP do cliente. |
| Non hai ferramentas despois de editar a configuración | Comprobe a sintaxe JSON/TOML, reinicie ou volva conectar o cliente e examine o estado do servidor e os permisos nel. |
| Unha ferramenta rexeita a ruta dun ficheiro | Lea o motivo que se indica. Use unha ruta absoluta no computador que executa o servidor. Comprobe o acceso e as restricións da ferramenta. Nunha sesión en directo, `open_project` e `new_document` néganse a substituír o documento aberto; use File > Open ou File > New na aplicación. Non relaxe un rexeitamento para conseguir que se supere unha proba. |

## Que pode facer un axente

O fluxo habitual é `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. A resposta do servidor á primeira mensaxe do cliente di iso mesmo, e `get_job` devolve o documento enteiro en calquera momento. A lista de ferramentas actual e autorizada é a que devolva a chamada `tools/list` do cliente; os grupos seguintes son as ferramentas da `main` actual.

| Área | Ferramentas |
|---|---|
| Documento e historial | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Axuda | `list_tips` |
| Modelos, grupos de modelos e xeometrías compartidas | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Perfís DXF e SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Texto para gravado | `insert_text` |
| Operacións rápidas (formas a partir de cotas) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Texto con tipo de letra de contorno (formas pechadas) | `insert_outline_text` |
| Amarres e ceros peza | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Útiles e suxeición de pezas | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Ferramentas e portaferramentas | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materiais e parámetros de corte | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Folla de mecanización | `export_setup_sheet_pdf` |
| Traballo de simulación | `export_sim_job` |
| Corpos e números de ferramenta | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Compoñentes e conxuntos de ferramenta | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operacións | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Cartafoles de patróns | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Patróns de furados a partir de números (sen modelo) | `add_hole_pattern` |
| Distribución de pezas na chapa (disposición sen estado) | `nest_sheet` |
| Engadir ou quitar un furado seleccionado dunha lista de furados | `add_picked_hole`, `remove_picked_hole` |
| O plano inclinado (3+2) dunha operación plana a partir dunha cara plana seleccionada | `set_tilt_from_face` |
| Selección de xeometría | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Xerar, verificar, posprocesar | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Inspección nominal Agie | `create_agie_inspection`, `export_agie_inspection` |
| Importación de medicións do palpador | `import_probe_results` |

As ferramentas de lapelas de documentos só funcionan nunha xanela en directo conectada. `list_documents` devolve ID estables e identifica a lapela activa. `activate_document` e `close_document` néganse a actuar mentres un posprocesado está en execución ou deténdose. As outras ferramentas MCP actúan sobre a lapela activa; os cambios de lapela na interface gráfica non se comunican ao axente. O traballo en espera agarda ata que a súa lapela volva estar activa.

Unha xeometría compartida é unha lista de seleccións con nome que as operacións poderán compartir; as operacións aínda non se poden vincular a ningunha. `create_shared_geometry` acepta `picks` (ID de `list_features` en modelos de peza ou perfís DXF; as repeticións exactas descártanse) e unha etiqueta opcional, e asigna á xeometría unha clave `GeometryN` estable. As ferramentas de cambio de nome e de eliminación aceptan a clave ou a etiqueta. O cambio de nome conserva a clave e as seleccións; a eliminación non toca ningún modelo, e desfacer recupera as súas seleccións. Cada cambio é un só paso de desfacer, e unha selección non válida, unha etiqueta baleira ou xa usada ou un nome descoñecido rexéitanse cunha mensaxe que os nomea, sen cambiar nada. `list_shared_geometries` é só de lectura. As xeometrías compartidas gárdanse no ficheiro do proxecto; un proxecto que conteña algunha non se pode abrir cunha compilación máis antiga.

`list_tips` devolve os consellos da axuda como datos. É só de lectura e non cambia nin o documento nin o historial de desfacer. Os mesmos catro consellos están en **Help > Tips** na xanela, e a páxina de inicio pode mostrar un consello debaixo das accións normais. O consello da páxina de inicio está oculto mentres se executa unha xeración, unha importación, un traballo de IA ou un precálculo da peza en bruto. **Don't show again** gárdase nas preferencias de cada usuario, e **Help > Tips** segue dispoñible e pode restaurar o consello da páxina de inicio. **Show me** abre a páxina da guía correspondente a un consello.

`finish_setup_guide` crea un novo amarre nunha soa chamada. O parámetro opcional `builtin` ou `path` dálle ao amarre a súa propia máquina, e o parámetro opcional `post` (o nome dun posprocesador integrado de `list_posts`) dálle o seu propio posprocesador; se se omite `post`, segue o posprocesador do documento. Unha chamada que establece un posprocesador pide antes confirmación, como calquera cambio do posprocesador.

`list_operation_types` devolve os parámetros de cada clase de operación, os seus tipos e valores predeterminados; `list_tool_catalog` e `list_holder_library` devolven as ferramentas e os portaferramentas integrados que un axente pode engadir. `list_tool_catalog` admite un filtro: `kind` (por exemplo `"drill"`), un intervalo `min_diameter` / `max_diameter` en mm, `query` (texto no nome) e `compact: true` para obter filas curtas. O catálogo enteiro é demasiado longo para o límite de resposta do panel de conversa de IA.

`import_model` responde con `source`, co `path` e o `sha256` do ficheiro ao que está vinculado o modelo, tanto nunha primeira importación como nunha actualización. Acepta ficheiros `.sc` e `.solidcraft` de SolidCraft. Unha actualización tamén devolve `changes`, deixa desactualizadas as operacións do modelo e non xera nin posprocesa. `set_model_link` pertence ao conxunto básico de ferramentas que o panel AI Chat envía a un modelo local.

`turn_part` xira as pezas dun amarre como o fan as filas de xiro da páxina Setups. `deg` son tres ángulos arredor de X, Y e Z: as pezas xiran **ata** eses ángulos desde a posición en que foron modeladas ou, con `by: true`, **nesa cantidade** desde onde están agora. `pivot` mantén o punto da peza na orixe do WCS (`wcs_origin`, o valor predeterminado) ou mantén no seu sitio o centro dos límites das pezas (`part_centre`). `setup` indica o nome do amarre; sen el úsase o amarre activo. Unha chamada é un só paso de desfacer. Rexéitase, cunha mensaxe que nomea o problema, ante un amarre descoñecido, un `deg` que non sexa tres números, outro pivote, un amarre sen ningunha peza e un xiro que non cambie nada.

`add_operation` e `edit_operation` admiten `rest.source` con calquera das dúas palabras que `list_operation_types` enumera, `entered_tool` ou `previous_operations`. Unha clave que o grupo rest non ten, como `rest.previous_tool`, segue a rexeitarse cunha mensaxe que a nomea.

Nunha operación `Drill`, `top_z` é o plano R dos ciclos de tradeado (onde remata o movemento rápido e comeza o movemento de avance, non a boca do furado). Nunha operación `Drill` nova, `top_z` queda por defecto 2 mm por riba da parte superior do modelo (ou 2 mm por riba da parte superior da peza en bruto para `add_hole_pattern`). Se se pon `top_z` na parte superior dun furado, aínda se xera e se posprocesa, cunha nota `R plane on hole top:`.

Nunha operación `Contour`, `add_operation` e `edit_operation` admiten de forma opcional `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, cos valores predeterminados `0.25`, `1`, `0`) e `finish_feed` (mm/min positivos). Ao pasar `"finish": {}` actívase a secuencia cos seus valores predeterminados, `"finish": null` elimínaa, `"finish_feed": null` borra o avance específico de modo que as pasadas de acabado e as pasadas de acabado repetidas á mesma profundidade herdan `feed`, e ao omitir calquera das dúas claves consérvase o seu valor actual.

`add_accessory` admite `preset` para unha gadoupa branda, un dos nove tamaños estándar (consulte [Suxeición de pezas](@/guide/set-up/workholding.md)). `add_accessory` e `set_accessory` admiten `bolt_centres`, `screw` e `material` para unha gadoupa branda; `null` borra os centros dos parafusos ou o parafuso. Un axuste predefinido descoñecido, un `preset` noutro tipo de accesorio e un material descoñecido rexéitanse cunha mensaxe que os nomea.

### Referencia das ferramentas e prompt para modelos locais

`camcraft-cli mcp reference` imprime unha táboa en Markdown con todas as ferramentas, cos seus argumentos e a súa descrición completa. Le a mesma táboa que `tools/list`, polo que nunca queda desactualizada. `camcraft-cli mcp prompt` imprime un prompt compacto para un modelo local (por exemplo mediante Ollama, LM Studio ou `llama-server`): as regras de traballo e despois unha liña por ferramenta. O axuste predefinido Local Prompt-JSON do panel AI Chat envía as mesmas regras.

### Aliñamento e orixes

`align_part_cylinder` admite un `pick` de parede cilíndrica obtido de `list_features`. Escolla `target: "x"`, `"y"` ou `"z"` (Z por defecto). O parámetro opcional `flip` inverte o eixe; `angle_deg` xira a peza aliñada arredor del. Isto cambia o aliñamento da peza, non o WCS.

`place_setup_origin` conserva a rotación do WCS. Estableza `source` como `model_box` ou `stock_box`, con `point: "corner"` ou `"centre"`. Use `source: "vertex"` cun `pick` de vértice para situala sobre unha característica. As dúas ferramentas admiten un `setup` con nome; se se omite, úsase o amarre activo. Cada cambio é un só paso de desfacer.

### Opcións do posprocesador

`get_post_options {}` le as opcións do documento. Indique `setup` para ler as opcións resoltas dun amarre con nome e o estado `follows_document`. `set_post_options` usa o mesmo destino explícito: sen `setup` cambia o documento, mesmo cando hai outro amarre activo. Os campos omitidos conservan os seus valores actuais.

Por exemplo, `set_post_options {"setup":"Finish","per_op":true}` dálle a Finish as súas propias opcións. `set_post_options {"setup":"Finish","follow":true}` fai que volva seguir o documento. Non combine `follow: true` con campos de opcións. As opcións inclúen `skip_stops`, `per_op`, `threading` (`g32` ou `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` e `explain`. Lea `tools/list` para ver os valores aceptados.

`detect_holes` informa no seu campo `skipped` dos furados que non crea: léao antes de dar por feito que cada furado se converteu nunha operación. Un Bore rexeitado non se substitúe sen aviso por Drill (tradeado). Con `model`, cada furado ten un `floor`: `through`, `confirmed` ou `unresolved` (unha saída ao baleiro, non un fondo).

### Simulación de NC externo

`simulate_gcode` está dispoñible a través do MCP sen interface gráfica sobre stdio local. Forneza un ficheiro local normal en UTF-8, de confianza, situado dentro do directorio de traballo do servidor. A comprobación da ruta é unha convención para entradas de confianza. Unha entrada de directorio pode cambiar entre a comprobación e a apertura. Os ficheiros están limitados a 16 MiB e a un máximo para o analizador de 100,000 (cen mil) movementos. Os ciclos fixos cóntanse pola súa expansión estimada antes de executarse. Pase `path` e o `initial_position_mm` real como `[X, Y, Z]` no sistema de traballo do primeiro movemento. Use `tool_map` para vincular un número de ferramenta do programa a unha ferramenta do documento, por exemplo `{"7":"EM-0400-2FL"}`. Os demais números T usan os números de ferramenta do documento. Forneza `setup` para seleccionar un amarre con nome ou omítao para usar o amarre activo. O valor predeterminado de `dialect` é `rs274`. Consulte `tools/list` para ver os dialectos de código G ISO de fresado admitidos. PICOMAX Klartext queda fóra do alcance desta ferramenta.

A resposta inclúe o número de seccións e de movementos, a peza en bruto mostreada e a desviación cando o amarre ten un obxectivo. Os achados levan os números de liña do código fonte cando están dispoñibles. Os problemas e as notas que afectan a todo o programa describen comprobacións que non teñen liña de código fonte ou que non se puideron facer. Os útiles de suxeición avalíanse polas súas mallas pechadas, como en `verify`, de modo que unha ferramenta pode pasar polo oco entre as mordazas dun parafuso de banco. Un útil de suxeición sen malla pechada avalíase pola súa caixa envolvente. O informe non modifica o documento nin as súas operacións xeradas.

### Scripts de posprocesador

`list_posts {}` enumera os posprocesadores integrados e os ficheiros `.cps` do usuario. Cada fila indica os tipos de máquina admitidos, as unidades do programa, a extensión do ficheiro e as opcións declaradas. `select_post {"post":"Haas"}` selecciona o posprocesador do documento nun só paso de desfacer. Indique unha ruta `.cps` para un script personalizado ou `null` para o predeterminado.

`preview_post` executa un script e devolve o texto do programa sen escribir ningún ficheiro. Indique `source` ou `path`, e un `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Omita `sample` para usar as operacións do documento e as máquinas que teñen montadas. Indique `machine` unicamente para unha mostra. Un erro no script devolve `ok: false` e a liña do erro, contada desde un. `findings` dá os avisos coa mesma forma que os resultados de `verify`.

Cando o control previo do programa ou un aviso rexeita `post` ou `preview_post`, a resposta conserva o seu texto e engade contido estruturado: `reason` (o mesmo texto) e `findings`, coa forma dos resultados de `verify`. Un `post` escrito lista os seus propios avisos en `findings`.

`save_post_script {"file":"my-post","source":"..."}` garda en `CAMCRAFT_POSTS`, ou en `camcraft/posts` no cartafol de datos do usuario. Indique un nome de ficheiro simple. Use `"overwrite": true` para substituír un ficheiro existente. A aplicación en execución pregunta antes de gardar ou seleccionar un posprocesador. Inicie o servidor sen interface gráfica (`camcraft-cli mcp`) con `--allow-post-save` para permitir o gardado.

`get_readback {}` executa o posprocesador montado no documento sen escribir ningún ficheiro. Pode comprobar un programa do posprocesador integrado Heidenhain Klartext, sempre que o programa estea nun sistema de coordenadas admitido. O informe orientativo indica `verdict`, `blocks_post`, `findings` e o número de achados omitidos (`more`). Cada achado indica unha regra, a gravidade, a liña do programa ou `null`, e unha mensaxe. Para unha saída non admitida, o veredicto é `not-checked` e o informe indica o motivo. Se o posprocesador rexeita o programa, a ferramenta devolve ese rexeitamento. A resposta de `post` inclúe un informe `readback` do programa que escribiu, tamén cando se usa un posprocesador substituto.

<a id="agie-nominal-inspection"></a>

### Inspección nominal Agie

Monte o modelo Classic 2S no amarre activo. Coloque un DXF na cara superior dunha caixa de referencia de 10 mm e estableza a orixe Z de traballo na súa parte superior. Use `list_features` para identificar a cadea pechada. Pase o seu ID, o nome do debuxo, o nome da operación, a ferramenta de fío de 0.25 mm e o centro do furado de 3 mm a `create_agie_inspection`. As coordenadas de inicio son XY globais en milímetros. A operación non ten condicións de corte de mecanizado e pódese gardar e volver abrir.

Chame a `export_agie_inspection` co nome da operación gardada e un directorio novo. A última parte do nome do directorio proporciona a raíz do nome de ficheiro DOS en maiúsculas. O equivalente na CLI é `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. O formulario de creación da aplicación de escritorio está en **Setup → Post → Agie nominal inspection**. Seleccione a operación gardada para usar **Export Agie inspection setup**.

Importe a xeometría ISO e conserve o seu SBR xunto ao SBL durante a importación do script. Cree unha peza nova e confirme que hai cero pasos de traballo. A peza nativa ten lonxitude e largura cero porque se descoñecen as medidas XY da peza en bruto física. O contorneado usa a orixe de traballo (cero peza) do proxecto. O Z da peza en bruto física e o percorrido sen límites de máquina declarados seguen sen verificar. O traballo selecciona o movemento de entrada ou de saída perpendicular predeterminado do control numérico. A suxeición, as traxectorias reais de entrada e de saída e os axustes de erosión efectivos seguen sen verificar.

No Classic 2S sen conexión, a comprobación formal do traballo indica tecnoloxía sen definir (`Technologie: te definiëren`). Ao comprobar a peza enteira tamén se indica que as súas cotas son demasiado pequenas (`Dimensions X, Y, Z: Waarde te laag`), porque a peza de inspección rexistra cero para a súa lonxitude e largura descoñecidas.

### Traballo de simulación

`export_sim_job` escribe o traballo de simulación dun amarre nun `directory` novo ou baleiro; `setup` é necesario cando o proxecto ten máis dun. É a mesma exportación que [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), onde se enumeran os ficheiros e os rexeitamentos. Non cambia ningún documento.

### Bibliotecas de ferramentas e táboas de ferramentas da máquina

`import_tool_library` e `export_tool_library` aceptan ficheiros `.camtools` nativos, así como táboas de ferramentas `.csv` de Tormach PathPilot e bibliotecas `.TCM` de Hurco WinMax. Pase o parámetro opcional `format` (`"auto"`, `"camtools"`, `"pathpilot"` ou `"hurco"`) e `units` (`"mm"` ou `"inch"`, que por defecto toma as unidades do documento para as táboas do control). Unha exportación `.TCM` de Hurco rexeita unha ferramenta cuxo portaferramentas non indica ningunha lonxitude de referencia (un perfil debuxado, un corpo importado, un conxunto de compoñentes): exporte esa ferramenta a `.camtools`. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) para ver a correspondencia de campos e os rexeitamentos.

### Compoñentes e conxuntos de ferramenta

Unha ferramenta de plaquiñas pode construírse a partir de compoñentes: un portaferramentas ou adaptador, un corpo de fresa con aloxamentos para plaquiñas e unha plaquiña. `list_tool_components` enumera os compoñentes integrados, a súa biblioteca de compoñentes e os compoñentes do documento. Con `compatible_with` só conserva os compoñentes que encaixan cun compoñente dado, por exemplo os corpos de fresa que admiten unha plaquiña. `set_tool_assembly` apila compoñentes do documento nunha ferramenta, e o diámetro, o raio da esquina e o corpo do portaferramentas da ferramenta dedúcense dese conxunto apilado. `get_tool_assembly` le o conxunto apilado. `upsert_tool_component` edita un compoñente compartido, e todas as ferramentas construídas con el cambian no mesmo paso de desfacer. `set_tool_component_mesh` dálle a un compoñente o seu corpo a partir dun ficheiro STEP, STL ou OBJ, colocado segundo o seu sistema de referencia de montaxe, do mesmo xeito que un fuso ou un corpo de torno. `edit_user_holder` edita un portaferramentas pola súa forma (cono, aperte, furado, lonxitude desde a liña de referencia do fuso, punta e diámetro máximo), como fai o formulario do portaferramentas, nun só paso de desfacer. `sync_tool_component` trae ao documento a copia que ten a biblioteca dun compoñente. `save_library_component` e `delete_library_component` modifican o ficheiro da súa biblioteca de compoñentes. Son edicións de ficheiro e non se poden desfacer. Os compoñentes integrados son só de lectura.

### Xeración en segundo plano e cancelación

No modo **Headless** (`camcraft-cli mcp`), `generate` execútase nun fío de traballo en segundo plano (unha operación de cada vez, na orde do programa, para `generate {}` sen nomes, omitindo as operacións que xa están actualizadas ou que se eliminaron antes de que lles chegase a quenda). O modo conectado (`--connect`) segue a ser síncrono.

Unha operación rexeitada non detén un `generate` sen nomes: todas as operacións posteriores xéranse igualmente, e cada xeración é un paso real que se pode desfacer, como na aplicación. A chamada responde entón cun erro que indica o nome de cada operación rexeitada, unha liña para cada unha na orde do programa, e unha última liña `generated: A, B` coas operacións que si xerou. Un `generate` con nomes volve xerar as operacións que nomea, sexa cal sexa o seu estado. `cam.generate()` nun script funciona do mesmo xeito. Para reconstruír todas as operacións, estean actualizadas ou non, consulte [Rexenerar todo](@/guide/automate/mcp-regenerate-all.md).

Mentres se executa o proceso de traballo dun `generate` en modo headless:

- As demais chamadas responden de inmediato no fío da sesión, polo que as respostas JSON-RPC poden chegar nunha orde distinta á das solicitudes (relaciónanse por `id`).
- `get_job` le de inmediato o documento activo e informa do estado actual da operación (`"never"` ou `"stale"`) ata que o proceso de traballo remata e incorpora a traxectoria (`"ok"`).
- `save_project` responde de inmediato e escribe o documento tal como está nese momento, sen a traxectoria da ferramenta aínda non incorporada (seguen a aplicarse as regras normais de só lectura e de `overwrite` para ficheiros desactualizados).
- Un segundo `generate` rexéitase mentres haxa un proceso de traballo activo, mesmo mentres un proceso de traballo cancelado aínda se está a deter (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` e `new_document` rexéitanse mentres se executa un proceso de traballo (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Está permitido editar ou desfacer a operación de destino mentres se executa o seu proceso de traballo, pero cando este remata, CamCraft comproba que a operación e a traxectoria almacenada aínda coincidan co que se preparara; se cambiaron, o resultado descártase e `generate` responde cun erro (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Eliminar a operación de destino mentres se executa o seu proceso de traballo (`delete_operation`, un `undo` da súa adición ou un cambio de nome) detén a xeración. A chamada que a quitou responde primeiro. Despois `generate` responde de inmediato cun erro (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), cunha liña `not generated: A, B` para as operacións en cola que deixa sen xerar. O proceso de traballo cancélase como se indica máis abaixo e libera o seu oco cando chega ao seu seguinte punto de cancelación.
- O envío da notificación JSON-RPC `notifications/cancelled` con `{ "requestId": <id> }` cancela o `generate` en modo headless correspondente: elimínanse as operacións restantes da cola, non se envía ningunha resposta para a notificación nin para o id da solicitude cancelada, e calquera resultado en curso descártase sen tocar o documento nin o historial de desfacer. Os xeradores compatibles comproban a cancelación de forma cooperativa para deterse antes e liberar o oco do proceso de traballo: a escaleira de 3D Pocket e os aneis de contornos a altura Z constante en cada nivel Z, a familia de pasadas paralelas (Parallel, Scallop, Blend e Swarf) na súa seguinte liña, a transición Morph no seu seguinte nivel, as pasadas Pencil e Corner no seu seguinte bordo ou tramo, a comprobación do mango e do portaferramentas do verificador en cada altura de corte, e os límites de inicio e de post-rest dun traballo de xeración. Un xerador cancelado non devolve ningunha traxectoria da ferramenta. As outras pasadas rematan o seu paso actual antes de liberar o oco, polo que un segundo `generate` pode ser rexeitado durante un tempo. Ao chegar o EOF na entrada estándar, o servidor agarda a que un proceso de traballo activo non cancelado remate e escriba a súa resposta antes de saír.

### Distribución de pezas en chapas

`nest_sheet` coloca pezas 2D en chapas rectangulares e responde coa distribución como unha proposta sen estado: as colocacións en cada chapa, os recontos e o aproveitamento, e as pezas non colocadas co motivo que dá o algoritmo. Cada colocación indica `tx`, `ty`, `angle_deg` e `mirrored`. Aplíqueos nesta orde: reflicta a peza en X (`x` a `-x`) cando `mirrored` estea activado, despois xire en sentido antihorario arredor da orixe das coordenadas da peza segundo `angle_deg` e despois desprace segundo `tx` e `ty`. Para unha peza reflectida a 90 ou 270 graos, unha orde distinta dá unha posición distinta.

## Sesión de exemplo

Cada chamada é un `tools/call`; as respostas seguintes están abreviadas.

1. `import_model { "path": "bracket.step" }` - o modelo engádese ao documento.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - peza en bruto para o amarre activo. Unha caixa ou un cilindro conserva a posición da peza en bruto en caixa ou cilindro do amarre (por exemplo despois de `fit_stock`); indique `origin` ([x, y, z], mm) para colocalo. Un amarre que aínda non ten peza en bruto, ou que ten unha peza en bruto procedente dun modelo, comeza na orixe. Unha peza en bruto procedente dun modelo sitúase sobre o seu modelo e rexeita `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - a ferramenta incorpórase ao documento.
4. `list_operation_types {}`, despois `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - unha operación creada cos valores predeterminados do seu tipo. Aínda non está xerada.
5. `generate {}` - traxectorias da ferramenta para todas as operacións que non estean actualizadas.
6. `verify {}` - resultados da verificación por operación e o control previo ao posprocesado a nivel de programa; `"ok"` é true só cando se escribiría a saída do posprocesador.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - os nomes dos ficheiros escritos, ou os motivos do rexeitamento.
8. `undo {}` - desfai o último cambio se o resultado non é o que quería.

## O panel AI Chat

A xanela ten un panel ancorable para falar cun modelo de IA sen saír da aplicación. Ábrao desde **View > Panels > AI Chat**; ábrese ao lado de Properties. Chama as mesmas ferramentas MCP que un axente externo, polo que cada edición é un comando que se pode desfacer, coas mesmas comprobacións.

O que ofrece o panel:

- **Provider** e **Model**. Os provedores son Anthropic (Cloud), OpenAI (modelos ChatGPT), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON e Local Q&A (Read-Only). **Choose model** enumera os modelos do provedor. As liñas que hai debaixo indican onde se executa o provedor e o que pode facer o modelo.
- **Offline only** rexeita calquera configuración predefinida na nube antes de que se envíe nada.
- **Attach selection** envía a súa selección actual coa petición. Está desactivado ata que o marque. **Attach screenshot** está desactivado: o panel indica que a captura de pantalla da vista non está dispoñible.
- Unha caixa **Prompt** con **Send** e **Cancel**. Cada ferramenta que chama o modelo móstrase como unha tarxeta co seu estado.
- Un modelo con ferramentas executa a maioría delas directamente, pero pide permiso antes para unha ferramenta que executa o posprocesador, elimina algo (cada ferramenta `delete_`), substitúe o documento, le ou escribe un ficheiro (calquera chamada cun `path` ou `output`), ou cambia a máquina, o posprocesador, a mesa xiratoria basculante con dous apoios, o traballo de chapa, o modo de peza no fuso ou a capacidade nominal da suxeición de pezas. Exemplos: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** e **load_machine**. Un modelo local sen ferramentas, e **Local Prompt-JSON**, piden permiso antes de cada ferramenta que modifica o documento. **Local Q&A (Read-Only)** non executa ferramentas e mostra un aviso. Unha solicitude mostra **Confirmation required**, a ferramenta e os seus argumentos, con **Allow** e **Deny**. Deny indícalle ao modelo que o usuario rexeitou a acción.
- **Undo Turn** reverte cun só clic todos os cambios dunha quenda da conversa. Está desactivado, e rexeita a acción, unha vez que vostede fixo a man unha edición posterior.

O panel nativo de escritorio conéctase aos provedores na nube e ao Ollama local. As claves tómanse primeiro das variables de contorno, ou do chaveiro do sistema operativo mediante **Set API key...** no panel. Todas as configuracións locais predefinidas do panel usan Ollama, e o panel non ten ningún campo para o punto de conexión. Consulte [Usar a IA con CamCraft](@/guide/automate/ai.md) para a configuración dos provedores, os clientes externos, os límites actuais e catro tarefas CAM resoltas.

## Desfacer e refacer

Cada ferramenta que modifica algo é un paso de desfacer, e `undo` / `redo` percorren o mesmo historial que Ctrl+Z / Ctrl+Y. No modo conectado ese é o historial da xanela aberta, polo que vostede pode desfacer a man un paso dun axente, e o axente pode desfacer os pasos de vostede.

## Rexeitamentos

Unha ferramenta que non pode facer o que se lle pediu responde cun erro que nomea a ferramenta e o motivo, por exemplo `edit_operation: ...`, e o documento non cambia. Un argumento que a ferramenta non coñece rexéitase en lugar de ignorarse, polo que un erro de escritura nunca se interpreta como "done" (feito). Aplícanse os mesmos motivos que dá a xanela: consulte [Ler un rexeitamento](@/guide/reference/refusals.md). Un fallo interno inesperado captúrase e notifícase como un rexeitamento; non pon fin á sesión.

`save_project` sobre o último ficheiro aberto ou gardado rexéitase cando ese ficheiro cambiou no disco despois de que a sesión o abrise ou gardase. Por exemplo, escribiuno unha segunda xanela de CamCraft, un `git pull` ou un compañeiro nun cartafol compartido. O erro nomea o ficheiro. Garde nunha ruta distinta, ou volva chamar a ferramenta con `overwrite: true` para substituír o ficheiro. Na xanela, Save mostra un aviso para o mesmo caso.

Algunhas edicións complétanse cun campo `warning` no nivel superior en lugar dun rexeitamento. Para un **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` e `set_operation_area` inclúen `"warning"` cando a ferramenta non ten ningunha posición dentro da rexión exacta na que `generate` fará o corte (despois de restar o raio da ferramenta e `stock_to_leave`), e avisan de que `generate` a rexeitará por ser máis estreita ca a ferramenta. En cambio, un **Slot** `edit_operation` que modifique `width`, `stock_to_leave` ou `floor_radius` de xeito que a ferramenta sexa máis ancha ca `width - 2 * stock_to_leave` rexéitase directamente e deixa o documento sen cambios.

## Seguridade

Un axente está suxeito ás mesmas regras ca vostede. `verify` informa do que bloquearía o posprocesamento, e `post` rexeita, indicando os motivos, cando unha operación está desactualizada, as comprobacións propias dunha operación atoparon algo inseguro, a simulación atopa un corte non desexado da ferramenta na peza ou se supera un límite da máquina. Un axente non ten ningunha maneira de saltar estas comprobacións. Un programa posprocesado aínda se proba do xeito habitual: revíseo no visor de código G e próbeo na máquina (corte en baleiro, bloque a bloque, axuste manual do avance reducido) antes de cortar material. Consulte [Posprocesamento](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Primeira comprobación

Primeiro inspeccione no cliente o estado do servidor CamCraft e a lista de ferramentas. A obtención da lista de ferramentas (`tools/list`) non require ningunha petición ao modelo nin unha chamada de pagamento ao provedor. Se usa unha instrución para o axente, o provedor do axente pode cobrar esa conversa:

> Use só o servidor CamCraft. Enumere as súas ferramentas e despois chame a `list_operation_types` con `{}`. Informe dos tipos de operación dispoñibles. Non importe, modifique, xere, garde nin posprocese nada.

O éxito significa unha lista de ferramentas non baleira e un resultado cos tipos de operación, os parámetros e os valores predeterminados, non só que o modelo diga que se conectou. No modo conectado, chame tamén a `get_job` e compare o seu amarre coa xanela aberta. Isto é só de lectura. No modo sen interface, un traballo independente baleiro é normal. Ningunha das dúas comprobacións demostra que un programa de mecanizado sexa seguro. Se falla, lea [Diagnóstico da conexión](#connection-diagnostics) antes de pedir calquera edición.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
