+++
title = "Agents d'IA (MCP)"
description = "Permeteu que un agent d'IA controli CamCraft: configuració, modes d'execució, eines, desfer i seguretat."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

CamCraft inclou un servidor [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Un agent d'IA que s'hi connecti pot crear una tasca de la mateixa manera que ho faríeu a la finestra: importar un model, definir la peça en brut, afegir eines i operacions, generar les trajectòries de l'eina, verificar-les, generar el programa NC amb el postprocessador i desfer el que ha fet. Cada canvi que fa un agent executa la mateixa ordre reversible que usa la finestra, de manera que les comprovacions i l'historial de desfer es comporten exactament igual.

## Iniciar el servidor

El servidor forma part de l'eina de línia d'ordres:

```
camcraft-cli mcp
```

Es comunica amb JSON-RPC 2.0 a través de l'entrada i la sortida estàndard, amb un missatge per línia (el transport stdio de MCP), de manera que mai no s'imprimeix res més a stdout. Normalment no l'executeu manualment: un client MCP l'inicia com a procés fill i s'hi comunica.

### Modes d'execució

| Mode | Inici | Què controla l'agent |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Un sol document que el servidor manté a la memòria. Sense finestra. |
| **Connectat a l'aplicació oberta** | Inicieu l'aplicació amb `camcraft-ui --mcp-port <port>` (o definiu `CAMCRAFT_MCP_PORT`) i després el client executa `camcraft-cli mcp --connect 127.0.0.1:<port>` | El document de la finestra oberta, en directe: veieu com treballa l'agent, i els seus passos queden a l'historial de desfer de la finestra. |

El mode connectat està desactivat si no el demaneu. L'aplicació només escolta a l'adreça de bucle local (127.0.0.1), atén un sol client cada vegada i, per defecte, desconnecta un client que no envia cap línia completa durant 300 segons. Una sessió `--mcp-port` activa també cedeix el lloc al cap de 30 minuts (o al cap de `--mcp-idle-timeout` quan és més llarg) si un altre client espera per connectar-se. Un client en cua que ha enviat un missatge abans d'un tancament net continua comptant com a client en espera, perquè el TCP no pot distingir un tancament net d'un tancament només del costat d'escriptura que espera una resposta. El port `0` tria un port lliure.

Definiu `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` per tenir un temps d'inactivitat més llarg. `CAMCRAFT_MCP_IDLE_TIMEOUT` proporciona el mateix valor; l'opció té prioritat. Useu un nombre enter de segons, no negatiu, que càpiga en un enter sense signe de 64 bits. `0` desactiva la caducitat per inactivitat, també després de l'autenticació a l'enllaç de la interfície d'usuari, i desactiva la cessió de la sessió als 30 minuts. Una variable d'entorn en blanc usa el valor per defecte. Un valor no vàlid atura l'arrencada amb un error que l'anomena. L'enllaç de la interfície d'usuari continua exigint un missatge de salutació (hello) vàlid en un termini de cinc segons. Els límits de línia, l'exclusivitat d'un sol client i el tancament no canvien. Definiu aquesta opció a l'aplicació, no al pont stdio. El pont no es torna a connectar automàticament quan l'aplicació tanca una connexió.

<a id="setting-up-an-mcp-client"></a>

### Configurar un client MCP

Useu un servidor **stdio local** al vostre client. El client inicia `camcraft-cli`; no introduïu l'adreça TCP de l'aplicació com a URL HTTP o SSE. El mode connectat continua usant la CLI com a pont stdio.

Aquestes instruccions s'han comprovat amb el codi font de CamCraft posterior a la v0.26.0 i amb la documentació dels clients enllaçada. Els menús dels clients poden canviar.

#### Localitzar l'executable instal·lat

Feu servir el camí complet, no una ordre sense camí que depengui del PATH del client. Conserveu la instal·lació completa, inclosos els seus recursos.

| Sistema operatiu i instal·lació | Camí de la CLI | Camí de l'aplicació per al mode connectat |
|---|---|---|
| macOS, aplicació moguda a `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Instal·lador de Windows, carpeta predeterminada per usuari | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Zip portàtil de Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| DEB o RPM de Linux | `/usr/lib/camcraft/camcraft-cli` (també embolcallat per `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (també embolcallat per `/usr/bin/camcraft`) |
| Arxiu tar de Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

A macOS, una ubicació diferent de l'aplicació canvia el prefix. L'instal·lador de Windows fa per defecte una instal·lació per usuari. En canvi, el seu mode **all users** proposa `%ProgramFiles%\camcraft`. Qualsevol de les dues carpetes es pot canviar. Feu servir la carpeta real de la destinació de la drecera. Expandiu `%LOCALAPPDATA%` o `%ProgramFiles%` al camí complet abans de posar-lo en una entrada del client; les abreviatures d'aquesta taula no són variables de client portables. Un arxiu portàtil es pot extreure a qualsevol lloc. Per a AppImage, Flatpak o Snap, feu servir el mecanisme d'execució d'aquell paquet; no doneu per fet que el seu executable intern té el camí de l'arxiu tar.

Les carpetes de Windows i Linux necessiten `assets/posts` i `assets/machines` al costat de l'executable. El paquet de macOS les guarda a `Contents/Resources/assets`. Els enllaços simbòlics a l'executable instal·lat s'admeten des de la v0.25.0. Una **còpia** del binari tot sol no és una instal·lació: no pot trobar aquests recursos. No el moveu fora de la seva carpeta.

Els exemples següents fan servir el camí de macOS. Substituïu-lo pel camí de la vostra instal·lació abans de fer-lo servir. En JSON, escapeu les barres inverses de Windows, per exemple `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. En TOML, una cadena literal com ara `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` no necessita barres inverses duplicades. No poseu cometes de l'intèrpret d'ordres dins d'un valor d'ordre JSON o TOML.

#### Trieu el mode sense interfície o el connectat

| Client | Configuració sense interfície | Configuració connectada |
|---|---|---|
| Claude Code | `claude mcp add` amb l'argument final `mcp`, que es mostra més avall | La mateixa ordre amb `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | La mateixa entrada amb `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | La mateixa taula amb `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | La mateixa entrada amb `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Per al mode **connectat**, primer inicieu l'aplicació instal·lada. En un Terminal de macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

A Linux, poseu entre cometes el camí complet de l'aplicació instal·lada de la mateixa manera. Al PowerShell de Windows, feu servir l'operador de crida i el vostre camí real, per exemple:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Mantingueu aquesta aplicació oberta. Feu servir el mateix port a la configuració del client. Desconnecteu els altres clients connectats: l'aplicació només n'atén un alhora. Per al port `0`, llegiu el port seleccionat al registre de l'aplicació i substituïu `7777` més avall. El mode sense interfície no necessita cap aplicació i no comparteix el document ni l'historial de desfer de la finestra oberta. Cada procés sense interfície té el seu propi document a la memòria. Deseu el projecte explícitament si necessiteu conservar els canvis posteriors quan el procés surti.

#### Claude Code

Executeu **una** d'aquestes ordres al vostre intèrpret d'ordres. Les opcions anteriors a `--` pertanyen a Claude Code; l'ordre i els arguments posteriors pertanyen a CamCraft. L'àmbit d'usuari desa l'entrada a `~/.claude.json`, per a tots els projectes.

Sense interfície:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Connectat:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

A Windows, feu servir la mateixa ordre amb el camí d'un executable de Windows entre cometes. No poseu el prefix `&` en aquest camí: l'executa Claude Code, no el PowerShell. Per canviar de mode, elimineu l'entrada antiga amb `claude mcp remove --scope user camcraft` i després afegiu l'altra forma. Inicieu una sessió nova de Claude Code. Feu servir `claude mcp get camcraft` o `/mcp` per inspeccionar l'estat de la connexió i els permisos de les eines. Vegeu la [referència MCP de Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Obriu **Settings > Developer > Edit Config**. Incorporeu l'entrada `camcraft` a l'objecte `mcpServers` existent; conserveu els altres servidors.

| Sistema operatiu | Fitxer de configuració |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Sense interfície:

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

Connectat, després d'iniciar l'escolta de l'aplicació:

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

Deseu, sortiu del tot de Claude Desktop i torneu-lo a obrir. Inspeccioneu **Connectors** per trobar les eines de CamCraft. CamCraft mateix no necessita cap embolcall de Node.js ni de `npx`. Vegeu la [guia oficial de configuració de servidors locals](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Incorporeu **una** sola taula a `~/.codex/config.toml` (o a la configuració del vostre `CODEX_HOME` personalitzat). No declareu la mateixa taula dues vegades. El fitxer `.codex/config.toml` d'un projecte de confiança també pot contenir aquesta entrada.

Sense interfície:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Connectat:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Inicieu una sessió nova de Codex. `codex mcp list` mostra els servidors registrats; feu servir `/mcp` al client de terminal per inspeccionar les eines disponibles. Vegeu la [referència MCP de Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Feu servir `.cursor/mcp.json` al projecte, o `~/.cursor/mcp.json` per a tots els projectes d'aquest ordinador. Incorporeu el servidor a l'objecte existent. Aquests són paràmetres locals de l'editor i la CLI, no una configuració d'un Cloud Agent allotjat.

Sense interfície:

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

Connectat:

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

Deseu el fitxer. Inspeccioneu el servidor als paràmetres MCP de Cursor, activeu-lo i torneu-lo a connectar si cal. Mantingueu activada l'aprovació d'eines durant la primera comprovació. Vegeu la [referència MCP de Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnòstic de la connexió

| Símptoma | Comprovació i acció |
|---|---|
| No es troba l'executable, `ENOENT`, o el procés no s'inicia | Comproveu el camí complet des de l'entorn del client. Manteniu els espais dins d'una sola cadena d'ordre. Feu servir `camcraft-cli.exe` a Windows. El PATH d'un terminal pot ser diferent del PATH d'un client d'escriptori. |
| `no posts folder found` o `no machines folder found` | Restaureu el paquet complet. Feu servir el seu executable instal·lat o un enllaç simbòlic, no un binari copiat. Una llista d'eines obtinguda correctament no demostra per si sola que els recursos del postprocessador hi siguin. |
| `camcraft-cli: mcp --connect ...` informa que la connexió s'ha rebutjat | Primer inicieu l'aplicació amb `--mcp-port 7777`. Feu coincidir el port. No configureu HTTP/SSE. |
| El client connectat es queda esperant o es desconnecta | Desconnecteu l'altre client. Torneu a connectar després del temps d'espera per inactivitat de cinc minuts. Comproveu el registre de l'aplicació i el registre MCP del client. |
| No hi ha eines després d'editar la configuració | Comproveu la sintaxi JSON/TOML, reinicieu o torneu a connectar el client, i inspeccioneu-hi l'estat del servidor i els permisos. |
| Una eina rebutja un camí de fitxer | Llegiu el motiu que s'indica. Feu servir un camí absolut a l'ordinador que executa el servidor. Comproveu l'accés i les restriccions de l'eina. En una sessió en viu, `open_project` i `new_document` refusen substituir el document obert; feu servir File > Open o File > New a l'aplicació. No afebliu un rebuig perquè una prova se superi. |

## Què pot fer un agent

El flux habitual és `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. La resposta del servidor al primer missatge del client ho indica, i `get_job` retorna el document sencer en qualsevol moment. La llista d'eines actual i de referència és la que retorni la crida `tools/list` del client; els grups següents són les eines de la branca `main` actual.

| Àrea | Eines |
|---|---|
| Document i historial | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Ajuda | `list_tips` |
| Models, grups de models i geometries compartides | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Perfils DXF i SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Text de gravat | `insert_text` |
| Operacions ràpides (formes a partir de cotes) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Text amb tipus de lletra de contorn (formes tancades) | `insert_outline_text` |
| Estacades i decalatges d'origen | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Utillatges i subjecció de la peça | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Eines i portaeines | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materials i paràmetres de tall | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Full de fase | `export_setup_sheet_pdf` |
| Tasca de simulació | `export_sim_job` |
| Cossos i números d'eina | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Components i conjunts d'eina | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operacions | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Carpetes de patrons | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Patrons de forats a partir de números (sense model) | `add_hole_pattern` |
| Distribució de peces a la planxa (disposició sense estat) | `nest_sheet` |
| Afegir o treure d'una llista de forats un forat seleccionat | `add_picked_hole`, `remove_picked_hole` |
| El pla inclinat (3+2) d'una operació plana a partir d'una cara plana seleccionada | `set_tilt_from_face` |
| Selecció de geometria | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generar, verificar, executar el postprocessador | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Inspecció nominal Agie | `create_agie_inspection`, `export_agie_inspection` |
| Importació de mesures de palpador | `import_probe_results` |

Les eines de pestanyes de documents només funcionen en una finestra en viu connectada. `list_documents` retorna identificadors estables i identifica la pestanya activa. `activate_document` i `close_document` es neguen a actuar mentre un postprocessador s'està executant o aturant. Les altres eines MCP actuen sobre la pestanya activa; els canvis de pestanya fets a la interfície gràfica no es comuniquen a l'agent. El treball aparcat espera fins que la seva pestanya torni a estar activa.

Una geometria compartida és una llista de selecció amb nom que les operacions podran compartir; de moment, les operacions encara no s'hi poden enllaçar. `create_shared_geometry` rep `picks` (identificadors de `list_features` en models de peça o perfils DXF; les repeticions exactes es descarten) i una etiqueta opcional, i dona a la geometria una clau `GeometryN` estable. Les eines de canvi de nom i de supressió accepten la clau o l'etiqueta. El canvi de nom conserva la clau i la selecció; la supressió no toca cap model, i desfer en recupera la selecció. Cada canvi és un sol pas de desfer, i una selecció incorrecta, una etiqueta buida o ja utilitzada o un nom desconegut es rebutgen amb un missatge que anomena l'element, sense fer cap canvi. `list_shared_geometries` és només de lectura. Les geometries compartides es desen al fitxer del projecte; un projecte que en conté alguna no es pot obrir amb una versió compilada anterior.

`list_tips` retorna els consells de l'Ajuda com a dades. És només de lectura i no canvia ni el document ni l'historial de desfer. Els mateixos quatre consells són a **Help > Tips** a la finestra, i la pàgina d'inici pot mostrar un consell sota les accions normals. El consell de la pàgina d'inici s'amaga mentre s'executa una generació, una importació, una tasca d'IA o un precàlcul de la peça en brut. **Don't show again** es desa a les preferències de cada usuari, i **Help > Tips** continua disponible i pot restaurar el consell de la pàgina d'inici. **Show me** obre la pàgina de la guia d'un consell.

`finish_setup_guide` crea una estacada nova en una sola crida. El seu `builtin` o `path` opcional dona a l'estacada la seva pròpia màquina, i el seu `post` opcional (el nom d'un postprocessador integrat de `list_posts`) li dona el seu propi postprocessador; si s'omet `post`, se segueix el postprocessador del document. Una crida que defineix un postprocessador primer demana confirmació, com qualsevol canvi de postprocessador.

