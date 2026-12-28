+++
title = "AI-agenten (MCP)"
description = "Laat een AI-agent CamCraft bedienen: instellen, uitvoeringsmodi, MCP-tools, ongedaan maken en veiligheid."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

CamCraft bevat een [Model Context Protocol](https://modelcontextprotocol.io)-server (MCP). Een AI-agent die ermee is verbonden, kan een job op dezelfde manier opbouwen als u dat in het venster zou doen: een model importeren, het materiaal instellen, gereedschappen en bewerkingen toevoegen, gereedschapsbanen genereren, deze verifiëren, het NC-programma postprocessen en ongedaan maken wat de agent heeft gedaan. Elke wijziging die een agent aanbrengt, voert dezelfde ongedaan te maken opdracht uit die het venster gebruikt, zodat de controles en de geschiedenis voor ongedaan maken zich identiek gedragen.

## De server starten

De server is een onderdeel van het opdrachtregelgereedschap:

```
camcraft-cli mcp
```

De server communiceert met JSON-RPC 2.0 via standaardinvoer en standaarduitvoer, één bericht per regel (het stdio-transport van MCP), zodat er nooit iets anders op stdout wordt afgedrukt. Normaal start u de server niet met de hand: een MCP-client start hem als onderliggend proces en communiceert ermee.

### Uitvoeringsmodi

| Modus | Starten | Wat de agent bedient |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Eén document dat de server in het geheugen houdt. Geen venster. |
| **Gekoppeld aan de geopende app** | Start de app met `camcraft-ui --mcp-port <port>` (of stel `CAMCRAFT_MCP_PORT` in), waarna de client `camcraft-cli mcp --connect 127.0.0.1:<port>` uitvoert | Het document in het geopende venster, live: u ziet de agent werken, en de stappen ervan komen in de geschiedenis voor ongedaan maken van het venster terecht. |

De gekoppelde modus staat uit, tenzij u erom vraagt. De app luistert alleen op het loopbackadres (127.0.0.1), bedient één client tegelijk en verbreekt standaard de verbinding met een client die 300 seconden lang geen volledige regel verzendt. Een actieve `--mcp-port`-sessie maakt na 30 minuten ook plaats (of na `--mcp-idle-timeout` wanneer dat langer is) als een andere client wacht om verbinding te maken. Een client in de wachtrij die vóór een nette afsluiting een bericht heeft verzonden, telt nog steeds als wachtend, omdat TCP een nette afsluiting niet kan onderscheiden van een half-close van de schrijfzijde die op een antwoord wacht. Poort `0` kiest een vrije poort.

Stel `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` in voor een langere inactiviteitsperiode. `CAMCRAFT_MCP_IDLE_TIMEOUT` geeft dezelfde waarde op; de optie heeft voorrang. Gebruik niet-negatieve gehele seconden die in een 64-bits geheel getal zonder teken passen. `0` schakelt het verlopen bij inactiviteit uit, ook na authenticatie op de UI-verbinding, en schakelt het afstaan van de sessie na 30 minuten uit. Bij een lege omgevingsvariabele wordt de standaardwaarde gebruikt. Een ongeldige waarde stopt het opstarten met een foutmelding die het probleem benoemt. De UI-verbinding vereist nog steeds een geldige hello binnen vijf seconden. De regellimieten, het gebruik door slechts één client en het afsluiten blijven ongewijzigd. Stel deze optie in op de app, niet op de stdio-bridge. De bridge maakt niet automatisch opnieuw verbinding wanneer de app een verbinding sluit.

<a id="setting-up-an-mcp-client"></a>

### Een MCP-client instellen

Gebruik een **lokale stdio**-server in uw client. De client start `camcraft-cli`; voer het TCP-adres van de app niet in als HTTP- of SSE-URL. De gekoppelde modus gebruikt de CLI nog steeds als stdio-bridge.

Deze instructies zijn gecontroleerd aan de hand van de broncode van CamCraft na v0.26.0 en de gelinkte clientdocumentatie. De menu's van clients kunnen veranderen.

#### Het geïnstalleerde uitvoerbare bestand zoeken

Gebruik het volledige pad, niet een kale opdracht die afhangt van de PATH van de client. Houd de installatie compleet, inclusief de assets.

| Besturingssysteem en installatie | Pad van de CLI | Pad van de app voor de gekoppelde modus |
|---|---|---|
| macOS, app verplaatst naar `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows-installatieprogramma, standaardmap per gebruiker | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Portable zip voor Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB of RPM | `/usr/lib/camcraft/camcraft-cli` (ook als wrapper beschikbaar via `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (ook als wrapper beschikbaar via `/usr/bin/camcraft`) |
| Linux-tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Op macOS verandert het voorvoegsel als de app op een andere locatie staat. Het Windows-installatieprogramma installeert standaard per gebruiker. In de modus **all users** wordt in plaats daarvan `%ProgramFiles%\camcraft` voorgesteld. Beide mappen kunnen worden gewijzigd. Gebruik de werkelijke map uit het doel van de snelkoppeling. Vervang `%LOCALAPPDATA%` of `%ProgramFiles%` door het volledige pad voordat u het in een clientvermelding zet; deze afkortingen in de tabel zijn geen overdraagbare clientvariabelen. Een portable archief kan overal worden uitgepakt. Gebruik voor AppImage, Flatpak of Snap het startmechanisme van dat pakket; ga er niet van uit dat het interne uitvoerbare bestand hetzelfde pad heeft als in de tarball.

De Windows- en Linux-mappen moeten `assets/posts` en `assets/machines` naast het uitvoerbare bestand hebben. De macOS-bundel bewaart ze onder `Contents/Resources/assets`. Symbolische koppelingen naar het geïnstalleerde uitvoerbare bestand worden sinds v0.25.0 ondersteund. Een **kopie** van uitsluitend het binaire bestand is geen installatie: die kan de assets niet vinden. Verplaats het bestand niet uit zijn map.

De voorbeelden hieronder gebruiken het macOS-pad. Vervang het vóór gebruik door uw installatiepad. Escape in JSON de backslashes van Windows, bijvoorbeeld `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. In TOML hoeven de backslashes in een letterlijke tekenreeks zoals `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` niet te worden verdubbeld. Zet geen shell-aanhalingstekens binnen een opdrachtwaarde in JSON of TOML.

#### Kies headless of gekoppeld

| Client | Configuratie voor headless | Configuratie voor gekoppeld |
|---|---|---|
| Claude Code | `claude mcp add` met als laatste argument `mcp`, zoals hieronder getoond | Dezelfde opdracht met `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Dezelfde vermelding met `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Dezelfde tabel met `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Dezelfde vermelding met `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Start voor de **gekoppelde** modus eerst de geïnstalleerde app. In een macOS Terminal:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Zet onder Linux het volledige pad van de geïnstalleerde app op dezelfde manier tussen aanhalingstekens. Gebruik in Windows PowerShell de aanroepoperator en uw werkelijke pad, bijvoorbeeld:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Houd deze app open. Gebruik dezelfde poort in de clientconfiguratie. Koppel andere gekoppelde clients los: de app bedient er één tegelijk. Lees bij poort `0` de gekozen poort in het logbestand van de app en vervang hieronder `7777`. De headless-modus heeft geen app nodig en deelt het document en de geschiedenis voor ongedaan maken van het geopende venster niet. Elk headless-proces beheert zijn eigen document in het geheugen. Sla het project expliciet op als u latere wijzigingen wilt bewaren nadat het proces is afgesloten.

#### Claude Code

Voer **één** van deze opdrachten uit in uw shell. De opties vóór `--` horen bij Claude Code; de opdracht en de argumenten erna horen bij CamCraft. Het bereik ‘user’ slaat de vermelding op in `~/.claude.json`, voor alle projecten.

Headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Gekoppeld:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Gebruik onder Windows dezelfde opdracht met het pad van het Windows-programmabestand tussen aanhalingstekens. Zet geen `&` voor dat pad: Claude Code start het, niet PowerShell. Verwijder om van modus te wisselen de oude vermelding met `claude mcp remove --scope user camcraft` en voeg daarna de andere vorm toe. Start een nieuwe Claude Code-sessie. Gebruik `claude mcp get camcraft` of `/mcp` om de verbindingsstatus en de machtigingen voor MCP-tools te controleren. Zie de [MCP-referentie van Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Open **Settings > Developer > Edit Config**. Voeg de vermelding `camcraft` samen met het bestaande object `mcpServers`; behoud uw andere servers.

| OS | Configuratiebestand |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Headless:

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

Gekoppeld, na het starten van de listener van de app:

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

Sla op, sluit Claude Desktop volledig af en open het daarna opnieuw. Controleer onder **Connectors** of de MCP-tools van CamCraft er staan. CamCraft zelf heeft geen wrapper met Node.js of `npx` nodig. Zie de officiële [handleiding voor het instellen van lokale servers](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Voeg **één** tabel samen met `~/.codex/config.toml` (of met de configuratie onder uw aangepaste `CODEX_HOME`). Declareer dezelfde tabel niet twee keer. Het bestand `.codex/config.toml` van een vertrouwd project kan deze vermelding ook bevatten.

Headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Gekoppeld:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Start een nieuwe Codex-sessie. `codex mcp list` toont de geregistreerde servers; gebruik `/mcp` in de terminalclient om de beschikbare MCP-tools te bekijken. Zie de [MCP-referentie van Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Gebruik `.cursor/mcp.json` in het project, of `~/.cursor/mcp.json` voor alle projecten op deze computer. Voeg de server samen met het bestaande object. Dit zijn lokale instellingen van de editor/CLI, geen configuratie van een gehoste Cloud Agent.

Headless:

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

Gekoppeld:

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

Sla het bestand op. Controleer de server in de MCP-instellingen van Cursor, schakel hem in en verbind hem zo nodig opnieuw. Houd de goedkeuring voor MCP-tools tijdens de eerste controle ingeschakeld. Zie de [MCP-referentie van Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Verbindingsproblemen opsporen

| Symptoom | Controle en actie |
|---|---|
| Programmabestand niet gevonden, `ENOENT`, of het proces start niet | Controleer het volledige pad vanuit de omgeving van de client. Houd spaties binnen één opdrachtstring. Gebruik `camcraft-cli.exe` onder Windows. De PATH van een terminal kan verschillen van de PATH van een desktopclient. |
| `no posts folder found` of `no machines folder found` | Herstel het volledige pakket. Gebruik het geïnstalleerde programmabestand daarvan of een symbolische koppeling, geen gekopieerd binair bestand. Een geslaagde lijst met MCP-tools alleen bewijst niet dat de bestanden van de postprocessors aanwezig zijn. |
| `camcraft-cli: mcp --connect ...` meldt dat de verbinding is geweigerd | Start eerst de app met `--mcp-port 7777`. Gebruik dezelfde poort. Configureer geen HTTP/SSE. |
| Gekoppelde client wacht of verbreekt de verbinding | Koppel de andere client los. Maak opnieuw verbinding na de time-out van vijf minuten inactiviteit. Controleer het logbestand van de app en het MCP-logbestand van de client. |
| Geen MCP-tools na een wijziging van de configuratie | Controleer de JSON/TOML-syntaxis, herstart de client of verbind hem opnieuw, en controleer de serverstatus en de machtigingen ervan. |
| Een MCP-tool weigert een bestandspad | Lees de reden die wordt genoemd. Gebruik een absoluut pad op de computer waarop de server draait. Controleer de toegang en de beperkingen van de MCP-tool. In de live-modus weigeren `open_project` en `new_document` het geopende document te vervangen; gebruik File > Open of File > New in de app. Zwak een weigering niet af om een test te laten slagen. |

## Wat een agent kan doen

De gebruikelijke volgorde is `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Het antwoord van de server op het eerste bericht van de client zegt dat ook, en `get_job` geeft op elk moment het hele document terug. De actuele, gezaghebbende lijst met MCP-tools is wat de aanroep `tools/list` van de client teruggeeft; de groepen hieronder zijn de MCP-tools in de huidige `main`.

| Gebied | Gereedschap |
|---|---|
| Document en geschiedenis | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Help | `list_tips` |
| Modellen, modelgroepen en gedeelde geometrieën | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF- en SVG-profielen | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Graveertekst | `insert_text` |
| Snelle bewerkingen (vormen op basis van afmetingen) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Tekst in outline-lettertype (gesloten vormen) | `insert_outline_text` |
| Opspanningen en nulpuntverschuivingen | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Werkstukhouders en werkstukopspanning | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Gereedschap en gereedschapshouders | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materialen en snijgegevens | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Opspanblad | `export_setup_sheet_pdf` |
| Simulatieopdracht | `export_sim_job` |
| Gereedschapsbody's en -nummers | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Gereedschapscomponenten en -samenstellingen | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Bewerkingen | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Patroonmappen | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Gatenpatronen op basis van getallen (zonder model) | `add_hole_pattern` |
| Plaatnesting (toestandsloze indeling) | `nest_sheet` |
| Eén geselecteerd gat toevoegen aan of verwijderen uit een gatenlijst | `add_picked_hole`, `remove_picked_hole` |
| Het gekantelde vlak (3+2) van een vlakke bewerking op basis van één geselecteerd plat vlak | `set_tilt_from_face` |
| Geometrie selecteren | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Genereren, verifiëren, posten | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Nominale inspectie voor Agie | `create_agie_inspection`, `export_agie_inspection` |
| Import van sondemetingen | `import_probe_results` |

De MCP-tools voor documenttabbladen werken alleen in een gekoppeld live venster. `list_documents` geeft stabiele ID's terug en geeft aan welk tabblad actief is. `activate_document` en `close_document` weigeren terwijl een post wordt uitgevoerd of gestopt. Andere MCP-tools werken op het actieve tabblad; het wisselen van tabblad in de GUI wordt niet aan de agent doorgegeven. Geparkeerd werk wacht tot het bijbehorende tabblad weer actief is.

Een gedeelde geometrie is een selectielijst met een naam die bewerkingen zullen kunnen delen; bewerkingen kunnen er nog niet aan worden gekoppeld. `create_shared_geometry` accepteert `picks` (ID's van `list_features` op stukmodellen of DXF-profielen; exacte herhalingen vervallen) en een optioneel label, en geeft de geometrie een stabiele sleutel `GeometryN`. De MCP-tools om te hernoemen en te verwijderen accepteren de sleutel of het label. Hernoemen behoudt de sleutel en de selecties; verwijderen raakt geen enkel model aan, en ongedaan maken brengt de selecties terug. Elke wijziging is één stap voor ongedaan maken, en een ongeldige selectie, een leeg of al gebruikt label of een onbekende naam wordt geweigerd zonder iets te wijzigen, met een melding die het betreffende item bij naam noemt. `list_shared_geometries` is alleen-lezen. De gedeelde geometrieën worden in het projectbestand opgeslagen; een project dat er een bevat, kan niet door een oudere build worden geopend.

`list_tips` geeft de Help-tips terug als gegevens. Het is alleen-lezen en wijzigt noch het document, noch de geschiedenis voor ongedaan maken. Dezelfde vier tips staan in het venster onder **Help > Tips**, en de startpagina kan één tip onder de normale acties tonen. De tip op de startpagina is verborgen terwijl een generatie, een import, AI-werk of een voorberekening van het ruwe materiaal loopt. **Don't show again** wordt in de voorkeuren per gebruiker bewaard, en **Help > Tips** blijft beschikbaar en kan de tip op de startpagina herstellen. **Show me** opent de pagina van de handleiding die bij een tip hoort.

`finish_setup_guide` maakt in één aanroep een nieuwe opspanning. De optionele `builtin` of `path` geeft de opspanning een eigen machine, en de optionele `post` (de naam van een ingebouwde post uit `list_posts`) geeft haar een eigen postprocessor; als `post` wordt weggelaten, volgt ze de post van het document. Een aanroep die een post instelt, vraagt eerst om bevestiging, net als elke wijziging van de post.

`list_operation_types` geeft de parameters van elk soort bewerking terug, met hun typen en standaardwaarden; `list_tool_catalog` en `list_holder_library` geven het ingebouwde gereedschap en de ingebouwde gereedschapshouders terug die een agent kan toevoegen. `list_tool_catalog` accepteert een filter: `kind` (bijvoorbeeld `"drill"`), een bereik `min_diameter` / `max_diameter` in mm, `query` (tekst in de naam) en `compact: true` voor korte rijen. De hele catalogus is te lang voor de antwoordlimiet van het AI-chatpaneel.

`import_model` antwoordt met `source`, `path` en `sha256` van het bestand waaraan het model is gekoppeld, zowel bij een eerste import als bij een update. Het accepteert SolidCraft-bestanden van het type `.sc` en `.solidcraft`. Een update geeft ook `changes`, maakt de bewerkingen van het model verouderd, en genereert of post niet. `set_model_link` hoort bij de basisset MCP-tools die het AI Chat-paneel naar een lokaal model stuurt.

`turn_part` draait de stukken van een opspanning zoals de draairijen van de pagina Setups dat doen. `deg` bestaat uit drie hoeken om X, Y en Z: de stukken draaien **naar** die hoeken vanaf de stand zoals gemodelleerd, of, met `by: true`, **met** die hoeken vanaf hun huidige stand. `pivot` houdt het punt van het stuk op de oorsprong van het werkstukcoördinatenstelsel (`wcs_origin`, de standaard) of houdt het midden van de omhullende van de stukken op zijn plaats (`part_centre`). `setup` geeft de opspanning op; zonder deze waarde wordt de actieve opspanning gebruikt. Een aanroep is één stap voor ongedaan maken. De aanroep wordt geweigerd bij een onbekende opspanning, een `deg` die niet uit drie getallen bestaat, een ander draaipunt, een opspanning zonder stuk en een draaiing die niets verandert; de melding noemt het betreffende item bij naam.

`add_operation` en `edit_operation` accepteren `rest.source` met elk van de twee woorden die `list_operation_types` vermeldt, `entered_tool` of `previous_operations`. Een sleutel die de rest-groep niet heeft, zoals `rest.previous_tool`, wordt nog steeds geweigerd, met een melding die de sleutel bij naam noemt.

Bij een bewerking `Drill` is `top_z` het R-vlak van de boorcycli (waar de ijlgang stopt en de voedingsbeweging begint, niet de monding van het gat). Bij een nieuwe `Drill` is `top_z` standaard 2 mm boven de bovenkant van het model (of 2 mm boven de bovenkant van het ruwe materiaal bij `add_hole_pattern`). Als u `top_z` op de bovenkant van een gat zet, wordt er nog steeds gegenereerd en gepost, met een opmerking `R plane on hole top:`.

Bij een bewerking `Contour` accepteren `add_operation` en `edit_operation` optioneel `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, standaardwaarden `0.25`, `1`, `0`) en `finish_feed` (positieve mm/min). Het doorgeven van `"finish": {}` schakelt de reeks in met de standaardwaarden, `"finish": null` verwijdert haar, `"finish_feed": null` wist de afwijkende voeding, zodat de nabewerkingsgangen en veergangen `feed` overnemen, en als een van beide sleutels wordt weggelaten, blijft de huidige waarde ervan behouden.

`add_accessory` accepteert `preset` voor een zachte bek, een van de negen standaardmaten (zie [Werkstukopspanning](@/guide/set-up/workholding.md)). `add_accessory` en `set_accessory` accepteren `bolt_centres`, `screw` en `material` voor een zachte bek; `null` wist de boutposities of de schroef. Een onbekende preset, een `preset` bij een ander soort accessoire en een onbekend materiaal worden geweigerd, met een melding die het betreffende item bij naam noemt.

### Toolreferentie en prompt voor een lokaal model

`camcraft-cli mcp reference` drukt een Markdown-tabel af van elke MCP-tool, met de argumenten en de volledige beschrijving. Het leest dezelfde tabel als `tools/list` en is dus nooit verouderd. `camcraft-cli mcp prompt` drukt een compacte prompt af voor een lokaal model (bijvoorbeeld via Ollama, LM Studio of `llama-server`): de werkregels en daarna één regel per MCP-tool. De preset Local Prompt-JSON van het paneel AI Chat stuurt dezelfde regels mee.

### Uitlijning en oorsprongen

`align_part_cylinder` neemt een `pick` van een cilinderwand uit `list_features`. Kies `target: "x"`, `"y"` of `"z"` (standaard Z). Het optionele `flip` keert de as om; `angle_deg` draait het uitgelijnde stuk om die as. Dit wijzigt de uitlijning van het stuk, niet het coördinatenstelsel WCS.

`place_setup_origin` behoudt de rotatie van het coördinatenstelsel WCS. Zet `source` op `model_box` of `stock_box`, met `point: "corner"` of `"centre"`. Gebruik `source: "vertex"` met een `pick` van een hoekpunt om de oorsprong op een kenmerk te plaatsen. Beide MCP-tools accepteren een benoemde `setup`; als u die weglaat, wordt de actieve opspanning gebruikt. Elke wijziging is één stap voor ongedaan maken.

### Postprocessoropties

`get_post_options {}` leest de opties van het document. Geef `setup` op om van een benoemde opspanning de geldende opties en de status `follows_document` te lezen. `set_post_options` gebruikt hetzelfde expliciete doel: zonder `setup` wordt het document gewijzigd, ook wanneer een andere opspanning actief is. Weggelaten velden behouden hun huidige waarde.

Zo geeft `set_post_options {"setup":"Finish","per_op":true}` aan Finish eigen opties. `set_post_options {"setup":"Finish","follow":true}` laat Finish weer het document volgen. Combineer `follow: true` niet met optievelden. Tot de opties behoren `skip_stops`, `per_op`, `threading` (`g32` of `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` en `explain`. Lees `tools/list` voor de geaccepteerde waarden.

`detect_holes` meldt in het veld `skipped` de gaten die het niet aanmaakt: lees dat veld voordat u aanneemt dat elk gat een bewerking is geworden. Een geweigerde Bore-boring wordt niet stilzwijgend vervangen door een Drill-boorbewerking. Met `model` heeft elk gat een `floor`: `through`, `confirmed` of `unresolved` (een uitgang in de vrije lucht, geen bodem).

### Externe NC-simulatie

`simulate_gcode` is beschikbaar via headless MCP over lokale stdio. Geef een vertrouwd, lokaal, gewoon UTF-8-bestand op onder de werkmap van de server. De controle van het bestandspad is een afspraak voor vertrouwde invoer. Een mapvermelding kan veranderen tussen de controle en het openen. Bestanden zijn beperkt tot 16 MiB en een parserbudget van 100,000 (honderdduizend) bewegingen. Elke vaste cyclus telt vóór uitvoering mee volgens de geschatte uitgeschreven omvang. Geef `path` door en de werkelijke `initial_position_mm` als `[X, Y, Z]` in het werkframe van de eerste beweging. Gebruik `tool_map` om een gereedschapsnummer uit het programma te koppelen aan een gereedschap in het document, bijvoorbeeld `{"7":"EM-0400-2FL"}`. Andere T-nummers gebruiken de gereedschapsnummers van het document. Geef `setup` op om een benoemde opspanning te kiezen, of laat het weg om de actieve opspanning te gebruiken. `dialect` is standaard `rs274`. Zie `tools/list` voor de ondersteunde ISO-G-codedialecten voor frezen. PICOMAX Klartext valt buiten het bereik van deze MCP-tool.

Het antwoord bevat het aantal secties en bewegingen, het bemonsterde materiaal en de afwijking wanneer de opspanning een doelmodel heeft. Bevindingen vermelden het regelnummer in de bron wanneer dat beschikbaar is. Problemen die het hele programma betreffen en opmerkingen beschrijven controles die geen bronregel hebben of niet konden worden uitgevoerd. Werkstukhouders worden beoordeeld op hun gesloten rasters, net als in `verify`, zodat een gereedschap door de opening in een bankschroef kan gaan. Een werkstukhouder zonder gesloten raster wordt beoordeeld op zijn omhullende blok. Het rapport laat het document en de gegenereerde bewerkingen ongemoeid.

### Postprocessorscripts

`list_posts {}` geeft een lijst van de ingebouwde postprocessors en de `.cps`-bestanden van de gebruiker. Elke rij vermeldt de ondersteunde machinetypen, de programma-eenheden, de bestandsextensie en de gedeclareerde opties. `select_post {"post":"Haas"}` kiest de postprocessor van het document in één stap voor ongedaan maken. Geef een `.cps`-pad op voor een eigen script of `null` voor de standaard.

`preview_post` voert een script uit en geeft de programmatekst terug zonder een bestand te schrijven. Geef `source` of `path` op, en een `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Laat `sample` weg om de bewerkingen van het document en de daarvoor gemonteerde machines te gebruiken. Geef `machine` alleen op voor een voorbeeld. Een scriptfout geeft `ok: false` terug en de regel van de fout, geteld vanaf één. `findings` geeft de waarschuwingen in de vorm van de bevindingen van `verify`.

Wanneer de programmacontrole of een waarschuwing `post` of `preview_post` weigert, behoudt het antwoord zijn tekst en voegt het gestructureerde inhoud toe: `reason` (dezelfde tekst) en `findings`, in de vorm van de bevindingen van `verify`. Een weggeschreven `post` vermeldt zijn eigen waarschuwingen in `findings`.

`save_post_script {"file":"my-post","source":"..."}` slaat op onder `CAMCRAFT_POSTS`, of onder `camcraft/posts` in de map met gebruikersgegevens. Geef een gewone bestandsnaam op. Gebruik `"overwrite": true` om een bestaand bestand te vervangen. De draaiende app vraagt om bevestiging voordat een postprocessor wordt opgeslagen of gekozen. Start de headless server (`camcraft-cli mcp`) met `--allow-post-save` om opslaan mogelijk te maken.

`get_readback {}` voert de gemonteerde postprocessor van het document uit zonder een bestand te schrijven. Het kan één programma van de ingebouwde Heidenhain Klartext-postprocessor controleren in een ondersteund frame. Het adviserende rapport geeft `verdict`, `blocks_post`, `findings` en het aantal weggelaten bevindingen (`more`). Elke bevinding geeft een regel van de controle, de ernst, een programmaregel of `null`, en een melding. Voor niet-ondersteunde uitvoer is het oordeel `not-checked` en geeft het rapport de reden. Als de postprocessor het programma weigert, geeft de MCP-tool die weigering terug. Het antwoord van `post` bevat een `readback`-rapport voor het geschreven programma, ook wanneer een vervangende postprocessor wordt gebruikt.

<a id="agie-nominal-inspection"></a>

### Nominale inspectie voor Agie

Monteer de Classic 2S-sjabloon op de actieve opspanning. Plaats een DXF op de bovenkant van een referentieblok van 10 mm en zet de Z-oorsprong van het werkstuk op de bovenkant ervan. Gebruik `list_features` om de gesloten keten te bepalen. Geef de ID ervan, de tekeningnaam, de bewerkingsnaam, een draadgereedschap van 0.25 mm en het middelpunt van het gat van 3 mm door aan `create_agie_inspection`. De startcoördinaten zijn wereld-XY in millimeters. De bewerking heeft geen bewerkingsconditie en kan worden opgeslagen en opnieuw geopend.

Roep `export_agie_inspection` aan met de naam van de opgeslagen bewerking en een nieuwe map. Het laatste deel van de mapnaam levert de DOS-bestandsnaam in hoofdletters, zonder extensie. Het CLI-equivalent is `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Het aanmaakformulier in de desktopapp staat onder **Setup → Post → Agie nominal inspection**. Selecteer de opgeslagen bewerking om **Export Agie inspection setup** te gebruiken.

Importeer de ISO-geometrie en houd bij het importeren van het script de SBR naast de SBL. Maak een nieuw werkstuk aan en controleer dat er nul werkstappen zijn. Het native werkstuk heeft lengte en breedte nul, omdat de XY-maten van het fysieke materiaal onbekend zijn. De contour gebruikt het werkstuknulpunt van het project. De Z-maat van het fysieke materiaal en de slag zonder opgegeven machinelimieten blijven niet gecontroleerd. Het werk kiest de standaard loodrechte aanloop van de besturing. Het vasthouden, de werkelijke in- en uitloopbanen en de effectieve erosie-instellingen blijven niet gecontroleerd.

Op de offline Classic 2S meldt de formele controle van het werk een niet-gedefinieerde technologie (`Technologie: te definiëren`). Bij controle van het hele werkstuk wordt ook gemeld dat de afmetingen te klein zijn (`Dimensions X, Y, Z: Waarde te laag`), omdat het inspectiewerkstuk nul vastlegt voor de onbekende lengte en breedte.

### Simulatieopdracht

`export_sim_job` schrijft de simulatiejob van één opspanning naar een nieuwe of lege `directory`; `setup` is nodig wanneer het project er meer dan één heeft. Het is dezelfde export als [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), waar de bestanden en de weigeringen worden vermeld. Er wordt geen document gewijzigd.

### Gereedschapsbibliotheken en gereedschapstabellen van machines

`import_tool_library` en `export_tool_library` accepteren zowel native `.camtools`-bestanden als `.csv`-gereedschapstabellen van Tormach PathPilot en `.TCM`-bibliotheken van Hurco WinMax. Geef eventueel `format` (`"auto"`, `"camtools"`, `"pathpilot"` of `"hurco"`) en `units` (`"mm"` of `"inch"`, voor tabellen van besturingen standaard de eenheden van het document) door. Een Hurco-`.TCM`-export weigert een gereedschap waarvan de gereedschapshouder geen meetlengte vermeldt (een getekend profiel, een geïmporteerde body, een componentstapel): exporteer zo'n gereedschap naar `.camtools`. Zie [Gereedschappen en gereedschapsbibliotheken](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) voor de toewijzing van velden en de weigeringen.

### Gereedschapscomponenten en -samenstellingen

Een gereedschap met wisselplaten kan uit componenten worden opgebouwd: een gereedschapshouder of adapter, een freesbody met zittingen voor snijplaatjes, en een snijplaatje. `list_tool_components` geeft een lijst van de ingebouwde componenten, uw componentenbibliotheek en de componenten van het document. Met `compatible_with` blijven alleen de componenten over die op een opgegeven component passen, bijvoorbeeld de freesbody's die een bepaald snijplaatje opnemen. `set_tool_assembly` stapelt componenten uit het document op een gereedschap, en de diameter, de afrondingsstraal en de houderbody van het gereedschap volgen uit die stapel. `get_tool_assembly` leest de stapel terug. `upsert_tool_component` bewerkt een gedeelde component, en elk gereedschap dat ermee is opgebouwd, verandert in dezelfde stap voor ongedaan maken. `set_tool_component_mesh` geeft een component zijn body uit een STEP-, STL- of OBJ-bestand, geplaatst volgens het montageframe, net zoals bij een spil of een draaibankbody. `edit_user_holder` bewerkt een gereedschapshouder op zijn vorm (kegel, klem, boring, meetlengte, neus en grootste diameter), net als het houderformulier, in één stap voor ongedaan maken. `sync_tool_component` neemt de bibliotheekversie van een component over in het document. `save_library_component` en `delete_library_component` wijzigen het bestand van uw componentenbibliotheek. Dit zijn bestandswijzigingen en ze kunnen niet ongedaan worden gemaakt. Ingebouwde componenten zijn alleen-lezen.

### Genereren op de achtergrond en annuleren

In de modus **Headless** (`camcraft-cli mcp`) draait `generate` op een worker-thread op de achtergrond (bij `generate {}` zonder namen één bewerking tegelijk in programmavolgorde, waarbij bewerkingen worden overgeslagen die al actueel zijn of vóór hun beurt zijn verwijderd). De gekoppelde modus (`--connect`) blijft synchroon.

Een geweigerde bewerking stopt een `generate` zonder namen niet: elke latere bewerking wordt toch gegenereerd, en elke generatie is een echte stap die ongedaan kan worden gemaakt, net als in de app. De aanroep antwoordt daarna met een fout die elke geweigerde bewerking noemt, één regel per bewerking in programmavolgorde, en een laatste regel `generated: A, B` met de bewerkingen die wel zijn gegenereerd. Een `generate` met namen genereert de genoemde bewerkingen opnieuw, ongeacht hun status. `cam.generate()` in een script werkt op dezelfde manier. Zie [Alles opnieuw genereren](@/guide/automate/mcp-regenerate-all.md) om elke bewerking opnieuw op te bouwen, actueel of niet.

Terwijl een headless `generate`-worker draait:

- Andere aanroepen antwoorden direct op de sessiethread, zodat JSON-RPC-antwoorden in een andere volgorde dan de verzoeken kunnen binnenkomen (gekoppeld via `id`).
- `get_job` leest direct het actuele document en meldt de huidige status van de bewerking (`"never"` of `"stale"`) totdat de worker klaar is en de baan in het document zet (`"ok"`).
- `save_project` antwoordt direct en schrijft het document zoals het er op dat moment uitziet, zonder de gereedschapsbaan die nog niet in het document is gezet (de normale `overwrite`-regels voor alleen-lezen en verouderde bestanden blijven gelden).
- Een tweede `generate` wordt geweigerd zolang een worker actief is, ook terwijl een geannuleerde worker nog aan het stoppen is (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` en `new_document` worden geweigerd zolang een worker draait (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- De doelbewerking bewerken of ongedaan maken terwijl de bijbehorende worker draait, is toegestaan, maar wanneer de worker klaar is, controleert CamCraft of de bewerking en de baan in de cache nog overeenkomen met wat was klaargezet; als ze zijn gewijzigd, wordt het resultaat verworpen en antwoordt `generate` met een fout (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- De doelbewerking verwijderen terwijl de bijbehorende worker draait (`delete_operation`, een `undo` van het toevoegen ervan, of een naamswijziging) stopt het genereren. De aanroep die de bewerking heeft verwijderd, antwoordt eerst. Daarna antwoordt `generate` meteen met een fout (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), met een regel `not generated: A, B` voor de bewerkingen in de wachtrij die niet meer worden uitgevoerd. De worker wordt geannuleerd zoals hieronder beschreven en maakt zijn plek vrij wanneer hij zijn volgende annuleringspunt bereikt.
- Het verzenden van de JSON-RPC-melding `notifications/cancelled` met `{ "requestId": <id> }` annuleert een overeenkomende headless `generate`: de resterende bewerkingen in de wachtrij worden gewist, er wordt geen antwoord verzonden voor de melding of voor de geannuleerde aanvraag-id, en een resultaat dat nog onderweg is, wordt verworpen zonder het document of de geschiedenis voor ongedaan maken te wijzigen. Ondersteunde generatoren controleren coöperatief op annulering om vroegtijdig te stoppen en de plek van de worker vrij te maken: de 3D Pocket-ladder en de waterline-ringen op elk Z-niveau, de rasterfamilie (Parallel, Scallop, Blend en Swarf) bij de volgende lijn, de Morph-loft bij het volgende niveau, de Pencil- en Corner-gangen bij de volgende rand of reeks, de controle van schacht en gereedschapshouder door de verificatie op elke freeshoogte, en de overgangen aan het begin en na de restbewerking van een generatietaak. Een geannuleerde generator geeft geen gereedschapsbaan terug. Andere gangen voltooien hun huidige stap voordat ze de plek vrijgeven, zodat een tweede `generate` een tijdje kan worden geweigerd. Bij EOF op de standaardinvoer wacht de server tot een niet-geannuleerde actieve worker klaar is en zijn antwoord heeft geschreven, en sluit dan pas af.

### Nesten op plaat

`nest_sheet` legt 2D-stukken op rechthoekige platen en antwoordt met de indeling als een toestandsloos voorstel: de plaatsingen per plaat, de aantallen en de benutting, en de niet-geplaatste stukken met de reden van de solver. Elke plaatsing vermeldt `tx`, `ty`, `angle_deg` en `mirrored`. Pas ze in deze volgorde toe: spiegel X (`x` naar `-x`) wanneer `mirrored` is ingesteld, draai dan linksom om de oorsprong van de coördinaten van het stuk over `angle_deg`, en verplaats daarna over `tx` en `ty`. Voor een gespiegeld stuk op 90 of 270 graden geeft een andere volgorde een andere positie.

## Voorbeeldsessie

Elke aanroep is een `tools/call`; de antwoorden hieronder zijn ingekort.

1. `import_model { "path": "bracket.step" }` - het model wordt aan het document toegevoegd.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - materiaal voor de actieve opspanning. Een balk of cilinder behoudt de plaats van het balk- of cilindervormige materiaal van de opspanning (bijvoorbeeld na `fit_stock`); geef `origin` ([x, y, z], mm) op om het te plaatsen. Een opspanning die nog geen materiaal heeft, of materiaal uit een model heeft, begint bij de oorsprong. Materiaal uit een model ligt op zijn model en weigert `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - het gereedschap wordt aan het document toegevoegd.
4. `list_operation_types {}`, daarna `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - een bewerking die is ingevuld met de standaardwaarden van het soort bewerking. Ze is nog niet gegenereerd.
5. `generate {}` - gereedschapsbanen voor elke bewerking die niet actueel is.
6. `verify {}` - bevindingen per bewerking en de poortcontrole voor het posten op programmaniveau; `"ok"` is alleen true wanneer een post zou worden geschreven.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - de namen van de geschreven bestanden, of de redenen van de weigering.
8. `undo {}` - neemt de laatste wijziging terug als het resultaat niet is wat u wilde.

## Het paneel AI Chat

Het venster heeft een dockpaneel om met een AI-model te praten zonder de app te verlaten. Open het via **View > Panels > AI Chat**; het wordt naast Properties geopend. Het roept dezelfde MCP-tools aan als een externe agent, dus elke wijziging is een opdracht die ongedaan kan worden gemaakt, met dezelfde controles.

Wat het paneel biedt:

- **Provider** en **Model**. De providers zijn Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON en Local Q&A (Read-Only). **Choose model** toont de modellen van de provider. De regels eronder geven aan waar de provider draait en wat het model kan.
- **Offline only** weigert elke cloudvoorinstelling voordat er iets wordt verzonden.
- **Attach selection** verzendt uw huidige selectie samen met de prompt. Het staat uit totdat u het aanvinkt. **Attach screenshot** is uitgeschakeld: het paneel meldt dat het maken van een schermafbeelding van de viewport niet beschikbaar is.
- Een vak **Prompt** met **Send** en **Cancel**. Elke tool die het model aanroept, verschijnt als een kaart met de status ervan.
- Een model met tools voert de meeste ervan rechtstreeks uit, maar vraagt eerst toestemming voor een tool die post, iets verwijdert (elke `delete_`-tool), het document vervangt, een bestand leest of schrijft (elke aanroep met een `path` of `output`), of de machine, de post, de draai-kanteltafel (trunnion), de plaatopdracht, de modus stuk-in-spil of de classificatie van de werkstukopspanning wijzigt. Voorbeelden: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** en **load_machine**. Een lokaal model zonder tools, en **Local Prompt-JSON**, vragen toestemming vóór elke tool die het document wijzigt. **Local Q&A (Read-Only)** voert geen tools uit en toont een banner. Een vraag om toestemming toont **Confirmation required**, de tool en de argumenten ervan, met **Allow** en **Deny**. Deny meldt aan het model dat de gebruiker heeft geweigerd.
- **Undo Turn** draait alle wijzigingen van één chatbeurt met één klik terug. Het is uitgeschakeld, en weigert, zodra u daarna met de hand een wijziging hebt aangebracht.

Het paneel van de native desktopversie maakt verbinding met de cloudproviders en met een lokale Ollama. Sleutels komen eerst uit omgevingsvariabelen, of anders uit de sleutelhanger van het besturingssysteem via **Set API key...** in het paneel. Alle lokale voorinstellingen van het paneel gebruiken Ollama, en het paneel heeft geen veld voor een endpoint. Zie [AI gebruiken met CamCraft](@/guide/automate/ai.md) voor het instellen van providers, externe clients, de huidige beperkingen en vier uitgewerkte CAM-taken.

## Ongedaan maken en opnieuw uitvoeren

Elke tool die iets wijzigt, is één stap voor ongedaan maken, en `undo` / `redo` doorlopen dezelfde geschiedenis als Ctrl+Z / Ctrl+Y. In de gekoppelde modus is dat de geschiedenis van het geopende venster, dus u kunt een stap van een agent met de hand ongedaan maken, en de agent kan uw stap ongedaan maken.

## Weigeringen

Een tool die niet kan doen wat ervan werd gevraagd, antwoordt met een fout die de tool en de reden noemt, bijvoorbeeld `edit_operation: ...`, en het document blijft ongewijzigd. Een argument dat de tool niet kent, wordt geweigerd in plaats van genegeerd, zodat een typefout nooit als "done" (klaar) wordt gelezen. Dezelfde redenen die het venster geeft, zijn van toepassing: zie [Een weigering lezen](@/guide/reference/refusals.md). Een onverwachte interne fout wordt opgevangen en als een weigering gemeld; de sessie wordt er niet door beëindigd.

`save_project` over het laatst geopende of opgeslagen bestand wordt geweigerd wanneer dat bestand op de schijf is gewijzigd nadat de sessie het heeft geopend of opgeslagen. Bijvoorbeeld: een tweede CamCraft-venster, een `git pull` of een collega in een gedeelde map heeft het geschreven. De fout noemt het bestand. Sla op naar een ander pad, of roep de tool opnieuw aan met `overwrite: true` om het bestand te vervangen. In het venster toont Save voor hetzelfde geval een vraag.

Sommige wijzigingen slagen met een veld `warning` op het hoogste niveau in plaats van een weigering. Voor een **2D Pocket** bevatten `add_operation`, `edit_operation`, `set_tool` en `set_operation_area` `"warning"` wanneer het gereedschap geen positie heeft binnen precies het gebied dat `generate` zal frezen (na aftrek van de gereedschapsradius en `stock_to_leave`), met de waarschuwing dat `generate` het zal weigeren omdat het smaller is dan het gereedschap. Een `edit_operation` van een **Slot**-bewerking die `width`, `stock_to_leave` of `floor_radius` zodanig wijzigt dat het gereedschap breder is dan `width - 2 * stock_to_leave`, wordt daarentegen zonder meer geweigerd en laat het document ongewijzigd.

## Veiligheid

Voor een agent gelden dezelfde regels als voor u. `verify` meldt wat het posten zou blokkeren, en `post` weigert met opgave van redenen wanneer een bewerking verouderd is, de eigen controles van een bewerking iets onveiligs hebben gevonden, de simulatie een ongewenste insnijding in het stuk (gouge) vindt, of een machinelimiet wordt overschreden. Een agent kan deze controles op geen enkele manier overslaan. Een gepost programma wordt nog steeds op de gebruikelijke manier beproefd: kijk het na in de G-code-viewer en beproef het op de machine (lege snede, NC-regel voor NC-regel, voedingsoverride omlaag) voordat u materiaal gaat verspanen. Zie [Posten](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Eerste controle

Bekijk eerst de status van de CamCraft-server en de lijst met tools in de client. Voor het opvragen van de toollijst (`tools/list`) is geen modelaanvraag of betaalde aanroep bij een provider nodig. Als u een agentprompt gebruikt, kan de provider ervan dat gesprek in rekening brengen:

> Gebruik alleen de CamCraft-server. Geef een lijst van de tools ervan en roep daarna `list_operation_types` aan met `{}`. Meld de beschikbare bewerkingstypen. Niet importeren, wijzigen, genereren, opslaan of posten.

Succes betekent een niet-lege lijst met tools en een resultaat met soorten bewerkingen, parameters en standaardwaarden, en niet alleen dat het model zegt dat het verbonden is. Roep in de gekoppelde modus ook `get_job` aan en vergelijk de opspanning daarin met het geopende venster. Dit is alleen-lezen. In de headless-modus is een lege, onafhankelijke taak normaal. Geen van beide controles bewijst dat een bewerkingsprogramma veilig is. Als de controle mislukt, lees dan [Verbindingsdiagnose](#connection-diagnostics) voordat u om een wijziging vraagt.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
