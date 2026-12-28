+++
title = "AI aģenti (MCP)"
description = "Ļaujiet AI aģentam vadīt CamCraft: iestatīšana, darbības režīmi, MCP rīki, atsaukšana un drošība."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

CamCraft ietver [Model Context Protocol](https://modelcontextprotocol.io) (MCP) serveri. Ar to savienots AI aģents var izveidot apstrādes uzdevumu tāpat, kā jūs to darītu logā: importēt modeli, iestatīt sagatavi, pievienot instrumentus un operācijas, ģenerēt instrumenta trajektorijas, pārbaudīt šīs trajektorijas, ar postprocesoru izvadīt NC programmu un atsaukt paveikto. Katra aģenta veiktā izmaiņa izpilda to pašu atsaucamo komandu, ko izmanto logs, tāpēc pārbaudes un atsaukšanas vēsture darbojas identiski.

## Servera palaišana

Serveris ietilpst komandrindas instrumentā:

```
camcraft-cli mcp
```

Tas sazinās ar JSON-RPC 2.0 caur standarta ievadi un izvadi, pa vienam ziņojumam rindā (MCP stdio transports), tāpēc stdout nekad netiek drukāts nekas cits. Parasti to nepalaiž ar roku: MCP klients to palaiž kā bērnprocesu un sazinās ar to.

### Darbības režīmi

| Režīms | Palaišana | Ko aģents vada |
|---|---|---|
| **Bez loga** | `camcraft-cli mcp` | Viens dokuments, ko serveris tur atmiņā. Loga nav. |
| **Savienots ar atvērto lietotni** | Palaidiet lietotni ar `camcraft-ui --mcp-port <port>` (vai iestatiet `CAMCRAFT_MCP_PORT`), pēc tam klients palaiž `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokuments atvērtajā logā, tiešraidē: jūs vērojat aģenta darbu, un tā soļi nonāk loga atsaukšanas vēsturē. |

Savienotais režīms ir izslēgts, ja vien jūs to nepieprasāt. Lietotne klausās tikai cilpas adresē (127.0.0.1), vienlaikus apkalpo vienu klientu un pēc noklusējuma atvieno klientu, kas 300 sekundes nenosūta nevienu pilnu rindu. Aktīva `--mcp-port` sesija arī atbrīvo vietu pēc 30 pilnām minūtēm (vai pēc `--mcp-idle-timeout`, ja tas ir ilgāk), ja cits klients gaida savienojumu. Rindā esošs klients, kas pirms tīras aizvēršanas nosūtīja ziņojumu, joprojām tiek uzskatīts par gaidošu, jo TCP nevar atšķirt tīru aizvēršanu no sūtīšanas virziena pusaizvēršanas (write-side half-close), kas gaida atbildi. Ports `0` izvēlas brīvu portu.

Lai dīkstāves laiks būtu ilgāks, iestatiet `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800`. `CAMCRAFT_MCP_IDLE_TIMEOUT` norāda to pašu vērtību; prioritāte ir opcijai. Lietojiet nenegatīvu veselu sekunžu skaitu, kas ietilpst 64-bit bezzīmes veselā skaitlī. `0` atspējo dīkstāves noildzi, arī pēc autentifikācijas UI savienojumā, un atspējo sesijas vietas atbrīvošanu pēc 30 pilnām minūtēm. Tukšs vides mainīgais nozīmē noklusējuma vērtību. Nederīga vērtība aptur palaišanu ar kļūdu, kurā tā ir nosaukta. UI savienojumā joprojām piecu sekunžu laikā jāsaņem derīgs sveiciena ziņojums (hello). Rindu ierobežojumi, viena klienta piekļuve un izslēgšana nemainās. Iestatiet šo opciju lietotnei, nevis stdio tiltam. Tilts automātiski neatjauno savienojumu, kad lietotne to aizver.

<a id="setting-up-an-mcp-client"></a>

### MCP klienta iestatīšana

Klientā izmantojiet **lokālu stdio** serveri. Klients palaiž `camcraft-cli`; neievadiet lietotnes TCP adresi kā HTTP vai SSE URL. Savienotajā režīmā CLI joprojām tiek izmantots kā stdio tilts.

Šie norādījumi ir pārbaudīti pret CamCraft pirmkodu pēc v0.26.0 un pret norādīto klientu dokumentāciju. Klientu izvēlnes var mainīties.

#### Atrodiet instalēto izpildāmo failu

Izmantojiet pilno ceļu, nevis komandu bez ceļa, kas ir atkarīga no klienta PATH. Saglabājiet visu instalāciju, ieskaitot tās resursus.

| OS un instalācija | CLI ceļš | Lietotnes ceļš pievienotajam režīmam |
|---|---|---|
| macOS, lietotne pārvietota uz `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows instalētājs, noklusējuma mape katram lietotājam | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows pārnēsājamais zip | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB vai RPM | `/usr/lib/camcraft/camcraft-cli` (to aptver arī `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (to aptver arī `/usr/bin/camcraft`) |
| Linux tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Operētājsistēmā macOS cita lietotnes atrašanās vieta maina prefiksu. Windows instalētājs pēc noklusējuma instalē katram lietotājam atsevišķi. Tā **all users** režīms piedāvā `%ProgramFiles%\camcraft`. Abas mapes var mainīt. Izmantojiet faktisko mapi no saīsnes mērķa. Pirms ierakstāt `%LOCALAPPDATA%` vai `%ProgramFiles%` klienta ierakstā, izvērsiet to par pilno ceļu; šie tabulas saīsinājumi nav pārnēsājami klienta mainīgie. Pārnēsājamo arhīvu var izvērst jebkur. AppImage, Flatpak vai Snap gadījumā izmantojiet attiecīgās pakotnes palaišanas mehānismu; nepieņemiet, ka tās iekšējās izpildāmās datnes ceļš ir tāds pats kā tarball arhīvā.

Windows un Linux mapēs blakus izpildāmajai datnei ir nepieciešamas `assets/posts` un `assets/machines`. macOS pakotne tās glabā mapē `Contents/Resources/assets`. Simboliskās saites uz instalēto izpildāmo datni tiek atbalstītas kopš v0.25.0. Binārās datnes **kopija** viena pati nav instalācija: tā nevar atrast šos resursus. Nepārvietojiet to ārā no tās mapes.

Tālāk dotajos piemēros izmantots macOS ceļš. Pirms lietošanas aizstājiet to ar savu instalācijas ceļu. JSON formātā Windows atpakaļvērstās slīpsvītras ir jāekranē, piemēram, `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. TOML formātā burtiskai virknei, piemēram, `'C:\CAM Tools\CamCraft\camcraft-cli.exe'`, atpakaļvērstās slīpsvītras nav jādubulto. JSON vai TOML komandas vērtības iekšpusē nelieciet čaulas pēdiņas.

#### Izvēlieties bezloga vai pievienoto režīmu

| Klients | Bezloga režīma konfigurācija | Pievienotā režīma konfigurācija |
|---|---|---|
| Claude Code | `claude mcp add` ar pēdējo argumentu `mcp`, parādīts tālāk | Tā pati komanda ar `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Tas pats ieraksts ar `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Tā pati tabula ar `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Tas pats ieraksts ar `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

**Pievienotajam** režīmam vispirms palaidiet instalēto lietotni. macOS terminālī:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Operētājsistēmā Linux tāpat ielieciet pēdiņās pilno instalētās lietotnes ceļu. Windows PowerShell vidē izmantojiet izsaukuma operatoru un savu faktisko ceļu, piemēram:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Atstājiet šo lietotni atvērtu. Klienta konfigurācijā izmantojiet to pašu portu. Atvienojiet citus pievienotos klientus: lietotne vienlaikus apkalpo tikai vienu. Ja ports ir `0`, nolasiet izvēlēto portu lietotnes žurnālā un tālāk aizstājiet `7777`. Bezloga režīmam lietotne nav vajadzīga, un tam nav kopīga dokumenta vai atsaukšanas vēstures ar atvērto logu. Katram bezloga procesam atmiņā ir savs dokuments. Ja vēlākajām izmaiņām jāpaliek pieejamām arī pēc procesa beigām, saglabājiet projektu ar atsevišķu saglabāšanas darbību, pirms process beidzas.

#### Claude Code

Izpildiet **vienu** no šīm komandām savā čaulā. Opcijas pirms `--` pieder Claude Code; komanda un argumenti pēc tā pieder CamCraft. Lietotāja tvērumā ieraksts tiek glabāts datnē `~/.claude.json` un ir spēkā visos projektos.

Bezloga režīms:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Pievienotais režīms:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Operētājsistēmā Windows izmantojiet to pašu komandu ar pēdiņās liktu Windows izpildāmās datnes ceļu. Nelieciet šī ceļa priekšā `&`: to palaiž Claude Code, nevis PowerShell. Lai pārslēgtu režīmu, noņemiet veco ierakstu ar `claude mcp remove --scope user camcraft` un pēc tam pievienojiet otru formu. Sāciet jaunu Claude Code sesiju. Izmantojiet `claude mcp get camcraft` vai `/mcp`, lai pārbaudītu savienojuma statusu un rīku atļaujas. Skatiet [Claude Code MCP uzziņu](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Atveriet **Settings > Developer > Edit Config**. Apvienojiet ierakstu `camcraft` ar esošo objektu `mcpServers`; pārējos serverus saglabājiet.

| OS | Konfigurācijas datne |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Bezloga režīms:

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

Pievienotais režīms, pēc lietotnes klausītāja palaišanas:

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

Saglabājiet, pilnībā aizveriet Claude Desktop un pēc tam atveriet to no jauna. Sadaļā **Connectors** pārbaudiet, vai ir CamCraft rīki. Pašam CamCraft nav vajadzīgs ne Node.js, ne `npx` ietinējs. Skatiet oficiālo [lokālā servera iestatīšanas rokasgrāmatu](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Iekļaujiet **vienu** tabulu datnē `~/.codex/config.toml` (vai konfigurācijā savā pielāgotajā `CODEX_HOME`). Nedeklarējiet vienu un to pašu tabulu divreiz. Šo ierakstu var saturēt arī uzticama projekta datne `.codex/config.toml`.

Bezloga režīms:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Pievienotais režīms:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Sāciet jaunu Codex sesiju. `codex mcp list` parāda reģistrētos serverus; lai apskatītu pieejamos rīkus, termināļa klientā izmantojiet `/mcp`. Skatiet [Codex MCP uzziņu](https://developers.openai.com/codex/mcp).

#### Cursor

Projektā izmantojiet `.cursor/mcp.json` vai visiem projektiem šajā datorā `~/.cursor/mcp.json`. Apvienojiet serveri ar esošo objektu. Tie ir lokālā redaktora/CLI iestatījumi, nevis mitināta Cloud Agent iestatīšana.

Bezloga režīms:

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

Pievienotais režīms:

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

Saglabājiet datni. Pārbaudiet serveri Cursor MCP iestatījumos, iespējojiet to un, ja nepieciešams, pievienojiet no jauna. Pirmās pārbaudes laikā atstājiet ieslēgtu rīku izsaukumu apstiprināšanu. Skatiet [Cursor MCP uzziņu](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Savienojuma diagnostika

| Simptoms | Pārbaude un rīcība |
|---|---|
| Izpildāmā datne nav atrasta, `ENOENT`, vai process netiek palaists | Pārbaudiet pilno ceļu no klienta vides. Atstarpēm jāpaliek vienas komandas virknes iekšpusē. Operētājsistēmā Windows izmantojiet `camcraft-cli.exe`. Termināļa PATH var atšķirties no darbvirsmas klienta PATH. |
| `no posts folder found` vai `no machines folder found` | Atjaunojiet pilnu pakotni. Izmantojiet tās instalēto izpildāmo datni vai simbolisko saiti, nevis nokopētu bināro datni. Veiksmīgi iegūts rīku saraksts vien vēl nepierāda, ka postprocesora resursi ir uz vietas. |
| `camcraft-cli: mcp --connect ...` ziņo, ka savienojums ir atteikts | Vispirms palaidiet lietotni ar `--mcp-port 7777`. Portam jāsakrīt. Nekonfigurējiet HTTP/SSE. |
| Pievienotais klients gaida vai atvienojas | Atvienojiet otru klientu. Pēc piecu minūšu dīkstāves noildzes pievienojieties no jauna. Pārbaudiet lietotnes žurnālu un klienta MCP žurnālu. |
| Pēc konfigurācijas rediģēšanas nav rīku | Pārbaudiet JSON/TOML sintaksi, restartējiet klientu vai pievienojiet to no jauna un pārbaudiet tā servera statusu un atļaujas. |
| Rīks atsaka datnes ceļu | Izlasiet ziņojumā norādīto iemeslu. Izmantojiet absolūto ceļu datorā, kurā darbojas serveris. Pārbaudiet piekļuvi un rīka ierobežojumus. Pievienotajā režīmā `open_project` un `new_document` atsakās aizstāt atvērto dokumentu; lietotnē izmantojiet File > Open vai File > New. Nemīkstiniet atteikumu, lai tests izdotos. |

## Ko aģents var darīt

Parastā secība ir `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Servera atbilde uz klienta pirmo ziņojumu pasaka to pašu, un `get_job` jebkurā brīdī atgriež visu dokumentu. Aktuālais, noteicošais rīku saraksts ir tas, ko atgriež klienta `tools/list` izsaukums; tālāk dotās grupas ir rīki pašreizējā `main`.

| Joma | Rīki |
|---|---|
| Dokuments un vēsture | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Palīdzība | `list_tips` |
| Modeļi, modeļu grupas un koplietojamās ģeometrijas | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF un SVG profili | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Gravēšanas teksts | `insert_text` |
| Ātrās operācijas (formas pēc izmēriem) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Kontūrfonta teksts (noslēgtas formas) | `insert_outline_text` |
| Uzstādījumi un darba koordinātu sistēmas nulles punkti | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Palīgierīces un sagataves nostiprināšana | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Griezējinstrumenti un instrumentu turētāji | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materiāli un griešanas režīmi | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Iestatīšanas karte | `export_setup_sheet_pdf` |
| Simulācijas uzdevums | `export_sim_job` |
| Instrumentu ķermeņi un numuri | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Instrumentu komponentes un kopsalikumi | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operācijas | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Masīvu mapes | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Urbumu masīvi pēc skaitļiem (bez modeļa) | `add_hole_pattern` |
| Detaļu izkārtošana uz loksnes (izkārtojums bez stāvokļa saglabāšanas) | `nest_sheet` |
| Viena izvēlēta urbuma pievienošana urbumu sarakstam vai noņemšana no tā | `add_picked_hole`, `remove_picked_hole` |
| Plakanas operācijas slīpā plakne (3+2 apstrāde) no vienas izvēlētas plakanas skaldnes | `set_tilt_from_face` |
| Ģeometrijas izvēle | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Ģenerēšana, pārbaude, postprocesēšana | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie nominālā pārbaude | `create_agie_inspection`, `export_agie_inspection` |
| Skenēšanas sistēmas mērījumu imports | `import_probe_results` |

Dokumentu cilņu rīki darbojas tikai pievienotā, atvērtā logā. `list_documents` atgriež nemainīgus identifikatorus un norāda aktīvo cilni. `activate_document` un `close_document` atsaka darbību, kamēr postprocesors darbojas vai apstājas. Citi MCP rīki darbojas ar aktīvo cilni; par cilņu pārslēgšanu grafiskajā saskarnē aģentam netiek paziņots. Atliktais darbs gaida, līdz tā cilne atkal ir aktīva.

Koplietojama ģeometrija ir nosaukts izvēļu saraksts, ko operācijas varēs koplietot; operācijas vēl nevar ar to sasaistīties. `create_shared_geometry` pieņem `picks` (`list_features` identifikatorus detaļu modeļos vai DXF profilos; precīzi atkārtojumi tiek atmesti) un neobligātu etiķeti, un piešķir ģeometrijai nemainīgu `GeometryN` atslēgu. Pārdēvēšanas un dzēšanas rīki pieņem atslēgu vai etiķeti. Pārdēvēšana saglabā atslēgu un izvēles; dzēšana neskar nevienu modeli, un atsaukšana atgriež tās izvēles. Katra izmaiņa ir viens atsaukšanas solis, un nederīga izvēle, tukša vai jau aizņemta etiķete vai nezināms nosaukums tiek noraidīts ar ziņojumu, kurā tas nosaukts, un nekas netiek mainīts. `list_shared_geometries` ir tikai lasīšanai. Koplietojamās ģeometrijas tiek saglabātas projekta datnē; projektu, kurā tāda ir, nevar atvērt ar vecāku būvējumu.

`list_tips` atgriež palīdzības padomus kā datus. Tas ir tikai lasīšanai un nemaina ne dokumentu, ne atsaukšanas vēsturi. Tie paši četri padomi logā ir sadaļā **Help > Tips**, un sākuma lapā zem parastajām darbībām var parādīties viens padoms. Sākuma lapas padoms tiek paslēpts, kamēr notiek ģenerēšana, imports, MI darbs vai sagataves iepriekšēja aprēķināšana. **Don't show again** tiek saglabāts katra lietotāja preferencēs, un **Help > Tips** joprojām ir pieejams un var atjaunot sākuma lapas padomu. **Show me** atver padoma rokasgrāmatas lapu.

`finish_setup_guide` ar vienu izsaukumu izveido jaunu uzstādījumu. Tā neobligātais `builtin` vai `path` piešķir uzstādījumam savu darbgaldu, un neobligātais `post` (iebūvēta postprocesora nosaukums no `list_posts`) piešķir tam savu postprocesoru; ja `post` nav norādīts, tiek izmantots dokumenta postprocesors. Izsaukums, kas iestata postprocesoru, vispirms prasa apstiprinājumu, tāpat kā jebkura postprocesora maiņa.

`list_operation_types` atgriež katra operācijas veida parametrus, to tipus un noklusējuma vērtības; `list_tool_catalog` un `list_holder_library` atgriež iebūvētos griezējinstrumentus un instrumentu turētājus, ko aģents var pievienot. `list_tool_catalog` pieņem filtru: `kind` (piemēram, `"drill"`), diapazonu `min_diameter` / `max_diameter` mm, `query` (teksts nosaukumā) un `compact: true` īsām rindām. Viss katalogs ir pārāk garš MI tērzēšanas paneļa atbildes ierobežojumam.

`import_model` gan pirmajā importā, gan atjaunināšanā atbildē dod `source`, proti, tās datnes `path` un `sha256`, ar kuru modelis ir sasaistīts. Tas pieņem SolidCraft `.sc` un `.solidcraft` datnes. Atjaunināšana dod arī `changes`, padara modeļa operācijas novecojušas un neveic ne ģenerēšanu, ne postprocesēšanu. `set_model_link` ietilpst pamata rīku kopā, ko MI tērzēšanas panelis nosūta lokālam modelim.

`turn_part` pagriež uzstādījuma detaļas tāpat, kā to dara lapas Setups pagriešanas rindas. `deg` ir trīs leņķi ap X, Y un Z: detaļas tiek pagrieztas **līdz** šiem leņķiem, skaitot no modelētā stāvokļa, vai, ja norādīts `by: true`, **par** šiem leņķiem no to pašreizējā stāvokļa. `pivot` saglabā detaļas punktu WCS sākumpunktā (`wcs_origin`, noklusējums) vai saglabā detaļu gabarītu centru tajā pašā vietā (`part_centre`). `setup` nosauc uzstādījumu; bez tā tiek izmantots aktīvais uzstādījums. Viens izsaukums ir viens atsaukšanas solis. Izsaukums tiek noraidīts, ziņojumā nosaucot problēmu: nezināms uzstādījums, `deg`, kas nav trīs skaitļi, cita pivot vērtība, uzstādījums bez detaļas un pagriešana, kas neko nemaina.

`add_operation` un `edit_operation` pieņem `rest.source` ar jebkuru no abiem vārdiem, ko uzskaita `list_operation_types`: `entered_tool` vai `previous_operations`. Atslēga, kuras atlikušā materiāla (rest) grupā nav, piemēram, `rest.previous_tool`, joprojām tiek noraidīta, ziņojumā to nosaucot.

Operācijai `Drill` parametrs `top_z` ir urbšanas ciklu R plakne (tur beidzas ātrā pārvietošana un sākas padeves kustība; tā nav urbuma atvere). Jaunai operācijai `Drill` parametra `top_z` noklusējuma vērtība ir 2 mm virs modeļa augšas (vai 2 mm virs sagataves augšas, ja izmanto `add_hole_pattern`). Ja `top_z` iestata urbuma augšā, operācija joprojām tiek ģenerēta un apstrādāta ar postprocesoru, pievienojot piezīmi `R plane on hole top:`.

Operācijai `Contour` komandas `add_operation` un `edit_operation` pieņem neobligātus parametrus `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, noklusējumi `0.25`, `1`, `0`) un `finish_feed` (pozitīvs skaitlis, mm/min). Nododot `"finish": {}`, secība tiek ieslēgta ar noklusējuma vērtībām, `"finish": null` to noņem, `"finish_feed": null` noņem atsevišķi iestatīto padevi, lai galapstrādes un atkārtotie gājieni pārmantotu `feed`, un, ja kādu no abām atslēgām izlaiž, tās pašreizējā vērtība saglabājas.

`add_accessory` mīkstajam žoklim pieņem `preset` — vienu no deviņiem standarta izmēriem (skatiet [Sagataves nostiprināšana](@/guide/set-up/workholding.md)). `add_accessory` un `set_accessory` mīkstajam žoklim pieņem `bolt_centres`, `screw` un `material` (materiāls); `null` notīra skrūvju centrus vai skrūvi. Nezināma sagatavotā vērtība (preset), `preset` cita veida piederumam un nezināms materiāls tiek noraidīti, ziņojumā tos nosaucot.

### MCP rīku uzziņa un lokālā modeļa uzvedne

`camcraft-cli mcp reference` izdrukā Markdown tabulu ar visiem MCP rīkiem, to argumentiem un pilnu aprakstu. Tā nolasa to pašu tabulu, ko `tools/list`, tāpēc nekad nav novecojusi. `camcraft-cli mcp prompt` izdrukā kompaktu uzvedni lokālam modelim (piemēram, ar Ollama, LM Studio vai `llama-server`): darba noteikumus un pēc tam pa vienai rindai katram rīkam. AI Chat paneļa priekšiestatījums Local Prompt-JSON nosūta tos pašus noteikumus.

### Izlīdzināšana un sākumpunkti

`align_part_cylinder` pieņem cilindriskas sienas izvēli `pick` no `list_features`. Izvēlieties `target: "x"`, `"y"` vai `"z"` (noklusējums Z). Neobligātais `flip` apvērš asi; `angle_deg` pagriež izlīdzināto detaļu ap to. Tas maina detaļas izlīdzinājumu, nevis WCS.

`place_setup_origin` saglabā WCS pagriezienu. Iestatiet `source` uz `model_box` vai `stock_box` kopā ar `point: "corner"` vai `"centre"`. Izmantojiet `source: "vertex"` ar virsotnes izvēli `pick`, lai to novietotu uz modeļa elementa. Abi rīki pieņem nosauktu `setup`; ja tas nav norādīts, tiek izmantots aktīvais uzstādījums. Katra izmaiņa ir viens atsaukšanas solis.

### Postprocesora opcijas

`get_post_options {}` nolasa dokumenta opcijas. Norādiet `setup`, lai nolasītu nosaukta uzstādījuma faktiski spēkā esošās opcijas un `follows_document` stāvokli. `set_post_options` izmanto to pašu nepārprotamo mērķi: ja `setup` nav norādīts, tiek mainīts dokuments, pat ja aktīvs ir cits uzstādījums. Izlaistie lauki saglabā pašreizējās vērtības.

Piemēram, `set_post_options {"setup":"Finish","per_op":true}` piešķir uzstādījumam Finish savas opcijas. `set_post_options {"setup":"Finish","follow":true}` atjauno tā sekošanu dokumentam. Nekombinējiet `follow: true` ar opciju laukiem. Opcijas ietver `skip_stops`, `per_op`, `threading` (`g32` vai `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` un `explain`. Pieļaujamās vērtības skatiet `tools/list`.

`detect_holes` laukā `skipped` norāda urbumus, kurus tas neizveido: izlasiet to, pirms pieņemat, ka katrs urbums ir kļuvis par operāciju. Noraidīta operācija Bore netiek nemanāmi aizstāta ar urbšanas operāciju Drill. Ja norādīts `model`, katram urbumam ir `floor`: `through`, `confirmed` vai `unresolved` (urbums iziet tukšā telpā, tas nav dibens).

### Ārēju NC programmu simulācija

`simulate_gcode` ir pieejams, izmantojot bezgrafikas (headless) MCP ar lokālo stdio. Norādiet uzticamu lokālu parastu UTF-8 failu servera darba direktorijā. Ceļa pārbaude ir vienošanās, kas paredzēta uzticamai ievadei. Direktorijas ieraksts var mainīties laikā starp pārbaudi un atvēršanu. Failu lielums ir ierobežots līdz 16 MiB, un parsētāja limits ir 100,000 (simt tūkstoši) kustību. Fiksētie cikli pirms izpildes tiek ieskaitīti pēc aplēstā kustību skaita, kādā tie izvēršas. Nododiet `path` un faktisko `initial_position_mm` kā `[X, Y, Z]` pirmās kustības darba koordinātu sistēmā. Izmantojiet `tool_map`, lai programmas instrumenta numuru sasaistītu ar dokumenta instrumentu, piemēram, `{"7":"EM-0400-2FL"}`. Citi T numuri izmanto dokumenta instrumentu numurus. Norādiet `setup`, lai izvēlētos nosauktu uzstādījumu, vai izlaidiet to, lai izmantotu aktīvo uzstādījumu. `dialect` noklusējuma vērtība ir `rs274`. Atbalstītos frēzēšanas ISO G-koda dialektus skatiet `tools/list`. PICOMAX Klartext neietilpst šī MCP rīka darbības jomā.

Atbildē ir posmu un kustību skaits, ar paraugpunktiem aprēķinātā sagatave un novirze, ja uzstādījumam ir mērķa modelis. Konstatējumiem, ja iespējams, ir pievienoti avota rindu numuri. Visu programmu skarošās problēmas un piezīmes apraksta pārbaudes, kurām nav avota rindas vai kuras nevarēja veikt. Palīgierīces tiek vērtētas pēc to noslēgtajiem režģiem, tāpat kā `verify`, tāpēc instruments var iziet cauri spraugai skrūvspīlēs. Palīgierīce bez noslēgta režģa tiek vērtēta pēc tās gabarītkastes. Pārskats nemaina dokumentu un tā ģenerētās operācijas.

### Postprocesora skripti

`list_posts {}` uzskaita iebūvētos postprocesorus un lietotāja `.cps` failus. Katrā rindā norādīti atbalstītie darbgaldu veidi, programmas mērvienības, faila paplašinājums un deklarētās opcijas. `select_post {"post":"Haas"}` vienā atsaukšanas solī izvēlas dokumenta postprocesoru. Norādiet `.cps` faila ceļu pielāgotam skriptam vai `null` noklusējuma postprocesoram.

`preview_post` izpilda skriptu un atgriež programmas tekstu, neierakstot failu. Norādiet `source` vai `path`, kā arī `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Izlaidiet `sample`, lai izmantotu dokumenta operācijas un tām piemontētos darbgaldus. `machine` norādiet tikai paraugam. Skripta kļūdas gadījumā tiek atgriezts `ok: false` un kļūdas rindas numurs, skaitot no viena. `findings` sniedz brīdinājumus tādā formā, kāda ir `verify` konstatējumiem.

Ja `post` vai `preview_post` noraida programmas pārbaude vai brīdinājums, atbildē saglabājas tās teksts un tiek pievienots strukturēts saturs: `reason` (tas pats teksts) un `findings` tādā formā, kāda ir `verify` konstatējumiem. Ierakstīts `post` savus brīdinājumus uzskaita laukā `findings`.

`save_post_script {"file":"my-post","source":"..."}` saglabā mapē `CAMCRAFT_POSTS` vai mapē `camcraft/posts` lietotāja datu mapē. Norādiet tikai faila nosaukumu. Lai aizstātu esošu failu, izmantojiet `"overwrite": true`. Darbojošās lietotne pirms postprocesora saglabāšanas vai izvēles pieprasa apstiprinājumu. Lai atļautu saglabāšanu, palaidiet bezgrafikas (headless) serveri (`camcraft-cli mcp`) ar `--allow-post-save`.

`get_readback {}` izpilda dokumentam piemontēto postprocesoru, neierakstot failu. Tas var pārbaudīt vienu programmu no iebūvētā Heidenhain Klartext postprocesora atbalstītā koordinātu sistēmā. Konsultatīvajā pārskatā ir `verdict`, `blocks_post`, `findings` un izlaisto konstatējumu skaits (`more`). Katrā konstatējumā norādīts noteikums, nopietnības pakāpe, programmas rinda vai `null` un ziņojums. Neatbalstītai izvadei spriedums ir `not-checked`, un pārskatā norādīts iemesls. Ja postprocesors noraida programmu, rīks atgriež šo atteikumu. `post` atbildē ir `readback` pārskats par tā ierakstīto programmu, arī tad, ja izmantota postprocesora aizstāšana.

<a id="agie-nominal-inspection"></a>

### Agie nominālā pārbaude

Piemontējiet Classic 2S veidni aktīvajam uzstādījumam. Novietojiet DXF uz 10 mm atskaites paralēlskaldņa augšējās virsmas un iestatiet darba Z nulles punktu tās augstumā. Izmantojiet `list_features`, lai noteiktu noslēgto ķēdi. Nododiet komandai `create_agie_inspection` tās ID, rasējuma nosaukumu, operācijas nosaukumu, 0.25 mm stieples instrumentu un 3 mm urbuma centru. Sākuma koordinātas ir globālās XY koordinātas milimetros. Operācijai nav apstrādes režīma iestatījumu kopas, un to var saglabāt un atkārtoti atvērt.

Izsauciet `export_agie_inspection` ar saglabātās operācijas nosaukumu un jaunu direktoriju. Direktorijas nosaukuma pēdējā daļa nosaka DOS faila nosaukuma pamatu ar lielajiem burtiem. CLI ekvivalents ir `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Darbvirsmas lietotnes izveides forma atrodas sadaļā **Setup → Post → Agie nominal inspection**. Izvēlieties saglabāto operāciju, lai izmantotu **Export Agie inspection setup**.

Importējiet ISO ģeometriju un skripta importa laikā turiet tās SBR failu blakus SBL failam. Izveidojiet jaunu sagatavi un pārliecinieties, ka darba soļu skaits ir nulle. Paša darbgalda izveidotajai sagatavei garums un platums ir nulle, jo fiziskās sagataves XY izmēri nav zināmi. Kontūra izmanto projekta darba nulles punktu. Fiziskās sagataves Z izmērs un asu gājiens bez norādītiem darbgalda ierobežojumiem paliek nepārbaudīti. Darbā izvēlēta vadības sistēmas noklusējuma perpendikulārā pievirze. Nostiprinājums, faktiskās ieiešanas un izejas trajektorijas un spēkā esošie erozijas iestatījumi paliek nepārbaudīti.

Bezsaistes (offline) Classic 2S sistēmā darba formālā pārbaude ziņo par nedefinētu tehnoloģiju (`Technologie: te definiëren`). Visas detaļas pārbaude ziņo arī, ka tās izmēri ir pārāk mazi (`Dimensions X, Y, Z: Waarde te laag`), jo pārbaudes detaļai nezināmā garuma un platuma vietā ierakstīta nulle.

### Simulācijas uzdevums

`export_sim_job` ieraksta viena uzstādījuma simulācijas uzdevumu (sim job) jaunā vai tukšā `directory`; `setup` ir nepieciešams, ja projektā ir vairāk nekā viens uzstādījums. Tas ir tas pats eksports, ko veic [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), kur uzskaitīti faili un atteikumi. Tas nemaina nevienu dokumentu.

### Instrumentu bibliotēkas un darbgaldu instrumentu tabulas

`import_tool_library` un `export_tool_library` pieņem gan paša formāta `.camtools` failus, gan Tormach PathPilot `.csv` instrumentu tabulas un Hurco WinMax `.TCM` bibliotēkas. Nododiet neobligātos `format` (`"auto"`, `"camtools"`, `"pathpilot"` vai `"hurco"`) un `units` (`"mm"` vai `"inch"`; vadības sistēmu tabulām noklusējums ir dokumenta mērvienības). Hurco `.TCM` eksports noraida instrumentu, kura turētājs nenorāda instrumenta garumu no vārpstas bāzes līnijas (zīmēts profils, importēts ķermenis, komponenšu salikums): šādu instrumentu eksportējiet uz `.camtools`. Par lauku atbilstību un atteikumiem skatiet [Instrumenti un instrumentu bibliotēkas](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Instrumentu komponentes un kopsalikumi

Instrumentu ar maināmām plāksnītēm var salikt no komponentēm: turētāja vai adaptera, frēzes korpusa ar plāksnīšu ligzdām un maināmās plāksnītes. `list_tool_components` uzskaita iebūvētās komponentes, jūsu komponenšu bibliotēku un dokumenta komponentes. Ar `compatible_with` tas atstāj tikai tās komponentes, kas der norādītajai, piemēram, frēžu korpusus, kuros var ievietot konkrētu plāksnīti. `set_tool_assembly` saliek dokumenta komponentes uz instrumenta, un instrumenta diametrs, stūra rādiuss un turētāja ķermenis izriet no šī salikuma. `get_tool_assembly` nolasa salikumu. `upsert_tool_component` rediģē koplietotu komponenti, un visi no tās saliktie instrumenti mainās tajā pašā atsaukšanas solī. `set_tool_component_mesh` piešķir komponentei ķermeni no STEP, STL vai OBJ faila, ko novieto pēc tā montāžas koordinātu sistēmas, tāpat kā vārpstas vai virpas ķermeni. `edit_user_holder` rediģē turētāju pēc tā formas (konuss, iespīlējums, urbums, garums no bāzes līnijas, priekšgals un lielākais diametrs), tāpat kā turētāja veidlapā, vienā atsaukšanas solī. `sync_tool_component` pārņem komponentes bibliotēkas kopiju dokumentā. `save_library_component` un `delete_library_component` maina jūsu komponenšu bibliotēkas failu. Tās ir faila izmaiņas, un tās nevar atsaukt. Iebūvētās komponentes ir tikai lasāmas.

### Ģenerēšana fonā un atcelšana

**Headless** režīmā (`camcraft-cli mcp`) `generate` darbojas fona darba pavedienā (nenosauktam `generate {}` pa vienai operācijai programmas secībā, izlaižot operācijas, kas jau ir aktuālas vai tika noņemtas pirms to kārtas). Pievienotais režīms (`--connect`) joprojām ir sinhrons.

Noraidīta operācija neaptur nenosauktu `generate`: visas turpmākās operācijas joprojām tiek ģenerētas, un katra ģenerēšana ir īsts, atsaucams solis, tāpat kā lietotnē. Pēc tam izsaukums atbild ar kļūdu, kurā nosaukta katra noraidītā operācija, pa vienai rindai katrai programmas secībā, un pēdējā rinda `generated: A, B` ar operācijām, kuras tas tomēr ģenerēja. Nosaukts `generate` pārģenerē tajā nosauktās operācijas neatkarīgi no to stāvokļa. `cam.generate()` skriptā darbojas tāpat. Lai pārbūvētu visas operācijas, gan aktuālas, gan neaktuālas, skatiet [Visu pārģenerēšana](@/guide/automate/mcp-regenerate-all.md).

Kamēr darbojas headless `generate` darba process:

- Uz citiem izsaukumiem nekavējoties atbild sesijas pavedienā, tāpēc JSON-RPC atbildes var pienākt citā secībā nekā pieprasījumi (tās saskaņo pēc `id`).
- `get_job` nekavējoties nolasa aktīvo dokumentu un ziņo operācijas pašreizējo statusu (`"never"` vai `"stale"`), līdz darba process pabeidz darbu un ievieto dokumentā trajektoriju (`"ok"`).
- `save_project` atbild nekavējoties un ieraksta dokumentu tādu, kāds tas pašlaik ir, bez vēl neievietotās instrumenta trajektorijas (parastie tikai lasāma un novecojuša faila `overwrite` noteikumi joprojām ir spēkā).
- Otrs `generate` tiek noraidīts, kamēr darba process ir aktīvs, arī tad, ja atcelts darba process vēl tikai apstājas (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` un `new_document` tiek noraidīti, kamēr darbojas darba process (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Mērķa operāciju drīkst rediģēt vai atsaukt, kamēr darbojas tās darba process, bet, kad darba process pabeidz darbu, CamCraft pārbauda, vai operācija un kešotā trajektorija joprojām atbilst tam, kas tika sagatavots; ja tās ir mainījušās, rezultāts tiek atmests un `generate` atbild ar kļūdu (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Mērķa operācijas dzēšana, kamēr darbojas tās darba process (`delete_operation`, tās pievienošanas `undo` vai pārdēvēšana), aptur ģenerēšanu. Izsaukums, kas to noņēma, saņem atbildi pirmais. Pēc tam `generate` uzreiz atbild ar kļūdu (`generate: <name> - stopped: the operation was deleted or renamed while it generated`) un rindu `not generated: A, B` par rindā gaidošajām operācijām, kuras tas atstāj neģenerētas. Darba process tiek atcelts, kā aprakstīts tālāk, un atbrīvo savu vietu, kad sasniedz nākamo atcelšanas punktu.
- Nosūtot JSON-RPC paziņojumu `notifications/cancelled` ar `{ "requestId": <id> }`, tiek atcelts atbilstošais headless `generate`: atlikušās rindā gaidošās operācijas tiek notīrītas, uz paziņojumu un atcelto pieprasījuma id atbilde netiek sūtīta, un jebkurš vēl apstrādē esošs rezultāts tiek atmests, neskarot dokumentu vai atsaukšanas vēsturi. Atbalstītie ģeneratori kooperatīvi pārbauda atcelšanu, lai apstātos agrāk un atbrīvotu darba procesa vietu: 3D Pocket līmeņu virkne un nemainīga Z augstuma kontūru gredzeni katrā Z līmenī, rastra saime (Parallel, Scallop, Blend un Swarf) pie nākamās līnijas, Morph pāreja pie nākamā līmeņa, Pencil un Corner gājieni pie nākamās šķautnes vai posma, pārbaudītāja kāta un turētāja pārbaude katrā griešanas augstumā, kā arī ģenerēšanas uzdevuma sākuma un pēc-atlikumapstrādes robežās. Atcelts ģenerators neatgriež instrumenta trajektoriju. Citi gājieni pirms vietas atbrīvošanas pabeidz pašreizējo soli, tāpēc otrs `generate` kādu laiku var tikt noraidīts. Saņemot EOF standarta ievadē, serveris pirms iziešanas gaida, līdz neatceltais aktīvais darba process pabeidz darbu un ieraksta savu atbildi.

### Detaļu izkārtošana uz loksnes

`nest_sheet` izkārto 2D detaļas uz taisnstūra loksnēm un atbild ar izkārtojumu kā bezstāvokļa priekšlikumu: novietojumi katrā loksnē, skaits un izmantojums, kā arī neizvietotās detaļas ar risinātāja norādīto iemeslu. Katrā novietojumā norādīts `tx`, `ty`, `angle_deg` un `mirrored`. Piemērojiet tos šādā secībā: ja ir iestatīts `mirrored`, spoguļojiet X (`x` uz `-x`), pēc tam pagrieziet pretēji pulksteņrādītāja virzienam ap detaļas koordinātu sākumpunktu par `angle_deg`, pēc tam pārvietojiet par `tx` un `ty`. Spoguļotai detaļai pie 90 vai 270 grādiem cita secība dod citu pozīciju.

## Sesijas piemērs

Katrs izsaukums ir `tools/call`; tālāk dotās atbildes ir saīsinātas.

1. `import_model { "path": "bracket.step" }` - modelis tiek pievienots dokumentam.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - sagatave aktīvajam uzstādījumam. Kaste vai cilindrs saglabā uzstādījuma kastes vai cilindra sagataves vietu (piemēram, pēc `fit_stock`); lai to novietotu, norādiet `origin` ([x, y, z], mm). Uzstādījums, kuram vēl nav sagataves vai kura sagatave ir no modeļa, sākas sākumpunktā. Sagatave no modeļa atrodas uz sava modeļa un noraida `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - instruments tiek pievienots dokumentam.
4. `list_operation_types {}`, pēc tam `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - operācija, kas aizpildīta ar šī veida noklusējuma vērtībām. Tā vēl nav ģenerēta.
5. `generate {}` - instrumenta trajektorijas visām operācijām, kas nav aktuālas.
6. `verify {}` - konstatējumi par katru operāciju un programmas līmeņa postprocesora pārbaudes vārti; `"ok"` ir patiess tikai tad, ja postprocesors programmu ierakstītu.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - ierakstīto failu nosaukumi vai noraidīšanas iemesli.
8. `undo {}` - atceļ pēdējo izmaiņu, ja rezultāts nav tāds, kādu vēlējāties.

## AI tērzēšanas panelis

Logā ir dokojams panelis, kurā var sarunāties ar AI modeli, neizejot no lietotnes. Atveriet to no **View > Panels > AI Chat**; tas atveras blakus Properties. Tas izsauc tos pašus MCP rīkus, ko ārējs aģents, tāpēc katra izmaiņa ir atsaucama komanda ar tām pašām pārbaudēm.

Ko piedāvā panelis:

- **Provider** un **Model**. Nodrošinātāji ir Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON un Local Q&A (Read-Only). **Choose model** uzskaita nodrošinātāja modeļus. Rindas zem tā norāda, kur nodrošinātājs darbojas un ko modelis spēj.
- **Offline only** noraida jebkuru mākoņa priekšiestatījumu, pirms kaut kas tiek nosūtīts.
- **Attach selection** kopā ar uzvedni nosūta jūsu pašreizējo atlasi. Tā ir izslēgta, līdz to atzīmējat. **Attach screenshot** ir atspējota: panelī norādīts, ka skatloga ekrānuzņēmuma uzņemšana nav pieejama.
- **Prompt** lauks ar **Send** un **Cancel**. Katrs rīks, ko modelis izsauc, tiek parādīts kā kartīte ar tā statusu.
- Modelis ar rīkiem lielāko daļu no tiem palaiž tieši, bet vispirms lūdz atļauju rīkam, kas veic postprocesēšanu, kaut ko dzēš (katrs `delete_` rīks), aizstāj dokumentu, lasa vai raksta failu (jebkurš izsaukums ar `path` vai `output`) vai maina mašīnu, postprocesoru, abās pusēs balstīto sasveramo rotācijas galdu, lokšņu uzdevumu, režīmu, kurā detaļa ir vārpstā, vai sagataves nostiprināšanas nominālvērtību. Piemēri: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** un **load_machine**. Lokāls modelis bez rīkiem un **Local Prompt-JSON** lūdz atļauju pirms katra rīka, kas maina dokumentu. **Local Q&A (Read-Only)** nepalaiž nevienu rīku un rāda paziņojuma joslu. Pieprasījuma logā parādās **Confirmation required**, rīks un tā argumenti ar **Allow** un **Deny**. Deny paziņo modelim, ka lietotājs atteica.
- **Undo Turn** ar vienu klikšķi atceļ visas viena tērzēšanas gājiena izmaiņas. Tā ir atspējota un atsakās darboties, tiklīdz pēc tam esat veicis izmaiņu ar roku.

Darbvirsmas lietotnē iebūvētais panelis savienojas ar mākoņa nodrošinātājiem un lokālo Ollama. Atslēgas vispirms ņem no vides mainīgajiem vai no operētājsistēmas atslēgu krātuves, izmantojot **Set API key...** panelī. Visi paneļa lokālie priekšiestatījumi izmanto Ollama, un panelī nav galapunkta lauka. Par nodrošinātāja iestatīšanu, ārējiem klientiem, pašreizējiem ierobežojumiem un četriem izstrādātiem CAM uzdevumu piemēriem skatiet [AI lietošana ar CamCraft](@/guide/automate/ai.md).

## Atsaukšana un atsaukto izmaiņu atjaunošana

Katrs rīks, kas veic izmaiņas, ir viens atsaukšanas solis, un `undo` / `redo` pārvietojas pa to pašu vēsturi, ko Ctrl+Z / Ctrl+Y. Pievienotajā režīmā tā ir atvērtā loga vēsture, tāpēc jūs varat ar roku atsaukt aģenta soli, un aģents var atsaukt jūsējo.

## Atteikumi

Rīks, kas nevar izdarīt prasīto, atbild ar kļūdu, kurā nosaukts rīks un iemesls, piemēram, `edit_operation: ...`, un dokuments paliek nemainīts. Rīkam nezināms arguments tiek noraidīts, nevis ignorēts, tāpēc drukas kļūda nekad netiek uztverta kā „izpildīts”. Ir spēkā tie paši iemesli, ko norāda logs: skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md). Negaidīta iekšēja kļūme tiek notverta un paziņota kā atteikums; tā nepārtrauc sesiju.

`save_project` pāri pēdējam atvērtajam vai saglabātajam failam tiek noraidīts, ja šis fails diskā ir mainījies pēc tam, kad sesija to atvēra vai saglabāja. Piemēram, to ierakstīja otrs CamCraft logs, `git pull` vai kolēģis koplietotā mapē. Kļūdā ir nosaukts fails. Saglabājiet ar citu ceļu vai izsauciet rīku vēlreiz ar `overwrite: true`, lai aizstātu failu. Logā Save tādā pašā gadījumā parāda uzaicinājumu.

Daži labojumi netiek noraidīti, bet izdodas, un atbildes augšējā līmenī ir lauks `warning`. Operācijai **2D Pocket** `add_operation`, `edit_operation`, `set_tool` un `set_operation_area` iekļauj `"warning"`, ja precīzajā apgabalā, ko apstrādās `generate` (pēc instrumenta rādiusa un `stock_to_leave` atņemšanas), instrumentam nav nevienas iespējamas pozīcijas; tas brīdina, ka `generate` noraidīs operāciju, jo apgabals ir šaurāks par instrumentu. Savukārt **Slot** `edit_operation`, kas maina `width`, `stock_to_leave` vai `floor_radius` tā, ka instruments ir platāks par `width - 2 * stock_to_leave`, tiek uzreiz noraidīts, un dokuments paliek nemainīts.

## Drošība

Uz aģentu attiecas tie paši noteikumi, kas uz jums. `verify` ziņo, kas neļautu apstrādāt ar postprocesoru, un `post` atsakās, norādot iemeslus, ja kāda operācija ir novecojusi, operācijas pašas pārbaudes ir atradušas kaut ko nedrošu, simulācija atrod nevēlamu instrumenta iegriešanos detaļā vai ir pārsniegts kāds darbgalda ierobežojums. Aģents šīs pārbaudes nekādi nevar izlaist. Ar postprocesoru izveidotu programmu joprojām pārbauda ierastajā veidā: pārskatiet to G koda skatītājā un pirms materiāla griešanas pārbaudiet to uz darbgalda (gājiens gaisā bez griešanas, izpilde pa vienam ierakstam, samazināts padeves procents (feed override)). Skatiet [Apstrāde ar postprocesoru](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Pirmā pārbaude

Vispirms pārbaudiet klientā CamCraft servera statusu un rīku sarakstu. Rīku saraksta iegūšanai (`tools/list`) nav vajadzīgs ne modeļa pieprasījums, ne maksas pakalpojumu sniedzēja izsaukums. Ja izmantojat uzvedni aģentam, tā pakalpojumu sniedzējs var iekasēt maksu par šo sarunu:

> Izmanto tikai CamCraft serveri. Uzskaiti tā rīkus, pēc tam izsauc `list_operation_types` ar `{}`. Ziņo par pieejamajiem operāciju veidiem. Neko neimportē, nerediģē, neģenerē, nesaglabā un neizvadi ar postprocesoru.

Panākums ir netukšs rīku saraksts un rezultāts ar operāciju veidiem, parametriem un noklusējuma vērtībām, nevis tikai modeļa apgalvojums, ka savienojums ir izveidots. Pievienotajā režīmā izsauciet arī `get_job` un salīdziniet tā uzstādījumu ar atvērto logu. Šī darbība tikai nolasa datus. Fona (headless) režīmā tukšs neatkarīgs apstrādes uzdevums ir normāla parādība. Neviena no šīm pārbaudēm nepierāda, ka apstrādes programma ir droša. Ja pārbaude neizdodas, pirms prasāt jebkādu labojumu, izlasiet [Savienojuma diagnostika](#connection-diagnostics).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