`list_operation_types` retorna els paràmetres de cada classe d'operació, amb els seus tipus i valors per defecte; `list_tool_catalog` i `list_holder_library` retornen les eines i els portaeines integrats que un agent pot afegir. `list_tool_catalog` accepta un filtre: `kind` (per exemple `"drill"`), un interval `min_diameter` / `max_diameter` en mm, `query` (text del nom) i `compact: true` per obtenir files curtes. El catàleg sencer és massa llarg per al límit de resposta del tauler de xat d'IA.

`import_model` respon amb `source`, `path` i `sha256` del fitxer al qual està enllaçat el model, tant en una primera importació com en una actualització. Accepta fitxers `.sc` i `.solidcraft` de SolidCraft. Una actualització també dona `changes`, deixa obsoletes les operacions del model, i no genera res ni executa el postprocessador. `set_model_link` pertany al conjunt bàsic d'eines que el tauler AI Chat envia a un model local.

`turn_part` gira les peces d'una estacada tal com ho fan les files de gir de la pàgina Setups. `deg` són tres angles al voltant de X, Y i Z: les peces giren **fins a** aquests angles partint de la posició en què es van modelar o, amb `by: true`, giren **en** aquests angles des d'on són ara. `pivot` manté el punt de la peça sobre l'origen del WCS (`wcs_origin`, el valor per defecte) o manté al seu lloc el centre dels límits de les peces (`part_centre`). `setup` indica el nom de l'estacada; sense aquest paràmetre s'utilitza l'estacada activa. Una crida és un sol pas de desfer. Es rebutja, amb un missatge que anomena el problema, en aquests casos: una estacada desconeguda, un `deg` que no són tres nombres, un altre valor de pivot, una estacada sense cap peça i un gir que no canvia res.

