+++
title = "AI-agenter (MCP)"
description = "Låt en AI-agent styra CamCraft: konfiguration, körlägen, verktyg, ångra och säkerhet."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

CamCraft innehåller en [Model Context Protocol](https://modelcontextprotocol.io)-server (MCP). En AI-agent som är ansluten till den kan bygga upp ett jobb på samma sätt som du gör i fönstret: importera en modell, ställa in detaljämnet, lägga till verktyg och operationer, generera verktygsbanor, verifiera dem, postprocessa NC-programmet och ångra det den har gjort. Varje ändring som en agent gör kör samma ångringsbara kommando som fönstret använder, så kontrollerna och ångringshistoriken fungerar på exakt samma sätt.

## Starta servern

Servern är en del av kommandoradsverktyget:

```
camcraft-cli mcp
```

Den använder JSON-RPC 2.0 över standard in och standard ut, ett meddelande per rad (MCP:s stdio-transport), så ingenting annat skrivs någonsin ut på stdout. Normalt kör du den inte för hand: en MCP-klient startar den som en underprocess och kommunicerar med den.

### Körlägen

| Läge | Start | Vad agenten styr |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Ett dokument som servern håller i minnet. Inget fönster. |
| **Ansluten till den öppna appen** | Starta appen med `camcraft-ui --mcp-port <port>` (eller ställ in `CAMCRAFT_MCP_PORT`), därefter kör klienten `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokumentet i det öppna fönstret, direkt: du ser agenten arbeta, och dess steg hamnar i fönstrets ångringshistorik. |

Det anslutna läget är avstängt om du inte begär det. Appen lyssnar endast på loopback-adressen (127.0.0.1), betjänar en klient i taget och kopplar som standard från en klient som inte skickar någon fullständig rad på 300 sekunder. En aktiv `--mcp-port`-session lämnar också plats efter 30 minuter (eller efter `--mcp-idle-timeout` när det är längre) om en annan klient väntar på att ansluta. En köad klient som skickade ett meddelande före en ren stängning räknas fortfarande som väntande, eftersom TCP inte kan skilja en ren stängning från en halvstängning av skrivsidan som väntar på svar. Port `0` väljer en ledig port.

Ange `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` för en längre tillåten inaktivitetstid. `CAMCRAFT_MCP_IDLE_TIMEOUT` ger samma värde; flaggan har företräde. Använd hela sekunder, inte negativa, som ryms i ett 64-bitars heltal utan tecken. `0` stänger av tidsgränsen för inaktivitet, även efter autentisering på UI-länken, och stänger av att sessionen lämnar plats efter 30 minuter. En tom miljövariabel ger standardvärdet. Ett ogiltigt värde stoppar uppstarten med ett fel som namnges. UI-länken kräver fortfarande ett giltigt hello inom fem sekunder. Radgränserna, regeln om en klient i taget och avstängningen är oförändrade. Ange denna flagga på appen, inte på stdio-bryggan. Bryggan återansluter inte automatiskt när appen stänger en anslutning.

<a id="setting-up-an-mcp-client"></a>

### Konfigurera en MCP-klient

Använd en **lokal stdio**-server i klienten. Klienten startar `camcraft-cli`; ange inte appens TCP-adress som en HTTP- eller SSE-URL. Anslutet läge använder fortfarande CLI:t som en stdio-brygga.

Dessa anvisningar har kontrollerats mot CamCrafts källkod efter v0.26.0 och mot den länkade klientdokumentationen. Klienternas menyer kan ändras.

#### Hitta den installerade körbara filen

Använd den fullständiga sökvägen, inte bara ett kommandonamn som är beroende av klientens PATH. Behåll hela installationen, inklusive dess resursfiler.

| Operativsystem och installation | Sökväg till CLI | Sökväg till appen för anslutet läge |
|---|---|---|
| macOS, appen flyttad till `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows-installationsprogram, standardmappen per användare | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Portabel zip för Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB eller RPM | `/usr/lib/camcraft/camcraft-cli` (nås även via omslagsskriptet `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (nås även via omslagsskriptet `/usr/bin/camcraft`) |
| Linux-tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

På macOS ändrar en annan placering av appen sökvägens början. Windows-installationsprogrammet installerar som standard per användare. I läget **all users** föreslår det i stället `%ProgramFiles%\camcraft`. Båda mapparna kan ändras. Använd den faktiska mappen från genvägens mål. Expandera `%LOCALAPPDATA%` eller `%ProgramFiles%` till den fullständiga sökvägen innan du anger den i en klientpost; dessa förkortningar i tabellen är inte variabler som fungerar i alla klienter. Ett portabelt arkiv kan packas upp var som helst. För AppImage, Flatpak eller Snap ska du använda det paketformatets startmekanism; anta inte att dess interna körbara fil har samma sökväg som i tarballen.

Mapparna för Windows och Linux måste ha `assets/posts` och `assets/machines` bredvid den körbara filen. I macOS-paketet ligger de under `Contents/Resources/assets`. Symboliska länkar till den installerade körbara filen stöds sedan v0.25.0. Enbart en **kopia** av binärfilen är inte en installation: den kan inte hitta dessa resursfiler. Flytta inte ut den från dess mapp.

Exemplen nedan använder sökvägen för macOS. Byt ut den mot din installerade sökväg före användning. I JSON ska omvända snedstreck i Windows-sökvägar skrivas med escape-tecken, till exempel `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. I TOML behöver en literal sträng som `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` inga dubblerade omvända snedstreck. Sätt inte skalets citattecken inuti ett kommandovärde i JSON eller TOML.

#### Välj headless eller anslutet läge

| Klient | Konfiguration för headless | Konfiguration för anslutet läge |
|---|---|---|
| Claude Code | `claude mcp add` med det sista argumentet `mcp`, visas nedan | Samma kommando med `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` i JSON, `args: ["mcp"]` | Samma post med `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` i TOML, `args = ["mcp"]` | Samma tabell med `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` i stdio-JSON, `args: ["mcp"]` | Samma post med `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

För **anslutet** läge ska du först starta den installerade appen. I Terminal på macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

I Linux sätter du hela sökvägen till den installerade appen inom citattecken på samma sätt. I Windows PowerShell använder du anropsoperatorn och din faktiska sökväg, till exempel:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Håll den här appen öppen. Använd samma port i klientens konfiguration. Koppla från andra anslutna klienter: appen betjänar en i taget. För port `0` läser du av den valda porten i appens logg och ersätter `7777` nedan. Det fönsterlösa läget (headless) behöver ingen app och delar inte det öppna fönstrets dokument eller ångringshistorik. Varje fönsterlös process har sitt eget dokument i minnet. Spara projektet uttryckligen om du behöver behålla senare ändringar efter att processen har avslutats.

#### Claude Code

Kör **ett** av dessa kommandon i ditt skal. Alternativen före `--` hör till Claude Code; kommandot och argumenten efter det hör till CamCraft. Omfånget user sparar posten i `~/.claude.json`, för alla projekt.

Fönsterlöst (headless):

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Ansluten:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

I Windows använder du samma kommando med sökvägen till den körbara Windows-filen inom citattecken. Sätt inte `&` före den sökvägen: det är Claude Code, inte PowerShell, som startar filen. Byt läge genom att ta bort den gamla posten med `claude mcp remove --scope user camcraft` och sedan lägga till den andra formen. Starta en ny Claude Code-session. Använd `claude mcp get camcraft` eller `/mcp` för att kontrollera anslutningsstatus och verktygsbehörigheter. Se [Claude Codes MCP-referens](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Öppna **Settings > Developer > Edit Config**. Sammanfoga posten `camcraft` med det befintliga objektet `mcpServers`; behåll dina andra servrar.

| OS | Konfigurationsfil |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Fönsterlöst (headless):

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

Ansluten, efter att appens lyssnare har startats:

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

Spara, avsluta Claude Desktop helt och öppna programmet igen. Kontrollera att CamCraft-verktygen finns under **Connectors**. CamCraft självt behöver inget omslag med Node.js eller `npx`. Se den officiella [guiden för att konfigurera lokala servrar](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Sammanfoga **en** tabell med `~/.codex/config.toml` (eller med konfigurationen under din egen `CODEX_HOME`). Deklarera inte samma tabell två gånger. Filen `.codex/config.toml` i ett betrott projekt kan också innehålla den här posten.

Fönsterlöst (headless):

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Ansluten:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Starta en ny Codex-session. `codex mcp list` visar registrerade servrar; använd `/mcp` i terminalklienten för att se tillgängliga verktyg. Se [Codex MCP-referens](https://developers.openai.com/codex/mcp).

#### Cursor

Använd `.cursor/mcp.json` i projektet, eller `~/.cursor/mcp.json` för alla projekt på den här datorn. Sammanfoga servern med det befintliga objektet. Detta är lokala inställningar för redigeraren/CLI, inte en konfiguration för en värdbaserad Cloud Agent.

Fönsterlöst (headless):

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

Ansluten:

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

Spara filen. Kontrollera servern i Cursors MCP-inställningar, aktivera den och återanslut den vid behov. Låt godkännandet av verktyg vara aktiverat under den första kontrollen. Se [Cursors MCP-referens](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Felsökning av anslutningen

| Symptom | Kontroll och åtgärd |
|---|---|
| Den körbara filen hittas inte, `ENOENT`, eller processen startar inte | Kontrollera den fullständiga sökvägen från klientens miljö. Håll mellanslag inom en och samma kommandosträng. Använd `camcraft-cli.exe` i Windows. PATH i en terminal kan skilja sig från PATH i en skrivbordsklient. |
| `no posts folder found` eller `no machines folder found` | Återställ hela paketet. Använd dess installerade körbara fil eller en symbolisk länk, inte en kopierad binärfil. Att verktygslistan hämtas utan fel bevisar inte i sig att postprocessorernas resursfiler finns. |
| `camcraft-cli: mcp --connect ...` rapporterar att anslutningen nekades | Starta först appen med `--mcp-port 7777`. Använd matchande port. Konfigurera inte HTTP/SSE. |
| Den anslutna klienten väntar eller kopplas från | Koppla från den andra klienten. Återanslut efter tidsgränsen på fem minuters inaktivitet. Kontrollera appens logg och klientens MCP-logg. |
| Inga verktyg efter en ändring av konfigurationen | Kontrollera syntaxen i JSON/TOML, starta om eller återanslut klienten och kontrollera dess serverstatus och behörigheter. |
| Ett verktyg avvisar en filsökväg | Läs den orsak som anges i meddelandet. Använd en absolut sökväg på den dator där servern körs. Kontrollera åtkomsten och verktygets begränsningar. I en öppen app vägrar `open_project` och `new_document` att ersätta det öppna dokumentet; använd File > Open eller File > New i appen. Försvaga inte en spärr för att få ett test att gå igenom. |

## Vad en agent kan göra

Det vanliga flödet är `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Serverns svar på klientens första meddelande säger detsamma, och `get_job` returnerar när som helst hela dokumentet. Den aktuella, gällande verktygslistan är det som klientens anrop `tools/list` returnerar; grupperna nedan är verktygen i den aktuella `main`.

| Område | Verktyg |
|---|---|
| Dokument och historik | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Hjälp | `list_tips` |
| Modeller, modellgrupper och delade geometrier | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF- och SVG-profiler | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Gravyrtext | `insert_text` |
| Snabboperationer (former efter mått) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Text med konturteckensnitt (slutna former) | `insert_outline_text` |
| Uppställningar och arbetsoffsetar | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Fixturer och fastspänningsdon | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Verktyg och verktygshållare | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Material och skärdata | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Uppställningsblad | `export_setup_sheet_pdf` |
| Simuleringsjobb | `export_sim_job` |
| Verktygskroppar och verktygsnummer | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Verktygskomponenter och sammansättningar | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operationer | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Mönstermappar | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Hålmönster från tal (ingen modell) | `add_hole_pattern` |
| Nesting på plåt (tillståndslös layout) | `nest_sheet` |
| Ett valt hål in i eller ut ur en hållista | `add_picked_hole`, `remove_picked_hole` |
| Lutat plan (3+2) för en plan operation från en vald plan yta | `set_tilt_from_face` |
| Val av geometri | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generera, verifiera, postprocessa | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Nominell kontroll för Agie | `create_agie_inspection`, `export_agie_inspection` |
| Import av sondmätningar | `import_probe_results` |

Verktygen för dokumentflikar fungerar bara i ett anslutet, öppet fönster. `list_documents` returnerar stabila ID:n och anger vilken flik som är aktiv. `activate_document` och `close_document` vägrar medan en postprocessning körs eller håller på att stoppas. Andra MCP-verktyg arbetar mot den aktiva fliken; flikbyten i det grafiska gränssnittet meddelas inte till agenten. Parkerat arbete väntar tills dess flik är aktiv igen.

En delad geometri är en namngiven vallista som operationer kommer att kunna dela; operationer kan ännu inte länka till någon. `create_shared_geometry` tar `picks` (id:n från `list_features` på detaljmodeller eller DXF-profiler; exakta dubbletter tas bort) och en valfri etikett, och ger geometrin en stabil `GeometryN`-nyckel. Verktygen för namnbyte och borttagning tar nyckeln eller etiketten. Namnbyte behåller nyckeln och valen; borttagning rör ingen modell, och ångra tar tillbaka dess val. Varje ändring är ett ångringssteg, och ett felaktigt val, en tom eller upptagen etikett eller ett okänt namn avvisas med ett meddelande som namnger det, utan någon ändring. `list_shared_geometries` kan bara läsa. De delade geometrierna sparas i projektfilen; ett projekt som innehåller en kan inte öppnas av en äldre version.

`list_tips` returnerar hjälptipsen som data. Det kan bara läsa och ändrar varken dokumentet eller ångringshistoriken. Samma fyra tips finns under **Help > Tips** i fönstret, och startsidan kan visa ett tips under de vanliga åtgärderna. Startsidans tips är dolt medan en generering, en import, AI-arbete eller en förberäkning av detaljämnet körs. **Don't show again** sparas i användarens egna inställningar, och **Help > Tips** förblir tillgängligt och kan återställa startsidans tips. **Show me** öppnar guidesidan för ett tips.

`finish_setup_guide` skapar en ny uppställning i ett enda anrop. Det valfria `builtin` eller `path` ger uppställningen en egen maskin, och det valfria `post` (namnet på en inbyggd postprocessor från `list_posts`) ger den en egen postprocessor; om `post` utelämnas följer uppställningen dokumentets postprocessor. Ett anrop som anger en postprocessor frågar först, liksom vid varje byte av postprocessorn.

`list_operation_types` returnerar parametrarna för varje typ av operation samt deras typer och standardvärden; `list_tool_catalog` och `list_holder_library` returnerar de inbyggda verktyg och verktygshållare som en agent kan lägga till. `list_tool_catalog` tar ett filter: `kind` (till exempel `"drill"`), ett intervall `min_diameter` / `max_diameter` i mm, `query` (text i namnet) och `compact: true` för korta rader. Hela katalogen är för lång för svarsgränsen i AI-chattpanelen.

`import_model` svarar med `source`, `path` och `sha256` för den fil som modellen är länkad till, både vid en första import och vid en uppdatering. Det godtar SolidCraft-filer av typen `.sc` och `.solidcraft`. En uppdatering ger dessutom `changes`, gör modellens operationer inaktuella och varken genererar eller postprocessar. `set_model_link` hör till den grundläggande verktygsuppsättning som panelen AI Chat skickar till en lokal modell.

`turn_part` vrider en uppställnings detaljer på samma sätt som vridningsraderna på sidan Setups. `deg` är tre vinklar kring X, Y och Z: detaljerna vrids **till** de vinklarna räknat från hur de modellerades, eller, med `by: true`, **med** vinklarna från hur de ligger nu. `pivot` håller kvar detaljens punkt i arbetsstyckskoordinatsystemets (WCS) origo (`wcs_origin`, standard) eller håller mitten av detaljernas omslutande gränser på plats (`part_centre`). `setup` anger uppställningen; utan det används den aktiva uppställningen. Ett anrop är ett ångringssteg. Det avvisas, med ett meddelande som namnger felet, för en okänd uppställning, ett `deg` som inte är tre tal, en annan pivot, en uppställning utan detalj och en vridning som inte ändrar något.

`add_operation` och `edit_operation` tar `rest.source` med vilket som helst av de två ord som `list_operation_types` listar, `entered_tool` eller `previous_operations`. En nyckel som restgruppen inte har, till exempel `rest.previous_tool`, avvisas fortfarande med ett meddelande som namnger den.

För en `Drill`-operation är `top_z` borrcyklernas R-plan (där snabbtransporten slutar och matningsrörelsen börjar, inte hålets mynning). En ny `Drill` sätter som standard `top_z` till 2 mm över modellens ovansida (eller 2 mm över detaljämnets ovansida för `add_hole_pattern`). Om `top_z` sätts på ett håls ovansida går det fortfarande att generera och postprocessa, med anmärkningen `R plane on hole top:`.

För en `Contour`-operation tar `add_operation` och `edit_operation` de valfria `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, standardvärden `0.25`, `1`, `0`) och `finish_feed` (positiva mm/min). Att skicka `"finish": {}` aktiverar sekvensen med dess standardvärden, `"finish": null` tar bort den, `"finish_feed": null` tar bort den åsidosatta matningen så att finbearbetningsstick och fjäderstick ärver `feed`, och om någon av nycklarna utelämnas behålls dess aktuella värde.

`add_accessory` tar `preset` för en mjuk spännback, en av de nio standardstorlekarna (se [Fastspänningsdon](@/guide/set-up/workholding.md)). `add_accessory` och `set_accessory` tar `bolt_centres`, `screw` och `material` för en mjuk spännback; `null` tar bort bultcentrumen eller skruven. En okänd förinställning, ett `preset` på en annan typ av tillbehör och ett okänt material avvisas med ett meddelande som namnger dem.

### Verktygsreferens och prompt för lokala modeller

`camcraft-cli mcp reference` skriver ut en Markdown-tabell över alla verktyg, med deras argument och fullständiga beskrivning. Kommandot läser samma tabell som `tools/list`, så den är aldrig inaktuell. `camcraft-cli mcp prompt` skriver ut en kompakt prompt för en lokal modell (till exempel via Ollama, LM Studio eller `llama-server`): arbetsreglerna och sedan en rad per verktyg. Förinställningen Local Prompt-JSON i panelen AI Chat skickar samma regler.

### Uppriktning och referenspunkter

`align_part_cylinder` tar en `pick` på en cylindervägg från `list_features`. Välj `target: "x"`, `"y"` eller `"z"` (standard är Z). Det valfria `flip` vänder axeln; `angle_deg` vrider den uppriktade detaljen kring den. Detta ändrar detaljens uppriktning, inte arbetsstyckskoordinatsystemet (WCS).

`place_setup_origin` behåller rotationen för arbetsstyckskoordinatsystemet (WCS). Sätt `source` till `model_box` eller `stock_box`, med `point: "corner"` eller `"centre"`. Använd `source: "vertex"` med ett hörn som `pick` för att placera referenspunkten på en geometri. Båda verktygen godtar en namngiven `setup`; om den utelämnas används den aktiva uppställningen. Varje ändring är ett ångringssteg.

### Postprocessoralternativ

`get_post_options {}` läser dokumentets alternativ. Ange `setup` för att läsa de gällande alternativen och tillståndet `follows_document` för en namngiven uppställning. `set_post_options` använder samma uttryckliga mål: utan `setup` ändras dokumentet, även när en annan uppställning är aktiv. Utelämnade fält behåller sina nuvarande värden.

Till exempel ger `set_post_options {"setup":"Finish","per_op":true}` uppställningen Finish egna alternativ. `set_post_options {"setup":"Finish","follow":true}` får den att följa dokumentet igen. Kombinera inte `follow: true` med alternativfält. Bland alternativen finns `skip_stops`, `per_op`, `threading` (`g32` eller `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` och `explain`. Läs `tools/list` för godtagna värden.

`detect_holes` rapporterar hål som det inte skapar i fältet `skipped`: läs det innan du utgår från att varje hål har blivit en operation. En nekad urborrning (Bore) ersätts inte i tysthet av en borrning (Drill). Med `model` har varje hål en `floor` (botten): `through`, `confirmed` eller `unresolved` (hålet mynnar i fria luften, det är ingen botten).

### Extern NC-simulering

`simulate_gcode` är tillgängligt via headless MCP över lokal stdio. Ange en betrodd lokal vanlig fil i UTF-8 under serverns arbetskatalog. Kontrollen av sökvägen är en konvention för betrodda indata. En katalogpost kan ändras mellan kontrollen och öppningen. Filer är begränsade till 16 MiB och en tolkningsbudget på 100,000 (hundra tusen) rörelser. Fasta cykler räknas efter sin uppskattade expansion innan de körs. Ange `path` och det faktiska värdet `initial_position_mm` som `[X, Y, Z]` i arbetsstyckets koordinatsystem för den första rörelsen. Använd `tool_map` för att koppla ett verktygsnummer i programmet till ett verktyg i dokumentet, till exempel `{"7":"EM-0400-2FL"}`. Övriga T-nummer använder dokumentets verktygsnummer. Ange `setup` för att välja en namngiven uppställning, eller utelämna det för att använda den aktiva uppställningen. `dialect` har standardvärdet `rs274`. Se `tools/list` för de ISO G-kodsdialekter för fräsning som stöds. PICOMAX Klartext ligger utanför det här verktygets omfattning.

Svaret innehåller antal sektioner och rörelser, samplat material och avvikelse när uppställningen har ett mål. Anmärkningarna har källradnummer när sådana finns. Problem och anteckningar som gäller hela programmet beskriver kontroller som saknar källrad eller inte kunde göras. Fixturer bedöms efter sina slutna gallernät, som i `verify`, så ett verktyg kan gå genom gapet i ett skruvstycke. En fixtur utan slutet gallernät bedöms efter sin omslutande låda. Rapporten lämnar dokumentet och dess genererade operationer orörda.

### Postprocessorskript

`list_posts {}` listar de inbyggda postprocessorerna och användarens `.cps`-filer. Varje rad anger maskintyperna som stöds, programmets enheter, filändelsen och de deklarerade alternativen. `select_post {"post":"Haas"}` väljer dokumentets postprocessor i ett ångringssteg. Ange en `.cps`-sökväg för ett eget skript eller `null` för standardvalet.

`preview_post` kör ett skript och returnerar programtexten utan att skriva någon fil. Ange `source` eller `path`, och en `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Utelämna `sample` för att använda dokumentets operationer och deras monterade maskiner. Ange `machine` endast för ett exempel. Ett skriptfel returnerar `ok: false` och felraden, räknad från ett. `findings` ger varningarna i samma form som fynden från `verify`.

När programspärren eller en varning avvisar `post` eller `preview_post` behåller svaret sin text och får dessutom strukturerat innehåll: `reason` (samma text) och `findings`, i samma form som fynden från `verify`. En skriven `post` listar sina egna varningar i `findings`.

`save_post_script {"file":"my-post","source":"..."}` sparar under `CAMCRAFT_POSTS`, eller under `camcraft/posts` i användarens datamapp. Ange ett rent filnamn. Använd `"overwrite": true` för att ersätta en befintlig fil. Den körande appen frågar innan en postprocessor sparas eller väljs. Starta den headless-servern (`camcraft-cli mcp`) med `--allow-post-save` för att tillåta sparande.

`get_readback {}` kör dokumentets monterade postprocessor utan att skriva någon fil. Det kan kontrollera ett program från den inbyggda postprocessorn Heidenhain Klartext i ett koordinatsystem som stöds. Den rådgivande rapporten anger `verdict`, `blocks_post`, `findings` och antalet utelämnade anmärkningar (`more`). Varje anmärkning anger en regel, allvarlighetsgrad, programrad eller `null` och ett meddelande. För utdata som inte stöds är utslaget `not-checked` och rapporten anger orsaken. Om postprocessorn nekar programmet returnerar verktyget det nekandet. Svaret från `post` innehåller en `readback`-rapport för programmet som skrevs, även när en tillfälligt vald postprocessor används.

<a id="agie-nominal-inspection"></a>

### Nominell kontroll för Agie

Montera mallen Classic 2S på den aktiva uppställningen. Placera en DXF på ovansidan av ett 10 mm referensblock och sätt arbetsstyckets Z-referenspunkt på blockets ovansida. Använd `list_features` för att identifiera den slutna kedjan. Skicka kedjans ID, ritningsnamnet, operationsnamnet, trådverktyget på 0.25 mm och centrum för hålet på 3 mm till `create_agie_inspection`. Startkoordinaterna är globala XY i millimeter. Operationen har inget bearbetningsvillkor och kan sparas och öppnas igen.

Anropa `export_agie_inspection` med den sparade operationens namn och en ny katalog. Den sista delen av katalognamnet ger DOS-filnamnet (utan filändelse) i versaler. Motsvarigheten i CLI är `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Formuläret för att skapa i skrivbordsappen finns under **Setup → Post → Agie nominal inspection**. Markera den sparade operationen för att använda **Export Agie inspection setup**.

Importera ISO-geometrin och behåll dess SBR bredvid SBL under skriptimporten. Skapa ett nytt arbetsstycke och bekräfta att det har noll arbetssteg. Arbetsstycket i kontrollsystemets eget format har längden och bredden noll eftersom materialets fysiska XY-mått är okända. Konturen använder projektets arbetsstycksnollpunkt. Materialets fysiska Z-mått och rörelsen utan angivna maskingränser är fortfarande inte verifierade. Jobbet väljer kontrollsystemets förval för vinkelrät in- och utkörning. Fasthållningen, de faktiska banorna för inkörning och utkörning samt de verksamma gnistinställningarna är fortfarande inte verifierade.

På en Classic 2S i offlineläge rapporterar den formella kontrollen av arbetet odefinierad teknologi (`Technologie: te definiëren`). Kontrollen av hela arbetsstycket rapporterar också att dess mått är för små (`Dimensions X, Y, Z: Waarde te laag`), eftersom kontrollstycket anger noll för sin okända längd och bredd.

### Simuleringsjobb

`export_sim_job` skriver simuleringsjobbet för en uppställning till en ny eller tom `directory`; `setup` behövs när projektet har mer än en. Det är samma export som [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), som listar filerna och nekandena. Den ändrar inget dokument.

### Verktygsbibliotek och maskinernas verktygslistor

`import_tool_library` och `export_tool_library` godtar CamCrafts egna `.camtools`-filer samt Tormach PathPilots verktygstabeller i `.csv`-format och Hurco WinMax verktygsbibliotek i `.TCM`-format. Ange valfritt `format` (`"auto"`, `"camtools"`, `"pathpilot"` eller `"hurco"`) och `units` (`"mm"` eller `"inch"`, med dokumentets enheter som standard för styrsystemens tabeller). En Hurco `.TCM`-export avvisar ett verktyg vars verktygshållare inte anger någon mätlängd (en ritad profil, en importerad kropp, en komponentstapel): exportera ett sådant verktyg till `.camtools`. Se [Verktyg och verktygsbibliotek](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) för fältmappning och nekanden.

### Verktygskomponenter och sammansättningar

Ett verktyg med vändskär kan byggas av komponenter: en verktygshållare eller adapter, en fräskropp med skärlägen och ett skär. `list_tool_components` listar de inbyggda komponenterna, ditt komponentbibliotek och dokumentets komponenter. Med `compatible_with` behålls endast de komponenter som passar en viss komponent, till exempel de fräskroppar som tar ett visst skär. `set_tool_assembly` staplar dokumentets komponenter på ett verktyg, och verktygets diameter, hörnradie och hållarkropp följer av stapeln. `get_tool_assembly` läser tillbaka stapeln. `upsert_tool_component` redigerar en delad komponent, och alla verktyg som är byggda av den ändras i samma ångringssteg. `set_tool_component_mesh` ger en komponent dess kropp från en STEP-, STL- eller OBJ-fil, placerad efter komponentens koordinatsystem för montering, på samma sätt som för en spindel eller en svarvkropp. `edit_user_holder` redigerar en hållare utifrån dess form (kona, fastspänning, urborrning, hållarens längd från mätplanet, nos och största diameter), som hållarformuläret gör, i ett ångringssteg. `sync_tool_component` hämtar in bibliotekets exemplar av en komponent i dokumentet. `save_library_component` och `delete_library_component` ändrar din komponentbiblioteksfil. De är filändringar och kan inte ångras. Inbyggda komponenter är skrivskyddade.

### Generering i bakgrunden och avbrytande

I läget **Headless** (`camcraft-cli mcp`) körs `generate` på en arbetstråd i bakgrunden (en operation i taget i programordning för `generate {}` utan namn, och operationer som redan är aktuella eller togs bort före sin tur hoppas över). Anslutet läge (`--connect`) förblir synkront.

En nekad operation stoppar inte `generate` utan namn: alla senare operationer genereras ändå, och varje generering är ett verkligt steg som kan ångras, som i appen. Anropet svarar sedan med ett fel som anger varje nekad operation vid namn, en rad för var och en i programordning, och en sista rad `generated: A, B` med de operationer som faktiskt genererades. `generate` med namn genererar om de operationer som anges, oavsett deras tillstånd. `cam.generate()` i ett skript fungerar på samma sätt. För att bygga om alla operationer, aktuella eller inte, se [Generera om alla](@/guide/automate/mcp-regenerate-all.md).

Medan en arbetstråd för `generate` körs i headless-läge:

- Andra anrop besvaras omedelbart på sessionstråden, så JSON-RPC-svar kan komma i en annan ordning än anropen (matcha dem med `id`).
- `get_job` läser det öppna dokumentet omedelbart och rapporterar operationens aktuella status (`"never"` eller `"stale"`) tills arbetstråden är klar och för in verktygsbanan (`"ok"`).
- `save_project` svarar omedelbart och skriver dokumentet som det ser ut just nu, utan den verktygsbana som ännu inte har förts in (de vanliga reglerna för skrivskydd och för `overwrite` av inaktuella filer gäller fortfarande).
- En andra `generate` avvisas medan en arbetstråd är aktiv, även medan en avbruten arbetstråd fortfarande håller på att stanna (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` och `new_document` avvisas medan en arbetstråd körs (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Det är tillåtet att redigera eller ångra måloperationen medan dess arbetstråd körs, men när arbetstråden är klar kontrollerar CamCraft att operationen och den cachade banan fortfarande stämmer med det som förbereddes. Om de har ändrats kasseras resultatet och `generate` svarar med ett fel (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Om måloperationen tas bort medan dess arbetstråd körs (`delete_operation`, en `undo` av att den lades till eller ett namnbyte) stoppas genereringen. Anropet som tog bort den svarar först. Därefter svarar `generate` direkt med ett fel (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), med en rad `not generated: A, B` för de köade operationer som den lämnar. Arbetstråden avbryts enligt nedan och frigör sin plats när den når sin nästa avbrottspunkt.
- Om JSON-RPC-meddelandet `notifications/cancelled` skickas med `{ "requestId": <id> }` avbryts en matchande `generate` i headless-läge: återstående köade operationer rensas, inget svar skickas för meddelandet eller för det avbrutna anrops-id:t, och eventuella pågående resultat kasseras utan att dokumentet eller ångra-historiken påverkas. Generatorer med stöd för detta kontrollerar själva om de har avbrutits, så att de kan stoppa i förtid och frigöra arbetstrådens plats: stegen i 3D-fickfräsningen och vattenlinjeringarna vid varje Z-nivå, rasterfamiljen (Parallel, Scallop, Blend och Swarf) vid nästa linje, Morph-loftningen vid nästa nivå, Pencil- och Corner-sticken vid nästa kant eller sträcka, verifierarens kontroll av skaft och verktygshållare vid varje skärhöjd, samt gränserna vid starten och efter restberäkningen i ett genereringsjobb. En avbruten generator returnerar ingen verktygsbana. Andra stick slutför sitt aktuella steg innan platsen frigörs, så en andra `generate` kan avvisas en stund. Vid EOF på standard input väntar servern på att en aktiv arbetstråd som inte har avbrutits ska bli klar och skriva sitt svar innan servern avslutas.

### Nästling på plåt

`nest_sheet` lägger ut 2D-detaljer på rektangulära plåtar och svarar med layouten som ett tillståndslöst förslag: placeringarna per plåt, antalen och utnyttjandegraden samt de detaljer som inte placerats, med lösarens orsak. Varje placering anger `tx`, `ty`, `angle_deg` och `mirrored`. Tillämpa dem i denna ordning: spegla X (`x` till `-x`) när `mirrored` är satt, vrid sedan moturs kring origo för detaljens koordinater med `angle_deg` och förflytta sedan med `tx` och `ty`. För en speglad detalj vid 90 eller 270 grader ger en annan ordning en annan position.

## Exempel på en session

Varje anrop är ett `tools/call`; svaren nedan är förkortade.

1. `import_model { "path": "bracket.step" }` - modellen läggs till i dokumentet.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - detaljämne för den aktiva uppställningen. En låda eller cylinder behåller placeringen för uppställningens låd- eller cylinderformade detaljämne (till exempel efter `fit_stock`); ange `origin` ([x, y, z], mm) för att placera det. En uppställning som ännu inte har något detaljämne, eller har ett detaljämne från en modell, börjar i origo. Ett detaljämne från en modell ligger på sin modell och avvisar `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - verktyget läggs till i dokumentet.
4. `list_operation_types {}`, sedan `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - en operation förifylld med typens standardvärden. Den är inte genererad ännu.
5. `generate {}` - verktygsbanor för varje operation som inte är aktuell.
6. `verify {}` - anmärkningar per operation och postningsspärren på programnivå; `"ok"` är true endast när en postning skulle skrivas.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - namnen på de skrivna filerna, eller orsakerna till avvisningen.
8. `undo {}` - återtar den senaste ändringen om resultatet inte blev som du ville.

## Panelen AI Chat

Fönstret har en dockad panel där du kan prata med en AI-modell utan att lämna appen. Öppna den från **View > Panels > AI Chat**; den öppnas bredvid Properties. Den anropar samma MCP-verktyg som en extern agent, så varje redigering är ett kommando som kan ångras, med samma kontroller.

Det här erbjuder panelen:

- **Provider** och **Model**. Leverantörerna är Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON och Local Q&A (Read-Only). **Choose model** listar leverantörens modeller. Raderna under anger var leverantören körs och vad modellen kan göra.
- **Offline only** avvisar alla molnförval innan något skickas.
- **Attach selection** skickar din aktuella markering med prompten. Den är avstängd tills du kryssar i den. **Attach screenshot** är inaktiverad: panelen anger att skärmbilder av vyporten inte är tillgängliga.
- En **Prompt**-ruta med **Send** och **Cancel**. Varje verktyg som modellen anropar visas som ett kort med sin status.
- En modell med verktyg kör de flesta av dem direkt, men frågar först när det gäller ett verktyg som postar, tar bort något (varje `delete_`-verktyg), ersätter dokumentet, läser eller skriver en fil (alla anrop med en `path` eller `output`) eller ändrar maskinen, postprocessorn, trunnion-enheten, plåtjobbet, läget med detaljen i spindeln eller klassningen av fastspänningsdonen. Exempel: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** och **load_machine**. En lokal modell utan verktyg, och **Local Prompt-JSON**, frågar före varje verktyg som ändrar dokumentet. **Local Q&A (Read-Only)** kör inga verktyg och visar en banderoll. En förfrågan visar **Confirmation required**, verktyget och dess argument, med **Allow** och **Deny**. Deny meddelar modellen att användaren nekade.
- **Undo Turn** återställer alla ändringar från en chattomgång med ett klick. Den är inaktiverad, och vägrar, när du har gjort en senare redigering för hand.

Den inbyggda skrivbordspanelen ansluter till molnleverantörerna och till lokal Ollama. Nycklar hämtas i första hand från miljövariabler, annars från operativsystemets nyckelring via **Set API key...** i panelen. Alla lokala förval i panelen använder Ollama, och panelen har inget fält för slutpunkt. Se [Använda AI med CamCraft](@/guide/automate/ai.md) för konfiguration av leverantörer, externa klienter, nuvarande begränsningar och fyra genomarbetade CAM-uppgifter.

## Ångra och gör om

Varje verktyg som ändrar något utgör ett ångra-steg, och `undo` / `redo` går igenom samma historik som Ctrl+Z / Ctrl+Y. I anslutet läge är det det öppna fönstrets historik, så du kan ångra en agents steg för hand, och agenten kan ångra dina.

## Avvisningar

Ett verktyg som inte kan göra det som begärts svarar med ett fel som namnger verktyget och orsaken, till exempel `edit_operation: ...`, och dokumentet är oförändrat. Ett argument som verktyget inte känner till avvisas i stället för att ignoreras, så ett skrivfel tolkas aldrig som ”klart”. Samma orsaker som fönstret anger gäller: se [Tolka en avvisning](@/guide/reference/refusals.md). Ett oväntat internt fel fångas upp och rapporteras som en avvisning; det avslutar inte sessionen.

`save_project` över den senast öppnade eller sparade filen avvisas när filen på disken har ändrats efter att sessionen öppnade eller sparade den. Till exempel kan ett andra CamCraft-fönster, en `git pull` eller en kollega i en delad mapp ha skrivit den. Felet namnger filen. Spara till en annan sökväg, eller anropa verktyget igen med `overwrite: true` för att ersätta filen. I fönstret visar Save en fråga i samma fall.

Vissa redigeringar lyckas med ett fält `warning` på toppnivå i stället för en avvisning. För fickfräsning av typen **2D Pocket** tar `add_operation`, `edit_operation`, `set_tool` och `set_operation_area` med `"warning"` när verktyget inte har någon position inom exakt det område som `generate` kommer att skära (efter att verktygsradien och `stock_to_leave` har dragits ifrån), med en varning om att `generate` kommer att avvisa det som smalare än verktyget. Däremot avvisas en `edit_operation` av en **Slot** helt, och dokumentet lämnas oförändrat, om den ändrar `width`, `stock_to_leave` eller `floor_radius` så att verktyget blir bredare än `width - 2 * stock_to_leave`.

## Säkerhet

En agent måste följa samma regler som du. `verify` rapporterar vad som skulle blockera postningen, och `post` avvisar med sina orsaker när en operation är inaktuell, en operations egna kontroller har hittat något osäkert, simuleringen hittar en överskärning eller en maskingräns överskrids. En agent kan inte på något sätt hoppa över dessa kontroller. Ett postat program provas fortfarande på vanligt sätt: granska det i G-kodsvisaren och provkör det i maskinen (tomskär, blockvis körning, sänkt matningsoverride) innan du skär i material. Se [Postning](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Första kontrollen

Kontrollera först klientens status för CamCraft-servern och dess verktygslista. Att lista verktygen (`tools/list`) kräver ingen modellförfrågan och inget betalt anrop till en leverantör. Om du använder en agentprompt kan dess leverantör debitera den konversationen:

> Använd endast CamCraft-servern. Lista dess verktyg och anropa sedan `list_operation_types` med `{}`. Rapportera de tillgängliga operationstyperna. Importera, redigera, generera, spara eller posta ingenting.

Det har lyckats när du får en verktygslista som inte är tom och ett resultat med operationstyper, parametrar och standardvärden, inte bara att modellen säger att den är ansluten. I anslutet läge ska du även anropa `get_job` och jämföra dess uppställning med det öppna fönstret. Detta är skrivskyddat. I headless-läge är det normalt med ett tomt, fristående jobb. Ingen av kontrollerna bevisar att ett bearbetningsprogram är säkert. Om det misslyckas, läs [Anslutningsdiagnostik](#connection-diagnostics) innan du begär någon redigering.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
