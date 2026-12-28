+++
title = "AA agenteak (MCP)"
description = "Utzi AA agente bati CamCraft gidatzen: konfigurazioa, exekuzio-moduak, tresnak, desegitea eta segurtasuna."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

CamCraft-ek [Model Context Protocol](https://modelcontextprotocol.io) (MCP) zerbitzari bat dauka. Hari konektatutako AA agente batek lan bat eraiki dezake zuk leihoan egingo zenukeen modu berean: eredu bat inportatu, pieza gordina ezarri, erremintak eta eragiketak gehitu, erreminta-ibilbideak sortu, haiek egiaztatu, NC programa postprozesatu eta egin duena desegin. Agente batek egiten duen aldaketa bakoitzak leihoak erabiltzen duen komando desegingarri bera exekutatzen du; beraz, egiaztapenek eta desegite-historiak berdin jokatzen dute.

## Zerbitzaria abiaraztea

Zerbitzaria komando-lerroko tresnaren parte da:

```
camcraft-cli mcp
```

JSON-RPC 2.0 erabiltzen du sarrera eta irteera estandarraren bidez, mezu bat lerroko (MCP stdio garraioa); beraz, ez da inoiz beste ezer inprimatzen stdout-en. Normalean ez duzu eskuz exekutatzen: MCP bezero batek prozesu ume gisa abiarazten du eta harekin komunikatzen da.

### Exekuzio-moduak

| Modua | Abiaraztea | Agenteak gidatzen duena |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Zerbitzariak memorian daukan dokumentu bakarra. Leihorik ez. |
| **Irekitako aplikaziora konektatuta** | Abiarazi aplikazioa `camcraft-ui --mcp-port <port>` komandoarekin (edo ezarri `CAMCRAFT_MCP_PORT`), eta ondoren bezeroak `camcraft-cli mcp --connect 127.0.0.1:<port>` exekutatzen du | Irekitako leihoko dokumentua, zuzenean: agentea lanean ikusten duzu, eta haren urratsak leihoaren desegite-historian geratzen dira. |

Konektatutako modua desgaituta dago zuk eskatu ezean. Aplikazioak loopback helbidean (127.0.0.1) soilik entzuten du, bezero bakarra hartzen du aldi bakoitzean, eta, lehenespenez, 300 segundoz lerro osorik bidaltzen ez duen bezeroa deskonektatzen du. `--mcp-port` saio aktibo batek ere lekua uzten du 30 minuturen buruan (edo `--mcp-idle-timeout` igarotakoan, hori luzeagoa denean), beste bezero bat konektatzeko zain badago. Itxiera garbi baten aurretik mezu bat bidali zuen ilarako bezeroa zain dagoela zenbatzen da oraindik, TCPk ezin baitu bereizi itxiera garbi bat eta erantzun baten zain dagoen idazketa-aldeko itxiera erdia. `0` atakak ataka libre bat aukeratzen du.

Ezarri `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` jarduerarik gabeko tarte luzeago baterako. `CAMCRAFT_MCP_IDLE_TIMEOUT` aldagaiak balio bera ematen du; aukerak lehentasuna du. Erabili 64 biteko zeinurik gabeko zenbaki oso batean sartzen diren segundo oso ez-negatiboak. `0` balioak jarduerarik ezagatiko iraungitzea desgaitzen du, baita UI estekan autentifikatu ondoren ere, eta saioak 30 minuturen buruan lekua uztea ere desgaitzen du. Ingurune-aldagai huts batek balio lehenetsia erabiltzen du. Balio baliogabe batek abiaraztea gelditzen du, errorea izendatuta. UI estekak bost segundoren barruan baliozko hello mezu bat eskatzen du oraindik. Lerro-mugak, bezero bakarraren jabetza eta itzaltzea ez dira aldatu. Ezarri aukera hau aplikazioan, ez stdio zubian. Zubia ez da automatikoki berriro konektatzen aplikazioak konexio bat ixten duenean.

<a id="setting-up-an-mcp-client"></a>

### MCP bezero bat konfiguratzea

Erabili **tokiko stdio** zerbitzari bat zure bezeroan. Bezeroak `camcraft-cli` abiarazten du; ez sartu aplikazioaren TCP helbidea HTTP edo SSE URL gisa. Konektatutako moduak ere CLI erabiltzen du stdio zubi gisa.

Argibide hauek CamCraft-en v0.26.0 ondorengo iturburu-kodearekin eta estekatutako bezero-dokumentazioarekin egiaztatu dira. Bezeroen menuak alda daitezke.

#### Aurkitu instalatutako exekutagarria

Erabili bide-izen osoa, ez bezeroaren PATH aldagaiaren mende dagoen komando soil bat. Gorde instalazio osoa, bere baliabideak barne.

| Sistema eragilea eta instalazioa | CLIaren bide-izena | Aplikazioaren bide-izena konektatutako modurako |
|---|---|---|
| macOS, aplikazioa `/Applications` karpetara eramanda | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows instalatzailea, erabiltzaile bakoitzaren karpeta lehenetsia | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows zip eramangarria | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB edo RPM | `/usr/lib/camcraft/camcraft-cli` (`/usr/bin/camcraft-cli` fitxategiak ere biltzen du) | `/usr/lib/camcraft/camcraft-ui` (`/usr/bin/camcraft` fitxategiak ere biltzen du) |
| Linux tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

macOS-en, aplikazioa beste kokaleku batean egoteak aurrizkia aldatzen du. Windows instalatzaileak, lehenespenez, erabiltzaile bakoitzerako instalazioa egiten du. Haren **all users** moduak `%ProgramFiles%\camcraft` proposatzen du horren ordez. Bi karpetetako edozein alda daiteke. Erabili lasterbidearen helburuko benetako karpeta. Zabaldu `%LOCALAPPDATA%` edo `%ProgramFiles%` bide-izen osora bezeroaren sarrera batean jarri aurretik; taula honetako laburdura horiek ez dira bezeroen aldagai eramangarriak. Artxibo eramangarri bat edozein lekutan erauz daiteke. AppImage, Flatpak edo Snap kasuan, erabili pakete horren abiarazteko mekanismoa; ez eman ontzat haren barneko exekutagarriak tarball-aren bide-izena duenik.

Windows eta Linux karpetek `assets/posts` eta `assets/machines` behar dituzte exekutagarriaren ondoan. macOS sortak `Contents/Resources/assets` karpetaren barruan gordetzen ditu. Instalatutako exekutagarrirako esteka sinbolikoak onartzen dira v0.25.0 bertsioaz geroztik. Bitarraren **kopia** hutsa ez da instalazio bat: ezin ditu baliabide horiek aurkitu. Ez atera bere karpetatik.

Beheko adibideek macOS-eko bide-izena erabiltzen dute. Erabili aurretik, ordeztu zure instalazioaren bide-izenarekin. JSONen, ihes-karakterea jarri Windows-eko alderantzizko barrei, adibidez `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. TOMLen, `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` bezalako kate literal batek ez du alderantzizko barra bikoitzik behar. Ez jarri shell-eko komatxorik JSON edo TOML komando-balio baten barruan.

#### Aukeratu leihorik gabeko edo konektatutako modua

| Bezeroa | Leihorik gabeko moduaren konfigurazioa | Konektatutako moduaren konfigurazioa |
|---|---|---|
| Claude Code | `claude mcp add`, azken argumentua `mcp` dela, behean erakusten den bezala | Komando bera, `mcp --connect 127.0.0.1:7777` erabilita |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Sarrera bera, `args: ["mcp", "--connect", "127.0.0.1:7777"]` erabilita |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Taula bera, `args = ["mcp", "--connect", "127.0.0.1:7777"]` erabilita |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Sarrera bera, `args: ["mcp", "--connect", "127.0.0.1:7777"]` erabilita |

**Konektatutako** modurako, abiarazi lehenik instalatutako aplikazioa. macOS-eko terminal batean:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Linux-en, jarri instalatutako aplikazioaren bide-izen osoa komatxo artean, modu berean. Windows PowerShell-en, erabili dei-eragilea eta zure benetako bide-izena, adibidez:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Eduki aplikazio hau irekita. Erabili ataka bera bezeroaren konfigurazioan. Deskonektatu konektatutako beste bezeroak: aplikazioak aldi berean bakarra zerbitzatzen du. Ataka `0` bada, irakurri hautatutako ataka aplikazioaren erregistroan eta ordeztu beheko `7777`. Leihorik gabeko moduak ez du aplikaziorik behar, eta ez du partekatzen irekitako leihoaren dokumentua ez desegite-historia. Leihorik gabeko prozesu bakoitzak bere dokumentua du memorian. Gorde proiektua esplizituki, prozesua itxi ondoren geroagoko aldaketak mantendu behar badituzu.

#### Claude Code

Exekutatu komando hauetako **bat** zure shell-ean. `--` aurreko aukerak Claude Code-renak dira; ondorengo komandoa eta argumentuak CamCraft-enak dira. Erabiltzaile-esparruak sarrera `~/.claude.json` fitxategian gordetzen du, proiektu guztietarako.

Leihorik gabe:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Konektatuta:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Windows-en, erabili komando bera, Windows-eko exekutagarriaren bide-izena komatxo artean jarrita. Ez jarri `&` bide-izen horren aurrean: Claude Code-k abiarazten du, ez PowerShell-ek. Modua aldatzeko, kendu sarrera zaharra `claude mcp remove --scope user camcraft` komandoarekin, eta gero gehitu beste forma. Hasi Claude Code saio berri bat. Erabili `claude mcp get camcraft` edo `/mcp` konexioaren egoera eta tresnen baimenak ikuskatzeko. Ikusi [Claude Code MCP erreferentzia](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Ireki **Settings > Developer > Edit Config**. Bateratu `camcraft` sarrera lehendik dagoen `mcpServers` objektuan; mantendu zure beste zerbitzariak.

| Sistema eragilea | Konfigurazio-fitxategia |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Leihorik gabe:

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

Konektatuta, aplikazioaren entzulea abiarazi ondoren:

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

Gorde, itxi erabat Claude Desktop eta ireki berriro. Begiratu **Connectors** atalean CamCraft-en tresnak. CamCraft-ek berak ez du Node.js ez `npx` bilgarririk behar. Ikusi [tokiko zerbitzariak konfiguratzeko gida](https://modelcontextprotocol.io/docs/develop/connect-local-servers) ofiziala.

#### Codex

Bateratu taula **bakar** bat `~/.codex/config.toml` fitxategian (edo zure `CODEX_HOME` pertsonalizatuaren pean dagoen konfigurazioan). Ez deklaratu taula bera bi aldiz. Konfiantzazko proiektu baten `.codex/config.toml` fitxategiak ere izan dezake sarrera hau.

Leihorik gabe:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Konektatuta:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Hasi Codex saio berri bat. `codex mcp list` komandoak erregistratutako zerbitzariak erakusten ditu; erabili `/mcp` terminaleko bezeroan erabilgarri dauden tresnak ikuskatzeko. Ikusi [Codex MCP erreferentzia](https://developers.openai.com/codex/mcp).

#### Cursor

Erabili `.cursor/mcp.json` proiektuan, edo `~/.cursor/mcp.json` ordenagailu honetako proiektu guztietarako. Bateratu zerbitzaria lehendik dagoen objektuan. Hauek tokiko editorearen/CLIaren ezarpenak dira, ez ostatatutako Cloud Agent konfigurazio bat.

Leihorik gabe:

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

Konektatuta:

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

Gorde fitxategia. Ikuskatu zerbitzaria Cursor-en MCP ezarpenetan, gaitu eta, behar izanez gero, konektatu berriro. Eduki tresnen onarpena gaituta lehen egiaztapenean. Ikusi [Cursor MCP erreferentzia](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Konexio-arazoen diagnostikoa

| Sintoma | Egiaztapena eta ekintza |
|---|---|
| Ez da exekutagarria aurkitu, `ENOENT`, edo prozesua ez da abiarazten | Egiaztatu bide-izen osoa bezeroaren ingurunetik. Mantendu zuriuneak komando-kate bakar baten barruan. Erabili `camcraft-cli.exe` Windows-en. Terminal baten PATH eta mahaigaineko bezero baten PATH desberdinak izan daitezke. |
| `no posts folder found` edo `no machines folder found` | Leheneratu pakete osoa. Erabili haren exekutagarri instalatua edo esteka sinboliko bat, ez kopiatutako bitar bat. Tresnen zerrenda arrakastaz lortzeak bakarrik ez du frogatzen postprozesatzailearen baliabideak badaudenik. |
| `camcraft-cli: mcp --connect ...` komandoak konexioa ukatu dela jakinarazten du | Abiarazi lehenik aplikazioa `--mcp-port 7777` aukerarekin. Erabili ataka bera. Ez konfiguratu HTTP/SSE. |
| Konektatutako bezeroa zain geratzen da edo deskonektatu egiten da | Deskonektatu beste bezeroa. Konektatu berriro bost minutuko jarduerarik gabeko denbora-muga igaro ondoren. Egiaztatu aplikazioaren erregistroa eta bezeroaren MCP erregistroa. |
| Tresnarik ez konfigurazioa editatu ondoren | Egiaztatu JSON/TOML sintaxia, berrabiarazi edo konektatu berriro bezeroa, eta ikuskatu haren zerbitzariaren egoera eta baimenak. |
| Tresna batek fitxategiaren bide-izen bat ukatzen du | Irakurri mezuak aipatzen duen arrazoia. Erabili zerbitzaria exekutatzen duen ordenagailuko bide-izen absolutu bat. Egiaztatu sarbidea eta tresnaren murrizketak. Zuzeneko `open_project` eta `new_document` tresnek ez dute onartzen irekitako dokumentua ordeztea; erabili File > Open edo File > New aplikazioan. Ez ahuldu ukapen bat proba batek gainditu dezan. |

## Agente batek zer egin dezakeen

Ohiko fluxua hau da: `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Zerbitzariak bezeroaren lehen mezuari ematen dion erantzunak gauza bera esaten du, eta `get_job` tresnak dokumentu osoa itzultzen du edozein unetan. Uneko tresna-zerrenda ofiziala bezeroaren `tools/list` deiak itzultzen duena da; beheko taldeak uneko `main` adarreko tresnak dira.

| Arloa | Tresnak |
|---|---|
| Dokumentua eta historia | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Laguntza | `list_tips` |
| Modeloak, modelo-taldeak eta geometria partekatuak | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF eta SVG profilak | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Grabatzeko testua | `insert_text` |
| Eragiketa azkarrak (kota bidezko formak) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Ingerada-letrako testua (forma itxiak) | `insert_outline_text` |
| Loturak eta piezaren zero-puntuak | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Pieza-euskarriak eta piezaren lotura | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Erremintak eta erreminta-etxeak | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materialak eta ebaketa-baldintzak | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Lotura-orria | `export_setup_sheet_pdf` |
| Simulazio-lana | `export_sim_job` |
| Erreminten gorputzak eta zenbakiak | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Erreminta-osagaiak eta muntaketak | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Eragiketak | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Eredu-karpetak | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Zulo-ereduak zenbakietatik (modelorik gabe) | `add_hole_pattern` |
| Piezak xaflan antolatzea (egoerarik gabeko antolaketa) | `nest_sheet` |
| Hautatutako zulo bat zulo-zerrenda batean sartu edo handik atera | `add_picked_hole`, `remove_picked_hole` |
| Eragiketa lau baten plano inklinatua (3+2), hautatutako aurpegi lau batetik | `set_tilt_from_face` |
| Geometria hautatzea | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Sortu, egiaztatu, postprozesatu | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie ikuskapen nominala | `create_agie_inspection`, `export_agie_inspection` |
| Haztagailuaren neurketak inportatzea | `import_probe_results` |

Dokumentu-fitxen tresnek konektatutako zuzeneko leiho batean bakarrik funtzionatzen dute. `list_documents` tresnak ID egonkorrak itzultzen ditu eta fitxa aktiboa identifikatzen du. `activate_document` eta `close_document` tresnek uko egiten dute postprozesatze bat martxan edo gelditzen ari den bitartean. Gainerako MCP tresnak fitxa aktiboan aritzen dira; interfaze grafikoko fitxa-aldaketak ez zaizkio agenteari jakinarazten. Aparkatutako lana zain geratzen da bere fitxa berriro aktibo egon arte.

Geometria partekatua izen bat duen hautapen-zerrenda bat da, eragiketek partekatu ahal izango dutena; eragiketak oraindik ezin dira geometria partekatu batekin estekatu. `create_shared_geometry` tresnak `picks` (pieza-modeloetako edo DXF profiletako `list_features` IDak; errepikapen zehatzak baztertu egiten dira) eta aukerako etiketa bat hartzen ditu, eta geometriari `GeometryN` gako egonkor bat ematen dio. Izena aldatzeko eta ezabatzeko tresnek gakoa edo etiketa hartzen dute. Izena aldatzeak gakoa eta hautapenak mantentzen ditu; ezabatzeak ez du modelorik ukitzen, eta desegiteak haren hautapenak itzultzen ditu. Aldaketa bakoitza desegite-urrats bat da, eta hautapen oker bat, etiketa huts edo hartuta dagoen bat edo izen ezezagun bat ukatu egiten da, errore-mezuan izena aipatuz eta ezer aldatu gabe. `list_shared_geometries` irakurtzeko soilik da. Geometria partekatuak proiektu-fitxategian gordetzen dira; halakoren bat duen proiektua ezin da bertsio zaharrago batekin ireki.

`list_tips` tresnak Help aholkuak datu gisa itzultzen ditu. Irakurtzeko soilik da eta ez du aldatzen ez dokumentua ez desegite-historia. Lau aholku berak leihoko **Help > Tips** atalean daude, eta hasierako orriak aholku bat erakuts dezake ekintza arrunten azpian. Hasierako orriko aholkua ezkutatuta dago sorkuntza bat, inportazio bat, AI lan bat edo pieza gordinaren aurrekalkulu bat martxan dagoen bitartean. **Don't show again** erabiltzaile bakoitzaren hobespenetan gordetzen da, eta **Help > Tips** erabilgarri geratzen da eta hasierako orriko aholkua berreskura dezake. **Show me** botoiak aholku baten gidako orria irekitzen du.

`finish_setup_guide` tresnak lotura berri bat sortzen du dei bakarrean. Haren aukerako `builtin` edo `path` argumentuak loturari bere makina ematen dio, eta aukerako `post` argumentuak (`list_posts` zerrendako postprozesatzaile integratu baten izena) bere postprozesatzailea ematen dio; `post` ematen ez bada, dokumentuaren postprozesatzailea erabiltzen da. Postprozesatzaile bat ezartzen duen deiak baimena eskatzen du lehenik, postprozesatzailearen edozein aldaketak bezala.

`list_operation_types` tresnak eragiketa mota bakoitzaren parametroak, haien motak eta balio lehenetsiak itzultzen ditu; `list_tool_catalog` eta `list_holder_library` tresnek agente batek gehi ditzakeen erreminta eta erreminta-etxe integratuak itzultzen dituzte. `list_tool_catalog` tresnak iragazki bat onartzen du: `kind` (adibidez `"drill"`), `min_diameter` / `max_diameter` tartea mm-tan, `query` (izeneko testua) eta `compact: true` errenkada laburretarako. Katalogo osoa luzeegia da AI txat-paneleko erantzun-mugarako.

`import_model` tresnak `source` datuarekin erantzuten du, hau da, modeloa estekatuta dagoen fitxategiaren `path` eta `sha256` balioekin, bai lehen inportazioan bai eguneratze batean. SolidCraft `.sc` eta `.solidcraft` fitxategiak onartzen ditu. Eguneratze batek `changes` ere ematen du, modeloaren eragiketak zaharkituta uzten ditu, eta ez du ez sortzen ez postprozesatzen. `set_model_link` AI Chat panelak tokiko modelo bati bidaltzen dion oinarrizko tresna-multzoan dago.

`turn_part` komandoak lotura baten piezak biratzen ditu, Setups orriko biraketa-errenkadek egiten duten bezala. `deg` X, Y eta Z inguruko hiru angelu dira: piezak modelatu ziren posiziotik abiatuta **angelu horietara** biratzen dira, edo, `by: true` erabiliz, orain dauden posiziotik **angelu horien adina** biratzen dira. `pivot` parametroak piezaren puntua WCS jatorrian mantentzen du (`wcs_origin`, lehenetsia), edo piezen muga-kutxaren zentroa bere lekuan mantentzen du (`part_centre`). `setup` parametroak lotura izendatzen du; hura gabe, lotura aktiboa erabiltzen da. Deialdi bat desegiteko urrats bat da. Ukatu egiten da, errorean izena aipatuz, kasu hauetan: lotura ezezaguna, hiru zenbaki ez diren `deg` balioa, beste pivot balio bat, piezarik gabeko lotura eta ezer aldatzen ez duen biraketa.

`add_operation` eta `edit_operation` komandoek `rest.source` onartzen dute `list_operation_types` komandoak zerrendatzen dituen bi hitzetako edozeinekin: `entered_tool` edo `previous_operations`. Rest taldeak ez duen gako bat, hala nola `rest.previous_tool`, oraindik ere ukatu egiten da, eta errorean haren izena aipatzen da.

`Drill` eragiketa batean, `top_z` zulaketa-zikloen R planoa da (abiadura handiko mugimendua gelditzen den eta aitzinapen-mugimendua hasten den lekua, ez zuloaren ahoa). `Drill` berri batek `top_z` balioa lehenespenez modeloaren goialdetik 2 mm gorago jartzen du (edo pieza gordinaren goialdetik 2 mm gorago `add_hole_pattern` komandoan). `top_z` zulo baten goialdean jarrita ere, sortu eta postprozesatu egiten da, `R plane on hole top:` oharrarekin.

`Contour` eragiketa batean, `add_operation` eta `edit_operation` komandoek aukerako `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, lehenetsiak `0.25`, `1`, `0`) eta `finish_feed` (mm/min positiboa) onartzen dituzte. `"finish": {}` pasatzeak sekuentzia gaitzen du bere balio lehenetsiekin, `"finish": null` balioak kendu egiten du, `"finish_feed": null` balioak aitzinapenaren gainidazketa ezabatzen du, akabera-iraganaldiek eta errepikatutako akabera-iraganaldiek `feed` heredatu dezaten, eta bi gakoetako edozein ez emateak haren uneko balioa mantentzen du.

`add_accessory` komandoak `preset` onartzen du baraila bigun baterako, bederatzi neurri estandarretako bat (ikus [Piezaren lotura](@/guide/set-up/workholding.md)). `add_accessory` eta `set_accessory` komandoek `bolt_centres`, `screw` eta `material` onartzen dituzte baraila bigun baterako; `null` balioak torlojuen zentroak edo torlojua ezabatzen ditu. Aurrezarpen ezezagun bat, beste osagarri mota batean emandako `preset` eta material ezezagun bat ukatu egiten dira, eta errorean haien izena aipatzen da.

### Tresnen erreferentzia eta tokiko modeloaren prompt-a

`camcraft-cli mcp reference` komandoak tresna guztien Markdown taula bat inprimatzen du, haien argumentuekin eta deskribapen osoarekin. `tools/list` komandoaren taula bera irakurtzen du, eta, beraz, ez da inoiz zaharkituta geratzen. `camcraft-cli mcp prompt` komandoak tokiko modelo baterako prompt trinko bat inprimatzen du (adibidez, Ollama, LM Studio edo `llama-server` bidez): lan-arauak eta, ondoren, lerro bat tresna bakoitzeko. AI Chat panelaren Local Prompt-JSON aurrezarpenak arau berak bidaltzen ditu.

### Lerrokatzea eta jatorriak

`align_part_cylinder` komandoak zilindro-horma baten `pick` hartzen du `list_features` komandotik. Aukeratu `target: "x"`, `"y"` edo `"z"` (lehenetsia Z). Aukerako `flip` parametroak ardatza alderantzikatzen du; `angle_deg` parametroak lerrokatutako pieza haren inguruan biratzen du. Honek piezaren lerrokatzea aldatzen du, ez WCS.

`place_setup_origin` komandoak WCS biraketa mantentzen du. Ezarri `source` parametroa `model_box` edo `stock_box` baliora, `point: "corner"` edo `"centre"` erabiliz. Erabili `source: "vertex"` erpin baten `pick` batekin, elementu baten gainean kokatzeko. Bi tresnek izendatutako `setup` bat onartzen dute; ematen ez bada, lotura aktiboa erabiltzen da. Aldaketa bakoitza desegiteko urrats bat da.

### Postprozesatzailearen aukerak

`get_post_options {}` komandoak dokumentuaren aukerak irakurtzen ditu. Eman `setup` izendatutako lotura baten ebatzitako aukerak eta `follows_document` egoera irakurtzeko. `set_post_options` komandoak helburu esplizitu bera erabiltzen du: `setup` eman ezean, dokumentua aldatzen du, beste lotura bat aktibo egon arren. Eman gabeko eremuek beren uneko balioak mantentzen dituzte.

Adibidez, `set_post_options {"setup":"Finish","per_op":true}` komandoak Finish loturari bere aukerak ematen dizkio. `set_post_options {"setup":"Finish","follow":true}` komandoak dokumentuari jarraitzera itzultzen du. Ez konbinatu `follow: true` aukera-eremuekin. Aukeren artean daude `skip_stops`, `per_op`, `threading` (`g32` edo `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` eta `explain`. Onartutako balioak ikusteko, irakurri `tools/list`.

`detect_holes` komandoak sortzen ez dituen zuloak bere `skipped` eremuan jakinarazten ditu: irakurri eremu hori zulo bakoitza eragiketa bihurtu dela suposatu aurretik. Ukatutako Bore bat ez da isilean Drill batekin ordezkatzen. `model` erabiliz, zulo bakoitzak `floor` bat du: `through`, `confirmed` edo `unresolved` (materialik gabeko lekura ematen duen irteera bat, ez hondo bat).

### Kanpoko NC simulazioa

`simulate_gcode` tokiko stdio bidezko headless MCPan dago erabilgarri. Eman zerbitzariaren laneko direktorioaren azpian dagoen tokiko UTF-8 fitxategi arrunt fidagarri bat. Fitxategi-bidearen egiaztapena sarrera fidagarrietarako hitzarmen bat da. Direktorio-sarrera bat alda daiteke egiaztapenaren eta irekieraren artean. Fitxategien muga 16 MiB da, eta analizatzailearen aurrekontua 100,000 (ehun mila) mugimendu. Ziklo finkoak exekutatu aurretik zenbatzen dira, haien hedapen estimatuaren arabera. Pasatu `path` eta benetako `initial_position_mm`, `[X, Y, Z]` gisa, lehen mugimenduaren laneko koordenatu-sisteman. Erabili `tool_map` programako erreminta-zenbaki bat dokumentuko erreminta batekin lotzeko, adibidez `{"7":"EM-0400-2FL"}`. Gainerako T zenbakiek dokumentuko erreminta-zenbakiak erabiltzen dituzte. Eman `setup` izendatutako lotura bat hautatzeko, edo ez eman lotura aktiboa erabiltzeko. `dialect` parametroaren balio lehenetsia `rs274` da. Ikus `tools/list` onartzen diren fresaketako ISO G kodearen dialektoak ezagutzeko. PICOMAX Klartext tresna honen esparrutik kanpo dago.

Erantzunak sekzio- eta mugimendu-kopuruak, lagindutako pieza gordina eta, loturak helburu bat duenean, desbideratzea biltzen ditu. Aurkikuntzek iturburuko lerro-zenbakiak dituzte, eskuragarri daudenean. Programa osoari dagozkion arazoek eta oharrek iturburuko lerrorik ez duten edo egin ezin izan diren egiaztapenak deskribatzen dituzte. Pieza-euskarriak beren sare itxien arabera ebaluatzen dira, `verify` komandoan bezala; beraz, erreminta bat tornuzil baten tartetik igaro daiteke. Sare itxirik gabeko pieza-euskarri bat bere muga-kutxaren arabera ebaluatzen da. Txostenak ez ditu ukitzen ez dokumentua ez haren sortutako eragiketak.

### Postprozesatzaileen scriptak

`list_posts {}` komandoak barneko postprozesatzaileak eta erabiltzailearen `.cps` fitxategiak zerrendatzen ditu. Errenkada bakoitzak onartzen diren makina motak, programaren unitateak, fitxategi-luzapena eta deklaratutako aukerak ematen ditu. `select_post {"post":"Haas"}` komandoak dokumentuaren postprozesatzailea hautatzen du, desegiteko urrats bakarrean. Eman `.cps` fitxategi baten bidea script pertsonalizatu baterako, edo `null` lehenetsirako.

`preview_post` komandoak script bat exekutatzen du eta CNC programaren testua itzultzen du, fitxategirik idatzi gabe. Eman `source` edo `path`, eta `sample` bat (`Facing`, `Contour`, `Pocket`, `Drilling`). Ez eman `sample` dokumentuaren eragiketak eta haietan muntatutako makinak erabiltzeko. Eman `machine` lagin baterako soilik. Script-errore batek `ok: false` eta errorearen lerroa itzultzen ditu, batetik hasita zenbatuta. `findings` eremuak abisuak ematen ditu, `verify` tresnaren aurkikuntzen forma berean.

CNC programaren ateak edo abisu batek `post` edo `preview_post` errefusatzen duenean, erantzunak bere testua mantentzen du eta eduki egituratua gehitzen du: `reason` (testu bera) eta `findings`, `verify` tresnaren aurkikuntzen forma berean. Idatzi den `post` batek bere abisuak `findings` eremuan zerrendatzen ditu.

`save_post_script {"file":"my-post","source":"..."}` komandoak `CAMCRAFT_POSTS` kokalekuan gordetzen du, edo erabiltzailearen datu-karpetako `camcraft/posts` kokalekuan. Eman fitxategi-izen soil bat. Erabili `"overwrite": true` lehendik dagoen fitxategi bat ordezkatzeko. Zuzeneko aplikazioak galdetu egiten du postprozesatzaile bat gorde edo hautatu aurretik. Gordetzea gaitzeko, abiarazi headless zerbitzaria (`camcraft-cli mcp`) `--allow-post-save` aukerarekin.

`get_readback {}` komandoak dokumentuan muntatutako postprozesatzailea exekutatzen du, fitxategirik idatzi gabe. Barneko Heidenhain Klartext postprozesatzailearekin sortutako programa bat egiazta dezake, programaren koordenatu-sistema egiaztapen honek onartzen dituenetako bat bada. Aholku-txostenak `verdict`, `blocks_post`, `findings` eta txostenean sartu ez diren aurkikuntzen kopurua (`more`) ematen ditu. Aurkikuntza bakoitzak arau bat, larritasuna, programaren lerroa edo `null`, eta mezu bat ematen ditu. Onartzen ez den irteera baterako, epaia `not-checked` da eta txostenak arrazoia ematen du. Postprozesatzaileak programa ukatzen badu, tresnak ukapen hori itzultzen du. `post` erantzunak idatzi duen programari buruzko `readback` txosten bat dakar, baita postprozesatzailearen gainidazketa bat erabiltzen denean ere.

<a id="agie-nominal-inspection"></a>

### Agie ikuskapen nominala

Muntatu Classic 2S txantiloia lotura aktiboan. Kokatu DXF bat 10 mm-ko erreferentzia-kutxa baten goialdean, eta ezarri laneko Z jatorria haren goialdean. Erabili `list_features` kate itxia identifikatzeko. Pasatu `create_agie_inspection` komandoari katearen ID-a, planoaren izena, eragiketaren izena, 0.25 mm-ko hari-erreminta eta 3 mm-ko zuloaren zentroa. Hasierako koordenatuak mundu-koordenatuetako XY dira, milimetrotan. Eragiketak ez du mekanizazio-baldintzarik, eta gorde eta berriro ireki daiteke.

Deitu `export_agie_inspection` gordetako eragiketaren izenarekin eta direktorio berri batekin. Direktorio-izenaren azken zatiak DOS fitxategi-izenaren oina ematen du, letra larriz. CLI baliokidea `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>` da. Mahaigaineko sortze-formularioa **Setup → Post → Agie nominal inspection** atalean dago. Hautatu gordetako eragiketa **Export Agie inspection setup** erabiltzeko.

Inportatu ISO geometria, eta script-a inportatzean mantendu haren SBR fitxategia SBL fitxategiaren ondoan. Sortu pieza berri bat eta egiaztatu lan-urratsen kopurua zero dela. Kontrolagailuaren formatu natiboko piezak zero luzera eta zabalera ditu, pieza gordin fisikoaren XY ezezaguna delako. Ingeradak proiektuaren pieza-zeroa erabiltzen du. Pieza gordin fisikoaren Z eta adierazitako makina-mugarik gabeko ibiltartea egiaztatu gabe daude oraindik. Lanak kontrolagailuaren sarrera- edo irteera-mugimendu perpendikular lehenetsia hautatzen du. Piezaren lotura, benetako sarrera- eta irteera-ibilbideak eta benetan aplikatzen diren elektrohigadura-ezarpenak egiaztatu gabe daude oraindik.

Lineaz kanpoko Classic 2S makinan, lanaren egiaztapen formalak teknologia definitu gabe dagoela jakinarazten du (`Technologie: te definiëren`). Pieza osoa egiaztatzean, haren kotak txikiegiak direla ere jakinarazten du (`Dimensions X, Y, Z: Waarde te laag`), ikuskapen-piezak zero erregistratzen duelako bere luzera eta zabalera ezezagunetarako.

### Simulazio-lana

`export_sim_job` komandoak lotura baten simulazio-lana `directory` berri edo huts batean idazten du; `setup` beharrezkoa da proiektuak lotura bat baino gehiago duenean. [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job) komandoaren esportazio bera da, eta han fitxategiak eta ukapenak zerrendatzen dira. Ez du dokumenturik aldatzen.

### Erreminta-liburutegiak eta makinen erreminta-taulak

`import_tool_library` eta `export_tool_library` komandoek jatorrizko `.camtools` fitxategiak onartzen dituzte, baita Tormach PathPilot `.csv` erreminta-taulak eta Hurco WinMax `.TCM` liburutegiak ere. Pasatu aukerako `format` (`"auto"`, `"camtools"`, `"pathpilot"` edo `"hurco"`) eta `units` (`"mm"` edo `"inch"`; kontrolagailuen tauletarako, lehenespenez dokumentuaren unitateak). Hurco-ren `.TCM` esportazio batek errefusatu egiten du erreminta-etxeak galga-luzerarik adierazten ez duen erreminta (marraztutako profil bat, inportatutako gorputz bat, osagai-pila bat): esportatu halako erreminta `.camtools` formatura. Eremuen arteko egokitzapena eta errefusak ezagutzeko, ikus [Erremintak eta erreminta-liburutegiak](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Erreminta-osagaiak eta muntaketak

Plakatxo trukagarriko erreminta bat osagaietatik eraiki daiteke: erreminta-etxe edo egokitzaile bat, plakatxoen alojamenduak dituen fresa-gorputz bat eta plakatxo bat. `list_tool_components` tresnak barneko osagaiak, zure osagai-liburutegia eta dokumentuko osagaiak zerrendatzen ditu. `compatible_with` erabiliz, emandako osagai batera egokitzen diren osagaiak soilik uzten ditu, adibidez plakatxo bat onartzen duten fresa-gorputzak. `set_tool_assembly` tresnak dokumentuko osagaiak erreminta batean pilatzen ditu, eta erremintaren diametroa, izkinako erradioa eta erreminta-etxearen gorputza pilaketa horretatik ondorioztatzen dira. `get_tool_assembly` tresnak pilaketa irakurtzen du. `upsert_tool_component` tresnak partekatutako osagai bat editatzen du, eta harekin eraikitako erreminta guztiak desegite-urrats berean aldatzen dira. `set_tool_component_mesh` tresnak STEP, STL edo OBJ fitxategi batetik ematen dio osagai bati bere gorputza, muntaketa-erreferentziaren bidez kokatuta, ardatz nagusi bat edo tornu-gorputz bat kokatzen den bezala. `edit_user_holder` tresnak erreminta-etxe bat bere formaren arabera editatzen du (konikotasuna, erreminta estutzeko sistema, erreminta sartzeko zuloa, erreferentzia-lerrotik erreminta-etxearen muturrerainoko luzera, muturra eta diametro handiena), erreminta-etxearen formularioak egiten duen bezala, desegite-urrats bakarrean. `sync_tool_component` tresnak osagai baten liburutegiko kopia dokumentura ekartzen du. `save_library_component` eta `delete_library_component` tresnek zure osagai-liburutegiaren fitxategia aldatzen dute. Fitxategi-edizioak dira eta ezin dira desegin. Barneko osagaiak irakurtzeko soilik dira.

### Atzeko planoko sorkuntza eta bertan behera uztea

**Headless** moduan (`camcraft-cli mcp`), `generate` atzeko planoko langile-hari batean exekutatzen da (eragiketa bat aldi bakoitzean, programaren ordenan, izenik gabeko `generate {}` deian, dagoeneko eguneratuta dauden edo beren txanda baino lehen kendu diren eragiketak saltatuz). Konektatutako modua (`--connect`) sinkronoa da oraindik.

Ukatutako eragiketa batek ez du izenik gabeko `generate` gelditzen: ondorengo eragiketa guztiak sortzen dira hala ere, eta sorkuntza bakoitza desegin daitekeen benetako urrats bat da, aplikazioan bezala. Ondoren, deiak errore batekin erantzuten du: ukatutako eragiketa bakoitza izendatzen du, lerro bana programaren ordenan, eta azken lerro batean `generated: A, B` idazten du, sortu dituen eragiketekin. Izendun `generate` deiak izendatzen dituen eragiketak birsortzen ditu, haien egoera edozein dela ere. Script bateko `cam.generate()` deiak berdin funtzionatzen du. Eragiketa guztiak berreraikitzeko, eguneratuta egon ala ez, ikus [Birsortu dena](@/guide/automate/mcp-regenerate-all.md).

Headless moduko `generate` langile bat exekutatzen ari den bitartean:

- Beste deiek berehala erantzuten dute saioaren harian; beraz, JSON-RPC erantzunak eskaeren ordenatik kanpo irits daitezke (`id` bidez parekatzen dira).
- `get_job` tresnak uneko dokumentua berehala irakurtzen du, eta eragiketaren uneko egoera (`"never"` edo `"stale"`) ematen du, langileak amaitu eta ibilbidea dokumentuan jarri arte (`"ok"`).
- `save_project` tresnak berehala erantzuten du, eta dokumentua une horretan dagoen bezala idazten du, oraindik jarri gabeko erremintaren ibilbiderik gabe (irakurtzeko soilik diren fitxategien eta zaharkitutako fitxategien ohiko `overwrite` arauak indarrean daude oraindik).
- Bigarren `generate` bat ukatu egiten da langile bat aktibo dagoen bitartean, baita bertan behera utzitako langile bat oraindik gelditzen ari den bitartean ere (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` eta `new_document` ukatu egiten dira langile bat exekutatzen ari den bitartean (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Helburuko eragiketa editatzea edo desegitea onartzen da haren langilea exekutatzen ari den bitartean, baina langileak amaitzen duenean, CamCraft-ek egiaztatzen du eragiketa eta cacheko ibilbidea bat datozela oraindik prestatu zenarekin; aldatu badira, emaitza baztertu egiten da eta `generate` deiak errore batekin erantzuten du (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Helburuko eragiketa ezabatzeak haren langilea exekutatzen ari den bitartean (`delete_operation`, haren gehitzearen `undo` bat, edo izena aldatzea) sorkuntza gelditzen du. Eragiketa kendu duen deiak erantzuten du lehenik. Ondoren, `generate` deiak berehala erantzuten du errore batekin (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), eta `not generated: A, B` lerro bat ematen du ilaran zain zeuden eta egin gabe uzten dituen eragiketekin. Langilea behean azaltzen den bezala uzten da bertan behera, eta bere lekua libre uzten du hurrengo bertan behera uzteko puntura iristen denean.
- JSON-RPC `notifications/cancelled` jakinarazpena `{ "requestId": <id> }` edukiarekin bidaltzeak dagokion headless `generate` deia bertan behera uzten du: ilaran geratzen diren eragiketak garbitu egiten dira, ez da erantzunik bidaltzen ez jakinarazpenerako ez bertan behera utzitako eskaeraren id-rako, eta bidean den edozein emaitza baztertu egiten da dokumentua eta desegite-historia ukitu gabe. Bertan behera uztea onartzen duten sorgailuek lankidetzan egiaztatzen dute hori, goiz gelditzeko eta langilearen lekua libre uzteko: 3D Pocket eragiketaren mailaz mailako segidak eta ur-lerroko eraztunek Z maila bakoitzean, sigi-saga familiak (Parallel, Scallop, Blend eta Swarf) bere hurrengo lerroan, Morph loft-ak bere hurrengo mailan, Pencil eta Corner iraganaldiek beren hurrengo ertzean edo tartean, egiaztatzailearen kirtenaren eta erreminta-etxearen egiaztapenak ebaketa-altuera bakoitzean, eta sorkuntza-lan baten hasierako mugan eta hondar-mekanizazioaren ondorengo mugan. Bertan behera utzitako sorgailu batek ez du erremintaren ibilbiderik itzultzen. Beste iraganaldiek uneko urratsa amaitzen dute lekua libre utzi aurretik; beraz, bigarren `generate` bat ukatu egin daiteke denbora batez. Sarrera estandarrean EOF iristen denean, zerbitzaria irten aurretik zain geratzen da bertan behera utzi ez den langile aktiboak amaitu eta bere erantzuna idatzi arte.

### Piezak xaflan antolatzea

`nest_sheet` tresnak 2D piezak xafla angeluzuzenetan kokatzen ditu, eta antolaketa egoerarik gabeko proposamen gisa itzultzen du: xafla bakoitzeko kokapenak, kopuruak eta aprobetxamendua, eta kokatu gabeko piezak ebazlearen arrazoiarekin. Kokapen bakoitzak `tx`, `ty`, `angle_deg` eta `mirrored` adierazten ditu. Aplikatu ordena honetan: egin X ardatzeko ispilatzea (`x` balioa `-x` bihurtuz) `mirrored` ezarrita dagoenean, ondoren biratu erlojuaren orratzen aurkako noranzkoan piezaren koordenatuen jatorriaren inguruan `angle_deg` angelua, eta gero mugitu `tx` eta `ty` balioen arabera. 90 edo 270 gradutan dagoen pieza ispilatu baterako, beste ordena batek beste posizio bat ematen du.

## Saio-adibidea

Dei bakoitza `tools/call` bat da; beheko erantzunak laburtuta daude.

1. `import_model { "path": "bracket.step" }` - modeloa dokumentura gehitzen da.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - lotura aktiboaren pieza gordina. Kutxa edo zilindro batek loturaren kutxa- edo zilindro-formako pieza gordinaren lekua mantentzen du (adibidez `fit_stock` ondoren); eman `origin` ([x, y, z], mm) hura kokatzeko. Oraindik pieza gordinik ez duen edo modelo batetik hartutako pieza gordina duen lotura bat jatorrian hasten da. Modelo batetik hartutako pieza gordina bere modeloaren gainean dago, eta `origin` ukatzen du.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - erreminta dokumentuan sartzen da.
4. `list_operation_types {}`, ondoren `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - motaren balio lehenetsiekin hasieratutako eragiketa bat. Haren erremintaren ibilbidea oraindik ez da sortu.
5. `generate {}` - erremintaren ibilbideak eguneratuta ez dauden eragiketa guztietarako.
6. `verify {}` - aurkikuntzak eragiketaka eta programa mailako postprozesatze-atea; `"ok"` egiazkoa da postprozesatutako fitxategi bat idatziko litzatekeenean soilik.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - idatzitako fitxategien izenak, edo ukatzeko arrazoiak.
8. `undo {}` - azken aldaketa desegiten du, emaitza nahi zenuena ez bada.

## AI Chat panela

Leihoak panel ainguragarri bat du, aplikaziotik irten gabe AI modelo batekin hitz egiteko. Ireki **View > Panels > AI Chat** bidez; Properties panelaren ondoan irekitzen da. Kanpoko agente batek erabiltzen dituen MCP tresna berberak deitzen ditu; beraz, edizio bakoitza desegin daitekeen komando bat da, egiaztapen berberekin.

Panelak eskaintzen duena:

- **Provider** eta **Model**. Hornitzaileak hauek dira: Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON eta Local Q&A (Read-Only). **Choose model** aukerak hornitzailearen modeloak zerrendatzen ditu. Haren azpiko lerroek adierazten dute hornitzailea non exekutatzen den eta modeloak zer egin dezakeen.
- **Offline only** aukerak hodeiko edozein aurrezarpen ukatzen du, ezer bidali aurretik.
- **Attach selection** aukerak zure uneko hautapena bidaltzen du prompt-arekin batera. Desaktibatuta dago, zuk markatu arte. **Attach screenshot** desgaituta dago: panelak dio bista-leihoaren pantaila-argazkia ateratzea ez dagoela erabilgarri.
- **Prompt** koadro bat, **Send** eta **Cancel** botoiekin. Modeloak deitzen duen tresna bakoitza txartel gisa agertzen da, bere egoerarekin.
- Tresnak dituen modelo batek gehienak zuzenean exekutatzen ditu, baina lehenik baimena eskatzen du tresna honako hauetakoa denean: postprozesatzen duena, zerbait ezabatzen duena (`delete_` tresna bakoitza), dokumentua ordezkatzen duena, fitxategi bat irakurtzen edo idazten duena (`path` edo `output` duen edozein dei), edo makina, postprozesatzailea, mahai birakari okergarria (trunnion), xafla-lana, pieza ardatz nagusian modua edo piezaren loturaren balorazioa aldatzen duena. Adibideak: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** eta **load_machine**. Tresnarik gabeko modelo lokal batek, eta **Local Prompt-JSON** aukerak, baimena eskatzen dute dokumentua aldatzen duen tresna bakoitzaren aurretik. **Local Q&A (Read-Only)** aukerak ez du tresnarik exekutatzen, eta ohar-banda bat erakusten du. Baimen-eskaerak **Confirmation required** erakusten du, tresna eta haren argumentuak, **Allow** eta **Deny** botoiekin. Deny botoiak modeloari esaten dio erabiltzaileak ukatu egin duela.
- **Undo Turn** botoiak txateko txanda baten aldaketa guztiak leheneratzen ditu klik bakarrean. Desgaituta dago, eta ukatu egiten du, geroago eskuz edizio bat egin duzunean.

Mahaigaineko aplikazio natiboaren panela hodeiko hornitzaileekin eta Ollama lokalarekin konektatzen da. Gakoak lehenik ingurune-aldagaietatik hartzen dira, edo sistema eragilearen gako-biltegitik paneleko **Set API key...** bidez. Paneleko aurrezarpen lokal guztiek Ollama erabiltzen dute, eta panelak ez du endpoint-erako eremurik. Ikus [Erabili AI CamCraft-ekin](@/guide/automate/ai.md) hornitzailearen konfiguraziorako, kanpoko bezeroetarako, uneko mugetarako eta CAM zereginen lau adibide landutarako.

## Desegin eta berregin

Aldaketak egiten dituen tresna bakoitza desegite-urrats bat da, eta `undo` / `redo` tresnek Ctrl+Z / Ctrl+Y teklek erabiltzen duten historia bera zeharkatzen dute. Konektatutako moduan, irekitako leihoaren historia da hori; beraz, agente baten urrats bat eskuz desegin dezakezu, eta agenteak zureak desegin ditzake.

## Ukatzeak

Eskatu zaiona egin ezin duen tresna batek errore batekin erantzuten du, tresna eta arrazoia izendatuz, adibidez `edit_operation: ...`, eta dokumentua ez da aldatzen. Tresnak ezagutzen ez duen argumentu bat ukatu egiten da, ez ikusiarena egin beharrean; beraz, idazketa-akats bat ez da inoiz "done" (eginda) gisa ulertzen. Leihoak ematen dituen arrazoi berberak aplikatzen dira: ikus [Ukatze bat irakurtzea](@/guide/reference/refusals.md). Ustekabeko barne-akats bat atzeman eta ukatze gisa jakinarazten da; ez du saioa amaitzen.

Azkena ireki edo gordetako fitxategiaren gainean `save_project` egitea ukatu egiten da, diskoko fitxategi hori aldatu bada saioak ireki edo gorde zuenetik. Adibidez, bigarren CamCraft leiho batek, `git pull` batek edo partekatutako karpeta bateko lankide batek idatzi du. Erroreak fitxategia izendatzen du. Gorde beste bide-izen batean, edo deitu tresna berriro `overwrite: true` erabiliz fitxategia ordezkatzeko. Leihoan, Save komandoak galdera bat erakusten du kasu berean.

Editatze batzuk ongi burutzen dira, errefusatu beharrean goi-mailako `warning` eremu batekin. **2D Pocket** baten kasuan, `add_operation`, `edit_operation`, `set_tool` eta `set_operation_area` komandoek `"warning"` dakarte, erremintak ez duenean posiziorik `generate` komandoak ebakiko duen eremu zehatzaren barruan (erremintaren erradioa eta `stock_to_leave` kendu ondoren), eta ohartarazten dute `generate` komandoak eremu hori errefusatuko duela, erreminta baino estuagoa delako. Aldiz, **Slot** eragiketa batean `width`, `stock_to_leave` edo `floor_radius` aldatu eta erreminta `width - 2 * stock_to_leave` baino zabalago uzten duen `edit_operation` bat zuzenean errefusatzen da, eta dokumentua aldatu gabe geratzen da.

## Segurtasuna

Agente batek zuk dituzun arau berak bete behar ditu. `verify` komandoak postprozesua zerk blokeatuko lukeen jakinarazten du, eta `post` komandoak errefusatu egiten du, arrazoiak emanez, eragiketa bat zaharkituta dagoenean, eragiketa baten egiaztapenek zerbait arriskutsua aurkitu dutenean, simulazioak erremintak piezan nahi gabe egindako ebaketa bat aurkitzen duenean, edo makinaren muga bat gainditzen denean. Agente batek ezin ditu inola ere egiaztapen horiek saltatu. Postprozesatutako programa bat ohiko moduan probatu behar da, hala ere: berrikusi G kodearen ikustailean, eta probatu makinan (airean egindako ebaketa-proba, blokez bloke, aitzinapen-override murriztuta) materiala ebaki aurretik. Ikus [Postprozesatzea](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Lehen egiaztapena

Egiaztatu lehenik bezeroan CamCraft zerbitzariaren egoera eta tresnen zerrenda. Tresnak zerrendatzeko (`tools/list`) ez da behar ereduari eskaerarik egitea, ezta hornitzaileari ordainpeko deirik egitea ere. Agenteari eskaera-testu bat (prompt) bidaltzen badiozu, haren hornitzaileak elkarrizketa hori fakturatu dezake:

> Erabili CamCraft zerbitzaria soilik. Zerrendatu haren tresnak, eta gero deitu `list_operation_types` tresnari `{}` argumentuarekin. Eman erabilgarri dauden eragiketa-moten berri. Ez inportatu, editatu, sortu, gorde edo postprozesatu ezer.

Arrakasta lortu da tresnen zerrenda hutsik ez badago eta emaitzak eragiketa motak, parametroak eta balio lehenetsiak badakartza, ez bakarrik ereduak konektatu dela esaten badu. Lotutako moduan, deitu `get_job` komandoari ere, eta konparatu haren lotura irekitako leihoarekin. Irakurtzeko soilik da. Leihorik gabeko moduan (headless), normala da lan independente huts bat izatea. Bi egiaztapenetako batek ere ez du frogatzen mekanizazio-programa bat segurua denik. Huts egiten badu, irakurri [Konexioaren diagnostikoa](#connection-diagnostics) edozein editatze eskatu aurretik.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