`add_operation` i `edit_operation` accepten `rest.source` amb qualsevol de les dues paraules que llista `list_operation_types`, `entered_tool` o `previous_operations`. Una clau que el grup rest (material restant d'una eina anterior) no té, com ara `rest.previous_tool`, continua rebutjant-se amb un missatge que l'anomena.

En una operació `Drill`, `top_z` és el pla R dels cicles de trepatge (on s'acaba el moviment ràpid i comença el moviment d'avanç, no la boca del forat). En una operació `Drill` nova, el valor per defecte de `top_z` és 2 mm per sobre de la part superior del model (o 2 mm per sobre de la part superior de la peça en brut per a `add_hole_pattern`). Si es defineix `top_z` a la part superior d'un forat, igualment es genera i es passa pel postprocessador, amb una nota `R plane on hole top:`.

En una operació `Contour`, `add_operation` i `edit_operation` accepten els paràmetres opcionals `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, valors per defecte `0.25`, `1`, `0`) i `finish_feed` (mm/min positius). Passar `"finish": {}` activa la seqüència amb els valors per defecte, `"finish": null` l'elimina, `"finish_feed": null` esborra l'avanç específic de manera que les passades d'acabat i les passades repetides sobre la mateixa trajectòria (spring passes) hereten `feed`, i ometre qualsevol de les dues claus en conserva el valor actual.

`add_accessory` accepta `preset` per a una grapa tova, una de les nou mides estàndard (vegeu [Subjecció de la peça](@/guide/set-up/workholding.md)). `add_accessory` i `set_accessory` accepten `bolt_centres`, `screw` i `material` per a una grapa tova; `null` esborra els centres dels perns o el cargol. Un preajust desconegut, un `preset` en un altre tipus d'accessori i un material desconegut es rebutgen amb un missatge que els anomena.

### Referència de les eines i prompt per a models locals

`camcraft-cli mcp reference` imprimeix una taula Markdown de totes les eines, amb els seus arguments i la descripció completa. Llegeix la mateixa taula que `tools/list`, de manera que mai no queda desactualitzada. `camcraft-cli mcp prompt` imprimeix un prompt compacte per a un model local (per exemple, mitjançant Ollama, LM Studio o `llama-server`): les regles de treball i després una línia per eina. El preajust Local Prompt-JSON del tauler AI Chat envia les mateixes regles.

### Alineació i orígens

`align_part_cylinder` accepta una selecció `pick` d'una paret cilíndrica obtinguda de `list_features`. Trieu `target: "x"`, `"y"` o `"z"` (per defecte, Z). El paràmetre opcional `flip` inverteix l'eix; `angle_deg` gira la peça alineada al seu voltant. Això canvia l'alineació de la peça, no el WCS.

`place_setup_origin` conserva la rotació del WCS. Definiu `source` com a `model_box` o `stock_box`, amb `point: "corner"` o `"centre"`. Utilitzeu `source: "vertex"` amb un `pick` d'un vèrtex per situar-lo sobre un element de la geometria. Totes dues eines accepten un `setup` amb el nom d'una estacada; si s'omet, s'utilitza l'estacada activa. Cada canvi és un sol pas de desfer.

### Opcions del postprocessador

`get_post_options {}` llegeix les opcions del document. Indiqueu `setup` per llegir les opcions resoltes d'una estacada anomenada i l'estat `follows_document`. `set_post_options` utilitza la mateixa destinació explícita: sense `setup` es canvia el document, encara que hi hagi una altra estacada activa. Els camps omesos conserven els valors actuals.

Per exemple, `set_post_options {"setup":"Finish","per_op":true}` dona a Finish les seves pròpies opcions. `set_post_options {"setup":"Finish","follow":true}` fa que torni a seguir el document. No combineu `follow: true` amb camps d'opcions. Les opcions inclouen `skip_stops`, `per_op`, `threading` (`g32` o `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` i `explain`. Consulteu `tools/list` per veure els valors acceptats.

`detect_holes` informa en el camp `skipped` dels forats que no crea: llegiu-lo abans de donar per fet que cada forat s'ha convertit en una operació. Una operació de mandrinat (Bore) rebutjada no se substitueix silenciosament per una de trepatge (Drill). Amb `model`, cada forat té un `floor` (fons): `through`, `confirmed` o `unresolved` (una sortida a l'espai buit, no un fons).

### Simulació de CN externa

`simulate_gcode` està disponible mitjançant l'MCP sense interfície a través de stdio local. Proporcioneu un fitxer local ordinari, de confiança i en UTF-8, situat sota el directori de treball del servidor. La comprovació del camí és una convenció per a entrades de confiança. Una entrada de directori pot canviar entre la comprovació i l'obertura. Els fitxers es limiten a 16 MiB i a un pressupost d'anàlisi de 100,000 (cent mil) moviments. Els cicles fixos compten segons la seva expansió estimada abans d'executar-se. Passeu `path` i la `initial_position_mm` real com a `[X, Y, Z]` en el sistema de referència de treball del primer moviment. Utilitzeu `tool_map` per vincular un número d'eina del programa a una eina del document, per exemple `{"7":"EM-0400-2FL"}`. Els altres números T utilitzen els números d'eina del document. Proporcioneu `setup` per seleccionar una estacada anomenada, o ometeu-lo per utilitzar l'estacada activa. El valor per defecte de `dialect` és `rs274`. Vegeu `tools/list` per als dialectes de codi G ISO de fresatge admesos. PICOMAX Klartext queda fora de l'abast d'aquesta eina.

La resposta inclou els recomptes de seccions i de moviments, la peça en brut mostrejada i la desviació quan l'estacada té un objectiu. Les incidències porten els números de línia del codi font quan estan disponibles. Els problemes i les notes que afecten tot el programa descriuen comprovacions que no tenen cap línia del codi font o que no s'han pogut fer. Els utillatges s'avaluen segons les seves malles tancades, com a `verify`, de manera que una eina pot passar per l'obertura d'una mordassa. Un utillatge sense malla tancada s'avalua segons la seva capsa contenidora. L'informe no modifica el document ni les operacions generades.

### Scripts del postprocessador

`list_posts {}` llista els postprocessadors integrats i els fitxers `.cps` de l'usuari. Cada fila indica els tipus de màquina admesos, les unitats del programa, l'extensió del fitxer i les opcions declarades. `select_post {"post":"Haas"}` selecciona el postprocessador del document en un sol pas de desfer. Indiqueu el camí d'un fitxer `.cps` per a un script personalitzat, o `null` per al predeterminat.

`preview_post` executa un script i retorna el text del programa sense escriure cap fitxer. Indiqueu `source` o `path`, i un `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Ometeu `sample` per utilitzar les operacions del document i les màquines que tenen muntades. Indiqueu `machine` només per a una mostra. Un error de l'script retorna `ok: false` i la línia de l'error, comptada a partir d'u. `findings` dona els avisos amb la forma dels resultats de `verify`.

Quan el filtre del programa o un avís rebutja `post` o `preview_post`, la resposta conserva el seu text i afegeix contingut estructurat: `reason` (el mateix text) i `findings`, amb la forma dels resultats de `verify`. Un `post` escrit llista els seus propis avisos a `findings`.

`save_post_script {"file":"my-post","source":"..."}` desa a `CAMCRAFT_POSTS`, o a `camcraft/posts` dins la carpeta de dades de l'usuari. Indiqueu un nom de fitxer simple. Utilitzeu `"overwrite": true` per substituir un fitxer existent. L'aplicació en execució demana confirmació abans de desar o seleccionar un postprocessador. Inicieu el servidor sense interfície (`camcraft-cli mcp`) amb `--allow-post-save` per permetre desar.

`get_readback {}` executa el postprocessador muntat al document sense escriure cap fitxer. Pot comprovar un programa del postprocessador integrat Heidenhain Klartext en un sistema de referència admès. L'informe orientatiu proporciona `verdict`, `blocks_post`, `findings` i el nombre d'incidències omeses (`more`). Cada incidència indica una regla, la gravetat, la línia del programa o `null`, i un missatge. Per a una sortida no admesa, el veredicte és `not-checked` i l'informe n'indica el motiu. Si el postprocessador rebutja el programa, l'eina retorna aquest rebuig. La resposta de `post` inclou un informe `readback` del programa que ha escrit, també quan s'utilitza un postprocessador substitutiu.

<a id="agie-nominal-inspection"></a>

### Inspecció nominal Agie

Munteu la plantilla Classic 2S a l'estacada activa. Col·loqueu un DXF a la part superior d'una caixa de referència de 10 mm i situeu l'origen Z de treball a la seva part superior. Utilitzeu `list_features` per identificar la cadena tancada. Passeu a `create_agie_inspection` el seu ID, el nom del dibuix, el nom de l'operació, l'eina de fil de 0.25 mm i el centre del forat de 3 mm. Les coordenades d'inici són XY globals en mil·límetres. L'operació no té cap condició de mecanització i es pot desar i tornar a obrir.

Crideu `export_agie_inspection` amb el nom de l'operació desada i un directori nou. L'últim component del nom del directori proporciona el nom base DOS en majúscules dels fitxers. L'equivalent a la CLI és `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. El formulari de creació de l'aplicació d'escriptori és a **Setup → Post → Agie nominal inspection**. Seleccioneu l'operació desada per utilitzar **Export Agie inspection setup**.

Importeu la geometria ISO i mantingueu el seu SBR al costat de l'SBL durant la importació de l'script. Creeu una peça nova i confirmeu que hi ha zero passos de treball. La peça nativa té llargada i amplada zero perquè les mides XY de la peça en brut física són desconegudes. El contorn utilitza el zero peça del projecte. La Z de la peça en brut física i la cursa sense límits de màquina declarats continuen sense verificar. El treball selecciona l'opció per defecte del control numèric d'entrada i sortida perpendiculars (lead). La subjecció, les trajectòries reals d'entrada i de sortida, i els paràmetres d'erosió efectius continuen sense verificar.

Al Classic 2S fora de línia, la comprovació formal del treball informa que la tecnologia no està definida (`Technologie: te definiëren`). La comprovació de tota la peça també informa que les seves cotes són massa petites (`Dimensions X, Y, Z: Waarde te laag`), perquè la peça d'inspecció registra zero per a la llargada i l'amplada, que són desconegudes.

### Tasca de simulació

`export_sim_job` escriu la tasca de simulació d'una estacada en un `directory` nou o buit; `setup` és necessari quan el projecte té més d'una estacada. És la mateixa exportació que [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), on es llisten els fitxers i els rebuigs. No canvia cap document.

### Biblioteques d'eines i taules d'eines de màquina

`import_tool_library` i `export_tool_library` accepten fitxers natius `.camtools`, així com taules d'eines `.csv` de Tormach PathPilot i biblioteques `.TCM` de Hurco WinMax. Indiqueu opcionalment `format` (`"auto"`, `"camtools"`, `"pathpilot"` o `"hurco"`) i `units` (`"mm"` o `"inch"`; per a les taules de control numèric, el valor per defecte són les unitats del document). Una exportació `.TCM` de Hurco rebutja una eina el portaeines de la qual no indica cap longitud de referència (un perfil dibuixat, un cos importat, una pila de components): exporteu aquesta eina a `.camtools`. Vegeu [Eines i biblioteques d'eines](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) per a la correspondència de camps i els rebuigs.

### Components i conjunts d'eina

Una eina de plaquetes es pot construir a partir de components: un portaeines o adaptador, un cos de tall amb allotjaments per a plaquetes i una plaqueta. `list_tool_components` llista els components integrats, la vostra biblioteca de components i els components del document. Amb `compatible_with` només conserva els components que s'ajusten a un component donat, per exemple els cossos de tall que admeten una plaqueta. `set_tool_assembly` apila components del document en una eina, i el diàmetre de l'eina, el radi de cantonada i el cos del portaeines es dedueixen de la pila. `get_tool_assembly` torna a llegir la pila. `upsert_tool_component` edita un component compartit, i totes les eines construïdes amb ell canvien en el mateix pas de desfer. `set_tool_component_mesh` dona a un component el seu cos a partir d'un fitxer STEP, STL o OBJ, col·locat segons el seu sistema de referència de muntatge, igual que un capçal o un cos de torn. `edit_user_holder` edita un portaeines segons la seva forma (con, subjecció, forat interior, longitud des de la línia de referència del capçal, punta i diàmetre màxim), tal com ho fa el formulari del portaeines, en un sol pas de desfer. `sync_tool_component` incorpora al document la còpia d'un component que hi ha a la biblioteca. `save_library_component` i `delete_library_component` modifiquen el fitxer de la vostra biblioteca de components. Són edicions de fitxer i no es poden desfer. Els components integrats són només de lectura.

### Generació en segon pla i cancel·lació

En mode **Headless** (`camcraft-cli mcp`), `generate` s'executa en un fil de treball en segon pla (una operació cada vegada, en l'ordre del programa, per a `generate {}` sense nom, i se salta les operacions que ja estan actualitzades o que s'han eliminat abans que els toqués el torn). El mode connectat (`--connect`) continua sent síncron.

Una operació rebutjada no atura un `generate` sense nom: totes les operacions posteriors es generen igualment, i cada generació és un pas real que es pot desfer, com a l'aplicació. La crida respon llavors amb un error que anomena cada operació rebutjada, una línia per a cadascuna en l'ordre del programa, i una última línia `generated: A, B` amb les operacions que sí que ha generat. Un `generate` amb nom regenera les operacions que anomena, sigui quin sigui el seu estat. `cam.generate()` en un script funciona de la mateixa manera. Per reconstruir totes les operacions, estiguin actualitzades o no, vegeu [Regenerar-ho tot](@/guide/automate/mcp-regenerate-all.md).

Mentre s'executa un procés de treball de `generate` en mode headless:

- Les altres crides responen immediatament al fil de la sessió, de manera que les respostes JSON-RPC poden arribar en un ordre diferent del de les peticions (s'aparellen per `id`).
- `get_job` llegeix immediatament el document actiu i informa de l'estat actual de l'operació (`"never"` o `"stale"`) fins que el procés de treball acaba i hi incorpora la trajectòria (`"ok"`).
- `save_project` respon immediatament i escriu el document tal com està en aquell moment, sense la trajectòria de l'eina encara no incorporada (les regles habituals de `overwrite` per a fitxers de només lectura i fitxers obsolets continuen vigents).
- Un segon `generate` es rebutja mentre hi ha un procés de treball actiu, fins i tot mentre un procés de treball cancel·lat encara s'està aturant (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` i `new_document` es rebutgen mentre s'executa un procés de treball (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Es permet editar o desfer l'operació de destinació mentre s'executa el seu procés de treball, però quan el procés acaba, CamCraft comprova que l'operació i la trajectòria emmagatzemada a la memòria cau encara coincideixin amb el que s'havia preparat; si han canviat, el resultat es descarta i `generate` respon amb un error (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Eliminar l'operació de destinació mentre s'executa el seu procés de treball (`delete_operation`, un `undo` de la seva addició o un canvi de nom) atura la generació. La crida que l'ha eliminada respon primer. Tot seguit, `generate` respon de seguida amb un error (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), amb una línia `not generated: A, B` per a les operacions en cua que deixa sense generar. El procés de treball es cancel·la tal com s'explica més avall i allibera la seva plaça quan arriba al següent punt de cancel·lació.
- Enviar la notificació JSON-RPC `notifications/cancelled` amb `{ "requestId": <id> }` cancel·la el `generate` headless corresponent: les operacions que queden a la cua es treuen de la cua, no s'envia cap resposta per a la notificació ni per a l'identificador de la petició cancel·lada, i qualsevol resultat en curs es descarta sense tocar el document ni l'historial de desfer. Els generadors compatibles comproven la cancel·lació de manera cooperativa per aturar-se aviat i alliberar la plaça del procés de treball: l'escala de nivells de 3D Pocket i els anells de contornejat a Z constant a cada nivell Z, la família de passades paral·leles (Parallel, Scallop, Blend i Swarf) a la línia següent, la solevació Morph al nivell següent, les passades Pencil i Corner a l'aresta o al recorregut següent, la comprovació del mànec i del portaeines del verificador a cada alçada de tall, i els límits d'inici i posterior al càlcul del material restant (post-rest) d'una tasca de generació. Un generador cancel·lat no retorna cap trajectòria de l'eina. Les altres passades acaben el pas actual abans d'alliberar la plaça, de manera que un segon `generate` es pot rebutjar durant una estona. En arribar a l'EOF de l'entrada estàndard, el servidor espera que un procés de treball actiu no cancel·lat acabi i escrigui la seva resposta abans de sortir.

### Distribució de peces en xapes

`nest_sheet` distribueix peces 2D sobre xapes rectangulars i respon amb la disposició en forma de proposta sense estat: les col·locacions de cada xapa, els recomptes i l'aprofitament, i les peces no col·locades amb el motiu que dona el solucionador. Cada col·locació indica `tx`, `ty`, `angle_deg` i `mirrored`. Apliqueu-los en aquest ordre: feu la simetria en X (de `x` a `-x`) quan `mirrored` està activat, després gireu en sentit antihorari al voltant de l'origen de les coordenades de la peça segons `angle_deg` i, finalment, desplaceu segons `tx` i `ty`. Per a una peça reflectida i girada 90 o 270 graus, un ordre diferent dona una posició diferent.

## Sessió d'exemple

Cada crida és una `tools/call`; les respostes següents estan abreujades.

1. `import_model { "path": "bracket.step" }` - el model s'afegeix al document.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - peça en brut per a l'estacada activa. Una caixa o un cilindre conserva la posició de la peça en brut en forma de caixa o cilindre de l'estacada (per exemple després de `fit_stock`); indiqueu `origin` ([x, y, z], mm) per col·locar-lo. Una estacada que encara no té peça en brut, o que té una peça en brut creada a partir d'un model, comença a l'origen. Una peça en brut creada a partir d'un model se situa sobre el seu model i rebutja `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - l'eina s'incorpora al document.
4. `list_operation_types {}` i després `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - una operació inicialitzada amb els valors per defecte del seu tipus. Encara no està generada.
5. `generate {}` - trajectòries de l'eina per a totes les operacions que no estan actualitzades.
6. `verify {}` - incidències detectades per operació i el control del postprocessador a nivell de programa; `"ok"` és cert només quan s'escriuria un fitxer amb el postprocessador.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - els noms dels fitxers escrits, o els motius del rebuig.
8. `undo {}` - desfà l'últim canvi si el resultat no és el que volíeu.

## El tauler AI Chat

La finestra té un tauler acoblable per parlar amb un model d'IA sense sortir de l'aplicació. Obriu-lo des de **View > Panels > AI Chat**; s'obre al costat de Properties. Fa servir les mateixes eines MCP que un agent extern, de manera que cada edició és una ordre que es pot desfer, amb les mateixes comprovacions.

Què ofereix el tauler:

- **Provider** i **Model**. Els proveïdors són Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON i Local Q&A (Read-Only). **Choose model** llista els models del proveïdor. Les línies de sota indiquen on s'executa el proveïdor i què pot fer el model.
- **Offline only** rebutja qualsevol configuració predefinida al núvol abans que s'enviï res.
- **Attach selection** envia la selecció actual juntament amb la petició. Està desactivat fins que el marqueu. **Attach screenshot** està inhabilitat: el tauler indica que la captura de pantalla de la finestra gràfica no està disponible.
- Un quadre **Prompt** amb **Send** i **Cancel**. Cada eina que el model crida es mostra com una targeta amb el seu estat.
- Un model amb eines n'executa la majoria directament, però primer demana permís per a una eina que executa el postprocessador, elimina alguna cosa (totes les eines `delete_`), substitueix el document, llegeix o escriu un fitxer (qualsevol crida amb un `path` o un `output`), o canvia la màquina, el postprocessador, la taula basculant (trunnion), la tasca de xapa, el mode de peça al capçal o la capacitat nominal de l'amarratge. Exemples: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** i **load_machine**. Un model local sense eines, i **Local Prompt-JSON**, demanen permís abans de cada eina que modifica el document. **Local Q&A (Read-Only)** no executa cap eina i mostra un bàner. Una sol·licitud de permís mostra **Confirmation required**, l'eina i els seus arguments, amb **Allow** i **Deny**. Deny indica al model que l'usuari ho ha rebutjat.
- **Undo Turn** reverteix tots els canvis d'un torn de la conversa amb un sol clic. Està inhabilitat, i s'hi nega, un cop heu fet a mà una edició posterior.

El tauler natiu d'escriptori es connecta als proveïdors al núvol i a l'Ollama local. Les claus s'obtenen primer de les variables d'entorn, o bé del clauer del sistema operatiu mitjançant **Set API key...** al tauler. Totes les configuracions predefinides locals del tauler fan servir Ollama, i el tauler no té cap camp per a l'adreça del punt d'accés (endpoint). Vegeu [Fer servir la IA amb CamCraft](@/guide/automate/ai.md) per a la configuració dels proveïdors, els clients externs, les limitacions actuals i quatre tasques CAM resoltes pas a pas.

## Desfer i refer

Cada eina que fa canvis és un sol pas de desfer, i `undo` / `redo` recorren el mateix historial que Ctrl+Z / Ctrl+Y. En el mode connectat és l'historial de la finestra oberta, de manera que podeu desfer a mà un pas d'un agent, i l'agent pot desfer els vostres.

## Rebuigs

Una eina que no pot fer el que se li ha demanat respon amb un error que indica el nom de l'eina i el motiu, per exemple `edit_operation: ...`, i el document no canvia. Un argument que l'eina no coneix es rebutja en lloc d'ignorar-se, de manera que un error d'escriptura mai no es llegeix com a "done" (fet). S'apliquen els mateixos motius que dona la finestra: vegeu [Com llegir un rebuig](@/guide/reference/refusals.md). Una fallada interna inesperada es captura i es comunica com un rebuig; no posa fi a la sessió.

`save_project` sobre l'últim fitxer obert o desat es rebutja quan aquest fitxer del disc ha canviat després que la sessió l'obrís o el desés. Per exemple, l'ha escrit una segona finestra de CamCraft, un `git pull` o un company en una carpeta compartida. L'error indica el nom del fitxer. Deseu en un camí diferent, o torneu a cridar l'eina amb `overwrite: true` per substituir el fitxer. A la finestra, Save mostra un avís per al mateix cas.

Algunes edicions s'executen correctament amb un camp `warning` al nivell superior en lloc d'un rebuig. Per a una caixera **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` i `set_operation_area` inclouen `"warning"` quan l'eina no té cap posició dins la regió exacta que `generate` tallarà (després de restar el radi de l'eina i `stock_to_leave`), i avisen que `generate` la rebutjarà per ser més estreta que l'eina. En canvi, un `edit_operation` de **Slot** que canvia `width`, `stock_to_leave` o `floor_radius` de manera que l'eina és més ampla que `width - 2 * stock_to_leave` es rebutja directament i deixa el document sense canvis.

## Seguretat

Un agent està subjecte a les mateixes regles que vós. `verify` informa del que bloquejaria el postprocessador, i `post` es nega a continuar i n'indica els motius quan una operació està desactualitzada, quan les comprovacions pròpies d'una operació han trobat alguna cosa insegura, quan la simulació troba un tall no desitjat dins de la peça o quan se supera un límit de la màquina. Un agent no té cap manera d'ometre aquestes comprovacions. Un programa postprocessat s'ha de provar igualment de la manera habitual: reviseu-lo al visor de codi G i proveu-lo a la màquina (prova en buit, bloc a bloc, regulador d'avanç a un percentatge baix) abans de tallar material. Vegeu [Postprocessament](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Primera comprovació

Primer inspeccioneu l'estat del servidor CamCraft al client i la llista d'eines. El llistat d'eines (`tools/list`) no necessita cap petició al model ni cap crida de pagament al proveïdor. Si feu servir una petició a l'agent, el seu proveïdor pot facturar aquesta conversa:

> Feu servir només el servidor CamCraft. Llisteu-ne les eines i després crideu `list_operation_types` amb `{}`. Informeu dels tipus d'operació disponibles. No importeu, no modifiqueu, no genereu, no deseu ni executeu el postprocessador.

L'èxit significa una llista d'eines no buida i un resultat amb els tipus d'operació, els paràmetres i els valors per defecte, no només que el model digui que s'ha connectat. En el mode adjunt, crideu també `get_job` i compareu-ne les estacades amb les de la finestra oberta. Això és només de lectura. En el mode sense interfície, és normal que hi hagi un treball independent buit. Cap de les dues comprovacions no demostra que un programa de mecanització sigui segur. Si falla, llegiu [Diagnòstic de la connexió](#connection-diagnostics) abans de demanar cap edició.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
